# Записи 1219001–1220000

[По модулям](README.md) · [Предыдущий том](symbols-1219.md) · [Следующий том](symbols-1221.md)

<a id="sym-1219001"></a>

## TOctree_DEPRECATED::FNode::ApplyOffset

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1170 · function

```
void TOctree_DEPRECATED::FNode::ApplyOffset(const FVector & InOffset)
```

AST · строки 1170–1184

```
1172 Перебор — for (auto& Element : Elements)
1174   Вызывает OctreeSemantics::ApplyOffset(Element, InOffset)
1177 Вложенное определение — FOREACH_OCTREE_CHILD_NODE(ChildRef)
```

<a id="sym-1219002"></a>

## TOctree_DEPRECATED::FNodeReference::FNodeReference

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1215 · function

```
TOctree_DEPRECATED::FNodeReference::FNodeReference()
```

AST · строки 1215–1218

```
1215 Инициализирует — : Node(NULL), Context()
1218 Пустое тело функции.
```

<a id="sym-1219003"></a>

## TOctree_DEPRECATED::FNodeReference::FNodeReference

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1221 · function

```
TOctree_DEPRECATED::FNodeReference::FNodeReference(const FNode * InNode,const FOctreeNodeContext & InContext)
```

AST · строки 1221–1224

```
1221 Инициализирует — : Node(InNode), Context(InContext)
1224 Пустое тело функции.
```

<a id="sym-1219004"></a>

## TOctree_DEPRECATED::TConstIterator::PushChild

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1237 · function

```
void TOctree_DEPRECATED::TConstIterator::PushChild(FOctreeChildNodeRef ChildRef)
```

AST · строки 1237–1242

```
1239 Объявляет — FNodeReference* NewNode = new (NodeStack) FNodeReference;
1240 Записывает в NewNode->Node значение CurrentNode.Node->GetChild(ChildRef)
1241 Вызывает CurrentNode.Context.GetChildContext(ChildRef, &NewNode->Context)
```

<a id="sym-1219005"></a>

## TOctree_DEPRECATED::TConstIterator::PushChild

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1244 · function

```
void TOctree_DEPRECATED::TConstIterator::PushChild(FOctreeChildNodeRef ChildRef,uint32 FullyInsideView,uint32 FullyOutsideView)
```

AST · строки 1244–1251

```
1246 Объявляет — FNodeReference* NewNode = new (NodeStack) FNodeReference;
1247 Записывает в NewNode->Node значение CurrentNode.Node->GetChild(ChildRef)
1248 Вызывает CurrentNode.Context.GetChildContext(ChildRef, &NewNode->Context)
1249 Записывает в NewNode->Context.InCullBits значение FullyInsideView
1250 Записывает в NewNode->Context.OutCullBits значение FullyOutsideView
```

<a id="sym-1219006"></a>

## TOctree_DEPRECATED::TConstIterator::PushChild

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1253 · function

```
void TOctree_DEPRECATED::TConstIterator::PushChild(FOctreeChildNodeRef ChildRef,const FOctreeNodeContext & Context)
```

AST · строки 1253–1256

```
1255 Операция — new (NodeStack) FNodeReference(CurrentNode.Node->GetChild(ChildRef), Context)
```

<a id="sym-1219007"></a>

## TOctree_DEPRECATED::TConstIterator::Advance

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1260 · function

```
void TOctree_DEPRECATED::TConstIterator::Advance()
```

AST · строки 1260–1271

```
1262 Если (NodeStack.Num())
1264   Записывает в CurrentNode значение NodeStack[NodeStack.Num() - 1]
1265   Вызывает NodeStack.RemoveAt(NodeStack.Num() - 1)
1267 Иначе
1269   Записывает в CurrentNode значение FNodeReference()
```

<a id="sym-1219008"></a>

## TOctree_DEPRECATED::TConstIterator::HasPendingNodes

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1274 · function

```
bool TOctree_DEPRECATED::TConstIterator::HasPendingNodes() const
```

Результат определяет оператор != для левого операнда CurrentNode.Node и правого операнда NULL.

AST · строки 1274–1277

```
1276 Возвращает CurrentNode.Node != NULL
```

<a id="sym-1219009"></a>

## TOctree_DEPRECATED::TConstIterator::TConstIterator

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1280 · function

```
TOctree_DEPRECATED::TConstIterator::TConstIterator(const TOctree_DEPRECATED & Tree)
```

AST · строки 1280–1282

```
1281 Инициализирует — : CurrentNode(FNodeReference(&Tree.RootNode, Tree.RootNodeContext))
1282 Пустое тело функции.
```

<a id="sym-1219010"></a>

## TOctree_DEPRECATED::TConstIterator::TConstIterator

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1285 · function

```
TOctree_DEPRECATED::TConstIterator::TConstIterator(const FNode & Node,const FOctreeNodeContext & Context)
```

AST · строки 1285–1287

```
1285 Инициализирует — : CurrentNode(FNodeReference(&Node, Context))
1287 Пустое тело функции.
```

<a id="sym-1219011"></a>

## TOctree_DEPRECATED::TConstIterator::GetCurrentNode

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1290 · function

```
const FNode & TOctree_DEPRECATED::TConstIterator::GetCurrentNode() const
```

Границы Ctags · строки 1290–1293

```
1292 Возвращает *CurrentNode.Node
```

<a id="sym-1219012"></a>

## TOctree_DEPRECATED::TConstIterator::GetCurrentContext

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1294 · function

```
const FOctreeNodeContext & TOctree_DEPRECATED::TConstIterator::GetCurrentContext() const
```

Границы Ctags · строки 1294–1297

```
1296 Возвращает CurrentNode.Context
```

<a id="sym-1219013"></a>

## TOctree_DEPRECATED::TConstElementBoxIterator::Advance

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1315 · function

```
void TOctree_DEPRECATED::TConstElementBoxIterator::Advance()
```

AST · строки 1315–1319

```
1317 Операция — ++ElementIt
1318 Вызывает AdvanceToNextIntersectingElement()
```

<a id="sym-1219014"></a>

## TOctree_DEPRECATED::TConstElementBoxIterator::HasPendingElements

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1322 · function

```
bool TOctree_DEPRECATED::TConstElementBoxIterator::HasPendingElements() const
```

Возвращает результат NodeIt.HasPendingNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1322–1325

```
1324 Возвращает NodeIt.HasPendingNodes()
```

<a id="sym-1219015"></a>

## TOctree_DEPRECATED::TConstElementBoxIterator::TConstElementBoxIterator

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1328 · function

```
TOctree_DEPRECATED::TConstElementBoxIterator::TConstElementBoxIterator(const TOctree_DEPRECATED & Tree,const FBoxCenterAndExtent & InBoundingBox)
```

AST · строки 1328–1335

```
1329 Инициализирует — : IteratorBounds(InBoundingBox) , NodeIt(Tree) , ElementIt(Tree.RootNode.GetElementIt())
1333 Вызывает ProcessChildren()
1334 Вызывает AdvanceToNextIntersectingElement()
```

<a id="sym-1219016"></a>

## TOctree_DEPRECATED::TConstElementBoxIterator::GetCurrentElement

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1338 · function

```
const ElementType & TOctree_DEPRECATED::TConstElementBoxIterator::GetCurrentElement() const
```

Границы Ctags · строки 1338–1341

```
1340 Возвращает *ElementIt
```

<a id="sym-1219017"></a>

## TOctree_DEPRECATED::TConstElementBoxIterator::ProcessChildren

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1355 · function

```
void TOctree_DEPRECATED::TConstElementBoxIterator::ProcessChildren()
```

AST · строки 1355–1368

```
1358 Объявляет — const FNode& CurrentNode = NodeIt.GetCurrentNode();
1359 Объявляет — const FOctreeNodeContext& Context = NodeIt.GetCurrentContext();
1360 Объявляет — const FOctreeChildNodeSubset IntersectingChildSubset = Context.GetIntersectingChildren(IteratorBounds);
1361 Вложенное определение — FOREACH_OCTREE_CHILD_NODE(ChildRef)
```

<a id="sym-1219018"></a>

## TOctree_DEPRECATED::TConstElementBoxIterator::AdvanceToNextIntersectingElement

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1371 · function

```
void TOctree_DEPRECATED::TConstElementBoxIterator::AdvanceToNextIntersectingElement()
```

AST · строки 1371–1418

```
1373 Вызывает check(NodeIt.HasPendingNodes())
1375 Цикл с условием — while (1)
1377   Объявляет — ElementConstIt LocalElementIt(ElementIt);
1378   Если (LocalElementIt)
1380     Вызывает FPlatformMisc::Prefetch(&(*LocalElementIt))
1381     Вызывает FPlatformMisc::Prefetch(&(*LocalElementIt), PLATFORM_CACHE_LINE_SIZE)
1385     Если (Intersect(OctreeSemantics::GetBoundingBox(*LocalElementIt), IteratorBounds))
1388       Вызывает Move(ElementIt, LocalElementIt)
1389       Завершает вызов без значения
1393     Цикл с условием — while (++LocalElementIt)
1395       Вызывает FPlatformMisc::Prefetch(&(*LocalElementIt), PLATFORM_CACHE_LINE_SIZE)
1398       Если (Intersect(OctreeSemantics::GetBoundingBox(*LocalElementIt), IteratorBounds))
1402         Вызывает Move(ElementIt, LocalElementIt)
1403         Завершает вызов без значения
1408   Вызывает NodeIt.Advance()
1409   Если (!NodeIt.HasPendingNodes())
1411     Вызывает Move(ElementIt, LocalElementIt)
1412     Завершает вызов без значения
1414   Вызывает ProcessChildren()
1416   Вызывает Move(ElementIt, NodeIt.GetCurrentNode().GetElementIt())
```

<a id="sym-1219019"></a>

## TOctree_DEPRECATED::AddElement

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1426 · function

```
void TOctree_DEPRECATED::AddElement(typename TTypeTraits<ElementType>::ConstInitType Element)
```

Передаёт управление AddElementToNode с аргументами Element, RootNode, RootNodeContext. Сам вызов записан как отдельная инструкция.

AST · строки 1426–1429

```
1428 Вызывает AddElementToNode(Element, RootNode, RootNodeContext)
```

<a id="sym-1219020"></a>

## TOctree_DEPRECATED::RemoveElement

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1435 · function

```
void TOctree_DEPRECATED::RemoveElement(FOctreeElementId ElementId)
```

AST · строки 1435–1514

```
1437 Вызывает check(ElementId.IsValidId())
1439 Объявляет — FNode* ElementIdNode = (FNode*)ElementId.Node;
1442 Вызывает ElementIdNode->Elements.RemoveAtSwap(ElementId.ElementIndex)
1444 Вызывает SetOctreeMemoryUsage(this, TotalSizeBytes - sizeof(ElementType))
1446 Если (ElementId.ElementIndex < ElementIdNode->Elements.Num())
1449   Вызывает SetElementId(ElementIdNode->Elements[ElementId.ElementIndex], ElementId)
1454 Объявляет — const FNode* CollapseNode = NULL;
1455 Цикл — for (const FNode* Node = ElementIdNode; Node; Node = Node->Parent)
1457   Операция — --Node->InclusiveNumElements
1458   Если (Node->InclusiveNumElements < OctreeSemantics::MinInclusiveElementsPerNode)
1460     Записывает в CollapseNode значение Node
1465 Если (CollapseNode && !CollapseNode->bIsLeaf)
1467   Если (CollapseNode->Elements.Num() < (int32)CollapseNode->InclusiveNumElements)
1469     Вызывает CollapseNode->Elements.Reserve(CollapseNode->InclusiveNumElements)
1472     Цикл — for (TConstIterator<> ChildNodeIt(*CollapseNode, RootNodeContext); ChildNodeIt.HasPendingNodes(); ChildNodeIt.Advance())
1474       Объявляет — const FNode& ChildNode = ChildNodeIt.GetCurrentNode();
1476       Если (&ChildNode != CollapseNode)
1479         Перебор — for (ElementType& Element : ChildNode.Elements)
1481           Объявляет — const int32 NewElementIndex = CollapseNode->Elements.Add(MoveTemp(Element));
1484           Вызывает SetElementId(CollapseNode->Elements[NewElementIndex], FOctreeElementId(CollapseNode, NewElementIndex))
1489       Вложенное определение — FOREACH_OCTREE_CHILD_NODE(ChildRef)
1499     Вложенное определение — FOREACH_OCTREE_CHILD_NODE(ChildRef)
1512   Записывает в CollapseNode->bIsLeaf значение true
```

<a id="sym-1219021"></a>

## TOctree_DEPRECATED::Destroy

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1517 · function

```
void TOctree_DEPRECATED::Destroy()
```

AST · строки 1517–1526

```
1519 Вызывает RootNode.~FNode()
1520 Операция — new (&RootNode) FNode(NULL)
1525 Вызывает SetOctreeMemoryUsage(this, 0)
```

<a id="sym-1219022"></a>

## TOctree_DEPRECATED::GetElementById

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1529 · function

```
ElementType & TOctree_DEPRECATED::GetElementById(FOctreeElementId ElementId)
```

Границы Ctags · строки 1529–1534

```
1531 Вызывает check(ElementId.IsValidId())
1532 Объявляет — FNode* ElementIdNode = (FNode*)ElementId.Node;
1533 Возвращает ElementIdNode->Elements[ElementId.ElementIndex]
```

<a id="sym-1219023"></a>

## TOctree_DEPRECATED::GetElementById

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1537 · function

```
const ElementType & TOctree_DEPRECATED::GetElementById(FOctreeElementId ElementId) const
```

Границы Ctags · строки 1537–1542

```
1539 Вызывает check(ElementId.IsValidId())
1540 Объявляет — FNode* ElementIdNode = (FNode*)ElementId.Node;
1541 Возвращает ElementIdNode->Elements[ElementId.ElementIndex]
```

<a id="sym-1219024"></a>

## TOctree_DEPRECATED::IsValidElementId

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1545 · function

```
bool TOctree_DEPRECATED::IsValidElementId(FOctreeElementId ElementId) const
```

AST · строки 1545–1550

```
1547 Возвращает ElementId.IsValidId() && ElementId.ElementIndex != INDEX_NONE && ElementId.ElementIndex < ((FNode*)ElementId.Node)->Elements.Num()
```

<a id="sym-1219025"></a>

## TOctree_DEPRECATED::DumpStats

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1553 · function

```
void TOctree_DEPRECATED::DumpStats() const
```

AST · строки 1553–1603

```
1555 Объявляет — int32 NumNodes = 0;
1556 Объявляет — int32 NumLeaves = 0;
1557 Объявляет — int32 NumElements = 0;
1558 Объявляет — int32 MaxElementsPerNode = 0;
1559 Объявляет — TArray<int32> NodeElementDistribution;
1561 Цикл — for (TConstIterator<> NodeIt(*this); NodeIt.HasPendingNodes(); NodeIt.Advance())
1563   Объявляет — const FNode& CurrentNode = NodeIt.GetCurrentNode();
1564   Объявляет — const int32 CurrentNodeElementCount = CurrentNode.GetElementCount();
1566   Операция — NumNodes++
1567   Если (CurrentNode.IsLeaf())
1569     Операция — NumLeaves++
1572   Обновляет NumElements операцией += с CurrentNodeElementCount
1573   Записывает в MaxElementsPerNode значение FMath::Max(MaxElementsPerNode, CurrentNodeElementCount)
1575   Если (CurrentNodeElementCount >= NodeElementDistribution.Num())
1577     Вызывает NodeElementDistribution.AddZeroed(CurrentNodeElementCount - NodeElementDistribution.Num() + 1)
1579   Операция — NodeElementDistribution[CurrentNodeElementCount]++
1581   Вложенное определение — FOREACH_OCTREE_CHILD_NODE(ChildRef)
1590 Вызывает UE_LOGF(LogGenericOctree, Log, "Octree overview:")
1591 Вызывает UE_LOGF(LogGenericOctree, Log, "\t%i nodes", NumNodes)
1592 Вызывает UE_LOGF(LogGenericOctree, Log, "\t%i leaves", NumLeaves)
1593 Вызывает UE_LOGF(LogGenericOctree, Log, "\t%i elements", NumElements)
1594 Вызывает UE_LOGF(LogGenericOctree, Log, "\t%i >= elements per node", MaxElementsPerNode)
1595 Вызывает UE_LOGF(LogGenericOctree, Log, "Octree node element distribution:")
1596 Цикл — for (int32 i = 0; i < NodeElementDistribution.Num(); i++)
1598   Если (NodeElementDistribution[i] > 0)
1600     Вызывает UE_LOGF(LogGenericOctree, Log, "\tElements: %3i, Nodes: %3i", i, NodeElementDistribution[i])
```

<a id="sym-1219026"></a>

## TOctree_DEPRECATED::GetSizeBytes

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1606 · function

```
SIZE_T TOctree_DEPRECATED::GetSizeBytes() const
```

AST · строки 1606–1609

```
1608 Возвращает TotalSizeBytes
```

<a id="sym-1219027"></a>

## TOctree_DEPRECATED::GetNodeLevelExtent

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1611 · function

```
FReal TOctree_DEPRECATED::GetNodeLevelExtent(int32 Level) const
```

AST · строки 1611–1615

```
1613 Объявляет — const int32 ClampedLevel = FMath::Clamp<uint32>(Level, 0, OctreeSemantics::MaxNodeDepth);
1614 Возвращает RootNodeContext.Bounds.Extent.X * FMath::Pow((1.0f + 1.0f / (FReal)FOctreeNodeContext::LoosenessDenominator) / 2.0f, FReal(ClampedLevel))
```

<a id="sym-1219028"></a>

## TOctree_DEPRECATED::GetRootBounds

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1617 · function

```
FBoxCenterAndExtent TOctree_DEPRECATED::GetRootBounds() const
```

AST · строки 1617–1620

```
1619 Возвращает RootNodeContext.Bounds
```

<a id="sym-1219029"></a>

## TOctree_DEPRECATED::ShrinkElements

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1622 · function

```
void TOctree_DEPRECATED::ShrinkElements()
```

Передаёт управление RootNode.ShrinkElements без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1622–1625

```
1624 Вызывает RootNode.ShrinkElements()
```

<a id="sym-1219030"></a>

## TOctree_DEPRECATED::ApplyOffset

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1633 · function

```
void TOctree_DEPRECATED::ApplyOffset(const FVector & InOffset,bool bGlobalOctree)
```

AST · строки 1633–1671

```
1636 Вызывает RootNode.ApplyOffset(InOffset)
1639 Объявляет — FNode OldRootNode = RootNode;
1642 Записывает в RootNode значение FNode(nullptr)
1644 Вызывает Destroy()
1646 Если (!bGlobalOctree)
1648   Обновляет RootNodeContext.Bounds.Center операцией += с FVector4(InOffset, 0.0f)
1652 Цикл — for (TConstIterator<> NodeIt(OldRootNode, RootNodeContext); NodeIt.HasPendingNodes(); NodeIt.Advance())
1654   Объявляет — const auto& CurrentNode = NodeIt.GetCurrentNode();
1656   Вложенное определение — FOREACH_OCTREE_CHILD_NODE(ChildRef)
1664   Цикл — for (auto ElementIt = CurrentNode.GetElementIt(); ElementIt; ++ElementIt)
1666     Вызывает AddElement(*ElementIt)
```

<a id="sym-1219031"></a>

## TOctree_DEPRECATED::TOctree_DEPRECATED

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1675 · function

```
TOctree_DEPRECATED::TOctree_DEPRECATED(const FVector & InOrigin,FReal InExtent)
```

AST · строки 1675–1681

```
1676 Инициализирует — : RootNode(NULL) , RootNodeContext(FBoxCenterAndExtent(InOrigin, FVector(InExtent, InExtent, InExtent)), 0, 0) , MinLeafExtent(InExtent* FMath::Pow((1.0f + 1.0f / (FReal)FOctreeNodeContext::LoosenessDenominator) / 2.0f, FReal(OctreeSemantics::MaxNodeDepth))) , TotalSizeBytes(0)
1680 Пустое тело функции.
```

<a id="sym-1219032"></a>

## TOctree_DEPRECATED::TOctree_DEPRECATED

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1684 · function

```
TOctree_DEPRECATED::TOctree_DEPRECATED()
```

AST · строки 1684–1687

```
1684 Инициализирует — : RootNode(nullptr)
1686 Вызывает EnsureRetrievingVTablePtrDuringCtor(TEXT("TOctree()"))
```

<a id="sym-1219033"></a>

## TOctree_DEPRECATED::SetOctreeMemoryUsage

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1702 · function

```
void TOctree_DEPRECATED::SetOctreeMemoryUsage(TOctree_DEPRECATED<ElementType,OctreeSemantics> * Octree,int32 NewSize)
```

Выполняет присваивание Octree->TotalSizeBytes из NewSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1702–1705

```
1704 Записывает в Octree->TotalSizeBytes значение NewSize
```

<a id="sym-1219034"></a>

## TOctree_DEPRECATED::AddElementToNode

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1710 · function

```
void TOctree_DEPRECATED::AddElementToNode(typename TTypeTraits<ElementType>::ConstInitType Element,const FNode & InNode,const FOctreeNodeContext & InContext)
```

AST · строки 1710–1804

```
1716 Объявляет — const FBoxCenterAndExtent ElementBounds(OctreeSemantics::GetBoundingBox(Element));
1718 Цикл — for (TConstIterator<TInlineAllocator<1> > NodeIt(InNode, InContext); NodeIt.HasPendingNodes(); NodeIt.Advance())
1720   Объявляет — const FNode& Node = NodeIt.GetCurrentNode();
1721   Объявляет — const FOctreeNodeContext& Context = NodeIt.GetCurrentContext();
1722   Объявляет — const bool bIsLeaf = Node.IsLeaf();
1724   Объявляет — bool bAddElementToThisNode = false;
1727   Операция — Node.InclusiveNumElements++
1729   Если (bIsLeaf)
1732     Если (Node.Elements.Num() + 1 > OctreeSemantics::MaxElementsPerLeaf && Context.Bounds.Extent.X > MinLeafExtent)
1735       Объявляет — ElementArrayType ChildElements;
1736       Вызывает Exchange(ChildElements, Node.Elements)
1737       Вызывает SetOctreeMemoryUsage(this, TotalSizeBytes - ChildElements.Num() * sizeof(ElementType))
1738       Записывает в Node.InclusiveNumElements значение 0
1741       Записывает в Node.bIsLeaf значение false
1744       Цикл — for (ElementConstIt ElementIt(ChildElements); ElementIt; ++ElementIt)
1746         Вызывает AddElementToNode(*ElementIt, Node, Context)
1750       Вызывает AddElementToNode(Element, Node, Context)
1751       Завершает вызов без значения
1753     Иначе
1756       Записывает в bAddElementToThisNode значение true
1759   Иначе
1762     Объявляет — const FOctreeChildNodeRef ChildRef = Context.GetContainingChild(ElementBounds);
1763     Если (ChildRef.IsNULL())
1766       Записывает в bAddElementToThisNode значение true
1768     Иначе
1771       Если (!Node.Children[ChildRef.Index])
1773         Записывает в Node.Children[ChildRef.Index] значение new typename TOctree_DEPRECATED<ElementType, OctreeSemantics>::FNode(&Node)
1774         Вызывает SetOctreeMemoryUsage(this, TotalSizeBytes + sizeof(*Node.Children[ChildRef.Index]))
1778       Вызывает NodeIt.PushChild(ChildRef)
1782   Если (bAddElementToThisNode)
1785     Операция — new(Node.Elements) ElementType(Element)
1787     Вызывает SetOctreeMemoryUsage(this, TotalSizeBytes + sizeof(ElementType))
1790     Вызывает SetElementId(Element, FOctreeElementId(&Node, Node.Elements.Num() - 1))
1791     Завершает вызов без значения
1795 Вызывает UE_LOGF(LogGenericOctree, Fatal, "Failed to find an octree node for an element with bounds (%f,%f,%f) +/- (%f,%f,%f)!", ElementBounds.Center.X, ElementBounds.Center.Y, ElementBounds.Center.Z, ElementBounds.Extent.X, ElementBounds.Extent.Y, ElementBounds.Extent.Z )
```

<a id="sym-1219035"></a>

## TOctree_DEPRECATED::COctreeSemanticsV2::Requires

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1810 · prototype

```
decltype(Semantics::SetElementId (OctreeInstance,Element,Id)) TOctree_DEPRECATED::COctreeSemanticsV2::Requires(typename Semantics::FOctree & OctreeInstance,const ElementType & Element,FOctreeElementId Id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1219036"></a>

## TOctree_DEPRECATED::SetOctreeSemanticsElementId

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1816 · function

```
void TOctree_DEPRECATED::SetOctreeSemanticsElementId(const ElementType & Element,FOctreeElementId Id)
```

AST · строки 1816–1826

```
1818 Если (TModels_V<COctreeSemanticsV2, Semantics>)
1820   Вызывает Semantics::SetElementId(*this, Element, Id)
1822 Иначе
1824   Вызывает Semantics::SetElementId(Element, Id)
```

<a id="sym-1219037"></a>

## TOctree_DEPRECATED::SetElementId

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1830 · function

```
void TOctree_DEPRECATED::SetElementId(const ElementType & Element,FOctreeElementId Id)
```

AST · строки 1830–1833

```
1832 Вызывает SetOctreeSemanticsElementId<OctreeSemantics>(Element, Id)
```

<a id="sym-1219038"></a>

## TOctree::TOctree

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1840 · function

```
TOctree::TOctree(const FVector & InOrigin,FVector::FReal InExtent)
```

AST · строки 1840–1842

```
1840 Инициализирует — : TOctree_DEPRECATED<ElementType, OctreeSemantics>(InOrigin, InExtent)
1841 Пустое тело функции.
```

<a id="sym-1219039"></a>

## TOctree::TOctree

Source/Runtime/Core/Public/Math/GenericOctree.h, строка 1844 · function

```
TOctree::TOctree()
```

AST · строки 1844–1846

```
1844 Инициализирует — : TOctree_DEPRECATED<ElementType, OctreeSemantics>()
1845 Пустое тело функции.
```

<a id="sym-1219040"></a>

## FOctreeChildNodeSubset::Contains

Source/Runtime/Core/Public/Math/GenericOctree.inl, строка 20 · function

```
bool FOctreeChildNodeSubset::Contains(FOctreeChildNodeRef ChildRef) const
```

AST · строки 20–25

```
23 Объявляет — const FOctreeChildNodeSubset ChildSubset(ChildRef);
24 Возвращает (ChildBits & ChildSubset.ChildBits) == ChildSubset.ChildBits
```

<a id="sym-1219041"></a>

## FOctreeNodeContext::GetIntersectingChildren

Source/Runtime/Core/Public/Math/GenericOctree.inl, строка 27 · function

```
FOctreeChildNodeSubset FOctreeNodeContext::GetIntersectingChildren(const FBoxCenterAndExtent & QueryBounds) const
```

AST · строки 27–53

```
29 Объявляет — FOctreeChildNodeSubset Result;
32 Объявляет — const VectorRegister QueryBoundsCenter = VectorLoadAligned(&QueryBounds.Center);
33 Объявляет — const VectorRegister QueryBoundsExtent = VectorLoadAligned(&QueryBounds.Extent);
34 Объявляет — const VectorRegister QueryBoundsMax = VectorAdd(QueryBoundsCenter,QueryBoundsExtent);
35 Объявляет — const VectorRegister QueryBoundsMin = VectorSubtract(QueryBoundsCenter,QueryBoundsExtent);
38 Объявляет — const VectorRegister BoundsCenter = VectorLoadAligned(&Bounds.Center);
39 Объявляет — const VectorRegister BoundsExtent = VectorLoadAligned(&Bounds.Extent);
40 Объявляет — const VectorRegister PositiveChildBoundsMin = VectorSubtract( VectorAdd(BoundsCenter,VectorLoadFloat1(&ChildCenterOffset)), VectorLoadFloat1(&ChildExtent) );
44 Объявляет — const VectorRegister NegativeChildBoundsMax = VectorAdd( VectorSubtract(BoundsCenter,VectorLoadFloat1(&ChildCenterOffset)), VectorLoadFloat1(&ChildExtent) );
50 Записывает в Result.PositiveChildBits значение VectorMaskBits(VectorCompareGT(QueryBoundsMax, PositiveChildBoundsMin)) & 0x7
51 Записывает в Result.NegativeChildBits значение VectorMaskBits(VectorCompareLE(QueryBoundsMin, NegativeChildBoundsMax)) & 0x7
52 Возвращает Result
```

<a id="sym-1219042"></a>

## FOctreeNodeContext::GetContainingChild

Source/Runtime/Core/Public/Math/GenericOctree.inl, строка 55 · function

```
FOctreeChildNodeRef FOctreeNodeContext::GetContainingChild(const FBoxCenterAndExtent & QueryBounds) const
```

AST · строки 55–82

```
57 Объявляет — FOctreeChildNodeRef Result;
60 Объявляет — const VectorRegister QueryBoundsCenter = VectorLoadAligned(&QueryBounds.Center);
61 Объявляет — const VectorRegister QueryBoundsExtent = VectorLoadAligned(&QueryBounds.Extent);
64 Объявляет — const VectorRegister BoundsCenter = VectorLoadAligned(&Bounds.Center);
65 Объявляет — const VectorRegister ChildCenterOffsetVector = VectorLoadFloat1(&ChildCenterOffset);
66 Объявляет — const VectorRegister NegativeCenterDifference = VectorSubtract(QueryBoundsCenter,VectorSubtract(BoundsCenter,ChildCenterOffsetVector));
67 Объявляет — const VectorRegister PositiveCenterDifference = VectorSubtract(VectorAdd(BoundsCenter,ChildCenterOffsetVector),QueryBoundsCenter);
70 Объявляет — const VectorRegister MinDifference = VectorMin(PositiveCenterDifference,NegativeCenterDifference);
71 Если (VectorAnyGreaterThan(VectorAdd(QueryBoundsExtent,MinDifference),VectorLoadFloat1(&ChildExtent)))
73   Вызывает Result.SetNULL()
75 Иначе
78   Записывает в Result.Index значение VectorMaskBits(VectorCompareGT(QueryBoundsCenter, BoundsCenter)) & 0x7
81 Возвращает Result
```

<a id="sym-1219043"></a>

## FOctreeElementId2::FOctreeElementId2

Source/Runtime/Core/Public/Math/GenericOctreePublic.h, строка 22 · function

```
FOctreeElementId2::FOctreeElementId2()
```

AST · строки 22–25

```
23 Инициализирует — : NodeIndex(INDEX_NONE) , ElementIndex(INDEX_NONE)
25 Пустое тело функции.
```

<a id="sym-1219044"></a>

## FOctreeElementId2::IsValidId

Source/Runtime/Core/Public/Math/GenericOctreePublic.h, строка 28 · function

```
bool FOctreeElementId2::IsValidId() const
```

Результат определяет оператор != для левого операнда NodeIndex и правого операнда INDEX_NONE.

AST · строки 28–31

```
30 Возвращает NodeIndex != INDEX_NONE
```

<a id="sym-1219045"></a>

## FOctreeElementId2::GetNodeIndex

Source/Runtime/Core/Public/Math/GenericOctreePublic.h, строка 33 · function

```
uint32 FOctreeElementId2::GetNodeIndex() const
```

AST · строки 33–36

```
35 Возвращает NodeIndex
```

<a id="sym-1219046"></a>

## FOctreeElementId2::FOctreeElementId2

Source/Runtime/Core/Public/Math/GenericOctreePublic.h, строка 47 · function

```
FOctreeElementId2::FOctreeElementId2(uint32 InNodeIndex,int32 InElementIndex)
```

AST · строки 47–50

```
48 Инициализирует — : NodeIndex(InNodeIndex) , ElementIndex(InElementIndex)
50 Пустое тело функции.
```

<a id="sym-1219047"></a>

## FOctreeElementId2::operator int32

Source/Runtime/Core/Public/Math/GenericOctreePublic.h, строка 53 · function

```
FOctreeElementId2::operator int32() const
```

Границы Ctags · строки 53–56

```
55 Возвращает ElementIndex
```

<a id="sym-1219048"></a>

## LexToString

Source/Runtime/Core/Public/Math/GenericOctreePublic.h, строка 58 · function

```
FString LexToString(const FOctreeElementId2 ElementId)
```

AST · строки 58–61

```
60 Возвращает FString::Printf(TEXT("[%s:%s]"), *LexToString(ElementId.NodeIndex), *LexToString(ElementId.ElementIndex))
```

<a id="sym-1219049"></a>

## FOctreeElementId::FOctreeElementId

Source/Runtime/Core/Public/Math/GenericOctreePublic.h, строка 75 · function

```
FOctreeElementId::FOctreeElementId()
```

AST · строки 75–78

```
76 Инициализирует — : Node(NULL) , ElementIndex(INDEX_NONE)
78 Пустое тело функции.
```

<a id="sym-1219050"></a>

## FOctreeElementId::IsValidId

Source/Runtime/Core/Public/Math/GenericOctreePublic.h, строка 81 · function

```
bool FOctreeElementId::IsValidId() const
```

Результат определяет оператор != для левого операнда Node и правого операнда NULL.

AST · строки 81–84

```
83 Возвращает Node != NULL
```

<a id="sym-1219051"></a>

## FOctreeElementId::FOctreeElementId

Source/Runtime/Core/Public/Math/GenericOctreePublic.h, строка 95 · function

```
FOctreeElementId::FOctreeElementId(const void * InNode,int32 InElementIndex)
```

AST · строки 95–98

```
96 Инициализирует — : Node(InNode) , ElementIndex(InElementIndex)
98 Пустое тело функции.
```

<a id="sym-1219052"></a>

## FOctreeElementId::operator int32

Source/Runtime/Core/Public/Math/GenericOctreePublic.h, строка 101 · function

```
FOctreeElementId::operator int32() const
```

Границы Ctags · строки 101–104

```
103 Возвращает ElementIndex
```

<a id="sym-1219053"></a>

## TGuardedInt::TGuardedInt

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 70 · prototype

```
TGuardedInt::TGuardedInt()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1219054"></a>

## TGuardedInt::TGuardedInt

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 74 · function

```
TGuardedInt::TGuardedInt(ValueType InValue)
```

AST · строки 74–85

```
75 Инициализирует — : Value((IntType)InValue), bIsValid(false)
77 Если (std::is_signed_v<ValueType>)
79   Записывает в bIsValid значение (InValue >= MinValue && InValue <= MaxValue)
81 Иначе
83   Записывает в bIsValid значение InValue <= UnsignedType(MaxValue)
```

<a id="sym-1219055"></a>

## TGuardedInt::TGuardedInt

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 88 · prototype

```
TGuardedInt::TGuardedInt(const TGuardedInt & Other)
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1219056"></a>

## TGuardedInt::operator =

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 91 · prototype

```
TGuardedInt & TGuardedInt::operator =(const TGuardedInt & Other)
```

Явное объявление · строки 91–91

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1219057"></a>

## TGuardedInt::IsValid

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 94 · function

```
bool TGuardedInt::IsValid() const
```

AST · строки 94–97

```
96 Возвращает bIsValid
```

<a id="sym-1219058"></a>

## TGuardedInt::Get

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 100 · function

```
IntType TGuardedInt::Get(const IntType DefaultValue) const
```

AST · строки 100–103

```
102 Возвращает IsValid() ? Value : DefaultValue
```

<a id="sym-1219059"></a>

## TGuardedInt::GetChecked

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 108 · function

```
IntType TGuardedInt::GetChecked(const IntType DefaultValue=0) const
```

AST · строки 108–112

```
110 Вызывает checkf(IsValid(), TEXT("Invalid value in TGuardedInt::GetChecked."))
111 Возвращает Get(DefaultValue)
```

<a id="sym-1219060"></a>

## TGuardedInt::operator ==

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 115 · function

```
bool TGuardedInt::operator ==(const TGuardedInt Other) const
```

AST · строки 115–123

```
117 Если (bIsValid != Other.bIsValid)
119   Возвращает false
122 Возвращает !bIsValid || Value == Other.Value
```

<a id="sym-1219061"></a>

## TGuardedInt::operator !=

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 126 · function

```
bool TGuardedInt::operator !=(const TGuardedInt Other) const
```

AST · строки 126–134

```
128 Если (bIsValid != Other.bIsValid)
130   Возвращает true
133 Возвращает bIsValid && Value != Other.Value
```

<a id="sym-1219062"></a>

## TGuardedInt::ComparisonValid

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 140 · function

```
bool TGuardedInt::ComparisonValid(const TGuardedInt Other) const
```

AST · строки 140–143

```
142 Возвращает bIsValid && Other.bIsValid
```

<a id="sym-1219063"></a>

## TGuardedInt::ValidAndLessThan

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 147 · function

```
bool TGuardedInt::ValidAndLessThan(const ValueType Other) const
```

AST · строки 147–151

```
149 Объявляет — TGuardedInt CheckedOther{ Other };
150 Возвращает ComparisonValid(CheckedOther) && Value < CheckedOther.Value
```

<a id="sym-1219064"></a>

## TGuardedInt::ValidAndLessOrEqual

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 155 · function

```
bool TGuardedInt::ValidAndLessOrEqual(const ValueType Other) const
```

AST · строки 155–159

```
157 Объявляет — TGuardedInt CheckedOther{ Other };
158 Возвращает ComparisonValid(CheckedOther) && Value <= CheckedOther.Value
```

<a id="sym-1219065"></a>

## TGuardedInt::ValidAndGreaterThan

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 163 · function

```
bool TGuardedInt::ValidAndGreaterThan(const ValueType Other) const
```

AST · строки 163–167

```
165 Объявляет — TGuardedInt CheckedOther{ Other };
166 Возвращает ComparisonValid(CheckedOther) && Value > CheckedOther.Value
```

<a id="sym-1219066"></a>

## TGuardedInt::ValidAndGreaterOrEqual

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 171 · function

```
bool TGuardedInt::ValidAndGreaterOrEqual(const ValueType Other) const
```

AST · строки 171–175

```
173 Объявляет — TGuardedInt CheckedOther{ Other };
174 Возвращает ComparisonValid(CheckedOther) && Value >= CheckedOther.Value
```

<a id="sym-1219067"></a>

## TGuardedInt::InvalidOrLessThan

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 179 · function

```
bool TGuardedInt::InvalidOrLessThan(const ValueType Other) const
```

AST · строки 179–183

```
181 Объявляет — TGuardedInt CheckedOther{ Other };
182 Возвращает !ComparisonValid(CheckedOther) || Value < CheckedOther.Value
```

<a id="sym-1219068"></a>

## TGuardedInt::InvalidOrLessOrEqual

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 187 · function

```
bool TGuardedInt::InvalidOrLessOrEqual(const ValueType Other) const
```

AST · строки 187–191

```
189 Объявляет — TGuardedInt CheckedOther{ Other };
190 Возвращает !ComparisonValid(CheckedOther) || Value <= CheckedOther.Value
```

<a id="sym-1219069"></a>

## TGuardedInt::InvalidOrGreaterThan

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 195 · function

```
bool TGuardedInt::InvalidOrGreaterThan(const ValueType Other) const
```

AST · строки 195–199

```
197 Объявляет — TGuardedInt CheckedOther{ Other };
198 Возвращает !ComparisonValid(CheckedOther) || Value > CheckedOther.Value
```

<a id="sym-1219070"></a>

## TGuardedInt::InvalidOrGreaterOrEqual

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 203 · function

```
bool TGuardedInt::InvalidOrGreaterOrEqual(const ValueType Other) const
```

AST · строки 203–207

```
205 Объявляет — TGuardedInt CheckedOther{ Other };
206 Возвращает !ComparisonValid(CheckedOther) || Value >= CheckedOther.Value
```

<a id="sym-1219071"></a>

## TGuardedInt::operator -

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 212 · function

```
TGuardedInt TGuardedInt::operator -() const
```

AST · строки 212–224

```
214 Если (std::is_signed_v<IntType>)
217   Возвращает (bIsValid && Value > MinValue) ? TGuardedInt(-Value) : TGuardedInt()
219 Иначе
222   Возвращает (bIsValid && Value == 0) ? TGuardedInt(-Value) : TGuardedInt()
```

<a id="sym-1219072"></a>

## TGuardedInt::operator +

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 227 · function

```
TGuardedInt TGuardedInt::operator +(const TGuardedInt Other) const
```

AST · строки 227–239

```
230 Если (!bIsValid || !Other.bIsValid)
232   Возвращает TGuardedInt()
235 Объявляет — IntType Result;
236 Возвращает FPlatformMath::AddAndCheckForOverflow<IntType>(Value, Other.Value, Result) ? TGuardedInt(Result) : TGuardedInt()
```

<a id="sym-1219073"></a>

## TGuardedInt::operator -

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 242 · function

```
TGuardedInt TGuardedInt::operator -(const TGuardedInt Other) const
```

AST · строки 242–254

```
245 Если (!bIsValid || !Other.bIsValid)
247   Возвращает TGuardedInt()
250 Объявляет — IntType Result;
251 Возвращает FPlatformMath::SubtractAndCheckForOverflow<IntType>(Value, Other.Value, Result) ? TGuardedInt(Result) : TGuardedInt()
```

<a id="sym-1219074"></a>

## TGuardedInt::operator *

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 257 · function

```
TGuardedInt TGuardedInt::operator *(const TGuardedInt Other) const
```

AST · строки 257–269

```
260 Если (!bIsValid || !Other.bIsValid)
262   Возвращает TGuardedInt()
265 Объявляет — IntType Result;
266 Возвращает FPlatformMath::MultiplyAndCheckForOverflow<IntType>(Value, Other.Value, Result) ? TGuardedInt(Result) : TGuardedInt()
```

<a id="sym-1219075"></a>

## TGuardedInt::operator /

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 272 · function

```
TGuardedInt TGuardedInt::operator /(const TGuardedInt Other) const
```

AST · строки 272–289

```
275 Если (!bIsValid || !Other.bIsValid)
277   Возвращает TGuardedInt()
283 Если (Other.Value == 0 || (std::is_signed_v<IntType> && Value == MinValue && Other.Value == -1))
285   Возвращает TGuardedInt()
288 Возвращает TGuardedInt(Value / Other.Value)
```

<a id="sym-1219076"></a>

## TGuardedInt::operator %

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 292 · function

```
TGuardedInt TGuardedInt::operator %(const TGuardedInt Other) const
```

AST · строки 292–307

```
295 Если (!bIsValid || !Other.bIsValid)
297   Возвращает TGuardedInt()
301 Если (Other.Value == 0 || (std::is_signed_v<IntType> && Value == MinValue && Other.Value == -1))
303   Возвращает TGuardedInt()
306 Возвращает TGuardedInt(Value % Other.Value)
```

<a id="sym-1219077"></a>

## TGuardedInt::operator <<

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 310 · function

```
TGuardedInt TGuardedInt::operator <<(const TGuardedInt Other) const
```

AST · строки 310–349

```
313 Если (!bIsValid || !Other.bIsValid)
315   Возвращает TGuardedInt()
319 Если (Other.Value < 0 || Other.Value >= NumBits)
321   Возвращает TGuardedInt()
324 Если (std::is_signed_v<IntType>)
326   Объявляет — const int ShiftAmount = Other.Value;
341   Возвращает ((MinValue >> ShiftAmount) <= Value && Value <= (MaxValue >> ShiftAmount)) ? TGuardedInt(Value << ShiftAmount) : TGuardedInt()
343 Иначе
345   Возвращает (static_cast<IntType>(Value << Other.Value) >> Other.Value) == Value ? TGuardedInt(static_cast<IntType>(Value << Other.Value)) : TGuardedInt()
```

<a id="sym-1219078"></a>

## TGuardedInt::operator >>

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 352 · function

```
TGuardedInt TGuardedInt::operator >>(const TGuardedInt Other) const
```

AST · строки 352–368

```
355 Если (!bIsValid || !Other.bIsValid)
357   Возвращает TGuardedInt()
361 Если (Other.Value < 0 || Other.Value >= NumBits)
363   Возвращает TGuardedInt()
367 Возвращает TGuardedInt(Value >> Other.Value)
```

<a id="sym-1219079"></a>

## TGuardedInt::Abs

Source/Runtime/Core/Public/Math/GuardedInt.h, строка 371 · function

```
TGuardedInt TGuardedInt::Abs() const
```

AST · строки 371–389

```
373 Если (!bIsValid)
375   Возвращает TGuardedInt()
378 Если (std::is_signed_v<IntType>)
382   Возвращает (Value < 0) ? -*this : *this
384 Иначе
387   Возвращает TGuardedInt(Value)
```

<a id="sym-1219080"></a>

## Halton

Source/Runtime/Core/Public/Math/Halton.h, строка 9 · function

```
float Halton(int32 Index,int32 Base)
```

AST · строки 9–21

```
11 Объявляет — float Result = 0.0f;
12 Объявляет — float InvBase = 1.0f / float(Base);
13 Объявляет — float Fraction = InvBase;
14 Цикл с условием — while (Index > 0)
16   Обновляет Result операцией += с float(Index % Base) * Fraction
17   Обновляет Index операцией /= с Base
18   Обновляет Fraction операцией *= с InvBase
20 Возвращает Result
```

<a id="sym-1219081"></a>

## FUInt128::AddInternal

Source/Runtime/Core/Public/Math/Int128.h, строка 15 · function

```
uint32 FUInt128::AddInternal(uint32 A,uint32 B,uint32 & Carry)
```

AST · строки 15–20

```
17 Объявляет — uint64 Result = (uint64)A + (uint64)B + (uint64)Carry;
18 Записывает в Carry значение (Result >> 32) & 1
19 Возвращает (uint32)Result
```

<a id="sym-1219082"></a>

## FUInt128::MultiplyInternal

Source/Runtime/Core/Public/Math/Int128.h, строка 22 · function

```
uint32 FUInt128::MultiplyInternal(uint32 Multiplicand,uint32 Multiplier,uint32 & Carry)
```

AST · строки 22–28

```
24 Объявляет — uint64 Result;
25 Записывает в Result значение ((uint64)Multiplicand * (uint64)Multiplier) + (uint64)Carry
26 Записывает в Carry значение Result >> 32
27 Возвращает (uint32)Result
```

<a id="sym-1219083"></a>

## FUInt128::DivideInternal

Source/Runtime/Core/Public/Math/Int128.h, строка 30 · function

```
uint32 FUInt128::DivideInternal(uint32 Dividend,uint32 Divisor,uint32 & Remainder)
```

AST · строки 30–35

```
32 Объявляет — uint64 Value = ((uint64)Remainder << 32) | Dividend;
33 Записывает в Remainder значение Value % Divisor
34 Возвращает (uint32)(Value / Divisor)
```

<a id="sym-1219084"></a>

## FUInt128::GetQuadPart

Source/Runtime/Core/Public/Math/Int128.h, строка 39 · function

```
uint32 FUInt128::GetQuadPart(uint32 Part) const
```

AST · строки 39–50

```
41 Выбор ветви — switch (Part)
43   Ветка 3
43     Возвращает Hi >> 32
44   Ветка 2
44     Возвращает (uint32)Hi
45   Ветка 1
45     Возвращает Lo >> 32
46   Ветка 0
46     Возвращает (uint32)Lo
47   Ветка default
47     Вызывает check(0)
49 Возвращает 0
```

<a id="sym-1219085"></a>

## FUInt128::SetQuadPart

Source/Runtime/Core/Public/Math/Int128.h, строка 53 · function

```
void FUInt128::SetQuadPart(uint32 Part,uint32 Value)
```

AST · строки 53–63

```
55 Выбор ветви — switch (Part)
57   Ветка 3
57     Записывает в Hi значение (Hi & 0x00000000ffffffffull) | ((uint64)Value << 32)
57     Выходит из ближайшего цикла или switch — break;
58   Ветка 2
58     Записывает в Hi значение (Hi & 0xffffffff00000000ull) | Value
58     Выходит из ближайшего цикла или switch — break;
59   Ветка 1
59     Записывает в Lo значение (Lo & 0x00000000ffffffffull) | ((uint64)Value << 32)
59     Выходит из ближайшего цикла или switch — break;
60   Ветка 0
60     Записывает в Lo значение (Lo & 0xffffffff00000000ull) | Value
60     Выходит из ближайшего цикла или switch — break;
61   Ветка default
61     Вызывает check(0)
```

<a id="sym-1219086"></a>

## FUInt128::Zero

Source/Runtime/Core/Public/Math/Int128.h, строка 66 · function

```
UE_FORCEINLINE_HINT void FUInt128::Zero()
```

AST · строки 66–69

```
68 Записывает в Hi значение Lo = 0
```

<a id="sym-1219087"></a>

## FUInt128::Set

Source/Runtime/Core/Public/Math/Int128.h, строка 72 · function

```
void FUInt128::Set(uint64 InHi,uint64 InLo)
```

AST · строки 72–76

```
74 Записывает в Hi значение InHi
75 Записывает в Lo значение InLo
```

<a id="sym-1219088"></a>

## FUInt128::FUInt128

Source/Runtime/Core/Public/Math/Int128.h, строка 79 · prototype

```
UE_FORCEINLINE_HINT FUInt128::FUInt128(const FUInt128 &)
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1219089"></a>

## FUInt128::FUInt128

Source/Runtime/Core/Public/Math/Int128.h, строка 80 · prototype

```
UE_FORCEINLINE_HINT FUInt128::FUInt128(FUInt128 &&)
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1219090"></a>

## FUInt128::operator =

Source/Runtime/Core/Public/Math/Int128.h, строка 81 · prototype

```
UE_FORCEINLINE_HINT FUInt128 & FUInt128::operator =(FUInt128 const &)
```

Явное объявление · строки 81–81

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1219091"></a>

## FUInt128::operator =

Source/Runtime/Core/Public/Math/Int128.h, строка 82 · prototype

```
UE_FORCEINLINE_HINT FUInt128 & FUInt128::operator =(FUInt128 &&)
```

Явное объявление · строки 82–82

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1219092"></a>

## FUInt128::FUInt128

Source/Runtime/Core/Public/Math/Int128.h, строка 85 · function

```
FUInt128::FUInt128()
```

AST · строки 85–88

```
86 Инициализирует — : Hi(0) , Lo(0)
88 Пустое тело функции.
```

<a id="sym-1219093"></a>

## FUInt128::FUInt128

Source/Runtime/Core/Public/Math/Int128.h, строка 91 · function

```
FUInt128::FUInt128(uint64 A)
```

AST · строки 91–94

```
92 Инициализирует — : Hi(0) , Lo(A)
94 Пустое тело функции.
```

<a id="sym-1219094"></a>

## FUInt128::FUInt128

Source/Runtime/Core/Public/Math/Int128.h, строка 97 · function

```
FUInt128::FUInt128(uint64 A,uint64 B)
```

AST · строки 97–100

```
98 Инициализирует — : Hi(A) , Lo(B)
100 Пустое тело функции.
```

<a id="sym-1219095"></a>

## FUInt128::FUInt128

Source/Runtime/Core/Public/Math/Int128.h, строка 103 · function

```
FUInt128::FUInt128(uint32 A,uint32 B,uint32 C,uint32 D)
```

AST · строки 103–106

```
104 Инициализирует — : Hi(((uint64)A << 32) | B) , Lo(((uint64)C << 32) | D)
106 Пустое тело функции.
```

<a id="sym-1219096"></a>

## FUInt128::IsGreater

Source/Runtime/Core/Public/Math/Int128.h, строка 109 · function

```
bool FUInt128::IsGreater(const FUInt128 & Other) const
```

AST · строки 109–116

```
111 Если (Hi == Other.Hi)
113   Возвращает Lo > Other.Lo
115 Возвращает Hi > Other.Hi
```

<a id="sym-1219097"></a>

## FUInt128::IsGreaterOrEqual

Source/Runtime/Core/Public/Math/Int128.h, строка 119 · function

```
bool FUInt128::IsGreaterOrEqual(const FUInt128 & Other) const
```

AST · строки 119–126

```
121 Если (Hi == Other.Hi)
123   Возвращает Lo >= Other.Lo
125 Возвращает Hi >= Other.Hi
```

<a id="sym-1219098"></a>

## FUInt128::IsLess

Source/Runtime/Core/Public/Math/Int128.h, строка 129 · function

```
bool FUInt128::IsLess(const FUInt128 & Other) const
```

AST · строки 129–136

```
131 Если (Hi == Other.Hi)
133   Возвращает Lo < Other.Lo
135 Возвращает Hi < Other.Hi
```

<a id="sym-1219099"></a>

## FUInt128::IsLessOrEqual

Source/Runtime/Core/Public/Math/Int128.h, строка 139 · function

```
bool FUInt128::IsLessOrEqual(const FUInt128 & Other) const
```

AST · строки 139–146

```
141 Если (Hi == Other.Hi)
143   Возвращает Lo <= Other.Lo
145 Возвращает Hi <= Other.Hi
```

<a id="sym-1219100"></a>

## FUInt128::IsEqual

Source/Runtime/Core/Public/Math/Int128.h, строка 149 · function

```
UE_FORCEINLINE_HINT bool FUInt128::IsEqual(const FUInt128 & Other) const
```

AST · строки 149–152

```
151 Возвращает (Hi == Other.Hi) && (Lo == Other.Lo)
```

<a id="sym-1219101"></a>

## FUInt128::Add

Source/Runtime/Core/Public/Math/Int128.h, строка 155 · function

```
FUInt128 FUInt128::Add(uint32 Value)
```

AST · строки 155–165

```
157 Объявляет — uint32 Carry = 0;
159 Объявляет — FUInt128 Result;
160 Вызывает Result.SetQuadPart(0, AddInternal(GetQuadPart(0), Value, Carry))
161 Вызывает Result.SetQuadPart(1, AddInternal(GetQuadPart(1), 0, Carry))
162 Вызывает Result.SetQuadPart(2, AddInternal(GetQuadPart(2), 0, Carry))
163 Вызывает Result.SetQuadPart(3, AddInternal(GetQuadPart(3), 0, Carry))
164 Возвращает Result
```

<a id="sym-1219102"></a>

## FUInt128::Sub

Source/Runtime/Core/Public/Math/Int128.h, строка 168 · function

```
FUInt128 FUInt128::Sub(uint32 Value)
```

AST · строки 168–181

```
170 Объявляет — uint32 Carry = 0;
172 Объявляет — uint32 AddValue = ~Value + 1;
173 Объявляет — uint32 SignExtend = (AddValue >> 31) ? ~0 : 0;
175 Объявляет — FUInt128 Result;
176 Вызывает Result.SetQuadPart(0, AddInternal(GetQuadPart(0), AddValue, Carry))
177 Вызывает Result.SetQuadPart(1, AddInternal(GetQuadPart(1), SignExtend, Carry))
178 Вызывает Result.SetQuadPart(2, AddInternal(GetQuadPart(2), SignExtend, Carry))
179 Вызывает Result.SetQuadPart(3, AddInternal(GetQuadPart(3), SignExtend, Carry))
180 Возвращает Result
```

<a id="sym-1219103"></a>

## FUInt128::Multiply

Source/Runtime/Core/Public/Math/Int128.h, строка 184 · function

```
FUInt128 FUInt128::Multiply(uint32 Multiplier)
```

AST · строки 184–194

```
186 Объявляет — uint32 Carry = 0;
188 Объявляет — FUInt128 Result;
189 Вызывает Result.SetQuadPart(0, MultiplyInternal(GetQuadPart(0), Multiplier, Carry))
190 Вызывает Result.SetQuadPart(1, MultiplyInternal(GetQuadPart(1), Multiplier, Carry))
191 Вызывает Result.SetQuadPart(2, MultiplyInternal(GetQuadPart(2), Multiplier, Carry))
192 Вызывает Result.SetQuadPart(3, MultiplyInternal(GetQuadPart(3), Multiplier, Carry))
193 Возвращает Result
```

<a id="sym-1219104"></a>

## FUInt128::Divide

Source/Runtime/Core/Public/Math/Int128.h, строка 197 · function

```
FUInt128 FUInt128::Divide(uint32 Divisor,uint32 & Remainder)
```

AST · строки 197–207

```
199 Записывает в Remainder значение 0
201 Объявляет — FUInt128 Result;
202 Вызывает Result.SetQuadPart(3, DivideInternal(GetQuadPart(3), Divisor, Remainder))
203 Вызывает Result.SetQuadPart(2, DivideInternal(GetQuadPart(2), Divisor, Remainder))
204 Вызывает Result.SetQuadPart(1, DivideInternal(GetQuadPart(1), Divisor, Remainder))
205 Вызывает Result.SetQuadPart(0, DivideInternal(GetQuadPart(0), Divisor, Remainder))
206 Возвращает Result
```

<a id="sym-1219105"></a>

## FUInt128::operator >

Source/Runtime/Core/Public/Math/Int128.h, строка 212 · function

```
UE_FORCEINLINE_HINT bool FUInt128::operator >(const FUInt128 & Other) const
```

Возвращает результат IsGreater с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает IsGreater(Other)
```

<a id="sym-1219106"></a>

## FUInt128::operator >=

Source/Runtime/Core/Public/Math/Int128.h, строка 217 · function

```
UE_FORCEINLINE_HINT bool FUInt128::operator >=(const FUInt128 & Other) const
```

Возвращает результат IsGreaterOrEqual с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает IsGreaterOrEqual(Other)
```

<a id="sym-1219107"></a>

## FUInt128::operator ==

Source/Runtime/Core/Public/Math/Int128.h, строка 222 · function

```
UE_FORCEINLINE_HINT bool FUInt128::operator ==(const FUInt128 & Other) const
```

Возвращает результат IsEqual с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает IsEqual(Other)
```

<a id="sym-1219108"></a>

## FUInt128::operator <

Source/Runtime/Core/Public/Math/Int128.h, строка 227 · function

```
UE_FORCEINLINE_HINT bool FUInt128::operator <(const FUInt128 & Other) const
```

Возвращает результат IsLess с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает IsLess(Other)
```

<a id="sym-1219109"></a>

## FUInt128::operator <=

Source/Runtime/Core/Public/Math/Int128.h, строка 232 · function

```
UE_FORCEINLINE_HINT bool FUInt128::operator <=(const FUInt128 & Other) const
```

Возвращает результат IsLessOrEqual с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает IsLessOrEqual(Other)
```

<a id="sym-1219110"></a>

## FUInt128::IsZero

Source/Runtime/Core/Public/Math/Int128.h, строка 237 · function

```
UE_FORCEINLINE_HINT bool FUInt128::IsZero() const
```

AST · строки 237–240

```
239 Возвращает !(Hi | Lo)
```

<a id="sym-1219111"></a>

## FUInt128::IsGreaterThanZero

Source/Runtime/Core/Public/Math/Int128.h, строка 242 · function

```
UE_FORCEINLINE_HINT bool FUInt128::IsGreaterThanZero() const
```

AST · строки 242–245

```
244 Возвращает !IsZero()
```

<a id="sym-1219112"></a>

## FUInt128::operator +=

Source/Runtime/Core/Public/Math/Int128.h, строка 250 · function

```
FUInt128 & FUInt128::operator +=(uint32 Other)
```

Границы Ctags · строки 250–254

```
252 Записывает в *this значение Add(Other)
253 Возвращает *this
```

<a id="sym-1219113"></a>

## FUInt128::operator -=

Source/Runtime/Core/Public/Math/Int128.h, строка 256 · function

```
FUInt128 & FUInt128::operator -=(uint32 Other)
```

Границы Ctags · строки 256–260

```
258 Записывает в *this значение Sub(Other)
259 Возвращает *this
```

<a id="sym-1219114"></a>

## FUInt128::operator *=

Source/Runtime/Core/Public/Math/Int128.h, строка 262 · function

```
FUInt128 & FUInt128::operator *=(uint32 Other)
```

Границы Ctags · строки 262–266

```
264 Записывает в *this значение Multiply(Other)
265 Возвращает *this
```

<a id="sym-1219115"></a>

## FUInt128::operator /=

Source/Runtime/Core/Public/Math/Int128.h, строка 268 · function

```
FUInt128 & FUInt128::operator /=(uint32 Other)
```

Границы Ctags · строки 268–273

```
270 Объявляет — uint32 Remainder;
271 Записывает в *this значение Divide(Other, Remainder)
272 Возвращает *this
```

<a id="sym-1219116"></a>

## operator <<

Source/Runtime/Core/Public/Math/Int128.h, строка 278 · function

```
FArchive & operator <<(FArchive & Ar,FUInt128 & Value)
```

Границы Ctags · строки 278–281

```
280 Возвращает Ar << Value.Hi << Value.Lo
```

<a id="sym-1219117"></a>

## FUInt128::operator uint64

Source/Runtime/Core/Public/Math/Int128.h, строка 286 · function

```
FUInt128::operator uint64() const
```

Границы Ctags · строки 286–290

```
288 Вызывает check(Hi == 0)
289 Возвращает Lo
```

<a id="sym-1219118"></a>

## UE::Math::TIntPoint::TIntPoint

Source/Runtime/Core/Public/Math/IntPoint.h, строка 51 · prototype

```
UE::Math::TIntPoint::TIntPoint()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1219119"></a>

## UE::Math::TIntPoint::TIntPoint

Source/Runtime/Core/Public/Math/IntPoint.h, строка 59 · function

```
UE::Math::TIntPoint::TIntPoint(IntType InX,IntType InY)
```

AST · строки 59–63

```
60 Инициализирует — : X(InX) , Y(InY)
62 Пустое тело функции.
```

<a id="sym-1219120"></a>

## UE::Math::TIntPoint::TIntPoint

Source/Runtime/Core/Public/Math/IntPoint.h, строка 71 · function

```
UE::Math::TIntPoint::TIntPoint(IntType InXY)
```

AST · строки 71–75

```
72 Инициализирует — : X(InXY) , Y(InXY)
74 Пустое тело функции.
```

<a id="sym-1219121"></a>

## UE::Math::TIntPoint::TIntPoint

Source/Runtime/Core/Public/Math/IntPoint.h, строка 82 · function

```
UE::Math::TIntPoint::TIntPoint(EForceInit)
```

AST · строки 82–86

```
83 Инициализирует — : X(0) , Y(0)
85 Пустое тело функции.
```

<a id="sym-1219122"></a>

## UE::Math::TIntPoint::TIntPoint

Source/Runtime/Core/Public/Math/IntPoint.h, строка 92 · function

```
UE::Math::TIntPoint::TIntPoint(TIntPoint<OtherIntType> Other)
```

AST · строки 92–96

```
93 Инициализирует — : X(IntCastChecked<IntType>(Other.X)) , Y(IntCastChecked<IntType>(Other.Y))
95 Пустое тело функции.
```

<a id="sym-1219123"></a>

## UE::Math::TIntPoint::TIntPoint

Source/Runtime/Core/Public/Math/IntPoint.h, строка 100 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Math::TIntPoint::TIntPoint(TIntPoint &&)
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1219124"></a>

## UE::Math::TIntPoint::TIntPoint

Source/Runtime/Core/Public/Math/IntPoint.h, строка 101 · prototype

```
UE::Math::TIntPoint::TIntPoint(const TIntPoint &)
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1219125"></a>

## UE::Math::TIntPoint::operator =

Source/Runtime/Core/Public/Math/IntPoint.h, строка 102 · prototype

```
TIntPoint & UE::Math::TIntPoint::operator =(TIntPoint &&)
```

Явное объявление · строки 102–102

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1219126"></a>

## UE::Math::TIntPoint::operator =

Source/Runtime/Core/Public/Math/IntPoint.h, строка 103 · prototype

```
TIntPoint & UE::Math::TIntPoint::operator =(const TIntPoint &)
```

Явное объявление · строки 103–103

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1219127"></a>

## UE::Math::TIntPoint::operator ()

Source/Runtime/Core/Public/Math/IntPoint.h, строка 112 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const IntType & UE::Math::TIntPoint::operator ()(int32 PointIndex) const
```

Границы Ctags с фрагментами · строки 112–117

```
114 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XY[PointIndex];
116 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1219128"></a>

## UE::Math::TIntPoint::operator ()

Source/Runtime/Core/Public/Math/IntPoint.h, строка 125 · function

```
IntType & UE::Math::TIntPoint::operator ()(int32 PointIndex)
```

Границы Ctags с фрагментами · строки 125–130

```
127 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XY[PointIndex];
129 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1219129"></a>

## UE::Math::TIntPoint::operator ==

Source/Runtime/Core/Public/Math/IntPoint.h, строка 138 · function

```
bool UE::Math::TIntPoint::operator ==(const TIntPoint & Other) const
```

AST · строки 138–141

```
140 Возвращает X == Other.X && Y == Other.Y
```

<a id="sym-1219130"></a>

## UE::Math::TIntPoint::operator !=

Source/Runtime/Core/Public/Math/IntPoint.h, строка 149 · function

```
bool UE::Math::TIntPoint::operator !=(const TIntPoint & Other) const
```

AST · строки 149–152

```
151 Возвращает (X != Other.X) || (Y != Other.Y)
```

<a id="sym-1219131"></a>

## UE::Math::TIntPoint::operator *=

Source/Runtime/Core/Public/Math/IntPoint.h, строка 160 · function

```
TIntPoint & UE::Math::TIntPoint::operator *=(IntType Scale)
```

Границы Ctags · строки 160–166

```
162 Обновляет X операцией *= с Scale
163 Обновляет Y операцией *= с Scale
165 Возвращает *this
```

<a id="sym-1219132"></a>

## UE::Math::TIntPoint::operator /=

Source/Runtime/Core/Public/Math/IntPoint.h, строка 174 · function

```
TIntPoint & UE::Math::TIntPoint::operator /=(IntType Divisor)
```

Границы Ctags · строки 174–180

```
176 Обновляет X операцией /= с Divisor
177 Обновляет Y операцией /= с Divisor
179 Возвращает *this
```

<a id="sym-1219133"></a>

## UE::Math::TIntPoint::operator +=

Source/Runtime/Core/Public/Math/IntPoint.h, строка 188 · function

```
TIntPoint & UE::Math::TIntPoint::operator +=(const TIntPoint & Other)
```

Границы Ctags · строки 188–194

```
190 Обновляет X операцией += с Other.X
191 Обновляет Y операцией += с Other.Y
193 Возвращает *this
```

<a id="sym-1219134"></a>

## UE::Math::TIntPoint::operator *=

Source/Runtime/Core/Public/Math/IntPoint.h, строка 202 · function

```
TIntPoint & UE::Math::TIntPoint::operator *=(const TIntPoint & Other)
```

Границы Ctags · строки 202–208

```
204 Обновляет X операцией *= с Other.X
205 Обновляет Y операцией *= с Other.Y
207 Возвращает *this
```

<a id="sym-1219135"></a>

## UE::Math::TIntPoint::operator -=

Source/Runtime/Core/Public/Math/IntPoint.h, строка 216 · function

```
TIntPoint & UE::Math::TIntPoint::operator -=(const TIntPoint & Other)
```

Границы Ctags · строки 216–222

```
218 Обновляет X операцией -= с Other.X
219 Обновляет Y операцией -= с Other.Y
221 Возвращает *this
```

<a id="sym-1219136"></a>

## UE::Math::TIntPoint::operator /=

Source/Runtime/Core/Public/Math/IntPoint.h, строка 230 · function

```
TIntPoint & UE::Math::TIntPoint::operator /=(const TIntPoint & Other)
```

Границы Ctags · строки 230–236

```
232 Обновляет X операцией /= с Other.X
233 Обновляет Y операцией /= с Other.Y
235 Возвращает *this
```

<a id="sym-1219137"></a>

## UE::Math::TIntPoint::operator *

Source/Runtime/Core/Public/Math/IntPoint.h, строка 244 · function

```
TIntPoint UE::Math::TIntPoint::operator *(IntType Scale) const
```

AST · строки 244–247

```
246 Возвращает TIntPoint(*this) *= Scale
```

<a id="sym-1219138"></a>

## UE::Math::TIntPoint::operator /

Source/Runtime/Core/Public/Math/IntPoint.h, строка 255 · function

```
TIntPoint UE::Math::TIntPoint::operator /(IntType Divisor) const
```

AST · строки 255–258

```
257 Возвращает TIntPoint(*this) /= Divisor
```

<a id="sym-1219139"></a>

## UE::Math::TIntPoint::operator +

Source/Runtime/Core/Public/Math/IntPoint.h, строка 266 · function

```
TIntPoint UE::Math::TIntPoint::operator +(const TIntPoint & Other) const
```

AST · строки 266–269

```
268 Возвращает TIntPoint(*this) += Other
```

<a id="sym-1219140"></a>

## UE::Math::TIntPoint::operator -

Source/Runtime/Core/Public/Math/IntPoint.h, строка 277 · function

```
TIntPoint UE::Math::TIntPoint::operator -(const TIntPoint & Other) const
```

AST · строки 277–280

```
279 Возвращает TIntPoint(*this) -= Other
```

<a id="sym-1219141"></a>

## UE::Math::TIntPoint::operator *

Source/Runtime/Core/Public/Math/IntPoint.h, строка 288 · function

```
TIntPoint UE::Math::TIntPoint::operator *(const TIntPoint & Other) const
```

AST · строки 288–291

```
290 Возвращает TIntPoint(*this) *= Other
```

<a id="sym-1219142"></a>

## UE::Math::TIntPoint::operator /

Source/Runtime/Core/Public/Math/IntPoint.h, строка 299 · function

```
TIntPoint UE::Math::TIntPoint::operator /(const TIntPoint & Other) const
```

AST · строки 299–302

```
301 Возвращает TIntPoint(*this) /= Other
```

<a id="sym-1219143"></a>

## UE::Math::TIntPoint::operator []

Source/Runtime/Core/Public/Math/IntPoint.h, строка 310 · function

```
IntType & UE::Math::TIntPoint::operator [](IntType Index)
```

Границы Ctags · строки 310–314

```
312 Вызывает check(Index >= 0 && Index < 2)
313 Возвращает ((Index == 0) ? X : Y)
```

<a id="sym-1219144"></a>

## UE::Math::TIntPoint::operator []

Source/Runtime/Core/Public/Math/IntPoint.h, строка 322 · function

```
IntType UE::Math::TIntPoint::operator [](IntType Index) const
```

AST · строки 322–326

```
324 Вызывает check(Index >= 0 && Index < 2)
325 Возвращает ((Index == 0) ? X : Y)
```

<a id="sym-1219145"></a>

## UE::Math::TIntPoint::ComponentMin

Source/Runtime/Core/Public/Math/IntPoint.h, строка 333 · function

```
TIntPoint UE::Math::TIntPoint::ComponentMin(const TIntPoint & Other) const
```

AST · строки 333–336

```
335 Возвращает TIntPoint(FMath::Min(X, Other.X), FMath::Min(Y, Other.Y))
```

<a id="sym-1219146"></a>

## UE::Math::TIntPoint::ComponentMax

Source/Runtime/Core/Public/Math/IntPoint.h, строка 343 · function

```
TIntPoint UE::Math::TIntPoint::ComponentMax(const TIntPoint & Other) const
```

AST · строки 343–346

```
345 Возвращает TIntPoint(FMath::Max(X, Other.X), FMath::Max(Y, Other.Y))
```

<a id="sym-1219147"></a>

## UE::Math::TIntPoint::GetMax

Source/Runtime/Core/Public/Math/IntPoint.h, строка 354 · function

```
IntType UE::Math::TIntPoint::GetMax() const
```

Возвращает результат FMath::Max с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает FMath::Max(X, Y)
```

<a id="sym-1219148"></a>

## UE::Math::TIntPoint::GetMin

Source/Runtime/Core/Public/Math/IntPoint.h, строка 365 · function

```
IntType UE::Math::TIntPoint::GetMin() const
```

Возвращает результат FMath::Min с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–368

```
367 Возвращает FMath::Min(X, Y)
```

<a id="sym-1219149"></a>

## UE::Math::TIntPoint::Size

Source/Runtime/Core/Public/Math/IntPoint.h, строка 376 · function

```
IntType UE::Math::TIntPoint::Size() const
```

AST · строки 376–381

```
378 Объявляет — int64 LocalX64 = (int64)X;
379 Объявляет — int64 LocalY64 = (int64)Y;
380 Возвращает IntType(FMath::Sqrt(double(LocalX64 * LocalX64 + LocalY64 * LocalY64)))
```

<a id="sym-1219150"></a>

## UE::Math::TIntPoint::SizeSquared

Source/Runtime/Core/Public/Math/IntPoint.h, строка 389 · function

```
IntType UE::Math::TIntPoint::SizeSquared() const
```

AST · строки 389–392

```
391 Возвращает X * X + Y * Y
```

<a id="sym-1219151"></a>

## UE::Math::TIntPoint::ToString

Source/Runtime/Core/Public/Math/IntPoint.h, строка 399 · function

```
FString UE::Math::TIntPoint::ToString() const
```

AST · строки 399–402

```
401 Возвращает FString::Printf(TEXT("X=%s Y=%s"), *LexToString(X), *LexToString(Y))
```

<a id="sym-1219152"></a>

## UE::Math::TIntPoint::InitFromString

Source/Runtime/Core/Public/Math/IntPoint.h, строка 411 · function

```
bool UE::Math::TIntPoint::InitFromString(const FString & InSourceString)
```

AST · строки 411–419

```
413 Записывает в X значение Y = 0
416 Объявляет — const bool bSuccessful = FParse::Value(*InSourceString, TEXT("X="), X) && FParse::Value(*InSourceString, TEXT("Y="), Y);
418 Возвращает bSuccessful
```

<a id="sym-1219153"></a>

## UE::Math::TIntPoint::DivideAndRoundUp

Source/Runtime/Core/Public/Math/IntPoint.h, строка 429 · function

```
TIntPoint UE::Math::TIntPoint::DivideAndRoundUp(TIntPoint lhs,IntType Divisor)
```

AST · строки 429–432

```
431 Возвращает TIntPoint(FMath::DivideAndRoundUp(lhs.X, Divisor), FMath::DivideAndRoundUp(lhs.Y, Divisor))
```

<a id="sym-1219154"></a>

## UE::Math::TIntPoint::DivideAndRoundUp

Source/Runtime/Core/Public/Math/IntPoint.h, строка 434 · function

```
TIntPoint UE::Math::TIntPoint::DivideAndRoundUp(TIntPoint lhs,TIntPoint Divisor)
```

AST · строки 434–437

```
436 Возвращает TIntPoint(FMath::DivideAndRoundUp(lhs.X, Divisor.X), FMath::DivideAndRoundUp(lhs.Y, Divisor.Y))
```

<a id="sym-1219155"></a>

## UE::Math::TIntPoint::DivideAndRoundDown

Source/Runtime/Core/Public/Math/IntPoint.h, строка 447 · function

```
TIntPoint UE::Math::TIntPoint::DivideAndRoundDown(TIntPoint lhs,IntType Divisor)
```

AST · строки 447–450

```
449 Возвращает TIntPoint(FMath::DivideAndRoundDown(lhs.X, Divisor), FMath::DivideAndRoundDown(lhs.Y, Divisor))
```

<a id="sym-1219156"></a>

## UE::Math::TIntPoint::DivideAndRoundDown

Source/Runtime/Core/Public/Math/IntPoint.h, строка 452 · function

```
TIntPoint UE::Math::TIntPoint::DivideAndRoundDown(TIntPoint lhs,TIntPoint Divisor)
```

AST · строки 452–455

```
454 Возвращает TIntPoint(FMath::DivideAndRoundDown(lhs.X, Divisor.X), FMath::DivideAndRoundDown(lhs.Y, Divisor.Y))
```

<a id="sym-1219157"></a>

## UE::Math::TIntPoint::Num

Source/Runtime/Core/Public/Math/IntPoint.h, строка 462 · function

```
int32 UE::Math::TIntPoint::Num()
```

AST · строки 462–465

```
464 Возвращает 2
```

<a id="sym-1219158"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/IntPoint.h, строка 474 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TIntPoint & Point)
```

Границы Ctags · строки 474–477

```
476 Возвращает Ar << Point.X << Point.Y
```

<a id="sym-1219159"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/IntPoint.h, строка 485 · function

```
void UE::Math::operator <<(FStructuredArchive::FSlot Slot,TIntPoint & Point)
```

AST · строки 485–489

```
487 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
488 Операция — Record << SA_VALUE(TEXT("X"), Point.X) << SA_VALUE(TEXT("Y"), Point.Y)
```

<a id="sym-1219160"></a>

## UE::Math::TIntPoint::Serialize

Source/Runtime/Core/Public/Math/IntPoint.h, строка 497 · function

```
bool UE::Math::TIntPoint::Serialize(FArchive & Ar)
```

AST · строки 497–501

```
499 Операция — Ar << *this
500 Возвращает true
```

<a id="sym-1219161"></a>

## UE::Math::TIntPoint::SerializeFromMismatchedTag

Source/Runtime/Core/Public/Math/IntPoint.h, строка 503 · function

```
bool UE::Math::TIntPoint::SerializeFromMismatchedTag(FName StructTag,FArchive & Ar)
```

AST · строки 503–526

```
505 Если (std::is_same_v<IntType, int32>)
507   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, IntPoint, Int32Point, Int64Point)
509 Иначе
509   Если (std::is_same_v<IntType, int64>)
511     Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, IntPoint, Int64Point, Int32Point)
513   Иначе
513     Если (std::is_same_v<IntType, uint32>)
515       Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, UintPoint, Uint32Point, Uint64Point)
517     Иначе
517       Если (std::is_same_v<IntType, uint64>)
519         Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, UintPoint, Uint64Point, Uint32Point)
521       Иначе
523         Операция — static_assert(sizeof(IntType) == 0, "Unimplemented");
524         Возвращает false
```

<a id="sym-1219162"></a>

## UE::Math::TIntPoint::NoneValue

Source/Runtime/Core/Public/Math/IntPoint.h, строка 533 · prototype

```
const TIntPoint<IntType> UE::Math::TIntPoint::NoneValue(static_cast<IntType> (INDEX_NONE),static_cast<IntType> (INDEX_NONE))
```

Реализация для этой записи пока не установлена.

<a id="sym-1219163"></a>

## UE::Math::GetTypeHash

Source/Runtime/Core/Public/Math/IntPoint.h, строка 536 · function

```
uint32 UE::Math::GetTypeHash(const TIntPoint<IntType> & InPoint)
```

AST · строки 536–539

```
538 Возвращает HashCombine(::GetTypeHash(InPoint.X), ::GetTypeHash(InPoint.Y))
```

<a id="sym-1219164"></a>

## UE::Math::TIntPoint::ToString

Source/Runtime/Core/Public/Math/IntPoint.h, строка 542 · function

```
FString UE::Math::TIntPoint::ToString() const
```

AST · строки 542–545

```
544 Возвращает FString::Printf(TEXT("X=%lld Y=%lld"), X, Y)
```

<a id="sym-1219165"></a>

## UE::Math::TIntPoint::ToString

Source/Runtime/Core/Public/Math/IntPoint.h, строка 548 · function

```
FString UE::Math::TIntPoint::ToString() const
```

AST · строки 548–551

```
550 Возвращает FString::Printf(TEXT("X=%d Y=%d"), X, Y)
```

<a id="sym-1219166"></a>

## UE::Math::TIntPoint::ToString

Source/Runtime/Core/Public/Math/IntPoint.h, строка 554 · function

```
FString UE::Math::TIntPoint::ToString() const
```

AST · строки 554–557

```
556 Возвращает FString::Printf(TEXT("X=%d Y=%d"), X, Y)
```

<a id="sym-1219167"></a>

## UE::Math::TIntPoint::ToString

Source/Runtime/Core/Public/Math/IntPoint.h, строка 560 · function

```
FString UE::Math::TIntPoint::ToString() const
```

AST · строки 560–563

```
562 Возвращает FString::Printf(TEXT("X=%d Y=%d"), X, Y)
```

<a id="sym-1219168"></a>

## UE::Math::TIntPoint::ToString

Source/Runtime/Core/Public/Math/IntPoint.h, строка 566 · function

```
FString UE::Math::TIntPoint::ToString() const
```

AST · строки 566–569

```
568 Возвращает FString::Printf(TEXT("X=%llu Y=%llu"), X, Y)
```

<a id="sym-1219169"></a>

## UE::Math::TIntPoint::ToString

Source/Runtime/Core/Public/Math/IntPoint.h, строка 572 · function

```
FString UE::Math::TIntPoint::ToString() const
```

AST · строки 572–575

```
574 Возвращает FString::Printf(TEXT("X=%u Y=%u"), X, Y)
```

<a id="sym-1219170"></a>

## UE::Math::TIntPoint::ToString

Source/Runtime/Core/Public/Math/IntPoint.h, строка 578 · function

```
FString UE::Math::TIntPoint::ToString() const
```

AST · строки 578–581

```
580 Возвращает FString::Printf(TEXT("X=%u Y=%u"), X, Y)
```

<a id="sym-1219171"></a>

## UE::Math::TIntPoint::ToString

Source/Runtime/Core/Public/Math/IntPoint.h, строка 584 · function

```
FString UE::Math::TIntPoint::ToString() const
```

AST · строки 584–587

```
586 Возвращает FString::Printf(TEXT("X=%u Y=%u"), X, Y)
```

<a id="sym-1219172"></a>

## UE::Math::TIntRect::TIntRect

Source/Runtime/Core/Public/Math/IntRect.h, строка 45 · function

```
UE::Math::TIntRect::TIntRect()
```

AST · строки 45–48

```
46 Инициализирует — : Min(ForceInit) , Max(ForceInit)
48 Пустое тело функции.
```

<a id="sym-1219173"></a>

## UE::Math::TIntRect::TIntRect

Source/Runtime/Core/Public/Math/IntRect.h, строка 60 · function

```
UE::Math::TIntRect::TIntRect(IntType X0,IntType Y0,IntType X1,IntType Y1)
```

AST · строки 60–64

```
61 Инициализирует — : Min(X0, Y0) , Max(X1, Y1)
63 Пустое тело функции.
```

<a id="sym-1219174"></a>

## UE::Math::TIntRect::TIntRect

Source/Runtime/Core/Public/Math/IntRect.h, строка 72 · function

```
UE::Math::TIntRect::TIntRect(IntPointType InMin,IntPointType InMax)
```

AST · строки 72–76

```
73 Инициализирует — : Min(InMin) , Max(InMax)
75 Пустое тело функции.
```

<a id="sym-1219175"></a>

## UE::Math::TIntRect::TIntRect

Source/Runtime/Core/Public/Math/IntRect.h, строка 78 · function

```
UE::Math::TIntRect::TIntRect(const TIntRect & Other)
```

AST · строки 78–81

```
80 Записывает в *this значение Other
```

<a id="sym-1219176"></a>

## UE::Math::TIntRect::operator =

Source/Runtime/Core/Public/Math/IntRect.h, строка 83 · function

```
TIntRect & UE::Math::TIntRect::operator =(const TIntRect & Other)
```

Границы Ctags · строки 83–88

```
85 Записывает в Min значение Other.Min
86 Записывает в Max значение Other.Max
87 Возвращает *this
```

<a id="sym-1219177"></a>

## UE::Math::TIntRect::TIntRect

Source/Runtime/Core/Public/Math/IntRect.h, строка 94 · function

```
UE::Math::TIntRect::TIntRect(TIntRect<OtherIntType> Other)
```

AST · строки 94–98

```
95 Инициализирует — : Min(IntPointType(Other.Min)) , Max(IntPointType(Other.Max))
97 Пустое тело функции.
```

<a id="sym-1219178"></a>

## UE::Math::TIntRect::operator ()

Source/Runtime/Core/Public/Math/IntRect.h, строка 106 · function

```
const TIntRect & UE::Math::TIntRect::operator ()(int32 PointIndex) const
```

Границы Ctags с фрагментами · строки 106–111

```
108 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MinMax[PointIndex];
110 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1219179"></a>

## UE::Math::TIntRect::operator ()

Source/Runtime/Core/Public/Math/IntRect.h, строка 119 · function

```
TIntRect & UE::Math::TIntRect::operator ()(int32 PointIndex)
```

Границы Ctags с фрагментами · строки 119–124

```
121 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MinMax[PointIndex];
123 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1219180"></a>

## UE::Math::TIntRect::operator ==

Source/Runtime/Core/Public/Math/IntRect.h, строка 132 · function

```
bool UE::Math::TIntRect::operator ==(const TIntRect & Other) const
```

AST · строки 132–135

```
134 Возвращает Min == Other.Min && Max == Other.Max
```

<a id="sym-1219181"></a>

## UE::Math::TIntRect::operator !=

Source/Runtime/Core/Public/Math/IntRect.h, строка 143 · function

```
bool UE::Math::TIntRect::operator !=(const TIntRect & Other) const
```

AST · строки 143–146

```
145 Возвращает Min != Other.Min || Max != Other.Max
```

<a id="sym-1219182"></a>

## UE::Math::TIntRect::operator *=

Source/Runtime/Core/Public/Math/IntRect.h, строка 154 · function

```
TIntRect & UE::Math::TIntRect::operator *=(IntType Scale)
```

Границы Ctags · строки 154–160

```
156 Обновляет Min операцией *= с Scale
157 Обновляет Max операцией *= с Scale
159 Возвращает *this
```

<a id="sym-1219183"></a>

## UE::Math::TIntRect::operator +=

Source/Runtime/Core/Public/Math/IntRect.h, строка 168 · function

```
TIntRect & UE::Math::TIntRect::operator +=(const IntPointType & Point)
```

Границы Ctags · строки 168–174

```
170 Обновляет Min операцией += с Point
171 Обновляет Max операцией += с Point
173 Возвращает *this
```

<a id="sym-1219184"></a>

## UE::Math::TIntRect::operator -=

Source/Runtime/Core/Public/Math/IntRect.h, строка 182 · function

```
TIntRect & UE::Math::TIntRect::operator -=(const IntPointType & Point)
```

Границы Ctags · строки 182–188

```
184 Обновляет Min операцией -= с Point
185 Обновляет Max операцией -= с Point
187 Возвращает *this
```

<a id="sym-1219185"></a>

## UE::Math::TIntRect::operator *

Source/Runtime/Core/Public/Math/IntRect.h, строка 196 · function

```
TIntRect UE::Math::TIntRect::operator *(IntType Scale) const
```

Возвращает результат TIntRect с аргументами Min * Scale, Max * Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает TIntRect(Min * Scale, Max * Scale)
```

<a id="sym-1219186"></a>

## UE::Math::TIntRect::operator /

Source/Runtime/Core/Public/Math/IntRect.h, строка 207 · function

```
TIntRect UE::Math::TIntRect::operator /(IntType Div) const
```

Возвращает результат TIntRect с аргументами Min / Div, Max / Div. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает TIntRect(Min / Div, Max / Div)
```

<a id="sym-1219187"></a>

## UE::Math::TIntRect::operator +

Source/Runtime/Core/Public/Math/IntRect.h, строка 218 · function

```
TIntRect UE::Math::TIntRect::operator +(const IntPointType & Point) const
```

Возвращает результат TIntRect с аргументами Min + Point, Max + Point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает TIntRect(Min + Point, Max + Point)
```

<a id="sym-1219188"></a>

## UE::Math::TIntRect::operator /

Source/Runtime/Core/Public/Math/IntRect.h, строка 229 · function

```
TIntRect UE::Math::TIntRect::operator /(const IntPointType & Point) const
```

Возвращает результат TIntRect с аргументами Min / Point, Max / Point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает TIntRect(Min / Point, Max / Point)
```

<a id="sym-1219189"></a>

## UE::Math::TIntRect::operator -

Source/Runtime/Core/Public/Math/IntRect.h, строка 240 · function

```
TIntRect UE::Math::TIntRect::operator -(const IntPointType & Point) const
```

Возвращает результат TIntRect с аргументами Min - Point, Max - Point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает TIntRect(Min - Point, Max - Point)
```

<a id="sym-1219190"></a>

## UE::Math::TIntRect::operator +

Source/Runtime/Core/Public/Math/IntRect.h, строка 251 · function

```
TIntRect UE::Math::TIntRect::operator +(const TIntRect & Other) const
```

Возвращает результат TIntRect с аргументами Min + Other.Min, Max + Other.Max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает TIntRect(Min + Other.Min, Max + Other.Max)
```

<a id="sym-1219191"></a>

## UE::Math::TIntRect::operator -

Source/Runtime/Core/Public/Math/IntRect.h, строка 262 · function

```
TIntRect UE::Math::TIntRect::operator -(const TIntRect & Other) const
```

Возвращает результат TIntRect с аргументами Min - Other.Min, Max - Other.Max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает TIntRect(Min - Other.Min, Max - Other.Max)
```

<a id="sym-1219192"></a>

## UE::Math::TIntRect::Area

Source/Runtime/Core/Public/Math/IntRect.h, строка 272 · function

```
IntType UE::Math::TIntRect::Area() const
```

AST · строки 272–275

```
274 Возвращает (Max.X - Min.X) * (Max.Y - Min.Y)
```

<a id="sym-1219193"></a>

## UE::Math::TIntRect::Bottom

Source/Runtime/Core/Public/Math/IntRect.h, строка 284 · function

```
TIntRect UE::Math::TIntRect::Bottom(IntType InHeight) const
```

AST · строки 284–287

```
286 Возвращает TIntRect(Min.X, FMath::Max(Min.Y, Max.Y - InHeight), Max.X, Max.Y)
```

<a id="sym-1219194"></a>

## UE::Math::TIntRect::Clip

Source/Runtime/Core/Public/Math/IntRect.h, строка 294 · function

```
void UE::Math::TIntRect::Clip(const TIntRect & R)
```

AST · строки 294–304

```
296 Записывает в Min.X значение FMath::Max<IntType>(Min.X, R.Min.X)
297 Записывает в Min.Y значение FMath::Max<IntType>(Min.Y, R.Min.Y)
298 Записывает в Max.X значение FMath::Min<IntType>(Max.X, R.Max.X)
299 Записывает в Max.Y значение FMath::Min<IntType>(Max.Y, R.Max.Y)
302 Записывает в Max.X значение FMath::Max<IntType>(Min.X, Max.X)
303 Записывает в Max.Y значение FMath::Max<IntType>(Min.Y, Max.Y)
```

<a id="sym-1219195"></a>

## UE::Math::TIntRect::Union

Source/Runtime/Core/Public/Math/IntRect.h, строка 307 · function

```
void UE::Math::TIntRect::Union(const TIntRect & R)
```

AST · строки 307–313

```
309 Записывает в Min.X значение FMath::Min<IntType>(Min.X, R.Min.X)
310 Записывает в Min.Y значение FMath::Min<IntType>(Min.Y, R.Min.Y)
311 Записывает в Max.X значение FMath::Max<IntType>(Max.X, R.Max.X)
312 Записывает в Max.Y значение FMath::Max<IntType>(Max.Y, R.Max.Y)
```

<a id="sym-1219196"></a>

## UE::Math::TIntRect::Intersect

Source/Runtime/Core/Public/Math/IntRect.h, строка 324 · function

```
bool UE::Math::TIntRect::Intersect(const TIntRect & Other) const
```

AST · строки 324–327

```
326 Возвращает Other.Min.X < Max.X && Other.Max.X > Min.X && Other.Min.Y < Max.Y && Other.Max.Y > Min.Y
```

<a id="sym-1219197"></a>

## UE::Math::TIntRect::Contains

Source/Runtime/Core/Public/Math/IntRect.h, строка 338 · function

```
bool UE::Math::TIntRect::Contains(IntPointType P) const
```

AST · строки 338–341

```
340 Возвращает P.X >= Min.X && P.X < Max.X&& P.Y >= Min.Y && P.Y < Max.Y
```

<a id="sym-1219198"></a>

## UE::Math::TIntRect::Contains

Source/Runtime/Core/Public/Math/IntRect.h, строка 346 · function

```
bool UE::Math::TIntRect::Contains(const FIntRect & Other) const
```

AST · строки 346–350

```
348 Возвращает Other.Min.X >= Min.X && Other.Max.X <= Max.X && Other.Min.Y >= Min.Y && Other.Max.Y <= Max.Y
```

<a id="sym-1219199"></a>

## UE::Math::TIntRect::GetCenterAndExtents

Source/Runtime/Core/Public/Math/IntRect.h, строка 358 · function

```
void UE::Math::TIntRect::GetCenterAndExtents(IntPointType & OutCenter,IntPointType & OutExtent) const
```

AST · строки 358–365

```
360 Записывает в OutExtent.X значение (Max.X - Min.X) / 2
361 Записывает в OutExtent.Y значение (Max.Y - Min.Y) / 2
363 Записывает в OutCenter.X значение Min.X + OutExtent.X
364 Записывает в OutCenter.Y значение Min.Y + OutExtent.Y
```

<a id="sym-1219200"></a>

## UE::Math::TIntRect::Height

Source/Runtime/Core/Public/Math/IntRect.h, строка 372 · function

```
IntType UE::Math::TIntRect::Height() const
```

AST · строки 372–375

```
374 Возвращает (Max.Y - Min.Y)
```

<a id="sym-1219201"></a>

## UE::Math::TIntRect::InflateRect

Source/Runtime/Core/Public/Math/IntRect.h, строка 383 · function

```
void UE::Math::TIntRect::InflateRect(IntType Amount)
```

AST · строки 383–389

```
385 Обновляет Min.X операцией -= с Amount
386 Обновляет Min.Y операцией -= с Amount
387 Обновляет Max.X операцией += с Amount
388 Обновляет Max.Y операцией += с Amount
```

<a id="sym-1219202"></a>

## UE::Math::TIntRect::Include

Source/Runtime/Core/Public/Math/IntRect.h, строка 395 · function

```
void UE::Math::TIntRect::Include(IntPointType Point)
```

AST · строки 395–401

```
397 Записывает в Min.X значение FMath::Min(Min.X, Point.X)
398 Записывает в Min.Y значение FMath::Min(Min.Y, Point.Y)
399 Записывает в Max.X значение FMath::Max(Max.X, Point.X)
400 Записывает в Max.Y значение FMath::Max(Max.Y, Point.Y)
```

<a id="sym-1219203"></a>

## UE::Math::TIntRect::Inner

Source/Runtime/Core/Public/Math/IntRect.h, строка 409 · function

```
TIntRect UE::Math::TIntRect::Inner(IntPointType Shrink) const
```

Возвращает результат TIntRect с аргументами Min + Shrink, Max - Shrink. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает TIntRect(Min + Shrink, Max - Shrink)
```

<a id="sym-1219204"></a>

## UE::Math::TIntRect::Right

Source/Runtime/Core/Public/Math/IntRect.h, строка 419 · function

```
TIntRect UE::Math::TIntRect::Right(IntType InWidth) const
```

AST · строки 419–422

```
421 Возвращает TIntRect(FMath::Max(Min.X, Max.X - InWidth), Min.Y, Max.X, Max.Y)
```

<a id="sym-1219205"></a>

## UE::Math::TIntRect::Scale

Source/Runtime/Core/Public/Math/IntRect.h, строка 430 · function

```
TIntRect UE::Math::TIntRect::Scale(double Fraction) const
```

AST · строки 430–442

```
432 Операция — using Vec2D = UE::Math::TVector2<double>;
433 Объявляет — const Vec2D Min2D = Vec2D((double)Min.X, (double)Min.Y) * Fraction;
434 Объявляет — const Vec2D Max2D = Vec2D((double)Max.X, (double)Max.Y) * Fraction;
436 Возвращает TIntRect( IntCastChecked<IntType>(FMath::FloorToInt64(Min2D.X)), IntCastChecked<IntType>(FMath::FloorToInt64(Min2D.Y)), IntCastChecked<IntType>(FMath::CeilToInt64(Max2D.X)), IntCastChecked<IntType>(FMath::CeilToInt64(Max2D.Y)) )
```

<a id="sym-1219206"></a>

## UE::Math::TIntRect::Size

Source/Runtime/Core/Public/Math/IntRect.h, строка 449 · function

```
IntPointType UE::Math::TIntRect::Size() const
```

Возвращает результат IntPointType с аргументами Max.X - Min.X, Max.Y - Min.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–452

```
451 Возвращает IntPointType(Max.X - Min.X, Max.Y - Min.Y)
```

<a id="sym-1219207"></a>

## UE::Math::TIntRect::ToString

Source/Runtime/Core/Public/Math/IntRect.h, строка 459 · function

```
FString UE::Math::TIntRect::ToString() const
```

AST · строки 459–462

```
461 Возвращает FString::Printf(TEXT("Min=(%s) Max=(%s)"), *Min.ToString(), *Max.ToString())
```

<a id="sym-1219208"></a>

## UE::Math::TIntRect::Width

Source/Runtime/Core/Public/Math/IntRect.h, строка 469 · function

```
IntType UE::Math::TIntRect::Width() const
```

AST · строки 469–472

```
471 Возвращает Max.X - Min.X
```

<a id="sym-1219209"></a>

## UE::Math::TIntRect::IsEmpty

Source/Runtime/Core/Public/Math/IntRect.h, строка 479 · function

```
bool UE::Math::TIntRect::IsEmpty() const
```

AST · строки 479–482

```
481 Возвращает Width() == 0 && Height() == 0
```

<a id="sym-1219210"></a>

## UE::Math::TIntRect::DivideAndRoundUp

Source/Runtime/Core/Public/Math/IntRect.h, строка 491 · function

```
TIntRect UE::Math::TIntRect::DivideAndRoundUp(TIntRect lhs,IntType Div)
```

AST · строки 491–494

```
493 Возвращает DivideAndRoundUp(lhs, IntPointType(Div, Div))
```

<a id="sym-1219211"></a>

## UE::Math::TIntRect::DivideAndRoundUp

Source/Runtime/Core/Public/Math/IntRect.h, строка 496 · function

```
TIntRect UE::Math::TIntRect::DivideAndRoundUp(TIntRect lhs,IntPointType Div)
```

AST · строки 496–499

```
498 Возвращает TIntRect(lhs.Min / Div, IntPointType::DivideAndRoundUp(lhs.Max, Div))
```

<a id="sym-1219212"></a>

## UE::Math::TIntRect::Num

Source/Runtime/Core/Public/Math/IntRect.h, строка 506 · function

```
int32 UE::Math::TIntRect::Num()
```

AST · строки 506–509

```
508 Возвращает 2
```

<a id="sym-1219213"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/IntRect.h, строка 520 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TIntRect & Rect)
```

Границы Ctags · строки 520–523

```
522 Возвращает Ar << Rect.Min.X << Rect.Min.Y << Rect.Max.X << Rect.Max.Y
```

<a id="sym-1219214"></a>

## UE::Math::GetTypeHash

Source/Runtime/Core/Public/Math/IntRect.h, строка 527 · function

```
uint32 UE::Math::GetTypeHash(const TIntRect<IntType> & InRect)
```

AST · строки 527–530

```
529 Возвращает HashCombine(GetTypeHash(InRect.Min), GetTypeHash(InRect.Max))
```

<a id="sym-1219215"></a>

## UE::Math::TIntVector3::TIntVector3

Source/Runtime/Core/Public/Math/IntVector.h, строка 53 · prototype

```
UE::Math::TIntVector3::TIntVector3()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1219216"></a>

## UE::Math::TIntVector3::TIntVector3

Source/Runtime/Core/Public/Math/IntVector.h, строка 62 · function

```
UE::Math::TIntVector3::TIntVector3(IntType InX,IntType InY,IntType InZ)
```

AST · строки 62–67

```
63 Инициализирует — : X(InX) , Y(InY) , Z(InZ)
66 Пустое тело функции.
```

<a id="sym-1219217"></a>

## UE::Math::TIntVector3::TIntVector3

Source/Runtime/Core/Public/Math/IntVector.h, строка 74 · function

```
UE::Math::TIntVector3::TIntVector3(IntType InValue)
```

AST · строки 74–79

```
75 Инициализирует — : X(InValue) , Y(InValue) , Z(InValue)
78 Пустое тело функции.
```

<a id="sym-1219218"></a>

## UE::Math::TIntVector3::TIntVector3

Source/Runtime/Core/Public/Math/IntVector.h, строка 81 · function

```
UE::Math::TIntVector3::TIntVector3(TIntVector4<IntType> Other)
```

AST · строки 81–86

```
82 Инициализирует — : X(Other.X) , Y(Other.Y) , Z(Other.Z)
85 Пустое тело функции.
```

<a id="sym-1219219"></a>

## UE::Math::TIntVector3::TIntVector3

Source/Runtime/Core/Public/Math/IntVector.h, строка 94 · prototype

```
UE::Math::TIntVector3::TIntVector3(TVector<FloatType> InVector)
```

[Разбор связанной реализации](symbols-1223.md#sym-1222526)

Комментарий исходника

```
Constructor

@param InVector float vector converted to int
```

<a id="sym-1219220"></a>

## UE::Math::TIntVector3::TIntVector3

Source/Runtime/Core/Public/Math/IntVector.h, строка 101 · function

```
UE::Math::TIntVector3::TIntVector3(EForceInit)
```

AST · строки 101–106

```
102 Инициализирует — : X(0) , Y(0) , Z(0)
105 Пустое тело функции.
```

<a id="sym-1219221"></a>

## UE::Math::TIntVector3::TIntVector3

Source/Runtime/Core/Public/Math/IntVector.h, строка 112 · function

```
UE::Math::TIntVector3::TIntVector3(TIntVector3<OtherIntType> Other)
```

AST · строки 112–117

```
113 Инициализирует — : X(IntCastChecked<IntType>(Other.X)) , Y(IntCastChecked<IntType>(Other.Y)) , Z(IntCastChecked<IntType>(Other.Z))
116 Пустое тело функции.
```

<a id="sym-1219222"></a>

## UE::Math::TIntVector3::TIntVector3

Source/Runtime/Core/Public/Math/IntVector.h, строка 121 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Math::TIntVector3::TIntVector3(TIntVector3 &&)
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1219223"></a>

## UE::Math::TIntVector3::TIntVector3

Source/Runtime/Core/Public/Math/IntVector.h, строка 122 · prototype

```
UE::Math::TIntVector3::TIntVector3(const TIntVector3 &)
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1219224"></a>

## UE::Math::TIntVector3::operator =

Source/Runtime/Core/Public/Math/IntVector.h, строка 123 · prototype

```
TIntVector3 & UE::Math::TIntVector3::operator =(TIntVector3 &&)
```

Явное объявление · строки 123–123

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1219225"></a>

## UE::Math::TIntVector3::operator =

Source/Runtime/Core/Public/Math/IntVector.h, строка 124 · prototype

```
TIntVector3 & UE::Math::TIntVector3::operator =(const TIntVector3 &)
```

Явное объявление · строки 124–124

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1219226"></a>

## UE::Math::TIntVector3::operator ()

Source/Runtime/Core/Public/Math/IntVector.h, строка 133 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const IntType & UE::Math::TIntVector3::operator ()(int32 ComponentIndex) const
```

Границы Ctags с фрагментами · строки 133–138

```
135 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XYZ[ComponentIndex];
137 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1219227"></a>

## UE::Math::TIntVector3::operator ()

Source/Runtime/Core/Public/Math/IntVector.h, строка 146 · function

```
IntType & UE::Math::TIntVector3::operator ()(int32 ComponentIndex)
```

Границы Ctags с фрагментами · строки 146–151

```
148 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XYZ[ComponentIndex];
150 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1219228"></a>

## UE::Math::TIntVector3::operator []

Source/Runtime/Core/Public/Math/IntVector.h, строка 159 · function

```
const IntType & UE::Math::TIntVector3::operator [](int32 ComponentIndex) const
```

Границы Ctags с фрагментами · строки 159–164

```
161 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XYZ[ComponentIndex];
163 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1219229"></a>

## UE::Math::TIntVector3::operator []

Source/Runtime/Core/Public/Math/IntVector.h, строка 172 · function

```
IntType & UE::Math::TIntVector3::operator [](int32 ComponentIndex)
```

Границы Ctags с фрагментами · строки 172–177

```
174 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XYZ[ComponentIndex];
176 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1219230"></a>

## UE::Math::TIntVector3::operator ==

Source/Runtime/Core/Public/Math/IntVector.h, строка 185 · function

```
bool UE::Math::TIntVector3::operator ==(const TIntVector3 & Other) const
```

AST · строки 185–188

```
187 Возвращает X == Other.X && Y == Other.Y && Z == Other.Z
```

<a id="sym-1219231"></a>

## UE::Math::TIntVector3::operator !=

Source/Runtime/Core/Public/Math/IntVector.h, строка 196 · function

```
bool UE::Math::TIntVector3::operator !=(const TIntVector3 & Other) const
```

AST · строки 196–199

```
198 Возвращает X != Other.X || Y != Other.Y || Z != Other.Z
```

<a id="sym-1219232"></a>

## UE::Math::TIntVector3::operator *=

Source/Runtime/Core/Public/Math/IntVector.h, строка 207 · function

```
TIntVector3 & UE::Math::TIntVector3::operator *=(const TIntVector3 & Other)
```

Границы Ctags · строки 207–214

```
209 Обновляет X операцией *= с Other.X
210 Обновляет Y операцией *= с Other.Y
211 Обновляет Z операцией *= с Other.Z
213 Возвращает *this
```

<a id="sym-1219233"></a>

## UE::Math::TIntVector3::operator *=

Source/Runtime/Core/Public/Math/IntVector.h, строка 222 · function

```
TIntVector3 & UE::Math::TIntVector3::operator *=(IntType Scale)
```

Границы Ctags · строки 222–229

```
224 Обновляет X операцией *= с Scale
225 Обновляет Y операцией *= с Scale
226 Обновляет Z операцией *= с Scale
228 Возвращает *this
```

<a id="sym-1219234"></a>

## UE::Math::TIntVector3::operator /=

Source/Runtime/Core/Public/Math/IntVector.h, строка 237 · function

```
TIntVector3 & UE::Math::TIntVector3::operator /=(IntType Divisor)
```

Границы Ctags · строки 237–244

```
239 Обновляет X операцией /= с Divisor
240 Обновляет Y операцией /= с Divisor
241 Обновляет Z операцией /= с Divisor
243 Возвращает *this
```

<a id="sym-1219235"></a>

## UE::Math::TIntVector3::operator %=

Source/Runtime/Core/Public/Math/IntVector.h, строка 252 · function

```
TIntVector3 & UE::Math::TIntVector3::operator %=(IntType Divisor)
```

Границы Ctags · строки 252–259

```
254 Обновляет X операцией %= с Divisor
255 Обновляет Y операцией %= с Divisor
256 Обновляет Z операцией %= с Divisor
258 Возвращает *this
```

<a id="sym-1219236"></a>

## UE::Math::TIntVector3::operator +=

Source/Runtime/Core/Public/Math/IntVector.h, строка 267 · function

```
TIntVector3 & UE::Math::TIntVector3::operator +=(const TIntVector3 & Other)
```

Границы Ctags · строки 267–274

```
269 Обновляет X операцией += с Other.X
270 Обновляет Y операцией += с Other.Y
271 Обновляет Z операцией += с Other.Z
273 Возвращает *this
```

<a id="sym-1219237"></a>

## UE::Math::TIntVector3::operator -=

Source/Runtime/Core/Public/Math/IntVector.h, строка 282 · function

```
TIntVector3 & UE::Math::TIntVector3::operator -=(const TIntVector3 & Other)
```

Границы Ctags · строки 282–289

```
284 Обновляет X операцией -= с Other.X
285 Обновляет Y операцией -= с Other.Y
286 Обновляет Z операцией -= с Other.Z
288 Возвращает *this
```

<a id="sym-1219238"></a>

## UE::Math::TIntVector3::operator *

Source/Runtime/Core/Public/Math/IntVector.h, строка 297 · function

```
TIntVector3 UE::Math::TIntVector3::operator *(const TIntVector3 & Other) const
```

AST · строки 297–300

```
299 Возвращает TIntVector3(*this) *= Other
```

<a id="sym-1219239"></a>

## UE::Math::TIntVector3::operator *

Source/Runtime/Core/Public/Math/IntVector.h, строка 308 · function

```
TIntVector3 UE::Math::TIntVector3::operator *(IntType Scale) const
```

AST · строки 308–311

```
310 Возвращает TIntVector3(*this) *= Scale
```

<a id="sym-1219240"></a>

## UE::Math::TIntVector3::operator /

Source/Runtime/Core/Public/Math/IntVector.h, строка 319 · function

```
TIntVector3 UE::Math::TIntVector3::operator /(IntType Divisor) const
```

AST · строки 319–322

```
321 Возвращает TIntVector3(*this) /= Divisor
```

<a id="sym-1219241"></a>

## UE::Math::TIntVector3::operator %

Source/Runtime/Core/Public/Math/IntVector.h, строка 330 · function

```
TIntVector3 UE::Math::TIntVector3::operator %(IntType Divisor) const
```

AST · строки 330–333

```
332 Возвращает TIntVector3(*this) %= Divisor
```

<a id="sym-1219242"></a>

## UE::Math::TIntVector3::operator +

Source/Runtime/Core/Public/Math/IntVector.h, строка 341 · function

```
TIntVector3 UE::Math::TIntVector3::operator +(const TIntVector3 & Other) const
```

AST · строки 341–344

```
343 Возвращает TIntVector3(*this) += Other
```

<a id="sym-1219243"></a>

## UE::Math::TIntVector3::operator -

Source/Runtime/Core/Public/Math/IntVector.h, строка 352 · function

```
TIntVector3 UE::Math::TIntVector3::operator -(const TIntVector3 & Other) const
```

AST · строки 352–355

```
354 Возвращает TIntVector3(*this) -= Other
```

<a id="sym-1219244"></a>

## UE::Math::TIntVector3::operator >>

Source/Runtime/Core/Public/Math/IntVector.h, строка 363 · function

```
TIntVector3 UE::Math::TIntVector3::operator >>(IntType Shift) const
```

Возвращает результат TIntVector3 с аргументами X >> Shift, Y >> Shift, Z >> Shift. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–366

```
365 Возвращает TIntVector3(X >> Shift, Y >> Shift, Z >> Shift)
```

<a id="sym-1219245"></a>

## UE::Math::TIntVector3::operator <<

Source/Runtime/Core/Public/Math/IntVector.h, строка 374 · function

```
TIntVector3 UE::Math::TIntVector3::operator <<(IntType Shift) const
```

Возвращает результат TIntVector3 с аргументами X << Shift, Y << Shift, Z << Shift. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–377

```
376 Возвращает TIntVector3(X << Shift, Y << Shift, Z << Shift)
```

<a id="sym-1219246"></a>

## UE::Math::TIntVector3::operator &

Source/Runtime/Core/Public/Math/IntVector.h, строка 385 · function

```
TIntVector3 UE::Math::TIntVector3::operator &(IntType Value) const
```

Возвращает результат TIntVector3 с аргументами X & Value, Y & Value, Z & Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает TIntVector3(X & Value, Y & Value, Z & Value)
```

<a id="sym-1219247"></a>

## UE::Math::TIntVector3::operator |

Source/Runtime/Core/Public/Math/IntVector.h, строка 396 · function

```
TIntVector3 UE::Math::TIntVector3::operator |(IntType Value) const
```

Возвращает результат TIntVector3 с аргументами X | Value, Y | Value, Z | Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает TIntVector3(X | Value, Y | Value, Z | Value)
```

<a id="sym-1219248"></a>

## UE::Math::TIntVector3::operator ^

Source/Runtime/Core/Public/Math/IntVector.h, строка 407 · function

```
TIntVector3 UE::Math::TIntVector3::operator ^(IntType Value) const
```

Возвращает результат TIntVector3 с аргументами X ^ Value, Y ^ Value, Z ^ Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает TIntVector3(X ^ Value, Y ^ Value, Z ^ Value)
```

<a id="sym-1219249"></a>

## UE::Math::TIntVector3::IsZero

Source/Runtime/Core/Public/Math/IntVector.h, строка 416 · function

```
bool UE::Math::TIntVector3::IsZero() const
```

AST · строки 416–419

```
418 Возвращает *this == ZeroValue
```

<a id="sym-1219250"></a>

## UE::Math::TIntVector3::GetMax

Source/Runtime/Core/Public/Math/IntVector.h, строка 426 · function

```
IntType UE::Math::TIntVector3::GetMax() const
```

AST · строки 426–429

```
428 Возвращает FMath::Max(FMath::Max(X, Y), Z)
```

<a id="sym-1219251"></a>

## UE::Math::TIntVector3::GetAbsMax

Source/Runtime/Core/Public/Math/IntVector.h, строка 436 · function

```
IntType UE::Math::TIntVector3::GetAbsMax() const
```

AST · строки 436–446

```
438 Если (std::is_signed_v<IntType>)
440   Возвращает FMath::Max(FMath::Max(FMath::Abs(X), FMath::Abs(Y)), FMath::Abs(Z))
442 Иначе
444   Возвращает GetMax()
```

<a id="sym-1219252"></a>

## UE::Math::TIntVector3::GetMin

Source/Runtime/Core/Public/Math/IntVector.h, строка 453 · function

```
IntType UE::Math::TIntVector3::GetMin() const
```

AST · строки 453–456

```
455 Возвращает FMath::Min(FMath::Min(X, Y), Z)
```

<a id="sym-1219253"></a>

## UE::Math::TIntVector3::GetAbsMin

Source/Runtime/Core/Public/Math/IntVector.h, строка 463 · function

```
IntType UE::Math::TIntVector3::GetAbsMin() const
```

AST · строки 463–473

```
465 Если (std::is_signed_v<IntType>)
467   Возвращает FMath::Min(FMath::Min(FMath::Abs(X), FMath::Abs(Y)), FMath::Abs(Z))
469 Иначе
471   Возвращает GetMin()
```

<a id="sym-1219254"></a>

## UE::Math::TIntVector3::ComponentMax

Source/Runtime/Core/Public/Math/IntVector.h, строка 481 · function

```
TIntVector3 UE::Math::TIntVector3::ComponentMax(const TIntVector3 & Other) const
```

AST · строки 481–487

```
483 Возвращает TIntVector3( FMath::Max(X, Other.X), FMath::Max(Y, Other.Y), FMath::Max(Z, Other.Z))
```

<a id="sym-1219255"></a>

## UE::Math::TIntVector3::ComponentMin

Source/Runtime/Core/Public/Math/IntVector.h, строка 495 · function

```
TIntVector3 UE::Math::TIntVector3::ComponentMin(const TIntVector3 & Other) const
```

AST · строки 495–501

```
497 Возвращает TIntVector3( FMath::Min(X, Other.X), FMath::Min(Y, Other.Y), FMath::Min(Z, Other.Z))
```

<a id="sym-1219256"></a>

## UE::Math::TIntVector3::Size

Source/Runtime/Core/Public/Math/IntVector.h, строка 508 · function

```
IntType UE::Math::TIntVector3::Size() const
```

AST · строки 508–514

```
510 Объявляет — int64 LocalX64 = (int64)X;
511 Объявляет — int64 LocalY64 = (int64)Y;
512 Объявляет — int64 LocalZ64 = (int64)Z;
513 Возвращает IntType(FMath::Sqrt(double(LocalX64 * LocalX64 + LocalY64 * LocalY64 + LocalZ64 * LocalZ64)))
```

<a id="sym-1219257"></a>

## UE::Math::TIntVector3::AppendString

Source/Runtime/Core/Public/Math/IntVector.h, строка 522 · function

```
void UE::Math::TIntVector3::AppendString(TStringBuilderBase<CharType> & Out) const
```

AST · строки 522–525

```
524 Операция — Out << "X=" << X << " Y=" << Y << " Z=" << Z
```

<a id="sym-1219258"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/IntVector.h, строка 534 · function

```
TStringBuilderBase<CharType> & UE::Math::operator <<(TStringBuilderBase<CharType> & Builder,const TIntVector3 & Vector)
```

Границы Ctags · строки 534–538

```
536 Вызывает Vector.AppendString(Builder)
537 Возвращает Builder
```

<a id="sym-1219259"></a>

## UE::Math::TIntVector3::AppendString

Source/Runtime/Core/Public/Math/IntVector.h, строка 545 · function

```
void UE::Math::TIntVector3::AppendString(FString & Out) const
```

AST · строки 545–550

```
547 Объявляет — TStringBuilder<128> Builder;
548 Операция — Builder << *this
549 Вызывает Out.Append(Builder)
```

<a id="sym-1219260"></a>

## UE::Math::TIntVector3::ToString

Source/Runtime/Core/Public/Math/IntVector.h, строка 557 · function

```
FString UE::Math::TIntVector3::ToString() const
```

AST · строки 557–562

```
559 Объявляет — FString Out;
560 Вызывает AppendString(Out)
561 Возвращает Out
```

<a id="sym-1219261"></a>

## UE::Math::TIntVector3::InitFromString

Source/Runtime/Core/Public/Math/IntVector.h, строка 571 · function

```
bool UE::Math::TIntVector3::InitFromString(const FString & InSourceString)
```

AST · строки 571–579

```
573 Записывает в X значение Y = Z = 0
576 Объявляет — const bool bSuccessful = FParse::Value(*InSourceString, TEXT("X="), X) && FParse::Value(*InSourceString, TEXT("Y="), Y) && FParse::Value(*InSourceString, TEXT("Z="), Z);
578 Возвращает bSuccessful
```

<a id="sym-1219262"></a>

## UE::Math::TIntVector3::DivideAndRoundUp

Source/Runtime/Core/Public/Math/IntVector.h, строка 588 · function

```
TIntVector3 UE::Math::TIntVector3::DivideAndRoundUp(TIntVector3 Lhs,IntType Divisor)
```

AST · строки 588–591

```
590 Возвращает TIntVector3(FMath::DivideAndRoundUp(Lhs.X, Divisor), FMath::DivideAndRoundUp(Lhs.Y, Divisor), FMath::DivideAndRoundUp(Lhs.Z, Divisor))
```

<a id="sym-1219263"></a>

## UE::Math::TIntVector3::DivideAndRoundUp

Source/Runtime/Core/Public/Math/IntVector.h, строка 593 · function

```
TIntVector3 UE::Math::TIntVector3::DivideAndRoundUp(TIntVector3 Lhs,TIntVector3 Divisor)
```

AST · строки 593–596

```
595 Возвращает TIntVector3(FMath::DivideAndRoundUp(Lhs.X, Divisor.X), FMath::DivideAndRoundUp(Lhs.Y, Divisor.Y), FMath::DivideAndRoundUp(Lhs.Z, Divisor.Z))
```

<a id="sym-1219264"></a>

## UE::Math::TIntVector3::Num

Source/Runtime/Core/Public/Math/IntVector.h, строка 603 · function

```
int32 UE::Math::TIntVector3::Num()
```

AST · строки 603–606

```
605 Возвращает 3
```

<a id="sym-1219265"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/IntVector.h, строка 615 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TIntVector3 & Vector)
```

Границы Ctags · строки 615–618

```
617 Возвращает Ar << Vector.X << Vector.Y << Vector.Z
```

<a id="sym-1219266"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/IntVector.h, строка 620 · function

```
void UE::Math::operator <<(FStructuredArchive::FSlot Slot,TIntVector3 & Vector)
```

AST · строки 620–626

```
622 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
623 Операция — Record << SA_VALUE(TEXT("X"), Vector.X)
624 Операция — Record << SA_VALUE(TEXT("Y"), Vector.Y)
625 Операция — Record << SA_VALUE(TEXT("Z"), Vector.Z)
```

<a id="sym-1219267"></a>

## UE::Math::TIntVector3::Serialize

Source/Runtime/Core/Public/Math/IntVector.h, строка 628 · function

```
bool UE::Math::TIntVector3::Serialize(FArchive & Ar)
```

AST · строки 628–632

```
630 Операция — Ar << *this
631 Возвращает true
```

<a id="sym-1219268"></a>

## UE::Math::TIntVector3::SerializeFromMismatchedTag

Source/Runtime/Core/Public/Math/IntVector.h, строка 634 · function

```
bool UE::Math::TIntVector3::SerializeFromMismatchedTag(FName StructTag,FArchive & Ar)
```

AST · строки 634–657

```
636 Если (std::is_same_v<IntType, int32>)
638   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, IntVector, Int32Vector, Int64Vector)
640 Иначе
640   Если (std::is_same_v<IntType, int64>)
642     Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, IntVector, Int64Vector, Int32Vector)
644   Иначе
644     Если (std::is_same_v<IntType, uint32>)
646       Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, UintVector, Uint32Vector, Uint64Vector)
648     Иначе
648       Если (std::is_same_v<IntType, uint64>)
650         Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, UintVector, Uint64Vector, Uint32Vector)
652       Иначе
654         Операция — static_assert(sizeof(IntType) == 0, "Unimplemented");
655         Возвращает false
```

<a id="sym-1219269"></a>

## UE::Math::TIntVector3::NoneValue

Source/Runtime/Core/Public/Math/IntVector.h, строка 664 · prototype

```
const TIntVector3<IntType> UE::Math::TIntVector3::NoneValue(INDEX_NONE,INDEX_NONE,INDEX_NONE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1219270"></a>

## UE::Math::TIntVector2::TIntVector2

Source/Runtime/Core/Public/Math/IntVector.h, строка 695 · prototype

```
UE::Math::TIntVector2::TIntVector2()
```

Явное объявление · строки 695–695

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1219271"></a>

## UE::Math::TIntVector2::TIntVector2

Source/Runtime/Core/Public/Math/IntVector.h, строка 697 · function

```
UE::Math::TIntVector2::TIntVector2(IntType InX,IntType InY)
```

AST · строки 697–701

```
698 Инициализирует — : X(InX) , Y(InY)
700 Пустое тело функции.
```

<a id="sym-1219272"></a>

## UE::Math::TIntVector2::TIntVector2

Source/Runtime/Core/Public/Math/IntVector.h, строка 703 · function

```
UE::Math::TIntVector2::TIntVector2(IntType InValue)
```

AST · строки 703–707

```
704 Инициализирует — : X(InValue) , Y(InValue)
706 Пустое тело функции.
```

<a id="sym-1219273"></a>

## UE::Math::TIntVector2::TIntVector2

Source/Runtime/Core/Public/Math/IntVector.h, строка 709 · function

```
UE::Math::TIntVector2::TIntVector2(EForceInit)
```

AST · строки 709–713

```
710 Инициализирует — : X(0) , Y(0)
712 Пустое тело функции.
```

<a id="sym-1219274"></a>

## UE::Math::TIntVector2::TIntVector2

Source/Runtime/Core/Public/Math/IntVector.h, строка 715 · function

```
UE::Math::TIntVector2::TIntVector2(TIntPoint<IntType> Other)
```

AST · строки 715–719

```
716 Инициализирует — : X(Other.X) , Y(Other.Y)
718 Пустое тело функции.
```

<a id="sym-1219275"></a>

## UE::Math::TIntVector2::TIntVector2

Source/Runtime/Core/Public/Math/IntVector.h, строка 721 · function

```
UE::Math::TIntVector2::TIntVector2(TIntVector3<IntType> Other)
```

AST · строки 721–725

```
722 Инициализирует — : X(Other.X) , Y(Other.Y)
724 Пустое тело функции.
```

<a id="sym-1219276"></a>

## UE::Math::TIntVector2::TIntVector2

Source/Runtime/Core/Public/Math/IntVector.h, строка 731 · function

```
UE::Math::TIntVector2::TIntVector2(TIntVector2<OtherIntType> Other)
```

AST · строки 731–735

```
732 Инициализирует — : X(IntCastChecked<IntType>(Other.X)) , Y(IntCastChecked<IntType>(Other.Y))
734 Пустое тело функции.
```

<a id="sym-1219277"></a>

## UE::Math::TIntVector2::TIntVector2

Source/Runtime/Core/Public/Math/IntVector.h, строка 739 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Math::TIntVector2::TIntVector2(TIntVector2 &&)
```

Явное объявление · строки 739–739

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1219278"></a>

## UE::Math::TIntVector2::TIntVector2

Source/Runtime/Core/Public/Math/IntVector.h, строка 740 · prototype

```
UE::Math::TIntVector2::TIntVector2(const TIntVector2 &)
```

Явное объявление · строки 740–740

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1219279"></a>

## UE::Math::TIntVector2::operator =

Source/Runtime/Core/Public/Math/IntVector.h, строка 741 · prototype

```
TIntVector2 & UE::Math::TIntVector2::operator =(TIntVector2 &&)
```

Явное объявление · строки 741–741

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1219280"></a>

## UE::Math::TIntVector2::operator =

Source/Runtime/Core/Public/Math/IntVector.h, строка 742 · prototype

```
TIntVector2 & UE::Math::TIntVector2::operator =(const TIntVector2 &)
```

Явное объявление · строки 742–742

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1219281"></a>

## UE::Math::TIntVector2::operator []

Source/Runtime/Core/Public/Math/IntVector.h, строка 745 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const IntType & UE::Math::TIntVector2::operator [](int32 ComponentIndex) const
```

Границы Ctags с фрагментами · строки 745–750

```
747 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XY[ComponentIndex];
749 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1219282"></a>

## UE::Math::TIntVector2::operator []

Source/Runtime/Core/Public/Math/IntVector.h, строка 752 · function

```
IntType & UE::Math::TIntVector2::operator [](int32 ComponentIndex)
```

Границы Ctags с фрагментами · строки 752–757

```
754 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XY[ComponentIndex];
756 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1219283"></a>

## UE::Math::TIntVector2::operator ==

Source/Runtime/Core/Public/Math/IntVector.h, строка 759 · function

```
bool UE::Math::TIntVector2::operator ==(const TIntVector2 & Other) const
```

AST · строки 759–762

```
761 Возвращает X==Other.X && Y==Other.Y
```

<a id="sym-1219284"></a>

## UE::Math::TIntVector2::operator !=

Source/Runtime/Core/Public/Math/IntVector.h, строка 764 · function

```
bool UE::Math::TIntVector2::operator !=(const TIntVector2 & Other) const
```

AST · строки 764–767

```
766 Возвращает X!=Other.X || Y!=Other.Y
```

<a id="sym-1219285"></a>

## UE::Math::TIntVector2::operator *=

Source/Runtime/Core/Public/Math/IntVector.h, строка 775 · function

```
TIntVector2 & UE::Math::TIntVector2::operator *=(const TIntVector2 & Other)
```

Границы Ctags · строки 775–781

```
777 Обновляет X операцией *= с Other.X
778 Обновляет Y операцией *= с Other.Y
780 Возвращает *this
```

<a id="sym-1219286"></a>

## UE::Math::TIntVector2::operator *=

Source/Runtime/Core/Public/Math/IntVector.h, строка 789 · function

```
TIntVector2 & UE::Math::TIntVector2::operator *=(IntType Scale)
```

Границы Ctags · строки 789–795

```
791 Обновляет X операцией *= с Scale
792 Обновляет Y операцией *= с Scale
794 Возвращает *this
```

<a id="sym-1219287"></a>

## UE::Math::TIntVector2::operator /=

Source/Runtime/Core/Public/Math/IntVector.h, строка 803 · function

```
TIntVector2 & UE::Math::TIntVector2::operator /=(IntType Divisor)
```

Границы Ctags · строки 803–809

```
805 Обновляет X операцией /= с Divisor
806 Обновляет Y операцией /= с Divisor
808 Возвращает *this
```

<a id="sym-1219288"></a>

## UE::Math::TIntVector2::operator %=

Source/Runtime/Core/Public/Math/IntVector.h, строка 817 · function

```
TIntVector2 & UE::Math::TIntVector2::operator %=(IntType Divisor)
```

Границы Ctags · строки 817–823

```
819 Обновляет X операцией %= с Divisor
820 Обновляет Y операцией %= с Divisor
822 Возвращает *this
```

<a id="sym-1219289"></a>

## UE::Math::TIntVector2::operator +=

Source/Runtime/Core/Public/Math/IntVector.h, строка 831 · function

```
TIntVector2 & UE::Math::TIntVector2::operator +=(const TIntVector2 & Other)
```

Границы Ctags · строки 831–837

```
833 Обновляет X операцией += с Other.X
834 Обновляет Y операцией += с Other.Y
836 Возвращает *this
```

<a id="sym-1219290"></a>

## UE::Math::TIntVector2::operator -=

Source/Runtime/Core/Public/Math/IntVector.h, строка 845 · function

```
TIntVector2 & UE::Math::TIntVector2::operator -=(const TIntVector2 & Other)
```

Границы Ctags · строки 845–851

```
847 Обновляет X операцией -= с Other.X
848 Обновляет Y операцией -= с Other.Y
850 Возвращает *this
```

<a id="sym-1219291"></a>

## UE::Math::TIntVector2::operator *

Source/Runtime/Core/Public/Math/IntVector.h, строка 859 · function

```
TIntVector2 UE::Math::TIntVector2::operator *(const TIntVector2 & Other) const
```

AST · строки 859–862

```
861 Возвращает TIntVector2(*this) *= Other
```

<a id="sym-1219292"></a>

## UE::Math::TIntVector2::operator *

Source/Runtime/Core/Public/Math/IntVector.h, строка 870 · function

```
TIntVector2 UE::Math::TIntVector2::operator *(IntType Scale) const
```

AST · строки 870–873

```
872 Возвращает TIntVector2(*this) *= Scale
```

<a id="sym-1219293"></a>

## UE::Math::TIntVector2::operator /

Source/Runtime/Core/Public/Math/IntVector.h, строка 881 · function

```
TIntVector2 UE::Math::TIntVector2::operator /(IntType Divisor) const
```

AST · строки 881–884

```
883 Возвращает TIntVector2(*this) /= Divisor
```

<a id="sym-1219294"></a>

## UE::Math::TIntVector2::operator %

Source/Runtime/Core/Public/Math/IntVector.h, строка 892 · function

```
TIntVector2 UE::Math::TIntVector2::operator %(IntType Divisor) const
```

AST · строки 892–895

```
894 Возвращает TIntVector2(*this) %= Divisor
```

<a id="sym-1219295"></a>

## UE::Math::TIntVector2::operator +

Source/Runtime/Core/Public/Math/IntVector.h, строка 903 · function

```
TIntVector2 UE::Math::TIntVector2::operator +(const TIntVector2 & Other) const
```

AST · строки 903–906

```
905 Возвращает TIntVector2(*this) += Other
```

<a id="sym-1219296"></a>

## UE::Math::TIntVector2::operator -

Source/Runtime/Core/Public/Math/IntVector.h, строка 914 · function

```
TIntVector2 UE::Math::TIntVector2::operator -(const TIntVector2 & Other) const
```

AST · строки 914–917

```
916 Возвращает TIntVector2(*this) -= Other
```

<a id="sym-1219297"></a>

## UE::Math::TIntVector2::operator >>

Source/Runtime/Core/Public/Math/IntVector.h, строка 925 · function

```
TIntVector2 UE::Math::TIntVector2::operator >>(IntType Shift) const
```

Возвращает результат TIntVector2 с аргументами X >> Shift, Y >> Shift. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 925–928

```
927 Возвращает TIntVector2(X >> Shift, Y >> Shift)
```

<a id="sym-1219298"></a>

## UE::Math::TIntVector2::operator <<

Source/Runtime/Core/Public/Math/IntVector.h, строка 936 · function

```
TIntVector2 UE::Math::TIntVector2::operator <<(IntType Shift) const
```

Возвращает результат TIntVector2 с аргументами X << Shift, Y << Shift. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 936–939

```
938 Возвращает TIntVector2(X << Shift, Y << Shift)
```

<a id="sym-1219299"></a>

## UE::Math::TIntVector2::operator &

Source/Runtime/Core/Public/Math/IntVector.h, строка 947 · function

```
TIntVector2 UE::Math::TIntVector2::operator &(IntType Value) const
```

Возвращает результат TIntVector2 с аргументами X & Value, Y & Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 947–950

```
949 Возвращает TIntVector2(X & Value, Y & Value)
```

<a id="sym-1219300"></a>

## UE::Math::TIntVector2::operator |

Source/Runtime/Core/Public/Math/IntVector.h, строка 958 · function

```
TIntVector2 UE::Math::TIntVector2::operator |(IntType Value) const
```

Возвращает результат TIntVector2 с аргументами X | Value, Y | Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 958–961

```
960 Возвращает TIntVector2(X | Value, Y | Value)
```

<a id="sym-1219301"></a>

## UE::Math::TIntVector2::operator ^

Source/Runtime/Core/Public/Math/IntVector.h, строка 969 · function

```
TIntVector2 UE::Math::TIntVector2::operator ^(IntType Value) const
```

Возвращает результат TIntVector2 с аргументами X ^ Value, Y ^ Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 969–972

```
971 Возвращает TIntVector2(X ^ Value, Y ^ Value)
```

<a id="sym-1219302"></a>

## UE::Math::TIntVector2::IsZero

Source/Runtime/Core/Public/Math/IntVector.h, строка 978 · function

```
bool UE::Math::TIntVector2::IsZero() const
```

AST · строки 978–981

```
980 Возвращает *this == ZeroValue
```

<a id="sym-1219303"></a>

## UE::Math::TIntVector2::GetMax

Source/Runtime/Core/Public/Math/IntVector.h, строка 988 · function

```
IntType UE::Math::TIntVector2::GetMax() const
```

Возвращает результат FMath::Max с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 988–991

```
990 Возвращает FMath::Max(X, Y)
```

<a id="sym-1219304"></a>

## UE::Math::TIntVector2::GetAbsMax

Source/Runtime/Core/Public/Math/IntVector.h, строка 998 · function

```
IntType UE::Math::TIntVector2::GetAbsMax() const
```

AST · строки 998–1008

```
1000 Если (std::is_signed_v<IntType>)
1002   Возвращает FMath::Max(FMath::Abs(X), FMath::Abs(Y))
1004 Иначе
1006   Возвращает GetMax()
```

<a id="sym-1219305"></a>

## UE::Math::TIntVector2::GetMin

Source/Runtime/Core/Public/Math/IntVector.h, строка 1015 · function

```
IntType UE::Math::TIntVector2::GetMin() const
```

Возвращает результат FMath::Min с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1015–1018

```
1017 Возвращает FMath::Min(X, Y)
```

<a id="sym-1219306"></a>

## UE::Math::TIntVector2::GetAbsMin

Source/Runtime/Core/Public/Math/IntVector.h, строка 1025 · function

```
IntType UE::Math::TIntVector2::GetAbsMin() const
```

AST · строки 1025–1035

```
1027 Если (std::is_signed_v<IntType>)
1029   Возвращает FMath::Min(FMath::Abs(X), FMath::Abs(Y))
1031 Иначе
1033   Возвращает GetMin()
```

<a id="sym-1219307"></a>

## UE::Math::TIntVector2::ComponentMax

Source/Runtime/Core/Public/Math/IntVector.h, строка 1043 · function

```
TIntVector2 UE::Math::TIntVector2::ComponentMax(const TIntVector2 & Other) const
```

AST · строки 1043–1048

```
1045 Возвращает TIntVector2( FMath::Max(X, Other.X), FMath::Max(Y, Other.Y))
```

<a id="sym-1219308"></a>

## UE::Math::TIntVector2::ComponentMin

Source/Runtime/Core/Public/Math/IntVector.h, строка 1056 · function

```
TIntVector2 UE::Math::TIntVector2::ComponentMin(const TIntVector2 & Other) const
```

AST · строки 1056–1061

```
1058 Возвращает TIntVector2( FMath::Min(X, Other.X), FMath::Min(Y, Other.Y))
```

<a id="sym-1219309"></a>

## UE::Math::TIntVector2::AppendString

Source/Runtime/Core/Public/Math/IntVector.h, строка 1069 · function

```
void UE::Math::TIntVector2::AppendString(TStringBuilderBase<CharType> & Out) const
```

AST · строки 1069–1072

```
1071 Операция — Out << "X=" << X << " Y=" << Y
```

<a id="sym-1219310"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/IntVector.h, строка 1081 · function

```
TStringBuilderBase<CharType> & UE::Math::operator <<(TStringBuilderBase<CharType> & Builder,const TIntVector2 & Vector)
```

Границы Ctags · строки 1081–1085

```
1083 Вызывает Vector.AppendString(Builder)
1084 Возвращает Builder
```

<a id="sym-1219311"></a>

## UE::Math::TIntVector2::AppendString

Source/Runtime/Core/Public/Math/IntVector.h, строка 1092 · function

```
void UE::Math::TIntVector2::AppendString(FString & Out) const
```

AST · строки 1092–1097

```
1094 Объявляет — TStringBuilder<128> Builder;
1095 Операция — Builder << *this
1096 Вызывает Out.Append(Builder)
```

<a id="sym-1219312"></a>

## UE::Math::TIntVector2::ToString

Source/Runtime/Core/Public/Math/IntVector.h, строка 1104 · function

```
FString UE::Math::TIntVector2::ToString() const
```

AST · строки 1104–1109

```
1106 Объявляет — FString Out;
1107 Вызывает AppendString(Out)
1108 Возвращает Out
```

<a id="sym-1219313"></a>

## UE::Math::TIntVector2::InitFromString

Source/Runtime/Core/Public/Math/IntVector.h, строка 1118 · function

```
bool UE::Math::TIntVector2::InitFromString(const FString & InSourceString)
```

AST · строки 1118–1126

```
1120 Записывает в X значение Y = 0
1123 Объявляет — const bool bSuccessful = FParse::Value(*InSourceString, TEXT("X="), X) && FParse::Value(*InSourceString, TEXT("Y="), Y);
1125 Возвращает bSuccessful
```

<a id="sym-1219314"></a>

## UE::Math::TIntVector2::DivideAndRoundUp

Source/Runtime/Core/Public/Math/IntVector.h, строка 1135 · function

```
TIntVector2 UE::Math::TIntVector2::DivideAndRoundUp(TIntVector2 Lhs,IntType Divisor)
```

AST · строки 1135–1138

```
1137 Возвращает TIntVector2(FMath::DivideAndRoundUp(Lhs.X, Divisor), FMath::DivideAndRoundUp(Lhs.Y, Divisor))
```

<a id="sym-1219315"></a>

## UE::Math::TIntVector2::DivideAndRoundUp

Source/Runtime/Core/Public/Math/IntVector.h, строка 1140 · function

```
TIntVector2 UE::Math::TIntVector2::DivideAndRoundUp(TIntVector2 Lhs,TIntVector2 Divisor)
```

AST · строки 1140–1143

```
1142 Возвращает TIntVector2(FMath::DivideAndRoundUp(Lhs.X, Divisor.X), FMath::DivideAndRoundUp(Lhs.Y, Divisor.Y))
```

<a id="sym-1219316"></a>

## UE::Math::TIntVector2::Num

Source/Runtime/Core/Public/Math/IntVector.h, строка 1150 · function

```
int32 UE::Math::TIntVector2::Num()
```

AST · строки 1150–1153

```
1152 Возвращает 2
```

<a id="sym-1219317"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/IntVector.h, строка 1162 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TIntVector2 & Vector)
```

Границы Ctags · строки 1162–1165

```
1164 Возвращает Ar << Vector.X << Vector.Y
```

<a id="sym-1219318"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/IntVector.h, строка 1167 · function

```
void UE::Math::operator <<(FStructuredArchive::FSlot Slot,TIntVector2 & Vector)
```

AST · строки 1167–1172

```
1169 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
1170 Операция — Record << SA_VALUE(TEXT("X"), Vector.X)
1171 Операция — Record << SA_VALUE(TEXT("Y"), Vector.Y)
```

<a id="sym-1219319"></a>

## UE::Math::TIntVector2::Serialize

Source/Runtime/Core/Public/Math/IntVector.h, строка 1174 · function

```
bool UE::Math::TIntVector2::Serialize(FArchive & Ar)
```

AST · строки 1174–1178

```
1176 Операция — Ar << *this
1177 Возвращает true
```

<a id="sym-1219320"></a>

## UE::Math::TIntVector2::SerializeFromMismatchedTag

Source/Runtime/Core/Public/Math/IntVector.h, строка 1180 · function

```
bool UE::Math::TIntVector2::SerializeFromMismatchedTag(FName StructTag,FArchive & Ar)
```

AST · строки 1180–1203

```
1182 Если (std::is_same_v<IntType, int32>)
1184   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, IntVector2, Int32Vector2, Int64Vector2)
1186 Иначе
1186   Если (std::is_same_v<IntType, int64>)
1188     Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, IntVector2, Int64Vector2, Int32Vector2)
1190   Иначе
1190     Если (std::is_same_v<IntType, uint32>)
1192       Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, UintVector2, Uint32Vector2, Uint64Vector2)
1194     Иначе
1194       Если (std::is_same_v<IntType, uint64>)
1196         Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, UintVector2, Uint64Vector2, Uint32Vector2)
1198       Иначе
1200         Операция — static_assert(sizeof(IntType) == 0, "Unimplemented");
1201         Возвращает false
```

<a id="sym-1219321"></a>

## UE::Math::TIntVector2::NoneValue

Source/Runtime/Core/Public/Math/IntVector.h, строка 1210 · prototype

```
const TIntVector2<IntType> UE::Math::TIntVector2::NoneValue(INDEX_NONE,INDEX_NONE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1219322"></a>

## UE::Math::TIntVector4::TIntVector4

Source/Runtime/Core/Public/Math/IntVector.h, строка 1247 · prototype

```
UE::Math::TIntVector4::TIntVector4()
```

Явное объявление · строки 1247–1247

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1219323"></a>

## UE::Math::TIntVector4::TIntVector4

Source/Runtime/Core/Public/Math/IntVector.h, строка 1249 · function

```
UE::Math::TIntVector4::TIntVector4(IntType InX,IntType InY,IntType InZ,IntType InW)
```

AST · строки 1249–1255

```
1250 Инициализирует — : X(InX) , Y(InY) , Z(InZ) , W(InW)
1254 Пустое тело функции.
```

<a id="sym-1219324"></a>

## UE::Math::TIntVector4::TIntVector4

Source/Runtime/Core/Public/Math/IntVector.h, строка 1257 · function

```
UE::Math::TIntVector4::TIntVector4(IntType InValue)
```

AST · строки 1257–1263

```
1258 Инициализирует — : X(InValue) , Y(InValue) , Z(InValue) , W(InValue)
1262 Пустое тело функции.
```

<a id="sym-1219325"></a>

## UE::Math::TIntVector4::TIntVector4

Source/Runtime/Core/Public/Math/IntVector.h, строка 1265 · function

```
UE::Math::TIntVector4::TIntVector4(const TIntVector3<IntType> & InValue,IntType InW=0)
```

AST · строки 1265–1271

```
1266 Инициализирует — : X(InValue.X) , Y(InValue.Y) , Z(InValue.Z) , W(InW)
1270 Пустое тело функции.
```

<a id="sym-1219326"></a>

## UE::Math::TIntVector4::TIntVector4

Source/Runtime/Core/Public/Math/IntVector.h, строка 1273 · function

```
UE::Math::TIntVector4::TIntVector4(EForceInit)
```

AST · строки 1273–1279

```
1274 Инициализирует — : X(0) , Y(0) , Z(0) , W(0)
1278 Пустое тело функции.
```

<a id="sym-1219327"></a>

## UE::Math::TIntVector4::TIntVector4

Source/Runtime/Core/Public/Math/IntVector.h, строка 1285 · function

```
UE::Math::TIntVector4::TIntVector4(TIntVector4<OtherIntType> Other)
```

AST · строки 1285–1291

```
1286 Инициализирует — : X(IntCastChecked<IntType>(Other.X)) , Y(IntCastChecked<IntType>(Other.Y)) , Z(IntCastChecked<IntType>(Other.Z)) , W(IntCastChecked<IntType>(Other.W))
1290 Пустое тело функции.
```

<a id="sym-1219328"></a>

## UE::Math::TIntVector4::TIntVector4

Source/Runtime/Core/Public/Math/IntVector.h, строка 1295 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::Math::TIntVector4::TIntVector4(TIntVector4 &&)
```

Явное объявление · строки 1295–1295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1219329"></a>

## UE::Math::TIntVector4::TIntVector4

Source/Runtime/Core/Public/Math/IntVector.h, строка 1296 · prototype

```
UE::Math::TIntVector4::TIntVector4(const TIntVector4 &)
```

Явное объявление · строки 1296–1296

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1219330"></a>

## UE::Math::TIntVector4::operator =

Source/Runtime/Core/Public/Math/IntVector.h, строка 1297 · prototype

```
TIntVector4 & UE::Math::TIntVector4::operator =(TIntVector4 &&)
```

Явное объявление · строки 1297–1297

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1219331"></a>

## UE::Math::TIntVector4::operator =

Source/Runtime/Core/Public/Math/IntVector.h, строка 1298 · prototype

```
TIntVector4 & UE::Math::TIntVector4::operator =(const TIntVector4 &)
```

Явное объявление · строки 1298–1298

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1219332"></a>

## UE::Math::TIntVector4::operator ()

Source/Runtime/Core/Public/Math/IntVector.h, строка 1307 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const IntType & UE::Math::TIntVector4::operator ()(int32 ComponentIndex) const
```

Границы Ctags с фрагментами · строки 1307–1312

```
1309 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XYZW[ComponentIndex];
1311 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1219333"></a>

## UE::Math::TIntVector4::operator ()

Source/Runtime/Core/Public/Math/IntVector.h, строка 1320 · function

```
IntType & UE::Math::TIntVector4::operator ()(int32 ComponentIndex)
```

Границы Ctags с фрагментами · строки 1320–1325

```
1322 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XYZW[ComponentIndex];
1324 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1219334"></a>

## UE::Math::TIntVector4::operator []

Source/Runtime/Core/Public/Math/IntVector.h, строка 1333 · function

```
const IntType & UE::Math::TIntVector4::operator [](int32 ComponentIndex) const
```

Границы Ctags с фрагментами · строки 1333–1338

```
1335 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XYZW[ComponentIndex];
1337 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1219335"></a>

## UE::Math::TIntVector4::operator []

Source/Runtime/Core/Public/Math/IntVector.h, строка 1346 · function

```
IntType & UE::Math::TIntVector4::operator [](int32 ComponentIndex)
```

Границы Ctags с фрагментами · строки 1346–1351

```
1348 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return XYZW[ComponentIndex];
1350 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1219336"></a>

## UE::Math::TIntVector4::operator ==

Source/Runtime/Core/Public/Math/IntVector.h, строка 1359 · function

```
bool UE::Math::TIntVector4::operator ==(const TIntVector4 & Other) const
```

AST · строки 1359–1362

```
1361 Возвращает X == Other.X && Y == Other.Y && Z == Other.Z && W == Other.W
```

<a id="sym-1219337"></a>

## UE::Math::TIntVector4::operator !=

Source/Runtime/Core/Public/Math/IntVector.h, строка 1370 · function

```
bool UE::Math::TIntVector4::operator !=(const TIntVector4 & Other) const
```

AST · строки 1370–1373

```
1372 Возвращает X != Other.X || Y != Other.Y || Z != Other.Z || W != Other.W
```

<a id="sym-1219338"></a>

## UE::Math::TIntVector4::operator *=

Source/Runtime/Core/Public/Math/IntVector.h, строка 1381 · function

```
TIntVector4 & UE::Math::TIntVector4::operator *=(const TIntVector4 & Other)
```

Границы Ctags · строки 1381–1389

```
1383 Обновляет X операцией *= с Other.X
1384 Обновляет Y операцией *= с Other.Y
1385 Обновляет Z операцией *= с Other.Z
1386 Обновляет W операцией *= с Other.W
1388 Возвращает *this
```

<a id="sym-1219339"></a>

## UE::Math::TIntVector4::operator *=

Source/Runtime/Core/Public/Math/IntVector.h, строка 1397 · function

```
TIntVector4 & UE::Math::TIntVector4::operator *=(IntType Scale)
```

Границы Ctags · строки 1397–1405

```
1399 Обновляет X операцией *= с Scale
1400 Обновляет Y операцией *= с Scale
1401 Обновляет Z операцией *= с Scale
1402 Обновляет W операцией *= с Scale
1404 Возвращает *this
```

<a id="sym-1219340"></a>

## UE::Math::TIntVector4::operator /=

Source/Runtime/Core/Public/Math/IntVector.h, строка 1413 · function

```
TIntVector4 & UE::Math::TIntVector4::operator /=(IntType Divisor)
```

Границы Ctags · строки 1413–1421

```
1415 Обновляет X операцией /= с Divisor
1416 Обновляет Y операцией /= с Divisor
1417 Обновляет Z операцией /= с Divisor
1418 Обновляет W операцией /= с Divisor
1420 Возвращает *this
```

<a id="sym-1219341"></a>

## UE::Math::TIntVector4::operator %=

Source/Runtime/Core/Public/Math/IntVector.h, строка 1429 · function

```
TIntVector4 & UE::Math::TIntVector4::operator %=(IntType Divisor)
```

Границы Ctags · строки 1429–1437

```
1431 Обновляет X операцией %= с Divisor
1432 Обновляет Y операцией %= с Divisor
1433 Обновляет Z операцией %= с Divisor
1434 Обновляет W операцией %= с Divisor
1436 Возвращает *this
```

<a id="sym-1219342"></a>

## UE::Math::TIntVector4::operator +=

Source/Runtime/Core/Public/Math/IntVector.h, строка 1445 · function

```
TIntVector4 & UE::Math::TIntVector4::operator +=(const TIntVector4 & Other)
```

Границы Ctags · строки 1445–1453

```
1447 Обновляет X операцией += с Other.X
1448 Обновляет Y операцией += с Other.Y
1449 Обновляет Z операцией += с Other.Z
1450 Обновляет W операцией += с Other.W
1452 Возвращает *this
```

<a id="sym-1219343"></a>

## UE::Math::TIntVector4::operator -=

Source/Runtime/Core/Public/Math/IntVector.h, строка 1461 · function

```
TIntVector4 & UE::Math::TIntVector4::operator -=(const TIntVector4 & Other)
```

Границы Ctags · строки 1461–1469

```
1463 Обновляет X операцией -= с Other.X
1464 Обновляет Y операцией -= с Other.Y
1465 Обновляет Z операцией -= с Other.Z
1466 Обновляет W операцией -= с Other.W
1468 Возвращает *this
```

<a id="sym-1219344"></a>

## UE::Math::TIntVector4::operator *

Source/Runtime/Core/Public/Math/IntVector.h, строка 1477 · function

```
TIntVector4 UE::Math::TIntVector4::operator *(const TIntVector4 & Other) const
```

AST · строки 1477–1480

```
1479 Возвращает TIntVector4(*this) *= Other
```

<a id="sym-1219345"></a>

## UE::Math::TIntVector4::operator *

Source/Runtime/Core/Public/Math/IntVector.h, строка 1488 · function

```
TIntVector4 UE::Math::TIntVector4::operator *(IntType Scale) const
```

AST · строки 1488–1491

```
1490 Возвращает TIntVector4(*this) *= Scale
```

<a id="sym-1219346"></a>

## UE::Math::TIntVector4::operator /

Source/Runtime/Core/Public/Math/IntVector.h, строка 1499 · function

```
TIntVector4 UE::Math::TIntVector4::operator /(IntType Divisor) const
```

AST · строки 1499–1502

```
1501 Возвращает TIntVector4(*this) /= Divisor
```

<a id="sym-1219347"></a>

## UE::Math::TIntVector4::operator %

Source/Runtime/Core/Public/Math/IntVector.h, строка 1510 · function

```
TIntVector4 UE::Math::TIntVector4::operator %(IntType Divisor) const
```

AST · строки 1510–1513

```
1512 Возвращает TIntVector4(*this) %= Divisor
```

<a id="sym-1219348"></a>

## UE::Math::TIntVector4::operator +

Source/Runtime/Core/Public/Math/IntVector.h, строка 1521 · function

```
TIntVector4 UE::Math::TIntVector4::operator +(const TIntVector4 & Other) const
```

AST · строки 1521–1524

```
1523 Возвращает TIntVector4(*this) += Other
```

<a id="sym-1219349"></a>

## UE::Math::TIntVector4::operator -

Source/Runtime/Core/Public/Math/IntVector.h, строка 1532 · function

```
TIntVector4 UE::Math::TIntVector4::operator -(const TIntVector4 & Other) const
```

AST · строки 1532–1535

```
1534 Возвращает TIntVector4(*this) -= Other
```

<a id="sym-1219350"></a>

## UE::Math::TIntVector4::operator >>

Source/Runtime/Core/Public/Math/IntVector.h, строка 1543 · function

```
TIntVector4 UE::Math::TIntVector4::operator >>(IntType Shift) const
```

Возвращает результат TIntVector4 с аргументами X >> Shift, Y >> Shift, Z >> Shift, W >> Shift. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1543–1546

```
1545 Возвращает TIntVector4(X >> Shift, Y >> Shift, Z >> Shift, W >> Shift)
```

<a id="sym-1219351"></a>

## UE::Math::TIntVector4::operator <<

Source/Runtime/Core/Public/Math/IntVector.h, строка 1554 · function

```
TIntVector4 UE::Math::TIntVector4::operator <<(IntType Shift) const
```

Возвращает результат TIntVector4 с аргументами X << Shift, Y << Shift, Z << Shift, W << Shift. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1554–1557

```
1556 Возвращает TIntVector4(X << Shift, Y << Shift, Z << Shift, W << Shift)
```

<a id="sym-1219352"></a>

## UE::Math::TIntVector4::operator &

Source/Runtime/Core/Public/Math/IntVector.h, строка 1565 · function

```
TIntVector4 UE::Math::TIntVector4::operator &(IntType Value) const
```

Возвращает результат TIntVector4 с аргументами X & Value, Y & Value, Z & Value, W & Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1565–1568

```
1567 Возвращает TIntVector4(X & Value, Y & Value, Z & Value, W & Value)
```

<a id="sym-1219353"></a>

## UE::Math::TIntVector4::operator |

Source/Runtime/Core/Public/Math/IntVector.h, строка 1576 · function

```
TIntVector4 UE::Math::TIntVector4::operator |(IntType Value) const
```

Возвращает результат TIntVector4 с аргументами X | Value, Y | Value, Z | Value, W | Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1576–1579

```
1578 Возвращает TIntVector4(X | Value, Y | Value, Z | Value, W | Value)
```

<a id="sym-1219354"></a>

## UE::Math::TIntVector4::operator ^

Source/Runtime/Core/Public/Math/IntVector.h, строка 1587 · function

```
TIntVector4 UE::Math::TIntVector4::operator ^(IntType Value) const
```

Возвращает результат TIntVector4 с аргументами X ^ Value, Y ^ Value, Z ^ Value, W ^ Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1587–1590

```
1589 Возвращает TIntVector4(X ^ Value, Y ^ Value, Z ^ Value, W ^ Value)
```

<a id="sym-1219355"></a>

## UE::Math::TIntVector4::IsZero

Source/Runtime/Core/Public/Math/IntVector.h, строка 1596 · function

```
bool UE::Math::TIntVector4::IsZero() const
```

AST · строки 1596–1599

```
1598 Возвращает *this == ZeroValue
```

<a id="sym-1219356"></a>

## UE::Math::TIntVector4::GetMax

Source/Runtime/Core/Public/Math/IntVector.h, строка 1606 · function

```
IntType UE::Math::TIntVector4::GetMax() const
```

AST · строки 1606–1609

```
1608 Возвращает FMath::Max(FMath::Max(FMath::Max(X, Y), Z), W)
```

<a id="sym-1219357"></a>

## UE::Math::TIntVector4::GetAbsMax

Source/Runtime/Core/Public/Math/IntVector.h, строка 1616 · function

```
IntType UE::Math::TIntVector4::GetAbsMax() const
```

AST · строки 1616–1626

```
1618 Если (std::is_signed_v<IntType>)
1620   Возвращает FMath::Max(FMath::Max(FMath::Max(FMath::Abs(X), FMath::Abs(Y)), FMath::Abs(Z)), FMath::Abs(W))
1622 Иначе
1624   Возвращает GetMax()
```

<a id="sym-1219358"></a>

## UE::Math::TIntVector4::GetMin

Source/Runtime/Core/Public/Math/IntVector.h, строка 1633 · function

```
IntType UE::Math::TIntVector4::GetMin() const
```

AST · строки 1633–1636

```
1635 Возвращает FMath::Min(FMath::Min(FMath::Min(X, Y), Z), W)
```

<a id="sym-1219359"></a>

## UE::Math::TIntVector4::GetAbsMin

Source/Runtime/Core/Public/Math/IntVector.h, строка 1643 · function

```
IntType UE::Math::TIntVector4::GetAbsMin() const
```

AST · строки 1643–1653

```
1645 Если (std::is_signed_v<IntType>)
1647   Возвращает FMath::Min(FMath::Min(FMath::Min(FMath::Abs(X), FMath::Abs(Y)), FMath::Abs(Z)), FMath::Abs(W))
1649 Иначе
1651   Возвращает GetMin()
```

<a id="sym-1219360"></a>

## UE::Math::TIntVector4::ComponentMax

Source/Runtime/Core/Public/Math/IntVector.h, строка 1661 · function

```
TIntVector4 UE::Math::TIntVector4::ComponentMax(const TIntVector4 & Other) const
```

AST · строки 1661–1668

```
1663 Возвращает TIntVector4( FMath::Max(X, Other.X), FMath::Max(Y, Other.Y), FMath::Max(Z, Other.Z), FMath::Max(W, Other.W))
```

<a id="sym-1219361"></a>

## UE::Math::TIntVector4::ComponentMin

Source/Runtime/Core/Public/Math/IntVector.h, строка 1676 · function

```
TIntVector4 UE::Math::TIntVector4::ComponentMin(const TIntVector4 & Other) const
```

AST · строки 1676–1683

```
1678 Возвращает TIntVector4( FMath::Min(X, Other.X), FMath::Min(Y, Other.Y), FMath::Min(Z, Other.Z), FMath::Min(W, Other.W))
```

<a id="sym-1219362"></a>

## UE::Math::TIntVector4::AppendString

Source/Runtime/Core/Public/Math/IntVector.h, строка 1691 · function

```
void UE::Math::TIntVector4::AppendString(TStringBuilderBase<CharType> & Out) const
```

AST · строки 1691–1694

```
1693 Операция — Out << "X=" << X << " Y=" << Y << " Z=" << Z << " W=" << W
```

<a id="sym-1219363"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/IntVector.h, строка 1703 · function

```
TStringBuilderBase<CharType> & UE::Math::operator <<(TStringBuilderBase<CharType> & Builder,const TIntVector4 & Vector)
```

Границы Ctags · строки 1703–1707

```
1705 Вызывает Vector.AppendString(Builder)
1706 Возвращает Builder
```

<a id="sym-1219364"></a>

## UE::Math::TIntVector4::AppendString

Source/Runtime/Core/Public/Math/IntVector.h, строка 1714 · function

```
void UE::Math::TIntVector4::AppendString(FString & Out) const
```

AST · строки 1714–1719

```
1716 Объявляет — TStringBuilder<128> Builder;
1717 Операция — Builder << *this
1718 Вызывает Out.Append(Builder)
```

<a id="sym-1219365"></a>

## UE::Math::TIntVector4::ToString

Source/Runtime/Core/Public/Math/IntVector.h, строка 1726 · function

```
FString UE::Math::TIntVector4::ToString() const
```

AST · строки 1726–1731

```
1728 Объявляет — FString Out;
1729 Вызывает AppendString(Out)
1730 Возвращает Out
```

<a id="sym-1219366"></a>

## UE::Math::TIntVector4::InitFromString

Source/Runtime/Core/Public/Math/IntVector.h, строка 1740 · function

```
bool UE::Math::TIntVector4::InitFromString(const FString & InSourceString)
```

AST · строки 1740–1748

```
1742 Записывает в X значение Y = Z = W = 0
1745 Объявляет — const bool bSuccessful = FParse::Value(*InSourceString, TEXT("X="), X) && FParse::Value(*InSourceString, TEXT("Y="), Y) && FParse::Value(*InSourceString, TEXT("Z="), Z) && FParse::Value(*InSourceString, TEXT("W="), W);
1747 Возвращает bSuccessful
```

<a id="sym-1219367"></a>

## UE::Math::TIntVector4::DivideAndRoundUp

Source/Runtime/Core/Public/Math/IntVector.h, строка 1757 · function

```
TIntVector4 UE::Math::TIntVector4::DivideAndRoundUp(TIntVector4 Lhs,IntType Divisor)
```

AST · строки 1757–1764

```
1759 Возвращает TIntVector4( FMath::DivideAndRoundUp(Lhs.X, Divisor), FMath::DivideAndRoundUp(Lhs.Y, Divisor), FMath::DivideAndRoundUp(Lhs.Z, Divisor), FMath::DivideAndRoundUp(Lhs.W, Divisor))
```

<a id="sym-1219368"></a>

## UE::Math::TIntVector4::DivideAndRoundUp

Source/Runtime/Core/Public/Math/IntVector.h, строка 1766 · function

```
TIntVector4 UE::Math::TIntVector4::DivideAndRoundUp(TIntVector4 Lhs,TIntVector4 Divisor)
```

AST · строки 1766–1773

```
1768 Возвращает TIntVector4( FMath::DivideAndRoundUp(Lhs.X, Divisor.X), FMath::DivideAndRoundUp(Lhs.Y, Divisor.Y), FMath::DivideAndRoundUp(Lhs.Z, Divisor.Z), FMath::DivideAndRoundUp(Lhs.W, Divisor.W))
```

<a id="sym-1219369"></a>

## UE::Math::TIntVector4::Num

Source/Runtime/Core/Public/Math/IntVector.h, строка 1780 · function

```
int32 UE::Math::TIntVector4::Num()
```

AST · строки 1780–1783

```
1782 Возвращает 4
```

<a id="sym-1219370"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/IntVector.h, строка 1792 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TIntVector4 & Vector)
```

Границы Ctags · строки 1792–1795

```
1794 Возвращает Ar << Vector.X << Vector.Y << Vector.Z << Vector.W
```

<a id="sym-1219371"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/IntVector.h, строка 1797 · function

```
void UE::Math::operator <<(FStructuredArchive::FSlot Slot,TIntVector4 & Vector)
```

AST · строки 1797–1804

```
1799 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
1800 Операция — Record << SA_VALUE(TEXT("X"), Vector.X)
1801 Операция — Record << SA_VALUE(TEXT("Y"), Vector.Y)
1802 Операция — Record << SA_VALUE(TEXT("Z"), Vector.Z)
1803 Операция — Record << SA_VALUE(TEXT("W"), Vector.W)
```

<a id="sym-1219372"></a>

## UE::Math::TIntVector4::Serialize

Source/Runtime/Core/Public/Math/IntVector.h, строка 1806 · function

```
bool UE::Math::TIntVector4::Serialize(FArchive & Ar)
```

AST · строки 1806–1810

```
1808 Операция — Ar << *this
1809 Возвращает true
```

<a id="sym-1219373"></a>

## UE::Math::TIntVector4::SerializeFromMismatchedTag

Source/Runtime/Core/Public/Math/IntVector.h, строка 1812 · function

```
bool UE::Math::TIntVector4::SerializeFromMismatchedTag(FName StructTag,FArchive & Ar)
```

AST · строки 1812–1835

```
1814 Если (std::is_same_v<IntType, int32>)
1816   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, IntVector4, Int32Vector4, Int64Vector4)
1818 Иначе
1818   Если (std::is_same_v<IntType, int64>)
1820     Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, IntVector4, Int64Vector4, Int32Vector4)
1822   Иначе
1822     Если (std::is_same_v<IntType, uint32>)
1824       Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, UintVector4, Uint32Vector4, Uint64Vector4)
1826     Иначе
1826       Если (std::is_same_v<IntType, uint64>)
1828         Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, UintVector4, Uint64Vector4, Uint32Vector4)
1830       Иначе
1832         Операция — static_assert(sizeof(IntType) == 0, "Unimplemented");
1833         Возвращает false
```

<a id="sym-1219374"></a>

## UE::Math::TIntVector4::NoneValue

Source/Runtime/Core/Public/Math/IntVector.h, строка 1842 · prototype

```
const TIntVector4<IntType> UE::Math::TIntVector4::NoneValue(INDEX_NONE,INDEX_NONE,INDEX_NONE,INDEX_NONE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1219375"></a>

## UE::Math::GetTypeHash

Source/Runtime/Core/Public/Math/IntVector.h, строка 1851 · function

```
uint32 UE::Math::GetTypeHash(const TIntVector2<T> & Vector)
```

AST · строки 1851–1855

```
1854 Возвращает FCrc::MemCrc32(&Vector, sizeof(Vector))
```

<a id="sym-1219376"></a>

## UE::Math::GetTypeHash

Source/Runtime/Core/Public/Math/IntVector.h, строка 1864 · function

```
uint32 UE::Math::GetTypeHash(const TIntVector3<T> & Vector)
```

AST · строки 1864–1868

```
1867 Возвращает FCrc::MemCrc_DEPRECATED(&Vector, sizeof(Vector))
```

<a id="sym-1219377"></a>

## UE::Math::GetTypeHash

Source/Runtime/Core/Public/Math/IntVector.h, строка 1877 · function

```
uint32 UE::Math::GetTypeHash(const TIntVector4<T> & Vector)
```

AST · строки 1877–1881

```
1880 Возвращает FCrc::MemCrc32(&Vector, sizeof(Vector))
```

<a id="sym-1219378"></a>

## FInterpCurve::FInterpCurve

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 42 · function

```
FInterpCurve::FInterpCurve()
```

AST · строки 42–46

```
43 Инициализирует — : bIsLooped(false) , LoopKeyOffset(0.f)
45 Пустое тело функции.
```

<a id="sym-1219379"></a>

## FInterpCurve::AddPoint

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 57 · prototype

```
int32 FInterpCurve::AddPoint(const float InVal,const T & OutVal)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219400)

Комментарий исходника

```
Adds a new keypoint to the InterpCurve with the supplied In and Out value.

@param InVal
@param OutVal
@return The index of the new key.
```

<a id="sym-1219380"></a>

## FInterpCurve::MovePoint

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 68 · prototype

```
int32 FInterpCurve::MovePoint(int32 PointIndex,float NewInVal)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219401)

Комментарий исходника

```
Moves a keypoint to a new In value.

This may change the index of the keypoint, so the new key index is returned.

@param PointIndex
@param NewInVal
@return
```

<a id="sym-1219381"></a>

## FInterpCurve::Reset

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 71 · prototype

```
void FInterpCurve::Reset()
```

[Разбор связанной реализации](symbols-1220.md#sym-1219402)

Комментарий исходника

```
Clears all keypoints from InterpCurve.
```

<a id="sym-1219382"></a>

## FInterpCurve::SetLoopKey

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 74 · prototype

```
void FInterpCurve::SetLoopKey(float InLoopKey)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219403)

Комментарий исходника

```
Set loop key for curve
```

<a id="sym-1219383"></a>

## FInterpCurve::ClearLoopKey

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 77 · prototype

```
void FInterpCurve::ClearLoopKey()
```

[Разбор связанной реализации](symbols-1220.md#sym-1219404)

Комментарий исходника

```
Clear loop key for curve
```

<a id="sym-1219384"></a>

## FInterpCurve::Eval

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 83 · prototype

```
T FInterpCurve::Eval(const float InVal,const T & Default=T (ForceInit)) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219406)

Комментарий исходника

```
Evaluate the output for an arbitrary input value. 
For inputs outside the range of the keys, the first/last key value is assumed.
```

<a id="sym-1219385"></a>

## FInterpCurve::EvalDerivative

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 88 · prototype

```
T FInterpCurve::EvalDerivative(const float InVal,const T & Default=T (ForceInit)) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219407)

Комментарий исходника

```
Evaluate the derivative at a point on the curve.
```

<a id="sym-1219386"></a>

## FInterpCurve::EvalSecondDerivative

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 93 · prototype

```
T FInterpCurve::EvalSecondDerivative(const float InVal,const T & Default=T (ForceInit)) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219408)

Комментарий исходника

```
Evaluate the second derivative at a point on the curve.
```

<a id="sym-1219387"></a>

## FInterpCurve::FindNearest

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 102 · prototype

```
float FInterpCurve::FindNearest(const T & PointInSpace,float & OutDistanceSq) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219409)

Комментарий исходника

```
Find the nearest point on spline to the given point.

@param PointInSpace - the given point
@param OutDistanceSq - output - the squared distance between the given point and the closest found point.
@return The key (the 't' parameter) of the nearest point.
```

<a id="sym-1219388"></a>

## FInterpCurve::InaccurateFindNearest

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 107 · prototype

```
float FInterpCurve::InaccurateFindNearest(const T & PointInSpace,float & OutDistanceSq) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219410)

Комментарий исходника

```
@deprecated Use FindNearest instead.
```

<a id="sym-1219389"></a>

## FInterpCurve::FindNearest

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 117 · prototype

```
float FInterpCurve::FindNearest(const T & PointInSpace,float & OutDistanceSq,float & OutSegment) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219411)

Комментарий исходника

```
Find the nearest point on spline to the given point.

@param PointInSpace - the given point
@param OutDistanceSq - output - the squared distance between the given point and the closest found point.
@param OutSegment - output - the nearest segment to the given point.
@return The key (the 't' parameter) of the nearest point.
```

<a id="sym-1219390"></a>

## FInterpCurve::InaccurateFindNearest

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 122 · prototype

```
float FInterpCurve::InaccurateFindNearest(const T & PointInSpace,float & OutDistanceSq,float & OutSegment) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219412)

Комментарий исходника

```
@deprecated Use FindNearest instead.
```

<a id="sym-1219391"></a>

## FInterpCurve::FindNearestOnSegment

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 130 · prototype

```
float FInterpCurve::FindNearestOnSegment(const T & PointInSpace,int32 PtIdx,float & OutSquaredDistance) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219413)

Комментарий исходника

```
Find the nearest point (to the given point) on segment between Points[PtIdx] and Points[PtIdx+1]

@param PointInSpace - the given point
@return The key (the 't' parameter) of the found point.
```

<a id="sym-1219392"></a>

## FInterpCurve::InaccurateFindNearestOnSegment

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 135 · prototype

```
float FInterpCurve::InaccurateFindNearestOnSegment(const T & PointInSpace,int32 PtIdx,float & OutSquaredDistance) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219414)

Комментарий исходника

```
@deprecated Use FindNearestOnSegment instead.
```

<a id="sym-1219393"></a>

## FInterpCurve::AutoSetTangents

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 138 · prototype

```
void FInterpCurve::AutoSetTangents(float Tension=0.0f,bool bStationaryEndpoints=true)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219415)

Комментарий исходника

```
Automatically set the tangents on the curve based on surrounding points
```

<a id="sym-1219394"></a>

## FInterpCurve::CalcBounds

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 141 · prototype

```
void FInterpCurve::CalcBounds(T & OutMin,T & OutMax,const T & Default=T (ForceInit)) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219416)

Комментарий исходника

```
Calculate the min/max out value that can be returned by this InterpCurve.
```

<a id="sym-1219395"></a>

## FInterpCurve::GetKeyInterval

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 144 · prototype

```
FFloatInterval FInterpCurve::GetKeyInterval() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219417)

Комментарий исходника

```
Returns the interval of key for the curve points
```

<a id="sym-1219396"></a>

## operator <<

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 156 · function

```
FArchive & operator <<(FArchive & Ar,FInterpCurve & Curve)
```

Границы Ctags · строки 156–169

```
161 Операция — Ar << Curve.Points
162 Если (Ar.UEVer() >= VER_UE4_INTERPCURVE_SUPPORTS_LOOPING)
164   Операция — Ar << Curve.bIsLooped
165   Операция — Ar << Curve.LoopKeyOffset
168 Возвращает Ar
```

<a id="sym-1219397"></a>

## operator ==

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 174 · function

```
bool operator ==(const FInterpCurve & Curve1,const FInterpCurve & Curve2)
```

AST · строки 174–179

```
176 Возвращает (Curve1.Points == Curve2.Points && Curve1.bIsLooped == Curve2.bIsLooped && (!Curve1.bIsLooped || Curve1.LoopKeyOffset == Curve2.LoopKeyOffset))
```

<a id="sym-1219398"></a>

## operator !=

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 184 · function

```
bool operator !=(const FInterpCurve & Curve1,const FInterpCurve & Curve2)
```

AST · строки 184–187

```
186 Возвращает !(Curve1 == Curve2)
```

<a id="sym-1219399"></a>

## FInterpCurve::GetPointIndexForInputValue

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 192 · prototype

```
int32 FInterpCurve::GetPointIndexForInputValue(const float InValue) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219405)

Комментарий исходника

```
Finds the lower index of the two points whose input values bound the supplied input value.
```

<a id="sym-1219400"></a>

## FInterpCurve::AddPoint

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 200 · function

```
int32 FInterpCurve::AddPoint(const float InVal,const T & OutVal)
```

AST · строки 200–206

```
202 Объявляет — int32 i=0;
202 Цикл — for( i=0; i<Points.Num() && Points[i].InVal < InVal; i++)
202   Операция — ;
203 Вызывает Points.InsertUninitialized(i)
204 Записывает в Points[i] значение FInterpCurvePoint< T >(InVal, OutVal)
205 Возвращает i
```

<a id="sym-1219401"></a>

## FInterpCurve::MovePoint

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 210 · function

```
int32 FInterpCurve::MovePoint(int32 PointIndex,float NewInVal)
```

AST · строки 210–228

```
212 Если ( PointIndex < 0 || PointIndex >= Points.Num() )
213   Возвращает PointIndex
215 Объявляет — const T OutVal = Points[PointIndex].OutVal;
216 Объявляет — const EInterpCurveMode Mode = Points[PointIndex].InterpMode;
217 Объявляет — const T ArriveTan = Points[PointIndex].ArriveTangent;
218 Объявляет — const T LeaveTan = Points[PointIndex].LeaveTangent;
220 Вызывает Points.RemoveAt(PointIndex)
222 Объявляет — const int32 NewPointIndex = AddPoint( NewInVal, OutVal );
223 Записывает в Points[NewPointIndex].InterpMode значение Mode
224 Записывает в Points[NewPointIndex].ArriveTangent значение ArriveTan
225 Записывает в Points[NewPointIndex].LeaveTangent значение LeaveTan
227 Возвращает NewPointIndex
```

<a id="sym-1219402"></a>

## FInterpCurve::Reset

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 232 · function

```
void FInterpCurve::Reset()
```

Передаёт управление Points.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает Points.Empty()
```

<a id="sym-1219403"></a>

## FInterpCurve::SetLoopKey

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 239 · function

```
void FInterpCurve::SetLoopKey(float InLoopKey)
```

AST · строки 239–260

```
242 Если (Points.Num() == 0)
244   Записывает в bIsLooped значение false
245   Завершает вызов без значения
248 Объявляет — const float LastInKey = Points.Last().InVal;
249 Если (InLoopKey > LastInKey)
252   Записывает в bIsLooped значение true
253   Записывает в LoopKeyOffset значение InLoopKey - LastInKey
255 Иначе
258   Записывает в bIsLooped значение false
```

<a id="sym-1219404"></a>

## FInterpCurve::ClearLoopKey

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 264 · function

```
void FInterpCurve::ClearLoopKey()
```

Выполняет присваивание bIsLooped из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 264–267

```
266 Записывает в bIsLooped значение false
```

<a id="sym-1219405"></a>

## FInterpCurve::GetPointIndexForInputValue

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 271 · function

```
int32 FInterpCurve::GetPointIndexForInputValue(const float InValue) const
```

AST · строки 271–306

```
273 Объявляет — const int32 NumPoints = Points.Num();
274 Объявляет — const int32 LastPoint = NumPoints - 1;
276 Вызывает check(NumPoints > 0)
278 Если (InValue < Points[0].InVal)
280   Возвращает -1
283 Если (InValue >= Points[LastPoint].InVal)
285   Возвращает LastPoint
288 Объявляет — int32 MinIndex = 0;
289 Объявляет — int32 MaxIndex = NumPoints;
291 Цикл с условием — while (MaxIndex - MinIndex > 1)
293   Объявляет — int32 MidIndex = (MinIndex + MaxIndex) / 2;
295   Если (Points[MidIndex].InVal <= InValue)
297     Записывает в MinIndex значение MidIndex
299   Иначе
301     Записывает в MaxIndex значение MidIndex
305 Возвращает MinIndex
```

<a id="sym-1219406"></a>

## FInterpCurve::Eval

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 310 · function

```
T FInterpCurve::Eval(const float InVal,const T & Default) const
```

AST · строки 310–381

```
312 Объявляет — const int32 NumPoints = Points.Num();
313 Объявляет — const int32 LastPoint = NumPoints - 1;
316 Если (NumPoints == 0)
318   Возвращает Default
322 Если (FPlatformMath::IsNaN(InVal))
324   Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
325     Вызывает logOrEnsureNanError(TEXT("FInterpCurve<T>::Eval has InVal == NaN"))
327   Возвращает Default
331 Объявляет — const int32 Index = GetPointIndexForInputValue(InVal);
334 Если (Index == -1)
336   Возвращает Points[0].OutVal
340 Если (Index == LastPoint)
342   Если (!bIsLooped)
344     Возвращает Points[LastPoint].OutVal
346   Иначе
346     Если (InVal >= Points[LastPoint].InVal + LoopKeyOffset)
349       Возвращает Points[0].OutVal
354 Вызывает check(Index >= 0 && ((bIsLooped && Index < NumPoints) || (!bIsLooped && Index < LastPoint)))
355 Объявляет — const bool bLoopSegment = (bIsLooped && Index == LastPoint);
356 Объявляет — const int32 NextIndex = bLoopSegment ? 0 : (Index + 1);
358 Объявляет — const auto& PrevPoint = Points[Index];
359 Объявляет — const auto& NextPoint = Points[NextIndex];
361 Объявляет — const float Diff = bLoopSegment ? LoopKeyOffset : (NextPoint.InVal - PrevPoint.InVal);
363 Если (Diff > 0.0f && PrevPoint.InterpMode != CIM_Constant)
365   Объявляет — const float Alpha = (InVal - PrevPoint.InVal) / Diff;
366   Вызывает checkf(Alpha >= 0.0f && Alpha <= 1.0f, TEXT("Bad value in Eval(): in %f prev %f  diff %f alpha %f"), InVal, PrevPoint.InVal, Diff, Alpha)
368   Если (PrevPoint.InterpMode == CIM_Linear)
370     Возвращает FMath::Lerp(PrevPoint.OutVal, NextPoint.OutVal, Alpha)
372   Иначе
374     Возвращает FMath::CubicInterp(PrevPoint.OutVal, PrevPoint.LeaveTangent * Diff, NextPoint.OutVal, NextPoint.ArriveTangent * Diff, Alpha)
377 Иначе
379   Возвращает Points[Index].OutVal
```

<a id="sym-1219407"></a>

## FInterpCurve::EvalDerivative

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 385 · function

```
T FInterpCurve::EvalDerivative(const float InVal,const T & Default) const
```

AST · строки 385–457

```
387 Объявляет — const int32 NumPoints = Points.Num();
388 Объявляет — const int32 LastPoint = NumPoints - 1;
391 Если (NumPoints == 0)
393   Возвращает Default
397 Если (FPlatformMath::IsNaN(InVal))
399   Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
400     Вызывает logOrEnsureNanError(TEXT("FInterpCurve<T>::EvalDerivative has InVal == NaN"))
402   Возвращает Default
406 Объявляет — const int32 Index = GetPointIndexForInputValue(InVal);
409 Если (Index == -1)
411   Возвращает Points[0].LeaveTangent
415 Если (Index == LastPoint)
417   Если (!bIsLooped)
419     Возвращает Points[LastPoint].ArriveTangent
421   Иначе
421     Если (InVal >= Points[LastPoint].InVal + LoopKeyOffset)
424       Возвращает Points[0].ArriveTangent
429 Вызывает check(Index >= 0 && ((bIsLooped && Index < NumPoints) || (!bIsLooped && Index < LastPoint)))
430 Объявляет — const bool bLoopSegment = (bIsLooped && Index == LastPoint);
431 Объявляет — const int32 NextIndex = bLoopSegment ? 0 : (Index + 1);
433 Объявляет — const auto& PrevPoint = Points[Index];
434 Объявляет — const auto& NextPoint = Points[NextIndex];
436 Объявляет — const float Diff = bLoopSegment ? LoopKeyOffset : (NextPoint.InVal - PrevPoint.InVal);
438 Если (Diff > 0.0f && PrevPoint.InterpMode != CIM_Constant)
440   Если (PrevPoint.InterpMode == CIM_Linear)
442     Возвращает (NextPoint.OutVal - PrevPoint.OutVal) / Diff
444   Иначе
446     Объявляет — const float Alpha = (InVal - PrevPoint.InVal) / Diff;
447     Вызывает checkf(Alpha >= 0.0f && Alpha <= 1.0f, TEXT("Bad value in EvalDerivative(): in %f prev %f  diff %f alpha %f"), InVal, PrevPoint.InVal, Diff, Alpha)
449     Возвращает FMath::CubicInterpDerivative(PrevPoint.OutVal, PrevPoint.LeaveTangent * Diff, NextPoint.OutVal, NextPoint.ArriveTangent * Diff, Alpha) / Diff
452 Иначе
455   Возвращает T(ForceInit)
```

<a id="sym-1219408"></a>

## FInterpCurve::EvalSecondDerivative

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 460 · function

```
T FInterpCurve::EvalSecondDerivative(const float InVal,const T & Default) const
```

AST · строки 460–528

```
462 Объявляет — const int32 NumPoints = Points.Num();
463 Объявляет — const int32 LastPoint = NumPoints - 1;
466 Если (NumPoints == 0)
468   Возвращает Default
472 Если (FPlatformMath::IsNaN(InVal))
474   Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
475     Вызывает logOrEnsureNanError(TEXT("FInterpCurve<T>::EvalSecondDerivative has InVal == NaN"))
477   Возвращает Default
481 Объявляет — const int32 Index = GetPointIndexForInputValue(InVal);
484 Если (Index == -1)
486   Возвращает T(ForceInit)
490 Если (Index == LastPoint)
492   Если (!bIsLooped || (InVal >= Points[LastPoint].InVal + LoopKeyOffset))
494     Возвращает T(ForceInit)
499 Вызывает check(Index >= 0 && ((bIsLooped && Index < NumPoints) || (!bIsLooped && Index < LastPoint)))
500 Объявляет — const bool bLoopSegment = (bIsLooped && Index == LastPoint);
501 Объявляет — const int32 NextIndex = bLoopSegment ? 0 : (Index + 1);
503 Объявляет — const auto& PrevPoint = Points[Index];
504 Объявляет — const auto& NextPoint = Points[NextIndex];
506 Объявляет — const float Diff = bLoopSegment ? LoopKeyOffset : (NextPoint.InVal - PrevPoint.InVal);
508 Если (Diff > 0.0f && PrevPoint.InterpMode != CIM_Constant)
510   Если (PrevPoint.InterpMode == CIM_Linear)
513     Возвращает T(ForceInit)
515   Иначе
517     Объявляет — const float Alpha = (InVal - PrevPoint.InVal) / Diff;
518     Вызывает checkf(Alpha >= 0.0f && Alpha <= 1.0f, TEXT("Bad value in EvalSecondDerivative(): in %f prev %f  diff %f alpha %f"), InVal, PrevPoint.InVal, Diff, Alpha)
520     Возвращает FMath::CubicInterpSecondDerivative(PrevPoint.OutVal, PrevPoint.LeaveTangent * Diff, NextPoint.OutVal, NextPoint.ArriveTangent * Diff, Alpha) / (Diff * Diff)
523 Иначе
526   Возвращает T(ForceInit)
```

<a id="sym-1219409"></a>

## FInterpCurve::FindNearest

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 531 · function

```
float FInterpCurve::FindNearest(const T & PointInSpace,float & OutDistanceSq) const
```

AST · строки 531–535

```
533 Объявляет — float OutSegment;
534 Возвращает FindNearest(PointInSpace, OutDistanceSq, OutSegment)
```

<a id="sym-1219410"></a>

## FInterpCurve::InaccurateFindNearest

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 538 · function

```
float FInterpCurve::InaccurateFindNearest(const T & PointInSpace,float & OutDistanceSq) const
```

AST · строки 538–542

```
540 Объявляет — float OutSegment;
541 Возвращает FindNearest(PointInSpace, OutDistanceSq, OutSegment)
```

<a id="sym-1219411"></a>

## FInterpCurve::FindNearest

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 545 · function

```
float FInterpCurve::FindNearest(const T & PointInSpace,float & OutDistanceSq,float & OutSegment) const
```

AST · строки 545–579

```
547 Объявляет — const int32 NumPoints = Points.Num();
548 Объявляет — const int32 NumSegments = bIsLooped ? NumPoints : NumPoints - 1;
550 Если (NumPoints > 1)
552   Объявляет — float BestDistanceSq;
553   Объявляет — float BestResult = FindNearestOnSegment(PointInSpace, 0, BestDistanceSq);
554   Объявляет — float BestSegment = 0;
555   Цикл — for (int32 Segment = 1; Segment < NumSegments; ++Segment)
557     Объявляет — float LocalDistanceSq;
558     Объявляет — float LocalResult = FindNearestOnSegment(PointInSpace, Segment, LocalDistanceSq);
559     Если (LocalDistanceSq < BestDistanceSq)
561       Записывает в BestDistanceSq значение LocalDistanceSq
562       Записывает в BestResult значение LocalResult
563       Записывает в BestSegment значение (float)Segment
566   Записывает в OutDistanceSq значение BestDistanceSq
567   Записывает в OutSegment значение BestSegment
568   Возвращает BestResult
571 Если (NumPoints == 1)
573   Записывает в OutDistanceSq значение static_cast<float>((PointInSpace - Points[0].OutVal).SizeSquared())
574   Записывает в OutSegment значение 0
575   Возвращает Points[0].InVal
578 Возвращает 0.0f
```

<a id="sym-1219412"></a>

## FInterpCurve::InaccurateFindNearest

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 582 · function

```
float FInterpCurve::InaccurateFindNearest(const T & PointInSpace,float & OutDistanceSq,float & OutSegment) const
```

Возвращает результат FindNearest с аргументами PointInSpace, OutDistanceSq, OutSegment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–585

```
584 Возвращает FindNearest(PointInSpace, OutDistanceSq, OutSegment)
```

<a id="sym-1219413"></a>

## FInterpCurve::FindNearestOnSegment

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 588 · function

```
float FInterpCurve::FindNearestOnSegment(const T & PointInSpace,int32 PtIdx,float & OutSquaredDistance) const
```

AST · строки 588–668

```
590 Объявляет — const int32 NumPoints = Points.Num();
591 Объявляет — const int32 LastPoint = NumPoints - 1;
592 Объявляет — const int32 NextPtIdx = (bIsLooped && PtIdx == LastPoint) ? 0 : (PtIdx + 1);
593 Вызывает check(PtIdx >= 0 && ((bIsLooped && PtIdx < NumPoints) || (!bIsLooped && PtIdx < LastPoint)))
595 Объявляет — const float NextInVal = (bIsLooped && PtIdx == LastPoint) ? (Points[LastPoint].InVal + LoopKeyOffset) : Points[NextPtIdx].InVal;
597 Если (CIM_Constant == Points[PtIdx].InterpMode)
599   Объявляет — const float Distance1 = static_cast<float>((Points[PtIdx].OutVal - PointInSpace).SizeSquared());
600   Объявляет — const float Distance2 = static_cast<float>((Points[NextPtIdx].OutVal - PointInSpace).SizeSquared());
601   Если (Distance1 < Distance2)
603     Записывает в OutSquaredDistance значение Distance1
604     Возвращает Points[PtIdx].InVal
606   Записывает в OutSquaredDistance значение Distance2
607   Возвращает NextInVal
610 Объявляет — const float Diff = NextInVal - Points[PtIdx].InVal;
611 Если (CIM_Linear == Points[PtIdx].InterpMode)
614   Объявляет — const float A = static_cast<float>((Points[PtIdx].OutVal - PointInSpace) | (Points[NextPtIdx].OutVal - Points[PtIdx].OutVal));
615   Объявляет — const float B = static_cast<float>((Points[NextPtIdx].OutVal - Points[PtIdx].OutVal).SizeSquared());
616   Объявляет — const float V = FMath::Clamp(-A / B, 0.f, 1.f);
617   Записывает в OutSquaredDistance значение static_cast<float>((FMath::Lerp(Points[PtIdx].OutVal, Points[NextPtIdx].OutVal, V) - PointInSpace).SizeSquared())
618   Возвращает V * Diff + Points[PtIdx].InVal
622 Объявляет — const TArray<FInterpCurvePoint<T>>& PointsT = Points;
625 Объявляет — const T P0 = PointsT[PtIdx].OutVal - PointInSpace;
626 Объявляет — const T P1 = PointsT[NextPtIdx].OutVal - PointInSpace;
627 Объявляет — const T T0 = PointsT[PtIdx].LeaveTangent * Diff;
628 Объявляет — const T T1 = PointsT[NextPtIdx].ArriveTangent * Diff;
629 Объявляет — const T CubicCoeffs[4] = { P0, T0, -3 * P0 - 2 * T0 - T1 + 3 * P1, 2 * P0 + T0 + T1 - 2 * P1 };
634 Объявляет — double Coeffs[6];
635 Записывает в Coeffs[5] значение 3 * CubicCoeffs[3].Dot(CubicCoeffs[3])
636 Записывает в Coeffs[4] значение 5 * CubicCoeffs[3].Dot(CubicCoeffs[2])
637 Записывает в Coeffs[3] значение 4 * CubicCoeffs[3].Dot(CubicCoeffs[1]) + 2 * CubicCoeffs[2].Dot(CubicCoeffs[2])
638 Записывает в Coeffs[2] значение 3 * CubicCoeffs[2].Dot(CubicCoeffs[1]) + 3 * CubicCoeffs[3].Dot(CubicCoeffs[0])
639 Записывает в Coeffs[1] значение CubicCoeffs[1].Dot(CubicCoeffs[1]) + 2 * CubicCoeffs[0].Dot(CubicCoeffs[2])
640 Записывает в Coeffs[0] значение CubicCoeffs[0].Dot(CubicCoeffs[1])
643 Объявляет — float BestDistSq = static_cast<float>(P0.SizeSquared());
644 Объявляет — float BestParam = 0;
645 Объявляет — float EndDistSq = static_cast<float>(P1.SizeSquared());
646 Если (EndDistSq < BestDistSq)
648   Записывает в BestParam значение 1
649   Записывает в BestDistSq значение EndDistSq
652 Объявляет — UE::Math::TPolynomialRootSolver<double, 5> RootSolver(Coeffs, 0, 1);
653 Цикл — for (int32 RootIdx = 0; RootIdx < RootSolver.Roots.Num(); ++RootIdx)
655   Объявляет — T FoundPoint = FMath::CubicInterp(P0, T0, P1, T1, RootSolver.Roots[RootIdx]);
656   Объявляет — float RootDistSq = static_cast<float>(FoundPoint.SizeSquared());
657   Если (RootDistSq < BestDistSq)
659     Записывает в BestParam значение static_cast<float>(RootSolver.Roots[RootIdx])
660     Записывает в BestDistSq значение RootDistSq
664 Записывает в OutSquaredDistance значение BestDistSq
665 Возвращает BestParam * Diff + Points[PtIdx].InVal
```

<a id="sym-1219414"></a>

## FInterpCurve::InaccurateFindNearestOnSegment

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 671 · function

```
float FInterpCurve::InaccurateFindNearestOnSegment(const T & PointInSpace,int32 PtIdx,float & OutSquaredDistance) const
```

Возвращает результат FindNearestOnSegment с аргументами PointInSpace, PtIdx, OutSquaredDistance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 671–674

```
673 Возвращает FindNearestOnSegment(PointInSpace, PtIdx, OutSquaredDistance)
```

<a id="sym-1219415"></a>

## FInterpCurve::AutoSetTangents

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 677 · function

```
void FInterpCurve::AutoSetTangents(float Tension,bool bStationaryEndpoints)
```

AST · строки 677–742

```
679 Объявляет — const int32 NumPoints = Points.Num();
680 Объявляет — const int32 LastPoint = NumPoints - 1;
683 Цикл — for (int32 PointIndex = 0; PointIndex < NumPoints; PointIndex++)
685   Объявляет — const int32 PrevIndex = (PointIndex == 0) ? (bIsLooped ? LastPoint : 0) : (PointIndex - 1);
686   Объявляет — const int32 NextIndex = (PointIndex == LastPoint) ? (bIsLooped ? 0 : LastPoint) : (PointIndex + 1);
688   Объявляет — auto& ThisPoint = Points[PointIndex];
689   Объявляет — const auto& PrevPoint = Points[PrevIndex];
690   Объявляет — const auto& NextPoint = Points[NextIndex];
692   Если (ThisPoint.InterpMode == CIM_CurveAuto || ThisPoint.InterpMode == CIM_CurveAutoClamped)
694     Если (bStationaryEndpoints && (PointIndex == 0 || (PointIndex == LastPoint && !bIsLooped)))
697       Записывает в ThisPoint.ArriveTangent значение T(ForceInit)
698       Записывает в ThisPoint.LeaveTangent значение T(ForceInit)
700     Иначе
700       Если (PrevPoint.IsCurveKey())
702         Объявляет — const bool bWantClamping = (ThisPoint.InterpMode == CIM_CurveAutoClamped);
703         Объявляет — T Tangent;
705         Объявляет — const float PrevTime = (bIsLooped && PointIndex == 0) ? (ThisPoint.InVal - LoopKeyOffset) : PrevPoint.InVal;
706         Объявляет — const float NextTime = (bIsLooped && PointIndex == LastPoint) ? (ThisPoint.InVal + LoopKeyOffset) : NextPoint.InVal;
708         Вызывает ComputeCurveTangent( PrevTime, // Previous time PrevPoint.OutVal, // Previous point ThisPoint.InVal, // Current time ThisPoint.OutVal, // Current point NextTime, // Next time NextPoint.OutVal, // Next point Tension, // Tension bWantClamping, // Want clamping? Tangent)
719         Записывает в ThisPoint.ArriveTangent значение Tangent
720         Записывает в ThisPoint.LeaveTangent значение Tangent
722       Иначе
725         Записывает в ThisPoint.ArriveTangent значение PrevPoint.ArriveTangent
726         Записывает в ThisPoint.LeaveTangent значение PrevPoint.LeaveTangent
729   Иначе
729     Если (ThisPoint.InterpMode == CIM_Linear)
731       Записывает в ThisPoint.LeaveTangent значение NextPoint.OutVal - ThisPoint.OutVal
734       Записывает в ThisPoint.ArriveTangent значение PrevPoint.IsCurveKey() ? ThisPoint.LeaveTangent : ThisPoint.OutVal - PrevPoint.OutVal
736     Иначе
736       Если (ThisPoint.InterpMode == CIM_Constant)
738         Записывает в ThisPoint.ArriveTangent значение T(ForceInit)
739         Записывает в ThisPoint.LeaveTangent значение T(ForceInit)
```

<a id="sym-1219416"></a>

## FInterpCurve::CalcBounds

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 746 · function

```
void FInterpCurve::CalcBounds(T & OutMin,T & OutMax,const T & Default) const
```

AST · строки 746–773

```
748 Объявляет — const int32 NumPoints = Points.Num();
750 Если (NumPoints == 0)
752   Записывает в OutMin значение Default
753   Записывает в OutMax значение Default
755 Иначе
755   Если (NumPoints == 1)
757     Записывает в OutMin значение Points[0].OutVal
758     Записывает в OutMax значение Points[0].OutVal
760   Иначе
762     Записывает в OutMin значение Points[0].OutVal
763     Записывает в OutMax значение Points[0].OutVal
765     Объявляет — const int32 NumSegments = bIsLooped ? NumPoints : (NumPoints - 1);
767     Цикл — for (int32 Index = 0; Index < NumSegments; Index++)
769       Объявляет — const int32 NextIndex = (Index == NumPoints - 1) ? 0 : (Index + 1);
770       Вызывает CurveFindIntervalBounds(Points[Index], Points[NextIndex], OutMin, OutMax, 0.0f)
```

<a id="sym-1219417"></a>

## FInterpCurve::GetKeyInterval

Source/Runtime/Core/Public/Math/InterpCurve.h, строка 776 · function

```
FFloatInterval FInterpCurve::GetKeyInterval() const
```

AST · строки 776–784

```
778 Если (Points.IsEmpty())
780   Возвращает {}
783 Возвращает FFloatInterval(Points[0].InVal, Points.Last().InVal)
```

<a id="sym-1219418"></a>

## StaticEnum

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 43 · prototype

```
UEnum * StaticEnum()
```

Реализация для этой записи пока не установлена.

<a id="sym-1219419"></a>

## FInterpCurvePoint::FInterpCurvePoint

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 79 · prototype

```
FInterpCurvePoint::FInterpCurvePoint()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1219420"></a>

## FInterpCurvePoint::FInterpCurvePoint

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 88 · prototype

```
FInterpCurvePoint::FInterpCurvePoint(const float In,const T & Out)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219427)

Комментарий исходника

```
Constructor 

@param In input value that corresponds to this key
@param Out Output value of templated type
@note uses linear interpolation
```

<a id="sym-1219421"></a>

## FInterpCurvePoint::FInterpCurvePoint

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 99 · prototype

```
FInterpCurvePoint::FInterpCurvePoint(const float In,const T & Out,const T & InArriveTangent,const T & InLeaveTangent,const EInterpCurveMode InInterpMode)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219428)

Комментарий исходника

```
Constructor 

@param In input value that corresponds to this key
@param Out Output value of templated type
@param InArriveTangent Tangent of curve arriving at this point. 
@param InLeaveTangent Tangent of curve leaving from this point.
@param InInterpMode interpolation mode to use
```

<a id="sym-1219422"></a>

## FInterpCurvePoint::FInterpCurvePoint

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 106 · prototype

```
UE_FORCEINLINE_HINT FInterpCurvePoint::FInterpCurvePoint(EForceInit)
```

Комментарий исходника

```
Constructor which initializes all components to zero.

@param EForceInit Force init enum
```

<a id="sym-1219423"></a>

## FInterpCurvePoint::IsCurveKey

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 111 · prototype

```
UE_FORCEINLINE_HINT bool FInterpCurvePoint::IsCurveKey() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219430)

Комментарий исходника

```
@return true if the key value is using a curve interp mode, otherwise false
```

<a id="sym-1219424"></a>

## operator <<

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 123 · function

```
FArchive & operator <<(FArchive & Ar,FInterpCurvePoint & Point)
```

Границы Ctags · строки 123–129

```
125 Операция — Ar << Point.InVal << Point.OutVal
126 Операция — Ar << Point.ArriveTangent << Point.LeaveTangent
127 Операция — Ar << Point.InterpMode
128 Возвращает Ar
```

<a id="sym-1219425"></a>

## operator ==

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 134 · function

```
bool operator ==(const FInterpCurvePoint & Point1,const FInterpCurvePoint & Point2)
```

AST · строки 134–141

```
136 Возвращает (Point1.InVal == Point2.InVal && Point1.OutVal == Point2.OutVal && Point1.ArriveTangent == Point2.ArriveTangent && Point1.LeaveTangent == Point2.LeaveTangent && Point1.InterpMode == Point2.InterpMode)
```

<a id="sym-1219426"></a>

## operator !=

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 146 · function

```
bool operator !=(const FInterpCurvePoint & Point1,const FInterpCurvePoint & Point2)
```

AST · строки 146–149

```
148 Возвращает !(Point1 == Point2)
```

<a id="sym-1219427"></a>

## FInterpCurvePoint::FInterpCurvePoint

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 157 · function

```
FInterpCurvePoint::FInterpCurvePoint(const float In,const T & Out)
```

AST · строки 157–165

```
158 Инициализирует — : InVal(In) , OutVal(Out)
161 Вызывает FMemory::Memset( &ArriveTangent, 0, sizeof(T) )
162 Вызывает FMemory::Memset( &LeaveTangent, 0, sizeof(T) )
164 Записывает в InterpMode значение CIM_Linear
```

<a id="sym-1219428"></a>

## FInterpCurvePoint::FInterpCurvePoint

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 169 · function

```
FInterpCurvePoint::FInterpCurvePoint(const float In,const T & Out,const T & InArriveTangent,const T & InLeaveTangent,const EInterpCurveMode InInterpMode)
```

AST · строки 169–175

```
170 Инициализирует — : InVal(In) , OutVal(Out) , ArriveTangent(InArriveTangent) , LeaveTangent(InLeaveTangent) , InterpMode(InInterpMode)
175 Пустое тело функции.
```

<a id="sym-1219429"></a>

## FInterpCurvePoint::FInterpCurvePoint

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 178 · function

```
FInterpCurvePoint::FInterpCurvePoint(EForceInit)
```

AST · строки 178–185

```
180 Записывает в InVal значение 0.0f
181 Вызывает FMemory::Memset(&OutVal, 0, sizeof(T))
182 Вызывает FMemory::Memset(&ArriveTangent, 0, sizeof(T))
183 Вызывает FMemory::Memset(&LeaveTangent, 0, sizeof(T))
184 Записывает в InterpMode значение CIM_Linear
```

<a id="sym-1219430"></a>

## FInterpCurvePoint::IsCurveKey

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 188 · function

```
UE_FORCEINLINE_HINT bool FInterpCurvePoint::IsCurveKey() const
```

AST · строки 188–191

```
190 Возвращает ((InterpMode == CIM_CurveAuto) || (InterpMode == CIM_CurveAutoClamped) || (InterpMode == CIM_CurveUser) || (InterpMode == CIM_CurveBreak))
```

<a id="sym-1219431"></a>

## ClampFloatTangent

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 196 · prototype

```
float ClampFloatTangent(float PrevPointVal,float PrevTime,float CurPointVal,float CurTime,float NextPointVal,float NextTime)
```

Комментарий исходника

```
Clamps a tangent formed by the specified control point values
```

<a id="sym-1219432"></a>

## AutoCalcTangent

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 201 · function

```
void AutoCalcTangent(const T & PrevP,const T & P,const T & NextP,const U & Tension,T & OutTan)
```

AST · строки 201–204

```
203 Записывает в OutTan значение (1.f - Tension) * ( (P - PrevP) + (NextP - P) )
```

<a id="sym-1219433"></a>

## AutoCalcTangent

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 211 · function

```
void AutoCalcTangent(const FQuat & PrevP,const FQuat & P,const FQuat & NextP,const U & Tension,FQuat & OutTan)
```

Передаёт управление FQuat::CalcTangents с аргументами PrevP, P, NextP, Tension, OutTan. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает FQuat::CalcTangents(PrevP, P, NextP, Tension, OutTan)
```

<a id="sym-1219434"></a>

## ComputeCurveTangent

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 219 · function

```
void ComputeCurveTangent(float PrevTime,const T & PrevPoint,float CurTime,const T & CurPoint,float NextTime,const T & NextPoint,float Tension,bool bWantClamping,T & OutTangent)
```

AST · строки 219–233

```
228 Вызывает AutoCalcTangent( PrevPoint, CurPoint, NextPoint, Tension, OutTangent )
230 Объявляет — const float PrevToNextTimeDiff = FMath::Max< float >( UE_KINDA_SMALL_NUMBER, NextTime - PrevTime );
232 Обновляет OutTangent операцией /= с PrevToNextTimeDiff
```

<a id="sym-1219435"></a>

## ComputeClampableFloatVectorCurveTangent

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 241 · function

```
void ComputeClampableFloatVectorCurveTangent(float PrevTime,const T & PrevPoint,float CurTime,const T & CurPoint,float NextTime,const T & NextPoint,float Tension,bool bWantClamping,T & OutTangent)
```

AST · строки 241–285

```
249 Если ( bWantClamping )
252   Объявляет — float* PrevPointVal = ( float* )&PrevPoint;
253   Объявляет — float* CurPointVal = ( float* )&CurPoint;
254   Объявляет — float* NextPointVal = ( float* )&NextPoint;
255   Объявляет — float* OutTangentVal = ( float* )&OutTangent;
256   Цикл — for( int32 CurValPos = 0; CurValPos < sizeof( T ); CurValPos += sizeof( float ) )
259     Объявляет — const float ClampedTangent = ClampFloatTangent( *PrevPointVal, PrevTime, *CurPointVal, CurTime, *NextPointVal, NextTime );
266     Записывает в *OutTangentVal значение ( 1.0f - Tension ) * ClampedTangent
270     Операция — ++OutTangentVal
271     Операция — ++PrevPointVal
272     Операция — ++CurPointVal
273     Операция — ++NextPointVal
276 Иначе
279   Вызывает AutoCalcTangent( PrevPoint, CurPoint, NextPoint, Tension, OutTangent )
281   Объявляет — const float PrevToNextTimeDiff = FMath::Max< float >( UE_KINDA_SMALL_NUMBER, NextTime - PrevTime );
283   Обновляет OutTangent операцией /= с PrevToNextTimeDiff
```

<a id="sym-1219436"></a>

## ComputeCurveTangent

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 289 · function

```
void ComputeCurveTangent(float PrevTime,const float & PrevPoint,float CurTime,const float & CurPoint,float NextTime,const float & NextPoint,float Tension,bool bWantClamping,float & OutTangent)
```

Передаёт управление ComputeClampableFloatVectorCurveTangent с аргументами  PrevTime, PrevPoint, CurTime, CurPoint, NextTime, NextPoint, Tension, bWantClamping, OutTangent . Сам вызов записан как отдельная инструкция.

AST · строки 289–301

```
296 Вызывает ComputeClampableFloatVectorCurveTangent( PrevTime, PrevPoint, CurTime, CurPoint, NextTime, NextPoint, Tension, bWantClamping, OutTangent )
```

<a id="sym-1219437"></a>

## ComputeCurveTangent

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 305 · function

```
void ComputeCurveTangent(float PrevTime,const FVector & PrevPoint,float CurTime,const FVector & CurPoint,float NextTime,const FVector & NextPoint,float Tension,bool bWantClamping,FVector & OutTangent)
```

Передаёт управление ComputeClampableFloatVectorCurveTangent с аргументами  PrevTime, PrevPoint, CurTime, CurPoint, NextTime, NextPoint, Tension, bWantClamping, OutTangent . Сам вызов записан как отдельная инструкция.

AST · строки 305–317

```
312 Вызывает ComputeClampableFloatVectorCurveTangent( PrevTime, PrevPoint, CurTime, CurPoint, NextTime, NextPoint, Tension, bWantClamping, OutTangent )
```

<a id="sym-1219438"></a>

## ComputeCurveTangent

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 321 · function

```
void ComputeCurveTangent(float PrevTime,const FVector2D & PrevPoint,float CurTime,const FVector2D & CurPoint,float NextTime,const FVector2D & NextPoint,float Tension,bool bWantClamping,FVector2D & OutTangent)
```

Передаёт управление ComputeClampableFloatVectorCurveTangent с аргументами  PrevTime, PrevPoint, CurTime, CurPoint, NextTime, NextPoint, Tension, bWantClamping, OutTangent . Сам вызов записан как отдельная инструкция.

AST · строки 321–333

```
328 Вызывает ComputeClampableFloatVectorCurveTangent( PrevTime, PrevPoint, CurTime, CurPoint, NextTime, NextPoint, Tension, bWantClamping, OutTangent )
```

<a id="sym-1219439"></a>

## ComputeCurveTangent

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 337 · function

```
void ComputeCurveTangent(float PrevTime,const FTwoVectors & PrevPoint,float CurTime,const FTwoVectors & CurPoint,float NextTime,const FTwoVectors & NextPoint,float Tension,bool bWantClamping,FTwoVectors & OutTangent)
```

Передаёт управление ComputeClampableFloatVectorCurveTangent с аргументами  PrevTime, PrevPoint, CurTime, CurPoint, NextTime, NextPoint, Tension, bWantClamping, OutTangent . Сам вызов записан как отдельная инструкция.

AST · строки 337–349

```
344 Вызывает ComputeClampableFloatVectorCurveTangent( PrevTime, PrevPoint, CurTime, CurPoint, NextTime, NextPoint, Tension, bWantClamping, OutTangent )
```

<a id="sym-1219440"></a>

## CurveFloatFindIntervalBounds

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 359 · prototype

```
void CurveFloatFindIntervalBounds(const FInterpCurvePoint<float> & Start,const FInterpCurvePoint<float> & End,float & CurrentMin,float & CurrentMax)
```

Комментарий исходника

```
Calculate bounds of float intervals

@param Start interp curve point at Start
@param End interp curve point at End
@param CurrentMin Input and Output could be updated if needs new interval minimum bound
@param CurrentMax  Input and Output could be updated if needs new interval maximmum bound
```

<a id="sym-1219441"></a>

## CurveVector2DFindIntervalBounds

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 370 · prototype

```
void CurveVector2DFindIntervalBounds(const FInterpCurvePoint<FVector2D> & Start,const FInterpCurvePoint<FVector2D> & End,FVector2D & CurrentMin,FVector2D & CurrentMax)
```

Комментарий исходника

```
Calculate bounds of 2D vector intervals

@param Start interp curve point at Start
@param End interp curve point at End
@param CurrentMin Input and Output could be updated if needs new interval minimum bound
@param CurrentMax  Input and Output could be updated if needs new interval maximmum bound
```

<a id="sym-1219442"></a>

## CurveVectorFindIntervalBounds

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 381 · prototype

```
void CurveVectorFindIntervalBounds(const FInterpCurvePoint<FVector> & Start,const FInterpCurvePoint<FVector> & End,FVector & CurrentMin,FVector & CurrentMax)
```

Комментарий исходника

```
Calculate bounds of vector intervals

@param Start interp curve point at Start
@param End interp curve point at End
@param CurrentMin Input and Output could be updated if needs new interval minimum bound
@param CurrentMax  Input and Output could be updated if needs new interval maximmum bound
```

<a id="sym-1219443"></a>

## CurveTwoVectorsFindIntervalBounds

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 392 · prototype

```
void CurveTwoVectorsFindIntervalBounds(const FInterpCurvePoint<FTwoVectors> & Start,const FInterpCurvePoint<FTwoVectors> & End,FTwoVectors & CurrentMin,FTwoVectors & CurrentMax)
```

Комментарий исходника

```
Calculate bounds of twovector intervals

@param Start interp curve point at Start
@param End interp curve point at End
@param CurrentMin Input and Output could be updated if needs new interval minimum bound
@param CurrentMax  Input and Output could be updated if needs new interval maximmum bound
```

<a id="sym-1219444"></a>

## CurveLinearColorFindIntervalBounds

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 403 · prototype

```
void CurveLinearColorFindIntervalBounds(const FInterpCurvePoint<FLinearColor> & Start,const FInterpCurvePoint<FLinearColor> & End,FLinearColor & CurrentMin,FLinearColor & CurrentMax)
```

Комментарий исходника

```
Calculate bounds of color intervals

@param Start interp curve point at Start
@param End interp curve point at End
@param CurrentMin Input and Output could be updated if needs new interval minimum bound
@param CurrentMax  Input and Output could be updated if needs new interval maximmum bound
```

<a id="sym-1219445"></a>

## CurveFindIntervalBounds

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 407 · function

```
void CurveFindIntervalBounds(const FInterpCurvePoint<T> & Start,const FInterpCurvePoint<T> & End,T & CurrentMin,T & CurrentMax,const U & Dummy)
```

AST · строки 407–408

```
408 Пустое тело функции.
```

<a id="sym-1219446"></a>

## CurveFindIntervalBounds

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 412 · function

```
void CurveFindIntervalBounds(const FInterpCurvePoint<float> & Start,const FInterpCurvePoint<float> & End,float & CurrentMin,float & CurrentMax,const U & Dummy)
```

Передаёт управление CurveFloatFindIntervalBounds с аргументами Start, End, CurrentMin, CurrentMax. Сам вызов записан как отдельная инструкция.

AST · строки 412–415

```
414 Вызывает CurveFloatFindIntervalBounds(Start, End, CurrentMin, CurrentMax)
```

<a id="sym-1219447"></a>

## CurveFindIntervalBounds

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 419 · function

```
void CurveFindIntervalBounds(const FInterpCurvePoint<FVector2D> & Start,const FInterpCurvePoint<FVector2D> & End,FVector2D & CurrentMin,FVector2D & CurrentMax,const U & Dummy)
```

Передаёт управление CurveVector2DFindIntervalBounds с аргументами Start, End, CurrentMin, CurrentMax. Сам вызов записан как отдельная инструкция.

AST · строки 419–422

```
421 Вызывает CurveVector2DFindIntervalBounds(Start, End, CurrentMin, CurrentMax)
```

<a id="sym-1219448"></a>

## CurveFindIntervalBounds

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 426 · function

```
void CurveFindIntervalBounds(const FInterpCurvePoint<FVector> & Start,const FInterpCurvePoint<FVector> & End,FVector & CurrentMin,FVector & CurrentMax,const U & Dummy)
```

Передаёт управление CurveVectorFindIntervalBounds с аргументами Start, End, CurrentMin, CurrentMax. Сам вызов записан как отдельная инструкция.

AST · строки 426–429

```
428 Вызывает CurveVectorFindIntervalBounds(Start, End, CurrentMin, CurrentMax)
```

<a id="sym-1219449"></a>

## CurveFindIntervalBounds

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 433 · function

```
void CurveFindIntervalBounds(const FInterpCurvePoint<FTwoVectors> & Start,const FInterpCurvePoint<FTwoVectors> & End,FTwoVectors & CurrentMin,FTwoVectors & CurrentMax,const U & Dummy)
```

Передаёт управление CurveTwoVectorsFindIntervalBounds с аргументами Start, End, CurrentMin, CurrentMax. Сам вызов записан как отдельная инструкция.

AST · строки 433–436

```
435 Вызывает CurveTwoVectorsFindIntervalBounds(Start, End, CurrentMin, CurrentMax)
```

<a id="sym-1219450"></a>

## CurveFindIntervalBounds

Source/Runtime/Core/Public/Math/InterpCurvePoint.h, строка 440 · function

```
void CurveFindIntervalBounds(const FInterpCurvePoint<FLinearColor> & Start,const FInterpCurvePoint<FLinearColor> & End,FLinearColor & CurrentMin,FLinearColor & CurrentMax,const U & Dummy)
```

Передаёт управление CurveLinearColorFindIntervalBounds с аргументами Start, End, CurrentMin, CurrentMax. Сам вызов записан как отдельная инструкция.

AST · строки 440–443

```
442 Вызывает CurveLinearColorFindIntervalBounds(Start, End, CurrentMin, CurrentMax)
```

<a id="sym-1219451"></a>

## TIntervalTraits::Max

Source/Runtime/Core/Public/Math/Interval.h, строка 18 · function

```
ElementType TIntervalTraits::Max()
```

AST · строки 18–21

```
20 Возвращает TNumericLimits<ElementType>::Max()
```

<a id="sym-1219452"></a>

## TIntervalTraits::Lowest

Source/Runtime/Core/Public/Math/Interval.h, строка 23 · function

```
ElementType TIntervalTraits::Lowest()
```

AST · строки 23–26

```
25 Возвращает TNumericLimits<ElementType>::Lowest()
```

<a id="sym-1219453"></a>

## TInterval::TInterval

Source/Runtime/Core/Public/Math/Interval.h, строка 47 · function

```
TInterval::TInterval()
```

AST · строки 47–50

```
48 Инициализирует — : Min(TIntervalTraits<ElementType>::Max()) , Max(TIntervalTraits<ElementType>::Lowest())
50 Пустое тело функции.
```

<a id="sym-1219454"></a>

## TInterval::TInterval

Source/Runtime/Core/Public/Math/Interval.h, строка 58 · function

```
TInterval::TInterval(ElementType InMin,ElementType InMax)
```

AST · строки 58–61

```
59 Инициализирует — : Min(InMin) , Max(InMax)
61 Пустое тело функции.
```

<a id="sym-1219455"></a>

## TInterval::operator +=

Source/Runtime/Core/Public/Math/Interval.h, строка 70 · function

```
void TInterval::operator +=(ElementType X)
```

AST · строки 70–77

```
72 Если (IsValid())
74   Обновляет Min операцией += с X
75   Обновляет Max операцией += с X
```

<a id="sym-1219456"></a>

## TInterval::operator -=

Source/Runtime/Core/Public/Math/Interval.h, строка 84 · function

```
void TInterval::operator -=(ElementType X)
```

AST · строки 84–91

```
86 Если (IsValid())
88   Обновляет Min операцией -= с X
89   Обновляет Max операцией -= с X
```

<a id="sym-1219457"></a>

## TInterval::operator ==

Source/Runtime/Core/Public/Math/Interval.h, строка 99 · function

```
bool TInterval::operator ==(const TInterval & Other) const
```

AST · строки 99–102

```
101 Возвращает Min == Other.Min && Max == Other.Max
```

<a id="sym-1219458"></a>

## TInterval::operator !=

Source/Runtime/Core/Public/Math/Interval.h, строка 110 · function

```
bool TInterval::operator !=(const TInterval & Other) const
```

AST · строки 110–113

```
112 Возвращает (Min != Other.Min) || (Max != Other.Max)
```

<a id="sym-1219459"></a>

## TInterval::Size

Source/Runtime/Core/Public/Math/Interval.h, строка 122 · function

```
ElementType TInterval::Size() const
```

AST · строки 122–125

```
124 Возвращает (Max - Min)
```

<a id="sym-1219460"></a>

## TInterval::IsValid

Source/Runtime/Core/Public/Math/Interval.h, строка 132 · function

```
bool TInterval::IsValid() const
```

AST · строки 132–135

```
134 Возвращает (Min <= Max)
```

<a id="sym-1219461"></a>

## TInterval::Contains

Source/Runtime/Core/Public/Math/Interval.h, строка 143 · function

```
bool TInterval::Contains(const ElementType & Element) const
```

AST · строки 143–146

```
145 Возвращает IsValid() && (Element >= Min && Element <= Max)
```

<a id="sym-1219462"></a>

## TInterval::Expand

Source/Runtime/Core/Public/Math/Interval.h, строка 153 · function

```
void TInterval::Expand(ElementType ExpandAmount)
```

AST · строки 153–160

```
155 Если (IsValid())
157   Обновляет Min операцией -= с ExpandAmount
158   Обновляет Max операцией += с ExpandAmount
```

<a id="sym-1219463"></a>

## TInterval::Include

Source/Runtime/Core/Public/Math/Interval.h, строка 167 · function

```
void TInterval::Include(ElementType X)
```

AST · строки 167–186

```
169 Если (!IsValid())
171   Записывает в Min значение X
172   Записывает в Max значение X
174 Иначе
176   Если (X < Min)
178     Записывает в Min значение X
181   Если (X > Max)
183     Записывает в Max значение X
```

<a id="sym-1219464"></a>

## TInterval::Interpolate

Source/Runtime/Core/Public/Math/Interval.h, строка 194 · function

```
ElementType TInterval::Interpolate(float Alpha) const
```

AST · строки 194–202

```
196 Если (IsValid())
198   Возвращает Min + ElementType(Alpha*Size())
201 Возвращает ElementType()
```

<a id="sym-1219465"></a>

## TInterval::Clamp

Source/Runtime/Core/Public/Math/Interval.h, строка 210 · function

```
ElementType TInterval::Clamp(ElementType X) const
```

AST · строки 210–218

```
212 Если (!IsValid())
214   Возвращает ElementType()
217 Возвращает FMath::Clamp(X, Min, Max)
```

<a id="sym-1219466"></a>

## TInterval::GetRangePct

Source/Runtime/Core/Public/Math/Interval.h, строка 225 · function

```
ElementType TInterval::GetRangePct(ElementType X) const
```

AST · строки 225–233

```
227 Если (!IsValid())
229   Возвращает ElementType()
232 Возвращает FMath::GetRangePct(Min, Max, X)
```

<a id="sym-1219467"></a>

## Intersect

Source/Runtime/Core/Public/Math/Interval.h, строка 243 · function

```
TInterval Intersect(const TInterval & A,const TInterval & B)
```

AST · строки 243–251

```
245 Если (A.IsValid() && B.IsValid())
247   Возвращает TInterval(FMath::Max(A.Min, B.Min), FMath::Min(A.Max, B.Max))
250 Возвращает TInterval()
```

<a id="sym-1219468"></a>

## operator <<

Source/Runtime/Core/Public/Math/Interval.h, строка 260 · function

```
class:FArchive & operator <<(class FArchive & Ar,TInterval & Interval)
```

Границы Ctags · строки 260–263

```
262 Возвращает Ar << Interval.Min << Interval.Max
```

<a id="sym-1219469"></a>

## GetTypeHash

Source/Runtime/Core/Public/Math/Interval.h, строка 271 · function

```
uint32 GetTypeHash(const TInterval & Interval)
```

AST · строки 271–274

```
273 Возвращает HashCombine(GetTypeHash(Interval.Min), GetTypeHash(Interval.Max))
```

<a id="sym-1219470"></a>

## UE::Math::TInverseRotationMatrix::TInverseRotationMatrix

Source/Runtime/Core/Public/Math/InverseRotationMatrix.h, строка 24 · prototype

```
UE::Math::TInverseRotationMatrix::TInverseRotationMatrix(const TRotator<T> & Rot)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219472)

Комментарий исходника

```
Constructor.

@param Rot rotation
```

<a id="sym-1219471"></a>

## UE::Math::TInverseRotationMatrix::TInverseRotationMatrix

Source/Runtime/Core/Public/Math/InverseRotationMatrix.h, строка 28 · function

```
UE::Math::TInverseRotationMatrix::TInverseRotationMatrix(const TInverseRotationMatrix<FArg> & From)
```

AST · строки 28–31

```
29 Инициализирует — : TMatrix<T>(From)
30 Пустое тело функции.
```

<a id="sym-1219472"></a>

## UE::Math::TInverseRotationMatrix::TInverseRotationMatrix

Source/Runtime/Core/Public/Math/InverseRotationMatrix.h, строка 35 · function

```
UE::Math::TInverseRotationMatrix::TInverseRotationMatrix(const TRotator<T> & Rot)
```

AST · строки 35–53

```
36 Инициализирует — : TMatrix<T>( TMatrix<T>( // Yaw TPlane<T>(+FMath::Cos(Rot.Yaw * UE_PI / 180.f), -FMath::Sin(Rot.Yaw * UE_PI / 180.f), 0.0f, 0.0f), TPlane<T>(+FMath::Sin(Rot.Yaw * UE_PI / 180.f), +FMath::Cos(Rot.Yaw * UE_PI / 180.f), 0.0f, 0.0f), TPlane<T>(0.0f, 0.0f, 1.0f, 0.0f), TPlane<T>(0.0f, 0.0f, 0.0f, 1.0f)) * TMatrix<T>( // Pitch TPlane<T>(+FMath::Cos(Rot.Pitch * UE_PI / 180.f), 0.0f, -FMath::Sin(Rot.Pitch * UE_PI / 180.f), 0.0f), TPlane<T>(0.0f, 1.0f, 0.0f, 0.0f), TPlane<T>(+FMath::Sin(Rot.Pitch * UE_PI / 180.f), 0.0f, +FMath::Cos(Rot.Pitch * UE_PI / 180.f), 0.0f), TPlane<T>(0.0f, 0.0f, 0.0f, 1.0f)) * TMatrix<T>( // Roll TPlane<T>(1.0f, 0.0f, 0.0f, 0.0f), TPlane<T>(0.0f, +FMath::Cos(Rot.Roll * UE_PI / 180.f), +FMath::Sin(Rot.Roll * UE_PI / 180.f), 0.0f), TPlane<T>(0.0f, -FMath::Sin(Rot.Roll * UE_PI / 180.f), +FMath::Cos(Rot.Roll * UE_PI / 180.f), 0.0f), TPlane<T>(0.0f, 0.0f, 0.0f, 1.0f)) )
53 Пустое тело функции.
```

<a id="sym-1219473"></a>

## UE::Math::FLinearFeedbackShiftRegister::FLinearFeedbackShiftRegister

Source/Runtime/Core/Public/Math/LFSR.h, строка 20 · function

```
UE::Math::FLinearFeedbackShiftRegister::FLinearFeedbackShiftRegister()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1219474"></a>

## UE::Math::FLinearFeedbackShiftRegister::GetNextValue

Source/Runtime/Core/Public/Math/LFSR.h, строка 25 · function

```
uint32 UE::Math::FLinearFeedbackShiftRegister::GetNextValue(uint32 N)
```

Возвращает результат GetNextValueInternal с аргументами N, /*IncludeLast*/false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает GetNextValueInternal(N, /*IncludeLast*/false)
```

<a id="sym-1219475"></a>

## UE::Math::FLinearFeedbackShiftRegister::GetNextValueWithLast

Source/Runtime/Core/Public/Math/LFSR.h, строка 33 · function

```
uint32 UE::Math::FLinearFeedbackShiftRegister::GetNextValueWithLast(uint32 N)
```

Возвращает результат GetNextValueInternal с аргументами N, /*IncludeLast*/true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает GetNextValueInternal(N, /*IncludeLast*/true)
```

<a id="sym-1219476"></a>

## UE::Math::FLinearFeedbackShiftRegister::GetNextValueInternal

Source/Runtime/Core/Public/Math/LFSR.h, строка 43 · function

```
uint32 UE::Math::FLinearFeedbackShiftRegister::GetNextValueInternal(uint32 N,bool IncludeLast)
```

AST · строки 43–125

```
46 Объявляет — auto CalcLFSRValue = [&](uint32 Taps0, uint32 Taps1, uint32 Taps2, uint32 Taps3, uint32 Mask) { if (IncludeLast && State == 0) { // LFSR loops over 2^m-1 values excluding 0. The returned value has -1 apply to get 0. So we need to generate the last 2^N-1 value. // We use LFSRCache==0 to detect that case and return the last mask value being 0. State = StartState; return Mask; } // Update the cach value. uint32 Tap = ((Taps0 & State) == 0 ? 0 : 1) ^ ((Taps1 & State) == 0 ? 0 : 1); if (Taps2 > 0) { Tap ^= ((Taps2 & State) == 0 ? 0 : 1); } if (Taps3 > 0) { Tap ^= ((Taps3 & State) == 0 ? 0 : 1); } State = ((State << 1) | Tap) & Mask; uint32 ValueToReturn = State - 1; if (IncludeLast && State == StartState) { State = 0; } return ValueToReturn % Mask; };
77 Вызывает check(N >= 2 && N <=12)
79 Объявляет — uint32 NewValue = 0;
80 Если (N == 2)
82   Записывает в NewValue значение CalcLFSRValue(1 << 1, 1 << 0, 0, 0, 0x3)
84 Иначе
84   Если (N == 3)
86     Записывает в NewValue значение CalcLFSRValue(1 << 2, 1 << 1, 0, 0, 0x7)
88   Иначе
88     Если (N == 4)
90       Записывает в NewValue значение CalcLFSRValue(1 << 3, 1 << 2, 0, 0, 0xF)
92     Иначе
92       Если (N == 5)
94         Записывает в NewValue значение CalcLFSRValue(1 << 4, 1 << 2, 0, 0, 0x1F)
96       Иначе
96         Если (N == 6)
98           Записывает в NewValue значение CalcLFSRValue(1 << 5, 1 << 4, 0, 0, 0x3F)
100         Иначе
100           Если (N == 7)
102             Записывает в NewValue значение CalcLFSRValue(1 << 6, 1 << 5, 0, 0, 0x7F)
104           Иначе
104             Если (N == 8)
106               Записывает в NewValue значение CalcLFSRValue(1 << 7, 1 << 5, 1 << 4, 1 << 3, 0xFF)
108             Иначе
108               Если (N == 9)
110                 Записывает в NewValue значение CalcLFSRValue(1 << 8, 1 << 4, 0, 0, 0x1FF)
112               Иначе
112                 Если (N == 10)
114                   Записывает в NewValue значение CalcLFSRValue(1 << 9, 1 << 6, 0, 0, 0x3FF)
116                 Иначе
116                   Если (N == 11)
118                     Записывает в NewValue значение CalcLFSRValue(1 << 10, 1 << 10, 0, 0, 0x7FF)
120                   Иначе
120                     Если (N == 12)
122                       Записывает в NewValue значение CalcLFSRValue(1 << 11, 1 << 10, 1 << 9, 1 << 3, 0xFFF)
124 Возвращает NewValue
```

<a id="sym-1219477"></a>

## UE::Math::FLinearFeedbackShiftRegister::GetNextValueInternal::__anonee8deee40102

Source/Runtime/Core/Public/Math/LFSR.h, строка 47 · function

```
UE::Math::FLinearFeedbackShiftRegister::GetNextValueInternal::__anonee8deee40102(uint32 Taps0, uint32 Taps1, uint32 Taps2, uint32 Taps3, uint32 Mask)
```

Лямбда AST · строки 47–75

```
46 Захват лямбды — [&]
48 Если (IncludeLast && State == 0)
52   Записывает в State значение StartState
53   Возвращает Mask
57 Объявляет — uint32 Tap = ((Taps0 & State) == 0 ? 0 : 1) ^ ((Taps1 & State) == 0 ? 0 : 1);
58 Если (Taps2 > 0)
60   Обновляет Tap операцией ^= с ((Taps2 & State) == 0 ? 0 : 1)
62 Если (Taps3 > 0)
64   Обновляет Tap операцией ^= с ((Taps3 & State) == 0 ? 0 : 1)
66 Записывает в State значение ((State << 1) | Tap) & Mask
68 Объявляет — uint32 ValueToReturn = State - 1;
69 Если (IncludeLast && State == StartState)
71   Записывает в State значение 0
74 Возвращает ValueToReturn % Mask
```

<a id="sym-1219478"></a>

## UE::Math::TMatrix::DiagnosticCheckNaN

Source/Runtime/Core/Public/Math/Matrix.h, строка 56 · function

```
void UE::Math::TMatrix::DiagnosticCheckNaN() const
```

AST · строки 56–62

```
58 Если (ContainsNaN())
60   Вызывает logOrEnsureNanError(TEXT("FMatrix contains NaN: %s"), *ToString())
```

<a id="sym-1219479"></a>

## UE::Math::TMatrix::DiagnosticCheckNaN

Source/Runtime/Core/Public/Math/Matrix.h, строка 64 · function

```
void UE::Math::TMatrix::DiagnosticCheckNaN() const
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1219480"></a>

## UE::Math::TMatrix::TMatrix

Source/Runtime/Core/Public/Math/Matrix.h, строка 69 · prototype

```
UE::Math::TMatrix::TMatrix()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1219481"></a>

## UE::Math::TMatrix::TMatrix

Source/Runtime/Core/Public/Math/Matrix.h, строка 76 · function

```
UE::Math::TMatrix::TMatrix(EForceInit)
```

AST · строки 76–79

```
78 Вызывает FMemory::Memzero(this, sizeof(*this))
```

<a id="sym-1219482"></a>

## UE::Math::TMatrix::TMatrix

Source/Runtime/Core/Public/Math/Matrix.h, строка 89 · prototype

```
UE::Math::TMatrix::TMatrix(const TPlane<T> & InX,const TPlane<T> & InY,const TPlane<T> & InZ,const TPlane<T> & InW)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219558)

Комментарий исходника

```
Constructor.

@param InX X plane
@param InY Y plane
@param InZ Z plane
@param InW W plane
```

<a id="sym-1219483"></a>

## UE::Math::TMatrix::TMatrix

Source/Runtime/Core/Public/Math/Matrix.h, строка 99 · prototype

```
UE::Math::TMatrix::TMatrix(const TVector<T> & InX,const TVector<T> & InY,const TVector<T> & InZ,const TVector<T> & InW)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219559)

Комментарий исходника

```
Constructor.

@param InX X vector
@param InY Y vector
@param InZ Z vector
@param InW W vector
```

<a id="sym-1219484"></a>

## UE::Math::TMatrix::SetIdentity

Source/Runtime/Core/Public/Math/Matrix.h, строка 102 · prototype

```
void UE::Math::TMatrix::SetIdentity()
```

[Разбор связанной реализации](symbols-1220.md#sym-1219560)

Комментарий исходника

```
Set this to the identity matrix
```

<a id="sym-1219485"></a>

## UE::Math::TMatrix::operator *

Source/Runtime/Core/Public/Math/Matrix.h, строка 110 · prototype

```
TMatrix<T> UE::Math::TMatrix::operator *(const TMatrix<T> & Other) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219562)

Комментарий исходника

```
Gets the result of multiplying a Matrix to this.

@param Other The matrix to multiply this by.
@return The result of multiplication.
```

<a id="sym-1219486"></a>

## UE::Math::TMatrix::operator *=

Source/Runtime/Core/Public/Math/Matrix.h, строка 118 · prototype

```
void UE::Math::TMatrix::operator *=(const TMatrix<T> & Other)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219561)

Комментарий исходника

```
Multiply this by a matrix.

@param Other the matrix to multiply by this.
@return reference to this after multiply.
```

<a id="sym-1219487"></a>

## UE::Math::TMatrix::operator +

Source/Runtime/Core/Public/Math/Matrix.h, строка 126 · prototype

```
TMatrix<T> UE::Math::TMatrix::operator +(const TMatrix<T> & Other) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219563)

Комментарий исходника

```
Gets the result of adding a matrix to this.

@param Other The Matrix to add.
@return The result of addition.
```

<a id="sym-1219488"></a>

## UE::Math::TMatrix::operator +=

Source/Runtime/Core/Public/Math/Matrix.h, строка 134 · prototype

```
void UE::Math::TMatrix::operator +=(const TMatrix<T> & Other)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219564)

Комментарий исходника

```
Adds to this matrix.

@param Other The matrix to add to this.
@return Reference to this after addition.
```

<a id="sym-1219489"></a>

## UE::Math::TMatrix::operator *

Source/Runtime/Core/Public/Math/Matrix.h, строка 139 · prototype

```
TMatrix<T> UE::Math::TMatrix::operator *(T Other) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219565)

Комментарий исходника

```
This isn't applying SCALE, just multiplying the value to all members - i.e. weighting
```

<a id="sym-1219490"></a>

## UE::Math::TMatrix::operator *=

Source/Runtime/Core/Public/Math/Matrix.h, строка 147 · prototype

```
void UE::Math::TMatrix::operator *=(T Other)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219566)

Комментарий исходника

```
Multiply this matrix by a weighting factor.

@param other The weight.
@return a reference to this after weighting.
```

<a id="sym-1219491"></a>

## UE::Math::TMatrix::operator ==

Source/Runtime/Core/Public/Math/Matrix.h, строка 155 · prototype

```
bool UE::Math::TMatrix::operator ==(const TMatrix<T> & Other) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219567)

Комментарий исходника

```
Checks whether two matrix are identical.

@param Other The other matrix.
@return true if two matrix are identical, otherwise false.
```

<a id="sym-1219492"></a>

## UE::Math::TMatrix::Equals

Source/Runtime/Core/Public/Math/Matrix.h, строка 164 · prototype

```
bool UE::Math::TMatrix::Equals(const TMatrix<T> & Other,T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219568)

Комментарий исходника

```
Checks whether another Matrix is equal to this, within specified tolerance.

@param Other The other Matrix.
@param Tolerance Error Tolerance.
@return true if two Matrix are equal, within specified tolerance, otherwise false.
```

<a id="sym-1219493"></a>

## UE::Math::TMatrix::operator !=

Source/Runtime/Core/Public/Math/Matrix.h, строка 172 · prototype

```
bool UE::Math::TMatrix::operator !=(const TMatrix<T> & Other) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219569)

Комментарий исходника

```
Checks whether another Matrix is not equal to this, within specified tolerance.

@param Other The other Matrix.
@return true if two Matrix are not equal, within specified tolerance, otherwise false.
```

<a id="sym-1219494"></a>

## UE::Math::TMatrix::TransformFVector4

Source/Runtime/Core/Public/Math/Matrix.h, строка 175 · prototype

```
TVector4<T> UE::Math::TMatrix::TransformFVector4(const TVector4<T> & V) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219570)

Комментарий исходника

```
Homogeneous transform.
```

<a id="sym-1219495"></a>

## UE::Math::TMatrix::TransformPosition

Source/Runtime/Core/Public/Math/Matrix.h, строка 178 · prototype

```
TVector4<T> UE::Math::TMatrix::TransformPosition(const TVector<T> & V) const
```

Комментарий исходника

```
Transform a location - will take into account translation part of the TMatrix<T>.
```

<a id="sym-1219496"></a>

## UE::Math::TMatrix::InverseTransformPosition

Source/Runtime/Core/Public/Math/Matrix.h, строка 181 · prototype

```
TVector<T> UE::Math::TMatrix::InverseTransformPosition(const TVector<T> & V) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219572)

Комментарий исходника

```
Inverts the matrix and then transforms V - correctly handles scaling in this matrix.
```

<a id="sym-1219497"></a>

## UE::Math::TMatrix::TransformVector

Source/Runtime/Core/Public/Math/Matrix.h, строка 187 · prototype

```
TVector4<T> UE::Math::TMatrix::TransformVector(const TVector<T> & V) const
```

Комментарий исходника

```
Transform a direction vector - will not take into account translation part of the TMatrix<T>.
If you want to transform a surface normal (or plane) and correctly account for non-uniform scaling you should use TransformByUsingAdjointT.
```

<a id="sym-1219498"></a>

## UE::Math::TMatrix::InverseTransformVector

Source/Runtime/Core/Public/Math/Matrix.h, строка 193 · prototype

```
TVector<T> UE::Math::TMatrix::InverseTransformVector(const TVector<T> & V) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219574)

Комментарий исходника

```
Transform a direction vector by the inverse of this matrix - will not take into account translation part.
If you want to transform a surface normal (or plane) and correctly account for non-uniform scaling you should use TransformByUsingAdjointT with adjoint of matrix inverse.
```

<a id="sym-1219499"></a>

## UE::Math::TMatrix::GetTransposed

Source/Runtime/Core/Public/Math/Matrix.h, строка 197 · prototype

```
TMatrix<T> UE::Math::TMatrix::GetTransposed() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219575)

<a id="sym-1219500"></a>

## UE::Math::TMatrix::Determinant

Source/Runtime/Core/Public/Math/Matrix.h, строка 201 · prototype

```
T UE::Math::TMatrix::Determinant() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219578)

<a id="sym-1219501"></a>

## UE::Math::TMatrix::RotDeterminant

Source/Runtime/Core/Public/Math/Matrix.h, строка 204 · prototype

```
T UE::Math::TMatrix::RotDeterminant() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219579)

Комментарий исходника

```
@return the determinant of rotation 3x3 matrix
```

<a id="sym-1219502"></a>

## UE::Math::TMatrix::InverseFast

Source/Runtime/Core/Public/Math/Matrix.h, строка 207 · prototype

```
TMatrix<T> UE::Math::TMatrix::InverseFast() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219580)

Комментарий исходника

```
Get the inverse of this matrix.  Will ensure on nil matrices in non-final builds.  Not faster than Inverse.
```

<a id="sym-1219503"></a>

## UE::Math::TMatrix::Inverse

Source/Runtime/Core/Public/Math/Matrix.h, строка 210 · prototype

```
TMatrix<T> UE::Math::TMatrix::Inverse() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219581)

Комментарий исходника

```
Get the inverse of this matrix.  Will silently change nil/nan matrices to identity.
```

<a id="sym-1219504"></a>

## UE::Math::TMatrix::TransposeAdjoint

Source/Runtime/Core/Public/Math/Matrix.h, строка 212 · prototype

```
TMatrix<T> UE::Math::TMatrix::TransposeAdjoint() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219582)

<a id="sym-1219505"></a>

## UE::Math::TMatrix::RemoveScaling

Source/Runtime/Core/Public/Math/Matrix.h, строка 216 · prototype

```
void UE::Math::TMatrix::RemoveScaling(T Tolerance=UE_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219583)

Комментарий исходника

```
NOTE: There is some compiler optimization issues with WIN64 that cause FORCEINLINE to cause a crash
Remove any scaling from this matrix (ie magnitude of each row is 1) with error Tolerance
```

<a id="sym-1219506"></a>

## UE::Math::TMatrix::GetMatrixWithoutScale

Source/Runtime/Core/Public/Math/Matrix.h, строка 219 · prototype

```
TMatrix<T> UE::Math::TMatrix::GetMatrixWithoutScale(T Tolerance=UE_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219584)

Комментарий исходника

```
Returns matrix after RemoveScaling with error Tolerance
```

<a id="sym-1219507"></a>

## UE::Math::TMatrix::ExtractScaling

Source/Runtime/Core/Public/Math/Matrix.h, строка 222 · prototype

```
TVector<T> UE::Math::TMatrix::ExtractScaling(T Tolerance=UE_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219585)

Комментарий исходника

```
Remove any scaling from this matrix (ie magnitude of each row is 1) and return the 3D scale vector that was initially present with error Tolerance
```

<a id="sym-1219508"></a>

## UE::Math::TMatrix::GetScaleVector

Source/Runtime/Core/Public/Math/Matrix.h, строка 225 · prototype

```
TVector<T> UE::Math::TMatrix::GetScaleVector(T Tolerance=UE_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219586)

Комментарий исходника

```
return a 3D scale vector calculated from this matrix (where each component is the magnitude of a row vector) with error Tolerance.
```

<a id="sym-1219509"></a>

## UE::Math::TMatrix::RemoveTranslation

Source/Runtime/Core/Public/Math/Matrix.h, строка 228 · prototype

```
TMatrix<T> UE::Math::TMatrix::RemoveTranslation() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219587)

Комментарий исходника

```
Remove any translation from this matrix
```

<a id="sym-1219510"></a>

## UE::Math::TMatrix::ConcatTranslation

Source/Runtime/Core/Public/Math/Matrix.h, строка 231 · prototype

```
TMatrix<T> UE::Math::TMatrix::ConcatTranslation(const TVector<T> & Translation) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219588)

Комментарий исходника

```
Returns a matrix with an additional translation concatenated.
```

<a id="sym-1219511"></a>

## UE::Math::TMatrix::ContainsNaN

Source/Runtime/Core/Public/Math/Matrix.h, строка 234 · prototype

```
bool UE::Math::TMatrix::ContainsNaN() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219589)

Комментарий исходника

```
Returns true if any element of this matrix is NaN
```

<a id="sym-1219512"></a>

## UE::Math::TMatrix::ScaleTranslation

Source/Runtime/Core/Public/Math/Matrix.h, строка 237 · prototype

```
void UE::Math::TMatrix::ScaleTranslation(const TVector<T> & Scale3D)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219592)

Комментарий исходника

```
Scale the translation part of the matrix by the supplied vector.
```

<a id="sym-1219513"></a>

## UE::Math::TMatrix::GetMinimumAxisScale

Source/Runtime/Core/Public/Math/Matrix.h, строка 240 · prototype

```
T UE::Math::TMatrix::GetMinimumAxisScale() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219590)

Комментарий исходника

```
@return the minimum magnitude of any row of the matrix.
```

<a id="sym-1219514"></a>

## UE::Math::TMatrix::GetMaximumAxisScale

Source/Runtime/Core/Public/Math/Matrix.h, строка 243 · prototype

```
T UE::Math::TMatrix::GetMaximumAxisScale() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219591)

Комментарий исходника

```
@return the maximum magnitude of any row of the matrix.
```

<a id="sym-1219515"></a>

## UE::Math::TMatrix::ApplyScale

Source/Runtime/Core/Public/Math/Matrix.h, строка 246 · prototype

```
TMatrix<T> UE::Math::TMatrix::ApplyScale(T Scale) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219611)

Комментарий исходника

```
Apply Scale to this matrix *
```

<a id="sym-1219516"></a>

## UE::Math::TMatrix::GetOrigin

Source/Runtime/Core/Public/Math/Matrix.h, строка 249 · prototype

```
TVector<T> UE::Math::TMatrix::GetOrigin() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219593)

Комментарий исходника

```
@return the origin of the co-ordinate system
```

<a id="sym-1219517"></a>

## UE::Math::TMatrix::GetScaledAxis

Source/Runtime/Core/Public/Math/Matrix.h, строка 257 · prototype

```
TVector<T> UE::Math::TMatrix::GetScaledAxis(EAxis::Type Axis) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219594)

Комментарий исходника

```
get axis of this matrix scaled by the scale of the matrix

@param i index into the axis of the matrix
@ return vector of the axis
```

<a id="sym-1219518"></a>

## UE::Math::TMatrix::GetScaledAxes

Source/Runtime/Core/Public/Math/Matrix.h, строка 266 · prototype

```
void UE::Math::TMatrix::GetScaledAxes(TVector<T> & X,TVector<T> & Y,TVector<T> & Z) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219595)

Комментарий исходника

```
get axes of this matrix scaled by the scale of the matrix

@param X axes returned to this param
@param Y axes returned to this param
@param Z axes returned to this param
```

<a id="sym-1219519"></a>

## UE::Math::TMatrix::GetUnitAxis

Source/Runtime/Core/Public/Math/Matrix.h, строка 274 · prototype

```
TVector<T> UE::Math::TMatrix::GetUnitAxis(EAxis::Type Axis) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219596)

Комментарий исходника

```
get unit length axis of this matrix

@param i index into the axis of the matrix
@return vector of the axis
```

<a id="sym-1219520"></a>

## UE::Math::TMatrix::GetUnitAxes

Source/Runtime/Core/Public/Math/Matrix.h, строка 283 · prototype

```
void UE::Math::TMatrix::GetUnitAxes(TVector<T> & X,TVector<T> & Y,TVector<T> & Z) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219597)

Комментарий исходника

```
get unit length axes of this matrix

@param X axes returned to this param
@param Y axes returned to this param
@param Z axes returned to this param
```

<a id="sym-1219521"></a>

## UE::Math::TMatrix::SetAxis

Source/Runtime/Core/Public/Math/Matrix.h, строка 291 · prototype

```
void UE::Math::TMatrix::SetAxis(int32 i,const TVector<T> & Axis)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219598)

Комментарий исходника

```
set an axis of this matrix

@param i index into the axis of the matrix
@param Axis vector of the axis
```

<a id="sym-1219522"></a>

## UE::Math::TMatrix::SetOrigin

Source/Runtime/Core/Public/Math/Matrix.h, строка 294 · prototype

```
void UE::Math::TMatrix::SetOrigin(const TVector<T> & NewOrigin)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219599)

Комментарий исходника

```
Set the origin of the coordinate system to the given vector
```

<a id="sym-1219523"></a>

## UE::Math::TMatrix::SetAxes

Source/Runtime/Core/Public/Math/Matrix.h, строка 304 · prototype

```
void UE::Math::TMatrix::SetAxes(const TVector<T> * Axis0=NULL,const TVector<T> * Axis1=NULL,const TVector<T> * Axis2=NULL,const TVector<T> * Origin=NULL)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219600)

Комментарий исходника

```
Update the axes of the matrix if any value is NULL do not update that axis

@param Axis0 set matrix row 0
@param Axis1 set matrix row 1
@param Axis2 set matrix row 2
@param Origin set matrix row 3
```

<a id="sym-1219524"></a>

## UE::Math::TMatrix::GetColumn

Source/Runtime/Core/Public/Math/Matrix.h, строка 312 · prototype

```
TVector<T> UE::Math::TMatrix::GetColumn(int32 i) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219601)

Комментарий исходника

```
get a column of this matrix

@param i index into the column of the matrix
@return vector of the column
```

<a id="sym-1219525"></a>

## UE::Math::TMatrix::SetColumn

Source/Runtime/Core/Public/Math/Matrix.h, строка 320 · prototype

```
void UE::Math::TMatrix::SetColumn(int32 i,TVector<T> Value)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219602)

Комментарий исходника

```
Set a column of this matrix

@param i index of the matrix column
@param Value new value of the column
```

<a id="sym-1219526"></a>

## UE::Math::TMatrix::Rotator

Source/Runtime/Core/Public/Math/Matrix.h, строка 323 · prototype

```
UE::Math::TRotator<T> UE::Math::TMatrix::Rotator() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197373)

Комментарий исходника

```
@return rotator representation of this matrix
```

<a id="sym-1219527"></a>

## UE::Math::TMatrix::ToQuat

Source/Runtime/Core/Public/Math/Matrix.h, строка 330 · prototype

```
UE::Math::TQuat<T> UE::Math::TMatrix::ToQuat() const
```

Комментарий исходника

```
Transform a rotation matrix into a quaternion.

@warning rotation part will need to be unit length for this to be right!
```

<a id="sym-1219528"></a>

## UE::Math::TMatrix::To3x4MatrixTranspose

Source/Runtime/Core/Public/Math/Matrix.h, строка 335 · prototype

```
void UE::Math::TMatrix::To3x4MatrixTranspose(T * Out) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219576)

Комментарий исходника

```
Convert this Atom to the 3x4 transpose of the transformation matrix.
```

<a id="sym-1219529"></a>

## UE::Math::TMatrix::GetFrustumNearPlane

Source/Runtime/Core/Public/Math/Matrix.h, строка 339 · prototype

```
bool UE::Math::TMatrix::GetFrustumNearPlane(TPlane<T> & OuTPln) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219604)

Комментарий исходника

```
@param OuTPln the near plane of the Frustum of this matrix
```

<a id="sym-1219530"></a>

## UE::Math::TMatrix::GetFrustumFarPlane

Source/Runtime/Core/Public/Math/Matrix.h, строка 342 · prototype

```
bool UE::Math::TMatrix::GetFrustumFarPlane(TPlane<T> & OuTPln) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219605)

Комментарий исходника

```
@param OuTPln the far plane of the Frustum of this matrix
```

<a id="sym-1219531"></a>

## UE::Math::TMatrix::GetFrustumLeftPlane

Source/Runtime/Core/Public/Math/Matrix.h, строка 345 · prototype

```
bool UE::Math::TMatrix::GetFrustumLeftPlane(TPlane<T> & OuTPln) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219606)

Комментарий исходника

```
@param OuTPln the left plane of the Frustum of this matrix
```

<a id="sym-1219532"></a>

## UE::Math::TMatrix::GetFrustumRightPlane

Source/Runtime/Core/Public/Math/Matrix.h, строка 348 · prototype

```
bool UE::Math::TMatrix::GetFrustumRightPlane(TPlane<T> & OuTPln) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219607)

Комментарий исходника

```
@param OuTPln the right plane of the Frustum of this matrix
```

<a id="sym-1219533"></a>

## UE::Math::TMatrix::GetFrustumTopPlane

Source/Runtime/Core/Public/Math/Matrix.h, строка 351 · prototype

```
bool UE::Math::TMatrix::GetFrustumTopPlane(TPlane<T> & OuTPln) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219608)

Комментарий исходника

```
@param OuTPln the top plane of the Frustum of this matrix
```

<a id="sym-1219534"></a>

## UE::Math::TMatrix::GetFrustumBottomPlane

Source/Runtime/Core/Public/Math/Matrix.h, строка 354 · prototype

```
bool UE::Math::TMatrix::GetFrustumBottomPlane(TPlane<T> & OuTPln) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219609)

Комментарий исходника

```
@param OuTPln the bottom plane of the Frustum of this matrix
```

<a id="sym-1219535"></a>

## UE::Math::TMatrix::Mirror

Source/Runtime/Core/Public/Math/Matrix.h, строка 359 · prototype

```
void UE::Math::TMatrix::Mirror(EAxis::Type MirrorAxis,EAxis::Type FlipAxis)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219610)

Комментарий исходника

```
Utility for mirroring this transform across a certain plane, and flipping one of the axis as well.
```

<a id="sym-1219536"></a>

## UE::Math::TMatrix::ToString

Source/Runtime/Core/Public/Math/Matrix.h, строка 366 · function

```
FString UE::Math::TMatrix::ToString() const
```

AST · строки 366–376

```
368 Объявляет — FString Output;
370 Обновляет Output операцией += с FString::Printf(TEXT("[%g %g %g %g] "), M[0][0], M[0][1], M[0][2], M[0][3])
371 Обновляет Output операцией += с FString::Printf(TEXT("[%g %g %g %g] "), M[1][0], M[1][1], M[1][2], M[1][3])
372 Обновляет Output операцией += с FString::Printf(TEXT("[%g %g %g %g] "), M[2][0], M[2][1], M[2][2], M[2][3])
373 Обновляет Output операцией += с FString::Printf(TEXT("[%g %g %g %g] "), M[3][0], M[3][1], M[3][2], M[3][3])
375 Возвращает Output
```

<a id="sym-1219537"></a>

## UE::Math::TMatrix::DebugPrint

Source/Runtime/Core/Public/Math/Matrix.h, строка 379 · function

```
void UE::Math::TMatrix::DebugPrint() const
```

AST · строки 379–382

```
381 Вызывает UE_LOGF(LogUnrealMath, Log, "%ls", *ToString())
```

<a id="sym-1219538"></a>

## UE::Math::TMatrix::ComputeHash

Source/Runtime/Core/Public/Math/Matrix.h, строка 385 · function

```
uint32 UE::Math::TMatrix::ComputeHash() const
```

AST · строки 385–397

```
387 Объявляет — uint32 Ret = 0;
389 Объявляет — const uint32* Data = (uint32*)this;
391 Цикл — for (uint32 i = 0; i < 16; ++i)
393   Обновляет Ret операцией ^= с Data[i] + i
396 Возвращает Ret
```

<a id="sym-1219539"></a>

## UE::Math::TMatrix::Serialize

Source/Runtime/Core/Public/Math/Matrix.h, строка 399 · function

```
bool UE::Math::TMatrix::Serialize(FArchive & Ar)
```

AST · строки 399–407

```
403 Операция — Ar << (TMatrix<T>&)*this
404 Возвращает true
```

<a id="sym-1219540"></a>

## UE::Math::TMatrix::SerializeFromMismatchedTag

Source/Runtime/Core/Public/Math/Matrix.h, строка 409 · function

```
bool UE::Math::TMatrix::SerializeFromMismatchedTag(FName StructTag,FArchive & Ar)
```

AST · строки 409–419

```
411 Если (std::is_same_v<T, float>)
413   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Matrix, Matrix44f, Matrix44d)
415 Иначе
417   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Matrix, Matrix44d, Matrix44f)
```

<a id="sym-1219541"></a>

## UE::Math::TMatrix::TMatrix

Source/Runtime/Core/Public/Math/Matrix.h, строка 423 · function

```
UE::Math::TMatrix::TMatrix(const TMatrix<FArg> & From)
```

AST с фрагментами · строки 423–458

```
425 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
426   Объявляет — const FArg* RESTRICT Src = &(From.M[0][0]);
427   Операция — T* RESTRICT Dest = &(M[0][0])
430   Объявляет — TVectorRegisterType<FArg> SrcRow0 = VectorLoad(&Src[0]);
431   Объявляет — TVectorRegisterType<FArg> SrcRow1 = VectorLoad(&Src[4]);
432   Объявляет — TVectorRegisterType<FArg> SrcRow2 = VectorLoad(&Src[8]);
433   Объявляет — TVectorRegisterType<FArg> SrcRow3 = VectorLoad(&Src[12]);
436   Если (std::is_same_v<T, float>)
438     Вызывает VectorStore(MakeVectorRegisterFloatFromDouble(SrcRow0), &Dest[0])
439     Вызывает VectorStore(MakeVectorRegisterFloatFromDouble(SrcRow1), &Dest[4])
440     Вызывает VectorStore(MakeVectorRegisterFloatFromDouble(SrcRow2), &Dest[8])
441     Вызывает VectorStore(MakeVectorRegisterFloatFromDouble(SrcRow3), &Dest[12])
443   Иначе
445     Вызывает VectorStore(TVectorRegisterType<T>(SrcRow0), &Dest[0])
446     Вызывает VectorStore(TVectorRegisterType<T>(SrcRow1), &Dest[4])
447     Вызывает VectorStore(TVectorRegisterType<T>(SrcRow2), &Dest[8])
448     Вызывает VectorStore(TVectorRegisterType<T>(SrcRow3), &Dest[12])
450   Ветка препроцессора — #else
451     Записывает в M[0][0] значение (T)From.M[0][0]
451     Записывает в M[0][1] значение (T)From.M[0][1]
451     Записывает в M[0][2] значение (T)From.M[0][2]
451     Записывает в M[0][3] значение (T)From.M[0][3]
452     Записывает в M[1][0] значение (T)From.M[1][0]
452     Записывает в M[1][1] значение (T)From.M[1][1]
452     Записывает в M[1][2] значение (T)From.M[1][2]
452     Записывает в M[1][3] значение (T)From.M[1][3]
453     Записывает в M[2][0] значение (T)From.M[2][0]
453     Записывает в M[2][1] значение (T)From.M[2][1]
453     Записывает в M[2][2] значение (T)From.M[2][2]
453     Записывает в M[2][3] значение (T)From.M[2][3]
454     Записывает в M[3][0] значение (T)From.M[3][0]
454     Записывает в M[3][1] значение (T)From.M[3][1]
454     Записывает в M[3][2] значение (T)From.M[3][2]
454     Записывает в M[3][3] значение (T)From.M[3][3]
457 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1219542"></a>

## UE::Math::TMatrix::ErrorEnsure

Source/Runtime/Core/Public/Math/Matrix.h, строка 465 · function

```
void UE::Math::TMatrix::ErrorEnsure(const TCHAR * Message)
```

AST · строки 465–469

```
467 Вызывает UE_LOGF(LogUnrealMath, Error, "%ls", Message)
468 Вызывает ensureMsgf(false, TEXT("%s"), Message)
```

<a id="sym-1219543"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Matrix.h, строка 485 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TMatrix<float> & M)
```

Границы Ctags · строки 485–493

```
487 Операция — Ar << M.M[0][0] << M.M[0][1] << M.M[0][2] << M.M[0][3]
488 Операция — Ar << M.M[1][0] << M.M[1][1] << M.M[1][2] << M.M[1][3]
489 Операция — Ar << M.M[2][0] << M.M[2][1] << M.M[2][2] << M.M[2][3]
490 Операция — Ar << M.M[3][0] << M.M[3][1] << M.M[3][2] << M.M[3][3]
491 Вызывает M.DiagnosticCheckNaN()
492 Возвращает Ar
```

<a id="sym-1219544"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Matrix.h, строка 502 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TMatrix<double> & M)
```

Границы Ctags · строки 502–527

```
504 Если (Ar.UEVer() >= EUnrealEngineObjectUE5Version::LARGE_WORLD_COORDINATES)
506   Операция — Ar << M.M[0][0] << M.M[0][1] << M.M[0][2] << M.M[0][3]
507   Операция — Ar << M.M[1][0] << M.M[1][1] << M.M[1][2] << M.M[1][3]
508   Операция — Ar << M.M[2][0] << M.M[2][1] << M.M[2][2] << M.M[2][3]
509   Операция — Ar << M.M[3][0] << M.M[3][1] << M.M[3][2] << M.M[3][3]
511 Иначе
513   Вызывает checkf(Ar.IsLoading(), TEXT("float -> double conversion applied outside of load!"))
515   Цикл — for (int32 Row = 0; Row < 4; ++Row)
517     Объявляет — float Col0, Col1, Col2, Col3;
518     Операция — Ar << Col0 << Col1 << Col2 << Col3
519     Записывает в M.M[Row][0] значение Col0
520     Записывает в M.M[Row][1] значение Col1
521     Записывает в M.M[Row][2] значение Col2
522     Записывает в M.M[Row][3] значение Col3
525 Вызывает M.DiagnosticCheckNaN()
526 Возвращает Ar
```

<a id="sym-1219545"></a>

## UE::Math::TBasisVectorMatrix::TBasisVectorMatrix

Source/Runtime/Core/Public/Math/Matrix.h, строка 535 · prototype

```
UE::Math::TBasisVectorMatrix::TBasisVectorMatrix(const TVector<T> & XAxis,const TVector<T> & YAxis,const TVector<T> & ZAxis,const TVector<T> & Origin)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219614)

Комментарий исходника

```
Create Basis matrix from 3 axis vectors and the origin
```

<a id="sym-1219546"></a>

## UE::Math::TBasisVectorMatrix::TBasisVectorMatrix

Source/Runtime/Core/Public/Math/Matrix.h, строка 539 · function

```
UE::Math::TBasisVectorMatrix::TBasisVectorMatrix(const TBasisVectorMatrix<FArg> & From)
```

AST · строки 539–542

```
540 Инициализирует — : TMatrix<T>(From)
541 Пустое тело функции.
```

<a id="sym-1219547"></a>

## UE::Math::TLookFromMatrix::TLookFromMatrix

Source/Runtime/Core/Public/Math/Matrix.h, строка 557 · prototype

```
UE::Math::TLookFromMatrix::TLookFromMatrix(const TVector<T> & EyePosition,const TVector<T> & LookDirection,const TVector<T> & UpVector)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219615)

Комментарий исходника

```
Creates a view matrix given an eye position, a direction to look in, and an up vector.
Direction or up vectors need not be normalized.
This does the same thing as FLookAtMatrix, except without completely destroying precision when position is large,
Always use this instead of e.g., FLookAtMatrix(Pos, Pos + Dir,...);
```

<a id="sym-1219548"></a>

## UE::Math::TLookFromMatrix::TLookFromMatrix

Source/Runtime/Core/Public/Math/Matrix.h, строка 561 · function

```
UE::Math::TLookFromMatrix::TLookFromMatrix(const TLookFromMatrix<FArg> & From)
```

AST · строки 561–564

```
562 Инициализирует — : TMatrix<T>(From)
563 Пустое тело функции.
```

<a id="sym-1219549"></a>

## UE::Math::TLookAtMatrix::TLookAtMatrix

Source/Runtime/Core/Public/Math/Matrix.h, строка 579 · prototype

```
UE::Math::TLookAtMatrix::TLookAtMatrix(const TVector<T> & EyePosition,const TVector<T> & LookAtPosition,const TVector<T> & UpVector)
```

Комментарий исходника

```
Creates a view matrix given an eye position, a position to look at, and an up vector. 
Equivalent of FLookFromMatrix(EyePosition, LookAtPosition - EyePosition, UpVector)
The up vector need not be normalized.
This does the same thing as D3DXMatrixLookAtLH.
```

<a id="sym-1219550"></a>

## UE::Math::TLookAtMatrix::TLookAtMatrix

Source/Runtime/Core/Public/Math/Matrix.h, строка 583 · function

```
UE::Math::TLookAtMatrix::TLookAtMatrix(const TLookAtMatrix<FArg> & From)
```

AST · строки 583–586

```
584 Инициализирует — : TLookFromMatrix<T>(From)
585 Пустое тело функции.
```

<a id="sym-1219551"></a>

## UE_DECLARE_MATRIX_TYPE_TRAITS

Source/Runtime/Core/Public/Math/Matrix.h, строка 603 · prototype

```
UE_DECLARE_MATRIX_TYPE_TRAITS(Matrix)
```

[Одноимённые определения макроса](macros.md#macro-1924)

<a id="sym-1219552"></a>

## UE_DECLARE_MATRIX_TYPE_TRAITS

Source/Runtime/Core/Public/Math/Matrix.h, строка 604 · prototype

```
UE_DECLARE_MATRIX_TYPE_TRAITS(BasisVectorMatrix)
```

[Одноимённые определения макроса](macros.md#macro-1924)

<a id="sym-1219553"></a>

## UE_DECLARE_MATRIX_TYPE_TRAITS

Source/Runtime/Core/Public/Math/Matrix.h, строка 605 · prototype

```
UE_DECLARE_MATRIX_TYPE_TRAITS(LookFromMatrix)
```

[Одноимённые определения макроса](macros.md#macro-1924)

<a id="sym-1219554"></a>

## UE_DECLARE_MATRIX_TYPE_TRAITS

Source/Runtime/Core/Public/Math/Matrix.h, строка 606 · prototype

```
UE_DECLARE_MATRIX_TYPE_TRAITS(LookAtMatrix)
```

[Одноимённые определения макроса](macros.md#macro-1924)

<a id="sym-1219555"></a>

## FMatrix44f::ToQuat

Source/Runtime/Core/Public/Math/Matrix.h, строка 611 · prototype

```
FQuat4f FMatrix44f::ToQuat() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197374)

Комментарий исходника

```
Forward declare all explicit specializations (in UnrealMath.cpp)
```

<a id="sym-1219556"></a>

## FMatrix44d::ToQuat

Source/Runtime/Core/Public/Math/Matrix.h, строка 612 · prototype

```
FQuat4d FMatrix44d::ToQuat() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197375)

Комментарий исходника

```
Forward declare all explicit specializations (in UnrealMath.cpp)
```

<a id="sym-1219557"></a>

## Inverse4x4

Source/Runtime/Core/Public/Math/Matrix.h, строка 618 · function

```
bool Inverse4x4(double * dst,const FArg * src)
```

AST · строки 618–656

```
620 Объявляет — const double s0 = (double)(src[ 0]);
620 Объявляет — const double s1 = (double)(src[ 1]);
620 Объявляет — const double s2 = (double)(src[ 2]);
620 Объявляет — const double s3 = (double)(src[ 3]);
621 Объявляет — const double s4 = (double)(src[ 4]);
621 Объявляет — const double s5 = (double)(src[ 5]);
621 Объявляет — const double s6 = (double)(src[ 6]);
621 Объявляет — const double s7 = (double)(src[ 7]);
622 Объявляет — const double s8 = (double)(src[ 8]);
622 Объявляет — const double s9 = (double)(src[ 9]);
622 Объявляет — const double s10 = (double)(src[10]);
622 Объявляет — const double s11 = (double)(src[11]);
623 Объявляет — const double s12 = (double)(src[12]);
623 Объявляет — const double s13 = (double)(src[13]);
623 Объявляет — const double s14 = (double)(src[14]);
623 Объявляет — const double s15 = (double)(src[15]);
625 Объявляет — double inv[16];
626 Записывает в inv[0] значение s5 * s10 * s15 - s5 * s11 * s14 - s9 * s6 * s15 + s9 * s7 * s14 + s13 * s6 * s11 - s13 * s7 * s10
627 Записывает в inv[1] значение -s1 * s10 * s15 + s1 * s11 * s14 + s9 * s2 * s15 - s9 * s3 * s14 - s13 * s2 * s11 + s13 * s3 * s10
628 Записывает в inv[2] значение s1 * s6 * s15 - s1 * s7 * s14 - s5 * s2 * s15 + s5 * s3 * s14 + s13 * s2 * s7 - s13 * s3 * s6
629 Записывает в inv[3] значение -s1 * s6 * s11 + s1 * s7 * s10 + s5 * s2 * s11 - s5 * s3 * s10 - s9 * s2 * s7 + s9 * s3 * s6
630 Записывает в inv[4] значение -s4 * s10 * s15 + s4 * s11 * s14 + s8 * s6 * s15 - s8 * s7 * s14 - s12 * s6 * s11 + s12 * s7 * s10
631 Записывает в inv[5] значение s0 * s10 * s15 - s0 * s11 * s14 - s8 * s2 * s15 + s8 * s3 * s14 + s12 * s2 * s11 - s12 * s3 * s10
632 Записывает в inv[6] значение -s0 * s6 * s15 + s0 * s7 * s14 + s4 * s2 * s15 - s4 * s3 * s14 - s12 * s2 * s7 + s12 * s3 * s6
633 Записывает в inv[7] значение s0 * s6 * s11 - s0 * s7 * s10 - s4 * s2 * s11 + s4 * s3 * s10 + s8 * s2 * s7 - s8 * s3 * s6
634 Записывает в inv[8] значение s4 * s9 * s15 - s4 * s11 * s13 - s8 * s5 * s15 + s8 * s7 * s13 + s12 * s5 * s11 - s12 * s7 * s9
635 Записывает в inv[9] значение -s0 * s9 * s15 + s0 * s11 * s13 + s8 * s1 * s15 - s8 * s3 * s13 - s12 * s1 * s11 + s12 * s3 * s9
636 Записывает в inv[10] значение s0 * s5 * s15 - s0 * s7 * s13 - s4 * s1 * s15 + s4 * s3 * s13 + s12 * s1 * s7 - s12 * s3 * s5
637 Записывает в inv[11] значение -s0 * s5 * s11 + s0 * s7 * s9 + s4 * s1 * s11 - s4 * s3 * s9 - s8 * s1 * s7 + s8 * s3 * s5
638 Записывает в inv[12] значение -s4 * s9 * s14 + s4 * s10 * s13 + s8 * s5 * s14 - s8 * s6 * s13 - s12 * s5 * s10 + s12 * s6 * s9
639 Записывает в inv[13] значение s0 * s9 * s14 - s0 * s10 * s13 - s8 * s1 * s14 + s8 * s2 * s13 + s12 * s1 * s10 - s12 * s2 * s9
640 Записывает в inv[14] значение -s0 * s5 * s14 + s0 * s6 * s13 + s4 * s1 * s14 - s4 * s2 * s13 - s12 * s1 * s6 + s12 * s2 * s5
641 Записывает в inv[15] значение s0 * s5 * s10 - s0 * s6 * s9 - s4 * s1 * s10 + s4 * s2 * s9 + s8 * s1 * s6 - s8 * s2 * s5
643 Объявляет — double det = s0 * inv[0] + s1 * inv[4] + s2 * inv[8] + s3 * inv[12];
644 Если ( det == 0.0 || !FMath::IsFinite(det) )
646   Вызывает memcpy(dst,&FMatrix44d::Identity,sizeof(FMatrix44d))
647   Возвращает false
650 Записывает в det значение 1.0 / det
651 Цикл — for( int i = 0; i < 16; i++ )
653   Записывает в dst[i] значение inv[i] * det
655 Возвращает true
```

<a id="sym-1219558"></a>

## UE::Math::TMatrix::TMatrix

Source/Runtime/Core/Public/Math/Matrix.inl, строка 27 · function

```
UE::Math::TMatrix::TMatrix(const TPlane<T> & InX,const TPlane<T> & InY,const TPlane<T> & InZ,const TPlane<T> & InW)
```

AST · строки 27–34

```
29 Записывает в M[0][0] значение InX.X
29 Записывает в M[0][1] значение InX.Y
29 Записывает в M[0][2] значение InX.Z
29 Записывает в M[0][3] значение InX.W
30 Записывает в M[1][0] значение InY.X
30 Записывает в M[1][1] значение InY.Y
30 Записывает в M[1][2] значение InY.Z
30 Записывает в M[1][3] значение InY.W
31 Записывает в M[2][0] значение InZ.X
31 Записывает в M[2][1] значение InZ.Y
31 Записывает в M[2][2] значение InZ.Z
31 Записывает в M[2][3] значение InZ.W
32 Записывает в M[3][0] значение InW.X
32 Записывает в M[3][1] значение InW.Y
32 Записывает в M[3][2] значение InW.Z
32 Записывает в M[3][3] значение InW.W
33 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1219559"></a>

## UE::Math::TMatrix::TMatrix

Source/Runtime/Core/Public/Math/Matrix.inl, строка 37 · function

```
UE::Math::TMatrix::TMatrix(const TVector<T> & InX,const TVector<T> & InY,const TVector<T> & InZ,const TVector<T> & InW)
```

AST · строки 37–44

```
39 Записывает в M[0][0] значение InX.X
39 Записывает в M[0][1] значение InX.Y
39 Записывает в M[0][2] значение InX.Z
39 Записывает в M[0][3] значение 0.0f
40 Записывает в M[1][0] значение InY.X
40 Записывает в M[1][1] значение InY.Y
40 Записывает в M[1][2] значение InY.Z
40 Записывает в M[1][3] значение 0.0f
41 Записывает в M[2][0] значение InZ.X
41 Записывает в M[2][1] значение InZ.Y
41 Записывает в M[2][2] значение InZ.Z
41 Записывает в M[2][3] значение 0.0f
42 Записывает в M[3][0] значение InW.X
42 Записывает в M[3][1] значение InW.Y
42 Записывает в M[3][2] значение InW.Z
42 Записывает в M[3][3] значение 1.0f
43 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1219560"></a>

## UE::Math::TMatrix::SetIdentity

Source/Runtime/Core/Public/Math/Matrix.inl, строка 48 · function

```
void UE::Math::TMatrix::SetIdentity()
```

AST · строки 48–54

```
50 Записывает в M[0][0] значение 1
50 Записывает в M[0][1] значение 0
50 Записывает в M[0][2] значение 0
50 Записывает в M[0][3] значение 0
51 Записывает в M[1][0] значение 0
51 Записывает в M[1][1] значение 1
51 Записывает в M[1][2] значение 0
51 Записывает в M[1][3] значение 0
52 Записывает в M[2][0] значение 0
52 Записывает в M[2][1] значение 0
52 Записывает в M[2][2] значение 1
52 Записывает в M[2][3] значение 0
53 Записывает в M[3][0] значение 0
53 Записывает в M[3][1] значение 0
53 Записывает в M[3][2] значение 0
53 Записывает в M[3][3] значение 1
```

<a id="sym-1219561"></a>

## UE::Math::TMatrix::operator *=

Source/Runtime/Core/Public/Math/Matrix.inl, строка 58 · function

```
void UE::Math::TMatrix::operator *=(const TMatrix<T> & Other)
```

AST · строки 58–62

```
60 Вызывает VectorMatrixMultiply(this, this, &Other)
61 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1219562"></a>

## UE::Math::TMatrix::operator *

Source/Runtime/Core/Public/Math/Matrix.inl, строка 66 · function

```
TMatrix<T> UE::Math::TMatrix::operator *(const TMatrix<T> & Other) const
```

AST · строки 66–72

```
68 Объявляет — TMatrix<T> Result;
69 Вызывает VectorMatrixMultiply(&Result, this, &Other)
70 Вызывает Result.DiagnosticCheckNaN()
71 Возвращает Result
```

<a id="sym-1219563"></a>

## UE::Math::TMatrix::operator +

Source/Runtime/Core/Public/Math/Matrix.inl, строка 76 · function

```
TMatrix<T> UE::Math::TMatrix::operator +(const TMatrix<T> & Other) const
```

AST · строки 76–90

```
78 Объявляет — TMatrix<T> ResultMat;
80 Цикл — for (int32 X = 0; X < 4; X++)
82   Записывает в ResultMat.M[X][0] значение M[X][0] + Other.M[X][0]
83   Записывает в ResultMat.M[X][1] значение M[X][1] + Other.M[X][1]
84   Записывает в ResultMat.M[X][2] значение M[X][2] + Other.M[X][2]
85   Записывает в ResultMat.M[X][3] значение M[X][3] + Other.M[X][3]
88 Вызывает ResultMat.DiagnosticCheckNaN()
89 Возвращает ResultMat
```

<a id="sym-1219564"></a>

## UE::Math::TMatrix::operator +=

Source/Runtime/Core/Public/Math/Matrix.inl, строка 93 · function

```
void UE::Math::TMatrix::operator +=(const TMatrix<T> & Other)
```

AST · строки 93–97

```
95 Записывает в *this значение *this + Other
96 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1219565"></a>

## UE::Math::TMatrix::operator *

Source/Runtime/Core/Public/Math/Matrix.inl, строка 100 · function

```
TMatrix<T> UE::Math::TMatrix::operator *(T Other) const
```

AST · строки 100–114

```
102 Объявляет — TMatrix<T> ResultMat;
104 Цикл — for (int32 X = 0; X < 4; X++)
106   Записывает в ResultMat.M[X][0] значение M[X][0] * Other
107   Записывает в ResultMat.M[X][1] значение M[X][1] * Other
108   Записывает в ResultMat.M[X][2] значение M[X][2] * Other
109   Записывает в ResultMat.M[X][3] значение M[X][3] * Other
112 Вызывает ResultMat.DiagnosticCheckNaN()
113 Возвращает ResultMat
```

<a id="sym-1219566"></a>

## UE::Math::TMatrix::operator *=

Source/Runtime/Core/Public/Math/Matrix.inl, строка 117 · function

```
void UE::Math::TMatrix::operator *=(T Other)
```

AST · строки 117–121

```
119 Записывает в *this значение *this * Other
120 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1219567"></a>

## UE::Math::TMatrix::operator ==

Source/Runtime/Core/Public/Math/Matrix.inl, строка 126 · function

```
bool UE::Math::TMatrix::operator ==(const TMatrix<T> & Other) const
```

AST · строки 126–140

```
128 Цикл — for (int32 X = 0; X < 4; X++)
130   Цикл — for (int32 Y = 0; Y < 4; Y++)
132     Если (M[X][Y] != Other.M[X][Y])
134       Возвращает false
139 Возвращает true
```

<a id="sym-1219568"></a>

## UE::Math::TMatrix::Equals

Source/Runtime/Core/Public/Math/Matrix.inl, строка 144 · function

```
bool UE::Math::TMatrix::Equals(const TMatrix<T> & Other,T Tolerance) const
```

AST · строки 144–158

```
146 Цикл — for (int32 X = 0; X < 4; X++)
148   Цикл — for (int32 Y = 0; Y < 4; Y++)
150     Если (FMath::Abs(M[X][Y] - Other.M[X][Y]) > Tolerance)
152       Возвращает false
157 Возвращает true
```

<a id="sym-1219569"></a>

## UE::Math::TMatrix::operator !=

Source/Runtime/Core/Public/Math/Matrix.inl, строка 161 · function

```
bool UE::Math::TMatrix::operator !=(const TMatrix<T> & Other) const
```

AST · строки 161–164

```
163 Возвращает !(*this == Other)
```

<a id="sym-1219570"></a>

## UE::Math::TMatrix::TransformFVector4

Source/Runtime/Core/Public/Math/Matrix.inl, строка 170 · function

```
TVector4<T> UE::Math::TMatrix::TransformFVector4(const TVector4<T> & P) const
```

AST · строки 170–177

```
172 Объявляет — TVector4<T> Result;
173 Объявляет — TVectorRegisterType<T> VecP = VectorLoadAligned(&P);
174 Объявляет — TVectorRegisterType<T> VecR = VectorTransformVector(VecP, this);
175 Вызывает VectorStoreAligned(VecR, &Result)
176 Возвращает Result
```

<a id="sym-1219571"></a>

## UE::Math::TMatrix::TransformPosition

Source/Runtime/Core/Public/Math/Matrix.inl, строка 184 · function

```
UE_FORCEINLINE_HINT TVector4<T> UE::Math::TMatrix::TransformPosition(const TVector<T> & V) const
```

Границы Ctags · строки 184–187

```
186 Возвращает TransformFVector4(TVector4<T>(V.X, V.Y, V.Z, 1.0f))
```

<a id="sym-1219572"></a>

## UE::Math::TMatrix::InverseTransformPosition

Source/Runtime/Core/Public/Math/Matrix.inl, строка 191 · function

```
TVector<T> UE::Math::TMatrix::InverseTransformPosition(const TVector<T> & V) const
```

AST · строки 191–195

```
193 Объявляет — TMatrix<T> InvSelf = this->InverseFast();
194 Возвращает InvSelf.TransformPosition(V)
```

<a id="sym-1219573"></a>

## UE::Math::TMatrix::TransformVector

Source/Runtime/Core/Public/Math/Matrix.inl, строка 204 · function

```
UE_FORCEINLINE_HINT TVector4<T> UE::Math::TMatrix::TransformVector(const TVector<T> & V) const
```

Границы Ctags · строки 204–207

```
206 Возвращает TransformFVector4(TVector4<T>(V.X, V.Y, V.Z, 0.0f))
```

<a id="sym-1219574"></a>

## UE::Math::TMatrix::InverseTransformVector

Source/Runtime/Core/Public/Math/Matrix.inl, строка 211 · function

```
TVector<T> UE::Math::TMatrix::InverseTransformVector(const TVector<T> & V) const
```

AST · строки 211–215

```
213 Объявляет — TMatrix<T> InvSelf = this->InverseFast();
214 Возвращает InvSelf.TransformVector(V)
```

<a id="sym-1219575"></a>

## UE::Math::TMatrix::GetTransposed

Source/Runtime/Core/Public/Math/Matrix.inl, строка 221 · function

```
TMatrix<T> UE::Math::TMatrix::GetTransposed() const
```

AST · строки 221–246

```
223 Объявляет — TMatrix<T> Result;
225 Записывает в Result.M[0][0] значение M[0][0]
226 Записывает в Result.M[0][1] значение M[1][0]
227 Записывает в Result.M[0][2] значение M[2][0]
228 Записывает в Result.M[0][3] значение M[3][0]
230 Записывает в Result.M[1][0] значение M[0][1]
231 Записывает в Result.M[1][1] значение M[1][1]
232 Записывает в Result.M[1][2] значение M[2][1]
233 Записывает в Result.M[1][3] значение M[3][1]
235 Записывает в Result.M[2][0] значение M[0][2]
236 Записывает в Result.M[2][1] значение M[1][2]
237 Записывает в Result.M[2][2] значение M[2][2]
238 Записывает в Result.M[2][3] значение M[3][2]
240 Записывает в Result.M[3][0] значение M[0][3]
241 Записывает в Result.M[3][1] значение M[1][3]
242 Записывает в Result.M[3][2] значение M[2][3]
243 Записывает в Result.M[3][3] значение M[3][3]
245 Возвращает Result
```

<a id="sym-1219576"></a>

## UE::Math::TMatrix::To3x4MatrixTranspose

Source/Runtime/Core/Public/Math/Matrix.inl, строка 252 · function

```
void UE::Math::TMatrix::To3x4MatrixTranspose(T * Out) const
```

AST с фрагментами · строки 252–271

```
254 Объявляет — const T* RESTRICT Src = &(M[0][0]);
255 Операция — T* RESTRICT Dest = Out
257 Записывает в Dest[0] значение Src[0]
258 Записывает в Dest[1] значение Src[4]
259 Записывает в Dest[2] значение Src[8]
260 Записывает в Dest[3] значение Src[12]
262 Записывает в Dest[4] значение Src[1]
263 Записывает в Dest[5] значение Src[5]
264 Записывает в Dest[6] значение Src[9]
265 Записывает в Dest[7] значение Src[13]
267 Записывает в Dest[8] значение Src[2]
268 Записывает в Dest[9] значение Src[6]
269 Записывает в Dest[10] значение Src[10]
270 Записывает в Dest[11] значение Src[14]
```

<a id="sym-1219577"></a>

## UE::Math::TMatrix::To3x4MatrixTranspose

Source/Runtime/Core/Public/Math/Matrix.inl, строка 274 · function

```
void UE::Math::TMatrix::To3x4MatrixTranspose(float * Out) const
```

AST с фрагментами · строки 274–313

```
276 Объявляет — const float* RESTRICT Src = &(M[0][0]);
277 Объявляет — float* RESTRICT Dest = Out;
279 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
280   Объявляет — VectorRegister4Float InRow0 = VectorLoad(&Src[0]);
281   Объявляет — VectorRegister4Float InRow1 = VectorLoad(&Src[4]);
282   Объявляет — VectorRegister4Float InRow2 = VectorLoad(&Src[8]);
283   Объявляет — VectorRegister4Float InRow3 = VectorLoad(&Src[12]);
285   Объявляет — VectorRegister4Float Temp0 = VectorCombineLow( InRow0, InRow1);
286   Объявляет — VectorRegister4Float Temp1 = VectorCombineLow( InRow2, InRow3);
287   Объявляет — VectorRegister4Float Temp2 = VectorCombineHigh(InRow0, InRow1);
288   Объявляет — VectorRegister4Float Temp3 = VectorCombineHigh(InRow2, InRow3);
290   Объявляет — VectorRegister4Float Row0, Row1, Row2, Row3;
291   Вызывает VectorDeinterleave(Row0, Row1, Temp0, Temp1)
292   Вызывает VectorDeinterleave(Row2, Row3, Temp2, Temp3)
294   Вызывает VectorStore(Row0, &Dest[0])
295   Вызывает VectorStore(Row1, &Dest[4])
296   Вызывает VectorStore(Row2, &Dest[8])
297   Ветка препроцессора — #else
298     Записывает в Dest[0] значение Src[0]
299     Записывает в Dest[1] значение Src[4]
300     Записывает в Dest[2] значение Src[8]
301     Записывает в Dest[3] значение Src[12]
303     Записывает в Dest[4] значение Src[1]
304     Записывает в Dest[5] значение Src[5]
305     Записывает в Dest[6] значение Src[9]
306     Записывает в Dest[7] значение Src[13]
308     Записывает в Dest[8] значение Src[2]
309     Записывает в Dest[9] значение Src[6]
310     Записывает в Dest[10] значение Src[10]
311     Записывает в Dest[11] значение Src[14]
```

<a id="sym-1219578"></a>

## UE::Math::TMatrix::Determinant

Source/Runtime/Core/Public/Math/Matrix.inl, строка 318 · function

```
T UE::Math::TMatrix::Determinant() const
```

AST · строки 318–340

```
320 Возвращает M[0][0] * ( M[1][1] * (M[2][2] * M[3][3] - M[2][3] * M[3][2]) - M[2][1] * (M[1][2] * M[3][3] - M[1][3] * M[3][2]) + M[3][1] * (M[1][2] * M[2][3] - M[1][3] * M[2][2]) ) - M[1][0] * ( M[0][1] * (M[2][2] * M[3][3] - M[2][3] * M[3][2]) - M[2][1] * (M[0][2] * M[3][3] - M[0][3] * M[3][2]) + M[3][1] * (M[0][2] * M[2][3] - M[0][3] * M[2][2]) ) + M[2][0] * ( M[0][1] * (M[1][2] * M[3][3] - M[1][3] * M[3][2]) - M[1][1] * (M[0][2] * M[3][3] - M[0][3] * M[3][2]) + M[3][1] * (M[0][2] * M[1][3] - M[0][3] * M[1][2]) ) - M[3][0] * ( M[0][1] * (M[1][2] * M[2][3] - M[1][3] * M[2][2]) - M[1][1] * (M[0][2] * M[2][3] - M[0][3] * M[2][2]) + M[2][1] * (M[0][2] * M[1][3] - M[0][3] * M[1][2]) )
```

<a id="sym-1219579"></a>

## UE::Math::TMatrix::RotDeterminant

Source/Runtime/Core/Public/Math/Matrix.inl, строка 344 · function

```
T UE::Math::TMatrix::RotDeterminant() const
```

AST · строки 344–350

```
346 Возвращает M[0][0] * (M[1][1] * M[2][2] - M[1][2] * M[2][1]) - M[1][0] * (M[0][1] * M[2][2] - M[0][2] * M[2][1]) + M[2][0] * (M[0][1] * M[1][2] - M[0][2] * M[1][1])
```

<a id="sym-1219580"></a>

## UE::Math::TMatrix::InverseFast

Source/Runtime/Core/Public/Math/Matrix.inl, строка 357 · function

```
TMatrix<T> UE::Math::TMatrix::InverseFast() const
```

AST · строки 357–380

```
360 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
363   Если (GetScaledAxis(EAxis::X).IsNearlyZero(UE_SMALL_NUMBER) && GetScaledAxis(EAxis::Y).IsNearlyZero(UE_SMALL_NUMBER) && GetScaledAxis(EAxis::Z).IsNearlyZero(UE_SMALL_NUMBER))
367     Вызывает ErrorEnsure(TEXT("TMatrix<T>::InverseFast(), trying to invert a NIL matrix, this results in NaNs! Use Inverse() instead."))
371 Объявляет — TMatrix<T> Result;
372 Если ( ! VectorMatrixInverse(&Result, this) )
374   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
375     Вызывает ErrorEnsure(TEXT("TMatrix<T>::InverseFast(), trying to invert a non-invertible matrix, this results in NaNs! Use Inverse() instead."))
378 Вызывает Result.DiagnosticCheckNaN()
379 Возвращает Result
```

<a id="sym-1219581"></a>

## UE::Math::TMatrix::Inverse

Source/Runtime/Core/Public/Math/Matrix.inl, строка 384 · function

```
TMatrix<T> UE::Math::TMatrix::Inverse() const
```

AST · строки 384–401

```
388 Если (GetScaledAxis(EAxis::X).IsNearlyZero(UE_SMALL_NUMBER) && GetScaledAxis(EAxis::Y).IsNearlyZero(UE_SMALL_NUMBER) && GetScaledAxis(EAxis::Z).IsNearlyZero(UE_SMALL_NUMBER))
393   Возвращает Identity
396 Объявляет — TMatrix<T> Result;
398 Вызывает VectorMatrixInverse(&Result, this)
399 Вызывает Result.DiagnosticCheckNaN()
400 Возвращает Result
```

<a id="sym-1219582"></a>

## UE::Math::TMatrix::TransposeAdjoint

Source/Runtime/Core/Public/Math/Matrix.inl, строка 404 · function

```
TMatrix<T> UE::Math::TMatrix::TransposeAdjoint() const
```

AST · строки 404–430

```
406 Объявляет — TMatrix<T> TA;
408 Записывает в TA.M[0][0] значение this->M[1][1] * this->M[2][2] - this->M[1][2] * this->M[2][1]
409 Записывает в TA.M[0][1] значение this->M[1][2] * this->M[2][0] - this->M[1][0] * this->M[2][2]
410 Записывает в TA.M[0][2] значение this->M[1][0] * this->M[2][1] - this->M[1][1] * this->M[2][0]
411 Записывает в TA.M[0][3] значение 0.f
413 Записывает в TA.M[1][0] значение this->M[2][1] * this->M[0][2] - this->M[2][2] * this->M[0][1]
414 Записывает в TA.M[1][1] значение this->M[2][2] * this->M[0][0] - this->M[2][0] * this->M[0][2]
415 Записывает в TA.M[1][2] значение this->M[2][0] * this->M[0][1] - this->M[2][1] * this->M[0][0]
416 Записывает в TA.M[1][3] значение 0.f
418 Записывает в TA.M[2][0] значение this->M[0][1] * this->M[1][2] - this->M[0][2] * this->M[1][1]
419 Записывает в TA.M[2][1] значение this->M[0][2] * this->M[1][0] - this->M[0][0] * this->M[1][2]
420 Записывает в TA.M[2][2] значение this->M[0][0] * this->M[1][1] - this->M[0][1] * this->M[1][0]
421 Записывает в TA.M[2][3] значение 0.f
423 Записывает в TA.M[3][0] значение 0.f
424 Записывает в TA.M[3][1] значение 0.f
425 Записывает в TA.M[3][2] значение 0.f
426 Записывает в TA.M[3][3] значение 1.f
428 Вызывает TA.DiagnosticCheckNaN()
429 Возвращает TA
```

<a id="sym-1219583"></a>

## UE::Math::TMatrix::RemoveScaling

Source/Runtime/Core/Public/Math/Matrix.inl, строка 434 · function

```
void UE::Math::TMatrix::RemoveScaling(T)
```

AST · строки 434–453

```
437 Объявляет — const T SquareSum0 = (M[0][0] * M[0][0]) + (M[0][1] * M[0][1]) + (M[0][2] * M[0][2]);
438 Объявляет — const T SquareSum1 = (M[1][0] * M[1][0]) + (M[1][1] * M[1][1]) + (M[1][2] * M[1][2]);
439 Объявляет — const T SquareSum2 = (M[2][0] * M[2][0]) + (M[2][1] * M[2][1]) + (M[2][2] * M[2][2]);
440 Объявляет — const T Scale0 = SquareSum0 > T(0) ? FMath::InvSqrt(SquareSum0) : T(1);
441 Объявляет — const T Scale1 = SquareSum1 > T(0) ? FMath::InvSqrt(SquareSum1) : T(1);
442 Объявляет — const T Scale2 = SquareSum2 > T(0) ? FMath::InvSqrt(SquareSum2) : T(1);
443 Обновляет M[0][0] операцией *= с Scale0
444 Обновляет M[0][1] операцией *= с Scale0
445 Обновляет M[0][2] операцией *= с Scale0
446 Обновляет M[1][0] операцией *= с Scale1
447 Обновляет M[1][1] операцией *= с Scale1
448 Обновляет M[1][2] операцией *= с Scale1
449 Обновляет M[2][0] операцией *= с Scale2
450 Обновляет M[2][1] операцией *= с Scale2
451 Обновляет M[2][2] операцией *= с Scale2
452 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1219584"></a>

## UE::Math::TMatrix::GetMatrixWithoutScale

Source/Runtime/Core/Public/Math/Matrix.inl, строка 457 · function

```
TMatrix<T> UE::Math::TMatrix::GetMatrixWithoutScale(T Tolerance) const
```

AST · строки 457–462

```
459 Объявляет — TMatrix<T> Result = (TMatrix<T>&)*this;
460 Вызывает Result.RemoveScaling(Tolerance)
461 Возвращает Result
```

<a id="sym-1219585"></a>

## UE::Math::TMatrix::ExtractScaling

Source/Runtime/Core/Public/Math/Matrix.inl, строка 466 · function

```
TVector<T> UE::Math::TMatrix::ExtractScaling(T Tolerance)
```

AST · строки 466–518

```
468 Объявляет — TVector<T> Scale3D(0, 0, 0);
471 Объявляет — const T SquareSum0 = (M[0][0] * M[0][0]) + (M[0][1] * M[0][1]) + (M[0][2] * M[0][2]);
472 Объявляет — const T SquareSum1 = (M[1][0] * M[1][0]) + (M[1][1] * M[1][1]) + (M[1][2] * M[1][2]);
473 Объявляет — const T SquareSum2 = (M[2][0] * M[2][0]) + (M[2][1] * M[2][1]) + (M[2][2] * M[2][2]);
475 Если (SquareSum0 > Tolerance)
477   Объявляет — T Scale0 = FMath::Sqrt(SquareSum0);
478   Записывает в Scale3D[0] значение Scale0
479   Объявляет — T InvScale0 = 1.f / Scale0;
480   Обновляет M[0][0] операцией *= с InvScale0
481   Обновляет M[0][1] операцией *= с InvScale0
482   Обновляет M[0][2] операцией *= с InvScale0
484 Иначе
486   Записывает в Scale3D[0] значение 0
489 Если (SquareSum1 > Tolerance)
491   Объявляет — T Scale1 = FMath::Sqrt(SquareSum1);
492   Записывает в Scale3D[1] значение Scale1
493   Объявляет — T InvScale1 = 1.f / Scale1;
494   Обновляет M[1][0] операцией *= с InvScale1
495   Обновляет M[1][1] операцией *= с InvScale1
496   Обновляет M[1][2] операцией *= с InvScale1
498 Иначе
500   Записывает в Scale3D[1] значение 0
503 Если (SquareSum2 > Tolerance)
505   Объявляет — T Scale2 = FMath::Sqrt(SquareSum2);
506   Записывает в Scale3D[2] значение Scale2
507   Объявляет — T InvScale2 = 1.f / Scale2;
508   Обновляет M[2][0] операцией *= с InvScale2
509   Обновляет M[2][1] операцией *= с InvScale2
510   Обновляет M[2][2] операцией *= с InvScale2
512 Иначе
514   Записывает в Scale3D[2] значение 0
517 Возвращает Scale3D
```

<a id="sym-1219586"></a>

## UE::Math::TMatrix::GetScaleVector

Source/Runtime/Core/Public/Math/Matrix.inl, строка 522 · function

```
TVector<T> UE::Math::TMatrix::GetScaleVector(T Tolerance) const
```

AST · строки 522–541

```
524 Объявляет — TVector<T> Scale3D(1, 1, 1);
527 Цикл — for (int32 i = 0; i < 3; i++)
529   Объявляет — const T SquareSum = (M[i][0] * M[i][0]) + (M[i][1] * M[i][1]) + (M[i][2] * M[i][2]);
530   Если (SquareSum > Tolerance)
532     Записывает в Scale3D[i] значение FMath::Sqrt(SquareSum)
534   Иначе
536     Записывает в Scale3D[i] значение 0.f
540 Возвращает Scale3D
```

<a id="sym-1219587"></a>

## UE::Math::TMatrix::RemoveTranslation

Source/Runtime/Core/Public/Math/Matrix.inl, строка 544 · function

```
TMatrix<T> UE::Math::TMatrix::RemoveTranslation() const
```

AST · строки 544–551

```
546 Объявляет — TMatrix<T> Result = (TMatrix<T>&)*this;
547 Записывает в Result.M[3][0] значение 0.0f
548 Записывает в Result.M[3][1] значение 0.0f
549 Записывает в Result.M[3][2] значение 0.0f
550 Возвращает Result
```

<a id="sym-1219588"></a>

## UE::Math::TMatrix::ConcatTranslation

Source/Runtime/Core/Public/Math/Matrix.inl, строка 554 · function

```
TMatrix<T> UE::Math::TMatrix::ConcatTranslation(const TVector<T> & Translation) const
```

AST с фрагментами · строки 554–581

```
556 Объявляет — TMatrix<T> Result;
558 Операция — T* RESTRICT Dest = &Result.M[0][0]
559 Объявляет — const T* RESTRICT Src = &M[0][0];
560 Объявляет — const T* RESTRICT Trans = &Translation.X;
562 Записывает в Dest[0] значение Src[0]
563 Записывает в Dest[1] значение Src[1]
564 Записывает в Dest[2] значение Src[2]
565 Записывает в Dest[3] значение Src[3]
566 Записывает в Dest[4] значение Src[4]
567 Записывает в Dest[5] значение Src[5]
568 Записывает в Dest[6] значение Src[6]
569 Записывает в Dest[7] значение Src[7]
570 Записывает в Dest[8] значение Src[8]
571 Записывает в Dest[9] значение Src[9]
572 Записывает в Dest[10] значение Src[10]
573 Записывает в Dest[11] значение Src[11]
574 Записывает в Dest[12] значение Src[12] + Trans[0]
575 Записывает в Dest[13] значение Src[13] + Trans[1]
576 Записывает в Dest[14] значение Src[14] + Trans[2]
577 Записывает в Dest[15] значение Src[15]
579 Вызывает DiagnosticCheckNaN()
580 Возвращает Result
```

<a id="sym-1219589"></a>

## UE::Math::TMatrix::ContainsNaN

Source/Runtime/Core/Public/Math/Matrix.inl, строка 585 · function

```
bool UE::Math::TMatrix::ContainsNaN() const
```

AST · строки 585–599

```
587 Цикл — for (int32 i = 0; i < 4; i++)
589   Цикл — for (int32 j = 0; j < 4; j++)
591     Если (!FMath::IsFinite(M[i][j]))
593       Возвращает true
598 Возвращает false
```

<a id="sym-1219590"></a>

## UE::Math::TMatrix::GetMinimumAxisScale

Source/Runtime/Core/Public/Math/Matrix.inl, строка 603 · function

```
T UE::Math::TMatrix::GetMinimumAxisScale() const
```

AST · строки 603–613

```
605 Объявляет — const T MaxRowScaleSquared = FMath::Min( GetScaledAxis(EAxis::X).SizeSquared(), FMath::Min( GetScaledAxis(EAxis::Y).SizeSquared(), GetScaledAxis(EAxis::Z).SizeSquared() ) );
612 Возвращает FMath::Sqrt(MaxRowScaleSquared)
```

<a id="sym-1219591"></a>

## UE::Math::TMatrix::GetMaximumAxisScale

Source/Runtime/Core/Public/Math/Matrix.inl, строка 617 · function

```
T UE::Math::TMatrix::GetMaximumAxisScale() const
```

AST · строки 617–627

```
619 Объявляет — const T MaxRowScaleSquared = FMath::Max( GetScaledAxis(EAxis::X).SizeSquared(), FMath::Max( GetScaledAxis(EAxis::Y).SizeSquared(), GetScaledAxis(EAxis::Z).SizeSquared() ) );
626 Возвращает FMath::Sqrt(MaxRowScaleSquared)
```

<a id="sym-1219592"></a>

## UE::Math::TMatrix::ScaleTranslation

Source/Runtime/Core/Public/Math/Matrix.inl, строка 630 · function

```
void UE::Math::TMatrix::ScaleTranslation(const TVector<T> & InScale3D)
```

AST · строки 630–635

```
632 Обновляет M[3][0] операцией *= с InScale3D.X
633 Обновляет M[3][1] операцией *= с InScale3D.Y
634 Обновляет M[3][2] операцией *= с InScale3D.Z
```

<a id="sym-1219593"></a>

## UE::Math::TMatrix::GetOrigin

Source/Runtime/Core/Public/Math/Matrix.inl, строка 640 · function

```
TVector<T> UE::Math::TMatrix::GetOrigin() const
```

AST · строки 640–643

```
642 Возвращает TVector<T>(M[3][0], M[3][1], M[3][2])
```

<a id="sym-1219594"></a>

## UE::Math::TMatrix::GetScaledAxis

Source/Runtime/Core/Public/Math/Matrix.inl, строка 646 · function

```
TVector<T> UE::Math::TMatrix::GetScaledAxis(EAxis::Type InAxis) const
```

AST · строки 646–664

```
648 Выбор ветви — switch (InAxis)
650   Ветка EAxis::X
651     Возвращает TVector<T>(M[0][0], M[0][1], M[0][2])
653   Ветка EAxis::Y
654     Возвращает TVector<T>(M[1][0], M[1][1], M[1][2])
656   Ветка EAxis::Z
657     Возвращает TVector<T>(M[2][0], M[2][1], M[2][2])
659   Ветка EAxis::None
660   Ветка default
661     Вызывает ensure(0)
662     Возвращает TVector<T>::ZeroVector
```

<a id="sym-1219595"></a>

## UE::Math::TMatrix::GetScaledAxes

Source/Runtime/Core/Public/Math/Matrix.inl, строка 667 · function

```
void UE::Math::TMatrix::GetScaledAxes(TVector<T> & X,TVector<T> & Y,TVector<T> & Z) const
```

AST · строки 667–672

```
669 Записывает в X.X значение M[0][0]
669 Записывает в X.Y значение M[0][1]
669 Записывает в X.Z значение M[0][2]
670 Записывает в Y.X значение M[1][0]
670 Записывает в Y.Y значение M[1][1]
670 Записывает в Y.Z значение M[1][2]
671 Записывает в Z.X значение M[2][0]
671 Записывает в Z.Y значение M[2][1]
671 Записывает в Z.Z значение M[2][2]
```

<a id="sym-1219596"></a>

## UE::Math::TMatrix::GetUnitAxis

Source/Runtime/Core/Public/Math/Matrix.inl, строка 675 · function

```
TVector<T> UE::Math::TMatrix::GetUnitAxis(EAxis::Type InAxis) const
```

AST · строки 675–678

```
677 Возвращает GetScaledAxis(InAxis).GetSafeNormal()
```

<a id="sym-1219597"></a>

## UE::Math::TMatrix::GetUnitAxes

Source/Runtime/Core/Public/Math/Matrix.inl, строка 681 · function

```
void UE::Math::TMatrix::GetUnitAxes(TVector<T> & X,TVector<T> & Y,TVector<T> & Z) const
```

AST · строки 681–687

```
683 Вызывает GetScaledAxes(X, Y, Z)
684 Вызывает X.Normalize()
685 Вызывает Y.Normalize()
686 Вызывает Z.Normalize()
```

<a id="sym-1219598"></a>

## UE::Math::TMatrix::SetAxis

Source/Runtime/Core/Public/Math/Matrix.inl, строка 690 · function

```
void UE::Math::TMatrix::SetAxis(int32 i,const TVector<T> & Axis)
```

AST · строки 690–697

```
692 Вызывает checkSlow(i >= 0 && i <= 2)
693 Записывает в M[i][0] значение Axis.X
694 Записывает в M[i][1] значение Axis.Y
695 Записывает в M[i][2] значение Axis.Z
696 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1219599"></a>

## UE::Math::TMatrix::SetOrigin

Source/Runtime/Core/Public/Math/Matrix.inl, строка 700 · function

```
void UE::Math::TMatrix::SetOrigin(const TVector<T> & NewOrigin)
```

AST · строки 700–706

```
702 Записывает в M[3][0] значение NewOrigin.X
703 Записывает в M[3][1] значение NewOrigin.Y
704 Записывает в M[3][2] значение NewOrigin.Z
705 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1219600"></a>

## UE::Math::TMatrix::SetAxes

Source/Runtime/Core/Public/Math/Matrix.inl, строка 709 · function

```
void UE::Math::TMatrix::SetAxes(const TVector<T> * Axis0,const TVector<T> * Axis1,const TVector<T> * Axis2,const TVector<T> * Origin)
```

AST · строки 709–736

```
711 Если (Axis0 != NULL)
713   Записывает в M[0][0] значение Axis0->X
714   Записывает в M[0][1] значение Axis0->Y
715   Записывает в M[0][2] значение Axis0->Z
717 Если (Axis1 != NULL)
719   Записывает в M[1][0] значение Axis1->X
720   Записывает в M[1][1] значение Axis1->Y
721   Записывает в M[1][2] значение Axis1->Z
723 Если (Axis2 != NULL)
725   Записывает в M[2][0] значение Axis2->X
726   Записывает в M[2][1] значение Axis2->Y
727   Записывает в M[2][2] значение Axis2->Z
729 Если (Origin != NULL)
731   Записывает в M[3][0] значение Origin->X
732   Записывает в M[3][1] значение Origin->Y
733   Записывает в M[3][2] значение Origin->Z
735 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1219601"></a>

## UE::Math::TMatrix::GetColumn

Source/Runtime/Core/Public/Math/Matrix.inl, строка 739 · function

```
TVector<T> UE::Math::TMatrix::GetColumn(int32 i) const
```

AST · строки 739–743

```
741 Вызывает checkSlow(i >= 0 && i <= 3)
742 Возвращает TVector<T>(M[0][i], M[1][i], M[2][i])
```

<a id="sym-1219602"></a>

## UE::Math::TMatrix::SetColumn

Source/Runtime/Core/Public/Math/Matrix.inl, строка 746 · function

```
void UE::Math::TMatrix::SetColumn(int32 i,TVector<T> Value)
```

AST · строки 746–752

```
748 Вызывает checkSlow(i >= 0 && i <= 3)
749 Записывает в M[0][i] значение Value.X
750 Записывает в M[1][i] значение Value.Y
751 Записывает в M[2][i] значение Value.Z
```

<a id="sym-1219603"></a>

## UE::Math::MakeFrustumPlane

Source/Runtime/Core/Public/Math/Matrix.inl, строка 755 · function

```
bool UE::Math::MakeFrustumPlane(T A,T B,T C,T D,TPlane<T> & OutPlane)
```

AST · строки 755–766

```
757 Объявляет — const T LengthSquared = A * A + B * B + C * C;
758 Если (LengthSquared > UE_DELTA * UE_DELTA)
760   Объявляет — const T InvLength = FMath::InvSqrt(LengthSquared);
761   Записывает в OutPlane значение TPlane<T>(-A * InvLength, -B * InvLength, -C * InvLength, D * InvLength)
762   Возвращает 1
764 Иначе
765   Возвращает 0
```

<a id="sym-1219604"></a>

## UE::Math::TMatrix::GetFrustumNearPlane

Source/Runtime/Core/Public/Math/Matrix.inl, строка 770 · function

```
bool UE::Math::TMatrix::GetFrustumNearPlane(TPlane<T> & OutPlane) const
```

Возвращает результат MakeFrustumPlane с аргументами  M[0][3] - M[0][2], M[1][3] - M[1][2], M[2][3] - M[2][2], M[3][3] - M[3][2], OutPlane . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 770–779

```
772 Возвращает MakeFrustumPlane( M[0][3] - M[0][2], M[1][3] - M[1][2], M[2][3] - M[2][2], M[3][3] - M[3][2], OutPlane )
```

<a id="sym-1219605"></a>

## UE::Math::TMatrix::GetFrustumFarPlane

Source/Runtime/Core/Public/Math/Matrix.inl, строка 782 · function

```
bool UE::Math::TMatrix::GetFrustumFarPlane(TPlane<T> & OutPlane) const
```

Возвращает результат MakeFrustumPlane с аргументами  M[0][2], M[1][2], M[2][2], M[3][2], OutPlane . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 782–791

```
784 Возвращает MakeFrustumPlane( M[0][2], M[1][2], M[2][2], M[3][2], OutPlane )
```

<a id="sym-1219606"></a>

## UE::Math::TMatrix::GetFrustumLeftPlane

Source/Runtime/Core/Public/Math/Matrix.inl, строка 794 · function

```
bool UE::Math::TMatrix::GetFrustumLeftPlane(TPlane<T> & OutPlane) const
```

Возвращает результат MakeFrustumPlane с аргументами  M[0][3] + M[0][0], M[1][3] + M[1][0], M[2][3] + M[2][0], M[3][3] + M[3][0], OutPlane . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 794–803

```
796 Возвращает MakeFrustumPlane( M[0][3] + M[0][0], M[1][3] + M[1][0], M[2][3] + M[2][0], M[3][3] + M[3][0], OutPlane )
```

<a id="sym-1219607"></a>

## UE::Math::TMatrix::GetFrustumRightPlane

Source/Runtime/Core/Public/Math/Matrix.inl, строка 806 · function

```
bool UE::Math::TMatrix::GetFrustumRightPlane(TPlane<T> & OutPlane) const
```

Возвращает результат MakeFrustumPlane с аргументами  M[0][3] - M[0][0], M[1][3] - M[1][0], M[2][3] - M[2][0], M[3][3] - M[3][0], OutPlane . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 806–815

```
808 Возвращает MakeFrustumPlane( M[0][3] - M[0][0], M[1][3] - M[1][0], M[2][3] - M[2][0], M[3][3] - M[3][0], OutPlane )
```

<a id="sym-1219608"></a>

## UE::Math::TMatrix::GetFrustumTopPlane

Source/Runtime/Core/Public/Math/Matrix.inl, строка 818 · function

```
bool UE::Math::TMatrix::GetFrustumTopPlane(TPlane<T> & OutPlane) const
```

Возвращает результат MakeFrustumPlane с аргументами  M[0][3] - M[0][1], M[1][3] - M[1][1], M[2][3] - M[2][1], M[3][3] - M[3][1], OutPlane . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 818–827

```
820 Возвращает MakeFrustumPlane( M[0][3] - M[0][1], M[1][3] - M[1][1], M[2][3] - M[2][1], M[3][3] - M[3][1], OutPlane )
```

<a id="sym-1219609"></a>

## UE::Math::TMatrix::GetFrustumBottomPlane

Source/Runtime/Core/Public/Math/Matrix.inl, строка 830 · function

```
bool UE::Math::TMatrix::GetFrustumBottomPlane(TPlane<T> & OutPlane) const
```

Возвращает результат MakeFrustumPlane с аргументами  M[0][3] + M[0][1], M[1][3] + M[1][1], M[2][3] + M[2][1], M[3][3] + M[3][1], OutPlane . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 830–839

```
832 Возвращает MakeFrustumPlane( M[0][3] + M[0][1], M[1][3] + M[1][1], M[2][3] + M[2][1], M[3][3] + M[3][1], OutPlane )
```

<a id="sym-1219610"></a>

## UE::Math::TMatrix::Mirror

Source/Runtime/Core/Public/Math/Matrix.inl, строка 846 · function

```
void UE::Math::TMatrix::Mirror(EAxis::Type MirrorAxis,EAxis::Type FlipAxis)
```

AST · строки 846–891

```
848 Если (MirrorAxis == EAxis::X)
850   Обновляет M[0][0] операцией *= с -1.f
851   Обновляет M[1][0] операцией *= с -1.f
852   Обновляет M[2][0] операцией *= с -1.f
854   Обновляет M[3][0] операцией *= с -1.f
856 Иначе
856   Если (MirrorAxis == EAxis::Y)
858     Обновляет M[0][1] операцией *= с -1.f
859     Обновляет M[1][1] операцией *= с -1.f
860     Обновляет M[2][1] операцией *= с -1.f
862     Обновляет M[3][1] операцией *= с -1.f
864   Иначе
864     Если (MirrorAxis == EAxis::Z)
866       Обновляет M[0][2] операцией *= с -1.f
867       Обновляет M[1][2] операцией *= с -1.f
868       Обновляет M[2][2] операцией *= с -1.f
870       Обновляет M[3][2] операцией *= с -1.f
873 Если (FlipAxis == EAxis::X)
875   Обновляет M[0][0] операцией *= с -1.f
876   Обновляет M[0][1] операцией *= с -1.f
877   Обновляет M[0][2] операцией *= с -1.f
879 Иначе
879   Если (FlipAxis == EAxis::Y)
881     Обновляет M[1][0] операцией *= с -1.f
882     Обновляет M[1][1] операцией *= с -1.f
883     Обновляет M[1][2] операцией *= с -1.f
885   Иначе
885     Если (FlipAxis == EAxis::Z)
887       Обновляет M[2][0] операцией *= с -1.f
888       Обновляет M[2][1] операцией *= с -1.f
889       Обновляет M[2][2] операцией *= с -1.f
```

<a id="sym-1219611"></a>

## UE::Math::TMatrix::ApplyScale

Source/Runtime/Core/Public/Math/Matrix.inl, строка 897 · function

```
TMatrix<T> UE::Math::TMatrix::ApplyScale(T Scale) const
```

AST · строки 897–906

```
899 Объявляет — TMatrix<T> ScaleMatrix( TPlane<T>(Scale, 0.0f, 0.0f, 0.0f), TPlane<T>(0.0f, Scale, 0.0f, 0.0f), TPlane<T>(0.0f, 0.0f, Scale, 0.0f), TPlane<T>(0.0f, 0.0f, 0.0f, 1.0f) );
905 Возвращает ScaleMatrix * ((TMatrix<T>&)*this)
```

<a id="sym-1219612"></a>

## UE::Math::TPlane::TransformBy

Source/Runtime/Core/Public/Math/Matrix.inl, строка 914 · function

```
TPlane<T> UE::Math::TPlane::TransformBy(const TMatrix<T> & M) const
```

AST · строки 914–919

```
916 Объявляет — const TMatrix<T> tmpTA = M.TransposeAdjoint();
917 Объявляет — const T DetM = M.Determinant();
918 Возвращает this->TransformByUsingAdjointT(M, DetM, tmpTA)
```

<a id="sym-1219613"></a>

## UE::Math::UE::Math::TPlane::TransformByUsingAdjointT

Source/Runtime/Core/Public/Math/Matrix.inl, строка 922 · function

```
TPlane<T> UE::Math::UE::Math::TPlane::TransformByUsingAdjointT(const TMatrix<T> & M,T DetM,const TMatrix<T> & TA) const
```

Границы Ctags · строки 922–932

```
924 Объявляет — TVector<T> newNorm = TA.TransformVector(*this).GetSafeNormal();
926 Если (DetM < 0.f)
928   Обновляет newNorm операцией *= с -1.0f
931 Возвращает TPlane<T>(M.TransformPosition(*this * W), newNorm)
```

<a id="sym-1219614"></a>

## UE::Math::TBasisVectorMatrix::TBasisVectorMatrix

Source/Runtime/Core/Public/Math/Matrix.inl, строка 939 · function

```
UE::Math::TBasisVectorMatrix::TBasisVectorMatrix(const TVector<T> & XAxis,const TVector<T> & YAxis,const TVector<T> & ZAxis,const TVector<T> & Origin)
```

AST · строки 939–953

```
941 Цикл — for(uint32 RowIndex = 0;RowIndex < 3;RowIndex++)
943   Записывает в M[RowIndex][0] значение (&XAxis.X)[RowIndex]
944   Записывает в M[RowIndex][1] значение (&YAxis.X)[RowIndex]
945   Записывает в M[RowIndex][2] значение (&ZAxis.X)[RowIndex]
946   Записывает в M[RowIndex][3] значение 0.0f
948 Записывает в M[3][0] значение Origin | XAxis
949 Записывает в M[3][1] значение Origin | YAxis
950 Записывает в M[3][2] значение Origin | ZAxis
951 Записывает в M[3][3] значение 1.0f
952 Вызывает this->DiagnosticCheckNaN()
```

<a id="sym-1219615"></a>

## UE::Math::TLookFromMatrix::TLookFromMatrix

Source/Runtime/Core/Public/Math/Matrix.inl, строка 957 · function

```
UE::Math::TLookFromMatrix::TLookFromMatrix(const TVector<T> & EyePosition,const TVector<T> & LookDirection,const TVector<T> & UpVector)
```

AST · строки 957–975

```
959 Объявляет — const TVector<T> ZAxis = LookDirection.GetSafeNormal();
960 Объявляет — const TVector<T> XAxis = (UpVector ^ ZAxis).GetSafeNormal();
961 Объявляет — const TVector<T> YAxis = ZAxis ^ XAxis;
963 Цикл — for (uint32 RowIndex = 0; RowIndex < 3; RowIndex++)
965   Записывает в M[RowIndex][0] значение (&XAxis.X)[RowIndex]
966   Записывает в M[RowIndex][1] значение (&YAxis.X)[RowIndex]
967   Записывает в M[RowIndex][2] значение (&ZAxis.X)[RowIndex]
968   Записывает в M[RowIndex][3] значение 0.0f
970 Записывает в M[3][0] значение -EyePosition | XAxis
971 Записывает в M[3][1] значение -EyePosition | YAxis
972 Записывает в M[3][2] значение -EyePosition | ZAxis
973 Записывает в M[3][3] значение 1.0f
974 Вызывает this->DiagnosticCheckNaN()
```

<a id="sym-1219616"></a>

## UE::Math::TLookAtMatrix::TLookAtMatrix

Source/Runtime/Core/Public/Math/Matrix.inl, строка 979 · function

```
UE_FORCEINLINE_HINT UE::Math::TLookAtMatrix::TLookAtMatrix(const TVector<T> & EyePosition,const TVector<T> & LookAtPosition,const TVector<T> & UpVector)
```

Границы Ctags · строки 979–982

```
981 Пустое тело функции.
```

<a id="sym-1219617"></a>

## UE::Math::TMirrorMatrix::TMirrorMatrix

Source/Runtime/Core/Public/Math/MirrorMatrix.h, строка 26 · prototype

```
UE::Math::TMirrorMatrix::TMirrorMatrix(const TPlane<T> & Plane)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219619)

Комментарий исходника

```
Constructor. Updated for the fact that our FPlane uses Ax+By+Cz=D.

@param Plane source plane for mirroring (assumed normalized)
```

<a id="sym-1219618"></a>

## UE::Math::TMirrorMatrix::TMirrorMatrix

Source/Runtime/Core/Public/Math/MirrorMatrix.h, строка 30 · function

```
UE::Math::TMirrorMatrix::TMirrorMatrix(const TMirrorMatrix<FArg> & From)
```

AST · строки 30–33

```
31 Инициализирует — : TMatrix<T>(From)
32 Пустое тело функции.
```

<a id="sym-1219619"></a>

## UE::Math::TMirrorMatrix::TMirrorMatrix

Source/Runtime/Core/Public/Math/MirrorMatrix.h, строка 37 · function

```
UE::Math::TMirrorMatrix::TMirrorMatrix(const TPlane<T> & Plane)
```

AST · строки 37–45

```
37 Инициализирует — : FMatrix( TPlane<T>( -2.f*Plane.X*Plane.X + 1.f, -2.f*Plane.Y*Plane.X, -2.f*Plane.Z*Plane.X, 0.f ), TPlane<T>( -2.f*Plane.X*Plane.Y, -2.f*Plane.Y*Plane.Y + 1.f, -2.f*Plane.Z*Plane.Y, 0.f ), TPlane<T>( -2.f*Plane.X*Plane.Z, -2.f*Plane.Y*Plane.Z, -2.f*Plane.Z*Plane.Z + 1.f, 0.f ), TPlane<T>( 2.f*Plane.X*Plane.W, 2.f*Plane.Y*Plane.W, 2.f*Plane.Z*Plane.W, 1.f ) )
43 Пустое тело функции.
```

<a id="sym-1219620"></a>

## FMovingWindowAverageFast::FMovingWindowAverageFast

Source/Runtime/Core/Public/Math/MovingWindowAverageFast.h, строка 15 · function

```
FMovingWindowAverageFast::FMovingWindowAverageFast()
```

AST · строки 15–22

```
16 Инициализирует — : TotalValues(static_cast<T>(0)) , AverageValue(static_cast<T>(0)) , RemoveNextIdx(0) , NumValuesUsed(0)
21 Операция — static_assert(ArraySize > 0, "ArraySize must be greater than zero");
```

<a id="sym-1219621"></a>

## FMovingWindowAverageFast::PushValue

Source/Runtime/Core/Public/Math/MovingWindowAverageFast.h, строка 24 · function

```
void FMovingWindowAverageFast::PushValue(T Value)
```

AST · строки 24–45

```
26 Объявляет — T ValueRemoved = static_cast<T>(0);
28 Объявляет — const T NumItemsPrev = static_cast<T>(NumValuesUsed);
30 Если (ArraySize == NumValuesUsed)
32   Записывает в ValueRemoved значение ValuesArray[RemoveNextIdx]
33   Записывает в ValuesArray[RemoveNextIdx] значение Value
34   Записывает в RemoveNextIdx значение (RemoveNextIdx + 1) % ArraySize
36 Иначе
38   Записывает в ValuesArray[NumValuesUsed] значение Value
39   Операция — ++NumValuesUsed
42 Объявляет — const T MovingWindowItemsNumCur = static_cast<T>(NumValuesUsed);
43 Записывает в TotalValues значение TotalValues - ValueRemoved + Value
44 Записывает в AverageValue значение TotalValues / MovingWindowItemsNumCur
```

<a id="sym-1219622"></a>

## FMovingWindowAverageFast::GetAverage

Source/Runtime/Core/Public/Math/MovingWindowAverageFast.h, строка 47 · function

```
T FMovingWindowAverageFast::GetAverage() const
```

AST · строки 47–50

```
49 Возвращает AverageValue
```

<a id="sym-1219623"></a>

## TNumericLimits::Min

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 76 · function

```
NumericType TNumericLimits::Min()
```

AST · строки 76–79

```
78 Возвращает MIN_uint8
```

<a id="sym-1219624"></a>

## TNumericLimits::Max

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 81 · function

```
NumericType TNumericLimits::Max()
```

AST · строки 81–84

```
83 Возвращает MAX_uint8
```

<a id="sym-1219625"></a>

## TNumericLimits::Lowest

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 86 · function

```
NumericType TNumericLimits::Lowest()
```

Возвращает результат Min без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает Min()
```

<a id="sym-1219626"></a>

## TNumericLimits::Min

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 98 · function

```
NumericType TNumericLimits::Min()
```

AST · строки 98–101

```
100 Возвращает MIN_uint16
```

<a id="sym-1219627"></a>

## TNumericLimits::Max

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 103 · function

```
NumericType TNumericLimits::Max()
```

AST · строки 103–106

```
105 Возвращает MAX_uint16
```

<a id="sym-1219628"></a>

## TNumericLimits::Lowest

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 108 · function

```
NumericType TNumericLimits::Lowest()
```

Возвращает результат Min без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает Min()
```

<a id="sym-1219629"></a>

## TNumericLimits::Min

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 120 · function

```
NumericType TNumericLimits::Min()
```

AST · строки 120–123

```
122 Возвращает MIN_uint32
```

<a id="sym-1219630"></a>

## TNumericLimits::Max

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 125 · function

```
NumericType TNumericLimits::Max()
```

AST · строки 125–128

```
127 Возвращает MAX_uint32
```

<a id="sym-1219631"></a>

## TNumericLimits::Lowest

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 130 · function

```
NumericType TNumericLimits::Lowest()
```

Возвращает результат Min без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает Min()
```

<a id="sym-1219632"></a>

## TNumericLimits::Min

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 142 · function

```
NumericType TNumericLimits::Min()
```

AST · строки 142–145

```
144 Возвращает MIN_uint64
```

<a id="sym-1219633"></a>

## TNumericLimits::Max

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 147 · function

```
NumericType TNumericLimits::Max()
```

AST · строки 147–150

```
149 Возвращает MAX_uint64
```

<a id="sym-1219634"></a>

## TNumericLimits::Lowest

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 152 · function

```
NumericType TNumericLimits::Lowest()
```

Возвращает результат Min без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает Min()
```

<a id="sym-1219635"></a>

## TNumericLimits::Min

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 164 · function

```
NumericType TNumericLimits::Min()
```

AST · строки 164–167

```
166 Возвращает MIN_int8
```

<a id="sym-1219636"></a>

## TNumericLimits::Max

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 169 · function

```
NumericType TNumericLimits::Max()
```

AST · строки 169–172

```
171 Возвращает MAX_int8
```

<a id="sym-1219637"></a>

## TNumericLimits::Lowest

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 174 · function

```
NumericType TNumericLimits::Lowest()
```

Возвращает результат Min без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает Min()
```

<a id="sym-1219638"></a>

## TNumericLimits::Min

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 186 · function

```
NumericType TNumericLimits::Min()
```

AST · строки 186–189

```
188 Возвращает MIN_int16
```

<a id="sym-1219639"></a>

## TNumericLimits::Max

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 191 · function

```
NumericType TNumericLimits::Max()
```

AST · строки 191–194

```
193 Возвращает MAX_int16
```

<a id="sym-1219640"></a>

## TNumericLimits::Lowest

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 196 · function

```
NumericType TNumericLimits::Lowest()
```

Возвращает результат Min без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает Min()
```

<a id="sym-1219641"></a>

## TNumericLimits::Min

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 208 · function

```
NumericType TNumericLimits::Min()
```

AST · строки 208–211

```
210 Возвращает MIN_int32
```

<a id="sym-1219642"></a>

## TNumericLimits::Max

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 213 · function

```
NumericType TNumericLimits::Max()
```

AST · строки 213–216

```
215 Возвращает MAX_int32
```

<a id="sym-1219643"></a>

## TNumericLimits::Lowest

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 218 · function

```
NumericType TNumericLimits::Lowest()
```

Возвращает результат Min без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает Min()
```

<a id="sym-1219644"></a>

## TNumericLimits::Min

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 230 · function

```
NumericType TNumericLimits::Min()
```

AST · строки 230–233

```
232 Возвращает MIN_int64
```

<a id="sym-1219645"></a>

## TNumericLimits::Max

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 235 · function

```
NumericType TNumericLimits::Max()
```

AST · строки 235–238

```
237 Возвращает MAX_int64
```

<a id="sym-1219646"></a>

## TNumericLimits::Lowest

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 240 · function

```
NumericType TNumericLimits::Lowest()
```

Возвращает результат Min без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает Min()
```

<a id="sym-1219647"></a>

## TNumericLimits::Min

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 252 · function

```
NumericType TNumericLimits::Min()
```

AST · строки 252–255

```
254 Возвращает MIN_flt
```

<a id="sym-1219648"></a>

## TNumericLimits::Max

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 257 · function

```
NumericType TNumericLimits::Max()
```

AST · строки 257–260

```
259 Возвращает MAX_flt
```

<a id="sym-1219649"></a>

## TNumericLimits::Lowest

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 262 · function

```
NumericType TNumericLimits::Lowest()
```

AST · строки 262–265

```
264 Возвращает -Max()
```

<a id="sym-1219650"></a>

## TNumericLimits::Min

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 274 · function

```
NumericType TNumericLimits::Min()
```

AST · строки 274–277

```
276 Возвращает MIN_dbl
```

<a id="sym-1219651"></a>

## TNumericLimits::Max

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 279 · function

```
NumericType TNumericLimits::Max()
```

AST · строки 279–282

```
281 Возвращает MAX_dbl
```

<a id="sym-1219652"></a>

## TNumericLimits::Lowest

Source/Runtime/Core/Public/Math/NumericLimits.h, строка 284 · function

```
NumericType TNumericLimits::Lowest()
```

AST · строки 284–287

```
286 Возвращает -Max()
```

<a id="sym-1219653"></a>

## FOrientedBox::FOrientedBox

Source/Runtime/Core/Public/Math/OrientedBox.h, строка 42 · function

```
FOrientedBox::FOrientedBox()
```

AST · строки 42–50

```
43 Инициализирует — : Center(0.0f) , AxisX(1.0f, 0.0f, 0.0f) , AxisY(0.0f, 1.0f, 0.0f) , AxisZ(0.0f, 0.0f, 1.0f) , ExtentX(1.0f) , ExtentY(1.0f) , ExtentZ(1.0f)
50 Пустое тело функции.
```

<a id="sym-1219654"></a>

## FOrientedBox::CalcVertices

Source/Runtime/Core/Public/Math/OrientedBox.h, строка 59 · prototype

```
void FOrientedBox::CalcVertices(FVector * Verts) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219656)

Комментарий исходника

```
Fills in the Verts array with the eight vertices of the box.

@param Verts The array to fill in with the vertices.
```

<a id="sym-1219655"></a>

## FOrientedBox::Project

Source/Runtime/Core/Public/Math/OrientedBox.h, строка 66 · prototype

```
FFloatInterval FOrientedBox::Project(const FVector & Axis) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219657)

Комментарий исходника

```
Finds the projection interval of the box when projected onto Axis.

@param Axis The unit vector defining the axis to project the box onto.
```

<a id="sym-1219656"></a>

## FOrientedBox::CalcVertices

Source/Runtime/Core/Public/Math/OrientedBox.h, строка 73 · function

```
void FOrientedBox::CalcVertices(FVector * Verts) const
```

AST · строки 73–87

```
75 Объявляет — const float Signs[] = { -1.0f, 1.0f };
77 Цикл — for (int32 i = 0; i < 2; i++)
79   Цикл — for (int32 j = 0; j < 2; j++)
81     Цикл — for (int32 k = 0; k < 2; k++)
83       Записывает в *Verts++ значение Center + (Signs[i] * ExtentX) * AxisX + (Signs[j] * ExtentY) * AxisY + (Signs[k] * ExtentZ) * AxisZ
```

<a id="sym-1219657"></a>

## FOrientedBox::Project

Source/Runtime/Core/Public/Math/OrientedBox.h, строка 89 · function

```
FFloatInterval FOrientedBox::Project(const FVector & Axis) const
```

AST · строки 89–109

```
99 Объявляет — FVector::FReal ProjectedCenter = Axis | Center;
100 Объявляет — FVector::FReal AbsProjectedAxisX = FMath::Abs(ExtentX * (Axis | AxisX));
101 Объявляет — FVector::FReal AbsProjectedAxisY = FMath::Abs(ExtentY * (Axis | AxisY));
102 Объявляет — FVector::FReal AbsProjectedAxisZ = FMath::Abs(ExtentZ * (Axis | AxisZ));
104 Объявляет — FVector::FReal AbsProjectedExtent = AbsProjectedAxisX + AbsProjectedAxisY + AbsProjectedAxisZ;
105 Возвращает FFloatInterval { float(ProjectedCenter - AbsProjectedExtent), float(ProjectedCenter + AbsProjectedExtent) }
```

<a id="sym-1219658"></a>

## UE::Math::TOrthoMatrix::TOrthoMatrix

Source/Runtime/Core/Public/Math/OrthoMatrix.h, строка 27 · prototype

```
UE::Math::TOrthoMatrix::TOrthoMatrix(T Width,T Height,T ZScale,T ZOffset)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219663)

Комментарий исходника

```
Constructor

@param Width view space width
@param Height view space height
@param ZScale scale in the Z axis
@param ZOffset offset in the Z axis
```

<a id="sym-1219659"></a>

## UE::Math::TOrthoMatrix::TOrthoMatrix

Source/Runtime/Core/Public/Math/OrthoMatrix.h, строка 31 · function

```
UE::Math::TOrthoMatrix::TOrthoMatrix(const TOrthoMatrix<FArg> & From)
```

AST · строки 31–34

```
32 Инициализирует — : TMatrix<T>(From)
33 Пустое тело функции.
```

<a id="sym-1219660"></a>

## UE::Math::TReversedZOrthoMatrix::TReversedZOrthoMatrix

Source/Runtime/Core/Public/Math/OrthoMatrix.h, строка 42 · prototype

```
UE::Math::TReversedZOrthoMatrix::TReversedZOrthoMatrix(T Width,T Height,T ZScale,T ZOffset)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219664)

<a id="sym-1219661"></a>

## UE::Math::TReversedZOrthoMatrix::TReversedZOrthoMatrix

Source/Runtime/Core/Public/Math/OrthoMatrix.h, строка 43 · prototype

```
UE::Math::TReversedZOrthoMatrix::TReversedZOrthoMatrix(T Left,T Right,T Bottom,T Top,T ZScale,T ZOffset)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219665)

<a id="sym-1219662"></a>

## UE::Math::TReversedZOrthoMatrix::TReversedZOrthoMatrix

Source/Runtime/Core/Public/Math/OrthoMatrix.h, строка 47 · function

```
UE::Math::TReversedZOrthoMatrix::TReversedZOrthoMatrix(const TReversedZOrthoMatrix<FArg> & From)
```

AST · строки 47–50

```
48 Инициализирует — : TMatrix<T>(From)
49 Пустое тело функции.
```

<a id="sym-1219663"></a>

## UE::Math::TOrthoMatrix::TOrthoMatrix

Source/Runtime/Core/Public/Math/OrthoMatrix.h, строка 54 · function

```
UE::Math::TOrthoMatrix::TOrthoMatrix(T Width,T Height,T ZScale,T ZOffset)
```

AST · строки 54–61

```
55 Инициализирует — : TMatrix<T>( TPlane<T>((Width != 0.0f) ? (1.0f / Width) : 1.0f, 0.0f, 0.0f, 0.0f), TPlane<T>(0.0f, (Height != 0.0f) ? (1.0f / Height) : 1.f, 0.0f, 0.0f), TPlane<T>(0.0f, 0.0f, ZScale, 0.0f), TPlane<T>(0.0f, 0.0f, ZOffset * ZScale, 1.0f) )
61 Пустое тело функции.
```

<a id="sym-1219664"></a>

## UE::Math::TReversedZOrthoMatrix::TReversedZOrthoMatrix

Source/Runtime/Core/Public/Math/OrthoMatrix.h, строка 65 · function

```
UE::Math::TReversedZOrthoMatrix::TReversedZOrthoMatrix(T Width,T Height,T ZScale,T ZOffset)
```

AST · строки 65–72

```
66 Инициализирует — : TMatrix<T>( TPlane<T>((Width != 0.0f) ? (1.0f / Width) : 1.0f, 0.0f, 0.0f, 0.0f), TPlane<T>(0.0f, (Height != 0.0f) ? (1.0f / Height) : 1.f, 0.0f, 0.0f), TPlane<T>(0.0f, 0.0f, -ZScale, 0.0f), TPlane<T>(0.0f, 0.0f, 1.0f - ZOffset * ZScale, 1.0f) )
72 Пустое тело функции.
```

<a id="sym-1219665"></a>

## UE::Math::TReversedZOrthoMatrix::TReversedZOrthoMatrix

Source/Runtime/Core/Public/Math/OrthoMatrix.h, строка 75 · function

```
UE::Math::TReversedZOrthoMatrix::TReversedZOrthoMatrix(T Left,T Right,T Bottom,T Top,T ZScale,T ZOffset)
```

AST · строки 75–82

```
76 Инициализирует — : TMatrix<T>( TPlane<T>(1.0f / (Right - Left), 0.0f, 0.0f, 0.0f), TPlane<T>(0.0f, 1.0f / (Top - Bottom), 0.0f, 0.0f), TPlane<T>(0.0f, 0.0f, -ZScale, 0.0f), TPlane<T>((Left + Right) / (Left - Right), (Top + Bottom) / (Bottom - Top), 1.0f - ZOffset * ZScale, 1.0f) )
82 Пустое тело функции.
```

<a id="sym-1219666"></a>

## FFloat3Packed::FFloat3Packed

Source/Runtime/Core/Public/Math/PackedVector.h, строка 32 · function

```
FFloat3Packed::FFloat3Packed()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1219667"></a>

## FFloat3Packed::FFloat3Packed

Source/Runtime/Core/Public/Math/PackedVector.h, строка 34 · prototype

```
FFloat3Packed::FFloat3Packed(const FLinearColor & Src)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197256)

<a id="sym-1219668"></a>

## FFloat3Packed::ToLinearColor

Source/Runtime/Core/Public/Math/PackedVector.h, строка 36 · prototype

```
FLinearColor FFloat3Packed::ToLinearColor() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197257)

<a id="sym-1219669"></a>

## FFixedRGBASigned8::FFixedRGBASigned8

Source/Runtime/Core/Public/Math/PackedVector.h, строка 58 · function

```
FFixedRGBASigned8::FFixedRGBASigned8()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1219670"></a>

## FFixedRGBASigned8::FFixedRGBASigned8

Source/Runtime/Core/Public/Math/PackedVector.h, строка 60 · prototype

```
FFixedRGBASigned8::FFixedRGBASigned8(const FLinearColor & Src)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197258)

<a id="sym-1219671"></a>

## FFixedRGBASigned8::ToLinearColor

Source/Runtime/Core/Public/Math/PackedVector.h, строка 62 · prototype

```
FLinearColor FFixedRGBASigned8::ToLinearColor() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197259)

<a id="sym-1219672"></a>

## FFloat3PackedSE::FFloat3PackedSE

Source/Runtime/Core/Public/Math/PackedVector.h, строка 84 · function

```
FFloat3PackedSE::FFloat3PackedSE()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1219673"></a>

## FFloat3PackedSE::FFloat3PackedSE

Source/Runtime/Core/Public/Math/PackedVector.h, строка 86 · prototype

```
FFloat3PackedSE::FFloat3PackedSE(const FLinearColor & Src)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197260)

<a id="sym-1219674"></a>

## FFloat3PackedSE::FFloat3PackedSE

Source/Runtime/Core/Public/Math/PackedVector.h, строка 87 · function

```
FFloat3PackedSE::FFloat3PackedSE(uint32 InEncodedValue)
```

AST · строки 87–87

```
87 Инициализирует — : EncodedValue(InEncodedValue)
87 Пустое тело функции.
```

<a id="sym-1219675"></a>

## FFloat3PackedSE::ToLinearColor

Source/Runtime/Core/Public/Math/PackedVector.h, строка 89 · prototype

```
FLinearColor FFloat3PackedSE::ToLinearColor() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197266)

<a id="sym-1219676"></a>

## UE::Math::TPerspectiveMatrix::TPerspectiveMatrix

Source/Runtime/Core/Public/Math/PerspectiveMatrix.h, строка 32 · prototype

```
UE::Math::TPerspectiveMatrix::TPerspectiveMatrix(T HalfFOVX,T HalfFOVY,T MultFOVX,T MultFOVY,T MinZ,T MaxZ)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219684)

Комментарий исходника

```
Constructor

@param HalfFOVX Half FOV in the X axis
@param HalfFOVY Half FOV in the Y axis
@param MultFOVX multiplier on the X axis
@param MultFOVY multiplier on the y axis
@param MinZ distance to the near Z plane
@param MaxZ distance to the far Z plane
```

<a id="sym-1219677"></a>

## UE::Math::TPerspectiveMatrix::TPerspectiveMatrix

Source/Runtime/Core/Public/Math/PerspectiveMatrix.h, строка 44 · prototype

```
UE::Math::TPerspectiveMatrix::TPerspectiveMatrix(T HalfFOV,T Width,T Height,T MinZ,T MaxZ)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219685)

Комментарий исходника

```
Constructor

@param HalfFOV half Field of View in the Y direction
@param Width view space width
@param Height view space height
@param MinZ distance to the near Z plane
@param MaxZ distance to the far Z plane
@note that the FOV you pass in is actually half the FOV, unlike most perspective matrix functions (D3DXMatrixPerspectiveFovLH).
```

<a id="sym-1219678"></a>

## UE::Math::TPerspectiveMatrix::TPerspectiveMatrix

Source/Runtime/Core/Public/Math/PerspectiveMatrix.h, строка 55 · prototype

```
UE::Math::TPerspectiveMatrix::TPerspectiveMatrix(T HalfFOV,T Width,T Height,T MinZ)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219686)

Комментарий исходника

```
Constructor

@param HalfFOV half Field of View in the Y direction
@param Width view space width
@param Height view space height
@param MinZ distance to the near Z plane
@note that the FOV you pass in is actually half the FOV, unlike most perspective matrix functions (D3DXMatrixPerspectiveFovLH).
```

<a id="sym-1219679"></a>

## UE::Math::TPerspectiveMatrix::TPerspectiveMatrix

Source/Runtime/Core/Public/Math/PerspectiveMatrix.h, строка 59 · function

```
UE::Math::TPerspectiveMatrix::TPerspectiveMatrix(const TPerspectiveMatrix<FArg> & From)
```

AST · строки 59–62

```
60 Инициализирует — : TMatrix<T>(From)
61 Пустое тело функции.
```

<a id="sym-1219680"></a>

## UE::Math::TReversedZPerspectiveMatrix::TReversedZPerspectiveMatrix

Source/Runtime/Core/Public/Math/PerspectiveMatrix.h, строка 70 · prototype

```
UE::Math::TReversedZPerspectiveMatrix::TReversedZPerspectiveMatrix(T HalfFOVX,T HalfFOVY,T MultFOVX,T MultFOVY,T MinZ,T MaxZ)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219687)

<a id="sym-1219681"></a>

## UE::Math::TReversedZPerspectiveMatrix::TReversedZPerspectiveMatrix

Source/Runtime/Core/Public/Math/PerspectiveMatrix.h, строка 71 · prototype

```
UE::Math::TReversedZPerspectiveMatrix::TReversedZPerspectiveMatrix(T HalfFOV,T Width,T Height,T MinZ,T MaxZ)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219688)

<a id="sym-1219682"></a>

## UE::Math::TReversedZPerspectiveMatrix::TReversedZPerspectiveMatrix

Source/Runtime/Core/Public/Math/PerspectiveMatrix.h, строка 72 · prototype

```
UE::Math::TReversedZPerspectiveMatrix::TReversedZPerspectiveMatrix(T HalfFOV,T Width,T Height,T MinZ)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219689)

<a id="sym-1219683"></a>

## UE::Math::TReversedZPerspectiveMatrix::TReversedZPerspectiveMatrix

Source/Runtime/Core/Public/Math/PerspectiveMatrix.h, строка 76 · function

```
UE::Math::TReversedZPerspectiveMatrix::TReversedZPerspectiveMatrix(const TReversedZPerspectiveMatrix<FArg> & From)
```

AST · строки 76–79

```
77 Инициализирует — : TMatrix<T>(From)
78 Пустое тело функции.
```

<a id="sym-1219684"></a>

## UE::Math::TPerspectiveMatrix::TPerspectiveMatrix

Source/Runtime/Core/Public/Math/PerspectiveMatrix.h, строка 91 · function

```
UE::Math::TPerspectiveMatrix::TPerspectiveMatrix(T HalfFOVX,T HalfFOVY,T MultFOVX,T MultFOVY,T MinZ,T MaxZ)
```

AST · строки 91–98

```
92 Инициализирует — : TMatrix<T>( TPlane<T>(MultFOVX / FMath::Tan(HalfFOVX), 0.0f, 0.0f, 0.0f), TPlane<T>(0.0f, MultFOVY / FMath::Tan(HalfFOVY), 0.0f, 0.0f), TPlane<T>(0.0f, 0.0f, ((MinZ == MaxZ) ? (1.0f - Z_PRECISION) : MaxZ / (MaxZ - MinZ)), 1.0f), TPlane<T>(0.0f, 0.0f, -MinZ * ((MinZ == MaxZ) ? (1.0f - Z_PRECISION) : MaxZ / (MaxZ - MinZ)), 0.0f) )
98 Пустое тело функции.
```

<a id="sym-1219685"></a>

## UE::Math::TPerspectiveMatrix::TPerspectiveMatrix

Source/Runtime/Core/Public/Math/PerspectiveMatrix.h, строка 102 · function

```
UE::Math::TPerspectiveMatrix::TPerspectiveMatrix(T HalfFOV,T Width,T Height,T MinZ,T MaxZ)
```

AST · строки 102–109

```
103 Инициализирует — : TMatrix<T>( TPlane<T>(1.0f / FMath::Tan(HalfFOV), 0.0f, 0.0f, 0.0f), TPlane<T>(0.0f, Width / FMath::Tan(HalfFOV) / Height, 0.0f, 0.0f), TPlane<T>(0.0f, 0.0f, ((MinZ == MaxZ) ? (1.0f - Z_PRECISION) : MaxZ / (MaxZ - MinZ)), 1.0f), TPlane<T>(0.0f, 0.0f, -MinZ * ((MinZ == MaxZ) ? (1.0f - Z_PRECISION) : MaxZ / (MaxZ - MinZ)), 0.0f) )
109 Пустое тело функции.
```

<a id="sym-1219686"></a>

## UE::Math::TPerspectiveMatrix::TPerspectiveMatrix

Source/Runtime/Core/Public/Math/PerspectiveMatrix.h, строка 113 · function

```
UE::Math::TPerspectiveMatrix::TPerspectiveMatrix(T HalfFOV,T Width,T Height,T MinZ)
```

AST · строки 113–120

```
114 Инициализирует — : TMatrix<T>( TPlane<T>(1.0f / FMath::Tan(HalfFOV), 0.0f, 0.0f, 0.0f), TPlane<T>(0.0f, Width / FMath::Tan(HalfFOV) / Height, 0.0f, 0.0f), TPlane<T>(0.0f, 0.0f, (1.0f - Z_PRECISION), 1.0f), TPlane<T>(0.0f, 0.0f, -MinZ * (1.0f - Z_PRECISION), 0.0f) )
120 Пустое тело функции.
```

<a id="sym-1219687"></a>

## UE::Math::TReversedZPerspectiveMatrix::TReversedZPerspectiveMatrix

Source/Runtime/Core/Public/Math/PerspectiveMatrix.h, строка 124 · function

```
UE::Math::TReversedZPerspectiveMatrix::TReversedZPerspectiveMatrix(T HalfFOVX,T HalfFOVY,T MultFOVX,T MultFOVY,T MinZ,T MaxZ)
```

AST · строки 124–131

```
125 Инициализирует — : TMatrix<T>( TPlane<T>(MultFOVX / FMath::Tan(HalfFOVX), 0.0f, 0.0f, 0.0f), TPlane<T>(0.0f, MultFOVY / FMath::Tan(HalfFOVY), 0.0f, 0.0f), TPlane<T>(0.0f, 0.0f, ((MinZ == MaxZ) ? 0.0f : MinZ / (MinZ - MaxZ)), 1.0f), TPlane<T>(0.0f, 0.0f, ((MinZ == MaxZ) ? MinZ : -MaxZ * MinZ / (MinZ - MaxZ)), 0.0f) )
131 Пустое тело функции.
```

<a id="sym-1219688"></a>

## UE::Math::TReversedZPerspectiveMatrix::TReversedZPerspectiveMatrix

Source/Runtime/Core/Public/Math/PerspectiveMatrix.h, строка 135 · function

```
UE::Math::TReversedZPerspectiveMatrix::TReversedZPerspectiveMatrix(T HalfFOV,T Width,T Height,T MinZ,T MaxZ)
```

AST · строки 135–142

```
136 Инициализирует — : TMatrix<T>( TPlane<T>(1.0f / FMath::Tan(HalfFOV), 0.0f, 0.0f, 0.0f), TPlane<T>(0.0f, Width / FMath::Tan(HalfFOV) / Height, 0.0f, 0.0f), TPlane<T>(0.0f, 0.0f, ((MinZ == MaxZ) ? 0.0f : MinZ / (MinZ - MaxZ)), 1.0f), TPlane<T>(0.0f, 0.0f, ((MinZ == MaxZ) ? MinZ : -MaxZ * MinZ / (MinZ - MaxZ)), 0.0f) )
142 Пустое тело функции.
```

<a id="sym-1219689"></a>

## UE::Math::TReversedZPerspectiveMatrix::TReversedZPerspectiveMatrix

Source/Runtime/Core/Public/Math/PerspectiveMatrix.h, строка 146 · function

```
UE::Math::TReversedZPerspectiveMatrix::TReversedZPerspectiveMatrix(T HalfFOV,T Width,T Height,T MinZ)
```

AST · строки 146–153

```
147 Инициализирует — : TMatrix<T>( TPlane<T>(1.0f / FMath::Tan(HalfFOV), 0.0f, 0.0f, 0.0f), TPlane<T>(0.0f, Width / FMath::Tan(HalfFOV) / Height, 0.0f, 0.0f), TPlane<T>(0.0f, 0.0f, 0.0f, 1.0f), TPlane<T>(0.0f, 0.0f, MinZ, 0.0f) )
153 Пустое тело функции.
```

<a id="sym-1219690"></a>

## UE::Math::TPlane::DiagnosticCheckNaN

Source/Runtime/Core/Public/Math/Plane.h, строка 48 · function

```
void UE::Math::TPlane::DiagnosticCheckNaN() const
```

AST · строки 48–54

```
50 Если (TVector<T>::ContainsNaN() || !FMath::IsFinite(W))
52   Вызывает logOrEnsureNanError(TEXT("FPlane contains NaN: %s W=%3.3f"), *TVector<T>::ToString(), W)
```

<a id="sym-1219691"></a>

## UE::Math::TPlane::DiagnosticCheckNaN

Source/Runtime/Core/Public/Math/Plane.h, строка 56 · function

```
UE_FORCEINLINE_HINT void UE::Math::TPlane::DiagnosticCheckNaN() const
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1219692"></a>

## UE::Math::TPlane::TPlane

Source/Runtime/Core/Public/Math/Plane.h, строка 62 · prototype

```
UE::Math::TPlane::TPlane()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1219693"></a>

## UE::Math::TPlane::TPlane

Source/Runtime/Core/Public/Math/Plane.h, строка 69 · prototype

```
UE_FORCEINLINE_HINT UE::Math::TPlane::TPlane(const TVector4<T> & V)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219728)

Комментарий исходника

```
Constructor.

@param V 4D vector to set up plane.
```

<a id="sym-1219694"></a>

## UE::Math::TPlane::TPlane

Source/Runtime/Core/Public/Math/Plane.h, строка 79 · prototype

```
UE::Math::TPlane::TPlane(T InX,T InY,T InZ,T InW)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219729)

Комментарий исходника

```
Constructor.

@param InX X-coefficient.
@param InY Y-coefficient.
@param InZ Z-coefficient.
@param InW W-coefficient.
```

<a id="sym-1219695"></a>

## UE::Math::TPlane::TPlane

Source/Runtime/Core/Public/Math/Plane.h, строка 87 · prototype

```
UE::Math::TPlane::TPlane(TVector<T> InNormal,T InW)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219730)

Комментарий исходника

```
Constructor.

@param InNormal Plane Normal Vector.
@param InW Plane W-coefficient.
```

<a id="sym-1219696"></a>

## UE::Math::TPlane::TPlane

Source/Runtime/Core/Public/Math/Plane.h, строка 95 · prototype

```
UE::Math::TPlane::TPlane(TVector<T> InBase,const TVector<T> & InNormal)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219731)

Комментарий исходника

```
Constructor.

@param InBase Base point in plane.
@param InNormal Plane Normal Vector.
```

<a id="sym-1219697"></a>

## UE::Math::TPlane::TPlane

Source/Runtime/Core/Public/Math/Plane.h, строка 104 · prototype

```
UE::Math::TPlane::TPlane(TVector<T> A,TVector<T> B,TVector<T> C)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219732)

Комментарий исходника

```
Constructor.

@param A First point in the plane.
@param B Second point in the plane.
@param C Third point in the plane.
```

<a id="sym-1219698"></a>

## UE::Math::TPlane::TPlane

Source/Runtime/Core/Public/Math/Plane.h, строка 111 · prototype

```
UE_FORCEINLINE_HINT UE::Math::TPlane::TPlane(EForceInit)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219733)

Комментарий исходника

```
Constructor

@param EForceInit Force Init Enum.
```

<a id="sym-1219699"></a>

## UE::Math::TPlane::IsValid

Source/Runtime/Core/Public/Math/Plane.h, строка 120 · prototype

```
UE_FORCEINLINE_HINT bool UE::Math::TPlane::IsValid() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219734)

Комментарий исходника

```
Checks if this plane is valid (ie: if it has a non-zero normal).

@return true if the plane is well-defined (has a non-zero normal), otherwise false.
```

<a id="sym-1219700"></a>

## UE::Math::TPlane::GetOrigin

Source/Runtime/Core/Public/Math/Plane.h, строка 127 · prototype

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TPlane::GetOrigin() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219736)

Комментарий исходника

```
Get the origin of this plane.

@return The origin (base point) of this plane.
```

<a id="sym-1219701"></a>

## UE::Math::TPlane::GetNormal

Source/Runtime/Core/Public/Math/Plane.h, строка 134 · prototype

```
UE_FORCEINLINE_HINT const TVector<T> & UE::Math::TPlane::GetNormal() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219735)

Комментарий исходника

```
Get the normal of this plane.

@return The normal of this plane.
```

<a id="sym-1219702"></a>

## UE::Math::TPlane::PlaneDot

Source/Runtime/Core/Public/Math/Plane.h, строка 143 · prototype

```
UE_FORCEINLINE_HINT T UE::Math::TPlane::PlaneDot(const TVector<T> & P) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219737)

Комментарий исходника

```
Calculates distance between plane and a point.

@param P The other point.
@return The distance from the plane to the point. 0: Point is on the plane. >0: Point is in front of the plane. <0: Point is behind the plane.
```

<a id="sym-1219703"></a>

## UE::Math::TPlane::Normalize

Source/Runtime/Core/Public/Math/Plane.h, строка 151 · prototype

```
bool UE::Math::TPlane::Normalize(T Tolerance=UE_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219738)

Комментарий исходника

```
Normalize this plane in-place if it is larger than a given tolerance. Leaves it unchanged if not.

@param Tolerance Minimum squared length of vector for normalization.
@return true if the plane was normalized correctly, false otherwise.
```

<a id="sym-1219704"></a>

## UE::Math::TPlane::Flip

Source/Runtime/Core/Public/Math/Plane.h, строка 158 · prototype

```
TPlane<T> UE::Math::TPlane::Flip() const
```

Комментарий исходника

```
Get a flipped version of the plane.

@return A flipped version of the plane.
```

<a id="sym-1219705"></a>

## UE::Math::TPlane::TransformBy

Source/Runtime/Core/Public/Math/Plane.h, строка 166 · prototype

```
TPlane<T> UE::Math::TPlane::TransformBy(const TMatrix<T> & M) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219612)

Комментарий исходника

```
Get the result of transforming the plane by a Matrix.

@param M The matrix to transform plane with.
@return The result of transform.
```

<a id="sym-1219706"></a>

## UE::Math::TPlane::TransformByUsingAdjointT

Source/Runtime/Core/Public/Math/Plane.h, строка 178 · prototype

```
TPlane<T> UE::Math::TPlane::TransformByUsingAdjointT(const TMatrix<T> & M,T DetM,const TMatrix<T> & TA) const
```

Комментарий исходника

```
You can optionally pass in the matrices transpose-adjoint, which save it recalculating it.
MSM: If we are going to save the transpose-adjoint we should also save the more expensive
determinant.

@param M The Matrix to transform plane with.
@param DetM Determinant of Matrix.
@param TA Transpose-adjoint of Matrix.
@return The result of transform.
```

<a id="sym-1219707"></a>

## UE::Math::TPlane::TranslateBy

Source/Runtime/Core/Public/Math/Plane.h, строка 186 · prototype

```
TPlane<T> UE::Math::TPlane::TranslateBy(const TVector<T> & V) const
```

Комментарий исходника

```
Get the result of translating the plane by the given offset

@param V The translation amount
@return The result of transform.
```

<a id="sym-1219708"></a>

## UE::Math::TPlane::operator ==

Source/Runtime/Core/Public/Math/Plane.h, строка 194 · prototype

```
bool UE::Math::TPlane::operator ==(const TPlane<T> & V) const
```

Комментарий исходника

```
Check if two planes are identical.

@param V The other plane.
@return true if planes are identical, otherwise false.
```

<a id="sym-1219709"></a>

## UE::Math::TPlane::operator !=

Source/Runtime/Core/Public/Math/Plane.h, строка 202 · prototype

```
bool UE::Math::TPlane::operator !=(const TPlane<T> & V) const
```

Комментарий исходника

```
Check if two planes are different.

@param V The other plane.
@return true if planes are different, otherwise false.
```

<a id="sym-1219710"></a>

## UE::Math::TPlane::Equals

Source/Runtime/Core/Public/Math/Plane.h, строка 211 · prototype

```
bool UE::Math::TPlane::Equals(const TPlane<T> & V,T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

Комментарий исходника

```
Checks whether two planes are equal within specified tolerance.

@param V The other plane.
@param Tolerance Error Tolerance.
@return true if the two planes are equal within specified tolerance, otherwise false.
```

<a id="sym-1219711"></a>

## UE::Math::TPlane::operator |

Source/Runtime/Core/Public/Math/Plane.h, строка 219 · prototype

```
UE_FORCEINLINE_HINT T UE::Math::TPlane::operator |(const TPlane<T> & V) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219744)

Комментарий исходника

```
Calculates dot product of two planes.

@param V The other plane.
@return The dot product.
```

<a id="sym-1219712"></a>

## UE::Math::TPlane::operator +

Source/Runtime/Core/Public/Math/Plane.h, строка 227 · prototype

```
TPlane<T> UE::Math::TPlane::operator +(const TPlane<T> & V) const
```

Комментарий исходника

```
Gets result of adding a plane to this.

@param V The other plane.
@return The result of adding a plane to this.
```

<a id="sym-1219713"></a>

## UE::Math::TPlane::operator -

Source/Runtime/Core/Public/Math/Plane.h, строка 235 · prototype

```
TPlane<T> UE::Math::TPlane::operator -(const TPlane<T> & V) const
```

Комментарий исходника

```
Gets result of subtracting a plane from this.

@param V The other plane.
@return The result of subtracting a plane from this.
```

<a id="sym-1219714"></a>

## UE::Math::TPlane::operator /

Source/Runtime/Core/Public/Math/Plane.h, строка 243 · prototype

```
TPlane<T> UE::Math::TPlane::operator /(T Scale) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219747)

Комментарий исходника

```
Gets result of dividing a plane.

@param Scale What to divide by.
@return The result of division.
```

<a id="sym-1219715"></a>

## UE::Math::TPlane::operator *

Source/Runtime/Core/Public/Math/Plane.h, строка 251 · prototype

```
TPlane<T> UE::Math::TPlane::operator *(T Scale) const
```

Комментарий исходника

```
Gets result of scaling a plane.

@param Scale The scaling factor.
@return The result of scaling.
```

<a id="sym-1219716"></a>

## UE::Math::TPlane::operator *

Source/Runtime/Core/Public/Math/Plane.h, строка 259 · prototype

```
TPlane<T> UE::Math::TPlane::operator *(const TPlane<T> & V) const
```

Комментарий исходника

```
Gets result of multiplying a plane with this.

@param V The other plane.
@return The result of multiplying a plane with this.
```

<a id="sym-1219717"></a>

## UE::Math::TPlane::operator +=

Source/Runtime/Core/Public/Math/Plane.h, строка 267 · prototype

```
TPlane<T> UE::Math::TPlane::operator +=(const TPlane<T> & V)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219750)

Комментарий исходника

```
Add another plane to this.

@param V The other plane.
@return Copy of plane after addition.
```

<a id="sym-1219718"></a>

## UE::Math::TPlane::operator -=

Source/Runtime/Core/Public/Math/Plane.h, строка 275 · prototype

```
TPlane<T> UE::Math::TPlane::operator -=(const TPlane<T> & V)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219751)

Комментарий исходника

```
Subtract another plane from this.

@param V The other plane.
@return Copy of plane after subtraction.
```

<a id="sym-1219719"></a>

## UE::Math::TPlane::operator *=

Source/Runtime/Core/Public/Math/Plane.h, строка 283 · prototype

```
TPlane<T> UE::Math::TPlane::operator *=(T Scale)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219752)

Комментарий исходника

```
Scale this plane.

@param Scale The scaling factor.
@return Copy of plane after scaling.
```

<a id="sym-1219720"></a>

## UE::Math::TPlane::operator *=

Source/Runtime/Core/Public/Math/Plane.h, строка 291 · prototype

```
TPlane<T> UE::Math::TPlane::operator *=(const TPlane<T> & V)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219753)

Комментарий исходника

```
Multiply another plane with this.

@param V The other plane.
@return Copy of plane after multiplication.
```

<a id="sym-1219721"></a>

## UE::Math::TPlane::operator /=

Source/Runtime/Core/Public/Math/Plane.h, строка 299 · prototype

```
TPlane<T> UE::Math::TPlane::operator /=(T V)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219754)

Комментарий исходника

```
Divide this plane.

@param V What to divide by.
@return Copy of plane after division.
```

<a id="sym-1219722"></a>

## UE::Math::TPlane::Serialize

Source/Runtime/Core/Public/Math/Plane.h, строка 301 · function

```
bool UE::Math::TPlane::Serialize(FArchive & Ar)
```

AST · строки 301–309

```
305 Операция — Ar << (TPlane<T>&)*this
306 Возвращает true
```

<a id="sym-1219723"></a>

## UE::Math::TPlane::SerializeFromMismatchedTag

Source/Runtime/Core/Public/Math/Plane.h, строка 311 · function

```
bool UE::Math::TPlane::SerializeFromMismatchedTag(FName StructTag,FArchive & Ar)
```

AST · строки 311–326

```
313 Если (std::is_same_v<T, float>)
315   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Plane, Plane4f, Plane4d)
317 Иначе
317   Если (std::is_same_v<T, double>)
319     Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Plane, Plane4d, Plane4f)
321   Иначе
323     Операция — static_assert(sizeof(T) == 0, "Unimplemented");
324     Возвращает false
```

<a id="sym-1219724"></a>

## UE::Math::TPlane::NetSerialize

Source/Runtime/Core/Public/Math/Plane.h, строка 333 · function

```
bool UE::Math::TPlane::NetSerialize(FArchive & Ar,class UPackageMap *,bool & bOutSuccess)
```

AST · строки 333–351

```
335 Если (Ar.IsLoading())
337   Объявляет — int16 iX, iY, iZ, iW;
338   Операция — Ar << iX << iY << iZ << iW
339   Записывает в *this значение TPlane<T>(iX, iY, iZ, iW)
341 Иначе
343   Объявляет — int16 iX((int16)FMath::RoundToInt(X));
344   Объявляет — int16 iY((int16)FMath::RoundToInt(Y));
345   Объявляет — int16 iZ((int16)FMath::RoundToInt(Z));
346   Объявляет — int16 iW((int16)FMath::RoundToInt(W));
347   Операция — Ar << iX << iY << iZ << iW
349 Записывает в bOutSuccess значение true
350 Возвращает true
```

<a id="sym-1219725"></a>

## UE::Math::TPlane::TPlane

Source/Runtime/Core/Public/Math/Plane.h, строка 355 · function

```
UE::Math::TPlane::TPlane(const TPlane<FArg> & From)
```

AST · строки 355–358

```
356 Инициализирует — : TPlane<T>((T)From.X, (T)From.Y, (T)From.Z, (T)From.W)
357 Пустое тело функции.
```

<a id="sym-1219726"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Plane.h, строка 369 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TPlane<float> & P)
```

Границы Ctags · строки 369–374

```
371 Операция — Ar << (TVector<float>&)P << P.W
372 Вызывает P.DiagnosticCheckNaN()
373 Возвращает Ar
```

<a id="sym-1219727"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Plane.h, строка 383 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TPlane<double> & P)
```

Границы Ctags · строки 383–402

```
385 Операция — Ar << (TVector<double>&)P
387 Если (Ar.UEVer() >= EUnrealEngineObjectUE5Version::LARGE_WORLD_COORDINATES)
389   Операция — Ar << P.W
391 Иначе
393   Вызывает checkf(Ar.IsLoading(), TEXT("float -> double conversion applied outside of load!"))
395   Объявляет — float SW;
396   Операция — Ar << SW
397   Записывает в P.W значение SW
400 Вызывает P.DiagnosticCheckNaN()
401 Возвращает Ar
```

<a id="sym-1219728"></a>

## UE::Math::TPlane::TPlane

Source/Runtime/Core/Public/Math/Plane.h, строка 409 · function

```
UE_FORCEINLINE_HINT UE::Math::TPlane::TPlane(const TVector4<T> & V)
```

Границы Ctags · строки 409–412

```
412 Пустое тело функции.
```

<a id="sym-1219729"></a>

## UE::Math::TPlane::TPlane

Source/Runtime/Core/Public/Math/Plane.h, строка 416 · function

```
UE::Math::TPlane::TPlane(T InX,T InY,T InZ,T InW)
```

AST · строки 416–421

```
417 Инициализирует — : TVector<T>(InX, InY, InZ) , W(InW)
420 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1219730"></a>

## UE::Math::TPlane::TPlane

Source/Runtime/Core/Public/Math/Plane.h, строка 425 · function

```
UE::Math::TPlane::TPlane(TVector<T> InNormal,T InW)
```

AST · строки 425–429

```
426 Инициализирует — : TVector<T>(InNormal), W(InW)
428 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1219731"></a>

## UE::Math::TPlane::TPlane

Source/Runtime/Core/Public/Math/Plane.h, строка 432 · function

```
UE::Math::TPlane::TPlane(TVector<T> InBase,const TVector<T> & InNormal)
```

AST · строки 432–437

```
433 Инициализирует — : TVector<T>(InNormal) , W(InBase | InNormal)
436 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1219732"></a>

## UE::Math::TPlane::TPlane

Source/Runtime/Core/Public/Math/Plane.h, строка 441 · function

```
UE::Math::TPlane::TPlane(TVector<T> A,TVector<T> B,TVector<T> C)
```

AST · строки 441–446

```
442 Инициализирует — : TVector<T>(((B - A) ^ (C - A)).GetSafeNormal())
444 Записывает в W значение A | (TVector<T>)(*this)
445 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1219733"></a>

## UE::Math::TPlane::TPlane

Source/Runtime/Core/Public/Math/Plane.h, строка 450 · function

```
UE_FORCEINLINE_HINT UE::Math::TPlane::TPlane(EForceInit)
```

Границы Ctags · строки 450–452

```
452 Пустое тело функции.
```

<a id="sym-1219734"></a>

## UE::Math::TPlane::IsValid

Source/Runtime/Core/Public/Math/Plane.h, строка 455 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TPlane::IsValid() const
```

AST · строки 455–458

```
457 Возвращает !this->IsNearlyZero()
```

<a id="sym-1219735"></a>

## UE::Math::TPlane::GetNormal

Source/Runtime/Core/Public/Math/Plane.h, строка 461 · function

```
UE_FORCEINLINE_HINT const TVector<T> & UE::Math::TPlane::GetNormal() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 461–464

```
463 Возвращает *this
```

<a id="sym-1219736"></a>

## UE::Math::TPlane::GetOrigin

Source/Runtime/Core/Public/Math/Plane.h, строка 467 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TPlane::GetOrigin() const
```

AST · строки 467–470

```
469 Возвращает GetNormal() * W
```

<a id="sym-1219737"></a>

## UE::Math::TPlane::PlaneDot

Source/Runtime/Core/Public/Math/Plane.h, строка 473 · function

```
UE_FORCEINLINE_HINT T UE::Math::TPlane::PlaneDot(const TVector<T> & P) const
```

AST · строки 473–476

```
475 Возвращает X * P.X + Y * P.Y + Z * P.Z - W
```

<a id="sym-1219738"></a>

## UE::Math::TPlane::Normalize

Source/Runtime/Core/Public/Math/Plane.h, строка 479 · function

```
bool UE::Math::TPlane::Normalize(T Tolerance)
```

AST · строки 479–489

```
481 Объявляет — const T SquareSum = X * X + Y * Y + Z * Z;
482 Если (SquareSum > Tolerance)
484   Объявляет — const T Scale = FMath::InvSqrt(SquareSum);
485   Обновляет X операцией *= с Scale
485   Обновляет Y операцией *= с Scale
485   Обновляет Z операцией *= с Scale
485   Обновляет W операцией *= с Scale
486   Возвращает true
488 Возвращает false
```

<a id="sym-1219739"></a>

## UE::Math::TPlane::Flip

Source/Runtime/Core/Public/Math/Plane.h, строка 492 · function

```
UE_FORCEINLINE_HINT TPlane<T> UE::Math::TPlane::Flip() const
```

AST · строки 492–495

```
494 Возвращает TPlane<T>(-X, -Y, -Z, -W)
```

<a id="sym-1219740"></a>

## UE::Math::TPlane::TranslateBy

Source/Runtime/Core/Public/Math/Plane.h, строка 498 · function

```
UE_FORCEINLINE_HINT TPlane<T> UE::Math::TPlane::TranslateBy(const TVector<T> & V) const
```

AST · строки 498–501

```
500 Возвращает TPlane<T>(GetOrigin() + V, GetNormal())
```

<a id="sym-1219741"></a>

## UE::Math::TPlane::operator ==

Source/Runtime/Core/Public/Math/Plane.h, строка 504 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TPlane::operator ==(const TPlane<T> & V) const
```

AST · строки 504–507

```
506 Возвращает (X == V.X) && (Y == V.Y) && (Z == V.Z) && (W == V.W)
```

<a id="sym-1219742"></a>

## UE::Math::TPlane::operator !=

Source/Runtime/Core/Public/Math/Plane.h, строка 511 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TPlane::operator !=(const TPlane<T> & V) const
```

AST · строки 511–514

```
513 Возвращает (X != V.X) || (Y != V.Y) || (Z != V.Z) || (W != V.W)
```

<a id="sym-1219743"></a>

## UE::Math::TPlane::Equals

Source/Runtime/Core/Public/Math/Plane.h, строка 518 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TPlane::Equals(const TPlane<T> & V,T Tolerance) const
```

AST · строки 518–521

```
520 Возвращает (FMath::Abs(X - V.X) < Tolerance) && (FMath::Abs(Y - V.Y) < Tolerance) && (FMath::Abs(Z - V.Z) < Tolerance) && (FMath::Abs(W - V.W) < Tolerance)
```

<a id="sym-1219744"></a>

## UE::Math::TPlane::operator |

Source/Runtime/Core/Public/Math/Plane.h, строка 525 · function

```
UE_FORCEINLINE_HINT T UE::Math::TPlane::operator |(const TPlane<T> & V) const
```

AST · строки 525–528

```
527 Возвращает X * V.X + Y * V.Y + Z * V.Z + W * V.W
```

<a id="sym-1219745"></a>

## UE::Math::TPlane::operator +

Source/Runtime/Core/Public/Math/Plane.h, строка 532 · function

```
UE_FORCEINLINE_HINT TPlane<T> UE::Math::TPlane::operator +(const TPlane<T> & V) const
```

AST · строки 532–535

```
534 Возвращает TPlane<T>(X + V.X, Y + V.Y, Z + V.Z, W + V.W)
```

<a id="sym-1219746"></a>

## UE::Math::TPlane::operator -

Source/Runtime/Core/Public/Math/Plane.h, строка 539 · function

```
UE_FORCEINLINE_HINT TPlane<T> UE::Math::TPlane::operator -(const TPlane<T> & V) const
```

AST · строки 539–542

```
541 Возвращает TPlane<T>(X - V.X, Y - V.Y, Z - V.Z, W - V.W)
```

<a id="sym-1219747"></a>

## UE::Math::TPlane::operator /

Source/Runtime/Core/Public/Math/Plane.h, строка 546 · function

```
TPlane<T> UE::Math::TPlane::operator /(T Scale) const
```

AST · строки 546–550

```
548 Объявляет — const T RScale = 1 / Scale;
549 Возвращает TPlane<T>(X * RScale, Y * RScale, Z * RScale, W * RScale)
```

<a id="sym-1219748"></a>

## UE::Math::TPlane::operator *

Source/Runtime/Core/Public/Math/Plane.h, строка 554 · function

```
UE_FORCEINLINE_HINT TPlane<T> UE::Math::TPlane::operator *(T Scale) const
```

AST · строки 554–557

```
556 Возвращает TPlane<T>(X * Scale, Y * Scale, Z * Scale, W * Scale)
```

<a id="sym-1219749"></a>

## UE::Math::TPlane::operator *

Source/Runtime/Core/Public/Math/Plane.h, строка 561 · function

```
UE_FORCEINLINE_HINT TPlane<T> UE::Math::TPlane::operator *(const TPlane<T> & V) const
```

AST · строки 561–564

```
563 Возвращает TPlane<T>(X * V.X, Y * V.Y, Z * V.Z, W * V.W)
```

<a id="sym-1219750"></a>

## UE::Math::TPlane::operator +=

Source/Runtime/Core/Public/Math/Plane.h, строка 568 · function

```
TPlane<T> UE::Math::TPlane::operator +=(const TPlane<T> & V)
```

AST · строки 568–572

```
570 Обновляет X операцией += с V.X
570 Обновляет Y операцией += с V.Y
570 Обновляет Z операцией += с V.Z
570 Обновляет W операцией += с V.W
571 Возвращает *this
```

<a id="sym-1219751"></a>

## UE::Math::TPlane::operator -=

Source/Runtime/Core/Public/Math/Plane.h, строка 576 · function

```
TPlane<T> UE::Math::TPlane::operator -=(const TPlane<T> & V)
```

AST · строки 576–580

```
578 Обновляет X операцией -= с V.X
578 Обновляет Y операцией -= с V.Y
578 Обновляет Z операцией -= с V.Z
578 Обновляет W операцией -= с V.W
579 Возвращает *this
```

<a id="sym-1219752"></a>

## UE::Math::TPlane::operator *=

Source/Runtime/Core/Public/Math/Plane.h, строка 584 · function

```
TPlane<T> UE::Math::TPlane::operator *=(T Scale)
```

AST · строки 584–588

```
586 Обновляет X операцией *= с Scale
586 Обновляет Y операцией *= с Scale
586 Обновляет Z операцией *= с Scale
586 Обновляет W операцией *= с Scale
587 Возвращает *this
```

<a id="sym-1219753"></a>

## UE::Math::TPlane::operator *=

Source/Runtime/Core/Public/Math/Plane.h, строка 592 · function

```
TPlane<T> UE::Math::TPlane::operator *=(const TPlane<T> & V)
```

AST · строки 592–596

```
594 Обновляет X операцией *= с V.X
594 Обновляет Y операцией *= с V.Y
594 Обновляет Z операцией *= с V.Z
594 Обновляет W операцией *= с V.W
595 Возвращает *this
```

<a id="sym-1219754"></a>

## UE::Math::TPlane::operator /=

Source/Runtime/Core/Public/Math/Plane.h, строка 600 · function

```
TPlane<T> UE::Math::TPlane::operator /=(T V)
```

AST · строки 600–605

```
602 Объявляет — const T RV = 1 / V;
603 Обновляет X операцией *= с RV
603 Обновляет Y операцией *= с RV
603 Обновляет Z операцией *= с RV
603 Обновляет W операцией *= с RV
604 Возвращает *this
```

<a id="sym-1219755"></a>

## UE::Math::TVector::MirrorByPlane

Source/Runtime/Core/Public/Math/Plane.h, строка 612 · function

```
TVector<T> UE::Math::TVector::MirrorByPlane(const TPlane<T> & Plane) const
```

AST · строки 612–615

```
614 Возвращает *this - Plane * (2.f * Plane.PlaneDot(*this))
```

<a id="sym-1219756"></a>

## UE::Math::TVector::PointPlaneProject

Source/Runtime/Core/Public/Math/Plane.h, строка 618 · function

```
TVector<T> UE::Math::TVector::PointPlaneProject(const TVector<T> & Point,const TPlane<T> & Plane)
```

AST · строки 618–623

```
622 Возвращает Point - Plane.PlaneDot(Point) * Plane
```

<a id="sym-1219757"></a>

## UE::Math::TVector::PointPlaneProject

Source/Runtime/Core/Public/Math/Plane.h, строка 626 · function

```
TVector<T> UE::Math::TVector::PointPlaneProject(const TVector<T> & Point,const TVector<T> & A,const TVector<T> & B,const TVector<T> & C)
```

AST · строки 626–634

```
629 Объявляет — TPlane<T> Plane(A, B, C);
633 Возвращает Point - Plane.PlaneDot(Point) * Plane
```

<a id="sym-1219758"></a>

## FMath::RayPlaneIntersection

Source/Runtime/Core/Public/Math/Plane.h, строка 644 · function

```
UE::Math::TVector<T> FMath::RayPlaneIntersection(const UE::Math::TVector<T> & RayOrigin,const UE::Math::TVector<T> & RayDirection,const UE::Math::TPlane<T> & Plane)
```

AST · строки 644–652

```
646 Операция — using TVector = UE::Math::TVector<T>;
647 Объявляет — const TVector PlaneNormal = TVector(Plane.X, Plane.Y, Plane.Z);
648 Объявляет — const TVector PlaneOrigin = PlaneNormal * Plane.W;
650 Объявляет — const T Distance = TVector::DotProduct((PlaneOrigin - RayOrigin), PlaneNormal) / TVector::DotProduct(RayDirection, PlaneNormal);
651 Возвращает RayOrigin + RayDirection * Distance
```

<a id="sym-1219759"></a>

## FMath::RayPlaneIntersectionParam

Source/Runtime/Core/Public/Math/Plane.h, строка 655 · function

```
T FMath::RayPlaneIntersectionParam(const UE::Math::TVector<T> & RayOrigin,const UE::Math::TVector<T> & RayDirection,const UE::Math::TPlane<T> & Plane)
```

AST · строки 655–662

```
657 Операция — using TVector = UE::Math::TVector<T>;
658 Объявляет — const TVector PlaneNormal = TVector(Plane.X, Plane.Y, Plane.Z);
659 Объявляет — const TVector PlaneOrigin = PlaneNormal * Plane.W;
661 Возвращает TVector::DotProduct((PlaneOrigin - RayOrigin), PlaneNormal) / TVector::DotProduct(RayDirection, PlaneNormal)
```

<a id="sym-1219760"></a>

## FMath::LinePlaneIntersection

Source/Runtime/Core/Public/Math/Plane.h, строка 665 · function

```
UE::Math::TVector<T> FMath::LinePlaneIntersection(const UE::Math::TVector<T> & Point1,const UE::Math::TVector<T> & Point2,const UE::Math::TPlane<T> & Plane)
```

AST · строки 665–676

```
672 Возвращает Point1 + (Point2 - Point1) * ((Plane.W - (Point1 | Plane)) / ((Point2 - Point1) | Plane))
```

<a id="sym-1219761"></a>

## FMath::IntersectPlanes3

Source/Runtime/Core/Public/Math/Plane.h, строка 679 · function

```
bool FMath::IntersectPlanes3(UE::Math::TVector<T> & I,const UE::Math::TPlane<T> & P1,const UE::Math::TPlane<T> & P2,const UE::Math::TPlane<T> & P3)
```

AST · строки 679–695

```
682 Объявляет — const T Det = (P1 ^ P2) | P3;
683 Если (Square(Det) < Square(0.001f))
686   Записывает в I значение UE::Math::TVector<T>::ZeroVector
687   Возвращает 0
689 Иначе
692   Записывает в I значение (P1.W * (P2 ^ P3) + P2.W * (P3 ^ P1) + P3.W * (P1 ^ P2)) / Det
694 Возвращает 1
```

<a id="sym-1219762"></a>

## FMath::IntersectPlanes2

Source/Runtime/Core/Public/Math/Plane.h, строка 698 · function

```
bool FMath::IntersectPlanes2(UE::Math::TVector<T> & I,UE::Math::TVector<T> & D,const UE::Math::TPlane<T> & P1,const UE::Math::TPlane<T> & P2)
```

AST · строки 698–716

```
701 Записывает в D значение P1 ^ P2
702 Объявляет — const T DD = D.SizeSquared();
703 Если (DD < Square(0.001f))
706   Записывает в D значение I = UE::Math::TVector<T>::ZeroVector
707   Возвращает 0
709 Иначе
712   Записывает в I значение (P1.W * (P2 ^ D) + P2.W * (D ^ P1)) / DD
713   Вызывает D.Normalize()
714   Возвращает 1
```

<a id="sym-1219763"></a>

## UE::Math::TPolynomialRootSolver::TPolynomialRootSolver

Source/Runtime/Core/Public/Math/PolynomialRootSolver.h, строка 23 · prototype

```
UE::Math::TPolynomialRootSolver::TPolynomialRootSolver()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1219764"></a>

## UE::Math::TPolynomialRootSolver::TPolynomialRootSolver

Source/Runtime/Core/Public/Math/PolynomialRootSolver.h, строка 35 · function

```
UE::Math::TPolynomialRootSolver::TPolynomialRootSolver(TArrayView<const RealType> PolyCoeffs,RealType RangeStart,RealType RangeEnd,RealType Tolerance=(RealType)UE_SMALL_NUMBER,int32 MaxNewtonIterations=20,RealType NearRootTolerance=(RealType)UE_SMALL_NUMBER)
```

Передаёт управление FindRootsInRange с аргументами PolyCoeffs, RangeStart, RangeEnd, Tolerance, MaxNewtonIterations, NearRootTolerance. Сам вызов записан как отдельная инструкция.

AST · строки 35–39

```
38 Вызывает FindRootsInRange(PolyCoeffs, RangeStart, RangeEnd, Tolerance, MaxNewtonIterations, NearRootTolerance)
```

<a id="sym-1219765"></a>

## UE::Math::TPolynomialRootSolver::FindRootsInRange

Source/Runtime/Core/Public/Math/PolynomialRootSolver.h, строка 52 · function

```
int32 UE::Math::TPolynomialRootSolver::FindRootsInRange(TArrayView<const RealType> PolyCoeffs,RealType RangeStart,RealType RangeEnd,RealType Tolerance=(RealType)UE_SMALL_NUMBER,int32 MaxNewtonIterations=20,RealType NearRootTolerance=(RealType)UE_SMALL_NUMBER)
```

AST · строки 52–241

```
55 Вызывает Roots.Reset()
57 Если (!ensure(PolyCoeffs.Num() >= PolynomialDegree + 1))
59   Возвращает 0
63 Объявляет — auto EvalPolynomial = [](RealType* Coeffs, int32 Degree, RealType Param) { RealType Value = Coeffs[Degree]; for (int32 CoeffIdx = Degree - 1; CoeffIdx >= 0; --CoeffIdx) { Value = Value * Param + Coeffs[CoeffIdx]; } return Value; };
74 Объявляет — RealType LocalCoeffs[PolynomialDegree + 1];
75 Объявляет — RealType DerivCoeffs[PolynomialDegree];
79 Объявляет — RealType FoundRoots[PolynomialDegree + 1];
80 Объявляет — int32 NumFoundRoots = 0;
83 Записывает в LocalCoeffs[0] значение PolyCoeffs[PolynomialDegree - 2]
84 Записывает в LocalCoeffs[1] значение RealType(PolynomialDegree - 1) * PolyCoeffs[PolynomialDegree - 1]
85 Записывает в LocalCoeffs[2] значение ((RealType).5 * RealType(PolynomialDegree * (PolynomialDegree - 1))) * PolyCoeffs[PolynomialDegree]
87 Объявляет — RealType Discrim = LocalCoeffs[1] * LocalCoeffs[1] - (RealType)4.0 * LocalCoeffs[0] * LocalCoeffs[2];
88 Если (Discrim >= 0)
90   Объявляет — RealType RootDiscrim = FMath::Sqrt(Discrim);
91   Объявляет — RealType BPlusSignBTimesRootDiscrim = -RealType(.5) * (LocalCoeffs[1] + (LocalCoeffs[1] < 0 ? -RootDiscrim : RootDiscrim));
93   Если (BPlusSignBTimesRootDiscrim != 0)
95     Объявляет — RealType Root0 = LocalCoeffs[0] / BPlusSignBTimesRootDiscrim;
96     Если (Root0 > RangeStart && Root0 < RangeEnd)
98       Записывает в FoundRoots[0] значение Root0
99       Операция — NumFoundRoots++
102   Если (LocalCoeffs[2] != 0)
104     Объявляет — RealType Root1 = BPlusSignBTimesRootDiscrim / LocalCoeffs[2];
105     Если (Root1 > RangeStart && Root1 < RangeEnd)
107       Записывает в FoundRoots[NumFoundRoots++] значение Root1
109       Если (NumFoundRoots == 2)
111         Если (FoundRoots[1] < FoundRoots[0])
113           Вызывает Swap(FoundRoots[0], FoundRoots[1])
115         Иначе
115           Если (FoundRoots[0] == FoundRoots[1])
117             Записывает в NumFoundRoots значение 1
125 Если (PolynomialDegree >= 3)
128   Цикл — for (int32 CurDegree = 3; CurDegree <= PolynomialDegree; ++CurDegree)
131     Записывает в FoundRoots[NumFoundRoots] значение RangeEnd
135     Объявляет — RealType DerivScale = RealType(1 + PolynomialDegree - CurDegree);
136     Цикл — for (int32 CoeffIdx = 0; CoeffIdx < CurDegree; ++CoeffIdx)
138       Записывает в DerivCoeffs[CoeffIdx] значение DerivScale * LocalCoeffs[CoeffIdx]
142     Если (CurDegree < PolynomialDegree)
144       Цикл — for (int32 CoeffIdx = CurDegree; CoeffIdx > 0; --CoeffIdx)
146         Записывает в LocalCoeffs[CoeffIdx] значение DerivCoeffs[CoeffIdx - 1] / (RealType)CoeffIdx
149       Записывает в LocalCoeffs[0] значение PolyCoeffs[PolynomialDegree - CurDegree]
152     Иначе
154       Цикл — for (int32 CoeffIdx = 0; CoeffIdx < PolynomialDegree + 1; ++CoeffIdx)
156         Записывает в LocalCoeffs[CoeffIdx] значение PolyCoeffs[CoeffIdx]
161     Объявляет — RealType CurStart = RangeStart;
162     Объявляет — RealType CurStartValue = EvalPolynomial(LocalCoeffs, CurDegree, CurStart);
163     Вызывает checkSlow(NumFoundRoots < PolynomialDegree + 1)
164     Объявляет — int32 NumNewRoots = 0;
165     Цикл — for (int32 RootIdx = 0; RootIdx < NumFoundRoots + 1; ++RootIdx)
167       Объявляет — RealType CurEnd = FoundRoots[RootIdx];
170       Вызывает checkSlow(CurStart < CurEnd)
172       Объявляет — RealType CurEndValue = EvalPolynomial(LocalCoeffs, CurDegree, CurEnd);
175       Если (CurStartValue * CurEndValue < 0)
177         Объявляет — RealType SearchBegin = CurStart, SearchBeginValue = CurStartValue;
178         Объявляет — RealType BeginSign = FMath::Sign(SearchBeginValue);
179         Объявляет — RealType SearchEnd = CurEnd;
180         Объявляет — RealType SearchParam = (RealType).5 * (SearchBegin + SearchEnd);
181         Объявляет — int32 SearchIters = MaxNewtonIterations;
182         Объявляет — RealType SearchStepSize;
183         Тело цикла — do
185           Объявляет — RealType SearchParamValue = EvalPolynomial(LocalCoeffs, CurDegree, SearchParam);
187           Если (SearchParamValue * BeginSign > 0)
189             Записывает в SearchBegin значение SearchParam
191           Иначе
193             Записывает в SearchEnd значение SearchParam
195           Объявляет — RealType SearchParamDerivValue = EvalPolynomial(DerivCoeffs, CurDegree - 1, SearchParam);
196           Объявляет — RealType NextSearchParam;
198           Если (SearchParamDerivValue != 0)
200             Объявляет — RealType NewtonApproxRoot = SearchParam - SearchParamValue / SearchParamDerivValue;
201             Если (NewtonApproxRoot > SearchBegin && NewtonApproxRoot < SearchEnd)
203               Записывает в NextSearchParam значение NewtonApproxRoot
205             Иначе
207               Записывает в NextSearchParam значение (RealType).5 * (SearchBegin + SearchEnd)
210           Иначе
212             Записывает в NextSearchParam значение (RealType).5 * (SearchBegin + SearchEnd)
214           Записывает в SearchStepSize значение FMath::Abs(NextSearchParam - SearchParam)
215           Записывает в SearchParam значение NextSearchParam
183         Условие продолжения — (SearchStepSize > Tolerance && --SearchIters > 0)
219         Записывает в FoundRoots[NumNewRoots++] значение SearchParam
222       Иначе
222         Если (RootIdx > 0 && CurStartValue <= NearRootTolerance)
224           Записывает в FoundRoots[NumNewRoots++] значение CurStart
227       Записывает в CurStart значение CurEnd
228       Записывает в CurStartValue значение CurEndValue
230     Записывает в NumFoundRoots значение NumNewRoots
236 Цикл — for (int32 Idx = 0; Idx < NumFoundRoots; ++Idx)
238   Вызывает Roots.Add(FoundRoots[Idx])
240 Возвращает NumFoundRoots
```

<a id="sym-1219766"></a>

## UE::Math::TPolynomialRootSolver::FindRootsInRange::__anon15e30ab00102

Source/Runtime/Core/Public/Math/PolynomialRootSolver.h, строка 64 · function

```
UE::Math::TPolynomialRootSolver::FindRootsInRange::__anon15e30ab00102(RealType* Coeffs, int32 Degree, RealType Param)
```

Лямбда AST · строки 64–71

```
63 Захват лямбды — []
65 Объявляет — RealType Value = Coeffs[Degree];
66 Цикл — for (int32 CoeffIdx = Degree - 1; CoeffIdx >= 0; --CoeffIdx)
68   Записывает в Value значение Value * Param + Coeffs[CoeffIdx]
70 Возвращает Value
```

<a id="sym-1219767"></a>

## UE::Math::TQuat::TQuat

Source/Runtime/Core/Public/Math/Quat.h, строка 68 · prototype

```
UE::Math::TQuat::TQuat()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1219768"></a>

## UE::Math::TQuat::TQuat

Source/Runtime/Core/Public/Math/Quat.h, строка 75 · prototype

```
UE_FORCEINLINE_HINT UE::Math::TQuat::TQuat(EForceInit)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219859)

Комментарий исходника

```
Creates and initializes a new quaternion, with the W component either 0 or 1.

@param EForceInit Force init enum: if equal to ForceInitToZero then W is 0, otherwise W = 1 (creating an identity transform)
```

<a id="sym-1219769"></a>

## UE::Math::TQuat::TQuat

Source/Runtime/Core/Public/Math/Quat.h, строка 85 · prototype

```
UE::Math::TQuat::TQuat(T InX,T InY,T InZ,T InW)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219860)

Комментарий исходника

```
Constructor.

@param InX X component of the quaternion
@param InY Y component of the quaternion
@param InZ Z component of the quaternion
@param InW W component of the quaternion
```

<a id="sym-1219770"></a>

## UE::Math::TQuat::TQuat

Source/Runtime/Core/Public/Math/Quat.h, строка 91 · function

```
UE::Math::TQuat::TQuat(T V)
```

AST · строки 91–98

```
92 Инициализирует — : X(V) , Y(V) , Z(V) , W(V)
97 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1219771"></a>

## UE::Math::TQuat::TQuat

Source/Runtime/Core/Public/Math/Quat.h, строка 106 · prototype

```
UE::Math::TQuat::TQuat(QuatVectorRegister V)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219861)

Комментарий исходника

```
Creates and initializes a new quaternion from the XYZW values in the given VectorRegister4Float.

@param V XYZW components of the quaternion packed into a single VectorRegister4Float
```

<a id="sym-1219772"></a>

## UE::Math::TQuat::MakeFromVectorRegister

Source/Runtime/Core/Public/Math/Quat.h, строка 110 · function

```
UE_FORCEINLINE_HINT TQuat<T> UE::Math::TQuat::MakeFromVectorRegister(QuatVectorRegister V)
```

AST · строки 110–113

```
112 Возвращает TQuat<T>(V)
```

<a id="sym-1219773"></a>

## UE::Math::TQuat::TQuat

Source/Runtime/Core/Public/Math/Quat.h, строка 120 · prototype

```
UE::Math::TQuat::TQuat(const TRotator<T> & R)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219857)

Комментарий исходника

```
Creates and initializes a new quaternion from the given rotator.

@param R The rotator to initialize from.
```

<a id="sym-1219774"></a>

## UE::Math::TQuat::MakeFromRotator

Source/Runtime/Core/Public/Math/Quat.h, строка 122 · function

```
UE_FORCEINLINE_HINT TQuat<T> UE::Math::TQuat::MakeFromRotator(const TRotator<T> & R)
```

AST · строки 122–125

```
124 Возвращает TQuat<T>(R)
```

<a id="sym-1219775"></a>

## UE::Math::TQuat::TQuat

Source/Runtime/Core/Public/Math/Quat.h, строка 132 · prototype

```
UE::Math::TQuat::TQuat(const TMatrix<T> & M)
```

Комментарий исходника

```
Creates and initializes a new quaternion from the given matrix.

@param M The rotation matrix to initialize from.
```

<a id="sym-1219776"></a>

## UE::Math::TQuat::TQuat

Source/Runtime/Core/Public/Math/Quat.h, строка 140 · prototype

```
UE::Math::TQuat::TQuat(TVector<T> Axis,T AngleRad)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219864)

Комментарий исходника

```
Creates and initializes a new quaternion from the a rotation around the given axis.

@param Axis assumed to be a normalized vector
@param Angle angle to rotate above the given axis (in radians)
```

<a id="sym-1219777"></a>

## UE::Math::TQuat::operator +

Source/Runtime/Core/Public/Math/Quat.h, строка 151 · prototype

```
TQuat<T> UE::Math::TQuat::operator +(const TQuat<T> & Q) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219865)

Комментарий исходника

```
Gets the result of adding a Quaternion to this.
This is a component-wise addition; composing quaternions should be done via multiplication.

@param Q The Quaternion to add.
@return The result of addition.
```

<a id="sym-1219778"></a>

## UE::Math::TQuat::operator +=

Source/Runtime/Core/Public/Math/Quat.h, строка 160 · prototype

```
TQuat<T> UE::Math::TQuat::operator +=(const TQuat<T> & Q)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219866)

Комментарий исходника

```
Adds to this quaternion.
This is a component-wise addition; composing quaternions should be done via multiplication.

@param Other The quaternion to add to this.
@return Result after addition.
```

<a id="sym-1219779"></a>

## UE::Math::TQuat::operator -

Source/Runtime/Core/Public/Math/Quat.h, строка 169 · prototype

```
TQuat<T> UE::Math::TQuat::operator -(const TQuat<T> & Q) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219867)

Комментарий исходника

```
Gets the result of subtracting a Quaternion to this.
This is a component-wise subtraction; composing quaternions should be done via multiplication.

@param Q The Quaternion to subtract.
@return The result of subtraction.
```

<a id="sym-1219780"></a>

## UE::Math::TQuat::operator -

Source/Runtime/Core/Public/Math/Quat.h, строка 176 · prototype

```
TQuat<T> UE::Math::TQuat::operator -() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219868)

Комментарий исходника

```
Negates the quaternion. Note that this represents the same rotation.

@return The result of negation.
```

<a id="sym-1219781"></a>

## UE::Math::TQuat::Equals

Source/Runtime/Core/Public/Math/Quat.h, строка 185 · prototype

```
bool UE::Math::TQuat::Equals(const TQuat<T> & Q,T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219869)

Комментарий исходника

```
Checks whether another Quaternion is equal to this, within specified tolerance.

@param Q The other Quaternion.
@param Tolerance Error tolerance for comparison with other Quaternion.
@return true if two Quaternions are equal, within specified tolerance, otherwise false.
```

<a id="sym-1219782"></a>

## UE::Math::TQuat::IsIdentity

Source/Runtime/Core/Public/Math/Quat.h, строка 194 · prototype

```
UE_FORCEINLINE_HINT bool UE::Math::TQuat::IsIdentity(T Tolerance=UE_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219870)

Комментарий исходника

```
Checks whether this Quaternion is an Identity Quaternion.
Assumes Quaternion tested is normalized.

@param Tolerance Error tolerance for comparison with Identity Quaternion.
@return true if Quaternion is a normalized Identity Quaternion.
```

<a id="sym-1219783"></a>

## UE::Math::TQuat::operator -=

Source/Runtime/Core/Public/Math/Quat.h, строка 203 · prototype

```
TQuat<T> UE::Math::TQuat::operator -=(const TQuat<T> & Q)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219871)

Комментарий исходника

```
Subtracts another quaternion from this.
This is a component-wise subtraction; composing quaternions should be done via multiplication.

@param Q The other quaternion.
@return reference to this after subtraction.
```

<a id="sym-1219784"></a>

## UE::Math::TQuat::operator *

Source/Runtime/Core/Public/Math/Quat.h, строка 214 · prototype

```
TQuat<T> UE::Math::TQuat::operator *(const TQuat<T> & Q) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219872)

Комментарий исходника

```
Gets the result of multiplying this by another quaternion (this * Q).

Order matters when composing quaternions: C = A * B will yield a quaternion C that logically
first applies B then A to any subsequent transformation (right first, then left).

@param Q The Quaternion to multiply this by.
@return The result of multiplication (this * Q).
```

<a id="sym-1219785"></a>

## UE::Math::TQuat::operator *=

Source/Runtime/Core/Public/Math/Quat.h, строка 225 · prototype

```
TQuat<T> UE::Math::TQuat::operator *=(const TQuat<T> & Q)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219873)

Комментарий исходника

```
Multiply this by a quaternion (this = this * Q).

Order matters when composing quaternions: C = A * B will yield a quaternion C that logically
first applies B then A to any subsequent transformation (right first, then left).

@param Q the quaternion to multiply this by.
@return The result of multiplication (this * Q).
```

<a id="sym-1219786"></a>

## UE::Math::TQuat::operator *

Source/Runtime/Core/Public/Math/Quat.h, строка 234 · prototype

```
TVector<T> UE::Math::TQuat::operator *(const TVector<T> & V) const
```

Комментарий исходника

```
Rotate a vector by this quaternion.

@param V the vector to be rotated
@return vector after rotation
@see RotateVector
```

<a id="sym-1219787"></a>

## UE::Math::TQuat::operator *

Source/Runtime/Core/Public/Math/Quat.h, строка 245 · prototype

```
TMatrix<T> UE::Math::TQuat::operator *(const TMatrix<T> & M) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197378)

Комментарий исходника

```
Multiply this by a matrix.
This matrix conversion came from
http://www.m-hikari.com/ija/ija-password-2008/ija-password17-20-2008/aristidouIJA17-20-2008.pdf
used for non-uniform scaling transform.

@param M Matrix to multiply by.
@return Matrix result after multiplication.
```

<a id="sym-1219788"></a>

## UE::Math::TQuat::operator *=

Source/Runtime/Core/Public/Math/Quat.h, строка 254 · function

```
TQuat<T> UE::Math::TQuat::operator *=(const FArg Scale)
```

AST · строки 254–269

```
256 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
257   Объявляет — QuatVectorRegister A = VectorLoadAligned(this);
258   Объявляет — QuatVectorRegister B = VectorSetFloat1(Scale);
259   Вызывает VectorStoreAligned(VectorMultiply(A, B), this)
260   Ветка препроцессора — #else
261     Обновляет X операцией *= с Scale
262     Обновляет Y операцией *= с Scale
263     Обновляет Z операцией *= с Scale
264     Обновляет W операцией *= с Scale
267 Вызывает DiagnosticCheckNaN()
268 Возвращает *this
```

<a id="sym-1219789"></a>

## UE::Math::TQuat::operator *

Source/Runtime/Core/Public/Math/Quat.h, строка 278 · function

```
TQuat<T> UE::Math::TQuat::operator *(const FArg Scale) const
```

AST · строки 278–287

```
280 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
281   Объявляет — QuatVectorRegister A = VectorLoadAligned(this);
282   Объявляет — QuatVectorRegister B = VectorSetFloat1((T)Scale);
283   Возвращает TQuat(VectorMultiply(A, B))
284   Ветка препроцессора — #else
285     Возвращает TQuat(Scale * X, Scale * Y, Scale * Z, Scale * W)
```

<a id="sym-1219790"></a>

## UE::Math::TQuat::operator /=

Source/Runtime/Core/Public/Math/Quat.h, строка 296 · function

```
TQuat<T> UE::Math::TQuat::operator /=(const FArg Scale)
```

AST · строки 296–312

```
298 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
299   Объявляет — QuatVectorRegister A = VectorLoadAligned(this);
300   Объявляет — QuatVectorRegister B = VectorSetFloat1((T)Scale);
301   Вызывает VectorStoreAligned(VectorDivide(A, B), this)
302   Ветка препроцессора — #else
303     Объявляет — const T Recip = T(1.0f) / Scale;
304     Обновляет X операцией *= с Recip
305     Обновляет Y операцией *= с Recip
306     Обновляет Z операцией *= с Recip
307     Обновляет W операцией *= с Recip
310 Вызывает DiagnosticCheckNaN()
311 Возвращает *this
```

<a id="sym-1219791"></a>

## UE::Math::TQuat::operator /

Source/Runtime/Core/Public/Math/Quat.h, строка 321 · function

```
TQuat<T> UE::Math::TQuat::operator /(const FArg Scale) const
```

AST · строки 321–331

```
323 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
324   Объявляет — QuatVectorRegister A = VectorLoadAligned(this);
325   Объявляет — QuatVectorRegister B = VectorSetFloat1(Scale);
326   Возвращает TQuat(VectorDivide(A, B))
327   Ветка препроцессора — #else
328     Объявляет — const T Recip = 1.0f / Scale;
329     Возвращает TQuat(X * Recip, Y * Recip, Z * Recip, W * Recip)
```

<a id="sym-1219792"></a>

## UE::Math::TQuat::Identical

Source/Runtime/Core/Public/Math/Quat.h, строка 337 · prototype

```
bool UE::Math::TQuat::Identical(const TQuat * Q,const uint32 PortFlags) const
```

Комментарий исходника

```
Identical implementation for TQuat properties. 
Avoids intrinsics to remain consistent with previous per-property comparison.
```

<a id="sym-1219793"></a>

## UE::Math::TQuat::operator ==

Source/Runtime/Core/Public/Math/Quat.h, строка 348 · prototype

```
bool UE::Math::TQuat::operator ==(const TQuat<T> & Q) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219877)

Комментарий исходника

```
Checks whether two quaternions are identical.
This is an exact comparison per-component;see Equals() for a comparison
that allows for a small error tolerance and flipped axes of rotation.

@param Q The other quaternion.
@return true if two quaternion are identical, otherwise false.
@see Equals
```

<a id="sym-1219794"></a>

## UE::Math::TQuat::operator !=

Source/Runtime/Core/Public/Math/Quat.h, строка 356 · prototype

```
bool UE::Math::TQuat::operator !=(const TQuat<T> & Q) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219878)

Комментарий исходника

```
Checks whether two quaternions are not identical.

@param Q The other quaternion.
@return true if two quaternion are not identical, otherwise false.
```

<a id="sym-1219795"></a>

## UE::Math::TQuat::operator |

Source/Runtime/Core/Public/Math/Quat.h, строка 364 · prototype

```
T UE::Math::TQuat::operator |(const TQuat<T> & Q) const
```

Комментарий исходника

```
Calculates dot product of two quaternions.

@param Q The other quaternions.
@return The dot product.
```

<a id="sym-1219796"></a>

## UE::Math::TQuat::MakeFromEuler

Source/Runtime/Core/Public/Math/Quat.h, строка 374 · prototype

```
TQuat<T> UE::Math::TQuat::MakeFromEuler(const TVector<T> & Euler)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197380)

Комментарий исходника

```
Convert a vector of floating-point Euler angles (in degrees) into a Quaternion.

@param Euler the Euler angles
@return constructed TQuat
```

<a id="sym-1219797"></a>

## UE::Math::TQuat::Euler

Source/Runtime/Core/Public/Math/Quat.h, строка 377 · prototype

```
TVector<T> UE::Math::TQuat::Euler() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197392)

Комментарий исходника

```
Convert a Quaternion into floating-point Euler angles (in degrees).
```

<a id="sym-1219798"></a>

## UE::Math::TQuat::Normalize

Source/Runtime/Core/Public/Math/Quat.h, строка 385 · prototype

```
void UE::Math::TQuat::Normalize(T Tolerance=UE_SMALL_NUMBER)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219880)

Комментарий исходника

```
Normalize this quaternion if it is large enough.
If it is too small, returns an identity quaternion.

@param Tolerance Minimum squared length of quaternion for normalization.
```

<a id="sym-1219799"></a>

## UE::Math::TQuat::GetNormalized

Source/Runtime/Core/Public/Math/Quat.h, строка 393 · prototype

```
TQuat<T> UE::Math::TQuat::GetNormalized(T Tolerance=UE_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219881)

Комментарий исходника

```
Get a normalized copy of this quaternion.
If it is too small, returns an identity quaternion.

@param Tolerance Minimum squared length of quaternion for normalization.
```

<a id="sym-1219800"></a>

## UE::Math::TQuat::IsNormalized

Source/Runtime/Core/Public/Math/Quat.h, строка 396 · prototype

```
bool UE::Math::TQuat::IsNormalized() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219882)

Комментарий исходника

```
Return true if this quaternion is normalized
```

<a id="sym-1219801"></a>

## UE::Math::TQuat::Size

Source/Runtime/Core/Public/Math/Quat.h, строка 403 · prototype

```
UE_FORCEINLINE_HINT T UE::Math::TQuat::Size() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219883)

Комментарий исходника

```
Get the length of this quaternion.

@return The length of this quaternion.
```

<a id="sym-1219802"></a>

## UE::Math::TQuat::SizeSquared

Source/Runtime/Core/Public/Math/Quat.h, строка 410 · prototype

```
UE_FORCEINLINE_HINT T UE::Math::TQuat::SizeSquared() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219884)

Комментарий исходника

```
Get the length squared of this quaternion.

@return The length of this quaternion.
```

<a id="sym-1219803"></a>

## UE::Math::TQuat::GetAngle

Source/Runtime/Core/Public/Math/Quat.h, строка 417 · prototype

```
UE_FORCEINLINE_HINT T UE::Math::TQuat::GetAngle() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219885)

Комментарий исходника

```
Get the angle in radians of this quaternion 
@warning : The rotation returned may not be the shortest version.
           You may wish to call GetShortestArcWith(FQuat::Identity) first.
```

<a id="sym-1219804"></a>

## UE::Math::TQuat::ToAxisAndAngle

Source/Runtime/Core/Public/Math/Quat.h, строка 428 · prototype

```
void UE::Math::TQuat::ToAxisAndAngle(TVector<T> & Axis,float & Angle) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219886)

Комментарий исходника

```
get the axis and angle of rotation of this quaternion

@param Axis{out] Normalized rotation axis of the quaternion
@param Angle{out] Angle of the quaternion in radians
@warning : Requires this quaternion to be normalized.
@warning : The rotation returned may not be the shortest version.
           You may wish to call GetShortestArcWith(FQuat::Identity) first.
```

<a id="sym-1219805"></a>

## UE::Math::TQuat::ToAxisAndAngle

Source/Runtime/Core/Public/Math/Quat.h, строка 429 · prototype

```
void UE::Math::TQuat::ToAxisAndAngle(TVector<T> & Axis,double & Angle) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219887)

<a id="sym-1219806"></a>

## UE::Math::TQuat::ToRotationVector

Source/Runtime/Core/Public/Math/Quat.h, строка 439 · prototype

```
TVector<T> UE::Math::TQuat::ToRotationVector() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219888)

Комментарий исходника

```
Get the rotation vector corresponding to this quaternion. 
The direction of the vector represents the rotation axis, 
and the magnitude the angle in radians.
@warning : Requires this quaternion to be normalized. 
@warning : The rotation returned may not be the shortest version. 
           You may wish to call GetShortestArcWith(FQuat::Identity) first.
```

<a id="sym-1219807"></a>

## UE::Math::TQuat::MakeFromRotationVector

Source/Runtime/Core/Public/Math/Quat.h, строка 446 · prototype

```
TQuat<T> UE::Math::TQuat::MakeFromRotationVector(const TVector<T> & RotationVector)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219889)

Комментарий исходника

```
Constructs a quaternion corresponding to the rotation vector. 
The direction of the vector represents the rotation axis, 
and the magnitude the angle in radians.
```

<a id="sym-1219808"></a>

## UE::Math::TQuat::ToSwingTwist

Source/Runtime/Core/Public/Math/Quat.h, строка 456 · prototype

```
void UE::Math::TQuat::ToSwingTwist(const TVector<T> & InTwistAxis,TQuat<T> & OutSwing,TQuat<T> & OutTwist) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197381)

Комментарий исходника

```
Get the swing and twist decomposition for a specified axis

@param InTwistAxis Axis to use for decomposition
@param OutSwing swing component quaternion
@param OutTwist Twist component quaternion
@warning assumes normalized quaternion and twist axis
```

<a id="sym-1219809"></a>

## UE::Math::TQuat::GetTwistAngle

Source/Runtime/Core/Public/Math/Quat.h, строка 465 · prototype

```
T UE::Math::TQuat::GetTwistAngle(const TVector<T> & TwistAxis) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197382)

Комментарий исходника

```
Get the twist angle (in radians) for a specified axis

@param TwistAxis Axis to use for decomposition
@return Twist angle (in radians)
@warning assumes normalized quaternion and twist axis
```

<a id="sym-1219810"></a>

## UE::Math::TQuat::RotateVector

Source/Runtime/Core/Public/Math/Quat.h, строка 473 · prototype

```
TVector<T> UE::Math::TQuat::RotateVector(TVector<T> V) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219892)

Комментарий исходника

```
Rotate a vector by this quaternion.

@param V the vector to be rotated
@return vector after rotation
```

<a id="sym-1219811"></a>

## UE::Math::TQuat::UnrotateVector

Source/Runtime/Core/Public/Math/Quat.h, строка 481 · prototype

```
TVector<T> UE::Math::TQuat::UnrotateVector(TVector<T> V) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219893)

Комментарий исходника

```
Rotate a vector by the inverse of this quaternion.

@param V the vector to be rotated
@return vector after rotation by the inverse of this quaternion.
```

<a id="sym-1219812"></a>

## UE::Math::TQuat::Log

Source/Runtime/Core/Public/Math/Quat.h, строка 488 · prototype

```
TQuat<T> UE::Math::TQuat::Log() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197397)

Комментарий исходника

```
@return quaternion with W=0 and V=theta*v.
@warning : The rotation returned may not be the shortest version.
           You may wish to call GetShortestArcWith(FQuat::Identity) first.
```

<a id="sym-1219813"></a>

## UE::Math::TQuat::Exp

Source/Runtime/Core/Public/Math/Quat.h, строка 495 · prototype

```
TQuat<T> UE::Math::TQuat::Exp() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197398)

Комментарий исходника

```
@note Exp should really only be used after Log.
Assumes a quaternion with W=0 and V=theta*v (where |v| = 1).
Exp(q) = (sin(theta)*v, cos(theta))
```

<a id="sym-1219814"></a>

## UE::Math::TQuat::Inverse

Source/Runtime/Core/Public/Math/Quat.h, строка 501 · prototype

```
TQuat<T> UE::Math::TQuat::Inverse() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219894)

Комментарий исходника

```
@return inverse of this quaternion
@warning : Requires this quaternion to be normalized.
```

<a id="sym-1219815"></a>

## UE::Math::TQuat::EnforceShortestArcWith

Source/Runtime/Core/Public/Math/Quat.h, строка 507 · prototype

```
void UE::Math::TQuat::EnforceShortestArcWith(const TQuat<T> & OtherQuat)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219895)

Комментарий исходника

```
Enforce that the delta between this Quaternion and another one represents
the shortest possible rotation angle
```

<a id="sym-1219816"></a>

## UE::Math::TQuat::GetShortestArcWith

Source/Runtime/Core/Public/Math/Quat.h, строка 513 · prototype

```
TQuat<T> UE::Math::TQuat::GetShortestArcWith(const TQuat<T> & OtherQuat) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219896)

Комментарий исходника

```
Returns the version of this quaternion that represents the shortest rotation angle 
to the other quaternion
```

<a id="sym-1219817"></a>

## UE::Math::TQuat::GetAxisX

Source/Runtime/Core/Public/Math/Quat.h, строка 516 · prototype

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TQuat::GetAxisX() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219897)

Комментарий исходника

```
Get the forward direction (X axis) after it has been rotated by this Quaternion.
```

<a id="sym-1219818"></a>

## UE::Math::TQuat::GetAxisY

Source/Runtime/Core/Public/Math/Quat.h, строка 519 · prototype

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TQuat::GetAxisY() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219898)

Комментарий исходника

```
Get the right direction (Y axis) after it has been rotated by this Quaternion.
```

<a id="sym-1219819"></a>

## UE::Math::TQuat::GetAxisZ

Source/Runtime/Core/Public/Math/Quat.h, строка 522 · prototype

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TQuat::GetAxisZ() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219899)

Комментарий исходника

```
Get the up direction (Z axis) after it has been rotated by this Quaternion.
```

<a id="sym-1219820"></a>

## UE::Math::TQuat::GetForwardVector

Source/Runtime/Core/Public/Math/Quat.h, строка 525 · prototype

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TQuat::GetForwardVector() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219900)

Комментарий исходника

```
Get the forward direction (X axis) after it has been rotated by this Quaternion.
```

<a id="sym-1219821"></a>

## UE::Math::TQuat::GetRightVector

Source/Runtime/Core/Public/Math/Quat.h, строка 528 · prototype

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TQuat::GetRightVector() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219901)

Комментарий исходника

```
Get the right direction (Y axis) after it has been rotated by this Quaternion.
```

<a id="sym-1219822"></a>

## UE::Math::TQuat::GetUpVector

Source/Runtime/Core/Public/Math/Quat.h, строка 531 · prototype

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TQuat::GetUpVector() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219902)

Комментарий исходника

```
Get the up direction (Z axis) after it has been rotated by this Quaternion.
```

<a id="sym-1219823"></a>

## UE::Math::TQuat::Vector

Source/Runtime/Core/Public/Math/Quat.h, строка 534 · prototype

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TQuat::Vector() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219903)

Комментарий исходника

```
Convert a rotation into a unit vector facing in its direction. Equivalent to GetForwardVector().
```

<a id="sym-1219824"></a>

## UE::Math::TQuat::Rotator

Source/Runtime/Core/Public/Math/Quat.h, строка 537 · prototype

```
TRotator<T> UE::Math::TQuat::Rotator() const
```

Комментарий исходника

```
Get the TRotator<T> representation of this Quaternion.
```

<a id="sym-1219825"></a>

## UE::Math::TQuat::ToMatrix

Source/Runtime/Core/Public/Math/Quat.h, строка 540 · prototype

```
UE_FORCEINLINE_HINT TMatrix<T> UE::Math::TQuat::ToMatrix() const
```

Комментарий исходника

```
Get the TMatrix<T> representation of this Quaternion.
```

<a id="sym-1219826"></a>

## UE::Math::TQuat::ToMatrix

Source/Runtime/Core/Public/Math/Quat.h, строка 543 · prototype

```
void UE::Math::TQuat::ToMatrix(TMatrix<T> & Mat) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197379)

Комментарий исходника

```
Get the TMatrix<T> representation of this Quaternion and store it in Mat
```

<a id="sym-1219827"></a>

## UE::Math::TQuat::GetRotationAxis

Source/Runtime/Core/Public/Math/Quat.h, строка 550 · prototype

```
TVector<T> UE::Math::TQuat::GetRotationAxis() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219890)

Комментарий исходника

```
Get the axis of rotation of the Quaternion.
This is the axis around which rotation occurs to transform the canonical coordinate system to the target orientation.
For the identity Quaternion which has no such rotation, TVector<T>(1,0,0) is returned.
```

<a id="sym-1219828"></a>

## UE::Math::TQuat::AngularDistance

Source/Runtime/Core/Public/Math/Quat.h, строка 553 · prototype

```
T UE::Math::TQuat::AngularDistance(const TQuat<T> & Q) const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219891)

Комментарий исходника

```
Find the angular distance between two rotation quaternions (in radians)
```

<a id="sym-1219829"></a>

## UE::Math::TQuat::NetSerialize

Source/Runtime/Core/Public/Math/Quat.h, строка 560 · prototype

```
bool UE::Math::TQuat::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197393)

Комментарий исходника

```
Serializes the vector compressed for e.g. network transmission.
@param Ar Archive to serialize to/ from.
@return false to allow the ordinary struct code to run (this never happens).
```

<a id="sym-1219830"></a>

## UE::Math::TQuat::ContainsNaN

Source/Runtime/Core/Public/Math/Quat.h, строка 567 · prototype

```
bool UE::Math::TQuat::ContainsNaN() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219909)

Комментарий исходника

```
Utility to check if there are any non-finite values (NaN or Inf) in this Quat.

@return true if there are any non-finite values in this Quaternion, otherwise false.
```

<a id="sym-1219831"></a>

## UE::Math::TQuat::ToString

Source/Runtime/Core/Public/Math/Quat.h, строка 574 · prototype

```
FString UE::Math::TQuat::ToString() const
```

Комментарий исходника

```
Get a textual representation of the vector.

@return Text describing the vector.
```

<a id="sym-1219832"></a>

## UE::Math::TQuat::InitFromString

Source/Runtime/Core/Public/Math/Quat.h, строка 584 · prototype

```
bool UE::Math::TQuat::InitFromString(const FString & InSourceString)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219863)

Комментарий исходника

```
Initialize this TQuat from a FString. 
The string is expected to contain X=, Y=, Z=, W=, otherwise 
this TQuat will have indeterminate (invalid) values.

@param InSourceString FString containing the quaternion values.
@return true if the TQuat was initialized; false otherwise.
```

<a id="sym-1219833"></a>

## UE::Math::TQuat::DiagnosticCheckNaN

Source/Runtime/Core/Public/Math/Quat.h, строка 589 · function

```
void UE::Math::TQuat::DiagnosticCheckNaN() const
```

AST · строки 589–595

```
591 Если (ContainsNaN())
593   Вызывает logOrEnsureNanError(TEXT("Quat contains NaN: %s"), *ToString())
```

<a id="sym-1219834"></a>

## UE::Math::TQuat::DiagnosticCheckNaN

Source/Runtime/Core/Public/Math/Quat.h, строка 597 · function

```
void UE::Math::TQuat::DiagnosticCheckNaN(const TCHAR * Message) const
```

AST · строки 597–603

```
599 Если (ContainsNaN())
601   Вызывает logOrEnsureNanError(TEXT("%s: Quat contains NaN: %s"), Message, *ToString())
```

<a id="sym-1219835"></a>

## UE::Math::TQuat::FindBetween

Source/Runtime/Core/Public/Math/Quat.h, строка 614 · function

```
UE_FORCEINLINE_HINT TQuat<T> UE::Math::TQuat::FindBetween(const TVector<T> & Vector1,const TVector<T> & Vector2)
```

Возвращает результат FindBetweenVectors с аргументами Vector1, Vector2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 614–617

```
616 Возвращает FindBetweenVectors(Vector1, Vector2)
```

<a id="sym-1219836"></a>

## UE::Math::TQuat::FindBetweenNormals

Source/Runtime/Core/Public/Math/Quat.h, строка 622 · prototype

```
TQuat<T> UE::Math::TQuat::FindBetweenNormals(const TVector<T> & Normal1,const TVector<T> & Normal2)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197395)

Комментарий исходника

```
Generates the 'smallest' (geodesic) rotation between two normals (assumed to be unit length).
```

<a id="sym-1219837"></a>

## UE::Math::TQuat::FindBetweenVectors

Source/Runtime/Core/Public/Math/Quat.h, строка 627 · prototype

```
TQuat<T> UE::Math::TQuat::FindBetweenVectors(const TVector<T> & Vector1,const TVector<T> & Vector2)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197396)

Комментарий исходника

```
Generates the 'smallest' (geodesic) rotation between two vectors of arbitrary length.
```

<a id="sym-1219838"></a>

## UE::Math::TQuat::Error

Source/Runtime/Core/Public/Math/Quat.h, строка 634 · prototype

```
T UE::Math::TQuat::Error(const TQuat<T> & Q1,const TQuat<T> & Q2)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219905)

Комментарий исходника

```
Error measure (angle) between two quaternions, ranged [0..1].
Returns the hypersphere-angle between two quaternions; alignment shouldn't matter, though 
@note normalized input is expected.
```

<a id="sym-1219839"></a>

## UE::Math::TQuat::ErrorAutoNormalize

Source/Runtime/Core/Public/Math/Quat.h, строка 639 · prototype

```
T UE::Math::TQuat::ErrorAutoNormalize(const TQuat<T> & A,const TQuat<T> & B)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219906)

Комментарий исходника

```
TQuat<T>::Error with auto-normalization.
```

<a id="sym-1219840"></a>

## UE::Math::TQuat::FastLerp

Source/Runtime/Core/Public/Math/Quat.h, строка 645 · prototype

```
TQuat<T> UE::Math::TQuat::FastLerp(const TQuat<T> & A,const TQuat<T> & B,const T Alpha)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219907)

Комментарий исходника

```
Fast Linear Quaternion Interpolation.
Result is NOT normalized.
```

<a id="sym-1219841"></a>

## UE::Math::TQuat::FastBilerp

Source/Runtime/Core/Public/Math/Quat.h, строка 651 · prototype

```
TQuat<T> UE::Math::TQuat::FastBilerp(const TQuat<T> & P00,const TQuat<T> & P10,const TQuat<T> & P01,const TQuat<T> & P11,T FracX,T FracY)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219908)

Комментарий исходника

```
Bi-Linear Quaternion interpolation.
Result is NOT normalized.
```

<a id="sym-1219842"></a>

## UE::Math::TQuat::Slerp_NotNormalized

Source/Runtime/Core/Public/Math/Quat.h, строка 655 · prototype

```
TQuat<T> UE::Math::TQuat::Slerp_NotNormalized(const TQuat<T> & Quat1,const TQuat<T> & Quat2,T Slerp)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197387)

Комментарий исходника

```
Spherical interpolation. Will correct alignment. Result is NOT normalized.
```

<a id="sym-1219843"></a>

## UE::Math::TQuat::Slerp

Source/Runtime/Core/Public/Math/Quat.h, строка 658 · function

```
UE_FORCEINLINE_HINT TQuat<T> UE::Math::TQuat::Slerp(const TQuat<T> & Quat1,const TQuat<T> & Quat2,T Slerp)
```

AST · строки 658–661

```
660 Возвращает Slerp_NotNormalized(Quat1, Quat2, Slerp).GetNormalized()
```

<a id="sym-1219844"></a>

## UE::Math::TQuat::SlerpFullPath_NotNormalized

Source/Runtime/Core/Public/Math/Quat.h, строка 668 · prototype

```
TQuat<T> UE::Math::TQuat::SlerpFullPath_NotNormalized(const TQuat<T> & quat1,const TQuat<T> & quat2,T Alpha)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197388)

Комментарий исходника

```
Simpler Slerp that doesn't do any checks for 'shortest distance' etc.
We need this for the cubic interpolation stuff so that the multiple Slerps dont go in different directions.
Result is NOT normalized.
```

<a id="sym-1219845"></a>

## UE::Math::TQuat::SlerpFullPath

Source/Runtime/Core/Public/Math/Quat.h, строка 675 · function

```
UE_FORCEINLINE_HINT TQuat<T> UE::Math::TQuat::SlerpFullPath(const TQuat<T> & quat1,const TQuat<T> & quat2,T Alpha)
```

AST · строки 675–678

```
677 Возвращает SlerpFullPath_NotNormalized(quat1, quat2, Alpha).GetNormalized()
```

<a id="sym-1219846"></a>

## UE::Math::TQuat::Squad

Source/Runtime/Core/Public/Math/Quat.h, строка 684 · prototype

```
TQuat<T> UE::Math::TQuat::Squad(const TQuat<T> & quat1,const TQuat<T> & tang1,const TQuat<T> & quat2,const TQuat<T> & tang2,T Alpha)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197389)

Комментарий исходника

```
Given start and end quaternions of quat1 and quat2, and tangents at those points tang1 and tang2, calculate the point at Alpha (between 0 and 1) between them. Result is normalized.
This will correct alignment by ensuring that the shortest path is taken.
```

<a id="sym-1219847"></a>

## UE::Math::TQuat::SquadFullPath

Source/Runtime/Core/Public/Math/Quat.h, строка 690 · prototype

```
TQuat<T> UE::Math::TQuat::SquadFullPath(const TQuat<T> & quat1,const TQuat<T> & tang1,const TQuat<T> & quat2,const TQuat<T> & tang2,T Alpha)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197390)

Комментарий исходника

```
Simpler Squad that doesn't do any checks for 'shortest distance' etc.
Given start and end quaternions of quat1 and quat2, and tangents at those points tang1 and tang2, calculate the point at Alpha (between 0 and 1) between them. Result is normalized.
```

<a id="sym-1219848"></a>

## UE::Math::TQuat::CalcTangents

Source/Runtime/Core/Public/Math/Quat.h, строка 701 · prototype

```
void UE::Math::TQuat::CalcTangents(const TQuat<T> & PrevP,const TQuat<T> & P,const TQuat<T> & NextP,T Tension,TQuat<T> & OutTan)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197391)

Комментарий исходника

```
Calculate tangents between given points

@param PrevP quaternion at P-1
@param P quaternion to return the tangent
@param NextP quaternion P+1
@param Tension @todo document
@param OutTan Out control point
```

<a id="sym-1219849"></a>

## UE::Math::TQuat::ToLUFEuler

Source/Runtime/Core/Public/Math/Quat.h, строка 703 · prototype

```
TTuple<T,T,T> UE::Math::TQuat::ToLUFEuler() const
```

[Разбор связанной реализации](symbols-1220.md#sym-1219911)

<a id="sym-1219850"></a>

## UE::Math::TQuat::MakeFromLUFEuler

Source/Runtime/Core/Public/Math/Quat.h, строка 706 · prototype

```
TQuat UE::Math::TQuat::MakeFromLUFEuler(const TTuple<T,T,T> & InLUFEuler)
```

Комментарий исходника

```
Converts to euler angles (in rads) in verse conventions
```

<a id="sym-1219851"></a>

## UE::Math::TQuat::Serialize

Source/Runtime/Core/Public/Math/Quat.h, строка 710 · function

```
bool UE::Math::TQuat::Serialize(FArchive & Ar)
```

AST · строки 710–714

```
712 Операция — Ar << (TQuat<T>&)*this
713 Возвращает true
```

<a id="sym-1219852"></a>

## UE::Math::TQuat::SerializeFromMismatchedTag

Source/Runtime/Core/Public/Math/Quat.h, строка 716 · function

```
bool UE::Math::TQuat::SerializeFromMismatchedTag(FName StructTag,FArchive & Ar)
```

AST · строки 716–726

```
718 Если (std::is_same_v<T, float>)
720   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Quat, Quat4f, Quat4d)
722 Иначе
724   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Quat, Quat4d, Quat4f)
```

<a id="sym-1219853"></a>

## UE::Math::TQuat::TQuat

Source/Runtime/Core/Public/Math/Quat.h, строка 730 · function

```
UE::Math::TQuat::TQuat(const TQuat<FArg> & From)
```

AST · строки 730–733

```
731 Инициализирует — : TQuat<T>((T)From.X, (T)From.Y, (T)From.Z, (T)From.W)
732 Пустое тело функции.
```

<a id="sym-1219854"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Quat.h, строка 743 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TQuat<float> & F)
```

Границы Ctags · строки 743–746

```
745 Возвращает Ar << F.X << F.Y << F.Z << F.W
```

<a id="sym-1219855"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Quat.h, строка 748 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TQuat<double> & F)
```

Границы Ctags · строки 748–766

```
750 Если (Ar.UEVer() >= EUnrealEngineObjectUE5Version::LARGE_WORLD_COORDINATES)
752   Возвращает Ar << F.X << F.Y << F.Z << F.W
754 Иначе
756   Вызывает checkf(Ar.IsLoading(), TEXT("float -> double conversion applied outside of load!"))
758   Объявляет — float X, Y, Z, W;
759   Операция — Ar << X << Y << Z << W
760   Если (Ar.IsLoading())
762     Записывает в F значение TQuat<double>(X, Y, Z, W)
765 Возвращает Ar
```

<a id="sym-1219856"></a>

## UE::Math::TQuat::TQuat

Source/Runtime/Core/Public/Math/Quat.h, строка 775 · function

```
UE::Math::TQuat::TQuat(const UE::Math::TMatrix<T> & M)
```

AST · строки 775–847

```
780 Если (M.GetScaledAxis(EAxis::X).IsNearlyZero() || M.GetScaledAxis(EAxis::Y).IsNearlyZero() || M.GetScaledAxis(EAxis::Z).IsNearlyZero())
782   Записывает в *this значение TQuat<T>::Identity
783   Завершает вызов без значения
786 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
789   Если (!ensure((FMath::Abs(1.f - M.GetScaledAxis(EAxis::X).SizeSquared()) <= UE_KINDA_SMALL_NUMBER) && (FMath::Abs(1.f - M.GetScaledAxis(EAxis::Y).SizeSquared()) <= UE_KINDA_SMALL_NUMBER) && (FMath::Abs(1.f - M.GetScaledAxis(EAxis::Z).SizeSquared()) <= UE_KINDA_SMALL_NUMBER)))
791     Записывает в *this значение TQuat<T>::Identity
792     Завершает вызов без значения
797 Объявляет — T s;
800 Объявляет — const T tr = M.M[0][0] + M.M[1][1] + M.M[2][2];
802 Если (tr > 0.0f)
804   Объявляет — T InvS = FMath::InvSqrt(tr + T(1.f));
805   Записывает в this->W значение T(T(0.5f) * (T(1.f) / InvS))
806   Записывает в s значение T(0.5f) * InvS
808   Записывает в this->X значение ((M.M[1][2] - M.M[2][1]) * s)
809   Записывает в this->Y значение ((M.M[2][0] - M.M[0][2]) * s)
810   Записывает в this->Z значение ((M.M[0][1] - M.M[1][0]) * s)
812 Иначе
815   Объявляет — int32 i = 0;
817   Если (M.M[1][1] > M.M[0][0])
818     Записывает в i значение 1
820   Если (M.M[2][2] > M.M[i][i])
821     Записывает в i значение 2
823   Объявляет — static constexpr int32 nxt[3] = { 1, 2, 0 };
824   Объявляет — const int32 j = nxt[i];
825   Объявляет — const int32 k = nxt[j];
827   Записывает в s значение M.M[i][i] - M.M[j][j] - M.M[k][k] + T(1.0f)
829   Объявляет — T InvS = FMath::InvSqrt(s);
831   Объявляет — T qt[4];
832   Записывает в qt[i] значение T(0.5f) * (T(1.f) / InvS)
834   Записывает в s значение T(0.5f) * InvS
836   Записывает в qt[3] значение (M.M[j][k] - M.M[k][j]) * s
837   Записывает в qt[j] значение (M.M[i][j] + M.M[j][i]) * s
838   Записывает в qt[k] значение (M.M[i][k] + M.M[k][i]) * s
840   Записывает в this->X значение qt[0]
841   Записывает в this->Y значение qt[1]
842   Записывает в this->Z значение qt[2]
843   Записывает в this->W значение qt[3]
845   Вызывает DiagnosticCheckNaN()
```

<a id="sym-1219857"></a>

## UE::Math::TQuat::TQuat

Source/Runtime/Core/Public/Math/Quat.h, строка 851 · function

```
UE::Math::TQuat::TQuat(const TRotator<T> & R)
```

AST · строки 851–855

```
853 Записывает в *this значение R.Quaternion()
854 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1219858"></a>

## UE::Math::TQuat::operator *

Source/Runtime/Core/Public/Math/Quat.h, строка 858 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TQuat::operator *(const TVector<T> & V) const
```

Возвращает результат RotateVector с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 858–861

```
860 Возвращает RotateVector(V)
```

<a id="sym-1219859"></a>

## UE::Math::TQuat::TQuat

Source/Runtime/Core/Public/Math/Quat.h, строка 867 · function

```
UE_FORCEINLINE_HINT UE::Math::TQuat::TQuat(EForceInit ZeroOrNot)
```

Границы Ctags · строки 867–869

```
869 Пустое тело функции.
```

<a id="sym-1219860"></a>

## UE::Math::TQuat::TQuat

Source/Runtime/Core/Public/Math/Quat.h, строка 872 · function

```
UE::Math::TQuat::TQuat(T InX,T InY,T InZ,T InW)
```

AST · строки 872–880

```
873 Инициализирует — : X(InX) , Y(InY) , Z(InZ) , W(InW)
878 Операция — static_assert(TIsFloatingPoint<T>::Value);
879 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1219861"></a>

## UE::Math::TQuat::TQuat

Source/Runtime/Core/Public/Math/Quat.h, строка 883 · function

```
UE::Math::TQuat::TQuat(QuatVectorRegister V)
```

AST · строки 883–887

```
885 Вызывает VectorStoreAligned(V, this)
886 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1219862"></a>

## UE::Math::TQuat::ToString

Source/Runtime/Core/Public/Math/Quat.h, строка 891 · function

```
UE_FORCEINLINE_HINT FString UE::Math::TQuat::ToString() const
```

AST · строки 891–894

```
893 Возвращает FString::Printf(TEXT("X=%.9f Y=%.9f Z=%.9f W=%.9f"), X, Y, Z, W)
```

<a id="sym-1219863"></a>

## UE::Math::TQuat::InitFromString

Source/Runtime/Core/Public/Math/Quat.h, строка 897 · function

```
bool UE::Math::TQuat::InitFromString(const FString & InSourceString)
```

AST · строки 897–909

```
899 Записывает в X значение Y = Z = 0.f
900 Записывает в W значение 1.f
902 Объявляет — const bool bSuccess = FParse::Value(*InSourceString, TEXT("X="), X) && FParse::Value(*InSourceString, TEXT("Y="), Y) && FParse::Value(*InSourceString, TEXT("Z="), Z) && FParse::Value(*InSourceString, TEXT("W="), W);
907 Вызывает DiagnosticCheckNaN()
908 Возвращает bSuccess
```

<a id="sym-1219864"></a>

## UE::Math::TQuat::TQuat

Source/Runtime/Core/Public/Math/Quat.h, строка 912 · function

```
UE::Math::TQuat::TQuat(TVector<T> Axis,T AngleRad)
```

AST · строки 912–924

```
914 Объявляет — const T half_a = 0.5f * AngleRad;
915 Объявляет — T s, c;
916 Вызывает FMath::SinCos(&s, &c, half_a)
918 Записывает в X значение s * Axis.X
919 Записывает в Y значение s * Axis.Y
920 Записывает в Z значение s * Axis.Z
921 Записывает в W значение c
923 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1219865"></a>

## UE::Math::TQuat::operator +

Source/Runtime/Core/Public/Math/Quat.h, строка 928 · function

```
TQuat<T> UE::Math::TQuat::operator +(const TQuat<T> & Q) const
```

AST · строки 928–937

```
930 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
931   Объявляет — QuatVectorRegister A = VectorLoadAligned(this);
932   Объявляет — QuatVectorRegister B = VectorLoadAligned(&Q);
933   Возвращает TQuat(VectorAdd(A, B))
934   Ветка препроцессора — #else
935     Возвращает TQuat(X + Q.X, Y + Q.Y, Z + Q.Z, W + Q.W)
```

<a id="sym-1219866"></a>

## UE::Math::TQuat::operator +=

Source/Runtime/Core/Public/Math/Quat.h, строка 941 · function

```
TQuat<T> UE::Math::TQuat::operator +=(const TQuat<T> & Q)
```

AST · строки 941–957

```
943 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
944   Объявляет — QuatVectorRegister A = VectorLoadAligned(this);
945   Объявляет — QuatVectorRegister B = VectorLoadAligned(&Q);
946   Вызывает VectorStoreAligned(VectorAdd(A, B), this)
947   Ветка препроцессора — #else
948     Обновляет this->X операцией += с Q.X
949     Обновляет this->Y операцией += с Q.Y
950     Обновляет this->Z операцией += с Q.Z
951     Обновляет this->W операцией += с Q.W
954 Вызывает DiagnosticCheckNaN()
956 Возвращает *this
```

<a id="sym-1219867"></a>

## UE::Math::TQuat::operator -

Source/Runtime/Core/Public/Math/Quat.h, строка 961 · function

```
TQuat<T> UE::Math::TQuat::operator -(const TQuat<T> & Q) const
```

AST · строки 961–970

```
963 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
964   Объявляет — QuatVectorRegister A = VectorLoadAligned(this);
965   Объявляет — QuatVectorRegister B = VectorLoadAligned(&Q);
966   Возвращает TQuat(VectorSubtract(A, B))
967   Ветка препроцессора — #else
968     Возвращает TQuat(X - Q.X, Y - Q.Y, Z - Q.Z, W - Q.W)
```

<a id="sym-1219868"></a>

## UE::Math::TQuat::operator -

Source/Runtime/Core/Public/Math/Quat.h, строка 973 · function

```
TQuat<T> UE::Math::TQuat::operator -() const
```

AST · строки 973–980

```
975 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
976   Возвращает TQuat(VectorNegate(VectorLoadAligned(this)))
977   Ветка препроцессора — #else
978     Возвращает TQuat(-X, -Y, -Z, -W)
```

<a id="sym-1219869"></a>

## UE::Math::TQuat::Equals

Source/Runtime/Core/Public/Math/Quat.h, строка 983 · function

```
bool UE::Math::TQuat::Equals(const TQuat<T> & Q,T Tolerance) const
```

AST · строки 983–997

```
985 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
986   Объявляет — const QuatVectorRegister ToleranceV = VectorLoadFloat1(&Tolerance);
987   Объявляет — const QuatVectorRegister A = VectorLoadAligned(this);
988   Объявляет — const QuatVectorRegister B = VectorLoadAligned(&Q);
990   Объявляет — const QuatVectorRegister RotationSub = VectorAbs(VectorSubtract(A, B));
991   Объявляет — const QuatVectorRegister RotationAdd = VectorAbs(VectorAdd(A, B));
992   Возвращает !VectorAnyGreaterThan(RotationSub, ToleranceV) || !VectorAnyGreaterThan(RotationAdd, ToleranceV)
993   Ветка препроцессора — #else
994     Возвращает (FMath::Abs(X - Q.X) <= Tolerance && FMath::Abs(Y - Q.Y) <= Tolerance && FMath::Abs(Z - Q.Z) <= Tolerance && FMath::Abs(W - Q.W) <= Tolerance) || (FMath::Abs(X + Q.X) <= Tolerance && FMath::Abs(Y + Q.Y) <= Tolerance && FMath::Abs(Z + Q.Z) <= Tolerance && FMath::Abs(W + Q.W) <= Tolerance)
```

<a id="sym-1219870"></a>

## UE::Math::TQuat::IsIdentity

Source/Runtime/Core/Public/Math/Quat.h, строка 1000 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TQuat::IsIdentity(T Tolerance) const
```

Возвращает результат Equals с аргументами TQuat<T>::Identity, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1000–1003

```
1002 Возвращает Equals(TQuat<T>::Identity, Tolerance)
```

<a id="sym-1219871"></a>

## UE::Math::TQuat::operator -=

Source/Runtime/Core/Public/Math/Quat.h, строка 1006 · function

```
TQuat<T> UE::Math::TQuat::operator -=(const TQuat<T> & Q)
```

AST · строки 1006–1022

```
1008 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
1009   Объявляет — QuatVectorRegister A = VectorLoadAligned(this);
1010   Объявляет — QuatVectorRegister B = VectorLoadAligned(&Q);
1011   Вызывает VectorStoreAligned(VectorSubtract(A, B), this)
1012   Ветка препроцессора — #else
1013     Обновляет this->X операцией -= с Q.X
1014     Обновляет this->Y операцией -= с Q.Y
1015     Обновляет this->Z операцией -= с Q.Z
1016     Обновляет this->W операцией -= с Q.W
1019 Вызывает DiagnosticCheckNaN()
1021 Возвращает *this
```

<a id="sym-1219872"></a>

## UE::Math::TQuat::operator *

Source/Runtime/Core/Public/Math/Quat.h, строка 1026 · function

```
TQuat<T> UE::Math::TQuat::operator *(const TQuat<T> & Q) const
```

AST · строки 1026–1034

```
1028 Объявляет — TQuat<T> Result;
1029 Вызывает VectorQuaternionMultiply(&Result, this, &Q)
1031 Вызывает Result.DiagnosticCheckNaN()
1033 Возвращает Result
```

<a id="sym-1219873"></a>

## UE::Math::TQuat::operator *=

Source/Runtime/Core/Public/Math/Quat.h, строка 1038 · function

```
TQuat<T> UE::Math::TQuat::operator *=(const TQuat<T> & Q)
```

AST · строки 1038–1048

```
1040 Объявляет — QuatVectorRegister A = VectorLoadAligned(this);
1041 Объявляет — QuatVectorRegister B = VectorLoadAligned(&Q);
1042 Объявляет — QuatVectorRegister Result = VectorQuaternionMultiply2(A, B);
1043 Вызывает VectorStoreAligned(Result, this)
1045 Вызывает DiagnosticCheckNaN()
1047 Возвращает *this
```

<a id="sym-1219874"></a>

## UE::Math::operator *

Source/Runtime/Core/Public/Math/Quat.h, строка 1053 · function

```
UE_FORCEINLINE_HINT TQuat<T> UE::Math::operator *(const float Scale,const TQuat<T> & Q)
```

AST с фрагментами · строки 1053–1056

```
1055 Возвращает Q.operator*(Scale)
```

<a id="sym-1219875"></a>

## UE::Math::operator *

Source/Runtime/Core/Public/Math/Quat.h, строка 1060 · function

```
UE_FORCEINLINE_HINT TQuat<T> UE::Math::operator *(const double Scale,const TQuat<T> & Q)
```

AST с фрагментами · строки 1060–1063

```
1062 Возвращает Q.operator*(Scale)
```

<a id="sym-1219876"></a>

## UE::Math::TQuat::Identical

Source/Runtime/Core/Public/Math/Quat.h, строка 1066 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TQuat::Identical(const TQuat * Q,const uint32 PortFlags) const
```

AST · строки 1066–1069

```
1068 Возвращает X == Q->X && Y == Q->Y && Z == Q->Z && W == Q->W
```

<a id="sym-1219877"></a>

## UE::Math::TQuat::operator ==

Source/Runtime/Core/Public/Math/Quat.h, строка 1072 · function

```
bool UE::Math::TQuat::operator ==(const TQuat<T> & Q) const
```

AST · строки 1072–1081

```
1074 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
1075   Объявляет — const QuatVectorRegister A = VectorLoadAligned(this);
1076   Объявляет — const QuatVectorRegister B = VectorLoadAligned(&Q);
1077   Возвращает VectorMaskBits(VectorCompareEQ(A, B)) == 0x0F
1078   Ветка препроцессора — #else
1079     Возвращает X == Q.X && Y == Q.Y && Z == Q.Z && W == Q.W
```

<a id="sym-1219878"></a>

## UE::Math::TQuat::operator !=

Source/Runtime/Core/Public/Math/Quat.h, строка 1085 · function

```
bool UE::Math::TQuat::operator !=(const TQuat<T> & Q) const
```

AST · строки 1085–1094

```
1087 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
1088   Объявляет — const QuatVectorRegister A = VectorLoadAligned(this);
1089   Объявляет — const QuatVectorRegister B = VectorLoadAligned(&Q);
1090   Возвращает VectorMaskBits(VectorCompareNE(A, B)) != 0x00
1091   Ветка препроцессора — #else
1092     Возвращает X != Q.X || Y != Q.Y || Z != Q.Z || W != Q.W
```

<a id="sym-1219879"></a>

## UE::Math::TQuat::operator |

Source/Runtime/Core/Public/Math/Quat.h, строка 1098 · function

```
UE_FORCEINLINE_HINT T UE::Math::TQuat::operator |(const TQuat<T> & Q) const
```

AST · строки 1098–1101

```
1100 Возвращает X * Q.X + Y * Q.Y + Z * Q.Z + W * Q.W
```

<a id="sym-1219880"></a>

## UE::Math::TQuat::Normalize

Source/Runtime/Core/Public/Math/Quat.h, строка 1105 · function

```
void UE::Math::TQuat::Normalize(T Tolerance)
```

AST · строки 1105–1134

```
1107 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
1108   Объявляет — const QuatVectorRegister Vector = VectorLoadAligned(this);
1110   Объявляет — const QuatVectorRegister SquareSum = VectorDot4(Vector, Vector);
1111   Объявляет — const QuatVectorRegister NonZeroMask = VectorCompareGE(SquareSum, VectorLoadFloat1(&Tolerance));
1112   Объявляет — const QuatVectorRegister InvLength = VectorReciprocalSqrtAccurate(SquareSum);
1113   Объявляет — const QuatVectorRegister NormalizedVector = VectorMultiply(InvLength, Vector);
1114   Объявляет — QuatVectorRegister Result = VectorSelect(NonZeroMask, NormalizedVector, GlobalVectorConstants::Float0001);
1116   Вызывает VectorStoreAligned(Result, this)
1117   Ветка препроцессора — #else
1118     Объявляет — const T SquareSum = X * X + Y * Y + Z * Z + W * W;
1120     Если (SquareSum >= Tolerance)
1122       Объявляет — const T Scale = FMath::InvSqrt(SquareSum);
1124       Обновляет X операцией *= с Scale
1125       Обновляет Y операцией *= с Scale
1126       Обновляет Z операцией *= с Scale
1127       Обновляет W операцией *= с Scale
1129     Иначе
1131       Записывает в *this значение TQuat<T>::Identity
```

<a id="sym-1219881"></a>

## UE::Math::TQuat::GetNormalized

Source/Runtime/Core/Public/Math/Quat.h, строка 1138 · function

```
TQuat<T> UE::Math::TQuat::GetNormalized(T Tolerance) const
```

AST · строки 1138–1143

```
1140 Объявляет — TQuat<T> Result(*this);
1141 Вызывает Result.Normalize(Tolerance)
1142 Возвращает Result
```

<a id="sym-1219882"></a>

## UE::Math::TQuat::IsNormalized

Source/Runtime/Core/Public/Math/Quat.h, строка 1147 · function

```
bool UE::Math::TQuat::IsNormalized() const
```

AST · строки 1147–1156

```
1149 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
1150   Объявляет — QuatVectorRegister A = VectorLoadAligned(this);
1151   Объявляет — QuatVectorRegister TestValue = VectorAbs(VectorSubtract(VectorOne(), VectorDot4(A, A)));
1152   Возвращает !VectorAnyGreaterThan(TestValue, GlobalVectorConstants::ThreshQuatNormalized)
1153   Ветка препроцессора — #else
1154     Возвращает (FMath::Abs(1.f - SizeSquared()) < UE_THRESH_QUAT_NORMALIZED)
```

<a id="sym-1219883"></a>

## UE::Math::TQuat::Size

Source/Runtime/Core/Public/Math/Quat.h, строка 1160 · function

```
UE_FORCEINLINE_HINT T UE::Math::TQuat::Size() const
```

Возвращает результат FMath::Sqrt с аргументами X * X + Y * Y + Z * Z + W * W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1160–1163

```
1162 Возвращает FMath::Sqrt(X * X + Y * Y + Z * Z + W * W)
```

<a id="sym-1219884"></a>

## UE::Math::TQuat::SizeSquared

Source/Runtime/Core/Public/Math/Quat.h, строка 1166 · function

```
UE_FORCEINLINE_HINT T UE::Math::TQuat::SizeSquared() const
```

AST · строки 1166–1169

```
1168 Возвращает (X * X + Y * Y + Z * Z + W * W)
```

<a id="sym-1219885"></a>

## UE::Math::TQuat::GetAngle

Source/Runtime/Core/Public/Math/Quat.h, строка 1172 · function

```
UE_FORCEINLINE_HINT T UE::Math::TQuat::GetAngle() const
```

AST · строки 1172–1175

```
1174 Возвращает T(2.0) * FMath::Acos(W)
```

<a id="sym-1219886"></a>

## UE::Math::TQuat::ToAxisAndAngle

Source/Runtime/Core/Public/Math/Quat.h, строка 1179 · function

```
void UE::Math::TQuat::ToAxisAndAngle(TVector<T> & Axis,float & Angle) const
```

AST · строки 1179–1183

```
1181 Записывает в Angle значение (float)GetAngle()
1182 Записывает в Axis значение GetRotationAxis()
```

<a id="sym-1219887"></a>

## UE::Math::TQuat::ToAxisAndAngle

Source/Runtime/Core/Public/Math/Quat.h, строка 1186 · function

```
void UE::Math::TQuat::ToAxisAndAngle(TVector<T> & Axis,double & Angle) const
```

AST · строки 1186–1190

```
1188 Записывает в Angle значение (double)GetAngle()
1189 Записывает в Axis значение GetRotationAxis()
```

<a id="sym-1219888"></a>

## UE::Math::TQuat::ToRotationVector

Source/Runtime/Core/Public/Math/Quat.h, строка 1193 · function

```
TVector<T> UE::Math::TQuat::ToRotationVector() const
```

AST · строки 1193–1198

```
1195 Вызывает checkSlow(IsNormalized())
1196 Объявляет — TQuat<T> RotQ = Log();
1197 Возвращает TVector<T>(RotQ.X * 2.0f, RotQ.Y * 2.0f, RotQ.Z * 2.0f)
```

<a id="sym-1219889"></a>

## UE::Math::TQuat::MakeFromRotationVector

Source/Runtime/Core/Public/Math/Quat.h, строка 1201 · function

```
TQuat<T> UE::Math::TQuat::MakeFromRotationVector(const TVector<T> & RotationVector)
```

AST · строки 1201–1205

```
1203 Объявляет — TQuat<T> RotQ(RotationVector.X * 0.5f, RotationVector.Y * 0.5f, RotationVector.Z * 0.5f, 0.0f);
1204 Возвращает RotQ.Exp()
```

<a id="sym-1219890"></a>

## UE::Math::TQuat::GetRotationAxis

Source/Runtime/Core/Public/Math/Quat.h, строка 1208 · function

```
TVector<T> UE::Math::TQuat::GetRotationAxis() const
```

AST · строки 1208–1225

```
1210 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
1211   Объявляет — TVector<T> V;
1212   Объявляет — QuatVectorRegister A = VectorLoadAligned(this);
1213   Объявляет — QuatVectorRegister R = VectorNormalizeSafe(VectorSet_W0(A), GlobalVectorConstants::Float1000);
1214   Вызывает VectorStoreFloat3(R, &V)
1215   Возвращает V
1216   Ветка препроцессора — #else
1217     Объявляет — const T SquareSum = X * X + Y * Y + Z * Z;
1218     Если (SquareSum < UE_SMALL_NUMBER)
1220       Возвращает TVector<T>::XAxisVector
1222     Объявляет — const T Scale = FMath::InvSqrt(SquareSum);
1223     Возвращает TVector<T>(X * Scale, Y * Scale, Z * Scale)
```

<a id="sym-1219891"></a>

## UE::Math::TQuat::AngularDistance

Source/Runtime/Core/Public/Math/Quat.h, строка 1228 · function

```
T UE::Math::TQuat::AngularDistance(const TQuat<T> & Q) const
```

AST · строки 1228–1232

```
1230 Объявляет — T InnerProd = X*Q.X + Y*Q.Y + Z*Q.Z + W*Q.W;
1231 Возвращает FMath::Acos((2 * InnerProd * InnerProd) - 1.f)
```

<a id="sym-1219892"></a>

## UE::Math::TQuat::RotateVector

Source/Runtime/Core/Public/Math/Quat.h, строка 1236 · function

```
TVector<T> UE::Math::TQuat::RotateVector(TVector<T> V) const
```

AST · строки 1236–1249

```
1245 Объявляет — const TVector<T> Q(X, Y, Z);
1246 Объявляет — const TVector<T> TT = 2.f * TVector<T>::CrossProduct(Q, V);
1247 Объявляет — const TVector<T> Result = V + (W * TT) + TVector<T>::CrossProduct(Q, TT);
1248 Возвращает Result
```

<a id="sym-1219893"></a>

## UE::Math::TQuat::UnrotateVector

Source/Runtime/Core/Public/Math/Quat.h, строка 1252 · function

```
TVector<T> UE::Math::TQuat::UnrotateVector(TVector<T> V) const
```

AST · строки 1252–1258

```
1254 Объявляет — const TVector<T> Q(-X, -Y, -Z);
1255 Объявляет — const TVector<T> TT = 2.f * TVector<T>::CrossProduct(Q, V);
1256 Объявляет — const TVector<T> Result = V + (W * TT) + TVector<T>::CrossProduct(Q, TT);
1257 Возвращает Result
```

<a id="sym-1219894"></a>

## UE::Math::TQuat::Inverse

Source/Runtime/Core/Public/Math/Quat.h, строка 1262 · function

```
TQuat<T> UE::Math::TQuat::Inverse() const
```

AST · строки 1262–1271

```
1264 Вызывает checkSlow(IsNormalized())
1266 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
1267   Возвращает TQuat(VectorQuaternionInverse(VectorLoadAligned(this)))
1268   Ветка препроцессора — #else
1269     Возвращает TQuat(-X, -Y, -Z, W)
```

<a id="sym-1219895"></a>

## UE::Math::TQuat::EnforceShortestArcWith

Source/Runtime/Core/Public/Math/Quat.h, строка 1274 · function

```
void UE::Math::TQuat::EnforceShortestArcWith(const TQuat<T> & OtherQuat)
```

AST · строки 1274–1283

```
1276 Объявляет — const T DotResult = (OtherQuat | *this);
1277 Объявляет — const T Bias = FMath::FloatSelect(DotResult, T(1.0f), T(-1.0f));
1279 Обновляет X операцией *= с Bias
1280 Обновляет Y операцией *= с Bias
1281 Обновляет Z операцией *= с Bias
1282 Обновляет W операцией *= с Bias
```

<a id="sym-1219896"></a>

## UE::Math::TQuat::GetShortestArcWith

Source/Runtime/Core/Public/Math/Quat.h, строка 1286 · function

```
TQuat<T> UE::Math::TQuat::GetShortestArcWith(const TQuat<T> & OtherQuat) const
```

AST · строки 1286–1291

```
1288 Объявляет — TQuat<T> Result(*this);
1289 Вызывает Result.EnforceShortestArcWith(OtherQuat)
1290 Возвращает Result
```

<a id="sym-1219897"></a>

## UE::Math::TQuat::GetAxisX

Source/Runtime/Core/Public/Math/Quat.h, строка 1294 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TQuat::GetAxisX() const
```

AST · строки 1294–1297

```
1296 Возвращает RotateVector(TVector<T>(1.f, 0.f, 0.f))
```

<a id="sym-1219898"></a>

## UE::Math::TQuat::GetAxisY

Source/Runtime/Core/Public/Math/Quat.h, строка 1301 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TQuat::GetAxisY() const
```

AST · строки 1301–1304

```
1303 Возвращает RotateVector(TVector<T>(0.f, 1.f, 0.f))
```

<a id="sym-1219899"></a>

## UE::Math::TQuat::GetAxisZ

Source/Runtime/Core/Public/Math/Quat.h, строка 1308 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TQuat::GetAxisZ() const
```

AST · строки 1308–1311

```
1310 Возвращает RotateVector(TVector<T>(0.f, 0.f, 1.f))
```

<a id="sym-1219900"></a>

## UE::Math::TQuat::GetForwardVector

Source/Runtime/Core/Public/Math/Quat.h, строка 1315 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TQuat::GetForwardVector() const
```

Возвращает результат GetAxisX без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1315–1318

```
1317 Возвращает GetAxisX()
```

<a id="sym-1219901"></a>

## UE::Math::TQuat::GetRightVector

Source/Runtime/Core/Public/Math/Quat.h, строка 1321 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TQuat::GetRightVector() const
```

Возвращает результат GetAxisY без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1321–1324

```
1323 Возвращает GetAxisY()
```

<a id="sym-1219902"></a>

## UE::Math::TQuat::GetUpVector

Source/Runtime/Core/Public/Math/Quat.h, строка 1327 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TQuat::GetUpVector() const
```

Возвращает результат GetAxisZ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1327–1330

```
1329 Возвращает GetAxisZ()
```

<a id="sym-1219903"></a>

## UE::Math::TQuat::Vector

Source/Runtime/Core/Public/Math/Quat.h, строка 1333 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TQuat::Vector() const
```

Возвращает результат GetAxisX без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1333–1336

```
1335 Возвращает GetAxisX()
```

<a id="sym-1219904"></a>

## UE::Math::TQuat::ToMatrix

Source/Runtime/Core/Public/Math/Quat.h, строка 1339 · function

```
TMatrix<T> UE::Math::TQuat::ToMatrix() const
```

AST · строки 1339–1344

```
1341 Объявляет — TMatrix<T> R;
1342 Вызывает ToMatrix(R)
1343 Возвращает R
```

<a id="sym-1219905"></a>

## UE::Math::TQuat::Error

Source/Runtime/Core/Public/Math/Quat.h, строка 1347 · function

```
T UE::Math::TQuat::Error(const TQuat<T> & Q1,const TQuat<T> & Q2)
```

AST · строки 1347–1351

```
1349 Объявляет — const T cosom = FMath::Abs(Q1.X * Q2.X + Q1.Y * Q2.Y + Q1.Z * Q2.Z + Q1.W * Q2.W);
1350 Возвращает (FMath::Abs(cosom) < 0.9999999f) ? FMath::Acos(cosom)*(1.f / UE_PI) : 0.0f
```

<a id="sym-1219906"></a>

## UE::Math::TQuat::ErrorAutoNormalize

Source/Runtime/Core/Public/Math/Quat.h, строка 1355 · function

```
T UE::Math::TQuat::ErrorAutoNormalize(const TQuat<T> & A,const TQuat<T> & B)
```

AST · строки 1355–1364

```
1357 Объявляет — TQuat<T> Q1 = A;
1358 Вызывает Q1.Normalize()
1360 Объявляет — TQuat<T> Q2 = B;
1361 Вызывает Q2.Normalize()
1363 Возвращает TQuat<T>::Error(Q1, Q2)
```

<a id="sym-1219907"></a>

## UE::Math::TQuat::FastLerp

Source/Runtime/Core/Public/Math/Quat.h, строка 1371 · function

```
TQuat<T> UE::Math::TQuat::FastLerp(const TQuat<T> & A,const TQuat<T> & B,const T Alpha)
```

AST · строки 1371–1377

```
1374 Объявляет — const T DotResult = (A | B);
1375 Объявляет — const T Bias = FMath::FloatSelect(DotResult, T(1.0f), T(-1.0f));
1376 Возвращает (B * Alpha) + (A * (Bias * (1.f - Alpha)))
```

<a id="sym-1219908"></a>

## UE::Math::TQuat::FastBilerp

Source/Runtime/Core/Public/Math/Quat.h, строка 1381 · function

```
TQuat<T> UE::Math::TQuat::FastBilerp(const TQuat<T> & P00,const TQuat<T> & P10,const TQuat<T> & P01,const TQuat<T> & P11,T FracX,T FracY)
```

AST · строки 1381–1388

```
1383 Возвращает TQuat<T>::FastLerp( TQuat<T>::FastLerp(P00,P10,FracX), TQuat<T>::FastLerp(P01,P11,FracX), FracY )
```

<a id="sym-1219909"></a>

## UE::Math::TQuat::ContainsNaN

Source/Runtime/Core/Public/Math/Quat.h, строка 1392 · function

```
bool UE::Math::TQuat::ContainsNaN() const
```

AST · строки 1392–1399

```
1394 Возвращает (!FMath::IsFinite(X) || !FMath::IsFinite(Y) || !FMath::IsFinite(Z) || !FMath::IsFinite(W) )
```

<a id="sym-1219910"></a>

## UE::Math::GetTypeHash

Source/Runtime/Core/Public/Math/Quat.h, строка 1408 · function

```
uint32 UE::Math::GetTypeHash(const TQuat<T> & Quat)
```

AST · строки 1408–1413

```
1411 Операция — static_assert(sizeof(TQuat<T>) == sizeof(T[4]), "Unexpected padding in TQuat");
1412 Возвращает FCrc::MemCrc_DEPRECATED(&Quat, sizeof(Quat))
```

<a id="sym-1219911"></a>

## UE::Math::TQuat::ToLUFEuler

Source/Runtime/Core/Public/Math/Quat.h, строка 1416 · function

```
TTuple<T,T,T> UE::Math::TQuat::ToLUFEuler() const
```

AST · строки 1416–1434

```
1418 Объявляет — auto ThreeAxisRot = [](T R11, T R12, T R21, T R31, T R32, T Euler[]) { Euler[0] = FMath::Atan2(R31, R32); Euler[1] = FMath::Asin(R21); Euler[2] = FMath::Atan2(R11, R12); };
1425 Объявляет — T Euler[3];
1426 Вызывает ThreeAxisRot(2*(Y*Z + W*X), W*W - X*X + Y*Y - Z*Z, -2*(X*Y - W*Z), 2*(X*Z + W*Y), W*W + X*X - Y*Y - Z*Z, Euler)
1433 Возвращает {Euler[0], -Euler[1], -Euler[2]}
```

<a id="sym-1219912"></a>

## UE::Math::TQuat::ToLUFEuler::__anonfd9277a80102

Source/Runtime/Core/Public/Math/Quat.h, строка 1419 · function

```
UE::Math::TQuat::ToLUFEuler::__anonfd9277a80102(T R11, T R12, T R21, T R31, T R32, T Euler[])
```

Лямбда AST · строки 1419–1423

```
1418 Захват лямбды — []
1420 Записывает в Euler[0] значение FMath::Atan2(R31, R32)
1421 Записывает в Euler[1] значение FMath::Asin(R21)
1422 Записывает в Euler[2] значение FMath::Atan2(R11, R12)
```

<a id="sym-1219913"></a>

## UE::Math::TQuat::MakeFromLUFEuler

Source/Runtime/Core/Public/Math/Quat.h, строка 1437 · function

```
TQuat<T> UE::Math::TQuat::MakeFromLUFEuler(const TTuple<T,T,T> & InLUFEuler)
```

AST · строки 1437–1448

```
1439 Объявляет — const T LeftAxisAngle = InLUFEuler.template Get<0>();
1440 Объявляет — const T UpAxisAngle = InLUFEuler.template Get<1>();
1441 Объявляет — const T ForwardAxisAngle = InLUFEuler.template Get<2>();
1444 Объявляет — TQuat LeftRotation(TVector<T>::LeftVector, -LeftAxisAngle);
1445 Объявляет — TQuat UpRotation(TVector<T>::UpVector, -UpAxisAngle);
1446 Объявляет — TQuat ForwardRotation(TVector<T>::ForwardVector, -ForwardAxisAngle);
1447 Возвращает ForwardRotation * UpRotation * LeftRotation
```

<a id="sym-1219914"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Math/Quat.h, строка 1461 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FQuat4f)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1219915"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Math/Quat.h, строка 1462 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FQuat4d)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1219916"></a>

## FQuat4f::Rotator

Source/Runtime/Core/Public/Math/Quat.h, строка 1465 · prototype

```
FRotator3f FQuat4f::Rotator() const
```

Комментарий исходника

```
Forward declare all explicit specializations (in UnrealMath.cpp)
```

<a id="sym-1219917"></a>

## FQuat4d::Rotator

Source/Runtime/Core/Public/Math/Quat.h, строка 1466 · prototype

```
FRotator3d FQuat4d::Rotator() const
```

Комментарий исходника

```
Forward declare all explicit specializations (in UnrealMath.cpp)
```

<a id="sym-1219918"></a>

## TCustomLerp::Lerp

Source/Runtime/Core/Public/Math/Quat.h, строка 1480 · function

```
UE_FORCEINLINE_HINT QuatType TCustomLerp::Lerp(const QuatType & A,const QuatType & B,const U & Alpha)
```

AST · строки 1480–1483

```
1482 Возвращает QuatType::Slerp(A, B, (T)Alpha)
```

<a id="sym-1219919"></a>

## TCustomLerp::BiLerp

Source/Runtime/Core/Public/Math/Quat.h, строка 1486 · function

```
QuatType TCustomLerp::BiLerp(const QuatType & P00,const QuatType & P10,const QuatType & P01,const QuatType & P11,const U & FracX,const U & FracY)
```

AST · строки 1486–1497

```
1488 Объявляет — QuatType Result;
1490 Записывает в Result значение Lerp( QuatType::Slerp_NotNormalized(P00, P10, (T)FracX), QuatType::Slerp_NotNormalized(P01, P11, (T)FracX), (T)FracY )
1496 Возвращает Result
```

<a id="sym-1219920"></a>

## TCustomLerp::CubicInterp

Source/Runtime/Core/Public/Math/Quat.h, строка 1500 · function

```
UE_FORCEINLINE_HINT QuatType TCustomLerp::CubicInterp(const QuatType & P0,const QuatType & T0,const QuatType & P1,const QuatType & T1,const U & A)
```

AST · строки 1500–1503

```
1502 Возвращает QuatType::Squad(P0, T0, P1, T1, (T)A)
```

<a id="sym-1219921"></a>

## UE::Math::TQuatRotationTranslationMatrix::TQuatRotationTranslationMatrix

Source/Runtime/Core/Public/Math/QuatRotationTranslationMatrix.h, строка 27 · prototype

```
UE::Math::TQuatRotationTranslationMatrix::TQuatRotationTranslationMatrix(const TQuat<T> & Q,const TVector<T> & Origin)
```

[Разбор связанной реализации](symbols-1220.md#sym-1219927)

Комментарий исходника

```
Constructor

@param Q rotation
@param Origin translation to apply
```

<a id="sym-1219922"></a>

## UE::Math::TQuatRotationTranslationMatrix::TQuatRotationTranslationMatrix

Source/Runtime/Core/Public/Math/QuatRotationTranslationMatrix.h, строка 31 · function

```
UE::Math::TQuatRotationTranslationMatrix::TQuatRotationTranslationMatrix(const TQuatRotationTranslationMatrix<FArg> & From)
```

AST · строки 31–34

```
32 Инициализирует — : TMatrix<T>(From)
33 Пустое тело функции.
```

<a id="sym-1219923"></a>

## UE::Math::TQuatRotationTranslationMatrix::Make

Source/Runtime/Core/Public/Math/QuatRotationTranslationMatrix.h, строка 37 · function

```
TMatrix<T> UE::Math::TQuatRotationTranslationMatrix::Make(const TQuat<T> & Q,const TVector<T> & Origin)
```

AST · строки 37–40

```
39 Возвращает TQuatRotationTranslationMatrix<T>(Q, Origin)
```

<a id="sym-1219924"></a>

## UE::Math::TQuatRotationMatrix::TQuatRotationMatrix

Source/Runtime/Core/Public/Math/QuatRotationTranslationMatrix.h, строка 56 · function

```
UE::Math::TQuatRotationMatrix::TQuatRotationMatrix(const TQuat<T> & Q)
```

AST · строки 56–59

```
57 Инициализирует — : TQuatRotationTranslationMatrix<T>(Q, TVector<T>::ZeroVector)
58 Пустое тело функции.
```

<a id="sym-1219925"></a>

## UE::Math::TQuatRotationMatrix::TQuatRotationMatrix

Source/Runtime/Core/Public/Math/QuatRotationTranslationMatrix.h, строка 63 · function

```
UE::Math::TQuatRotationMatrix::TQuatRotationMatrix(const TQuatRotationMatrix<FArg> & From)
```

AST · строки 63–66

```
64 Инициализирует — : TQuatRotationTranslationMatrix<T>(From)
65 Пустое тело функции.
```

<a id="sym-1219926"></a>

## UE::Math::TQuatRotationMatrix::Make

Source/Runtime/Core/Public/Math/QuatRotationTranslationMatrix.h, строка 69 · function

```
TMatrix<T> UE::Math::TQuatRotationMatrix::Make(const TQuat<T> & Q)
```

AST · строки 69–72

```
71 Возвращает TQuatRotationMatrix<T>(Q)
```

<a id="sym-1219927"></a>

## UE::Math::TQuatRotationTranslationMatrix::TQuatRotationTranslationMatrix

Source/Runtime/Core/Public/Math/QuatRotationTranslationMatrix.h, строка 77 · function

```
UE::Math::TQuatRotationTranslationMatrix::TQuatRotationTranslationMatrix(const TQuat<T> & Q,const TVector<T> & Origin)
```

AST · строки 77–92

```
79 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) && WITH_EDITORONLY_DATA
81   Вызывает check( Q.IsNormalized() )
83 Объявляет — const T x2 = Q.X + Q.X;
83 Объявляет — const T y2 = Q.Y + Q.Y;
83 Объявляет — const T z2 = Q.Z + Q.Z;
84 Объявляет — const T xx = Q.X * x2;
84 Объявляет — const T xy = Q.X * y2;
84 Объявляет — const T xz = Q.X * z2;
85 Объявляет — const T yy = Q.Y * y2;
85 Объявляет — const T yz = Q.Y * z2;
85 Объявляет — const T zz = Q.Z * z2;
86 Объявляет — const T wx = Q.W * x2;
86 Объявляет — const T wy = Q.W * y2;
86 Объявляет — const T wz = Q.W * z2;
88 Записывает в M[0][0] значение 1.0f - (yy + zz)
88 Записывает в M[1][0] значение xy - wz
88 Записывает в M[2][0] значение xz + wy
88 Записывает в M[3][0] значение Origin.X
89 Записывает в M[0][1] значение xy + wz
89 Записывает в M[1][1] значение 1.0f - (xx + zz)
89 Записывает в M[2][1] значение yz - wx
89 Записывает в M[3][1] значение Origin.Y
90 Записывает в M[0][2] значение xz - wy
90 Записывает в M[1][2] значение yz + wx
90 Записывает в M[2][2] значение 1.0f - (xx + yy)
90 Записывает в M[3][2] значение Origin.Z
91 Записывает в M[0][3] значение 0.0f
91 Записывает в M[1][3] значение 0.0f
91 Записывает в M[2][3] значение 0.0f
91 Записывает в M[3][3] значение 1.0f
```

<a id="sym-1219928"></a>

## FRandomStream::FRandomStream

Source/Runtime/Core/Public/Math/RandomStream.h, строка 30 · function

```
FRandomStream::FRandomStream()
```

AST · строки 30–33

```
31 Инициализирует — : InitialSeed(0) , Seed(0)
33 Пустое тело функции.
```

<a id="sym-1219929"></a>

## FRandomStream::FRandomStream

Source/Runtime/Core/Public/Math/RandomStream.h, строка 40 · function

```
FRandomStream::FRandomStream(int32 InSeed)
```

Передаёт управление Initialize с аргументами InSeed. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает Initialize(InSeed)
```

<a id="sym-1219930"></a>

## FRandomStream::FRandomStream

Source/Runtime/Core/Public/Math/RandomStream.h, строка 51 · function

```
FRandomStream::FRandomStream(FName InName)
```

Передаёт управление Initialize с аргументами InName. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Initialize(InName)
```

<a id="sym-1219931"></a>

## FRandomStream::Initialize

Source/Runtime/Core/Public/Math/RandomStream.h, строка 63 · function

```
void FRandomStream::Initialize(int32 InSeed)
```

AST · строки 63–67

```
65 Записывает в InitialSeed значение InSeed
66 Записывает в Seed значение uint32(InSeed)
```

<a id="sym-1219932"></a>

## FRandomStream::Initialize

Source/Runtime/Core/Public/Math/RandomStream.h, строка 75 · function

```
void FRandomStream::Initialize(FName InName)
```

AST · строки 75–87

```
77 Если (InName != NAME_None)
79   Записывает в InitialSeed значение GetTypeHash(InName.ToString())
81 Иначе
83   Записывает в InitialSeed значение FPlatformTime::Cycles()
86 Записывает в Seed значение uint32(InitialSeed)
```

<a id="sym-1219933"></a>

## FRandomStream::Reset

Source/Runtime/Core/Public/Math/RandomStream.h, строка 92 · function

```
void FRandomStream::Reset() const
```

AST · строки 92–95

```
94 Записывает в Seed значение uint32(InitialSeed)
```

<a id="sym-1219934"></a>

## FRandomStream::GetInitialSeed

Source/Runtime/Core/Public/Math/RandomStream.h, строка 97 · function

```
int32 FRandomStream::GetInitialSeed() const
```

AST · строки 97–100

```
99 Возвращает InitialSeed
```

<a id="sym-1219935"></a>

## FRandomStream::GenerateNewSeed

Source/Runtime/Core/Public/Math/RandomStream.h, строка 105 · function

```
void FRandomStream::GenerateNewSeed()
```

AST · строки 105–108

```
107 Вызывает Initialize(FMath::Rand())
```

<a id="sym-1219936"></a>

## FRandomStream::GetFraction

Source/Runtime/Core/Public/Math/RandomStream.h, строка 115 · function

```
float FRandomStream::GetFraction() const
```

AST · строки 115–124

```
117 Вызывает MutateSeed()
119 Объявляет — float Result;
121 Записывает в *(uint32*)&Result значение 0x3F800000U | (Seed >> 9)
123 Возвращает Result - 1.0f
```

<a id="sym-1219937"></a>

## FRandomStream::GetUnsignedInt

Source/Runtime/Core/Public/Math/RandomStream.h, строка 131 · function

```
uint32 FRandomStream::GetUnsignedInt() const
```

AST · строки 131–136

```
133 Вызывает MutateSeed()
135 Возвращает Seed
```

<a id="sym-1219938"></a>

## FRandomStream::GetUnitVector

Source/Runtime/Core/Public/Math/RandomStream.h, строка 143 · function

```
FVector FRandomStream::GetUnitVector() const
```

AST · строки 143–159

```
145 Объявляет — FVector Result;
146 Объявляет — FVector::FReal L;
148 Тело цикла — do
151   Записывает в Result.X значение GetFraction() * 2.f - 1.f
152   Записывает в Result.Y значение GetFraction() * 2.f - 1.f
153   Записывает в Result.Z значение GetFraction() * 2.f - 1.f
154   Записывает в L значение Result.SizeSquared()
148 Условие продолжения — (L > 1.f || L < UE_KINDA_SMALL_NUMBER)
158 Возвращает Result.GetUnsafeNormal()
```

<a id="sym-1219939"></a>

## FRandomStream::GetCurrentSeed

Source/Runtime/Core/Public/Math/RandomStream.h, строка 166 · function

```
int32 FRandomStream::GetCurrentSeed() const
```

Возвращает результат int32 с аргументами Seed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает int32(Seed)
```

<a id="sym-1219940"></a>

## FRandomStream::FRand

Source/Runtime/Core/Public/Math/RandomStream.h, строка 176 · function

```
UE_FORCEINLINE_HINT float FRandomStream::FRand() const
```

Возвращает результат GetFraction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает GetFraction()
```

<a id="sym-1219941"></a>

## FRandomStream::RandHelper

Source/Runtime/Core/Public/Math/RandomStream.h, строка 186 · function

```
UE_FORCEINLINE_HINT int32 FRandomStream::RandHelper(int32 A) const
```

AST · строки 186–190

```
189 Возвращает ((A > 0) ? FMath::TruncToInt(GetFraction() * float(A)) : 0)
```

<a id="sym-1219942"></a>

## FRandomStream::RandHelper64

Source/Runtime/Core/Public/Math/RandomStream.h, строка 197 · function

```
UE_FORCEINLINE_HINT int64 FRandomStream::RandHelper64(int64 A) const
```

AST · строки 197–202

```
201 Возвращает A > 0 ? FMath::Min<int64>(FMath::TruncToInt(GetFraction() * float(A)), A - 1) : 0
```

<a id="sym-1219943"></a>

## FRandomStream::RandRange

Source/Runtime/Core/Public/Math/RandomStream.h, строка 209 · function

```
int32 FRandomStream::RandRange(int32 Min,int32 Max) const
```

AST · строки 209–214

```
211 Объявляет — const int32 Range = (Max - Min) + 1;
213 Возвращает Min + RandHelper(Range)
```

<a id="sym-1219944"></a>

## FRandomStream::FRandRange

Source/Runtime/Core/Public/Math/RandomStream.h, строка 221 · function

```
UE_FORCEINLINE_HINT FVector::FReal FRandomStream::FRandRange(FVector::FReal InMin,FVector::FReal InMax) const
```

Границы Ctags · строки 221–224

```
223 Возвращает InMin + (InMax - InMin) * FRand()
```

<a id="sym-1219945"></a>

## FRandomStream::RandBool

Source/Runtime/Core/Public/Math/RandomStream.h, строка 231 · function

```
UE_FORCEINLINE_HINT bool FRandomStream::RandBool() const
```

AST · строки 231–234

```
233 Возвращает RandHelper(2) == 1
```

<a id="sym-1219946"></a>

## FRandomStream::VRand

Source/Runtime/Core/Public/Math/RandomStream.h, строка 241 · function

```
UE_FORCEINLINE_HINT FVector FRandomStream::VRand() const
```

Возвращает результат GetUnitVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает GetUnitVector()
```

<a id="sym-1219947"></a>

## FRandomStream::RandPointInBox

Source/Runtime/Core/Public/Math/RandomStream.h, строка 246 · function

```
FVector FRandomStream::RandPointInBox(const FBox & Box) const
```

AST · строки 246–251

```
248 Возвращает FVector( FRandRange(Box.Min.X, Box.Max.X), FRandRange(Box.Min.Y, Box.Max.Y), FRandRange(Box.Min.Z, Box.Max.Z) )
```

<a id="sym-1219948"></a>

## FRandomStream::VRandCone

Source/Runtime/Core/Public/Math/RandomStream.h, строка 260 · function

```
FVector FRandomStream::VRandCone(FVector const & Dir,float ConeHalfAngleRad) const
```

AST · строки 260–295

```
262 Если (ConeHalfAngleRad > 0.f)
264   Объявляет — float const RandU = FRand();
265   Объявляет — float const RandV = FRand();
269   Объявляет — float Theta = 2.f * UE_PI * RandU;
270   Объявляет — float Phi = FMath::Acos((2.f * RandV) - 1.f);
275   Записывает в Phi значение FMath::Fmod(Phi, ConeHalfAngleRad)
278   Объявляет — FMatrix const DirMat = FRotationMatrix(Dir.Rotation());
280   Объявляет — FVector const DirZ = DirMat.GetUnitAxis( EAxis::X );
281   Объявляет — FVector const DirY = DirMat.GetUnitAxis( EAxis::Y );
283   Объявляет — FVector Result = Dir.RotateAngleAxis(Phi * 180.f / UE_PI, DirY);
284   Записывает в Result значение Result.RotateAngleAxis(Theta * 180.f / UE_PI, DirZ)
287   Записывает в Result значение Result.GetSafeNormal()
289   Возвращает Result
291 Иначе
293   Возвращает Dir.GetSafeNormal()
```

<a id="sym-1219949"></a>

## FRandomStream::VRandCone

Source/Runtime/Core/Public/Math/RandomStream.h, строка 305 · function

```
FVector FRandomStream::VRandCone(FVector const & Dir,float HorizontalConeHalfAngleRad,float VerticalConeHalfAngleRad) const
```

AST · строки 305–345

```
307 Если ( (VerticalConeHalfAngleRad > 0.f) && (HorizontalConeHalfAngleRad > 0.f) )
309   Объявляет — float const RandU = FRand();
310   Объявляет — float const RandV = FRand();
314   Объявляет — float Theta = 2.f * UE_PI * RandU;
315   Объявляет — float Phi = FMath::Acos((2.f * RandV) - 1.f);
321   Объявляет — float ConeHalfAngleRad = FMath::Square(FMath::Cos(Theta) / VerticalConeHalfAngleRad) + FMath::Square(FMath::Sin(Theta) / HorizontalConeHalfAngleRad);
322   Записывает в ConeHalfAngleRad значение FMath::Sqrt(1.f / ConeHalfAngleRad)
325   Записывает в Phi значение FMath::Fmod(Phi, ConeHalfAngleRad)
328   Объявляет — FMatrix const DirMat = FRotationMatrix(Dir.Rotation());
330   Объявляет — FVector const DirZ = DirMat.GetUnitAxis( EAxis::X );
331   Объявляет — FVector const DirY = DirMat.GetUnitAxis( EAxis::Y );
333   Объявляет — FVector Result = Dir.RotateAngleAxis(Phi * 180.f / UE_PI, DirY);
334   Записывает в Result значение Result.RotateAngleAxis(Theta * 180.f / UE_PI, DirZ)
337   Записывает в Result значение Result.GetSafeNormal()
339   Возвращает Result
341 Иначе
343   Возвращает Dir.GetSafeNormal()
```

<a id="sym-1219950"></a>

## FRandomStream::ToString

Source/Runtime/Core/Public/Math/RandomStream.h, строка 352 · function

```
FString FRandomStream::ToString() const
```

AST · строки 352–355

```
354 Возвращает FString::Printf(TEXT("FRandomStream(InitialSeed=%i, Seed=%u)"), InitialSeed, Seed)
```

<a id="sym-1219951"></a>

## FRandomStream::MutateSeed

Source/Runtime/Core/Public/Math/RandomStream.h, строка 362 · function

```
void FRandomStream::MutateSeed() const
```

AST · строки 362–365

```
364 Записывает в Seed значение (Seed * 196314165U) + 907633515U
```

<a id="sym-1219952"></a>

## TRange::TRange

Source/Runtime/Core/Public/Math/Range.h, строка 59 · function

```
TRange::TRange()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1219953"></a>

## TRange::TRange

Source/Runtime/Core/Public/Math/Range.h, строка 68 · function

```
TRange::TRange(ElementValueOrConstRef A)
```

AST · строки 68–71

```
69 Инициализирует — : LowerBound(BoundsType::Inclusive(A)) , UpperBound(BoundsType::Inclusive(A))
71 Пустое тело функции.
```

<a id="sym-1219954"></a>

## TRange::TRange

Source/Runtime/Core/Public/Math/Range.h, строка 81 · function

```
TRange::TRange(ElementValueOrConstRef A,ElementValueOrConstRef B)
```

AST · строки 81–84

```
82 Инициализирует — : LowerBound(BoundsType::Inclusive(A)) , UpperBound(BoundsType::Exclusive(B))
84 Пустое тело функции.
```

<a id="sym-1219955"></a>

## TRange::TRange

Source/Runtime/Core/Public/Math/Range.h, строка 92 · function

```
TRange::TRange(const BoundsType & InLowerBound,const BoundsType & InUpperBound)
```

AST · строки 92–95

```
93 Инициализирует — : LowerBound(InLowerBound) , UpperBound(InUpperBound)
95 Пустое тело функции.
```

<a id="sym-1219956"></a>

## TRange::operator ==

Source/Runtime/Core/Public/Math/Range.h, строка 105 · function

```
bool TRange::operator ==(const TRange & Other) const
```

AST · строки 105–113

```
107 Если (IsEmpty() && Other.IsEmpty())
109   Возвращает true
112 Возвращает ((LowerBound == Other.LowerBound) && (UpperBound == Other.UpperBound))
```

<a id="sym-1219957"></a>

## TRange::operator !=

Source/Runtime/Core/Public/Math/Range.h, строка 121 · function

```
bool TRange::operator !=(const TRange & Other) const
```

AST · строки 121–129

```
123 Если (IsEmpty() && Other.IsEmpty())
125   Возвращает false
128 Возвращает ((LowerBound != Other.LowerBound) || (UpperBound != Other.UpperBound))
```

<a id="sym-1219958"></a>

## TRange::Adjoins

Source/Runtime/Core/Public/Math/Range.h, строка 143 · function

```
bool TRange::Adjoins(const TRange & Other) const
```

AST · строки 143–163

```
145 Если (IsEmpty() || Other.IsEmpty())
147   Возвращает false
150 Если (!UpperBound.IsOpen() && !Other.LowerBound.IsOpen() && UpperBound.GetValue() == Other.LowerBound.GetValue())
152   Возвращает ((UpperBound.IsInclusive() && Other.LowerBound.IsExclusive()) || (UpperBound.IsExclusive() && Other.LowerBound.IsInclusive()))
156 Если (!Other.UpperBound.IsOpen() && !LowerBound.IsOpen() && Other.UpperBound.GetValue() == LowerBound.GetValue())
158   Возвращает ((Other.UpperBound.IsInclusive() && LowerBound.IsExclusive()) || (Other.UpperBound.IsExclusive() && LowerBound.IsInclusive()))
162 Возвращает false
```

<a id="sym-1219959"></a>

## TRange::Conjoins

Source/Runtime/Core/Public/Math/Range.h, строка 175 · function

```
bool TRange::Conjoins(const TRange & X,const TRange & Y) const
```

AST · строки 175–183

```
177 Если (X.Overlaps(Y))
179   Возвращает false
182 Возвращает (Adjoins(X) && Adjoins(Y))
```

<a id="sym-1219960"></a>

## TRange::Contains

Source/Runtime/Core/Public/Math/Range.h, строка 191 · function

```
bool TRange::Contains(ElementValueOrConstRef Element) const
```

AST · строки 191–195

```
193 Возвращает ((BoundsType::MinLower(LowerBound, Element) == LowerBound) && (BoundsType::MaxUpper(UpperBound, Element) == UpperBound))
```

<a id="sym-1219961"></a>

## TRange::Contains

Source/Runtime/Core/Public/Math/Range.h, строка 203 · function

```
bool TRange::Contains(const TRange & Other) const
```

AST · строки 203–207

```
205 Возвращает ((BoundsType::MinLower(LowerBound, Other.LowerBound) == LowerBound) && (BoundsType::MaxUpper(UpperBound, Other.UpperBound) == UpperBound))
```

<a id="sym-1219962"></a>

## TRange::Contiguous

Source/Runtime/Core/Public/Math/Range.h, строка 217 · function

```
bool TRange::Contiguous(const TRange & Other) const
```

AST · строки 217–220

```
219 Возвращает (Overlaps(Other) || Adjoins(Other))
```

<a id="sym-1219963"></a>

## TRange::GetLowerBound

Source/Runtime/Core/Public/Math/Range.h, строка 228 · function

```
BoundsType TRange::GetLowerBound() const
```

AST · строки 228–231

```
230 Возвращает LowerBound
```

<a id="sym-1219964"></a>

## TRange::SetLowerBound

Source/Runtime/Core/Public/Math/Range.h, строка 239 · function

```
void TRange::SetLowerBound(const BoundsType & NewLowerBound)
```

Выполняет присваивание LowerBound из NewLowerBound. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 239–242

```
241 Записывает в LowerBound значение NewLowerBound
```

<a id="sym-1219965"></a>

## TRange::SetLowerBoundValue

Source/Runtime/Core/Public/Math/Range.h, строка 250 · function

```
void TRange::SetLowerBoundValue(ElementValueOrConstRef NewLowerBoundValue)
```

Передаёт управление LowerBound.SetValue с аргументами NewLowerBoundValue. Сам вызов записан как отдельная инструкция.

AST · строки 250–253

```
252 Вызывает LowerBound.SetValue(NewLowerBoundValue)
```

<a id="sym-1219966"></a>

## TRange::GetLowerBoundValue

Source/Runtime/Core/Public/Math/Range.h, строка 263 · function

```
ElementValueOrConstRef TRange::GetLowerBoundValue() const
```

Возвращает результат LowerBound.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает LowerBound.GetValue()
```

<a id="sym-1219967"></a>

## TRange::GetUpperBound

Source/Runtime/Core/Public/Math/Range.h, строка 274 · function

```
BoundsType TRange::GetUpperBound() const
```

AST · строки 274–277

```
276 Возвращает UpperBound
```

<a id="sym-1219968"></a>

## TRange::SetUpperBound

Source/Runtime/Core/Public/Math/Range.h, строка 285 · function

```
void TRange::SetUpperBound(const BoundsType & NewUpperBound)
```

Выполняет присваивание UpperBound из NewUpperBound. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 285–288

```
287 Записывает в UpperBound значение NewUpperBound
```

<a id="sym-1219969"></a>

## TRange::SetUpperBoundValue

Source/Runtime/Core/Public/Math/Range.h, строка 296 · function

```
void TRange::SetUpperBoundValue(ElementValueOrConstRef NewUpperBoundValue)
```

Передаёт управление UpperBound.SetValue с аргументами NewUpperBoundValue. Сам вызов записан как отдельная инструкция.

AST · строки 296–299

```
298 Вызывает UpperBound.SetValue(NewUpperBoundValue)
```

<a id="sym-1219970"></a>

## TRange::GetUpperBoundValue

Source/Runtime/Core/Public/Math/Range.h, строка 309 · function

```
ElementValueOrConstRef TRange::GetUpperBoundValue() const
```

Возвращает результат UpperBound.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает UpperBound.GetValue()
```

<a id="sym-1219971"></a>

## TRange::HasLowerBound

Source/Runtime/Core/Public/Math/Range.h, строка 320 · function

```
bool TRange::HasLowerBound() const
```

Возвращает результат LowerBound.IsClosed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает LowerBound.IsClosed()
```

<a id="sym-1219972"></a>

## TRange::HasUpperBound

Source/Runtime/Core/Public/Math/Range.h, строка 331 · function

```
bool TRange::HasUpperBound() const
```

Возвращает результат UpperBound.IsClosed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–334

```
333 Возвращает UpperBound.IsClosed()
```

<a id="sym-1219973"></a>

## TRange::IsDegenerate

Source/Runtime/Core/Public/Math/Range.h, строка 345 · function

```
bool TRange::IsDegenerate() const
```

AST · строки 345–348

```
347 Возвращает (LowerBound.IsInclusive() && (LowerBound == UpperBound))
```

<a id="sym-1219974"></a>

## TRange::IsEmpty

Source/Runtime/Core/Public/Math/Range.h, строка 361 · function

```
bool TRange::IsEmpty() const
```

AST · строки 361–374

```
363 Если (LowerBound.IsClosed() && UpperBound.IsClosed())
365   Если (LowerBound.GetValue() > UpperBound.GetValue())
367     Возвращает true
370   Возвращает ((LowerBound.GetValue() == UpperBound.GetValue()) && (LowerBound.IsExclusive() || UpperBound.IsExclusive()))
373 Возвращает false
```

<a id="sym-1219975"></a>

## TRange::Overlaps

Source/Runtime/Core/Public/Math/Range.h, строка 382 · function

```
bool TRange::Overlaps(const TRange & Other) const
```

AST · строки 382–415

```
384 Если (IsEmpty() || Other.IsEmpty())
386   Возвращает false
389 Объявляет — bool bUpperOpen = UpperBound.IsOpen() || Other.LowerBound.IsOpen();
390 Объявляет — bool bLowerOpen = LowerBound.IsOpen() || Other.UpperBound.IsOpen();
393 Объявляет — bool bUpperValid = true;
394 Объявляет — bool bLowerValid = true;
396 Если (!bUpperOpen)
398   Объявляет — bool bUpperGreaterThan = UpperBound.GetValue() > Other.LowerBound.GetValue();
399   Объявляет — bool bUpperGreaterThanOrEqualTo = UpperBound.GetValue() >= Other.LowerBound.GetValue();
400   Объявляет — bool bUpperBothInclusive = UpperBound.IsInclusive() && Other.LowerBound.IsInclusive();
402   Записывает в bUpperValid значение bUpperBothInclusive ? bUpperGreaterThanOrEqualTo : bUpperGreaterThan
405 Если (!bLowerOpen)
407   Объявляет — bool bLowerLessThan = LowerBound.GetValue() < Other.UpperBound.GetValue();
408   Объявляет — bool bLowerLessThanOrEqualTo = LowerBound.GetValue() <= Other.UpperBound.GetValue();
409   Объявляет — bool bLowerBothInclusive = LowerBound.IsInclusive() && Other.UpperBound.IsInclusive();
411   Записывает в bLowerValid значение bLowerBothInclusive ? bLowerLessThanOrEqualTo : bLowerLessThan
414 Возвращает bUpperValid && bLowerValid
```

<a id="sym-1219976"></a>

## TRange::Size

Source/Runtime/Core/Public/Math/Range.h, строка 427 · function

```
DifferenceType TRange::Size() const
```

AST · строки 427–432

```
429 Вызывает check(LowerBound.IsClosed() && UpperBound.IsClosed())
431 Возвращает (UpperBound.GetValue() - LowerBound.GetValue())
```

<a id="sym-1219977"></a>

## TRange::Split

Source/Runtime/Core/Public/Math/Range.h, строка 442 · function

```
TArray<TRange> TRange::Split(ElementValueOrConstRef Element) const
```

AST · строки 442–457

```
444 Объявляет — TArray<TRange> Result;
446 Если (Contains(Element))
448   Вызывает Result.Add(TRange(LowerBound, BoundsType::Exclusive(Element)))
449   Вызывает Result.Add(TRange(BoundsType::Inclusive(Element), UpperBound))
451 Иначе
453   Вызывает Result.Add(*this)
456 Возвращает Result
```

<a id="sym-1219978"></a>

## TRange::Difference

Source/Runtime/Core/Public/Math/Range.h, строка 469 · function

```
TArray<TRange> TRange::Difference(const TRange & X,const TRange & Y)
```

AST · строки 469–494

```
471 Объявляет — TArray<TRange> Result;
473 Если (X.Overlaps(Y))
475   Объявляет — TRange LowerRange = TRange(X.LowerBound, BoundsType::FlipInclusion(Y.LowerBound));
476   Объявляет — TRange UpperRange = TRange(BoundsType::FlipInclusion(Y.UpperBound), X.UpperBound);
478   Если (!LowerRange.IsEmpty())
480     Вызывает Result.Add(LowerRange)
483   Если (!UpperRange.IsEmpty())
485     Вызывает Result.Add(UpperRange)
488 Иначе
490   Вызывает Result.Add(X)
493 Возвращает Result
```

<a id="sym-1219979"></a>

## TRange::Hull

Source/Runtime/Core/Public/Math/Range.h, строка 506 · function

```
TRange TRange::Hull(const TRange & X,const TRange & Y)
```

AST · строки 506–519

```
508 Если (X.IsEmpty())
510   Возвращает Y
513 Если (Y.IsEmpty())
515   Возвращает X
518 Возвращает TRange(BoundsType::MinLower(X.LowerBound, Y.LowerBound), BoundsType::MaxUpper(X.UpperBound, Y.UpperBound))
```

<a id="sym-1219980"></a>

## TRange::Hull

Source/Runtime/Core/Public/Math/Range.h, строка 528 · function

```
TRange TRange::Hull(const TArray<TRange> & Ranges)
```

AST · строки 528–543

```
530 Если (Ranges.Num() == 0)
532   Возвращает TRange::Empty()
535 Объявляет — TRange Bounds = Ranges[0];
537 Цикл — for (int32 i = 1; i < Ranges.Num(); ++i)
539   Записывает в Bounds значение Hull(Bounds, Ranges[i])
542 Возвращает Bounds
```

<a id="sym-1219981"></a>

## TRange::Intersection

Source/Runtime/Core/Public/Math/Range.h, строка 555 · function

```
TRange TRange::Intersection(const TRange & X,const TRange & Y)
```

AST · строки 555–568

```
557 Если (X.IsEmpty())
559   Возвращает TRange::Empty()
562 Если (Y.IsEmpty())
564   Возвращает TRange::Empty()
567 Возвращает TRange(BoundsType::MaxLower(X.LowerBound, Y.LowerBound), BoundsType::MinUpper(X.UpperBound, Y.UpperBound))
```

<a id="sym-1219982"></a>

## TRange::Intersection

Source/Runtime/Core/Public/Math/Range.h, строка 577 · function

```
TRange TRange::Intersection(const TArray<TRange> & Ranges)
```

AST · строки 577–592

```
579 Если (Ranges.Num() == 0)
581   Возвращает TRange::Empty()
584 Объявляет — TRange Bounds = Ranges[0];
586 Цикл — for (int32 i = 1; i < Ranges.Num(); ++i)
588   Записывает в Bounds значение Intersection(Bounds, Ranges[i])
591 Возвращает Bounds
```

<a id="sym-1219983"></a>

## TRange::Union

Source/Runtime/Core/Public/Math/Range.h, строка 604 · function

```
TArray<TRange> TRange::Union(const TRange & X,const TRange & Y)
```

AST · строки 604–626

```
606 Объявляет — TArray<TRange> OutRanges;
608 Если (X.Contiguous(Y))
610   Вызывает OutRanges.Add(TRange(BoundsType::MinLower(X.LowerBound, Y.LowerBound), BoundsType::MaxUpper(X.UpperBound, Y.UpperBound)))
612 Иначе
614   Если (!X.IsEmpty())
616     Вызывает OutRanges.Add(X)
619   Если (!Y.IsEmpty())
621     Вызывает OutRanges.Add(Y)
625 Возвращает OutRanges
```

<a id="sym-1219984"></a>

## TRange::All

Source/Runtime/Core/Public/Math/Range.h, строка 636 · function

```
UE_FORCEINLINE_HINT TRange TRange::All()
```

AST · строки 636–639

```
638 Возвращает TRange(BoundsType::Open(), BoundsType::Open())
```

<a id="sym-1219985"></a>

## TRange::AtLeast

Source/Runtime/Core/Public/Math/Range.h, строка 648 · function

```
UE_FORCEINLINE_HINT TRange TRange::AtLeast(ElementValueOrConstRef Value)
```

AST · строки 648–651

```
650 Возвращает TRange(BoundsType::Inclusive(Value), BoundsType::Open())
```

<a id="sym-1219986"></a>

## TRange::AtMost

Source/Runtime/Core/Public/Math/Range.h, строка 660 · function

```
UE_FORCEINLINE_HINT TRange TRange::AtMost(ElementValueOrConstRef Value)
```

AST · строки 660–663

```
662 Возвращает TRange(BoundsType::Open(), BoundsType::Inclusive(Value))
```

<a id="sym-1219987"></a>

## TRange::Empty

Source/Runtime/Core/Public/Math/Range.h, строка 671 · function

```
UE_FORCEINLINE_HINT TRange TRange::Empty()
```

AST · строки 671–674

```
673 Возвращает TRange(BoundsType::Exclusive(ElementType()), BoundsType::Exclusive(ElementType()))
```

<a id="sym-1219988"></a>

## TRange::Exclusive

Source/Runtime/Core/Public/Math/Range.h, строка 684 · function

```
UE_FORCEINLINE_HINT TRange TRange::Exclusive(ElementValueOrConstRef Min,ElementValueOrConstRef Max)
```

AST · строки 684–687

```
686 Возвращает TRange(BoundsType::Exclusive(Min), BoundsType::Exclusive(Max))
```

<a id="sym-1219989"></a>

## TRange::GreaterThan

Source/Runtime/Core/Public/Math/Range.h, строка 696 · function

```
UE_FORCEINLINE_HINT TRange TRange::GreaterThan(ElementValueOrConstRef Value)
```

AST · строки 696–699

```
698 Возвращает TRange(BoundsType::Exclusive(Value), BoundsType::Open())
```

<a id="sym-1219990"></a>

## TRange::Inclusive

Source/Runtime/Core/Public/Math/Range.h, строка 709 · function

```
UE_FORCEINLINE_HINT TRange TRange::Inclusive(ElementValueOrConstRef Min,ElementValueOrConstRef Max)
```

AST · строки 709–712

```
711 Возвращает TRange(BoundsType::Inclusive(Min), BoundsType::Inclusive(Max))
```

<a id="sym-1219991"></a>

## TRange::LessThan

Source/Runtime/Core/Public/Math/Range.h, строка 721 · function

```
UE_FORCEINLINE_HINT TRange TRange::LessThan(ElementValueOrConstRef Value)
```

AST · строки 721–724

```
723 Возвращает TRange(BoundsType::Open(), BoundsType::Exclusive(Value))
```

<a id="sym-1219992"></a>

## operator <<

Source/Runtime/Core/Public/Math/Range.h, строка 735 · function

```
class:FArchive & operator <<(class FArchive & Ar,TRange & Range)
```

Границы Ctags · строки 735–738

```
737 Возвращает Ar << Range.LowerBound << Range.UpperBound
```

<a id="sym-1219993"></a>

## GetTypeHash

Source/Runtime/Core/Public/Math/Range.h, строка 746 · function

```
uint32 GetTypeHash(const TRange & Range)
```

AST · строки 746–749

```
748 Возвращает (GetTypeHash(Range.LowerBound) + 23 * GetTypeHash(Range.UpperBound))
```

<a id="sym-1219994"></a>

## StaticEnum

Source/Runtime/Core/Public/Math/RangeBound.h, строка 32 · prototype

```
UEnum * StaticEnum()
```

Реализация для этой записи пока не установлена.

<a id="sym-1219995"></a>

## TRangeBound::TRangeBound

Source/Runtime/Core/Public/Math/RangeBound.h, строка 52 · function

```
TRangeBound::TRangeBound()
```

AST · строки 52–55

```
53 Инициализирует — : Type(ERangeBoundTypes::Open) , Value()
55 Пустое тело функции.
```

<a id="sym-1219996"></a>

## TRangeBound::TRangeBound

Source/Runtime/Core/Public/Math/RangeBound.h, строка 63 · function

```
TRangeBound::TRangeBound(ElementValueOrConstRef InValue)
```

AST · строки 63–66

```
64 Инициализирует — : Type(ERangeBoundTypes::Inclusive) , Value(InValue)
66 Пустое тело функции.
```

<a id="sym-1219997"></a>

## TRangeBound::operator ==

Source/Runtime/Core/Public/Math/RangeBound.h, строка 76 · function

```
bool TRangeBound::operator ==(const TRangeBound & Other) const
```

AST · строки 76–79

```
78 Возвращает ((Type == Other.Type) && (IsOpen() || (Value == Other.Value)))
```

<a id="sym-1219998"></a>

## TRangeBound::operator !=

Source/Runtime/Core/Public/Math/RangeBound.h, строка 87 · function

```
bool TRangeBound::operator !=(const TRangeBound & Other) const
```

AST · строки 87–90

```
89 Возвращает ((Type != Other.Type) || (!IsOpen() && (Value != Other.Value)))
```

<a id="sym-1219999"></a>

## TRangeBound::GetValue

Source/Runtime/Core/Public/Math/RangeBound.h, строка 102 · function

```
ElementValueOrConstRef TRangeBound::GetValue() const
```

AST · строки 102–107

```
104 Вызывает check(Type != ERangeBoundTypes::Open)
106 Возвращает Value
```

<a id="sym-1220000"></a>

## TRangeBound::SetValue

Source/Runtime/Core/Public/Math/RangeBound.h, строка 118 · function

```
void TRangeBound::SetValue(ElementValueOrConstRef NewValue)
```

AST · строки 118–123

```
120 Вызывает check(Type != ERangeBoundTypes::Open)
122 Записывает в Value значение NewValue
```

