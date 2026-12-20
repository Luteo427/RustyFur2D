# Записи 219001–220000

[По модулям](README.md) · [Предыдущий том](symbols-0219.md) · [Следующий том](symbols-0221.md)

<a id="sym-219001"></a>

## UFractureToolUncluster::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 148 · function

```
FText UFractureToolUncluster::GetDisplayText() const
```

AST · строки 148–151

```
150 Возвращает FText(NSLOCTEXT("FractureToolClusteringOps", "FractureToolUncluster", "Uncluster"))
```

<a id="sym-219002"></a>

## UFractureToolUncluster::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 153 · function

```
FText UFractureToolUncluster::GetTooltipText() const
```

AST · строки 153–156

```
155 Возвращает FText(NSLOCTEXT("FractureToolClusteringOps", "FractureToolUnclusterTooltip", "Remove parent cluster and move bones up a level."))
```

<a id="sym-219003"></a>

## UFractureToolUncluster::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 158 · function

```
FSlateIcon UFractureToolUncluster::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.Uncluster". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.Uncluster")
```

<a id="sym-219004"></a>

## UFractureToolUncluster::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 163 · function

```
void UFractureToolUncluster::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 163–167

```
165 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "Uncluster", "Unclstr", "Remove parent cluster and move bones up a level.", EUserInterfaceActionType::Button, FInputChord())
166 Записывает в BindingContext->Uncluster значение UICommandInfo
```

<a id="sym-219005"></a>

## UFractureToolUncluster::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 169 · function

```
void UFractureToolUncluster::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 169–204

```
171 Если (InToolkit.IsValid())
173   Объявляет — FScopedTransaction Transaction(LOCTEXT("Uncluster", "Uncluster"));
175   Объявляет — FFractureEditorModeToolkit* Toolkit = InToolkit.Pin().Get();
177   Объявляет — TArray<FFractureToolContext> Contexts = GetFractureToolContexts();
179   Перебор — for (FFractureToolContext& Context : Contexts)
181     Если (Context.GetGeometryCollection())
183       Объявляет — FGeometryCollectionEdit Edit(Context.GetGeometryCollectionComponent(), GeometryCollection::EEditUpdate::RestPhysicsDynamic);
185       Объявляет — const TManagedArray<TSet<int32>>& Children = Context.GetGeometryCollection()->GetAttribute<TSet<int32>>("Children", FGeometryCollection::TransformGroup);
186       Если (!Context.GetGeometryCollection()->HasAttribute("Level", FGeometryCollection::TransformGroup))
188         Вызывает FGeometryCollectionClusteringUtility::UpdateHierarchyLevelOfChildren(Edit.GetRestCollection()->GetGeometryCollection().Get(), -1)
190       Объявляет — const TManagedArray<int32>& Levels = Context.GetGeometryCollection()->GetAttribute<int32>("Level", FGeometryCollection::TransformGroup);
192       Вызывает Context.ConvertSelectionToClusterNodes()
193       Вызывает Context.RemoveRootNodes()
195       Вызывает FGeometryCollectionClusteringUtility::CollapseHierarchyOneLevel(Context.GetGeometryCollection().Get(), Context.GetSelection())
197       Вызывает FGeometryCollectionClusteringUtility::RemoveDanglingClusters(Context.GetGeometryCollection().Get())
198       Вызывает Refresh(Context, Toolkit, true)
202   Вызывает SetOutlinerComponents(Contexts, Toolkit)
```

<a id="sym-219006"></a>

## UFractureToolMoveUp::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 208 · function

```
FText UFractureToolMoveUp::GetDisplayText() const
```

AST · строки 208–211

```
210 Возвращает FText(NSLOCTEXT("FractureToolClusteringOps", "FractureToolMoveUp", "Level Up"))
```

<a id="sym-219007"></a>

## UFractureToolMoveUp::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 213 · function

```
FText UFractureToolMoveUp::GetTooltipText() const
```

AST · строки 213–216

```
215 Возвращает FText(NSLOCTEXT("FractureToolClusteringOps", "FractureToolMoveUpTooltip", "Move bones up a level."))
```

<a id="sym-219008"></a>

## UFractureToolMoveUp::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 218 · function

```
FSlateIcon UFractureToolMoveUp::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.MoveUp". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.MoveUp")
```

<a id="sym-219009"></a>

## UFractureToolMoveUp::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 223 · function

```
void UFractureToolMoveUp::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 223–227

```
225 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "MoveUp", "Level Up", "Move bones up a level.", EUserInterfaceActionType::Button, FInputChord())
226 Записывает в BindingContext->MoveUp значение UICommandInfo
```

<a id="sym-219010"></a>

## UFractureToolMoveUp::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 229 · function

```
void UFractureToolMoveUp::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 229–256

```
231 Если (InToolkit.IsValid())
233   Объявляет — FScopedTransaction Transaction(LOCTEXT("MovelUp", "Level Up"));
235   Объявляет — FFractureEditorModeToolkit* Toolkit = InToolkit.Pin().Get();
237   Объявляет — TArray<FFractureToolContext> Contexts = GetFractureToolContexts();
239   Перебор — for (FFractureToolContext& Context: Contexts)
241     Если (Context.GetGeometryCollection())
243       Объявляет — FGeometryCollectionEdit Edit(Context.GetGeometryCollectionComponent(), GeometryCollection::EEditUpdate::RestPhysicsDynamic);
245       Вызывает Context.ConvertEmbeddedSelectionToParents()
246       Вызывает Context.RemoveChildrenOfSelectedNodesFromSelection()
248       Вызывает FGeometryCollectionClusteringUtility::MoveUpOneHierarchyLevel(Context.GetGeometryCollection().Get(), Context.GetSelection())
249       Вызывает FGeometryCollectionClusteringUtility::RemoveDanglingClusters(Context.GetGeometryCollection().Get())
250       Вызывает Refresh(Context, Toolkit, true)
254   Вызывает SetOutlinerComponents(Contexts, Toolkit)
```

<a id="sym-219011"></a>

## UFractureToolClusterMerge::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 260 · function

```
FText UFractureToolClusterMerge::GetDisplayText() const
```

AST · строки 260–263

```
262 Возвращает FText(NSLOCTEXT("FractureToolClusteringOps", "FractureToolClusterMerge", "Cluster Merge"))
```

<a id="sym-219012"></a>

## UFractureToolClusterMerge::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 265 · function

```
FText UFractureToolClusterMerge::GetTooltipText() const
```

AST · строки 265–268

```
267 Возвращает FText(NSLOCTEXT("FractureToolClusteringOps", "FractureToolClusterMergeTooltip", "Merge selected nodes into the same cluster."))
```

<a id="sym-219013"></a>

## UFractureToolClusterMerge::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 270 · function

```
FSlateIcon UFractureToolClusterMerge::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.Merge". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.Merge")
```

<a id="sym-219014"></a>

## UFractureToolClusterMerge::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 275 · function

```
void UFractureToolClusterMerge::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 275–279

```
277 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "Merge", "Merge", "Merge selected nodes into the same cluster.", EUserInterfaceActionType::Button, FInputChord())
278 Записывает в BindingContext->ClusterMerge значение UICommandInfo
```

<a id="sym-219015"></a>

## UFractureToolClusterMerge::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.cpp, строка 281 · function

```
void UFractureToolClusterMerge::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 281–306

```
283 Если (InToolkit.IsValid())
285   Объявляет — FScopedTransaction Transaction(LOCTEXT("ClusterMerge", "Cluster Merge"));
287   Объявляет — FFractureEditorModeToolkit* Toolkit = InToolkit.Pin().Get();
289   Объявляет — TArray<FFractureToolContext> Contexts = GetFractureToolContexts();
291   Перебор — for (FFractureToolContext& Context : Contexts)
293     Если (Context.GetGeometryCollection())
295       Объявляет — FGeometryCollectionEdit Edit(Context.GetGeometryCollectionComponent(), GeometryCollection::EEditUpdate::RestPhysicsDynamic);
297       Если (FFractureEngineClustering::MergeSelectedClusters(*Context.GetGeometryCollection(), Context.GetSelection()))
299         Вызывает Refresh(Context, Toolkit)
304   Вызывает SetOutlinerComponents(Contexts, Toolkit)
```

<a id="sym-219016"></a>

## UFractureToolFlattenAll::UFractureToolFlattenAll

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 16 · function

```
UFractureToolFlattenAll::UFractureToolFlattenAll(const FObjectInitializer & ObjInit)
```

AST · строки 16–16

```
16 Инициализирует — : Super(ObjInit)
16 Пустое тело функции.
```

<a id="sym-219017"></a>

## UFractureToolFlattenAll::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 19 · prototype

```
FText UFractureToolFlattenAll::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218991)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219018"></a>

## UFractureToolFlattenAll::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 20 · prototype

```
FText UFractureToolFlattenAll::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218992)

<a id="sym-219019"></a>

## UFractureToolFlattenAll::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 21 · prototype

```
FSlateIcon UFractureToolFlattenAll::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218993)

<a id="sym-219020"></a>

## UFractureToolFlattenAll::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 22 · prototype

```
void UFractureToolFlattenAll::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0219.md#sym-218994)

<a id="sym-219021"></a>

## UFractureToolFlattenAll::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 23 · prototype

```
void UFractureToolFlattenAll::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0219.md#sym-218995)

<a id="sym-219022"></a>

## UFractureToolCluster::UFractureToolCluster

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 33 · function

```
UFractureToolCluster::UFractureToolCluster(const FObjectInitializer & ObjInit)
```

AST · строки 33–33

```
33 Инициализирует — : Super(ObjInit)
33 Пустое тело функции.
```

<a id="sym-219023"></a>

## UFractureToolCluster::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 36 · prototype

```
FText UFractureToolCluster::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218996)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219024"></a>

## UFractureToolCluster::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 37 · prototype

```
FText UFractureToolCluster::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218997)

<a id="sym-219025"></a>

## UFractureToolCluster::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 38 · prototype

```
FSlateIcon UFractureToolCluster::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0219.md#sym-218998)

<a id="sym-219026"></a>

## UFractureToolCluster::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 39 · prototype

```
void UFractureToolCluster::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0219.md#sym-218999)

<a id="sym-219027"></a>

## UFractureToolCluster::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 40 · prototype

```
void UFractureToolCluster::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0219.md#sym-219000)

<a id="sym-219028"></a>

## UFractureToolUncluster::UFractureToolUncluster

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 50 · function

```
UFractureToolUncluster::UFractureToolUncluster(const FObjectInitializer & ObjInit)
```

AST · строки 50–50

```
50 Инициализирует — : Super(ObjInit)
50 Пустое тело функции.
```

<a id="sym-219029"></a>

## UFractureToolUncluster::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 53 · prototype

```
FText UFractureToolUncluster::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219001)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219030"></a>

## UFractureToolUncluster::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 54 · prototype

```
FText UFractureToolUncluster::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219002)

<a id="sym-219031"></a>

## UFractureToolUncluster::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 55 · prototype

```
FSlateIcon UFractureToolUncluster::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219003)

<a id="sym-219032"></a>

## UFractureToolUncluster::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 56 · prototype

```
void UFractureToolUncluster::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219004)

<a id="sym-219033"></a>

## UFractureToolUncluster::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 57 · prototype

```
void UFractureToolUncluster::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219005)

<a id="sym-219034"></a>

## UFractureToolMoveUp::UFractureToolMoveUp

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 67 · function

```
UFractureToolMoveUp::UFractureToolMoveUp(const FObjectInitializer & ObjInit)
```

AST · строки 67–67

```
67 Инициализирует — : Super(ObjInit)
67 Пустое тело функции.
```

<a id="sym-219035"></a>

## UFractureToolMoveUp::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 70 · prototype

```
FText UFractureToolMoveUp::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219006)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219036"></a>

## UFractureToolMoveUp::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 71 · prototype

```
FText UFractureToolMoveUp::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219007)

<a id="sym-219037"></a>

## UFractureToolMoveUp::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 72 · prototype

```
FSlateIcon UFractureToolMoveUp::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219008)

<a id="sym-219038"></a>

## UFractureToolMoveUp::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 73 · prototype

```
void UFractureToolMoveUp::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219009)

<a id="sym-219039"></a>

## UFractureToolMoveUp::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 74 · prototype

```
void UFractureToolMoveUp::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219010)

<a id="sym-219040"></a>

## UFractureToolClusterMerge::UFractureToolClusterMerge

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 84 · function

```
UFractureToolClusterMerge::UFractureToolClusterMerge(const FObjectInitializer & ObjInit)
```

AST · строки 84–84

```
84 Инициализирует — : Super(ObjInit)
84 Пустое тело функции.
```

<a id="sym-219041"></a>

## UFractureToolClusterMerge::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 87 · prototype

```
FText UFractureToolClusterMerge::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219011)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219042"></a>

## UFractureToolClusterMerge::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 88 · prototype

```
FText UFractureToolClusterMerge::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219012)

<a id="sym-219043"></a>

## UFractureToolClusterMerge::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 89 · prototype

```
FSlateIcon UFractureToolClusterMerge::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219013)

<a id="sym-219044"></a>

## UFractureToolClusterMerge::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 90 · prototype

```
void UFractureToolClusterMerge::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219014)

<a id="sym-219045"></a>

## UFractureToolClusterMerge::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolClustering.h, строка 91 · prototype

```
void UFractureToolClusterMerge::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219015)

<a id="sym-219046"></a>

## FFractureToolContext::FFractureToolContext

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 13 · function

```
FFractureToolContext::FFractureToolContext(UGeometryCollectionComponent * InGeometryCollectionComponent)
```

AST · строки 13–26

```
15 Записывает в GeometryCollectionComponent значение InGeometryCollectionComponent
16 Объявляет — FGeometryCollectionEdit RestCollection = GeometryCollectionComponent->EditRestCollection(GeometryCollection::EEditUpdate::None);
17 Записывает в FracturedGeometryCollection значение RestCollection.GetRestCollection()
19 Записывает в Transform значение GeometryCollectionComponent->GetOwner()->GetActorTransform()
21 Если (UGeometryCollection* GeometryCollectionObject = RestCollection.GetRestCollection())
23   Записывает в GeometryCollection значение GeometryCollectionObject->GetGeometryCollection()
24   Записывает в SelectedBones значение GeometryCollectionComponent->GetSelectedBones()
```

<a id="sym-219047"></a>

## FFractureToolContext::Sanitize

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 29 · function

```
void FFractureToolContext::Sanitize(bool bFavorParents)
```

AST · строки 29–49

```
32 Если (GeometryCollection)
34   Объявляет — int NumTransforms = GeometryCollection->NumElements(FGeometryCollection::TransformGroup);
35   Вызывает SelectedBones.RemoveAll([this, NumTransforms](int32 Index) { return Index == INDEX_NONE || !ensure(Index < NumTransforms); })
40   Если (bFavorParents)
42     Вызывает SelectedBones.RemoveAll([this](int32 Index) { return !IsValidBone(Index) || HasSelectedAncestor(Index); })
47   Вызывает SelectedBones.Sort()
```

<a id="sym-219048"></a>

## FFractureToolContext::Sanitize::__anonfa9168430102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 35 · function

```
FFractureToolContext::Sanitize::__anonfa9168430102(int32 Index)
```

Лямбда AST · строки 35–37

```
35 Захват лямбды — [this, NumTransforms]
36 Возвращает Index == INDEX_NONE || !ensure(Index < NumTransforms)
```

<a id="sym-219049"></a>

## FFractureToolContext::Sanitize::__anonfa9168430202

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 42 · function

```
FFractureToolContext::Sanitize::__anonfa9168430202(int32 Index)
```

Лямбда AST · строки 42–44

```
42 Захват лямбды — [this]
43 Возвращает !IsValidBone(Index) || HasSelectedAncestor(Index)
```

<a id="sym-219050"></a>

## FFractureToolContext::RemoveRootNodes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 51 · function

```
void FFractureToolContext::RemoveRootNodes()
```

AST · строки 51–62

```
54 Объявляет — int NumTransforms = GeometryCollection->NumElements(FGeometryCollection::TransformGroup);
55 Вызывает SelectedBones.RemoveAll([this, NumTransforms](int32 Index) { return Index == INDEX_NONE || !ensure(Index < NumTransforms); })
59 Вызывает SelectedBones.RemoveAll([this](int32 Index) { return FGeometryCollectionClusteringUtility::IsARootBone(this->GeometryCollection.Get(), Index); })
```

<a id="sym-219051"></a>

## FFractureToolContext::RemoveRootNodes::__anonfa9168430302

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 55 · function

```
FFractureToolContext::RemoveRootNodes::__anonfa9168430302(int32 Index)
```

Лямбда AST · строки 55–57

```
55 Захват лямбды — [this, NumTransforms]
56 Возвращает Index == INDEX_NONE || !ensure(Index < NumTransforms)
```

<a id="sym-219052"></a>

## FFractureToolContext::RemoveRootNodes::__anonfa9168430402

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 59 · function

```
FFractureToolContext::RemoveRootNodes::__anonfa9168430402(int32 Index)
```

Лямбда AST · строки 59–61

```
59 Захват лямбды — [this]
60 Возвращает FGeometryCollectionClusteringUtility::IsARootBone(this->GeometryCollection.Get(), Index)
```

<a id="sym-219053"></a>

## FFractureToolContext::GenerateGuids

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 64 · function

```
void FFractureToolContext::GenerateGuids(int32 StartIdx)
```

AST · строки 64–67

```
66 Вызывает ::GeometryCollection::GenerateTemporaryGuids(this->GeometryCollection.Get(), StartIdx, true)
```

<a id="sym-219054"></a>

## FFractureToolContext::GetClusteredSelections

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 69 · function

```
TMap<int32,TArray<int32>> FFractureToolContext::GetClusteredSelections()
```

AST · строки 69–82

```
71 Объявляет — TMap<int32, TArray<int32>> SiblingGroups;
74 Объявляет — const TManagedArray<int32>& Parents = GeometryCollection->GetAttribute<int32>("Parent", FGeometryCollection::TransformGroup);
75 Перебор — for (int32 Index : SelectedBones)
77   Объявляет — TArray<int32>& SiblingIndices = SiblingGroups.FindOrAdd(Parents[Index]);
78   Вызывает SiblingIndices.Add(Index)
81 Возвращает SiblingGroups
```

<a id="sym-219055"></a>

## FFractureToolContext::ConvertSelectionToLeafNodes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 84 · function

```
void FFractureToolContext::ConvertSelectionToLeafNodes()
```

AST · строки 84–95

```
86 Вызывает Sanitize()
88 Объявляет — TArray<int32> LeafSelection;
89 Перебор — for (int32 Index : SelectedBones)
91   Вызывает ConvertSelectionToLeafNodes(Index, LeafSelection)
94 Записывает в SelectedBones значение LeafSelection
```

<a id="sym-219056"></a>

## FFractureToolContext::ConvertSelectionToLeafNodes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 97 · function

```
void FFractureToolContext::ConvertSelectionToLeafNodes(int32 Index,TArray<int32> & LeafSelection)
```

AST · строки 97–111

```
99 Объявляет — const TManagedArray<TSet<int32>>& Children = GeometryCollection->GetAttribute<TSet<int32>>("Children", FGeometryCollection::TransformGroup);
100 Если (Children[Index].Num() == 0)
102   Вызывает LeafSelection.Add(Index)
104 Иначе
106   Перебор — for (int32 Child : Children[Index])
108     Вызывает ConvertSelectionToLeafNodes(Child, LeafSelection)
```

<a id="sym-219057"></a>

## FFractureToolContext::RandomReduceSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 113 · function

```
void FFractureToolContext::RandomReduceSelection(float ProbToKeep)
```

AST · строки 113–124

```
115 Объявляет — FRandomStream RandStream(GetSeed());
116 Цикл — for (int32 i = 0; i < SelectedBones.Num(); i++)
118   Если (RandStream.GetFraction() >= ProbToKeep)
120     Вызывает SelectedBones.RemoveAtSwap(i)
121     Операция — i--
```

<a id="sym-219058"></a>

## FFractureToolContext::RemoveChildrenOfSelectedNodesFromSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 126 · function

```
void FFractureToolContext::RemoveChildrenOfSelectedNodesFromSelection()
```

AST · строки 126–144

```
128 Вызывает Sanitize()
129 Объявляет — const TManagedArray<int32>& SimulationType = GeometryCollection->SimulationType;
130 Объявляет — const TManagedArray<int32>& Parents = GeometryCollection->Parent;
131 Объявляет — TSet<int32> SelectionSet(SelectedBones);
132 Вызывает SelectedBones.SetNum(Algo::RemoveIf(SelectedBones, [&](const int32& Bone) { int32 Parent = Bone; while ((Parent = Parents[Parent]) != INDEX_NONE) { if (SelectionSet.Contains(Parent)) { return true; } } return false; }), EAllowShrinking::No)
```

<a id="sym-219059"></a>

## FFractureToolContext::RemoveChildrenOfSelectedNodesFromSelection::__anonfa9168430502

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 133 · function

```
FFractureToolContext::RemoveChildrenOfSelectedNodesFromSelection::__anonfa9168430502(const int32& Bone)
```

Лямбда AST · строки 133–143

```
132 Захват лямбды — [&]
134 Объявляет — int32 Parent = Bone;
135 Цикл с условием — while ((Parent = Parents[Parent]) != INDEX_NONE)
137   Если (SelectionSet.Contains(Parent))
139     Возвращает true
142 Возвращает false
```

<a id="sym-219060"></a>

## FFractureToolContext::ConvertEmbeddedSelectionToParents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 146 · function

```
void FFractureToolContext::ConvertEmbeddedSelectionToParents()
```

AST · строки 146–169

```
148 Вызывает Sanitize()
149 Объявляет — const TManagedArray<int32>& SimulationType = GeometryCollection->SimulationType;
150 Объявляет — const TManagedArray<int32>& Parents = GeometryCollection->Parent;
152 Цикл — for (int32 SelBoneIdx = 0; SelBoneIdx < SelectedBones.Num(); ++SelBoneIdx)
154   Объявляет — int32 Bone = SelectedBones[SelBoneIdx];
155   Если (SimulationType[Bone] == FGeometryCollection::ESimulationTypes::FST_None)
157     Объявляет — int32 Parent = Parents[Bone];
158     Если (Parent != INDEX_NONE)
160       Записывает в SelectedBones[SelBoneIdx] значение Parent
162     Иначе
164       Вызывает SelectedBones.RemoveAtSwap(SelBoneIdx, EAllowShrinking::No)
165       Операция — --SelBoneIdx
```

<a id="sym-219061"></a>

## FFractureToolContext::ConvertSelectionToRigidNodes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 171 · function

```
void FFractureToolContext::ConvertSelectionToRigidNodes()
```

AST · строки 171–182

```
173 Вызывает Sanitize()
175 Объявляет — TArray<int32> RigidSelection;
176 Перебор — for (int32 Index : SelectedBones)
178   Вызывает ConvertSelectionToRigidNodes(Index, RigidSelection)
181 Записывает в SelectedBones значение RigidSelection
```

<a id="sym-219062"></a>

## FFractureToolContext::ConvertSelectionToRigidNodes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 184 · function

```
void FFractureToolContext::ConvertSelectionToRigidNodes(int32 Index,TArray<int32> & RigidSelection)
```

AST · строки 184–200

```
186 Объявляет — const TManagedArray<TSet<int32>>& Children = GeometryCollection->Children;
187 Объявляет — const TManagedArray<int32>& SimulationType = GeometryCollection->SimulationType;
189 Если (SimulationType[Index] == FGeometryCollection::ESimulationTypes::FST_Rigid)
191   Вызывает RigidSelection.Add(Index)
193 Иначе
195   Перебор — for (int32 Child : Children[Index])
197     Вызывает ConvertSelectionToRigidNodes(Child, RigidSelection)
```

<a id="sym-219063"></a>

## FFractureToolContext::ConvertSelectionToEmbeddedGeometryNodes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 202 · function

```
void FFractureToolContext::ConvertSelectionToEmbeddedGeometryNodes()
```

AST · строки 202–213

```
204 Вызывает Sanitize()
206 Объявляет — TArray<int32> EmbeddedSelection;
207 Перебор — for (int32 Index : SelectedBones)
209   Вызывает ConvertSelectionToEmbeddedGeometryNodes(Index, EmbeddedSelection)
212 Записывает в SelectedBones значение EmbeddedSelection
```

<a id="sym-219064"></a>

## FFractureToolContext::ConvertSelectionToEmbeddedGeometryNodes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 215 · function

```
void FFractureToolContext::ConvertSelectionToEmbeddedGeometryNodes(int32 Index,TArray<int32> & EmbeddedSelection)
```

AST · строки 215–231

```
217 Объявляет — const TManagedArray<TSet<int32>>& Children = GeometryCollection->Children;
218 Объявляет — const TManagedArray<int32>& SimulationType = GeometryCollection->SimulationType;
220 Если (SimulationType[Index] == FGeometryCollection::ESimulationTypes::FST_None)
222   Вызывает EmbeddedSelection.Add(Index)
224 Иначе
226   Перебор — for (int32 Child : Children[Index])
228     Вызывает ConvertSelectionToEmbeddedGeometryNodes(Child, EmbeddedSelection)
```

<a id="sym-219065"></a>

## FFractureToolContext::ConvertSelectionToLevel

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 233 · function

```
void FFractureToolContext::ConvertSelectionToLevel(int32 TargetLevel,bool bAllowSelectChildren,bool bAllowSelectParents)
```

AST · строки 233–277

```
235 Объявляет — const TManagedArray<TSet<int32>>& Children = GeometryCollection->Children;
236 Объявляет — const TManagedArray<int32>& Parents = GeometryCollection->Parent;
237 Объявляет — const TManagedArray<int32>& SimulationType = GeometryCollection->SimulationType;
238 Объявляет — const TManagedArray<int32>* Levels = GeometryCollection->FindAttribute<int32>("Level", FGeometryCollection::TransformGroup);
240 Если (TargetLevel < 0 || !Levels)
242   Завершает вызов без значения
245 Объявляет — TSet<int32> FilteredSelection;
246 Объявляет — const int32 NumBones = GeometryCollection->Transform.Num();
248 Объявляет — int32 SafetyMaxLoops = 2 * SelectedBones.Num() * NumBones;
249 Цикл с условием — while (SelectedBones.Num() && SafetyMaxLoops-- > 0)
251   Объявляет — int32 BoneIdx = SelectedBones.Pop();
252   Если (BoneIdx < 0 || BoneIdx >= NumBones)
254     Переходит к следующей итерации — continue;
256   Объявляет — int32 BoneLevel = (*Levels)[BoneIdx];
257   Если (BoneLevel == TargetLevel)
259     Вызывает FilteredSelection.Add(BoneIdx)
262   Иначе
262     Если (bAllowSelectChildren && TargetLevel > BoneLevel && SimulationType[BoneIdx] == FGeometryCollection::ESimulationTypes::FST_Clustered)
264       Вызывает SelectedBones.Append(GeometryCollection->Children[BoneIdx].Array())
267     Иначе
267       Если (bAllowSelectParents && TargetLevel < BoneLevel)
269         Объявляет — int32 Parent = GeometryCollection->Parent[BoneIdx];
270         Если (Parent > -1)
272           Вызывает SelectedBones.Add(Parent)
276 Записывает в SelectedBones значение FilteredSelection.Array()
```

<a id="sym-219066"></a>

## FFractureToolContext::ConvertSelectionToClusterNodes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 279 · function

```
void FFractureToolContext::ConvertSelectionToClusterNodes()
```

AST · строки 279–308

```
282 Объявляет — const TManagedArray<TSet<int32>>& Children = GeometryCollection->Children;
283 Объявляет — const TManagedArray<int32>& Parents = GeometryCollection->Parent;
284 Объявляет — const TManagedArray<int32>& SimulationType = GeometryCollection->SimulationType;
286 Вызывает Sanitize()
288 Объявляет — TArray<int32> AddedClusterSelections;
289 Перебор — for (int32 Index : SelectedBones)
291   Объявляет — int32 AddParent = FGeometryCollection::Invalid;
292   Если (SimulationType[Index] == FGeometryCollection::ESimulationTypes::FST_Rigid)
294     Записывает в AddParent значение Parents[Index]
296   Иначе
296     Если (SimulationType[Index] == FGeometryCollection::ESimulationTypes::FST_None)
298       Записывает в AddParent значение Parents[Parents[Index]]
300   Если (AddParent != FGeometryCollection::Invalid)
302     Вызывает AddedClusterSelections.AddUnique(AddParent)
305 Вызывает SelectedBones.Append(AddedClusterSelections)
307 Вызывает Sanitize()
```

<a id="sym-219067"></a>

## FFractureToolContext::FilterSelectionBySimulationType

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 310 · function

```
void FFractureToolContext::FilterSelectionBySimulationType(FGeometryCollection::ESimulationTypes KeepSimulationType)
```

AST · строки 310–314

```
312 Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade SelectionFacade(*GeometryCollection);
313 Вызывает SelectionFacade.FilterSelectionBySimulationType(SelectedBones, KeepSimulationType)
```

<a id="sym-219068"></a>

## FFractureToolContext::HasSelectedAncestor

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.cpp, строка 317 · function

```
bool FFractureToolContext::HasSelectedAncestor(int32 Index) const
```

AST · строки 317–338

```
319 Объявляет — const TManagedArray<int32>& Parents = GeometryCollection->GetAttribute<int32>("Parent", FGeometryCollection::TransformGroup);
321 Если (!ensureMsgf(Index >= 0 && Index < Parents.Num(), TEXT("Invalid index in selection: %d"), Index))
323   Возвращает false
326 Объявляет — int32 CurrIndex = Index;
327 Цикл с условием — while (Parents[CurrIndex] != INDEX_NONE)
329   Записывает в CurrIndex значение Parents[CurrIndex]
330   Если (SelectedBones.Contains(CurrIndex))
332     Возвращает true
337 Возвращает false
```

<a id="sym-219069"></a>

## FFractureToolContext::FFractureToolContext

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 19 · prototype

```
FFractureToolContext::FFractureToolContext(UGeometryCollectionComponent * InGeometryCollectionComponent)
```

[Разбор связанной реализации](symbols-0220.md#sym-219046)

Комментарий исходника

```
Generate a tool context based on the bone selection of the specified GeometryCollectionComponent.
```

<a id="sym-219070"></a>

## FFractureToolContext::Sanitize

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 22 · prototype

```
void FFractureToolContext::Sanitize(bool bFavorParents=true)
```

[Разбор связанной реализации](symbols-0220.md#sym-219047)

Комментарий исходника

```
@param bFavorParents	If true, when a child and its (grand)parent are both selected, only include the top-level bone in the sanitized selection
```

<a id="sym-219071"></a>

## FFractureToolContext::ConvertSelectionToLeafNodes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 23 · prototype

```
void FFractureToolContext::ConvertSelectionToLeafNodes()
```

[Разбор связанной реализации](symbols-0220.md#sym-219055)

<a id="sym-219072"></a>

## FFractureToolContext::ConvertSelectionToRigidNodes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 24 · prototype

```
void FFractureToolContext::ConvertSelectionToRigidNodes()
```

[Разбор связанной реализации](symbols-0220.md#sym-219061)

<a id="sym-219073"></a>

## FFractureToolContext::ConvertSelectionToEmbeddedGeometryNodes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 25 · prototype

```
void FFractureToolContext::ConvertSelectionToEmbeddedGeometryNodes()
```

[Разбор связанной реализации](symbols-0220.md#sym-219063)

<a id="sym-219074"></a>

## FFractureToolContext::ConvertSelectionToClusterNodes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 26 · prototype

```
void FFractureToolContext::ConvertSelectionToClusterNodes()
```

[Разбор связанной реализации](symbols-0220.md#sym-219066)

<a id="sym-219075"></a>

## FFractureToolContext::FilterSelectionBySimulationType

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 27 · prototype

```
void FFractureToolContext::FilterSelectionBySimulationType(FGeometryCollection::ESimulationTypes KeepSimulationType)
```

[Разбор связанной реализации](symbols-0220.md#sym-219067)

<a id="sym-219076"></a>

## FFractureToolContext::ConvertSelectionToLevel

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 28 · prototype

```
void FFractureToolContext::ConvertSelectionToLevel(int32 TargetLevel,bool bAllowSelectChildren,bool bAllowSelectParents)
```

[Разбор связанной реализации](symbols-0220.md#sym-219065)

<a id="sym-219077"></a>

## FFractureToolContext::RemoveChildrenOfSelectedNodesFromSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 29 · prototype

```
void FFractureToolContext::RemoveChildrenOfSelectedNodesFromSelection()
```

[Разбор связанной реализации](symbols-0220.md#sym-219058)

<a id="sym-219078"></a>

## FFractureToolContext::ConvertEmbeddedSelectionToParents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 30 · prototype

```
void FFractureToolContext::ConvertEmbeddedSelectionToParents()
```

[Разбор связанной реализации](symbols-0220.md#sym-219060)

<a id="sym-219079"></a>

## FFractureToolContext::RemoveRootNodes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 31 · prototype

```
void FFractureToolContext::RemoveRootNodes()
```

[Разбор связанной реализации](symbols-0220.md#sym-219050)

<a id="sym-219080"></a>

## FFractureToolContext::RandomReduceSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 33 · prototype

```
void FFractureToolContext::RandomReduceSelection(float ProbToKeep)
```

[Разбор связанной реализации](symbols-0220.md#sym-219057)

Комментарий исходника

```
@param ProbToKeep The chance to keep each bone in the selection
```

<a id="sym-219081"></a>

## FFractureToolContext::GetSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 35 · function

```
const TArray<int32> & FFractureToolContext::GetSelection() const
```

Границы Ctags · строки 35–35

```
35 Возвращает SelectedBones
```

<a id="sym-219082"></a>

## FFractureToolContext::GetSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 36 · function

```
TArray<int32> & FFractureToolContext::GetSelection()
```

Границы Ctags · строки 36–36

```
36 Возвращает SelectedBones
```

<a id="sym-219083"></a>

## FFractureToolContext::SetSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 37 · function

```
void FFractureToolContext::SetSelection(const TArray<int32> & NewSelection)
```

AST · строки 37–43

```
39 Записывает в SelectedBones значение NewSelection
42 Вызывает Sanitize(/*bFavorParents*/false)
```

<a id="sym-219084"></a>

## FFractureToolContext::GetGeometryCollectionComponent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 44 · function

```
UGeometryCollectionComponent * FFractureToolContext::GetGeometryCollectionComponent() const
```

AST · строки 44–44

```
44 Возвращает GeometryCollectionComponent
```

<a id="sym-219085"></a>

## FFractureToolContext::GetGeometryCollection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 45 · function

```
FGeometryCollectionPtr FFractureToolContext::GetGeometryCollection() const
```

AST · строки 45–45

```
45 Возвращает GeometryCollection
```

<a id="sym-219086"></a>

## FFractureToolContext::GetFracturedGeometryCollection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 46 · function

```
UGeometryCollection * FFractureToolContext::GetFracturedGeometryCollection() const
```

AST · строки 46–46

```
46 Возвращает FracturedGeometryCollection
```

<a id="sym-219087"></a>

## FFractureToolContext::GetClusteredSelections

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 49 · prototype

```
TMap<int32,TArray<int32>> FFractureToolContext::GetClusteredSelections()
```

[Разбор связанной реализации](symbols-0220.md#sym-219054)

Комментарий исходника

```
Return selection in sibling groups
```

<a id="sym-219088"></a>

## FFractureToolContext::GetWorldBounds

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 51 · function

```
FBox FFractureToolContext::GetWorldBounds() const
```

Возвращает результат Bounds.TransformBy с аргументами Transform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает Bounds.TransformBy(Transform)
```

<a id="sym-219089"></a>

## FFractureToolContext::GetBounds

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 52 · function

```
FBox FFractureToolContext::GetBounds() const
```

AST · строки 52–52

```
52 Возвращает Bounds
```

<a id="sym-219090"></a>

## FFractureToolContext::SetBounds

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 53 · function

```
void FFractureToolContext::SetBounds(FBox & InBounds)
```

Выполняет присваивание Bounds из InBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в Bounds значение InBounds
```

<a id="sym-219091"></a>

## FFractureToolContext::GetSeed

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 54 · function

```
int32 FFractureToolContext::GetSeed() const
```

AST · строки 54–54

```
54 Возвращает RandomSeed
```

<a id="sym-219092"></a>

## FFractureToolContext::SetSeed

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 55 · function

```
void FFractureToolContext::SetSeed(int32 InSeed)
```

Выполняет присваивание RandomSeed из InSeed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–55

```
55 Записывает в RandomSeed значение InSeed
```

<a id="sym-219093"></a>

## FFractureToolContext::GetTransform

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 56 · function

```
FTransform FFractureToolContext::GetTransform() const
```

AST · строки 56–56

```
56 Возвращает Transform
```

<a id="sym-219094"></a>

## FFractureToolContext::IsValid

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 58 · function

```
bool FFractureToolContext::IsValid() const
```

AST · строки 58–58

```
58 Возвращает GeometryCollection.IsValid() && (SelectedBones.Num()>0)
```

<a id="sym-219095"></a>

## FFractureToolContext::GenerateGuids

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 60 · prototype

```
void FFractureToolContext::GenerateGuids(int32 StartIdx)
```

[Разбор связанной реализации](symbols-0220.md#sym-219053)

<a id="sym-219096"></a>

## FFractureToolContext::HasSelectedAncestor

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 63 · prototype

```
bool FFractureToolContext::HasSelectedAncestor(int32 Index) const
```

[Разбор связанной реализации](symbols-0220.md#sym-219068)

<a id="sym-219097"></a>

## FFractureToolContext::IsValidBone

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 64 · function

```
bool FFractureToolContext::IsValidBone(int32 Index) const
```

AST · строки 64–67

```
66 Возвращает Index >= 0 && Index < GeometryCollection->Parent.Num()
```

<a id="sym-219098"></a>

## FFractureToolContext::ConvertSelectionToLeafNodes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 68 · prototype

```
void FFractureToolContext::ConvertSelectionToLeafNodes(int32 Index,TArray<int32> & LeafSelection)
```

[Разбор связанной реализации](symbols-0220.md#sym-219056)

<a id="sym-219099"></a>

## FFractureToolContext::ConvertSelectionToRigidNodes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 69 · prototype

```
void FFractureToolContext::ConvertSelectionToRigidNodes(int32 Index,TArray<int32> & RigidSelection)
```

[Разбор связанной реализации](symbols-0220.md#sym-219062)

<a id="sym-219100"></a>

## FFractureToolContext::ConvertSelectionToEmbeddedGeometryNodes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolContext.h, строка 70 · prototype

```
void FFractureToolContext::ConvertSelectionToEmbeddedGeometryNodes(int32 Index,TArray<int32> & EmbeddedSelection)
```

[Разбор связанной реализации](symbols-0220.md#sym-219064)

<a id="sym-219101"></a>

## UFractureToolConvert::UFractureToolConvert

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.cpp, строка 37 · function

```
UFractureToolConvert::UFractureToolConvert(const FObjectInitializer & ObjInit)
```

AST · строки 37–44

```
38 Инициализирует — : Super(ObjInit)
40 Записывает в ConvertSettings значение NewObject<UFractureConvertSettings>(GetTransientPackage(), UFractureConvertSettings::StaticClass())
41 Записывает в ConvertSettings->OwnerTool значение this
42 Записывает в ReimportSettings значение NewObject<UFractureReimportSettings>(GetTransientPackage(), UFractureReimportSettings::StaticClass())
43 Записывает в ReimportSettings->OwnerTool значение this
```

<a id="sym-219102"></a>

## UFractureToolConvert::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.cpp, строка 46 · function

```
bool UFractureToolConvert::CanExecute() const
```

AST · строки 46–54

```
48 Если (!IsGeometryCollectionSelected())
50   Возвращает false
53 Возвращает true
```

<a id="sym-219103"></a>

## UFractureToolConvert::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.cpp, строка 56 · function

```
FText UFractureToolConvert::GetDisplayText() const
```

AST · строки 56–59

```
58 Возвращает FText(LOCTEXT("FractureToolConvert", "Convert to Static Mesh"))
```

<a id="sym-219104"></a>

## UFractureToolConvert::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.cpp, строка 61 · function

```
FText UFractureToolConvert::GetTooltipText() const
```

AST · строки 61–64

```
63 Возвращает FText(LOCTEXT("FractureToolConvertTooltip", "This converts fracture geometry to static meshes."))
```

<a id="sym-219105"></a>

## UFractureToolConvert::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.cpp, строка 66 · function

```
FSlateIcon UFractureToolConvert::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.ToMesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.ToMesh")
```

<a id="sym-219106"></a>

## UFractureToolConvert::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.cpp, строка 71 · function

```
void UFractureToolConvert::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 71–75

```
73 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "ToMesh", "ToMesh", "Convert selected geometry to static meshes.", EUserInterfaceActionType::ToggleButton, FInputChord())
74 Записывает в BindingContext->ConvertToMesh значение UICommandInfo
```

<a id="sym-219107"></a>

## UFractureToolConvert::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.cpp, строка 77 · function

```
TArray<UObject * > UFractureToolConvert::GetSettingsObjects() const
```

AST · строки 77–83

```
79 Объявляет — TArray<UObject*> Settings;
80 Вызывает Settings.Add(ConvertSettings)
81 Вызывает Settings.Add(ReimportSettings)
82 Возвращает Settings
```

<a id="sym-219108"></a>

## UFractureToolConvert::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.cpp, строка 85 · function

```
void UFractureToolConvert::FractureContextChanged()
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-219109"></a>

## UFractureToolConvert::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.cpp, строка 89 · function

```
void UFractureToolConvert::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-219110"></a>

## UFractureToolConvert::PostEditChangeChainProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.cpp, строка 93 · function

```
void UFractureToolConvert::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 93–96

```
94 Пустое тело функции.
```

<a id="sym-219111"></a>

## UFractureToolConvert::GetFractureToolContexts

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.cpp, строка 98 · function

```
TArray<FFractureToolContext> UFractureToolConvert::GetFractureToolContexts() const
```

AST · строки 98–139

```
100 Объявляет — TArray<FFractureToolContext> Contexts;
103 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
104 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
106 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
108   Если (GeometryCollectionComponent->GetRestCollection())
111     Объявляет — FFractureToolContext FullSelection(GeometryCollectionComponent);
112     Вызывает FullSelection.ConvertSelectionToRigidNodes()
115     Объявляет — const TManagedArray<FTransform3f>& Transform = FullSelection.GetGeometryCollection()->Transform;
116     Объявляет — const TManagedArray<int32>& TransformToGeometryIndex = FullSelection.GetGeometryCollection()->TransformToGeometryIndex;
117     Объявляет — const TManagedArray<FBox>& BoundingBoxes = FullSelection.GetGeometryCollection()->BoundingBox;
119     Объявляет — TArray<FTransform> Transforms;
120     Вызывает GeometryCollectionAlgo::GlobalMatrices(Transform, FullSelection.GetGeometryCollection()->Parent, Transforms)
122     Объявляет — FBox Bounds(ForceInit);
123     Перебор — for (int32 BoneIndex : FullSelection.GetSelection())
125       Объявляет — int32 GeometryIndex = TransformToGeometryIndex[BoneIndex];
126       Если (GeometryIndex > INDEX_NONE)
128         Объявляет — FBox BoneBound = BoundingBoxes[GeometryIndex].TransformBy(Transforms[BoneIndex]);
129         Обновляет Bounds операцией += с BoneBound
132     Вызывает FullSelection.SetBounds(Bounds)
134     Вызывает Contexts.Add(FullSelection)
138 Возвращает Contexts
```

<a id="sym-219112"></a>

## UE::FractureToolConvertInternal::CreateMeshAsset

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.cpp, строка 146 · function

```
void UE::FractureToolConvertInternal::CreateMeshAsset(FGeometryCollection & Collection,const TManagedArray<FTransform> & BoneTransforms,const FTransform & CollectionToWorld,const TConstArrayView<UMaterialInterface * > & Materials,TConstArrayView<int32> Bones,UPackage * AssetPackage,FString UniqueAssetName,bool bCenterPivot,bool bPlaceInWorld,bool bSelectNewActors,bool bOddMaterialsAreInternal)
```

AST · строки 146–228

```
151 Объявляет — EObjectFlags Flags = EObjectFlags::RF_Public | EObjectFlags::RF_Standalone;
152 Объявляет — UStaticMesh* NewStaticMesh = NewObject<UStaticMesh>(AssetPackage, *UniqueAssetName, Flags);
155 Вызывает NewStaticMesh->SetNumSourceModels(1)
157 Записывает в NewStaticMesh->GetSourceModel(0).BuildSettings.bRecomputeNormals значение false
158 Записывает в NewStaticMesh->GetSourceModel(0).BuildSettings.bRecomputeTangents значение false
159 Записывает в NewStaticMesh->GetSourceModel(0).BuildSettings.bGenerateLightmapUVs значение false
161 Объявляет — FMeshDescription* OutputMeshDescription = NewStaticMesh->CreateMeshDescription(0);
163 Вызывает NewStaticMesh->CreateBodySetup()
164 Записывает в NewStaticMesh->GetBodySetup()->CollisionTraceFlag значение ECollisionTraceFlag::CTF_UseComplexAsSimple
166 Объявляет — TFunction<int32(int32, bool)> RemapMaterialIDs = nullptr;
167 Если (bOddMaterialsAreInternal)
169   Записывает в RemapMaterialIDs значение [](int32 InMatID, bool bIsInternal) { return InMatID * 2 + (int32)bIsInternal; }
175 Объявляет — FTransform BonesToCollection;
176 Вызывает ConvertToMeshDescription(*OutputMeshDescription, BonesToCollection, bCenterPivot, Collection, BoneTransforms, Bones, RemapMaterialIDs)
179 Объявляет — int AddMaterialCount = FMath::Max(1, Materials.Num());
180 Цикл — for (int MatIdx = 0; MatIdx < AddMaterialCount; MatIdx++)
182   Вызывает NewStaticMesh->GetStaticMaterials().Add(FStaticMaterial())
184 Цикл — for (int MatIdx = 0; MatIdx < Materials.Num(); MatIdx++)
186   Вызывает NewStaticMesh->SetMaterial(MatIdx, Materials[MatIdx])
189 Вызывает NewStaticMesh->CommitMeshDescription(0)
191 Записывает в NewStaticMesh->GetBodySetup()->CollisionTraceFlag значение ECollisionTraceFlag::CTF_UseComplexAsSimple
194 Если (bPlaceInWorld)
196   Объявляет — UWorld* TargetWorld = GEditor->GetEditorWorldContext().World();
197   Вызывает check(TargetWorld)
200   Объявляет — FRotator Rotation(0.0f, 0.0f, 0.0f);
201   Объявляет — FActorSpawnParameters SpawnInfo;
202   Объявляет — AStaticMeshActor* NewActor = TargetWorld->SpawnActor<AStaticMeshActor>(FVector::ZeroVector, Rotation, SpawnInfo);
203   Вызывает NewActor->SetActorLabel(*UniqueAssetName)
204   Вызывает NewActor->GetStaticMeshComponent()->SetStaticMesh(NewStaticMesh)
207   Вызывает NewActor->GetStaticMeshComponent()->RecreatePhysicsState()
209   Вызывает NewActor->GetStaticMeshComponent()->SetWorldTransform(CollectionToWorld * BonesToCollection)
211   Цикл — for (int MatIdx = 0; MatIdx < Materials.Num(); MatIdx++)
213     Вызывает NewActor->GetStaticMeshComponent()->SetMaterial(MatIdx, Materials[MatIdx])
216   Вызывает NewActor->MarkComponentsRenderStateDirty()
218   Если (bSelectNewActors)
220     Вызывает GEditor->SelectActor(NewActor, true, false, true, false)
224 Вызывает NewStaticMesh->PostEditChange()
226 Вызывает AssetPackage->MarkPackageDirty()
227 Вызывает FAssetRegistryModule::AssetCreated(AssetPackage)
```

<a id="sym-219113"></a>

## UE::FractureToolConvertInternal::CreateMeshAsset::__anonc5161e3f0102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.cpp, строка 170 · function

```
UE::FractureToolConvertInternal::CreateMeshAsset::__anonc5161e3f0102(int32 InMatID, bool bIsInternal)
```

Лямбда AST · строки 170–172

```
169 Захват лямбды — []
171 Возвращает InMatID * 2 + (int32)bIsInternal
```

<a id="sym-219114"></a>

## UE::FractureToolConvertInternal::ConvertAndSaveMeshes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.cpp, строка 231 · function

```
bool UE::FractureToolConvertInternal::ConvertAndSaveMeshes(FGeometryCollection & Collection,const TManagedArray<FTransform> & BoneTransforms,const FTransform & CollectionToWorld,const TConstArrayView<UMaterialInterface * > & Materials,TConstArrayView<int32> Bones,FString ObjectBaseName,const UObject * RelativeToAsset,bool bPromptToSave,bool bSaveCombined,bool bCenterPivots,bool bPlaceInWorld,bool bSelectNewActors,bool bOddMaterialsAreInternal)
```

AST · строки 231–328

```
237 Вызывает check(RelativeToAsset)
240 Объявляет — UPackage* AssetOuterPackage = CastChecked<UPackage>(RelativeToAsset->GetOuter());
241 Объявляет — FString AssetPackageName = AssetOuterPackage->GetName();
242 Объявляет — FString PackageFolderPath = FPackageName::GetLongPackagePath(AssetPackageName);
246 Если (bPromptToSave)
248   Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
250   Объявляет — FString UseDefaultAssetName = ObjectBaseName;
251   Объявляет — FString CurrentPath = PackageFolderPath;
253   Объявляет — FSaveAssetDialogConfig Config;
254   Записывает в Config.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
255   Записывает в Config.DefaultAssetName значение UseDefaultAssetName
256   Записывает в Config.DialogTitleOverride значение bSaveCombined ? LOCTEXT("GenerateBoneMeshAssetPathDialogWarningCombine", "Choose Folder Path and Base Name for Converted Mesh.") : LOCTEXT("GenerateBoneMeshAssetPathDialogWarningPerBone", "Choose Folder Path and Base Name for Converted Meshes. Bone index will be appended to each mesh.")
259   Записывает в Config.DefaultPath значение CurrentPath
260   Объявляет — FString SelectedPath = ContentBrowser.CreateModalSaveAssetDialog(Config);
262   Если (SelectedPath.IsEmpty() == false)
264     Записывает в PackageFolderPath значение FPaths::GetPath(SelectedPath)
265     Записывает в ObjectBaseName значение FPaths::GetBaseFilename(SelectedPath, true)
267   Иначе
269     Возвращает false
273 Объявляет — auto MakeUniquePackage = [&PackageFolderPath](FString BaseName, FString& UniqueAssetNameOut) -> UPackage* { // create new package FString UniquePackageName; FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools"); AssetToolsModule.Get().CreateUniqueAssetName(PackageFolderPath + TEXT("/") + BaseName, TEXT(""), UniquePackageName, UniqueAssetNameOut); return CreatePackage(*UniquePackageName); };
283 Объявляет — FScopedSlowTask ConvertTask(Bones.Num(), LOCTEXT("StartingConvert", "Converting geometry to static mesh"));
284 Вызывает ConvertTask.MakeDialog()
286 Если (bSelectNewActors)
288   Вызывает GEditor->SelectNone(false, true, false)
291 Объявляет — TArray<UPackage*> SavePackage;
292 Если (bSaveCombined)
294   Вызывает ConvertTask.EnterProgressFrame(Bones.Num())
295   Объявляет — FString UniqueAssetName;
296   Объявляет — UPackage* AssetPackage = MakeUniquePackage(ObjectBaseName, UniqueAssetName);
297   Вызывает SavePackage.Add(AssetPackage)
298   Вызывает CreateMeshAsset(Collection, BoneTransforms, CollectionToWorld, Materials, Bones, AssetPackage, UniqueAssetName, bCenterPivots, bPlaceInWorld, bSelectNewActors, bOddMaterialsAreInternal)
300 Иначе
302   Цикл — for (int SelIdx = 0; SelIdx < Bones.Num(); SelIdx++)
304     Вызывает ConvertTask.EnterProgressFrame(1)
306     Объявляет — int32 UseBone = Bones[SelIdx];
308     Объявляет — FString UseBaseName = FString::Printf(TEXT("%s_%d_"), *ObjectBaseName, UseBone);
310     Объявляет — FString UniqueAssetName;
311     Объявляет — UPackage* AssetPackage = MakeUniquePackage(UseBaseName, UniqueAssetName);
312     Вызывает SavePackage.Add(AssetPackage)
314     Объявляет — TArrayView<const int32> SingleBoneView(&UseBone, 1);
316     Вызывает CreateMeshAsset(Collection, BoneTransforms, CollectionToWorld, Materials, SingleBoneView, AssetPackage, UniqueAssetName, bCenterPivots, bPlaceInWorld, bSelectNewActors, bOddMaterialsAreInternal)
320 Если (bSelectNewActors)
322   Вызывает GEditor->NoteSelectionChange(true)
325 Вызывает FEditorFileUtils::PromptForCheckoutAndSave(SavePackage, true, true)
327 Возвращает true
```

<a id="sym-219115"></a>

## UE::FractureToolConvertInternal::ConvertAndSaveMeshes::__anonc5161e3f0202

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.cpp, строка 274 · function

```
UPackage * UE::FractureToolConvertInternal::ConvertAndSaveMeshes::__anonc5161e3f0202(FString BaseName, FString& UniqueAssetNameOut)
```

Лямбда AST · строки 274–281

```
273 Захват лямбды — [&PackageFolderPath]
276 Объявляет — FString UniquePackageName;
278 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
279 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(PackageFolderPath + TEXT("/") + BaseName, TEXT(""), UniquePackageName, UniqueAssetNameOut)
280 Возвращает CreatePackage(*UniquePackageName)
```

<a id="sym-219116"></a>

## UFractureToolConvert::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.cpp, строка 332 · function

```
int32 UFractureToolConvert::ExecuteFracture(const FFractureToolContext & FractureContext)
```

AST · строки 332–397

```
334 Если (FractureContext.IsValid())
336   Объявляет — FGeometryCollection& Collection = *FractureContext.GetGeometryCollection();
337   Объявляет — const TManagedArray<FTransform>& BoneTransforms = FractureContext.GetGeometryCollectionComponent()->RestTransforms;
339   Объявляет — FMeshDescription Mesh;
340   Объявляет — FTransform MeshTransform;
342   Объявляет — TArray<TObjectPtr<class UMaterialInterface>>& OverrideMaterials = FractureContext.GetGeometryCollectionComponent()->OverrideMaterials;
343   Объявляет — TArray<TObjectPtr<class UMaterialInterface>>& MainMaterials = FractureContext.GetFracturedGeometryCollection()->Materials;
345   Объявляет — int32 LastMaterialIdx = MainMaterials.Num() - 1;
347   Объявляет — int32 SkipLastMaterialOffset = 1;
348   Если (LastMaterialIdx >= 0)
350     Перебор — for (int32 UsedMaterialID : Collection.MaterialID)
352       Если (UsedMaterialID == LastMaterialIdx)
355         Записывает в SkipLastMaterialOffset значение 0
356         Выходит из ближайшего цикла или switch — break;
361   Объявляет — TArray<UMaterialInterface*> Materials;
362   Вызывает Materials.Reserve(MainMaterials.Num())
363   Цикл — for (int32 MatIdx = 0; MatIdx + SkipLastMaterialOffset < MainMaterials.Num(); MatIdx++)
365     Если (MatIdx < OverrideMaterials.Num() && OverrideMaterials[MatIdx])
367       Вызывает Materials.Add(OverrideMaterials[MatIdx].Get())
369     Иначе
371       Вызывает Materials.Add(MainMaterials[MatIdx].Get())
377   Если (ReimportSettings->bOddMaterialsAreInternal)
379     Объявляет — int32 RealMaterialNum = Materials.Num();
380     Вызывает Materials.SetNum(RealMaterialNum * 2)
381     Цикл — for (int32 MaterialIndex = RealMaterialNum - 1; MaterialIndex >= 0; --MaterialIndex)
383       Записывает в Materials[MaterialIndex * 2 + 1] значение Materials[MaterialIndex]
384       Записывает в Materials[MaterialIndex * 2] значение Materials[MaterialIndex]
389   Объявляет — FString BaseName = FString::Printf(TEXT("%s_SM"), *FractureContext.GetFracturedGeometryCollection()->GetName());
391   Вызывает UE::FractureToolConvertInternal::ConvertAndSaveMeshes(Collection, BoneTransforms, FractureContext.GetTransform(), Materials, FractureContext.GetSelection(), BaseName, FractureContext.GetFracturedGeometryCollection(), ConvertSettings->bPromptForBaseName, !ConvertSettings->bPerBone, ConvertSettings->bCenterPivots, ConvertSettings->bPlaceInWorld, ConvertSettings->bSelectNewActors, ReimportSettings->bOddMaterialsAreInternal)
396 Возвращает INDEX_NONE
```

<a id="sym-219117"></a>

## UFractureConvertSettings::UFractureConvertSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.h, строка 20 · function

```
UFractureConvertSettings::UFractureConvertSettings(const FObjectInitializer & ObjInit)
```

AST · строки 20–22

```
21 Инициализирует — : Super(ObjInit)
22 Пустое тело функции.
```

<a id="sym-219118"></a>

## UFractureToolConvert::UFractureToolConvert

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.h, строка 68 · prototype

```
UFractureToolConvert::UFractureToolConvert(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219101)

<a id="sym-219119"></a>

## UFractureToolConvert::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.h, строка 75 · prototype

```
FText UFractureToolConvert::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219103)

Комментарий исходника

```
This is the Text that will appear on the tool button to execute the tool *
```

<a id="sym-219120"></a>

## UFractureToolConvert::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.h, строка 76 · prototype

```
FText UFractureToolConvert::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219104)

<a id="sym-219121"></a>

## UFractureToolConvert::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.h, строка 78 · function

```
FText UFractureToolConvert::GetApplyText() const
```

AST · строки 78–78

```
78 Возвращает FText(NSLOCTEXT("FractureToolConvert", "ExecuteConvert", "Convert"))
```

<a id="sym-219122"></a>

## UFractureToolConvert::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.h, строка 79 · prototype

```
FSlateIcon UFractureToolConvert::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219105)

<a id="sym-219123"></a>

## UFractureToolConvert::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.h, строка 80 · prototype

```
void UFractureToolConvert::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219106)

<a id="sym-219124"></a>

## UFractureToolConvert::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.h, строка 81 · prototype

```
TArray<UObject * > UFractureToolConvert::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219107)

<a id="sym-219125"></a>

## UFractureToolConvert::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.h, строка 82 · prototype

```
void UFractureToolConvert::FractureContextChanged()
```

[Разбор связанной реализации](symbols-0220.md#sym-219108)

<a id="sym-219126"></a>

## UFractureToolConvert::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.h, строка 83 · prototype

```
void UFractureToolConvert::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0220.md#sym-219109)

<a id="sym-219127"></a>

## UFractureToolConvert::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.h, строка 85 · prototype

```
int32 UFractureToolConvert::ExecuteFracture(const FFractureToolContext & FractureContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219116)

Комментарий исходника

```
Executes function that generates new geometry. Returns the first new geometry index.
```

<a id="sym-219128"></a>

## UFractureToolConvert::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.h, строка 86 · prototype

```
bool UFractureToolConvert::CanExecute() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219102)

<a id="sym-219129"></a>

## UFractureToolConvert::ExecuteUpdatesShape

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.h, строка 87 · function

```
bool UFractureToolConvert::ExecuteUpdatesShape() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–90

```
89 Возвращает false
```

<a id="sym-219130"></a>

## UFractureToolConvert::PostEditChangeChainProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.h, строка 91 · prototype

```
void UFractureToolConvert::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0220.md#sym-219110)

<a id="sym-219131"></a>

## UFractureToolConvert::GetUICommandInfo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.h, строка 94 · prototype

```
const TSharedPtr<FUICommandInfo> & UFractureToolConvert::GetUICommandInfo() const
```

Комментарий исходника

```
Gets the UI command info for this command
```

<a id="sym-219132"></a>

## UFractureToolConvert::GetFractureToolContexts

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvert.h, строка 96 · prototype

```
TArray<FFractureToolContext> UFractureToolConvert::GetFractureToolContexts() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219111)

<a id="sym-219133"></a>

## UFractureConvexSettings::DeleteFromSelected

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 21 · function

```
void UFractureConvexSettings::DeleteFromSelected()
```

AST · строки 21–25

```
23 Объявляет — UFractureToolConvex* ConvexTool = Cast<UFractureToolConvex>(OwnerTool.Get());
24 Вызывает ConvexTool->DeleteConvexFromSelected()
```

<a id="sym-219134"></a>

## UFractureConvexSettings::ClearCustomConvex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 36 · function

```
void UFractureConvexSettings::ClearCustomConvex()
```

AST · строки 36–40

```
38 Объявляет — UFractureToolConvex* ConvexTool = Cast<UFractureToolConvex>(OwnerTool.Get());
39 Вызывает ConvexTool->ClearCustomConvex()
```

<a id="sym-219135"></a>

## UFractureConvexActions::SaveAsDefaults

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 42 · function

```
void UFractureConvexActions::SaveAsDefaults()
```

AST · строки 42–52

```
44 Объявляет — UFractureToolConvex* ConvexTool = Cast<UFractureToolConvex>(OwnerTool.Get());
45 Объявляет — UFractureModeSettings* ModeSettings = GetMutableDefault<UFractureModeSettings>();
46 Вызывает ModeSettings->Modify()
47 Записывает в ModeSettings->ConvexFractionAllowRemove значение ConvexTool->ConvexSettings->FractionAllowRemove
48 Записывает в ModeSettings->ConvexCanExceedFraction значение ConvexTool->ConvexSettings->CanExceedFraction
49 Записывает в ModeSettings->ConvexSimplificationDistanceThreshold значение ConvexTool->ConvexSettings->SimplificationDistanceThreshold
50 Записывает в ModeSettings->ConvexRemoveOverlaps значение ConvexTool->ConvexSettings->RemoveOverlaps
51 Записывает в ModeSettings->ConvexOverlapRemovalShrinkPercent значение ConvexTool->ConvexSettings->OverlapRemovalShrinkPercent
```

<a id="sym-219136"></a>

## UFractureConvexActions::SetFromDefaults

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 54 · function

```
void UFractureConvexActions::SetFromDefaults()
```

AST · строки 54–65

```
56 Объявляет — UFractureToolConvex* ConvexTool = Cast<UFractureToolConvex>(OwnerTool.Get());
57 Объявляет — const UFractureModeSettings* ModeSettings = GetDefault<UFractureModeSettings>();
58 Записывает в ConvexTool->ConvexSettings->FractionAllowRemove значение ModeSettings->ConvexFractionAllowRemove
59 Записывает в ConvexTool->ConvexSettings->CanExceedFraction значение ModeSettings->ConvexCanExceedFraction
60 Записывает в ConvexTool->ConvexSettings->SimplificationDistanceThreshold значение ModeSettings->ConvexSimplificationDistanceThreshold
61 Записывает в ConvexTool->ConvexSettings->RemoveOverlaps значение ModeSettings->ConvexRemoveOverlaps
62 Записывает в ConvexTool->ConvexSettings->OverlapRemovalShrinkPercent значение ModeSettings->ConvexOverlapRemovalShrinkPercent
64 Вызывает ConvexTool->NotifyOfPropertyChangeByTool(this)
```

<a id="sym-219137"></a>

## UFractureToolConvex::DeleteConvexFromSelected

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 67 · function

```
void UFractureToolConvex::DeleteConvexFromSelected()
```

AST · строки 67–102

```
69 Объявляет — TArray<FFractureToolContext> FractureContexts = GetFractureToolContexts();
71 Перебор — for (const FFractureToolContext& FractureContext : FractureContexts)
73   Объявляет — FGeometryCollection& Collection = *FractureContext.GetGeometryCollection();
75   Если (!Collection.HasAttribute(FGeometryCollection::ConvexHullAttribute, FGeometryCollection::ConvexGroup) || !Collection.HasAttribute("TransformToConvexIndices", FGeometryCollection::TransformGroup))
78     Переходит к следующей итерации — continue;
84   Объявляет — TManagedArray<int32>& HasCustomConvex = *FGeometryCollectionConvexUtility::GetCustomConvexFlags(&Collection, true);
86   Объявляет — FGeometryCollectionEdit CollectionEdit(FractureContext.GetGeometryCollectionComponent(), GeometryCollection::EEditUpdate::Rest, true /*bShapeIsUnchanged -- use to skip re-generating convexes, because we directly update them */);
88   Объявляет — TArray<int32> TransformsToClear;
89   Перебор — for (int32 TransformIdx : FractureContext.GetSelection())
91     Если (Collection.SimulationType[TransformIdx] == FGeometryCollection::ESimulationTypes::FST_Clustered)
93       Вызывает TransformsToClear.Add(TransformIdx)
94       Записывает в HasCustomConvex[TransformIdx] значение 1
97   Вызывает TransformsToClear.Sort()
98   Вызывает FGeometryCollectionConvexUtility::RemoveConvexHulls(&Collection, TransformsToClear)
101 Вызывает FractureContextChanged()
```

<a id="sym-219138"></a>

## UFractureToolConvex::PromoteChildren

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 104 · function

```
void UFractureToolConvex::PromoteChildren()
```

AST · строки 104–130

```
106 Объявляет — TArray<FFractureToolContext> FractureContexts = GetFractureToolContexts();
108 Перебор — for (FFractureToolContext& FractureContext : FractureContexts)
110   Объявляет — FGeometryCollection& Collection = *FractureContext.GetGeometryCollection();
112   Если (!Collection.HasAttribute(FGeometryCollection::ConvexHullAttribute, FGeometryCollection::ConvexGroup) || !Collection.HasAttribute("TransformToConvexIndices", FGeometryCollection::TransformGroup))
115     Переходит к следующей итерации — continue;
121   Вызывает FGeometryCollectionConvexUtility::GetCustomConvexFlags(FractureContext.GetGeometryCollection().Get(), true)
123   Объявляет — FGeometryCollectionEdit CollectionEdit(FractureContext.GetGeometryCollectionComponent(), GeometryCollection::EEditUpdate::Rest, true /*bShapeIsUnchanged -- use to skip re-generating convexes, because we directly update them */);
125   Объявляет — TArray<int32> SelectedTransforms = FractureContext.GetSelection();
126   Вызывает FGeometryCollectionConvexUtility::CopyChildConvexes(&Collection, SelectedTransforms, &Collection, SelectedTransforms, false)
129 Вызывает FractureContextChanged()
```

<a id="sym-219139"></a>

## UFractureToolConvex::ClearCustomConvex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 132 · function

```
void UFractureToolConvex::ClearCustomConvex()
```

AST · строки 132–180

```
134 Объявляет — TArray<FFractureToolContext> FractureContexts = GetFractureToolContexts();
136 Объявляет — bool bAnyChanged = false;
137 Перебор — for (FFractureToolContext& FractureContext : FractureContexts)
139   Объявляет — bool bHasChanged = false;
141   Объявляет — TManagedArray<int32>* HasCustomConvex = FGeometryCollectionConvexUtility::GetCustomConvexFlags(FractureContext.GetGeometryCollection().Get(), false);
142   Если (!HasCustomConvex)
144     Переходит к следующей итерации — continue;
147   Объявляет — FGeometryCollectionEdit CollectionEdit(FractureContext.GetGeometryCollectionComponent(), GeometryCollection::EEditUpdate::Rest);
149   Объявляет — FGeometryCollection& Collection = *FractureContext.GetGeometryCollection();
150   Перебор — for (int32 TransformIdx : FractureContext.GetSelection())
152     Если ((*HasCustomConvex)[TransformIdx])
154       Записывает в bAnyChanged значение bHasChanged = true
155       Записывает в (*HasCustomConvex)[TransformIdx] значение false
159   Если (bHasChanged)
161     Объявляет — bool bAllFalse = true;
162     Цикл — for (int32 TransformIdx = 0; bAllFalse && TransformIdx < HasCustomConvex->Num(); TransformIdx++)
164       Если ((*HasCustomConvex)[TransformIdx])
166         Записывает в bAllFalse значение false
169     Если (bAllFalse)
171       Вызывает Collection.RemoveAttribute("HasCustomConvex", FTransformCollection::TransformGroup)
176 Если (bAnyChanged)
178   Вызывает FractureContextChanged()
```

<a id="sym-219140"></a>

## UFractureToolConvex::UFractureToolConvex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 182 · function

```
UFractureToolConvex::UFractureToolConvex(const FObjectInitializer & ObjInit)
```

AST · строки 182–189

```
183 Инициализирует — : Super(ObjInit)
185 Записывает в ConvexSettings значение NewObject<UFractureConvexSettings>(GetTransientPackage(), UFractureConvexSettings::StaticClass())
186 Записывает в ConvexSettings->OwnerTool значение this
187 Записывает в ConvexActions значение NewObject<UFractureConvexActions>(GetTransientPackage(), UFractureConvexActions::StaticClass())
188 Записывает в ConvexActions->OwnerTool значение this
```

<a id="sym-219141"></a>

## UFractureToolConvex::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 191 · function

```
bool UFractureToolConvex::CanExecute() const
```

AST · строки 191–199

```
193 Если (!IsGeometryCollectionSelected())
195   Возвращает false
198 Возвращает true
```

<a id="sym-219142"></a>

## UFractureToolConvex::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 201 · function

```
FText UFractureToolConvex::GetDisplayText() const
```

AST · строки 201–204

```
203 Возвращает FText(LOCTEXT("FractureToolConvex", "Update Convex Collision Volumes"))
```

<a id="sym-219143"></a>

## UFractureToolConvex::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 206 · function

```
FText UFractureToolConvex::GetTooltipText() const
```

AST · строки 206–209

```
208 Возвращает FText(LOCTEXT("FractureToolConvexTooltip", "This tool visualizes and updates settings for convex hull generation on the geometry collections"))
```

<a id="sym-219144"></a>

## UFractureToolConvex::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 211 · function

```
FSlateIcon UFractureToolConvex::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.Convex". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.Convex")
```

<a id="sym-219145"></a>

## UFractureToolConvex::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 216 · function

```
void UFractureToolConvex::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 216–220

```
218 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "Convex", "Convex", "Update (and visualize) a hierarchy of non-overlapping convex collision volumes for the bones of geometry collections.", EUserInterfaceActionType::ToggleButton, FInputChord())
219 Записывает в BindingContext->MakeConvex значение UICommandInfo
```

<a id="sym-219146"></a>

## UFractureToolConvex::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 222 · function

```
TArray<UObject * > UFractureToolConvex::GetSettingsObjects() const
```

AST · строки 222–228

```
224 Объявляет — TArray<UObject*> Settings;
225 Вызывает Settings.Add(ConvexSettings)
226 Вызывает Settings.Add(ConvexActions)
227 Возвращает Settings
```

<a id="sym-219147"></a>

## UFractureToolConvex::AddConvexHullVizualizationData

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 230 · function

```
void UFractureToolConvex::AddConvexHullVizualizationData(const Chaos::FConvex & ConvexHull,const FTransform & WorldSpaceTransform,bool bIsCustom,bool bIsUnionOfHulls)
```

AST · строки 230–249

```
232 Объявляет — int32 HullPtsStart = HullPoints.Num();
233 Перебор — for (Chaos::FVec3 Pt : ConvexHull.GetVertices())
235   Вызывает HullPoints.Add(WorldSpaceTransform.TransformPosition(Pt))
237 Объявляет — int32 NumPlanes = ConvexHull.NumPlanes();
238 Объявляет — const Chaos::FConvexStructureData& HullData = ConvexHull.GetStructureData();
239 Цикл — for (int PlaneIdx = 0; PlaneIdx < NumPlanes; PlaneIdx++)
241   Объявляет — int32 NumPlaneVerts = HullData.NumPlaneVertices(PlaneIdx);
242   Цикл — for (int32 PlaneVertexIdx = 0; PlaneVertexIdx < NumPlaneVerts; PlaneVertexIdx++)
244     Объявляет — int32 V0 = HullPtsStart + HullData.GetPlaneVertex(PlaneIdx, PlaneVertexIdx);
245     Объявляет — int32 V1 = HullPtsStart + HullData.GetPlaneVertex(PlaneIdx, (PlaneVertexIdx + 1) % NumPlaneVerts);
246     Вызывает HullEdges.Add({ V0, V1, bIsCustom, bIsUnionOfHulls })
```

<a id="sym-219148"></a>

## UFractureToolConvex::AddVisualizationData

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 251 · function

```
void UFractureToolConvex::AddVisualizationData(FGeometryCollection & Collection,const FTransform & OuterTransform,int32 TransformIdx,bool bUseExternalCollision,bool bIsUnionOfHulls)
```

AST · строки 251–290

```
253 Объявляет — const TManagedArray<int32>* HasCustomConvex = FGeometryCollectionConvexUtility::GetCustomConvexFlags(&Collection, false);
254 Объявляет — const TManagedArray<TSet<int32>>* TransformToConvexIndices = Collection.FindAttribute<TSet<int32>>("TransformToConvexIndices", FTransformCollection::TransformGroup);
255 Объявляет — const TManagedArray<Chaos::FConvexPtr>* ConvexHull = Collection.FindAttribute<Chaos::FConvexPtr>(FGeometryCollection::ConvexHullAttribute, FGeometryCollection::ConvexGroup);
256 Объявляет — const TManagedArray<Chaos::FImplicitObjectPtr>* ExternalCollisions = Collection.FindAttribute<Chaos::FImplicitObjectPtr>(FGeometryCollection::ExternalCollisionsAttribute, FGeometryCollection::TransformGroup);
258 Объявляет — const FTransform ComponentSpaceTransform = GeometryCollectionAlgo::GlobalMatrix(Collection.Transform, Collection.Parent, TransformIdx);
259 Объявляет — const FTransform WorldSpaceTransform = ComponentSpaceTransform * OuterTransform;
261 Объявляет — const bool bHasAnyConvex = TransformToConvexIndices && ConvexHull && ((*TransformToConvexIndices)[TransformIdx].Num() > 0);
262 Объявляет — const bool bIsCustom = bHasAnyConvex && (HasCustomConvex ? bool((*HasCustomConvex)[TransformIdx]) : false);
263 Объявляет — const bool bHasExternalCollision = ExternalCollisions && ((*ExternalCollisions)[TransformIdx].IsValid());
266 Если (bHasExternalCollision && bUseExternalCollision)
268   Объявляет — TArray<FGeometryCollectionConvexUtility::FTransformedConvex> ExternalHulls;
269   Вызывает FGeometryCollectionConvexUtility::ConvertImplicitToConvexArray(*(*ExternalCollisions)[TransformIdx], WorldSpaceTransform, ExternalHulls)
270   Перебор — for (const FGeometryCollectionConvexUtility::FTransformedConvex& ExternalHull : ExternalHulls)
272     Вызывает AddConvexHullVizualizationData(*ExternalHull.Convex, ExternalHull.Transform, bIsCustom, bIsUnionOfHulls)
275 Иначе
275   Если (bHasAnyConvex)
277     Перебор — for (int32 ConvexIdx : (*TransformToConvexIndices)[TransformIdx])
279       Вызывает AddConvexHullVizualizationData(*(*ConvexHull)[ConvexIdx], WorldSpaceTransform, bIsCustom, bIsUnionOfHulls)
282   Иначе
285     Перебор — for (int32 ChildTransformIndex : Collection.Children[TransformIdx])
287       Вызывает AddVisualizationData(Collection, OuterTransform, ChildTransformIndex, bUseExternalCollision, /* bIsUnionOfHulls */ true)
```

<a id="sym-219149"></a>

## UFractureToolConvex::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 292 · function

```
void UFractureToolConvex::FractureContextChanged()
```

AST · строки 292–322

```
294 Объявляет — TArray<FFractureToolContext> FractureContexts = GetFractureToolContexts();
296 Вызывает ClearVisualizations()
298 Объявляет — const UFractureSettings* FractureSettings = GetDefault<UFractureSettings>();
300 Перебор — for (FFractureToolContext& FractureContext : FractureContexts)
302   Если (UGeometryCollection* RestCollection = FractureContext.GetFracturedGeometryCollection())
304     Объявляет — FGeometryCollection& Collection = *FractureContext.GetGeometryCollection();
306     Объявляет — const int32 CollectionIdx = VisualizedCollections.Add(FractureContext.GetGeometryCollectionComponent());
309     Объявляет — const FTransform OuterTransform = FractureContext.GetGeometryCollectionComponent()->GetComponentTransform();
311     Вызывает FractureContext.ConvertSelectionToLevel(FractureSettings->FractureLevel, true /*Auto-select children at the target level*/, false /*Don't auto-select parents*/)
314     Перебор — for (int32 TransformIdx : FractureContext.GetSelection())
316       Вызывает EdgesMappings.AddMapping(CollectionIdx, TransformIdx, HullEdges.Num())
318       Вызывает AddVisualizationData(Collection, OuterTransform, TransformIdx, RestCollection->bImportCollisionFromSource)
```

<a id="sym-219150"></a>

## UFractureToolConvex::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 324 · function

```
void UFractureToolConvex::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 324–338

```
326 Объявляет — const bool bCaptureSeeThroughLines = ConvexSettings->bSeeThroughLines;
327 Объявляет — const float CaptureLineThickness = ConvexSettings->LineThickness;
328 Вызывает EnumerateVisualizationMapping(EdgesMappings, HullEdges.Num(), [&](int32 Idx, FVector ExplodedVector) { const FEdgeVisInfo& Edge = HullEdges[Idx]; FVector P1 = HullPoints[Edge.A] + ExplodedVector; FVector P2 = HullPoints[Edge.B] + ExplodedVector; FLinearColor Color = FLinearColor::Blue; if (Edge.bIsCustom) { Color = FLinearColor(1, 0, 1); /* purple */ } if (Edge.bIsUnion) { Color = FLinearColor::Red; } PDI->DrawLine(P1, P2, Color, bCaptureSeeThroughLines? SDPG_Foreground: SDPG_World, CaptureLineThickness, 0.005f); })
```

<a id="sym-219151"></a>

## UFractureToolConvex::Render::__anon6b1933910102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 329 · function

```
UFractureToolConvex::Render::__anon6b1933910102(int32 Idx, FVector ExplodedVector)
```

Лямбда AST · строки 329–337

```
328 Захват лямбды — [&]
330 Объявляет — const FEdgeVisInfo& Edge = HullEdges[Idx];
331 Объявляет — FVector P1 = HullPoints[Edge.A] + ExplodedVector;
332 Объявляет — FVector P2 = HullPoints[Edge.B] + ExplodedVector;
333 Объявляет — FLinearColor Color = FLinearColor::Blue;
334 Если (Edge.bIsCustom)
334   Записывает в Color значение FLinearColor(1, 0, 1)
335 Если (Edge.bIsUnion)
335   Записывает в Color значение FLinearColor::Red
336 Вызывает PDI->DrawLine(P1, P2, Color, bCaptureSeeThroughLines? SDPG_Foreground: SDPG_World, CaptureLineThickness, 0.005f)
```

<a id="sym-219152"></a>

## UFractureToolConvex::PostEditChangeChainProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 340 · function

```
void UFractureToolConvex::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 340–343

```
341 Пустое тело функции.
```

<a id="sym-219153"></a>

## UFractureToolConvex::GetFractureToolContexts

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 345 · function

```
TArray<FFractureToolContext> UFractureToolConvex::GetFractureToolContexts() const
```

AST · строки 345–362

```
347 Объявляет — TArray<FFractureToolContext> Contexts;
350 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
351 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
353 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
356   Объявляет — FFractureToolContext FullSelection(GeometryCollectionComponent);
358   Вызывает Contexts.Add(FullSelection)
361 Возвращает Contexts
```

<a id="sym-219154"></a>

## UFractureToolConvex::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 364 · function

```
int32 UFractureToolConvex::ExecuteFracture(const FFractureToolContext & FractureContext)
```

AST · строки 364–378

```
366 Если (FractureContext.GetGeometryCollection().IsValid())
368   Объявляет — FGeometryCollectionConvexPropertiesInterface::FConvexCreationProperties Properties = FractureContext.GetGeometryCollection()->GetConvexProperties();
369   Записывает в Properties.FractionRemove значение ConvexSettings->FractionAllowRemove
370   Записывает в Properties.SimplificationThreshold значение ConvexSettings->SimplificationDistanceThreshold
371   Записывает в Properties.CanExceedFraction значение ConvexSettings->CanExceedFraction
372   Записывает в Properties.RemoveOverlaps значение ConvexSettings->RemoveOverlaps
373   Записывает в Properties.OverlapRemovalShrinkPercent значение ConvexSettings->OverlapRemovalShrinkPercent
374   Вызывает FractureContext.GetGeometryCollection()->SetConvexProperties(Properties)
377 Возвращает INDEX_NONE
```

<a id="sym-219155"></a>

## UFractureToolConvex::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.cpp, строка 380 · function

```
void UFractureToolConvex::Setup(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 380–387

```
382 Вызывает Super::Setup(InToolkit)
383 Если (InToolkit.IsValid())
385   Вызывает InToolkit.Pin()->SetOutlinerColumnMode(EOutlinerColumnMode::Collision)
```

<a id="sym-219156"></a>

## UFractureConvexSettings::UFractureConvexSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 21 · function

```
UFractureConvexSettings::UFractureConvexSettings(const FObjectInitializer & ObjInit)
```

AST · строки 21–23

```
22 Инициализирует — : Super(ObjInit)
23 Пустое тело функции.
```

<a id="sym-219157"></a>

## UFractureConvexSettings::DeleteFromSelected

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 47 · prototype

```
void UFractureConvexSettings::DeleteFromSelected()
```

[Разбор связанной реализации](symbols-0220.md#sym-219133)

Комментарий исходника

```
Delete convex hulls from selected clusters.  Does not affect hulls on leaves.
```

<a id="sym-219158"></a>

## UFractureConvexSettings::ClearCustomConvex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 66 · prototype

```
void UFractureConvexSettings::ClearCustomConvex()
```

[Разбор связанной реализации](symbols-0220.md#sym-219134)

Комментарий исходника

```
Clear any manual adjustments to convex hulls on the selected bones
```

<a id="sym-219159"></a>

## UFractureConvexActions::UFractureConvexActions

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 80 · function

```
UFractureConvexActions::UFractureConvexActions(const FObjectInitializer & ObjInit)
```

AST · строки 80–82

```
81 Инициализирует — : Super(ObjInit)
82 Пустое тело функции.
```

<a id="sym-219160"></a>

## UFractureConvexActions::SaveAsDefaults

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 86 · prototype

```
void UFractureConvexActions::SaveAsDefaults()
```

[Разбор связанной реализации](symbols-0220.md#sym-219135)

Комментарий исходника

```
Save settings as project defaults, to be used for all new geometry collections
```

<a id="sym-219161"></a>

## UFractureConvexActions::SetFromDefaults

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 90 · prototype

```
void UFractureConvexActions::SetFromDefaults()
```

[Разбор связанной реализации](symbols-0220.md#sym-219136)

Комментарий исходника

```
Set settings from current project defaults
```

<a id="sym-219162"></a>

## UFractureToolConvex::UFractureToolConvex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 102 · prototype

```
UFractureToolConvex::UFractureToolConvex(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219140)

<a id="sym-219163"></a>

## UFractureToolConvex::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 109 · prototype

```
FText UFractureToolConvex::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219142)

Комментарий исходника

```
This is the Text that will appear on the tool button to execute the tool *
```

<a id="sym-219164"></a>

## UFractureToolConvex::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 110 · prototype

```
FText UFractureToolConvex::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219143)

<a id="sym-219165"></a>

## UFractureToolConvex::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 112 · function

```
FText UFractureToolConvex::GetApplyText() const
```

AST · строки 112–112

```
112 Возвращает FText(NSLOCTEXT("Convex", "ExecuteConvex", "Update Convex Hulls"))
```

<a id="sym-219166"></a>

## UFractureToolConvex::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 113 · prototype

```
FSlateIcon UFractureToolConvex::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219144)

<a id="sym-219167"></a>

## UFractureToolConvex::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 114 · prototype

```
void UFractureToolConvex::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219145)

<a id="sym-219168"></a>

## UFractureToolConvex::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 115 · prototype

```
TArray<UObject * > UFractureToolConvex::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219146)

<a id="sym-219169"></a>

## UFractureToolConvex::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 116 · prototype

```
void UFractureToolConvex::FractureContextChanged()
```

[Разбор связанной реализации](symbols-0220.md#sym-219149)

<a id="sym-219170"></a>

## UFractureToolConvex::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 117 · prototype

```
void UFractureToolConvex::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0220.md#sym-219150)

<a id="sym-219171"></a>

## UFractureToolConvex::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 119 · prototype

```
int32 UFractureToolConvex::ExecuteFracture(const FFractureToolContext & FractureContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219154)

Комментарий исходника

```
Executes function that generates new geometry. Returns the first new geometry index.
```

<a id="sym-219172"></a>

## UFractureToolConvex::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 120 · prototype

```
bool UFractureToolConvex::CanExecute() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219141)

<a id="sym-219173"></a>

## UFractureToolConvex::PostEditChangeChainProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 121 · prototype

```
void UFractureToolConvex::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0220.md#sym-219152)

<a id="sym-219174"></a>

## UFractureToolConvex::GetUICommandInfo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 124 · prototype

```
const TSharedPtr<FUICommandInfo> & UFractureToolConvex::GetUICommandInfo() const
```

Комментарий исходника

```
Gets the UI command info for this command
```

<a id="sym-219175"></a>

## UFractureToolConvex::GetFractureToolContexts

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 126 · prototype

```
TArray<FFractureToolContext> UFractureToolConvex::GetFractureToolContexts() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219153)

<a id="sym-219176"></a>

## UFractureToolConvex::DeleteConvexFromSelected

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 128 · prototype

```
void UFractureToolConvex::DeleteConvexFromSelected()
```

[Разбор связанной реализации](symbols-0220.md#sym-219137)

<a id="sym-219177"></a>

## UFractureToolConvex::PromoteChildren

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 129 · prototype

```
void UFractureToolConvex::PromoteChildren()
```

[Разбор связанной реализации](symbols-0220.md#sym-219138)

<a id="sym-219178"></a>

## UFractureToolConvex::ClearCustomConvex

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 130 · prototype

```
void UFractureToolConvex::ClearCustomConvex()
```

[Разбор связанной реализации](symbols-0220.md#sym-219139)

<a id="sym-219179"></a>

## UFractureToolConvex::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 132 · prototype

```
void UFractureToolConvex::Setup(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219155)

<a id="sym-219180"></a>

## UFractureToolConvex::ClearVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 143 · function

```
void UFractureToolConvex::ClearVisualizations()
```

AST · строки 143–149

```
145 Вызывает Super::ClearVisualizations()
146 Вызывает HullPoints.Empty()
147 Вызывает HullEdges.Empty()
148 Вызывает EdgesMappings.Empty()
```

<a id="sym-219181"></a>

## UFractureToolConvex::AddConvexHullVizualizationData

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 151 · prototype

```
void UFractureToolConvex::AddConvexHullVizualizationData(const Chaos::FConvex & ConvexHull,const FTransform & WorldSpaceTransform,bool bIsCustom,bool bIsUnionOfHulls)
```

[Разбор связанной реализации](symbols-0220.md#sym-219147)

<a id="sym-219182"></a>

## UFractureToolConvex::AddVisualizationData

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolConvex.h, строка 152 · prototype

```
void UFractureToolConvex::AddVisualizationData(FGeometryCollection & Collection,const FTransform & OuterTransform,int32 TransformIdx,bool bUseExternalCollision,bool bIsUnionOfHulls=false)
```

[Разбор связанной реализации](symbols-0220.md#sym-219148)

<a id="sym-219183"></a>

## UFractureCustomVoronoiSettings::FreezeLiveSites

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.cpp, строка 20 · function

```
void UFractureCustomVoronoiSettings::FreezeLiveSites()
```

AST · строки 20–25

```
22 Объявляет — UFractureToolCustomVoronoi* CustomVoronoiTool = CastChecked<UFractureToolCustomVoronoi>(OwnerTool);
23 Вызывает CustomVoronoiTool->FreezeLiveSites()
24 Вызывает CustomVoronoiTool->FractureContextChanged()
```

<a id="sym-219184"></a>

## UFractureCustomVoronoiSettings::ClearFrozenSites

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.cpp, строка 27 · function

```
void UFractureCustomVoronoiSettings::ClearFrozenSites()
```

AST · строки 27–32

```
29 Объявляет — UFractureToolCustomVoronoi* CustomVoronoiTool = CastChecked<UFractureToolCustomVoronoi>(OwnerTool);
30 Вызывает CustomVoronoiTool->ClearFrozenSites()
31 Вызывает CustomVoronoiTool->FractureContextChanged()
```

<a id="sym-219185"></a>

## UFractureCustomVoronoiSettings::UnfreezeSites

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.cpp, строка 34 · function

```
void UFractureCustomVoronoiSettings::UnfreezeSites()
```

AST · строки 34–39

```
36 Объявляет — UFractureToolCustomVoronoi* CustomVoronoiTool = CastChecked<UFractureToolCustomVoronoi>(OwnerTool);
37 Вызывает CustomVoronoiTool->UnfreezeSites()
38 Вызывает CustomVoronoiTool->FractureContextChanged()
```

<a id="sym-219186"></a>

## UFractureCustomVoronoiSettings::RegenerateLiveSites

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.cpp, строка 41 · function

```
void UFractureCustomVoronoiSettings::RegenerateLiveSites()
```

AST · строки 41–46

```
43 Объявляет — UFractureToolCustomVoronoi* CustomVoronoiTool = CastChecked<UFractureToolCustomVoronoi>(OwnerTool);
44 Вызывает CustomVoronoiTool->ClearLiveSites()
45 Вызывает CustomVoronoiTool->FractureContextChanged()
```

<a id="sym-219187"></a>

## UFractureCustomVoronoiSettings::PostEditChangeChainProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.cpp, строка 49 · function

```
void UFractureCustomVoronoiSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 49–54

```
51 Вызывает RegenerateLiveSites()
53 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-219188"></a>

## UFractureToolCustomVoronoi::UFractureToolCustomVoronoi

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.cpp, строка 58 · function

```
UFractureToolCustomVoronoi::UFractureToolCustomVoronoi(const FObjectInitializer & ObjInit)
```

AST · строки 58–65

```
59 Инициализирует — : Super(ObjInit)
61 Записывает в CustomVoronoiSettings значение NewObject<UFractureCustomVoronoiSettings>(GetTransientPackage(), UFractureCustomVoronoiSettings::StaticClass())
62 Записывает в CustomVoronoiSettings->OwnerTool значение this
63 Записывает в GizmoSettings значение NewObject<UFractureTransformGizmoSettings>(GetTransientPackage(), UFractureTransformGizmoSettings::StaticClass())
64 Записывает в GizmoSettings->OwnerTool значение this
```

<a id="sym-219189"></a>

## UFractureToolCustomVoronoi::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.cpp, строка 67 · function

```
void UFractureToolCustomVoronoi::Setup(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 67–79

```
69 Вызывает Super::Setup(InToolkit)
70 Вызывает GizmoSettings->Setup(this, ETransformGizmoSubElements::FullTranslateRotateScale)
72 Вызывает GizmoSettings->TransformGizmo->SetDisallowNegativeScaling(true)
74 Вызывает GizmoSettings->TransformGizmo->SetIsNonUniformScaleAllowedFunction([]() { return true; })
78 Записывает в GizmoSettings->bShowUseGizmoOption значение false
```

<a id="sym-219190"></a>

## UFractureToolCustomVoronoi::Setup::__anone7bc37050102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.cpp, строка 74 · function

```
UFractureToolCustomVoronoi::Setup::__anone7bc37050102()
```

Лямбда AST · строки 74–76

```
74 Захват лямбды — []
75 Возвращает true
```

<a id="sym-219191"></a>

## UFractureToolCustomVoronoi::Shutdown

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.cpp, строка 82 · function

```
void UFractureToolCustomVoronoi::Shutdown()
```

AST · строки 82–86

```
84 Вызывает Super::Shutdown()
85 Вызывает GizmoSettings->Shutdown()
```

<a id="sym-219192"></a>

## UFractureToolCustomVoronoi::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.cpp, строка 88 · function

```
FText UFractureToolCustomVoronoi::GetDisplayText() const
```

AST · строки 88–91

```
90 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolCustomVoronoi", "Custom Voronoi Fracture"))
```

<a id="sym-219193"></a>

## UFractureToolCustomVoronoi::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.cpp, строка 93 · function

```
FText UFractureToolCustomVoronoi::GetTooltipText() const
```

AST · строки 93–96

```
95 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolCustomVoronoiTooltip", "Custom Voronoi Fracture creates Voronoi cells from a customizable distribution of points, which you can transform and layer.  Click the Fracture Button to commit the fracture to the geometry collection."))
```

<a id="sym-219194"></a>

## UFractureToolCustomVoronoi::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.cpp, строка 98 · function

```
FSlateIcon UFractureToolCustomVoronoi::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.CustomVoronoi". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.CustomVoronoi")
```

<a id="sym-219195"></a>

## UFractureToolCustomVoronoi::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.cpp, строка 103 · function

```
void UFractureToolCustomVoronoi::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 103–107

```
105 Вызывает UI_COMMAND_EXT( BindingContext, UICommandInfo, "CustomVoronoi", "Custom", "Fracture with a customizable Voronoi diagram. Transform and layer arrangements of Voronoi sites to design your own fracture pattern.", EUserInterfaceActionType::ToggleButton, FInputChord() )
106 Записывает в BindingContext->CustomVoronoi значение UICommandInfo
```

<a id="sym-219196"></a>

## UFractureToolCustomVoronoi::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.cpp, строка 109 · function

```
TArray<UObject * > UFractureToolCustomVoronoi::GetSettingsObjects() const
```

AST · строки 109–117

```
111 Объявляет — TArray<UObject*> Settings;
112 Вызывает Settings.Add(CustomVoronoiSettings)
113 Вызывает Settings.Add(GizmoSettings)
114 Вызывает Settings.Add(CutterSettings)
115 Вызывает Settings.Add(CollisionSettings)
116 Возвращает Settings
```

<a id="sym-219197"></a>

## UFractureToolCustomVoronoi::GenerateLivePattern

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.cpp, строка 119 · function

```
void UFractureToolCustomVoronoi::GenerateLivePattern(const TArray<FFractureToolContext> & FractureContexts,int32 RandomSeed)
```

AST · строки 119–411

```
121 Если (!ensure(CombinedWorldBounds.IsValid))
123   Завершает вызов без значения
126 Если (!ensure(LiveSites.Num() == 0))
128   Вызывает LiveSites.Empty()
131 Объявляет — FRandomStream RandStream(RandomSeed);
133 Объявляет — FBox& Bounds = CombinedWorldBounds;
134 Объявляет — TArray<FVector>& Sites = LiveSites;
135 Объявляет — TArray<float> ImportanceWeights;
136 Объявляет — bool bUseOrderedSkip = CustomVoronoiSettings->SkipFraction > 0 && (CustomVoronoiSettings->SkipMode == EDownsamplingMode::UniformSpacing || CustomVoronoiSettings->SkipMode == EDownsamplingMode::KeepSharp);
139 Объявляет — const FVector Extent(Bounds.Max - Bounds.Min);
140 Объявляет — int32 NumSites = CustomVoronoiSettings->SitesToAdd;
142 Объявляет — FTransform GizmoTransform = GetGizmoTransform();
144 Если (CustomVoronoiSettings->VoronoiPattern == EVoronoiPattern::Uniform)
147   Цикл — for (int32 Idx = 0; Idx < NumSites; ++Idx)
149     Вызывает Sites.Emplace(Bounds.Min + FVector(RandStream.FRand(), RandStream.FRand(), RandStream.FRand()) * Extent)
152 Иначе
152   Если (CustomVoronoiSettings->VoronoiPattern == EVoronoiPattern::Centered)
155     Если (CustomVoronoiSettings->Variability > 0)
157       Цикл — for (int32 Idx = 0; Idx < NumSites; ++Idx)
159         Вызывает Sites.Add(GizmoTransform.GetLocation())
162     Иначе
165       Вызывает Sites.Add(GizmoTransform.GetLocation())
168   Иначе
168     Если (CustomVoronoiSettings->VoronoiPattern == EVoronoiPattern::MeshVertices)
170       Объявляет — auto HasMesh = [](AStaticMeshActor* ReferenceMesh) -> bool { if (ReferenceMesh == nullptr) { return false; } const UStaticMeshComponent* Component = ReferenceMesh->GetStaticMeshComponent(); if (Component == nullptr) { return false; } const UStaticMesh* Mesh = Component->GetStaticMesh(); if (Mesh == nullptr) { return false; } if (Mesh->GetNumLODs() < 1) { return false; } return true; };
192       Объявляет — AStaticMeshActor* ReferenceMesh = CustomVoronoiSettings->ReferenceMesh.Get();
193       Если (HasMesh(ReferenceMesh))
195         Объявляет — FTransform VerticesTransform = ReferenceMesh->GetStaticMeshComponent()->GetComponentTransform();
196         Если (!CustomVoronoiSettings->bStartAtActor)
198           Вызывает VerticesTransform.SetLocation(GizmoTransform.GetLocation())
201         Объявляет — FMeshDescription* MeshDescription = ReferenceMesh->GetStaticMeshComponent()->GetStaticMesh()->GetMeshDescription(0);
202         Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = MeshDescription->GetVertexPositions();
203         Объявляет — TArray<FVector3f> Normals;
204         Объявляет — float NormalOffset = CustomVoronoiSettings->NormalOffset;
205         Если (NormalOffset > 0 || bUseOrderedSkip)
207           Вызывает Normals.SetNumZeroed(VertexPositions.GetNumElements())
209           Объявляет — FStaticMeshConstAttributes Attributes(*MeshDescription);
210           Объявляет — TVertexInstanceAttributesConstRef<FVector3f> InstanceNormals = Attributes.GetVertexInstanceNormals();
211           Перебор — for (const FVertexInstanceID InstanceID : MeshDescription->VertexInstances().GetElementIDs())
213             Объявляет — FVector3f Normal = InstanceNormals.Get(InstanceID);
214             Объявляет — FVertexID VertexID = MeshDescription->GetVertexInstanceVertex(InstanceID);
215             Обновляет Normals[VertexID] операцией += с Normal
217           Перебор — for (FVector3f& Normal : Normals)
219             Вызывает Normal.Normalize()
221           Если (bUseOrderedSkip)
223             Вызывает ImportanceWeights.SetNumZeroed(Normals.Num())
224             Перебор — for (const FVertexInstanceID InstanceID : MeshDescription->VertexInstances().GetElementIDs())
226               Объявляет — FVector3f Normal = InstanceNormals.Get(InstanceID);
227               Объявляет — FVertexID VertexID = MeshDescription->GetVertexInstanceVertex(InstanceID);
228               Записывает в ImportanceWeights[VertexID] значение FMath::Max(ImportanceWeights[VertexID], 1 - Normal.Dot(Normals[VertexID]))
232         Перебор — for (const FVertexID VertexID : MeshDescription->Vertices().GetElementIDs())
234           Объявляет — FVector Position = (FVector)VertexPositions.Get(VertexID);
235           Если (NormalOffset > 0)
237             Обновляет Position операцией += с (FVector)Normals[VertexID] * NormalOffset
239           Вызывает Sites.Add(VerticesTransform.TransformPosition(Position))
243     Иначе
243       Если (CustomVoronoiSettings->VoronoiPattern == EVoronoiPattern::SelectedBones)
245         Перебор — for (const FFractureToolContext& Context : FractureContexts)
247           Объявляет — FGeometryCollection& Collection = *Context.GetGeometryCollection();
248           Перебор — for (int32 Bone : Context.GetSelection())
250             Объявляет — FTransform BoneTransform = GeometryCollectionAlgo::GlobalMatrix(Collection.Transform, Collection.Parent, Bone);
251             Объявляет — int32 GeometryIdx = Collection.TransformToGeometryIndex[Bone];
252             Если (GeometryIdx == INDEX_NONE)
254               Переходит к следующей итерации — continue;
256             Объявляет — int32 Start = Collection.VertexStart[GeometryIdx];
257             Объявляет — int32 Count = Collection.VertexCount[GeometryIdx];
260             Объявляет — constexpr bool bIncludeCollisionSampleVerts = false;
261             Если (!bIncludeCollisionSampleVerts)
263               Объявляет — int32 MaxUsedIdx = Start;
264               Объявляет — int32 FStart = Collection.FaceStart[GeometryIdx];
265               Объявляет — int32 FCount = Collection.FaceCount[GeometryIdx];
266               Цикл — for (int32 FIdx = FStart; FIdx < FStart + FCount; FIdx++)
268                 Записывает в MaxUsedIdx значение FMath::Max(MaxUsedIdx, Collection.Indices[FIdx].GetMax())
270               Записывает в Count значение MaxUsedIdx - Start + 1
272             Объявляет — float NormalOffset = CustomVoronoiSettings->NormalOffset;
273             Если (NormalOffset > 0 || bUseOrderedSkip)
275               Объявляет — TArray<FVector3f> Normals;
276               Вызывает Normals.SetNumZeroed(Count)
277               Объявляет — TMap<FVector, int32> VertexHash;
280               Цикл — for (int32 VIdx = Start; VIdx < Start + Count; VIdx++)
282                 Объявляет — const FVector& Position = (FVector)Collection.Vertex[VIdx];
283                 Объявляет — int32& Idx = VertexHash.FindOrAdd(Position);
284                 Если (Idx - 1 == INDEX_NONE)
286                   Записывает в Idx значение VIdx + 1 - Start
288                 Обновляет Normals[Idx - 1] операцией += с Collection.Normal[VIdx]
290               Перебор — for (FVector3f& Normal : Normals)
292                 Вызывает Normal.Normalize()
294               Перебор — for (TPair<FVector, int32>& Point : VertexHash)
296                 Объявляет — const FVector OffsetPosition = (FVector)Point.Key + (FVector)Normals[Point.Value - 1] * NormalOffset;
297                 Объявляет — const FVector LocalPos = BoneTransform.TransformPosition(OffsetPosition);
298                 Вызывает Sites.Add(Context.GetTransform().TransformPosition(LocalPos))
300               Если (bUseOrderedSkip)
302                 Объявляет — TArray<float> WeightsOnSourceVertices;
303                 Вызывает WeightsOnSourceVertices.SetNumZeroed(Count)
304                 Цикл — for (int32 VIdx = Start; VIdx < Start + Count; VIdx++)
306                   Объявляет — const FVector& Position = (FVector)Collection.Vertex[VIdx];
307                   Объявляет — int32 NIdx = VertexHash[Position] - 1;
308                   Объявляет — float& Wt = WeightsOnSourceVertices[NIdx];
309                   Записывает в Wt значение FMath::Max(Wt, 1 - Normals[NIdx].Dot(Collection.Normal[VIdx]))
312                 Вызывает ImportanceWeights.Reserve(ImportanceWeights.Num() + VertexHash.Num())
313                 Перебор — for (TPair<FVector, int32>& Point : VertexHash)
315                   Вызывает ImportanceWeights.Add(WeightsOnSourceVertices[Point.Value - 1])
319             Иначе
322               Цикл — for (int32 VIdx = Start; VIdx < Start + Count; VIdx++)
324                 Объявляет — const FVector& Position = (FVector)Collection.Vertex[VIdx];
325                 Объявляет — const FVector LocalPos = BoneTransform.TransformPosition(Position);
326                 Вызывает Sites.Add(Context.GetTransform().TransformPosition(LocalPos))
332       Иначе
332         Если (CustomVoronoiSettings->VoronoiPattern == EVoronoiPattern::Grid)
334           Объявляет — auto ToFrac = [](int32 Val, int32 NumVals) -> FVector::FReal { return (FVector::FReal(Val) + FVector::FReal(.5)) / FVector::FReal(NumVals); };
338           Цикл — for (int32 X = 0; X < CustomVoronoiSettings->GridX; ++X)
340             Объявляет — FVector::FReal XFrac = ToFrac(X, CustomVoronoiSettings->GridX);
341             Цикл — for (int32 Y = 0; Y < CustomVoronoiSettings->GridY; ++Y)
343               Объявляет — FVector::FReal YFrac = ToFrac(Y, CustomVoronoiSettings->GridY);
344               Цикл — for (int32 Z = 0; Z < CustomVoronoiSettings->GridZ; ++Z)
346                 Объявляет — FVector::FReal ZFrac = ToFrac(Z, CustomVoronoiSettings->GridZ);
347                 Вызывает Sites.Emplace(Bounds.Min + FVector(XFrac, YFrac, ZFrac) * Extent)
353 Если (CustomVoronoiSettings->Variability > 0)
355   Перебор — for (FVector& Site : Sites)
357     Обновляет Site операцией += с (RandStream.VRand() * RandStream.FRand() * CustomVoronoiSettings->Variability)
362 Объявляет — int32 TargetNumSites = Sites.Num() - int32(Sites.Num() * CustomVoronoiSettings->SkipFraction);
363 Если (CustomVoronoiSettings->SkipFraction > 0)
365   Если (bUseOrderedSkip)
367     Объявляет — UE::Geometry::FPriorityOrderPoints Ordering;
368     Если (CustomVoronoiSettings->SkipMode == EDownsamplingMode::UniformSpacing)
370       Вызывает Ordering.ComputeUniformSpaced(Sites, ImportanceWeights, TargetNumSites)
372     Иначе
374       Вызывает Ordering.ComputeDescendingImportance(ImportanceWeights)
378     Если (!Ordering.Order.IsEmpty())
380       Объявляет — TArray<FVector> OrderedSites;
381       Вызывает OrderedSites.SetNumUninitialized(TargetNumSites)
382       Цикл — for (int32 Idx = 0; Idx < TargetNumSites; Idx++)
384         Записывает в OrderedSites[Idx] значение Sites[Ordering.Order[Idx]]
386       Записывает в Sites значение MoveTemp(OrderedSites)
388     Иначе
390       Вызывает Sites.SetNum(TargetNumSites)
393   Иначе
395     Цикл с условием — while (TargetNumSites < Sites.Num())
397       Объявляет — int32 ToRemoveIdx = RandStream.RandHelper(Sites.Num());
398       Вызывает Sites.RemoveAtSwap(ToRemoveIdx, EAllowShrinking::No)
404 Объявляет — FTransform ReferenceFrame = GetGizmoTransform();
405 Вызывает ReferenceFrame.RemoveScaling()
406 Перебор — for (FVector& Site : Sites)
408   Записывает в Site значение ReferenceFrame.InverseTransformPosition(Site)
```

<a id="sym-219198"></a>

## UFractureToolCustomVoronoi::GenerateLivePattern::__anone7bc37050202

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.cpp, строка 171 · function

```
bool UFractureToolCustomVoronoi::GenerateLivePattern::__anone7bc37050202(AStaticMeshActor* ReferenceMesh)
```

Лямбда AST · строки 171–191

```
170 Захват лямбды — []
172 Если (ReferenceMesh == nullptr)
174   Возвращает false
176 Объявляет — const UStaticMeshComponent* Component = ReferenceMesh->GetStaticMeshComponent();
177 Если (Component == nullptr)
179   Возвращает false
181 Объявляет — const UStaticMesh* Mesh = Component->GetStaticMesh();
182 Если (Mesh == nullptr)
184   Возвращает false
186 Если (Mesh->GetNumLODs() < 1)
188   Возвращает false
190 Возвращает true
```

<a id="sym-219199"></a>

## UFractureToolCustomVoronoi::GenerateLivePattern::__anone7bc37050302

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.cpp, строка 335 · function

```
FVector::FReal UFractureToolCustomVoronoi::GenerateLivePattern::__anone7bc37050302(int32 Val, int32 NumVals)
```

Лямбда AST · строки 335–337

```
334 Захват лямбды — []
336 Возвращает (FVector::FReal(Val) + FVector::FReal(.5)) / FVector::FReal(NumVals)
```

<a id="sym-219200"></a>

## UFractureToolCustomVoronoi::GetGizmoTransform

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.cpp, строка 413 · function

```
FTransform UFractureToolCustomVoronoi::GetGizmoTransform() const
```

AST · строки 413–423

```
415 Если (GizmoSettings->IsGizmoEnabled())
417   Возвращает GizmoSettings->GetTransform()
419 Иначе
421   Возвращает FTransform::Identity
```

<a id="sym-219201"></a>

## UFractureToolCustomVoronoi::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.cpp, строка 425 · function

```
void UFractureToolCustomVoronoi::FractureContextChanged()
```

AST · строки 425–442

```
427 Вызывает UpdateDefaultRandomSeed()
428 Объявляет — TArray<FFractureToolContext> FractureContexts = GetFractureToolContexts();
430 Записывает в CombinedWorldBounds значение FBox(EForceInit::ForceInit)
431 Перебор — for (const FFractureToolContext& Context : FractureContexts)
433   Обновляет CombinedWorldBounds операцией += с Context.GetWorldBounds()
436 Если (CombinedWorldBounds.IsValid && LiveSites.Num() == 0 && FractureContexts.Num() > 0)
438   Вызывает GenerateLivePattern(FractureContexts, FractureContexts[0].GetSeed())
441 Вызывает UpdateVisualizations(FractureContexts)
```

<a id="sym-219202"></a>

## UFractureToolCustomVoronoi::GenerateVoronoiSites

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.cpp, строка 444 · function

```
void UFractureToolCustomVoronoi::GenerateVoronoiSites(const FFractureToolContext & Context,TArray<FVector> & Sites)
```

AST · строки 444–457

```
446 Вызывает Sites.Append(FrozenSites)
447 Объявляет — FTransform Transform = FTransform::Identity;
448 Если (GizmoSettings->IsGizmoEnabled())
450   Записывает в Transform значение GizmoSettings->GetTransform()
453 Перебор — for (FVector Site : LiveSites)
455   Вызывает Sites.Add(Transform.TransformPosition(Site))
```

<a id="sym-219203"></a>

## UFractureToolCustomVoronoi::SelectedBonesChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.cpp, строка 459 · function

```
void UFractureToolCustomVoronoi::SelectedBonesChanged()
```

AST · строки 459–463

```
461 Вызывает GizmoSettings->ResetGizmo()
462 Вызывает Super::SelectedBonesChanged()
```

<a id="sym-219204"></a>

## UFractureCustomVoronoiSettings::UFractureCustomVoronoiSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 44 · function

```
UFractureCustomVoronoiSettings::UFractureCustomVoronoiSettings(const FObjectInitializer & ObjInit)
```

AST · строки 44–47

```
45 Инициализирует — : Super(ObjInit) , Variability(0.0f)
47 Пустое тело функции.
```

<a id="sym-219205"></a>

## UFractureCustomVoronoiSettings::FreezeLiveSites

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 100 · prototype

```
void UFractureCustomVoronoiSettings::FreezeLiveSites()
```

[Разбор связанной реализации](symbols-0220.md#sym-219183)

Комментарий исходника

```
Freeze the current live Voronoi Sites based on the current parameters
```

<a id="sym-219206"></a>

## UFractureCustomVoronoiSettings::ClearFrozenSites

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 104 · prototype

```
void UFractureCustomVoronoiSettings::ClearFrozenSites()
```

[Разбор связанной реализации](symbols-0220.md#sym-219184)

Комментарий исходника

```
Remove all frozen sites
```

<a id="sym-219207"></a>

## UFractureCustomVoronoiSettings::UnfreezeSites

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 108 · prototype

```
void UFractureCustomVoronoiSettings::UnfreezeSites()
```

[Разбор связанной реализации](symbols-0220.md#sym-219185)

Комментарий исходника

```
Unfreeze all frozen sites
```

<a id="sym-219208"></a>

## UFractureCustomVoronoiSettings::RegenerateLiveSites

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 112 · prototype

```
void UFractureCustomVoronoiSettings::RegenerateLiveSites()
```

[Разбор связанной реализации](symbols-0220.md#sym-219186)

Комментарий исходника

```
Re-run the live Voronoi sites generator, using the current settings and selection bounds
```

<a id="sym-219209"></a>

## UFractureCustomVoronoiSettings::PostEditChangeChainProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 114 · prototype

```
void UFractureCustomVoronoiSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0220.md#sym-219187)

<a id="sym-219210"></a>

## UFractureToolCustomVoronoi::UFractureToolCustomVoronoi

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 124 · prototype

```
UFractureToolCustomVoronoi::UFractureToolCustomVoronoi(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219188)

<a id="sym-219211"></a>

## UFractureToolCustomVoronoi::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 127 · prototype

```
FText UFractureToolCustomVoronoi::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219192)

Комментарий исходника

```
UFractureTool Interface
```

<a id="sym-219212"></a>

## UFractureToolCustomVoronoi::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 128 · prototype

```
FText UFractureToolCustomVoronoi::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219193)

<a id="sym-219213"></a>

## UFractureToolCustomVoronoi::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 129 · prototype

```
FSlateIcon UFractureToolCustomVoronoi::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219194)

<a id="sym-219214"></a>

## UFractureToolCustomVoronoi::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 130 · prototype

```
TArray<UObject * > UFractureToolCustomVoronoi::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219196)

<a id="sym-219215"></a>

## UFractureToolCustomVoronoi::SelectedBonesChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 131 · prototype

```
void UFractureToolCustomVoronoi::SelectedBonesChanged()
```

[Разбор связанной реализации](symbols-0220.md#sym-219203)

<a id="sym-219216"></a>

## UFractureToolCustomVoronoi::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 133 · prototype

```
void UFractureToolCustomVoronoi::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219195)

<a id="sym-219217"></a>

## UFractureToolCustomVoronoi::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 142 · prototype

```
void UFractureToolCustomVoronoi::Setup(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219189)

<a id="sym-219218"></a>

## UFractureToolCustomVoronoi::Shutdown

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 143 · prototype

```
void UFractureToolCustomVoronoi::Shutdown()
```

[Разбор связанной реализации](symbols-0220.md#sym-219191)

<a id="sym-219219"></a>

## UFractureToolCustomVoronoi::ClearLiveSites

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 146 · function

```
void UFractureToolCustomVoronoi::ClearLiveSites()
```

Передаёт управление LiveSites.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает LiveSites.Empty()
```

<a id="sym-219220"></a>

## UFractureToolCustomVoronoi::FreezeLiveSites

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 151 · function

```
void UFractureToolCustomVoronoi::FreezeLiveSites()
```

AST · строки 151–159

```
153 Объявляет — FTransform Transform = GetGizmoTransform();
154 Перебор — for (const FVector& Site : LiveSites)
156   Вызывает FrozenSites.Add(Transform.TransformPosition(Site))
158 Вызывает LiveSites.Empty()
```

<a id="sym-219221"></a>

## UFractureToolCustomVoronoi::ClearFrozenSites

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 161 · function

```
void UFractureToolCustomVoronoi::ClearFrozenSites()
```

Передаёт управление FrozenSites.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает FrozenSites.Empty()
```

<a id="sym-219222"></a>

## UFractureToolCustomVoronoi::UnfreezeSites

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 166 · function

```
void UFractureToolCustomVoronoi::UnfreezeSites()
```

AST · строки 166–174

```
168 Объявляет — FTransform Transform = GetGizmoTransform();
169 Перебор — for (const FVector& Site : FrozenSites)
171   Вызывает LiveSites.Add(Transform.InverseTransformPosition(Site))
173 Вызывает FrozenSites.Empty()
```

<a id="sym-219223"></a>

## UFractureToolCustomVoronoi::GenerateLivePattern

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 177 · prototype

```
void UFractureToolCustomVoronoi::GenerateLivePattern(const TArray<FFractureToolContext> & FractureContexts,int32 RandomSeed)
```

[Разбор связанной реализации](symbols-0220.md#sym-219197)

Комментарий исходника

```
Re-calculate the "live transformed" voronoi sites based on current settings
```

<a id="sym-219224"></a>

## UFractureToolCustomVoronoi::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 179 · prototype

```
void UFractureToolCustomVoronoi::FractureContextChanged()
```

[Разбор связанной реализации](symbols-0220.md#sym-219201)

<a id="sym-219225"></a>

## UFractureToolCustomVoronoi::GenerateVoronoiSites

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 182 · prototype

```
void UFractureToolCustomVoronoi::GenerateVoronoiSites(const FFractureToolContext & Context,TArray<FVector> & Sites)
```

[Разбор связанной реализации](symbols-0220.md#sym-219202)

<a id="sym-219226"></a>

## UFractureToolCustomVoronoi::GetGizmoTransform

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCustomVoronoi.h, строка 184 · prototype

```
FTransform UFractureToolCustomVoronoi::GetGizmoTransform() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219200)

<a id="sym-219227"></a>

## UFractureTransformGizmoSettings::UFractureTransformGizmoSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 34 · function

```
UFractureTransformGizmoSettings::UFractureTransformGizmoSettings(const FObjectInitializer & ObjInit)
```

AST · строки 34–37

```
34 Инициализирует — : Super(ObjInit)
35 Пустое тело функции.
```

<a id="sym-219228"></a>

## UFractureTransformGizmoSettings::ResetGizmo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 39 · function

```
void UFractureTransformGizmoSettings::ResetGizmo(bool bResetRotation)
```

AST · строки 39–66

```
41 Если (!TransformGizmo || !TransformProxy || !TransformGizmo->GetGizmoActor())
44   Завершает вызов без значения
46 Если (!bUseGizmo || !AttachedCutter)
48   Вызывает TransformGizmo->SetVisibility(false)
49   Завершает вызов без значения
51 Объявляет — FBox CombinedBounds = AttachedCutter->GetCombinedBounds(AttachedCutter->GetFractureToolContexts());
52 Вызывает TransformGizmo->SetVisibility((bool)CombinedBounds.IsValid)
53 Если (CombinedBounds.IsValid)
55   Если (bCenterOnSelection && !GIsTransacting)
57     Объявляет — FTransform Transform = TransformProxy->GetTransform();
58     Вызывает Transform.SetTranslation(CombinedBounds.GetCenter())
59     Если (bResetRotation)
61       Вызывает Transform.SetRotation(FQuat::Identity)
63     Вызывает TransformGizmo->SetNewGizmoTransform(Transform)
```

<a id="sym-219229"></a>

## UFractureTransformGizmoSettings::PostEditChangeProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 68 · function

```
void UFractureTransformGizmoSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 68–78

```
70 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UFractureTransformGizmoSettings, bUseGizmo))
72   Если (AttachedCutter)
74     Вызывает AttachedCutter->UpdateUseGizmo(bUseGizmo)
75     Вызывает ResetGizmo()
```

<a id="sym-219230"></a>

## UFractureTransformGizmoSettings::TransformChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 80 · function

```
void UFractureTransformGizmoSettings::TransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

AST · строки 80–86

```
82 Если (bUseGizmo && AttachedCutter)
84   Вызывает AttachedCutter->FractureContextChanged()
```

<a id="sym-219231"></a>

## UFractureTransformGizmoSettings::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 88 · function

```
void UFractureTransformGizmoSettings::Setup(UFractureToolCutterBase * Cutter,ETransformGizmoSubElements GizmoElements)
```

AST · строки 88–114

```
90 Записывает в AttachedCutter значение Cutter
91 Объявляет — UFractureEditorMode* Mode = Cast<UFractureEditorMode>(GLevelEditorModeTools().GetActiveScriptableMode(UFractureEditorMode::EM_FractureEditorModeId));
92 Записывает в UsedToolsContext значение Mode->GetInteractiveToolsContext()
93 Если (ensure(UsedToolsContext && AttachedCutter))
95   Объявляет — UInteractiveGizmoManager* GizmoManager = UsedToolsContext->GizmoManager;
96   Записывает в TransformProxy значение NewObject<UTransformProxy>(this)
97   Записывает в TransformGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GizmoManager, GizmoElements, this)
101   Перебор — for (UActorComponent* Component : TransformGizmo->GetGizmoActor()->GetComponents())
103     Объявляет — UGizmoBaseComponent* GizmoComponent = Cast<UGizmoBaseComponent>(Component);
104     Если (GizmoComponent)
106       Записывает в GizmoComponent->bUseEditorCompositing значение true
109   Вызывает TransformGizmo->SetActiveTarget(TransformProxy)
110   Вызывает TransformProxy->OnTransformChanged.AddUObject(this, &UFractureTransformGizmoSettings::TransformChanged)
111   Вызывает AttachedCutter->UpdateUseGizmo(bUseGizmo)
112   Вызывает ResetGizmo()
```

<a id="sym-219232"></a>

## UFractureTransformGizmoSettings::Shutdown

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 116 · function

```
void UFractureTransformGizmoSettings::Shutdown()
```

AST · строки 116–125

```
118 Если (UsedToolsContext)
120   Вызывает UsedToolsContext->GizmoManager->DestroyAllGizmosByOwner(this)
121   Записывает в UsedToolsContext значение nullptr
123 Записывает в TransformGizmo значение nullptr
124 Записывает в TransformProxy значение nullptr
```

<a id="sym-219233"></a>

## UFractureCutterSettings::TransferNoiseSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 127 · function

```
void UFractureCutterSettings::TransferNoiseSettings(FNoiseSettings & NoiseSettingsOut)
```

AST · строки 127–135

```
129 Записывает в NoiseSettingsOut.Amplitude значение Amplitude
130 Записывает в NoiseSettingsOut.Frequency значение Frequency
131 Записывает в NoiseSettingsOut.Lacunarity значение Lacunarity
132 Записывает в NoiseSettingsOut.Persistence значение Persistence
133 Записывает в NoiseSettingsOut.Octaves значение OctaveNumber
134 Записывает в NoiseSettingsOut.PointSpacing значение PointSpacing
```

<a id="sym-219234"></a>

## UFractureToolCutterBase::UFractureToolCutterBase

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 137 · function

```
UFractureToolCutterBase::UFractureToolCutterBase(const FObjectInitializer & ObjInit)
```

AST · строки 137–142

```
138 Инициализирует — : Super(ObjInit)
140 Записывает в CutterSettings значение GetMutableDefault<UFractureCutterSettings>()
141 Записывает в CollisionSettings значение GetMutableDefault<UFractureCollisionSettings>()
```

<a id="sym-219235"></a>

## UFractureToolCutterBase::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 144 · function

```
bool UFractureToolCutterBase::CanExecute() const
```

AST · строки 144–152

```
146 Если (!IsGeometryCollectionSelected())
148   Возвращает false
151 Возвращает true
```

<a id="sym-219236"></a>

## UFractureToolCutterBase::GetFractureToolContexts

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 154 · function

```
TArray<FFractureToolContext> UFractureToolCutterBase::GetFractureToolContexts() const
```

AST · строки 154–225

```
156 Объявляет — TArray<FFractureToolContext> Contexts;
159 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
160 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
162 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
164   Объявляет — const UGeometryCollection* RestCollection = GeometryCollectionComponent->GetRestCollection();
165   Если (IsValid(RestCollection))
169     Объявляет — FFractureToolContext FullSelection(GeometryCollectionComponent);
170     Объявляет — int32 FullSelectionSeed = CutterSettings->RandomSeed > -1 ? CutterSettings->RandomSeed : DefaultRandomSeed;
171     Вызывает FullSelection.SetSeed(FullSelectionSeed)
172     Вызывает FullSelection.ConvertSelectionToRigidNodes()
173     Вызывает FullSelection.RandomReduceSelection(CutterSettings->ChanceToFracture)
176     Объявляет — const TManagedArray<FTransform3f>& Transform = FullSelection.GetGeometryCollection()->GetAttribute<FTransform3f>("Transform", FGeometryCollection::TransformGroup);
177     Объявляет — const TManagedArray<int32>& TransformToGeometryIndex = FullSelection.GetGeometryCollection()->GetAttribute<int32>("TransformToGeometryIndex", FGeometryCollection::TransformGroup);
178     Объявляет — const TManagedArray<FBox>& BoundingBoxes = FullSelection.GetGeometryCollection()->GetAttribute<FBox>("BoundingBox", FGeometryCollection::GeometryGroup);
180     Объявляет — TArray<FTransform> Transforms;
181     Вызывает GeometryCollectionAlgo::GlobalMatrices(Transform, FullSelection.GetGeometryCollection()->Parent, Transforms)
183     Объявляет — TMap<int32, FBox> BoundsToBone;
184     Объявляет — int32 TransformCount = Transform.Num();
185     Цикл — for (int32 Index = 0; Index < TransformCount; ++Index)
187       Если (TransformToGeometryIndex[Index] > INDEX_NONE)
189         Вызывает BoundsToBone.Add(Index, BoundingBoxes[TransformToGeometryIndex[Index]].TransformBy(Transforms[Index]))
193     Если (CutterSettings->bGroupFracture)
195       Объявляет — FBox Bounds(ForceInit);
196       Перебор — for (int32 BoneIndex : FullSelection.GetSelection())
198         Если (TransformToGeometryIndex[BoneIndex] > INDEX_NONE)
200           Обновляет Bounds операцией += с BoundsToBone[BoneIndex]
203       Вызывает FullSelection.SetBounds(Bounds)
205       Вызывает Contexts.Add(FullSelection)
207     Иначе
210       Перебор — for (int32 Index : FullSelection.GetSelection())
212         Объявляет — FFractureToolContext& FractureContext = Contexts.Emplace_GetRef(GeometryCollectionComponent);
214         Объявляет — TArray<int32> Selection;
215         Вызывает Selection.Add(Index)
216         Вызывает FractureContext.SetSelection(Selection)
217         Вызывает FractureContext.SetSeed(FullSelectionSeed + Index)
218         Вызывает FractureContext.SetBounds(BoundsToBone[Index])
224 Возвращает Contexts
```

<a id="sym-219237"></a>

## UFractureToolCutterBase::GetCombinedBounds

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 228 · function

```
FBox UFractureToolCutterBase::GetCombinedBounds(const TArray<FFractureToolContext> & Contexts) const
```

AST · строки 228–236

```
230 Объявляет — FBox CombinedBounds(EForceInit::ForceInit);
231 Перебор — for (const FFractureToolContext& FractureContext : Contexts)
233   Обновляет CombinedBounds операцией += с FractureContext.GetWorldBounds()
235 Возвращает CombinedBounds
```

<a id="sym-219238"></a>

## UFractureToolCutterBase::UpdateDefaultRandomSeed

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 239 · function

```
void UFractureToolCutterBase::UpdateDefaultRandomSeed()
```

AST · строки 239–242

```
241 Записывает в DefaultRandomSeed значение FMath::Rand()
```

<a id="sym-219239"></a>

## UFractureToolCutterBase::PostFractureProcess

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 245 · function

```
void UFractureToolCutterBase::PostFractureProcess(const FFractureToolContext & FractureContext,int32 FirstNewGeometryIndex)
```

AST · строки 245–257

```
247 Вызывает Super::PostFractureProcess(FractureContext, FirstNewGeometryIndex)
250 Объявляет — int32 InternalMaterialID = CutterSettings->GetInternalMaterialID();
251 Если (InternalMaterialID > INDEX_NONE)
253   Объявляет — FGeometryCollection& Collection = *FractureContext.GetGeometryCollection();
254   Вызывает FFractureEngineMaterials::SetMaterialOnGeometryAfter(Collection, FirstNewGeometryIndex, FFractureEngineMaterials::ETargetFaces::InternalFaces, InternalMaterialID)
255   Вызывает Collection.ReindexMaterials()
```

<a id="sym-219240"></a>

## FCellNoisePreviewOp::CalculateResult

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 259 · function

```
void FCellNoisePreviewOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 259–299

```
261 Вызывает Result->SetNum(ComputedDiagrams.Num())
262 Цикл — for (int32 DiagramIdx = 0; DiagramIdx < ComputedDiagrams.Num(); ++DiagramIdx)
264   Если (Progress && Progress->Cancelled())
266     Завершает вызов без значения
269   Объявляет — FCellDiagramResult& Info = ComputedDiagrams[DiagramIdx];
270   Объявляет — int32 NumCells = Info.Diagram.NumCells;
271   Объявляет — int32 KeepCellStep = 1.0f / FMath::Clamp(KeepCellsFrac, FLT_EPSILON, 1.0f);
272   Объявляет — auto KeepCellFunc = [KeepCellStep](int32 Idx) -> bool { return 0 == (Idx % KeepCellStep); };
276   Вызывает Info.Diagram.DiscardCells(KeepCellFunc, true)
277   Объявляет — FCellNoisePreviewResult& Preview = (*Result)[DiagramIdx];
279   Если (Progress && Progress->Cancelled())
281     Завершает вызов без значения
284   Вызывает CreateCuttingSurfacePreview(Info.Diagram, Info.Bounds, Grout, Info.NoiseSeed, Preview.NoiseMesh, KeepCellFunc, Info.Transform, Progress, Info.Transform.GetTranslation())
286   Если (Progress && Progress->Cancelled())
288     Завершает вызов без значения
291   Объявляет — FVector Origin = Info.Transform.GetTranslation();
292   Объявляет — const UE::Geometry::FTransformSRT3d GeoTransform(Info.Transform);
293   Вызывает MeshTransforms::ApplyTransform(Preview.NoiseMesh, GeoTransform, true)
295   Записывает в Preview.BoneIdx значение Info.BoneIdx
296   Записывает в Preview.Transform значение Info.Transform
297   Записывает в Preview.SourceComponentIdx значение Info.SourceComponentIdx
```

<a id="sym-219241"></a>

## FCellNoisePreviewOp::CalculateResult::__anon152dca550102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 273 · function

```
bool FCellNoisePreviewOp::CalculateResult::__anon152dca550102(int32 Idx)
```

Лямбда AST · строки 273–275

```
272 Захват лямбды — [KeepCellStep]
274 Возвращает 0 == (Idx % KeepCellStep)
```

<a id="sym-219242"></a>

## FVoronoiCellsOp::CalculateResult

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 301 · function

```
void FVoronoiCellsOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 301–320

```
303 Перебор — for (FVoronoiDiagramInput& DiagramInfo : Diagrams)
305   Если (Progress && Progress->Cancelled())
307     Завершает вызов без значения
309   Объявляет — FVector Origin = DiagramInfo.Transform.GetTranslation();
310   Перебор — for (FVector& Site : DiagramInfo.Sites)
312     Обновляет Site операцией -= с Origin
314   Обновляет DiagramInfo.Bounds.Max операцией -= с Origin
315   Обновляет DiagramInfo.Bounds.Min операцией -= с Origin
317   Объявляет — FVoronoiDiagram Voronoi(DiagramInfo.Sites, DiagramInfo.Bounds, .1f);
318   Вызывает Result->Emplace(FPlanarCells(DiagramInfo.Sites, Voronoi), DiagramInfo.SourceComponentIdx, DiagramInfo.BoneIdx, DiagramInfo.Transform, DiagramInfo.Bounds, DiagramInfo.NoiseSeed)
```

<a id="sym-219243"></a>

## UFractureToolVoronoiCutterBase::UFractureToolVoronoiCutterBase

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 322 · function

```
UFractureToolVoronoiCutterBase::UFractureToolVoronoiCutterBase(const FObjectInitializer & ObjInit)
```

AST · строки 322–339

```
323 Инициализирует — : Super(ObjInit)
325 Цикл — for (int32 ii = 0; ii < 100; ++ii)
328   Объявляет — const uint8 Hue = (uint8)(FMath::FRand() * 255.f);
329   Объявляет — FColor DesatRandomColor = FLinearColor::MakeFromHSV8(Hue, 190, 255).ToFColor(true);
330   Вызывает Colors.Add(DesatRandomColor)
334 Вызывает FCoreDelegates::OnEnginePreExit.AddWeakLambda(this, [this]() { UE::Fracture::CancelBackgroundTask<FVoronoiCellsOp>(ComputeCells); UE::Fracture::CancelBackgroundTask<FCellNoisePreviewOp>(ComputeNoisePreview); })
```

<a id="sym-219244"></a>

## UFractureToolVoronoiCutterBase::UFractureToolVoronoiCutterBase::__anon152dca550202

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 335 · function

```
UFractureToolVoronoiCutterBase::UFractureToolVoronoiCutterBase::__anon152dca550202()
```

Лямбда AST · строки 335–338

```
334 Захват лямбды — [this]
336 Вызывает UE::Fracture::CancelBackgroundTask<FVoronoiCellsOp>(ComputeCells)
337 Вызывает UE::Fracture::CancelBackgroundTask<FCellNoisePreviewOp>(ComputeNoisePreview)
```

<a id="sym-219245"></a>

## UFractureToolVoronoiCutterBase::OnTick

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 341 · function

```
void UFractureToolVoronoiCutterBase::OnTick(float DeltaTime)
```

AST · строки 341–402

```
343 Обновляет ComputeRelaunchDelay операцией -= с DeltaTime
344 Если (bDiagramUpdated)
346   Если (ComputeCells)
348     Вызывает CancelBackgroundTask<FVoronoiCellsOp>(ComputeCells)
349     Вызывает CancelBackgroundTask<FCellNoisePreviewOp>(ComputeNoisePreview)
350     Записывает в ComputeRelaunchDelay значение .5
352   Если (ComputeRelaunchDelay <= 0)
354     Записывает в ComputeCells значение StartBackgroundTask<FVoronoiCellsOp>(MakeUnique<FVoronoiCellsOp>(MoveTemp(DiagramInputs)))
355     Записывает в bDiagramUpdated значение false
358 Если (!CutterSettings->bDrawNoisePreview)
360   Вызывает ClearMeshes()
361   Вызывает CancelBackgroundTask<FCellNoisePreviewOp>(ComputeNoisePreview)
363 Если (ComputeCells)
365   Если (ComputeNoisePreview)
367     Вызывает CancelBackgroundTask<FCellNoisePreviewOp>(ComputeNoisePreview)
369   Вызывает TickBackgroundTask<FVoronoiCellsOp>(ComputeCells, false, [&](TUniquePtr<TArray<FCellDiagramResult>>&& Result) -> bool { AddLineVisualizations(*Result.Get()); ComputeRelaunchDelay = 0; // TODO: Consider saving this result and passing it to the actual fracture Execute, rather than recomputing it (maybe not worth added complexity though) TUniquePtr<FCellNoisePreviewOp> NoiseOp = MakeUnique<FCellNoisePreviewOp>(MoveTemp(*Result)); // Transfer noise settings FNoiseSettings Settings; CutterSettings->TransferNoiseSettings(Settings); for (FCellDiagramResult& DiagramInfo : NoiseOp->ComputedDiagrams) { DiagramInfo.Diagram.SetNoise(Settings); } NoiseOp->PointSpacing = CollisionSettings->GetPointSpacing(); NoiseOp->Grout = CutterSettings->Grout; NoiseOp->KeepCellsFrac = CutterSettings->FractionPreviewCells; ensure(!ComputeNoisePreview); if (CutterSettings->bDrawNoisePreview) { ComputeNoisePreview = StartBackgroundTask<FCellNoisePreviewOp>(MoveTemp(NoiseOp)); } return true; })
394 Если (ComputeNoisePreview)
396   Вызывает TickBackgroundTask<FCellNoisePreviewOp>(ComputeNoisePreview, false, [&](TUniquePtr<TArray<FCellNoisePreviewResult>>&& Result) -> bool { AddNoiseVisualizations(*Result.Get()); return true; })
```

<a id="sym-219246"></a>

## UFractureToolVoronoiCutterBase::OnTick::__anon152dca550302

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 370 · function

```
bool UFractureToolVoronoiCutterBase::OnTick::__anon152dca550302(TUniquePtr<TArray<FCellDiagramResult>>&& Result)
```

Лямбда AST · строки 370–392

```
369 Захват лямбды — [&]
371 Вызывает AddLineVisualizations(*Result.Get())
372 Записывает в ComputeRelaunchDelay значение 0
374 Объявляет — TUniquePtr<FCellNoisePreviewOp> NoiseOp = MakeUnique<FCellNoisePreviewOp>(MoveTemp(*Result));
377 Объявляет — FNoiseSettings Settings;
378 Вызывает CutterSettings->TransferNoiseSettings(Settings)
379 Перебор — for (FCellDiagramResult& DiagramInfo : NoiseOp->ComputedDiagrams)
381   Вызывает DiagramInfo.Diagram.SetNoise(Settings)
383 Записывает в NoiseOp->PointSpacing значение CollisionSettings->GetPointSpacing()
384 Записывает в NoiseOp->Grout значение CutterSettings->Grout
385 Записывает в NoiseOp->KeepCellsFrac значение CutterSettings->FractionPreviewCells
386 Вызывает ensure(!ComputeNoisePreview)
387 Если (CutterSettings->bDrawNoisePreview)
389   Записывает в ComputeNoisePreview значение StartBackgroundTask<FCellNoisePreviewOp>(MoveTemp(NoiseOp))
391 Возвращает true
```

<a id="sym-219247"></a>

## UFractureToolVoronoiCutterBase::OnTick::__anon152dca550402

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 397 · function

```
bool UFractureToolVoronoiCutterBase::OnTick::__anon152dca550402(TUniquePtr<TArray<FCellNoisePreviewResult>>&& Result)
```

Лямбда AST · строки 397–400

```
396 Захват лямбды — [&]
398 Вызывает AddNoiseVisualizations(*Result.Get())
399 Возвращает true
```

<a id="sym-219248"></a>

## UFractureToolVoronoiCutterBase::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 404 · function

```
void UFractureToolVoronoiCutterBase::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 404–415

```
406 Если (CutterSettings->bDrawSites)
408   Вызывает EnumerateVisualizationMapping(SitesMappings, VoronoiSites.Num(), [&](int32 Idx, FVector ExplodedVector) { PDI->DrawPoint(VoronoiSites[Idx] + ExplodedVector, FLinearColor(.62f, .94f, .84f), 4.f, SDPG_Foreground); })
414 Вызывает UpdateLineSetExplodedVectors()
```

<a id="sym-219249"></a>

## UFractureToolVoronoiCutterBase::Render::__anon152dca550502

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 409 · function

```
UFractureToolVoronoiCutterBase::Render::__anon152dca550502(int32 Idx, FVector ExplodedVector)
```

Лямбда AST · строки 409–411

```
408 Захват лямбды — [&]
410 Вызывает PDI->DrawPoint(VoronoiSites[Idx] + ExplodedVector, FLinearColor(.62f, .94f, .84f), 4.f, SDPG_Foreground)
```

<a id="sym-219250"></a>

## UFractureToolVoronoiCutterBase::UpdateLineSetExplodedVectors

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 417 · function

```
void UFractureToolVoronoiCutterBase::UpdateLineSetExplodedVectors()
```

AST · строки 417–435

```
419 Объявляет — bool bHasMeshes = VoronoiNoisePreviews.Num() == VoronoiLineSets.Num();
420 Вызывает EnumerateVisualizationMapping(EdgesMappings, VoronoiLineSets.Num(), [&](int32 Idx, FVector ExplodedVector) { if (!VoronoiLineSets[Idx]) { return; } // TODO: If we add diagrams even when visibility is toggled off, we also need to update visibility here, e.g.: VoronoiLineSets[Idx]->SetVisibility(CutterSettings->bDrawDiagram); AActor* Actor = VoronoiLineSets[Idx]->GetOwner(); VoronoiLineSets[Idx]->SetRelativeLocation(Actor->GetTransform().InverseTransformVector(ExplodedVector)); if (bHasMeshes) { AActor* MeshActor = VoronoiNoisePreviews[Idx]->GetOwner(); VoronoiNoisePreviews[Idx]->SetRelativeLocation(MeshActor->GetTransform().InverseTransformVector(ExplodedVector)); } })
```

<a id="sym-219251"></a>

## UFractureToolVoronoiCutterBase::UpdateLineSetExplodedVectors::__anon152dca550602

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 421 · function

```
UFractureToolVoronoiCutterBase::UpdateLineSetExplodedVectors::__anon152dca550602(int32 Idx, FVector ExplodedVector)
```

Лямбда AST · строки 421–434

```
420 Захват лямбды — [&]
422 Если (!VoronoiLineSets[Idx])
424   Завершает вызов без значения
427 Объявляет — AActor* Actor = VoronoiLineSets[Idx]->GetOwner();
428 Вызывает VoronoiLineSets[Idx]->SetRelativeLocation(Actor->GetTransform().InverseTransformVector(ExplodedVector))
429 Если (bHasMeshes)
431   Объявляет — AActor* MeshActor = VoronoiNoisePreviews[Idx]->GetOwner();
432   Вызывает VoronoiNoisePreviews[Idx]->SetRelativeLocation(MeshActor->GetTransform().InverseTransformVector(ExplodedVector))
```

<a id="sym-219252"></a>

## UFractureToolVoronoiCutterBase::AddNoiseVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 437 · function

```
void UFractureToolVoronoiCutterBase::AddNoiseVisualizations(TArray<FCellNoisePreviewResult> & NoiseResults)
```

AST · строки 437–481

```
439 Вызывает ClearMeshes()
441 Объявляет — int32 NumCollections = NoiseResults.Num();
442 Если (!ensure(VisualizedCollections.Num() == NumCollections))
444   Завершает вызов без значения
447 Если (!GEditor)
449   Завершает вызов без значения
451 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
453 Цикл — for (int32 CollectionIdx = 0; CollectionIdx < NumCollections; ++CollectionIdx)
455   Объявляет — UGeometryCollectionComponent* Component = VisualizedCollections[CollectionIdx].Get();
456   Если (!ensure(Component))
458     Переходит к следующей итерации — continue;
460   Объявляет — FCellNoisePreviewResult& Res = NoiseResults[CollectionIdx];
462   Объявляет — UDynamicMeshComponent* DynamicMeshComponent = NewObject<UDynamicMeshComponent>(Component);
463   Вызывает DynamicMeshComponent->SetSceneProxyVerifyUsedMaterials(false)
464   Вызывает DynamicMeshComponent->RegisterComponent()
465   Вызывает VoronoiNoisePreviews.Add(DynamicMeshComponent)
466   Вызывает DynamicMeshComponent->GetMesh()->Copy(Res.NoiseMesh)
467   Вызывает DynamicMeshComponent->NotifyMeshUpdated()
468   Вызывает DynamicMeshComponent->SetIsEditable(false)
473   Объявляет — UMaterialInterface* NoiseMaterial = ToolSetupUtil::GetDefaultSculptMaterial(nullptr);
474   Если (!NoiseMaterial)
476     Записывает в NoiseMaterial значение ToolSetupUtil::GetDefaultMaterial()
478   Вызывает DynamicMeshComponent->SetNumMaterials(1)
479   Вызывает DynamicMeshComponent->SetMaterial(0, NoiseMaterial)
```

<a id="sym-219253"></a>

## UFractureToolVoronoiCutterBase::AddLineVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 483 · function

```
void UFractureToolVoronoiCutterBase::AddLineVisualizations(TArray<FCellDiagramResult> & DiagramResults)
```

AST · строки 483–564

```
485 Вызывает ClearEdges()
487 Объявляет — int32 NumCollections = DiagramResults.Num();
488 Если (!ensure(VisualizedCollections.Num() == NumCollections))
490   Вызывает RestoreEditorViewFlags()
491   Завершает вызов без значения
494 Объявляет — int32 TotalSites = 0;
495 Перебор — for (const FCellDiagramResult& Result : DiagramResults)
497   Обновляет TotalSites операцией += с Result.Diagram.NumCells
501 Объявляет — constexpr int32 MaxSitesToShowEdges = 100000;
502 Если (TotalSites > MaxSitesToShowEdges)
504   Вызывает UE_LOGF(LogFractureTool, Warning, "Voronoi diagram(s) number of sites too large; will not display Voronoi diagram edges")
505   Вызывает RestoreEditorViewFlags()
506   Завершает вызов без значения
508 Цикл — for (int32 CollectionIdx = 0; CollectionIdx < DiagramResults.Num(); ++CollectionIdx)
510   Объявляет — const FCellDiagramResult& Result = DiagramResults[CollectionIdx];
511   Вызывает check(CollectionIdx == Result.SourceComponentIdx)
512   Вызывает EdgesMappings.AddMapping(CollectionIdx, Result.BoneIdx, VoronoiLineSets.Num())
513   Объявляет — UGeometryCollectionComponent* Component = VisualizedCollections[CollectionIdx].Get();
514   Если (!ensure(Component))
516     Переходит к следующей итерации — continue;
518   Объявляет — int32 NumBoundaries = Result.Diagram.PlaneBoundaries.Num();
519   Если (CutterSettings->bDrawDiagram && NumBoundaries > 0)
521     Объявляет — ULineSetComponent* VoronoiLineSet = NewObject<ULineSetComponent>(Component);
522     Вызывает VoronoiLineSet->SetupAttachment(Component)
523     Вызывает VoronoiLineSet->SetLineMaterial(ToolSetupUtil::GetDefaultLineComponentMaterial(nullptr, false))
526     Вызывает VoronoiLineSet->RegisterComponent()
527     Объявляет — int32 NumLines = 0;
528     Цикл — for (int32 BoundaryIdx = 0; BoundaryIdx < NumBoundaries; ++BoundaryIdx)
530       Обновляет NumLines операцией += с Result.Diagram.PlaneBoundaries[BoundaryIdx].Num()
532     Объявляет — int32 LinesPerIndexHint = NumLines / NumBoundaries + 1;
533     Объявляет — FVector Origin = Result.Transform.GetTranslation();
534     Вызывает VoronoiLineSet->AddLines( NumBoundaries, [&](int32 BoundaryIdx, TArray<FRenderableLine>& LinesOut) { const TArray<int32>& Boundary = Result.Diagram.PlaneBoundaries[BoundaryIdx]; TPair<int32, int32> Cells = Result.Diagram.PlaneCells[BoundaryIdx]; int32 Cell = Cells.Key > -1 ? Cells.Key : Cells.Value; for (int32 PrevIdx = Boundary.Num() - 1, Idx = 0; Idx < Boundary.Num(); PrevIdx = Idx++) { FVector A = Result.Transform.InverseTransformPosition(Result.Diagram.PlaneBoundaryVertices[Boundary[PrevIdx]] + Origin); FVector B = Result.Transform.InverseTransformPosition(Result.Diagram.PlaneBoundaryVertices[Boundary[Idx]] + Origin); LinesOut.Emplace(A, B, Colors[Cell % 100], 1.3, .1); } }, LinesPerIndexHint, false)
551     Вызывает VoronoiLineSets.Add(VoronoiLineSet)
555 Если (VoronoiLineSets.Num() > 0)
557   Вызывает OverrideEditorViewFlagsForLineRendering()
558   Вызывает UpdateLineSetExplodedVectors()
560 Иначе
562   Вызывает RestoreEditorViewFlags()
```

<a id="sym-219254"></a>

## UFractureToolVoronoiCutterBase::AddLineVisualizations::__anon152dca550702

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 537 · function

```
UFractureToolVoronoiCutterBase::AddLineVisualizations::__anon152dca550702(int32 BoundaryIdx, TArray<FRenderableLine>& LinesOut)
```

Лямбда AST · строки 537–548

```
536 Захват лямбды — [&]
538 Объявляет — const TArray<int32>& Boundary = Result.Diagram.PlaneBoundaries[BoundaryIdx];
539 Объявляет — TPair<int32, int32> Cells = Result.Diagram.PlaneCells[BoundaryIdx];
540 Объявляет — int32 Cell = Cells.Key > -1 ? Cells.Key : Cells.Value;
541 Цикл — for (int32 PrevIdx = Boundary.Num() - 1, Idx = 0; Idx < Boundary.Num(); PrevIdx = Idx++)
543   Объявляет — FVector A = Result.Transform.InverseTransformPosition(Result.Diagram.PlaneBoundaryVertices[Boundary[PrevIdx]] + Origin);
544   Объявляет — FVector B = Result.Transform.InverseTransformPosition(Result.Diagram.PlaneBoundaryVertices[Boundary[Idx]] + Origin);
546   Вызывает LinesOut.Emplace(A, B, Colors[Cell % 100], 1.3, .1)
```

<a id="sym-219255"></a>

## UFractureToolVoronoiCutterBase::UpdateVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 566 · function

```
void UFractureToolVoronoiCutterBase::UpdateVisualizations(TArray<FFractureToolContext> & FractureContexts)
```

AST · строки 566–609

```
568 Вызывает ClearVisualizations()
570 Объявляет — int32 MaxSitesToShowSites = 1000000;
571 Объявляет — bool bEstAboveMaxSites = false;
573 Вызывает DiagramInputs.Reset(FractureContexts.Num())
574 Записывает в bDiagramUpdated значение true
576 Перебор — for (FFractureToolContext& FractureContext : FractureContexts)
578   Если (!FractureContext.GetBounds().IsValid)
580     Переходит к следующей итерации — continue;
582   Объявляет — int32 CollectionIdx = VisualizedCollections.Emplace(FractureContext.GetGeometryCollectionComponent());
583   Объявляет — int32 BoneIdx = FractureContext.GetSelection().Num() == 1 ? FractureContext.GetSelection()[0] : INDEX_NONE;
584   Вызывает SitesMappings.AddMapping(CollectionIdx, BoneIdx, VoronoiSites.Num())
587   Объявляет — TArray<FVector> LocalVoronoiSites;
588   Вызывает GenerateVoronoiSites(FractureContext, LocalVoronoiSites)
590   Объявляет — FVoronoiDiagramInput& Diagram = DiagramInputs.Emplace_GetRef();
591   Записывает в Diagram.Bounds значение GetVoronoiBounds(FractureContext, LocalVoronoiSites)
592   Записывает в Diagram.Sites значение LocalVoronoiSites
593   Записывает в Diagram.SourceComponentIdx значение CollectionIdx
594   Записывает в Diagram.Transform значение FractureContext.GetTransform()
595   Записывает в Diagram.BoneIdx значение BoneIdx
596   Записывает в Diagram.NoiseSeed значение FractureContext.GetSeed()
599   Если (LocalVoronoiSites.Num() * FractureContexts.Num() > MaxSitesToShowSites || VoronoiSites.Num() + LocalVoronoiSites.Num() > MaxSitesToShowSites)
601     Вызывает UE_LOGF(LogFractureTool, Warning, "Voronoi diagram(s) number of sites too large; will not display Voronoi diagram sites")
602     Вызывает ClearVisualizations()
603     Выходит из ближайшего цикла или switch — break;
605   Вызывает VoronoiSites.Append(LocalVoronoiSites)
608 Вызывает RestoreEditorViewFlags()
```

<a id="sym-219256"></a>

## UFractureToolVoronoiCutterBase::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 611 · function

```
void UFractureToolVoronoiCutterBase::FractureContextChanged()
```

AST · строки 611–616

```
613 Вызывает UpdateDefaultRandomSeed()
614 Объявляет — TArray<FFractureToolContext> FractureContexts = GetFractureToolContexts();
615 Вызывает UpdateVisualizations(FractureContexts)
```

<a id="sym-219257"></a>

## FVoronoiFractureOp::FVoronoiFractureOp

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 622 · function

```
FVoronoiFractureOp::FVoronoiFractureOp(const FGeometryCollection & SourceCollection)
```

AST · строки 622–623

```
622 Инициализирует — : FGeometryCollectionFractureOperator(SourceCollection)
623 Пустое тело функции.
```

<a id="sym-219258"></a>

## FVoronoiFractureOp::~FVoronoiFractureOp

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 625 · prototype

```
FVoronoiFractureOp::~FVoronoiFractureOp()
```

Явное объявление · строки 625–625

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-219259"></a>

## FVoronoiFractureOp::CalculateResult

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 640 · function

```
void FVoronoiFractureOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 640–672

```
643 Объявляет — FProgressCancel::FProgressScope VoronoiDiagramProgress = FProgressCancel::CreateScopeTo(Progress, .01f, LOCTEXT("ComputingVoronoiDiagramMessage", "Computing Voronoi Diagram"));
646 Объявляет — FVector Origin = Transform.GetTranslation();
647 Перебор — for (FVector& Site : Sites)
649   Обновляет Site операцией -= с Origin
651 Обновляет Bounds.Min операцией -= с Origin
652 Обновляет Bounds.Max операцией -= с Origin
653 Объявляет — FVoronoiDiagram Voronoi(Sites, Bounds, .1f);
655 Объявляет — FPlanarCells VoronoiPlanarCells = FPlanarCells(Sites, Voronoi);
656 Записывает в VoronoiPlanarCells.InternalSurfaceMaterials.NoiseSettings значение NoiseSettings
658 Если (Progress && Progress->Cancelled())
660   Завершает вызов без значения
663 Вызывает VoronoiDiagramProgress.Done()
666 Объявляет — FProgressCancel::FProgressScope FractureMeshProgress = FProgressCancel::CreateScopeTo(Progress, 1, LOCTEXT("FractureMeshMessage", "Fracturing Mesh"));
669 Записывает в ResultGeometryIndex значение CutMultipleWithPlanarCells(VoronoiPlanarCells, *CollectionCopy, Selection, Grout, PointSpacing, Seed, Transform, true, true, Progress, Origin, FIslandSplitSettings(bSplitIslands, CloseVertexDistance, VertexToSurfaceBridgeDistance))
671 Вызывает SetResult(MoveTemp(CollectionCopy))
```

<a id="sym-219260"></a>

## UFractureToolVoronoiCutterBase::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 676 · function

```
int32 UFractureToolVoronoiCutterBase::ExecuteFracture(const FFractureToolContext & FractureContext)
```

AST · строки 676–708

```
678 Если (FractureContext.IsValid())
680   Объявляет — TArray<FVector> Sites;
681   Вызывает GenerateVoronoiSites(FractureContext, Sites)
682   Объявляет — FBox VoronoiBounds = GetVoronoiBounds(FractureContext, Sites);
684   Объявляет — TUniquePtr<FVoronoiFractureOp> VoronoiOp = MakeUnique<FVoronoiFractureOp>(*(FractureContext.GetGeometryCollection()));
685   Записывает в VoronoiOp->Bounds значение VoronoiBounds
686   Записывает в VoronoiOp->Selection значение FractureContext.GetSelection()
687   Записывает в VoronoiOp->Grout значение CutterSettings->Grout
688   Записывает в VoronoiOp->PointSpacing значение CollisionSettings->GetPointSpacing()
689   Записывает в VoronoiOp->Sites значение Sites
690   Записывает в VoronoiOp->bSplitIslands значение CutterSettings->bSplitIslands
691   Записывает в VoronoiOp->CloseVertexDistance значение CutterSettings->CloseVertexDistance
692   Записывает в VoronoiOp->VertexToSurfaceBridgeDistance значение CutterSettings->VertexToSurfaceBridgeDistance
693   Если (CutterSettings->Amplitude > 0.0f)
695     Объявляет — FNoiseSettings Settings;
696     Вызывает CutterSettings->TransferNoiseSettings(Settings)
697     Записывает в VoronoiOp->NoiseSettings значение Settings
699   Записывает в VoronoiOp->Seed значение FractureContext.GetSeed()
700   Записывает в VoronoiOp->Transform значение FractureContext.GetTransform()
702   Объявляет — int Result = RunCancellableGeometryCollectionOp<FVoronoiFractureOp>(*(FractureContext.GetGeometryCollection()), MoveTemp(VoronoiOp), LOCTEXT("ComputingVoronoiFractureMessage", "Computing Voronoi Fracture"));
704   Возвращает Result
707 Возвращает INDEX_NONE
```

<a id="sym-219261"></a>

## UFractureToolVoronoiCutterBase::ClearMeshes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 710 · function

```
void UFractureToolVoronoiCutterBase::ClearMeshes()
```

AST · строки 710–721

```
712 Перебор — for (UDynamicMeshComponent* NoisePreview : VoronoiNoisePreviews)
714   Если (NoisePreview)
716     Вызывает NoisePreview->UnregisterComponent()
717     Вызывает NoisePreview->DestroyComponent()
720 Вызывает VoronoiNoisePreviews.Empty()
```

<a id="sym-219262"></a>

## UFractureToolVoronoiCutterBase::GetVoronoiBounds

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.cpp, строка 723 · function

```
FBox UFractureToolVoronoiCutterBase::GetVoronoiBounds(const FFractureToolContext & FractureContext,const TArray<FVector> & Sites) const
```

AST · строки 723–732

```
725 Объявляет — FBox VoronoiBounds = FractureContext.GetWorldBounds();
726 Если (Sites.Num() > 0)
728   Обновляет VoronoiBounds операцией += с FBox(Sites)
731 Возвращает VoronoiBounds.ExpandBy(CutterSettings->GetMaxVertexMovement() + KINDA_SMALL_NUMBER)
```

<a id="sym-219263"></a>

## UFractureCutterSettings::UFractureCutterSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 29 · function

```
UFractureCutterSettings::UFractureCutterSettings(const FObjectInitializer & ObjInit)
```

AST · строки 29–42

```
30 Инициализирует — : Super(ObjInit) , RandomSeed(-1) , ChanceToFracture(1.0) , bGroupFracture(true) , bDrawSites(false) , bDrawDiagram(true) , Amplitude(0.0f) , Frequency(0.1f) , Persistence(0.5f) , Lacunarity(2.0f) , OctaveNumber(4) , PointSpacing(10)
42 Пустое тело функции.
```

<a id="sym-219264"></a>

## UFractureCutterSettings::TransferNoiseSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 44 · prototype

```
void UFractureCutterSettings::TransferNoiseSettings(FNoiseSettings & NoiseSettingsOut)
```

[Разбор связанной реализации](symbols-0220.md#sym-219233)

<a id="sym-219265"></a>

## UFractureCutterSettings::GetMaterialNamesFunc

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 51 · function

```
const TArray<FString> & UFractureCutterSettings::GetMaterialNamesFunc()
```

Границы Ctags · строки 51–51

```
51 Возвращает ActiveMaterialNamesList
```

<a id="sym-219266"></a>

## UFractureCutterSettings::UpdateActiveMaterialNames

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 53 · function

```
void UFractureCutterSettings::UpdateActiveMaterialNames(TArray<FString> InMaterialNamesList)
```

AST · строки 53–60

```
55 Записывает в ActiveMaterialNamesList значение InMaterialNamesList
56 Если (!ActiveMaterialNamesList.Contains(InternalMaterial))
58   Записывает в InternalMaterial значение ActiveMaterialNamesList.IsEmpty() ? FString() : ActiveMaterialNamesList[0]
```

<a id="sym-219267"></a>

## UFractureCutterSettings::GetInternalMaterialID

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 63 · function

```
int32 UFractureCutterSettings::GetInternalMaterialID()
```

AST · строки 63–67

```
65 Объявляет — int32 NameIndex = ActiveMaterialNamesList.Find(InternalMaterial);
66 Возвращает FMath::Max((int32)INDEX_NONE, NameIndex - 1)
```

<a id="sym-219268"></a>

## UFractureCutterSettings::GetMaxVertexMovement

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 169 · function

```
float UFractureCutterSettings::GetMaxVertexMovement()
```

AST · строки 169–178

```
171 Объявляет — float MaxDisp = Grout;
172 Объявляет — float AmplitudeScaled = Amplitude;
173 Цикл — for (int32 OctaveIdx = 0; OctaveIdx < OctaveNumber; OctaveIdx++, AmplitudeScaled *= Persistence)
175   Обновляет MaxDisp операцией += с FMath::Abs(AmplitudeScaled)
177 Возвращает MaxDisp
```

<a id="sym-219269"></a>

## UFractureCollisionSettings::UFractureCollisionSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 193 · function

```
UFractureCollisionSettings::UFractureCollisionSettings(const FObjectInitializer & ObjInit)
```

AST · строки 193–194

```
194 Инициализирует — : Super(ObjInit)
194 Пустое тело функции.
```

<a id="sym-219270"></a>

## UFractureCollisionSettings::GetPointSpacing

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 213 · function

```
float UFractureCollisionSettings::GetPointSpacing()
```

Выбирает возвращаемое выражение по условию bAddSamplesForCollision. При истинном условии вычисляется PointSpacing, при ложном — 0.0f.

AST · строки 213–216

```
215 Возвращает bAddSamplesForCollision ? PointSpacing : 0.0f
```

<a id="sym-219271"></a>

## UFractureToolCutterBase::UFractureToolCutterBase

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 227 · prototype

```
UFractureToolCutterBase::UFractureToolCutterBase(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219234)

<a id="sym-219272"></a>

## UFractureToolCutterBase::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 230 · function

```
FText UFractureToolCutterBase::GetApplyText() const
```

AST · строки 230–230

```
230 Возвращает FText(NSLOCTEXT("Fracture", "ExecuteFracture", "Fracture"))
```

<a id="sym-219273"></a>

## UFractureToolCutterBase::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 232 · prototype

```
bool UFractureToolCutterBase::CanExecute() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219235)

<a id="sym-219274"></a>

## UFractureToolCutterBase::GetFractureToolContexts

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 234 · prototype

```
TArray<FFractureToolContext> UFractureToolCutterBase::GetFractureToolContexts() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219236)

<a id="sym-219275"></a>

## UFractureToolCutterBase::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 236 · function

```
void UFractureToolCutterBase::FractureContextChanged()
```

Передаёт управление UpdateDefaultRandomSeed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает UpdateDefaultRandomSeed()
```

<a id="sym-219276"></a>

## UFractureToolCutterBase::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 241 · function

```
void UFractureToolCutterBase::Setup(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 241–248

```
243 Вызывает Super::Setup(InToolkit)
244 Вызывает CutterSettings->UpdateActiveMaterialNames(GetSelectedComponentMaterialNames(true))
245 Записывает в CutterSettings->OwnerTool значение this
246 Записывает в CollisionSettings->OwnerTool значение this
247 Вызывает ConfigureCutterSettings()
```

<a id="sym-219277"></a>

## UFractureToolCutterBase::ConfigureCutterSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 251 · function

```
void UFractureToolCutterBase::ConfigureCutterSettings()
```

AST · строки 251–259

```
253 Записывает в CutterSettings->bGroupFractureToggleEnabled значение true
254 Записывает в CutterSettings->bDrawSitesToggleEnabled значение true
255 Записывает в CutterSettings->bNoisePreviewToggleEnabled значение true
256 Записывает в CutterSettings->bNoisePreviewHasScale значение false
257 Записывает в CutterSettings->bGroutSettingEnabled значение true
258 Записывает в CutterSettings->bNoiseSettingsEnabled значение true
```

<a id="sym-219278"></a>

## UFractureToolCutterBase::SelectedBonesChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 261 · function

```
void UFractureToolCutterBase::SelectedBonesChanged()
```

AST · строки 261–265

```
263 Вызывает Super::SelectedBonesChanged()
264 Вызывает CutterSettings->UpdateActiveMaterialNames(GetSelectedComponentMaterialNames(true))
```

<a id="sym-219279"></a>

## UFractureToolCutterBase::GetCombinedBounds

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 267 · prototype

```
FBox UFractureToolCutterBase::GetCombinedBounds(const TArray<FFractureToolContext> & Contexts) const
```

[Разбор связанной реализации](symbols-0220.md#sym-219237)

<a id="sym-219280"></a>

## UFractureToolCutterBase::PostFractureProcess

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 270 · prototype

```
void UFractureToolCutterBase::PostFractureProcess(const FFractureToolContext & FractureContext,int32 FirstNewGeometryIndex)
```

[Разбор связанной реализации](symbols-0220.md#sym-219239)

Комментарий исходника

```
Post-processing; sets user-specified internal material on fracture (if not automatic)
```

<a id="sym-219281"></a>

## UFractureToolCutterBase::UpdateUseGizmo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 272 · function

```
void UFractureToolCutterBase::UpdateUseGizmo(bool bUseGizmo)
```

Передаёт управление SetMandateGroupFracture с аргументами bUseGizmo. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает SetMandateGroupFracture(bUseGizmo)
```

<a id="sym-219282"></a>

## UFractureToolCutterBase::SetMandateGroupFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 277 · function

```
void UFractureToolCutterBase::SetMandateGroupFracture(bool bMandateGroupFracture)
```

AST · строки 277–284

```
279 Записывает в CutterSettings->bGroupFractureToggleEnabled значение !bMandateGroupFracture
280 Если (bMandateGroupFracture)
282   Записывает в CutterSettings->bGroupFracture значение true
```

<a id="sym-219283"></a>

## UFractureToolCutterBase::UpdateDefaultRandomSeed

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 295 · prototype

```
void UFractureToolCutterBase::UpdateDefaultRandomSeed()
```

[Разбор связанной реализации](symbols-0220.md#sym-219238)

Комментарий исходника

```
Manage which seed to use when no specific random seed is specified, to control when the seed changes
(primarily to avoid the seed changing between creating the preview and doing the actual cut)
```

<a id="sym-219284"></a>

## FCellDiagramResult::FCellDiagramResult

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 313 · function

```
FCellDiagramResult::FCellDiagramResult(FPlanarCells Diagram,int32 SourceComponentIdx,int32 BoneIdx,FTransform Transform,FBox Bounds,int32 NoiseSeed)
```

AST · строки 313–315

```
314 Инициализирует — : Diagram(Diagram), SourceComponentIdx(SourceComponentIdx), BoneIdx(BoneIdx), Transform(Transform), Bounds(Bounds), NoiseSeed(NoiseSeed)
315 Пустое тело функции.
```

<a id="sym-219285"></a>

## FCellNoisePreviewOp::FCellNoisePreviewOp

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 336 · function

```
FCellNoisePreviewOp::FCellNoisePreviewOp(TArray<FCellDiagramResult> && ComputedDiagrams)
```

AST · строки 336–337

```
336 Инициализирует — : ComputedDiagrams(MoveTemp(ComputedDiagrams))
337 Пустое тело функции.
```

<a id="sym-219286"></a>

## FCellNoisePreviewOp::~FCellNoisePreviewOp

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 338 · prototype

```
FCellNoisePreviewOp::~FCellNoisePreviewOp()
```

Явное объявление · строки 338–338

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-219287"></a>

## FCellNoisePreviewOp::CalculateResult

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 347 · prototype

```
void FCellNoisePreviewOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0220.md#sym-219240)

Комментарий исходника

```
TGenericDataOperator interface:
```

<a id="sym-219288"></a>

## FVoronoiCellsOp::FVoronoiCellsOp

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 354 · function

```
FVoronoiCellsOp::FVoronoiCellsOp(TArray<FVoronoiDiagramInput> && Inputs)
```

AST · строки 354–355

```
354 Инициализирует — : Diagrams(MoveTemp(Inputs))
355 Пустое тело функции.
```

<a id="sym-219289"></a>

## FVoronoiCellsOp::~FVoronoiCellsOp

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 357 · prototype

```
FVoronoiCellsOp::~FVoronoiCellsOp()
```

Явное объявление · строки 357–357

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-219290"></a>

## FVoronoiCellsOp::CalculateResult

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 362 · prototype

```
void FVoronoiCellsOp::CalculateResult(FProgressCancel * Progress)
```

[Разбор связанной реализации](symbols-0220.md#sym-219242)

Комментарий исходника

```
TGenericDataOperator interface:
```

<a id="sym-219291"></a>

## UFractureToolVoronoiCutterBase::UFractureToolVoronoiCutterBase

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 372 · prototype

```
UFractureToolVoronoiCutterBase::UFractureToolVoronoiCutterBase(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219243)

<a id="sym-219292"></a>

## UFractureToolVoronoiCutterBase::OnTick

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 374 · prototype

```
void UFractureToolVoronoiCutterBase::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0220.md#sym-219245)

<a id="sym-219293"></a>

## UFractureToolVoronoiCutterBase::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 375 · prototype

```
void UFractureToolVoronoiCutterBase::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0220.md#sym-219248)

<a id="sym-219294"></a>

## UFractureToolVoronoiCutterBase::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 377 · prototype

```
void UFractureToolVoronoiCutterBase::FractureContextChanged()
```

[Разбор связанной реализации](symbols-0220.md#sym-219256)

<a id="sym-219295"></a>

## UFractureToolVoronoiCutterBase::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 378 · prototype

```
int32 UFractureToolVoronoiCutterBase::ExecuteFracture(const FFractureToolContext & FractureContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219260)

<a id="sym-219296"></a>

## UFractureToolVoronoiCutterBase::GenerateVoronoiSites

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 381 · function

```
void UFractureToolVoronoiCutterBase::GenerateVoronoiSites(const FFractureToolContext & Context,TArray<FVector> & Sites)
```

AST · строки 381–381

```
381 Пустое тело функции.
```

<a id="sym-219297"></a>

## UFractureToolVoronoiCutterBase::GetVoronoiBounds

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 383 · prototype

```
FBox UFractureToolVoronoiCutterBase::GetVoronoiBounds(const FFractureToolContext & FractureContext,const TArray<FVector> & Sites) const
```

[Разбор связанной реализации](symbols-0220.md#sym-219262)

<a id="sym-219298"></a>

## UFractureToolVoronoiCutterBase::ClearVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 385 · function

```
void UFractureToolVoronoiCutterBase::ClearVisualizations()
```

AST · строки 385–398

```
387 Вызывает Super::ClearVisualizations()
388 Вызывает VoronoiSites.Empty()
389 Вызывает SitesMappings.Empty()
390 Вызывает ClearEdges()
391 Вызывает ClearMeshes()
392 Если (ComputeCells)
394   Вызывает UE::Fracture::CancelBackgroundTask<FVoronoiCellsOp>(ComputeCells)
395   Вызывает UE::Fracture::CancelBackgroundTask<FCellNoisePreviewOp>(ComputeNoisePreview)
396   Записывает в ComputeRelaunchDelay значение .5
```

<a id="sym-219299"></a>

## UFractureToolVoronoiCutterBase::ClearEdges

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 400 · function

```
void UFractureToolVoronoiCutterBase::ClearEdges()
```

AST · строки 400–412

```
402 Вызывает CellMember.Empty()
403 Вызывает EdgesMappings.Empty()
404 Перебор — for (ULineSetComponent* Lines : VoronoiLineSets)
406   Если (Lines)
408     Вызывает Lines->DestroyComponent()
411 Вызывает VoronoiLineSets.Empty()
```

<a id="sym-219300"></a>

## UFractureToolVoronoiCutterBase::ClearMeshes

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 414 · prototype

```
void UFractureToolVoronoiCutterBase::ClearMeshes()
```

[Разбор связанной реализации](symbols-0220.md#sym-219261)

<a id="sym-219301"></a>

## UFractureToolVoronoiCutterBase::UpdateVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 416 · prototype

```
void UFractureToolVoronoiCutterBase::UpdateVisualizations(TArray<FFractureToolContext> & FractureContexts)
```

[Разбор связанной реализации](symbols-0220.md#sym-219255)

<a id="sym-219302"></a>

## UFractureToolVoronoiCutterBase::AddLineVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 417 · prototype

```
void UFractureToolVoronoiCutterBase::AddLineVisualizations(TArray<FCellDiagramResult> & DiagramResults)
```

[Разбор связанной реализации](symbols-0220.md#sym-219253)

<a id="sym-219303"></a>

## UFractureToolVoronoiCutterBase::AddNoiseVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 418 · prototype

```
void UFractureToolVoronoiCutterBase::AddNoiseVisualizations(TArray<FCellNoisePreviewResult> & NoiseResults)
```

[Разбор связанной реализации](symbols-0220.md#sym-219252)

<a id="sym-219304"></a>

## UFractureToolVoronoiCutterBase::UpdateLineSetExplodedVectors

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 444 · prototype

```
void UFractureToolVoronoiCutterBase::UpdateLineSetExplodedVectors()
```

[Разбор связанной реализации](symbols-0220.md#sym-219250)

<a id="sym-219305"></a>

## UFractureTransformGizmoSettings::UFractureTransformGizmoSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 457 · prototype

```
UFractureTransformGizmoSettings::UFractureTransformGizmoSettings(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219227)

<a id="sym-219306"></a>

## UFractureTransformGizmoSettings::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 459 · prototype

```
void UFractureTransformGizmoSettings::Setup(UFractureToolCutterBase * Cutter,ETransformGizmoSubElements GizmoElements=ETransformGizmoSubElements::StandardTranslateRotate)
```

[Разбор связанной реализации](symbols-0220.md#sym-219231)

<a id="sym-219307"></a>

## UFractureTransformGizmoSettings::Shutdown

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 460 · prototype

```
void UFractureTransformGizmoSettings::Shutdown()
```

[Разбор связанной реализации](symbols-0220.md#sym-219232)

<a id="sym-219308"></a>

## UFractureTransformGizmoSettings::PostEditChangeProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 462 · prototype

```
void UFractureTransformGizmoSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0220.md#sym-219229)

<a id="sym-219309"></a>

## UFractureTransformGizmoSettings::TransformChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 464 · prototype

```
void UFractureTransformGizmoSettings::TransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0220.md#sym-219230)

<a id="sym-219310"></a>

## UFractureTransformGizmoSettings::ResetGizmo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 466 · prototype

```
void UFractureTransformGizmoSettings::ResetGizmo(bool bResetRotation=false)
```

[Разбор связанной реализации](symbols-0220.md#sym-219228)

<a id="sym-219311"></a>

## UFractureTransformGizmoSettings::IsGizmoEnabled

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 468 · function

```
bool UFractureTransformGizmoSettings::IsGizmoEnabled()
```

AST · строки 468–471

```
470 Возвращает bUseGizmo && TransformGizmo && TransformGizmo->IsVisible()
```

<a id="sym-219312"></a>

## UFractureTransformGizmoSettings::GetTransform

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolCutter.h, строка 473 · function

```
FTransform UFractureTransformGizmoSettings::GetTransform()
```

Возвращает результат TransformProxy->GetTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–476

```
475 Возвращает TransformProxy->GetTransform()
```

<a id="sym-219313"></a>

## UFractureToolDeleteBranch::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 20 · function

```
FText UFractureToolDeleteBranch::GetDisplayText() const
```

AST · строки 20–23

```
22 Возвращает FText(NSLOCTEXT("FractureToolEditingOps", "FractureToolDeleteBranch", "Delete"))
```

<a id="sym-219314"></a>

## UFractureToolDeleteBranch::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 25 · function

```
FText UFractureToolDeleteBranch::GetTooltipText() const
```

AST · строки 25–28

```
27 Возвращает FText(NSLOCTEXT("FractureToolEditingOps", "FractureToolDeleteBranchTooltip", "Delete all nodes in selected branch. Empty clusters will be eliminated."))
```

<a id="sym-219315"></a>

## UFractureToolDeleteBranch::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 30 · function

```
FSlateIcon UFractureToolDeleteBranch::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.DeleteBranch". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.DeleteBranch")
```

<a id="sym-219316"></a>

## UFractureToolDeleteBranch::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 35 · function

```
void UFractureToolDeleteBranch::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 35–39

```
37 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "DeleteBranch", "Prune", "Delete all nodes in selected branch. Empty clusters will be eliminated.", EUserInterfaceActionType::Button, FInputChord())
38 Записывает в BindingContext->DeleteBranch значение UICommandInfo
```

<a id="sym-219317"></a>

## UFractureToolDeleteBranch::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 41 · function

```
void UFractureToolDeleteBranch::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 41–108

```
43 Если (InToolkit.IsValid())
45   Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteBranch", "Prune"));
47   Объявляет — FFractureEditorModeToolkit* Toolkit = InToolkit.Pin().Get();
49   Объявляет — TArray<FFractureToolContext> Contexts = GetFractureToolContexts();
51   Перебор — for (FFractureToolContext& Context : Contexts)
53     Если (Context.GetGeometryCollection())
55       Объявляет — FGeometryCollectionEdit Edit(Context.GetGeometryCollectionComponent(), GeometryCollection::EEditUpdate::RestPhysicsDynamic);
56       Объявляет — FGeometryCollection* GeometryCollection = Context.GetGeometryCollection().Get();
57       Объявляет — UGeometryCollection* FracturedGeometryCollection = Context.GetFracturedGeometryCollection();
59       Объявляет — const TManagedArray<int32>& ExemplarIndex = GeometryCollection->ExemplarIndex;
60       Объявляет — const TManagedArray<TSet<int32>>& Children = GeometryCollection->Children;
63       Вызывает Context.RemoveRootNodes()
64       Вызывает Context.Sanitize()
66       Объявляет — TArray<int32> NodesForDeletion;
68       Перебор — for (int32 Select : Context.GetSelection())
70         Вызывает FGeometryCollectionClusteringUtility::RecursiveAddAllChildren(Children, Select, NodesForDeletion)
74       Объявляет — TArray<int32> UninstancedExemplars;
75       Вызывает UninstancedExemplars.Reserve(NodesForDeletion.Num())
76       Перебор — for (int32 DeleteNode : NodesForDeletion)
78         Если (ExemplarIndex[DeleteNode] > INDEX_NONE)
80           Если ((--FracturedGeometryCollection->EmbeddedGeometryExemplar[ExemplarIndex[DeleteNode]].InstanceCount) < 1)
82             Вызывает UE_LOGF(LogFractureTool, Warning, "Exemplar Index %d is empty. Removing Exemplar from Geometry Collection.", ExemplarIndex[DeleteNode])
83             Вызывает UninstancedExemplars.Add(ExemplarIndex[DeleteNode])
88       Вызывает UninstancedExemplars.Sort()
89       Вызывает FracturedGeometryCollection->RemoveExemplars(UninstancedExemplars)
90       Вызывает GeometryCollection->ReindexExemplarIndices(UninstancedExemplars)
92       Вызывает NodesForDeletion.Sort()
93       Вызывает GeometryCollection->RemoveElements(FGeometryCollection::TransformGroup, NodesForDeletion)
95       Вызывает FGeometryCollectionClusteringUtility::RemoveDanglingClusters(GeometryCollection)
97       Вызывает Context.GetGeometryCollectionComponent()->InitializeEmbeddedGeometry()
100       Вызывает ClearProximity(Context.GetGeometryCollection().Get())
102       Вызывает Refresh(Context, Toolkit, true)
106   Вызывает SetOutlinerComponents(Contexts, Toolkit)
```

<a id="sym-219318"></a>

## UFractureToolMergeSelected::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 112 · function

```
FText UFractureToolMergeSelected::GetDisplayText() const
```

AST · строки 112–115

```
114 Возвращает FText(NSLOCTEXT("FractureToolEditingOps", "FractureToolMergeSelected", "Merge"))
```

<a id="sym-219319"></a>

## UFractureToolMergeSelected::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 117 · function

```
FText UFractureToolMergeSelected::GetTooltipText() const
```

AST · строки 117–120

```
119 Возвращает FText(NSLOCTEXT("FractureToolEditingOps", "FractureToolMergeSelectedTooltip", "Merge all selected nodes into one node."))
```

<a id="sym-219320"></a>

## UFractureToolMergeSelected::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 122 · function

```
FSlateIcon UFractureToolMergeSelected::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.MergeSelected". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.MergeSelected")
```

<a id="sym-219321"></a>

## UFractureToolMergeSelected::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 127 · function

```
void UFractureToolMergeSelected::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 127–131

```
129 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "MergeSelected", "GeoMrg", "Merge all selected nodes into one node.", EUserInterfaceActionType::Button, FInputChord())
130 Записывает в BindingContext->MergeSelected значение UICommandInfo
```

<a id="sym-219322"></a>

## UFractureToolMergeSelected::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 133 · function

```
void UFractureToolMergeSelected::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 133–166

```
135 Если (InToolkit.IsValid())
137   Объявляет — FScopedTransaction Transaction(LOCTEXT("MergeSelected", "Merge Selected"));
139   Объявляет — FFractureEditorModeToolkit* Toolkit = InToolkit.Pin().Get();
141   Объявляет — TArray<FFractureToolContext> Contexts = GetFractureToolContexts();
143   Перебор — for (FFractureToolContext& Context : Contexts)
145     Если (Context.GetGeometryCollection())
147       Объявляет — FGeometryCollectionEdit Edit(Context.GetGeometryCollectionComponent(), GeometryCollection::EEditUpdate::RestPhysicsDynamic);
148       Объявляет — FGeometryCollection* GeometryCollection = Context.GetGeometryCollection().Get();
150       Вызывает Context.Sanitize()
152       Объявляет — const TArray<int32>& NodesForMerge = Context.GetSelection();
154       Объявляет — constexpr bool bBooleanUnion = false;
155       Вызывает MergeAllSelectedBones(*GeometryCollection, NodesForMerge, bBooleanUnion)
158       Вызывает ClearProximity(Context.GetGeometryCollection().Get())
160       Вызывает Refresh(Context, Toolkit, true)
164   Вызывает SetOutlinerComponents(Contexts, Toolkit)
```

<a id="sym-219323"></a>

## UFractureToolSplitSelected::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 169 · function

```
FText UFractureToolSplitSelected::GetDisplayText() const
```

AST · строки 169–172

```
171 Возвращает FText(NSLOCTEXT("FractureToolEditingOps", "FractureToolSplitSelected", "Split"))
```

<a id="sym-219324"></a>

## UFractureToolSplitSelected::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 174 · function

```
FText UFractureToolSplitSelected::GetTooltipText() const
```

AST · строки 174–177

```
176 Возвращает FText(NSLOCTEXT("FractureToolEditingOps", "FractureToolSplitSelectedTooltip", "Split all selected nodes into their connected component parts."))
```

<a id="sym-219325"></a>

## UFractureToolSplitSelected::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 179 · function

```
FSlateIcon UFractureToolSplitSelected::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.SplitSelected". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.SplitSelected")
```

<a id="sym-219326"></a>

## UFractureToolSplitSelected::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 184 · function

```
void UFractureToolSplitSelected::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 184–188

```
186 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "SplitSelected", "Split", "Split all selected nodes into their connected component parts.", EUserInterfaceActionType::Button, FInputChord())
187 Записывает в BindingContext->SplitSelected значение UICommandInfo
```

<a id="sym-219327"></a>

## UFractureToolSplitSelected::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 190 · function

```
void UFractureToolSplitSelected::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 190–227

```
192 Если (InToolkit.IsValid())
194   Объявляет — FScopedTransaction Transaction(LOCTEXT("SplitSelected", "Split Selected"));
196   Объявляет — FFractureEditorModeToolkit* Toolkit = InToolkit.Pin().Get();
198   Объявляет — TArray<FFractureToolContext> Contexts = GetFractureToolContexts();
200   Перебор — for (FFractureToolContext& Context : Contexts)
202     Если (Context.GetGeometryCollection())
204       Объявляет — FGeometryCollectionEdit Edit(Context.GetGeometryCollectionComponent(), GeometryCollection::EEditUpdate::RestPhysicsDynamic);
205       Объявляет — FGeometryCollection* GeometryCollection = Context.GetGeometryCollection().Get();
207       Вызывает Context.Sanitize()
209       Объявляет — TArray<int32> NodesForSplit;
211       Перебор — for (int32 Select : Context.GetSelection())
213         Вызывает FGeometryCollectionClusteringUtility::GetLeafBones(GeometryCollection, Select, true, NodesForSplit)
216       Вызывает SplitIslands(*GeometryCollection, NodesForSplit, 0, nullptr)
219       Вызывает ClearProximity(Context.GetGeometryCollection().Get())
221       Вызывает Refresh(Context, Toolkit, true)
225   Вызывает SetOutlinerComponents(Contexts, Toolkit)
```

<a id="sym-219328"></a>

## UFractureToolHide::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 231 · function

```
FText UFractureToolHide::GetDisplayText() const
```

AST · строки 231–234

```
233 Возвращает FText(NSLOCTEXT("FractureToolEditingOps", "FractureToolHide", "Hide"))
```

<a id="sym-219329"></a>

## UFractureToolHide::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 236 · function

```
FText UFractureToolHide::GetTooltipText() const
```

AST · строки 236–239

```
238 Возвращает FText(NSLOCTEXT("FractureToolEditingOps", "FractureToolHideTooltip", "Set all geometry in selected branch to invisible."))
```

<a id="sym-219330"></a>

## UFractureToolHide::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 241 · function

```
FSlateIcon UFractureToolHide::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.Hide". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.Hide")
```

<a id="sym-219331"></a>

## UFractureToolHide::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 246 · function

```
void UFractureToolHide::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 246–250

```
248 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "Hide", "Hide", "Set all geometry in selected branch to invisible.", EUserInterfaceActionType::Button, FInputChord())
249 Записывает в BindingContext->Hide значение UICommandInfo
```

<a id="sym-219332"></a>

## UFractureToolHide::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 252 · function

```
void UFractureToolHide::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 252–298

```
254 Если (InToolkit.IsValid())
256   Объявляет — FFractureEditorModeToolkit* Toolkit = InToolkit.Pin().Get();
258   Объявляет — FScopedTransaction Transaction(LOCTEXT("FractureHideTransaction", "Hide"));
260   Объявляет — TArray<FFractureToolContext> Contexts = GetFractureToolContexts();
262   Перебор — for (FFractureToolContext& Context : Contexts)
264     Если (Context.GetGeometryCollection())
266       Объявляет — FGeometryCollectionEdit Edit(Context.GetGeometryCollectionComponent(), GeometryCollection::EEditUpdate::RestPhysicsDynamic);
267       Объявляет — FGeometryCollection* GeometryCollection = Edit.GetRestCollection()->GetGeometryCollection().Get();
268       Объявляет — UGeometryCollection* FracturedGeometryCollection = Context.GetFracturedGeometryCollection();
270       Вызывает Context.ConvertSelectionToRigidNodes()
272       Объявляет — const TManagedArray<int32>& TransformToGeometryIndex = GeometryCollection->TransformToGeometryIndex;
273       Объявляет — const TManagedArray<int32>& FaceStart = GeometryCollection->FaceStart;
274       Объявляет — const TManagedArray<int32>& FaceCount = GeometryCollection->FaceCount;
275       Объявляет — TManagedArray<bool>& Visible = GeometryCollection->Visible;
278       Объявляет — const TArray<int32>& Selection = Context.GetSelection();
279       Перебор — for (int32 Idx : Selection)
282         Если (TransformToGeometryIndex[Idx] > INDEX_NONE)
284           Объявляет — int32 CurrFace = FaceStart[TransformToGeometryIndex[Idx]];
285           Цикл — for (int32 FaceOffset = 0; FaceOffset < FaceCount[TransformToGeometryIndex[Idx]]; ++FaceOffset)
287             Записывает в Visible[CurrFace + FaceOffset] значение false
292       Вызывает Refresh(Context, Toolkit, true)
296   Вызывает SetOutlinerComponents(Contexts, Toolkit)
```

<a id="sym-219333"></a>

## UFractureToolUnhide::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 302 · function

```
FText UFractureToolUnhide::GetDisplayText() const
```

AST · строки 302–305

```
304 Возвращает FText(NSLOCTEXT("FractureToolEditingOps", "FractureToolUnhide", "Hide"))
```

<a id="sym-219334"></a>

## UFractureToolUnhide::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 307 · function

```
FText UFractureToolUnhide::GetTooltipText() const
```

AST · строки 307–310

```
309 Возвращает FText(NSLOCTEXT("FractureToolEditingOps", "FractureToolUnhideTooltip", "Set all geometry in selected branch to visible."))
```

<a id="sym-219335"></a>

## UFractureToolUnhide::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 312 · function

```
FSlateIcon UFractureToolUnhide::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.Unhide". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.Unhide")
```

<a id="sym-219336"></a>

## UFractureToolUnhide::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 317 · function

```
void UFractureToolUnhide::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 317–321

```
319 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "Unhide", "Unhide", "Set all geometry in selected branch to visible.", EUserInterfaceActionType::Button, FInputChord())
320 Записывает в BindingContext->Unhide значение UICommandInfo
```

<a id="sym-219337"></a>

## UFractureToolUnhide::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 323 · function

```
void UFractureToolUnhide::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 323–369

```
325 Если (InToolkit.IsValid())
327   Объявляет — FFractureEditorModeToolkit* Toolkit = InToolkit.Pin().Get();
329   Объявляет — FScopedTransaction Transaction(LOCTEXT("FractureUnhideTransaction", "Unhide"));
331   Объявляет — TArray<FFractureToolContext> Contexts = GetFractureToolContexts();
333   Перебор — for (FFractureToolContext& Context : Contexts)
335     Если (Context.GetGeometryCollection())
337       Объявляет — FGeometryCollectionEdit Edit(Context.GetGeometryCollectionComponent(), GeometryCollection::EEditUpdate::RestPhysicsDynamic);
338       Объявляет — FGeometryCollection* GeometryCollection = Edit.GetRestCollection()->GetGeometryCollection().Get();
339       Объявляет — UGeometryCollection* FracturedGeometryCollection = Context.GetFracturedGeometryCollection();
341       Вызывает Context.ConvertSelectionToRigidNodes()
343       Объявляет — const TManagedArray<int32>& TransformToGeometryIndex = GeometryCollection->TransformToGeometryIndex;
344       Объявляет — const TManagedArray<int32>& FaceStart = GeometryCollection->FaceStart;
345       Объявляет — const TManagedArray<int32>& FaceCount = GeometryCollection->FaceCount;
346       Объявляет — TManagedArray<bool>& Visible = GeometryCollection->Visible;
349       Объявляет — const TArray<int32>& Selection = Context.GetSelection();
350       Перебор — for (int32 Idx : Selection)
353         Если (TransformToGeometryIndex[Idx] > INDEX_NONE)
355           Объявляет — int32 CurrFace = FaceStart[TransformToGeometryIndex[Idx]];
356           Цикл — for (int32 FaceOffset = 0; FaceOffset < FaceCount[TransformToGeometryIndex[Idx]]; ++FaceOffset)
358             Записывает в Visible[CurrFace + FaceOffset] значение true
363       Вызывает Refresh(Context, Toolkit, true)
367   Вызывает SetOutlinerComponents(Contexts, Toolkit)
```

<a id="sym-219338"></a>

## UFractureToolValidate::UFractureToolValidate

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 371 · function

```
UFractureToolValidate::UFractureToolValidate(const FObjectInitializer & ObjInit)
```

AST · строки 371–375

```
371 Инициализирует — : Super(ObjInit)
373 Записывает в ValidationSettings значение NewObject<UFractureValidateSettings>(GetTransientPackage(), UFractureValidateSettings::StaticClass())
374 Записывает в ValidationSettings->OwnerTool значение this
```

<a id="sym-219339"></a>

## UFractureToolValidate::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 378 · function

```
FText UFractureToolValidate::GetDisplayText() const
```

AST · строки 378–381

```
380 Возвращает FText(NSLOCTEXT("FractureToolEditingOps", "FractureToolValidate", "Validate"))
```

<a id="sym-219340"></a>

## UFractureToolValidate::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 383 · function

```
FText UFractureToolValidate::GetTooltipText() const
```

AST · строки 383–386

```
385 Возвращает FText(NSLOCTEXT("FractureToolEditingOps", "FractureToolValidateTooltip", "Ensure that geometry collection is valid and clean."))
```

<a id="sym-219341"></a>

## UFractureToolValidate::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 388 · function

```
FSlateIcon UFractureToolValidate::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.Validate". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–391

```
390 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.Validate")
```

<a id="sym-219342"></a>

## UFractureToolValidate::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 393 · function

```
void UFractureToolValidate::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 393–397

```
395 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "Validate", "Validate", "Ensure that geometry collection is valid and clean.", EUserInterfaceActionType::Button, FInputChord())
396 Записывает в BindingContext->Validate значение UICommandInfo
```

<a id="sym-219343"></a>

## UFractureToolValidate::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 399 · function

```
TArray<UObject * > UFractureToolValidate::GetSettingsObjects() const
```

AST · строки 399–404

```
401 Объявляет — TArray<UObject*> Settings;
402 Вызывает Settings.Add(ValidationSettings)
403 Возвращает Settings
```

<a id="sym-219344"></a>

## UFractureToolValidate::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.cpp, строка 406 · function

```
void UFractureToolValidate::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 406–522

```
408 Если (InToolkit.IsValid())
410   Объявляет — FFractureEditorModeToolkit* Toolkit = InToolkit.Pin().Get();
412   Объявляет — bool bUpdatedCollections = false;
414   Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
415   Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
416   Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
418     Объявляет — bool bDirty = false;
420     Объявляет — FGeometryCollectionEdit GeometryCollectionEdit = GeometryCollectionComponent->EditRestCollection();
421     Если (UGeometryCollection* GeometryCollectionObject = GeometryCollectionEdit.GetRestCollection())
423       Объявляет — TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollectionPtr = GeometryCollectionObject->GetGeometryCollection();
424       Если (FGeometryCollection* GeometryCollection = GeometryCollectionPtr.Get())
426         Объявляет — TManagedArray<int32>& TransformToGeometry = GeometryCollection->TransformToGeometryIndex;
427         Объявляет — constexpr bool bClustersCanHaveGeometry = true;
428         Если (!bClustersCanHaveGeometry)
431           Объявляет — const int32 ElementCount = TransformToGeometry.Num();
432           Цикл — for (int32 Idx = 0; Idx < ElementCount; ++Idx)
434             Если (GeometryCollection->IsClustered(Idx) && TransformToGeometry[Idx] != INDEX_NONE)
436               Записывает в TransformToGeometry[Idx] значение INDEX_NONE
437               Вызывает UE_LOGF(LogFractureTool, Warning, "Removed geometry index from cluster %d.", Idx)
438               Записывает в bDirty значение true
444         Если (ValidationSettings->bRemoveUnreferencedGeometry)
446           Объявляет — TManagedArray<int32>& TransformIndex = GeometryCollection->TransformIndex;
447           Объявляет — const int32 GeometryCount = TransformIndex.Num();
449           Объявляет — TArray<int32> RemoveGeometry;
450           Вызывает RemoveGeometry.Reserve(GeometryCount)
452           Цикл — for (int32 Idx = 0; Idx < GeometryCount; ++Idx)
454             Если ((TransformIndex[Idx] == INDEX_NONE) || (TransformToGeometry[TransformIndex[Idx]] != Idx))
456               Вызывает RemoveGeometry.Add(Idx)
457               Вызывает UE_LOGF(LogFractureTool, Warning, "Removed dangling geometry at index %d.", Idx)
458               Записывает в bDirty значение true
462           Если (RemoveGeometry.Num() > 0)
464             Объявляет — FManagedArrayCollection::FProcessingParameters Params;
465             Записывает в Params.bDoValidation значение false
466             Вызывает GeometryCollection->RemoveElements(FGeometryCollection::GeometryGroup, RemoveGeometry)
470         Если (ValidationSettings->bRemoveClustersOfOne)
472           Если (FGeometryCollectionClusteringUtility::RemoveClustersOfOnlyOneChild(GeometryCollection))
474             Вызывает UE_LOGF(LogFractureTool, Warning, "Removed one or more clusters of only one child.")
475             Записывает в bDirty значение true
479         Если (ValidationSettings->bRemoveDanglingClusters)
481           Если (FGeometryCollectionClusteringUtility::RemoveDanglingClusters(GeometryCollection))
483             Вызывает UE_LOGF(LogFractureTool, Warning, "Removed one or more dangling clusters.")
484             Записывает в bDirty значение true
488         Если (bDirty)
490           Вызывает FGeometryCollectionClusteringUtility::UpdateHierarchyLevelOfChildren(GeometryCollection, -1)
491           Вызывает AddSingleRootNodeIfRequired(GeometryCollectionObject)
494           Вызывает GeometryCollectionObject->RebuildRenderData()
499     Вызывает GeometryCollectionComponent->InitializeEmbeddedGeometry()
501     Если (bDirty)
504       Объявляет — FScopedColorEdit EditBoneColor = GeometryCollectionComponent->EditBoneSelection();
505       Вызывает EditBoneColor.ResetBoneSelection()
506       Вызывает EditBoneColor.ResetHighlightedBones()
509       Записывает в bUpdatedCollections значение true
513   Если (bUpdatedCollections)
515     Вызывает Toolkit->RegenerateHistogram()
516     Вызывает Toolkit->RegenerateOutliner()
519   Вызывает Toolkit->OnSetLevelViewValue(-1)
520   Вызывает Toolkit->SetOutlinerComponents(GeomCompSelection.Array())
```

<a id="sym-219345"></a>

## UFractureToolDeleteBranch::UFractureToolDeleteBranch

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 15 · function

```
UFractureToolDeleteBranch::UFractureToolDeleteBranch(const FObjectInitializer & ObjInit)
```

AST · строки 15–15

```
15 Инициализирует — : Super(ObjInit)
15 Пустое тело функции.
```

<a id="sym-219346"></a>

## UFractureToolDeleteBranch::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 18 · prototype

```
FText UFractureToolDeleteBranch::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219313)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219347"></a>

## UFractureToolDeleteBranch::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 19 · prototype

```
FText UFractureToolDeleteBranch::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219314)

<a id="sym-219348"></a>

## UFractureToolDeleteBranch::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 20 · prototype

```
FSlateIcon UFractureToolDeleteBranch::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219315)

<a id="sym-219349"></a>

## UFractureToolDeleteBranch::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 21 · prototype

```
void UFractureToolDeleteBranch::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219316)

<a id="sym-219350"></a>

## UFractureToolDeleteBranch::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 22 · prototype

```
void UFractureToolDeleteBranch::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219317)

<a id="sym-219351"></a>

## UFractureToolMergeSelected::UFractureToolMergeSelected

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 31 · function

```
UFractureToolMergeSelected::UFractureToolMergeSelected(const FObjectInitializer & ObjInit)
```

AST · строки 31–31

```
31 Инициализирует — : Super(ObjInit)
31 Пустое тело функции.
```

<a id="sym-219352"></a>

## UFractureToolMergeSelected::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 34 · prototype

```
FText UFractureToolMergeSelected::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219318)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219353"></a>

## UFractureToolMergeSelected::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 35 · prototype

```
FText UFractureToolMergeSelected::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219319)

<a id="sym-219354"></a>

## UFractureToolMergeSelected::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 36 · prototype

```
FSlateIcon UFractureToolMergeSelected::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219320)

<a id="sym-219355"></a>

## UFractureToolMergeSelected::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 37 · prototype

```
void UFractureToolMergeSelected::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219321)

<a id="sym-219356"></a>

## UFractureToolMergeSelected::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 38 · prototype

```
void UFractureToolMergeSelected::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219322)

<a id="sym-219357"></a>

## UFractureToolSplitSelected::UFractureToolSplitSelected

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 47 · function

```
UFractureToolSplitSelected::UFractureToolSplitSelected(const FObjectInitializer & ObjInit)
```

AST · строки 47–47

```
47 Инициализирует — : Super(ObjInit)
47 Пустое тело функции.
```

<a id="sym-219358"></a>

## UFractureToolSplitSelected::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 50 · prototype

```
FText UFractureToolSplitSelected::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219323)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219359"></a>

## UFractureToolSplitSelected::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 51 · prototype

```
FText UFractureToolSplitSelected::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219324)

<a id="sym-219360"></a>

## UFractureToolSplitSelected::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 52 · prototype

```
FSlateIcon UFractureToolSplitSelected::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219325)

<a id="sym-219361"></a>

## UFractureToolSplitSelected::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 53 · prototype

```
void UFractureToolSplitSelected::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219326)

<a id="sym-219362"></a>

## UFractureToolSplitSelected::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 54 · prototype

```
void UFractureToolSplitSelected::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219327)

<a id="sym-219363"></a>

## UFractureToolHide::UFractureToolHide

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 65 · function

```
UFractureToolHide::UFractureToolHide(const FObjectInitializer & ObjInit)
```

AST · строки 65–65

```
65 Инициализирует — : Super(ObjInit)
65 Пустое тело функции.
```

<a id="sym-219364"></a>

## UFractureToolHide::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 68 · prototype

```
FText UFractureToolHide::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219328)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219365"></a>

## UFractureToolHide::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 69 · prototype

```
FText UFractureToolHide::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219329)

<a id="sym-219366"></a>

## UFractureToolHide::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 70 · prototype

```
FSlateIcon UFractureToolHide::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219330)

<a id="sym-219367"></a>

## UFractureToolHide::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 71 · prototype

```
void UFractureToolHide::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219331)

<a id="sym-219368"></a>

## UFractureToolHide::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 72 · prototype

```
void UFractureToolHide::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219332)

<a id="sym-219369"></a>

## UFractureToolUnhide::UFractureToolUnhide

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 82 · function

```
UFractureToolUnhide::UFractureToolUnhide(const FObjectInitializer & ObjInit)
```

AST · строки 82–82

```
82 Инициализирует — : Super(ObjInit)
82 Пустое тело функции.
```

<a id="sym-219370"></a>

## UFractureToolUnhide::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 85 · prototype

```
FText UFractureToolUnhide::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219333)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219371"></a>

## UFractureToolUnhide::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 86 · prototype

```
FText UFractureToolUnhide::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219334)

<a id="sym-219372"></a>

## UFractureToolUnhide::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 87 · prototype

```
FSlateIcon UFractureToolUnhide::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219335)

<a id="sym-219373"></a>

## UFractureToolUnhide::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 88 · prototype

```
void UFractureToolUnhide::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219336)

<a id="sym-219374"></a>

## UFractureToolUnhide::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 89 · prototype

```
void UFractureToolUnhide::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219337)

<a id="sym-219375"></a>

## UFractureValidateSettings::UFractureValidateSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 101 · function

```
UFractureValidateSettings::UFractureValidateSettings(const FObjectInitializer & ObjInit)
```

AST · строки 101–104

```
102 Инициализирует — : Super(ObjInit)
103 Пустое тело функции.
```

<a id="sym-219376"></a>

## UFractureToolValidate::UFractureToolValidate

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 129 · prototype

```
UFractureToolValidate::UFractureToolValidate(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219338)

<a id="sym-219377"></a>

## UFractureToolValidate::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 132 · prototype

```
FText UFractureToolValidate::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219339)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219378"></a>

## UFractureToolValidate::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 133 · prototype

```
FText UFractureToolValidate::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219340)

<a id="sym-219379"></a>

## UFractureToolValidate::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 134 · function

```
FText UFractureToolValidate::GetApplyText() const
```

AST · строки 134–134

```
134 Возвращает FText(NSLOCTEXT("ValidateTool", "ExecuteValidate", "Validate"))
```

<a id="sym-219380"></a>

## UFractureToolValidate::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 136 · prototype

```
TArray<UObject * > UFractureToolValidate::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219343)

<a id="sym-219381"></a>

## UFractureToolValidate::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 138 · prototype

```
FSlateIcon UFractureToolValidate::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219341)

<a id="sym-219382"></a>

## UFractureToolValidate::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 139 · prototype

```
void UFractureToolValidate::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219342)

<a id="sym-219383"></a>

## UFractureToolValidate::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 140 · prototype

```
void UFractureToolValidate::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219344)

<a id="sym-219384"></a>

## UFractureToolValidate::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEditing.h, строка 141 · function

```
int32 UFractureToolValidate::ExecuteFracture(const FFractureToolContext & FractureContext)
```

AST · строки 141–145

```
143 Вызывает checkNoEntry()
144 Возвращает -1
```

<a id="sym-219385"></a>

## UFractureToolAddEmbeddedGeometry::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 27 · function

```
FText UFractureToolAddEmbeddedGeometry::GetDisplayText() const
```

AST · строки 27–30

```
29 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolAddEmbeddedGeometry", "Embed"))
```

<a id="sym-219386"></a>

## UFractureToolAddEmbeddedGeometry::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 32 · function

```
FText UFractureToolAddEmbeddedGeometry::GetTooltipText() const
```

AST · строки 32–35

```
34 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolAddEmbeddedGeometryTooltip", "Embed selected static mesh as passive geometry parented to selected bone. Will be lost if GeometryCollection is Reset!"))
```

<a id="sym-219387"></a>

## UFractureToolAddEmbeddedGeometry::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 37 · function

```
FSlateIcon UFractureToolAddEmbeddedGeometry::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.AddEmbeddedGeometry". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.AddEmbeddedGeometry")
```

<a id="sym-219388"></a>

## UFractureToolAddEmbeddedGeometry::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 42 · function

```
void UFractureToolAddEmbeddedGeometry::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 42–46

```
44 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "AddEmbeddedGeometry", "Embed", "Embed selected static mesh as passive geometry parented to selected bone. Will be lost if GeometryCollection is Reset!", EUserInterfaceActionType::ToggleButton, FInputChord())
45 Записывает в BindingContext->AddEmbeddedGeometry значение UICommandInfo
```

<a id="sym-219389"></a>

## UFractureToolAddEmbeddedGeometry::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 48 · function

```
bool UFractureToolAddEmbeddedGeometry::CanExecute() const
```

AST · строки 48–51

```
50 Возвращает (IsStaticMeshSelected() && IsGeometryCollectionSelected())
```

<a id="sym-219390"></a>

## UFractureToolAddEmbeddedGeometry::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 53 · function

```
void UFractureToolAddEmbeddedGeometry::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST с фрагментами · строки 53–116

```
55 Если (InToolkit.IsValid())
57   Объявляет — FFractureEditorModeToolkit* Toolkit = InToolkit.Pin().Get();
60   Объявляет — TArray<UStaticMeshComponent*> SelectedStaticMeshComponents = GetSelectedStaticMeshComponents();
62   Объявляет — TArray<FFractureToolContext> Contexts = GetFractureToolContexts();
64   Перебор — for (FFractureToolContext& Context : Contexts)
66     Если (Context.GetGeometryCollection())
68       Объявляет — FGeometryCollectionEdit GeometryCollectionEdit = Context.GetGeometryCollectionComponent()->EditRestCollection(GeometryCollection::EEditUpdate::RestPhysicsDynamic, true /*bShapeIsUnchanged*/);
69       Объявляет — UGeometryCollection* FracturedGeometryCollection = GeometryCollectionEdit.GetRestCollection();
71       Объявляет — FFractureToolContext::FGeometryCollectionPtr GeometryCollection = Context.GetGeometryCollection();
72       Объявляет — const TManagedArray<FTransform3f>& Transform = GeometryCollection->Transform;
73       Объявляет — const TManagedArray<int32>& Parent = GeometryCollection->Parent;
75       Объявляет — int32 StartTransformCount = Transform.Num();
77       Объявляет — const FTransform TargetActorTransform(Context.GetGeometryCollectionComponent()->GetOwner()->GetTransform());
79       Вызывает Context.ConvertSelectionToRigidNodes()
80       Объявляет — const TArray<int32>& SelectedBones = Context.GetSelection();
81       Перебор — for (const int32 SelectedBone : SelectedBones)
83         Объявляет — FTransform BoneGlobalTransform = GeometryCollectionAlgo::GlobalMatrix(Transform, Parent, SelectedBone);
85         Перебор — for (UStaticMeshComponent* SelectedStaticMeshComponent : SelectedStaticMeshComponents)
87           Объявляет — const AActor* Actor = SelectedStaticMeshComponent->GetOwner();
88           Фрагмент с неоднозначным синтаксисом — check(Actor) const
90           Объявляет — FTransform SMActorTransform(Actor->GetTransform());
92           Объявляет — UStaticMesh* ComponentStaticMesh = SelectedStaticMeshComponent->GetStaticMesh();
94           Объявляет — FTransform ComponentTransform = SMActorTransform.GetRelativeTransform(TargetActorTransform);
95           Объявляет — FTransform BoneTransform = ComponentTransform.GetRelativeTransform(BoneGlobalTransform);
97           Объявляет — int32 ExemplarIndex = FracturedGeometryCollection->AttachEmbeddedGeometryExemplar(ComponentStaticMesh);
98           Если (GeometryCollection->AppendEmbeddedInstance(ExemplarIndex, SelectedBone, BoneTransform))
100             Операция — FracturedGeometryCollection->EmbeddedGeometryExemplar[ExemplarIndex].InstanceCount++
105       Вызывает Context.GenerateGuids(StartTransformCount)
107       Вызывает Context.GetGeometryCollectionComponent()->InitializeEmbeddedGeometry()
108       Вызывает Refresh(Context, Toolkit)
110       Вызывает FracturedGeometryCollection->MarkPackageDirty()
114   Вызывает SetOutlinerComponents(Contexts, Toolkit)
```

<a id="sym-219391"></a>

## UFractureToolAddEmbeddedGeometry::GetSelectedStaticMeshComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 118 · function

```
TArray<UStaticMeshComponent * > UFractureToolAddEmbeddedGeometry::GetSelectedStaticMeshComponents()
```

AST · строки 118–142

```
120 Объявляет — TArray<UStaticMeshComponent*> SelectedStaticMeshComponents;
122 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
123 Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
125   Объявляет — AActor* Actor = Cast<AActor>(*Iter);
126   Если (Actor)
130     Если (Actor->FindComponentByClass<UGeometryCollectionComponent>())
132       Переходит к следующей итерации — continue;
135     Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
136     Вызывает Actor->GetComponents(StaticMeshComponents, true)
137     Вызывает SelectedStaticMeshComponents.Append(StaticMeshComponents)
141 Возвращает SelectedStaticMeshComponents
```

<a id="sym-219392"></a>

## UFractureToolAutoEmbedGeometry::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 146 · function

```
FText UFractureToolAutoEmbedGeometry::GetDisplayText() const
```

AST · строки 146–149

```
148 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolAutoEmbedGeometry", "Auto"))
```

<a id="sym-219393"></a>

## UFractureToolAutoEmbedGeometry::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 151 · function

```
FText UFractureToolAutoEmbedGeometry::GetTooltipText() const
```

AST · строки 151–154

```
153 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolAutoEmbedGeometryTooltip", "Embed selected static meshes as passive geometry parented to nearest bone. Will be lost if GeometryCollection is Reset!"))
```

<a id="sym-219394"></a>

## UFractureToolAutoEmbedGeometry::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 156 · function

```
FSlateIcon UFractureToolAutoEmbedGeometry::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.AutoEmbedGeometry". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.AutoEmbedGeometry")
```

<a id="sym-219395"></a>

## UFractureToolAutoEmbedGeometry::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 161 · function

```
void UFractureToolAutoEmbedGeometry::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 161–165

```
163 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "AutoEmbedGeometry", "Auto", "Embed selected static meshes as passive geometry parented to nearest bone. Will be lost if GeometryCollection is Reset!", EUserInterfaceActionType::ToggleButton, FInputChord())
164 Записывает в BindingContext->AutoEmbedGeometry значение UICommandInfo
```

<a id="sym-219396"></a>

## UFractureToolAutoEmbedGeometry::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 167 · function

```
bool UFractureToolAutoEmbedGeometry::CanExecute() const
```

AST · строки 167–170

```
169 Возвращает (IsStaticMeshSelected() && IsGeometryCollectionSelected())
```

<a id="sym-219397"></a>

## UFractureToolAutoEmbedGeometry::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 172 · function

```
void UFractureToolAutoEmbedGeometry::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST с фрагментами · строки 172–295

```
174 Если (InToolkit.IsValid())
176   Объявляет — FFractureEditorModeToolkit* Toolkit = InToolkit.Pin().Get();
179   Объявляет — TArray<UStaticMeshComponent*> SelectedStaticMeshComponents = GetSelectedStaticMeshComponents();
180   Объявляет — TArray<FFractureToolContext> Contexts = GetFractureToolContexts();
183   Перебор — for (UStaticMeshComponent* SelectedStaticMeshComponent : SelectedStaticMeshComponents)
186     Объявляет — FVector SMLocation = SelectedStaticMeshComponent->GetComponentLocation();
189     Объявляет — FFractureToolContext::FGeometryCollectionPtr ClosestGeometryCollection;
190     Объявляет — int32 ClosestConvex = INDEX_NONE;
191     Объявляет — Chaos::FReal ClosestPhi = TNumericLimits<float>::Max();
192     Объявляет — UGeometryCollectionComponent* ClosestComponent = nullptr;
193     Объявляет — FFractureToolContext* ClosestContext = nullptr;
195     Перебор — for (FFractureToolContext& Context : Contexts)
197       Если (Context.GetGeometryCollection())
199         Объявляет — FGeometryCollectionEdit Edit(Context.GetGeometryCollectionComponent(), GeometryCollection::EEditUpdate::RestPhysicsDynamic, true /*bShapeIsUnchanged*/);
201         Объявляет — FGeometryCollection* GeometryCollection = Context.GetGeometryCollection().Get();
202         Объявляет — FGeometryCollectionConvexUtility::FGeometryCollectionConvexData ConvexData = FGeometryCollectionConvexUtility::GetValidConvexHullData(GeometryCollection);
203         Объявляет — const TManagedArray<FTransform3f>& Transform = GeometryCollection->Transform;
204         Объявляет — const TManagedArray<int32>& Parent = GeometryCollection->Parent;
205         Объявляет — const TManagedArray<int32>& SimulationType = GeometryCollection->SimulationType;
206         Объявляет — TArray<FTransform> BoneGlobalTransforms;
207         Вызывает GeometryCollectionAlgo::GlobalMatrices(Transform, Parent, BoneGlobalTransforms)
209         Объявляет — FTransform WorldToComponent = Context.GetGeometryCollectionComponent()->GetComponentToWorld().Inverse();
210         Объявляет — FVector ComponentSpaceLocation = WorldToComponent.TransformPosition(SMLocation);
212         Объявляет — int32 NumConvex = ConvexData.ConvexHull.Num();
213         Цикл — for (int32 TransformIndex = 0; TransformIndex < Transform.Num(); TransformIndex++)
215           Если (SimulationType[TransformIndex] != FGeometryCollection::ESimulationTypes::FST_Rigid)
217             Переходит к следующей итерации — continue;
220           Объявляет — FVector BoneSpaceLocation = BoneGlobalTransforms[TransformIndex].InverseTransformPosition(ComponentSpaceLocation);
221           Перебор — for (int32 ConvexIndex : ConvexData.TransformToConvexIndices[TransformIndex])
223             Объявляет — Chaos::FVec3 Normal;
224             Объявляет — Chaos::FReal Phi = ConvexData.ConvexHull[ConvexIndex]->PhiWithNormal(BoneSpaceLocation, Normal);
225             Вызывает UE_LOGF(LogTemp, Warning, " Cone %d Phi %f", TransformIndex, Phi)
226             Если (Phi < ClosestPhi)
228               Записывает в ClosestPhi значение Phi
229               Записывает в ClosestGeometryCollection значение Context.GetGeometryCollection()
230               Записывает в ClosestConvex значение ConvexIndex
231               Записывает в ClosestComponent значение Context.GetGeometryCollectionComponent()
232               Записывает в ClosestContext значение &Context
239     Если (ClosestGeometryCollection.IsValid() && ClosestComponent && ClosestContext)
242       Объявляет — const TManagedArray<FTransform3f>& Transform = ClosestGeometryCollection->Transform;
243       Объявляет — const TManagedArray<int32>& Parent = ClosestGeometryCollection->Parent;
244       Объявляет — const TManagedArray<TSet<int32>>& TransformToConvexIndices = ClosestGeometryCollection->GetAttribute<TSet<int32>>("TransformToConvexIndices", FTransformCollection::TransformGroup);
247       Объявляет — int32 BoneIndex = INDEX_NONE;
248       Цикл — for (int32 SearchIndex = 0; SearchIndex < TransformToConvexIndices.Num(); SearchIndex++)
250         Объявляет — const TSet<int32>& ConvexSet = TransformToConvexIndices[SearchIndex];
251         Если (ConvexSet.Contains(ClosestConvex))
253           Записывает в BoneIndex значение SearchIndex
254           Выходит из ближайшего цикла или switch — break;
258       Если (BoneIndex > INDEX_NONE)
261         Объявляет — FGeometryCollectionEdit GeometryCollectionEdit = ClosestComponent->EditRestCollection(GeometryCollection::EEditUpdate::RestPhysicsDynamic, true /*bShapeIsUnchanged*/);
262         Объявляет — UGeometryCollection* FracturedGeometryCollection = GeometryCollectionEdit.GetRestCollection();
264         Объявляет — FTransform BoneGlobalTransform = GeometryCollectionAlgo::GlobalMatrix(Transform, Parent, BoneIndex);
266         Объявляет — const FTransform TargetActorTransform(ClosestComponent->GetOwner()->GetTransform());
267         Объявляет — const AActor* Actor = SelectedStaticMeshComponent->GetOwner();
268         Фрагмент с неоднозначным синтаксисом — check(Actor) const
270         Объявляет — FTransform SMActorTransform(Actor->GetTransform());
271         Объявляет — FTransform ComponentTransform = SMActorTransform.GetRelativeTransform(TargetActorTransform);
272         Объявляет — FTransform BoneTransform = ComponentTransform.GetRelativeTransform(BoneGlobalTransform);
274         Объявляет — UStaticMesh* ComponentStaticMesh = SelectedStaticMeshComponent->GetStaticMesh();
275         Объявляет — int32 ExemplarIndex = FracturedGeometryCollection->AttachEmbeddedGeometryExemplar(ComponentStaticMesh);
276         Если (ClosestGeometryCollection->AppendEmbeddedInstance(ExemplarIndex, BoneIndex, BoneTransform))
278           Операция — FracturedGeometryCollection->EmbeddedGeometryExemplar[ExemplarIndex].InstanceCount++
282         Объявляет — TManagedArray<FGuid>& Guids = ClosestGeometryCollection->ModifyAttribute<FGuid>("GUID", FGeometryCollection::TransformGroup);
283         Записывает в Guids[Guids.Num()-1] значение FGuid::NewGuid()
286         Вызывает ClosestComponent->InitializeEmbeddedGeometry()
287         Вызывает Refresh(*ClosestContext, Toolkit)
288         Вызывает FracturedGeometryCollection->MarkPackageDirty()
293   Вызывает SetOutlinerComponents(Contexts, Toolkit)
```

<a id="sym-219398"></a>

## UFractureToolAutoEmbedGeometry::GetSelectedStaticMeshComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 297 · function

```
TArray<UStaticMeshComponent * > UFractureToolAutoEmbedGeometry::GetSelectedStaticMeshComponents()
```

AST · строки 297–321

```
299 Объявляет — TArray<UStaticMeshComponent*> SelectedStaticMeshComponents;
301 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
302 Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
304   Объявляет — AActor* Actor = Cast<AActor>(*Iter);
305   Если (Actor)
309     Если (Actor->FindComponentByClass<UGeometryCollectionComponent>())
311       Переходит к следующей итерации — continue;
314     Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
315     Вызывает Actor->GetComponents(StaticMeshComponents, true)
316     Вызывает SelectedStaticMeshComponents.Append(StaticMeshComponents)
320 Возвращает SelectedStaticMeshComponents
```

<a id="sym-219399"></a>

## UFractureToolFlushEmbeddedGeometry::UFractureToolFlushEmbeddedGeometry

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 328 · function

```
UFractureToolFlushEmbeddedGeometry::UFractureToolFlushEmbeddedGeometry(const FObjectInitializer & ObjInit)
```

AST · строки 328–333

```
329 Инициализирует — : Super(ObjInit)
331 Записывает в FlushEmbeddedGeometrySettings значение NewObject<UFractureToolFlushEmbeddedGeometrySettings>(GetTransientPackage(), UFractureToolFlushEmbeddedGeometrySettings::StaticClass())
332 Записывает в FlushEmbeddedGeometrySettings->OwnerTool значение this
```

<a id="sym-219400"></a>

## UFractureToolFlushEmbeddedGeometry::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 336 · function

```
FText UFractureToolFlushEmbeddedGeometry::GetDisplayText() const
```

AST · строки 336–339

```
338 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolFlushEmbeddedGeometry", "Flush"))
```

<a id="sym-219401"></a>

## UFractureToolFlushEmbeddedGeometry::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 342 · function

```
FText UFractureToolFlushEmbeddedGeometry::GetTooltipText() const
```

AST · строки 342–345

```
344 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolCFlushEmbeddedGeometryToolTip", "Strip all instanced embedded geometry from the geometry collection."))
```

<a id="sym-219402"></a>

## UFractureToolFlushEmbeddedGeometry::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 347 · function

```
FText UFractureToolFlushEmbeddedGeometry::GetApplyText() const
```

AST · строки 347–350

```
349 Возвращает FText(NSLOCTEXT("Fracture", "ExecuteFlushEmbeddedGeometry", "Flush Embedded Geometry"))
```

<a id="sym-219403"></a>

## UFractureToolFlushEmbeddedGeometry::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 352 · function

```
FSlateIcon UFractureToolFlushEmbeddedGeometry::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.FlushEmbeddedGeometry". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.FlushEmbeddedGeometry")
```

<a id="sym-219404"></a>

## UFractureToolFlushEmbeddedGeometry::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 358 · function

```
TArray<UObject * > UFractureToolFlushEmbeddedGeometry::GetSettingsObjects() const
```

AST · строки 358–363

```
360 Объявляет — TArray<UObject*> Settings;
361 Вызывает Settings.Add(FlushEmbeddedGeometrySettings)
362 Возвращает Settings
```

<a id="sym-219405"></a>

## UFractureToolFlushEmbeddedGeometry::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 365 · function

```
void UFractureToolFlushEmbeddedGeometry::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 365–369

```
367 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "FlushEmbeddedGeometry", "Flush", "Strip all instanced embedded geometry from the geometry collection.", EUserInterfaceActionType::ToggleButton, FInputChord())
368 Записывает в BindingContext->FlushEmbeddedGeometry значение UICommandInfo
```

<a id="sym-219406"></a>

## UFractureToolFlushEmbeddedGeometry::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.cpp, строка 371 · function

```
void UFractureToolFlushEmbeddedGeometry::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 371–460

```
373 Если (InToolkit.IsValid())
375   Объявляет — FFractureEditorModeToolkit* Toolkit = InToolkit.Pin().Get();
377   Объявляет — TArray<FFractureToolContext> Contexts = GetFractureToolContexts();
379   Перебор — for (FFractureToolContext& Context : Contexts)
381     Если (Context.GetGeometryCollection())
383       Если (!Context.GetGeometryCollection()->HasAttribute("ExemplarIndex", FGeometryCollection::TransformGroup))
385         Переходит к следующей итерации — continue;
388       Объявляет — const TManagedArray<int32>& ExemplarIndex = Context.GetGeometryCollection()->GetAttribute<int32>("ExemplarIndex", FGeometryCollection::TransformGroup);
389       Объявляет — const TManagedArray<FTransform3f>& Transforms = Context.GetGeometryCollection()->GetAttribute<FTransform3f>("Transform", FGeometryCollection::TransformGroup);
390       Объявляет — const TManagedArray<int32>& ParentIndices = Context.GetGeometryCollection()->GetAttribute<int32>("Parent", FGeometryCollection::TransformGroup);
392       Объявляет — TArray<FMatrix> GlobalMatrices;
393       Вызывает GeometryCollectionAlgo::GlobalMatrices(Transforms, ParentIndices, GlobalMatrices)
395       Объявляет — TArray<int32> RemovalList;
396       Вызывает RemovalList.Reserve(ExemplarIndex.Num())
398       Объявляет — TMap<int32, TArray<FTransform>> ExemplarTransforms;
401       Цикл — for (int32 TransformIndex = 0; TransformIndex < ExemplarIndex.Num(); ++TransformIndex)
403         Если (ExemplarIndex[TransformIndex] > INDEX_NONE)
405           Вызывает RemovalList.Add(TransformIndex)
406           Объявляет — TArray<FTransform>& InstanceTransforms = ExemplarTransforms.FindOrAdd(ExemplarIndex[TransformIndex]);
407           Вызывает InstanceTransforms.Add(FTransform(GlobalMatrices[TransformIndex]))
411       Если (RemovalList.Num())
414         Объявляет — FGeometryCollectionEdit GeometryCollectionEdit = Context.GetGeometryCollectionComponent()->EditRestCollection(GeometryCollection::EEditUpdate::RestPhysicsDynamic, true /*bShapeIsUnchanged*/);
415         Объявляет — UGeometryCollection* FracturedCollection = GeometryCollectionEdit.GetRestCollection();
416         Вызывает FracturedCollection->GetGeometryCollection()->RemoveElements(FGeometryCollection::TransformGroup, RemovalList)
418         Если (FlushEmbeddedGeometrySettings->bExtractAsStaticMeshActors)
420           Объявляет — FActorSpawnParameters SpawnParameters;
422           Объявляет — FTransform ComponentSpace = Context.GetGeometryCollectionComponent()->GetComponentTransform();
424           Если (UWorld* TargetWorld = Context.GetGeometryCollectionComponent()->GetOwner()->GetWorld())
427             Цикл — for (auto It = ExemplarTransforms.CreateConstIterator(); It; ++It)
429               Объявляет — FSoftObjectPath ExemplarPath = FracturedCollection->EmbeddedGeometryExemplar[It->Key].StaticMeshExemplar;
430               Объявляет — UObject* LoadedExemplarAsset = ExemplarPath.TryLoad();
431               Если (UActorFactory* ActorFactory = FActorFactoryAssetProxy::GetFactoryForAssetObject(LoadedExemplarAsset))
434                 Перебор — for (const FTransform& Transform : It->Value)
436                   Вызывает ActorFactory->CreateActor(LoadedExemplarAsset, TargetWorld->GetCurrentLevel(), Transform * ComponentSpace, SpawnParameters)
446         Вызывает FracturedCollection->EmbeddedGeometryExemplar.Empty()
448         Вызывает Context.GetGeometryCollectionComponent()->InitializeEmbeddedGeometry()
450         Объявляет — FScopedColorEdit ScopedEdit(Context.GetGeometryCollectionComponent());
451         Вызывает ScopedEdit.ResetBoneSelection()
452         Вызывает Refresh(Context, Toolkit)
453         Вызывает FracturedCollection->MarkPackageDirty()
458   Вызывает SetOutlinerComponents(Contexts, Toolkit)
```

<a id="sym-219407"></a>

## UFractureToolAddEmbeddedGeometry::UFractureToolAddEmbeddedGeometry

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 16 · function

```
UFractureToolAddEmbeddedGeometry::UFractureToolAddEmbeddedGeometry(const FObjectInitializer & ObjInit)
```

AST · строки 16–16

```
16 Инициализирует — : Super(ObjInit)
16 Пустое тело функции.
```

<a id="sym-219408"></a>

## UFractureToolAddEmbeddedGeometry::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 19 · prototype

```
FText UFractureToolAddEmbeddedGeometry::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219385)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219409"></a>

## UFractureToolAddEmbeddedGeometry::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 20 · prototype

```
FText UFractureToolAddEmbeddedGeometry::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219386)

<a id="sym-219410"></a>

## UFractureToolAddEmbeddedGeometry::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 21 · prototype

```
FSlateIcon UFractureToolAddEmbeddedGeometry::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219387)

<a id="sym-219411"></a>

## UFractureToolAddEmbeddedGeometry::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 22 · prototype

```
void UFractureToolAddEmbeddedGeometry::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219388)

<a id="sym-219412"></a>

## UFractureToolAddEmbeddedGeometry::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 23 · prototype

```
void UFractureToolAddEmbeddedGeometry::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219390)

<a id="sym-219413"></a>

## UFractureToolAddEmbeddedGeometry::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 24 · prototype

```
bool UFractureToolAddEmbeddedGeometry::CanExecute() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219389)

<a id="sym-219414"></a>

## UFractureToolAddEmbeddedGeometry::GetSelectedStaticMeshComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 27 · prototype

```
TArray<UStaticMeshComponent * > UFractureToolAddEmbeddedGeometry::GetSelectedStaticMeshComponents()
```

[Разбор связанной реализации](symbols-0220.md#sym-219391)

<a id="sym-219415"></a>

## UFractureToolAutoEmbedGeometry::UFractureToolAutoEmbedGeometry

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 37 · function

```
UFractureToolAutoEmbedGeometry::UFractureToolAutoEmbedGeometry(const FObjectInitializer & ObjInit)
```

AST · строки 37–37

```
37 Инициализирует — : Super(ObjInit)
37 Пустое тело функции.
```

<a id="sym-219416"></a>

## UFractureToolAutoEmbedGeometry::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 40 · prototype

```
FText UFractureToolAutoEmbedGeometry::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219392)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219417"></a>

## UFractureToolAutoEmbedGeometry::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 41 · prototype

```
FText UFractureToolAutoEmbedGeometry::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219393)

<a id="sym-219418"></a>

## UFractureToolAutoEmbedGeometry::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 42 · prototype

```
FSlateIcon UFractureToolAutoEmbedGeometry::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219394)

<a id="sym-219419"></a>

## UFractureToolAutoEmbedGeometry::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 43 · prototype

```
void UFractureToolAutoEmbedGeometry::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219395)

<a id="sym-219420"></a>

## UFractureToolAutoEmbedGeometry::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 44 · prototype

```
void UFractureToolAutoEmbedGeometry::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219397)

<a id="sym-219421"></a>

## UFractureToolAutoEmbedGeometry::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 45 · prototype

```
bool UFractureToolAutoEmbedGeometry::CanExecute() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219396)

<a id="sym-219422"></a>

## UFractureToolAutoEmbedGeometry::GetSelectedStaticMeshComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 48 · prototype

```
TArray<UStaticMeshComponent * > UFractureToolAutoEmbedGeometry::GetSelectedStaticMeshComponents()
```

[Разбор связанной реализации](symbols-0220.md#sym-219398)

<a id="sym-219423"></a>

## UFractureToolFlushEmbeddedGeometrySettings::UFractureToolFlushEmbeddedGeometrySettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 58 · function

```
UFractureToolFlushEmbeddedGeometrySettings::UFractureToolFlushEmbeddedGeometrySettings(const FObjectInitializer & ObjInit)
```

AST · строки 58–61

```
59 Инициализирует — : Super(ObjInit) , bExtractAsStaticMeshActors(false)
61 Пустое тело функции.
```

<a id="sym-219424"></a>

## UFractureToolFlushEmbeddedGeometry::UFractureToolFlushEmbeddedGeometry

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 75 · prototype

```
UFractureToolFlushEmbeddedGeometry::UFractureToolFlushEmbeddedGeometry(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219399)

<a id="sym-219425"></a>

## UFractureToolFlushEmbeddedGeometry::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 78 · prototype

```
FText UFractureToolFlushEmbeddedGeometry::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219400)

Комментарий исходника

```
UFractureTool Interface
```

<a id="sym-219426"></a>

## UFractureToolFlushEmbeddedGeometry::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 79 · prototype

```
FText UFractureToolFlushEmbeddedGeometry::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219401)

<a id="sym-219427"></a>

## UFractureToolFlushEmbeddedGeometry::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 80 · prototype

```
FText UFractureToolFlushEmbeddedGeometry::GetApplyText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219402)

<a id="sym-219428"></a>

## UFractureToolFlushEmbeddedGeometry::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 81 · prototype

```
FSlateIcon UFractureToolFlushEmbeddedGeometry::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219403)

<a id="sym-219429"></a>

## UFractureToolFlushEmbeddedGeometry::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 82 · prototype

```
TArray<UObject * > UFractureToolFlushEmbeddedGeometry::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219404)

<a id="sym-219430"></a>

## UFractureToolFlushEmbeddedGeometry::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 83 · prototype

```
void UFractureToolFlushEmbeddedGeometry::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219405)

<a id="sym-219431"></a>

## UFractureToolFlushEmbeddedGeometry::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolEmbed.h, строка 85 · prototype

```
void UFractureToolFlushEmbeddedGeometry::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219406)

<a id="sym-219432"></a>

## UFractureToolFixTinyGeo::UFractureToolFixTinyGeo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.cpp, строка 20 · function

```
UFractureToolFixTinyGeo::UFractureToolFixTinyGeo(const FObjectInitializer & ObjInit)
```

AST · строки 20–25

```
21 Инициализирует — : Super(ObjInit)
23 Записывает в TinyGeoSettings значение NewObject<UFractureTinyGeoSettings>(GetTransientPackage(), UFractureTinyGeoSettings::StaticClass())
24 Записывает в TinyGeoSettings->OwnerTool значение this
```

<a id="sym-219433"></a>

## UFractureToolFixTinyGeo::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.cpp, строка 27 · function

```
FText UFractureToolFixTinyGeo::GetDisplayText() const
```

AST · строки 27–30

```
29 Возвращает FText(NSLOCTEXT("FixTinyGeo", "FractureToolFixTinyGeo", "Geometry Merge Tool"))
```

<a id="sym-219434"></a>

## UFractureToolFixTinyGeo::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.cpp, строка 32 · function

```
FText UFractureToolFixTinyGeo::GetTooltipText() const
```

AST · строки 32–35

```
34 Возвращает FText(NSLOCTEXT("FixTinyGeo", "FractureToolFixTinyGeoTooltip", "The GeoMrg tool glues pieces of geometry onto their neighbors -- use it to, for example, clean up \"too small\" pieces of geometry."))
```

<a id="sym-219435"></a>

## UFractureToolFixTinyGeo::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.cpp, строка 37 · function

```
FSlateIcon UFractureToolFixTinyGeo::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.FixTinyGeo". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.FixTinyGeo")
```

<a id="sym-219436"></a>

## UFractureToolFixTinyGeo::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.cpp, строка 42 · function

```
void UFractureToolFixTinyGeo::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 42–46

```
44 Вызывает UI_COMMAND_EXT( BindingContext, UICommandInfo, "FixTinyGeo", "TinyGeo", "Merge pieces of geometry onto their neighbors -- use it to, for example, clean up \"too small\" pieces of geometry.", EUserInterfaceActionType::ToggleButton, FInputChord() )
45 Записывает в BindingContext->FixTinyGeo значение UICommandInfo
```

<a id="sym-219437"></a>

## UFractureToolFixTinyGeo::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.cpp, строка 48 · function

```
void UFractureToolFixTinyGeo::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 48–75

```
50 Вызывает EnumerateVisualizationMapping(ToRemoveMappings, ToRemoveBounds.Num(), [&](int32 Idx, FVector ExplodedVector) { const FBox& Box = ToRemoveBounds[Idx]; FVector B000 = Box.Min + ExplodedVector; FVector B111 = Box.Max + ExplodedVector; FVector B011(B000.X, B111.Y, B111.Z); FVector B101(B111.X, B000.Y, B111.Z); FVector B110(B111.X, B111.Y, B000.Z); FVector B001(B000.X, B000.Y, B111.Z); FVector B010(B000.X, B111.Y, B000.Z); FVector B100(B111.X, B000.Y, B000.Z); PDI->DrawLine(B000, B100, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B000, B010, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B000, B001, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B111, B011, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B111, B101, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B111, B110, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B001, B101, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B001, B011, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B110, B100, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B110, B010, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B100, B101, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B010, B011, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); })
```

<a id="sym-219438"></a>

## UFractureToolFixTinyGeo::Render::__anon330b44640102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.cpp, строка 51 · function

```
UFractureToolFixTinyGeo::Render::__anon330b44640102(int32 Idx, FVector ExplodedVector)
```

Лямбда AST · строки 51–73

```
50 Захват лямбды — [&]
52 Объявляет — const FBox& Box = ToRemoveBounds[Idx];
53 Объявляет — FVector B000 = Box.Min + ExplodedVector;
54 Объявляет — FVector B111 = Box.Max + ExplodedVector;
55 Объявляет — FVector B011(B000.X, B111.Y, B111.Z);
56 Объявляет — FVector B101(B111.X, B000.Y, B111.Z);
57 Объявляет — FVector B110(B111.X, B111.Y, B000.Z);
58 Объявляет — FVector B001(B000.X, B000.Y, B111.Z);
59 Объявляет — FVector B010(B000.X, B111.Y, B000.Z);
60 Объявляет — FVector B100(B111.X, B000.Y, B000.Z);
61 Вызывает PDI->DrawLine(B000, B100, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
62 Вызывает PDI->DrawLine(B000, B010, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
63 Вызывает PDI->DrawLine(B000, B001, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
64 Вызывает PDI->DrawLine(B111, B011, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
65 Вызывает PDI->DrawLine(B111, B101, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
66 Вызывает PDI->DrawLine(B111, B110, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
67 Вызывает PDI->DrawLine(B001, B101, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
68 Вызывает PDI->DrawLine(B001, B011, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
69 Вызывает PDI->DrawLine(B110, B100, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
70 Вызывает PDI->DrawLine(B110, B010, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
71 Вызывает PDI->DrawLine(B100, B101, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
72 Вызывает PDI->DrawLine(B010, B011, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
```

<a id="sym-219439"></a>

## UFractureToolFixTinyGeo::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.cpp, строка 77 · function

```
TArray<UObject * > UFractureToolFixTinyGeo::GetSettingsObjects() const
```

AST · строки 77–83

```
79 Объявляет — TArray<UObject*> Settings;
80 Вызывает Settings.Add(TinyGeoSettings)
81 Вызывает Settings.Add(CollisionSettings)
82 Возвращает Settings
```

<a id="sym-219440"></a>

## UFractureToolFixTinyGeo::CollectTargetBones

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.cpp, строка 85 · function

```
bool UFractureToolFixTinyGeo::CollectTargetBones(FGeometryCollection & Collection,const TArray<int32> & Selection,TArray<int32> & OutSmallIndices,TArray<double> & OutVolumes,double & OutMinVolume)
```

AST · строки 85–163

```
87 Объявляет — bool bClusterMode = TinyGeoSettings->MergeType == EMergeType::MergeClusters;
88 Объявляет — bool bRestrictToLevel = bClusterMode && TinyGeoSettings->bOnFractureLevel;
89 Объявляет — const UFractureSettings* FractureSettings = GetDefault<UFractureSettings>();
91 Вызывает FindBoneVolumes( Collection, TArrayView<int32>(), /*Empty array => use all transforms*/ OutVolumes, VolDimScale, bClusterMode )
99 Объявляет — double TotalVolume = GetTotalVolume(Collection, OutVolumes);
100 Записывает в OutMinVolume значение GetMinVolume(TotalVolume)
102 Объявляет — TArray<int32> FilteredSelection;
104 Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade SelectionFacade(Collection);
106 Если (TinyGeoSettings->UseBoneSelection == EUseBoneSelection::OnlyMergeSelected)
108   Если (!bClusterMode)
110     Записывает в OutSmallIndices значение Selection
111     Вызывает SelectionFacade.ConvertSelectionToRigidNodes(OutSmallIndices)
113   Иначе
115     Записывает в OutSmallIndices значение Selection
117   Возвращает !OutSmallIndices.IsEmpty()
120 Вызывает FindSmallBones( Collection, TArrayView<int32>(), OutVolumes, OutMinVolume, OutSmallIndices, bClusterMode )
130 Объявляет — int32 TargetLevel = FractureSettings->FractureLevel;
131 Объявляет — const TManagedArray<int32>* LevelAttrib = Collection.FindAttribute<int32>("Level", FGeometryCollection::TransformGroup);
132 Объявляет — bool bFilterByLevel = bRestrictToLevel && TargetLevel > -1 && LevelAttrib;
133 Если (bFilterByLevel)
135   Вызывает OutSmallIndices.SetNum(Algo::RemoveIf(OutSmallIndices, [&](int32 BoneIdx) { return (*LevelAttrib)[BoneIdx] != TargetLevel; }))
141 Если (bClusterMode && (!bFilterByLevel || TinyGeoSettings->bOnlyClusters))
143   Вызывает OutSmallIndices.SetNum(Algo::RemoveIf(OutSmallIndices, [&](int32 BoneIdx) { return Collection.SimulationType[BoneIdx] != FGeometryCollection::ESimulationTypes::FST_Clustered; }))
149 Если (TinyGeoSettings->UseBoneSelection == EUseBoneSelection::AlsoMergeSelected)
151   Объявляет — TArray<int32> ProcessedSelection = Selection;
152   Если (!bClusterMode)
154     Вызывает SelectionFacade.ConvertSelectionToRigidNodes(ProcessedSelection)
156   Перебор — for (int32 Bone : ProcessedSelection)
158     Вызывает OutSmallIndices.AddUnique(Bone)
162 Возвращает !OutSmallIndices.IsEmpty()
```

<a id="sym-219441"></a>

## UFractureToolFixTinyGeo::CollectTargetBones::__anon330b44640202

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.cpp, строка 136 · function

```
UFractureToolFixTinyGeo::CollectTargetBones::__anon330b44640202(int32 BoneIdx)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [&]
137 Возвращает (*LevelAttrib)[BoneIdx] != TargetLevel
```

<a id="sym-219442"></a>

## UFractureToolFixTinyGeo::CollectTargetBones::__anon330b44640302

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.cpp, строка 144 · function

```
UFractureToolFixTinyGeo::CollectTargetBones::__anon330b44640302(int32 BoneIdx)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — [&]
145 Возвращает Collection.SimulationType[BoneIdx] != FGeometryCollection::ESimulationTypes::FST_Clustered
```

<a id="sym-219443"></a>

## UFractureToolFixTinyGeo::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.cpp, строка 166 · function

```
void UFractureToolFixTinyGeo::FractureContextChanged()
```

AST · строки 166–232

```
168 Объявляет — const UFractureSettings* FractureSettings = GetDefault<UFractureSettings>();
169 Объявляет — bool bLevelIsAll = FractureSettings->FractureLevel == -1;
170 Если (TinyGeoSettings->bFractureLevelIsAll != bLevelIsAll)
172   Записывает в TinyGeoSettings->bFractureLevelIsAll значение bLevelIsAll
173   Вызывает NotifyOfPropertyChangeByTool(TinyGeoSettings)
176 Вызывает UpdateDefaultRandomSeed()
177 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
178 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
180 Вызывает ClearVisualizations()
182 Объявляет — TArray<int32> Leaves;
183 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
185   Если (GeometryCollectionComponent->GetRestCollection())
188     Объявляет — FGeometryCollectionEdit EditCollection = GeometryCollectionComponent->EditRestCollection(GeometryCollection::EEditUpdate::None, true);
189     Объявляет — FGeometryCollection& Collection = *EditCollection.GetRestCollection()->GetGeometryCollection();
190     Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade SelectionFacade(Collection);
192     Объявляет — TArray<int32> SelectedBones = GeometryCollectionComponent->GetSelectedBones();
194     Объявляет — int CollectionIdx = VisualizedCollections.Emplace(GeometryCollectionComponent);
196     Объявляет — TArray<int32> SmallIndices;
197     Объявляет — TArray<double> Volumes;
198     Объявляет — double MinVolume;
199     Вызывает CollectTargetBones(Collection, SelectedBones, SmallIndices, Volumes, MinVolume)
201     Объявляет — FTransform OuterTransform = GeometryCollectionComponent->GetOwner()->GetActorTransform();
202     Перебор — for (int32 TransformIdx : SmallIndices) // small transforms
204       Объявляет — FTransform InnerTransform = GeometryCollectionAlgo::GlobalMatrix(Collection.Transform, Collection.Parent, TransformIdx);
207       Объявляет — FTransform CombinedTransform = InnerTransform * OuterTransform;
209       Объявляет — FBox Bounds(EForceInit::ForceInit);
210       Вызывает Leaves.Reset()
211       Вызывает SelectionFacade.ConvertSelectionToRigidNodes(TransformIdx, Leaves)
212       Перебор — for (int32 LeafIdx : Leaves)
214         Объявляет — int32 GeometryIdx = Collection.TransformToGeometryIndex[LeafIdx];
215         Если (GeometryIdx == INDEX_NONE)
217           Вызывает ensure(false)
218           Переходит к следующей итерации — continue;
220         Объявляет — int32 VStart = Collection.VertexStart[GeometryIdx];
221         Объявляет — int32 VEnd = VStart + Collection.VertexCount[GeometryIdx];
222         Цикл — for (int32 VIdx = VStart; VIdx < VEnd; VIdx++)
224           Обновляет Bounds операцией += с CombinedTransform.TransformPosition((FVector)Collection.Vertex[VIdx])
227       Вызывает ToRemoveMappings.AddMapping(CollectionIdx, TransformIdx, ToRemoveBounds.Num())
228       Вызывает ToRemoveBounds.Add(Bounds)
```

<a id="sym-219444"></a>

## UFractureToolFixTinyGeo::GetTotalVolume

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.cpp, строка 234 · function

```
double UFractureToolFixTinyGeo::GetTotalVolume(const FGeometryCollection & Collection,const TArray<double> & Volumes)
```

AST · строки 234–249

```
236 Объявляет — double Sum = 0.0;
237 Если (Volumes.Num() != Collection.Transform.Num())
239   Возвращает 0.0
241 Цикл — for (int32 BoneIdx = 0, NumBones = Collection.Transform.Num(); BoneIdx < NumBones; ++BoneIdx)
243   Если (Collection.SimulationType[BoneIdx] == FGeometryCollection::ESimulationTypes::FST_Rigid)
245     Обновляет Sum операцией += с Volumes[BoneIdx]
248 Возвращает Sum
```

<a id="sym-219445"></a>

## UFractureToolFixTinyGeo::GetMinVolume

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.cpp, строка 251 · function

```
double UFractureToolFixTinyGeo::GetMinVolume(double TotalVolume) const
```

AST · строки 251–265

```
253 Объявляет — double MinVolume = 0;
254 Если (TinyGeoSettings->SelectionMethod == EGeometrySelectionMethod::VolumeCubeRoot)
256   Записывает в MinVolume значение TinyGeoSettings->MinVolumeCubeRoot * VolDimScale
257   Записывает в MinVolume значение MinVolume * MinVolume * MinVolume
259 Иначе
261   Записывает в MinVolume значение FMath::Pow(TotalVolume, 1.0 / 3.0) * TinyGeoSettings->RelativeVolume
262   Записывает в MinVolume значение MinVolume * MinVolume * MinVolume
264 Возвращает MinVolume
```

<a id="sym-219446"></a>

## UFractureToolFixTinyGeo::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.cpp, строка 267 · function

```
void UFractureToolFixTinyGeo::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 267–339

```
269 Если (!InToolkit.IsValid())
271   Завершает вызов без значения
273 Объявляет — FFractureEditorModeToolkit* Toolkit = InToolkit.Pin().Get();
275 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
276 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
277 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
279   Если (GeometryCollectionComponent->GetRestCollection())
281     Объявляет — FGeometryCollectionEdit CollectionEdit = GeometryCollectionComponent->EditRestCollection(GeometryCollection::EEditUpdate::RestPhysicsDynamic, false);
282     Объявляет — FGeometryCollection& Collection = *CollectionEdit.GetRestCollection()->GetGeometryCollection();
283     Объявляет — TArray<int32> SelectedBones = GeometryCollectionComponent->GetSelectedBones();
285     Объявляет — TArray<int32> SmallIndices;
286     Объявляет — TArray<double> Volumes;
287     Объявляет — double MinVolume;
288     Если (!CollectTargetBones(Collection, SelectedBones, SmallIndices, Volumes, MinVolume))
290       Переходит к следующей итерации — continue;
294     Объявляет — UE::PlanarCut::ENeighborSelectionMethod SelectionMethod = UE::PlanarCut::ENeighborSelectionMethod::LargestNeighbor;
295     Если (TinyGeoSettings->NeighborSelection == ENeighborSelectionMethod::NearestCenter)
297       Записывает в SelectionMethod значение UE::PlanarCut::ENeighborSelectionMethod::NearestCenter
299     Иначе
299       Если (TinyGeoSettings->NeighborSelection == ENeighborSelectionMethod::LargestContactArea)
301         Записывает в SelectionMethod значение UE::PlanarCut::ENeighborSelectionMethod::LargestContactArea
304     Если (TinyGeoSettings->MergeType == EMergeType::MergeGeometry)
306       Вызывает MergeBones( Collection, TArrayView<const int32>(), // empty view == consider all bones Volumes, MinVolume, SmallIndices, false, /*bUnionJoinedPieces*/ // Note: Union-ing the pieces is nicer in theory, but can leave cracks and non-manifold garbage SelectionMethod, true /*bUseCollectionProximity*/, TinyGeoSettings->bOnlySameParent )
318     Иначе
320       Вызывает MergeClusters( Collection, Volumes, MinVolume, SmallIndices, SelectionMethod, TinyGeoSettings->bOnlyToConnected, TinyGeoSettings->bOnlySameParent )
332     Объявляет — TArray<int32> EmptySelection;
333     Вызывает Refresh(GeometryCollectionComponent, Toolkit, EmptySelection, true /*bClearSelection*/, true /*bMustUpdateBoneColors*/)
338 Вызывает Toolkit->SetOutlinerComponents(GeomCompSelection.Array())
```

<a id="sym-219447"></a>

## UFractureToolFixTinyGeo::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.cpp, строка 341 · function

```
int32 UFractureToolFixTinyGeo::ExecuteFracture(const FFractureToolContext & FractureContext)
```

AST · строки 341–346

```
344 Вызывает checkSlow(false)
345 Возвращает INDEX_NONE
```

<a id="sym-219448"></a>

## UFractureToolFixTinyGeo::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.cpp, строка 348 · function

```
void UFractureToolFixTinyGeo::Setup(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 348–355

```
350 Вызывает Super::Setup(InToolkit)
351 Если (InToolkit.IsValid())
353   Вызывает InToolkit.Pin()->SetOutlinerColumnMode(EOutlinerColumnMode::Size)
```

<a id="sym-219449"></a>

## UFractureTinyGeoSettings::UFractureTinyGeoSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.h, строка 55 · function

```
UFractureTinyGeoSettings::UFractureTinyGeoSettings(const FObjectInitializer & ObjInit)
```

AST · строки 55–57

```
56 Инициализирует — : Super(ObjInit)
57 Пустое тело функции.
```

<a id="sym-219450"></a>

## UFractureToolFixTinyGeo::UFractureToolFixTinyGeo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.h, строка 114 · prototype

```
UFractureToolFixTinyGeo::UFractureToolFixTinyGeo(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219432)

<a id="sym-219451"></a>

## UFractureToolFixTinyGeo::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.h, строка 117 · prototype

```
FText UFractureToolFixTinyGeo::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219433)

Комментарий исходника

```
UFractureTool Interface
```

<a id="sym-219452"></a>

## UFractureToolFixTinyGeo::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.h, строка 118 · prototype

```
FText UFractureToolFixTinyGeo::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219434)

<a id="sym-219453"></a>

## UFractureToolFixTinyGeo::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.h, строка 119 · prototype

```
FSlateIcon UFractureToolFixTinyGeo::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219435)

<a id="sym-219454"></a>

## UFractureToolFixTinyGeo::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.h, строка 121 · function

```
FText UFractureToolFixTinyGeo::GetApplyText() const
```

AST · строки 121–121

```
121 Возвращает FText(NSLOCTEXT("FractureGeoMerge", "ExecuteGeoMerge", "Merge"))
```

<a id="sym-219455"></a>

## UFractureToolFixTinyGeo::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.h, строка 123 · prototype

```
void UFractureToolFixTinyGeo::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0220.md#sym-219437)

<a id="sym-219456"></a>

## UFractureToolFixTinyGeo::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.h, строка 125 · prototype

```
void UFractureToolFixTinyGeo::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219436)

<a id="sym-219457"></a>

## UFractureToolFixTinyGeo::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.h, строка 127 · prototype

```
TArray<UObject * > UFractureToolFixTinyGeo::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219439)

<a id="sym-219458"></a>

## UFractureToolFixTinyGeo::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.h, строка 129 · prototype

```
void UFractureToolFixTinyGeo::FractureContextChanged()
```

[Разбор связанной реализации](symbols-0220.md#sym-219443)

<a id="sym-219459"></a>

## UFractureToolFixTinyGeo::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.h, строка 130 · prototype

```
int32 UFractureToolFixTinyGeo::ExecuteFracture(const FFractureToolContext & FractureContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219447)

<a id="sym-219460"></a>

## UFractureToolFixTinyGeo::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.h, строка 131 · prototype

```
void UFractureToolFixTinyGeo::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219446)

<a id="sym-219461"></a>

## UFractureToolFixTinyGeo::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.h, строка 132 · prototype

```
void UFractureToolFixTinyGeo::Setup(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219448)

<a id="sym-219462"></a>

## UFractureToolFixTinyGeo::ClearVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.h, строка 135 · function

```
void UFractureToolFixTinyGeo::ClearVisualizations()
```

AST · строки 135–140

```
137 Вызывает Super::ClearVisualizations()
138 Вызывает ToRemoveBounds.Empty()
139 Вызывает ToRemoveMappings.Empty()
```

<a id="sym-219463"></a>

## UFractureToolFixTinyGeo::GetTotalVolume

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.h, строка 150 · prototype

```
double UFractureToolFixTinyGeo::GetTotalVolume(const FGeometryCollection & Collection,const TArray<double> & Volumes)
```

[Разбор связанной реализации](symbols-0220.md#sym-219444)

<a id="sym-219464"></a>

## UFractureToolFixTinyGeo::GetMinVolume

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.h, строка 151 · prototype

```
double UFractureToolFixTinyGeo::GetMinVolume(double TotalVolume) const
```

[Разбор связанной реализации](symbols-0220.md#sym-219445)

<a id="sym-219465"></a>

## UFractureToolFixTinyGeo::CollectTargetBones

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolFixTinyGeo.h, строка 154 · prototype

```
bool UFractureToolFixTinyGeo::CollectTargetBones(FGeometryCollection & Collection,const TArray<int32> & Selection,TArray<int32> & OutSmallIndices,TArray<double> & OutVolumes,double & OutMinVolume)
```

[Разбор связанной реализации](symbols-0220.md#sym-219440)

<a id="sym-219466"></a>

## __anone4eee0980111::GetActiveContentBrowserFolderPath

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 70 · function

```
FString __anone4eee0980111::GetActiveContentBrowserFolderPath()
```

AST · строки 70–75

```
72 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
73 Объявляет — const FContentBrowserItemPath CurrentPath = ContentBrowser.GetCurrentPath();
74 Возвращает CurrentPath.HasInternalPath() ? CurrentPath.GetInternalPathString() : FString()
```

<a id="sym-219467"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 83 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPathChosen,const UFractureToolGenerateAsset::FCreationParameters & Params)
```

Явное объявление · строки 83–83

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPathChosen,const UFractureToolGenerateAsset::FCreationParameters & Params). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-219468"></a>

## SCreateGeometryCollectionFromObject::SLATE_BEGIN_ARGS

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 88 · function

```
SCreateGeometryCollectionFromObject::SLATE_BEGIN_ARGS(SCreateGeometryCollectionFromObject)
```

AST · строки 88–97

```
89 Инициализирует — : _AssetFilenameSuffix() , _AssetFilenamePrefix() , _HeadingText() , _CreateButtonText() , _bSplitIslands(false) , _bReimportToMeshOutput(false) , _DataflowAsset(nullptr) , _PhysicalMaterial(nullptr)
97 Пустое тело функции.
```

<a id="sym-219469"></a>

## SCreateGeometryCollectionFromObject::SLATE_ARGUMENT

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 100 · prototype

```
SCreateGeometryCollectionFromObject::SLATE_ARGUMENT(FString,AssetFilenameSuffix)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The default suffix to use for the asset filename
```

<a id="sym-219470"></a>

## SCreateGeometryCollectionFromObject::OnCreateAssetFromActorClicked

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 133 · prototype

```
FReply SCreateGeometryCollectionFromObject::OnCreateAssetFromActorClicked()
```

[Разбор связанной реализации](symbols-0220.md#sym-219489)

Комментарий исходника

```
Callback when the "create asset" button is clicked.
```

<a id="sym-219471"></a>

## SCreateGeometryCollectionFromObject::OnSelectAssetPath

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 136 · prototype

```
void SCreateGeometryCollectionFromObject::OnSelectAssetPath(const FString & Path)
```

[Разбор связанной реализации](symbols-0220.md#sym-219491)

Комментарий исходника

```
Callback when the selected asset path has changed.
```

<a id="sym-219472"></a>

## SCreateGeometryCollectionFromObject::GetDataflowAssetPath

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 138 · function

```
FString SCreateGeometryCollectionFromObject::GetDataflowAssetPath() const
```

AST · строки 138–145

```
140 Если (DataflowAsset)
142   Возвращает DataflowAsset->GetPathName()
144 Возвращает FString()
```

<a id="sym-219473"></a>

## SCreateGeometryCollectionFromObject::OnDataflowAssetChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 146 · function

```
void SCreateGeometryCollectionFromObject::OnDataflowAssetChanged(const FAssetData & InAssetData)
```

AST · строки 146–149

```
148 Записывает в DataflowAsset значение Cast<UDataflow>(InAssetData.GetAsset())
```

<a id="sym-219474"></a>

## SCreateGeometryCollectionFromObject::GetPhysicalMaterialPath

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 151 · function

```
FString SCreateGeometryCollectionFromObject::GetPhysicalMaterialPath() const
```

AST · строки 151–158

```
153 Если (PhysicalMaterial)
155   Возвращает PhysicalMaterial->GetPathName()
157 Возвращает FString()
```

<a id="sym-219475"></a>

## SCreateGeometryCollectionFromObject::OnPhysicalMaterialChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 159 · function

```
void SCreateGeometryCollectionFromObject::OnPhysicalMaterialChanged(const FAssetData & InAssetData)
```

AST · строки 159–162

```
161 Записывает в PhysicalMaterial значение Cast<UPhysicalMaterial>(InAssetData.GetAsset())
```

<a id="sym-219476"></a>

## SCreateGeometryCollectionFromObject::OnCancelCreateAssetFromActor

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 166 · prototype

```
FReply SCreateGeometryCollectionFromObject::OnCancelCreateAssetFromActor()
```

[Разбор связанной реализации](symbols-0220.md#sym-219490)

Комментарий исходника

```
Destroys the window when the operation is cancelled.
```

<a id="sym-219477"></a>

## SCreateGeometryCollectionFromObject::OnLevelSelectionChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 169 · prototype

```
void SCreateGeometryCollectionFromObject::OnLevelSelectionChanged(UObject * InObjectSelected)
```

[Разбор связанной реализации](symbols-0220.md#sym-219492)

Комментарий исходника

```
Callback when level selection has changed, will destroy the window.
```

<a id="sym-219478"></a>

## SCreateGeometryCollectionFromObject::OnFilenameChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 172 · prototype

```
void SCreateGeometryCollectionFromObject::OnFilenameChanged(const FText & InNewName)
```

[Разбор связанной реализации](symbols-0220.md#sym-219493)

Комментарий исходника

```
Callback when the user changes the filename for the Blueprint
```

<a id="sym-219479"></a>

## SCreateGeometryCollectionFromObject::IsCreateAssetFromActorEnabled

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 175 · prototype

```
bool SCreateGeometryCollectionFromObject::IsCreateAssetFromActorEnabled() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219494)

Комментарий исходника

```
Callback to see if creating an asset is enabled
```

<a id="sym-219480"></a>

## SCreateGeometryCollectionFromObject::RequestDestroyParentWindow

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 178 · prototype

```
void SCreateGeometryCollectionFromObject::RequestDestroyParentWindow()
```

[Разбор связанной реализации](symbols-0220.md#sym-219488)

Комментарий исходника

```
Rquest to destroy the parent window
```

<a id="sym-219481"></a>

## SCreateGeometryCollectionFromObject::Construct

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 232 · function

```
void SCreateGeometryCollectionFromObject::Construct(const FArguments & InArgs,TSharedPtr<SWindow> InParentWindow)
```

AST · строки 232–533

```
234 Записывает в AssetFilenameSuffix значение InArgs._AssetFilenameSuffix
235 Записывает в AssetFilenamePrefix значение InArgs._AssetFilenamePrefix
236 Записывает в HeadingText значение InArgs._HeadingText
237 Записывает в CreateButtonText значение InArgs._CreateButtonText
238 Записывает в OnCreateAssetAction значение InArgs._OnCreateAssetAction
239 Записывает в bSplitIslands значение InArgs._bSplitIslands
240 Записывает в bFromToMeshTool значение InArgs._bReimportToMeshOutput
241 Записывает в bUseRootProxies значение InArgs._bUseRootProxies
242 Записывает в DataflowAsset значение InArgs._DataflowAsset
243 Записывает в PhysicalMaterial значение InArgs._PhysicalMaterial
246 Если (InArgs._AssetPath.IsEmpty())
248   Записывает в AssetPath значение FString("/Game")
250 Иначе
252   Записывает в AssetPath значение InArgs._AssetPath
255 Записывает в bIsReportingError значение false
257 Объявляет — FPathPickerConfig PathPickerConfig;
258 Записывает в PathPickerConfig.bShowViewOptions значение true
259 Записывает в PathPickerConfig.DefaultPath значение AssetPath
260 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateRaw(this, &SCreateGeometryCollectionFromObject::OnSelectAssetPath)
262 Записывает в SelectionDelegateHandle значение USelection::SelectionChangedEvent.AddSP(this, &SCreateGeometryCollectionFromObject::OnLevelSelectionChanged)
265 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
267 Записывает в ParentWindow значение InParentWindow
269 Объявляет — FString PackageName;
270 Вызывает ActorInstanceLabel.Empty()
272 Если (InArgs._DefaultNameOverride.IsEmpty())
274   Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
275   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
277     Объявляет — AActor* Actor = Cast<AActor>(*Iter);
278     Если (Actor)
280       Обновляет ActorInstanceLabel операцией += с Actor->GetActorLabel()
281       Выходит из ближайшего цикла или switch — break;
285 Иначе
287   Записывает в ActorInstanceLabel значение InArgs._DefaultNameOverride.ToString()
290 Если (!AssetFilenamePrefix.IsEmpty())
292   Записывает в ActorInstanceLabel значение AssetFilenamePrefix + TEXT("_") + ActorInstanceLabel
294 Если (!AssetFilenameSuffix.IsEmpty())
296   Записывает в ActorInstanceLabel значение ActorInstanceLabel + TEXT("_") + AssetFilenameSuffix
299 Записывает в ActorInstanceLabel значение UPackageTools::SanitizePackageName(ActorInstanceLabel)
301 Объявляет — FString AssetName = ActorInstanceLabel;
302 Объявляет — FString BasePath = AssetPath / AssetName;
303 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
304 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(BasePath, TEXT(""), PackageName, AssetName)
306 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(16.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 8.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(HeadingText) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(FileNameWidget, SEditableTextBox) .Text(FText::FromString(AssetName)) .OnTextChanged(this, &SCreateGeometryCollectionFromObject::OnFilenameChanged) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .Padding(4.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 8.0f, 0.0f) .FillWidth(0.5f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ReimportToMeshLabel", "Reimport From 'ToMesh'")) .ToolTipText(LOCTEXT("FromToMeshToolTip", "Only check for meshes that were created by the ToMesh tool in Fracture Mode. Does not apply if creating from a Geometry Collection source.")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SCheckBox) .IsChecked_Lambda([this]()->ECheckBoxState { return bFromToMeshTool ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { if (NewState == ECheckBoxState::Undetermined) { return; } bFromToMeshTool = NewState == ECheckBoxState::Checked; }) .ToolTipText(LOCTEXT("FromToMeshToolTip", "Only check for meshes that were created by the ToMesh tool in Fracture Mode. Does not apply if creating from a Geometry Collection source.")) ] ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 8.0f, 0.0f) .FillWidth(0.5f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SplitMeshesLabel", "Split Meshes")) .ToolTipText(LOCTEXT("SplitComponentsToolTip", "If checked, triangles that are not topologically connected will be assigned separate bones on import. Does not apply if creating from a Geometry Collection source.")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SCheckBox) .IsChecked_Lambda([this]()->ECheckBoxState { return bSplitIslands ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { if (NewState == ECheckBoxState::Undetermined) { return; } bSplitIslands = NewState == ECheckBoxState::Checked; }) .ToolTipText(LOCTEXT("SplitComponentsToolTip", "If checked, triangles that are not topologically connected will be assigned separate bones on import. Does not apply if creating from a Geometry Collection source.")) ] ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 8.0f, 0.0f) .FillWidth(0.5f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("UseRootProxiesLabel", "Use Root Proxies")) .ToolTipText(LOCTEXT("UseRootProxiesToolTip", "If checked, the meshes used to create the geometry collection will be used as root proxies for rendering the unbroken state.")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SCheckBox) .IsChecked_Lambda([this]()->ECheckBoxState { return bUseRootProxies ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState NewState) { if (NewState == ECheckBoxState::Undetermined) { return; } bUseRootProxies = NewState == ECheckBoxState::Checked; }) .ToolTipText(LOCTEXT("UseRootProxiesToolTip", "If checked, the meshes used to create the geometry collection will be used as root proxies for rendering the unbroken state.")) ] ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 8.0f, 0.0f) .FillWidth(0.5f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("DataflowAssetLabel", "Dataflow")) .ToolTipText(LOCTEXT("DataflowAssetToolTip", "Optionally assign a Dataflow to the new Geometry Collection, to procedurally define its fracture and clustering.")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SObjectPropertyEntryBox) .ObjectPath(this, &SCreateGeometryCollectionFromObject::GetDataflowAssetPath) .OnObjectChanged(this, &SCreateGeometryCollectionFromObject::OnDataflowAssetChanged) .AllowedClass(UDataflow::StaticClass()) .DisplayUseSelected(true) .DisplayBrowse(true) .DisplayThumbnail(true) .AllowCreate(true) .AllowClear(true) ] ] + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 8.0f, 0.0f) .FillWidth(0.5f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("PhysicalMaterialAssetLabel", "PhysicalMaterial")) .ToolTipText(LOCTEXT("PhysicalMaterialAssetToolTip", "Optionally assign a Physical material to the new Geometry Collection.")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SObjectPropertyEntryBox) .ObjectPath(this, &SCreateGeometryCollectionFromObject::GetPhysicalMaterialPath) .OnObjectChanged(this, &SCreateGeometryCollectionFromObject::OnPhysicalMaterialChanged) .AllowedClass(UPhysicalMaterial::StaticClass()) .DisplayUseSelected(true) .DisplayBrowse(true) .DisplayThumbnail(true) .AllowCreate(true) .AllowClear(true) ] ] ] ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() .Padding(0.f, 16.f, 0.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SPrimaryButton) .OnClicked(this, &SCreateGeometryCollectionFromObject::OnCreateAssetFromActorClicked) .Text(CreateButtonText) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(16.f, 0.f, 0.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("CancelButtonText", "Cancel")) .OnClicked(this, &SCreateGeometryCollectionFromObject::OnCancelCreateAssetFromActor) ] ] ] ] ]
532 Вызывает OnFilenameChanged(FText::FromString(AssetName))
```

<a id="sym-219482"></a>

## SCreateGeometryCollectionFromObject::Construct::__anone4eee0980202

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 370 · function

```
ECheckBoxState SCreateGeometryCollectionFromObject::Construct::__anone4eee0980202()
```

Лямбда AST · строки 370–372

```
369 Захват лямбды — [this]
371 Возвращает bFromToMeshTool ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-219483"></a>

## SCreateGeometryCollectionFromObject::Construct::__anone4eee0980302

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 374 · function

```
SCreateGeometryCollectionFromObject::Construct::__anone4eee0980302(ECheckBoxState NewState)
```

Лямбда AST · строки 374–380

```
373 Захват лямбды — [this]
375 Если (NewState == ECheckBoxState::Undetermined)
377   Завершает вызов без значения
379 Записывает в bFromToMeshTool значение NewState == ECheckBoxState::Checked
```

<a id="sym-219484"></a>

## SCreateGeometryCollectionFromObject::Construct::__anone4eee0980402

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 402 · function

```
ECheckBoxState SCreateGeometryCollectionFromObject::Construct::__anone4eee0980402()
```

Лямбда AST · строки 402–404

```
401 Захват лямбды — [this]
403 Возвращает bSplitIslands ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-219485"></a>

## SCreateGeometryCollectionFromObject::Construct::__anone4eee0980502

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 406 · function

```
SCreateGeometryCollectionFromObject::Construct::__anone4eee0980502(ECheckBoxState NewState)
```

Лямбда AST · строки 406–412

```
405 Захват лямбды — [this]
407 Если (NewState == ECheckBoxState::Undetermined)
409   Завершает вызов без значения
411 Записывает в bSplitIslands значение NewState == ECheckBoxState::Checked
```

<a id="sym-219486"></a>

## SCreateGeometryCollectionFromObject::Construct::__anone4eee0980602

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 434 · function

```
ECheckBoxState SCreateGeometryCollectionFromObject::Construct::__anone4eee0980602()
```

Лямбда AST · строки 434–436

```
433 Захват лямбды — [this]
435 Возвращает bUseRootProxies ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-219487"></a>

## SCreateGeometryCollectionFromObject::Construct::__anone4eee0980702

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 438 · function

```
SCreateGeometryCollectionFromObject::Construct::__anone4eee0980702(ECheckBoxState NewState)
```

Лямбда AST · строки 438–444

```
437 Захват лямбды — [this]
439 Если (NewState == ECheckBoxState::Undetermined)
441   Завершает вызов без значения
443 Записывает в bUseRootProxies значение NewState == ECheckBoxState::Checked
```

<a id="sym-219488"></a>

## SCreateGeometryCollectionFromObject::RequestDestroyParentWindow

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 535 · function

```
void SCreateGeometryCollectionFromObject::RequestDestroyParentWindow()
```

AST · строки 535–543

```
537 Вызывает USelection::SelectionChangedEvent.Remove(SelectionDelegateHandle)
539 Если (ParentWindow.IsValid())
541   Вызывает ParentWindow.Pin()->RequestDestroyWindow()
```

<a id="sym-219489"></a>

## SCreateGeometryCollectionFromObject::OnCreateAssetFromActorClicked

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 545 · function

```
FReply SCreateGeometryCollectionFromObject::OnCreateAssetFromActorClicked()
```

AST · строки 545–559

```
547 Вызывает RequestDestroyParentWindow()
548 Объявляет — UFractureToolGenerateAsset::FCreationParameters Params { .AssetPath = AssetPath / FileNameWidget->GetText().ToString(), .bFromToMeshTool = bFromToMeshTool, .bSplitIslands = bSplitIslands, .bUseRootProxies = bUseRootProxies, .DataflowAsset = DataflowAsset, .PhysicalMaterial = PhysicalMaterial, };
557 Вызывает OnCreateAssetAction.ExecuteIfBound(Params)
558 Возвращает FReply::Handled()
```

<a id="sym-219490"></a>

## SCreateGeometryCollectionFromObject::OnCancelCreateAssetFromActor

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 561 · function

```
FReply SCreateGeometryCollectionFromObject::OnCancelCreateAssetFromActor()
```

AST · строки 561–565

```
563 Вызывает RequestDestroyParentWindow()
564 Возвращает FReply::Handled()
```

<a id="sym-219491"></a>

## SCreateGeometryCollectionFromObject::OnSelectAssetPath

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 567 · function

```
void SCreateGeometryCollectionFromObject::OnSelectAssetPath(const FString & Path)
```

AST · строки 567–571

```
569 Записывает в AssetPath значение Path
570 Вызывает OnFilenameChanged(FileNameWidget->GetText())
```

<a id="sym-219492"></a>

## SCreateGeometryCollectionFromObject::OnLevelSelectionChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 573 · function

```
void SCreateGeometryCollectionFromObject::OnLevelSelectionChanged(UObject * InObjectSelected)
```

Передаёт управление RequestDestroyParentWindow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 573–577

```
576 Вызывает RequestDestroyParentWindow()
```

<a id="sym-219493"></a>

## SCreateGeometryCollectionFromObject::OnFilenameChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 579 · function

```
void SCreateGeometryCollectionFromObject::OnFilenameChanged(const FText & InNewName)
```

AST · строки 579–608

```
581 Объявляет — TArray<FAssetData> AssetData;
582 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
583 Вызывает AssetRegistryModule.Get().GetAssetsByPath(FName(*AssetPath), AssetData)
585 Объявляет — FText ErrorText;
586 Если (!FFileHelper::IsFilenameValidForSaving(InNewName.ToString(), ErrorText) || !FName(*InNewName.ToString()).IsValidObjectName(ErrorText))
588   Вызывает FileNameWidget->SetError(ErrorText)
589   Записывает в bIsReportingError значение true
590   Завершает вызов без значения
592 Иначе
595   Цикл — for (auto Iter = AssetData.CreateConstIterator(); Iter; ++Iter)
597     Если (Iter->AssetName.ToString() == InNewName.ToString())
599       Вызывает FileNameWidget->SetError(LOCTEXT("AssetInUseError", "Asset name already in use!"))
600       Записывает в bIsReportingError значение true
601       Завершает вызов без значения
606 Вызывает FileNameWidget->SetError(FText::FromString(TEXT("")))
607 Записывает в bIsReportingError значение false
```

<a id="sym-219494"></a>

## SCreateGeometryCollectionFromObject::IsCreateAssetFromActorEnabled

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 610 · function

```
bool SCreateGeometryCollectionFromObject::IsCreateAssetFromActorEnabled() const
```

Возвращает результат применения оператора ! к bIsReportingError.

AST · строки 610–613

```
612 Возвращает !bIsReportingError
```

<a id="sym-219495"></a>

## UFractureToolGenerateAsset::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 615 · function

```
FText UFractureToolGenerateAsset::GetDisplayText() const
```

AST · строки 615–618

```
617 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolGenerateAsset", "New"))
```

<a id="sym-219496"></a>

## UFractureToolGenerateAsset::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 620 · function

```
FText UFractureToolGenerateAsset::GetTooltipText() const
```

AST · строки 620–623

```
622 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolGenerateAssetTooltip", "Generate a Geometry Collection Asset from selected Static Meshes and/or Geometry Collections."))
```

<a id="sym-219497"></a>

## UFractureToolGenerateAsset::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 625 · function

```
FSlateIcon UFractureToolGenerateAsset::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.GenerateAsset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 625–628

```
627 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.GenerateAsset")
```

<a id="sym-219498"></a>

## UFractureToolGenerateAsset::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 630 · function

```
void UFractureToolGenerateAsset::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 630–634

```
632 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "GenerateAsset", "New", "Generate a new Geometry Collection Asset from the selected Static Meshes and/or Geometry Collections. Geometry Collections are assets that support fracture.", EUserInterfaceActionType::ToggleButton, FInputChord())
633 Записывает в BindingContext->GenerateAsset значение UICommandInfo
```

<a id="sym-219499"></a>

## UFractureToolGenerateAsset::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 636 · function

```
bool UFractureToolGenerateAsset::CanExecute() const
```

AST · строки 636–639

```
638 Возвращает (IsStaticMeshSelected() || IsGeometryCollectionSelected())
```

<a id="sym-219500"></a>

## UFractureToolGenerateAsset::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 641 · function

```
void UFractureToolGenerateAsset::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 641–655

```
643 Записывает в Toolkit значение InToolkit
645 Объявляет — USelection* SelectionSet = GEditor->GetSelectedActors();
647 Объявляет — TArray<AActor*> SelectedActors;
648 Вызывает SelectedActors.Reserve(SelectionSet->Num())
650 Вызывает SelectionSet->GetSelectedObjects(SelectedActors)
652 Вызывает OpenGenerateAssetDialog(SelectedActors)
```

<a id="sym-219501"></a>

## UFractureToolGenerateAsset::GetDefaultAssetPath

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 657 · function

```
FString UFractureToolGenerateAsset::GetDefaultAssetPath(const TArray<AActor * > & Actors) const
```

AST · строки 657–727

```
659 Объявляет — FString UseAssetPath;
661 Объявляет — const UFractureModeSettings* Settings = GetDefault<UFractureModeSettings>();
662 Объявляет — bool bFailedToFindContentBrowser = false, bFailedToFindLastUsedFolder = false;
663 Если (Settings->NewAssetLocation == EFractureModeNewAssetLocation::ContentBrowserFolder)
665   Объявляет — FString ActiveContentFolder = GetActiveContentBrowserFolderPath();
666   Если (ActiveContentFolder.IsEmpty())
668     Записывает в bFailedToFindContentBrowser значение true
670   Иначе
672     Записывает в UseAssetPath значение ActiveContentFolder
675 Если (bFailedToFindContentBrowser || Settings->NewAssetLocation == EFractureModeNewAssetLocation::LastUsedFolder)
677   Если (AssetPath.IsEmpty())
679     Записывает в bFailedToFindLastUsedFolder значение true
681   Иначе
683     Записывает в UseAssetPath значение AssetPath
686 Если (bFailedToFindLastUsedFolder || Settings->NewAssetLocation == EFractureModeNewAssetLocation::SourceAssetFolder)
688   Перебор — for (const AActor* Actor : Actors)
691     Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
692     Вызывает Actor->GetComponents(StaticMeshComponents, true)
693     Объявляет — const UStaticMesh* FoundMeshAsset = nullptr;
694     Перебор — for (UStaticMeshComponent* StaticMeshComponent : StaticMeshComponents)
696       Записывает в FoundMeshAsset значение StaticMeshComponent ? StaticMeshComponent->GetStaticMesh().Get() : nullptr
697       Если (FoundMeshAsset)
699         Выходит из ближайшего цикла или switch — break;
702     Если (FoundMeshAsset)
704       Записывает в UseAssetPath значение FoundMeshAsset->GetPathName()
705       Выходит из ближайшего цикла или switch — break;
708     Объявляет — TArray<UGeometryCollectionComponent*> GeometryCollectionComponents;
709     Вызывает Actor->GetComponents(GeometryCollectionComponents, true)
710     Объявляет — const UGeometryCollection* FoundRestAsset = nullptr;
711     Перебор — for (UGeometryCollectionComponent* GCComp : GeometryCollectionComponents)
713       Записывает в FoundRestAsset значение GCComp ? GCComp->GetRestCollection() : nullptr
714       Если (FoundRestAsset)
716         Выходит из ближайшего цикла или switch — break;
719     Если (FoundRestAsset)
721       Записывает в UseAssetPath значение FoundRestAsset->GetPathName()
722       Выходит из ближайшего цикла или switch — break;
726 Возвращает UseAssetPath
```

<a id="sym-219502"></a>

## UFractureToolGenerateAsset::OpenGenerateAssetDialog

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 730 · function

```
void UFractureToolGenerateAsset::OpenGenerateAssetDialog(TArray<AActor * > & Actors)
```

AST · строки 730–768

```
732 Объявляет — TSharedPtr<SWindow> PickAssetPathWindow;
734 Вызывает SAssignNew(PickAssetPathWindow, SWindow) .Title(LOCTEXT("SelectPath", "Select Path")) .ToolTipText(LOCTEXT("SelectPathTooltip", "Select the asset path for your new Geometry Collection")) .ClientSize(FVector2D(500, 500))
739 Записывает в AssetPath значение GetDefaultAssetPath(Actors)
743 Объявляет — TSharedPtr<SCreateGeometryCollectionFromObject> CreateAssetDialog;
744 Вызывает PickAssetPathWindow->SetContent( SAssignNew(CreateAssetDialog, SCreateGeometryCollectionFromObject, PickAssetPathWindow) .AssetFilenamePrefix(TEXT("GC")) .HeadingText(LOCTEXT("CreateGeometryCollection_Heading", "Geometry Collection Name")) .CreateButtonText(LOCTEXT("CreateGeometryCollection_ButtonLabel", "Create Geometry Collection")) .AssetPath(AssetPath) .DataflowAsset(LastDataflowAsset) .PhysicalMaterial(LastPhysicalMaterial) .bReimportToMeshOutput(bLastFromToMesh) .bSplitIslands(bLastSplitComponents) .bUseRootProxies(bLastUseRootProxies) .OnCreateAssetAction(FOnPathChosen::CreateUObject(this, &UFractureToolGenerateAsset::OnGenerateAssetPathChosen, Actors)) )
758 Объявляет — TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow();
759 Если (RootWindow.IsValid())
761   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(PickAssetPathWindow.ToSharedRef(), RootWindow.ToSharedRef())
763 Иначе
765   Вызывает FSlateApplication::Get().AddWindow(PickAssetPathWindow.ToSharedRef())
```

<a id="sym-219503"></a>

## UFractureToolGenerateAsset::OnGenerateAssetPathChosen

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 770 · function

```
void UFractureToolGenerateAsset::OnGenerateAssetPathChosen(const UFractureToolGenerateAsset::FCreationParameters & Params,TArray<AActor * > Actors)
```

AST · строки 770–855

```
773 Объявляет — int32 LastSlash = INDEX_NONE;
774 Если (Params.AssetPath.FindLastChar('/', LastSlash))
776   Записывает в AssetPath значение Params.AssetPath.Left(LastSlash)
778 Записывает в bLastFromToMesh значение Params.bFromToMeshTool
779 Записывает в bLastSplitComponents значение Params.bSplitIslands
780 Записывает в bLastUseRootProxies значение Params.bUseRootProxies
781 Записывает в LastDataflowAsset значение Params.DataflowAsset
782 Записывает в LastPhysicalMaterial значение Params.PhysicalMaterial
784 Объявляет — UGeometryCollectionComponent* GeometryCollectionComponent = nullptr;
786 Если (Actors.Num() > 0)
788   Объявляет — AActor* FirstActor = Actors[0];
790   Объявляет — AGeometryCollectionActor* GeometryCollectionActor = nullptr;
792   Записывает в GeometryCollectionActor значение ConvertActorsToGeometryCollection(Params, false/*bAddInternalMaterials*/, Actors)
793   Если (!GeometryCollectionActor)
795     Завершает вызов без значения
798   Записывает в GeometryCollectionComponent значение GeometryCollectionActor->GetGeometryCollectionComponent()
800   Объявляет — FScopedColorEdit EditBoneColor = GeometryCollectionComponent->EditBoneSelection();
801   Вызывает EditBoneColor.SetShowBoneColors(true)
804   Объявляет — const FVector ActorLocation(FirstActor->GetActorLocation());
805   Вызывает GeometryCollectionActor->SetActorLocation(ActorLocation)
808   Вызывает GEditor->SelectNone(true, true, false)
809   Вызывает GEditor->SelectActor(GeometryCollectionActor, true, true)
811   Вызывает EditBoneColor.SelectBones(GeometryCollection::ESelectionMode::AllGeometry)
813   Если (Toolkit.IsValid())
815     Объявляет — TSharedPtr<FFractureEditorModeToolkit> SharedToolkit(Toolkit.Pin());
816     Вызывает SharedToolkit->SetOutlinerComponents({ GeometryCollectionComponent })
817     Вызывает SharedToolkit->SetBoneSelection(GeometryCollectionComponent, EditBoneColor.GetSelectedBones(), true)
819     Вызывает SharedToolkit->OnSetLevelViewValue(-1)
821     Вызывает SharedToolkit->RegenerateOutliner()
822     Вызывает SharedToolkit->RegenerateHistogram()
824     Вызывает SharedToolkit->UpdateExplodedVectors(GeometryCollectionComponent)
827   Вызывает GeometryCollectionComponent->MarkRenderDynamicDataDirty()
828   Вызывает GeometryCollectionComponent->MarkRenderStateDirty()
832   Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveSourceActors", "Remove Source Actors"));
834   Объявляет — auto DestroyActor = [](AActor* Actor) { if (UWorld* ActorWorld = Actor->GetWorld()) { if (GIsEditor && GUnrealEd) { GUnrealEd->DeleteActors(TArray{ Actor }, ActorWorld, GUnrealEd->GetSelectedActors()->GetElementSelectionSet()); } else { ActorWorld->DestroyActor(Actor); } } };
849   Перебор — for (AActor* Actor : Actors)
851     Вызывает Actor->Modify()
852     Вызывает DestroyActor(Actor)
```

<a id="sym-219504"></a>

## UFractureToolGenerateAsset::OnGenerateAssetPathChosen::__anone4eee0980802

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 835 · function

```
UFractureToolGenerateAsset::OnGenerateAssetPathChosen::__anone4eee0980802(AActor* Actor)
```

Лямбда AST · строки 835–847

```
834 Захват лямбды — []
836 Если (UWorld* ActorWorld = Actor->GetWorld())
838   Если (GIsEditor && GUnrealEd)
840     Вызывает GUnrealEd->DeleteActors(TArray{ Actor }, ActorWorld, GUnrealEd->GetSelectedActors()->GetElementSelectionSet())
842   Иначе
844     Вызывает ActorWorld->DestroyActor(Actor)
```

<a id="sym-219505"></a>

## UFractureToolGenerateAsset::ConvertActorsToGeometryCollection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 857 · function

```
AGeometryCollectionActor * UFractureToolGenerateAsset::ConvertActorsToGeometryCollection(const FCreationParameters & Params,bool bAddInternalMaterials,TArray<AActor * > & Actors)
```

AST · строки 857–1029

```
859 Вызывает ensure(!bAddInternalMaterials)
860 Вызывает ensure(Actors.Num() > 0)
861 Объявляет — AActor* FirstActor = Actors[0];
862 Объявляет — const FString& Name = FirstActor->GetActorLabel();
863 Объявляет — const FVector FirstActorLocation(FirstActor->GetActorLocation());
865 Операция — using FGeometryCollectionSharedPtr = TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe>;
868 Объявляет — int32 SourceTriCount = 0;
870 Перебор — for (AActor* Actor : Actors)
872   Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
873   Вызывает Actor->GetComponents(StaticMeshComponents, true)
874   Цикл — for (int32 ii = 0, ni = StaticMeshComponents.Num(); ii < ni; ++ii)
876     Если (UStaticMeshComponent* StaticMeshComponent = StaticMeshComponents[ii])
878       Если (UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh())
880         Обновляет SourceTriCount операцией += с StaticMesh->GetNumTriangles(0)
885   Объявляет — TArray<UGeometryCollectionComponent*> GeometryCollectionComponents;
886   Вызывает Actor->GetComponents(GeometryCollectionComponents, true)
887   Цикл — for (int32 ii = 0, ni = GeometryCollectionComponents.Num(); ii < ni; ++ii)
889     Если (UGeometryCollectionComponent* GeometryCollectionComponent = GeometryCollectionComponents[ii])
891       Если (const UGeometryCollection* RestCollection = GeometryCollectionComponent->GetRestCollection())
893         Если (const FGeometryCollectionSharedPtr Collection = RestCollection->GetGeometryCollection())
895           Обновляет SourceTriCount операцией += с Collection->Indices.Num()
902 Объявляет — constexpr int32 ThresholdToCautionAboutLargeInput = 1000000;
903 Если (SourceTriCount > ThresholdToCautionAboutLargeInput)
905   Объявляет — EAppReturnType::Type Ret = FMessageDialog::Open(EAppMsgType::YesNo, FText::Format(LOCTEXT("FractureLargeInputQuestion", "Sources with a large number of triangles ({0}) may take time to convert to Geometry Collection. Continue?"), SourceTriCount), LOCTEXT("FractureLargeInputTitle", "Process large input?"));
908   Если (Ret == EAppReturnType::No)
910     Возвращает nullptr
914 Объявляет — FScopedSlowTask SlowTask(SourceTriCount, LOCTEXT("FractureCreateNewGeometryCollection", "Creating new Geometry Collection"));
915 Вызывает SlowTask.MakeDialog()
917 Объявляет — AGeometryCollectionActor* NewActor = CreateNewGeometryActor(Params.AssetPath, FTransform(), true);
919 Объявляет — FGeometryCollectionEdit GeometryCollectionEdit = NewActor->GetGeometryCollectionComponent()->EditRestCollection(GeometryCollection::EEditUpdate::RestPhysicsDynamic);
920 Объявляет — UGeometryCollection* FracturedGeometryCollection = GeometryCollectionEdit.GetRestCollection();
921 Вызывает check(FracturedGeometryCollection)
923 Перебор — for (AActor* Actor : Actors)
925   Объявляет — const FTransform ActorTransform(Actor->GetTransform());
926   Объявляет — const FVector ActorOffset(Actor->GetActorLocation() - FirstActor->GetActorLocation());
928   Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
929   Вызывает Actor->GetComponents(StaticMeshComponents, true)
930   Цикл — for (int32 ii = 0, ni = StaticMeshComponents.Num(); ii < ni; ++ii)
933     Объявляет — UStaticMeshComponent* StaticMeshComponent = StaticMeshComponents[ii];
934     Если (StaticMeshComponent != nullptr)
936       Объявляет — UStaticMesh* ComponentStaticMesh = StaticMeshComponent->GetStaticMesh();
937       Если (ComponentStaticMesh != nullptr)
940         Обновляет FracturedGeometryCollection->EnableNanite операцией |= с ComponentStaticMesh->IsNaniteEnabled()
941         Вызывает SlowTask.EnterProgressFrame(ComponentStaticMesh->GetNumTriangles(0))
944       Объявляет — FTransform ComponentTransform(StaticMeshComponent->GetComponentTransform());
945       Вызывает ComponentTransform.SetTranslation((ComponentTransform.GetTranslation() - ActorTransform.GetTranslation()) + ActorOffset)
948       Объявляет — FSoftObjectPath SourceSoftObjectPath(ComponentStaticMesh);
949       Объявляет — decltype(FGeometryCollectionSource::SourceMaterial) SourceMaterials(StaticMeshComponent->GetMaterials());
950       Объявляет — bool bSetInternalFromMaterialIndex = Params.bFromToMeshTool;
952       Вызывает FracturedGeometryCollection->GeometrySource.Emplace(SourceSoftObjectPath, ComponentTransform, SourceMaterials, Params.bSplitIslands, bSetInternalFromMaterialIndex)
954       Вызывает FGeometryCollectionEngineConversion::AppendStaticMesh(ComponentStaticMesh, SourceMaterials, ComponentTransform, FracturedGeometryCollection, false/*bReindexMaterials*/, bAddInternalMaterials, Params.bSplitIslands, bSetInternalFromMaterialIndex)
958   Объявляет — TArray<UGeometryCollectionComponent*> GeometryCollectionComponents;
959   Вызывает Actor->GetComponents(GeometryCollectionComponents, true)
960   Цикл — for (int32 ii = 0, ni = GeometryCollectionComponents.Num(); ii < ni; ++ii)
962     Объявляет — UGeometryCollectionComponent* GeometryCollectionComponent = GeometryCollectionComponents[ii];
963     Если (GeometryCollectionComponent != nullptr)
965       Объявляет — const UGeometryCollection* RestCollection = GeometryCollectionComponent->GetRestCollection();
966       Если (RestCollection != nullptr)
969         Обновляет FracturedGeometryCollection->EnableNanite операцией |= с RestCollection->EnableNanite
971         Если (const FGeometryCollectionSharedPtr Collection = RestCollection->GetGeometryCollection())
973           Вызывает SlowTask.EnterProgressFrame(Collection->Indices.Num())
977       Объявляет — FTransform ComponentTransform(GeometryCollectionComponent->GetComponentTransform());
978       Вызывает ComponentTransform.SetTranslation((ComponentTransform.GetTranslation() - ActorTransform.GetTranslation()) + ActorOffset)
981       Объявляет — FSoftObjectPath SourceSoftObjectPath(RestCollection);
983       Объявляет — int32 NumMaterials = GeometryCollectionComponent->GetNumMaterials();
984       Объявляет — TArray<TObjectPtr<UMaterialInterface>> SourceMaterials;
985       Вызывает SourceMaterials.SetNum(NumMaterials)
986       Цикл — for (int32 MaterialIndex = 0; MaterialIndex < NumMaterials; ++MaterialIndex)
988         Записывает в SourceMaterials[MaterialIndex] значение GeometryCollectionComponent->GetMaterial(MaterialIndex)
990       Объявляет — constexpr bool bSplitCollectionComponents = false, bSetInternalFromMaterialIndex = false;
991       Вызывает FracturedGeometryCollection->GeometrySource.Emplace(SourceSoftObjectPath, ComponentTransform, SourceMaterials, bSplitCollectionComponents, bSetInternalFromMaterialIndex)
993       Вызывает FGeometryCollectionEngineConversion::AppendGeometryCollection(RestCollection, GeometryCollectionComponent, ComponentTransform, FracturedGeometryCollection, false /*bReindexMaterials*/)
999 Если (Params.PhysicalMaterial)
1001   Записывает в FracturedGeometryCollection->PhysicsMaterial значение Params.PhysicalMaterial
1004 Если (Params.bUseRootProxies)
1006   Записывает в FracturedGeometryCollection->CustomRendererType значение UGeometryCollectionRootProxyRenderer::StaticClass()
1007   Вызывает FracturedGeometryCollection->SetRootProxiesFromGeometrySources()
1010 Вызывает FracturedGeometryCollection->InitializeMaterials(bAddInternalMaterials)
1012 Если (Params.DataflowAsset)
1014   Вызывает FracturedGeometryCollection->DataflowInstance.SetDataflowAsset(Params.DataflowAsset)
1017 Вызывает AddSingleRootNodeIfRequired(FracturedGeometryCollection)
1019 Вызывает FracturedGeometryCollection->InvalidateCollection()
1020 Вызывает FracturedGeometryCollection->RebuildRenderData()
1023 Вызывает ::GeometryCollection::GenerateTemporaryGuids(FracturedGeometryCollection->GetGeometryCollection().Get(), 0 , true)
1025 Объявляет — const UFractureModeSettings* ModeSettings = GetDefault<UFractureModeSettings>();
1026 Вызывает ModeSettings->ApplyDefaultSettings(*FracturedGeometryCollection->GetGeometryCollection())
1028 Возвращает NewActor
```

<a id="sym-219506"></a>

## UFractureToolGenerateAsset::CreateNewGeometryActor

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 1031 · function

```
class:AGeometryCollectionActor * UFractureToolGenerateAsset::CreateNewGeometryActor(const FString & InAssetPath,const FTransform & Transform,bool AddMaterials)
```

AST · строки 1031–1064

```
1033 Объявляет — FString UniquePackageName = InAssetPath;
1034 Объявляет — FString UniqueAssetName = FPackageName::GetLongPackageAssetName(InAssetPath);
1036 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
1037 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(UniquePackageName, TEXT(""), UniquePackageName, UniqueAssetName)
1039 Объявляет — UPackage* Package = CreatePackage(*UniquePackageName);
1040 Объявляет — UGeometryCollection* InGeometryCollection = static_cast<UGeometryCollection*>(NewObject<UGeometryCollection>(Package, UGeometryCollection::StaticClass(), FName(*UniqueAssetName), RF_Transactional | RF_Public | RF_Standalone));
1043 Объявляет — ULevel* PlaceInLevel = GEditor->GetEditorWorldContext().World()->GetCurrentLevel();
1044 Объявляет — AGeometryCollectionActor* NewActor = Cast<AGeometryCollectionActor>(AddActor(PlaceInLevel, AGeometryCollectionActor::StaticClass()));
1045 Вызывает check(NewActor->GetGeometryCollectionComponent())
1048 Вызывает NewActor->GetGeometryCollectionComponent()->SetRestCollection(InGeometryCollection)
1049 Если (InGeometryCollection->PhysicsMaterial == nullptr)
1051   Вызывает NewActor->GetGeometryCollectionComponent()->SetPhysMaterialOverride(GEngine->DefaultDestructiblePhysMaterial)
1055 Вызывает NewActor->SetActorLabel(UniqueAssetName)
1056 Вызывает NewActor->SetActorTransform(Transform)
1059 Вызывает FAssetRegistryModule::AssetCreated(InGeometryCollection)
1060 Вызывает InGeometryCollection->MarkPackageDirty()
1061 Вызывает Package->SetDirtyFlag(true)
1063 Возвращает NewActor
```

<a id="sym-219507"></a>

## UFractureToolGenerateAsset::AddActor

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 1066 · function

```
AActor * UFractureToolGenerateAsset::AddActor(ULevel * InLevel,UClass * Class)
```

AST · строки 1066–1100

```
1068 Вызывает check(Class)
1070 Объявляет — UWorld* World = InLevel->OwningWorld;
1071 Объявляет — ULevel* DesiredLevel = InLevel;
1074 Объявляет — AActor* Actor = NULL;
1076 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "AddActor", "Add Actor"));
1078 Объявляет — FActorSpawnParameters SpawnInfo;
1079 Записывает в SpawnInfo.OverrideLevel значение DesiredLevel
1080 Записывает в SpawnInfo.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
1081 Записывает в SpawnInfo.ObjectFlags значение RF_Transactional
1082 Объявляет — const auto Location = FVector(0);
1083 Объявляет — const auto Rotation = FTransform(FVector(0)).GetRotation().Rotator();
1084 Записывает в Actor значение World->SpawnActor(Class, &Location, &Rotation, SpawnInfo)
1086 Вызывает check(Actor)
1087 Вызывает Actor->InvalidateLightingCache()
1088 Вызывает Actor->PostEditMove(true)
1092 Объявляет — ULayersSubsystem* Layers = GEditor->GetEditorSubsystem<ULayersSubsystem>();
1093 Вызывает Layers->SetLayersVisibility(Actor->Layers, true)
1096 Вызывает Actor->MarkPackageDirty()
1097 Вызывает ULevel::LevelDirtiedEvent.Broadcast()
1099 Возвращает Actor
```

<a id="sym-219508"></a>

## UFractureToolResetAsset::UFractureToolResetAsset

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 1103 · function

```
UFractureToolResetAsset::UFractureToolResetAsset(const FObjectInitializer & ObjInit)
```

AST · строки 1103–1107

```
1103 Инициализирует — : Super(ObjInit)
1105 Записывает в ResetSettings значение NewObject<UGeometryCollectionResetSettings>(GetTransientPackage(), UGeometryCollectionResetSettings::StaticClass())
1106 Записывает в ResetSettings->OwnerTool значение this
```

<a id="sym-219509"></a>

## UFractureToolResetAsset::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 1109 · function

```
FText UFractureToolResetAsset::GetApplyText() const
```

AST · строки 1109–1112

```
1111 Возвращает FText(NSLOCTEXT("FractureToolReset", "FractureToolResetAction", "Reset"))
```

<a id="sym-219510"></a>

## UFractureToolResetAsset::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 1114 · function

```
TArray<UObject * > UFractureToolResetAsset::GetSettingsObjects() const
```

AST · строки 1114–1119

```
1116 Объявляет — TArray<UObject*> Settings;
1117 Вызывает Settings.Add(ResetSettings)
1118 Возвращает Settings
```

<a id="sym-219511"></a>

## UFractureToolResetAsset::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 1122 · function

```
FText UFractureToolResetAsset::GetDisplayText() const
```

AST · строки 1122–1125

```
1124 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolReset", "Reset"))
```

<a id="sym-219512"></a>

## UFractureToolResetAsset::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 1127 · function

```
FText UFractureToolResetAsset::GetTooltipText() const
```

AST · строки 1127–1130

```
1129 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolResetTooltip", "Reset Geometry Collections to their initial unfractured states."))
```

<a id="sym-219513"></a>

## UFractureToolResetAsset::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 1132 · function

```
FSlateIcon UFractureToolResetAsset::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.ResetAsset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1132–1135

```
1134 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.ResetAsset")
```

<a id="sym-219514"></a>

## UFractureToolResetAsset::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 1137 · function

```
void UFractureToolResetAsset::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 1137–1141

```
1139 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "ResetAsset", "Reset", "Reset selected Geometry Collections to their initial unfractured states.", EUserInterfaceActionType::ToggleButton, FInputChord())
1140 Записывает в BindingContext->ResetAsset значение UICommandInfo
```

<a id="sym-219515"></a>

## UFractureToolResetAsset::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 1143 · function

```
bool UFractureToolResetAsset::CanExecute() const
```

Возвращает результат IsGeometryCollectionSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1143–1146

```
1145 Возвращает IsGeometryCollectionSelected()
```

<a id="sym-219516"></a>

## UFractureToolResetAsset::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.cpp, строка 1148 · function

```
void UFractureToolResetAsset::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 1148–1231

```
1150 Если (!InToolkit.IsValid())
1152   Завершает вызов без значения
1155 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetCollection", "Reset Geometry Collection"));
1157 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
1158 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
1159 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
1161   Вызывает GeometryCollectionComponent->Modify()
1162   Объявляет — FGeometryCollectionEdit GeometryCollectionEdit = GeometryCollectionComponent->EditRestCollection();
1163   Если (UGeometryCollection* GeometryCollectionObject = GeometryCollectionEdit.GetRestCollection())
1165     Объявляет — TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollectionPtr = GeometryCollectionObject->GetGeometryCollection();
1166     Если (FGeometryCollection* GeometryCollection = GeometryCollectionPtr.Get())
1168       Объявляет — bool bKeepPreviousMaterials = !ResetSettings->bResetMaterials;
1169       Объявляет — TArray<TObjectPtr<UMaterialInterface>> OldMaterials;
1170       Если (bKeepPreviousMaterials)
1172         Записывает в OldMaterials значение GeometryCollectionObject->Materials
1175       Вызывает GeometryCollectionObject->Reset()
1178       Перебор — for (const FGeometryCollectionSource& Source : GeometryCollectionObject->GeometrySource)
1180         Объявляет — const UObject* SourceMesh = Source.SourceGeometryObject.TryLoad();
1181         Если (const UStaticMesh* SourceStaticMesh = Cast<UStaticMesh>(SourceMesh))
1183           Объявляет — bool bLegacyAddInternal = Source.bAddInternalMaterials;
1184           Вызывает FGeometryCollectionEngineConversion::AppendStaticMesh(SourceStaticMesh, Source.SourceMaterial, Source.LocalTransform, GeometryCollectionObject, false, bLegacyAddInternal, Source.bSplitComponents, Source.bSetInternalFromMaterialIndex)
1186         Иначе
1186           Если (const USkeletalMesh* SourceSkeletalMesh = Cast<USkeletalMesh>(SourceMesh))
1191           Иначе
1191             Если (const UGeometryCollection* SourceGeometryCollection = Cast<UGeometryCollection>(SourceMesh))
1193               Вызывает FGeometryCollectionEngineConversion::AppendGeometryCollection(SourceGeometryCollection, Source.SourceMaterial, Source.LocalTransform, GeometryCollectionObject, false)
1197       Объявляет — constexpr bool bHasInternalMaterials = false;
1198       Вызывает GeometryCollectionObject->InitializeMaterials(bHasInternalMaterials)
1201       Если (bKeepPreviousMaterials)
1203         Объявляет — int32 NewMatNum = GeometryCollectionObject->Materials.Num(), OldMatNum = OldMaterials.Num();
1204         Вызывает GeometryCollectionObject->Materials.SetNum(OldMatNum)
1205         Цикл — for (int32 MatIdx = 0; MatIdx < OldMatNum; MatIdx++)
1207           Записывает в GeometryCollectionObject->Materials[MatIdx] значение OldMaterials[MatIdx]
1211       Объявляет — const UFractureModeSettings* ModeSettings = GetDefault<UFractureModeSettings>();
1212       Вызывает ModeSettings->ApplyDefaultSettings(*GeometryCollection)
1214       Вызывает FGeometryCollectionClusteringUtility::UpdateHierarchyLevelOfChildren(GeometryCollection, -1)
1215       Вызывает AddSingleRootNodeIfRequired(GeometryCollectionObject)
1217       Вызывает GeometryCollectionObject->RebuildRenderData()
1220     Вызывает GeometryCollectionObject->MarkPackageDirty()
1223   Вызывает GeometryCollectionComponent->InitializeEmbeddedGeometry()
1225   Объявляет — FScopedColorEdit EditBoneColor = GeometryCollectionComponent->EditBoneSelection(true);
1226   Вызывает EditBoneColor.ResetBoneSelection()
1227   Вызывает EditBoneColor.ResetHighlightedBones()
1229 Вызывает InToolkit.Pin()->OnSetLevelViewValue(-1)
1230 Вызывает InToolkit.Pin()->SetOutlinerComponents(GeomCompSelection.Array())
```

<a id="sym-219517"></a>

## UFractureToolGenerateAsset::UFractureToolGenerateAsset

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 29 · function

```
UFractureToolGenerateAsset::UFractureToolGenerateAsset(const FObjectInitializer & ObjInit)
```

AST · строки 29–32

```
30 Инициализирует — : Super(ObjInit) , AssetPath(FString(TEXT("/Game")))
32 Пустое тело функции.
```

<a id="sym-219518"></a>

## UFractureToolGenerateAsset::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 35 · prototype

```
FText UFractureToolGenerateAsset::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219495)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219519"></a>

## UFractureToolGenerateAsset::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 36 · prototype

```
FText UFractureToolGenerateAsset::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219496)

<a id="sym-219520"></a>

## UFractureToolGenerateAsset::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 37 · prototype

```
FSlateIcon UFractureToolGenerateAsset::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219497)

<a id="sym-219521"></a>

## UFractureToolGenerateAsset::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 38 · prototype

```
void UFractureToolGenerateAsset::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219498)

<a id="sym-219522"></a>

## UFractureToolGenerateAsset::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 39 · prototype

```
void UFractureToolGenerateAsset::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219500)

<a id="sym-219523"></a>

## UFractureToolGenerateAsset::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 40 · prototype

```
bool UFractureToolGenerateAsset::CanExecute() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219499)

<a id="sym-219524"></a>

## UFractureToolGenerateAsset::OpenGenerateAssetDialog

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 43 · prototype

```
void UFractureToolGenerateAsset::OpenGenerateAssetDialog(TArray<AActor * > & Actors)
```

[Разбор связанной реализации](symbols-0220.md#sym-219502)

<a id="sym-219525"></a>

## UFractureToolGenerateAsset::OnGenerateAssetPathChosen

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 44 · prototype

```
void UFractureToolGenerateAsset::OnGenerateAssetPathChosen(const FCreationParameters & Params,TArray<AActor * > Actors)
```

Реализация для этой записи пока не установлена.

<a id="sym-219526"></a>

## UFractureToolGenerateAsset::ConvertActorsToGeometryCollection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 45 · prototype

```
AGeometryCollectionActor * UFractureToolGenerateAsset::ConvertActorsToGeometryCollection(const FCreationParameters & Params,bool bAddInternalMaterials,TArray<AActor * > & Actors)
```

[Разбор связанной реализации](symbols-0220.md#sym-219505)

<a id="sym-219527"></a>

## UFractureToolGenerateAsset::CreateNewGeometryActor

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 46 · prototype

```
class:AGeometryCollectionActor * UFractureToolGenerateAsset::CreateNewGeometryActor(const FString & Name,const FTransform & Transform,bool AddMaterials)
```

[Разбор связанной реализации](symbols-0220.md#sym-219506)

<a id="sym-219528"></a>

## UFractureToolGenerateAsset::AddActor

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 47 · prototype

```
AActor * UFractureToolGenerateAsset::AddActor(ULevel * InLevel,UClass * Class)
```

[Разбор связанной реализации](symbols-0220.md#sym-219507)

<a id="sym-219529"></a>

## UFractureToolGenerateAsset::GetDefaultAssetPath

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 49 · prototype

```
FString UFractureToolGenerateAsset::GetDefaultAssetPath(const TArray<AActor * > & Actors) const
```

[Разбор связанной реализации](symbols-0220.md#sym-219501)

<a id="sym-219530"></a>

## UGeometryCollectionResetSettings::UGeometryCollectionResetSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 76 · function

```
UGeometryCollectionResetSettings::UGeometryCollectionResetSettings(const FObjectInitializer & ObjInit)
```

AST · строки 76–78

```
77 Инициализирует — : Super(ObjInit)
78 Пустое тело функции.
```

<a id="sym-219531"></a>

## UFractureToolResetAsset::UFractureToolResetAsset

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 92 · prototype

```
UFractureToolResetAsset::UFractureToolResetAsset(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219508)

<a id="sym-219532"></a>

## UFractureToolResetAsset::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 95 · prototype

```
FText UFractureToolResetAsset::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219511)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219533"></a>

## UFractureToolResetAsset::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 96 · prototype

```
FText UFractureToolResetAsset::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219512)

<a id="sym-219534"></a>

## UFractureToolResetAsset::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 97 · prototype

```
FSlateIcon UFractureToolResetAsset::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219513)

<a id="sym-219535"></a>

## UFractureToolResetAsset::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 98 · prototype

```
void UFractureToolResetAsset::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219514)

<a id="sym-219536"></a>

## UFractureToolResetAsset::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 99 · prototype

```
void UFractureToolResetAsset::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219516)

<a id="sym-219537"></a>

## UFractureToolResetAsset::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 100 · prototype

```
bool UFractureToolResetAsset::CanExecute() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219515)

<a id="sym-219538"></a>

## UFractureToolResetAsset::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 103 · prototype

```
FText UFractureToolResetAsset::GetApplyText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219509)

Комментарий исходника

```
UFractureModalTool Interface
```

<a id="sym-219539"></a>

## UFractureToolResetAsset::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolGenerators.h, строка 104 · prototype

```
TArray<UObject * > UFractureToolResetAsset::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219510)

<a id="sym-219540"></a>

## UFractureMaterialsSettings::AddMaterialSlot

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.cpp, строка 18 · function

```
void UFractureMaterialsSettings::AddMaterialSlot()
```

AST · строки 18–22

```
20 Объявляет — UFractureToolMaterials* MaterialsTool = Cast<UFractureToolMaterials>(OwnerTool.Get());
21 Вызывает MaterialsTool->AddMaterialSlot()
```

<a id="sym-219541"></a>

## UFractureMaterialsSettings::RemoveMaterialSlot

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.cpp, строка 24 · function

```
void UFractureMaterialsSettings::RemoveMaterialSlot()
```

AST · строки 24–28

```
26 Объявляет — UFractureToolMaterials* MaterialsTool = Cast<UFractureToolMaterials>(OwnerTool.Get());
27 Вызывает MaterialsTool->RemoveMaterialSlot()
```

<a id="sym-219542"></a>

## UFractureMaterialsSettings::UseAssetMaterialsOnComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.cpp, строка 30 · function

```
void UFractureMaterialsSettings::UseAssetMaterialsOnComponents()
```

AST · строки 30–34

```
32 Объявляет — UFractureToolMaterials* MaterialsTool = Cast<UFractureToolMaterials>(OwnerTool.Get());
33 Вызывает MaterialsTool->ClearMaterialOverridesOnComponents(bOnlySelectedComponents)
```

<a id="sym-219543"></a>

## UFractureToolMaterials::ClearMaterialOverridesOnComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.cpp, строка 36 · function

```
void UFractureToolMaterials::ClearMaterialOverridesOnComponents(bool bOnlySelectedComponents)
```

AST · строки 36–69

```
38 Если (!ActiveSelectedComponent.IsValid())
40   Завершает вызов без значения
44 Если (!bOnlySelectedComponents)
46   Цикл — for (FThreadSafeObjectIterator Iter(UGeometryCollectionComponent::StaticClass()); Iter; ++Iter)
48     Объявляет — UGeometryCollectionComponent* GCComponent = Cast<UGeometryCollectionComponent>(*Iter);
49     Если (GCComponent->GetRestCollection() == ActiveSelectedComponent->GetRestCollection())
51       Вызывает GCComponent->EmptyOverrideMaterials()
52       Вызывает GCComponent->MarkRenderStateDirty()
56 Иначе
58   Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
59   Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
60   Перебор — for (UGeometryCollectionComponent* Component : GeomCompSelection)
62     Если (Component->GetRestCollection() == ActiveSelectedComponent->GetRestCollection())
64       Вызывает Component->EmptyOverrideMaterials()
65       Вызывает Component->MarkRenderStateDirty()
```

<a id="sym-219544"></a>

## UFractureToolMaterials::RemoveMaterialSlot

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.cpp, строка 71 · function

```
void UFractureToolMaterials::RemoveMaterialSlot()
```

AST · строки 71–86

```
73 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
74 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
75 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveMaterialSlot", "Remove Material from Geometry Collection(s)"), !GeomCompSelection.IsEmpty());
76 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
78   Объявляет — FGeometryCollectionEdit Edit(GeometryCollectionComponent, GeometryCollection::EEditUpdate::Rest);
79   Объявляет — UGeometryCollection* Collection = Edit.GetRestCollection();
80   Если (Collection->RemoveLastMaterialSlot())
82     Вызывает Collection->RebuildRenderData()
85 Вызывает UpdateActiveMaterialsInfo()
```

<a id="sym-219545"></a>

## UFractureToolMaterials::AddMaterialSlot

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.cpp, строка 88 · function

```
void UFractureToolMaterials::AddMaterialSlot()
```

AST · строки 88–103

```
90 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
91 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
92 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddMaterialSlot", "Add Material to Geometry Collection(s)"), !GeomCompSelection.IsEmpty());
93 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
95   Объявляет — FGeometryCollectionEdit Edit(GeometryCollectionComponent, GeometryCollection::EEditUpdate::Rest);
96   Объявляет — UGeometryCollection* Collection = Edit.GetRestCollection();
98   Объявляет — int32 NewSlotIdx = Collection->AddNewMaterialSlot();
100   Вызывает Collection->RebuildRenderData()
102 Вызывает UpdateActiveMaterialsInfo()
```

<a id="sym-219546"></a>

## UFractureToolMaterials::UFractureToolMaterials

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.cpp, строка 105 · function

```
UFractureToolMaterials::UFractureToolMaterials(const FObjectInitializer & ObjInit)
```

AST · строки 105–110

```
106 Инициализирует — : Super(ObjInit)
108 Записывает в MaterialsSettings значение NewObject<UFractureMaterialsSettings>(GetTransientPackage(), UFractureMaterialsSettings::StaticClass())
109 Записывает в MaterialsSettings->OwnerTool значение this
```

<a id="sym-219547"></a>

## UFractureToolMaterials::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.cpp, строка 112 · function

```
bool UFractureToolMaterials::CanExecute() const
```

AST · строки 112–120

```
114 Если (!IsGeometryCollectionSelected())
116   Возвращает false
119 Возвращает true
```

<a id="sym-219548"></a>

## UFractureToolMaterials::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.cpp, строка 122 · function

```
FText UFractureToolMaterials::GetDisplayText() const
```

AST · строки 122–125

```
124 Возвращает FText(LOCTEXT("FractureToolMaterials", "Edit geometry collection materials and default material assignments for new faces"))
```

<a id="sym-219549"></a>

## UFractureToolMaterials::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.cpp, строка 127 · function

```
FText UFractureToolMaterials::GetTooltipText() const
```

AST · строки 127–130

```
129 Возвращает FText(LOCTEXT("FractureToolMaterialsTooltip", "Allows direct editing of materials on a geometry collection, as well as editing of the default handling."))
```

<a id="sym-219550"></a>

## UFractureToolMaterials::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.cpp, строка 132 · function

```
FSlateIcon UFractureToolMaterials::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.Material". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.Material")
```

<a id="sym-219551"></a>

## UFractureToolMaterials::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.cpp, строка 137 · function

```
void UFractureToolMaterials::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 137–141

```
139 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "Material", "Material", "Update geometry materials, especially for new internal faces resulting from fracture.", EUserInterfaceActionType::ToggleButton, FInputChord())
140 Записывает в BindingContext->Materials значение UICommandInfo
```

<a id="sym-219552"></a>

## UFractureToolMaterials::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.cpp, строка 143 · function

```
TArray<UObject * > UFractureToolMaterials::GetSettingsObjects() const
```

AST · строки 143–148

```
145 Объявляет — TArray<UObject*> Settings;
146 Вызывает Settings.Add(MaterialsSettings)
147 Возвращает Settings
```

<a id="sym-219553"></a>

## UFractureToolMaterials::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.cpp, строка 150 · function

```
void UFractureToolMaterials::FractureContextChanged()
```

AST · строки 150–152

```
151 Пустое тело функции.
```

<a id="sym-219554"></a>

## UFractureToolMaterials::SelectedBonesChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.cpp, строка 154 · function

```
void UFractureToolMaterials::SelectedBonesChanged()
```

Передаёт управление UpdateActiveMaterialsInfo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает UpdateActiveMaterialsInfo()
```

<a id="sym-219555"></a>

## UFractureToolMaterials::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.cpp, строка 159 · function

```
void UFractureToolMaterials::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 159–161

```
160 Пустое тело функции.
```

<a id="sym-219556"></a>

## UFractureToolMaterials::PostEditChangeChainProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.cpp, строка 163 · function

```
void UFractureToolMaterials::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 163–176

```
165 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
166 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_STRING_CHECKED(UFractureMaterialsSettings, Materials))
168   Если (ActiveSelectedComponent.IsValid())
170     Объявляет — FGeometryCollectionEdit GCEdit = ActiveSelectedComponent->EditRestCollection(GeometryCollection::EEditUpdate::Rest);
171     Записывает в GCEdit.GetRestCollection()->Materials значение MaterialsSettings->Materials
172     Вызывает GCEdit.GetRestCollection()->RebuildRenderData()
173     Вызывает UpdateActiveMaterialsInfo()
```

<a id="sym-219557"></a>

## UFractureToolMaterials::GetFractureToolContexts

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.cpp, строка 178 · function

```
TArray<FFractureToolContext> UFractureToolMaterials::GetFractureToolContexts() const
```

AST · строки 178–195

```
180 Объявляет — TArray<FFractureToolContext> Contexts;
183 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
184 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
186 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
188   Объявляет — FFractureToolContext FullSelection(GeometryCollectionComponent);
189   Вызывает FullSelection.ConvertSelectionToRigidNodes()
190   Вызывает Contexts.Add(FullSelection)
194 Возвращает Contexts
```

<a id="sym-219558"></a>

## UFractureToolMaterials::UpdateActiveMaterialsInfo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.cpp, строка 198 · function

```
void UFractureToolMaterials::UpdateActiveMaterialsInfo()
```

AST · строки 198–238

```
201 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
202 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection, true)
203 Объявляет — const UGeometryCollection* RestCollection = nullptr;
204 Объявляет — UGeometryCollectionComponent* FoundComponent = nullptr;
205 Перебор — for (UGeometryCollectionComponent* Component : GeomCompSelection)
207   Записывает в FoundComponent значение Component
208   Записывает в RestCollection значение Component->GetRestCollection()
209   Если (RestCollection)
211     Выходит из ближайшего цикла или switch — break;
214 Объявляет — bool bHaveTargetCollectionUpdate = false;
215 Если (RestCollection)
217   Записывает в ActiveSelectedComponent значение FoundComponent
218   Записывает в bHaveTargetCollectionUpdate значение true
219   Объявляет — int32 NumMaterials = RestCollection->Materials.Num();
220   Записывает в MaterialsSettings->Materials значение RestCollection->Materials
221   Вызывает RestCollection->GetName(MaterialsSettings->EditingCollection)
223 Иначе
225   Записывает в bHaveTargetCollectionUpdate значение false
226   Записывает в MaterialsSettings->EditingCollection значение LOCTEXT("NoActiveGeometryCollection", "None").ToString()
227   Вызывает MaterialsSettings->Materials.Empty()
228   Записывает в ActiveSelectedComponent значение nullptr
230 Если (MaterialsSettings->bHaveTargetCollection != bHaveTargetCollectionUpdate)
232   Записывает в MaterialsSettings->bHaveTargetCollection значение bHaveTargetCollectionUpdate
233   Вызывает NotifyOfPropertyChangeByTool(MaterialsSettings)
237 Вызывает MaterialsSettings->UpdateActiveMaterialNames(GetSelectedComponentMaterialNames(false, false))
```

<a id="sym-219559"></a>

## UFractureToolMaterials::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.cpp, строка 241 · function

```
int32 UFractureToolMaterials::ExecuteFracture(const FFractureToolContext & FractureContext)
```

AST · строки 241–275

```
243 Если (FractureContext.IsValid())
245   Объявляет — FGeometryCollection& Collection = *FractureContext.GetGeometryCollection();
250   Объявляет — int32 MatID = MaterialsSettings->GetAssignMaterialID();
251   Если (MatID == INDEX_NONE || MatID >= FractureContext.GetGeometryCollectionComponent()->GetNumMaterials())
253     Возвращает INDEX_NONE
257   Объявляет — FFractureEngineMaterials::ETargetFaces TargetFaces = (MaterialsSettings->ToFaces == EMaterialAssignmentTargets::AllFaces) ? FFractureEngineMaterials::ETargetFaces::AllFaces : (MaterialsSettings->ToFaces == EMaterialAssignmentTargets::OnlyInternalFaces) ? FFractureEngineMaterials::ETargetFaces::InternalFaces : FFractureEngineMaterials::ETargetFaces::ExternalFaces;
262   Если (MaterialsSettings->bOnlySelectedBones)
264     Вызывает FFractureEngineMaterials::SetMaterial(Collection, FractureContext.GetSelection(), TargetFaces, MatID)
266   Иначе
268     Вызывает FFractureEngineMaterials::SetMaterialOnAllGeometry(Collection, TargetFaces, MatID)
271   Вызывает Collection.ReindexMaterials()
274 Возвращает INDEX_NONE
```

<a id="sym-219560"></a>

## UFractureMaterialsSettings::UFractureMaterialsSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 28 · function

```
UFractureMaterialsSettings::UFractureMaterialsSettings(const FObjectInitializer & ObjInit)
```

AST · строки 28–30

```
29 Инициализирует — : Super(ObjInit)
30 Пустое тело функции.
```

<a id="sym-219561"></a>

## UFractureMaterialsSettings::AddMaterialSlot

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 43 · prototype

```
void UFractureMaterialsSettings::AddMaterialSlot()
```

[Разбор связанной реализации](symbols-0220.md#sym-219540)

Комментарий исходника

```
Add a new material slot to the selected geometry collections
```

<a id="sym-219562"></a>

## UFractureMaterialsSettings::RemoveMaterialSlot

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 47 · prototype

```
void UFractureMaterialsSettings::RemoveMaterialSlot()
```

[Разбор связанной реализации](symbols-0220.md#sym-219541)

Комментарий исходника

```
Remove the last material slot from the selected Geometry Collections. (Will not remove the final material.)
```

<a id="sym-219563"></a>

## UFractureMaterialsSettings::UseAssetMaterialsOnComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 51 · prototype

```
void UFractureMaterialsSettings::UseAssetMaterialsOnComponents()
```

[Разбор связанной реализации](symbols-0220.md#sym-219542)

Комментарий исходника

```
Clear material overrides on components using this asset, so the asset materials are used
```

<a id="sym-219564"></a>

## UFractureMaterialsSettings::GetMaterialNamesFunc

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 70 · function

```
const TArray<FString> & UFractureMaterialsSettings::GetMaterialNamesFunc()
```

Границы Ctags · строки 70–70

```
70 Возвращает AssignMaterialNamesList
```

<a id="sym-219565"></a>

## UFractureMaterialsSettings::UpdateActiveMaterialNames

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 72 · function

```
void UFractureMaterialsSettings::UpdateActiveMaterialNames(TArray<FString> InMaterialNamesList)
```

AST · строки 72–79

```
74 Записывает в AssignMaterialNamesList значение InMaterialNamesList
75 Если (!AssignMaterialNamesList.Contains(AssignMaterial))
77   Записывает в AssignMaterial значение AssignMaterialNamesList.IsEmpty() ? FString() : AssignMaterialNamesList[0]
```

<a id="sym-219566"></a>

## UFractureMaterialsSettings::GetAssignMaterialID

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 81 · function

```
int32 UFractureMaterialsSettings::GetAssignMaterialID()
```

Возвращает результат AssignMaterialNamesList.Find с аргументами AssignMaterial. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает AssignMaterialNamesList.Find(AssignMaterial)
```

<a id="sym-219567"></a>

## UFractureToolMaterials::UFractureToolMaterials

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 103 · prototype

```
UFractureToolMaterials::UFractureToolMaterials(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219546)

<a id="sym-219568"></a>

## UFractureToolMaterials::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 110 · prototype

```
FText UFractureToolMaterials::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219548)

Комментарий исходника

```
This is the Text that will appear on the tool button to execute the tool *
```

<a id="sym-219569"></a>

## UFractureToolMaterials::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 111 · prototype

```
FText UFractureToolMaterials::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219549)

<a id="sym-219570"></a>

## UFractureToolMaterials::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 113 · function

```
FText UFractureToolMaterials::GetApplyText() const
```

AST · строки 113–113

```
113 Возвращает FText(NSLOCTEXT("FractureToolMaterials", "ExecuteMaterials", "Assign Materials"))
```

<a id="sym-219571"></a>

## UFractureToolMaterials::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 114 · prototype

```
FSlateIcon UFractureToolMaterials::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219550)

<a id="sym-219572"></a>

## UFractureToolMaterials::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 115 · prototype

```
void UFractureToolMaterials::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219551)

<a id="sym-219573"></a>

## UFractureToolMaterials::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 116 · prototype

```
TArray<UObject * > UFractureToolMaterials::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219552)

<a id="sym-219574"></a>

## UFractureToolMaterials::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 117 · prototype

```
void UFractureToolMaterials::FractureContextChanged()
```

[Разбор связанной реализации](symbols-0220.md#sym-219553)

<a id="sym-219575"></a>

## UFractureToolMaterials::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 118 · prototype

```
void UFractureToolMaterials::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0220.md#sym-219555)

<a id="sym-219576"></a>

## UFractureToolMaterials::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 120 · prototype

```
int32 UFractureToolMaterials::ExecuteFracture(const FFractureToolContext & FractureContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219559)

Комментарий исходника

```
Executes function that generates new geometry. Returns the first new geometry index.
```

<a id="sym-219577"></a>

## UFractureToolMaterials::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 121 · prototype

```
bool UFractureToolMaterials::CanExecute() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219547)

<a id="sym-219578"></a>

## UFractureToolMaterials::ExecuteUpdatesShape

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 122 · function

```
bool UFractureToolMaterials::ExecuteUpdatesShape() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 122–125

```
124 Возвращает false
```

<a id="sym-219579"></a>

## UFractureToolMaterials::PostEditChangeChainProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 126 · prototype

```
void UFractureToolMaterials::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0220.md#sym-219556)

<a id="sym-219580"></a>

## UFractureToolMaterials::SelectedBonesChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 128 · prototype

```
void UFractureToolMaterials::SelectedBonesChanged()
```

[Разбор связанной реализации](symbols-0220.md#sym-219554)

<a id="sym-219581"></a>

## UFractureToolMaterials::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 131 · function

```
void UFractureToolMaterials::Setup(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 131–135

```
133 Вызывает Super::Setup(InToolkit)
134 Вызывает UpdateActiveMaterialsInfo()
```

<a id="sym-219582"></a>

## UFractureToolMaterials::Shutdown

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 137 · function

```
void UFractureToolMaterials::Shutdown()
```

AST · строки 137–141

```
139 Вызывает Super::Shutdown()
140 Записывает в ActiveSelectedComponent значение nullptr
```

<a id="sym-219583"></a>

## UFractureToolMaterials::UpdateActiveMaterialsInfo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 143 · prototype

```
void UFractureToolMaterials::UpdateActiveMaterialsInfo()
```

[Разбор связанной реализации](symbols-0220.md#sym-219558)

<a id="sym-219584"></a>

## UFractureToolMaterials::GetFractureToolContexts

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 145 · prototype

```
TArray<FFractureToolContext> UFractureToolMaterials::GetFractureToolContexts() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219557)

<a id="sym-219585"></a>

## UFractureToolMaterials::RemoveMaterialSlot

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 147 · prototype

```
void UFractureToolMaterials::RemoveMaterialSlot()
```

[Разбор связанной реализации](symbols-0220.md#sym-219544)

<a id="sym-219586"></a>

## UFractureToolMaterials::AddMaterialSlot

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 148 · prototype

```
void UFractureToolMaterials::AddMaterialSlot()
```

[Разбор связанной реализации](symbols-0220.md#sym-219545)

<a id="sym-219587"></a>

## UFractureToolMaterials::ClearMaterialOverridesOnComponents

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMaterials.h, строка 149 · prototype

```
void UFractureToolMaterials::ClearMaterialOverridesOnComponents(bool bOnlySelected=false)
```

[Разбор связанной реализации](symbols-0220.md#sym-219543)

<a id="sym-219588"></a>

## UFractureToolMeshCut::UFractureToolMeshCut

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.cpp, строка 26 · function

```
UFractureToolMeshCut::UFractureToolMeshCut(const FObjectInitializer & ObjInit)
```

AST · строки 26–31

```
27 Инициализирует — : Super(ObjInit)
29 Записывает в MeshCutSettings значение NewObject<UFractureMeshCutSettings>(GetTransientPackage(), UFractureMeshCutSettings::StaticClass())
30 Записывает в MeshCutSettings->OwnerTool значение this
```

<a id="sym-219589"></a>

## UFractureToolMeshCut::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.cpp, строка 33 · function

```
FText UFractureToolMeshCut::GetDisplayText() const
```

AST · строки 33–36

```
35 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolMeshCut", "Mesh Cut Fracture"))
```

<a id="sym-219590"></a>

## UFractureToolMeshCut::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.cpp, строка 38 · function

```
FText UFractureToolMeshCut::GetTooltipText() const
```

AST · строки 38–41

```
40 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolMeshCutTooltip", "Mesh fracture can be used to make cuts along a mesh in your Geometry Collection. Click the Fracture Button to commit the fracture to the geometry collection."))
```

<a id="sym-219591"></a>

## UFractureToolMeshCut::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.cpp, строка 43 · function

```
FSlateIcon UFractureToolMeshCut::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.Mesh")
```

<a id="sym-219592"></a>

## UFractureToolMeshCut::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.cpp, строка 48 · function

```
void UFractureToolMeshCut::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 48–52

```
50 Вызывает UI_COMMAND_EXT( BindingContext, UICommandInfo, "Mesh", "Mesh", "Fracture using the shape of a chosen static mesh.", EUserInterfaceActionType::ToggleButton, FInputChord() )
51 Записывает в BindingContext->Mesh значение UICommandInfo
```

<a id="sym-219593"></a>

## UFractureToolMeshCut::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.cpp, строка 54 · function

```
TArray<UObject * > UFractureToolMeshCut::GetSettingsObjects() const
```

AST · строки 54–61

```
56 Объявляет — TArray<UObject*> Settings;
57 Вызывает Settings.Add(MeshCutSettings)
58 Вызывает Settings.Add(CutterSettings)
59 Вызывает Settings.Add(CollisionSettings)
60 Возвращает Settings
```

<a id="sym-219594"></a>

## UFractureToolMeshCut::IsCuttingActorValid

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.cpp, строка 63 · function

```
bool UFractureToolMeshCut::IsCuttingActorValid()
```

AST · строки 63–86

```
65 Объявляет — const UFractureMeshCutSettings* LocalCutSettings = MeshCutSettings;
66 Объявляет — AStaticMeshActor* CuttingActor = LocalCutSettings->CuttingActor.Get();
67 Если (CuttingActor == nullptr)
69   Возвращает false
71 Объявляет — const UStaticMeshComponent* Component = CuttingActor->GetStaticMeshComponent();
72 Если (Component == nullptr)
74   Возвращает false
76 Объявляет — const UStaticMesh* Mesh = Component->GetStaticMesh();
77 Если (Mesh == nullptr)
79   Возвращает false
81 Если (Mesh->GetNumLODs() < 1)
83   Возвращает false
85 Возвращает true
```

<a id="sym-219595"></a>

## UFractureToolMeshCut::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.cpp, строка 88 · function

```
void UFractureToolMeshCut::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 88–120

```
90 Если (CutterSettings->bDrawDiagram && IsCuttingActorValid())
92   Объявляет — FBox Box = MeshCutSettings->CuttingActor.Get()->GetStaticMeshComponent()->GetStaticMesh()->GetBoundingBox();
94   Вызывает EnumerateVisualizationMapping(TransformsMappings, RenderMeshTransforms.Num(), [&](int32 Idx, FVector ExplodedVector) { const FTransform& Transform = RenderMeshTransforms[Idx]; FVector B000 = ExplodedVector + Transform.TransformPosition(Box.Min); FVector B111 = ExplodedVector + Transform.TransformPosition(Box.Max); FVector B011 = ExplodedVector + Transform.TransformPosition(FVector(Box.Min.X, Box.Max.Y, Box.Max.Z)); FVector B101 = ExplodedVector + Transform.TransformPosition(FVector(Box.Max.X, Box.Min.Y, Box.Max.Z)); FVector B110 = ExplodedVector + Transform.TransformPosition(FVector(Box.Max.X, Box.Max.Y, Box.Min.Z)); FVector B001 = ExplodedVector + Transform.TransformPosition(FVector(Box.Min.X, Box.Min.Y, Box.Max.Z)); FVector B010 = ExplodedVector + Transform.TransformPosition(FVector(Box.Min.X, Box.Max.Y, Box.Min.Z)); FVector B100 = ExplodedVector + Transform.TransformPosition(FVector(Box.Max.X, Box.Min.Y, Box.Min.Z)); PDI->DrawLine(B000, B100, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B000, B010, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B000, B001, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B111, B011, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B111, B101, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B111, B110, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B001, B101, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B001, B011, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B110, B100, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B110, B010, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B100, B101, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B010, B011, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); })
```

<a id="sym-219596"></a>

## UFractureToolMeshCut::Render::__anonfae380770102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.cpp, строка 95 · function

```
UFractureToolMeshCut::Render::__anonfae380770102(int32 Idx, FVector ExplodedVector)
```

Лямбда AST · строки 95–118

```
94 Захват лямбды — [&]
96 Объявляет — const FTransform& Transform = RenderMeshTransforms[Idx];
97 Объявляет — FVector B000 = ExplodedVector + Transform.TransformPosition(Box.Min);
98 Объявляет — FVector B111 = ExplodedVector + Transform.TransformPosition(Box.Max);
99 Объявляет — FVector B011 = ExplodedVector + Transform.TransformPosition(FVector(Box.Min.X, Box.Max.Y, Box.Max.Z));
100 Объявляет — FVector B101 = ExplodedVector + Transform.TransformPosition(FVector(Box.Max.X, Box.Min.Y, Box.Max.Z));
101 Объявляет — FVector B110 = ExplodedVector + Transform.TransformPosition(FVector(Box.Max.X, Box.Max.Y, Box.Min.Z));
102 Объявляет — FVector B001 = ExplodedVector + Transform.TransformPosition(FVector(Box.Min.X, Box.Min.Y, Box.Max.Z));
103 Объявляет — FVector B010 = ExplodedVector + Transform.TransformPosition(FVector(Box.Min.X, Box.Max.Y, Box.Min.Z));
104 Объявляет — FVector B100 = ExplodedVector + Transform.TransformPosition(FVector(Box.Max.X, Box.Min.Y, Box.Min.Z));
106 Вызывает PDI->DrawLine(B000, B100, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
107 Вызывает PDI->DrawLine(B000, B010, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
108 Вызывает PDI->DrawLine(B000, B001, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
109 Вызывает PDI->DrawLine(B111, B011, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
110 Вызывает PDI->DrawLine(B111, B101, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
111 Вызывает PDI->DrawLine(B111, B110, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
112 Вызывает PDI->DrawLine(B001, B101, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
113 Вызывает PDI->DrawLine(B001, B011, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
114 Вызывает PDI->DrawLine(B110, B100, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
115 Вызывает PDI->DrawLine(B110, B010, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
116 Вызывает PDI->DrawLine(B100, B101, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
117 Вызывает PDI->DrawLine(B010, B011, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
```

<a id="sym-219597"></a>

## UFractureToolMeshCut::GenerateMeshTransforms

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.cpp, строка 122 · function

```
void UFractureToolMeshCut::GenerateMeshTransforms(const FFractureToolContext & Context,TArray<FTransform> & MeshTransforms)
```

AST · строки 122–181

```
124 Объявляет — FRandomStream RandStream(Context.GetSeed());
126 Объявляет — FBox Bounds = Context.GetWorldBounds();
127 Объявляет — const FVector Extent(Bounds.Max - Bounds.Min);
129 Объявляет — TArray<FVector> Positions;
130 Если (MeshCutSettings->CutDistribution == EMeshCutDistribution::UniformRandom)
132   Вызывает Positions.Reserve(MeshCutSettings->NumberToScatter)
133   Цикл — for (int32 Idx = 0; Idx < MeshCutSettings->NumberToScatter; ++Idx)
135     Вызывает Positions.Emplace(Bounds.Min + FVector(RandStream.FRand(), RandStream.FRand(), RandStream.FRand()) * Extent)
138 Иначе
138   Если (MeshCutSettings->CutDistribution == EMeshCutDistribution::Grid)
140     Вызывает Positions.Reserve(MeshCutSettings->GridX * MeshCutSettings->GridY * MeshCutSettings->GridZ)
141     Объявляет — auto ToFrac = [](int32 Val, int32 NumVals) -> FVector::FReal { return (FVector::FReal(Val) + FVector::FReal(.5)) / FVector::FReal(NumVals); };
145     Цикл — for (int32 X = 0; X < MeshCutSettings->GridX; ++X)
147       Объявляет — FVector::FReal XFrac = ToFrac(X, MeshCutSettings->GridX);
148       Цикл — for (int32 Y = 0; Y < MeshCutSettings->GridY; ++Y)
150         Объявляет — FVector::FReal YFrac = ToFrac(Y, MeshCutSettings->GridY);
151         Цикл — for (int32 Z = 0; Z < MeshCutSettings->GridZ; ++Z)
153           Объявляет — FVector::FReal ZFrac = ToFrac(Z, MeshCutSettings->GridZ);
154           Вызывает Positions.Emplace(Bounds.Min + FVector(XFrac, YFrac, ZFrac) * Extent)
159     Перебор — for (FVector& Position : Positions)
161       Обновляет Position операцией += с (RandStream.VRand() * RandStream.FRand() * MeshCutSettings->Variability)
165 Вызывает MeshTransforms.Reserve(MeshTransforms.Num() + Positions.Num())
166 Перебор — for (const FVector& Position : Positions)
168   Объявляет — FVector::FReal Scale = RandStream.FRandRange(MeshCutSettings->MinScaleFactor, MeshCutSettings->MaxScaleFactor);
169   Объявляет — FVector ScaleVec(Scale, Scale, Scale);
170   Объявляет — FRotator Orientation = FRotator::ZeroRotator;
171   Если (MeshCutSettings->bRandomOrientation)
173     Записывает в Orientation значение FRotator( RandStream.FRandRange(-MeshCutSettings->PitchRange, MeshCutSettings->PitchRange), RandStream.FRandRange(-MeshCutSettings->YawRange, MeshCutSettings->YawRange), RandStream.FRandRange(-MeshCutSettings->RollRange, MeshCutSettings->RollRange) )
179   Вызывает MeshTransforms.Emplace(FTransform(Orientation, Position, ScaleVec))
```

<a id="sym-219598"></a>

## UFractureToolMeshCut::GenerateMeshTransforms::__anonfae380770202

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.cpp, строка 142 · function

```
FVector::FReal UFractureToolMeshCut::GenerateMeshTransforms::__anonfae380770202(int32 Val, int32 NumVals)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — []
143 Возвращает (FVector::FReal(Val) + FVector::FReal(.5)) / FVector::FReal(NumVals)
```

<a id="sym-219599"></a>

## UFractureToolMeshCut::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.cpp, строка 183 · function

```
void UFractureToolMeshCut::FractureContextChanged()
```

AST · строки 183–205

```
185 Вызывает SetMandateGroupFracture(MeshCutSettings->CutDistribution == EMeshCutDistribution::SingleCut)
187 Вызывает UpdateDefaultRandomSeed()
188 Объявляет — TArray<FFractureToolContext> FractureContexts = GetFractureToolContexts();
190 Вызывает ClearVisualizations()
192 Перебор — for (FFractureToolContext& FractureContext : FractureContexts)
194   Объявляет — FBox Bounds = FractureContext.GetWorldBounds();
195   Если (!Bounds.IsValid)
197     Переходит к следующей итерации — continue;
199   Объявляет — int32 CollectionIdx = VisualizedCollections.Add(FractureContext.GetGeometryCollectionComponent());
200   Объявляет — int32 BoneIdx = FractureContext.GetSelection().Num() == 1 ? FractureContext.GetSelection()[0] : INDEX_NONE;
201   Вызывает TransformsMappings.AddMapping(CollectionIdx, BoneIdx, RenderMeshTransforms.Num())
203   Вызывает GenerateMeshTransforms(FractureContext, RenderMeshTransforms)
```

<a id="sym-219600"></a>

## FMeshFractureOp::FMeshFractureOp

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.cpp, строка 210 · function

```
FMeshFractureOp::FMeshFractureOp(const FGeometryCollection & SourceCollection)
```

AST · строки 210–211

```
210 Инициализирует — : FGeometryCollectionFractureOperator(SourceCollection)
211 Пустое тело функции.
```

<a id="sym-219601"></a>

## FMeshFractureOp::~FMeshFractureOp

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.cpp, строка 213 · prototype

```
FMeshFractureOp::~FMeshFractureOp()
```

Явное объявление · строки 213–213

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-219602"></a>

## FMeshFractureOp::CalculateResult

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.cpp, строка 226 · function

```
void FMeshFractureOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 226–304

```
229 Объявляет — FInternalSurfaceMaterials InternalSurfaceMaterials;
231 Записывает в ResultGeometryIndex значение -1
232 Объявляет — const float ProgressFrac = 1.0 / MeshTransforms.Num();
234 Объявляет — int32 OriginalNumTransforms = CollectionCopy->NumElements(FGeometryCollection::TransformGroup);
236 Объявляет — TArray<int32> BonesToCut = Selection;
237 Перебор — for (const FTransform& ScatterTransform : MeshTransforms)
239   Если (Progress && Progress->Cancelled())
241     Завершает вызов без значения
244   Объявляет — FProgressCancel::FProgressScope ProgressScope(Progress, ProgressFrac);
245   Объявляет — constexpr bool bSetDefaultInternalMaterialsFromCollection = true;
246   Объявляет — int32 Index = CutWithMesh(CuttingMesh, ScatterTransform, InternalSurfaceMaterials, *CollectionCopy, BonesToCut, PointSpacing, Transform, bSetDefaultInternalMaterialsFromCollection, Progress, FIslandSplitSettings(bSplitIslands, CloseVertexDistance, VertexToSurfaceBridgeDistance));
247   Если (Progress && Progress->Cancelled())
249     Завершает вызов без значения
252   Объявляет — int32 NewLen = Algo::RemoveIf(BonesToCut, [&](int32 Bone) { return !CollectionCopy->IsVisible(Bone); // remove already-fractured pieces from the to-cut list });
256   Вызывает BonesToCut.SetNum(NewLen)
257   Если (ResultGeometryIndex == -1)
259     Записывает в ResultGeometryIndex значение Index
261   Если (Index > -1)
263     Объявляет — int32 TransformIdx = CollectionCopy->TransformIndex[Index];
265     Цикл — for (int32 NewBoneIdx = TransformIdx; NewBoneIdx < CollectionCopy->NumElements(FGeometryCollection::TransformGroup); NewBoneIdx++)
267       Вызывает BonesToCut.Add(NewBoneIdx)
272 Если (ResultGeometryIndex > -1)
274   Объявляет — TArray<int32> ToRemove;
275   Цикл — for (int32 NewIdx = OriginalNumTransforms; NewIdx < CollectionCopy->NumElements(FGeometryCollection::TransformGroup); ++NewIdx)
277     Если (CollectionCopy->IsRigid(NewIdx))
279       Объявляет — int32 ParentIdx = CollectionCopy->Parent[NewIdx];
280       Если (ParentIdx >= OriginalNumTransforms)
282         Тело цикла — do
284           Записывает в ParentIdx значение CollectionCopy->Parent[ParentIdx]
282         Условие продолжения — (CollectionCopy->Parent[ParentIdx] >= OriginalNumTransforms)
286         Вызывает CollectionCopy->ParentTransforms(ParentIdx, NewIdx)
289     Иначе
291       Вызывает ToRemove.Add(NewIdx)
294   Объявляет — FManagedArrayCollection::FProcessingParameters ProcessingParams;
295   Записывает в ProcessingParams.bDoValidation значение false
296   Вызывает CollectionCopy->RemoveElements(FGeometryCollection::TransformGroup, ToRemove, ProcessingParams)
299 Если (Progress && Progress->Cancelled())
301   Завершает вызов без значения
303 Вызывает SetResult(MoveTemp(CollectionCopy))
```

<a id="sym-219603"></a>

## FMeshFractureOp::CalculateResult::__anonfae380770302

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.cpp, строка 253 · function

```
FMeshFractureOp::CalculateResult::__anonfae380770302(int32 Bone)
```

Лямбда AST · строки 253–255

```
252 Захват лямбды — [&]
254 Возвращает !CollectionCopy->IsVisible(Bone)
```

<a id="sym-219604"></a>

## UFractureToolMeshCut::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.cpp, строка 307 · function

```
int32 UFractureToolMeshCut::ExecuteFracture(const FFractureToolContext & FractureContext)
```

AST · строки 307–343

```
309 Если (FractureContext.IsValid())
311   Объявляет — const UFractureMeshCutSettings* LocalCutSettings = MeshCutSettings;
313   Если (!IsCuttingActorValid())
315     Возвращает INDEX_NONE
318   Объявляет — TUniquePtr<FMeshFractureOp> MeshCutOp = MakeUnique<FMeshFractureOp>(*(FractureContext.GetGeometryCollection()));
319   Записывает в MeshCutOp->Selection значение FractureContext.GetSelection()
320   Записывает в MeshCutOp->PointSpacing значение CollisionSettings->GetPointSpacing()
321   Записывает в MeshCutOp->Seed значение FractureContext.GetSeed()
322   Записывает в MeshCutOp->Transform значение FractureContext.GetTransform()
323   Записывает в MeshCutOp->bSplitIslands значение CutterSettings->bSplitIslands
324   Записывает в MeshCutOp->CloseVertexDistance значение CutterSettings->CloseVertexDistance
325   Записывает в MeshCutOp->VertexToSurfaceBridgeDistance значение CutterSettings->VertexToSurfaceBridgeDistance
326   Если (LocalCutSettings->CutDistribution == EMeshCutDistribution::SingleCut)
328     Вызывает MeshCutOp->MeshTransforms.Add(LocalCutSettings->CuttingActor.Get()->GetTransform())
330   Иначе
332     Вызывает GenerateMeshTransforms(FractureContext, MeshCutOp->MeshTransforms)
334   Объявляет — FMeshDescription* MeshDescription = LocalCutSettings->CuttingActor.Get()->GetStaticMeshComponent()->GetStaticMesh()->GetMeshDescription(0);
335   Записывает в MeshCutOp->CuttingMesh значение ConvertMeshDescriptionToCuttingDynamicMesh(MeshDescription, FractureContext.GetGeometryCollection()->NumUVLayers())
337   Объявляет — int Result = RunCancellableGeometryCollectionOp<FMeshFractureOp>(*(FractureContext.GetGeometryCollection()), MoveTemp(MeshCutOp), LOCTEXT("ComputingMeshFractureMessage", "Computing Mesh Fracture"));
339   Возвращает Result
342 Возвращает INDEX_NONE
```

<a id="sym-219605"></a>

## UFractureMeshCutSettings::UFractureMeshCutSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.h, строка 29 · function

```
UFractureMeshCutSettings::UFractureMeshCutSettings(const FObjectInitializer & ObjInit)
```

AST · строки 29–30

```
30 Инициализирует — : Super(ObjInit)
30 Пустое тело функции.
```

<a id="sym-219606"></a>

## UFractureToolMeshCut::UFractureToolMeshCut

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.h, строка 96 · prototype

```
UFractureToolMeshCut::UFractureToolMeshCut(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219588)

<a id="sym-219607"></a>

## UFractureToolMeshCut::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.h, строка 99 · prototype

```
FText UFractureToolMeshCut::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219589)

Комментарий исходника

```
UFractureTool Interface
```

<a id="sym-219608"></a>

## UFractureToolMeshCut::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.h, строка 100 · prototype

```
FText UFractureToolMeshCut::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219590)

<a id="sym-219609"></a>

## UFractureToolMeshCut::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.h, строка 101 · prototype

```
FSlateIcon UFractureToolMeshCut::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219591)

<a id="sym-219610"></a>

## UFractureToolMeshCut::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.h, строка 103 · prototype

```
void UFractureToolMeshCut::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0220.md#sym-219595)

<a id="sym-219611"></a>

## UFractureToolMeshCut::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.h, строка 105 · prototype

```
void UFractureToolMeshCut::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219592)

<a id="sym-219612"></a>

## UFractureToolMeshCut::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.h, строка 107 · prototype

```
TArray<UObject * > UFractureToolMeshCut::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219593)

<a id="sym-219613"></a>

## UFractureToolMeshCut::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.h, строка 109 · prototype

```
void UFractureToolMeshCut::FractureContextChanged()
```

[Разбор связанной реализации](symbols-0220.md#sym-219599)

<a id="sym-219614"></a>

## UFractureToolMeshCut::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.h, строка 110 · prototype

```
int32 UFractureToolMeshCut::ExecuteFracture(const FFractureToolContext & FractureContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219604)

<a id="sym-219615"></a>

## UFractureToolMeshCut::ConfigureCutterSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.h, строка 112 · function

```
void UFractureToolMeshCut::ConfigureCutterSettings()
```

AST · строки 112–120

```
114 Записывает в CutterSettings->bGroupFractureToggleEnabled значение true
115 Записывает в CutterSettings->bDrawSitesToggleEnabled значение false
116 Записывает в CutterSettings->bNoisePreviewToggleEnabled значение false
117 Записывает в CutterSettings->bNoisePreviewHasScale значение true
118 Записывает в CutterSettings->bGroutSettingEnabled значение false
119 Записывает в CutterSettings->bNoiseSettingsEnabled значение false
```

<a id="sym-219616"></a>

## UFractureToolMeshCut::ClearVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.h, строка 123 · function

```
void UFractureToolMeshCut::ClearVisualizations()
```

AST · строки 123–128

```
125 Вызывает Super::ClearVisualizations()
126 Вызывает RenderMeshTransforms.Empty()
127 Вызывает TransformsMappings.Empty()
```

<a id="sym-219617"></a>

## UFractureToolMeshCut::IsCuttingActorValid

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.h, строка 136 · prototype

```
bool UFractureToolMeshCut::IsCuttingActorValid()
```

[Разбор связанной реализации](symbols-0220.md#sym-219594)

Комментарий исходника

```
check if the chosen actor can be used to cut the geometry collection (i.e. if it is a valid static mesh actor with a non-empty static mesh)
```

<a id="sym-219618"></a>

## UFractureToolMeshCut::GenerateMeshTransforms

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolMeshCut.h, строка 138 · prototype

```
void UFractureToolMeshCut::GenerateMeshTransforms(const FFractureToolContext & Context,TArray<FTransform> & MeshTransforms)
```

[Разбор связанной реализации](symbols-0220.md#sym-219597)

<a id="sym-219619"></a>

## FPlaneNoisePreviewOp::~FPlaneNoisePreviewOp

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 32 · function

```
FPlaneNoisePreviewOp::~FPlaneNoisePreviewOp()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-219620"></a>

## FPlaneNoisePreviewOp::CalculateResult

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 42 · function

```
void FPlaneNoisePreviewOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 42–90

```
44 Если (PlaneTransforms.IsEmpty())
46   Завершает вызов без значения
49 Объявляет — UE::Geometry::FDynamicMeshEditor MeshEditor(ResultMesh.Get());
50 Объявляет — FVector Center(0, 0, 0);
51 Перебор — for (const FTransform& Transform : PlaneTransforms)
53   Обновляет Center операцией += с Transform.GetLocation()
55 Обновляет Center операцией /= с (double)PlaneTransforms.Num()
56 Объявляет — UE::Geometry::FTransformSRT3d CenteringTransform(Center);
57 Вызывает SetResultTransform(CenteringTransform)
59 Цикл — for (int32 PlaneIdx = 0; PlaneIdx < PlaneTransforms.Num(); ++PlaneIdx)
61   Объявляет — UE::Geometry::FRectangleMeshGenerator RectangleGenerator;
62   Записывает в RectangleGenerator.Width значение PlaneSize
63   Записывает в RectangleGenerator.Height значение PlaneSize
65   Объявляет — constexpr int32 MaxCountPerDim = 2000;
66   Записывает в RectangleGenerator.WidthVertexCount значение FMath::Min(MaxCountPerDim, RectangleGenerator.Width / NoiseSettings.PointSpacing)
67   Записывает в RectangleGenerator.HeightVertexCount значение FMath::Min(MaxCountPerDim, RectangleGenerator.Height / NoiseSettings.PointSpacing)
69   Если (Progress && Progress->Cancelled())
71     Завершает вызов без значения
74   Объявляет — FDynamicMesh3 RectMesh(&RectangleGenerator.Generate());
75   Объявляет — const FTransform& PlaneTransform = PlaneTransforms[PlaneIdx];
76   Объявляет — const FVector& NoisePivot = NoisePivots[PlaneIdx];
77   Объявляет — const FNoiseOffsets& NoiseOffset = NoiseOffsets[PlaneIdx];
78   Объявляет — const FVector& ExplodedVector = ExplodedVectors[PlaneIdx];
79   Объявляет — FVector Normal = PlaneTransform.GetUnitAxis(EAxis::Z);
80   Перебор — for (int VID : RectMesh.VertexIndicesItr())
82     Объявляет — FVector3d WorldPos = PlaneTransform.TransformPosition(RectMesh.GetVertex(VID));
83     Объявляет — FVector3d NewWorldPos = WorldPos + NoiseSettings.NoiseVector(WorldPos - NoisePivot, NoiseOffset).Dot(Normal) * Normal;
84     Вызывает RectMesh.SetVertex(VID, NewWorldPos + ExplodedVector - Center)
86   Объявляет — UE::Geometry::FMeshIndexMappings Mappings;
87   Вызывает MeshEditor.AppendMesh(&RectMesh, Mappings)
89 Вызывает UE::Geometry::FMeshNormals::QuickRecomputeOverlayNormals(*ResultMesh)
```

<a id="sym-219621"></a>

## UFractureToolPlaneCut::MakeNewOperator

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 94 · function

```
TUniquePtr<UE::Geometry::FDynamicMeshOperator> UFractureToolPlaneCut::MakeNewOperator()
```

AST · строки 94–129

```
96 Объявляет — UFractureSettings* FractureSettings = GetMutableDefault<UFractureSettings>();
97 Записывает в NoisePreviewExplodeAmount значение FractureSettings->ExplodeAmount
99 Объявляет — TUniquePtr<FPlaneNoisePreviewOp> NoisePreviewOp = MakeUnique<FPlaneNoisePreviewOp>();
100 Вызывает CutterSettings->TransferNoiseSettings(NoisePreviewOp->NoiseSettings)
102 Если (GizmoSettings->IsGizmoEnabled())
104   Записывает в NoisePreviewOp->PlaneSize значение GizmoPlaneSize
105   Объявляет — const FTransform& Transform = GizmoSettings->GetTransform();
106   Вызывает EnumerateVisualizationMapping(PlanesMappings, RenderCuttingPlanesTransforms.Num(), [&](int32 Idx, FVector ExplodedVector) { NoisePreviewOp->PlaneTransforms.Add(Transform); NoisePreviewOp->ExplodedVectors.Add(ExplodedVector); NoisePreviewOp->NoiseOffsets.Add(NoiseOffsets[Idx]); NoisePreviewOp->NoisePivots.Add(NoisePivots[Idx]); })
114 Иначе
116   Записывает в NoisePreviewOp->PlaneSize значение RenderCuttingPlaneSize
117   Вызывает EnumerateVisualizationMapping(PlanesMappings, RenderCuttingPlanesTransforms.Num(), [&](int32 Idx, FVector ExplodedVector) { const FTransform& Transform = RenderCuttingPlanesTransforms[Idx]; NoisePreviewOp->PlaneTransforms.Add(Transform); NoisePreviewOp->ExplodedVectors.Add(ExplodedVector); NoisePreviewOp->NoiseOffsets.Add(NoiseOffsets[Idx]); NoisePreviewOp->NoisePivots.Add(NoisePivots[Idx]); })
126 Обновляет NoisePreviewOp->PlaneSize операцией *= с CutterSettings->NoisePreviewScale
128 Возвращает NoisePreviewOp
```

<a id="sym-219622"></a>

## UFractureToolPlaneCut::MakeNewOperator::__anon60ec0b1a0102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 107 · function

```
UFractureToolPlaneCut::MakeNewOperator::__anon60ec0b1a0102(int32 Idx, FVector ExplodedVector)
```

Лямбда AST · строки 107–112

```
106 Захват лямбды — [&]
108 Вызывает NoisePreviewOp->PlaneTransforms.Add(Transform)
109 Вызывает NoisePreviewOp->ExplodedVectors.Add(ExplodedVector)
110 Вызывает NoisePreviewOp->NoiseOffsets.Add(NoiseOffsets[Idx])
111 Вызывает NoisePreviewOp->NoisePivots.Add(NoisePivots[Idx])
```

<a id="sym-219623"></a>

## UFractureToolPlaneCut::MakeNewOperator::__anon60ec0b1a0202

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 118 · function

```
UFractureToolPlaneCut::MakeNewOperator::__anon60ec0b1a0202(int32 Idx, FVector ExplodedVector)
```

Лямбда AST · строки 118–124

```
117 Захват лямбды — [&]
119 Объявляет — const FTransform& Transform = RenderCuttingPlanesTransforms[Idx];
120 Вызывает NoisePreviewOp->PlaneTransforms.Add(Transform)
121 Вызывает NoisePreviewOp->ExplodedVectors.Add(ExplodedVector)
122 Вызывает NoisePreviewOp->NoiseOffsets.Add(NoiseOffsets[Idx])
123 Вызывает NoisePreviewOp->NoisePivots.Add(NoisePivots[Idx])
```

<a id="sym-219624"></a>

## UFractureToolPlaneCut::UFractureToolPlaneCut

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 132 · function

```
UFractureToolPlaneCut::UFractureToolPlaneCut(const FObjectInitializer & ObjInit)
```

AST · строки 132–140

```
133 Инициализирует — : Super(ObjInit)
135 Записывает в PlaneCutSettings значение NewObject<UFracturePlaneCutSettings>(GetTransientPackage(), UFracturePlaneCutSettings::StaticClass())
136 Записывает в PlaneCutSettings->OwnerTool значение this
138 Записывает в GizmoSettings значение NewObject<UFractureTransformGizmoSettings>(GetTransientPackage(), UFractureTransformGizmoSettings::StaticClass())
139 Записывает в GizmoSettings->OwnerTool значение this
```

<a id="sym-219625"></a>

## UFractureToolPlaneCut::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 143 · function

```
void UFractureToolPlaneCut::Setup(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 143–170

```
145 Вызывает Super::Setup(InToolkit)
146 Вызывает GizmoSettings->Setup(this)
147 Записывает в PlaneCutSettings->bCanCutWithMultiplePlanes значение !GizmoSettings->bUseGizmo
148 Вызывает NotifyOfPropertyChangeByTool(PlaneCutSettings)
151 Если (GEditor && !NoisePreview)
153   Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
154   Записывает в NoisePreview значение NewObject<UMeshOpPreviewWithBackgroundCompute>(this)
155   Вызывает NoisePreview->Setup(World, this)
157   Объявляет — TArray<UMaterialInterface*> Materials;
161   Объявляет — UMaterialInterface* NoiseMaterial = ToolSetupUtil::GetDefaultSculptMaterial(nullptr);
162   Если (!NoiseMaterial)
164     Записывает в NoiseMaterial значение ToolSetupUtil::GetDefaultMaterial()
166   Объявляет — UMaterialInterface* WorkingMaterial = ToolSetupUtil::GetDefaultWorkingMaterial(nullptr);
167   Вызывает Materials.Add(NoiseMaterial)
168   Вызывает NoisePreview->ConfigureMaterials(Materials, WorkingMaterial)
```

<a id="sym-219626"></a>

## UFractureToolPlaneCut::Shutdown

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 173 · function

```
void UFractureToolPlaneCut::Shutdown()
```

AST · строки 173–183

```
175 Вызывает Super::Shutdown()
176 Вызывает GizmoSettings->Shutdown()
178 Если (NoisePreview)
180   Вызывает NoisePreview->Shutdown()
181   Записывает в NoisePreview значение nullptr
```

<a id="sym-219627"></a>

## UFractureToolPlaneCut::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 186 · function

```
FText UFractureToolPlaneCut::GetDisplayText() const
```

AST · строки 186–189

```
188 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolPlaneCut", "Plane Cut Fracture"))
```

<a id="sym-219628"></a>

## UFractureToolPlaneCut::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 191 · function

```
FText UFractureToolPlaneCut::GetTooltipText() const
```

AST · строки 191–194

```
193 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolPlaneCutTooltip", "Planar fracture can be used to make cuts along a plane in your Geometry Collection. You can apply noise to planar cuts for more organic results.  Click the Fracture Button to commit the fracture to the geometry collection."))
```

<a id="sym-219629"></a>

## UFractureToolPlaneCut::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 196 · function

```
FSlateIcon UFractureToolPlaneCut::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.Planar". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.Planar")
```

<a id="sym-219630"></a>

## UFractureToolPlaneCut::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 201 · function

```
void UFractureToolPlaneCut::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 201–205

```
203 Вызывает UI_COMMAND_EXT( BindingContext, UICommandInfo, "Planar", "Planar", "Fracture with planes.", EUserInterfaceActionType::ToggleButton, FInputChord() )
204 Записывает в BindingContext->Planar значение UICommandInfo
```

<a id="sym-219631"></a>

## UFractureToolPlaneCut::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 207 · function

```
void UFractureToolPlaneCut::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 207–266

```
212 Объявляет — UFractureSettings* FractureSettings = GetMutableDefault<UFractureSettings>();
213 Если (NoisePreview && NoisePreviewExplodeAmount != FractureSettings->ExplodeAmount)
215   Вызывает NoisePreview->InvalidateResult()
218 Объявляет — const UFracturePlaneCutSettings* LocalCutSettings = PlaneCutSettings;
219 Если (CutterSettings->bDrawDiagram)
222   Объявляет — auto DrawPlane = [&PDI](const FTransform& Transform, float PlaneSize, FVector Offset) { FVector Center = Transform.GetLocation() + Offset; FVector X = (PlaneSize * .5) * Transform.GetUnitAxis(EAxis::X); FVector Y = (PlaneSize * .5) * Transform.GetUnitAxis(EAxis::Y); FVector Corners[4] { Center - X - Y, Center + X - Y, Center + X + Y, Center - X + Y }; PDI->DrawPoint(Center, FLinearColor::Green, 4.f, SDPG_Foreground); PDI->DrawLine(Corners[0], Corners[1], FLinearColor(255, 0, 0), SDPG_Foreground); PDI->DrawLine(Corners[1], Corners[2], FLinearColor(0, 255, 0), SDPG_Foreground); PDI->DrawLine(Corners[2], Corners[3], FLinearColor(255, 0, 0), SDPG_Foreground); PDI->DrawLine(Corners[3], Corners[0], FLinearColor(0, 255, 0), SDPG_Foreground); // Put some grid lines in that square const int32 NumGridLines = 20; const float GridLineSpacing = PlaneSize / (NumGridLines - 1); const FColor GridColor(64, 64, 64, 128); const float GridThickness = 1.0f; const UE::Geometry::FFrame3d DrawFrame(Center, Transform.GetRotation()); MeshDebugDraw::DrawSimpleGrid(DrawFrame, NumGridLines, GridLineSpacing, GridThickness, GridColor, true, PDI, FTransform::Identity); };
249   Если (GizmoSettings->IsGizmoEnabled())
251     Объявляет — const FTransform& Transform = GizmoSettings->GetTransform();
252     Вызывает EnumerateVisualizationMapping(PlanesMappings, RenderCuttingPlanesTransforms.Num(), [&](int32 Idx, FVector ExplodedVector) { DrawPlane(Transform, GizmoPlaneSize, ExplodedVector); })
257   Иначе
259     Вызывает EnumerateVisualizationMapping(PlanesMappings, RenderCuttingPlanesTransforms.Num(), [&](int32 Idx, FVector ExplodedVector) { const FTransform& Transform = RenderCuttingPlanesTransforms[Idx]; DrawPlane(Transform, RenderCuttingPlaneSize, ExplodedVector); })
```

<a id="sym-219632"></a>

## UFractureToolPlaneCut::Render::__anon60ec0b1a0302

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 223 · function

```
UFractureToolPlaneCut::Render::__anon60ec0b1a0302(const FTransform& Transform, float PlaneSize, FVector Offset)
```

Лямбда AST · строки 223–247

```
222 Захват лямбды — [&PDI]
224 Объявляет — FVector Center = Transform.GetLocation() + Offset;
225 Объявляет — FVector X = (PlaneSize * .5) * Transform.GetUnitAxis(EAxis::X);
226 Объявляет — FVector Y = (PlaneSize * .5) * Transform.GetUnitAxis(EAxis::Y);
227 Объявляет — FVector Corners[4] { Center - X - Y, Center + X - Y, Center + X + Y, Center - X + Y };
234 Вызывает PDI->DrawPoint(Center, FLinearColor::Green, 4.f, SDPG_Foreground)
235 Вызывает PDI->DrawLine(Corners[0], Corners[1], FLinearColor(255, 0, 0), SDPG_Foreground)
236 Вызывает PDI->DrawLine(Corners[1], Corners[2], FLinearColor(0, 255, 0), SDPG_Foreground)
237 Вызывает PDI->DrawLine(Corners[2], Corners[3], FLinearColor(255, 0, 0), SDPG_Foreground)
238 Вызывает PDI->DrawLine(Corners[3], Corners[0], FLinearColor(0, 255, 0), SDPG_Foreground)
241 Объявляет — const int32 NumGridLines = 20;
242 Объявляет — const float GridLineSpacing = PlaneSize / (NumGridLines - 1);
243 Объявляет — const FColor GridColor(64, 64, 64, 128);
244 Объявляет — const float GridThickness = 1.0f;
245 Объявляет — const UE::Geometry::FFrame3d DrawFrame(Center, Transform.GetRotation());
246 Вызывает MeshDebugDraw::DrawSimpleGrid(DrawFrame, NumGridLines, GridLineSpacing, GridThickness, GridColor, true, PDI, FTransform::Identity)
```

<a id="sym-219633"></a>

## UFractureToolPlaneCut::Render::__anon60ec0b1a0402

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 253 · function

```
UFractureToolPlaneCut::Render::__anon60ec0b1a0402(int32 Idx, FVector ExplodedVector)
```

Лямбда AST · строки 253–255

```
252 Захват лямбды — [&]
254 Вызывает DrawPlane(Transform, GizmoPlaneSize, ExplodedVector)
```

<a id="sym-219634"></a>

## UFractureToolPlaneCut::Render::__anon60ec0b1a0502

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 260 · function

```
UFractureToolPlaneCut::Render::__anon60ec0b1a0502(int32 Idx, FVector ExplodedVector)
```

Лямбда AST · строки 260–263

```
259 Захват лямбды — [&]
261 Объявляет — const FTransform& Transform = RenderCuttingPlanesTransforms[Idx];
262 Вызывает DrawPlane(Transform, RenderCuttingPlaneSize, ExplodedVector)
```

<a id="sym-219635"></a>

## UFractureToolPlaneCut::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 268 · function

```
TArray<UObject * > UFractureToolPlaneCut::GetSettingsObjects() const
```

AST · строки 268–276

```
270 Объявляет — TArray<UObject*> Settings;
271 Вызывает Settings.Add(PlaneCutSettings)
272 Вызывает Settings.Add(GizmoSettings)
273 Вызывает Settings.Add(CutterSettings)
274 Вызывает Settings.Add(CollisionSettings)
275 Возвращает Settings
```

<a id="sym-219636"></a>

## UFractureToolPlaneCut::PostEditChangeChainProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 279 · function

```
void UFractureToolPlaneCut::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 279–288

```
281 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UFractureTransformGizmoSettings, bUseGizmo))
283   Записывает в PlaneCutSettings->bCanCutWithMultiplePlanes значение !GizmoSettings->bUseGizmo
284   Вызывает NotifyOfPropertyChangeByTool(PlaneCutSettings)
287 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-219637"></a>

## UFractureToolPlaneCut::ClearVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 291 · function

```
void UFractureToolPlaneCut::ClearVisualizations()
```

AST · строки 291–302

```
293 Вызывает Super::ClearVisualizations()
294 Вызывает RenderCuttingPlanesTransforms.Empty()
295 Вызывает NoiseOffsets.Empty()
296 Вызывает NoisePivots.Empty()
297 Вызывает PlanesMappings.Empty()
298 Если (NoisePreview)
300   Вызывает NoisePreview->InvalidateResult()
```

<a id="sym-219638"></a>

## UFractureToolPlaneCut::OnTick

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 305 · function

```
void UFractureToolPlaneCut::OnTick(float DeltaTime)
```

AST · строки 305–313

```
307 Если (NoisePreview)
309   Вызывает NoisePreview->Tick(DeltaTime)
312 Вызывает Super::OnTick(DeltaTime)
```

<a id="sym-219639"></a>

## UFractureToolPlaneCut::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 316 · function

```
void UFractureToolPlaneCut::FractureContextChanged()
```

AST · строки 316–360

```
318 Вызывает UpdateDefaultRandomSeed()
319 Объявляет — TArray<FFractureToolContext> FractureContexts = GetFractureToolContexts();
321 Вызывает ClearVisualizations()
323 Если (NoisePreview)
325   Вызывает NoisePreview->SetVisibility(CutterSettings->bDrawNoisePreview)
328 Записывает в RenderCuttingPlaneSize значение FLT_MAX
329 Перебор — for (FFractureToolContext& FractureContext : FractureContexts)
331   Объявляет — FBox Bounds = FractureContext.GetWorldBounds();
332   Если (!Bounds.IsValid)
334     Переходит к следующей итерации — continue;
336   Объявляет — int32 CollectionIdx = VisualizedCollections.Add(FractureContext.GetGeometryCollectionComponent());
337   Объявляет — int32 BoneIdx = FractureContext.GetSelection().Num() == 1 ? FractureContext.GetSelection()[0] : INDEX_NONE;
338   Объявляет — int32 TransformsStart = RenderCuttingPlanesTransforms.Num();
339   Вызывает PlanesMappings.AddMapping(CollectionIdx, BoneIdx, TransformsStart)
341   Вызывает GenerateSliceTransforms(FractureContext, RenderCuttingPlanesTransforms)
342   Цикл — for (int32 Idx = TransformsStart; Idx < RenderCuttingPlanesTransforms.Num(); ++Idx)
344     Объявляет — FRandomStream RandomStream(FractureContext.GetSeed());
345     Объявляет — FNoiseOffsets NoiseOffset(RandomStream);
346     Вызывает NoiseOffsets.Add(NoiseOffset)
347     Вызывает NoisePivots.Add(FractureContext.GetTransform().GetLocation())
350   Если (Bounds.GetExtent().GetMax() < RenderCuttingPlaneSize)
352     Записывает в RenderCuttingPlaneSize значение Bounds.GetExtent().GetMax()
356 Если (NoisePreview)
358   Вызывает NoisePreview->InvalidateResult()
```

<a id="sym-219640"></a>

## FPlaneFractureOp::FPlaneFractureOp

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 366 · function

```
FPlaneFractureOp::FPlaneFractureOp(const FGeometryCollection & SourceCollection)
```

AST · строки 366–367

```
366 Инициализирует — : FGeometryCollectionFractureOperator(SourceCollection)
367 Пустое тело функции.
```

<a id="sym-219641"></a>

## FPlaneFractureOp::~FPlaneFractureOp

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 369 · prototype

```
FPlaneFractureOp::~FPlaneFractureOp()
```

Явное объявление · строки 369–369

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-219642"></a>

## FPlaneFractureOp::CalculateResult

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 384 · function

```
void FPlaneFractureOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 384–393

```
386 Записывает в ResultGeometryIndex значение CutMultipleWithMultiplePlanes(CuttingPlanes, InternalSurfaceMaterials, *CollectionCopy, Selection, Grout, PointSpacing, Seed, Transform, true, Progress, FIslandSplitSettings(bSplitIslands, CloseVertexDistance, VertexToSurfaceBridgeDistance))
388 Если (Progress && Progress->Cancelled())
390   Завершает вызов без значения
392 Вызывает SetResult(MoveTemp(CollectionCopy))
```

<a id="sym-219643"></a>

## UFractureToolPlaneCut::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 397 · function

```
int32 UFractureToolPlaneCut::ExecuteFracture(const FFractureToolContext & FractureContext)
```

AST · строки 397–439

```
399 Если (FractureContext.IsValid())
401   Объявляет — TUniquePtr<FPlaneFractureOp> PlaneCutOp = MakeUnique<FPlaneFractureOp>(*(FractureContext.GetGeometryCollection()));
402   Записывает в PlaneCutOp->Selection значение FractureContext.GetSelection()
403   Записывает в PlaneCutOp->Grout значение CutterSettings->Grout
404   Записывает в PlaneCutOp->PointSpacing значение CollisionSettings->GetPointSpacing()
405   Записывает в PlaneCutOp->Seed значение FractureContext.GetSeed()
406   Записывает в PlaneCutOp->Transform значение FractureContext.GetTransform()
407   Записывает в PlaneCutOp->bSplitIslands значение CutterSettings->bSplitIslands
408   Записывает в PlaneCutOp->CloseVertexDistance значение CutterSettings->CloseVertexDistance
409   Записывает в PlaneCutOp->VertexToSurfaceBridgeDistance значение CutterSettings->VertexToSurfaceBridgeDistance
411   Если (GizmoSettings->IsGizmoEnabled())
413     Объявляет — FTransform Transform = GizmoSettings->GetTransform();
414     Вызывает PlaneCutOp->CuttingPlanes.Add(FPlane(Transform.GetLocation(), Transform.GetUnitAxis(EAxis::Z)))
416   Иначе
418     Объявляет — TArray<FTransform> CuttingPlaneTransforms;
419     Вызывает GenerateSliceTransforms(FractureContext, CuttingPlaneTransforms)
420     Перебор — for (const FTransform& Transform : CuttingPlaneTransforms)
422       Вызывает PlaneCutOp->CuttingPlanes.Add(FPlane(Transform.GetLocation(), Transform.GetUnitAxis(EAxis::Z)))
426   Объявляет — FNoiseSettings NoiseSettings;
427   Если (CutterSettings->Amplitude > 0.0f)
429     Вызывает CutterSettings->TransferNoiseSettings(NoiseSettings)
430     Записывает в PlaneCutOp->InternalSurfaceMaterials.NoiseSettings значение NoiseSettings
433   Объявляет — int Result = RunCancellableGeometryCollectionOp<FPlaneFractureOp>(*(FractureContext.GetGeometryCollection()), MoveTemp(PlaneCutOp), LOCTEXT("ComputingPlaneFractureMessage", "Computing Plane Fracture"));
435   Возвращает Result
438 Возвращает INDEX_NONE
```

<a id="sym-219644"></a>

## UFractureToolPlaneCut::GenerateSliceTransforms

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 441 · function

```
void UFractureToolPlaneCut::GenerateSliceTransforms(const FFractureToolContext & Context,TArray<FTransform> & CuttingPlaneTransforms)
```

AST · строки 441–454

```
443 Объявляет — FRandomStream RandStream(Context.GetSeed());
445 Объявляет — FBox Bounds = Context.GetWorldBounds();
446 Объявляет — const FVector Extent(Bounds.Max - Bounds.Min);
448 Вызывает CuttingPlaneTransforms.Reserve(CuttingPlaneTransforms.Num() + PlaneCutSettings->NumberPlanarCuts)
449 Цикл — for (int32 ii = 0; ii < PlaneCutSettings->NumberPlanarCuts; ++ii)
451   Объявляет — FVector Position(Bounds.Min + FVector(RandStream.FRand(), RandStream.FRand(), RandStream.FRand()) * Extent);
452   Вызывает CuttingPlaneTransforms.Emplace(FTransform(FRotator(RandStream.FRand() * 360.0f, RandStream.FRand() * 360.0f, 0.0f), Position))
```

<a id="sym-219645"></a>

## UFractureToolPlaneCut::SelectedBonesChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.cpp, строка 456 · function

```
void UFractureToolPlaneCut::SelectedBonesChanged()
```

AST · строки 456–460

```
458 Вызывает GizmoSettings->ResetGizmo()
459 Вызывает Super::SelectedBonesChanged()
```

<a id="sym-219646"></a>

## UFracturePlaneCutSettings::UFracturePlaneCutSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.h, строка 21 · function

```
UFracturePlaneCutSettings::UFracturePlaneCutSettings(const FObjectInitializer & ObjInit)
```

AST · строки 21–23

```
22 Инициализирует — : Super(ObjInit) , NumberPlanarCuts(1)
23 Пустое тело функции.
```

<a id="sym-219647"></a>

## UFractureToolPlaneCut::UFractureToolPlaneCut

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.h, строка 41 · prototype

```
UFractureToolPlaneCut::UFractureToolPlaneCut(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219624)

<a id="sym-219648"></a>

## UFractureToolPlaneCut::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.h, строка 44 · prototype

```
FText UFractureToolPlaneCut::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219627)

Комментарий исходника

```
UFractureTool Interface
```

<a id="sym-219649"></a>

## UFractureToolPlaneCut::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.h, строка 45 · prototype

```
FText UFractureToolPlaneCut::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219628)

<a id="sym-219650"></a>

## UFractureToolPlaneCut::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.h, строка 46 · prototype

```
FSlateIcon UFractureToolPlaneCut::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219629)

<a id="sym-219651"></a>

## UFractureToolPlaneCut::SelectedBonesChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.h, строка 47 · prototype

```
void UFractureToolPlaneCut::SelectedBonesChanged()
```

[Разбор связанной реализации](symbols-0220.md#sym-219645)

<a id="sym-219652"></a>

## UFractureToolPlaneCut::OnTick

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.h, строка 50 · prototype

```
void UFractureToolPlaneCut::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0220.md#sym-219638)

<a id="sym-219653"></a>

## UFractureToolPlaneCut::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.h, строка 51 · prototype

```
void UFractureToolPlaneCut::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0220.md#sym-219631)

<a id="sym-219654"></a>

## UFractureToolPlaneCut::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.h, строка 53 · prototype

```
void UFractureToolPlaneCut::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219630)

<a id="sym-219655"></a>

## UFractureToolPlaneCut::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.h, строка 55 · prototype

```
TArray<UObject * > UFractureToolPlaneCut::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219635)

<a id="sym-219656"></a>

## UFractureToolPlaneCut::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.h, строка 57 · prototype

```
void UFractureToolPlaneCut::FractureContextChanged()
```

[Разбор связанной реализации](symbols-0220.md#sym-219639)

<a id="sym-219657"></a>

## UFractureToolPlaneCut::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.h, строка 58 · prototype

```
int32 UFractureToolPlaneCut::ExecuteFracture(const FFractureToolContext & FractureContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219643)

<a id="sym-219658"></a>

## UFractureToolPlaneCut::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.h, строка 60 · prototype

```
void UFractureToolPlaneCut::Setup(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219625)

<a id="sym-219659"></a>

## UFractureToolPlaneCut::Shutdown

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.h, строка 61 · prototype

```
void UFractureToolPlaneCut::Shutdown()
```

[Разбор связанной реализации](symbols-0220.md#sym-219626)

<a id="sym-219660"></a>

## UFractureToolPlaneCut::MakeNewOperator

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.h, строка 64 · prototype

```
TUniquePtr<UE::Geometry::FDynamicMeshOperator> UFractureToolPlaneCut::MakeNewOperator()
```

[Разбор связанной реализации](symbols-0220.md#sym-219621)

Комментарий исходника

```
IDynamicMeshOperatorFactory API, for generating noise preview meshes
```

<a id="sym-219661"></a>

## UFractureToolPlaneCut::ConfigureCutterSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.h, строка 66 · function

```
void UFractureToolPlaneCut::ConfigureCutterSettings()
```

AST · строки 66–71

```
68 Записывает в CutterSettings->bGroupFractureToggleEnabled значение true
69 Записывает в CutterSettings->bDrawSitesToggleEnabled значение false
70 Записывает в CutterSettings->bNoisePreviewHasScale значение true
```

<a id="sym-219662"></a>

## UFractureToolPlaneCut::ClearVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.h, строка 74 · prototype

```
void UFractureToolPlaneCut::ClearVisualizations()
```

[Разбор связанной реализации](symbols-0220.md#sym-219637)

<a id="sym-219663"></a>

## UFractureToolPlaneCut::PostEditChangeChainProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.h, строка 76 · prototype

```
void UFractureToolPlaneCut::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0220.md#sym-219636)

<a id="sym-219664"></a>

## UFractureToolPlaneCut::GenerateSliceTransforms

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolPlaneCut.h, строка 89 · prototype

```
void UFractureToolPlaneCut::GenerateSliceTransforms(const FFractureToolContext & Context,TArray<FTransform> & CuttingPlaneTransforms)
```

[Разбор связанной реализации](symbols-0220.md#sym-219644)

<a id="sym-219665"></a>

## UFractureToolSetInitialDynamicState::UFractureToolSetInitialDynamicState

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.cpp, строка 20 · function

```
UFractureToolSetInitialDynamicState::UFractureToolSetInitialDynamicState(const FObjectInitializer & ObjInit)
```

AST · строки 20–25

```
21 Инициализирует — : Super(ObjInit)
23 Записывает в StateSettings значение NewObject<UFractureInitialDynamicStateSettings>(GetTransientPackage(), UFractureInitialDynamicStateSettings::StaticClass())
24 Записывает в StateSettings->OwnerTool значение this
```

<a id="sym-219666"></a>

## UFractureToolSetInitialDynamicState::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.cpp, строка 27 · function

```
FText UFractureToolSetInitialDynamicState::GetDisplayText() const
```

AST · строки 27–30

```
29 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSetInitialDynamicState", "State"))
```

<a id="sym-219667"></a>

## UFractureToolSetInitialDynamicState::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.cpp, строка 32 · function

```
FText UFractureToolSetInitialDynamicState::GetTooltipText() const
```

AST · строки 32–36

```
34 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSetInitialDynamicStateToolTip", \ "Override initial dynamic state for selected bones. If the component's Object Type is set to Dynamic, the solver will use this override state instead. Setting a bone to Kinematic will have the effect of anchoring the bone to world space, for instance."))
```

<a id="sym-219668"></a>

## UFractureToolSetInitialDynamicState::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.cpp, строка 38 · function

```
FText UFractureToolSetInitialDynamicState::GetApplyText() const
```

AST · строки 38–41

```
40 Возвращает FText(NSLOCTEXT("Fracture", "ExecuteSetInitialDynamicState", "Set State"))
```

<a id="sym-219669"></a>

## UFractureToolSetInitialDynamicState::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.cpp, строка 43 · function

```
FSlateIcon UFractureToolSetInitialDynamicState::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.SetInitialDynamicState". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.SetInitialDynamicState")
```

<a id="sym-219670"></a>

## UFractureToolSetInitialDynamicState::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.cpp, строка 48 · function

```
TArray<UObject * > UFractureToolSetInitialDynamicState::GetSettingsObjects() const
```

AST · строки 48–53

```
50 Объявляет — TArray<UObject*> Settings;
51 Вызывает Settings.Add(StateSettings)
52 Возвращает Settings
```

<a id="sym-219671"></a>

## UFractureToolSetInitialDynamicState::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.cpp, строка 55 · function

```
void UFractureToolSetInitialDynamicState::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 55–61

```
57 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "SetInitialDynamicState", "State", \ "Override initial dynamic state for selected bones. If the component's Object Type is set to Dynamic, the solver will use this override state instead. Setting a bone to Kinematic will have the effect of anchoring the bone to world space, for instance.", \ EUserInterfaceActionType::ToggleButton, FInputChord())
60 Записывает в BindingContext->SetInitialDynamicState значение UICommandInfo
```

<a id="sym-219672"></a>

## UFractureToolSetInitialDynamicState::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.cpp, строка 63 · function

```
void UFractureToolSetInitialDynamicState::Setup(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 63–70

```
65 Вызывает Super::Setup(InToolkit)
66 Если (InToolkit.IsValid())
68   Вызывает InToolkit.Pin()->SetOutlinerColumnMode(EOutlinerColumnMode::State)
```

<a id="sym-219673"></a>

## UFractureToolSetInitialDynamicState::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.cpp, строка 72 · function

```
void UFractureToolSetInitialDynamicState::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 72–79

```
74 Если (InToolkit.IsValid())
76   Вызывает SetSelectedInitialDynamicState(static_cast<int32>(StateSettings->InitialDynamicState))
77   Вызывает InToolkit.Pin()->RefreshOutliner()
```

<a id="sym-219674"></a>

## UFractureToolSetInitialDynamicState::SetSelectedInitialDynamicState

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.cpp, строка 81 · function

```
void UFractureToolSetInitialDynamicState::SetSelectedInitialDynamicState(int32 InitialDynamicState)
```

AST · строки 81–101

```
83 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
84 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
85 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
87   Объявляет — FGeometryCollectionEdit GCEdit = GeometryCollectionComponent->EditRestCollection(GeometryCollection::EEditUpdate::RestPhysics, true /*bShapeIsUnchanged*/);
88   Если (UGeometryCollection* GCObject = GCEdit.GetRestCollection())
90     Объявляет — TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollectionPtr = GCObject->GetGeometryCollection();
91     Если (FGeometryCollection* GeometryCollection = GeometryCollectionPtr.Get())
93       Объявляет — Chaos::Facades::FCollectionAnchoringFacade AnchoringFacade(*GeometryCollection);
94       Если (ensure(AnchoringFacade.HasInitialDynamicStateAttribute()))
96         Вызывает AnchoringFacade.SetInitialDynamicState(GeometryCollectionComponent->GetSelectedBones(), static_cast<Chaos::EObjectStateType>(InitialDynamicState))
```

<a id="sym-219675"></a>

## UFractureToolSetRemoveOnBreak::UFractureToolSetRemoveOnBreak

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.cpp, строка 105 · function

```
UFractureToolSetRemoveOnBreak::UFractureToolSetRemoveOnBreak(const FObjectInitializer & ObjInit)
```

AST · строки 105–110

```
106 Инициализирует — : Super(ObjInit)
108 Записывает в RemoveOnBreakSettings значение NewObject<UFractureRemoveOnBreakSettings>(GetTransientPackage(), UFractureRemoveOnBreakSettings::StaticClass())
109 Записывает в RemoveOnBreakSettings->OwnerTool значение this
```

<a id="sym-219676"></a>

## UFractureToolSetRemoveOnBreak::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.cpp, строка 112 · function

```
FText UFractureToolSetRemoveOnBreak::GetDisplayText() const
```

AST · строки 112–115

```
114 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSetRemoveOnBreak", "Set Remove-On-Break"))
```

<a id="sym-219677"></a>

## UFractureToolSetRemoveOnBreak::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.cpp, строка 117 · function

```
FText UFractureToolSetRemoveOnBreak::GetTooltipText() const
```

AST · строки 117–120

```
119 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSetRemoveOnBreakToolTip", "Set removal-on-break parameters"))
```

<a id="sym-219678"></a>

## UFractureToolSetRemoveOnBreak::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.cpp, строка 122 · function

```
FText UFractureToolSetRemoveOnBreak::GetApplyText() const
```

AST · строки 122–125

```
124 Возвращает FText(NSLOCTEXT("Fracture", "ExecuteSetRemoveOnBreak", "Apply removal-on-break parameters"))
```

<a id="sym-219679"></a>

## UFractureToolSetRemoveOnBreak::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.cpp, строка 127 · function

```
FSlateIcon UFractureToolSetRemoveOnBreak::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.SetRemoveOnBreak". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.SetRemoveOnBreak")
```

<a id="sym-219680"></a>

## UFractureToolSetRemoveOnBreak::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.cpp, строка 132 · function

```
TArray<UObject * > UFractureToolSetRemoveOnBreak::GetSettingsObjects() const
```

AST · строки 132–137

```
134 Объявляет — TArray<UObject*> Settings;
135 Вызывает Settings.Add(RemoveOnBreakSettings)
136 Возвращает Settings
```

<a id="sym-219681"></a>

## UFractureToolSetRemoveOnBreak::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.cpp, строка 139 · function

```
void UFractureToolSetRemoveOnBreak::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 139–143

```
141 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "SetRemoveOnBreak", "Set Remove On Break", "Set removal-on-break parameters.", EUserInterfaceActionType::ToggleButton, FInputChord())
142 Записывает в BindingContext->SetRemoveOnBreak значение UICommandInfo
```

<a id="sym-219682"></a>

## UFractureToolSetRemoveOnBreak::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.cpp, строка 145 · function

```
void UFractureToolSetRemoveOnBreak::Setup(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 145–152

```
147 Вызывает Super::Setup(InToolkit)
148 Если (InToolkit.IsValid())
150   Вызывает InToolkit.Pin()->SetOutlinerColumnMode(EOutlinerColumnMode::Removal)
```

<a id="sym-219683"></a>

## UFractureToolSetRemoveOnBreak::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.cpp, строка 154 · function

```
void UFractureToolSetRemoveOnBreak::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 154–188

```
156 Записывает в Toolkit значение InToolkit
157 Если (InToolkit.IsValid())
159   Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
160   Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
161   Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
163     Объявляет — FGeometryCollectionEdit GCEdit = GeometryCollectionComponent->EditRestCollection(GeometryCollection::EEditUpdate::RestPhysics, true /*bShapeIsUnchanged*/);
164     Если (UGeometryCollection* GCObject = GCEdit.GetRestCollection())
166       Объявляет — TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollectionPtr = GCObject->GetGeometryCollection();
167       Если (FGeometryCollection* GeometryCollection = GeometryCollectionPtr.Get())
169         Объявляет — TArray<int32> SelectedBones = GeometryCollectionComponent->GetSelectedBones();
170         Если (SelectedBones.Num())
172           Объявляет — GeometryCollection::Facades::FCollectionRemoveOnBreakFacade RemoveOnBreakFacade(*GeometryCollection);
173           Вызывает RemoveOnBreakFacade.DefineSchema()
175           Объявляет — GeometryCollection::Facades::FRemoveOnBreakData RemoveOnBreakData;
176           Вызывает RemoveOnBreakData.SetBreakTimer(RemoveOnBreakSettings->PostBreakTimer.X, RemoveOnBreakSettings->PostBreakTimer.Y)
177           Вызывает RemoveOnBreakData.SetRemovalTimer(RemoveOnBreakSettings->RemovalTimer.X, RemoveOnBreakSettings->RemovalTimer.Y)
178           Вызывает RemoveOnBreakData.SetEnabled(RemoveOnBreakSettings->Enabled)
179           Вызывает RemoveOnBreakData.SetClusterCrumbling(RemoveOnBreakSettings->ClusterCrumbling)
181           Вызывает RemoveOnBreakFacade.SetFromIndexArray(SelectedBones, RemoveOnBreakData)
186   Вызывает InToolkit.Pin()->RefreshOutliner()
```

<a id="sym-219684"></a>

## UFractureToolSetRemoveOnBreak::DeleteRemoveOnBreakData

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.cpp, строка 190 · function

```
void UFractureToolSetRemoveOnBreak::DeleteRemoveOnBreakData()
```

AST · строки 190–211

```
192 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
193 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
194 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
196   Объявляет — FGeometryCollectionEdit GCEdit = GeometryCollectionComponent->EditRestCollection(GeometryCollection::EEditUpdate::RestPhysics, true /*bShapeIsUnchanged*/);
197   Если (UGeometryCollection* GCObject = GCEdit.GetRestCollection())
199     Объявляет — TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollectionPtr = GCObject->GetGeometryCollection();
200     Если (FGeometryCollection* GeometryCollection = GeometryCollectionPtr.Get())
202       Объявляет — GeometryCollection::Facades::FCollectionRemoveOnBreakFacade RemoveOnBreakFacade(*GeometryCollection);
203       Вызывает RemoveOnBreakFacade.RemoveSchema()
207 Если (Toolkit.IsValid())
209   Вызывает Toolkit.Pin()->RefreshOutliner()
```

<a id="sym-219685"></a>

## UFractureRemoveOnBreakSettings::DeleteRemoveOnBreakData

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.cpp, строка 214 · function

```
void UFractureRemoveOnBreakSettings::DeleteRemoveOnBreakData()
```

AST · строки 214–218

```
216 Объявляет — UFractureToolSetRemoveOnBreak* RemoveOnBreakTool = Cast<UFractureToolSetRemoveOnBreak>(OwnerTool.Get());
217 Вызывает RemoveOnBreakTool->DeleteRemoveOnBreakData()
```

<a id="sym-219686"></a>

## UFractureInitialDynamicStateSettings::UFractureInitialDynamicStateSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 27 · function

```
UFractureInitialDynamicStateSettings::UFractureInitialDynamicStateSettings(const FObjectInitializer & ObjInit)
```

AST · строки 27–30

```
28 Инициализирует — : Super(ObjInit) , InitialDynamicState(EDynamicStateOverrideEnum::Kinematic)
30 Пустое тело функции.
```

<a id="sym-219687"></a>

## UFractureToolSetInitialDynamicState::UFractureToolSetInitialDynamicState

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 45 · prototype

```
UFractureToolSetInitialDynamicState::UFractureToolSetInitialDynamicState(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219665)

<a id="sym-219688"></a>

## UFractureToolSetInitialDynamicState::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 50 · prototype

```
FText UFractureToolSetInitialDynamicState::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219666)

Комментарий исходника

```
UFractureTool Interface
```

<a id="sym-219689"></a>

## UFractureToolSetInitialDynamicState::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 51 · prototype

```
FText UFractureToolSetInitialDynamicState::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219667)

<a id="sym-219690"></a>

## UFractureToolSetInitialDynamicState::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 52 · prototype

```
FText UFractureToolSetInitialDynamicState::GetApplyText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219668)

<a id="sym-219691"></a>

## UFractureToolSetInitialDynamicState::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 53 · prototype

```
FSlateIcon UFractureToolSetInitialDynamicState::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219669)

<a id="sym-219692"></a>

## UFractureToolSetInitialDynamicState::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 54 · prototype

```
TArray<UObject * > UFractureToolSetInitialDynamicState::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219670)

<a id="sym-219693"></a>

## UFractureToolSetInitialDynamicState::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 56 · prototype

```
void UFractureToolSetInitialDynamicState::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219671)

<a id="sym-219694"></a>

## UFractureToolSetInitialDynamicState::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 58 · prototype

```
void UFractureToolSetInitialDynamicState::Setup(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219672)

<a id="sym-219695"></a>

## UFractureToolSetInitialDynamicState::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 59 · prototype

```
void UFractureToolSetInitialDynamicState::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219673)

<a id="sym-219696"></a>

## UFractureToolSetInitialDynamicState::SetSelectedInitialDynamicState

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 64 · prototype

```
void UFractureToolSetInitialDynamicState::SetSelectedInitialDynamicState(int32 InitialDynamicState)
```

[Разбор связанной реализации](symbols-0220.md#sym-219674)

<a id="sym-219697"></a>

## UFractureRemoveOnBreakSettings::UFractureRemoveOnBreakSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 74 · function

```
UFractureRemoveOnBreakSettings::UFractureRemoveOnBreakSettings(const FObjectInitializer & ObjInit)
```

AST · строки 74–80

```
75 Инициализирует — : Super(ObjInit) , Enabled(true) , PostBreakTimer(0,0) , ClusterCrumbling(false) , RemovalTimer(2,3)
80 Пустое тело функции.
```

<a id="sym-219698"></a>

## UFractureRemoveOnBreakSettings::DeleteRemoveOnBreakData

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 100 · prototype

```
void UFractureRemoveOnBreakSettings::DeleteRemoveOnBreakData()
```

[Разбор связанной реализации](symbols-0220.md#sym-219685)

Комментарий исходника

```
remove the remove on break attribute from the geometry collection, usefull to save memory on the asset if not needed
```

<a id="sym-219699"></a>

## UFractureToolSetRemoveOnBreak::UFractureToolSetRemoveOnBreak

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 109 · prototype

```
UFractureToolSetRemoveOnBreak::UFractureToolSetRemoveOnBreak(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219675)

<a id="sym-219700"></a>

## UFractureToolSetRemoveOnBreak::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 114 · prototype

```
FText UFractureToolSetRemoveOnBreak::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219676)

Комментарий исходника

```
UFractureTool Interface
```

<a id="sym-219701"></a>

## UFractureToolSetRemoveOnBreak::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 115 · prototype

```
FText UFractureToolSetRemoveOnBreak::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219677)

<a id="sym-219702"></a>

## UFractureToolSetRemoveOnBreak::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 116 · prototype

```
FText UFractureToolSetRemoveOnBreak::GetApplyText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219678)

<a id="sym-219703"></a>

## UFractureToolSetRemoveOnBreak::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 117 · prototype

```
FSlateIcon UFractureToolSetRemoveOnBreak::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219679)

<a id="sym-219704"></a>

## UFractureToolSetRemoveOnBreak::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 118 · prototype

```
TArray<UObject * > UFractureToolSetRemoveOnBreak::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219680)

<a id="sym-219705"></a>

## UFractureToolSetRemoveOnBreak::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 120 · prototype

```
void UFractureToolSetRemoveOnBreak::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219681)

<a id="sym-219706"></a>

## UFractureToolSetRemoveOnBreak::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 122 · prototype

```
void UFractureToolSetRemoveOnBreak::Setup(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219682)

<a id="sym-219707"></a>

## UFractureToolSetRemoveOnBreak::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 124 · prototype

```
void UFractureToolSetRemoveOnBreak::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219683)

<a id="sym-219708"></a>

## UFractureToolSetRemoveOnBreak::DeleteRemoveOnBreakData

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProperties.h, строка 126 · prototype

```
void UFractureToolSetRemoveOnBreak::DeleteRemoveOnBreakData()
```

[Разбор связанной реализации](symbols-0220.md#sym-219684)

<a id="sym-219709"></a>

## UFractureProximityActions::SaveAsDefaults

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.cpp, строка 19 · function

```
void UFractureProximityActions::SaveAsDefaults()
```

AST · строки 19–30

```
21 Объявляет — UFractureToolProximity* ProximityTool = Cast<UFractureToolProximity>(OwnerTool.Get());
22 Объявляет — UFractureModeSettings* ModeSettings = GetMutableDefault<UFractureModeSettings>();
23 Вызывает ModeSettings->Modify()
24 Записывает в ModeSettings->ProximityMethod значение ProximityTool->ProximitySettings->Method
25 Записывает в ModeSettings->ProximityDistanceThreshold значение ProximityTool->ProximitySettings->DistanceThreshold
26 Записывает в ModeSettings->bProximityUseAsConnectionGraph значение ProximityTool->ProximitySettings->bUseAsConnectionGraph
27 Записывает в ModeSettings->ProximityContactThreshold значение ProximityTool->ProximitySettings->ContactThreshold
28 Записывает в ModeSettings->ProximityContactMethod значение ProximityTool->ProximitySettings->ContactMethod
29 Записывает в ModeSettings->ProximityConnectionContactAreaMethod значение ProximityTool->ProximitySettings->ContactAreaMethod
```

<a id="sym-219710"></a>

## UFractureProximityActions::SetFromDefaults

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.cpp, строка 32 · function

```
void UFractureProximityActions::SetFromDefaults()
```

AST · строки 32–44

```
34 Объявляет — UFractureToolProximity* ProximityTool = Cast<UFractureToolProximity>(OwnerTool.Get());
35 Объявляет — const UFractureModeSettings* ModeSettings = GetDefault<UFractureModeSettings>();
36 Записывает в ProximityTool->ProximitySettings->Method значение ModeSettings->ProximityMethod
37 Записывает в ProximityTool->ProximitySettings->DistanceThreshold значение ModeSettings->ProximityDistanceThreshold
38 Записывает в ProximityTool->ProximitySettings->bUseAsConnectionGraph значение ModeSettings->bProximityUseAsConnectionGraph
39 Записывает в ProximityTool->ProximitySettings->ContactThreshold значение ModeSettings->ProximityContactThreshold
40 Записывает в ProximityTool->ProximitySettings->ContactMethod значение ModeSettings->ProximityContactMethod
41 Записывает в ProximityTool->ProximitySettings->ContactAreaMethod значение ModeSettings->ProximityConnectionContactAreaMethod
43 Вызывает ProximityTool->NotifyOfPropertyChangeByTool(this)
```

<a id="sym-219711"></a>

## UFractureToolProximity::UFractureToolProximity

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.cpp, строка 48 · function

```
UFractureToolProximity::UFractureToolProximity(const FObjectInitializer & ObjInit)
```

AST · строки 48–55

```
49 Инициализирует — : Super(ObjInit)
51 Записывает в ProximitySettings значение NewObject<UFractureProximitySettings>(GetTransientPackage(), UFractureProximitySettings::StaticClass())
52 Записывает в ProximitySettings->OwnerTool значение this
53 Записывает в ProximityActions значение NewObject<UFractureProximityActions>(GetTransientPackage(), UFractureProximityActions::StaticClass())
54 Записывает в ProximityActions->OwnerTool значение this
```

<a id="sym-219712"></a>

## UFractureToolProximity::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.cpp, строка 57 · function

```
bool UFractureToolProximity::CanExecute() const
```

AST · строки 57–65

```
59 Если (!IsGeometryCollectionSelected())
61   Возвращает false
64 Возвращает true
```

<a id="sym-219713"></a>

## UFractureToolProximity::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.cpp, строка 67 · function

```
FText UFractureToolProximity::GetDisplayText() const
```

AST · строки 67–70

```
69 Возвращает FText(LOCTEXT("FractureToolProximity", "Update Proximity Generation Settings"))
```

<a id="sym-219714"></a>

## UFractureToolProximity::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.cpp, строка 72 · function

```
FText UFractureToolProximity::GetTooltipText() const
```

AST · строки 72–75

```
74 Возвращает FText(LOCTEXT("FractureToolProximityTooltip", "This tool visualizes and updates settings for proximity (contact) graph generation on the geometry collections"))
```

<a id="sym-219715"></a>

## UFractureToolProximity::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.cpp, строка 77 · function

```
FSlateIcon UFractureToolProximity::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.Proximity". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.Proximity")
```

<a id="sym-219716"></a>

## UFractureToolProximity::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.cpp, строка 82 · function

```
void UFractureToolProximity::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 82–86

```
84 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "Proximity", "Prxmty", "Update (and visualize) the proximity (contact) graph for the bones of geometry collections.", EUserInterfaceActionType::ToggleButton, FInputChord())
85 Записывает в BindingContext->Proximity значение UICommandInfo
```

<a id="sym-219717"></a>

## UFractureToolProximity::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.cpp, строка 88 · function

```
TArray<UObject * > UFractureToolProximity::GetSettingsObjects() const
```

AST · строки 88–94

```
90 Объявляет — TArray<UObject*> Settings;
91 Вызывает Settings.Add(ProximitySettings)
92 Вызывает Settings.Add(ProximityActions)
93 Возвращает Settings
```

<a id="sym-219718"></a>

## UFractureToolProximity::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.cpp, строка 96 · function

```
void UFractureToolProximity::FractureContextChanged()
```

Передаёт управление UpdateVisualizations без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает UpdateVisualizations()
```

<a id="sym-219719"></a>

## UFractureToolProximity::UpdateVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.cpp, строка 101 · function

```
void UFractureToolProximity::UpdateVisualizations()
```

AST · строки 101–172

```
103 Объявляет — TArray<FFractureToolContext> FractureContexts = GetFractureToolContexts();
105 Вызывает ClearVisualizations()
107 Перебор — for (const FFractureToolContext& FractureContext : FractureContexts)
109   Если (FractureContext.GetGeometryCollection())
111     Объявляет — FGeometryCollection& Collection = *FractureContext.GetGeometryCollection();
113     Если (!Collection.HasAttribute("Proximity", FGeometryCollection::GeometryGroup))
115       Переходит к следующей итерации — continue;
117     Объявляет — const TManagedArray<TSet<int32>>& Proximity = Collection.GetAttribute<TSet<int32>>("Proximity", FGeometryCollection::GeometryGroup);
120     Объявляет — int32 CollectionIdx = VisualizedCollections.Add(FractureContext.GetGeometryCollectionComponent());
121     Объявляет — FCollectionVisInfo& Vis = ProximityVisualizations.Emplace_GetRef();
122     Записывает в Vis.CollectionIndex значение CollectionIdx
125     Вызывает Vis.GeoCenters.SetNum(Collection.NumElements(FGeometryCollection::GeometryGroup))
126     Объявляет — TArray<FTransform> GlobalTransformArray;
127     Вызывает GeometryCollectionAlgo::GlobalMatrices(Collection.Transform, Collection.Parent, GlobalTransformArray)
128     Цикл — for (int32 GeoIdx = 0; GeoIdx < Collection.NumElements(FGeometryCollection::GeometryGroup); ++GeoIdx)
130       Объявляет — int32 TransformIdx = Collection.TransformIndex[GeoIdx];
131       Объявляет — FVector BoxCenter = GlobalTransformArray[TransformIdx].TransformPosition(Collection.BoundingBox[GeoIdx].GetCenter());
132       Записывает в Vis.GeoCenters[GeoIdx] значение BoxCenter
136     Объявляет — auto AddEdgesForGeoIdx = [&Proximity, &Vis](int32 GeoIdx, bool bAddAll) { for (int32 GeoNbr : Proximity[GeoIdx]) { if (bAddAll || GeoIdx < GeoNbr) { Vis.ProximityEdges.Add(FEdgeVisInfo{ GeoIdx, GeoNbr }); } } };
146     Если (ProximitySettings->bOnlyShowForSelected)
148       Объявляет — TArray<int32> SelectedRigids;
149       Перебор — for (int32 TransformIdx : FractureContext.GetSelection())
151         Вызывает SelectedRigids.Reset()
152         Вызывает FGeometryCollectionClusteringUtility::GetLeafBones(&Collection, TransformIdx, true, SelectedRigids)
153         Перебор — for (int32 RigidIdx : SelectedRigids)
155           Объявляет — int32 GeoIdx = Collection.TransformToGeometryIndex[RigidIdx];
156           Если (GeoIdx != INDEX_NONE)
158             Вызывает AddEdgesForGeoIdx(GeoIdx, true)
163     Иначе
165       Цикл — for (int32 GeoIdx = 0; GeoIdx < Collection.NumElements(FGeometryCollection::GeometryGroup); ++GeoIdx)
167         Вызывает AddEdgesForGeoIdx(GeoIdx, false)
```

<a id="sym-219720"></a>

## UFractureToolProximity::UpdateVisualizations::__anon15d0f2330102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.cpp, строка 137 · function

```
UFractureToolProximity::UpdateVisualizations::__anon15d0f2330102(int32 GeoIdx, bool bAddAll)
```

Лямбда AST · строки 137–145

```
136 Захват лямбды — [&Proximity, &Vis]
138 Перебор — for (int32 GeoNbr : Proximity[GeoIdx])
140   Если (bAddAll || GeoIdx < GeoNbr)
142     Вызывает Vis.ProximityEdges.Add(FEdgeVisInfo{ GeoIdx, GeoNbr })
```

<a id="sym-219721"></a>

## UFractureToolProximity::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.cpp, строка 174 · function

```
void UFractureToolProximity::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 174–207

```
176 Если (ProximitySettings->bShowProximity)
178   Перебор — for (const FCollectionVisInfo& Vis : ProximityVisualizations)
180     Объявляет — const FGeometryCollection& Collection = *VisualizedCollections[Vis.CollectionIndex]->GetRestCollection()->GetGeometryCollection();
181     Объявляет — const TManagedArray<FVector3f>* ExplodedVectors = Collection.FindAttributeTyped<FVector3f>("ExplodedVector", FGeometryCollection::TransformGroup);
182     Объявляет — auto GetExplodedOffset = [&ExplodedVectors, &Collection](int32 GeoIdx) { return ExplodedVectors ? (FVector)(*ExplodedVectors)[Collection.TransformIndex[GeoIdx]] : FVector::ZeroVector; };
188     Объявляет — const FTransform WorldTransform = VisualizedCollections[Vis.CollectionIndex]->GetComponentTransform();
189     Перебор — for (const FEdgeVisInfo& Edge : Vis.ProximityEdges)
191       Объявляет — FVector P1 = WorldTransform.TransformPosition(Vis.GeoCenters[Edge.A] + GetExplodedOffset(Edge.A));
192       Объявляет — FVector P2 = WorldTransform.TransformPosition(Vis.GeoCenters[Edge.B] + GetExplodedOffset(Edge.B));
193       Вызывает PDI->DrawLine(P1, P2, ProximitySettings->LineColor, SDPG_Foreground, ProximitySettings->LineThickness, 0.001f)
196     Цикл — for (int32 CenterIndex = 0; CenterIndex < Vis.GeoCenters.Num(); CenterIndex++)
199       Если (Collection.SimulationType[Collection.TransformIndex[CenterIndex]] == FGeometryCollection::ESimulationTypes::FST_Rigid)
201         Объявляет — FVector P = WorldTransform.TransformPosition(Vis.GeoCenters[CenterIndex] + GetExplodedOffset(CenterIndex));
202         Вызывает PDI->DrawPoint(P, ProximitySettings->CenterColor, ProximitySettings->CenterSize, SDPG_Foreground)
```

<a id="sym-219722"></a>

## UFractureToolProximity::Render::__anon15d0f2330202

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.cpp, строка 183 · function

```
UFractureToolProximity::Render::__anon15d0f2330202(int32 GeoIdx)
```

Лямбда AST · строки 183–187

```
182 Захват лямбды — [&ExplodedVectors, &Collection]
184 Возвращает ExplodedVectors ? (FVector)(*ExplodedVectors)[Collection.TransformIndex[GeoIdx]] : FVector::ZeroVector
```

<a id="sym-219723"></a>

## UFractureToolProximity::PostEditChangeChainProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.cpp, строка 209 · function

```
void UFractureToolProximity::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 209–215

```
211 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UFractureProximitySettings, bOnlyShowForSelected))
213   Вызывает UpdateVisualizations()
```

<a id="sym-219724"></a>

## UFractureToolProximity::GetFractureToolContexts

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.cpp, строка 217 · function

```
TArray<FFractureToolContext> UFractureToolProximity::GetFractureToolContexts() const
```

AST · строки 217–235

```
219 Объявляет — TArray<FFractureToolContext> Contexts;
220 Объявляет — TSet<UGeometryCollectionComponent*> GeomCompSelection;
221 Вызывает GetSelectedGeometryCollectionComponents(GeomCompSelection)
223 Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeomCompSelection)
225   Если (GeometryCollectionComponent->GetRestCollection())
228     Объявляет — FFractureToolContext FullSelection(GeometryCollectionComponent);
230     Вызывает Contexts.Add(FullSelection)
234 Возвращает Contexts
```

<a id="sym-219725"></a>

## UFractureToolProximity::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.cpp, строка 237 · function

```
int32 UFractureToolProximity::ExecuteFracture(const FFractureToolContext & FractureContext)
```

AST · строки 237–258

```
239 Если (FractureContext.GetGeometryCollection().IsValid())
241   Объявляет — FGeometryCollectionProximityPropertiesInterface::FProximityProperties Properties = FractureContext.GetGeometryCollection()->GetProximityProperties();
243   Записывает в Properties.Method значение ProximitySettings->Method
244   Записывает в Properties.DistanceThreshold значение ProximitySettings->DistanceThreshold
245   Записывает в Properties.bUseAsConnectionGraph значение ProximitySettings->bUseAsConnectionGraph
246   Записывает в Properties.ContactAreaMethod значение ProximitySettings->ContactAreaMethod
247   Записывает в Properties.ContactMethod значение ProximitySettings->ContactMethod
248   Записывает в Properties.RequireContactAmount значение ProximitySettings->ContactThreshold
250   Вызывает FractureContext.GetGeometryCollection()->SetProximityProperties(Properties)
253   Объявляет — FGeometryCollectionProximityUtility ProximityUtility(FractureContext.GetGeometryCollection().Get());
254   Вызывает ProximityUtility.InvalidateProximity()
257 Возвращает INDEX_NONE
```

<a id="sym-219726"></a>

## UFractureToolProximity::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.cpp, строка 260 · function

```
void UFractureToolProximity::Setup(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

Передаёт управление Super::Setup с аргументами InToolkit. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает Super::Setup(InToolkit)
```

<a id="sym-219727"></a>

## UFractureProximitySettings::UFractureProximitySettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.h, строка 21 · function

```
UFractureProximitySettings::UFractureProximitySettings(const FObjectInitializer & ObjInit)
```

AST · строки 21–23

```
22 Инициализирует — : Super(ObjInit)
23 Пустое тело функции.
```

<a id="sym-219728"></a>

## UFractureProximityActions::UFractureProximityActions

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.h, строка 87 · function

```
UFractureProximityActions::UFractureProximityActions(const FObjectInitializer & ObjInit)
```

AST · строки 87–89

```
88 Инициализирует — : Super(ObjInit)
89 Пустое тело функции.
```

<a id="sym-219729"></a>

## UFractureProximityActions::SaveAsDefaults

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.h, строка 93 · prototype

```
void UFractureProximityActions::SaveAsDefaults()
```

[Разбор связанной реализации](symbols-0220.md#sym-219709)

Комментарий исходника

```
Save settings as project defaults, to be used for all new geometry collections
```

<a id="sym-219730"></a>

## UFractureProximityActions::SetFromDefaults

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.h, строка 97 · prototype

```
void UFractureProximityActions::SetFromDefaults()
```

[Разбор связанной реализации](symbols-0220.md#sym-219710)

Комментарий исходника

```
Set settings from current project defaults
```

<a id="sym-219731"></a>

## UFractureToolProximity::UFractureToolProximity

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.h, строка 108 · prototype

```
UFractureToolProximity::UFractureToolProximity(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219711)

<a id="sym-219732"></a>

## UFractureToolProximity::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.h, строка 115 · prototype

```
FText UFractureToolProximity::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219713)

Комментарий исходника

```
This is the Text that will appear on the tool button to execute the tool *
```

<a id="sym-219733"></a>

## UFractureToolProximity::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.h, строка 116 · prototype

```
FText UFractureToolProximity::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219714)

<a id="sym-219734"></a>

## UFractureToolProximity::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.h, строка 118 · function

```
FText UFractureToolProximity::GetApplyText() const
```

AST · строки 118–118

```
118 Возвращает FText(NSLOCTEXT("FractureProximity", "ExecuteProximity", "Update Bone Proximity"))
```

<a id="sym-219735"></a>

## UFractureToolProximity::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.h, строка 119 · prototype

```
FSlateIcon UFractureToolProximity::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219715)

<a id="sym-219736"></a>

## UFractureToolProximity::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.h, строка 120 · prototype

```
void UFractureToolProximity::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219716)

<a id="sym-219737"></a>

## UFractureToolProximity::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.h, строка 121 · prototype

```
TArray<UObject * > UFractureToolProximity::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219717)

<a id="sym-219738"></a>

## UFractureToolProximity::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.h, строка 122 · prototype

```
void UFractureToolProximity::FractureContextChanged()
```

[Разбор связанной реализации](symbols-0220.md#sym-219718)

<a id="sym-219739"></a>

## UFractureToolProximity::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.h, строка 123 · prototype

```
void UFractureToolProximity::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0220.md#sym-219721)

<a id="sym-219740"></a>

## UFractureToolProximity::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.h, строка 125 · prototype

```
int32 UFractureToolProximity::ExecuteFracture(const FFractureToolContext & FractureContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219725)

Комментарий исходника

```
Executes function that generates new geometry. Returns the first new geometry index.
```

<a id="sym-219741"></a>

## UFractureToolProximity::CanExecute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.h, строка 126 · prototype

```
bool UFractureToolProximity::CanExecute() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219712)

<a id="sym-219742"></a>

## UFractureToolProximity::PostEditChangeChainProperty

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.h, строка 127 · prototype

```
void UFractureToolProximity::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0220.md#sym-219723)

<a id="sym-219743"></a>

## UFractureToolProximity::GetUICommandInfo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.h, строка 130 · prototype

```
const TSharedPtr<FUICommandInfo> & UFractureToolProximity::GetUICommandInfo() const
```

Комментарий исходника

```
Gets the UI command info for this command
```

<a id="sym-219744"></a>

## UFractureToolProximity::GetFractureToolContexts

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.h, строка 132 · prototype

```
TArray<FFractureToolContext> UFractureToolProximity::GetFractureToolContexts() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219724)

<a id="sym-219745"></a>

## UFractureToolProximity::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.h, строка 134 · prototype

```
void UFractureToolProximity::Setup(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219726)

<a id="sym-219746"></a>

## UFractureToolProximity::UpdateVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.h, строка 144 · prototype

```
void UFractureToolProximity::UpdateVisualizations()
```

[Разбор связанной реализации](symbols-0220.md#sym-219719)

<a id="sym-219747"></a>

## UFractureToolProximity::ClearVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolProximity.h, строка 145 · function

```
void UFractureToolProximity::ClearVisualizations()
```

AST · строки 145–149

```
147 Вызывает Super::ClearVisualizations()
148 Вызывает ProximityVisualizations.Empty()
```

<a id="sym-219748"></a>

## UFractureToolRadial::UFractureToolRadial

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.cpp, строка 13 · function

```
UFractureToolRadial::UFractureToolRadial(const FObjectInitializer & ObjInit)
```

AST · строки 13–20

```
14 Инициализирует — : Super(ObjInit)
16 Записывает в RadialSettings значение NewObject<UFractureRadialSettings>(GetTransientPackage(), UFractureRadialSettings::StaticClass())
17 Записывает в RadialSettings->OwnerTool значение this
18 Записывает в GizmoSettings значение NewObject<UFractureTransformGizmoSettings>(GetTransientPackage(), UFractureTransformGizmoSettings::StaticClass())
19 Записывает в GizmoSettings->OwnerTool значение this
```

<a id="sym-219749"></a>

## UFractureToolRadial::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.cpp, строка 22 · function

```
void UFractureToolRadial::Setup(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 22–26

```
24 Вызывает Super::Setup(InToolkit)
25 Вызывает GizmoSettings->Setup(this)
```

<a id="sym-219750"></a>

## UFractureToolRadial::Shutdown

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.cpp, строка 29 · function

```
void UFractureToolRadial::Shutdown()
```

AST · строки 29–33

```
31 Вызывает Super::Shutdown()
32 Вызывает GizmoSettings->Shutdown()
```

<a id="sym-219751"></a>

## UFractureToolRadial::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.cpp, строка 35 · function

```
FText UFractureToolRadial::GetDisplayText() const
```

AST · строки 35–38

```
37 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolRadial", "Radial Voronoi Fracture"))
```

<a id="sym-219752"></a>

## UFractureToolRadial::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.cpp, строка 40 · function

```
FText UFractureToolRadial::GetTooltipText() const
```

AST · строки 40–43

```
42 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolRadialTooltip", "Radial Voronoi Fracture create a radial distribution of Voronoi cells from a center point (for example, a wrecking ball crashing into a wall).  Click the Fracture Button to commit the fracture to the geometry collection."))
```

<a id="sym-219753"></a>

## UFractureToolRadial::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.cpp, строка 45 · function

```
FSlateIcon UFractureToolRadial::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.Radial". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.Radial")
```

<a id="sym-219754"></a>

## UFractureToolRadial::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.cpp, строка 50 · function

```
void UFractureToolRadial::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 50–54

```
52 Вызывает UI_COMMAND_EXT( BindingContext, UICommandInfo, "Radial", "Radial", "Fracture using a Voronoi diagram with a circular pattern emanating from a center point.", EUserInterfaceActionType::ToggleButton, FInputChord() )
53 Записывает в BindingContext->Radial значение UICommandInfo
```

<a id="sym-219755"></a>

## UFractureToolRadial::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.cpp, строка 56 · function

```
TArray<UObject * > UFractureToolRadial::GetSettingsObjects() const
```

AST · строки 56–64

```
58 Объявляет — TArray<UObject*> Settings;
59 Вызывает Settings.Add(RadialSettings)
60 Вызывает Settings.Add(GizmoSettings)
61 Вызывает Settings.Add(CutterSettings)
62 Вызывает Settings.Add(CollisionSettings)
63 Возвращает Settings
```

<a id="sym-219756"></a>

## UFractureToolRadial::GenerateVoronoiSites

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.cpp, строка 66 · function

```
void UFractureToolRadial::GenerateVoronoiSites(const FFractureToolContext & Context,TArray<FVector> & Sites)
```

AST · строки 66–165

```
68 Объявляет — const FVector::FReal AngularStep = 2 * PI / RadialSettings->AngularSteps;
70 Объявляет — FBox Bounds = Context.GetWorldBounds();
71 Объявляет — FVector Center(Bounds.GetCenter() + RadialSettings->Center);
73 Объявляет — FRandomStream RandStream(Context.GetSeed());
74 Объявляет — FVector UpVector(RadialSettings->Normal);
75 Вызывает UpVector.Normalize()
76 Объявляет — FVector BasisX, BasisY;
77 Вызывает UpVector.FindBestAxisVectors(BasisX, BasisY)
79 Если (GizmoSettings->IsGizmoEnabled())
81   Объявляет — const FTransform& Transform = GizmoSettings->GetTransform();
82   Записывает в UpVector значение Transform.GetUnitAxis(EAxis::Z)
83   Записывает в BasisX значение Transform.GetUnitAxis(EAxis::X)
84   Записывает в BasisY значение Transform.GetUnitAxis(EAxis::Y)
85   Записывает в Center значение Transform.GetTranslation()
89 Объявляет — TArray<FVector::FReal> AngleStepOffsets;
90 Вызывает AngleStepOffsets.SetNumUninitialized(RadialSettings->AngularSteps)
91 Цикл — for (int32 AngleIdx = 0; AngleIdx < RadialSettings->AngularSteps; ++AngleIdx)
93   Записывает в AngleStepOffsets[AngleIdx] значение FMath::DegreesToRadians(RandStream.FRandRange(-1, 1) * RadialSettings->AngularNoise)
97 Объявляет — TArray<FVector::FReal> RadialPositions;
98 Вызывает RadialPositions.SetNumUninitialized(RadialSettings->RadialSteps)
99 Объявляет — FVector::FReal StepOffset = 0;
100 Цикл — for (int32 RadIdx = 0; RadIdx < RadialSettings->RadialSteps; ++RadIdx)
102   Объявляет — FVector::FReal RadialPos = FMath::Pow(RadIdx + 1, RadialSettings->RadialStepExponent) + StepOffset;
103   Если (RadIdx == 0)
108     Обновляет RadialPos операцией *= с .5
109     Записывает в StepOffset значение -RadialPos
112   Записывает в RadialPositions[RadIdx] значение RadialPos
115 Объявляет — FVector::FReal RadialPosNorm = RadialSettings->Radius / RadialPositions.Last();
116 Перебор — for (FVector::FReal& RadialPos : RadialPositions)
118   Записывает в RadialPos значение RadialPos * RadialPosNorm
121 Цикл — for (int32 RadIdx = 0; RadIdx < RadialSettings->RadialSteps; ++RadIdx)
123   Объявляет — FVector::FReal& RadialPos = RadialPositions[RadIdx];
125   Обновляет RadialPos операцией += с RandStream.FRandRange(-FMath::Min(RadialPos, RadialSettings->RadialNoise), RadialSettings->RadialNoise)
128 Вызывает RadialPositions.Sort()
130 Объявляет — FVector::FReal LastRadialPos = 0;
131 Цикл — for (int32 RadIdx = 0; RadIdx < RadialSettings->RadialSteps; ++RadIdx)
133   Объявляет — FVector::FReal MinStep = RadialSettings->RadialMinStep;
134   Если (RadIdx == 0)
136     Обновляет MinStep операцией *= с .5
138   Если (RadialPositions[RadIdx] - LastRadialPos < MinStep)
140     Записывает в RadialPositions[RadIdx] значение LastRadialPos + MinStep
142   Записывает в LastRadialPos значение RadialPositions[RadIdx]
147 Объявляет — float MinRadialVariability = RadialSettings->Radius > 1.f ? .0001f : 0.f;
148 Объявляет — float UseRadialVariability = FMath::Max(MinRadialVariability, RadialSettings->RadialVariability);
151 Цикл — for (int32 ii = 0; ii < RadialSettings->RadialSteps; ++ii)
153   Объявляет — FVector::FReal Len = RadialPositions[ii];
154   Объявляет — FVector::FReal Angle = FMath::DegreesToRadians(RadialSettings->AngleOffset);
155   Цикл — for (int32 kk = 0; kk < RadialSettings->AngularSteps; ++kk, Angle += AngularStep)
158     Объявляет — FVector::FReal UseAngle = Angle + AngleStepOffsets[kk] + FMath::DegreesToRadians(RandStream.FRand() * RadialSettings->AngularVariability);
160     Объявляет — FVector::FReal UseRadius = Len + FVector::FReal(RandStream.FRand() * UseRadialVariability);
161     Объявляет — FVector RotatingOffset = UseRadius * (FMath::Cos(UseAngle) * BasisX + FMath::Sin(UseAngle) * BasisY);
162     Вызывает Sites.Emplace(Center + RotatingOffset + UpVector * (RandStream.FRandRange(-1, 1) * RadialSettings->AxialVariability))
```

<a id="sym-219757"></a>

## UFractureToolRadial::SelectedBonesChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.cpp, строка 167 · function

```
void UFractureToolRadial::SelectedBonesChanged()
```

AST · строки 167–171

```
169 Вызывает GizmoSettings->ResetGizmo()
170 Вызывает Super::SelectedBonesChanged()
```

<a id="sym-219758"></a>

## UFractureRadialSettings::UFractureRadialSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.h, строка 18 · function

```
UFractureRadialSettings::UFractureRadialSettings(const FObjectInitializer & ObjInit)
```

AST · строки 18–22

```
19 Инициализирует — : Super(ObjInit) , Center(FVector(0, 0, 0)) , Normal(FVector(0, 0, 1))
22 Пустое тело функции.
```

<a id="sym-219759"></a>

## UFractureToolRadial::UFractureToolRadial

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.h, строка 88 · prototype

```
UFractureToolRadial::UFractureToolRadial(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219748)

<a id="sym-219760"></a>

## UFractureToolRadial::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.h, строка 91 · prototype

```
FText UFractureToolRadial::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219751)

Комментарий исходника

```
UFractureTool Interface
```

<a id="sym-219761"></a>

## UFractureToolRadial::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.h, строка 92 · prototype

```
FText UFractureToolRadial::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219752)

<a id="sym-219762"></a>

## UFractureToolRadial::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.h, строка 93 · prototype

```
FSlateIcon UFractureToolRadial::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219753)

<a id="sym-219763"></a>

## UFractureToolRadial::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.h, строка 94 · prototype

```
TArray<UObject * > UFractureToolRadial::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219755)

<a id="sym-219764"></a>

## UFractureToolRadial::SelectedBonesChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.h, строка 95 · prototype

```
void UFractureToolRadial::SelectedBonesChanged()
```

[Разбор связанной реализации](symbols-0220.md#sym-219757)

<a id="sym-219765"></a>

## UFractureToolRadial::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.h, строка 97 · prototype

```
void UFractureToolRadial::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219754)

<a id="sym-219766"></a>

## UFractureToolRadial::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.h, строка 106 · prototype

```
void UFractureToolRadial::Setup(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219749)

<a id="sym-219767"></a>

## UFractureToolRadial::Shutdown

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.h, строка 107 · prototype

```
void UFractureToolRadial::Shutdown()
```

[Разбор связанной реализации](symbols-0220.md#sym-219750)

<a id="sym-219768"></a>

## UFractureToolRadial::UpdateUseGizmo

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.h, строка 109 · function

```
void UFractureToolRadial::UpdateUseGizmo(bool bUseGizmo)
```

AST · строки 109–114

```
111 Вызывает Super::UpdateUseGizmo(bUseGizmo)
112 Записывает в RadialSettings->bPositionedByGizmo значение bUseGizmo
113 Вызывает NotifyOfPropertyChangeByTool(RadialSettings)
```

<a id="sym-219769"></a>

## UFractureToolRadial::GenerateVoronoiSites

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRadial.h, строка 117 · prototype

```
void UFractureToolRadial::GenerateVoronoiSites(const FFractureToolContext & Context,TArray<FVector> & Sites)
```

[Разбор связанной реализации](symbols-0220.md#sym-219756)

<a id="sym-219770"></a>

## UFractureToolRecomputeNormals::UFractureToolRecomputeNormals

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.cpp, строка 17 · function

```
UFractureToolRecomputeNormals::UFractureToolRecomputeNormals(const FObjectInitializer & ObjInit)
```

AST · строки 17–22

```
18 Инициализирует — : Super(ObjInit)
20 Записывает в NormalsSettings значение NewObject<UFractureRecomputeNormalsSettings>(GetTransientPackage(), UFractureRecomputeNormalsSettings::StaticClass())
21 Записывает в NormalsSettings->OwnerTool значение this
```

<a id="sym-219771"></a>

## UFractureToolRecomputeNormals::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.cpp, строка 24 · function

```
FText UFractureToolRecomputeNormals::GetDisplayText() const
```

AST · строки 24–27

```
26 Возвращает FText(LOCTEXT("FractureToolRecomputeNormals", "Recompute Normals and Tangents"))
```

<a id="sym-219772"></a>

## UFractureToolRecomputeNormals::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.cpp, строка 29 · function

```
FText UFractureToolRecomputeNormals::GetTooltipText() const
```

AST · строки 29–32

```
31 Возвращает FText(LOCTEXT("FractureToolRecomputeNormalsTooltip", "The Recompute Normals tool recompute normals and tangents for selected geometry."))
```

<a id="sym-219773"></a>

## UFractureToolRecomputeNormals::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.cpp, строка 34 · function

```
FSlateIcon UFractureToolRecomputeNormals::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.RecomputeNormals". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.RecomputeNormals")
```

<a id="sym-219774"></a>

## UFractureToolRecomputeNormals::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.cpp, строка 39 · function

```
void UFractureToolRecomputeNormals::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 39–43

```
41 Вызывает UI_COMMAND_EXT( BindingContext, UICommandInfo, "RecomputeNormals", "Normals", "Recompute (and visualize) normals and tangents.", EUserInterfaceActionType::ToggleButton, FInputChord() )
42 Записывает в BindingContext->RecomputeNormals значение UICommandInfo
```

<a id="sym-219775"></a>

## UFractureToolRecomputeNormals::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.cpp, строка 45 · function

```
void UFractureToolRecomputeNormals::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 45–66

```
47 Если (NormalsSettings->bShowTangents || NormalsSettings->bShowNormals)
49   Вызывает EnumerateVisualizationMapping(PointsMappings, DisplayVertices.Num(), [&](int32 Idx, FVector ExplodedVector) { FVector Point = DisplayVertices[Idx] + ExplodedVector; FVector Normal = DisplayNormals[Idx] * NormalsSettings->Length; FVector TanU = DisplayTanUs[Idx] * NormalsSettings->Length; FVector TanV = DisplayTanVs[Idx] * NormalsSettings->Length; if (NormalsSettings->bShowNormals) { PDI->DrawLine(Point, Point + Normal, FLinearColor::Red, SDPG_Foreground); } if (NormalsSettings->bShowTangents) { PDI->DrawLine(Point, Point + TanU, FLinearColor::Green, SDPG_Foreground); PDI->DrawLine(Point, Point + TanV, FLinearColor::Blue, SDPG_Foreground); } })
```

<a id="sym-219776"></a>

## UFractureToolRecomputeNormals::Render::__anon409bf4ee0102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.cpp, строка 50 · function

```
UFractureToolRecomputeNormals::Render::__anon409bf4ee0102(int32 Idx, FVector ExplodedVector)
```

Лямбда AST · строки 50–64

```
49 Захват лямбды — [&]
51 Объявляет — FVector Point = DisplayVertices[Idx] + ExplodedVector;
52 Объявляет — FVector Normal = DisplayNormals[Idx] * NormalsSettings->Length;
53 Объявляет — FVector TanU = DisplayTanUs[Idx] * NormalsSettings->Length;
54 Объявляет — FVector TanV = DisplayTanVs[Idx] * NormalsSettings->Length;
55 Если (NormalsSettings->bShowNormals)
57   Вызывает PDI->DrawLine(Point, Point + Normal, FLinearColor::Red, SDPG_Foreground)
59 Если (NormalsSettings->bShowTangents)
61   Вызывает PDI->DrawLine(Point, Point + TanU, FLinearColor::Green, SDPG_Foreground)
62   Вызывает PDI->DrawLine(Point, Point + TanV, FLinearColor::Blue, SDPG_Foreground)
```

<a id="sym-219777"></a>

## UFractureToolRecomputeNormals::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.cpp, строка 68 · function

```
TArray<UObject * > UFractureToolRecomputeNormals::GetSettingsObjects() const
```

AST · строки 68–73

```
70 Объявляет — TArray<UObject*> Settings;
71 Вызывает Settings.Add(NormalsSettings)
72 Возвращает Settings
```

<a id="sym-219778"></a>

## UFractureToolRecomputeNormals::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.cpp, строка 76 · function

```
void UFractureToolRecomputeNormals::FractureContextChanged()
```

AST · строки 76–131

```
78 Объявляет — TArray<FFractureToolContext> FractureContexts = GetFractureToolContexts();
80 Вызывает ClearVisualizations()
82 Перебор — for (const FFractureToolContext& FractureContext : FractureContexts)
84   Объявляет — FGeometryCollection& Collection = *FractureContext.GetGeometryCollection();
87   Объявляет — FTransform OuterTransform = FractureContext.GetTransform();
88   Перебор — for (int32 TransformIdx : FractureContext.GetSelection())
90     Объявляет — int32 CollectionIdx = VisualizedCollections.Add(FractureContext.GetGeometryCollectionComponent());
91     Вызывает PointsMappings.AddMapping(CollectionIdx, TransformIdx, DisplayVertices.Num())
93     Объявляет — FTransform InnerTransform = GeometryCollectionAlgo::GlobalMatrix(Collection.Transform, Collection.Parent, TransformIdx);
94     Объявляет — FTransform CombinedTransform = InnerTransform * OuterTransform;
95     Объявляет — int32 GeometryIdx = Collection.TransformToGeometryIndex[TransformIdx];
96     Если (GeometryIdx > -1)
98       Объявляет — TArray<bool> ShowVerts;
99       Объявляет — int32 VertStart = Collection.VertexStart[GeometryIdx];
100       Объявляет — int32 VertCount = Collection.VertexCount[GeometryIdx];
101       Объявляет — int32 FaceStart = Collection.FaceStart[GeometryIdx];
102       Объявляет — int32 FaceCount = Collection.FaceCount[GeometryIdx];
103       Объявляет — bool bShowAll = !NormalsSettings->bOnlyInternalSurfaces;
104       Вызывает ShowVerts.Init(bShowAll, VertCount)
105       Если (!bShowAll)
107         Цикл — for (int FIdx = FaceStart; FIdx < FaceStart + FaceCount; FIdx++)
109           Если (Collection.Visible[FIdx] && Collection.Internal[FIdx])
111             Объявляет — FIntVector Face = Collection.Indices[FIdx];
112             Записывает в ShowVerts[Face.X - VertStart] значение true
113             Записывает в ShowVerts[Face.Y - VertStart] значение true
114             Записывает в ShowVerts[Face.Z - VertStart] значение true
118       Цикл — for (int32 VIdx = VertStart; VIdx < VertStart + VertCount; VIdx++)
120         Если (ShowVerts[VIdx - VertStart])
122           Вызывает DisplayVertices.Add(CombinedTransform.TransformPosition((FVector)Collection.Vertex[VIdx]))
123           Вызывает DisplayNormals.Add(CombinedTransform.TransformVectorNoScale((FVector)Collection.Normal[VIdx]))
124           Вызывает DisplayTanUs.Add(CombinedTransform.TransformVectorNoScale((FVector)Collection.TangentU[VIdx]))
125           Вызывает DisplayTanVs.Add(CombinedTransform.TransformVectorNoScale((FVector)Collection.TangentV[VIdx]))
```

<a id="sym-219779"></a>

## UFractureToolRecomputeNormals::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.cpp, строка 133 · function

```
int32 UFractureToolRecomputeNormals::ExecuteFracture(const FFractureToolContext & FractureContext)
```

AST · строки 133–144

```
135 Если (FractureContext.IsValid())
137   Объявляет — const UFractureCollisionSettings* LocalCutSettings = CollisionSettings;
139   Объявляет — bool bOnlyInternalFaces = true;
140   Вызывает RecomputeNormalsAndTangents(NormalsSettings->bOnlyTangents, NormalsSettings->bRecomputeSharpEdges, NormalsSettings->SharpEdgeAngleThreshold, *FractureContext.GetGeometryCollection(), FractureContext.GetSelection(), NormalsSettings->bOnlyInternalSurfaces)
143 Возвращает INDEX_NONE
```

<a id="sym-219780"></a>

## UFractureRecomputeNormalsSettings::UFractureRecomputeNormalsSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.h, строка 20 · function

```
UFractureRecomputeNormalsSettings::UFractureRecomputeNormalsSettings(const FObjectInitializer & ObjInit)
```

AST · строки 20–22

```
21 Инициализирует — : Super(ObjInit)
22 Пустое тело функции.
```

<a id="sym-219781"></a>

## UFractureToolRecomputeNormals::UFractureToolRecomputeNormals

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.h, строка 61 · prototype

```
UFractureToolRecomputeNormals::UFractureToolRecomputeNormals(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219770)

<a id="sym-219782"></a>

## UFractureToolRecomputeNormals::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.h, строка 64 · prototype

```
FText UFractureToolRecomputeNormals::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219771)

Комментарий исходника

```
UFractureTool Interface
```

<a id="sym-219783"></a>

## UFractureToolRecomputeNormals::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.h, строка 65 · prototype

```
FText UFractureToolRecomputeNormals::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219772)

<a id="sym-219784"></a>

## UFractureToolRecomputeNormals::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.h, строка 66 · prototype

```
FSlateIcon UFractureToolRecomputeNormals::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219773)

<a id="sym-219785"></a>

## UFractureToolRecomputeNormals::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.h, строка 68 · function

```
FText UFractureToolRecomputeNormals::GetApplyText() const
```

AST · строки 68–68

```
68 Возвращает FText(NSLOCTEXT("FractureRecomputeNormals", "ExecuteRecomputeNormals", "Recompute"))
```

<a id="sym-219786"></a>

## UFractureToolRecomputeNormals::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.h, строка 70 · prototype

```
void UFractureToolRecomputeNormals::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0220.md#sym-219775)

<a id="sym-219787"></a>

## UFractureToolRecomputeNormals::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.h, строка 72 · prototype

```
void UFractureToolRecomputeNormals::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219774)

<a id="sym-219788"></a>

## UFractureToolRecomputeNormals::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.h, строка 74 · prototype

```
TArray<UObject * > UFractureToolRecomputeNormals::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219777)

<a id="sym-219789"></a>

## UFractureToolRecomputeNormals::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.h, строка 76 · prototype

```
void UFractureToolRecomputeNormals::FractureContextChanged()
```

[Разбор связанной реализации](symbols-0220.md#sym-219778)

<a id="sym-219790"></a>

## UFractureToolRecomputeNormals::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.h, строка 77 · prototype

```
int32 UFractureToolRecomputeNormals::ExecuteFracture(const FFractureToolContext & FractureContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219779)

<a id="sym-219791"></a>

## UFractureToolRecomputeNormals::ExecuteUpdatesShape

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.h, строка 78 · function

```
bool UFractureToolRecomputeNormals::ExecuteUpdatesShape() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–81

```
80 Возвращает false
```

<a id="sym-219792"></a>

## UFractureToolRecomputeNormals::ClearVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolRecomputeNormals.h, строка 87 · function

```
void UFractureToolRecomputeNormals::ClearVisualizations()
```

AST · строки 87–95

```
89 Вызывает Super::ClearVisualizations()
90 Вызывает DisplayVertices.Empty()
91 Вызывает DisplayNormals.Empty()
92 Вызывает DisplayTanUs.Empty()
93 Вызывает DisplayTanVs.Empty()
94 Вызывает PointsMappings.Empty()
```

<a id="sym-219793"></a>

## UFractureToolResample::UFractureToolResample

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.cpp, строка 17 · function

```
UFractureToolResample::UFractureToolResample(const FObjectInitializer & ObjInit)
```

AST · строки 17–22

```
18 Инициализирует — : Super(ObjInit)
20 Записывает в ResampleSettings значение NewObject<UFractureResampleSettings>(GetTransientPackage(), UFractureResampleSettings::StaticClass())
21 Записывает в ResampleSettings->OwnerTool значение this
```

<a id="sym-219794"></a>

## UFractureToolResample::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.cpp, строка 24 · function

```
FText UFractureToolResample::GetDisplayText() const
```

AST · строки 24–27

```
26 Возвращает FText(NSLOCTEXT("Resample", "FractureToolResample", "Update Collision Samples"))
```

<a id="sym-219795"></a>

## UFractureToolResample::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.cpp, строка 29 · function

```
FText UFractureToolResample::GetTooltipText() const
```

AST · строки 29–32

```
31 Возвращает FText(NSLOCTEXT("Resample", "FractureToolResampleTooltip", "Resample to add collision particles in large flat regions that otherwise might have poor collision response."))
```

<a id="sym-219796"></a>

## UFractureToolResample::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.cpp, строка 34 · function

```
FSlateIcon UFractureToolResample::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.Resample". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.Resample")
```

<a id="sym-219797"></a>

## UFractureToolResample::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.cpp, строка 39 · function

```
void UFractureToolResample::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 39–43

```
41 Вызывает UI_COMMAND_EXT( BindingContext, UICommandInfo, "Resample", "Resmpl", "Resample to add collision particles in large flat regions that otherwise might have poor collision response. Only useful to help improve Particle-Implicit collisions.", EUserInterfaceActionType::ToggleButton, FInputChord() )
42 Записывает в BindingContext->Resample значение UICommandInfo
```

<a id="sym-219798"></a>

## UFractureToolResample::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.cpp, строка 45 · function

```
void UFractureToolResample::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 45–52

```
47 Вызывает EnumerateVisualizationMapping(PointsMappings, GeneratedPoints.Num(), [&](int32 Idx, FVector ExplodedVector) { FVector Point = GeneratedPoints[Idx]; PDI->DrawPoint(Point + ExplodedVector, FLinearColor(1,0,1), 4.f, SDPG_Foreground); })
```

<a id="sym-219799"></a>

## UFractureToolResample::Render::__anon4fb3c0170102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.cpp, строка 48 · function

```
UFractureToolResample::Render::__anon4fb3c0170102(int32 Idx, FVector ExplodedVector)
```

Лямбда AST · строки 48–51

```
47 Захват лямбды — [&]
49 Объявляет — FVector Point = GeneratedPoints[Idx];
50 Вызывает PDI->DrawPoint(Point + ExplodedVector, FLinearColor(1,0,1), 4.f, SDPG_Foreground)
```

<a id="sym-219800"></a>

## UFractureToolResample::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.cpp, строка 54 · function

```
TArray<UObject * > UFractureToolResample::GetSettingsObjects() const
```

AST · строки 54–60

```
56 Объявляет — TArray<UObject*> Settings;
57 Вызывает Settings.Add(CollisionSettings)
58 Вызывает Settings.Add(ResampleSettings)
59 Возвращает Settings
```

<a id="sym-219801"></a>

## UFractureToolResample::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.cpp, строка 63 · function

```
void UFractureToolResample::FractureContextChanged()
```

AST · строки 63–103

```
65 Вызывает UpdateDefaultRandomSeed()
66 Объявляет — TArray<FFractureToolContext> FractureContexts = GetFractureToolContexts();
68 Вызывает ClearVisualizations()
70 Перебор — for (const FFractureToolContext& FractureContext : FractureContexts)
72   Объявляет — FGeometryCollection& Collection = *FractureContext.GetGeometryCollection();
75   Объявляет — FTransform OuterTransform = FractureContext.GetTransform();
76   Перебор — for (int32 TransformIdx : FractureContext.GetSelection())
78     Объявляет — int32 CollectionIdx = VisualizedCollections.Add(FractureContext.GetGeometryCollectionComponent());
79     Вызывает PointsMappings.AddMapping(CollectionIdx, TransformIdx, GeneratedPoints.Num())
81     Объявляет — FTransform InnerTransform = GeometryCollectionAlgo::GlobalMatrix(Collection.Transform, Collection.Parent, TransformIdx);
82     Объявляет — FTransform CombinedTransform = InnerTransform * OuterTransform;
83     Объявляет — int32 GeometryIdx = Collection.TransformToGeometryIndex[TransformIdx];
84     Объявляет — int32 VertStart = Collection.VertexStart[GeometryIdx];
85     Объявляет — int32 VertEnd = VertStart + Collection.VertexCount[GeometryIdx];
86     Объявляет — int32 FaceStart = Collection.FaceStart[GeometryIdx];
87     Объявляет — int32 FaceEnd = FaceStart + Collection.FaceCount[GeometryIdx];
89     Если (ResampleSettings->bOnlyShowAddedPoints)
91       Цикл — for (int32 FIdx = FaceStart; FIdx < FaceEnd; FIdx++)
93         Объявляет — FIntVector Face = Collection.Indices[FIdx];
94         Записывает в VertStart значение FMath::Max(VertStart, Face.GetMax() + 1)
97     Цикл — for (int32 VIdx = VertStart; VIdx < VertEnd; VIdx++)
99       Вызывает GeneratedPoints.Add(CombinedTransform.TransformPosition((FVector)Collection.Vertex[VIdx]))
```

<a id="sym-219802"></a>

## UFractureToolResample::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.cpp, строка 105 · function

```
int32 UFractureToolResample::ExecuteFracture(const FFractureToolContext & FractureContext)
```

AST · строки 105–113

```
107 Если (FractureContext.IsValid())
109   Возвращает AddCollisionSampleVertices(CollisionSettings->GetPointSpacing(), *FractureContext.GetGeometryCollection(), FractureContext.GetSelection())
112 Возвращает INDEX_NONE
```

<a id="sym-219803"></a>

## UFractureResampleSettings::UFractureResampleSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.h, строка 20 · function

```
UFractureResampleSettings::UFractureResampleSettings(const FObjectInitializer & ObjInit)
```

AST · строки 20–22

```
21 Инициализирует — : Super(ObjInit)
22 Пустое тело функции.
```

<a id="sym-219804"></a>

## UFractureToolResample::UFractureToolResample

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.h, строка 37 · prototype

```
UFractureToolResample::UFractureToolResample(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219793)

<a id="sym-219805"></a>

## UFractureToolResample::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.h, строка 40 · prototype

```
FText UFractureToolResample::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219794)

Комментарий исходника

```
UFractureTool Interface
```

<a id="sym-219806"></a>

## UFractureToolResample::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.h, строка 41 · prototype

```
FText UFractureToolResample::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219795)

<a id="sym-219807"></a>

## UFractureToolResample::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.h, строка 42 · prototype

```
FSlateIcon UFractureToolResample::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219796)

<a id="sym-219808"></a>

## UFractureToolResample::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.h, строка 44 · function

```
FText UFractureToolResample::GetApplyText() const
```

AST · строки 44–44

```
44 Возвращает FText(NSLOCTEXT("Resample", "ExecuteResample", "Resample"))
```

<a id="sym-219809"></a>

## UFractureToolResample::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.h, строка 46 · prototype

```
void UFractureToolResample::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0220.md#sym-219798)

<a id="sym-219810"></a>

## UFractureToolResample::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.h, строка 48 · prototype

```
void UFractureToolResample::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219797)

<a id="sym-219811"></a>

## UFractureToolResample::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.h, строка 50 · prototype

```
TArray<UObject * > UFractureToolResample::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219800)

<a id="sym-219812"></a>

## UFractureToolResample::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.h, строка 52 · prototype

```
void UFractureToolResample::FractureContextChanged()
```

[Разбор связанной реализации](symbols-0220.md#sym-219801)

<a id="sym-219813"></a>

## UFractureToolResample::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.h, строка 53 · prototype

```
int32 UFractureToolResample::ExecuteFracture(const FFractureToolContext & FractureContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219802)

<a id="sym-219814"></a>

## UFractureToolResample::ExecuteUpdatesShape

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.h, строка 54 · function

```
bool UFractureToolResample::ExecuteUpdatesShape() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–57

```
56 Возвращает false
```

<a id="sym-219815"></a>

## UFractureToolResample::ClearVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolResample.h, строка 60 · function

```
void UFractureToolResample::ClearVisualizations()
```

AST · строки 60–65

```
62 Вызывает Super::ClearVisualizations()
63 Вызывает GeneratedPoints.Empty()
64 Вызывает PointsMappings.Empty()
```

<a id="sym-219816"></a>

## UE::FractureToolSelectionInternal::IsGeometryCollectionSelected

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 33 · function

```
bool UE::FractureToolSelectionInternal::IsGeometryCollectionSelected()
```

AST · строки 33–49

```
35 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
37   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
39     Объявляет — AActor* Actor = Cast<AActor>(*Iter);
40     Объявляет — TArray<UGeometryCollectionComponent*, TInlineAllocator<1>> GeometryComponents;
41     Вызывает Actor->GetComponents(GeometryComponents)
42     Если (GeometryComponents.Num() > 0)
44       Возвращает true
48 Возвращает false
```

<a id="sym-219817"></a>

## UFractureToolSelection::UFractureToolSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 53 · function

```
UFractureToolSelection::UFractureToolSelection(const FObjectInitializer & ObjInit)
```

AST · строки 53–58

```
54 Инициализирует — : Super(ObjInit)
56 Записывает в SelectionSettings значение NewObject<UFractureSelectionSettings>(GetTransientPackage(), UFractureSelectionSettings::StaticClass())
57 Записывает в SelectionSettings->OwnerTool значение this
```

<a id="sym-219818"></a>

## UFractureToolSelection::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 60 · function

```
FText UFractureToolSelection::GetDisplayText() const
```

AST · строки 60–63

```
62 Возвращает FText(NSLOCTEXT("FractureSelection", "FractureToolSelection", "Interactive Selection Tool"))
```

<a id="sym-219819"></a>

## UFractureToolSelection::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 65 · function

```
FText UFractureToolSelection::GetTooltipText() const
```

AST · строки 65–68

```
67 Возвращает FText(NSLOCTEXT("FractureSelection", "FractureToolSelectionTooltip", "The interactive selection mode provides useful options to help select bones."))
```

<a id="sym-219820"></a>

## UFractureToolSelection::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 70 · function

```
FSlateIcon UFractureToolSelection::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.SelectCustom". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.SelectCustom")
```

<a id="sym-219821"></a>

## UFractureToolSelection::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 75 · function

```
void UFractureToolSelection::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 75–79

```
77 Вызывает UI_COMMAND_EXT( BindingContext, UICommandInfo, "SelectCustom", "Intrctve", "The interactive selection mode provides useful options to help select bones.", EUserInterfaceActionType::ToggleButton, FInputChord() )
78 Записывает в BindingContext->SelectCustom значение UICommandInfo
```

<a id="sym-219822"></a>

## UFractureToolSelection::CreateRectangleSelectionBehavior

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 81 · function

```
void UFractureToolSelection::CreateRectangleSelectionBehavior()
```

AST · строки 81–112

```
83 Объявляет — UFractureEditorMode* Mode = Cast<UFractureEditorMode>(GLevelEditorModeTools().GetActiveScriptableMode(UFractureEditorMode::EM_FractureEditorModeId));
84 Если (!Mode)
86   Завершает вызов без значения
90 Записывает в SelectionBehaviorSet значение NewObject<UInputBehaviorSet>()
91 Записывает в SelectionBehaviorSource значение NewObject<ULocalInputBehaviorSource>()
92 Записывает в SelectionBehaviorSource->GetInputBehaviorsFunc значение [this]() { return SelectionBehaviorSet; }
94 Записывает в RectangleMarqueeManager значение NewObject<URectangleMarqueeManager>()
95 Записывает в RectangleMarqueeManager->bUseExternalClickDragBehavior значение true
96 Вызывает RectangleMarqueeManager->Setup([this](UInputBehavior* Behavior, void* Source) { SelectionBehaviorSet->Add(Behavior, Source); })
100 Вызывает RectangleMarqueeManager->OnDragRectangleStarted.AddUObject(this, &UFractureToolSelection::OnDragRectangleStarted)
101 Вызывает RectangleMarqueeManager->OnDragRectangleChanged.AddUObject(this, &UFractureToolSelection::OnDragRectangleChanged)
102 Вызывает RectangleMarqueeManager->OnDragRectangleFinished.AddUObject(this, &UFractureToolSelection::OnDragRectangleFinished)
104 Объявляет — USingleClickOrDragInputBehavior* ClickOrDragBehavior = NewObject<USingleClickOrDragInputBehavior>();
105 Вызывает ClickOrDragBehavior->Initialize(this, RectangleMarqueeManager)
106 Вызывает ClickOrDragBehavior->Modifiers.RegisterModifier(ShiftModifierID, FInputDeviceState::IsShiftKeyDown)
107 Вызывает ClickOrDragBehavior->Modifiers.RegisterModifier(CtrlModifierID, FInputDeviceState::IsCtrlKeyDown)
108 Вызывает SelectionBehaviorSet->Add(ClickOrDragBehavior, this)
110 Записывает в UsedToolsContext значение Mode->GetInteractiveToolsContext()
111 Вызывает UsedToolsContext->InputRouter->RegisterSource(SelectionBehaviorSource)
```

<a id="sym-219823"></a>

## UFractureToolSelection::CreateRectangleSelectionBehavior::__anon5924bf040102

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 92 · function

```
UFractureToolSelection::CreateRectangleSelectionBehavior::__anon5924bf040102()
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [this]
92 Возвращает SelectionBehaviorSet
```

<a id="sym-219824"></a>

## UFractureToolSelection::CreateRectangleSelectionBehavior::__anon5924bf040202

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 97 · function

```
UFractureToolSelection::CreateRectangleSelectionBehavior::__anon5924bf040202(UInputBehavior* Behavior, void* Source)
```

Лямбда AST · строки 97–99

```
96 Захват лямбды — [this]
98 Вызывает SelectionBehaviorSet->Add(Behavior, Source)
```

<a id="sym-219825"></a>

## UFractureToolSelection::DestroyRectangleSelectionBehavior

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 114 · function

```
void UFractureToolSelection::DestroyRectangleSelectionBehavior()
```

AST · строки 114–125

```
116 Если (SelectionBehaviorSource && UsedToolsContext)
118   Вызывает UsedToolsContext->InputRouter->DeregisterSource(SelectionBehaviorSource)
121 Записывает в UsedToolsContext значение nullptr
122 Записывает в SelectionBehaviorSet значение nullptr
123 Записывает в SelectionBehaviorSource значение nullptr
124 Записывает в RectangleMarqueeManager значение nullptr
```

<a id="sym-219826"></a>

## UFractureToolSelection::OnUpdateModifierState

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 127 · function

```
void UFractureToolSelection::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 127–140

```
129 Выбор ветви — switch (ModifierID)
131   Ветка ShiftModifierID
132     Записывает в bShiftToggle значение bIsOn
133     Выходит из ближайшего цикла или switch — break;
134   Ветка CtrlModifierID
135     Записывает в bCtrlToggle значение bIsOn
136     Выходит из ближайшего цикла или switch — break;
137   Ветка default
138     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-219827"></a>

## UFractureToolSelection::OnDragRectangleStarted

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 143 · function

```
void UFractureToolSelection::OnDragRectangleStarted()
```

AST · строки 143–146

```
144 Пустое тело функции.
```

<a id="sym-219828"></a>

## UFractureToolSelection::OnDragRectangleChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 148 · function

```
void UFractureToolSelection::OnDragRectangleChanged(const FCameraRectangle & Rectangle)
```

AST · строки 148–151

```
149 Пустое тело функции.
```

<a id="sym-219829"></a>

## UFractureToolSelection::OnClicked

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 153 · function

```
void UFractureToolSelection::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 153–167

```
155 Объявляет — UFractureEditorMode* Mode = Cast<UFractureEditorMode>(GLevelEditorModeTools().GetActiveScriptableMode(UFractureEditorMode::EM_FractureEditorModeId));
156 Если (!Mode)
158   Завершает вызов без значения
160 Объявляет — FViewport* Viewport = Mode->GetToolManager()->GetContextQueriesAPI()->GetFocusedViewport();
161 Если (!Viewport || !Viewport->HasFocus() || !ClickPos.bHas2D)
163   Завершает вызов без значения
165 Объявляет — TRefCountPtr<HHitProxy> HitProxy = Viewport->GetHitProxy(ClickPos.ScreenPosition.X, ClickPos.ScreenPosition.Y);
166 Вызывает Mode->SelectFromClick(HitProxy, bCtrlToggle, bShiftToggle)
```

<a id="sym-219830"></a>

## UFractureToolSelection::OnDragRectangleFinished

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 169 · function

```
void UFractureToolSelection::OnDragRectangleFinished(const FCameraRectangle & Rectangle,bool bCancelled)
```

AST · строки 169–194

```
171 Если (bCancelled)
173   Завершает вызов без значения
176 Объявляет — UFractureEditorMode* FractureMode = Cast<UFractureEditorMode>(GLevelEditorModeTools().GetActiveScriptableMode(UFractureEditorMode::EM_FractureEditorModeId));
177 Если (!FractureMode)
179   Завершает вызов без значения
182 Объявляет — FConvexVolume FrustumVolume = Rectangle.FrustumAsConvexVolume();
184 Объявляет — bool bStrictDragSelection = GetDefault<ULevelEditorViewportSettings>()->bStrictBoxSelection;
186 Если (USelection* SelectedActors = GEditor->GetSelectedActors())
188   Цикл — for (FSelectionIterator Iter(*SelectedActors); Iter; ++Iter)
190     Объявляет — AActor* Actor = Cast<AActor>(*Iter);
191     Вызывает FractureMode->UpdateSelectionInFrustum(FrustumVolume, Actor, bStrictDragSelection, bShiftToggle, bCtrlToggle)
```

<a id="sym-219831"></a>

## URectangleMarqueeManager::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 196 · function

```
void URectangleMarqueeManager::Setup(TFunctionRef<void (UInputBehavior *,void *)> AddBehaviorFunc)
```

AST · строки 196–206

```
198 Если (bUseExternalClickDragBehavior == false)
200   Записывает в ClickDragBehavior значение NewObject<UClickDragInputBehavior>(this)
201   Вызывает ClickDragBehavior->SetDefaultPriority(BasePriority)
202   Вызывает ClickDragBehavior->Initialize(this)
203   Вызывает AddBehaviorFunc(ClickDragBehavior, this)
205 Вызывает SetIsEnabled(true)
```

<a id="sym-219832"></a>

## URectangleMarqueeManager::IsEnabled

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 208 · function

```
bool URectangleMarqueeManager::IsEnabled()
```

AST · строки 208–211

```
210 Возвращает bIsEnabled
```

<a id="sym-219833"></a>

## URectangleMarqueeManager::SetIsEnabled

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 213 · function

```
void URectangleMarqueeManager::SetIsEnabled(bool bOn)
```

AST · строки 213–221

```
215 Если (bIsDragging && !bOn)
217   Вызывает OnTerminateDragSequence()
220 Записывает в bIsEnabled значение bOn
```

<a id="sym-219834"></a>

## URectangleMarqueeManager::SetBasePriority

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 223 · function

```
void URectangleMarqueeManager::SetBasePriority(const FInputCapturePriority & Priority)
```

AST · строки 223–230

```
225 Записывает в BasePriority значение Priority
226 Если (ClickDragBehavior)
228   Вызывает ClickDragBehavior->SetDefaultPriority(Priority)
```

<a id="sym-219835"></a>

## URectangleMarqueeManager::GetPriority

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 232 · function

```
FInputCapturePriority URectangleMarqueeManager::GetPriority() const
```

AST · строки 232–235

```
234 Возвращает BasePriority
```

<a id="sym-219836"></a>

## URectangleMarqueeManager::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 237 · function

```
void URectangleMarqueeManager::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 237–241

```
239 Вызывает GLevelEditorModeTools().GetActiveScriptableMode(UFractureEditorMode::EM_FractureEditorModeId)-> GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(CameraRectangle.CameraState)
```

<a id="sym-219837"></a>

## URectangleMarqueeManager::CanBeginClickDragSequence

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 243 · function

```
FInputRayHit URectangleMarqueeManager::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 243–248

```
245 Возвращает bIsEnabled ? FInputRayHit(TNumericLimits<float>::Max()) : // bHit is true. Depth is max to lose the standard tiebreaker. FInputRayHit()
```

<a id="sym-219838"></a>

## URectangleMarqueeManager::OnClickPress

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 250 · function

```
void URectangleMarqueeManager::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 250–264

```
252 Если (!PressPos.bHas2D)
254   Записывает в bIsDragging значение false
255   Завершает вызов без значения
258 Записывает в CameraRectangle.RectangleStartRay значение PressPos
259 Записывает в CameraRectangle.RectangleEndRay значение PressPos
260 Вызывает CameraRectangle.Initialize()
262 Записывает в bIsOnDragRectangleChangedDeferred значение false
263 Вызывает OnDragRectangleStarted.Broadcast()
```

<a id="sym-219839"></a>

## URectangleMarqueeManager::OnClickDrag

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 266 · function

```
void URectangleMarqueeManager::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 266–291

```
268 Если (!DragPos.bHas2D)
270   Завершает вызов без значения
273 Записывает в bIsDragging значение true
274 Записывает в CameraRectangle.RectangleEndRay значение DragPos
275 Вызывает CameraRectangle.Initialize()
277 Если (bIsOnDragRectangleChangedDeferred)
279   Завершает вызов без значения
282 Объявляет — double Time = 0.0;
283 Объявляет — FDurationTimer Timer(Time);
284 Вызывает OnDragRectangleChanged.Broadcast(CameraRectangle)
285 Вызывает Timer.Stop()
287 Если (Time > OnDragRectangleChangedDeferredThreshold)
289   Записывает в bIsOnDragRectangleChangedDeferred значение true
```

<a id="sym-219840"></a>

## URectangleMarqueeManager::OnClickRelease

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 293 · function

```
void URectangleMarqueeManager::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 293–303

```
295 Если (bIsOnDragRectangleChangedDeferred)
297   Записывает в bIsOnDragRectangleChangedDeferred значение false
298   Вызывает OnClickDrag(ReleasePos)
301 Записывает в bIsDragging значение false
302 Вызывает OnDragRectangleFinished.Broadcast(CameraRectangle, false)
```

<a id="sym-219841"></a>

## URectangleMarqueeManager::OnTerminateDragSequence

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 305 · function

```
void URectangleMarqueeManager::OnTerminateDragSequence()
```

AST · строки 305–309

```
307 Записывает в bIsDragging значение false
308 Вызывает OnDragRectangleFinished.Broadcast(CameraRectangle, true)
```

<a id="sym-219842"></a>

## URectangleMarqueeManager::DrawHUD

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 312 · function

```
void URectangleMarqueeManager::DrawHUD(FCanvas * Canvas,bool bThisViewHasFocus)
```

AST · строки 312–322

```
314 Если (bThisViewHasFocus && bIsDragging)
316   Объявляет — FVector2D Start = CameraRectangle.RectangleStartRay.ScreenPosition;
317   Объявляет — FVector2D Curr = CameraRectangle.RectangleEndRay.ScreenPosition;
318   Объявляет — FCanvasBoxItem BoxItem(Start / Canvas->GetDPIScale(), (Curr - Start) / Canvas->GetDPIScale());
319   Вызывает BoxItem.SetColor(FLinearColor::White)
320   Вызывает Canvas->DrawItem(BoxItem)
```

<a id="sym-219843"></a>

## UFractureToolSelection::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 325 · function

```
void UFractureToolSelection::Setup(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 325–332

```
327 Вызывает Super::Setup(InToolkit)
328 Если (InToolkit.IsValid())
330   Вызывает InToolkit.Pin()->SetOutlinerColumnMode(EOutlinerColumnMode::Size)
```

<a id="sym-219844"></a>

## UFractureToolSelection::Shutdown

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 334 · function

```
void UFractureToolSelection::Shutdown()
```

AST · строки 334–338

```
336 Вызывает DestroyRectangleSelectionBehavior()
337 Вызывает Super::Shutdown()
```

<a id="sym-219845"></a>

## UFractureToolSelection::DrawHUD

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 340 · function

```
void UFractureToolSelection::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 340–351

```
342 Вызывает Super::DrawHUD(ViewportClient, Viewport, View, Canvas)
344 Если (RectangleMarqueeManager)
346   Объявляет — const FEditorViewportClient* Focused = GLevelEditorModeTools().GetFocusedViewportClient();
347   Объявляет — const bool bThisViewHasFocus = (ViewportClient == Focused);
349   Вызывает RectangleMarqueeManager->DrawHUD(Canvas, bThisViewHasFocus)
```

<a id="sym-219846"></a>

## UFractureToolSelection::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 353 · function

```
void UFractureToolSelection::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 353–384

```
355 Если (RectangleMarqueeManager)
357   Вызывает RectangleMarqueeManager->Render(View, Viewport, PDI)
360 Вызывает EnumerateVisualizationMapping(SelectionMappings, SelectionBounds.Num(), [&](int32 Idx, FVector ExplodedVector) { const FBox& Box = SelectionBounds[Idx]; FVector B000 = Box.Min + ExplodedVector; FVector B111 = Box.Max + ExplodedVector; FVector B011(B000.X, B111.Y, B111.Z); FVector B101(B111.X, B000.Y, B111.Z); FVector B110(B111.X, B111.Y, B000.Z); FVector B001(B000.X, B000.Y, B111.Z); FVector B010(B000.X, B111.Y, B000.Z); FVector B100(B111.X, B000.Y, B000.Z); PDI->DrawLine(B000, B100, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B000, B010, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B000, B001, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B111, B011, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B111, B101, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B111, B110, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B001, B101, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B001, B011, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B110, B100, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B110, B010, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B100, B101, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); PDI->DrawLine(B010, B011, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f); })
```

<a id="sym-219847"></a>

## UFractureToolSelection::Render::__anon5924bf040302

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 361 · function

```
UFractureToolSelection::Render::__anon5924bf040302(int32 Idx, FVector ExplodedVector)
```

Лямбда AST · строки 361–383

```
360 Захват лямбды — [&]
362 Объявляет — const FBox& Box = SelectionBounds[Idx];
363 Объявляет — FVector B000 = Box.Min + ExplodedVector;
364 Объявляет — FVector B111 = Box.Max + ExplodedVector;
365 Объявляет — FVector B011(B000.X, B111.Y, B111.Z);
366 Объявляет — FVector B101(B111.X, B000.Y, B111.Z);
367 Объявляет — FVector B110(B111.X, B111.Y, B000.Z);
368 Объявляет — FVector B001(B000.X, B000.Y, B111.Z);
369 Объявляет — FVector B010(B000.X, B111.Y, B000.Z);
370 Объявляет — FVector B100(B111.X, B000.Y, B000.Z);
371 Вызывает PDI->DrawLine(B000, B100, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
372 Вызывает PDI->DrawLine(B000, B010, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
373 Вызывает PDI->DrawLine(B000, B001, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
374 Вызывает PDI->DrawLine(B111, B011, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
375 Вызывает PDI->DrawLine(B111, B101, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
376 Вызывает PDI->DrawLine(B111, B110, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
377 Вызывает PDI->DrawLine(B001, B101, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
378 Вызывает PDI->DrawLine(B001, B011, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
379 Вызывает PDI->DrawLine(B110, B100, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
380 Вызывает PDI->DrawLine(B110, B010, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
381 Вызывает PDI->DrawLine(B100, B101, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
382 Вызывает PDI->DrawLine(B010, B011, FLinearColor::Red, SDPG_Foreground, 0.0f, 0.001f)
```

<a id="sym-219848"></a>

## UFractureToolSelection::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 386 · function

```
TArray<UObject * > UFractureToolSelection::GetSettingsObjects() const
```

AST · строки 386–391

```
388 Объявляет — TArray<UObject*> Settings;
389 Вызывает Settings.Add(SelectionSettings)
390 Возвращает Settings
```

<a id="sym-219849"></a>

## GetAllBounds

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 393 · function

```
TArray<FBox> GetAllBounds(const FGeometryCollection & Collection,FTransform OuterTransform=FTransform::Identity)
```

AST · строки 393–421

```
396 Объявляет — TArray<FTransform> AllTransforms;
397 Объявляет — TArray<FBox> AllBounds;
398 Объявляет — int32 NumBones = Collection.NumElements(FGeometryCollection::TransformGroup);
399 Вызывает AllBounds.SetNum(NumBones)
400 Вызывает GeometryCollectionAlgo::GlobalMatrices(Collection.Transform, Collection.Parent, AllTransforms)
401 Объявляет — FBox EmptyBounds(EForceInit::ForceInit);
402 Вызывает AllBounds.Init(EmptyBounds, NumBones)
403 Объявляет — TArray<int32> BoneIndices = GeometryCollectionAlgo::ComputeRecursiveOrder(Collection);
404 Перебор — for (int32 BoneIdx : BoneIndices)
406   Объявляет — int32 GeoIdx = Collection.TransformToGeometryIndex[BoneIdx];
407   Если (GeoIdx != INDEX_NONE)
409     Объявляет — const FTransform& InnerTransform = AllTransforms[BoneIdx];
410     Объявляет — FTransform CombinedTransform = InnerTransform * OuterTransform;
412     Обновляет AllBounds[BoneIdx] операцией += с Collection.BoundingBox[GeoIdx].TransformBy(CombinedTransform)
414   Объявляет — int32 ParentIdx = Collection.Parent[BoneIdx];
415   Если (ParentIdx != INDEX_NONE)
417     Обновляет AllBounds[ParentIdx] операцией += с AllBounds[BoneIdx]
420 Возвращает AllBounds
```

<a id="sym-219850"></a>

## UFractureToolSelection::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 424 · function

```
void UFractureToolSelection::FractureContextChanged()
```

AST · строки 424–472

```
426 Объявляет — bool bWantsRectangleSelection = SelectionSettings->MouseSelectionMethod == EMouseSelectionMethod::RectSelect && UE::FractureToolSelectionInternal::IsGeometryCollectionSelected();
429 Если (!RectangleMarqueeManager && bWantsRectangleSelection)
431   Вызывает CreateRectangleSelectionBehavior()
433 Иначе
433   Если (RectangleMarqueeManager && !bWantsRectangleSelection)
435     Вызывает DestroyRectangleSelectionBehavior()
438 Если (RectangleMarqueeManager)
440   Вызывает RectangleMarqueeManager->SetIsEnabled(bWantsRectangleSelection)
443 Вызывает UpdateDefaultRandomSeed()
444 Объявляет — TArray<FFractureToolContext> FractureContexts = GetFractureToolContexts();
446 Вызывает ClearVisualizations()
448 Перебор — for (const FFractureToolContext& FractureContext : FractureContexts)
450   Объявляет — FGeometryCollection& Collection = *FractureContext.GetGeometryCollection();
451   Объявляет — int CollectionIdx = VisualizedCollections.Emplace(FractureContext.GetGeometryCollectionComponent());
453   Объявляет — TArray<int32> SelectedIndices;
454   Если (!GetBonesByVolume(Collection, SelectedIndices))
456     Переходит к следующей итерации — continue;
459   Объявляет — FTransform OuterTransform = FractureContext.GetTransform();
462   Объявляет — TArray<FBox> AllBounds = GetAllBounds(Collection, OuterTransform);
465   Перебор — for (int32 TransformIdx : SelectedIndices)
467     Объявляет — FBox Bounds = AllBounds[TransformIdx];
468     Вызывает SelectionMappings.AddMapping(CollectionIdx, TransformIdx, SelectionBounds.Num())
469     Вызывает SelectionBounds.Add(Bounds)
```

<a id="sym-219851"></a>

## UFractureToolSelection::GetVolumeRange

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 474 · function

```
TInterval<float> UFractureToolSelection::GetVolumeRange(const TManagedArray<float> & Volumes,const TManagedArray<int32> & SimulationType) const
```

AST · строки 474–515

```
476 Вызывает check(Volumes.Num() == SimulationType.Num())
478 Объявляет — TInterval<float> Range;
479 Если (SelectionSettings->VolumeSelectionMethod == EVolumeSelectionMethod::CubeRootOfVolume)
481   Записывает в Range.Min значение SelectionSettings->MinVolume * VolDimScale
482   Записывает в Range.Max значение SelectionSettings->MaxVolume * VolDimScale
483   Записывает в Range.Min значение Range.Min * Range.Min * Range.Min
484   Записывает в Range.Max значение Range.Max * Range.Max * Range.Max
486 Иначе
486   Если (SelectionSettings->VolumeSelectionMethod == EVolumeSelectionMethod::RelativeToLargest)
488     Объявляет — double LargestVolume = KINDA_SMALL_NUMBER;
489     Цикл — for (int32 Idx = 0; Idx < Volumes.Num(); Idx++)
491       Если (SimulationType[Idx] == FGeometryCollection::ESimulationTypes::FST_Rigid)
493         Объявляет — float Volume = Volumes[Idx];
494         Записывает в LargestVolume значение FMath::Max(LargestVolume, Volume)
497     Записывает в Range.Min значение LargestVolume * SelectionSettings->MinVolumeFrac * SelectionSettings->MinVolumeFrac * SelectionSettings->MinVolumeFrac
498     Записывает в Range.Max значение LargestVolume * SelectionSettings->MaxVolumeFrac * SelectionSettings->MaxVolumeFrac * SelectionSettings->MaxVolumeFrac
500   Иначе
502     Объявляет — double VolumeSum = 0;
503     Цикл — for (int32 Idx = 0; Idx < Volumes.Num(); Idx++)
505       Если (SimulationType[Idx] == FGeometryCollection::ESimulationTypes::FST_Rigid)
507         Объявляет — float Volume = Volumes[Idx];
508         Обновляет VolumeSum операцией += с Volume
511     Записывает в Range.Min значение VolumeSum * SelectionSettings->MinVolumeFrac * SelectionSettings->MinVolumeFrac * SelectionSettings->MinVolumeFrac
512     Записывает в Range.Max значение VolumeSum * SelectionSettings->MaxVolumeFrac * SelectionSettings->MaxVolumeFrac * SelectionSettings->MaxVolumeFrac
514 Возвращает Range
```

<a id="sym-219852"></a>

## UFractureToolSelection::GetBonesByVolume

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 517 · function

```
bool UFractureToolSelection::GetBonesByVolume(const FGeometryCollection & Collection,TArray<int32> & FilterIndices)
```

AST · строки 517–580

```
519 Объявляет — const TManagedArray<float>* Volumes = Collection.FindAttribute<float>("Volume", FGeometryCollection::TransformGroup);
520 Если (!Volumes)
522   Вызывает UE_LOGF(LogFractureTool, Warning, "Volumes missing from geometry collection; could not filter selection by volume.")
523   Возвращает false
526 Объявляет — const UFractureSettings* FractureSettings = GetDefault<UFractureSettings>();
528 Объявляет — TInterval<float> VolumeRange = GetVolumeRange(*Volumes, Collection.SimulationType);
530 Объявляет — const TManagedArray<int32>* Levels = Collection.FindAttribute<int32>("Level", FGeometryCollection::TransformGroup);
531 Объявляет — const TManagedArray<int32>& SimTypes = Collection.SimulationType;
533 Цикл — for (int32 BoneIdx = 0; BoneIdx < Volumes->Num(); BoneIdx++)
536   Если (SimTypes[BoneIdx] == FGeometryCollection::ESimulationTypes::FST_None)
538     Переходит к следующей итерации — continue;
541   Если (FractureSettings->FractureLevel > -1 && Levels && (*Levels)[BoneIdx] != FractureSettings->FractureLevel)
543     Переходит к следующей итерации — continue;
545   Если (VolumeRange.Contains((*Volumes)[BoneIdx]))
547     Вызывает FilterIndices.Add(BoneIdx)
551 Объявляет — int TargetNumBones = FMath::Max(0, FilterIndices.Num() * SelectionSettings->KeepFraction);
552 Если (TargetNumBones < FilterIndices.Num())
554   Объявляет — FRandomStream Random(SelectionSettings->RandomSeed);
556   Объявляет — TArray<FBox> AllBounds = GetAllBounds(Collection);
557   Объявляет — TArray<FVector> Points;
558   Объявляет — TArray<float> Weights;
559   Вызывает Points.Reserve(FilterIndices.Num())
560   Вызывает Weights.Reserve(FilterIndices.Num())
561   Перебор — for (int Idx : FilterIndices)
563     Объявляет — FVector Point = AllBounds[Idx].GetCenter();
564     Вызывает Points.Add(Point)
566     Вызывает Weights.Add((float)Random.RandHelper(FilterIndices.Num()) / FilterIndices.Num())
568   Объявляет — UE::Geometry::FPriorityOrderPoints Ordering;
569   Вызывает Ordering.ComputeUniformSpaced(Points, Weights, TargetNumBones, 1)
570   Объявляет — TArray<int32> ToKeep;
571   Вызывает ToKeep.Reserve(TargetNumBones)
572   Цикл — for (int32 OrderIdx = 0; OrderIdx < TargetNumBones; OrderIdx++)
574     Вызывает ToKeep.Add(FilterIndices[Ordering.Order[OrderIdx]])
576   Записывает в FilterIndices значение ToKeep
579 Возвращает true
```

<a id="sym-219853"></a>

## UFractureToolSelection::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 582 · function

```
void UFractureToolSelection::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 582–602

```
584 Если (InToolkit.IsValid())
586   Объявляет — FFractureEditorModeToolkit* Toolkit = InToolkit.Pin().Get();
588   Объявляет — TArray<FFractureToolContext> FractureContexts = GetFractureToolContexts();
590   Перебор — for (FFractureToolContext& FractureContext : FractureContexts)
592     Вызывает FractureContext.GetFracturedGeometryCollection()->Modify()
593     Вызывает FractureContext.GetGeometryCollectionComponent()->Modify()
595     Вызывает UpdateSelection(FractureContext)
597     Вызывает Refresh(FractureContext, Toolkit)
600   Вызывает SetOutlinerComponents(FractureContexts, Toolkit)
```

<a id="sym-219854"></a>

## UFractureToolSelection::UpdateSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.cpp, строка 604 · function

```
void UFractureToolSelection::UpdateSelection(FFractureToolContext & FractureContext)
```

AST · строки 604–626

```
606 Если (!FractureContext.GetGeometryCollection().IsValid())
608   Завершает вызов без значения
611 Объявляет — FGeometryCollection& Collection = *FractureContext.GetGeometryCollection();
613 Объявляет — TArray<int32> FilterIndices;
614 Если (!GetBonesByVolume(Collection, FilterIndices))
616   Завершает вызов без значения
619 Объявляет — UFractureEditorMode* FractureMode = Cast<UFractureEditorMode>(GLevelEditorModeTools().GetActiveScriptableMode(UFractureEditorMode::EM_FractureEditorModeId));
620 Если (FractureMode)
622   Объявляет — bool bAppend = SelectionSettings->SelectionOperation == ESelectionOperation::Add, bRemove = SelectionSettings->SelectionOperation == ESelectionOperation::Remove;
623   Вызывает FractureMode->UpdateSelection(FractureContext.GetGeometryCollectionComponent()->GetSelectedBones(), FilterIndices, bAppend, bRemove)
624   Вызывает FractureContext.SetSelection(FilterIndices)
```

<a id="sym-219855"></a>

## UFractureSelectionSettings::UFractureSelectionSettings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 54 · function

```
UFractureSelectionSettings::UFractureSelectionSettings(const FObjectInitializer & ObjInit)
```

AST · строки 54–56

```
55 Инициализирует — : Super(ObjInit)
56 Пустое тело функции.
```

<a id="sym-219856"></a>

## URectangleMarqueeManager::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 136 · prototype

```
void URectangleMarqueeManager::Setup(TFunctionRef<void (UInputBehavior *,void *)> AddBehaviorFunc)
```

[Разбор связанной реализации](symbols-0220.md#sym-219831)

<a id="sym-219857"></a>

## URectangleMarqueeManager::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 137 · prototype

```
void URectangleMarqueeManager::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0220.md#sym-219836)

<a id="sym-219858"></a>

## URectangleMarqueeManager::DrawHUD

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 138 · prototype

```
void URectangleMarqueeManager::DrawHUD(FCanvas * Canvas,bool bThisViewHasFocus)
```

[Разбор связанной реализации](symbols-0220.md#sym-219842)

<a id="sym-219859"></a>

## URectangleMarqueeManager::IsEnabled

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 140 · prototype

```
bool URectangleMarqueeManager::IsEnabled()
```

[Разбор связанной реализации](symbols-0220.md#sym-219832)

<a id="sym-219860"></a>

## URectangleMarqueeManager::SetIsEnabled

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 141 · prototype

```
void URectangleMarqueeManager::SetIsEnabled(bool bOn)
```

[Разбор связанной реализации](symbols-0220.md#sym-219833)

<a id="sym-219861"></a>

## URectangleMarqueeManager::SetBasePriority

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 149 · prototype

```
void URectangleMarqueeManager::SetBasePriority(const FInputCapturePriority & Priority)
```

[Разбор связанной реализации](symbols-0220.md#sym-219834)

Комментарий исходника

```
Sets the base priority so that users can make sure that their own behaviors are higher
priority. The marquee will not use any priority value higher than this.

Can be called before or after Setup(). Only relevant if bUseExternalClickDragBehavior is false
```

<a id="sym-219862"></a>

## URectangleMarqueeManager::GetPriority

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 154 · prototype

```
FInputCapturePriority URectangleMarqueeManager::GetPriority() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219835)

Комментарий исходника

```
Gets the current priority used by the marquee behavior
```

<a id="sym-219863"></a>

## URectangleMarqueeManager::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 164 · prototype

```
URectangleMarqueeManager::DECLARE_MULTICAST_DELEGATE_OneParam(OnDragRectangleChangedEvent,const FCameraRectangle &)
```

Явное объявление · строки 164–164

```
Объявляет многоадресный делегат. Аргументы объявления — (OnDragRectangleChangedEvent,const FCameraRectangle &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-219864"></a>

## URectangleMarqueeManager::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 172 · prototype

```
URectangleMarqueeManager::DECLARE_MULTICAST_DELEGATE_TwoParams(OnDragRectangleFinishedEvent,const FCameraRectangle &,bool bCancelled)
```

Явное объявление · строки 172–172

```
Объявляет многоадресный делегат. Аргументы объявления — (OnDragRectangleFinishedEvent,const FCameraRectangle &,bool bCancelled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-219865"></a>

## URectangleMarqueeManager::CanBeginClickDragSequence

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 185 · prototype

```
FInputRayHit URectangleMarqueeManager::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0220.md#sym-219837)

<a id="sym-219866"></a>

## URectangleMarqueeManager::OnClickPress

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 186 · prototype

```
void URectangleMarqueeManager::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0220.md#sym-219838)

<a id="sym-219867"></a>

## URectangleMarqueeManager::OnClickDrag

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 187 · prototype

```
void URectangleMarqueeManager::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-0220.md#sym-219839)

<a id="sym-219868"></a>

## URectangleMarqueeManager::OnClickRelease

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 188 · prototype

```
void URectangleMarqueeManager::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-0220.md#sym-219840)

<a id="sym-219869"></a>

## URectangleMarqueeManager::OnTerminateDragSequence

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 189 · prototype

```
void URectangleMarqueeManager::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-0220.md#sym-219841)

<a id="sym-219870"></a>

## UFractureToolSelection::UFractureToolSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 206 · prototype

```
UFractureToolSelection::UFractureToolSelection(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219817)

<a id="sym-219871"></a>

## UFractureToolSelection::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 209 · prototype

```
FText UFractureToolSelection::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219818)

Комментарий исходника

```
UFractureTool Interface
```

<a id="sym-219872"></a>

## UFractureToolSelection::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 210 · prototype

```
FText UFractureToolSelection::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219819)

<a id="sym-219873"></a>

## UFractureToolSelection::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 211 · prototype

```
FSlateIcon UFractureToolSelection::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219820)

<a id="sym-219874"></a>

## UFractureToolSelection::GetApplyText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 213 · function

```
FText UFractureToolSelection::GetApplyText() const
```

AST · строки 213–213

```
213 Возвращает FText(NSLOCTEXT("FractureSelection", "ExecuteSelection", "Update Selection"))
```

<a id="sym-219875"></a>

## UFractureToolSelection::Render

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 215 · prototype

```
void UFractureToolSelection::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0220.md#sym-219846)

<a id="sym-219876"></a>

## UFractureToolSelection::DrawHUD

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 216 · prototype

```
void UFractureToolSelection::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0220.md#sym-219845)

<a id="sym-219877"></a>

## UFractureToolSelection::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 218 · prototype

```
void UFractureToolSelection::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219821)

<a id="sym-219878"></a>

## UFractureToolSelection::GetSettingsObjects

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 220 · prototype

```
TArray<UObject * > UFractureToolSelection::GetSettingsObjects() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219848)

<a id="sym-219879"></a>

## UFractureToolSelection::FractureContextChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 222 · prototype

```
void UFractureToolSelection::FractureContextChanged()
```

[Разбор связанной реализации](symbols-0220.md#sym-219850)

<a id="sym-219880"></a>

## UFractureToolSelection::ExecuteFracture

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 224 · function

```
int32 UFractureToolSelection::ExecuteFracture(const FFractureToolContext & FractureContext)
```

AST · строки 224–224

```
224 Возвращает INDEX_NONE
```

<a id="sym-219881"></a>

## UFractureToolSelection::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 225 · prototype

```
void UFractureToolSelection::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219853)

<a id="sym-219882"></a>

## UFractureToolSelection::UpdateSelection

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 226 · prototype

```
void UFractureToolSelection::UpdateSelection(FFractureToolContext & FractureContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219854)

<a id="sym-219883"></a>

## UFractureToolSelection::Setup

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 228 · prototype

```
void UFractureToolSelection::Setup(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219843)

<a id="sym-219884"></a>

## UFractureToolSelection::Shutdown

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 229 · prototype

```
void UFractureToolSelection::Shutdown()
```

[Разбор связанной реализации](symbols-0220.md#sym-219844)

<a id="sym-219885"></a>

## UFractureToolSelection::IsHitByClick

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 232 · function

```
FInputRayHit UFractureToolSelection::IsHitByClick(const FInputDeviceRay & ClickPos)
```

Возвращает результат FInputRayHit с аргументами FMathf::MaxReal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает FInputRayHit(FMathf::MaxReal)
```

<a id="sym-219886"></a>

## UFractureToolSelection::OnClicked

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 236 · prototype

```
void UFractureToolSelection::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0220.md#sym-219829)

<a id="sym-219887"></a>

## UFractureToolSelection::OnUpdateModifierState

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 237 · prototype

```
void UFractureToolSelection::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0220.md#sym-219826)

<a id="sym-219888"></a>

## UFractureToolSelection::CreateRectangleSelectionBehavior

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 239 · prototype

```
void UFractureToolSelection::CreateRectangleSelectionBehavior()
```

[Разбор связанной реализации](symbols-0220.md#sym-219822)

<a id="sym-219889"></a>

## UFractureToolSelection::DestroyRectangleSelectionBehavior

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 240 · prototype

```
void UFractureToolSelection::DestroyRectangleSelectionBehavior()
```

[Разбор связанной реализации](symbols-0220.md#sym-219825)

<a id="sym-219890"></a>

## UFractureToolSelection::ClearVisualizations

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 243 · function

```
void UFractureToolSelection::ClearVisualizations()
```

AST · строки 243–248

```
245 Вызывает Super::ClearVisualizations()
246 Вызывает SelectionBounds.Empty()
247 Вызывает SelectionMappings.Empty()
```

<a id="sym-219891"></a>

## UFractureToolSelection::OnDragRectangleStarted

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 270 · prototype

```
void UFractureToolSelection::OnDragRectangleStarted()
```

[Разбор связанной реализации](symbols-0220.md#sym-219827)

Комментарий исходника

```
Rectangle selection
```

<a id="sym-219892"></a>

## UFractureToolSelection::OnDragRectangleChanged

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 271 · prototype

```
void UFractureToolSelection::OnDragRectangleChanged(const FCameraRectangle & Rectangle)
```

[Разбор связанной реализации](symbols-0220.md#sym-219828)

<a id="sym-219893"></a>

## UFractureToolSelection::OnDragRectangleFinished

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 272 · prototype

```
void UFractureToolSelection::OnDragRectangleFinished(const FCameraRectangle & Rectangle,bool bCancelled)
```

[Разбор связанной реализации](symbols-0220.md#sym-219830)

<a id="sym-219894"></a>

## UFractureToolSelection::GetVolumeRange

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 282 · prototype

```
TInterval<float> UFractureToolSelection::GetVolumeRange(const TManagedArray<float> & Volumes,const TManagedArray<int32> & SimulationType) const
```

[Разбор связанной реализации](symbols-0220.md#sym-219851)

<a id="sym-219895"></a>

## UFractureToolSelection::GetBonesByVolume

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelection.h, строка 283 · prototype

```
bool UFractureToolSelection::GetBonesByVolume(const FGeometryCollection & Collection,TArray<int32> & FilterIndices)
```

[Разбор связанной реализации](symbols-0220.md#sym-219852)

<a id="sym-219896"></a>

## UFractureToolSelectAll::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 18 · function

```
FText UFractureToolSelectAll::GetDisplayText() const
```

AST · строки 18–21

```
20 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSelectAll", "Select All"))
```

<a id="sym-219897"></a>

## UFractureToolSelectAll::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 23 · function

```
FText UFractureToolSelectAll::GetTooltipText() const
```

AST · строки 23–26

```
25 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSelectAllTooltip", "Selects all bones in the Geometry Collection"))
```

<a id="sym-219898"></a>

## UFractureToolSelectAll::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 28 · function

```
FSlateIcon UFractureToolSelectAll::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.SelectAll". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.SelectAll")
```

<a id="sym-219899"></a>

## UFractureToolSelectAll::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 33 · function

```
void UFractureToolSelectAll::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 33–37

```
35 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "SelectAll", "All", "Selects all bones in the Geometry Collection", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::A))
36 Записывает в BindingContext->SelectAll значение UICommandInfo
```

<a id="sym-219900"></a>

## UFractureToolSelectAll::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 39 · function

```
void UFractureToolSelectAll::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 39–45

```
41 Если (InToolkit.IsValid())
43   Вызывает SelectByMode(InToolkit.Pin().Get(), GeometryCollection::ESelectionMode::AllGeometry)
```

<a id="sym-219901"></a>

## UFractureToolSelectAll::SelectByMode

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 47 · function

```
void UFractureToolSelectAll::SelectByMode(FFractureEditorModeToolkit * InToolkit,GeometryCollection::ESelectionMode SelectionMode)
```

AST · строки 47–91

```
49 Объявляет — USelection* SelectionSet = GEditor->GetSelectedActors();
51 Объявляет — TArray<AActor*> SelectedActors;
52 Вызывает SelectedActors.Reserve(SelectionSet->Num())
53 Вызывает SelectionSet->GetSelectedObjects(SelectedActors)
55 Перебор — for (AActor* Actor : SelectedActors)
57   Объявляет — TInlineComponentArray<UGeometryCollectionComponent*> GeometryCollectionComponents;
58   Вызывает Actor->GetComponents(GeometryCollectionComponents)
60   Перебор — for (UGeometryCollectionComponent* GeometryCollectionComponent : GeometryCollectionComponents)
62     Объявляет — FScopedColorEdit EditBoneColor = GeometryCollectionComponent->EditBoneSelection();
63     Вызывает EditBoneColor.SelectBones(SelectionMode)
66     Объявляет — int32 LevelView = InToolkit->GetLevelViewValue();
67     Если (LevelView >= 0)
69       Объявляет — int32 TargetLevel = LevelView;
71       Объявляет — int32 MaxLevel = EditBoneColor.GetMaxSelectedLevel(false);
72       Если (MaxLevel > LevelView)
74         Записывает в TargetLevel значение MaxLevel
77       Если (!EditBoneColor.IsSelectionValidAtLevel(TargetLevel))
79         Записывает в TargetLevel значение -1
81       Если (TargetLevel != LevelView)
83         Вызывает EditBoneColor.SetLevelViewMode(TargetLevel)
84         Вызывает InToolkit->OnSetLevelViewValue(TargetLevel)
88     Вызывает InToolkit->SetBoneSelection(GeometryCollectionComponent, EditBoneColor.GetSelectedBones(), true)
```

<a id="sym-219902"></a>

## UFractureToolSelectNone::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 95 · function

```
FText UFractureToolSelectNone::GetDisplayText() const
```

AST · строки 95–98

```
97 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSelectNone", "Select None"))
```

<a id="sym-219903"></a>

## UFractureToolSelectNone::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 100 · function

```
FText UFractureToolSelectNone::GetTooltipText() const
```

AST · строки 100–103

```
102 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSelectNoneTooltip", "Deselects all bones in the Geometry Collection"))
```

<a id="sym-219904"></a>

## UFractureToolSelectNone::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 105 · function

```
FSlateIcon UFractureToolSelectNone::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.SelectNone". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.SelectNone")
```

<a id="sym-219905"></a>

## UFractureToolSelectNone::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 110 · function

```
void UFractureToolSelectNone::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 110–114

```
112 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "SelectNone", "None", "Deselects all bones in the Geometry Collection", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::D))
113 Записывает в BindingContext->SelectNone значение UICommandInfo
```

<a id="sym-219906"></a>

## UFractureToolSelectNone::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 116 · function

```
void UFractureToolSelectNone::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 116–122

```
118 Если (InToolkit.IsValid())
120   Вызывает SelectByMode(InToolkit.Pin().Get(), GeometryCollection::ESelectionMode::None)
```

<a id="sym-219907"></a>

## UFractureToolSelectNeighbors::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 125 · function

```
FText UFractureToolSelectNeighbors::GetDisplayText() const
```

AST · строки 125–128

```
127 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSelectNeighbors", "Select Neighbors"))
```

<a id="sym-219908"></a>

## UFractureToolSelectNeighbors::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 130 · function

```
FText UFractureToolSelectNeighbors::GetTooltipText() const
```

AST · строки 130–133

```
132 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSelectNeighborsTooltip", "Select all bones adjacent to the currently selected bones."))
```

<a id="sym-219909"></a>

## UFractureToolSelectNeighbors::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 135 · function

```
FSlateIcon UFractureToolSelectNeighbors::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.SelectNeighbors". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.SelectNeighbors")
```

<a id="sym-219910"></a>

## UFractureToolSelectNeighbors::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 140 · function

```
void UFractureToolSelectNeighbors::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 140–144

```
142 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "SelectNeighbors", "Contact", "Select all bones adjacent to the currently selected bones.", EUserInterfaceActionType::Button, FInputChord())
143 Записывает в BindingContext->SelectNeighbors значение UICommandInfo
```

<a id="sym-219911"></a>

## UFractureToolSelectNeighbors::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 146 · function

```
void UFractureToolSelectNeighbors::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 146–152

```
148 Если (InToolkit.IsValid())
150   Вызывает SelectByMode(InToolkit.Pin().Get(), GeometryCollection::ESelectionMode::Neighbors)
```

<a id="sym-219912"></a>

## UFractureToolSelectParent::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 155 · function

```
FText UFractureToolSelectParent::GetDisplayText() const
```

AST · строки 155–158

```
157 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSelectParent", "Select Parent"))
```

<a id="sym-219913"></a>

## UFractureToolSelectParent::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 160 · function

```
FText UFractureToolSelectParent::GetTooltipText() const
```

AST · строки 160–163

```
162 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSelectParentTooltip", "Select clusters containing the currently selected bones."))
```

<a id="sym-219914"></a>

## UFractureToolSelectParent::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 165 · function

```
FSlateIcon UFractureToolSelectParent::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.SelectParent". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.SelectParent")
```

<a id="sym-219915"></a>

## UFractureToolSelectParent::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 170 · function

```
void UFractureToolSelectParent::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 170–174

```
172 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "SelectParent", "Parent", "Select clusters containing the currently selected bones.", EUserInterfaceActionType::Button, FInputChord())
173 Записывает в BindingContext->SelectParent значение UICommandInfo
```

<a id="sym-219916"></a>

## UFractureToolSelectParent::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 176 · function

```
void UFractureToolSelectParent::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 176–182

```
178 Если (InToolkit.IsValid())
180   Вызывает SelectByMode(InToolkit.Pin().Get(), GeometryCollection::ESelectionMode::Parent)
```

<a id="sym-219917"></a>

## UFractureToolSelectChildren::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 186 · function

```
FText UFractureToolSelectChildren::GetDisplayText() const
```

AST · строки 186–189

```
188 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSelectChildren", "Select Children"))
```

<a id="sym-219918"></a>

## UFractureToolSelectChildren::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 191 · function

```
FText UFractureToolSelectChildren::GetTooltipText() const
```

AST · строки 191–194

```
193 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSelectChildrenTooltip", "Select all bones that are immediate children of the currently selected clusters."))
```

<a id="sym-219919"></a>

## UFractureToolSelectChildren::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 196 · function

```
FSlateIcon UFractureToolSelectChildren::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.SelectChildren". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.SelectChildren")
```

<a id="sym-219920"></a>

## UFractureToolSelectChildren::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 201 · function

```
void UFractureToolSelectChildren::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 201–205

```
203 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "SelectChildren", "Children", "Select all bones that are immediate children of the currently selected clusters.", EUserInterfaceActionType::Button, FInputChord())
204 Записывает в BindingContext->SelectChildren значение UICommandInfo
```

<a id="sym-219921"></a>

## UFractureToolSelectChildren::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 207 · function

```
void UFractureToolSelectChildren::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 207–213

```
209 Если (InToolkit.IsValid())
211   Вызывает SelectByMode(InToolkit.Pin().Get(), GeometryCollection::ESelectionMode::Children)
```

<a id="sym-219922"></a>

## UFractureToolSelectSiblings::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 218 · function

```
FText UFractureToolSelectSiblings::GetDisplayText() const
```

AST · строки 218–221

```
220 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSelectSiblings", "Select Siblings"))
```

<a id="sym-219923"></a>

## UFractureToolSelectSiblings::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 223 · function

```
FText UFractureToolSelectSiblings::GetTooltipText() const
```

AST · строки 223–226

```
225 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSelectSiblingsTooltip", "Select all bones sharing the cluster with currently selected bones."))
```

<a id="sym-219924"></a>

## UFractureToolSelectSiblings::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 228 · function

```
FSlateIcon UFractureToolSelectSiblings::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.SelectSiblings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.SelectSiblings")
```

<a id="sym-219925"></a>

## UFractureToolSelectSiblings::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 233 · function

```
void UFractureToolSelectSiblings::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 233–237

```
235 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "SelectSiblings", "Siblings", "Select all bones sharing the cluster with currently selected bones.", EUserInterfaceActionType::Button, FInputChord())
236 Записывает в BindingContext->SelectSiblings значение UICommandInfo
```

<a id="sym-219926"></a>

## UFractureToolSelectSiblings::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 239 · function

```
void UFractureToolSelectSiblings::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 239–245

```
241 Если (InToolkit.IsValid())
243   Вызывает SelectByMode(InToolkit.Pin().Get(), GeometryCollection::ESelectionMode::Siblings)
```

<a id="sym-219927"></a>

## UFractureToolSelectAllInLevel::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 248 · function

```
FText UFractureToolSelectAllInLevel::GetDisplayText() const
```

AST · строки 248–251

```
250 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSelectAllInLevel", "Select All In Level"))
```

<a id="sym-219928"></a>

## UFractureToolSelectAllInLevel::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 253 · function

```
FText UFractureToolSelectAllInLevel::GetTooltipText() const
```

AST · строки 253–256

```
255 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSelectAllInLevelTooltip", "Select all bones at the same level as currently selected bones."))
```

<a id="sym-219929"></a>

## UFractureToolSelectAllInLevel::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 258 · function

```
FSlateIcon UFractureToolSelectAllInLevel::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.SelectAllInLevel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.SelectAllInLevel")
```

<a id="sym-219930"></a>

## UFractureToolSelectAllInLevel::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 263 · function

```
void UFractureToolSelectAllInLevel::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 263–267

```
265 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "SelectAllInLevel", "Level", "Select all bones at the same level as currently selected bones.", EUserInterfaceActionType::Button, FInputChord())
266 Записывает в BindingContext->SelectAllInLevel значение UICommandInfo
```

<a id="sym-219931"></a>

## UFractureToolSelectAllInLevel::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 269 · function

```
void UFractureToolSelectAllInLevel::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 269–275

```
271 Если (InToolkit.IsValid())
273   Вызывает SelectByMode(InToolkit.Pin().Get(), GeometryCollection::ESelectionMode::Level)
```

<a id="sym-219932"></a>

## UFractureToolSelectInvert::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 279 · function

```
FText UFractureToolSelectInvert::GetDisplayText() const
```

AST · строки 279–282

```
281 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSelectInvert", "Invert Selection"))
```

<a id="sym-219933"></a>

## UFractureToolSelectInvert::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 284 · function

```
FText UFractureToolSelectInvert::GetTooltipText() const
```

AST · строки 284–287

```
286 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSelectInvertTooltip", "Invert current selection of bones."))
```

<a id="sym-219934"></a>

## UFractureToolSelectInvert::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 289 · function

```
FSlateIcon UFractureToolSelectInvert::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.SelectInvert". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.SelectInvert")
```

<a id="sym-219935"></a>

## UFractureToolSelectInvert::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 294 · function

```
void UFractureToolSelectInvert::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 294–298

```
296 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "SelectInvert", "Invert", "Invert current selection of bones.", EUserInterfaceActionType::Button, FInputChord())
297 Записывает в BindingContext->SelectInvert значение UICommandInfo
```

<a id="sym-219936"></a>

## UFractureToolSelectInvert::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 300 · function

```
void UFractureToolSelectInvert::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 300–306

```
302 Если (InToolkit.IsValid())
304   Вызывает SelectByMode(InToolkit.Pin().Get(), GeometryCollection::ESelectionMode::InverseGeometry)
```

<a id="sym-219937"></a>

## UFractureToolSelectLeaf::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 311 · function

```
FText UFractureToolSelectLeaf::GetDisplayText() const
```

AST · строки 311–314

```
313 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSelectLeaf", "Select Leaves"))
```

<a id="sym-219938"></a>

## UFractureToolSelectLeaf::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 316 · function

```
FText UFractureToolSelectLeaf::GetTooltipText() const
```

AST · строки 316–319

```
318 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSelectLeafTooltip", "Select leaf bones that represent rigid bodies at current level"))
```

<a id="sym-219939"></a>

## UFractureToolSelectLeaf::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 321 · function

```
FSlateIcon UFractureToolSelectLeaf::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.SelectLeaf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.SelectLeaf")
```

<a id="sym-219940"></a>

## UFractureToolSelectLeaf::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 326 · function

```
void UFractureToolSelectLeaf::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 326–330

```
328 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "SelectLeaf", "Leaf", "Select (rigid) leaf bones at current level.", EUserInterfaceActionType::Button, FInputChord())
329 Записывает в BindingContext->SelectLeaves значение UICommandInfo
```

<a id="sym-219941"></a>

## UFractureToolSelectLeaf::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 332 · function

```
void UFractureToolSelectLeaf::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 332–338

```
334 Если (InToolkit.IsValid())
336   Вызывает SelectByMode(InToolkit.Pin().Get(), GeometryCollection::ESelectionMode::Leaves)
```

<a id="sym-219942"></a>

## UFractureToolSelectCluster::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 343 · function

```
FText UFractureToolSelectCluster::GetDisplayText() const
```

AST · строки 343–346

```
345 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSelectCluster", "Select Clusters"))
```

<a id="sym-219943"></a>

## UFractureToolSelectCluster::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 348 · function

```
FText UFractureToolSelectCluster::GetTooltipText() const
```

AST · строки 348–351

```
350 Возвращает FText(NSLOCTEXT("Fracture", "FractureToolSelectClusterTooltip", "Select cluster bones at current level"))
```

<a id="sym-219944"></a>

## UFractureToolSelectCluster::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 353 · function

```
FSlateIcon UFractureToolSelectCluster::GetToolIcon() const
```

Возвращает результат FSlateIcon с аргументами "FractureEditorStyle", "FractureEditor.SelectCluster". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–356

```
355 Возвращает FSlateIcon("FractureEditorStyle", "FractureEditor.SelectCluster")
```

<a id="sym-219945"></a>

## UFractureToolSelectCluster::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 358 · function

```
void UFractureToolSelectCluster::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

AST · строки 358–362

```
360 Вызывает UI_COMMAND_EXT(BindingContext, UICommandInfo, "SelectCluster", "Cluster", "Select cluster bones at current level.", EUserInterfaceActionType::Button, FInputChord())
361 Записывает в BindingContext->SelectClusters значение UICommandInfo
```

<a id="sym-219946"></a>

## UFractureToolSelectCluster::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.cpp, строка 364 · function

```
void UFractureToolSelectCluster::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

AST · строки 364–370

```
366 Если (InToolkit.IsValid())
368   Вызывает SelectByMode(InToolkit.Pin().Get(), GeometryCollection::ESelectionMode::Clusters)
```

<a id="sym-219947"></a>

## UFractureToolSelectAll::UFractureToolSelectAll

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 24 · function

```
UFractureToolSelectAll::UFractureToolSelectAll(const FObjectInitializer & ObjInit)
```

AST · строки 24–24

```
24 Инициализирует — : Super(ObjInit)
24 Пустое тело функции.
```

<a id="sym-219948"></a>

## UFractureToolSelectAll::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 27 · prototype

```
FText UFractureToolSelectAll::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219896)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219949"></a>

## UFractureToolSelectAll::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 28 · prototype

```
FText UFractureToolSelectAll::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219897)

<a id="sym-219950"></a>

## UFractureToolSelectAll::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 29 · prototype

```
FSlateIcon UFractureToolSelectAll::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219898)

<a id="sym-219951"></a>

## UFractureToolSelectAll::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 30 · prototype

```
void UFractureToolSelectAll::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219899)

<a id="sym-219952"></a>

## UFractureToolSelectAll::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 31 · prototype

```
void UFractureToolSelectAll::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219900)

<a id="sym-219953"></a>

## UFractureToolSelectAll::SelectByMode

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 34 · prototype

```
void UFractureToolSelectAll::SelectByMode(FFractureEditorModeToolkit * InToolkit,GeometryCollection::ESelectionMode SelectionMode)
```

[Разбор связанной реализации](symbols-0220.md#sym-219901)

<a id="sym-219954"></a>

## UFractureToolSelectNone::UFractureToolSelectNone

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 44 · function

```
UFractureToolSelectNone::UFractureToolSelectNone(const FObjectInitializer & ObjInit)
```

AST · строки 44–44

```
44 Инициализирует — : Super(ObjInit)
44 Пустое тело функции.
```

<a id="sym-219955"></a>

## UFractureToolSelectNone::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 47 · prototype

```
FText UFractureToolSelectNone::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219902)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219956"></a>

## UFractureToolSelectNone::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 48 · prototype

```
FText UFractureToolSelectNone::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219903)

<a id="sym-219957"></a>

## UFractureToolSelectNone::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 49 · prototype

```
FSlateIcon UFractureToolSelectNone::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219904)

<a id="sym-219958"></a>

## UFractureToolSelectNone::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 50 · prototype

```
void UFractureToolSelectNone::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219905)

<a id="sym-219959"></a>

## UFractureToolSelectNone::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 51 · prototype

```
void UFractureToolSelectNone::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219906)

<a id="sym-219960"></a>

## UFractureToolSelectNeighbors::UFractureToolSelectNeighbors

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 61 · function

```
UFractureToolSelectNeighbors::UFractureToolSelectNeighbors(const FObjectInitializer & ObjInit)
```

AST · строки 61–61

```
61 Инициализирует — : Super(ObjInit)
61 Пустое тело функции.
```

<a id="sym-219961"></a>

## UFractureToolSelectNeighbors::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 64 · prototype

```
FText UFractureToolSelectNeighbors::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219907)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219962"></a>

## UFractureToolSelectNeighbors::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 65 · prototype

```
FText UFractureToolSelectNeighbors::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219908)

<a id="sym-219963"></a>

## UFractureToolSelectNeighbors::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 66 · prototype

```
FSlateIcon UFractureToolSelectNeighbors::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219909)

<a id="sym-219964"></a>

## UFractureToolSelectNeighbors::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 67 · prototype

```
void UFractureToolSelectNeighbors::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219910)

<a id="sym-219965"></a>

## UFractureToolSelectNeighbors::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 68 · prototype

```
void UFractureToolSelectNeighbors::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219911)

<a id="sym-219966"></a>

## UFractureToolSelectParent::UFractureToolSelectParent

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 78 · function

```
UFractureToolSelectParent::UFractureToolSelectParent(const FObjectInitializer & ObjInit)
```

AST · строки 78–78

```
78 Инициализирует — : Super(ObjInit)
78 Пустое тело функции.
```

<a id="sym-219967"></a>

## UFractureToolSelectParent::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 81 · prototype

```
FText UFractureToolSelectParent::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219912)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219968"></a>

## UFractureToolSelectParent::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 82 · prototype

```
FText UFractureToolSelectParent::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219913)

<a id="sym-219969"></a>

## UFractureToolSelectParent::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 83 · prototype

```
FSlateIcon UFractureToolSelectParent::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219914)

<a id="sym-219970"></a>

## UFractureToolSelectParent::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 84 · prototype

```
void UFractureToolSelectParent::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219915)

<a id="sym-219971"></a>

## UFractureToolSelectParent::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 85 · prototype

```
void UFractureToolSelectParent::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219916)

<a id="sym-219972"></a>

## UFractureToolSelectChildren::UFractureToolSelectChildren

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 95 · function

```
UFractureToolSelectChildren::UFractureToolSelectChildren(const FObjectInitializer & ObjInit)
```

AST · строки 95–95

```
95 Инициализирует — : Super(ObjInit)
95 Пустое тело функции.
```

<a id="sym-219973"></a>

## UFractureToolSelectChildren::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 98 · prototype

```
FText UFractureToolSelectChildren::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219917)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219974"></a>

## UFractureToolSelectChildren::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 99 · prototype

```
FText UFractureToolSelectChildren::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219918)

<a id="sym-219975"></a>

## UFractureToolSelectChildren::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 100 · prototype

```
FSlateIcon UFractureToolSelectChildren::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219919)

<a id="sym-219976"></a>

## UFractureToolSelectChildren::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 101 · prototype

```
void UFractureToolSelectChildren::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219920)

<a id="sym-219977"></a>

## UFractureToolSelectChildren::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 102 · prototype

```
void UFractureToolSelectChildren::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219921)

<a id="sym-219978"></a>

## UFractureToolSelectSiblings::UFractureToolSelectSiblings

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 111 · function

```
UFractureToolSelectSiblings::UFractureToolSelectSiblings(const FObjectInitializer & ObjInit)
```

AST · строки 111–111

```
111 Инициализирует — : Super(ObjInit)
111 Пустое тело функции.
```

<a id="sym-219979"></a>

## UFractureToolSelectSiblings::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 114 · prototype

```
FText UFractureToolSelectSiblings::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219922)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219980"></a>

## UFractureToolSelectSiblings::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 115 · prototype

```
FText UFractureToolSelectSiblings::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219923)

<a id="sym-219981"></a>

## UFractureToolSelectSiblings::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 116 · prototype

```
FSlateIcon UFractureToolSelectSiblings::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219924)

<a id="sym-219982"></a>

## UFractureToolSelectSiblings::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 117 · prototype

```
void UFractureToolSelectSiblings::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219925)

<a id="sym-219983"></a>

## UFractureToolSelectSiblings::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 118 · prototype

```
void UFractureToolSelectSiblings::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219926)

<a id="sym-219984"></a>

## UFractureToolSelectAllInLevel::UFractureToolSelectAllInLevel

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 128 · function

```
UFractureToolSelectAllInLevel::UFractureToolSelectAllInLevel(const FObjectInitializer & ObjInit)
```

AST · строки 128–128

```
128 Инициализирует — : Super(ObjInit)
128 Пустое тело функции.
```

<a id="sym-219985"></a>

## UFractureToolSelectAllInLevel::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 131 · prototype

```
FText UFractureToolSelectAllInLevel::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219927)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219986"></a>

## UFractureToolSelectAllInLevel::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 132 · prototype

```
FText UFractureToolSelectAllInLevel::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219928)

<a id="sym-219987"></a>

## UFractureToolSelectAllInLevel::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 133 · prototype

```
FSlateIcon UFractureToolSelectAllInLevel::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219929)

<a id="sym-219988"></a>

## UFractureToolSelectAllInLevel::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 134 · prototype

```
void UFractureToolSelectAllInLevel::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219930)

<a id="sym-219989"></a>

## UFractureToolSelectAllInLevel::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 135 · prototype

```
void UFractureToolSelectAllInLevel::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219931)

<a id="sym-219990"></a>

## UFractureToolSelectInvert::UFractureToolSelectInvert

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 145 · function

```
UFractureToolSelectInvert::UFractureToolSelectInvert(const FObjectInitializer & ObjInit)
```

AST · строки 145–145

```
145 Инициализирует — : Super(ObjInit)
145 Пустое тело функции.
```

<a id="sym-219991"></a>

## UFractureToolSelectInvert::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 148 · prototype

```
FText UFractureToolSelectInvert::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219932)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219992"></a>

## UFractureToolSelectInvert::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 149 · prototype

```
FText UFractureToolSelectInvert::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219933)

<a id="sym-219993"></a>

## UFractureToolSelectInvert::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 150 · prototype

```
FSlateIcon UFractureToolSelectInvert::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219934)

<a id="sym-219994"></a>

## UFractureToolSelectInvert::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 151 · prototype

```
void UFractureToolSelectInvert::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219935)

<a id="sym-219995"></a>

## UFractureToolSelectInvert::Execute

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 152 · prototype

```
void UFractureToolSelectInvert::Execute(TWeakPtr<FFractureEditorModeToolkit> InToolkit)
```

[Разбор связанной реализации](symbols-0220.md#sym-219936)

<a id="sym-219996"></a>

## UFractureToolSelectLeaf::UFractureToolSelectLeaf

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 162 · function

```
UFractureToolSelectLeaf::UFractureToolSelectLeaf(const FObjectInitializer & ObjInit)
```

AST · строки 162–162

```
162 Инициализирует — : Super(ObjInit)
162 Пустое тело функции.
```

<a id="sym-219997"></a>

## UFractureToolSelectLeaf::GetDisplayText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 165 · prototype

```
FText UFractureToolSelectLeaf::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219937)

Комментарий исходника

```
UFractureActionTool Interface
```

<a id="sym-219998"></a>

## UFractureToolSelectLeaf::GetTooltipText

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 166 · prototype

```
FText UFractureToolSelectLeaf::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219938)

<a id="sym-219999"></a>

## UFractureToolSelectLeaf::GetToolIcon

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 167 · prototype

```
FSlateIcon UFractureToolSelectLeaf::GetToolIcon() const
```

[Разбор связанной реализации](symbols-0220.md#sym-219939)

<a id="sym-220000"></a>

## UFractureToolSelectLeaf::RegisterUICommand

Plugins/Experimental/ChaosEditor/Source/FractureEditor/Private/FractureToolSelectors.h, строка 168 · prototype

```
void UFractureToolSelectLeaf::RegisterUICommand(FFractureEditorCommands * BindingContext)
```

[Разбор связанной реализации](symbols-0220.md#sym-219940)

