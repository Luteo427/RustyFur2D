# Записи 249001–250000

[По модулям](README.md) · [Предыдущий том](symbols-0249.md) · [Следующий том](symbols-0251.md)

<a id="sym-249001"></a>

## FMeshProcessorDataflowNodeBase::OnPropertyChanged

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 112 · prototype

```
void FMeshProcessorDataflowNodeBase::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0249.md#sym-248102)

<a id="sym-249002"></a>

## FMeshProcessorDataflowNodeBase::EvaluateOnGameThreadOnly

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 115 · function

```
bool FMeshProcessorDataflowNodeBase::EvaluateOnGameThreadOnly() const
```

AST · строки 115–118

```
117 Возвращает MeshProcessorInstance && MeshProcessorInstance->bRequiresGameThread
```

<a id="sym-249003"></a>

## FMeshProcessorDataflowNodeBase::OnDoubleClicked

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 121 · prototype

```
void FMeshProcessorDataflowNodeBase::OnDoubleClicked(UE::Dataflow::FContext * Context) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248108)

<a id="sym-249004"></a>

## FMeshProcessorDataflowNodeBase::TeardownBlueprintEvent

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 126 · prototype

```
void FMeshProcessorDataflowNodeBase::TeardownBlueprintEvent()
```

[Разбор связанной реализации](symbols-0249.md#sym-248105)

<a id="sym-249005"></a>

## FMeshProcessorDataflowNodeBase::SetupBlueprintEvent

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 127 · prototype

```
void FMeshProcessorDataflowNodeBase::SetupBlueprintEvent()
```

[Разбор связанной реализации](symbols-0249.md#sym-248103)

<a id="sym-249006"></a>

## FMeshProcessorDataflowNodeBase::RefreshConnectionsFromBlueprint

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 128 · prototype

```
void FMeshProcessorDataflowNodeBase::RefreshConnectionsFromBlueprint()
```

[Разбор связанной реализации](symbols-0249.md#sym-248106)

<a id="sym-249007"></a>

## FApplyMeshProcessorToMeshDataflowNode::FApplyMeshProcessorToMeshDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 159 · function

```
FApplyMeshProcessorToMeshDataflowNode::FApplyMeshProcessorToMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 159–164

```
160 Инициализирует — : FMeshProcessorDataflowNodeBase(InParam, InGuid)
162 Вызывает RegisterInputConnection(&Mesh)
163 Вызывает RegisterOutputConnection(&Mesh, &Mesh)
```

<a id="sym-249008"></a>

## FApplyMeshProcessorToMeshDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 166 · prototype

```
void FApplyMeshProcessorToMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248109)

<a id="sym-249009"></a>

## FApplyMeshProcessorToGeometryCollectionDataflowNode::FApplyMeshProcessorToGeometryCollectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 196 · function

```
FApplyMeshProcessorToGeometryCollectionDataflowNode::FApplyMeshProcessorToGeometryCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 196–203

```
197 Инициализирует — : FMeshProcessorDataflowNodeBase(InParam, InGuid)
199 Вызывает RegisterInputConnection(&Collection)
201 Вызывает RegisterInputConnection(&TransformSelection)
202 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-249010"></a>

## FApplyMeshProcessorToGeometryCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 205 · prototype

```
void FApplyMeshProcessorToGeometryCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248110)

<a id="sym-249011"></a>

## FCollectionSelectionToMeshesDataflowNode::FCollectionSelectionToMeshesDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 244 · prototype

```
FCollectionSelectionToMeshesDataflowNode::FCollectionSelectionToMeshesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248115)

<a id="sym-249012"></a>

## FCollectionSelectionToMeshesDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 246 · prototype

```
void FCollectionSelectionToMeshesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248116)

<a id="sym-249013"></a>

## FAppendMeshesToCollectionDataflowNode::FAppendMeshesToCollectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 278 · prototype

```
FAppendMeshesToCollectionDataflowNode::FAppendMeshesToCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248112)

<a id="sym-249014"></a>

## FAppendMeshesToCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 280 · prototype

```
void FAppendMeshesToCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248113)

<a id="sym-249015"></a>

## FBoxToMeshDataflowNode::FBoxToMeshDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 309 · function

```
FBoxToMeshDataflowNode::FBoxToMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 309–315

```
310 Инициализирует — : FDataflowNode(InParam, InGuid)
312 Вызывает RegisterInputConnection(&Box)
313 Вызывает RegisterOutputConnection(&Mesh)
314 Вызывает RegisterOutputConnection(&TriangleCount)
```

<a id="sym-249016"></a>

## FBoxToMeshDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 317 · prototype

```
void FBoxToMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248062)

<a id="sym-249017"></a>

## FMeshInfoDataflowNode::FMeshInfoDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 342 · function

```
FMeshInfoDataflowNode::FMeshInfoDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 342–347

```
343 Инициализирует — : FDataflowNode(InParam, InGuid)
345 Вызывает RegisterInputConnection(&Mesh)
346 Вызывает RegisterOutputConnection(&InfoString)
```

<a id="sym-249018"></a>

## FMeshInfoDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 349 · prototype

```
void FMeshInfoDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248063)

<a id="sym-249019"></a>

## FMeshToCollectionDataflowNode::FMeshToCollectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 392 · prototype

```
FMeshToCollectionDataflowNode::FMeshToCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248064)

<a id="sym-249020"></a>

## FMeshToCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 394 · prototype

```
void FMeshToCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248065)

<a id="sym-249021"></a>

## FMeshToCollectionDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 439 · prototype

```
void FMeshToCollectionDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248069)

<a id="sym-249022"></a>

## FMeshToCollectionDataflowNode_v2::FMeshToCollectionDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 442 · prototype

```
FMeshToCollectionDataflowNode_v2::FMeshToCollectionDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248068)

<a id="sym-249023"></a>

## FCollectionToMeshDataflowNode::FCollectionToMeshDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 469 · function

```
FCollectionToMeshDataflowNode::FCollectionToMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 469–475

```
470 Инициализирует — : FDataflowNode(InParam, InGuid)
472 Вызывает RegisterInputConnection(&Collection)
473 Вызывает RegisterInputConnection(&TransformSelection)
474 Вызывает RegisterOutputConnection(&Mesh)
```

<a id="sym-249024"></a>

## FCollectionToMeshDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 477 · prototype

```
void FCollectionToMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248072)

<a id="sym-249025"></a>

## FCollectionToMeshDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 533 · prototype

```
void FCollectionToMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248075)

<a id="sym-249026"></a>

## FCollectionToMeshDataflowNode_v2::FCollectionToMeshDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 536 · prototype

```
FCollectionToMeshDataflowNode_v2::FCollectionToMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248074)

<a id="sym-249027"></a>

## FStaticMeshToMeshDataflowNode::FStaticMeshToMeshDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 571 · function

```
FStaticMeshToMeshDataflowNode::FStaticMeshToMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 571–577

```
572 Инициализирует — : FDataflowNode(InParam, InGuid)
574 Вызывает RegisterInputConnection(&StaticMesh)
575 Вызывает RegisterOutputConnection(&Mesh)
576 Вызывает RegisterOutputConnection(&MaterialArray)
```

<a id="sym-249028"></a>

## FStaticMeshToMeshDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 579 · prototype

```
void FStaticMeshToMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248077)

<a id="sym-249029"></a>

## FGetMeshBoundingBoxDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 610 · prototype

```
void FGetMeshBoundingBoxDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248081)

<a id="sym-249030"></a>

## FGetMeshBoundingBoxDataflowNode::FGetMeshBoundingBoxDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 613 · prototype

```
FGetMeshBoundingBoxDataflowNode::FGetMeshBoundingBoxDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248080)

<a id="sym-249031"></a>

## FGetMeshBoundingBoxDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 643 · prototype

```
void FGetMeshBoundingBoxDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248083)

<a id="sym-249032"></a>

## FGetMeshBoundingBoxDataflowNode_v2::FGetMeshBoundingBoxDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 646 · prototype

```
FGetMeshBoundingBoxDataflowNode_v2::FGetMeshBoundingBoxDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248082)

<a id="sym-249033"></a>

## FMeshAppendDataflowNode::FMeshAppendDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 674 · function

```
FMeshAppendDataflowNode::FMeshAppendDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 674–680

```
675 Инициализирует — : FDataflowNode(InParam, InGuid)
677 Вызывает RegisterInputConnection(&Mesh1)
678 Вызывает RegisterInputConnection(&Mesh2)
679 Вызывает RegisterOutputConnection(&Mesh)
```

<a id="sym-249034"></a>

## FMeshAppendDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 682 · prototype

```
void FMeshAppendDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248084)

<a id="sym-249035"></a>

## FDataflowMeshAppendDataflowNode::FDataflowMeshAppendDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 699 · prototype

```
FDataflowMeshAppendDataflowNode::FDataflowMeshAppendDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248085)

<a id="sym-249036"></a>

## FDataflowMeshAppendDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 711 · prototype

```
void FDataflowMeshAppendDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248086)

<a id="sym-249037"></a>

## FMakeDataflowMeshDataflowNode::FMakeDataflowMeshDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 728 · prototype

```
FMakeDataflowMeshDataflowNode::FMakeDataflowMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248087)

<a id="sym-249038"></a>

## FMakeDataflowMeshDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 744 · prototype

```
void FMakeDataflowMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248088)

<a id="sym-249039"></a>

## FDuplicateMeshUVChannelNode::FDuplicateMeshUVChannelNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 759 · prototype

```
FDuplicateMeshUVChannelNode::FDuplicateMeshUVChannelNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248097)

<a id="sym-249040"></a>

## FDuplicateMeshUVChannelNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 775 · prototype

```
void FDuplicateMeshUVChannelNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248098)

<a id="sym-249041"></a>

## FSplitMeshIslandsDataflowNode::FSplitMeshIslandsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 801 · prototype

```
FSplitMeshIslandsDataflowNode::FSplitMeshIslandsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248090)

<a id="sym-249042"></a>

## FSplitMeshIslandsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 821 · prototype

```
void FSplitMeshIslandsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248091)

<a id="sym-249043"></a>

## FSplitDataflowMeshDataflowNode::FSplitDataflowMeshDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 837 · prototype

```
FSplitDataflowMeshDataflowNode::FSplitDataflowMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248094)

<a id="sym-249044"></a>

## FSplitDataflowMeshDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 853 · prototype

```
void FSplitDataflowMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248095)

<a id="sym-249045"></a>

## FSplitDataflowMeshDataflowNode::OnRenderOutput

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 855 · prototype

```
void FSplitDataflowMeshDataflowNode::OnRenderOutput(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup,const TArray<UPrimitiveComponent * > & RenderComponents) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248096)

<a id="sym-249046"></a>

## FMeshCopyToPointsDataflowNode::FMeshCopyToPointsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 893 · function

```
FMeshCopyToPointsDataflowNode::FMeshCopyToPointsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 893–900

```
894 Инициализирует — : FDataflowNode(InParam, InGuid)
896 Вызывает RegisterInputConnection(&Points)
897 Вызывает RegisterInputConnection(&MeshToCopy)
898 Вызывает RegisterOutputConnection(&Mesh)
899 Вызывает RegisterOutputConnection(&Meshes)
```

<a id="sym-249047"></a>

## FMeshCopyToPointsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 902 · prototype

```
void FMeshCopyToPointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248099)

<a id="sym-249048"></a>

## FGetMeshDataDataflowNode::FGetMeshDataDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 935 · function

```
FGetMeshDataDataflowNode::FGetMeshDataDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 935–942

```
936 Инициализирует — : FDataflowNode(InParam, InGuid)
938 Вызывает RegisterInputConnection(&Mesh)
939 Вызывает RegisterOutputConnection(&VertexCount)
940 Вызывает RegisterOutputConnection(&EdgeCount)
941 Вызывает RegisterOutputConnection(&TriangleCount)
```

<a id="sym-249049"></a>

## FGetMeshDataDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 944 · prototype

```
void FGetMeshDataDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248100)

<a id="sym-249050"></a>

## FStaticMeshToMeshDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 974 · prototype

```
void FStaticMeshToMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248079)

<a id="sym-249051"></a>

## FStaticMeshToMeshDataflowNode_v2::FStaticMeshToMeshDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 977 · prototype

```
FStaticMeshToMeshDataflowNode_v2::FStaticMeshToMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248078)

<a id="sym-249052"></a>

## FGetMeshBoundingSphereDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 1006 · prototype

```
void FGetMeshBoundingSphereDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248118)

<a id="sym-249053"></a>

## FGetMeshBoundingSphereDataflowNode::FGetMeshBoundingSphereDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 1009 · prototype

```
FGetMeshBoundingSphereDataflowNode::FGetMeshBoundingSphereDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248117)

<a id="sym-249054"></a>

## UE::Dataflow::GeometryCollectionMeshNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionMeshNodes.h, строка 1015 · prototype

```
void UE::Dataflow::GeometryCollectionMeshNodes()
```

[Разбор связанной реализации](symbols-0249.md#sym-248060)

<a id="sym-249055"></a>

## FGetCollectionFromAssetDataflowNode::FGetCollectionFromAssetDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 45 · function

```
FGetCollectionFromAssetDataflowNode::FGetCollectionFromAssetDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 45–50

```
46 Инициализирует — : FDataflowNode(InParam, InGuid)
48 Вызывает RegisterInputConnection(&CollectionAsset)
49 Вызывает RegisterOutputConnection(&Collection)
```

<a id="sym-249056"></a>

## FGetCollectionFromAssetDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 52 · prototype

```
void FGetCollectionFromAssetDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248120)

<a id="sym-249057"></a>

## FAppendCollectionAssetsDataflowNode::FAppendCollectionAssetsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 82 · function

```
FAppendCollectionAssetsDataflowNode::FAppendCollectionAssetsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 82–90

```
83 Инициализирует — : FDataflowNode(InParam, InGuid)
85 Вызывает RegisterInputConnection(&Collection1)
86 Вызывает RegisterInputConnection(&Collection2)
87 Вызывает RegisterOutputConnection(&Collection1, &Collection1)
88 Вызывает RegisterOutputConnection(&GeometryGroupGuidsOut1)
89 Вызывает RegisterOutputConnection(&GeometryGroupGuidsOut2)
```

<a id="sym-249058"></a>

## FAppendCollectionAssetsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 92 · prototype

```
void FAppendCollectionAssetsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248121)

<a id="sym-249059"></a>

## FPrintStringDataflowNode::FPrintStringDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 124 · function

```
FPrintStringDataflowNode::FPrintStringDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 124–128

```
125 Инициализирует — : FDataflowNode(InParam, InGuid)
127 Вызывает RegisterInputConnection(&String)
```

<a id="sym-249060"></a>

## FPrintStringDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 130 · prototype

```
void FPrintStringDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248122)

<a id="sym-249061"></a>

## FLogStringDataflowNode::FLogStringDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 153 · function

```
FLogStringDataflowNode::FLogStringDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 153–157

```
154 Инициализирует — : FDataflowNode(InParam, InGuid)
156 Вызывает RegisterInputConnection(&String)
```

<a id="sym-249062"></a>

## FLogStringDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 159 · prototype

```
void FLogStringDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248123)

<a id="sym-249063"></a>

## FBoundingBoxDataflowNode::FBoundingBoxDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 190 · prototype

```
FBoundingBoxDataflowNode::FBoundingBoxDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248124)

<a id="sym-249064"></a>

## FBoundingBoxDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 192 · prototype

```
void FBoundingBoxDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248125)

<a id="sym-249065"></a>

## FBoundingBoxRatioDataflowNode::FBoundingBoxRatioDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 207 · prototype

```
FBoundingBoxRatioDataflowNode::FBoundingBoxRatioDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248126)

<a id="sym-249066"></a>

## FBoundingBoxRatioDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 229 · prototype

```
void FBoundingBoxRatioDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248127)

<a id="sym-249067"></a>

## FBoundingSphereDataflowNode::FBoundingSphereDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 248 · function

```
FBoundingSphereDataflowNode::FBoundingSphereDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 248–253

```
249 Инициализирует — : FDataflowNode(InParam, InGuid)
251 Вызывает RegisterInputConnection(&Collection)
252 Вызывает RegisterOutputConnection(&BoundingSphere)
```

<a id="sym-249068"></a>

## FBoundingSphereDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 255 · prototype

```
void FBoundingSphereDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248190)

<a id="sym-249069"></a>

## FGetBoxLengthsDataflowNode::BoxToMeasurement

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 292 · function

```
double FGetBoxLengthsDataflowNode::BoxToMeasurement(const FBox & Box) const
```

AST · строки 292–312

```
294 Объявляет — FVector Size = Box.GetSize();
295 Выбор ветви — switch (MeasurementMethod)
297   Ветка EBoxLengthMeasurementMethod::XAxis
298     Возвращает Size.X
299   Ветка EBoxLengthMeasurementMethod::YAxis
300     Возвращает Size.Y
301   Ветка EBoxLengthMeasurementMethod::ZAxis
302     Возвращает Size.Z
303   Ветка EBoxLengthMeasurementMethod::ShortestAxis
304     Возвращает Size.GetMin()
305   Ветка EBoxLengthMeasurementMethod::LongestAxis
306     Возвращает Size.GetMax()
307   Ветка EBoxLengthMeasurementMethod::Diagonal
308     Возвращает Size.Length()
310 Вызывает checkNoEntry()
311 Возвращает Size.X
```

<a id="sym-249070"></a>

## FGetBoxLengthsDataflowNode::FGetBoxLengthsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 314 · function

```
FGetBoxLengthsDataflowNode::FGetBoxLengthsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 314–319

```
315 Инициализирует — : FDataflowNode(InParam, InGuid)
317 Вызывает RegisterInputConnection(&Boxes)
318 Вызывает RegisterOutputConnection(&Lengths)
```

<a id="sym-249071"></a>

## FGetBoxLengthsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 321 · prototype

```
void FGetBoxLengthsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248130)

<a id="sym-249072"></a>

## FBoundingBoxAverageExtentsDataflowNode::FBoundingBoxAverageExtentsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 335 · prototype

```
FBoundingBoxAverageExtentsDataflowNode::FBoundingBoxAverageExtentsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248128)

<a id="sym-249073"></a>

## FBoundingBoxAverageExtentsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 362 · prototype

```
void FBoundingBoxAverageExtentsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248129)

<a id="sym-249074"></a>

## FExpandBoundingBoxDataflowNode::FExpandBoundingBoxDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 403 · prototype

```
FExpandBoundingBoxDataflowNode::FExpandBoundingBoxDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248131)

<a id="sym-249075"></a>

## FExpandBoundingBoxDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 405 · prototype

```
void FExpandBoundingBoxDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248132)

<a id="sym-249076"></a>

## FExpandBoundingSphereDataflowNode::FExpandBoundingSphereDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 432 · function

```
FExpandBoundingSphereDataflowNode::FExpandBoundingSphereDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 432–439

```
433 Инициализирует — : FDataflowNode(InParam, InGuid)
435 Вызывает RegisterInputConnection(&BoundingSphere)
436 Вызывает RegisterOutputConnection(&Center)
437 Вызывает RegisterOutputConnection(&Radius)
438 Вызывает RegisterOutputConnection(&Volume)
```

<a id="sym-249077"></a>

## FExpandBoundingSphereDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 441 · prototype

```
void FExpandBoundingSphereDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248191)

<a id="sym-249078"></a>

## FExpandVectorDataflowNode::FExpandVectorDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 470 · function

```
FExpandVectorDataflowNode::FExpandVectorDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 470–477

```
471 Инициализирует — : FDataflowNode(InParam, InGuid)
473 Вызывает RegisterInputConnection(&Vector)
474 Вызывает RegisterOutputConnection(&X)
475 Вызывает RegisterOutputConnection(&Y)
476 Вызывает RegisterOutputConnection(&Z)
```

<a id="sym-249079"></a>

## FExpandVectorDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 479 · prototype

```
void FExpandVectorDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248133)

<a id="sym-249080"></a>

## FStringAppendDataflowNode::FStringAppendDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 505 · function

```
FStringAppendDataflowNode::FStringAppendDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 505–511

```
506 Инициализирует — : FDataflowNode(InParam, InGuid)
508 Вызывает RegisterInputConnection(&String1)
509 Вызывает RegisterInputConnection(&String2)
510 Вызывает RegisterOutputConnection(&String)
```

<a id="sym-249081"></a>

## FStringAppendDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 513 · prototype

```
void FStringAppendDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248134)

<a id="sym-249082"></a>

## FStringAppendDataflowNode_v2::AddPins

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 536 · prototype

```
TArray<UE::Dataflow::FPin> FStringAppendDataflowNode_v2::AddPins()
```

[Разбор связанной реализации](symbols-0249.md#sym-248140)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-249083"></a>

## FStringAppendDataflowNode_v2::CanAddPin

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 537 · prototype

```
bool FStringAppendDataflowNode_v2::CanAddPin() const
```

[Разбор связанной реализации](symbols-0249.md#sym-248137)

<a id="sym-249084"></a>

## FStringAppendDataflowNode_v2::CanRemovePin

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 538 · prototype

```
bool FStringAppendDataflowNode_v2::CanRemovePin() const
```

[Разбор связанной реализации](symbols-0249.md#sym-248138)

<a id="sym-249085"></a>

## FStringAppendDataflowNode_v2::GetPinsToRemove

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 539 · prototype

```
TArray<UE::Dataflow::FPin> FStringAppendDataflowNode_v2::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-0249.md#sym-248141)

<a id="sym-249086"></a>

## FStringAppendDataflowNode_v2::OnPinRemoved

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 540 · prototype

```
void FStringAppendDataflowNode_v2::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-0249.md#sym-248142)

<a id="sym-249087"></a>

## FStringAppendDataflowNode_v2::PostSerialize

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 541 · prototype

```
void FStringAppendDataflowNode_v2::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0249.md#sym-248143)

<a id="sym-249088"></a>

## FStringAppendDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 542 · prototype

```
void FStringAppendDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248136)

<a id="sym-249089"></a>

## FStringAppendDataflowNode_v2::GetConnectionReference

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 545 · prototype

```
UE::Dataflow::TConnectionReference<FDataflowStringConvertibleTypes> FStringAppendDataflowNode_v2::GetConnectionReference(int32 Index) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248139)

<a id="sym-249090"></a>

## FStringAppendDataflowNode_v2::FStringAppendDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 551 · prototype

```
FStringAppendDataflowNode_v2::FStringAppendDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248135)

<a id="sym-249091"></a>

## FHashStringDataflowNode::FHashStringDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 574 · function

```
FHashStringDataflowNode::FHashStringDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 574–579

```
575 Инициализирует — : FDataflowNode(InParam, InGuid)
577 Вызывает RegisterInputConnection(&String)
578 Вызывает RegisterOutputConnection(&Hash)
```

<a id="sym-249092"></a>

## FHashStringDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 581 · prototype

```
void FHashStringDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248144)

<a id="sym-249093"></a>

## FHashVectorDataflowNode::FHashVectorDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 606 · function

```
FHashVectorDataflowNode::FHashVectorDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 606–611

```
607 Инициализирует — : FDataflowNode(InParam, InGuid)
609 Вызывает RegisterInputConnection(&Vector)
610 Вызывает RegisterOutputConnection(&Hash)
```

<a id="sym-249094"></a>

## FHashVectorDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 613 · prototype

```
void FHashVectorDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248145)

<a id="sym-249095"></a>

## FGetBoundingBoxesFromCollectionDataflowNode::FGetBoundingBoxesFromCollectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 642 · function

```
FGetBoundingBoxesFromCollectionDataflowNode::FGetBoundingBoxesFromCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 642–648

```
643 Инициализирует — : FDataflowNode(InParam, InGuid)
645 Вызывает RegisterInputConnection(&Collection)
646 Вызывает RegisterInputConnection(&TransformSelection)
647 Вызывает RegisterOutputConnection(&BoundingBoxes)
```

<a id="sym-249096"></a>

## FGetBoundingBoxesFromCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 650 · prototype

```
void FGetBoundingBoxesFromCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248146)

<a id="sym-249097"></a>

## FGetRootIndexFromCollectionDataflowNode::FGetRootIndexFromCollectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 673 · function

```
FGetRootIndexFromCollectionDataflowNode::FGetRootIndexFromCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 673–678

```
674 Инициализирует — : FDataflowNode(InParam, InGuid)
676 Вызывает RegisterInputConnection(&Collection)
677 Вызывает RegisterOutputConnection(&RootIndex)
```

<a id="sym-249098"></a>

## FGetRootIndexFromCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 680 · prototype

```
void FGetRootIndexFromCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248147)

<a id="sym-249099"></a>

## FGetCentroidsFromCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 734 · prototype

```
void FGetCentroidsFromCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248149)

<a id="sym-249100"></a>

## FGetCentroidsFromCollectionDataflowNode::CanDebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 737 · prototype

```
bool FGetCentroidsFromCollectionDataflowNode::CanDebugDraw() const
```

[Разбор связанной реализации](symbols-0249.md#sym-248150)

<a id="sym-249101"></a>

## FGetCentroidsFromCollectionDataflowNode::CanDebugDrawViewMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 738 · prototype

```
bool FGetCentroidsFromCollectionDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248151)

<a id="sym-249102"></a>

## FGetCentroidsFromCollectionDataflowNode::DebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 739 · prototype

```
void FGetCentroidsFromCollectionDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248152)

<a id="sym-249103"></a>

## FGetCentroidsFromCollectionDataflowNode::FGetCentroidsFromCollectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 742 · prototype

```
FGetCentroidsFromCollectionDataflowNode::FGetCentroidsFromCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248148)

<a id="sym-249104"></a>

## FTransformCollectionDataflowNode::FTransformCollectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 812 · prototype

```
FTransformCollectionDataflowNode::FTransformCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248153)

<a id="sym-249105"></a>

## FTransformCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 814 · prototype

```
void FTransformCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248154)

<a id="sym-249106"></a>

## FBakeTransformsInCollectionDataflowNode::FBakeTransformsInCollectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 835 · function

```
FBakeTransformsInCollectionDataflowNode::FBakeTransformsInCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 835–840

```
836 Инициализирует — : FDataflowNode(InParam, InGuid)
838 Вызывает RegisterInputConnection(&Collection)
839 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-249107"></a>

## FBakeTransformsInCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 842 · prototype

```
void FBakeTransformsInCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248155)

<a id="sym-249108"></a>

## FTransformMeshDataflowNode::FTransformMeshDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 897 · function

```
FTransformMeshDataflowNode::FTransformMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 897–909

```
898 Инициализирует — : FDataflowNode(InParam, InGuid)
900 Вызывает RegisterInputConnection(&Mesh)
901 Вызывает RegisterInputConnection(&Translate)
902 Вызывает RegisterInputConnection(&Rotate)
903 Вызывает RegisterInputConnection(&Scale)
904 Вызывает RegisterInputConnection(&UniformScale)
905 Вызывает RegisterInputConnection(&RotatePivot).SetCanHidePin(true).SetPinIsHidden(true)
906 Вызывает RegisterInputConnection(&ScalePivot).SetCanHidePin(true).SetPinIsHidden(true)
907 Вызывает RegisterInputConnection(&bInvertTransformation).SetCanHidePin(true).SetPinIsHidden(true)
908 Вызывает RegisterOutputConnection(&Mesh, &Mesh)
```

<a id="sym-249109"></a>

## FTransformMeshDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 911 · prototype

```
void FTransformMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248156)

<a id="sym-249110"></a>

## FCompareIntDataflowNode::FCompareIntDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 957 · function

```
FCompareIntDataflowNode::FCompareIntDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 957–963

```
958 Инициализирует — : FDataflowNode(InParam, InGuid)
960 Вызывает RegisterInputConnection(&IntA)
961 Вызывает RegisterInputConnection(&IntB)
962 Вызывает RegisterOutputConnection(&Result)
```

<a id="sym-249111"></a>

## FCompareIntDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 965 · prototype

```
void FCompareIntDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248160)

<a id="sym-249112"></a>

## FCompareFloatDataflowNode::FCompareFloatDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 998 · function

```
FCompareFloatDataflowNode::FCompareFloatDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 998–1004

```
999 Инициализирует — : FDataflowNode(InParam, InGuid)
1001 Вызывает RegisterInputConnection(&FloatA)
1002 Вызывает RegisterInputConnection(&FloatB)
1003 Вызывает RegisterOutputConnection(&Result)
```

<a id="sym-249113"></a>

## FCompareFloatDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1006 · prototype

```
void FCompareFloatDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248161)

<a id="sym-249114"></a>

## FBooleanOperationDataflowNode::FBooleanOperationDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1050 · function

```
FBooleanOperationDataflowNode::FBooleanOperationDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1050–1056

```
1051 Инициализирует — : FDataflowNode(InParam, InGuid)
1053 Вызывает RegisterInputConnection(&bBoolA)
1054 Вызывает RegisterInputConnection(&bBoolB)
1055 Вызывает RegisterOutputConnection(&bResult)
```

<a id="sym-249115"></a>

## FBooleanOperationDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1058 · prototype

```
void FBooleanOperationDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248162)

<a id="sym-249116"></a>

## FBranchMeshDataflowNode::FBranchMeshDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1090 · function

```
FBranchMeshDataflowNode::FBranchMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1090–1097

```
1091 Инициализирует — : FDataflowNode(InParam, InGuid)
1093 Вызывает RegisterInputConnection(&MeshA)
1094 Вызывает RegisterInputConnection(&MeshB)
1095 Вызывает RegisterInputConnection(&bCondition)
1096 Вызывает RegisterOutputConnection(&Mesh)
```

<a id="sym-249117"></a>

## FBranchMeshDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1099 · prototype

```
void FBranchMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248163)

<a id="sym-249118"></a>

## FBranchCollectionDataflowNode::FBranchCollectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1133 · function

```
FBranchCollectionDataflowNode::FBranchCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1133–1140

```
1134 Инициализирует — : FDataflowNode(InParam, InGuid)
1136 Вызывает RegisterInputConnection(&TrueCollection)
1137 Вызывает RegisterInputConnection(&FalseCollection)
1138 Вызывает RegisterInputConnection(&bCondition)
1139 Вызывает RegisterOutputConnection(&ChosenCollection)
```

<a id="sym-249119"></a>

## FBranchCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1142 · prototype

```
void FBranchCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248164)

<a id="sym-249120"></a>

## FGetSchemaDataflowNode::FGetSchemaDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1168 · function

```
FGetSchemaDataflowNode::FGetSchemaDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1168–1173

```
1169 Инициализирует — : FDataflowNode(InParam, InGuid)
1171 Вызывает RegisterInputConnection(&Collection)
1172 Вызывает RegisterOutputConnection(&String)
```

<a id="sym-249121"></a>

## FGetSchemaDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1175 · prototype

```
void FGetSchemaDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248166)

<a id="sym-249122"></a>

## FRemoveOnBreakDataflowNode::FRemoveOnBreakDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1211 · function

```
FRemoveOnBreakDataflowNode::FRemoveOnBreakDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1211–1221

```
1212 Инициализирует — : FDataflowNode(InParam, InGuid)
1214 Вызывает RegisterInputConnection(&Collection)
1215 Вызывает RegisterInputConnection(&TransformSelection)
1216 Вызывает RegisterInputConnection(&bEnabledRemoval)
1217 Вызывает RegisterInputConnection(&PostBreakTimer)
1218 Вызывает RegisterInputConnection(&RemovalTimer)
1219 Вызывает RegisterInputConnection(&bClusterCrumbling)
1220 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-249123"></a>

## FRemoveOnBreakDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1223 · prototype

```
void FRemoveOnBreakDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248167)

<a id="sym-249124"></a>

## FSetAnchorStateDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1266 · prototype

```
void FSetAnchorStateDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248169)

<a id="sym-249125"></a>

## FSetAnchorStateDataflowNode::CanDebugDrawViewMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1269 · prototype

```
bool FSetAnchorStateDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248170)

<a id="sym-249126"></a>

## FSetAnchorStateDataflowNode::DebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1270 · prototype

```
void FSetAnchorStateDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248171)

<a id="sym-249127"></a>

## FSetAnchorStateDataflowNode::FSetAnchorStateDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1274 · prototype

```
FSetAnchorStateDataflowNode::FSetAnchorStateDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248168)

<a id="sym-249128"></a>

## FSetDynamicStateDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1310 · prototype

```
void FSetDynamicStateDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248173)

<a id="sym-249129"></a>

## FSetDynamicStateDataflowNode::FSetDynamicStateDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1313 · prototype

```
FSetDynamicStateDataflowNode::FSetDynamicStateDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248172)

<a id="sym-249130"></a>

## FProximityDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1403 · prototype

```
void FProximityDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248175)

<a id="sym-249131"></a>

## FProximityDataflowNode::FProximityDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1406 · function

```
FProximityDataflowNode::FProximityDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1406–1413

```
1407 Инициализирует — : FDataflowNode(InParam, InGuid)
1409 Вызывает RegisterInputConnection(&Collection)
1410 Вызывает RegisterInputConnection(&DistanceThreshold)
1411 Вызывает RegisterInputConnection(&ContactThreshold)
1412 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-249132"></a>

## FCollectionSetPivotDataflowNode::FCollectionSetPivotDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1437 · function

```
FCollectionSetPivotDataflowNode::FCollectionSetPivotDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1437–1443

```
1438 Инициализирует — : FDataflowNode(InParam, InGuid)
1440 Вызывает RegisterInputConnection(&Collection)
1441 Вызывает RegisterInputConnection(&Transform)
1442 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-249133"></a>

## FCollectionSetPivotDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1445 · prototype

```
void FCollectionSetPivotDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248176)

<a id="sym-249134"></a>

## FAddCustomCollectionAttributeDataflowNode::FAddCustomCollectionAttributeDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1534 · function

```
FAddCustomCollectionAttributeDataflowNode::FAddCustomCollectionAttributeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1534–1540

```
1535 Инициализирует — : FDataflowNode(InParam, InGuid)
1537 Вызывает RegisterInputConnection(&Collection)
1538 Вызывает RegisterInputConnection(&NumElements)
1539 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-249135"></a>

## FAddCustomCollectionAttributeDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1542 · prototype

```
void FAddCustomCollectionAttributeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248179)

<a id="sym-249136"></a>

## FGetNumElementsInCollectionGroupDataflowNode::FGetNumElementsInCollectionGroupDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1575 · function

```
FGetNumElementsInCollectionGroupDataflowNode::FGetNumElementsInCollectionGroupDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1575–1580

```
1576 Инициализирует — : FDataflowNode(InParam, InGuid)
1578 Вызывает RegisterInputConnection(&Collection)
1579 Вызывает RegisterOutputConnection(&NumElements)
```

<a id="sym-249137"></a>

## FGetNumElementsInCollectionGroupDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1582 · prototype

```
void FGetNumElementsInCollectionGroupDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248180)

<a id="sym-249138"></a>

## FGetCollectionAttributeDataTypedDataflowNode::FGetCollectionAttributeDataTypedDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1650 · function

```
FGetCollectionAttributeDataTypedDataflowNode::FGetCollectionAttributeDataTypedDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1650–1663

```
1651 Инициализирует — : FDataflowNode(InParam, InGuid)
1653 Вызывает RegisterInputConnection(&Collection)
1654 Вызывает RegisterInputConnection(&AttributeKey)
1655 Вызывает RegisterOutputConnection(&BoolAttributeData)
1656 Вызывает RegisterOutputConnection(&FloatAttributeData)
1657 Вызывает RegisterOutputConnection(&DoubleAttributeData)
1658 Вызывает RegisterOutputConnection(&Int32AttributeData)
1659 Вызывает RegisterOutputConnection(&StringAttributeData)
1660 Вызывает RegisterOutputConnection(&Vector3fAttributeData)
1661 Вызывает RegisterOutputConnection(&Vector3dAttributeData)
1662 Вызывает RegisterOutputConnection(&LinearColorAttributeData)
```

<a id="sym-249139"></a>

## FGetCollectionAttributeDataTypedDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1665 · prototype

```
void FGetCollectionAttributeDataTypedDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248181)

<a id="sym-249140"></a>

## FGetCollectionAttributeDataTypedDataflowNode_v2::FGetCollectionAttributeDataTypedDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1718 · function

```
FGetCollectionAttributeDataTypedDataflowNode_v2::FGetCollectionAttributeDataTypedDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1718–1728

```
1719 Инициализирует — : FDataflowNode(InParam, InGuid)
1721 Вызывает RegisterInputConnection(&Collection)
1722 Вызывает RegisterInputConnection(&AttributeKey)
1723 Вызывает RegisterOutputConnection(&Collection, &Collection)
1724 Вызывает RegisterOutputConnection(&BoolAttributeData)
1725 Вызывает RegisterOutputConnection(&NumericArray)
1726 Вызывает RegisterOutputConnection(&VectorArray)
1727 Вызывает RegisterOutputConnection(&StringArray)
```

<a id="sym-249141"></a>

## FGetCollectionAttributeDataTypedDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1730 · prototype

```
void FGetCollectionAttributeDataTypedDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248182)

<a id="sym-249142"></a>

## FSetCollectionAttributeDataTypedDataflowNode::FSetCollectionAttributeDataTypedDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1797 · function

```
FSetCollectionAttributeDataTypedDataflowNode::FSetCollectionAttributeDataTypedDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1797–1811

```
1798 Инициализирует — : FDataflowNode(InParam, InGuid)
1800 Вызывает RegisterInputConnection(&Collection)
1801 Вызывает RegisterInputConnection(&AttributeKey)
1802 Вызывает RegisterInputConnection(&BoolAttributeData)
1803 Вызывает RegisterInputConnection(&FloatAttributeData)
1804 Вызывает RegisterInputConnection(&DoubleAttributeData)
1805 Вызывает RegisterInputConnection(&Int32AttributeData)
1806 Вызывает RegisterInputConnection(&StringAttributeData)
1807 Вызывает RegisterInputConnection(&Vector3fAttributeData)
1808 Вызывает RegisterInputConnection(&Vector3dAttributeData)
1809 Вызывает RegisterInputConnection(&LinearColorAttributeData)
1810 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-249143"></a>

## FSetCollectionAttributeDataTypedDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1813 · prototype

```
void FSetCollectionAttributeDataTypedDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248184)

<a id="sym-249144"></a>

## FSelectionToVertexListDataflowNode::FSelectionToVertexListDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1839 · function

```
FSelectionToVertexListDataflowNode::FSelectionToVertexListDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1839–1844

```
1840 Инициализирует — : FDataflowNode(InParam, InGuid)
1842 Вызывает RegisterInputConnection(&VertexSelection)
1843 Вызывает RegisterOutputConnection(&VertexList)
```

<a id="sym-249145"></a>

## FSelectionToVertexListDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1846 · prototype

```
void FSelectionToVertexListDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248185)

<a id="sym-249146"></a>

## FMultiplyTransformDataflowNode::FMultiplyTransformDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1871 · function

```
FMultiplyTransformDataflowNode::FMultiplyTransformDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1871–1877

```
1872 Инициализирует — : FDataflowNode(InParam, InGuid)
1874 Вызывает RegisterInputConnection(&InLeftTransform)
1875 Вызывает RegisterInputConnection(&InRightTransform)
1876 Вызывает RegisterOutputConnection(&OutTransform)
```

<a id="sym-249147"></a>

## FMultiplyTransformDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1879 · prototype

```
void FMultiplyTransformDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248186)

<a id="sym-249148"></a>

## FInvertTransformDataflowNode::FInvertTransformDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1901 · function

```
FInvertTransformDataflowNode::FInvertTransformDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1901–1906

```
1902 Инициализирует — : FDataflowNode(InParam, InGuid)
1904 Вызывает RegisterInputConnection(&InTransform)
1905 Вызывает RegisterOutputConnection(&OutTransform)
```

<a id="sym-249149"></a>

## FInvertTransformDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1908 · prototype

```
void FInvertTransformDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248187)

<a id="sym-249150"></a>

## FBranchFloatDataflowNode::FBranchFloatDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1939 · function

```
FBranchFloatDataflowNode::FBranchFloatDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1939–1946

```
1940 Инициализирует — : FDataflowNode(InParam, InGuid)
1942 Вызывает RegisterInputConnection(&A)
1943 Вызывает RegisterInputConnection(&B)
1944 Вызывает RegisterInputConnection(&bCondition)
1945 Вызывает RegisterOutputConnection(&ReturnValue)
```

<a id="sym-249151"></a>

## FBranchFloatDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1948 · prototype

```
void FBranchFloatDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248188)

<a id="sym-249152"></a>

## FBranchIntDataflowNode::FBranchIntDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1980 · function

```
FBranchIntDataflowNode::FBranchIntDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1980–1987

```
1981 Инициализирует — : FDataflowNode(InParam, InGuid)
1983 Вызывает RegisterInputConnection(&A)
1984 Вызывает RegisterInputConnection(&B)
1985 Вызывает RegisterInputConnection(&bCondition)
1986 Вызывает RegisterOutputConnection(&ReturnValue)
```

<a id="sym-249153"></a>

## FBranchIntDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 1989 · prototype

```
void FBranchIntDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248189)

<a id="sym-249154"></a>

## FVisualizeTetrahedronsDataflowNode::FVisualizeTetrahedronsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 2029 · function

```
FVisualizeTetrahedronsDataflowNode::FVisualizeTetrahedronsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 2029–2035

```
2030 Инициализирует — : FDataflowNode(InParam, InGuid)
2032 Вызывает RegisterInputConnection(&Collection)
2033 Вызывает RegisterOutputConnection(&Collection, &Collection)
2034 Вызывает RegisterOutputConnection(&Vertices)
```

<a id="sym-249155"></a>

## FVisualizeTetrahedronsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 2037 · prototype

```
void FVisualizeTetrahedronsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248192)

<a id="sym-249156"></a>

## FPointsToCollectionDataflowNode::FPointsToCollectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 2062 · function

```
FPointsToCollectionDataflowNode::FPointsToCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 2062–2068

```
2063 Инициализирует — : FDataflowNode(InParam, InGuid)
2065 Вызывает RegisterInputConnection(&Collection)
2066 Вызывает RegisterInputConnection(&Points)
2067 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-249157"></a>

## FPointsToCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 2070 · prototype

```
void FPointsToCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248193)

<a id="sym-249158"></a>

## FCollectionToPointsDataflowNode::FCollectionToPointsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 2094 · function

```
FCollectionToPointsDataflowNode::FCollectionToPointsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 2094–2100

```
2095 Инициализирует — : FDataflowNode(InParam, InGuid)
2097 Вызывает RegisterInputConnection(&Collection)
2098 Вызывает RegisterOutputConnection(&Collection, &Collection)
2099 Вызывает RegisterOutputConnection(&Points)
```

<a id="sym-249159"></a>

## FCollectionToPointsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 2102 · prototype

```
void FCollectionToPointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248194)

<a id="sym-249160"></a>

## FSpheresToPointsDataflowNode::FSpheresToPointsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 2130 · function

```
FSpheresToPointsDataflowNode::FSpheresToPointsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 2130–2136

```
2131 Инициализирует — : FDataflowNode(InParam, InGuid)
2133 Вызывает RegisterInputConnection(&Spheres)
2134 Вызывает RegisterOutputConnection(&Points)
2135 Вызывает RegisterOutputConnection(&Radii)
```

<a id="sym-249161"></a>

## FSpheresToPointsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 2138 · prototype

```
void FSpheresToPointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248195)

<a id="sym-249162"></a>

## FCollectionInfoDataflowNode::FCollectionInfoDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 2162 · function

```
FCollectionInfoDataflowNode::FCollectionInfoDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 2162–2168

```
2163 Инициализирует — : FDataflowNode(InParam, InGuid)
2165 Вызывает RegisterInputConnection(&Collection)
2166 Вызывает RegisterOutputConnection(&Collection, &Collection)
2167 Вызывает RegisterOutputConnection(&MaxLevel)
```

<a id="sym-249163"></a>

## FCollectionInfoDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 2170 · prototype

```
void FCollectionInfoDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248196)

<a id="sym-249164"></a>

## FTransformMeshDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 2225 · prototype

```
void FTransformMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248158)

<a id="sym-249165"></a>

## FTransformMeshDataflowNode_v2::FTransformMeshDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 2228 · prototype

```
FTransformMeshDataflowNode_v2::FTransformMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248157)

<a id="sym-249166"></a>

## UE::Dataflow::GeometryCollectionEngineNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodes.h, строка 2233 · prototype

```
void UE::Dataflow::GeometryCollectionEngineNodes()
```

[Разбор связанной реализации](symbols-0249.md#sym-248119)

<a id="sym-249167"></a>

## IGeometryCollectionNodesPlugin::StartupModule

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodesPlugin.h, строка 15 · prototype

```
void IGeometryCollectionNodesPlugin::StartupModule()
```

[Разбор связанной реализации](symbols-0249.md#sym-248197)

<a id="sym-249168"></a>

## IGeometryCollectionNodesPlugin::ShutdownModule

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionNodesPlugin.h, строка 16 · prototype

```
void IGeometryCollectionNodesPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0249.md#sym-248198)

<a id="sym-249169"></a>

## FGetFloatOverrideFromAssetDataflowNode::FGetFloatOverrideFromAssetDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionOverrideNodes.h, строка 31 · function

```
FGetFloatOverrideFromAssetDataflowNode::FGetFloatOverrideFromAssetDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 31–36

```
32 Инициализирует — : FDataflowOverrideNode(InParam, InGuid)
34 Вызывает RegisterOutputConnection(&Float)
35 Вызывает RegisterOutputConnection(&FloatDefault)
```

<a id="sym-249170"></a>

## FGetFloatOverrideFromAssetDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionOverrideNodes.h, строка 38 · prototype

```
void FGetFloatOverrideFromAssetDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248200)

<a id="sym-249171"></a>

## FGetIntOverrideFromAssetDataflowNode::FGetIntOverrideFromAssetDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionOverrideNodes.h, строка 59 · function

```
FGetIntOverrideFromAssetDataflowNode::FGetIntOverrideFromAssetDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 59–64

```
60 Инициализирует — : FDataflowOverrideNode(InParam, InGuid)
62 Вызывает RegisterOutputConnection(&Int)
63 Вызывает RegisterOutputConnection(&IntDefault)
```

<a id="sym-249172"></a>

## FGetIntOverrideFromAssetDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionOverrideNodes.h, строка 66 · prototype

```
void FGetIntOverrideFromAssetDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248201)

<a id="sym-249173"></a>

## FGetBoolOverrideFromAssetDataflowNode::FGetBoolOverrideFromAssetDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionOverrideNodes.h, строка 87 · function

```
FGetBoolOverrideFromAssetDataflowNode::FGetBoolOverrideFromAssetDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 87–92

```
88 Инициализирует — : FDataflowOverrideNode(InParam, InGuid)
90 Вызывает RegisterOutputConnection(&Bool)
91 Вызывает RegisterOutputConnection(&BoolDefault)
```

<a id="sym-249174"></a>

## FGetBoolOverrideFromAssetDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionOverrideNodes.h, строка 94 · prototype

```
void FGetBoolOverrideFromAssetDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248203)

<a id="sym-249175"></a>

## FGetStringOverrideFromAssetDataflowNode::FGetStringOverrideFromAssetDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionOverrideNodes.h, строка 115 · function

```
FGetStringOverrideFromAssetDataflowNode::FGetStringOverrideFromAssetDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 115–120

```
116 Инициализирует — : FDataflowOverrideNode(InParam, InGuid)
118 Вызывает RegisterOutputConnection(&String)
119 Вызывает RegisterOutputConnection(&StringDefault)
```

<a id="sym-249176"></a>

## FGetStringOverrideFromAssetDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionOverrideNodes.h, строка 122 · prototype

```
void FGetStringOverrideFromAssetDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248204)

<a id="sym-249177"></a>

## UE::Dataflow::GeometryCollectionOverrideNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionOverrideNodes.h, строка 127 · prototype

```
void UE::Dataflow::GeometryCollectionOverrideNodes()
```

[Разбор связанной реализации](symbols-0249.md#sym-248199)

<a id="sym-249178"></a>

## FCloseGeometryOnCollectionDataflowNode::FCloseGeometryOnCollectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionProcessingNodes.h, строка 25 · function

```
FCloseGeometryOnCollectionDataflowNode::FCloseGeometryOnCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 25–30

```
26 Инициализирует — : FDataflowNode(InParam, InGuid)
28 Вызывает RegisterInputConnection(&Collection)
29 Вызывает RegisterOutputConnection(&Collection)
```

<a id="sym-249179"></a>

## FCloseGeometryOnCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionProcessingNodes.h, строка 32 · prototype

```
void FCloseGeometryOnCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248206)

<a id="sym-249180"></a>

## UE::Dataflow::GeometryCollectionProcessingNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionProcessingNodes.h, строка 37 · prototype

```
void UE::Dataflow::GeometryCollectionProcessingNodes()
```

[Разбор связанной реализации](symbols-0249.md#sym-248205)

<a id="sym-249181"></a>

## FFilterPointSetWithMeshDataflowNode::FFilterPointSetWithMeshDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 46 · prototype

```
FFilterPointSetWithMeshDataflowNode::FFilterPointSetWithMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248219)

<a id="sym-249182"></a>

## FFilterPointSetWithMeshDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 84 · prototype

```
void FFilterPointSetWithMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248220)

<a id="sym-249183"></a>

## FFilterPointSetWithMeshDataflowNode_v2::FFilterPointSetWithMeshDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 97 · prototype

```
FFilterPointSetWithMeshDataflowNode_v2::FFilterPointSetWithMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248223)

<a id="sym-249184"></a>

## FFilterPointSetWithMeshDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 134 · prototype

```
void FFilterPointSetWithMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248224)

<a id="sym-249185"></a>

## FUniformPointSamplingDataflowNode::FUniformPointSamplingDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 184 · function

```
FUniformPointSamplingDataflowNode::FUniformPointSamplingDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 184–196

```
185 Инициализирует — : FDataflowNode(InParam, InGuid)
187 Вызывает RegisterInputConnection(&TargetMesh)
188 Вызывает RegisterInputConnection(&SamplingRadius) .SetCanHidePin(true).SetPinIsHidden(true)
189 Вызывает RegisterInputConnection(&MaxNumSamples) .SetCanHidePin(true).SetPinIsHidden(true)
190 Вызывает RegisterInputConnection(&SubSampleDensity) .SetCanHidePin(true).SetPinIsHidden(true)
191 Вызывает RegisterInputConnection(&RandomSeed) .SetCanHidePin(true).SetPinIsHidden(true)
192 Вызывает RegisterOutputConnection(&SamplePoints)
193 Вызывает RegisterOutputConnection(&SampleTriangleIDs)
194 Вызывает RegisterOutputConnection(&SampleBarycentricCoords)
195 Вызывает RegisterOutputConnection(&NumSamplePoints)
```

<a id="sym-249186"></a>

## FUniformPointSamplingDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 198 · prototype

```
void FUniformPointSamplingDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248227)

<a id="sym-249187"></a>

## FUniformPointSamplingDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 249 · prototype

```
void FUniformPointSamplingDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248229)

<a id="sym-249188"></a>

## FUniformPointSamplingDataflowNode_v2::FUniformPointSamplingDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 252 · prototype

```
FUniformPointSamplingDataflowNode_v2::FUniformPointSamplingDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248228)

<a id="sym-249189"></a>

## FNonUniformPointSamplingDataflowNode::FNonUniformPointSamplingDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 318 · function

```
FNonUniformPointSamplingDataflowNode::FNonUniformPointSamplingDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 318–333

```
319 Инициализирует — : FDataflowNode(InParam, InGuid)
321 Вызывает RegisterInputConnection(&TargetMesh)
322 Вызывает RegisterInputConnection(&SamplingRadius) .SetCanHidePin(true).SetPinIsHidden(true)
323 Вызывает RegisterInputConnection(&MaxNumSamples) .SetCanHidePin(true).SetPinIsHidden(true)
324 Вызывает RegisterInputConnection(&SubSampleDensity) .SetCanHidePin(true).SetPinIsHidden(true)
325 Вызывает RegisterInputConnection(&RandomSeed) .SetCanHidePin(true).SetPinIsHidden(true)
326 Вызывает RegisterInputConnection(&MaxSamplingRadius) .SetCanHidePin(true).SetPinIsHidden(true)
327 Вызывает RegisterInputConnection(&SizeDistributionPower) .SetCanHidePin(true).SetPinIsHidden(true)
328 Вызывает RegisterOutputConnection(&SamplePoints)
329 Вызывает RegisterOutputConnection(&SampleRadii)
330 Вызывает RegisterOutputConnection(&SampleTriangleIDs)
331 Вызывает RegisterOutputConnection(&SampleBarycentricCoords)
332 Вызывает RegisterOutputConnection(&NumSamplePoints)
```

<a id="sym-249190"></a>

## FNonUniformPointSamplingDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 335 · prototype

```
void FNonUniformPointSamplingDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248230)

<a id="sym-249191"></a>

## FNonUniformPointSamplingDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 402 · prototype

```
void FNonUniformPointSamplingDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248232)

<a id="sym-249192"></a>

## FNonUniformPointSamplingDataflowNode_v2::FNonUniformPointSamplingDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 405 · prototype

```
FNonUniformPointSamplingDataflowNode_v2::FNonUniformPointSamplingDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248231)

<a id="sym-249193"></a>

## FVertexWeightedPointSamplingDataflowNode::FVertexWeightedPointSamplingDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 481 · function

```
FVertexWeightedPointSamplingDataflowNode::FVertexWeightedPointSamplingDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 481–497

```
482 Инициализирует — : FDataflowNode(InParam, InGuid)
484 Вызывает RegisterInputConnection(&TargetMesh)
485 Вызывает RegisterInputConnection(&VertexWeights)
486 Вызывает RegisterInputConnection(&SamplingRadius) .SetCanHidePin(true).SetPinIsHidden(true)
487 Вызывает RegisterInputConnection(&MaxNumSamples) .SetCanHidePin(true).SetPinIsHidden(true)
488 Вызывает RegisterInputConnection(&SubSampleDensity) .SetCanHidePin(true).SetPinIsHidden(true)
489 Вызывает RegisterInputConnection(&RandomSeed) .SetCanHidePin(true).SetPinIsHidden(true)
490 Вызывает RegisterInputConnection(&MaxSamplingRadius) .SetCanHidePin(true).SetPinIsHidden(true)
491 Вызывает RegisterInputConnection(&SizeDistributionPower) .SetCanHidePin(true).SetPinIsHidden(true)
492 Вызывает RegisterOutputConnection(&SamplePoints)
493 Вызывает RegisterOutputConnection(&SampleRadii)
494 Вызывает RegisterOutputConnection(&SampleTriangleIDs)
495 Вызывает RegisterOutputConnection(&SampleBarycentricCoords)
496 Вызывает RegisterOutputConnection(&NumSamplePoints)
```

<a id="sym-249194"></a>

## FVertexWeightedPointSamplingDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 499 · prototype

```
void FVertexWeightedPointSamplingDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248233)

<a id="sym-249195"></a>

## FVertexWeightedPointSamplingDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 576 · prototype

```
void FVertexWeightedPointSamplingDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248235)

<a id="sym-249196"></a>

## FVertexWeightedPointSamplingDataflowNode_v2::FVertexWeightedPointSamplingDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 579 · prototype

```
FVertexWeightedPointSamplingDataflowNode_v2::FVertexWeightedPointSamplingDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248234)

<a id="sym-249197"></a>

## FMeshMedialSkeletonSamplingDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 627 · prototype

```
void FMeshMedialSkeletonSamplingDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248237)

<a id="sym-249198"></a>

## FMeshMedialSkeletonSamplingDataflowNode::FMeshMedialSkeletonSamplingDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 630 · prototype

```
FMeshMedialSkeletonSamplingDataflowNode::FMeshMedialSkeletonSamplingDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248236)

<a id="sym-249199"></a>

## FMeshMedialSkeletonSamplingDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 679 · prototype

```
void FMeshMedialSkeletonSamplingDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248239)

<a id="sym-249200"></a>

## FMeshMedialSkeletonSamplingDataflowNode_v2::FMeshMedialSkeletonSamplingDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 682 · prototype

```
FMeshMedialSkeletonSamplingDataflowNode_v2::FMeshMedialSkeletonSamplingDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248238)

<a id="sym-249201"></a>

## FSimplifyMedialSkeletonDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 759 · prototype

```
void FSimplifyMedialSkeletonDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248241)

<a id="sym-249202"></a>

## FSimplifyMedialSkeletonDataflowNode::FSimplifyMedialSkeletonDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 762 · prototype

```
FSimplifyMedialSkeletonDataflowNode::FSimplifyMedialSkeletonDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248240)

<a id="sym-249203"></a>

## FSimplifyMedialSkeletonDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 837 · prototype

```
void FSimplifyMedialSkeletonDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248243)

<a id="sym-249204"></a>

## FSimplifyMedialSkeletonDataflowNode_v2::FSimplifyMedialSkeletonDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 840 · prototype

```
FSimplifyMedialSkeletonDataflowNode_v2::FSimplifyMedialSkeletonDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248242)

<a id="sym-249205"></a>

## FSubdivideMedialSkeletonDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 905 · prototype

```
void FSubdivideMedialSkeletonDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248245)

<a id="sym-249206"></a>

## FSubdivideMedialSkeletonDataflowNode::FSubdivideMedialSkeletonDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 908 · prototype

```
FSubdivideMedialSkeletonDataflowNode::FSubdivideMedialSkeletonDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248244)

<a id="sym-249207"></a>

## FSubdivideMedialSkeletonDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 962 · prototype

```
void FSubdivideMedialSkeletonDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248248)

<a id="sym-249208"></a>

## FSubdivideMedialSkeletonDataflowNode_v2::FSubdivideMedialSkeletonDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 965 · prototype

```
FSubdivideMedialSkeletonDataflowNode_v2::FSubdivideMedialSkeletonDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248247)

<a id="sym-249209"></a>

## UE::Dataflow::GeometryCollectionSamplingNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSamplingNodes.h, строка 970 · prototype

```
void UE::Dataflow::GeometryCollectionSamplingNodes()
```

[Разбор связанной реализации](symbols-0249.md#sym-248218)

<a id="sym-249210"></a>

## FCollectionTransformSelectionAllDataflowNode::FCollectionTransformSelectionAllDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 43 · function

```
FCollectionTransformSelectionAllDataflowNode::FCollectionTransformSelectionAllDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 43–49

```
44 Инициализирует — : FDataflowNode(InParam, InGuid)
46 Вызывает RegisterInputConnection(&Collection)
47 Вызывает RegisterOutputConnection(&Collection, &Collection)
48 Вызывает RegisterOutputConnection(&TransformSelection)
```

<a id="sym-249211"></a>

## FCollectionTransformSelectionAllDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 51 · prototype

```
void FCollectionTransformSelectionAllDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248254)

<a id="sym-249212"></a>

## FCollectionTransformSelectionSetOperationDataflowNode::FCollectionTransformSelectionSetOperationDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 101 · function

```
FCollectionTransformSelectionSetOperationDataflowNode::FCollectionTransformSelectionSetOperationDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 101–107

```
102 Инициализирует — : FDataflowNode(InParam, InGuid)
104 Вызывает RegisterInputConnection(&TransformSelectionA)
105 Вызывает RegisterInputConnection(&TransformSelectionB)
106 Вызывает RegisterOutputConnection(&TransformSelection, &TransformSelectionA)
```

<a id="sym-249213"></a>

## FCollectionTransformSelectionSetOperationDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 109 · prototype

```
void FCollectionTransformSelectionSetOperationDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248255)

<a id="sym-249214"></a>

## FCollectionTransformSelectionInfoDataflowNode::FCollectionTransformSelectionInfoDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 137 · function

```
FCollectionTransformSelectionInfoDataflowNode::FCollectionTransformSelectionInfoDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 137–143

```
138 Инициализирует — : FDataflowNode(InParam, InGuid)
140 Вызывает RegisterInputConnection(&TransformSelection)
141 Вызывает RegisterInputConnection(&Collection)
142 Вызывает RegisterOutputConnection(&String)
```

<a id="sym-249215"></a>

## FCollectionTransformSelectionInfoDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 145 · prototype

```
void FCollectionTransformSelectionInfoDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248258)

<a id="sym-249216"></a>

## FCollectionTransformSelectionNoneDataflowNode::FCollectionTransformSelectionNoneDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 170 · function

```
FCollectionTransformSelectionNoneDataflowNode::FCollectionTransformSelectionNoneDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 170–176

```
171 Инициализирует — : FDataflowNode(InParam, InGuid)
173 Вызывает RegisterInputConnection(&Collection)
174 Вызывает RegisterOutputConnection(&Collection, &Collection)
175 Вызывает RegisterOutputConnection(&TransformSelection)
```

<a id="sym-249217"></a>

## FCollectionTransformSelectionNoneDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 178 · prototype

```
void FCollectionTransformSelectionNoneDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248259)

<a id="sym-249218"></a>

## FCollectionTransformSelectionInvertDataflowNode::FCollectionTransformSelectionInvertDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 199 · function

```
FCollectionTransformSelectionInvertDataflowNode::FCollectionTransformSelectionInvertDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 199–204

```
200 Инициализирует — : FDataflowNode(InParam, InGuid)
202 Вызывает RegisterInputConnection(&TransformSelection)
203 Вызывает RegisterOutputConnection(&TransformSelection, &TransformSelection)
```

<a id="sym-249219"></a>

## FCollectionTransformSelectionInvertDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 206 · prototype

```
void FCollectionTransformSelectionInvertDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248260)

<a id="sym-249220"></a>

## FCollectionTransformSelectionRandomDataflowNode::FCollectionTransformSelectionRandomDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 243 · function

```
FCollectionTransformSelectionRandomDataflowNode::FCollectionTransformSelectionRandomDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 243–252

```
244 Инициализирует — : FDataflowNode(InParam, InGuid)
246 Записывает в RandomSeed значение FMath::FRandRange(-1e5, 1e5)
247 Вызывает RegisterInputConnection(&Collection)
248 Вызывает RegisterInputConnection(&RandomSeed)
249 Вызывает RegisterInputConnection(&RandomThreshold)
250 Вызывает RegisterOutputConnection(&Collection, &Collection)
251 Вызывает RegisterOutputConnection(&TransformSelection)
```

<a id="sym-249221"></a>

## FCollectionTransformSelectionRandomDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 254 · prototype

```
void FCollectionTransformSelectionRandomDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248261)

<a id="sym-249222"></a>

## FCollectionTransformSelectionRootDataflowNode::FCollectionTransformSelectionRootDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 279 · function

```
FCollectionTransformSelectionRootDataflowNode::FCollectionTransformSelectionRootDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 279–285

```
280 Инициализирует — : FDataflowNode(InParam, InGuid)
282 Вызывает RegisterInputConnection(&Collection)
283 Вызывает RegisterOutputConnection(&Collection, &Collection)
284 Вызывает RegisterOutputConnection(&TransformSelection)
```

<a id="sym-249223"></a>

## FCollectionTransformSelectionRootDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 287 · prototype

```
void FCollectionTransformSelectionRootDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248262)

<a id="sym-249224"></a>

## FCollectionTransformSelectionCustomDataflowNode::FCollectionTransformSelectionCustomDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 317 · function

```
FCollectionTransformSelectionCustomDataflowNode::FCollectionTransformSelectionCustomDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 317–324

```
318 Инициализирует — : FDataflowNode(InParam, InGuid)
320 Вызывает RegisterInputConnection(&Collection)
321 Вызывает RegisterInputConnection(&BoneIndicies)
322 Вызывает RegisterOutputConnection(&Collection, &Collection)
323 Вызывает RegisterOutputConnection(&TransformSelection)
```

<a id="sym-249225"></a>

## FCollectionTransformSelectionCustomDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 326 · prototype

```
void FCollectionTransformSelectionCustomDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248263)

<a id="sym-249226"></a>

## FCollectionTransformSelectionCustomDataflowNode_v2::FCollectionTransformSelectionCustomDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 355 · prototype

```
FCollectionTransformSelectionCustomDataflowNode_v2::FCollectionTransformSelectionCustomDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248264)

<a id="sym-249227"></a>

## FCollectionTransformSelectionCustomDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 357 · prototype

```
void FCollectionTransformSelectionCustomDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248265)

<a id="sym-249228"></a>

## FCollectionTransformSelectionFromIndexArrayDataflowNode::FCollectionTransformSelectionFromIndexArrayDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 385 · function

```
FCollectionTransformSelectionFromIndexArrayDataflowNode::FCollectionTransformSelectionFromIndexArrayDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 385–392

```
386 Инициализирует — : FDataflowNode(InParam, InGuid)
388 Вызывает RegisterInputConnection(&Collection)
389 Вызывает RegisterInputConnection(&BoneIndices)
390 Вызывает RegisterOutputConnection(&Collection, &Collection)
391 Вызывает RegisterOutputConnection(&TransformSelection)
```

<a id="sym-249229"></a>

## FCollectionTransformSelectionFromIndexArrayDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 394 · prototype

```
void FCollectionTransformSelectionFromIndexArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248266)

<a id="sym-249230"></a>

## FCollectionTransformSelectionParentDataflowNode::FCollectionTransformSelectionParentDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 419 · function

```
FCollectionTransformSelectionParentDataflowNode::FCollectionTransformSelectionParentDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 419–426

```
420 Инициализирует — : FDataflowNode(InParam, InGuid)
422 Вызывает RegisterInputConnection(&Collection)
423 Вызывает RegisterInputConnection(&TransformSelection)
424 Вызывает RegisterOutputConnection(&Collection, &Collection)
425 Вызывает RegisterOutputConnection(&TransformSelection, &TransformSelection)
```

<a id="sym-249231"></a>

## FCollectionTransformSelectionParentDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 428 · prototype

```
void FCollectionTransformSelectionParentDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248267)

<a id="sym-249232"></a>

## FCollectionTransformSelectionByPercentageDataflowNode::FCollectionTransformSelectionByPercentageDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 461 · function

```
FCollectionTransformSelectionByPercentageDataflowNode::FCollectionTransformSelectionByPercentageDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 461–469

```
462 Инициализирует — : FDataflowNode(InParam, InGuid)
464 Записывает в RandomSeed значение FMath::RandRange(-100000, 100000)
465 Вызывает RegisterInputConnection(&TransformSelection)
466 Вызывает RegisterInputConnection(&Percentage)
467 Вызывает RegisterInputConnection(&RandomSeed)
468 Вызывает RegisterOutputConnection(&TransformSelection, &TransformSelection)
```

<a id="sym-249233"></a>

## FCollectionTransformSelectionByPercentageDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 471 · prototype

```
void FCollectionTransformSelectionByPercentageDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248268)

<a id="sym-249234"></a>

## FCollectionTransformSelectionChildrenDataflowNode::FCollectionTransformSelectionChildrenDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 496 · function

```
FCollectionTransformSelectionChildrenDataflowNode::FCollectionTransformSelectionChildrenDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 496–503

```
497 Инициализирует — : FDataflowNode(InParam, InGuid)
499 Вызывает RegisterInputConnection(&Collection)
500 Вызывает RegisterInputConnection(&TransformSelection)
501 Вызывает RegisterOutputConnection(&Collection, &Collection)
502 Вызывает RegisterOutputConnection(&TransformSelection, &TransformSelection)
```

<a id="sym-249235"></a>

## FCollectionTransformSelectionChildrenDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 505 · prototype

```
void FCollectionTransformSelectionChildrenDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248269)

<a id="sym-249236"></a>

## FCollectionTransformSelectionSiblingsDataflowNode::FCollectionTransformSelectionSiblingsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 530 · function

```
FCollectionTransformSelectionSiblingsDataflowNode::FCollectionTransformSelectionSiblingsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 530–537

```
531 Инициализирует — : FDataflowNode(InParam, InGuid)
533 Вызывает RegisterInputConnection(&Collection)
534 Вызывает RegisterInputConnection(&TransformSelection)
535 Вызывает RegisterOutputConnection(&Collection, &Collection)
536 Вызывает RegisterOutputConnection(&TransformSelection, &TransformSelection)
```

<a id="sym-249237"></a>

## FCollectionTransformSelectionSiblingsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 539 · prototype

```
void FCollectionTransformSelectionSiblingsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248270)

<a id="sym-249238"></a>

## FCollectionTransformSelectionLevelDataflowNode::FCollectionTransformSelectionLevelDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 564 · function

```
FCollectionTransformSelectionLevelDataflowNode::FCollectionTransformSelectionLevelDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 564–571

```
565 Инициализирует — : FDataflowNode(InParam, InGuid)
567 Вызывает RegisterInputConnection(&Collection)
568 Вызывает RegisterInputConnection(&TransformSelection)
569 Вызывает RegisterOutputConnection(&Collection, &Collection)
570 Вызывает RegisterOutputConnection(&TransformSelection, &TransformSelection)
```

<a id="sym-249239"></a>

## FCollectionTransformSelectionLevelDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 573 · prototype

```
void FCollectionTransformSelectionLevelDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248271)

<a id="sym-249240"></a>

## FCollectionTransformSelectionTargetLevelDataflowNode::FCollectionTransformSelectionTargetLevelDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 606 · function

```
FCollectionTransformSelectionTargetLevelDataflowNode::FCollectionTransformSelectionTargetLevelDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 606–613

```
607 Инициализирует — : FDataflowNode(InParam, InGuid)
609 Вызывает RegisterInputConnection(&Collection)
610 Вызывает RegisterInputConnection(&TargetLevel)
611 Вызывает RegisterOutputConnection(&Collection, &Collection)
612 Вызывает RegisterOutputConnection(&TransformSelection)
```

<a id="sym-249241"></a>

## FCollectionTransformSelectionTargetLevelDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 615 · prototype

```
void FCollectionTransformSelectionTargetLevelDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248272)

<a id="sym-249242"></a>

## FCollectionTransformSelectionContactDataflowNode::FCollectionTransformSelectionContactDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 645 · function

```
FCollectionTransformSelectionContactDataflowNode::FCollectionTransformSelectionContactDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 645–652

```
646 Инициализирует — : FDataflowNode(InParam, InGuid)
648 Вызывает RegisterInputConnection(&Collection)
649 Вызывает RegisterInputConnection(&TransformSelection)
650 Вызывает RegisterOutputConnection(&Collection, &Collection)
651 Вызывает RegisterOutputConnection(&TransformSelection, &TransformSelection)
```

<a id="sym-249243"></a>

## FCollectionTransformSelectionContactDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 654 · prototype

```
void FCollectionTransformSelectionContactDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248273)

<a id="sym-249244"></a>

## FCollectionTransformSelectionLeafDataflowNode::FCollectionTransformSelectionLeafDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 679 · function

```
FCollectionTransformSelectionLeafDataflowNode::FCollectionTransformSelectionLeafDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 679–685

```
680 Инициализирует — : FDataflowNode(InParam, InGuid)
682 Вызывает RegisterInputConnection(&Collection)
683 Вызывает RegisterOutputConnection(&Collection, &Collection)
684 Вызывает RegisterOutputConnection(&TransformSelection)
```

<a id="sym-249245"></a>

## FCollectionTransformSelectionLeafDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 687 · prototype

```
void FCollectionTransformSelectionLeafDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248274)

<a id="sym-249246"></a>

## FCollectionTransformSelectionClusterDataflowNode::FCollectionTransformSelectionClusterDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 714 · function

```
FCollectionTransformSelectionClusterDataflowNode::FCollectionTransformSelectionClusterDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 714–720

```
715 Инициализирует — : FDataflowNode(InParam, InGuid)
717 Вызывает RegisterInputConnection(&Collection)
718 Вызывает RegisterOutputConnection(&Collection, &Collection)
719 Вызывает RegisterOutputConnection(&TransformSelection)
```

<a id="sym-249247"></a>

## FCollectionTransformSelectionClusterDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 722 · prototype

```
void FCollectionTransformSelectionClusterDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248275)

<a id="sym-249248"></a>

## FCollectionTransformSelectionClusterDataflowNode_v2::FCollectionTransformSelectionClusterDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 747 · function

```
FCollectionTransformSelectionClusterDataflowNode_v2::FCollectionTransformSelectionClusterDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 747–753

```
748 Инициализирует — : FDataflowNode(InParam, InGuid)
750 Вызывает RegisterInputConnection(&Collection)
751 Вызывает RegisterOutputConnection(&Collection, &Collection)
752 Вызывает RegisterOutputConnection(&TransformSelection)
```

<a id="sym-249249"></a>

## FCollectionTransformSelectionClusterDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 755 · prototype

```
void FCollectionTransformSelectionClusterDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248276)

<a id="sym-249250"></a>

## FSelectFloatArrayIndicesInRangeDataflowNode::FSelectFloatArrayIndicesInRangeDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 809 · function

```
FSelectFloatArrayIndicesInRangeDataflowNode::FSelectFloatArrayIndicesInRangeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 809–816

```
810 Инициализирует — : FDataflowNode(InParam, InGuid)
812 Вызывает RegisterInputConnection(&Values)
813 Вызывает RegisterInputConnection(&Min)
814 Вызывает RegisterInputConnection(&Max)
815 Вызывает RegisterOutputConnection(&Indices)
```

<a id="sym-249251"></a>

## FSelectFloatArrayIndicesInRangeDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 818 · prototype

```
void FSelectFloatArrayIndicesInRangeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248298)

<a id="sym-249252"></a>

## FCollectionTransformSelectionBySizeDataflowNode::FCollectionTransformSelectionBySizeDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 863 · function

```
FCollectionTransformSelectionBySizeDataflowNode::FCollectionTransformSelectionBySizeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 863–871

```
864 Инициализирует — : FDataflowNode(InParam, InGuid)
866 Вызывает RegisterInputConnection(&Collection)
867 Вызывает RegisterInputConnection(&SizeMin)
868 Вызывает RegisterInputConnection(&SizeMax)
869 Вызывает RegisterOutputConnection(&Collection, &Collection)
870 Вызывает RegisterOutputConnection(&TransformSelection)
```

<a id="sym-249253"></a>

## FCollectionTransformSelectionBySizeDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 873 · prototype

```
void FCollectionTransformSelectionBySizeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248277)

<a id="sym-249254"></a>

## FCollectionTransformSelectionByVolumeDataflowNode::FCollectionTransformSelectionByVolumeDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 914 · function

```
FCollectionTransformSelectionByVolumeDataflowNode::FCollectionTransformSelectionByVolumeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 914–922

```
915 Инициализирует — : FDataflowNode(InParam, InGuid)
917 Вызывает RegisterInputConnection(&Collection)
918 Вызывает RegisterInputConnection(&VolumeMin)
919 Вызывает RegisterInputConnection(&VolumeMax)
920 Вызывает RegisterOutputConnection(&Collection, &Collection)
921 Вызывает RegisterOutputConnection(&TransformSelection)
```

<a id="sym-249255"></a>

## FCollectionTransformSelectionByVolumeDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 924 · prototype

```
void FCollectionTransformSelectionByVolumeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248278)

<a id="sym-249256"></a>

## FCollectionTransformSelectionInBoxDataflowNode::FCollectionTransformSelectionInBoxDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 979 · function

```
FCollectionTransformSelectionInBoxDataflowNode::FCollectionTransformSelectionInBoxDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 979–987

```
980 Инициализирует — : FDataflowNode(InParam, InGuid)
982 Вызывает RegisterInputConnection(&Collection)
983 Вызывает RegisterInputConnection(&Box)
984 Вызывает RegisterInputConnection(&Transform)
985 Вызывает RegisterOutputConnection(&Collection, &Collection)
986 Вызывает RegisterOutputConnection(&TransformSelection)
```

<a id="sym-249257"></a>

## FCollectionTransformSelectionInBoxDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 989 · prototype

```
void FCollectionTransformSelectionInBoxDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248279)

<a id="sym-249258"></a>

## FCollectionTransformSelectionInBoxDataflowNode::CanDebugDrawViewMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 992 · prototype

```
bool FCollectionTransformSelectionInBoxDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248280)

<a id="sym-249259"></a>

## FCollectionTransformSelectionInBoxDataflowNode::DebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 993 · prototype

```
void FCollectionTransformSelectionInBoxDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248281)

<a id="sym-249260"></a>

## FCollectionTransformSelectionInSphereDataflowNode::FCollectionTransformSelectionInSphereDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1033 · function

```
FCollectionTransformSelectionInSphereDataflowNode::FCollectionTransformSelectionInSphereDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1033–1041

```
1034 Инициализирует — : FDataflowNode(InParam, InGuid)
1036 Вызывает RegisterInputConnection(&Collection)
1037 Вызывает RegisterInputConnection(&Sphere)
1038 Вызывает RegisterInputConnection(&Transform)
1039 Вызывает RegisterOutputConnection(&Collection, &Collection)
1040 Вызывает RegisterOutputConnection(&TransformSelection)
```

<a id="sym-249261"></a>

## FCollectionTransformSelectionInSphereDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1043 · prototype

```
void FCollectionTransformSelectionInSphereDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248294)

<a id="sym-249262"></a>

## FCollectionTransformSelectionInSphereDataflowNode::CanDebugDrawViewMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1046 · prototype

```
bool FCollectionTransformSelectionInSphereDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248295)

<a id="sym-249263"></a>

## FCollectionTransformSelectionInSphereDataflowNode::DebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1047 · prototype

```
void FCollectionTransformSelectionInSphereDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248296)

<a id="sym-249264"></a>

## FCollectionVertexSelectionByBoxDataflowNode::FCollectionVertexSelectionByBoxDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1064 · prototype

```
FCollectionVertexSelectionByBoxDataflowNode::FCollectionVertexSelectionByBoxDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248282)

<a id="sym-249265"></a>

## FCollectionVertexSelectionByBoxDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1083 · prototype

```
void FCollectionVertexSelectionByBoxDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248283)

<a id="sym-249266"></a>

## FCollectionVertexSelectionByBoxDataflowNode::CanDebugDrawViewMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1086 · prototype

```
bool FCollectionVertexSelectionByBoxDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248284)

<a id="sym-249267"></a>

## FCollectionVertexSelectionByBoxDataflowNode::DebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1087 · prototype

```
void FCollectionVertexSelectionByBoxDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248285)

<a id="sym-249268"></a>

## FCollectionVertexSelectionBySphereDataflowNode::FCollectionVertexSelectionBySphereDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1104 · prototype

```
FCollectionVertexSelectionBySphereDataflowNode::FCollectionVertexSelectionBySphereDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248286)

<a id="sym-249269"></a>

## FCollectionVertexSelectionBySphereDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1119 · prototype

```
void FCollectionVertexSelectionBySphereDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248287)

<a id="sym-249270"></a>

## FCollectionVertexSelectionBySphereDataflowNode::CanDebugDrawViewMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1122 · prototype

```
bool FCollectionVertexSelectionBySphereDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248288)

<a id="sym-249271"></a>

## FCollectionVertexSelectionBySphereDataflowNode::DebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1123 · prototype

```
void FCollectionVertexSelectionBySphereDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248289)

<a id="sym-249272"></a>

## FCollectionVertexSelectionByPlaneDataflowNode::FCollectionVertexSelectionByPlaneDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1139 · prototype

```
FCollectionVertexSelectionByPlaneDataflowNode::FCollectionVertexSelectionByPlaneDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248290)

<a id="sym-249273"></a>

## FCollectionVertexSelectionByPlaneDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1167 · prototype

```
void FCollectionVertexSelectionByPlaneDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248291)

<a id="sym-249274"></a>

## FCollectionVertexSelectionByPlaneDataflowNode::CanDebugDrawViewMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1170 · prototype

```
bool FCollectionVertexSelectionByPlaneDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248292)

<a id="sym-249275"></a>

## FCollectionVertexSelectionByPlaneDataflowNode::DebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1171 · prototype

```
void FCollectionVertexSelectionByPlaneDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248293)

<a id="sym-249276"></a>

## FCollectionTransformSelectionByFloatAttrDataflowNode::FCollectionTransformSelectionByFloatAttrDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1219 · function

```
FCollectionTransformSelectionByFloatAttrDataflowNode::FCollectionTransformSelectionByFloatAttrDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1219–1227

```
1220 Инициализирует — : FDataflowNode(InParam, InGuid)
1222 Вызывает RegisterInputConnection(&Collection)
1223 Вызывает RegisterInputConnection(&Min)
1224 Вызывает RegisterInputConnection(&Max)
1225 Вызывает RegisterOutputConnection(&Collection, &Collection)
1226 Вызывает RegisterOutputConnection(&TransformSelection)
```

<a id="sym-249277"></a>

## FCollectionTransformSelectionByFloatAttrDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1229 · prototype

```
void FCollectionTransformSelectionByFloatAttrDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248297)

<a id="sym-249278"></a>

## FCollectionTransformSelectionByIntAttrDataflowNode::FCollectionTransformSelectionByIntAttrDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1278 · function

```
FCollectionTransformSelectionByIntAttrDataflowNode::FCollectionTransformSelectionByIntAttrDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1278–1286

```
1279 Инициализирует — : FDataflowNode(InParam, InGuid)
1281 Вызывает RegisterInputConnection(&Collection)
1282 Вызывает RegisterInputConnection(&Min)
1283 Вызывает RegisterInputConnection(&Max)
1284 Вызывает RegisterOutputConnection(&Collection, &Collection)
1285 Вызывает RegisterOutputConnection(&TransformSelection)
```

<a id="sym-249279"></a>

## FCollectionTransformSelectionByIntAttrDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1288 · prototype

```
void FCollectionTransformSelectionByIntAttrDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248299)

<a id="sym-249280"></a>

## FCollectionVertexSelectionCustomDataflowNode::FCollectionVertexSelectionCustomDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1318 · function

```
FCollectionVertexSelectionCustomDataflowNode::FCollectionVertexSelectionCustomDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1318–1325

```
1319 Инициализирует — : FDataflowNode(InParam, InGuid)
1321 Вызывает RegisterInputConnection(&Collection)
1322 Вызывает RegisterInputConnection(&VertexIndicies)
1323 Вызывает RegisterOutputConnection(&Collection, &Collection)
1324 Вызывает RegisterOutputConnection(&VertexSelection)
```

<a id="sym-249281"></a>

## FCollectionVertexSelectionCustomDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1327 · prototype

```
void FCollectionVertexSelectionCustomDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248300)

<a id="sym-249282"></a>

## FCollectionFaceSelectionCustomDataflowNode::FCollectionFaceSelectionCustomDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1357 · function

```
FCollectionFaceSelectionCustomDataflowNode::FCollectionFaceSelectionCustomDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1357–1364

```
1358 Инициализирует — : FDataflowNode(InParam, InGuid)
1360 Вызывает RegisterInputConnection(&Collection)
1361 Вызывает RegisterInputConnection(&FaceIndicies)
1362 Вызывает RegisterOutputConnection(&Collection, &Collection)
1363 Вызывает RegisterOutputConnection(&FaceSelection)
```

<a id="sym-249283"></a>

## FCollectionFaceSelectionCustomDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1366 · prototype

```
void FCollectionFaceSelectionCustomDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248301)

<a id="sym-249284"></a>

## FCollectionSelectionConvertDataflowNode::FCollectionSelectionConvertDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1403 · function

```
FCollectionSelectionConvertDataflowNode::FCollectionSelectionConvertDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1403–1414

```
1404 Инициализирует — : FDataflowNode(InParam, InGuid)
1406 Вызывает RegisterInputConnection(&Collection)
1407 Вызывает RegisterInputConnection(&VertexSelection)
1408 Вызывает RegisterInputConnection(&FaceSelection)
1409 Вызывает RegisterInputConnection(&TransformSelection)
1410 Вызывает RegisterOutputConnection(&Collection, &Collection)
1411 Вызывает RegisterOutputConnection(&TransformSelection, &TransformSelection)
1412 Вызывает RegisterOutputConnection(&FaceSelection, &FaceSelection)
1413 Вызывает RegisterOutputConnection(&VertexSelection, &VertexSelection)
```

<a id="sym-249285"></a>

## FCollectionSelectionConvertDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1416 · prototype

```
void FCollectionSelectionConvertDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248302)

<a id="sym-249286"></a>

## FCollectionFaceSelectionInvertDataflowNode::FCollectionFaceSelectionInvertDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1437 · function

```
FCollectionFaceSelectionInvertDataflowNode::FCollectionFaceSelectionInvertDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1437–1442

```
1438 Инициализирует — : FDataflowNode(InParam, InGuid)
1440 Вызывает RegisterInputConnection(&FaceSelection)
1441 Вызывает RegisterOutputConnection(&FaceSelection, &FaceSelection)
```

<a id="sym-249287"></a>

## FCollectionFaceSelectionInvertDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1444 · prototype

```
void FCollectionFaceSelectionInvertDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248303)

<a id="sym-249288"></a>

## FCollectionVertexSelectionByPercentageDataflowNode::FCollectionVertexSelectionByPercentageDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1477 · function

```
FCollectionVertexSelectionByPercentageDataflowNode::FCollectionVertexSelectionByPercentageDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1477–1485

```
1478 Инициализирует — : FDataflowNode(InParam, InGuid)
1480 Записывает в RandomSeed значение FMath::RandRange(-100000, 100000)
1481 Вызывает RegisterInputConnection(&VertexSelection)
1482 Вызывает RegisterInputConnection(&Percentage)
1483 Вызывает RegisterInputConnection(&RandomSeed)
1484 Вызывает RegisterOutputConnection(&VertexSelection, &VertexSelection)
```

<a id="sym-249289"></a>

## FCollectionVertexSelectionByPercentageDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1487 · prototype

```
void FCollectionVertexSelectionByPercentageDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248304)

<a id="sym-249290"></a>

## FCollectionVertexSelectionSetOperationDataflowNode::FCollectionVertexSelectionSetOperationDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1520 · function

```
FCollectionVertexSelectionSetOperationDataflowNode::FCollectionVertexSelectionSetOperationDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1520–1526

```
1521 Инициализирует — : FDataflowNode(InParam, InGuid)
1523 Вызывает RegisterInputConnection(&VertexSelectionA)
1524 Вызывает RegisterInputConnection(&VertexSelectionB)
1525 Вызывает RegisterOutputConnection(&VertexSelection, &VertexSelectionA)
```

<a id="sym-249291"></a>

## FCollectionVertexSelectionSetOperationDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1528 · prototype

```
void FCollectionVertexSelectionSetOperationDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248305)

<a id="sym-249292"></a>

## UE::Dataflow::Private::GetAttributeFromEnumAsName

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1545 · function

```
FName UE::Dataflow::Private::GetAttributeFromEnumAsName(const ESelectionByAttrGroup Value)
```

AST · строки 1545–1549

```
1547 Объявляет — static const UEnum* SelectionByAttrGroupEnum = StaticEnum<ESelectionByAttrGroup>();
1548 Возвращает *SelectionByAttrGroupEnum->GetNameStringByValue((int64)Value)
```

<a id="sym-249293"></a>

## FCollectionSelectionByAttrDataflowNode::FCollectionSelectionByAttrDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1634 · function

```
FCollectionSelectionByAttrDataflowNode::FCollectionSelectionByAttrDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1634–1646

```
1635 Инициализирует — : FDataflowNode(InParam, InGuid)
1637 Вызывает RegisterInputConnection(&Collection)
1638 Вызывает RegisterInputConnection(&AttributeKey)
1639 Вызывает RegisterOutputConnection(&Collection, &Collection)
1640 Вызывает RegisterOutputConnection(&VertexSelection)
1641 Вызывает RegisterOutputConnection(&FaceSelection)
1642 Вызывает RegisterOutputConnection(&TransformSelection)
1643 Вызывает RegisterOutputConnection(&GeometrySelection)
1644 Вызывает RegisterOutputConnection(&MaterialSelection)
1645 Вызывает RegisterOutputConnection(&CurveSelection)
```

<a id="sym-249294"></a>

## FCollectionSelectionByAttrDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1648 · prototype

```
void FCollectionSelectionByAttrDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248307)

<a id="sym-249295"></a>

## FGeometrySelectionToVertexSelectionDataflowNode::FGeometrySelectionToVertexSelectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1679 · function

```
FGeometrySelectionToVertexSelectionDataflowNode::FGeometrySelectionToVertexSelectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1679–1685

```
1680 Инициализирует — : FDataflowNode(InParam, InGuid)
1682 Вызывает RegisterInputConnection(&Collection)
1683 Вызывает RegisterInputConnection(&GeometrySelection)
1684 Вызывает RegisterOutputConnection(&VertexSelection)
```

<a id="sym-249296"></a>

## FGeometrySelectionToVertexSelectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1688 · prototype

```
void FGeometrySelectionToVertexSelectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248308)

<a id="sym-249297"></a>

## FCollectionSelectionSetOperationDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1719 · prototype

```
void FCollectionSelectionSetOperationDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248310)

<a id="sym-249298"></a>

## FCollectionSelectionSetOperationDataflowNode::FCollectionSelectionSetOperationDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1722 · prototype

```
FCollectionSelectionSetOperationDataflowNode::FCollectionSelectionSetOperationDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248309)

<a id="sym-249299"></a>

## FCollectionSelectionInvertDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1742 · prototype

```
void FCollectionSelectionInvertDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248312)

<a id="sym-249300"></a>

## FCollectionSelectionInvertDataflowNode::FCollectionSelectionInvertDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1745 · prototype

```
FCollectionSelectionInvertDataflowNode::FCollectionSelectionInvertDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248311)

<a id="sym-249301"></a>

## FCollectionSelectInternalFacesDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1775 · prototype

```
void FCollectionSelectInternalFacesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248314)

<a id="sym-249302"></a>

## FCollectionSelectInternalFacesDataflowNode::FCollectionSelectInternalFacesDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1778 · prototype

```
FCollectionSelectInternalFacesDataflowNode::FCollectionSelectInternalFacesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248313)

<a id="sym-249303"></a>

## FCollectionSelectTransformStringDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1824 · prototype

```
void FCollectionSelectTransformStringDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248316)

<a id="sym-249304"></a>

## FCollectionSelectTransformStringDataflowNode::FCollectionSelectTransformStringDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1827 · prototype

```
FCollectionSelectTransformStringDataflowNode::FCollectionSelectTransformStringDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248315)

<a id="sym-249305"></a>

## FCollectionSetTransformStringValueDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1859 · prototype

```
void FCollectionSetTransformStringValueDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248318)

<a id="sym-249306"></a>

## FCollectionSetTransformStringValueDataflowNode::FCollectionSetTransformStringValueDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1862 · prototype

```
FCollectionSetTransformStringValueDataflowNode::FCollectionSetTransformStringValueDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248317)

<a id="sym-249307"></a>

## FGetNumElementsInSelectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1889 · prototype

```
void FGetNumElementsInSelectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248320)

<a id="sym-249308"></a>

## FGetNumElementsInSelectionDataflowNode::FGetNumElementsInSelectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1892 · prototype

```
FGetNumElementsInSelectionDataflowNode::FGetNumElementsInSelectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248319)

<a id="sym-249309"></a>

## FCollectionSelectionCustomDataflowNode::FCollectionSelectionCustomDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1921 · prototype

```
FCollectionSelectionCustomDataflowNode::FCollectionSelectionCustomDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248322)

<a id="sym-249310"></a>

## FCollectionSelectionCustomDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1924 · prototype

```
void FCollectionSelectionCustomDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248323)

<a id="sym-249311"></a>

## FCollectionSelectionConvertDataflowNode_v2::FCollectionSelectionConvertDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1954 · prototype

```
FCollectionSelectionConvertDataflowNode_v2::FCollectionSelectionConvertDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248324)

<a id="sym-249312"></a>

## FCollectionSelectionConvertDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1957 · prototype

```
void FCollectionSelectionConvertDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248325)

<a id="sym-249313"></a>

## FCollectionSelectionAllDataflowNode::FCollectionSelectionAllDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1982 · prototype

```
FCollectionSelectionAllDataflowNode::FCollectionSelectionAllDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248326)

<a id="sym-249314"></a>

## FCollectionSelectionAllDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 1985 · prototype

```
void FCollectionSelectionAllDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248327)

<a id="sym-249315"></a>

## FCollectionSelectionNoneDataflowNode::FCollectionSelectionNoneDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 2011 · prototype

```
FCollectionSelectionNoneDataflowNode::FCollectionSelectionNoneDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248328)

<a id="sym-249316"></a>

## FCollectionSelectionNoneDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 2014 · prototype

```
void FCollectionSelectionNoneDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248329)

<a id="sym-249317"></a>

## FCollectionSelectionRandomDataflowNode::FCollectionSelectionRandomDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 2052 · prototype

```
FCollectionSelectionRandomDataflowNode::FCollectionSelectionRandomDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248330)

<a id="sym-249318"></a>

## FCollectionSelectionRandomDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 2055 · prototype

```
void FCollectionSelectionRandomDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248331)

<a id="sym-249319"></a>

## FCollectionSelectionByPercentageDataflowNode::FCollectionSelectionByPercentageDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 2089 · prototype

```
FCollectionSelectionByPercentageDataflowNode::FCollectionSelectionByPercentageDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248332)

<a id="sym-249320"></a>

## FCollectionSelectionByPercentageDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 2092 · prototype

```
void FCollectionSelectionByPercentageDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248333)

<a id="sym-249321"></a>

## FCollectionSelectionByAttributeDataflowNode::FCollectionSelectionByAttributeDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 2131 · prototype

```
FCollectionSelectionByAttributeDataflowNode::FCollectionSelectionByAttributeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248334)

<a id="sym-249322"></a>

## FCollectionSelectionByAttributeDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 2134 · prototype

```
void FCollectionSelectionByAttributeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248335)

<a id="sym-249323"></a>

## FCollectionSelectionByPrimitiveDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 2184 · prototype

```
void FCollectionSelectionByPrimitiveDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248337)

<a id="sym-249324"></a>

## FCollectionSelectionByPrimitiveDataflowNode::CanDebugDrawViewMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 2187 · prototype

```
bool FCollectionSelectionByPrimitiveDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248338)

<a id="sym-249325"></a>

## FCollectionSelectionByPrimitiveDataflowNode::DebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 2188 · prototype

```
void FCollectionSelectionByPrimitiveDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248339)

<a id="sym-249326"></a>

## FCollectionSelectionByPrimitiveDataflowNode::FCollectionSelectionByPrimitiveDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 2192 · prototype

```
FCollectionSelectionByPrimitiveDataflowNode::FCollectionSelectionByPrimitiveDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248336)

<a id="sym-249327"></a>

## FCollectionSelectionByMeshDataflowNode::FCollectionSelectionByMeshDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 2220 · prototype

```
FCollectionSelectionByMeshDataflowNode::FCollectionSelectionByMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248340)

<a id="sym-249328"></a>

## FCollectionSelectionByMeshDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 2265 · prototype

```
void FCollectionSelectionByMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248341)

<a id="sym-249329"></a>

## FCollectionSelectionToAttributeDataflowNode::FCollectionSelectionToAttributeDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 2331 · prototype

```
FCollectionSelectionToAttributeDataflowNode::FCollectionSelectionToAttributeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248346)

<a id="sym-249330"></a>

## FCollectionSelectionToAttributeDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 2334 · prototype

```
void FCollectionSelectionToAttributeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248347)

<a id="sym-249331"></a>

## UE::Dataflow::GeometryCollectionSelectionNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSelectionNodes.h, строка 2341 · prototype

```
void UE::Dataflow::GeometryCollectionSelectionNodes()
```

[Разбор связанной реализации](symbols-0249.md#sym-248253)

<a id="sym-249332"></a>

## FSkeletalMeshToCollectionDataflowNode::FSkeletalMeshToCollectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSkeletalMeshToCollectionNode.h, строка 35 · function

```
FSkeletalMeshToCollectionDataflowNode::FSkeletalMeshToCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 35–40

```
36 Инициализирует — : FDataflowNode(InParam, InGuid)
38 Вызывает RegisterInputConnection(&SkeletalMesh)
39 Вызывает RegisterOutputConnection(&Collection)
```

<a id="sym-249333"></a>

## FSkeletalMeshToCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSkeletalMeshToCollectionNode.h, строка 42 · prototype

```
void FSkeletalMeshToCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248348)

<a id="sym-249334"></a>

## FCollectionToSkeletalMeshDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSkeletalMeshToCollectionNode.h, строка 65 · prototype

```
void FCollectionToSkeletalMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248350)

<a id="sym-249335"></a>

## FCollectionToSkeletalMeshDataflowNode::DebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSkeletalMeshToCollectionNode.h, строка 68 · prototype

```
void FCollectionToSkeletalMeshDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248351)

<a id="sym-249336"></a>

## FCollectionToSkeletalMeshDataflowNode::CanDebugDrawViewMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSkeletalMeshToCollectionNode.h, строка 69 · prototype

```
bool FCollectionToSkeletalMeshDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248352)

<a id="sym-249337"></a>

## FCollectionToSkeletalMeshDataflowNode::FCollectionToSkeletalMeshDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSkeletalMeshToCollectionNode.h, строка 73 · prototype

```
FCollectionToSkeletalMeshDataflowNode::FCollectionToSkeletalMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248349)

<a id="sym-249338"></a>

## FSkeletonToCollectionDataflowNode::FSkeletonToCollectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSkeletonToCollectionNode.h, строка 30 · function

```
FSkeletonToCollectionDataflowNode::FSkeletonToCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 30–35

```
31 Инициализирует — : FDataflowNode(InParam, InGuid)
33 Вызывает RegisterInputConnection(&Skeleton)
34 Вызывает RegisterOutputConnection(&Collection)
```

<a id="sym-249339"></a>

## FSkeletonToCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionSkeletonToCollectionNode.h, строка 37 · prototype

```
void FSkeletonToCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248353)

<a id="sym-249340"></a>

## FStaticMeshToCollectionDataflowNode_v2::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionStaticMeshToCollectionNode.h, строка 60 · prototype

```
void FStaticMeshToCollectionDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248356)

<a id="sym-249341"></a>

## FStaticMeshToCollectionDataflowNode_v2::FStaticMeshToCollectionDataflowNode_v2

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionStaticMeshToCollectionNode.h, строка 63 · prototype

```
FStaticMeshToCollectionDataflowNode_v2::FStaticMeshToCollectionDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248355)

<a id="sym-249342"></a>

## FStaticMeshToCollectionDataflowNode::FStaticMeshToCollectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionStaticMeshToCollectionNode.h, строка 109 · prototype

```
FStaticMeshToCollectionDataflowNode::FStaticMeshToCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248357)

<a id="sym-249343"></a>

## FStaticMeshToCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionStaticMeshToCollectionNode.h, строка 110 · prototype

```
void FStaticMeshToCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248358)

<a id="sym-249344"></a>

## UE::Dataflow::RegisterGeometryStaticMeshToCollectionNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionStaticMeshToCollectionNode.h, строка 115 · prototype

```
void UE::Dataflow::RegisterGeometryStaticMeshToCollectionNodes()
```

[Разбор связанной реализации](symbols-0249.md#sym-248354)

<a id="sym-249345"></a>

## FBakeTextureFromCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionTextureNodes.h, строка 164 · prototype

```
void FBakeTextureFromCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248361)

<a id="sym-249346"></a>

## FBakeTextureFromCollectionDataflowNode::FBakeTextureFromCollectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionTextureNodes.h, строка 167 · prototype

```
FBakeTextureFromCollectionDataflowNode::FBakeTextureFromCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248360)

<a id="sym-249347"></a>

## UE::Dataflow::RegisterGeometryCollectionTextureNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionTextureNodes.h, строка 172 · prototype

```
void UE::Dataflow::RegisterGeometryCollectionTextureNodes()
```

[Разбор связанной реализации](symbols-0249.md#sym-248359)

<a id="sym-249348"></a>

## FGeometryCollectionTransferVertexAttributeNode::FGeometryCollectionTransferVertexAttributeNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionTransferVertexAttributeNode.h, строка 148 · function

```
FGeometryCollectionTransferVertexAttributeNode::FGeometryCollectionTransferVertexAttributeNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 148–157

```
149 Инициализирует — : FDataflowNode(InParam, InGuid)
151 Вызывает RegisterInputConnection(&Collection)
152 Вызывает RegisterInputConnection(&FromCollection)
153 Вызывает RegisterInputConnection(&AttributeKey)
155 Вызывает RegisterOutputConnection(&Collection, &Collection)
156 Вызывает RegisterOutputConnection(&AttributeKey, &AttributeKey)
```

<a id="sym-249349"></a>

## FGeometryCollectionTransferVertexAttributeNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionTransferVertexAttributeNode.h, строка 161 · prototype

```
void FGeometryCollectionTransferVertexAttributeNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248383)

<a id="sym-249350"></a>

## FGeometryCollectionTransferVertexSkinWeightsNode::FGeometryCollectionTransferVertexSkinWeightsNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionTransferVertexAttributeNode.h, строка 225 · function

```
FGeometryCollectionTransferVertexSkinWeightsNode::FGeometryCollectionTransferVertexSkinWeightsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 225–231

```
226 Инициализирует — : FDataflowNode(InParam, InGuid)
228 Вызывает RegisterInputConnection(&Collection)
229 Вызывает RegisterInputConnection(&FromCollection)
230 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-249351"></a>

## FGeometryCollectionTransferVertexSkinWeightsNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionTransferVertexAttributeNode.h, строка 235 · prototype

```
void FGeometryCollectionTransferVertexSkinWeightsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248384)

<a id="sym-249352"></a>

## FGeometryCollectionSetKinematicVertexSelectionNode::FGeometryCollectionSetKinematicVertexSelectionNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionTransferVertexAttributeNode.h, строка 269 · function

```
FGeometryCollectionSetKinematicVertexSelectionNode::FGeometryCollectionSetKinematicVertexSelectionNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 269–275

```
270 Инициализирует — : FDataflowNode(InParam, InGuid)
272 Вызывает RegisterInputConnection(&Collection)
273 Вызывает RegisterInputConnection(&VertexSelection)
274 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-249353"></a>

## FGeometryCollectionSetKinematicVertexSelectionNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionTransferVertexAttributeNode.h, строка 279 · prototype

```
void FGeometryCollectionSetKinematicVertexSelectionNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248385)

<a id="sym-249354"></a>

## FTriangleBoundaryIndicesNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionTriangleBoundaryIndicesNode.h, строка 29 · prototype

```
void FTriangleBoundaryIndicesNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248387)

<a id="sym-249355"></a>

## FTriangleBoundaryIndicesNode::FTriangleBoundaryIndicesNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionTriangleBoundaryIndicesNode.h, строка 32 · prototype

```
FTriangleBoundaryIndicesNode::FTriangleBoundaryIndicesNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248386)

<a id="sym-249356"></a>

## FAddUVChannelDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUVNodes.h, строка 34 · prototype

```
void FAddUVChannelDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248390)

<a id="sym-249357"></a>

## FAddUVChannelDataflowNode::FAddUVChannelDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUVNodes.h, строка 37 · prototype

```
FAddUVChannelDataflowNode::FAddUVChannelDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248389)

<a id="sym-249358"></a>

## FAutoUnwrapUVDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUVNodes.h, строка 66 · prototype

```
void FAutoUnwrapUVDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248394)

<a id="sym-249359"></a>

## FAutoUnwrapUVDataflowNode::FAutoUnwrapUVDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUVNodes.h, строка 69 · prototype

```
FAutoUnwrapUVDataflowNode::FAutoUnwrapUVDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248393)

<a id="sym-249360"></a>

## FMergeUVIslandsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUVNodes.h, строка 108 · prototype

```
void FMergeUVIslandsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248392)

<a id="sym-249361"></a>

## FMergeUVIslandsDataflowNode::FMergeUVIslandsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUVNodes.h, строка 111 · prototype

```
FMergeUVIslandsDataflowNode::FMergeUVIslandsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248391)

<a id="sym-249362"></a>

## FBoxProjectUVDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUVNodes.h, строка 155 · prototype

```
void FBoxProjectUVDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248396)

<a id="sym-249363"></a>

## FBoxProjectUVDataflowNode::FBoxProjectUVDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUVNodes.h, строка 158 · prototype

```
FBoxProjectUVDataflowNode::FBoxProjectUVDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248395)

<a id="sym-249364"></a>

## UE::Dataflow::RegisterGeometryCollectionUVNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUVNodes.h, строка 163 · prototype

```
void UE::Dataflow::RegisterGeometryCollectionUVNodes()
```

[Разбор связанной реализации](symbols-0249.md#sym-248388)

<a id="sym-249365"></a>

## FMakeDataflowConvexDecompositionSettingsNode::FMakeDataflowConvexDecompositionSettingsNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 148 · prototype

```
FMakeDataflowConvexDecompositionSettingsNode::FMakeDataflowConvexDecompositionSettingsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248398)

<a id="sym-249366"></a>

## FMakeDataflowConvexDecompositionSettingsNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 150 · prototype

```
void FMakeDataflowConvexDecompositionSettingsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248399)

<a id="sym-249367"></a>

## FCreateLeafConvexHullsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 211 · prototype

```
void FCreateLeafConvexHullsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248404)

<a id="sym-249368"></a>

## FCreateLeafConvexHullsDataflowNode::CanDebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 213 · function

```
bool FCreateLeafConvexHullsDataflowNode::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 213–216

```
215 Возвращает true
```

<a id="sym-249369"></a>

## FCreateLeafConvexHullsDataflowNode::CanDebugDrawViewMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 217 · prototype

```
bool FCreateLeafConvexHullsDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248405)

<a id="sym-249370"></a>

## FCreateLeafConvexHullsDataflowNode::DebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 218 · prototype

```
void FCreateLeafConvexHullsDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248406)

<a id="sym-249371"></a>

## FCreateLeafConvexHullsDataflowNode::FCreateLeafConvexHullsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 222 · prototype

```
FCreateLeafConvexHullsDataflowNode::FCreateLeafConvexHullsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248403)

<a id="sym-249372"></a>

## FSetExternalCollisionsFromPrimitiveDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 274 · prototype

```
void FSetExternalCollisionsFromPrimitiveDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248414)

<a id="sym-249373"></a>

## FSetExternalCollisionsFromPrimitiveDataflowNode::CanDebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 277 · function

```
bool FSetExternalCollisionsFromPrimitiveDataflowNode::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 277–280

```
279 Возвращает true
```

<a id="sym-249374"></a>

## FSetExternalCollisionsFromPrimitiveDataflowNode::CanDebugDrawViewMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 281 · prototype

```
bool FSetExternalCollisionsFromPrimitiveDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248415)

<a id="sym-249375"></a>

## FSetExternalCollisionsFromPrimitiveDataflowNode::DebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 282 · prototype

```
void FSetExternalCollisionsFromPrimitiveDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248416)

<a id="sym-249376"></a>

## FSetExternalCollisionsFromPrimitiveDataflowNode::GetBoneSelection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 285 · prototype

```
void FSetExternalCollisionsFromPrimitiveDataflowNode::GetBoneSelection(UE::Dataflow::FContext & Context,const FManagedArrayCollection & InCollection,TArray<int32> & OutSelection) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248413)

<a id="sym-249377"></a>

## FSetExternalCollisionsFromPrimitiveDataflowNode::FSetExternalCollisionsFromPrimitiveDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 288 · prototype

```
FSetExternalCollisionsFromPrimitiveDataflowNode::FSetExternalCollisionsFromPrimitiveDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248407)

<a id="sym-249378"></a>

## FSimplifyConvexHullsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 335 · prototype

```
void FSimplifyConvexHullsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248418)

<a id="sym-249379"></a>

## FSimplifyConvexHullsDataflowNode::CanDebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 337 · function

```
bool FSimplifyConvexHullsDataflowNode::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 337–340

```
339 Возвращает true
```

<a id="sym-249380"></a>

## FSimplifyConvexHullsDataflowNode::CanDebugDrawViewMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 341 · prototype

```
bool FSimplifyConvexHullsDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248419)

<a id="sym-249381"></a>

## FSimplifyConvexHullsDataflowNode::DebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 342 · prototype

```
void FSimplifyConvexHullsDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248420)

<a id="sym-249382"></a>

## FSimplifyConvexHullsDataflowNode::FSimplifyConvexHullsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 345 · prototype

```
FSimplifyConvexHullsDataflowNode::FSimplifyConvexHullsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248417)

<a id="sym-249383"></a>

## FCreateNonOverlappingConvexHullsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 394 · prototype

```
void FCreateNonOverlappingConvexHullsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248422)

<a id="sym-249384"></a>

## FCreateNonOverlappingConvexHullsDataflowNode::CanDebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 396 · function

```
bool FCreateNonOverlappingConvexHullsDataflowNode::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 396–399

```
398 Возвращает true
```

<a id="sym-249385"></a>

## FCreateNonOverlappingConvexHullsDataflowNode::CanDebugDrawViewMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 400 · prototype

```
bool FCreateNonOverlappingConvexHullsDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248423)

<a id="sym-249386"></a>

## FCreateNonOverlappingConvexHullsDataflowNode::DebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 401 · prototype

```
void FCreateNonOverlappingConvexHullsDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248424)

<a id="sym-249387"></a>

## FCreateNonOverlappingConvexHullsDataflowNode::FCreateNonOverlappingConvexHullsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 404 · prototype

```
FCreateNonOverlappingConvexHullsDataflowNode::FCreateNonOverlappingConvexHullsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248421)

<a id="sym-249388"></a>

## FCreateNegativeSpaceSphereCovering::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 476 · prototype

```
void FCreateNegativeSpaceSphereCovering::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248431)

<a id="sym-249389"></a>

## FCreateNegativeSpaceSphereCovering::CanDebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 478 · function

```
bool FCreateNegativeSpaceSphereCovering::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 478–481

```
480 Возвращает true
```

<a id="sym-249390"></a>

## FCreateNegativeSpaceSphereCovering::CanDebugDrawViewMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 482 · prototype

```
bool FCreateNegativeSpaceSphereCovering::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248432)

<a id="sym-249391"></a>

## FCreateNegativeSpaceSphereCovering::DebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 483 · prototype

```
void FCreateNegativeSpaceSphereCovering::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248433)

<a id="sym-249392"></a>

## FCreateNegativeSpaceSphereCovering::FCreateNegativeSpaceSphereCovering

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 487 · prototype

```
FCreateNegativeSpaceSphereCovering::FCreateNegativeSpaceSphereCovering(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248430)

<a id="sym-249393"></a>

## FGenerateClusterConvexHullsFromLeafHullsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 595 · prototype

```
void FGenerateClusterConvexHullsFromLeafHullsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248427)

<a id="sym-249394"></a>

## FGenerateClusterConvexHullsFromLeafHullsDataflowNode::CanDebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 597 · function

```
bool FGenerateClusterConvexHullsFromLeafHullsDataflowNode::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 597–600

```
599 Возвращает true
```

<a id="sym-249395"></a>

## FGenerateClusterConvexHullsFromLeafHullsDataflowNode::CanDebugDrawViewMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 601 · prototype

```
bool FGenerateClusterConvexHullsFromLeafHullsDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248428)

<a id="sym-249396"></a>

## FGenerateClusterConvexHullsFromLeafHullsDataflowNode::DebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 602 · prototype

```
void FGenerateClusterConvexHullsFromLeafHullsDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248429)

<a id="sym-249397"></a>

## FGenerateClusterConvexHullsFromLeafHullsDataflowNode::FGenerateClusterConvexHullsFromLeafHullsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 606 · prototype

```
FGenerateClusterConvexHullsFromLeafHullsDataflowNode::FGenerateClusterConvexHullsFromLeafHullsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248426)

<a id="sym-249398"></a>

## FGenerateClusterConvexHullsFromChildrenHullsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 712 · prototype

```
void FGenerateClusterConvexHullsFromChildrenHullsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248435)

<a id="sym-249399"></a>

## FGenerateClusterConvexHullsFromChildrenHullsDataflowNode::CanDebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 714 · function

```
bool FGenerateClusterConvexHullsFromChildrenHullsDataflowNode::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 714–717

```
716 Возвращает true
```

<a id="sym-249400"></a>

## FGenerateClusterConvexHullsFromChildrenHullsDataflowNode::CanDebugDrawViewMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 718 · prototype

```
bool FGenerateClusterConvexHullsFromChildrenHullsDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248436)

<a id="sym-249401"></a>

## FGenerateClusterConvexHullsFromChildrenHullsDataflowNode::DebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 719 · prototype

```
void FGenerateClusterConvexHullsFromChildrenHullsDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248437)

<a id="sym-249402"></a>

## FGenerateClusterConvexHullsFromChildrenHullsDataflowNode::FGenerateClusterConvexHullsFromChildrenHullsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 723 · prototype

```
FGenerateClusterConvexHullsFromChildrenHullsDataflowNode::FGenerateClusterConvexHullsFromChildrenHullsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248434)

<a id="sym-249403"></a>

## FClearConvexHullsDataflowNode::FClearConvexHullsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 744 · function

```
FClearConvexHullsDataflowNode::FClearConvexHullsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 744–751

```
745 Инициализирует — : FDataflowNode(InParam, InGuid)
747 Вызывает RegisterInputConnection(&Collection)
748 Вызывает RegisterInputConnection(&TransformSelection)
750 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-249404"></a>

## FClearConvexHullsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 753 · prototype

```
void FClearConvexHullsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248443)

<a id="sym-249405"></a>

## FCopyConvexHullsFromRootDataflowNode::FCopyConvexHullsFromRootDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 765 · prototype

```
FCopyConvexHullsFromRootDataflowNode::FCopyConvexHullsFromRootDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248441)

<a id="sym-249406"></a>

## FCopyConvexHullsFromRootDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 789 · prototype

```
void FCopyConvexHullsFromRootDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248442)

<a id="sym-249407"></a>

## FCopyConvexHullsFromRootDataflowNode::CanDebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 791 · function

```
bool FCopyConvexHullsFromRootDataflowNode::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 791–794

```
793 Возвращает true
```

<a id="sym-249408"></a>

## FCopyConvexHullsFromRootDataflowNode::CanDebugDrawViewMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 795 · prototype

```
bool FCopyConvexHullsFromRootDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248439)

<a id="sym-249409"></a>

## FCopyConvexHullsFromRootDataflowNode::DebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 796 · prototype

```
void FCopyConvexHullsFromRootDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248440)

<a id="sym-249410"></a>

## FMergeConvexHullsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 895 · prototype

```
void FMergeConvexHullsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248444)

<a id="sym-249411"></a>

## FMergeConvexHullsDataflowNode::CanDebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 897 · function

```
bool FMergeConvexHullsDataflowNode::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 897–900

```
899 Возвращает true
```

<a id="sym-249412"></a>

## FMergeConvexHullsDataflowNode::CanDebugDrawViewMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 901 · prototype

```
bool FMergeConvexHullsDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248445)

<a id="sym-249413"></a>

## FMergeConvexHullsDataflowNode::DebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 902 · prototype

```
void FMergeConvexHullsDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248446)

<a id="sym-249414"></a>

## FMergeConvexHullsDataflowNode::FMergeConvexHullsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 905 · prototype

```
FMergeConvexHullsDataflowNode::FMergeConvexHullsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248438)

<a id="sym-249415"></a>

## FUpdateVolumeAttributesDataflowNode::FUpdateVolumeAttributesDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 924 · prototype

```
FUpdateVolumeAttributesDataflowNode::FUpdateVolumeAttributesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248447)

<a id="sym-249416"></a>

## FUpdateVolumeAttributesDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 926 · prototype

```
void FUpdateVolumeAttributesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248448)

<a id="sym-249417"></a>

## FComputeVolumeStatsDataflowNode::FComputeVolumeStatsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 939 · prototype

```
FComputeVolumeStatsDataflowNode::FComputeVolumeStatsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248451)

<a id="sym-249418"></a>

## FComputeVolumeStatsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 971 · prototype

```
void FComputeVolumeStatsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248452)

<a id="sym-249419"></a>

## FGetConvexHullVolumeDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 1014 · prototype

```
void FGetConvexHullVolumeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248454)

<a id="sym-249420"></a>

## FGetConvexHullVolumeDataflowNode::CanDebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 1016 · function

```
bool FGetConvexHullVolumeDataflowNode::CanDebugDraw() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1016–1019

```
1018 Возвращает true
```

<a id="sym-249421"></a>

## FGetConvexHullVolumeDataflowNode::CanDebugDrawViewMode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 1020 · prototype

```
bool FGetConvexHullVolumeDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248458)

<a id="sym-249422"></a>

## FGetConvexHullVolumeDataflowNode::DebugDraw

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 1021 · prototype

```
void FGetConvexHullVolumeDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248459)

<a id="sym-249423"></a>

## FGetConvexHullVolumeDataflowNode::FGetConvexHullVolumeDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 1024 · prototype

```
FGetConvexHullVolumeDataflowNode::FGetConvexHullVolumeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248453)

<a id="sym-249424"></a>

## FFixTinyGeoDataflowNode::FFixTinyGeoDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 1115 · function

```
FFixTinyGeoDataflowNode::FFixTinyGeoDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1115–1122

```
1116 Инициализирует — : FDataflowNode(InParam, InGuid)
1118 Вызывает RegisterInputConnection(&Collection)
1119 Вызывает RegisterInputConnection(&TransformSelection)
1120 Вызывает RegisterInputConnection(&CollisionSampleSpacing)
1121 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-249425"></a>

## FFixTinyGeoDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 1124 · prototype

```
void FFixTinyGeoDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248460)

<a id="sym-249426"></a>

## FSplitIslandsDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 1156 · prototype

```
void FSplitIslandsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248462)

<a id="sym-249427"></a>

## FSplitIslandsDataflowNode::FSplitIslandsDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 1159 · prototype

```
FSplitIslandsDataflowNode::FSplitIslandsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248461)

<a id="sym-249428"></a>

## FRecomputeNormalsInGeometryCollectionDataflowNode::FRecomputeNormalsInGeometryCollectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 1198 · function

```
FRecomputeNormalsInGeometryCollectionDataflowNode::FRecomputeNormalsInGeometryCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1198–1204

```
1199 Инициализирует — : FDataflowNode(InParam, InGuid)
1201 Вызывает RegisterInputConnection(&Collection)
1202 Вызывает RegisterInputConnection(&TransformSelection)
1203 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-249429"></a>

## FRecomputeNormalsInGeometryCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 1206 · prototype

```
void FRecomputeNormalsInGeometryCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248463)

<a id="sym-249430"></a>

## FResampleGeometryCollectionDataflowNode::FResampleGeometryCollectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 1247 · function

```
FResampleGeometryCollectionDataflowNode::FResampleGeometryCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1247–1254

```
1248 Инициализирует — : FDataflowNode(InParam, InGuid)
1250 Вызывает RegisterInputConnection(&Collection)
1251 Вызывает RegisterInputConnection(&TransformSelection)
1252 Вызывает RegisterInputConnection(&CollisionSampleSpacing)
1253 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-249431"></a>

## FResampleGeometryCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 1256 · prototype

```
void FResampleGeometryCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248464)

<a id="sym-249432"></a>

## FValidateGeometryCollectionDataflowNode::FValidateGeometryCollectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 1288 · function

```
FValidateGeometryCollectionDataflowNode::FValidateGeometryCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 1288–1293

```
1289 Инициализирует — : FDataflowNode(InParam, InGuid)
1291 Вызывает RegisterInputConnection(&Collection)
1292 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-249433"></a>

## FValidateGeometryCollectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 1295 · prototype

```
void FValidateGeometryCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248465)

<a id="sym-249434"></a>

## UE::Dataflow::GeometryCollectionUtilityNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtilityNodes.h, строка 1300 · prototype

```
void UE::Dataflow::GeometryCollectionUtilityNodes()
```

[Разбор связанной реализации](symbols-0249.md#sym-248397)

<a id="sym-249435"></a>

## UE::Dataflow::Utils::DebugDrawProximity

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtils.h, строка 20 · prototype

```
void UE::Dataflow::Utils::DebugDrawProximity(IDataflowDebugDrawInterface & DataflowRenderingInterface,const FManagedArrayCollection & Collection,const FLinearColor Color,const float LineWidthMultiplier,const float CenterSize,const FLinearColor CenterColor,const bool bRandomizeColor,const int32 ColorRandomSeed)
```

[Разбор связанной реализации](symbols-0249.md#sym-248466)

<a id="sym-249436"></a>

## UE::Dataflow::Utils::GetColorByLevel

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtils.h, строка 29 · prototype

```
FLinearColor UE::Dataflow::Utils::GetColorByLevel(const FManagedArrayCollection & InCollection,int32 InLevel)
```

[Разбор связанной реализации](symbols-0249.md#sym-248468)

<a id="sym-249437"></a>

## UE::Dataflow::Utils::ParseIndicesStr

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionUtils.h, строка 36 · prototype

```
bool UE::Dataflow::Utils::ParseIndicesStr(const FString & InFramesString,TArray<int32> & OutIndices,uint32 & OutErrorCode)
```

[Разбор связанной реализации](symbols-0249.md#sym-248469)

Комментарий исходника

```
e.g. "0, 2, 5-10, 12-15"
```

<a id="sym-249438"></a>

## FGeometryCollectionVertexScalarToVertexIndicesNode::FGeometryCollectionVertexScalarToVertexIndicesNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionVertexScalarToVertexIndicesNode.h, строка 38 · prototype

```
FGeometryCollectionVertexScalarToVertexIndicesNode::FGeometryCollectionVertexScalarToVertexIndicesNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0249.md#sym-248470)

<a id="sym-249439"></a>

## FGeometryCollectionVertexScalarToVertexIndicesNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionVertexScalarToVertexIndicesNode.h, строка 42 · prototype

```
void FGeometryCollectionVertexScalarToVertexIndicesNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248471)

<a id="sym-249440"></a>

## FTransformCollectionAttributeDataflowNode::FTransformCollectionAttributeDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionVerticesNodes.h, строка 41 · function

```
FTransformCollectionAttributeDataflowNode::FTransformCollectionAttributeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 41–47

```
42 Инициализирует — : FDataflowNode(InParam, InGuid)
44 Вызывает RegisterInputConnection(&TransformIn)
45 Вызывает RegisterInputConnection(&Collection)
46 Вызывает RegisterOutputConnection(&Collection)
```

<a id="sym-249441"></a>

## FTransformCollectionAttributeDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionVerticesNodes.h, строка 49 · prototype

```
void FTransformCollectionAttributeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248473)

<a id="sym-249442"></a>

## UE::Dataflow::GeometryCollectionVerticesNodes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/GeometryCollectionVerticesNodes.h, строка 54 · prototype

```
void UE::Dataflow::GeometryCollectionVerticesNodes()
```

[Разбор связанной реализации](symbols-0249.md#sym-248472)

<a id="sym-249443"></a>

## FSetVertexColorFromFloatArrayDataflowNode::FSetVertexColorFromFloatArrayDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/SetVertexColorFromFloatArrayNode.h, строка 40 · function

```
FSetVertexColorFromFloatArrayDataflowNode::FSetVertexColorFromFloatArrayDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 40–46

```
41 Инициализирует — : FDataflowNode(InParam, InGuid)
43 Вызывает RegisterInputConnection(&Collection)
44 Вызывает RegisterInputConnection(&FloatArray)
45 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-249444"></a>

## FSetVertexColorFromFloatArrayDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/SetVertexColorFromFloatArrayNode.h, строка 48 · prototype

```
void FSetVertexColorFromFloatArrayDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248547)

<a id="sym-249445"></a>

## FSetVertexColorFromVertexIndicesDataflowNode::FSetVertexColorFromVertexIndicesDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/SetVertexColorFromVertexIndicesNode.h, строка 33 · function

```
FSetVertexColorFromVertexIndicesDataflowNode::FSetVertexColorFromVertexIndicesDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 33–39

```
34 Инициализирует — : FDataflowNode(InParam, InGuid)
36 Вызывает RegisterInputConnection(&Collection)
37 Вызывает RegisterInputConnection(&VertexIndicesIn)
38 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-249446"></a>

## FSetVertexColorFromVertexIndicesDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/SetVertexColorFromVertexIndicesNode.h, строка 41 · prototype

```
void FSetVertexColorFromVertexIndicesDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248548)

<a id="sym-249447"></a>

## FSetVertexColorFromVertexSelectionDataflowNode::FSetVertexColorFromVertexSelectionDataflowNode

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/SetVertexColorFromVertexSelectionNode.h, строка 34 · function

```
FSetVertexColorFromVertexSelectionDataflowNode::FSetVertexColorFromVertexSelectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 34–40

```
35 Инициализирует — : FDataflowNode(InParam, InGuid)
37 Вызывает RegisterInputConnection(&Collection)
38 Вызывает RegisterInputConnection(&VertexSelection)
39 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-249448"></a>

## FSetVertexColorFromVertexSelectionDataflowNode::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionNodes/Public/Dataflow/SetVertexColorFromVertexSelectionNode.h, строка 42 · prototype

```
void FSetVertexColorFromVertexSelectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0249.md#sym-248550)

<a id="sym-249449"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionSequencerModule.cpp, строка 11 · prototype

```
IMPLEMENT_MODULE(FGeometryCollectionSequencerModule,GeometryCollectionSequencer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-249450"></a>

## AcquireGeometryCollectionFromObjectGuid

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 41 · function

```
UGeometryCollectionComponent * AcquireGeometryCollectionFromObjectGuid(const FGuid & Guid,TSharedPtr<ISequencer> SequencerPtr)
```

AST · строки 41–61

```
43 Объявляет — UObject* BoundObject = SequencerPtr.IsValid() ? SequencerPtr->FindSpawnedObjectOrTemplate(Guid) : nullptr;
45 Если (AActor* Actor = Cast<AActor>(BoundObject))
47   Перебор — for (UActorComponent* Component : Actor->GetComponents())
49     Если (UGeometryCollectionComponent* GeometryMeshComp = Cast<UGeometryCollectionComponent>(Component))
51       Возвращает GeometryMeshComp
55 Иначе
55   Если (UGeometryCollectionComponent* GeometryMeshComp = Cast<UGeometryCollectionComponent>(BoundObject))
57     Возвращает GeometryMeshComp
60 Возвращает nullptr
```

<a id="sym-249451"></a>

## FGeometryCollectionTrackSection::FGeometryCollectionTrackSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 64 · function

```
FGeometryCollectionTrackSection::FGeometryCollectionTrackSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 64–69

```
65 Инициализирует — : Section(*CastChecked<UMovieSceneGeometryCollectionSection>(&InSection)) , Sequencer(InSequencer) , InitialStartOffsetDuringResize(0) , InitialStartTimeDuringResize(0)
69 Пустое тело функции.
```

<a id="sym-249452"></a>

## FGeometryCollectionTrackSection::GetSectionObject

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 72 · function

```
UMovieSceneSection * FGeometryCollectionTrackSection::GetSectionObject()
```

Применяет унарный оператор & к Section и возвращает результат.

AST · строки 72–75

```
74 Возвращает &Section
```

<a id="sym-249453"></a>

## FGeometryCollectionTrackSection::GetSectionTitle

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 78 · function

```
FText FGeometryCollectionTrackSection::GetSectionTitle() const
```

AST · строки 78–89

```
80 Если (Section.Params.GeometryCollectionCache.ResolveObject() != nullptr )
82   Объявляет — UGeometryCollectionCache* GeometryCollectionCache = Cast<UGeometryCollectionCache>(Section.Params.GeometryCollectionCache.ResolveObject());
83   Если (GeometryCollectionCache)
85     Возвращает FText::FromString(GeometryCollectionCache->GetName())
88 Возвращает LOCTEXT("NoGeometryCollectionSection", "No GeometryCollection")
```

<a id="sym-249454"></a>

## FGeometryCollectionTrackSection::GetSectionHeight

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 92 · function

```
float FGeometryCollectionTrackSection::GetSectionHeight() const
```

AST · строки 92–95

```
94 Возвращает (float)GeometryCollectionEditorConstants::AnimationTrackHeight
```

<a id="sym-249455"></a>

## FGeometryCollectionTrackSection::OnPaintSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 98 · function

```
int32 FGeometryCollectionTrackSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

AST · строки 98–200

```
100 Объявляет — using namespace UE::Sequencer;
102 Объявляет — const ESlateDrawEffect DrawEffects = Painter.bParentEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
104 Объявляет — const FTimeToPixel& TimeToPixelConverter = Painter.GetTimeConverter();
106 Объявляет — int32 LayerId = Painter.PaintSectionBackground();
108 Объявляет — static const FSlateBrush* GenericDivider = FAppStyle::GetBrush("Sequencer.GenericDivider");
110 Если (!Section.HasStartFrame() || !Section.HasEndFrame())
112   Возвращает LayerId
115 Объявляет — FFrameRate TickResolution = TimeToPixelConverter.GetTickResolution();
118 Объявляет — float AnimPlayRate = FMath::IsNearlyZero(Section.Params.PlayRate) ? 1.0f : Section.Params.PlayRate;
119 Объявляет — float SeqLength = Section.Params.GetSequenceLength() - TickResolution.AsSeconds(Section.Params.StartFrameOffset + Section.Params.EndFrameOffset) / AnimPlayRate;
121 Если (!FMath::IsNearlyZero(SeqLength, KINDA_SMALL_NUMBER) && SeqLength > 0)
123   Объявляет — float MaxOffset = Section.GetRange().Size<FFrameTime>() / TickResolution;
124   Объявляет — float OffsetTime = SeqLength;
125   Объявляет — float StartTime = Section.GetInclusiveStartFrame() / TickResolution;
127   Цикл с условием — while (OffsetTime < MaxOffset)
129     Объявляет — float OffsetPixel = TimeToPixelConverter.SecondsToPixel(StartTime + OffsetTime) - TimeToPixelConverter.SecondsToPixel(StartTime);
131     Вызывает FSlateDrawElement::MakeBox( Painter.DrawElements, LayerId, Painter.SectionGeometry.MakeChild( FVector2D(2.f, Painter.SectionGeometry.Size.Y-2.f), FSlateLayoutTransform(FVector2D(OffsetPixel, 1.f)) ).ToPaintGeometry(), GenericDivider, DrawEffects )
142     Обновляет OffsetTime операцией += с SeqLength
146 Объявляет — TSharedPtr<ISequencer> SequencerPtr = Sequencer.Pin();
147 Если (Painter.bIsSelected && SequencerPtr.IsValid())
149   Объявляет — FFrameTime CurrentTime = SequencerPtr->GetLocalTime().Time;
150   Если (Section.GetRange().Contains(CurrentTime.FrameNumber) && Section.Params.GeometryCollectionCache.ResolveObject() != nullptr)
152     Объявляет — const float Time = TimeToPixelConverter.FrameToPixel(CurrentTime);
154     Объявляет — UGeometryCollectionComponent* GeometryCollection = Cast<UGeometryCollectionComponent>(Section.Params.GeometryCollectionCache.ResolveObject());
157     Объявляет — const float AnimTime = Section.MapTimeToAnimation(CurrentTime, TickResolution);
158     Объявляет — int32 FrameTime = 0;
159     Объявляет — FString FrameString = FString::FromInt(FrameTime);
161     Объявляет — const FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Bold", 10);
162     Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
163     Объявляет — FVector2D TextSize = FontMeasureService->Measure(FrameString, SmallLayoutFont);
166     Объявляет — static const float TextOffsetPx = 10.f;
167     Объявляет — bool bDrawLeft = (Painter.SectionGeometry.Size.X - Time) < (TextSize.X + 22.f) - TextOffsetPx;
168     Объявляет — float TextPosition = bDrawLeft ? Time - TextSize.X - TextOffsetPx : Time + TextOffsetPx;
170     Объявляет — const float MajorTickHeight = 9.0f;
171     Объявляет — FVector2D TextOffset(TextPosition, Painter.SectionGeometry.Size.Y - (MajorTickHeight + TextSize.Y));
173     Объявляет — const FLinearColor DrawColor = FAppStyle::GetSlateColor("SelectionColor").GetColor(FWidgetStyle());
174     Объявляет — const FVector2D BoxPadding = FVector2D(4.0f, 2.0f);
177     Вызывает FSlateDrawElement::MakeBox( Painter.DrawElements, LayerId + 5, Painter.SectionGeometry.ToPaintGeometry(TextSize + 2.0f * BoxPadding, FSlateLayoutTransform(TextOffset - BoxPadding)), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor::Black.CopyWithNewOpacity(0.5f) )
186     Вызывает FSlateDrawElement::MakeText( Painter.DrawElements, LayerId + 6, Painter.SectionGeometry.ToPaintGeometry(TextSize, FSlateLayoutTransform(TextOffset)), FrameString, SmallLayoutFont, DrawEffects, DrawColor )
199 Возвращает LayerId
```

<a id="sym-249456"></a>

## FGeometryCollectionTrackSection::BeginResizeSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 202 · function

```
void FGeometryCollectionTrackSection::BeginResizeSection()
```

AST · строки 202–206

```
204 Записывает в InitialStartOffsetDuringResize значение Section.Params.StartFrameOffset
205 Записывает в InitialStartTimeDuringResize значение Section.HasStartFrame() ? Section.GetInclusiveStartFrame() : 0
```

<a id="sym-249457"></a>

## FGeometryCollectionTrackSection::ResizeSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 208 · function

```
void FGeometryCollectionTrackSection::ResizeSection(ESequencerSectionResizeMode ResizeMode,FFrameNumber ResizeTime)
```

AST · строки 208–230

```
211 Если (ResizeMode == SSRM_LeadingEdge)
213   Объявляет — FFrameRate FrameRate = Section.GetTypedOuter<UMovieScene>()->GetTickResolution();
214   Объявляет — FFrameNumber StartOffset = FrameRate.AsFrameNumber((ResizeTime - InitialStartTimeDuringResize) / FrameRate * Section.Params.PlayRate);
216   Обновляет StartOffset операцией += с InitialStartOffsetDuringResize
219   Если (StartOffset < 0)
221     Записывает в ResizeTime значение ResizeTime - StartOffset
223     Записывает в StartOffset значение FFrameNumber(0)
226   Записывает в Section.Params.StartFrameOffset значение StartOffset
229 Вызывает ISequencerSection::ResizeSection(ResizeMode, ResizeTime)
```

<a id="sym-249458"></a>

## FGeometryCollectionTrackSection::BeginSlipSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 232 · function

```
void FGeometryCollectionTrackSection::BeginSlipSection()
```

Передаёт управление BeginResizeSection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает BeginResizeSection()
```

<a id="sym-249459"></a>

## FGeometryCollectionTrackSection::SlipSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 237 · function

```
void FGeometryCollectionTrackSection::SlipSection(FFrameNumber SlipTime)
```

AST · строки 237–255

```
239 Объявляет — FFrameRate FrameRate = Section.GetTypedOuter<UMovieScene>()->GetTickResolution();
240 Объявляет — FFrameNumber StartOffset = FrameRate.AsFrameNumber((SlipTime - InitialStartTimeDuringResize) / FrameRate * Section.Params.PlayRate);
242 Обновляет StartOffset операцией += с InitialStartOffsetDuringResize
245 Если (StartOffset < 0)
247   Записывает в SlipTime значение SlipTime - StartOffset
249   Записывает в StartOffset значение FFrameNumber(0)
252 Записывает в Section.Params.StartFrameOffset значение StartOffset
254 Вызывает ISequencerSection::SlipSection(SlipTime)
```

<a id="sym-249460"></a>

## FGeometryCollectionTrackSection::BeginDilateSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 257 · function

```
void FGeometryCollectionTrackSection::BeginDilateSection()
```

Выполняет присваивание Section.PreviousPlayRate из Section.Params.PlayRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 257–260

```
259 Записывает в Section.PreviousPlayRate значение Section.Params.PlayRate
```

<a id="sym-249461"></a>

## FGeometryCollectionTrackSection::DilateSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 261 · function

```
void FGeometryCollectionTrackSection::DilateSection(const TRange<FFrameNumber> & NewRange,float DilationFactor)
```

AST · строки 261–265

```
263 Записывает в Section.Params.PlayRate значение Section.PreviousPlayRate / DilationFactor
264 Вызывает Section.SetRange(NewRange)
```

<a id="sym-249462"></a>

## FGeometryCollectionTrackEditor::FGeometryCollectionTrackEditor

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 267 · function

```
FGeometryCollectionTrackEditor::FGeometryCollectionTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 267–269

```
268 Инициализирует — : FMovieSceneTrackEditor( InSequencer )
269 Пустое тело функции.
```

<a id="sym-249463"></a>

## FGeometryCollectionTrackEditor::CreateTrackEditor

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 272 · function

```
TSharedRef<ISequencerTrackEditor> FGeometryCollectionTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 272–275

```
274 Возвращает MakeShareable( new FGeometryCollectionTrackEditor( InSequencer ) )
```

<a id="sym-249464"></a>

## FGeometryCollectionTrackEditor::SupportsSequence

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 277 · function

```
bool FGeometryCollectionTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 277–287

```
279 Объявляет — ETrackSupport TrackSupported = InSequence ? InSequence->IsTrackSupported(UMovieSceneGeometryCollectionTrack::StaticClass()) : ETrackSupport::Default;
281 Если (TrackSupported == ETrackSupport::NotSupported)
283   Возвращает false
286 Возвращает (InSequence && InSequence->IsA(ULevelSequence::StaticClass())) || TrackSupported == ETrackSupport::Supported
```

<a id="sym-249465"></a>

## FGeometryCollectionTrackEditor::SupportsType

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 289 · function

```
bool FGeometryCollectionTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 289–292

```
291 Возвращает Type == UMovieSceneGeometryCollectionTrack::StaticClass()
```

<a id="sym-249466"></a>

## FGeometryCollectionTrackEditor::MakeSectionInterface

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 295 · function

```
TSharedRef<ISequencerSection> FGeometryCollectionTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 295–300

```
297 Вызывает check( SupportsType( SectionObject.GetOuter()->GetClass() ) )
299 Возвращает MakeShareable( new FGeometryCollectionTrackSection(SectionObject, GetSequencer()) )
```

<a id="sym-249467"></a>

## FGeometryCollectionTrackEditor::GetDisplayName

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 302 · function

```
FText FGeometryCollectionTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "GeometryCollectionTrackEditor_DisplayName", "Geometry Collection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает LOCTEXT("GeometryCollectionTrackEditor_DisplayName", "Geometry Collection")
```

<a id="sym-249468"></a>

## FGeometryCollectionTrackEditor::BuildObjectBindingTrackMenu

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 307 · function

```
void FGeometryCollectionTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

AST · строки 307–330

```
309 Если (ObjectClass->IsChildOf(UGeometryCollectionComponent::StaticClass()))
311   Перебор — for (const FGuid& ObjectBinding : ObjectBindings)
313     Объявляет — UGeometryCollectionComponent* GeomMeshComp = AcquireGeometryCollectionFromObjectGuid(ObjectBinding, GetSequencer());
315     Если (GeomMeshComp)
317       Объявляет — UMovieSceneTrack* Track = nullptr;
319       Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("Sequencer", "AddGeometryCollection", "Geometry Collection"), NSLOCTEXT("Sequencer", "AddGeometryCollectionTooltip", "Adds a Geometry Collection track."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FGeometryCollectionTrackEditor::BuildGeometryCollectionTrack, ObjectBinding, GeomMeshComp, Track) ) )
```

<a id="sym-249469"></a>

## FGeometryCollectionTrackEditor::BuildGeometryCollectionTrack

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 332 · function

```
void FGeometryCollectionTrackEditor::BuildGeometryCollectionTrack(FGuid ObjectBinding,UGeometryCollectionComponent * GeometryCollectionComponent,UMovieSceneTrack * Track)
```

AST · строки 332–345

```
334 Объявляет — TSharedPtr<ISequencer> SequencerPtr = GetSequencer();
336 Если (SequencerPtr.IsValid() && ObjectBinding.IsValid())
338   Объявляет — UObject* Object = SequencerPtr->FindSpawnedObjectOrTemplate(ObjectBinding);
339   Если (Object)
341     Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddGeometryCollection_Transaction", "Add Geometry Collection"));
342     Вызывает AnimatablePropertyChanged(FOnKeyProperty::CreateRaw(this, &FGeometryCollectionTrackEditor::AddKeyInternal, Object, GeometryCollectionComponent, Track))
```

<a id="sym-249470"></a>

## FGeometryCollectionTrackEditor::AddKeyInternal

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 347 · function

```
FKeyPropertyResult FGeometryCollectionTrackEditor::AddKeyInternal(FFrameNumber KeyTime,UObject * Object,UGeometryCollectionComponent * GeometryCollectionComponent,UMovieSceneTrack * Track)
```

AST · строки 347–377

```
349 Объявляет — FKeyPropertyResult KeyPropertyResult;
351 Объявляет — FFindOrCreateHandleResult HandleResult = FindOrCreateHandleToObject( Object );
352 Объявляет — FGuid ObjectHandle = HandleResult.Handle;
353 Обновляет KeyPropertyResult.bHandleCreated операцией |= с HandleResult.bWasCreated
354 Если (ObjectHandle.IsValid())
356   Если (!Track)
358     Записывает в Track значение AddTrack(GetSequencer()->GetFocusedMovieSceneSequence()->GetMovieScene(), ObjectHandle, UMovieSceneGeometryCollectionTrack::StaticClass(), NAME_None)
359     Записывает в KeyPropertyResult.bTrackCreated значение true
362   Если (ensure(Track))
364     Вызывает Track->Modify()
366     Объявляет — UMovieSceneSection* NewSection = Cast<UMovieSceneGeometryCollectionTrack>(Track)->AddNewAnimation( KeyTime, GeometryCollectionComponent );
367     Записывает в KeyPropertyResult.bTrackModified значение true
368     Вызывает KeyPropertyResult.SectionsCreated.Add(NewSection)
370     Вызывает GetSequencer()->EmptySelection()
371     Вызывает GetSequencer()->SelectSection(NewSection)
372     Вызывает GetSequencer()->ThrobSectionSelection()
376 Возвращает KeyPropertyResult
```

<a id="sym-249471"></a>

## FGeometryCollectionTrackEditor::BuildOutlinerEditWidget

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 380 · function

```
TSharedPtr<SWidget> FGeometryCollectionTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

AST · строки 380–404

```
382 Объявляет — UGeometryCollectionComponent* GeomMeshComp = AcquireGeometryCollectionFromObjectGuid(ObjectBinding, GetSequencer());
384 Если (GeomMeshComp)
386   Объявляет — TWeakPtr<ISequencer> WeakSequencer = GetSequencer();
388   Объявляет — auto SubMenuCallback = [this, ObjectBinding, Track, GeomMeshComp]() -> TSharedRef<SWidget> { FMenuBuilder MenuBuilder(true, nullptr); BuildGeometryCollectionTrack(ObjectBinding, GeomMeshComp, Track); return MenuBuilder.MakeWidget(); };
397   Возвращает UE::Sequencer::MakeAddButton(LOCTEXT("GeomCollectionText", "Geometry Collection"), FOnGetContent::CreateLambda(SubMenuCallback), Params.ViewModel)
399 Иначе
401   Возвращает TSharedPtr<SWidget>()
```

<a id="sym-249472"></a>

## FGeometryCollectionTrackEditor::BuildOutlinerEditWidget::__anon714e298a0102

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 389 · function

```
TSharedRef<SWidget> FGeometryCollectionTrackEditor::BuildOutlinerEditWidget::__anon714e298a0102()
```

Лямбда AST · строки 389–395

```
388 Захват лямбды — [this, ObjectBinding, Track, GeomMeshComp]
390 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
392 Вызывает BuildGeometryCollectionTrack(ObjectBinding, GeomMeshComp, Track)
394 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-249473"></a>

## FGeometryCollectionTrackEditor::GetIconBrush

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Private/GeometryCollectionTrackEditor.cpp, строка 406 · function

```
const FSlateBrush * FGeometryCollectionTrackEditor::GetIconBrush() const
```

AST · строки 406–409

```
408 Возвращает FSlateIconFinder::FindIconForClass(UGeometryCollectionComponent::StaticClass()).GetIcon()
```

<a id="sym-249474"></a>

## FGeometryCollectionSequencerModule::StartupModule

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionSequencerModule.h, строка 17 · function

```
void FGeometryCollectionSequencerModule::StartupModule()
```

AST · строки 17–23

```
20 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
21 Записывает в TrackEditorBindingHandle значение SequencerModule.RegisterTrackEditor(FOnCreateTrackEditor::CreateStatic(&FGeometryCollectionTrackEditor::CreateTrackEditor))
```

<a id="sym-249475"></a>

## FGeometryCollectionSequencerModule::ShutdownModule

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionSequencerModule.h, строка 25 · function

```
void FGeometryCollectionSequencerModule::ShutdownModule()
```

AST · строки 25–34

```
28 Объявляет — ISequencerModule* SequencerModulePtr = FModuleManager::Get().GetModulePtr<ISequencerModule>("Sequencer");
29 Если (SequencerModulePtr)
31   Вызывает SequencerModulePtr->UnRegisterTrackEditor(TrackEditorBindingHandle)
```

<a id="sym-249476"></a>

## FGeometryCollectionTrackEditor::FGeometryCollectionTrackEditor

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 33 · prototype

```
FGeometryCollectionTrackEditor::FGeometryCollectionTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0250.md#sym-249462)

Комментарий исходника

```
Constructor

@param InSequencer The sequencer instance to be used by this tool
```

<a id="sym-249477"></a>

## FGeometryCollectionTrackEditor::~FGeometryCollectionTrackEditor

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 36 · prototype

```
FGeometryCollectionTrackEditor::~FGeometryCollectionTrackEditor()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-249478"></a>

## FGeometryCollectionTrackEditor::CreateTrackEditor

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 44 · prototype

```
TSharedRef<ISequencerTrackEditor> FGeometryCollectionTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-0250.md#sym-249463)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer 

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-249479"></a>

## FGeometryCollectionTrackEditor::GetDisplayName

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 49 · prototype

```
FText FGeometryCollectionTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0250.md#sym-249467)

Комментарий исходника

```
ISequencerTrackEditor interface
```

<a id="sym-249480"></a>

## FGeometryCollectionTrackEditor::BuildObjectBindingTrackMenu

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 50 · prototype

```
void FGeometryCollectionTrackEditor::BuildObjectBindingTrackMenu(FMenuBuilder & MenuBuilder,const TArray<FGuid> & ObjectBindings,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-0250.md#sym-249468)

<a id="sym-249481"></a>

## FGeometryCollectionTrackEditor::MakeSectionInterface

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 51 · prototype

```
TSharedRef<ISequencerSection> FGeometryCollectionTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-0250.md#sym-249466)

<a id="sym-249482"></a>

## FGeometryCollectionTrackEditor::SupportsSequence

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 52 · prototype

```
bool FGeometryCollectionTrackEditor::SupportsSequence(UMovieSceneSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249464)

<a id="sym-249483"></a>

## FGeometryCollectionTrackEditor::SupportsType

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 53 · prototype

```
bool FGeometryCollectionTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249465)

<a id="sym-249484"></a>

## FGeometryCollectionTrackEditor::BuildOutlinerEditWidget

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 54 · prototype

```
TSharedPtr<SWidget> FGeometryCollectionTrackEditor::BuildOutlinerEditWidget(const FGuid & ObjectBinding,UMovieSceneTrack * Track,const FBuildEditWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0250.md#sym-249471)

<a id="sym-249485"></a>

## FGeometryCollectionTrackEditor::GetIconBrush

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 55 · prototype

```
const FSlateBrush * FGeometryCollectionTrackEditor::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0250.md#sym-249473)

<a id="sym-249486"></a>

## FGeometryCollectionTrackEditor::BuildGeometryCollectionTrack

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 59 · prototype

```
void FGeometryCollectionTrackEditor::BuildGeometryCollectionTrack(FGuid ObjectBinding,UGeometryCollectionComponent * GeometryCollectionComponent,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0250.md#sym-249469)

<a id="sym-249487"></a>

## FGeometryCollectionTrackEditor::AddKeyInternal

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 62 · prototype

```
FKeyPropertyResult FGeometryCollectionTrackEditor::AddKeyInternal(FFrameNumber KeyTime,UObject * Object,UGeometryCollectionComponent * GeometryCollectionComponent,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0250.md#sym-249470)

Комментарий исходника

```
Delegate for AnimatablePropertyChanged in AddKey
```

<a id="sym-249488"></a>

## FGeometryCollectionTrackSection::FGeometryCollectionTrackSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 74 · prototype

```
FGeometryCollectionTrackSection::FGeometryCollectionTrackSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0250.md#sym-249451)

Комментарий исходника

```
Constructor.
```

<a id="sym-249489"></a>

## FGeometryCollectionTrackSection::~FGeometryCollectionTrackSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 77 · prototype

```
FGeometryCollectionTrackSection::~FGeometryCollectionTrackSection()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-249490"></a>

## FGeometryCollectionTrackSection::GetSectionObject

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 83 · prototype

```
UMovieSceneSection * FGeometryCollectionTrackSection::GetSectionObject()
```

[Разбор связанной реализации](symbols-0250.md#sym-249452)

<a id="sym-249491"></a>

## FGeometryCollectionTrackSection::GetSectionTitle

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 84 · prototype

```
FText FGeometryCollectionTrackSection::GetSectionTitle() const
```

[Разбор связанной реализации](symbols-0250.md#sym-249453)

<a id="sym-249492"></a>

## FGeometryCollectionTrackSection::GetSectionHeight

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 85 · prototype

```
float FGeometryCollectionTrackSection::GetSectionHeight() const
```

[Разбор связанной реализации](symbols-0250.md#sym-249454)

<a id="sym-249493"></a>

## FGeometryCollectionTrackSection::OnPaintSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 86 · prototype

```
int32 FGeometryCollectionTrackSection::OnPaintSection(FSequencerSectionPainter & Painter) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249455)

<a id="sym-249494"></a>

## FGeometryCollectionTrackSection::BeginResizeSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 87 · prototype

```
void FGeometryCollectionTrackSection::BeginResizeSection()
```

[Разбор связанной реализации](symbols-0250.md#sym-249456)

<a id="sym-249495"></a>

## FGeometryCollectionTrackSection::ResizeSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 88 · prototype

```
void FGeometryCollectionTrackSection::ResizeSection(ESequencerSectionResizeMode ResizeMode,FFrameNumber ResizeTime)
```

[Разбор связанной реализации](symbols-0250.md#sym-249457)

<a id="sym-249496"></a>

## FGeometryCollectionTrackSection::BeginSlipSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 89 · prototype

```
void FGeometryCollectionTrackSection::BeginSlipSection()
```

[Разбор связанной реализации](symbols-0250.md#sym-249458)

<a id="sym-249497"></a>

## FGeometryCollectionTrackSection::SlipSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 90 · prototype

```
void FGeometryCollectionTrackSection::SlipSection(FFrameNumber SlipTime)
```

[Разбор связанной реализации](symbols-0250.md#sym-249459)

<a id="sym-249498"></a>

## FGeometryCollectionTrackSection::BeginDilateSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 91 · prototype

```
void FGeometryCollectionTrackSection::BeginDilateSection()
```

[Разбор связанной реализации](symbols-0250.md#sym-249460)

<a id="sym-249499"></a>

## FGeometryCollectionTrackSection::DilateSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionSequencer/Public/GeometryCollectionTrackEditor.h, строка 92 · prototype

```
void FGeometryCollectionTrackSection::DilateSection(const TRange<FFrameNumber> & NewRange,float DilationFactor)
```

[Разбор связанной реализации](symbols-0250.md#sym-249461)

<a id="sym-249500"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/GeometryCollectionTracksModule.cpp, строка 9 · function

```
IMPLEMENT_MODULE(FGeometryCollectionTracksModule,GeometryCollectionTracks)
```

Границы Ctags · строки 9–20

```
13 Ветка препроцессора — #if WITH_EDITOR
14   Объявляет — FGeometryCollectionSequencerModule& Module = FModuleManager::LoadModuleChecked<FGeometryCollectionSequencerModule>(TEXT("GeometryCollectionSequencer"));
18   Вызывает IGeometryCollectionComponentPlugin::Get()
```

<a id="sym-249501"></a>

## FGeometryCollectionTracksModule::ShutdownModule

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/GeometryCollectionTracksModule.cpp, строка 22 · function

```
void FGeometryCollectionTracksModule::ShutdownModule()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-249502"></a>

## FMovieSceneGeometryCollectionParams::FMovieSceneGeometryCollectionParams

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionSection.cpp, строка 20 · function

```
FMovieSceneGeometryCollectionParams::FMovieSceneGeometryCollectionParams()
```

AST · строки 20–23

```
22 Записывает в PlayRate значение 1.f
```

<a id="sym-249503"></a>

## UMovieSceneGeometryCollectionSection::UMovieSceneGeometryCollectionSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionSection.cpp, строка 25 · function

```
UMovieSceneGeometryCollectionSection::UMovieSceneGeometryCollectionSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–36

```
26 Инициализирует — : Super( ObjectInitializer )
28 Записывает в BlendType значение EMovieSceneBlendType::Absolute
29 Вызывает EvalOptions.EnableAndSetCompletionMode(EMovieSceneCompletionMode::RestoreState)
31 Ветка препроцессора — #if WITH_EDITOR
33   Записывает в PreviousPlayRate значение Params.PlayRate
```

<a id="sym-249504"></a>

## UMovieSceneGeometryCollectionSection::GetOffsetTime

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionSection.cpp, строка 38 · function

```
TOptional<FFrameTime> UMovieSceneGeometryCollectionSection::GetOffsetTime() const
```

AST · строки 38–41

```
40 Возвращает TOptional<FFrameTime>(Params.StartFrameOffset)
```

<a id="sym-249505"></a>

## UMovieSceneGeometryCollectionSection::MigrateFrameTimes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionSection.cpp, строка 43 · function

```
void UMovieSceneGeometryCollectionSection::MigrateFrameTimes(FFrameRate SourceRate,FFrameRate DestinationRate)
```

AST · строки 43–56

```
45 Если (Params.StartFrameOffset.Value > 0)
47   Объявляет — FFrameNumber NewStartFrameOffset = ConvertFrameTime(FFrameTime(Params.StartFrameOffset), SourceRate, DestinationRate).FloorToFrame();
48   Записывает в Params.StartFrameOffset значение NewStartFrameOffset
51 Если (Params.EndFrameOffset.Value > 0)
53   Объявляет — FFrameNumber NewEndFrameOffset = ConvertFrameTime(FFrameTime(Params.EndFrameOffset), SourceRate, DestinationRate).FloorToFrame();
54   Записывает в Params.EndFrameOffset значение NewEndFrameOffset
```

<a id="sym-249506"></a>

## UMovieSceneGeometryCollectionSection::GetSourceObject

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionSection.cpp, строка 58 · function

```
UObject * UMovieSceneGeometryCollectionSection::GetSourceObject() const
```

Возвращает результат Params.GeometryCollectionCache.ResolveObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает Params.GeometryCollectionCache.ResolveObject()
```

<a id="sym-249507"></a>

## GetStartOffsetAtTrimTime

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionSection.cpp, строка 63 · function

```
FFrameNumber GetStartOffsetAtTrimTime(FQualifiedFrameTime TrimTime,const FMovieSceneGeometryCollectionParams & Params,FFrameNumber StartFrame,FFrameRate FrameRate)
```

AST · строки 63–73

```
65 Объявляет — float AnimPlayRate = FMath::IsNearlyZero(Params.PlayRate) ? 1.0f : Params.PlayRate;
66 Объявляет — float AnimPosition = (TrimTime.Time - StartFrame) / TrimTime.Rate * AnimPlayRate;
67 Объявляет — float SeqLength = Params.GetSequenceLength() - FrameRate.AsSeconds(Params.StartFrameOffset + Params.EndFrameOffset) / AnimPlayRate;
69 Объявляет — FFrameNumber NewOffset = FrameRate.AsFrameNumber(FMath::Fmod(AnimPosition, SeqLength));
70 Обновляет NewOffset операцией += с Params.StartFrameOffset
72 Возвращает NewOffset
```

<a id="sym-249508"></a>

## UMovieSceneGeometryCollectionSection::GetAutoSizeRange

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionSection.cpp, строка 76 · function

```
TOptional<TRange<FFrameNumber>> UMovieSceneGeometryCollectionSection::GetAutoSizeRange() const
```

AST · строки 76–83

```
78 Объявляет — FFrameRate FrameRate = GetTypedOuter<UMovieScene>()->GetTickResolution();
80 Объявляет — FFrameTime AnimationLength = Params.GetSequenceLength() * FrameRate;
82 Возвращает TRange<FFrameNumber>(GetInclusiveStartFrame(), GetInclusiveStartFrame() + AnimationLength.FrameNumber)
```

<a id="sym-249509"></a>

## UMovieSceneGeometryCollectionSection::TrimSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionSection.cpp, строка 86 · function

```
void UMovieSceneGeometryCollectionSection::TrimSection(FQualifiedFrameTime TrimTime,bool bTrimLeft,bool bDeleteKeys)
```

AST · строки 86–101

```
88 Вызывает SetFlags(RF_Transactional)
90 Если (TryModify())
92   Если (bTrimLeft)
94     Объявляет — FFrameRate FrameRate = GetTypedOuter<UMovieScene>()->GetTickResolution();
96     Записывает в Params.StartFrameOffset значение HasStartFrame() ? GetStartOffsetAtTrimTime(TrimTime, Params, GetInclusiveStartFrame(), FrameRate) : 0
99   Вызывает Super::TrimSection(TrimTime, bTrimLeft, bDeleteKeys)
```

<a id="sym-249510"></a>

## UMovieSceneGeometryCollectionSection::SplitSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionSection.cpp, строка 103 · function

```
UMovieSceneSection * UMovieSceneGeometryCollectionSection::SplitSection(FQualifiedFrameTime SplitTime,bool bDeleteKeys)
```

AST · строки 103–122

```
105 Объявляет — const FFrameNumber InitialStartFrameOffset = Params.StartFrameOffset;
107 Объявляет — FFrameRate FrameRate = GetTypedOuter<UMovieScene>()->GetTickResolution();
109 Объявляет — const FFrameNumber NewOffset = HasStartFrame() ? GetStartOffsetAtTrimTime(SplitTime, Params, GetInclusiveStartFrame(), FrameRate) : 0;
111 Объявляет — UMovieSceneSection* NewSection = Super::SplitSection(SplitTime, bDeleteKeys);
112 Если (NewSection != nullptr)
114   Объявляет — UMovieSceneGeometryCollectionSection* NewGeometrySection = Cast<UMovieSceneGeometryCollectionSection>(NewSection);
115   Записывает в NewGeometrySection->Params.StartFrameOffset значение NewOffset
119 Записывает в Params.StartFrameOffset значение InitialStartFrameOffset
121 Возвращает NewSection
```

<a id="sym-249511"></a>

## UMovieSceneGeometryCollectionSection::GetSnapTimes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionSection.cpp, строка 125 · function

```
void UMovieSceneGeometryCollectionSection::GetSnapTimes(TArray<FFrameNumber> & OutSnapTimes,bool bGetSectionBorders) const
```

AST · строки 125–147

```
127 Вызывает Super::GetSnapTimes(OutSnapTimes, bGetSectionBorders)
129 Объявляет — const FFrameRate FrameRate = GetTypedOuter<UMovieScene>()->GetTickResolution();
130 Объявляет — const FFrameNumber StartFrame = GetInclusiveStartFrame();
131 Объявляет — const FFrameNumber EndFrame = GetExclusiveEndFrame() - 1;
133 Объявляет — const float AnimPlayRate = FMath::IsNearlyZero(Params.PlayRate) ? 1.0f : Params.PlayRate;
134 Объявляет — const float SeqLengthSeconds = Params.GetSequenceLength() - FrameRate.AsSeconds(Params.StartFrameOffset + Params.EndFrameOffset) / AnimPlayRate;
136 Объявляет — FFrameTime SequenceFrameLength = SeqLengthSeconds * FrameRate;
137 Если (SequenceFrameLength.FrameNumber > 1)
140   Объявляет — FFrameTime CurrentTime = StartFrame;
141   Цикл с условием — while (CurrentTime < EndFrame)
143     Вызывает OutSnapTimes.Add(CurrentTime.FrameNumber)
144     Обновляет CurrentTime операцией += с SequenceFrameLength
```

<a id="sym-249512"></a>

## UMovieSceneGeometryCollectionSection::MapTimeToAnimation

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionSection.cpp, строка 149 · function

```
float UMovieSceneGeometryCollectionSection::MapTimeToAnimation(FFrameTime InPosition,FFrameRate InTickResolution) const
```

AST · строки 149–153

```
151 Объявляет — FMovieSceneGeometryCollectionSectionTemplateParameters TemplateParams(Params, GetInclusiveStartFrame(), GetExclusiveEndFrame());
152 Возвращает TemplateParams.MapTimeToAnimation(InPosition, InTickResolution)
```

<a id="sym-249513"></a>

## UMovieSceneGeometryCollectionSection::PreEditChange

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionSection.cpp, строка 157 · function

```
void UMovieSceneGeometryCollectionSection::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 157–163

```
160 Записывает в PreviousPlayRate значение Params.PlayRate
162 Вызывает Super::PreEditChange(PropertyAboutToChange)
```

<a id="sym-249514"></a>

## UMovieSceneGeometryCollectionSection::PostEditChangeProperty

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionSection.cpp, строка 165 · function

```
void UMovieSceneGeometryCollectionSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 165–184

```
168 Если (PropertyChangedEvent.Property != nullptr && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FMovieSceneGeometryCollectionParams, PlayRate))
171   Объявляет — float NewPlayRate = Params.PlayRate;
173   Если (!FMath::IsNearlyZero(NewPlayRate))
175     Объявляет — float CurrentDuration = UE::MovieScene::DiscreteSize(GetRange());
176     Объявляет — float NewDuration = CurrentDuration * (PreviousPlayRate / NewPlayRate);
177     Вызывает SetEndFrame( GetInclusiveStartFrame() + FMath::FloorToInt(NewDuration) )
179     Записывает в PreviousPlayRate значение NewPlayRate
183 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-249515"></a>

## FPreAnimatedGeometryCollectionTokenProducer::CacheExistingState

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTemplate.cpp, строка 20 · function

```
IMovieScenePreAnimatedTokenPtr FPreAnimatedGeometryCollectionTokenProducer::CacheExistingState(UObject & Object) const
```

AST · строки 20–54

```
22 Операция — struct FToken : IMovieScenePreAnimatedToken { FToken(UGeometryCollectionComponent* InComponent) { // Cache any information about the UGeometryCollectionComponent you need to when we start evaluating, ie: // What is it's Cache's Cache Mode, or what is the Object Type. These get overriden when actual evaluation happens. OriginalCache = InComponent->CacheParameters.TargetCache; OriginalObjectType = InComponent->ObjectType; OriginalCachePlayback = InComponent->CachePlayback; OriginalCacheMode = InComponent->CacheParameters.CacheMode; } virtual void RestoreState(UObject& Object, const UE::MovieScene::FRestoreStateParams& Params) { // This is called after Sequencer tears down, or stops evaluating the section (depending on user settings). // Use this to restore any changes you made to the object. UGeometryCollectionComponent* Component = CastChecked<UGeometryCollectionComponent>(&Object); Component->CacheParameters.TargetCache = OriginalCache; Component->ObjectType = OriginalObjectType; Component->CacheParameters.CacheMode = OriginalCacheMode; Component->DesiredCacheTime = -1.f; // This resets the cache so it's no longer playing. Component->CachePlayback = true; // This has to be true for the Desired Cache Time to be read and set us backwards. } EObjectStateTypeEnum OriginalObjectType; UGeometryCollectionCache* OriginalCache; bool OriginalCachePlayback; EGeometryCollectionCacheType OriginalCacheMode; }
53 Возвращает FToken(CastChecked<UGeometryCollectionComponent>(&Object))
```

<a id="sym-249516"></a>

## FPreAnimatedGeometryCollectionTokenProducer::CacheExistingState::FToken::FToken

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTemplate.cpp, строка 24 · function

```
FPreAnimatedGeometryCollectionTokenProducer::CacheExistingState::FToken::FToken(UGeometryCollectionComponent * InComponent)
```

AST · строки 24–32

```
28 Записывает в OriginalCache значение InComponent->CacheParameters.TargetCache
29 Записывает в OriginalObjectType значение InComponent->ObjectType
30 Записывает в OriginalCachePlayback значение InComponent->CachePlayback
31 Записывает в OriginalCacheMode значение InComponent->CacheParameters.CacheMode
```

<a id="sym-249517"></a>

## FPreAnimatedGeometryCollectionTokenProducer::CacheExistingState::FToken::RestoreState

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTemplate.cpp, строка 34 · function

```
void FPreAnimatedGeometryCollectionTokenProducer::CacheExistingState::FToken::RestoreState(UObject & Object,const UE::MovieScene::FRestoreStateParams & Params)
```

AST · строки 34–45

```
38 Объявляет — UGeometryCollectionComponent* Component = CastChecked<UGeometryCollectionComponent>(&Object);
39 Записывает в Component->CacheParameters.TargetCache значение OriginalCache
40 Записывает в Component->ObjectType значение OriginalObjectType
41 Записывает в Component->CacheParameters.CacheMode значение OriginalCacheMode
42 Записывает в Component->DesiredCacheTime значение -1.f
43 Записывает в Component->CachePlayback значение true
```

<a id="sym-249518"></a>

## FPreAnimatedGeometryCollectionTokenProducer::GetAnimTypeID

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTemplate.cpp, строка 55 · function

```
FMovieSceneAnimTypeID FPreAnimatedGeometryCollectionTokenProducer::GetAnimTypeID()
```

AST · строки 55–58

```
57 Возвращает TMovieSceneAnimTypeID<FPreAnimatedGeometryCollectionTokenProducer>()
```

<a id="sym-249519"></a>

## FGeometryCollectionExecutionToken::FGeometryCollectionExecutionToken

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTemplate.cpp, строка 67 · function

```
FGeometryCollectionExecutionToken::FGeometryCollectionExecutionToken(const FMovieSceneGeometryCollectionSectionTemplateParameters & InParams)
```

AST · строки 67–69

```
67 Инициализирует — : Params(InParams)
69 Пустое тело функции.
```

<a id="sym-249520"></a>

## FGeometryCollectionExecutionToken::Execute

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTemplate.cpp, строка 72 · function

```
void FGeometryCollectionExecutionToken::Execute(const FMovieSceneContext & Context,const FMovieSceneEvaluationOperand & Operand,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST с фрагментами · строки 72–107

```
74 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_GeometryCollection_TokenExecute)
75 Перебор — for (TWeakObjectPtr<> WeakObject : Player.FindBoundObjects(Operand))
77   Объявляет — UGeometryCollectionComponent* GeometryCollectionComponent = Cast<UGeometryCollectionComponent>(WeakObject.Get());
78   Если (GeometryCollectionComponent)
80     Если (UGeometryCollectionCache* GeometryCollectionCache = Cast<UGeometryCollectionCache>(Params.GeometryCollectionCache.ResolveObject()))
83       Объявляет — const bool bIsValidCache = GeometryCollectionCache->CompatibleWithForPlayback(GeometryCollectionComponent->GetRestCollection());
84       Если (!bIsValidCache)
86         Вызывает UE_LOGF(LogMovieScene, Warning, "Unsupported Geometry Collection Cache (%ls) for Component (%ls), ignoring playback!", *GeometryCollectionCache->GetFullName(), *GeometryCollectionComponent->GetFullName())
87         Переходит к следующей итерации — continue;
90       Вызывает Player.SavePreAnimatedState(*GeometryCollectionComponent, FPreAnimatedGeometryCollectionTokenProducer::GetAnimTypeID(), FPreAnimatedGeometryCollectionTokenProducer())
94       Записывает в GeometryCollectionComponent->ObjectType значение EObjectStateTypeEnum::Chaos_Object_Kinematic
95       Записывает в GeometryCollectionComponent->CachePlayback значение true
96       Записывает в GeometryCollectionComponent->CacheParameters.CacheMode значение EGeometryCollectionCacheType::None
98       Записывает в GeometryCollectionComponent->CacheParameters.TargetCache значение GeometryCollectionCache
101       Объявляет — const float TimeInSeconds = Params.MapTimeToAnimation(Context.GetTime(), Context.GetFrameRate());
103       Записывает в GeometryCollectionComponent->DesiredCacheTime значение TimeInSeconds
```

<a id="sym-249521"></a>

## FMovieSceneGeometryCollectionSectionTemplate::FMovieSceneGeometryCollectionSectionTemplate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTemplate.cpp, строка 112 · function

```
FMovieSceneGeometryCollectionSectionTemplate::FMovieSceneGeometryCollectionSectionTemplate(const UMovieSceneGeometryCollectionSection & InSection)
```

AST · строки 112–115

```
113 Инициализирует — : Params(InSection.Params, InSection.GetInclusiveStartFrame(), InSection.GetExclusiveEndFrame())
114 Пустое тело функции.
```

<a id="sym-249522"></a>

## FMovieSceneGeometryCollectionSectionTemplate::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTemplate.cpp, строка 119 · function

```
void FMovieSceneGeometryCollectionSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST с фрагментами · строки 119–123

```
121 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_GeometryCollection_Evaluate)
122 Вызывает ExecutionTokens.Add(FGeometryCollectionExecutionToken(Params))
```

<a id="sym-249523"></a>

## FMovieSceneGeometryCollectionSectionTemplateParameters::MapTimeToAnimation

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTemplate.cpp, строка 125 · function

```
float FMovieSceneGeometryCollectionSectionTemplateParameters::MapTimeToAnimation(FFrameTime InPosition,FFrameRate InTickResolution) const
```

AST · строки 125–148

```
127 Записывает в InPosition значение FMath::Clamp(InPosition, FFrameTime(SectionStartTime), FFrameTime(SectionEndTime-1))
129 Объявляет — const float SectionPlayRate = PlayRate;
130 Объявляет — const float AnimPlayRate = FMath::IsNearlyZero(SectionPlayRate) ? 1.0f : SectionPlayRate;
132 Объявляет — const float SeqLength = GetSequenceLength() - InTickResolution.AsSeconds(StartFrameOffset + EndFrameOffset);
134 Объявляет — float AnimPosition = FFrameTime::FromDecimal((InPosition - SectionStartTime).AsDecimal() * AnimPlayRate) / InTickResolution;
135 Если (SeqLength > 0.f)
139   Записывает в AnimPosition значение FMath::Clamp(AnimPosition, AnimPosition, SeqLength)
141 Обновляет AnimPosition операцией += с InTickResolution.AsSeconds(StartFrameOffset)
147 Возвращает AnimPosition
```

<a id="sym-249524"></a>

## UMovieSceneGeometryCollectionTrack::UMovieSceneGeometryCollectionTrack

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTrack.cpp, строка 21 · function

```
UMovieSceneGeometryCollectionTrack::UMovieSceneGeometryCollectionTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–32

```
22 Инициализирует — : Super(ObjectInitializer)
24 Ветка препроцессора — #if WITH_EDITORONLY_DATA
25   Записывает в TrackTint значение FColor(49, 103, 213, 255)
28 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::Absolute)
30 Записывает в EvalOptions.bCanEvaluateNearestSection значение true
31 Записывает в EvalOptions.bEvaluateInPreroll значение true
```

<a id="sym-249525"></a>

## UMovieSceneGeometryCollectionTrack::AddNewAnimation

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTrack.cpp, строка 38 · function

```
UMovieSceneSection * UMovieSceneGeometryCollectionTrack::AddNewAnimation(FFrameNumber KeyTime,UGeometryCollectionComponent * GeometryCollectionComponent)
```

AST · строки 38–65

```
40 Объявляет — UMovieSceneGeometryCollectionSection* NewSection = Cast<UMovieSceneGeometryCollectionSection>(CreateNewSection());
43 Объявляет — FFrameTime Duration;
44 Если (GeometryCollectionComponent->CacheParameters.TargetCache)
46   Объявляет — const FRecordedTransformTrack* Data = GeometryCollectionComponent->CacheParameters.TargetCache->GetData();
47   Если (Data->Records.Num() > 0)
49     Записывает в Duration значение Data->Records.Last().Timestamp * GetTypedOuter<UMovieScene>()->GetTickResolution()
53 Если (Duration == FFrameTime())
56   Записывает в Duration значение 5.0f * GetTypedOuter<UMovieScene>()->GetTickResolution()
58 Вызывает NewSection->InitialPlacementOnRow(AnimationSections, KeyTime, Duration.FrameNumber.Value, INDEX_NONE)
59 Записывает в NewSection->Params.GeometryCollectionCache значение GeometryCollectionComponent->CacheParameters.TargetCache
62 Вызывает AddSection(*NewSection)
64 Возвращает NewSection
```

<a id="sym-249526"></a>

## UMovieSceneGeometryCollectionTrack::GetAnimSectionsAtTime

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTrack.cpp, строка 68 · function

```
TArray<UMovieSceneSection * > UMovieSceneGeometryCollectionTrack::GetAnimSectionsAtTime(FFrameNumber Time)
```

AST · строки 68–80

```
70 Объявляет — TArray<UMovieSceneSection*> Sections;
71 Перебор — for (auto Section : AnimationSections)
73   Если (Section->IsTimeWithinSection(Time))
75     Вызывает Sections.Add(Section)
79 Возвращает Sections
```

<a id="sym-249527"></a>

## UMovieSceneGeometryCollectionTrack::GetAllSections

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTrack.cpp, строка 87 · function

```
const TArray<UMovieSceneSection * > & UMovieSceneGeometryCollectionTrack::GetAllSections() const
```

Границы Ctags · строки 87–90

```
89 Возвращает AnimationSections
```

<a id="sym-249528"></a>

## UMovieSceneGeometryCollectionTrack::SupportsType

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTrack.cpp, строка 93 · function

```
bool UMovieSceneGeometryCollectionTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 93–96

```
95 Возвращает SectionClass == UMovieSceneGeometryCollectionSection::StaticClass()
```

<a id="sym-249529"></a>

## UMovieSceneGeometryCollectionTrack::CreateNewSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTrack.cpp, строка 98 · function

```
UMovieSceneSection * UMovieSceneGeometryCollectionTrack::CreateNewSection()
```

AST · строки 98–101

```
100 Возвращает NewObject<UMovieSceneGeometryCollectionSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-249530"></a>

## UMovieSceneGeometryCollectionTrack::RemoveAllAnimationData

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTrack.cpp, строка 104 · function

```
void UMovieSceneGeometryCollectionTrack::RemoveAllAnimationData()
```

Передаёт управление AnimationSections.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает AnimationSections.Empty()
```

<a id="sym-249531"></a>

## UMovieSceneGeometryCollectionTrack::HasSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTrack.cpp, строка 110 · function

```
bool UMovieSceneGeometryCollectionTrack::HasSection(const UMovieSceneSection & Section) const
```

Возвращает результат AnimationSections.Contains с аргументами &Section. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает AnimationSections.Contains(&Section)
```

<a id="sym-249532"></a>

## UMovieSceneGeometryCollectionTrack::AddSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTrack.cpp, строка 116 · function

```
void UMovieSceneGeometryCollectionTrack::AddSection(UMovieSceneSection & Section)
```

Передаёт управление AnimationSections.Add с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает AnimationSections.Add(&Section)
```

<a id="sym-249533"></a>

## UMovieSceneGeometryCollectionTrack::RemoveSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTrack.cpp, строка 122 · function

```
void UMovieSceneGeometryCollectionTrack::RemoveSection(UMovieSceneSection & Section)
```

Передаёт управление AnimationSections.Remove с аргументами &Section. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает AnimationSections.Remove(&Section)
```

<a id="sym-249534"></a>

## UMovieSceneGeometryCollectionTrack::RemoveSectionAt

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTrack.cpp, строка 127 · function

```
void UMovieSceneGeometryCollectionTrack::RemoveSectionAt(int32 SectionIndex)
```

Передаёт управление AnimationSections.RemoveAt с аргументами SectionIndex. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает AnimationSections.RemoveAt(SectionIndex)
```

<a id="sym-249535"></a>

## UMovieSceneGeometryCollectionTrack::IsEmpty

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTrack.cpp, строка 133 · function

```
bool UMovieSceneGeometryCollectionTrack::IsEmpty() const
```

AST · строки 133–136

```
135 Возвращает AnimationSections.Num() == 0
```

<a id="sym-249536"></a>

## UMovieSceneGeometryCollectionTrack::CreateTemplateForSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTrack.cpp, строка 138 · function

```
FMovieSceneEvalTemplatePtr UMovieSceneGeometryCollectionTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

AST · строки 138–141

```
140 Возвращает FMovieSceneGeometryCollectionSectionTemplate(*CastChecked<const UMovieSceneGeometryCollectionSection>(&InSection))
```

<a id="sym-249537"></a>

## UMovieSceneGeometryCollectionTrack::GetDefaultDisplayName

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Private/MovieSceneGeometryCollectionTrack.cpp, строка 145 · function

```
FText UMovieSceneGeometryCollectionTrack::GetDefaultDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TrackName", "Geometry Collection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает LOCTEXT("TrackName", "Geometry Collection")
```

<a id="sym-249538"></a>

## FGeometryCollectionTracksModule::FGeometryCollectionTracksModule

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/GeometryCollectionTracksModule.h, строка 15 · function

```
FGeometryCollectionTracksModule::FGeometryCollectionTracksModule()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-249539"></a>

## FGeometryCollectionTracksModule::StartupModule

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/GeometryCollectionTracksModule.h, строка 17 · prototype

```
void FGeometryCollectionTracksModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-249540"></a>

## FGeometryCollectionTracksModule::ShutdownModule

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/GeometryCollectionTracksModule.h, строка 18 · prototype

```
void FGeometryCollectionTracksModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0250.md#sym-249501)

<a id="sym-249541"></a>

## FGeometryCollectionTracksModule::Get

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/GeometryCollectionTracksModule.h, строка 26 · function

```
FGeometryCollectionTracksModule & FGeometryCollectionTracksModule::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked< FGeometryCollectionTracksModule >("GeometryCollectionTracks")
```

<a id="sym-249542"></a>

## FGeometryCollectionTracksModule::IsAvailable

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/GeometryCollectionTracksModule.h, строка 36 · function

```
bool FGeometryCollectionTracksModule::IsAvailable()
```

AST · строки 36–39

```
38 Возвращает FModuleManager::Get().IsModuleLoaded( "GeometryCollectionTracks" )
```

<a id="sym-249543"></a>

## FMovieSceneGeometryCollectionParams::FMovieSceneGeometryCollectionParams

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionSection.h, строка 19 · prototype

```
FMovieSceneGeometryCollectionParams::FMovieSceneGeometryCollectionParams()
```

[Разбор связанной реализации](symbols-0250.md#sym-249502)

<a id="sym-249544"></a>

## FMovieSceneGeometryCollectionParams::~FMovieSceneGeometryCollectionParams

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionSection.h, строка 20 · prototype

```
FMovieSceneGeometryCollectionParams::~FMovieSceneGeometryCollectionParams()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-249545"></a>

## FMovieSceneGeometryCollectionParams::GetDuration

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionSection.h, строка 23 · function

```
float FMovieSceneGeometryCollectionParams::GetDuration() const
```

AST · строки 23–31

```
25 Если (!FMath::IsNearlyZero(PlayRate))
27   Возвращает GetSequenceLength() / PlayRate
30 Возвращает 0.f
```

<a id="sym-249546"></a>

## FMovieSceneGeometryCollectionParams::GetSequenceLength

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionSection.h, строка 34 · function

```
float FMovieSceneGeometryCollectionParams::GetSequenceLength() const
```

AST · строки 34–48

```
36 Если (FMath::IsNearlyZero(PlayRate) || GeometryCollectionCache.ResolveObject() == nullptr)
38   Возвращает 0.f
41 Объявляет — const FRecordedTransformTrack* CacheData = Cast<UGeometryCollectionCache>(GeometryCollectionCache.ResolveObject())->GetData();
42 Если (CacheData->Records.Num() > 0)
44   Возвращает CacheData->Records.Last().Timestamp
47 Возвращает 0.0f
```

<a id="sym-249547"></a>

## UMovieSceneGeometryCollectionSection::MapTimeToAnimation

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionSection.h, строка 82 · prototype

```
float UMovieSceneGeometryCollectionSection::MapTimeToAnimation(FFrameTime InPosition,FFrameRate InTickResolution) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249512)

Комментарий исходника

```
Get Frame Time as Animation Time
```

<a id="sym-249548"></a>

## UMovieSceneGeometryCollectionSection::GetAutoSizeRange

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionSection.h, строка 86 · prototype

```
TOptional<TRange<FFrameNumber>> UMovieSceneGeometryCollectionSection::GetAutoSizeRange() const
```

[Разбор связанной реализации](symbols-0250.md#sym-249508)

Комментарий исходника

```
~ UMovieSceneSection interface
```

<a id="sym-249549"></a>

## UMovieSceneGeometryCollectionSection::TrimSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionSection.h, строка 87 · prototype

```
void UMovieSceneGeometryCollectionSection::TrimSection(FQualifiedFrameTime TrimTime,bool bTrimLeft,bool bDeleteKeys)
```

[Разбор связанной реализации](symbols-0250.md#sym-249509)

<a id="sym-249550"></a>

## UMovieSceneGeometryCollectionSection::SplitSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionSection.h, строка 88 · prototype

```
UMovieSceneSection * UMovieSceneGeometryCollectionSection::SplitSection(FQualifiedFrameTime SplitTime,bool bDeleteKeys)
```

[Разбор связанной реализации](symbols-0250.md#sym-249510)

<a id="sym-249551"></a>

## UMovieSceneGeometryCollectionSection::GetSnapTimes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionSection.h, строка 89 · prototype

```
void UMovieSceneGeometryCollectionSection::GetSnapTimes(TArray<FFrameNumber> & OutSnapTimes,bool bGetSectionBorders) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249511)

<a id="sym-249552"></a>

## UMovieSceneGeometryCollectionSection::GetOffsetTime

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionSection.h, строка 90 · prototype

```
TOptional<FFrameTime> UMovieSceneGeometryCollectionSection::GetOffsetTime() const
```

[Разбор связанной реализации](symbols-0250.md#sym-249504)

<a id="sym-249553"></a>

## UMovieSceneGeometryCollectionSection::MigrateFrameTimes

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionSection.h, строка 91 · prototype

```
void UMovieSceneGeometryCollectionSection::MigrateFrameTimes(FFrameRate SourceRate,FFrameRate DestinationRate)
```

[Разбор связанной реализации](symbols-0250.md#sym-249505)

<a id="sym-249554"></a>

## UMovieSceneGeometryCollectionSection::GetSourceObject

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionSection.h, строка 92 · prototype

```
UObject * UMovieSceneGeometryCollectionSection::GetSourceObject() const
```

[Разбор связанной реализации](symbols-0250.md#sym-249506)

<a id="sym-249555"></a>

## UMovieSceneGeometryCollectionSection::PreEditChange

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionSection.h, строка 100 · prototype

```
void UMovieSceneGeometryCollectionSection::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0250.md#sym-249513)

<a id="sym-249556"></a>

## UMovieSceneGeometryCollectionSection::PostEditChangeProperty

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionSection.h, строка 101 · prototype

```
void UMovieSceneGeometryCollectionSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0250.md#sym-249514)

<a id="sym-249557"></a>

## FMovieSceneGeometryCollectionSectionTemplateParameters::FMovieSceneGeometryCollectionSectionTemplateParameters

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionTemplate.h, строка 16 · function

```
FMovieSceneGeometryCollectionSectionTemplateParameters::FMovieSceneGeometryCollectionSectionTemplateParameters()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-249558"></a>

## FMovieSceneGeometryCollectionSectionTemplateParameters::FMovieSceneGeometryCollectionSectionTemplateParameters

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionTemplate.h, строка 17 · function

```
FMovieSceneGeometryCollectionSectionTemplateParameters::FMovieSceneGeometryCollectionSectionTemplateParameters(const FMovieSceneGeometryCollectionParams & BaseParams,FFrameNumber InSectionStartTime,FFrameNumber InSectionEndTime)
```

AST · строки 17–21

```
18 Инициализирует — : FMovieSceneGeometryCollectionParams(BaseParams) , SectionStartTime(InSectionStartTime) , SectionEndTime(InSectionEndTime)
21 Пустое тело функции.
```

<a id="sym-249559"></a>

## FMovieSceneGeometryCollectionSectionTemplateParameters::MapTimeToAnimation

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionTemplate.h, строка 23 · prototype

```
float FMovieSceneGeometryCollectionSectionTemplateParameters::MapTimeToAnimation(FFrameTime InPosition,FFrameRate InTickResolution) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249523)

<a id="sym-249560"></a>

## FMovieSceneGeometryCollectionSectionTemplate::FMovieSceneGeometryCollectionSectionTemplate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionTemplate.h, строка 37 · function

```
FMovieSceneGeometryCollectionSectionTemplate::FMovieSceneGeometryCollectionSectionTemplate()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-249561"></a>

## FMovieSceneGeometryCollectionSectionTemplate::FMovieSceneGeometryCollectionSectionTemplate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionTemplate.h, строка 38 · prototype

```
FMovieSceneGeometryCollectionSectionTemplate::FMovieSceneGeometryCollectionSectionTemplate(const UMovieSceneGeometryCollectionSection & Section)
```

[Разбор связанной реализации](symbols-0250.md#sym-249521)

<a id="sym-249562"></a>

## FMovieSceneGeometryCollectionSectionTemplate::GetScriptStructImpl

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionTemplate.h, строка 40 · function

```
UScriptStruct & FMovieSceneGeometryCollectionSectionTemplate::GetScriptStructImpl() const
```

Границы Ctags · строки 40–40

```
40 Возвращает *StaticStruct()
```

<a id="sym-249563"></a>

## FMovieSceneGeometryCollectionSectionTemplate::Evaluate

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionTemplate.h, строка 41 · prototype

```
void FMovieSceneGeometryCollectionSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249522)

<a id="sym-249564"></a>

## UMovieSceneGeometryCollectionTrack::AddNewAnimation

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionTrack.h, строка 27 · prototype

```
UMovieSceneSection * UMovieSceneGeometryCollectionTrack::AddNewAnimation(FFrameNumber KeyTime,UGeometryCollectionComponent * GeomCacheComp)
```

[Разбор связанной реализации](symbols-0250.md#sym-249525)

Комментарий исходника

```
Adds a new animation to this track
```

<a id="sym-249565"></a>

## UMovieSceneGeometryCollectionTrack::GetAnimSectionsAtTime

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionTrack.h, строка 30 · prototype

```
TArray<UMovieSceneSection * > UMovieSceneGeometryCollectionTrack::GetAnimSectionsAtTime(FFrameNumber Time)
```

[Разбор связанной реализации](symbols-0250.md#sym-249526)

Комментарий исходника

```
Gets the animation sections at a certain time
```

<a id="sym-249566"></a>

## UMovieSceneGeometryCollectionTrack::RemoveAllAnimationData

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionTrack.h, строка 35 · prototype

```
void UMovieSceneGeometryCollectionTrack::RemoveAllAnimationData()
```

[Разбор связанной реализации](symbols-0250.md#sym-249530)

Комментарий исходника

```
UMovieSceneTrack interface
```

<a id="sym-249567"></a>

## UMovieSceneGeometryCollectionTrack::HasSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionTrack.h, строка 36 · prototype

```
bool UMovieSceneGeometryCollectionTrack::HasSection(const UMovieSceneSection & Section) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249531)

<a id="sym-249568"></a>

## UMovieSceneGeometryCollectionTrack::AddSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionTrack.h, строка 37 · prototype

```
void UMovieSceneGeometryCollectionTrack::AddSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0250.md#sym-249532)

<a id="sym-249569"></a>

## UMovieSceneGeometryCollectionTrack::RemoveSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionTrack.h, строка 38 · prototype

```
void UMovieSceneGeometryCollectionTrack::RemoveSection(UMovieSceneSection & Section)
```

[Разбор связанной реализации](symbols-0250.md#sym-249533)

<a id="sym-249570"></a>

## UMovieSceneGeometryCollectionTrack::RemoveSectionAt

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionTrack.h, строка 39 · prototype

```
void UMovieSceneGeometryCollectionTrack::RemoveSectionAt(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0250.md#sym-249534)

<a id="sym-249571"></a>

## UMovieSceneGeometryCollectionTrack::IsEmpty

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionTrack.h, строка 40 · prototype

```
bool UMovieSceneGeometryCollectionTrack::IsEmpty() const
```

[Разбор связанной реализации](symbols-0250.md#sym-249535)

<a id="sym-249572"></a>

## UMovieSceneGeometryCollectionTrack::GetAllSections

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionTrack.h, строка 41 · prototype

```
const TArray<UMovieSceneSection * > & UMovieSceneGeometryCollectionTrack::GetAllSections() const
```

[Разбор связанной реализации](symbols-0250.md#sym-249527)

<a id="sym-249573"></a>

## UMovieSceneGeometryCollectionTrack::SupportsType

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionTrack.h, строка 42 · prototype

```
bool UMovieSceneGeometryCollectionTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249528)

<a id="sym-249574"></a>

## UMovieSceneGeometryCollectionTrack::CreateNewSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionTrack.h, строка 43 · prototype

```
UMovieSceneSection * UMovieSceneGeometryCollectionTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0250.md#sym-249529)

<a id="sym-249575"></a>

## UMovieSceneGeometryCollectionTrack::CreateTemplateForSection

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionTrack.h, строка 45 · prototype

```
FMovieSceneEvalTemplatePtr UMovieSceneGeometryCollectionTrack::CreateTemplateForSection(const UMovieSceneSection & InSection) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249536)

<a id="sym-249576"></a>

## UMovieSceneGeometryCollectionTrack::GetDefaultDisplayName

Plugins/Experimental/GeometryCollectionPlugin/Source/GeometryCollectionTracks/Public/MovieSceneGeometryCollectionTrack.h, строка 48 · prototype

```
FText UMovieSceneGeometryCollectionTrack::GetDefaultDisplayName() const
```

[Разбор связанной реализации](symbols-0250.md#sym-249537)

<a id="sym-249577"></a>

## IGeometryDataflowMedialSkeletonPlugin::StartupModule

Plugins/Experimental/GeometryDataflow/Source/DataflowMedialSkeleton/Private/DataflowMedialSkeletonModule.cpp, строка 10 · function

```
void IGeometryDataflowMedialSkeletonPlugin::StartupModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-249578"></a>

## IGeometryDataflowMedialSkeletonPlugin::ShutdownModule

Plugins/Experimental/GeometryDataflow/Source/DataflowMedialSkeleton/Private/DataflowMedialSkeletonModule.cpp, строка 14 · function

```
void IGeometryDataflowMedialSkeletonPlugin::ShutdownModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-249579"></a>

## FDataflowMedialSkeleton::GENERATED_USTRUCT_BODY

Plugins/Experimental/GeometryDataflow/Source/DataflowMedialSkeleton/Public/Dataflow/DataflowMedialSkeleton.h, строка 14 · prototype

```
FDataflowMedialSkeleton::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-249580"></a>

## IGeometryDataflowMedialSkeletonPlugin::StartupModule

Plugins/Experimental/GeometryDataflow/Source/DataflowMedialSkeleton/Public/DataflowMedialSkeletonModule.h, строка 15 · prototype

```
void IGeometryDataflowMedialSkeletonPlugin::StartupModule()
```

[Разбор связанной реализации](symbols-0250.md#sym-249577)

<a id="sym-249581"></a>

## IGeometryDataflowMedialSkeletonPlugin::ShutdownModule

Plugins/Experimental/GeometryDataflow/Source/DataflowMedialSkeleton/Public/DataflowMedialSkeletonModule.h, строка 16 · prototype

```
void IGeometryDataflowMedialSkeletonPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0250.md#sym-249578)

<a id="sym-249582"></a>

## UE::Dataflow::MeshBooleanNodes

Plugins/Experimental/GeometryDataflow/Source/GeometryDataflowNodes/Private/Dataflow/MeshBooleanNodes.cpp, строка 16 · function

```
void UE::Dataflow::MeshBooleanNodes()
```

Передаёт управление DATAFLOW_NODE_REGISTER_CREATION_FACTORY с аргументами FMeshBooleanDataflowNode. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMeshBooleanDataflowNode)
```

<a id="sym-249583"></a>

## FMeshBooleanDataflowNode::FMeshBooleanDataflowNode

Plugins/Experimental/GeometryDataflow/Source/GeometryDataflowNodes/Private/Dataflow/MeshBooleanNodes.cpp, строка 23 · function

```
FMeshBooleanDataflowNode::FMeshBooleanDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 23–29

```
24 Инициализирует — : FDataflowNode(InParam, InGuid)
26 Вызывает RegisterInputConnection(&Mesh1)
27 Вызывает RegisterInputConnection(&Mesh2)
28 Вызывает RegisterOutputConnection(&Mesh)
```

<a id="sym-249584"></a>

## FMeshBooleanDataflowNode::Evaluate

Plugins/Experimental/GeometryDataflow/Source/GeometryDataflowNodes/Private/Dataflow/MeshBooleanNodes.cpp, строка 31 · function

```
void FMeshBooleanDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 31–81

```
33 Если (Out->IsA(&Mesh))
35   Если (const TObjectPtr<UDynamicMesh> InMesh1 = GetValue(Context, &Mesh1))
37     Если (const TObjectPtr<UDynamicMesh> InMesh2 = GetValue(Context, &Mesh2))
39       Объявляет — const UE::Geometry::FDynamicMesh3& DynMesh1 = InMesh1->GetMeshRef();
40       Объявляет — const UE::Geometry::FDynamicMesh3& DynMesh2 = InMesh2->GetMeshRef();
42       Если (DynMesh1.VertexCount() > 0 && DynMesh2.VertexCount() > 0)
45         Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
46         Вызывает NewMesh->Reset()
47         Объявляет — UE::Geometry::FDynamicMesh3& ResultDynMesh = NewMesh->GetMeshRef();
49         Объявляет — UE::Geometry::FMeshBoolean::EBooleanOp BoolOp = UE::Geometry::FMeshBoolean::EBooleanOp::Intersect;
50         Если (Operation == EMeshBooleanOperationEnum::Dataflow_MeshBoolean_Intersect)
52           Записывает в BoolOp значение UE::Geometry::FMeshBoolean::EBooleanOp::Intersect
54         Иначе
54           Если (Operation == EMeshBooleanOperationEnum::Dataflow_MeshBoolean_Union)
56             Записывает в BoolOp значение UE::Geometry::FMeshBoolean::EBooleanOp::Union
58           Иначе
58             Если (Operation == EMeshBooleanOperationEnum::Dataflow_MeshBoolean_Difference)
60               Записывает в BoolOp значение UE::Geometry::FMeshBoolean::EBooleanOp::Difference
63         Объявляет — UE::Geometry::FMeshBoolean Boolean(&DynMesh1, &DynMesh2, &ResultDynMesh, BoolOp);
64         Записывает в Boolean.bSimplifyAlongNewEdges значение bSimplifyAlongNewEdges
65         Записывает в Boolean.bPreserveOverlayUVs значение (PreserveUVQualityForMesh != EDataflowMeshBooleanInputMeshEnum::None)
66         Записывает в Boolean.bPreserveVertexUVs значение (PreserveUVQualityForMesh != EDataflowMeshBooleanInputMeshEnum::None)
67         Записывает в Boolean.PreserveUVsOnlyForMesh значение PreserveUVQualityForMesh == EDataflowMeshBooleanInputMeshEnum::First ? 0 : ((PreserveUVQualityForMesh == EDataflowMeshBooleanInputMeshEnum::Second) ? 1 : INDEX_NONE)
69         Записывает в Boolean.bWeldSharedEdges значение bWeldSharedEdges
70         Записывает в Boolean.bTrackAllNewEdges значение false
72         Вызывает Boolean.Compute()
73         Вызывает SetValue(Context, NewMesh, &Mesh)
74         Завершает вызов без значения
79   Вызывает SetValue(Context, TObjectPtr<UDynamicMesh>(NewObject<UDynamicMesh>()), &Mesh)
```

<a id="sym-249585"></a>

## IGeometryDataflowNodesPlugin::StartupModule

Plugins/Experimental/GeometryDataflow/Source/GeometryDataflowNodes/Private/GeometryDataflowNodesPlugin.cpp, строка 12 · function

```
void IGeometryDataflowNodesPlugin::StartupModule()
```

Передаёт управление UE::Dataflow::MeshBooleanNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает UE::Dataflow::MeshBooleanNodes()
```

<a id="sym-249586"></a>

## IGeometryDataflowNodesPlugin::ShutdownModule

Plugins/Experimental/GeometryDataflow/Source/GeometryDataflowNodes/Private/GeometryDataflowNodesPlugin.cpp, строка 17 · function

```
void IGeometryDataflowNodesPlugin::ShutdownModule()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-249587"></a>

## FMeshBooleanDataflowNode::Evaluate

Plugins/Experimental/GeometryDataflow/Source/GeometryDataflowNodes/Public/Dataflow/MeshBooleanNodes.h, строка 89 · prototype

```
void FMeshBooleanDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249584)

<a id="sym-249588"></a>

## UE::Dataflow::MeshBooleanNodes

Plugins/Experimental/GeometryDataflow/Source/GeometryDataflowNodes/Public/Dataflow/MeshBooleanNodes.h, строка 97 · prototype

```
void UE::Dataflow::MeshBooleanNodes()
```

[Разбор связанной реализации](symbols-0250.md#sym-249582)

<a id="sym-249589"></a>

## IGeometryDataflowNodesPlugin::StartupModule

Plugins/Experimental/GeometryDataflow/Source/GeometryDataflowNodes/Public/GeometryDataflowNodesPlugin.h, строка 15 · prototype

```
void IGeometryDataflowNodesPlugin::StartupModule()
```

[Разбор связанной реализации](symbols-0250.md#sym-249585)

<a id="sym-249590"></a>

## IGeometryDataflowNodesPlugin::ShutdownModule

Plugins/Experimental/GeometryDataflow/Source/GeometryDataflowNodes/Public/GeometryDataflowNodesPlugin.h, строка 16 · prototype

```
void IGeometryDataflowNodesPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0250.md#sym-249586)

<a id="sym-249591"></a>

## FGeometryFlowCoreModule::StartupModule

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowCoreModule.cpp, строка 10 · function

```
void FGeometryFlowCoreModule::StartupModule()
```

Передаёт управление UE::GeometryFlow::FCoreNodeRegistration::RegisterNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10–16

```
15 Вызывает UE::GeometryFlow::FCoreNodeRegistration::RegisterNodes()
```

<a id="sym-249592"></a>

## FGeometryFlowCoreModule::ShutdownModule

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowCoreModule.cpp, строка 18 · function

```
void FGeometryFlowCoreModule::ShutdownModule()
```

AST · строки 18–22

```
19 Пустое тело функции.
```

<a id="sym-249593"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogGeometryFlowGraph)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-249594"></a>

## FGraph::~FGraph

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 20 · function

```
FGraph::~FGraph()
```

Передаёт управление EvaluateLock.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает EvaluateLock.Lock()
```

<a id="sym-249595"></a>

## FGraph::FindNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 25 · function

```
TSafeSharedPtr<FNode> FGraph::FindNode(FHandle NodeHandle) const
```

AST · строки 25–33

```
27 Объявляет — const FNodeInfo* Found = AllNodes.Find(NodeHandle);
28 Если (!ensure(Found != nullptr))
30   Возвращает nullptr
32 Возвращает Found->Node
```

<a id="sym-249596"></a>

## FGraph::FindNodeLock

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 35 · function

```
TSafeSharedPtr<FRWLock> FGraph::FindNodeLock(FHandle NodeHandle) const
```

AST · строки 35–43

```
37 Объявляет — const TSafeSharedPtr<FRWLock>* Found = AllNodeLocks.Find(NodeHandle);
38 Если (!ensure(Found != nullptr))
40   Возвращает nullptr
42 Возвращает *Found
```

<a id="sym-249597"></a>

## FGraph::GetInputTypeForNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 45 · function

```
EGeometryFlowResult FGraph::GetInputTypeForNode(FHandle NodeHandle,FString InputName,int32 & Type) const
```

AST · строки 45–54

```
47 Объявляет — const FNodeInfo* Found = AllNodes.Find(NodeHandle);
48 Если (!ensure(Found != nullptr))
50   Возвращает EGeometryFlowResult::NodeDoesNotExist
52 Объявляет — EGeometryFlowResult Result = Found->Node->GetInputType(InputName, Type);
53 Возвращает Result
```

<a id="sym-249598"></a>

## FGraph::GetOutputTypeForNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 56 · function

```
EGeometryFlowResult FGraph::GetOutputTypeForNode(FHandle NodeHandle,FString OutputName,int32 & Type) const
```

AST · строки 56–65

```
58 Объявляет — const FNodeInfo* Found = AllNodes.Find(NodeHandle);
59 Если (!ensure(Found != nullptr))
61   Возвращает EGeometryFlowResult::NodeDoesNotExist
63 Объявляет — EGeometryFlowResult Result = Found->Node->GetOutputType(OutputName, Type);
64 Возвращает Result
```

<a id="sym-249599"></a>

## FGraph::GetCachingStrategyForNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 68 · function

```
ENodeCachingStrategy FGraph::GetCachingStrategyForNode(FHandle NodeHandle) const
```

AST · строки 68–77

```
70 Объявляет — const FNodeInfo* Found = AllNodes.Find(NodeHandle);
71 Если (!ensure(Found != nullptr))
73   Возвращает ENodeCachingStrategy::AlwaysCache
75 Возвращает (Found->CachingStrategy == ENodeCachingStrategy::Default) ? DefaultCachingStrategy : Found->CachingStrategy
```

<a id="sym-249600"></a>

## FGraph::AddNodeOfType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 79 · function

```
FGraph::FHandle FGraph::AddNodeOfType(const FName TypeName,const FString & Identifier,ENodeCachingStrategy CachingStrategy)
```

AST · строки 79–98

```
84 Объявляет — FHandle Handle;
85 Записывает в Handle.Identifier значение NodeCounter + 1
87 Если (AddNodeOfType(TypeName, Handle, Identifier, CachingStrategy) == ENodeAddResult::Success)
89   Операция — NodeCounter++
91 Иначе
93   Записывает в Handle значение FHandle()
94   Вызывает UE_LOGF(LogGeometryFlowGraph, Warning, "Unregisterd type '%ls' : Failed to add node '%ls' ", *TypeName.ToString() , *Identifier)
97 Возвращает Handle
```

<a id="sym-249601"></a>

## FGraph::IsDependent

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 100 · function

```
bool FGraph::IsDependent(FHandle DependentNode,FHandle IndependentNode) const
```

AST · строки 100–114

```
102 Объявляет — const FNodeInfo* DependentNodeInfo = AllNodes.Find(DependentNode);
103 Объявляет — const FNodeInfo* IndependentNodeInfo = AllNodes.Find(IndependentNode);
105 Если (!DependentNodeInfo || !IndependentNodeInfo)
105   Возвращает false
108 Объявляет — auto Visitor = [IndependentNode](FHandle UpStreamNode) { return IndependentNode == UpStreamNode; };
109 Если (DependentNode == IndependentNode || VistDependencies(DependentNode, Visitor) == true)
111   Возвращает true
113 Возвращает false
```

<a id="sym-249602"></a>

## FGraph::IsDependent::__anoncc5111930202

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 108 · function

```
FGraph::IsDependent::__anoncc5111930202(FHandle UpStreamNode)
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — [IndependentNode]
108 Возвращает IndependentNode == UpStreamNode
```

<a id="sym-249603"></a>

## FGraph::CanAddConnection

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 117 · function

```
EGeometryFlowResult FGraph::CanAddConnection(FHandle FromNode,FString FromOutput,FHandle ToNode,FString ToInput) const
```

AST · строки 117–152

```
119 Объявляет — int32 FromType = -1, ToType = -2;
120 Объявляет — EGeometryFlowResult FromTypeResult = GetOutputTypeForNode(FromNode, FromOutput, FromType);
121 Если (!ensure(FromTypeResult == EGeometryFlowResult::Ok))
123   Возвращает FromTypeResult
125 Объявляет — EGeometryFlowResult ToTypeResult = GetInputTypeForNode(ToNode, ToInput, ToType);
126 Если (!ensure(ToTypeResult == EGeometryFlowResult::Ok))
128   Возвращает ToTypeResult
131 Если (!ensure(FromType == ToType))
133   Возвращает EGeometryFlowResult::UnmatchedTypes
136 Объявляет — const FConnection* Found = Algo::FindByPredicate(Connections, [&](const FConnection& Conn) { return ((Conn.ToNode == ToNode) && (Conn.ToInput == ToInput)); });
140 Если (Found != nullptr)
142   Возвращает EGeometryFlowResult::InputAlreadyConnected
146 Если (IsDependent(FromNode, ToNode))
148   Возвращает EGeometryFlowResult::ConnectionRejectedCreatesCycle
149 Операция — ;
151 Возвращает EGeometryFlowResult::Ok
```

<a id="sym-249604"></a>

## FGraph::CanAddConnection::__anoncc5111930302

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 137 · function

```
FGraph::CanAddConnection::__anoncc5111930302(const FConnection& Conn)
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — [&]
138 Возвращает ((Conn.ToNode == ToNode) && (Conn.ToInput == ToInput))
```

<a id="sym-249605"></a>

## FGraph::AddConnection

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 155 · function

```
EGeometryFlowResult FGraph::AddConnection(FHandle FromNode,FString FromOutput,FHandle ToNode,FString ToInput)
```

AST · строки 155–165

```
157 Объявляет — EGeometryFlowResult Result = CanAddConnection(FromNode, FromOutput, ToNode, ToInput);
159 Если (Result == EGeometryFlowResult::Ok)
161   Вызывает Connections.Add({ FromNode, FromOutput, ToNode, ToInput })
164 Возвращает Result
```

<a id="sym-249606"></a>

## FGraph::InferConnection

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 168 · function

```
EGeometryFlowResult FGraph::InferConnection(FHandle FromNodeHandle,FHandle ToNodeHandle)
```

AST · строки 168–215

```
170 Объявляет — TSafeSharedPtr<FNode> FromNode = FindNode(FromNodeHandle);
171 Объявляет — TSafeSharedPtr<FNode> ToNode = FindNode(ToNodeHandle);
172 Если (FromNode == nullptr || ToNode == nullptr)
174   Вызывает ensure(false)
175   Возвращает EGeometryFlowResult::NodeDoesNotExist
178 Если (FromNodeHandle == ToNodeHandle)
180   Возвращает EGeometryFlowResult::ConnectionRejectedCreatesCycle
183 Объявляет — FString FromOutputName;
184 Объявляет — FString ToInputName;
185 Объявляет — int32 TotalMatchesFound = 0;
186 Вызывает FromNode->EnumerateOutputs([&](const FString& OutputName, const TUniquePtr<INodeOutput>& Output) { int32 OutputType = Output->GetDataType(); ToNode->EnumerateInputs([&](const FString& InputName, const TUniquePtr<INodeInput>& Input) { // if input already has a connection, we cannot add another one and can skip it FConnection ExistingConnection; if (FindConnectionForInput(ToNodeHandle, InputName, ExistingConnection) != EGeometryFlowResult::Ok) { int32 InputType = Input->GetDataType(); if (OutputType == InputType) { TotalMatchesFound++; FromOutputName = OutputName; ToInputName = InputName; } } }); })
205 Вызывает ensure(TotalMatchesFound == 1)
206 Выбор ветви — switch (TotalMatchesFound)
208   Ветка 1
209     Возвращает AddConnection(FromNodeHandle, FromOutputName, ToNodeHandle, ToInputName)
210   Ветка 0
211     Возвращает EGeometryFlowResult::NoMatchesFound
212   Ветка default
213     Возвращает EGeometryFlowResult::MultipleMatchingAmbiguityFound
```

<a id="sym-249607"></a>

## FGraph::InferConnection::__anoncc5111930402

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 187 · function

```
FGraph::InferConnection::__anoncc5111930402(const FString& OutputName, const TUniquePtr<INodeOutput>& Output)
```

Лямбда AST · строки 187–204

```
186 Захват лямбды — [&]
188 Объявляет — int32 OutputType = Output->GetDataType();
189 Вызывает ToNode->EnumerateInputs([&](const FString& InputName, const TUniquePtr<INodeInput>& Input) { // if input already has a connection, we cannot add another one and can skip it FConnection ExistingConnection; if (FindConnectionForInput(ToNodeHandle, InputName, ExistingConnection) != EGeometryFlowResult::Ok) { int32 InputType = Input->GetDataType(); if (OutputType == InputType) { TotalMatchesFound++; FromOutputName = OutputName; ToInputName = InputName; } } })
```

<a id="sym-249608"></a>

## FGraph::InferConnection::__anoncc5111930402::__anoncc5111930502

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 190 · function

```
FGraph::InferConnection::__anoncc5111930402::__anoncc5111930502(const FString& InputName, const TUniquePtr<INodeInput>& Input)
```

Лямбда AST · строки 190–203

```
189 Захват лямбды — [&]
192 Объявляет — FConnection ExistingConnection;
193 Если (FindConnectionForInput(ToNodeHandle, InputName, ExistingConnection) != EGeometryFlowResult::Ok)
195   Объявляет — int32 InputType = Input->GetDataType();
196   Если (OutputType == InputType)
198     Операция — TotalMatchesFound++
199     Записывает в FromOutputName значение OutputName
200     Записывает в ToInputName значение InputName
```

<a id="sym-249609"></a>

## FGraph::GetSourceNodes

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 217 · function

```
TSet<FGraph::FHandle> FGraph::GetSourceNodes() const
```

AST · строки 217–228

```
219 Объявляет — TSet<FHandle> SourceNodes;
220 Перебор — for (const TMap<FHandle, FNodeInfo>::ElementType& IdNodePair : AllNodes)
222   Если (IdNodePair.Value.Node->NodeInputs.Num() == 0)
224     Вызывает SourceNodes.Add(FHandle{ IdNodePair.Key })
227 Возвращает SourceNodes
```

<a id="sym-249610"></a>

## FGraph::GetNodesWithNoConnectedInputs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 230 · function

```
TSet<FGraph::FHandle> FGraph::GetNodesWithNoConnectedInputs() const
```

AST · строки 230–257

```
232 Объявляет — TSet<FHandle> NoInputNodes;
234 Перебор — for (const TMap<FHandle, FNodeInfo>::ElementType& IdNodePair : AllNodes)
236   Объявляет — FHandle NodeHandle = IdNodePair.Key;
237   Объявляет — TSafeSharedPtr<FNode> Node = IdNodePair.Value.Node;
239   Объявляет — bool bAnyInputConnected = false;
240   Вызывает Node->EnumerateInputs([this, NodeHandle, &bAnyInputConnected](const FString& InputName, const TUniquePtr<INodeInput>& Input) { FConnection ConnectionOut; EGeometryFlowResult FindResult = FindConnectionForInput(NodeHandle, InputName, ConnectionOut); if (FindResult == EGeometryFlowResult::Ok) { bAnyInputConnected = true; } })
250   Если (!bAnyInputConnected)
252     Вызывает NoInputNodes.Add(NodeHandle)
256 Возвращает NoInputNodes
```

<a id="sym-249611"></a>

## FGraph::GetNodesWithNoConnectedInputs::__anoncc5111930602

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 241 · function

```
FGraph::GetNodesWithNoConnectedInputs::__anoncc5111930602(const FString& InputName, const TUniquePtr<INodeInput>& Input)
```

Лямбда AST · строки 241–248

```
240 Захват лямбды — [this, NodeHandle, &bAnyInputConnected]
242 Объявляет — FConnection ConnectionOut;
243 Объявляет — EGeometryFlowResult FindResult = FindConnectionForInput(NodeHandle, InputName, ConnectionOut);
244 Если (FindResult == EGeometryFlowResult::Ok)
246   Записывает в bAnyInputConnected значение true
```

<a id="sym-249612"></a>

## FGraph::RemoveConnectionForInput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 261 · function

```
EGeometryFlowResult FGraph::RemoveConnectionForInput(FHandle ToNode,FString ToInput)
```

AST · строки 261–274

```
263 Цикл — for (int i = 0; i < Connections.Num(); ++i)
265   Объявляет — FConnection& Connection = Connections[i];
266   Если (Connection.ToNode == ToNode && Connection.ToInput == ToInput)
268     Вызывает Connections.RemoveAtSwap(i)
269     Возвращает EGeometryFlowResult::Ok
273 Возвращает EGeometryFlowResult::ConnectionDoesNotExist
```

<a id="sym-249613"></a>

## FGraph::FindInputConnections

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 276 · function

```
EGeometryFlowResult FGraph::FindInputConnections(FHandle ToNode,TArray<FGraph::FConnection> & ConnectionsOut) const
```

AST · строки 276–288

```
278 Если (!AllNodes.Contains(ToNode))
278   Возвращает EGeometryFlowResult::NodeDoesNotExist
280 Перебор — for (const FConnection& Connection : Connections)
282   Если (Connection.ToNode == ToNode)
284     Вызывает ConnectionsOut.Add(Connection)
287 Возвращает EGeometryFlowResult::Ok
```

<a id="sym-249614"></a>

## FGraph::FindConnectionForInput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 291 · function

```
EGeometryFlowResult FGraph::FindConnectionForInput(FHandle ToNode,FString ToInput,FConnection & ConnectionOut) const
```

AST · строки 291–302

```
293 Перебор — for (const FConnection& Connection : Connections)
295   Если (Connection.ToNode == ToNode && Connection.ToInput == ToInput)
297     Записывает в ConnectionOut значение Connection
298     Возвращает EGeometryFlowResult::Ok
301 Возвращает EGeometryFlowResult::ConnectionDoesNotExist
```

<a id="sym-249615"></a>

## FGraph::CountOutputConnections

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 305 · function

```
int32 FGraph::CountOutputConnections(FHandle FromNode,const FString & OutputName) const
```

AST · строки 305–316

```
307 Объявляет — int32 Count = 0;
308 Перебор — for (const FConnection& Connection : Connections)
310   Если (Connection.FromNode == FromNode && Connection.FromOutput == OutputName)
312     Операция — Count++
315 Возвращает Count
```

<a id="sym-249616"></a>

## FGraph::ComputeOutputData

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 320 · function

```
TSafeSharedPtr<IData> FGraph::ComputeOutputData(FHandle NodeHandle,FString OutputName,TUniquePtr<FEvaluationInfo> & EvaluationInfo,bool bStealOutputData)
```

AST · строки 320–428

```
326 Объявляет — TSafeSharedPtr<FNode> Node = FindNode(NodeHandle);
327 Вызывает check(Node)
330 Объявляет — TArray<FString> Outputs;
331 Вызывает Outputs.Add(OutputName)
332 Объявляет — TArray<FEvalRequirement> InputRequirements;
333 Вызывает Node->CollectRequirements({ OutputName }, InputRequirements)
336 Объявляет — FNamedDataMap DataIn;
338 Объявляет — TArray<TFuture<void>> AsyncFutures;
339 Объявляет — FRWLock DataInLock;
343 Цикл — for (int32 k = 0; k < InputRequirements.Num(); ++k)
345   Объявляет — FDataFlags DataFlags;
346   Объявляет — const FString& InputName = InputRequirements[k].InputName;
349   Объявляет — FConnection Connection;
350   Объявляет — EGeometryFlowResult FoundResult = FindConnectionForInput(NodeHandle, InputName, Connection);
352   Если (FoundResult == EGeometryFlowResult::ConnectionDoesNotExist)
354     Объявляет — TSafeSharedPtr<IData> DefaultData = Node->GetDefaultInputData(InputName);
356     Вызывает checkf(DefaultData != nullptr, TEXT("Node \"%s\" input \"%s\" is not connected and has no default value"), *Node->GetIdentifier(), *InputName)
357     Вызывает DataInLock.WriteLock()
358     Вызывает DataIn.Add(InputName, DefaultData, DataFlags)
359     Вызывает DataInLock.WriteUnlock()
360     Переходит к следующей итерации — continue;
363   Объявляет — ENodeCachingStrategy FromCachingStrategy = GetCachingStrategyForNode(Connection.FromNode);
367   Объявляет — int32 OutputUsageCount = CountOutputConnections(Connection.FromNode, Connection.FromOutput);
368   Объявляет — bool bStealDataForInput = false;
369   Если (OutputUsageCount == 1 && InputRequirements[k].InputFlags.bCanTransformInput && FromCachingStrategy != ENodeCachingStrategy::AlwaysCache)
373     Записывает в bStealDataForInput значение true
374     Записывает в DataFlags.bIsMutableData значение true
377   Объявляет — TFuture<void> Future = Async(GeometryFlowGraphAsyncExecTarget, [this, &DataIn, &DataInLock, &InputName, DataFlags, Connection, &EvaluationInfo, bStealDataForInput] () { // recursively fetch Data coming in to this Input via Connection TSafeSharedPtr<IData> UpstreamData = ComputeOutputData(Connection.FromNode, Connection.FromOutput, EvaluationInfo, bStealDataForInput); DataInLock.WriteLock(); DataIn.Add(InputName, UpstreamData, DataFlags); DataInLock.WriteUnlock(); });
388   Вызывает AsyncFutures.Emplace(MoveTemp(Future))
391 Перебор — for (TFuture<void>& Future : AsyncFutures)
393   Вызывает Future.Wait()
396 Вызывает check(DataIn.GetNames().Num() == InputRequirements.Num())
398 Если (EvaluationInfo && EvaluationInfo->Progress && EvaluationInfo->Progress->Cancelled())
400   Возвращает nullptr
404 Объявляет — FNamedDataMap DataOut;
405 Вызывает DataOut.Add(OutputName)
407 Объявляет — TSafeSharedPtr<FRWLock> NodeLock = FindNodeLock(NodeHandle);
408 Вызывает NodeLock->WriteLock()
409 Вызывает Node->Evaluate(DataIn, DataOut, EvaluationInfo)
410 Вызывает NodeLock->WriteUnlock()
412 Если (EvaluationInfo)
414   Вызывает EvaluationInfo->CountEvaluation(Node.Get())
416   Если (EvaluationInfo->Progress && EvaluationInfo->Progress->Cancelled())
418     Возвращает nullptr
423 Объявляет — TSafeSharedPtr<IData> Result = (bStealOutputData) ? Node->StealOutput(OutputName) : DataOut.FindData(OutputName);
426 Вызывает check(Result)
427 Возвращает Result
```

<a id="sym-249617"></a>

## FGraph::ComputeOutputData::__anoncc5111930702

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 379 · function

```
FGraph::ComputeOutputData::__anoncc5111930702()
```

Лямбда AST · строки 379–386

```
378 Захват лямбды — [this, &DataIn, &DataInLock, &InputName, DataFlags, Connection, &EvaluationInfo, bStealDataForInput]
381 Объявляет — TSafeSharedPtr<IData> UpstreamData = ComputeOutputData(Connection.FromNode, Connection.FromOutput, EvaluationInfo, bStealDataForInput);
383 Вызывает DataInLock.WriteLock()
384 Вызывает DataIn.Add(InputName, UpstreamData, DataFlags)
385 Вызывает DataInLock.WriteUnlock()
```

<a id="sym-249618"></a>

## FGraph::CanComputeOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 431 · function

```
bool FGraph::CanComputeOutput(FHandle NodeHandle,FString OutputName)
```

AST · строки 431–484

```
433 Объявляет — TSafeSharedPtr<FNode> Node = FindNode(NodeHandle);
434 Если (!Node)
434   Возвращает false
436 Объявляет — TArray<FEvalRequirement> InputRequirements;
437 Вызывает Node->CollectRequirements({ OutputName }, InputRequirements)
439 Объявляет — const int NumInputRequirements = InputRequirements.Num();
441 Объявляет — TArray<TFuture<bool>> AsyncFutures;
442 Вызывает AsyncFutures.Reserve(NumInputRequirements)
445 Цикл — for (int32 k = 0; k < NumInputRequirements; ++k)
447   Объявляет — const FString& InputName = InputRequirements[k].InputName;
450   Объявляет — FConnection Connection;
451   Объявляет — EGeometryFlowResult FoundResult = FindConnectionForInput(NodeHandle, InputName, Connection);
453   Если (FoundResult == EGeometryFlowResult::ConnectionDoesNotExist)
455     Объявляет — TSafeSharedPtr<IData> DefaultData = Node->GetDefaultInputData(InputName);
456     Если (!DefaultData)
458       Возвращает false
460     Переходит к следующей итерации — continue;
464   Объявляет — TFuture<bool> Future = Async(GeometryFlowGraphAsyncExecTarget, [this, &InputName, Connection]() { // recursively look upstream from this Input via Connection const bool ValidUpstream = CanComputeOutput(Connection.FromNode, Connection.FromOutput); return ValidUpstream; });
473   Вызывает AsyncFutures.Emplace(MoveTemp(Future))
476 Объявляет — bool bAllInputsValid = true;
477 Перебор — for (TFuture<bool>& Future : AsyncFutures)
479   Вызывает Future.Wait()
480   Записывает в bAllInputsValid значение bAllInputsValid && Future.Get()
483 Возвращает bAllInputsValid
```

<a id="sym-249619"></a>

## FGraph::CanComputeOutput::__anoncc5111930802

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 466 · function

```
FGraph::CanComputeOutput::__anoncc5111930802()
```

Лямбда AST · строки 466–471

```
465 Захват лямбды — [this, &InputName, Connection]
468 Объявляет — const bool ValidUpstream = CanComputeOutput(Connection.FromNode, Connection.FromOutput);
469 Возвращает ValidUpstream
```

<a id="sym-249620"></a>

## FGraph::VistDependencies

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 486 · function

```
bool FGraph::VistDependencies(FHandle NodeHandle,TFunctionRef<bool (FGraph::FHandle)> Visitor) const
```

AST · строки 486–535

```
488 Объявляет — TSafeSharedPtr<FNode> Node = FindNode(NodeHandle);
489 Если (!Node)
489   Возвращает false
491 Объявляет — TArray<FEvalRequirement> InputRequirements;
492 Вызывает Node->CollectAllRequirements(InputRequirements)
494 Объявляет — const int NumInputRequirements = InputRequirements.Num();
496 Объявляет — TArray<TFuture<bool>> AsyncFutures;
497 Вызывает AsyncFutures.Reserve(NumInputRequirements)
500 Цикл — for (int32 k = 0; k < NumInputRequirements; ++k)
502   Объявляет — const FString& InputName = InputRequirements[k].InputName;
505   Объявляет — FConnection Connection;
506   Объявляет — EGeometryFlowResult FoundResult = FindConnectionForInput(NodeHandle, InputName, Connection);
508   Если (FoundResult == EGeometryFlowResult::ConnectionDoesNotExist)
510     Переходит к следующей итерации — continue;
514   Объявляет — TFuture<bool> Future = Async(GeometryFlowGraphAsyncExecTarget, [this, &InputName, Connection, Visitor]() { if (Visitor(Connection.FromNode)) return true; // recursively look upstream from this Input via Connection const bool UpstreamResult = VistDependencies(Connection.FromNode, Visitor); return UpstreamResult; });
524   Вызывает AsyncFutures.Emplace(MoveTemp(Future))
527 Объявляет — bool bVisitorTerminated = false;
528 Перебор — for (TFuture<bool>& Future : AsyncFutures)
530   Вызывает Future.Wait()
531   Записывает в bVisitorTerminated значение bVisitorTerminated || Future.Get()
534 Возвращает bVisitorTerminated
```

<a id="sym-249621"></a>

## FGraph::VistDependencies::__anoncc5111930902

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 516 · function

```
FGraph::VistDependencies::__anoncc5111930902()
```

Лямбда AST · строки 516–522

```
515 Захват лямбды — [this, &InputName, Connection, Visitor]
517 Если (Visitor(Connection.FromNode))
517   Возвращает true
520 Объявляет — const bool UpstreamResult = VistDependencies(Connection.FromNode, Visitor);
521 Возвращает UpstreamResult
```

<a id="sym-249622"></a>

## FGraph::ConfigureCachingStrategy

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 540 · function

```
void FGraph::ConfigureCachingStrategy(ENodeCachingStrategy NewStrategy)
```

AST · строки 540–548

```
542 Если (NewStrategy != DefaultCachingStrategy && ensure(NewStrategy != ENodeCachingStrategy::Default) )
544   Записывает в DefaultCachingStrategy значение NewStrategy
```

<a id="sym-249623"></a>

## FGraph::SetNodeCachingStrategy

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 551 · function

```
EGeometryFlowResult FGraph::SetNodeCachingStrategy(FHandle NodeHandle,ENodeCachingStrategy Strategy)
```

AST · строки 551–560

```
553 Объявляет — FNodeInfo* Found = AllNodes.Find(NodeHandle);
554 Если (!ensure(Found != nullptr))
556   Возвращает EGeometryFlowResult::NodeDoesNotExist
558 Записывает в Found->CachingStrategy значение Strategy
559 Возвращает EGeometryFlowResult::Ok
```

<a id="sym-249624"></a>

## FGraph::DebugDumpGraph

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 563 · function

```
FString FGraph::DebugDumpGraph(TFunction<bool (TSafeSharedPtr<FNode>)> IncludeNodeFn) const
```

AST · строки 563–617

```
567 Объявляет — FString Out;
570 Перебор — for (const TPair<FHandle, FNodeInfo>& NodeHandleAndInfo : AllNodes)
572   Если (!NodeHandleAndInfo.Value.Node)
574     Возвращает "Error"
577   Если (!IncludeNodeFn(NodeHandleAndInfo.Value.Node))
579     Переходит к следующей итерации — continue;
582   Объявляет — FString NodeName = NodeHandleAndInfo.Value.Node->GetIdentifier();
583   Обновляет Out операцией += с NodeName + "\n"
587 Перебор — for (const FConnection& Connection : Connections)
589   Объявляет — FHandle FromHandle = Connection.FromNode;
590   Если (!AllNodes.Find(FromHandle) || !AllNodes.Find(FromHandle)->Node)
592     Возвращает "Error"
595   Объявляет — TSafeSharedPtr<FNode> FromNode = AllNodes.Find(FromHandle)->Node;
596   Если (!IncludeNodeFn(FromNode))
598     Переходит к следующей итерации — continue;
601   Объявляет — FHandle ToHandle = Connection.ToNode;
602   Если (!AllNodes.Find(ToHandle) || !AllNodes.Find(ToHandle)->Node)
604     Возвращает "Error"
607   Объявляет — TSafeSharedPtr<FNode> ToNode = AllNodes.Find(ToHandle)->Node;
608   Если (!IncludeNodeFn(ToNode))
610     Переходит к следующей итерации — continue;
613   Обновляет Out операцией += с FromNode->GetIdentifier() + " " + ToNode->GetIdentifier() + "\n"
616 Возвращает Out
```

<a id="sym-249625"></a>

## FGraph::Serialize

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 620 · function

```
void FGraph::Serialize(FArchive & Ar)
```

AST · строки 620–687

```
624 Если (Ar.IsSaving())
626   Объявляет — float CurrentVersion = GetVersionID();
627   Операция — Ar << CurrentVersion
629 Иначе
631   Объявляет — float ArchievedVersion;
632   Операция — Ar << ArchievedVersion
634   Если (!ensureMsgf(ArchievedVersion == GetVersionID(), TEXT("Unable to load Geometry Flow Graph Version %f"), ArchievedVersion))
637     Завершает вызов без значения
641 Операция — Ar << NodeCounter
643 Операция — Ar << Connections
645 Если (Ar.IsSaving())
647   Объявляет — int32 NumNodes = AllNodes.Num();
648   Операция — Ar << NumNodes
650   Перебор — for (TPair<FHandle, FNodeInfo>& Pair : AllNodes)
652     Объявляет — FHandle Handle = Pair.Key;
653     Объявляет — FNodeInfo& NodeInfo = Pair.Value;
654     Объявляет — FName NodeTypeName = NodeInfo.Node->GetType();
655     Объявляет — FString Identifier = NodeInfo.Node->GetIdentifier();
656     Вызывает checkSlow(NodeTypeName == NodeInfo.NodeTypeName)
657     Операция — Ar << Handle
658     Операция — Ar << NodeTypeName
659     Операция — Ar << NodeInfo.CachingStrategy
660     Операция — Ar << Identifier
662     Вызывает NodeInfo.Node->Serialize(Ar)
665 Иначе
665   Если (Ar.IsLoading())
667     Объявляет — int32 NumNodes = 0;
668     Операция — Ar << NumNodes
670     Цикл — for (int32 i = 0; i < NumNodes; ++i)
672       Объявляет — FHandle Handle;
673       Объявляет — FName NodeTypeName;
674       Объявляет — ENodeCachingStrategy CachingStrategy;
675       Объявляет — FString Identifier;
677       Операция — Ar << Handle
678       Операция — Ar << NodeTypeName
679       Операция — Ar << CachingStrategy
680       Операция — Ar << Identifier
682       Объявляет — const ENodeAddResult AddResult = AddNodeOfType(NodeTypeName, Handle, Identifier, CachingStrategy);
683       Вызывает checkSlow(AddResult == ENodeAddResult::Success)
684       Вызывает ApplyToNode(Handle, [&Ar](FNode& Node) { Node.Serialize(Ar); })
```

<a id="sym-249626"></a>

## FGraph::Serialize::__anoncc5111930a02

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowGraph.cpp, строка 684 · function

```
FGraph::Serialize::__anoncc5111930a02(FNode& Node)
```

Лямбда AST · строки 684–684

```
684 Захват лямбды — [&Ar]
684 Вызывает Node.Serialize(Ar)
```

<a id="sym-249627"></a>

## FNode::AddInput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 8 · function

```
void FNode::AddInput(FString Name,TUniquePtr<INodeInput> && Input,TSafeSharedPtr<IData> DefaultData)
```

AST · строки 8–20

```
11 Если (DefaultData)
13   Вызывает InputDefaultValues.Add(Name, DefaultData)
16 Объявляет — FNodeInputInfo NodeInputInfo;
17 Записывает в NodeInputInfo.Name значение Name
18 Записывает в NodeInputInfo.Input значение MoveTemp(Input)
19 Вызывает NodeInputs.Add(MoveTemp(NodeInputInfo))
```

<a id="sym-249628"></a>

## FNode::AddOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 21 · function

```
void FNode::AddOutput(FString Name,TUniquePtr<INodeOutput> && Output)
```

AST · строки 21–29

```
25 Объявляет — FNodeOutputInfo NodeOutputInfo;
26 Записывает в NodeOutputInfo.Name значение Name
27 Записывает в NodeOutputInfo.Output значение MoveTemp(Output)
28 Вызывает NodeOutputs.Add(MoveTemp(NodeOutputInfo))
```

<a id="sym-249629"></a>

## FNode::GetInputType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 32 · function

```
EGeometryFlowResult FNode::GetInputType(FString Name,int32 & TypeOut) const
```

AST · строки 32–41

```
34 Объявляет — int32 Index = NodeInputs.IndexOfByPredicate([&](const FNodeInputInfo& Input) { return Input.Name == Name; });
35 Если (Index != INDEX_NONE)
37   Записывает в TypeOut значение NodeInputs[Index].Input->GetDataType()
38   Возвращает EGeometryFlowResult::Ok
40 Возвращает EGeometryFlowResult::InputDoesNotExist
```

<a id="sym-249630"></a>

## FNode::GetInputType::__anon1f0996270102

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 34 · function

```
FNode::GetInputType::__anon1f0996270102(const FNodeInputInfo& Input)
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — [&]
34 Возвращает Input.Name == Name
```

<a id="sym-249631"></a>

## FNode::GetInputFlags

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 43 · function

```
FNodeInputFlags FNode::GetInputFlags(FString InputName) const
```

AST · строки 43–51

```
45 Объявляет — int32 Index = NodeInputs.IndexOfByPredicate([&](const FNodeInputInfo& Input) { return Input.Name == InputName; });
46 Если (ensure(Index != INDEX_NONE))
48   Возвращает NodeInputs[Index].Input->GetInputFlags()
50 Возвращает FNodeInputFlags()
```

<a id="sym-249632"></a>

## FNode::GetInputFlags::__anon1f0996270202

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 45 · function

```
FNode::GetInputFlags::__anon1f0996270202(const FNodeInputInfo& Input)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — [&]
45 Возвращает Input.Name == InputName
```

<a id="sym-249633"></a>

## FNode::GetOutputType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 53 · function

```
EGeometryFlowResult FNode::GetOutputType(FString Name,int32 & TypeOut) const
```

AST · строки 53–62

```
55 Объявляет — int32 Index = NodeOutputs.IndexOfByPredicate([&](const FNodeOutputInfo& Output) { return Output.Name == Name; });
56 Если (Index != INDEX_NONE)
58   Записывает в TypeOut значение NodeOutputs[Index].Output->GetDataType()
59   Возвращает EGeometryFlowResult::Ok
61 Возвращает EGeometryFlowResult::OutputDoesNotExist
```

<a id="sym-249634"></a>

## FNode::GetOutputType::__anon1f0996270302

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 55 · function

```
FNode::GetOutputType::__anon1f0996270302(const FNodeOutputInfo& Output)
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — [&]
55 Возвращает Output.Name == Name
```

<a id="sym-249635"></a>

## FNode::EnumerateInputs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 65 · function

```
void FNode::EnumerateInputs(TFunctionRef<void (const FString & Name,const TUniquePtr<INodeInput> & Input)> EnumerateFunc) const
```

AST · строки 65–72

```
67 Перебор — for (const FNodeInputInfo& InputInfo : NodeInputs)
69   Вызывает EnumerateFunc(InputInfo.Name, InputInfo.Input)
```

<a id="sym-249636"></a>

## FNode::EnumerateOutputs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 74 · function

```
void FNode::EnumerateOutputs(TFunctionRef<void (const FString & Name,const TUniquePtr<INodeOutput> & Output)> EnumerateFunc) const
```

AST · строки 74–80

```
76 Перебор — for (const FNodeOutputInfo& OutputInfo : NodeOutputs)
78   Вызывает EnumerateFunc(OutputInfo.Name, OutputInfo.Output)
```

<a id="sym-249637"></a>

## FNode::IsOutputAvailable

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 83 · function

```
bool FNode::IsOutputAvailable(FString OutputName) const
```

AST · строки 83–94

```
85 Перебор — for (const FNodeOutputInfo& OutputInfo : NodeOutputs)
87   Если (OutputInfo.Name == OutputName)
89     Возвращает OutputInfo.Output->HasCachedOutput()
92 Вызывает ensure(false)
93 Возвращает false
```

<a id="sym-249638"></a>

## FNode::StealOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 97 · function

```
TSafeSharedPtr<IData> FNode::StealOutput(FString OutputName)
```

AST · строки 97–108

```
99 Перебор — for (const FNodeOutputInfo& OutputInfo : NodeOutputs)
101   Если (OutputInfo.Name == OutputName)
103     Возвращает OutputInfo.Output->StealOutput()
106 Вызывает ensure(false)
107 Возвращает TSafeSharedPtr<IData>()
```

<a id="sym-249639"></a>

## FNode::CollectRequirements

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 111 · function

```
void FNode::CollectRequirements(const TArray<FString> & Outputs,TArray<FEvalRequirement> & RequiredInputsOut)
```

AST · строки 111–133

```
113 Вызывает RequiredInputsOut.Reset()
115 Объявляет — int32 FoundOutputs = 0;
116 Перебор — for (const FNodeOutputInfo& OutputInfo : NodeOutputs)
118   Если (Outputs.Contains(OutputInfo.Name))
120     Операция — FoundOutputs++
123 Если (ensure(FoundOutputs != 0) == false)
125   Завершает вызов без значения
128 Перебор — for ( const FNodeInputInfo & InputInfo : NodeInputs )
130   Объявляет — FEvalRequirement Requirement(InputInfo.Name, InputInfo.Input->GetInputFlags());
131   Вызывает RequiredInputsOut.Add(Requirement)
```

<a id="sym-249640"></a>

## FNode::CollectAllRequirements

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 136 · function

```
void FNode::CollectAllRequirements(TArray<FEvalRequirement> & RequiredInputsOut)
```

AST · строки 136–144

```
138 Вызывает RequiredInputsOut.Reset()
139 Перебор — for (const FNodeInputInfo& InputInfo : NodeInputs)
141   Объявляет — FEvalRequirement Requirement(InputInfo.Name, InputInfo.Input->GetInputFlags());
142   Вызывает RequiredInputsOut.Add(Requirement)
```

<a id="sym-249641"></a>

## FNode::ConfigureInputFlags

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 147 · function

```
void FNode::ConfigureInputFlags(const FString & InputName,FNodeInputFlags Flags)
```

AST · строки 147–154

```
149 Объявляет — int32 Index = NodeInputs.IndexOfByPredicate([&](const FNodeInputInfo& Input) { return Input.Name == InputName; });
150 Если (ensure(Index != INDEX_NONE))
152   Возвращает NodeInputs[Index].Input->SetInputFlags(Flags)
```

<a id="sym-249642"></a>

## FNode::ConfigureInputFlags::__anon1f0996270402

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 149 · function

```
FNode::ConfigureInputFlags::__anon1f0996270402(const FNodeInputInfo& Input)
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — [&]
149 Возвращает Input.Name == InputName
```

<a id="sym-249643"></a>

## FNode::IsInputDirty

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 157 · function

```
bool FNode::IsInputDirty(FString Name,int32 NewTimestamp) const
```

AST · строки 157–165

```
159 Объявляет — int32 Index = NodeInputs.IndexOfByPredicate([&](const FNodeInputInfo& Input) { return Input.Name == Name; });
160 Если (ensure(Index != INDEX_NONE))
162   Возвращает NodeInputs[Index].LastTimestamp != NewTimestamp
164 Возвращает true
```

<a id="sym-249644"></a>

## FNode::IsInputDirty::__anon1f0996270502

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 159 · function

```
FNode::IsInputDirty::__anon1f0996270502(const FNodeInputInfo& Input)
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — [&]
159 Возвращает Input.Name == Name
```

<a id="sym-249645"></a>

## FNode::CheckIsInputDirtyAndUpdate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 167 · function

```
bool FNode::CheckIsInputDirtyAndUpdate(FString Name,int32 NewTimestamp)
```

AST · строки 167–180

```
169 Объявляет — bool bDirty = true;
170 Объявляет — int32 Index = NodeInputs.IndexOfByPredicate([&](const FNodeInputInfo& Input) { return Input.Name == Name; });
171 Если (ensure(Index != INDEX_NONE))
173   Записывает в bDirty значение NodeInputs[Index].LastTimestamp != NewTimestamp
174   Если (bDirty)
176     Записывает в NodeInputs[Index].LastTimestamp значение NewTimestamp
179 Возвращает bDirty
```

<a id="sym-249646"></a>

## FNode::CheckIsInputDirtyAndUpdate::__anon1f0996270602

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 170 · function

```
FNode::CheckIsInputDirtyAndUpdate::__anon1f0996270602(const FNodeInputInfo& Input)
```

Лямбда AST · строки 170–170

```
170 Захват лямбды — [&]
170 Возвращает Input.Name == Name
```

<a id="sym-249647"></a>

## FNode::UpdateInputTimestamp

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 183 · function

```
void FNode::UpdateInputTimestamp(FString InputName,int32 NewTimestamp)
```

AST · строки 183–190

```
185 Объявляет — int32 Index = NodeInputs.IndexOfByPredicate([&](const FNodeInputInfo& Input) { return Input.Name == InputName; });
186 Если (ensure(Index != INDEX_NONE))
188   Записывает в NodeInputs[Index].LastTimestamp значение NewTimestamp
```

<a id="sym-249648"></a>

## FNode::UpdateInputTimestamp::__anon1f0996270702

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 185 · function

```
FNode::UpdateInputTimestamp::__anon1f0996270702(const FNodeInputInfo& Input)
```

Лямбда AST · строки 185–185

```
185 Захват лямбды — [&]
185 Возвращает Input.Name == InputName
```

<a id="sym-249649"></a>

## FNode::SetOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 192 · function

```
void FNode::SetOutput(const FString & OutputName,TSafeSharedPtr<IData> NewData)
```

AST · строки 192–202

```
197 Объявляет — int32 Index = NodeOutputs.IndexOfByPredicate([&](const FNodeOutputInfo& Output) { return Output.Name == OutputName; });
198 Если (ensure(Index != INDEX_NONE))
200   Вызывает NodeOutputs[Index].Output->UpdateOutput(NewData)
```

<a id="sym-249650"></a>

## FNode::SetOutput::__anon1f0996270802

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 197 · function

```
FNode::SetOutput::__anon1f0996270802(const FNodeOutputInfo& Output)
```

Лямбда AST · строки 197–197

```
197 Захват лямбды — [&]
197 Возвращает Output.Name == OutputName
```

<a id="sym-249651"></a>

## FNode::GetOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 205 · function

```
TSafeSharedPtr<IData> FNode::GetOutput(const FString & OutputName) const
```

AST · строки 205–213

```
207 Объявляет — int32 Index = NodeOutputs.IndexOfByPredicate([&](const FNodeOutputInfo& Output) { return Output.Name == OutputName; });
208 Если (ensure(Index != INDEX_NONE))
210   Возвращает NodeOutputs[Index].Output->GetOutput()
212 Возвращает nullptr
```

<a id="sym-249652"></a>

## FNode::GetOutput::__anon1f0996270902

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 207 · function

```
FNode::GetOutput::__anon1f0996270902(const FNodeOutputInfo& Output)
```

Лямбда AST · строки 207–207

```
207 Захват лямбды — [&]
207 Возвращает Output.Name == OutputName
```

<a id="sym-249653"></a>

## FNode::ClearOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 215 · function

```
void FNode::ClearOutput(const FString & OutputName)
```

AST · строки 215–222

```
217 Объявляет — int32 Index = NodeOutputs.IndexOfByPredicate([&](const FNodeOutputInfo& Output) { return Output.Name == OutputName; });
218 Если (ensure(Index != INDEX_NONE))
220   Вызывает NodeOutputs[Index].Output->ClearOutputCache()
```

<a id="sym-249654"></a>

## FNode::ClearOutput::__anon1f0996270a02

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 217 · function

```
FNode::ClearOutput::__anon1f0996270a02(const FNodeOutputInfo& Output)
```

Лямбда AST · строки 217–217

```
217 Захват лямбды — [&]
217 Возвращает Output.Name == OutputName
```

<a id="sym-249655"></a>

## FNode::ClearAllOutputs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 224 · function

```
void FNode::ClearAllOutputs()
```

AST · строки 224–230

```
226 Перебор — for (FNodeOutputInfo& OutputInfo : NodeOutputs)
228   Вызывает OutputInfo.Output->ClearOutputCache()
```

<a id="sym-249656"></a>

## FNode::FindAndUpdateInputForEvaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 232 · function

```
TSafeSharedPtr<IData> FNode::FindAndUpdateInputForEvaluate(const FString & InputName,const FNamedDataMap & DatasIn,bool & bAccumModifiedOut,bool & bAccumValidOut)
```

AST · строки 232–247

```
235 Если (ensure(DatasIn.Contains(InputName)) == false)
237   Записывает в bAccumValidOut значение false
238   Возвращает TSafeSharedPtr<IData>()
240 Иначе
242   Объявляет — TSafeSharedPtr<IData> Argument = DatasIn.FindData(InputName);
243   Объявляет — bool bInputModified = CheckIsInputDirtyAndUpdate(InputName, Argument->GetTimestamp());
244   Обновляет bAccumModifiedOut операцией |= с bInputModified
245   Возвращает Argument
```

<a id="sym-249657"></a>

## FEvaluationInfo::FEvaluationInfo

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 255 · function

```
FEvaluationInfo::FEvaluationInfo()
```

AST · строки 255–259

```
257 Записывает в EvaluationsCount значение 0
258 Записывает в ComputesCount значение 0
```

<a id="sym-249658"></a>

## FEvaluationInfo::Reset

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 261 · function

```
void FEvaluationInfo::Reset()
```

AST · строки 261–265

```
263 Записывает в EvaluationsCount значение 0
264 Записывает в ComputesCount значение 0
```

<a id="sym-249659"></a>

## FEvaluationInfo::CountEvaluation

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 267 · function

```
void FEvaluationInfo::CountEvaluation(FNode * Node)
```

AST · строки 267–270

```
269 Операция — EvaluationsCount++
```

<a id="sym-249660"></a>

## FEvaluationInfo::CountCompute

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNode.cpp, строка 272 · function

```
void FEvaluationInfo::CountCompute(FNode * Node)
```

AST · строки 272–275

```
274 Операция — ComputesCount++
```

<a id="sym-249661"></a>

## UE::GeometryFlow::FNodeFactory::GetInstance

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNodeFactory.cpp, строка 7 · function

```
UE::GeometryFlow::FNodeFactory & UE::GeometryFlow::FNodeFactory::GetInstance()
```

Границы Ctags · строки 7–10

```
9 Возвращает TLazySingleton< UE::GeometryFlow::FNodeFactory >::Get()
```

<a id="sym-249662"></a>

## UE::GeometryFlow::FNodeFactory::TearDown

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GeometryFlowNodeFactory.cpp, строка 12 · function

```
void UE::GeometryFlow::FNodeFactory::TearDown()
```

Границы Ctags · строки 12–15

```
14 Вызывает TLazySingleton< UE::GeometryFlow::FNodeFactory >::TearDown()
```

<a id="sym-249663"></a>

## UE::GeometryFlow::FCoreNodeRegistration::RegisterNodes

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Private/GometryFlowCoreNodeRegistration.cpp, строка 27 · function

```
void UE::GeometryFlow::FCoreNodeRegistration::RegisterNodes()
```

AST · строки 27–46

```
29 Объявляет — FString CategoryName("Basic Types");
31 Вызывает GEOMETRYFLOW_REGISTER_BASIC_TYPES(Int32)
32 Вызывает GEOMETRYFLOW_REGISTER_BASIC_TYPES(Float)
33 Вызывает GEOMETRYFLOW_REGISTER_BASIC_TYPES(Double)
34 Вызывает GEOMETRYFLOW_REGISTER_BASIC_TYPES(Vector3f)
35 Вызывает GEOMETRYFLOW_REGISTER_BASIC_TYPES(Vector3d)
36 Вызывает GEOMETRYFLOW_REGISTER_BASIC_TYPES(Name)
38 Вызывает GEOMETRYFLOW_REGISTER_BASIC_USTRUCT_TYPES(Int32)
39 Вызывает GEOMETRYFLOW_REGISTER_BASIC_USTRUCT_TYPES(Float)
40 Вызывает GEOMETRYFLOW_REGISTER_BASIC_USTRUCT_TYPES(Double)
41 Вызывает GEOMETRYFLOW_REGISTER_BASIC_USTRUCT_TYPES(Vector3f)
42 Вызывает GEOMETRYFLOW_REGISTER_BASIC_USTRUCT_TYPES(Vector3d)
43 Вызывает GEOMETRYFLOW_REGISTER_BASIC_USTRUCT_TYPES(Name)
45 Вызывает FNodeFactory::GetInstance().RegisterType< FAddFloatNode >(FString("AddFloat"), CategoryName)
```

<a id="sym-249664"></a>

## UE::GeometryFlow::TBinaryOpLambdaNode::InParamArg1

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/BinaryOpLambdaNode.h, строка 25 · function

```
const FString UE::GeometryFlow::TBinaryOpLambdaNode::InParamArg1()
```

Возвращает результат TEXT с аргументами "Operand1". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает TEXT("Operand1")
```

<a id="sym-249665"></a>

## UE::GeometryFlow::TBinaryOpLambdaNode::InParamArg2

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/BinaryOpLambdaNode.h, строка 26 · function

```
const FString UE::GeometryFlow::TBinaryOpLambdaNode::InParamArg2()
```

Возвращает результат TEXT с аргументами "Operand2". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("Operand2")
```

<a id="sym-249666"></a>

## UE::GeometryFlow::TBinaryOpLambdaNode::OutParamResult

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/BinaryOpLambdaNode.h, строка 27 · function

```
const FString UE::GeometryFlow::TBinaryOpLambdaNode::OutParamResult()
```

Возвращает результат TEXT с аргументами "Result". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает TEXT("Result")
```

<a id="sym-249667"></a>

## UE::GeometryFlow::TBinaryOpLambdaNode::TBinaryOpLambdaNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/BinaryOpLambdaNode.h, строка 30 · function

```
UE::GeometryFlow::TBinaryOpLambdaNode::TBinaryOpLambdaNode()
```

AST · строки 30–36

```
32 Вызывает AddInput(InParamArg1(), MakeUnique<TBasicNodeInput<T, StorageTypeIdentifier>>())
33 Вызывает AddInput(InParamArg2(), MakeUnique<TBasicNodeInput<T, StorageTypeIdentifier>>())
35 Вызывает AddOutput(OutParamResult(), MakeUnique<TBasicNodeOutput<T, StorageTypeIdentifier>>())
```

<a id="sym-249668"></a>

## UE::GeometryFlow::TBinaryOpLambdaNode::TBinaryOpLambdaNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/BinaryOpLambdaNode.h, строка 39 · function

```
UE::GeometryFlow::TBinaryOpLambdaNode::TBinaryOpLambdaNode(TUniqueFunction<T (const T & A,const T & B)> && OpFuncIn)
```

AST · строки 39–42

```
39 Инициализирует — : TBinaryOpLambdaNode()
41 Записывает в OpFunc значение MoveTemp(OpFuncIn)
```

<a id="sym-249669"></a>

## UE::GeometryFlow::TBinaryOpLambdaNode::Evaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/BinaryOpLambdaNode.h, строка 44 · function

```
void UE::GeometryFlow::TBinaryOpLambdaNode::Evaluate(const FNamedDataMap & DatasIn,FNamedDataMap & DatasOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 44–73

```
49 Если (ensure(DatasOut.Contains(OutParamResult())))
51   Объявляет — bool bAnyInputsModified = false, bAllInputsValid = true;
52   Объявляет — TSafeSharedPtr<IData> Arg1 = FindAndUpdateInputForEvaluate(InParamArg1(), DatasIn, bAnyInputsModified, bAllInputsValid);
53   Объявляет — TSafeSharedPtr<IData> Arg2 = FindAndUpdateInputForEvaluate(InParamArg2(), DatasIn, bAnyInputsModified, bAllInputsValid);
54   Если (bAllInputsValid)
56     Если (bAnyInputsModified)
58       Объявляет — T A, B;
59       Вызывает Arg1->GetDataCopy(A, StorageTypeIdentifier)
60       Вызывает Arg2->GetDataCopy(B, StorageTypeIdentifier)
62       Объявляет — T BinaryOpResult = OpFunc(A, B);
64       Объявляет — TSafeSharedPtr<DataType> Result = MakeSafeShared<DataType>();
65       Вызывает Result->SetData(BinaryOpResult)
66       Вызывает SetOutput(OutParamResult(), Result)
68       Вызывает EvaluationInfo->CountCompute(this)
70     Вызывает DatasOut.SetData(OutParamResult(), GetOutput(OutParamResult()) )
```

<a id="sym-249670"></a>

## UE::GeometryFlow::TSwitchNode::StaticType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/SwitchNode.h, строка 33 · function

```
FName UE::GeometryFlow::TSwitchNode::StaticType()
```

AST · строки 33–37

```
35 Объявляет — FString NodeTypeName = FString::Printf(TEXT("FSwitchNode%02dInputs%02dType"), NumInputs, StorageTypeIdentifier);
36 Возвращает FName(*NodeTypeName)
```

<a id="sym-249671"></a>

## UE::GeometryFlow::TSwitchNode::GetType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/SwitchNode.h, строка 38 · function

```
FName UE::GeometryFlow::TSwitchNode::GetType() const
```

Возвращает результат StaticType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает StaticType()
```

<a id="sym-249672"></a>

## UE::GeometryFlow::TSwitchNode::IsA

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/SwitchNode.h, строка 39 · function

```
bool UE::GeometryFlow::TSwitchNode::IsA(FName InType) const
```

AST · строки 39–39

```
39 Возвращает InType.ToString().Equals(StaticType().ToString()) || Super::IsA(InType)
```

<a id="sym-249673"></a>

## UE::GeometryFlow::TSwitchNode::GetVersionID

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/SwitchNode.h, строка 40 · function

```
int32 UE::GeometryFlow::TSwitchNode::GetVersionID() const
```

AST · строки 40–40

```
40 Возвращает NodeVersion
```

<a id="sym-249674"></a>

## UE::GeometryFlow::TSwitchNode::InParamValue

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/SwitchNode.h, строка 48 · function

```
const FString UE::GeometryFlow::TSwitchNode::InParamValue(int32 InputNum)
```

AST · строки 48–51

```
50 Возвращает FString::Printf(TEXT("Input%d"), InputNum)
```

<a id="sym-249675"></a>

## UE::GeometryFlow::TSwitchNode::OutParamValue

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/SwitchNode.h, строка 53 · function

```
const FString UE::GeometryFlow::TSwitchNode::OutParamValue()
```

Возвращает результат TEXT с аргументами "Output". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает TEXT("Output")
```

<a id="sym-249676"></a>

## UE::GeometryFlow::TSwitchNode::TSwitchNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/SwitchNode.h, строка 56 · function

```
UE::GeometryFlow::TSwitchNode::TSwitchNode()
```

AST · строки 56–73

```
59 Цикл — for (int32 k = 0; k < NumInputs; ++k)
61   Вызывает AddInput(InParamValue(k), MakeUnique<TBasicNodeInput<T, StorageTypeIdentifier>>())
64 Вызывает AddOutput(OutParamValue(), MakeUnique<TBasicNodeOutput<T, StorageTypeIdentifier>>())
67 Цикл — for (int32 k = 0; k < NumInputs; ++k)
69   Вызывает ConfigureInputFlags(InParamValue(k), FNodeInputFlags::Transformable())
72 Записывает в SwitchIndex значение 0
```

<a id="sym-249677"></a>

## UE::GeometryFlow::TSwitchNode::UpdateSwitchInputIndex

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/SwitchNode.h, строка 79 · function

```
void UE::GeometryFlow::TSwitchNode::UpdateSwitchInputIndex(const int32 & NewSwitchIndex)
```

AST · строки 79–88

```
81 Если (NewSwitchIndex != SwitchIndex)
83   Записывает в SwitchIndex значение NewSwitchIndex
86   Вызывает ClearOutput(OutParamValue())
```

<a id="sym-249678"></a>

## UE::GeometryFlow::TSwitchNode::CollectRequirements

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/SwitchNode.h, строка 95 · function

```
void UE::GeometryFlow::TSwitchNode::CollectRequirements(const TArray<FString> & Outputs,TArray<FEvalRequirement> & RequiredInputsOut)
```

AST · строки 95–122

```
97 Вызывает RequiredInputsOut.Reset()
99 Объявляет — int32 FoundOutputs = 0;
100 Перебор — for (const FNodeOutputInfo& OutputInfo : NodeOutputs)
102   Если (Outputs.Contains(OutputInfo.Name))
104     Операция — FoundOutputs++
107 Если (ensure(FoundOutputs != 0) == false)
109   Завершает вызов без значения
113 Объявляет — FString ActiveInput = InParamValue(SwitchIndex);
114 Перебор — for ( const FNodeInputInfo & InputInfo : NodeInputs )
116   Если (InputInfo.Name == ActiveInput)
118     Объявляет — FEvalRequirement Requirement(InputInfo.Name, InputInfo.Input->GetInputFlags());
119     Вызывает RequiredInputsOut.Add(Requirement)
```

<a id="sym-249679"></a>

## UE::GeometryFlow::TSwitchNode::Evaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/SwitchNode.h, строка 125 · function

```
void UE::GeometryFlow::TSwitchNode::Evaluate(const FNamedDataMap & DatasIn,FNamedDataMap & DatasOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 125–169

```
130 Если (ensure(DatasOut.Contains(OutParamValue())))
132   Объявляет — bool bAllInputsValid = true;
133   Объявляет — bool bRecomputeRequired = ( IsOutputAvailable(OutParamValue()) == false );
136   Объявляет — int UseSwitchIndex = SwitchIndex;
137   Вызывает ensure(UseSwitchIndex >= 0 && UseSwitchIndex < NumInputs)
138   Записывает в UseSwitchIndex значение FMath::Clamp(UseSwitchIndex, 0, NumInputs)
141   Объявляет — TSafeSharedPtr<IData> InputArg = FindAndUpdateInputForEvaluate(InParamValue(UseSwitchIndex), DatasIn, bRecomputeRequired, bAllInputsValid);
142   Если (bAllInputsValid)
144     Если (bRecomputeRequired)
146       Объявляет — bool bIsDataMutable = DatasIn.GetDataFlags(InParamValue(UseSwitchIndex)).bIsMutableData;
148       Объявляет — T NewData;
149       Если (bIsDataMutable)
151         Вызывает InputArg->GiveTo<T>(NewData, StorageTypeIdentifier)
154       Иначе
156         Вызывает InputArg->GetDataCopy(NewData, StorageTypeIdentifier)
160       Объявляет — TSafeSharedPtr<DataContainerType> Result = MakeSafeShared<DataContainerType>();
161       Вызывает Result->MoveData(MoveTemp(NewData))
162       Вызывает SetOutput(OutParamValue(), Result)
164       Вызывает EvaluationInfo->CountCompute(this)
166     Вызывает DatasOut.SetData(OutParamValue(), GetOutput(OutParamValue()))
```

<a id="sym-249680"></a>

## UE::GeometryFlow::TTransferNode::InParamValue

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/TransferNode.h, строка 22 · function

```
const FString UE::GeometryFlow::TTransferNode::InParamValue()
```

Возвращает результат TEXT с аргументами "Input". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает TEXT("Input")
```

<a id="sym-249681"></a>

## UE::GeometryFlow::TTransferNode::OutParamValue

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/TransferNode.h, строка 23 · function

```
const FString UE::GeometryFlow::TTransferNode::OutParamValue()
```

Возвращает результат TEXT с аргументами "Output". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("Output")
```

<a id="sym-249682"></a>

## UE::GeometryFlow::TTransferNode::TTransferNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/TransferNode.h, строка 26 · function

```
UE::GeometryFlow::TTransferNode::TTransferNode()
```

AST · строки 26–33

```
28 Вызывает AddInput(InParamValue(), MakeUnique<TBasicNodeInput<T, StorageTypeIdentifier>>())
29 Вызывает AddOutput(OutParamValue(), MakeUnique<TBasicNodeOutput<T, StorageTypeIdentifier>>())
32 Вызывает ConfigureInputFlags(InParamValue(), FNodeInputFlags::Transformable())
```

<a id="sym-249683"></a>

## UE::GeometryFlow::TTransferNode::Evaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/TransferNode.h, строка 35 · function

```
void UE::GeometryFlow::TTransferNode::Evaluate(const FNamedDataMap & DatasIn,FNamedDataMap & DatasOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 35–72

```
40 Если (ensure(DatasOut.Contains(OutParamValue())))
42   Объявляет — bool bAllInputsValid = true;
43   Объявляет — bool bRecomputeRequired = ( IsOutputAvailable(OutParamValue()) == false );
44   Объявляет — TSafeSharedPtr<IData> InputArg = FindAndUpdateInputForEvaluate(InParamValue(), DatasIn, bRecomputeRequired, bAllInputsValid);
45   Если (bAllInputsValid)
47     Если (bRecomputeRequired)
49       Объявляет — bool bIsDataMutable = DatasIn.GetDataFlags(InParamValue()).bIsMutableData;
51       Объявляет — T NewData;
52       Если (bIsDataMutable)
54         Вызывает InputArg->GiveTo<T>(NewData, StorageTypeIdentifier)
57       Иначе
59         Вызывает InputArg->GetDataCopy(NewData, StorageTypeIdentifier)
63       Объявляет — TSafeSharedPtr<DataContainerType> Result = MakeSafeShared<DataContainerType>();
64       Вызывает Result->MoveData(MoveTemp(NewData))
65       Вызывает SetOutput(OutParamValue(), Result)
67       Вызывает EvaluationInfo->CountCompute(this)
69     Вызывает DatasOut.SetData(OutParamValue(), GetOutput(OutParamValue()))
```

<a id="sym-249684"></a>

## UE::GeometryFlow::TTransformerWithSettingsNode::InParamInput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/TransformerWithSettingsNode.h, строка 28 · function

```
const FString UE::GeometryFlow::TTransformerWithSettingsNode::InParamInput()
```

Возвращает результат TEXT с аргументами "Input". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает TEXT("Input")
```

<a id="sym-249685"></a>

## UE::GeometryFlow::TTransformerWithSettingsNode::InParamSettings

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/TransformerWithSettingsNode.h, строка 29 · function

```
const FString UE::GeometryFlow::TTransformerWithSettingsNode::InParamSettings()
```

Возвращает результат TEXT с аргументами "Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает TEXT("Settings")
```

<a id="sym-249686"></a>

## UE::GeometryFlow::TTransformerWithSettingsNode::OutParamResult

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/TransformerWithSettingsNode.h, строка 30 · function

```
const FString UE::GeometryFlow::TTransformerWithSettingsNode::OutParamResult()
```

Возвращает результат TEXT с аргументами "Result". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TEXT("Result")
```

<a id="sym-249687"></a>

## UE::GeometryFlow::TTransformerWithSettingsNode::TTransformerWithSettingsNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/TransformerWithSettingsNode.h, строка 33 · function

```
UE::GeometryFlow::TTransformerWithSettingsNode::TTransformerWithSettingsNode()
```

AST · строки 33–39

```
35 Вызывает AddInput(InParamInput(), MakeUnique<TBasicNodeInput<InputType, InputDataTypeIdentifier>>())
36 Вызывает AddInput(InParamSettings(), MakeUnique<TBasicNodeInput<SettingsType, SettingsDataTypeIdentifier>>())
38 Вызывает AddOutput(OutParamResult(), MakeUnique<TBasicNodeOutput<OutputType, OutputDataTypeIdentifier>>())
```

<a id="sym-249688"></a>

## UE::GeometryFlow::TTransformerWithSettingsNode::ComputeOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/TransformerWithSettingsNode.h, строка 48 · function

```
void UE::GeometryFlow::TTransformerWithSettingsNode::ComputeOutput(const FNamedDataMap & DatasIn,const SettingsType & SettingsIn,const InputType & InputIn,OutputType & OutputOut)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 48–55

```
54 Вызывает check(false)
```

<a id="sym-249689"></a>

## UE::GeometryFlow::TTransformerWithSettingsNode::CheckAdditionalInputs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/TransformerWithSettingsNode.h, строка 57 · function

```
void UE::GeometryFlow::TTransformerWithSettingsNode::CheckAdditionalInputs(const FNamedDataMap & DatasIn,bool & bRecomputeRequired,bool & bAllInputsValid)
```

AST · строки 57–60

```
58 Пустое тело функции.
```

<a id="sym-249690"></a>

## UE::GeometryFlow::TTransformerWithSettingsNode::Evaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/BaseNodes/TransformerWithSettingsNode.h, строка 66 · function

```
void UE::GeometryFlow::TTransformerWithSettingsNode::Evaluate(const FNamedDataMap & DatasIn,FNamedDataMap & DatasOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 66–102

```
71 Если (ensure(DatasOut.Contains(OutParamResult())))
73   Объявляет — bool bAllInputsValid = true;
74   Объявляет — bool bRecomputeRequired = (IsOutputAvailable(OutParamResult()) == false);
75   Объявляет — TSafeSharedPtr<IData> InputArg = FindAndUpdateInputForEvaluate(InParamInput(), DatasIn, bRecomputeRequired, bAllInputsValid);
76   Объявляет — TSafeSharedPtr<IData> SettingsArg = FindAndUpdateInputForEvaluate(InParamSettings(), DatasIn, bRecomputeRequired, bAllInputsValid);
77   Вызывает CheckAdditionalInputs(DatasIn, bRecomputeRequired, bAllInputsValid)
78   Если (bAllInputsValid)
80     Если (bRecomputeRequired)
82       Объявляет — const InputType& SourceData = InputArg->GetDataConstRef<InputType>(InputDataTypeIdentifier);
85       Объявляет — SettingsType Settings;
86       Вызывает SettingsArg->GetDataCopy(Settings, SettingsDataTypeIdentifier)
89       Объявляет — OutputType ResultData;
90       Вызывает ComputeOutput(DatasIn, Settings, SourceData, ResultData)
93       Объявляет — TSafeSharedPtr<OutputDataType> Result = MakeSafeShared<OutputDataType>();
94       Вызывает Result->MoveData(MoveTemp(ResultData))
95       Вызывает SetOutput(OutParamResult(), Result)
97       Вызывает EvaluationInfo->CountCompute(this)
99     Вызывает DatasOut.SetData(OutParamResult(), GetOutput(OutParamResult()))
```

<a id="sym-249691"></a>

## FGeometryFlowCoreModule::StartupModule

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowCoreModule.h, строка 12 · prototype

```
void FGeometryFlowCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-0250.md#sym-249591)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-249692"></a>

## FGeometryFlowCoreModule::ShutdownModule

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowCoreModule.h, строка 13 · prototype

```
void FGeometryFlowCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0250.md#sym-249592)

<a id="sym-249693"></a>

## UE::GeometryFlow::FCoreNodeRegistration::RegisterNodes

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowCoreNodeRegistration.h, строка 15 · prototype

```
void UE::GeometryFlow::FCoreNodeRegistration::RegisterNodes()
```

[Разбор связанной реализации](symbols-0250.md#sym-249663)

Комментарий исходника

```
function that registers the core nodes defined in GeometryFlowCore (mostly POD source nodes)
```

<a id="sym-249694"></a>

## FInt32Setting::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowCoreNodes.h, строка 14 · prototype

```
GENERATED_USTRUCT_BODY () FInt32Setting::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EDataTypes::Integer)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-249695"></a>

## FFloatSetting::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowCoreNodes.h, строка 24 · prototype

```
GENERATED_USTRUCT_BODY () FFloatSetting::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EDataTypes::Float)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-249696"></a>

## FDoubleSetting::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowCoreNodes.h, строка 34 · prototype

```
GENERATED_USTRUCT_BODY () FDoubleSetting::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EDataTypes::Double)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-249697"></a>

## FVector3fSetting::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowCoreNodes.h, строка 45 · prototype

```
GENERATED_USTRUCT_BODY () FVector3fSetting::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EDataTypes::Vector3f)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-249698"></a>

## FVector3dSetting::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowCoreNodes.h, строка 55 · prototype

```
GENERATED_USTRUCT_BODY () FVector3dSetting::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EDataTypes::Vector3d)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-249699"></a>

## FNameSetting::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowCoreNodes.h, строка 66 · prototype

```
GENERATED_USTRUCT_BODY () FNameSetting::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EDataTypes::Name)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-249700"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGeometryFlowGraph,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-249701"></a>

## UE::GeometryFlow::FGraph::~FGraph

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 50 · prototype

```
UE_API UE::GeometryFlow::FGraph::~FGraph()
```

[Разбор связанной реализации](symbols-0250.md#sym-249594)

<a id="sym-249702"></a>

## UE::GeometryFlow::FGraph::GetVersionID

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 52 · function

```
float UE::GeometryFlow::FGraph::GetVersionID() const
```

AST · строки 52–52

```
52 Возвращает FGraph::SerializationVersion
```

<a id="sym-249703"></a>

## UE::GeometryFlow::FGraph::FHandle::operator ==

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 58 · function

```
bool UE::GeometryFlow::FGraph::FHandle::operator ==(const FHandle & OtherHandle) const
```

Результат определяет оператор == для левого операнда Identifier и правого операнда OtherHandle.Identifier.

AST · строки 58–58

```
58 Возвращает Identifier == OtherHandle.Identifier
```

<a id="sym-249704"></a>

## UE::GeometryFlow::FGraph::operator <<

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 67 · function

```
FArchive & UE::GeometryFlow::FGraph::operator <<(FArchive & Ar,FHandle & H)
```

Границы Ctags · строки 67–71

```
69 Вызывает H.Serialize(Ar)
70 Возвращает Ar
```

<a id="sym-249705"></a>

## UE::GeometryFlow::FGraph::FHandle::Serialize

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 74 · function

```
void UE::GeometryFlow::FGraph::FHandle::Serialize(FArchive & Ar)
```

AST · строки 74–77

```
76 Операция — Ar << Identifier
```

<a id="sym-249706"></a>

## UE::GeometryFlow::FGraph::operator <<

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 96 · function

```
FArchive & UE::GeometryFlow::FGraph::operator <<(FArchive & Ar,FConnection & C)
```

Границы Ctags · строки 96–100

```
98 Вызывает C.Serialize(Ar)
99 Возвращает Ar
```

<a id="sym-249707"></a>

## UE::GeometryFlow::FGraph::FConnection::Serialize

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 103 · function

```
void UE::GeometryFlow::FGraph::FConnection::Serialize(FArchive & Ar)
```

AST · строки 103–109

```
105 Операция — Ar << FromNode
106 Операция — Ar << FromOutput
107 Операция — Ar << ToNode
108 Операция — Ar << ToInput
```

<a id="sym-249708"></a>

## UE::GeometryFlow::FGraph::FConnection::operator ==

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 111 · function

```
bool UE::GeometryFlow::FGraph::FConnection::operator ==(const FConnection & Other) const
```

AST · строки 111–117

```
113 Возвращает (FromNode == Other.FromNode) && (FromOutput == Other.FromOutput) && (ToNode == Other.ToNode) && (ToInput == Other.ToInput)
```

<a id="sym-249709"></a>

## UE::GeometryFlow::FGraph::CanAddNodeOfType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 122 · function

```
bool UE::GeometryFlow::FGraph::CanAddNodeOfType()
```

AST · строки 122–125

```
124 Возвращает CanAddNodeOfType(NodeType::StaticType())
```

<a id="sym-249710"></a>

## UE::GeometryFlow::FGraph::AddNodeOfType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 129 · function

```
FHandle UE::GeometryFlow::FGraph::AddNodeOfType(const FString & Identifier=FString (""),ENodeCachingStrategy CachingStrategy=ENodeCachingStrategy::Default)
```

AST · строки 129–133

```
132 Возвращает AddNodeOfType(NodeType::StaticType(), Identifier, CachingStrategy)
```

<a id="sym-249711"></a>

## UE::GeometryFlow::FGraph::AddNodeOfType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 136 · prototype

```
UE_API FHandle UE::GeometryFlow::FGraph::AddNodeOfType(const FName TypeName,const FString & Identifier=FString (""),ENodeCachingStrategy CachingStrategy=ENodeCachingStrategy::Default)
```

[Разбор связанной реализации](symbols-0250.md#sym-249600)

Комментарий исходника

```
Add a node of specified type to the graph.  An invalid FHandle will be returned if failed (e.g. node type not registered)
```

<a id="sym-249712"></a>

## UE::GeometryFlow::FGraph::RemoveNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 142 · function

```
void UE::GeometryFlow::FGraph::RemoveNode(const FHandle Handle)
```

AST · строки 142–148

```
144 Вызывает RemoveNodeConnections(Handle)
146 Вызывает AllNodes.Remove(Handle)
147 Вызывает AllNodeLocks.Remove(Handle)
```

<a id="sym-249713"></a>

## UE::GeometryFlow::FGraph::IsDependent

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 154 · prototype

```
UE_API bool UE::GeometryFlow::FGraph::IsDependent(FHandle DependentNode,FHandle IndependentNode) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249601)

Комментарий исходника

```
returns true if DependentNode is dependent on IndependentNode in the graph.
special cases:
will return false if either handle is invalid,
if both handles are the same (and valid) it will return true.
```

<a id="sym-249714"></a>

## UE::GeometryFlow::FGraph::CanAddConnection

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 157 · prototype

```
UE_API EGeometryFlowResult UE::GeometryFlow::FGraph::CanAddConnection(FHandle FromNode,FString FromOutput,FHandle ToNode,FString ToInput) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249603)

Комментарий исходника

```
returns EGeometryFlowResult::Ok if the Connection can be added, otherwise returns the reason for failure
```

<a id="sym-249715"></a>

## UE::GeometryFlow::FGraph::AddConnection

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 159 · prototype

```
UE_API EGeometryFlowResult UE::GeometryFlow::FGraph::AddConnection(FHandle FromNode,FString FromOutput,FHandle ToNode,FString ToInput)
```

[Разбор связанной реализации](symbols-0250.md#sym-249605)

<a id="sym-249716"></a>

## UE::GeometryFlow::FGraph::InferConnection

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 161 · prototype

```
UE_API EGeometryFlowResult UE::GeometryFlow::FGraph::InferConnection(FHandle FromNode,FHandle ToNode)
```

[Разбор связанной реализации](symbols-0250.md#sym-249606)

<a id="sym-249717"></a>

## UE::GeometryFlow::FGraph::FindInputConnections

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 164 · prototype

```
UE_API EGeometryFlowResult UE::GeometryFlow::FGraph::FindInputConnections(FHandle ToNode,TArray<FGraph::FConnection> & ConnectionsOut) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249613)

Комментарий исходника

```
find all the input connections for the specified node.
```

<a id="sym-249718"></a>

## UE::GeometryFlow::FGraph::RemoveNodeInputConnections

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 167 · function

```
void UE::GeometryFlow::FGraph::RemoveNodeInputConnections(FHandle NodeHandle)
```

AST · строки 167–175

```
169 Объявляет — int32 index = Connections.IndexOfByPredicate([&](const FConnection& Conn) { return (Conn.ToNode == NodeHandle); });
170 Цикл с условием — while (index != INDEX_NONE)
172   Вызывает Connections.RemoveAtSwap(index)
173   Записывает в index значение Connections.IndexOfByPredicate([&](const FConnection& Conn) { return (Conn.ToNode == NodeHandle); })
```

<a id="sym-249719"></a>

## UE::GeometryFlow::FGraph::RemoveNodeInputConnections::__anon810209dc0102

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 169 · function

```
UE::GeometryFlow::FGraph::RemoveNodeInputConnections::__anon810209dc0102(const FConnection& Conn)
```

Лямбда AST · строки 169–169

```
169 Захват лямбды — [&]
169 Возвращает (Conn.ToNode == NodeHandle)
```

<a id="sym-249720"></a>

## UE::GeometryFlow::FGraph::RemoveNodeInputConnections::__anon810209dc0202

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 173 · function

```
UE::GeometryFlow::FGraph::RemoveNodeInputConnections::__anon810209dc0202(const FConnection& Conn)
```

Лямбда AST · строки 173–173

```
173 Захват лямбды — [&]
173 Возвращает (Conn.ToNode == NodeHandle)
```

<a id="sym-249721"></a>

## UE::GeometryFlow::FGraph::RemoveNodeOutputConnections

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 178 · function

```
void UE::GeometryFlow::FGraph::RemoveNodeOutputConnections(FHandle NodeHandle)
```

AST · строки 178–186

```
180 Объявляет — int32 index = Connections.IndexOfByPredicate([&](const FConnection& Conn) { return (Conn.FromNode == NodeHandle); });
181 Цикл с условием — while (index != INDEX_NONE)
183   Вызывает Connections.RemoveAtSwap(index)
184   Записывает в index значение Connections.IndexOfByPredicate([&](const FConnection& Conn) { return (Conn.FromNode == NodeHandle); })
```

<a id="sym-249722"></a>

## UE::GeometryFlow::FGraph::RemoveNodeOutputConnections::__anon810209dc0302

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 180 · function

```
UE::GeometryFlow::FGraph::RemoveNodeOutputConnections::__anon810209dc0302(const FConnection& Conn)
```

Лямбда AST · строки 180–180

```
180 Захват лямбды — [&]
180 Возвращает (Conn.FromNode == NodeHandle)
```

<a id="sym-249723"></a>

## UE::GeometryFlow::FGraph::RemoveNodeOutputConnections::__anon810209dc0402

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 184 · function

```
UE::GeometryFlow::FGraph::RemoveNodeOutputConnections::__anon810209dc0402(const FConnection& Conn)
```

Лямбда AST · строки 184–184

```
184 Захват лямбды — [&]
184 Возвращает (Conn.FromNode == NodeHandle)
```

<a id="sym-249724"></a>

## UE::GeometryFlow::FGraph::RemoveNodeConnections

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 189 · function

```
void UE::GeometryFlow::FGraph::RemoveNodeConnections(FHandle NodeHandle)
```

AST · строки 189–193

```
191 Вызывает RemoveNodeInputConnections(NodeHandle)
192 Вызывает RemoveNodeOutputConnections(NodeHandle)
```

<a id="sym-249725"></a>

## UE::GeometryFlow::FGraph::RemoveConnectionForInput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 195 · prototype

```
UE_API EGeometryFlowResult UE::GeometryFlow::FGraph::RemoveConnectionForInput(FHandle ToNode,FString ToInput)
```

[Разбор связанной реализации](symbols-0250.md#sym-249612)

<a id="sym-249726"></a>

## UE::GeometryFlow::FGraph::GetSourceNodes

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 197 · prototype

```
UE_API TSet<FHandle> UE::GeometryFlow::FGraph::GetSourceNodes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-249727"></a>

## UE::GeometryFlow::FGraph::GetNodesWithNoConnectedInputs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 198 · prototype

```
UE_API TSet<FHandle> UE::GeometryFlow::FGraph::GetNodesWithNoConnectedInputs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-249728"></a>

## UE::GeometryFlow::FGraph::EvaluateResult

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 201 · function

```
EGeometryFlowResult UE::GeometryFlow::FGraph::EvaluateResult(FHandle Node,FString OutputName,T & Storage,int32 StorageTypeIdentifier,TUniquePtr<FEvaluationInfo> & EvaluationInfo,bool bTryTakeResult)
```

AST · строки 201–214

```
209 Вызывает EvaluateLock.Lock()
210 Объявляет — EGeometryFlowResult Result;
211 Записывает в Result значение EvaluateResultInternal(Node, OutputName, Storage, StorageTypeIdentifier, EvaluationInfo, bTryTakeResult)
212 Вызывает EvaluateLock.Unlock()
213 Возвращает Result
```

<a id="sym-249729"></a>

## UE::GeometryFlow::FGraph::CanEvaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 216 · function

```
bool UE::GeometryFlow::FGraph::CanEvaluate(FHandle Node,FString OutputName)
```

Возвращает результат CanComputeOutput с аргументами Node, OutputName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–222

```
221 Возвращает CanComputeOutput(Node, OutputName)
```

<a id="sym-249730"></a>

## UE::GeometryFlow::FGraph::ApplyToNodeOfType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 226 · function

```
EGeometryFlowResult UE::GeometryFlow::FGraph::ApplyToNodeOfType(FHandle NodeHandle,TFunctionRef<void (NodeType &)> ApplyFunc)
```

AST · строки 226–238

```
230 Объявляет — TSafeSharedPtr<FNode> FoundNode = FindNode(NodeHandle);
231 Если (FoundNode)
233   Объявляет — NodeType* Value = static_cast<NodeType*>(FoundNode.Get());
234   Вызывает ApplyFunc(*Value)
235   Возвращает EGeometryFlowResult::Ok
237 Возвращает EGeometryFlowResult::NodeDoesNotExist
```

<a id="sym-249731"></a>

## UE::GeometryFlow::FGraph::ApplyToNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 241 · function

```
EGeometryFlowResult UE::GeometryFlow::FGraph::ApplyToNode(FHandle NodeHandle,TFunctionRef<void (FNode &)> ApplyFunc)
```

AST · строки 241–252

```
245 Объявляет — TSafeSharedPtr<FNode> FoundNode = FindNode(NodeHandle);
246 Если (FoundNode)
248   Вызывает ApplyFunc(*FoundNode)
249   Возвращает EGeometryFlowResult::Ok
251 Возвращает EGeometryFlowResult::NodeDoesNotExist
```

<a id="sym-249732"></a>

## UE::GeometryFlow::FGraph::GetInputTypeForNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 254 · prototype

```
UE_API EGeometryFlowResult UE::GeometryFlow::FGraph::GetInputTypeForNode(FHandle NodeHandle,FString InputName,int32 & Type) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249597)

<a id="sym-249733"></a>

## UE::GeometryFlow::FGraph::GetOutputTypeForNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 255 · prototype

```
UE_API EGeometryFlowResult UE::GeometryFlow::FGraph::GetOutputTypeForNode(FHandle NodeHandle,FString OutputName,int32 & Type) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249598)

<a id="sym-249734"></a>

## UE::GeometryFlow::FGraph::ConfigureCachingStrategy

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 257 · prototype

```
UE_API void UE::GeometryFlow::FGraph::ConfigureCachingStrategy(ENodeCachingStrategy NewStrategy)
```

[Разбор связанной реализации](symbols-0250.md#sym-249622)

<a id="sym-249735"></a>

## UE::GeometryFlow::FGraph::SetNodeCachingStrategy

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 258 · prototype

```
UE_API EGeometryFlowResult UE::GeometryFlow::FGraph::SetNodeCachingStrategy(FHandle NodeHandle,ENodeCachingStrategy Strategy)
```

[Разбор связанной реализации](symbols-0250.md#sym-249623)

<a id="sym-249736"></a>

## UE::GeometryFlow::FGraph::DebugDumpGraph

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 260 · prototype

```
UE_API FString UE::GeometryFlow::FGraph::DebugDumpGraph(TFunction<bool (TSafeSharedPtr<FNode>)> IncludeNodeFn) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249624)

<a id="sym-249737"></a>

## UE::GeometryFlow::operator <<

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 269 · function

```
FArchive & UE::GeometryFlow::operator <<(FArchive & Ar,FGraph & Graph)
```

Границы Ctags · строки 269–273

```
271 Вызывает Graph.Serialize(Ar)
272 Возвращает Ar
```

<a id="sym-249738"></a>

## UE::GeometryFlow::FGraph::Serialize

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 276 · prototype

```
UE_API void UE::GeometryFlow::FGraph::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0250.md#sym-249625)

Комментарий исходника

```
Serialize this graph to an archive.
```

<a id="sym-249739"></a>

## UE::GeometryFlow::FGraph::CanAddNodeOfType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 289 · function

```
bool UE::GeometryFlow::FGraph::CanAddNodeOfType(const FName TypeName)
```

AST · строки 289–294

```
291 Объявляет — const FNodeFactory& NodeFactory = FNodeFactory::GetInstance();
293 Возвращает NodeFactory.CanMake(TypeName)
```

<a id="sym-249740"></a>

## UE::GeometryFlow::FGraph::AddNodeOfType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 296 · function

```
ENodeAddResult UE::GeometryFlow::FGraph::AddNodeOfType(const FName TypeName,const FHandle Handle,const FString & Identifier,ENodeCachingStrategy CachingStrategy)
```

AST · строки 296–322

```
301 Если (AllNodes.Contains(Handle))
303   Возвращает ENodeAddResult::Failed_HandleExists
306 Объявляет — const FNodeFactory& NodeFactory = FNodeFactory::GetInstance();
308 Если (!NodeFactory.CanMake(TypeName))
310   Возвращает ENodeAddResult::Failed_UnregisteredType
313 Объявляет — FNodeInfo NewNodeInfo;
314 Записывает в NewNodeInfo.Node значение TSharedPtr<FNode, ESPMode::ThreadSafe>(NodeFactory.CreateNodeOfType(TypeName).Release())
315 Записывает в NewNodeInfo.NodeTypeName значение TypeName
316 Вызывает NewNodeInfo.Node->SetIdentifier(Identifier)
317 Записывает в NewNodeInfo.CachingStrategy значение CachingStrategy
319 Вызывает AllNodes.Add(Handle, NewNodeInfo)
320 Вызывает AllNodeLocks.Add(Handle, MakeSafeShared<FRWLock>())
321 Возвращает ENodeAddResult::Success
```

<a id="sym-249741"></a>

## UE::GeometryFlow::FGraph::EvaluateResultInternal

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 325 · function

```
EGeometryFlowResult UE::GeometryFlow::FGraph::EvaluateResultInternal(FHandle Node,FString OutputName,T & Storage,int32 StorageTypeIdentifier,TUniquePtr<FEvaluationInfo> & EvaluationInfo,bool bTryTakeResult)
```

AST · строки 325–362

```
333 Объявляет — int32 OutputType;
334 Объявляет — EGeometryFlowResult ValidOutput = GetOutputTypeForNode(Node, OutputName, OutputType);
335 Если (ValidOutput != EGeometryFlowResult::Ok)
337   Возвращает ValidOutput
339 Если (OutputType != StorageTypeIdentifier)
341   Возвращает EGeometryFlowResult::UnmatchedTypes
343 Если (bTryTakeResult)
345   Объявляет — TSafeSharedPtr<IData> Data = ComputeOutputData(Node, OutputName, EvaluationInfo, true);
346   Если (EvaluationInfo && EvaluationInfo->Progress && EvaluationInfo->Progress->Cancelled())
348     Возвращает EGeometryFlowResult::OperationCancelled
350   Вызывает Data->GiveTo(Storage, StorageTypeIdentifier)
352 Иначе
354   Объявляет — TSafeSharedPtr<IData> Data = ComputeOutputData(Node, OutputName, EvaluationInfo, false);
355   Если (EvaluationInfo && EvaluationInfo->Progress && EvaluationInfo->Progress->Cancelled())
357     Возвращает EGeometryFlowResult::OperationCancelled
359   Вызывает Data->GetDataCopy(Storage, StorageTypeIdentifier)
361 Возвращает EGeometryFlowResult::Ok
```

<a id="sym-249742"></a>

## UE::GeometryFlow::FGraph::FindNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 381 · prototype

```
UE_API TSafeSharedPtr<FNode> UE::GeometryFlow::FGraph::FindNode(FHandle Handle) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249595)

<a id="sym-249743"></a>

## UE::GeometryFlow::FGraph::GetCachingStrategyForNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 383 · prototype

```
UE_API ENodeCachingStrategy UE::GeometryFlow::FGraph::GetCachingStrategyForNode(FHandle NodeHandle) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249599)

<a id="sym-249744"></a>

## UE::GeometryFlow::FGraph::FindNodeLock

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 384 · prototype

```
UE_API TSafeSharedPtr<FRWLock> UE::GeometryFlow::FGraph::FindNodeLock(FHandle Handle) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249596)

<a id="sym-249745"></a>

## UE::GeometryFlow::FGraph::FindConnectionForInput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 388 · prototype

```
UE_API EGeometryFlowResult UE::GeometryFlow::FGraph::FindConnectionForInput(FHandle ToNode,FString ToInput,FConnection & ConnectionOut) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249614)

<a id="sym-249746"></a>

## UE::GeometryFlow::FGraph::CountOutputConnections

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 390 · prototype

```
UE_API int32 UE::GeometryFlow::FGraph::CountOutputConnections(FHandle FromNode,const FString & FromOutput) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249615)

<a id="sym-249747"></a>

## UE::GeometryFlow::FGraph::ComputeOutputData

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 392 · prototype

```
UE_API TSafeSharedPtr<IData> UE::GeometryFlow::FGraph::ComputeOutputData(FHandle Node,FString OutputName,TUniquePtr<FEvaluationInfo> & EvaluationInfo,bool bStealOutputData=false)
```

[Разбор связанной реализации](symbols-0250.md#sym-249616)

<a id="sym-249748"></a>

## UE::GeometryFlow::FGraph::CanComputeOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 399 · prototype

```
UE_API bool UE::GeometryFlow::FGraph::CanComputeOutput(FHandle Node,FString OutputName)
```

[Разбор связанной реализации](symbols-0250.md#sym-249618)

Комментарий исходника

```
retrun @true if all the graph connections needed for this computation exist
```

<a id="sym-249749"></a>

## UE::GeometryFlow::FGraph::VistDependencies

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 408 · prototype

```
UE_API bool UE::GeometryFlow::FGraph::VistDependencies(FHandle NodeHandle,TFunctionRef<bool (FGraph::FHandle)> Vistor) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249620)

Комментарий исходника

```
Visits upstream dependencies for the specified node and calls the Visitor functor (in parallel) on each.
Terminates if Vistor returns true, or if the upstream graph is exhausted.
@return true if terminated by the Visitor.
```

<a id="sym-249750"></a>

## UE::GeometryFlow::FGraph::IsInCycle

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 410 · function

```
bool UE::GeometryFlow::FGraph::IsInCycle(FHandle NodeHandle)
```

AST · строки 410–415

```
412 Объявляет — FHandle Start = NodeHandle;
413 Объявляет — auto Visitor = [this, Start](FGraph::FHandle UpstreamHandle) {return Start == UpstreamHandle; };
414 Возвращает VistDependencies(NodeHandle, Visitor)
```

<a id="sym-249751"></a>

## UE::GeometryFlow::FGraph::IsInCycle::__anon810209dc0502

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 413 · function

```
UE::GeometryFlow::FGraph::IsInCycle::__anon810209dc0502(FGraph::FHandle UpstreamHandle)
```

Лямбда AST · строки 413–413

```
413 Захват лямбды — [this, Start]
413 Возвращает Start == UpstreamHandle
```

<a id="sym-249752"></a>

## UE::GeometryFlow::GetTypeHash

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraph.h, строка 421 · function

```
uint32 UE::GeometryFlow::GetTypeHash(FGraph::FHandle Handle)
```

AST · строки 421–424

```
423 Возвращает ::GetTypeHash(Handle.Identifier)
```

<a id="sym-249753"></a>

## UE::GeometryFlow::UpdateSourceNodeValue

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraphUtil.h, строка 18 · function

```
void UE::GeometryFlow::UpdateSourceNodeValue(FGraph & Graph,FGraph::FHandle NodeHandle,const typename SourceNodeType::CppType & NewValue)
```

AST · строки 18–24

```
20 Вызывает Graph.ApplyToNodeOfType<SourceNodeType>(NodeHandle, [&](SourceNodeType& Node) { Node.UpdateSourceValue(NewValue); })
```

<a id="sym-249754"></a>

## UE::GeometryFlow::UpdateSourceNodeValue::__anon407953fa0102

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraphUtil.h, строка 21 · function

```
UE::GeometryFlow::UpdateSourceNodeValue::__anon407953fa0102(SourceNodeType& Node)
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — [&]
22 Вызывает Node.UpdateSourceValue(NewValue)
```

<a id="sym-249755"></a>

## UE::GeometryFlow::UpdateSwitchNodeInputIndex

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraphUtil.h, строка 31 · function

```
void UE::GeometryFlow::UpdateSwitchNodeInputIndex(FGraph & Graph,FGraph::FHandle NodeHandle,int32 NewSwitchIndex)
```

AST · строки 31–37

```
33 Вызывает Graph.ApplyToNodeOfType<SwitchNodeType>(NodeHandle, [&](SwitchNodeType& Node) { Node.UpdateSwitchInputIndex(NewSwitchIndex); })
```

<a id="sym-249756"></a>

## UE::GeometryFlow::UpdateSwitchNodeInputIndex::__anon407953fa0202

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraphUtil.h, строка 34 · function

```
UE::GeometryFlow::UpdateSwitchNodeInputIndex::__anon407953fa0202(SwitchNodeType& Node)
```

Лямбда AST · строки 34–36

```
33 Захват лямбды — [&]
35 Вызывает Node.UpdateSwitchInputIndex(NewSwitchIndex)
```

<a id="sym-249757"></a>

## UE::GeometryFlow::UpdateSettingsSourceNodeValue

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraphUtil.h, строка 42 · function

```
void UE::GeometryFlow::UpdateSettingsSourceNodeValue(FGraph & Graph,FGraph::FHandle NodeHandle,const SettingsType & NewSettings)
```

AST · строки 42–50

```
44 Операция — using SettingsSourceNodeType = TSourceNodeBase<SettingsType, SettingsType::DataTypeIdentifier>;
46 Вызывает Graph.ApplyToNodeOfType<SettingsSourceNodeType>(NodeHandle, [&](SettingsSourceNodeType& Node) { Node.UpdateSourceValue(NewSettings); })
```

<a id="sym-249758"></a>

## UE::GeometryFlow::UpdateSettingsSourceNodeValue::__anon407953fa0302

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraphUtil.h, строка 47 · function

```
UE::GeometryFlow::UpdateSettingsSourceNodeValue::__anon407953fa0302(SettingsSourceNodeType& Node)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [&]
48 Вызывает Node.UpdateSourceValue(NewSettings)
```

<a id="sym-249759"></a>

## UE::GeometryFlow::FindAnyConnectionFromNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraphUtil.h, строка 53 · function

```
int UE::GeometryFlow::FindAnyConnectionFromNode(FGraph::FHandle FromNode,const TArray<FGraph::FConnection> & Connections)
```

AST · строки 53–64

```
55 Цикл — for (int ConnectionIndex = 0; ConnectionIndex < Connections.Num(); ++ConnectionIndex)
57   Если (Connections[ConnectionIndex].FromNode == FromNode)
59     Возвращает ConnectionIndex
63 Возвращает -1
```

<a id="sym-249760"></a>

## UE::GeometryFlow::FindAnyConnectionToNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraphUtil.h, строка 67 · function

```
int UE::GeometryFlow::FindAnyConnectionToNode(FGraph::FHandle ToNode,const TArray<FGraph::FConnection> & Connections)
```

AST · строки 67–78

```
69 Цикл — for (int ConnectionIndex = 0; ConnectionIndex < Connections.Num(); ++ConnectionIndex)
71   Если (Connections[ConnectionIndex].ToNode == ToNode)
73     Возвращает ConnectionIndex
77 Возвращает -1
```

<a id="sym-249761"></a>

## UE::GeometryFlow::FindAllConnectionsToNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowGraphUtil.h, строка 81 · function

```
TArray<int> UE::GeometryFlow::FindAllConnectionsToNode(FGraph::FHandle ToNodeID,const TArray<FGraph::FConnection> & Connections)
```

AST · строки 81–93

```
83 Объявляет — TArray<int> Found;
84 Цикл — for (int ConnectionIndex = 0; ConnectionIndex < Connections.Num(); ++ConnectionIndex)
86   Если (Connections[ConnectionIndex].ToNode == ToNodeID)
88     Вызывает Found.Add(ConnectionIndex)
92 Возвращает Found
```

<a id="sym-249762"></a>

## UE::GeometryFlow::TImmutableData::TImmutableData

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowImmutableData.h, строка 22 · function

```
UE::GeometryFlow::TImmutableData::TImmutableData()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-249763"></a>

## UE::GeometryFlow::TImmutableData::TImmutableData

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowImmutableData.h, строка 26 · function

```
UE::GeometryFlow::TImmutableData::TImmutableData(TUniquePtr<const T> && DataIn)
```

AST · строки 26–29

```
28 Записывает в Data значение MoveTemp(DataIn)
```

<a id="sym-249764"></a>

## UE::GeometryFlow::TImmutableData::GetPayloadType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowImmutableData.h, строка 31 · function

```
int32 UE::GeometryFlow::TImmutableData::GetPayloadType() const
```

AST · строки 31–34

```
33 Возвращает DataTypeIdentifier
```

<a id="sym-249765"></a>

## UE::GeometryFlow::TImmutableData::GetPayloadBytes

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowImmutableData.h, строка 36 · function

```
int64 UE::GeometryFlow::TImmutableData::GetPayloadBytes() const
```

AST · строки 36–40

```
38 Вызывает check(false)
39 Возвращает 0
```

<a id="sym-249766"></a>

## UE::GeometryFlow::TImmutableData::CopyData

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowImmutableData.h, строка 42 · function

```
bool UE::GeometryFlow::TImmutableData::CopyData(void * StorageType,int32 AsType) const
```

AST · строки 42–46

```
44 Вызывает check(false)
45 Возвращает false
```

<a id="sym-249767"></a>

## UE::GeometryFlow::TImmutableData::MoveDataOut

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowImmutableData.h, строка 48 · function

```
bool UE::GeometryFlow::TImmutableData::MoveDataOut(void * StorageType,int32 AsType)
```

AST · строки 48–52

```
50 Вызывает check(false)
51 Возвращает false
```

<a id="sym-249768"></a>

## UE::GeometryFlow::TImmutableData::GetRawDataPointerUnsafe

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowImmutableData.h, строка 58 · function

```
const void * UE::GeometryFlow::TImmutableData::GetRawDataPointerUnsafe() const
```

AST · строки 58–61

```
60 Возвращает (const void *)Data.Get()
```

<a id="sym-249769"></a>

## UE::GeometryFlow::TImmutableData::GetData

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowImmutableData.h, строка 64 · function

```
const T & UE::GeometryFlow::TImmutableData::GetData() const
```

Границы Ctags · строки 64–67

```
66 Возвращает *Data
```

<a id="sym-249770"></a>

## UE::GeometryFlow::TImmutableNodeInput::GetDataType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowImmutableData.h, строка 79 · function

```
int32 UE::GeometryFlow::TImmutableNodeInput::GetDataType() const
```

AST · строки 79–79

```
79 Возвращает StorageTypeIdentifier
```

<a id="sym-249771"></a>

## UE::GeometryFlow::TImmutableNodeInput::CanTransformInput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowImmutableData.h, строка 83 · function

```
bool UE::GeometryFlow::TImmutableNodeInput::CanTransformInput() const
```

AST · строки 83–87

```
85 Вызывает ensure(InputFlags.bCanTransformInput == false)
86 Возвращает false
```

<a id="sym-249772"></a>

## UE::GeometryFlow::TImmutableNodeOutput::TImmutableNodeOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowImmutableData.h, строка 97 · function

```
UE::GeometryFlow::TImmutableNodeOutput::TImmutableNodeOutput()
```

AST · строки 97–101

```
99 Объявляет — TUniquePtr<const T> InitialValue = MakeUnique<const T>();
100 Вызывает UpdateOutput(MakeShared<TImmutableData<T, StorageTypeIdentifier>, ESPMode::ThreadSafe>(MoveTemp(InitialValue)))
```

<a id="sym-249773"></a>

## UE::GeometryFlow::TImmutableNodeOutput::GetDataType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowImmutableData.h, строка 103 · function

```
int32 UE::GeometryFlow::TImmutableNodeOutput::GetDataType() const
```

AST · строки 103–103

```
103 Возвращает StorageTypeIdentifier
```

<a id="sym-249774"></a>

## UE::GeometryFlow::TSerializationMethod::Serialize

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowMovableData.h, строка 21 · prototype

```
void UE::GeometryFlow::TSerializationMethod::Serialize(FArchive & Ar,DataType & T)
```

Реализация для этой записи пока не установлена.

<a id="sym-249775"></a>

## UE::GeometryFlow::TMovableData::TMovableData

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowMovableData.h, строка 33 · function

```
UE::GeometryFlow::TMovableData::TMovableData()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-249776"></a>

## UE::GeometryFlow::TMovableData::TMovableData

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowMovableData.h, строка 37 · function

```
UE::GeometryFlow::TMovableData::TMovableData(const T & InitialValue)
```

Выполняет присваивание Data из InitialValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в Data значение InitialValue
```

<a id="sym-249777"></a>

## UE::GeometryFlow::TMovableData::GetPayloadType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowMovableData.h, строка 42 · function

```
int32 UE::GeometryFlow::TMovableData::GetPayloadType() const
```

AST · строки 42–45

```
44 Возвращает DataTypeIdentifier
```

<a id="sym-249778"></a>

## UE::GeometryFlow::TMovableData::GetPayloadBytes

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowMovableData.h, строка 47 · function

```
int64 UE::GeometryFlow::TMovableData::GetPayloadBytes() const
```

Возвращает результат sizeof с аргументами Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает sizeof(Data)
```

<a id="sym-249779"></a>

## UE::GeometryFlow::TMovableData::CopyData

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowMovableData.h, строка 52 · function

```
bool UE::GeometryFlow::TMovableData::CopyData(void * StorageType,int32 AsType) const
```

AST · строки 52–60

```
54 Если (ensure(AsType == GetPayloadType()))
56   Записывает в *((T*)StorageType) значение Data
57   Возвращает true
59 Возвращает false
```

<a id="sym-249780"></a>

## UE::GeometryFlow::TMovableData::MoveDataOut

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowMovableData.h, строка 62 · function

```
bool UE::GeometryFlow::TMovableData::MoveDataOut(void * StorageType,int32 AsType)
```

AST · строки 62–70

```
64 Если (ensure(AsType == GetPayloadType()))
66   Записывает в *((T*)StorageType) значение MoveTemp(Data)
67   Возвращает true
69 Возвращает false
```

<a id="sym-249781"></a>

## UE::GeometryFlow::TMovableData::GetRawDataPointerUnsafe

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowMovableData.h, строка 73 · function

```
const void * UE::GeometryFlow::TMovableData::GetRawDataPointerUnsafe() const
```

AST · строки 73–76

```
75 Возвращает (const void *)&Data
```

<a id="sym-249782"></a>

## UE::GeometryFlow::TMovableData::GetData

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowMovableData.h, строка 81 · function

```
void UE::GeometryFlow::TMovableData::GetData(T & DataOut) const
```

Выполняет присваивание DataOut из Data. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в DataOut значение Data
```

<a id="sym-249783"></a>

## UE::GeometryFlow::TMovableData::SetData

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowMovableData.h, строка 86 · function

```
void UE::GeometryFlow::TMovableData::SetData(const T & DataIn)
```

AST · строки 86–90

```
88 Записывает в Data значение DataIn
89 Вызывает IncrementTimestamp()
```

<a id="sym-249784"></a>

## UE::GeometryFlow::TMovableData::MoveData

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowMovableData.h, строка 92 · function

```
void UE::GeometryFlow::TMovableData::MoveData(T && DataIn)
```

AST · строки 92–96

```
94 Записывает в Data значение MoveTemp(DataIn)
95 Вызывает IncrementTimestamp()
```

<a id="sym-249785"></a>

## UE::GeometryFlow::TMovableData::Serialize

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowMovableData.h, строка 98 · function

```
void UE::GeometryFlow::TMovableData::Serialize(FArchive & Ar)
```

AST · строки 98–102

```
100 Операция — Ar << IData::Timestamp
101 Вызывает TSerializationMethod<T>::Serialize(Ar, Data)
```

<a id="sym-249786"></a>

## UE::GeometryFlow::TBasicNodeInput::GetDataType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowMovableData.h, строка 114 · function

```
int32 UE::GeometryFlow::TBasicNodeInput::GetDataType() const
```

AST · строки 114–114

```
114 Возвращает StorageTypeIdentifier
```

<a id="sym-249787"></a>

## UE::GeometryFlow::TBasicNodeOutput::TBasicNodeOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowMovableData.h, строка 124 · function

```
UE::GeometryFlow::TBasicNodeOutput::TBasicNodeOutput()
```

AST · строки 124–128

```
126 Объявляет — T InitialValue;
127 Вызывает UpdateOutput(MakeShared<TMovableData<T, StorageTypeIdentifier>, ESPMode::ThreadSafe>(InitialValue))
```

<a id="sym-249788"></a>

## UE::GeometryFlow::TBasicNodeOutput::GetDataType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowMovableData.h, строка 130 · function

```
int32 UE::GeometryFlow::TBasicNodeOutput::GetDataType() const
```

AST · строки 130–130

```
130 Возвращает StorageTypeIdentifier
```

<a id="sym-249789"></a>

## UE::GeometryFlow::IData::~IData

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 32 · prototype

```
UE::GeometryFlow::IData::~IData()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-249790"></a>

## UE::GeometryFlow::IData::GetPayloadType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 34 · prototype

```
int32 UE::GeometryFlow::IData::GetPayloadType() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-249791"></a>

## UE::GeometryFlow::IData::GetPayloadBytes

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 35 · prototype

```
int64 UE::GeometryFlow::IData::GetPayloadBytes() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-249792"></a>

## UE::GeometryFlow::IData::CopyData

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 36 · prototype

```
bool UE::GeometryFlow::IData::CopyData(void * StorageType,int32 AsType) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-249793"></a>

## UE::GeometryFlow::IData::MoveDataOut

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 37 · prototype

```
bool UE::GeometryFlow::IData::MoveDataOut(void * StorageType,int32 AsType)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-249794"></a>

## UE::GeometryFlow::IData::GetRawDataPointerUnsafe

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 40 · prototype

```
const void * UE::GeometryFlow::IData::GetRawDataPointerUnsafe() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-249795"></a>

## UE::GeometryFlow::IData::IsSameType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 44 · function

```
bool UE::GeometryFlow::IData::IsSameType(const IData & OtherType)
```

AST · строки 44–47

```
46 Возвращает GetPayloadType() == OtherType.GetPayloadType()
```

<a id="sym-249796"></a>

## UE::GeometryFlow::IData::GetDataCopy

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 50 · function

```
void UE::GeometryFlow::IData::GetDataCopy(T & DataOut,int32 AsType) const
```

AST · строки 50–53

```
52 Вызывает CopyData((void*)&DataOut, AsType)
```

<a id="sym-249797"></a>

## UE::GeometryFlow::IData::GetDataConstRef

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 56 · function

```
const T & UE::GeometryFlow::IData::GetDataConstRef(int32 AsType) const
```

Границы Ctags · строки 56–60

```
58 Вызывает check(GetPayloadType() == AsType)
59 Возвращает *(const T*)GetRawDataPointerUnsafe()
```

<a id="sym-249798"></a>

## UE::GeometryFlow::IData::GiveTo

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 63 · function

```
void UE::GeometryFlow::IData::GiveTo(T & DataOut,int32 AsType)
```

AST · строки 63–66

```
65 Вызывает MoveDataOut((void*)&DataOut, AsType)
```

<a id="sym-249799"></a>

## UE::GeometryFlow::IData::GetTimestamp

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 69 · function

```
int32 UE::GeometryFlow::IData::GetTimestamp() const
```

AST · строки 69–72

```
71 Возвращает Timestamp
```

<a id="sym-249800"></a>

## UE::GeometryFlow::IData::IncrementTimestamp

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 79 · function

```
void UE::GeometryFlow::IData::IncrementTimestamp()
```

AST · строки 79–82

```
81 Операция — Timestamp++
```

<a id="sym-249801"></a>

## UE::GeometryFlow::IData::SetMaxTimestamp

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 84 · function

```
void UE::GeometryFlow::IData::SetMaxTimestamp(int32 ExternalTimestamp)
```

AST · строки 84–87

```
86 Записывает в Timestamp значение FMath::Max(ExternalTimestamp, Timestamp)
```

<a id="sym-249802"></a>

## UE::GeometryFlow::FNodeInputFlags::Transformable

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 97 · function

```
FNodeInputFlags UE::GeometryFlow::FNodeInputFlags::Transformable()
```

AST · строки 97–97

```
97 Возвращает FNodeInputFlags{ true }
```

<a id="sym-249803"></a>

## UE::GeometryFlow::INodeInput::~INodeInput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 104 · prototype

```
UE::GeometryFlow::INodeInput::~INodeInput()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-249804"></a>

## UE::GeometryFlow::INodeInput::GetDataType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 110 · prototype

```
int32 UE::GeometryFlow::INodeInput::GetDataType() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-249805"></a>

## UE::GeometryFlow::INodeInput::GetInputFlags

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 119 · function

```
FNodeInputFlags UE::GeometryFlow::INodeInput::GetInputFlags() const
```

AST · строки 119–119

```
119 Возвращает InputFlags
```

<a id="sym-249806"></a>

## UE::GeometryFlow::INodeInput::CanTransformInput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 120 · function

```
bool UE::GeometryFlow::INodeInput::CanTransformInput() const
```

AST · строки 120–120

```
120 Возвращает InputFlags.bCanTransformInput
```

<a id="sym-249807"></a>

## UE::GeometryFlow::INodeInput::SetInputFlags

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 123 · function

```
void UE::GeometryFlow::INodeInput::SetInputFlags(FNodeInputFlags SetFlags)
```

Выполняет присваивание InputFlags из SetFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–123

```
123 Записывает в InputFlags значение SetFlags
```

<a id="sym-249808"></a>

## UE::GeometryFlow::INodeOutput::~INodeOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 135 · prototype

```
UE::GeometryFlow::INodeOutput::~INodeOutput()
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-249809"></a>

## UE::GeometryFlow::INodeOutput::GetDataType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 137 · prototype

```
int32 UE::GeometryFlow::INodeOutput::GetDataType() const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-249810"></a>

## UE::GeometryFlow::INodeOutput::UpdateOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 139 · function

```
void UE::GeometryFlow::INodeOutput::UpdateOutput(TSafeSharedPtr<IData> NewData)
```

AST · строки 139–147

```
141 Если (ensure(NewData->GetPayloadType() == GetDataType()))
143   Записывает в CachedValue значение NewData
144   Вызывает CachedValue->SetMaxTimestamp(LastDataTimestamp + 1)
145   Записывает в LastDataTimestamp значение CachedValue->GetTimestamp()
```

<a id="sym-249811"></a>

## UE::GeometryFlow::INodeOutput::HasCachedOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 149 · function

```
bool UE::GeometryFlow::INodeOutput::HasCachedOutput() const
```

AST · строки 149–152

```
151 Возвращает (CachedValue != nullptr)
```

<a id="sym-249812"></a>

## UE::GeometryFlow::INodeOutput::ClearOutputCache

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 154 · function

```
void UE::GeometryFlow::INodeOutput::ClearOutputCache()
```

AST · строки 154–157

```
156 Записывает в CachedValue значение TSafeSharedPtr<IData>()
```

<a id="sym-249813"></a>

## UE::GeometryFlow::INodeOutput::GetOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 159 · function

```
TSafeSharedPtr<IData> UE::GeometryFlow::INodeOutput::GetOutput() const
```

AST · строки 159–163

```
161 Вызывает check(CachedValue != nullptr)
162 Возвращает CachedValue
```

<a id="sym-249814"></a>

## UE::GeometryFlow::INodeOutput::StealOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 165 · function

```
TSafeSharedPtr<IData> UE::GeometryFlow::INodeOutput::StealOutput()
```

AST · строки 165–172

```
167 Вызывает check(CachedValue != nullptr)
168 Объявляет — TSafeSharedPtr<IData> Result = CachedValue;
169 Записывает в CachedValue значение TSafeSharedPtr<IData>()
170 Операция — LastDataTimestamp++
171 Возвращает Result
```

<a id="sym-249815"></a>

## UE::GeometryFlow::FNamedDataMap::Add

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 195 · function

```
void UE::GeometryFlow::FNamedDataMap::Add(const FString & Name,FDataFlags Flags=FDataFlags ())
```

AST · строки 195–201

```
197 Вызывает check(Contains(Name) == false)
198 Вызывает Names.Add(Name)
199 Вызывает Datas.Add(TSafeSharedPtr<IData>())
200 Вызывает DatasFlags.Add(Flags)
```

<a id="sym-249816"></a>

## UE::GeometryFlow::FNamedDataMap::Add

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 203 · function

```
void UE::GeometryFlow::FNamedDataMap::Add(const FString & Name,TSafeSharedPtr<IData> Data,FDataFlags Flags=FDataFlags ())
```

AST · строки 203–209

```
205 Вызывает check(Contains(Name) == false)
206 Вызывает Names.Add(Name)
207 Вызывает Datas.Add(Data)
208 Вызывает DatasFlags.Add(Flags)
```

<a id="sym-249817"></a>

## UE::GeometryFlow::FNamedDataMap::Contains

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 211 · function

```
bool UE::GeometryFlow::FNamedDataMap::Contains(const FString & Name) const
```

Возвращает результат Names.Contains с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает Names.Contains(Name)
```

<a id="sym-249818"></a>

## UE::GeometryFlow::FNamedDataMap::GetNames

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 213 · function

```
const TArray<FString> & UE::GeometryFlow::FNamedDataMap::GetNames() const
```

Границы Ctags · строки 213–213

```
213 Возвращает Names
```

<a id="sym-249819"></a>

## UE::GeometryFlow::FNamedDataMap::FindData

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 215 · function

```
TSafeSharedPtr<IData> UE::GeometryFlow::FNamedDataMap::FindData(const FString & Name) const
```

AST · строки 215–223

```
217 Объявляет — int32 Index = Names.IndexOfByKey(Name);
218 Если (ensure(Index != INDEX_NONE))
220   Возвращает Datas[Index]
222 Возвращает nullptr
```

<a id="sym-249820"></a>

## UE::GeometryFlow::FNamedDataMap::GetDataFlags

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 225 · function

```
FDataFlags UE::GeometryFlow::FNamedDataMap::GetDataFlags(const FString & Name) const
```

AST · строки 225–233

```
227 Объявляет — int32 Index = Names.IndexOfByKey(Name);
228 Если (ensure(Index != INDEX_NONE))
230   Возвращает DatasFlags[Index]
232 Возвращает FDataFlags()
```

<a id="sym-249821"></a>

## UE::GeometryFlow::FNamedDataMap::SetData

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 235 · function

```
bool UE::GeometryFlow::FNamedDataMap::SetData(const FString & Name,TSafeSharedPtr<IData> Data)
```

AST · строки 235–244

```
237 Объявляет — int32 Index = Names.IndexOfByKey(Name);
238 Если (ensure(Index != INDEX_NONE))
240   Записывает в Datas[Index] значение Data
241   Возвращает true
243 Возвращает false
```

<a id="sym-249822"></a>

## UE::GeometryFlow::FEvaluationInfo::FEvaluationInfo

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 253 · prototype

```
UE_API UE::GeometryFlow::FEvaluationInfo::FEvaluationInfo()
```

[Разбор связанной реализации](symbols-0250.md#sym-249657)

<a id="sym-249823"></a>

## UE::GeometryFlow::FEvaluationInfo::~FEvaluationInfo

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 254 · prototype

```
UE::GeometryFlow::FEvaluationInfo::~FEvaluationInfo()
```

Явное объявление · строки 254–254

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-249824"></a>

## UE::GeometryFlow::FEvaluationInfo::Reset

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 256 · prototype

```
UE_API void UE::GeometryFlow::FEvaluationInfo::Reset()
```

[Разбор связанной реализации](symbols-0250.md#sym-249658)

<a id="sym-249825"></a>

## UE::GeometryFlow::FEvaluationInfo::CountEvaluation

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 258 · prototype

```
UE_API void UE::GeometryFlow::FEvaluationInfo::CountEvaluation(FNode * Node)
```

[Разбор связанной реализации](symbols-0250.md#sym-249659)

<a id="sym-249826"></a>

## UE::GeometryFlow::FEvaluationInfo::NumEvaluations

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 259 · function

```
int UE::GeometryFlow::FEvaluationInfo::NumEvaluations() const
```

AST · строки 259–259

```
259 Возвращает EvaluationsCount
```

<a id="sym-249827"></a>

## UE::GeometryFlow::FEvaluationInfo::CountCompute

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 261 · prototype

```
UE_API void UE::GeometryFlow::FEvaluationInfo::CountCompute(FNode * Node)
```

[Разбор связанной реализации](symbols-0250.md#sym-249660)

<a id="sym-249828"></a>

## UE::GeometryFlow::FEvaluationInfo::NumComputes

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 262 · function

```
int UE::GeometryFlow::FEvaluationInfo::NumComputes() const
```

AST · строки 262–262

```
262 Возвращает ComputesCount
```

<a id="sym-249829"></a>

## UE::GeometryFlow::FEvalRequirement::FEvalRequirement

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 279 · function

```
UE::GeometryFlow::FEvalRequirement::FEvalRequirement()
```

AST · строки 279–279

```
279 Пустое тело функции.
```

<a id="sym-249830"></a>

## UE::GeometryFlow::FEvalRequirement::FEvalRequirement

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 280 · function

```
UE::GeometryFlow::FEvalRequirement::FEvalRequirement(const FString & Name)
```

AST · строки 280–280

```
280 Инициализирует — : InputName(Name)
280 Пустое тело функции.
```

<a id="sym-249831"></a>

## UE::GeometryFlow::FEvalRequirement::FEvalRequirement

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 282 · function

```
UE::GeometryFlow::FEvalRequirement::FEvalRequirement(const FString & NameIn,FNodeInputFlags InputFlagsIn)
```

AST · строки 282–283

```
283 Инициализирует — : InputName(NameIn), InputFlags(InputFlagsIn)
283 Пустое тело функции.
```

<a id="sym-249832"></a>

## UE::GeometryFlow::FNode::FNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 292 · prototype

```
UE::GeometryFlow::FNode::FNode()
```

Явное объявление · строки 292–292

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-249833"></a>

## UE::GeometryFlow::FNode::FNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 293 · prototype

```
UE::GeometryFlow::FNode::FNode(const FNode &)
```

Явное объявление · строки 293–293

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-249834"></a>

## UE::GeometryFlow::FNode::operator =

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 294 · prototype

```
FNode & UE::GeometryFlow::FNode::operator =(const FNode &)
```

Явное объявление · строки 294–294

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-249835"></a>

## UE::GeometryFlow::FNode::FNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 295 · prototype

```
UE::GeometryFlow::FNode::FNode(FNode &&)
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-249836"></a>

## UE::GeometryFlow::FNode::operator =

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 296 · prototype

```
FNode & UE::GeometryFlow::FNode::operator =(FNode &&)
```

Явное объявление · строки 296–296

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-249837"></a>

## UE::GeometryFlow::FNode::~FNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 297 · prototype

```
UE::GeometryFlow::FNode::~FNode()
```

Явное объявление · строки 297–297

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-249838"></a>

## UE::GeometryFlow::FNode::StaticType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 301 · function

```
FName UE::GeometryFlow::FNode::StaticType()
```

AST · строки 301–301

```
301 Возвращает "FNode"
```

<a id="sym-249839"></a>

## UE::GeometryFlow::FNode::GetType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 302 · function

```
FName UE::GeometryFlow::FNode::GetType() const
```

AST · строки 302–302

```
302 Возвращает "FNode"
```

<a id="sym-249840"></a>

## UE::GeometryFlow::FNode::IsA

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 303 · function

```
bool UE::GeometryFlow::FNode::IsA(FName InType) const
```

AST · строки 303–306

```
305 Возвращает InType.ToString().Equals(StaticType().ToString())
```

<a id="sym-249841"></a>

## UE::GeometryFlow::FNode::SetIdentifier

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 309 · function

```
void UE::GeometryFlow::FNode::SetIdentifier(const FString & IdentifierIn)
```

Выполняет присваивание Identifier из IdentifierIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 309–309

```
309 Записывает в Identifier значение IdentifierIn
```

<a id="sym-249842"></a>

## UE::GeometryFlow::FNode::GetIdentifier

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 310 · function

```
const FString & UE::GeometryFlow::FNode::GetIdentifier() const
```

Границы Ctags · строки 310–310

```
310 Возвращает Identifier
```

<a id="sym-249843"></a>

## UE::GeometryFlow::FNode::GetVersionID

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 313 · function

```
int32 UE::GeometryFlow::FNode::GetVersionID() const
```

AST · строки 313–313

```
313 Возвращает -1
```

<a id="sym-249844"></a>

## UE::GeometryFlow::FNode::Serialize

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 314 · function

```
void UE::GeometryFlow::FNode::Serialize(FArchive & Ar)
```

AST · строки 314–332

```
316 Если (Ar.IsLoading())
318   Объявляет — int32 SavedVersion;
319   Операция — Ar << SavedVersion
321   Объявляет — const int32 ExpectedVersion = GetVersionID();
322   Если (SavedVersion != ExpectedVersion)
324     Вызывает UpdateVersion(Ar, SavedVersion)
327 Иначе
329   Объявляет — int32 ThisVersion = GetVersionID();
330   Операция — Ar << ThisVersion
```

<a id="sym-249845"></a>

## UE::GeometryFlow::FNode::GetInputType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 334 · prototype

```
UE_API EGeometryFlowResult UE::GeometryFlow::FNode::GetInputType(FString Name,int32 & TypeOut) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249629)

<a id="sym-249846"></a>

## UE::GeometryFlow::FNode::GetOutputType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 335 · prototype

```
UE_API EGeometryFlowResult UE::GeometryFlow::FNode::GetOutputType(FString Name,int32 & TypeOut) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249633)

<a id="sym-249847"></a>

## UE::GeometryFlow::FNode::GetInputFlags

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 337 · prototype

```
UE_API FNodeInputFlags UE::GeometryFlow::FNode::GetInputFlags(FString InputName) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249631)

<a id="sym-249848"></a>

## UE::GeometryFlow::FNode::EnumerateInputs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 339 · prototype

```
UE_API void UE::GeometryFlow::FNode::EnumerateInputs(TFunctionRef<void (const FString & Name,const TUniquePtr<INodeInput> & Input)> EnumerateFunc) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249635)

<a id="sym-249849"></a>

## UE::GeometryFlow::FNode::EnumerateOutputs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 340 · prototype

```
UE_API void UE::GeometryFlow::FNode::EnumerateOutputs(TFunctionRef<void (const FString & Name,const TUniquePtr<INodeOutput> & Output)> EnumerateFunc) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249636)

<a id="sym-249850"></a>

## UE::GeometryFlow::FNode::IsOutputAvailable

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 342 · prototype

```
UE_API bool UE::GeometryFlow::FNode::IsOutputAvailable(FString OutputName) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249637)

<a id="sym-249851"></a>

## UE::GeometryFlow::FNode::StealOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 344 · prototype

```
UE_API TSafeSharedPtr<IData> UE::GeometryFlow::FNode::StealOutput(FString OutputName)
```

[Разбор связанной реализации](symbols-0250.md#sym-249638)

<a id="sym-249852"></a>

## UE::GeometryFlow::FNode::GetOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 346 · prototype

```
UE_API TSafeSharedPtr<IData> UE::GeometryFlow::FNode::GetOutput(const FString & OutputName) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249651)

<a id="sym-249853"></a>

## UE::GeometryFlow::FNode::CollectRequirements

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 352 · prototype

```
UE_API void UE::GeometryFlow::FNode::CollectRequirements(const TArray<FString> & Outputs,TArray<FEvalRequirement> & RequiredInputsOut)
```

[Разбор связанной реализации](symbols-0250.md#sym-249639)

Комментарий исходника

```
Find the list of named inputs that must be available to compute the named Outputs.
By default will return all Inputs if any of the listed Outputs exists on this Node.
```

<a id="sym-249854"></a>

## UE::GeometryFlow::FNode::CollectAllRequirements

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 356 · prototype

```
UE_API void UE::GeometryFlow::FNode::CollectAllRequirements(TArray<FEvalRequirement> & RequiredInputsOut)
```

[Разбор связанной реализации](symbols-0250.md#sym-249640)

<a id="sym-249855"></a>

## UE::GeometryFlow::FNode::Evaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 358 · prototype

```
void UE::GeometryFlow::FNode::Evaluate(const FNamedDataMap & DatasIn,FNamedDataMap & DatasOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-249856"></a>

## UE::GeometryFlow::FNode::GetDefaultInputData

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 363 · function

```
TSafeSharedPtr<IData> UE::GeometryFlow::FNode::GetDefaultInputData(FString InputName) const
```

AST · строки 363–370

```
365 Если (InputDefaultValues.Contains(InputName))
367   Возвращает InputDefaultValues[InputName]
369 Возвращает TSafeSharedPtr<IData>()
```

<a id="sym-249857"></a>

## UE::GeometryFlow::FNode::AddInput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 375 · prototype

```
UE_API void UE::GeometryFlow::FNode::AddInput(FString Name,TUniquePtr<INodeInput> && Input,TSafeSharedPtr<IData> DefaultData=TSafeSharedPtr<IData> ())
```

[Разбор связанной реализации](symbols-0250.md#sym-249627)

Комментарий исходника

```
derived types configure inputs and outputs in their constructor
```

<a id="sym-249858"></a>

## UE::GeometryFlow::FNode::AddOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 376 · prototype

```
UE_API void UE::GeometryFlow::FNode::AddOutput(FString Name,TUniquePtr<INodeOutput> && Output)
```

[Разбор связанной реализации](symbols-0250.md#sym-249628)

<a id="sym-249859"></a>

## UE::GeometryFlow::FNode::FNodeInputInfo::FNodeInputInfo

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 387 · prototype

```
UE::GeometryFlow::FNode::FNodeInputInfo::FNodeInputInfo()
```

Явное объявление · строки 387–387

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-249860"></a>

## UE::GeometryFlow::FNode::FNodeInputInfo::FNodeInputInfo

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 388 · prototype

```
UE::GeometryFlow::FNode::FNodeInputInfo::FNodeInputInfo(const FNodeInputInfo &)
```

Явное объявление · строки 388–388

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-249861"></a>

## UE::GeometryFlow::FNode::FNodeInputInfo::operator =

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 389 · prototype

```
FNodeInputInfo & UE::GeometryFlow::FNode::FNodeInputInfo::operator =(const FNodeInputInfo &)
```

Явное объявление · строки 389–389

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-249862"></a>

## UE::GeometryFlow::FNode::FNodeInputInfo::FNodeInputInfo

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 390 · prototype

```
UE::GeometryFlow::FNode::FNodeInputInfo::FNodeInputInfo(FNodeInputInfo &&)
```

Явное объявление · строки 390–390

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-249863"></a>

## UE::GeometryFlow::FNode::FNodeInputInfo::operator =

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 391 · prototype

```
FNodeInputInfo & UE::GeometryFlow::FNode::FNodeInputInfo::operator =(FNodeInputInfo &&)
```

Явное объявление · строки 391–391

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-249864"></a>

## UE::GeometryFlow::FNode::FNodeOutputInfo::FNodeOutputInfo

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 401 · prototype

```
UE::GeometryFlow::FNode::FNodeOutputInfo::FNodeOutputInfo()
```

Явное объявление · строки 401–401

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-249865"></a>

## UE::GeometryFlow::FNode::FNodeOutputInfo::FNodeOutputInfo

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 402 · prototype

```
UE::GeometryFlow::FNode::FNodeOutputInfo::FNodeOutputInfo(const FNodeOutputInfo &)
```

Явное объявление · строки 402–402

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-249866"></a>

## UE::GeometryFlow::FNode::FNodeOutputInfo::operator =

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 403 · prototype

```
FNodeOutputInfo & UE::GeometryFlow::FNode::FNodeOutputInfo::operator =(const FNodeOutputInfo &)
```

Явное объявление · строки 403–403

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-249867"></a>

## UE::GeometryFlow::FNode::FNodeOutputInfo::FNodeOutputInfo

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 404 · prototype

```
UE::GeometryFlow::FNode::FNodeOutputInfo::FNodeOutputInfo(FNodeOutputInfo &&)
```

Явное объявление · строки 404–404

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-249868"></a>

## UE::GeometryFlow::FNode::FNodeOutputInfo::operator =

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 405 · prototype

```
FNodeOutputInfo & UE::GeometryFlow::FNode::FNodeOutputInfo::operator =(FNodeOutputInfo &&)
```

Явное объявление · строки 405–405

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-249869"></a>

## UE::GeometryFlow::FNode::SetOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 411 · prototype

```
UE_API void UE::GeometryFlow::FNode::SetOutput(const FString & OutputName,TSafeSharedPtr<IData> NewData)
```

[Разбор связанной реализации](symbols-0250.md#sym-249649)

<a id="sym-249870"></a>

## UE::GeometryFlow::FNode::ClearOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 416 · prototype

```
UE_API void UE::GeometryFlow::FNode::ClearOutput(const FString & OutputName)
```

[Разбор связанной реализации](symbols-0250.md#sym-249653)

<a id="sym-249871"></a>

## UE::GeometryFlow::FNode::ClearAllOutputs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 417 · prototype

```
UE_API void UE::GeometryFlow::FNode::ClearAllOutputs()
```

[Разбор связанной реализации](symbols-0250.md#sym-249655)

<a id="sym-249872"></a>

## UE::GeometryFlow::FNode::ConfigureInputFlags

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 426 · prototype

```
UE_API void UE::GeometryFlow::FNode::ConfigureInputFlags(const FString & InputName,FNodeInputFlags Flags)
```

[Разбор связанной реализации](symbols-0250.md#sym-249641)

Комментарий исходника

```
helper functions for setup
```

<a id="sym-249873"></a>

## UE::GeometryFlow::FNode::IsInputDirty

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 429 · prototype

```
UE_API bool UE::GeometryFlow::FNode::IsInputDirty(FString Name,int32 NewTimestamp) const
```

[Разбор связанной реализации](symbols-0250.md#sym-249643)

Комментарий исходника

```
helper functions for evaluation
```

<a id="sym-249874"></a>

## UE::GeometryFlow::FNode::CheckIsInputDirtyAndUpdate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 430 · prototype

```
UE_API bool UE::GeometryFlow::FNode::CheckIsInputDirtyAndUpdate(FString Name,int32 NewTimestamp)
```

[Разбор связанной реализации](symbols-0250.md#sym-249645)

<a id="sym-249875"></a>

## UE::GeometryFlow::FNode::UpdateInputTimestamp

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 431 · prototype

```
UE_API void UE::GeometryFlow::FNode::UpdateInputTimestamp(FString Name,int32 NewTimestamp)
```

[Разбор связанной реализации](symbols-0250.md#sym-249647)

<a id="sym-249876"></a>

## UE::GeometryFlow::FNode::FindAndUpdateInputForEvaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 433 · prototype

```
UE_API TSafeSharedPtr<IData> UE::GeometryFlow::FNode::FindAndUpdateInputForEvaluate(const FString & InputName,const FNamedDataMap & DatasIn,bool & bAccumModifiedOut,bool & bAccumValidOut)
```

[Разбор связанной реализации](symbols-0250.md#sym-249656)

<a id="sym-249877"></a>

## UE::GeometryFlow::FNode::UpdateVersion

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 439 · function

```
void UE::GeometryFlow::FNode::UpdateVersion(FArchive & Ar,int32 SavedVersion)
```

AST · строки 439–439

```
439 Пустое тело функции.
```

<a id="sym-249878"></a>

## UE::GeometryFlow::CastToNodePtr

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNode.h, строка 443 · function

```
NodeType * UE::GeometryFlow::CastToNodePtr(FNode * Node)
```

AST · строки 443–451

```
445 Объявляет — NodeType* Result = nullptr;
446 Если (Node->IsA(NodeType::StaticType()))
448   Записывает в Result значение static_cast<NodeType*>(Node)
450 Возвращает Result
```

<a id="sym-249879"></a>

## UE::GeometryFlow::FNodeFactory::FNodeFactory

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNodeFactory.h, строка 33 · prototype

```
UE::GeometryFlow::FNodeFactory::FNodeFactory(const FNodeFactory &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-249880"></a>

## UE::GeometryFlow::FNodeFactory::GetInstance

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNodeFactory.h, строка 37 · prototype

```
FNodeFactory & UE::GeometryFlow::FNodeFactory::GetInstance()
```

[Разбор связанной реализации](symbols-0250.md#sym-249661)

<a id="sym-249881"></a>

## UE::GeometryFlow::FNodeFactory::TearDown

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNodeFactory.h, строка 38 · prototype

```
void UE::GeometryFlow::FNodeFactory::TearDown()
```

[Разбор связанной реализации](symbols-0250.md#sym-249662)

<a id="sym-249882"></a>

## UE::GeometryFlow::FNodeFactory::RegisterType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNodeFactory.h, строка 42 · function

```
bool UE::GeometryFlow::FNodeFactory::RegisterType(FString NodeTypePrettyName=FString (),FString TypeCategory=FString ())
```

AST · строки 42–63

```
44 Объявляет — const FName NodeTypeName = NodeType::StaticType();
45 Если (Factories.Contains(NodeTypeName))
47   Возвращает false
50 Если (NodeTypePrettyName.IsEmpty())
52   Записывает в NodeTypePrettyName значение NodeTypeName.ToString()
54 Если (TypeCategory.IsEmpty())
56   Записывает в TypeCategory значение FString("Geometry Flow")
59 Объявляет — FNodeFactoryInfo NodeFactoryInfo= {NodeTypePrettyName, TypeCategory, []() { return MakeUnique<NodeType>(); } };
61 Вызывает Factories.Add(NodeTypeName, NodeFactoryInfo)
62 Возвращает true
```

<a id="sym-249883"></a>

## UE::GeometryFlow::FNodeFactory::RegisterType::__anond874d8a80102

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNodeFactory.h, строка 59 · function

```
UE::GeometryFlow::FNodeFactory::RegisterType::__anond874d8a80102()
```

Лямбда AST · строки 59–59

```
59 Захват лямбды — []
59 Возвращает MakeUnique<NodeType>()
```

<a id="sym-249884"></a>

## UE::GeometryFlow::FNodeFactory::CanMake

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNodeFactory.h, строка 66 · function

```
bool UE::GeometryFlow::FNodeFactory::CanMake() const
```

AST · строки 66–69

```
68 Возвращает CanMake(NodeType::StaticType())
```

<a id="sym-249885"></a>

## UE::GeometryFlow::FNodeFactory::CanMake

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNodeFactory.h, строка 72 · function

```
bool UE::GeometryFlow::FNodeFactory::CanMake(const FName NodeTypeName) const
```

Возвращает результат Factories.Contains с аргументами NodeTypeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает Factories.Contains(NodeTypeName)
```

<a id="sym-249886"></a>

## UE::GeometryFlow::FNodeFactory::CreateNodeOfType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNodeFactory.h, строка 78 · function

```
TUniquePtr<FNode> UE::GeometryFlow::FNodeFactory::CreateNodeOfType(const FName NodeTypeName) const
```

AST · строки 78–87

```
80 Объявляет — TUniquePtr<FNode> Result(nullptr);
81 Если (CanMake(NodeTypeName))
83   Объявляет — const FNodeFactoryInfo& FactoryInfo = Factories[NodeTypeName];
84   Записывает в Result значение FactoryInfo.TypeFactory()
86 Возвращает Result
```

<a id="sym-249887"></a>

## UE::GeometryFlow::FNodeFactory::GetFactories

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNodeFactory.h, строка 89 · function

```
const TMap<const FName,FNodeFactory::FNodeFactoryInfo> & UE::GeometryFlow::FNodeFactory::GetFactories() const
```

Границы Ctags · строки 89–89

```
89 Возвращает Factories
```

<a id="sym-249888"></a>

## UE::GeometryFlow::FNodeFactory::FNodeFactory

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNodeFactory.h, строка 97 · function

```
UE::GeometryFlow::FNodeFactory::FNodeFactory()
```

AST · строки 97–98

```
98 Пустое тело функции.
```

<a id="sym-249889"></a>

## UE::GeometryFlow::MakeMovableData

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNodeUtil.h, строка 17 · function

```
TSafeSharedPtr<TMovableData<DataType,DataType::DataTypeIdentifier>> UE::GeometryFlow::MakeMovableData(DataType && Data)
```

AST · строки 17–20

```
19 Возвращает MakeShared<TMovableData<DataType, DataType::DataTypeIdentifier>, ESPMode::ThreadSafe>(MoveTemp(Data))
```

<a id="sym-249890"></a>

## UE::GeometryFlow::MakeBasicInput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNodeUtil.h, строка 24 · function

```
TUniquePtr<TBasicNodeInput<DataType,DataType::DataTypeIdentifier>> UE::GeometryFlow::MakeBasicInput()
```

AST · строки 24–27

```
26 Возвращает MakeUnique<TBasicNodeInput<DataType, DataType::DataTypeIdentifier>>()
```

<a id="sym-249891"></a>

## UE::GeometryFlow::MakeBasicOutput

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNodeUtil.h, строка 30 · function

```
TUniquePtr<TBasicNodeOutput<DataType,DataType::DataTypeIdentifier>> UE::GeometryFlow::MakeBasicOutput()
```

AST · строки 30–33

```
32 Возвращает MakeUnique<TBasicNodeOutput<DataType, DataType::DataTypeIdentifier>>()
```

<a id="sym-249892"></a>

## UE::GeometryFlow::ExtractData

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowNodeUtil.h, строка 36 · function

```
EGeometryFlowResult UE::GeometryFlow::ExtractData(TSafeSharedPtr<IData> Data,T & Storage,int32 StorageTypeIdentifier,bool bTryTakeResult)
```

AST · строки 36–56

```
41 Если (Data->GetPayloadType() != StorageTypeIdentifier)
43   Возвращает EGeometryFlowResult::UnmatchedTypes
45 Если (bTryTakeResult)
47   Вызывает Data->GiveTo(Storage, StorageTypeIdentifier)
49 Иначе
51   Вызывает Data->GetDataCopy(Storage, StorageTypeIdentifier)
54 Возвращает EGeometryFlowResult::Ok
```

<a id="sym-249893"></a>

## UE::GeometryFlow::FSourceNodeBase::FSourceNodeBase

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 26 · prototype

```
UE::GeometryFlow::FSourceNodeBase::FSourceNodeBase()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-249894"></a>

## UE::GeometryFlow::FSourceNodeBase::~FSourceNodeBase

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 28 · prototype

```
UE::GeometryFlow::FSourceNodeBase::~FSourceNodeBase()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-249895"></a>

## UE::GeometryFlow::FSourceNodeBase::GetSourceDataType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 31 · function

```
int UE::GeometryFlow::FSourceNodeBase::GetSourceDataType() const
```

AST · строки 31–31

```
31 Возвращает -1
```

<a id="sym-249896"></a>

## UE::GeometryFlow::FSourceNodeBase::CollectRequirements

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 34 · function

```
void UE::GeometryFlow::FSourceNodeBase::CollectRequirements(const TArray<FString> & Outputs,TArray<FEvalRequirement> & RequiredInputsOut)
```

AST · строки 34–37

```
36 Завершает вызов без значения
```

<a id="sym-249897"></a>

## UE::GeometryFlow::FSourceNodeBase::CollectAllRequirements

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 39 · function

```
void UE::GeometryFlow::FSourceNodeBase::CollectAllRequirements(TArray<FEvalRequirement> & RequiredInputsOut)
```

AST · строки 39–42

```
41 Завершает вызов без значения
```

<a id="sym-249898"></a>

## UE::GeometryFlow::FSourceNodeBase::AsStructOnScope

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 46 · prototype

```
TSharedPtr<FStructOnScope> UE::GeometryFlow::FSourceNodeBase::AsStructOnScope() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-249899"></a>

## UE::GeometryFlow::FSourceNodeBase::UpdateSourceFromStructOnScope

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 49 · prototype

```
void UE::GeometryFlow::FSourceNodeBase::UpdateSourceFromStructOnScope(const FStructOnScope & StructOnScope)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-249900"></a>

## UE::GeometryFlow::TSourceNodeBase::OutParamValue

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 65 · function

```
const FString UE::GeometryFlow::TSourceNodeBase::OutParamValue()
```

Возвращает результат TEXT с аргументами "Value". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает TEXT("Value")
```

<a id="sym-249901"></a>

## UE::GeometryFlow::TSourceNodeBase::TSourceNodeBase

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 68 · function

```
UE::GeometryFlow::TSourceNodeBase::TSourceNodeBase()
```

AST · строки 68–75

```
70 Объявляет — T InitialValue;
71 Записывает в Value значение MakeSafeShared<DataType>(InitialValue)
72 Вызывает AddOutput(OutParamValue(), MakeUnique<TBasicNodeOutput<T, StorageTypeIdentifier>>())
74 Вызывает UpdateSourceValue(InitialValue)
```

<a id="sym-249902"></a>

## UE::GeometryFlow::TSourceNodeBase::~TSourceNodeBase

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 77 · prototype

```
UE::GeometryFlow::TSourceNodeBase::~TSourceNodeBase()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-249903"></a>

## UE::GeometryFlow::TSourceNodeBase::GetSourceDataType

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 79 · function

```
int UE::GeometryFlow::TSourceNodeBase::GetSourceDataType() const
```

AST · строки 79–79

```
79 Возвращает DataTypeIdentifier
```

<a id="sym-249904"></a>

## UE::GeometryFlow::TSourceNodeBase::UpdateSourceValue

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 81 · function

```
void UE::GeometryFlow::TSourceNodeBase::UpdateSourceValue(const T & NewValue)
```

AST · строки 81–85

```
83 Вызывает Value->SetData(NewValue)
84 Вызывает SetOutput(OutParamValue(), Value)
```

<a id="sym-249905"></a>

## UE::GeometryFlow::TSourceNodeBase::GetSourceValue

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 87 · function

```
void UE::GeometryFlow::TSourceNodeBase::GetSourceValue(T & OutValue)
```

Передаёт управление Value->GetData с аргументами OutValue. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает Value->GetData(OutValue)
```

<a id="sym-249906"></a>

## UE::GeometryFlow::TSourceNodeBase::Evaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 92 · function

```
void UE::GeometryFlow::TSourceNodeBase::Evaluate(const FNamedDataMap & DatasIn,FNamedDataMap & DatasOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 92–101

```
97 Если (ensure(DatasOut.Contains(OutParamValue())))
99   Вызывает DatasOut.SetData(OutParamValue(), GetOutput(OutParamValue()))
```

<a id="sym-249907"></a>

## UE::GeometryFlow::TSourceNodeBase::AsStructOnScope

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 104 · function

```
TSharedPtr<FStructOnScope> UE::GeometryFlow::TSourceNodeBase::AsStructOnScope() const
```

AST · строки 104–108

```
106 Объявляет — TSharedPtr<FStructOnScope> StructOnScope(nullptr);
107 Возвращает StructOnScope
```

<a id="sym-249908"></a>

## UE::GeometryFlow::TSourceNodeBase::UpdateSourceFromStructOnScope

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 111 · function

```
void UE::GeometryFlow::TSourceNodeBase::UpdateSourceFromStructOnScope(const FStructOnScope & StructOnScope)
```

AST · строки 111–113

```
112 Пустое тело функции.
```

<a id="sym-249909"></a>

## UE::GeometryFlow::TSourceNodeBase::Serialize

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 115 · function

```
void UE::GeometryFlow::TSourceNodeBase::Serialize(FArchive & Ar)
```

Передаёт управление Value->Serialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает Value->Serialize(Ar)
```

<a id="sym-249910"></a>

## UE::GeometryFlow::TUStructSourceNode::~TUStructSourceNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 135 · prototype

```
UE::GeometryFlow::TUStructSourceNode::~TUStructSourceNode()
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-249911"></a>

## UE::GeometryFlow::TUStructSourceNode::AsStructOnScope

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 138 · function

```
TSharedPtr<FStructOnScope> UE::GeometryFlow::TUStructSourceNode::AsStructOnScope() const
```

AST · строки 138–146

```
140 Операция — typedef TStructOnScope<UStructType> FTypedStructOnScope;
142 Объявляет — TSharedPtr<FTypedStructOnScope> StructOnScope = MakeShared< FTypedStructOnScope >();
143 Вызывает StructOnScope->template InitializeAs<UStructType>(Value.Get()->template GetDataConstRef<UStructType>(StorageTypeIdentifier))
145 Возвращает StructOnScope
```

<a id="sym-249912"></a>

## UE::GeometryFlow::TUStructSourceNode::UpdateSourceFromStructOnScope

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 149 · function

```
void UE::GeometryFlow::TUStructSourceNode::UpdateSourceFromStructOnScope(const FStructOnScope & StructOnScope)
```

AST · строки 149–157

```
151 Объявляет — TStructOnScope<UStructType> TypedStructOnScope;
152 Вызывает TypedStructOnScope.InitializeFromChecked(StructOnScope)
154 Объявляет — UStructType TmpParameters;
155 Записывает в TmpParameters значение *TypedStructOnScope.Get()
156 Вызывает this->UpdateSourceValue(TmpParameters)
```

<a id="sym-249913"></a>

## UE::GeometryFlow::__anon74e53c150111::PODSerializer

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 166 · function

```
void UE::GeometryFlow::__anon74e53c150111::PODSerializer(FArchive & Ar,PODType & Data)
```

AST · строки 166–169

```
168 Операция — Ar << Data
```

<a id="sym-249914"></a>

## UE::GeometryFlow::__anon74e53c150111::PODStructSerializer

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 172 · function

```
void UE::GeometryFlow::__anon74e53c150111::PODStructSerializer(FArchive & Ar,PODStructType & Data)
```

AST · строки 172–181

```
174 Объявляет — int64 NumBits;
175 Если (Ar.IsSaving())
177   Записывает в NumBits значение sizeof(Data) * 8
179 Операция — Ar << NumBits
180 Вызывает Ar.SerializeBits((void*)&Data, NumBits)
```

<a id="sym-249915"></a>

## UE::GeometryFlow::__anon74e53c150111::UStructSerializer

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTSourceNode.h, строка 184 · function

```
void UE::GeometryFlow::__anon74e53c150111::UStructSerializer(FArchive & Ar,UStructType & Data)
```

AST · строки 184–188

```
186 Объявляет — UScriptStruct* const Struct = UStructType::StaticStruct();
187 Вызывает Struct->SerializeTaggedProperties(Ar, (uint8*)&Data, Struct, nullptr)
```

<a id="sym-249916"></a>

## UE::GeometryFlow::MakeSafeShared

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/GeometryFlowTypes.h, строка 18 · function

```
TSafeSharedPtr<T> UE::GeometryFlow::MakeSafeShared(InArgTypes &&...Args)
```

AST · строки 18–21

```
20 Возвращает MakeShared<T, ESPMode::ThreadSafe>(Forward<InArgTypes>(Args)...)
```

<a id="sym-249917"></a>

## UE::GeometryFlow::TBinaryOpAddNode::__anona10d2dbb0102

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/MathNodes/ArithmeticNodes.h, строка 19 · function

```
UE::GeometryFlow::TBinaryOpAddNode::__anona10d2dbb0102(const T& A, const T& B)
```

Лямбда AST · строки 19–19

```
19 Захват лямбды — []
19 Возвращает A + B
```

<a id="sym-249918"></a>

## UE::GeometryFlow::TBinaryOpAddNode::TBinaryOpAddNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowCore/Public/MathNodes/ArithmeticNodes.h, строка 19 · function

```
UE::GeometryFlow::TBinaryOpAddNode::TBinaryOpAddNode()
```

AST · строки 19–20

```
19 Инициализирует — : TBinaryOpLambdaNode<T, StorageTypeIdentifier>([](const T& A, const T& B) { return A + B; })
20 Пустое тело функции.
```

<a id="sym-249919"></a>

## FMakeMeshBakingCacheNode::Evaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/DataTypes/MeshImageBakingData.cpp, строка 10 · function

```
void FMakeMeshBakingCacheNode::Evaluate(const FNamedDataMap & DatasIn,FNamedDataMap & DatasOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 10–59

```
15 Если (ensure(DatasOut.Contains(OutParamCache())))
17   Объявляет — bool bAllInputsValid = true;
18   Объявляет — bool bRecomputeRequired = (IsOutputAvailable(OutParamCache()) == false);
19   Объявляет — TSafeSharedPtr<IData> DetailMeshArg = FindAndUpdateInputForEvaluate(InParamDetailMesh(), DatasIn, bRecomputeRequired, bAllInputsValid);
20   Объявляет — TSafeSharedPtr<IData> TargetMeshArg = FindAndUpdateInputForEvaluate(InParamTargetMesh(), DatasIn, bRecomputeRequired, bAllInputsValid);
21   Объявляет — TSafeSharedPtr<IData> SettingsArg = FindAndUpdateInputForEvaluate(InParamSettings(), DatasIn, bRecomputeRequired, bAllInputsValid);
22   Если (bAllInputsValid)
24     Если (bRecomputeRequired)
27       Объявляет — FMeshMakeBakingCacheSettings Settings;
28       Вызывает SettingsArg->GetDataCopy(Settings, FMeshMakeBakingCacheSettings::DataTypeIdentifier)
31       Объявляет — bool bDetailIsMeshMutable = DatasIn.GetDataFlags(InParamDetailMesh()).bIsMutableData;
32       Объявляет — bool bTargetIsMeshMutable = DatasIn.GetDataFlags(InParamTargetMesh()).bIsMutableData;
35       Объявляет — TUniquePtr<FMeshBakingCache> NewCache = MakeUnique<FMeshBakingCache>();
36       Записывает в NewCache->DetailMesh значение DetailMeshArg->GetDataConstRef<FDynamicMesh3>((int)EMeshProcessingDataTypes::DynamicMesh)
37       Записывает в NewCache->DetailSpatial значение FDynamicMeshAABBTree3(&NewCache->DetailMesh, true)
38       Записывает в NewCache->TargetMesh значение TargetMeshArg->GetDataConstRef<FDynamicMesh3>((int)EMeshProcessingDataTypes::DynamicMesh)
40       Вызывает NewCache->BakeCache.SetDetailMesh(&NewCache->DetailMesh, &NewCache->DetailSpatial)
41       Вызывает NewCache->BakeCache.SetBakeTargetMesh(&NewCache->TargetMesh)
43       Объявляет — const int32 Width = FMath::Abs(Settings.Dimensions.X);
44       Объявляет — const int32 Height = FMath::Abs(Settings.Dimensions.Y);
45       Вызывает NewCache->BakeCache.SetDimensions(FImageDimensions(Width, Height))
46       Вызывает NewCache->BakeCache.SetUVLayer(Settings.UVLayer)
47       Вызывает NewCache->BakeCache.SetThickness(Settings.Thickness)
49       Вызывает NewCache->BakeCache.ValidateCache()
51       Объявляет — TSafeSharedPtr<FMeshBakingCacheData> Result = MakeShared<FMeshBakingCacheData, ESPMode::ThreadSafe>(MoveTemp(NewCache));
52       Вызывает SetOutput(OutParamCache(), Result)
54       Вызывает EvaluationInfo->CountCompute(this)
56     Вызывает DatasOut.SetData(OutParamCache(), GetOutput(OutParamCache()))
```

<a id="sym-249920"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/GeometryFlowMeshProcessingModule.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogGeometryFlowMeshProcessing)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-249921"></a>

## FGeometryFlowMeshProcessingModule::StartupModule

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/GeometryFlowMeshProcessingModule.cpp, строка 11 · function

```
void FGeometryFlowMeshProcessingModule::StartupModule()
```

Передаёт управление UE::GeometryFlow::FMeshProcessingNodeRegistration::RegisterNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11–16

```
15 Вызывает UE::GeometryFlow::FMeshProcessingNodeRegistration::RegisterNodes()
```

<a id="sym-249922"></a>

## FGeometryFlowMeshProcessingModule::ShutdownModule

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/GeometryFlowMeshProcessingModule.cpp, строка 18 · function

```
void FGeometryFlowMeshProcessingModule::ShutdownModule()
```

AST · строки 18–22

```
19 Пустое тело функции.
```

<a id="sym-249923"></a>

## FBakeMeshMultiTextureNode::Evaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/MeshBakingNodes/BakeMeshMultiTextureNode.cpp, строка 13 · function

```
void FBakeMeshMultiTextureNode::Evaluate(const FNamedDataMap & DatasIn,FNamedDataMap & DatasOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 13–58

```
18 Если (ensure(DatasOut.Contains(OutParamTextureImage())))
20   Объявляет — bool bAllInputsValid = true;
21   Объявляет — bool bRecomputeRequired = (IsOutputAvailable(OutParamTextureImage()) == false);
22   Объявляет — TSafeSharedPtr<IData> BakeCacheArg = FindAndUpdateInputForEvaluate(InParamBakeCache(), DatasIn, bRecomputeRequired, bAllInputsValid);
23   Объявляет — TSafeSharedPtr<IData> MaterialToTextureMapArg = FindAndUpdateInputForEvaluate(InParamMaterialTextures(), DatasIn, bRecomputeRequired, bAllInputsValid);
24   Объявляет — TSafeSharedPtr<IData> SettingsArg = FindAndUpdateInputForEvaluate(InParamSettings(), DatasIn, bRecomputeRequired, bAllInputsValid);
26   Если (bAllInputsValid)
28     Если (bRecomputeRequired)
31       Объявляет — FBakeMeshMultiTextureSettings Settings;
32       Вызывает SettingsArg->GetDataCopy(Settings, FBakeMeshMultiTextureSettings::DataTypeIdentifier)
34       Объявляет — const FMeshBakingCache& BakeCacheContainer = BakeCacheArg->GetDataConstRef<FMeshBakingCache>((int)EMeshProcessingDataTypes::BakingCache);
35       Объявляет — const FDynamicMesh3& DetailMesh = BakeCacheContainer.DetailMesh;
36       Вызывает check(DetailMesh.HasAttributes() && DetailMesh.Attributes()->NumUVLayers() > Settings.DetailUVLayer)
37       Объявляет — const FDynamicMeshUVOverlay* DetailUVOverlay = DetailMesh.Attributes()->GetUVLayer(Settings.DetailUVLayer);
39       Объявляет — const FMaterialIDToTextureMap& SourceMaterialTextures = MaterialToTextureMapArg->GetDataConstRef<FMaterialIDToTextureMap>(FMaterialIDToTextureMap::DataTypeIdentifier);
42       Объявляет — FMeshMultiResampleImageBaker Baker;
43       Вызывает Baker.SetCache(&BakeCacheContainer.BakeCache)
44       Записывает в Baker.DetailUVOverlay значение DetailUVOverlay
45       Записывает в Baker.MultiTextures значение SourceMaterialTextures.MaterialIDTextureMap
46       Вызывает Baker.Bake()
48       Объявляет — FTextureImage ResultImage;
49       Записывает в ResultImage.Image значение MoveTemp(*Baker.TakeResult())
51       Вызывает SetOutput(OutParamTextureImage(), MakeMovableData<FTextureImage>(MoveTemp(ResultImage)) )
53       Вызывает EvaluationInfo->CountCompute(this)
55     Вызывает DatasOut.SetData(OutParamTextureImage(), GetOutput(OutParamTextureImage()))
```

<a id="sym-249924"></a>

## FBakeMeshNormalMapNode::Evaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/MeshBakingNodes/BakeMeshNormalMapNode.cpp, строка 13 · function

```
void FBakeMeshNormalMapNode::Evaluate(const FNamedDataMap & DatasIn,FNamedDataMap & DatasOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 13–51

```
18 Если (ensure(DatasOut.Contains(OutParamNormalMap())))
20   Объявляет — bool bAllInputsValid = true;
21   Объявляет — bool bRecomputeRequired = (IsOutputAvailable(OutParamNormalMap()) == false);
22   Объявляет — TSafeSharedPtr<IData> BakeCacheArg = FindAndUpdateInputForEvaluate(InParamBakeCache(), DatasIn, bRecomputeRequired, bAllInputsValid);
23   Объявляет — TSafeSharedPtr<IData> TangentsArg = FindAndUpdateInputForEvaluate(InParamTangents(), DatasIn, bRecomputeRequired, bAllInputsValid);
24   Объявляет — TSafeSharedPtr<IData> SettingsArg = FindAndUpdateInputForEvaluate(InParamSettings(), DatasIn, bRecomputeRequired, bAllInputsValid);
25   Если (bAllInputsValid)
27     Если (bRecomputeRequired)
30       Объявляет — FBakeMeshNormalMapSettings Settings;
31       Вызывает SettingsArg->GetDataCopy(Settings, FBakeMeshNormalMapSettings::DataTypeIdentifier)
33       Объявляет — const FMeshTangentsd& BaseTangents = TangentsArg->GetDataConstRef<FMeshTangentsd>((int)EMeshProcessingDataTypes::MeshTangentSet);
34       Объявляет — const FMeshBakingCache& BakeCacheContainer = BakeCacheArg->GetDataConstRef<FMeshBakingCache>((int)EMeshProcessingDataTypes::BakingCache);
36       Объявляет — FMeshNormalMapBaker NormalBaker;
37       Вызывает NormalBaker.SetCache( &BakeCacheContainer.BakeCache )
38       Записывает в NormalBaker.BaseMeshTangents значение &BaseTangents
39       Вызывает NormalBaker.Bake()
41       Объявляет — FNormalMapImage ResultImage;
42       Записывает в ResultImage.Image значение MoveTemp(*NormalBaker.TakeResult())
44       Вызывает SetOutput(OutParamNormalMap(), MakeMovableData<FNormalMapImage>(MoveTemp(ResultImage)))
46       Вызывает EvaluationInfo->CountCompute(this)
48     Вызывает DatasOut.SetData(OutParamNormalMap(), GetOutput(OutParamNormalMap()))
```

<a id="sym-249925"></a>

## FBakeMeshTextureImageNode::Evaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/MeshBakingNodes/BakeMeshTextureImageNode.cpp, строка 13 · function

```
void FBakeMeshTextureImageNode::Evaluate(const FNamedDataMap & DatasIn,FNamedDataMap & DatasOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 13–58

```
18 Если (ensure(DatasOut.Contains(OutParamTextureImage())))
20   Объявляет — bool bAllInputsValid = true;
21   Объявляет — bool bRecomputeRequired = (IsOutputAvailable(OutParamTextureImage()) == false);
22   Объявляет — TSafeSharedPtr<IData> BakeCacheArg = FindAndUpdateInputForEvaluate(InParamBakeCache(), DatasIn, bRecomputeRequired, bAllInputsValid);
23   Объявляет — TSafeSharedPtr<IData> ImageArg = FindAndUpdateInputForEvaluate(InParamImage(), DatasIn, bRecomputeRequired, bAllInputsValid);
24   Объявляет — TSafeSharedPtr<IData> SettingsArg = FindAndUpdateInputForEvaluate(InParamSettings(), DatasIn, bRecomputeRequired, bAllInputsValid);
25   Если (bAllInputsValid)
27     Если (bRecomputeRequired)
30       Объявляет — FBakeMeshTextureImageSettings Settings;
31       Вызывает SettingsArg->GetDataCopy(Settings, FBakeMeshTextureImageSettings::DataTypeIdentifier)
33       Объявляет — const FMeshBakingCache& BakeCacheContainer = BakeCacheArg->GetDataConstRef<FMeshBakingCache>((int)EMeshProcessingDataTypes::BakingCache);
34       Объявляет — const FDynamicMesh3& DetailMesh = BakeCacheContainer.DetailMesh;
35       Вызывает check(DetailMesh.HasAttributes() && DetailMesh.Attributes()->NumUVLayers() > Settings.DetailUVLayer)
36       Объявляет — const FDynamicMeshUVOverlay* DetailUVOverlay = DetailMesh.Attributes()->GetUVLayer(Settings.DetailUVLayer);
38       Объявляет — const FTextureImage& SourceImage = ImageArg->GetDataConstRef<FTextureImage>(FTextureImage::DataTypeIdentifier);
40       Объявляет — FMeshResampleImageBaker Baker;
41       Вызывает Baker.SetCache(&BakeCacheContainer.BakeCache)
42       Записывает в Baker.DetailUVOverlay значение DetailUVOverlay
43       Записывает в Baker.SampleFunction значение [&](FVector2d UVCoord) { return SourceImage.Image.BilinearSampleUV<float>(UVCoord, FVector4f(0, 0, 0, 1)); }
46       Вызывает Baker.Bake()
48       Объявляет — FTextureImage ResultImage;
49       Записывает в ResultImage.Image значение MoveTemp(*Baker.TakeResult())
51       Вызывает SetOutput(OutParamTextureImage(), MakeMovableData<FTextureImage>(MoveTemp(ResultImage)) )
53       Вызывает EvaluationInfo->CountCompute(this)
55     Вызывает DatasOut.SetData(OutParamTextureImage(), GetOutput(OutParamTextureImage()))
```

<a id="sym-249926"></a>

## FBakeMeshTextureImageNode::Evaluate::__anon2ba705790102

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/MeshBakingNodes/BakeMeshTextureImageNode.cpp, строка 43 · function

```
FBakeMeshTextureImageNode::Evaluate::__anon2ba705790102(FVector2d UVCoord)
```

Лямбда AST · строки 43–45

```
43 Захват лямбды — [&]
44 Возвращает SourceImage.Image.BilinearSampleUV<float>(UVCoord, FVector4f(0, 0, 0, 1))
```

<a id="sym-249927"></a>

## UE::GeometryFlow::FMeshProcessingNodeRegistration::RegisterNodes

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/MeshProcessingNodeRegistration.cpp, строка 53 · function

```
void UE::GeometryFlow::FMeshProcessingNodeRegistration::RegisterNodes()
```

AST с фрагментами · строки 53–142

```
56 Объявляет — FString CategoryName("Data Types");
58 Вызывает GEOMETRYFLOW_REGISTER_BASIC_TYPES_NODE(CollisionGeometry)
59 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(CollisionGeometryTransfer)
61 Вызывает GEOMETRYFLOW_REGISTER_BASIC_TYPES_NODE(DynamicMesh)
62 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(DynamicMeshTransfer)
64 Вызывает GEOMETRYFLOW_REGISTER_BASIC_TYPES_NODE(IndexSets)
66 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(MakeMeshBakingCache)
67 Вызывает GEOMETRYFLOW_REGISTER_SETTINGS_NODE_TYPE(MeshMakeBakingCache)
69 Вызывает GEOMETRYFLOW_REGISTER_BASIC_TYPES_NODE(NormalMapImage)
70 Вызывает GEOMETRYFLOW_REGISTER_BASIC_TYPES_NODE(WeightMap)
72 Вызывает GEOMETRYFLOW_REGISTER_BASIC_TYPES_NODE(TextureImage)
73 Вызывает GEOMETRYFLOW_REGISTER_BASIC_TYPES_NODE(MaterialIDToTextureMap)
77 Записывает в CategoryName значение FString("Baking")
78 Вызывает GEOMETRYFLOW_REGISTER_NODE_AND_SETTINGS_NODE(BakeMeshMultiTexture)
79 Вызывает GEOMETRYFLOW_REGISTER_NODE_AND_SETTINGS_NODE(BakeMeshNormalMap)
80 Вызывает GEOMETRYFLOW_REGISTER_NODE_AND_SETTINGS_NODE(BakeMeshTextureImage)
84 Записывает в CategoryName значение FString("Decomposition")
85 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(MakeTriangleSetsFromMesh)
86 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(MakeTriangleSetsFromGroups)
87 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(MakeTriangleSetsFromConnectedComponents)
88 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(MakeTriangleSetsFromWeightMap)
92 Записывает в CategoryName значение FString("Processing")
93 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(CompactMesh)
94 Вызывает GEOMETRYFLOW_REGISTER_NODE_AND_SETTINGS_NODE(GenerateConvexHullMesh)
95 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(MeshDeleteTriangles)
97 Вызывает GEOMETRYFLOW_REGISTER_NODE_AND_SETTINGS_NODE(MeshMakeCleanGeometry)
98 Вызывает GEOMETRYFLOW_REGISTER_NODE_AND_SETTINGS_NODE(MeshNormalFlow)
100 Вызывает GEOMETRYFLOW_REGISTER_SETTINGS_NODE_TYPE(Normals)
101 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(ComputeMeshNormals)
102 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(ComputeMeshPerVertexOverlayNormals)
103 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(ComputeMeshPerVertexNormals)
105 Вызывает GEOMETRYFLOW_REGISTER_NODE_AND_SETTINGS_NODE(MeshRecalculateUVs)
106 Вызывает GEOMETRYFLOW_REGISTER_NODE_AND_SETTINGS_NODE(MeshRepackUVs)
108 Вызывает GEOMETRYFLOW_REGISTER_SETTINGS_NODE_TYPE(Simplify)
109 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(SimplifyMesh)
111 Вызывает GEOMETRYFLOW_REGISTER_SETTINGS_NODE_TYPE(Solidify)
112 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(SolidifyMesh)
114 Вызывает GEOMETRYFLOW_REGISTER_SETTINGS_NODE_TYPE(Tangents)
115 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(ComputeMeshTangents)
116 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(MeshTangentsTransfer)
118 Вызывает GEOMETRYFLOW_REGISTER_SETTINGS_NODE_TYPE(Thicken)
119 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(MeshThicken)
122 Вызывает GEOMETRYFLOW_REGISTER_SETTINGS_NODE_TYPE(VoxOffset)
123 Вызывает GEOMETRYFLOW_REGISTER_SETTINGS_NODE_TYPE(VoxClosure)
124 Вызывает GEOMETRYFLOW_REGISTER_SETTINGS_NODE_TYPE(VoxOpening)
126 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(VoxDilateMesh)
127 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(VoxClosureMesh)
128 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(VoxOpeningMesh)
130 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(TransferMeshMaterialIDs)
135 Записывает в CategoryName значение FString("Physics")
136 Вызывает GEOMETRYFLOW_REGISTER_NODE_AND_SETTINGS_NODE(GenerateSimpleCollision)
139 Записывает в CategoryName значение FString("Basic Types")
140 Операция — typedef TSwitchNode<FDynamicMesh3, 4, (int)EMeshProcessingDataTypes::DynamicMesh> FMeshGeneratorSwitchNode;
141 Вызывает GEOMETRYFLOW_REGISTER_NODE_TYPE(MeshGeneratorSwitch)
```

<a id="sym-249928"></a>

## FGenerateConvexHullMeshNode::MakeConvexHullMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/MeshProcessingNodes/GenerateConvexHullMeshNode.cpp, строка 11 · function

```
EGeometryFlowResult FGenerateConvexHullMeshNode::MakeConvexHullMesh(const FDynamicMesh3 & MeshIn,const FGenerateConvexHullMeshSettings & Settings,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 11–38

```
16 Объявляет — FMeshConvexHull Hull(&MeshIn);
18 Если (Settings.bPrefilterVertices)
20   Вызывает FMeshConvexHull::GridSample(MeshIn, Settings.PrefilterGridResolution, Hull.VertexSet)
23 Записывает в Hull.bPostSimplify значение false
25 Если (Hull.Compute(EvaluationInfo->Progress))
27   Записывает в MeshOut значение MoveTemp(Hull.ConvexHull)
30 Если (EvaluationInfo->Progress->Cancelled())
32   Возвращает EGeometryFlowResult::OperationCancelled
37 Возвращает EGeometryFlowResult::Ok
```

<a id="sym-249929"></a>

## FMeshMakeCleanGeometryNode::ProcessMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/MeshProcessingNodes/MeshMakeCleanGeometryNode.cpp, строка 16 · function

```
void FMeshMakeCleanGeometryNode::ProcessMesh(const FNamedDataMap & DatasIn,const FMeshMakeCleanGeometrySettings & SettingsIn,const FDynamicMesh3 & MeshIn,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 16–25

```
23 Записывает в MeshOut значение MeshIn
24 Вызывает ApplyMakeCleanGeometry(MeshOut, SettingsIn)
```

<a id="sym-249930"></a>

## FMeshMakeCleanGeometryNode::ProcessMeshInPlace

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/MeshProcessingNodes/MeshMakeCleanGeometryNode.cpp, строка 28 · function

```
void FMeshMakeCleanGeometryNode::ProcessMeshInPlace(const FNamedDataMap & DatasIn,const FMeshMakeCleanGeometrySettings & Settings,FDynamicMesh3 & MeshInOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

Передаёт управление ApplyMakeCleanGeometry с аргументами MeshInOut, Settings. Сам вызов записан как отдельная инструкция.

AST · строки 28–35

```
34 Вызывает ApplyMakeCleanGeometry(MeshInOut, Settings)
```

<a id="sym-249931"></a>

## EstimateHoleFillArea

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/MeshProcessingNodes/MeshMakeCleanGeometryNode.cpp, строка 38 · function

```
double EstimateHoleFillArea(const FDynamicMesh3 & Mesh,const FEdgeLoop & Loop)
```

AST · строки 38–54

```
40 Объявляет — FVector3d Centroid = FVector3d::Zero();
41 Перебор — for (int32 vid : Loop.Vertices)
43   Обновляет Centroid операцией += с Mesh.GetVertex(vid)
45 Обновляет Centroid операцией /= с (double)Loop.Vertices.Num()
47 Объявляет — double AreaSum = 0;
48 Перебор — for (int32 eid : Loop.Edges)
50   Объявляет — FIndex2i EdgeV = Mesh.GetEdgeV(eid);
51   Обновляет AreaSum операцией += с VectorUtil::Area(Mesh.GetVertex(EdgeV.A), Mesh.GetVertex(EdgeV.B), Centroid)
53 Возвращает AreaSum
```

<a id="sym-249932"></a>

## FMeshMakeCleanGeometryNode::ApplyMakeCleanGeometry

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/MeshProcessingNodes/MeshMakeCleanGeometryNode.cpp, строка 57 · function

```
void FMeshMakeCleanGeometryNode::ApplyMakeCleanGeometry(FDynamicMesh3 & Mesh,const FMeshMakeCleanGeometrySettings & Settings)
```

AST · строки 57–144

```
59 Если (Mesh.HasAttributes())
61   Если (Settings.bDiscardAllAttributes)
63     Вызывает Mesh.DiscardAttributes()
65   Иначе
67     Если (Settings.bClearUVs)
69       Вызывает Mesh.Attributes()->SetNumUVLayers(0)
71     Если (Settings.bClearVertexColors)
73       Вызывает Mesh.Attributes()->DisablePrimaryColors()
75     Если (Settings.bClearTangents && Mesh.Attributes()->NumNormalLayers() > 1)
77       Вызывает Mesh.Attributes()->DisableTangents()
79     Если (Settings.bClearNormals)
81       Вызывает Mesh.Attributes()->SetNumNormalLayers(0)
83     Если (Settings.bClearMaterialIDs)
85       Вызывает Mesh.Attributes()->DisableMaterialID()
90 Если (Settings.FillHolesEdgeCountThresh > 0 || Settings.FillHolesEstimatedAreaFraction > 0.0)
92   Объявляет — double MeshArea = 0.0;
93   Если (Settings.FillHolesEstimatedAreaFraction > 0.0)
95     Объявляет — FVector2d VolArea = TMeshQueries<FDynamicMesh3>::GetVolumeArea(Mesh);
96     Записывает в MeshArea значение VolArea.Y
99   Объявляет — FMeshBoundaryLoops BoundaryLoops(&Mesh);
100   Объявляет — int32 InitialHoleCount = BoundaryLoops.Loops.Num();
102   Перебор — for (FEdgeLoop& Loop : BoundaryLoops.Loops)
104     Если (Mesh.IsBoundaryEdge(Loop.Edges[0]))
106       Объявляет — bool bFill = (Loop.Edges.Num() < Settings.FillHolesEdgeCountThresh);
107       Если (bFill == false && Settings.FillHolesEstimatedAreaFraction)
109         Объявляет — double HoleAreaEst = EstimateHoleFillArea(Mesh, Loop);
110         Записывает в bFill значение ((HoleAreaEst / MeshArea) < Settings.FillHolesEstimatedAreaFraction)
113       Если (bFill)
115         Объявляет — FSimpleHoleFiller Filler(&Mesh, Loop);
116         Вызывает Filler.Fill()
124 Если (Settings.bOutputMeshVertexNormals)
126   Вызывает FMeshNormals::QuickComputeVertexNormals(Mesh, false)
128 Иначе
130   Вызывает Mesh.DiscardVertexNormals()
133 Если (Settings.bOutputOverlayVertexNormals)
135   Если (Mesh.HasAttributes())
137     Если (Mesh.Attributes()->NumNormalLayers() < 1)
139       Вызывает Mesh.Attributes()->SetNumNormalLayers(1)
141     Вызывает FMeshNormals::InitializeOverlayToPerVertexNormals(Mesh.Attributes()->PrimaryNormals(), Settings.bOutputMeshVertexNormals)
```

<a id="sym-249933"></a>

## __anond00352640111::CalculateTargetEdgeLength

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/MeshProcessingNodes/MeshNormalFlowNode.cpp, строка 15 · function

```
double __anond00352640111::CalculateTargetEdgeLength(const FDynamicMesh3 & Mesh,int TargetTriCount)
```

AST · строки 15–26

```
17 Объявляет — double InitialMeshArea = 0;
18 Перебор — for (int TriangleIndex : Mesh.TriangleIndicesItr())
20   Обновляет InitialMeshArea операцией += с Mesh.GetTriArea(TriangleIndex)
23 Объявляет — double TargetTriArea = InitialMeshArea / (double)TargetTriCount;
24 Объявляет — double EdgeLen = TriangleUtil::EquilateralEdgeLengthForArea(TargetTriArea);
25 Возвращает (double)FMath::RoundToInt(EdgeLen * 100.0) / 100.0
```

<a id="sym-249934"></a>

## FMeshNormalFlowNode::CheckAdditionalInputs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/MeshProcessingNodes/MeshNormalFlowNode.cpp, строка 29 · function

```
void FMeshNormalFlowNode::CheckAdditionalInputs(const FNamedDataMap & DatasIn,bool & bRecomputeRequired,bool & bAllInputsValid)
```

AST · строки 29–32

```
31 Вызывает FindAndUpdateInputForEvaluate(InParamTargetMesh(), DatasIn, bRecomputeRequired, bAllInputsValid)
```

<a id="sym-249935"></a>

## FMeshNormalFlowNode::DoNormalFlow

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/MeshProcessingNodes/MeshNormalFlowNode.cpp, строка 35 · function

```
void FMeshNormalFlowNode::DoNormalFlow(const FMeshNormalFlowSettings & SettingsIn,const FDynamicMesh3 & ProjectionTargetMesh,bool bAttributesHaveBeenDiscarded,FDynamicMesh3 & EditMesh)
```

AST · строки 35–95

```
40 Объявляет — FNormalFlowRemesher Remesher(&EditMesh);
42 Записывает в Remesher.MaxRemeshIterations значение SettingsIn.MaxRemeshIterations
43 Записывает в Remesher.NumExtraProjectionIterations значение SettingsIn.NumExtraProjectionIterations
45 Записывает в Remesher.bEnableSplits значение SettingsIn.bSplits
46 Записывает в Remesher.bEnableFlips значение SettingsIn.bFlips
47 Записывает в Remesher.bEnableCollapses значение SettingsIn.bCollapses
49 Объявляет — double TargetEdgeLength = CalculateTargetEdgeLength(EditMesh, SettingsIn.TargetCount);
50 Вызывает Remesher.SetTargetEdgeLength(TargetEdgeLength)
52 Записывает в Remesher.bEnableSmoothing значение (SettingsIn.SmoothingStrength > 0.0f)
53 Записывает в Remesher.SmoothSpeedT значение SettingsIn.SmoothingStrength
54 Записывает в Remesher.SmoothType значение FromUEnum(SettingsIn.SmoothingType)
56 Если (!SettingsIn.bDiscardAttributes)
58   Записывает в Remesher.FlipMetric значение (SettingsIn.SmoothingType == ToUEnum(FRemesher::ESmoothTypes::Uniform)) ? FRemesher::EFlipMetric::OptimalValence : FRemesher::EFlipMetric::MinEdgeLength
62 Записывает в Remesher.bPreventNormalFlips значение SettingsIn.bPreventNormalFlips
63 Записывает в Remesher.DEBUG_CHECK_LEVEL значение 0
65 Объявляет — FMeshConstraints Constraints;
66 Вызывает FMeshConstraintsUtil::ConstrainAllBoundariesAndSeams(Constraints, EditMesh, FromUEnum(SettingsIn.MeshBoundaryConstraints), FromUEnum(SettingsIn.GroupBorderConstraints), FromUEnum(SettingsIn.MaterialBorderConstraints), true, !SettingsIn.bPreserveSharpEdges)
72 Вызывает Remesher.SetExternalConstraints(MoveTemp(Constraints))
75 Объявляет — FDynamicMeshAABBTree3 ProjectionTargetSpatial(&ProjectionTargetMesh, true);
76 Объявляет — FMeshProjectionTarget ProjTarget(&ProjectionTargetMesh, &ProjectionTargetSpatial);
77 Вызывает Remesher.SetProjectionTarget(&ProjTarget)
79 Если (SettingsIn.bDiscardAttributes && !bAttributesHaveBeenDiscarded)
81   Вызывает EditMesh.DiscardAttributes()
85 Вызывает Remesher.BasicRemeshPass()
87 Если (!EditMesh.HasAttributes())
89   Вызывает FMeshNormals::QuickComputeVertexNormals(EditMesh)
91 Иначе
93   Вызывает FMeshNormals::QuickRecomputeOverlayNormals(EditMesh)
```

<a id="sym-249936"></a>

## FMeshNormalFlowNode::ProcessMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/MeshProcessingNodes/MeshNormalFlowNode.cpp, строка 97 · function

```
void FMeshNormalFlowNode::ProcessMesh(const FNamedDataMap & DatasIn,const FMeshNormalFlowSettings & SettingsIn,const FDynamicMesh3 & MeshIn,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 97–112

```
104 Объявляет — TSafeSharedPtr<IData> ProjectionTargetMeshArg = DatasIn.FindData(InParamTargetMesh());
105 Объявляет — FDynamicMesh3 ProjectionTargetMesh;
106 Вызывает ProjectionTargetMeshArg->GetDataCopy<FDynamicMesh3>(ProjectionTargetMesh, (int)EMeshProcessingDataTypes::DynamicMesh)
108 Объявляет — bool bDiscardAttributesImmediately = SettingsIn.bDiscardAttributes && !SettingsIn.bPreserveSharpEdges;
109 Вызывает MeshOut.Copy(MeshIn, true, true, true, !bDiscardAttributesImmediately)
111 Вызывает DoNormalFlow(SettingsIn, ProjectionTargetMesh, bDiscardAttributesImmediately, MeshOut)
```

<a id="sym-249937"></a>

## FMeshNormalFlowNode::ProcessMeshInPlace

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/MeshProcessingNodes/MeshNormalFlowNode.cpp, строка 115 · function

```
void FMeshNormalFlowNode::ProcessMeshInPlace(const FNamedDataMap & DatasIn,const FMeshNormalFlowSettings & SettingsIn,FDynamicMesh3 & MeshInOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 115–128

```
122 Объявляет — TSafeSharedPtr<IData> ProjectionTargetMeshArg = DatasIn.FindData(InParamTargetMesh());
123 Объявляет — FDynamicMesh3 ProjectionTargetMesh;
124 Вызывает ProjectionTargetMeshArg->GetDataCopy<FDynamicMesh3>(ProjectionTargetMesh, (int)EMeshProcessingDataTypes::DynamicMesh)
126 Объявляет — constexpr bool bAttributesHaveBeenDiscarded = false;
127 Вызывает DoNormalFlow(SettingsIn, ProjectionTargetMesh, bAttributesHaveBeenDiscarded, MeshInOut)
```

<a id="sym-249938"></a>

## FMeshRecalculateUVsNode::RecalculateUVsOnMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/MeshProcessingNodes/MeshRecalculateUVsNode.cpp, строка 15 · function

```
void FMeshRecalculateUVsNode::RecalculateUVsOnMesh(FDynamicMesh3 & EditMesh,const FMeshRecalculateUVsSettings & Settings)
```

AST · строки 15–59

```
17 Объявляет — FDynamicMeshUVEditor UVEditor(&EditMesh, Settings.UVLayer, true);
18 Объявляет — FDynamicMeshUVOverlay* UVOverlay = UVEditor.GetOverlay();
20 Объявляет — FMeshConnectedComponents UVComponents(&EditMesh);
21 Вызывает UVComponents.FindConnectedTriangles([&](int32 Triangle0, int32 Triangle1) { return UVOverlay->AreTrianglesConnected(Triangle0, Triangle1); })
25 Цикл — for (int32 k = 0; k < UVComponents.Num(); ++k)
27   Объявляет — FMeshConnectedComponents::FComponent& Component = UVComponents.GetComponent(k);
28   Если (!ensure(Component.Indices.Num() > 0))
30     Переходит к следующей итерации — continue;
33   Объявляет — FUVEditResult EditResult;
35   Объявляет — ERecalculateUVsUnwrapType UseUnwrapType = FromUEnum(Settings.UnwrapType);
36   Если (UseUnwrapType == ERecalculateUVsUnwrapType::Auto)
38     Записывает в UseUnwrapType значение ERecalculateUVsUnwrapType::Conformal
41   Объявляет — bool bComplete = false;
42   Если (UseUnwrapType == ERecalculateUVsUnwrapType::Conformal)
44     Записывает в bComplete значение UVEditor.SetTriangleUVsFromFreeBoundaryConformal(Component.Indices, &EditResult)
48   Если (!bComplete)
50     Записывает в EditResult значение FUVEditResult()
51     Если (UVEditor.SetTriangleUVsFromExpMap(Component.Indices) == false)
54       Вызывает UVEditor.SetTriangleUVsFromProjection(Component.Indices, FFrame3d())
```

<a id="sym-249939"></a>

## FMeshRecalculateUVsNode::RecalculateUVsOnMesh::__anon7779a0660102

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/MeshProcessingNodes/MeshRecalculateUVsNode.cpp, строка 21 · function

```
FMeshRecalculateUVsNode::RecalculateUVsOnMesh::__anon7779a0660102(int32 Triangle0, int32 Triangle1)
```

Лямбда AST · строки 21–23

```
21 Захват лямбды — [&]
22 Возвращает UVOverlay->AreTrianglesConnected(Triangle0, Triangle1)
```

<a id="sym-249940"></a>

## FMeshRepackUVsNode::RepackUVsForMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/MeshProcessingNodes/MeshRepackUVsNode.cpp, строка 13 · function

```
void FMeshRepackUVsNode::RepackUVsForMesh(FDynamicMesh3 & EditMesh,const FMeshRepackUVsSettings & Settings)
```

AST · строки 13–50

```
15 Если ( !(EditMesh.HasAttributes() && EditMesh.Attributes()->GetUVLayer(Settings.UVLayer)) )
17   Завершает вызов без значения
20 Если (EditMesh.TriangleCount() == 0)
22   Завершает вызов без значения
25 Объявляет — FDynamicMeshUVOverlay* UVLayer = EditMesh.Attributes()->GetUVLayer(Settings.UVLayer);
27 Вызывает UVLayer->SplitBowties()
29 Объявляет — FDynamicMeshUVPacker Packer(UVLayer);
30 Записывает в Packer.TextureResolution значение Settings.TextureResolution
31 Записывает в Packer.GutterSize значение Settings.GutterSize
32 Записывает в Packer.bAllowFlips значение Settings.bAllowFlips
34 Объявляет — bool bOK = Packer.StandardPack();
35 Если (!ensure(bOK))
35   Завершает вызов без значения
38 Если (Settings.UVScale != FVector2f::One() || Settings.UVTranslation != FVector2f::Zero())
40   Перебор — for (int ElementID : UVLayer->ElementIndicesItr())
42     Объявляет — FVector2f UV = UVLayer->GetElement(ElementID);
43     Обновляет UV.X операцией *= с Settings.UVScale.X
44     Обновляет UV.Y операцией *= с Settings.UVScale.Y
45     Обновляет UV операцией += с Settings.UVTranslation
46     Вызывает UVLayer->SetElement(ElementID, UV)
```

<a id="sym-249941"></a>

## FMeshThickenNode::ProcessMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/MeshProcessingNodes/MeshThickenNode.cpp, строка 11 · function

```
void FMeshThickenNode::ProcessMesh(const FNamedDataMap & DatasIn,const FMeshThickenSettings & SettingsIn,const FDynamicMesh3 & MeshIn,FDynamicMesh3 & MeshOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 11–24

```
18 Объявляет — TSafeSharedPtr<IData> WeightMapMeshArg = DatasIn.FindData(InParamWeightMap());
19 Объявляет — FWeightMap WeightMap;
20 Вызывает WeightMapMeshArg->GetDataCopy<FWeightMap>(WeightMap, (int)EMeshProcessingDataTypes::WeightMap)
22 Записывает в MeshOut значение MeshIn
23 Вызывает ApplyThicken(MeshOut, SettingsIn, WeightMap.Weights)
```

<a id="sym-249942"></a>

## FMeshThickenNode::ProcessMeshInPlace

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/MeshProcessingNodes/MeshThickenNode.cpp, строка 27 · function

```
void FMeshThickenNode::ProcessMeshInPlace(const FNamedDataMap & DatasIn,const FMeshThickenSettings & Settings,FDynamicMesh3 & MeshInOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 27–38

```
33 Объявляет — TSafeSharedPtr<IData> WeightMapMeshArg = DatasIn.FindData(InParamWeightMap());
34 Объявляет — FWeightMap WeightMap;
35 Вызывает WeightMapMeshArg->GetDataCopy<FWeightMap>(WeightMap, (int)EMeshProcessingDataTypes::WeightMap)
37 Вызывает ApplyThicken(MeshInOut, Settings, WeightMap.Weights)
```

<a id="sym-249943"></a>

## FMeshThickenNode::ApplyThicken

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/MeshProcessingNodes/MeshThickenNode.cpp, строка 41 · function

```
void FMeshThickenNode::ApplyThicken(FDynamicMesh3 & Mesh,const FMeshThickenSettings & Settings,const TArray<float> & VertexWeights)
```

AST · строки 41–53

```
43 Если (VertexWeights.Num() == 0)
45   Завершает вызов без значения
49 Объявляет — FMeshNormals Normals(&Mesh);
50 Вызывает Normals.ComputeVertexNormals()
52 Вызывает FDisplaceMesh::DisplaceMeshWithVertexWeights(Mesh, Normals, VertexWeights, Settings.ThickenAmount)
```

<a id="sym-249944"></a>

## GenerateSimpleCollisionNodeHelpers::SetIntersection

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/PhysicsNodes/GenerateSimpleCollisionNode.cpp, строка 18 · function

```
TArray<int> GenerateSimpleCollisionNodeHelpers::SetIntersection(const TArray<int> & A,const TArray<int> & B)
```

AST · строки 18–23

```
20 Объявляет — TSet<int> SA(A);
21 Объявляет — TSet<int> SB(B);
22 Возвращает SA.Intersect(SB).Array()
```

<a id="sym-249945"></a>

## GenerateSimpleCollisionNodeHelpers::GenerateConvexHulls

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/PhysicsNodes/GenerateSimpleCollisionNode.cpp, строка 25 · function

```
void GenerateSimpleCollisionNodeHelpers::GenerateConvexHulls(const FDynamicMesh3 & Mesh,const FIndexSets & IndexData,const FGenerateSimpleCollisionSettings & Settings,FCollisionGeometry & Result,FProgressCancel * Progress)
```

AST · строки 25–96

```
31 Объявляет — int32 NumShapes = IndexData.IndexSets.Num();
32 Объявляет — TArray<FConvexShape3d> Convexes;
33 Объявляет — TArray<bool> ConvexOk;
35 Если (NumShapes == 0)
38   Вызывает Convexes.SetNum(1)
39   Вызывает ConvexOk.SetNum(1)
40   Записывает в ConvexOk[0] значение false
41   Объявляет — FMeshConvexHull Hull(&Mesh);
43   Если (Settings.ConvexHullSettings.bPrefilterVertices)
45     Вызывает FMeshConvexHull::GridSample(Mesh, Settings.ConvexHullSettings.PrefilterGridResolution, Hull.VertexSet)
48   Записывает в Hull.bPostSimplify значение Settings.ConvexHullSettings.SimplifyToTriangleCount > 0
49   Записывает в Hull.SimplifyOptions.MaxTargetFaceCount значение Settings.ConvexHullSettings.SimplifyToTriangleCount
50   Записывает в Hull.SimplifyOptions.GeometricToleranceAfterTarget значение Settings.ConvexHullSettings.GeometricToleranceAfterTarget
51   Если (Hull.Compute(Progress))
53     Объявляет — FConvexShape3d NewConvex;
54     Записывает в NewConvex.Mesh значение MoveTemp(Hull.ConvexHull)
55     Записывает в Convexes[0] значение MoveTemp(NewConvex)
56     Записывает в ConvexOk[0] значение true
59 Иначе
62   Вызывает Convexes.SetNum(NumShapes)
63   Вызывает ConvexOk.SetNum(NumShapes)
64   Вызывает ParallelFor(NumShapes, [&](int32 k) { ConvexOk[k] = false; FMeshConvexHull Hull(&Mesh); if (Settings.ConvexHullSettings.bPrefilterVertices) { TArray<int> SampledVertices; FMeshConvexHull::GridSample(Mesh, Settings.ConvexHullSettings.PrefilterGridResolution, SampledVertices); TArray<int> IndexSetVertices; UE::Geometry::TriangleToVertexIDs(&Mesh, IndexData.IndexSets[k], IndexSetVertices); Hull.VertexSet = SetIntersection(SampledVertices, IndexSetVertices); } else { UE::Geometry::TriangleToVertexIDs(&Mesh, IndexData.IndexSets[k], Hull.VertexSet); } Hull.bPostSimplify = Settings.ConvexHullSettings.SimplifyToTriangleCount > 0; Hull.SimplifyOptions.MaxTargetFaceCount = Settings.ConvexHullSettings.SimplifyToTriangleCount; Hull.SimplifyOptions.GeometricToleranceAfterTarget = Settings.ConvexHullSettings.GeometricToleranceAfterTarget; if (Hull.Compute(Progress)) { FConvexShape3d NewConvex; NewConvex.Mesh = MoveTemp(Hull.ConvexHull); Convexes[k] = MoveTemp(NewConvex); ConvexOk[k] = true; } })
95 Записывает в Result.Geometry.Convexes значение MoveTemp(Convexes)
```

<a id="sym-249946"></a>

## GenerateSimpleCollisionNodeHelpers::GenerateConvexHulls::__anon67786fb00102

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/PhysicsNodes/GenerateSimpleCollisionNode.cpp, строка 65 · function

```
GenerateSimpleCollisionNodeHelpers::GenerateConvexHulls::__anon67786fb00102(int32 k)
```

Лямбда AST · строки 65–92

```
64 Захват лямбды — [&]
66 Записывает в ConvexOk[k] значение false
67 Объявляет — FMeshConvexHull Hull(&Mesh);
69 Если (Settings.ConvexHullSettings.bPrefilterVertices)
71   Объявляет — TArray<int> SampledVertices;
72   Вызывает FMeshConvexHull::GridSample(Mesh, Settings.ConvexHullSettings.PrefilterGridResolution, SampledVertices)
73   Объявляет — TArray<int> IndexSetVertices;
74   Вызывает UE::Geometry::TriangleToVertexIDs(&Mesh, IndexData.IndexSets[k], IndexSetVertices)
75   Записывает в Hull.VertexSet значение SetIntersection(SampledVertices, IndexSetVertices)
77 Иначе
79   Вызывает UE::Geometry::TriangleToVertexIDs(&Mesh, IndexData.IndexSets[k], Hull.VertexSet)
82 Записывает в Hull.bPostSimplify значение Settings.ConvexHullSettings.SimplifyToTriangleCount > 0
83 Записывает в Hull.SimplifyOptions.MaxTargetFaceCount значение Settings.ConvexHullSettings.SimplifyToTriangleCount
84 Записывает в Hull.SimplifyOptions.GeometricToleranceAfterTarget значение Settings.ConvexHullSettings.GeometricToleranceAfterTarget
85 Если (Hull.Compute(Progress))
87   Объявляет — FConvexShape3d NewConvex;
88   Записывает в NewConvex.Mesh значение MoveTemp(Hull.ConvexHull)
89   Записывает в Convexes[k] значение MoveTemp(NewConvex)
90   Записывает в ConvexOk[k] значение true
```

<a id="sym-249947"></a>

## GenerateSimpleCollisionNodeHelpers::GenerateSubMeshes

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/PhysicsNodes/GenerateSimpleCollisionNode.cpp, строка 98 · function

```
void GenerateSimpleCollisionNodeHelpers::GenerateSubMeshes(const FDynamicMesh3 & Mesh,const FIndexSets & TriangleIndexSets,TArray<FDynamicMesh3> & OutSubMeshes)
```

AST · строки 98–112

```
100 Если (TriangleIndexSets.IndexSets.Num() == 0)
102   Вызывает OutSubMeshes.Add(Mesh)
104 Иначе
106   Перебор — for (const TArray<int32>& Set : TriangleIndexSets.IndexSets)
108     Объявляет — FDynamicSubmesh3 Sub(&Mesh, Set);
109     Вызывает OutSubMeshes.Add(Sub.GetSubmesh())
```

<a id="sym-249948"></a>

## GenerateSimpleCollisionNodeHelpers::FromUEnum

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/PhysicsNodes/GenerateSimpleCollisionNode.cpp, строка 114 · function

```
FMeshSimpleShapeApproximation::EProjectedHullAxisMode GenerateSimpleCollisionNodeHelpers::FromUEnum(const EGeometryFlow_ProjectedHullAxisMode & Value)
```

AST · строки 114–114

```
114 Возвращает static_cast<FMeshSimpleShapeApproximation::EProjectedHullAxisMode>(Value)
```

<a id="sym-249949"></a>

## FGenerateSimpleCollisionNode::EvaluateInternal

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/PhysicsNodes/GenerateSimpleCollisionNode.cpp, строка 118 · function

```
EGeometryFlowResult FGenerateSimpleCollisionNode::EvaluateInternal(const FDynamicMesh3 & Mesh,const FIndexSets & IndexData,const FGenerateSimpleCollisionSettings & Settings,TUniquePtr<FEvaluationInfo> & EvaluationInfo,FCollisionGeometry & OutCollisionGeometry)
```

AST · строки 118–194

```
124 Объявляет — FMeshSimpleShapeApproximation ShapeApproximator;
127 Записывает в ShapeApproximator.bDetectSpheres значение false
128 Записывает в ShapeApproximator.bDetectBoxes значение false
129 Записывает в ShapeApproximator.bDetectCapsules значение false
130 Записывает в ShapeApproximator.bDetectConvexes значение false
132 Объявляет — TArray<FDynamicMesh3> SubMeshes;
133 Вызывает GenerateSimpleCollisionNodeHelpers::GenerateSubMeshes(Mesh, IndexData, SubMeshes)
135 Если (EvaluationInfo && EvaluationInfo->Progress && EvaluationInfo->Progress->Cancelled())
137   Возвращает EGeometryFlowResult::OperationCancelled
140 Объявляет — TArray<const FDynamicMesh3*> SubMeshPointers;
141 Перебор — for (FDynamicMesh3& SubMesh : SubMeshes)
143   Вызывает SubMeshPointers.Add(&SubMesh)
145 Вызывает ShapeApproximator.InitializeSourceMeshes(SubMeshPointers)
147 Если (EvaluationInfo && EvaluationInfo->Progress && EvaluationInfo->Progress->Cancelled())
149   Возвращает EGeometryFlowResult::OperationCancelled
152 Объявляет — FProgressCancel* Progress = EvaluationInfo ? EvaluationInfo->Progress : nullptr;
154 Выбор ветви — switch (Settings.Type)
156   Ветка EGeometryFlow_SimpleCollisionGeometryType::AlignedBoxes
157     Записывает в ShapeApproximator.bDetectBoxes значение true
158     Вызывает ShapeApproximator.Generate_AlignedBoxes(OutCollisionGeometry.Geometry)
159     Выходит из ближайшего цикла или switch — break;
160   Ветка EGeometryFlow_SimpleCollisionGeometryType::OrientedBoxes
161     Записывает в ShapeApproximator.bDetectBoxes значение true
162     Вызывает ShapeApproximator.Generate_OrientedBoxes(OutCollisionGeometry.Geometry, Progress)
163     Выходит из ближайшего цикла или switch — break;
164   Ветка EGeometryFlow_SimpleCollisionGeometryType::MinimalSpheres
165     Записывает в ShapeApproximator.bDetectSpheres значение true
166     Вызывает ShapeApproximator.Generate_MinimalSpheres(OutCollisionGeometry.Geometry)
167     Выходит из ближайшего цикла или switch — break;
168   Ветка EGeometryFlow_SimpleCollisionGeometryType::Capsules
169     Записывает в ShapeApproximator.bDetectCapsules значение true
170     Вызывает ShapeApproximator.Generate_Capsules(OutCollisionGeometry.Geometry)
171     Выходит из ближайшего цикла или switch — break;
172   Ветка EGeometryFlow_SimpleCollisionGeometryType::ConvexHulls
173     Вызывает GenerateSimpleCollisionNodeHelpers::GenerateConvexHulls(Mesh, IndexData, Settings, OutCollisionGeometry, Progress)
174     Выходит из ближайшего цикла или switch — break;
175   Ветка EGeometryFlow_SimpleCollisionGeometryType::SweptHulls
176     Записывает в ShapeApproximator.bDetectConvexes значение true
177     Записывает в ShapeApproximator.bSimplifyHulls значение Settings.SweptHullSettings.bSimplifyPolygons
178     Записывает в ShapeApproximator.HullSimplifyTolerance значение Settings.SweptHullSettings.HullTolerance
179     Вызывает ShapeApproximator.Generate_ProjectedHulls(OutCollisionGeometry.Geometry, GenerateSimpleCollisionNodeHelpers::FromUEnum(Settings.SweptHullSettings.SweepAxis))
180     Выходит из ближайшего цикла или switch — break;
181   Ветка EGeometryFlow_SimpleCollisionGeometryType::MinVolume
182     Вызывает ShapeApproximator.Generate_MinVolume(OutCollisionGeometry.Geometry)
183     Выходит из ближайшего цикла или switch — break;
184   Ветка EGeometryFlow_SimpleCollisionGeometryType::None
185     Выходит из ближайшего цикла или switch — break;
188 Если (EvaluationInfo && EvaluationInfo->Progress && EvaluationInfo->Progress->Cancelled())
190   Возвращает EGeometryFlowResult::OperationCancelled
193 Возвращает EGeometryFlowResult::Ok
```

<a id="sym-249950"></a>

## FGenerateSimpleCollisionNode::Evaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Private/PhysicsNodes/GenerateSimpleCollisionNode.cpp, строка 197 · function

```
void FGenerateSimpleCollisionNode::Evaluate(const FNamedDataMap & DatasIn,FNamedDataMap & DatasOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 197–246

```
202 Если (ensure(DatasOut.Contains(OutParamGeometry())))
204   Объявляет — bool bAllInputsValid = true;
205   Объявляет — bool bRecomputeRequired = (IsOutputAvailable(OutParamGeometry()) == false);
207   Объявляет — TSafeSharedPtr<IData> MeshArg = FindAndUpdateInputForEvaluate(InParamMesh(), DatasIn, bRecomputeRequired, bAllInputsValid);
211   Объявляет — const FDynamicMesh3& Mesh = MeshArg->GetDataConstRef<FDynamicMesh3>((int)EMeshProcessingDataTypes::DynamicMesh);
213   Объявляет — TSafeSharedPtr<IData> TriSetsArg = FindAndUpdateInputForEvaluate(InParamIndexSets(), DatasIn, bRecomputeRequired, bAllInputsValid);
217   Объявляет — const FIndexSets& IndexData = TriSetsArg->GetDataConstRef<FIndexSets>((int)EMeshProcessingDataTypes::IndexSets);
219   Объявляет — TSafeSharedPtr<IData> SettingsArg = FindAndUpdateInputForEvaluate(InParamSettings(), DatasIn, bRecomputeRequired, bAllInputsValid);
222   Объявляет — FGenerateSimpleCollisionSettings Settings;
223   Вызывает SettingsArg->GetDataCopy(Settings, FGenerateSimpleCollisionSettings::DataTypeIdentifier)
225   Если (bAllInputsValid)
227     Если (bRecomputeRequired)
230       Вызывает ClearAllOutputs()
232       Объявляет — FCollisionGeometry CollisionGeometry;
233       Объявляет — EGeometryFlowResult Result = EvaluateInternal(Mesh, IndexData, Settings, EvaluationInfo, CollisionGeometry);
235       Если (Result == EGeometryFlowResult::OperationCancelled)
237         Завершает вызов без значения
240       Вызывает SetOutput(OutParamGeometry(), MakeMovableData<FCollisionGeometry>(MoveTemp(CollisionGeometry)))
243     Вызывает DatasOut.SetData(OutParamGeometry(), GetOutput(OutParamGeometry()))
```

<a id="sym-249951"></a>

## UE::GeometryFlow::FCollisionGeometry::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/DataTypes/CollisionGeometryData.h, строка 21 · prototype

```
UE::GeometryFlow::FCollisionGeometry::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(EMeshProcessingDataTypes::CollisionGeometry)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-249952"></a>

## UE::GeometryFlow::TSerializationMethod::Serialize

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/DataTypes/DynamicMeshData.h, строка 22 · function

```
void UE::GeometryFlow::TSerializationMethod::Serialize(FArchive & Ar,FDynamicMesh3 & Mesh)
```

AST · строки 22–22

```
22 Операция — Ar << Mesh
```

<a id="sym-249953"></a>

## UE::GeometryFlow::FIndexSets::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/DataTypes/IndexSetsData.h, строка 17 · prototype

```
UE::GeometryFlow::FIndexSets::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(EMeshProcessingDataTypes::IndexSets)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-249954"></a>

## UE::GeometryFlow::FIndexSets::AppendSet

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/DataTypes/IndexSetsData.h, строка 25 · function

```
void UE::GeometryFlow::FIndexSets::AppendSet()
```

AST · строки 25–29

```
27 Объявляет — TArray<int32> Values;
28 Вызывает IndexSets.Add(Values)
```

<a id="sym-249955"></a>

## UE::GeometryFlow::FIndexSets::AppendSet

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/DataTypes/IndexSetsData.h, строка 31 · function

```
void UE::GeometryFlow::FIndexSets::AppendSet(const TArray<int32> & SetValues)
```

Передаёт управление IndexSets.Add с аргументами SetValues. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает IndexSets.Add(SetValues)
```

<a id="sym-249956"></a>

## UE::GeometryFlow::FIndexSets::NumSets

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/DataTypes/IndexSetsData.h, строка 36 · function

```
int32 UE::GeometryFlow::FIndexSets::NumSets() const
```

Возвращает результат IndexSets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает IndexSets.Num()
```

<a id="sym-249957"></a>

## UE::GeometryFlow::FIndexSets::GetAllValues

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/DataTypes/IndexSetsData.h, строка 39 · function

```
void UE::GeometryFlow::FIndexSets::GetAllValues(ListType & ValuesOut) const
```

AST · строки 39–48

```
41 Перебор — for (const TArray<int32>& Set : IndexSets)
43   Перебор — for (int32 Value : Set)
45     Вызывает ValuesOut.Add(Value)
```

<a id="sym-249958"></a>

## UE::GeometryFlow::TSerializationMethod::Serialize

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/DataTypes/IndexSetsData.h, строка 53 · function

```
void UE::GeometryFlow::TSerializationMethod::Serialize(FArchive & Ar,FIndexSets & Data)
```

AST · строки 53–53

```
53 Операция — Ar << Data.IndexSets
```

<a id="sym-249959"></a>

## FMeshMakeBakingCacheSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/DataTypes/MeshImageBakingData.h, строка 23 · prototype

```
GENERATED_USTRUCT_BODY () FMeshMakeBakingCacheSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EMeshProcessingDataTypes::MakeBakingCacheSettings)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-249960"></a>

## UE::GeometryFlow::FMeshBakingCache::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/DataTypes/MeshImageBakingData.h, строка 49 · prototype

```
UE::GeometryFlow::FMeshBakingCache::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(EMeshProcessingDataTypes::BakingCache)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-249961"></a>

## UE::GeometryFlow::FMakeMeshBakingCacheNode::InParamDetailMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/DataTypes/MeshImageBakingData.h, строка 76 · function

```
const FString UE::GeometryFlow::FMakeMeshBakingCacheNode::InParamDetailMesh()
```

Возвращает результат TEXT с аргументами "DetailMesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает TEXT("DetailMesh")
```

<a id="sym-249962"></a>

## UE::GeometryFlow::FMakeMeshBakingCacheNode::InParamTargetMesh

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/DataTypes/MeshImageBakingData.h, строка 77 · function

```
const FString UE::GeometryFlow::FMakeMeshBakingCacheNode::InParamTargetMesh()
```

Возвращает результат TEXT с аргументами "TargetMesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает TEXT("TargetMesh")
```

<a id="sym-249963"></a>

## UE::GeometryFlow::FMakeMeshBakingCacheNode::InParamSettings

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/DataTypes/MeshImageBakingData.h, строка 78 · function

```
const FString UE::GeometryFlow::FMakeMeshBakingCacheNode::InParamSettings()
```

Возвращает результат TEXT с аргументами "Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает TEXT("Settings")
```

<a id="sym-249964"></a>

## UE::GeometryFlow::FMakeMeshBakingCacheNode::OutParamCache

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/DataTypes/MeshImageBakingData.h, строка 80 · function

```
const FString UE::GeometryFlow::FMakeMeshBakingCacheNode::OutParamCache()
```

Возвращает результат TEXT с аргументами "BakeCache". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает TEXT("BakeCache")
```

<a id="sym-249965"></a>

## UE::GeometryFlow::FMakeMeshBakingCacheNode::FMakeMeshBakingCacheNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/DataTypes/MeshImageBakingData.h, строка 83 · function

```
UE::GeometryFlow::FMakeMeshBakingCacheNode::FMakeMeshBakingCacheNode()
```

AST · строки 83–90

```
85 Вызывает AddInput(InParamDetailMesh(), MakeUnique<FDynamicMeshInput>())
86 Вызывает AddInput(InParamTargetMesh(), MakeUnique<FDynamicMeshInput>())
87 Вызывает AddInput(InParamSettings(), MakeUnique<TBasicNodeInput<FMeshMakeBakingCacheSettings, FMeshMakeBakingCacheSettings::DataTypeIdentifier>>())
89 Вызывает AddOutput(OutParamCache(), MakeUnique<TImmutableNodeOutput<FMeshBakingCache, FMeshBakingCache::DataTypeIdentifier>>() )
```

<a id="sym-249966"></a>

## UE::GeometryFlow::FMakeMeshBakingCacheNode::Evaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/DataTypes/MeshImageBakingData.h, строка 92 · prototype

```
UE_API void UE::GeometryFlow::FMakeMeshBakingCacheNode::Evaluate(const FNamedDataMap & DatasIn,FNamedDataMap & DatasOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

[Разбор связанной реализации](symbols-0250.md#sym-249919)

<a id="sym-249967"></a>

## UE::GeometryFlow::FNormalMapImage::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/DataTypes/NormalMapData.h, строка 20 · prototype

```
UE::GeometryFlow::FNormalMapImage::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(EMeshProcessingDataTypes::NormalMapImage)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-249968"></a>

## UE::GeometryFlow::FTextureImage::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/DataTypes/TextureImageData.h, строка 19 · prototype

```
UE::GeometryFlow::FTextureImage::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(EMeshProcessingDataTypes::TextureImage)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-249969"></a>

## UE::GeometryFlow::FMaterialIDToTextureMap::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/DataTypes/TextureImageData.h, строка 30 · prototype

```
UE::GeometryFlow::FMaterialIDToTextureMap::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(EMeshProcessingDataTypes::MaterialIDToTextureMap)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-249970"></a>

## UE::GeometryFlow::FWeightMap::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/DataTypes/WeightMapData.h, строка 17 · prototype

```
UE::GeometryFlow::FWeightMap::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(EMeshProcessingDataTypes::WeightMap)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-249971"></a>

## UE::GeometryFlow::TSerializationMethod::Serialize

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/DataTypes/WeightMapData.h, строка 26 · function

```
void UE::GeometryFlow::TSerializationMethod::Serialize(FArchive & Ar,FWeightMap & Data)
```

AST · строки 26–26

```
26 Операция — Ar << Data.Weights
```

<a id="sym-249972"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/GeometryFlowMeshProcessingModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGeometryFlowMeshProcessing,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-249973"></a>

## FGeometryFlowMeshProcessingModule::StartupModule

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/GeometryFlowMeshProcessingModule.h, строка 15 · prototype

```
void FGeometryFlowMeshProcessingModule::StartupModule()
```

[Разбор связанной реализации](symbols-0250.md#sym-249921)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-249974"></a>

## FGeometryFlowMeshProcessingModule::ShutdownModule

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/GeometryFlowMeshProcessingModule.h, строка 16 · prototype

```
void FGeometryFlowMeshProcessingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0250.md#sym-249922)

<a id="sym-249975"></a>

## FBakeMeshMultiTextureSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshBakingNodes/BakeMeshMultiTextureNode.h, строка 18 · prototype

```
GENERATED_USTRUCT_BODY () FBakeMeshMultiTextureSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EMeshProcessingDataTypes::BakeMultiTextureSettings)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-249976"></a>

## UE::GeometryFlow::FBakeMeshMultiTextureNode::InParamBakeCache

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshBakingNodes/BakeMeshMultiTextureNode.h, строка 39 · function

```
const FString UE::GeometryFlow::FBakeMeshMultiTextureNode::InParamBakeCache()
```

Возвращает результат TEXT с аргументами "BakeCache". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает TEXT("BakeCache")
```

<a id="sym-249977"></a>

## UE::GeometryFlow::FBakeMeshMultiTextureNode::InParamMaterialTextures

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshBakingNodes/BakeMeshMultiTextureNode.h, строка 40 · function

```
const FString UE::GeometryFlow::FBakeMeshMultiTextureNode::InParamMaterialTextures()
```

Возвращает результат TEXT с аргументами "MaterialIDToTextureMap". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает TEXT("MaterialIDToTextureMap")
```

<a id="sym-249978"></a>

## UE::GeometryFlow::FBakeMeshMultiTextureNode::InParamSettings

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshBakingNodes/BakeMeshMultiTextureNode.h, строка 41 · function

```
const FString UE::GeometryFlow::FBakeMeshMultiTextureNode::InParamSettings()
```

Возвращает результат TEXT с аргументами "Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает TEXT("Settings")
```

<a id="sym-249979"></a>

## UE::GeometryFlow::FBakeMeshMultiTextureNode::OutParamTextureImage

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshBakingNodes/BakeMeshMultiTextureNode.h, строка 42 · function

```
const FString UE::GeometryFlow::FBakeMeshMultiTextureNode::OutParamTextureImage()
```

Возвращает результат TEXT с аргументами "TextureImage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает TEXT("TextureImage")
```

<a id="sym-249980"></a>

## UE::GeometryFlow::FBakeMeshMultiTextureNode::FBakeMeshMultiTextureNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshBakingNodes/BakeMeshMultiTextureNode.h, строка 45 · function

```
UE::GeometryFlow::FBakeMeshMultiTextureNode::FBakeMeshMultiTextureNode()
```

AST · строки 45–51

```
47 Вызывает AddInput(InParamBakeCache(), MakeUnique<TImmutableNodeInput<FMeshBakingCache, FMeshBakingCache::DataTypeIdentifier>>())
48 Вызывает AddInput(InParamMaterialTextures(), MakeUnique<TBasicNodeInput<FMaterialIDToTextureMap, FMaterialIDToTextureMap::DataTypeIdentifier>>())
49 Вызывает AddInput(InParamSettings(), MakeUnique<TBasicNodeInput<FBakeMeshMultiTextureSettings, FBakeMeshMultiTextureSettings::DataTypeIdentifier>>())
50 Вызывает AddOutput(OutParamTextureImage(), MakeUnique<TBasicNodeOutput<FTextureImage, FTextureImage::DataTypeIdentifier>>())
```

<a id="sym-249981"></a>

## UE::GeometryFlow::FBakeMeshMultiTextureNode::Evaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshBakingNodes/BakeMeshMultiTextureNode.h, строка 53 · prototype

```
UE_API void UE::GeometryFlow::FBakeMeshMultiTextureNode::Evaluate(const FNamedDataMap & DatasIn,FNamedDataMap & DatasOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

[Разбор связанной реализации](symbols-0250.md#sym-249923)

<a id="sym-249982"></a>

## FBakeMeshNormalMapSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshBakingNodes/BakeMeshNormalMapNode.h, строка 18 · prototype

```
GENERATED_USTRUCT_BODY () FBakeMeshNormalMapSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EMeshProcessingDataTypes::BakeNormalMapSettings)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-249983"></a>

## UE::GeometryFlow::FBakeMeshNormalMapNode::InParamBakeCache

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshBakingNodes/BakeMeshNormalMapNode.h, строка 44 · function

```
const FString UE::GeometryFlow::FBakeMeshNormalMapNode::InParamBakeCache()
```

Возвращает результат TEXT с аргументами "BakeCache". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает TEXT("BakeCache")
```

<a id="sym-249984"></a>

## UE::GeometryFlow::FBakeMeshNormalMapNode::InParamTangents

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshBakingNodes/BakeMeshNormalMapNode.h, строка 45 · function

```
const FString UE::GeometryFlow::FBakeMeshNormalMapNode::InParamTangents()
```

Возвращает результат TEXT с аргументами "Tangents". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает TEXT("Tangents")
```

<a id="sym-249985"></a>

## UE::GeometryFlow::FBakeMeshNormalMapNode::InParamSettings

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshBakingNodes/BakeMeshNormalMapNode.h, строка 46 · function

```
const FString UE::GeometryFlow::FBakeMeshNormalMapNode::InParamSettings()
```

Возвращает результат TEXT с аргументами "Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает TEXT("Settings")
```

<a id="sym-249986"></a>

## UE::GeometryFlow::FBakeMeshNormalMapNode::OutParamNormalMap

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshBakingNodes/BakeMeshNormalMapNode.h, строка 48 · function

```
const FString UE::GeometryFlow::FBakeMeshNormalMapNode::OutParamNormalMap()
```

Возвращает результат TEXT с аргументами "NormalMap". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает TEXT("NormalMap")
```

<a id="sym-249987"></a>

## UE::GeometryFlow::FBakeMeshNormalMapNode::FBakeMeshNormalMapNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshBakingNodes/BakeMeshNormalMapNode.h, строка 51 · function

```
UE::GeometryFlow::FBakeMeshNormalMapNode::FBakeMeshNormalMapNode()
```

AST · строки 51–58

```
53 Вызывает AddInput(InParamBakeCache(), MakeUnique<TImmutableNodeInput<FMeshBakingCache, FMeshBakingCache::DataTypeIdentifier>>())
54 Вызывает AddInput(InParamTangents(), MakeUnique<TBasicNodeInput<FMeshTangentsd, (int)EMeshProcessingDataTypes::MeshTangentSet>>())
55 Вызывает AddInput(InParamSettings(), MakeUnique<TBasicNodeInput<FBakeMeshNormalMapSettings, FBakeMeshNormalMapSettings::DataTypeIdentifier>>())
57 Вызывает AddOutput(OutParamNormalMap(), MakeUnique<TBasicNodeOutput<FNormalMapImage, FNormalMapImage::DataTypeIdentifier>>())
```

<a id="sym-249988"></a>

## UE::GeometryFlow::FBakeMeshNormalMapNode::Evaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshBakingNodes/BakeMeshNormalMapNode.h, строка 60 · prototype

```
UE_API void UE::GeometryFlow::FBakeMeshNormalMapNode::Evaluate(const FNamedDataMap & DatasIn,FNamedDataMap & DatasOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

[Разбор связанной реализации](symbols-0250.md#sym-249924)

<a id="sym-249989"></a>

## FBakeMeshTextureImageSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshBakingNodes/BakeMeshTextureImageNode.h, строка 17 · prototype

```
GENERATED_USTRUCT_BODY () FBakeMeshTextureImageSettings::DECLARE_GEOMETRYFLOW_DATA_TYPE_IDENTIFIER(UE::GeometryFlow::EMeshProcessingDataTypes::BakeTextureImageSettings)
```

[Одноимённые определения макроса](macros.md#macro-314)

<a id="sym-249990"></a>

## UE::GeometryFlow::FBakeMeshTextureImageNode::InParamBakeCache

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshBakingNodes/BakeMeshTextureImageNode.h, строка 45 · function

```
const FString UE::GeometryFlow::FBakeMeshTextureImageNode::InParamBakeCache()
```

Возвращает результат TEXT с аргументами "BakeCache". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает TEXT("BakeCache")
```

<a id="sym-249991"></a>

## UE::GeometryFlow::FBakeMeshTextureImageNode::InParamImage

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshBakingNodes/BakeMeshTextureImageNode.h, строка 46 · function

```
const FString UE::GeometryFlow::FBakeMeshTextureImageNode::InParamImage()
```

Возвращает результат TEXT с аргументами "TextureImage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает TEXT("TextureImage")
```

<a id="sym-249992"></a>

## UE::GeometryFlow::FBakeMeshTextureImageNode::InParamSettings

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshBakingNodes/BakeMeshTextureImageNode.h, строка 47 · function

```
const FString UE::GeometryFlow::FBakeMeshTextureImageNode::InParamSettings()
```

Возвращает результат TEXT с аргументами "Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает TEXT("Settings")
```

<a id="sym-249993"></a>

## UE::GeometryFlow::FBakeMeshTextureImageNode::OutParamTextureImage

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshBakingNodes/BakeMeshTextureImageNode.h, строка 49 · function

```
const FString UE::GeometryFlow::FBakeMeshTextureImageNode::OutParamTextureImage()
```

Возвращает результат TEXT с аргументами "TextureImage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает TEXT("TextureImage")
```

<a id="sym-249994"></a>

## UE::GeometryFlow::FBakeMeshTextureImageNode::FBakeMeshTextureImageNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshBakingNodes/BakeMeshTextureImageNode.h, строка 52 · function

```
UE::GeometryFlow::FBakeMeshTextureImageNode::FBakeMeshTextureImageNode()
```

AST · строки 52–59

```
54 Вызывает AddInput(InParamBakeCache(), MakeUnique<TImmutableNodeInput<FMeshBakingCache, FMeshBakingCache::DataTypeIdentifier>>())
55 Вызывает AddInput(InParamImage(), MakeUnique<TBasicNodeInput<FTextureImage, FTextureImage::DataTypeIdentifier>>())
56 Вызывает AddInput(InParamSettings(), MakeUnique<TBasicNodeInput<FBakeMeshTextureImageSettings, FBakeMeshTextureImageSettings::DataTypeIdentifier>>())
58 Вызывает AddOutput(OutParamTextureImage(), MakeUnique<TBasicNodeOutput<FTextureImage, FTextureImage::DataTypeIdentifier>>())
```

<a id="sym-249995"></a>

## UE::GeometryFlow::FBakeMeshTextureImageNode::Evaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshBakingNodes/BakeMeshTextureImageNode.h, строка 61 · prototype

```
UE_API void UE::GeometryFlow::FBakeMeshTextureImageNode::Evaluate(const FNamedDataMap & DatasIn,FNamedDataMap & DatasOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

[Разбор связанной реализации](symbols-0250.md#sym-249925)

<a id="sym-249996"></a>

## UE::GeometryFlow::FMakeTriangleSetsFromMeshNode::InParam

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshDecompositionNodes/MakeTriangleSetsNode.h, строка 24 · function

```
const FString UE::GeometryFlow::FMakeTriangleSetsFromMeshNode::InParam()
```

Возвращает результат TEXT с аргументами "Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("Mesh")
```

<a id="sym-249997"></a>

## UE::GeometryFlow::FMakeTriangleSetsFromMeshNode::OutParamIndexSets

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshDecompositionNodes/MakeTriangleSetsNode.h, строка 26 · function

```
const FString UE::GeometryFlow::FMakeTriangleSetsFromMeshNode::OutParamIndexSets()
```

Возвращает результат TEXT с аргументами "IndexSets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("IndexSets")
```

<a id="sym-249998"></a>

## UE::GeometryFlow::FMakeTriangleSetsFromMeshNode::FMakeTriangleSetsFromMeshNode

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshDecompositionNodes/MakeTriangleSetsNode.h, строка 29 · function

```
UE::GeometryFlow::FMakeTriangleSetsFromMeshNode::FMakeTriangleSetsFromMeshNode()
```

AST · строки 29–34

```
31 Вызывает AddInput(InParam(), MakeUnique<FDynamicMeshInput>())
33 Вызывает AddOutput(OutParamIndexSets(), MakeBasicOutput<FIndexSets>())
```

<a id="sym-249999"></a>

## UE::GeometryFlow::FMakeTriangleSetsFromMeshNode::Evaluate

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshDecompositionNodes/MakeTriangleSetsNode.h, строка 36 · function

```
void UE::GeometryFlow::FMakeTriangleSetsFromMeshNode::Evaluate(const FNamedDataMap & DatasIn,FNamedDataMap & DatasOut,TUniquePtr<FEvaluationInfo> & EvaluationInfo)
```

AST · строки 36–63

```
41 Если (ensure(DatasOut.Contains(OutParamIndexSets())))
43   Объявляет — bool bAllInputsValid = true;
44   Объявляет — bool bRecomputeRequired = (IsOutputAvailable(OutParamIndexSets()) == false);
45   Объявляет — TSafeSharedPtr<IData> MeshArg = FindAndUpdateInputForEvaluate(InParam(), DatasIn, bRecomputeRequired, bAllInputsValid);
46   Вызывает CheckAdditionalInputs(DatasIn, bRecomputeRequired, bAllInputsValid)
48   Если (bAllInputsValid)
50     Если (bRecomputeRequired)
52       Объявляет — const FDynamicMesh3& Mesh = MeshArg->GetDataConstRef<FDynamicMesh3>((int)EMeshProcessingDataTypes::DynamicMesh);
54       Объявляет — FIndexSets NewSets;
55       Вызывает ComputeIndexSets(DatasIn, Mesh, NewSets)
57       Вызывает SetOutput(OutParamIndexSets(), MakeMovableData<FIndexSets>(MoveTemp(NewSets)))
58       Вызывает EvaluationInfo->CountCompute(this)
60     Вызывает DatasOut.SetData(OutParamIndexSets(), GetOutput(OutParamIndexSets()))
```

<a id="sym-250000"></a>

## UE::GeometryFlow::FMakeTriangleSetsFromMeshNode::CheckAdditionalInputs

Plugins/Experimental/GeometryFlow/Source/GeometryFlowMeshProcessing/Public/MeshDecompositionNodes/MakeTriangleSetsNode.h, строка 66 · function

```
void UE::GeometryFlow::FMakeTriangleSetsFromMeshNode::CheckAdditionalInputs(const FNamedDataMap & DatasIn,bool & bRecomputeRequired,bool & bAllInputsValid)
```

AST · строки 66–69

```
67 Пустое тело функции.
```

