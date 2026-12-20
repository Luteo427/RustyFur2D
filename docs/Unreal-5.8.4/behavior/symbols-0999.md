# Записи 998001–999000

[По модулям](README.md) · [Предыдущий том](symbols-0998.md) · [Следующий том](symbols-1000.md)

<a id="sym-998001"></a>

## UAnimGraphNode_MakeDynamicAdditive::UAnimGraphNode_MakeDynamicAdditive

Source/Editor/AnimGraph/Private/AnimGraphNode_MakeDynamicAdditive.cpp, строка 15 · function

```
UAnimGraphNode_MakeDynamicAdditive::UAnimGraphNode_MakeDynamicAdditive(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-998002"></a>

## UAnimGraphNode_MakeDynamicAdditive::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_MakeDynamicAdditive.cpp, строка 20 · function

```
FLinearColor UAnimGraphNode_MakeDynamicAdditive::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.75f, 0.75f, 0.75f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FLinearColor(0.75f, 0.75f, 0.75f)
```

<a id="sym-998003"></a>

## UAnimGraphNode_MakeDynamicAdditive::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_MakeDynamicAdditive.cpp, строка 25 · function

```
FText UAnimGraphNode_MakeDynamicAdditive::GetTooltipText() const
```

AST · строки 25–28

```
27 Возвращает LOCTEXT("AnimGraphNode_MakeDynamicAdditive_Tooltip", "Create a dynamic additive pose (additive pose - base pose)")
```

<a id="sym-998004"></a>

## UAnimGraphNode_MakeDynamicAdditive::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_MakeDynamicAdditive.cpp, строка 30 · function

```
FText UAnimGraphNode_MakeDynamicAdditive::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_MakeDynamicAdditive_Title", "Make Dynamic Additive". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("AnimGraphNode_MakeDynamicAdditive_Title", "Make Dynamic Additive")
```

<a id="sym-998005"></a>

## UAnimGraphNode_MakeDynamicAdditive::GetNodeCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_MakeDynamicAdditive.cpp, строка 35 · function

```
FString UAnimGraphNode_MakeDynamicAdditive::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Animation|Blends". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает TEXT("Animation|Blends")
```

<a id="sym-998006"></a>

## UAnimGraphNode_MakeDynamicAdditive::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_MakeDynamicAdditive.cpp, строка 40 · function

```
void UAnimGraphNode_MakeDynamicAdditive::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

Передаёт управление Super::ValidateAnimNodeDuringCompilation с аргументами ForSkeleton, MessageLog. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
```

<a id="sym-998007"></a>

## UAnimGraphNode_MeshRefPose::UAnimGraphNode_MeshRefPose

Source/Editor/AnimGraph/Private/AnimGraphNode_MeshRefPose.cpp, строка 13 · function

```
UAnimGraphNode_MeshRefPose::UAnimGraphNode_MeshRefPose(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-998008"></a>

## UAnimGraphNode_MeshRefPose::GetNodeCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_MeshRefPose.cpp, строка 18 · function

```
FString UAnimGraphNode_MeshRefPose::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Animation|Poses". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает TEXT("Animation|Poses")
```

<a id="sym-998009"></a>

## UAnimGraphNode_MeshRefPose::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_MeshRefPose.cpp, строка 23 · function

```
FLinearColor UAnimGraphNode_MeshRefPose::GetNodeTitleColor() const
```

Возвращает результат FColor с аргументами 200, 100, 100. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает FColor(200, 100, 100)
```

<a id="sym-998010"></a>

## UAnimGraphNode_MeshRefPose::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_MeshRefPose.cpp, строка 28 · function

```
FText UAnimGraphNode_MeshRefPose::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_MeshRefPose_Tooltip", "Returns mesh space reference pose.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("AnimGraphNode_MeshRefPose_Tooltip", "Returns mesh space reference pose.")
```

<a id="sym-998011"></a>

## UAnimGraphNode_MeshRefPose::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_MeshRefPose.cpp, строка 33 · function

```
FText UAnimGraphNode_MeshRefPose::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_MeshRefPose_Title", "Mesh Space Ref Pose". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LOCTEXT("AnimGraphNode_MeshRefPose_Title", "Mesh Space Ref Pose")
```

<a id="sym-998012"></a>

## UAnimGraphNode_MeshRefPose::CreateOutputPins

Source/Editor/AnimGraph/Private/AnimGraphNode_MeshRefPose.cpp, строка 38 · function

```
void UAnimGraphNode_MeshRefPose::CreateOutputPins()
```

AST · строки 38–41

```
40 Вызывает CreatePin(EGPD_Output, UAnimationGraphSchema::PC_Struct, FComponentSpacePoseLink::StaticStruct(), TEXT("ComponentPose"))
```

<a id="sym-998013"></a>

## UAnimGraphNode_Mirror::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_Mirror.cpp, строка 19 · function

```
FLinearColor UAnimGraphNode_Mirror::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.7f, 0.7f, 0.7f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FLinearColor(0.7f, 0.7f, 0.7f)
```

<a id="sym-998014"></a>

## UAnimGraphNode_Mirror::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_Mirror.cpp, строка 24 · function

```
FText UAnimGraphNode_Mirror::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeToolTip", "Mirror Pose". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("NodeToolTip", "Mirror Pose")
```

<a id="sym-998015"></a>

## UAnimGraphNode_Mirror::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_Mirror.cpp, строка 29 · function

```
FText UAnimGraphNode_Mirror::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 29–41

```
31 Если (Node.GetMirrorDataTable())
33   Объявляет — FFormatNamedArguments Args;
34   Вызывает Args.Add(TEXT("AssetName"), FText::FromName(Node.GetMirrorDataTable()->GetFName()))
35   Возвращает FText::Format(LOCTEXT("MirrorWithAssetNodeTitle", "Mirror with {AssetName}"), Args)
37 Иначе
39   Возвращает LOCTEXT("MirrorNodeTitle", "Mirror")
```

<a id="sym-998016"></a>

## UAnimGraphNode_Mirror::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_Mirror.cpp, строка 43 · function

```
FText UAnimGraphNode_Mirror::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "NodeCategory", "Animation|Misc.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает LOCTEXT("NodeCategory", "Animation|Misc.")
```

<a id="sym-998017"></a>

## UAnimGraphNode_Mirror::GetOutputLinkAttributes

Source/Editor/AnimGraph/Private/AnimGraphNode_Mirror.cpp, строка 48 · function

```
void UAnimGraphNode_Mirror::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

AST · строки 48–54

```
50 Если (Node.GetBlendTimeOnMirrorStateChange() > 0.0)
52   Вызывает OutAttributes.Add(UE::Anim::IInertializationRequester::Attribute)
```

<a id="sym-998018"></a>

## UAnimGraphNode_Mirror::PreloadRequiredAssets

Source/Editor/AnimGraph/Private/AnimGraphNode_Mirror.cpp, строка 56 · function

```
void UAnimGraphNode_Mirror::PreloadRequiredAssets()
```

AST · строки 56–64

```
58 Если (Node.GetMirrorDataTable())
60   Вызывает PreloadObject(Node.GetMirrorDataTable())
61   Вызывает PreloadObject(Node.GetMirrorDataTable()->Skeleton)
63 Вызывает Super::PreloadRequiredAssets()
```

<a id="sym-998019"></a>

## UAnimGraphNode_Mirror::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_Mirror.cpp, строка 66 · function

```
void UAnimGraphNode_Mirror::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

AST · строки 66–84

```
68 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
70 Если (Node.GetMirrorDataTable() == nullptr)
72   Вызывает MessageLog.Error(TEXT("@@ does not have a mirror data table selected.  Please select a table or delete the node."), this)
74 Иначе
74   Если (ForSkeleton)
76     Объявляет — const USkeleton* MirrorTableSkeleton = Node.GetMirrorDataTable()->Skeleton;
77     Если (MirrorTableSkeleton == nullptr)
79       Вызывает MessageLog.Warning(TEXT("@@ has a mirror data table that has a missing skeleton. Please update the table or create a new table for the skeleton."), this)
83 Вызывает BindMirrorDataTableChangedDelegate()
```

<a id="sym-998020"></a>

## UAnimGraphNode_Mirror::PreEditChange

Source/Editor/AnimGraph/Private/AnimGraphNode_Mirror.cpp, строка 86 · function

```
void UAnimGraphNode_Mirror::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 86–97

```
88 Вызывает Super::PreEditChange(PropertyThatWillChange)
90 Если (PropertyThatWillChange && PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_Mirror, MirrorDataTable))
92   Если (Node.GetMirrorDataTable())
94     Вызывает Node.GetMirrorDataTable()->OnDataTableChanged().RemoveAll(this)
```

<a id="sym-998021"></a>

## UAnimGraphNode_Mirror::PostPlacedNewNode

Source/Editor/AnimGraph/Private/AnimGraphNode_Mirror.cpp, строка 99 · function

```
void UAnimGraphNode_Mirror::PostPlacedNewNode()
```

AST · строки 99–103

```
101 Вызывает Super::PostPlacedNewNode()
102 Вызывает BindMirrorDataTableChangedDelegate()
```

<a id="sym-998022"></a>

## UAnimGraphNode_Mirror::PostLoad

Source/Editor/AnimGraph/Private/AnimGraphNode_Mirror.cpp, строка 105 · function

```
void UAnimGraphNode_Mirror::PostLoad()
```

AST · строки 105–109

```
107 Вызывает Super::PostLoad()
108 Вызывает BindMirrorDataTableChangedDelegate()
```

<a id="sym-998023"></a>

## UAnimGraphNode_Mirror::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_Mirror.cpp, строка 111 · function

```
void UAnimGraphNode_Mirror::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 111–121

```
113 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
115 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_Mirror, MirrorDataTable))
117   Вызывает BindMirrorDataTableChangedDelegate()
120 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-998024"></a>

## UAnimGraphNode_Mirror::BindMirrorDataTableChangedDelegate

Source/Editor/AnimGraph/Private/AnimGraphNode_Mirror.cpp, строка 123 · function

```
void UAnimGraphNode_Mirror::BindMirrorDataTableChangedDelegate()
```

AST · строки 123–130

```
125 Если (Node.GetMirrorDataTable())
127   Вызывает Node.GetMirrorDataTable()->OnDataTableChanged().RemoveAll(this)
128   Вызывает Node.GetMirrorDataTable()->OnDataTableChanged().AddUObject(this, &UAnimGraphNode_Mirror::OnMirrorDataTableChanged)
```

<a id="sym-998025"></a>

## UAnimGraphNode_Mirror::OnMirrorDataTableChanged

Source/Editor/AnimGraph/Private/AnimGraphNode_Mirror.cpp, строка 132 · function

```
void UAnimGraphNode_Mirror::OnMirrorDataTableChanged()
```

AST · строки 132–139

```
134 Если (HasValidBlueprint())
136   Объявляет — UBlueprint* BP = GetBlueprint();
137   Записывает в BP->Status значение BS_Dirty
```

<a id="sym-998026"></a>

## UAnimGraphNode_Mirror::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_Mirror.cpp, строка 141 · function

```
void UAnimGraphNode_Mirror::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 141–246

```
143 Объявляет — auto LoadedAssetSetup = [](UEdGraphNode* NewNode, bool /*bIsTemplateNode*/, TWeakObjectPtr<UMirrorDataTable> MirrorDataTablePtr) { UAnimGraphNode_Mirror* MirrorNode = CastChecked<UAnimGraphNode_Mirror>(NewNode); MirrorNode->Node.SetMirrorDataTable(MirrorDataTablePtr.Get()); };
149 Объявляет — auto UnloadedAssetSetup = [](UEdGraphNode* NewNode, bool bIsTemplateNode, const FAssetData AssetData) { UAnimGraphNode_Mirror* MirrorNode = CastChecked<UAnimGraphNode_Mirror>(NewNode); if (bIsTemplateNode) { AssetData.GetTagValue("Skeleton", MirrorNode->UnloadedSkeletonName); } else { UMirrorDataTable* MirrorTable = Cast<UMirrorDataTable>(AssetData.GetAsset()); check(MirrorTable != nullptr); MirrorNode->Node.SetMirrorDataTable(MirrorTable); } };
164 Объявляет — const UObject* QueryObject = ActionRegistrar.GetActionKeyFilter();
165 Если (QueryObject == nullptr)
167   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
169   Объявляет — FARFilter Filter;
170   Вызывает Filter.ClassPaths.Add(UMirrorDataTable::StaticClass()->GetClassPathName())
172   Записывает в Filter.bRecursiveClasses значение true
174   Объявляет — TArray<FAssetData> MirrorDataTableList;
175   Вызывает AssetRegistryModule.Get().GetAssets(Filter, /*out*/MirrorDataTableList)
177   Цикл — for (auto AssetIt = MirrorDataTableList.CreateConstIterator(); AssetIt; ++AssetIt)
179     Объявляет — const FAssetData& Asset = *AssetIt;
181     Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
182     Если (Asset.IsAssetLoaded())
184       Объявляет — UMirrorDataTable* MirrorDataTable = Cast<UMirrorDataTable>(Asset.GetAsset());
185       Если (MirrorDataTable)
187         Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(LoadedAssetSetup, TWeakObjectPtr<UMirrorDataTable>(MirrorDataTable))
188         Записывает в NodeSpawner->DefaultMenuSignature.MenuName значение GetTitleGivenAssetInfo(FText::FromName(MirrorDataTable->GetFName()))
191     Иначе
193       Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(UnloadedAssetSetup, Asset)
194       Записывает в NodeSpawner->DefaultMenuSignature.MenuName значение GetTitleGivenAssetInfo(FText::FromName(Asset.AssetName))
196     Вызывает ActionRegistrar.AddBlueprintAction(Asset, NodeSpawner)
199 Иначе
199   Если (const UMirrorDataTable* MirrorDataTable = Cast<UMirrorDataTable>(QueryObject))
201     Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
203     Объявляет — TWeakObjectPtr<UMirrorDataTable> MirrorDataTablePtr = MakeWeakObjectPtr(const_cast<UMirrorDataTable*>(MirrorDataTable));
204     Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(LoadedAssetSetup, MirrorDataTablePtr)
205     Записывает в NodeSpawner->DefaultMenuSignature.MenuName значение GetTitleGivenAssetInfo(FText::FromName(MirrorDataTablePtr->GetFName()))
206     Записывает в NodeSpawner->DefaultMenuSignature.Tooltip значение GetTitleGivenAssetInfo(FText::FromString(MirrorDataTablePtr->GetPathName()))
208     Вызывает ActionRegistrar.AddBlueprintAction(QueryObject, NodeSpawner)
210   Иначе
210     Если (QueryObject == GetClass())
212       Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
213       Объявляет — FARFilter Filter;
214       Вызывает Filter.ClassPaths.Add(UMirrorDataTable::StaticClass()->GetClassPathName())
215       Записывает в Filter.bRecursiveClasses значение true
217       Объявляет — TArray<FAssetData> MirrorDataTableList;
218       Вызывает AssetRegistryModule.Get().GetAssets(Filter, /*out*/MirrorDataTableList)
220       Цикл — for (auto AssetIt = MirrorDataTableList.CreateConstIterator(); AssetIt; ++AssetIt)
222         Объявляет — const FAssetData& Asset = *AssetIt;
223         Если (Asset.IsAssetLoaded())
225           Переходит к следующей итерации — continue;
228         Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
229         Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(UnloadedAssetSetup, Asset)
231         Записывает в NodeSpawner->DefaultMenuSignature.MenuName значение GetTitleGivenAssetInfo(FText::FromName(Asset.AssetName))
232         Записывает в NodeSpawner->DefaultMenuSignature.Tooltip значение GetTitleGivenAssetInfo(FText::FromString(Asset.GetObjectPathString()))
233         Вызывает ActionRegistrar.AddBlueprintAction(Asset, NodeSpawner)
237 Объявляет — UClass* ActionKey = GetClass();
238 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
242   Объявляет — UBlueprintNodeSpawner* EmptyNodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
243   Записывает в EmptyNodeSpawner->DefaultMenuSignature.MenuName значение FText(LOCTEXT("MirrorNodeTitle", "Mirror"))
244   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, EmptyNodeSpawner)
```

<a id="sym-998027"></a>

## UAnimGraphNode_Mirror::GetMenuActions::__anonc80e62530102

Source/Editor/AnimGraph/Private/AnimGraphNode_Mirror.cpp, строка 144 · function

```
UAnimGraphNode_Mirror::GetMenuActions::__anonc80e62530102(UEdGraphNode* NewNode, bool , TWeakObjectPtr<UMirrorDataTable> MirrorDataTablePtr)
```

Лямбда AST · строки 144–147

```
143 Захват лямбды — []
145 Объявляет — UAnimGraphNode_Mirror* MirrorNode = CastChecked<UAnimGraphNode_Mirror>(NewNode);
146 Вызывает MirrorNode->Node.SetMirrorDataTable(MirrorDataTablePtr.Get())
```

<a id="sym-998028"></a>

## UAnimGraphNode_Mirror::GetMenuActions::__anonc80e62530202

Source/Editor/AnimGraph/Private/AnimGraphNode_Mirror.cpp, строка 150 · function

```
UAnimGraphNode_Mirror::GetMenuActions::__anonc80e62530202(UEdGraphNode* NewNode, bool bIsTemplateNode, const FAssetData AssetData)
```

Лямбда AST · строки 150–162

```
149 Захват лямбды — []
151 Объявляет — UAnimGraphNode_Mirror* MirrorNode = CastChecked<UAnimGraphNode_Mirror>(NewNode);
152 Если (bIsTemplateNode)
154   Вызывает AssetData.GetTagValue("Skeleton", MirrorNode->UnloadedSkeletonName)
156 Иначе
158   Объявляет — UMirrorDataTable* MirrorTable = Cast<UMirrorDataTable>(AssetData.GetAsset());
159   Вызывает check(MirrorTable != nullptr)
160   Вызывает MirrorNode->Node.SetMirrorDataTable(MirrorTable)
```

<a id="sym-998029"></a>

## UAnimGraphNode_Mirror::HasMirrorDataTableForBlueprints

Source/Editor/AnimGraph/Private/AnimGraphNode_Mirror.cpp, строка 248 · function

```
bool UAnimGraphNode_Mirror::HasMirrorDataTableForBlueprints(const TArray<UBlueprint * > & Blueprints) const
```

AST · строки 248–287

```
251 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
252 Объявляет — FARFilter Filter;
253 Вызывает Filter.ClassPaths.Add(UMirrorDataTable::StaticClass()->GetClassPathName())
255 Записывает в Filter.bRecursiveClasses значение true
256 Объявляет — TArray<FAssetData> MirrorDataTableList;
257 Вызывает AssetRegistryModule.Get().GetAssets(Filter, MirrorDataTableList)
259 Перебор — for (UBlueprint* Blueprint : Blueprints)
261   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Blueprint))
263     Цикл — for (auto AssetIt = MirrorDataTableList.CreateConstIterator(); AssetIt; ++AssetIt)
265       Объявляет — const FAssetData& Asset = *AssetIt;
266       Если (Asset.IsAssetLoaded())
268         Объявляет — UMirrorDataTable* MirrorDataTable = Cast<UMirrorDataTable>(Asset.GetAsset());
269         Если (AnimBlueprint->TargetSkeleton && AnimBlueprint->TargetSkeleton->IsCompatibleForEditor(MirrorDataTable->Skeleton))
271           Возвращает true
274       Иначе
276         Объявляет — FString TableSkeletonName;
277         Вызывает Asset.GetTagValue("Skeleton", TableSkeletonName)
278         Если (AnimBlueprint->TargetSkeleton && AnimBlueprint->TargetSkeleton->GetName() == TableSkeletonName)
280           Возвращает true
286 Возвращает false
```

<a id="sym-998030"></a>

## UAnimGraphNode_Mirror::IsActionFilteredOut

Source/Editor/AnimGraph/Private/AnimGraphNode_Mirror.cpp, строка 289 · function

```
bool UAnimGraphNode_Mirror::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

AST · строки 289–334

```
291 Объявляет — bool bIsFilteredOut = false;
292 Объявляет — FBlueprintActionContext const& FilterContext = Filter.Context;
294 Перебор — for (UBlueprint* Blueprint : FilterContext.Blueprints)
296   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Blueprint))
298     Объявляет — UMirrorDataTable* MirrorDataTable = Node.GetMirrorDataTable();
299     Если (MirrorDataTable)
301       Если (AnimBlueprint->TargetSkeleton == nullptr || !AnimBlueprint->TargetSkeleton->IsCompatibleForEditor(MirrorDataTable->Skeleton))
304         Записывает в bIsFilteredOut значение true
305         Выходит из ближайшего цикла или switch — break;
308     Иначе
308       Если (!UnloadedSkeletonName.IsEmpty())
310         Если (AnimBlueprint->TargetSkeleton == nullptr || !AnimBlueprint->TargetSkeleton->IsCompatibleForEditor(UnloadedSkeletonName))
312           Записывает в bIsFilteredOut значение true
313           Выходит из ближайшего цикла или switch — break;
316       Иначе
319         Если (HasMirrorDataTableForBlueprints(FilterContext.Blueprints))
321           Записывает в bIsFilteredOut значение true
322           Выходит из ближайшего цикла или switch — break;
326   Иначе
329     Записывает в bIsFilteredOut значение true
330     Выходит из ближайшего цикла или switch — break;
333 Возвращает bIsFilteredOut
```

<a id="sym-998031"></a>

## UAnimGraphNode_Mirror::GetTitleGivenAssetInfo

Source/Editor/AnimGraph/Private/AnimGraphNode_Mirror.cpp, строка 336 · function

```
FText UAnimGraphNode_Mirror::GetTitleGivenAssetInfo(const FText & AssetName)
```

AST · строки 336–342

```
338 Объявляет — FFormatNamedArguments Args;
339 Вызывает Args.Add(TEXT("AssetName"), AssetName)
341 Возвращает FText::Format(LOCTEXT("MirrorNodeTitle_WithAsset", "Mirror with {AssetName}"), Args)
```

<a id="sym-998032"></a>

## UAnimGraphNode_Mirror::SupportsAssetClass

Source/Editor/AnimGraph/Private/AnimGraphNode_Mirror.cpp, строка 344 · function

```
EAnimAssetHandlerType UAnimGraphNode_Mirror::SupportsAssetClass(const UClass * AssetClass) const
```

AST · строки 344–354

```
346 Если (AssetClass->IsChildOf(UMirrorDataTable::StaticClass()))
348   Возвращает EAnimAssetHandlerType::PrimaryHandler
350 Иначе
352   Возвращает EAnimAssetHandlerType::NotSupported
```

<a id="sym-998033"></a>

## UAnimGraphNode_ModifyBone::UAnimGraphNode_ModifyBone

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyBone.cpp, строка 15 · function

```
UAnimGraphNode_ModifyBone::UAnimGraphNode_ModifyBone(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-998034"></a>

## UAnimGraphNode_ModifyBone::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyBone.cpp, строка 20 · function

```
void UAnimGraphNode_ModifyBone::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

AST · строки 20–49

```
23 Если (ForSkeleton && !ForSkeleton->HasAnyFlags(RF_NeedPostLoad))
25   Если (ForSkeleton->GetReferenceSkeleton().FindBoneIndex(Node.BoneToModify.BoneName) == INDEX_NONE)
27     Если (Node.BoneToModify.BoneName == NAME_None)
29       Вызывает MessageLog.Warning(*LOCTEXT("NoBoneSelectedToModify", "@@ - You must pick a bone to modify").ToString(), this)
31     Иначе
33       Объявляет — FFormatNamedArguments Args;
34       Вызывает Args.Add(TEXT("BoneName"), FText::FromName(Node.BoneToModify.BoneName))
36       Объявляет — FText Msg = FText::Format(LOCTEXT("NoBoneFoundToModify", "@@ - Bone {BoneName} not found in Skeleton"), Args);
38       Вызывает MessageLog.Warning(*Msg.ToString(), this)
43 Если ((Node.TranslationMode == BMM_Ignore) && (Node.RotationMode == BMM_Ignore) && (Node.ScaleMode == BMM_Ignore))
45   Вызывает MessageLog.Warning(*LOCTEXT("NothingToModify", "@@ - No components to modify selected.  Either Rotation, Translation, or Scale should be set to something other than Ignore").ToString(), this)
48 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
```

<a id="sym-998035"></a>

## UAnimGraphNode_ModifyBone::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyBone.cpp, строка 51 · function

```
FText UAnimGraphNode_ModifyBone::GetControllerDescription() const
```

AST · строки 51–54

```
53 Возвращает LOCTEXT("TransformModifyBone", "Transform (Modify) Bone")
```

<a id="sym-998036"></a>

## UAnimGraphNode_ModifyBone::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyBone.cpp, строка 56 · function

```
FText UAnimGraphNode_ModifyBone::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_ModifyBone_Tooltip", "The Transform Bone node alters the transform - i.e. Translation, Rotation, or Scale - of the bone". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает LOCTEXT("AnimGraphNode_ModifyBone_Tooltip", "The Transform Bone node alters the transform - i.e. Translation, Rotation, or Scale - of the bone")
```

<a id="sym-998037"></a>

## UAnimGraphNode_ModifyBone::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyBone.cpp, строка 61 · function

```
FText UAnimGraphNode_ModifyBone::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 61–86

```
63 Если ((TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle) && (Node.BoneToModify.BoneName == NAME_None))
65   Возвращает GetControllerDescription()
69 Иначе
71   Объявляет — FFormatNamedArguments Args;
72   Вызывает Args.Add(TEXT("ControllerDescription"), GetControllerDescription())
73   Вызывает Args.Add(TEXT("BoneName"), FText::FromName(Node.BoneToModify.BoneName))
76   Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
78     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_ModifyBone_ListTitle", "{ControllerDescription} - Bone: {BoneName}"), Args), this)
80   Иначе
82     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_ModifyBone_Title", "{ControllerDescription}\nBone: {BoneName}"), Args), this)
85 Возвращает CachedNodeTitles[TitleType]
```

<a id="sym-998038"></a>

## UAnimGraphNode_ModifyBone::CopyNodeDataToPreviewNode

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyBone.cpp, строка 88 · function

```
void UAnimGraphNode_ModifyBone::CopyNodeDataToPreviewNode(FAnimNode_Base * InPreviewNode)
```

AST · строки 88–106

```
90 Объявляет — FAnimNode_ModifyBone* ModifyBone = static_cast<FAnimNode_ModifyBone*>(InPreviewNode);
93 Записывает в ModifyBone->Translation значение Node.Translation
94 Записывает в ModifyBone->Rotation значение Node.Rotation
95 Записывает в ModifyBone->Scale значение Node.Scale
98 Записывает в ModifyBone->TranslationMode значение Node.TranslationMode
99 Записывает в ModifyBone->RotationMode значение Node.RotationMode
100 Записывает в ModifyBone->ScaleMode значение Node.ScaleMode
103 Записывает в ModifyBone->TranslationSpace значение Node.TranslationSpace
104 Записывает в ModifyBone->RotationSpace значение Node.RotationSpace
105 Записывает в ModifyBone->ScaleSpace значение Node.ScaleSpace
```

<a id="sym-998039"></a>

## UAnimGraphNode_ModifyBone::GetEditorMode

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyBone.cpp, строка 108 · function

```
FEditorModeID UAnimGraphNode_ModifyBone::GetEditorMode() const
```

AST · строки 108–111

```
110 Возвращает AnimNodeEditModes::ModifyBone
```

<a id="sym-998040"></a>

## UAnimGraphNode_ModifyBone::CopyPinDefaultsToNodeData

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyBone.cpp, строка 113 · function

```
void UAnimGraphNode_ModifyBone::CopyPinDefaultsToNodeData(UEdGraphPin * InPin)
```

AST · строки 113–127

```
115 Если (InPin->GetName() == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ModifyBone, Translation))
117   Вызывает GetDefaultValue(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ModifyBone, Translation), Node.Translation)
119 Иначе
119   Если (InPin->GetName() == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ModifyBone, Rotation))
121     Вызывает GetDefaultValue(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ModifyBone, Rotation), Node.Rotation)
123   Иначе
123     Если (InPin->GetName() == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ModifyBone, Scale))
125       Вызывает GetDefaultValue(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_ModifyBone, Scale), Node.Scale)
```

<a id="sym-998041"></a>

## UAnimGraphNode_ModifyCurve::UAnimGraphNode_ModifyCurve

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyCurve.cpp, строка 22 · function

```
UAnimGraphNode_ModifyCurve::UAnimGraphNode_ModifyCurve()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-998042"></a>

## UAnimGraphNode_ModifyCurve::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyCurve.cpp, строка 26 · function

```
FText UAnimGraphNode_ModifyCurve::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_ModifyCurve_Category", "Animation|Curves". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("AnimGraphNode_ModifyCurve_Category", "Animation|Curves")
```

<a id="sym-998043"></a>

## UAnimGraphNode_ModifyCurve::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyCurve.cpp, строка 31 · function

```
FText UAnimGraphNode_ModifyCurve::GetTooltipText() const
```

Возвращает результат GetNodeTitle с аргументами ENodeTitleType::ListView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает GetNodeTitle(ENodeTitleType::ListView)
```

<a id="sym-998044"></a>

## UAnimGraphNode_ModifyCurve::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyCurve.cpp, строка 36 · function

```
FText UAnimGraphNode_ModifyCurve::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_ModifyCurve_Title", "Modify Curve". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает LOCTEXT("AnimGraphNode_ModifyCurve_Title", "Modify Curve")
```

<a id="sym-998045"></a>

## UAnimGraphNode_ModifyCurve::GetAddCurveMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyCurve.cpp, строка 41 · function

```
void UAnimGraphNode_ModifyCurve::GetAddCurveMenuActions(FMenuBuilder & MenuBuilder) const
```

AST · строки 41–84

```
43 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NewCurveLabel", "New Curve..."), LOCTEXT("NewCurveToolTip", "Adds a new curve to modify"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { FSlateApplication::Get().DismissAllMenus(); TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("NewCurvePopupLabel", "New Curve Name")) .OnTextCommitted_Lambda([this](FText InText, ETextCommit::Type InCommitType) { FSlateApplication::Get().DismissAllMenus(); const_cast<UAnimGraphNode_ModifyCurve*>(this)->AddCurvePin(*InText.ToString()); }); FSlateApplication& SlateApp = FSlateApplication::Get(); SlateApp.PushMenu( SlateApp.GetInteractiveTopLevelWindows()[0], FWidgetPath(), TextEntry, SlateApp.GetCursorPos(), FPopupTransitionEffect::TypeInPopup ); })) )
71 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
72 Объявляет — TSharedRef<SWidget> CurvePicker = PersonaModule.CreateCurvePicker(GetAnimBlueprint()->TargetSkeleton, FOnCurvePicked::CreateLambda([this](const FName& InName) { FSlateApplication::Get().DismissAllMenus(); const_cast<UAnimGraphNode_ModifyCurve*>(this)->AddCurvePin(InName); }), FIsCurveNameMarkedForExclusion::CreateLambda([this](const FName& InName) { return Node.CurveNames.Contains(InName); }));
83 Вызывает MenuBuilder.AddWidget(CurvePicker, FText::GetEmpty(), true, false)
```

<a id="sym-998046"></a>

## UAnimGraphNode_ModifyCurve::GetAddCurveMenuActions::__anonf5c835a50102

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyCurve.cpp, строка 48 · function

```
UAnimGraphNode_ModifyCurve::GetAddCurveMenuActions::__anonf5c835a50102()
```

Лямбда AST · строки 48–68

```
47 Захват лямбды — [this]
49 Вызывает FSlateApplication::Get().DismissAllMenus()
51 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("NewCurvePopupLabel", "New Curve Name")) .OnTextCommitted_Lambda([this](FText InText, ETextCommit::Type InCommitType) { FSlateApplication::Get().DismissAllMenus(); const_cast<UAnimGraphNode_ModifyCurve*>(this)->AddCurvePin(*InText.ToString()); });
60 Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
61 Вызывает SlateApp.PushMenu( SlateApp.GetInteractiveTopLevelWindows()[0], FWidgetPath(), TextEntry, SlateApp.GetCursorPos(), FPopupTransitionEffect::TypeInPopup )
```

<a id="sym-998047"></a>

## UAnimGraphNode_ModifyCurve::GetAddCurveMenuActions::__anonf5c835a50102::__anonf5c835a50202

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyCurve.cpp, строка 55 · function

```
UAnimGraphNode_ModifyCurve::GetAddCurveMenuActions::__anonf5c835a50102::__anonf5c835a50202(FText InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 55–58

```
54 Захват лямбды — [this]
56 Вызывает FSlateApplication::Get().DismissAllMenus()
57 Вызывает const_cast<UAnimGraphNode_ModifyCurve*>(this)->AddCurvePin(*InText.ToString())
```

<a id="sym-998048"></a>

## UAnimGraphNode_ModifyCurve::GetAddCurveMenuActions::__anonf5c835a50302

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyCurve.cpp, строка 74 · function

```
UAnimGraphNode_ModifyCurve::GetAddCurveMenuActions::__anonf5c835a50302(const FName& InName)
```

Лямбда AST · строки 74–77

```
73 Захват лямбды — [this]
75 Вызывает FSlateApplication::Get().DismissAllMenus()
76 Вызывает const_cast<UAnimGraphNode_ModifyCurve*>(this)->AddCurvePin(InName)
```

<a id="sym-998049"></a>

## UAnimGraphNode_ModifyCurve::GetAddCurveMenuActions::__anonf5c835a50402

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyCurve.cpp, строка 79 · function

```
UAnimGraphNode_ModifyCurve::GetAddCurveMenuActions::__anonf5c835a50402(const FName& InName)
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [this]
80 Возвращает Node.CurveNames.Contains(InName)
```

<a id="sym-998050"></a>

## UAnimGraphNode_ModifyCurve::GetRemoveCurveMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyCurve.cpp, строка 86 · function

```
void UAnimGraphNode_ModifyCurve::GetRemoveCurveMenuActions(FMenuBuilder & MenuBuilder) const
```

AST · строки 86–93

```
88 Перебор — for (FName CurveName : Node.CurveNames)
90   Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateUObject(const_cast<UAnimGraphNode_ModifyCurve*>(this), &UAnimGraphNode_ModifyCurve::RemoveCurvePin, CurveName));
91   Вызывает MenuBuilder.AddMenuEntry(FText::FromName(CurveName), FText::GetEmpty(), FSlateIcon(), Action)
```

<a id="sym-998051"></a>

## UAnimGraphNode_ModifyCurve::GetNodeContextMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyCurve.cpp, строка 95 · function

```
void UAnimGraphNode_ModifyCurve::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 95–139

```
97 Если (!Context->bIsDebugging)
99   Объявляет — FToolMenuSection& Section = Menu->AddSection("AnimGraphNodeModifyCurve", LOCTEXT("ModifyCurve", "Modify Curve"));
102   Если (Context->Pin != NULL)
105     Объявляет — FProperty* AssociatedProperty;
106     Объявляет — int32 ArrayIndex;
107     Вызывает GetPinAssociatedProperty(GetFNodeType(), Context->Pin, /*out*/ AssociatedProperty, /*out*/ ArrayIndex)
109     Если (AssociatedProperty != nullptr)
111       Объявляет — FName PinPropertyName = AssociatedProperty->GetFName();
113       Если (PinPropertyName == GET_MEMBER_NAME_CHECKED(FAnimNode_ModifyCurve, CurveValues) && Context->Pin->Direction == EGPD_Input)
115         Объявляет — FString PinName = Context->Pin->PinFriendlyName.ToString();
116         Объявляет — FUIAction Action = FUIAction(FExecuteAction::CreateUObject(const_cast<UAnimGraphNode_ModifyCurve*>(this), &UAnimGraphNode_ModifyCurve::RemoveCurvePin, FName(*PinName)));
117         Объявляет — FText RemovePinLabelText = FText::Format(LOCTEXT("RemoveThisPin", "Remove This Curve Pin: {0}"), FText::FromString(PinName));
118         Вызывает Section.AddMenuEntry("RemoveThisPin", RemovePinLabelText, LOCTEXT("RemoveThisPinTooltip", "Remove this curve pin from this node"), FSlateIcon(), Action)
123   Вызывает Section.AddSubMenu( "AddCurvePin", LOCTEXT("AddCurvePin", "Add Curve Pin"), LOCTEXT("AddCurvePinTooltip", "Add a new pin to drive a curve"), FNewMenuDelegate::CreateUObject(this, &UAnimGraphNode_ModifyCurve::GetAddCurveMenuActions))
130   Если (Node.CurveNames.Num() > 0)
132     Вызывает Section.AddSubMenu( "RemoveCurvePin", LOCTEXT("RemoveCurvePin", "Remove Curve Pin"), LOCTEXT("RemoveCurvePinTooltip", "Remove a pin driving a curve"), FNewMenuDelegate::CreateUObject(this, &UAnimGraphNode_ModifyCurve::GetRemoveCurveMenuActions))
```

<a id="sym-998052"></a>

## UAnimGraphNode_ModifyCurve::RemoveCurvePin

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyCurve.cpp, строка 141 · function

```
void UAnimGraphNode_ModifyCurve::RemoveCurvePin(FName CurveName)
```

AST · строки 141–155

```
144 Объявляет — int32 CurveIndex = Node.CurveNames.Find(CurveName);
145 Если (CurveIndex != INDEX_NONE)
147   Объявляет — FScopedTransaction Transaction( LOCTEXT("RemoveCurvePinTrans", "Remove Curve Pin") );
148   Вызывает Modify()
150   Вызывает Node.RemoveCurve(CurveIndex)
152   Вызывает ReconstructNode()
153   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-998053"></a>

## UAnimGraphNode_ModifyCurve::AddCurvePin

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyCurve.cpp, строка 157 · function

```
void UAnimGraphNode_ModifyCurve::AddCurvePin(FName CurveName)
```

AST · строки 157–171

```
160 Объявляет — int32 CurveIndex = Node.CurveNames.Find(CurveName);
161 Если (CurveIndex == INDEX_NONE)
163   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddCurvePinTrans", "Add Curve Pin"));
164   Вызывает Modify()
166   Вызывает Node.AddCurve(CurveName, 0.f)
168   Вызывает ReconstructNode()
169   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-998054"></a>

## UAnimGraphNode_ModifyCurve::CustomizePinData

Source/Editor/AnimGraph/Private/AnimGraphNode_ModifyCurve.cpp, строка 174 · function

```
void UAnimGraphNode_ModifyCurve::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 174–183

```
176 Если (SourcePropertyName == GET_MEMBER_NAME_CHECKED(FAnimNode_ModifyCurve, CurveValues))
178   Если (Node.CurveNames.IsValidIndex(ArrayIndex))
180     Записывает в Pin->PinFriendlyName значение FText::FromName(Node.CurveNames[ArrayIndex])
```

<a id="sym-998055"></a>

## UAnimGraphNode_MultiWayBlend::UAnimGraphNode_MultiWayBlend

Source/Editor/AnimGraph/Private/AnimGraphNode_MultiWayBlend.cpp, строка 17 · function

```
UAnimGraphNode_MultiWayBlend::UAnimGraphNode_MultiWayBlend(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–20

```
18 Инициализирует — : Super(ObjectInitializer)
19 Пустое тело функции.
```

<a id="sym-998056"></a>

## UAnimGraphNode_MultiWayBlend::GetNodeCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_MultiWayBlend.cpp, строка 22 · function

```
FString UAnimGraphNode_MultiWayBlend::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Animation|Blends". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает TEXT("Animation|Blends")
```

<a id="sym-998057"></a>

## UAnimGraphNode_MultiWayBlend::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_MultiWayBlend.cpp, строка 27 · function

```
FLinearColor UAnimGraphNode_MultiWayBlend::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.75f, 0.75f, 0.75f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает FLinearColor(0.75f, 0.75f, 0.75f)
```

<a id="sym-998058"></a>

## UAnimGraphNode_MultiWayBlend::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_MultiWayBlend.cpp, строка 32 · function

```
FText UAnimGraphNode_MultiWayBlend::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "MultiWayBlendTooltip", "Blend multiple poses together by Alpha". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("MultiWayBlendTooltip", "Blend multiple poses together by Alpha")
```

<a id="sym-998059"></a>

## UAnimGraphNode_MultiWayBlend::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_MultiWayBlend.cpp, строка 37 · function

```
FText UAnimGraphNode_MultiWayBlend::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Blend", "Blend Multi". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает LOCTEXT("Blend", "Blend Multi")
```

<a id="sym-998060"></a>

## UAnimGraphNode_MultiWayBlend::GetNodeContextMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_MultiWayBlend.cpp, строка 42 · function

```
void UAnimGraphNode_MultiWayBlend::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 42–62

```
44 Если (!Context->bIsDebugging)
47   Объявляет — FToolMenuSection& Section = Menu->AddSection("AnimGraphBlendMulti", LOCTEXT("BlendMultiHeader", "BlendMulti"));
48   Если (Context->Pin != NULL)
51     Если (Context->Pin->Direction == EGPD_Input)
53       Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().RemoveBlendListPin)
56   Иначе
58     Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().AddBlendListPin)
```

<a id="sym-998061"></a>

## UAnimGraphNode_MultiWayBlend::PostEditUndo

Source/Editor/AnimGraph/Private/AnimGraphNode_MultiWayBlend.cpp, строка 64 · function

```
void UAnimGraphNode_MultiWayBlend::PostEditUndo()
```

AST · строки 64–69

```
66 Вызывает Super::PostEditUndo()
68 Вызывает Node.UpdateCachedAlphas()
```

<a id="sym-998062"></a>

## UAnimGraphNode_MultiWayBlend::AddPinToBlendNode

Source/Editor/AnimGraph/Private/AnimGraphNode_MultiWayBlend.cpp, строка 71 · function

```
void UAnimGraphNode_MultiWayBlend::AddPinToBlendNode()
```

AST · строки 71–80

```
73 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddBlendMultiPin", "AddBlendMultiPin"));
74 Вызывает Modify()
76 Вызывает Node.AddPose()
77 Вызывает ReconstructNode()
79 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-998063"></a>

## UAnimGraphNode_MultiWayBlend::RemovePinFromBlendNode

Source/Editor/AnimGraph/Private/AnimGraphNode_MultiWayBlend.cpp, строка 82 · function

```
void UAnimGraphNode_MultiWayBlend::RemovePinFromBlendNode(UEdGraphPin * Pin)
```

AST · строки 82–102

```
84 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveBlendMultiPin", "RemoveBlendMultiPin"));
85 Вызывает Modify()
87 Объявляет — FProperty* AssociatedProperty;
88 Объявляет — int32 ArrayIndex;
89 Вызывает GetPinAssociatedProperty(GetFNodeType(), Pin, /*out*/ AssociatedProperty, /*out*/ ArrayIndex)
91 Если (ArrayIndex != INDEX_NONE)
95   Записывает в RemovedPinArrayIndex значение ArrayIndex
96   Вызывает Node.RemovePose(ArrayIndex)
99   Вызывает ReconstructNode()
100   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-998064"></a>

## UAnimGraphNode_MultiWayBlend::PostPlacedNewNode

Source/Editor/AnimGraph/Private/AnimGraphNode_MultiWayBlend.cpp, строка 104 · function

```
void UAnimGraphNode_MultiWayBlend::PostPlacedNewNode()
```

AST · строки 104–112

```
106 Вызывает Super::PostPlacedNewNode()
109 Вызывает Node.AddPose()
110 Вызывает Node.AddPose()
111 Вызывает ReconstructNode()
```

<a id="sym-998065"></a>

## UAnimGraphNode_MultiWayBlend::ReallocatePinsDuringReconstruction

Source/Editor/AnimGraph/Private/AnimGraphNode_MultiWayBlend.cpp, строка 114 · function

```
void UAnimGraphNode_MultiWayBlend::ReallocatePinsDuringReconstruction(TArray<UEdGraphPin * > & OldPins)
```

AST · строки 114–126

```
116 Вызывает Super::ReallocatePinsDuringReconstruction(OldPins)
119 Если (RemovedPinArrayIndex != INDEX_NONE)
121   Вызывает RemovePinsFromOldPins(OldPins, RemovedPinArrayIndex)
124   Записывает в RemovedPinArrayIndex значение INDEX_NONE
```

<a id="sym-998066"></a>

## UAnimGraphNode_MultiWayBlend::RemovePinsFromOldPins

Source/Editor/AnimGraph/Private/AnimGraphNode_MultiWayBlend.cpp, строка 128 · function

```
void UAnimGraphNode_MultiWayBlend::RemovePinsFromOldPins(TArray<UEdGraphPin * > & OldPins,int32 RemovedArrayIndex)
```

AST · строки 128–183

```
130 Объявляет — TArray<FString> RemovedPropertyNames;
131 Объявляет — TArray<FName> NewPinNames;
134 Цикл — for (int32 NewPinIndx = 0; NewPinIndx < Pins.Num(); NewPinIndx++)
136   Вызывает NewPinNames.Add(Pins[NewPinIndx]->PinName)
140 Цикл — for (int32 OldPinIdx = 0; OldPinIdx < OldPins.Num(); OldPinIdx++)
142   Объявляет — const FName OldPinName = OldPins[OldPinIdx]->PinName;
143   Если (!NewPinNames.Contains(OldPinName))
145     Объявляет — const FString OldPinNameStr = OldPinName.ToString();
146     Объявляет — const int32 UnderscoreIndex = OldPinNameStr.Find(TEXT("_"), ESearchCase::CaseSensitive);
147     Если (UnderscoreIndex != INDEX_NONE)
149       Объявляет — FString PropertyName = OldPinNameStr.Left(UnderscoreIndex);
150       Вызывает RemovedPropertyNames.Add(MoveTemp(PropertyName))
155 Цикл — for (int32 PinIdx = 0; PinIdx < OldPins.Num(); PinIdx++)
158   Объявляет — const FString OldPinNameStr = OldPins[PinIdx]->PinName.ToString();
160   Объявляет — const int32 UnderscoreIndex = OldPinNameStr.Find(TEXT("_"), ESearchCase::CaseSensitive);
161   Если (UnderscoreIndex != INDEX_NONE)
163     Объявляет — const FString PropertyName = OldPinNameStr.Left(UnderscoreIndex);
165     Если (RemovedPropertyNames.Contains(PropertyName))
167       Объявляет — const int32 ArrayIndex = FCString::Atoi(*(OldPinNameStr.Mid(UnderscoreIndex + 1)));
170       Если (ArrayIndex == RemovedArrayIndex)
172         Вызывает OldPins[PinIdx]->MarkAsGarbage()
173         Вызывает OldPins.RemoveAt(PinIdx)
174         Операция — --PinIdx
176       Иначе
176         Если (ArrayIndex > RemovedArrayIndex)
178           Записывает в OldPins[PinIdx]->PinName значение *FString::Printf(TEXT("%s_%d"), *PropertyName, ArrayIndex - 1)
```

<a id="sym-998067"></a>

## SGraphNodeObserveBone::SLATE_BEGIN_ARGS

Source/Editor/AnimGraph/Private/AnimGraphNode_ObserveBone.cpp, строка 23 · function

```
SGraphNodeObserveBone::SLATE_BEGIN_ARGS(SGraphNodeObserveBone)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-998068"></a>

## SGraphNodeObserveBone::SLATE_END_ARGS

Source/Editor/AnimGraph/Private/AnimGraphNode_ObserveBone.cpp, строка 24 · function

```
SGraphNodeObserveBone::SLATE_END_ARGS()
```

Границы Ctags · строки 24–33

```
28 Записывает в GraphNode значение InNode
30 Вызывает SetCursor(EMouseCursor::CardinalCross)
32 Вызывает UpdateGraphNode()
```

<a id="sym-998069"></a>

## SGraphNodeObserveBone::GetNodeInfoPopups

Source/Editor/AnimGraph/Private/AnimGraphNode_ObserveBone.cpp, строка 36 · prototype

```
void SGraphNodeObserveBone::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

[Разбор связанной реализации](symbols-0999.md#sym-998072)

Комментарий исходника

```
SNodePanel::SNode interface
```

<a id="sym-998070"></a>

## SGraphNodeObserveBone::UpdateGraphNode

Source/Editor/AnimGraph/Private/AnimGraphNode_ObserveBone.cpp, строка 40 · function

```
void SGraphNodeObserveBone::UpdateGraphNode()
```

AST · строки 40–46

```
42 Вызывает SGraphNode::UpdateGraphNode()
45 Вызывает RemoveSlot(ENodeZone::TopCenter)
```

<a id="sym-998071"></a>

## SGraphNodeObserveBone::PrettyVectorToString

Source/Editor/AnimGraph/Private/AnimGraphNode_ObserveBone.cpp, строка 49 · prototype

```
FString SGraphNodeObserveBone::PrettyVectorToString(const FVector & Vector,const FString & PerComponentPrefix)
```

[Разбор связанной реализации](symbols-0999.md#sym-998073)

<a id="sym-998072"></a>

## SGraphNodeObserveBone::GetNodeInfoPopups

Source/Editor/AnimGraph/Private/AnimGraphNode_ObserveBone.cpp, строка 52 · function

```
void SGraphNodeObserveBone::GetNodeInfoPopups(FNodeInfoContext * Context,TArray<FGraphInformationPopupInfo> & Popups) const
```

AST · строки 52–85

```
54 Объявляет — const FLinearColor TimelineBubbleColor(0.7f, 0.5f, 0.5f);
55 Объявляет — FKismetNodeInfoContext* K2Context = (FKismetNodeInfoContext*)Context;
58 Если (UObject* ActiveObject = K2Context->ActiveObjectBeingDebugged)
60   Объявляет — FProperty* NodeProperty = FKismetDebugUtilities::FindClassPropertyForNode(K2Context->SourceBlueprint, GraphNode);
61   Если (FStructProperty* StructProperty = CastField<FStructProperty>(NodeProperty))
63     Объявляет — UClass* ContainingClass = StructProperty->GetTypedOwner<UClass>();
64     Если (ActiveObject->IsA(ContainingClass) && (StructProperty->Struct == FAnimNode_ObserveBone::StaticStruct()))
66       Объявляет — FAnimNode_ObserveBone* ObserveBone = StructProperty->ContainerPtrToValuePtr<FAnimNode_ObserveBone>(ActiveObject);
68       Вызывает check(ObserveBone)
69       Объявляет — const FString Message = FString::Printf(TEXT("%s\n%s\n%s"), *PrettyVectorToString(ObserveBone->Translation, TEXT("T")), *PrettyVectorToString(ObserveBone->Rotation.Euler(), TEXT("R")), *PrettyVectorToString(ObserveBone->Scale, TEXT("S")));
74       Операция — new (Popups) FGraphInformationPopupInfo(NULL, TimelineBubbleColor, Message)
76     Иначе
78       Объявляет — const FString ErrorText = FText::Format(LOCTEXT("StaleDebugDataFmt", "Stale debug data\nProperty is on {0}\nDebugging a {1}"), FText::FromString(ContainingClass->GetName()), FText::FromString(ActiveObject->GetClass()->GetName())).ToString();
79       Операция — new (Popups) FGraphInformationPopupInfo(NULL, TimelineBubbleColor, ErrorText)
84 Вызывает SGraphNode::GetNodeInfoPopups(Context, Popups)
```

<a id="sym-998073"></a>

## SGraphNodeObserveBone::PrettyVectorToString

Source/Editor/AnimGraph/Private/AnimGraphNode_ObserveBone.cpp, строка 87 · function

```
FString SGraphNodeObserveBone::PrettyVectorToString(const FVector & Vector,const FString & PerComponentPrefix)
```

AST · строки 87–91

```
89 Объявляет — const FString ReturnString = FString::Printf(TEXT("%sX=%.2f, %sY=%.2f, %sZ=%.2f"), *PerComponentPrefix, Vector.X, *PerComponentPrefix, Vector.Y, *PerComponentPrefix, Vector.Z);
90 Возвращает ReturnString
```

<a id="sym-998074"></a>

## UAnimGraphNode_ObserveBone::CreateVisualWidget

Source/Editor/AnimGraph/Private/AnimGraphNode_ObserveBone.cpp, строка 96 · function

```
TSharedPtr<SGraphNode> UAnimGraphNode_ObserveBone::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SGraphNodeObserveBone, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает SNew(SGraphNodeObserveBone, this)
```

<a id="sym-998075"></a>

## UAnimGraphNode_ObserveBone::UAnimGraphNode_ObserveBone

Source/Editor/AnimGraph/Private/AnimGraphNode_ObserveBone.cpp, строка 101 · function

```
UAnimGraphNode_ObserveBone::UAnimGraphNode_ObserveBone(const FObjectInitializer & ObjectInitializer)
```

AST · строки 101–104

```
102 Инициализирует — : Super(ObjectInitializer)
103 Пустое тело функции.
```

<a id="sym-998076"></a>

## UAnimGraphNode_ObserveBone::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_ObserveBone.cpp, строка 106 · function

```
void UAnimGraphNode_ObserveBone::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

AST · строки 106–114

```
108 Если (ForSkeleton && ForSkeleton->GetReferenceSkeleton().FindBoneIndex(Node.BoneToObserve.BoneName) == INDEX_NONE)
110   Вызывает MessageLog.Warning(*LOCTEXT("NoBoneToObserve", "@@ - You must pick a bone to observe").ToString(), this)
113 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
```

<a id="sym-998077"></a>

## UAnimGraphNode_ObserveBone::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_ObserveBone.cpp, строка 116 · function

```
FText UAnimGraphNode_ObserveBone::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_ObserveBone", "Observe Bone". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает LOCTEXT("AnimGraphNode_ObserveBone", "Observe Bone")
```

<a id="sym-998078"></a>

## UAnimGraphNode_ObserveBone::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_ObserveBone.cpp, строка 121 · function

```
FText UAnimGraphNode_ObserveBone::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_ObserveBone_Tooltip", "Observes a bone for debugging purposes". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает LOCTEXT("AnimGraphNode_ObserveBone_Tooltip", "Observes a bone for debugging purposes")
```

<a id="sym-998079"></a>

## UAnimGraphNode_ObserveBone::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_ObserveBone.cpp, строка 126 · function

```
FText UAnimGraphNode_ObserveBone::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 126–140

```
128 Если (((TitleType == ENodeTitleType::ListView) || (TitleType == ENodeTitleType::MenuTitle)) && (Node.BoneToObserve.BoneName == NAME_None))
130   Возвращает GetControllerDescription()
132 Иначе
134   Объявляет — FFormatNamedArguments Args;
135   Вызывает Args.Add(TEXT("ControllerDescription"), GetControllerDescription())
136   Вызывает Args.Add(TEXT("BoneName"), FText::FromName(Node.BoneToObserve.BoneName))
138   Возвращает FText::Format(LOCTEXT("AnimGraphNode_ObserveBone_Title", "{ControllerDescription}: {BoneName}"), Args)
```

<a id="sym-998080"></a>

## UAnimGraphNode_ObserveBone::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_ObserveBone.cpp, строка 142 · function

```
FLinearColor UAnimGraphNode_ObserveBone::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.7f, 0.7f, 0.7f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает FLinearColor(0.7f, 0.7f, 0.7f)
```

<a id="sym-998081"></a>

## UAnimGraphNode_ObserveBone::CustomizePinData

Source/Editor/AnimGraph/Private/AnimGraphNode_ObserveBone.cpp, строка 147 · function

```
void UAnimGraphNode_ObserveBone::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 147–153

```
149 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SkeletalControlBase, Alpha))
151   Записывает в Pin->bHidden значение true
```

<a id="sym-998082"></a>

## UAnimGraphNode_ObserveBone::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_ObserveBone.cpp, строка 155 · function

```
void UAnimGraphNode_ObserveBone::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 155–162

```
157 Вызывает Super::CustomizeDetails(DetailBuilder)
159 Объявляет — TSharedRef<IPropertyHandle> NodeHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimGraphNode_ObserveBone, Node), GetClass());
160 Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_SkeletalControlBase, Alpha)))
161 Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_SkeletalControlBase, AlphaScaleBias)))
```

<a id="sym-998083"></a>

## UAnimGraphNode_ObserveBone::GetEditorMode

Source/Editor/AnimGraph/Private/AnimGraphNode_ObserveBone.cpp, строка 164 · function

```
FEditorModeID UAnimGraphNode_ObserveBone::GetEditorMode() const
```

AST · строки 164–167

```
166 Возвращает AnimNodeEditModes::ObserveBone
```

<a id="sym-998084"></a>

## FNewPoseBlendNodeAction::FNewPoseBlendNodeAction

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseBlendNode.cpp, строка 26 · function

```
FNewPoseBlendNodeAction::FNewPoseBlendNodeAction(const FAssetData & InAssetInfo,FText Title)
```

AST · строки 26–33

```
27 Инициализирует — : FEdGraphSchemaAction_K2NewNode(LOCTEXT("PoseAsset", "PoseAssets"), Title, LOCTEXT("EvalCurvesToMakePose", "Evaluates curves to produce a pose from pose asset"), 0, FText::FromString(InAssetInfo.GetObjectPathString()))
29 Записывает в AssetInfo значение InAssetInfo
31 Объявляет — UAnimGraphNode_PoseBlendNode* Template = NewObject<UAnimGraphNode_PoseBlendNode>();
32 Записывает в NodeTemplate значение Template
```

<a id="sym-998085"></a>

## FNewPoseBlendNodeAction::PerformAction

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseBlendNode.cpp, строка 35 · function

```
UEdGraphNode * FNewPoseBlendNodeAction::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

AST · строки 35–41

```
37 Объявляет — UAnimGraphNode_PoseBlendNode* SpawnedNode = CastChecked<UAnimGraphNode_PoseBlendNode>(FEdGraphSchemaAction_K2NewNode::PerformAction(ParentGraph, FromPin, Location, bSelectNewNode));
38 Записывает в SpawnedNode->Node.PoseAsset значение Cast<UPoseAsset>(AssetInfo.GetAsset())
40 Возвращает SpawnedNode
```

<a id="sym-998086"></a>

## UAnimGraphNode_PoseBlendNode::UAnimGraphNode_PoseBlendNode

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseBlendNode.cpp, строка 46 · function

```
UAnimGraphNode_PoseBlendNode::UAnimGraphNode_PoseBlendNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 46–49

```
47 Инициализирует — : Super(ObjectInitializer)
48 Пустое тело функции.
```

<a id="sym-998087"></a>

## UAnimGraphNode_PoseBlendNode::GetAllAnimationSequencesReferred

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseBlendNode.cpp, строка 51 · function

```
void UAnimGraphNode_PoseBlendNode::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationAssets) const
```

AST · строки 51–57

```
53 Если (Node.PoseAsset)
55   Вызывает HandleAnimReferenceCollection(Node.PoseAsset, AnimationAssets)
```

<a id="sym-998088"></a>

## UAnimGraphNode_PoseBlendNode::ReplaceReferredAnimations

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseBlendNode.cpp, строка 59 · function

```
void UAnimGraphNode_PoseBlendNode::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & AnimAssetReplacementMap)
```

Передаёт управление HandleAnimReferenceReplacement с аргументами Node.PoseAsset, AnimAssetReplacementMap. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает HandleAnimReferenceReplacement(Node.PoseAsset, AnimAssetReplacementMap)
```

<a id="sym-998089"></a>

## UAnimGraphNode_PoseBlendNode::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseBlendNode.cpp, строка 64 · function

```
FText UAnimGraphNode_PoseBlendNode::GetTooltipText() const
```

Возвращает результат GetNodeTitle с аргументами ENodeTitleType::ListView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–68

```
67 Возвращает GetNodeTitle(ENodeTitleType::ListView)
```

<a id="sym-998090"></a>

## UAnimGraphNode_PoseBlendNode::GetNodeTitleForPoseAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseBlendNode.cpp, строка 70 · function

```
FText UAnimGraphNode_PoseBlendNode::GetNodeTitleForPoseAsset(ENodeTitleType::Type TitleType,UPoseAsset * InPoseAsset) const
```

AST · строки 70–76

```
72 Объявляет — FFormatNamedArguments Args;
73 Вызывает Args.Add(TEXT("PoseAssetName"), FText::FromString(InPoseAsset->GetName()))
75 Возвращает FText::Format(LOCTEXT("PoseByName_Title", "{PoseAssetName}"), Args)
```

<a id="sym-998091"></a>

## UAnimGraphNode_PoseBlendNode::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseBlendNode.cpp, строка 78 · function

```
void UAnimGraphNode_PoseBlendNode::Serialize(FArchive & Ar)
```

AST · строки 78–94

```
81 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
82 Если (Ar.IsLoading())
84   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
85   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
89     Записывает в Node.BlendOption значение EAlphaBlendOption::Linear
93 Вызывает Super::Serialize(Ar)
```

<a id="sym-998092"></a>

## UAnimGraphNode_PoseBlendNode::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseBlendNode.cpp, строка 96 · function

```
FText UAnimGraphNode_PoseBlendNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 96–119

```
98 Если (Node.PoseAsset == nullptr)
101   Объявляет — UEdGraphPin* PosePin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_PoseBlendNode, PoseAsset));
102   Если (PosePin && PosePin->LinkedTo.Num() > 0)
104     Возвращает LOCTEXT("PoseByName_TitleVariable", "Pose")
106   Иначе
106     Если (PosePin && PosePin->DefaultObject != nullptr)
108       Возвращает GetNodeTitleForPoseAsset(TitleType, CastChecked<UPoseAsset>(PosePin->DefaultObject))
110     Иначе
112       Возвращает LOCTEXT("PoseByName_TitleNONE", "Pose (None)")
115 Иначе
117   Возвращает GetNodeTitleForPoseAsset(TitleType, Node.PoseAsset)
```

<a id="sym-998093"></a>

## UAnimGraphNode_PoseBlendNode::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseBlendNode.cpp, строка 121 · function

```
void UAnimGraphNode_PoseBlendNode::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

AST · строки 121–154

```
123 Вызывает GetMenuActionsHelper( InActionRegistrar, GetClass(), { UPoseAsset::StaticClass() }, { }, [](const FAssetData& InAssetData, UClass* InClass) { if(InAssetData.IsValid()) { return GetTitleGivenAssetInfo(FText::FromName(InAssetData.AssetName)); } else { return LOCTEXT("PlayerDesc", "Evaluate Pose"); } }, [](const FAssetData& InAssetData, UClass* InClass) { if(InAssetData.IsValid()) { return GetTitleGivenAssetInfo(FText::FromName(InAssetData.AssetName)); } else { return LOCTEXT("PlayerDescTooltip", "Evaluate Pose Asset"); } }, [](UEdGraphNode* InNewNode, bool bInIsTemplateNode, const FAssetData InAssetData) { UAnimGraphNode_AssetPlayerBase::SetupNewNode(InNewNode, bInIsTemplateNode, InAssetData); })
```

<a id="sym-998094"></a>

## UAnimGraphNode_PoseBlendNode::GetMenuActions::__anon105abf3a0102

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseBlendNode.cpp, строка 129 · function

```
UAnimGraphNode_PoseBlendNode::GetMenuActions::__anon105abf3a0102(const FAssetData& InAssetData, UClass* InClass)
```

Лямбда AST · строки 129–138

```
128 Захват лямбды — []
130 Если (InAssetData.IsValid())
132   Возвращает GetTitleGivenAssetInfo(FText::FromName(InAssetData.AssetName))
134 Иначе
136   Возвращает LOCTEXT("PlayerDesc", "Evaluate Pose")
```

<a id="sym-998095"></a>

## UAnimGraphNode_PoseBlendNode::GetMenuActions::__anon105abf3a0202

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseBlendNode.cpp, строка 140 · function

```
UAnimGraphNode_PoseBlendNode::GetMenuActions::__anon105abf3a0202(const FAssetData& InAssetData, UClass* InClass)
```

Лямбда AST · строки 140–149

```
139 Захват лямбды — []
141 Если (InAssetData.IsValid())
143   Возвращает GetTitleGivenAssetInfo(FText::FromName(InAssetData.AssetName))
145 Иначе
147   Возвращает LOCTEXT("PlayerDescTooltip", "Evaluate Pose Asset")
```

<a id="sym-998096"></a>

## UAnimGraphNode_PoseBlendNode::GetMenuActions::__anon105abf3a0302

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseBlendNode.cpp, строка 151 · function

```
UAnimGraphNode_PoseBlendNode::GetMenuActions::__anon105abf3a0302(UEdGraphNode* InNewNode, bool bInIsTemplateNode, const FAssetData InAssetData)
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — []
152 Вызывает UAnimGraphNode_AssetPlayerBase::SetupNewNode(InNewNode, bInIsTemplateNode, InAssetData)
```

<a id="sym-998097"></a>

## UAnimGraphNode_PoseBlendNode::GetTitleGivenAssetInfo

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseBlendNode.cpp, строка 156 · function

```
FText UAnimGraphNode_PoseBlendNode::GetTitleGivenAssetInfo(const FText & AssetName)
```

AST · строки 156–162

```
158 Объявляет — FFormatNamedArguments Args;
159 Вызывает Args.Add(TEXT("AssetName"), AssetName)
161 Возвращает FText::Format(LOCTEXT("PoseAssetNodeTitle", "Evaluate Pose {AssetName}"), Args)
```

<a id="sym-998098"></a>

## UAnimGraphNode_PoseBlendNode::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseBlendNode.cpp, строка 164 · function

```
FText UAnimGraphNode_PoseBlendNode::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "PoseAssetCategory_Label", "Animation|Poses". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает LOCTEXT("PoseAssetCategory_Label", "Animation|Poses")
```

<a id="sym-998099"></a>

## UAnimGraphNode_PoseBlendNode::DoesSupportTimeForTransitionGetter

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseBlendNode.cpp, строка 169 · function

```
bool UAnimGraphNode_PoseBlendNode::DoesSupportTimeForTransitionGetter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 169–172

```
171 Возвращает false
```

<a id="sym-998100"></a>

## UAnimGraphNode_PoseBlendNode::GetNodeContextMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseBlendNode.cpp, строка 174 · function

```
void UAnimGraphNode_PoseBlendNode::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 174–184

```
176 Если (!Context->bIsDebugging)
180   Объявляет — FToolMenuSection& Section = Menu->AddSection("AnimGraphNodePoseBlender", LOCTEXT("PoseBlenderHeading", "Pose Blender"));
181   Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().ConvertToPoseByName)
```

<a id="sym-998101"></a>

## UAnimGraphNode_PoseBlendNode::SupportsAssetClass

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseBlendNode.cpp, строка 186 · function

```
EAnimAssetHandlerType UAnimGraphNode_PoseBlendNode::SupportsAssetClass(const UClass * AssetClass) const
```

AST · строки 186–196

```
188 Если (AssetClass->IsChildOf(UPoseAsset::StaticClass()))
190   Возвращает EAnimAssetHandlerType::PrimaryHandler
192 Иначе
194   Возвращает EAnimAssetHandlerType::NotSupported
```

<a id="sym-998102"></a>

## UAnimGraphNode_PoseByName::UAnimGraphNode_PoseByName

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseByName.cpp, строка 16 · function

```
UAnimGraphNode_PoseByName::UAnimGraphNode_PoseByName(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-998103"></a>

## UAnimGraphNode_PoseByName::PreloadRequiredAssets

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseByName.cpp, строка 21 · function

```
void UAnimGraphNode_PoseByName::PreloadRequiredAssets()
```

AST · строки 21–26

```
23 Вызывает PreloadRequiredAssetsHelper(Node.PoseAsset, FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_PoseHandler, PoseAsset)))
25 Вызывает Super::PreloadRequiredAssets()
```

<a id="sym-998104"></a>

## UAnimGraphNode_PoseByName::GetAllAnimationSequencesReferred

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseByName.cpp, строка 29 · function

```
void UAnimGraphNode_PoseByName::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationAssets) const
```

AST · строки 29–35

```
31 Если (Node.PoseAsset)
33   Вызывает HandleAnimReferenceCollection(Node.PoseAsset, AnimationAssets)
```

<a id="sym-998105"></a>

## UAnimGraphNode_PoseByName::ReplaceReferredAnimations

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseByName.cpp, строка 37 · function

```
void UAnimGraphNode_PoseByName::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & AnimAssetReplacementMap)
```

Передаёт управление HandleAnimReferenceReplacement с аргументами Node.PoseAsset, AnimAssetReplacementMap. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает HandleAnimReferenceReplacement(Node.PoseAsset, AnimAssetReplacementMap)
```

<a id="sym-998106"></a>

## UAnimGraphNode_PoseByName::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseByName.cpp, строка 42 · function

```
FText UAnimGraphNode_PoseByName::GetTooltipText() const
```

Возвращает результат GetNodeTitle с аргументами ENodeTitleType::ListView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–46

```
45 Возвращает GetNodeTitle(ENodeTitleType::ListView)
```

<a id="sym-998107"></a>

## UAnimGraphNode_PoseByName::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseByName.cpp, строка 48 · function

```
FText UAnimGraphNode_PoseByName::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "PoseAssetCategory_Label", "Animation|Poses". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает LOCTEXT("PoseAssetCategory_Label", "Animation|Poses")
```

<a id="sym-998108"></a>

## UAnimGraphNode_PoseByName::GetNodeTitleForPoseAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseByName.cpp, строка 53 · function

```
FText UAnimGraphNode_PoseByName::GetNodeTitleForPoseAsset(ENodeTitleType::Type TitleType,UPoseAsset * InPoseAsset) const
```

AST · строки 53–63

```
55 Объявляет — FFormatNamedArguments Args;
56 Вызывает Args.Add(TEXT("PoseAssetName"), FText::FromString(InPoseAsset->GetName()))
57 Вызывает Args.Add(TEXT("PoseName"), FText::FromString(Node.PoseName.ToString()))
60 Вызывает CachedNodeTitle.SetCachedText(FText::Format(LOCTEXT("PoseByName_Title", "{PoseAssetName} : {PoseName}"), Args), this)
62 Возвращает CachedNodeTitle
```

<a id="sym-998109"></a>

## UAnimGraphNode_PoseByName::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseByName.cpp, строка 65 · function

```
FText UAnimGraphNode_PoseByName::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 65–91

```
67 Если (Node.PoseAsset == nullptr)
70   Объявляет — UEdGraphPin* PosePin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_PoseByName, PoseAsset));
71   Если (PosePin && PosePin->LinkedTo.Num() > 0)
73     Возвращает LOCTEXT("PoseByName_TitleVariable", "Pose")
75   Иначе
75     Если (PosePin && PosePin->DefaultObject != nullptr)
77       Возвращает GetNodeTitleForPoseAsset(TitleType, CastChecked<UPoseAsset>(PosePin->DefaultObject))
79     Иначе
81       Возвращает LOCTEXT("PoseByName_TitleNONE", "Pose (None)")
87 Иначе
89   Возвращает GetNodeTitleForPoseAsset(TitleType, Node.PoseAsset)
```

<a id="sym-998110"></a>

## UAnimGraphNode_PoseByName::SetAnimationAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseByName.cpp, строка 98 · function

```
void UAnimGraphNode_PoseByName::SetAnimationAsset(UAnimationAsset * Asset)
```

AST · строки 98–104

```
100 Если (UPoseAsset* PoseAsset = Cast<UPoseAsset>(Asset))
102   Записывает в Node.PoseAsset значение PoseAsset
```

<a id="sym-998111"></a>

## UAnimGraphNode_PoseByName::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseByName.cpp, строка 106 · function

```
void UAnimGraphNode_PoseByName::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

AST · строки 106–133

```
108 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
110 Объявляет — UPoseAsset* PoseAssetToCheck = Node.PoseAsset;
111 Объявляет — UEdGraphPin* PoseAssetPin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_PoseByName, PoseAsset));
112 Если (PoseAssetPin != nullptr && PoseAssetToCheck == nullptr)
114   Записывает в PoseAssetToCheck значение Cast<UPoseAsset>(PoseAssetPin->DefaultObject)
117 Если (PoseAssetToCheck == nullptr)
120   Если (PoseAssetPin == nullptr || PoseAssetPin->LinkedTo.Num() == 0)
122     Вызывает MessageLog.Error(TEXT("@@ references an unknown pose asset"), this)
125 Иначе
125   Если (ForSkeleton)
127     Объявляет — USkeleton* PoseAssetSkeleton = PoseAssetToCheck->GetSkeleton();
128     Если (PoseAssetSkeleton == nullptr)
130       Вызывает MessageLog.Error(TEXT("@@ references pose asset that uses a missing skeleton @@"), this, PoseAssetSkeleton)
```

<a id="sym-998112"></a>

## UAnimGraphNode_PoseByName::DoesSupportTimeForTransitionGetter

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseByName.cpp, строка 135 · function

```
bool UAnimGraphNode_PoseByName::DoesSupportTimeForTransitionGetter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 135–138

```
137 Возвращает false
```

<a id="sym-998113"></a>

## UAnimGraphNode_PoseByName::GetAnimationAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseByName.cpp, строка 140 · function

```
UAnimationAsset * UAnimGraphNode_PoseByName::GetAnimationAsset() const
```

AST · строки 140–150

```
142 Объявляет — UPoseAsset* PoseAsset = Node.PoseAsset;
143 Объявляет — UEdGraphPin* PoseAssetPin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_PoseByName, PoseAsset));
144 Если (PoseAssetPin != nullptr && PoseAsset == nullptr)
146   Записывает в PoseAsset значение Cast<UPoseAsset>(PoseAssetPin->DefaultObject)
149 Возвращает PoseAsset
```

<a id="sym-998114"></a>

## UAnimGraphNode_PoseByName::GetNodeContextMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseByName.cpp, строка 152 · function

```
void UAnimGraphNode_PoseByName::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 152–162

```
154 Если (!Context->bIsDebugging)
158   Объявляет — FToolMenuSection& Section = Menu->AddSection("AnimGraphNodePoseByName", LOCTEXT("PoseByNameHeading", "Pose By Name"));
159   Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().ConvertToPoseBlender)
```

<a id="sym-998115"></a>

## UAnimGraphNode_PoseByName::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseByName.cpp, строка 164 · function

```
void UAnimGraphNode_PoseByName::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 164–167

```
165 Пустое тело функции.
```

<a id="sym-998116"></a>

## UAnimGraphNode_PoseByName::SupportsAssetClass

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseByName.cpp, строка 169 · function

```
EAnimAssetHandlerType UAnimGraphNode_PoseByName::SupportsAssetClass(const UClass * AssetClass) const
```

AST · строки 169–179

```
171 Если (AssetClass->IsChildOf(UPoseAsset::StaticClass()))
173   Возвращает EAnimAssetHandlerType::Supported
175 Иначе
177   Возвращает EAnimAssetHandlerType::NotSupported
```

<a id="sym-998117"></a>

## FPoseDriverCustomVersion::FPoseDriverCustomVersion

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 35 · function

```
FPoseDriverCustomVersion::FPoseDriverCustomVersion()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-998118"></a>

## UAnimGraphNode_PoseDriver::UAnimGraphNode_PoseDriver

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 44 · function

```
UAnimGraphNode_PoseDriver::UAnimGraphNode_PoseDriver(const FObjectInitializer & ObjectInitializer)
```

AST · строки 44–51

```
45 Инициализирует — :Super(ObjectInitializer)
47 Записывает в SelectedTargetIndex значение INDEX_NONE
48 Записывает в AxisLength значение 20.0f
49 Записывает в bDrawDebugCones значение true
50 Записывает в ConeSubdivision значение 32
```

<a id="sym-998119"></a>

## UAnimGraphNode_PoseDriver::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 53 · function

```
FText UAnimGraphNode_PoseDriver::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "UAnimGraphNode_PoseDriver_ToolTip", "Drive parameters base on a bones distance from a set of defined poses.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает LOCTEXT("UAnimGraphNode_PoseDriver_ToolTip", "Drive parameters base on a bones distance from a set of defined poses.")
```

<a id="sym-998120"></a>

## UAnimGraphNode_PoseDriver::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 58 · function

```
FText UAnimGraphNode_PoseDriver::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 58–96

```
60 Объявляет — static const FText DescriptionAll = LOCTEXT("PoseDriver", "Pose Driver");
61 Объявляет — static const FText DescriptionSolo = LOCTEXT("PoseDriverSolo", "Pose Driver [Solo]");
63 Объявляет — const FText& Description = Node.SoloTargetIndex == INDEX_NONE ? DescriptionAll : DescriptionSolo;
65 Объявляет — const FName FirstSourceBone = (Node.SourceBones.Num() > 0) ? Node.SourceBones[0].BoneName : NAME_None;
66 Если ((TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle) && (FirstSourceBone == NAME_None))
68   Возвращает Description
70 Иначе
72   Объявляет — FFormatNamedArguments Args;
73   Вызывает Args.Add(TEXT("ControllerDescription"), Description)
74   Объявляет — const int32 TotalNumBones = Node.SourceBones.Num();
75   Вызывает Args.Add(TEXT("FirstSourceBone"), FText::FromName(FirstSourceBone))
78   Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
80     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_PoseDriver_ListTitle", "{ControllerDescription} - Source: {FirstSourceBone}"), Args), this)
82   Иначе
84     Если (TotalNumBones > 1)
86       Вызывает Args.Add(TEXT("MoreJoint"), FText::AsNumber(TotalNumBones - 1))
87       Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_PoseDriver_TitleWithBones", "{ControllerDescription}\nSource: {FirstSourceBone} and {MoreJoint} more"), Args), this)
89     Иначе
91       Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_PoseDriver_Title", "{ControllerDescription}\nSource: {FirstSourceBone}"), Args), this)
95 Возвращает CachedNodeTitles[TitleType]
```

<a id="sym-998121"></a>

## UAnimGraphNode_PoseDriver::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 98 · function

```
FText UAnimGraphNode_PoseDriver::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "PoseAssetCategory_Label", "Animation|Poses". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает LOCTEXT("PoseAssetCategory_Label", "Animation|Poses")
```

<a id="sym-998122"></a>

## UAnimGraphNode_PoseDriver::GetNodeBodyTintColor

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 104 · function

```
FLinearColor UAnimGraphNode_PoseDriver::GetNodeBodyTintColor() const
```

AST · строки 104–109

```
106 Возвращает Node.SoloTargetIndex == INDEX_NONE ? Super::GetNodeBodyTintColor() : FLinearColor::Green
```

<a id="sym-998123"></a>

## UAnimGraphNode_PoseDriver::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 111 · function

```
void UAnimGraphNode_PoseDriver::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

AST · строки 111–164

```
113 Если (Node.SourceBones.Num() == 0)
115   Вызывает MessageLog.Warning(*LOCTEXT("PoseDriver_NoSourceBone", "@@ - You must specify at least one Source Bone").ToString(), this)
118 Объявляет — FName MissingBoneName = NAME_None;
119 Если (ForSkeleton)
121   Перебор — for (const FBoneReference& BoneRef : Node.SourceBones)
123     Если (ForSkeleton->GetReferenceSkeleton().FindBoneIndex(BoneRef.BoneName) == INDEX_NONE)
125       Записывает в MissingBoneName значение BoneRef.BoneName
126       Выходит из ближайшего цикла или switch — break;
131 Если (MissingBoneName != NAME_None)
133   Вызывает MessageLog.Warning(*LOCTEXT("SourceBoneNotFound", "@@ - Entry in SourceBones not found").ToString(), this)
136 Объявляет — TArray<FRBFTarget> RBFTargets;
137 Вызывает Node.GetRBFTargets(RBFTargets, nullptr)
138 Объявляет — TArray<int> InvalidTargets;
139 Если (!FRBFSolver::ValidateTargets(Node.RBFParams, RBFTargets, InvalidTargets))
141   Перебор — for (int TargetIdx : InvalidTargets)
143     Вызывает MessageLog.Error(*LOCTEXT("PoseDriver_InvalidTarget", "@@ - '@@' is an invalid or duplicate target.").ToString(), this, GetData(Node.PoseTargets[TargetIdx].DrivenName.ToString()))
148 Если (Node.SoloTargetIndex != INDEX_NONE)
150   Вызывает MessageLog.Warning(*LOCTEXT("PoseDriver_SoloEnabled", "@@ - Solo enabled on target '@@'").ToString(), this, GetData(Node.PoseTargets[Node.SoloTargetIndex].DrivenName.ToString()))
156 Если (Node.DriveOutput == EPoseDriverOutput::DrivePoses)
158   Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
160 Иначе
162   Вызывает UAnimGraphNode_AssetPlayerBase::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
```

<a id="sym-998124"></a>

## UAnimGraphNode_PoseDriver::GetEditorMode

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 166 · function

```
FEditorModeID UAnimGraphNode_PoseDriver::GetEditorMode() const
```

AST · строки 166–169

```
168 Возвращает AnimNodeEditModes::PoseDriver
```

<a id="sym-998125"></a>

## UAnimGraphNode_PoseDriver::SupportsAssetClass

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 171 · function

```
EAnimAssetHandlerType UAnimGraphNode_PoseDriver::SupportsAssetClass(const UClass * AssetClass) const
```

AST · строки 171–181

```
173 Если (AssetClass->IsChildOf(UPoseAsset::StaticClass()))
175   Возвращает EAnimAssetHandlerType::Supported
177 Иначе
179   Возвращает EAnimAssetHandlerType::NotSupported
```

<a id="sym-998126"></a>

## UAnimGraphNode_PoseDriver::PostLoad

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 183 · function

```
void UAnimGraphNode_PoseDriver::PostLoad()
```

AST · строки 183–241

```
185 Вызывает Super::PostLoad()
187 Если (GetLinkerCustomVersion(FPoseDriverCustomVersion::GUID) < FPoseDriverCustomVersion::MultiBoneInput)
189   Если (Node.SourceBone_DEPRECATED.BoneName != NAME_None)
191     Вызывает Node.SourceBones.Add(Node.SourceBone_DEPRECATED)
195 Если (GetLinkerCustomVersion(FPoseDriverCustomVersion::GUID) < FPoseDriverCustomVersion::AddRBFData)
199   Если (Node.PoseAsset)
201     Вызывает Node.PoseAsset->ConditionalPostLoad()
205   Если (Node.Type_DEPRECATED == EPoseDriverType::SwingAndTwist)
207     Записывает в Node.DriveSource значение EPoseDriverSource::Rotation
208     Записывает в Node.RBFParams.DistanceMethod значение ERBFDistanceMethod::Quaternion
210   Иначе
210     Если (Node.Type_DEPRECATED == EPoseDriverType::SwingOnly)
212       Записывает в Node.DriveSource значение EPoseDriverSource::Rotation
213       Записывает в Node.RBFParams.DistanceMethod значение ERBFDistanceMethod::SwingAngle
215     Иначе
217       Записывает в Node.DriveSource значение EPoseDriverSource::Translation
218       Записывает в Node.RBFParams.DistanceMethod значение ERBFDistanceMethod::Euclidean
222   Записывает в Node.RBFParams.TwistAxis значение Node.TwistAxis_DEPRECATED
225   Вызывает CopyTargetsFromPoseAsset()
228   Объявляет — float MaxDistance;
229   Вызывает AutoSetTargetScales(MaxDistance)
232   Записывает в Node.RBFParams.Radius значение MaxDistance * Node.RadialScaling_DEPRECATED
235   Объявляет — UAnimBlueprint* AnimBP = GetAnimBlueprint();
236   Если (AnimBP)
238     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(AnimBP)
```

<a id="sym-998127"></a>

## UAnimGraphNode_PoseDriver::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 244 · function

```
void UAnimGraphNode_PoseDriver::Serialize(FArchive & Ar)
```

AST · строки 244–248

```
246 Вызывает Super::Serialize(Ar)
247 Вызывает Ar.UsingCustomVersion(FPoseDriverCustomVersion::GUID)
```

<a id="sym-998128"></a>

## UAnimGraphNode_PoseDriver::CopyNodeDataToPreviewNode

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 250 · function

```
void UAnimGraphNode_PoseDriver::CopyNodeDataToPreviewNode(FAnimNode_Base * InPreviewNode)
```

AST · строки 250–270

```
251 Объявляет — FAnimNode_PoseDriver* PreviewPoseDriver = static_cast<FAnimNode_PoseDriver*>(InPreviewNode);
253 Записывает в PreviewPoseDriver->RBFParams.SolverType значение Node.RBFParams.SolverType
254 Записывает в PreviewPoseDriver->RBFParams.Radius значение Node.RBFParams.Radius
255 Записывает в PreviewPoseDriver->RBFParams.bAutomaticRadius значение Node.RBFParams.bAutomaticRadius
256 Записывает в PreviewPoseDriver->RBFParams.Function значение Node.RBFParams.Function
257 Записывает в PreviewPoseDriver->RBFParams.DistanceMethod значение Node.RBFParams.DistanceMethod
258 Записывает в PreviewPoseDriver->RBFParams.TwistAxis значение Node.RBFParams.TwistAxis
259 Записывает в PreviewPoseDriver->RBFParams.WeightThreshold значение Node.RBFParams.WeightThreshold
260 Записывает в PreviewPoseDriver->RBFParams.NormalizeMethod значение Node.RBFParams.NormalizeMethod
261 Записывает в PreviewPoseDriver->RBFParams.MedianReference значение Node.RBFParams.MedianReference
262 Записывает в PreviewPoseDriver->RBFParams.MedianMin значение Node.RBFParams.MedianMin
263 Записывает в PreviewPoseDriver->RBFParams.MedianMax значение Node.RBFParams.MedianMax
264 Записывает в PreviewPoseDriver->DriveOutput значение Node.DriveOutput
265 Записывает в PreviewPoseDriver->DriveSource значение Node.DriveSource
266 Записывает в PreviewPoseDriver->PoseTargets значение Node.PoseTargets
267 Записывает в PreviewPoseDriver->bCachedDrivenIDsAreDirty значение true
268 Записывает в PreviewPoseDriver->SoloTargetIndex значение Node.SoloTargetIndex
269 Записывает в PreviewPoseDriver->bSoloDrivenOnly значение Node.bSoloDrivenOnly
```

<a id="sym-998129"></a>

## UAnimGraphNode_PoseDriver::GetPreviewPoseDriverNode

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 272 · function

```
FAnimNode_PoseDriver * UAnimGraphNode_PoseDriver::GetPreviewPoseDriverNode() const
```

AST · строки 272–300

```
274 Объявляет — FAnimNode_PoseDriver* PreviewNode = nullptr;
275 Объявляет — USkeletalMeshComponent* Component = nullptr;
279 Объявляет — UObject* ObjectBeingDebugged = GetAnimBlueprint()->GetObjectBeingDebugged();
280 Если (ObjectBeingDebugged)
282   Объявляет — UAnimInstance* InstanceBeingDebugged = Cast<UAnimInstance>(ObjectBeingDebugged);
283   Если (InstanceBeingDebugged)
285     Записывает в Component значение InstanceBeingDebugged->GetSkelMeshComponent()
290 Если (Component == nullptr)
292   Записывает в Component значение LastPreviewComponent
294 Если (Component != nullptr && Component->GetAnimInstance() != nullptr)
296   Записывает в PreviewNode значение static_cast<FAnimNode_PoseDriver*>(FindDebugAnimNode(Component))
299 Возвращает PreviewNode
```

<a id="sym-998130"></a>

## UAnimGraphNode_PoseDriver::CopyTargetsFromPoseAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 302 · function

```
void UAnimGraphNode_PoseDriver::CopyTargetsFromPoseAsset()
```

AST · строки 302–382

```
304 Объявляет — UPoseAsset* PoseAsset = Node.PoseAsset;
307 Объявляет — TMap< FName, FPoseDriverTarget > PreviousTargets;
308 Цикл — for (int32 i = 0; i < Node.PoseTargets.Num(); i++)
310   Вызывает PreviousTargets.Add(Node.PoseTargets[i].DrivenName, Node.PoseTargets[i])
313 Если (PoseAsset && PoseAsset->GetSkeleton())
315   Вызывает Node.PoseTargets.Empty()
318   Объявляет — const TArray<FName>& PoseNames = PoseAsset->GetPoseFNames();
319   Цикл — for (int32 PoseIdx = 0; PoseIdx < PoseAsset->GetNumPoses(); PoseIdx++)
321     Объявляет — FPoseDriverTarget PoseTarget;
322     Записывает в PoseTarget.DrivenName значение PoseNames[PoseIdx]
325     Перебор — for (const FBoneReference& SourceBoneRef : Node.SourceBones)
327       Объявляет — FTransform SourceBoneTransform = FTransform::Identity;
330       Объявляет — bool bIsBasePose = (PoseAsset->IsValidAdditive() && PoseIdx == PoseAsset->GetBasePoseIndex());
331       Если (!bIsBasePose)
334         Объявляет — TArray<FTransform> PoseTransforms;
335         Если (PoseAsset->GetFullPose(PoseIdx, PoseTransforms))
338           Если (Node.EvalSpaceBone.BoneName != NAME_None)
340             Объявляет — FTransform SourceCompSpace = PoseAsset->GetComponentSpaceTransform(SourceBoneRef.BoneName, PoseTransforms);
341             Объявляет — FTransform EvalCompSpace = PoseAsset->GetComponentSpaceTransform(Node.EvalSpaceBone.BoneName, PoseTransforms);
343             Записывает в SourceBoneTransform значение SourceCompSpace.GetRelativeTransform(EvalCompSpace)
345           Иначе
348             Объявляет — int32 SourceTrackIndex = PoseAsset->GetTrackIndexByName(SourceBoneRef.BoneName);
349             Если (SourceTrackIndex != INDEX_NONE)
351               Записывает в SourceBoneTransform значение PoseTransforms[SourceTrackIndex]
358       Объявляет — FPoseDriverTransform PoseTransform;
359       Записывает в PoseTransform.TargetTranslation значение SourceBoneTransform.GetTranslation()
360       Записывает в PoseTransform.TargetRotation значение SourceBoneTransform.Rotator()
362       Вызывает PoseTarget.BoneTransforms.Add(PoseTransform)
366     Объявляет — const FPoseDriverTarget* PreviousTarget = PreviousTargets.Find(PoseTarget.DrivenName);
367     Если (PreviousTarget)
369       Записывает в PoseTarget.TargetScale значение PreviousTarget->TargetScale
370       Записывает в PoseTarget.bApplyCustomCurve значение PreviousTarget->bApplyCustomCurve
371       Записывает в PoseTarget.CustomCurve значение PreviousTarget->CustomCurve
372       Записывает в PoseTarget.DistanceMethod значение PreviousTarget->DistanceMethod
373       Записывает в PoseTarget.FunctionType значение PreviousTarget->FunctionType
374       Записывает в PoseTarget.bIsHidden значение PreviousTarget->bIsHidden
377     Вызывает Node.PoseTargets.Add(PoseTarget)
380   Записывает в Node.bCachedDrivenIDsAreDirty значение true
```

<a id="sym-998131"></a>

## UAnimGraphNode_PoseDriver::SetSourceBones

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 384 · function

```
void UAnimGraphNode_PoseDriver::SetSourceBones(const TArray<FName> & BoneNames)
```

AST · строки 384–391

```
386 Вызывает Node.SourceBones.Empty(BoneNames.Num())
387 Перебор — for (const FName& BoneName : BoneNames)
389   Вызывает Node.SourceBones.Add(BoneName)
```

<a id="sym-998132"></a>

## UAnimGraphNode_PoseDriver::GetSourceBoneNames

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 393 · function

```
void UAnimGraphNode_PoseDriver::GetSourceBoneNames(TArray<FName> & BoneNames)
```

AST · строки 393–399

```
395 Перебор — for (const FBoneReference& SourceBone : Node.SourceBones)
397   Вызывает BoneNames.Add(SourceBone.BoneName)
```

<a id="sym-998133"></a>

## UAnimGraphNode_PoseDriver::SetDrivingBones

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 401 · function

```
void UAnimGraphNode_PoseDriver::SetDrivingBones(const TArray<FName> & BoneNames)
```

AST · строки 401–408

```
403 Вызывает Node.OnlyDriveBones.Empty(BoneNames.Num())
404 Перебор — for (const FName& BoneName : BoneNames)
406   Вызывает Node.OnlyDriveBones.Add(BoneName)
```

<a id="sym-998134"></a>

## UAnimGraphNode_PoseDriver::GetDrivingBoneNames

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 410 · function

```
void UAnimGraphNode_PoseDriver::GetDrivingBoneNames(TArray<FName> & BoneNames)
```

AST · строки 410–416

```
412 Перебор — for (const FBoneReference& SourceBone : Node.OnlyDriveBones)
414   Вызывает BoneNames.Add(SourceBone.BoneName)
```

<a id="sym-998135"></a>

## UAnimGraphNode_PoseDriver::SetRBFParameters

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 418 · function

```
void UAnimGraphNode_PoseDriver::SetRBFParameters(FRBFParams Parameters)
```

Выполняет присваивание Node.RBFParams из Parameters. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 418–421

```
420 Записывает в Node.RBFParams значение Parameters
```

<a id="sym-998136"></a>

## UAnimGraphNode_PoseDriver::GetRBFParameters

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 423 · function

```
FRBFParams & UAnimGraphNode_PoseDriver::GetRBFParameters()
```

Границы Ctags · строки 423–426

```
425 Возвращает Node.RBFParams
```

<a id="sym-998137"></a>

## UAnimGraphNode_PoseDriver::SetPoseDriverSource

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 428 · function

```
void UAnimGraphNode_PoseDriver::SetPoseDriverSource(EPoseDriverSource DriverSource)
```

Выполняет присваивание Node.DriveSource из DriverSource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 428–431

```
430 Записывает в Node.DriveSource значение DriverSource
```

<a id="sym-998138"></a>

## UAnimGraphNode_PoseDriver::GetPoseDriverSource

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 433 · function

```
EPoseDriverSource & UAnimGraphNode_PoseDriver::GetPoseDriverSource()
```

Границы Ctags · строки 433–436

```
435 Возвращает Node.DriveSource
```

<a id="sym-998139"></a>

## UAnimGraphNode_PoseDriver::SetPoseDriverOutput

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 438 · function

```
void UAnimGraphNode_PoseDriver::SetPoseDriverOutput(EPoseDriverOutput DriverOutput)
```

Выполняет присваивание Node.DriveOutput из DriverOutput. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 438–441

```
440 Записывает в Node.DriveOutput значение DriverOutput
```

<a id="sym-998140"></a>

## UAnimGraphNode_PoseDriver::GetPoseDriverOutput

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 443 · function

```
EPoseDriverOutput & UAnimGraphNode_PoseDriver::GetPoseDriverOutput()
```

Границы Ctags · строки 443–446

```
445 Возвращает Node.DriveOutput
```

<a id="sym-998141"></a>

## UAnimGraphNode_PoseDriver::AddNewTarget

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 448 · function

```
void UAnimGraphNode_PoseDriver::AddNewTarget()
```

AST · строки 448–454

```
450 Объявляет — FPoseDriverTarget& NewTarget = Node.PoseTargets[Node.PoseTargets.Add(FPoseDriverTarget())];
453 Вызывает NewTarget.BoneTransforms.AddDefaulted(Node.SourceBones.Num())
```

<a id="sym-998142"></a>

## UAnimGraphNode_PoseDriver::ReserveTargetTransforms

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 457 · function

```
void UAnimGraphNode_PoseDriver::ReserveTargetTransforms()
```

AST · строки 457–464

```
460 Перебор — for (FPoseDriverTarget& PoseTarget : Node.PoseTargets)
462   Вызывает PoseTarget.BoneTransforms.SetNum(Node.SourceBones.Num())
```

<a id="sym-998143"></a>

## UAnimGraphNode_PoseDriver::GetColorFromWeight

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 466 · function

```
FLinearColor UAnimGraphNode_PoseDriver::GetColorFromWeight(float InWeight)
```

AST · строки 466–469

```
468 Возвращает FMath::Lerp(FLinearColor::Blue.Desaturate(0.5), FLinearColor::Red, InWeight)
```

<a id="sym-998144"></a>

## UAnimGraphNode_PoseDriver::AutoSetTargetScales

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseDriver.cpp, строка 471 · function

```
void UAnimGraphNode_PoseDriver::AutoSetTargetScales(float & OutMaxDistance)
```

AST · строки 471–500

```
473 Если (LastPreviewComponent && LastPreviewComponent->AnimScriptInstance)
475   Объявляет — const FBoneContainer& RequiredBones = LastPreviewComponent->AnimScriptInstance->GetRequiredBones();
477   Объявляет — TArray<FRBFTarget> RBFTargets;
478   Вызывает Node.GetRBFTargets(RBFTargets, &RequiredBones)
481   Объявляет — TArray<float> Distances;
482   Объявляет — bool bSuccess = FRBFSolver::FindTargetNeighbourDistances(Node.RBFParams, RBFTargets, Distances);
483   Если (bSuccess)
486     Записывает в OutMaxDistance значение KINDA_SMALL_NUMBER
487     Перебор — for (float Distance : Distances)
489       Записывает в OutMaxDistance значение FMath::Max(OutMaxDistance, Distance)
493     Цикл — for (int32 TargetIdx = 0; TargetIdx < Node.PoseTargets.Num(); TargetIdx++)
495       Объявляет — FPoseDriverTarget& PoseTarget = Node.PoseTargets[TargetIdx];
496       Записывает в PoseTarget.TargetScale значение Distances[TargetIdx] / OutMaxDistance
```

<a id="sym-998145"></a>

## UAnimGraphNode_PoseHandler::UAnimGraphNode_PoseHandler

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseHandler.cpp, строка 11 · function

```
UAnimGraphNode_PoseHandler::UAnimGraphNode_PoseHandler(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
12 Инициализирует — :Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-998146"></a>

## UAnimGraphNode_PoseHandler::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseHandler.cpp, строка 17 · function

```
void UAnimGraphNode_PoseHandler::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

AST · строки 17–22

```
19 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
21 Вызывает ValidateAnimNodeDuringCompilationHelper(ForSkeleton, MessageLog, GetPoseHandlerNode()->PoseAsset, UPoseAsset::StaticClass(), FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_PoseHandler, PoseAsset)), GET_MEMBER_NAME_CHECKED(FAnimNode_PoseHandler, PoseAsset))
```

<a id="sym-998147"></a>

## UAnimGraphNode_PoseHandler::SetAnimationAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseHandler.cpp, строка 24 · function

```
void UAnimGraphNode_PoseHandler::SetAnimationAsset(UAnimationAsset * Asset)
```

AST · строки 24–30

```
26 Если (UPoseAsset* PoseAsset = Cast<UPoseAsset>(Asset))
28   Записывает в GetPoseHandlerNode()->PoseAsset значение PoseAsset
```

<a id="sym-998148"></a>

## UAnimGraphNode_PoseHandler::OnOverrideAssets

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseHandler.cpp, строка 32 · function

```
void UAnimGraphNode_PoseHandler::OnOverrideAssets(IAnimBlueprintNodeOverrideAssetsContext & InContext) const
```

AST · строки 32–42

```
34 Если (InContext.GetAssets().Num() > 0)
36   Если (UPoseAsset* PoseAsset = Cast<UPoseAsset>(InContext.GetAssets()[0]))
38     Объявляет — FAnimNode_PoseHandler& AnimNode = InContext.GetAnimNode<FAnimNode_PoseHandler>();
39     Вызывает AnimNode.SetPoseAsset(PoseAsset)
```

<a id="sym-998149"></a>

## UAnimGraphNode_PoseHandler::PreloadRequiredAssets

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseHandler.cpp, строка 44 · function

```
void UAnimGraphNode_PoseHandler::PreloadRequiredAssets()
```

AST · строки 44–49

```
46 Вызывает PreloadRequiredAssetsHelper(GetPoseHandlerNode()->PoseAsset, FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_PoseHandler, PoseAsset)))
48 Вызывает Super::PreloadRequiredAssets()
```

<a id="sym-998150"></a>

## UAnimGraphNode_PoseHandler::GetAnimationAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseHandler.cpp, строка 51 · function

```
UAnimationAsset * UAnimGraphNode_PoseHandler::GetAnimationAsset() const
```

AST · строки 51–61

```
53 Объявляет — UPoseAsset* PoseAsset = GetPoseHandlerNode()->PoseAsset;
54 Объявляет — UEdGraphPin* PoseAssetPin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_PoseHandler, PoseAsset));
55 Если (PoseAssetPin != nullptr && PoseAsset == nullptr)
57   Записывает в PoseAsset значение Cast<UPoseAsset>(PoseAssetPin->DefaultObject)
60 Возвращает PoseAsset
```

<a id="sym-998151"></a>

## UAnimGraphNode_PoseHandler::GetAnimationAssetClass

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseHandler.cpp, строка 63 · function

```
TSubclassOf<UAnimationAsset> UAnimGraphNode_PoseHandler::GetAnimationAssetClass() const
```

Возвращает результат UPoseAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает UPoseAsset::StaticClass()
```

<a id="sym-998152"></a>

## UAnimGraphNode_PoseSnapshot::UAnimGraphNode_PoseSnapshot

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseSnapshot.cpp, строка 12 · function

```
UAnimGraphNode_PoseSnapshot::UAnimGraphNode_PoseSnapshot(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-998153"></a>

## UAnimGraphNode_PoseSnapshot::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseSnapshot.cpp, строка 17 · function

```
FText UAnimGraphNode_PoseSnapshot::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "UAnimGraphNode_PoseSnapshot_Tooltip", "Returns local space pose snapshot.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает LOCTEXT("UAnimGraphNode_PoseSnapshot_Tooltip", "Returns local space pose snapshot.")
```

<a id="sym-998154"></a>

## UAnimGraphNode_PoseSnapshot::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseSnapshot.cpp, строка 22 · function

```
FText UAnimGraphNode_PoseSnapshot::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "UAnimGraphNode_PoseSnapshot_Title", "Pose Snapshot". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("UAnimGraphNode_PoseSnapshot_Title", "Pose Snapshot")
```

<a id="sym-998155"></a>

## UAnimGraphNode_PoseSnapshot::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_PoseSnapshot.cpp, строка 27 · function

```
FText UAnimGraphNode_PoseSnapshot::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "UAnimGraphNode_PoseSnapshot_Category", "Animation|Poses". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("UAnimGraphNode_PoseSnapshot_Category", "Animation|Poses")
```

<a id="sym-998156"></a>

## UAnimGraphNode_RandomPlayer::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_RandomPlayer.cpp, строка 13 · function

```
FLinearColor UAnimGraphNode_RandomPlayer::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.10f, 0.60f, 0.12f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает FLinearColor(0.10f, 0.60f, 0.12f)
```

<a id="sym-998157"></a>

## UAnimGraphNode_RandomPlayer::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_RandomPlayer.cpp, строка 18 · function

```
FText UAnimGraphNode_RandomPlayer::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeToolTip", "Plays sequences picked from a provided list in random orders.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("NodeToolTip", "Plays sequences picked from a provided list in random orders.")
```

<a id="sym-998158"></a>

## UAnimGraphNode_RandomPlayer::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_RandomPlayer.cpp, строка 23 · function

```
FText UAnimGraphNode_RandomPlayer::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Random Sequence Player". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("NodeTitle", "Random Sequence Player")
```

<a id="sym-998159"></a>

## UAnimGraphNode_RandomPlayer::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_RandomPlayer.cpp, строка 28 · function

```
FText UAnimGraphNode_RandomPlayer::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "NodeCategory", "Animation|Sequences". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("NodeCategory", "Animation|Sequences")
```

<a id="sym-998160"></a>

## UAnimGraphNode_RandomPlayer::GetOutputLinkAttributes

Source/Editor/AnimGraph/Private/AnimGraphNode_RandomPlayer.cpp, строка 33 · function

```
void UAnimGraphNode_RandomPlayer::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

AST · строки 33–42

```
35 Вызывает OutAttributes.Add(UE::Anim::FAttributes::Curves)
36 Вызывает OutAttributes.Add(UE::Anim::FAttributes::Attributes)
38 Если (UE::Anim::IAnimRootMotionProvider::Get())
40   Вызывает OutAttributes.Add(UE::Anim::IAnimRootMotionProvider::AttributeName)
```

<a id="sym-998161"></a>

## UAnimGraphNode_RandomPlayer::PreloadRequiredAssets

Source/Editor/AnimGraph/Private/AnimGraphNode_RandomPlayer.cpp, строка 44 · function

```
void UAnimGraphNode_RandomPlayer::PreloadRequiredAssets()
```

AST · строки 44–52

```
46 Перебор — for (const FRandomPlayerSequenceEntry& Entry : Node.Entries)
48   Вызывает PreloadObject(Entry.Sequence)
51 Вызывает Super::PreloadRequiredAssets()
```

<a id="sym-998162"></a>

## UAnimGraphNode_RefPoseBase::UAnimGraphNode_RefPoseBase

Source/Editor/AnimGraph/Private/AnimGraphNode_RefPoseBase.cpp, строка 10 · function

```
UAnimGraphNode_RefPoseBase::UAnimGraphNode_RefPoseBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-998163"></a>

## UAnimGraphNode_RefPoseBase::GetNodeCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_RefPoseBase.cpp, строка 15 · function

```
FString UAnimGraphNode_RefPoseBase::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Animation|Poses". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает TEXT("Animation|Poses")
```

<a id="sym-998164"></a>

## UAnimGraphNode_RefPoseBase::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_RefPoseBase.cpp, строка 20 · function

```
FLinearColor UAnimGraphNode_RefPoseBase::GetNodeTitleColor() const
```

AST · строки 20–30

```
22 Если ( Node.GetRefPoseType() == EIT_Additive )
24   Возвращает FLinearColor(0.10f, 0.60f, 0.12f)
26 Иначе
28   Возвращает FColor(200, 100, 100)
```

<a id="sym-998165"></a>

## UAnimGraphNode_RemoveCurve::UAnimGraphNode_RemoveCurve

Source/Editor/AnimGraph/Private/AnimGraphNode_RemoveCurve.cpp, строка 9 · function

```
UAnimGraphNode_RemoveCurve::UAnimGraphNode_RemoveCurve()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-998166"></a>

## UAnimGraphNode_RemoveCurve::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_RemoveCurve.cpp, строка 13 · function

```
FText UAnimGraphNode_RemoveCurve::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_RemoveCurve_Category", "Animation|Curves". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("AnimGraphNode_RemoveCurve_Category", "Animation|Curves")
```

<a id="sym-998167"></a>

## UAnimGraphNode_RemoveCurve::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_RemoveCurve.cpp, строка 18 · function

```
FText UAnimGraphNode_RemoveCurve::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_RemoveCurve_Tooltip", "Removes animation curves from the pose input". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("AnimGraphNode_RemoveCurve_Tooltip", "Removes animation curves from the pose input")
```

<a id="sym-998168"></a>

## UAnimGraphNode_RemoveCurve::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_RemoveCurve.cpp, строка 23 · function

```
FText UAnimGraphNode_RemoveCurve::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_RemoveCurve_Title", "Remove Curve". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("AnimGraphNode_RemoveCurve_Title", "Remove Curve")
```

<a id="sym-998169"></a>

## UAnimGraphNode_ResetRoot::UAnimGraphNode_ResetRoot

Source/Editor/AnimGraph/Private/AnimGraphNode_ResetRoot.cpp, строка 14 · function

```
UAnimGraphNode_ResetRoot::UAnimGraphNode_ResetRoot(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-998170"></a>

## UAnimGraphNode_ResetRoot::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_ResetRoot.cpp, строка 19 · function

```
FText UAnimGraphNode_ResetRoot::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "ResetRoot", "Reset Root Transform". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("ResetRoot", "Reset Root Transform")
```

<a id="sym-998171"></a>

## UAnimGraphNode_ResetRoot::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_ResetRoot.cpp, строка 24 · function

```
FText UAnimGraphNode_ResetRoot::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "UAnimGraphNode_ResetRoot_Tooltip", "Reset Root Transform, but maintain Children Transforms in Component Space.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("UAnimGraphNode_ResetRoot_Tooltip", "Reset Root Transform, but maintain Children Transforms in Component Space.")
```

<a id="sym-998172"></a>

## UAnimGraphNode_ResetRoot::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_ResetRoot.cpp, строка 29 · function

```
FText UAnimGraphNode_ResetRoot::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат GetControllerDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает GetControllerDescription()
```

<a id="sym-998173"></a>

## UAnimGraphNode_ResetRoot::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_ResetRoot.cpp, строка 34 · function

```
void UAnimGraphNode_ResetRoot::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-998174"></a>

## UAnimGraphNode_RigidBody::UAnimGraphNode_RigidBody

Source/Editor/AnimGraph/Private/AnimGraphNode_RigidBody.cpp, строка 27 · function

```
UAnimGraphNode_RigidBody::UAnimGraphNode_RigidBody(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–30

```
28 Инициализирует — : Super(ObjectInitializer)
29 Пустое тело функции.
```

<a id="sym-998175"></a>

## UAnimGraphNode_RigidBody::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_RigidBody.cpp, строка 32 · function

```
FText UAnimGraphNode_RigidBody::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_RigidBody_ControllerDescription", "Rigid body simulation for physics asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("AnimGraphNode_RigidBody_ControllerDescription", "Rigid body simulation for physics asset")
```

<a id="sym-998176"></a>

## UAnimGraphNode_RigidBody::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_RigidBody.cpp, строка 37 · function

```
FText UAnimGraphNode_RigidBody::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_RigidBody_Tooltip", "This simulates based on the skeletal mesh component's physics asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает LOCTEXT("AnimGraphNode_RigidBody_Tooltip", "This simulates based on the skeletal mesh component's physics asset")
```

<a id="sym-998177"></a>

## UAnimGraphNode_RigidBody::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_RigidBody.cpp, строка 42 · function

```
FText UAnimGraphNode_RigidBody::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 42–45

```
44 Возвращает FText(LOCTEXT("AnimGraphNode_RigidBody_NodeTitle", "RigidBody"))
```

<a id="sym-998178"></a>

## UAnimGraphNode_RigidBody::GetNodeCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_RigidBody.cpp, строка 47 · function

```
FString UAnimGraphNode_RigidBody::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Animation|Dynamics". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает TEXT("Animation|Dynamics")
```

<a id="sym-998179"></a>

## UAnimGraphNode_RigidBody::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_RigidBody.cpp, строка 52 · function

```
void UAnimGraphNode_RigidBody::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

Передаёт управление Super::ValidateAnimNodeDuringCompilation с аргументами ForSkeleton, MessageLog. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
```

<a id="sym-998180"></a>

## UAnimGraphNode_RigidBody::Draw

Source/Editor/AnimGraph/Private/AnimGraphNode_RigidBody.cpp, строка 57 · function

```
void UAnimGraphNode_RigidBody::Draw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * PreviewSkelMeshComp,const bool bIsSelected,const bool bIsPoseWatchEnabled) const
```

AST · строки 57–87

```
59 Если (const FAnimNode_RigidBody* const RuntimeRigidBodyNode = GetDebuggedAnimNode<FAnimNode_RigidBody>())
61   Если (UPhysicsAsset* const PhysicsAsset = RuntimeRigidBodyNode->GetPhysicsAsset())
63     Объявляет — IPhysicsAssetRenderInterface& PhysicsAssetRenderInterface = IModularFeatures::Get().GetModularFeature<IPhysicsAssetRenderInterface>(IPhysicsAssetRenderInterface::GetModularFeatureName());
66     Если (bIsSelected || (bIsPoseWatchEnabled && PoseWatchElementBodies.IsValid() && PoseWatchElementBodies->GetIsVisible()))
68       Объявляет — FColor PrimitiveColorOverride = FColor::Transparent;
71       Если (!bIsSelected)
73         Записывает в PrimitiveColorOverride значение PoseWatchElementBodies->GetColor()
74         Записывает в PrimitiveColorOverride.A значение 255
77       Вызывает PhysicsAssetRenderInterface.DebugDrawBodies(PreviewSkelMeshComp, PhysicsAsset, PDI, PrimitiveColorOverride)
81     Если (bIsSelected || (bIsPoseWatchEnabled && PoseWatchElementConstraints.IsValid() && PoseWatchElementConstraints->GetIsVisible()))
83       Вызывает PhysicsAssetRenderInterface.DebugDrawConstraints(PreviewSkelMeshComp, PhysicsAsset, PDI)
```

<a id="sym-998181"></a>

## UAnimGraphNode_RigidBody::OnPoseWatchChanged

Source/Editor/AnimGraph/Private/AnimGraphNode_RigidBody.cpp, строка 89 · function

```
void UAnimGraphNode_RigidBody::OnPoseWatchChanged(const bool IsPoseWatchEnabled,TObjectPtr<UPoseWatch> InPoseWatch,FEditorModeTools & InModeTools,FAnimNode_Base * InRuntimeNode)
```

AST · строки 89–107

```
91 Вызывает Super::OnPoseWatchChanged(IsPoseWatchEnabled, InPoseWatch, InModeTools, InRuntimeNode)
93 Объявляет — UPoseWatch* const PoseWatch = InPoseWatch.Get();
95 Если (PoseWatch)
98   Записывает в PoseWatchElementBodies значение InPoseWatch.Get()->FindOrAddElement(FText(LOCTEXT("PoseWatchElementLabel_RigidBody_PhysicsBodies", "Physics Bodies")), TEXT("PhysicsAssetEditor.Tree.Body"))
99   Записывает в PoseWatchElementConstraints значение InPoseWatch.Get()->FindOrAddElement(FText(LOCTEXT("PoseWatchElementLabel__RigidBody_PhysicsConstraints", "Physics Constraints")), TEXT("PhysicsAssetEditor.Tree.Constraint"))
101   Вызывает check(PoseWatchElementConstraints.IsValid())
102   Если (PoseWatchElementConstraints.IsValid())
104     Вызывает PoseWatchElementConstraints->SetHasColor(false)
```

<a id="sym-998182"></a>

## UAnimGraphNode_RigidBody::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_RigidBody.cpp, строка 109 · function

```
void UAnimGraphNode_RigidBody::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 109–172

```
111 Вызывает Super::CustomizeDetails(DetailBuilder)
113 Объявляет — IDetailCategoryBuilder& ViewportCategory = DetailBuilder.EditCategory(TEXT("Debug Visualization"));
114 Объявляет — FDetailWidgetRow& WidgetRow = ViewportCategory.AddCustomRow(LOCTEXT("ToggleDebugVisualizationButtonRow", "DebugVisualization"));
115 Объявляет — FAnimNode_RigidBody* const RigidBodyNode = static_cast<FAnimNode_RigidBody*>(GetDebuggedAnimNode());
117 Операция — WidgetRow [ SNew(SHorizontalBox) // Show/Hide Bodies button. + SHorizontalBox::Slot() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([this](){ this->ToggleBodyVisibility(); return FReply::Handled(); }) .ButtonColorAndOpacity_Lambda([this](){ return (AreAnyBodiesHidden()) ? FAppStyle::Get().GetSlateColor("Colors.AccentRed") : FAppStyle::Get().GetSlateColor("Colors.AccentGreen"); }) .Content() [ SNew(STextBlock) .Text_Lambda([this]() { return (AreAnyBodiesHidden()) ? LOCTEXT("ShowAllBodiesButtonText", "Show All Bodies") : LOCTEXT("HideAllBodiesButtonText", "Hide All Bodies"); }) .ToolTipText(LOCTEXT("ToggleBodyVisibilityButtonToolTip", "Toggle debug visualization of all physics bodies")) ] ] // Show/Hide Constraints button. + SHorizontalBox::Slot() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([this](){ this->ToggleConstraintVisibility(); return FReply::Handled(); }) .ButtonColorAndOpacity_Lambda([this]() { return (AreAnyConstraintsHidden()) ? FAppStyle::Get().GetSlateColor("Colors.AccentRed") : FAppStyle::Get().GetSlateColor("Colors.AccentGreen"); }) .Content() [ SNew(STextBlock) .Text_Lambda([this]() { return (AreAnyConstraintsHidden()) ? LOCTEXT("ShowAllConstraintsButtonText", "Show All Constraints") : LOCTEXT("HideAllConstraintsButtonText", "Hide All Constraints"); }) .ToolTipText(LOCTEXT("ToggleConstraintVisibilityButtonToolTip", "Toggle debug visualization of all physics constriants")) ] ] ]
154 Объявляет — IDetailCategoryBuilder& SettingsCategory = DetailBuilder.EditCategory(TEXT("Settings"));
155 Объявляет — TSharedRef<IPropertyHandle> AllowPoseScalePropagationHandle = DetailBuilder.GetProperty(TEXT("Node.bAllowPoseScalePropagation"), GetClass());
157 Объявляет — TAttribute<EVisibility> VisiblityAttr = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&UAnimGraphNode_RigidBody::ShouldShowPoseScalePropagationSettings));
159 Вызывает SettingsCategory.AddCustomRow(AllowPoseScalePropagationHandle->GetPropertyDisplayName(), true) .NameContent() [ AllowPoseScalePropagationHandle->CreatePropertyNameWidget() ] .ValueContent() [ AllowPoseScalePropagationHandle->CreatePropertyValueWidget() ] .Visibility(VisiblityAttr)
170 Вызывает AllowPoseScalePropagationHandle->MarkHiddenByCustomization()
```

<a id="sym-998183"></a>

## UAnimGraphNode_RigidBody::CustomizeDetails::__anon996720f50102

Source/Editor/AnimGraph/Private/AnimGraphNode_RigidBody.cpp, строка 126 · function

```
UAnimGraphNode_RigidBody::CustomizeDetails::__anon996720f50102()
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [this]
126 Вызывает this->ToggleBodyVisibility()
126 Возвращает FReply::Handled()
```

<a id="sym-998184"></a>

## UAnimGraphNode_RigidBody::CustomizeDetails::__anon996720f50202

Source/Editor/AnimGraph/Private/AnimGraphNode_RigidBody.cpp, строка 127 · function

```
UAnimGraphNode_RigidBody::CustomizeDetails::__anon996720f50202()
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — [this]
127 Возвращает (AreAnyBodiesHidden()) ? FAppStyle::Get().GetSlateColor("Colors.AccentRed") : FAppStyle::Get().GetSlateColor("Colors.AccentGreen")
```

<a id="sym-998185"></a>

## UAnimGraphNode_RigidBody::CustomizeDetails::__anon996720f50302

Source/Editor/AnimGraph/Private/AnimGraphNode_RigidBody.cpp, строка 131 · function

```
UAnimGraphNode_RigidBody::CustomizeDetails::__anon996720f50302()
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — [this]
131 Возвращает (AreAnyBodiesHidden()) ? LOCTEXT("ShowAllBodiesButtonText", "Show All Bodies") : LOCTEXT("HideAllBodiesButtonText", "Hide All Bodies")
```

<a id="sym-998186"></a>

## UAnimGraphNode_RigidBody::CustomizeDetails::__anon996720f50402

Source/Editor/AnimGraph/Private/AnimGraphNode_RigidBody.cpp, строка 141 · function

```
UAnimGraphNode_RigidBody::CustomizeDetails::__anon996720f50402()
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — [this]
141 Вызывает this->ToggleConstraintVisibility()
141 Возвращает FReply::Handled()
```

<a id="sym-998187"></a>

## UAnimGraphNode_RigidBody::CustomizeDetails::__anon996720f50502

Source/Editor/AnimGraph/Private/AnimGraphNode_RigidBody.cpp, строка 142 · function

```
UAnimGraphNode_RigidBody::CustomizeDetails::__anon996720f50502()
```

Лямбда AST · строки 142–142

```
142 Захват лямбды — [this]
142 Возвращает (AreAnyConstraintsHidden()) ? FAppStyle::Get().GetSlateColor("Colors.AccentRed") : FAppStyle::Get().GetSlateColor("Colors.AccentGreen")
```

<a id="sym-998188"></a>

## UAnimGraphNode_RigidBody::CustomizeDetails::__anon996720f50602

Source/Editor/AnimGraph/Private/AnimGraphNode_RigidBody.cpp, строка 146 · function

```
UAnimGraphNode_RigidBody::CustomizeDetails::__anon996720f50602()
```

Лямбда AST · строки 146–146

```
146 Захват лямбды — [this]
146 Возвращает (AreAnyConstraintsHidden()) ? LOCTEXT("ShowAllConstraintsButtonText", "Show All Constraints") : LOCTEXT("HideAllConstraintsButtonText", "Hide All Constraints")
```

<a id="sym-998189"></a>

## UAnimGraphNode_RigidBody::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_RigidBody.cpp, строка 174 · function

```
void UAnimGraphNode_RigidBody::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 174–180

```
176 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
178 Объявляет — IPhysicsAssetRenderInterface& PhysicsAssetRenderInterface = IModularFeatures::Get().GetModularFeature<IPhysicsAssetRenderInterface>(IPhysicsAssetRenderInterface::GetModularFeatureName());
179 Вызывает PhysicsAssetRenderInterface.SaveConfig()
```

<a id="sym-998190"></a>

## UAnimGraphNode_RigidBody::ToggleBodyVisibility

Source/Editor/AnimGraph/Private/AnimGraphNode_RigidBody.cpp, строка 182 · function

```
void UAnimGraphNode_RigidBody::ToggleBodyVisibility()
```

AST · строки 182–192

```
184 Объявляет — FAnimNode_RigidBody* const RigidBodyNode = static_cast<FAnimNode_RigidBody*>(GetDebuggedAnimNode());
186 Объявляет — IPhysicsAssetRenderInterface& PhysicsAssetRenderInterface = IModularFeatures::Get().GetModularFeature<IPhysicsAssetRenderInterface>(IPhysicsAssetRenderInterface::GetModularFeatureName());
188 Если (RigidBodyNode)
190   Вызывает PhysicsAssetRenderInterface.ToggleShowAllBodies(RigidBodyNode->GetPhysicsAsset())
```

<a id="sym-998191"></a>

## UAnimGraphNode_RigidBody::ToggleConstraintVisibility

Source/Editor/AnimGraph/Private/AnimGraphNode_RigidBody.cpp, строка 194 · function

```
void UAnimGraphNode_RigidBody::ToggleConstraintVisibility()
```

AST · строки 194–203

```
196 Объявляет — FAnimNode_RigidBody* const RigidBodyNode = static_cast<FAnimNode_RigidBody*>(GetDebuggedAnimNode());
197 Объявляет — IPhysicsAssetRenderInterface& PhysicsAssetRenderInterface = IModularFeatures::Get().GetModularFeature<IPhysicsAssetRenderInterface>(IPhysicsAssetRenderInterface::GetModularFeatureName());
199 Если (RigidBodyNode)
201   Вызывает PhysicsAssetRenderInterface.ToggleShowAllConstraints(RigidBodyNode->GetPhysicsAsset())
```

<a id="sym-998192"></a>

## UAnimGraphNode_RigidBody::AreAnyBodiesHidden

Source/Editor/AnimGraph/Private/AnimGraphNode_RigidBody.cpp, строка 205 · function

```
bool UAnimGraphNode_RigidBody::AreAnyBodiesHidden() const
```

AST · строки 205–216

```
207 Объявляет — FAnimNode_RigidBody* const RigidBodyNode = static_cast<FAnimNode_RigidBody*>(GetDebuggedAnimNode());
208 Объявляет — IPhysicsAssetRenderInterface& PhysicsAssetRenderInterface = IModularFeatures::Get().GetModularFeature<IPhysicsAssetRenderInterface>(IPhysicsAssetRenderInterface::GetModularFeatureName());
210 Если (RigidBodyNode)
212   Возвращает PhysicsAssetRenderInterface.AreAnyBodiesHidden(RigidBodyNode->GetPhysicsAsset())
215 Возвращает false
```

<a id="sym-998193"></a>

## UAnimGraphNode_RigidBody::AreAnyConstraintsHidden

Source/Editor/AnimGraph/Private/AnimGraphNode_RigidBody.cpp, строка 218 · function

```
bool UAnimGraphNode_RigidBody::AreAnyConstraintsHidden() const
```

AST · строки 218–229

```
220 Объявляет — FAnimNode_RigidBody* const RigidBodyNode = static_cast<FAnimNode_RigidBody*>(GetDebuggedAnimNode());
221 Объявляет — IPhysicsAssetRenderInterface& PhysicsAssetRenderInterface = IModularFeatures::Get().GetModularFeature<IPhysicsAssetRenderInterface>(IPhysicsAssetRenderInterface::GetModularFeatureName());
223 Если (RigidBodyNode)
225   Возвращает PhysicsAssetRenderInterface.AreAnyConstraintsHidden(RigidBodyNode->GetPhysicsAsset())
228 Возвращает false
```

<a id="sym-998194"></a>

## UAnimGraphNode_RigidBody::ShouldShowPoseScalePropagationSettings

Source/Editor/AnimGraph/Private/AnimGraphNode_RigidBody.cpp, строка 231 · function

```
EVisibility UAnimGraphNode_RigidBody::ShouldShowPoseScalePropagationSettings()
```

AST · строки 231–234

```
233 Возвращает RigidBodyNodeIsPoseScalePropagationEnabledGlobally() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-998195"></a>

## FPoseLinkMappingRecord::PatchLinkIndex

Source/Editor/AnimGraph/Private/AnimGraphNode_Root.cpp, строка 15 · function

```
void FPoseLinkMappingRecord::PatchLinkIndex(uint8 * DestinationPtr,int32 LinkID,int32 SourceLinkID) const
```

AST · строки 15–38

```
17 Вызывает checkSlow(IsValid())
19 Записывает в DestinationPtr значение ChildProperty->ContainerPtrToValuePtr<uint8>(DestinationPtr)
21 Если (ChildPropertyIndex != INDEX_NONE)
23   Объявляет — FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(ChildProperty);
25   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, DestinationPtr);
26   Вызывает check(ArrayHelper.IsValidIndex(ChildPropertyIndex))
28   Записывает в DestinationPtr значение ArrayHelper.GetRawPtr(ChildPropertyIndex)
32 Вызывает check((LinkID == INDEX_NONE) || (LinkID != SourceLinkID))
35 Объявляет — FPoseLinkBase& PoseLink = *((FPoseLinkBase*)DestinationPtr);
36 Записывает в PoseLink.LinkID значение LinkID
37 Записывает в PoseLink.SourceLinkID значение SourceLinkID
```

<a id="sym-998196"></a>

## UAnimGraphNode_Root::UAnimGraphNode_Root

Source/Editor/AnimGraph/Private/AnimGraphNode_Root.cpp, строка 45 · function

```
UAnimGraphNode_Root::UAnimGraphNode_Root(const FObjectInitializer & ObjectInitializer)
```

AST · строки 45–48

```
46 Инициализирует — : Super(ObjectInitializer)
47 Пустое тело функции.
```

<a id="sym-998197"></a>

## UAnimGraphNode_Root::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_Root.cpp, строка 50 · function

```
void UAnimGraphNode_Root::Serialize(FArchive & Ar)
```

AST · строки 50–64

```
52 Вызывает Super::Serialize(Ar)
54 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
56 Объявляет — const int32 CustomAnimVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
58 Если (Ar.IsLoading() && CustomAnimVersion < FFortniteMainBranchObjectVersion::AnimNodeRootDefaultGroupChange)
60   Ветка препроцессора — #if WITH_EDITORONLY_DATA
61     Записывает в Node.LayerGroup значение Node.Group_DEPRECATED
```

<a id="sym-998198"></a>

## UAnimGraphNode_Root::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_Root.cpp, строка 66 · function

```
FLinearColor UAnimGraphNode_Root::GetNodeTitleColor() const
```

AST · строки 66–69

```
68 Возвращает GetDefault<UGraphEditorSettings>()->ResultNodeTitleColor
```

<a id="sym-998199"></a>

## UAnimGraphNode_Root::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_Root.cpp, строка 71 · function

```
FText UAnimGraphNode_Root::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 71–87

```
73 Объявляет — FText DefaultTitle = LOCTEXT("AnimGraphNodeRoot_Title", "Output Pose");
75 Если (TitleType != ENodeTitleType::FullTitle)
77   Возвращает DefaultTitle
79 Иначе
81   Объявляет — FFormatNamedArguments Args;
82   Вызывает Args.Add(TEXT("NodeTitle"), DefaultTitle)
83   Вызывает Args.Add(TEXT("Name"), FText::FromString(GetOuter()->GetName()))
85   Возвращает FText::Format(LOCTEXT("AnimGraphNodeRoot_TitleNamed", "{NodeTitle}\n{Name}"), Args)
```

<a id="sym-998200"></a>

## UAnimGraphNode_Root::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_Root.cpp, строка 89 · function

```
FText UAnimGraphNode_Root::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNodeRoot_Tooltip", "Wire the final animation pose for this graph into this node". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает LOCTEXT("AnimGraphNodeRoot_Tooltip", "Wire the final animation pose for this graph into this node")
```

<a id="sym-998201"></a>

## UAnimGraphNode_Root::IsPoseWatchable

Source/Editor/AnimGraph/Private/AnimGraphNode_Root.cpp, строка 94 · function

```
bool UAnimGraphNode_Root::IsPoseWatchable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 94–97

```
96 Возвращает false
```

<a id="sym-998202"></a>

## UAnimGraphNode_Root::IsSinkNode

Source/Editor/AnimGraph/Private/AnimGraphNode_Root.cpp, строка 99 · function

```
bool UAnimGraphNode_Root::IsSinkNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 99–102

```
101 Возвращает true
```

<a id="sym-998203"></a>

## UAnimGraphNode_Root::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_Root.cpp, строка 104 · function

```
void UAnimGraphNode_Root::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 104–107

```
105 Пустое тело функции.
```

<a id="sym-998204"></a>

## UAnimGraphNode_Root::GetDocumentationLink

Source/Editor/AnimGraph/Private/AnimGraphNode_Root.cpp, строка 109 · function

```
FString UAnimGraphNode_Root::GetDocumentationLink() const
```

Возвращает результат TEXT с аргументами "Shared/GraphNodes/AnimationStateMachine". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает TEXT("Shared/GraphNodes/AnimationStateMachine")
```

<a id="sym-998205"></a>

## UAnimGraphNode_Root::OnProcessDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_Root.cpp, строка 114 · function

```
void UAnimGraphNode_Root::OnProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 114–119

```
116 Объявляет — UAnimGraphNode_Root* TrueNode = InCompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimGraphNode_Root>(this);
118 Вызывает Node.SetName(TrueNode->GetGraph()->GetFName())
```

<a id="sym-998206"></a>

## UAnimGraphNode_Root::OnCopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Private/AnimGraphNode_Root.cpp, строка 121 · function

```
void UAnimGraphNode_Root::OnCopyTermDefaultsToDefaultObject(IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintNodeCopyTermDefaultsContext & InPerNodeContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 121–127

```
123 Объявляет — UAnimGraphNode_Root* TrueNode = InCompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimGraphNode_Root>(this);
125 Объявляет — FAnimNode_Root* DestinationNode = reinterpret_cast<FAnimNode_Root*>(InPerNodeContext.GetDestinationPtr());
126 Вызывает DestinationNode->SetName(TrueNode->GetGraph()->GetFName())
```

<a id="sym-998207"></a>

## UAnimGraphNode_RotateRootBone::UAnimGraphNode_RotateRootBone

Source/Editor/AnimGraph/Private/AnimGraphNode_RotateRootBone.cpp, строка 13 · function

```
UAnimGraphNode_RotateRootBone::UAnimGraphNode_RotateRootBone(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-998208"></a>

## UAnimGraphNode_RotateRootBone::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_RotateRootBone.cpp, строка 18 · function

```
FLinearColor UAnimGraphNode_RotateRootBone::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.7f, 0.7f, 0.7f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FLinearColor(0.7f, 0.7f, 0.7f)
```

<a id="sym-998209"></a>

## UAnimGraphNode_RotateRootBone::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_RotateRootBone.cpp, строка 23 · function

```
FText UAnimGraphNode_RotateRootBone::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "RotateRootBone", "Rotate Root Bone". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("RotateRootBone", "Rotate Root Bone")
```

<a id="sym-998210"></a>

## UAnimGraphNode_RotateRootBone::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_RotateRootBone.cpp, строка 28 · function

```
FText UAnimGraphNode_RotateRootBone::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "RotateRootBone", "Rotate Root Bone". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("RotateRootBone", "Rotate Root Bone")
```

<a id="sym-998211"></a>

## UAnimGraphNode_RotateRootBone::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_RotateRootBone.cpp, строка 33 · function

```
FText UAnimGraphNode_RotateRootBone::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "RotateRootBoneCateogory", "Animation|Misc.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LOCTEXT("RotateRootBoneCateogory", "Animation|Misc.")
```

<a id="sym-998212"></a>

## UAnimGraphNode_RotateRootBone::CustomizePinData

Source/Editor/AnimGraph/Private/AnimGraphNode_RotateRootBone.cpp, строка 38 · function

```
void UAnimGraphNode_RotateRootBone::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 38–57

```
40 Вызывает Super::CustomizePinData(Pin, SourcePropertyName, ArrayIndex)
42 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RotateRootBone, Pitch))
44   Если (!Pin->bHidden)
46     Записывает в Pin->PinFriendlyName значение Node.PitchScaleBiasClamp.GetFriendlyName(Pin->PinFriendlyName)
50 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RotateRootBone, Yaw))
52   Если (!Pin->bHidden)
54     Записывает в Pin->PinFriendlyName значение Node.YawScaleBiasClamp.GetFriendlyName(Pin->PinFriendlyName)
```

<a id="sym-998213"></a>

## UAnimGraphNode_RotateRootBone::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_RotateRootBone.cpp, строка 59 · function

```
void UAnimGraphNode_RotateRootBone::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 59–80

```
61 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
64 Если ((PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bMapRange)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputRange, Min)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputRange, Max)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, Scale)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, Bias)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bClampResult)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, ClampMin)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, ClampMax)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bInterpResult)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, InterpSpeedIncreasing)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, InterpSpeedDecreasing)))
76   Вызывает ReconstructNode()
79 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-998214"></a>

## UAnimGraphNode_RotationMultiplier::UAnimGraphNode_RotationMultiplier

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationMultiplier.cpp, строка 11 · function

```
UAnimGraphNode_RotationMultiplier::UAnimGraphNode_RotationMultiplier(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-998215"></a>

## UAnimGraphNode_RotationMultiplier::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationMultiplier.cpp, строка 16 · function

```
FText UAnimGraphNode_RotationMultiplier::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "ApplyPercentageOfRotation", "Apply a Percentage of Rotation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("ApplyPercentageOfRotation", "Apply a Percentage of Rotation")
```

<a id="sym-998216"></a>

## UAnimGraphNode_RotationMultiplier::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationMultiplier.cpp, строка 21 · function

```
FText UAnimGraphNode_RotationMultiplier::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_RotationMultiplier_Tooltip", "The Apply a Percentage of Rotation control drives the Rotation of a target bone at some specified percentage of the Rotation of another bone within the Skeleton.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("AnimGraphNode_RotationMultiplier_Tooltip", "The Apply a Percentage of Rotation control drives the Rotation of a target bone at some specified percentage of the Rotation of another bone within the Skeleton.")
```

<a id="sym-998217"></a>

## UAnimGraphNode_RotationMultiplier::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationMultiplier.cpp, строка 26 · function

```
FText UAnimGraphNode_RotationMultiplier::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 26–51

```
28 Если ((TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle) && (Node.TargetBone.BoneName == NAME_None))
30   Возвращает GetControllerDescription()
34 Иначе
36   Объявляет — FFormatNamedArguments Args;
37   Вызывает Args.Add(TEXT("ControllerDescription"), GetControllerDescription())
38   Вызывает Args.Add(TEXT("BoneName"), FText::FromName(Node.TargetBone.BoneName))
41   Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
43     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_ModifyBone_ListTitle", "{ControllerDescription} - Bone: {BoneName}"), Args), this)
45   Иначе
47     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_ModifyBone_Title", "{ControllerDescription}\nBone: {BoneName}"), Args), this)
50 Возвращает CachedNodeTitles[TitleType]
```

<a id="sym-998218"></a>

## UAnimGraphNode_RotationOffsetBlendSpace::UAnimGraphNode_RotationOffsetBlendSpace

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpace.cpp, строка 30 · function

```
UAnimGraphNode_RotationOffsetBlendSpace::UAnimGraphNode_RotationOffsetBlendSpace(const FObjectInitializer & ObjectInitializer)
```

AST · строки 30–33

```
31 Инициализирует — : Super(ObjectInitializer)
32 Пустое тело функции.
```

<a id="sym-998219"></a>

## UAnimGraphNode_RotationOffsetBlendSpace::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpace.cpp, строка 35 · function

```
void UAnimGraphNode_RotationOffsetBlendSpace::Serialize(FArchive & Ar)
```

AST · строки 35–51

```
38 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
39 Если (Ar.IsLoading())
41   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
42   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
46     Записывает в Node.AlphaBoolBlend.BlendOption значение EAlphaBlendOption::Linear
50 Вызывает Super::Serialize(Ar)
```

<a id="sym-998220"></a>

## UAnimGraphNode_RotationOffsetBlendSpace::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpace.cpp, строка 53 · function

```
FText UAnimGraphNode_RotationOffsetBlendSpace::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 53–93

```
55 Объявляет — UBlendSpace* BlendSpaceToCheck = Node.GetBlendSpace();
56 Объявляет — UEdGraphPin* BlendSpacePin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RotationOffsetBlendSpace, BlendSpace));
57 Если (BlendSpacePin != nullptr && BlendSpaceToCheck == nullptr)
59   Записывает в BlendSpaceToCheck значение Cast<UBlendSpace>(BlendSpacePin->DefaultObject)
62 Если (BlendSpaceToCheck == nullptr)
64   Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
66     Возвращает LOCTEXT("RotationOffsetBlend_NONE_ListTitle", "AimOffset Player '(None)'")
68   Иначе
70     Возвращает LOCTEXT("RotationOffsetBlend_NONE_Title", "(None)\nAimOffset Player")
75 Иначе
77   Объявляет — const FText BlendSpaceName = FText::FromString(BlendSpaceToCheck->GetName());
79   Объявляет — FFormatNamedArguments Args;
80   Вызывает Args.Add(TEXT("BlendSpaceName"), BlendSpaceName)
83   Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
85     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AimOffsetListTitle", "AimOffset Player '{BlendSpaceName}'"), Args), this)
87   Иначе
89     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AimOffsetFullTitle", "{BlendSpaceName}\nAimOffset Player"), Args), this)
92 Возвращает CachedNodeTitles[TitleType]
```

<a id="sym-998221"></a>

## UAnimGraphNode_RotationOffsetBlendSpace::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpace.cpp, строка 95 · function

```
void UAnimGraphNode_RotationOffsetBlendSpace::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

AST · строки 95–128

```
97 Вызывает GetMenuActionsHelper( InActionRegistrar, GetClass(), { UAimOffsetBlendSpace::StaticClass(), UAimOffsetBlendSpace1D::StaticClass() }, { }, [](const FAssetData& InAssetData, UClass* InClass) { if(InAssetData.IsValid()) { return FText::Format(LOCTEXT("MenuDescFormat", "AimOffset Player '{0}'"), FText::FromName(InAssetData.AssetName)); } else { return LOCTEXT("MenuDesc", "AimOffset Player"); } }, [](const FAssetData& InAssetData, UClass* InClass) { if(InAssetData.IsValid()) { return FText::Format(LOCTEXT("MenuDescTooltipFormat", "AimOffset Player\n'{0}'"), FText::FromString(InAssetData.GetObjectPathString())); } else { return LOCTEXT("MenuDescTooltip", "AimOffset Player"); } }, [](UEdGraphNode* InNewNode, bool bInIsTemplateNode, const FAssetData InAssetData) { UAnimGraphNode_AssetPlayerBase::SetupNewNode(InNewNode, bInIsTemplateNode, InAssetData); })
```

<a id="sym-998222"></a>

## UAnimGraphNode_RotationOffsetBlendSpace::GetMenuActions::__anon753f1e000102

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpace.cpp, строка 103 · function

```
UAnimGraphNode_RotationOffsetBlendSpace::GetMenuActions::__anon753f1e000102(const FAssetData& InAssetData, UClass* InClass)
```

Лямбда AST · строки 103–112

```
102 Захват лямбды — []
104 Если (InAssetData.IsValid())
106   Возвращает FText::Format(LOCTEXT("MenuDescFormat", "AimOffset Player '{0}'"), FText::FromName(InAssetData.AssetName))
108 Иначе
110   Возвращает LOCTEXT("MenuDesc", "AimOffset Player")
```

<a id="sym-998223"></a>

## UAnimGraphNode_RotationOffsetBlendSpace::GetMenuActions::__anon753f1e000202

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpace.cpp, строка 114 · function

```
UAnimGraphNode_RotationOffsetBlendSpace::GetMenuActions::__anon753f1e000202(const FAssetData& InAssetData, UClass* InClass)
```

Лямбда AST · строки 114–123

```
113 Захват лямбды — []
115 Если (InAssetData.IsValid())
117   Возвращает FText::Format(LOCTEXT("MenuDescTooltipFormat", "AimOffset Player\n'{0}'"), FText::FromString(InAssetData.GetObjectPathString()))
119 Иначе
121   Возвращает LOCTEXT("MenuDescTooltip", "AimOffset Player")
```

<a id="sym-998224"></a>

## UAnimGraphNode_RotationOffsetBlendSpace::GetMenuActions::__anon753f1e000302

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpace.cpp, строка 125 · function

```
UAnimGraphNode_RotationOffsetBlendSpace::GetMenuActions::__anon753f1e000302(UEdGraphNode* InNewNode, bool bInIsTemplateNode, const FAssetData InAssetData)
```

Лямбда AST · строки 125–127

```
124 Захват лямбды — []
126 Вызывает UAnimGraphNode_AssetPlayerBase::SetupNewNode(InNewNode, bInIsTemplateNode, InAssetData)
```

<a id="sym-998225"></a>

## UAnimGraphNode_RotationOffsetBlendSpace::GetSignature

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpace.cpp, строка 130 · function

```
FBlueprintNodeSignature UAnimGraphNode_RotationOffsetBlendSpace::GetSignature() const
```

AST · строки 130–136

```
132 Объявляет — FBlueprintNodeSignature NodeSignature = Super::GetSignature();
133 Вызывает NodeSignature.AddSubObject(Node.GetBlendSpace())
135 Возвращает NodeSignature
```

<a id="sym-998226"></a>

## UAnimGraphNode_RotationOffsetBlendSpace::SetAnimationAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpace.cpp, строка 138 · function

```
void UAnimGraphNode_RotationOffsetBlendSpace::SetAnimationAsset(UAnimationAsset * Asset)
```

AST · строки 138–144

```
140 Если (UBlendSpace* BlendSpace = Cast<UBlendSpace>(Asset))
142   Вызывает Node.SetBlendSpace(BlendSpace)
```

<a id="sym-998227"></a>

## UAnimGraphNode_RotationOffsetBlendSpace::OnOverrideAssets

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpace.cpp, строка 146 · function

```
void UAnimGraphNode_RotationOffsetBlendSpace::OnOverrideAssets(IAnimBlueprintNodeOverrideAssetsContext & InContext) const
```

AST · строки 146–156

```
148 Если (InContext.GetAssets().Num() > 0)
150   Если (UBlendSpace* BlendSpace = Cast<UBlendSpace>(InContext.GetAssets()[0]))
152     Объявляет — FAnimNode_BlendSpacePlayer& AnimNode = InContext.GetAnimNode<FAnimNode_BlendSpacePlayer>();
153     Вызывает AnimNode.SetBlendSpace(BlendSpace)
```

<a id="sym-998228"></a>

## UAnimGraphNode_RotationOffsetBlendSpace::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpace.cpp, строка 158 · function

```
void UAnimGraphNode_RotationOffsetBlendSpace::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

AST · строки 158–187

```
160 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
162 Вызывает ValidateAnimNodeDuringCompilationHelper(ForSkeleton, MessageLog, Node.GetBlendSpace(), UBlendSpace::StaticClass(), FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RotationOffsetBlendSpace, BlendSpace)), GET_MEMBER_NAME_CHECKED(FAnimNode_RotationOffsetBlendSpace, BlendSpace))
164 Объявляет — UBlendSpace* BlendSpaceToCheck = Node.GetBlendSpace();
165 Объявляет — UEdGraphPin* BlendSpacePin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RotationOffsetBlendSpace, BlendSpace));
166 Если (BlendSpacePin != nullptr && BlendSpaceToCheck == nullptr)
168   Записывает в BlendSpaceToCheck значение Cast<UBlendSpace>(BlendSpacePin->DefaultObject)
171 Если (BlendSpaceToCheck)
173   Если (Cast<UAimOffsetBlendSpace>(BlendSpaceToCheck) == NULL && Cast<UAimOffsetBlendSpace1D>(BlendSpaceToCheck) == NULL)
176     Вызывает MessageLog.Error(TEXT("@@ references an invalid blend space (one that is not an aim offset)"), this)
180 Если (UAnimationSettings::Get()->bEnablePerformanceLog)
182   Если (Node.LODThreshold < 0)
184     Вызывает MessageLog.Warning(TEXT("@@ contains no LOD Threshold."), this)
```

<a id="sym-998229"></a>

## UAnimGraphNode_RotationOffsetBlendSpace::GetNodeContextMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpace.cpp, строка 189 · function

```
void UAnimGraphNode_RotationOffsetBlendSpace::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 189–201

```
191 Если (!Context->bIsDebugging)
195   Объявляет — FToolMenuSection& Section = Menu->AddSection("AnimGraphNodeBlendSpacePlayer", LOCTEXT("BlendSpaceHeading", "Blend Space"));
196   Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().OpenRelatedAsset)
197   Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().ConvertToAimOffsetLookAt)
198   Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().ConvertToAimOffsetGraph)
```

<a id="sym-998230"></a>

## UAnimGraphNode_RotationOffsetBlendSpace::GetAllAnimationSequencesReferred

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpace.cpp, строка 203 · function

```
void UAnimGraphNode_RotationOffsetBlendSpace::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationAssets) const
```

AST · строки 203–209

```
205 Если (Node.GetBlendSpace())
207   Вызывает HandleAnimReferenceCollection(Node.BlendSpace, AnimationAssets)
```

<a id="sym-998231"></a>

## UAnimGraphNode_RotationOffsetBlendSpace::ReplaceReferredAnimations

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpace.cpp, строка 211 · function

```
void UAnimGraphNode_RotationOffsetBlendSpace::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & AnimAssetReplacementMap)
```

Передаёт управление HandleAnimReferenceReplacement с аргументами Node.BlendSpace, AnimAssetReplacementMap. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает HandleAnimReferenceReplacement(Node.BlendSpace, AnimAssetReplacementMap)
```

<a id="sym-998232"></a>

## UAnimGraphNode_RotationOffsetBlendSpace::SupportsAssetClass

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpace.cpp, строка 218 · function

```
EAnimAssetHandlerType UAnimGraphNode_RotationOffsetBlendSpace::SupportsAssetClass(const UClass * AssetClass) const
```

AST · строки 218–228

```
220 Если (AssetClass->IsChildOf(UBlendSpace::StaticClass()) && IsAimOffsetBlendSpace(AssetClass))
222   Возвращает EAnimAssetHandlerType::PrimaryHandler
224 Иначе
226   Возвращает EAnimAssetHandlerType::NotSupported
```

<a id="sym-998233"></a>

## UAnimGraphNode_RotationOffsetBlendSpace::CustomizePinData

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpace.cpp, строка 230 · function

```
void UAnimGraphNode_RotationOffsetBlendSpace::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 230–258

```
232 Вызывает Super::CustomizePinData(Pin, SourcePropertyName, ArrayIndex)
234 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RotationOffsetBlendSpace, Alpha))
236   Записывает в Pin->bHidden значение (Node.AlphaInputType != EAnimAlphaInputType::Float)
238   Если (!Pin->bHidden)
240     Записывает в Pin->PinFriendlyName значение Node.AlphaScaleBias.GetFriendlyName(Node.AlphaScaleBiasClamp.GetFriendlyName(Pin->PinFriendlyName))
244 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RotationOffsetBlendSpace, bAlphaBoolEnabled))
246   Записывает в Pin->bHidden значение (Node.AlphaInputType != EAnimAlphaInputType::Bool)
249 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RotationOffsetBlendSpace, AlphaCurveName))
251   Записывает в Pin->bHidden значение (Node.AlphaInputType != EAnimAlphaInputType::Curve)
253   Если (!Pin->bHidden)
255     Записывает в Pin->PinFriendlyName значение Node.AlphaScaleBiasClamp.GetFriendlyName(Pin->PinFriendlyName)
```

<a id="sym-998234"></a>

## UAnimGraphNode_RotationOffsetBlendSpace::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpace.cpp, строка 260 · function

```
void UAnimGraphNode_RotationOffsetBlendSpace::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 260–322

```
262 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
265 Если ((PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RotationOffsetBlendSpace, AlphaScaleBias)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bMapRange)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputRange, Min)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputRange, Max)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, Scale)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, Bias)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bClampResult)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, ClampMin)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, ClampMax)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bInterpResult)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, InterpSpeedIncreasing)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, InterpSpeedDecreasing)))
278   Вызывает ReconstructNode()
281 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RotationOffsetBlendSpace, AlphaInputType))
283   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeAlphaInputType", "Change Alpha Input Type"));
284   Вызывает Modify()
287   Цикл — for (int32 PinIndex = 0; PinIndex < Pins.Num(); ++PinIndex)
289     Объявляет — UEdGraphPin* Pin = Pins[PinIndex];
290     Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RotationOffsetBlendSpace, Alpha))
292       Если (Node.AlphaInputType != EAnimAlphaInputType::Float)
294         Вызывает Pin->BreakAllPinLinks()
295         Вызывает RemoveBindings(Pin->PinName)
298     Иначе
298       Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RotationOffsetBlendSpace, bAlphaBoolEnabled))
300         Если (Node.AlphaInputType != EAnimAlphaInputType::Bool)
302           Вызывает Pin->BreakAllPinLinks()
303           Вызывает RemoveBindings(Pin->PinName)
306       Иначе
306         Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RotationOffsetBlendSpace, AlphaCurveName))
308           Если (Node.AlphaInputType != EAnimAlphaInputType::Curve)
310             Вызывает Pin->BreakAllPinLinks()
311             Вызывает RemoveBindings(Pin->PinName)
316   Вызывает ReconstructNode()
318   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
321 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-998235"></a>

## UAnimGraphNode_RotationOffsetBlendSpace::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpace.cpp, строка 324 · function

```
void UAnimGraphNode_RotationOffsetBlendSpace::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 324–352

```
326 Вызывает Super::CustomizeDetails(DetailBuilder)
328 Объявляет — TSharedRef<IPropertyHandle> NodeHandle = DetailBuilder.GetProperty(FName(TEXT("Node")), GetClass());
330 Если (Node.AlphaInputType != EAnimAlphaInputType::Bool)
332   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_RotationOffsetBlendSpace, bAlphaBoolEnabled)))
333   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_RotationOffsetBlendSpace, AlphaBoolBlend)))
336 Если (Node.AlphaInputType != EAnimAlphaInputType::Float)
338   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_RotationOffsetBlendSpace, Alpha)))
339   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_RotationOffsetBlendSpace, AlphaScaleBias)))
342 Если (Node.AlphaInputType != EAnimAlphaInputType::Curve)
344   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_RotationOffsetBlendSpace, AlphaCurveName)))
347 Если ((Node.AlphaInputType != EAnimAlphaInputType::Float) && (Node.AlphaInputType != EAnimAlphaInputType::Curve))
350   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_RotationOffsetBlendSpace, AlphaScaleBiasClamp)))
```

<a id="sym-998236"></a>

## UAnimGraphNode_RotationOffsetBlendSpace::GetAnimationAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpace.cpp, строка 354 · function

```
UAnimationAsset * UAnimGraphNode_RotationOffsetBlendSpace::GetAnimationAsset() const
```

AST · строки 354–364

```
356 Объявляет — UBlendSpace* BlendSpace = Node.GetBlendSpace();
357 Объявляет — UEdGraphPin* BlendSpacePin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_RotationOffsetBlendSpace, BlendSpace));
358 Если (BlendSpacePin != nullptr && BlendSpace == nullptr)
360   Записывает в BlendSpace значение Cast<UBlendSpace>(BlendSpacePin->DefaultObject)
363 Возвращает BlendSpace
```

<a id="sym-998237"></a>

## UAnimGraphNode_RotationOffsetBlendSpaceGraph::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpaceGraph.cpp, строка 17 · function

```
FText UAnimGraphNode_RotationOffsetBlendSpaceGraph::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 17–59

```
19 Если (BlendSpaceGraph || BlendSpace)
21   Объявляет — const FText BlendSpaceName = FText::FromString(BlendSpaceGraph ? GetBlendSpaceGraphName() : GetBlendSpaceName());
23   Если (TitleType == ENodeTitleType::EditableTitle)
25     Возвращает BlendSpaceName
27   Иначе
27     Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
29       Объявляет — FFormatNamedArguments Args;
30       Вызывает Args.Add(TEXT("BlendSpaceName"), BlendSpaceName)
31       Возвращает FText::Format(LOCTEXT("AimOffsetListTitle", "AimOffset '{BlendSpaceName}'"), Args)
33     Иначе
35       Объявляет — FFormatNamedArguments TitleArgs;
36       Вызывает TitleArgs.Add(TEXT("BlendSpaceName"), BlendSpaceName)
37       Объявляет — FText Title = FText::Format(LOCTEXT("AimOffsetFullTitle", "{BlendSpaceName}\nAimOffset"), TitleArgs);
39       Если ((TitleType == ENodeTitleType::FullTitle) && (Node.GetGroupName() != NAME_None))
41         Объявляет — FFormatNamedArguments Args;
42         Вызывает Args.Add(TEXT("Title"), Title)
43         Вызывает Args.Add(TEXT("SyncGroupName"), FText::FromName(Node.GetGroupName()))
44         Записывает в Title значение FText::Format(LOCTEXT("AimOffsetNodeGroupSubtitle", "{Title}\nSync group {SyncGroupName}"), Args)
47       Возвращает Title
50 Иначе
50   Если (BlendSpaceClass.Get())
52     Возвращает BlendSpaceClass.Get()->GetDisplayNameText()
54   Иначе
57     Возвращает FText::GetEmpty()
```

<a id="sym-998238"></a>

## UAnimGraphNode_RotationOffsetBlendSpaceGraph::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpaceGraph.cpp, строка 61 · function

```
void UAnimGraphNode_RotationOffsetBlendSpaceGraph::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

AST · строки 61–108

```
63 Вызывает UAnimGraphNode_AssetPlayerBase::GetMenuActionsHelper( InActionRegistrar, GetClass(), { UAimOffsetBlendSpace::StaticClass(), UAimOffsetBlendSpace1D::StaticClass() }, { }, [](const FAssetData& InAssetData, UClass* InClass) { if(InAssetData.IsValid()) { return FText::Format(LOCTEXT("MenuDescFormat", "AimOffset '{0}'"), FText::FromName(InAssetData.AssetName)); } else if(InClass != nullptr) { return InClass->GetDisplayNameText(); } else { return LOCTEXT("MenuDesc", "AimOffset"); } }, [](const FAssetData& InAssetData, UClass* InClass) { if(InAssetData.IsValid()) { return FText::Format(LOCTEXT("MenuDescTooltipFormat", "AimOffset\n'{0}'"), FText::FromString(InAssetData.GetObjectPathString())); } else if(InClass != nullptr) { return InClass->GetDisplayNameText(); } else { return LOCTEXT("MenuDescTooltip", "AimOffset"); } }, [](UEdGraphNode* InNewNode, bool bInIsTemplateNode, const FAssetData InAssetData) { UAnimGraphNode_RotationOffsetBlendSpaceGraph* GraphNode = CastChecked<UAnimGraphNode_RotationOffsetBlendSpaceGraph>(InNewNode); GraphNode->SetupFromAsset(InAssetData, bInIsTemplateNode); }, [](UEdGraphNode* InNewNode, bool bInIsTemplateNode, TSubclassOf<UObject> InClass) { UAnimGraphNode_RotationOffsetBlendSpaceGraph* GraphNode = CastChecked<UAnimGraphNode_RotationOffsetBlendSpaceGraph>(InNewNode); GraphNode->SetupFromClass(TSubclassOf<UBlendSpace>(InClass.Get()), bInIsTemplateNode); })
```

<a id="sym-998239"></a>

## UAnimGraphNode_RotationOffsetBlendSpaceGraph::GetMenuActions::__anon4c2fb2d20102

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpaceGraph.cpp, строка 69 · function

```
UAnimGraphNode_RotationOffsetBlendSpaceGraph::GetMenuActions::__anon4c2fb2d20102(const FAssetData& InAssetData, UClass* InClass)
```

Лямбда AST · строки 69–82

```
68 Захват лямбды — []
70 Если (InAssetData.IsValid())
72   Возвращает FText::Format(LOCTEXT("MenuDescFormat", "AimOffset '{0}'"), FText::FromName(InAssetData.AssetName))
74 Иначе
74   Если (InClass != nullptr)
76     Возвращает InClass->GetDisplayNameText()
78   Иначе
80     Возвращает LOCTEXT("MenuDesc", "AimOffset")
```

<a id="sym-998240"></a>

## UAnimGraphNode_RotationOffsetBlendSpaceGraph::GetMenuActions::__anon4c2fb2d20202

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpaceGraph.cpp, строка 84 · function

```
UAnimGraphNode_RotationOffsetBlendSpaceGraph::GetMenuActions::__anon4c2fb2d20202(const FAssetData& InAssetData, UClass* InClass)
```

Лямбда AST · строки 84–97

```
83 Захват лямбды — []
85 Если (InAssetData.IsValid())
87   Возвращает FText::Format(LOCTEXT("MenuDescTooltipFormat", "AimOffset\n'{0}'"), FText::FromString(InAssetData.GetObjectPathString()))
89 Иначе
89   Если (InClass != nullptr)
91     Возвращает InClass->GetDisplayNameText()
93   Иначе
95     Возвращает LOCTEXT("MenuDescTooltip", "AimOffset")
```

<a id="sym-998241"></a>

## UAnimGraphNode_RotationOffsetBlendSpaceGraph::GetMenuActions::__anon4c2fb2d20302

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpaceGraph.cpp, строка 99 · function

```
UAnimGraphNode_RotationOffsetBlendSpaceGraph::GetMenuActions::__anon4c2fb2d20302(UEdGraphNode* InNewNode, bool bInIsTemplateNode, const FAssetData InAssetData)
```

Лямбда AST · строки 99–102

```
98 Захват лямбды — []
100 Объявляет — UAnimGraphNode_RotationOffsetBlendSpaceGraph* GraphNode = CastChecked<UAnimGraphNode_RotationOffsetBlendSpaceGraph>(InNewNode);
101 Вызывает GraphNode->SetupFromAsset(InAssetData, bInIsTemplateNode)
```

<a id="sym-998242"></a>

## UAnimGraphNode_RotationOffsetBlendSpaceGraph::GetMenuActions::__anon4c2fb2d20402

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpaceGraph.cpp, строка 104 · function

```
UAnimGraphNode_RotationOffsetBlendSpaceGraph::GetMenuActions::__anon4c2fb2d20402(UEdGraphNode* InNewNode, bool bInIsTemplateNode, TSubclassOf<UObject> InClass)
```

Лямбда AST · строки 104–107

```
103 Захват лямбды — []
105 Объявляет — UAnimGraphNode_RotationOffsetBlendSpaceGraph* GraphNode = CastChecked<UAnimGraphNode_RotationOffsetBlendSpaceGraph>(InNewNode);
106 Вызывает GraphNode->SetupFromClass(TSubclassOf<UBlendSpace>(InClass.Get()), bInIsTemplateNode)
```

<a id="sym-998243"></a>

## UAnimGraphNode_RotationOffsetBlendSpaceGraph::BakeDataDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpaceGraph.cpp, строка 110 · function

```
void UAnimGraphNode_RotationOffsetBlendSpaceGraph::BakeDataDuringCompilation(FCompilerResultsLog & MessageLog)
```

AST · строки 110–114

```
112 Объявляет — UAnimBlueprint* AnimBlueprint = GetAnimBlueprint();
113 Вызывает AnimBlueprint->FindOrAddGroup(Node.GetGroupName())
```

<a id="sym-998244"></a>

## UAnimGraphNode_RotationOffsetBlendSpaceGraph::CustomizePinData

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpaceGraph.cpp, строка 116 · function

```
void UAnimGraphNode_RotationOffsetBlendSpaceGraph::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 116–121

```
118 Вызывает Super::CustomizePinData(Pin, SourcePropertyName, ArrayIndex)
120 Вызывает FAnimGraphNodeAlphaOptions::HandleCustomizePinData(Node, Pin)
```

<a id="sym-998245"></a>

## UAnimGraphNode_RotationOffsetBlendSpaceGraph::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpaceGraph.cpp, строка 123 · function

```
void UAnimGraphNode_RotationOffsetBlendSpaceGraph::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 123–128

```
125 Вызывает FAnimGraphNodeAlphaOptions::HandlePostEditChangeProperty(Node, this, PropertyChangedEvent)
127 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-998246"></a>

## UAnimGraphNode_RotationOffsetBlendSpaceGraph::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_RotationOffsetBlendSpaceGraph.cpp, строка 130 · function

```
void UAnimGraphNode_RotationOffsetBlendSpaceGraph::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 130–137

```
132 Вызывает Super::CustomizeDetails(InDetailBuilder)
134 Объявляет — TSharedRef<IPropertyHandle> NodeHandle = InDetailBuilder.GetProperty(TEXT("Node"), GetClass());
136 Вызывает FAnimGraphNodeAlphaOptions::HandleCustomizeDetails(Node, NodeHandle, InDetailBuilder)
```

<a id="sym-998247"></a>

## FCachedPoseNameValidator::FCachedPoseNameValidator

Source/Editor/AnimGraph/Private/AnimGraphNode_SaveCachedPose.cpp, строка 18 · function

```
FCachedPoseNameValidator::FCachedPoseNameValidator(const UBlueprint * InBlueprint,const UAnimGraphNode_SaveCachedPose * CurrentNode,const FString & InExistingName)
```

AST · строки 18–31

```
19 Инициализирует — : FStringSetNameValidator(InExistingName)
21 Объявляет — TArray<const UAnimGraphNode_SaveCachedPose*> Nodes;
22 Вызывает FBlueprintEditorUtils::GetAllNodesOfClass<const UAnimGraphNode_SaveCachedPose>(InBlueprint, Nodes)
24 Перебор — for (const UAnimGraphNode_SaveCachedPose* Node : Nodes)
26   Если (Node != CurrentNode)
28     Вызывает Names.Add(Node->CacheName)
```

<a id="sym-998248"></a>

## UAnimGraphNode_SaveCachedPose::UAnimGraphNode_SaveCachedPose

Source/Editor/AnimGraph/Private/AnimGraphNode_SaveCachedPose.cpp, строка 39 · function

```
UAnimGraphNode_SaveCachedPose::UAnimGraphNode_SaveCachedPose(const FObjectInitializer & ObjectInitializer)
```

AST · строки 39–43

```
40 Инициализирует — : Super(ObjectInitializer)
42 Записывает в bCanRenameNode значение true
```

<a id="sym-998249"></a>

## UAnimGraphNode_SaveCachedPose::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_SaveCachedPose.cpp, строка 45 · function

```
FText UAnimGraphNode_SaveCachedPose::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "SaveCachedPose_Tooltip", "Denotes an animation tree that can be referenced elsewhere in the blueprint, which will be evaluated at most once per frame and then cached.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает LOCTEXT("SaveCachedPose_Tooltip", "Denotes an animation tree that can be referenced elsewhere in the blueprint, which will be evaluated at most once per frame and then cached.")
```

<a id="sym-998250"></a>

## UAnimGraphNode_SaveCachedPose::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_SaveCachedPose.cpp, строка 50 · function

```
FText UAnimGraphNode_SaveCachedPose::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 50–67

```
52 Если (TitleType == ENodeTitleType::EditableTitle)
54   Возвращает FText::FromString(CacheName)
56 Иначе
56   Если ((TitleType == ENodeTitleType::MenuTitle) && CacheName.IsEmpty())
58     Возвращает LOCTEXT("NewSaveCachedPose", "New Save cached pose...")
60   Иначе
60     Если (CachedNodeTitle.IsOutOfDate(this))
62       Объявляет — FFormatNamedArguments Args;
63       Вызывает Args.Add(TEXT("NodeTitle"), FText::FromString(CacheName))
64       Вызывает CachedNodeTitle.SetCachedText(FText::Format(LOCTEXT("AnimGraphNode_SaveCachedPose_Title", "Save cached pose '{NodeTitle}'"), Args), this)
66 Возвращает CachedNodeTitle
```

<a id="sym-998251"></a>

## UAnimGraphNode_SaveCachedPose::GetNodeCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_SaveCachedPose.cpp, строка 69 · function

```
FString UAnimGraphNode_SaveCachedPose::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Animation|Cached Poses". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает TEXT("Animation|Cached Poses")
```

<a id="sym-998252"></a>

## UAnimGraphNode_SaveCachedPose::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_SaveCachedPose.cpp, строка 74 · function

```
void UAnimGraphNode_SaveCachedPose::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 74–103

```
76 Объявляет — auto PostSpawnSetupLambda = [](UEdGraphNode* NewNode, bool bIsTemplateNode) { UAnimGraphNode_SaveCachedPose* CachedPoseNode = CastChecked<UAnimGraphNode_SaveCachedPose>(NewNode); // we use an empty CacheName in GetNodeTitle() to relay the proper menu title if (!bIsTemplateNode) { // @TODO: is the idea that this name is unique? what if Rand() hit twice? why not MakeUniqueObjectName()? CachedPoseNode->CacheName = TEXT("SavedPose") + FString::FromInt(FMath::Rand()); } };
91 Объявляет — UClass* ActionKey = GetClass();
96 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
98   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
99   Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(PostSpawnSetupLambda)
101   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-998253"></a>

## UAnimGraphNode_SaveCachedPose::GetMenuActions::__anon30b44b160102

Source/Editor/AnimGraph/Private/AnimGraphNode_SaveCachedPose.cpp, строка 77 · function

```
UAnimGraphNode_SaveCachedPose::GetMenuActions::__anon30b44b160102(UEdGraphNode* NewNode, bool bIsTemplateNode)
```

Лямбда AST · строки 77–85

```
76 Захват лямбды — []
78 Объявляет — UAnimGraphNode_SaveCachedPose* CachedPoseNode = CastChecked<UAnimGraphNode_SaveCachedPose>(NewNode);
80 Если (!bIsTemplateNode)
83   Записывает в CachedPoseNode->CacheName значение TEXT("SavedPose") + FString::FromInt(FMath::Rand())
```

<a id="sym-998254"></a>

## UAnimGraphNode_SaveCachedPose::IsCompatibleWithGraph

Source/Editor/AnimGraph/Private/AnimGraphNode_SaveCachedPose.cpp, строка 105 · function

```
bool UAnimGraphNode_SaveCachedPose::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

AST · строки 105–112

```
110 Объявляет — bool const bIsNotStateMachine = TargetGraph->GetOuter()->IsA(UAnimBlueprint::StaticClass());
111 Возвращает bIsNotStateMachine && Super::IsCompatibleWithGraph(TargetGraph)
```

<a id="sym-998255"></a>

## UAnimGraphNode_SaveCachedPose::OnRenameNode

Source/Editor/AnimGraph/Private/AnimGraphNode_SaveCachedPose.cpp, строка 114 · function

```
void UAnimGraphNode_SaveCachedPose::OnRenameNode(const FString & NewName)
```

AST · строки 114–118

```
116 Записывает в CacheName значение NewName
117 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-998256"></a>

## UAnimGraphNode_SaveCachedPose::MakeNameValidator

Source/Editor/AnimGraph/Private/AnimGraphNode_SaveCachedPose.cpp, строка 120 · function

```
TSharedPtr<class INameValidatorInterface> UAnimGraphNode_SaveCachedPose::MakeNameValidator() const
```

AST · строки 120–123

```
122 Возвращает MakeShared<FCachedPoseNameValidator>(GetBlueprint(), this, CacheName)
```

<a id="sym-998257"></a>

## UAnimGraphNode_SaveCachedPose::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_SaveCachedPose.cpp, строка 125 · function

```
void UAnimGraphNode_SaveCachedPose::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 125–138

```
127 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
129 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimGraphNode_SaveCachedPose, CacheName))
131   Если (MakeUniqueCacheName())
133     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
137 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-998258"></a>

## UAnimGraphNode_SaveCachedPose::PostPasteNode

Source/Editor/AnimGraph/Private/AnimGraphNode_SaveCachedPose.cpp, строка 140 · function

```
void UAnimGraphNode_SaveCachedPose::PostPasteNode()
```

AST · строки 140–147

```
142 Вызывает Super::PostPasteNode()
143 Если (MakeUniqueCacheName())
145   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-998259"></a>

## UAnimGraphNode_SaveCachedPose::GetRequiredExtensions

Source/Editor/AnimGraph/Private/AnimGraphNode_SaveCachedPose.cpp, строка 149 · function

```
void UAnimGraphNode_SaveCachedPose::GetRequiredExtensions(TArray<TSubclassOf<UAnimBlueprintExtension>> & OutExtensions) const
```

AST · строки 149–152

```
151 Вызывает OutExtensions.Add(UAnimBlueprintExtension_CachedPose::StaticClass())
```

<a id="sym-998260"></a>

## UAnimGraphNode_SaveCachedPose::MakeUniqueCacheName

Source/Editor/AnimGraph/Private/AnimGraphNode_SaveCachedPose.cpp, строка 154 · function

```
bool UAnimGraphNode_SaveCachedPose::MakeUniqueCacheName()
```

AST · строки 154–171

```
156 Объявляет — bool bHasChanged = false;
158 Если (CacheName.IsEmpty())
160   Записывает в CacheName значение TEXT("CachedPose")
161   Записывает в bHasChanged значение true
164 Объявляет — FCachedPoseNameValidator Validator(GetBlueprint(), this, "");
165 Если (Validator.IsValid(CacheName,true) != EValidatorResult::Ok)
167   Вызывает Validator.FindValidString(CacheName)
168   Записывает в bHasChanged значение true
170 Возвращает bHasChanged
```

<a id="sym-998261"></a>

## UAnimGraphNode_ScaleChainLength::UAnimGraphNode_ScaleChainLength

Source/Editor/AnimGraph/Private/AnimGraphNode_ScaleChainLength.cpp, строка 13 · function

```
UAnimGraphNode_ScaleChainLength::UAnimGraphNode_ScaleChainLength(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-998262"></a>

## UAnimGraphNode_ScaleChainLength::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_ScaleChainLength.cpp, строка 18 · function

```
FLinearColor UAnimGraphNode_ScaleChainLength::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.7f, 0.7f, 0.7f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FLinearColor(0.7f, 0.7f, 0.7f)
```

<a id="sym-998263"></a>

## UAnimGraphNode_ScaleChainLength::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_ScaleChainLength.cpp, строка 23 · function

```
FText UAnimGraphNode_ScaleChainLength::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_ScaleChainLength_Tooltip", "Scales a bone chain based on distance from StartBone to TargetLocation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("AnimGraphNode_ScaleChainLength_Tooltip", "Scales a bone chain based on distance from StartBone to TargetLocation")
```

<a id="sym-998264"></a>

## UAnimGraphNode_ScaleChainLength::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_ScaleChainLength.cpp, строка 28 · function

```
FText UAnimGraphNode_ScaleChainLength::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_ScaleChainLength", "Scale Chain Length". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("AnimGraphNode_ScaleChainLength", "Scale Chain Length")
```

<a id="sym-998265"></a>

## UAnimGraphNode_ScaleChainLength::GetNodeCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_ScaleChainLength.cpp, строка 33 · function

```
FString UAnimGraphNode_ScaleChainLength::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Animation|Misc.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает TEXT("Animation|Misc.")
```

<a id="sym-998266"></a>

## UAnimGraphNode_SequenceEvaluator::UAnimGraphNode_SequenceEvaluator

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 28 · function

```
UAnimGraphNode_SequenceEvaluator::UAnimGraphNode_SequenceEvaluator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 28–31

```
29 Инициализирует — : Super(ObjectInitializer)
30 Пустое тело функции.
```

<a id="sym-998267"></a>

## UAnimGraphNode_SequenceEvaluator::PreloadRequiredAssets

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 33 · function

```
void UAnimGraphNode_SequenceEvaluator::PreloadRequiredAssets()
```

AST · строки 33–38

```
35 Вызывает PreloadRequiredAssetsHelper(Node.GetSequence(), FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SequenceEvaluator, Sequence)))
37 Вызывает Super::PreloadRequiredAssets()
```

<a id="sym-998268"></a>

## UAnimGraphNode_SequenceEvaluator::BakeDataDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 40 · function

```
void UAnimGraphNode_SequenceEvaluator::BakeDataDuringCompilation(class FCompilerResultsLog & MessageLog)
```

AST · строки 40–44

```
42 Объявляет — UAnimBlueprint* AnimBlueprint = GetAnimBlueprint();
43 Вызывает AnimBlueprint->FindOrAddGroup(Node.GetGroupName())
```

<a id="sym-998269"></a>

## UAnimGraphNode_SequenceEvaluator::GetAllAnimationSequencesReferred

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 46 · function

```
void UAnimGraphNode_SequenceEvaluator::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationAssets) const
```

AST · строки 46–52

```
48 Если (Node.GetSequence())
50   Вызывает HandleAnimReferenceCollection(Node.Sequence, AnimationAssets)
```

<a id="sym-998270"></a>

## UAnimGraphNode_SequenceEvaluator::ReplaceReferredAnimations

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 54 · function

```
void UAnimGraphNode_SequenceEvaluator::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & AnimAssetReplacementMap)
```

Передаёт управление HandleAnimReferenceReplacement с аргументами Node.Sequence, AnimAssetReplacementMap. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает HandleAnimReferenceReplacement(Node.Sequence, AnimAssetReplacementMap)
```

<a id="sym-998271"></a>

## UAnimGraphNode_SequenceEvaluator::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 59 · function

```
FText UAnimGraphNode_SequenceEvaluator::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "MenuCategory", "Animation|Sequences". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает LOCTEXT("MenuCategory", "Animation|Sequences")
```

<a id="sym-998272"></a>

## UAnimGraphNode_SequenceEvaluator::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 64 · function

```
FText UAnimGraphNode_SequenceEvaluator::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 64–68

```
66 Объявляет — UEdGraphPin* SequencePin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SequenceEvaluator, Sequence));
67 Возвращает GetNodeTitleHelper(TitleType, SequencePin, Node.ShouldUseExplicitFrame() ? LOCTEXT("PlayerDescByFrame", "Sequence Evaluator (by frame)") : LOCTEXT("PlayerDescByTime", "Sequence Evaluator (by time)"))
```

<a id="sym-998273"></a>

## UAnimGraphNode_SequenceEvaluator::GetIconAndTint

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 70 · function

```
FSlateIcon UAnimGraphNode_SequenceEvaluator::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 70–73

```
72 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimSequence")
```

<a id="sym-998274"></a>

## UAnimGraphNode_SequenceEvaluator::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 75 · function

```
void UAnimGraphNode_SequenceEvaluator::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

AST · строки 75–124

```
77 Вызывает GetMenuActionsHelper( InActionRegistrar, GetClass(), { UAnimSequence::StaticClass() }, { }, [](const FAssetData& InAssetData, UClass* InClass) { if(InAssetData.IsValid()) { const FString TagValue = InAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UAnimSequence, AdditiveAnimType)); if(const bool bKnownToBeAdditive = (!TagValue.IsEmpty() && !TagValue.Equals(TEXT("AAT_None")))) { return FText::Format(LOCTEXT("MenuDescFormatAdditive", "Evaluate '{0}' (additive)"), FText::FromName(InAssetData.AssetName)); } else { return FText::Format(LOCTEXT("MenuDescFormat", "Evaluate '{0}'"), FText::FromName(InAssetData.AssetName)); } } else { return LOCTEXT("MenuDesc", "Sequence Evaluator"); } }, [](const FAssetData& InAssetData, UClass* InClass) { if(InAssetData.IsValid()) { const FString TagValue = InAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UAnimSequence, AdditiveAnimType)); if(const bool bKnownToBeAdditive = (!TagValue.IsEmpty() && !TagValue.Equals(TEXT("AAT_None")))) { return FText::Format(LOCTEXT("MenuDescTooltipFormat_EvaluateAdditive", "Evaluate (additive)\n'{0}'"), FText::FromString(InAssetData.GetObjectPathString())); } else { return FText::Format(LOCTEXT("MenuDescTooltipFormat_Evaluate", "Evaluate\n'{0}'"), FText::FromString(InAssetData.GetObjectPathString())); } } else { return LOCTEXT("MenuDescTooltip", "Sequence Evaluator"); } }, [](UEdGraphNode* InNewNode, bool bInIsTemplateNode, const FAssetData InAssetData) { UAnimGraphNode_AssetPlayerBase::SetupNewNode(InNewNode, bInIsTemplateNode, InAssetData); })
```

<a id="sym-998275"></a>

## UAnimGraphNode_SequenceEvaluator::GetMenuActions::__anoncd9f18c40102

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 83 · function

```
UAnimGraphNode_SequenceEvaluator::GetMenuActions::__anoncd9f18c40102(const FAssetData& InAssetData, UClass* InClass)
```

Лямбда AST · строки 83–100

```
82 Захват лямбды — []
84 Если (InAssetData.IsValid())
86   Объявляет — const FString TagValue = InAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UAnimSequence, AdditiveAnimType));
87   Если (const bool bKnownToBeAdditive = (!TagValue.IsEmpty() && !TagValue.Equals(TEXT("AAT_None"))))
89     Возвращает FText::Format(LOCTEXT("MenuDescFormatAdditive", "Evaluate '{0}' (additive)"), FText::FromName(InAssetData.AssetName))
91   Иначе
93     Возвращает FText::Format(LOCTEXT("MenuDescFormat", "Evaluate '{0}'"), FText::FromName(InAssetData.AssetName))
96 Иначе
98   Возвращает LOCTEXT("MenuDesc", "Sequence Evaluator")
```

<a id="sym-998276"></a>

## UAnimGraphNode_SequenceEvaluator::GetMenuActions::__anoncd9f18c40202

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 102 · function

```
UAnimGraphNode_SequenceEvaluator::GetMenuActions::__anoncd9f18c40202(const FAssetData& InAssetData, UClass* InClass)
```

Лямбда AST · строки 102–119

```
101 Захват лямбды — []
103 Если (InAssetData.IsValid())
105   Объявляет — const FString TagValue = InAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UAnimSequence, AdditiveAnimType));
106   Если (const bool bKnownToBeAdditive = (!TagValue.IsEmpty() && !TagValue.Equals(TEXT("AAT_None"))))
108     Возвращает FText::Format(LOCTEXT("MenuDescTooltipFormat_EvaluateAdditive", "Evaluate (additive)\n'{0}'"), FText::FromString(InAssetData.GetObjectPathString()))
110   Иначе
112     Возвращает FText::Format(LOCTEXT("MenuDescTooltipFormat_Evaluate", "Evaluate\n'{0}'"), FText::FromString(InAssetData.GetObjectPathString()))
115 Иначе
117   Возвращает LOCTEXT("MenuDescTooltip", "Sequence Evaluator")
```

<a id="sym-998277"></a>

## UAnimGraphNode_SequenceEvaluator::GetMenuActions::__anoncd9f18c40302

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 121 · function

```
UAnimGraphNode_SequenceEvaluator::GetMenuActions::__anoncd9f18c40302(UEdGraphNode* InNewNode, bool bInIsTemplateNode, const FAssetData InAssetData)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — []
122 Вызывает UAnimGraphNode_AssetPlayerBase::SetupNewNode(InNewNode, bInIsTemplateNode, InAssetData)
```

<a id="sym-998278"></a>

## UAnimGraphNode_SequenceEvaluator::SetAnimationAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 126 · function

```
void UAnimGraphNode_SequenceEvaluator::SetAnimationAsset(UAnimationAsset * Asset)
```

AST · строки 126–132

```
128 Если (UAnimSequenceBase* Seq = Cast<UAnimSequence>(Asset))
130   Вызывает Node.SetSequence(Seq)
```

<a id="sym-998279"></a>

## UAnimGraphNode_SequenceEvaluator::CopySettingsFromAnimationAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 134 · function

```
void UAnimGraphNode_SequenceEvaluator::CopySettingsFromAnimationAsset(UAnimationAsset * Asset)
```

AST · строки 134–140

```
136 Если (UAnimSequenceBase* Seq = Cast<UAnimSequence>(Asset))
138   Вызывает Node.SetShouldLoop(Seq->bLoop)
```

<a id="sym-998280"></a>

## UAnimGraphNode_SequenceEvaluator::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 142 · function

```
void UAnimGraphNode_SequenceEvaluator::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 142–171

```
144 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
146 Если ( PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FAnimNode_SequenceEvaluator, bUseExplicitFrame))
148   Объявляет — UEdGraphPin** Pin = nullptr;
149   Если (Node.bUseExplicitFrame)
151     Записывает в Pin значение Pins.FindByPredicate([](const UEdGraphPin* InPin) { return InPin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SequenceEvaluator, ExplicitTime); })
156   Иначе
158     Записывает в Pin значение Pins.FindByPredicate([](const UEdGraphPin* InPin) { return InPin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SequenceEvaluator, ExplicitFrame); })
164   Если (Pin)
166     Вызывает Modify()
167     Вызывает (*Pin)->BreakAllPinLinks()
168     Вызывает RemoveBindings((*Pin)->PinName)
```

<a id="sym-998281"></a>

## UAnimGraphNode_SequenceEvaluator::PostEditChangeProperty::__anoncd9f18c40402

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 152 · function

```
UAnimGraphNode_SequenceEvaluator::PostEditChangeProperty::__anoncd9f18c40402(const UEdGraphPin* InPin)
```

Лямбда AST · строки 152–154

```
151 Захват лямбды — []
153 Возвращает InPin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SequenceEvaluator, ExplicitTime)
```

<a id="sym-998282"></a>

## UAnimGraphNode_SequenceEvaluator::PostEditChangeProperty::__anoncd9f18c40502

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 159 · function

```
UAnimGraphNode_SequenceEvaluator::PostEditChangeProperty::__anoncd9f18c40502(const UEdGraphPin* InPin)
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — []
160 Возвращает InPin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SequenceEvaluator, ExplicitFrame)
```

<a id="sym-998283"></a>

## UAnimGraphNode_SequenceEvaluator::OnOverrideAssets

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 173 · function

```
void UAnimGraphNode_SequenceEvaluator::OnOverrideAssets(IAnimBlueprintNodeOverrideAssetsContext & InContext) const
```

AST · строки 173–183

```
175 Если (InContext.GetAssets().Num() > 0)
177   Если (UAnimSequenceBase* Sequence = Cast<UAnimSequenceBase>(InContext.GetAssets()[0]))
179     Объявляет — FAnimNode_SequenceEvaluator& AnimNode = InContext.GetAnimNode<FAnimNode_SequenceEvaluator>();
180     Вызывает AnimNode.SetSequence(Sequence)
```

<a id="sym-998284"></a>

## UAnimGraphNode_SequenceEvaluator::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 185 · function

```
void UAnimGraphNode_SequenceEvaluator::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

AST · строки 185–190

```
187 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
189 Вызывает ValidateAnimNodeDuringCompilationHelper(ForSkeleton, MessageLog, Node.GetSequence(), UAnimSequenceBase::StaticClass(), FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SequenceEvaluator, Sequence)), GET_MEMBER_NAME_CHECKED(FAnimNode_SequenceEvaluator, Sequence))
```

<a id="sym-998285"></a>

## UAnimGraphNode_SequenceEvaluator::GetNodeContextMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 192 · function

```
void UAnimGraphNode_SequenceEvaluator::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 192–203

```
194 Если (!Context->bIsDebugging)
198   Объявляет — FToolMenuSection& Section = Menu->AddSection("AnimGraphNodeSequenceEvaluator", LOCTEXT("SequenceEvaluatorHeading", "Sequence Evaluator"));
199   Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().OpenRelatedAsset)
200   Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().ConvertToSeqPlayer)
```

<a id="sym-998286"></a>

## UAnimGraphNode_SequenceEvaluator::DoesSupportTimeForTransitionGetter

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 205 · function

```
bool UAnimGraphNode_SequenceEvaluator::DoesSupportTimeForTransitionGetter() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 205–208

```
207 Возвращает true
```

<a id="sym-998287"></a>

## UAnimGraphNode_SequenceEvaluator::GetAnimationAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 210 · function

```
UAnimationAsset * UAnimGraphNode_SequenceEvaluator::GetAnimationAsset() const
```

AST · строки 210–220

```
212 Объявляет — UAnimSequenceBase* Sequence = Node.GetSequence();
213 Объявляет — UEdGraphPin* SequencePin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SequenceEvaluator, Sequence));
214 Если (SequencePin != nullptr && Sequence == nullptr)
216   Записывает в Sequence значение Cast<UAnimSequenceBase>(SequencePin->DefaultObject)
219 Возвращает Sequence
```

<a id="sym-998288"></a>

## UAnimGraphNode_SequenceEvaluator::GetTimePropertyName

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 222 · function

```
const TCHAR * UAnimGraphNode_SequenceEvaluator::GetTimePropertyName() const
```

Возвращает результат TEXT с аргументами "ExplicitTime". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает TEXT("ExplicitTime")
```

<a id="sym-998289"></a>

## UAnimGraphNode_SequenceEvaluator::GetTimePropertyStruct

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 227 · function

```
UScriptStruct * UAnimGraphNode_SequenceEvaluator::GetTimePropertyStruct() const
```

Возвращает результат FAnimNode_SequenceEvaluator::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает FAnimNode_SequenceEvaluator::StaticStruct()
```

<a id="sym-998290"></a>

## UAnimGraphNode_SequenceEvaluator::SupportsAssetClass

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 232 · function

```
EAnimAssetHandlerType UAnimGraphNode_SequenceEvaluator::SupportsAssetClass(const UClass * AssetClass) const
```

AST · строки 232–242

```
234 Если (AssetClass->IsChildOf(UAnimSequence::StaticClass()) || AssetClass->IsChildOf(UAnimComposite::StaticClass()))
236   Возвращает EAnimAssetHandlerType::Supported
238 Иначе
240   Возвращает EAnimAssetHandlerType::NotSupported
```

<a id="sym-998291"></a>

## UAnimGraphNode_SequenceEvaluator::GetOutputLinkAttributes

Source/Editor/AnimGraph/Private/AnimGraphNode_SequenceEvaluator.cpp, строка 244 · function

```
void UAnimGraphNode_SequenceEvaluator::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

AST · строки 244–252

```
246 Вызывает Super::GetOutputLinkAttributes(OutAttributes)
248 Если (UE::Anim::IAnimRootMotionProvider::Get())
250   Вызывает OutAttributes.Add(UE::Anim::IAnimRootMotionProvider::AttributeName)
```

<a id="sym-998292"></a>

## UAnimGraphNode_SequencePlayer::UAnimGraphNode_SequencePlayer

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 31 · function

```
UAnimGraphNode_SequencePlayer::UAnimGraphNode_SequencePlayer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 31–34

```
32 Инициализирует — : Super(ObjectInitializer)
33 Пустое тело функции.
```

<a id="sym-998293"></a>

## UAnimGraphNode_SequencePlayer::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 36 · function

```
void UAnimGraphNode_SequencePlayer::Serialize(FArchive & Ar)
```

AST · строки 36–46

```
38 Вызывает Super::Serialize(Ar)
40 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
42 Если (Ar.IsLoading() && Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::AnimNodeConstantDataRefactorPhase0)
44   Вызывает Node.PlayRateScaleBiasClampConstants.CopyFromLegacy(Node.PlayRateScaleBiasClamp_DEPRECATED)
```

<a id="sym-998294"></a>

## UAnimGraphNode_SequencePlayer::PreloadRequiredAssets

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 48 · function

```
void UAnimGraphNode_SequencePlayer::PreloadRequiredAssets()
```

AST · строки 48–53

```
50 Вызывает PreloadRequiredAssetsHelper(Node.GetSequence(), FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SequencePlayer, Sequence)))
52 Вызывает Super::PreloadRequiredAssets()
```

<a id="sym-998295"></a>

## UAnimGraphNode_SequencePlayer::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 55 · function

```
FLinearColor UAnimGraphNode_SequencePlayer::GetNodeTitleColor() const
```

AST · строки 55–66

```
57 Объявляет — UAnimSequenceBase* Sequence = Node.GetSequence();
58 Если ((Sequence != NULL) && Sequence->IsValidAdditive())
60   Возвращает FLinearColor(0.10f, 0.60f, 0.12f)
62 Иначе
64   Возвращает FColor(200, 100, 100)
```

<a id="sym-998296"></a>

## UAnimGraphNode_SequencePlayer::GetIconAndTint

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 68 · function

```
FSlateIcon UAnimGraphNode_SequencePlayer::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 68–71

```
70 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.AnimSequence")
```

<a id="sym-998297"></a>

## UAnimGraphNode_SequencePlayer::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 73 · function

```
FText UAnimGraphNode_SequencePlayer::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 73–83

```
75 Объявляет — UEdGraphPin* SequencePin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SequencePlayer, Sequence));
76 Возвращает GetNodeTitleHelper(TitleType, SequencePin, LOCTEXT("PlayerDesc", "Sequence Player"), [](UAnimationAsset* InAsset) { UAnimSequenceBase* SequenceBase = CastChecked<UAnimSequenceBase>(InAsset); const bool bAdditive = SequenceBase->IsValidAdditive(); return bAdditive ? LOCTEXT("AdditivePostFix", "(additive)") : FText::GetEmpty(); })
```

<a id="sym-998298"></a>

## UAnimGraphNode_SequencePlayer::GetNodeTitle::__anonab3c1d7e0102

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 78 · function

```
UAnimGraphNode_SequencePlayer::GetNodeTitle::__anonab3c1d7e0102(UAnimationAsset* InAsset)
```

Лямбда AST · строки 78–82

```
77 Захват лямбды — []
79 Объявляет — UAnimSequenceBase* SequenceBase = CastChecked<UAnimSequenceBase>(InAsset);
80 Объявляет — const bool bAdditive = SequenceBase->IsValidAdditive();
81 Возвращает bAdditive ? LOCTEXT("AdditivePostFix", "(additive)") : FText::GetEmpty()
```

<a id="sym-998299"></a>

## UAnimGraphNode_SequencePlayer::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 85 · function

```
FText UAnimGraphNode_SequencePlayer::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "MenuCategory", "Animation|Sequences". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает LOCTEXT("MenuCategory", "Animation|Sequences")
```

<a id="sym-998300"></a>

## UAnimGraphNode_SequencePlayer::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 90 · function

```
void UAnimGraphNode_SequencePlayer::GetMenuActions(FBlueprintActionDatabaseRegistrar & InActionRegistrar) const
```

AST · строки 90–139

```
92 Вызывает GetMenuActionsHelper( InActionRegistrar, GetClass(), { UAnimSequence::StaticClass(), UAnimComposite::StaticClass() }, { }, [](const FAssetData& InAssetData, UClass* InClass) { if(InAssetData.IsValid()) { const FString TagValue = InAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UAnimSequence, AdditiveAnimType)); if(const bool bKnownToBeAdditive = (!TagValue.IsEmpty() && !TagValue.Equals(TEXT("AAT_None")))) { return FText::Format(LOCTEXT("MenuDescFormat_PlayAdditive", "Play '{0}' (additive)"), FText::FromName(InAssetData.AssetName)); } else { return FText::Format(LOCTEXT("MenuDescFormat_Play1", "Play '{0}'"), FText::FromName(InAssetData.AssetName)); } } else { return LOCTEXT("PlayerDesc", "Sequence Player"); } }, [](const FAssetData& InAssetData, UClass* InClass) { if(InAssetData.IsValid()) { const FString TagValue = InAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UAnimSequence, AdditiveAnimType)); if(const bool bKnownToBeAdditive = (!TagValue.IsEmpty() && !TagValue.Equals(TEXT("AAT_None")))) { return FText::Format(LOCTEXT("MenuDescTooltipFormat_PlayAdded", "Play (additive)\n'{0}'"), FText::FromString(InAssetData.GetObjectPathString())); } else { return FText::Format(LOCTEXT("MenuDescTooltipFormat_Play", "Play\n'{0}'"), FText::FromString(InAssetData.GetObjectPathString())); } } else { return LOCTEXT("PlayerDescTooltip", "Sequence Player"); } }, [](UEdGraphNode* InNewNode, bool bInIsTemplateNode, const FAssetData InAssetData) { UAnimGraphNode_AssetPlayerBase::SetupNewNode(InNewNode, bInIsTemplateNode, InAssetData); })
```

<a id="sym-998301"></a>

## UAnimGraphNode_SequencePlayer::GetMenuActions::__anonab3c1d7e0202

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 98 · function

```
UAnimGraphNode_SequencePlayer::GetMenuActions::__anonab3c1d7e0202(const FAssetData& InAssetData, UClass* InClass)
```

Лямбда AST · строки 98–115

```
97 Захват лямбды — []
99 Если (InAssetData.IsValid())
101   Объявляет — const FString TagValue = InAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UAnimSequence, AdditiveAnimType));
102   Если (const bool bKnownToBeAdditive = (!TagValue.IsEmpty() && !TagValue.Equals(TEXT("AAT_None"))))
104     Возвращает FText::Format(LOCTEXT("MenuDescFormat_PlayAdditive", "Play '{0}' (additive)"), FText::FromName(InAssetData.AssetName))
106   Иначе
108     Возвращает FText::Format(LOCTEXT("MenuDescFormat_Play1", "Play '{0}'"), FText::FromName(InAssetData.AssetName))
111 Иначе
113   Возвращает LOCTEXT("PlayerDesc", "Sequence Player")
```

<a id="sym-998302"></a>

## UAnimGraphNode_SequencePlayer::GetMenuActions::__anonab3c1d7e0302

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 117 · function

```
UAnimGraphNode_SequencePlayer::GetMenuActions::__anonab3c1d7e0302(const FAssetData& InAssetData, UClass* InClass)
```

Лямбда AST · строки 117–134

```
116 Захват лямбды — []
118 Если (InAssetData.IsValid())
120   Объявляет — const FString TagValue = InAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UAnimSequence, AdditiveAnimType));
121   Если (const bool bKnownToBeAdditive = (!TagValue.IsEmpty() && !TagValue.Equals(TEXT("AAT_None"))))
123     Возвращает FText::Format(LOCTEXT("MenuDescTooltipFormat_PlayAdded", "Play (additive)\n'{0}'"), FText::FromString(InAssetData.GetObjectPathString()))
125   Иначе
127     Возвращает FText::Format(LOCTEXT("MenuDescTooltipFormat_Play", "Play\n'{0}'"), FText::FromString(InAssetData.GetObjectPathString()))
130 Иначе
132   Возвращает LOCTEXT("PlayerDescTooltip", "Sequence Player")
```

<a id="sym-998303"></a>

## UAnimGraphNode_SequencePlayer::GetMenuActions::__anonab3c1d7e0402

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 136 · function

```
UAnimGraphNode_SequencePlayer::GetMenuActions::__anonab3c1d7e0402(UEdGraphNode* InNewNode, bool bInIsTemplateNode, const FAssetData InAssetData)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — []
137 Вызывает UAnimGraphNode_AssetPlayerBase::SetupNewNode(InNewNode, bInIsTemplateNode, InAssetData)
```

<a id="sym-998304"></a>

## UAnimGraphNode_SequencePlayer::SupportsAssetClass

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 141 · function

```
EAnimAssetHandlerType UAnimGraphNode_SequencePlayer::SupportsAssetClass(const UClass * AssetClass) const
```

AST · строки 141–151

```
143 Если (AssetClass->IsChildOf(UAnimSequence::StaticClass()) || AssetClass->IsChildOf(UAnimComposite::StaticClass()))
145   Возвращает EAnimAssetHandlerType::PrimaryHandler
147 Иначе
149   Возвращает EAnimAssetHandlerType::NotSupported
```

<a id="sym-998305"></a>

## UAnimGraphNode_SequencePlayer::GetOutputLinkAttributes

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 153 · function

```
void UAnimGraphNode_SequencePlayer::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

AST · строки 153–161

```
155 Вызывает Super::GetOutputLinkAttributes(OutAttributes)
157 Если (UE::Anim::IAnimRootMotionProvider::Get())
159   Вызывает OutAttributes.Add(UE::Anim::IAnimRootMotionProvider::AttributeName)
```

<a id="sym-998306"></a>

## UAnimGraphNode_SequencePlayer::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 163 · function

```
void UAnimGraphNode_SequencePlayer::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

AST · строки 163–168

```
165 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
167 Вызывает ValidateAnimNodeDuringCompilationHelper(ForSkeleton, MessageLog, Node.GetSequence(), UAnimSequenceBase::StaticClass(), FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SequencePlayer, Sequence)), GET_MEMBER_NAME_CHECKED(FAnimNode_SequencePlayer, Sequence))
```

<a id="sym-998307"></a>

## UAnimGraphNode_SequencePlayer::GetNodeContextMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 170 · function

```
void UAnimGraphNode_SequencePlayer::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 170–181

```
172 Если (!Context->bIsDebugging)
176   Объявляет — FToolMenuSection& Section = Menu->AddSection("AnimGraphNodeSequencePlayer", LOCTEXT("SequencePlayerHeading", "Sequence Player"));
177   Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().OpenRelatedAsset)
178   Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().ConvertToSeqEvaluator)
```

<a id="sym-998308"></a>

## UAnimGraphNode_SequencePlayer::SetAnimationAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 183 · function

```
void UAnimGraphNode_SequencePlayer::SetAnimationAsset(UAnimationAsset * Asset)
```

AST · строки 183–189

```
185 Если (UAnimSequenceBase* Seq = Cast<UAnimSequenceBase>(Asset))
187   Вызывает Node.SetSequence(Seq)
```

<a id="sym-998309"></a>

## UAnimGraphNode_SequencePlayer::CopySettingsFromAnimationAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 191 · function

```
void UAnimGraphNode_SequencePlayer::CopySettingsFromAnimationAsset(UAnimationAsset * Asset)
```

AST · строки 191–197

```
193 Если (UAnimSequenceBase* Seq = Cast<UAnimSequenceBase>(Asset))
195   Вызывает Node.SetLoopAnimation(Seq->bLoop)
```

<a id="sym-998310"></a>

## UAnimGraphNode_SequencePlayer::OnOverrideAssets

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 199 · function

```
void UAnimGraphNode_SequencePlayer::OnOverrideAssets(IAnimBlueprintNodeOverrideAssetsContext & InContext) const
```

AST · строки 199–209

```
201 Если (InContext.GetAssets().Num() > 0)
203   Если (UAnimSequenceBase* Sequence = Cast<UAnimSequenceBase>(InContext.GetAssets()[0]))
205     Объявляет — FAnimNode_SequencePlayer& AnimNode = InContext.GetAnimNode<FAnimNode_SequencePlayer>();
206     Вызывает AnimNode.SetSequence(Sequence)
```

<a id="sym-998311"></a>

## UAnimGraphNode_SequencePlayer::BakeDataDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 211 · function

```
void UAnimGraphNode_SequencePlayer::BakeDataDuringCompilation(class FCompilerResultsLog & MessageLog)
```

AST · строки 211–215

```
213 Объявляет — UAnimBlueprint* AnimBlueprint = GetAnimBlueprint();
214 Вызывает AnimBlueprint->FindOrAddGroup(Node.GetGroupName())
```

<a id="sym-998312"></a>

## UAnimGraphNode_SequencePlayer::GetAllAnimationSequencesReferred

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 217 · function

```
void UAnimGraphNode_SequencePlayer::GetAllAnimationSequencesReferred(TArray<UAnimationAsset * > & AnimationAssets) const
```

AST · строки 217–223

```
219 Если (Node.GetSequence())
221   Вызывает HandleAnimReferenceCollection(Node.Sequence, AnimationAssets)
```

<a id="sym-998313"></a>

## UAnimGraphNode_SequencePlayer::ReplaceReferredAnimations

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 225 · function

```
void UAnimGraphNode_SequencePlayer::ReplaceReferredAnimations(const TMap<UAnimationAsset *,UAnimationAsset * > & AnimAssetReplacementMap)
```

Передаёт управление HandleAnimReferenceReplacement с аргументами Node.Sequence, AnimAssetReplacementMap. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает HandleAnimReferenceReplacement(Node.Sequence, AnimAssetReplacementMap)
```

<a id="sym-998314"></a>

## UAnimGraphNode_SequencePlayer::DoesSupportTimeForTransitionGetter

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 230 · function

```
bool UAnimGraphNode_SequencePlayer::DoesSupportTimeForTransitionGetter() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 230–233

```
232 Возвращает true
```

<a id="sym-998315"></a>

## UAnimGraphNode_SequencePlayer::GetAnimationAsset

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 235 · function

```
UAnimationAsset * UAnimGraphNode_SequencePlayer::GetAnimationAsset() const
```

AST · строки 235–245

```
237 Объявляет — UAnimSequenceBase* Sequence = Node.GetSequence();
238 Объявляет — UEdGraphPin* SequencePin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SequencePlayer, Sequence));
239 Если (SequencePin != nullptr && Sequence == nullptr)
241   Записывает в Sequence значение Cast<UAnimSequenceBase>(SequencePin->DefaultObject)
244 Возвращает Sequence
```

<a id="sym-998316"></a>

## UAnimGraphNode_SequencePlayer::GetTimePropertyName

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 247 · function

```
const TCHAR * UAnimGraphNode_SequencePlayer::GetTimePropertyName() const
```

Возвращает результат TEXT с аргументами "InternalTimeAccumulator". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает TEXT("InternalTimeAccumulator")
```

<a id="sym-998317"></a>

## UAnimGraphNode_SequencePlayer::GetTimePropertyStruct

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 252 · function

```
UScriptStruct * UAnimGraphNode_SequencePlayer::GetTimePropertyStruct() const
```

Возвращает результат FAnimNode_SequencePlayer::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает FAnimNode_SequencePlayer::StaticStruct()
```

<a id="sym-998318"></a>

## UAnimGraphNode_SequencePlayer::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 257 · function

```
void UAnimGraphNode_SequencePlayer::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 257–265

```
259 Вызывает Super::CustomizeDetails(DetailBuilder)
261 Если (!UE::Anim::IPoseSearchProvider::IsAvailable())
263   Вызывает DetailBuilder.HideCategory(TEXT("PoseMatching"))
```

<a id="sym-998319"></a>

## UAnimGraphNode_SequencePlayer::CustomizePinData

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 267 · function

```
void UAnimGraphNode_SequencePlayer::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 267–297

```
269 Вызывает Super::CustomizePinData(Pin, SourcePropertyName, ArrayIndex)
271 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SequencePlayer, PlayRate))
273   Если (!Pin->bHidden)
276     Объявляет — UEdGraphPin* PlayRateBasisPin = FindPin(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SequencePlayer, PlayRateBasis));
277     Если (!PlayRateBasisPin || PlayRateBasisPin->bHidden)
279       Если (Node.GetPlayRateBasis() != 1.f)
281         Объявляет — FFormatNamedArguments Args;
282         Вызывает Args.Add(TEXT("PinFriendlyName"), Pin->PinFriendlyName)
283         Вызывает Args.Add(TEXT("PlayRateBasis"), FText::AsNumber(Node.GetPlayRateBasis()))
284         Записывает в Pin->PinFriendlyName значение FText::Format(LOCTEXT("FAnimNode_SequencePlayer_PlayRateBasis_Value", "({PinFriendlyName} / {PlayRateBasis})"), Args)
287     Иначе
289       Объявляет — FFormatNamedArguments Args;
290       Вызывает Args.Add(TEXT("PinFriendlyName"), Pin->PinFriendlyName)
291       Записывает в Pin->PinFriendlyName значение FText::Format(LOCTEXT("FAnimNode_SequencePlayer_PlayRateBasis_Name", "({PinFriendlyName} / PlayRateBasis)"), Args)
294     Записывает в Pin->PinFriendlyName значение Node.GetPlayRateScaleBiasClampConstants().GetFriendlyName(Pin->PinFriendlyName)
```

<a id="sym-998320"></a>

## UAnimGraphNode_SequencePlayer::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_SequencePlayer.cpp, строка 299 · function

```
void UAnimGraphNode_SequencePlayer::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 299–321

```
301 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
304 Если ((PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SequencePlayer, PlayRateBasis)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClampConstants, bMapRange)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputRange, Min)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputRange, Max)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClampConstants, Scale)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClampConstants, Bias)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClampConstants, bClampResult)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClampConstants, ClampMin)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClampConstants, ClampMax)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClampConstants, bInterpResult)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClampConstants, InterpSpeedIncreasing)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClampConstants, InterpSpeedDecreasing)))
317   Вызывает ReconstructNode()
320 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-998321"></a>

## UAnimGraphNode_SkeletalControlBase::UAnimGraphNode_SkeletalControlBase

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 23 · function

```
UAnimGraphNode_SkeletalControlBase::UAnimGraphNode_SkeletalControlBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–26

```
24 Инициализирует — : Super(ObjectInitializer)
25 Пустое тело функции.
```

<a id="sym-998322"></a>

## UAnimGraphNode_SkeletalControlBase::GetWidgetCoordinateSystem

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 28 · function

```
int32 UAnimGraphNode_SkeletalControlBase::GetWidgetCoordinateSystem(const USkeletalMeshComponent * SkelComp)
```

AST с фрагментами · строки 28–40

```
30 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (GetWidgetMode(SkelComp) == UE::Widget::WM_Scale)
33 Возвращает COORD_Local
35 Фрагмент с неоднозначным синтаксисом — else { return COORD_World; } PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-998323"></a>

## UAnimGraphNode_SkeletalControlBase::GetWidgetMode

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 43 · function

```
int32 UAnimGraphNode_SkeletalControlBase::GetWidgetMode(const USkeletalMeshComponent * SkelComp)
```

AST · строки 43–46

```
45 Возвращает (int32)UE::Widget::EWidgetMode::WM_None
```

<a id="sym-998324"></a>

## UAnimGraphNode_SkeletalControlBase::ChangeToNextWidgetMode

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 48 · function

```
int32 UAnimGraphNode_SkeletalControlBase::ChangeToNextWidgetMode(const USkeletalMeshComponent * SkelComp,int32 CurWidgetMode)
```

AST с фрагментами · строки 48–53

```
50 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetWidgetMode(SkelComp);
52 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-998325"></a>

## UAnimGraphNode_SkeletalControlBase::FindSelectedBone

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 55 · function

```
FName UAnimGraphNode_SkeletalControlBase::FindSelectedBone()
```

AST · строки 55–58

```
57 Возвращает NAME_None
```

<a id="sym-998326"></a>

## UAnimGraphNode_SkeletalControlBase::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 60 · function

```
void UAnimGraphNode_SkeletalControlBase::Serialize(FArchive & Ar)
```

AST · строки 60–77

```
63 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
64 Если (Ar.IsLoading())
66   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
67   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
71     Объявляет — FAnimNode_SkeletalControlBase* SkeletalControlBase = static_cast<FAnimNode_SkeletalControlBase*>(GetFNode());
72     Записывает в SkeletalControlBase->AlphaBoolBlend.BlendOption значение EAlphaBlendOption::Linear
76 Вызывает Super::Serialize(Ar)
```

<a id="sym-998327"></a>

## UAnimGraphNode_SkeletalControlBase::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 79 · function

```
FLinearColor UAnimGraphNode_SkeletalControlBase::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.75f, 0.75f, 0.10f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает FLinearColor(0.75f, 0.75f, 0.10f)
```

<a id="sym-998328"></a>

## UAnimGraphNode_SkeletalControlBase::GetNodeCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 84 · function

```
FString UAnimGraphNode_SkeletalControlBase::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Animation|Skeletal Controls". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает TEXT("Animation|Skeletal Controls")
```

<a id="sym-998329"></a>

## UAnimGraphNode_SkeletalControlBase::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 89 · function

```
FText UAnimGraphNode_SkeletalControlBase::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "ImplementMe", "Implement me". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает LOCTEXT("ImplementMe", "Implement me")
```

<a id="sym-998330"></a>

## UAnimGraphNode_SkeletalControlBase::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 94 · function

```
FText UAnimGraphNode_SkeletalControlBase::GetTooltipText() const
```

Возвращает результат GetControllerDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает GetControllerDescription()
```

<a id="sym-998331"></a>

## UAnimGraphNode_SkeletalControlBase::CreateOutputPins

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 99 · function

```
void UAnimGraphNode_SkeletalControlBase::CreateOutputPins()
```

AST · строки 99–102

```
101 Вызывает CreatePin(EGPD_Output, UAnimationGraphSchema::PC_Struct, FComponentSpacePoseLink::StaticStruct(), TEXT("Pose"))
```

<a id="sym-998332"></a>

## UAnimGraphNode_SkeletalControlBase::ConvertToComponentSpaceTransform

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 105 · function

```
void UAnimGraphNode_SkeletalControlBase::ConvertToComponentSpaceTransform(const USkeletalMeshComponent * SkelComp,const FTransform & InTransform,FTransform & OutCSTransform,int32 BoneIndex,EBoneControlSpace Space) const
```

AST · строки 105–172

```
107 Объявляет — USkeleton * Skeleton = SkelComp->GetSkeletalMeshAsset()->GetSkeleton();
109 Выбор ветви — switch (Space)
111   Ветка BCS_WorldSpace
113     Записывает в OutCSTransform значение InTransform
114     Вызывает OutCSTransform.SetToRelativeTransform(SkelComp->GetComponentTransform())
116     Выходит из ближайшего цикла или switch — break;
118   Ветка BCS_ComponentSpace
121     Записывает в OutCSTransform значение InTransform
123     Выходит из ближайшего цикла или switch — break;
125   Ветка BCS_ParentBoneSpace
126     Если (BoneIndex != INDEX_NONE)
128       Объявляет — const int32 ParentIndex = Skeleton->GetReferenceSkeleton().GetParentIndex(BoneIndex);
129       Если (ParentIndex != INDEX_NONE)
131         Объявляет — const int32 MeshParentIndex = Skeleton->GetMeshBoneIndexFromSkeletonBoneIndex(SkelComp->GetSkeletalMeshAsset(), ParentIndex);
132         Если (MeshParentIndex != INDEX_NONE)
134           Объявляет — const FTransform ParentTM = SkelComp->GetBoneTransform(MeshParentIndex);
135           Записывает в OutCSTransform значение InTransform * ParentTM
137         Иначе
139           Записывает в OutCSTransform значение InTransform
143     Выходит из ближайшего цикла или switch — break;
145   Ветка BCS_BoneSpace
146     Если (BoneIndex != INDEX_NONE)
148       Объявляет — const int32 MeshBoneIndex = Skeleton->GetMeshBoneIndexFromSkeletonBoneIndex(SkelComp->GetSkeletalMeshAsset(), BoneIndex);
149       Если (MeshBoneIndex != INDEX_NONE)
151         Объявляет — const FTransform BoneTM = SkelComp->GetBoneTransform(MeshBoneIndex);
152         Записывает в OutCSTransform значение InTransform * BoneTM
154       Иначе
156         Записывает в OutCSTransform значение InTransform
159     Выходит из ближайшего цикла или switch — break;
161   Ветка default
162     Если (SkelComp->GetSkeletalMeshAsset())
164       Вызывает UE_LOGF(LogAnimation, Warning, "ConvertToComponentSpaceTransform: Unknown BoneSpace %d  for Mesh: %ls", (uint8)Space, *SkelComp->GetSkeletalMeshAsset()->GetFName().ToString())
166     Иначе
168       Вызывает UE_LOGF(LogAnimation, Warning, "ConvertToComponentSpaceTransform: Unknown BoneSpace %d  for Skeleton: %ls", (uint8)Space, *Skeleton->GetFName().ToString())
170     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-998333"></a>

## UAnimGraphNode_SkeletalControlBase::ConvertCSVectorToBoneSpace

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 175 · function

```
FVector UAnimGraphNode_SkeletalControlBase::ConvertCSVectorToBoneSpace(const USkeletalMeshComponent * SkelComp,FVector & InCSVector,FCSPose<FCompactHeapPose> & MeshBases,const FName & BoneName,const EBoneControlSpace Space)
```

AST · строки 175–213

```
177 Объявляет — FVector OutVector = InCSVector;
179 Если (MeshBases.GetPose().IsValid())
181   Объявляет — const FMeshPoseBoneIndex MeshBoneIndex(SkelComp->GetBoneIndex(BoneName));
182   Объявляет — const FCompactPoseBoneIndex BoneIndex = MeshBases.GetPose().GetBoneContainer().MakeCompactPoseIndex(MeshBoneIndex);
184   Выбор ветви — switch (Space)
187     Ветка BCS_WorldSpace
188     Ветка BCS_ComponentSpace
190       Выходит из ближайшего цикла или switch — break;
192     Ветка BCS_ParentBoneSpace
194       Объявляет — const FCompactPoseBoneIndex ParentIndex = MeshBases.GetPose().GetParentBoneIndex(BoneIndex);
195       Если (ParentIndex != INDEX_NONE)
197         Объявляет — const FTransform& ParentTM = MeshBases.GetComponentSpaceTransform(ParentIndex);
198         Записывает в OutVector значение ParentTM.InverseTransformVector(InCSVector)
201       Выходит из ближайшего цикла или switch — break;
203     Ветка BCS_BoneSpace
205       Объявляет — const FTransform& BoneTM = MeshBases.GetComponentSpaceTransform(BoneIndex);
206       Записывает в OutVector значение BoneTM.InverseTransformVector(InCSVector)
208       Выходит из ближайшего цикла или switch — break;
212 Возвращает OutVector
```

<a id="sym-998334"></a>

## UAnimGraphNode_SkeletalControlBase::ConvertCSRotationToBoneSpace

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 215 · function

```
FQuat UAnimGraphNode_SkeletalControlBase::ConvertCSRotationToBoneSpace(const USkeletalMeshComponent * SkelComp,FRotator & InCSRotator,FCSPose<FCompactHeapPose> & MeshBases,const FName & BoneName,const EBoneControlSpace Space)
```

AST · строки 215–268

```
217 Объявляет — FQuat OutQuat = FQuat::Identity;
219 Если (MeshBases.GetPose().IsValid())
221   Объявляет — const FMeshPoseBoneIndex MeshBoneIndex(SkelComp->GetBoneIndex(BoneName));
222   Объявляет — const FCompactPoseBoneIndex BoneIndex = MeshBases.GetPose().GetBoneContainer().MakeCompactPoseIndex(MeshBoneIndex);
224   Объявляет — FVector RotAxis;
225   Объявляет — float RotAngle;
226   Вызывает InCSRotator.Quaternion().ToAxisAndAngle(RotAxis, RotAngle)
228   Выбор ветви — switch (Space)
231     Ветка BCS_WorldSpace
232     Ветка BCS_ComponentSpace
234       Записывает в OutQuat значение InCSRotator.Quaternion()
235       Выходит из ближайшего цикла или switch — break;
237     Ветка BCS_ParentBoneSpace
239       Объявляет — const FCompactPoseBoneIndex ParentIndex = MeshBases.GetPose().GetParentBoneIndex(BoneIndex);
240       Если (ParentIndex != INDEX_NONE)
242         Объявляет — const FTransform& ParentTM = MeshBases.GetComponentSpaceTransform(ParentIndex);
243         Объявляет — FTransform InverseParentTM = ParentTM.Inverse();
245         Объявляет — FVector4 BoneSpaceAxis = InverseParentTM.TransformVector(RotAxis);
246         Объявляет — FQuat DeltaQuat(BoneSpaceAxis, RotAngle);
247         Вызывает DeltaQuat.Normalize()
248         Записывает в OutQuat значение DeltaQuat
251       Выходит из ближайшего цикла или switch — break;
253     Ветка BCS_BoneSpace
255       Объявляет — const FTransform& BoneTM = MeshBases.GetComponentSpaceTransform(BoneIndex);
256       Объявляет — FTransform InverseBoneTM = BoneTM.Inverse();
257       Объявляет — FVector4 BoneSpaceAxis = InverseBoneTM.TransformVector(RotAxis);
259       Объявляет — FQuat DeltaQuat(BoneSpaceAxis, RotAngle);
260       Вызывает DeltaQuat.Normalize()
261       Записывает в OutQuat значение DeltaQuat
263       Выходит из ближайшего цикла или switch — break;
267 Возвращает OutQuat
```

<a id="sym-998335"></a>

## UAnimGraphNode_SkeletalControlBase::ConvertWidgetLocation

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 270 · function

```
FVector UAnimGraphNode_SkeletalControlBase::ConvertWidgetLocation(const USkeletalMeshComponent * SkelComp,FCSPose<FCompactHeapPose> & MeshBases,const FName & BoneName,const FVector & Location,const EBoneControlSpace Space)
```

AST · строки 270–315

```
272 Объявляет — FVector WidgetLoc = FVector::ZeroVector;
274 Если (MeshBases.GetPose().IsValid())
276   Объявляет — USkeleton * Skeleton = SkelComp->GetSkeletalMeshAsset()->GetSkeleton();
277   Объявляет — const FMeshPoseBoneIndex MeshBoneIndex(SkelComp->GetBoneIndex(BoneName));
278   Объявляет — const FCompactPoseBoneIndex CompactBoneIndex = MeshBases.GetPose().GetBoneContainer().MakeCompactPoseIndex(MeshBoneIndex);
280   Выбор ветви — switch (Space)
283     Ветка BCS_WorldSpace
284     Ветка BCS_ComponentSpace
287       Записывает в WidgetLoc значение Location
289       Выходит из ближайшего цикла или switch — break;
291     Ветка BCS_ParentBoneSpace
293       Если (CompactBoneIndex != INDEX_NONE)
295         Объявляет — const FCompactPoseBoneIndex CompactParentIndex = MeshBases.GetPose().GetParentBoneIndex(CompactBoneIndex);
296         Если (CompactParentIndex != INDEX_NONE)
298           Объявляет — const FTransform& ParentTM = MeshBases.GetComponentSpaceTransform(CompactParentIndex);
299           Записывает в WidgetLoc значение ParentTM.TransformPosition(Location)
302       Выходит из ближайшего цикла или switch — break;
304     Ветка BCS_BoneSpace
306       Если (CompactBoneIndex != INDEX_NONE)
308         Объявляет — const FTransform& BoneTM = MeshBases.GetComponentSpaceTransform(CompactBoneIndex);
309         Записывает в WidgetLoc значение BoneTM.TransformPosition(Location)
314 Возвращает WidgetLoc
```

<a id="sym-998336"></a>

## UAnimGraphNode_SkeletalControlBase::GetDefaultValue

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 317 · function

```
void UAnimGraphNode_SkeletalControlBase::GetDefaultValue(const FName UpdateDefaultValueName,FVector & OutVec)
```

AST · строки 317–349

```
319 Перебор — for (UEdGraphPin* Pin : Pins)
321   Если (Pin->PinName == UpdateDefaultValueName)
323     Если (GetSchema()->IsCurrentPinDefaultValid(Pin).IsEmpty())
325       Объявляет — FString DefaultString = Pin->GetDefaultAsString();
328       Если (!DefaultString.IsEmpty())
330         Объявляет — TArray<FString> ResultString;
333         Вызывает DefaultString.TrimStartAndEndInline()
334         Вызывает DefaultString.ParseIntoArray(ResultString, TEXT(","), true)
336         Вызывает check(ResultString.Num() == 3)
338         Вызывает OutVec.Set( FCString::Atof(*ResultString[0]), FCString::Atof(*ResultString[1]), FCString::Atof(*ResultString[2]) )
343         Завершает вызов без значения
348 Записывает в OutVec значение FVector::ZeroVector
```

<a id="sym-998337"></a>

## UAnimGraphNode_SkeletalControlBase::SetDefaultValue

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 351 · function

```
void UAnimGraphNode_SkeletalControlBase::SetDefaultValue(const FName UpdateDefaultValueName,const FVector & Value)
```

AST · строки 351–370

```
353 Перебор — for (UEdGraphPin* Pin : Pins)
355   Если (Pin->PinName == UpdateDefaultValueName)
357     Если (GetSchema()->IsCurrentPinDefaultValid(Pin).IsEmpty())
359       Объявляет — FString Str = FString::Printf(TEXT("%.3f,%.3f,%.3f"), Value.X, Value.Y, Value.Z);
360       Если (Pin->DefaultValue != Str)
362         Вызывает PreEditChange(nullptr)
363         Вызывает GetSchema()->TrySetDefaultValue(*Pin, Str)
364         Вызывает PostEditChange()
365         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-998338"></a>

## UAnimGraphNode_SkeletalControlBase::IsPinShown

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 372 · function

```
bool UAnimGraphNode_SkeletalControlBase::IsPinShown(const FName PinName) const
```

AST · строки 372–382

```
374 Перебор — for (const FOptionalPinFromProperty& Pin : ShowPinForProperties)
376   Если (Pin.PropertyName == PinName)
378     Возвращает Pin.bShowPin
381 Возвращает false
```

<a id="sym-998339"></a>

## UAnimGraphNode_SkeletalControlBase::CustomizePinData

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 384 · function

```
void UAnimGraphNode_SkeletalControlBase::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 384–412

```
386 Вызывает Super::CustomizePinData(Pin, SourcePropertyName, ArrayIndex)
388 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SkeletalControlBase, Alpha))
390   Записывает в Pin->bHidden значение (GetNode()->AlphaInputType != EAnimAlphaInputType::Float)
392   Если (!Pin->bHidden)
394     Записывает в Pin->PinFriendlyName значение GetNode()->AlphaScaleBias.GetFriendlyName(GetNode()->AlphaScaleBiasClamp.GetFriendlyName(Pin->PinFriendlyName))
398 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SkeletalControlBase, bAlphaBoolEnabled))
400   Записывает в Pin->bHidden значение (GetNode()->AlphaInputType != EAnimAlphaInputType::Bool)
403 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SkeletalControlBase, AlphaCurveName))
405   Записывает в Pin->bHidden значение (GetNode()->AlphaInputType != EAnimAlphaInputType::Curve)
407   Если (!Pin->bHidden)
409     Записывает в Pin->PinFriendlyName значение GetNode()->AlphaScaleBiasClamp.GetFriendlyName(Pin->PinFriendlyName)
```

<a id="sym-998340"></a>

## UAnimGraphNode_SkeletalControlBase::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 414 · function

```
void UAnimGraphNode_SkeletalControlBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 414–478

```
416 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
419 Если ((PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SkeletalControlBase, AlphaScaleBias)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bMapRange)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputRange, Min)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputRange, Max)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, Scale)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, Bias)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bClampResult)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, ClampMin)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, ClampMax)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bInterpResult)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, InterpSpeedIncreasing)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, InterpSpeedDecreasing)))
432   Вызывает ReconstructNode()
435 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SkeletalControlBase, AlphaInputType))
437   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeAlphaInputType", "Change Alpha Input Type"));
438   Вызывает Modify()
440   Объявляет — const FAnimNode_SkeletalControlBase* SkelControlNode = GetNode();
443   Цикл — for (int32 PinIndex = 0; PinIndex < Pins.Num(); ++PinIndex)
445     Объявляет — UEdGraphPin* Pin = Pins[PinIndex];
446     Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SkeletalControlBase, Alpha))
448       Если (GetNode()->AlphaInputType != EAnimAlphaInputType::Float)
450         Вызывает Pin->BreakAllPinLinks()
451         Вызывает RemoveBindings(Pin->PinName)
454     Иначе
454       Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SkeletalControlBase, bAlphaBoolEnabled))
456         Если (GetNode()->AlphaInputType != EAnimAlphaInputType::Bool)
458           Вызывает Pin->BreakAllPinLinks()
459           Вызывает RemoveBindings(Pin->PinName)
462       Иначе
462         Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_SkeletalControlBase, AlphaCurveName))
464           Если (GetNode()->AlphaInputType != EAnimAlphaInputType::Curve)
466             Вызывает Pin->BreakAllPinLinks()
467             Вызывает RemoveBindings(Pin->PinName)
472   Вызывает ReconstructNode()
474   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
477 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-998341"></a>

## UAnimGraphNode_SkeletalControlBase::ShowVisualWarning

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 480 · function

```
bool UAnimGraphNode_SkeletalControlBase::ShowVisualWarning() const
```

AST · строки 480–487

```
482 Объявляет — const FAnimNode_SkeletalControlBase* DebuggedNode = GetDebuggedNode();
484 Объявляет — const bool bHasError = DebuggedNode ? DebuggedNode->HasValidationVisualWarnings() : false;
486 Возвращает bHasError
```

<a id="sym-998342"></a>

## UAnimGraphNode_SkeletalControlBase::GetVisualWarningTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 489 · function

```
FText UAnimGraphNode_SkeletalControlBase::GetVisualWarningTooltipText() const
```

AST · строки 489–494

```
491 Объявляет — FAnimNode_SkeletalControlBase* DebuggedNode = GetDebuggedNode();
493 Возвращает DebuggedNode ? DebuggedNode->GetValidationVisualWarningMessage() : FText::GetEmpty()
```

<a id="sym-998343"></a>

## UAnimGraphNode_SkeletalControlBase::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 496 · function

```
void UAnimGraphNode_SkeletalControlBase::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 496–525

```
498 Вызывает Super::CustomizeDetails(DetailBuilder)
500 Объявляет — const FAnimNode_SkeletalControlBase* SkelControlNode = GetNode();
501 Объявляет — TSharedRef<IPropertyHandle> NodeHandle = DetailBuilder.GetProperty(FName(TEXT("Node")), GetClass());
503 Если (SkelControlNode->AlphaInputType != EAnimAlphaInputType::Bool)
505   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_SkeletalControlBase, bAlphaBoolEnabled)))
506   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_SkeletalControlBase, AlphaBoolBlend)))
509 Если (SkelControlNode->AlphaInputType != EAnimAlphaInputType::Float)
511   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_SkeletalControlBase, Alpha)))
512   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_SkeletalControlBase, AlphaScaleBias)))
515 Если (SkelControlNode->AlphaInputType != EAnimAlphaInputType::Curve)
517   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_SkeletalControlBase, AlphaCurveName)))
520 Если ((SkelControlNode->AlphaInputType != EAnimAlphaInputType::Float) && (SkelControlNode->AlphaInputType != EAnimAlphaInputType::Curve))
523   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_SkeletalControlBase, AlphaScaleBiasClamp)))
```

<a id="sym-998344"></a>

## UAnimGraphNode_SkeletalControlBase::ValidateAnimNodePostCompile

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 527 · function

```
void UAnimGraphNode_SkeletalControlBase::ValidateAnimNodePostCompile(FCompilerResultsLog & MessageLog,UAnimBlueprintGeneratedClass * CompiledClass,int32 CompiledNodeIndex)
```

AST · строки 527–537

```
529 Если (UAnimationSettings::Get()->bEnablePerformanceLog)
531   Объявляет — const FAnimNode_SkeletalControlBase* Node = GetNode();
532   Если (Node && Node->LODThreshold < 0)
534     Вызывает MessageLog.Warning(TEXT("@@ contains no LOD Threshold."), this)
```

<a id="sym-998345"></a>

## UAnimGraphNode_SkeletalControlBase::GetDebuggedNode

Source/Editor/AnimGraph/Private/AnimGraphNode_SkeletalControlBase.cpp, строка 539 · function

```
FAnimNode_SkeletalControlBase * UAnimGraphNode_SkeletalControlBase::GetDebuggedNode() const
```

AST · строки 539–554

```
541 Если (const UObject* ObjectBeingDebugged = GetAnimBlueprint()->GetObjectBeingDebugged())
543   Если (const UAnimInstance* InstanceBeingDebugged = Cast<const UAnimInstance>(ObjectBeingDebugged))
545     Объявляет — USkeletalMeshComponent* Component = InstanceBeingDebugged->GetSkelMeshComponent();
546     Если (Component != nullptr && Component->GetAnimInstance() != nullptr)
548       Возвращает static_cast<FAnimNode_SkeletalControlBase*>(FindDebugAnimNode(Component))
553 Возвращает nullptr
```

<a id="sym-998346"></a>

## UAnimGraphNode_Slot::UAnimGraphNode_Slot

Source/Editor/AnimGraph/Private/AnimGraphNode_Slot.cpp, строка 15 · function

```
UAnimGraphNode_Slot::UAnimGraphNode_Slot(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-998347"></a>

## UAnimGraphNode_Slot::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_Slot.cpp, строка 20 · function

```
FLinearColor UAnimGraphNode_Slot::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.7f, 0.7f, 0.7f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FLinearColor(0.7f, 0.7f, 0.7f)
```

<a id="sym-998348"></a>

## UAnimGraphNode_Slot::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_Slot.cpp, строка 25 · function

```
FText UAnimGraphNode_Slot::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimSlotNode_Tooltip", "Plays animation from code using AnimMontage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("AnimSlotNode_Tooltip", "Plays animation from code using AnimMontage")
```

<a id="sym-998349"></a>

## UAnimGraphNode_Slot::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_Slot.cpp, строка 30 · function

```
FText UAnimGraphNode_Slot::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 30–65

```
32 Если (Node.SlotName == NAME_None || !HasValidBlueprint() )
34   Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
36     Возвращает LOCTEXT("SlotNodeListTitle_NoName", "Slot '(No slot name)'")
38   Иначе
40     Возвращает LOCTEXT("SlotNodeTitle_NoName", "(No slot name)\nSlot")
45 Иначе
47   Объявляет — UAnimBlueprint* AnimBlueprint = GetAnimBlueprint();
48   Объявляет — FName GroupName = (AnimBlueprint->TargetSkeleton) ? AnimBlueprint->TargetSkeleton->GetSlotGroupName(Node.SlotName) : FAnimSlotGroup::DefaultGroupName;
50   Объявляет — FFormatNamedArguments Args;
51   Вызывает Args.Add(TEXT("SlotName"), FText::FromName(Node.SlotName))
52   Вызывает Args.Add(TEXT("GroupName"), FText::FromName(GroupName))
55   Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
57     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("SlotNodeListTitle", "Slot '{SlotName}'"), Args), this)
59   Иначе
61     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("SlotNodeTitle", "Slot '{SlotName}'\nGroup '{GroupName}'"), Args), this)
64 Возвращает CachedNodeTitles[TitleType]
```

<a id="sym-998350"></a>

## UAnimGraphNode_Slot::GetNodeCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_Slot.cpp, строка 67 · function

```
FString UAnimGraphNode_Slot::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Animation|Montage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает TEXT("Animation|Montage")
```

<a id="sym-998351"></a>

## UAnimGraphNode_Slot::BakeDataDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_Slot.cpp, строка 72 · function

```
void UAnimGraphNode_Slot::BakeDataDuringCompilation(class FCompilerResultsLog & MessageLog)
```

AST · строки 72–79

```
74 Объявляет — UAnimBlueprint* AnimBlueprint = GetAnimBlueprint();
75 Если (!GIsCookerLoadingPackage && !IsRunningCookCommandlet() && AnimBlueprint->TargetSkeleton)
77   Вызывает AnimBlueprint->TargetSkeleton->RegisterSlotNode(Node.SlotName)
```

<a id="sym-998352"></a>

## UAnimGraphNode_Slot::GetRequiredExtensions

Source/Editor/AnimGraph/Private/AnimGraphNode_Slot.cpp, строка 81 · function

```
void UAnimGraphNode_Slot::GetRequiredExtensions(TArray<TSubclassOf<UAnimBlueprintExtension>> & OutExtensions) const
```

AST · строки 81–89

```
83 Вызывает Super::GetRequiredExtensions(OutExtensions)
85 Если (const IAnimGraph_SequencerMixerTargetConnector* MixerTargetConnector = IAnimGraph_SequencerMixerTargetConnector::Get())
87   Вызывает MixerTargetConnector->GetSequencerMixerTargetRequiredExtensions(OutExtensions)
```

<a id="sym-998353"></a>

## UAnimGraphNode_SplineIK::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_SplineIK.cpp, строка 13 · function

```
void UAnimGraphNode_SplineIK::Serialize(FArchive & Ar)
```

AST · строки 13–29

```
16 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
17 Если (Ar.IsLoading())
19   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
20   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
24     Вызывает Node.TwistBlend.SetBlendOption(EAlphaBlendOption::Linear)
28 Вызывает Super::Serialize(Ar)
```

<a id="sym-998354"></a>

## UAnimGraphNode_SplineIK::UAnimGraphNode_SplineIK

Source/Editor/AnimGraph/Private/AnimGraphNode_SplineIK.cpp, строка 31 · function

```
UAnimGraphNode_SplineIK::UAnimGraphNode_SplineIK(const FObjectInitializer & ObjectInitializer)
```

AST · строки 31–34

```
32 Инициализирует — : Super(ObjectInitializer)
33 Пустое тело функции.
```

<a id="sym-998355"></a>

## UAnimGraphNode_SplineIK::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_SplineIK.cpp, строка 36 · function

```
FText UAnimGraphNode_SplineIK::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "SplineIK", "Spline IK". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает LOCTEXT("SplineIK", "Spline IK")
```

<a id="sym-998356"></a>

## UAnimGraphNode_SplineIK::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_SplineIK.cpp, строка 41 · function

```
FText UAnimGraphNode_SplineIK::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_SplineIK_Tooltip", "The Spline IK control constrains a chain of bones to a spline.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает LOCTEXT("AnimGraphNode_SplineIK_Tooltip", "The Spline IK control constrains a chain of bones to a spline.")
```

<a id="sym-998357"></a>

## UAnimGraphNode_SplineIK::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_SplineIK.cpp, строка 46 · function

```
FText UAnimGraphNode_SplineIK::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 46–70

```
48 Если (Node.StartBone.BoneName == NAME_None || Node.EndBone.BoneName == NAME_None)
50   Возвращает GetControllerDescription()
52 Иначе
54   Объявляет — FFormatNamedArguments Args;
55   Вызывает Args.Add(TEXT("ControllerDescription"), GetControllerDescription())
56   Вызывает Args.Add(TEXT("StartBoneName"), FText::FromName(Node.StartBone.BoneName))
57   Вызывает Args.Add(TEXT("EndBoneName"), FText::FromName(Node.EndBone.BoneName))
60   Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
62     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_SplineIK_ListTitle", "{ControllerDescription} - {StartBoneName} - {EndBoneName}"), Args), this)
64   Иначе
66     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_SplineIK_Title", "{ControllerDescription}\nChain: {StartBoneName} - {EndBoneName}"), Args), this)
69 Возвращает CachedNodeTitles[TitleType]
```

<a id="sym-998358"></a>

## UAnimGraphNode_SplineIK::GetEditorMode

Source/Editor/AnimGraph/Private/AnimGraphNode_SplineIK.cpp, строка 72 · function

```
FEditorModeID UAnimGraphNode_SplineIK::GetEditorMode() const
```

AST · строки 72–75

```
74 Возвращает AnimNodeEditModes::SplineIK
```

<a id="sym-998359"></a>

## UAnimGraphNode_SplineIK::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_SplineIK.cpp, строка 77 · function

```
void UAnimGraphNode_SplineIK::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 77–92

```
79 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
81 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
82 Если (PropertyName == GET_MEMBER_NAME_CHECKED(FBoneReference, BoneName) || PropertyName == GET_MEMBER_NAME_CHECKED(FAnimNode_SplineIK, bAutoCalculateSpline) || PropertyName == GET_MEMBER_NAME_CHECKED(FAnimNode_SplineIK, PointCount) || PropertyName == GET_MEMBER_NAME_CHECKED(FAnimNode_SplineIK, BoneAxis))
87   Объявляет — USkeleton* Skeleton = GetAnimBlueprint()->TargetSkeleton;
88   Вызывает Node.GatherBoneReferences(Skeleton->GetReferenceSkeleton())
90   Вызывает ReconstructNode()
```

<a id="sym-998360"></a>

## UAnimGraphNode_SpringBone::UAnimGraphNode_SpringBone

Source/Editor/AnimGraph/Private/AnimGraphNode_SpringBone.cpp, строка 12 · function

```
UAnimGraphNode_SpringBone::UAnimGraphNode_SpringBone(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-998361"></a>

## UAnimGraphNode_SpringBone::PostLoad

Source/Editor/AnimGraph/Private/AnimGraphNode_SpringBone.cpp, строка 17 · function

```
void UAnimGraphNode_SpringBone::PostLoad()
```

AST · строки 17–26

```
19 Вызывает Super::PostLoad()
21 Если (GetLinkerUEVersion() < VER_UE4_REPLACE_SPRING_NOZ_PROPERTY)
24   Записывает в Node.bTranslateZ значение !Node.bNoZSpring_DEPRECATED
```

<a id="sym-998362"></a>

## UAnimGraphNode_SpringBone::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_SpringBone.cpp, строка 28 · function

```
FText UAnimGraphNode_SpringBone::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "SpringController", "Spring controller". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("SpringController", "Spring controller")
```

<a id="sym-998363"></a>

## UAnimGraphNode_SpringBone::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_SpringBone.cpp, строка 33 · function

```
FText UAnimGraphNode_SpringBone::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_SpringBone_Tooltip", "The Spring Controller applies a spring solver that can be used to limit how far a bone can stretch from its reference pose position and apply a force in the opposite direction.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LOCTEXT("AnimGraphNode_SpringBone_Tooltip", "The Spring Controller applies a spring solver that can be used to limit how far a bone can stretch from its reference pose position and apply a force in the opposite direction.")
```

<a id="sym-998364"></a>

## UAnimGraphNode_SpringBone::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_SpringBone.cpp, строка 38 · function

```
FText UAnimGraphNode_SpringBone::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 38–64

```
40 Если ((TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle) && (Node.SpringBone.BoneName == NAME_None))
42   Возвращает GetControllerDescription()
46 Иначе
48   Объявляет — FFormatNamedArguments Args;
49   Вызывает Args.Add(TEXT("ControllerDescription"), GetControllerDescription())
50   Вызывает Args.Add(TEXT("BoneName"), FText::FromName(Node.SpringBone.BoneName))
53   Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
55     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_SpringBone_ListTitle", "{ControllerDescription} - Bone: {BoneName}"), Args), this)
57   Иначе
59     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_SpringBone_Title", "{ControllerDescription}\nBone: {BoneName}"), Args), this)
63 Возвращает CachedNodeTitles[TitleType]
```

<a id="sym-998365"></a>

## UAnimGraphNode_StateMachine::UAnimGraphNode_StateMachine

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachine.cpp, строка 10 · function

```
UAnimGraphNode_StateMachine::UAnimGraphNode_StateMachine(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в bCanRenameNode значение true
```

<a id="sym-998366"></a>

## FAnimStateMachineNodeNameValidator::FAnimStateMachineNodeNameValidator

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 45 · function

```
FAnimStateMachineNodeNameValidator::FAnimStateMachineNodeNameValidator(const UAnimGraphNode_StateMachineBase * InStateMachineNode)
```

AST · строки 45–81

```
46 Инициализирует — : FStringSetNameValidator(FString())
48 Вызывает Names.Add(TEXT("None"))
50 Объявляет — TArray<UAnimGraphNode_StateMachineBase*> Nodes;
52 Объявляет — UAnimationGraph* StateMachine = CastChecked<UAnimationGraph>(InStateMachineNode->GetOuter());
53 Вызывает StateMachine->GetNodesOfClassEx<UAnimGraphNode_StateMachine, UAnimGraphNode_StateMachineBase>(Nodes)
55 Перебор — for (auto Node : Nodes)
57   Если (Node != InStateMachineNode)
59     Вызывает Names.Add(Node->GetStateMachineName())
64 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(StateMachine);
66 Если (Blueprint)
68   Объявляет — UClass* TargetClass = *Blueprint->SkeletonGeneratedClass;
69   Если (TargetClass)
71     Объявляет — IAnimClassInterface* AnimClassInterface = IAnimClassInterface::GetFromClass(TargetClass);
72     Перебор — for (const FAnimBlueprintFunction& AnimBlueprintFunction : AnimClassInterface->GetAnimBlueprintFunctions())
74       Если (AnimBlueprintFunction.Name != UEdGraphSchema_K2::GN_AnimGraph)
76         Вызывает Names.Add(AnimBlueprintFunction.Name.ToString())
```

<a id="sym-998367"></a>

## UAnimGraphNode_StateMachineBase::UAnimGraphNode_StateMachineBase

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 89 · function

```
UAnimGraphNode_StateMachineBase::UAnimGraphNode_StateMachineBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 89–92

```
90 Инициализирует — : Super(ObjectInitializer)
91 Пустое тело функции.
```

<a id="sym-998368"></a>

## UAnimGraphNode_StateMachineBase::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 94 · function

```
FLinearColor UAnimGraphNode_StateMachineBase::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.8f, 0.8f, 0.8f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает FLinearColor(0.8f, 0.8f, 0.8f)
```

<a id="sym-998369"></a>

## UAnimGraphNode_StateMachineBase::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 99 · function

```
FText UAnimGraphNode_StateMachineBase::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "StateMachineTooltip", "Animation State Machine". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает LOCTEXT("StateMachineTooltip", "Animation State Machine")
```

<a id="sym-998370"></a>

## UAnimGraphNode_StateMachineBase::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 104 · function

```
FText UAnimGraphNode_StateMachineBase::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 104–134

```
106 Если ((TitleType == ENodeTitleType::MenuTitle || TitleType == ENodeTitleType::ListView) && (EditorStateMachineGraph == nullptr))
108   Возвращает LOCTEXT("AddNewStateMachine", "State Machine")
110 Иначе
110   Если (EditorStateMachineGraph == nullptr)
112     Если (TitleType == ENodeTitleType::FullTitle)
114       Возвращает LOCTEXT("NullStateMachineFullTitle", "Error: No Graph\nState Machine")
116     Иначе
118       Возвращает LOCTEXT("ErrorNoGraph", "Error: No Graph")
121   Иначе
121     Если (TitleType == ENodeTitleType::FullTitle)
123       Если (CachedFullTitle.IsOutOfDate(this))
125         Объявляет — FFormatNamedArguments Args;
126         Вызывает Args.Add(TEXT("Title"), FText::FromName(EditorStateMachineGraph->GetFName()))
128         Вызывает CachedFullTitle.SetCachedText(FText::Format(LOCTEXT("StateMachineFullTitle", "{Title}\nState Machine"), Args), this)
130       Возвращает CachedFullTitle
133 Возвращает FText::FromName(EditorStateMachineGraph->GetFName())
```

<a id="sym-998371"></a>

## UAnimGraphNode_StateMachineBase::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 136 · function

```
FText UAnimGraphNode_StateMachineBase::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "StateMachineCategory", "Animation|State Machines". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает LOCTEXT("StateMachineCategory", "Animation|State Machines")
```

<a id="sym-998372"></a>

## UAnimGraphNode_StateMachineBase::PostPlacedNewNode

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 141 · function

```
void UAnimGraphNode_StateMachineBase::PostPlacedNewNode()
```

AST · строки 141–167

```
143 Вызывает Super::PostPlacedNewNode()
146 Вызывает check(EditorStateMachineGraph == NULL)
147 Записывает в EditorStateMachineGraph значение CastChecked<UAnimationStateMachineGraph>(FBlueprintEditorUtils::CreateNewGraph(this, NAME_None, UAnimationStateMachineGraph::StaticClass(), UAnimationStateMachineSchema::StaticClass()))
148 Вызывает check(EditorStateMachineGraph)
149 Записывает в EditorStateMachineGraph->OwnerAnimGraphNode значение this
152 Объявляет — TSharedPtr<INameValidatorInterface> NameValidator = FNameValidatorFactory::MakeValidator(this);
153 Вызывает FBlueprintEditorUtils::RenameGraphWithSuggestion(EditorStateMachineGraph, NameValidator, TEXT("New State Machine"))
156 Объявляет — const UEdGraphSchema* Schema = EditorStateMachineGraph->GetSchema();
157 Вызывает Schema->CreateDefaultNodesForGraph(*EditorStateMachineGraph)
160 Объявляет — UEdGraph* ParentGraph = GetGraph();
162 Если (ParentGraph->SubGraphs.Find(EditorStateMachineGraph) == INDEX_NONE)
164   Вызывает ParentGraph->Modify()
165   Вызывает ParentGraph->SubGraphs.Add(EditorStateMachineGraph)
```

<a id="sym-998373"></a>

## UAnimGraphNode_StateMachineBase::GetJumpTargetForDoubleClick

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 169 · function

```
UObject * UAnimGraphNode_StateMachineBase::GetJumpTargetForDoubleClick() const
```

AST · строки 169–173

```
172 Возвращает EditorStateMachineGraph
```

<a id="sym-998374"></a>

## UAnimGraphNode_StateMachineBase::JumpToDefinition

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 175 · function

```
void UAnimGraphNode_StateMachineBase::JumpToDefinition() const
```

AST · строки 175–181

```
177 Если (UObject* HyperlinkTarget = GetJumpTargetForDoubleClick())
179   Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(HyperlinkTarget)
```

<a id="sym-998375"></a>

## UAnimGraphNode_StateMachineBase::DestroyNode

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 183 · function

```
void UAnimGraphNode_StateMachineBase::DestroyNode()
```

AST · строки 183–196

```
185 Объявляет — UEdGraph* GraphToRemove = EditorStateMachineGraph;
187 Записывает в EditorStateMachineGraph значение NULL
188 Вызывает Super::DestroyNode()
190 Если (GraphToRemove)
192   Объявляет — UBlueprint* Blueprint = GetBlueprint();
193   Вызывает GraphToRemove->Modify()
194   Вызывает FBlueprintEditorUtils::RemoveGraph(Blueprint, GraphToRemove, EGraphRemoveFlags::Recompile)
```

<a id="sym-998376"></a>

## UAnimGraphNode_StateMachineBase::PostPasteNode

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 198 · function

```
void UAnimGraphNode_StateMachineBase::PostPasteNode()
```

AST · строки 198–226

```
200 Вызывает Super::PostPasteNode()
202 Если (EditorStateMachineGraph)
205   Объявляет — UEdGraph* ParentGraph = GetGraph();
207   Если (ParentGraph->SubGraphs.Find(EditorStateMachineGraph) == INDEX_NONE)
209     Вызывает ParentGraph->SubGraphs.Add(EditorStateMachineGraph)
212   Перебор — for (UEdGraphNode* GraphNode : EditorStateMachineGraph->Nodes)
214     Вызывает GraphNode->CreateNewGuid()
215     Вызывает GraphNode->PostPasteNode()
216     Вызывает GraphNode->ReconstructNode()
220   Объявляет — TSharedPtr<INameValidatorInterface> NameValidator = FNameValidatorFactory::MakeValidator(this);
221   Вызывает FBlueprintEditorUtils::RenameGraphWithSuggestion(EditorStateMachineGraph, NameValidator, EditorStateMachineGraph->GetName())
224   Вызывает EditorStateMachineGraph->SetFlags(RF_Transactional)
```

<a id="sym-998377"></a>

## UAnimGraphNode_StateMachineBase::GetStateMachineName

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 228 · function

```
FString UAnimGraphNode_StateMachineBase::GetStateMachineName()
```

AST · строки 228–231

```
230 Возвращает (EditorStateMachineGraph != NULL) ? *(EditorStateMachineGraph->GetName()) : TEXT("(null)")
```

<a id="sym-998378"></a>

## UAnimGraphNode_StateMachineBase::MakeNameValidator

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 233 · function

```
TSharedPtr<class INameValidatorInterface> UAnimGraphNode_StateMachineBase::MakeNameValidator() const
```

AST · строки 233–236

```
235 Возвращает MakeShareable(new FAnimStateMachineNodeNameValidator(this))
```

<a id="sym-998379"></a>

## UAnimGraphNode_StateMachineBase::GetDocumentationLink

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 238 · function

```
FString UAnimGraphNode_StateMachineBase::GetDocumentationLink() const
```

Возвращает результат TEXT с аргументами "Shared/GraphNodes/AnimationStateMachine". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает TEXT("Shared/GraphNodes/AnimationStateMachine")
```

<a id="sym-998380"></a>

## UAnimGraphNode_StateMachineBase::OnRenameNode

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 243 · function

```
void UAnimGraphNode_StateMachineBase::OnRenameNode(const FString & NewName)
```

Передаёт управление FBlueprintEditorUtils::RenameGraph с аргументами EditorStateMachineGraph, NewName. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает FBlueprintEditorUtils::RenameGraph(EditorStateMachineGraph, NewName)
```

<a id="sym-998381"></a>

## UAnimGraphNode_StateMachineBase::GetSubGraphs

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 248 · function

```
TArray<UEdGraph * > UAnimGraphNode_StateMachineBase::GetSubGraphs() const
```

AST · строки 248–251

```
250 Возвращает TArray<UEdGraph*>( { EditorStateMachineGraph } )
```

<a id="sym-998382"></a>

## UAnimGraphNode_StateMachineBase::OnProcessDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 253 · function

```
void UAnimGraphNode_StateMachineBase::OnProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 253–811

```
255 Операция — struct FMachineCreator { public: // A transition node with a state alias as source may have multiple transitions belonging to the same node. The referenced aliased state to differentiates them during compilation. using FUniqueTransition = TPair<UAnimStateTransitionNode*, UAnimStateNodeBase*>; int32 MachineIndex; TMap<UAnimStateNodeBase*, int32> StateIndexTable; TMultiMap<int32, int32> StateIndexToStateAliasNodeIndices; TArray<const UAnimStateAliasNode*> StateAliasNodes; TMap<FUniqueTransition, int32> TransitionIndexTable; UAnimGraphNode_StateMachineBase* StateMachineInstance; TArray<FBakedAnimationStateMachine>& BakedMachines; IAnimBlueprintGeneratedClassCompiledData& CompiledData; IAnimBlueprintCompilationContext& CompilationContext; public: FMachineCreator(UAnimGraphNode_StateMachineBase* InStateMachineInstance, int32 InMachineIndex, TArray<FBakedAnimationStateMachine>& InBakedMachines, IAnimBlueprintCompilationContext& InCompilationContext, IAnimBlueprintGeneratedClassCompiledData& InCompiledData) : MachineIndex(InMachineIndex) , StateMachineInstance(InStateMachineInstance) , BakedMachines(InBakedMachines) , CompiledData(InCompiledData) , CompilationContext(InCompilationContext) { FStateMachineDebugData& MachineInfo = GetMachineSpecificDebugData(); MachineInfo.MachineIndex = MachineIndex; MachineInfo.MachineInstanceNode = CompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimGraphNode_StateMachineBase>(InStateMachineInstance); StateMachineInstance->GetNode().StateMachineIndexInClass = MachineIndex; FBakedAnimationStateMachine& BakedMachine = GetMachine(); BakedMachine.MachineName = StateMachineInstance->EditorStateMachineGraph->GetFName(); BakedMachine.InitialState = INDEX_NONE; } FBakedAnimationStateMachine& GetMachine() { return BakedMachines[MachineIndex]; } FStateMachineDebugData& GetMachineSpecificDebugData() { UAnimationStateMachineGraph* SourceGraph = CompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimationStateMachineGraph>(StateMachineInstance->EditorStateMachineGraph); return CompiledData.GetAnimBlueprintDebugData().StateMachineDebugData.FindOrAdd(SourceGraph); } int32 FindState(UAnimStateNodeBase* StateNode) { if (int32* pResult = StateIndexTable.Find(StateNode)) { return *pResult; } return INDEX_NONE; } int32 FindOrAddState(UAnimStateNodeBase* StateNode) { if (int32* pResult = StateIndexTable.Find(StateNode)) { return *pResult; } else { FBakedAnimationStateMachine& BakedMachine = GetMachine(); const int32 StateIndex = BakedMachine.States.Num(); StateIndexTable.Add(StateNode, StateIndex); new (BakedMachine.States) FBakedAnimationState(); UAnimStateNodeBase* SourceNode = CompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimStateNodeBase>(StateNode); GetMachineSpecificDebugData().NodeToStateIndex.Add(SourceNode, StateIndex); GetMachineSpecificDebugData().StateIndexToNode.Add(StateIndex, SourceNode); if (UAnimStateNode* SourceStateNode = Cast<UAnimStateNode>(SourceNode)) { CompiledData.GetAnimBlueprintDebugData().StateGraphToNodeMap.Add(SourceStateNode->BoundGraph, SourceStateNode); } return StateIndex; } } void AddStateAliasTransitionMapping(UAnimStateAliasNode* AliasNode, const FStateMachineDebugData::FStateAliasTransitionStateIndexPair& TransitionStateIndexPair) { UAnimStateAliasNode* SourceNode = CompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimStateAliasNode>(AliasNode); GetMachineSpecificDebugData().StateAliasNodeToTransitionStatePairs.Add(SourceNode, TransitionStateIndexPair); } int32 FindOrAddTransition(FUniqueTransition UniqueTransition) { if (int32* pResult = TransitionIndexTable.Find(UniqueTransition)) { return *pResult; } else { FBakedAnimationStateMachine& BakedMachine = GetMachine(); const int32 TransitionIndex = BakedMachine.Transitions.Num(); TransitionIndexTable.Add(UniqueTransition, TransitionIndex); new (BakedMachine.Transitions) FAnimationTransitionBetweenStates(); UAnimStateTransitionNode* TransitionNode = UniqueTransition.Get<0>(); UAnimStateTransitionNode* SourceTransitionNode = CompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimStateTransitionNode>(TransitionNode); GetMachineSpecificDebugData().NodeToTransitionIndex.Add(SourceTransitionNode, TransitionIndex); CompiledData.GetAnimBlueprintDebugData().TransitionGraphToNodeMap.Add(SourceTransitionNode->BoundGraph, SourceTransitionNode); if (SourceTransitionNode->CustomTransitionGraph != NULL) { CompiledData.GetAnimBlueprintDebugData().TransitionBlendGraphToNodeMap.Add(SourceTransitionNode->CustomTransitionGraph, SourceTransitionNode); } return TransitionIndex; } } void Validate() { FBakedAnimationStateMachine& BakedMachine = GetMachine(); // Make sure there is a valid entry point if (BakedMachine.InitialState == INDEX_NONE) { CompilationContext.GetMessageLog().Warning(*LOCTEXT("NoEntryNode", "There was no entry state connection in @@").ToString(), StateMachineInstance); BakedMachine.InitialState = 0; } else { // Make sure the entry node is a state and not a conduit if (BakedMachine.States[BakedMachine.InitialState].bIsAConduit && !StateMachineInstance->GetNode().bAllowConduitEntryStates) { UEdGraphNode* StateNode = GetMachineSpecificDebugData().FindNodeFromStateIndex(BakedMachine.InitialState); CompilationContext.GetMessageLog().Error(*LOCTEXT("BadStateEntryNode", "A conduit (@@) cannot be used as the entry node for a state machine. To enable this, check the 'Allow conduit entry states' checkbox for StateMachine. Warning, if a valid entry state cannot be found at runtime then this will generate a reference pose!" ).ToString(), StateNode); } } } }
396 Объявляет — UAnimBlueprintExtension_StateMachine* Extension = UAnimBlueprintExtension::GetExtension<UAnimBlueprintExtension_StateMachine>(GetAnimBlueprint());
397 Вызывает check(Extension)
399 Если (EditorStateMachineGraph == NULL)
401   Вызывает InCompilationContext.GetMessageLog().Error(*LOCTEXT("BadStateMachineNoGraph", "@@ does not have a corresponding graph").ToString(), this)
402   Завершает вызов без значения
405 Объявляет — TMap<UAnimGraphNode_TransitionResult*, int32> AlreadyMergedTransitionList;
407 Объявляет — TArray<FBakedAnimationStateMachine>& BakedStateMachines = OutCompiledData.GetBakedStateMachines();
408 Объявляет — const int32 MachineIndex = BakedStateMachines.AddDefaulted();
409 Объявляет — FMachineCreator Oven(this, MachineIndex, BakedStateMachines, InCompilationContext, OutCompiledData);
412 Объявляет — TMap<int32, UObject*> SimplePlayerStatesMap;
415 Цикл — for (auto StateNodeIt = EditorStateMachineGraph->Nodes.CreateIterator(); StateNodeIt; ++StateNodeIt)
417   Объявляет — UEdGraphNode* Node = *StateNodeIt;
419   Если (UAnimStateNodeBase* StateNodeBase = Cast<UAnimStateNodeBase>(Node))
421     Вызывает StateNodeBase->ValidateNodeDuringCompilation(InCompilationContext.GetMessageLog())
424   Если (UAnimStateEntryNode* EntryNode = Cast<UAnimStateEntryNode>(Node))
427     Объявляет — FBakedAnimationStateMachine& BakedMachine = Oven.GetMachine();
428     Если (BakedMachine.InitialState != INDEX_NONE)
430       Вызывает InCompilationContext.GetMessageLog().Error(*LOCTEXT("TooManyStateMachineEntryNodes", "Found an extra entry node @@").ToString(), EntryNode)
432     Иначе
432       Если (UAnimStateAliasNode* AliasState = Cast<UAnimStateAliasNode>(EntryNode->GetOutputNode()))
434         Вызывает InCompilationContext.GetMessageLog().Error(*LOCTEXT("AliasAsEntryState", "An alias (@@) cannot be used as the entry node for a state machine").ToString(), AliasState)
436       Иначе
436         Если (UAnimStateNodeBase* StartState = Cast<UAnimStateNodeBase>(EntryNode->GetOutputNode()))
438           Записывает в BakedMachine.InitialState значение Oven.FindOrAddState(StartState)
440         Иначе
442           Вызывает InCompilationContext.GetMessageLog().Warning(*LOCTEXT("NoConnection", "Entry node @@ is not connected to state").ToString(), EntryNode)
445   Иначе
445     Если (UAnimStateNode* StateNode = Cast<UAnimStateNode>(Node))
447       Объявляет — const int32 StateIndex = Oven.FindOrAddState(StateNode);
448       Объявляет — FBakedAnimationState& BakedState = Oven.GetMachine().States[StateIndex];
450       Если (StateNode->BoundGraph != NULL)
452         Записывает в BakedState.StateName значение StateNode->BoundGraph->GetFName()
453         Записывает в BakedState.StartNotify значение OutCompiledData.FindOrAddNotify(StateNode->StateEntered)
454         Записывает в BakedState.EndNotify значение OutCompiledData.FindOrAddNotify(StateNode->StateLeft)
455         Записывает в BakedState.FullyBlendedNotify значение OutCompiledData.FindOrAddNotify(StateNode->StateFullyBlended)
456         Записывает в BakedState.bIsAConduit значение false
457         Записывает в BakedState.bAlwaysResetOnEntry значение StateNode->bAlwaysResetOnEntry
460         Если (UAnimGraphNode_StateResult* AnimGraphResultNode = CastChecked<UAnimationStateGraph>(StateNode->BoundGraph)->GetResultNode())
462           Вызывает InCompilationContext.ValidateGraphIsWellFormed(StateNode->BoundGraph)
464           Вызывает AnimGraphResultNode->Node.SetStateIndex(StateIndex)
466           Записывает в BakedState.StateRootNodeIndex значение Extension->ExpandGraphAndProcessNodes(StateNode->BoundGraph, AnimGraphResultNode, InCompilationContext, OutCompiledData)
469           Перебор — for (UEdGraphPin* TestPin : AnimGraphResultNode->Pins)
471             Если ((TestPin->Direction == EGPD_Input) && (TestPin->LinkedTo.Num() == 1))
473               Если (UAnimGraphNode_SequencePlayer* SequencePlayer = Cast<UAnimGraphNode_SequencePlayer>(TestPin->LinkedTo[0]->GetOwningNode()))
475                 Вызывает SimplePlayerStatesMap.Add(BakedState.StateRootNodeIndex, InCompilationContext.GetMessageLog().FindSourceObject(SequencePlayer))
480         Иначе
482           Записывает в BakedState.StateRootNodeIndex значение INDEX_NONE
483           Вызывает InCompilationContext.GetMessageLog().Error(*LOCTEXT("StateWithNoResult", "@@ has no result node").ToString(), StateNode)
486       Иначе
488         Записывает в BakedState.StateName значение NAME_None
489         Вызывает InCompilationContext.GetMessageLog().Error(*LOCTEXT("StateWithBadGraph", "@@ has no bound graph").ToString(), StateNode)
494       Вызывает checkSlow(&BakedState == &(Oven.GetMachine().States[StateIndex]))
496     Иначе
496       Если (UAnimStateConduitNode* ConduitNode = Cast<UAnimStateConduitNode>(Node))
498         Объявляет — const int32 StateIndex = Oven.FindOrAddState(ConduitNode);
499         Объявляет — FBakedAnimationState& BakedState = Oven.GetMachine().States[StateIndex];
501         Записывает в BakedState.StateName значение ConduitNode->BoundGraph ? ConduitNode->BoundGraph->GetFName() : TEXT("OLD CONDUIT")
502         Записывает в BakedState.bIsAConduit значение true
504         Если (ConduitNode->BoundGraph != NULL)
506           Если (UAnimGraphNode_TransitionResult* EntryRuleResultNode = CastChecked<UAnimationTransitionGraph>(ConduitNode->BoundGraph)->GetResultNode())
508             Записывает в BakedState.EntryRuleNodeIndex значение Extension->ExpandGraphAndProcessNodes(ConduitNode->BoundGraph, EntryRuleResultNode, InCompilationContext, OutCompiledData)
514         Вызывает checkSlow(&BakedState == &(Oven.GetMachine().States[StateIndex]))
516       Иначе
516         Если (UAnimStateAliasNode* StateAliasNode = Cast<UAnimStateAliasNode>(Node))
518           Вызывает Oven.StateAliasNodes.Add(StateAliasNode)
522 Объявляет — int32 NumStateAlias = Oven.StateAliasNodes.Num();
523 Цикл — for (auto AliasIndex = 0; AliasIndex < NumStateAlias; ++AliasIndex)
525   Объявляет — const UAnimStateAliasNode* StateAliasNode = Oven.StateAliasNodes[AliasIndex];
527   Объявляет — auto MapAlias = [&](const UAnimStateNodeBase* StateNode) { if (StateNode) { if (int32* StateIndexPtr = Oven.StateIndexTable.Find(StateNode)) { Oven.StateIndexToStateAliasNodeIndices.Add(*StateIndexPtr, AliasIndex); } } };
538   Если (StateAliasNode->bGlobalAlias)
540     Цикл — for (auto StateNodeIt = Oven.StateIndexTable.CreateConstIterator(); StateNodeIt; ++StateNodeIt)
542       Вызывает MapAlias(StateNodeIt->Key)
545   Иначе
547     Цикл — for (auto StateNodeWeakIt = StateAliasNode->GetAliasedStates().CreateConstIterator(); StateNodeWeakIt; ++StateNodeWeakIt)
549       Вызывает MapAlias(StateNodeWeakIt->Get())
556 Цикл — for (auto StateNodeIt = Oven.StateIndexTable.CreateIterator(); StateNodeIt; ++StateNodeIt)
558   Объявляет — UAnimStateNodeBase* StateNode = StateNodeIt.Key();
559   Объявляет — const int32 StateIndex = StateNodeIt.Value();
561   Объявляет — FBakedAnimationState& BakedState = Oven.GetMachine().States[StateIndex];
564   Объявляет — TArray<UEdGraph*> GraphsToCheck;
565   Объявляет — TArray<UEdGraph*> SubGraphs = StateNode->GetSubGraphs();
566   Вызывает GraphsToCheck.Append(SubGraphs)
567   Перебор — for(UEdGraph* SubGraph : SubGraphs)
569     Вызывает SubGraph->GetAllChildrenGraphs(GraphsToCheck)
572   Объявляет — TArray<UAnimGraphNode_LinkedAnimGraphBase*> LinkedAnimGraphNodes;
573   Объявляет — TArray<UAnimGraphNode_AssetPlayerBase*> AssetPlayerNodes;
574   Объявляет — TArray<UAnimGraphNode_RandomPlayer*> AssetRandomPlayerPlayerNodes;
575   Перебор — for (UEdGraph* ChildGraph : GraphsToCheck)
577     Вызывает ChildGraph->GetNodesOfClass(AssetPlayerNodes)
578     Вызывает ChildGraph->GetNodesOfClass(AssetRandomPlayerPlayerNodes)
579     Вызывает ChildGraph->GetNodesOfClass(LinkedAnimGraphNodes)
582   Перебор — for (UAnimGraphNode_AssetPlayerBase* Node : AssetPlayerNodes)
584     Если (int32* IndexPtr = OutCompiledData.GetAnimBlueprintDebugData().NodeGuidToIndexMap.Find(Node->NodeGuid))
586       Вызывает BakedState.PlayerNodeIndices.Add(*IndexPtr)
590   Перебор — for (UAnimGraphNode_RandomPlayer* Node : AssetRandomPlayerPlayerNodes)
592     Если (int32* IndexPtr = OutCompiledData.GetAnimBlueprintDebugData().NodeGuidToIndexMap.Find(Node->NodeGuid))
594       Вызывает BakedState.PlayerNodeIndices.Add(*IndexPtr)
598   Перебор — for (UAnimGraphNode_LinkedAnimGraphBase* Node : LinkedAnimGraphNodes)
600     Если (int32* IndexPtr = OutCompiledData.GetAnimBlueprintDebugData().NodeGuidToIndexMap.Find(Node->NodeGuid))
602       Вызывает BakedState.LayerNodeIndices.Add(*IndexPtr)
606   Объявляет — TArray<class UAnimStateTransitionNode*> TransitionList;
609   Объявляет — TArray<int32> StateAliasIndices;
610   Вызывает Oven.StateIndexToStateAliasNodeIndices.MultiFind(StateIndex, StateAliasIndices)
614   Объявляет — TMap<UAnimStateTransitionNode*, UEdGraph*> AliasTransitionGraphClones;
616   Перебор — for (const int32 AliasIndex : StateAliasIndices)
619     Объявляет — TArray<UAnimStateTransitionNode*> AliasTransitionList;
622     Вызывает Oven.StateAliasNodes[AliasIndex]->GetTransitionList(AliasTransitionList, /*bWantSortedList=*/ false)
624     Перебор — for (UAnimStateTransitionNode* AliasTransitionNode : AliasTransitionList)
626       Если (UEdGraph* AliasTransitionGraph = AliasTransitionNode->BoundGraph)
628         Объявляет — UEdGraph* AliasTransitionGraphClone = FEdGraphUtilities::CloneGraph(AliasTransitionGraph, InCompilationContext.GetConsolidatedEventGraph(), &InCompilationContext.GetMessageLog(), true);
631         Перебор — for (UEdGraphNode* Node : AliasTransitionGraphClone->Nodes)
633           Если (UK2Node_AnimGetter* GetterNode = Cast<UK2Node_AnimGetter>(Node))
635             Перебор — for (UEdGraphPin* Pin : GetterNode->Pins)
637               Если (Pin->PinName == TEXT("StateIndex"))
639                 Записывает в Pin->DefaultValue значение FString::FromInt(StateIndex)
645         Вызывает AliasTransitionGraphClones.Add(AliasTransitionNode, MoveTemp(AliasTransitionGraphClone))
649     Вызывает TransitionList.Append(MoveTemp(AliasTransitionList))
652   Вызывает StateNode->GetTransitionList(/*out*/ TransitionList, /*bWantSortedList=*/ true)
654   Цикл — for (auto TransitionIt = TransitionList.CreateIterator(); TransitionIt; ++TransitionIt)
656     Объявляет — UAnimStateTransitionNode* TransitionNode = *TransitionIt;
658     Если (TransitionNode->bDisabled)
660       Переходит к следующей итерации — continue;
663     Вызывает TransitionNode->BlendProfileWrapper.UpdateCachedBlendProfile()
665     Объявляет — const int32 TransitionIndex = Oven.FindOrAddTransition(FMachineCreator::FUniqueTransition(TransitionNode, StateNode));
666     Объявляет — FAnimationTransitionBetweenStates& BakedTransition = Oven.GetMachine().Transitions[TransitionIndex];
668     Записывает в BakedTransition.CrossfadeDuration значение TransitionNode->CrossfadeDuration
669     Записывает в BakedTransition.StartNotify значение OutCompiledData.FindOrAddNotify(TransitionNode->TransitionStart)
670     Записывает в BakedTransition.EndNotify значение OutCompiledData.FindOrAddNotify(TransitionNode->TransitionEnd)
671     Записывает в BakedTransition.InterruptNotify значение OutCompiledData.FindOrAddNotify(TransitionNode->TransitionInterrupt)
672     Записывает в BakedTransition.BlendMode значение TransitionNode->BlendMode
673     Записывает в BakedTransition.CustomCurve значение TransitionNode->CustomBlendCurve
674     Записывает в BakedTransition.BlendProfile значение TransitionNode->BlendProfileWrapper.GetBlendProfile()
675     Записывает в BakedTransition.MinTimeBeforeReentry значение TransitionNode->MinTimeBeforeReentry
676     Записывает в BakedTransition.LogicType значение TransitionNode->LogicType
677     Записывает в BakedTransition.bAllowInertializationForSelfTransitions значение TransitionNode->bAllowInertializationForSelfTransitions
679     Объявляет — UAnimStateNodeBase* PreviousState = StateNode;
680     Объявляет — UAnimStateNodeBase* NextState = TransitionNode->GetNextState();
682     Объявляет — UAnimStateAliasNode* NextAliasNode = Cast<UAnimStateAliasNode>(NextState);
683     Если (NextAliasNode)
685       Записывает в NextState значение NextAliasNode->GetAliasedState()
688     Если ((PreviousState != nullptr) && (NextState != nullptr))
690       Объявляет — const int32 PreviousStateIndex = Oven.FindState(PreviousState);
691       Объявляет — const int32 NextStateIndex = Oven.FindState(NextState);
693       Если (NextAliasNode)
695         Вызывает Oven.AddStateAliasTransitionMapping(NextAliasNode, { TransitionIndex, NextStateIndex })
698       Если (TransitionNode->Bidirectional)
700         Вызывает InCompilationContext.GetMessageLog().Warning(*LOCTEXT("BidirectionalTransWarning", "Bidirectional transitions aren't supported yet @@").ToString(), TransitionNode)
703       Записывает в BakedTransition.PreviousState значение PreviousStateIndex
704       Записывает в BakedTransition.NextState значение NextStateIndex
707     Если ((BakedTransition.PreviousState == INDEX_NONE) || (BakedTransition.NextState == INDEX_NONE))
709       Вызывает InCompilationContext.GetMessageLog().Error(*LOCTEXT("BogusTransition", "@@ is incomplete, without a previous or next state").ToString(), TransitionNode)
714     Вызывает TransitionNode->ValidateBlendProfile()
716     Объявляет — FBakedStateExitTransition& Rule = *new (BakedState.Transitions) FBakedStateExitTransition();
718     Объявляет — UAnimStateNodeBase* TransitionPrevNode = TransitionNode->GetPreviousState();
719     Если (UAnimStateAliasNode* PrevAliasNode = Cast<UAnimStateAliasNode>(TransitionPrevNode))
721       Записывает в Rule.bDesiredTransitionReturnValue значение PrevAliasNode->bGlobalAlias ? true : PrevAliasNode->GetAliasedStates().Contains(StateNode)
722       Вызывает Oven.AddStateAliasTransitionMapping(PrevAliasNode, { TransitionIndex, StateIndex })
724     Иначе
726       Записывает в Rule.bDesiredTransitionReturnValue значение (TransitionPrevNode == StateNode)
729     Записывает в Rule.TransitionIndex значение TransitionIndex
731     Объявляет — UEdGraph* TransitionGraph = TransitionNode->BoundGraph;
732     Если (UEdGraph** AliasTransitionGraphClone = AliasTransitionGraphClones.Find(TransitionNode))
734       Записывает в TransitionGraph значение *AliasTransitionGraphClone
737     Если (UAnimGraphNode_TransitionResult* TransitionResultNode = CastChecked<UAnimationTransitionGraph>(TransitionGraph)->GetResultNode())
739       Если (int32* pIndex = AlreadyMergedTransitionList.Find(TransitionResultNode))
741         Записывает в Rule.CanTakeDelegateIndex значение *pIndex
743       Иначе
745         Записывает в Rule.CanTakeDelegateIndex значение Extension->ExpandGraphAndProcessNodes(TransitionGraph, TransitionResultNode, InCompilationContext, OutCompiledData, TransitionNode)
746         Вызывает AlreadyMergedTransitionList.Add(TransitionResultNode, Rule.CanTakeDelegateIndex)
749       Если (TransitionNode->bAutomaticRuleBasedOnSequencePlayerInState)
751         Если (UAnimationTransitionGraph* TransGraph = Cast<UAnimationTransitionGraph>(TransitionGraph))
753           Если (UAnimGraphNode_TransitionResult* ResultNode = TransGraph->GetResultNode())
755             Если (UEdGraphPin* CanExecPin = ResultNode->FindPin(TEXT("bCanEnterTransition")))
757               Если (CanExecPin->LinkedTo.Num() > 0)
759                 Вызывает InCompilationContext.GetMessageLog().Note(*LOCTEXT("TransitionWithAutomaticRuleBased", "@@ has an automatic Rule Based Transition that will override graph exit rule.").ToString(), TransitionNode)
766     Иначе
768       Записывает в Rule.CanTakeDelegateIndex значение INDEX_NONE
769       Вызывает InCompilationContext.GetMessageLog().Error(*LOCTEXT("TransitionWithNoResult", "@@ has no result node").ToString(), TransitionNode)
773     Записывает в Rule.bAutomaticRemainingTimeRule значение TransitionNode->bAutomaticRuleBasedOnSequencePlayerInState
774     Записывает в Rule.AutomaticRuleTriggerTime значение TransitionNode->AutomaticRuleTriggerTime
775     Записывает в Rule.SyncGroupNameToRequireValidMarkersRule значение TransitionNode->SyncGroupNameToRequireValidMarkersRule
776     Записывает в Rule.bOnlyEvaluateWhenActive значение TransitionNode->bOnlyEvaluateWhenActive
779     Записывает в Rule.CustomResultNodeIndex значение INDEX_NONE
780     Если (UAnimationCustomTransitionGraph* CustomTransitionGraph = Cast<UAnimationCustomTransitionGraph>(TransitionNode->CustomTransitionGraph))
782       Объявляет — TArray<UEdGraphNode*> ClonedNodes;
783       Если (CustomTransitionGraph->GetResultNode())
785         Записывает в Rule.CustomResultNodeIndex значение Extension->ExpandGraphAndProcessNodes(TransitionNode->CustomTransitionGraph, CustomTransitionGraph->GetResultNode(), InCompilationContext, OutCompiledData, nullptr, &ClonedNodes)
789       Объявляет — TArray<UAnimGraphNode_TransitionPoseEvaluator*> TransitionPoseList;
790       Цикл — for (auto ClonedNodesIt = ClonedNodes.CreateIterator(); ClonedNodesIt; ++ClonedNodesIt)
792         Объявляет — UEdGraphNode* Node = *ClonedNodesIt;
793         Если (UAnimGraphNode_TransitionPoseEvaluator* TypedNode = Cast<UAnimGraphNode_TransitionPoseEvaluator>(Node))
795           Вызывает TransitionPoseList.Add(TypedNode)
799       Вызывает Rule.PoseEvaluatorLinks.Empty(TransitionPoseList.Num())
801       Цикл — for (auto TransitionPoseListIt = TransitionPoseList.CreateIterator(); TransitionPoseListIt; ++TransitionPoseListIt)
803         Объявляет — UAnimGraphNode_TransitionPoseEvaluator* TransitionPoseNode = *TransitionPoseListIt;
804         Вызывает Rule.PoseEvaluatorLinks.Add( InCompilationContext.GetAllocationIndexOfNode(TransitionPoseNode) )
810 Вызывает Oven.Validate()
```

<a id="sym-998383"></a>

## UAnimGraphNode_StateMachineBase::OnProcessDuringCompilation::FMachineCreator::FMachineCreator

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 273 · function

```
UAnimGraphNode_StateMachineBase::OnProcessDuringCompilation::FMachineCreator::FMachineCreator(UAnimGraphNode_StateMachineBase * InStateMachineInstance,int32 InMachineIndex,TArray<FBakedAnimationStateMachine> & InBakedMachines,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & InCompiledData)
```

AST · строки 273–289

```
274 Инициализирует — : MachineIndex(InMachineIndex) , StateMachineInstance(InStateMachineInstance) , BakedMachines(InBakedMachines) , CompiledData(InCompiledData) , CompilationContext(InCompilationContext)
280 Объявляет — FStateMachineDebugData& MachineInfo = GetMachineSpecificDebugData();
281 Записывает в MachineInfo.MachineIndex значение MachineIndex
282 Записывает в MachineInfo.MachineInstanceNode значение CompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimGraphNode_StateMachineBase>(InStateMachineInstance)
284 Записывает в StateMachineInstance->GetNode().StateMachineIndexInClass значение MachineIndex
286 Объявляет — FBakedAnimationStateMachine& BakedMachine = GetMachine();
287 Записывает в BakedMachine.MachineName значение StateMachineInstance->EditorStateMachineGraph->GetFName()
288 Записывает в BakedMachine.InitialState значение INDEX_NONE
```

<a id="sym-998384"></a>

## UAnimGraphNode_StateMachineBase::OnProcessDuringCompilation::FMachineCreator::GetMachine

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 291 · function

```
FBakedAnimationStateMachine & UAnimGraphNode_StateMachineBase::OnProcessDuringCompilation::FMachineCreator::GetMachine()
```

Возвращает результат индексирования BakedMachines значением MachineIndex. Проверка допустимости индекса внутри оператора [] зависит от типа BakedMachines.

Границы Ctags · строки 291–294

```
293 Возвращает BakedMachines[MachineIndex]
```

<a id="sym-998385"></a>

## UAnimGraphNode_StateMachineBase::OnProcessDuringCompilation::FMachineCreator::GetMachineSpecificDebugData

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 296 · function

```
FStateMachineDebugData & UAnimGraphNode_StateMachineBase::OnProcessDuringCompilation::FMachineCreator::GetMachineSpecificDebugData()
```

Границы Ctags · строки 296–300

```
298 Объявляет — UAnimationStateMachineGraph* SourceGraph = CompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimationStateMachineGraph>(StateMachineInstance->EditorStateMachineGraph);
299 Возвращает CompiledData.GetAnimBlueprintDebugData().StateMachineDebugData.FindOrAdd(SourceGraph)
```

<a id="sym-998386"></a>

## UAnimGraphNode_StateMachineBase::OnProcessDuringCompilation::FMachineCreator::FindState

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 302 · function

```
int32 UAnimGraphNode_StateMachineBase::OnProcessDuringCompilation::FMachineCreator::FindState(UAnimStateNodeBase * StateNode)
```

AST · строки 302–310

```
304 Если (int32* pResult = StateIndexTable.Find(StateNode))
306   Возвращает *pResult
309 Возвращает INDEX_NONE
```

<a id="sym-998387"></a>

## UAnimGraphNode_StateMachineBase::OnProcessDuringCompilation::FMachineCreator::FindOrAddState

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 312 · function

```
int32 UAnimGraphNode_StateMachineBase::OnProcessDuringCompilation::FMachineCreator::FindOrAddState(UAnimStateNodeBase * StateNode)
```

AST · строки 312–336

```
314 Если (int32* pResult = StateIndexTable.Find(StateNode))
316   Возвращает *pResult
318 Иначе
320   Объявляет — FBakedAnimationStateMachine& BakedMachine = GetMachine();
322   Объявляет — const int32 StateIndex = BakedMachine.States.Num();
323   Вызывает StateIndexTable.Add(StateNode, StateIndex)
324   Операция — new (BakedMachine.States) FBakedAnimationState()
326   Объявляет — UAnimStateNodeBase* SourceNode = CompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimStateNodeBase>(StateNode);
327   Вызывает GetMachineSpecificDebugData().NodeToStateIndex.Add(SourceNode, StateIndex)
328   Вызывает GetMachineSpecificDebugData().StateIndexToNode.Add(StateIndex, SourceNode)
329   Если (UAnimStateNode* SourceStateNode = Cast<UAnimStateNode>(SourceNode))
331     Вызывает CompiledData.GetAnimBlueprintDebugData().StateGraphToNodeMap.Add(SourceStateNode->BoundGraph, SourceStateNode)
334   Возвращает StateIndex
```

<a id="sym-998388"></a>

## UAnimGraphNode_StateMachineBase::OnProcessDuringCompilation::FMachineCreator::AddStateAliasTransitionMapping

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 338 · function

```
void UAnimGraphNode_StateMachineBase::OnProcessDuringCompilation::FMachineCreator::AddStateAliasTransitionMapping(UAnimStateAliasNode * AliasNode,const FStateMachineDebugData::FStateAliasTransitionStateIndexPair & TransitionStateIndexPair)
```

AST · строки 338–342

```
340 Объявляет — UAnimStateAliasNode* SourceNode = CompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimStateAliasNode>(AliasNode);
341 Вызывает GetMachineSpecificDebugData().StateAliasNodeToTransitionStatePairs.Add(SourceNode, TransitionStateIndexPair)
```

<a id="sym-998389"></a>

## UAnimGraphNode_StateMachineBase::OnProcessDuringCompilation::FMachineCreator::FindOrAddTransition

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 344 · function

```
int32 UAnimGraphNode_StateMachineBase::OnProcessDuringCompilation::FMachineCreator::FindOrAddTransition(FUniqueTransition UniqueTransition)
```

AST · строки 344–370

```
346 Если (int32* pResult = TransitionIndexTable.Find(UniqueTransition))
348   Возвращает *pResult
350 Иначе
352   Объявляет — FBakedAnimationStateMachine& BakedMachine = GetMachine();
354   Объявляет — const int32 TransitionIndex = BakedMachine.Transitions.Num();
355   Вызывает TransitionIndexTable.Add(UniqueTransition, TransitionIndex)
356   Операция — new (BakedMachine.Transitions) FAnimationTransitionBetweenStates()
358   Объявляет — UAnimStateTransitionNode* TransitionNode = UniqueTransition.Get<0>();
359   Объявляет — UAnimStateTransitionNode* SourceTransitionNode = CompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimStateTransitionNode>(TransitionNode);
360   Вызывает GetMachineSpecificDebugData().NodeToTransitionIndex.Add(SourceTransitionNode, TransitionIndex)
361   Вызывает CompiledData.GetAnimBlueprintDebugData().TransitionGraphToNodeMap.Add(SourceTransitionNode->BoundGraph, SourceTransitionNode)
363   Если (SourceTransitionNode->CustomTransitionGraph != NULL)
365     Вызывает CompiledData.GetAnimBlueprintDebugData().TransitionBlendGraphToNodeMap.Add(SourceTransitionNode->CustomTransitionGraph, SourceTransitionNode)
368   Возвращает TransitionIndex
```

<a id="sym-998390"></a>

## UAnimGraphNode_StateMachineBase::OnProcessDuringCompilation::FMachineCreator::Validate

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 372 · function

```
void UAnimGraphNode_StateMachineBase::OnProcessDuringCompilation::FMachineCreator::Validate()
```

AST · строки 372–393

```
374 Объявляет — FBakedAnimationStateMachine& BakedMachine = GetMachine();
377 Если (BakedMachine.InitialState == INDEX_NONE)
379   Вызывает CompilationContext.GetMessageLog().Warning(*LOCTEXT("NoEntryNode", "There was no entry state connection in @@").ToString(), StateMachineInstance)
380   Записывает в BakedMachine.InitialState значение 0
382 Иначе
385   Если (BakedMachine.States[BakedMachine.InitialState].bIsAConduit && !StateMachineInstance->GetNode().bAllowConduitEntryStates)
387     Объявляет — UEdGraphNode* StateNode = GetMachineSpecificDebugData().FindNodeFromStateIndex(BakedMachine.InitialState);
388     Вызывает CompilationContext.GetMessageLog().Error(*LOCTEXT("BadStateEntryNode", "A conduit (@@) cannot be used as the entry node for a state machine. To enable this, check the 'Allow conduit entry states' checkbox for StateMachine. Warning, if a valid entry state cannot be found at runtime then this will generate a reference pose!" ).ToString(), StateNode)
```

<a id="sym-998391"></a>

## UAnimGraphNode_StateMachineBase::OnProcessDuringCompilation::__anon8ab695e90102

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 528 · function

```
UAnimGraphNode_StateMachineBase::OnProcessDuringCompilation::__anon8ab695e90102(const UAnimStateNodeBase* StateNode)
```

Лямбда AST · строки 528–536

```
527 Захват лямбды — [&]
529 Если (StateNode)
531   Если (int32* StateIndexPtr = Oven.StateIndexTable.Find(StateNode))
533     Вызывает Oven.StateIndexToStateAliasNodeIndices.Add(*StateIndexPtr, AliasIndex)
```

<a id="sym-998392"></a>

## UAnimGraphNode_StateMachineBase::GetOutputLinkAttributes

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 813 · function

```
void UAnimGraphNode_StateMachineBase::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

AST · строки 813–826

```
815 Перебор — for (const UEdGraphNode* Node : EditorStateMachineGraph->Nodes)
817   Если (const UAnimStateTransitionNode* TransitionNode = Cast<UAnimStateTransitionNode>(Node))
819     Если (TransitionNode->LogicType == ETransitionLogicType::TLT_Inertialization)
821       Вызывает OutAttributes.Add(UE::Anim::IInertializationRequester::Attribute)
822       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-998393"></a>

## UAnimGraphNode_StateMachineBase::GetRequiredExtensions

Source/Editor/AnimGraph/Private/AnimGraphNode_StateMachineBase.cpp, строка 828 · function

```
void UAnimGraphNode_StateMachineBase::GetRequiredExtensions(TArray<TSubclassOf<UAnimBlueprintExtension>> & OutExtensions) const
```

AST · строки 828–831

```
830 Вызывает OutExtensions.Add(UAnimBlueprintExtension_StateMachine::StaticClass())
```

<a id="sym-998394"></a>

## UAnimGraphNode_StateResult::UAnimGraphNode_StateResult

Source/Editor/AnimGraph/Private/AnimGraphNode_StateResult.cpp, строка 15 · function

```
UAnimGraphNode_StateResult::UAnimGraphNode_StateResult(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-998395"></a>

## UAnimGraphNode_StateResult::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_StateResult.cpp, строка 20 · function

```
FLinearColor UAnimGraphNode_StateResult::GetNodeTitleColor() const
```

AST · строки 20–23

```
22 Возвращает GetDefault<UGraphEditorSettings>()->ResultNodeTitleColor
```

<a id="sym-998396"></a>

## UAnimGraphNode_StateResult::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_StateResult.cpp, строка 25 · function

```
FText UAnimGraphNode_StateResult::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNodeStateResult_Title", "Output Animation Pose". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("AnimGraphNodeStateResult_Title", "Output Animation Pose")
```

<a id="sym-998397"></a>

## UAnimGraphNode_StateResult::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_StateResult.cpp, строка 30 · function

```
FText UAnimGraphNode_StateResult::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNodeStateResult_Tooltip", "This is the output of this animation state". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("AnimGraphNodeStateResult_Tooltip", "This is the output of this animation state")
```

<a id="sym-998398"></a>

## UAnimGraphNode_StateResult::IsSinkNode

Source/Editor/AnimGraph/Private/AnimGraphNode_StateResult.cpp, строка 35 · function

```
bool UAnimGraphNode_StateResult::IsSinkNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-998399"></a>

## UAnimGraphNode_StateResult::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_StateResult.cpp, строка 40 · function

```
void UAnimGraphNode_StateResult::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 40–43

```
41 Пустое тело функции.
```

<a id="sym-998400"></a>

## UAnimGraphNode_StateResult::GetDocumentationLink

Source/Editor/AnimGraph/Private/AnimGraphNode_StateResult.cpp, строка 45 · function

```
FString UAnimGraphNode_StateResult::GetDocumentationLink() const
```

Возвращает результат TEXT с аргументами "Shared/GraphNodes/AnimationStateMachine". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает TEXT("Shared/GraphNodes/AnimationStateMachine")
```

<a id="sym-998401"></a>

## UAnimGraphNode_StateResult::OnProcessDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_StateResult.cpp, строка 50 · function

```
void UAnimGraphNode_StateResult::OnProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 50–61

```
52 Объявляет — UAnimGraphNode_StateResult* TrueNode = InCompilationContext.GetMessageLog().FindSourceObjectTypeChecked<UAnimGraphNode_StateResult>(this);
54 Вызывает Node.SetName(TrueNode->GetGraph()->GetFName())
57 Вызывает Node.StateEntryFunction.SetFromFunction(StateEntryFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()))
58 Вызывает Node.StateFullyBlendedInFunction.SetFromFunction(StateFullyBlendedInFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()))
59 Вызывает Node.StateExitFunction.SetFromFunction(StateExitFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()))
60 Вызывает Node.StateFullyBlendedOutFunction.SetFromFunction(StateFullyBlendedOutFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()))
```

<a id="sym-998402"></a>

## UAnimGraphNode_StateResult::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_StateResult.cpp, строка 63 · function

```
void UAnimGraphNode_StateResult::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

AST · строки 63–71

```
65 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
67 Вызывает ValidateFunctionRef(GET_MEMBER_NAME_CHECKED(UAnimGraphNode_StateResult, StateEntryFunction), StateEntryFunction, LOCTEXT("StateEntryFunctionName", "State Entry"), MessageLog)
68 Вызывает ValidateFunctionRef(GET_MEMBER_NAME_CHECKED(UAnimGraphNode_StateResult, StateFullyBlendedInFunction), StateFullyBlendedInFunction, LOCTEXT("StateFullyBlendedInFunctionName", "State Fully Blended In"), MessageLog)
69 Вызывает ValidateFunctionRef(GET_MEMBER_NAME_CHECKED(UAnimGraphNode_StateResult, StateExitFunction), StateExitFunction, LOCTEXT("StateExitFunctionName", "State Exit"), MessageLog)
70 Вызывает ValidateFunctionRef(GET_MEMBER_NAME_CHECKED(UAnimGraphNode_StateResult, StateFullyBlendedOutFunction), StateFullyBlendedOutFunction, LOCTEXT("StateFullyBlendedOutFunctionName", "State Fully Blended Out"), MessageLog)
```

<a id="sym-998403"></a>

## UAnimGraphNode_StateResult::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_StateResult.cpp, строка 73 · function

```
void UAnimGraphNode_StateResult::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 73–107

```
75 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
77 Объявляет — bool bAnyAnimNodeFunctionChanged = false;
79 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimGraphNode_StateResult, StateEntryFunction))
81   Вызывает Node.StateEntryFunction.SetFromFunction(StateEntryFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()))
82   Записывает в bAnyAnimNodeFunctionChanged значение true
84 Иначе
84   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimGraphNode_StateResult, StateFullyBlendedInFunction))
86     Вызывает Node.StateFullyBlendedInFunction.SetFromFunction(StateFullyBlendedInFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()))
87     Записывает в bAnyAnimNodeFunctionChanged значение true
89   Иначе
89     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimGraphNode_StateResult, StateExitFunction))
91       Вызывает Node.StateExitFunction.SetFromFunction(StateExitFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()))
92       Записывает в bAnyAnimNodeFunctionChanged значение true
94     Иначе
94       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimGraphNode_StateResult, StateFullyBlendedOutFunction))
96         Вызывает Node.StateFullyBlendedOutFunction.SetFromFunction(StateFullyBlendedOutFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()))
97         Записывает в bAnyAnimNodeFunctionChanged значение true
100 Если (bAnyAnimNodeFunctionChanged)
102   Вызывает GetAnimBlueprint()->RequestRefreshExtensions()
103   Вызывает GetSchema()->ReconstructNode(*this)
106 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-998404"></a>

## UAnimGraphNode_StateResult::AddSearchMetaDataInfo

Source/Editor/AnimGraph/Private/AnimGraphNode_StateResult.cpp, строка 109 · function

```
void UAnimGraphNode_StateResult::AddSearchMetaDataInfo(TArray<struct FSearchTagDataPair> & OutTaggedMetaData) const
```

AST · строки 109–127

```
111 Вызывает Super::AddSearchMetaDataInfo(OutTaggedMetaData)
113 Объявляет — const auto ConditionallyTagNodeFuncRef = [&OutTaggedMetaData](const FMemberReference& FuncMember, const FText& LocText) { if (IsPotentiallyBoundFunction(FuncMember)) { const FText FunctionName = FText::FromName(FuncMember.GetMemberName()); OutTaggedMetaData.Add(FSearchTagDataPair(LocText, FunctionName)); } };
123 Вызывает ConditionallyTagNodeFuncRef(StateEntryFunction, LOCTEXT("StateEntryFunctionName", "State Entry"))
124 Вызывает ConditionallyTagNodeFuncRef(StateFullyBlendedInFunction, LOCTEXT("StateFullyBlendedInFunctionName", "State Fully Blended In"))
125 Вызывает ConditionallyTagNodeFuncRef(StateExitFunction, LOCTEXT("StateExitFunctionName", "State Exit"))
126 Вызывает ConditionallyTagNodeFuncRef(StateFullyBlendedOutFunction, LOCTEXT("StateFullyBlendedOutFunctionName", "State Fully Blended Out"))
```

<a id="sym-998405"></a>

## UAnimGraphNode_StateResult::AddSearchMetaDataInfo::__anon6bc2e5980102

Source/Editor/AnimGraph/Private/AnimGraphNode_StateResult.cpp, строка 114 · function

```
UAnimGraphNode_StateResult::AddSearchMetaDataInfo::__anon6bc2e5980102(const FMemberReference& FuncMember, const FText& LocText)
```

Лямбда AST · строки 114–120

```
113 Захват лямбды — [&OutTaggedMetaData]
115 Если (IsPotentiallyBoundFunction(FuncMember))
117   Объявляет — const FText FunctionName = FText::FromName(FuncMember.GetMemberName());
118   Вызывает OutTaggedMetaData.Add(FSearchTagDataPair(LocText, FunctionName))
```

<a id="sym-998406"></a>

## UAnimGraphNode_StateResult::GetBoundFunctionsInfo

Source/Editor/AnimGraph/Private/AnimGraphNode_StateResult.cpp, строка 129 · function

```
void UAnimGraphNode_StateResult::GetBoundFunctionsInfo(TArray<TPair<FName,FName>> & InOutBindingsInfo)
```

AST · строки 129–154

```
131 Вызывает Super::GetBoundFunctionsInfo(InOutBindingsInfo)
133 Объявляет — const FName CategoryName = TEXT("Functions|State");
135 Если (StateEntryFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()) != nullptr)
137   Вызывает InOutBindingsInfo.Emplace(CategoryName, GET_MEMBER_NAME_CHECKED(UAnimGraphNode_StateResult, StateEntryFunction))
140 Если (StateFullyBlendedInFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()) != nullptr)
142   Вызывает InOutBindingsInfo.Emplace(CategoryName, GET_MEMBER_NAME_CHECKED(UAnimGraphNode_StateResult, StateFullyBlendedInFunction))
145 Если (StateExitFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()) != nullptr)
147   Вызывает InOutBindingsInfo.Emplace(CategoryName, GET_MEMBER_NAME_CHECKED(UAnimGraphNode_StateResult, StateExitFunction))
150 Если (StateFullyBlendedOutFunction.ResolveMember<UFunction>(GetBlueprintClassFromNode()) != nullptr)
152   Вызывает InOutBindingsInfo.Emplace(CategoryName, GET_MEMBER_NAME_CHECKED(UAnimGraphNode_StateResult, StateFullyBlendedOutFunction))
```

<a id="sym-998407"></a>

## UAnimGraphNode_StateResult::ReferencesFunction

Source/Editor/AnimGraph/Private/AnimGraphNode_StateResult.cpp, строка 156 · function

```
bool UAnimGraphNode_StateResult::ReferencesFunction(const FName & InFunctionName,const UStruct * InScope) const
```

AST · строки 156–163

```
158 Возвращает Super::ReferencesFunction(InFunctionName, InScope) || Node.StateEntryFunction.GetFunctionName() == InFunctionName || Node.StateFullyBlendedInFunction.GetFunctionName() == InFunctionName || Node.StateExitFunction.GetFunctionName() == InFunctionName || Node.StateFullyBlendedOutFunction.GetFunctionName() == InFunctionName
```

<a id="sym-998408"></a>

## UAnimGraphNode_Sync::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_Sync.cpp, строка 10 · function

```
void UAnimGraphNode_Sync::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 10–18

```
12 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
14 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FAnimNode_Sync, GroupName))
16   Вызывает OnNodeTitleChangedEvent().Broadcast()
```

<a id="sym-998409"></a>

## UAnimGraphNode_Sync::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_Sync.cpp, строка 20 · function

```
FText UAnimGraphNode_Sync::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 20–30

```
22 Если (TitleType == ENodeTitleType::FullTitle)
24   Возвращает FText::Format(LOCTEXT("NodeFullTitle", "Sync\nSync group {0}"), FText::FromName(Node.GetGroupName()))
26 Иначе
28   Возвращает LOCTEXT("NodeTitle", "Sync")
```

<a id="sym-998410"></a>

## UAnimGraphNode_Sync::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_Sync.cpp, строка 32 · function

```
FText UAnimGraphNode_Sync::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Synchronizes asset players and blendspaces that are children of this node.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает LOCTEXT("NodeTooltip", "Synchronizes asset players and blendspaces that are children of this node.")
```

<a id="sym-998411"></a>

## UAnimGraphNode_Sync::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_Sync.cpp, строка 37 · function

```
FText UAnimGraphNode_Sync::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "Category", "Animation|Synchronization". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает LOCTEXT("Category", "Animation|Synchronization")
```

<a id="sym-998412"></a>

## UAnimGraphNode_Sync::GetInputLinkAttributes

Source/Editor/AnimGraph/Private/AnimGraphNode_Sync.cpp, строка 42 · function

```
void UAnimGraphNode_Sync::GetInputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

AST · строки 42–48

```
44 Если (Node.GetGroupName() != NAME_None)
46   Вызывает OutAttributes.Add(UE::Anim::FAnimSync::Attribute)
```

<a id="sym-998413"></a>

## UAnimGraphNode_Sync::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_Sync.cpp, строка 50 · function

```
void UAnimGraphNode_Sync::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

AST · строки 50–58

```
52 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
54 Если (Node.GetGroupName() == NAME_None)
56   Вызывает MessageLog.Error(*LOCTEXT("NoSyncGroupSupplied", "Node @@ does not specifiy a sync group").ToString(), this)
```

<a id="sym-998414"></a>

## UAnimGraphNode_Sync::BakeDataDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_Sync.cpp, строка 60 · function

```
void UAnimGraphNode_Sync::BakeDataDuringCompilation(FCompilerResultsLog & MessageLog)
```

AST · строки 60–67

```
62 Если (Node.GetGroupName() != NAME_None)
64   Объявляет — UAnimBlueprint* AnimBlueprint = GetAnimBlueprint();
65   Вызывает AnimBlueprint->FindOrAddGroup(Node.GetGroupName())
```

<a id="sym-998415"></a>

## UAnimGraphNode_Sync::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_Sync.h, строка 19 · prototype

```
void UAnimGraphNode_Sync::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0999.md#sym-998408)

Комментарий исходника

```
UObject interface
```

<a id="sym-998416"></a>

## UAnimGraphNode_Sync::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_Sync.h, строка 22 · prototype

```
FText UAnimGraphNode_Sync::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0999.md#sym-998409)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-998417"></a>

## UAnimGraphNode_Sync::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_Sync.h, строка 23 · prototype

```
FText UAnimGraphNode_Sync::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0999.md#sym-998410)

<a id="sym-998418"></a>

## UAnimGraphNode_Sync::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_Sync.h, строка 24 · prototype

```
FText UAnimGraphNode_Sync::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0999.md#sym-998411)

<a id="sym-998419"></a>

## UAnimGraphNode_Sync::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_Sync.h, строка 25 · prototype

```
void UAnimGraphNode_Sync::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0999.md#sym-998413)

<a id="sym-998420"></a>

## UAnimGraphNode_Sync::BakeDataDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_Sync.h, строка 26 · prototype

```
void UAnimGraphNode_Sync::BakeDataDuringCompilation(class FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0999.md#sym-998414)

<a id="sym-998421"></a>

## UAnimGraphNode_Sync::GetInputLinkAttributes

Source/Editor/AnimGraph/Private/AnimGraphNode_Sync.h, строка 27 · prototype

```
void UAnimGraphNode_Sync::GetInputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

[Разбор связанной реализации](symbols-0999.md#sym-998412)

<a id="sym-998422"></a>

## UAnimGraphNode_Trail::UAnimGraphNode_Trail

Source/Editor/AnimGraph/Private/AnimGraphNode_Trail.cpp, строка 16 · function

```
UAnimGraphNode_Trail::UAnimGraphNode_Trail(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-998423"></a>

## UAnimGraphNode_Trail::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_Trail.cpp, строка 21 · function

```
FText UAnimGraphNode_Trail::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "TrailController", "Trail controller". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("TrailController", "Trail controller")
```

<a id="sym-998424"></a>

## UAnimGraphNode_Trail::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_Trail.cpp, строка 26 · function

```
FText UAnimGraphNode_Trail::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_Trail_Tooltip", "The Trail Controller.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает LOCTEXT("AnimGraphNode_Trail_Tooltip", "The Trail Controller.")
```

<a id="sym-998425"></a>

## UAnimGraphNode_Trail::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_Trail.cpp, строка 31 · function

```
FText UAnimGraphNode_Trail::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 31–55

```
33 Если ((TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle) && (Node.TrailBone.BoneName == NAME_None))
35   Возвращает GetControllerDescription()
39 Иначе
41   Объявляет — FFormatNamedArguments Args;
42   Вызывает Args.Add(TEXT("ControllerDescription"), GetControllerDescription())
43   Вызывает Args.Add(TEXT("BoneName"), FText::FromName(Node.TrailBone.BoneName))
45   Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
47     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_Trail_ListTitle", "{ControllerDescription} - Bone: {BoneName}"), Args), this)
49   Иначе
51     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_Trail_Title", "{ControllerDescription}\nBone: {BoneName}"), Args), this)
54 Возвращает CachedNodeTitles[TitleType]
```

<a id="sym-998426"></a>

## UAnimGraphNode_Trail::PostLoad

Source/Editor/AnimGraph/Private/AnimGraphNode_Trail.cpp, строка 57 · function

```
void UAnimGraphNode_Trail::PostLoad()
```

AST · строки 57–61

```
59 Вызывает Super::PostLoad()
60 Вызывает Node.PostLoad()
```

<a id="sym-998427"></a>

## UAnimGraphNode_Trail::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_Trail.cpp, строка 63 · function

```
void UAnimGraphNode_Trail::Serialize(FArchive & Ar)
```

AST · строки 63–78

```
65 Вызывает Super::Serialize(Ar)
67 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
69 Ветка препроцессора — #if WITH_EDITORONLY_DATA
70   Если (Ar.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::TrailNodeBlendVariableNameChange)
72     Если (Node.TrailBoneRotationBlendAlpha_DEPRECATED != 1.f)
74       Записывает в Node.LastBoneRotationAnimAlphaBlend значение FMath::Clamp<float>(1.f - Node.TrailBoneRotationBlendAlpha_DEPRECATED, 0.f, 1.f)
```

<a id="sym-998428"></a>

## UAnimGraphNode_Trail::CustomizePinData

Source/Editor/AnimGraph/Private/AnimGraphNode_Trail.cpp, строка 80 · function

```
void UAnimGraphNode_Trail::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 80–91

```
82 Вызывает Super::CustomizePinData(Pin, SourcePropertyName, ArrayIndex)
84 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_Trail, RelaxationSpeedScale))
86   Если (!Pin->bHidden)
88     Записывает в Pin->PinFriendlyName значение Node.RelaxationSpeedScaleInputProcessor.GetFriendlyName(Pin->PinFriendlyName)
```

<a id="sym-998429"></a>

## UAnimGraphNode_Trail::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_Trail.cpp, строка 93 · function

```
void UAnimGraphNode_Trail::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 93–120

```
95 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
98 Если ((PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bMapRange)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputRange, Min)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputRange, Max)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, Scale)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, Bias)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bClampResult)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, ClampMin)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, ClampMax)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bInterpResult)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, InterpSpeedIncreasing)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, InterpSpeedDecreasing)))
110   Вызывает ReconstructNode()
113 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_Trail, ChainLength) || PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_Trail, TrailBone))
116   Вызывает Node.EnsureChainSize()
119 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-998430"></a>

## UAnimGraphNode_Trail::OnNodeSelected

Source/Editor/AnimGraph/Private/AnimGraphNode_Trail.cpp, строка 124 · function

```
void UAnimGraphNode_Trail::OnNodeSelected(bool bInIsSelected,class FEditorModeTools & InModeTools,struct FAnimNode_Base * InRuntimeNode)
```

AST · строки 124–131

```
126 Если (InRuntimeNode)
128   Записывает в ((FAnimNode_Trail*)InRuntimeNode)->bEditorDebugEnabled значение bInIsSelected
129   Вызывает UAnimGraphNode_Base::OnNodeSelected(bInIsSelected, InModeTools, InRuntimeNode)
```

<a id="sym-998431"></a>

## UAnimGraphNode_Trail::Draw

Source/Editor/AnimGraph/Private/AnimGraphNode_Trail.cpp, строка 132 · function

```
void UAnimGraphNode_Trail::Draw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * PreviewSkelMeshComp) const
```

AST · строки 132–154

```
136 Если (Node.bLimitRotation && Node.ChainLength > 1 && PreviewSkelMeshComp->GetSkeletalMeshAsset())
138   Объявляет — TArray<FName> TrailBoneList;
139   Вызывает TrailBoneList.Reset(Node.ChainLength)
140   Вызывает TrailBoneList.AddDefaulted(Node.ChainLength)
141   Объявляет — int32 CurrentIndex = Node.ChainLength - 1;
142   Записывает в TrailBoneList[CurrentIndex] значение Node.TrailBone.BoneName
143   Объявляет — FName CurrentName = Node.TrailBone.BoneName;
144   Объявляет — const FReferenceSkeleton& RefSkeleton = PreviewSkelMeshComp->GetSkeletalMeshAsset()->GetRefSkeleton();
145   Цикл с условием — while (--CurrentIndex >= 0 && CurrentName != NAME_None)
147     Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(RefSkeleton.FindBoneIndex(CurrentName));
148     Записывает в TrailBoneList[CurrentIndex] значение RefSkeleton.GetBoneName(ParentIndex)
149     Записывает в CurrentName значение TrailBoneList[CurrentIndex]
152   Вызывает DrawAngularLimits(PDI, PreviewSkelMeshComp, Node, TrailBoneList)
```

<a id="sym-998432"></a>

## UAnimGraphNode_Trail::DrawAngularLimits

Source/Editor/AnimGraph/Private/AnimGraphNode_Trail.cpp, строка 156 · function

```
void UAnimGraphNode_Trail::DrawAngularLimits(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * SkelMeshComp,const FAnimNode_Trail & NodeToVisualize,const TArray<FName> & TrailBoneList) const
```

AST · строки 156–188

```
158 Цикл — for (int32 Index = 0; Index < NodeToVisualize.RotationLimits.Num(); ++Index)
160   Объявляет — const FRotationLimit& AngularRangeLimit = NodeToVisualize.RotationLimits[Index];
161   Объявляет — const int32 BoneIndex = SkelMeshComp->GetBoneIndex(TrailBoneList[Index]);
162   Если (BoneIndex != INDEX_NONE)
164     Объявляет — FTransform JointTransform = SkelMeshComp->GetBoneTransform(BoneIndex);
166     Объявляет — FVector XAxis = JointTransform.GetUnitAxis(EAxis::X);
167     Объявляет — FVector YAxis = JointTransform.GetUnitAxis(EAxis::Y);
168     Объявляет — FVector ZAxis = JointTransform.GetUnitAxis(EAxis::Z);
170     Объявляет — const FVector& MinAngles = AngularRangeLimit.LimitMin;
171     Объявляет — const FVector& MaxAngles = AngularRangeLimit.LimitMax;
172     Объявляет — FVector AngleRange = MaxAngles - MinAngles;
173     Объявляет — FVector Middle = MinAngles + AngleRange * 0.5f;
175     Объявляет — FTransform XAxisConeTM(YAxis, XAxis ^ YAxis, XAxis, JointTransform.GetTranslation());
176     Вызывает XAxisConeTM.SetRotation(FQuat(XAxis, FMath::DegreesToRadians(-Middle.X)) * XAxisConeTM.GetRotation())
177     Вызывает DrawCone(PDI, FScaleMatrix(30.0f) * XAxisConeTM.ToMatrixWithScale(), static_cast<float>(FMath::DegreesToRadians(AngleRange.X / 2.0)), 0.0f, 24, false, FLinearColor::Red, GEngine->ConstraintLimitMaterialX->GetRenderProxy(), SDPG_World)
179     Объявляет — FTransform YAxisConeTM(ZAxis, YAxis ^ ZAxis, YAxis, JointTransform.GetTranslation());
180     Вызывает YAxisConeTM.SetRotation(FQuat(YAxis, FMath::DegreesToRadians(Middle.Y)) * YAxisConeTM.GetRotation())
181     Вызывает DrawCone(PDI, FScaleMatrix(30.0f) * YAxisConeTM.ToMatrixWithScale(), static_cast<float>(FMath::DegreesToRadians(AngleRange.Y / 2.0)), 0.0f, 24, false, FLinearColor::Green, GEngine->ConstraintLimitMaterialY->GetRenderProxy(), SDPG_World)
183     Объявляет — FTransform ZAxisConeTM(XAxis, ZAxis ^ XAxis, ZAxis, JointTransform.GetTranslation());
184     Вызывает ZAxisConeTM.SetRotation(FQuat(ZAxis, FMath::DegreesToRadians(Middle.Z)) * ZAxisConeTM.GetRotation())
185     Вызывает DrawCone(PDI, FScaleMatrix(30.0f) * ZAxisConeTM.ToMatrixWithScale(), static_cast<float>(FMath::DegreesToRadians(AngleRange.Z / 2.0)), 0.0f, 24, false, FLinearColor::Blue, GEngine->ConstraintLimitMaterialZ->GetRenderProxy(), SDPG_World)
```

<a id="sym-998433"></a>

## UAnimGraphNode_TransitionPoseEvaluator::UAnimGraphNode_TransitionPoseEvaluator

Source/Editor/AnimGraph/Private/AnimGraphNode_TransitionPoseEvaluator.cpp, строка 20 · function

```
UAnimGraphNode_TransitionPoseEvaluator::UAnimGraphNode_TransitionPoseEvaluator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–23

```
21 Инициализирует — : Super(ObjectInitializer)
22 Пустое тело функции.
```

<a id="sym-998434"></a>

## UAnimGraphNode_TransitionPoseEvaluator::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_TransitionPoseEvaluator.cpp, строка 25 · function

```
FLinearColor UAnimGraphNode_TransitionPoseEvaluator::GetNodeTitleColor() const
```

Возвращает результат FColor с аргументами 200, 100, 100. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FColor(200, 100, 100)
```

<a id="sym-998435"></a>

## UAnimGraphNode_TransitionPoseEvaluator::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_TransitionPoseEvaluator.cpp, строка 30 · function

```
FText UAnimGraphNode_TransitionPoseEvaluator::GetTooltipText() const
```

AST · строки 30–33

```
32 Возвращает (Node.DataSource == EEvaluatorDataSource::EDS_DestinationPose) ? LOCTEXT("GetDestinationStatePose_Tooltip", "Evaluates and returns the pose generated by the destination state of this transition") : LOCTEXT("GetSourceStatePose_Tooltip", "Evaluates and returns the pose generated by the setup prior to this transition firing")
```

<a id="sym-998436"></a>

## UAnimGraphNode_TransitionPoseEvaluator::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_TransitionPoseEvaluator.cpp, строка 35 · function

```
FText UAnimGraphNode_TransitionPoseEvaluator::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 35–43

```
37 Если (TitleType == ENodeTitleType::FullTitle)
39   Возвращает (Node.DataSource == EEvaluatorDataSource::EDS_DestinationPose) ? LOCTEXT("GetDestinationStatePose", "Get Destination State Pose") : LOCTEXT("GetSourceStatePose", "Get Source State Pose")
42 Возвращает LOCTEXT("InputPoseEvaluator", "Input Pose Evaluator")
```

<a id="sym-998437"></a>

## UAnimGraphNode_TransitionPoseEvaluator::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_TransitionPoseEvaluator.cpp, строка 45 · function

```
void UAnimGraphNode_TransitionPoseEvaluator::ValidateAnimNodeDuringCompilation(class USkeleton * ForSkeleton,class FCompilerResultsLog & MessageLog)
```

AST · строки 45–53

```
47 Если ((Node.EvaluatorMode != EEvaluatorMode::EM_Standard) && Node.FramesToCachePose < 1)
49   Вызывает MessageLog.Error(TEXT("@@ is set to a mode that caches the pose, but frames to cache is less then 1."), this)
52 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
```

<a id="sym-998438"></a>

## UAnimGraphNode_TransitionPoseEvaluator::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_TransitionPoseEvaluator.cpp, строка 55 · function

```
FText UAnimGraphNode_TransitionPoseEvaluator::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "InputPoseEvaluatorCategory", "Animation|State Machines". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает LOCTEXT("InputPoseEvaluatorCategory", "Animation|State Machines")
```

<a id="sym-998439"></a>

## UAnimGraphNode_TransitionPoseEvaluator::CanUserDeleteNode

Source/Editor/AnimGraph/Private/AnimGraphNode_TransitionPoseEvaluator.cpp, строка 60 · function

```
bool UAnimGraphNode_TransitionPoseEvaluator::CanUserDeleteNode() const
```

AST · строки 60–64

```
63 Возвращает !(GetGraph()->IsA(UAnimationCustomTransitionGraph::StaticClass()))
```

<a id="sym-998440"></a>

## UAnimGraphNode_TransitionPoseEvaluator::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_TransitionPoseEvaluator.cpp, строка 66 · function

```
void UAnimGraphNode_TransitionPoseEvaluator::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 66–69

```
67 Пустое тело функции.
```

<a id="sym-998441"></a>

## UAnimGraphNode_TransitionPoseEvaluator::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_TransitionPoseEvaluator.cpp, строка 71 · function

```
void UAnimGraphNode_TransitionPoseEvaluator::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 71–86

```
73 Вызывает Super::CustomizeDetails(DetailBuilder)
75 Объявляет — IDetailCategoryBuilder& PoseCategory = DetailBuilder.EditCategory("Pose", LOCTEXT("PoseCategoryName", "Pose"));
77 Объявляет — FString CacheFramesPropertyName = FString::Printf(TEXT("Node.%s"), GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TransitionPoseEvaluator, FramesToCachePose));
78 Объявляет — TSharedPtr<IPropertyHandle> FramesToCachePoseProperty = DetailBuilder.GetProperty(*CacheFramesPropertyName, GetClass());
81 Вызывает FramesToCachePoseProperty->MarkHiddenByCustomization()
84 Объявляет — TAttribute<EVisibility> VisibilityAttr = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&UAnimGraphNode_TransitionPoseEvaluator::GetCacheFramesVisibility, &DetailBuilder));
85 Вызывает PoseCategory.AddProperty(FramesToCachePoseProperty).Visibility(VisibilityAttr)
```

<a id="sym-998442"></a>

## UAnimGraphNode_TransitionPoseEvaluator::GetCacheFramesVisibility

Source/Editor/AnimGraph/Private/AnimGraphNode_TransitionPoseEvaluator.cpp, строка 88 · function

```
EVisibility UAnimGraphNode_TransitionPoseEvaluator::GetCacheFramesVisibility(IDetailLayoutBuilder * DetailLayoutBuilder)
```

AST · строки 88–103

```
90 Объявляет — const TArray< TWeakObjectPtr<UObject> >& SelectedObjectsList = DetailLayoutBuilder->GetSelectedObjects();
91 Перебор — for(TWeakObjectPtr<UObject> Object : SelectedObjectsList)
93   Если (UAnimGraphNode_TransitionPoseEvaluator* TransitionPoseEvaluator = Cast<UAnimGraphNode_TransitionPoseEvaluator>(Object.Get()))
95     Если (TransitionPoseEvaluator->Node.EvaluatorMode == EEvaluatorMode::EM_DelayedFreeze)
97       Возвращает EVisibility::Visible
102 Возвращает EVisibility::Hidden
```

<a id="sym-998443"></a>

## UAnimGraphNode_TransitionPoseEvaluator::GetOutputLinkAttributes

Source/Editor/AnimGraph/Private/AnimGraphNode_TransitionPoseEvaluator.cpp, строка 105 · function

```
void UAnimGraphNode_TransitionPoseEvaluator::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

AST · строки 105–109

```
107 Вызывает OutAttributes.Add(UE::Anim::FAttributes::Curves)
108 Вызывает OutAttributes.Add(UE::Anim::FAttributes::Attributes)
```

<a id="sym-998444"></a>

## UAnimGraphNode_TransitionResult::UAnimGraphNode_TransitionResult

Source/Editor/AnimGraph/Private/AnimGraphNode_TransitionResult.cpp, строка 15 · function

```
UAnimGraphNode_TransitionResult::UAnimGraphNode_TransitionResult(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-998445"></a>

## UAnimGraphNode_TransitionResult::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_TransitionResult.cpp, строка 20 · function

```
FLinearColor UAnimGraphNode_TransitionResult::GetNodeTitleColor() const
```

AST · строки 20–23

```
22 Возвращает GetDefault<UGraphEditorSettings>()->ResultNodeTitleColor
```

<a id="sym-998446"></a>

## UAnimGraphNode_TransitionResult::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_TransitionResult.cpp, строка 25 · function

```
FText UAnimGraphNode_TransitionResult::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "TransitionResultTooltip", "This expression is evaluated to determine if the state transition can be taken". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("TransitionResultTooltip", "This expression is evaluated to determine if the state transition can be taken")
```

<a id="sym-998447"></a>

## UAnimGraphNode_TransitionResult::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_TransitionResult.cpp, строка 30 · function

```
FText UAnimGraphNode_TransitionResult::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "Result", "Result". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("Result", "Result")
```

<a id="sym-998448"></a>

## UAnimGraphNode_TransitionResult::ShowVisualWarning

Source/Editor/AnimGraph/Private/AnimGraphNode_TransitionResult.cpp, строка 35 · function

```
bool UAnimGraphNode_TransitionResult::ShowVisualWarning() const
```

AST · строки 35–57

```
37 Объявляет — UObject * Outer = GetOuter();
38 Цикл с условием — while (Outer != nullptr)
40   Если (UAnimStateTransitionNode* AnimStateTransitionNode = Cast<UAnimStateTransitionNode>(Outer))
43     Если (AnimStateTransitionNode->bAutomaticRuleBasedOnSequencePlayerInState)
45       Объявляет — UEdGraphPin* CanExecPin = FindPin(TEXT("bCanEnterTransition"));
46       Если (CanExecPin != nullptr && CanExecPin->LinkedTo.Num() > 0)
48         Возвращает true
51     Выходит из ближайшего цикла или switch — break;
53   Записывает в Outer значение Outer->GetOuter()
56 Возвращает false
```

<a id="sym-998449"></a>

## UAnimGraphNode_TransitionResult::GetVisualWarningTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_TransitionResult.cpp, строка 59 · function

```
FText UAnimGraphNode_TransitionResult::GetVisualWarningTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "TransitionResult_VisualWarning", "Warning : Automatic Rule Based Transition will override graph exit rule.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает LOCTEXT("TransitionResult_VisualWarning", "Warning : Automatic Rule Based Transition will override graph exit rule.")
```

<a id="sym-998450"></a>

## UAnimGraphNode_TransitionResult::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_TransitionResult.cpp, строка 64 · function

```
void UAnimGraphNode_TransitionResult::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 64–67

```
65 Пустое тело функции.
```

<a id="sym-998451"></a>

## UAnimGraphNode_TwistCorrectiveNode::UAnimGraphNode_TwistCorrectiveNode

Source/Editor/AnimGraph/Private/AnimGraphNode_TwistCorrectiveNode.cpp, строка 10 · function

```
UAnimGraphNode_TwistCorrectiveNode::UAnimGraphNode_TwistCorrectiveNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — :Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-998452"></a>

## UAnimGraphNode_TwistCorrectiveNode::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_TwistCorrectiveNode.cpp, строка 16 · function

```
FText UAnimGraphNode_TwistCorrectiveNode::GetTooltipText() const
```

AST · строки 16–19

```
18 Возвращает LOCTEXT("UAnimGraphNode_TwistCorrectiveNode_ToolTip", "Drives curve value (of usually morph target) using the transform of delta angle between base and twist frame to the direction of twist plane. ")
```

<a id="sym-998453"></a>

## UAnimGraphNode_TwistCorrectiveNode::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_TwistCorrectiveNode.cpp, строка 21 · function

```
FText UAnimGraphNode_TwistCorrectiveNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 21–40

```
23 Если ((Node.BaseFrame.Bone.BoneName == NAME_None) && (Node.TwistFrame.Bone.BoneName == NAME_None) && ((TitleType == ENodeTitleType::ListView) || (TitleType == ENodeTitleType::MenuTitle)))
26   Возвращает GetControllerDescription()
28 Иначе
30   Объявляет — FText FormattedText;
32   Объявляет — FFormatNamedArguments Args;
33   Вызывает Args.Add(TEXT("BaseBone"), FText::FromName(Node.BaseFrame.Bone.BoneName))
34   Вызывает Args.Add(TEXT("TwistBone"), FText::FromName(Node.TwistFrame.Bone.BoneName))
35   Вызывает Args.Add(TEXT("CurveName"), FText::FromName(Node.CurveName))
37   Записывает в FormattedText значение FText::Format(LOCTEXT("AnimGraphNode_TwistCorrectiveNode_Title", "Twist {CurveName} = {BaseBone}:{TwistBone} "), Args)
38   Возвращает FormattedText
```

<a id="sym-998454"></a>

## UAnimGraphNode_TwistCorrectiveNode::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_TwistCorrectiveNode.cpp, строка 42 · function

```
FText UAnimGraphNode_TwistCorrectiveNode::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "TwistCorrectiveNode", "Twist Corrective Node". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает LOCTEXT("TwistCorrectiveNode", "Twist Corrective Node")
```

<a id="sym-998455"></a>

## UAnimGraphNode_TwistCorrectiveNode::ValidateAnimNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_TwistCorrectiveNode.cpp, строка 47 · function

```
void UAnimGraphNode_TwistCorrectiveNode::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

AST · строки 47–55

```
49 Если (Node.CurveName == NAME_None)
51   Вызывает MessageLog.Warning(TEXT("@@ has missing Curve Name."), this)
54 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
```

<a id="sym-998456"></a>

## FTwoBoneIKDelegate::UpdateLocationSpace

Source/Editor/AnimGraph/Private/AnimGraphNode_TwoBoneIK.cpp, строка 27 · function

```
void FTwoBoneIKDelegate::UpdateLocationSpace(class IDetailLayoutBuilder * DetailBuilder)
```

AST · строки 27–33

```
29 Если (DetailBuilder)
31   Вызывает DetailBuilder->ForceRefreshDetails()
```

<a id="sym-998457"></a>

## UAnimGraphNode_TwoBoneIK::UAnimGraphNode_TwoBoneIK

Source/Editor/AnimGraph/Private/AnimGraphNode_TwoBoneIK.cpp, строка 42 · function

```
UAnimGraphNode_TwoBoneIK::UAnimGraphNode_TwoBoneIK(const FObjectInitializer & ObjectInitializer)
```

AST · строки 42–45

```
43 Инициализирует — : Super(ObjectInitializer)
44 Пустое тело функции.
```

<a id="sym-998458"></a>

## UAnimGraphNode_TwoBoneIK::GetControllerDescription

Source/Editor/AnimGraph/Private/AnimGraphNode_TwoBoneIK.cpp, строка 47 · function

```
FText UAnimGraphNode_TwoBoneIK::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "TwoBoneIK", "Two Bone IK". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает LOCTEXT("TwoBoneIK", "Two Bone IK")
```

<a id="sym-998459"></a>

## UAnimGraphNode_TwoBoneIK::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_TwoBoneIK.cpp, строка 52 · function

```
FText UAnimGraphNode_TwoBoneIK::GetTooltipText() const
```

AST · строки 52–55

```
54 Возвращает LOCTEXT("AnimGraphNode_TwoBoneIK_Tooltip", "The Two Bone IK control applies an inverse kinematic (IK) solver to a 3-joint chain, such as the limbs of a character.")
```

<a id="sym-998460"></a>

## UAnimGraphNode_TwoBoneIK::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_TwoBoneIK.cpp, строка 57 · function

```
FText UAnimGraphNode_TwoBoneIK::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 57–82

```
59 Если ((TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle) && (Node.IKBone.BoneName == NAME_None))
61   Возвращает GetControllerDescription()
65 Иначе
67   Объявляет — FFormatNamedArguments Args;
68   Вызывает Args.Add(TEXT("ControllerDescription"), GetControllerDescription())
69   Вызывает Args.Add(TEXT("BoneName"), FText::FromName(Node.IKBone.BoneName))
72   Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
74     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_IKBone_ListTitle", "{ControllerDescription} - Bone: {BoneName}"), Args), this)
76   Иначе
78     Вызывает CachedNodeTitles.SetCachedTitle(TitleType, FText::Format(LOCTEXT("AnimGraphNode_IKBone_Title", "{ControllerDescription}\nBone: {BoneName}"), Args), this)
81 Возвращает CachedNodeTitles[TitleType]
```

<a id="sym-998461"></a>

## UAnimGraphNode_TwoBoneIK::CopyNodeDataToPreviewNode

Source/Editor/AnimGraph/Private/AnimGraphNode_TwoBoneIK.cpp, строка 84 · function

```
void UAnimGraphNode_TwoBoneIK::CopyNodeDataToPreviewNode(FAnimNode_Base * InPreviewNode)
```

AST · строки 84–91

```
86 Объявляет — FAnimNode_TwoBoneIK* TwoBoneIK = static_cast<FAnimNode_TwoBoneIK*>(InPreviewNode);
89 Записывает в TwoBoneIK->EffectorLocation значение Node.EffectorLocation
90 Записывает в TwoBoneIK->JointTargetLocation значение Node.JointTargetLocation
```

<a id="sym-998462"></a>

## UAnimGraphNode_TwoBoneIK::CopyPinDefaultsToNodeData

Source/Editor/AnimGraph/Private/AnimGraphNode_TwoBoneIK.cpp, строка 93 · function

```
void UAnimGraphNode_TwoBoneIK::CopyPinDefaultsToNodeData(UEdGraphPin * InPin)
```

AST · строки 93–103

```
95 Если (InPin->GetName() == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TwoBoneIK, EffectorLocation))
97   Вызывает GetDefaultValue(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TwoBoneIK, EffectorLocation), Node.EffectorLocation)
99 Иначе
99   Если (InPin->GetName() == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TwoBoneIK, JointTargetLocation))
101     Вызывает GetDefaultValue(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TwoBoneIK, JointTargetLocation), Node.JointTargetLocation)
```

<a id="sym-998463"></a>

## UAnimGraphNode_TwoBoneIK::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_TwoBoneIK.cpp, строка 105 · function

```
void UAnimGraphNode_TwoBoneIK::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 105–179

```
107 Вызывает Super::CustomizeDetails(DetailBuilder)
110 Если (!TwoBoneIKDelegate.IsValid())
112   Записывает в TwoBoneIKDelegate значение MakeShareable(new FTwoBoneIKDelegate())
116 Объявляет — const FString EffectorLocationSpace = FString::Printf(TEXT("Node.%s"), GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TwoBoneIK, EffectorLocationSpace));
117 Объявляет — const FString JointTargetLocationSpace = FString::Printf(TEXT("Node.%s"), GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TwoBoneIK, JointTargetLocationSpace));
119 Объявляет — IDetailCategoryBuilder& IKCategory = DetailBuilder.EditCategory("IK");
120 Объявляет — IDetailCategoryBuilder& EffectorCategory = DetailBuilder.EditCategory("Effector");
121 Объявляет — IDetailCategoryBuilder& JointCategory = DetailBuilder.EditCategory("JointTarget");
123 Объявляет — TSharedRef<IPropertyHandle> EffectorLocHandle = DetailBuilder.GetProperty(*EffectorLocationSpace, GetClass());
124 Если (EffectorLocHandle->IsValidHandle())
126   Вызывает EffectorCategory.AddProperty(EffectorLocHandle)
128   Объявляет — FSimpleDelegate UpdateEffectorSpaceDelegate = FSimpleDelegate::CreateSP(TwoBoneIKDelegate.Get(), &FTwoBoneIKDelegate::UpdateLocationSpace, &DetailBuilder);
129   Вызывает EffectorLocHandle->SetOnPropertyValueChanged(UpdateEffectorSpaceDelegate)
132 Объявляет — TSharedRef<IPropertyHandle> JointTragetLocHandle = DetailBuilder.GetProperty(*JointTargetLocationSpace, GetClass());
133 Если (JointTragetLocHandle->IsValidHandle())
135   Вызывает JointCategory.AddProperty(JointTragetLocHandle)
136   Объявляет — FSimpleDelegate UpdateJointSpaceDelegate = FSimpleDelegate::CreateSP(TwoBoneIKDelegate.Get(), &FTwoBoneIKDelegate::UpdateLocationSpace, &DetailBuilder);
137   Вызывает JointTragetLocHandle->SetOnPropertyValueChanged(UpdateJointSpaceDelegate)
140 Объявляет — EBoneControlSpace Space = Node.EffectorLocationSpace;
141 Объявляет — const FString TakeRotationPropName = FString::Printf(TEXT("Node.%s"), GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TwoBoneIK, bTakeRotationFromEffectorSpace));
142 Объявляет — const FString EffectorTargetName = FString::Printf(TEXT("Node.%s"), GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TwoBoneIK, EffectorTarget));
143 Объявляет — const FString EffectorLocationPropName = FString::Printf(TEXT("Node.%s"), GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TwoBoneIK, EffectorLocation));
145 Если (Space == BCS_BoneSpace || Space == BCS_ParentBoneSpace)
147   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle;
148   Записывает в PropertyHandle значение DetailBuilder.GetProperty(*TakeRotationPropName, GetClass())
149   Вызывает EffectorCategory.AddProperty(PropertyHandle)
150   Записывает в PropertyHandle значение DetailBuilder.GetProperty(*EffectorTargetName, GetClass())
151   Вызывает EffectorCategory.AddProperty(PropertyHandle)
153 Иначе
155   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = DetailBuilder.GetProperty(*EffectorLocationPropName, GetClass());
156   Вызывает DetailBuilder.HideProperty(PropertyHandle)
157   Записывает в PropertyHandle значение DetailBuilder.GetProperty(*TakeRotationPropName, GetClass())
158   Вызывает DetailBuilder.HideProperty(PropertyHandle)
159   Записывает в PropertyHandle значение DetailBuilder.GetProperty(*EffectorTargetName, GetClass())
160   Вызывает DetailBuilder.HideProperty(PropertyHandle)
163 Записывает в Space значение Node.JointTargetLocationSpace
164 Объявляет — bool bPinVisibilityChanged = false;
165 Объявляет — const FString JointTargetName = FString::Printf(TEXT("Node.%s"), GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TwoBoneIK, JointTarget));
166 Объявляет — const FString JointTargetLocation = FString::Printf(TEXT("Node.%s"), GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TwoBoneIK, JointTargetLocation));
168 Если (Space == BCS_BoneSpace || Space == BCS_ParentBoneSpace)
170   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle;
171   Записывает в PropertyHandle значение DetailBuilder.GetProperty(*JointTargetName, GetClass())
172   Вызывает JointCategory.AddProperty(PropertyHandle)
174 Иначе
176   Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = DetailBuilder.GetProperty(*JointTargetName, GetClass());
177   Вызывает DetailBuilder.HideProperty(PropertyHandle)
```

<a id="sym-998464"></a>

## UAnimGraphNode_TwoBoneIK::GetEditorMode

Source/Editor/AnimGraph/Private/AnimGraphNode_TwoBoneIK.cpp, строка 181 · function

```
FEditorModeID UAnimGraphNode_TwoBoneIK::GetEditorMode() const
```

AST · строки 181–184

```
183 Возвращает AnimNodeEditModes::TwoBoneIK
```

<a id="sym-998465"></a>

## UAnimGraphNode_TwoBoneIK::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_TwoBoneIK.cpp, строка 186 · function

```
void UAnimGraphNode_TwoBoneIK::Serialize(FArchive & Ar)
```

AST · строки 186–219

```
188 Вызывает Super::Serialize(Ar)
190 Вызывает Ar.UsingCustomVersion(FAnimationCustomVersion::GUID)
192 Объявляет — const int32 CustomAnimVersion = Ar.CustomVer(FAnimationCustomVersion::GUID);
194 Если (CustomAnimVersion < FAnimationCustomVersion::RenamedStretchLimits)
197   Записывает в Node.StartStretchRatio значение Node.StretchLimits_DEPRECATED.X
198   Записывает в Node.MaxStretchScale значение Node.StretchLimits_DEPRECATED.Y
201 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
202 Если (Ar.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::RenameNoTwistToAllowTwistInTwoBoneIK)
204   Записывает в Node.bAllowTwist значение !Node.bNoTwist_DEPRECATED
207 Если (CustomAnimVersion < FAnimationCustomVersion::ConvertIKToSupportBoneSocketTarget)
209   Если (Node.EffectorSpaceBoneName_DEPRECATED != NAME_None)
211     Записывает в Node.EffectorTarget значение FBoneSocketTarget(Node.EffectorSpaceBoneName_DEPRECATED)
214   Если (Node.JointTargetSpaceBoneName_DEPRECATED != NAME_None)
216     Записывает в Node.JointTarget значение FBoneSocketTarget(Node.JointTargetSpaceBoneName_DEPRECATED)
```

<a id="sym-998466"></a>

## UAnimGraphNode_TwoBoneIK::Draw

Source/Editor/AnimGraph/Private/AnimGraphNode_TwoBoneIK.cpp, строка 221 · function

```
void UAnimGraphNode_TwoBoneIK::Draw(FPrimitiveDrawInterface * PDI,USkeletalMeshComponent * SkelMeshComp) const
```

AST · строки 221–230

```
223 Если (bEnableDebugDraw && SkelMeshComp)
225   Если (FAnimNode_TwoBoneIK* ActiveNode = GetActiveInstanceNode<FAnimNode_TwoBoneIK>(SkelMeshComp->GetAnimInstance()))
227     Вызывает ActiveNode->ConditionalDebugDraw(PDI, SkelMeshComp)
```

<a id="sym-998467"></a>

## UAnimGraphNode_TwoWayBlend::UAnimGraphNode_TwoWayBlend

Source/Editor/AnimGraph/Private/AnimGraphNode_TwoWayBlend.cpp, строка 16 · function

```
UAnimGraphNode_TwoWayBlend::UAnimGraphNode_TwoWayBlend(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-998468"></a>

## UAnimGraphNode_TwoWayBlend::GetMenuCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_TwoWayBlend.cpp, строка 21 · function

```
FText UAnimGraphNode_TwoWayBlend::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "TwoWayBlendCategory", "Animation|Blends". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("TwoWayBlendCategory", "Animation|Blends")
```

<a id="sym-998469"></a>

## UAnimGraphNode_TwoWayBlend::Serialize

Source/Editor/AnimGraph/Private/AnimGraphNode_TwoWayBlend.cpp, строка 26 · function

```
void UAnimGraphNode_TwoWayBlend::Serialize(FArchive & Ar)
```

AST · строки 26–42

```
29 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
30 Если (Ar.IsLoading())
32   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
33   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
37     Записывает в BlendNode.AlphaBoolBlend.BlendOption значение EAlphaBlendOption::Linear
41 Вызывает Super::Serialize(Ar)
```

<a id="sym-998470"></a>

## UAnimGraphNode_TwoWayBlend::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimGraphNode_TwoWayBlend.cpp, строка 44 · function

```
FLinearColor UAnimGraphNode_TwoWayBlend::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.75f, 0.75f, 0.75f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает FLinearColor(0.75f, 0.75f, 0.75f)
```

<a id="sym-998471"></a>

## UAnimGraphNode_TwoWayBlend::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_TwoWayBlend.cpp, строка 49 · function

```
FText UAnimGraphNode_TwoWayBlend::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "TwoWayBlendTooltip", "Blend two poses together". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает LOCTEXT("TwoWayBlendTooltip", "Blend two poses together")
```

<a id="sym-998472"></a>

## UAnimGraphNode_TwoWayBlend::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_TwoWayBlend.cpp, строка 54 · function

```
FText UAnimGraphNode_TwoWayBlend::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "TwoWayBlend", "Two Way Blend". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает LOCTEXT("TwoWayBlend", "Two Way Blend")
```

<a id="sym-998473"></a>

## UAnimGraphNode_TwoWayBlend::CustomizePinData

Source/Editor/AnimGraph/Private/AnimGraphNode_TwoWayBlend.cpp, строка 59 · function

```
void UAnimGraphNode_TwoWayBlend::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex) const
```

AST · строки 59–87

```
61 Вызывает Super::CustomizePinData(Pin, SourcePropertyName, ArrayIndex)
63 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TwoWayBlend, Alpha))
65   Записывает в Pin->bHidden значение (BlendNode.AlphaInputType != EAnimAlphaInputType::Float)
67   Если (!Pin->bHidden)
69     Записывает в Pin->PinFriendlyName значение BlendNode.AlphaScaleBias.GetFriendlyName(BlendNode.AlphaScaleBiasClamp.GetFriendlyName(Pin->PinFriendlyName))
73 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TwoWayBlend, bAlphaBoolEnabled))
75   Записывает в Pin->bHidden значение (BlendNode.AlphaInputType != EAnimAlphaInputType::Bool)
78 Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TwoWayBlend, AlphaCurveName))
80   Записывает в Pin->bHidden значение (BlendNode.AlphaInputType != EAnimAlphaInputType::Curve)
82   Если (!Pin->bHidden)
84     Записывает в Pin->PinFriendlyName значение BlendNode.AlphaScaleBiasClamp.GetFriendlyName(Pin->PinFriendlyName)
```

<a id="sym-998474"></a>

## UAnimGraphNode_TwoWayBlend::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphNode_TwoWayBlend.cpp, строка 89 · function

```
void UAnimGraphNode_TwoWayBlend::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 89–151

```
91 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
94 Если ((PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TwoWayBlend, AlphaScaleBias)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bMapRange)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputRange, Min)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputRange, Max)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, Scale)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, Bias)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bClampResult)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, ClampMin)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, ClampMax)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, bInterpResult)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, InterpSpeedIncreasing)) || (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FInputScaleBiasClamp, InterpSpeedDecreasing)))
107   Вызывает ReconstructNode()
110 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TwoWayBlend, AlphaInputType))
112   Объявляет — FScopedTransaction Transaction(LOCTEXT("ChangeAlphaInputType", "Change Alpha Input Type"));
113   Вызывает Modify()
116   Цикл — for (int32 PinIndex = 0; PinIndex < Pins.Num(); ++PinIndex)
118     Объявляет — UEdGraphPin* Pin = Pins[PinIndex];
119     Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TwoWayBlend, Alpha))
121       Если (BlendNode.AlphaInputType != EAnimAlphaInputType::Float)
123         Вызывает Pin->BreakAllPinLinks()
124         Вызывает RemoveBindings(Pin->PinName)
127     Иначе
127       Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TwoWayBlend, bAlphaBoolEnabled))
129         Если (BlendNode.AlphaInputType != EAnimAlphaInputType::Bool)
131           Вызывает Pin->BreakAllPinLinks()
132           Вызывает RemoveBindings(Pin->PinName)
135       Иначе
135         Если (Pin->PinName == GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_TwoWayBlend, AlphaCurveName))
137           Если (BlendNode.AlphaInputType != EAnimAlphaInputType::Curve)
139             Вызывает Pin->BreakAllPinLinks()
140             Вызывает RemoveBindings(Pin->PinName)
145   Вызывает ReconstructNode()
147   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
150 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-998475"></a>

## UAnimGraphNode_TwoWayBlend::CustomizeDetails

Source/Editor/AnimGraph/Private/AnimGraphNode_TwoWayBlend.cpp, строка 153 · function

```
void UAnimGraphNode_TwoWayBlend::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 153–181

```
155 Вызывает Super::CustomizeDetails(DetailBuilder)
157 Объявляет — TSharedRef<IPropertyHandle> NodeHandle = DetailBuilder.GetProperty(FName(TEXT("BlendNode")), GetClass());
159 Если (BlendNode.AlphaInputType != EAnimAlphaInputType::Bool)
161   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_TwoWayBlend, bAlphaBoolEnabled)))
162   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_TwoWayBlend, AlphaBoolBlend)))
165 Если (BlendNode.AlphaInputType != EAnimAlphaInputType::Float)
167   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_TwoWayBlend, Alpha)))
168   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_TwoWayBlend, AlphaScaleBias)))
171 Если (BlendNode.AlphaInputType != EAnimAlphaInputType::Curve)
173   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_TwoWayBlend, AlphaCurveName)))
176 Если ((BlendNode.AlphaInputType != EAnimAlphaInputType::Float) && (BlendNode.AlphaInputType != EAnimAlphaInputType::Curve))
179   Вызывает DetailBuilder.HideProperty(NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAnimNode_TwoWayBlend, AlphaScaleBiasClamp)))
```

<a id="sym-998476"></a>

## UAnimGraphNode_UseCachedPose::UAnimGraphNode_UseCachedPose

Source/Editor/AnimGraph/Private/AnimGraphNode_UseCachedPose.cpp, строка 23 · function

```
UAnimGraphNode_UseCachedPose::UAnimGraphNode_UseCachedPose(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–26

```
24 Инициализирует — : Super(ObjectInitializer)
25 Пустое тело функции.
```

<a id="sym-998477"></a>

## UAnimGraphNode_UseCachedPose::EarlyValidation

Source/Editor/AnimGraph/Private/AnimGraphNode_UseCachedPose.cpp, строка 28 · function

```
void UAnimGraphNode_UseCachedPose::EarlyValidation(class FCompilerResultsLog & MessageLog) const
```

AST · строки 28–76

```
30 Вызывает Super::EarlyValidation(MessageLog)
32 Объявляет — bool bRefreshSavCachedPoseNode = true;
35 Если (SaveCachedPoseNode.IsValid())
38   Вызывает check(SaveCachedPoseNode->Pins.Num())
41   Если (SaveCachedPoseNode->Pins[0]->LinkedTo.Num())
44     Записывает в bRefreshSavCachedPoseNode значение false
49 Если (bRefreshSavCachedPoseNode && !NameOfCache.IsEmpty())
51   Объявляет — UBlueprint* GraphBlueprint = FBlueprintEditorUtils::FindBlueprintForGraph(GetGraph());
52   Вызывает check(GraphBlueprint)
54   Объявляет — TArray<UEdGraph*> AllGraphs;
55   Вызывает GraphBlueprint->GetAllGraphs(AllGraphs)
57   Перебор — for(UEdGraph* Graph : AllGraphs)
60     Объявляет — TArray<UAnimGraphNode_SaveCachedPose*> CachedPoseNodes;
61     Вызывает Graph->GetNodesOfClass(CachedPoseNodes)
64     Цикл — for (auto NodeIt = CachedPoseNodes.CreateIterator(); NodeIt; ++NodeIt)
66       Если ((*NodeIt)->CacheName == NameOfCache)
69         Записывает в MessageLog.FindSourceObjectTypeChecked<UAnimGraphNode_UseCachedPose>(this)->SaveCachedPoseNode значение *NodeIt
70         Записывает в SaveCachedPoseNode значение *NodeIt
71         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-998478"></a>

## UAnimGraphNode_UseCachedPose::GetTooltipText

Source/Editor/AnimGraph/Private/AnimGraphNode_UseCachedPose.cpp, строка 78 · function

```
FText UAnimGraphNode_UseCachedPose::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_UseCachedPose_Tooltip", "References an animation tree elsewhere in the blueprint, which will be evaluated at most once per frame.\nCannot reference poses in other layers.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает LOCTEXT("AnimGraphNode_UseCachedPose_Tooltip", "References an animation tree elsewhere in the blueprint, which will be evaluated at most once per frame.\nCannot reference poses in other layers.")
```

<a id="sym-998479"></a>

## UAnimGraphNode_UseCachedPose::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimGraphNode_UseCachedPose.cpp, строка 83 · function

```
FText UAnimGraphNode_UseCachedPose::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 83–92

```
85 Объявляет — FFormatNamedArguments Args;
86 Если (SaveCachedPoseNode.IsValid())
88   Записывает в NameOfCache значение SaveCachedPoseNode->CacheName
90 Вызывает Args.Add(TEXT("CachePoseName"), FText::FromString(NameOfCache))
91 Возвращает FText::Format(LOCTEXT("AnimGraphNode_UseCachedPose_Title", "Use cached pose '{CachePoseName}'"), Args)
```

<a id="sym-998480"></a>

## UAnimGraphNode_UseCachedPose::JumpToDefinition

Source/Editor/AnimGraph/Private/AnimGraphNode_UseCachedPose.cpp, строка 94 · function

```
void UAnimGraphNode_UseCachedPose::JumpToDefinition() const
```

AST · строки 94–104

```
96 Если (UObject* HyperlinkTarget = GetJumpTargetForDoubleClick())
98   Объявляет — TSharedPtr<IBlueprintEditor> BlueprintEditor = FKismetEditorUtilities::GetIBlueprintEditorForObject(HyperlinkTarget, true);
99   Если (BlueprintEditor.IsValid())
101     Вызывает BlueprintEditor->JumpToHyperlink(HyperlinkTarget, false)
```

<a id="sym-998481"></a>

## UAnimGraphNode_UseCachedPose::GetJumpTargetForDoubleClick

Source/Editor/AnimGraph/Private/AnimGraphNode_UseCachedPose.cpp, строка 106 · function

```
UObject * UAnimGraphNode_UseCachedPose::GetJumpTargetForDoubleClick() const
```

Возвращает результат SaveCachedPoseNode.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–110

```
109 Возвращает SaveCachedPoseNode.Get()
```

<a id="sym-998482"></a>

## UAnimGraphNode_UseCachedPose::GetNodeCategory

Source/Editor/AnimGraph/Private/AnimGraphNode_UseCachedPose.cpp, строка 112 · function

```
FString UAnimGraphNode_UseCachedPose::GetNodeCategory() const
```

Возвращает результат TEXT с аргументами "Animation|Cached Poses". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает TEXT("Animation|Cached Poses")
```

<a id="sym-998483"></a>

## UAnimGraphNode_UseCachedPose::GetMenuActions

Source/Editor/AnimGraph/Private/AnimGraphNode_UseCachedPose.cpp, строка 117 · function

```
void UAnimGraphNode_UseCachedPose::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 117–144

```
119 Объявляет — auto PostSpawnSetupLambda = [](UEdGraphNode* NewNode, bool bIsTemplateNode, FString CacheNodeName, UAnimGraphNode_SaveCachedPose* SaveCachePoseNode) { UAnimGraphNode_UseCachedPose* UseCachedPose = CastChecked<UAnimGraphNode_UseCachedPose>(NewNode); // we use an empty CacheName in GetNodeTitle() to relay the proper menu title UseCachedPose->SaveCachedPoseNode = SaveCachePoseNode; };
127 Объявляет — UObject const* ActionKey = ActionRegistrar.GetActionKeyFilter();
129 Если (UBlueprint const* Blueprint = Cast<UBlueprint>(ActionKey))
132   Объявляет — TArray<UAnimGraphNode_SaveCachedPose*> CachedPoseNodes;
133   Вызывает FBlueprintEditorUtils::GetAllNodesOfClass<UAnimGraphNode_SaveCachedPose>(Blueprint, /*out*/ CachedPoseNodes)
136   Перебор — for (UAnimGraphNode_SaveCachedPose* CachedPoseNode : CachedPoseNodes)
138     Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
139     Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(PostSpawnSetupLambda, CachedPoseNode->CacheName, CachedPoseNode)
141     Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-998484"></a>

## UAnimGraphNode_UseCachedPose::GetMenuActions::__anon9e2d07d40102

Source/Editor/AnimGraph/Private/AnimGraphNode_UseCachedPose.cpp, строка 120 · function

```
UAnimGraphNode_UseCachedPose::GetMenuActions::__anon9e2d07d40102(UEdGraphNode* NewNode, bool bIsTemplateNode, FString CacheNodeName, UAnimGraphNode_SaveCachedPose* SaveCachePoseNode)
```

Лямбда AST · строки 120–124

```
119 Захват лямбды — []
121 Объявляет — UAnimGraphNode_UseCachedPose* UseCachedPose = CastChecked<UAnimGraphNode_UseCachedPose>(NewNode);
123 Записывает в UseCachedPose->SaveCachedPoseNode значение SaveCachePoseNode
```

<a id="sym-998485"></a>

## UAnimGraphNode_UseCachedPose::IsActionFilteredOut

Source/Editor/AnimGraph/Private/AnimGraphNode_UseCachedPose.cpp, строка 146 · function

```
bool UAnimGraphNode_UseCachedPose::IsActionFilteredOut(class FBlueprintActionFilter const & Filter)
```

AST · строки 146–201

```
148 Объявляет — bool bIsFilteredOut = false;
149 Если (SaveCachedPoseNode.IsValid())
151   Объявляет — FBlueprintActionContext const& FilterContext = Filter.Context;
152   Перебор — for(UBlueprint* Blueprint : FilterContext.Blueprints)
154     Если (SaveCachedPoseNode->GetBlueprint() != Blueprint)
156       Записывает в bIsFilteredOut значение true
157       Выходит из ближайшего цикла или switch — break;
161   Перебор — for(UEdGraph* Graph : FilterContext.Graphs)
164     Объявляет — UEdGraph* OuterLayer = Graph;
165     Объявляет — UObject* TestGraphOuter = OuterLayer->GetOuter();
166     Цикл с условием — while (TestGraphOuter)
168       Если (UEdGraph* EdGraph = Cast<UEdGraph>(TestGraphOuter))
170         Записывает в OuterLayer значение EdGraph
173       Записывает в TestGraphOuter значение TestGraphOuter->GetOuter()
177     Объявляет — auto HasOuterLayerInOuterChain = [OuterLayer](UAnimGraphNode_SaveCachedPose* InCachedPoseNode) { UObject* OuterObject = InCachedPoseNode; while(UObject* TestOuterObject = OuterObject->GetOuter()) { OuterObject = TestOuterObject; if(OuterObject == OuterLayer) { return true; } } return false; };
193     Если (!HasOuterLayerInOuterChain(SaveCachedPoseNode.Get()))
195       Записывает в bIsFilteredOut значение true
196       Выходит из ближайшего цикла или switch — break;
200 Возвращает bIsFilteredOut
```

<a id="sym-998486"></a>

## UAnimGraphNode_UseCachedPose::IsActionFilteredOut::__anon9e2d07d40202

Source/Editor/AnimGraph/Private/AnimGraphNode_UseCachedPose.cpp, строка 178 · function

```
UAnimGraphNode_UseCachedPose::IsActionFilteredOut::__anon9e2d07d40202(UAnimGraphNode_SaveCachedPose* InCachedPoseNode)
```

Лямбда AST · строки 178–191

```
177 Захват лямбды — [OuterLayer]
179 Объявляет — UObject* OuterObject = InCachedPoseNode;
180 Цикл с условием — while(UObject* TestOuterObject = OuterObject->GetOuter())
182   Записывает в OuterObject значение TestOuterObject
184   Если (OuterObject == OuterLayer)
186     Возвращает true
190 Возвращает false
```

<a id="sym-998487"></a>

## UAnimGraphNode_UseCachedPose::OnProcessDuringCompilation

Source/Editor/AnimGraph/Private/AnimGraphNode_UseCachedPose.cpp, строка 203 · function

```
void UAnimGraphNode_UseCachedPose::OnProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 203–236

```
205 Объявляет — UAnimBlueprintExtension_CachedPose* CompilerExtension = UAnimBlueprintExtension::GetExtension<UAnimBlueprintExtension_CachedPose>(GetAnimBlueprint());
206 Вызывает check(CompilerExtension)
208 Объявляет — bool bSuccessful = false;
211 Если (SaveCachedPoseNode.IsValid())
213   Если (UAnimGraphNode_SaveCachedPose* AssociatedSaveNode = CompilerExtension->GetSaveCachedPoseNodes().FindRef(SaveCachedPoseNode->CacheName))
215     Объявляет — FStructProperty* LinkProperty = FindFProperty<FStructProperty>(FAnimNode_UseCachedPose::StaticStruct(), TEXT("LinkToCachingNode"));
216     Вызывает check(LinkProperty)
218     Объявляет — FPoseLinkMappingRecord LinkRecord = FPoseLinkMappingRecord::MakeFromMember(this, AssociatedSaveNode, LinkProperty);
219     Если (LinkRecord.IsValid())
221       Вызывает InCompilationContext.AddPoseLinkMappingRecord(LinkRecord)
223     Записывает в bSuccessful значение true
226     Объявляет — FName CachePoseName = FName(*SaveCachedPoseNode->CacheName);
227     Записывает в SaveCachedPoseNode->Node.CachePoseName значение CachePoseName
228     Записывает в Node.CachePoseName значение CachePoseName
232 Если (!bSuccessful)
234   Вызывает InCompilationContext.GetMessageLog().Error(*LOCTEXT("NoAssociatedSaveNode", "@@ does not have an associated Save Cached Pose node").ToString(), this)
```

<a id="sym-998488"></a>

## UAnimGraphNode_UseCachedPose::GetRequiredExtensions

Source/Editor/AnimGraph/Private/AnimGraphNode_UseCachedPose.cpp, строка 238 · function

```
void UAnimGraphNode_UseCachedPose::GetRequiredExtensions(TArray<TSubclassOf<UAnimBlueprintExtension>> & OutExtensions) const
```

AST · строки 238–241

```
240 Вызывает OutExtensions.Add(UAnimBlueprintExtension_CachedPose::StaticClass())
```

<a id="sym-998489"></a>

## UAnimGraphSettings::GetContainerName

Source/Editor/AnimGraph/Private/AnimGraphSettings.cpp, строка 10 · function

```
FName UAnimGraphSettings::GetContainerName() const
```

Возвращает результат TEXT с аргументами "Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает TEXT("Editor")
```

<a id="sym-998490"></a>

## UAnimGraphSettings::GetCategoryName

Source/Editor/AnimGraph/Private/AnimGraphSettings.cpp, строка 15 · function

```
FName UAnimGraphSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "ContentEditors". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает TEXT("ContentEditors")
```

<a id="sym-998491"></a>

## UAnimGraphSettings::GetSectionText

Source/Editor/AnimGraph/Private/AnimGraphSettings.cpp, строка 22 · function

```
FText UAnimGraphSettings::GetSectionText() const
```

Возвращает результат LOCTEXT с аргументами "SectionText", "Anim Graph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("SectionText", "Anim Graph")
```

<a id="sym-998492"></a>

## UAnimGraphSettings::GetSectionDescription

Source/Editor/AnimGraph/Private/AnimGraphSettings.cpp, строка 27 · function

```
FText UAnimGraphSettings::GetSectionDescription() const
```

Возвращает результат LOCTEXT с аргументами "SectionDescription", "Anim Graph Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("SectionDescription", "Anim Graph Settings")
```

<a id="sym-998493"></a>

## UAnimGraphSettings::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimGraphSettings.cpp, строка 34 · function

```
void UAnimGraphSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 34–44

```
36 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None);
38 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UAnimGraphSettings, bShowInstancedEnumBlendAnimNodeBlueprintActions))
40   Вызывает FBlueprintActionDatabase::Get().RefreshAll()
43 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-998494"></a>

## FAnimPreviewAttacheInstanceProxy::Initialize

Source/Editor/AnimGraph/Private/AnimPreviewAttacheInstance.cpp, строка 10 · function

```
void FAnimPreviewAttacheInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

AST · строки 10–18

```
12 Вызывает FAnimInstanceProxy::Initialize(InAnimInstance)
14 Объявляет — FAnimationInitializeContext InitContext(this);
15 Записывает в CopyPoseFromMesh.bUseAttachedParent значение true
16 Записывает в CopyPoseFromMesh.bCopyCurves значение true
17 Вызывает CopyPoseFromMesh.Initialize_AnyThread(InitContext)
```

<a id="sym-998495"></a>

## FAnimPreviewAttacheInstanceProxy::PreUpdate

Source/Editor/AnimGraph/Private/AnimPreviewAttacheInstance.cpp, строка 20 · function

```
void FAnimPreviewAttacheInstanceProxy::PreUpdate(UAnimInstance * InAnimInstance,float DeltaSeconds)
```

AST · строки 20–25

```
22 Вызывает FAnimInstanceProxy::PreUpdate(InAnimInstance, DeltaSeconds)
24 Вызывает CopyPoseFromMesh.PreUpdate(InAnimInstance)
```

<a id="sym-998496"></a>

## FAnimPreviewAttacheInstanceProxy::UpdateAnimationNode

Source/Editor/AnimGraph/Private/AnimPreviewAttacheInstance.cpp, строка 27 · function

```
void FAnimPreviewAttacheInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

AST · строки 27–32

```
29 Вызывает UpdateCounter.Increment()
31 Вызывает CopyPoseFromMesh.Update_AnyThread(InContext)
```

<a id="sym-998497"></a>

## FAnimPreviewAttacheInstanceProxy::Evaluate

Source/Editor/AnimGraph/Private/AnimPreviewAttacheInstance.cpp, строка 34 · function

```
bool FAnimPreviewAttacheInstanceProxy::Evaluate(FPoseContext & Output)
```

AST · строки 34–39

```
37 Вызывает CopyPoseFromMesh.Evaluate_AnyThread(Output)
38 Возвращает true
```

<a id="sym-998498"></a>

## UAnimPreviewAttacheInstance::UAnimPreviewAttacheInstance

Source/Editor/AnimGraph/Private/AnimPreviewAttacheInstance.cpp, строка 41 · function

```
UAnimPreviewAttacheInstance::UAnimPreviewAttacheInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 41–46

```
42 Инициализирует — : Super(ObjectInitializer)
44 Записывает в RootMotionMode значение ERootMotionMode::RootMotionFromEverything
45 Записывает в bUseMultiThreadedAnimationUpdate значение false
```

<a id="sym-998499"></a>

## UAnimPreviewAttacheInstance::CreateAnimInstanceProxy

Source/Editor/AnimGraph/Private/AnimPreviewAttacheInstance.cpp, строка 48 · function

```
FAnimInstanceProxy * UAnimPreviewAttacheInstance::CreateAnimInstanceProxy()
```

AST · строки 48–51

```
50 Возвращает new FAnimPreviewAttacheInstanceProxy(this)
```

<a id="sym-998500"></a>

## FAnimPreviewInstanceProxy::Initialize

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 20 · function

```
void FAnimPreviewInstanceProxy::Initialize(UAnimInstance * InAnimInstance)
```

AST · строки 20–33

```
22 Вызывает FAnimSingleNodeInstanceProxy::Initialize(InAnimInstance)
24 Записывает в bSetKey значение false
27 Вызывает PoseBlendNode.SourcePose.SetLinkNode(&CurveSource)
28 Вызывает CurveSource.SourcePose.SetLinkNode(&SingleNode)
30 Объявляет — FAnimationInitializeContext InitContext(this);
31 Вызывает PoseBlendNode.Initialize_AnyThread(InitContext)
32 Вызывает CurveSource.Initialize_AnyThread(InitContext)
```

<a id="sym-998501"></a>

## FAnimPreviewInstanceProxy::ResetModifiedBone

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 35 · function

```
void FAnimPreviewInstanceProxy::ResetModifiedBone(bool bCurveController)
```

AST · строки 35–39

```
37 Объявляет — TArray<FAnimNode_ModifyBone>& Controllers = (bCurveController)?CurveBoneControllers : BoneControllers;
38 Вызывает Controllers.Empty()
```

<a id="sym-998502"></a>

## FAnimPreviewInstanceProxy::FindModifiedBone

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 41 · function

```
FAnimNode_ModifyBone * FAnimPreviewInstanceProxy::FindModifiedBone(const FName & InBoneName,bool bCurveController)
```

AST · строки 41–51

```
43 Объявляет — TArray<FAnimNode_ModifyBone>& Controllers = (bCurveController)?CurveBoneControllers : BoneControllers;
45 Возвращает Controllers.FindByPredicate( [InBoneName](const FAnimNode_ModifyBone& InController) -> bool { return InController.BoneToModify.BoneName == InBoneName; } )
```

<a id="sym-998503"></a>

## FAnimPreviewInstanceProxy::FindModifiedBone::__anon00f2d8f80102

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 47 · function

```
bool FAnimPreviewInstanceProxy::FindModifiedBone::__anon00f2d8f80102(const FAnimNode_ModifyBone& InController)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [InBoneName]
48 Возвращает InController.BoneToModify.BoneName == InBoneName
```

<a id="sym-998504"></a>

## FAnimPreviewInstanceProxy::SetAnimationAsset

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 53 · function

```
void FAnimPreviewInstanceProxy::SetAnimationAsset(UAnimationAsset * NewAsset,USkeletalMeshComponent * MeshComponent,bool bIsLooping,float InPlayRate)
```

AST · строки 53–66

```
59 Если (NewAsset && NewAsset->IsA(UPoseAsset::StaticClass()))
61   Объявляет — FAnimationInitializeContext Context(this);
62   Вызывает PoseBlendNode.Initialize_AnyThread(Context)
65 Вызывает FAnimSingleNodeInstanceProxy::SetAnimationAsset(NewAsset, MeshComponent, bIsLooping, InPlayRate)
```

<a id="sym-998505"></a>

## FAnimPreviewInstanceProxy::ModifyBone

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 68 · function

```
FAnimNode_ModifyBone & FAnimPreviewInstanceProxy::ModifyBone(const FName & InBoneName,bool bCurveController)
```

Границы Ctags · строки 68–105

```
70 Объявляет — FAnimNode_ModifyBone* SingleBoneController = FindModifiedBone(InBoneName, bCurveController);
71 Объявляет — TArray<FAnimNode_ModifyBone>& Controllers = (bCurveController)?CurveBoneControllers : BoneControllers;
73 Если (SingleBoneController == nullptr)
75   Объявляет — int32 NewIndex = Controllers.Add(FAnimNode_ModifyBone());
76   Записывает в SingleBoneController значение &Controllers[NewIndex]
79 Записывает в SingleBoneController->BoneToModify.BoneName значение InBoneName
81 Если (bCurveController)
83   Записывает в SingleBoneController->TranslationMode значение BMM_Additive
84   Записывает в SingleBoneController->TranslationSpace значение BCS_BoneSpace
86   Записывает в SingleBoneController->RotationMode значение BMM_Additive
87   Записывает в SingleBoneController->RotationSpace значение BCS_BoneSpace
89   Записывает в SingleBoneController->ScaleMode значение BMM_Additive
90   Записывает в SingleBoneController->ScaleSpace значение BCS_BoneSpace
92 Иначе
94   Записывает в SingleBoneController->TranslationMode значение BMM_Replace
95   Записывает в SingleBoneController->TranslationSpace значение BCS_BoneSpace
97   Записывает в SingleBoneController->RotationMode значение BMM_Replace
98   Записывает в SingleBoneController->RotationSpace значение BCS_BoneSpace
100   Записывает в SingleBoneController->ScaleMode значение BMM_Replace
101   Записывает в SingleBoneController->ScaleSpace значение BCS_BoneSpace
104 Возвращает *SingleBoneController
```

<a id="sym-998506"></a>

## FAnimPreviewInstanceProxy::RemoveBoneModification

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 107 · function

```
void FAnimPreviewInstanceProxy::RemoveBoneModification(const FName & InBoneName,bool bCurveController)
```

AST · строки 107–116

```
109 Объявляет — TArray<FAnimNode_ModifyBone>& Controllers = (bCurveController)?CurveBoneControllers : BoneControllers;
110 Вызывает Controllers.RemoveAll( [InBoneName](const FAnimNode_ModifyBone& InController) { return InController.BoneToModify.BoneName == InBoneName; } )
```

<a id="sym-998507"></a>

## FAnimPreviewInstanceProxy::RemoveBoneModification::__anon00f2d8f80202

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 112 · function

```
FAnimPreviewInstanceProxy::RemoveBoneModification::__anon00f2d8f80202(const FAnimNode_ModifyBone& InController)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [InBoneName]
113 Возвращает InController.BoneToModify.BoneName == InBoneName
```

<a id="sym-998508"></a>

## FAnimPreviewInstanceProxy::Update

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 118 · function

```
void FAnimPreviewInstanceProxy::Update(float DeltaSeconds)
```

AST · строки 118–124

```
121 Вызывает check(IsInGameThread())
123 Вызывает FAnimSingleNodeInstanceProxy::Update(DeltaSeconds)
```

<a id="sym-998509"></a>

## FAnimPreviewInstanceProxy::UpdateAnimationNode

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 126 · function

```
void FAnimPreviewInstanceProxy::UpdateAnimationNode(const FAnimationUpdateContext & InContext)
```

AST · строки 126–142

```
128 Если (CopyPoseNode.SourceMeshComponent.IsValid())
130   Вызывает CopyPoseNode.Update_AnyThread(InContext)
132 Иначе
132   Если (UPoseAsset* PoseAsset = Cast<UPoseAsset>(CurrentAsset))
134     Записывает в PoseBlendNode.PoseAsset значение PoseAsset
136     Вызывает PoseBlendNode.Update_AnyThread(InContext)
138   Иначе
140     Вызывает FAnimSingleNodeInstanceProxy::UpdateAnimationNode(InContext)
```

<a id="sym-998510"></a>

## FAnimPreviewInstanceProxy::PreUpdate

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 144 · function

```
void FAnimPreviewInstanceProxy::PreUpdate(UAnimInstance * InAnimInstance,float DeltaSeconds)
```

AST · строки 144–154

```
146 Вызывает FAnimSingleNodeInstanceProxy::PreUpdate(InAnimInstance, DeltaSeconds)
148 Если (CopyPoseNode.SourceMeshComponent.IsValid())
150   Вызывает CopyPoseNode.PreUpdate(InAnimInstance)
153 Вызывает CurveSource.PreUpdate(InAnimInstance)
```

<a id="sym-998511"></a>

## FAnimPreviewInstanceProxy::Evaluate

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 156 · function

```
bool FAnimPreviewInstanceProxy::Evaluate(FPoseContext & Output)
```

AST · строки 156–235

```
159 Вызывает check(IsInGameThread())
161 Если (CopyPoseNode.SourceMeshComponent.IsValid())
163   Вызывает CopyPoseNode.Evaluate_AnyThread(Output)
165 Иначе
167   Если (UPoseAsset* PoseAsset = Cast<UPoseAsset>(CurrentAsset))
169     Вызывает PoseBlendNode.Evaluate_AnyThread(Output)
171   Иначе
173     Вызывает FAnimSingleNodeInstanceProxy::Evaluate(Output)
176   Если (bEnableControllers)
178     Объявляет — UDebugSkelMeshComponent* Component = Cast<UDebugSkelMeshComponent>(GetSkelMeshComponent());
179     Если (Component)
182       Вызывает UpdateCurveController()
185       Если (BoneControllers.Num() > 0 || CurveBoneControllers.Num() > 0)
187         Объявляет — FPoseContext PreController(Output), PostController(Output);
190         Если (bSetKey)
192           Записывает в PreController значение Output
195         Объявляет — FComponentSpacePoseContext ComponentSpacePoseContext(Output.AnimInstanceProxy);
196         Вызывает ComponentSpacePoseContext.Pose.InitPose(Output.Pose)
199         Вызывает ApplyBoneControllers(CurveBoneControllers, ComponentSpacePoseContext)
203         Вызывает ApplyBoneControllers(BoneControllers, ComponentSpacePoseContext)
206         Вызывает FCSPose<FCompactPose>::ConvertComponentPosesToLocalPoses(ComponentSpacePoseContext.Pose, Output.Pose)
208         Если (bSetKey)
211           Записывает в PostController значение Output
212           Вызывает SetKeyImplementation(PreController.Pose, PostController.Pose)
216       Иначе
216         Если (Component->BonesOfInterest.Num() > 0)
218           Если (bSetKey)
221             Вызывает SetKeyImplementation(Output.Pose, Output.Pose)
227     Если (bSetKey)
229       Записывает в bSetKey значение false
234 Возвращает true
```

<a id="sym-998512"></a>

## FAnimPreviewInstanceProxy::RefreshCurveBoneControllers

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 237 · function

```
void FAnimPreviewInstanceProxy::RefreshCurveBoneControllers(UAnimationAsset * AssetToRefreshFrom)
```

AST · строки 237–275

```
241 Вызывает check(!CurrentAsset || CurrentAsset == AssetToRefreshFrom)
242 Объявляет — UAnimSequence* CurrentSequence = Cast<UAnimSequence>(AssetToRefreshFrom);
244 Вызывает CurveBoneControllers.Empty()
247 Если (CurrentSequence && CurrentSequence->IsDataModelValid())
250   Если (CurrentSequence->GetDataModel()->GetNumberOfTransformCurves() == 0)
252     Завершает вызов без значения
255   Вызывает GetRequiredBones().SetUseSourceData(true)
257   Объявляет — const TArray<FTransformCurve>& Curves = CurrentSequence->GetDataModel()->GetCurveData().TransformCurves;
258   Объявляет — USkeleton* MySkeleton = CurrentSequence->GetSkeleton();
259   Перебор — for (auto& Curve : Curves)
262     Если (Curve.GetCurveTypeFlag(AACF_Disabled))
264       Переходит к следующей итерации — continue;
268     Объявляет — FName BoneName = Curve.GetName();
269     Если (BoneName != NAME_None && MySkeleton->GetReferenceSkeleton().FindBoneIndex(BoneName) != INDEX_NONE)
271       Вызывает ModifyBone(BoneName, true)
```

<a id="sym-998513"></a>

## FAnimPreviewInstanceProxy::UpdateCurveController

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 277 · function

```
void FAnimPreviewInstanceProxy::UpdateCurveController()
```

AST · строки 277–316

```
280 Объявляет — UAnimSequenceBase* CurrentSequence = Cast<UAnimSequenceBase>(CurrentAsset);
281 Объявляет — USkeleton* PreviewSkeleton = (CurrentSequence) ? CurrentSequence->GetSkeleton() : nullptr;
282 Если (CurrentSequence && PreviewSkeleton)
284   Объявляет — TMap<FName, FTransform> ActiveCurves;
285   Вызывает UE::Anim::EvaluateTransformCurvesFromModel(CurrentSequence->GetDataModel(), ActiveCurves, GetCurrentTime(), 1.f)
288   Если ( ActiveCurves.Num() > 0 )
290     Перебор — for(auto& SingleBoneController : CurveBoneControllers)
293       Объявляет — FName CurveName = SingleBoneController.BoneToModify.BoneName;
298       Объявляет — const FTransform* Value = ActiveCurves.Find(CurveName);
299       Если (Value)
302         Записывает в SingleBoneController.Translation значение Value->GetTranslation()
303         Записывает в SingleBoneController.Scale значение Value->GetScale3D()
305         Записывает в SingleBoneController.Rotation значение Value->GetRotation().Rotator()
309   Иначе
312     Вызывает ensure (CurveBoneControllers.Num() == 0)
313     Вызывает CurveBoneControllers.Empty()
```

<a id="sym-998514"></a>

## FAnimPreviewInstanceProxy::ApplyBoneControllers

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 318 · function

```
void FAnimPreviewInstanceProxy::ApplyBoneControllers(TArray<FAnimNode_ModifyBone> & InBoneControllers,FComponentSpacePoseContext & ComponentSpacePoseContext)
```

AST · строки 318–337

```
320 Если (USkeleton* LocalSkeleton = ComponentSpacePoseContext.AnimInstanceProxy->GetSkeleton())
322   Перебор — for (auto& SingleBoneController : InBoneControllers)
324     Объявляет — TArray<FBoneTransform> BoneTransforms;
325     Объявляет — FAnimationCacheBonesContext Proxy(this);
326     Вызывает SingleBoneController.CacheBones_AnyThread(Proxy)
327     Если (SingleBoneController.IsValidToEvaluate(LocalSkeleton, ComponentSpacePoseContext.Pose.GetPose().GetBoneContainer()))
329       Вызывает SingleBoneController.EvaluateSkeletalControl_AnyThread(ComponentSpacePoseContext, BoneTransforms)
330       Если (BoneTransforms.Num() > 0)
332         Вызывает ComponentSpacePoseContext.Pose.LocalBlendCSBoneTransforms(BoneTransforms, 1.0f)
```

<a id="sym-998515"></a>

## FAnimPreviewInstanceProxy::SetKeyImplementation

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 339 · function

```
void FAnimPreviewInstanceProxy::SetKeyImplementation(const FCompactPose & PreControllerInLocalSpace,const FCompactPose & PostControllerInLocalSpace)
```

AST · строки 339–403

```
341 Ветка препроцессора — #if WITH_EDITOR
343   Объявляет — UAnimSequence* CurrentSequence = Cast<UAnimSequence>(CurrentAsset);
344   Объявляет — UDebugSkelMeshComponent* Component = Cast<UDebugSkelMeshComponent> (GetSkelMeshComponent());
346   Объявляет — USkeleton* PreviewSkeleton = (CurrentSequence) ? CurrentSequence->GetSkeleton() : nullptr;
347   Если (CurrentSequence && PreviewSkeleton && Component && Component->GetSkeletalMeshAsset())
349     Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("SetKey", "Set Key"));
350     Вызывает CurrentSequence->Modify(true)
351     Вызывает GetAnimInstanceObject()->Modify()
353     Объявляет — IAnimationDataController& Controller = CurrentSequence->GetController();
354     Вызывает Controller.OpenBracket(LOCTEXT("AnimPreviewInstanceProxy_SetKey", "Set Key"))
356     Объявляет — TArray<FName> BonesToModify;
361     Перебор — for(auto& SingleBoneController : BoneControllers)
366       Объявляет — FName BoneName = SingleBoneController.BoneToModify.BoneName;
368       Объявляет — const FMeshPoseBoneIndex MeshBoneIndex(Component->GetBoneIndex(BoneName));
369       Объявляет — const FCompactPoseBoneIndex BoneIndex = GetRequiredBones().MakeCompactPoseIndex(MeshBoneIndex);
370       Объявляет — FTransform LocalTransform = PostControllerInLocalSpace[BoneIndex];
373       Объявляет — FTransform AdditiveTransform = LocalTransform.GetRelativeTransform(PreControllerInLocalSpace[BoneIndex]);
374       Вызывает AddKeyToSequence(CurrentSequence, GetCurrentTime(), BoneName, AdditiveTransform)
376       Вызывает BonesToModify.Add(BoneName)
380     Если ( Component->BonesOfInterest.Num() > 0 )
385       Перебор — for (const auto& BoneIndex : Component->BonesOfInterest)
387         Объявляет — FName BoneName = Component->GetBoneName(BoneIndex);
389         Если (!BonesToModify.Contains(BoneName))
391           Вызывает AddKeyToSequence(CurrentSequence, GetCurrentTime(), BoneName, FTransform::Identity)
396     Вызывает Controller.CloseBracket()
398     Вызывает ResetModifiedBone(false)
400     Вызывает OnSetKeyCompleteDelegate.Broadcast()
```

<a id="sym-998516"></a>

## FAnimPreviewInstanceProxy::AddKeyToSequence

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 405 · function

```
void FAnimPreviewInstanceProxy::AddKeyToSequence(UAnimSequence * Sequence,float Time,const FName & BoneName,const FTransform & AdditiveTransform)
```

AST · строки 405–415

```
407 Вызывает Sequence->AddKeyToSequence(Time, BoneName, AdditiveTransform)
412 Вызывает ModifyBone(BoneName, true)
414 Вызывает GetRequiredBones().SetUseSourceData(true)
```

<a id="sym-998517"></a>

## FAnimPreviewInstanceProxy::SetDebugSkeletalMeshComponent

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 417 · function

```
void FAnimPreviewInstanceProxy::SetDebugSkeletalMeshComponent(USkeletalMeshComponent * InSkeletalMeshComponent)
```

AST · строки 417–422

```
419 Записывает в CopyPoseNode.SourceMeshComponent значение InSkeletalMeshComponent
420 Записывает в CopyPoseNode.bCopyCurves значение true
421 Вызывает CopyPoseNode.Initialize_AnyThread(FAnimationInitializeContext(this))
```

<a id="sym-998518"></a>

## FAnimPreviewInstanceProxy::GetDebugSkeletalMeshComponent

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 424 · function

```
USkeletalMeshComponent * FAnimPreviewInstanceProxy::GetDebugSkeletalMeshComponent() const
```

Возвращает результат CopyPoseNode.SourceMeshComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–427

```
426 Возвращает CopyPoseNode.SourceMeshComponent.Get()
```

<a id="sym-998519"></a>

## UAnimPreviewInstance::UAnimPreviewInstance

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 429 · function

```
UAnimPreviewInstance::UAnimPreviewInstance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 429–434

```
430 Инициализирует — : Super(ObjectInitializer)
432 Записывает в RootMotionMode значение ERootMotionMode::RootMotionFromEverything
433 Записывает в bUseMultiThreadedAnimationUpdate значение false
```

<a id="sym-998520"></a>

## operator <<

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 436 · function

```
FArchive & operator <<(FArchive & Ar,FAnimNode_ModifyBone & ModifyBone)
```

Границы Ctags · строки 436–440

```
438 Вызывает FAnimNode_ModifyBone::StaticStruct()->SerializeItem(Ar, &ModifyBone, nullptr)
439 Возвращает Ar
```

<a id="sym-998521"></a>

## UAnimPreviewInstance::Serialize

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 442 · function

```
void UAnimPreviewInstance::Serialize(FArchive & Ar)
```

AST · строки 442–452

```
444 Вызывает Super::Serialize(Ar)
446 Если (Ar.IsTransacting())
448   Объявляет — FAnimPreviewInstanceProxy& Proxy = GetProxyOnGameThread<FAnimPreviewInstanceProxy>();
449   Операция — Ar << Proxy.GetBoneControllers()
450   Операция — Ar << Proxy.GetCurveBoneControllers()
```

<a id="sym-998522"></a>

## UAnimPreviewInstance::NativeInitializeAnimation

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 454 · function

```
void UAnimPreviewInstance::NativeInitializeAnimation()
```

AST · строки 454–466

```
456 Объявляет — FAnimPreviewInstanceProxy& Proxy = GetProxyOnGameThread<FAnimPreviewInstanceProxy>();
459 Объявляет — bool bCachedIsPlaying = (CurrentAsset != nullptr) ? Proxy.IsPlaying() : true;
461 Вызывает Super::NativeInitializeAnimation()
463 Вызывает Proxy.SetPlaying(bCachedIsPlaying)
465 Вызывает Proxy.RefreshCurveBoneControllers(CurrentAsset)
```

<a id="sym-998523"></a>

## UAnimPreviewInstance::Montage_Advance

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 468 · function

```
void UAnimPreviewInstance::Montage_Advance(float DeltaTime)
```

AST · строки 468–485

```
475 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < MontageInstances.Num(); InstanceIndex++)
477   Объявляет — FAnimMontageInstance* const MontageInstance = MontageInstances[InstanceIndex];
478   Если (MontageInstance && MontageInstance->IsValid())
480     Вызывает MontageInstance->EditorOnly_PreAdvance()
484 Вызывает Super::Montage_Advance(DeltaTime)
```

<a id="sym-998524"></a>

## UAnimPreviewInstance::FindModifiedBone

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 487 · function

```
FAnimNode_ModifyBone * UAnimPreviewInstance::FindModifiedBone(const FName & InBoneName,bool bCurveController)
```

AST · строки 487–490

```
489 Возвращает GetProxyOnGameThread<FAnimPreviewInstanceProxy>().FindModifiedBone(InBoneName, bCurveController)
```

<a id="sym-998525"></a>

## UAnimPreviewInstance::ModifyBone

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 492 · function

```
FAnimNode_ModifyBone & UAnimPreviewInstance::ModifyBone(const FName & InBoneName,bool bCurveController)
```

Границы Ctags · строки 492–495

```
494 Возвращает GetProxyOnGameThread<FAnimPreviewInstanceProxy>().ModifyBone(InBoneName, bCurveController)
```

<a id="sym-998526"></a>

## UAnimPreviewInstance::RemoveBoneModification

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 497 · function

```
void UAnimPreviewInstance::RemoveBoneModification(const FName & InBoneName,bool bCurveController)
```

AST · строки 497–500

```
499 Вызывает GetProxyOnGameThread<FAnimPreviewInstanceProxy>().RemoveBoneModification(InBoneName, bCurveController)
```

<a id="sym-998527"></a>

## UAnimPreviewInstance::ResetModifiedBone

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 502 · function

```
void UAnimPreviewInstance::ResetModifiedBone(bool bCurveController)
```

AST · строки 502–505

```
504 Вызывает GetProxyOnGameThread<FAnimPreviewInstanceProxy>().ResetModifiedBone(bCurveController)
```

<a id="sym-998528"></a>

## UAnimPreviewInstance::GetBoneControllers

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 507 · function

```
const TArray<FAnimNode_ModifyBone> & UAnimPreviewInstance::GetBoneControllers()
```

Границы Ctags · строки 507–510

```
509 Возвращает GetProxyOnGameThread<FAnimPreviewInstanceProxy>().GetBoneControllers()
```

<a id="sym-998529"></a>

## UAnimPreviewInstance::SetKey

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 514 · function

```
void UAnimPreviewInstance::SetKey()
```

AST · строки 514–517

```
516 Вызывает GetProxyOnGameThread<FAnimPreviewInstanceProxy>().SetKey()
```

<a id="sym-998530"></a>

## UAnimPreviewInstance::AddKeyCompleteDelegate

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 519 · function

```
FDelegateHandle UAnimPreviewInstance::AddKeyCompleteDelegate(FSimpleMulticastDelegate::FDelegate InOnSetKeyCompleteDelegate)
```

AST · строки 519–522

```
521 Возвращает GetProxyOnGameThread<FAnimPreviewInstanceProxy>().AddKeyCompleteDelegate(InOnSetKeyCompleteDelegate)
```

<a id="sym-998531"></a>

## UAnimPreviewInstance::RemoveKeyCompleteDelegate

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 524 · function

```
void UAnimPreviewInstance::RemoveKeyCompleteDelegate(FDelegateHandle InDelegateHandle)
```

AST · строки 524–527

```
526 Вызывает GetProxyOnGameThread<FAnimPreviewInstanceProxy>().RemoveKeyCompleteDelegate(InDelegateHandle)
```

<a id="sym-998532"></a>

## UAnimPreviewInstance::RefreshCurveBoneControllers

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 531 · function

```
void UAnimPreviewInstance::RefreshCurveBoneControllers()
```

AST · строки 531–534

```
533 Вызывает GetProxyOnGameThread<FAnimPreviewInstanceProxy>().RefreshCurveBoneControllers(CurrentAsset)
```

<a id="sym-998533"></a>

## UAnimPreviewInstance::SetSkeletalControlAlpha

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 537 · function

```
void UAnimPreviewInstance::SetSkeletalControlAlpha(float InSkeletalControlAlpha)
```

AST · строки 537–540

```
539 Вызывает GetProxyOnGameThread<FAnimPreviewInstanceProxy>().SetSkeletalControlAlpha(InSkeletalControlAlpha)
```

<a id="sym-998534"></a>

## UAnimPreviewInstance::GetAnimSequence

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 542 · function

```
UAnimSequence * UAnimPreviewInstance::GetAnimSequence()
```

AST · строки 542–545

```
544 Возвращает Cast<UAnimSequence>(CurrentAsset)
```

<a id="sym-998535"></a>

## UAnimPreviewInstance::RestartMontage

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 547 · function

```
void UAnimPreviewInstance::RestartMontage(UAnimMontage * Montage,FName FromSection)
```

AST · строки 547–565

```
549 Если (Montage == CurrentAsset)
551   Объявляет — FAnimPreviewInstanceProxy& Proxy = GetProxyOnGameThread<FAnimPreviewInstanceProxy>();
553   Записывает в MontagePreviewType значение EMPT_Normal
556   Вызывает Montage_Stop(0.0f, Montage)
557   Вызывает Montage_Play(Montage, Proxy.GetPlayRate())
558   Вызывает MontagePreview_RemoveBlendOut()
559   Если (FromSection != NAME_None)
561     Вызывает Montage_JumpToSection(FromSection)
563   Вызывает MontagePreview_SetLoopNormal(Proxy.IsLooping(), Montage->GetSectionIndex(FromSection))
```

<a id="sym-998536"></a>

## UAnimPreviewInstance::SetAnimationAsset

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 567 · function

```
void UAnimPreviewInstance::SetAnimationAsset(UAnimationAsset * NewAsset,bool bIsLooping,float InPlayRate)
```

AST · строки 567–593

```
569 Объявляет — FAnimPreviewInstanceProxy& Proxy = GetProxyOnGameThread<FAnimPreviewInstanceProxy>();
572 Вызывает Proxy.GetRequiredBones().SetUseSourceData(false)
575 Если (NewAsset != CurrentAsset)
577   Вызывает Proxy.ResetModifiedBone()
580 Вызывает Super::SetAnimationAsset(NewAsset, bIsLooping, InPlayRate)
581 Записывает в RootMotionMode значение Cast<UAnimMontage>(CurrentAsset) != nullptr ? ERootMotionMode::RootMotionFromMontagesOnly : ERootMotionMode::RootMotionFromEverything
584 Объявляет — UAnimSequence* AnimSequence = GetAnimSequence();
585 Объявляет — bool bSingleFrameSequence = (AnimSequence != nullptr) ? AnimSequence->GetNumberOfSampledKeys() <= 1 : false;
586 Если (bSingleFrameSequence && Proxy.IsPlaying())
588   Вызывает Proxy.SetPlaying(false)
592 Вызывает Proxy.RefreshCurveBoneControllers(CurrentAsset)
```

<a id="sym-998537"></a>

## UAnimPreviewInstance::MontagePreview_SetLooping

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 595 · function

```
void UAnimPreviewInstance::MontagePreview_SetLooping(bool bIsLooping)
```

AST · строки 595–613

```
597 Объявляет — FAnimPreviewInstanceProxy& Proxy = GetProxyOnGameThread<FAnimPreviewInstanceProxy>();
598 Вызывает Proxy.SetLooping(bIsLooping)
600 Если (UAnimMontage* Montage = Cast<UAnimMontage>(CurrentAsset))
602   Выбор ветви — switch (MontagePreviewType)
604     Ветка EMPT_AllSections
605       Вызывает MontagePreview_SetLoopAllSections(Proxy.IsLooping())
606       Выходит из ближайшего цикла или switch — break;
607     Ветка EMPT_Normal
608     Ветка default
609       Вызывает MontagePreview_SetLoopNormal(Proxy.IsLooping())
610       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-998538"></a>

## UAnimPreviewInstance::MontagePreview_SetPlaying

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 615 · function

```
void UAnimPreviewInstance::MontagePreview_SetPlaying(bool bIsPlaying)
```

AST · строки 615–641

```
617 Объявляет — FAnimPreviewInstanceProxy& Proxy = GetProxyOnGameThread<FAnimPreviewInstanceProxy>();
618 Вызывает Proxy.SetPlaying(bIsPlaying)
620 Если (FAnimMontageInstance* CurMontageInstance = GetActiveMontageInstance())
622   Записывает в CurMontageInstance->bPlaying значение Proxy.IsPlaying()
624 Иначе
624   Если (Proxy.IsPlaying())
626     Объявляет — UAnimMontage* Montage = Cast<UAnimMontage>(CurrentAsset);
627     Если (Montage)
629       Выбор ветви — switch (MontagePreviewType)
631         Ветка EMPT_AllSections
632           Вызывает MontagePreview_PreviewAllSections()
633           Выходит из ближайшего цикла или switch — break;
634         Ветка EMPT_Normal
635         Ветка default
636           Вызывает MontagePreview_PreviewNormal()
637           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-998539"></a>

## UAnimPreviewInstance::MontagePreview_SetReverse

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 643 · function

```
void UAnimPreviewInstance::MontagePreview_SetReverse(bool bInReverse)
```

AST · строки 643–653

```
645 Объявляет — FAnimPreviewInstanceProxy& Proxy = GetProxyOnGameThread<FAnimPreviewInstanceProxy>();
646 Вызывает Super::SetReverse(bInReverse)
648 Если (FAnimMontageInstance* CurMontageInstance = GetActiveMontageInstance())
651   Вызывает CurMontageInstance->SetPlayRate(Proxy.GetPlayRate())
```

<a id="sym-998540"></a>

## UAnimPreviewInstance::MontagePreview_Restart

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 655 · function

```
void UAnimPreviewInstance::MontagePreview_Restart()
```

AST · строки 655–671

```
657 Объявляет — FAnimPreviewInstanceProxy& Proxy = GetProxyOnGameThread<FAnimPreviewInstanceProxy>();
658 Если (UAnimMontage* Montage = Cast<UAnimMontage>(CurrentAsset))
660   Выбор ветви — switch (MontagePreviewType)
662     Ветка EMPT_AllSections
663       Вызывает MontagePreview_PreviewAllSections()
664       Выходит из ближайшего цикла или switch — break;
665     Ветка EMPT_Normal
666     Ветка default
667       Вызывает MontagePreview_PreviewNormal()
668       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-998541"></a>

## UAnimPreviewInstance::MontagePreview_StepForward

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 673 · function

```
void UAnimPreviewInstance::MontagePreview_StepForward()
```

AST · строки 673–723

```
675 Объявляет — FAnimPreviewInstanceProxy& Proxy = GetProxyOnGameThread<FAnimPreviewInstanceProxy>();
677 Если (UAnimMontage* Montage = Cast<UAnimMontage>(CurrentAsset))
679   Объявляет — bool bWasPlaying = IsPlayingMontage() && (Proxy.IsLooping() || Proxy.IsPlaying());
680   Вызывает MontagePreview_SetReverse(false)
681   Если (! bWasPlaying)
683     Если (! Proxy.IsLooping())
685       Объявляет — float StoppedAt = Proxy.GetCurrentTime();
686       Если (! bWasPlaying)
689         Вызывает MontagePreview_Restart()
690         Вызывает SetPosition(StoppedAt, false)
692       Объявляет — int32 LastPreviewSectionIdx = MontagePreview_FindLastSection(MontagePreviewStartSectionIdx);
693       Если (FMath::Abs(Proxy.GetCurrentTime() - (Montage->CompositeSections[LastPreviewSectionIdx].GetTime() + Montage->GetSectionLength(LastPreviewSectionIdx))) <= MontagePreview_CalculateStepLength())
696         Вызывает Montage_JumpToSectionsEnd(Montage->GetSectionName(LastPreviewSectionIdx))
697         Если (! bWasPlaying)
699           Вызывает MontagePreview_SetPlaying(false)
701         Завершает вызов без значения
704     Иначе
706       Вызывает MontagePreview_Restart()
709   Вызывает MontagePreview_SetPlaying(true)
712   Объявляет — const int32 NumKeys = Montage->GetNumberOfSampledKeys();
714   Объявляет — const float CurrentFraction = Proxy.GetCurrentTime() / Montage->GetPlayLength() + DELTA;
715   Объявляет — const float NextFrame = FMath::Clamp<float>(FMath::FloorToFloat(CurrentFraction * NumKeys) + 1.0f, 0, NumKeys);
716   Объявляет — const float NewTime = Montage->GetPlayLength() * (NextFrame / (NumKeys-1));
718   Записывает в GetSkelMeshComponent()->GlobalAnimRateScale значение 1.0f
719   Вызывает GetSkelMeshComponent()->TickAnimation(NewTime - Proxy.GetCurrentTime(), false)
721   Вызывает MontagePreview_SetPlaying(false)
```

<a id="sym-998542"></a>

## UAnimPreviewInstance::MontagePreview_StepBackward

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 725 · function

```
void UAnimPreviewInstance::MontagePreview_StepBackward()
```

AST · строки 725–779

```
727 Если (UAnimMontage* Montage = Cast<UAnimMontage>(CurrentAsset))
729   Объявляет — FAnimPreviewInstanceProxy& Proxy = GetProxyOnGameThread<FAnimPreviewInstanceProxy>();
730   Объявляет — bool bWasPlaying = IsPlayingMontage() && (Proxy.IsLooping() || Proxy.IsPlaying());
731   Вызывает MontagePreview_SetReverse(true)
732   Если (! bWasPlaying)
734     Если (! Proxy.IsLooping())
736       Объявляет — float StoppedAt = Proxy.GetCurrentTime();
737       Если (! bWasPlaying)
740         Вызывает MontagePreview_Restart()
741         Вызывает SetPosition(StoppedAt, false)
743       Объявляет — int32 LastPreviewSectionIdx = MontagePreview_FindLastSection(MontagePreviewStartSectionIdx);
744       Если (FMath::Abs(Proxy.GetCurrentTime() - (Montage->CompositeSections[LastPreviewSectionIdx].GetTime() + Montage->GetSectionLength(LastPreviewSectionIdx))) <= MontagePreview_CalculateStepLength())
747         Вызывает Montage_JumpToSection(Montage->GetSectionName(LastPreviewSectionIdx))
749       Иначе
749         Если (FMath::Abs(Proxy.GetCurrentTime() - Montage->CompositeSections[MontagePreviewStartSectionIdx].GetTime()) <= MontagePreview_CalculateStepLength())
752           Вызывает Montage_JumpToSectionsEnd(Montage->GetSectionName(MontagePreviewStartSectionIdx))
753           Если (! bWasPlaying)
755             Вызывает MontagePreview_SetPlaying(false)
757           Завершает вызов без значения
760     Иначе
762       Вызывает MontagePreview_Restart()
765   Вызывает MontagePreview_SetPlaying(true)
768   Объявляет — const int32 NumKeys = Montage->GetNumberOfSampledKeys();
770   Объявляет — const float CurrentFraction = Proxy.GetCurrentTime() / Montage->GetPlayLength() + DELTA;
771   Объявляет — const float NextFrame = FMath::Clamp<float>(FMath::FloorToFloat(CurrentFraction * NumKeys) - 1.0f, 0, NumKeys);
772   Объявляет — const float NewTime = Montage->GetPlayLength() * (NextFrame / (NumKeys-1));
774   Записывает в GetSkelMeshComponent()->GlobalAnimRateScale значение 1.0f
775   Вызывает GetSkelMeshComponent()->TickAnimation(FMath::Abs(NewTime - Proxy.GetCurrentTime()), false)
777   Вызывает MontagePreview_SetPlaying(false)
```

<a id="sym-998543"></a>

## UAnimPreviewInstance::MontagePreview_CalculateStepLength

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 781 · function

```
float UAnimPreviewInstance::MontagePreview_CalculateStepLength()
```

AST · строки 781–789

```
783 Если (UAnimMontage* Montage = Cast<UAnimMontage>(CurrentAsset))
785   Возвращает static_cast<float>(Montage->GetSamplingFrameRate().AsInterval())
788 Возвращает static_cast<float>(UAnimationSettings::Get()->GetDefaultFrameRate().AsInterval())
```

<a id="sym-998544"></a>

## UAnimPreviewInstance::MontagePreview_JumpToStart

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 791 · function

```
void UAnimPreviewInstance::MontagePreview_JumpToStart()
```

AST · строки 791–821

```
793 Если (UAnimMontage* Montage = Cast<UAnimMontage>(CurrentAsset))
795   Объявляет — FAnimPreviewInstanceProxy& Proxy = GetProxyOnGameThread<FAnimPreviewInstanceProxy>();
797   Объявляет — int32 SectionIdx = 0;
798   Если (MontagePreviewType == EMPT_Normal)
800     Записывает в SectionIdx значение MontagePreviewStartSectionIdx
803   Объявляет — bool bWasPlaying = IsPlayingMontage();
804   Если (! bWasPlaying)
806     Вызывает MontagePreview_Restart()
808   Если (Proxy.GetPlayRate() < 0.f)
810     Вызывает Montage_JumpToSectionsEnd(Montage->GetSectionName(SectionIdx))
812   Иначе
814     Вызывает Montage_JumpToSection(Montage->GetSectionName(SectionIdx))
816   Если (! bWasPlaying)
818     Вызывает MontagePreview_SetPlaying(false)
```

<a id="sym-998545"></a>

## UAnimPreviewInstance::MontagePreview_JumpToEnd

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 823 · function

```
void UAnimPreviewInstance::MontagePreview_JumpToEnd()
```

AST · строки 823–853

```
825 Если (UAnimMontage* Montage = Cast<UAnimMontage>(CurrentAsset))
827   Объявляет — FAnimPreviewInstanceProxy& Proxy = GetProxyOnGameThread<FAnimPreviewInstanceProxy>();
829   Объявляет — int32 SectionIdx = 0;
830   Если (MontagePreviewType == EMPT_Normal)
832     Записывает в SectionIdx значение MontagePreviewStartSectionIdx
835   Объявляет — bool bWasPlaying = IsPlayingMontage();
836   Если (! bWasPlaying)
838     Вызывает MontagePreview_Restart()
840   Если (Proxy.GetPlayRate() < 0.f)
842     Вызывает Montage_JumpToSection(Montage->GetSectionName(MontagePreview_FindLastSection(SectionIdx)))
844   Иначе
846     Вызывает Montage_JumpToSectionsEnd(Montage->GetSectionName(MontagePreview_FindLastSection(SectionIdx)))
848   Если (! bWasPlaying)
850     Вызывает MontagePreview_SetPlaying(false)
```

<a id="sym-998546"></a>

## UAnimPreviewInstance::MontagePreview_JumpToPreviewStart

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 855 · function

```
void UAnimPreviewInstance::MontagePreview_JumpToPreviewStart()
```

AST · строки 855–878

```
857 Если (UAnimMontage* Montage = Cast<UAnimMontage>(CurrentAsset))
859   Объявляет — FAnimPreviewInstanceProxy& Proxy = GetProxyOnGameThread<FAnimPreviewInstanceProxy>();
861   Объявляет — int32 SectionIdx = 0;
862   Если (MontagePreviewType == EMPT_Normal)
864     Записывает в SectionIdx значение MontagePreviewStartSectionIdx
867   Объявляет — bool bWasPlaying = IsPlayingMontage();
868   Если (! bWasPlaying)
870     Вызывает MontagePreview_Restart()
872   Вызывает Montage_JumpToSection(Montage->GetSectionName(Proxy.GetPlayRate() > 0.f? SectionIdx : MontagePreview_FindLastSection(SectionIdx)))
873   Если (! bWasPlaying)
875     Вызывает MontagePreview_SetPlaying(false)
```

<a id="sym-998547"></a>

## UAnimPreviewInstance::MontagePreview_JumpToPosition

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 880 · function

```
void UAnimPreviewInstance::MontagePreview_JumpToPosition(float NewPosition)
```

AST · строки 880–897

```
882 Вызывает SetPosition(NewPosition, false)
883 Если (UAnimMontage* Montage = Cast<UAnimMontage>(CurrentAsset))
885   Объявляет — FAnimPreviewInstanceProxy& Proxy = GetProxyOnGameThread<FAnimPreviewInstanceProxy>();
888   Объявляет — int32 NewMontagePreviewStartSectionIdx = MontagePreview_FindFirstSectionAsInMontage(Montage->GetSectionIndexFromPosition(NewPosition));
889   Если (MontagePreviewStartSectionIdx != NewMontagePreviewStartSectionIdx && MontagePreviewType == EMPT_Normal)
892     Записывает в MontagePreviewStartSectionIdx значение NewMontagePreviewStartSectionIdx
895   Вызывает MontagePreview_SetLooping(Proxy.IsLooping())
```

<a id="sym-998548"></a>

## UAnimPreviewInstance::MontagePreview_RemoveBlendOut

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 899 · function

```
void UAnimPreviewInstance::MontagePreview_RemoveBlendOut()
```

AST · строки 899–905

```
901 Если (FAnimMontageInstance* CurMontageInstance = GetActiveMontageInstance())
903   Записывает в CurMontageInstance->DefaultBlendTimeMultiplier значение 0.0f
```

<a id="sym-998549"></a>

## UAnimPreviewInstance::MontagePreview_PreviewNormal

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 907 · function

```
void UAnimPreviewInstance::MontagePreview_PreviewNormal(int32 FromSectionIdx,bool bPlay)
```

AST · строки 907–941

```
909 Объявляет — UAnimMontage* Montage = Cast<UAnimMontage>(CurrentAsset);
910 Если (Montage && Montage->GetPlayLength() > 0.0f)
912   Объявляет — FAnimPreviewInstanceProxy& Proxy = GetProxyOnGameThread<FAnimPreviewInstanceProxy>();
914   Объявляет — int32 PreviewFromSection = FromSectionIdx;
915   Если (FromSectionIdx != INDEX_NONE)
917     Записывает в MontagePreviewStartSectionIdx значение MontagePreview_FindFirstSectionAsInMontage(FromSectionIdx)
919   Иначе
921     Записывает в FromSectionIdx значение MontagePreviewStartSectionIdx
922     Записывает в PreviewFromSection значение MontagePreviewStartSectionIdx
924   Записывает в MontagePreviewType значение EMPT_Normal
927   Вызывает Montage_Stop(0.0f, Montage)
928   Вызывает Montage_Play(Montage, Proxy.GetPlayRate())
929   Вызывает MontagePreview_SetLoopNormal(Proxy.IsLooping(), FromSectionIdx)
930   Вызывает Montage_JumpToSection(Montage->GetSectionName(PreviewFromSection))
931   Вызывает MontagePreview_RemoveBlendOut()
932   Вызывает Proxy.SetPlaying(bPlay)
934   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveMontageInstance();
935   Если (MontageInstance)
937     Вызывает MontageInstance->SetWeight(1.0f)
938     Записывает в MontageInstance->bPlaying значение Proxy.IsPlaying()
```

<a id="sym-998550"></a>

## UAnimPreviewInstance::MontagePreview_PreviewAllSections

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 943 · function

```
void UAnimPreviewInstance::MontagePreview_PreviewAllSections(bool bPlay)
```

AST · строки 943–966

```
945 Объявляет — UAnimMontage* Montage = Cast<UAnimMontage>(CurrentAsset);
946 Если (Montage && Montage->GetPlayLength() > 0.0f)
948   Объявляет — FAnimPreviewInstanceProxy& Proxy = GetProxyOnGameThread<FAnimPreviewInstanceProxy>();
950   Записывает в MontagePreviewType значение EMPT_AllSections
953   Вызывает Montage_Stop(0.0f, Montage)
954   Вызывает Montage_Play(Montage, Proxy.GetPlayRate())
955   Вызывает MontagePreview_SetLoopAllSections(Proxy.IsLooping())
956   Вызывает MontagePreview_JumpToPreviewStart()
957   Вызывает MontagePreview_RemoveBlendOut()
958   Вызывает Proxy.SetPlaying(bPlay)
959   Объявляет — FAnimMontageInstance* MontageInstance = GetActiveMontageInstance();
960   Если (MontageInstance)
962     Вызывает MontageInstance->SetWeight(1.0f)
963     Записывает в MontageInstance->bPlaying значение Proxy.IsPlaying()
```

<a id="sym-998551"></a>

## UAnimPreviewInstance::MontagePreview_SetLoopNormal

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 968 · function

```
void UAnimPreviewInstance::MontagePreview_SetLoopNormal(bool bIsLooping,int32 PreferSectionIdx)
```

AST · строки 968–1032

```
970 Если (UAnimMontage* Montage = Cast<UAnimMontage>(CurrentAsset))
972   Объявляет — FAnimPreviewInstanceProxy& Proxy = GetProxyOnGameThread<FAnimPreviewInstanceProxy>();
974   Вызывает MontagePreview_ResetSectionsOrder()
976   Если (PreferSectionIdx == INDEX_NONE)
978     Записывает в PreferSectionIdx значение Montage->GetSectionIndexFromPosition(Proxy.GetCurrentTime())
980   Объявляет — int32 TotalSection = Montage->CompositeSections.Num();
981   Если (TotalSection > 0)
983     Объявляет — int PreferedInChain = TotalSection;
984     Объявляет — TArray<bool> AlreadyUsed;
985     Вызывает AlreadyUsed.AddZeroed(TotalSection)
986     Цикл с условием — while (true)
989       Объявляет — int32 NotUsedIdx = 0;
990       Цикл с условием — while (NotUsedIdx < TotalSection)
992         Если (! AlreadyUsed[NotUsedIdx])
994           Выходит из ближайшего цикла или switch — break;
996         Операция — ++ NotUsedIdx
998       Если (NotUsedIdx >= TotalSection)
1000         Выходит из ближайшего цикла или switch — break;
1003       Объявляет — int32 CurSectionIdx = NotUsedIdx;
1004       Объявляет — int32 InChain = 0;
1005       Цикл с условием — while (true)
1008         Если (CurSectionIdx == PreferSectionIdx && InChain < PreferedInChain)
1011           Записывает в PreferedInChain значение InChain
1012           Записывает в PreferSectionIdx значение NotUsedIdx
1014         Записывает в AlreadyUsed[CurSectionIdx] значение true
1015         Объявляет — FName NextSection = Montage->CompositeSections[CurSectionIdx].NextSectionName;
1016         Записывает в CurSectionIdx значение Montage->GetSectionIndex(NextSection)
1017         Если (CurSectionIdx == INDEX_NONE || AlreadyUsed[CurSectionIdx])
1019           Выходит из ближайшего цикла или switch — break;
1021         Операция — ++ InChain
1024       Вызывает SetMontageLoop(Montage, Proxy.IsLooping(), Montage->CompositeSections[NotUsedIdx].SectionName)
1026     Если (Montage->CompositeSections.IsValidIndex(PreferSectionIdx))
1028       Вызывает SetMontageLoop(Montage, Proxy.IsLooping(), Montage->CompositeSections[PreferSectionIdx].SectionName)
```

<a id="sym-998552"></a>

## UAnimPreviewInstance::MontagePreview_SetLoopAllSetupSections

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 1034 · function

```
void UAnimPreviewInstance::MontagePreview_SetLoopAllSetupSections(bool bIsLooping)
```

AST · строки 1034–1089

```
1036 Если (UAnimMontage* Montage = Cast<UAnimMontage>(CurrentAsset))
1038   Объявляет — FAnimPreviewInstanceProxy& Proxy = GetProxyOnGameThread<FAnimPreviewInstanceProxy>();
1040   Вызывает MontagePreview_ResetSectionsOrder()
1042   Объявляет — int32 TotalSection = Montage->CompositeSections.Num();
1043   Если (TotalSection > 0)
1045     Объявляет — FName FirstSection = Montage->CompositeSections[0].SectionName;
1046     Объявляет — FName PreviousSection = FirstSection;
1047     Объявляет — TArray<bool> AlreadyUsed;
1048     Вызывает AlreadyUsed.AddZeroed(TotalSection)
1049     Цикл с условием — while (true)
1052       Объявляет — int32 NotUsedIdx = 0;
1053       Цикл с условием — while (NotUsedIdx < TotalSection)
1055         Если (! AlreadyUsed[NotUsedIdx])
1057           Выходит из ближайшего цикла или switch — break;
1059         Операция — ++ NotUsedIdx
1061       Если (NotUsedIdx >= TotalSection)
1063         Выходит из ближайшего цикла или switch — break;
1066       Объявляет — int CurSectionIdx = NotUsedIdx;
1067       Цикл с условием — while (true)
1069         Записывает в AlreadyUsed[CurSectionIdx] значение true
1070         Объявляет — FName CurrentSection = Montage->CompositeSections[CurSectionIdx].SectionName;
1071         Вызывает Montage_SetNextSection(PreviousSection, CurrentSection)
1072         Записывает в PreviousSection значение CurrentSection
1074         Объявляет — FName NextSection = Montage->CompositeSections[CurSectionIdx].NextSectionName;
1075         Записывает в CurSectionIdx значение Montage->GetSectionIndex(NextSection)
1076         Если (CurSectionIdx == INDEX_NONE || AlreadyUsed[CurSectionIdx])
1078           Выходит из ближайшего цикла или switch — break;
1082     Если (Proxy.IsLooping())
1085       Вызывает Montage_SetNextSection(PreviousSection, FirstSection)
```

<a id="sym-998553"></a>

## UAnimPreviewInstance::MontagePreview_SetLoopAllSections

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 1091 · function

```
void UAnimPreviewInstance::MontagePreview_SetLoopAllSections(bool bIsLooping)
```

AST · строки 1091–1117

```
1093 Если (UAnimMontage* Montage = Cast<UAnimMontage>(CurrentAsset))
1095   Объявляет — FAnimPreviewInstanceProxy& Proxy = GetProxyOnGameThread<FAnimPreviewInstanceProxy>();
1097   Объявляет — int32 TotalSection = Montage->CompositeSections.Num();
1098   Если (TotalSection > 0)
1100     Если (Proxy.IsLooping())
1102       Цикл — for (int i = 0; i < TotalSection; ++ i)
1104         Вызывает Montage_SetNextSection(Montage->CompositeSections[i].SectionName, Montage->CompositeSections[(i+1) % TotalSection].SectionName)
1107     Иначе
1109       Цикл — for (int i = 0; i < TotalSection - 1; ++ i)
1111         Вызывает Montage_SetNextSection(Montage->CompositeSections[i].SectionName, Montage->CompositeSections[i+1].SectionName)
1113       Вызывает Montage_SetNextSection(Montage->CompositeSections[TotalSection - 1].SectionName, NAME_None)
```

<a id="sym-998554"></a>

## UAnimPreviewInstance::MontagePreview_ResetSectionsOrder

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 1119 · function

```
void UAnimPreviewInstance::MontagePreview_ResetSectionsOrder()
```

AST · строки 1119–1130

```
1121 Если (UAnimMontage* Montage = Cast<UAnimMontage>(CurrentAsset))
1123   Объявляет — int32 TotalSection = Montage->CompositeSections.Num();
1125   Цикл — for (int i = 0; i < TotalSection; ++ i)
1127     Вызывает Montage_SetNextSection(Montage->CompositeSections[i].SectionName, Montage->CompositeSections[i].NextSectionName)
```

<a id="sym-998555"></a>

## UAnimPreviewInstance::MontagePreview_FindFirstSectionAsInMontage

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 1132 · function

```
int32 UAnimPreviewInstance::MontagePreview_FindFirstSectionAsInMontage(int32 ForSectionIdx)
```

AST · строки 1132–1173

```
1134 Объявляет — int32 ResultIdx = ForSectionIdx;
1136 Если (UAnimMontage* Montage = Cast<UAnimMontage>(CurrentAsset))
1138   Объявляет — TArray<bool> AlreadyVisited;
1139   Вызывает AlreadyVisited.AddZeroed(Montage->CompositeSections.Num())
1140   Объявляет — bool bFoundResult = false;
1141   Цикл с условием — while (! bFoundResult)
1143     Объявляет — int32 UnusedSectionIdx = INDEX_NONE;
1144     Цикл — for (int32 Idx = 0; Idx < Montage->CompositeSections.Num(); ++ Idx)
1146       Если (! AlreadyVisited[Idx])
1148         Записывает в UnusedSectionIdx значение Idx
1149         Выходит из ближайшего цикла или switch — break;
1152     Если (UnusedSectionIdx == INDEX_NONE)
1154       Выходит из ближайшего цикла или switch — break;
1157     Объявляет — int32 CurrentSectionIdx = UnusedSectionIdx;
1158     Цикл с условием — while (CurrentSectionIdx != INDEX_NONE && ! AlreadyVisited[CurrentSectionIdx])
1160       Если (CurrentSectionIdx == ForSectionIdx)
1162         Записывает в ResultIdx значение UnusedSectionIdx
1163         Записывает в bFoundResult значение true
1164         Выходит из ближайшего цикла или switch — break;
1166       Записывает в AlreadyVisited[CurrentSectionIdx] значение true
1167       Объявляет — FName NextSection = Montage->CompositeSections[CurrentSectionIdx].NextSectionName;
1168       Записывает в CurrentSectionIdx значение Montage->GetSectionIndex(NextSection)
1172 Возвращает ResultIdx
```

<a id="sym-998556"></a>

## UAnimPreviewInstance::MontagePreview_FindLastSection

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 1175 · function

```
int32 UAnimPreviewInstance::MontagePreview_FindLastSection(int32 StartSectionIdx)
```

AST · строки 1175–1198

```
1177 Объявляет — int32 ResultIdx = StartSectionIdx;
1178 Если (UAnimMontage* Montage = Cast<UAnimMontage>(CurrentAsset))
1180   Если (FAnimMontageInstance* CurMontageInstance = GetActiveMontageInstance())
1182     Объявляет — int32 TotalSection = Montage->CompositeSections.Num();
1183     Если (TotalSection > 0)
1185       Объявляет — TArray<bool> AlreadyVisited;
1186       Вызывает AlreadyVisited.AddZeroed(TotalSection)
1187       Объявляет — int32 CurrentSectionIdx = StartSectionIdx;
1188       Цикл с условием — while (CurrentSectionIdx != INDEX_NONE && ! AlreadyVisited[CurrentSectionIdx])
1190         Записывает в AlreadyVisited[CurrentSectionIdx] значение true
1191         Записывает в ResultIdx значение CurrentSectionIdx
1192         Записывает в CurrentSectionIdx значение CurMontageInstance->GetNextSectionID(CurrentSectionIdx)
1197 Возвращает ResultIdx
```

<a id="sym-998557"></a>

## UAnimPreviewInstance::EnableControllers

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 1200 · function

```
void UAnimPreviewInstance::EnableControllers(bool bEnable)
```

AST · строки 1200–1203

```
1202 Вызывает GetProxyOnGameThread<FAnimPreviewInstanceProxy>().EnableControllers(bEnable)
```

<a id="sym-998558"></a>

## UAnimPreviewInstance::CreateAnimInstanceProxy

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 1205 · function

```
FAnimInstanceProxy * UAnimPreviewInstance::CreateAnimInstanceProxy()
```

AST · строки 1205–1208

```
1207 Возвращает new FAnimPreviewInstanceProxy(this)
```

<a id="sym-998559"></a>

## UAnimPreviewInstance::AddImpulseAtLocation

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 1210 · function

```
void UAnimPreviewInstance::AddImpulseAtLocation(FVector Impulse,FVector Location,FName BoneName)
```

AST · строки 1210–1214

```
1212 Объявляет — FAnimPreviewInstanceProxy& Proxy = GetProxyOnGameThread<FAnimPreviewInstanceProxy>();
1213 Вызывает Proxy.AddImpulseAtLocation(Impulse, Location, BoneName)
```

<a id="sym-998560"></a>

## UAnimPreviewInstance::SetDebugSkeletalMeshComponent

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 1216 · function

```
void UAnimPreviewInstance::SetDebugSkeletalMeshComponent(USkeletalMeshComponent * InSkeletalMeshComponent)
```

AST · строки 1216–1223

```
1218 Объявляет — FAnimPreviewInstanceProxy& Proxy = GetProxyOnGameThread<FAnimPreviewInstanceProxy>();
1220 Вызывает Proxy.InitializeObjects(this)
1221 Вызывает Proxy.SetDebugSkeletalMeshComponent(InSkeletalMeshComponent)
1222 Вызывает Proxy.ClearObjects()
```

<a id="sym-998561"></a>

## UAnimPreviewInstance::GetDebugSkeletalMeshComponent

Source/Editor/AnimGraph/Private/AnimPreviewInstance.cpp, строка 1225 · function

```
USkeletalMeshComponent * UAnimPreviewInstance::GetDebugSkeletalMeshComponent() const
```

AST · строки 1225–1228

```
1227 Возвращает GetProxyOnGameThread<FAnimPreviewInstanceProxy>().GetDebugSkeletalMeshComponent()
```

<a id="sym-998562"></a>

## UAnimSequenceTransformProviderLayerStackFactory::UAnimSequenceTransformProviderLayerStackFactory

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderFactories.cpp, строка 6 · function

```
UAnimSequenceTransformProviderLayerStackFactory::UAnimSequenceTransformProviderLayerStackFactory()
```

AST · строки 6–11

```
8 Записывает в SupportedClass значение UAnimSequenceTransformProviderLayerStack::StaticClass()
9 Записывает в bCreateNew значение true
10 Записывает в bEditAfterNew значение true
```

<a id="sym-998563"></a>

## UAnimSequenceTransformProviderLayerStackFactory::GetDisplayName

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderFactories.cpp, строка 13 · function

```
FText UAnimSequenceTransformProviderLayerStackFactory::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_AnimSequenceTransformProviderLayerStack", "Anim Sequence Transform Provider Layer Stack". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_AnimSequenceTransformProviderLayerStack", "Anim Sequence Transform Provider Layer Stack")
```

<a id="sym-998564"></a>

## UAnimSequenceTransformProviderLayerStackFactory::FactoryCreateNew

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderFactories.cpp, строка 18 · function

```
UObject * UAnimSequenceTransformProviderLayerStackFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 18–21

```
20 Возвращает NewObject<UAnimSequenceTransformProviderLayerStack>(InParent, Class, Name, Flags)
```

<a id="sym-998565"></a>

## UAnimSequenceTransformProviderSequenceListFactory::UAnimSequenceTransformProviderSequenceListFactory

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderFactories.cpp, строка 23 · function

```
UAnimSequenceTransformProviderSequenceListFactory::UAnimSequenceTransformProviderSequenceListFactory()
```

AST · строки 23–28

```
25 Записывает в SupportedClass значение UAnimSequenceTransformProviderSequenceList::StaticClass()
26 Записывает в bCreateNew значение true
27 Записывает в bEditAfterNew значение true
```

<a id="sym-998566"></a>

## UAnimSequenceTransformProviderSequenceListFactory::GetDisplayName

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderFactories.cpp, строка 30 · function

```
FText UAnimSequenceTransformProviderSequenceListFactory::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_AnimSequenceTransformProviderSequenceList", "Anim Sequence Transform Provider Sequence List". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_AnimSequenceTransformProviderSequenceList", "Anim Sequence Transform Provider Sequence List")
```

<a id="sym-998567"></a>

## UAnimSequenceTransformProviderSequenceListFactory::FactoryCreateNew

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderFactories.cpp, строка 35 · function

```
UObject * UAnimSequenceTransformProviderSequenceListFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 35–38

```
37 Возвращает NewObject<UAnimSequenceTransformProviderSequenceList>(InParent, Class, Name, Flags)
```

<a id="sym-998568"></a>

## UAnimSequenceTransformProviderBlendSpaceListFactory::UAnimSequenceTransformProviderBlendSpaceListFactory

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderFactories.cpp, строка 40 · function

```
UAnimSequenceTransformProviderBlendSpaceListFactory::UAnimSequenceTransformProviderBlendSpaceListFactory()
```

AST · строки 40–45

```
42 Записывает в SupportedClass значение UAnimSequenceTransformProviderBlendSpaceList::StaticClass()
43 Записывает в bCreateNew значение true
44 Записывает в bEditAfterNew значение true
```

<a id="sym-998569"></a>

## UAnimSequenceTransformProviderBlendSpaceListFactory::GetDisplayName

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderFactories.cpp, строка 47 · function

```
FText UAnimSequenceTransformProviderBlendSpaceListFactory::GetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "UAssetDefinition_AnimSequenceTransformProviderBlendSpaceList", "Anim Sequence Transform Provider Blend Space List". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает NSLOCTEXT("AssetDefinition", "UAssetDefinition_AnimSequenceTransformProviderBlendSpaceList", "Anim Sequence Transform Provider Blend Space List")
```

<a id="sym-998570"></a>

## UAnimSequenceTransformProviderBlendSpaceListFactory::FactoryCreateNew

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderFactories.cpp, строка 52 · function

```
UObject * UAnimSequenceTransformProviderBlendSpaceListFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 52–55

```
54 Возвращает NewObject<UAnimSequenceTransformProviderBlendSpaceList>(InParent, Class, Name, Flags)
```

<a id="sym-998571"></a>

## UAnimSequenceTransformProviderLayerStackFactory::UAnimSequenceTransformProviderLayerStackFactory

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderFactories.h, строка 14 · prototype

```
UAnimSequenceTransformProviderLayerStackFactory::UAnimSequenceTransformProviderLayerStackFactory()
```

[Разбор связанной реализации](symbols-0999.md#sym-998562)

<a id="sym-998572"></a>

## UAnimSequenceTransformProviderLayerStackFactory::GetDisplayName

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderFactories.h, строка 15 · prototype

```
FText UAnimSequenceTransformProviderLayerStackFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0999.md#sym-998563)

<a id="sym-998573"></a>

## UAnimSequenceTransformProviderLayerStackFactory::FactoryCreateNew

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderFactories.h, строка 16 · prototype

```
UObject * UAnimSequenceTransformProviderLayerStackFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0999.md#sym-998564)

<a id="sym-998574"></a>

## UAnimSequenceTransformProviderSequenceListFactory::UAnimSequenceTransformProviderSequenceListFactory

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderFactories.h, строка 25 · prototype

```
UAnimSequenceTransformProviderSequenceListFactory::UAnimSequenceTransformProviderSequenceListFactory()
```

[Разбор связанной реализации](symbols-0999.md#sym-998565)

<a id="sym-998575"></a>

## UAnimSequenceTransformProviderSequenceListFactory::GetDisplayName

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderFactories.h, строка 26 · prototype

```
FText UAnimSequenceTransformProviderSequenceListFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0999.md#sym-998566)

<a id="sym-998576"></a>

## UAnimSequenceTransformProviderSequenceListFactory::FactoryCreateNew

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderFactories.h, строка 27 · prototype

```
UObject * UAnimSequenceTransformProviderSequenceListFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0999.md#sym-998567)

<a id="sym-998577"></a>

## UAnimSequenceTransformProviderBlendSpaceListFactory::UAnimSequenceTransformProviderBlendSpaceListFactory

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderFactories.h, строка 36 · prototype

```
UAnimSequenceTransformProviderBlendSpaceListFactory::UAnimSequenceTransformProviderBlendSpaceListFactory()
```

[Разбор связанной реализации](symbols-0999.md#sym-998568)

<a id="sym-998578"></a>

## UAnimSequenceTransformProviderBlendSpaceListFactory::GetDisplayName

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderFactories.h, строка 37 · prototype

```
FText UAnimSequenceTransformProviderBlendSpaceListFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0999.md#sym-998569)

<a id="sym-998579"></a>

## UAnimSequenceTransformProviderBlendSpaceListFactory::FactoryCreateNew

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderFactories.h, строка 38 · prototype

```
UObject * UAnimSequenceTransformProviderBlendSpaceListFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0999.md#sym-998570)

<a id="sym-998580"></a>

## FAnimSequenceTransformProviderLayerCustomization::MakeInstance

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderLayerCustomization.cpp, строка 9 · function

```
TSharedRef<IPropertyTypeCustomization> FAnimSequenceTransformProviderLayerCustomization::MakeInstance()
```

AST · строки 9–12

```
11 Возвращает MakeShareable(new FAnimSequenceTransformProviderLayerCustomization())
```

<a id="sym-998581"></a>

## FAnimSequenceTransformProviderLayerCustomization::CustomizeHeader

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderLayerCustomization.cpp, строка 14 · function

```
void FAnimSequenceTransformProviderLayerCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & Utils)
```

AST · строки 14–20

```
16 Операция — HeaderRow.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
```

<a id="sym-998582"></a>

## FAnimSequenceTransformProviderLayerCustomization::CustomizeChildren

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderLayerCustomization.cpp, строка 22 · function

```
void FAnimSequenceTransformProviderLayerCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & Utils)
```

AST · строки 22–35

```
24 Объявляет — const int32 LayerIndex = PropertyHandle->GetIndexInArray();
25 Объявляет — const bool bIsBaseLayer = (LayerIndex == 0);
27 Объявляет — uint32 NumChildren = 0;
28 Вызывает PropertyHandle->GetNumChildren(NumChildren)
30 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++)
32   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
33   Вызывает ChildBuilder.AddProperty(ChildHandle).IsEnabled(!bIsBaseLayer)
```

<a id="sym-998583"></a>

## FAnimSequenceTransformProviderLayerCustomization::MakeInstance

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderLayerCustomization.h, строка 10 · prototype

```
TSharedRef<IPropertyTypeCustomization> FAnimSequenceTransformProviderLayerCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0999.md#sym-998580)

<a id="sym-998584"></a>

## FAnimSequenceTransformProviderLayerCustomization::CustomizeHeader

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderLayerCustomization.h, строка 12 · prototype

```
void FAnimSequenceTransformProviderLayerCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & Utils)
```

[Разбор связанной реализации](symbols-0999.md#sym-998581)

<a id="sym-998585"></a>

## FAnimSequenceTransformProviderLayerCustomization::CustomizeChildren

Source/Editor/AnimGraph/Private/AnimSequenceTransformProviderLayerCustomization.h, строка 13 · prototype

```
void FAnimSequenceTransformProviderLayerCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & Utils)
```

[Разбор связанной реализации](symbols-0999.md#sym-998582)

<a id="sym-998586"></a>

## UAnimStateAliasNode::UAnimStateAliasNode

Source/Editor/AnimGraph/Private/AnimStateAliasNode.cpp, строка 29 · function

```
UAnimStateAliasNode::UAnimStateAliasNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 29–34

```
30 Инициализирует — : Super(ObjectInitializer)
32 Записывает в bCanRenameNode значение true
33 Записывает в StateAliasName значение TEXT("Alias")
```

<a id="sym-998587"></a>

## UAnimStateAliasNode::Serialize

Source/Editor/AnimGraph/Private/AnimStateAliasNode.cpp, строка 36 · function

```
void UAnimStateAliasNode::Serialize(FArchive & Ar)
```

AST · строки 36–40

```
38 Вызывает Super::Serialize(Ar)
39 Вызывает RebuildAliasedStateNodeReferences()
```

<a id="sym-998588"></a>

## UAnimStateAliasNode::AllocateDefaultPins

Source/Editor/AnimGraph/Private/AnimStateAliasNode.cpp, строка 42 · function

```
void UAnimStateAliasNode::AllocateDefaultPins()
```

AST · строки 42–46

```
44 Вызывает CreatePin(EGPD_Input, TEXT("Transition"), TEXT("In"))
45 Вызывает CreatePin(EGPD_Output, TEXT("Transition"), TEXT("Out"))
```

<a id="sym-998589"></a>

## UAnimStateAliasNode::ValidateNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimStateAliasNode.cpp, строка 48 · function

```
void UAnimStateAliasNode::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

AST · строки 48–56

```
50 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
52 Если ((GetInputPin()->LinkedTo.Num() > 0) && (bGlobalAlias || AliasedStateNodes.Num() != 1))
54   Вызывает MessageLog.Error(*LOCTEXT("AliasAsEntryState", "A alias (@@) used as a transition's target must alias a single state").ToString(), this)
```

<a id="sym-998590"></a>

## UAnimStateAliasNode::AutowireNewNode

Source/Editor/AnimGraph/Private/AnimStateAliasNode.cpp, строка 58 · function

```
void UAnimStateAliasNode::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 58–69

```
60 Вызывает Super::AutowireNewNode(FromPin)
62 Если (FromPin)
64   Если (GetSchema()->TryCreateConnection(FromPin, GetInputPin()))
66     Вызывает FromPin->GetOwningNode()->NodeConnectionListChanged()
```

<a id="sym-998591"></a>

## UAnimStateAliasNode::PostPasteNode

Source/Editor/AnimGraph/Private/AnimStateAliasNode.cpp, строка 71 · function

```
void UAnimStateAliasNode::PostPasteNode()
```

AST · строки 71–78

```
73 Вызывает Super::PostPasteNode()
76 Объявляет — TSharedPtr<INameValidatorInterface> NameValidator = FNameValidatorFactory::MakeValidator(this);
77 Вызывает NameValidator->FindValidString(StateAliasName)
```

<a id="sym-998592"></a>

## UAnimStateAliasNode::PostPlacedNewNode

Source/Editor/AnimGraph/Private/AnimStateAliasNode.cpp, строка 80 · function

```
void UAnimStateAliasNode::PostPlacedNewNode()
```

AST · строки 80–85

```
83 Объявляет — TSharedPtr<INameValidatorInterface> NameValidator = FNameValidatorFactory::MakeValidator(this);
84 Вызывает NameValidator->FindValidString(StateAliasName)
```

<a id="sym-998593"></a>

## UAnimStateAliasNode::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimStateAliasNode.cpp, строка 87 · function

```
FText UAnimStateAliasNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 87–90

```
89 Возвращает FText::FromString(GetStateName())
```

<a id="sym-998594"></a>

## UAnimStateAliasNode::GetTooltipText

Source/Editor/AnimGraph/Private/AnimStateAliasNode.cpp, строка 92 · function

```
FText UAnimStateAliasNode::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "ConduitNodeTooltip", "This is a conduit, which allows specification of a predicate condition for an entire group of transitions". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает LOCTEXT("ConduitNodeTooltip", "This is a conduit, which allows specification of a predicate condition for an entire group of transitions")
```

<a id="sym-998595"></a>

## UAnimStateAliasNode::GetStateName

Source/Editor/AnimGraph/Private/AnimStateAliasNode.cpp, строка 97 · function

```
FString UAnimStateAliasNode::GetStateName() const
```

AST · строки 97–100

```
99 Возвращает StateAliasName
```

<a id="sym-998596"></a>

## UAnimStateAliasNode::OnRenameNode

Source/Editor/AnimGraph/Private/AnimStateAliasNode.cpp, строка 102 · function

```
void UAnimStateAliasNode::OnRenameNode(const FString & NewName)
```

Выполняет присваивание StateAliasName из NewName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в StateAliasName значение NewName
```

<a id="sym-998597"></a>

## UAnimStateAliasNode::GetInputPin

Source/Editor/AnimGraph/Private/AnimStateAliasNode.cpp, строка 107 · function

```
UEdGraphPin * UAnimStateAliasNode::GetInputPin() const
```

Возвращает результат индексирования Pins значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

AST · строки 107–110

```
109 Возвращает Pins[0]
```

<a id="sym-998598"></a>

## UAnimStateAliasNode::GetOutputPin

Source/Editor/AnimGraph/Private/AnimStateAliasNode.cpp, строка 112 · function

```
UEdGraphPin * UAnimStateAliasNode::GetOutputPin() const
```

Возвращает результат индексирования Pins значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

AST · строки 112–115

```
114 Возвращает Pins[1]
```

<a id="sym-998599"></a>

## UAnimStateAliasNode::GetDesiredNewNodeName

Source/Editor/AnimGraph/Private/AnimStateAliasNode.cpp, строка 117 · function

```
FString UAnimStateAliasNode::GetDesiredNewNodeName() const
```

Возвращает результат TEXT с аргументами "Alias". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает TEXT("Alias")
```

<a id="sym-998600"></a>

## UAnimStateAliasNode::GetJumpTargetForDoubleClick

Source/Editor/AnimGraph/Private/AnimStateAliasNode.cpp, строка 122 · function

```
UObject * UAnimStateAliasNode::GetJumpTargetForDoubleClick() const
```

Возвращает результат GetAliasedState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает GetAliasedState()
```

<a id="sym-998601"></a>

## UAnimStateAliasNode::GetAliasedStates

Source/Editor/AnimGraph/Private/AnimStateAliasNode.cpp, строка 127 · function

```
const TSet<TWeakObjectPtr<UAnimStateNodeBase>> & UAnimStateAliasNode::GetAliasedStates() const
```

Границы Ctags · строки 127–130

```
129 Возвращает AliasedStateNodes
```

<a id="sym-998602"></a>

## UAnimStateAliasNode::GetAliasedStates

Source/Editor/AnimGraph/Private/AnimStateAliasNode.cpp, строка 132 · function

```
TSet<TWeakObjectPtr<UAnimStateNodeBase>> & UAnimStateAliasNode::GetAliasedStates()
```

Границы Ctags · строки 132–135

```
134 Возвращает AliasedStateNodes
```

<a id="sym-998603"></a>

## UAnimStateAliasNode::GetAliasedState

Source/Editor/AnimGraph/Private/AnimStateAliasNode.cpp, строка 137 · function

```
UAnimStateNodeBase * UAnimStateAliasNode::GetAliasedState() const
```

AST · строки 137–160

```
140 Если (bGlobalAlias || (AliasedStateNodes.Num() != 1))
142   Возвращает nullptr
146 Если (UAnimStateNodeBase* AliasedState = AliasedStateNodes.CreateConstIterator()->Get())
148   Если (IsValidChecked(AliasedState))
150     Если (const UEdGraph* Graph = GetGraph())
152       Объявляет — TArray<UAnimStateNodeBase*> StateNodes;
153       Вызывает Graph->GetNodesOfClassEx<UAnimStateNode, UAnimStateNodeBase>(StateNodes)
154       Возвращает StateNodes.Contains(AliasedState) ? AliasedState : nullptr
159 Возвращает nullptr
```

<a id="sym-998604"></a>

## UAnimStateAliasNode::RebuildAliasedStateNodeReferences

Source/Editor/AnimGraph/Private/AnimStateAliasNode.cpp, строка 162 · function

```
void UAnimStateAliasNode::RebuildAliasedStateNodeReferences()
```

AST · строки 162–186

```
164 Объявляет — TSet<TWeakObjectPtr<UAnimStateNodeBase>> NewAliasedStateNodes;
167 Если (const UEdGraph* Graph = Cast<UEdGraph>(GetOuter()))
169   Объявляет — TArray<UAnimStateNodeBase*> StateNodes;
170   Вызывает Graph->GetNodesOfClassEx<UAnimStateNode, UAnimStateNodeBase>(StateNodes)
171   Объявляет — TSet<UAnimStateNodeBase*> StateNodesSet(StateNodes);
173   Цикл — for (auto StateNodeIt = AliasedStateNodes.CreateIterator(); StateNodeIt; ++StateNodeIt)
175     Объявляет — UAnimStateNodeBase* AliasedState = StateNodeIt->Get();
178     Если (IsValid(AliasedState) && StateNodesSet.Contains(AliasedState))
180       Вызывает NewAliasedStateNodes.Add(*StateNodeIt)
184   Записывает в AliasedStateNodes значение NewAliasedStateNodes
```

<a id="sym-998605"></a>

## UAnimStateConduitNode::UAnimStateConduitNode

Source/Editor/AnimGraph/Private/AnimStateConduitNode.cpp, строка 19 · function

```
UAnimStateConduitNode::UAnimStateConduitNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–23

```
20 Инициализирует — : Super(ObjectInitializer)
22 Записывает в bCanRenameNode значение true
```

<a id="sym-998606"></a>

## UAnimStateConduitNode::AllocateDefaultPins

Source/Editor/AnimGraph/Private/AnimStateConduitNode.cpp, строка 25 · function

```
void UAnimStateConduitNode::AllocateDefaultPins()
```

AST · строки 25–29

```
27 Вызывает CreatePin(EGPD_Input, TEXT("Transition"), TEXT("In"))
28 Вызывает CreatePin(EGPD_Output, TEXT("Transition"), TEXT("Out"))
```

<a id="sym-998607"></a>

## UAnimStateConduitNode::AutowireNewNode

Source/Editor/AnimGraph/Private/AnimStateConduitNode.cpp, строка 31 · function

```
void UAnimStateConduitNode::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 31–42

```
33 Вызывает Super::AutowireNewNode(FromPin)
35 Если (FromPin)
37   Если (GetSchema()->TryCreateConnection(FromPin, GetInputPin()))
39     Вызывает FromPin->GetOwningNode()->NodeConnectionListChanged()
```

<a id="sym-998608"></a>

## UAnimStateConduitNode::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimStateConduitNode.cpp, строка 44 · function

```
FText UAnimStateConduitNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 44–47

```
46 Возвращает FText::FromString(GetStateName())
```

<a id="sym-998609"></a>

## UAnimStateConduitNode::GetTooltipText

Source/Editor/AnimGraph/Private/AnimStateConduitNode.cpp, строка 49 · function

```
FText UAnimStateConduitNode::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "ConduitNodeTooltip", "This is a conduit, which allows specification of a predicate condition for an entire group of transitions". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает LOCTEXT("ConduitNodeTooltip", "This is a conduit, which allows specification of a predicate condition for an entire group of transitions")
```

<a id="sym-998610"></a>

## UAnimStateConduitNode::GetStateName

Source/Editor/AnimGraph/Private/AnimStateConduitNode.cpp, строка 54 · function

```
FString UAnimStateConduitNode::GetStateName() const
```

AST · строки 54–57

```
56 Возвращает (BoundGraph != NULL) ? *(BoundGraph->GetName()) : TEXT("(null)")
```

<a id="sym-998611"></a>

## UAnimStateConduitNode::GetInputPin

Source/Editor/AnimGraph/Private/AnimStateConduitNode.cpp, строка 59 · function

```
UEdGraphPin * UAnimStateConduitNode::GetInputPin() const
```

Возвращает результат индексирования Pins значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

AST · строки 59–62

```
61 Возвращает Pins[0]
```

<a id="sym-998612"></a>

## UAnimStateConduitNode::GetOutputPin

Source/Editor/AnimGraph/Private/AnimStateConduitNode.cpp, строка 64 · function

```
UEdGraphPin * UAnimStateConduitNode::GetOutputPin() const
```

Возвращает результат индексирования Pins значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

AST · строки 64–67

```
66 Возвращает Pins[1]
```

<a id="sym-998613"></a>

## UAnimStateConduitNode::PostPlacedNewNode

Source/Editor/AnimGraph/Private/AnimStateConduitNode.cpp, строка 69 · function

```
void UAnimStateConduitNode::PostPlacedNewNode()
```

AST · строки 69–95

```
72 Вызывает check(BoundGraph == NULL)
73 Записывает в BoundGraph значение FBlueprintEditorUtils::CreateNewGraph( this, NAME_None, UAnimationTransitionGraph::StaticClass(), UAnimationConduitGraphSchema::StaticClass())
78 Вызывает check(BoundGraph)
81 Объявляет — TSharedPtr<INameValidatorInterface> NameValidator = FNameValidatorFactory::MakeValidator(this);
82 Вызывает FBlueprintEditorUtils::RenameGraphWithSuggestion(BoundGraph, NameValidator, TEXT("Conduit"))
85 Объявляет — const UEdGraphSchema* Schema = BoundGraph->GetSchema();
86 Вызывает Schema->CreateDefaultNodesForGraph(*BoundGraph)
89 Объявляет — UEdGraph* ParentGraph = GetGraph();
91 Если (ParentGraph->SubGraphs.Find(BoundGraph) == INDEX_NONE)
93   Вызывает ParentGraph->SubGraphs.Add(BoundGraph)
```

<a id="sym-998614"></a>

## UAnimStateConduitNode::DestroyNode

Source/Editor/AnimGraph/Private/AnimStateConduitNode.cpp, строка 97 · function

```
void UAnimStateConduitNode::DestroyNode()
```

AST · строки 97–109

```
99 Объявляет — UEdGraph* GraphToRemove = BoundGraph;
101 Записывает в BoundGraph значение NULL
102 Вызывает Super::DestroyNode()
104 Если (GraphToRemove)
106   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(this);
107   Вызывает FBlueprintEditorUtils::RemoveGraph(Blueprint, GraphToRemove, EGraphRemoveFlags::Recompile)
```

<a id="sym-998615"></a>

## UAnimStateConduitNode::ValidateNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimStateConduitNode.cpp, строка 111 · function

```
void UAnimStateConduitNode::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

AST · строки 111–131

```
113 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
115 Объявляет — UAnimationTransitionGraph* TransGraph = CastChecked<UAnimationTransitionGraph>(BoundGraph);
116 Объявляет — UAnimGraphNode_TransitionResult* ResultNode = TransGraph->GetResultNode();
117 Вызывает check(ResultNode)
119 Если (ResultNode->HasBinding(GET_MEMBER_NAME_CHECKED(FAnimNode_TransitionResult, bCanEnterTransition)))
123 Иначе
125   Объявляет — UEdGraphPin* BoolResultPin = ResultNode->Pins[0];
126   Если ((BoolResultPin->LinkedTo.Num() == 0) && (BoolResultPin->DefaultValue.ToBool() == false))
128     Вызывает MessageLog.Warning(TEXT("@@ will never be taken, please connect something to @@"), this, BoolResultPin)
```

<a id="sym-998616"></a>

## UAnimStateConduitNode::GetDesiredNewNodeName

Source/Editor/AnimGraph/Private/AnimStateConduitNode.cpp, строка 133 · function

```
FString UAnimStateConduitNode::GetDesiredNewNodeName() const
```

Возвращает результат TEXT с аргументами "Conduit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает TEXT("Conduit")
```

<a id="sym-998617"></a>

## UAnimStateConduitNode::PostPasteNode

Source/Editor/AnimGraph/Private/AnimStateConduitNode.cpp, строка 138 · function

```
void UAnimStateConduitNode::PostPasteNode()
```

AST · строки 138–144

```
141 Объявляет — TSharedPtr<INameValidatorInterface> NameValidator = FNameValidatorFactory::MakeValidator(this);
142 Вызывает FBlueprintEditorUtils::RenameGraphWithSuggestion(BoundGraph, NameValidator, GetStateName())
143 Вызывает Super::PostPasteNode()
```

<a id="sym-998618"></a>

## UAnimStateEntryNode::UAnimStateEntryNode

Source/Editor/AnimGraph/Private/AnimStateEntryNode.cpp, строка 24 · function

```
UAnimStateEntryNode::UAnimStateEntryNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–27

```
25 Инициализирует — : Super(ObjectInitializer)
26 Пустое тело функции.
```

<a id="sym-998619"></a>

## UAnimStateEntryNode::AllocateDefaultPins

Source/Editor/AnimGraph/Private/AnimStateEntryNode.cpp, строка 29 · function

```
void UAnimStateEntryNode::AllocateDefaultPins()
```

AST · строки 29–32

```
31 Объявляет — UEdGraphPin* Outputs = CreatePin(EGPD_Output, UAnimationStateMachineSchema::PC_Exec, TEXT("Entry"));
```

<a id="sym-998620"></a>

## UAnimStateEntryNode::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimStateEntryNode.cpp, строка 34 · function

```
FText UAnimStateEntryNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 34–38

```
36 Объявляет — UEdGraph* Graph = GetGraph();
37 Возвращает FText::FromString(Graph->GetName())
```

<a id="sym-998621"></a>

## UAnimStateEntryNode::GetTooltipText

Source/Editor/AnimGraph/Private/AnimStateEntryNode.cpp, строка 40 · function

```
FText UAnimStateEntryNode::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "StateEntryNodeTooltip", "Entry point for state machine". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает LOCTEXT("StateEntryNodeTooltip", "Entry point for state machine")
```

<a id="sym-998622"></a>

## UAnimStateEntryNode::GetOutputNode

Source/Editor/AnimGraph/Private/AnimStateEntryNode.cpp, строка 45 · function

```
UEdGraphNode * UAnimStateEntryNode::GetOutputNode() const
```

AST · строки 45–56

```
47 Если (Pins.Num() > 0 && Pins[0] != NULL)
49   Вызывает check(Pins[0]->LinkedTo.Num() <= 1)
50   Если (Pins[0]->LinkedTo.Num() > 0 && Pins[0]->LinkedTo[0]->GetOwningNode() != NULL)
52     Возвращает Pins[0]->LinkedTo[0]->GetOwningNode()
55 Возвращает NULL
```

<a id="sym-998623"></a>

## UAnimStateEntryNode::GetOutputPin

Source/Editor/AnimGraph/Private/AnimStateEntryNode.cpp, строка 58 · function

```
UEdGraphPin * UAnimStateEntryNode::GetOutputPin() const
```

AST · строки 58–61

```
60 Возвращает FindPinChecked(TEXT("Entry"), EGPD_Output)
```

<a id="sym-998624"></a>

## UAnimStateNode::UAnimStateNode

Source/Editor/AnimGraph/Private/AnimStateNode.cpp, строка 25 · function

```
UAnimStateNode::UAnimStateNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–30

```
26 Инициализирует — : Super(ObjectInitializer)
28 Записывает в bCanRenameNode значение true
29 Записывает в bAlwaysResetOnEntry значение false
```

<a id="sym-998625"></a>

## UAnimStateNode::AllocateDefaultPins

Source/Editor/AnimGraph/Private/AnimStateNode.cpp, строка 32 · function

```
void UAnimStateNode::AllocateDefaultPins()
```

AST · строки 32–36

```
34 Объявляет — UEdGraphPin* Inputs = CreatePin(EGPD_Input, TEXT("Transition"), TEXT("In"));
35 Объявляет — UEdGraphPin* Outputs = CreatePin(EGPD_Output, TEXT("Transition"), TEXT("Out"));
```

<a id="sym-998626"></a>

## UAnimStateNode::AutowireNewNode

Source/Editor/AnimGraph/Private/AnimStateNode.cpp, строка 38 · function

```
void UAnimStateNode::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 38–50

```
40 Вызывает Super::AutowireNewNode(FromPin)
43 Если (FromPin)
45   Если (GetSchema()->TryCreateConnection(FromPin, GetInputPin()))
47     Вызывает FromPin->GetOwningNode()->NodeConnectionListChanged()
```

<a id="sym-998627"></a>

## UAnimStateNode::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimStateNode.cpp, строка 52 · function

```
FText UAnimStateNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 52–55

```
54 Возвращает FText::FromString(GetStateName())
```

<a id="sym-998628"></a>

## UAnimStateNode::GetTooltipText

Source/Editor/AnimGraph/Private/AnimStateNode.cpp, строка 57 · function

```
FText UAnimStateNode::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimStateNode_Tooltip", "This is a state". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает LOCTEXT("AnimStateNode_Tooltip", "This is a state")
```

<a id="sym-998629"></a>

## UAnimStateNode::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimStateNode.cpp, строка 62 · function

```
void UAnimStateNode::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 62–70

```
64 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
65 Если (PropertyName == FName(TEXT("StateType")))
69 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-998630"></a>

## UAnimStateNode::GetStateName

Source/Editor/AnimGraph/Private/AnimStateNode.cpp, строка 73 · function

```
FString UAnimStateNode::GetStateName() const
```

AST · строки 73–76

```
75 Возвращает (BoundGraph != NULL) ? *(BoundGraph->GetName()) : TEXT("(null)")
```

<a id="sym-998631"></a>

## UAnimStateNode::GetInputPin

Source/Editor/AnimGraph/Private/AnimStateNode.cpp, строка 79 · function

```
UEdGraphPin * UAnimStateNode::GetInputPin() const
```

Возвращает результат индексирования Pins значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

AST · строки 79–82

```
81 Возвращает Pins[0]
```

<a id="sym-998632"></a>

## UAnimStateNode::GetOutputPin

Source/Editor/AnimGraph/Private/AnimStateNode.cpp, строка 85 · function

```
UEdGraphPin * UAnimStateNode::GetOutputPin() const
```

Возвращает результат индексирования Pins значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа Pins.

AST · строки 85–88

```
87 Возвращает Pins[1]
```

<a id="sym-998633"></a>

## UAnimStateNode::GetPoseSinkPinInsideState

Source/Editor/AnimGraph/Private/AnimStateNode.cpp, строка 90 · function

```
UEdGraphPin * UAnimStateNode::GetPoseSinkPinInsideState() const
```

AST · строки 90–100

```
92 Если (UAnimationStateGraph* StateGraph = Cast<UAnimationStateGraph>(BoundGraph))
94   Возвращает (StateGraph->MyResultNode != NULL) ? StateGraph->MyResultNode->FindPin(TEXT("Result")) : NULL
96 Иначе
98   Возвращает NULL
```

<a id="sym-998634"></a>

## UAnimStateNode::GetResultNodeInsideState

Source/Editor/AnimGraph/Private/AnimStateNode.cpp, строка 102 · function

```
UAnimGraphNode_StateResult * UAnimStateNode::GetResultNodeInsideState() const
```

AST · строки 102–112

```
104 Если (UAnimationStateGraph* StateGraph = Cast<UAnimationStateGraph>(BoundGraph))
106   Возвращает StateGraph->MyResultNode
108 Иначе
110   Возвращает nullptr
```

<a id="sym-998635"></a>

## UAnimStateNode::PostPasteNode

Source/Editor/AnimGraph/Private/AnimStateNode.cpp, строка 114 · function

```
void UAnimStateNode::PostPasteNode()
```

AST · строки 114–128

```
117 Объявляет — TSharedPtr<INameValidatorInterface> NameValidator = FNameValidatorFactory::MakeValidator(this);
118 Вызывает FBlueprintEditorUtils::RenameGraphWithSuggestion(BoundGraph, NameValidator, GetStateName())
120 Перебор — for (UEdGraphNode* GraphNode : BoundGraph->Nodes)
122   Вызывает GraphNode->CreateNewGuid()
123   Вызывает GraphNode->PostPasteNode()
124   Вызывает GraphNode->ReconstructNode()
127 Вызывает Super::PostPasteNode()
```

<a id="sym-998636"></a>

## UAnimStateNode::PostPlacedNewNode

Source/Editor/AnimGraph/Private/AnimStateNode.cpp, строка 130 · function

```
void UAnimStateNode::PostPlacedNewNode()
```

AST · строки 130–156

```
133 Вызывает check(BoundGraph == NULL)
134 Записывает в BoundGraph значение FBlueprintEditorUtils::CreateNewGraph( this, NAME_None, UAnimationStateGraph::StaticClass(), UAnimationStateGraphSchema::StaticClass())
139 Вызывает check(BoundGraph)
142 Объявляет — TSharedPtr<INameValidatorInterface> NameValidator = FNameValidatorFactory::MakeValidator(this);
143 Вызывает FBlueprintEditorUtils::RenameGraphWithSuggestion(BoundGraph, NameValidator, TEXT("State"))
146 Объявляет — const UEdGraphSchema* Schema = BoundGraph->GetSchema();
147 Вызывает Schema->CreateDefaultNodesForGraph(*BoundGraph)
150 Объявляет — UEdGraph* ParentGraph = GetGraph();
152 Если (ParentGraph->SubGraphs.Find(BoundGraph) == INDEX_NONE)
154   Вызывает ParentGraph->SubGraphs.Add(BoundGraph)
```

<a id="sym-998637"></a>

## UAnimStateNode::DestroyNode

Source/Editor/AnimGraph/Private/AnimStateNode.cpp, строка 158 · function

```
void UAnimStateNode::DestroyNode()
```

AST · строки 158–170

```
160 Объявляет — UEdGraph* GraphToRemove = BoundGraph;
162 Записывает в BoundGraph значение NULL
163 Вызывает Super::DestroyNode()
165 Если (GraphToRemove)
167   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(this);
168   Вызывает FBlueprintEditorUtils::RemoveGraph(Blueprint, GraphToRemove, EGraphRemoveFlags::Recompile)
```

<a id="sym-998638"></a>

## UAnimStateNode::GetNodeContextMenuActions

Source/Editor/AnimGraph/Private/AnimStateNode.cpp, строка 172 · function

```
void UAnimStateNode::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 172–180

```
176 Объявляет — FToolMenuSection& Section = Menu->AddSection("AnimStateNode", LOCTEXT("AnimStateNodeHeading", "State"));
177 Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().SetActiveState)
178 Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().CreateSelfTransition)
```

<a id="sym-998639"></a>

## FAnimStateNodeNameValidator::FAnimStateNodeNameValidator

Source/Editor/AnimGraph/Private/AnimStateNodeBase.cpp, строка 25 · function

```
FAnimStateNodeNameValidator::FAnimStateNodeNameValidator(const UAnimStateNodeBase * InStateNode)
```

AST · строки 25–61

```
26 Инициализирует — : FStringSetNameValidator(FString())
28 Вызывает Names.Add(TEXT("None"))
30 Объявляет — TArray<UAnimStateNodeBase*> Nodes;
31 Объявляет — UAnimationStateMachineGraph* StateMachine = CastChecked<UAnimationStateMachineGraph>(InStateNode->GetOuter());
33 Вызывает StateMachine->GetNodesOfClass<UAnimStateNodeBase>(Nodes)
34 Цикл — for (auto NodeIt = Nodes.CreateIterator(); NodeIt; ++NodeIt)
36   Объявляет — auto Node = *NodeIt;
37   Если (Node != InStateNode)
39     Вызывает Names.Add(Node->GetStateName())
44 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(StateMachine);
46 Если (Blueprint)
48   Объявляет — UClass* TargetClass = *Blueprint->SkeletonGeneratedClass;
49   Если (TargetClass)
51     Объявляет — IAnimClassInterface* AnimClassInterface = IAnimClassInterface::GetFromClass(TargetClass);
52     Перебор — for (const FAnimBlueprintFunction& AnimBlueprintFunction : AnimClassInterface->GetAnimBlueprintFunctions())
54       Если (AnimBlueprintFunction.Name != UEdGraphSchema_K2::GN_AnimGraph)
56         Вызывает Names.Add(AnimBlueprintFunction.Name.ToString())
```

<a id="sym-998640"></a>

## UAnimStateNodeBase::UAnimStateNodeBase

Source/Editor/AnimGraph/Private/AnimStateNodeBase.cpp, строка 67 · function

```
UAnimStateNodeBase::UAnimStateNodeBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 67–70

```
68 Инициализирует — : Super(ObjectInitializer)
69 Пустое тело функции.
```

<a id="sym-998641"></a>

## UAnimStateNodeBase::PostPasteNode

Source/Editor/AnimGraph/Private/AnimStateNodeBase.cpp, строка 72 · function

```
void UAnimStateNodeBase::PostPasteNode()
```

AST · строки 72–102

```
74 Вызывает Super::PostPasteNode()
76 Перебор — for(UEdGraph* SubGraph : GetSubGraphs())
78   Если (SubGraph)
81     Объявляет — UEdGraph* ParentGraph = GetGraph();
83     Если (ParentGraph->SubGraphs.Find(SubGraph) == INDEX_NONE)
85       Вызывает ParentGraph->SubGraphs.Add(SubGraph)
88     Перебор — for (UEdGraphNode* SubGraphNode : SubGraph->Nodes)
90       Вызывает SubGraphNode->CreateNewGuid()
91       Вызывает SubGraphNode->PostPasteNode()
92       Вызывает SubGraphNode->ReconstructNode()
96     Вызывает SubGraph->SetFlags(RF_Transactional)
98     Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(ParentGraph);
99     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
```

<a id="sym-998642"></a>

## UAnimStateNodeBase::GetJumpTargetForDoubleClick

Source/Editor/AnimGraph/Private/AnimStateNodeBase.cpp, строка 104 · function

```
UObject * UAnimStateNodeBase::GetJumpTargetForDoubleClick() const
```

AST · строки 104–109

```
106 Объявляет — TArray<UEdGraph*> SubGraphs = GetSubGraphs();
107 Вызывает check(SubGraphs.Num() > 0)
108 Возвращает SubGraphs[0]
```

<a id="sym-998643"></a>

## UAnimStateNodeBase::CanJumpToDefinition

Source/Editor/AnimGraph/Private/AnimStateNodeBase.cpp, строка 111 · function

```
bool UAnimStateNodeBase::CanJumpToDefinition() const
```

AST · строки 111–114

```
113 Возвращает GetJumpTargetForDoubleClick() != nullptr
```

<a id="sym-998644"></a>

## UAnimStateNodeBase::JumpToDefinition

Source/Editor/AnimGraph/Private/AnimStateNodeBase.cpp, строка 116 · function

```
void UAnimStateNodeBase::JumpToDefinition() const
```

AST · строки 116–122

```
118 Если (UObject* HyperlinkTarget = GetJumpTargetForDoubleClick())
120   Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(HyperlinkTarget)
```

<a id="sym-998645"></a>

## UAnimStateNodeBase::CanCreateUnderSpecifiedSchema

Source/Editor/AnimGraph/Private/AnimStateNodeBase.cpp, строка 124 · function

```
bool UAnimStateNodeBase::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

AST · строки 124–127

```
126 Возвращает Schema->IsA(UAnimationStateMachineSchema::StaticClass())
```

<a id="sym-998646"></a>

## UAnimStateNodeBase::OnRenameNode

Source/Editor/AnimGraph/Private/AnimStateNodeBase.cpp, строка 129 · function

```
void UAnimStateNodeBase::OnRenameNode(const FString & NewName)
```

AST · строки 129–134

```
131 Объявляет — TArray<UEdGraph*> SubGraphs = GetSubGraphs();
132 Вызывает check(SubGraphs.Num() > 0)
133 Вызывает FBlueprintEditorUtils::RenameGraph(SubGraphs[0], NewName)
```

<a id="sym-998647"></a>

## UAnimStateNodeBase::MakeNameValidator

Source/Editor/AnimGraph/Private/AnimStateNodeBase.cpp, строка 136 · function

```
TSharedPtr<class INameValidatorInterface> UAnimStateNodeBase::MakeNameValidator() const
```

AST · строки 136–139

```
138 Возвращает MakeShareable(new FAnimStateNodeNameValidator(this))
```

<a id="sym-998648"></a>

## UAnimStateNodeBase::GetDocumentationLink

Source/Editor/AnimGraph/Private/AnimStateNodeBase.cpp, строка 141 · function

```
FString UAnimStateNodeBase::GetDocumentationLink() const
```

Возвращает результат TEXT с аргументами "Shared/GraphNodes/AnimationStateMachine". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает TEXT("Shared/GraphNodes/AnimationStateMachine")
```

<a id="sym-998649"></a>

## UAnimStateNodeBase::Serialize

Source/Editor/AnimGraph/Private/AnimStateNodeBase.cpp, строка 146 · function

```
void UAnimStateNodeBase::Serialize(FArchive & Ar)
```

AST · строки 146–150

```
148 Вызывает Super::Serialize(Ar)
149 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
```

<a id="sym-998650"></a>

## UAnimStateNodeBase::PostLoad

Source/Editor/AnimGraph/Private/AnimStateNodeBase.cpp, строка 152 · function

```
void UAnimStateNodeBase::PostLoad()
```

AST · строки 152–175

```
154 Вызывает Super::PostLoad()
156 Объявляет — const int32 CustomVersion = GetLinkerCustomVersion(FFrameworkObjectVersion::GUID);
158 Если (CustomVersion < FFrameworkObjectVersion::FixNonTransactionalPins)
160   Объявляет — int32 BrokenPinCount = 0;
161   Перебор — for(UEdGraphPin_Deprecated* Pin : DeprecatedPins)
163     Если (!Pin->HasAnyFlags(RF_Transactional))
165       Операция — ++BrokenPinCount
166       Вызывает Pin->SetFlags(Pin->GetFlags() | RF_Transactional)
170   Если (BrokenPinCount > 0)
172     Вызывает UE_LOGF(LogAnimation, Log, "Fixed %d non-transactional pins in %ls", BrokenPinCount, *GetName())
```

<a id="sym-998651"></a>

## UAnimStateNodeBase::GetTransitionList

Source/Editor/AnimGraph/Private/AnimStateNodeBase.cpp, строка 177 · function

```
void UAnimStateNodeBase::GetTransitionList(TArray<UAnimStateTransitionNode * > & OutTransitions,bool bWantSortedList) const
```

AST с фрагментами · строки 177–217

```
180 Цикл — for (int32 LinkIndex = 0; LinkIndex < Pins[1]->LinkedTo.Num(); ++LinkIndex)
182   Объявляет — UEdGraphNode* TargetNode = Pins[1]->LinkedTo[LinkIndex]->GetOwningNode();
183   Если (UAnimStateTransitionNode* Transition = Cast<UAnimStateTransitionNode>(TargetNode))
185     Вызывает OutTransitions.Add(Transition)
191 Цикл — for (int32 LinkIndex = 0; LinkIndex < Pins[0]->LinkedTo.Num(); ++LinkIndex)
193   Объявляет — UEdGraphNode* TargetNode = Pins[0]->LinkedTo[LinkIndex]->GetOwningNode();
194   Если (UAnimStateTransitionNode* Transition = Cast<UAnimStateTransitionNode>(TargetNode))
197     Если (Transition->Bidirectional)
199       Вызывает OutTransitions.Add(Transition)
205 Если (bWantSortedList)
207   Операция — struct FCompareTransitionsByPriority { FORCEINLINE bool operator()(const UAnimStateTransitionNode& A, const UAnimStateTransitionNode& B) const { return A.PriorityOrder < B.PriorityOrder; } }
215   Вызывает OutTransitions.Sort(FCompareTransitionsByPriority())
```

<a id="sym-998652"></a>

## UAnimStateNodeBase::GetTransitionList::FCompareTransitionsByPriority::operator ()

Source/Editor/AnimGraph/Private/AnimStateNodeBase.cpp, строка 209 · function

```
bool UAnimStateNodeBase::GetTransitionList::FCompareTransitionsByPriority::operator ()(const UAnimStateTransitionNode & A,const UAnimStateTransitionNode & B) const
```

Результат определяет оператор < для левого операнда A.PriorityOrder и правого операнда B.PriorityOrder.

AST · строки 209–212

```
211 Возвращает A.PriorityOrder < B.PriorityOrder
```

<a id="sym-998653"></a>

## UAnimStateNodeBase::GetAnimBlueprint

Source/Editor/AnimGraph/Private/AnimStateNodeBase.cpp, строка 219 · function

```
UAnimBlueprint * UAnimStateNodeBase::GetAnimBlueprint() const
```

AST · строки 219–223

```
221 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNode(this);
222 Возвращает CastChecked<UAnimBlueprint>(Blueprint)
```

<a id="sym-998654"></a>

## IAnimStateTransitionNodeSharedDataHelper::UpdateSharedData

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 40 · prototype

```
void IAnimStateTransitionNodeSharedDataHelper::UpdateSharedData(UAnimStateTransitionNode * Node,TSharedPtr<INameValidatorInterface> NameValidator)
```

[Разбор связанной реализации](symbols-0999.md#sym-998709)

<a id="sym-998655"></a>

## IAnimStateTransitionNodeSharedDataHelper::MakeSureGuidExists

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 41 · prototype

```
void IAnimStateTransitionNodeSharedDataHelper::MakeSureGuidExists(UAnimStateTransitionNode * Node)
```

[Разбор связанной реализации](symbols-0999.md#sym-998710)

<a id="sym-998656"></a>

## IAnimStateTransitionNodeSharedDataHelper::CheckIfNodesShouldShareData

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 44 · prototype

```
bool IAnimStateTransitionNodeSharedDataHelper::CheckIfNodesShouldShareData(const UAnimStateTransitionNode * NodeA,const UAnimStateTransitionNode * NodeB)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-998657"></a>

## IAnimStateTransitionNodeSharedDataHelper::CheckIfHasDataToShare

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 45 · prototype

```
bool IAnimStateTransitionNodeSharedDataHelper::CheckIfHasDataToShare(const UAnimStateTransitionNode * Node)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-998658"></a>

## IAnimStateTransitionNodeSharedDataHelper::ShareData

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 46 · prototype

```
void IAnimStateTransitionNodeSharedDataHelper::ShareData(UAnimStateTransitionNode * NodeWhoWantsToShare,const UAnimStateTransitionNode * ShareFrom)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-998659"></a>

## IAnimStateTransitionNodeSharedDataHelper::AccessShareDataName

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 47 · prototype

```
FString & IAnimStateTransitionNodeSharedDataHelper::AccessShareDataName(UAnimStateTransitionNode * Node)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-998660"></a>

## IAnimStateTransitionNodeSharedDataHelper::AccessShareDataGuid

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 48 · prototype

```
FGuid & IAnimStateTransitionNodeSharedDataHelper::AccessShareDataGuid(UAnimStateTransitionNode * Node)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-998661"></a>

## FAnimStateTransitionNodeSharedRulesHelper::CheckIfNodesShouldShareData

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 57 · prototype

```
bool FAnimStateTransitionNodeSharedRulesHelper::CheckIfNodesShouldShareData(const UAnimStateTransitionNode * NodeA,const UAnimStateTransitionNode * NodeB)
```

[Разбор связанной реализации](symbols-0999.md#sym-998711)

<a id="sym-998662"></a>

## FAnimStateTransitionNodeSharedRulesHelper::CheckIfHasDataToShare

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 58 · prototype

```
bool FAnimStateTransitionNodeSharedRulesHelper::CheckIfHasDataToShare(const UAnimStateTransitionNode * Node)
```

[Разбор связанной реализации](symbols-0999.md#sym-998712)

<a id="sym-998663"></a>

## FAnimStateTransitionNodeSharedRulesHelper::ShareData

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 59 · prototype

```
void FAnimStateTransitionNodeSharedRulesHelper::ShareData(UAnimStateTransitionNode * NodeWhoWantsToShare,const UAnimStateTransitionNode * ShareFrom)
```

[Разбор связанной реализации](symbols-0999.md#sym-998713)

<a id="sym-998664"></a>

## FAnimStateTransitionNodeSharedRulesHelper::AccessShareDataName

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 60 · prototype

```
FString & FAnimStateTransitionNodeSharedRulesHelper::AccessShareDataName(UAnimStateTransitionNode * Node)
```

[Разбор связанной реализации](symbols-0999.md#sym-998714)

<a id="sym-998665"></a>

## FAnimStateTransitionNodeSharedRulesHelper::AccessShareDataGuid

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 61 · prototype

```
FGuid & FAnimStateTransitionNodeSharedRulesHelper::AccessShareDataGuid(UAnimStateTransitionNode * Node)
```

[Разбор связанной реализации](symbols-0999.md#sym-998715)

<a id="sym-998666"></a>

## FAnimStateTransitionNodeSharedCrossfadeHelper::CheckIfNodesShouldShareData

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 70 · prototype

```
bool FAnimStateTransitionNodeSharedCrossfadeHelper::CheckIfNodesShouldShareData(const UAnimStateTransitionNode * NodeA,const UAnimStateTransitionNode * NodeB)
```

[Разбор связанной реализации](symbols-0999.md#sym-998716)

<a id="sym-998667"></a>

## FAnimStateTransitionNodeSharedCrossfadeHelper::CheckIfHasDataToShare

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 71 · prototype

```
bool FAnimStateTransitionNodeSharedCrossfadeHelper::CheckIfHasDataToShare(const UAnimStateTransitionNode * Node)
```

[Разбор связанной реализации](symbols-0999.md#sym-998717)

<a id="sym-998668"></a>

## FAnimStateTransitionNodeSharedCrossfadeHelper::ShareData

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 72 · prototype

```
void FAnimStateTransitionNodeSharedCrossfadeHelper::ShareData(UAnimStateTransitionNode * NodeWhoWantsToShare,const UAnimStateTransitionNode * ShareFrom)
```

[Разбор связанной реализации](symbols-0999.md#sym-998718)

<a id="sym-998669"></a>

## FAnimStateTransitionNodeSharedCrossfadeHelper::AccessShareDataName

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 73 · prototype

```
FString & FAnimStateTransitionNodeSharedCrossfadeHelper::AccessShareDataName(UAnimStateTransitionNode * Node)
```

[Разбор связанной реализации](symbols-0999.md#sym-998719)

<a id="sym-998670"></a>

## FAnimStateTransitionNodeSharedCrossfadeHelper::AccessShareDataGuid

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 74 · prototype

```
FGuid & FAnimStateTransitionNodeSharedCrossfadeHelper::AccessShareDataGuid(UAnimStateTransitionNode * Node)
```

[Разбор связанной реализации](symbols-0999.md#sym-998720)

<a id="sym-998671"></a>

## UAnimStateTransitionNode::UAnimStateTransitionNode

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 80 · function

```
UAnimStateTransitionNode::UAnimStateTransitionNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 80–100

```
81 Инициализирует — : Super(ObjectInitializer)
84 Записывает в CrossfadeDuration значение 0.2f
85 Записывает в BlendMode значение EAlphaBlendOption::HermiteCubic
86 Записывает в bAutomaticRuleBasedOnSequencePlayerInState значение false
87 Записывает в AutomaticRuleTriggerTime значение -1.f
88 Записывает в MinTimeBeforeReentry значение -1.f
89 Записывает в bSharedRules значение false
90 Вызывает SharedRulesGuid.Invalidate()
91 Записывает в bSharedCrossfade значение false
92 Записывает в SharedCrossfadeIdx значение INDEX_NONE
93 Вызывает SharedCrossfadeGuid.Invalidate()
94 Записывает в Bidirectional значение false
95 Записывает в bDisabled значение false
96 Записывает в bOnlyEvaluateWhenActive значение false
97 Записывает в PriorityOrder значение 1
98 Записывает в LogicType значение ETransitionLogicType::TLT_StandardBlend
99 Записывает в bAllowInertializationForSelfTransitions значение false
```

<a id="sym-998672"></a>

## UAnimStateTransitionNode::AllocateDefaultPins

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 102 · function

```
void UAnimStateTransitionNode::AllocateDefaultPins()
```

AST · строки 102–108

```
104 Объявляет — UEdGraphPin* Inputs = CreatePin(EGPD_Input, TEXT("Transition"), TEXT("In"));
105 Записывает в Inputs->bHidden значение true
106 Объявляет — UEdGraphPin* Outputs = CreatePin(EGPD_Output, TEXT("Transition"), TEXT("Out"));
107 Записывает в Outputs->bHidden значение true
```

<a id="sym-998673"></a>

## UAnimStateTransitionNode::PostPlacedNewNode

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 110 · function

```
void UAnimStateTransitionNode::PostPlacedNewNode()
```

AST · строки 110–116

```
112 Вызывает CreateBoundGraph()
115 Записывает в bAllowInertializationForSelfTransitions значение true
```

<a id="sym-998674"></a>

## UAnimStateTransitionNode::PostLoad

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 118 · function

```
void UAnimStateTransitionNode::PostLoad()
```

AST с фрагментами · строки 118–174

```
120 Вызывает Super::PostLoad()
123 Если (bSharedRules && !SharedRulesGuid.IsValid())
125   Вызывает FAnimStateTransitionNodeSharedRulesHelper().MakeSureGuidExists(this)
129 Если (bSharedCrossfade && !SharedCrossfadeGuid.IsValid())
131   Вызывает FAnimStateTransitionNodeSharedCrossfadeHelper().MakeSureGuidExists(this)
134 Если (GetLinkerUEVersion() < VER_UE4_ADDED_NON_LINEAR_TRANSITION_BLENDS)
136   Выбор ветви — switch(CrossfadeMode_DEPRECATED)
138     Ветка ETransitionBlendMode::TBM_Linear
139       Записывает в BlendMode значение EAlphaBlendOption::Linear
140       Выходит из ближайшего цикла или switch — break;
141     Ветка ETransitionBlendMode::TBM_Cubic
143       Записывает в BlendMode значение EAlphaBlendOption::HermiteCubic
144       Выходит из ближайшего цикла или switch — break;
145     Ветка default
146       Выходит из ближайшего цикла или switch — break;
150 Если (GetLinkerCustomVersion(FAnimPhysObjectVersion::GUID) < FAnimPhysObjectVersion::FixupBadBlendProfileReferences)
152   Вызывает ValidateBlendProfile()
156 Если (BoundGraph)
158   Если (UEdGraph* ParentGraph = GetGraph())
160     Вызывает ParentGraph->SubGraphs.AddUnique(BoundGraph)
164 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
173 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-998675"></a>

## UAnimStateTransitionNode::ValidateBlendProfile

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 176 · function

```
bool UAnimStateTransitionNode::ValidateBlendProfile()
```

AST · строки 176–188

```
178 Если (TObjectPtr<UBlendProfile> BlendProfile = BlendProfileWrapper.GetBlendProfile())
181   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(this);
182   Объявляет — UAnimBlueprint* AnimBP = CastChecked<UAnimBlueprint>(Blueprint);
184   Возвращает AnimBP->TargetSkeleton == BlendProfile->GetSkeleton()
187 Возвращает false
```

<a id="sym-998676"></a>

## UAnimStateTransitionNode::PostPasteNode

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 190 · function

```
void UAnimStateTransitionNode::PostPasteNode()
```

AST · строки 190–259

```
192 Если (bSharedRules)
194   Вызывает FAnimStateTransitionNodeSharedRulesHelper().UpdateSharedData(this, MakeShareable(new FAnimStateTransitionNodeSharedRulesNameValidator(this)))
197 Если (bSharedCrossfade)
199   Вызывает FAnimStateTransitionNodeSharedCrossfadeHelper().UpdateSharedData(this, MakeShareable(new FAnimStateTransitionNodeSharedCrossfadeNameValidator(this)))
202 Если (BoundGraph == NULL)
205   Вызывает CreateBoundGraph()
209 Если (BoundGraph)
211   Если (UEdGraph* ParentGraph = GetGraph())
213     Вызывает ParentGraph->SubGraphs.AddUnique(BoundGraph)
217 Перебор — for (UEdGraphNode* GraphNode : BoundGraph->Nodes)
219   Вызывает GraphNode->CreateNewGuid()
220   Вызывает GraphNode->PostPasteNode()
221   Вызывает GraphNode->ReconstructNode()
224 Если (CustomTransitionGraph)
227   Объявляет — UEdGraph* ParentGraph = GetGraph();
229   Если (ParentGraph->SubGraphs.Find(CustomTransitionGraph) == INDEX_NONE)
231     Вызывает ParentGraph->SubGraphs.Add(CustomTransitionGraph)
235   Вызывает CustomTransitionGraph->SetFlags(RF_Transactional)
237   Перебор — for (UEdGraphNode* TransitionGraphNode : CustomTransitionGraph->Nodes)
239     Вызывает TransitionGraphNode->CreateNewGuid()
240     Вызывает TransitionGraphNode->PostPasteNode()
241     Вызывает TransitionGraphNode->ReconstructNode()
245 Вызывает ValidateBlendProfile()
247 Вызывает Super::PostPasteNode()
251 Перебор — for(UEdGraphPin* Pin : Pins)
253   Если (Pin->LinkedTo.Num() == 0)
255     Вызывает DestroyNode()
256     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-998677"></a>

## UAnimStateTransitionNode::GetNodeTitle

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 261 · function

```
FText UAnimStateTransitionNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 261–288

```
263 Объявляет — UAnimStateNodeBase* PrevState = GetPreviousState();
264 Объявляет — UAnimStateNodeBase* NextState = GetNextState();
266 Если (!SharedRulesName.IsEmpty())
268   Возвращает FText::FromString(SharedRulesName)
270 Иначе
270   Если ((PrevState != NULL) && (NextState != NULL))
272     Объявляет — FFormatNamedArguments Args;
273     Вызывает Args.Add(TEXT("PrevState"), FText::FromString(PrevState->GetStateName()))
274     Вызывает Args.Add(TEXT("NextState"), FText::FromString(NextState->GetStateName()))
276     Возвращает FText::Format(LOCTEXT("PrevStateToNewState", "{PrevState} to {NextState}"), Args)
278   Иначе
280     Объявляет — FFormatNamedArguments Args;
281     Вызывает Args.Add(TEXT("BoundGraph"), (BoundGraph != NULL) ? FText::FromString(BoundGraph->GetName()) : LOCTEXT("Null", "(null)") )
286     Возвращает FText::Format(LOCTEXT("TransitioNState", "Trans {BoundGraph}}"), Args)
```

<a id="sym-998678"></a>

## UAnimStateTransitionNode::GetTooltipText

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 290 · function

```
FText UAnimStateTransitionNode::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "StateTransitionTooltip", "This is a state transition". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает LOCTEXT("StateTransitionTooltip", "This is a state transition")
```

<a id="sym-998679"></a>

## UAnimStateTransitionNode::GetPreviousState

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 295 · function

```
UAnimStateNodeBase * UAnimStateTransitionNode::GetPreviousState() const
```

AST · строки 295–305

```
297 Если (Pins[0]->LinkedTo.Num() > 0)
299   Возвращает Cast<UAnimStateNodeBase>(Pins[0]->LinkedTo[0]->GetOwningNode())
301 Иначе
303   Возвращает NULL
```

<a id="sym-998680"></a>

## UAnimStateTransitionNode::GetNextState

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 307 · function

```
UAnimStateNodeBase * UAnimStateTransitionNode::GetNextState() const
```

AST · строки 307–317

```
309 Если (Pins[1]->LinkedTo.Num() > 0)
311   Возвращает Cast<UAnimStateNodeBase>(Pins[1]->LinkedTo[0]->GetOwningNode())
313 Иначе
315   Возвращает NULL
```

<a id="sym-998681"></a>

## UAnimStateTransitionNode::GetNodeTitleColor

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 319 · function

```
FLinearColor UAnimStateTransitionNode::GetNodeTitleColor() const
```

AST · строки 319–322

```
321 Возвращает FColorList::Red
```

<a id="sym-998682"></a>

## UAnimStateTransitionNode::PinConnectionListChanged

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 324 · function

```
void UAnimStateTransitionNode::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 324–339

```
326 Если (Pin->LinkedTo.Num() == 0)
329   Вызывает Modify()
332   Если (UEdGraph* ParentGraph = GetGraph())
334     Вызывает ParentGraph->Modify()
337   Вызывает DestroyNode()
```

<a id="sym-998683"></a>

## UAnimStateTransitionNode::CreateConnections

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 341 · function

```
void UAnimStateTransitionNode::CreateConnections(UAnimStateNodeBase * PreviousState,UAnimStateNodeBase * NextState)
```

AST · строки 341–356

```
344 Вызывает Pins[0]->Modify()
345 Вызывает Pins[0]->LinkedTo.Empty()
347 Вызывает PreviousState->GetOutputPin()->Modify()
348 Вызывает Pins[0]->MakeLinkTo(PreviousState->GetOutputPin())
351 Вызывает Pins[1]->Modify()
352 Вызывает Pins[1]->LinkedTo.Empty()
354 Вызывает NextState->GetInputPin()->Modify()
355 Вызывает Pins[1]->MakeLinkTo(NextState->GetInputPin())
```

<a id="sym-998684"></a>

## UAnimStateTransitionNode::RelinkHead

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 358 · function

```
void UAnimStateTransitionNode::RelinkHead(UAnimStateNodeBase * NewTargetState)
```

AST · строки 358–374

```
360 Объявляет — UAnimStateNodeBase* TargetStateBeforeRelinking = GetNextState();
363 Вызывает TargetStateBeforeRelinking->GetInputPin()->Modify()
364 Вызывает TargetStateBeforeRelinking->GetInputPin()->BreakLinkTo(GetOutputPin())
367 Вызывает NewTargetState->GetInputPin()->Modify()
368 Вызывает NewTargetState->GetInputPin()->MakeLinkTo(GetOutputPin())
371 Вызывает Pins[1]->Modify()
372 Вызывает Pins[1]->BreakLinkTo(TargetStateBeforeRelinking->GetInputPin())
373 Вызывает Pins[1]->MakeLinkTo(NewTargetState->GetInputPin())
```

<a id="sym-998685"></a>

## UAnimStateTransitionNode::RelinkTail

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 376 · function

```
void UAnimStateTransitionNode::RelinkTail(UAnimStateNodeBase * NewSourceState)
```

AST · строки 376–392

```
378 Объявляет — UAnimStateNodeBase* SourceStateBeforeRelinking = GetPreviousState();
381 Вызывает SourceStateBeforeRelinking->GetOutputPin()->Modify()
382 Вызывает SourceStateBeforeRelinking->GetOutputPin()->BreakLinkTo(GetInputPin())
385 Вызывает NewSourceState->GetOutputPin()->Modify()
386 Вызывает NewSourceState->GetOutputPin()->MakeLinkTo(GetInputPin())
389 Вызывает Pins[0]->Modify()
390 Вызывает Pins[0]->BreakLinkTo(SourceStateBeforeRelinking->GetOutputPin())
391 Вызывает Pins[0]->MakeLinkTo(NewSourceState->GetOutputPin())
```

<a id="sym-998686"></a>

## UAnimStateTransitionNode::Reverse

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 394 · function

```
void UAnimStateTransitionNode::Reverse()
```

AST · строки 394–417

```
396 Объявляет — UAnimStateNodeBase* OldSourceState = GetPreviousState();
397 Объявляет — UAnimStateNodeBase* OldTargetState = GetNextState();
398 Объявляет — UAnimStateNodeBase* NewTargetState = OldSourceState;
399 Объявляет — UAnimStateNodeBase* NewSourceState = OldTargetState;
402 Вызывает OldSourceState->GetOutputPin()->Modify()
403 Вызывает OldSourceState->GetOutputPin()->BreakLinkTo(OldTargetState->GetInputPin())
406 Вызывает NewSourceState->GetOutputPin()->Modify()
407 Вызывает NewSourceState->GetOutputPin()->MakeLinkTo(NewTargetState->GetInputPin())
410 Вызывает Pins[0]->Modify()
411 Вызывает Pins[0]->BreakLinkTo(OldSourceState->GetOutputPin())
412 Вызывает Pins[0]->MakeLinkTo(NewSourceState->GetOutputPin())
414 Вызывает Pins[1]->Modify()
415 Вызывает Pins[1]->BreakLinkTo(OldTargetState->GetInputPin())
416 Вызывает Pins[1]->MakeLinkTo(NewTargetState->GetInputPin())
```

<a id="sym-998687"></a>

## UAnimStateTransitionNode::GetListTransitionNodesToRelink

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 419 · function

```
TArray<UAnimStateTransitionNode * > UAnimStateTransitionNode::GetListTransitionNodesToRelink(UEdGraphPin * SourcePin,UEdGraphPin * OldTargetPin,const TArray<UEdGraphNode * > & InSelectedGraphNodes)
```

AST · строки 419–482

```
421 Если (SourcePin->Direction == EGPD_Input && OldTargetPin->Direction == EGPD_Output)
423   Вызывает Swap(SourcePin, OldTargetPin)
426 Объявляет — UAnimStateNodeBase* SourceState = Cast<UAnimStateNodeBase>(SourcePin->GetOwningNode());
427 Если (SourceState == nullptr || SourceState->GetInputPin() == nullptr || SourceState->GetOutputPin() == nullptr)
429   Возвращает {}
433 Объявляет — TArray<UAnimStateTransitionNode*> TransitionNodeCandidates;
434 Вызывает SourceState->GetTransitionList(TransitionNodeCandidates)
437 Цикл — for (int i = TransitionNodeCandidates.Num() - 1; i >= 0; i--)
439   Объявляет — UAnimStateTransitionNode* CurrentTransition = TransitionNodeCandidates[i];
442   Объявляет — UEdGraphNode* TransitionTargetNode = CurrentTransition->GetNextState();
443   Объявляет — UEdGraphNode* OldTargetNode = OldTargetPin->GetOwningNode();
446   Если (TransitionTargetNode != OldTargetNode)
448     Вызывает TransitionNodeCandidates.Remove(CurrentTransition)
453 Объявляет — TSet<UAnimStateTransitionNode*> SelectedTransitionNodes;
454 Перебор — for (UEdGraphNode* GraphNode : InSelectedGraphNodes)
456   Объявляет — UAnimStateTransitionNode* TransitionNode = Cast<UAnimStateTransitionNode>(GraphNode);
457   Если (!TransitionNode)
459     Переходит к следующей итерации — continue;
462   Если (TransitionNodeCandidates.Find(TransitionNode) != INDEX_NONE)
464     Вызывает SelectedTransitionNodes.Add(TransitionNode)
468 Объявляет — TArray<UAnimStateTransitionNode*> Result;
469 Вызывает Result.Reserve(TransitionNodeCandidates.Num())
470 Перебор — for (UAnimStateTransitionNode* TransitionNode : TransitionNodeCandidates)
473   Если (!SelectedTransitionNodes.IsEmpty() && SelectedTransitionNodes.Find(TransitionNode) == nullptr)
475     Переходит к следующей итерации — continue;
478   Вызывает Result.Add(TransitionNode)
481 Возвращает Result
```

<a id="sym-998688"></a>

## UAnimStateTransitionNode::PrepareForCopying

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 484 · function

```
void UAnimStateTransitionNode::PrepareForCopying()
```

AST · строки 484–490

```
486 Вызывает Super::PrepareForCopying()
489 Вызывает BoundGraph->Rename(NULL, this, REN_DoNotDirty | REN_DontCreateRedirectors)
```

<a id="sym-998689"></a>

## UAnimStateTransitionNode::PostEditChangeProperty

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 492 · function

```
void UAnimStateTransitionNode::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 492–524

```
494 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
496 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UAnimStateTransitionNode, CrossfadeDuration) || PropertyName == GET_MEMBER_NAME_CHECKED(UAnimStateTransitionNode, BlendMode) || PropertyName == GET_MEMBER_NAME_CHECKED(UAnimStateTransitionNode, CustomBlendCurve) || PropertyName == GET_MEMBER_NAME_CHECKED(UAnimStateTransitionNode, BlendProfileWrapper))
501   Вызывает PropagateCrossfadeSettings()
504 Если (PropertyName == FName(TEXT("LogicType")) )
506   Если ((LogicType == ETransitionLogicType::TLT_Custom) && (CustomTransitionGraph == NULL))
508     Вызывает CreateCustomTransitionGraph()
510   Иначе
510     Если (CustomTransitionGraph != NULL)
513       Объявляет — const TEnumAsByte<ETransitionLogicType::Type> DesiredLogicType = LogicType;
515       Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(this);
516       Вызывает FBlueprintEditorUtils::RemoveGraph(Blueprint, CustomTransitionGraph)
517       Записывает в CustomTransitionGraph значение NULL
519       Записывает в LogicType значение DesiredLogicType
523 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-998690"></a>

## UAnimStateTransitionNode::GetStateName

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 526 · function

```
FString UAnimStateTransitionNode::GetStateName() const
```

AST · строки 526–529

```
528 Возвращает (BoundGraph != NULL) ? *(BoundGraph->GetName()) : TEXT("(null)")
```

<a id="sym-998691"></a>

## UAnimStateTransitionNode::MakeRulesShareable

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 531 · function

```
void UAnimStateTransitionNode::MakeRulesShareable(FString ShareName)
```

AST · строки 531–536

```
533 Записывает в bSharedRules значение true
534 Записывает в SharedRulesName значение ShareName
535 Записывает в SharedRulesGuid значение FGuid::NewGuid()
```

<a id="sym-998692"></a>

## UAnimStateTransitionNode::MakeCrossfadeShareable

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 538 · function

```
void UAnimStateTransitionNode::MakeCrossfadeShareable(FString ShareName)
```

AST · строки 538–559

```
541 Объявляет — UEdGraph* CurrentGraph = GetGraph();
543 Записывает в SharedCrossfadeIdx значение INDEX_NONE
544 Объявляет — TArray<int32> Remap;
545 Цикл — for (int32 idx=0; idx < CurrentGraph->Nodes.Num(); idx++)
547   Если (UAnimStateTransitionNode* Node = Cast<UAnimStateTransitionNode>(CurrentGraph->Nodes[idx]))
549     Если (Node->SharedCrossfadeIdx != INDEX_NONE || Node == this)
551       Записывает в Node->SharedCrossfadeIdx значение Remap.AddUnique(Node->SharedCrossfadeIdx)+1
556 Записывает в bSharedCrossfade значение true
557 Записывает в SharedCrossfadeName значение ShareName
558 Записывает в SharedCrossfadeGuid значение FGuid::NewGuid()
```

<a id="sym-998693"></a>

## UAnimStateTransitionNode::UnshareRules

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 561 · function

```
void UAnimStateTransitionNode::UnshareRules()
```

AST · строки 561–572

```
563 Записывает в bSharedRules значение false
564 Вызывает SharedRulesName.Empty()
565 Вызывает SharedRulesGuid.Invalidate()
567 Если ((BoundGraph == NULL) || IsBoundGraphShared())
569   Записывает в BoundGraph значение NULL
570   Вызывает CreateBoundGraph()
```

<a id="sym-998694"></a>

## UAnimStateTransitionNode::UnshareCrossade

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 574 · function

```
void UAnimStateTransitionNode::UnshareCrossade()
```

AST · строки 574–580

```
576 Записывает в bSharedCrossfade значение false
577 Записывает в SharedCrossfadeIdx значение INDEX_NONE
578 Вызывает SharedCrossfadeName.Empty()
579 Вызывает SharedCrossfadeGuid.Invalidate()
```

<a id="sym-998695"></a>

## UAnimStateTransitionNode::UseSharedRules

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 582 · function

```
void UAnimStateTransitionNode::UseSharedRules(const UAnimStateTransitionNode * Node)
```

AST · строки 582–620

```
584 Если (Node == this || Node == nullptr)
586   Завершает вызов без значения
589 Объявляет — FScopedTransaction Transaction(LOCTEXT("UseSharedRules", "Use Shared Rules"));
591 Вызывает Modify()
593 Объявляет — UEdGraph* CurrentGraph = GetGraph();
594 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(CurrentGraph);
596 Объявляет — UEdGraph* GraphToDelete = NULL;
597 Если ((BoundGraph != NULL) && !IsBoundGraphShared())
599   Записывает в GraphToDelete значение BoundGraph
602 Записывает в BoundGraph значение Node->BoundGraph
603 Записывает в bSharedRules значение Node->bSharedRules
604 Записывает в SharedRulesName значение Node->SharedRulesName
605 Записывает в SharedColor значение Node->SharedColor
606 Записывает в SharedRulesGuid значение Node->SharedRulesGuid
608 Если (GraphToDelete != NULL)
610   Вызывает FBlueprintEditorUtils::RemoveGraph(Blueprint, GraphToDelete)
616 Если ((SharedCrossfadeIdx == INDEX_NONE) && (Node->SharedCrossfadeIdx != INDEX_NONE))
618   Вызывает UseSharedCrossfade(Node)
```

<a id="sym-998696"></a>

## UAnimStateTransitionNode::UseSharedCrossfade

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 622 · function

```
void UAnimStateTransitionNode::UseSharedCrossfade(const UAnimStateTransitionNode * Node)
```

AST · строки 622–637

```
624 Если (Node == this || Node == nullptr)
626   Завершает вызов без значения
629 Объявляет — FScopedTransaction Transaction(LOCTEXT("UseSharedCrossfade", "Use Shared Crossfade"));
631 Вызывает Modify()
633 Записывает в bSharedCrossfade значение Node->bSharedCrossfade
634 Записывает в SharedCrossfadeName значение Node->SharedCrossfadeName
635 Записывает в SharedCrossfadeGuid значение Node->SharedCrossfadeGuid
636 Вызывает CopyCrossfadeSettings(Node)
```

<a id="sym-998697"></a>

## UAnimStateTransitionNode::CopyCrossfadeSettings

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 639 · function

```
void UAnimStateTransitionNode::CopyCrossfadeSettings(const UAnimStateTransitionNode * SrcNode)
```

AST · строки 639–649

```
641 Записывает в CrossfadeDuration значение SrcNode->CrossfadeDuration
642 Записывает в CrossfadeMode_DEPRECATED значение SrcNode->CrossfadeMode_DEPRECATED
643 Записывает в BlendMode значение SrcNode->BlendMode
644 Записывает в CustomBlendCurve значение SrcNode->CustomBlendCurve
645 Записывает в BlendProfileWrapper значение SrcNode->BlendProfileWrapper
646 Записывает в SharedCrossfadeIdx значение SrcNode->SharedCrossfadeIdx
647 Записывает в SharedCrossfadeName значение SrcNode->SharedCrossfadeName
648 Записывает в SharedCrossfadeGuid значение SrcNode->SharedCrossfadeGuid
```

<a id="sym-998698"></a>

## UAnimStateTransitionNode::PropagateCrossfadeSettings

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 651 · function

```
void UAnimStateTransitionNode::PropagateCrossfadeSettings()
```

AST · строки 651–665

```
653 Объявляет — UEdGraph* CurrentGraph = GetGraph();
654 Цикл — for (int32 idx = 0; idx < CurrentGraph->Nodes.Num(); idx++)
656   Если (UAnimStateTransitionNode* Node = Cast<UAnimStateTransitionNode>(CurrentGraph->Nodes[idx]))
658     Если (Node->SharedCrossfadeIdx != INDEX_NONE && Node->SharedCrossfadeGuid == SharedCrossfadeGuid)
660       Вызывает Node->Modify()
661       Вызывает Node->CopyCrossfadeSettings(this)
```

<a id="sym-998699"></a>

## UAnimStateTransitionNode::IsReverseTrans

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 667 · function

```
bool UAnimStateTransitionNode::IsReverseTrans(const UAnimStateNodeBase * Node)
```

AST · строки 667–670

```
669 Возвращает (Bidirectional && GetNextState() == Node)
```

<a id="sym-998700"></a>

## UAnimStateTransitionNode::CreateBoundGraph

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 672 · function

```
void UAnimStateTransitionNode::CreateBoundGraph()
```

AST · строки 672–693

```
675 Вызывает check(BoundGraph == NULL)
676 Записывает в BoundGraph значение FBlueprintEditorUtils::CreateNewGraph(this, NAME_None, UAnimationTransitionGraph::StaticClass(), UAnimationTransitionSchema::StaticClass())
677 Вызывает check(BoundGraph)
680 Вызывает FEdGraphUtilities::RenameGraphToNameOrCloseToName(BoundGraph, TEXT("Transition"))
683 Объявляет — const UEdGraphSchema* Schema = BoundGraph->GetSchema();
684 Вызывает Schema->CreateDefaultNodesForGraph(*BoundGraph)
687 Объявляет — UEdGraph* ParentGraph = GetGraph();
689 Если (ParentGraph->SubGraphs.Find(BoundGraph) == INDEX_NONE)
691   Вызывает ParentGraph->SubGraphs.Add(BoundGraph)
```

<a id="sym-998701"></a>

## UAnimStateTransitionNode::CreateCustomTransitionGraph

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 695 · function

```
void UAnimStateTransitionNode::CreateCustomTransitionGraph()
```

AST · строки 695–721

```
698 Вызывает check(CustomTransitionGraph == NULL)
699 Записывает в CustomTransitionGraph значение FBlueprintEditorUtils::CreateNewGraph( this, NAME_None, UAnimationCustomTransitionGraph::StaticClass(), UAnimationCustomTransitionSchema::StaticClass())
704 Вызывает check(CustomTransitionGraph)
707 Вызывает FEdGraphUtilities::RenameGraphToNameOrCloseToName(CustomTransitionGraph, TEXT("CustomTransition"))
710 Объявляет — const UEdGraphSchema* Schema = CustomTransitionGraph->GetSchema();
711 Вызывает Schema->CreateDefaultNodesForGraph(*CustomTransitionGraph)
714 Объявляет — UEdGraph* ParentGraph = GetGraph();
716 Если (ParentGraph->SubGraphs.Find(CustomTransitionGraph) == INDEX_NONE)
718   Вызывает ParentGraph->Modify()
719   Вызывает ParentGraph->SubGraphs.Add(CustomTransitionGraph)
```

<a id="sym-998702"></a>

## UAnimStateTransitionNode::Serialize

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 723 · function

```
void UAnimStateTransitionNode::Serialize(FArchive & Ar)
```

AST · строки 723–728

```
725 Вызывает Super::Serialize(Ar)
726 Вызывает Ar.UsingCustomVersion(FAnimPhysObjectVersion::GUID)
727 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
```

<a id="sym-998703"></a>

## UAnimStateTransitionNode::DestroyNode

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 730 · function

```
void UAnimStateTransitionNode::DestroyNode()
```

AST · строки 730–749

```
733 Объявляет — UEdGraph* GraphToRemove = IsBoundGraphShared() ? NULL : GetBoundGraph();
735 Записывает в BoundGraph значение NULL
736 Вызывает Super::DestroyNode()
738 Если (GraphToRemove)
740   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(this);
741   Вызывает FBlueprintEditorUtils::RemoveGraph(Blueprint, GraphToRemove, EGraphRemoveFlags::Recompile)
744 Если (CustomTransitionGraph)
746   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(this);
747   Вызывает FBlueprintEditorUtils::RemoveGraph(Blueprint, CustomTransitionGraph, EGraphRemoveFlags::Recompile)
```

<a id="sym-998704"></a>

## UAnimStateTransitionNode::IsBoundGraphShared

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 752 · function

```
bool UAnimStateTransitionNode::IsBoundGraphShared() const
```

AST · строки 752–773

```
754 Если (BoundGraph)
756   Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(GetGraph()))
758     Объявляет — TArray<UAnimStateNodeBase*> StateNodes;
759     Вызывает FBlueprintEditorUtils::GetAllNodesOfClassEx<UAnimStateNodeBase>(Blueprint, StateNodes)
761     Цикл — for (int32 NodeIdx = 0; NodeIdx < StateNodes.Num(); NodeIdx++)
763       Объявляет — UAnimStateNodeBase* AnimNode = Cast<UAnimStateNodeBase>(StateNodes[NodeIdx]);
764       Если ((AnimNode != NULL) && (AnimNode != this) && (AnimNode->GetBoundGraph() == BoundGraph))
766         Возвращает true
772 Возвращает false
```

<a id="sym-998705"></a>

## UAnimStateTransitionNode::ValidateNodeDuringCompilation

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 775 · function

```
void UAnimStateTransitionNode::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

AST · строки 775–872

```
777 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
779 Если (UAnimationTransitionGraph* TransGraph = Cast<UAnimationTransitionGraph>(BoundGraph))
781   Объявляет — UAnimGraphNode_TransitionResult* ResultNode = TransGraph->GetResultNode();
782   Вызывает check(ResultNode)
784   Если (bAutomaticRuleBasedOnSequencePlayerInState)
787     Если (UAnimStateNodeBase* PreviousState = GetPreviousState())
790       Если (UAnimStateAliasNode* AliasState = Cast<UAnimStateAliasNode>(PreviousState))
792         Записывает в PreviousState значение AliasState->GetAliasedState()
793         Если (!PreviousState)
795           Вызывает MessageLog.Note(TEXT("Transition @@ is using an automatic transition rule but its source is an Alias node which aliases more than one State"), this)
796           Завершает вызов без значения
800       Объявляет — UAnimationStateGraph* PreviousStateGraph = Cast<UAnimationStateGraph>(PreviousState->GetBoundGraph());
801       Если (!PreviousStateGraph)
803         Вызывает MessageLog.Note(TEXT("Transition @@ is using an automatic transition rule but source @@ is not a valid State. Check if the transit is connected to a Conduit"), this, PreviousState)
804         Завершает вызов без значения
807       Если (UAnimGraphNode_StateResult* PreviousStateGraphResultNode = PreviousStateGraph->GetResultNode())
809         Перебор — for (UEdGraphPin* TestPin : PreviousStateGraphResultNode->Pins)
812           Если ((TestPin->Direction == EGPD_Input) && (TestPin->LinkedTo.Num() == 1))
814             Если (UAnimGraphNode_SequencePlayer* SequencePlayer = Cast<UAnimGraphNode_SequencePlayer>(TestPin->LinkedTo[0]->GetOwningNode()))
816               Если (SequencePlayer->Node.IsLooping())
818                 Вызывает MessageLog.Note(TEXT("Transition @@ is using an automatic transition rule but the source @@ is set as looping.  Please clear the 'Loop Animation' flag"), this, SequencePlayer)
821             Иначе
821               Если (UAnimGraphNode_BlendSpacePlayer* BlendSpacePlayer = Cast<UAnimGraphNode_BlendSpacePlayer>(TestPin->LinkedTo[0]->GetOwningNode()))
823                 Если (BlendSpacePlayer->Node.IsLooping())
825                   Вызывает MessageLog.Note(TEXT("Transition @@ is using an automatic transition rule but the source @@ is set as looping.  Please clear the 'Loop' flag"), this, BlendSpacePlayer)
833   Иначе
833     Если (ResultNode->HasBinding(GET_MEMBER_NAME_CHECKED(FAnimNode_TransitionResult, bCanEnterTransition)))
837     Иначе
837       Если (ResultNode->Pins.Num() > 0)
839         Объявляет — UEdGraphPin* BoolResultPin = ResultNode->Pins[0];
840         Если (BoolResultPin && (BoolResultPin->LinkedTo.Num() == 0) && (BoolResultPin->DefaultValue.ToBool() == false))
843           Объявляет — bool bHasNative = false;
844           Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(this);
845           Если (Blueprint && Blueprint->ParentClass)
847             Объявляет — UAnimInstance* AnimInstance = CastChecked<UAnimInstance>(Blueprint->ParentClass->GetDefaultObject());
848             Если (AnimInstance)
850               Объявляет — UEdGraph* ParentGraph = GetGraph();
851               Объявляет — UAnimStateNodeBase* PrevState = GetPreviousState();
852               Объявляет — UAnimStateNodeBase* NextState = GetNextState();
853               Если (PrevState != nullptr && NextState != nullptr && ParentGraph != nullptr)
855                 Объявляет — FName FunctionName;
856                 Записывает в bHasNative значение AnimInstance->HasNativeTransitionBinding(ParentGraph->GetFName(), FName(*PrevState->GetStateName()), FName(*NextState->GetStateName()), FunctionName)
861           Если (!bHasNative && !bAutomaticRuleBasedOnSequencePlayerInState)
863             Вызывает MessageLog.Warning(TEXT("@@ will never be taken, please connect something to @@"), this, BoolResultPin)
868 Иначе
870   Вызывает MessageLog.Error(TEXT("@@ contains an invalid or NULL BoundGraph.  Please delete and recreate the transition."), this)
```

<a id="sym-998706"></a>

## UAnimStateTransitionNode::GetJumpTargetForDoubleClick

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 874 · function

```
UObject * UAnimStateTransitionNode::GetJumpTargetForDoubleClick() const
```

AST · строки 874–878

```
877 Возвращает BoundGraph
```

<a id="sym-998707"></a>

## UAnimStateTransitionNode::GetSubGraphs

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 880 · function

```
TArray<UEdGraph * > UAnimStateTransitionNode::GetSubGraphs() const
```

AST · строки 880–889

```
882 Объявляет — TArray<UEdGraph*> SubGraphs;
883 Если (!IsBoundGraphShared())
885   Вызывает SubGraphs.Add(BoundGraph)
887 Вызывает SubGraphs.Add(CustomTransitionGraph)
888 Возвращает SubGraphs
```

<a id="sym-998708"></a>

## UAnimStateTransitionNode::GetNodeContextMenuActions

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 891 · function

```
void UAnimStateTransitionNode::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 891–898

```
895 Объявляет — FToolMenuSection& Section = Menu->AddSection("AnimTransitionNode", LOCTEXT("AnimTransitionNodeHeading", "Transition"));
896 Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().ReverseTransition)
```

<a id="sym-998709"></a>

## IAnimStateTransitionNodeSharedDataHelper::UpdateSharedData

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 903 · function

```
void IAnimStateTransitionNodeSharedDataHelper::UpdateSharedData(UAnimStateTransitionNode * Node,TSharedPtr<INameValidatorInterface> NameValidator)
```

AST · строки 903–939

```
906 Объявляет — TArray<UAnimStateTransitionNode*> TransitionNodes;
908 Объявляет — UEdGraph* ParentGraph = Node->GetGraph();
909 Вызывает ParentGraph->GetNodesOfClass(TransitionNodes)
912 Цикл — for (TArray<UAnimStateTransitionNode*>::TIterator It(TransitionNodes); It; ++ It)
914   Объявляет — UAnimStateTransitionNode* OtherNode = *It;
915   Если (OtherNode != Node && CheckIfHasDataToShare(OtherNode) && CheckIfNodesShouldShareData(Node, OtherNode))
920     Вызывает ShareData(Node, OtherNode)
921     Выходит из ближайшего цикла или switch — break;
926 Если (NameValidator->FindValidString(AccessShareDataName(Node)) != EValidatorResult::Ok)
929   Цикл — for (TArray<UAnimStateTransitionNode*>::TIterator It(TransitionNodes); It; ++ It)
931     Объявляет — UAnimStateTransitionNode* OtherNode = *It;
932     Если (OtherNode != Node && CheckIfNodesShouldShareData(Node, OtherNode))
935       Записывает в AccessShareDataName(OtherNode) значение AccessShareDataName(Node)
```

<a id="sym-998710"></a>

## IAnimStateTransitionNodeSharedDataHelper::MakeSureGuidExists

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 941 · function

```
void IAnimStateTransitionNodeSharedDataHelper::MakeSureGuidExists(UAnimStateTransitionNode * Node)
```

AST · строки 941–960

```
943 Объявляет — UEdGraph* CurrentGraph = Node->GetGraph();
944 Цикл — for (int32 idx=0; idx < CurrentGraph->Nodes.Num(); idx++)
946   Если (UAnimStateTransitionNode* OtherNode = Cast<UAnimStateTransitionNode>(CurrentGraph->Nodes[idx]))
948     Если (OtherNode != Node && CheckIfNodesShouldShareData(Node, OtherNode))
951       Записывает в AccessShareDataName(Node) значение AccessShareDataName(OtherNode)
956 Если (! AccessShareDataGuid(Node).IsValid())
958   Записывает в AccessShareDataGuid(Node) значение FGuid::NewGuid()
```

<a id="sym-998711"></a>

## FAnimStateTransitionNodeSharedRulesHelper::CheckIfNodesShouldShareData

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 965 · function

```
bool FAnimStateTransitionNodeSharedRulesHelper::CheckIfNodesShouldShareData(const UAnimStateTransitionNode * NodeA,const UAnimStateTransitionNode * NodeB)
```

AST · строки 965–968

```
967 Возвращает NodeA->bSharedRules && NodeB->bSharedRules && NodeA->SharedRulesGuid == NodeB->SharedRulesGuid
```

<a id="sym-998712"></a>

## FAnimStateTransitionNodeSharedRulesHelper::CheckIfHasDataToShare

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 970 · function

```
bool FAnimStateTransitionNodeSharedRulesHelper::CheckIfHasDataToShare(const UAnimStateTransitionNode * Node)
```

Результат определяет оператор != для левого операнда Node->BoundGraph и правого операнда NULL.

AST · строки 970–973

```
972 Возвращает Node->BoundGraph != NULL
```

<a id="sym-998713"></a>

## FAnimStateTransitionNodeSharedRulesHelper::ShareData

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 975 · function

```
void FAnimStateTransitionNodeSharedRulesHelper::ShareData(UAnimStateTransitionNode * NodeWhoWantsToShare,const UAnimStateTransitionNode * ShareFrom)
```

Передаёт управление NodeWhoWantsToShare->UseSharedRules с аргументами ShareFrom. Сам вызов записан как отдельная инструкция.

AST · строки 975–978

```
977 Вызывает NodeWhoWantsToShare->UseSharedRules(ShareFrom)
```

<a id="sym-998714"></a>

## FAnimStateTransitionNodeSharedRulesHelper::AccessShareDataName

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 980 · function

```
FString & FAnimStateTransitionNodeSharedRulesHelper::AccessShareDataName(UAnimStateTransitionNode * Node)
```

Границы Ctags · строки 980–983

```
982 Возвращает Node->SharedRulesName
```

<a id="sym-998715"></a>

## FAnimStateTransitionNodeSharedRulesHelper::AccessShareDataGuid

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 985 · function

```
FGuid & FAnimStateTransitionNodeSharedRulesHelper::AccessShareDataGuid(UAnimStateTransitionNode * Node)
```

Границы Ctags · строки 985–988

```
987 Возвращает Node->SharedRulesGuid
```

<a id="sym-998716"></a>

## FAnimStateTransitionNodeSharedCrossfadeHelper::CheckIfNodesShouldShareData

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 993 · function

```
bool FAnimStateTransitionNodeSharedCrossfadeHelper::CheckIfNodesShouldShareData(const UAnimStateTransitionNode * NodeA,const UAnimStateTransitionNode * NodeB)
```

AST · строки 993–996

```
995 Возвращает NodeA->bSharedCrossfade && NodeB->bSharedCrossfade && NodeA->SharedCrossfadeGuid == NodeB->SharedCrossfadeGuid
```

<a id="sym-998717"></a>

## FAnimStateTransitionNodeSharedCrossfadeHelper::CheckIfHasDataToShare

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 998 · function

```
bool FAnimStateTransitionNodeSharedCrossfadeHelper::CheckIfHasDataToShare(const UAnimStateTransitionNode * Node)
```

Результат определяет оператор != для левого операнда Node->SharedCrossfadeIdx и правого операнда INDEX_NONE.

AST · строки 998–1001

```
1000 Возвращает Node->SharedCrossfadeIdx != INDEX_NONE
```

<a id="sym-998718"></a>

## FAnimStateTransitionNodeSharedCrossfadeHelper::ShareData

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 1003 · function

```
void FAnimStateTransitionNodeSharedCrossfadeHelper::ShareData(UAnimStateTransitionNode * NodeWhoWantsToShare,const UAnimStateTransitionNode * ShareFrom)
```

Передаёт управление NodeWhoWantsToShare->UseSharedCrossfade с аргументами ShareFrom. Сам вызов записан как отдельная инструкция.

AST · строки 1003–1006

```
1005 Вызывает NodeWhoWantsToShare->UseSharedCrossfade(ShareFrom)
```

<a id="sym-998719"></a>

## FAnimStateTransitionNodeSharedCrossfadeHelper::AccessShareDataName

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 1008 · function

```
FString & FAnimStateTransitionNodeSharedCrossfadeHelper::AccessShareDataName(UAnimStateTransitionNode * Node)
```

Границы Ctags · строки 1008–1011

```
1010 Возвращает Node->SharedCrossfadeName
```

<a id="sym-998720"></a>

## FAnimStateTransitionNodeSharedCrossfadeHelper::AccessShareDataGuid

Source/Editor/AnimGraph/Private/AnimStateTransitionNode.cpp, строка 1013 · function

```
FGuid & FAnimStateTransitionNodeSharedCrossfadeHelper::AccessShareDataGuid(UAnimStateTransitionNode * Node)
```

Границы Ctags · строки 1013–1016

```
1015 Возвращает Node->SharedCrossfadeGuid
```

<a id="sym-998721"></a>

## UAnimationConduitGraphSchema::UAnimationConduitGraphSchema

Source/Editor/AnimGraph/Private/AnimationConduitGraphSchema.cpp, строка 16 · function

```
UAnimationConduitGraphSchema::UAnimationConduitGraphSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-998722"></a>

## UAnimationConduitGraphSchema::CreateDefaultNodesForGraph

Source/Editor/AnimGraph/Private/AnimationConduitGraphSchema.cpp, строка 21 · function

```
void UAnimationConduitGraphSchema::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

AST · строки 21–31

```
23 Объявляет — FGraphNodeCreator<UAnimGraphNode_TransitionResult> NodeCreator(Graph);
24 Объявляет — UAnimGraphNode_TransitionResult* ResultSinkNode = NodeCreator.CreateNode();
25 Вызывает SetNodeMetaData(ResultSinkNode, FNodeMetadata::DefaultGraphNode)
27 Объявляет — UAnimationTransitionGraph* TypedGraph = CastChecked<UAnimationTransitionGraph>(&Graph);
28 Записывает в TypedGraph->MyResultNode значение ResultSinkNode
30 Вызывает NodeCreator.Finalize()
```

<a id="sym-998723"></a>

## UAnimationConduitGraphSchema::GetGraphDisplayInformation

Source/Editor/AnimGraph/Private/AnimationConduitGraphSchema.cpp, строка 33 · function

```
void UAnimationConduitGraphSchema::GetGraphDisplayInformation(const UEdGraph & Graph,FGraphDisplayInfo & DisplayInfo) const
```

AST · строки 33–47

```
35 Записывает в DisplayInfo.PlainName значение FText::FromString( Graph.GetName() )
37 Если (const UAnimStateConduitNode* ConduitNode = Cast<const UAnimStateConduitNode>(Graph.GetOuter()))
39   Объявляет — FFormatNamedArguments Args;
40   Вызывает Args.Add(TEXT("NodeTitle"), ConduitNode->GetNodeTitle(ENodeTitleType::FullTitle) )
42   Записывает в DisplayInfo.PlainName значение FText::Format( LOCTEXT("ConduitRuleGraphTitle", "{NodeTitle} (conduit rule)"), Args)
45 Записывает в DisplayInfo.DisplayName значение DisplayInfo.PlainName
46 Записывает в DisplayInfo.Tooltip значение LOCTEXT("GraphTooltip_ConduitSchema", "Conduits can be used to create 1-to-many, many-to-1, or many-to-many transitions")
```

<a id="sym-998724"></a>

## UAnimationConduitGraphSchema::HandleGraphBeingDeleted

Source/Editor/AnimGraph/Private/AnimationConduitGraphSchema.cpp, строка 49 · function

```
void UAnimationConduitGraphSchema::HandleGraphBeingDeleted(UEdGraph & GraphBeingRemoved) const
```

AST · строки 49–81

```
51 Вызывает Super::HandleGraphBeingDeleted(GraphBeingRemoved)
53 Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(&GraphBeingRemoved))
56   Объявляет — TArray<UAnimStateNodeBase*> StateNodes;
57   Вызывает FBlueprintEditorUtils::GetAllNodesOfClassEx<UAnimStateConduitNode>(Blueprint, StateNodes)
59   Объявляет — TSet<UAnimStateNodeBase*> NodesToDelete;
60   Цикл — for(int32 i = 0; i < StateNodes.Num(); ++i)
62     Объявляет — UAnimStateNodeBase* StateNode = StateNodes[i];
63     Если (StateNode->GetBoundGraph() == &GraphBeingRemoved)
65       Вызывает NodesToDelete.Add(StateNode)
70   Вызывает ensure(NodesToDelete.Num() <= 1)
71   Цикл — for(TSet<UAnimStateNodeBase*>::TIterator It(NodesToDelete); It; ++It)
73     Объявляет — UAnimStateNodeBase* NodeToDelete = *It;
75     Вызывает FBlueprintEditorUtils::RemoveNode(Blueprint, NodeToDelete, true)
78     Вызывает NodeToDelete->ClearBoundGraph()
```

<a id="sym-998725"></a>

## UAnimationCustomTransitionGraph::UAnimationCustomTransitionGraph

Source/Editor/AnimGraph/Private/AnimationCustomTransitionGraph.cpp, строка 12 · function

```
UAnimationCustomTransitionGraph::UAnimationCustomTransitionGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-998726"></a>

## UAnimationCustomTransitionGraph::GetResultNode

Source/Editor/AnimGraph/Private/AnimationCustomTransitionGraph.cpp, строка 17 · function

```
UAnimGraphNode_CustomTransitionResult * UAnimationCustomTransitionGraph::GetResultNode()
```

AST · строки 17–20

```
19 Возвращает MyResultNode
```

<a id="sym-998727"></a>

## UAnimationCustomTransitionSchema::UAnimationCustomTransitionSchema

Source/Editor/AnimGraph/Private/AnimationCustomTransitionSchema.cpp, строка 17 · function

```
UAnimationCustomTransitionSchema::UAnimationCustomTransitionSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–20

```
18 Инициализирует — : Super(ObjectInitializer)
19 Пустое тело функции.
```

<a id="sym-998728"></a>

## UAnimationCustomTransitionSchema::CreateDefaultNodesForGraph

Source/Editor/AnimGraph/Private/AnimationCustomTransitionSchema.cpp, строка 22 · function

```
void UAnimationCustomTransitionSchema::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

AST · строки 22–55

```
25 Объявляет — FGraphNodeCreator<UAnimGraphNode_CustomTransitionResult> ResultNodeCreator(Graph);
26 Объявляет — UAnimGraphNode_CustomTransitionResult* ResultSinkNode = ResultNodeCreator.CreateNode();
27 Записывает в ResultSinkNode->NodePosX значение 0
28 Записывает в ResultSinkNode->NodePosY значение 0
29 Вызывает ResultNodeCreator.Finalize()
30 Вызывает SetNodeMetaData(ResultSinkNode, FNodeMetadata::DefaultGraphNode)
32 Объявляет — UAnimationCustomTransitionGraph* TypedGraph = CastChecked<UAnimationCustomTransitionGraph>(&Graph);
33 Записывает в TypedGraph->MyResultNode значение ResultSinkNode
37 Объявляет — FGraphNodeCreator<UAnimGraphNode_TransitionPoseEvaluator> SourceNodeCreator(Graph);
38 Объявляет — UAnimGraphNode_TransitionPoseEvaluator* SourcePoseNode = SourceNodeCreator.CreateNode();
39 Записывает в SourcePoseNode->Node.DataSource значение EEvaluatorDataSource::EDS_SourcePose
40 Записывает в SourcePoseNode->NodePosX значение -300
41 Записывает в SourcePoseNode->NodePosY значение -150
42 Вызывает SourceNodeCreator.Finalize()
43 Вызывает SetNodeMetaData(SourcePoseNode, FNodeMetadata::DefaultGraphNode)
47 Объявляет — FGraphNodeCreator<UAnimGraphNode_TransitionPoseEvaluator> DestinationNodeCreator(Graph);
48 Объявляет — UAnimGraphNode_TransitionPoseEvaluator* DestinationPoseNode = DestinationNodeCreator.CreateNode();
49 Записывает в DestinationPoseNode->Node.DataSource значение EEvaluatorDataSource::EDS_DestinationPose
50 Записывает в DestinationPoseNode->NodePosX значение -300
51 Записывает в DestinationPoseNode->NodePosY значение 150
52 Вызывает DestinationNodeCreator.Finalize()
53 Вызывает SetNodeMetaData(DestinationPoseNode, FNodeMetadata::DefaultGraphNode)
```

<a id="sym-998729"></a>

## UAnimationCustomTransitionSchema::GetGraphDisplayInformation

Source/Editor/AnimGraph/Private/AnimationCustomTransitionSchema.cpp, строка 57 · function

```
void UAnimationCustomTransitionSchema::GetGraphDisplayInformation(const UEdGraph & Graph,FGraphDisplayInfo & DisplayInfo) const
```

AST · строки 57–68

```
59 Записывает в DisplayInfo.PlainName значение FText::FromString( Graph.GetName() )
61 Если (const UAnimStateTransitionNode* TransNode = Cast<const UAnimStateTransitionNode>(Graph.GetOuter()))
63   Записывает в DisplayInfo.PlainName значение FText::Format( LOCTEXT("CustomBlendGraphTitle", "{0} (custom blend)"), TransNode->GetNodeTitle(ENodeTitleType::FullTitle) )
66 Записывает в DisplayInfo.DisplayName значение DisplayInfo.PlainName
67 Записывает в DisplayInfo.Tooltip значение LOCTEXT("GraphTooltip_CustomTransitionSchema", "Custom blend graphs offer manual blending from source to destination states")
```

<a id="sym-998730"></a>

## UAnimationCustomTransitionSchema::HandleGraphBeingDeleted

Source/Editor/AnimGraph/Private/AnimationCustomTransitionSchema.cpp, строка 70 · function

```
void UAnimationCustomTransitionSchema::HandleGraphBeingDeleted(UEdGraph & GraphBeingRemoved) const
```

AST · строки 70–89

```
72 Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(&GraphBeingRemoved))
75   Объявляет — TArray<UAnimStateTransitionNode*> TransitionNodes;
76   Вызывает FBlueprintEditorUtils::GetAllNodesOfClass<UAnimStateTransitionNode>(Blueprint, TransitionNodes)
78   Перебор — for(UAnimStateTransitionNode* Node : TransitionNodes)
80     Если (Node->CustomTransitionGraph == &GraphBeingRemoved)
83       Вызывает Node->Modify()
84       Записывает в Node->LogicType значение ETransitionLogicType::TLT_StandardBlend
85       Записывает в Node->CustomTransitionGraph значение nullptr
```

<a id="sym-998731"></a>

## UAnimationGraph::UAnimationGraph

Source/Editor/AnimGraph/Private/AnimationGraph.cpp, строка 14 · function

```
UAnimationGraph::UAnimationGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
15 Инициализирует — : Super(ObjectInitializer)
16 Пустое тело функции.
```

<a id="sym-998732"></a>

## UAnimationGraph::GetGraphNodesOfClass

Source/Editor/AnimGraph/Private/AnimationGraph.cpp, строка 19 · function

```
void UAnimationGraph::GetGraphNodesOfClass(TSubclassOf<UAnimGraphNode_Base> NodeClass,TArray<UAnimGraphNode_Base * > & GraphNodes,bool bIncludeChildClasses)
```

AST · строки 19–33

```
21 Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); ++NodeIndex)
23   Объявляет — UEdGraphNode* Node = Nodes[NodeIndex];
24   Если (UAnimGraphNode_Base* TypedNode = Cast<UAnimGraphNode_Base>(Node))
26     Объявляет — UClass* TypedNodeClass = TypedNode->GetClass();
27     Если (TypedNodeClass == NodeClass || (bIncludeChildClasses && TypedNode->GetClass()->IsChildOf(NodeClass)))
29       Вызывает GraphNodes.Add(TypedNode)
```

<a id="sym-998733"></a>

## UAnimationGraph::PostEditUndo

Source/Editor/AnimGraph/Private/AnimationGraph.cpp, строка 35 · function

```
void UAnimationGraph::PostEditUndo()
```

AST · строки 35–42

```
37 Вызывает Super::PostEditUndo()
41 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(this, &UAnimationGraph::ReconstructLayerNodes)
```

<a id="sym-998734"></a>

## UAnimationGraph::ReconstructLayerNodes

Source/Editor/AnimGraph/Private/AnimationGraph.cpp, строка 44 · function

```
void UAnimationGraph::ReconstructLayerNodes() const
```

AST · строки 44–47

```
46 Вызывает UAnimGraphNode_LinkedInputPose::ReconstructLayerNodes(GetTypedOuter<UBlueprint>())
```

<a id="sym-998735"></a>

## UE::Anim::BP::Editor::IsSkeletonCompatible

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 55 · function

```
bool UE::Anim::BP::Editor::IsSkeletonCompatible(const UAnimBlueprint * AnimBlueprint,const UAnimationAsset * Asset)
```

AST · строки 55–73

```
57 Если (AnimBlueprint == nullptr)
59   Возвращает false
62 Если (AnimBlueprint->bIsTemplate)
64   Возвращает true
67 Если (AnimBlueprint->TargetSkeleton == nullptr)
69   Возвращает false
72 Возвращает AnimBlueprint->TargetSkeleton->IsCompatibleForEditor(Asset->GetSkeleton())
```

<a id="sym-998736"></a>

## FAnimationLayerDragDropAction::DRAG_DROP_OPERATOR_TYPE

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 82 · prototype

```
FAnimationLayerDragDropAction::DRAG_DROP_OPERATOR_TYPE(FAnimationLayerDragDropAction,FGraphSchemaActionDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-998737"></a>

## FAnimationLayerDragDropAction::DroppedOnNode

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 85 · prototype

```
FReply FAnimationLayerDragDropAction::DroppedOnNode(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

[Разбор связанной реализации](symbols-0999.md#sym-998746)

<a id="sym-998738"></a>

## FAnimationLayerDragDropAction::DroppedOnPin

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 86 · prototype

```
FReply FAnimationLayerDragDropAction::DroppedOnPin(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

[Разбор связанной реализации](symbols-0999.md#sym-998747)

<a id="sym-998739"></a>

## FAnimationLayerDragDropAction::DroppedOnAction

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 87 · prototype

```
FReply FAnimationLayerDragDropAction::DroppedOnAction(TSharedRef<FEdGraphSchemaAction> Action)
```

[Разбор связанной реализации](symbols-0999.md#sym-998748)

<a id="sym-998740"></a>

## FAnimationLayerDragDropAction::DroppedOnCategory

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 88 · prototype

```
FReply FAnimationLayerDragDropAction::DroppedOnCategory(FText Category)
```

[Разбор связанной реализации](symbols-0999.md#sym-998749)

<a id="sym-998741"></a>

## FAnimationLayerDragDropAction::HoverTargetChanged

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 89 · prototype

```
void FAnimationLayerDragDropAction::HoverTargetChanged()
```

[Разбор связанной реализации](symbols-0999.md#sym-998750)

<a id="sym-998742"></a>

## FAnimationLayerDragDropAction::FAnimationLayerDragDropAction

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 94 · prototype

```
FAnimationLayerDragDropAction::FAnimationLayerDragDropAction()
```

[Разбор связанной реализации](symbols-0999.md#sym-998744)

Комментарий исходника

```
Constructor
```

<a id="sym-998743"></a>

## FAnimationLayerDragDropAction::New

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 96 · prototype

```
TSharedRef<FAnimationLayerDragDropAction> FAnimationLayerDragDropAction::New(TSharedPtr<FEdGraphSchemaAction> InAction,FName InFuncName,UAnimBlueprint * InRigBlueprint,UAnimationGraph * InRigGraph)
```

[Разбор связанной реализации](symbols-0999.md#sym-998751)

<a id="sym-998744"></a>

## FAnimationLayerDragDropAction::FAnimationLayerDragDropAction

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 106 · function

```
FAnimationLayerDragDropAction::FAnimationLayerDragDropAction()
```

AST · строки 106–112

```
107 Инициализирует — : FGraphSchemaActionDragDropAction() , SourceAnimBlueprint(nullptr) , SourceAnimLayerGraph(nullptr) , SourceFuncName(NAME_None)
111 Пустое тело функции.
```

<a id="sym-998745"></a>

## FAnimationLayerDragDropAction::DroppedOnPanel

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 114 · function

```
FReply FAnimationLayerDragDropAction::DroppedOnPanel(const TSharedRef<class SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

AST · строки 114–141

```
116 Если (UAnimationGraph* TargetRigGraph = Cast<UAnimationGraph>(&Graph))
118   Если (UAnimBlueprint* TargetAnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForGraph(TargetRigGraph)))
120     Объявляет — FGraphNodeCreator<UAnimGraphNode_LinkedAnimLayer> LinkedInputLayerNodeCreator(*TargetRigGraph);
121     Объявляет — UAnimGraphNode_LinkedAnimLayer* LinkedAnimLayerNode = LinkedInputLayerNodeCreator.CreateNode();
122     Объявляет — const FName GraphName = TargetRigGraph->GetFName();
123     Вызывает LinkedAnimLayerNode->SetupFromLayerId(SourceFuncName)
124     Вызывает LinkedInputLayerNodeCreator.Finalize()
125     Записывает в LinkedAnimLayerNode->NodePosX значение static_cast<int32>(GraphPosition.X)
126     Записывает в LinkedAnimLayerNode->NodePosY значение static_cast<int32>(GraphPosition.Y)
128     Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(&Graph);
130     Если (LinkedAnimLayerNode->NodeCausesStructuralBlueprintChange())
132       Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
134     Иначе
136       Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
140 Возвращает FReply::Unhandled()
```

<a id="sym-998746"></a>

## FAnimationLayerDragDropAction::DroppedOnNode

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 143 · function

```
FReply FAnimationLayerDragDropAction::DroppedOnNode(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

AST · строки 143–154

```
145 Если (UEdGraphNode* TargetNode = GetHoveredNode())
147   Если (UAnimGraphNode_LinkedAnimLayer* LinkedAnimLayer = Cast<UAnimGraphNode_LinkedAnimLayer>(TargetNode))
149     Записывает в LinkedAnimLayer->Node.Layer значение SourceFuncName
150     Возвращает FReply::Handled()
153 Возвращает FReply::Unhandled()
```

<a id="sym-998747"></a>

## FAnimationLayerDragDropAction::DroppedOnPin

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 156 · function

```
FReply FAnimationLayerDragDropAction::DroppedOnPin(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает FReply::Unhandled()
```

<a id="sym-998748"></a>

## FAnimationLayerDragDropAction::DroppedOnAction

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 161 · function

```
FReply FAnimationLayerDragDropAction::DroppedOnAction(TSharedRef<FEdGraphSchemaAction> Action)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает FReply::Unhandled()
```

<a id="sym-998749"></a>

## FAnimationLayerDragDropAction::DroppedOnCategory

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 166 · function

```
FReply FAnimationLayerDragDropAction::DroppedOnCategory(FText Category)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает FReply::Unhandled()
```

<a id="sym-998750"></a>

## FAnimationLayerDragDropAction::HoverTargetChanged

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 171 · function

```
void FAnimationLayerDragDropAction::HoverTargetChanged()
```

AST · строки 171–175

```
173 Вызывает FGraphSchemaActionDragDropAction::HoverTargetChanged()
174 Записывает в bDropTargetValid значение true
```

<a id="sym-998751"></a>

## FAnimationLayerDragDropAction::New

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 178 · function

```
TSharedRef<FAnimationLayerDragDropAction> FAnimationLayerDragDropAction::New(TSharedPtr<FEdGraphSchemaAction> InAction,FName InFuncName,UAnimBlueprint * InAnimBlueprint,UAnimationGraph * InAnimationLayerGraph)
```

AST · строки 178–187

```
180 Объявляет — TSharedRef<FAnimationLayerDragDropAction> Action = MakeShareable(new FAnimationLayerDragDropAction);
181 Записывает в Action->SourceAction значение InAction
182 Записывает в Action->SourceAnimBlueprint значение InAnimBlueprint
183 Записывает в Action->SourceAnimLayerGraph значение InAnimationLayerGraph
184 Записывает в Action->SourceFuncName значение InFuncName
185 Вызывает Action->Construct()
186 Возвращает Action
```

<a id="sym-998752"></a>

## UAnimationGraphSchema::UAnimationGraphSchema

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 192 · function

```
UAnimationGraphSchema::UAnimationGraphSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 192–204

```
193 Инициализирует — : Super(ObjectInitializer)
195 Записывает в PN_SequenceName значение TEXT("Sequence")
197 Записывает в NAME_NeverAsPin значение TEXT("NeverAsPin")
198 Записывает в NAME_PinHiddenByDefault значение TEXT("PinHiddenByDefault")
199 Записывает в NAME_PinShownByDefault значение TEXT("PinShownByDefault")
200 Записывает в NAME_AlwaysAsPin значение TEXT("AlwaysAsPin")
201 Записывает в NAME_OnEvaluate значение TEXT("OnEvaluate")
202 Записывает в NAME_CustomizeProperty значение TEXT("CustomizeProperty")
203 Записывает в DefaultEvaluationHandlerName значение TEXT("EvaluateGraphExposedInputs")
```

<a id="sym-998753"></a>

## UAnimationGraphSchema::GetPinTypeColor

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 206 · function

```
FLinearColor UAnimationGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 206–234

```
208 Объявляет — const bool bAdditive = PinType.PinSubCategory == TEXT("Additive");
209 Если (UAnimationGraphSchema::IsLocalSpacePosePin(PinType))
211   Если (bAdditive)
213     Возвращает FLinearColor(0.12f, 0.60f, 0.10f)
215   Иначе
217     Возвращает FLinearColor::White
220 Иначе
220   Если (UAnimationGraphSchema::IsComponentSpacePosePin(PinType))
223     Если (bAdditive)
225       Возвращает FLinearColor(0.12f, 0.60f, 0.60f)
227     Иначе
229       Возвращает FLinearColor(0.20f, 0.50f, 1.00f)
233 Возвращает Super::GetPinTypeColor(PinType)
```

<a id="sym-998754"></a>

## UAnimationGraphSchema::GetGraphType

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 236 · function

```
EGraphType UAnimationGraphSchema::GetGraphType(const UEdGraph * TestEdGraph) const
```

AST · строки 236–239

```
238 Возвращает GT_Animation
```

<a id="sym-998755"></a>

## UAnimationGraphSchema::CreateDefaultNodesForGraph

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 241 · function

```
void UAnimationGraphSchema::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

AST · строки 241–248

```
244 Объявляет — FGraphNodeCreator<UAnimGraphNode_Root> NodeCreator(Graph);
245 Объявляет — UAnimGraphNode_Root* ResultSinkNode = NodeCreator.CreateNode();
246 Вызывает NodeCreator.Finalize()
247 Вызывает SetNodeMetaData(ResultSinkNode, FNodeMetadata::DefaultGraphNode)
```

<a id="sym-998756"></a>

## UAnimationGraphSchema::HandleGraphBeingDeleted

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 250 · function

```
void UAnimationGraphSchema::HandleGraphBeingDeleted(UEdGraph & GraphBeingRemoved) const
```

AST · строки 250–286

```
252 Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(&GraphBeingRemoved))
255   Объявляет — TArray<UAnimStateNodeBase*> StateNodes;
256   Вызывает FBlueprintEditorUtils::GetAllNodesOfClassEx<UAnimStateNode>(Blueprint, StateNodes)
258   Объявляет — TSet<UAnimStateNodeBase*> NodesToDelete;
259   Цикл — for (int32 i = 0; i < StateNodes.Num(); ++i)
261     Объявляет — UAnimStateNodeBase* StateNode = StateNodes[i];
262     Если (StateNode->GetBoundGraph() == &GraphBeingRemoved)
264       Вызывает NodesToDelete.Add(StateNode)
269   Вызывает ensure(NodesToDelete.Num() <= 1)
270   Цикл — for (TSet<UAnimStateNodeBase*>::TIterator It(NodesToDelete); It; ++It)
272     Объявляет — UAnimStateNodeBase* NodeToDelete = *It;
274     Вызывает FBlueprintEditorUtils::RemoveNode(Blueprint, NodeToDelete, true)
277     Вызывает NodeToDelete->ClearBoundGraph()
281   Если (UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(Blueprint))
283     Вызывает AnimationEditorUtils::RemovePoseWatchesFromGraph(AnimBlueprint, &GraphBeingRemoved)
```

<a id="sym-998757"></a>

## UAnimationGraphSchema::IsPosePin

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 288 · function

```
bool UAnimationGraphSchema::IsPosePin(const FEdGraphPinType & PinType)
```

AST · строки 288–291

```
290 Возвращает IsLocalSpacePosePin(PinType) || IsComponentSpacePosePin(PinType)
```

<a id="sym-998758"></a>

## UAnimationGraphSchema::IsLocalSpacePosePin

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 293 · function

```
bool UAnimationGraphSchema::IsLocalSpacePosePin(const FEdGraphPinType & PinType)
```

AST · строки 293–297

```
295 Объявляет — UScriptStruct* PoseLinkStruct = FPoseLink::StaticStruct();
296 Возвращает (PinType.PinCategory == UAnimationGraphSchema::PC_Struct) && (PinType.PinSubCategoryObject == PoseLinkStruct)
```

<a id="sym-998759"></a>

## UAnimationGraphSchema::IsComponentSpacePosePin

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 299 · function

```
bool UAnimationGraphSchema::IsComponentSpacePosePin(const FEdGraphPinType & PinType)
```

AST · строки 299–303

```
301 Объявляет — UScriptStruct* ComponentSpacePoseLinkStruct = FComponentSpacePoseLink::StaticStruct();
302 Возвращает (PinType.PinCategory == UAnimationGraphSchema::PC_Struct) && (PinType.PinSubCategoryObject == ComponentSpacePoseLinkStruct)
```

<a id="sym-998760"></a>

## UAnimationGraphSchema::MakeLocalSpacePosePin

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 305 · function

```
FEdGraphPinType UAnimationGraphSchema::MakeLocalSpacePosePin()
```

AST · строки 305–314

```
307 Объявляет — FEdGraphPinType PinType;
308 Вызывает PinType.ResetToDefaults()
310 Записывает в PinType.PinCategory значение UAnimationGraphSchema::PC_Struct
311 Записывает в PinType.PinSubCategoryObject значение FPoseLink::StaticStruct()
313 Возвращает PinType
```

<a id="sym-998761"></a>

## UAnimationGraphSchema::MakeComponentSpacePosePin

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 316 · function

```
FEdGraphPinType UAnimationGraphSchema::MakeComponentSpacePosePin()
```

AST · строки 316–325

```
318 Объявляет — FEdGraphPinType PinType;
319 Вызывает PinType.ResetToDefaults()
321 Записывает в PinType.PinCategory значение UAnimationGraphSchema::PC_Struct
322 Записывает в PinType.PinSubCategoryObject значение FComponentSpacePoseLink::StaticStruct()
324 Возвращает PinType
```

<a id="sym-998762"></a>

## UAnimationGraphSchema::TryCreateConnection

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 327 · function

```
bool UAnimationGraphSchema::TryCreateConnection(UEdGraphPin * A,UEdGraphPin * B) const
```

AST · строки 327–378

```
329 Объявляет — UEdGraphPin* OutputPin = nullptr;
330 Объявляет — UEdGraphPin* InputPin = nullptr;
332 Если (A->Direction == EEdGraphPinDirection::EGPD_Output)
334   Записывает в OutputPin значение A
335   Записывает в InputPin значение B
337 Иначе
339   Записывает в OutputPin значение B
340   Записывает в InputPin значение A
342 Вызывает check(OutputPin && InputPin)
344 Объявляет — UK2Node_Knot* OutputKnotNode = Cast<UK2Node_Knot>(OutputPin->GetOwningNode());
345 Объявляет — UK2Node_Knot* InputKnotNode = Cast<UK2Node_Knot>(InputPin->GetOwningNode());
346 Объявляет — bool bConnectionWithKnot = OutputKnotNode != nullptr || InputKnotNode != nullptr;
348 Если (bConnectionWithKnot)
351   Объявляет — bool bOutputIsPose = IsPosePin(OutputPin->PinType);
352   Объявляет — bool bInputIsPose = IsPosePin(InputPin->PinType);
353   Объявляет — bool bHavePosePin = bOutputIsPose || bInputIsPose;
354   Объявляет — bool bHaveWildPin = InputPin->PinType.PinCategory == PC_Wildcard || OutputPin->PinType.PinCategory == PC_Wildcard;
356   Если ((bOutputIsPose && bInputIsPose) || (bHavePosePin && bHaveWildPin))
359     Вызывает OutputPin->BreakAllPinLinks()
363 Если (Super::TryCreateConnection(A, B))
366   Если (UAnimGraphNode_Base* AnimGraphNode = Cast<UAnimGraphNode_Base>(InputPin->GetOwningNode()))
369     Объявляет — FName ComparisonName = InputPin->GetFName();
370     Вызывает ComparisonName.SetNumber(0)
371     Вызывает AnimGraphNode->RemoveBindings(ComparisonName)
374   Возвращает true
377 Возвращает false
```

<a id="sym-998763"></a>

## UAnimationGraphSchema::DetermineConnectionResponseOfCompatibleTypedPins

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 380 · function

```
const FPinConnectionResponse UAnimationGraphSchema::DetermineConnectionResponseOfCompatibleTypedPins(const UEdGraphPin * PinA,const UEdGraphPin * PinB,const UEdGraphPin * InputPin,const UEdGraphPin * OutputPin) const
```

AST · строки 380–394

```
383 Если (IsPosePin(OutputPin->PinType) && IsPosePin(InputPin->PinType))
385   Если ((OutputPin->LinkedTo.Num() > 0) || (InputPin->LinkedTo.Num() > 0))
387     Объявляет — const ECanCreateConnectionResponse ReplyBreakOutputs = CONNECT_RESPONSE_BREAK_OTHERS_AB;
388     Возвращает FPinConnectionResponse(ReplyBreakOutputs, TEXT("Replace existing connections"))
393 Возвращает Super::DetermineConnectionResponseOfCompatibleTypedPins(PinA, PinB, InputPin, OutputPin)
```

<a id="sym-998764"></a>

## UAnimationGraphSchema::ArePinsCompatible

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 396 · function

```
bool UAnimationGraphSchema::ArePinsCompatible(const UEdGraphPin * PinA,const UEdGraphPin * PinB,const UClass * CallingContext,bool bIgnoreArray) const
```

AST · строки 396–415

```
399 Если (IsPosePin(PinA->PinType) && IsPosePin(PinB->PinType) && IsLocalSpacePosePin(PinA->PinType) != IsLocalSpacePosePin(PinB->PinType))
401   Возвращает false
405 Если (IsPosePin(PinA->PinType) && PinB->PinType.PinCategory == PC_Wildcard)
407   Возвращает Cast<UK2Node_Knot>(PinB->GetOwningNode()) != nullptr
409 Иначе
409   Если (IsPosePin(PinB->PinType) && PinA->PinType.PinCategory == PC_Wildcard)
411     Возвращает Cast<UK2Node_Knot>(PinA->GetOwningNode()) != nullptr
414 Возвращает Super::ArePinsCompatible(PinA, PinB, CallingContext, bIgnoreArray)
```

<a id="sym-998765"></a>

## UAnimationGraphSchema::DoesSupportAnimNotifyActions

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 417 · function

```
bool UAnimationGraphSchema::DoesSupportAnimNotifyActions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 417–421

```
420 Возвращает false
```

<a id="sym-998766"></a>

## UAnimationGraphSchema::CreateFunctionGraphTerminators

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 423 · function

```
void UAnimationGraphSchema::CreateFunctionGraphTerminators(UEdGraph & Graph,UClass * Class) const
```

AST · строки 423–487

```
425 Если (const UAnimationGraphSchema* Schema = ExactCast<UAnimationGraphSchema>(Graph.GetSchema()))
427   Объявляет — const FName GraphName = Graph.GetFName();
430   Объявляет — FGuid GraphGuid;
431   Вызывает FBlueprintEditorUtils::GetFunctionGuidFromClassByFieldName(FBlueprintEditorUtils::GetMostUpToDateClass(Class), GraphName, GraphGuid)
434   Объявляет — FGraphNodeCreator<UAnimGraphNode_Root> RootNodeCreator(Graph);
435   Объявляет — UAnimGraphNode_Root* RootNode = RootNodeCreator.CreateNode();
436   Вызывает RootNodeCreator.Finalize()
437   Вызывает SetNodeMetaData(RootNode, FNodeMetadata::DefaultGraphNode)
439   Объявляет — UFunction* InterfaceToImplement = FindUField<UFunction>(Class, GraphName);
440   Если (InterfaceToImplement)
443     Объявляет — TArray<UAnimGraphNode_Root*> RootNodes;
444     Вызывает Graph.GetNodesOfClass<UAnimGraphNode_Root>(RootNodes)
446     Вызывает check(RootNodes.Num() == 1)
447     Вызывает RootNodes[0]->Node.SetGroup(*FObjectEditorUtils::GetCategoryText(InterfaceToImplement).ToString())
449     Объявляет — int32 CurrentPoseIndex = 0;
450     Цикл — for (TFieldIterator<FProperty> PropIt(InterfaceToImplement); PropIt && (PropIt->PropertyFlags & CPF_Parm); ++PropIt)
452       Объявляет — FProperty* Param = *PropIt;
454       Объявляет — const bool bIsFunctionInput = !Param->HasAnyPropertyFlags(CPF_OutParm) || Param->HasAnyPropertyFlags(CPF_ReferenceParm);
456       Если (bIsFunctionInput)
458         Объявляет — FEdGraphPinType PinType;
459         Если (Schema->ConvertPropertyToPinType(Param, PinType))
462           Если (UAnimationGraphSchema::IsPosePin(PinType))
464             Объявляет — FGraphNodeCreator<UAnimGraphNode_LinkedInputPose> LinkedInputNodeCreator(Graph);
465             Объявляет — UAnimGraphNode_LinkedInputPose* LinkedInputNode = LinkedInputNodeCreator.CreateNode();
466             Вызывает LinkedInputNode->FunctionReference.SetExternalMember(GraphName, Class, GraphGuid)
467             Записывает в LinkedInputNode->Node.Name значение Param->GetFName()
468             Записывает в LinkedInputNode->InputPoseIndex значение CurrentPoseIndex
470             Вызывает LinkedInputNode->ReconstructNode()
471             Вызывает SetNodeMetaData(LinkedInputNode, FNodeMetadata::DefaultGraphNode)
472             Вызывает LinkedInputNodeCreator.Finalize()
474             Операция — CurrentPoseIndex++
481   Вызывает AutoArrangeInterfaceGraph(Graph)
483 Иначе
485   Вызывает Super::CreateFunctionGraphTerminators(Graph, Class)
```

<a id="sym-998767"></a>

## UAnimationGraphSchema::CanShowDataTooltipForPin

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 490 · function

```
bool UAnimationGraphSchema::CanShowDataTooltipForPin(const UEdGraphPin & Pin) const
```

AST · строки 490–493

```
492 Возвращает !IsPosePin(Pin.PinType) && UEdGraphSchema_K2::CanShowDataTooltipForPin(Pin)
```

<a id="sym-998768"></a>

## UAnimationGraphSchema::CanGraphBeDropped

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 495 · function

```
bool UAnimationGraphSchema::CanGraphBeDropped(TSharedPtr<FEdGraphSchemaAction> InAction) const
```

AST · строки 495–512

```
497 Если (!InAction.IsValid())
499   Возвращает false
502 Если (InAction->GetTypeId() == FEdGraphSchemaAction_K2Graph::StaticGetTypeId())
504   Объявляет — FEdGraphSchemaAction_K2Graph* FuncAction = (FEdGraphSchemaAction_K2Graph*)InAction.Get();
505   Если (UAnimationGraph* AnimGraph = Cast<UAnimationGraph>((UEdGraph*)FuncAction->EdGraph))
507     Возвращает true
511 Возвращает false
```

<a id="sym-998769"></a>

## UAnimationGraphSchema::BeginGraphDragAction

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 514 · function

```
FReply UAnimationGraphSchema::BeginGraphDragAction(TSharedPtr<FEdGraphSchemaAction> InAction,const FPointerEvent & MouseEvent) const
```

AST · строки 514–534

```
516 Если (!InAction.IsValid())
518   Возвращает FReply::Unhandled()
521 Если (InAction->GetTypeId() == FEdGraphSchemaAction_K2Graph::StaticGetTypeId())
523   Объявляет — FEdGraphSchemaAction_K2Graph* FuncAction = (FEdGraphSchemaAction_K2Graph*)InAction.Get();
524   Если (UAnimationGraph* AnimationLayerGraph = Cast<UAnimationGraph>((UEdGraph*)FuncAction->EdGraph))
526     Если (UAnimBlueprint* TargetAnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForGraph(AnimationLayerGraph)))
528       Возвращает FReply::Handled().BeginDragDrop(FAnimationLayerDragDropAction::New(InAction, FuncAction->FuncName, TargetAnimBlueprint, AnimationLayerGraph))
533 Возвращает FReply::Unhandled()
```

<a id="sym-998770"></a>

## UAnimationGraphSchema::SearchForAutocastFunction

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 536 · function

```
TOptional<UEdGraphSchema_K2::FSearchForAutocastFunctionResults> UAnimationGraphSchema::SearchForAutocastFunction(const FEdGraphPinType & OutputPinType,const FEdGraphPinType & InputPinType) const
```

AST · строки 536–556

```
538 Объявляет — TOptional<UEdGraphSchema_K2::FSearchForAutocastFunctionResults> Result;
540 Если (IsComponentSpacePosePin(OutputPinType) && IsLocalSpacePosePin(InputPinType))
543   Записывает в Result значение UEdGraphSchema_K2::FSearchForAutocastFunctionResults{}
545 Иначе
545   Если (IsLocalSpacePosePin(OutputPinType) && IsComponentSpacePosePin(InputPinType))
548     Записывает в Result значение UEdGraphSchema_K2::FSearchForAutocastFunctionResults{}
550   Иначе
552     Записывает в Result значение Super::SearchForAutocastFunction(OutputPinType, InputPinType)
555 Возвращает Result
```

<a id="sym-998771"></a>

## UAnimationGraphSchema::CreateAutomaticConversionNodeAndConnections

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 558 · function

```
bool UAnimationGraphSchema::CreateAutomaticConversionNodeAndConnections(UEdGraphPin * PinA,UEdGraphPin * PinB) const
```

AST · строки 558–595

```
561 Объявляет — UEdGraphPin* InputPin = NULL;
562 Объявляет — UEdGraphPin* OutputPin = NULL;
563 Если (!CategorizePinsByDirection(PinA, PinB, /*out*/ InputPin, /*out*/ OutputPin))
565   Возвращает false
569 Объявляет — UK2Node* TemplateNode = NULL;
570 Если (IsComponentSpacePosePin(OutputPin->PinType) && IsLocalSpacePosePin(InputPin->PinType))
572   Записывает в TemplateNode значение NewObject<UAnimGraphNode_ComponentToLocalSpace>()
574 Иначе
574   Если (IsLocalSpacePosePin(OutputPin->PinType) && IsComponentSpacePosePin(InputPin->PinType))
576     Записывает в TemplateNode значение NewObject<UAnimGraphNode_LocalToComponentSpace>()
580 Если (TemplateNode != NULL)
582   Объявляет — UEdGraph* Graph = InputPin->GetOwningNode()->GetGraph();
583   Объявляет — FVector2D AverageLocation = CalculateAveragePositionBetweenNodes(InputPin, OutputPin);
585   Объявляет — UK2Node* ConversionNode = FEdGraphSchemaAction_K2NewNode::SpawnNodeFromTemplate<UK2Node>(Graph, TemplateNode, AverageLocation);
586   Вызывает AutowireConversionNode(InputPin, OutputPin, ConversionNode)
588   Возвращает true
590 Иначе
593   Возвращает Super::CreateAutomaticConversionNodeAndConnections(PinA, PinB)
```

<a id="sym-998772"></a>

## IsAimOffsetBlendSpace

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 597 · function

```
bool IsAimOffsetBlendSpace(UBlendSpace * BlendSpace)
```

AST · строки 597–601

```
599 Возвращает BlendSpace->IsA(UAimOffsetBlendSpace::StaticClass()) || BlendSpace->IsA(UAimOffsetBlendSpace1D::StaticClass())
```

<a id="sym-998773"></a>

## UAnimationGraphSchema::SpawnNodeFromAsset

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 603 · function

```
void UAnimationGraphSchema::SpawnNodeFromAsset(UAnimationAsset * Asset,const UE::Slate::FDeprecateVector2DParameter & GraphPosition,UEdGraph * Graph,UEdGraphPin * PinIfAvailable)
```

AST · строки 603–633

```
605 Вызывает check(Graph)
606 Вызывает check(Graph->GetSchema()->IsA(UAnimationGraphSchema::StaticClass()))
607 Вызывает check(Asset)
609 Объявляет — UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForGraph(Graph));
611 Объявляет — const bool bSkelMatch = UE::Anim::BP::Editor::IsSkeletonCompatible(AnimBlueprint, Asset);
612 Объявляет — const bool bTypeMatch = (PinIfAvailable == nullptr) || UAnimationGraphSchema::IsLocalSpacePosePin(PinIfAvailable->PinType);
613 Объявляет — const bool bDirectionMatch = (PinIfAvailable == nullptr) || (PinIfAvailable->Direction == EGPD_Input);
615 Если (bSkelMatch && bTypeMatch && bDirectionMatch)
617   Объявляет — FEdGraphSchemaAction_K2NewNode Action;
619   Объявляет — UClass* NewNodeClass = GetNodeClassForAsset(Asset->GetClass());
621   Если (NewNodeClass)
623     Вызывает check(NewNodeClass->IsChildOf(UAnimGraphNode_AssetPlayerBase::StaticClass()))
625     Объявляет — UAnimGraphNode_AssetPlayerBase* NewNode = NewObject<UAnimGraphNode_AssetPlayerBase>(GetTransientPackage(), NewNodeClass);
626     Вызывает NewNode->SetAnimationAsset(Asset)
627     Вызывает NewNode->CopySettingsFromAnimationAsset(Asset)
628     Записывает в Action.NodeTemplate значение NewNode
630     Вызывает Action.PerformAction(Graph, PinIfAvailable, GraphPosition)
```

<a id="sym-998774"></a>

## UAnimationGraphSchema::SpawnRigidBodyNodeFromAsset

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 635 · function

```
void UAnimationGraphSchema::SpawnRigidBodyNodeFromAsset(UPhysicsAsset * Asset,const UE::Slate::FDeprecateVector2DParameter & GraphPosition,UEdGraph * Graph)
```

AST · строки 635–648

```
637 Вызывает check(Graph)
638 Вызывает check(Graph->GetSchema()->IsA(UAnimationGraphSchema::StaticClass()))
639 Вызывает check(Asset)
641 Объявляет — FEdGraphSchemaAction_K2NewNode Action;
643 Объявляет — UAnimGraphNode_RigidBody* NewNode = NewObject<UAnimGraphNode_RigidBody>(GetTransientPackage());
644 Записывает в NewNode->Node.OverridePhysicsAsset значение Asset
645 Записывает в Action.NodeTemplate значение NewNode
647 Вызывает Action.PerformAction(Graph, nullptr, GraphPosition)
```

<a id="sym-998775"></a>

## UAnimationGraphSchema::UpdateNodeWithAsset

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 650 · function

```
void UAnimationGraphSchema::UpdateNodeWithAsset(UK2Node * K2Node,UAnimationAsset * Asset)
```

AST · строки 650–668

```
652 Если (Asset != NULL)
654   Если (UAnimGraphNode_AssetPlayerBase* AssetPlayerNode = Cast<UAnimGraphNode_AssetPlayerBase>(K2Node))
656     Если (AssetPlayerNode->SupportsAssetClass(Asset->GetClass()) != EAnimAssetHandlerType::NotSupported)
658       Объявляет — const FScopedTransaction Transaction(LOCTEXT("UpdateNodeWithAsset", "Updating Node with Asset"));
659       Вызывает AssetPlayerNode->Modify()
661       Вызывает AssetPlayerNode->SetAnimationAsset(Asset)
663       Вызывает K2Node->GetSchema()->ForceVisualizationCacheClear()
664       Вызывает K2Node->ReconstructNode()
```

<a id="sym-998776"></a>

## UAnimationGraphSchema::DroppedAssetsOnGraph

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 670 · function

```
void UAnimationGraphSchema::DroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

AST · строки 670–691

```
672 Если (Graph != nullptr)
674   Если (UAnimationAsset* AnimationAsset = FAssetData::GetFirstAsset<UAnimationAsset>(Assets))
676     Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(Graph);
677     Если (!AssetReferenceFilter.IsValid() || AssetReferenceFilter->PassesFilter(FAssetData(AnimationAsset)))
679       Вызывает SpawnNodeFromAsset(AnimationAsset, GraphPosition, Graph, nullptr)
682   Иначе
682     Если (UPhysicsAsset* PhysicsAsset = FAssetData::GetFirstAsset<UPhysicsAsset>(Assets))
684       Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(Graph);
685       Если (!AssetReferenceFilter.IsValid() || AssetReferenceFilter->PassesFilter(FAssetData(PhysicsAsset)))
687         Вызывает SpawnRigidBodyNodeFromAsset(PhysicsAsset, FDeprecateSlateVector2D(GraphPosition), Graph)
```

<a id="sym-998777"></a>

## UAnimationGraphSchema::DroppedAssetsOnNode

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 693 · function

```
void UAnimationGraphSchema::DroppedAssetsOnNode(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraphNode * Node) const
```

AST · строки 693–705

```
695 Объявляет — UAnimationAsset* Asset = FAssetData::GetFirstAsset<UAnimationAsset>(Assets);
696 Объявляет — UK2Node* K2Node = Cast<UK2Node>(Node);
697 Если ((Asset != nullptr) && (K2Node!= nullptr))
699   Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(K2Node->GetGraph());
700   Если (!AssetReferenceFilter.IsValid() || AssetReferenceFilter->PassesFilter(FAssetData(Asset)))
702     Вызывает UpdateNodeWithAsset(K2Node, Asset)
```

<a id="sym-998778"></a>

## UAnimationGraphSchema::DroppedAssetsOnPin

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 707 · function

```
void UAnimationGraphSchema::DroppedAssetsOnPin(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraphPin * Pin) const
```

AST · строки 707–720

```
709 Объявляет — UAnimationAsset* Asset = FAssetData::GetFirstAsset<UAnimationAsset>(Assets);
710 Если ((Asset != nullptr) && (Pin != nullptr))
712   Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(Pin->GetOwningNode()->GetGraph());
713   Если (!AssetReferenceFilter.IsValid() || AssetReferenceFilter->PassesFilter(FAssetData(Asset)))
716     Объявляет — const FVector2f FixedOffset(-250.0f, 50.0f);
717     Вызывает SpawnNodeFromAsset(Asset, GraphPosition + FixedOffset, Pin->GetOwningNode()->GetGraph(), Pin)
```

<a id="sym-998779"></a>

## UAnimationGraphSchema::GetAssetsNodeHoverMessage

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 722 · function

```
void UAnimationGraphSchema::GetAssetsNodeHoverMessage(const TArray<FAssetData> & Assets,const UEdGraphNode * HoverNode,FString & OutTooltipText,bool & OutOkIcon) const
```

AST · строки 722–763

```
724 Объявляет — UAnimationAsset* Asset = FAssetData::GetFirstAsset<UAnimationAsset>(Assets);
725 Если ((Asset == nullptr) || (HoverNode == nullptr) || !HoverNode->IsA(UAnimGraphNode_Base::StaticClass()))
727   Вызывает OutTooltipText.Reset()
728   Записывает в OutOkIcon значение false
729   Завершает вызов без значения
732 Объявляет — bool bCanPlayAsset = SupportNodeClassForAsset(Asset->GetClass(), HoverNode->GetClass());
735 Объявляет — UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(HoverNode));
736 Объявляет — const bool bSkelMatch = UE::Anim::BP::Editor::IsSkeletonCompatible(AnimBlueprint, Asset);
738 Если (!bSkelMatch)
740   Записывает в OutOkIcon значение false
741   Записывает в OutTooltipText значение LOCTEXT("SkeletonsNotCompatible", "Skeletons are not compatible").ToString()
743 Иначе
743   Если (bCanPlayAsset)
745     Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(HoverNode->GetGraph());
746     Объявляет — FText FailureReason;
747     Если (AssetReferenceFilter.IsValid() && !AssetReferenceFilter->PassesFilter(FAssetData(Asset), &FailureReason))
749       Записывает в OutOkIcon значение false
750       Записывает в OutTooltipText значение FailureReason.ToString()
752     Иначе
754       Записывает в OutOkIcon значение true
755       Записывает в OutTooltipText значение FText::Format(LOCTEXT("AssetNodeHoverMessage_Success", "Change node to play '{0}'"), FText::FromString(Asset->GetName())).ToString()
758   Иначе
760     Записывает в OutOkIcon значение false
761     Записывает в OutTooltipText значение FText::Format(LOCTEXT("AssetNodeHoverMessage_Fail", "Cannot play '{0}' on this node type"), FText::FromString(Asset->GetName())).ToString()
```

<a id="sym-998780"></a>

## UAnimationGraphSchema::GetAssetsPinHoverMessage

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 765 · function

```
void UAnimationGraphSchema::GetAssetsPinHoverMessage(const TArray<FAssetData> & Assets,const UEdGraphPin * HoverPin,FString & OutTooltipText,bool & OutOkIcon) const
```

AST · строки 765–802

```
767 Объявляет — UAnimationAsset* Asset = FAssetData::GetFirstAsset<UAnimationAsset>(Assets);
768 Если ((Asset == nullptr) || (HoverPin == nullptr))
770   Вызывает OutTooltipText.Reset()
771   Записывает в OutOkIcon значение false
772   Завершает вызов без значения
776 Объявляет — UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForNode(HoverPin->GetOwningNode()));
778 Объявляет — const bool bSkelMatch = UE::Anim::BP::Editor::IsSkeletonCompatible(AnimBlueprint, Asset);
779 Объявляет — const bool bTypeMatch = UAnimationGraphSchema::IsLocalSpacePosePin(HoverPin->PinType);
780 Объявляет — const bool bDirectionMatch = HoverPin->Direction == EGPD_Input;
782 Если (bSkelMatch && bTypeMatch && bDirectionMatch)
784   Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(HoverPin->GetOwningNode()->GetGraph());
785   Объявляет — FText FailureReason;
786   Если (AssetReferenceFilter.IsValid() && !AssetReferenceFilter->PassesFilter(FAssetData(Asset), &FailureReason))
788     Записывает в OutOkIcon значение false
789     Записывает в OutTooltipText значение FailureReason.ToString()
791   Иначе
793     Записывает в OutOkIcon значение true
794     Записывает в OutTooltipText значение FText::Format(LOCTEXT("AssetPinHoverMessage_Success", "Play {0} and feed to {1}"), FText::FromString(Asset->GetName()), FText::FromName(HoverPin->PinName)).ToString()
797 Иначе
799   Записывает в OutOkIcon значение false
800   Записывает в OutTooltipText значение LOCTEXT("AssetPinHoverMessage_Fail", "Type or direction mismatch; must be wired to a pose input").ToString()
```

<a id="sym-998781"></a>

## UAnimationGraphSchema::GetAssetsGraphHoverMessage

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 804 · function

```
void UAnimationGraphSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

AST · строки 804–858

```
806 Если (UAnimationAsset* AnimationAsset = FAssetData::GetFirstAsset<UAnimationAsset>(Assets))
808   Объявляет — UAnimBlueprint* AnimBlueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForGraph(HoverGraph));
809   Объявляет — const bool bSkelMatch = UE::Anim::BP::Editor::IsSkeletonCompatible(AnimBlueprint, AnimationAsset);
810   Если (!bSkelMatch)
812     Записывает в OutOkIcon значение false
813     Если (AnimBlueprint && AnimBlueprint->bIsTemplate)
815       Записывает в OutTooltipText значение LOCTEXT("TemplateNotAllowed", "Template animation blueprints cannot reference assets").ToString()
817     Иначе
819       Записывает в OutTooltipText значение LOCTEXT("SkeletonsNotCompatible", "Skeletons are not compatible").ToString()
822   Иначе
822     Если (UAnimMontage* Montage = Cast<UAnimMontage>(AnimationAsset))
824       Записывает в OutOkIcon значение false
825       Записывает в OutTooltipText значение LOCTEXT("NoMontagesInAnimGraphs", "Montages cannot be used in animation graphs").ToString()
827     Иначе
829       Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(HoverGraph);
830       Объявляет — FText FailureReason;
831       Если (AssetReferenceFilter.IsValid() && !AssetReferenceFilter->PassesFilter(FAssetData(AnimationAsset), &FailureReason))
833         Записывает в OutOkIcon значение false
834         Записывает в OutTooltipText значение FailureReason.ToString()
836       Иначе
838         Записывает в OutOkIcon значение true
839         Вызывает OutTooltipText.Reset()
843 Иначе
843   Если (UPhysicsAsset* PhysicsAsset = FAssetData::GetFirstAsset<UPhysicsAsset>(Assets))
845     Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(HoverGraph);
846     Объявляет — FText FailureReason;
847     Если (AssetReferenceFilter.IsValid() && !AssetReferenceFilter->PassesFilter(FAssetData(PhysicsAsset), &FailureReason))
849       Записывает в OutOkIcon значение false
850       Записывает в OutTooltipText значение FailureReason.ToString()
852     Иначе
854       Записывает в OutOkIcon значение true
855       Вызывает OutTooltipText.Reset()
```

<a id="sym-998782"></a>

## UAnimationGraphSchema::GetContextMenuActions

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 860 · function

```
void UAnimationGraphSchema::GetContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 860–886

```
862 Вызывает Super::GetContextMenuActions(Menu, Context)
864 Если (const UAnimGraphNode_Base* AnimGraphNode = Cast<UAnimGraphNode_Base>(Context->Node))
868   Объявляет — FToolMenuSection& Section = Menu->AddSection("AnimGraphSchemaNodeActions", LOCTEXT("AnimNodeActionsMenuHeader", "Anim Node Actions"));
869   Если (GetDefault<UAnimBlueprintSettings>()->bAllowPoseWatches)
871     Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().TogglePoseWatch)
873   Вызывает Section.AddMenuEntry(FAnimGraphCommands::Get().HideUnboundPropertyPins)
876   Если (Context->Pin && !IsPosePin(Context->Pin->PinType))
878     Объявляет — TSharedPtr<SWidget> BindingWidget = MakeBindingWidgetForPin({ const_cast<UAnimGraphNode_Base*>(AnimGraphNode) }, Context->Pin->GetFName(), false, true);
879     Если (BindingWidget.IsValid())
881       Объявляет — FToolMenuSection& Section = Menu->AddSection("EdGraphSchemaPinActions");
882       Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("BindingWidget", BindingWidget.ToSharedRef(), LOCTEXT("BindingWidgetLabel", "Binding"), true))
```

<a id="sym-998783"></a>

## UAnimationGraphSchema::HideUnboundPropertyPins

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 888 · function

```
void UAnimationGraphSchema::HideUnboundPropertyPins(UAnimGraphNode_LinkedAnimGraphBase * Node)
```

AST · строки 888–903

```
890 Объявляет — TArrayView<FOptionalPinFromProperty> OptionalPins = Node->CustomPinProperties;
892 Перебор — for (FOptionalPinFromProperty& OptionalPin : OptionalPins)
894   Объявляет — FName PropertyName;
895   Объявляет — FProperty* Property = nullptr;
896   Объявляет — int32 PinIndex = 0;
897   Вызывает Node->GetPinBindingInfo(OptionalPin.PropertyName, PropertyName, Property, PinIndex)
898   Если (Node->IsPinUnlinkedUnboundAndUnset(OptionalPin.PropertyName.ToString(), EGPD_Input))
900     Вызывает Node->SetCustomPinVisibility(false, PinIndex)
```

<a id="sym-998784"></a>

## UAnimationGraphSchema::MakeBindingWidgetForPin

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 905 · function

```
TSharedPtr<SWidget> UAnimationGraphSchema::MakeBindingWidgetForPin(const TArray<UAnimGraphNode_Base * > & InAnimGraphNodes,FName InPinName,bool bInOnGraphNode,TAttribute<bool> bInIsEnabled)
```

AST · строки 905–986

```
907 Объявляет — const UAnimGraphNode_Base* FirstNode = InAnimGraphNodes[0];
909 Объявляет — FProperty* PinProperty = nullptr;
910 Объявляет — int32 OptionalPinIndex = INDEX_NONE;
911 Объявляет — FName BindingName = NAME_None;
912 Если (FirstNode && FirstNode->GetPinBindingInfo(InPinName, BindingName, PinProperty, OptionalPinIndex))
914   Вызывает check(PinProperty)
915   Вызывает check(OptionalPinIndex != INDEX_NONE)
916   Вызывает check(BindingName != NAME_None)
918   Объявляет — const bool bPropertyIsOnFNode = FirstNode->GetFNodeProperty() != nullptr && (FirstNode->GetFNodeProperty()->Struct->IsChildOf(PinProperty->GetOwner<UScriptStruct>()));
920   Объявляет — UAnimGraphNode_Base::FAnimPropertyBindingWidgetArgs BindingArgs(InAnimGraphNodes, PinProperty, InPinName, BindingName, OptionalPinIndex);
922   Записывает в BindingArgs.OnGetOptionalPins значение UAnimGraphNode_Base::FAnimPropertyBindingWidgetArgs::FOnGetOptionalPins::CreateLambda([bPropertyIsOnFNode](UAnimGraphNode_Base* InNode, TArrayView<FOptionalPinFromProperty>& OutOptionalPins) { if(UAnimGraphNode_CustomProperty* CustomProperty = Cast<UAnimGraphNode_CustomProperty>(InNode)) { if(bPropertyIsOnFNode) { OutOptionalPins = InNode->ShowPinForProperties; } else { OutOptionalPins = CustomProperty->CustomPinProperties; } } else { OutOptionalPins = InNode->ShowPinForProperties; } })
940   Записывает в BindingArgs.OnSetPinVisibility значение UAnimGraphNode_Base::FAnimPropertyBindingWidgetArgs::FOnSetPinVisibility::CreateLambda([bPropertyIsOnFNode](UAnimGraphNode_Base* InNode, bool bInVisible, int32 InOptionalPinIndex) { if(UAnimGraphNode_CustomProperty* CustomProperty = Cast<UAnimGraphNode_CustomProperty>(InNode)) { if(bPropertyIsOnFNode) { InNode->SetPinVisibility(bInVisible, InOptionalPinIndex); } else { CustomProperty->SetCustomPinVisibility(bInVisible, InOptionalPinIndex); } } else { InNode->SetPinVisibility(bInVisible, InOptionalPinIndex); } })
960   Записывает в BindingArgs.bPropertyIsOnFNode значение bPropertyIsOnFNode
961   Записывает в BindingArgs.bOnGraphNode значение bInOnGraphNode
964   Возвращает SNew(SBox) .IsEnabled(bInIsEnabled) .Visibility_Lambda([BindingName, FirstNode, bInOnGraphNode]() { if(bInOnGraphNode) { if (FirstNode->HasBinding(BindingName)) { return EVisibility::Visible; } return EVisibility::Collapsed; } return EVisibility::Visible; }) [ UAnimGraphNode_Base::MakePropertyBindingWidget(BindingArgs) ]
985 Возвращает nullptr
```

<a id="sym-998785"></a>

## UAnimationGraphSchema::MakeBindingWidgetForPin::__anon586a51df0102

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 923 · function

```
UAnimationGraphSchema::MakeBindingWidgetForPin::__anon586a51df0102(UAnimGraphNode_Base* InNode, TArrayView<FOptionalPinFromProperty>& OutOptionalPins)
```

Лямбда AST · строки 923–939

```
922 Захват лямбды — [bPropertyIsOnFNode]
924 Если (UAnimGraphNode_CustomProperty* CustomProperty = Cast<UAnimGraphNode_CustomProperty>(InNode))
926   Если (bPropertyIsOnFNode)
928     Записывает в OutOptionalPins значение InNode->ShowPinForProperties
930   Иначе
932     Записывает в OutOptionalPins значение CustomProperty->CustomPinProperties
935 Иначе
937   Записывает в OutOptionalPins значение InNode->ShowPinForProperties
```

<a id="sym-998786"></a>

## UAnimationGraphSchema::MakeBindingWidgetForPin::__anon586a51df0202

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 941 · function

```
UAnimationGraphSchema::MakeBindingWidgetForPin::__anon586a51df0202(UAnimGraphNode_Base* InNode, bool bInVisible, int32 InOptionalPinIndex)
```

Лямбда AST · строки 941–957

```
940 Захват лямбды — [bPropertyIsOnFNode]
942 Если (UAnimGraphNode_CustomProperty* CustomProperty = Cast<UAnimGraphNode_CustomProperty>(InNode))
944   Если (bPropertyIsOnFNode)
946     Вызывает InNode->SetPinVisibility(bInVisible, InOptionalPinIndex)
948   Иначе
950     Вызывает CustomProperty->SetCustomPinVisibility(bInVisible, InOptionalPinIndex)
953 Иначе
955   Вызывает InNode->SetPinVisibility(bInVisible, InOptionalPinIndex)
```

<a id="sym-998787"></a>

## UAnimationGraphSchema::MakeBindingWidgetForPin::__anon586a51df0302

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 967 · function

```
UAnimationGraphSchema::MakeBindingWidgetForPin::__anon586a51df0302()
```

Лямбда AST · строки 967–979

```
966 Захват лямбды — [BindingName, FirstNode, bInOnGraphNode]
968 Если (bInOnGraphNode)
970   Если (FirstNode->HasBinding(BindingName))
972     Возвращает EVisibility::Visible
975   Возвращает EVisibility::Collapsed
978 Возвращает EVisibility::Visible
```

<a id="sym-998788"></a>

## UAnimationGraphSchema::GetPinDisplayName

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 988 · function

```
FText UAnimationGraphSchema::GetPinDisplayName(const UEdGraphPin * Pin) const
```

AST · строки 988–1002

```
990 Вызывает check(Pin != NULL)
992 Объявляет — FText DisplayName = Super::GetPinDisplayName(Pin);
994 Если (UAnimGraphNode_Base* Node = Cast<UAnimGraphNode_Base>(Pin->GetOwningNode()))
996   Объявляет — FString ProcessedDisplayName = DisplayName.ToString();
997   Вызывает Node->PostProcessPinName(Pin, ProcessedDisplayName)
998   Записывает в DisplayName значение FText::FromString(ProcessedDisplayName)
1001 Возвращает DisplayName
```

<a id="sym-998789"></a>

## UAnimationGraphSchema::CanDuplicateGraph

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 1004 · function

```
bool UAnimationGraphSchema::CanDuplicateGraph(UEdGraph * InSourceGraph) const
```

AST · строки 1004–1007

```
1006 Возвращает InSourceGraph->GetFName() != UEdGraphSchema_K2::GN_AnimGraph && !InSourceGraph->IsA<UAnimationBlendSpaceSampleGraph>()
```

<a id="sym-998790"></a>

## UAnimationGraphSchema::GetGraphDisplayInformation

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 1009 · function

```
void UAnimationGraphSchema::GetGraphDisplayInformation(const UEdGraph & Graph,FGraphDisplayInfo & DisplayInfo) const
```

AST · строки 1009–1057

```
1011 Если (GetGraphType(&Graph) == GT_Animation)
1013   Записывает в DisplayInfo.PlainName значение FText::FromString(Graph.GetName())
1014   Записывает в DisplayInfo.DisplayName значение DisplayInfo.PlainName
1015   Записывает в DisplayInfo.Tooltip значение Graph.GetFName() == UEdGraphSchema_K2::GN_AnimGraph ? LOCTEXT("GraphTooltip_AnimGraph", "Graph used to blend together different animations.") : LOCTEXT("GraphTooltip_AnimGraphLayer", "Layer used to organize blending into sub-graphs.")
1019   Если (!Graph.bAllowDeletion)
1022     Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(&Graph))
1024       Объявляет — TSubclassOf<UInterface> Interface;
1026       Объявляет — auto FindInterfaceForGraph = [&Blueprint, &Graph](TSubclassOf<UInterface>& OutInterface) { for(const FBPInterfaceDescription& InterfaceDesc : Blueprint->ImplementedInterfaces) { for(UEdGraph* InterfaceGraph : InterfaceDesc.Graphs) { if(InterfaceGraph == &Graph) { OutInterface = InterfaceDesc.Interface; return true; } } } return false; };
1043       Если (FindInterfaceForGraph(Interface))
1045         Записывает в DisplayInfo.Tooltip значение FText::Format(LOCTEXT("GraphTooltip_AnimGraphInterface", "Layer inherited from interface '{0}'."), FText::FromString(Interface.Get()->GetName()))
1050   Записывает в DisplayInfo.DocLink значение TEXT("Shared/Editors/BlueprintEditor/GraphTypes")
1051   Записывает в DisplayInfo.DocExcerptName значение TEXT("AnimGraph")
1053 Иначе
1055   Вызывает Super::GetGraphDisplayInformation(Graph, DisplayInfo)
```

<a id="sym-998791"></a>

## UAnimationGraphSchema::GetGraphDisplayInformation::__anon586a51df0402

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 1027 · function

```
UAnimationGraphSchema::GetGraphDisplayInformation::__anon586a51df0402(TSubclassOf<UInterface>& OutInterface)
```

Лямбда AST · строки 1027–1041

```
1026 Захват лямбды — [&Blueprint, &Graph]
1028 Перебор — for(const FBPInterfaceDescription& InterfaceDesc : Blueprint->ImplementedInterfaces)
1030   Перебор — for(UEdGraph* InterfaceGraph : InterfaceDesc.Graphs)
1032     Если (InterfaceGraph == &Graph)
1034       Записывает в OutInterface значение InterfaceDesc.Interface
1035       Возвращает true
1040 Возвращает false
```

<a id="sym-998792"></a>

## UAnimationGraphSchema::AutoArrangeInterfaceGraph

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 1059 · function

```
void UAnimationGraphSchema::AutoArrangeInterfaceGraph(UEdGraph & Graph)
```

AST · строки 1059–1102

```
1062 Объявляет — TArray<UAnimGraphNode_Root*> RootNodes;
1063 Вызывает Graph.GetNodesOfClass<UAnimGraphNode_Root>(RootNodes)
1064 Вызывает check(RootNodes.Num() == 1)
1065 Объявляет — UAnimGraphNode_Root* Root = RootNodes[0];
1067 Объявляет — TArray<UAnimGraphNode_LinkedInputPose*> LinkedInputPoseNodes;
1068 Вызывает Graph.GetNodesOfClass<UAnimGraphNode_LinkedInputPose>(LinkedInputPoseNodes)
1070 Объявляет — FBox2D RootBounds(FVector2D(Root->NodePosX, Root->NodePosY), FVector2D(Root->NodePosX + 130, Root->NodePosY + 200));
1072 Объявляет — double TotalHeight = 0.0;
1073 Объявляет — double MaxWidth = 0.0;
1074 Объявляет — const int32 HeightPerProperty = 30;
1076 Перебор — for(UAnimGraphNode_LinkedInputPose* Node : LinkedInputPoseNodes)
1078   Объявляет — FBox2D LinkedInputPoseBounds( FVector2D(Node->NodePosX, Node->NodePosY), FVector2D(Node->NodePosX + 400.0, Node->NodePosY + 100.0 + (Node->GetNumInputs() * HeightPerProperty)) );
1083   Объявляет — FVector2D BoundsSize = LinkedInputPoseBounds.GetSize();
1084   Обновляет TotalHeight операцией += с BoundsSize.Y + 10.0
1085   Записывает в MaxWidth значение FMath::Max(BoundsSize.X, MaxWidth)
1088 Объявляет — double NodeOffset = RootBounds.GetCenter().Y - (TotalHeight * 0.5);
1089 Объявляет — double NodePosX = RootBounds.Min.X - (MaxWidth + 100.0);
1090 Перебор — for(UAnimGraphNode_LinkedInputPose* Node : LinkedInputPoseNodes)
1092   Записывает в Node->NodePosX значение static_cast<int32>(NodePosX)
1093   Записывает в Node->NodePosY значение static_cast<int32>(NodeOffset)
1095   Объявляет — FBox2D LinkedInputPoseBounds( FVector2D(Node->NodePosX, Node->NodePosY), FVector2D(Node->NodePosX + 400.0, Node->NodePosY + 100.0 + (Node->GetNumInputs() * HeightPerProperty)) );
1100   Обновляет NodeOffset операцией += с LinkedInputPoseBounds.GetSize().Y + 10.0
```

<a id="sym-998793"></a>

## UAnimationGraphSchema::ConformAnimGraphToInterface

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 1104 · function

```
void UAnimationGraphSchema::ConformAnimGraphToInterface(UBlueprint * InBlueprint,UEdGraph & InGraph,UFunction * InFunction)
```

AST · строки 1104–1184

```
1106 Если (const UAnimationGraphSchema* Schema = ExactCast<UAnimationGraphSchema>(InGraph.GetSchema()))
1109   Объявляет — TArray<UAnimGraphNode_Root*> RootNodes;
1110   Вызывает InGraph.GetNodesOfClass<UAnimGraphNode_Root>(RootNodes)
1112   Вызывает check(RootNodes.Num() == 1)
1113   Вызывает RootNodes[0]->Node.SetGroup(*FObjectEditorUtils::GetCategoryText(InFunction).ToString())
1115   Объявляет — TArray<UAnimGraphNode_LinkedInputPose*> LinkedInputPoseNodes;
1116   Вызывает InGraph.GetNodesOfClass<UAnimGraphNode_LinkedInputPose>(LinkedInputPoseNodes)
1118   Перебор — for(UAnimGraphNode_LinkedInputPose* LinkedInputPoseNode : LinkedInputPoseNodes)
1121     Вызывает LinkedInputPoseNode->ConformInputPoseName()
1124     Если (!LinkedInputPoseNode->ValidateAgainstFunctionReference())
1126       Вызывает InGraph.RemoveNode(LinkedInputPoseNode)
1130   Объявляет — UClass* InterfaceClass = CastChecked<UClass>(InFunction->GetOuter());
1133   Объявляет — int32 CurrentPoseIndex = 0;
1134   Цикл — for (TFieldIterator<FProperty> PropIt(InFunction); PropIt && (PropIt->PropertyFlags & CPF_Parm); ++PropIt)
1136     Объявляет — FProperty* Param = *PropIt;
1138     Объявляет — const bool bIsFunctionInput = !Param->HasAnyPropertyFlags(CPF_OutParm) || Param->HasAnyPropertyFlags(CPF_ReferenceParm);
1140     Если (bIsFunctionInput)
1142       Объявляет — FEdGraphPinType PinType;
1143       Если (Schema->ConvertPropertyToPinType(Param, PinType))
1146         Если (UAnimationGraphSchema::IsPosePin(PinType))
1148           Объявляет — UAnimGraphNode_LinkedInputPose** MatchingNode = LinkedInputPoseNodes.FindByPredicate( [CurrentPoseIndex](UAnimGraphNode_LinkedInputPose* InLinkedInputPoseNode) { return InLinkedInputPoseNode->InputPoseIndex == CurrentPoseIndex; });
1154           Если (MatchingNode == nullptr)
1156             Объявляет — const FName GraphName = InGraph.GetFName();
1159             Объявляет — FGuid GraphGuid;
1160             Вызывает FBlueprintEditorUtils::GetFunctionGuidFromClassByFieldName(FBlueprintEditorUtils::GetMostUpToDateClass(InterfaceClass), GraphName, GraphGuid)
1163             Объявляет — FGraphNodeCreator<UAnimGraphNode_LinkedInputPose> LinkedInputPoseNodeCreator(InGraph);
1164             Объявляет — UAnimGraphNode_LinkedInputPose* LinkedInputPoseNode = LinkedInputPoseNodeCreator.CreateNode();
1165             Вызывает LinkedInputPoseNode->FunctionReference.SetExternalMember(GraphName, InterfaceClass, GraphGuid)
1166             Записывает в LinkedInputPoseNode->Node.Name значение Param->GetFName()
1167             Записывает в LinkedInputPoseNode->InputPoseIndex значение CurrentPoseIndex
1169             Вызывает LinkedInputPoseNode->ReconstructNode()
1170             Вызывает SetNodeMetaData(LinkedInputPoseNode, FNodeMetadata::DefaultGraphNode)
1171             Вызывает LinkedInputPoseNodeCreator.Finalize()
1173             Объявляет — FVector2D NewPosition = GetPositionForNewLinkedInputPoseNode(InGraph);
1174             Записывает в LinkedInputPoseNode->NodePosX значение static_cast<int32>(NewPosition.X)
1175             Записывает в LinkedInputPoseNode->NodePosY значение static_cast<int32>(NewPosition.Y)
1178           Операция — CurrentPoseIndex++
```

<a id="sym-998794"></a>

## UAnimationGraphSchema::ConformAnimGraphToInterface::__anon586a51df0502

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 1150 · function

```
UAnimationGraphSchema::ConformAnimGraphToInterface::__anon586a51df0502(UAnimGraphNode_LinkedInputPose* InLinkedInputPoseNode)
```

Лямбда AST · строки 1150–1152

```
1149 Захват лямбды — [CurrentPoseIndex]
1151 Возвращает InLinkedInputPoseNode->InputPoseIndex == CurrentPoseIndex
```

<a id="sym-998795"></a>

## UAnimationGraphSchema::ConformAnimLayersByGuid

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 1186 · function

```
void UAnimationGraphSchema::ConformAnimLayersByGuid(const UAnimBlueprint * InAnimBlueprint,const FBPInterfaceDescription & CurrentInterfaceDesc)
```

AST · строки 1186–1218

```
1188 Объявляет — const UBlueprint* InterfaceBlueprint = CastChecked<UBlueprint>(CurrentInterfaceDesc.Interface->ClassGeneratedBy);
1190 Объявляет — TArray<UEdGraph*> InterfaceGraphs;
1191 Вызывает InterfaceBlueprint->GetAllGraphs(InterfaceGraphs)
1193 Объявляет — TArray<UEdGraph*> Graphs;
1194 Вызывает InAnimBlueprint->GetAllGraphs(Graphs)
1196 Перебор — for (UEdGraph* Graph : Graphs)
1198   Объявляет — TArray<UAnimGraphNode_LinkedAnimLayer*> LayerNodes;
1199   Вызывает Graph->GetNodesOfClass<UAnimGraphNode_LinkedAnimLayer>(LayerNodes)
1201   Перебор — for (UAnimGraphNode_LinkedAnimLayer* LayerNode : LayerNodes)
1203     Вызывает LayerNode->UpdateGuidForLayer()
1205     Если (LayerNode->InterfaceGuid.IsValid())
1207       Перебор — for (UEdGraph* InterfaceGraph : InterfaceGraphs)
1210         Если (InterfaceGraph->GraphGuid == LayerNode->InterfaceGuid && InterfaceGraph->GetFName() != LayerNode->GetLayerName())
1212           Вызывает LayerNode->SetLayerName(InterfaceGraph->GetFName())
```

<a id="sym-998796"></a>

## UAnimationGraphSchema::GetPositionForNewLinkedInputPoseNode

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 1220 · function

```
FVector2D UAnimationGraphSchema::GetPositionForNewLinkedInputPoseNode(UEdGraph & InGraph)
```

AST · строки 1220–1273

```
1222 Объявляет — TArray<UAnimGraphNode_LinkedInputPose*> LinkedInputPoseNodes;
1223 Вызывает InGraph.GetNodesOfClass<UAnimGraphNode_LinkedInputPose>(LinkedInputPoseNodes)
1225 Если (LinkedInputPoseNodes.Num() == 0)
1227   Объявляет — TArray<UAnimGraphNode_Base*> AllNodes;
1228   Вызывает InGraph.GetNodesOfClass<UAnimGraphNode_Base>(AllNodes)
1231   Объявляет — FBox2D AllNodesBounds(ForceInit);
1232   Перебор — for(UAnimGraphNode_Base* Node : AllNodes)
1234     Объявляет — FBox2D NodeBounds( FVector2D(Node->NodePosX, Node->NodePosY), FVector2D(Node->NodePosX + 400, Node->NodePosY + 100) );
1239     Обновляет AllNodesBounds операцией += с NodeBounds
1242   Возвращает FVector2D(AllNodesBounds.Min.X - 300.0f, AllNodesBounds.Min.Y)
1244 Иначе
1246   Объявляет — const int32 HeightPerProperty = 30;
1249   Объявляет — UAnimGraphNode_LinkedInputPose* Node = LinkedInputPoseNodes[0];
1251   Объявляет — FBox2D BottomMostLinkedInputPoseBounds( FVector2D(Node->NodePosX, Node->NodePosY), FVector2D(Node->NodePosX + 400, Node->NodePosY + 100 + (Node->GetNumInputs() * HeightPerProperty)) );
1256   Цикл — for(int32 LinkedInputPoseIndex = 1; LinkedInputPoseIndex < LinkedInputPoseNodes.Num(); ++LinkedInputPoseIndex)
1258     Записывает в Node значение LinkedInputPoseNodes[LinkedInputPoseIndex]
1260     Объявляет — FBox2D LinkedInputPoseBounds( FVector2D(Node->NodePosX, Node->NodePosY), FVector2D(Node->NodePosX + 400, Node->NodePosY + 100 + (Node->GetNumInputs() * HeightPerProperty)) );
1265     Если (LinkedInputPoseBounds.Min.Y > BottomMostLinkedInputPoseBounds.Min.Y)
1267       Записывает в BottomMostLinkedInputPoseBounds значение LinkedInputPoseBounds
1271   Возвращает FVector2D(BottomMostLinkedInputPoseBounds.Min.X, BottomMostLinkedInputPoseBounds.Max.Y + 10.0f)
```

<a id="sym-998797"></a>

## UAnimationGraphSchema::MakeAssetReferenceFilter

Source/Editor/AnimGraph/Private/AnimationGraphSchema.cpp, строка 1275 · function

```
TSharedPtr<IAssetReferenceFilter> UAnimationGraphSchema::MakeAssetReferenceFilter(const UEdGraph * Graph)
```

AST · строки 1275–1288

```
1277 Если (const UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(Graph))
1279   Если (GEditor)
1281     Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
1282     Вызывает AssetReferenceFilterContext.AddReferencingAsset(Blueprint)
1283     Возвращает GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext)
1287 Возвращает {}
```

<a id="sym-998798"></a>

## UAnimationStateGraph::UAnimationStateGraph

Source/Editor/AnimGraph/Private/AnimationStateGraph.cpp, строка 12 · function

```
UAnimationStateGraph::UAnimationStateGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-998799"></a>

## UAnimationStateGraph::GetResultNode

Source/Editor/AnimGraph/Private/AnimationStateGraph.cpp, строка 17 · function

```
UAnimGraphNode_StateResult * UAnimationStateGraph::GetResultNode()
```

AST · строки 17–20

```
19 Возвращает MyResultNode
```

<a id="sym-998800"></a>

## UAnimationStateGraphSchema::UAnimationStateGraphSchema

Source/Editor/AnimGraph/Private/AnimationStateGraphSchema.cpp, строка 15 · function

```
UAnimationStateGraphSchema::UAnimationStateGraphSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-998801"></a>

## UAnimationStateGraphSchema::CreateDefaultNodesForGraph

Source/Editor/AnimGraph/Private/AnimationStateGraphSchema.cpp, строка 20 · function

```
void UAnimationStateGraphSchema::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

AST · строки 20–30

```
23 Объявляет — FGraphNodeCreator<UAnimGraphNode_StateResult> NodeCreator(Graph);
24 Объявляет — UAnimGraphNode_StateResult* ResultSinkNode = NodeCreator.CreateNode();
25 Вызывает NodeCreator.Finalize()
26 Вызывает SetNodeMetaData(ResultSinkNode, FNodeMetadata::DefaultGraphNode)
28 Объявляет — UAnimationStateGraph* TypedGraph = CastChecked<UAnimationStateGraph>(&Graph);
29 Записывает в TypedGraph->MyResultNode значение ResultSinkNode
```

<a id="sym-998802"></a>

## UAnimationStateGraphSchema::GetGraphDisplayInformation

Source/Editor/AnimGraph/Private/AnimationStateGraphSchema.cpp, строка 32 · function

```
void UAnimationStateGraphSchema::GetGraphDisplayInformation(const UEdGraph & Graph,FGraphDisplayInfo & DisplayInfo) const
```

AST · строки 32–43

```
34 Записывает в DisplayInfo.PlainName значение FText::FromString( Graph.GetName() )
36 Если (const UAnimStateNode* StateNode = Cast<const UAnimStateNode>(Graph.GetOuter()))
38   Записывает в DisplayInfo.PlainName значение FText::Format( LOCTEXT("StateNameGraphTitle", "{0} (state)"), FText::FromString( StateNode->GetStateName() ) )
41 Записывает в DisplayInfo.DisplayName значение DisplayInfo.PlainName
42 Записывает в DisplayInfo.Tooltip значение LOCTEXT("GraphTooltip_StateSchema", "States contain animation graphs that contribute to the state machine's output pose when the state is active")
```

<a id="sym-998803"></a>

## UAnimationStateGraphSchema::CanDuplicateGraph

Source/Editor/AnimGraph/Private/AnimationStateGraphSchema.cpp, строка 45 · function

```
bool UAnimationStateGraphSchema::CanDuplicateGraph(UEdGraph * InSourceGraph) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–48

```
47 Возвращает false
```

<a id="sym-998804"></a>

## UAnimationStateMachineGraph::UAnimationStateMachineGraph

Source/Editor/AnimGraph/Private/AnimationStateMachineGraph.cpp, строка 12 · function

```
UAnimationStateMachineGraph::UAnimationStateMachineGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–17

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в bAllowDeletion значение false
16 Записывает в bAllowRenaming значение true
```

<a id="sym-998805"></a>

## AddNewStateNodeAction

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 42 · function

```
TSharedPtr<FEdGraphSchemaAction_NewStateNode> AddNewStateNodeAction(FGraphContextMenuBuilder & ContextMenuBuilder,const FText & Category,const FText & MenuDesc,const FText & Tooltip,const int32 Grouping=0)
```

AST · строки 42–47

```
44 Объявляет — TSharedPtr<FEdGraphSchemaAction_NewStateNode> NewStateNode( new FEdGraphSchemaAction_NewStateNode(Category, MenuDesc, Tooltip, Grouping) );
45 Вызывает ContextMenuBuilder.AddAction( NewStateNode )
46 Возвращает NewStateNode
```

<a id="sym-998806"></a>

## FEdGraphSchemaAction_NewStateNode::PerformAction

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 52 · function

```
UEdGraphNode * FEdGraphSchemaAction_NewStateNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 52–88

```
54 Объявляет — UEdGraphNode* ResultNode = NULL;
57 Если (NodeTemplate != NULL)
59   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "K2_AddNode", "Add Node") );
60   Вызывает ParentGraph->Modify()
61   Если (FromPin)
63     Вызывает FromPin->Modify()
67   Вызывает NodeTemplate->Rename(NULL, ParentGraph)
68   Вызывает ParentGraph->AddNode(NodeTemplate, true, bSelectNewNode)
70   Вызывает NodeTemplate->CreateNewGuid()
71   Вызывает NodeTemplate->PostPlacedNewNode()
72   Вызывает NodeTemplate->AllocateDefaultPins()
73   Вызывает NodeTemplate->AutowireNewNode(FromPin)
75   Записывает в NodeTemplate->NodePosX значение static_cast<int32>(Location.X)
76   Записывает в NodeTemplate->NodePosY значение static_cast<int32>(Location.Y)
77   Вызывает NodeTemplate->SnapToGrid(GetDefault<UEditorStyleSettings>()->GridSnapSize)
79   Записывает в ResultNode значение NodeTemplate
81   Вызывает ResultNode->SetFlags(RF_Transactional)
83   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(ParentGraph);
84   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
87 Возвращает ResultNode
```

<a id="sym-998807"></a>

## FEdGraphSchemaAction_NewStateNode::AddReferencedObjects

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 90 · function

```
void FEdGraphSchemaAction_NewStateNode::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 90–96

```
92 Вызывает FEdGraphSchemaAction::AddReferencedObjects( Collector )
95 Вызывает Collector.AddReferencedObject( NodeTemplate )
```

<a id="sym-998808"></a>

## FEdGraphSchemaAction_NewStateComment::PerformAction

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 101 · function

```
UEdGraphNode * FEdGraphSchemaAction_NewStateComment::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 101–119

```
104 Объявляет — UEdGraphNode_Comment* CommentTemplate = NewObject<UEdGraphNode_Comment>();
106 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(ParentGraph);
108 Объявляет — FVector2f SpawnLocation = Location;
110 Объявляет — FSlateRect Bounds;
111 Если ((Blueprint != NULL) && FKismetEditorUtilities::GetBoundsForSelectedNodes(Blueprint, Bounds, 50.0f))
113   Вызывает CommentTemplate->SetBounds(Bounds)
114   Записывает в SpawnLocation.X значение CommentTemplate->NodePosX
115   Записывает в SpawnLocation.Y значение CommentTemplate->NodePosY
118 Возвращает FEdGraphSchemaAction_NewNode::SpawnNodeFromTemplate<UEdGraphNode_Comment>(ParentGraph, CommentTemplate, SpawnLocation)
```

<a id="sym-998809"></a>

## UAnimationStateMachineSchema::UAnimationStateMachineSchema

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 126 · function

```
UAnimationStateMachineSchema::UAnimationStateMachineSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 126–129

```
127 Инициализирует — : Super(ObjectInitializer)
128 Пустое тело функции.
```

<a id="sym-998810"></a>

## UAnimationStateMachineSchema::CreateDefaultNodesForGraph

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 131 · function

```
void UAnimationStateMachineSchema::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

AST · строки 131–143

```
134 Объявляет — FGraphNodeCreator<UAnimStateEntryNode> NodeCreator(Graph);
135 Объявляет — UAnimStateEntryNode* EntryNode = NodeCreator.CreateNode();
136 Вызывает NodeCreator.Finalize()
137 Вызывает SetNodeMetaData(EntryNode, FNodeMetadata::DefaultGraphNode)
139 Если (UAnimationStateMachineGraph* StateMachineGraph = CastChecked<UAnimationStateMachineGraph>(&Graph))
141   Записывает в StateMachineGraph->EntryNode значение EntryNode
```

<a id="sym-998811"></a>

## UAnimationStateMachineSchema::CanCreateConnection

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 145 · function

```
const FPinConnectionResponse UAnimationStateMachineSchema::CanCreateConnection(const UEdGraphPin * PinA,const UEdGraphPin * PinB) const
```

AST · строки 145–214

```
148 Если (PinA->GetOwningNode() == PinB->GetOwningNode())
150   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("Both are on the same node"))
154 Объявляет — const bool bPinAIsEntry = PinA->GetOwningNode()->IsA(UAnimStateEntryNode::StaticClass());
155 Объявляет — const bool bPinBIsEntry = PinB->GetOwningNode()->IsA(UAnimStateEntryNode::StaticClass());
156 Объявляет — const bool bPinAIsStateNode = PinA->GetOwningNode()->IsA(UAnimStateNodeBase::StaticClass());
157 Объявляет — const bool bPinBIsStateNode = PinB->GetOwningNode()->IsA(UAnimStateNodeBase::StaticClass());
160 Если (bPinAIsEntry || bPinBIsEntry)
162   Если (bPinAIsEntry && bPinBIsStateNode)
164     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_A, TEXT(""))
167   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("Entry must connect to a state node"))
170 Объявляет — const bool bPinAIsTransition = PinA->GetOwningNode()->IsA(UAnimStateTransitionNode::StaticClass());
171 Объявляет — const bool bPinBIsTransition = PinB->GetOwningNode()->IsA(UAnimStateTransitionNode::StaticClass());
173 Если (bPinAIsTransition && bPinBIsTransition)
175   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, TEXT("Cannot wire a transition to a transition"))
179 Объявляет — bool bDirectionsOK = false;
181 Если ((PinA->Direction == EGPD_Input) && (PinB->Direction == EGPD_Output))
183   Записывает в bDirectionsOK значение true
185 Иначе
185   Если ((PinB->Direction == EGPD_Input) && (PinA->Direction == EGPD_Output))
187     Записывает в bDirectionsOK значение true
198 Если (bPinAIsTransition)
200   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_A, TEXT(""))
202 Иначе
202   Если (bPinBIsTransition)
204     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_BREAK_OTHERS_B, TEXT(""))
206   Иначе
206     Если (!bPinAIsTransition && !bPinBIsTransition)
208       Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE_WITH_CONVERSION_NODE, TEXT("Create a transition"))
210     Иначе
212       Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, TEXT(""))
```

<a id="sym-998812"></a>

## UAnimationStateMachineSchema::TryCreateConnection

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 216 · function

```
bool UAnimationStateMachineSchema::TryCreateConnection(UEdGraphPin * PinA,UEdGraphPin * PinB) const
```

AST · строки 216–242

```
218 Если (PinB->Direction == PinA->Direction)
220   Если (UAnimStateNodeBase* Node = Cast<UAnimStateNodeBase>(PinB->GetOwningNode()))
222     Если (PinA->Direction == EGPD_Input)
224       Записывает в PinB значение Node->GetOutputPin()
226     Иначе
228       Записывает в PinB значение Node->GetInputPin()
233 Объявляет — const bool bModified = UEdGraphSchema::TryCreateConnection(PinA, PinB);
235 Если (bModified)
237   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(PinA->GetOwningNode());
238   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
241 Возвращает bModified
```

<a id="sym-998813"></a>

## UAnimationStateMachineSchema::CreateAutomaticConversionNodeAndConnections

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 244 · function

```
bool UAnimationStateMachineSchema::CreateAutomaticConversionNodeAndConnections(UEdGraphPin * PinA,UEdGraphPin * PinB) const
```

AST · строки 244–272

```
246 Объявляет — UAnimStateNodeBase* NodeA = Cast<UAnimStateNodeBase>(PinA->GetOwningNode());
247 Объявляет — UAnimStateNodeBase* NodeB = Cast<UAnimStateNodeBase>(PinB->GetOwningNode());
249 Если ((NodeA != NULL) && (NodeB != NULL) && (NodeA->GetInputPin() != NULL) && (NodeA->GetOutputPin() != NULL) && (NodeB->GetInputPin() != NULL) && (NodeB->GetOutputPin() != NULL))
253   Объявляет — FVector2f Location = (FVector2f(NodeA->NodePosX, NodeA->NodePosY) + FVector2f(NodeB->NodePosX, NodeB->NodePosY)) * 0.5f;
254   Объявляет — UAnimStateTransitionNode* TransitionNode = FEdGraphSchemaAction_NewStateNode::SpawnNodeFromTemplate<UAnimStateTransitionNode>(NodeA->GetGraph(), NewObject<UAnimStateTransitionNode>(), Location, false);
256   Если (PinA->Direction == EGPD_Output)
258     Вызывает TransitionNode->CreateConnections(NodeA, NodeB)
260   Иначе
262     Вызывает TransitionNode->CreateConnections(NodeB, NodeA)
265   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(TransitionNode->GetBoundGraph());
266   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
268   Возвращает true
271 Возвращает false
```

<a id="sym-998814"></a>

## UAnimationStateMachineSchema::TryRelinkConnectionTarget

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 274 · function

```
bool UAnimationStateMachineSchema::TryRelinkConnectionTarget(UEdGraphPin * SourcePin,UEdGraphPin * OldTargetPin,UEdGraphPin * NewTargetPin,const TArray<UEdGraphNode * > & InSelectedGraphNodes) const
```

AST · строки 274–344

```
276 Объявляет — const FPinConnectionResponse Response = CanCreateConnection(SourcePin, NewTargetPin);
277 Если (Response.Response == ECanCreateConnectionResponse::CONNECT_RESPONSE_DISALLOW)
279   Возвращает false
282 Объявляет — bool bRelinkHead = SourcePin->Direction == EGPD_Output;
283 Объявляет — UAnimStateNodeBase* OldTargetState = Cast<UAnimStateNodeBase>(OldTargetPin->GetOwningNode());
284 Объявляет — UAnimStateNodeBase* NewTargetState = Cast<UAnimStateNodeBase>(NewTargetPin->GetOwningNode());
285 Если (OldTargetState == nullptr || OldTargetState->GetInputPin() == nullptr || OldTargetState->GetOutputPin() == nullptr || NewTargetState == nullptr || NewTargetState->GetInputPin() == nullptr || NewTargetState->GetOutputPin() == nullptr)
288   Возвращает false
292 Объявляет — UAnimStateEntryNode* EntryState = Cast<UAnimStateEntryNode>(SourcePin->GetOwningNode());
293 Если (EntryState)
296   Вызывает OldTargetPin->Modify()
297   Вызывает OldTargetPin->LinkedTo.Remove(SourcePin)
298   Вызывает SourcePin->Modify()
299   Вызывает SourcePin->LinkedTo.Remove(OldTargetPin)
302   Вызывает TryCreateConnection(SourcePin, NewTargetPin)
304   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(EntryState->GetGraph());
305   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
307   Возвращает true
311 Объявляет — const TArray<UAnimStateTransitionNode*> TransitionNodes = UAnimStateTransitionNode::GetListTransitionNodesToRelink(SourcePin, OldTargetPin, InSelectedGraphNodes);
313 Если (bRelinkHead)
315   Перебор — for (UAnimStateTransitionNode* TransitionNode : TransitionNodes)
317     Вызывает TransitionNode->RelinkHead(NewTargetState)
320 Иначе
322   Перебор — for (UAnimStateTransitionNode* TransitionNode : TransitionNodes)
324     Вызывает TransitionNode->RelinkTail(NewTargetState)
329 Ветка препроцессора — #if WITH_EDITOR
330   Если (!TransitionNodes.IsEmpty())
333     Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(TransitionNodes[0]->GetBoundGraph());
334     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
337     Вызывает SourcePin->GetOwningNode()->PinConnectionListChanged(SourcePin)
338     Вызывает OldTargetPin->GetOwningNode()->PinConnectionListChanged(OldTargetPin)
339     Вызывает NewTargetPin->GetOwningNode()->PinConnectionListChanged(NewTargetPin)
343 Возвращает true
```

<a id="sym-998815"></a>

## UAnimationStateMachineSchema::IsConnectionRelinkingAllowed

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 346 · function

```
bool UAnimationStateMachineSchema::IsConnectionRelinkingAllowed(UEdGraphPin * InPin) const
```

AST · строки 346–360

```
348 Если (InPin && InPin->GetOwningNode())
350   Объявляет — UAnimStateNodeBase* StateNode = Cast<UAnimStateNodeBase>(InPin->GetOwningNode());
351   Объявляет — UAnimStateTransitionNode* TransitionNode = Cast<UAnimStateTransitionNode>(InPin->GetOwningNode());
352   Объявляет — UAnimStateEntryNode* EntryNode = Cast<UAnimStateEntryNode>(InPin->GetOwningNode());
353   Если (StateNode || TransitionNode || EntryNode)
355     Возвращает true
359 Возвращает false
```

<a id="sym-998816"></a>

## UAnimationStateMachineSchema::CanRelinkConnectionToPin

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 362 · function

```
const FPinConnectionResponse UAnimationStateMachineSchema::CanRelinkConnectionToPin(const UEdGraphPin * OldSourcePin,const UEdGraphPin * TargetPinCandidate) const
```

AST · строки 362–371

```
364 Объявляет — FPinConnectionResponse Response = CanCreateConnection(OldSourcePin, TargetPinCandidate);
365 Если (Response.Response != CONNECT_RESPONSE_DISALLOW)
367   Записывает в Response.Message значение FText::FromString("Relink transition")
370 Возвращает Response
```

<a id="sym-998817"></a>

## UAnimationStateMachineSchema::GetGraphContextActions

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 373 · function

```
void UAnimationStateMachineSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

AST · строки 373–424

```
377 Объявляет — TSharedPtr<FEdGraphSchemaAction_NewStateNode> Action = AddNewStateNodeAction(ContextMenuBuilder, FText::GetEmpty(), LOCTEXT("AddState", "Add State"), LOCTEXT("AddStateTooltip", "A new state"));
378 Записывает в Action->NodeTemplate значение NewObject<UAnimStateNode>(ContextMenuBuilder.OwnerOfTemporaries)
383 Объявляет — TSharedPtr<FEdGraphSchemaAction_NewStateNode> Action = AddNewStateNodeAction(ContextMenuBuilder, FText::GetEmpty(), LOCTEXT("AddStateAlias", "Add State Alias"), LOCTEXT("AddStateAliasTooltip", "A new state alias"));
384 Записывает в Action->NodeTemplate значение NewObject<UAnimStateAliasNode>(ContextMenuBuilder.OwnerOfTemporaries)
389 Объявляет — TSharedPtr<FEdGraphSchemaAction_NewStateNode> Action = AddNewStateNodeAction(ContextMenuBuilder, FText::GetEmpty(), LOCTEXT("AddConduit", "Add Conduit"), LOCTEXT("AddConduitTooltip", "A new conduit state"));
390 Записывает в Action->NodeTemplate значение NewObject<UAnimStateConduitNode>(ContextMenuBuilder.OwnerOfTemporaries)
395 Объявляет — bool bHasEntry = false;
396 Цикл — for (auto NodeIt = ContextMenuBuilder.CurrentGraph->Nodes.CreateConstIterator(); NodeIt; ++NodeIt)
398   Объявляет — UEdGraphNode* Node = *NodeIt;
399   Если (const UAnimStateEntryNode* StateNode = Cast<UAnimStateEntryNode>(Node))
401     Записывает в bHasEntry значение true
402     Выходит из ближайшего цикла или switch — break;
406 Если (!bHasEntry)
408   Объявляет — TSharedPtr<FEdGraphSchemaAction_NewStateNode> Action = AddNewStateNodeAction(ContextMenuBuilder, FText::GetEmpty(), LOCTEXT("AddEntryPoint", "Add Entry Point"), LOCTEXT("AddEntryPointTooltip", "Define State Machine's Entry Point"));
409   Записывает в Action->NodeTemplate значение NewObject<UAnimStateEntryNode>(ContextMenuBuilder.OwnerOfTemporaries)
414 Если (!ContextMenuBuilder.FromPin)
416   Объявляет — UBlueprint* OwnerBlueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(ContextMenuBuilder.CurrentGraph);
417   Объявляет — const bool bIsManyNodesSelected = (FKismetEditorUtilities::GetNumberOfSelectedNodes(OwnerBlueprint) > 0);
418   Объявляет — const FText MenuDescription = bIsManyNodesSelected ? LOCTEXT("CreateCommentSelection", "Create Comment from Selection") : LOCTEXT("AddComment", "Add Comment");
419   Объявляет — const FText ToolTip = LOCTEXT("CreateCommentSelectionTooltip", "Create a resizeable comment box around selected nodes.");
421   Объявляет — TSharedPtr<FEdGraphSchemaAction_NewStateComment> NewComment( new FEdGraphSchemaAction_NewStateComment(FText::GetEmpty(), MenuDescription, ToolTip, 0) );
422   Вызывает ContextMenuBuilder.AddAction( NewComment )
```

<a id="sym-998818"></a>

## UAnimationStateMachineSchema::GetGraphType

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 426 · function

```
EGraphType UAnimationStateMachineSchema::GetGraphType(const UEdGraph * TestEdGraph) const
```

AST · строки 426–429

```
428 Возвращает GT_StateMachine
```

<a id="sym-998819"></a>

## UAnimationStateMachineSchema::GetContextMenuActions

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 431 · function

```
void UAnimationStateMachineSchema::GetContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 431–458

```
433 Вызывает check(Context && Context->Graph)
434 Объявляет — UBlueprint* OwnerBlueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(Context->Graph);
436 Если (Context->Node)
439   Объявляет — FToolMenuSection& Section = Menu->AddSection("AnimationStateMachineNodeActions", LOCTEXT("NodeActionsMenuHeader", "Node Actions"));
440   Если (!Context->bIsDebugging)
443     Вызывает Section.AddMenuEntry(FGenericCommands::Get().Delete)
444     Вызывает Section.AddMenuEntry(FGenericCommands::Get().Cut)
445     Вызывает Section.AddMenuEntry(FGenericCommands::Get().Copy)
446     Вызывает Section.AddMenuEntry(FGenericCommands::Get().Duplicate)
447     Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().ReconstructNodes)
448     Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().BreakNodeLinks)
449     Если (Context->Node->bCanRenameNode)
451       Вызывает Section.AddMenuEntry(FGenericCommands::Get().Rename)
457 Вызывает Super::GetContextMenuActions(Menu, Context)
```

<a id="sym-998820"></a>

## UAnimationStateMachineSchema::GetPinTypeColor

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 460 · function

```
FLinearColor UAnimationStateMachineSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 460–468

```
462 Если (PinType.PinCategory == TEXT("Transition"))
464   Возвращает FLinearColor::White
467 Возвращает GetDefault<UEdGraphSchema_K2>()->GetPinTypeColor(PinType)
```

<a id="sym-998821"></a>

## UAnimationStateMachineSchema::GetGraphDisplayInformation

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 470 · function

```
void UAnimationStateMachineSchema::GetGraphDisplayInformation(const UEdGraph & Graph,FGraphDisplayInfo & DisplayInfo) const
```

AST · строки 470–475

```
472 Записывает в DisplayInfo.PlainName значение FText::FromString( Graph.GetName() )
473 Записывает в DisplayInfo.DisplayName значение DisplayInfo.PlainName
474 Записывает в DisplayInfo.Tooltip значение LOCTEXT("GraphTooltip_StateMachineSchema", "Graph used to transition between different states each with separate animation graphs")
```

<a id="sym-998822"></a>

## UAnimationStateMachineSchema::DroppedAssetsOnGraph

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 477 · function

```
void UAnimationStateMachineSchema::DroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

AST · строки 477–496

```
479 Объявляет — UAnimationAsset* Asset = FAssetData::GetFirstAsset<UAnimationAsset>(Assets);
480 Если (Asset != nullptr && GetNodeClassForAsset(Asset->GetClass()))
482   Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(Graph);
483   Если (!AssetReferenceFilter.IsValid() || AssetReferenceFilter->PassesFilter(FAssetData(Asset)))
486     Объявляет — UAnimStateNode* NewStateNode = FEdGraphSchemaAction_NewStateNode::SpawnNodeFromTemplate<UAnimStateNode>(Graph, NewObject<UAnimStateNode>(), GraphPosition);
489     Вызывает FEdGraphUtilities::RenameGraphToNameOrCloseToName(NewStateNode->BoundGraph, Asset->GetName())
492     Объявляет — FVector2f NewGraphPosition = FVector2f(-300.0f, 0.0f);
493     Вызывает UAnimationGraphSchema::SpawnNodeFromAsset(Asset, NewGraphPosition, NewStateNode->BoundGraph, NewStateNode->GetPoseSinkPinInsideState())
```

<a id="sym-998823"></a>

## UAnimationStateMachineSchema::DroppedAssetsOnNode

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 498 · function

```
void UAnimationStateMachineSchema::DroppedAssetsOnNode(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraphNode * Node) const
```

AST · строки 498–532

```
500 Объявляет — UAnimationAsset* Asset = FAssetData::GetFirstAsset<UAnimationAsset>(Assets);
501 Объявляет — UAnimStateNode* StateNodeUnderCursor = Cast<UAnimStateNode>(Node);
502 Если (Asset != nullptr && StateNodeUnderCursor != nullptr)
504   Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(StateNodeUnderCursor->GetGraph());
505   Если (!AssetReferenceFilter.IsValid() || AssetReferenceFilter->PassesFilter(FAssetData(Asset)))
508     Если (UEdGraphPin* PosePin = StateNodeUnderCursor->GetPoseSinkPinInsideState())
510       Если (PosePin->LinkedTo.Num() > 0)
523       Иначе
526         Объявляет — const FVector2f NewGraphPosition(-300.0f, 0.0f);
527         Вызывает UAnimationGraphSchema::SpawnNodeFromAsset(Asset, NewGraphPosition, StateNodeUnderCursor->BoundGraph, PosePin)
```

<a id="sym-998824"></a>

## UAnimationStateMachineSchema::GetAssetsGraphHoverMessage

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 534 · function

```
void UAnimationStateMachineSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

AST · строки 534–564

```
536 Объявляет — UAnimationAsset* Asset = FAssetData::GetFirstAsset<UAnimationAsset>(Assets);
537 Если ((Asset == nullptr) || (HoverGraph == nullptr))
539   Вызывает OutTooltipText.Reset()
540   Записывает в OutOkIcon значение false
541   Завершает вызов без значения
544 Если (GetNodeClassForAsset(Asset->GetClass()) != nullptr)
546   Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(HoverGraph);
547   Объявляет — FText FailureReason;
548   Если (AssetReferenceFilter.IsValid() && !AssetReferenceFilter->PassesFilter(FAssetData(Asset), &FailureReason))
550     Записывает в OutOkIcon значение false
551     Записывает в OutTooltipText значение FailureReason.ToString()
553   Иначе
555     Записывает в OutOkIcon значение true
556     Вызывает OutTooltipText.Reset()
559 Иначе
561   Вызывает OutTooltipText.Reset()
562   Записывает в OutOkIcon значение false
```

<a id="sym-998825"></a>

## UAnimationStateMachineSchema::GetAssetsNodeHoverMessage

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 566 · function

```
void UAnimationStateMachineSchema::GetAssetsNodeHoverMessage(const TArray<FAssetData> & Assets,const UEdGraphNode * HoverNode,FString & OutTooltipText,bool & OutOkIcon) const
```

AST · строки 566–597

```
568 Объявляет — UAnimationAsset* Asset = FAssetData::GetFirstAsset<UAnimationAsset>(Assets);
569 Если ((Asset == nullptr) || (HoverNode == nullptr))
571   Вызывает OutTooltipText.Reset()
572   Записывает в OutOkIcon значение false
573   Завершает вызов без значения
576 Объявляет — const UAnimStateNode* StateNodeUnderCursor = Cast<const UAnimStateNode>(HoverNode);
577 Если (StateNodeUnderCursor != nullptr)
579   Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(HoverNode->GetGraph());
580   Объявляет — FText FailureReason;
581   Если (AssetReferenceFilter.IsValid() && !AssetReferenceFilter->PassesFilter(FAssetData(Asset), &FailureReason))
583     Записывает в OutOkIcon значение false
584     Записывает в OutTooltipText значение FailureReason.ToString()
586   Иначе
588     Записывает в OutOkIcon значение true
589     Записывает в OutTooltipText значение FText::FormatOrdered(LOCTEXT("DragDropAssetMessage", "Change node to play {0}"), FText::FromName(Asset->GetFName())).ToString()
592 Иначе
594   Вызывает OutTooltipText.Reset()
595   Записывает в OutOkIcon значение false
```

<a id="sym-998826"></a>

## UAnimationStateMachineSchema::BreakNodeLinks

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 599 · function

```
void UAnimationStateMachineSchema::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

AST · строки 599–606

```
601 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "GraphEd_BreakNodeLinks", "Break Node Links"));
603 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(&TargetNode);
604 Вызывает Super::BreakNodeLinks(TargetNode)
605 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-998827"></a>

## UAnimationStateMachineSchema::BreakPinLinks

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 608 · function

```
void UAnimationStateMachineSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotification) const
```

AST · строки 608–615

```
610 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "GraphEd_BreakPinLinks", "Break Pin Links"));
612 Объявляет — UBlueprint* const Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(TargetPin.GetOwningNode());
613 Вызывает Super::BreakPinLinks(TargetPin, bSendsNodeNotification)
614 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-998828"></a>

## UAnimationStateMachineSchema::BreakSinglePinLink

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 617 · function

```
void UAnimationStateMachineSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

AST · строки 617–623

```
619 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "GraphEd_BreakSinglePinLink", "Break Pin Link"));
620 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForNodeChecked(TargetPin->GetOwningNode());
621 Вызывает Super::BreakSinglePinLink(SourcePin, TargetPin)
622 Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-998829"></a>

## UAnimationStateMachineSchema::MakeAssetReferenceFilter

Source/Editor/AnimGraph/Private/AnimationStateMachineSchema.cpp, строка 625 · function

```
TSharedPtr<IAssetReferenceFilter> UAnimationStateMachineSchema::MakeAssetReferenceFilter(const UEdGraph * Graph)
```

AST · строки 625–638

```
627 Если (const UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(Graph))
629   Если (GEditor)
631     Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
632     Вызывает AssetReferenceFilterContext.AddReferencingAsset(Blueprint)
633     Возвращает GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext)
637 Возвращает {}
```

<a id="sym-998830"></a>

## UAnimationTransitionGraph::UAnimationTransitionGraph

Source/Editor/AnimGraph/Private/AnimationTransitionGraph.cpp, строка 12 · function

```
UAnimationTransitionGraph::UAnimationTransitionGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-998831"></a>

## UAnimationTransitionGraph::GetResultNode

Source/Editor/AnimGraph/Private/AnimationTransitionGraph.cpp, строка 17 · function

```
UAnimGraphNode_TransitionResult * UAnimationTransitionGraph::GetResultNode()
```

AST · строки 17–20

```
19 Возвращает MyResultNode
```

<a id="sym-998832"></a>

## UAnimationTransitionSchema::UAnimationTransitionSchema

Source/Editor/AnimGraph/Private/AnimationTransitionSchema.cpp, строка 22 · function

```
UAnimationTransitionSchema::UAnimationTransitionSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–26

```
23 Инициализирует — : Super(ObjectInitializer)
24 Пустое тело функции.
```

<a id="sym-998833"></a>

## UAnimationTransitionSchema::CreateDefaultNodesForGraph

Source/Editor/AnimGraph/Private/AnimationTransitionSchema.cpp, строка 28 · function

```
void UAnimationTransitionSchema::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

AST · строки 28–38

```
31 Объявляет — FGraphNodeCreator<UAnimGraphNode_TransitionResult> NodeCreator(Graph);
32 Объявляет — UAnimGraphNode_TransitionResult* ResultSinkNode = NodeCreator.CreateNode();
33 Вызывает NodeCreator.Finalize()
34 Вызывает SetNodeMetaData(ResultSinkNode, FNodeMetadata::DefaultGraphNode)
36 Объявляет — UAnimationTransitionGraph* TypedGraph = CastChecked<UAnimationTransitionGraph>(&Graph);
37 Записывает в TypedGraph->MyResultNode значение ResultSinkNode
```

<a id="sym-998834"></a>

## UAnimationTransitionSchema::GetGraphDisplayInformation

Source/Editor/AnimGraph/Private/AnimationTransitionSchema.cpp, строка 40 · function

```
void UAnimationTransitionSchema::GetGraphDisplayInformation(const UEdGraph & Graph,FGraphDisplayInfo & DisplayInfo) const
```

AST · строки 40–69

```
42 Записывает в DisplayInfo.PlainName значение FText::FromString( Graph.GetName() )
44 Объявляет — const UAnimStateTransitionNode* TransNode = Cast<const UAnimStateTransitionNode>(Graph.GetOuter());
48 Если (TransNode == NULL && IsValid(&Graph))
51   Если (UAnimBlueprint* Blueprint = Cast<UAnimBlueprint>(FBlueprintEditorUtils::FindBlueprintForGraph(&Graph)))
53     Если (UAnimBlueprintGeneratedClass* AnimBlueprintClass = Blueprint->GetAnimBlueprintSkeletonClass())
55       Записывает в TransNode значение GetTransitionNodeFromGraph(AnimBlueprintClass->GetAnimBlueprintDebugData(), &Graph)
60 Если (TransNode)
62   Объявляет — FFormatNamedArguments Args;
63   Вызывает Args.Add(TEXT("NodeTitle"), TransNode->GetNodeTitle(ENodeTitleType::FullTitle))
64   Записывает в DisplayInfo.PlainName значение FText::Format( LOCTEXT( "TransitionRuleGraphTitle", "{NodeTitle} (rule)"), Args )
65   Записывает в DisplayInfo.Tooltip значение LOCTEXT("GraphTooltip_TransitionSchema", "Transitions contain rules that define when to move between states")
68 Записывает в DisplayInfo.DisplayName значение DisplayInfo.PlainName
```

<a id="sym-998835"></a>

## UAnimationTransitionSchema::GetTransitionNodeFromGraph

Source/Editor/AnimGraph/Private/AnimationTransitionSchema.cpp, строка 71 · function

```
UAnimStateTransitionNode * UAnimationTransitionSchema::GetTransitionNodeFromGraph(const FAnimBlueprintDebugData & DebugData,const UEdGraph * Graph)
```

AST · строки 71–84

```
73 Если (const TWeakObjectPtr<UAnimStateTransitionNode>* TransNodePtr = DebugData.TransitionGraphToNodeMap.Find(Graph))
75   Возвращает TransNodePtr->Get()
78 Если (const TWeakObjectPtr<UAnimStateTransitionNode>* TransNodePtr = DebugData.TransitionBlendGraphToNodeMap.Find(Graph))
80   Возвращает TransNodePtr->Get()
83 Возвращает NULL
```

<a id="sym-998836"></a>

## UAnimationTransitionSchema::GetStateNodeFromGraph

Source/Editor/AnimGraph/Private/AnimationTransitionSchema.cpp, строка 86 · function

```
UAnimStateNode * UAnimationTransitionSchema::GetStateNodeFromGraph(const FAnimBlueprintDebugData & DebugData,const UEdGraph * Graph)
```

AST · строки 86–94

```
88 Если (const TWeakObjectPtr<UAnimStateNode>* StateNodePtr = DebugData.StateGraphToNodeMap.Find(Graph))
90   Возвращает StateNodePtr->Get()
93 Возвращает NULL
```

<a id="sym-998837"></a>

## UAnimationTransitionSchema::HandleGraphBeingDeleted

Source/Editor/AnimGraph/Private/AnimationTransitionSchema.cpp, строка 96 · function

```
void UAnimationTransitionSchema::HandleGraphBeingDeleted(UEdGraph & GraphBeingRemoved) const
```

AST · строки 96–128

```
98 Вызывает Super::HandleGraphBeingDeleted(GraphBeingRemoved)
100 Если (UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(&GraphBeingRemoved))
103   Объявляет — TArray<UAnimStateNodeBase*> StateNodes;
104   Вызывает FBlueprintEditorUtils::GetAllNodesOfClassEx<UAnimStateTransitionNode>(Blueprint, StateNodes)
106   Объявляет — TSet<UAnimStateNodeBase*> NodesToDelete;
107   Цикл — for(int32 i = 0; i < StateNodes.Num(); ++i)
109     Объявляет — UAnimStateNodeBase* StateNode = StateNodes[i];
110     Если (StateNode->GetBoundGraph() == &GraphBeingRemoved)
112       Вызывает NodesToDelete.Add(StateNode)
117   Вызывает ensure(NodesToDelete.Num() <= 1)
118   Цикл — for(TSet<UAnimStateNodeBase*>::TIterator It(NodesToDelete); It; ++It)
120     Объявляет — UAnimStateNodeBase* NodeToDelete = *It;
122     Вызывает FBlueprintEditorUtils::RemoveNode(Blueprint, NodeToDelete, true)
125     Вызывает NodeToDelete->ClearBoundGraph()
```

<a id="sym-998838"></a>

## UBlendSpaceGraph::PostLoad

Source/Editor/AnimGraph/Private/BlendSpaceGraph.cpp, строка 10 · function

```
void UBlendSpaceGraph::PostLoad()
```

AST · строки 10–19

```
12 Вызывает Super::PostLoad()
15 Если (Schema && Schema != UEdGraphSchema::StaticClass())
17   Записывает в Schema значение UEdGraphSchema::StaticClass()
```

<a id="sym-998839"></a>

## FCustomPropertyOptionalPinManager::FCustomPropertyOptionalPinManager

Source/Editor/AnimGraph/Private/CustomPropertyOptionalPinManager.cpp, строка 15 · function

```
FCustomPropertyOptionalPinManager::FCustomPropertyOptionalPinManager(UAnimGraphNode_CustomProperty * InCustomPropertyNode,TArray<UEdGraphPin * > * InOldPins)
```

AST · строки 15–19

```
16 Инициализирует — : CustomPropertyNode(InCustomPropertyNode) , OldPins(InOldPins)
18 Пустое тело функции.
```

<a id="sym-998840"></a>

## FCustomPropertyOptionalPinManager::GetRecordDefaults

Source/Editor/AnimGraph/Private/CustomPropertyOptionalPinManager.cpp, строка 21 · function

```
void FCustomPropertyOptionalPinManager::GetRecordDefaults(FProperty * TestProperty,FOptionalPinFromProperty & Record) const
```

AST · строки 21–26

```
23 Записывает в Record.bCanToggleVisibility значение true
24 Записывает в Record.bShowPin значение !TestProperty->HasAnyPropertyFlags(CPF_DisableEditOnInstance)
25 Записывает в Record.bPropertyIsCustomized значение false
```

<a id="sym-998841"></a>

## FCustomPropertyOptionalPinManager::CustomizePinData

Source/Editor/AnimGraph/Private/CustomPropertyOptionalPinManager.cpp, строка 28 · function

```
void FCustomPropertyOptionalPinManager::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex,FProperty * Property) const
```

AST · строки 28–32

```
30 Объявляет — const UAnimationGraphSchema* Schema = GetDefault<UAnimationGraphSchema>();
31 Вызывает Schema->SetPinAutogeneratedDefaultValueBasedOnType(Pin)
```

<a id="sym-998842"></a>

## FCustomPropertyOptionalPinManager::CanTreatPropertyAsOptional

Source/Editor/AnimGraph/Private/CustomPropertyOptionalPinManager.cpp, строка 34 · function

```
bool FCustomPropertyOptionalPinManager::CanTreatPropertyAsOptional(FProperty * TestProperty) const
```

AST · строки 34–42

```
36 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
38 Объявляет — FEdGraphPinType PinType;
39 Возвращает (TestProperty->HasAllPropertyFlags(CPF_Edit | CPF_BlueprintVisible) && K2Schema->ConvertPropertyToPinType(TestProperty, PinType) && !TestProperty->HasMetaData(FBlueprintMetadata::MD_Private))
```

<a id="sym-998843"></a>

## FCustomPropertyOptionalPinManager::CreateCustomPins

Source/Editor/AnimGraph/Private/CustomPropertyOptionalPinManager.cpp, строка 44 · function

```
void FCustomPropertyOptionalPinManager::CreateCustomPins(UStruct * TargetClass)
```

AST · строки 44–48

```
46 Вызывает RebuildPropertyList(CustomPropertyNode->CustomPinProperties, TargetClass)
47 Вызывает CreateVisiblePins(CustomPropertyNode->CustomPinProperties, TargetClass, EGPD_Input, CustomPropertyNode, nullptr, nullptr)
```

<a id="sym-998844"></a>

## FCustomPropertyOptionalPinManager::FCustomPropertyOptionalPinManager

Source/Editor/AnimGraph/Private/CustomPropertyOptionalPinManager.h, строка 22 · prototype

```
FCustomPropertyOptionalPinManager::FCustomPropertyOptionalPinManager(UAnimGraphNode_CustomProperty * InCustomPropertyNode,TArray<UEdGraphPin * > * InOldPins)
```

[Разбор связанной реализации](symbols-0999.md#sym-998839)

<a id="sym-998845"></a>

## FCustomPropertyOptionalPinManager::GetRecordDefaults

Source/Editor/AnimGraph/Private/CustomPropertyOptionalPinManager.h, строка 25 · prototype

```
void FCustomPropertyOptionalPinManager::GetRecordDefaults(FProperty * TestProperty,FOptionalPinFromProperty & Record) const
```

[Разбор связанной реализации](symbols-0999.md#sym-998840)

Комментарий исходника

```
FOptionalPinManager interface
```

<a id="sym-998846"></a>

## FCustomPropertyOptionalPinManager::CanTreatPropertyAsOptional

Source/Editor/AnimGraph/Private/CustomPropertyOptionalPinManager.h, строка 26 · prototype

```
bool FCustomPropertyOptionalPinManager::CanTreatPropertyAsOptional(FProperty * TestProperty) const
```

[Разбор связанной реализации](symbols-0999.md#sym-998842)

<a id="sym-998847"></a>

## FCustomPropertyOptionalPinManager::CustomizePinData

Source/Editor/AnimGraph/Private/CustomPropertyOptionalPinManager.h, строка 27 · prototype

```
void FCustomPropertyOptionalPinManager::CustomizePinData(UEdGraphPin * Pin,FName SourcePropertyName,int32 ArrayIndex,FProperty * Property) const
```

[Разбор связанной реализации](symbols-0999.md#sym-998841)

<a id="sym-998848"></a>

## FCustomPropertyOptionalPinManager::CreateCustomPins

Source/Editor/AnimGraph/Private/CustomPropertyOptionalPinManager.h, строка 29 · prototype

```
void FCustomPropertyOptionalPinManager::CreateCustomPins(UStruct * TargetClass)
```

[Разбор связанной реализации](symbols-0999.md#sym-998843)

<a id="sym-998849"></a>

## HAnimDynamicsEditModeHitProxy::DECLARE_HIT_PROXY

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 45 · prototype

```
HAnimDynamicsEditModeHitProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-998850"></a>

## HAnimDynamicsEditModeHitProxy::HAnimDynamicsEditModeHitProxy

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 49 · function

```
HAnimDynamicsEditModeHitProxy::HAnimDynamicsEditModeHitProxy(const uint32 InEditorNodeUniqueId,const FAnimDynamicsViewportObjectType InType,const uint32 InIndex)
```

AST · строки 49–49

```
49 Инициализирует — : HHitProxy(HPP_World), ViewportObjectRef(InEditorNodeUniqueId, InType, InIndex)
49 Пустое тело функции.
```

<a id="sym-998851"></a>

## HAnimDynamicsEditModeHitProxy::HAnimDynamicsEditModeHitProxy

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 50 · function

```
HAnimDynamicsEditModeHitProxy::HAnimDynamicsEditModeHitProxy(const FAnimDynamicsViewportObjectReference & InGeometricObjectRef)
```

AST · строки 50–50

```
50 Инициализирует — : HHitProxy(HPP_World), ViewportObjectRef(InGeometricObjectRef)
50 Пустое тело функции.
```

<a id="sym-998852"></a>

## IMPLEMENT_HIT_PROXY

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 53 · prototype

```
IMPLEMENT_HIT_PROXY(HAnimDynamicsEditModeHitProxy,HHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-998853"></a>

## FAnimDynamicsViewportObjectReference::FAnimDynamicsViewportObjectReference

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 56 · function

```
FAnimDynamicsViewportObjectReference::FAnimDynamicsViewportObjectReference(const uint32 InEditorNodeUniqueId,const FAnimDynamicsViewportObjectType InType,const uint32 InIndex)
```

AST · строки 56–60

```
57 Инициализирует — : EditorNodeUniqueId(InEditorNodeUniqueId) , Type(InType) , Index(InIndex)
60 Пустое тело функции.
```

<a id="sym-998854"></a>

## operator ==

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 62 · function

```
const bool operator ==(const FAnimDynamicsViewportObjectReference & Lhs,const FAnimDynamicsViewportObjectReference & Rhs)
```

AST · строки 62–68

```
64 Возвращает (Lhs.EditorNodeUniqueId == Rhs.EditorNodeUniqueId) && (Lhs.Type == Rhs.Type) && (Lhs.Index == Rhs.Index)
```

<a id="sym-998855"></a>

## DrawAngularLimits

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 71 · function

```
void DrawAngularLimits(FPrimitiveDrawInterface * PDI,FTransform JointTransform,const FAnimPhysConstraintSetup & ConstraintSetup)
```

AST · строки 71–102

```
73 Объявляет — FVector XAxis = JointTransform.GetUnitAxis(EAxis::X);
74 Объявляет — FVector YAxis = JointTransform.GetUnitAxis(EAxis::Y);
75 Объявляет — FVector ZAxis = JointTransform.GetUnitAxis(EAxis::Z);
77 Объявляет — const FVector& MinAngles = ConstraintSetup.AngularLimitsMin;
78 Объявляет — const FVector& MaxAngles = ConstraintSetup.AngularLimitsMax;
79 Объявляет — FVector AngleRange = MaxAngles - MinAngles;
80 Объявляет — FVector Middle = MinAngles + AngleRange * 0.5f;
82 Если (AngleRange.X > 0.0f && AngleRange.X < 180.0f)
84   Объявляет — FTransform XAxisConeTM(YAxis, XAxis ^ YAxis, XAxis, JointTransform.GetTranslation());
85   Вызывает XAxisConeTM.SetRotation(FQuat(XAxis, FMath::DegreesToRadians(-Middle.X)) * XAxisConeTM.GetRotation())
86   Вызывает DrawCone(PDI, FScaleMatrix(30.0f) * XAxisConeTM.ToMatrixWithScale(), FMath::DegreesToRadians(static_cast<float>(AngleRange.X) / 2.0f), 0.0f, 24, false, FLinearColor::White, GEngine->ConstraintLimitMaterialX->GetRenderProxy(), SDPG_World)
89 Если (AngleRange.Y > 0.0f && AngleRange.Y < 180.0f)
91   Объявляет — FTransform YAxisConeTM(ZAxis, YAxis ^ ZAxis, YAxis, JointTransform.GetTranslation());
92   Вызывает YAxisConeTM.SetRotation(FQuat(YAxis, FMath::DegreesToRadians(Middle.Y)) * YAxisConeTM.GetRotation())
93   Вызывает DrawCone(PDI, FScaleMatrix(30.0f) * YAxisConeTM.ToMatrixWithScale(), FMath::DegreesToRadians(static_cast<float>(AngleRange.Y) / 2.0f), 0.0f, 24, false, FLinearColor::White, GEngine->ConstraintLimitMaterialY->GetRenderProxy(), SDPG_World)
96 Если (AngleRange.Z > 0.0f && AngleRange.Z < 180.0f)
98   Объявляет — FTransform ZAxisConeTM(XAxis, ZAxis ^ XAxis, ZAxis, JointTransform.GetTranslation());
99   Вызывает ZAxisConeTM.SetRotation(FQuat(ZAxis, FMath::DegreesToRadians(Middle.Z)) * ZAxisConeTM.GetRotation())
100   Вызывает DrawCone(PDI, FScaleMatrix(30.0f) * ZAxisConeTM.ToMatrixWithScale(), FMath::DegreesToRadians(static_cast<float>(AngleRange.Z) / 2.0f), 0.0f, 24, false, FLinearColor::White, GEngine->ConstraintLimitMaterialZ->GetRenderProxy(), SDPG_World)
```

<a id="sym-998856"></a>

## DrawLinearLimits

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 104 · function

```
void DrawLinearLimits(FPrimitiveDrawInterface * PDI,FTransform ShapeTransform,const FAnimPhysConstraintSetup & ConstraintSetup)
```

AST · строки 104–116

```
107 Объявляет — FVector LinearLimitHalfExtents(ConstraintSetup.LinearAxesMax - ConstraintSetup.LinearAxesMin);
109 Обновляет LinearLimitHalfExtents операцией += с FVector(0.1f)
110 Обновляет LinearLimitHalfExtents операцией /= с 2.0f
111 Объявляет — FVector LinearLimitsCenter = ConstraintSetup.LinearAxesMin + LinearLimitHalfExtents;
112 Объявляет — FTransform LinearLimitsTransform = ShapeTransform;
113 Вызывает LinearLimitsTransform.SetTranslation(LinearLimitsTransform.GetTranslation() + LinearLimitsTransform.TransformVector(LinearLimitsCenter))
115 Вызывает DrawBox(PDI, LinearLimitsTransform.ToMatrixWithScale(), LinearLimitHalfExtents, GEngine->ConstraintLimitMaterialPrismatic->GetRenderProxy(), SDPG_Foreground)
```

<a id="sym-998857"></a>

## DrawShape

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 118 · function

```
void DrawShape(FPrimitiveDrawInterface * const PDI,const TShape & Shape,const FTransform & Transform,const FLinearColor & Color,const float LineWidth)
```

AST · строки 118–132

```
120 Перебор — for (const FIntVector& Triangle : Shape.Triangles)
122   Цикл — for (int32 Idx = 0; Idx < 3; ++Idx)
124     Объявляет — int32 Next = (Idx + 1) % 3;
126     Объявляет — FVector FirstVertPosition = Transform.TransformPosition(Shape.Vertices[Triangle[Idx]]);
127     Объявляет — FVector SecondVertPosition = Transform.TransformPosition(Shape.Vertices[Triangle[Next]]);
129     Вызывает PDI->DrawLine(FirstVertPosition, SecondVertPosition, Color, SDPG_Foreground, LineWidth)
```

<a id="sym-998858"></a>

## DrawBasis

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 134 · function

```
void DrawBasis(FPrimitiveDrawInterface * const PDI,const FTransform & Transform)
```

AST · строки 134–140

```
136 Объявляет — const FVector Origin = Transform.GetTranslation();
137 Вызывает PDI->DrawLine(Origin, Origin + Transform.TransformVector(FVector::XAxisVector) * AnimDynamicsNodeConstants::TransformBasisScale, FLinearColor::Red, SDPG_Foreground, AnimDynamicsNodeConstants::TransformLineWidth)
138 Вызывает PDI->DrawLine(Origin, Origin + Transform.TransformVector(FVector::YAxisVector) * AnimDynamicsNodeConstants::TransformBasisScale, FLinearColor::Green, SDPG_Foreground, AnimDynamicsNodeConstants::TransformLineWidth)
139 Вызывает PDI->DrawLine(Origin, Origin + Transform.TransformVector(FVector::ZAxisVector) * AnimDynamicsNodeConstants::TransformBasisScale, FLinearColor::Blue, SDPG_Foreground, AnimDynamicsNodeConstants::TransformLineWidth)
```

<a id="sym-998859"></a>

## FAnimDynamicsEditMode::FAnimDynamicsEditMode

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 144 · function

```
FAnimDynamicsEditMode::FAnimDynamicsEditMode()
```

AST · строки 144–147

```
145 Инициализирует — : CurWidgetMode(UE::Widget::WM_Translate) , bIsInteractingWithWidget(false)
147 Пустое тело функции.
```

<a id="sym-998860"></a>

## FAnimDynamicsEditMode::ExitMode

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 149 · function

```
void FAnimDynamicsEditMode::ExitMode()
```

AST · строки 149–165

```
151 Вызывает SelectedViewportObjects.Empty()
153 Перебор — for (const EditorRuntimeNodePair& CurrentNodePair : SelectedAnimNodes)
155   Если (const UAnimGraphNode_AnimDynamics* const EditorAnimDynamicsNode = CastChecked<UAnimGraphNode_AnimDynamics>(CurrentNodePair.EditorAnimNode))
157     Если (FAnimNode_AnimDynamics* const ActivePreviewNode = EditorAnimDynamicsNode->GetPreviewDynamicsNode())
159       Записывает в ActivePreviewNode->bDoPhysicsUpdateInEditor значение true
164 Вызывает FAnimNodeEditMode::ExitMode()
```

<a id="sym-998861"></a>

## FAnimDynamicsEditMode::Render

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 167 · function

```
void FAnimDynamicsEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 167–384

```
169 Объявляет — USkeletalMeshComponent* const PreviewSkelMeshComp = GetAnimPreviewScene().GetPreviewMeshComponent();
171 Вызывает check(View)
172 Вызывает check(Viewport)
173 Вызывает check(PDI)
174 Вызывает check(PreviewSkelMeshComp)
176 Перебор — for (const EditorRuntimeNodePair& CurrentNodePair : SelectedAnimNodes)
178   Объявляет — const UAnimGraphNode_AnimDynamics* const EditorAnimDynamicsNode = CastChecked<UAnimGraphNode_AnimDynamics>(CurrentNodePair.EditorAnimNode);
180   Если (EditorAnimDynamicsNode)
182     Объявляет — const FAnimNode_AnimDynamics* const ActivePreviewNode = EditorAnimDynamicsNode->GetPreviewDynamicsNode();
184     Если (!ActivePreviewNode)
186       Завершает вызов без значения
189     Если (EditorAnimDynamicsNode->IsPreviewLiveActive())
191       Цикл — for (int32 BodyIndex = 0; BodyIndex < ActivePreviewNode->GetNumBodies(); ++BodyIndex)
193         Объявляет — const FAnimPhysRigidBody& Body = ActivePreviewNode->GetPhysBody(BodyIndex);
194         Объявляет — FTransform BodyTransform(Body.Pose.Orientation, Body.Pose.Position);
197         Если (ActivePreviewNode->SimulationSpace == AnimPhysSimSpaceType::RootRelative)
199           Объявляет — const FTransform RelativeBoneTransform = PreviewSkelMeshComp->GetBoneTransform(0);
200           Записывает в BodyTransform значение BodyTransform * RelativeBoneTransform
202         Иначе
202           Если (ActivePreviewNode->SimulationSpace == AnimPhysSimSpaceType::BoneRelative)
204             Объявляет — const FTransform RelativeBoneTransform = PreviewSkelMeshComp->GetBoneTransform(PreviewSkelMeshComp->GetBoneIndex(ActivePreviewNode->RelativeSpaceBone.BoneName));
205             Записывает в BodyTransform значение BodyTransform * RelativeBoneTransform
208         Перебор — for (const FAnimPhysShape& Shape : Body.Shapes)
210           Перебор — for (const FIntVector& Triangle : Shape.Triangles)
212             Цикл — for (int32 Idx = 0; Idx < 3; ++Idx)
214               Объявляет — int32 Next = (Idx + 1) % 3;
216               Объявляет — FVector FirstVertPosition = BodyTransform.TransformPosition(Shape.Vertices[Triangle[Idx]]);
217               Объявляет — FVector SecondVertPosition = BodyTransform.TransformPosition(Shape.Vertices[Triangle[Next]]);
219               Вызывает PDI->DrawLine(FirstVertPosition, SecondVertPosition, AnimDynamicsNodeConstants::ActiveBodyDrawColor, SDPG_Foreground, AnimDynamicsNodeConstants::ShapeLineWidth)
224         Объявляет — const int32 BoneIndex = PreviewSkelMeshComp->GetBoneIndex(ActivePreviewNode->BoundBone.BoneName);
225         Если (BoneIndex != INDEX_NONE)
227           Объявляет — FTransform BodyJointTransform = PreviewSkelMeshComp->GetBoneTransform(BoneIndex);
228           Объявляет — FTransform ShapeOriginalTransform = BodyJointTransform;
231           Объявляет — const FVector LocalPinOffset = - BodyTransform.Rotator().RotateVector(ActivePreviewNode->GetBodyLocalJointOffset(BodyIndex));
232           Вызывает PDI->DrawLine(Body.Pose.Position, Body.Pose.Position + LocalPinOffset, FLinearColor::Green, SDPG_Foreground, AnimDynamicsNodeConstants::ShapeLineWidth)
235           Объявляет — FVector Origin = BodyTransform.GetTranslation();
236           Объявляет — FVector XAxis(1.0f, 0.0f, 0.0f);
237           Объявляет — FVector YAxis(0.0f, 1.0f, 0.0f);
238           Объявляет — FVector ZAxis(0.0f, 0.0f, 1.0f);
240           Записывает в XAxis значение BodyTransform.TransformVector(XAxis)
241           Записывает в YAxis значение BodyTransform.TransformVector(YAxis)
242           Записывает в ZAxis значение BodyTransform.TransformVector(ZAxis)
244           Вызывает PDI->DrawLine(Origin, Origin + XAxis * AnimDynamicsNodeConstants::TransformBasisScale, FLinearColor::Red, SDPG_Foreground, AnimDynamicsNodeConstants::TransformLineWidth)
245           Вызывает PDI->DrawLine(Origin, Origin + YAxis * AnimDynamicsNodeConstants::TransformBasisScale, FLinearColor::Green, SDPG_Foreground, AnimDynamicsNodeConstants::TransformLineWidth)
246           Вызывает PDI->DrawLine(Origin, Origin + ZAxis * AnimDynamicsNodeConstants::TransformBasisScale, FLinearColor::Blue, SDPG_Foreground, AnimDynamicsNodeConstants::TransformLineWidth)
251     Объявляет — uint32 PhysicsBodyIndex = 0;
253     Перебор — for (const FAnimPhysBodyDefinition& BodyDefinition : ActivePreviewNode->PhysicsBodyDefinitions)
255       Объявляет — const int32 BoneIndex = PreviewSkelMeshComp->GetBoneIndex(BodyDefinition.BoundBone.BoneName);
256       Если (BoneIndex != INDEX_NONE)
259         Объявляет — const FTransform BoneTransform = PreviewSkelMeshComp->GetBoneTransform(BoneIndex);
260         Объявляет — FTransform ShapeTransform = BoneTransform;
261         Вызывает ShapeTransform.SetTranslation(ShapeTransform.GetTranslation() + BoneTransform.GetRotation().RotateVector(BodyDefinition.LocalJointOffset))
263         Объявляет — const FAnimPhysShape EditPreviewShape = FAnimPhysShape::MakeBox(BodyDefinition.BoxExtents);
266         Объявляет — const FAnimDynamicsViewportObjectReference ViewportObjectRef(EditorAnimDynamicsNode->GetUniqueID(), FAnimDynamicsViewportObjectType::BoxExtents, PhysicsBodyIndex);
267         Объявляет — const bool bIsSelected = SelectedViewportObjects.Contains(ViewportObjectRef);
268         Объявляет — const float LineWidth = (bIsSelected) ? AnimDynamicsNodeConstants::SelectedShapeLineWidth : AnimDynamicsNodeConstants::ShapeLineWidth;
271         Вызывает PDI->SetHitProxy(new HAnimDynamicsEditModeHitProxy(ViewportObjectRef))
272         Вызывает DrawShape(PDI, EditPreviewShape, ShapeTransform, AnimDynamicsNodeConstants::ShapeDrawColor, LineWidth)
273         Вызывает PDI->SetHitProxy(nullptr)
276         Вызывает DrawBasis(PDI, ShapeTransform)
279         Вызывает PDI->DrawLine(ShapeTransform.GetTranslation(), BoneTransform.GetTranslation(), FLinearColor::Green, SDPG_Foreground, AnimDynamicsNodeConstants::ShapeLineWidth)
281         Если (EditorAnimDynamicsNode->bShowLinearLimits)
283           Вызывает DrawLinearLimits(PDI, ShapeTransform, BodyDefinition.ConstraintSetup)
286         Если (EditorAnimDynamicsNode->bShowAngularLimits)
288           Вызывает DrawAngularLimits(PDI, ShapeTransform, BodyDefinition.ConstraintSetup)
291         Если (EditorAnimDynamicsNode->bShowCollisionSpheres && BodyDefinition.CollisionType != AnimPhysCollisionType::CoM)
293           Объявляет — const FAnimDynamicsViewportObjectReference ViewportObjectRef(EditorAnimDynamicsNode->GetUniqueID(), FAnimDynamicsViewportObjectType::SphericalColisionVolume, PhysicsBodyIndex);
294           Объявляет — const bool bIsSelected = SelectedViewportObjects.Contains(ViewportObjectRef);
295           Объявляет — const float LineWidth = (bIsSelected) ? AnimDynamicsNodeConstants::SelectedShapeLineWidth : AnimDynamicsNodeConstants::ShapeLineWidth;
298           Вызывает PDI->SetHitProxy(new HAnimDynamicsEditModeHitProxy(ViewportObjectRef))
299           Вызывает DrawWireSphere(PDI, ShapeTransform, FLinearColor(FColor::Cyan), BodyDefinition.SphereCollisionRadius, 24, SDPG_Foreground, LineWidth)
300           Вызывает PDI->SetHitProxy(nullptr)
304       Операция — ++PhysicsBodyIndex
307     Объявляет — const float LimitPlaneSize = AnimDynamicsNodeConstants::LimitPlaneDrawSize;
308     Объявляет — const FLinearColor LimitEdgeColor = AnimDynamicsNodeConstants::LimitLineDrawColor;
312     Если (EditorAnimDynamicsNode->bShowPlanarLimit && ActivePreviewNode->PlanarLimits.Num() > 0)
314       Объявляет — uint32 LimitIndex = 0;
315       Перебор — for (const FAnimPhysPlanarLimit& PlanarLimit : ActivePreviewNode->PlanarLimits)
317         Объявляет — FTransform LimitPlaneTransform = PlanarLimit.PlaneTransform;
318         Объявляет — const int32 LimitDrivingBoneIdx = PreviewSkelMeshComp->GetBoneIndex(PlanarLimit.DrivingBone.BoneName);
320         Если (LimitDrivingBoneIdx != INDEX_NONE)
322           Обновляет LimitPlaneTransform операцией *= с PreviewSkelMeshComp->GetComponentSpaceTransforms()[LimitDrivingBoneIdx]
325         Объявляет — const FMatrix PlaneTransform = LimitPlaneTransform.ToMatrixNoScale();
327         Объявляет — const FAnimDynamicsViewportObjectReference ViewportObjectRef(EditorAnimDynamicsNode->GetUniqueID(), FAnimDynamicsViewportObjectType::PlaneLimit, LimitIndex);
328         Объявляет — const bool bIsSelected = SelectedViewportObjects.Contains(ViewportObjectRef);
329         Объявляет — const float LineWidth = (bIsSelected) ? AnimDynamicsNodeConstants::SelectedShapeLineWidth : AnimDynamicsNodeConstants::ShapeLineWidth;
331         Вызывает PDI->SetHitProxy(new HAnimDynamicsEditModeHitProxy(ViewportObjectRef))
332         Вызывает DrawPlane10x10(PDI, PlaneTransform, LimitPlaneSize, FVector2D(0.0f, 0.0f), FVector2D(1.0f, 1.0f), GEngine->ConstraintLimitMaterialPrismatic->GetRenderProxy(), SDPG_World)
334         Объявляет — const FVector PlaneVertexPositionA(PlaneTransform.TransformPosition(FVector(-1.0, -1.0, 0.0) * LimitPlaneSize));
335         Объявляет — const FVector PlaneVertexPositionB(PlaneTransform.TransformPosition(FVector(1.0, -1.0, 0.0) * LimitPlaneSize));
336         Объявляет — const FVector PlaneVertexPositionC(PlaneTransform.TransformPosition(FVector(1.0, 1.0, 0.0) * LimitPlaneSize));
337         Объявляет — const FVector PlaneVertexPositionD(PlaneTransform.TransformPosition(FVector(-1.0, 1.0, 0.0) * LimitPlaneSize));
339         Вызывает PDI->DrawLine(PlaneVertexPositionA, PlaneVertexPositionB, LimitEdgeColor, SDPG_Foreground, LineWidth)
340         Вызывает PDI->DrawLine(PlaneVertexPositionB, PlaneVertexPositionC, LimitEdgeColor, SDPG_Foreground, LineWidth)
341         Вызывает PDI->DrawLine(PlaneVertexPositionC, PlaneVertexPositionD, LimitEdgeColor, SDPG_Foreground, LineWidth)
342         Вызывает PDI->DrawLine(PlaneVertexPositionD, PlaneVertexPositionA, LimitEdgeColor, SDPG_Foreground, LineWidth)
343         Вызывает PDI->DrawLine(PlaneVertexPositionA, PlaneVertexPositionC, LimitEdgeColor, SDPG_Foreground, LineWidth)
344         Вызывает PDI->DrawLine(PlaneVertexPositionD, PlaneVertexPositionB, LimitEdgeColor, SDPG_Foreground, LineWidth)
346         Вызывает DrawDirectionalArrow(PDI, FRotationMatrix(FRotator(90.0f, 0.0f, 0.0f)) * LimitPlaneTransform.ToMatrixNoScale(), LimitEdgeColor, 50.0f, 20.0f, SDPG_Foreground, LineWidth)
347         Вызывает PDI->SetHitProxy(nullptr)
349         Операция — ++LimitIndex
354     Если (EditorAnimDynamicsNode->bShowSphericalLimit && ActivePreviewNode->SphericalLimits.Num() > 0)
356       Объявляет — uint32 LimitIndex = 0;
358       Перебор — for (const FAnimPhysSphericalLimit& SphericalLimit : ActivePreviewNode->SphericalLimits)
360         Объявляет — FTransform SphereTransform = FTransform::Identity;
361         Вызывает SphereTransform.SetTranslation(SphericalLimit.SphereLocalOffset)
363         Объявляет — const int32 DrivingBoneIdx = PreviewSkelMeshComp->GetBoneIndex(SphericalLimit.DrivingBone.BoneName);
365         Если (DrivingBoneIdx != INDEX_NONE)
367           Обновляет SphereTransform операцией *= с PreviewSkelMeshComp->GetComponentSpaceTransforms()[DrivingBoneIdx]
370         Объявляет — const FAnimDynamicsViewportObjectReference ViewportObjectRef(EditorAnimDynamicsNode->GetUniqueID(), FAnimDynamicsViewportObjectType::SphericalLimit, LimitIndex);
371         Объявляет — const bool bIsSelected = SelectedViewportObjects.Contains(ViewportObjectRef);
372         Объявляет — const float LineWidth = (bIsSelected) ? AnimDynamicsNodeConstants::SelectedShapeLineWidth : AnimDynamicsNodeConstants::ShapeLineWidth;
374         Вызывает PDI->SetHitProxy(new HAnimDynamicsEditModeHitProxy(ViewportObjectRef))
375         Вызывает DrawSphere(PDI, SphereTransform.GetLocation(), FRotator::ZeroRotator, FVector(SphericalLimit.LimitRadius), 24, 6, GEngine->ConstraintLimitMaterialPrismatic->GetRenderProxy(), SDPG_World)
376         Вызывает DrawWireSphere(PDI, SphereTransform, LimitEdgeColor, SphericalLimit.LimitRadius, 24, SDPG_World, LineWidth)
377         Вызывает PDI->SetHitProxy(nullptr)
379         Операция — ++LimitIndex
```

<a id="sym-998862"></a>

## FAnimDynamicsEditMode::HandleClick

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 386 · function

```
bool FAnimDynamicsEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

AST · строки 386–432

```
388 Объявляет — const FViewport* const Viewport = InViewportClient->Viewport;
390 Объявляет — const bool bIsCtrlKeyDown = Viewport->KeyState(EKeys::LeftControl) || Viewport->KeyState(EKeys::RightControl);
391 Объявляет — const bool bIsShiftKeyDown = Viewport->KeyState(EKeys::LeftShift) || Viewport->KeyState(EKeys::RightShift);
392 Объявляет — const bool bIsAltKeyDown = Viewport->KeyState(EKeys::LeftAlt) || Viewport->KeyState(EKeys::RightAlt);
393 Объявляет — bool bHandled = false;
395 Объявляет — const bool bModifySelection = bIsCtrlKeyDown || bIsShiftKeyDown;
397 Объявляет — const HAnimDynamicsEditModeHitProxy* const AnimDynamicsProxy = HitProxyCast<HAnimDynamicsEditModeHitProxy>(HitProxy);
399 Если (AnimDynamicsProxy)
401   Объявляет — const FAnimDynamicsViewportObjectReference HitObjectRef = AnimDynamicsProxy->ViewportObjectRef;
403   Если (!bModifySelection)
405     Вызывает SelectedViewportObjects.Reset()
408   Если (bModifySelection && SelectedViewportObjects.Contains(HitObjectRef))
410     Вызывает SelectedViewportObjects.Remove(HitObjectRef)
412   Иначе
414     Вызывает SelectedViewportObjects.Emplace(HitObjectRef)
417   Записывает в bHandled значение true
420 Если (!bHandled)
422   Записывает в bHandled значение FEdMode::HandleClick(InViewportClient, HitProxy, Click)
425 Если (!bHandled && !bModifySelection)
427   Вызывает SelectedViewportObjects.Reset()
428   Записывает в bHandled значение true
431 Возвращает bHandled
```

<a id="sym-998863"></a>

## FAnimDynamicsEditMode::GetWidgetCoordinateSystem

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 434 · function

```
ECoordSystem FAnimDynamicsEditMode::GetWidgetCoordinateSystem() const
```

AST · строки 434–437

```
436 Возвращает COORD_Local
```

<a id="sym-998864"></a>

## FAnimDynamicsEditMode::GetWidgetLocation

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 439 · function

```
FVector FAnimDynamicsEditMode::GetWidgetLocation() const
```

AST · строки 439–442

```
441 Возвращает GetActiveViewportObjectTransform().GetTranslation()
```

<a id="sym-998865"></a>

## FAnimDynamicsEditMode::GetCustomDrawingCoordinateSystem

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 444 · function

```
bool FAnimDynamicsEditMode::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

AST · строки 444–448

```
446 Записывает в InMatrix значение GetActiveViewportObjectTransform().ToMatrixNoScale().RemoveTranslation()
447 Возвращает true
```

<a id="sym-998866"></a>

## FAnimDynamicsEditMode::IsValidWidgetMode

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 451 · function

```
const bool FAnimDynamicsEditMode::IsValidWidgetMode(UE::Widget::EWidgetMode InWidgetMode) const
```

AST · строки 451–454

```
453 Возвращает (InWidgetMode == UE::Widget::WM_Scale) || (InWidgetMode == UE::Widget::WM_Translate)
```

<a id="sym-998867"></a>

## FAnimDynamicsEditMode::GetNextWidgetMode

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 456 · function

```
UE::Widget::EWidgetMode FAnimDynamicsEditMode::GetNextWidgetMode(UE::Widget::EWidgetMode InWidgetMode) const
```

AST · строки 456–468

```
458 Объявляет — UE::Widget::EWidgetMode NextMode = UE::Widget::WM_Translate;
460 Если (InWidgetMode == UE::Widget::WM_Translate)
462   Записывает в NextMode значение UE::Widget::WM_Scale
465 Вызывает check(IsValidWidgetMode(NextMode))
467 Возвращает NextMode
```

<a id="sym-998868"></a>

## FAnimDynamicsEditMode::FindValidWidgetMode

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 470 · function

```
UE::Widget::EWidgetMode FAnimDynamicsEditMode::FindValidWidgetMode(UE::Widget::EWidgetMode InWidgetMode) const
```

AST · строки 470–482

```
472 Объявляет — UE::Widget::EWidgetMode ValidMode = InWidgetMode;
474 Если (!IsValidWidgetMode(ValidMode))
476   Записывает в ValidMode значение GetNextWidgetMode(ValidMode)
479 Вызывает check(IsValidWidgetMode(ValidMode))
481 Возвращает ValidMode
```

<a id="sym-998869"></a>

## FAnimDynamicsEditMode::GetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 484 · function

```
UE::Widget::EWidgetMode FAnimDynamicsEditMode::GetWidgetMode() const
```

AST · строки 484–500

```
486 Объявляет — const USkeletalMeshComponent* const SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
487 Объявляет — const UAnimGraphNode_AnimDynamics* const EditorAnimDynamicsNode = CastChecked<UAnimGraphNode_AnimDynamics>(GetActiveWidgetAnimNode());
489 Если (SkelComp && EditorAnimDynamicsNode)
491   Объявляет — const int32 BoneIndex = SkelComp->GetBoneIndex(EditorAnimDynamicsNode->Node.BoundBone.BoneName);
492   Если (BoneIndex != INDEX_NONE)
494     Записывает в CurWidgetMode значение FindValidWidgetMode(CurWidgetMode)
495     Возвращает CurWidgetMode
499 Возвращает UE::Widget::WM_None
```

<a id="sym-998870"></a>

## FAnimDynamicsEditMode::ChangeToNextWidgetMode

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 502 · function

```
UE::Widget::EWidgetMode FAnimDynamicsEditMode::ChangeToNextWidgetMode(UE::Widget::EWidgetMode InCurWidgetMode)
```

AST · строки 502–508

```
504 Объявляет — UE::Widget::EWidgetMode NextWidgetMode = GetNextWidgetMode(InCurWidgetMode);
505 Записывает в CurWidgetMode значение FindValidWidgetMode(NextWidgetMode)
507 Возвращает CurWidgetMode
```

<a id="sym-998871"></a>

## FAnimDynamicsEditMode::SetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 510 · function

```
bool FAnimDynamicsEditMode::SetWidgetMode(UE::Widget::EWidgetMode InWidgetMode)
```

AST · строки 510–520

```
513 Если (IsValidWidgetMode(InWidgetMode))
515   Записывает в CurWidgetMode значение InWidgetMode
516   Возвращает true
519 Возвращает false
```

<a id="sym-998872"></a>

## FAnimDynamicsEditMode::GetSelectedBone

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 522 · function

```
FName FAnimDynamicsEditMode::GetSelectedBone() const
```

AST · строки 522–559

```
524 Объявляет — FName SelectedBoneName;
526 Если (SelectedViewportObjects.Num() > 0)
528   Объявляет — const uint32 Index = SelectedViewportObjects.Num() - 1;
529   Объявляет — const FAnimDynamicsViewportObjectReference& SelectedObjectRef = SelectedViewportObjects[Index];
530   Объявляет — const UAnimGraphNode_AnimDynamics* const EditorAnimDynamicsNode = FindSelectedEditorAnimNode(SelectedObjectRef.EditorNodeUniqueId);
531   Объявляет — const FAnimNode_AnimDynamics* const ActivePreviewNode = EditorAnimDynamicsNode->GetPreviewDynamicsNode();
534   Если ((SelectedObjectRef.Type == FAnimDynamicsViewportObjectType::BoxExtents) || (SelectedObjectRef.Type == FAnimDynamicsViewportObjectType::SphericalColisionVolume))
536     Если (ActivePreviewNode->PhysicsBodyDefinitions.IsValidIndex(SelectedObjectRef.Index))
538       Записывает в SelectedBoneName значение ActivePreviewNode->PhysicsBodyDefinitions[SelectedObjectRef.Index].BoundBone.BoneName
541   Иначе
541     Если (SelectedObjectRef.Type == FAnimDynamicsViewportObjectType::PlaneLimit)
543       Если (ActivePreviewNode->PlanarLimits.IsValidIndex(SelectedObjectRef.Index))
545         Записывает в SelectedBoneName значение ActivePreviewNode->PlanarLimits[SelectedObjectRef.Index].DrivingBone.BoneName
548     Иначе
548       Если (SelectedObjectRef.Type == FAnimDynamicsViewportObjectType::SphericalLimit)
550         Если (ActivePreviewNode->SphericalLimits.IsValidIndex(SelectedObjectRef.Index))
552           Записывает в SelectedBoneName значение ActivePreviewNode->SphericalLimits[SelectedObjectRef.Index].DrivingBone.BoneName
558 Возвращает SelectedBoneName
```

<a id="sym-998873"></a>

## FAnimDynamicsEditMode::FindSelectedEditorAnimNode

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 561 · function

```
const UAnimGraphNode_AnimDynamics * const FAnimDynamicsEditMode::FindSelectedEditorAnimNode(const int32 InEditorNodeId) const
```

AST · строки 561–571

```
563 Объявляет — const FAnimNodeEditMode::EditorRuntimeNodePair* const FoundNodePair = SelectedAnimNodes.FindByPredicate([InEditorNodeId](const FAnimNodeEditMode::EditorRuntimeNodePair& Element) { return Element.EditorAnimNode && Element.EditorAnimNode->GetUniqueID() == InEditorNodeId; });
565 Если (FoundNodePair)
567   Возвращает CastChecked< UAnimGraphNode_AnimDynamics >(FoundNodePair->EditorAnimNode)
570 Возвращает nullptr
```

<a id="sym-998874"></a>

## FAnimDynamicsEditMode::FindSelectedEditorAnimNode::__anon340472910102

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 563 · function

```
FAnimDynamicsEditMode::FindSelectedEditorAnimNode::__anon340472910102(const FAnimNodeEditMode::EditorRuntimeNodePair& Element)
```

Лямбда AST · строки 563–563

```
563 Захват лямбды — [InEditorNodeId]
563 Возвращает Element.EditorAnimNode && Element.EditorAnimNode->GetUniqueID() == InEditorNodeId
```

<a id="sym-998875"></a>

## FAnimDynamicsEditMode::FindSelectedEditorAnimNode

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 573 · function

```
UAnimGraphNode_AnimDynamics * const FAnimDynamicsEditMode::FindSelectedEditorAnimNode(const int32 InEditorNodeId)
```

AST · строки 573–583

```
575 Объявляет — const FAnimNodeEditMode::EditorRuntimeNodePair* const FoundNodePair = SelectedAnimNodes.FindByPredicate([InEditorNodeId](const FAnimNodeEditMode::EditorRuntimeNodePair& Element) { return Element.EditorAnimNode && Element.EditorAnimNode->GetUniqueID() == InEditorNodeId; });
577 Если (FoundNodePair)
579   Возвращает CastChecked< UAnimGraphNode_AnimDynamics >(FoundNodePair->EditorAnimNode)
582 Возвращает nullptr
```

<a id="sym-998876"></a>

## FAnimDynamicsEditMode::FindSelectedEditorAnimNode::__anon340472910202

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 575 · function

```
FAnimDynamicsEditMode::FindSelectedEditorAnimNode::__anon340472910202(const FAnimNodeEditMode::EditorRuntimeNodePair& Element)
```

Лямбда AST · строки 575–575

```
575 Захват лямбды — [InEditorNodeId]
575 Возвращает Element.EditorAnimNode && Element.EditorAnimNode->GetUniqueID() == InEditorNodeId
```

<a id="sym-998877"></a>

## FAnimDynamicsEditMode::GetActiveViewportObjectTransform

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 585 · function

```
const FTransform FAnimDynamicsEditMode::GetActiveViewportObjectTransform() const
```

AST · строки 585–588

```
587 Возвращает GetViewportObjectTransform(GetActiveViewportObject())
```

<a id="sym-998878"></a>

## FAnimDynamicsEditMode::GetViewportObjectTransform

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 590 · function

```
const FTransform FAnimDynamicsEditMode::GetViewportObjectTransform(const FAnimDynamicsViewportObjectReference * const SelectedObjectRef) const
```

AST · строки 590–635

```
592 Объявляет — FTransform Transform;
593 Вызывает Transform.SetIdentity()
595 Если (SelectedObjectRef)
597   Записывает в Transform значение GetViewportObjectLocalSpaceTransform(SelectedObjectRef)
598   Объявляет — const UAnimGraphNode_AnimDynamics* const EditorAnimDynamicsNode = FindSelectedEditorAnimNode(SelectedObjectRef->EditorNodeUniqueId);
600   Объявляет — FName BoneName;
602   Если (EditorAnimDynamicsNode)
604     Объявляет — const FAnimNode_AnimDynamics* const ActivePreviewNode = EditorAnimDynamicsNode->GetPreviewDynamicsNode();
606     Если (ActivePreviewNode)
608       Если ((SelectedObjectRef->Type == FAnimDynamicsViewportObjectType::BoxExtents) || (SelectedObjectRef->Type == FAnimDynamicsViewportObjectType::SphericalColisionVolume))
610         Если (ActivePreviewNode->PhysicsBodyDefinitions.IsValidIndex(SelectedObjectRef->Index))
612           Вызывает Transform.SetTranslation(Transform.GetTranslation() + Transform.GetRotation().RotateVector(ActivePreviewNode->PhysicsBodyDefinitions[SelectedObjectRef->Index].LocalJointOffset))
615       Иначе
615         Если (SelectedObjectRef->Type == FAnimDynamicsViewportObjectType::PlaneLimit)
617           Если (ActivePreviewNode->PlanarLimits.IsValidIndex(SelectedObjectRef->Index))
619             Записывает в Transform значение ActivePreviewNode->PlanarLimits[SelectedObjectRef->Index].PlaneTransform * Transform
622         Иначе
622           Если (SelectedObjectRef->Type == FAnimDynamicsViewportObjectType::SphericalLimit)
624             Если (ActivePreviewNode->SphericalLimits.IsValidIndex(SelectedObjectRef->Index))
626               Вызывает Transform.SetTranslation(Transform.GetTranslation() + Transform.GetRotation().RotateVector(ActivePreviewNode->SphericalLimits[SelectedObjectRef->Index].SphereLocalOffset))
634 Возвращает Transform
```

<a id="sym-998879"></a>

## FAnimDynamicsEditMode::GetViewportObjectLocalSpaceTransform

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 637 · function

```
const FTransform FAnimDynamicsEditMode::GetViewportObjectLocalSpaceTransform(const FAnimDynamicsViewportObjectReference * const SelectedObjectRef) const
```

AST · строки 637–656

```
639 Объявляет — FTransform Transform;
640 Вызывает Transform.SetIdentity()
642 Объявляет — const USkeletalMeshComponent* const SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
644 Если (SelectedObjectRef && SkelComp)
646   Объявляет — const FName BoneName = GetSelectedBone();
647   Объявляет — const int32 BoneIndex = SkelComp->GetBoneIndex(BoneName);
649   Если (BoneIndex != INDEX_NONE)
651     Записывает в Transform значение SkelComp->GetComponentSpaceTransforms()[BoneIndex]
655 Возвращает Transform
```

<a id="sym-998880"></a>

## FAnimDynamicsEditMode::DoTranslation

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 658 · function

```
void FAnimDynamicsEditMode::DoTranslation(FVector & InTranslation)
```

AST · строки 658–714

```
660 Объявляет — const USkeletalMeshComponent* const SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
662 Если (SkelComp)
665   Объявляет — const FTransform LocalSpaceTransform = GetViewportObjectLocalSpaceTransform(GetActiveViewportObject());
666   Объявляет — const FVector LocalSpaceTranslation = LocalSpaceTransform.GetRotation().UnrotateVector(InTranslation);
670   Перебор — for (const FAnimDynamicsViewportObjectReference& SelectedObjectRef : SelectedViewportObjects)
672     Объявляет — UAnimGraphNode_AnimDynamics* const EditorAnimDynamicsNode = FindSelectedEditorAnimNode(SelectedObjectRef.EditorNodeUniqueId);
673     Если (EditorAnimDynamicsNode)
675       Объявляет — FAnimNode_AnimDynamics* const RuntimeAnimDynamicsNode = EditorAnimDynamicsNode->GetPreviewDynamicsNode();
676       Если (RuntimeAnimDynamicsNode)
679         Если ((SelectedObjectRef.Type == FAnimDynamicsViewportObjectType::BoxExtents) || (SelectedObjectRef.Type == FAnimDynamicsViewportObjectType::SphericalColisionVolume))
681           Если (RuntimeAnimDynamicsNode->PhysicsBodyDefinitions.IsValidIndex(SelectedObjectRef.Index))
683             Объявляет — FVector& PhysicsBodyJointOffset = RuntimeAnimDynamicsNode->PhysicsBodyDefinitions[SelectedObjectRef.Index].LocalJointOffset;
685             Обновляет PhysicsBodyJointOffset операцией += с LocalSpaceTranslation
686             Записывает в EditorAnimDynamicsNode->Node.PhysicsBodyDefinitions[SelectedObjectRef.Index].LocalJointOffset значение PhysicsBodyJointOffset
689         Иначе
689           Если (SelectedObjectRef.Type == FAnimDynamicsViewportObjectType::PlaneLimit)
691             Если (RuntimeAnimDynamicsNode->PlanarLimits.IsValidIndex(SelectedObjectRef.Index))
693               Объявляет — FTransform& LimitTransform = RuntimeAnimDynamicsNode->PlanarLimits[SelectedObjectRef.Index].PlaneTransform;
694               Вызывает LimitTransform.SetTranslation(LimitTransform.GetTranslation() + LocalSpaceTranslation)
695               Записывает в EditorAnimDynamicsNode->Node.PlanarLimits[SelectedObjectRef.Index].PlaneTransform значение LimitTransform
698           Иначе
698             Если (SelectedObjectRef.Type == FAnimDynamicsViewportObjectType::SphericalLimit)
700               Если (RuntimeAnimDynamicsNode->SphericalLimits.IsValidIndex(SelectedObjectRef.Index))
703                 Объявляет — FVector& LimitOffset = RuntimeAnimDynamicsNode->SphericalLimits[SelectedObjectRef.Index].SphereLocalOffset;
704                 Обновляет LimitOffset операцией += с LocalSpaceTranslation
705                 Записывает в EditorAnimDynamicsNode->Node.SphericalLimits[SelectedObjectRef.Index].SphereLocalOffset значение LimitOffset
713 Записывает в bIsInteractingWithWidget значение true
```

<a id="sym-998881"></a>

## FAnimDynamicsEditMode::DoRotation

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 716 · function

```
void FAnimDynamicsEditMode::DoRotation(FRotator & InRotation)
```

AST · строки 716–758

```
718 Объявляет — const USkeletalMeshComponent* const SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
720 Если (SkelComp)
723   Объявляет — FQuat LocalSpaceRotation(FQuat::Identity);
726   Объявляет — FVector RotAxis;
727   Объявляет — float RotAngle;
728   Вызывает InRotation.Quaternion().ToAxisAndAngle(RotAxis, RotAngle)
729   Объявляет — const FTransform SelectedBoneTM = GetViewportObjectLocalSpaceTransform(GetActiveViewportObject());
730   Записывает в RotAxis значение SelectedBoneTM.Inverse().TransformVector(RotAxis)
731   Объявляет — FQuat DeltaQuat(RotAxis, RotAngle);
732   Вызывает DeltaQuat.Normalize()
733   Записывает в LocalSpaceRotation значение DeltaQuat
737   Перебор — for (const FAnimDynamicsViewportObjectReference& SelectedObjectRef : SelectedViewportObjects)
739     Объявляет — UAnimGraphNode_AnimDynamics* const EditorAnimDynamicsNode = FindSelectedEditorAnimNode(SelectedObjectRef.EditorNodeUniqueId);
740     Если (EditorAnimDynamicsNode)
742       Объявляет — FAnimNode_AnimDynamics* const RuntimeAnimDynamicsNode = EditorAnimDynamicsNode->GetPreviewDynamicsNode();
743       Если (RuntimeAnimDynamicsNode)
745         Если (SelectedObjectRef.Type == FAnimDynamicsViewportObjectType::PlaneLimit)
747           Если (RuntimeAnimDynamicsNode->PlanarLimits.IsValidIndex(SelectedObjectRef.Index))
749             Объявляет — FTransform& LimitTransform = RuntimeAnimDynamicsNode->PlanarLimits[SelectedObjectRef.Index].PlaneTransform;
750             Вызывает LimitTransform.SetRotation(LocalSpaceRotation * LimitTransform.GetRotation())
751             Записывает в EditorAnimDynamicsNode->Node.PlanarLimits[SelectedObjectRef.Index].PlaneTransform значение LimitTransform
```

<a id="sym-998882"></a>

## FAnimDynamicsEditMode::DoScale

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 760 · function

```
void FAnimDynamicsEditMode::DoScale(FVector & InScale)
```

AST · строки 760–806

```
762 Объявляет — const float Scale = static_cast<float>(InScale.X + InScale.Y + InScale.Z);
764 Перебор — for (const FAnimDynamicsViewportObjectReference& SelectedObjectRef : SelectedViewportObjects)
766   Объявляет — UAnimGraphNode_AnimDynamics* const EditorAnimDynamicsNode = FindSelectedEditorAnimNode(SelectedObjectRef.EditorNodeUniqueId);
767   Если (EditorAnimDynamicsNode)
769     Объявляет — FAnimNode_AnimDynamics* const RuntimeAnimDynamicsNode = EditorAnimDynamicsNode->GetPreviewDynamicsNode();
770     Если (RuntimeAnimDynamicsNode)
772       Если (SelectedObjectRef.Type == FAnimDynamicsViewportObjectType::BoxExtents)
774         Если (RuntimeAnimDynamicsNode->PhysicsBodyDefinitions.IsValidIndex(SelectedObjectRef.Index))
776           Объявляет — FVector& PhysicsBodyBoxExtents = RuntimeAnimDynamicsNode->PhysicsBodyDefinitions[SelectedObjectRef.Index].BoxExtents;
777           Обновляет PhysicsBodyBoxExtents операцией += с InScale
778           Записывает в EditorAnimDynamicsNode->Node.PhysicsBodyDefinitions[SelectedObjectRef.Index].BoxExtents значение PhysicsBodyBoxExtents
781       Иначе
781         Если (SelectedObjectRef.Type == FAnimDynamicsViewportObjectType::SphericalColisionVolume)
783           Если (RuntimeAnimDynamicsNode->PhysicsBodyDefinitions.IsValidIndex(SelectedObjectRef.Index))
785             Объявляет — float& PhysicsBodySphereCollisionRadius = RuntimeAnimDynamicsNode->PhysicsBodyDefinitions[SelectedObjectRef.Index].SphereCollisionRadius;
787             Обновляет PhysicsBodySphereCollisionRadius операцией += с Scale
788             Записывает в EditorAnimDynamicsNode->Node.PhysicsBodyDefinitions[SelectedObjectRef.Index].SphereCollisionRadius значение PhysicsBodySphereCollisionRadius
791         Иначе
791           Если (SelectedObjectRef.Type == FAnimDynamicsViewportObjectType::SphericalLimit)
793             Если (RuntimeAnimDynamicsNode->SphericalLimits.IsValidIndex(SelectedObjectRef.Index))
795               Объявляет — const float LimitRadius = RuntimeAnimDynamicsNode->SphericalLimits[SelectedObjectRef.Index].LimitRadius + Scale;
797               Записывает в RuntimeAnimDynamicsNode->SphericalLimits[SelectedObjectRef.Index].LimitRadius значение LimitRadius
798               Записывает в EditorAnimDynamicsNode->Node.SphericalLimits[SelectedObjectRef.Index].LimitRadius значение LimitRadius
805 Записывает в bIsInteractingWithWidget значение true
```

<a id="sym-998883"></a>

## FAnimDynamicsEditMode::Tick

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 808 · function

```
void FAnimDynamicsEditMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 808–844

```
810 Вызывает FAnimNodeEditMode::Tick(ViewportClient, DeltaTime)
816 Записывает в bIsInteractingWithWidget значение IsManipulatingWidget() && bIsInteractingWithWidget
818 Объявляет — USkeletalMeshComponent* const PreviewSkelMeshComp = GetAnimPreviewScene().GetPreviewMeshComponent();
820 Перебор — for (const EditorRuntimeNodePair& CurrentNodePair : SelectedAnimNodes)
822   Объявляет — const UAnimGraphNode_AnimDynamics* const EditorAnimDynamicsNode = CastChecked<UAnimGraphNode_AnimDynamics>(CurrentNodePair.EditorAnimNode);
824   Если (EditorAnimDynamicsNode)
826     Объявляет — FAnimNode_AnimDynamics* const ActivePreviewNode = EditorAnimDynamicsNode->GetPreviewDynamicsNode();
828     Если (ActivePreviewNode)
832       Если (bIsInteractingWithWidget)
834         Записывает в ActivePreviewNode->bDoPhysicsUpdateInEditor значение false
836       Иначе
836         Если (!ActivePreviewNode->bDoPhysicsUpdateInEditor)
838           Вызывает ActivePreviewNode->RequestInitialise(ETeleportType::ResetPhysics)
839           Записывает в ActivePreviewNode->bDoPhysicsUpdateInEditor значение true
```

<a id="sym-998884"></a>

## FAnimDynamicsEditMode::ShouldDrawWidget

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 846 · function

```
bool FAnimDynamicsEditMode::ShouldDrawWidget() const
```

AST · строки 846–849

```
848 Возвращает SelectedViewportObjects.Num() > 0
```

<a id="sym-998885"></a>

## FAnimDynamicsEditMode::GetActiveViewportObject

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.cpp, строка 851 · function

```
const FAnimDynamicsViewportObjectReference * const FAnimDynamicsEditMode::GetActiveViewportObject() const
```

AST · строки 851–859

```
853 Если (SelectedViewportObjects.Num() > 0)
855   Возвращает &SelectedViewportObjects[SelectedViewportObjects.Num() - 1]
858 Возвращает nullptr
```

<a id="sym-998886"></a>

## FAnimDynamicsViewportObjectReference::FAnimDynamicsViewportObjectReference

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 28 · prototype

```
FAnimDynamicsViewportObjectReference::FAnimDynamicsViewportObjectReference(const uint32 InEditorNodeUniqueId,const FAnimDynamicsViewportObjectType InType,const uint32 Index)
```

[Разбор связанной реализации](symbols-0999.md#sym-998853)

<a id="sym-998887"></a>

## operator ==

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 35 · prototype

```
const bool operator ==(const FAnimDynamicsViewportObjectReference & Lhs,const FAnimDynamicsViewportObjectReference & Rhs)
```

[Разбор связанной реализации](symbols-0999.md#sym-998854)

<a id="sym-998888"></a>

## FAnimDynamicsEditMode::FAnimDynamicsEditMode

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 40 · prototype

```
FAnimDynamicsEditMode::FAnimDynamicsEditMode()
```

[Разбор связанной реализации](symbols-0999.md#sym-998859)

<a id="sym-998889"></a>

## FAnimDynamicsEditMode::Render

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 43 · prototype

```
void FAnimDynamicsEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0999.md#sym-998861)

Комментарий исходника

```
IAnimNodeEditMode interface
```

<a id="sym-998890"></a>

## FAnimDynamicsEditMode::HandleClick

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 44 · prototype

```
bool FAnimDynamicsEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-0999.md#sym-998862)

<a id="sym-998891"></a>

## FAnimDynamicsEditMode::ExitMode

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 45 · prototype

```
void FAnimDynamicsEditMode::ExitMode()
```

[Разбор связанной реализации](symbols-0999.md#sym-998860)

<a id="sym-998892"></a>

## FAnimDynamicsEditMode::GetWidgetCoordinateSystem

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 46 · prototype

```
ECoordSystem FAnimDynamicsEditMode::GetWidgetCoordinateSystem() const
```

[Разбор связанной реализации](symbols-0999.md#sym-998863)

<a id="sym-998893"></a>

## FAnimDynamicsEditMode::GetWidgetLocation

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 47 · prototype

```
FVector FAnimDynamicsEditMode::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-0999.md#sym-998864)

<a id="sym-998894"></a>

## FAnimDynamicsEditMode::GetCustomDrawingCoordinateSystem

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 48 · prototype

```
bool FAnimDynamicsEditMode::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

[Разбор связанной реализации](symbols-0999.md#sym-998865)

<a id="sym-998895"></a>

## FAnimDynamicsEditMode::GetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 49 · prototype

```
UE::Widget::EWidgetMode FAnimDynamicsEditMode::GetWidgetMode() const
```

[Разбор связанной реализации](symbols-0999.md#sym-998869)

<a id="sym-998896"></a>

## FAnimDynamicsEditMode::ChangeToNextWidgetMode

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 50 · prototype

```
UE::Widget::EWidgetMode FAnimDynamicsEditMode::ChangeToNextWidgetMode(UE::Widget::EWidgetMode InCurWidgetMode)
```

[Разбор связанной реализации](symbols-0999.md#sym-998870)

<a id="sym-998897"></a>

## FAnimDynamicsEditMode::SetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 51 · prototype

```
bool FAnimDynamicsEditMode::SetWidgetMode(UE::Widget::EWidgetMode InWidgetMode)
```

[Разбор связанной реализации](symbols-0999.md#sym-998871)

<a id="sym-998898"></a>

## FAnimDynamicsEditMode::GetSelectedBone

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 52 · prototype

```
FName FAnimDynamicsEditMode::GetSelectedBone() const
```

[Разбор связанной реализации](symbols-0999.md#sym-998872)

<a id="sym-998899"></a>

## FAnimDynamicsEditMode::DoTranslation

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 53 · prototype

```
void FAnimDynamicsEditMode::DoTranslation(FVector & InTranslation)
```

[Разбор связанной реализации](symbols-0999.md#sym-998880)

<a id="sym-998900"></a>

## FAnimDynamicsEditMode::DoRotation

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 54 · prototype

```
void FAnimDynamicsEditMode::DoRotation(FRotator & InRotation)
```

[Разбор связанной реализации](symbols-0999.md#sym-998881)

<a id="sym-998901"></a>

## FAnimDynamicsEditMode::DoScale

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 55 · prototype

```
void FAnimDynamicsEditMode::DoScale(FVector & InScale)
```

[Разбор связанной реализации](symbols-0999.md#sym-998882)

<a id="sym-998902"></a>

## FAnimDynamicsEditMode::Tick

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 56 · prototype

```
void FAnimDynamicsEditMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0999.md#sym-998883)

<a id="sym-998903"></a>

## FAnimDynamicsEditMode::ShouldDrawWidget

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 57 · prototype

```
bool FAnimDynamicsEditMode::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-0999.md#sym-998884)

<a id="sym-998904"></a>

## FAnimDynamicsEditMode::FindValidWidgetMode

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 60 · prototype

```
UE::Widget::EWidgetMode FAnimDynamicsEditMode::FindValidWidgetMode(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-0999.md#sym-998868)

<a id="sym-998905"></a>

## FAnimDynamicsEditMode::FindSelectedEditorAnimNode

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 61 · prototype

```
const class UAnimGraphNode_AnimDynamics * const FAnimDynamicsEditMode::FindSelectedEditorAnimNode(const int32 InEditorNodeId) const
```

[Разбор связанной реализации](symbols-0999.md#sym-998873)

<a id="sym-998906"></a>

## FAnimDynamicsEditMode::FindSelectedEditorAnimNode

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 62 · prototype

```
class:UAnimGraphNode_AnimDynamics * const FAnimDynamicsEditMode::FindSelectedEditorAnimNode(const int32 InEditorNodeId)
```

[Разбор связанной реализации](symbols-0999.md#sym-998875)

<a id="sym-998907"></a>

## FAnimDynamicsEditMode::IsValidWidgetMode

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 63 · prototype

```
const bool FAnimDynamicsEditMode::IsValidWidgetMode(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-0999.md#sym-998866)

<a id="sym-998908"></a>

## FAnimDynamicsEditMode::GetNextWidgetMode

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 64 · prototype

```
UE::Widget::EWidgetMode FAnimDynamicsEditMode::GetNextWidgetMode(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-0999.md#sym-998867)

<a id="sym-998909"></a>

## FAnimDynamicsEditMode::GetActiveViewportObjectTransform

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 66 · prototype

```
const FTransform FAnimDynamicsEditMode::GetActiveViewportObjectTransform() const
```

[Разбор связанной реализации](symbols-0999.md#sym-998877)

<a id="sym-998910"></a>

## FAnimDynamicsEditMode::GetViewportObjectTransform

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 67 · prototype

```
const FTransform FAnimDynamicsEditMode::GetViewportObjectTransform(const FAnimDynamicsViewportObjectReference * const SelectedObjectRef) const
```

[Разбор связанной реализации](symbols-0999.md#sym-998878)

<a id="sym-998911"></a>

## FAnimDynamicsEditMode::GetViewportObjectLocalSpaceTransform

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 68 · prototype

```
const FTransform FAnimDynamicsEditMode::GetViewportObjectLocalSpaceTransform(const FAnimDynamicsViewportObjectReference * const SelectedObjectRef) const
```

[Разбор связанной реализации](symbols-0999.md#sym-998879)

<a id="sym-998912"></a>

## FAnimDynamicsEditMode::GetActiveViewportObject

Source/Editor/AnimGraph/Private/EditModes/AnimDynamicsEditMode.h, строка 69 · prototype

```
const FAnimDynamicsViewportObjectReference * const FAnimDynamicsEditMode::GetActiveViewportObject() const
```

[Разбор связанной реализации](symbols-0999.md#sym-998885)

<a id="sym-998913"></a>

## operator ==

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 51 · function

```
const bool operator ==(const FAnimNodeEditMode::EditorRuntimeNodePair & Lhs,const FAnimNodeEditMode::EditorRuntimeNodePair & Rhs)
```

AST · строки 51–54

```
53 Возвращает (Lhs.EditorAnimNode == Rhs.EditorAnimNode) && (Lhs.RuntimeAnimNode == Rhs.RuntimeAnimNode)
```

<a id="sym-998914"></a>

## FAnimNodeEditMode::FAnimNodeEditMode

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 56 · function

```
FAnimNodeEditMode::FAnimNodeEditMode()
```

AST · строки 56–62

```
57 Инициализирует — : bManipulating(false) , bInTransaction(false)
61 Записывает в bDrawGrid значение false
```

<a id="sym-998915"></a>

## FAnimNodeEditMode::GetCameraTarget

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 64 · function

```
bool FAnimNodeEditMode::GetCameraTarget(FSphere & OutTarget) const
```

AST · строки 64–71

```
66 Объявляет — FVector Location(GetWidgetLocation());
67 Записывает в OutTarget.Center значение Location
68 Записывает в OutTarget.W значение 50.0f
70 Возвращает true
```

<a id="sym-998916"></a>

## FAnimNodeEditMode::GetAnimPreviewScene

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 73 · function

```
IPersonaPreviewScene & FAnimNodeEditMode::GetAnimPreviewScene() const
```

Границы Ctags · строки 73–76

```
75 Возвращает *static_cast<IPersonaPreviewScene*>(static_cast<FAssetEditorModeManager*>(Owner)->GetPreviewScene())
```

<a id="sym-998917"></a>

## FAnimNodeEditMode::GetOnScreenDebugInfo

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 78 · function

```
void FAnimNodeEditMode::GetOnScreenDebugInfo(TArray<FText> & OutDebugInfo) const
```

AST · строки 78–87

```
80 Перебор — for (EditorRuntimeNodePair CurrentNodePair : SelectedAnimNodes)
82   Если ((CurrentNodePair.EditorAnimNode != nullptr) && (CurrentNodePair.RuntimeAnimNode != nullptr))
84     Вызывает CurrentNodePair.EditorAnimNode->GetOnScreenDebugInfo(OutDebugInfo, CurrentNodePair.RuntimeAnimNode, GetAnimPreviewScene().GetPreviewMeshComponent())
```

<a id="sym-998918"></a>

## FAnimNodeEditMode::GetWidgetCoordinateSystem

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 89 · function

```
ECoordSystem FAnimNodeEditMode::GetWidgetCoordinateSystem() const
```

AST с фрагментами · строки 89–100

```
91 Объявляет — UAnimGraphNode_SkeletalControlBase* SkelControl = Cast<UAnimGraphNode_SkeletalControlBase>(GetActiveWidgetAnimNode());
92 Если (SkelControl != nullptr)
94   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return (ECoordSystem)
95   Вызывает SkelControl->GetWidgetCoordinateSystem(GetAnimPreviewScene().GetPreviewMeshComponent())
96   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
99 Возвращает ECoordSystem::COORD_None
```

<a id="sym-998919"></a>

## FAnimNodeEditMode::GetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 102 · function

```
UE::Widget::EWidgetMode FAnimNodeEditMode::GetWidgetMode() const
```

AST с фрагментами · строки 102–113

```
104 Объявляет — UAnimGraphNode_SkeletalControlBase* SkelControl = Cast<UAnimGraphNode_SkeletalControlBase>(GetActiveWidgetAnimNode());
105 Если (SkelControl != nullptr)
107   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return (UE::Widget::EWidgetMode)
108   Вызывает SkelControl->GetWidgetMode(GetAnimPreviewScene().GetPreviewMeshComponent())
109   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
112 Возвращает UE::Widget::EWidgetMode::WM_None
```

<a id="sym-998920"></a>

## FAnimNodeEditMode::ChangeToNextWidgetMode

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 115 · function

```
UE::Widget::EWidgetMode FAnimNodeEditMode::ChangeToNextWidgetMode(UE::Widget::EWidgetMode CurWidgetMode)
```

AST с фрагментами · строки 115–126

```
117 Объявляет — UAnimGraphNode_SkeletalControlBase* SkelControl = Cast<UAnimGraphNode_SkeletalControlBase>(GetActiveWidgetAnimNode());
118 Если (SkelControl != nullptr)
120   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return (UE::Widget::EWidgetMode)
121   Вызывает SkelControl->ChangeToNextWidgetMode(GetAnimPreviewScene().GetPreviewMeshComponent(), CurWidgetMode)
122   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
125 Возвращает UE::Widget::EWidgetMode::WM_None
```

<a id="sym-998921"></a>

## FAnimNodeEditMode::SetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 128 · function

```
bool FAnimNodeEditMode::SetWidgetMode(UE::Widget::EWidgetMode InWidgetMode)
```

AST с фрагментами · строки 128–139

```
130 Объявляет — UAnimGraphNode_SkeletalControlBase* SkelControl = Cast<UAnimGraphNode_SkeletalControlBase>(GetActiveWidgetAnimNode());
131 Если (SkelControl != nullptr)
133   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return SkelControl->SetWidgetMode(GetAnimPreviewScene().GetPreviewMeshComponent(), InWidgetMode);
135   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
138 Возвращает false
```

<a id="sym-998922"></a>

## FAnimNodeEditMode::GetSelectedBone

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 141 · function

```
FName FAnimNodeEditMode::GetSelectedBone() const
```

AST с фрагментами · строки 141–152

```
143 Объявляет — UAnimGraphNode_SkeletalControlBase* const SkelControl = Cast<UAnimGraphNode_SkeletalControlBase>(GetActiveWidgetAnimNode());
144 Если (SkelControl != nullptr)
146   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return SkelControl->FindSelectedBone();
148   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
151 Возвращает NAME_None
```

<a id="sym-998923"></a>

## FAnimNodeEditMode::EnterMode

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 154 · function

```
void FAnimNodeEditMode::EnterMode(UAnimGraphNode_Base * InEditorNode,FAnimNode_Base * InRuntimeNode)
```

AST с фрагментами · строки 154–174

```
156 Вызывает check(InEditorNode && InRuntimeNode)
158 Если (InEditorNode && InRuntimeNode)
160   Вызывает SelectedAnimNodes.Add(EditorRuntimeNodePair(InEditorNode, InRuntimeNode))
162   Объявляет — UAnimGraphNode_SkeletalControlBase* SkelControl = Cast<UAnimGraphNode_SkeletalControlBase>(InEditorNode);
163   Если (SkelControl != nullptr)
165     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SkelControl->MoveSelectActorLocation(GetAnimPreviewScene().GetPreviewMeshComponent(), static_cast<FAnimNode_SkeletalControlBase*>(InRuntimeNode));
167     Вызывает SkelControl->CopyNodeDataTo(InRuntimeNode)
168     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
172 Вызывает GetModeManager()->SetCoordSystem(GetWidgetCoordinateSystem())
173 Вызывает GetModeManager()->SetWidgetMode(GetWidgetMode())
```

<a id="sym-998924"></a>

## FAnimNodeEditMode::ExitMode

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 176 · function

```
void FAnimNodeEditMode::ExitMode()
```

AST с фрагментами · строки 176–194

```
178 Перебор — for (EditorRuntimeNodePair CurrentNodePair : SelectedAnimNodes)
180   Если (CurrentNodePair.EditorAnimNode != nullptr)
182     Объявляет — UAnimGraphNode_SkeletalControlBase* SkelControl = Cast<UAnimGraphNode_SkeletalControlBase>(CurrentNodePair.EditorAnimNode);
183     Если (SkelControl != nullptr)
185       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SkelControl->DeselectActor(GetAnimPreviewScene().GetPreviewMeshComponent());
187       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
192 Вызывает SelectedAnimNodes.Empty()
193 Вызывает PoseWatchedAnimNodes.Empty()
```

<a id="sym-998925"></a>

## FAnimNodeEditMode::Render

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 196 · function

```
void FAnimNodeEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 196–241

```
198 Объявляет — USkeletalMeshComponent* const PreviewSkelMeshComp = GetAnimPreviewScene().GetPreviewMeshComponent();
200 Вызывает check(View)
201 Вызывает check(PDI)
202 Вызывает check(PreviewSkelMeshComp)
205 Операция — using DrawParameters = TTuple<UAnimGraphNode_Base*, bool, bool>;
207 Объявляет — TArray< DrawParameters > DrawParameterList;
210 Перебор — for (const FAnimNodeEditMode::EditorRuntimeNodePair& CurrentNodePair : SelectedAnimNodes)
212   Если (CurrentNodePair.EditorAnimNode != nullptr)
214     Вызывает DrawParameterList.Add(DrawParameters(CurrentNodePair.EditorAnimNode, true, false))
219 Перебор — for (const FAnimNodeEditMode::EditorRuntimeNodePair& CurrentNodePair : PoseWatchedAnimNodes)
221   Если (CurrentNodePair.EditorAnimNode != nullptr)
223     Если (DrawParameters* Parameter = DrawParameterList.FindByPredicate([CurrentNodePair](DrawParameters& Other) { return Other.Get<0>() == CurrentNodePair.EditorAnimNode; }))
226       Записывает в Parameter->Get<2>() значение true
228     Иначе
231       Вызывает DrawParameterList.Add(DrawParameters(CurrentNodePair.EditorAnimNode, false, true))
237 Перебор — for (DrawParameters CurrentParameters : DrawParameterList)
239   Вызывает CurrentParameters.Get<0>()->Draw(PDI, PreviewSkelMeshComp, CurrentParameters.Get<1>(), CurrentParameters.Get<2>())
```

<a id="sym-998926"></a>

## FAnimNodeEditMode::Render::__anonb4e199df0102

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 223 · function

```
FAnimNodeEditMode::Render::__anonb4e199df0102(DrawParameters& Other)
```

Лямбда AST · строки 223–223

```
223 Захват лямбды — [CurrentNodePair]
223 Возвращает Other.Get<0>() == CurrentNodePair.EditorAnimNode
```

<a id="sym-998927"></a>

## FAnimNodeEditMode::DrawHUD

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 243 · function

```
void FAnimNodeEditMode::DrawHUD(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 243–252

```
245 Перебор — for (EditorRuntimeNodePair CurrentNodePair : SelectedAnimNodes)
247   Если (CurrentNodePair.EditorAnimNode != nullptr)
249     Вызывает CurrentNodePair.EditorAnimNode->DrawCanvas(*Viewport, *const_cast<FSceneView*>(View), *Canvas, GetAnimPreviewScene().GetPreviewMeshComponent())
```

<a id="sym-998928"></a>

## FAnimNodeEditMode::HandleClick

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 254 · function

```
bool FAnimNodeEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

AST с фрагментами · строки 254–276

```
256 Если (HitProxy != nullptr && HitProxy->IsA(HActor::StaticGetType()))
258   Объявляет — HActor* ActorHitProxy = static_cast<HActor*>(HitProxy);
259   Вызывает GetAnimPreviewScene().SetSelectedActor(ActorHitProxy->Actor)
261   Перебор — for (EditorRuntimeNodePair CurrentNodePair : SelectedAnimNodes)
263     Объявляет — UAnimGraphNode_SkeletalControlBase* SkelControl = Cast<UAnimGraphNode_SkeletalControlBase>(CurrentNodePair.EditorAnimNode);
264     Если (SkelControl != nullptr)
266       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SkelControl->ProcessActorClick(ActorHitProxy);
268       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
272   Возвращает true
275 Возвращает false
```

<a id="sym-998929"></a>

## FAnimNodeEditMode::GetWidgetLocation

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 278 · function

```
FVector FAnimNodeEditMode::GetWidgetLocation() const
```

AST с фрагментами · строки 278–290

```
280 Объявляет — UAnimGraphNode_SkeletalControlBase* const EditorSkelControl = Cast<UAnimGraphNode_SkeletalControlBase>(GetActiveWidgetAnimNode());
281 Объявляет — FAnimNode_SkeletalControlBase* const RuntimeSkelControl = static_cast<FAnimNode_SkeletalControlBase*>(GetActiveWidgetRuntimeAnimNode());
282 Если ((EditorSkelControl != nullptr) && (RuntimeSkelControl != nullptr))
284   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return EditorSkelControl->GetWidgetLocation(GetAnimPreviewScene().GetPreviewMeshComponent(), RuntimeSkelControl);
286   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
289 Возвращает FVector::ZeroVector
```

<a id="sym-998930"></a>

## FAnimNodeEditMode::StartTracking

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 292 · function

```
bool FAnimNodeEditMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 292–303

```
294 Объявляет — const EAxisList::Type CurrentAxis = InViewportClient ? InViewportClient->GetCurrentWidgetAxis() : EAxisList::None;
295 Объявляет — const UE::Widget::EWidgetMode WidgetMode = InViewportClient ? InViewportClient->GetWidgetMode() : UE::Widget::WM_None;
297 Если (WidgetMode != UE::Widget::WM_None && CurrentAxis != EAxisList::None)
299   Возвращает HandleBeginTransform()
302 Возвращает IAnimNodeEditMode::StartTracking(InViewportClient, InViewport)
```

<a id="sym-998931"></a>

## FAnimNodeEditMode::EndTracking

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 305 · function

```
bool FAnimNodeEditMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 305–313

```
307 Если (HandleEndTransform())
309   Возвращает true
312 Возвращает IAnimNodeEditMode::EndTracking(InViewportClient, InViewport)
```

<a id="sym-998932"></a>

## FAnimNodeEditMode::BeginTransform

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 315 · function

```
bool FAnimNodeEditMode::BeginTransform(const FGizmoState & InState)
```

Возвращает результат HandleBeginTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–318

```
317 Возвращает HandleBeginTransform()
```

<a id="sym-998933"></a>

## FAnimNodeEditMode::EndTransform

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 320 · function

```
bool FAnimNodeEditMode::EndTransform(const FGizmoState & InState)
```

Возвращает результат HandleEndTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает HandleEndTransform()
```

<a id="sym-998934"></a>

## FAnimNodeEditMode::HandleBeginTransform

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 325 · function

```
bool FAnimNodeEditMode::HandleBeginTransform()
```

AST · строки 325–346

```
327 Если (!bInTransaction)
329   Вызывает GEditor->BeginTransaction(LOCTEXT("EditSkelControlNodeTransaction", "Edit Skeletal Control Node"))
331   Перебор — for (EditorRuntimeNodePair CurrentNodePair : SelectedAnimNodes)
333     Если (CurrentNodePair.EditorAnimNode != nullptr)
335       Вызывает CurrentNodePair.EditorAnimNode->SetFlags(RF_Transactional)
336       Вызывает CurrentNodePair.EditorAnimNode->Modify()
340   Записывает в bInTransaction значение true
343 Записывает в bManipulating значение true
345 Возвращает true
```

<a id="sym-998935"></a>

## FAnimNodeEditMode::HandleEndTransform

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 348 · function

```
bool FAnimNodeEditMode::HandleEndTransform()
```

AST · строки 348–363

```
350 Если (bManipulating)
352   Записывает в bManipulating значение false
354   Если (bInTransaction)
356     Вызывает GEditor->EndTransaction()
357     Записывает в bInTransaction значение false
360   Возвращает true
362 Возвращает false
```

<a id="sym-998936"></a>

## FAnimNodeEditMode::InputKey

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 365 · function

```
bool FAnimNodeEditMode::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

AST · строки 365–388

```
367 Объявляет — bool bHandled = false;
370 Если ((InEvent == IE_Pressed) && (InKey == EKeys::SpaceBar) && !bManipulating)
372   Объявляет — UE::Widget::EWidgetMode WidgetMode = (UE::Widget::EWidgetMode)ChangeToNextWidgetMode(GetModeManager()->GetWidgetMode());
373   Вызывает GetModeManager()->SetWidgetMode(WidgetMode)
374   Если (WidgetMode == UE::Widget::WM_Scale)
376     Вызывает GetModeManager()->SetCoordSystem(COORD_Local)
378   Иначе
380     Вызывает GetModeManager()->SetCoordSystem(COORD_World)
383   Записывает в bHandled значение true
384   Вызывает InViewportClient->Invalidate()
387 Возвращает bHandled
```

<a id="sym-998937"></a>

## FAnimNodeEditMode::InputDelta

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 390 · function

```
bool FAnimNodeEditMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 390–432

```
392 Объявляет — const EAxisList::Type CurrentAxis = InViewportClient->GetCurrentWidgetAxis();
393 Объявляет — const UE::Widget::EWidgetMode WidgetMode = InViewportClient->GetWidgetMode();
395 Объявляет — bool bHandled = false;
397 Если (bManipulating && CurrentAxis != EAxisList::None)
399   Записывает в bHandled значение true
401   Объявляет — const bool bDoRotation = WidgetMode == UE::Widget::WM_Rotate || WidgetMode == UE::Widget::WM_TranslateRotateZ;
402   Объявляет — const bool bDoTranslation = WidgetMode == UE::Widget::WM_Translate || WidgetMode == UE::Widget::WM_TranslateRotateZ;
403   Объявляет — const bool bDoScale = WidgetMode == UE::Widget::WM_Scale;
405   Если (bDoRotation)
407     Вызывает DoRotation(InRot)
410   Если (bDoTranslation)
412     Вызывает DoTranslation(InDrag)
415   Если (bDoScale)
417     Вызывает DoScale(InScale)
420   Перебор — for (EditorRuntimeNodePair CurrentNodePair : SelectedAnimNodes)
422     Если (CurrentNodePair.EditorAnimNode)
424       Вызывает CurrentNodePair.EditorAnimNode->PostEditRefreshDebuggedComponent()
428   Вызывает InViewport->Invalidate()
431 Возвращает bHandled
```

<a id="sym-998938"></a>

## FAnimNodeEditMode::GetCustomDrawingCoordinateSystem

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 434 · function

```
bool FAnimNodeEditMode::GetCustomDrawingCoordinateSystem(FMatrix & InMatrix,void * InData)
```

AST · строки 434–447

```
436 Объявляет — UDebugSkelMeshComponent* PreviewMeshComponent = GetAnimPreviewScene().GetPreviewMeshComponent();
437 Объявляет — FName BoneName = GetSelectedBone();
438 Объявляет — int32 BoneIndex = PreviewMeshComponent->GetBoneIndex(BoneName);
439 Если (BoneIndex != INDEX_NONE)
441   Объявляет — FTransform BoneMatrix = PreviewMeshComponent->GetBoneTransform(BoneIndex);
442   Записывает в InMatrix значение BoneMatrix.ToMatrixNoScale().RemoveTranslation()
443   Возвращает true
446 Возвращает false
```

<a id="sym-998939"></a>

## FAnimNodeEditMode::GetCustomInputCoordinateSystem

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 449 · function

```
bool FAnimNodeEditMode::GetCustomInputCoordinateSystem(FMatrix & InMatrix,void * InData)
```

Возвращает результат GetCustomDrawingCoordinateSystem с аргументами InMatrix, InData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–452

```
451 Возвращает GetCustomDrawingCoordinateSystem(InMatrix, InData)
```

<a id="sym-998940"></a>

## FAnimNodeEditMode::ShouldDrawWidget

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 454 · function

```
bool FAnimNodeEditMode::ShouldDrawWidget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 454–457

```
456 Возвращает true
```

<a id="sym-998941"></a>

## FAnimNodeEditMode::DoTranslation

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 459 · function

```
void FAnimNodeEditMode::DoTranslation(FVector & InTranslation)
```

AST с фрагментами · строки 459–469

```
461 Объявляет — UAnimGraphNode_SkeletalControlBase* const EditorSkelControl = Cast<UAnimGraphNode_SkeletalControlBase>(GetActiveWidgetAnimNode());
462 Объявляет — FAnimNode_SkeletalControlBase* const RuntimeSkelControl = static_cast<FAnimNode_SkeletalControlBase*>(GetActiveWidgetRuntimeAnimNode());
463 Если ((EditorSkelControl != nullptr) && (RuntimeSkelControl != nullptr))
465   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS EditorSkelControl->DoTranslation(GetAnimPreviewScene().GetPreviewMeshComponent(), InTranslation, RuntimeSkelControl);
467   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-998942"></a>

## FAnimNodeEditMode::DoRotation

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 471 · function

```
void FAnimNodeEditMode::DoRotation(FRotator & InRotation)
```

AST с фрагментами · строки 471–481

```
473 Объявляет — UAnimGraphNode_SkeletalControlBase* const EditorSkelControl = Cast<UAnimGraphNode_SkeletalControlBase>(GetActiveWidgetAnimNode());
474 Объявляет — FAnimNode_SkeletalControlBase* const RuntimeSkelControl = static_cast<FAnimNode_SkeletalControlBase*>(GetActiveWidgetRuntimeAnimNode());
475 Если ((EditorSkelControl != nullptr) && (RuntimeSkelControl != nullptr))
477   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS EditorSkelControl->DoRotation(GetAnimPreviewScene().GetPreviewMeshComponent(), InRotation, RuntimeSkelControl);
479   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-998943"></a>

## FAnimNodeEditMode::DoScale

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 483 · function

```
void FAnimNodeEditMode::DoScale(FVector & InScale)
```

AST с фрагментами · строки 483–493

```
485 Объявляет — UAnimGraphNode_SkeletalControlBase* const EditorSkelControl = Cast<UAnimGraphNode_SkeletalControlBase>(GetActiveWidgetAnimNode());
486 Объявляет — FAnimNode_SkeletalControlBase* const RuntimeSkelControl = static_cast<FAnimNode_SkeletalControlBase*>(GetActiveWidgetRuntimeAnimNode());
487 Если ((EditorSkelControl != nullptr) && (RuntimeSkelControl != nullptr))
489   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS EditorSkelControl->DoScale(GetAnimPreviewScene().GetPreviewMeshComponent(), InScale, RuntimeSkelControl);
491   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-998944"></a>

## FAnimNodeEditMode::Tick

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 495 · function

```
void FAnimNodeEditMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST с фрагментами · строки 495–508

```
497 Вызывает IAnimNodeEditMode::Tick(ViewportClient, DeltaTime)
500 Объявляет — UAnimGraphNode_SkeletalControlBase* const EditorSkelControl = Cast<UAnimGraphNode_SkeletalControlBase>(GetActiveWidgetAnimNode());
501 Объявляет — FAnimNode_SkeletalControlBase* const RuntimeSkelControl = static_cast<FAnimNode_SkeletalControlBase*>(GetActiveWidgetRuntimeAnimNode());
502 Если ((EditorSkelControl != nullptr) && (RuntimeSkelControl != nullptr))
504   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS EditorSkelControl->MoveSelectActorLocation(GetAnimPreviewScene().GetPreviewMeshComponent(), RuntimeSkelControl);
506   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-998945"></a>

## FAnimNodeEditMode::Exit

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 510 · function

```
void FAnimNodeEditMode::Exit()
```

AST · строки 510–515

```
512 Вызывает IAnimNodeEditMode::Exit()
514 Вызывает SelectedAnimNodes.Empty()
```

<a id="sym-998946"></a>

## FAnimNodeEditMode::RegisterPoseWatchedNode

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 517 · function

```
void FAnimNodeEditMode::RegisterPoseWatchedNode(UAnimGraphNode_Base * InEditorNode,FAnimNode_Base * InRuntimeNode)
```

AST · строки 517–520

```
519 Вызывает PoseWatchedAnimNodes.Add(FAnimNodeEditMode::EditorRuntimeNodePair(InEditorNode, InRuntimeNode))
```

<a id="sym-998947"></a>

## FAnimNodeEditMode::GetActiveWidgetAnimNode

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 522 · function

```
UAnimGraphNode_Base * FAnimNodeEditMode::GetActiveWidgetAnimNode() const
```

AST · строки 522–530

```
524 Если (SelectedAnimNodes.Num() > 0)
526   Возвращает SelectedAnimNodes.Last().EditorAnimNode
529 Возвращает nullptr
```

<a id="sym-998948"></a>

## FAnimNodeEditMode::GetActiveWidgetRuntimeAnimNode

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 532 · function

```
FAnimNode_Base * FAnimNodeEditMode::GetActiveWidgetRuntimeAnimNode() const
```

AST · строки 532–540

```
534 Если (SelectedAnimNodes.Num() > 0)
536   Возвращает SelectedAnimNodes.Last().RuntimeAnimNode
539 Возвращает nullptr
```

<a id="sym-998949"></a>

## FAnimNodeEditMode::ConvertToComponentSpaceTransform

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 542 · function

```
void FAnimNodeEditMode::ConvertToComponentSpaceTransform(const USkeletalMeshComponent * SkelComp,const FTransform & InTransform,FTransform & OutCSTransform,int32 BoneIndex,EBoneControlSpace Space)
```

AST · строки 542–610

```
544 Объявляет — USkeletalMesh* SkelMesh = SkelComp->GetSkeletalMeshAsset();
545 Объявляет — USkeleton* Skeleton = SkelMesh->GetSkeleton();
547 Выбор ветви — switch (Space)
549   Ветка BCS_WorldSpace
551     Записывает в OutCSTransform значение InTransform
552     Вызывает OutCSTransform.SetToRelativeTransform(SkelComp->GetComponentTransform())
554     Выходит из ближайшего цикла или switch — break;
556   Ветка BCS_ComponentSpace
559     Записывает в OutCSTransform значение InTransform
561     Выходит из ближайшего цикла или switch — break;
563   Ветка BCS_ParentBoneSpace
564     Если (BoneIndex != INDEX_NONE)
566       Объявляет — const int32 ParentIndex = Skeleton->GetReferenceSkeleton().GetParentIndex(BoneIndex);
567       Если (ParentIndex != INDEX_NONE)
569         Объявляет — const int32 MeshParentIndex = Skeleton->GetMeshBoneIndexFromSkeletonBoneIndex(SkelMesh, ParentIndex);
570         Если (MeshParentIndex != INDEX_NONE)
572           Объявляет — const FTransform ParentTM = SkelComp->GetBoneTransform(MeshParentIndex);
573           Записывает в OutCSTransform значение InTransform * ParentTM
575         Иначе
577           Записывает в OutCSTransform значение InTransform
581     Выходит из ближайшего цикла или switch — break;
583   Ветка BCS_BoneSpace
584     Если (BoneIndex != INDEX_NONE)
586       Объявляет — const int32 MeshBoneIndex = Skeleton->GetMeshBoneIndexFromSkeletonBoneIndex(SkelMesh, BoneIndex);
587       Если (MeshBoneIndex != INDEX_NONE)
589         Объявляет — const FTransform BoneTM = SkelComp->GetBoneTransform(MeshBoneIndex);
590         Записывает в OutCSTransform значение InTransform * BoneTM
592       Иначе
594         Записывает в OutCSTransform значение InTransform
597     Выходит из ближайшего цикла или switch — break;
599   Ветка default
600     Если (SkelMesh)
602       Вызывает UE_LOGF(LogAnimation, Warning, "ConvertToComponentSpaceTransform: Unknown BoneSpace %d  for Mesh: %ls", (uint8)Space, *SkelMesh->GetFName().ToString())
604     Иначе
606       Вызывает UE_LOGF(LogAnimation, Warning, "ConvertToComponentSpaceTransform: Unknown BoneSpace %d  for Skeleton: %ls", (uint8)Space, *Skeleton->GetFName().ToString())
608     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-998950"></a>

## FAnimNodeEditMode::ConvertToBoneSpaceTransform

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 613 · function

```
void FAnimNodeEditMode::ConvertToBoneSpaceTransform(const USkeletalMeshComponent * SkelComp,const FTransform & InCSTransform,FTransform & OutBSTransform,int32 BoneIndex,EBoneControlSpace Space)
```

AST · строки 613–679

```
615 Объявляет — USkeletalMesh* SkelMesh = SkelComp->GetSkeletalMeshAsset();
616 Объявляет — USkeleton* Skeleton = SkelMesh->GetSkeleton();
618 Выбор ветви — switch(Space)
620   Ветка BCS_WorldSpace
622     Записывает в OutBSTransform значение InCSTransform * SkelComp->GetComponentTransform()
623     Выходит из ближайшего цикла или switch — break;
626   Ветка BCS_ComponentSpace
629     Записывает в OutBSTransform значение InCSTransform
630     Выходит из ближайшего цикла или switch — break;
633   Ветка BCS_ParentBoneSpace
635     Если (BoneIndex != INDEX_NONE)
637       Объявляет — const int32 ParentIndex = Skeleton->GetReferenceSkeleton().GetParentIndex(BoneIndex);
638       Если (ParentIndex != INDEX_NONE)
640         Объявляет — const int32 MeshParentIndex = Skeleton->GetMeshBoneIndexFromSkeletonBoneIndex(SkelMesh, ParentIndex);
641         Если (MeshParentIndex != INDEX_NONE)
643           Объявляет — const FTransform ParentTM = SkelComp->GetBoneTransform(MeshParentIndex);
644           Записывает в OutBSTransform значение InCSTransform.GetRelativeTransform(ParentTM)
646         Иначе
648           Записывает в OutBSTransform значение InCSTransform
652     Выходит из ближайшего цикла или switch — break;
655   Ветка BCS_BoneSpace
657     Если (BoneIndex != INDEX_NONE)
659       Объявляет — const int32 MeshBoneIndex = Skeleton->GetMeshBoneIndexFromSkeletonBoneIndex(SkelMesh, BoneIndex);
660       Если (MeshBoneIndex != INDEX_NONE)
662         Объявляет — FTransform BoneCSTransform = SkelComp->GetBoneTransform(MeshBoneIndex);
663         Записывает в OutBSTransform значение InCSTransform.GetRelativeTransform(BoneCSTransform)
665       Иначе
667         Записывает в OutBSTransform значение InCSTransform
670     Выходит из ближайшего цикла или switch — break;
673   Ветка default
675     Вызывает UE_LOGF(LogAnimation, Warning, "ConvertToBoneSpaceTransform: Unknown BoneSpace %d  for Mesh: %ls", (int32)Space, *GetNameSafe(SkelMesh))
676     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-998951"></a>

## FAnimNodeEditMode::ConvertCSVectorToBoneSpace

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 681 · function

```
FVector FAnimNodeEditMode::ConvertCSVectorToBoneSpace(const USkeletalMeshComponent * SkelComp,FVector & InCSVector,FCSPose<FCompactHeapPose> & MeshBases,const FBoneSocketTarget & InTarget,const EBoneControlSpace Space)
```

AST · строки 681–722

```
683 Объявляет — FVector OutVector = FVector::ZeroVector;
685 Если (MeshBases.GetPose().IsValid())
687   Объявляет — const FCompactPoseBoneIndex BoneIndex = InTarget.GetCompactPoseBoneIndex();
689   Выбор ветви — switch (Space)
692     Ветка BCS_WorldSpace
693     Ветка BCS_ComponentSpace
695       Записывает в OutVector значение InCSVector
696       Выходит из ближайшего цикла или switch — break;
698     Ветка BCS_ParentBoneSpace
700       Если (BoneIndex != INDEX_NONE)
702         Объявляет — const FCompactPoseBoneIndex ParentIndex = MeshBases.GetPose().GetParentBoneIndex(BoneIndex);
703         Если (ParentIndex != INDEX_NONE)
705           Объявляет — const FTransform& ParentTM = MeshBases.GetComponentSpaceTransform(ParentIndex);
706           Записывает в OutVector значение ParentTM.InverseTransformVector(InCSVector)
710       Выходит из ближайшего цикла или switch — break;
712     Ветка BCS_BoneSpace
714       Объявляет — FTransform BoneTransform = InTarget.GetTargetTransform(FVector::ZeroVector, MeshBases, SkelComp->GetComponentToWorld());
715       Записывает в OutVector значение BoneTransform.InverseTransformVector(InCSVector)
717       Выходит из ближайшего цикла или switch — break;
721 Возвращает OutVector
```

<a id="sym-998952"></a>

## FAnimNodeEditMode::ConvertCSVectorToBoneSpace

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 724 · function

```
FVector FAnimNodeEditMode::ConvertCSVectorToBoneSpace(const USkeletalMeshComponent * SkelComp,FVector & InCSVector,FCSPose<FCompactHeapPose> & MeshBases,const FName & BoneName,const EBoneControlSpace Space)
```

AST · строки 724–766

```
726 Объявляет — FVector OutVector = FVector::ZeroVector;
728 Если (MeshBases.GetPose().IsValid())
730   Объявляет — const FMeshPoseBoneIndex MeshBoneIndex(SkelComp->GetBoneIndex(BoneName));
731   Объявляет — const FCompactPoseBoneIndex BoneIndex = MeshBases.GetPose().GetBoneContainer().MakeCompactPoseIndex(MeshBoneIndex);
733   Выбор ветви — switch (Space)
736     Ветка BCS_WorldSpace
737     Ветка BCS_ComponentSpace
739       Записывает в OutVector значение InCSVector
740       Выходит из ближайшего цикла или switch — break;
742     Ветка BCS_ParentBoneSpace
744       Объявляет — const FCompactPoseBoneIndex ParentIndex = MeshBases.GetPose().GetParentBoneIndex(BoneIndex);
745       Если (ParentIndex != INDEX_NONE)
747         Объявляет — const FTransform& ParentTM = MeshBases.GetComponentSpaceTransform(ParentIndex);
748         Записывает в OutVector значение ParentTM.InverseTransformVector(InCSVector)
751       Выходит из ближайшего цикла или switch — break;
753     Ветка BCS_BoneSpace
755       Если (BoneIndex != INDEX_NONE)
757         Объявляет — const FTransform& BoneTM = MeshBases.GetComponentSpaceTransform(BoneIndex);
758         Записывает в OutVector значение BoneTM.InverseTransformVector(InCSVector)
761       Выходит из ближайшего цикла или switch — break;
765 Возвращает OutVector
```

<a id="sym-998953"></a>

## FAnimNodeEditMode::ConvertCSRotationToBoneSpace

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 768 · function

```
FQuat FAnimNodeEditMode::ConvertCSRotationToBoneSpace(const USkeletalMeshComponent * SkelComp,FRotator & InCSRotator,FCSPose<FCompactHeapPose> & MeshBases,const FName & BoneName,const EBoneControlSpace Space)
```

AST · строки 768–821

```
770 Объявляет — FQuat OutQuat = FQuat::Identity;
772 Если (MeshBases.GetPose().IsValid())
774   Объявляет — const FMeshPoseBoneIndex MeshBoneIndex(SkelComp->GetBoneIndex(BoneName));
775   Объявляет — const FCompactPoseBoneIndex BoneIndex = MeshBases.GetPose().GetBoneContainer().MakeCompactPoseIndex(MeshBoneIndex);
777   Объявляет — FVector RotAxis;
778   Объявляет — float RotAngle;
779   Вызывает InCSRotator.Quaternion().ToAxisAndAngle(RotAxis, RotAngle)
781   Выбор ветви — switch (Space)
784     Ветка BCS_WorldSpace
785     Ветка BCS_ComponentSpace
787       Записывает в OutQuat значение InCSRotator.Quaternion()
788       Выходит из ближайшего цикла или switch — break;
790     Ветка BCS_ParentBoneSpace
792       Объявляет — const FCompactPoseBoneIndex ParentIndex = MeshBases.GetPose().GetParentBoneIndex(BoneIndex);
793       Если (ParentIndex != INDEX_NONE)
795         Объявляет — const FTransform& ParentTM = MeshBases.GetComponentSpaceTransform(ParentIndex);
796         Объявляет — FTransform InverseParentTM = ParentTM.Inverse();
798         Объявляет — FVector4 BoneSpaceAxis = InverseParentTM.TransformVector(RotAxis);
799         Объявляет — FQuat DeltaQuat(BoneSpaceAxis, RotAngle);
800         Вызывает DeltaQuat.Normalize()
801         Записывает в OutQuat значение DeltaQuat
804       Выходит из ближайшего цикла или switch — break;
806     Ветка BCS_BoneSpace
808       Объявляет — const FTransform& BoneTM = MeshBases.GetComponentSpaceTransform(BoneIndex);
809       Объявляет — FTransform InverseBoneTM = BoneTM.Inverse();
810       Объявляет — FVector4 BoneSpaceAxis = InverseBoneTM.TransformVector(RotAxis);
812       Объявляет — FQuat DeltaQuat(BoneSpaceAxis, RotAngle);
813       Вызывает DeltaQuat.Normalize()
814       Записывает в OutQuat значение DeltaQuat
816       Выходит из ближайшего цикла или switch — break;
820 Возвращает OutQuat
```

<a id="sym-998954"></a>

## FAnimNodeEditMode::ConvertWidgetLocation

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 823 · function

```
FVector FAnimNodeEditMode::ConvertWidgetLocation(const USkeletalMeshComponent * InSkelComp,FCSPose<FCompactHeapPose> & InMeshBases,const FBoneSocketTarget & Target,const FVector & InLocation,const EBoneControlSpace Space)
```

AST · строки 823–877

```
825 Объявляет — FVector WidgetLoc = FVector::ZeroVector;
827 Выбор ветви — switch (Space)
830   Ветка BCS_WorldSpace
831   Ветка BCS_ComponentSpace
834     Записывает в WidgetLoc значение InLocation
836     Выходит из ближайшего цикла или switch — break;
838   Ветка BCS_ParentBoneSpace
840     Если (InMeshBases.GetPose().IsValid())
842       Объявляет — const FCompactPoseBoneIndex CompactBoneIndex = Target.GetCompactPoseBoneIndex();
844       Если (CompactBoneIndex != INDEX_NONE)
846         Если (ensure(InMeshBases.GetPose().IsValidIndex(CompactBoneIndex)))
848           Объявляет — const FCompactPoseBoneIndex CompactParentIndex = InMeshBases.GetPose().GetParentBoneIndex(CompactBoneIndex);
849           Если (CompactParentIndex != INDEX_NONE)
851             Объявляет — const FTransform& ParentTM = InMeshBases.GetComponentSpaceTransform(CompactParentIndex);
852             Записывает в WidgetLoc значение ParentTM.TransformPosition(InLocation)
855         Иначе
857           Вызывает UE_LOGF(LogAnimation, Warning, "Using socket(%d), Socket name(%ls), Bone name(%ls)", Target.bUseSocket, *Target.SocketReference.SocketName.ToString(), *Target.BoneReference.BoneName.ToString())
863     Выходит из ближайшего цикла или switch — break;
865   Ветка BCS_BoneSpace
867     Если (InMeshBases.GetPose().IsValid())
869       Объявляет — FTransform BoneTM = Target.GetTargetTransform(FVector::ZeroVector, InMeshBases, InSkelComp->GetComponentToWorld());
870       Записывает в WidgetLoc значение BoneTM.TransformPosition(InLocation)
873     Выходит из ближайшего цикла или switch — break;
876 Возвращает WidgetLoc
```

<a id="sym-998955"></a>

## FAnimNodeEditMode::ConvertWidgetLocation

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 878 · function

```
FVector FAnimNodeEditMode::ConvertWidgetLocation(const USkeletalMeshComponent * SkelComp,FCSPose<FCompactHeapPose> & MeshBases,const FName & BoneName,const FVector & Location,const EBoneControlSpace Space)
```

AST · строки 878–936

```
880 Объявляет — FVector WidgetLoc = FVector::ZeroVector;
882 Объявляет — auto GetCompactBoneIndex = [](const USkeletalMeshComponent* InSkelComp, FCSPose<FCompactHeapPose>& InMeshBases, const FName& InBoneName) { if (InMeshBases.GetPose().IsValid()) { USkeleton* Skeleton = InSkelComp->GetSkeletalMeshAsset()->GetSkeleton(); const int32 MeshBoneIndex = InSkelComp->GetBoneIndex(InBoneName); if (MeshBoneIndex != INDEX_NONE) { return InMeshBases.GetPose().GetBoneContainer().MakeCompactPoseIndex(FMeshPoseBoneIndex(MeshBoneIndex)); } } return FCompactPoseBoneIndex(INDEX_NONE); };
897 Выбор ветви — switch (Space)
900   Ветка BCS_WorldSpace
901   Ветка BCS_ComponentSpace
904     Записывает в WidgetLoc значение Location
906     Выходит из ближайшего цикла или switch — break;
908   Ветка BCS_ParentBoneSpace
910     Объявляет — const FCompactPoseBoneIndex CompactBoneIndex = GetCompactBoneIndex(SkelComp, MeshBases, BoneName);
911     Если (CompactBoneIndex != INDEX_NONE)
913       Объявляет — const FCompactPoseBoneIndex CompactParentIndex = MeshBases.GetPose().GetParentBoneIndex(CompactBoneIndex);
914       Если (CompactParentIndex != INDEX_NONE)
916         Объявляет — const FTransform& ParentTM = MeshBases.GetComponentSpaceTransform(CompactParentIndex);
917         Записывает в WidgetLoc значение ParentTM.TransformPosition(Location)
921     Выходит из ближайшего цикла или switch — break;
923   Ветка BCS_BoneSpace
925     Объявляет — const FCompactPoseBoneIndex CompactBoneIndex = GetCompactBoneIndex(SkelComp, MeshBases, BoneName);
926     Если (CompactBoneIndex != INDEX_NONE)
928       Объявляет — const FTransform& BoneTM = MeshBases.GetComponentSpaceTransform(CompactBoneIndex);
929       Записывает в WidgetLoc значение BoneTM.TransformPosition(Location)
932     Выходит из ближайшего цикла или switch — break;
935 Возвращает WidgetLoc
```

<a id="sym-998956"></a>

## FAnimNodeEditMode::ConvertWidgetLocation::__anonb4e199df0202

Source/Editor/AnimGraph/Private/EditModes/AnimNodeEditMode.cpp, строка 883 · function

```
FAnimNodeEditMode::ConvertWidgetLocation::__anonb4e199df0202(const USkeletalMeshComponent* InSkelComp, FCSPose<FCompactHeapPose>& InMeshBases, const FName& InBoneName)
```

Лямбда AST · строки 883–895

```
882 Захват лямбды — []
884 Если (InMeshBases.GetPose().IsValid())
886   Объявляет — USkeleton* Skeleton = InSkelComp->GetSkeletalMeshAsset()->GetSkeleton();
887   Объявляет — const int32 MeshBoneIndex = InSkelComp->GetBoneIndex(InBoneName);
888   Если (MeshBoneIndex != INDEX_NONE)
890     Возвращает InMeshBases.GetPose().GetBoneContainer().MakeCompactPoseIndex(FMeshPoseBoneIndex(MeshBoneIndex))
894 Возвращает FCompactPoseBoneIndex(INDEX_NONE)
```

<a id="sym-998957"></a>

## FCCDIKEditMode::EnterMode

Source/Editor/AnimGraph/Private/EditModes/CCDIKEditMode.cpp, строка 9 · function

```
void FCCDIKEditMode::EnterMode(class UAnimGraphNode_Base * InEditorNode,struct FAnimNode_Base * InRuntimeNode)
```

AST · строки 9–15

```
11 Записывает в RuntimeNode значение static_cast<FAnimNode_CCDIK*>(InRuntimeNode)
12 Записывает в GraphNode значение CastChecked<UAnimGraphNode_CCDIK>(InEditorNode)
14 Вызывает FAnimNodeEditMode::EnterMode(InEditorNode, InRuntimeNode)
```

<a id="sym-998958"></a>

## FCCDIKEditMode::ExitMode

Source/Editor/AnimGraph/Private/EditModes/CCDIKEditMode.cpp, строка 17 · function

```
void FCCDIKEditMode::ExitMode()
```

AST · строки 17–23

```
19 Записывает в RuntimeNode значение nullptr
20 Записывает в GraphNode значение nullptr
22 Вызывает FAnimNodeEditMode::ExitMode()
```

<a id="sym-998959"></a>

## FCCDIKEditMode::GetWidgetLocation

Source/Editor/AnimGraph/Private/EditModes/CCDIKEditMode.cpp, строка 25 · function

```
FVector FCCDIKEditMode::GetWidgetLocation() const
```

AST · строки 25–33

```
27 Объявляет — EBoneControlSpace Space = RuntimeNode->EffectorLocationSpace;
28 Объявляет — FVector Location = RuntimeNode->EffectorLocation;
29 Объявляет — FBoneSocketTarget Target = RuntimeNode->EffectorTarget;
31 Объявляет — USkeletalMeshComponent* SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
32 Возвращает ConvertWidgetLocation(SkelComp, RuntimeNode->ForwardedPose, Target, Location, Space)
```

<a id="sym-998960"></a>

## FCCDIKEditMode::GetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/CCDIKEditMode.cpp, строка 35 · function

```
UE::Widget::EWidgetMode FCCDIKEditMode::GetWidgetMode() const
```

AST · строки 35–47

```
37 Объявляет — USkeletalMeshComponent* SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
38 Объявляет — int32 TipBoneIndex = SkelComp->GetBoneIndex(RuntimeNode->TipBone.BoneName);
39 Объявляет — int32 RootBoneIndex = SkelComp->GetBoneIndex(RuntimeNode->RootBone.BoneName);
41 Если (TipBoneIndex!= INDEX_NONE && RootBoneIndex != INDEX_NONE)
43   Возвращает UE::Widget::WM_Translate
46 Возвращает UE::Widget::WM_None
```

<a id="sym-998961"></a>

## FCCDIKEditMode::UsesTransformWidget

Source/Editor/AnimGraph/Private/EditModes/CCDIKEditMode.cpp, строка 49 · function

```
bool FCCDIKEditMode::UsesTransformWidget(UE::Widget::EWidgetMode InWidgetMode) const
```

Результат определяет оператор == для левого операнда InWidgetMode и правого операнда UE::Widget::WM_Translate.

AST · строки 49–52

```
51 Возвращает InWidgetMode == UE::Widget::WM_Translate
```

<a id="sym-998962"></a>

## FCCDIKEditMode::DoTranslation

Source/Editor/AnimGraph/Private/EditModes/CCDIKEditMode.cpp, строка 54 · function

```
void FCCDIKEditMode::DoTranslation(FVector & InTranslation)
```

AST · строки 54–63

```
56 Объявляет — USkeletalMeshComponent* SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
58 Объявляет — FVector Offset = ConvertCSVectorToBoneSpace(SkelComp, InTranslation, RuntimeNode->ForwardedPose, RuntimeNode->EffectorTarget, GraphNode->Node.EffectorLocationSpace);
60 Обновляет RuntimeNode->EffectorLocation операцией += с Offset
61 Записывает в GraphNode->Node.EffectorLocation значение RuntimeNode->EffectorLocation
62 Вызывает GraphNode->SetDefaultValue(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_CCDIK, EffectorLocation), RuntimeNode->EffectorLocation)
```

<a id="sym-998963"></a>

## FCCDIKEditMode::Render

Source/Editor/AnimGraph/Private/EditModes/CCDIKEditMode.cpp, строка 65 · function

```
void FCCDIKEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 65–84

```
67 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
69   Если (RuntimeNode && RuntimeNode->DebugLines.Num() > 0)
71     Объявляет — USkeletalMeshComponent* SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
72     Объявляет — FTransform CompToWorld = SkelComp->GetComponentToWorld();
75     Цикл — for (int32 Index = 1; Index < RuntimeNode->DebugLines.Num(); ++Index)
77       Объявляет — FVector Start = CompToWorld.TransformPosition(RuntimeNode->DebugLines[Index - 1]);
78       Объявляет — FVector End = CompToWorld.TransformPosition(RuntimeNode->DebugLines[Index]);
80       Вызывает PDI->DrawLine(Start, End, FLinearColor::Red, SDPG_Foreground)
```

<a id="sym-998964"></a>

## FCCDIKEditMode::EnterMode

Source/Editor/AnimGraph/Private/EditModes/CCDIKEditMode.h, строка 17 · prototype

```
void FCCDIKEditMode::EnterMode(class UAnimGraphNode_Base * InEditorNode,struct FAnimNode_Base * InRuntimeNode)
```

[Разбор связанной реализации](symbols-0999.md#sym-998957)

Комментарий исходника

```
IAnimNodeEditMode interface
```

<a id="sym-998965"></a>

## FCCDIKEditMode::ExitMode

Source/Editor/AnimGraph/Private/EditModes/CCDIKEditMode.h, строка 18 · prototype

```
void FCCDIKEditMode::ExitMode()
```

[Разбор связанной реализации](symbols-0999.md#sym-998958)

<a id="sym-998966"></a>

## FCCDIKEditMode::GetWidgetLocation

Source/Editor/AnimGraph/Private/EditModes/CCDIKEditMode.h, строка 19 · prototype

```
FVector FCCDIKEditMode::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-0999.md#sym-998959)

<a id="sym-998967"></a>

## FCCDIKEditMode::GetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/CCDIKEditMode.h, строка 20 · prototype

```
UE::Widget::EWidgetMode FCCDIKEditMode::GetWidgetMode() const
```

[Разбор связанной реализации](symbols-0999.md#sym-998960)

<a id="sym-998968"></a>

## FCCDIKEditMode::UsesTransformWidget

Source/Editor/AnimGraph/Private/EditModes/CCDIKEditMode.h, строка 21 · prototype

```
bool FCCDIKEditMode::UsesTransformWidget(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-0999.md#sym-998961)

<a id="sym-998969"></a>

## FCCDIKEditMode::DoTranslation

Source/Editor/AnimGraph/Private/EditModes/CCDIKEditMode.h, строка 22 · prototype

```
void FCCDIKEditMode::DoTranslation(FVector & InTranslation)
```

[Разбор связанной реализации](symbols-0999.md#sym-998962)

<a id="sym-998970"></a>

## FCCDIKEditMode::Render

Source/Editor/AnimGraph/Private/EditModes/CCDIKEditMode.h, строка 23 · prototype

```
void FCCDIKEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0999.md#sym-998963)

<a id="sym-998971"></a>

## FConstraintEditMode::FConstraintEditMode

Source/Editor/AnimGraph/Private/EditModes/ConstraintEditMode.cpp, строка 10 · function

```
FConstraintEditMode::FConstraintEditMode()
```

Выполняет присваивание CurWidgetMode из UE::Widget::WM_Rotate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в CurWidgetMode значение UE::Widget::WM_Rotate
```

<a id="sym-998972"></a>

## FConstraintEditMode::EnterMode

Source/Editor/AnimGraph/Private/EditModes/ConstraintEditMode.cpp, строка 15 · function

```
void FConstraintEditMode::EnterMode(class UAnimGraphNode_Base * InEditorNode,struct FAnimNode_Base * InRuntimeNode)
```

AST · строки 15–21

```
17 Записывает в RuntimeNode значение static_cast<FAnimNode_Constraint*>(InRuntimeNode)
18 Записывает в GraphNode значение CastChecked<UAnimGraphNode_Constraint>(InEditorNode)
20 Вызывает FAnimNodeEditMode::EnterMode(InEditorNode, InRuntimeNode)
```

<a id="sym-998973"></a>

## FConstraintEditMode::ExitMode

Source/Editor/AnimGraph/Private/EditModes/ConstraintEditMode.cpp, строка 23 · function

```
void FConstraintEditMode::ExitMode()
```

AST · строки 23–29

```
25 Записывает в RuntimeNode значение nullptr
26 Записывает в GraphNode значение nullptr
28 Вызывает FAnimNodeEditMode::ExitMode()
```

<a id="sym-998974"></a>

## FConstraintEditMode::FConstraintEditMode

Source/Editor/AnimGraph/Private/EditModes/ConstraintEditMode.h, строка 11 · prototype

```
FConstraintEditMode::FConstraintEditMode()
```

[Разбор связанной реализации](symbols-0999.md#sym-998971)

<a id="sym-998975"></a>

## FConstraintEditMode::EnterMode

Source/Editor/AnimGraph/Private/EditModes/ConstraintEditMode.h, строка 14 · prototype

```
void FConstraintEditMode::EnterMode(class UAnimGraphNode_Base * InEditorNode,struct FAnimNode_Base * InRuntimeNode)
```

[Разбор связанной реализации](symbols-0999.md#sym-998972)

Комментарий исходника

```
IAnimNodeEditMode interface
```

<a id="sym-998976"></a>

## FConstraintEditMode::ExitMode

Source/Editor/AnimGraph/Private/EditModes/ConstraintEditMode.h, строка 15 · prototype

```
void FConstraintEditMode::ExitMode()
```

[Разбор связанной реализации](symbols-0999.md#sym-998973)

<a id="sym-998977"></a>

## FFabrikEditMode::EnterMode

Source/Editor/AnimGraph/Private/EditModes/FabrikEditMode.cpp, строка 19 · function

```
void FFabrikEditMode::EnterMode(class UAnimGraphNode_Base * InEditorNode,struct FAnimNode_Base * InRuntimeNode)
```

AST · строки 19–25

```
21 Записывает в RuntimeNode значение static_cast<FAnimNode_Fabrik*>(InRuntimeNode)
22 Записывает в GraphNode значение CastChecked<UAnimGraphNode_Fabrik>(InEditorNode)
24 Вызывает FAnimNodeEditMode::EnterMode(InEditorNode, InRuntimeNode)
```

<a id="sym-998978"></a>

## FFabrikEditMode::ExitMode

Source/Editor/AnimGraph/Private/EditModes/FabrikEditMode.cpp, строка 27 · function

```
void FFabrikEditMode::ExitMode()
```

AST · строки 27–33

```
29 Записывает в RuntimeNode значение nullptr
30 Записывает в GraphNode значение nullptr
32 Вызывает FAnimNodeEditMode::ExitMode()
```

<a id="sym-998979"></a>

## FFabrikEditMode::GetWidgetLocation

Source/Editor/AnimGraph/Private/EditModes/FabrikEditMode.cpp, строка 35 · function

```
FVector FFabrikEditMode::GetWidgetLocation() const
```

AST · строки 35–44

```
37 Объявляет — USkeletalMeshComponent* SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
39 Объявляет — FBoneSocketTarget& Target = RuntimeNode->EffectorTarget;
40 Объявляет — FVector Location = RuntimeNode->EffectorTransform.GetLocation();
41 Объявляет — EBoneControlSpace Space = RuntimeNode->EffectorTransformSpace;
42 Объявляет — FVector WidgetLoc = ConvertWidgetLocation(SkelComp, RuntimeNode->ForwardedPose, Target, Location, Space);
43 Возвращает WidgetLoc
```

<a id="sym-998980"></a>

## FFabrikEditMode::GetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/FabrikEditMode.cpp, строка 46 · function

```
UE::Widget::EWidgetMode FFabrikEditMode::GetWidgetMode() const
```

AST · строки 46–50

```
49 Возвращает UE::Widget::WM_Translate
```

<a id="sym-998981"></a>

## FFabrikEditMode::UsesTransformWidget

Source/Editor/AnimGraph/Private/EditModes/FabrikEditMode.cpp, строка 52 · function

```
bool FFabrikEditMode::UsesTransformWidget(UE::Widget::EWidgetMode InWidgetMode) const
```

Результат определяет оператор == для левого операнда InWidgetMode и правого операнда UE::Widget::WM_Translate.

AST · строки 52–55

```
54 Возвращает InWidgetMode == UE::Widget::WM_Translate
```

<a id="sym-998982"></a>

## FFabrikEditMode::DoTranslation

Source/Editor/AnimGraph/Private/EditModes/FabrikEditMode.cpp, строка 57 · function

```
void FFabrikEditMode::DoTranslation(FVector & InTranslation)
```

AST · строки 57–64

```
59 Объявляет — USkeletalMeshComponent* SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
60 Объявляет — FVector Offset = ConvertCSVectorToBoneSpace(SkelComp, InTranslation, RuntimeNode->ForwardedPose, RuntimeNode->EffectorTarget, RuntimeNode->EffectorTransformSpace);
62 Вызывает RuntimeNode->EffectorTransform.AddToTranslation(Offset)
63 Вызывает GraphNode->Node.EffectorTransform.SetTranslation(RuntimeNode->EffectorTransform.GetTranslation())
```

<a id="sym-998983"></a>

## FFabrikEditMode::EnterMode

Source/Editor/AnimGraph/Private/EditModes/FabrikEditMode.h, строка 13 · prototype

```
void FFabrikEditMode::EnterMode(class UAnimGraphNode_Base * InEditorNode,struct FAnimNode_Base * InRuntimeNode)
```

[Разбор связанной реализации](symbols-0999.md#sym-998977)

Комментарий исходника

```
IAnimNodeEditMode interface
```

<a id="sym-998984"></a>

## FFabrikEditMode::ExitMode

Source/Editor/AnimGraph/Private/EditModes/FabrikEditMode.h, строка 14 · prototype

```
void FFabrikEditMode::ExitMode()
```

[Разбор связанной реализации](symbols-0999.md#sym-998978)

<a id="sym-998985"></a>

## FFabrikEditMode::GetWidgetLocation

Source/Editor/AnimGraph/Private/EditModes/FabrikEditMode.h, строка 15 · prototype

```
FVector FFabrikEditMode::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-0999.md#sym-998979)

<a id="sym-998986"></a>

## FFabrikEditMode::GetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/FabrikEditMode.h, строка 16 · prototype

```
UE::Widget::EWidgetMode FFabrikEditMode::GetWidgetMode() const
```

[Разбор связанной реализации](symbols-0999.md#sym-998980)

<a id="sym-998987"></a>

## FFabrikEditMode::UsesTransformWidget

Source/Editor/AnimGraph/Private/EditModes/FabrikEditMode.h, строка 17 · prototype

```
bool FFabrikEditMode::UsesTransformWidget(UE::Widget::EWidgetMode InWidgetMode) const
```

[Разбор связанной реализации](symbols-0999.md#sym-998981)

<a id="sym-998988"></a>

## FFabrikEditMode::DoTranslation

Source/Editor/AnimGraph/Private/EditModes/FabrikEditMode.h, строка 18 · prototype

```
void FFabrikEditMode::DoTranslation(FVector & InTranslation)
```

[Разбор связанной реализации](symbols-0999.md#sym-998982)

<a id="sym-998989"></a>

## FLookAtEditMode::EnterMode

Source/Editor/AnimGraph/Private/EditModes/LookAtEditMode.cpp, строка 18 · function

```
void FLookAtEditMode::EnterMode(class UAnimGraphNode_Base * InEditorNode,struct FAnimNode_Base * InRuntimeNode)
```

AST · строки 18–24

```
20 Записывает в RuntimeNode значение static_cast<FAnimNode_LookAt*>(InRuntimeNode)
21 Записывает в GraphNode значение CastChecked<UAnimGraphNode_LookAt>(InEditorNode)
23 Вызывает FAnimNodeEditMode::EnterMode(InEditorNode, InRuntimeNode)
```

<a id="sym-998990"></a>

## FLookAtEditMode::ExitMode

Source/Editor/AnimGraph/Private/EditModes/LookAtEditMode.cpp, строка 26 · function

```
void FLookAtEditMode::ExitMode()
```

AST · строки 26–32

```
28 Записывает в RuntimeNode значение nullptr
29 Записывает в GraphNode значение nullptr
31 Вызывает FAnimNodeEditMode::ExitMode()
```

<a id="sym-998991"></a>

## FLookAtEditMode::GetWidgetLocation

Source/Editor/AnimGraph/Private/EditModes/LookAtEditMode.cpp, строка 34 · function

```
FVector FLookAtEditMode::GetWidgetLocation() const
```

AST · строки 34–40

```
36 Объявляет — USkeletalMeshComponent* SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
37 Объявляет — EBoneControlSpace Space = RuntimeNode->LookAtTarget.HasTargetSetup() ? BCS_BoneSpace : BCS_ComponentSpace;
39 Возвращает ConvertWidgetLocation(SkelComp, RuntimeNode->ForwardedPose, RuntimeNode->LookAtTarget, RuntimeNode->LookAtLocation, Space)
```

<a id="sym-998992"></a>

## FLookAtEditMode::GetWidgetCoordinateSystem

Source/Editor/AnimGraph/Private/EditModes/LookAtEditMode.cpp, строка 42 · function

```
ECoordSystem FLookAtEditMode::GetWidgetCoordinateSystem() const
```

AST · строки 42–45

```
44 Возвращает RuntimeNode->LookAtTarget.HasTargetSetup() ? COORD_Local : COORD_World
```

<a id="sym-998993"></a>

## FLookAtEditMode::GetWidgetMode

Source/Editor/AnimGraph/Private/EditModes/LookAtEditMode.cpp, строка 47 · function

```
UE::Widget::EWidgetMode FLookAtEditMode::GetWidgetMode() const
```

AST · строки 47–50

```
49 Возвращает UE::Widget::WM_Translate
```

<a id="sym-998994"></a>

## FLookAtEditMode::UsesTransformWidget

Source/Editor/AnimGraph/Private/EditModes/LookAtEditMode.cpp, строка 52 · function

```
bool FLookAtEditMode::UsesTransformWidget(UE::Widget::EWidgetMode InWidgetMode) const
```

Результат определяет оператор == для левого операнда InWidgetMode и правого операнда UE::Widget::WM_Translate.

AST · строки 52–55

```
54 Возвращает InWidgetMode == UE::Widget::WM_Translate
```

<a id="sym-998995"></a>

## FLookAtEditMode::GetSelectedBone

Source/Editor/AnimGraph/Private/EditModes/LookAtEditMode.cpp, строка 57 · function

```
FName FLookAtEditMode::GetSelectedBone() const
```

Возвращает результат RuntimeNode->LookAtTarget.GetTargetSetup без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает RuntimeNode->LookAtTarget.GetTargetSetup()
```

<a id="sym-998996"></a>

## FLookAtEditMode::ShouldDrawWidget

Source/Editor/AnimGraph/Private/EditModes/LookAtEditMode.cpp, строка 62 · function

```
bool FLookAtEditMode::ShouldDrawWidget() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–65

```
64 Возвращает true
```

<a id="sym-998997"></a>

## FLookAtEditMode::DoTranslation

Source/Editor/AnimGraph/Private/EditModes/LookAtEditMode.cpp, строка 67 · function

```
void FLookAtEditMode::DoTranslation(FVector & InTranslation)
```

AST · строки 67–77

```
69 Объявляет — USkeletalMeshComponent* SkelComp = GetAnimPreviewScene().GetPreviewMeshComponent();
70 Объявляет — EBoneControlSpace Space = RuntimeNode->LookAtTarget.HasTargetSetup() ? BCS_BoneSpace : BCS_ComponentSpace;
71 Объявляет — FVector Offset = ConvertCSVectorToBoneSpace(SkelComp, InTranslation, RuntimeNode->ForwardedPose, RuntimeNode->LookAtTarget, Space);
73 Обновляет RuntimeNode->LookAtLocation операцией += с Offset
75 Записывает в GraphNode->Node.LookAtLocation значение RuntimeNode->LookAtLocation
76 Вызывает GraphNode->SetDefaultValue(GET_MEMBER_NAME_STRING_CHECKED(FAnimNode_LookAt, LookAtLocation), RuntimeNode->LookAtLocation)
```

<a id="sym-998998"></a>

## FLookAtEditMode::EnterMode

Source/Editor/AnimGraph/Private/EditModes/LookAtEditMode.h, строка 14 · prototype

```
void FLookAtEditMode::EnterMode(class UAnimGraphNode_Base * InEditorNode,struct FAnimNode_Base * InRuntimeNode)
```

[Разбор связанной реализации](symbols-0999.md#sym-998989)

Комментарий исходника

```
IAnimNodeEditMode interface
```

<a id="sym-998999"></a>

## FLookAtEditMode::ExitMode

Source/Editor/AnimGraph/Private/EditModes/LookAtEditMode.h, строка 15 · prototype

```
void FLookAtEditMode::ExitMode()
```

[Разбор связанной реализации](symbols-0999.md#sym-998990)

<a id="sym-999000"></a>

## FLookAtEditMode::GetWidgetLocation

Source/Editor/AnimGraph/Private/EditModes/LookAtEditMode.h, строка 16 · prototype

```
FVector FLookAtEditMode::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-0999.md#sym-998991)

