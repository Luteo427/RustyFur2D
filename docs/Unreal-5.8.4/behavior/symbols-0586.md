# Записи 585001–586000

[По модулям](README.md) · [Предыдущий том](symbols-0585.md) · [Следующий том](symbols-0587.md)

<a id="sym-585001"></a>

## FPCGEditorStyle::Unregister

Plugins/PCG/Source/PCGEditor/Private/PCGEditorStyle.h, строка 11 · prototype

```
void FPCGEditorStyle::Unregister()
```

[Разбор связанной реализации](symbols-0585.md#sym-584997)

<a id="sym-585002"></a>

## FPCGEditorStyle::Get

Plugins/PCG/Source/PCGEditor/Private/PCGEditorStyle.h, строка 13 · prototype

```
const FPCGEditorStyle & FPCGEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0585.md#sym-584999)

<a id="sym-585003"></a>

## FPCGEditorStyle::FPCGEditorStyle

Plugins/PCG/Source/PCGEditor/Private/PCGEditorStyle.h, строка 16 · prototype

```
FPCGEditorStyle::FPCGEditorStyle()
```

[Разбор связанной реализации](symbols-0585.md#sym-584998)

<a id="sym-585004"></a>

## FPCGGenericTabFactory::FPCGGenericTabFactory

Plugins/PCG/Source/PCGEditor/Private/PCGEditorTabFactories.cpp, строка 16 · function

```
FPCGGenericTabFactory::FPCGGenericTabFactory(const FPCGGenericTabFactoryParams & InParams)
```

AST · строки 16–44

```
17 Инициализирует — : FWorkflowTabFactory(InParams.Id, InParams.Editor)
19 Вызывает EnableTabPadding()
21 Записывает в CreateTabBodyFunc значение InParams.CreateTabBodyFunc
22 Вызывает check(CreateTabBodyFunc.IsSet())
24 Записывает в OnTabClosedDelegate значение InParams.OnTabClosed
26 Записывает в bIsSingleton значение InParams.bSingleton
28 Если (InParams.Label.IsSet())
30   Записывает в TabLabel значение InParams.Label.GetValue()
33 Если (InParams.Icon.IsSet())
35   Записывает в TabIcon значение InParams.Icon.GetValue()
38 Если (InParams.Role.IsSet())
40   Записывает в TabRole значение InParams.Role.GetValue()
43 Записывает в Group значение InParams.Group
```

<a id="sym-585005"></a>

## FPCGGenericTabFactory::SpawnTab

Plugins/PCG/Source/PCGEditor/Private/PCGEditorTabFactories.cpp, строка 46 · function

```
TSharedRef<SDockTab> FPCGGenericTabFactory::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 46–56

```
48 Объявляет — TSharedRef<SDockTab> Tab = FWorkflowTabFactory::SpawnTab(Info);
50 Если (OnTabClosedDelegate.IsBound())
52   Вызывает Tab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateSP(this, &FPCGGenericTabFactory::OnTabClosed))
55 Возвращает Tab
```

<a id="sym-585006"></a>

## FPCGGenericTabFactory::CreateTabBody

Plugins/PCG/Source/PCGEditor/Private/PCGEditorTabFactories.cpp, строка 58 · function

```
TSharedRef<SWidget> FPCGGenericTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат CreateTabBodyFunc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает CreateTabBodyFunc()
```

<a id="sym-585007"></a>

## FPCGGenericTabFactory::OnTabClosed

Plugins/PCG/Source/PCGEditor/Private/PCGEditorTabFactories.cpp, строка 63 · function

```
void FPCGGenericTabFactory::OnTabClosed(TSharedRef<SDockTab> DockTab) const
```

AST · строки 63–66

```
65 Вызывает OnTabClosedDelegate.ExecuteIfBound(GetIdentifier())
```

<a id="sym-585008"></a>

## FPCGGraphEditorDocumentTabFactory::FPCGGraphEditorDocumentTabFactory

Plugins/PCG/Source/PCGEditor/Private/PCGEditorTabFactories.cpp, строка 68 · function

```
FPCGGraphEditorDocumentTabFactory::FPCGGraphEditorDocumentTabFactory(TSharedPtr<class FPCGEditor> InEditorPtr,FOnCreateGraphEditorWidget InCreateGraphEditorWidgetCallback)
```

AST · строки 68–72

```
69 Инициализирует — : FDocumentTabFactoryForObjects<UPCGEditorGraph>(PCGEditorTabs::GraphEditorID, InEditorPtr) , OnCreateGraphEditorWidget(InCreateGraphEditorWidgetCallback)
71 Пустое тело функции.
```

<a id="sym-585009"></a>

## FPCGGraphEditorDocumentTabFactory::GetPCGEditor

Plugins/PCG/Source/PCGEditor/Private/PCGEditorTabFactories.cpp, строка 74 · function

```
TSharedPtr<FPCGEditor> FPCGGraphEditorDocumentTabFactory::GetPCGEditor() const
```

AST · строки 74–77

```
76 Возвращает StaticCastSharedPtr<FPCGEditor>(HostingApp.Pin())
```

<a id="sym-585010"></a>

## FPCGGraphEditorDocumentTabFactory::OnTabActivated

Plugins/PCG/Source/PCGEditor/Private/PCGEditorTabFactories.cpp, строка 79 · function

```
void FPCGGraphEditorDocumentTabFactory::OnTabActivated(TSharedPtr<SDockTab> InTab) const
```

AST · строки 79–83

```
81 Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(InTab->GetContent());
82 Вызывает GetPCGEditor()->OnGraphEditorFocused(GraphEditor)
```

<a id="sym-585011"></a>

## FPCGGraphEditorDocumentTabFactory::OnTabBackgrounded

Plugins/PCG/Source/PCGEditor/Private/PCGEditorTabFactories.cpp, строка 85 · function

```
void FPCGGraphEditorDocumentTabFactory::OnTabBackgrounded(TSharedPtr<SDockTab> InTab) const
```

AST · строки 85–89

```
87 Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(InTab->GetContent());
88 Вызывает GetPCGEditor()->OnGraphEditorBackgrounded(GraphEditor)
```

<a id="sym-585012"></a>

## FPCGGraphEditorDocumentTabFactory::OnTabRefreshed

Plugins/PCG/Source/PCGEditor/Private/PCGEditorTabFactories.cpp, строка 91 · function

```
void FPCGGraphEditorDocumentTabFactory::OnTabRefreshed(TSharedPtr<SDockTab> InTab) const
```

AST · строки 91–95

```
93 Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(InTab->GetContent());
94 Вызывает GraphEditor->NotifyGraphChanged()
```

<a id="sym-585013"></a>

## FPCGGraphEditorDocumentTabFactory::SaveState

Plugins/PCG/Source/PCGEditor/Private/PCGEditorTabFactories.cpp, строка 97 · function

```
void FPCGGraphEditorDocumentTabFactory::SaveState(TSharedPtr<SDockTab> InTab,TSharedPtr<FTabPayload> InPayload) const
```

AST · строки 97–121

```
99 Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(InTab->GetContent());
101 Объявляет — FVector2f ViewLocation;
102 Объявляет — float ZoomAmount;
103 Вызывает GraphEditor->GetViewLocation(ViewLocation, ZoomAmount)
105 Объявляет — UPCGEditorGraph* EditorGraph = InPayload.IsValid() && InPayload->IsValid() ? FTabPayload_UObject::CastChecked<UPCGEditorGraph>(InPayload) : nullptr;
106 Объявляет — UPCGGraph* Graph = EditorGraph ? EditorGraph->GetPCGGraph() : nullptr;
107 Если (!Graph)
109   Завершает вызов без значения
112 Объявляет — UPCGGraph* OuterGraph = Graph->GetTypedOuter<UPCGGraph>();
113 Объявляет — UPCGGraph* MainGraph = OuterGraph ? OuterGraph : Graph;
115 Если (MainGraph == Graph || MainGraph->ContainsEmbeddedSubgraph(Graph))
117   Вызывает MainGraph->LastEditedDocuments.Add(FPCGGraphDocumentInfo(Graph, ViewLocation, ZoomAmount))
119   Вызывает EditorGraph->SaveState()
```

<a id="sym-585014"></a>

## FPCGGraphEditorDocumentTabFactory::GetTabTitle

Plugins/PCG/Source/PCGEditor/Private/PCGEditorTabFactories.cpp, строка 123 · function

```
FText FPCGGraphEditorDocumentTabFactory::GetTabTitle(TWeakObjectPtr<UPCGEditorGraph> InWeakEditorGraph)
```

AST · строки 123–131

```
125 Если (UPCGEditorGraph* EditorGraph = InWeakEditorGraph.Get())
127   Возвращает EditorGraph->GetDisplayName()
130 Возвращает LOCTEXT("GraphEditorDocumentTabInvalidTitle", "Invalid")
```

<a id="sym-585015"></a>

## FPCGGraphEditorDocumentTabFactory::ConstructTabNameForObject

Plugins/PCG/Source/PCGEditor/Private/PCGEditorTabFactories.cpp, строка 133 · function

```
TAttribute<FText> FPCGGraphEditorDocumentTabFactory::ConstructTabNameForObject(UPCGEditorGraph * InEditorGraph) const
```

AST · строки 133–136

```
135 Возвращает TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&FPCGGraphEditorDocumentTabFactory::GetTabTitle, TWeakObjectPtr<UPCGEditorGraph>(InEditorGraph)))
```

<a id="sym-585016"></a>

## FPCGGraphEditorDocumentTabFactory::CreateTabBodyForObject

Plugins/PCG/Source/PCGEditor/Private/PCGEditorTabFactories.cpp, строка 138 · function

```
TSharedRef<SWidget> FPCGGraphEditorDocumentTabFactory::CreateTabBodyForObject(const FWorkflowTabSpawnInfo & InInfo,UPCGEditorGraph * InEditorGraph) const
```

Возвращает результат OnCreateGraphEditorWidget.Execute с аргументами InInfo.TabInfo, InEditorGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает OnCreateGraphEditorWidget.Execute(InInfo.TabInfo, InEditorGraph)
```

<a id="sym-585017"></a>

## FPCGGraphEditorDocumentTabFactory::GetTabIconForObject

Plugins/PCG/Source/PCGEditor/Private/PCGEditorTabFactories.cpp, строка 143 · function

```
const FSlateBrush * FPCGGraphEditorDocumentTabFactory::GetTabIconForObject(const FWorkflowTabSpawnInfo & InInfo,UPCGEditorGraph * InEditorGraph) const
```

AST · строки 143–146

```
145 Возвращает FPCGEditorStyle::Get().GetBrush("ClassIcon.PCGGraph")
```

<a id="sym-585018"></a>

## FPCGGraphEditorDocumentTabFactory::SupportsObjectType

Plugins/PCG/Source/PCGEditor/Private/PCGEditorTabFactories.cpp, строка 148 · function

```
bool FPCGGraphEditorDocumentTabFactory::SupportsObjectType(UObject * InDocumentID) const
```

AST · строки 148–153

```
150 Объявляет — const UPCGEditorGraph* EditorGraph = Cast<UPCGEditorGraph>(InDocumentID);
152 Возвращает EditorGraph && EditorGraph->GetPCGGraph()
```

<a id="sym-585019"></a>

## PCGEditorUtils::IsAssetPCGBlueprint

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 38 · function

```
bool PCGEditorUtils::IsAssetPCGBlueprint(const FAssetData & InAssetData)
```

AST · строки 38–49

```
40 Если (InAssetData.AssetClassPath != UBlueprint::StaticClass()->GetClassPathName())
42   Возвращает false
45 Объявляет — const FString InNativeParentClassName = InAssetData.GetTagValueRef<FString>(FBlueprintTags::NativeParentClassPath);
46 Объявляет — const UClass* NativeParentClass = !InNativeParentClassName.IsEmpty() ? FSoftClassPath(InNativeParentClassName).ResolveClass() : nullptr;
48 Возвращает NativeParentClass && NativeParentClass->IsChildOf<UPCGBlueprintBaseElement>()
```

<a id="sym-585020"></a>

## PCGEditorUtils::GetParentPackagePathAndUniqueName

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 51 · function

```
void PCGEditorUtils::GetParentPackagePathAndUniqueName(const UObject * OriginalObject,const FString & NewAssetTentativeName,FString & OutPackagePath,FString & OutUniqueName)
```

AST · строки 51–72

```
53 Если (OriginalObject == nullptr)
55   Завершает вызов без значения
58 Объявляет — IAssetTools& AssetTools = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
60 Объявляет — FString PackageRoot, PackagePath, PackageName;
61 Вызывает FPackageName::SplitLongPackageName(OriginalObject->GetPackage()->GetPathName(), PackageRoot, PackagePath, PackageName)
63 Записывает в OutPackagePath значение PackageRoot / PackagePath
65 Если (!FPackageName::IsValidObjectPath(OutPackagePath))
67   Записывает в OutPackagePath значение FPaths::ProjectContentDir()
70 Объявляет — FString DummyPackageName;
71 Вызывает AssetTools.CreateUniqueAssetName(OutPackagePath, NewAssetTentativeName, DummyPackageName, OutUniqueName)
```

<a id="sym-585021"></a>

## PCGEditorUtils::ForEachAssetData

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 74 · function

```
void PCGEditorUtils::ForEachAssetData(const FARFilter & InFilter,TFunctionRef<bool (const FAssetData &)> InFunc)
```

AST · строки 74–88

```
76 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
78 Объявляет — TArray<FAssetData> AssetDataList;
79 Вызывает AssetRegistryModule.Get().GetAssets(InFilter, AssetDataList)
81 Перебор — for (const FAssetData& AssetData : AssetDataList)
83   Если (!InFunc(AssetData))
85     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-585022"></a>

## PCGEditorUtils::ForEachPCGBlueprintAssetData

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 90 · function

```
void PCGEditorUtils::ForEachPCGBlueprintAssetData(TFunctionRef<bool (const FAssetData &)> InFunc)
```

AST · строки 90–113

```
92 Объявляет — FARFilter Filter;
93 Вызывает Filter.ClassPaths.Add(UBlueprint::StaticClass()->GetClassPathName())
94 Записывает в Filter.bRecursiveClasses значение true
96 Объявляет — TSet<FTopLevelAssetPath> NativeBaseClasses;
98 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
101 Вызывает AssetRegistryModule.Get().GetDerivedClassNames({ UPCGBlueprintBaseElement::StaticClass()->GetClassPathName() }, TSet<FTopLevelAssetPath>(), NativeBaseClasses)
102 Вызывает NativeBaseClasses.Add(UPCGBlueprintBaseElement::StaticClass()->GetClassPathName())
105 Вызывает AssetRegistryModule.Get().EnumerateAssets(Filter, [&InFunc, &NativeBaseClasses](const FAssetData& InAssetData) { if(UAssetRegistryHelpers::IsAssetDataBlueprintOfClassSet(InAssetData, NativeBaseClasses)) { InFunc(InAssetData); } return true; })
```

<a id="sym-585023"></a>

## PCGEditorUtils::ForEachPCGBlueprintAssetData::__anonfef1e0fc0102

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 106 · function

```
PCGEditorUtils::ForEachPCGBlueprintAssetData::__anonfef1e0fc0102(const FAssetData& InAssetData)
```

Лямбда AST · строки 106–112

```
105 Захват лямбды — [&InFunc, &NativeBaseClasses]
107 Если (UAssetRegistryHelpers::IsAssetDataBlueprintOfClassSet(InAssetData, NativeBaseClasses))
109   Вызывает InFunc(InAssetData)
111 Возвращает true
```

<a id="sym-585024"></a>

## PCGEditorUtils::ForEachPCGSettingsAssetData

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 115 · function

```
void PCGEditorUtils::ForEachPCGSettingsAssetData(TFunctionRef<bool (const FAssetData &)> InFunc)
```

AST · строки 115–122

```
117 Объявляет — FARFilter Filter;
118 Вызывает Filter.ClassPaths.Add(UPCGSettings::StaticClass()->GetClassPathName())
119 Записывает в Filter.bRecursiveClasses значение true
121 Вызывает ForEachAssetData(Filter, InFunc)
```

<a id="sym-585025"></a>

## PCGEditorUtils::ForEachPCGGraphAssetData

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 124 · function

```
void PCGEditorUtils::ForEachPCGGraphAssetData(TFunctionRef<bool (const FAssetData &)> InFunc)
```

AST · строки 124–131

```
126 Объявляет — FARFilter Filter;
127 Вызывает Filter.ClassPaths.Add(UPCGGraphInterface::StaticClass()->GetClassPathName())
128 Записывает в Filter.bRecursiveClasses значение true
130 Вызывает ForEachAssetData(Filter, InFunc)
```

<a id="sym-585026"></a>

## PCGEditorUtils::ForEachPCGAssetData

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 133 · function

```
void PCGEditorUtils::ForEachPCGAssetData(TFunctionRef<bool (const FAssetData &)> InFunc)
```

AST · строки 133–140

```
135 Объявляет — FARFilter Filter;
136 Вызывает Filter.ClassPaths.Add(UPCGDataAsset::StaticClass()->GetClassPathName())
137 Записывает в Filter.bRecursiveClasses значение true
139 Вызывает ForEachAssetData(Filter, InFunc)
```

<a id="sym-585027"></a>

## PCGEditorUtils::ForcePCGBlueprintVariableVisibility

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 142 · function

```
void PCGEditorUtils::ForcePCGBlueprintVariableVisibility()
```

AST · строки 142–176

```
144 Вызывает ForEachPCGBlueprintAssetData([](const FAssetData& AssetData) { const FString GeneratedClass = AssetData.GetTagValueRef<FString>(FBlueprintTags::GeneratedClassPath); FSoftClassPath BlueprintClassPath = FSoftClassPath(GeneratedClass); TSubclassOf<UPCGBlueprintBaseElement> BlueprintClass = BlueprintClassPath.TryLoadClass<UPCGBlueprintBaseElement>(); if (BlueprintClass) { if (UBlueprint* Blueprint = Cast<UBlueprint>(BlueprintClass->ClassGeneratedBy)) { if (Blueprint->NewVariables.IsEmpty()) { return true; } const bool bHasEditOnInstanceVariables = (Blueprint->NewVariables.FindByPredicate([](const FBPVariableDescription& VarDesc) { return !(VarDesc.PropertyFlags & CPF_DisableEditOnInstance); }) != nullptr); if (!bHasEditOnInstanceVariables) { Blueprint->Modify(); for (FBPVariableDescription& VarDesc : Blueprint->NewVariables) { VarDesc.PropertyFlags &= ~CPF_DisableEditOnInstance; } FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint); FKismetEditorUtilities::CompileBlueprint(Blueprint, EBlueprintCompileOptions::SkipGarbageCollection); } } } return true; })
```

<a id="sym-585028"></a>

## PCGEditorUtils::ForcePCGBlueprintVariableVisibility::__anonfef1e0fc0202

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 145 · function

```
PCGEditorUtils::ForcePCGBlueprintVariableVisibility::__anonfef1e0fc0202(const FAssetData& AssetData)
```

Лямбда AST · строки 145–175

```
144 Захват лямбды — []
146 Объявляет — const FString GeneratedClass = AssetData.GetTagValueRef<FString>(FBlueprintTags::GeneratedClassPath);
147 Объявляет — FSoftClassPath BlueprintClassPath = FSoftClassPath(GeneratedClass);
148 Объявляет — TSubclassOf<UPCGBlueprintBaseElement> BlueprintClass = BlueprintClassPath.TryLoadClass<UPCGBlueprintBaseElement>();
149 Если (BlueprintClass)
151   Если (UBlueprint* Blueprint = Cast<UBlueprint>(BlueprintClass->ClassGeneratedBy))
153     Если (Blueprint->NewVariables.IsEmpty())
155       Возвращает true
158     Объявляет — const bool bHasEditOnInstanceVariables = (Blueprint->NewVariables.FindByPredicate([](const FBPVariableDescription& VarDesc) { return !(VarDesc.PropertyFlags & CPF_DisableEditOnInstance); }) != nullptr);
159     Если (!bHasEditOnInstanceVariables)
161       Вызывает Blueprint->Modify()
163       Перебор — for (FBPVariableDescription& VarDesc : Blueprint->NewVariables)
165         Обновляет VarDesc.PropertyFlags операцией &= с ~CPF_DisableEditOnInstance
168       Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
169       Вызывает FKismetEditorUtilities::CompileBlueprint(Blueprint, EBlueprintCompileOptions::SkipGarbageCollection)
174 Возвращает true
```

<a id="sym-585029"></a>

## PCGEditorUtils::ForcePCGBlueprintVariableVisibility::__anonfef1e0fc0202::__anonfef1e0fc0302

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 158 · function

```
PCGEditorUtils::ForcePCGBlueprintVariableVisibility::__anonfef1e0fc0202::__anonfef1e0fc0302(const FBPVariableDescription& VarDesc)
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — []
158 Возвращает !(VarDesc.PropertyFlags & CPF_DisableEditOnInstance)
```

<a id="sym-585030"></a>

## FFrontendFilter_PCGGraphTemplate::FFrontendFilter_PCGGraphTemplate

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 181 · function

```
FFrontendFilter_PCGGraphTemplate::FFrontendFilter_PCGGraphTemplate(TSharedPtr<FFrontendFilterCategory> FilterCategory,const FString & InCategory)
```

AST · строки 181–193

```
182 Инициализирует — : FFrontendFilter(FilterCategory) , Category(InCategory)
185 Объявляет — TArray<FString> Tokens;
186 Вызывает Category.ParseIntoArray(Tokens, TEXT("|"), true)
188 Объявляет — TArray<FString> DisplayNames;
189 Вызывает Algo::Transform(Tokens, DisplayNames, [](const FString& Token) { return FName::NameToDisplayString(Token, /*bIsBool=*/false); })
191 Объявляет — const FString JoinDelimiter(" | ");
192 Записывает в DisplayName значение FText::FromString(FString::Join(DisplayNames, *JoinDelimiter))
```

<a id="sym-585031"></a>

## FFrontendFilter_PCGGraphTemplate::FFrontendFilter_PCGGraphTemplate::__anonfef1e0fc0402

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 189 · function

```
FFrontendFilter_PCGGraphTemplate::FFrontendFilter_PCGGraphTemplate::__anonfef1e0fc0402(const FString& Token)
```

Лямбда AST · строки 189–189

```
189 Захват лямбды — []
189 Возвращает FName::NameToDisplayString(Token, /*bIsBool=*/false)
```

<a id="sym-585032"></a>

## FFrontendFilter_PCGGraphTemplate::GetName

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 195 · function

```
FString FFrontendFilter_PCGGraphTemplate::GetName() const
```

AST · строки 195–195

```
195 Возвращает Category
```

<a id="sym-585033"></a>

## FFrontendFilter_PCGGraphTemplate::GetDisplayName

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 196 · function

```
FText FFrontendFilter_PCGGraphTemplate::GetDisplayName() const
```

AST · строки 196–196

```
196 Возвращает DisplayName
```

<a id="sym-585034"></a>

## FFrontendFilter_PCGGraphTemplate::GetToolTipText

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 197 · function

```
FText FFrontendFilter_PCGGraphTemplate::GetToolTipText() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает FText()
```

<a id="sym-585035"></a>

## FFrontendFilter_PCGGraphTemplate::GetColor

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 198 · function

```
FLinearColor FFrontendFilter_PCGGraphTemplate::GetColor() const
```

Возвращает результат FLinearColor с аргументами 0.7f, 0.7f, 0.7f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает FLinearColor(0.7f, 0.7f, 0.7f)
```

<a id="sym-585036"></a>

## FFrontendFilter_PCGGraphTemplate::PassesFilter

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 200 · function

```
bool FFrontendFilter_PCGGraphTemplate::PassesFilter(const FContentBrowserItem & InItem) const
```

AST · строки 200–214

```
202 Объявляет — FAssetData AssetData;
203 Если (InItem.Legacy_TryGetAssetData(AssetData))
205   Объявляет — FString AssetCategory = AssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UPCGGraph, Category));
207   Если (!AssetCategory.IsEmpty() && AssetCategory.StartsWith(Category))
209     Возвращает true
213 Возвращает false
```

<a id="sym-585037"></a>

## SPCGSimpleOkCancelWindow::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 224 · function

```
SPCGSimpleOkCancelWindow::SLATE_BEGIN_ARGS(SPCGSimpleOkCancelWindow)
```

AST · строки 224–226

```
225 Пустое тело функции.
```

<a id="sym-585038"></a>

## SPCGSimpleOkCancelWindow::SLATE_ARGUMENT

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 227 · function

```
SPCGSimpleOkCancelWindow::SLATE_ARGUMENT(TOptional<FText>,Title)
```

Границы Ctags · строки 227–238

```
232 Вызывает SWindow::Construct(SWindow::FArguments() .Title(InArgs._Title.Get(LOCTEXT("PCGSimpleOkCancelWindowTitle", "PCG Confirmation Window"))) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(400.0f, 500.0f)) .SupportsMaximize(false) .SupportsMinimize(false))
```

<a id="sym-585039"></a>

## SPCGSimpleOkCancelWindow::OnKeyDown

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 240 · function

```
FReply SPCGSimpleOkCancelWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 240–249

```
242 Объявляет — FReply Reply = SWindow::OnKeyDown(MyGeometry, InKeyEvent);
243 Если (InKeyEvent.GetKey() == EKeys::Escape)
245   Вызывает OnCancel()
248 Возвращает Reply
```

<a id="sym-585040"></a>

## SPCGSimpleOkCancelWindow::OnOk

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 251 · function

```
void SPCGSimpleOkCancelWindow::OnOk()
```

AST · строки 251–255

```
253 Записывает в bProceedWithAction значение true
254 Вызывает RequestDestroyWindow()
```

<a id="sym-585041"></a>

## SPCGSimpleOkCancelWindow::OnCancel

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 256 · function

```
void SPCGSimpleOkCancelWindow::OnCancel()
```

AST · строки 256–260

```
258 Записывает в bProceedWithAction значение false
259 Вызывает RequestDestroyWindow()
```

<a id="sym-585042"></a>

## SPCGSimpleOkCancelWindow::ShouldProceedWithAction

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 262 · function

```
bool SPCGSimpleOkCancelWindow::ShouldProceedWithAction() const
```

AST · строки 262–265

```
264 Возвращает bProceedWithAction
```

<a id="sym-585043"></a>

## PCGEditorUtils::PickGraphTemplate

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 271 · function

```
bool PCGEditorUtils::PickGraphTemplate(FAssetData & OutAssetData,const FText & TitleOverride)
```

AST · строки 271–426

```
273 Объявляет — auto HandleAssetSelected = [&OutAssetData](const FAssetData& InSelectedAsset) { OutAssetData = InSelectedAsset; };
278 Объявляет — FAssetPickerConfig AssetPickerConfig;
279 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateLambda(HandleAssetSelected)
280 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
281 Записывает в AssetPickerConfig.bAllowNullSelection значение false
282 Записывает в AssetPickerConfig.bForceShowEngineContent значение true
283 Записывает в AssetPickerConfig.bForceShowPluginContent значение true
284 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
285 Записывает в AssetPickerConfig.InitialThumbnailSize значение EThumbnailSize::Small
286 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UPCGGraph::StaticClass()->GetClassPathName())
287 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateLambda([](const FAssetData& AssetData) { return !AssetData.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(UPCGGraph, bIsTemplate)); })
292 Объявляет — TSet<FString> CategoryList;
293 Вызывает ForEachPCGGraphAssetData([&CategoryList](const FAssetData& Asset) { if (Asset.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(UPCGGraph, bIsTemplate))) { FString Category = Asset.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UPCGGraph, Category)); if (!Category.IsEmpty()) { CategoryList.Add(MoveTemp(Category)); } } return true; })
306 Объявляет — TSharedPtr<FFrontendFilterCategory> FilterCategory = MakeShared<FFrontendFilterCategory>( LOCTEXT("GraphTemplateCategoryName", "PCG Graph Template Categories"), LOCTEXT("GraphTemplateCategoryName_Tooltip", "Filter templates by categories.") );
311 Перебор — for (const FString& Category : CategoryList)
313   Вызывает AssetPickerConfig.ExtraFrontendFilters.Add(MakeShared<FFrontendFilter_PCGGraphTemplate>(FilterCategory, Category))
317 Записывает в AssetPickerConfig.bUseSectionsForCustomFilterCategories значение true
319 Записывает в AssetPickerConfig.OnExtendAddFilterMenu значение FOnExtendAddFilterMenu::CreateLambda([](UToolMenu* InToolMenu) { // "AssetFilterBarFilterAdvancedAsset" taken from SAssetFilterBar.h PopulateAddFilterMenu() InToolMenu->RemoveSection("AssetFilterBarFilterAdvancedAsset"); InToolMenu->RemoveSection("Other Filters"); })
326 Записывает в AssetPickerConfig.bAddFilterUI значение !CategoryList.IsEmpty()
328 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
329 Объявляет — FText Title = (TitleOverride.IsEmpty() ? LOCTEXT("SelectTemplateDialogTitle", "Initialize from Graph Template...") : TitleOverride);
331 Объявляет — TSharedPtr<SPCGSimpleOkCancelWindow> Dialog = SNew(SPCGSimpleOkCancelWindow) .Title(Title);
335 Объявляет — auto HandleAssetActivated = [HandleAssetSelected, WeakDialog = Dialog.ToWeakPtr()](const TArray<FAssetData>& ActivatedAssets, EAssetTypeActivationMethod::Type ActivationMethod) { if ((ActivationMethod == EAssetTypeActivationMethod::DoubleClicked || ActivationMethod == EAssetTypeActivationMethod::Opened) && ActivatedAssets.Num() == 1 && ActivatedAssets[0].IsValid()) { HandleAssetSelected(ActivatedAssets[0]); if (TSharedPtr<SPCGSimpleOkCancelWindow> PinnedDialog = WeakDialog.Pin()) { PinnedDialog->OnOk(); } } };
348 Записывает в AssetPickerConfig.OnAssetsActivated значение FOnAssetsActivated::CreateLambda(HandleAssetActivated)
350 Вызывает Dialog->SetContent( SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(5.0f) [ SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SButton) .OnClicked_Lambda([&OutAssetData, WeakDialog = Dialog.ToWeakPtr()]() { if (TSharedPtr<SPCGSimpleOkCancelWindow> PinnedDialog = WeakDialog.Pin()) { PinnedDialog->OnOk(); } OutAssetData = FAssetData(); return FReply::Handled(); }) .Text(LOCTEXT("InitializeFromEmptyTemplateButton", "Create empty graph")) ] + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SPrimaryButton) .OnClicked_Lambda([WeakDialog = Dialog.ToWeakPtr()]() { if (TSharedPtr<SPCGSimpleOkCancelWindow> PinnedDialog = WeakDialog.Pin()) { PinnedDialog->OnOk(); } return FReply::Handled(); }) .IsEnabled_Lambda([&OutAssetData]() { return OutAssetData.IsValid(); }) .Text(LOCTEXT("InitializeFromTemplateButton", "Initialize From Template")) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .OnClicked_Lambda([WeakDialog = Dialog.ToWeakPtr()]() { if (TSharedPtr<SPCGSimpleOkCancelWindow> PinnedDialog = WeakDialog.Pin()) { PinnedDialog->OnCancel(); } return FReply::Handled(); }) .Text(LOCTEXT("CancelButton", "Cancel")) ] ])
424 Вызывает FSlateApplication::Get().AddModalWindow(Dialog.ToSharedRef(), FGlobalTabmanager::Get()->GetRootWindow())
425 Возвращает Dialog->ShouldProceedWithAction()
```

<a id="sym-585044"></a>

## PCGEditorUtils::PickGraphTemplate::__anonfef1e0fc0502

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 274 · function

```
PCGEditorUtils::PickGraphTemplate::__anonfef1e0fc0502(const FAssetData& InSelectedAsset)
```

Лямбда AST · строки 274–276

```
273 Захват лямбды — [&OutAssetData]
275 Записывает в OutAssetData значение InSelectedAsset
```

<a id="sym-585045"></a>

## PCGEditorUtils::PickGraphTemplate::__anonfef1e0fc0602

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 288 · function

```
PCGEditorUtils::PickGraphTemplate::__anonfef1e0fc0602(const FAssetData& AssetData)
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — []
289 Возвращает !AssetData.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(UPCGGraph, bIsTemplate))
```

<a id="sym-585046"></a>

## PCGEditorUtils::PickGraphTemplate::__anonfef1e0fc0702

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 294 · function

```
PCGEditorUtils::PickGraphTemplate::__anonfef1e0fc0702(const FAssetData& Asset)
```

Лямбда AST · строки 294–304

```
293 Захват лямбды — [&CategoryList]
295 Если (Asset.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(UPCGGraph, bIsTemplate)))
297   Объявляет — FString Category = Asset.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UPCGGraph, Category));
298   Если (!Category.IsEmpty())
300     Вызывает CategoryList.Add(MoveTemp(Category))
303 Возвращает true
```

<a id="sym-585047"></a>

## PCGEditorUtils::PickGraphTemplate::__anonfef1e0fc0802

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 320 · function

```
PCGEditorUtils::PickGraphTemplate::__anonfef1e0fc0802(UToolMenu* InToolMenu)
```

Лямбда AST · строки 320–324

```
319 Захват лямбды — []
322 Вызывает InToolMenu->RemoveSection("AssetFilterBarFilterAdvancedAsset")
323 Вызывает InToolMenu->RemoveSection("Other Filters")
```

<a id="sym-585048"></a>

## PCGEditorUtils::PickGraphTemplate::__anonfef1e0fc0902

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 336 · function

```
PCGEditorUtils::PickGraphTemplate::__anonfef1e0fc0902(const TArray<FAssetData>& ActivatedAssets, EAssetTypeActivationMethod::Type ActivationMethod)
```

Лямбда AST · строки 336–346

```
335 Захват лямбды — [HandleAssetSelected, WeakDialog = Dialog.ToWeakPtr()]
337 Если ((ActivationMethod == EAssetTypeActivationMethod::DoubleClicked || ActivationMethod == EAssetTypeActivationMethod::Opened) && ActivatedAssets.Num() == 1 && ActivatedAssets[0].IsValid())
339   Вызывает HandleAssetSelected(ActivatedAssets[0])
341   Если (TSharedPtr<SPCGSimpleOkCancelWindow> PinnedDialog = WeakDialog.Pin())
343     Вызывает PinnedDialog->OnOk()
```

<a id="sym-585049"></a>

## PCGEditorUtils::PickGraphTemplate::__anonfef1e0fc0a02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 373 · function

```
PCGEditorUtils::PickGraphTemplate::__anonfef1e0fc0a02()
```

Лямбда AST · строки 373–381

```
372 Захват лямбды — [&OutAssetData, WeakDialog = Dialog.ToWeakPtr()]
374 Если (TSharedPtr<SPCGSimpleOkCancelWindow> PinnedDialog = WeakDialog.Pin())
376   Вызывает PinnedDialog->OnOk()
379 Записывает в OutAssetData значение FAssetData()
380 Возвращает FReply::Handled()
```

<a id="sym-585050"></a>

## PCGEditorUtils::PickGraphTemplate::__anonfef1e0fc0b02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 393 · function

```
PCGEditorUtils::PickGraphTemplate::__anonfef1e0fc0b02()
```

Лямбда AST · строки 393–400

```
392 Захват лямбды — [WeakDialog = Dialog.ToWeakPtr()]
394 Если (TSharedPtr<SPCGSimpleOkCancelWindow> PinnedDialog = WeakDialog.Pin())
396   Вызывает PinnedDialog->OnOk()
399 Возвращает FReply::Handled()
```

<a id="sym-585051"></a>

## PCGEditorUtils::PickGraphTemplate::__anonfef1e0fc0c02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 402 · function

```
PCGEditorUtils::PickGraphTemplate::__anonfef1e0fc0c02()
```

Лямбда AST · строки 402–404

```
401 Захват лямбды — [&OutAssetData]
403 Возвращает OutAssetData.IsValid()
```

<a id="sym-585052"></a>

## PCGEditorUtils::PickGraphTemplate::__anonfef1e0fc0d02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 412 · function

```
PCGEditorUtils::PickGraphTemplate::__anonfef1e0fc0d02()
```

Лямбда AST · строки 412–419

```
411 Захват лямбды — [WeakDialog = Dialog.ToWeakPtr()]
413 Если (TSharedPtr<SPCGSimpleOkCancelWindow> PinnedDialog = WeakDialog.Pin())
415   Вызывает PinnedDialog->OnCancel()
418 Возвращает FReply::Handled()
```

<a id="sym-585053"></a>

## PCGEditorUtils::OpenAssetOrMoveToActorOrComponent

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 428 · function

```
void PCGEditorUtils::OpenAssetOrMoveToActorOrComponent(const FSoftObjectPath & InPath)
```

AST · строки 428–501

```
430 Если (!GEditor || !GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
432   Завершает вызов без значения
435 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
436 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
439 Объявляет — const FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(InPath);
440 Если (!AssetData.IsValid() || AssetData.IsRedirector())
442   Завершает вызов без значения
445 Объявляет — const UClass* AssetClass = AssetData.GetClass(EResolveClass::Yes);
446 Если (!AssetClass)
448   Завершает вызов без значения
452 Если (AssetClass->IsChildOf<UWorld>() || AssetClass->IsChildOf<ULevel>())
454   Завершает вызов без значения
458 Если (!AssetClass->IsChildOf<AActor>() && !AssetClass->IsChildOf<UActorComponent>())
460   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(InPath)
461   Завершает вызов без значения
466 Если (const UObject* Object = InPath.ResolveObject())
468   Объявляет — FScopedTransaction Transaction(LOCTEXT("PCGHyperLinkSoftObjectPath", "[PCG] Jump to Actor/Component"));
469   Объявляет — bool bSuccess = false;
471   Если (const USceneComponent* SceneComponent = Cast<USceneComponent>(Object))
473     Вызывает GEditor->MoveViewportCamerasToComponent(SceneComponent, /*bActiveViewportOnly=*/true)
474     Вызывает GEditor->SelectNone(/*bNoteSelectionChange=*/ false, /*bDeselectBSPSurfsfalse=*/ true)
475     Вызывает GEditor->SelectComponent(const_cast<USceneComponent*>(SceneComponent), /*bInSelected=*/ true, /*bNotify=*/ true)
476     Записывает в bSuccess значение true
478   Иначе
478     Если (const AActor* Actor = Cast<AActor>(Object))
480       Вызывает GEditor->MoveViewportCamerasToActor(const_cast<AActor&>(*Actor), /*bActiveViewportOnly=*/true)
481       Вызывает GEditor->SelectNone(/*bNoteSelectionChange=*/ false, /*bDeselectBSPSurfsfalse=*/ true)
482       Вызывает GEditor->SelectActor(const_cast<AActor*>(Actor), /*bInSelected=*/ true, /*bNotify=*/ true)
483       Записывает в bSuccess значение true
485     Иначе
485       Если (const UActorComponent* ActorComponent = Cast<UActorComponent>(Object))
487         Если (AActor* OwnerActor = ActorComponent->GetOwner())
489           Вызывает GEditor->MoveViewportCamerasToActor(*OwnerActor, /*bActiveViewportOnly=*/true)
490           Вызывает GEditor->SelectNone(/*bNoteSelectionChange=*/ false, /*bDeselectBSPSurfsfalse=*/ true)
491           Вызывает GEditor->SelectComponent(const_cast<UActorComponent*>(ActorComponent), /*bInSelected=*/ true, /*bNotify=*/ true)
492           Записывает в bSuccess значение true
496   Если (!bSuccess)
498     Вызывает Transaction.Cancel()
```

<a id="sym-585054"></a>

## SPCGSimpleConfirmationDialog::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 505 · function

```
SPCGSimpleConfirmationDialog::SLATE_BEGIN_ARGS(SPCGSimpleConfirmationDialog)
```

AST · строки 505–505

```
505 Пустое тело функции.
```

<a id="sym-585055"></a>

## SPCGSimpleConfirmationDialog::SLATE_ARGUMENT

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 506 · function

```
SPCGSimpleConfirmationDialog::SLATE_ARGUMENT(TWeakPtr<SWindow>,ParentWindow)
```

Границы Ctags · строки 506–579

```
517 Записывает в ParentWindow значение InArgs._ParentWindow
518 Записывает в OnConfirmEvent значение InArgs._OnOkEvent
519 Записывает в OnCancelEvent значение InArgs._OnCancelEvent
521 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoHeight() .Padding(10, 16, 10, 0) [ SNew(STextBlock) .Text(InArgs._Message) .AutoWrapText(true) ] + SVerticalBox::Slot() .AutoHeight() .Padding(6) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(20, 16, 12, 0) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(1) [ SNew(SBox) .MinDesiredWidth(50) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(ConfirmButton, SButton) .Text(LOCTEXT("SPCGSimpleConfirmationDialogConfirmButton", "Confirm")) .OnClicked(this, &SPCGSimpleConfirmationDialog::OnConfirm) ] ] + SHorizontalBox::Slot() .Padding(12, 16, 20, 0) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(1) [ SNew(SBox) .MinDesiredWidth(50) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(CancelButton, SButton) .Text(LOCTEXT("SPCGSimpleConfirmationDialogCancelButton", "Cancel")) .ButtonColorAndOpacity(FSlateColor::UseSubduedForeground()) .OnClicked(this, &SPCGSimpleConfirmationDialog::OnCancel) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ InArgs._AdditionalContent.Widget ] ]
```

<a id="sym-585056"></a>

## SPCGSimpleConfirmationDialog::ShouldProceed

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 581 · function

```
bool SPCGSimpleConfirmationDialog::ShouldProceed() const
```

AST · строки 581–581

```
581 Возвращает bShouldProceed
```

<a id="sym-585057"></a>

## SPCGSimpleConfirmationDialog::SupportsKeyboardFocus

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 583 · function

```
bool SPCGSimpleConfirmationDialog::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 583–583

```
583 Возвращает true
```

<a id="sym-585058"></a>

## SPCGSimpleConfirmationDialog::OnKeyDown

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 585 · function

```
FReply SPCGSimpleConfirmationDialog::OnKeyDown(const FGeometry &,const FKeyEvent & InKeyEvent)
```

AST · строки 585–595

```
587 Объявляет — const FKey Key = InKeyEvent.GetKey();
589 Если (Key == EKeys::Escape)
591   Возвращает OnCancel()
594 Возвращает SCompoundWidget::OnKeyDown(FGeometry(), InKeyEvent)
```

<a id="sym-585059"></a>

## SPCGSimpleConfirmationDialog::GetConfirmButton

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 597 · function

```
TSharedPtr<SButton> SPCGSimpleConfirmationDialog::GetConfirmButton() const
```

AST · строки 597–597

```
597 Возвращает ConfirmButton
```

<a id="sym-585060"></a>

## SPCGSimpleConfirmationDialog::GetCancelButton

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 598 · function

```
TSharedPtr<SButton> SPCGSimpleConfirmationDialog::GetCancelButton() const
```

AST · строки 598–598

```
598 Возвращает CancelButton
```

<a id="sym-585061"></a>

## SPCGSimpleConfirmationDialog::RequestDestroyWindow

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 601 · function

```
void SPCGSimpleConfirmationDialog::RequestDestroyWindow() const
```

AST · строки 601–607

```
603 Если (TSharedPtr<SWindow> Window = ParentWindow.Pin())
605   Вызывает Window->RequestDestroyWindow()
```

<a id="sym-585062"></a>

## SPCGSimpleConfirmationDialog::OnConfirm

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 609 · function

```
FReply SPCGSimpleConfirmationDialog::OnConfirm()
```

AST · строки 609–615

```
611 Записывает в bShouldProceed значение true
612 Вызывает OnConfirmEvent.ExecuteIfBound()
613 Вызывает RequestDestroyWindow()
614 Возвращает FReply::Handled()
```

<a id="sym-585063"></a>

## SPCGSimpleConfirmationDialog::OnCancel

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 617 · function

```
FReply SPCGSimpleConfirmationDialog::OnCancel()
```

AST · строки 617–623

```
619 Записывает в bShouldProceed значение false
620 Вызывает OnCancelEvent.ExecuteIfBound()
621 Вызывает RequestDestroyWindow()
622 Возвращает FReply::Handled()
```

<a id="sym-585064"></a>

## PCGEditorUtils::OpenConfirmationDialog

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.cpp, строка 634 · function

```
void PCGEditorUtils::OpenConfirmationDialog(FText InMessage,TFunction<void ()> OnOk,TFunction<void ()> OnCancel,TSharedPtr<SWidget> InAdditionalContent)
```

AST · строки 634–663

```
636 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .CreateTitleBar(false) .SizingRule(ESizingRule::Autosized) .AutoCenter(EAutoCenter::PreferredWorkArea) .SupportsMinimize(false) .SupportsMaximize(false) .ActivationPolicy(EWindowActivationPolicy::Always) .FocusWhenFirstShown(true);
645 Объявляет — TSharedPtr<SPCGSimpleConfirmationDialog> Dialog;
646 Вызывает Window->SetContent( SAssignNew(Dialog, SPCGSimpleConfirmationDialog) .ParentWindow(Window) .Message(MoveTemp(InMessage)) .AdditionalContent() [ InAdditionalContent.ToSharedRef() ] .OnOkEvent(FSimpleDelegate::CreateLambda(OnOk)) .OnCancelEvent(FSimpleDelegate::CreateLambda(OnCancel)))
657 Если (Dialog.IsValid() && Dialog->GetConfirmButton().IsValid())
659   Вызывает Window->SetWidgetToFocusOnActivate(Dialog->GetConfirmButton())
662 Вызывает FSlateApplication::Get().AddModalWindow(Window, FSlateApplication::Get().GetActiveTopLevelWindow())
```

<a id="sym-585065"></a>

## PCGEditorUtils::IsAssetPCGBlueprint

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.h, строка 17 · prototype

```
bool PCGEditorUtils::IsAssetPCGBlueprint(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0586.md#sym-585019)

<a id="sym-585066"></a>

## PCGEditorUtils::GetParentPackagePathAndUniqueName

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.h, строка 24 · prototype

```
void PCGEditorUtils::GetParentPackagePathAndUniqueName(const UObject * OriginalObject,const FString & NewAssetTentativeName,FString & OutPackagePath,FString & OutUniqueName)
```

[Разбор связанной реализации](symbols-0586.md#sym-585020)

Комментарий исходника

```
From an object, get its parent package and a unique name 
For example, if you want to create a new asset next to the original object, it will return the parent package of the original package
and a unique name for the new asset.
```

<a id="sym-585067"></a>

## PCGEditorUtils::ForEachAssetData

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.h, строка 27 · prototype

```
void PCGEditorUtils::ForEachAssetData(const FARFilter & Filter,TFunctionRef<bool (const FAssetData &)> InFunc)
```

[Разбор связанной реализации](symbols-0586.md#sym-585021)

Комментарий исходника

```
Methods related to visiting asset data. Ends early if InFunc returns false
```

<a id="sym-585068"></a>

## PCGEditorUtils::ForEachPCGBlueprintAssetData

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.h, строка 29 · prototype

```
void PCGEditorUtils::ForEachPCGBlueprintAssetData(TFunctionRef<bool (const FAssetData &)> InFunc)
```

[Разбор связанной реализации](symbols-0586.md#sym-585022)

<a id="sym-585069"></a>

## PCGEditorUtils::ForEachPCGSettingsAssetData

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.h, строка 30 · prototype

```
void PCGEditorUtils::ForEachPCGSettingsAssetData(TFunctionRef<bool (const FAssetData &)> InFunc)
```

[Разбор связанной реализации](symbols-0586.md#sym-585024)

<a id="sym-585070"></a>

## PCGEditorUtils::ForEachPCGGraphAssetData

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.h, строка 31 · prototype

```
void PCGEditorUtils::ForEachPCGGraphAssetData(TFunctionRef<bool (const FAssetData &)> InFunc)
```

[Разбор связанной реализации](symbols-0586.md#sym-585025)

<a id="sym-585071"></a>

## PCGEditorUtils::ForEachPCGAssetData

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.h, строка 32 · prototype

```
void PCGEditorUtils::ForEachPCGAssetData(TFunctionRef<bool (const FAssetData &)> InFunc)
```

[Разбор связанной реализации](symbols-0586.md#sym-585026)

<a id="sym-585072"></a>

## PCGEditorUtils::ForcePCGBlueprintVariableVisibility

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.h, строка 35 · prototype

```
void PCGEditorUtils::ForcePCGBlueprintVariableVisibility()
```

[Разбор связанной реализации](symbols-0586.md#sym-585027)

Комментарий исходника

```
Asset deprecation methods
```

<a id="sym-585073"></a>

## PCGEditorUtils::PickGraphTemplate

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.h, строка 38 · prototype

```
bool PCGEditorUtils::PickGraphTemplate(FAssetData & OutData,const FText & InTitleOverride=FText ())
```

[Разбор связанной реализации](symbols-0586.md#sym-585043)

Комментарий исходника

```
Opens a template picker dialog. Returns true if user selected 'ok'.
```

<a id="sym-585074"></a>

## PCGEditorUtils::OpenAssetOrMoveToActorOrComponent

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.h, строка 41 · prototype

```
void PCGEditorUtils::OpenAssetOrMoveToActorOrComponent(const FSoftObjectPath & InPath)
```

[Разбор связанной реализации](symbols-0586.md#sym-585053)

Комментарий исходника

```
Open an asset or jumps to an actor/component and select it. Will load it, and won't load a new level
```

<a id="sym-585075"></a>

## PCGEditorUtils::__anon4cde9b210102

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.h, строка 43 · function

```
PCGEditorUtils::__anon4cde9b210102
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — []
43 Пустое тело функции.
```

<a id="sym-585076"></a>

## PCGEditorUtils::OpenConfirmationDialog

Plugins/PCG/Source/PCGEditor/Private/PCGEditorUtils.h, строка 43 · prototype

```
void PCGEditorUtils::OpenConfirmationDialog(FText InMessage,TFunction<void ()> OnOk,TFunction<void ()> OnCancel=[]{},TSharedPtr<SWidget> InAdditionalContent=SNullWidget::NullWidget)
```

[Разбор связанной реализации](symbols-0586.md#sym-585064)

<a id="sym-585077"></a>

## UPCGGraphFactory::UPCGGraphFactory

Plugins/PCG/Source/PCGEditor/Private/PCGGraphFactory.cpp, строка 19 · function

```
UPCGGraphFactory::UPCGGraphFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–25

```
20 Инициализирует — : Super(ObjectInitializer)
22 Записывает в SupportedClass значение UPCGGraph::StaticClass()
23 Записывает в bCreateNew значение true
24 Записывает в bEditAfterNew значение true
```

<a id="sym-585078"></a>

## UPCGGraphFactory::FactoryCreateNew

Plugins/PCG/Source/PCGEditor/Private/PCGGraphFactory.cpp, строка 27 · function

```
UObject * UPCGGraphFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 27–45

```
29 Объявляет — UPCGGraph* NewGraph = nullptr;
31 Если (TemplateGraph)
33   Записывает в NewGraph значение Cast<UPCGGraph>(StaticDuplicateObject(TemplateGraph, InParent, InName, Flags, InClass))
34   Если (NewGraph)
36     Записывает в NewGraph->bIsTemplate значение false
39 Иначе
41   Записывает в NewGraph значение NewObject<UPCGGraph>(InParent, InClass, InName, Flags)
44 Возвращает NewGraph
```

<a id="sym-585079"></a>

## UPCGGraphFactory::ShouldShowInNewMenu

Plugins/PCG/Source/PCGEditor/Private/PCGGraphFactory.cpp, строка 47 · function

```
bool UPCGGraphFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–50

```
49 Возвращает true
```

<a id="sym-585080"></a>

## UPCGGraphFactory::ConfigureProperties

Plugins/PCG/Source/PCGEditor/Private/PCGGraphFactory.cpp, строка 52 · function

```
bool UPCGGraphFactory::ConfigureProperties()
```

AST · строки 52–99

```
55 Если (bSkipTemplateSelection)
57   Возвращает true
61 Объявляет — const UPCGEditorSettings* EditorSettings = GetDefault<UPCGEditorSettings>();
62 Если (EditorSettings && !EditorSettings->bShowTemplatePickerOnNewGraph)
64   Возвращает true
68 Объявляет — bool bTemplatesExist = false;
69 Вызывает PCGEditorUtils::ForEachPCGGraphAssetData([&bTemplatesExist](const FAssetData& AssetData) { if (AssetData.IsInstanceOf<UPCGGraph>()) { const bool bIsTemplate = AssetData.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(UPCGGraph, bIsTemplate)); if (bIsTemplate) { bTemplatesExist = true; return false; } } return true; })
84 Если (!bTemplatesExist)
86   Возвращает true
90 Объявляет — FAssetData SelectedTemplate;
91 Объявляет — const bool bPicked = PCGEditorUtils::PickGraphTemplate(SelectedTemplate, LOCTEXT("TemplatePickerTitle", "Create Graph From Template..."));
93 Если (bPicked && SelectedTemplate.IsValid())
95   Записывает в TemplateGraph значение Cast<UPCGGraph>(SelectedTemplate.GetAsset())
98 Возвращает bPicked
```

<a id="sym-585081"></a>

## UPCGGraphFactory::ConfigureProperties::__anon0e448b8e0102

Plugins/PCG/Source/PCGEditor/Private/PCGGraphFactory.cpp, строка 70 · function

```
UPCGGraphFactory::ConfigureProperties::__anon0e448b8e0102(const FAssetData& AssetData)
```

Лямбда AST · строки 70–82

```
69 Захват лямбды — [&bTemplatesExist]
71 Если (AssetData.IsInstanceOf<UPCGGraph>())
73   Объявляет — const bool bIsTemplate = AssetData.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(UPCGGraph, bIsTemplate));
74   Если (bIsTemplate)
76     Записывает в bTemplatesExist значение true
77     Возвращает false
81 Возвращает true
```

<a id="sym-585082"></a>

## UPCGGraphInstanceFactory::UPCGGraphInstanceFactory

Plugins/PCG/Source/PCGEditor/Private/PCGGraphFactory.cpp, строка 105 · function

```
UPCGGraphInstanceFactory::UPCGGraphInstanceFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 105–111

```
106 Инициализирует — : Super(ObjectInitializer)
108 Записывает в SupportedClass значение UPCGGraphInstance::StaticClass()
109 Записывает в bCreateNew значение true
110 Записывает в bEditAfterNew значение true
```

<a id="sym-585083"></a>

## UPCGGraphInstanceFactory::FactoryCreateNew

Plugins/PCG/Source/PCGEditor/Private/PCGGraphFactory.cpp, строка 113 · function

```
UObject * UPCGGraphInstanceFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 113–123

```
115 Объявляет — UPCGGraphInstance* PCGGraphInstance = NewObject<UPCGGraphInstance>(InParent, InClass, InName, Flags);
117 Если (ParentGraph)
119   Вызывает PCGGraphInstance->SetGraph(ParentGraph)
122 Возвращает PCGGraphInstance
```

<a id="sym-585084"></a>

## UPCGGraphInstanceFactory::ShouldShowInNewMenu

Plugins/PCG/Source/PCGEditor/Private/PCGGraphFactory.cpp, строка 125 · function

```
bool UPCGGraphInstanceFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 125–128

```
127 Возвращает true
```

<a id="sym-585085"></a>

## UPCGGraphFactory::UPCGGraphFactory

Plugins/PCG/Source/PCGEditor/Private/PCGGraphFactory.h, строка 18 · prototype

```
UPCGGraphFactory::UPCGGraphFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0586.md#sym-585077)

<a id="sym-585086"></a>

## UPCGGraphFactory::FactoryCreateNew

Plugins/PCG/Source/PCGEditor/Private/PCGGraphFactory.h, строка 28 · prototype

```
UObject * UPCGGraphFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0586.md#sym-585078)

Комментарий исходника

```
~UFactory interface
```

<a id="sym-585087"></a>

## UPCGGraphFactory::ConfigureProperties

Plugins/PCG/Source/PCGEditor/Private/PCGGraphFactory.h, строка 29 · prototype

```
bool UPCGGraphFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0586.md#sym-585080)

<a id="sym-585088"></a>

## UPCGGraphFactory::ShouldShowInNewMenu

Plugins/PCG/Source/PCGEditor/Private/PCGGraphFactory.h, строка 30 · prototype

```
bool UPCGGraphFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585079)

<a id="sym-585089"></a>

## UPCGGraphInstanceFactory::UPCGGraphInstanceFactory

Plugins/PCG/Source/PCGEditor/Private/PCGGraphFactory.h, строка 39 · prototype

```
UPCGGraphInstanceFactory::UPCGGraphInstanceFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0586.md#sym-585082)

<a id="sym-585090"></a>

## UPCGGraphInstanceFactory::FactoryCreateNew

Plugins/PCG/Source/PCGEditor/Private/PCGGraphFactory.h, строка 45 · prototype

```
UObject * UPCGGraphInstanceFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0586.md#sym-585083)

Комментарий исходника

```
~UFactory interface
```

<a id="sym-585091"></a>

## UPCGGraphInstanceFactory::ShouldShowInNewMenu

Plugins/PCG/Source/PCGEditor/Private/PCGGraphFactory.h, строка 46 · prototype

```
bool UPCGGraphInstanceFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585084)

<a id="sym-585092"></a>

## PCGHLSLSyntaxHighlighterHelpers::BuildSyntaxTextStyle

Plugins/PCG/Source/PCGEditor/Private/PCGHLSLSyntaxHighlighter.cpp, строка 17 · function

```
FHLSLSyntaxHighlighterMarshaller::FSyntaxTextStyle PCGHLSLSyntaxHighlighterHelpers::BuildSyntaxTextStyle(int32 InFontSize)
```

AST · строки 17–35

```
19 Объявляет — auto GetStyle = [InFontSize](const TCHAR* StyleName) { FTextBlockStyle Style(FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>(StyleName)); Style.Font.Size = InFontSize; return Style; };
26 Возвращает FHLSLSyntaxHighlighterMarshaller::FSyntaxTextStyle( GetStyle(TEXT("SyntaxHighlight.SourceCode.Normal")), GetStyle(TEXT("SyntaxHighlight.SourceCode.Operator")), GetStyle(TEXT("SyntaxHighlight.SourceCode.Keyword")), GetStyle(TEXT("SyntaxHighlight.SourceCode.String")), GetStyle(TEXT("SyntaxHighlight.SourceCode.Number")), GetStyle(TEXT("SyntaxHighlight.SourceCode.Comment")), GetStyle(TEXT("SyntaxHighlight.SourceCode.PreProcessorKeyword")), GetStyle(TEXT("SyntaxHighlight.SourceCode.Error")))
```

<a id="sym-585093"></a>

## PCGHLSLSyntaxHighlighterHelpers::BuildSyntaxTextStyle::__anon2f1c816d0102

Plugins/PCG/Source/PCGEditor/Private/PCGHLSLSyntaxHighlighter.cpp, строка 20 · function

```
PCGHLSLSyntaxHighlighterHelpers::BuildSyntaxTextStyle::__anon2f1c816d0102(const TCHAR* StyleName)
```

Лямбда AST · строки 20–24

```
19 Захват лямбды — [InFontSize]
21 Объявляет — FTextBlockStyle Style(FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>(StyleName));
22 Записывает в Style.Font.Size значение InFontSize
23 Возвращает Style
```

<a id="sym-585094"></a>

## FPCGHLSLSyntaxHighlighter::Create

Plugins/PCG/Source/PCGEditor/Private/PCGHLSLSyntaxHighlighter.cpp, строка 38 · function

```
TSharedRef<FPCGHLSLSyntaxHighlighter> FPCGHLSLSyntaxHighlighter::Create(const FSyntaxTextStyle & InSyntaxTextStyle)
```

AST · строки 38–41

```
40 Возвращает MakeShareable(new FPCGHLSLSyntaxHighlighter(MakeShareable(new FPCGHLSLSyntaxTokenizer()), InSyntaxTextStyle))
```

<a id="sym-585095"></a>

## FPCGHLSLSyntaxHighlighter::SetCompilerMessages

Plugins/PCG/Source/PCGEditor/Private/PCGHLSLSyntaxHighlighter.cpp, строка 43 · function

```
void FPCGHLSLSyntaxHighlighter::SetCompilerMessages(const FPCGCompilerDiagnostics & InCompilerMessages)
```

AST · строки 43–54

```
45 Вызывает CompilerMessages.Reset()
47 Перебор — for (const FPCGCompilerDiagnostic& Message : InCompilerMessages.Diagnostics)
50   Вызывает CompilerMessages.Add(Message.Line - 1, Message)
53 Вызывает MakeDirty()
```

<a id="sym-585096"></a>

## FPCGHLSLSyntaxHighlighter::ClearCompilerMessages

Plugins/PCG/Source/PCGEditor/Private/PCGHLSLSyntaxHighlighter.cpp, строка 56 · function

```
void FPCGHLSLSyntaxHighlighter::ClearCompilerMessages()
```

AST · строки 56–63

```
58 Если (!CompilerMessages.IsEmpty())
60   Вызывает CompilerMessages.Reset()
61   Вызывает MakeDirty()
```

<a id="sym-585097"></a>

## FPCGHLSLSyntaxHighlighter::FPCGHLSLSyntaxHighlighter

Plugins/PCG/Source/PCGEditor/Private/PCGHLSLSyntaxHighlighter.cpp, строка 65 · function

```
FPCGHLSLSyntaxHighlighter::FPCGHLSLSyntaxHighlighter(TSharedPtr<ISyntaxTokenizer> InTokenizer,const FSyntaxTextStyle & InSyntaxTextStyle)
```

AST · строки 65–68

```
65 Инициализирует — : FHLSLSyntaxHighlighterMarshaller(MoveTemp(InTokenizer), InSyntaxTextStyle)
67 Пустое тело функции.
```

<a id="sym-585098"></a>

## FPCGHLSLSyntaxHighlighter::Tick

Plugins/PCG/Source/PCGEditor/Private/PCGHLSLSyntaxHighlighter.cpp, строка 70 · function

```
void FPCGHLSLSyntaxHighlighter::Tick(float DeltaTime)
```

AST · строки 70–79

```
72 Объявляет — const int32 FontSize = GetDefault<UPCGEditorSettings>()->CodeEditorFontSize;
73 Если (FontSize != CachedFontSize)
75   Записывает в CachedFontSize значение FontSize
76   Записывает в SyntaxTextStyle значение PCGHLSLSyntaxHighlighterHelpers::BuildSyntaxTextStyle(FontSize)
77   Вызывает MakeDirty()
```

<a id="sym-585099"></a>

## FPCGHLSLSyntaxHighlighter::GetStatId

Plugins/PCG/Source/PCGEditor/Private/PCGHLSLSyntaxHighlighter.cpp, строка 81 · function

```
TStatId FPCGHLSLSyntaxHighlighter::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FPCGHLSLSyntaxHighlighter, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FPCGHLSLSyntaxHighlighter, STATGROUP_Tickables)
```

<a id="sym-585100"></a>

## FPCGHLSLSyntaxHighlighter::ParseTokens

Plugins/PCG/Source/PCGEditor/Private/PCGHLSLSyntaxHighlighter.cpp, строка 86 · function

```
void FPCGHLSLSyntaxHighlighter::ParseTokens(const FString & SourceString,FTextLayout & TargetTextLayout,TArray<ISyntaxTokenizer::FTokenizedLine> TokenizedLines)
```

AST · строки 86–92

```
88 Вызывает LineHighlightsToAdd.Empty()
89 Вызывает FHLSLSyntaxHighlighterMarshaller::ParseTokens(SourceString, TargetTextLayout, TokenizedLines)
91 Вызывает TargetTextLayout.SetLineHighlights(LineHighlightsToAdd)
```

<a id="sym-585101"></a>

## FPCGHLSLSyntaxHighlighter::ProcessTokenizedLine

Plugins/PCG/Source/PCGEditor/Private/PCGHLSLSyntaxHighlighter.cpp, строка 94 · function

```
FTextLayout::FNewLineData FPCGHLSLSyntaxHighlighter::ProcessTokenizedLine(const ISyntaxTokenizer::FTokenizedLine & TokenizedLine,const int32 & LineNumber,const FString & SourceString,EParseState & CurrentParseState)
```

AST · строки 94–127

```
96 Объявляет — FTextLayout::FNewLineData LineData = FHLSLSyntaxHighlighterMarshaller::ProcessTokenizedLine(TokenizedLine, LineNumber, SourceString, CurrentParseState);
98 Объявляет — FTextBlockStyle ErrorTextStyle = SyntaxTextStyle.ErrorTextStyle;
99 Объявляет — TSharedPtr<FSlateTextUnderlineLineHighlighter> UnderlineLineHighlighter = FSlateTextUnderlineLineHighlighter::Create(ErrorTextStyle.UnderlineBrush, ErrorTextStyle.Font, ErrorTextStyle.ColorAndOpacity, ErrorTextStyle.ShadowOffset, ErrorTextStyle.ShadowColorAndOpacity);
101 Объявляет — TArray<const FPCGCompilerDiagnostic*> Diagnostics;
102 Вызывает CompilerMessages.MultiFindPointer(LineNumber, Diagnostics)
104 Перебор — for (const FPCGCompilerDiagnostic* Diagnostic : Diagnostics)
107   Объявляет — const bool bColumnsSpecified = Diagnostic->ColumnStart != -1 && Diagnostic->ColumnEnd != -1;
110   Объявляет — FTextRange UnderlineRange(Diagnostic->ColumnStart - 1, Diagnostic->ColumnEnd);
113   Перебор — for (TSharedRef<IRun> Run : LineData.Runs)
115     Если (!bColumnsSpecified || !Run->GetTextRange().Intersect(UnderlineRange).IsEmpty())
117       Вызывает LineHighlightsToAdd.Add(FTextLineHighlight( LineNumber, bColumnsSpecified ? UnderlineRange : Run->GetTextRange(), FSlateTextUnderlineLineHighlighter::DefaultZIndex, UnderlineLineHighlighter.ToSharedRef()))
126 Возвращает LineData
```

<a id="sym-585102"></a>

## FPCGHLSLSyntaxHighlighter::GetSyntaxTextStyle

Plugins/PCG/Source/PCGEditor/Private/PCGHLSLSyntaxHighlighter.cpp, строка 129 · function

```
FPCGHLSLSyntaxHighlighter::FSyntaxTextStyle FPCGHLSLSyntaxHighlighter::GetSyntaxTextStyle()
```

AST · строки 129–132

```
131 Возвращает PCGHLSLSyntaxHighlighterHelpers::BuildSyntaxTextStyle(GetDefault<UPCGEditorSettings>()->CodeEditorFontSize)
```

<a id="sym-585103"></a>

## FPCGHLSLSyntaxHighlighter::Create

Plugins/PCG/Source/PCGEditor/Private/PCGHLSLSyntaxHighlighter.h, строка 23 · prototype

```
TSharedRef<FPCGHLSLSyntaxHighlighter> FPCGHLSLSyntaxHighlighter::Create(const FSyntaxTextStyle & InSyntaxTextStyle=GetSyntaxTextStyle ())
```

[Разбор связанной реализации](symbols-0586.md#sym-585094)

<a id="sym-585104"></a>

## FPCGHLSLSyntaxHighlighter::GetSyntaxTextStyle

Plugins/PCG/Source/PCGEditor/Private/PCGHLSLSyntaxHighlighter.h, строка 24 · prototype

```
FSyntaxTextStyle FPCGHLSLSyntaxHighlighter::GetSyntaxTextStyle()
```

[Разбор связанной реализации](symbols-0586.md#sym-585102)

<a id="sym-585105"></a>

## FPCGHLSLSyntaxHighlighter::SetCompilerMessages

Plugins/PCG/Source/PCGEditor/Private/PCGHLSLSyntaxHighlighter.h, строка 26 · prototype

```
void FPCGHLSLSyntaxHighlighter::SetCompilerMessages(const FPCGCompilerDiagnostics & InCompilerMessages)
```

[Разбор связанной реализации](symbols-0586.md#sym-585095)

<a id="sym-585106"></a>

## FPCGHLSLSyntaxHighlighter::ClearCompilerMessages

Plugins/PCG/Source/PCGEditor/Private/PCGHLSLSyntaxHighlighter.h, строка 27 · prototype

```
void FPCGHLSLSyntaxHighlighter::ClearCompilerMessages()
```

[Разбор связанной реализации](symbols-0586.md#sym-585096)

<a id="sym-585107"></a>

## FPCGHLSLSyntaxHighlighter::Tick

Plugins/PCG/Source/PCGEditor/Private/PCGHLSLSyntaxHighlighter.h, строка 31 · prototype

```
void FPCGHLSLSyntaxHighlighter::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0586.md#sym-585098)

Комментарий исходника

```
@todo_pcg: Replace tick with an OnSettingChanged delegate on UPCGEditorSettings.
~ Begin FTickableEditorObject interface
```

<a id="sym-585108"></a>

## FPCGHLSLSyntaxHighlighter::GetStatId

Plugins/PCG/Source/PCGEditor/Private/PCGHLSLSyntaxHighlighter.h, строка 32 · prototype

```
TStatId FPCGHLSLSyntaxHighlighter::GetStatId() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585099)

<a id="sym-585109"></a>

## FPCGHLSLSyntaxHighlighter::FPCGHLSLSyntaxHighlighter

Plugins/PCG/Source/PCGEditor/Private/PCGHLSLSyntaxHighlighter.h, строка 36 · prototype

```
FPCGHLSLSyntaxHighlighter::FPCGHLSLSyntaxHighlighter(TSharedPtr<ISyntaxTokenizer> InTokenizer,const FSyntaxTextStyle & InSyntaxTextStyle)
```

[Разбор связанной реализации](symbols-0586.md#sym-585097)

<a id="sym-585110"></a>

## FPCGHLSLSyntaxHighlighter::ParseTokens

Plugins/PCG/Source/PCGEditor/Private/PCGHLSLSyntaxHighlighter.h, строка 38 · prototype

```
void FPCGHLSLSyntaxHighlighter::ParseTokens(const FString & SourceString,FTextLayout & TargetTextLayout,TArray<ISyntaxTokenizer::FTokenizedLine> TokenizedLines)
```

[Разбор связанной реализации](symbols-0586.md#sym-585100)

<a id="sym-585111"></a>

## FPCGHLSLSyntaxHighlighter::ProcessTokenizedLine

Plugins/PCG/Source/PCGEditor/Private/PCGHLSLSyntaxHighlighter.h, строка 39 · prototype

```
FTextLayout::FNewLineData FPCGHLSLSyntaxHighlighter::ProcessTokenizedLine(const ISyntaxTokenizer::FTokenizedLine & TokenizedLine,const int32 & LineNumber,const FString & SourceString,EParseState & CurrentParseState)
```

[Разбор связанной реализации](symbols-0586.md#sym-585101)

<a id="sym-585112"></a>

## UPCGLevelToAsset::CreateOrUpdatePCGAssets

Plugins/PCG/Source/PCGEditor/Private/PCGLevelToAsset.cpp, строка 38 · function

```
void UPCGLevelToAsset::CreateOrUpdatePCGAssets(const TArray<FAssetData> & WorldAssets,const FPCGAssetExporterParameters & InParameters,TSubclassOf<UPCGLevelToAsset> ExporterSubclass)
```

AST · строки 38–63

```
40 Объявляет — TArray<UPackage*> PackagesToSave;
41 Объявляет — FPCGAssetExporterParameters Parameters = InParameters;
43 Если (WorldAssets.Num() > 1)
45   Записывает в Parameters.bOpenSaveDialog значение false
48 Перебор — for (const FAssetData& WorldAsset : WorldAssets)
50   Если (UPackage* Package = CreateOrUpdatePCGAsset(TSoftObjectPtr<UWorld>(WorldAsset.GetSoftObjectPath()), Parameters, ExporterSubclass))
52     Вызывает PackagesToSave.Add(Package)
57 Если (!PackagesToSave.IsEmpty() && Parameters.bSaveOnExportEnded)
60   Объявляет — TGuardValue<bool> UnattendedScriptGuard(GIsRunningUnattendedScript, GIsRunningUnattendedScript || IsRunningCommandlet());
61   Вызывает FEditorFileUtils::PromptForCheckoutAndSave(PackagesToSave, false, false)
```

<a id="sym-585113"></a>

## UPCGLevelToAsset::CreateOrUpdatePCGAsset

Plugins/PCG/Source/PCGEditor/Private/PCGLevelToAsset.cpp, строка 65 · function

```
UPackage * UPCGLevelToAsset::CreateOrUpdatePCGAsset(TSoftObjectPtr<UWorld> WorldPath,const FPCGAssetExporterParameters & Parameters,TSubclassOf<UPCGLevelToAsset> ExporterSubclass)
```

AST · строки 65–68

```
67 Возвращает CreateOrUpdatePCGAsset(WorldPath.LoadSynchronous(), Parameters, ExporterSubclass)
```

<a id="sym-585114"></a>

## UPCGLevelToAsset::CreateOrUpdatePCGAsset

Plugins/PCG/Source/PCGEditor/Private/PCGLevelToAsset.cpp, строка 70 · function

```
UPackage * UPCGLevelToAsset::CreateOrUpdatePCGAsset(UWorld * World,const FPCGAssetExporterParameters & InParameters,TSubclassOf<UPCGLevelToAsset> ExporterSubclass)
```

AST · строки 70–110

```
72 Если (!World)
74   Возвращает nullptr
77 Если (ULevelStreaming::FindStreamingLevel(World->PersistentLevel) != nullptr)
79   Вызывает UE_LOGF(LogPCGEditor, Error, "Unable to create asset from sub-level. If level is currently loaded as a sub-level, unload it first and try exporting again.")
80   Возвращает nullptr
83 Объявляет — UPCGLevelToAsset* Exporter = nullptr;
84 Если (ExporterSubclass)
86   Записывает в Exporter значение NewObject<UPCGLevelToAsset>(GetTransientPackage(), ExporterSubclass)
88 Иначе
90   Записывает в Exporter значение NewObject<UPCGLevelToAsset>(GetTransientPackage())
93 Если (!Exporter)
95   Вызывает UE_LOGF(LogPCGEditor, Error, "Unable to create Level to Settings exporter.")
96   Возвращает nullptr
99 Записывает в Exporter->WorldToExport значение World
101 Объявляет — FPCGAssetExporterParameters Parameters = InParameters;
102 Записывает в Parameters.AssetName значение World->GetName() + TEXT("_PCG")
104 Если (InParameters.AssetPath.IsEmpty() && World->GetPackage())
106   Записывает в Parameters.AssetPath значение FPackageName::GetLongPackagePath(World->GetPackage()->GetName())
109 Возвращает UPCGAssetExporterUtils::CreateAsset(Exporter, Parameters)
```

<a id="sym-585115"></a>

## UPCGLevelToAsset::UpdateAsset

Plugins/PCG/Source/PCGEditor/Private/PCGLevelToAsset.cpp, строка 112 · function

```
UPackage * UPCGLevelToAsset::UpdateAsset(const FAssetData & PCGAsset)
```

AST · строки 112–148

```
114 Объявляет — UPCGDataAsset* Asset = Cast<UPCGDataAsset>(PCGAsset.GetAsset());
115 Если (!Asset)
117   Вызывает UE_LOGF(LogPCGEditor, Error, "Asset '%ls' isn't a PCG data asset or could not be properly loaded.", *PCGAsset.GetObjectPathString())
118   Возвращает nullptr
121 Объявляет — UPackage* Package = Asset->GetPackage();
122 Если (!Package)
124   Вызывает UE_LOGF(LogPCGEditor, Error, "Unable to retrieve package from Asset '%ls'.", *PCGAsset.GetObjectPathString())
125   Возвращает nullptr
128 Объявляет — TSoftObjectPtr<UWorld> WorldPtr(Asset->ObjectPath);
129 Объявляет — UWorld* World = WorldPtr.LoadSynchronous();
131 Если (!World)
133   Вызывает UE_LOGF(LogPCGEditor, Error, "PCG asset was unable to load world '%ls'.", *Asset->ObjectPath.ToString())
134   Возвращает nullptr
137 Записывает в WorldToExport значение World
139 Если (ExportAsset(Package->GetPathName(), Asset))
141   Вызывает FCoreUObjectDelegates::BroadcastOnObjectModified(Asset)
142   Возвращает Package
144 Иначе
146   Возвращает nullptr
```

<a id="sym-585116"></a>

## UPCGLevelToAsset::ExportAsset

Plugins/PCG/Source/PCGEditor/Private/PCGLevelToAsset.cpp, строка 150 · function

```
bool UPCGLevelToAsset::ExportAsset(const FString & PackageName,UPCGDataAsset * Asset)
```

Возвращает результат BP_ExportWorld с аргументами WorldToExport, PackageName, Asset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает BP_ExportWorld(WorldToExport, PackageName, Asset)
```

<a id="sym-585117"></a>

## UPCGLevelToAsset::BP_ExportWorld_Implementation

Plugins/PCG/Source/PCGEditor/Private/PCGLevelToAsset.cpp, строка 155 · function

```
bool UPCGLevelToAsset::BP_ExportWorld_Implementation(UWorld * World,const FString & PackageName,UPCGDataAsset * Asset)
```

AST · строки 155–488

```
157 Вызывает check(World && Asset)
158 Записывает в Asset->ObjectPath значение FSoftObjectPath(World)
159 Записывает в Asset->Description значение FText::Format(NSLOCTEXT("PCGLevelToAsset", "DefaultDescriptionOnExportedLevel", "Generated from world: {0}"), FText::FromString(World->GetName()))
160 Записывает в Asset->ExporterClass значение GetClass()
162 Объявляет — FPCGDataCollection& DataCollection = Asset->Data;
163 Вызывает DataCollection.TaggedData.Reset()
166 Объявляет — UClass* PointDataClass = CVarPCGEnablePointArrayData.GetValueOnAnyThread() ? UPCGPointArrayData::StaticClass() : UPCGPointData::StaticClass();
169 Объявляет — UPCGBasePointData* RootPointData = NewObject<UPCGBasePointData>(Asset, PointDataClass);
170 Объявляет — UPCGMetadata* RootMetadata = RootPointData->MutableMetadata();
172 Вызывает RootMetadata->CreateAttribute<FString>(TEXT("Name"), World->GetName(), /*bAllowsInterpolation=*/false, /*bOverrideParent=*/true)
173 Вызывает RootMetadata->CreateAttribute<FSoftObjectPath>(TEXT("Source"), FSoftObjectPath(World), /*bAllowsInterpolation=*/false, /*bOverrideParent=*/true)
177 Объявляет — FPCGTaggedData& RootsTaggedData = DataCollection.TaggedData.Emplace_GetRef();
178 Записывает в RootsTaggedData.Data значение RootPointData
179 Записывает в RootsTaggedData.Pin значение TEXT("Root")
183 Объявляет — UPCGBasePointData* PointData = NewObject<UPCGBasePointData>(Asset, PointDataClass);
184 Объявляет — UPCGMetadata* PointMetadata = PointData->MutableMetadata();
188 Объявляет — FPCGTaggedData& PointsTaggedData = DataCollection.TaggedData.Emplace_GetRef();
189 Записывает в PointsTaggedData.Data значение PointData
190 Записывает в PointsTaggedData.Pin значение TEXT("Points")
194 Объявляет — FBox AllActorBounds(EForceInit::ForceInit);
197 Объявляет — const FName& MaterialAttributeName = PCGLevelToAssetConstants::MaterialAttributeName;
198 Объявляет — const FName& MeshAttributeName = PCGLevelToAssetConstants::MeshAttributeName;
199 Объявляет — const FName& SkeletalMeshAttributeName = PCGLevelToAssetConstants::SkeletalMeshAttributeName;
200 Объявляет — const FName& HierarchyDepthAttributeName = PCGLevelToAssetConstants::HierarchyDepthAttributeName;
201 Объявляет — const FName& ActorIndexAttributeName = PCGLevelToAssetConstants::ActorIndexAttributeName;
202 Объявляет — const FName& ParentIndexAttributeName = PCGLevelToAssetConstants::ParentIndexAttributeName;
203 Объявляет — const FName& RelativeTransformAttributeName = PCGLevelToAssetConstants::RelativeTransformAttributeName;
206 Объявляет — FPCGMetadataAttribute<FSoftObjectPath>* MaterialAttribute = PointMetadata->CreateAttribute<FSoftObjectPath>(MaterialAttributeName, FSoftObjectPath(), /*bAllowsInterpolation=*/false, /*bOverrideParent=*/true);
207 Объявляет — FPCGMetadataAttribute<FSoftObjectPath>* MeshAttribute = PointMetadata->CreateAttribute<FSoftObjectPath>(MeshAttributeName, FSoftObjectPath(), /*bAllowsInterpolation=*/false, /*bOverrideParent=*/true);
208 Объявляет — FPCGMetadataAttribute<FSoftObjectPath>* SkeletalMeshAttribute = PointMetadata->CreateAttribute<FSoftObjectPath>(SkeletalMeshAttributeName, FSoftObjectPath(), /*bAllowsInterpolation=*/false, /*bOverrideParent=*/true);
209 Объявляет — FPCGMetadataAttribute<int64>* HierarchyDepthAttribute = PointMetadata->CreateAttribute<int64>(HierarchyDepthAttributeName, 0, /*bAllowsInterpolation=*/false, /*bOverrideParent=*/true);
210 Объявляет — FPCGMetadataAttribute<int64>* ActorIndexAttribute = PointMetadata->CreateAttribute<int64>(ActorIndexAttributeName, -1, /*bAllowsInterpolation=*/false, /*bOverrideParent=*/true);
211 Объявляет — FPCGMetadataAttribute<int64>* ParentIndexAttribute = PointMetadata->CreateAttribute<int64>(ParentIndexAttributeName, -1, /*bAllowsInterpolation=*/false, /*bOverrideParent=*/true);
212 Объявляет — FPCGMetadataAttribute<FTransform>* RelativeTransformAttribute = PointMetadata->CreateAttribute<FTransform>(RelativeTransformAttributeName, FTransform::Identity, /*bAllowsInterpolation=*/false, /*bOverrideParent=*/true);
215 Объявляет — TMap<FName, FPCGMetadataAttributeBase*> TagToAttributeMap;
218 Объявляет — TSet<FName> SanitizedAttributeNames;
222 Вызывает PointData->SetNumPoints(1)
223 Вызывает PointData->SetTransform(FTransform::Identity)
224 Вызывает PointData->SetDensity(1.0f)
225 Вызывает PointData->SetBoundsMin(FVector::Zero())
226 Вызывает PointData->SetBoundsMax(FVector::Zero())
227 Вызывает PointData->SetSteepness(1.0f)
228 Вызывает PointData->AllocateProperties(EPCGPointNativeProperties::Transform | EPCGPointNativeProperties::MetadataEntry | EPCGPointNativeProperties::BoundsMin | EPCGPointNativeProperties::BoundsMax | EPCGPointNativeProperties::Seed)
230 Объявляет — TPCGValueRange<int64> MetadataEntryRange = PointData->GetMetadataEntryValueRange();
231 Вызывает PointMetadata->InitializeOnSet(MetadataEntryRange[0])
232 Вызывает ActorIndexAttribute->SetValue(MetadataEntryRange[0], 0)
236 Объявляет — TMap<UWorldPartition*, TArray<FWorldPartitionReference>> ActorReferencesPerWorldPartition;
238 Объявляет — auto LoadAllActors = [&ActorReferencesPerWorldPartition](UWorldPartition* InWorldPartition) -> bool { if (InWorldPartition) { TArray<FWorldPartitionReference> ActorReferences; InWorldPartition->LoadAllActors(ActorReferences); ActorReferencesPerWorldPartition.Emplace(InWorldPartition, MoveTemp(ActorReferences)); return true; } return false; };
253 Объявляет — bool bProcessedNewActors = LoadAllActors(World->GetWorldPartition());
256 Вызывает World->BlockTillLevelStreamingCompleted()
259 Объявляет — TSet<ULevelStreaming*> ProcessedLevelStreamings;
261 Цикл с условием — while(bProcessedNewActors)
263   Записывает в bProcessedNewActors значение false
266   Вызывает World->BlockTillLevelStreamingCompleted()
269   Перебор — for (ULevelStreaming* LevelStreaming : World->GetStreamingLevels())
271     Объявляет — bool bAlreadySet = false;
272     Если (!ProcessedLevelStreamings.Contains(LevelStreaming))
274       Вызывает ProcessedLevelStreamings.Add(LevelStreaming)
276       Если (ULevel* LoadedLevel = LevelStreaming->GetLoadedLevel())
278         Обновляет bProcessedNewActors операцией |= с LoadAllActors(FWorldPartitionHelpers::GetWorldPartition(LoadedLevel))
284 Операция — struct FActorEntry { FActorEntry(int InIndex) : Index(InIndex) {} int Index = 0; AActor* AttachmentParent = nullptr; TArray<FName> Tags; }
292 Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(World);
293 Вызывает check(LevelInstanceSubsystem)
295 Объявляет — TFunction<AActor*(AActor*)> GetAttachParentActor = [&GetAttachParentActor, LevelInstanceSubsystem](AActor* InActor) { if(InActor->IsInLevelInstance()) { AActor* AttachParentActor = InActor->GetAttachParentActor(); if (AttachParentActor && AttachParentActor->IsA<ALevelInstanceEditorInstanceActor>()) { return GetAttachParentActor(Cast<AActor>(LevelInstanceSubsystem->GetParentLevelInstance(InActor))); } else { return AttachParentActor; } } else { return InActor->GetAttachParentActor(); } };
315 Объявляет — const UPCGEditorProjectSettings* EditorProjectSettings = UPCGEditorProjectSettings::StaticClass()->GetDefaultObject<UPCGEditorProjectSettings>();
316 Объявляет — const TArray<TSubclassOf<AActor>>& RootExcludedClasses = EditorProjectSettings->PCGLevelToAssetExcludedActorClasses;
319 Объявляет — TSet<TSubclassOf<AActor>> IncludedActorClasses;
320 Объявляет — TSet<TSubclassOf<AActor>> ExcludedActorClasses;
321 Вызывает ExcludedActorClasses.Append(RootExcludedClasses)
323 Объявляет — TFunction<bool(AActor*)> IsActorExcluded = [LevelInstanceSubsystem, &GetAttachParentActor, &RootExcludedClasses, &ExcludedActorClasses, &IncludedActorClasses, &IsActorExcluded](AActor* InActor) { if (InActor->ActorHasTag(PCGLevelToAssetConstants::ExcludedActorTag)) { return true; } // Check for project specific class exclusions if (!RootExcludedClasses.IsEmpty()) { TSubclassOf<AActor> ActorClass(InActor->GetClass()); if (ExcludedActorClasses.Contains(ActorClass)) { return true; } // If not already processed inclusion then process actor class else if (!IncludedActorClasses.Contains(ActorClass)) { for (const TSubclassOf<AActor>& ExcludedActorClass : RootExcludedClasses) { if (ActorClass->IsChildOf(ExcludedActorClass)) { ExcludedActorClasses.Add(ActorClass); return true; } } IncludedActorClasses.Add(ActorClass); } } // Check Level Instance Hierarchy first (calling IsActorExcluded will go up hierarchy) if (InActor->IsInLevelInstance()) { if (ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(InActor)) { AActor* AncestorActor = CastChecked<AActor>(ParentLevelInstance); if (IsActorExcluded(AncestorActor)) { return true; } } } // Check Attachment hierarchy next (calling IsActorExcluded will go up hierarchy) AActor* AttachParent = GetAttachParentActor(InActor); if (AttachParent && IsActorExcluded(AttachParent)) { return true; } return false; };
378 Объявляет — auto GetActorTags = [LevelInstanceSubsystem](AActor* InActor, TArray<FName>& OutTags) { OutTags.Append(InActor->Tags); if (InActor->IsInLevelInstance()) { LevelInstanceSubsystem->ForEachLevelInstanceAncestors(InActor, [&OutTags](ILevelInstanceInterface* Ancestor) { AActor* AncestorActor = CastChecked<AActor>(Ancestor); OutTags.Append(AncestorActor->Tags); return true; }); } };
394 Объявляет — TMap<AActor*, FActorEntry> ActorIndexMap;
395 Объявляет — TSet<AActor*> ExcludedActors;
397 Объявляет — int LastActorIndex = 1;
398 Вызывает UPCGActorHelpers::ForEachActorInWorld(World, AActor::StaticClass(), [&ActorIndexMap, &ExcludedActors, &LastActorIndex, &GetAttachParentActor, &GetActorTags, &IsActorExcluded](AActor* Actor) { if(IsActorExcluded(Actor)) { ExcludedActors.Add(Actor); return true; } FActorEntry ActorEntry(LastActorIndex++); ActorEntry.AttachmentParent = GetAttachParentActor(Actor); GetActorTags(Actor, ActorEntry.Tags); ActorIndexMap.Add(Actor, MoveTemp(ActorEntry)); return true; })
417 Объявляет — FPCGActorMeshParsingContext Context;
418 Записывает в Context.PointData значение PointData
419 Записывает в Context.PointMetadata значение PointMetadata
420 Записывает в Context.MeshAttribute значение MeshAttribute
421 Записывает в Context.SkeletalMeshAttribute значение SkeletalMeshAttribute
422 Записывает в Context.MaterialAttribute значение MaterialAttribute
423 Записывает в Context.ActorIndexAttribute значение ActorIndexAttribute
424 Записывает в Context.ParentIndexAttribute значение ParentIndexAttribute
425 Записывает в Context.RelativeTransformAttribute значение RelativeTransformAttribute
426 Записывает в Context.HierarchyDepthAttribute значение HierarchyDepthAttribute
427 Записывает в Context.TagToAttributeMap значение &TagToAttributeMap
428 Записывает в Context.SanitizedAttributeNames значение &SanitizedAttributeNames
429 Записывает в Context.bOnlyMeshComponents значение true
430 Записывает в Context.bIgnorePCGCreatedComponents значение false
433 Вызывает UPCGActorHelpers::ForEachActorInWorld(World, AActor::StaticClass(), [&ExcludedActors, &AllActorBounds, &ActorIndexMap, &GetAttachParentActor, &Context](AActor* Actor) { // TODO Actor-level decisions if any; if the actor is "consumed" at this step, make sure to update AllActorBounds as well. if (ExcludedActors.Contains(Actor)) { return true; } // Only process actors with static mesh components/skinned mesh components. if (!Actor->GetComponentByClass<UStaticMeshComponent>() && !Actor->GetComponentByClass<USkinnedMeshComponent>()) { return true; } // implementation note: we're not ignoring pcg generated components here because they'll be parsed regardless, and the PCG component itself would be lost AllActorBounds += PCGHelpers::GetActorBounds(Actor, /*bIgnorePCGCreatedComponents=*/false); const FActorEntry& ActorEntry = ActorIndexMap[Actor]; const FTransform& ActorTransform = Actor->GetTransform(); AActor* ParentActor = ActorEntry.AttachmentParent; const int64 ParentActorIndex = ParentActor ? ActorIndexMap[ParentActor].Index : 0; const FTransform RelativeTransform = ParentActor ? ActorTransform.GetRelativeTransform(ParentActor->GetTransform()) : ActorTransform; // Hierarchy depth, starts at 1 if the actor doesn't have a parent int HierarchyDepth = 1; while (ParentActor) { ++HierarchyDepth; ParentActor = GetAttachParentActor(ParentActor); } // Setup the per-actor data in the actor parsing context struct Context.ActorIndex = ActorEntry.Index; Context.ParentIndex = ParentActorIndex; Context.RelativeTransform = RelativeTransform; Context.HierarchyDepth = HierarchyDepth; Context.ActorTags = &ActorEntry.Tags; Context.ParseActorComponents(Actor); return true; })
478 Вызывает RootPointData->SetNumPoints(1)
479 Вызывает RootPointData->SetTransform(FTransform::Identity)
480 Вызывает RootPointData->SetDensity(1.0f)
481 Вызывает RootPointData->SetSeed(0)
482 Вызывает RootPointData->SetBoundsMin(AllActorBounds.Min)
483 Вызывает RootPointData->SetBoundsMax(AllActorBounds.Max)
484 Вызывает RootPointData->SetSteepness(1.0f)
487 Возвращает true
```

<a id="sym-585118"></a>

## UPCGLevelToAsset::BP_ExportWorld_Implementation::__anon6bc2e7ff0102

Plugins/PCG/Source/PCGEditor/Private/PCGLevelToAsset.cpp, строка 239 · function

```
bool UPCGLevelToAsset::BP_ExportWorld_Implementation::__anon6bc2e7ff0102(UWorldPartition* InWorldPartition)
```

Лямбда AST · строки 239–250

```
238 Захват лямбды — [&ActorReferencesPerWorldPartition]
240 Если (InWorldPartition)
242   Объявляет — TArray<FWorldPartitionReference> ActorReferences;
243   Вызывает InWorldPartition->LoadAllActors(ActorReferences)
244   Вызывает ActorReferencesPerWorldPartition.Emplace(InWorldPartition, MoveTemp(ActorReferences))
246   Возвращает true
249 Возвращает false
```

<a id="sym-585119"></a>

## UPCGLevelToAsset::BP_ExportWorld_Implementation::FActorEntry::FActorEntry

Plugins/PCG/Source/PCGEditor/Private/PCGLevelToAsset.cpp, строка 286 · function

```
UPCGLevelToAsset::BP_ExportWorld_Implementation::FActorEntry::FActorEntry(int InIndex)
```

AST · строки 286–286

```
286 Инициализирует — : Index(InIndex)
286 Пустое тело функции.
```

<a id="sym-585120"></a>

## UPCGLevelToAsset::BP_ExportWorld_Implementation::__anon6bc2e7ff0202

Plugins/PCG/Source/PCGEditor/Private/PCGLevelToAsset.cpp, строка 296 · function

```
UPCGLevelToAsset::BP_ExportWorld_Implementation::__anon6bc2e7ff0202(AActor* InActor)
```

Лямбда AST · строки 296–313

```
295 Захват лямбды — [&GetAttachParentActor, LevelInstanceSubsystem]
297 Если (InActor->IsInLevelInstance())
299   Объявляет — AActor* AttachParentActor = InActor->GetAttachParentActor();
300   Если (AttachParentActor && AttachParentActor->IsA<ALevelInstanceEditorInstanceActor>())
302     Возвращает GetAttachParentActor(Cast<AActor>(LevelInstanceSubsystem->GetParentLevelInstance(InActor)))
304   Иначе
306     Возвращает AttachParentActor
309 Иначе
311   Возвращает InActor->GetAttachParentActor()
```

<a id="sym-585121"></a>

## UPCGLevelToAsset::BP_ExportWorld_Implementation::__anon6bc2e7ff0302

Plugins/PCG/Source/PCGEditor/Private/PCGLevelToAsset.cpp, строка 324 · function

```
UPCGLevelToAsset::BP_ExportWorld_Implementation::__anon6bc2e7ff0302(AActor* InActor)
```

Лямбда AST · строки 324–375

```
323 Захват лямбды — [LevelInstanceSubsystem, &GetAttachParentActor, &RootExcludedClasses, &ExcludedActorClasses, &IncludedActorClasses, &IsActorExcluded]
325 Если (InActor->ActorHasTag(PCGLevelToAssetConstants::ExcludedActorTag))
327   Возвращает true
331 Если (!RootExcludedClasses.IsEmpty())
333   Объявляет — TSubclassOf<AActor> ActorClass(InActor->GetClass());
334   Если (ExcludedActorClasses.Contains(ActorClass))
336     Возвращает true
339   Иначе
339     Если (!IncludedActorClasses.Contains(ActorClass))
341       Перебор — for (const TSubclassOf<AActor>& ExcludedActorClass : RootExcludedClasses)
343         Если (ActorClass->IsChildOf(ExcludedActorClass))
345           Вызывает ExcludedActorClasses.Add(ActorClass)
346           Возвращает true
350       Вызывает IncludedActorClasses.Add(ActorClass)
355 Если (InActor->IsInLevelInstance())
357   Если (ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(InActor))
359     Объявляет — AActor* AncestorActor = CastChecked<AActor>(ParentLevelInstance);
360     Если (IsActorExcluded(AncestorActor))
362       Возвращает true
368 Объявляет — AActor* AttachParent = GetAttachParentActor(InActor);
369 Если (AttachParent && IsActorExcluded(AttachParent))
371   Возвращает true
374 Возвращает false
```

<a id="sym-585122"></a>

## UPCGLevelToAsset::BP_ExportWorld_Implementation::__anon6bc2e7ff0402

Plugins/PCG/Source/PCGEditor/Private/PCGLevelToAsset.cpp, строка 379 · function

```
UPCGLevelToAsset::BP_ExportWorld_Implementation::__anon6bc2e7ff0402(AActor* InActor, TArray<FName>& OutTags)
```

Лямбда AST · строки 379–391

```
378 Захват лямбды — [LevelInstanceSubsystem]
380 Вызывает OutTags.Append(InActor->Tags)
382 Если (InActor->IsInLevelInstance())
384   Вызывает LevelInstanceSubsystem->ForEachLevelInstanceAncestors(InActor, [&OutTags](ILevelInstanceInterface* Ancestor) { AActor* AncestorActor = CastChecked<AActor>(Ancestor); OutTags.Append(AncestorActor->Tags); return true; })
```

<a id="sym-585123"></a>

## UPCGLevelToAsset::BP_ExportWorld_Implementation::__anon6bc2e7ff0402::__anon6bc2e7ff0502

Plugins/PCG/Source/PCGEditor/Private/PCGLevelToAsset.cpp, строка 385 · function

```
UPCGLevelToAsset::BP_ExportWorld_Implementation::__anon6bc2e7ff0402::__anon6bc2e7ff0502(ILevelInstanceInterface* Ancestor)
```

Лямбда AST · строки 385–389

```
384 Захват лямбды — [&OutTags]
386 Объявляет — AActor* AncestorActor = CastChecked<AActor>(Ancestor);
387 Вызывает OutTags.Append(AncestorActor->Tags)
388 Возвращает true
```

<a id="sym-585124"></a>

## UPCGLevelToAsset::BP_ExportWorld_Implementation::__anon6bc2e7ff0602

Plugins/PCG/Source/PCGEditor/Private/PCGLevelToAsset.cpp, строка 399 · function

```
UPCGLevelToAsset::BP_ExportWorld_Implementation::__anon6bc2e7ff0602(AActor* Actor)
```

Лямбда AST · строки 399–414

```
398 Захват лямбды — [&ActorIndexMap, &ExcludedActors, &LastActorIndex, &GetAttachParentActor, &GetActorTags, &IsActorExcluded]
400 Если (IsActorExcluded(Actor))
402   Вызывает ExcludedActors.Add(Actor)
403   Возвращает true
406 Объявляет — FActorEntry ActorEntry(LastActorIndex++);
408 Записывает в ActorEntry.AttachmentParent значение GetAttachParentActor(Actor)
410 Вызывает GetActorTags(Actor, ActorEntry.Tags)
412 Вызывает ActorIndexMap.Add(Actor, MoveTemp(ActorEntry))
413 Возвращает true
```

<a id="sym-585125"></a>

## UPCGLevelToAsset::BP_ExportWorld_Implementation::__anon6bc2e7ff0702

Plugins/PCG/Source/PCGEditor/Private/PCGLevelToAsset.cpp, строка 434 · function

```
UPCGLevelToAsset::BP_ExportWorld_Implementation::__anon6bc2e7ff0702(AActor* Actor)
```

Лямбда AST · строки 434–474

```
433 Захват лямбды — [&ExcludedActors, &AllActorBounds, &ActorIndexMap, &GetAttachParentActor, &Context]
437 Если (ExcludedActors.Contains(Actor))
439   Возвращает true
443 Если (!Actor->GetComponentByClass<UStaticMeshComponent>() && !Actor->GetComponentByClass<USkinnedMeshComponent>())
445   Возвращает true
449 Обновляет AllActorBounds операцией += с PCGHelpers::GetActorBounds(Actor, /*bIgnorePCGCreatedComponents=*/false)
451 Объявляет — const FActorEntry& ActorEntry = ActorIndexMap[Actor];
452 Объявляет — const FTransform& ActorTransform = Actor->GetTransform();
453 Объявляет — AActor* ParentActor = ActorEntry.AttachmentParent;
454 Объявляет — const int64 ParentActorIndex = ParentActor ? ActorIndexMap[ParentActor].Index : 0;
455 Объявляет — const FTransform RelativeTransform = ParentActor ? ActorTransform.GetRelativeTransform(ParentActor->GetTransform()) : ActorTransform;
458 Объявляет — int HierarchyDepth = 1;
459 Цикл с условием — while (ParentActor)
461   Операция — ++HierarchyDepth
462   Записывает в ParentActor значение GetAttachParentActor(ParentActor)
466 Записывает в Context.ActorIndex значение ActorEntry.Index
467 Записывает в Context.ParentIndex значение ParentActorIndex
468 Записывает в Context.RelativeTransform значение RelativeTransform
469 Записывает в Context.HierarchyDepth значение HierarchyDepth
470 Записывает в Context.ActorTags значение &ActorEntry.Tags
472 Вызывает Context.ParseActorComponents(Actor)
473 Возвращает true
```

<a id="sym-585126"></a>

## UPCGLevelToAsset::SetWorld

Plugins/PCG/Source/PCGEditor/Private/PCGLevelToAsset.cpp, строка 490 · function

```
void UPCGLevelToAsset::SetWorld(UWorld * World)
```

Выполняет присваивание WorldToExport из World. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 490–493

```
492 Записывает в WorldToExport значение World
```

<a id="sym-585127"></a>

## UPCGLevelToAsset::SetWorldObject

Plugins/PCG/Source/PCGEditor/Private/PCGLevelToAsset.cpp, строка 495 · function

```
bool UPCGLevelToAsset::SetWorldObject(UObject * WorldObject)
```

AST · строки 495–499

```
497 Записывает в WorldToExport значение Cast<UWorld>(WorldObject)
498 Возвращает WorldToExport != nullptr
```

<a id="sym-585128"></a>

## UPCGLevelToAsset::GetWorld

Plugins/PCG/Source/PCGEditor/Private/PCGLevelToAsset.cpp, строка 501 · function

```
UWorld * UPCGLevelToAsset::GetWorld() const
```

AST · строки 501–504

```
503 Возвращает WorldToExport
```

<a id="sym-585129"></a>

## PCG::ManualEditPanel::FindPCGComponentVisualizer

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.cpp, строка 28 · function

```
FPCGComponentVisualizer * PCG::ManualEditPanel::FindPCGComponentVisualizer()
```

AST · строки 28–37

```
30 Если (!GUnrealEd)
32   Возвращает nullptr
35 Объявляет — TSharedPtr<FComponentVisualizer> Visualizer = GUnrealEd->FindComponentVisualizer(UPCGComponent::StaticClass()->GetFName());
36 Возвращает Visualizer.IsValid() ? static_cast<FPCGComponentVisualizer*>(Visualizer.Get()) : nullptr
```

<a id="sym-585130"></a>

## FPCGManualEditPanelManager::FPCGManualEditPanelManager

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.cpp, строка 40 · function

```
FPCGManualEditPanelManager::FPCGManualEditPanelManager()
```

AST · строки 40–43

```
42 Записывает в SelectionChangedDelegateHandle значение USelection::SelectionChangedEvent.AddRaw(this, &FPCGManualEditPanelManager::OnEditorSelectionChanged)
```

<a id="sym-585131"></a>

## FPCGManualEditPanelManager::~FPCGManualEditPanelManager

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.cpp, строка 45 · function

```
FPCGManualEditPanelManager::~FPCGManualEditPanelManager()
```

AST · строки 45–54

```
47 Если (ManualEditPanel.IsValid())
49   Вызывает ManualEditPanel->SetMode(EPCGManualEditPanelMode::UserControlled)
52 Вызывает HideManualEditPanel()
53 Вызывает USelection::SelectionChangedEvent.Remove(SelectionChangedDelegateHandle)
```

<a id="sym-585132"></a>

## FPCGManualEditPanelManager::OnEditorSelectionChanged

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.cpp, строка 56 · function

```
void FPCGManualEditPanelManager::OnEditorSelectionChanged(UObject * Object)
```

AST · строки 56–118

```
59 Если (ManualEditPanel.IsValid() && ManualEditPanel->GetMode() == EPCGManualEditPanelMode::ExternallyControlled)
61   Завершает вызов без значения
64 Если (!GEditor)
66   Завершает вызов без значения
69 Объявляет — USelection* Selection = GEditor->GetSelectedActors();
70 Если (!Selection)
72   Вызывает HideManualEditPanel()
73   Завершает вызов без значения
77 Объявляет — UPCGComponent* FoundComponent = nullptr;
78 Цикл — for (FSelectionIterator It(*Selection); It; ++It)
80   Объявляет — const AActor* Actor = Cast<AActor>(*It);
81   Если (!Actor)
83     Переходит к следующей итерации — continue;
86   Объявляет — TArray<UPCGComponent*> PCGComponents;
87   Вызывает Actor->GetComponents<UPCGComponent>(PCGComponents, /*bIncludeFromChildActors=*/true)
89   Перебор — for (UPCGComponent* Component : PCGComponents)
91     Если (Component && Component->GetGraph())
93       Записывает в FoundComponent значение Component
94       Выходит из ближайшего цикла или switch — break;
98   Если (FoundComponent)
100     Выходит из ближайшего цикла или switch — break;
104 Если (!FoundComponent || !FoundComponent->GetGraph())
106   Вызывает HideManualEditPanel()
107   Завершает вызов без значения
111 Если (TrackedPCGComponent != FoundComponent)
113   Вызывает HideManualEditPanel()
114   Записывает в TrackedPCGComponent значение FoundComponent
117 Вызывает UpdateManualEditPanelVisibility()
```

<a id="sym-585133"></a>

## FPCGManualEditPanelManager::UpdateManualEditPanelVisibility

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.cpp, строка 120 · function

```
void FPCGManualEditPanelManager::UpdateManualEditPanelVisibility()
```

AST · строки 120–184

```
123 Если (ManualEditPanel.IsValid() && ManualEditPanel->GetMode() == EPCGManualEditPanelMode::ExternallyControlled)
125   Завершает вызов без значения
128 Объявляет — UPCGComponent* Component = TrackedPCGComponent.Get();
129 Если (!Component || !IsValid(Component))
131   Вызывает HideManualEditPanel()
132   Завершает вызов без значения
135 Объявляет — UPCGGraph* Graph = Component->GetGraph();
136 Если (!Graph)
138   Вызывает HideManualEditPanel()
139   Завершает вызов без значения
143 Объявляет — bool bPanelShouldBeVisible = false;
144 Вызывает Graph->ForEachNodeRecursively([&bPanelShouldBeVisible](const UPCGNode* Node) { const UPCGSettingsInterface* Settings = Node ? Node->GetSettingsInterface() : nullptr; // Skip disabled nodes so the panel hides when every marked node is disabled in the graph. if (Settings && Settings->bEnabled && (Settings->IsMarkedForManualEditing() || Settings->IsTemporaryManualEditingEnabled())) { bPanelShouldBeVisible = true; return false; } return true; })
157 Если (!bPanelShouldBeVisible)
160   Вызывает DismissManualEditPanel()
161   Завершает вызов без значения
166 Объявляет — FPCGGraphExecutionInspection& Inspection = Component->GetExecutionState().GetInspection();
167 Если (!Inspection.IsInspecting())
169   Вызывает Inspection.EnableInspection()
171   Объявляет — IPCGGraphExecutionState::FGenerateParams GenerateParams;
172   Записывает в GenerateParams.bEvenIfAlreadyGenerated значение true
173   Вызывает Component->GetExecutionState().Generate(GenerateParams)
176 Если (ManualEditPanel.IsValid())
178   Вызывает ManualEditPanel->RefreshNodeList()
180 Иначе
182   Вызывает ShowManualEditPanel(Graph)
```

<a id="sym-585134"></a>

## FPCGManualEditPanelManager::UpdateManualEditPanelVisibility::__anon88b884130102

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.cpp, строка 145 · function

```
FPCGManualEditPanelManager::UpdateManualEditPanelVisibility::__anon88b884130102(const UPCGNode* Node)
```

Лямбда AST · строки 145–155

```
144 Захват лямбды — [&bPanelShouldBeVisible]
146 Объявляет — const UPCGSettingsInterface* Settings = Node ? Node->GetSettingsInterface() : nullptr;
148 Если (Settings && Settings->bEnabled && (Settings->IsMarkedForManualEditing() || Settings->IsTemporaryManualEditingEnabled()))
150   Записывает в bPanelShouldBeVisible значение true
151   Возвращает false
154 Возвращает true
```

<a id="sym-585135"></a>

## FPCGManualEditPanelManager::ShowManualEditPanel

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.cpp, строка 186 · function

```
void FPCGManualEditPanelManager::ShowManualEditPanel(UPCGGraph * InGraph)
```

AST · строки 186–299

```
188 Если (ManualEditPanel.IsValid())
190   Завершает вызов без значения
193 Записывает в ManualEditPanel значение SNew(SPCGManualEditPanel).Graph(InGraph)
194 Записывает в ManualEditOverlayWidget значение ManualEditPanel->CreateOverlayWidget()
197 Объявляет — TWeakPtr<SPCGManualEditPanel> WeakPanel = ManualEditPanel;
199 Объявляет — FPCGDeltaViewportCallbacks ViewportCallbacks;
201 Записывает в ViewportCallbacks.RevertDelta значение [](const FPCGDeltaKey& Key) { if (FPCGComponentVisualizer* Visualizer = PCG::ManualEditPanel::FindPCGComponentVisualizer()) { Visualizer->RestoreDelta(Key); } }
209 Записывает в ViewportCallbacks.RevertAllRestorableDeltas значение []() { if (FPCGComponentVisualizer* Visualizer = PCG::ManualEditPanel::FindPCGComponentVisualizer()) { Visualizer->RestoreAllDeltas(); } }
217 Записывает в ViewportCallbacks.ClearSelection значение []() { if (FPCGComponentVisualizer* Visualizer = PCG::ManualEditPanel::FindPCGComponentVisualizer()) { Visualizer->ClearActiveSelection(); } }
225 Записывает в ViewportCallbacks.SelectElement значение [](const FPCGDeltaKey& DeltaKey, int32 SubIndex) { if (FPCGComponentVisualizer* Visualizer = PCG::ManualEditPanel::FindPCGComponentVisualizer()) { Visualizer->SelectElement(DeltaKey, SubIndex); } }
233 Записывает в ViewportCallbacks.RequestListRefresh значение [WeakPanel]() { if (TSharedPtr<SPCGManualEditPanel> Panel = WeakPanel.Pin()) { Panel->RefreshActiveExtensionLists(); } }
241 Вызывает ManualEditPanel->SetVisualizerActions(ViewportCallbacks)
244 Вызывает ManualEditPanel->OnNodeSelected.BindLambda([WeakGraph = TWeakObjectPtr<UPCGGraph>(InGraph)](const UPCGNode* SelectedNode) { const UPCGGraph* Graph = WeakGraph.Get(); if (!SelectedNode || !Graph || !Graph->GetEditorGraph()) { return; } const TSharedPtr<FPCGEditor> Editor = Graph->GetEditorGraph()->GetEditor().Pin(); if (!Editor.IsValid()) { return; } if (UPCGEditorGraphNodeBase* EditorNode = Graph->GetEditorGraph()->GetEditorNodeFromPCGNode(SelectedNode)) { Editor->SetNodeInspected(EditorNode, /*bValue=*/true); } })
265 Вызывает ManualEditPanel->OnJumpToNode.BindLambda([WeakGraph = TWeakObjectPtr<UPCGGraph>(InGraph)](const UPCGNode* Node) { const UPCGGraph* Graph = WeakGraph.Get(); if (!Node || !Graph || !Graph->GetEditorGraph()) { return; } TSharedPtr<FPCGEditor> Editor = Graph->GetEditorGraph()->GetEditor().Pin(); if (Editor.IsValid()) { Editor->JumpToNode(Node); } })
280 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
281 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
282 Если (LevelEditor.IsValid())
284   Объявляет — TSharedPtr<SLevelViewport> ActiveVP = LevelEditor->GetActiveViewportInterface();
285   Если (ActiveVP.IsValid())
287     Вызывает ActiveVP->AddOverlayWidget(ManualEditOverlayWidget.ToSharedRef())
288     Записывает в OverlayViewport значение ActiveVP
290   Иначе
292     Вызывает UE_LOGF(LogPCGEditor, Warning, "[ManualEdit] ShowManualEditPanel: No active viewport")
295 Иначе
297   Вызывает UE_LOGF(LogPCGEditor, Warning, "[ManualEdit] ShowManualEditPanel: No LevelEditor found")
```

<a id="sym-585136"></a>

## FPCGManualEditPanelManager::ShowManualEditPanel::__anon88b884130202

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.cpp, строка 202 · function

```
FPCGManualEditPanelManager::ShowManualEditPanel::__anon88b884130202(const FPCGDeltaKey& Key)
```

Лямбда AST · строки 202–207

```
201 Захват лямбды — []
203 Если (FPCGComponentVisualizer* Visualizer = PCG::ManualEditPanel::FindPCGComponentVisualizer())
205   Вызывает Visualizer->RestoreDelta(Key)
```

<a id="sym-585137"></a>

## FPCGManualEditPanelManager::ShowManualEditPanel::__anon88b884130302

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.cpp, строка 210 · function

```
FPCGManualEditPanelManager::ShowManualEditPanel::__anon88b884130302()
```

Лямбда AST · строки 210–215

```
209 Захват лямбды — []
211 Если (FPCGComponentVisualizer* Visualizer = PCG::ManualEditPanel::FindPCGComponentVisualizer())
213   Вызывает Visualizer->RestoreAllDeltas()
```

<a id="sym-585138"></a>

## FPCGManualEditPanelManager::ShowManualEditPanel::__anon88b884130402

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.cpp, строка 218 · function

```
FPCGManualEditPanelManager::ShowManualEditPanel::__anon88b884130402()
```

Лямбда AST · строки 218–223

```
217 Захват лямбды — []
219 Если (FPCGComponentVisualizer* Visualizer = PCG::ManualEditPanel::FindPCGComponentVisualizer())
221   Вызывает Visualizer->ClearActiveSelection()
```

<a id="sym-585139"></a>

## FPCGManualEditPanelManager::ShowManualEditPanel::__anon88b884130502

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.cpp, строка 226 · function

```
FPCGManualEditPanelManager::ShowManualEditPanel::__anon88b884130502(const FPCGDeltaKey& DeltaKey, int32 SubIndex)
```

Лямбда AST · строки 226–231

```
225 Захват лямбды — []
227 Если (FPCGComponentVisualizer* Visualizer = PCG::ManualEditPanel::FindPCGComponentVisualizer())
229   Вызывает Visualizer->SelectElement(DeltaKey, SubIndex)
```

<a id="sym-585140"></a>

## FPCGManualEditPanelManager::ShowManualEditPanel::__anon88b884130602

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.cpp, строка 234 · function

```
FPCGManualEditPanelManager::ShowManualEditPanel::__anon88b884130602()
```

Лямбда AST · строки 234–239

```
233 Захват лямбды — [WeakPanel]
235 Если (TSharedPtr<SPCGManualEditPanel> Panel = WeakPanel.Pin())
237   Вызывает Panel->RefreshActiveExtensionLists()
```

<a id="sym-585141"></a>

## FPCGManualEditPanelManager::ShowManualEditPanel::__anon88b884130702

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.cpp, строка 245 · function

```
FPCGManualEditPanelManager::ShowManualEditPanel::__anon88b884130702(const UPCGNode* SelectedNode)
```

Лямбда AST · строки 245–262

```
244 Захват лямбды — [WeakGraph = TWeakObjectPtr<UPCGGraph>(InGraph)]
246 Объявляет — const UPCGGraph* Graph = WeakGraph.Get();
247 Если (!SelectedNode || !Graph || !Graph->GetEditorGraph())
249   Завершает вызов без значения
252 Объявляет — const TSharedPtr<FPCGEditor> Editor = Graph->GetEditorGraph()->GetEditor().Pin();
253 Если (!Editor.IsValid())
255   Завершает вызов без значения
258 Если (UPCGEditorGraphNodeBase* EditorNode = Graph->GetEditorGraph()->GetEditorNodeFromPCGNode(SelectedNode))
260   Вызывает Editor->SetNodeInspected(EditorNode, /*bValue=*/true)
```

<a id="sym-585142"></a>

## FPCGManualEditPanelManager::ShowManualEditPanel::__anon88b884130802

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.cpp, строка 266 · function

```
FPCGManualEditPanelManager::ShowManualEditPanel::__anon88b884130802(const UPCGNode* Node)
```

Лямбда AST · строки 266–278

```
265 Захват лямбды — [WeakGraph = TWeakObjectPtr<UPCGGraph>(InGraph)]
267 Объявляет — const UPCGGraph* Graph = WeakGraph.Get();
268 Если (!Node || !Graph || !Graph->GetEditorGraph())
270   Завершает вызов без значения
273 Объявляет — TSharedPtr<FPCGEditor> Editor = Graph->GetEditorGraph()->GetEditor().Pin();
274 Если (Editor.IsValid())
276   Вызывает Editor->JumpToNode(Node)
```

<a id="sym-585143"></a>

## FPCGManualEditPanelManager::HideManualEditPanel

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.cpp, строка 301 · function

```
void FPCGManualEditPanelManager::HideManualEditPanel()
```

AST · строки 301–310

```
303 Если (!ensure(!ManualEditPanel.IsValid() || ManualEditPanel->GetMode() != EPCGManualEditPanelMode::ExternallyControlled))
305   Завершает вызов без значения
308 Вызывает DismissManualEditPanel()
309 Вызывает TrackedPCGComponent.Reset()
```

<a id="sym-585144"></a>

## FPCGManualEditPanelManager::DismissManualEditPanel

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.cpp, строка 312 · function

```
void FPCGManualEditPanelManager::DismissManualEditPanel()
```

AST · строки 312–356

```
314 Если (!ensure(!ManualEditPanel.IsValid() || ManualEditPanel->GetMode() != EPCGManualEditPanelMode::ExternallyControlled))
316   Завершает вызов без значения
319 Если (ManualEditOverlayWidget.IsValid())
321   Объявляет — TSharedPtr<SLevelViewport> Viewport = OverlayViewport.Pin();
322   Если (Viewport.IsValid())
324     Вызывает Viewport->RemoveOverlayWidget(ManualEditOverlayWidget.ToSharedRef())
327   Вызывает OverlayViewport.Reset()
330 Объявляет — const UPCGComponent* Component = TrackedPCGComponent.Get();
331 Если (const UPCGGraph* PCGGraph = Component ? Component->GetGraph() : nullptr)
333   Вызывает PCGGraph->ForEachNodeRecursively([](UPCGNode* Node) { if (UPCGSettingsInterface* Settings = Node ? Node->GetSettingsInterface() : nullptr) { if (Settings->IsTemporaryManualEditingEnabled()) { Settings->SetTemporaryManualEditingEnabled(false); // Broadcast through the PCGNode to trigger a full node reconstruct. The editor graph node is not available here. Node->OnNodeChangedDelegate.Broadcast(Node, EPCGChangeType::Cosmetic); } } return true; })
349 Если (FPCGComponentVisualizer* Visualizer = PCG::ManualEditPanel::FindPCGComponentVisualizer())
351   Вызывает Visualizer->ClearActiveSelection()
354 Вызывает ManualEditPanel.Reset()
355 Вызывает ManualEditOverlayWidget.Reset()
```

<a id="sym-585145"></a>

## FPCGManualEditPanelManager::DismissManualEditPanel::__anon88b884130902

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.cpp, строка 334 · function

```
FPCGManualEditPanelManager::DismissManualEditPanel::__anon88b884130902(UPCGNode* Node)
```

Лямбда AST · строки 334–346

```
333 Захват лямбды — []
335 Если (UPCGSettingsInterface* Settings = Node ? Node->GetSettingsInterface() : nullptr)
337   Если (Settings->IsTemporaryManualEditingEnabled())
339     Вызывает Settings->SetTemporaryManualEditingEnabled(false)
341     Вызывает Node->OnNodeChangedDelegate.Broadcast(Node, EPCGChangeType::Cosmetic)
345 Возвращает true
```

<a id="sym-585146"></a>

## FPCGManualEditPanelManager::FPCGManualEditPanelManager

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.h, строка 23 · prototype

```
FPCGManualEditPanelManager::FPCGManualEditPanelManager()
```

[Разбор связанной реализации](symbols-0586.md#sym-585130)

<a id="sym-585147"></a>

## FPCGManualEditPanelManager::~FPCGManualEditPanelManager

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.h, строка 24 · prototype

```
FPCGManualEditPanelManager::~FPCGManualEditPanelManager()
```

[Разбор связанной реализации](symbols-0586.md#sym-585131)

<a id="sym-585148"></a>

## FPCGManualEditPanelManager::FPCGManualEditPanelManager

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.h, строка 26 · prototype

```
FPCGManualEditPanelManager::FPCGManualEditPanelManager(const FPCGManualEditPanelManager &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-585149"></a>

## FPCGManualEditPanelManager::operator =

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.h, строка 27 · prototype

```
FPCGManualEditPanelManager & FPCGManualEditPanelManager::operator =(const FPCGManualEditPanelManager &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-585150"></a>

## FPCGManualEditPanelManager::GetManualEditPanel

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.h, строка 30 · function

```
TSharedPtr<SPCGManualEditPanel> FPCGManualEditPanelManager::GetManualEditPanel() const
```

AST · строки 30–30

```
30 Возвращает ManualEditPanel
```

<a id="sym-585151"></a>

## FPCGManualEditPanelManager::UpdateManualEditPanelVisibility

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.h, строка 33 · prototype

```
void FPCGManualEditPanelManager::UpdateManualEditPanelVisibility()
```

[Разбор связанной реализации](symbols-0586.md#sym-585133)

Комментарий исходника

```
Checks the tracked component and shows/hides the panel as needed.
```

<a id="sym-585152"></a>

## FPCGManualEditPanelManager::OnEditorSelectionChanged

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.h, строка 36 · prototype

```
void FPCGManualEditPanelManager::OnEditorSelectionChanged(UObject * Object)
```

[Разбор связанной реализации](symbols-0586.md#sym-585132)

<a id="sym-585153"></a>

## FPCGManualEditPanelManager::ShowManualEditPanel

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.h, строка 37 · prototype

```
void FPCGManualEditPanelManager::ShowManualEditPanel(UPCGGraph * InGraph)
```

[Разбор связанной реализации](symbols-0586.md#sym-585135)

<a id="sym-585154"></a>

## FPCGManualEditPanelManager::HideManualEditPanel

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.h, строка 38 · prototype

```
void FPCGManualEditPanelManager::HideManualEditPanel()
```

[Разбор связанной реализации](symbols-0586.md#sym-585143)

<a id="sym-585155"></a>

## FPCGManualEditPanelManager::DismissManualEditPanel

Plugins/PCG/Source/PCGEditor/Private/PCGManualEditPanelManager.h, строка 41 · prototype

```
void FPCGManualEditPanelManager::DismissManualEditPanel()
```

[Разбор связанной реализации](symbols-0586.md#sym-585144)

Комментарий исходника

```
Removes the panel overlay and clears transient editing flags, but preserves TrackedPCGComponent so the panel can reappear if a new node is marked.
```

<a id="sym-585156"></a>

## FPCGSettingsDragDropAction::DroppedOnPanel

Plugins/PCG/Source/PCGEditor/Private/PCGSettingsDragDropAction.cpp, строка 9 · function

```
FReply FPCGSettingsDragDropAction::DroppedOnPanel(const TSharedRef<class SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

AST · строки 9–25

```
11 Если (!Graph.GetSchema()->IsA<UPCGEditorGraphSchema>())
13   Возвращает FReply::Unhandled()
16 Объявляет — UPCGEditorGraph* EditorGraph = Cast<UPCGEditorGraph>(&Graph);
17 Если (!ensure(EditorGraph))
19   Возвращает FReply::Unhandled()
22 Вызывает FPCGEditorGraphSchemaAction_NewSettingsElement::MakeSettingsNodesOrContextualMenu(Panel, FDeprecateSlateVector2D(ScreenPosition), &Graph, { SettingsObjectPath }, { FDeprecateSlateVector2D(GraphPosition) }, /*bSelectNewNodes=*/true)
24 Возвращает FReply::Handled()
```

<a id="sym-585157"></a>

## FPCGSettingsDragDropAction::DRAG_DROP_OPERATOR_TYPE

Plugins/PCG/Source/PCGEditor/Private/PCGSettingsDragDropAction.h, строка 15 · prototype

```
FPCGSettingsDragDropAction::DRAG_DROP_OPERATOR_TYPE(FPCGSettingsDragDropAction,FGraphSchemaActionDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-585158"></a>

## FPCGSettingsDragDropAction::New

Plugins/PCG/Source/PCGEditor/Private/PCGSettingsDragDropAction.h, строка 21 · function

```
TSharedRef<FPCGSettingsDragDropAction> FPCGSettingsDragDropAction::New(TSharedPtr<FEdGraphSchemaAction> InAction,const FSoftObjectPath & InSettingsObjectPath)
```

AST · строки 21–28

```
23 Объявляет — TSharedRef<FPCGSettingsDragDropAction> Operation = MakeShareable(new FPCGSettingsDragDropAction);
24 Записывает в Operation->SourceAction значение InAction
25 Записывает в Operation->SettingsObjectPath значение InSettingsObjectPath
26 Вызывает Operation->Construct()
27 Возвращает Operation
```

<a id="sym-585159"></a>

## FPCGSettingsDragDropAction::FPCGSettingsDragDropAction

Plugins/PCG/Source/PCGEditor/Private/PCGSettingsDragDropAction.h, строка 31 · prototype

```
FPCGSettingsDragDropAction::FPCGSettingsDragDropAction()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-585160"></a>

## UPCGVolumeFactory::UPCGVolumeFactory

Plugins/PCG/Source/PCGEditor/Private/PCGVolumeFactory.cpp, строка 19 · function

```
UPCGVolumeFactory::UPCGVolumeFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–25

```
20 Инициализирует — : Super(ObjectInitializer)
22 Записывает в DisplayName значение LOCTEXT("PCGVolumeDisplayName", "PCG Volume")
23 Записывает в NewActorClass значение APCGVolume::StaticClass()
24 Записывает в bUseSurfaceOrientation значение false
```

<a id="sym-585161"></a>

## UPCGVolumeFactory::CanCreateActorFrom

Plugins/PCG/Source/PCGEditor/Private/PCGVolumeFactory.cpp, строка 27 · function

```
bool UPCGVolumeFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 27–41

```
29 Если (UActorFactory::CanCreateActorFrom(AssetData, OutErrorMsg))
31   Возвращает true
34 Если ( AssetData.IsValid() && !AssetData.IsInstanceOf<UPCGGraphInterface>())
36   Записывает в OutErrorMsg значение LOCTEXT("NoPCGGraph", "A valid PCG graph asset must be specified.")
37   Возвращает false
40 Возвращает true
```

<a id="sym-585162"></a>

## UPCGVolumeFactory::PreSpawnActor

Plugins/PCG/Source/PCGEditor/Private/PCGVolumeFactory.cpp, строка 43 · function

```
bool UPCGVolumeFactory::PreSpawnActor(UObject * Asset,FTransform & InOutLocation)
```

AST · строки 43–56

```
45 Если (Super::PreSpawnActor(Asset, InOutLocation))
47   Если (const UPCGEngineSettings* Settings = GetDefault<UPCGEngineSettings>())
49     Вызывает InOutLocation.SetScale3D(Settings->VolumeScale)
52   Возвращает true
55 Возвращает false
```

<a id="sym-585163"></a>

## UPCGVolumeFactory::PostPlaceAsset

Plugins/PCG/Source/PCGEditor/Private/PCGVolumeFactory.cpp, строка 58 · function

```
void UPCGVolumeFactory::PostPlaceAsset(TArrayView<const FTypedElementHandle> InElementHandles,const FAssetPlacementInfo & InPlacementInfo,const FPlacementOptions & InPlacementOptions)
```

AST · строки 58–115

```
60 Вызывает Super::PostPlaceAsset(InElementHandles, InPlacementInfo, InPlacementOptions)
63 Если (InPlacementOptions.bIsCreatingPreviewElements)
65   Завершает вызов без значения
68 Перебор — for (const FTypedElementHandle& PlacedElement : InElementHandles)
70   Объявляет — TTypedElement<ITypedElementObjectInterface> ObjectInterface = UTypedElementRegistry::GetInstance()->GetElement<ITypedElementObjectInterface>(PlacedElement);
71   Объявляет — AActor* NewActor = ObjectInterface ? ObjectInterface.GetObjectAs<AActor>() : nullptr;
72   Если (!NewActor)
74     Переходит к следующей итерации — continue;
77   Объявляет — UPCGGraphInterface* PCGGraph = Cast<UPCGGraphInterface>(InPlacementInfo.AssetToPlace.GetAsset());
78   Объявляет — const UPCGEngineSettings* Settings = GetDefault<UPCGEngineSettings>();
79   Если (!PCGGraph || !Settings)
81     Переходит к следующей итерации — continue;
84   Объявляет — const APCGVolume* PCGVolume = CastChecked<APCGVolume>(NewActor);
85   Объявляет — UPCGComponent* PCGComponent = CastChecked<UPCGComponent>(PCGVolume->GetComponentByClass(UPCGComponent::StaticClass()));
86   Вызывает PCGComponent->SetGraph(PCGGraph)
88   Если (Settings->bGenerateOnDrop)
90     Если (UPCGSubsystem* Subsystem = PCGComponent->GetSubsystem())
92       Объявляет — TWeakObjectPtr<UPCGComponent> ComponentPtr(PCGComponent);
97       Вызывает Subsystem->ScheduleGeneric([ComponentPtr]() { if (UPCGComponent* Component = ComponentPtr.Get()) { // If the component is not valid anymore, just early out. if (!IsValid(Component)) { return true; } Component->Generate(); } return true; }, PCGComponent, /*TaskDependencies=*/{})
```

<a id="sym-585164"></a>

## UPCGVolumeFactory::PostPlaceAsset::__anonc9b79ad40102

Plugins/PCG/Source/PCGEditor/Private/PCGVolumeFactory.cpp, строка 98 · function

```
UPCGVolumeFactory::PostPlaceAsset::__anonc9b79ad40102()
```

Лямбда AST · строки 98–111

```
97 Захват лямбды — [ComponentPtr]
99 Если (UPCGComponent* Component = ComponentPtr.Get())
102   Если (!IsValid(Component))
104     Возвращает true
107   Вызывает Component->Generate()
110 Возвращает true
```

<a id="sym-585165"></a>

## UPCGVolumeFactory::PostPlaceAsset::__anonc9b79ad40202

Plugins/PCG/Source/PCGEditor/Private/PCGVolumeFactory.cpp, строка 111 · function

```
UPCGVolumeFactory::PostPlaceAsset::__anonc9b79ad40202()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-585165)

<a id="sym-585166"></a>

## UPCGVolumeFactory::GetAssetFromActorInstance

Plugins/PCG/Source/PCGEditor/Private/PCGVolumeFactory.cpp, строка 117 · function

```
UObject * UPCGVolumeFactory::GetAssetFromActorInstance(AActor * ActorInstance)
```

AST · строки 117–122

```
119 Объявляет — const APCGVolume* PCGVolume = CastChecked<APCGVolume>(ActorInstance);
120 Объявляет — const UPCGComponent* PCGComponent = PCGVolume->GetComponentByClass<UPCGComponent>();
121 Возвращает PCGComponent ? PCGComponent->GetGraph() : nullptr
```

<a id="sym-585167"></a>

## UPCGVolumeFactory::UPCGVolumeFactory

Plugins/PCG/Source/PCGEditor/Private/PCGVolumeFactory.h, строка 18 · prototype

```
UPCGVolumeFactory::UPCGVolumeFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0586.md#sym-585160)

<a id="sym-585168"></a>

## UPCGVolumeFactory::CanCreateActorFrom

Plugins/PCG/Source/PCGEditor/Private/PCGVolumeFactory.h, строка 21 · prototype

```
bool UPCGVolumeFactory::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0586.md#sym-585161)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-585169"></a>

## UPCGVolumeFactory::PreSpawnActor

Plugins/PCG/Source/PCGEditor/Private/PCGVolumeFactory.h, строка 22 · prototype

```
bool UPCGVolumeFactory::PreSpawnActor(UObject * Asset,FTransform & InOutLocation)
```

[Разбор связанной реализации](symbols-0586.md#sym-585162)

<a id="sym-585170"></a>

## UPCGVolumeFactory::PostPlaceAsset

Plugins/PCG/Source/PCGEditor/Private/PCGVolumeFactory.h, строка 23 · prototype

```
void UPCGVolumeFactory::PostPlaceAsset(TArrayView<const FTypedElementHandle> InElementHandles,const FAssetPlacementInfo & InPlacementInfo,const FPlacementOptions & InPlacementOptions)
```

[Разбор связанной реализации](symbols-0586.md#sym-585163)

<a id="sym-585171"></a>

## UPCGVolumeFactory::GetAssetFromActorInstance

Plugins/PCG/Source/PCGEditor/Private/PCGVolumeFactory.h, строка 24 · prototype

```
UObject * UPCGVolumeFactory::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-0586.md#sym-585166)

<a id="sym-585172"></a>

## SPCGEditorGraphNodePin::Construct

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.cpp, строка 27 · function

```
void SPCGEditorGraphNodePin::Construct(const FArguments & InArgs,UEdGraphPin * InPin)
```

AST · строки 27–286

```
33 Записывает в bUsePinColorForText значение InArgs._UsePinColorForText
34 Вызывает this->SetCursor(EMouseCursor::Default)
36 Записывает в GraphPinObj значение InPin
37 Вызывает check(GraphPinObj != NULL)
39 Объявляет — const UEdGraphSchema* Schema = GraphPinObj->GetSchema();
40 Вызывает checkf( Schema, TEXT("Missing schema for pin: %s with outer: %s of type %s"), *(GraphPinObj->GetName()), GraphPinObj->GetOuter() ? *(GraphPinObj->GetOuter()->GetName()) : TEXT("NULL OUTER"), GraphPinObj->GetOuter() ? *(GraphPinObj->GetOuter()->GetClass()->GetName()) : TEXT("NULL OUTER") )
48 Объявляет — const bool bIsInput = (GetDirection() == EGPD_Input);
49 Объявляет — const FSlateColor PinColor = GetPinColor();
50 Объявляет — const FSlateColor PinTextColor = GetPinTextColor();
53 Объявляет — TSharedPtr<SImage> RequiredPinIconWidget;
54 Объявляет — float RequiredPinMarkerWidth = 0.0f;
55 Объявляет — bool bDisplayPinMarker = false;
56 Если (bIsInput)
58   Объявляет — const FSlateBrush* RequiredPinMarkerIcon = FPCGEditorStyle::Get().GetBrush(PCGEditorStyleConstants::Pin_Required);
59   Записывает в RequiredPinMarkerWidth значение RequiredPinMarkerIcon ? RequiredPinMarkerIcon->GetImageSize().X : 8.0f
60   Записывает в bDisplayPinMarker значение ShouldDisplayAsRequiredForExecution()
62   Записывает в RequiredPinIconWidget значение SNew(SImage) .Image(bDisplayPinMarker ? RequiredPinMarkerIcon : FAppStyle::GetNoBrush()) .ColorAndOpacity(PinColor)
69 Объявляет — TSharedRef<SWidget> PinWidgetRef = SNew(SLayeredImage, GetSecondaryPinIcon(), GetSecondaryPinColor()) .Image(MakeAttributeSP(this, &SPCGEditorGraphNodePin::GetPinIcon)) .ColorAndOpacity(PinColor);
73 Записывает в PinImage значение PinWidgetRef
75 Вызывает PinWidgetRef->SetCursor( TAttribute<TOptional<EMouseCursor::Type>>::Create( TAttribute<TOptional<EMouseCursor::Type>>::FGetter::CreateRaw(this, &SPCGEditorGraphNodePin::GetPinCursor) ) )
82 Объявляет — static const FName NAME_NoBorder("NoBorder");
83 Объявляет — TSharedRef<SWidget> PinStatusIndicator = SNew(SButton) .ButtonStyle(FAppStyle::Get(), NAME_NoBorder) .Visibility(this, &SPCGEditorGraphNodePin::GetPinStatusIconVisibility) .ContentPadding(0) .OnClicked(this, &SPCGEditorGraphNodePin::ClickedOnPinStatusIcon) [ SNew(SImage) .Image(this, &SPCGEditorGraphNodePin::GetPinStatusIcon) ];
94 Объявляет — TSharedRef<SWidget> LabelWidget = SNullWidget::NullWidget;
96 Если (InArgs._IsRenameable)
98   Вызывает SAssignNew(InlineEditableLabel, SInlineEditableTextBlock) .Text(GetPinLabel()) .Style(FPCGEditorStyle::Get(), "PCG.Node.NodeTitleInlineEditableText") .Visibility(InArgs._ShowLabel ? EVisibility::Visible : EVisibility::Collapsed) .ColorAndOpacity(PinTextColor) .OnVerifyTextChanged(this, &SPCGEditorGraphNodePin::OnVerifyPinLabelChanged) .OnTextCommitted(this, &SPCGEditorGraphNodePin::OnPinLabelCommitted) .IsReadOnly(false) .MultiLine(false)
108   Записывает в LabelWidget значение InlineEditableLabel.ToSharedRef()
110 Иначе
112   Записывает в LabelWidget значение SNew(STextBlock) .Text(GetPinLabel()) .TextStyle(FAppStyle::Get(), InArgs._PinLabelStyle) .Visibility(InArgs._ShowLabel ? EVisibility::Visible : EVisibility::Collapsed) .ColorAndOpacity(PinTextColor)
120 Записывает в LabelAndValue значение SNew(SWrapBox) .PreferredSize(150.f)
124 Объявляет — TSharedPtr<SImage> ExtraPinIconWidget;
125 Объявляет — FName ExtraPinIcon;
126 Объявляет — FText ExtraPinIconTooltip;
127 Если (GetExtraIcon(ExtraPinIcon, ExtraPinIconTooltip))
129   Записывает в ExtraPinIconWidget значение SNew(SImage) .Image(FAppStyle::GetBrush(ExtraPinIcon)) .ColorAndOpacity(PinTextColor)
133   Если (!ExtraPinIconTooltip.IsEmpty())
135     Вызывает ExtraPinIconWidget->SetToolTipText(ExtraPinIconTooltip)
139 Если (!bIsInput)
141   Операция — LabelAndValue->AddSlot() .VAlign(VAlign_Center) [ PinStatusIndicator ]
147   Операция — LabelAndValue->AddSlot() .VAlign(VAlign_Center) [ LabelWidget ]
153   Если (ExtraPinIconWidget.IsValid())
155     Операция — LabelAndValue->AddSlot() .Padding(5, 0, 0, 0) .VAlign(VAlign_Center) [ ExtraPinIconWidget.ToSharedRef() ]
163 Иначе
165   Если (ExtraPinIconWidget.IsValid())
167     Операция — LabelAndValue->AddSlot() .Padding(0, 0, 5, 0) .VAlign(VAlign_Center) [ ExtraPinIconWidget.ToSharedRef() ]
175   Операция — LabelAndValue->AddSlot() .VAlign(VAlign_Center) [ LabelWidget ]
181   Записывает в ValueWidget значение GetDefaultValueWidget()
183   Если (ValueWidget != SNullWidget::NullWidget)
185     Объявляет — TSharedPtr<SBox> ValueBox;
186     Операция — LabelAndValue->AddSlot() .Padding(FMargin(InArgs._SideToSideMargin, 0, 0, 0)) .VAlign(VAlign_Center) [ SAssignNew(ValueBox, SBox) [ ValueWidget.ToSharedRef() ] ]
196     Если (!DoesWidgetHandleSettingEditingEnabled())
198       Вызывает ValueBox->SetEnabled(IsEditingEnabled())
202   Операция — LabelAndValue->AddSlot() .VAlign(VAlign_Center) [ PinStatusIndicator ]
209 Объявляет — TSharedPtr<SHorizontalBox> PinContent;
210 Если (bIsInput)
213   Записывает в FullPinHorizontalRowWidget значение PinContent = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ RequiredPinIconWidget.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(bDisplayPinMarker ? 0.0f : RequiredPinMarkerWidth, 0, InArgs._SideToSideMargin, 0) [ PinWidgetRef ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ LabelAndValue.ToSharedRef() ]
235 Иначе
238   Записывает в FullPinHorizontalRowWidget значение PinContent = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ LabelAndValue.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(InArgs._SideToSideMargin, 0, 0, 0) [ PinWidgetRef ]
256 Вызывает SBorder::Construct(SBorder::FArguments() .BorderImage(this, &SPCGEditorGraphNodePin::GetPinBorder) // Requires dynamic lambda .BorderBackgroundColor(this, &SPCGEditorGraphNodePin::GetHighlightColor) // Requires dynamic lambda .OnMouseButtonDown(this, &SPCGEditorGraphNodePin::OnPinNameMouseDown) // Requires dynamic lambda .Padding(0) // NOTE: This is different from base class implementation [ SNew(SBorder) .BorderImage(CachedImg_Pin_DiffOutline) .BorderBackgroundColor(this, &SPCGEditorGraphNodePin::GetPinDiffColor) // Requires dynamic lambda .Padding(0) // NOTE: This is different from base class implementation [ SNew(SLevelOfDetailBranchNode) .UseLowDetailSlot(this, &SPCGEditorGraphNodePin::UseLowDetailPinNames) // Requires dynamic lambda .LowDetail() [ //@TODO: Try creating a pin-colored line replacement that doesn't measure text / call delegates but still renders PinWidgetRef ] .HighDetail() [ PinContent.ToSharedRef() ] ] ])
281 Объявляет — TSharedPtr<IToolTip> TooltipWidget = SNew(SToolTip) .Text(GetTooltipText());
285 Вызывает SetToolTip(TooltipWidget)
```

<a id="sym-585173"></a>

## SPCGEditorGraphNodePin::GetPCGNodeAndPin

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.cpp, строка 288 · function

```
void SPCGEditorGraphNodePin::GetPCGNodeAndPin(const UPCGNode * & OutNode,const UPCGPin * & OutPin) const
```

AST · строки 288–308

```
290 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
291 Если (GraphPin && !GraphPin->IsPendingKill())
293   Объявляет — const UPCGEditorGraphNodeBase* EditorNode = CastChecked<const UPCGEditorGraphNodeBase>(GraphPinObj->GetOwningNode());
295   Записывает в OutNode значение EditorNode ? EditorNode->GetPCGNode() : nullptr
297   Записывает в OutPin значение OutNode ? OutNode->GetInputPin(GraphPin->GetFName()) : nullptr
298   Если (!OutPin)
300     Записывает в OutPin значение OutNode ? OutNode->GetOutputPin(GraphPin->GetFName()) : nullptr
303 Иначе
305   Записывает в OutNode значение nullptr
306   Записывает в OutPin значение nullptr
```

<a id="sym-585174"></a>

## SPCGEditorGraphNodePin::ApplyUnusedPinStyle

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.cpp, строка 310 · function

```
void SPCGEditorGraphNodePin::ApplyUnusedPinStyle(FSlateColor & InOutColor) const
```

AST · строки 310–340

```
312 Объявляет — const UPCGPin* PCGPin = nullptr;
313 Объявляет — const UPCGNode* PCGNode = nullptr;
314 Вызывает GetPCGNodeAndPin(PCGNode, PCGPin)
316 Объявляет — bool bPinDisabled = false;
319 Объявляет — const UEdGraphPin* Pin = GetPinObj();
320 Если (Pin && Pin->Direction == EEdGraphPinDirection::EGPD_Output)
322   Если (const UPCGEditorGraphNodeBase* Node = Cast<UPCGEditorGraphNodeBase>(Pin ? Pin->GetOwningNode() : nullptr))
326     Если (!Node->IsDisplayAsDisabledForced())
328       Записывает в bPinDisabled значение !Node->IsOutputPinActive(Pin)
334 Если (bPinDisabled || (PCGPin && PCGNode && !PCGNode->IsPinUsedByNodeExecution(PCGPin)))
336   Объявляет — FLinearColor Color = InOutColor.GetSpecifiedColor();
337   Обновляет Color.A операцией *= с 0.5
338   Записывает в InOutColor значение Color
```

<a id="sym-585175"></a>

## SPCGEditorGraphNodePin::GetPinColor

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.cpp, строка 342 · function

```
FSlateColor SPCGEditorGraphNodePin::GetPinColor() const
```

AST · строки 342–349

```
344 Объявляет — FSlateColor Color = SGraphPin::GetPinColor();
346 Вызывает ApplyUnusedPinStyle(Color)
348 Возвращает Color
```

<a id="sym-585176"></a>

## SPCGEditorGraphNodePin::GetPinTextColor

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.cpp, строка 351 · function

```
FSlateColor SPCGEditorGraphNodePin::GetPinTextColor() const
```

AST · строки 351–358

```
353 Объявляет — FSlateColor Color = SGraphPin::GetPinTextColor();
355 Вызывает ApplyUnusedPinStyle(Color)
357 Возвращает Color
```

<a id="sym-585177"></a>

## SPCGEditorGraphNodePin::GetLabelStyle

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.cpp, строка 360 · function

```
FName SPCGEditorGraphNodePin::GetLabelStyle(FName DefaultLabelStyle) const
```

AST · строки 360–376

```
362 Объявляет — const UPCGPin* PCGPin = nullptr;
363 Объявляет — const UPCGNode* PCGNode = nullptr;
364 Объявляет — FName LabelStyle = NAME_None;
366 Вызывает GetPCGNodeAndPin(PCGNode, PCGPin)
368 Объявляет — const UPCGSettings* Settings = PCGNode ? PCGNode->GetSettings() : nullptr;
370 Если (!PCGPin || !Settings || !Settings->GetPinLabelStyle(PCGPin, LabelStyle))
372   Записывает в LabelStyle значение DefaultLabelStyle
375 Возвращает LabelStyle
```

<a id="sym-585178"></a>

## SPCGEditorGraphNodePin::GetExtraIcon

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.cpp, строка 378 · function

```
bool SPCGEditorGraphNodePin::GetExtraIcon(FName & OutExtraIcon,FText & OutTooltip) const
```

AST · строки 378–387

```
380 Объявляет — const UPCGPin* PCGPin = nullptr;
381 Объявляет — const UPCGNode* PCGNode = nullptr;
383 Вызывает GetPCGNodeAndPin(PCGNode, PCGPin)
385 Объявляет — const UPCGSettings* Settings = PCGNode ? PCGNode->GetSettings() : nullptr;
386 Возвращает (PCGPin && Settings) ? Settings->GetPinExtraIcon(PCGPin, OutExtraIcon, OutTooltip) : false
```

<a id="sym-585179"></a>

## SPCGEditorGraphNodePin::ShouldDisplayAsRequiredForExecution

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.cpp, строка 389 · function

```
bool SPCGEditorGraphNodePin::ShouldDisplayAsRequiredForExecution() const
```

AST · строки 389–418

```
391 Объявляет — const UPCGPin* PCGPin = nullptr;
392 Объявляет — const UPCGNode* PCGNode = nullptr;
393 Вызывает GetPCGNodeAndPin(PCGNode, PCGPin)
396 Если (!PCGPin || !PCGNode || PCGPin->Properties.IsAdvancedPin())
398   Возвращает false
401 Если (PCGNode->IsInputPinRequiredByExecution(PCGPin))
403   Возвращает true
406 Объявляет — const UPCGSettings* Settings = PCGNode->GetSettings();
407 Если (Settings && Settings->CanCullTaskIfUnwired())
411   Возвращает !Algo::AnyOf(PCGNode->GetInputPins(), [PCGPin](UPCGPin* InOtherPin) { return InOtherPin && InOtherPin != PCGPin && !InOtherPin->Properties.IsAdvancedPin(); })
417 Возвращает false
```

<a id="sym-585180"></a>

## SPCGEditorGraphNodePin::ShouldDisplayAsRequiredForExecution::__anonbb472f660102

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.cpp, строка 412 · function

```
SPCGEditorGraphNodePin::ShouldDisplayAsRequiredForExecution::__anonbb472f660102(UPCGPin* InOtherPin)
```

Лямбда AST · строки 412–414

```
411 Захват лямбды — [PCGPin]
413 Возвращает InOtherPin && InOtherPin != PCGPin && !InOtherPin->Properties.IsAdvancedPin()
```

<a id="sym-585181"></a>

## SPCGEditorGraphNodePin::SetPinDefaultValue

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.cpp, строка 420 · function

```
bool SPCGEditorGraphNodePin::SetPinDefaultValue(const FString & NewValue)
```

AST · строки 420–439

```
422 Если (!GraphPinObj || GraphPinObj->IsPendingKill() || GraphPinObj->DefaultValue == NewValue)
424   Возвращает false
427 Объявляет — const UEdGraphSchema* Schema = GraphPinObj->GetSchema();
428 Если (!Schema)
430   Возвращает false
433 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("PCGGraphEditor", "ChangePinDefaultValue", "Change Pin Default Value"));
434 Вызывает GraphPinObj->Modify()
435 Вызывает Schema->TrySetDefaultValue(*GraphPinObj, NewValue)
436 Вызывает OnModifyDelegate.ExecuteIfBound()
438 Возвращает true
```

<a id="sym-585182"></a>

## SPCGEditorGraphNodePin::EnterLabelEditMode

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.cpp, строка 441 · function

```
void SPCGEditorGraphNodePin::EnterLabelEditMode()
```

AST · строки 441–447

```
443 Если (InlineEditableLabel.IsValid())
445   Вызывает InlineEditableLabel->EnterEditingMode()
```

<a id="sym-585183"></a>

## SPCGEditorGraphNodePin::OnVerifyPinLabelChanged

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.cpp, строка 449 · function

```
bool SPCGEditorGraphNodePin::OnVerifyPinLabelChanged(const FText & InText,FText & OutErrorMessage)
```

AST · строки 449–491

```
451 Объявляет — using namespace PCGEditorGraphNodePin;
453 Объявляет — const FString NewName = InText.ToString();
455 Если (NewName.IsEmpty())
457   Записывает в OutErrorMessage значение NSLOCTEXT("PCGGraphEditor", "EmptyPinName", "Pin name cannot be empty.")
458   Возвращает false
461 Если (NewName.Len() > Constants::MaxPinLabelLength)
463   Записывает в OutErrorMessage значение FText::Format(NSLOCTEXT("PCGGraphEditor", "PinNameTooLong", "Pin name cannot exceed {0} characters."), Constants::MaxPinLabelLength)
464   Возвращает false
468 Если (!FName::IsValidXName(NewName, INVALID_OBJECTNAME_CHARACTERS, &OutErrorMessage))
470   Возвращает false
474 Если (const UEdGraphPin* Pin = GetPinObj())
476   Если (const UEdGraphNode* Node = Pin->GetOwningNode())
478     Объявляет — const FName NewLabel(*NewName);
479     Перебор — for (const UEdGraphPin* OtherPin : Node->GetAllPins())
481       Если (OtherPin != Pin && OtherPin->Direction == Pin->Direction && OtherPin->PinName == NewLabel)
483         Записывает в OutErrorMessage значение NSLOCTEXT("PCGGraphEditor", "DuplicatePinName", "A pin with this name already exists.")
484         Возвращает false
490 Возвращает true
```

<a id="sym-585184"></a>

## SPCGEditorGraphNodePin::OnPinLabelCommitted

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.cpp, строка 493 · function

```
void SPCGEditorGraphNodePin::OnPinLabelCommitted(const FText & InText,ETextCommit::Type CommitType)
```

AST · строки 493–516

```
495 Если (CommitType == ETextCommit::OnCleared)
497   Завершает вызов без значения
500 Объявляет — UEdGraphPin* Pin = GetPinObj();
501 Если (!Pin || InText.IsEmpty())
503   Завершает вызов без значения
506 Объявляет — const FName NewLabel(*InText.ToString());
507 Если (NewLabel == Pin->PinName)
509   Завершает вызов без значения
512 Если (UPCGEditorGraphNodeBase* EditorNode = Cast<UPCGEditorGraphNodeBase>(Pin->GetOwningNode()))
514   Вызывает EditorNode->OnUserRenameDynamicPin(Pin, NewLabel)
```

<a id="sym-585185"></a>

## SPCGEditorGraphNodePin::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.h, строка 15 · function

```
SPCGEditorGraphNodePin::SLATE_BEGIN_ARGS(SPCGEditorGraphNodePin)
```

AST · строки 15–21

```
16 Инициализирует — : _PinLabelStyle(NAME_DefaultPinLabelStyle) , _SideToSideMargin(5.0f) , _UsePinColorForText(false) , _ShowLabel(true) , _IsRenameable(false)
21 Пустое тело функции.
```

<a id="sym-585186"></a>

## SPCGEditorGraphNodePin::SLATE_ARGUMENT

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.h, строка 23 · prototype

```
SPCGEditorGraphNodePin::SLATE_ARGUMENT(FName,PinLabelStyle)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-585187"></a>

## SPCGEditorGraphNodePin::GetPinColor

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.h, строка 33 · prototype

```
FSlateColor SPCGEditorGraphNodePin::GetPinColor() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585175)

<a id="sym-585188"></a>

## SPCGEditorGraphNodePin::GetPinTextColor

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.h, строка 34 · prototype

```
FSlateColor SPCGEditorGraphNodePin::GetPinTextColor() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585176)

<a id="sym-585189"></a>

## SPCGEditorGraphNodePin::GetLabelStyle

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.h, строка 35 · prototype

```
FName SPCGEditorGraphNodePin::GetLabelStyle(FName DefaultLabelStyle) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585177)

<a id="sym-585190"></a>

## SPCGEditorGraphNodePin::GetExtraIcon

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.h, строка 36 · prototype

```
bool SPCGEditorGraphNodePin::GetExtraIcon(FName & OutExtraIcon,FText & OutTooltip) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585178)

<a id="sym-585191"></a>

## SPCGEditorGraphNodePin::ShouldDisplayAsRequiredForExecution

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.h, строка 39 · prototype

```
bool SPCGEditorGraphNodePin::ShouldDisplayAsRequiredForExecution() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585179)

Комментарий исходника

```
Whether pin is required to be connected for execution.
```

<a id="sym-585192"></a>

## SPCGEditorGraphNodePin::EnterLabelEditMode

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.h, строка 42 · prototype

```
void SPCGEditorGraphNodePin::EnterLabelEditMode()
```

[Разбор связанной реализации](symbols-0586.md#sym-585182)

Комментарий исходника

```
Enters inline edit mode on the pin label. Only valid for renameable dynamic pins.
```

<a id="sym-585193"></a>

## SPCGEditorGraphNodePin::SetPinDefaultValue

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.h, строка 46 · prototype

```
bool SPCGEditorGraphNodePin::SetPinDefaultValue(const FString & NewValue)
```

[Разбор связанной реализации](symbols-0586.md#sym-585181)

Комментарий исходника

```
Sets pin default value inside a scoped transaction if the value changed. Returns true if the value was set.
```

<a id="sym-585194"></a>

## SPCGEditorGraphNodePin::ApplyUnusedPinStyle

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.h, строка 51 · prototype

```
void SPCGEditorGraphNodePin::ApplyUnusedPinStyle(FSlateColor & InOutColor) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585174)

<a id="sym-585195"></a>

## SPCGEditorGraphNodePin::GetPCGNodeAndPin

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.h, строка 52 · prototype

```
void SPCGEditorGraphNodePin::GetPCGNodeAndPin(const UPCGNode * & OutNode,const UPCGPin * & OutPin) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585173)

<a id="sym-585196"></a>

## SPCGEditorGraphNodePin::OnVerifyPinLabelChanged

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.h, строка 54 · prototype

```
bool SPCGEditorGraphNodePin::OnVerifyPinLabelChanged(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0586.md#sym-585183)

<a id="sym-585197"></a>

## SPCGEditorGraphNodePin::OnPinLabelCommitted

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphNodePin.h, строка 55 · prototype

```
void SPCGEditorGraphNodePin::OnPinLabelCommitted(const FText & InText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0586.md#sym-585184)

<a id="sym-585198"></a>

## SPCGEditorGraphPinBool::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinBool.h, строка 16 · function

```
SPCGEditorGraphPinBool::SLATE_BEGIN_ARGS(SPCGEditorGraphPinBool)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-585199"></a>

## SPCGEditorGraphPinBool::SLATE_END_ARGS

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinBool.h, строка 17 · function

```
SPCGEditorGraphPinBool::SLATE_END_ARGS()
```

Границы Ctags · строки 17–23

```
21 Записывает в OnModifyDelegate значение std::move(OnModify)
22 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InPin)
```

<a id="sym-585200"></a>

## SPCGEditorGraphPinBool::GetDefaultValueWidget

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinBool.h, строка 27 · function

```
TSharedRef<SWidget> SPCGEditorGraphPinBool::GetDefaultValueWidget()
```

AST · строки 27–34

```
29 Возвращает SNew(SCheckBox) .IsChecked(this, &SPCGEditorGraphPinBool::IsDefaultValueChecked) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable) .OnCheckStateChanged(this, &SPCGEditorGraphPinBool::OnDefaultValueCheckBoxChanged) .Visibility(this, &SGraphPin::GetDefaultValueVisibility)
```

<a id="sym-585201"></a>

## SPCGEditorGraphPinBool::IsDefaultValueChecked

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinBool.h, строка 39 · function

```
ECheckBoxState SPCGEditorGraphPinBool::IsDefaultValueChecked() const
```

AST · строки 39–43

```
41 Объявляет — FString CurrentValue = GraphPinObj->GetDefaultAsString();
42 Возвращает CurrentValue.ToBool() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-585202"></a>

## SPCGEditorGraphPinBool::OnDefaultValueCheckBoxChanged

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinBool.h, строка 46 · function

```
void SPCGEditorGraphPinBool::OnDefaultValueCheckBoxChanged(const ECheckBoxState InIsChecked) const
```

AST · строки 46–61

```
48 Если (GraphPinObj->IsPendingKill())
50   Завершает вызов без значения
53 Объявляет — const FString BoolString = (InIsChecked == ECheckBoxState::Checked) ? TEXT("true") : TEXT("false");
54 Если (GraphPinObj->GetDefaultAsString() != BoolString)
56   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("PCGGraphEditor", "ChangeBoolPinValue", "Change Bool Pin Value"));
57   Вызывает GraphPinObj->Modify()
58   Вызывает OnModifyDelegate.ExecuteIfBound()
59   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, BoolString)
```

<a id="sym-585203"></a>

## SPCGEditorGraphPinNumSlider::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinNumSlider.h, строка 20 · function

```
SPCGEditorGraphPinNumSlider::SLATE_BEGIN_ARGS(SPCGEditorGraphPinNumSlider)
```

AST · строки 20–25

```
21 Инициализирует — : _PinProperty(nullptr) , _MinDesiredBoxWidth(60.0f) , _MaxDesiredBoxWidth(400.f) , _ShouldShowDisabledWhenConnected(true)
25 Пустое тело функции.
```

<a id="sym-585204"></a>

## SPCGEditorGraphPinNumSlider::SLATE_ARGUMENT

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinNumSlider.h, строка 27 · function

```
SPCGEditorGraphPinNumSlider::SLATE_ARGUMENT(FProperty *,PinProperty)
```

Границы Ctags · строки 27–42

```
36 Записывает в MinDesiredBoxWidth значение InArgs._MinDesiredBoxWidth
37 Записывает в MaxDesiredBoxWidth значение InArgs._MaxDesiredBoxWidth
38 Записывает в bShouldHideWhenConnected значение InArgs._ShouldShowDisabledWhenConnected
39 Записывает в OnModifyDelegate значение std::move(OnModify)
41 Вызывает SPCGEditorGraphNodePin::Construct(SPCGEditorGraphNodePin::FArguments(), InPin)
```

<a id="sym-585205"></a>

## SPCGEditorGraphPinNumSlider::GetDefaultValueWidget

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinNumSlider.h, строка 45 · function

```
TSharedRef<SWidget> SPCGEditorGraphPinNumSlider::GetDefaultValueWidget()
```

AST · строки 45–78

```
48 Объявляет — TNumericPropertyParams<NumericType> NumericPropertyParams(/*Property=*/nullptr, /*MetaDataGetter=*/nullptr);
51 Записывает в CachedValue значение GetNumericValue().GetValue()
53 Возвращает SNew(SBox) .MinDesiredWidth(MinDesiredBoxWidth) .MaxDesiredWidth(400) [ SNew(SNumericEntryBox<NumericType>) .EditableTextBoxStyle(FAppStyle::Get(), "Graph.EditableTextBox") .BorderForegroundColor(FSlateColor::UseForeground()) .Visibility(this, &SPCGEditorGraphPinNumSlider::GetDefaultValueVisibility) .IsEnabled(this, &SPCGEditorGraphPinNumSlider::GetDefaultValueIsEditable) .Value(this, &SPCGEditorGraphPinNumSlider::GetNumericValue) .MinValue(NumericPropertyParams.MinValue) .MaxValue(NumericPropertyParams.MaxValue) .MinSliderValue(NumericPropertyParams.MinSliderValue) .MaxSliderValue(NumericPropertyParams.MaxSliderValue) .SliderExponent(NumericPropertyParams.SliderExponent) .Delta(NumericPropertyParams.Delta) .LinearDeltaSensitivity(NumericPropertyParams.GetLinearDeltaSensitivityAttribute()) .AllowWheel(true) .WheelStep(NumericPropertyParams.WheelStep) .AllowSpin(true) .OnValueCommitted(this, &SPCGEditorGraphPinNumSlider::OnValueCommitted) .OnValueChanged(this, &SPCGEditorGraphPinNumSlider::OnValueChanged) .OnBeginSliderMovement(this, &SPCGEditorGraphPinNumSlider::OnBeginSliderMovement) .OnEndSliderMovement(this, &SPCGEditorGraphPinNumSlider::OnEndSliderMovement) ]
```

<a id="sym-585206"></a>

## SPCGEditorGraphPinNumSlider::OnValueChanged

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinNumSlider.h, строка 83 · function

```
void SPCGEditorGraphPinNumSlider::OnValueChanged(NumericType NewValue)
```

Выполняет присваивание SliderValue из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–86

```
85 Записывает в SliderValue значение NewValue
```

<a id="sym-585207"></a>

## SPCGEditorGraphPinNumSlider::OnValueCommitted

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinNumSlider.h, строка 88 · function

```
void SPCGEditorGraphPinNumSlider::OnValueCommitted(NumericType NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 88–103

```
90 Если (GraphPinObj->IsPendingKill())
92   Завершает вызов без значения
95 Если (CachedValue != NewValue)
97   Записывает в CachedValue значение NewValue
98   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("PCGGraphEditor", "ChangePinNumberValue", "Change Pin Number Value"));
99   Вызывает GraphPinObj->Modify()
100   Вызывает OnModifyDelegate.ExecuteIfBound()
101   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, *LexToSanitizedString(NewValue))
```

<a id="sym-585208"></a>

## SPCGEditorGraphPinNumSlider::OnBeginSliderMovement

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinNumSlider.h, строка 108 · function

```
void SPCGEditorGraphPinNumSlider::OnBeginSliderMovement()
```

AST · строки 108–114

```
110 Вызывает GEditor->BeginTransaction(NSLOCTEXT("PCGGraphEditor", "ChangeNumberPinValueSlider", "Change Number Pin Value Slider"))
111 Вызывает GraphPinObj->Modify()
112 Записывает в SliderValue значение GetNumericValue().GetValue()
113 Записывает в bIsUsingSlider значение true
```

<a id="sym-585209"></a>

## SPCGEditorGraphPinNumSlider::OnEndSliderMovement

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinNumSlider.h, строка 119 · function

```
void SPCGEditorGraphPinNumSlider::OnEndSliderMovement(NumericType NewValue)
```

AST · строки 119–123

```
121 Записывает в bIsUsingSlider значение false
122 Вызывает GEditor->EndTransaction()
```

<a id="sym-585210"></a>

## SPCGEditorGraphPinNumSlider::GetNumericValue

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinNumSlider.h, строка 125 · function

```
TOptional<NumericType> SPCGEditorGraphPinNumSlider::GetNumericValue() const
```

AST · строки 125–130

```
127 Объявляет — NumericType Num = NumericType();
128 Вызывает LexFromString(Num, *GraphPinObj->GetDefaultAsString())
129 Возвращает bIsUsingSlider ? SliderValue : Num
```

<a id="sym-585211"></a>

## SPCGEditorGraphPinNumSlider::GetDefaultValueVisibility

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinNumSlider.h, строка 132 · function

```
EVisibility SPCGEditorGraphPinNumSlider::GetDefaultValueVisibility() const
```

AST · строки 132–163

```
135 Если (bOnlyShowDefaultValue)
137   Возвращает EVisibility::Visible
141 Объявляет — UEdGraphPin* GraphPin = GetPinObj();
143 Если (!GraphPin)
145   Возвращает EVisibility::Hidden
148 Объявляет — const UEdGraphSchema* Schema = (!GraphPin->IsPendingKill()) ? GraphPin->GetSchema() : nullptr;
150 Объявляет — const bool bIsInputPin = (GraphPin->Direction == EGPD_Input);
151 Объявляет — const bool bIsHiddenBySchema = (!Schema || Schema->ShouldHidePinDefaultValue(GraphPin));
152 Объявляет — const bool bHiddenWhenConnected = (IsConnected() && bShouldHideWhenConnected);
153 Объявляет — const bool bIsNotConnectableOrOrphaned = (GraphPin->bNotConnectable && !GraphPin->bOrphanedPin);
155 Если ((bIsInputPin && !bIsHiddenBySchema && !bHiddenWhenConnected) || bIsNotConnectableOrOrphaned)
157   Возвращает EVisibility::Visible
159 Иначе
161   Возвращает EVisibility::Hidden
```

<a id="sym-585212"></a>

## SPCGEditorGraphPinQuaternion::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinQuaternion.h, строка 16 · function

```
SPCGEditorGraphPinQuaternion::SLATE_BEGIN_ARGS(SPCGEditorGraphPinQuaternion)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-585213"></a>

## SPCGEditorGraphPinQuaternion::SLATE_END_ARGS

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinQuaternion.h, строка 19 · function

```
SPCGEditorGraphPinQuaternion::SLATE_END_ARGS()
```

Границы Ctags · строки 19–25

```
23 Записывает в OnModifyDelegate значение MoveTemp(OnModify)
24 Вызывает SPCGEditorGraphNodePin::Construct(SPCGEditorGraphNodePin::FArguments(), InPin)
```

<a id="sym-585214"></a>

## SPCGEditorGraphPinQuaternion::GetDefaultValueWidget

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinQuaternion.h, строка 28 · function

```
TSharedRef<SWidget> SPCGEditorGraphPinQuaternion::GetDefaultValueWidget()
```

AST · строки 28–39

```
30 Возвращает SNew(SVectorSlider<double>, /*bIsRotator=*/true, nullptr) .VisibleText_0(this, &SPCGEditorGraphPinQuaternion::GetCurrentStringValue, 0) .VisibleText_1(this, &SPCGEditorGraphPinQuaternion::GetCurrentStringValue, 1) .VisibleText_2(this, &SPCGEditorGraphPinQuaternion::GetCurrentStringValue, 2) .OnNumericCommitted_Box_0(this, &SPCGEditorGraphPinQuaternion::OnValueCommitted, 0) .OnNumericCommitted_Box_1(this, &SPCGEditorGraphPinQuaternion::OnValueCommitted, 1) .OnNumericCommitted_Box_2(this, &SPCGEditorGraphPinQuaternion::OnValueCommitted, 2) .Visibility(this, &SPCGEditorGraphNodePin::GetDefaultValueVisibility) .IsEnabled(this, &SPCGEditorGraphNodePin::GetDefaultValueIsEditable)
```

<a id="sym-585215"></a>

## SPCGEditorGraphPinQuaternion::GetCurrentStringValue

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinQuaternion.h, строка 43 · function

```
FString SPCGEditorGraphPinQuaternion::GetCurrentStringValue(const int32 Index) const
```

AST · строки 43–50

```
45 Если (Index == 0)
47   Вызывает UpdateFromDefaultValue()
49 Возвращает FString::SanitizeFloat(Index == 0 ? CachedRotator.Roll : Index == 1 ? CachedRotator.Pitch : CachedRotator.Yaw)
```

<a id="sym-585216"></a>

## SPCGEditorGraphPinQuaternion::OnValueCommitted

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinQuaternion.h, строка 53 · function

```
void SPCGEditorGraphPinQuaternion::OnValueCommitted(const double NewValue,ETextCommit::Type,const int32 Index)
```

AST · строки 53–57

```
55 Объявляет — double& Component = Index == 0 ? CachedRotator.Roll : Index == 1 ? CachedRotator.Pitch : CachedRotator.Yaw;
56 Вызывает SetComponent(Component, NewValue)
```

<a id="sym-585217"></a>

## SPCGEditorGraphPinQuaternion::UpdateFromDefaultValue

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinQuaternion.h, строка 59 · function

```
void SPCGEditorGraphPinQuaternion::UpdateFromDefaultValue() const
```

AST · строки 59–78

```
61 Если (GraphPinObj->IsPendingKill())
63   Завершает вызов без значения
66 Объявляет — const uint32 Hash = GetTypeHash(GraphPinObj->DefaultValue);
67 Если (Hash == DefaultValueHash)
69   Завершает вызов без значения
72 Записывает в DefaultValueHash значение Hash
74 Объявляет — FQuat Quat = FQuat::Identity;
75 Объявляет — const UScriptStruct* QuatStruct = TBaseStructure<FQuat>::Get();
76 Вызывает QuatStruct->ImportText(*GraphPinObj->DefaultValue, &Quat, /*OwnerObject=*/nullptr, PPF_None, /*ErrorText=*/nullptr, QuatStruct->GetName())
77 Записывает в CachedRotator значение Quat.Rotator()
```

<a id="sym-585218"></a>

## SPCGEditorGraphPinQuaternion::SetDefaultValue

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinQuaternion.h, строка 80 · function

```
void SPCGEditorGraphPinQuaternion::SetDefaultValue()
```

AST · строки 80–86

```
82 Объявляет — const FQuat Quat = CachedRotator.Quaternion();
83 Объявляет — FString Result;
84 Вызывает TBaseStructure<FQuat>::Get()->ExportText(Result, &Quat, /*Defaults=*/nullptr, /*OwnerObject=*/nullptr, PPF_None, /*ExportRootScope=*/nullptr)
85 Вызывает SetPinDefaultValue(Result)
```

<a id="sym-585219"></a>

## SPCGEditorGraphPinQuaternion::SetComponent

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinQuaternion.h, строка 88 · function

```
void SPCGEditorGraphPinQuaternion::SetComponent(double & Component,const double NewValue)
```

AST · строки 88–102

```
90 Если (GraphPinObj->IsPendingKill())
92   Завершает вызов без значения
95 Если (NewValue == Component)
97   Завершает вызов без значения
100 Записывает в Component значение NewValue
101 Вызывает SetDefaultValue()
```

<a id="sym-585220"></a>

## SPCGEditorGraphPinSoftClassPath::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinSoftClassPath.h, строка 26 · function

```
SPCGEditorGraphPinSoftClassPath::SLATE_BEGIN_ARGS(SPCGEditorGraphPinSoftClassPath)
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-585221"></a>

## SPCGEditorGraphPinSoftClassPath::SLATE_END_ARGS

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinSoftClassPath.h, строка 29 · function

```
SPCGEditorGraphPinSoftClassPath::SLATE_END_ARGS()
```

Границы Ctags · строки 29–35

```
33 Записывает в OnModifyDelegate значение MoveTemp(OnModify)
34 Вызывает SPCGEditorGraphNodePin::Construct(SPCGEditorGraphNodePin::FArguments(), InPin)
```

<a id="sym-585222"></a>

## SPCGEditorGraphPinSoftClassPath::GetDefaultValueWidget

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinSoftClassPath.h, строка 38 · function

```
TSharedRef<SWidget> SPCGEditorGraphPinSoftClassPath::GetDefaultValueWidget()
```

AST · строки 38–95

```
40 Возвращает SNew(SHorizontalBox) .Visibility(this, &SPCGEditorGraphNodePin::GetDefaultValueVisibility) .IsEnabled(this, &SPCGEditorGraphNodePin::GetDefaultValueIsEditable) // Combo button — shows class name, opens class viewer + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .MaxWidth(200.0f) [ SAssignNew(ClassPickerAnchor, SComboButton) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ContentPadding(FMargin(2.0f, 2.0f, 2.0f, 1.0f)) .MenuPlacement(MenuPlacement_BelowAnchor) .ButtonContent() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "PropertyEditor.AssetClass") .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(this, &SPCGEditorGraphPinSoftClassPath::GetDisplayText) .ToolTipText(this, &SPCGEditorGraphPinSoftClassPath::GetFullPathText) ] .OnGetMenuContent(this, &SPCGEditorGraphPinSoftClassPath::GenerateClassPicker) ] // Use button — set from editor's selected class + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .OnClicked(this, &SPCGEditorGraphPinSoftClassPath::OnClickUse) .ContentPadding(1.0f) .ToolTipText(NSLOCTEXT("PCGGraphEditor", "SoftClassPathUseTooltip", "Use selected class")) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.CircleArrowLeft"))) ] ] // Browse button — sync content browser to class asset + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .OnClicked(this, &SPCGEditorGraphPinSoftClassPath::OnClickBrowse) .ContentPadding(0.0f) .ToolTipText(NSLOCTEXT("PCGGraphEditor", "SoftClassPathBrowseTooltip", "Browse to class")) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.Search"))) ] ]
```

<a id="sym-585223"></a>

## SPCGEditorGraphPinSoftClassPath::GetDisplayText

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinSoftClassPath.h, строка 98 · function

```
FText SPCGEditorGraphPinSoftClassPath::GetDisplayText() const
```

AST · строки 98–107

```
100 Объявляет — const FString& Path = GraphPinObj->DefaultValue;
101 Если (Path.IsEmpty())
103   Возвращает NSLOCTEXT("PCGGraphEditor", "SelectClass", "Select Class")
106 Возвращает FText::FromString(FSoftClassPath(Path).GetAssetName())
```

<a id="sym-585224"></a>

## SPCGEditorGraphPinSoftClassPath::GetFullPathText

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinSoftClassPath.h, строка 109 · function

```
FText SPCGEditorGraphPinSoftClassPath::GetFullPathText() const
```

Возвращает результат FText::FromString с аргументами GraphPinObj->DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает FText::FromString(GraphPinObj->DefaultValue)
```

<a id="sym-585225"></a>

## SPCGEditorGraphPinSoftClassPath::GenerateClassPicker

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinSoftClassPath.h, строка 114 · function

```
TSharedRef<SWidget> SPCGEditorGraphPinSoftClassPath::GenerateClassPicker()
```

AST · строки 114–134

```
116 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
118 Объявляет — FClassViewerInitializationOptions Options;
119 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
120 Записывает в Options.bShowNoneOption значение true
121 Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::DisplayName
123 Возвращает SNew(SBox) .WidthOverride(350.0f) .HeightOverride(400.0f) [ SNew(SBorder) .Padding(4.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ ClassViewerModule.CreateClassViewer(Options, FOnClassPicked::CreateSP(this, &SPCGEditorGraphPinSoftClassPath::OnClassPicked)) ] ]
```

<a id="sym-585226"></a>

## SPCGEditorGraphPinSoftClassPath::OnClassPicked

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinSoftClassPath.h, строка 136 · function

```
void SPCGEditorGraphPinSoftClassPath::OnClassPicked(UClass * ChosenClass)
```

AST · строки 136–143

```
138 Объявляет — const FString NewPath = ChosenClass ? ChosenClass->GetPathName() : FString();
139 Если (SetPinDefaultValue(NewPath))
141   Вызывает ClassPickerAnchor->SetIsOpen(false)
```

<a id="sym-585227"></a>

## SPCGEditorGraphPinSoftClassPath::OnClickUse

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinSoftClassPath.h, строка 145 · function

```
FReply SPCGEditorGraphPinSoftClassPath::OnClickUse()
```

AST · строки 145–155

```
147 Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
149 Если (const UClass* SelectedClass = GEditor->GetFirstSelectedClass(UObject::StaticClass()))
151   Вызывает SetPinDefaultValue(SelectedClass->GetPathName())
154 Возвращает FReply::Handled()
```

<a id="sym-585228"></a>

## SPCGEditorGraphPinSoftClassPath::OnClickBrowse

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinSoftClassPath.h, строка 157 · function

```
FReply SPCGEditorGraphPinSoftClassPath::OnClickBrowse()
```

AST · строки 157–167

```
159 Если (UClass* Class = FSoftClassPath(GraphPinObj->DefaultValue).TryLoadClass<UObject>())
161   Объявляет — TArray<FAssetData> Objects;
162   Вызывает Objects.Add(FAssetData(Class))
163   Вызывает GEditor->SyncBrowserToObjects(Objects)
166 Возвращает FReply::Handled()
```

<a id="sym-585229"></a>

## SPCGEditorGraphPinSoftObjectPath::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinSoftObjectPath.h, строка 28 · function

```
SPCGEditorGraphPinSoftObjectPath::SLATE_BEGIN_ARGS(SPCGEditorGraphPinSoftObjectPath)
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-585230"></a>

## SPCGEditorGraphPinSoftObjectPath::SLATE_END_ARGS

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinSoftObjectPath.h, строка 31 · function

```
SPCGEditorGraphPinSoftObjectPath::SLATE_END_ARGS()
```

Границы Ctags · строки 31–37

```
35 Записывает в OnModifyDelegate значение MoveTemp(OnModify)
36 Вызывает SPCGEditorGraphNodePin::Construct(SPCGEditorGraphNodePin::FArguments(), InPin)
```

<a id="sym-585231"></a>

## SPCGEditorGraphPinSoftObjectPath::GetDefaultValueWidget

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinSoftObjectPath.h, строка 40 · function

```
TSharedRef<SWidget> SPCGEditorGraphPinSoftObjectPath::GetDefaultValueWidget()
```

AST · строки 40–97

```
42 Возвращает SNew(SHorizontalBox) .Visibility(this, &SPCGEditorGraphNodePin::GetDefaultValueVisibility) .IsEnabled(this, &SPCGEditorGraphNodePin::GetDefaultValueIsEditable) // Combo button — shows asset name, opens picker + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .MaxWidth(200.0f) [ SAssignNew(AssetPickerAnchor, SComboButton) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ContentPadding(FMargin(2.0f, 2.0f, 2.0f, 1.0f)) .MenuPlacement(MenuPlacement_BelowAnchor) .ButtonContent() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "PropertyEditor.AssetClass") .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(this, &SPCGEditorGraphPinSoftObjectPath::GetDisplayText) .ToolTipText(this, &SPCGEditorGraphPinSoftObjectPath::GetFullPathText) ] .OnGetMenuContent(this, &SPCGEditorGraphPinSoftObjectPath::GenerateAssetPicker) ] // Use button — set from content browser selection + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .OnClicked(this, &SPCGEditorGraphPinSoftObjectPath::OnClickUse) .ContentPadding(1.0f) .ToolTipText(NSLOCTEXT("PCGGraphEditor", "SoftObjectPathUseTooltip", "Use asset browser selection")) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.CircleArrowLeft"))) ] ] // Browse button — sync content browser to value + SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .OnClicked(this, &SPCGEditorGraphPinSoftObjectPath::OnClickBrowse) .ContentPadding(0.0f) .ToolTipText(NSLOCTEXT("PCGGraphEditor", "SoftObjectPathBrowseTooltip", "Browse to asset")) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.Search"))) ] ]
```

<a id="sym-585232"></a>

## SPCGEditorGraphPinSoftObjectPath::GetDisplayText

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinSoftObjectPath.h, строка 100 · function

```
FText SPCGEditorGraphPinSoftObjectPath::GetDisplayText() const
```

AST · строки 100–109

```
102 Объявляет — const FString& Path = GraphPinObj->DefaultValue;
103 Если (Path.IsEmpty())
105   Возвращает NSLOCTEXT("PCGGraphEditor", "SelectAsset", "Select Asset")
108 Возвращает FText::FromString(FSoftObjectPath(Path).GetAssetName())
```

<a id="sym-585233"></a>

## SPCGEditorGraphPinSoftObjectPath::GetFullPathText

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinSoftObjectPath.h, строка 111 · function

```
FText SPCGEditorGraphPinSoftObjectPath::GetFullPathText() const
```

Возвращает результат FText::FromString с аргументами GraphPinObj->DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает FText::FromString(GraphPinObj->DefaultValue)
```

<a id="sym-585234"></a>

## SPCGEditorGraphPinSoftObjectPath::GenerateAssetPicker

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinSoftObjectPath.h, строка 116 · function

```
TSharedRef<SWidget> SPCGEditorGraphPinSoftObjectPath::GenerateAssetPicker()
```

AST · строки 116–137

```
118 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
120 Объявляет — FAssetPickerConfig AssetPickerConfig;
121 Записывает в AssetPickerConfig.bAllowNullSelection значение true
122 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SPCGEditorGraphPinSoftObjectPath::OnAssetSelected)
123 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateSP(this, &SPCGEditorGraphPinSoftObjectPath::OnAssetEnterPressed)
124 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
125 Записывает в AssetPickerConfig.bAllowDragging значение false
127 Возвращает SNew(SBox) .HeightOverride(300.0f) .WidthOverride(300.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]
```

<a id="sym-585235"></a>

## SPCGEditorGraphPinSoftObjectPath::OnAssetSelected

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinSoftObjectPath.h, строка 139 · function

```
void SPCGEditorGraphPinSoftObjectPath::OnAssetSelected(const FAssetData & AssetData)
```

AST · строки 139–146

```
141 Объявляет — const FString NewPath = AssetData.IsValid() ? AssetData.GetObjectPathString() : FString();
142 Если (SetPinDefaultValue(NewPath))
144   Вызывает AssetPickerAnchor->SetIsOpen(false)
```

<a id="sym-585236"></a>

## SPCGEditorGraphPinSoftObjectPath::OnAssetEnterPressed

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinSoftObjectPath.h, строка 148 · function

```
void SPCGEditorGraphPinSoftObjectPath::OnAssetEnterPressed(const TArray<FAssetData> & InSelectedAssets)
```

AST · строки 148–154

```
150 Если (InSelectedAssets.Num() > 0)
152   Вызывает OnAssetSelected(InSelectedAssets[0])
```

<a id="sym-585237"></a>

## SPCGEditorGraphPinSoftObjectPath::OnClickUse

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinSoftObjectPath.h, строка 156 · function

```
FReply SPCGEditorGraphPinSoftObjectPath::OnClickUse()
```

AST · строки 156–166

```
158 Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
160 Если (const UObject* SelectedObject = GEditor->GetSelectedObjects()->GetTop<UObject>())
162   Вызывает SetPinDefaultValue(SelectedObject->GetPathName())
165 Возвращает FReply::Handled()
```

<a id="sym-585238"></a>

## SPCGEditorGraphPinSoftObjectPath::OnClickBrowse

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinSoftObjectPath.h, строка 168 · function

```
FReply SPCGEditorGraphPinSoftObjectPath::OnClickBrowse()
```

AST · строки 168–184

```
170 Объявляет — const FString& Path = GraphPinObj->DefaultValue;
171 Если (!Path.IsEmpty())
173   Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
174   Объявляет — FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(Path));
175   Если (AssetData.IsValid())
177     Объявляет — TArray<FAssetData> Objects;
178     Вызывает Objects.Add(AssetData)
179     Вызывает GEditor->SyncBrowserToObjects(Objects)
183 Возвращает FReply::Handled()
```

<a id="sym-585239"></a>

## SPCGEditorGraphPinString::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinString.h, строка 17 · function

```
SPCGEditorGraphPinString::SLATE_BEGIN_ARGS(SPCGEditorGraphPinString)
```

AST · строки 17–21

```
18 Инициализирует — : _MinDesiredBoxWidth(60.f) , _MaxDesiredBoxWidth(300.f) , _IsMultiline(false) , _OverflowPolicy(ETextOverflowPolicy::Ellipsis)
21 Пустое тело функции.
```

<a id="sym-585240"></a>

## SPCGEditorGraphPinString::SLATE_ARGUMENT

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinString.h, строка 23 · function

```
SPCGEditorGraphPinString::SLATE_ARGUMENT(float,MinDesiredBoxWidth)
```

Границы Ctags · строки 23–39

```
32 Записывает в OnModifyDelegate значение std::move(OnModify)
33 Записывает в MinDesiredBoxWidth значение InArgs._MinDesiredBoxWidth
34 Записывает в MaxDesiredBoxWidth значение InArgs._MaxDesiredBoxWidth
35 Записывает в bIsMultiline значение InArgs._IsMultiline
36 Записывает в OverflowPolicy значение InArgs._OverflowPolicy
38 Вызывает SPCGEditorGraphNodePin::Construct(SPCGEditorGraphNodePin::FArguments(), InPin)
```

<a id="sym-585241"></a>

## SPCGEditorGraphPinString::GetDefaultValueWidget

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinString.h, строка 42 · function

```
TSharedRef<SWidget> SPCGEditorGraphPinString::GetDefaultValueWidget()
```

AST · строки 42–59

```
44 Возвращает SNew(SBox) .MinDesiredWidth(MinDesiredBoxWidth) .MaxDesiredWidth(MaxDesiredBoxWidth) [ SNew(SMultiLineEditableTextBox) .Style(FAppStyle::Get(), "Graph.EditableTextBox") .Text(this, &SPCGEditorGraphPinString::GetTypeInValue) .AllowMultiLine(bIsMultiline) .OverflowPolicy(OverflowPolicy) .SelectAllTextWhenFocused(true) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .IsReadOnly(this, &SPCGEditorGraphPinString::GetDefaultValueIsReadOnly) .OnTextCommitted(this, &SPCGEditorGraphPinString::SetTypeInValue) .ForegroundColor(FSlateColor::UseForeground()) ]
```

<a id="sym-585242"></a>

## SPCGEditorGraphPinString::GetTypeInValue

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinString.h, строка 63 · function

```
FText SPCGEditorGraphPinString::GetTypeInValue() const
```

AST · строки 63–66

```
65 Возвращает FText::FromString(GraphPinObj->GetDefaultAsString())
```

<a id="sym-585243"></a>

## SPCGEditorGraphPinString::SetTypeInValue

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinString.h, строка 68 · function

```
void SPCGEditorGraphPinString::SetTypeInValue(const FText & NewTypeInValue,ETextCommit::Type CommitInfo) const
```

AST · строки 68–82

```
70 Если (GraphPinObj->IsPendingKill())
72   Завершает вызов без значения
75 Если (!GraphPinObj->GetDefaultAsString().Equals(NewTypeInValue.ToString()))
77   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("PCGGraphEditor", "ChangeStringPinValue", "Change String Pin Value"));
78   Вызывает GraphPinObj->Modify()
79   Вызывает OnModifyDelegate.ExecuteIfBound()
80   Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, NewTypeInValue.ToString())
```

<a id="sym-585244"></a>

## SPCGEditorGraphPinString::GetDefaultValueIsReadOnly

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinString.h, строка 84 · function

```
bool SPCGEditorGraphPinString::GetDefaultValueIsReadOnly() const
```

AST · строки 84–87

```
86 Возвращает GraphPinObj->bDefaultValueIsReadOnly
```

<a id="sym-585245"></a>

## SPCGEditorGraphPinTransform::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinTransform.h, строка 19 · function

```
SPCGEditorGraphPinTransform::SLATE_BEGIN_ARGS(SPCGEditorGraphPinTransform)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-585246"></a>

## SPCGEditorGraphPinTransform::SLATE_END_ARGS

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinTransform.h, строка 22 · function

```
SPCGEditorGraphPinTransform::SLATE_END_ARGS()
```

Границы Ctags · строки 22–28

```
26 Записывает в OnModifyDelegate значение MoveTemp(OnModify)
27 Вызывает SPCGEditorGraphNodePin::Construct(SPCGEditorGraphNodePin::FArguments(), InPin)
```

<a id="sym-585247"></a>

## SPCGEditorGraphPinTransform::GetDefaultValueWidget

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinTransform.h, строка 31 · function

```
TSharedRef<SWidget> SPCGEditorGraphPinTransform::GetDefaultValueWidget()
```

AST · строки 31–117

```
33 Возвращает SNew(SVerticalBox) .Visibility(this, &SPCGEditorGraphNodePin::GetDefaultValueVisibility) .IsEnabled(this, &SPCGEditorGraphNodePin::GetDefaultValueIsEditable) // Location + SVerticalBox::Slot() .AutoHeight() .Padding(0, 1) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 2, 0) [ SNew(STextBlock) .Text(NSLOCTEXT("PCGGraphEditor", "TransformLocation", "L")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SVectorSlider<double>, /*bIsRotator=*/false, nullptr) .VisibleText_0(this, &SPCGEditorGraphPinTransform::GetLocation, 0) .VisibleText_1(this, &SPCGEditorGraphPinTransform::GetLocation, 1) .VisibleText_2(this, &SPCGEditorGraphPinTransform::GetLocation, 2) .OnNumericCommitted_Box_0(this, &SPCGEditorGraphPinTransform::OnLocationCommitted, 0) .OnNumericCommitted_Box_1(this, &SPCGEditorGraphPinTransform::OnLocationCommitted, 1) .OnNumericCommitted_Box_2(this, &SPCGEditorGraphPinTransform::OnLocationCommitted, 2) ] ] // Rotation + SVerticalBox::Slot() .AutoHeight() .Padding(0, 1) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 2, 0) [ SNew(STextBlock) .Text(NSLOCTEXT("PCGGraphEditor", "TransformRotation", "R")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SVectorSlider<double>, /*bIsRotator=*/true, nullptr) .VisibleText_0(this, &SPCGEditorGraphPinTransform::GetRotation, 0) .VisibleText_1(this, &SPCGEditorGraphPinTransform::GetRotation, 1) .VisibleText_2(this, &SPCGEditorGraphPinTransform::GetRotation, 2) .OnNumericCommitted_Box_0(this, &SPCGEditorGraphPinTransform::OnRotationCommitted, 0) .OnNumericCommitted_Box_1(this, &SPCGEditorGraphPinTransform::OnRotationCommitted, 1) .OnNumericCommitted_Box_2(this, &SPCGEditorGraphPinTransform::OnRotationCommitted, 2) ] ] // Scale + SVerticalBox::Slot() .AutoHeight() .Padding(0, 1) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 2, 0) [ SNew(STextBlock) .Text(NSLOCTEXT("PCGGraphEditor", "TransformScale", "S")) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SVectorSlider<double>, /*bIsRotator=*/false, nullptr) .VisibleText_0(this, &SPCGEditorGraphPinTransform::GetScale, 0) .VisibleText_1(this, &SPCGEditorGraphPinTransform::GetScale, 1) .VisibleText_2(this, &SPCGEditorGraphPinTransform::GetScale, 2) .OnNumericCommitted_Box_0(this, &SPCGEditorGraphPinTransform::OnScaleCommitted, 0) .OnNumericCommitted_Box_1(this, &SPCGEditorGraphPinTransform::OnScaleCommitted, 1) .OnNumericCommitted_Box_2(this, &SPCGEditorGraphPinTransform::OnScaleCommitted, 2) ] ]
```

<a id="sym-585248"></a>

## SPCGEditorGraphPinTransform::GetLocation

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinTransform.h, строка 121 · function

```
FString SPCGEditorGraphPinTransform::GetLocation(const int32 Index) const
```

AST · строки 121–131

```
125 Если (Index == 0)
127   Вызывает UpdateFromDefaultValue()
130 Возвращает FString::SanitizeFloat(CachedLocation[Index])
```

<a id="sym-585249"></a>

## SPCGEditorGraphPinTransform::GetRotation

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinTransform.h, строка 133 · function

```
FString SPCGEditorGraphPinTransform::GetRotation(const int32 Index) const
```

Возвращает результат FString::SanitizeFloat с аргументами  Index == 0 ? CachedRotation.Roll : Index == 1 ? CachedRotation.Pitch : CachedRotation.Yaw. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–137

```
135 Возвращает FString::SanitizeFloat( Index == 0 ? CachedRotation.Roll : Index == 1 ? CachedRotation.Pitch : CachedRotation.Yaw)
```

<a id="sym-585250"></a>

## SPCGEditorGraphPinTransform::GetScale

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinTransform.h, строка 139 · function

```
FString SPCGEditorGraphPinTransform::GetScale(const int32 Index) const
```

Возвращает результат FString::SanitizeFloat с аргументами CachedScale[Index]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает FString::SanitizeFloat(CachedScale[Index])
```

<a id="sym-585251"></a>

## SPCGEditorGraphPinTransform::OnLocationCommitted

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinTransform.h, строка 142 · function

```
void SPCGEditorGraphPinTransform::OnLocationCommitted(const double NewValue,ETextCommit::Type,const int32 Index)
```

Передаёт управление SetComponent с аргументами CachedLocation[Index], NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 142–142

```
142 Вызывает SetComponent(CachedLocation[Index], NewValue)
```

<a id="sym-585252"></a>

## SPCGEditorGraphPinTransform::OnRotationCommitted

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinTransform.h, строка 144 · function

```
void SPCGEditorGraphPinTransform::OnRotationCommitted(const double NewValue,ETextCommit::Type,const int32 Index)
```

AST · строки 144–149

```
146 Объявляет — double& Component = Index == 0 ? CachedRotation.Roll : Index == 1 ? CachedRotation.Pitch : CachedRotation.Yaw;
148 Вызывает SetComponent(Component, NewValue)
```

<a id="sym-585253"></a>

## SPCGEditorGraphPinTransform::OnScaleCommitted

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinTransform.h, строка 151 · function

```
void SPCGEditorGraphPinTransform::OnScaleCommitted(const double NewValue,ETextCommit::Type,const int32 Index)
```

Передаёт управление SetComponent с аргументами CachedScale[Index], NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 151–151

```
151 Вызывает SetComponent(CachedScale[Index], NewValue)
```

<a id="sym-585254"></a>

## SPCGEditorGraphPinTransform::SetComponent

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinTransform.h, строка 153 · function

```
void SPCGEditorGraphPinTransform::SetComponent(double & Component,const double NewValue)
```

AST · строки 153–167

```
155 Если (GraphPinObj->IsPendingKill())
157   Завершает вызов без значения
160 Если (NewValue == Component)
162   Завершает вызов без значения
165 Записывает в Component значение NewValue
166 Вызывает SetDefaultValue()
```

<a id="sym-585255"></a>

## SPCGEditorGraphPinTransform::UpdateFromDefaultValue

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinTransform.h, строка 169 · function

```
void SPCGEditorGraphPinTransform::UpdateFromDefaultValue() const
```

AST · строки 169–191

```
171 Если (GraphPinObj->IsPendingKill())
173   Завершает вызов без значения
176 Объявляет — const uint32 Hash = GetTypeHash(GraphPinObj->DefaultValue);
177 Если (Hash == DefaultValueHash)
179   Завершает вызов без значения
182 Записывает в DefaultValueHash значение Hash
184 Объявляет — FTransform Transform = FTransform::Identity;
185 Объявляет — const UScriptStruct* TransformStruct = TBaseStructure<FTransform>::Get();
186 Вызывает TransformStruct->ImportText(*GraphPinObj->DefaultValue, &Transform, /*OwnerObject=*/nullptr, PPF_None, /*ErrorText=*/nullptr, TransformStruct->GetName())
188 Записывает в CachedLocation значение Transform.GetLocation()
189 Записывает в CachedRotation значение Transform.GetRotation().Rotator()
190 Записывает в CachedScale значение Transform.GetScale3D()
```

<a id="sym-585256"></a>

## SPCGEditorGraphPinTransform::SetDefaultValue

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinTransform.h, строка 193 · function

```
void SPCGEditorGraphPinTransform::SetDefaultValue()
```

AST · строки 193–199

```
195 Объявляет — const FTransform Transform(CachedRotation.Quaternion(), CachedLocation, CachedScale);
196 Объявляет — FString Result;
197 Вызывает TBaseStructure<FTransform>::Get()->ExportText(Result, &Transform, /*Defaults=*/nullptr, /*OwnerObject=*/nullptr, PPF_None, /*ExportRootScope=*/nullptr)
198 Вызывает SetPinDefaultValue(Result)
```

<a id="sym-585257"></a>

## SPCGEditorGraphPinVectorSlider::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinVectorSlider.h, строка 43 · function

```
SPCGEditorGraphPinVectorSlider::SLATE_BEGIN_ARGS(SPCGEditorGraphPinVectorSlider)
```

AST · строки 43–44

```
44 Пустое тело функции.
```

<a id="sym-585258"></a>

## SPCGEditorGraphPinVectorSlider::SLATE_END_ARGS

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinVectorSlider.h, строка 48 · function

```
SPCGEditorGraphPinVectorSlider::SLATE_END_ARGS()
```

Границы Ctags · строки 48–54

```
52 Записывает в OnModifyDelegate значение std::move(OnModify)
53 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InPin)
```

<a id="sym-585259"></a>

## SPCGEditorGraphPinVectorSlider::GetDefaultValueWidget

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinVectorSlider.h, строка 57 · function

```
TSharedRef<SWidget> SPCGEditorGraphPinVectorSlider::GetDefaultValueWidget()
```

AST · строки 57–100

```
59 Если (std::is_same_v<T, UE::Math::TVector<DataType>> || std::is_same_v<T, UE::Math::TRotator<DataType>>)
61   Возвращает SNew(SVectorSlider<DataType>, TVectorTrait::bIsRotator, nullptr) .VisibleText_0(this, &SPCGEditorGraphPinVectorSlider::GetCurrentStringValue_0) .VisibleText_1(this, &SPCGEditorGraphPinVectorSlider::GetCurrentStringValue_1) .VisibleText_2(this, &SPCGEditorGraphPinVectorSlider::GetCurrentStringValue_2) .OnNumericCommitted_Box_0(this, &SPCGEditorGraphPinVectorSlider::OnCommittedValueTextBox_0) .OnNumericCommitted_Box_1(this, &SPCGEditorGraphPinVectorSlider::OnCommittedValueTextBox_1) .OnNumericCommitted_Box_2(this, &SPCGEditorGraphPinVectorSlider::OnCommittedValueTextBox_2) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable)
71 Иначе
71   Если (std::is_same_v<T, UE::Math::TVector2<DataType>>)
73     Возвращает SNew(SVector2DSlider<DataType>, nullptr) .VisibleText_X(this, &SPCGEditorGraphPinVectorSlider::GetCurrentStringValue_0) .VisibleText_Y(this, &SPCGEditorGraphPinVectorSlider::GetCurrentStringValue_1) .OnNumericCommitted_Box_X(this, &SPCGEditorGraphPinVectorSlider::OnCommittedValueTextBox_0) .OnNumericCommitted_Box_Y(this, &SPCGEditorGraphPinVectorSlider::OnCommittedValueTextBox_1) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable)
81   Иначе
81     Если (std::is_same_v<T, UE::Math::TVector4<DataType>>)
83       Возвращает SNew(SVector4Slider<DataType>, nullptr) .VisibleText_0(this, &SPCGEditorGraphPinVectorSlider::GetCurrentStringValue_0) .VisibleText_1(this, &SPCGEditorGraphPinVectorSlider::GetCurrentStringValue_1) .VisibleText_2(this, &SPCGEditorGraphPinVectorSlider::GetCurrentStringValue_2) .VisibleText_3(this, &SPCGEditorGraphPinVectorSlider::GetCurrentStringValue_3) .OnNumericCommitted_Box_0(this, &SPCGEditorGraphPinVectorSlider::OnCommittedValueTextBox_0) .OnNumericCommitted_Box_1(this, &SPCGEditorGraphPinVectorSlider::OnCommittedValueTextBox_1) .OnNumericCommitted_Box_2(this, &SPCGEditorGraphPinVectorSlider::OnCommittedValueTextBox_2) .OnNumericCommitted_Box_3(this, &SPCGEditorGraphPinVectorSlider::OnCommittedValueTextBox_3) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable)
95     Иначе
97       Вызывает checkNoEntry()
98       Возвращает SNullWidget::NullWidget
```

<a id="sym-585260"></a>

## SPCGEditorGraphPinVectorSlider::GetCurrentStringValue_0

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinVectorSlider.h, строка 112 · function

```
FString SPCGEditorGraphPinVectorSlider::GetCurrentStringValue_0() const
```

AST · строки 112–117

```
115 Вызывает UpdateFromDefaultValue()
116 Возвращает GetComponentStringAlongAxis(Axis_0)
```

<a id="sym-585261"></a>

## SPCGEditorGraphPinVectorSlider::GetCurrentStringValue_1

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinVectorSlider.h, строка 120 · function

```
FString SPCGEditorGraphPinVectorSlider::GetCurrentStringValue_1() const
```

Возвращает результат GetComponentStringAlongAxis с аргументами Axis_1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает GetComponentStringAlongAxis(Axis_1)
```

<a id="sym-585262"></a>

## SPCGEditorGraphPinVectorSlider::GetCurrentStringValue_2

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinVectorSlider.h, строка 126 · function

```
FString SPCGEditorGraphPinVectorSlider::GetCurrentStringValue_2() const
```

Возвращает результат GetComponentStringAlongAxis с аргументами Axis_2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает GetComponentStringAlongAxis(Axis_2)
```

<a id="sym-585263"></a>

## SPCGEditorGraphPinVectorSlider::GetCurrentStringValue_3

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinVectorSlider.h, строка 132 · function

```
FString SPCGEditorGraphPinVectorSlider::GetCurrentStringValue_3() const
```

AST · строки 132–136

```
134 Операция — static_assert(std::is_same_v<FVector4, T>);
135 Возвращает GetComponentStringAlongAxis(Axis_3)
```

<a id="sym-585264"></a>

## SPCGEditorGraphPinVectorSlider::OnCommittedValueTextBox_0

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinVectorSlider.h, строка 138 · function

```
void SPCGEditorGraphPinVectorSlider::OnCommittedValueTextBox_0(DataType NewValue,const ETextCommit::Type CommitInfo)
```

Передаёт управление SetNewComponentValue с аргументами Axis_0, NewValue, true. Сам вызов записан как отдельная инструкция.

AST · строки 138–142

```
141 Вызывает SetNewComponentValue(Axis_0, NewValue, true)
```

<a id="sym-585265"></a>

## SPCGEditorGraphPinVectorSlider::OnCommittedValueTextBox_1

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinVectorSlider.h, строка 144 · function

```
void SPCGEditorGraphPinVectorSlider::OnCommittedValueTextBox_1(DataType NewValue,const ETextCommit::Type CommitInfo)
```

Передаёт управление SetNewComponentValue с аргументами Axis_1, NewValue, true. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает SetNewComponentValue(Axis_1, NewValue, true)
```

<a id="sym-585266"></a>

## SPCGEditorGraphPinVectorSlider::OnCommittedValueTextBox_2

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinVectorSlider.h, строка 149 · function

```
void SPCGEditorGraphPinVectorSlider::OnCommittedValueTextBox_2(DataType NewValue,const ETextCommit::Type CommitInfo)
```

Передаёт управление SetNewComponentValue с аргументами Axis_2, NewValue, true. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает SetNewComponentValue(Axis_2, NewValue, true)
```

<a id="sym-585267"></a>

## SPCGEditorGraphPinVectorSlider::OnCommittedValueTextBox_3

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinVectorSlider.h, строка 154 · function

```
void SPCGEditorGraphPinVectorSlider::OnCommittedValueTextBox_3(DataType NewValue,const ETextCommit::Type CommitInfo)
```

AST · строки 154–158

```
156 Операция — static_assert(std::is_same_v<FVector4, T>);
157 Вызывает SetNewComponentValue(Axis_3, NewValue, true)
```

<a id="sym-585268"></a>

## SPCGEditorGraphPinVectorSlider::UpdateFromDefaultValue

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinVectorSlider.h, строка 160 · function

```
void SPCGEditorGraphPinVectorSlider::UpdateFromDefaultValue() const
```

AST · строки 160–182

```
162 Если (GraphPinObj->IsPendingKill())
164   Завершает вызов без значения
167 Объявляет — const uint32 Hash = GetTypeHash(GraphPinObj->DefaultValue);
168 Если (Hash == DefaultValueHash)
170   Завершает вызов без значения
173 Записывает в DefaultValueHash значение Hash
174 Если (TVectorTrait::bIsRotator)
176   Записывает в CachedValue значение ConvertDefaultValueStringToRotator(GetPinObj()->DefaultValue)
178 Иначе
180   Записывает в CachedValue значение ConvertDefaultValueStringToVector(GetPinObj()->DefaultValue)
```

<a id="sym-585269"></a>

## SPCGEditorGraphPinVectorSlider::SetDefaultValue

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinVectorSlider.h, строка 184 · function

```
void SPCGEditorGraphPinVectorSlider::SetDefaultValue() const
```

AST · строки 184–192

```
186 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("PCGGraphEditor", "ChangeVectorPinValue", "Change Vector Pin Value"));
187 Вызывает GraphPinObj->Modify()
188 Вызывает OnModifyDelegate.ExecuteIfBound()
191 Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, GetSerializedString())
```

<a id="sym-585270"></a>

## SPCGEditorGraphPinVectorSlider::SetNewComponentValue

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinVectorSlider.h, строка 194 · function

```
void SPCGEditorGraphPinVectorSlider::SetNewComponentValue(const EVectorAxis Axis,const DataType NewComponentValue,const bool bUpdate)
```

AST · строки 194–213

```
196 Если (GraphPinObj->IsPendingKill())
198   Завершает вызов без значения
201 Объявляет — DataType& CurrentComponentValue = GetComponentRefAlongAxis(CachedValue, Axis);
202 Если (NewComponentValue == CurrentComponentValue)
204   Завершает вызов без значения
207 Записывает в CurrentComponentValue значение NewComponentValue
209 Если (bUpdate)
211   Вызывает SetDefaultValue()
```

<a id="sym-585271"></a>

## SPCGEditorGraphPinVectorSlider::GetComponentRefAlongAxis

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinVectorSlider.h, строка 215 · function

```
double & SPCGEditorGraphPinVectorSlider::GetComponentRefAlongAxis(T & Value,const EVectorAxis Axis)
```

Границы Ctags · строки 215–255

```
217 Если (TVectorTrait::bIsRotator)
219   Выбор ветви — switch (Axis)
221     Ветка Axis_0
222       Возвращает Value.Roll
223     Ветка Axis_1
224       Возвращает Value.Pitch
225     Ветка Axis_2
226       Возвращает Value.Yaw
227     Ветка default
228       Вызывает checkNoEntry()
229       Возвращает Value.Roll
232 Иначе
234   Выбор ветви — switch (Axis)
236     Ветка Axis_0
237       Возвращает Value.X
238     Ветка Axis_1
239       Возвращает Value.Y
240     Ветка Axis_2
241       Если (!std::is_same_v<T, UE::Math::TVector2<DataType>>)
243         Возвращает Value.Z
245     Ветка Axis_3
246       Если (std::is_same_v<T, UE::Math::TVector4<DataType>>)
248         Возвращает Value.W
250     Ветка default
251       Вызывает checkNoEntry()
252       Возвращает Value.X
```

<a id="sym-585272"></a>

## SPCGEditorGraphPinVectorSlider::GetComponentRefAlongAxis

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinVectorSlider.h, строка 257 · function

```
const double & SPCGEditorGraphPinVectorSlider::GetComponentRefAlongAxis(const T & Value,const EVectorAxis Axis)
```

Границы Ctags · строки 257–261

```
260 Возвращает GetComponentRefAlongAxis(const_cast<T&>(Value), Axis)
```

<a id="sym-585273"></a>

## SPCGEditorGraphPinVectorSlider::GetComponentStringAlongAxis

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinVectorSlider.h, строка 263 · function

```
FString SPCGEditorGraphPinVectorSlider::GetComponentStringAlongAxis(const EVectorAxis Axis) const
```

AST · строки 263–267

```
265 Объявляет — const DataType& Value = GetComponentRefAlongAxis(CachedValue, Axis);
266 Возвращает FString::SanitizeFloat(Value)
```

<a id="sym-585274"></a>

## SPCGEditorGraphPinVectorSlider::GetSerializedString

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinVectorSlider.h, строка 269 · function

```
FString SPCGEditorGraphPinVectorSlider::GetSerializedString() const
```

AST · строки 269–274

```
271 Объявляет — FString Result;
272 Вызывает TBaseStructure<T>::Get()->ExportText(Result, &CachedValue, /*Defaults=*/nullptr, /*OwnerObject=*/nullptr, PPF_None, /*ExportRootScope=*/nullptr)
273 Возвращает Result
```

<a id="sym-585275"></a>

## SPCGEditorGraphPinVectorSlider::ConvertDefaultValueStringToRotator

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinVectorSlider.h, строка 276 · function

```
T SPCGEditorGraphPinVectorSlider::ConvertDefaultValueStringToRotator(const FString & InDefaultValueString) const
```

AST · строки 276–289

```
278 Операция — static_assert(TVectorTrait::bIsRotator, "Should only be called if T = TRotator");
280 Объявляет — FString ModifiedString = InDefaultValueString;
282 Вызывает ModifiedString.ReplaceInline(TEXT("oll"), TEXT(""), ESearchCase::CaseSensitive)
283 Вызывает ModifiedString.ReplaceInline(TEXT("aw"), TEXT(""), ESearchCase::CaseSensitive)
284 Вызывает ModifiedString.ReplaceInline(TEXT("itch"), TEXT(""), ESearchCase::CaseSensitive)
286 Объявляет — T Rotator;
287 Вызывает Rotator.InitFromString(ModifiedString)
288 Возвращает Rotator
```

<a id="sym-585276"></a>

## SPCGEditorGraphPinVectorSlider::ConvertDefaultValueStringToVector

Plugins/PCG/Source/PCGEditor/Private/Pins/SPCGEditorGraphPinVectorSlider.h, строка 291 · function

```
T SPCGEditorGraphPinVectorSlider::ConvertDefaultValueStringToVector(const FString & InDefaultValueString) const
```

AST · строки 291–298

```
293 Операция — static_assert(!TVectorTrait::bIsRotator, "Should only be called if T = TVector, TVector2, or TVector4");
295 Объявляет — T Vector;
296 Вызывает Vector.InitFromString(InDefaultValueString)
297 Возвращает Vector
```

<a id="sym-585277"></a>

## SPCGManualEditPanel::Construct

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 35 · function

```
void SPCGManualEditPanel::Construct(const FArguments & InArgs)
```

AST · строки 35–229

```
37 Записывает в Graph значение InArgs._Graph
40 Записывает в DeltaTypeOptions значение FPCGEditorModule::GetConstDeltaViewportExtensionRegistry().GetRegisteredDeltaTypes()
41 Если (DeltaTypeOptions.Num() > 0)
43   Записывает в ActiveDeltaType значение DeltaTypeOptions[0]
46 Объявляет — auto CullingVisibility = []() { return PCG::ComponentVisualizer::GEnableCulling ? EVisibility::Visible : EVisibility::Hidden;};
48 Операция — ChildSlot [ SNew(SVerticalBox) // Header with graph name + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f, 4.0f, 4.0f) [ SNew(STextBlock) .Text_Lambda([this]() -> FText { if (UPCGGraph* PCGGraph = Graph.Get()) { return FText::Format(LOCTEXT("ManualEditHeaderFormat", "Viewport Editing ({0})"), FText::FromString(PCGGraph->GetName())); } else { return LOCTEXT("ManualEditHeaderNoGraph", "Viewport Editing"); } }) .TextStyle(FAppStyle::Get(), "NormalText.Important") ] // Node list + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2.0f) [ SAssignNew(NodeListView, SListView<TSharedPtr<FPCGManualEditNodeEntry>>) .ListItemsSource(&NodeEntries) .OnGenerateRow(this, &SPCGManualEditPanel::OnGenerateRow) .OnSelectionChanged(this, &SPCGManualEditPanel::OnListSelectionChanged) .SelectionMode(ESelectionMode::SingleToggle) .Visibility_Lambda([this]() { return CurrentMode == EPCGManualEditPanelMode::ExternallyControlled ? EVisibility::HitTestInvisible : EVisibility::Visible; }) ] // Separator + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f) [ SNew(SSeparator) .Visibility_Lambda([this]() { return GetActiveNode() != nullptr ? EVisibility::Visible : EVisibility::Collapsed; }) ] // Culling configuration + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SCheckBox) .IsChecked_Lambda([]() { return PCG::ComponentVisualizer::GEnableCulling ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([](ECheckBoxState NewState) { PCG::ComponentVisualizer::GEnableCulling = (NewState == ECheckBoxState::Checked); }) [ SNew(STextBlock) .Text(LOCTEXT("EnableCulling", "Enable Culling")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) .ToolTipText(LOCTEXT("Cullingtooltip", "Enable culling by distance of the visualizer meshes. Should be on for performance reasons.")) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .MaxWidth(2.0f) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SSeparator) .Orientation(Orient_Vertical) .Visibility_Lambda(CullingVisibility) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SCheckBox) .IsChecked_Lambda([]() { return PCG::ComponentVisualizer::GFrustumCulling ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([](ECheckBoxState NewState) { PCG::ComponentVisualizer::GFrustumCulling = (NewState == ECheckBoxState::Checked); }) .Visibility_Lambda(CullingVisibility) [ SNew(STextBlock) .Text(LOCTEXT("FrustumCulling", "Frustum Culling")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) .ToolTipText(LOCTEXT("FrustumCullingtooltip", "Will cull any debug mesh that its center is outside of the frustum of the camera. Can cull too much on the edge of the screen.")) .Visibility_Lambda(CullingVisibility) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .MaxWidth(2.0f) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SSeparator) .Orientation(Orient_Vertical) .Visibility_Lambda(CullingVisibility) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("CullingDistance", "Cull Distance")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) .ToolTipText(LOCTEXT("CullingDistanceTooltip", "Max culling distance of the visualizer meshes in centimeters.")) .Visibility_Lambda(CullingVisibility) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<float>) .MinValue(0) .Value_Lambda([]() { return PCG::ComponentVisualizer::GCullingDistance2D; }) .OnValueChanged_Lambda([](float NewValue) { PCG::ComponentVisualizer::GCullingDistance2D = FMath::Max(0.f, NewValue); }) .Visibility_Lambda(CullingVisibility) ] ] // Separator + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f) [ SNew(SSeparator) .Visibility_Lambda([this]() { return GetActiveNode() != nullptr ? EVisibility::Visible : EVisibility::Collapsed; }) ] // Configuration section (shown when a node is selected) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 6.0f) [ SAssignNew(ConfigurationSection, SVerticalBox) .Visibility(EVisibility::Collapsed) // Delta Type row + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("DeltaTypeLabel", "Delta Type:")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SComboButton) .OnGetMenuContent(this, &SPCGManualEditPanel::GenerateDeltaTypeMenu) .IsEnabled_Lambda([this]() { return GetActiveNode() != nullptr; }) .ButtonContent() [ SNew(STextBlock) .Text(this, &SPCGManualEditPanel::GetCurrentDeltaTypeLabel) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) ] ] ] // Dynamic extension widget slot + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(DeltaTypeWidgetSlot, SVerticalBox) ] ] ]
228 Вызывает RefreshNodeList()
```

<a id="sym-585278"></a>

## SPCGManualEditPanel::Construct::__anon2c2b754b0102

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 46 · function

```
SPCGManualEditPanel::Construct::__anon2c2b754b0102()
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — []
46 Возвращает PCG::ComponentVisualizer::GEnableCulling ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-585279"></a>

## SPCGManualEditPanel::Construct::__anon2c2b754b0202

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 58 · function

```
FText SPCGManualEditPanel::Construct::__anon2c2b754b0202()
```

Лямбда AST · строки 58–67

```
57 Захват лямбды — [this]
59 Если (UPCGGraph* PCGGraph = Graph.Get())
61   Возвращает FText::Format(LOCTEXT("ManualEditHeaderFormat", "Viewport Editing ({0})"), FText::FromString(PCGGraph->GetName()))
63 Иначе
65   Возвращает LOCTEXT("ManualEditHeaderNoGraph", "Viewport Editing")
```

<a id="sym-585280"></a>

## SPCGManualEditPanel::Construct::__anon2c2b754b0302

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 80 · function

```
SPCGManualEditPanel::Construct::__anon2c2b754b0302()
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [this]
80 Возвращает CurrentMode == EPCGManualEditPanelMode::ExternallyControlled ? EVisibility::HitTestInvisible : EVisibility::Visible
```

<a id="sym-585281"></a>

## SPCGManualEditPanel::Construct::__anon2c2b754b0402

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 89 · function

```
SPCGManualEditPanel::Construct::__anon2c2b754b0402()
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [this]
90 Возвращает GetActiveNode() != nullptr ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-585282"></a>

## SPCGManualEditPanel::Construct::__anon2c2b754b0502

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 105 · function

```
SPCGManualEditPanel::Construct::__anon2c2b754b0502()
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — []
105 Возвращает PCG::ComponentVisualizer::GEnableCulling ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-585283"></a>

## SPCGManualEditPanel::Construct::__anon2c2b754b0602

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 106 · function

```
SPCGManualEditPanel::Construct::__anon2c2b754b0602(ECheckBoxState NewState)
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — []
106 Записывает в PCG::ComponentVisualizer::GEnableCulling значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-585284"></a>

## SPCGManualEditPanel::Construct::__anon2c2b754b0702

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 129 · function

```
SPCGManualEditPanel::Construct::__anon2c2b754b0702()
```

Лямбда AST · строки 129–129

```
129 Захват лямбды — []
129 Возвращает PCG::ComponentVisualizer::GFrustumCulling ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-585285"></a>

## SPCGManualEditPanel::Construct::__anon2c2b754b0802

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 130 · function

```
SPCGManualEditPanel::Construct::__anon2c2b754b0802(ECheckBoxState NewState)
```

Лямбда AST · строки 130–130

```
130 Захват лямбды — []
130 Записывает в PCG::ComponentVisualizer::GFrustumCulling значение (NewState == ECheckBoxState::Checked)
```

<a id="sym-585286"></a>

## SPCGManualEditPanel::Construct::__anon2c2b754b0902

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 166 · function

```
SPCGManualEditPanel::Construct::__anon2c2b754b0902()
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — []
166 Возвращает PCG::ComponentVisualizer::GCullingDistance2D
```

<a id="sym-585287"></a>

## SPCGManualEditPanel::Construct::__anon2c2b754b0a02

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 167 · function

```
SPCGManualEditPanel::Construct::__anon2c2b754b0a02(float NewValue)
```

Лямбда AST · строки 167–167

```
167 Захват лямбды — []
167 Записывает в PCG::ComponentVisualizer::GCullingDistance2D значение FMath::Max(0.f, NewValue)
```

<a id="sym-585288"></a>

## SPCGManualEditPanel::Construct::__anon2c2b754b0b02

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 178 · function

```
SPCGManualEditPanel::Construct::__anon2c2b754b0b02()
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — [this]
179 Возвращает GetActiveNode() != nullptr ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-585289"></a>

## SPCGManualEditPanel::Construct::__anon2c2b754b0c02

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 210 · function

```
SPCGManualEditPanel::Construct::__anon2c2b754b0c02()
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — [this]
210 Возвращает GetActiveNode() != nullptr
```

<a id="sym-585290"></a>

## SPCGManualEditPanel::RefreshNodeList

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 231 · function

```
void SPCGManualEditPanel::RefreshNodeList()
```

AST · строки 231–321

```
234 Объявляет — const UPCGNode* PreviouslySelectedNode = GetActiveNode();
236 Вызывает NodeEntries.Empty()
238 Объявляет — const UPCGGraph* PCGGraph = Graph.Get();
239 Если (!PCGGraph)
241   Если (NodeListView.IsValid())
243     Вызывает NodeListView->RequestListRefresh()
245   Завершает вызов без значения
248 Вызывает PCGGraph->ForEachNodeRecursively([this, PCGGraph](UPCGNode* Node) -> bool { const UPCGSettingsInterface* Settings = Node ? Node->GetSettingsInterface() : nullptr; if (!Settings) { return true; } const bool bIsMarked = Settings->IsMarkedForManualEditing(); const bool bIsTemporarilyMarked = Settings->IsTemporaryManualEditingEnabled(); // Only show nodes that are marked for editing or currently V-key activated if (!bIsMarked && !bIsTemporarilyMarked) { return true; } // Do not surface disabled nodes for manual editing even if they're marked. if (!Settings->bEnabled) { return true; } TSharedPtr<FPCGManualEditNodeEntry> Entry = MakeShared<FPCGManualEditNodeEntry>(); Entry->Node = Node; Entry->bIsMarked = bIsMarked; Entry->bIsTemporary = bIsTemporarilyMarked && !bIsMarked; Entry->bIsActive = bIsTemporarilyMarked; // Prefix the display name with the containing subgraph name so users can tell apart inner nodes from top-level ones. const UPCGGraph* OuterGraph = Node->GetTypedOuter<UPCGGraph>(); Entry->DisplayName = (OuterGraph && OuterGraph != PCGGraph) ? FText::Format(LOCTEXT("InnerNodeDisplayName", "{0} / {1}"), OuterGraph->GetDisplayName(), Node->GetNodeTitle(EPCGNodeTitleType::ListView)) : Node->GetNodeTitle(EPCGNodeTitleType::ListView); NodeEntries.Add(Entry); return true; })
288 Если (NodeListView.IsValid())
290   Вызывает NodeListView->RequestListRefresh()
293   Объявляет — TSharedPtr<FPCGManualEditNodeEntry> EntryToSelect;
294   Перебор — for (const TSharedPtr<FPCGManualEditNodeEntry>& Entry : NodeEntries)
296     Если (Entry->bIsActive)
298       Записывает в EntryToSelect значение Entry
299       Выходит из ближайшего цикла или switch — break;
302     Если (!EntryToSelect && PreviouslySelectedNode && Entry->Node == PreviouslySelectedNode)
304       Записывает в EntryToSelect значение Entry
308   Если (EntryToSelect)
310     Записывает в EntryToSelect->bIsActive значение true
311     Записывает в ActiveNode значение EntryToSelect->Node
312     Вызывает NodeListView->SetSelection(EntryToSelect, ESelectInfo::Direct)
314   Иначе
316     Записывает в ActiveNode значение nullptr
320 Вызывает UpdateConfigurationSection()
```

<a id="sym-585291"></a>

## SPCGManualEditPanel::RefreshNodeList::__anon2c2b754b0d02

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 249 · function

```
bool SPCGManualEditPanel::RefreshNodeList::__anon2c2b754b0d02(UPCGNode* Node)
```

Лямбда AST · строки 249–286

```
248 Захват лямбды — [this, PCGGraph]
250 Объявляет — const UPCGSettingsInterface* Settings = Node ? Node->GetSettingsInterface() : nullptr;
251 Если (!Settings)
253   Возвращает true
256 Объявляет — const bool bIsMarked = Settings->IsMarkedForManualEditing();
257 Объявляет — const bool bIsTemporarilyMarked = Settings->IsTemporaryManualEditingEnabled();
260 Если (!bIsMarked && !bIsTemporarilyMarked)
262   Возвращает true
266 Если (!Settings->bEnabled)
268   Возвращает true
271 Объявляет — TSharedPtr<FPCGManualEditNodeEntry> Entry = MakeShared<FPCGManualEditNodeEntry>();
272 Записывает в Entry->Node значение Node
273 Записывает в Entry->bIsMarked значение bIsMarked
274 Записывает в Entry->bIsTemporary значение bIsTemporarilyMarked && !bIsMarked
275 Записывает в Entry->bIsActive значение bIsTemporarilyMarked
278 Объявляет — const UPCGGraph* OuterGraph = Node->GetTypedOuter<UPCGGraph>();
279 Записывает в Entry->DisplayName значение (OuterGraph && OuterGraph != PCGGraph) ? FText::Format(LOCTEXT("InnerNodeDisplayName", "{0} / {1}"), OuterGraph->GetDisplayName(), Node->GetNodeTitle(EPCGNodeTitleType::ListView)) : Node->GetNodeTitle(EPCGNodeTitleType::ListView)
283 Вызывает NodeEntries.Add(Entry)
285 Возвращает true
```

<a id="sym-585292"></a>

## SPCGManualEditPanel::SelectNodeInList

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 323 · function

```
void SPCGManualEditPanel::SelectNodeInList(const UPCGNode * InNode)
```

AST · строки 323–340

```
325 Если (!InNode || !NodeListView.IsValid())
327   Завершает вызов без значения
330 Перебор — for (const TSharedPtr<FPCGManualEditNodeEntry>& Entry : NodeEntries)
332   Если (Entry.IsValid() && Entry->Node.Get() == InNode)
334     Вызывает NodeListView->SetSelection(Entry)
335     Вызывает NodeListView->RequestScrollIntoView(Entry)
337     Завершает вызов без значения
```

<a id="sym-585293"></a>

## SPCGManualEditPanel::OnListSelectionChanged

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 342 · function

```
void SPCGManualEditPanel::OnListSelectionChanged(TSharedPtr<FPCGManualEditNodeEntry> SelectedEntry,const ESelectInfo::Type SelectInfo)
```

AST · строки 342–403

```
344 Если (SelectInfo == ESelectInfo::Direct)
346   Завершает вызов без значения
349 Объявляет — const UPCGGraph* PCGGraph = Graph.Get();
350 Если (!PCGGraph)
352   Завершает вызов без значения
356 Объявляет — const bool bIsDeselection = !SelectedEntry.IsValid() || !SelectedEntry->Node.IsValid();
357 Записывает в ActiveNode значение bIsDeselection ? nullptr : SelectedEntry->Node
361 Если (GUnrealEd)
363   Если (TSharedPtr<FComponentVisualizer> Visualizer = GUnrealEd->FindComponentVisualizer(UPCGComponent::StaticClass()->GetFName()))
365     Если (FPCGComponentVisualizer* PCGVisualizer = static_cast<FPCGComponentVisualizer*>(Visualizer.Get()))
367       Вызывает PCGVisualizer->ClearActiveSelection()
373 Если (!bIsDeselection)
375   Вызывает OnNodeSelected.ExecuteIfBound(SelectedEntry->Node.Get())
379 Если (CurrentMode == EPCGManualEditPanelMode::UserControlled)
382   Объявляет — auto RemoveTempFlag = [](const UPCGNode* Node) { if (UPCGSettingsInterface* Settings = Node ? Node->GetSettingsInterface() : nullptr) { Settings->SetTemporaryManualEditingEnabled(false); } return true; };
392   Вызывает PCGGraph->ForEachNodeRecursively(MoveTemp(RemoveTempFlag))
396 Вызывает RefreshNodeList()
399 Если (GEditor)
401   Вызывает GEditor->RedrawAllViewports()
```

<a id="sym-585294"></a>

## SPCGManualEditPanel::OnListSelectionChanged::__anon2c2b754b0e02

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 383 · function

```
SPCGManualEditPanel::OnListSelectionChanged::__anon2c2b754b0e02(const UPCGNode* Node)
```

Лямбда AST · строки 383–390

```
382 Захват лямбды — []
384 Если (UPCGSettingsInterface* Settings = Node ? Node->GetSettingsInterface() : nullptr)
386   Вызывает Settings->SetTemporaryManualEditingEnabled(false)
389 Возвращает true
```

<a id="sym-585295"></a>

## SPCGManualEditPanel::OnGenerateRow

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 405 · function

```
TSharedRef<ITableRow> SPCGManualEditPanel::OnGenerateRow(TSharedPtr<FPCGManualEditNodeEntry> Entry,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 405–476

```
408 Объявляет — FLinearColor TextColor = FLinearColor::White;
409 Если (Entry->bIsActive)
411   Записывает в TextColor значение FLinearColor::Green
413 Иначе
413   Если (Entry->bIsMarked)
415     Записывает в TextColor значение FLinearColor(0.4f, 0.7f, 1.0f)
418 Объявляет — TSharedPtr<STableRow<TSharedPtr<FPCGManualEditNodeEntry>>> Row;
420 Операция — SAssignNew(Row, STableRow<TSharedPtr<FPCGManualEditNodeEntry>>, OwnerTable) [ SNew(SHorizontalBox) // Node name + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(4.0f, 2.0f) [ SNew(STextBlock) .Text(Entry->DisplayName) .ColorAndOpacity(TextColor) ] // Jump to node in graph editor + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .ToolTipText(LOCTEXT("JumpToNodeTooltip", "Focus on this node in the graph editor")) .Visibility_Lambda([WeakRow = TWeakPtr<SWidget>(Row)]() { TSharedPtr<SWidget> PinnedRow = WeakRow.Pin(); return (PinnedRow.IsValid() && PinnedRow->IsHovered()) ? EVisibility::Visible : EVisibility::Hidden; }) .OnClicked_Lambda([this, WeakNode = Entry->Node]() -> FReply { if (const UPCGNode* Node = WeakNode.Get()) { OnJumpToNode.ExecuteIfBound(Node); } return FReply::Handled(); }) [ SNew(SImage) .Image(FPCGEditorStyle::Get().GetBrush("PCG.Editor.JumpTo")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // Active indicator + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(STextBlock) .Text(Entry->bIsActive ? LOCTEXT("ActiveIndicator", "LIVE") : FText::GetEmpty()) .ColorAndOpacity(FLinearColor::Green) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 8)) ] ]
475 Возвращает Row.ToSharedRef()
```

<a id="sym-585296"></a>

## SPCGManualEditPanel::OnGenerateRow::__anon2c2b754b0f02

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 444 · function

```
SPCGManualEditPanel::OnGenerateRow::__anon2c2b754b0f02()
```

Лямбда AST · строки 444–447

```
443 Захват лямбды — [WeakRow = TWeakPtr<SWidget>(Row)]
445 Объявляет — TSharedPtr<SWidget> PinnedRow = WeakRow.Pin();
446 Возвращает (PinnedRow.IsValid() && PinnedRow->IsHovered()) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-585297"></a>

## SPCGManualEditPanel::OnGenerateRow::__anon2c2b754b1002

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 449 · function

```
FReply SPCGManualEditPanel::OnGenerateRow::__anon2c2b754b1002()
```

Лямбда AST · строки 449–455

```
448 Захват лямбды — [this, WeakNode = Entry->Node]
450 Если (const UPCGNode* Node = WeakNode.Get())
452   Вызывает OnJumpToNode.ExecuteIfBound(Node)
454 Возвращает FReply::Handled()
```

<a id="sym-585298"></a>

## SPCGManualEditPanel::CreateOverlayWidget

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 478 · function

```
TSharedRef<SWidget> SPCGManualEditPanel::CreateOverlayWidget()
```

AST · строки 478–514

```
480 Объявляет — TSharedRef<SPCGManualEditPanel> Self = SharedThis(this);
482 Операция — SAssignNew(OverlayWidget, UE::ToolWidgets::SDraggableBoxOverlay) .HAlign(HAlign_Right) .VAlign(VAlign_Top) .InitialAlignmentOffset(FVector2f(20.0f, 60.0f)) .Draggable(true) [ SNew(SBackgroundBlur) .BlurStrength(8.0f) .CornerRadius(FVector4(8.0f, 8.0f, 8.0f, 8.0f)) [ SNew(SBorder) .BorderImage(FPCGEditorStyle::Get().GetBrush("PCG.OverlayBackgroundBrush")) .Padding(4.0f) [ SNew(SBorder) .BorderImage(FPCGEditorStyle::Get().GetBrush("PCG.OverlayInnerPanelBrush")) .Padding(6.0f) [ SNew(SBox) .MinDesiredWidth(250.0f) .MinDesiredHeight(120.0f) .MaxDesiredWidth(350.0f) .MaxDesiredHeight(500.0f) [ Self ] ] ] ] ]
513 Возвращает StaticCastSharedRef<SWidget>(OverlayWidget.ToSharedRef())
```

<a id="sym-585299"></a>

## SPCGManualEditPanel::GetOverlayWidget

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 516 · function

```
TSharedPtr<SWidget> SPCGManualEditPanel::GetOverlayWidget() const
```

AST · строки 516–519

```
518 Возвращает OverlayWidget
```

<a id="sym-585300"></a>

## SPCGManualEditPanel::GetConfigurationForActiveNode

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 521 · function

```
TSharedPtr<const FPCGManualEditNodeConfiguration> SPCGManualEditPanel::GetConfigurationForActiveNode() const
```

AST · строки 521–531

```
523 Объявляет — const UPCGNode* CurrentActiveNode = GetActiveNode();
524 Если (!CurrentActiveNode)
526   Возвращает nullptr
529 Объявляет — const TSharedPtr<FPCGManualEditNodeConfiguration>* Found = NodeConfigurationMap.Find(TWeakObjectPtr<const UPCGNode>(CurrentActiveNode));
530 Возвращает Found ? *Found : nullptr
```

<a id="sym-585301"></a>

## SPCGManualEditPanel::GetOrCreateConfigurationForNode

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 533 · function

```
TSharedPtr<FPCGManualEditNodeConfiguration> SPCGManualEditPanel::GetOrCreateConfigurationForNode(const UPCGNode * InNode)
```

AST · строки 533–547

```
535 Если (!InNode)
537   Возвращает nullptr
540 Объявляет — TSharedPtr<FPCGManualEditNodeConfiguration>& Configuration = NodeConfigurationMap.FindOrAdd(InNode);
541 Если (!Configuration)
543   Записывает в Configuration значение MakeShared<FPCGManualEditNodeConfiguration>()
546 Возвращает Configuration
```

<a id="sym-585302"></a>

## SPCGManualEditPanel::GetActiveNode

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 549 · function

```
const UPCGNode * SPCGManualEditPanel::GetActiveNode() const
```

Возвращает результат ActiveNode.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 549–552

```
551 Возвращает ActiveNode.Get()
```

<a id="sym-585303"></a>

## SPCGManualEditPanel::SelectNode

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 554 · function

```
void SPCGManualEditPanel::SelectNode(const UPCGNode * InNode)
```

AST · строки 554–572

```
556 Если (!InNode || !NodeListView.IsValid())
558   Завершает вызов без значения
561 Записывает в ActiveNode значение InNode
563 Перебор — for (const TSharedPtr<FPCGManualEditNodeEntry>& Entry : NodeEntries)
565   Если (Entry.IsValid() && Entry->Node == InNode)
567     Вызывает NodeListView->SetSelection(Entry, ESelectInfo::Direct)
568     Вызывает NodeListView->RequestListRefresh()
569     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-585304"></a>

## SPCGManualEditPanel::SetDeltaContext

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 574 · function

```
void SPCGManualEditPanel::SetDeltaContext(UPCGComponent * InComponent,const FPCGSourceDataStorageKey & InStorageKey)
```

AST · строки 574–584

```
576 Записывает в ActivePCGComponent значение InComponent
577 Записывает в ActiveStorageKey значение InStorageKey
579 Если (ActiveExtension)
581   Объявляет — FPCGDeltaViewportContext Context = BuildExtensionContext();
582   Вызывает ActiveExtension->RefreshLists(Context)
```

<a id="sym-585305"></a>

## SPCGManualEditPanel::SetSelectionState

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 586 · function

```
void SPCGManualEditPanel::SetSelectionState(const bool bHasSelection,const FPCGDeltaKey & SelectedKey,const FTransform & InSelectionTransform,const int32 InSelectedElementIndex,const int32 InOriginalElementIndex)
```

AST · строки 586–603

```
593 Записывает в bSelectionActive значение bHasSelection
594 Записывает в SelectionDeltaKey значение SelectedKey
595 Записывает в SelectionTransform значение InSelectionTransform
596 Записывает в SelectedElementIndex значение InSelectedElementIndex
597 Записывает в OriginalElementIndex значение InOriginalElementIndex
599 Если (ActiveExtension)
601   Вызывает ActiveExtension->UpdateContext(BuildExtensionContext())
```

<a id="sym-585306"></a>

## SPCGManualEditPanel::RefreshActiveExtensionLists

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 605 · function

```
void SPCGManualEditPanel::RefreshActiveExtensionLists()
```

AST · строки 605–611

```
607 Если (ActiveExtension)
609   Вызывает ActiveExtension->RefreshLists(BuildExtensionContext())
```

<a id="sym-585307"></a>

## SPCGManualEditPanel::SetVisualizerActions

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 613 · function

```
void SPCGManualEditPanel::SetVisualizerActions(const FPCGDeltaViewportCallbacks & InActions)
```

Выполняет присваивание VisualizerCallbacks из InActions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 613–616

```
615 Записывает в VisualizerCallbacks значение InActions
```

<a id="sym-585308"></a>

## SPCGManualEditPanel::CreateForwardingCallbacks

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 618 · function

```
FPCGDeltaViewportCallbacks SPCGManualEditPanel::CreateForwardingCallbacks()
```

AST · строки 618–649

```
621 Если (!ensure(DoesSharedInstanceExist()))
623   Возвращает {}
626 Объявляет — TWeakPtr<SPCGManualEditPanel> WeakSelf = SharedThis(this);
629 Объявляет — auto ForwardLambda = [WeakSelf](auto Member) { return [WeakSelf, Member]<typename... T>(T&&... Args) { TSharedPtr<SPCGManualEditPanel> Self = WeakSelf.Pin(); if (Self && (Self->VisualizerCallbacks.*Member)) { Invoke(Self->VisualizerCallbacks.*Member, Forward<T>(Args)...); } }; };
642 Объявляет — FPCGDeltaViewportCallbacks Callbacks;
643 Записывает в Callbacks.RevertDelta значение ForwardLambda(&FPCGDeltaViewportCallbacks::RevertDelta)
644 Записывает в Callbacks.RevertAllRestorableDeltas значение ForwardLambda(&FPCGDeltaViewportCallbacks::RevertAllRestorableDeltas)
645 Записывает в Callbacks.RequestListRefresh значение ForwardLambda(&FPCGDeltaViewportCallbacks::RequestListRefresh)
646 Записывает в Callbacks.ClearSelection значение ForwardLambda(&FPCGDeltaViewportCallbacks::ClearSelection)
647 Записывает в Callbacks.SelectElement значение ForwardLambda(&FPCGDeltaViewportCallbacks::SelectElement)
648 Возвращает Callbacks
```

<a id="sym-585309"></a>

## SPCGManualEditPanel::CreateForwardingCallbacks::__anon2c2b754b1102

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 630 · function

```
SPCGManualEditPanel::CreateForwardingCallbacks::__anon2c2b754b1102(auto Member)
```

Лямбда AST · строки 630–639

```
629 Захват лямбды — [WeakSelf]
631 Возвращает [WeakSelf, Member]<typename... T>(T&&... Args) { TSharedPtr<SPCGManualEditPanel> Self = WeakSelf.Pin(); if (Self && (Self->VisualizerCallbacks.*Member)) { Invoke(Self->VisualizerCallbacks.*Member, Forward<T>(Args)...); } }
```

<a id="sym-585310"></a>

## SPCGManualEditPanel::UpdateConfigurationSection

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 651 · function

```
void SPCGManualEditPanel::UpdateConfigurationSection()
```

AST · строки 651–669

```
653 Если (!ConfigurationSection.IsValid())
655   Завершает вызов без значения
658 Объявляет — const UPCGNode* CurrentActiveNode = GetActiveNode();
660 Вызывает ConfigurationSection->SetVisibility(EVisibility::SelfHitTestInvisible)
662 Если (CurrentActiveNode)
664   Вызывает GetOrCreateConfigurationForNode(CurrentActiveNode)
667 Вызывает SwapActiveExtensionIfChanged()
668 Вызывает UpdateAndRefreshActiveExtension()
```

<a id="sym-585311"></a>

## SPCGManualEditPanel::SwapActiveExtensionIfChanged

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 671 · function

```
void SPCGManualEditPanel::SwapActiveExtensionIfChanged()
```

AST · строки 671–697

```
673 Объявляет — IPCGDeltaViewportExtension* Extension = ActiveDeltaType ? FPCGEditorModule::GetMutableDeltaViewportExtensionRegistry().GetExtension(ActiveDeltaType) : nullptr;
675 Если (Extension == ActiveExtension)
677   Завершает вызов без значения
680 Записывает в ActiveExtension значение Extension
682 Если (!DeltaTypeWidgetSlot.IsValid())
684   Завершает вызов без значения
687 Вызывает DeltaTypeWidgetSlot->ClearChildren()
689 Если (ActiveExtension)
691   Операция — DeltaTypeWidgetSlot->AddSlot() .AutoHeight() [ ActiveExtension->CreateWidget(CreateForwardingCallbacks()) ]
```

<a id="sym-585312"></a>

## SPCGManualEditPanel::UpdateAndRefreshActiveExtension

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 699 · function

```
void SPCGManualEditPanel::UpdateAndRefreshActiveExtension()
```

AST · строки 699–709

```
701 Если (!ActiveExtension)
703   Завершает вызов без значения
706 Объявляет — const FPCGDeltaViewportContext Context = BuildExtensionContext();
707 Вызывает ActiveExtension->UpdateContext(Context)
708 Вызывает ActiveExtension->RefreshLists(Context)
```

<a id="sym-585313"></a>

## SPCGManualEditPanel::OnDeltaTypeChanged

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 711 · function

```
void SPCGManualEditPanel::OnDeltaTypeChanged(const UScriptStruct * InType,ESelectInfo::Type SelectInfo)
```

AST · строки 711–721

```
713 Записывает в ActiveDeltaType значение InType
715 Если (VisualizerCallbacks.ClearSelection)
717   Вызывает VisualizerCallbacks.ClearSelection()
720 Вызывает UpdateConfigurationSection()
```

<a id="sym-585314"></a>

## SPCGManualEditPanel::GenerateDeltaTypeMenu

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 723 · function

```
TSharedRef<SWidget> SPCGManualEditPanel::GenerateDeltaTypeMenu()
```

AST · строки 723–744

```
725 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr);
727 Перебор — for (const UScriptStruct* Type : DeltaTypeOptions)
729   Объявляет — FText Label;
730   Если (const IPCGDeltaViewportExtension* Extension = FPCGEditorModule::GetConstDeltaViewportExtensionRegistry().GetExtension(Type))
732     Записывает в Label значение Extension->GetDisplayName()
735   Вызывает MenuBuilder.AddMenuEntry( Label, FText::GetEmpty(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SPCGManualEditPanel::OnDeltaTypeChanged, Type, ESelectInfo::OnMouseClick)) )
743 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-585315"></a>

## SPCGManualEditPanel::GetCurrentDeltaTypeLabel

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 746 · function

```
FText SPCGManualEditPanel::GetCurrentDeltaTypeLabel() const
```

AST · строки 746–757

```
748 Если (ActiveDeltaType)
750   Если (const IPCGDeltaViewportExtension* Extension = FPCGEditorModule::GetConstDeltaViewportExtensionRegistry().GetExtension(ActiveDeltaType))
752     Возвращает Extension->GetDisplayName()
756 Возвращает FText::GetEmpty()
```

<a id="sym-585316"></a>

## SPCGManualEditPanel::BuildExtensionContext

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.cpp, строка 759 · function

```
FPCGDeltaViewportContext SPCGManualEditPanel::BuildExtensionContext()
```

AST · строки 759–772

```
761 Объявляет — FPCGDeltaViewportContext Context;
762 Записывает в Context.bSelectionActive значение bSelectionActive
763 Записывает в Context.SelectionDeltaKey значение SelectionDeltaKey
764 Записывает в Context.SelectionTransform значение SelectionTransform
765 Записывает в Context.SelectedElementIndex значение SelectedElementIndex
766 Записывает в Context.OriginalElementIndex значение OriginalElementIndex
767 Записывает в Context.ActivePCGComponent значение ActivePCGComponent
768 Записывает в Context.ActiveStorageKey значение ActiveStorageKey
769 Записывает в Context.NodeConfiguration значение GetConfigurationForActiveNode()
771 Возвращает Context
```

<a id="sym-585317"></a>

## DECLARE_DELEGATE_OneParam

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 23 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPCGManualEditPanelNodeSelected,const UPCGNode *)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPCGManualEditPanelNodeSelected,const UPCGNode *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-585318"></a>

## DECLARE_DELEGATE_OneParam

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 24 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPCGJumpToNode,const UPCGNode *)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPCGJumpToNode,const UPCGNode *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-585319"></a>

## SPCGManualEditPanel::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 55 · function

```
SPCGManualEditPanel::SLATE_BEGIN_ARGS(SPCGManualEditPanel)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-585320"></a>

## SPCGManualEditPanel::SLATE_ARGUMENT

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 56 · prototype

```
SPCGManualEditPanel::SLATE_ARGUMENT(TWeakObjectPtr<UPCGGraph>,Graph)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-585321"></a>

## SPCGManualEditPanel::RefreshNodeList

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 62 · prototype

```
void SPCGManualEditPanel::RefreshNodeList()
```

[Разбор связанной реализации](symbols-0586.md#sym-585290)

Комментарий исходника

```
Refresh the node list from the graph.
```

<a id="sym-585322"></a>

## SPCGManualEditPanel::SelectNodeInList

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 65 · prototype

```
void SPCGManualEditPanel::SelectNodeInList(const UPCGNode * InNode)
```

[Разбор связанной реализации](symbols-0586.md#sym-585292)

Комментарий исходника

```
Selects the given node in the panel's list.
```

<a id="sym-585323"></a>

## SPCGManualEditPanel::GetOverlayWidget

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 68 · prototype

```
TSharedPtr<SWidget> SPCGManualEditPanel::GetOverlayWidget() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585299)

Комментарий исходника

```
Get the overlay wrapper widget.
```

<a id="sym-585324"></a>

## SPCGManualEditPanel::CreateOverlayWidget

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 71 · prototype

```
TSharedRef<SWidget> SPCGManualEditPanel::CreateOverlayWidget()
```

[Разбор связанной реализации](symbols-0586.md#sym-585298)

Комментарий исходника

```
Create the overlay wrapper around this panel for viewport integration.
```

<a id="sym-585325"></a>

## SPCGManualEditPanel::GetConfigurationForActiveNode

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 74 · prototype

```
TSharedPtr<const FPCGManualEditNodeConfiguration> SPCGManualEditPanel::GetConfigurationForActiveNode() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585300)

Комментарий исходника

```
Returns the configuration for the currently selected node, or nullptr if none.
```

<a id="sym-585326"></a>

## SPCGManualEditPanel::GetOrCreateConfigurationForNode

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 77 · prototype

```
TSharedPtr<FPCGManualEditNodeConfiguration> SPCGManualEditPanel::GetOrCreateConfigurationForNode(const UPCGNode * InNode)
```

[Разбор связанной реализации](symbols-0586.md#sym-585301)

Комментарий исходника

```
Returns the configuration for the specified node, creating it on demand.
```

<a id="sym-585327"></a>

## SPCGManualEditPanel::SetDeltaContext

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 80 · prototype

```
void SPCGManualEditPanel::SetDeltaContext(UPCGComponent * InComponent,const FPCGSourceDataStorageKey & InStorageKey)
```

[Разбор связанной реализации](symbols-0586.md#sym-585304)

Комментарий исходника

```
Sets the active delta context for querying the collection.
```

<a id="sym-585328"></a>

## SPCGManualEditPanel::SetSelectionState

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 83 · prototype

```
void SPCGManualEditPanel::SetSelectionState(bool bHasSelection,const FPCGDeltaKey & SelectedKey,const FTransform & InSelectionTransform=FTransform::Identity,int32 InSelectedElementIndex=INDEX_NONE,int32 InOriginalElementIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0586.md#sym-585305)

Комментарий исходника

```
Update the panel and visualizer's current selection.
```

<a id="sym-585329"></a>

## SPCGManualEditPanel::RefreshActiveExtensionLists

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 91 · prototype

```
void SPCGManualEditPanel::RefreshActiveExtensionLists()
```

[Разбор связанной реализации](symbols-0586.md#sym-585306)

Комментарий исходника

```
Refresh the active extension's lists from the current delta context.
```

<a id="sym-585330"></a>

## SPCGManualEditPanel::SetVisualizerActions

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 94 · prototype

```
void SPCGManualEditPanel::SetVisualizerActions(const FPCGDeltaViewportCallbacks & InActions)
```

[Разбор связанной реализации](symbols-0586.md#sym-585307)

Комментарий исходника

```
Provide the visualizer callbacks for extensions to invoke.
```

<a id="sym-585331"></a>

## SPCGManualEditPanel::GetActiveNode

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 103 · prototype

```
const UPCGNode * SPCGManualEditPanel::GetActiveNode() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585302)

Комментарий исходника

```
Returns the currently selected node or nullptr if none.
```

<a id="sym-585332"></a>

## SPCGManualEditPanel::SelectNode

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 106 · prototype

```
void SPCGManualEditPanel::SelectNode(const UPCGNode * InNode)
```

[Разбор связанной реализации](symbols-0586.md#sym-585303)

Комментарий исходника

```
Drives the node list selection.
```

<a id="sym-585333"></a>

## SPCGManualEditPanel::GetMode

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 109 · function

```
EPCGManualEditPanelMode SPCGManualEditPanel::GetMode() const
```

AST · строки 109–109

```
109 Возвращает CurrentMode
```

<a id="sym-585334"></a>

## SPCGManualEditPanel::SetMode

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 112 · function

```
void SPCGManualEditPanel::SetMode(const EPCGManualEditPanelMode InMode)
```

Выполняет присваивание CurrentMode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–112

```
112 Записывает в CurrentMode значение InMode
```

<a id="sym-585335"></a>

## SPCGManualEditPanel::GetActiveDeltaType

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 115 · function

```
const UScriptStruct * SPCGManualEditPanel::GetActiveDeltaType() const
```

AST · строки 115–115

```
115 Возвращает ActiveDeltaType
```

<a id="sym-585336"></a>

## SPCGManualEditPanel::OnGenerateRow

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 118 · prototype

```
TSharedRef<ITableRow> SPCGManualEditPanel::OnGenerateRow(TSharedPtr<FPCGManualEditNodeEntry> Entry,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0586.md#sym-585295)

<a id="sym-585337"></a>

## SPCGManualEditPanel::OnListSelectionChanged

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 119 · prototype

```
void SPCGManualEditPanel::OnListSelectionChanged(TSharedPtr<FPCGManualEditNodeEntry> SelectedEntry,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0586.md#sym-585293)

<a id="sym-585338"></a>

## SPCGManualEditPanel::OnDeltaTypeChanged

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 120 · prototype

```
void SPCGManualEditPanel::OnDeltaTypeChanged(const UScriptStruct * InType,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0586.md#sym-585313)

<a id="sym-585339"></a>

## SPCGManualEditPanel::GenerateDeltaTypeMenu

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 121 · prototype

```
TSharedRef<SWidget> SPCGManualEditPanel::GenerateDeltaTypeMenu()
```

[Разбор связанной реализации](symbols-0586.md#sym-585314)

<a id="sym-585340"></a>

## SPCGManualEditPanel::GetCurrentDeltaTypeLabel

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 122 · prototype

```
FText SPCGManualEditPanel::GetCurrentDeltaTypeLabel() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585315)

<a id="sym-585341"></a>

## SPCGManualEditPanel::UpdateConfigurationSection

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 125 · prototype

```
void SPCGManualEditPanel::UpdateConfigurationSection()
```

[Разбор связанной реализации](symbols-0586.md#sym-585310)

Комментарий исходника

```
Rebuilds the configuration section visibility and content.
```

<a id="sym-585342"></a>

## SPCGManualEditPanel::SwapActiveExtensionIfChanged

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 128 · prototype

```
void SPCGManualEditPanel::SwapActiveExtensionIfChanged()
```

[Разбор связанной реализации](symbols-0586.md#sym-585311)

Комментарий исходника

```
Swap the active extension (and its widget) when the active delta type changes.
```

<a id="sym-585343"></a>

## SPCGManualEditPanel::UpdateAndRefreshActiveExtension

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 131 · prototype

```
void SPCGManualEditPanel::UpdateAndRefreshActiveExtension()
```

[Разбор связанной реализации](symbols-0586.md#sym-585312)

Комментарий исходника

```
Push the current panel state into the active extension and refresh its lists.
```

<a id="sym-585344"></a>

## SPCGManualEditPanel::BuildExtensionContext

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 134 · prototype

```
FPCGDeltaViewportContext SPCGManualEditPanel::BuildExtensionContext()
```

[Разбор связанной реализации](symbols-0586.md#sym-585316)

Комментарий исходника

```
Builds an FPCGDeltaViewportContext from current panel state.
```

<a id="sym-585345"></a>

## SPCGManualEditPanel::CreateForwardingCallbacks

Plugins/PCG/Source/PCGEditor/Private/SPCGManualEditPanel.h, строка 137 · prototype

```
FPCGDeltaViewportCallbacks SPCGManualEditPanel::CreateForwardingCallbacks()
```

[Разбор связанной реализации](symbols-0586.md#sym-585308)

Комментарий исходника

```
Builds the callbacks to be forwarded to the extensions.
```

<a id="sym-585346"></a>

## PCGActionsHelpers::IsValid

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 53 · function

```
bool PCGActionsHelpers::IsValid(const EPCGDataTypeCompatibilityResult Result,const ECompatibilityMask Mask)
```

AST · строки 53–65

```
55 Объявляет — const bool bIsValid = PCGDataTypeCompatibilityResult::IsValid(Result);
57 Если (!bIsValid || Mask == ECompatibilityMask::NoMask)
59   Возвращает bIsValid
61 Иначе
63   Возвращает !!(Mask & static_cast<ECompatibilityMask>(1 << std::underlying_type_t<EPCGDataTypeCompatibilityResult>(Result)))
```

<a id="sym-585347"></a>

## PCGActionsHelpers::GetPinAndCompatibilityMask

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 67 · function

```
ECompatibilityMask PCGActionsHelpers::GetPinAndCompatibilityMask(const UEdGraphPin * Pin,const UPCGEditorGraph * PCGEdGraph,const UPCGPin * & OutPin)
```

AST · строки 67–76

```
69 Объявляет — const UEdGraphNode* Node = Pin ? Pin->GetOwningNode() : nullptr;
70 Объявляет — const UPCGEditorGraphNodeBase* EditorNode = Cast<UPCGEditorGraphNodeBase>(Node);
71 Объявляет — const UPCGNode* PCGNode = EditorNode ? EditorNode->GetPCGNode() : nullptr;
72 Записывает в OutPin значение (Pin && PCGNode) ? (Pin->Direction == EGPD_Output ? PCGNode->GetOutputPin(Pin->PinName) : PCGNode->GetInputPin(Pin->PinName)) : nullptr
74 Объявляет — const FPCGEditor* PCGEditor = PCGEdGraph ? PCGEdGraph->GetEditor().Pin().Get() : nullptr;
75 Возвращает PCGEditor ? PCGEditor->GetContextualCompatibilityMask() : ECompatibilityMask::NoMask
```

<a id="sym-585348"></a>

## PCGActionsHelpers::HasCompatiblePins

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 78 · function

```
bool PCGActionsHelpers::HasCompatiblePins(const UPCGPin * Pin,const TArray<FPCGPinProperties> & PinProps,ECompatibilityMask CompatibilityMask)
```

AST · строки 78–103

```
80 Если (!Pin || CompatibilityMask == ECompatibilityMask::NoMask)
83   Возвращает true
86 Если (Pin->IsOutputPin())
88   Объявляет — const bool bHasRequiredPins = Algo::AnyOf(PinProps, [](const FPCGPinProperties& Props) { return Props.IsRequiredPin(); });
89   Объявляет — const bool bHasNormalPins = Algo::AnyOf(PinProps, [](const FPCGPinProperties& Props) { return Props.IsNormalPin(); });
91   Возвращает Algo::AnyOf(PinProps, [Pin, bHasRequiredPins, bHasNormalPins, CompatibilityMask](const FPCGPinProperties& Props) { return (Props.IsRequiredPin() || (!bHasRequiredPins && Props.IsNormalPin()) || (!bHasRequiredPins && !bHasNormalPins && Props.IsAdvancedPin())) && IsValid(FPCGModule::GetConstDataTypeRegistry().IsCompatible(Pin->GetCurrentTypesID(), Props.AllowedTypes), CompatibilityMask); })
99 Иначе
101   Возвращает Algo::AnyOf(PinProps, [Pin, CompatibilityMask](const FPCGPinProperties& Props) { return IsValid(FPCGModule::GetConstDataTypeRegistry().IsCompatible(Props.AllowedTypes, Pin->GetCurrentTypesID()), CompatibilityMask); })
```

<a id="sym-585349"></a>

## PCGActionsHelpers::HasCompatiblePins::__anon7c2150ee0102

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 88 · function

```
PCGActionsHelpers::HasCompatiblePins::__anon7c2150ee0102(const FPCGPinProperties& Props)
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — []
88 Возвращает Props.IsRequiredPin()
```

<a id="sym-585350"></a>

## PCGActionsHelpers::HasCompatiblePins::__anon7c2150ee0202

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 89 · function

```
PCGActionsHelpers::HasCompatiblePins::__anon7c2150ee0202(const FPCGPinProperties& Props)
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — []
89 Возвращает Props.IsNormalPin()
```

<a id="sym-585351"></a>

## PCGActionsHelpers::HasCompatiblePins::__anon7c2150ee0302

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 92 · function

```
PCGActionsHelpers::HasCompatiblePins::__anon7c2150ee0302(const FPCGPinProperties& Props)
```

Лямбда AST · строки 92–97

```
91 Захват лямбды — [Pin, bHasRequiredPins, bHasNormalPins, CompatibilityMask]
93 Возвращает (Props.IsRequiredPin() || (!bHasRequiredPins && Props.IsNormalPin()) || (!bHasRequiredPins && !bHasNormalPins && Props.IsAdvancedPin())) && IsValid(FPCGModule::GetConstDataTypeRegistry().IsCompatible(Pin->GetCurrentTypesID(), Props.AllowedTypes), CompatibilityMask)
```

<a id="sym-585352"></a>

## PCGActionsHelpers::HasCompatiblePins::__anon7c2150ee0402

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 101 · function

```
PCGActionsHelpers::HasCompatiblePins::__anon7c2150ee0402(const FPCGPinProperties& Props)
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — [Pin, CompatibilityMask]
101 Возвращает IsValid(FPCGModule::GetConstDataTypeRegistry().IsCompatible(Props.AllowedTypes, Pin->GetCurrentTypesID()), CompatibilityMask)
```

<a id="sym-585353"></a>

## PCGActionsHelpers::IsCompatibleSettings

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 105 · function

```
bool PCGActionsHelpers::IsCompatibleSettings(const UPCGSettings * Settings,const UPCGPin * Pin,ECompatibilityMask CompatibilityMask)
```

AST · строки 105–114

```
107 Если (!Settings || !Pin || CompatibilityMask == ECompatibilityMask::NoMask)
110   Возвращает true
113 Возвращает HasCompatiblePins(Pin, Pin->IsOutputPin() ? Settings->InputPinProperties() : Settings->OutputPinProperties(), CompatibilityMask)
```

<a id="sym-585354"></a>

## PCGActionsHelpers::IsCompatibleType

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 116 · function

```
bool PCGActionsHelpers::IsCompatibleType(const UPCGPin * Pin,FPCGDataTypeIdentifier AllowedTypes,ECompatibilityMask CompatibilityMask)
```

AST · строки 116–131

```
118 Если (!Pin)
120   Возвращает true
123 Если (Pin->IsOutputPin())
125   Возвращает IsValid(FPCGModule::GetConstDataTypeRegistry().IsCompatible(Pin->GetCurrentTypesID(), { AllowedTypes }), CompatibilityMask)
127 Иначе
129   Возвращает IsValid(FPCGModule::GetConstDataTypeRegistry().IsCompatible({ AllowedTypes }, Pin->GetCurrentTypesID()), CompatibilityMask)
```

<a id="sym-585355"></a>

## FPCGActionsFilter::FPCGActionsFilter

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 134 · function

```
FPCGActionsFilter::FPCGActionsFilter(const UEdGraph * InEdGraph,EPCGElementType InElementFilterType,FPCGGraphEditorCustomization InCustomization)
```

AST · строки 134–139

```
135 Инициализирует — : FilterType(InElementFilterType) , Graph(Cast<UPCGEditorGraph>(InEdGraph)) , Customization(MoveTemp(InCustomization))
138 Пустое тело функции.
```

<a id="sym-585356"></a>

## FPCGActionsFilter::Accepts

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 141 · function

```
bool FPCGActionsFilter::Accepts(const FText & InCategory) const
```

Возвращает результат Customization.Accepts с аргументами InCategory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает Customization.Accepts(InCategory)
```

<a id="sym-585357"></a>

## UPCGEditorGraphSchema::GetPaletteActions

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 146 · function

```
void UPCGEditorGraphSchema::GetPaletteActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FPCGActionsFilter & ActionFilter) const
```

Передаёт управление GetGraphActions с аргументами ActionMenuBuilder, ActionFilter, /*bIsContextual=*/false. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает GetGraphActions(ActionMenuBuilder, ActionFilter, /*bIsContextual=*/false)
```

<a id="sym-585358"></a>

## UPCGEditorGraphSchema::GetSubgraphSettingsClass

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 151 · function

```
TSubclassOf<UPCGBaseSubgraphSettings> UPCGEditorGraphSchema::GetSubgraphSettingsClass() const
```

Возвращает результат UPCGSubgraphSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает UPCGSubgraphSettings::StaticClass()
```

<a id="sym-585359"></a>

## UPCGEditorGraphSchema::GetGraphEditorCustomization

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 156 · function

```
const FPCGGraphEditorCustomization & UPCGEditorGraphSchema::GetGraphEditorCustomization(const UEdGraph * InEdGraph) const
```

Границы Ctags · строки 156–161

```
158 Объявляет — static const FPCGGraphEditorCustomization Default{};
159 Объявляет — const UPCGEditorGraph* PCGGraph = Cast<UPCGEditorGraph>(InEdGraph);
160 Возвращает (PCGGraph && PCGGraph->GetPCGGraph()) ? PCGGraph->GetPCGGraph()->GraphCustomization : Default
```

<a id="sym-585360"></a>

## UPCGEditorGraphSchema::GetGraphContextActions

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 163 · function

```
void UPCGEditorGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

AST · строки 163–170

```
165 Вызывает Super::GetGraphContextActions(ContextMenuBuilder)
167 Объявляет — FPCGActionsFilter ActionFilter(ContextMenuBuilder.CurrentGraph, GetElementTypeFiltering(), GetGraphEditorCustomization(ContextMenuBuilder.CurrentGraph));
169 Вызывает GetGraphActions(ContextMenuBuilder, ActionFilter, /*bIsContextual=*/true)
```

<a id="sym-585361"></a>

## UPCGEditorGraphSchema::GetGraphActions

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 172 · function

```
void UPCGEditorGraphSchema::GetGraphActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FPCGActionsFilter & ActionFilter,bool bIsContextual) const
```

AST · строки 172–201

```
174 Объявляет — EPCGElementType ElementTypeFilter = ActionFilter.FilterType;
176 Если (!!(ElementTypeFilter & EPCGElementType::Native))
178   Вызывает GetNativeElementActions(ActionMenuBuilder, ActionFilter)
180 Если (!!(ElementTypeFilter & EPCGElementType::Subgraph))
182   Вызывает GetSubgraphElementActions(ActionMenuBuilder, ActionFilter)
184 Если (!!(ElementTypeFilter & EPCGElementType::Blueprint))
186   Вызывает GetBlueprintElementActions(ActionMenuBuilder, ActionFilter)
188 Если (!!(ElementTypeFilter & EPCGElementType::Settings))
190   Вызывает GetSettingsElementActions(ActionMenuBuilder, ActionFilter, bIsContextual)
192 Если (!!(ElementTypeFilter & EPCGElementType::Asset))
194   Вызывает GetDataAssetActions(ActionMenuBuilder, ActionFilter)
196 Если (!!(ElementTypeFilter & EPCGElementType::Other))
198   Вызывает GetNamedRerouteUsageActions(ActionMenuBuilder, ActionFilter)
199   Вызывает GetExtraElementActions(ActionMenuBuilder, ActionFilter)
```

<a id="sym-585362"></a>

## UPCGEditorGraphSchema::CreateConnectionDrawingPolicy

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 203 · function

```
FConnectionDrawingPolicy * UPCGEditorGraphSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

AST · строки 203–206

```
205 Возвращает new FPCGEditorConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements, InGraphObj)
```

<a id="sym-585363"></a>

## UPCGEditorGraphSchema::CanCreateConnection

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 208 · function

```
const FPinConnectionResponse UPCGEditorGraphSchema::CanCreateConnection(const UEdGraphPin * A,const UEdGraphPin * B) const
```

AST · строки 208–280

```
210 Вызывает check(A && B)
211 Объявляет — const UEdGraphNode* NodeA = A->GetOwningNode();
212 Объявляет — const UEdGraphNode* NodeB = B->GetOwningNode();
214 Если (NodeA == NodeB)
216   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionSameNode", "Both pins are on same node"))
219 Если (A->Direction == B->Direction)
221   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionSameDirection", "Both pins are the same direction"))
224 Объявляет — const UPCGEditorGraphNodeBase* EditorNodeA = CastChecked<const UPCGEditorGraphNodeBase>(NodeA);
225 Объявляет — const UPCGEditorGraphNodeBase* EditorNodeB = CastChecked<const UPCGEditorGraphNodeBase>(NodeB);
226 Объявляет — const UPCGEditorGraphNodeBase* EditorNodeWithInput = nullptr;
229 Объявляет — const UPCGPin* InputPin = nullptr;
230 Объявляет — const UPCGPin* OutputPin = nullptr;
232 Если (A->Direction == EGPD_Output)
234   Записывает в OutputPin значение EditorNodeA->GetPCGNode()->GetOutputPin(A->PinName)
235   Записывает в InputPin значение EditorNodeB->GetPCGNode()->GetInputPin(B->PinName)
236   Записывает в EditorNodeWithInput значение EditorNodeB
238 Иначе
240   Записывает в OutputPin значение EditorNodeB->GetPCGNode()->GetOutputPin(B->PinName)
241   Записывает в InputPin значение EditorNodeA->GetPCGNode()->GetInputPin(A->PinName)
242   Записывает в EditorNodeWithInput значение EditorNodeA
245 Если (!InputPin || !OutputPin)
247   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionFailed", "Unable to verify pins"))
250 Объявляет — FText CustomCompatiblityMessage{};
251 Объявляет — const EPCGDataTypeCompatibilityResult Compatibility = InputPin->GetCompatibilityWithOtherPin(OutputPin, &CustomCompatiblityMessage);
253 Выбор ветви — switch (Compatibility)
255   Ветка EPCGDataTypeCompatibilityResult::RequireFilter
256     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE_WITH_CONVERSION_NODE, CustomCompatiblityMessage.IsEmpty() ? LOCTEXT("ConnectionUsingFilter", "Filter data to match type") : CustomCompatiblityMessage)
257   Ветка EPCGDataTypeCompatibilityResult::RequireConversion
258     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE_WITH_CONVERSION_NODE, CustomCompatiblityMessage.IsEmpty() ? LOCTEXT("ConnectionConversion", "Convert data to match type") : CustomCompatiblityMessage)
259   Ветка EPCGDataTypeCompatibilityResult::TypeCompatibleSubtypeNotCompatible
260   Ветка EPCGDataTypeCompatibilityResult::NotCompatible
261   Ветка EPCGDataTypeCompatibilityResult::UnknownType
262     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, CustomCompatiblityMessage.IsEmpty() ? LOCTEXT("ConnectionTypesIncompatible", "Pins are incompatible") : CustomCompatiblityMessage)
263   Ветка EPCGDataTypeCompatibilityResult::Compatible
264   Ветка default
265     Выходит из ближайшего цикла или switch — break;
268 Если (!InputPin->AllowsMultipleConnections() && InputPin->EdgeCount() > 0)
270   Возвращает FPinConnectionResponse((A->Direction == EGPD_Output) ? CONNECT_RESPONSE_BREAK_OTHERS_B : CONNECT_RESPONSE_BREAK_OTHERS_A, LOCTEXT("ConnectionBreakExisting", "Break existing connection?"))
273 Объявляет — FText Reason;
274 Если (!EditorNodeWithInput->IsCompatible(InputPin, OutputPin, Reason))
276   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, Reason)
279 Возвращает FPinConnectionResponse()
```

<a id="sym-585364"></a>

## UPCGEditorGraphSchema::TryCreateConnection

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 282 · function

```
bool UPCGEditorGraphSchema::TryCreateConnection(UEdGraphPin * InA,UEdGraphPin * InB) const
```

Возвращает результат TryCreateConnectionInternal с аргументами InA, InB, /*bAddConversionNodeIfNeeded=*/true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает TryCreateConnectionInternal(InA, InB, /*bAddConversionNodeIfNeeded=*/true)
```

<a id="sym-585365"></a>

## UPCGEditorGraphSchema::TryCreateConnectionInternal

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 287 · function

```
bool UPCGEditorGraphSchema::TryCreateConnectionInternal(UEdGraphPin * InA,UEdGraphPin * InB,bool bAddConversionNodeIfNeeded) const
```

AST · строки 287–416

```
289 Вызывает check(InA && InB)
290 Если (InA->Direction == InB->Direction)
293   Возвращает false
296 Объявляет — UEdGraphPin* A = (InA->Direction == EGPD_Output) ? InA : InB;
297 Объявляет — UEdGraphPin* B = (InA->Direction == EGPD_Input) ? InA : InB;
298 Вызывает check(A->Direction == EGPD_Output && B->Direction == EGPD_Input)
300 Объявляет — UEdGraphNode* NodeA = A->GetOwningNodeUnchecked();
301 Объявляет — UEdGraphNode* NodeB = B->GetOwningNodeUnchecked();
302 Если (!ensure(NodeA && NodeB))
305   Возвращает false
308 Объявляет — UPCGEditorGraphNodeBase* PCGEdGraphNodeA = CastChecked<UPCGEditorGraphNodeBase>(NodeA);
309 Объявляет — UPCGEditorGraphNodeBase* PCGEdGraphNodeB = CastChecked<UPCGEditorGraphNodeBase>(NodeB);
311 Объявляет — UPCGNode* PCGNodeA = PCGEdGraphNodeA->GetPCGNode();
312 Объявляет — UPCGNode* PCGNodeB = PCGEdGraphNodeB->GetPCGNode();
313 Вызывает check(PCGNodeA && PCGNodeB)
315 Объявляет — UPCGPin* PCGPinA = PCGNodeA->GetOutputPin(A->PinName);
316 Объявляет — UPCGPin* PCGPinB = PCGNodeB->GetInputPin(B->PinName);
317 Вызывает check(PCGPinA && PCGPinB)
319 Объявляет — const EPCGDataTypeCompatibilityResult Compatibility = PCGPinA->GetCompatibilityWithOtherPin(PCGPinB);
321 Если (!PCGDataTypeCompatibilityResult::IsValid(Compatibility))
323   Возвращает false
326 Объявляет — UPCGGraph* PCGGraph = PCGNodeA->GetGraph();
327 Если (!ensure(PCGGraph))
329   Возвращает false
333 Вызывает PCGGraph->PrimeGraphCompilationCache()
335 Объявляет — bool bShouldReconstruct = false;
337 Если (Compatibility == EPCGDataTypeCompatibilityResult::RequireFilter && bAddConversionNodeIfNeeded)
339   Объявляет — UPCGNode* ConversionPCGNode = FPCGSubgraphHelpers::SpawnNodeAndConnect(PCGGraph, PCGPinA, PCGPinB, UPCGFilterByTypeSettings::StaticClass(), [PCGPinB](UPCGSettings* NodeSettings) { UPCGFilterByTypeSettings* Settings = CastChecked<UPCGFilterByTypeSettings>(NodeSettings); Settings->TargetType = PCGPinB->Properties.AllowedTypes; return true; });
346   Если (ConversionPCGNode)
348     Записывает в bShouldReconstruct значение true
351 Иначе
351   Если (Compatibility == EPCGDataTypeCompatibilityResult::RequireConversion && bAddConversionNodeIfNeeded)
353     Объявляет — const FPCGDataTypeRegistry& Registry = FPCGModule::GetConstDataTypeRegistry();
355     Объявляет — const FPCGDataTypeIdentifier PinATypes = PCGPinA->GetCurrentTypesID();
356     Объявляет — const FPCGDataTypeIdentifier PinBTypes = PCGPinB->GetCurrentTypesID();
358     Объявляет — auto AddConversionNodes = [&Registry, PCGPinA, PCGPinB, &PinATypes, &PinBTypes, PCGGraph, &bShouldReconstruct](const FPCGDataTypeBaseId& Id, bool bIsInput) -> bool { const FPCGDataTypeInfo* TypeInfo = Registry.GetTypeInfo(Id); if (bIsInput && TypeInfo && TypeInfo->AddConversionNodesTo(PinATypes, PinBTypes, PCGGraph, PCGPinA, PCGPinB).IsSet()) { bShouldReconstruct = true; return true; } else if (!bIsInput && TypeInfo && TypeInfo->AddConversionNodesFrom(PinATypes, PinBTypes, PCGGraph, PCGPinA, PCGPinB).IsSet()) { bShouldReconstruct = true; return true; } return false; };
377     Перебор — for (const FPCGDataTypeBaseId& Id : PinATypes.GetIds())
379       Если (AddConversionNodes(Id, /*bIsInput=*/ true))
381         Выходит из ближайшего цикла или switch — break;
385     Если (!bShouldReconstruct)
387       Перебор — for (const FPCGDataTypeBaseId& Id : PinBTypes.GetIds())
389         Если (AddConversionNodes(Id, /*bIsInput=*/ false))
391           Выходит из ближайшего цикла или switch — break;
396   Иначе
398     Объявляет — const bool bModified = Super::TryCreateConnection(InA, InB);
399     Если (bModified)
401       Вызывает PCGGraph->AddLabeledEdge(PCGNodeA, A->PinName, PCGNodeB, B->PinName)
404     Возвращает bModified
407 Если (bShouldReconstruct)
409   Если (UPCGEditorGraph* Graph = Cast<UPCGEditorGraph>(NodeA->GetGraph()); ensure(Graph))
411     Вызывает Graph->ReconstructGraph()
415 Возвращает bShouldReconstruct
```

<a id="sym-585366"></a>

## UPCGEditorGraphSchema::TryCreateConnectionInternal::__anon7c2150ee0502

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 340 · function

```
UPCGEditorGraphSchema::TryCreateConnectionInternal::__anon7c2150ee0502(UPCGSettings* NodeSettings)
```

Лямбда AST · строки 340–344

```
339 Захват лямбды — [PCGPinB]
341 Объявляет — UPCGFilterByTypeSettings* Settings = CastChecked<UPCGFilterByTypeSettings>(NodeSettings);
342 Записывает в Settings->TargetType значение PCGPinB->Properties.AllowedTypes
343 Возвращает true
```

<a id="sym-585367"></a>

## UPCGEditorGraphSchema::TryCreateConnectionInternal::__anon7c2150ee0602

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 359 · function

```
bool UPCGEditorGraphSchema::TryCreateConnectionInternal::__anon7c2150ee0602(const FPCGDataTypeBaseId& Id, bool bIsInput)
```

Лямбда AST · строки 359–374

```
358 Захват лямбды — [&Registry, PCGPinA, PCGPinB, &PinATypes, &PinBTypes, PCGGraph, &bShouldReconstruct]
360 Объявляет — const FPCGDataTypeInfo* TypeInfo = Registry.GetTypeInfo(Id);
362 Если (bIsInput && TypeInfo && TypeInfo->AddConversionNodesTo(PinATypes, PinBTypes, PCGGraph, PCGPinA, PCGPinB).IsSet())
364   Записывает в bShouldReconstruct значение true
365   Возвращает true
367 Иначе
367   Если (!bIsInput && TypeInfo && TypeInfo->AddConversionNodesFrom(PinATypes, PinBTypes, PCGGraph, PCGPinA, PCGPinB).IsSet())
369     Записывает в bShouldReconstruct значение true
370     Возвращает true
373 Возвращает false
```

<a id="sym-585368"></a>

## UPCGEditorGraphSchema::BreakPinLinks

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 418 · function

```
void UPCGEditorGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotification) const
```

AST · строки 418–445

```
420 Объявляет — const FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorBreakPinLinks", "Break Pin Links"), nullptr);
422 Вызывает Super::BreakPinLinks(TargetPin, bSendsNodeNotification)
424 Объявляет — UEdGraphNode* GraphNode = TargetPin.GetOwningNode();
426 Объявляет — UPCGEditorGraphNodeBase* PCGGraphNode = CastChecked<UPCGEditorGraphNodeBase>(GraphNode);
428 Объявляет — UPCGNode* PCGNode = PCGGraphNode->GetPCGNode();
429 Вызывает check(PCGNode)
431 Объявляет — UPCGGraph* PCGGraph = PCGNode->GetGraph();
432 Если (!ensure(PCGGraph))
434   Завершает вызов без значения
437 Если (TargetPin.Direction == EEdGraphPinDirection::EGPD_Input)
439   Вызывает PCGGraph->RemoveInboundEdges(PCGNode, TargetPin.PinName)
441 Иначе
441   Если (TargetPin.Direction == EEdGraphPinDirection::EGPD_Output)
443     Вызывает PCGGraph->RemoveOutboundEdges(PCGNode, TargetPin.PinName)
```

<a id="sym-585369"></a>

## UPCGEditorGraphSchema::BreakSinglePinLink

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 447 · function

```
void UPCGEditorGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

AST · строки 447–470

```
449 Объявляет — const FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorBreakSinglePinLink", "Break Single Pin Link"), nullptr);
451 Вызывает Super::BreakSinglePinLink(SourcePin, TargetPin)
453 Объявляет — UEdGraphNode* SourceGraphNode = SourcePin->GetOwningNode();
454 Объявляет — UEdGraphNode* TargetGraphNode = TargetPin->GetOwningNode();
456 Объявляет — UPCGEditorGraphNodeBase* SourcePCGGraphNode = CastChecked<UPCGEditorGraphNodeBase>(SourceGraphNode);
457 Объявляет — UPCGEditorGraphNodeBase* TargetPCGGraphNode = CastChecked<UPCGEditorGraphNodeBase>(TargetGraphNode);
459 Объявляет — UPCGNode* SourcePCGNode = SourcePCGGraphNode->GetPCGNode();
460 Объявляет — UPCGNode* TargetPCGNode = TargetPCGGraphNode->GetPCGNode();
461 Вызывает check(SourcePCGNode && TargetPCGNode)
463 Объявляет — UPCGGraph* PCGGraph = SourcePCGNode->GetGraph();
464 Если (!ensure(PCGGraph))
466   Завершает вызов без значения
469 Вызывает PCGGraph->RemoveEdge(SourcePCGNode, SourcePin->PinName, TargetPCGNode, TargetPin->PinName)
```

<a id="sym-585370"></a>

## UPCGEditorGraphSchema::GetNativeElementActions

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 472 · function

```
void UPCGEditorGraphSchema::GetNativeElementActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FPCGActionsFilter & ActionFilter) const
```

AST · строки 472–609

```
478 Объявляет — const UPackage* PVPackage = FindPackage(nullptr, TEXT("/Script/ProceduralVegetation"));
479 Объявляет — const UPackage* PVEPackage = FindPackage(nullptr, TEXT("/Script/ProceduralVegetationEditor"));
480 Объявляет — const bool bIsPVEditor = GetClass() && GetClass()->GetOuterUPackage() == PVEPackage;
483 Объявляет — auto ExtraPVEFilter = [PVPackage, bIsPVEditor](TSubclassOf<UPCGSettings> InSettingsClass) { return !bIsPVEditor && PVPackage && InSettingsClass && InSettingsClass->GetOuterUPackage() == PVPackage; };
488 Объявляет — TArray<UClass*> SettingsClasses;
489 Цикл — for (TObjectIterator<UClass> It; It; ++It)
491   Объявляет — TSubclassOf<UPCGSettings> Class(*It);
497   Если (ExtraPVEFilter(Class))
499     Переходит к следующей итерации — continue;
502   Если (*Class && !Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_Hidden) && (!ActionFilter.Customization.FiltersSettings() || !ActionFilter.Customization.FilterSettings(Class)))
506     Вызывает SettingsClasses.Add(Class)
510 Объявляет — const UEdGraphPin* Pin = ActionMenuBuilder.FromPin;
511 Объявляет — const UPCGPin* PCGPin = nullptr;
512 Объявляет — PCGActionsHelpers::ECompatibilityMask CompatibilityMask = PCGActionsHelpers::GetPinAndCompatibilityMask(Pin, ActionFilter.Graph, PCGPin);
514 Перебор — for (UClass* SettingsClass : SettingsClasses)
516   Если (const UPCGSettings* PCGSettings = SettingsClass->GetDefaultObject<UPCGSettings>())
518     Если (PCGSettings->bExposeToLibrary)
520       Объявляет — const FText MenuDesc = PCGSettings->GetDefaultNodeTitle();
521       Объявляет — const FText Category = StaticEnum<EPCGSettingsType>()->GetDisplayNameTextByValue(static_cast<__underlying_type(EPCGSettingsType)>(PCGSettings->GetType()));
522       Объявляет — const FText Description = PCGSettings->GetNodeTooltipText();
524       Если (!ActionFilter.Accepts(Category))
526         Переходит к следующей итерации — continue;
529       Объявляет — TArray<FPCGPreConfiguredSettingsInfo> AllPreconfiguredInfo = PCGSettings->GetPreconfiguredInfo();
531       Объявляет — const FText Keywords = FText::FromString(SettingsClass->GetMetaData(TEXT("Keywords")));
533       Если (PCGActionsHelpers::IsCompatibleSettings(PCGSettings, PCGPin, CompatibilityMask) && (AllPreconfiguredInfo.IsEmpty() || !PCGSettings->OnlyExposePreconfiguredSettings()))
536         Объявляет — TSharedPtr<FPCGEditorGraphSchemaAction_NewNativeElement> NewAction(new FPCGEditorGraphSchemaAction_NewNativeElement(Category, MenuDesc, Description, 0, Keywords));
537         Записывает в NewAction->SettingsClass значение SettingsClass
538         Вызывает ActionMenuBuilder.AddAction(NewAction)
541         Перебор — for (const FText& Alias : PCGSettings->GetNodeTitleAliases())
543           Объявляет — TSharedPtr<FPCGEditorGraphSchemaAction_NewNativeElement> NewAliasAction(new FPCGEditorGraphSchemaAction_NewNativeElement(Category, Alias, Description, 0, Keywords));
544           Записывает в NewAliasAction->SettingsClass значение SettingsClass
545           Вызывает ActionMenuBuilder.AddAction(NewAliasAction)
549       Если (AllPreconfiguredInfo.IsEmpty())
551         Переходит к следующей итерации — continue;
555       Объявляет — const FText NewCategory = PCGSettings->GroupPreconfiguredSettings() ? FText::Format(LOCTEXT("PreconfiguredSettingsCategory", "{0}|{1}"), Category, MenuDesc) : Category;
557       Если (!ActionFilter.Accepts(NewCategory))
559         Переходит к следующей итерации — continue;
563       Объявляет — UPCGSettings* TemporarySettings = NewObject<UPCGSettings>(GetTransientPackage(), SettingsClass, NAME_None);
565       Перебор — for (FPCGPreConfiguredSettingsInfo PreconfiguredInfo : AllPreconfiguredInfo)
567         Вызывает TemporarySettings->ApplyPreconfiguredSettings(PreconfiguredInfo)
568         Если (!PCGActionsHelpers::IsCompatibleSettings(TemporarySettings, PCGPin, CompatibilityMask))
570           Переходит к следующей итерации — continue;
573         Объявляет — TSharedPtr<FPCGEditorGraphSchemaAction_NewNativeElement> NewPreconfiguredAction(new FPCGEditorGraphSchemaAction_NewNativeElement(NewCategory, PreconfiguredInfo.Label, PreconfiguredInfo.Tooltip.IsEmpty() ? Description : PreconfiguredInfo.Tooltip,0, PreconfiguredInfo.SearchHints));
574         Записывает в NewPreconfiguredAction->SettingsClass значение SettingsClass
575         Записывает в NewPreconfiguredAction->PreconfiguredInfo значение std::move(PreconfiguredInfo)
576         Вызывает ActionMenuBuilder.AddAction(NewPreconfiguredAction)
579       Вызывает TemporarySettings->MarkAsGarbage()
584 Объявляет — const FText UserParameterCategory = LOCTEXT("UserParametersCategoryName", "Graph Parameters");
588 Если ((!Pin || Pin->Direction == EGPD_Input) && PCGActionsHelpers::IsCompatibleType(PCGPin, EPCGDataType::Param, CompatibilityMask) && ActionFilter.Accepts(UserParameterCategory))
592   Объявляет — const UPCGEditorGraph* Graph = ActionFilter.Graph;
593   Объявляет — const UPCGGraph* PCGGraph = Graph ? const_cast<UPCGEditorGraph*>(Graph)->GetPCGGraph() : nullptr;
594   Объявляет — const FInstancedPropertyBag* UserParameters = PCGGraph ? PCGGraph->GetUserParametersStruct() : nullptr;
595   Если (const UPropertyBag* BagStruct = UserParameters ? UserParameters->GetPropertyBagStruct() : nullptr)
597     Перебор — for (const FPropertyBagPropertyDesc& PropertyDesc : BagStruct->GetPropertyDescs())
599       Объявляет — const FText MenuDesc = FText::Format(LOCTEXT("GetterNodeName", "Get {0}"), FText::FromName(PropertyDesc.Name));
600       Объявляет — const FText Description = FText::Format(LOCTEXT("NodeTooltip", "Get the value from '{0}' parameter, can be overridden by the graph instance."), FText::FromName(PropertyDesc.Name));
602       Объявляет — TSharedPtr<FPCGEditorGraphSchemaAction_NewGetParameterElement> NewAction(new FPCGEditorGraphSchemaAction_NewGetParameterElement(UserParameterCategory, MenuDesc, Description, 0));
603       Записывает в NewAction->SettingsClass значение UPCGUserParameterGetSettings::StaticClass()
604       Записывает в NewAction->PropertyDesc значение PropertyDesc
605       Вызывает ActionMenuBuilder.AddAction(NewAction)
```

<a id="sym-585371"></a>

## UPCGEditorGraphSchema::GetNativeElementActions::__anon7c2150ee0702

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 484 · function

```
UPCGEditorGraphSchema::GetNativeElementActions::__anon7c2150ee0702(TSubclassOf<UPCGSettings> InSettingsClass)
```

Лямбда AST · строки 484–486

```
483 Захват лямбды — [PVPackage, bIsPVEditor]
485 Возвращает !bIsPVEditor && PVPackage && InSettingsClass && InSettingsClass->GetOuterUPackage() == PVPackage
```

<a id="sym-585372"></a>

## UPCGEditorGraphSchema::GetBlueprintElementActions

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 611 · function

```
void UPCGEditorGraphSchema::GetBlueprintElementActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FPCGActionsFilter & ActionFilter) const
```

AST · строки 611–684

```
613 Объявляет — const UEdGraphPin* Pin = ActionMenuBuilder.FromPin;
614 Объявляет — const UPCGPin* PCGPin = nullptr;
615 Объявляет — PCGActionsHelpers::ECompatibilityMask CompatibilityMask = PCGActionsHelpers::GetPinAndCompatibilityMask(Pin, ActionFilter.Graph, PCGPin);
617 Вызывает PCGEditorUtils::ForEachPCGBlueprintAssetData([&ActionMenuBuilder, &ActionFilter, PCGPin, CompatibilityMask](const FAssetData& AssetData) { const bool bExposeToLibrary = AssetData.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(UPCGBlueprintBaseElement, bExposeToLibrary)); if (bExposeToLibrary) { FPCGAssetHelpers::FBlueprintAssetOutput AssetOutput; if (!FPCGAssetHelpers::GetBlueprintAssetRegistryData(AssetData, AssetOutput)) { return true; } const FText& Category = AssetOutput.Category; const FText& Description = AssetOutput.Description; if (!ActionFilter.Accepts(Category)) { return true; } // @todo_pcg: Consider preconfigured info for pins? if (AssetOutput.CachedPins.bHasCachedPins && PCGPin) { const TArray<FPCGPinProperties>& BlueprintPins = PCGPin->IsOutputPin() ? AssetOutput.CachedPins.InputPins : AssetOutput.CachedPins.OutputPins; if (!PCGActionsHelpers::HasCompatiblePins(PCGPin, BlueprintPins, CompatibilityMask)) { return true; } } // Only load the class if we have enabled preconfigured settings. TArray<FPCGPreConfiguredSettingsInfo> AllPreconfiguredInfo; if(AssetOutput.bEnabledPreconfiguredSettings) { TSubclassOf<UPCGBlueprintBaseElement> BlueprintClass = AssetOutput.GeneratedClass.TryLoadClass<UPCGBlueprintBaseElement>(); const UPCGBlueprintBaseElement* BlueprintElement = BlueprintClass ? Cast<UPCGBlueprintBaseElement>(BlueprintClass->GetDefaultObject()) : nullptr; AllPreconfiguredInfo = BlueprintElement ? BlueprintElement->PreconfiguredInfo : TArray<FPCGPreConfiguredSettingsInfo>{}; } const FText MenuDesc = FText::FromString(FName::NameToDisplayString(AssetData.AssetName.ToString(), false)); if (AllPreconfiguredInfo.IsEmpty() || !AssetOutput.bOnlyExposePreconfiguredSettings) { TSharedPtr<FPCGEditorGraphSchemaAction_NewBlueprintElement> NewBlueprintAction(new FPCGEditorGraphSchemaAction_NewBlueprintElement(Category, MenuDesc, Description, 0)); NewBlueprintAction->BlueprintClassPath = AssetOutput.GeneratedClass; ActionMenuBuilder.AddAction(NewBlueprintAction); } // Also add preconfigured settings const FText NewCategory = FText::Format(LOCTEXT("PreconfiguredSettingsCategory", "{0}|{1}"), Category, MenuDesc); if (!ActionFilter.Accepts(NewCategory)) { return true; } for (FPCGPreConfiguredSettingsInfo PreconfiguredInfo : AllPreconfiguredInfo) { TSharedPtr<FPCGEditorGraphSchemaAction_NewBlueprintElement> NewPreconfiguredAction(new FPCGEditorGraphSchemaAction_NewBlueprintElement(NewCategory, PreconfiguredInfo.Label, PreconfiguredInfo.Tooltip.IsEmpty() ? Description : PreconfiguredInfo.Tooltip, 0)); NewPreconfiguredAction->BlueprintClassPath = AssetOutput.GeneratedClass; NewPreconfiguredAction->PreconfiguredInfo = std::move(PreconfiguredInfo); ActionMenuBuilder.AddAction(NewPreconfiguredAction); } } return true; })
```

<a id="sym-585373"></a>

## UPCGEditorGraphSchema::GetBlueprintElementActions::__anon7c2150ee0802

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 618 · function

```
UPCGEditorGraphSchema::GetBlueprintElementActions::__anon7c2150ee0802(const FAssetData& AssetData)
```

Лямбда AST · строки 618–683

```
617 Захват лямбды — [&ActionMenuBuilder, &ActionFilter, PCGPin, CompatibilityMask]
619 Объявляет — const bool bExposeToLibrary = AssetData.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(UPCGBlueprintBaseElement, bExposeToLibrary));
620 Если (bExposeToLibrary)
622   Объявляет — FPCGAssetHelpers::FBlueprintAssetOutput AssetOutput;
623   Если (!FPCGAssetHelpers::GetBlueprintAssetRegistryData(AssetData, AssetOutput))
625     Возвращает true
628   Объявляет — const FText& Category = AssetOutput.Category;
629   Объявляет — const FText& Description = AssetOutput.Description;
631   Если (!ActionFilter.Accepts(Category))
633     Возвращает true
637   Если (AssetOutput.CachedPins.bHasCachedPins && PCGPin)
639     Объявляет — const TArray<FPCGPinProperties>& BlueprintPins = PCGPin->IsOutputPin() ? AssetOutput.CachedPins.InputPins : AssetOutput.CachedPins.OutputPins;
640     Если (!PCGActionsHelpers::HasCompatiblePins(PCGPin, BlueprintPins, CompatibilityMask))
642       Возвращает true
647   Объявляет — TArray<FPCGPreConfiguredSettingsInfo> AllPreconfiguredInfo;
648   Если (AssetOutput.bEnabledPreconfiguredSettings)
650     Объявляет — TSubclassOf<UPCGBlueprintBaseElement> BlueprintClass = AssetOutput.GeneratedClass.TryLoadClass<UPCGBlueprintBaseElement>();
651     Объявляет — const UPCGBlueprintBaseElement* BlueprintElement = BlueprintClass ? Cast<UPCGBlueprintBaseElement>(BlueprintClass->GetDefaultObject()) : nullptr;
653     Записывает в AllPreconfiguredInfo значение BlueprintElement ? BlueprintElement->PreconfiguredInfo : TArray<FPCGPreConfiguredSettingsInfo>{}
656   Объявляет — const FText MenuDesc = FText::FromString(FName::NameToDisplayString(AssetData.AssetName.ToString(), false));
658   Если (AllPreconfiguredInfo.IsEmpty() || !AssetOutput.bOnlyExposePreconfiguredSettings)
660     Объявляет — TSharedPtr<FPCGEditorGraphSchemaAction_NewBlueprintElement> NewBlueprintAction(new FPCGEditorGraphSchemaAction_NewBlueprintElement(Category, MenuDesc, Description, 0));
661     Записывает в NewBlueprintAction->BlueprintClassPath значение AssetOutput.GeneratedClass
662     Вызывает ActionMenuBuilder.AddAction(NewBlueprintAction)
666   Объявляет — const FText NewCategory = FText::Format(LOCTEXT("PreconfiguredSettingsCategory", "{0}|{1}"), Category, MenuDesc);
668   Если (!ActionFilter.Accepts(NewCategory))
670     Возвращает true
673   Перебор — for (FPCGPreConfiguredSettingsInfo PreconfiguredInfo : AllPreconfiguredInfo)
675     Объявляет — TSharedPtr<FPCGEditorGraphSchemaAction_NewBlueprintElement> NewPreconfiguredAction(new FPCGEditorGraphSchemaAction_NewBlueprintElement(NewCategory, PreconfiguredInfo.Label, PreconfiguredInfo.Tooltip.IsEmpty() ? Description : PreconfiguredInfo.Tooltip, 0));
676     Записывает в NewPreconfiguredAction->BlueprintClassPath значение AssetOutput.GeneratedClass
677     Записывает в NewPreconfiguredAction->PreconfiguredInfo значение std::move(PreconfiguredInfo)
678     Вызывает ActionMenuBuilder.AddAction(NewPreconfiguredAction)
682 Возвращает true
```

<a id="sym-585374"></a>

## UPCGEditorGraphSchema::GetSettingsElementActions

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 686 · function

```
void UPCGEditorGraphSchema::GetSettingsElementActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FPCGActionsFilter & ActionFilter,bool bIsContextual) const
```

AST · строки 686–746

```
688 Объявляет — const FText UncategorizedAssetsCategory = LOCTEXT("AssetMenuDescriptionUncategorized", "Uncategorized Assets");
689 Объявляет — const UEdGraphPin* Pin = ActionMenuBuilder.FromPin;
690 Объявляет — const UPCGPin* PCGPin = nullptr;
691 Объявляет — PCGActionsHelpers::ECompatibilityMask CompatibilityMask = PCGActionsHelpers::GetPinAndCompatibilityMask(Pin, ActionFilter.Graph, PCGPin);
694 Вызывает PCGEditorUtils::ForEachPCGSettingsAssetData([&ActionMenuBuilder, &ActionFilter, bIsContextual, &UncategorizedAssetsCategory, PCGPin, CompatibilityMask](const FAssetData& AssetData) { const bool bExposeToLibrary = AssetData.GetTagValueRef<bool>(TEXT("bExposeToLibrary")); if (bExposeToLibrary) { FPCGAssetHelpers::FSettingsAssetOutput AssetOutput; if (!FPCGAssetHelpers::GetSettingsAssetRegistryData(AssetData, AssetOutput)) { return true; } const FText& Category = AssetOutput.Category.IsEmptyOrWhitespace() ? UncategorizedAssetsCategory : AssetOutput.Category; if (!ActionFilter.Accepts(Category)) { return true; } if (AssetOutput.CachedPins.bHasCachedPins && PCGPin) { const TArray<FPCGPinProperties>& SettingsPins = PCGPin->IsOutputPin() ? AssetOutput.CachedPins.InputPins : AssetOutput.CachedPins.OutputPins; if (!PCGActionsHelpers::HasCompatiblePins(PCGPin, SettingsPins, CompatibilityMask)) { return true; } } const FText Description = FText::Format(INVTEXT("{0}\n{1}"), FText::FromString(AssetData.GetObjectPathString()), AssetOutput.Description); const FText MenuDesc = FText::FromString(FName::NameToDisplayString(AssetData.AssetName.ToString(), false)); if (!bIsContextual) { TSharedPtr<FPCGEditorGraphSchemaAction_NewSettingsElement> NewSettingsAction(new FPCGEditorGraphSchemaAction_NewSettingsElement(Category, MenuDesc, Description, 0)); NewSettingsAction->SettingsObjectPath = AssetData.GetSoftObjectPath(); ActionMenuBuilder.AddAction(NewSettingsAction); } else { TSharedPtr<FPCGEditorGraphSchemaAction_NewSettingsElement> NewSettingsActionCopy(new FPCGEditorGraphSchemaAction_NewSettingsElement(Category, MenuDesc, Description, 0)); NewSettingsActionCopy->SettingsObjectPath = AssetData.GetSoftObjectPath(); NewSettingsActionCopy->Behavior = EPCGEditorNewSettingsBehavior::ForceCopy; ActionMenuBuilder.AddAction(NewSettingsActionCopy); TSharedPtr<FPCGEditorGraphSchemaAction_NewSettingsElement> NewSettingsActionInstance(new FPCGEditorGraphSchemaAction_NewSettingsElement(Category, MenuDesc, Description, 0)); NewSettingsActionInstance->SettingsObjectPath = AssetData.GetSoftObjectPath(); NewSettingsActionInstance->Behavior = EPCGEditorNewSettingsBehavior::ForceInstance; ActionMenuBuilder.AddAction(NewSettingsActionInstance); } } return true; })
```

<a id="sym-585375"></a>

## UPCGEditorGraphSchema::GetSettingsElementActions::__anon7c2150ee0902

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 695 · function

```
UPCGEditorGraphSchema::GetSettingsElementActions::__anon7c2150ee0902(const FAssetData& AssetData)
```

Лямбда AST · строки 695–745

```
694 Захват лямбды — [&ActionMenuBuilder, &ActionFilter, bIsContextual, &UncategorizedAssetsCategory, PCGPin, CompatibilityMask]
696 Объявляет — const bool bExposeToLibrary = AssetData.GetTagValueRef<bool>(TEXT("bExposeToLibrary"));
697 Если (bExposeToLibrary)
699   Объявляет — FPCGAssetHelpers::FSettingsAssetOutput AssetOutput;
700   Если (!FPCGAssetHelpers::GetSettingsAssetRegistryData(AssetData, AssetOutput))
702     Возвращает true
705   Объявляет — const FText& Category = AssetOutput.Category.IsEmptyOrWhitespace() ? UncategorizedAssetsCategory : AssetOutput.Category;
707   Если (!ActionFilter.Accepts(Category))
709     Возвращает true
712   Если (AssetOutput.CachedPins.bHasCachedPins && PCGPin)
714     Объявляет — const TArray<FPCGPinProperties>& SettingsPins = PCGPin->IsOutputPin() ? AssetOutput.CachedPins.InputPins : AssetOutput.CachedPins.OutputPins;
715     Если (!PCGActionsHelpers::HasCompatiblePins(PCGPin, SettingsPins, CompatibilityMask))
717       Возвращает true
721   Объявляет — const FText Description = FText::Format(INVTEXT("{0}\n{1}"), FText::FromString(AssetData.GetObjectPathString()), AssetOutput.Description);
722   Объявляет — const FText MenuDesc = FText::FromString(FName::NameToDisplayString(AssetData.AssetName.ToString(), false));
724   Если (!bIsContextual)
726     Объявляет — TSharedPtr<FPCGEditorGraphSchemaAction_NewSettingsElement> NewSettingsAction(new FPCGEditorGraphSchemaAction_NewSettingsElement(Category, MenuDesc, Description, 0));
727     Записывает в NewSettingsAction->SettingsObjectPath значение AssetData.GetSoftObjectPath()
728     Вызывает ActionMenuBuilder.AddAction(NewSettingsAction)
730   Иначе
732     Объявляет — TSharedPtr<FPCGEditorGraphSchemaAction_NewSettingsElement> NewSettingsActionCopy(new FPCGEditorGraphSchemaAction_NewSettingsElement(Category, MenuDesc, Description, 0));
733     Записывает в NewSettingsActionCopy->SettingsObjectPath значение AssetData.GetSoftObjectPath()
734     Записывает в NewSettingsActionCopy->Behavior значение EPCGEditorNewSettingsBehavior::ForceCopy
735     Вызывает ActionMenuBuilder.AddAction(NewSettingsActionCopy)
737     Объявляет — TSharedPtr<FPCGEditorGraphSchemaAction_NewSettingsElement> NewSettingsActionInstance(new FPCGEditorGraphSchemaAction_NewSettingsElement(Category, MenuDesc, Description, 0));
738     Записывает в NewSettingsActionInstance->SettingsObjectPath значение AssetData.GetSoftObjectPath()
739     Записывает в NewSettingsActionInstance->Behavior значение EPCGEditorNewSettingsBehavior::ForceInstance
740     Вызывает ActionMenuBuilder.AddAction(NewSettingsActionInstance)
744 Возвращает true
```

<a id="sym-585376"></a>

## UPCGEditorGraphSchema::GetSubgraphElementActions

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 748 · function

```
void UPCGEditorGraphSchema::GetSubgraphElementActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FPCGActionsFilter & ActionFilter) const
```

AST · строки 748–808

```
750 Объявляет — const UEdGraphPin* Pin = ActionMenuBuilder.FromPin;
751 Объявляет — const UPCGPin* PCGPin = nullptr;
752 Объявляет — PCGActionsHelpers::ECompatibilityMask CompatibilityMask = PCGActionsHelpers::GetPinAndCompatibilityMask(Pin, ActionFilter.Graph, PCGPin);
754 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
756 Вызывает PCGEditorUtils::ForEachPCGGraphAssetData([&ActionMenuBuilder, &ActionFilter, &AssetRegistryModule, PCGPin, CompatibilityMask](const FAssetData& AssetData) -> bool { const bool bExposeToLibrary = AssetData.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(UPCGGraphInterface, bExposeToLibrary)); if (bExposeToLibrary) { FPCGAssetHelpers::FGraphAssetOutput AssetOutput; if (!FPCGAssetHelpers::GetGraphAssetRegistryData(AssetData, AssetOutput)) { return true; } if (!ActionFilter.Accepts(AssetOutput.Category)) { return true; } if (AssetOutput.CachedPins.bHasCachedPins && PCGPin) { const TArray<FPCGPinProperties>& SubgraphPins = PCGPin->IsOutputPin() ? AssetOutput.CachedPins.InputPins : AssetOutput.CachedPins.OutputPins; if (!PCGActionsHelpers::HasCompatiblePins(PCGPin, SubgraphPins, CompatibilityMask)) { return true; } } // As stated above, we either have an override and we take it, or we use the asset name, to differentiate all possible instances of the same graph. const FText MenuDesc = AssetData.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(UPCGGraphInterface, bOverrideTitle)) ? AssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UPCGGraphInterface, Title)) : FText::FromString(FName::NameToDisplayString(AssetData.AssetName.ToString(), false)); TSharedPtr<FPCGEditorGraphSchemaAction_NewSubgraphElement> NewSubgraphAction(new FPCGEditorGraphSchemaAction_NewSubgraphElement(AssetOutput.Category, MenuDesc, AssetOutput.Description, 0)); NewSubgraphAction->SubgraphObjectPath = AssetData.GetSoftObjectPath(); ActionMenuBuilder.AddAction(NewSubgraphAction); } return true; })
794 Если (ActionFilter.Graph && ActionFilter.Graph->GetPCGGraph())
796   Перебор — for (UPCGGraph* EmbeddedSubgraph : ActionFilter.Graph->GetPCGGraph()->GetEmbeddedSubgraphs())
798     Если (PCGPin && !PCGActionsHelpers::HasCompatiblePins(PCGPin, PCGPin->IsOutputPin() ? EmbeddedSubgraph->DefaultInputPinProperties() : EmbeddedSubgraph->DefaultOutputPinProperties(), CompatibilityMask))
800       Переходит к следующей итерации — continue;
803     Объявляет — TSharedPtr<FPCGEditorGraphSchemaAction_NewSubgraphElement> NewSubgraphAction(new FPCGEditorGraphSchemaAction_NewSubgraphElement(EmbeddedSubgraph->Category, EmbeddedSubgraph->Title, EmbeddedSubgraph->Description, 0));
804     Записывает в NewSubgraphAction->SubgraphObjectPath значение EmbeddedSubgraph
805     Вызывает ActionMenuBuilder.AddAction(NewSubgraphAction)
```

<a id="sym-585377"></a>

## UPCGEditorGraphSchema::GetSubgraphElementActions::__anon7c2150ee0a02

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 757 · function

```
bool UPCGEditorGraphSchema::GetSubgraphElementActions::__anon7c2150ee0a02(const FAssetData& AssetData)
```

Лямбда AST · строки 757–792

```
756 Захват лямбды — [&ActionMenuBuilder, &ActionFilter, &AssetRegistryModule, PCGPin, CompatibilityMask]
758 Объявляет — const bool bExposeToLibrary = AssetData.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(UPCGGraphInterface, bExposeToLibrary));
759 Если (bExposeToLibrary)
761   Объявляет — FPCGAssetHelpers::FGraphAssetOutput AssetOutput;
762   Если (!FPCGAssetHelpers::GetGraphAssetRegistryData(AssetData, AssetOutput))
764     Возвращает true
767   Если (!ActionFilter.Accepts(AssetOutput.Category))
769     Возвращает true
772   Если (AssetOutput.CachedPins.bHasCachedPins && PCGPin)
774     Объявляет — const TArray<FPCGPinProperties>& SubgraphPins = PCGPin->IsOutputPin() ? AssetOutput.CachedPins.InputPins : AssetOutput.CachedPins.OutputPins;
775     Если (!PCGActionsHelpers::HasCompatiblePins(PCGPin, SubgraphPins, CompatibilityMask))
777       Возвращает true
782   Объявляет — const FText MenuDesc = AssetData.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(UPCGGraphInterface, bOverrideTitle)) ? AssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UPCGGraphInterface, Title)) : FText::FromString(FName::NameToDisplayString(AssetData.AssetName.ToString(), false));
786   Объявляет — TSharedPtr<FPCGEditorGraphSchemaAction_NewSubgraphElement> NewSubgraphAction(new FPCGEditorGraphSchemaAction_NewSubgraphElement(AssetOutput.Category, MenuDesc, AssetOutput.Description, 0));
787   Записывает в NewSubgraphAction->SubgraphObjectPath значение AssetData.GetSoftObjectPath()
788   Вызывает ActionMenuBuilder.AddAction(NewSubgraphAction)
791 Возвращает true
```

<a id="sym-585378"></a>

## UPCGEditorGraphSchema::GetExtraElementActions

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 810 · function

```
void UPCGEditorGraphSchema::GetExtraElementActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FPCGActionsFilter & ActionFilter) const
```

AST · строки 810–837

```
812 Объявляет — const FText NoCategory;
815 Если (!ActionMenuBuilder.FromPin)
817   Объявляет — const FText CommentMenuDesc = LOCTEXT("PCGAddComment", "Add Comment...");
818   Объявляет — const FText CommentDescription = LOCTEXT("PCGAddCommentTooltip", "Create a resizable comment box.");
820   Объявляет — const TSharedPtr<FPCGEditorGraphSchemaAction_NewComment> NewCommentAction(new FPCGEditorGraphSchemaAction_NewComment(NoCategory, CommentMenuDesc, CommentDescription, 0));
821   Вызывает ActionMenuBuilder.AddAction(NewCommentAction)
825 Объявляет — const FText RerouteMenuDesc = LOCTEXT("PCGAddRerouteNode", "Add Reroute Node");
826 Объявляет — const FText RerouteDescription = LOCTEXT("PCGAddRerouteNodeTooltip", "Add a reroute node, aka knot.");
828 Объявляет — const TSharedPtr<FPCGEditorGraphSchemaAction_NewReroute> NewRerouteAction(new FPCGEditorGraphSchemaAction_NewReroute(NoCategory, RerouteMenuDesc, RerouteDescription, 0));
829 Вызывает ActionMenuBuilder.AddAction(NewRerouteAction)
832 Объявляет — const FText NamedRerouteMenuDesc = LOCTEXT("PCGAddNamedRerouteDeclarationNode", "Add Named Reroute Declaration Node...");
833 Объявляет — const FText NamedRerouteDescription = LOCTEXT("PCGAddNamedRerouteDeclarationNodeTooltip", "Creates a new Named Reroute Declaration from the input.");
835 Объявляет — const TSharedPtr<FPCGEditorGraphSchemaAction_NewNamedRerouteDeclaration> NewNamedRerouteDeclarationAction(new FPCGEditorGraphSchemaAction_NewNamedRerouteDeclaration(NoCategory, NamedRerouteMenuDesc, NamedRerouteDescription, 0));
836 Вызывает ActionMenuBuilder.AddAction(NewNamedRerouteDeclarationAction)
```

<a id="sym-585379"></a>

## UPCGEditorGraphSchema::GetNamedRerouteUsageActions

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 839 · function

```
void UPCGEditorGraphSchema::GetNamedRerouteUsageActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FPCGActionsFilter & ActionFilter) const
```

AST · строки 839–890

```
842 Если (ActionMenuBuilder.FromPin && ActionMenuBuilder.FromPin->Direction == EGPD_Output)
844   Завершает вызов без значения
847 Объявляет — const UEdGraph* CurrentGraph = ActionFilter.Graph;
848 Объявляет — const UPCGEditorGraph* Graph = Cast<UPCGEditorGraph>(CurrentGraph);
850 Если (!Graph)
852   Завершает вызов без значения
855 Объявляет — const UPCGGraph* PCGGraph = const_cast<UPCGEditorGraph*>(Graph)->GetPCGGraph();
857 Если (!PCGGraph)
859   Завершает вызов без значения
862 Объявляет — const UEdGraphPin* Pin = ActionMenuBuilder.FromPin;
863 Объявляет — const UPCGPin* PCGPin = nullptr;
864 Объявляет — PCGActionsHelpers::ECompatibilityMask CompatibilityMask = PCGActionsHelpers::GetPinAndCompatibilityMask(Pin, ActionFilter.Graph, PCGPin);
866 Перебор — for (const UPCGNode* Node : PCGGraph->GetNodes())
868   Если (const UPCGNamedRerouteDeclarationSettings* RerouteDeclaration = Cast<UPCGNamedRerouteDeclarationSettings>(Node->GetSettings()))
871     Если (Node->GetOutputPins().IsEmpty())
873       Переходит к следующей итерации — continue;
876     Объявляет — FPCGDataTypeIdentifier ResolvedType = RerouteDeclaration->GetCurrentPinTypesID(Node->GetOutputPins()[0]);
877     Если (!PCGActionsHelpers::IsCompatibleType(PCGPin, ResolvedType, CompatibilityMask))
879       Переходит к следующей итерации — continue;
882     Объявляет — static const FText Category = LOCTEXT("NamedRerouteCategory", "Named Reroutes");
883     Объявляет — const FText Name = FText::FromName(Node->NodeTitle);
884     Объявляет — const FText Tooltip = FText::Format(LOCTEXT("NamedRerouteTooltip", "Add a usage of '{0}' here."), Name);
885     Объявляет — TSharedPtr<FPCGEditorGraphSchemaAction_NewNamedRerouteUsage> NewRerouteAction(new FPCGEditorGraphSchemaAction_NewNamedRerouteUsage(Category, Name, Tooltip, 1 /* We want named reroutes to be on top */));
886     Записывает в NewRerouteAction->DeclarationNode значение Node
887     Вызывает ActionMenuBuilder.AddAction(NewRerouteAction)
```

<a id="sym-585380"></a>

## UPCGEditorGraphSchema::GetDataAssetActions

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 892 · function

```
void UPCGEditorGraphSchema::GetDataAssetActions(FGraphActionMenuBuilder & ActionMenuBuilder,const FPCGActionsFilter & ActionFilter) const
```

AST · строки 892–941

```
896 Если (ActionMenuBuilder.FromPin && ActionMenuBuilder.FromPin->Direction == EGPD_Output)
898   Завершает вызов без значения
901 Объявляет — const UPCGPin* PCGPin = nullptr;
902 Объявляет — PCGActionsHelpers::ECompatibilityMask CompatibilityMask = PCGActionsHelpers::GetPinAndCompatibilityMask(ActionMenuBuilder.FromPin, ActionFilter.Graph, PCGPin);
904 Вызывает PCGEditorUtils::ForEachPCGAssetData([&ActionMenuBuilder, &ActionFilter, PCGPin, CompatibilityMask](const FAssetData& AssetData) { const bool bExposeToLibrary = AssetData.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(UPCGDataAsset, bExposeToLibrary)); if (bExposeToLibrary) { const FText MenuDesc = FText::FromString(FName::NameToDisplayString(AssetData.AssetName.ToString(), false)); const FText Category = AssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UPCGDataAsset, Category)); const FText Description = AssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UPCGDataAsset, Description)); const FString AssetName = AssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UPCGDataAsset, Name)); if (!ActionFilter.Accepts(Category)) { return true; } // @todo_pcg : If there is a pin, check against the cached pins, if they were properly set if (CompatibilityMask != PCGActionsHelpers::ECompatibilityMask::NoMask && PCGPin) { PCGDataAsset::FGetAssetDataOutput AssetDataOutput = UPCGDataAsset::GetAssetRegistryData(AssetData); if (AssetDataOutput.CachedPins.bHasCachedPins && !PCGActionsHelpers::HasCompatiblePins(PCGPin, AssetDataOutput.CachedPins.CachedPins, CompatibilityMask)) { return true; } } const FSoftClassPath SettingsClassPath = FSoftClassPath(AssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UPCGDataAsset, SettingsClass))); TSubclassOf<UPCGSettings> SettingsClass = SettingsClassPath.TryLoadClass<UPCGSettings>(); TSharedPtr<FPCGEditorGraphSchemaAction_NewLoadAssetElement> NewLoadDataAssetAction(new FPCGEditorGraphSchemaAction_NewLoadAssetElement(Category, AssetName.IsEmpty() ? MenuDesc : FText::FromString(AssetName), Description, 0)); NewLoadDataAssetAction->Asset = AssetData; NewLoadDataAssetAction->SettingsClass = SettingsClass; ActionMenuBuilder.AddAction(NewLoadDataAssetAction); } return true; })
```

<a id="sym-585381"></a>

## UPCGEditorGraphSchema::GetDataAssetActions::__anon7c2150ee0b02

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 905 · function

```
UPCGEditorGraphSchema::GetDataAssetActions::__anon7c2150ee0b02(const FAssetData& AssetData)
```

Лямбда AST · строки 905–940

```
904 Захват лямбды — [&ActionMenuBuilder, &ActionFilter, PCGPin, CompatibilityMask]
906 Объявляет — const bool bExposeToLibrary = AssetData.GetTagValueRef<bool>(GET_MEMBER_NAME_CHECKED(UPCGDataAsset, bExposeToLibrary));
907 Если (bExposeToLibrary)
909   Объявляет — const FText MenuDesc = FText::FromString(FName::NameToDisplayString(AssetData.AssetName.ToString(), false));
910   Объявляет — const FText Category = AssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UPCGDataAsset, Category));
911   Объявляет — const FText Description = AssetData.GetTagValueRef<FText>(GET_MEMBER_NAME_CHECKED(UPCGDataAsset, Description));
912   Объявляет — const FString AssetName = AssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UPCGDataAsset, Name));
914   Если (!ActionFilter.Accepts(Category))
916     Возвращает true
920   Если (CompatibilityMask != PCGActionsHelpers::ECompatibilityMask::NoMask && PCGPin)
922     Объявляет — PCGDataAsset::FGetAssetDataOutput AssetDataOutput = UPCGDataAsset::GetAssetRegistryData(AssetData);
923     Если (AssetDataOutput.CachedPins.bHasCachedPins && !PCGActionsHelpers::HasCompatiblePins(PCGPin, AssetDataOutput.CachedPins.CachedPins, CompatibilityMask))
925       Возвращает true
929   Объявляет — const FSoftClassPath SettingsClassPath = FSoftClassPath(AssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UPCGDataAsset, SettingsClass)));
930   Объявляет — TSubclassOf<UPCGSettings> SettingsClass = SettingsClassPath.TryLoadClass<UPCGSettings>();
932   Объявляет — TSharedPtr<FPCGEditorGraphSchemaAction_NewLoadAssetElement> NewLoadDataAssetAction(new FPCGEditorGraphSchemaAction_NewLoadAssetElement(Category, AssetName.IsEmpty() ? MenuDesc : FText::FromString(AssetName), Description, 0));
933   Записывает в NewLoadDataAssetAction->Asset значение AssetData
934   Записывает в NewLoadDataAssetAction->SettingsClass значение SettingsClass
936   Вызывает ActionMenuBuilder.AddAction(NewLoadDataAssetAction)
939 Возвращает true
```

<a id="sym-585382"></a>

## UPCGEditorGraphSchema::DroppedAssetsOnNodeInternal

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 943 · function

```
bool UPCGEditorGraphSchema::DroppedAssetsOnNodeInternal(const TArray<struct FAssetData> & Assets,const FVector2f & GraphPosition,const UEdGraphNode * Node,bool bValidate,FString & OutTooltipText) const
```

AST · строки 943–1000

```
945 Вызывает OutTooltipText.Reset()
947 Если (Assets.Num() != 1)
949   Возвращает false
952 Объявляет — const UPCGEditorGraphNodeBase* EditorNode = Cast<const UPCGEditorGraphNodeBase>(Node);
953 Если (!EditorNode)
955   Возвращает false
958 Объявляет — const UPCGNode* PCGNode = EditorNode->GetPCGNode();
959 Если (!PCGNode)
961   Возвращает false
964 Объявляет — UPCGSubgraphSettings* SubgraphSettings = Cast<UPCGSubgraphSettings>(PCGNode->GetSettings());
965 Если (!SubgraphSettings)
967   Возвращает false
970 Объявляет — const FAssetData& AssetData = Assets[0];
971 Объявляет — const UClass* AssetClass = AssetData.GetClass();
973 Если (!AssetClass || !AssetClass->IsChildOf(UPCGGraphInterface::StaticClass()))
975   Возвращает false
978 Если (SubgraphSettings->SubgraphAssetFilter(AssetData))
980   Возвращает false
983 Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(Node->GetGraph());
984 Если (AssetReferenceFilter.IsValid() && !AssetReferenceFilter->PassesFilter(AssetData))
986   Возвращает false
990 Если (!bValidate)
992   Если (UPCGGraphInterface* Graph = Cast<UPCGGraphInterface>(AssetData.GetAsset()))
994     Объявляет — FScopedTransaction SetGraphTransaction(LOCTEXT("ReplaceSubgraphTransaction", "Replace Subgraph"));
995     Вызывает SubgraphSettings->SetSubgraph(Graph)
999 Возвращает true
```

<a id="sym-585383"></a>

## UPCGEditorGraphSchema::DroppedAssetsOnNode

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 1002 · function

```
void UPCGEditorGraphSchema::DroppedAssetsOnNode(const TArray<struct FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraphNode * Node) const
```

AST · строки 1002–1006

```
1004 Объявляет — FString TooltipText;
1005 Вызывает DroppedAssetsOnNodeInternal(Assets, GraphPosition, Node, /*bValidate=*/false, TooltipText)
```

<a id="sym-585384"></a>

## UPCGEditorGraphSchema::GetAssetsNodeHoverMessage

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 1008 · function

```
void UPCGEditorGraphSchema::GetAssetsNodeHoverMessage(const TArray<struct FAssetData> & Assets,const UEdGraphNode * HoverNode,FString & OutTooltipText,bool & OutOkIcon) const
```

AST · строки 1008–1011

```
1010 Записывает в OutOkIcon значение DroppedAssetsOnNodeInternal(Assets, HoverNode->GetPosition(), HoverNode, /*bValidate=*/true, OutTooltipText)
```

<a id="sym-585385"></a>

## UPCGEditorGraphSchema::DroppedAssetsOnGraph

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 1013 · function

```
void UPCGEditorGraphSchema::DroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

AST · строки 1013–1086

```
1015 Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(Graph);
1017 Объявляет — FVector2f GraphPositionOffset = GraphPosition;
1018 Объявляет — constexpr float PositionOffsetIncrementY = 50.f;
1019 Объявляет — UEdGraphPin* NullFromPin = nullptr;
1021 Объявляет — TArray<FSoftObjectPath> SubgraphPaths;
1022 Объявляет — TArray<FVector2D> SubgraphPositions;
1024 Объявляет — TArray<FSoftObjectPath> SettingsPaths;
1025 Объявляет — TArray<FVector2D> SettingsGraphPositions;
1027 Перебор — for (const FAssetData& AssetData : Assets)
1029   Если (AssetReferenceFilter.IsValid() && !AssetReferenceFilter->PassesFilter(AssetData))
1031     Переходит к следующей итерации — continue;
1034   Если (const UClass* AssetClass = AssetData.GetClass())
1036     Если (AssetClass->IsChildOf(UPCGGraphInterface::StaticClass()))
1038       Вызывает SubgraphPaths.Add(AssetData.GetSoftObjectPath())
1039       Вызывает SubgraphPositions.Add(FDeprecateSlateVector2D(GraphPositionOffset))
1040       Обновляет GraphPositionOffset.Y операцией += с PositionOffsetIncrementY
1042     Иначе
1042       Если (PCGEditorUtils::IsAssetPCGBlueprint(AssetData))
1044         Объявляет — const FString GeneratedClass = AssetData.GetTagValueRef<FString>(FBlueprintTags::GeneratedClassPath);
1046         Объявляет — FPCGEditorGraphSchemaAction_NewBlueprintElement NewBlueprintAction;
1047         Записывает в NewBlueprintAction.BlueprintClassPath значение FSoftClassPath(GeneratedClass)
1048         Вызывает NewBlueprintAction.PerformAction(Graph, NullFromPin, GraphPositionOffset)
1049         Обновляет GraphPositionOffset.Y операцией += с PositionOffsetIncrementY
1051       Иначе
1051         Если (AssetClass->IsChildOf(UPCGDataAsset::StaticClass()))
1053           Объявляет — FPCGEditorGraphSchemaAction_NewLoadAssetElement NewLoadAssetAction;
1054           Записывает в NewLoadAssetAction.Asset значение AssetData
1055           Записывает в NewLoadAssetAction.SettingsClass значение FSoftClassPath(AssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UPCGDataAsset, SettingsClass))).TryLoadClass<UPCGSettings>()
1056           Вызывает NewLoadAssetAction.PerformAction(Graph, NullFromPin, GraphPositionOffset)
1057           Обновляет GraphPositionOffset.Y операцией += с PositionOffsetIncrementY
1059         Иначе
1059           Если (AssetClass->IsChildOf(UPCGSettings::StaticClass()))
1062             Вызывает SettingsPaths.Add(AssetData.GetSoftObjectPath())
1063             Вызывает SettingsGraphPositions.Add(FDeprecateSlateVector2D(GraphPositionOffset))
1064             Обновляет GraphPositionOffset.Y операцией += с PositionOffsetIncrementY
1069 Объявляет — UPCGEditorGraph* EditorGraph = CastChecked<UPCGEditorGraph>(Graph);
1071 Объявляет — TSharedPtr<SGraphEditor> GraphEditor = SGraphEditor::FindGraphEditorForGraph(EditorGraph);
1072 Объявляет — const FDeprecateSlateVector2D MouseCursorLocation = FSlateApplication::Get().GetCursorPos();
1075 Если (!SettingsPaths.IsEmpty())
1077   Вызывает check(SettingsPaths.Num() == SettingsGraphPositions.Num())
1078   Вызывает FPCGEditorGraphSchemaAction_NewSettingsElement::MakeSettingsNodesOrContextualMenu(GraphEditor->GetGraphPanel()->AsShared(), MouseCursorLocation, Graph, SettingsPaths, SettingsGraphPositions, /*bSelectNewNodes=*/true)
1081 Если (!SubgraphPaths.IsEmpty())
1083   Вызывает check(SubgraphPaths.Num() == SubgraphPositions.Num())
1084   Вызывает FPCGEditorGraphSchemaAction_NewSubgraphElement::MakeGraphNodesOrContextualMenu(GraphEditor->GetGraphPanel()->AsShared(), MouseCursorLocation, Graph, SubgraphPaths, SubgraphPositions, /*bSelectNewNodes=*/true)
```

<a id="sym-585386"></a>

## UPCGEditorGraphSchema::GetAssetsGraphHoverMessage

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 1088 · function

```
void UPCGEditorGraphSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

AST · строки 1088–1133

```
1090 Вызывает OutTooltipText.Reset()
1091 Записывает в OutOkIcon значение false
1093 Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(HoverGraph);
1095 Перебор — for (const FAssetData& AssetData : Assets)
1098   Если (const UClass* AssetClass = AssetData.GetClass())
1100     Если (AssetClass->IsChildOf(UPCGGraphInterface::StaticClass()) || AssetClass->IsChildOf(UPCGSettings::StaticClass()) || AssetClass->IsChildOf(UPCGDataAsset::StaticClass()) || PCGEditorUtils::IsAssetPCGBlueprint(AssetData))
1102       Если (AssetReferenceFilter)
1104         Объявляет — FText FailureReason;
1105         Если (!AssetReferenceFilter->PassesFilter(AssetData, &FailureReason))
1107           Если (OutTooltipText.IsEmpty())
1109             Записывает в OutTooltipText значение FailureReason.ToString()
1111           Переходит к следующей итерации — continue;
1115       Вызывает OutTooltipText.Reset()
1116       Записывает в OutOkIcon значение true
1117       Завершает вызов без значения
1119     Иначе
1119       Если (AssetClass->IsChildOf(UBlueprint::StaticClass()))
1121         Если (OutTooltipText.IsEmpty())
1123           Записывает в OutTooltipText значение LOCTEXT("PCGEditorDropAssetInvalidBP", "Blueprint does not derive from UPCGBlueprintBaseElement").ToString()
1129 Если (OutTooltipText.IsEmpty())
1131   Записывает в OutTooltipText значение LOCTEXT("PCGEditorDropAssetInvalid", "Can't create a node for this asset").ToString()
```

<a id="sym-585387"></a>

## UPCGEditorGraphSchema::OnPinConnectionDoubleCicked

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 1135 · function

```
void UPCGEditorGraphSchema::OnPinConnectionDoubleCicked(UEdGraphPin * PinA,UEdGraphPin * PinB,const FVector2f & GraphPosition) const
```

AST · строки 1135–1166

```
1137 Объявляет — const FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGCreateRerouteNodeOnWire", "Create Reroute Node"), nullptr);
1139 Объявляет — const FVector2f NodeSpacerSize(42.0f, 24.0f);
1140 Объявляет — const FVector2f KnotTopLeft = GraphPosition - (NodeSpacerSize * 0.5f);
1142 Объявляет — UEdGraph* EditorGraph = PinA->GetOwningNode()->GetGraph();
1143 Вызывает EditorGraph->Modify()
1145 Объявляет — FPCGEditorGraphSchemaAction_NewReroute Action;
1147 Объявляет — UEdGraphNode* SourceGraphNode = PinA->GetOwningNode();
1148 Объявляет — UEdGraphNode* TargetGraphNode = PinB->GetOwningNode();
1150 Объявляет — UPCGEditorGraphNodeBase* SourcePCGGraphNode = CastChecked<UPCGEditorGraphNodeBase>(SourceGraphNode);
1151 Объявляет — UPCGEditorGraphNodeBase* TargetPCGGraphNode = CastChecked<UPCGEditorGraphNodeBase>(TargetGraphNode);
1154 Вызывает SourcePCGGraphNode->EnableDeferredReconstruct()
1155 Вызывает TargetPCGGraphNode->EnableDeferredReconstruct()
1157 Если (UPCGEditorGraphNodeReroute* RerouteNode = Cast<UPCGEditorGraphNodeReroute>(Action.PerformAction(EditorGraph, nullptr, KnotTopLeft, /*bSelectNewNode=*/true)))
1159   Вызывает BreakSinglePinLink(PinA, PinB)
1160   Вызывает TryCreateConnection(PinA, (PinA->Direction == EGPD_Output) ? RerouteNode->GetInputPin() : RerouteNode->GetOutputPin())
1161   Вызывает TryCreateConnection(PinB, (PinB->Direction == EGPD_Output) ? RerouteNode->GetInputPin() : RerouteNode->GetOutputPin())
1164 Вызывает SourcePCGGraphNode->DisableDeferredReconstruct()
1165 Вызывает TargetPCGGraphNode->DisableDeferredReconstruct()
```

<a id="sym-585388"></a>

## UPCGEditorGraphSchema::GetGraphDisplayInformation

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 1168 · function

```
void UPCGEditorGraphSchema::GetGraphDisplayInformation(const UEdGraph & Graph,FGraphDisplayInfo & DisplayInfo) const
```

AST · строки 1168–1181

```
1170 Если (const UPCGEditorGraph* EditorGraph = Cast<UPCGEditorGraph>(&Graph))
1172   Если (const UPCGGraph* PCGGraph = EditorGraph->GetPCGGraph())
1174     Записывает в DisplayInfo.DisplayName значение PCGGraph->IsEmbeddedSubgraph() ? PCGGraph->GetDisplayName() : LOCTEXT("DefaultGraphDisplayInformation", "Graph")
1175     Записывает в DisplayInfo.PlainName значение FText::FromString(PCGGraph->GetName())
1176     Завершает вызов без значения
1180 Вызывает Super::GetGraphDisplayInformation(Graph, DisplayInfo)
```

<a id="sym-585389"></a>

## UPCGEditorGraphSchema::GetMetadataTypeSlateBrush

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 1183 · function

```
const FSlateBrush * UPCGEditorGraphSchema::GetMetadataTypeSlateBrush(const EPCGContainerType ContainerType) const
```

AST · строки 1183–1198

```
1185 Выбор ветви — switch (ContainerType)
1187   Ветка EPCGContainerType::Array
1188     Возвращает FAppStyle::GetBrush(TEXT("Kismet.VariableList.ArrayTypeIcon"))
1189   Ветка EPCGContainerType::Set
1190     Возвращает FAppStyle::GetBrush(TEXT("Kismet.VariableList.SetTypeIcon"))
1194   Ветка default
1195   Ветка EPCGContainerType::Element
1196     Возвращает FAppStyle::GetBrush(TEXT("Kismet.VariableList.TypeIcon"))
```

<a id="sym-585390"></a>

## UPCGEditorGraphSchema::GetMetadataTypeColor

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 1200 · function

```
FLinearColor UPCGEditorGraphSchema::GetMetadataTypeColor(const EPCGMetadataTypes Type) const
```

AST с фрагментами · строки 1200–1254

```
1202 Объявляет — const UGraphEditorSettings* GraphSettings = GetDefault<UGraphEditorSettings>();
1203 Вызывает check(GraphSettings)
1205 Выбор ветви — switch (Type)
1207   Ветка EPCGMetadataTypes::Float
1208     Возвращает GraphSettings->FloatPinTypeColor
1209   Ветка EPCGMetadataTypes::Double
1210     Возвращает GraphSettings->DoublePinTypeColor
1211   Ветка EPCGMetadataTypes::Integer32
1212     Возвращает GraphSettings->IntPinTypeColor
1213   Ветка EPCGMetadataTypes::Integer64
1214     Возвращает GraphSettings->Int64PinTypeColor
1215   Ветка EPCGMetadataTypes::Vector2
1216   Ветка EPCGMetadataTypes::Vector
1217   Ветка EPCGMetadataTypes::Vector4
1218     Возвращает GraphSettings->VectorPinTypeColor
1219   Ветка EPCGMetadataTypes::Quaternion
1220     Возвращает GraphSettings->RotatorPinTypeColor
1221   Ветка EPCGMetadataTypes::Transform
1222     Возвращает GraphSettings->TransformPinTypeColor
1223   Ветка EPCGMetadataTypes::String
1224     Возвращает GraphSettings->StringPinTypeColor
1225   Ветка EPCGMetadataTypes::Boolean
1226     Возвращает GraphSettings->BooleanPinTypeColor
1227   Ветка EPCGMetadataTypes::Rotator
1228     Возвращает GraphSettings->RotatorPinTypeColor
1229   Ветка EPCGMetadataTypes::Name
1230     Возвращает GraphSettings->NamePinTypeColor
1231   Ветка EPCGMetadataTypes::SoftObjectPath
1232     Возвращает GraphSettings->SoftObjectPinTypeColor
1233   Ветка EPCGMetadataTypes::SoftClassPath
1234     Возвращает GraphSettings->SoftClassPinTypeColor
1235   Ветка EPCGMetadataTypes::Text
1236     Возвращает GraphSettings->TextPinTypeColor
1237   Ветка EPCGMetadataTypes::Struct
1238     Возвращает GraphSettings->StructPinTypeColor
1239   Ветка EPCGMetadataTypes::Object
1240     Возвращает GraphSettings->ObjectPinTypeColor
1241   Ветка EPCGMetadataTypes::SoftObject
1242     Возвращает GraphSettings->SoftObjectPinTypeColor
1243   Ветка EPCGMetadataTypes::Class
1244     Возвращает GraphSettings->ClassPinTypeColor
1245   Ветка EPCGMetadataTypes::SoftClass
1246     Возвращает GraphSettings->SoftClassPinTypeColor
1247   Ветка EPCGMetadataTypes::Byte
1248   Ветка EPCGMetadataTypes::Enum
1249     Возвращает GraphSettings->BytePinTypeColor
1250   Ветка default
1251   Ветка EPCGMetadataTypes::Unknown
1252     Возвращает FLinearColor::White
```

<a id="sym-585391"></a>

## UPCGEditorGraphSchema::GetPropertyBagTypeSlateBrush

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 1256 · function

```
const FSlateBrush * UPCGEditorGraphSchema::GetPropertyBagTypeSlateBrush(EPropertyBagContainerType ContainerType) const
```

AST · строки 1256–1270

```
1258 Выбор ветви — switch (ContainerType)
1260   Ветка EPropertyBagContainerType::Array
1261     Возвращает FAppStyle::GetBrush(TEXT("Kismet.VariableList.ArrayTypeIcon"))
1262   Ветка EPropertyBagContainerType::Set
1263     Возвращает FAppStyle::GetBrush(TEXT("Kismet.VariableList.SetTypeIcon"))
1267   Ветка default
1268     Возвращает FAppStyle::GetBrush(TEXT("Kismet.VariableList.TypeIcon"))
```

<a id="sym-585392"></a>

## UPCGEditorGraphSchema::GetPropertyBagTypeColor

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 1272 · function

```
FLinearColor UPCGEditorGraphSchema::GetPropertyBagTypeColor(const FPropertyBagPropertyDesc & Desc) const
```

AST с фрагментами · строки 1272–1334

```
1274 Объявляет — const UGraphEditorSettings* GraphSettings = GetDefault<UGraphEditorSettings>();
1275 Вызывает check(GraphSettings)
1278 Если (Desc.ValueType == EPropertyBagPropertyType::Struct && Desc.ValueTypeObject)
1280   Если (Desc.ValueTypeObject == TBaseStructure<FVector>::Get() || Desc.ValueTypeObject == TBaseStructure<FVector2D>::Get() || Desc.ValueTypeObject == TBaseStructure<FVector4>::Get())
1284     Возвращает GraphSettings->VectorPinTypeColor
1286   Иначе
1286     Если (Desc.ValueTypeObject == TBaseStructure<FRotator>::Get() || Desc.ValueTypeObject == TBaseStructure<FQuat>::Get())
1289       Возвращает GraphSettings->RotatorPinTypeColor
1291     Иначе
1291       Если (Desc.ValueTypeObject == TBaseStructure<FTransform>::Get())
1293         Возвращает GraphSettings->TransformPinTypeColor
1297 Выбор ветви — switch (Desc.ValueType)
1299   Ветка EPropertyBagPropertyType::Bool
1300     Возвращает GraphSettings->BooleanPinTypeColor
1301   Ветка EPropertyBagPropertyType::Byte
1302     Возвращает GraphSettings->BytePinTypeColor
1303   Ветка EPropertyBagPropertyType::Int32
1304     Возвращает GraphSettings->IntPinTypeColor
1305   Ветка EPropertyBagPropertyType::Int64
1306     Возвращает GraphSettings->Int64PinTypeColor
1307   Ветка EPropertyBagPropertyType::Float
1308     Возвращает GraphSettings->FloatPinTypeColor
1309   Ветка EPropertyBagPropertyType::Double
1310     Возвращает GraphSettings->DoublePinTypeColor
1311   Ветка EPropertyBagPropertyType::Name
1312     Возвращает GraphSettings->NamePinTypeColor
1313   Ветка EPropertyBagPropertyType::String
1314     Возвращает GraphSettings->StringPinTypeColor
1315   Ветка EPropertyBagPropertyType::Text
1316     Возвращает GraphSettings->TextPinTypeColor
1317   Ветка EPropertyBagPropertyType::Enum
1318     Возвращает GraphSettings->ObjectPinTypeColor
1319   Ветка EPropertyBagPropertyType::Struct
1320     Возвращает GraphSettings->StructPinTypeColor
1321   Ветка EPropertyBagPropertyType::Object
1322     Возвращает GraphSettings->ObjectPinTypeColor
1323   Ветка EPropertyBagPropertyType::SoftObject
1324     Возвращает GraphSettings->SoftObjectPinTypeColor
1325   Ветка EPropertyBagPropertyType::Class
1326     Возвращает GraphSettings->ClassPinTypeColor
1327   Ветка EPropertyBagPropertyType::SoftClass
1328     Возвращает GraphSettings->SoftClassPinTypeColor
1329   Ветка default
1330     Выходит из ближайшего цикла или switch — break;
1333 Возвращает FLinearColor::White
```

<a id="sym-585393"></a>

## UPCGEditorGraphSchema::GetPinColor

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 1336 · function

```
FLinearColor UPCGEditorGraphSchema::GetPinColor(const UEdGraphPin * InPin) const
```

AST · строки 1336–1357

```
1338 Если (!InPin)
1340   Возвращает GetDefault<UPCGEditorSettings>()->DefaultPinColor
1343 Объявляет — const UPCGEditorGraphNodeBase* EditorNode = CastChecked<const UPCGEditorGraphNodeBase>(InPin->GetOwningNode());
1344 Объявляет — const UPCGNode* PCGNode = EditorNode ? EditorNode->GetPCGNode() : nullptr;
1345 Объявляет — const UPCGPin* PCGPin = nullptr;
1347 Если (InPin->Direction == EGPD_Input)
1349   Записывает в PCGPin значение PCGNode ? PCGNode->GetInputPin(InPin->GetFName()) : nullptr
1351 Иначе
1353   Записывает в PCGPin значение PCGNode ? PCGNode->GetOutputPin(InPin->GetFName()) : nullptr
1356 Возвращает EditorNode ? EditorNode->GetCachedPinColor(PCGPin) : GetDefault<UPCGEditorSettings>()->DefaultPinColor
```

<a id="sym-585394"></a>

## UPCGEditorGraphSchema::MakeAssetReferenceFilter

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 1359 · function

```
TSharedPtr<IAssetReferenceFilter> UPCGEditorGraphSchema::MakeAssetReferenceFilter(const UEdGraph * Graph)
```

AST · строки 1359–1375

```
1361 Если (const UPCGEditorGraph* EditorGraph = Cast<const UPCGEditorGraph>(Graph))
1363   Если (const UPCGGraph* PCGGraph = EditorGraph->GetPCGGraph())
1365     Если (GEditor)
1367       Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
1368       Вызывает AssetReferenceFilterContext.AddReferencingAsset(PCGGraph)
1369       Возвращает GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext)
1374 Возвращает {}
```

<a id="sym-585395"></a>

## FPCGEditorConnectionDrawingPolicy::FPCGEditorConnectionDrawingPolicy

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 1377 · function

```
FPCGEditorConnectionDrawingPolicy::FPCGEditorConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraph)
```

AST · строки 1377–1383

```
1378 Инициализирует — : FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements) , Graph(CastChecked<UPCGEditorGraph>(InGraph))
1381 Записывает в ArrowImage значение nullptr
1382 Записывает в ArrowRadius значение FVector2D::ZeroVector
```

<a id="sym-585396"></a>

## FPCGEditorConnectionDrawingPolicy::UpdateParamsIfDebugging

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 1385 · function

```
bool FPCGEditorConnectionDrawingPolicy::UpdateParamsIfDebugging(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

AST · строки 1385–1448

```
1387 Вызывает check(OutputPin && InputPin)
1390 Объявляет — const UPCGEditorGraphNodeBase* UpstreamEditorNode = CastChecked<const UPCGEditorGraphNodeBase>(OutputPin->GetOwningNode());
1391 Если (!UpstreamEditorNode || !UpstreamEditorNode->GetPCGNode())
1393   Возвращает false
1396 Объявляет — const UPCGNode* NodeToInspect = nullptr;
1397 Объявляет — const UPCGPin* PinToInspect = nullptr;
1400 Вызывает PCGEditorGraphUtils::GetInspectablePin(UpstreamEditorNode->GetPCGNode(), UpstreamEditorNode->GetPCGNode()->GetOutputPin(OutputPin->GetFName()), NodeToInspect, PinToInspect)
1402 Если (!NodeToInspect || !PinToInspect)
1404   Возвращает false
1408 Если (!Graph || !Graph->GetEditor().IsValid())
1410   Возвращает false
1414 Если (const UPCGSettings* NodeSettings = NodeToInspect->GetSettings(); NodeSettings && NodeSettings->bEnabled && NodeSettings->ShouldExecuteOnGPU())
1416   Возвращает false
1419 Объявляет — const FPCGEditor* Editor = Graph->GetEditor().Pin().Get();
1420 Объявляет — const FPCGStack* PCGStack = Editor ? Editor->GetStackBeingInspected() : nullptr;
1421 Объявляет — IPCGGraphExecutionSource* PCGSource = Editor ? Editor->GetPCGSourceBeingInspected() : nullptr;
1423 Если (!Editor || !PCGStack || !PCGSource || !PCGSource->GetExecutionState().GetInspection().IsInspecting())
1425   Возвращает false
1428 Объявляет — FPCGStack Stack = *PCGStack;
1429 Объявляет — TArray<FPCGStackFrame>& StackFrames = Stack.GetStackFramesMutable();
1430 Вызывает StackFrames.Reserve(StackFrames.Num() + 2)
1431 Вызывает StackFrames.Emplace(NodeToInspect)
1432 Вызывает StackFrames.Emplace(PinToInspect)
1434 Объявляет — const bool bFoundData = PCGSource->GetExecutionState().GetInspection().InspectData(Stack, [&Params](const FPCGDataCollection& InspectionData) { if(InspectionData.TaggedData.Num() > 1) { Params.WireThickness *= GetDefault<UPCGEditorSettings>()->MultiDataEdgeDebugEmphasis; } });
1442 Если (!bFoundData)
1444   Записывает в Params.WireColor значение Params.WireColor.Desaturate(GetDefault<UPCGEditorSettings>()->EmptyEdgeDebugDesaturateFactor)
1447 Возвращает true
```

<a id="sym-585397"></a>

## FPCGEditorConnectionDrawingPolicy::UpdateParamsIfDebugging::__anon7c2150ee0c02

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 1435 · function

```
FPCGEditorConnectionDrawingPolicy::UpdateParamsIfDebugging::__anon7c2150ee0c02(const FPCGDataCollection& InspectionData)
```

Лямбда AST · строки 1435–1440

```
1434 Захват лямбды — [&Params]
1436 Если (InspectionData.TaggedData.Num() > 1)
1438   Обновляет Params.WireThickness операцией *= с GetDefault<UPCGEditorSettings>()->MultiDataEdgeDebugEmphasis
```

<a id="sym-585398"></a>

## FPCGEditorConnectionDrawingPolicy::DetermineWiringStyle

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 1450 · function

```
void FPCGEditorConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

AST · строки 1450–1503

```
1452 Вызывает FConnectionDrawingPolicy::DetermineWiringStyle(OutputPin, InputPin, Params)
1454 Записывает в Params.WireThickness значение GetDefault<UPCGEditorSettings>()->DefaultWireThickness
1457 Если (HoveredPins.Contains(InputPin) && HoveredPins.Contains(OutputPin))
1459   Обновляет Params.WireThickness операцией *= с GetDefault<UPCGEditorSettings>()->HoverEdgeEmphasis
1463 Если (OutputPin && Graph && Graph->GetSchema())
1465   Если (const UPCGEditorGraphSchema* Schema = Cast<UPCGEditorGraphSchema>(Graph->GetSchema()))
1467     Записывает в Params.WireColor значение Schema->GetPinColor(OutputPin)
1472 Если (InputPin && OutputPin)
1475   Если (!UpdateParamsIfDebugging(OutputPin, InputPin, Params))
1477     Объявляет — const UPCGEditorGraphNodeBase* EditorNode = CastChecked<const UPCGEditorGraphNodeBase>(InputPin->GetOwningNode());
1478     Объявляет — const UPCGNode* PCGNode = EditorNode ? EditorNode->GetPCGNode() : nullptr;
1479     Объявляет — const UPCGPin* PCGPin = PCGNode ? PCGNode->GetInputPin(InputPin->GetFName()) : nullptr;
1480     Объявляет — const UPCGEditorGraphNodeBase* UpstreamEditorNode = CastChecked<const UPCGEditorGraphNodeBase>(OutputPin->GetOwningNode());
1481     Объявляет — const UPCGEditorGraphNodeBase* DownstreamEditorNode = CastChecked<const UPCGEditorGraphNodeBase>(InputPin->GetOwningNode());
1483     Если (PCGPin && UpstreamEditorNode && DownstreamEditorNode)
1485       Объявляет — const bool bDownstreamNodeForceDisabled = DownstreamEditorNode->IsDisplayAsDisabledForced();
1488       Объявляет — const TObjectPtr<UPCGEdge>* PCGEdge = PCGPin->Edges.FindByPredicate([UpstreamEditorNode, OutputPin](const UPCGEdge* ConnectedPCGEdge) { return UpstreamEditorNode->GetPCGNode() == ConnectedPCGEdge->InputPin->Node && ConnectedPCGEdge->InputPin->Properties.Label == OutputPin->GetFName(); });
1493       Объявляет — const bool bDownstreamNodeDoesNotUseData = PCGEdge && Graph && !Graph->IsEdgeUsedByExecution(*PCGEdge);
1496       Если (bDownstreamNodeForceDisabled || bDownstreamNodeDoesNotUseData)
1498         Записывает в Params.WireColor значение Params.WireColor.Desaturate(GetDefault<UPCGEditorSettings>()->EmptyEdgeDebugDesaturateFactor)
```

<a id="sym-585399"></a>

## FPCGEditorConnectionDrawingPolicy::DetermineWiringStyle::__anon7c2150ee0d02

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchema.cpp, строка 1489 · function

```
FPCGEditorConnectionDrawingPolicy::DetermineWiringStyle::__anon7c2150ee0d02(const UPCGEdge* ConnectedPCGEdge)
```

Лямбда AST · строки 1489–1491

```
1488 Захват лямбды — [UpstreamEditorNode, OutputPin]
1490 Возвращает UpstreamEditorNode->GetPCGNode() == ConnectedPCGEdge->InputPin->Node && ConnectedPCGEdge->InputPin->Properties.Label == OutputPin->GetFName()
```

<a id="sym-585400"></a>

## FPCGEditorGraphSchemaActionBase::GetMenuDescriptionOverride

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 34 · function

```
FText FPCGEditorGraphSchemaActionBase::GetMenuDescriptionOverride() const
```

Возвращает результат GetMenuDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает GetMenuDescription()
```

<a id="sym-585401"></a>

## FPCGEditorGraphSchemaActionBase::GetPaletteIcon

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 39 · function

```
FSlateBrush const * FPCGEditorGraphSchemaActionBase::GetPaletteIcon() const
```

Возвращает результат PaletteIcon.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает PaletteIcon.Get()
```

<a id="sym-585402"></a>

## FPCGEditorGraphSchemaActionBase::SetPaletteIcon

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 44 · function

```
void FPCGEditorGraphSchemaActionBase::SetPaletteIcon(TSharedPtr<FSlateBrush> & InPaletteIcon)
```

Выполняет присваивание PaletteIcon из InPaletteIcon. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в PaletteIcon значение InPaletteIcon
```

<a id="sym-585403"></a>

## FPCGEditorGraphSchemaAction_NewNativeElement::PerformAction

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 49 · function

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewNativeElement::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST с фрагментами · строки 49–115

```
51 Объявляет — UPCGEditorGraph* EditorGraph = Cast<UPCGEditorGraph>(ParentGraph);
52 Если (!EditorGraph)
54   Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid EditorGraph")
55   Возвращает nullptr
58 Объявляет — UPCGGraph* PCGGraph = EditorGraph->GetPCGGraph();
59 Если (!PCGGraph)
61   Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid PCGGraph")
62   Возвращает nullptr
66 Объявляет — const FPCGDeferNodeReconstructScope DisableReconstruct(FromPin);
69 Вызывает PCGGraph->PrimeGraphCompilationCache()
71 Объявляет — const FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorNewNativeElement", "PCG Editor: New Native Element"), nullptr);
72 Вызывает EditorGraph->Modify()
74 Вызывает PCGGraph->DisableNotificationsForEditor()
76 Операция — ON_SCOPE_EXIT { PCGGraph->EnableNotificationsForEditor(); }
81 Объявляет — UPCGSettings* DefaultNodeSettings = nullptr;
82 Объявляет — UPCGNode* NewPCGNode = PCGGraph->AddNodeOfType(SettingsClass, DefaultNodeSettings);
84 Если (!NewPCGNode)
86   Вызывает UE_LOGF(LogPCGEditor, Error, "Failed to add a node of type %ls", *SettingsClass->GetName())
87   Возвращает nullptr
90 Если (DefaultNodeSettings)
92   Вызывает DefaultNodeSettings->ApplyPreconfiguredSettings(PreconfiguredInfo)
93   Вызывает NewPCGNode->UpdateAfterSettingsChangeDuringCreation()
96 Вызывает PostCreation(NewPCGNode)
98 Объявляет — FGraphNodeCreator<UPCGEditorGraphNode> NodeCreator(*EditorGraph);
99 Объявляет — const TSubclassOf<UPCGEditorGraphNode> GraphNodeClass = TSubclassOf<UPCGEditorGraphNode>(UPCGEditorGraph::GetGraphNodeClassFromPCGSettings(DefaultNodeSettings));
100 Объявляет — UPCGEditorGraphNode* NewNode = NodeCreator.CreateUserInvokedNode(bSelectNewNode, GraphNodeClass);
101 Вызывает NewNode->Construct(NewPCGNode)
102 Записывает в NewNode->NodePosX значение Location.X
103 Записывает в NewNode->NodePosY значение Location.Y
104 Вызывает NodeCreator.Finalize()
106 Записывает в NewPCGNode->PositionX значение Location.X
107 Записывает в NewPCGNode->PositionY значение Location.Y
109 Если (FromPin && ensure(FromPin->GetOwningNode()))
111   Вызывает NewNode->AutowireNewNode(FromPin)
114 Возвращает NewNode
```

<a id="sym-585404"></a>

## FPCGEditorGraphSchemaAction_NewNativeElement::GetPaletteIcon

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 117 · function

```
FSlateBrush const * FPCGEditorGraphSchemaAction_NewNativeElement::GetPaletteIcon() const
```

AST · строки 117–158

```
120 Если (!PaletteIcon && PreconfiguredInfo.ActionIconDescriptor)
122   Объявляет — const IPCGActionIconDescriptorBase* IconDescriptor = PreconfiguredInfo.ActionIconDescriptor.Get();
123   Объявляет — const FSlateBrush* BaseBrush = nullptr;
124   Объявляет — FLinearColor TintColor = FLinearColor::White;
125   Выбор ветви — switch (IconDescriptor->GetActionIconDescriptorType())
127     Ветка EPCGActionIconDescriptorType::Label
129       Объявляет — const FPCGActionIconByLabelDescriptor* LabelDescriptor = static_cast<const FPCGActionIconByLabelDescriptor*>(IconDescriptor);
130       Записывает в BaseBrush значение FAppStyle::GetBrush(LabelDescriptor->BrushLabel)
131       Записывает в TintColor значение LabelDescriptor->Tint
133       Выходит из ближайшего цикла или switch — break;
134     Ветка EPCGActionIconDescriptorType::Metadata
136       Объявляет — const UPCGEditorGraphSchema* Schema = GetDefault<UPCGEditorGraphSchema>();
137       Вызывает check(Schema)
139       Объявляет — const FPCGActionIconByMetadataDescriptor* MetadataDescriptor = static_cast<const FPCGActionIconByMetadataDescriptor*>(IconDescriptor);
140       Записывает в BaseBrush значение Schema->GetMetadataTypeSlateBrush(MetadataDescriptor->GetContainerType())
141       Записывает в TintColor значение Schema->GetMetadataTypeColor(MetadataDescriptor->GetMetadataType())
143       Выходит из ближайшего цикла или switch — break;
144     Ветка default
146       Вызывает checkNoEntry()
150   Если (BaseBrush && ensure(BaseBrush->IsSet() && BaseBrush->GetResourceName() != NAME_None))
152     Записывает в PaletteIcon значение MakeShared<FSlateBrush>(*BaseBrush)
153     Записывает в PaletteIcon->TintColor значение TintColor
157 Возвращает PaletteIcon ? PaletteIcon.Get() : nullptr
```

<a id="sym-585405"></a>

## FPCGEditorGraphSchemaAction_NewGetParameterElement::GetPaletteIcon

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 160 · function

```
FSlateBrush const * FPCGEditorGraphSchemaAction_NewGetParameterElement::GetPaletteIcon() const
```

AST · строки 160–175

```
162 Если (!PaletteIcon)
164   Объявляет — const UPCGEditorGraphSchema* Schema = GetDefault<UPCGEditorGraphSchema>();
165   Вызывает check(Schema)
167   Если (const FSlateBrush* BaseBrush = Schema->GetPropertyBagTypeSlateBrush(!PropertyDesc.ContainerTypes.IsEmpty() ? PropertyDesc.ContainerTypes[0] : EPropertyBagContainerType::None))
169     Записывает в PaletteIcon значение MakeShared<FSlateBrush>(*BaseBrush)
170     Записывает в PaletteIcon->TintColor значение Schema->GetPropertyBagTypeColor(PropertyDesc)
174 Возвращает PaletteIcon ? PaletteIcon.Get() : nullptr
```

<a id="sym-585406"></a>

## FPCGEditorGraphSchemaAction_NewGetParameterElement::PostCreation

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 177 · function

```
void FPCGEditorGraphSchemaAction_NewGetParameterElement::PostCreation(UPCGNode * NewNode)
```

AST · строки 177–189

```
179 Вызывает check(NewNode)
180 Объявляет — UPCGUserParameterGetSettings* Settings = CastChecked<UPCGUserParameterGetSettings>(NewNode->GetSettings());
182 Записывает в Settings->PropertyGuid значение PropertyDesc.ID
183 Записывает в Settings->PropertyName значение PropertyDesc.Name
185 Вызывает NewNode->SetNodeTitle(Settings->PropertyName, /*bApplySanitization=*/false)
188 Вызывает NewNode->SetSettingsInterface(Settings)
```

<a id="sym-585407"></a>

## FPCGEditorGraphSchemaAction_NewSettingsElement::GetMenuDescriptionOverride

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 191 · function

```
FText FPCGEditorGraphSchemaAction_NewSettingsElement::GetMenuDescriptionOverride() const
```

AST · строки 191–204

```
193 Выбор ветви — switch (Behavior)
195   Ветка EPCGEditorNewSettingsBehavior::ForceCopy
196     Возвращает FText::Format(LOCTEXT("AssetMenuDescriptionCopyQualifierFormat", "{0} (copy)"), GetMenuDescription())
197   Ветка EPCGEditorNewSettingsBehavior::ForceInstance
198     Возвращает FText::Format(LOCTEXT("AssetMenuDescriptionInstanceQualifierFormat", "{0} (instance)"), GetMenuDescription())
199   Ветка EPCGEditorNewSettingsBehavior::Normal
200     Выходит из ближайшего цикла или switch — break;
203 Возвращает Super::GetMenuDescriptionOverride()
```

<a id="sym-585408"></a>

## FPCGEditorGraphSchemaAction_NewSettingsElement::PerformAction

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 206 · function

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewSettingsElement::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 206–248

```
208 Объявляет — UPCGEditorGraph* EditorGraph = Cast<UPCGEditorGraph>(ParentGraph);
209 Если (!EditorGraph)
211   Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid EditorGraph")
212   Возвращает nullptr
215 Объявляет — UPCGGraph* PCGGraph = EditorGraph->GetPCGGraph();
216 Если (!PCGGraph)
218   Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid PCGGraph")
219   Возвращает nullptr
222 Объявляет — UPCGSettings* Settings = CastChecked<UPCGSettings>(SettingsObjectPath.TryLoad());
223 Если (!Settings)
225   Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid settings")
226   Возвращает nullptr
230 Объявляет — const FPCGDeferNodeReconstructScope DisableReconstruct(FromPin);
233 Вызывает PCGGraph->PrimeGraphCompilationCache()
235 Объявляет — bool bCreateInstance = false;
237 Если (Behavior != EPCGEditorNewSettingsBehavior::Normal)
239   Записывает в bCreateInstance значение (Behavior == EPCGEditorNewSettingsBehavior::ForceInstance)
241 Иначе
243   Объявляет — FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
244   Записывает в bCreateInstance значение ModifierKeys.IsAltDown()
247 Возвращает MakeSettingsNode(EditorGraph, FromPin, Settings, FDeprecateSlateVector2D(Location), bSelectNewNode, bCreateInstance)
```

<a id="sym-585409"></a>

## FPCGEditorGraphSchemaAction_NewSettingsElement::GetPaletteIcon

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 250 · function

```
FSlateBrush const * FPCGEditorGraphSchemaAction_NewSettingsElement::GetPaletteIcon() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 250–264

```
263 Возвращает nullptr
```

<a id="sym-585410"></a>

## FPCGEditorGraphSchemaAction_NewSettingsElement::MakeSettingsNodesOrContextualMenu

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 266 · function

```
void FPCGEditorGraphSchemaAction_NewSettingsElement::MakeSettingsNodesOrContextualMenu(const TSharedRef<class SWidget> & InPanel,const FVector2D & InScreenPosition,UEdGraph * InGraph,const TArray<FSoftObjectPath> & InSettingsPaths,const TArray<FVector2D> & InLocations,bool bInSelectNewNodes)
```

AST · строки 266–335

```
268 Объявляет — UPCGEditorGraph* EditorGraph = Cast<UPCGEditorGraph>(InGraph);
270 Если (!EditorGraph)
272   Завершает вызов без значения
275 Объявляет — TArray<UPCGSettings*> Settings;
276 Объявляет — TArray<FVector2D> SettingsLocations;
277 Вызывает check(InSettingsPaths.Num() == InLocations.Num())
279 Цикл — for(int32 PathIndex = 0; PathIndex < InSettingsPaths.Num(); ++PathIndex)
281   Объявляет — const FSoftObjectPath& SettingsPath = InSettingsPaths[PathIndex];
282   Если (UPCGSettings* LoadedSettings = Cast<UPCGSettings>(SettingsPath.TryLoad()))
284     Вызывает Settings.Add(LoadedSettings)
285     Вызывает SettingsLocations.Add(InLocations[PathIndex])
289 Объявляет — FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
290 Объявляет — const bool bModifiedKeysActive = ModifierKeys.IsControlDown() || ModifierKeys.IsAltDown();
292 Если (bModifiedKeysActive)
294   Вызывает MakeSettingsNodes(EditorGraph, Settings, SettingsLocations, bInSelectNewNodes, ModifierKeys.IsAltDown())
296 Иначе
296   Если (!Settings.IsEmpty())
298     Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
299     Объявляет — const FText SettingsTextName = ((Settings.Num() == 1) ? FText::FromName(Settings[0]->GetFName()) : LOCTEXT("ManySettings", "Settings"));
301     Вызывает MenuBuilder.BeginSection("SettingsDroppedOn", SettingsTextName)
303     Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("CopySettings", "Copy {0}"), SettingsTextName), FText::Format(LOCTEXT("CopySettingsToolTip", "Copy the settings asset {0}, and keeps no reference to the original\n(Ctrl-drop to automatically create a copy)"), SettingsTextName), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FPCGEditorGraphSchemaAction_NewSettingsElement::MakeSettingsNodes, EditorGraph, Settings, SettingsLocations, bInSelectNewNodes, false), FCanExecuteAction() ) )
313     Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("InstanceSettings", "Instance {0}"), SettingsTextName), FText::Format(LOCTEXT("InstanceSettingsToolTip", "Instance the settings asset {0}\n(Alt-drop to automatically create an instance)"), SettingsTextName), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FPCGEditorGraphSchemaAction_NewSettingsElement::MakeSettingsNodes, EditorGraph, Settings, SettingsLocations, bInSelectNewNodes, true), FCanExecuteAction() ) )
323     Объявляет — TSharedRef<SWidget> PanelWidget = InPanel;
325     Вызывает FSlateApplication::Get().PushMenu( PanelWidget, FWidgetPath(), MenuBuilder.MakeWidget(), InScreenPosition, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
333     Вызывает MenuBuilder.EndSection()
```

<a id="sym-585411"></a>

## FPCGEditorGraphSchemaAction_NewSettingsElement::MakeSettingsNodes

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 337 · function

```
void FPCGEditorGraphSchemaAction_NewSettingsElement::MakeSettingsNodes(UPCGEditorGraph * InEditorGraph,TArray<UPCGSettings * > InSettings,TArray<FVector2D> InSettingsLocations,bool bInSelectNewNodes,bool bInCreateInstances)
```

AST · строки 337–344

```
339 Вызывает check(InSettings.Num() == InSettingsLocations.Num())
340 Цикл — for (int32 SettingsIndex = 0; SettingsIndex < InSettings.Num(); ++SettingsIndex)
342   Вызывает FPCGEditorGraphSchemaAction_NewSettingsElement::MakeSettingsNode(InEditorGraph, nullptr, InSettings[SettingsIndex], InSettingsLocations[SettingsIndex], bInSelectNewNodes, bInCreateInstances)
```

<a id="sym-585412"></a>

## FPCGEditorGraphSchemaAction_NewSettingsElement::MakeSettingsNode

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 346 · function

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewSettingsElement::MakeSettingsNode(UPCGEditorGraph * InEditorGraph,UEdGraphPin * InFromPin,UPCGSettings * InSettings,FVector2D InLocation,bool bInSelectNewNode,bool bInCreateInstance)
```

AST · строки 346–399

```
348 Если (!InEditorGraph || !InSettings)
350   Возвращает nullptr
353 Объявляет — UPCGGraph* PCGGraph = InEditorGraph->GetPCGGraph();
354 Если (!PCGGraph)
356   Возвращает nullptr
360 Объявляет — const FPCGDeferNodeReconstructScope DisableReconstruct(InFromPin);
362 Объявляет — const FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorNewSettingsElement", "PCG Editor: New Settings Element"), nullptr);
363 Вызывает InEditorGraph->Modify()
365 Объявляет — UPCGNode* NewPCGNode = nullptr;
367 Если (bInCreateInstance)
369   Записывает в NewPCGNode значение PCGGraph->AddNodeInstance(InSettings)
371 Иначе
373   Объявляет — UPCGSettings* NewSettings = nullptr;
374   Записывает в NewPCGNode значение PCGGraph->AddNodeCopy(InSettings, NewSettings)
377 Если (!NewPCGNode)
379   Вызывает UE_LOGF(LogPCGEditor, Error, "Unable to create node")
380   Возвращает nullptr
383 Объявляет — FGraphNodeCreator<UPCGEditorGraphNode> NodeCreator(*InEditorGraph);
384 Объявляет — UPCGEditorGraphNode* NewNode = NodeCreator.CreateUserInvokedNode(bInSelectNewNode);
385 Вызывает NewNode->Construct(NewPCGNode)
386 Записывает в NewNode->NodePosX значение InLocation.X
387 Записывает в NewNode->NodePosY значение InLocation.Y
388 Вызывает NodeCreator.Finalize()
390 Записывает в NewPCGNode->PositionX значение InLocation.X
391 Записывает в NewPCGNode->PositionY значение InLocation.Y
393 Если (InFromPin)
395   Вызывает NewNode->AutowireNewNode(InFromPin)
398 Возвращает NewNode
```

<a id="sym-585413"></a>

## FPCGEditorGraphSchemaAction_NewLoadAssetElement::PerformAction

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 401 · function

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewLoadAssetElement::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 401–451

```
403 Объявляет — UPCGEditorGraph* EditorGraph = Cast<UPCGEditorGraph>(ParentGraph);
404 Если (!EditorGraph)
406   Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid EditorGraph")
407   Возвращает nullptr
410 Объявляет — UPCGGraph* PCGGraph = EditorGraph->GetPCGGraph();
411 Если (!PCGGraph)
413   Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid PCGGraph")
414   Возвращает nullptr
417 Если (!Asset.GetSoftObjectPath().IsValid())
419   Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid asset path.")
420   Возвращает nullptr
424 Объявляет — const FPCGDeferNodeReconstructScope DisableReconstruct(FromPin);
427 Вызывает PCGGraph->PrimeGraphCompilationCache()
429 Объявляет — const FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorNewBlueprintELement", "PCG Editor: New Blueprint Element"), nullptr);
430 Вызывает EditorGraph->Modify()
432 Объявляет — UPCGSettings* DefaultNodeSettings = nullptr;
433 Объявляет — UPCGNode* NewPCGNode = PCGGraph->AddNodeOfType(SettingsClass ? SettingsClass.Get() : UPCGLoadDataAssetSettings::StaticClass(), DefaultNodeSettings);
434 Объявляет — UPCGLoadDataAssetSettings* DefaultLoadAssetSettings = CastChecked<UPCGLoadDataAssetSettings>(DefaultNodeSettings);
436 Вызывает DefaultLoadAssetSettings->SetFromAsset(Asset)
438 Вызывает NewPCGNode->UpdateAfterSettingsChangeDuringCreation()
440 Объявляет — FGraphNodeCreator<UPCGEditorGraphNode> NodeCreator(*EditorGraph);
441 Объявляет — UPCGEditorGraphNode* NewNode = NodeCreator.CreateUserInvokedNode(bSelectNewNode);
442 Вызывает NewNode->Construct(NewPCGNode)
443 Записывает в NewNode->NodePosX значение Location.X
444 Записывает в NewNode->NodePosY значение Location.Y
445 Вызывает NodeCreator.Finalize()
447 Записывает в NewPCGNode->PositionX значение Location.X
448 Записывает в NewPCGNode->PositionY значение Location.Y
450 Возвращает NewNode
```

<a id="sym-585414"></a>

## FPCGEditorGraphSchemaAction_NewBlueprintElement::PerformAction

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 453 · function

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewBlueprintElement::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 453–505

```
455 Объявляет — UPCGEditorGraph* EditorGraph = Cast<UPCGEditorGraph>(ParentGraph);
456 Если (!EditorGraph)
458   Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid EditorGraph")
459   Возвращает nullptr
462 Объявляет — UPCGGraph* PCGGraph = EditorGraph->GetPCGGraph();
463 Если (!PCGGraph)
465   Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid PCGGraph")
466   Возвращает nullptr
470 Объявляет — const FPCGDeferNodeReconstructScope DisableReconstruct(FromPin);
473 Вызывает PCGGraph->PrimeGraphCompilationCache()
475 Объявляет — const FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorNewBlueprintELement", "PCG Editor: New Blueprint Element"), nullptr);
476 Вызывает EditorGraph->Modify()
478 Объявляет — UPCGSettings* DefaultNodeSettings = nullptr;
479 Объявляет — UPCGNode* NewPCGNode = PCGGraph->AddNodeOfType(UPCGBlueprintSettings::StaticClass(), DefaultNodeSettings);
480 Объявляет — UPCGBlueprintSettings* DefaultBlueprintSettings = CastChecked<UPCGBlueprintSettings>(DefaultNodeSettings);
482 Объявляет — UPCGBlueprintBaseElement* ElementInstance = nullptr;
483 Объявляет — TSubclassOf<UPCGBlueprintBaseElement> BlueprintClass = BlueprintClassPath.TryLoadClass<UPCGBlueprintBaseElement>();
484 Вызывает DefaultBlueprintSettings->SetBlueprintElementType(BlueprintClass, ElementInstance)
485 Вызывает DefaultBlueprintSettings->ApplyPreconfiguredSettings(PreconfiguredInfo)
487 Вызывает NewPCGNode->UpdateAfterSettingsChangeDuringCreation()
489 Объявляет — FGraphNodeCreator<UPCGEditorGraphNode> NodeCreator(*EditorGraph);
490 Объявляет — UPCGEditorGraphNode* NewNode = NodeCreator.CreateUserInvokedNode(bSelectNewNode);
491 Вызывает NewNode->Construct(NewPCGNode)
492 Записывает в NewNode->NodePosX значение Location.X
493 Записывает в NewNode->NodePosY значение Location.Y
494 Вызывает NodeCreator.Finalize()
496 Записывает в NewPCGNode->PositionX значение Location.X
497 Записывает в NewPCGNode->PositionY значение Location.Y
499 Если (FromPin)
501   Вызывает NewNode->AutowireNewNode(FromPin)
504 Возвращает NewNode
```

<a id="sym-585415"></a>

## FPCGEditorGraphSchemaAction_NewBlueprintElement::GetPaletteIcon

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 507 · function

```
FSlateBrush const * FPCGEditorGraphSchemaAction_NewBlueprintElement::GetPaletteIcon() const
```

Возвращает результат FAppStyle::GetBrush с аргументами "Icons.Blueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–510

```
509 Возвращает FAppStyle::GetBrush("Icons.Blueprint")
```

<a id="sym-585416"></a>

## FPCGEditorGraphSchemaAction_NewSubgraphElement::PerformAction

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 512 · function

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewSubgraphElement::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 512–553

```
514 Объявляет — UPCGEditorGraph* EditorGraph = Cast<UPCGEditorGraph>(ParentGraph);
515 Если (!EditorGraph)
517   Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid EditorGraph")
518   Возвращает nullptr
521 Объявляет — UPCGGraph* PCGGraph = EditorGraph->GetPCGGraph();
522 Если (!PCGGraph)
524   Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid PCGGraph")
525   Возвращает nullptr
528 Объявляет — UPCGGraphInterface* Graph = CastChecked<UPCGGraphInterface>(SubgraphObjectPath.TryLoad());
529 Если (!Graph)
531   Вызывает UE_LOGF(LogPCGEditor, Error, "Could not load Graph")
532   Возвращает nullptr
536 Объявляет — const FPCGDeferNodeReconstructScope DisableReconstruct(FromPin);
539 Вызывает PCGGraph->PrimeGraphCompilationCache()
540 Объявляет — bool bCreateLoop = false;
542 Если (Behavior != EPCGEditorNewPCGGraphBehavior::Normal)
544   Записывает в bCreateLoop значение (Behavior == EPCGEditorNewPCGGraphBehavior::LoopNode)
546 Иначе
548   Объявляет — FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
549   Записывает в bCreateLoop значение ModifierKeys.IsAltDown()
552 Возвращает MakeGraphNode(EditorGraph, FromPin, Graph, FDeprecateSlateVector2D(Location), bSelectNewNode, bCreateLoop)
```

<a id="sym-585417"></a>

## FPCGEditorGraphSchemaAction_NewSubgraphElement::MakeGraphNodesOrContextualMenu

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 555 · function

```
void FPCGEditorGraphSchemaAction_NewSubgraphElement::MakeGraphNodesOrContextualMenu(const TSharedRef<class SWidget> & InPanel,const FVector2D & InScreenPosition,UEdGraph * InGraph,const TArray<FSoftObjectPath> & InGraphPaths,const TArray<FVector2D> & InLocations,bool bInSelectNewNodes)
```

AST · строки 555–622

```
557 Объявляет — UPCGEditorGraph* EditorGraph = Cast<UPCGEditorGraph>(InGraph);
559 Если (!EditorGraph)
561   Завершает вызов без значения
564 Объявляет — TArray<UPCGGraphInterface*> Graph;
565 Объявляет — TArray<FVector2D> GraphLocations;
566 Вызывает check(InGraphPaths.Num() == InLocations.Num())
568 Цикл — for (int32 PathIndex = 0; PathIndex < InGraphPaths.Num(); ++PathIndex)
570   Объявляет — const FSoftObjectPath& GraphPath = InGraphPaths[PathIndex];
571   Если (UPCGGraphInterface* LoadedGraph = Cast<UPCGGraphInterface>(GraphPath.TryLoad()))
573     Вызывает Graph.Add(LoadedGraph)
574     Вызывает GraphLocations.Add(InLocations[PathIndex])
578 Объявляет — FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
579 Объявляет — const bool bModifiedKeysActive = ModifierKeys.IsControlDown() || ModifierKeys.IsAltDown();
581 Если (bModifiedKeysActive)
583   Вызывает MakeGraphNodes(EditorGraph, Graph, GraphLocations, bInSelectNewNodes, ModifierKeys.IsAltDown())
585 Иначе
585   Если (!Graph.IsEmpty())
587     Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
588     Объявляет — const FText GraphTextName = ((Graph.Num() == 1) ? Graph[0]->GetDisplayName() : LOCTEXT("MultipleGraphs", "Multiple Graphs"));
590     Вызывает MenuBuilder.BeginSection("GraphDroppedOn", GraphTextName)
592     Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("CreateSubgraphNode", "Create {0} Subgraph Node"), GraphTextName), FText::Format(LOCTEXT("CreateSubgraphToolTip", "Creates a subgraph for Graph asset {0} \n(Ctrl-drop to automatically create a subgraph node)"), GraphTextName), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FPCGEditorGraphSchemaAction_NewSubgraphElement::MakeGraphNodes, EditorGraph, Graph, GraphLocations, bInSelectNewNodes, false) ) )
601     Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("CreateLoopNode", "Create {0} Loop Node"), GraphTextName), FText::Format(LOCTEXT("CreateLoopNodeToolTip", "Creates a loop node for Graph asset {0}\n(Alt-drop to automatically create a loop node)"), GraphTextName), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&FPCGEditorGraphSchemaAction_NewSubgraphElement::MakeGraphNodes, EditorGraph, Graph, GraphLocations, bInSelectNewNodes, true) ) )
610     Объявляет — TSharedRef<SWidget> PanelWidget = InPanel;
612     Вызывает FSlateApplication::Get().PushMenu( PanelWidget, FWidgetPath(), MenuBuilder.MakeWidget(), InScreenPosition, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
620     Вызывает MenuBuilder.EndSection()
```

<a id="sym-585418"></a>

## FPCGEditorGraphSchemaAction_NewSubgraphElement::MakeGraphNodes

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 624 · function

```
void FPCGEditorGraphSchemaAction_NewSubgraphElement::MakeGraphNodes(UPCGEditorGraph * InEditorGraph,TArray<UPCGGraphInterface * > InGraph,TArray<FVector2D> InGraphLocations,bool bInSelectNewNodes,bool bInCreateLoop)
```

AST · строки 624–631

```
626 Вызывает check(InGraph.Num() == InGraphLocations.Num())
627 Цикл — for (int32 GraphIndex = 0; GraphIndex < InGraph.Num(); ++GraphIndex)
629   Вызывает FPCGEditorGraphSchemaAction_NewSubgraphElement::MakeGraphNode(InEditorGraph, nullptr, InGraph[GraphIndex], InGraphLocations[GraphIndex], bInSelectNewNodes, bInCreateLoop)
```

<a id="sym-585419"></a>

## FPCGEditorGraphSchemaAction_NewSubgraphElement::MakeGraphNode

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 633 · function

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewSubgraphElement::MakeGraphNode(UPCGEditorGraph * InEditorGraph,UEdGraphPin * InFromPin,UPCGGraphInterface * InGraph,const FVector2D & InLocation,bool bInSelectNewNode,bool bInCreateLoop)
```

AST · строки 633–694

```
635 Если (!InEditorGraph || !InGraph)
637   Возвращает nullptr
640 Объявляет — UPCGGraph* PCGGraph = InEditorGraph->GetPCGGraph();
641 Если (!PCGGraph)
643   Возвращает nullptr
647 Объявляет — const FPCGDeferNodeReconstructScope DisableReconstruct(InFromPin);
649 Объявляет — const FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorNewSubgraphElement", "PCG Editor: New Subgraph Element"), nullptr);
650 Вызывает InEditorGraph->Modify()
652 Объявляет — UPCGSettings* DefaultNodeSettings = nullptr;
653 Объявляет — UPCGNode* NewPCGNode = nullptr;
655 Если (!bInCreateLoop)
657   Объявляет — const UPCGEditorGraphSchema* PCGSchema = CastChecked<UPCGEditorGraphSchema>(InEditorGraph->GetSchema());
659   Записывает в NewPCGNode значение PCGGraph->AddNodeOfType(PCGSchema->GetSubgraphSettingsClass(), DefaultNodeSettings)
660   Объявляет — UPCGBaseSubgraphSettings* DefaultSubgraphSettings = CastChecked<UPCGBaseSubgraphSettings>(DefaultNodeSettings);
661   Вызывает DefaultSubgraphSettings->SetSubgraph(InGraph)
663 Иначе
665   Записывает в NewPCGNode значение PCGGraph->AddNodeOfType(UPCGLoopSettings::StaticClass(), DefaultNodeSettings)
666   Объявляет — UPCGLoopSettings* DefaultLoopSettings = CastChecked<UPCGLoopSettings>(DefaultNodeSettings);
667   Вызывает DefaultLoopSettings->SetSubgraph(InGraph)
670 Если (!NewPCGNode)
672   Вызывает UE_LOGF(LogPCGEditor, Error, "Unable to create node")
673   Возвращает nullptr
676 Вызывает NewPCGNode->UpdateAfterSettingsChangeDuringCreation()
678 Объявляет — FGraphNodeCreator<UPCGEditorGraphNode> NodeCreator(*InEditorGraph);
679 Объявляет — UPCGEditorGraphNode* NewNode = NodeCreator.CreateUserInvokedNode(bInSelectNewNode);
680 Вызывает NewNode->Construct(NewPCGNode)
681 Записывает в NewNode->NodePosX значение InLocation.X
682 Записывает в NewNode->NodePosY значение InLocation.Y
683 Вызывает NodeCreator.Finalize()
685 Записывает в NewPCGNode->PositionX значение InLocation.X
686 Записывает в NewPCGNode->PositionY значение InLocation.Y
688 Если (InFromPin)
690   Вызывает NewNode->AutowireNewNode(InFromPin)
693 Возвращает NewNode
```

<a id="sym-585420"></a>

## FPCGEditorGraphSchemaAction_NewComment::PerformAction

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 696 · function

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewComment::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 696–732

```
698 Объявляет — UPCGEditorGraph* EditorGraph = Cast<UPCGEditorGraph>(ParentGraph);
699 Если (!EditorGraph)
701   Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid EditorGraph")
702   Возвращает nullptr
705 Объявляет — UPCGGraph* PCGGraph = EditorGraph->GetPCGGraph();
706 Если (!PCGGraph)
708   Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid PCGGraph")
709   Возвращает nullptr
712 Объявляет — UPCGEditorGraphNodeComment* CommentTemplate = NewObject<UPCGEditorGraphNodeComment>();
714 Объявляет — TSharedPtr<SGraphEditor> GraphEditorPtr = SGraphEditor::FindGraphEditorForGraph(ParentGraph);
716 Объявляет — FVector2f SpawnLocation = Location;
717 Объявляет — FSlateRect Bounds;
718 Если (GraphEditorPtr && GraphEditorPtr->GetBoundsForSelectedNodes(Bounds, 50.0f))
720   Вызывает CommentTemplate->SetBounds(Bounds)
721   Записывает в SpawnLocation.X значение CommentTemplate->NodePosX
722   Записывает в SpawnLocation.Y значение CommentTemplate->NodePosY
725 Объявляет — const FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorGraphSchemaAction_NewComment", "PCG Editor: New Comment"), nullptr);
726 Вызывает EditorGraph->Modify()
727 Вызывает PCGGraph->Modify()
729 Объявляет — UPCGEditorGraphNodeComment* NewNode = FEdGraphSchemaAction_NewNode::SpawnNodeFromTemplate<UPCGEditorGraphNodeComment>(ParentGraph, CommentTemplate, SpawnLocation, bSelectNewNode);
731 Возвращает NewNode
```

<a id="sym-585421"></a>

## FPCGEditorGraphSchemaAction_NewReroute::PerformAction

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 734 · function

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewReroute::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 734–778

```
736 Объявляет — UPCGEditorGraph* EditorGraph = Cast<UPCGEditorGraph>(ParentGraph);
737 Если (!EditorGraph)
739   Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid EditorGraph")
740   Возвращает nullptr
743 Объявляет — UPCGGraph* PCGGraph = EditorGraph->GetPCGGraph();
744 Если (!PCGGraph)
746   Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid PCGGraph")
747   Возвращает nullptr
751 Объявляет — const FPCGDeferNodeReconstructScope DisableReconstruct(FromPin);
754 Вызывает PCGGraph->PrimeGraphCompilationCache()
756 Объявляет — const FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorNewReroute", "PCG Editor: New Reroute Node"), nullptr);
757 Вызывает EditorGraph->Modify()
759 Объявляет — UPCGSettings* DefaultNodeSettings = nullptr;
760 Объявляет — UPCGNode* NewPCGNode = PCGGraph->AddNodeOfType(UPCGRerouteSettings::StaticClass(), DefaultNodeSettings);
762 Объявляет — FGraphNodeCreator<UPCGEditorGraphNodeReroute> NodeCreator(*EditorGraph);
763 Объявляет — UPCGEditorGraphNodeReroute* NewNode = NodeCreator.CreateUserInvokedNode(bSelectNewNode);
764 Вызывает NewNode->Construct(NewPCGNode)
765 Записывает в NewNode->NodePosX значение Location.X
766 Записывает в NewNode->NodePosY значение Location.Y
767 Вызывает NodeCreator.Finalize()
769 Записывает в NewPCGNode->PositionX значение Location.X
770 Записывает в NewPCGNode->PositionY значение Location.Y
772 Если (FromPin)
774   Вызывает NewNode->AutowireNewNode(FromPin)
777 Возвращает NewNode
```

<a id="sym-585422"></a>

## FPCGEditorGraphSchemaAction_NewNamedRerouteUsage::PerformAction

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 780 · function

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewNamedRerouteUsage::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST с фрагментами · строки 780–848

```
782 Вызывает check(DeclarationNode)
784 Объявляет — UPCGEditorGraph* EditorGraph = Cast<UPCGEditorGraph>(ParentGraph);
785 Если (!EditorGraph)
787   Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid EditorGraph")
788   Возвращает nullptr
791 Объявляет — UPCGGraph* PCGGraph = EditorGraph->GetPCGGraph();
792 Если (!PCGGraph)
794   Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid PCGGraph")
795   Возвращает nullptr
798 Объявляет — const FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorNewNamedRerouteUsage", "PCG Editor: New Named Reroute Node Usage"), nullptr);
799 Вызывает EditorGraph->Modify()
802 Вызывает PCGGraph->PrimeGraphCompilationCache()
804 Вызывает PCGGraph->DisableNotificationsForEditor()
806 Операция — ON_SCOPE_EXIT { PCGGraph->EnableNotificationsForEditor(); }
811 Объявляет — UPCGNamedRerouteDeclarationSettings* Declaration = CastChecked<UPCGNamedRerouteDeclarationSettings>(DeclarationNode->GetSettings());
813 Объявляет — UPCGSettings* DefaultNodeSettings = nullptr;
814 Объявляет — UPCGNode* NewPCGNode = PCGGraph->AddNodeOfType(UPCGNamedRerouteUsageSettings::StaticClass(), DefaultNodeSettings);
816 Если (!NewPCGNode || !DefaultNodeSettings)
818   Вызывает UE_LOGF(LogPCGEditor, Error, "Failed creating named reroute node.")
819   Возвращает nullptr
822 Вызывает NewPCGNode->UpdateAfterSettingsChangeDuringCreation()
824 Записывает в CastChecked<UPCGNamedRerouteUsageSettings>(DefaultNodeSettings)->Declaration значение Declaration
825 Вызывает NewPCGNode->SetNodeTitle(DeclarationNode->NodeTitle, /*bApplySanitization=*/false)
826 Записывает в NewPCGNode->NodeTitleColor значение DeclarationNode->NodeTitleColor
829 Вызывает PCGGraph->AddEdge(const_cast<UPCGNode*>(DeclarationNode.Get()), PCGNamedRerouteConstants::InvisiblePinLabel, NewPCGNode, PCGPinConstants::DefaultInputLabel)
831 Объявляет — FGraphNodeCreator<UPCGEditorGraphNodeNamedRerouteUsage> NodeCreator(*EditorGraph);
832 Объявляет — UPCGEditorGraphNodeNamedRerouteUsage* NewNode = NodeCreator.CreateUserInvokedNode(bSelectNewNode);
833 Вызывает NewNode->Construct(NewPCGNode)
834 Записывает в NewNode->NodePosX значение Location.X
835 Записывает в NewNode->NodePosY значение Location.Y
836 Вызывает NodeCreator.Finalize()
838 Записывает в NewPCGNode->PositionX значение Location.X
839 Записывает в NewPCGNode->PositionY значение Location.Y
842 Если (FromPin)
844   Вызывает NewNode->AutowireNewNode(FromPin)
847 Возвращает NewNode
```

<a id="sym-585423"></a>

## FPCGEditorGraphSchemaAction_NewNamedRerouteDeclaration::PerformAction

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGEditorGraphSchemaActions.cpp, строка 850 · function

```
UEdGraphNode * FPCGEditorGraphSchemaAction_NewNamedRerouteDeclaration::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 850–908

```
852 Объявляет — UPCGEditorGraph* EditorGraph = Cast<UPCGEditorGraph>(ParentGraph);
853 Если (!EditorGraph)
855   Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid EditorGraph")
856   Возвращает nullptr
859 Объявляет — UPCGGraph* PCGGraph = EditorGraph->GetPCGGraph();
860 Если (!PCGGraph)
862   Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid PCGGraph")
863   Возвращает nullptr
867 Объявляет — const FPCGDeferNodeReconstructScope DisableReconstruct(FromPin);
870 Вызывает PCGGraph->PrimeGraphCompilationCache()
872 Объявляет — const FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorNewNamedRerouteDeclaration", "PCG Editor: New Named Reroute Node Declaration"), nullptr);
873 Вызывает EditorGraph->Modify()
875 Объявляет — UPCGSettings* DefaultNodeSettings = nullptr;
876 Объявляет — UPCGNode* NewPCGNode = PCGGraph->AddNodeOfType(UPCGNamedRerouteDeclarationSettings::StaticClass(), DefaultNodeSettings);
878 Если (!NewPCGNode || !DefaultNodeSettings)
880   Вызывает UE_LOGF(LogPCGEditor, Error, "Failed creating named reroute node.")
881   Возвращает nullptr
884 Вызывает NewPCGNode->UpdateAfterSettingsChangeDuringCreation()
886 Объявляет — FGraphNodeCreator<UPCGEditorGraphNodeNamedRerouteDeclaration> NodeCreator(*EditorGraph);
887 Объявляет — UPCGEditorGraphNodeNamedRerouteDeclaration* NewNode = NodeCreator.CreateUserInvokedNode(bSelectNewNode);
888 Вызывает NewNode->Construct(NewPCGNode)
889 Записывает в NewNode->NodePosX значение Location.X
890 Записывает в NewNode->NodePosY значение Location.Y
891 Вызывает NodeCreator.Finalize()
893 Записывает в NewPCGNode->PositionX значение Location.X
894 Записывает в NewPCGNode->PositionY значение Location.Y
896 Объявляет — UPCGNode* FromNode = nullptr;
898 Если (FromPin)
900   Записывает в FromNode значение CastChecked<UPCGEditorGraphNodeBase>(FromPin->GetOwningNode())->GetPCGNode()
901   Вызывает NewNode->AutowireNewNode(FromPin)
904 Объявляет — const FString NewName = NewNode->GenerateNodeName(FromNode, FromPin ? FromPin->PinName : NAME_None);
905 Вызывает NewNode->OnRenameNode(NewName)
907 Возвращает NewNode
```

<a id="sym-585424"></a>

## UPCGGraphParametersSchema::SupportsPinTypeContainer

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGGraphParametersSchema.cpp, строка 9 · function

```
bool UPCGGraphParametersSchema::SupportsPinTypeContainer(TWeakPtr<const FEdGraphSchemaAction> SchemaAction,const FEdGraphPinType & PinType,const EPinContainerType & ContainerType) const
```

AST · строки 9–12

```
11 Возвращает ContainerType == EPinContainerType::None || ContainerType == EPinContainerType::Array || ContainerType == EPinContainerType::Set
```

<a id="sym-585425"></a>

## UPCGGraphParametersSchema::GetHierarchyRoot

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGGraphParametersSchema.cpp, строка 14 · function

```
UPropertyBagHierarchyRoot * UPCGGraphParametersSchema::GetHierarchyRoot(const TArray<UObject * > & ObjectsWithProperty) const
```

AST · строки 14–27

```
16 Если (ObjectsWithProperty.Num() != 1)
18   Возвращает nullptr
21 Если (UPCGGraphInterface* PCGGraphInterface = Cast<UPCGGraphInterface>(ObjectsWithProperty[0]))
23   Возвращает Cast<UPropertyBagHierarchyRoot>(PCGGraphInterface->GetUserParameterHierarchyRoot())
26 Возвращает nullptr
```

<a id="sym-585426"></a>

## UPCGGraphParametersSchema::GetHierarchyPropertyMetaDataTypes

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGGraphParametersSchema.cpp, строка 29 · function

```
TArray<UScriptStruct * > UPCGGraphParametersSchema::GetHierarchyPropertyMetaDataTypes(const FPropertyBagPropertyDesc & Desc) const
```

Возвращает результат Super::GetHierarchyPropertyMetaDataTypes с аргументами Desc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает Super::GetHierarchyPropertyMetaDataTypes(Desc)
```

<a id="sym-585427"></a>

## UPCGGraphParametersSchema::GetHierarchyCategoryType

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGGraphParametersSchema.cpp, строка 34 · function

```
TSubclassOf<UPropertyBagHierarchyCategory> UPCGGraphParametersSchema::GetHierarchyCategoryType() const
```

Возвращает результат UPCGPropertyBagHierarchyCategory::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает UPCGPropertyBagHierarchyCategory::StaticClass()
```

<a id="sym-585428"></a>

## UPCGGraphParametersSchema::GetHierarchySectionType

Plugins/PCG/Source/PCGEditor/Private/Schema/PCGGraphParametersSchema.cpp, строка 39 · function

```
TSubclassOf<UPropertyBagHierarchySection> UPCGGraphParametersSchema::GetHierarchySectionType() const
```

Возвращает результат UPCGPropertyBagHierarchySection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает UPCGPropertyBagHierarchySection::StaticClass()
```

<a id="sym-585429"></a>

## UPCGNativeSettingsClassTemplate::UPCGNativeSettingsClassTemplate

Plugins/PCG/Source/PCGEditor/Private/Templates/PCGClassTemplate.cpp, строка 10 · function

```
UPCGNativeSettingsClassTemplate::UPCGNativeSettingsClassTemplate(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–15

```
11 Инициализирует — : UPluginClassTemplate(ObjectInitializer)
13 Записывает в PluginName значение TEXT("PCG")
14 Вызывает SetGeneratedBaseClass(UPCGSettings::StaticClass())
```

<a id="sym-585430"></a>

## UPCGNativeSettingsClassTemplate::GetFilename

Plugins/PCG/Source/PCGEditor/Private/Templates/PCGClassTemplate.cpp, строка 17 · function

```
FString UPCGNativeSettingsClassTemplate::GetFilename() const
```

Возвращает результат TEXT с аргументами "PCGTemplateSettings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает TEXT("PCGTemplateSettings")
```

<a id="sym-585431"></a>

## UPCGNativeNodeClassTemplate::UPCGNativeNodeClassTemplate

Plugins/PCG/Source/PCGEditor/Private/Templates/PCGClassTemplate.cpp, строка 22 · function

```
UPCGNativeNodeClassTemplate::UPCGNativeNodeClassTemplate(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–27

```
23 Инициализирует — : UPluginClassTemplate(ObjectInitializer)
25 Записывает в PluginName значение TEXT("PCG")
26 Вызывает SetGeneratedBaseClass(UPCGNode::StaticClass())
```

<a id="sym-585432"></a>

## UPCGNativeNodeClassTemplate::GetFilename

Plugins/PCG/Source/PCGEditor/Private/Templates/PCGClassTemplate.cpp, строка 29 · function

```
FString UPCGNativeNodeClassTemplate::GetFilename() const
```

Возвращает результат TEXT с аргументами "PCGTemplateSettings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает TEXT("PCGTemplateSettings")
```

<a id="sym-585433"></a>

## UPCGNativeSettingsClassTemplate::GetFilename

Plugins/PCG/Source/PCGEditor/Private/Templates/PCGClassTemplate.h, строка 18 · prototype

```
FString UPCGNativeSettingsClassTemplate::GetFilename() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585430)

<a id="sym-585434"></a>

## UPCGNativeNodeClassTemplate::GetFilename

Plugins/PCG/Source/PCGEditor/Private/Templates/PCGClassTemplate.h, строка 27 · prototype

```
FString UPCGNativeNodeClassTemplate::GetFilename() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585432)

<a id="sym-585435"></a>

## PCGComponentFoundInRegistry::RunTest

Plugins/PCG/Source/PCGEditor/Private/Tests/Display/PCGComponentFoundInRegistry.cpp, строка 12 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (PCGComponentFoundInRegistry,FPCGTestBaseClass,"Plugins.PCG.Display.PCGComponentFoundInRegistry",PCGTestsCommon::TestFlags)bool PCGComponentFoundInRegistry::RunTest(const FString & Parameters)
```

AST · строки 12–33

```
15 Объявляет — FComponentTypeRegistry& Registry = FComponentTypeRegistry::Get();
17 Объявляет — TArray<FComponentClassComboEntryPtr>* ComponentClassList = nullptr;
19 Вызывает Registry.SubscribeToComponentList(ComponentClassList)
21 Если (ComponentClassList != nullptr)
23   Объявляет — const bool bFoundPCGComponent = ComponentClassList->ContainsByPredicate([](const FComponentClassComboEntryPtr& Entry) -> bool { return Entry->GetComponentClass() == UPCGComponent::StaticClass(); });
29   Вызывает TestTrue(TEXT("UPCGComponent not found in component list"), bFoundPCGComponent)
32 Возвращает true
```

<a id="sym-585436"></a>

## PCGComponentFoundInRegistry::RunTest::__anonb002a98a0102

Plugins/PCG/Source/PCGEditor/Private/Tests/Display/PCGComponentFoundInRegistry.cpp, строка 23 · function

```
bool PCGComponentFoundInRegistry::RunTest::__anonb002a98a0102(const FComponentClassComboEntryPtr& Entry)
```

Лямбда AST · строки 23–27

```
23 Захват лямбды — []
25 Возвращает Entry->GetComponentClass() == UPCGComponent::StaticClass()
```

<a id="sym-585437"></a>

## FPCGComponentInNewPCGVolumes::RunTest

Plugins/PCG/Source/PCGEditor/Private/Tests/Display/PCGComponentInNewPCGVolumes.cpp, строка 17 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FPCGComponentInNewPCGVolumes,FPCGTestBaseClass,"Plugins.PCG.Display.PCGComponentInNewPCGVolumes",PCGTestsCommon::TestFlags)bool FPCGComponentInNewPCGVolumes::RunTest(const FString & Parameters)
```

AST · строки 17–67

```
19 Вызывает UTEST_NOT_NULL(TEXT("Failed to get editor!"), GEditor)
21 Вызывает check(GEditor)
24 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
25 Вызывает UTEST_NOT_NULL(TEXT("Failed to get editor world context!"), World)
28 Вызывает check(World)
30 Объявляет — TSubclassOf<APCGVolume> PCGVolumeClass = APCGVolume::StaticClass();
31 Объявляет — UActorFactory* PCGVolumeFactory = GEditor->FindActorFactoryForActorClass(PCGVolumeClass);
33 Вызывает UTEST_NOT_NULL(TEXT("Failed to find PCGVolume actor factory."), PCGVolumeFactory)
34 Вызывает check(PCGVolumeFactory)
36 Объявляет — APCGVolume* VolumeActor = nullptr;
38 Если (GCurrentLevelEditingViewportClient)
40   Объявляет — FTransform ActorTransform;
41   Записывает в VolumeActor значение Cast<APCGVolume>(GEditor->UseActorFactory(PCGVolumeFactory, FAssetData(PCGVolumeClass), &ActorTransform))
44 Вызывает UTEST_NOT_NULL(TEXT("Failed to add PCGVolume actor."), VolumeActor)
46 Вызывает check(VolumeActor)
48 Вызывает VolumeActor->SetFlags(RF_Transient)
50 Объявляет — UPCGComponent* PCGComponent = VolumeActor->FindComponentByClass<UPCGComponent>();
51 Вызывает UTEST_NOT_NULL(TEXT("PCGVolume actor does not contain a PCGComponent!"), PCGComponent)
53 Вызывает check(PCGComponent)
55 Вызывает PCGComponent->ClearPCGLink(APCGVolume::StaticClass())
60 Вызывает GEditor->SelectNone(/*bNoteSelectionChange=*/false, /*bDeselectBSPSurfs=*/true)
63 Объявляет — const bool bSuccessful = World->DestroyActor(VolumeActor);
64 Вызывает TestTrue(TEXT("References to PCGVolume component could not be cleaned"), bSuccessful)
66 Возвращает true
```

<a id="sym-585438"></a>

## FPCGGraphExposedInContentMenuTest::RunTest

Plugins/PCG/Source/PCGEditor/Private/Tests/Display/PCGGrapthAssetIsExposedInContetBrowser.cpp, строка 12 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FPCGGraphExposedInContentMenuTest,FPCGTestBaseClass,"Plugins.PCG.Display.PCGGraphExposedInContentMenuTest",PCGTestsCommon::TestFlags)bool FPCGGraphExposedInContentMenuTest::RunTest(const FString & Parameters)
```

AST · строки 12–33

```
14 Объявляет — const FName NAME_AssetTools = "AssetTools";
15 Объявляет — bool pcgGraphFound = false;
17 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(NAME_AssetTools);
20 Объявляет — TArray<UFactory*> Factories = AssetToolsModule.Get().GetNewAssetFactories();
21 Перебор — for (UFactory* Factory : Factories)
23   Если (Factory->GetDisplayName().ToString().Contains("PCG Graph"))
25     Записывает в pcgGraphFound значение true
26     Выходит из ближайшего цикла или switch — break;
30 Вызывает TestTrue(TEXT("PCG Graph not found in content browser"), pcgGraphFound)
32 Возвращает true
```

<a id="sym-585439"></a>

## FPCGVolumeExposedInCreationMenu::RunTest

Plugins/PCG/Source/PCGEditor/Private/Tests/Display/PCGVolumeExposedInCreationMenu.cpp, строка 10 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FPCGVolumeExposedInCreationMenu,FPCGTestBaseClass,"Plugins.PCG.Display.PCGVolumeExposedInCreationMenu",PCGTestsCommon::TestFlags)bool FPCGVolumeExposedInCreationMenu::RunTest(const FString & Parameters)
```

AST · строки 10–27

```
13 Объявляет — const IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
15 Объявляет — const FName PlacementModeCategoryHandle = TEXT("Volumes");
16 Объявляет — FString PCGDisplayVolumeName = TEXT("PCG Volume");
17 Объявляет — TArray<TSharedPtr<FPlaceableItem>> OutItems;
20 Вызывает PlacementModeModule.GetItemsForCategory(PlacementModeCategoryHandle, OutItems)
21 Объявляет — bool VolumeCategoryFound = OutItems.ContainsByPredicate([&PCGDisplayVolumeName](const TSharedPtr<FPlaceableItem>& Item) { return Item->DisplayName.ToString().Contains(PCGDisplayVolumeName); });
25 Вызывает TestTrue(TEXT("PCGVolume is not found in Create Menu"), VolumeCategoryFound)
26 Возвращает true
```

<a id="sym-585440"></a>

## FPCGVolumeExposedInCreationMenu::RunTest::__anon4c1a355c0102

Plugins/PCG/Source/PCGEditor/Private/Tests/Display/PCGVolumeExposedInCreationMenu.cpp, строка 21 · function

```
FPCGVolumeExposedInCreationMenu::RunTest::__anon4c1a355c0102(const TSharedPtr<FPlaceableItem>& Item)
```

Лямбда AST · строки 21–23

```
21 Захват лямбды — [&PCGDisplayVolumeName]
22 Возвращает Item->DisplayName.ToString().Contains(PCGDisplayVolumeName)
```

<a id="sym-585441"></a>

## UE::PCGEditor::CreatePCGViewportSubmenu

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/PCGEditorViewportToolbarSections.cpp, строка 15 · function

```
FToolMenuEntry UE::PCGEditor::CreatePCGViewportSubmenu()
```

AST · строки 15–35

```
17 Возвращает FToolMenuEntry::InitDynamicEntry(TEXT("PCGMenu"), FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { FToolMenuEntry& Entry = Section.AddSubMenu( /*Name=*/TEXT("PCGSubmenu"), /*Label=*/FText::GetEmpty(), /*Tooltip=*/FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* Submenu) { // Add action buttons to this section. //FToolMenuSection& ActionsSection = Submenu->FindOrAddSection(TEXT("PCGActionsSection"), LOCTEXT("PCGActionsSectionLabel", "Actions")); // Add preference toggles to this section. FToolMenuSection& PreferencesSection = Submenu->FindOrAddSection(TEXT("PCGPreferencesSection"), LOCTEXT("PCGPreferencesSectionLabel", "Preferences")); PreferencesSection.AddMenuEntry(FPCGEditorCommands::Get().AutoFocusViewport); }), /*bInOpenSubMenuOnClick=*/false, FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.EditorIcon")); }))
```

<a id="sym-585442"></a>

## UE::PCGEditor::CreatePCGViewportSubmenu::__anon9f14da620102

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/PCGEditorViewportToolbarSections.cpp, строка 18 · function

```
UE::PCGEditor::CreatePCGViewportSubmenu::__anon9f14da620102(FToolMenuSection& Section)
```

Лямбда AST · строки 18–34

```
17 Захват лямбды — []
19 Объявляет — FToolMenuEntry& Entry = Section.AddSubMenu( /*Name=*/TEXT("PCGSubmenu"), /*Label=*/FText::GetEmpty(), /*Tooltip=*/FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* Submenu) { // Add action buttons to this section. //FToolMenuSection& ActionsSection = Submenu->FindOrAddSection(TEXT("PCGActionsSection"), LOCTEXT("PCGActionsSectionLabel", "Actions")); // Add preference toggles to this section. FToolMenuSection& PreferencesSection = Submenu->FindOrAddSection(TEXT("PCGPreferencesSection"), LOCTEXT("PCGPreferencesSectionLabel", "Preferences")); PreferencesSection.AddMenuEntry(FPCGEditorCommands::Get().AutoFocusViewport); }), /*bInOpenSubMenuOnClick=*/false, FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.EditorIcon"));
```

<a id="sym-585443"></a>

## UE::PCGEditor::CreatePCGViewportSubmenu::__anon9f14da620102::__anon9f14da620202

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/PCGEditorViewportToolbarSections.cpp, строка 24 · function

```
UE::PCGEditor::CreatePCGViewportSubmenu::__anon9f14da620102::__anon9f14da620202(UToolMenu* Submenu)
```

Лямбда AST · строки 24–31

```
23 Захват лямбды — []
29 Объявляет — FToolMenuSection& PreferencesSection = Submenu->FindOrAddSection(TEXT("PCGPreferencesSection"), LOCTEXT("PCGPreferencesSectionLabel", "Preferences"));
30 Вызывает PreferencesSection.AddMenuEntry(FPCGEditorCommands::Get().AutoFocusViewport)
```

<a id="sym-585444"></a>

## FPCGEditorViewportClient::FPCGEditorViewportClient

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 32 · prototype

```
FPCGEditorViewportClient::FPCGEditorViewportClient(FEditorModeTools * InModeTools,const TSharedRef<SPCGEditorViewport> & InAssetEditorViewport)
```

[Разбор связанной реализации](symbols-0586.md#sym-585450)

<a id="sym-585445"></a>

## FPCGEditorViewportClient::InputKey

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 35 · prototype

```
bool FPCGEditorViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0586.md#sym-585451)

Комментарий исходника

```
~ Begin FViewportClient Interface
```

<a id="sym-585446"></a>

## FPCGEditorViewportClient::InputAxis

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 36 · prototype

```
bool FPCGEditorViewportClient::InputAxis(const FInputKeyEventArgs & Args)
```

[Разбор связанной реализации](symbols-0586.md#sym-585452)

<a id="sym-585447"></a>

## FPCGEditorViewportClient::GetBackgroundColor

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 40 · prototype

```
FLinearColor FPCGEditorViewportClient::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585453)

Комментарий исходника

```
~ Begin FEditorViewportClient Interface
```

<a id="sym-585448"></a>

## FPCGEditorViewportClient::Tick

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 41 · prototype

```
void FPCGEditorViewportClient::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0586.md#sym-585454)

<a id="sym-585449"></a>

## FPCGEditorViewportClient::Reset

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 44 · prototype

```
void FPCGEditorViewportClient::Reset()
```

[Разбор связанной реализации](symbols-0586.md#sym-585455)

<a id="sym-585450"></a>

## FPCGEditorViewportClient::FPCGEditorViewportClient

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 47 · function

```
FPCGEditorViewportClient::FPCGEditorViewportClient(FEditorModeTools * InModeTools,const TSharedRef<SPCGEditorViewport> & InAssetEditorViewport)
```

AST · строки 47–79

```
48 Инициализирует — : FEditorViewportClient(InModeTools, InAssetEditorViewport->GetAdvancedPreviewScene(), StaticCastSharedRef<SEditorViewport>(InAssetEditorViewport))
50 Вызывает check(PreviewScene)
52 Если (UWorld* World = PreviewScene->GetWorld(); World != nullptr && GWorld != nullptr && GWorld->Scene != nullptr)
54   Вызывает World->ShaderPlatformChanged(GWorld->Scene->GetShaderPlatform())
57 Записывает в bUsesDrawHelper значение true
60 Записывает в DrawHelper.bDrawPivot значение false
61 Записывает в DrawHelper.bDrawWorldBox значение false
62 Записывает в DrawHelper.bDrawKillZ значение false
63 Записывает в DrawHelper.bDrawGrid значение true
64 Записывает в DrawHelper.GridColorAxis значение FColor(80, 80, 80)
65 Записывает в DrawHelper.GridColorMajor значение FColor(72, 72, 72)
66 Записывает в DrawHelper.GridColorMinor значение FColor(64, 64, 64)
67 Записывает в DrawHelper.PerspectiveGridSize значение static_cast<float>(HALF_WORLD_MAX1)
69 Вызывает EngineShowFlags.DisableAdvancedFeatures()
70 Вызывает EngineShowFlags.SetSnap(0)
71 Вызывает EngineShowFlags.SetSeparateTranslucency(true)
73 Объявляет — FAdvancedPreviewScene* AdvancedPreviewScene = static_cast<FAdvancedPreviewScene*>(PreviewScene);
74 Вызывает check(AdvancedPreviewScene)
76 Вызывает AdvancedPreviewScene->SetFloorVisibility(false)
78 Вызывает Reset()
```

<a id="sym-585451"></a>

## FPCGEditorViewportClient::InputKey

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 81 · function

```
bool FPCGEditorViewportClient::InputKey(const FInputKeyEventArgs & Args)
```

AST · строки 81–91

```
83 Объявляет — FAdvancedPreviewScene* AdvancedPreviewScene = static_cast<FAdvancedPreviewScene*>(PreviewScene);
84 Вызывает check(AdvancedPreviewScene)
86 Объявляет — bool bHandled = FEditorViewportClient::InputKey(Args);
87 Обновляет bHandled операцией |= с InputTakeScreenshot(Args.Viewport, Args.Key, Args.Event)
88 Обновляет bHandled операцией |= с AdvancedPreviewScene->HandleInputKey(Args)
90 Возвращает bHandled
```

<a id="sym-585452"></a>

## FPCGEditorViewportClient::InputAxis

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 93 · function

```
bool FPCGEditorViewportClient::InputAxis(const FInputKeyEventArgs & Args)
```

AST · строки 93–115

```
95 Объявляет — FAdvancedPreviewScene* AdvancedPreviewScene = static_cast<FAdvancedPreviewScene*>(PreviewScene);
96 Вызывает check(AdvancedPreviewScene)
98 Объявляет — bool bResult = true;
100 Если (!bDisableInput)
102   Записывает в bResult значение AdvancedPreviewScene->HandleViewportInput(Args.Viewport, Args.InputDevice, Args.Key, Args.AmountDepressed, Args.DeltaTime, Args.NumSamples, Args.IsGamepad())
104   Если (bResult)
106     Вызывает Invalidate()
108   Иначе
110     Записывает в bResult значение FEditorViewportClient::InputAxis(Args)
114 Возвращает bResult
```

<a id="sym-585453"></a>

## FPCGEditorViewportClient::GetBackgroundColor

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 117 · function

```
FLinearColor FPCGEditorViewportClient::GetBackgroundColor() const
```

AST · строки 117–120

```
119 Возвращает ensure(PreviewScene) ? PreviewScene->GetBackgroundColor() : FColor(64, 64, 64)
```

<a id="sym-585454"></a>

## FPCGEditorViewportClient::Tick

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 122 · function

```
void FPCGEditorViewportClient::Tick(float DeltaSeconds)
```

AST · строки 122–130

```
124 Вызывает FEditorViewportClient::Tick(DeltaSeconds)
126 Если (!GIntraFrameDebuggingGameThread && ensure(PreviewScene && PreviewScene->GetWorld()))
128   Вызывает PreviewScene->GetWorld()->Tick(LEVELTICK_All, DeltaSeconds)
```

<a id="sym-585455"></a>

## FPCGEditorViewportClient::Reset

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 132 · function

```
void FPCGEditorViewportClient::Reset()
```

AST · строки 132–139

```
134 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGEditorViewportClient::Reset)
136 Вызывает SetViewportType(ELevelViewportType::LVT_Perspective)
138 Вызывает Invalidate()
```

<a id="sym-585456"></a>

## SPCGEditorViewport::SPCGEditorViewport

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 141 · function

```
SPCGEditorViewport::SPCGEditorViewport()
```

AST · строки 141–144

```
142 Инициализирует — : AdvancedPreviewScene(MakeShareable(new FAdvancedPreviewScene(FPreviewScene::ConstructionValues())))
143 Пустое тело функции.
```

<a id="sym-585457"></a>

## SPCGEditorViewport::~SPCGEditorViewport

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 146 · function

```
SPCGEditorViewport::~SPCGEditorViewport()
```

Передаёт управление ReleaseManagedResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает ReleaseManagedResources()
```

<a id="sym-585458"></a>

## SPCGEditorViewport::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 151 · function

```
void SPCGEditorViewport::Construct(const FArguments & InArgs)
```

AST · строки 151–158

```
153 Записывает в ModeTools значение InArgs._ModeTools
155 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments())
157 Вызывает UE::AdvancedPreviewScene::BindDefaultOnSettingsChangedHandler(AdvancedPreviewScene, EditorViewportClient)
```

<a id="sym-585459"></a>

## SPCGEditorViewport::GetViewportWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 160 · function

```
TSharedRef<class SEditorViewport> SPCGEditorViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает SharedThis(this)
```

<a id="sym-585460"></a>

## SPCGEditorViewport::GetExtenders

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 165 · function

```
TSharedPtr<FExtender> SPCGEditorViewport::GetExtenders() const
```

Возвращает результат MakeShareable с аргументами new FExtender. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает MakeShareable(new FExtender)
```

<a id="sym-585461"></a>

## SPCGEditorViewport::SetupScene

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 170 · function

```
void SPCGEditorViewport::SetupScene(const TArray<UObject * > & InResources,const FPCGSetupSceneFunc & SetupFunc)
```

AST · строки 170–217

```
172 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPCGEditorViewport::SetupScene)
174 Вызывает check(EditorViewportClient.IsValid())
175 Вызывает check(AdvancedPreviewScene.IsValid())
177 Вызывает ResetScene()
179 Если (SetupFunc.IsSet())
181   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPCGEditorViewport::SetupSceneCallback)
183   Объявляет — FPCGSceneSetupParams SceneSetupParams;
184   Записывает в SceneSetupParams.Scene значение AdvancedPreviewScene.Get()
185   Записывает в SceneSetupParams.EditorViewportClient значение EditorViewportClient.Get()
186   Записывает в SceneSetupParams.Resources значение InResources
188   Вызывает SetupFunc(SceneSetupParams)
190   Записывает в ManagedResources значение MoveTemp(SceneSetupParams.ManagedResources)
191   Записывает в FocusBounds значение MoveTemp(SceneSetupParams.FocusBounds)
192   Записывает в FocusOrthoZoom значение SceneSetupParams.FocusOrthoZoom
194   Если (DynamicToolbarSlot.IsValid() && SceneSetupParams.ViewportToolbarWidget.IsValid())
196     Вызывает DynamicToolbarSlot->SetContent(SceneSetupParams.ViewportToolbarWidget.ToSharedRef())
199   Если (bPendingViewportReset)
201     Если (SceneSetupParams.PreferredViewportType.IsSet())
203       Вызывает EditorViewportClient->SetViewportType(SceneSetupParams.PreferredViewportType.GetValue())
205     Если (IsAutoFocusViewportChecked())
207       Вызывает OnFocusViewportToSelection()
210     Записывает в bPendingViewportReset значение false
213   Вызывает EditorViewportClient->Invalidate()
216 Вызывает OnSetupScene()
```

<a id="sym-585462"></a>

## SPCGEditorViewport::OnNewNodeInspected

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 219 · function

```
void SPCGEditorViewport::OnNewNodeInspected()
```

Выполняет присваивание bPendingViewportReset из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 219–222

```
221 Записывает в bPendingViewportReset значение true
```

<a id="sym-585463"></a>

## SPCGEditorViewport::ResetScene

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 224 · function

```
void SPCGEditorViewport::ResetScene()
```

AST · строки 224–260

```
226 Вызывает check(EditorViewportClient.IsValid())
227 Вызывает check(AdvancedPreviewScene.IsValid())
229 Вызывает EditorViewportClient->Invalidate()
231 Если (FPreviewSceneProfile* Profile = AdvancedPreviewScene->GetCurrentProfile())
233   Вызывает Profile->SetShowFlags(EditorViewportClient->EngineShowFlags)
236 Перебор — for (TObjectPtr<UObject> ManagedResource : ManagedResources)
238   Если (UActorComponent* ActorComponent = Cast<UActorComponent>(ManagedResource))
240     Вызывает AdvancedPreviewScene->RemoveComponent(ActorComponent)
244 Вызывает ReleaseManagedResources()
246 Если (DynamicToolbarSlot.IsValid())
248   Вызывает DynamicToolbarSlot->SetContent(SNullWidget::NullWidget)
251 Записывает в FocusBounds значение FBoxSphereBounds(EForceInit::ForceInit)
252 Вызывает FocusOrthoZoom.Reset()
254 Если (IsAutoFocusViewportChecked())
256   Вызывает OnFocusViewportToSelection()
259 Вызывает OnResetScene()
```

<a id="sym-585464"></a>

## SPCGEditorViewport::MakeEditorViewportClient

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 262 · function

```
TSharedRef<FEditorViewportClient> SPCGEditorViewport::MakeEditorViewportClient()
```

AST · строки 262–277

```
264 Записывает в EditorViewportClient значение MakeShareable(new FPCGEditorViewportClient(ModeTools, SharedThis(this)))
265 Вызывает EditorViewportClient->SetViewLocation(PCGEditorViewportConstants::DefaultViewLocation)
266 Вызывает EditorViewportClient->SetViewRotation(PCGEditorViewportConstants::DefaultViewRotation)
267 Вызывает EditorViewportClient->SetViewLocationForOrbiting(PCGEditorViewportConstants::DefaultViewLocation, PCGEditorViewportConstants::DefaultOrbitDistance)
268 Записывает в EditorViewportClient->bSetListenerPosition значение false
269 Вызывает EditorViewportClient->EngineShowFlags.EnableAdvancedFeatures()
270 Вызывает EditorViewportClient->EngineShowFlags.SetGrid(false)
271 Вызывает EditorViewportClient->EngineShowFlags.SetLighting(true)
272 Вызывает EditorViewportClient->EngineShowFlags.SetIndirectLightingCache(true)
273 Вызывает EditorViewportClient->EngineShowFlags.SetPostProcessing(true)
274 Вызывает EditorViewportClient->Invalidate()
276 Возвращает EditorViewportClient.ToSharedRef()
```

<a id="sym-585465"></a>

## SPCGEditorViewport::BuildViewportToolbar

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 279 · function

```
TSharedPtr<SWidget> SPCGEditorViewport::BuildViewportToolbar()
```

AST · строки 279–328

```
281 Вызывает check(AdvancedPreviewScene.IsValid())
283 Объявляет — const FName ToolbarName = "PCG.ViewportToolbar";
285 Если (!UToolMenus::Get()->IsMenuRegistered(ToolbarName))
287   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(ToolbarName, /*Parent=*/NAME_None, EMultiBoxType::SlimHorizontalToolBar);
288   Записывает в Menu->StyleName значение "ViewportToolbar"
289   Вызывает Menu->AddSection("Left")
291   Объявляет — FToolMenuSection& RightSection = Menu->AddSection("Right");
292   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
293   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateCameraSubmenu(UE::UnrealEd::FViewportCameraMenuOptions().ShowAll()))
294   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateViewModesSubmenu())
295   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateDefaultShowSubmenu())
296   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateAssetViewerProfileSubmenu())
297   Вызывает UE::AdvancedPreviewScene::Menus::ExtendAdvancedPreviewSceneSettings( "PCG.ViewportToolbar.AssetViewerProfile", UE::AdvancedPreviewScene::Menus::FSettingsOptions() )
302   Вызывает RightSection.AddEntry(UE::PCGEditor::CreatePCGViewportSubmenu())
305 Объявляет — FToolMenuContext Context;
307 Вызывает Context.AppendCommandList(AdvancedPreviewScene->GetCommandList())
308 Вызывает Context.AppendCommandList(GetCommandList())
309 Вызывает Context.AddExtender(GetExtenders())
310 Вызывает Context.AddObject(UE::UnrealEd::CreateViewportToolbarDefaultContext(GetViewportWidget()))
313 Объявляет — const TSharedRef<SWidget> GeneratedMenu = UToolMenus::Get()->GenerateWidget(ToolbarName, Context);
315 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SAssignNew(DynamicToolbarSlot, SBox) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ GeneratedMenu ]
```

<a id="sym-585466"></a>

## SPCGEditorViewport::CreatePreviewProfileController

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 330 · function

```
TSharedPtr<IPreviewProfileController> SPCGEditorViewport::CreatePreviewProfileController()
```

AST · строки 330–333

```
332 Возвращает MakeShared<FPreviewProfileController>()
```

<a id="sym-585467"></a>

## SPCGEditorViewport::BindCommands

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 335 · function

```
void SPCGEditorViewport::BindCommands()
```

AST · строки 335–346

```
337 Вызывает SAssetEditorViewport::BindCommands()
339 Объявляет — const FPCGEditorCommands& Commands = FPCGEditorCommands::Get();
341 Вызывает CommandList->MapAction( Commands.AutoFocusViewport, FExecuteAction::CreateSP(this, &SPCGEditorViewport::ToggleAutoFocusViewport), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SPCGEditorViewport::IsAutoFocusViewportChecked))
```

<a id="sym-585468"></a>

## SPCGEditorViewport::OnFocusViewportToSelection

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 348 · function

```
void SPCGEditorViewport::OnFocusViewportToSelection()
```

AST · строки 348–363

```
350 Вызывает check(EditorViewportClient.IsValid())
352 Если (FocusBounds != FBoxSphereBounds(EForceInit::ForceInit))
355   Объявляет — const FBoxSphereBounds ExpandedFocusBounds = FocusBounds.ExpandBy(FocusBounds.SphereRadius * 0.1f);
356   Вызывает EditorViewportClient->FocusViewportOnBox(ExpandedFocusBounds.GetBox())
358   Если (FocusOrthoZoom.IsSet() && EditorViewportClient->IsOrtho())
360     Вызывает EditorViewportClient->SetOrthoZoom(FocusOrthoZoom.GetValue())
```

<a id="sym-585469"></a>

## SPCGEditorViewport::ReleaseManagedResources

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 365 · function

```
void SPCGEditorViewport::ReleaseManagedResources()
```

Передаёт управление ManagedResources.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 365–368

```
367 Вызывает ManagedResources.Empty()
```

<a id="sym-585470"></a>

## SPCGEditorViewport::AddReferencedObjects

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 370 · function

```
void SPCGEditorViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами ManagedResources. Сам вызов записан как отдельная инструкция.

AST · строки 370–373

```
372 Вызывает Collector.AddReferencedObjects(ManagedResources)
```

<a id="sym-585471"></a>

## SPCGEditorViewport::ToggleAutoFocusViewport

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 375 · function

```
void SPCGEditorViewport::ToggleAutoFocusViewport()
```

AST · строки 375–379

```
377 Объявляет — UPCGEditorSettings* PCGEditorSettings = GetMutableDefault<UPCGEditorSettings>();
378 Записывает в PCGEditorSettings->bAutoFocusViewport значение !PCGEditorSettings->bAutoFocusViewport
```

<a id="sym-585472"></a>

## SPCGEditorViewport::IsAutoFocusViewportChecked

Plugins/PCG/Source/PCGEditor/Private/Widgets/AssetEditorViewport/SPCGEditorViewport.cpp, строка 381 · function

```
bool SPCGEditorViewport::IsAutoFocusViewportChecked() const
```

AST · строки 381–384

```
383 Возвращает GetDefault<UPCGEditorSettings>()->bAutoFocusViewport
```

<a id="sym-585473"></a>

## PCGCodeEditorHelpers::GetFontSize

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 31 · function

```
int32 PCGCodeEditorHelpers::GetFontSize()
```

AST · строки 31–34

```
33 Возвращает GetDefault<UPCGEditorSettings>()->CodeEditorFontSize
```

<a id="sym-585474"></a>

## PCGCodeEditorHelpers::SetFontSize

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 36 · function

```
void PCGCodeEditorHelpers::SetFontSize(int32 InValue,bool bSaveConfig)
```

AST · строки 36–48

```
38 Объявляет — UPCGEditorSettings* Settings = GetMutableDefault<UPCGEditorSettings>();
39 Объявляет — const int32 Clamped = FMath::Clamp(InValue, MinFontSize, MaxFontSize);
40 Если (Settings->CodeEditorFontSize != Clamped)
42   Записывает в Settings->CodeEditorFontSize значение Clamped
43   Если (bSaveConfig)
45     Вызывает Settings->SaveConfig()
```

<a id="sym-585475"></a>

## PCGCodeEditorHelpers::BuildFontSizeRow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 50 · function

```
TSharedRef<SWidget> PCGCodeEditorHelpers::BuildFontSizeRow()
```

AST · строки 50–112

```
52 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("PCGCodeEditor_FontSize_Label", "Font Size:")) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(SBox) .WidthOverride(60.0f) [ SNew(SSpinBox<int32>) .MinValue(MinFontSize) .MaxValue(MaxFontSize) .MinSliderValue(MinFontSize) .MaxSliderValue(MaxFontSize) .Value_Lambda(&GetFontSize) .OnValueChanged_Lambda([](int32 NewValue) { SetFontSize(NewValue, /*bSaveConfig=*/false); }) .OnValueCommitted_Lambda([](int32 NewValue, ETextCommit::Type) { SetFontSize(NewValue, /*bSaveConfig=*/true); }) .ToolTipText(LOCTEXT("PCGCodeEditor_FontSize_SpinnerTooltip", "Adjust the code editor font size. Persisted to PCG editor preferences on commit.")) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8.0f, 0.0f, 2.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([]() { SetFontSize(GetFontSize() - 1, /*bSaveConfig=*/true); return FReply::Handled(); }) .ToolTipText(LOCTEXT("PCGCodeEditor_ZoomOut_Tooltip", "Decrease code editor font size")) .ContentPadding(2.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Minus")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([]() { SetFontSize(GetFontSize() + 1, /*bSaveConfig=*/true); return FReply::Handled(); }) .ToolTipText(LOCTEXT("PCGCodeEditor_ZoomIn_Tooltip", "Increase code editor font size")) .ContentPadding(2.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-585476"></a>

## PCGCodeEditorHelpers::BuildFontSizeRow::__anon507c2dff0102

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 75 · function

```
PCGCodeEditorHelpers::BuildFontSizeRow::__anon507c2dff0102(int32 NewValue)
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — []
75 Вызывает SetFontSize(NewValue, /*bSaveConfig=*/false)
```

<a id="sym-585477"></a>

## PCGCodeEditorHelpers::BuildFontSizeRow::__anon507c2dff0202

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 76 · function

```
PCGCodeEditorHelpers::BuildFontSizeRow::__anon507c2dff0202(int32 NewValue, ETextCommit::Type)
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — []
76 Вызывает SetFontSize(NewValue, /*bSaveConfig=*/true)
```

<a id="sym-585478"></a>

## PCGCodeEditorHelpers::BuildFontSizeRow::__anon507c2dff0302

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 87 · function

```
PCGCodeEditorHelpers::BuildFontSizeRow::__anon507c2dff0302()
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — []
87 Вызывает SetFontSize(GetFontSize() - 1, /*bSaveConfig=*/true)
87 Возвращает FReply::Handled()
```

<a id="sym-585479"></a>

## PCGCodeEditorHelpers::BuildFontSizeRow::__anon507c2dff0402

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 103 · function

```
PCGCodeEditorHelpers::BuildFontSizeRow::__anon507c2dff0402()
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — []
103 Вызывает SetFontSize(GetFontSize() + 1, /*bSaveConfig=*/true)
103 Возвращает FReply::Handled()
```

<a id="sym-585480"></a>

## PCGCodeEditorHelpers::BuildMenuContent

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 114 · function

```
TSharedRef<SWidget> PCGCodeEditorHelpers::BuildMenuContent()
```

AST · строки 114–121

```
116 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/false, /*InCommandList=*/nullptr);
117 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("PCGCodeEditor_Menu_Section", "Code Editor"))
118 Вызывает MenuBuilder.AddWidget(BuildFontSizeRow(), FText::GetEmpty(), /*bNoIndent=*/true)
119 Вызывает MenuBuilder.EndSection()
120 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-585481"></a>

## SPCGCodeEditor::SPCGCodeEditor

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 124 · function

```
SPCGCodeEditor::SPCGCodeEditor()
```

AST · строки 124–128

```
125 Инициализирует — : SyntaxHighlighterDeclarations(FPCGHLSLSyntaxHighlighter::Create()) , SyntaxHighlighterText(FPCGHLSLSyntaxHighlighter::Create())
127 Пустое тело функции.
```

<a id="sym-585482"></a>

## SPCGCodeEditor::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 130 · function

```
void SPCGCodeEditor::Construct(const FArguments & InArgs)
```

AST · строки 130–210

```
132 Объявляет — SExpandableArea::FArguments ExpandableAreaArgs;
133 Вызывает ExpandableAreaArgs.AreaTitleFont(FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle"))
135 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(2.0f) [ MakeMenuButton() ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SSplitter) .Orientation(Orient_Vertical) .PhysicalSplitterHandleSize(4.0f) .HitDetectionSplitterHandleSize(6.0f) +SSplitter::Slot() .Value(1.0) .SizeRule(this, &SPCGCodeEditor::GetDeclarationsSectionSizeRule) [ SAssignNew(DeclarationsExpandableArea, SExpandableArea) = ExpandableAreaArgs .AreaTitle(LOCTEXT("PCGCodeEditor_Declarations_Title", "Declarations (Read-Only)")) .InitiallyCollapsed(true) .AllowAnimatedTransition(false) .BodyContent() [ SAssignNew(DeclarationsTextBox, SPCGCodeEditorTextBox) .Text(this, &SPCGCodeEditor::GetDeclarationsText) .IsReadOnly(true) .Marshaller(SyntaxHighlighterDeclarations) ] ] +SSplitter::Slot() .Value(1.0) .SizeRule(this, &SPCGCodeEditor::GetFunctionsSectionSizeRule) [ SAssignNew(FunctionsExpandableArea, SExpandableArea) = ExpandableAreaArgs .AreaTitle(LOCTEXT("PCGCodeEditor_Functions_Title", "Functions")) .InitiallyCollapsed(true) .AllowAnimatedTransition(false) .BodyContent() [ SAssignNew(FunctionsTextBox, SPCGCodeEditorTextBox) .Text(this, &SPCGCodeEditor::GetFunctionsText) .IsReadOnly(this, &SPCGCodeEditor::IsReadOnly) .Marshaller(SyntaxHighlighterDeclarations) .OnTextChanged(this, &SPCGCodeEditor::OnFunctionsTextChanged) .OnTextCommitted(this, &SPCGCodeEditor::OnFunctionsTextCommitted) .OnTextChangesApplied(this, &SPCGCodeEditor::OnFunctionsTextChangesApplied) ] ] +SSplitter::Slot() .Value(1.0) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ ConstructNonExpandableHeaderWidget(ExpandableAreaArgs.AreaTitle(LOCTEXT("PCGCodeEditor_Text_Title", "Source"))) ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(SourceTextBox, SPCGCodeEditorTextBox) .Text(this, &SPCGCodeEditor::GetSourceText) .IsReadOnly(this, &SPCGCodeEditor::IsReadOnly) .Marshaller(SyntaxHighlighterText) .OnTextChanged(this, &SPCGCodeEditor::OnSourceTextChanged) .OnTextCommitted(this, &SPCGCodeEditor::OnSourceTextCommitted) .OnTextChangesApplied(this, &SPCGCodeEditor::OnSourceTextChangesApplied) ] ] ] ]
```

<a id="sym-585483"></a>

## SPCGCodeEditor::SetTextProviderObject

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 212 · function

```
void SPCGCodeEditor::SetTextProviderObject(UObject * InProviderObject)
```

AST · строки 212–225

```
214 Записывает в TextProviderObject значение InProviderObject
216 Вызывает FunctionsTextBox->SetTextProviderObject(InProviderObject)
217 Вызывает SourceTextBox->SetTextProviderObject(InProviderObject)
219 Записывает в FunctionsText значение GetFunctionsText()
220 Записывает в SourceText значение GetSourceText()
222 Вызывает SyntaxHighlighterText->ClearCompilerMessages()
224 Вызывает Refresh()
```

<a id="sym-585484"></a>

## SPCGCodeEditor::Refresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 227 · function

```
void SPCGCodeEditor::Refresh()
```

AST · строки 227–231

```
229 Вызывает DeclarationsTextBox->Refresh()
230 Вызывает SourceTextBox->Refresh()
```

<a id="sym-585485"></a>

## SPCGCodeEditor::GetDeclarationsSectionSizeRule

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 233 · function

```
SSplitter::ESizeRule SPCGCodeEditor::GetDeclarationsSectionSizeRule() const
```

AST · строки 233–243

```
235 Объявляет — SSplitter::ESizeRule SizeRule = SSplitter::ESizeRule::FractionOfParent;
237 Если (ensure(DeclarationsExpandableArea.IsValid()))
239   Записывает в SizeRule значение DeclarationsExpandableArea->IsExpanded() ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent
242 Возвращает SizeRule
```

<a id="sym-585486"></a>

## SPCGCodeEditor::GetFunctionsSectionSizeRule

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 245 · function

```
SSplitter::ESizeRule SPCGCodeEditor::GetFunctionsSectionSizeRule() const
```

AST · строки 245–255

```
247 Объявляет — SSplitter::ESizeRule SizeRule = SSplitter::ESizeRule::FractionOfParent;
249 Если (ensure(FunctionsExpandableArea.IsValid()))
251   Записывает в SizeRule значение FunctionsExpandableArea->IsExpanded() ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent
254 Возвращает SizeRule
```

<a id="sym-585487"></a>

## SPCGCodeEditor::GetTextProviderInterface

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 257 · function

```
IPCGCodeEditorTextProvider * SPCGCodeEditor::GetTextProviderInterface() const
```

AST · строки 257–260

```
259 Возвращает Cast<IPCGCodeEditorTextProvider>(TextProviderObject)
```

<a id="sym-585488"></a>

## SPCGCodeEditor::GetDeclarationsText

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 262 · function

```
FText SPCGCodeEditor::GetDeclarationsText() const
```

AST · строки 262–270

```
264 Если (GetTextProviderInterface())
266   Возвращает FText::FromString(GetTextProviderInterface()->GetDeclarationsText())
269 Возвращает FText::GetEmpty()
```

<a id="sym-585489"></a>

## SPCGCodeEditor::GetFunctionsText

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 272 · function

```
FText SPCGCodeEditor::GetFunctionsText() const
```

AST · строки 272–280

```
274 Если (GetTextProviderInterface())
276   Возвращает FText::FromString(GetTextProviderInterface()->GetFunctionsText())
279 Возвращает FText::GetEmpty()
```

<a id="sym-585490"></a>

## SPCGCodeEditor::GetSourceText

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 282 · function

```
FText SPCGCodeEditor::GetSourceText() const
```

AST · строки 282–290

```
284 Если (GetTextProviderInterface())
286   Возвращает FText::FromString(GetTextProviderInterface()->GetSourceText())
289 Возвращает FText::GetEmpty()
```

<a id="sym-585491"></a>

## SPCGCodeEditor::IsReadOnly

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 292 · function

```
bool SPCGCodeEditor::IsReadOnly() const
```

AST · строки 292–300

```
294 Если (IPCGCodeEditorTextProvider* Provider = Cast<IPCGCodeEditorTextProvider>(TextProviderObject))
296   Возвращает Provider->IsReadOnly()
299 Возвращает false
```

<a id="sym-585492"></a>

## SPCGCodeEditor::OnFunctionsTextChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 302 · function

```
void SPCGCodeEditor::OnFunctionsTextChanged(const FText & InText)
```

AST · строки 302–308

```
305 Вызывает SyntaxHighlighterText->ClearCompilerMessages()
307 Записывает в FunctionsText значение InText
```

<a id="sym-585493"></a>

## SPCGCodeEditor::OnSourceTextChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 310 · function

```
void SPCGCodeEditor::OnSourceTextChanged(const FText & InText)
```

AST · строки 310–316

```
313 Вызывает SyntaxHighlighterText->ClearCompilerMessages()
315 Записывает в SourceText значение InText
```

<a id="sym-585494"></a>

## SPCGCodeEditor::OnFunctionsTextCommitted

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 318 · function

```
void SPCGCodeEditor::OnFunctionsTextCommitted(const FText & InText,ETextCommit::Type InCommitInfo)
```

AST · строки 318–322

```
320 Записывает в FunctionsText значение InText
321 Вызывает SetFunctionsText()
```

<a id="sym-585495"></a>

## SPCGCodeEditor::OnSourceTextCommitted

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 324 · function

```
void SPCGCodeEditor::OnSourceTextCommitted(const FText & InText,ETextCommit::Type InCommitInfo)
```

AST · строки 324–328

```
326 Записывает в SourceText значение InText
327 Вызывает SetSourceText()
```

<a id="sym-585496"></a>

## SPCGCodeEditor::OnFunctionsTextChangesApplied

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 330 · function

```
void SPCGCodeEditor::OnFunctionsTextChangesApplied() const
```

Передаёт управление SetFunctionsText без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 330–333

```
332 Вызывает SetFunctionsText()
```

<a id="sym-585497"></a>

## SPCGCodeEditor::OnSourceTextChangesApplied

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 335 · function

```
void SPCGCodeEditor::OnSourceTextChangesApplied() const
```

Передаёт управление SetSourceText без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 335–338

```
337 Вызывает SetSourceText()
```

<a id="sym-585498"></a>

## SPCGCodeEditor::SetFunctionsText

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 340 · function

```
void SPCGCodeEditor::SetFunctionsText() const
```

AST · строки 340–351

```
342 Если (IPCGCodeEditorTextProvider* Provider = GetTextProviderInterface())
344   Объявляет — const FString FunctionsString = FunctionsText.ToString();
346   Если (!FunctionsString.Equals(Provider->GetFunctionsText(), ESearchCase::CaseSensitive))
348     Вызывает Provider->SetFunctionsText(FunctionsString)
```

<a id="sym-585499"></a>

## SPCGCodeEditor::SetSourceText

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 353 · function

```
void SPCGCodeEditor::SetSourceText() const
```

AST · строки 353–364

```
355 Если (IPCGCodeEditorTextProvider* Provider = GetTextProviderInterface())
357   Объявляет — const FString SourceString = SourceText.ToString();
359   Если (!SourceString.Equals(Provider->GetSourceText(), ESearchCase::CaseSensitive))
361     Вызывает Provider->SetSourceText(SourceString)
```

<a id="sym-585500"></a>

## SPCGCodeEditor::OnDiagnosticsUpdated

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 366 · function

```
void SPCGCodeEditor::OnDiagnosticsUpdated(const FPCGCompilerDiagnostics & InDiagnostics) const
```

Передаёт управление SyntaxHighlighterText->SetCompilerMessages с аргументами InDiagnostics. Сам вызов записан как отдельная инструкция.

AST · строки 366–369

```
368 Вызывает SyntaxHighlighterText->SetCompilerMessages(InDiagnostics)
```

<a id="sym-585501"></a>

## SPCGCodeEditor::MakeMenuButton

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 371 · function

```
TSharedRef<SWidget> SPCGCodeEditor::MakeMenuButton()
```

AST · строки 371–386

```
373 Возвращает SNew(SComboButton) .HasDownArrow(false) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(0.0f) .ToolTipText(LOCTEXT("PCGCodeEditor_MenuButton_Tooltip", "Code editor display options.")) .OnGetMenuContent_Static(&PCGCodeEditorHelpers::BuildMenuContent) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("DetailsView.ViewOptions")) .ColorAndOpacity(FSlateColor::UseForeground()) ]
```

<a id="sym-585502"></a>

## SPCGCodeEditor::ConstructNonExpandableHeaderWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.cpp, строка 388 · function

```
TSharedRef<SWidget> SPCGCodeEditor::ConstructNonExpandableHeaderWidget(const SExpandableArea::FArguments & InArgs) const
```

AST · строки 388–419

```
390 Возвращает SNew(SBorder) .BorderImage(FStyleDefaults::GetNoBrush()) .BorderBackgroundColor(FLinearColor::Transparent) .Padding(0.0f) [ SNew(SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .ContentPadding(InArgs._HeaderPadding) .ForegroundColor(FSlateColor::UseForeground()) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(InArgs._AreaTitlePadding) .VAlign(VAlign_Center) [ SNew(SSpacer) .Size(InArgs._Style->CollapsedImage.GetImageSize()) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InArgs._AreaTitle) .Font(InArgs._AreaTitleFont) ] ] ]
```

<a id="sym-585503"></a>

## SPCGCodeEditor::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 22 · function

```
SPCGCodeEditor::SLATE_BEGIN_ARGS(SPCGCodeEditor)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-585504"></a>

## SPCGCodeEditor::SPCGCodeEditor

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 25 · prototype

```
SLATE_END_ARGS () SPCGCodeEditor::SPCGCodeEditor()
```

Реализация для этой записи пока не установлена.

<a id="sym-585505"></a>

## SPCGCodeEditor::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 27 · prototype

```
void SPCGCodeEditor::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0586.md#sym-585482)

<a id="sym-585506"></a>

## SPCGCodeEditor::SetTextProviderObject

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 29 · prototype

```
void SPCGCodeEditor::SetTextProviderObject(UObject * InProviderObject)
```

[Разбор связанной реализации](symbols-0586.md#sym-585483)

<a id="sym-585507"></a>

## SPCGCodeEditor::GetTextProviderObject

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 30 · function

```
const UObject * SPCGCodeEditor::GetTextProviderObject() const
```

AST · строки 30–30

```
30 Возвращает TextProviderObject.IsValid() ? TextProviderObject.Get() : nullptr
```

<a id="sym-585508"></a>

## SPCGCodeEditor::OnDiagnosticsUpdated

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 32 · prototype

```
void SPCGCodeEditor::OnDiagnosticsUpdated(const FPCGCompilerDiagnostics & InDiagnostics) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585500)

<a id="sym-585509"></a>

## SPCGCodeEditor::MakeMenuButton

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 34 · prototype

```
TSharedRef<SWidget> SPCGCodeEditor::MakeMenuButton()
```

[Разбор связанной реализации](symbols-0586.md#sym-585501)

<a id="sym-585510"></a>

## SPCGCodeEditor::Refresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 37 · prototype

```
void SPCGCodeEditor::Refresh()
```

[Разбор связанной реализации](symbols-0586.md#sym-585484)

<a id="sym-585511"></a>

## SPCGCodeEditor::GetDeclarationsSectionSizeRule

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 39 · prototype

```
SSplitter::ESizeRule SPCGCodeEditor::GetDeclarationsSectionSizeRule() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585485)

<a id="sym-585512"></a>

## SPCGCodeEditor::GetFunctionsSectionSizeRule

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 40 · prototype

```
SSplitter::ESizeRule SPCGCodeEditor::GetFunctionsSectionSizeRule() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585486)

<a id="sym-585513"></a>

## SPCGCodeEditor::GetTextProviderInterface

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 41 · prototype

```
IPCGCodeEditorTextProvider * SPCGCodeEditor::GetTextProviderInterface() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585487)

<a id="sym-585514"></a>

## SPCGCodeEditor::GetDeclarationsText

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 43 · prototype

```
FText SPCGCodeEditor::GetDeclarationsText() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585488)

<a id="sym-585515"></a>

## SPCGCodeEditor::GetFunctionsText

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 44 · prototype

```
FText SPCGCodeEditor::GetFunctionsText() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585489)

<a id="sym-585516"></a>

## SPCGCodeEditor::GetSourceText

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 45 · prototype

```
FText SPCGCodeEditor::GetSourceText() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585490)

<a id="sym-585517"></a>

## SPCGCodeEditor::IsReadOnly

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 47 · prototype

```
bool SPCGCodeEditor::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585491)

<a id="sym-585518"></a>

## SPCGCodeEditor::OnFunctionsTextChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 49 · prototype

```
void SPCGCodeEditor::OnFunctionsTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0586.md#sym-585492)

<a id="sym-585519"></a>

## SPCGCodeEditor::OnSourceTextChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 50 · prototype

```
void SPCGCodeEditor::OnSourceTextChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0586.md#sym-585493)

<a id="sym-585520"></a>

## SPCGCodeEditor::OnFunctionsTextCommitted

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 52 · prototype

```
void SPCGCodeEditor::OnFunctionsTextCommitted(const FText & InText,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-0586.md#sym-585494)

<a id="sym-585521"></a>

## SPCGCodeEditor::OnSourceTextCommitted

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 53 · prototype

```
void SPCGCodeEditor::OnSourceTextCommitted(const FText & InText,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-0586.md#sym-585495)

<a id="sym-585522"></a>

## SPCGCodeEditor::OnFunctionsTextChangesApplied

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 55 · prototype

```
void SPCGCodeEditor::OnFunctionsTextChangesApplied() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585496)

<a id="sym-585523"></a>

## SPCGCodeEditor::OnSourceTextChangesApplied

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 56 · prototype

```
void SPCGCodeEditor::OnSourceTextChangesApplied() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585497)

<a id="sym-585524"></a>

## SPCGCodeEditor::SetFunctionsText

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 58 · prototype

```
void SPCGCodeEditor::SetFunctionsText() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585498)

<a id="sym-585525"></a>

## SPCGCodeEditor::SetSourceText

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 59 · prototype

```
void SPCGCodeEditor::SetSourceText() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585499)

<a id="sym-585526"></a>

## SPCGCodeEditor::ConstructNonExpandableHeaderWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditor.h, строка 61 · prototype

```
TSharedRef<SWidget> SPCGCodeEditor::ConstructNonExpandableHeaderWidget(const SExpandableArea::FArguments & InArgs) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585502)

<a id="sym-585527"></a>

## GetNumSpacesAtStartOfLine

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 20 · function

```
int32 GetNumSpacesAtStartOfLine(const FString & InLine)
```

AST · строки 20–34

```
22 Объявляет — int32 NumSpaces = 0;
23 Перебор — for (const TCHAR Char : InLine)
25   Если ((Char != TEXT(' ')))
27     Выходит из ближайшего цикла или switch — break;
30   Операция — NumSpaces++
33 Возвращает NumSpaces
```

<a id="sym-585528"></a>

## IsOpenBrace

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 36 · function

```
bool IsOpenBrace(const TCHAR & InCharacter)
```

AST · строки 36–39

```
38 Возвращает (InCharacter == TEXT('{') || InCharacter == TEXT('[') || InCharacter == TEXT('('))
```

<a id="sym-585529"></a>

## IsCloseBrace

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 41 · function

```
bool IsCloseBrace(const TCHAR & InCharacter)
```

AST · строки 41–44

```
43 Возвращает (InCharacter == TEXT('}') || InCharacter == TEXT(']') || InCharacter == TEXT(')'))
```

<a id="sym-585530"></a>

## GetMatchedCloseBrace

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 46 · function

```
TCHAR GetMatchedCloseBrace(const TCHAR & InCharacter)
```

AST · строки 46–50

```
48 Возвращает InCharacter == TEXT('{') ? TEXT('}') : (InCharacter == TEXT('[') ? TEXT(']') : TEXT(')'))
```

<a id="sym-585531"></a>

## IsWhiteSpace

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 52 · function

```
bool IsWhiteSpace(const TCHAR & InCharacter)
```

AST · строки 52–55

```
54 Возвращает InCharacter == TEXT(' ') || InCharacter == TEXT('\r') || InCharacter == TEXT('\n')
```

<a id="sym-585532"></a>

## FPCGCodeEditorTextBoxCommands::FPCGCodeEditorTextBoxCommands

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 57 · function

```
FPCGCodeEditorTextBoxCommands::FPCGCodeEditorTextBoxCommands()
```

AST · строки 57–65

```
58 Инициализирует — : TCommands<FPCGCodeEditorTextBoxCommands>( "PCGShaderTextEditorDocumentTextBox", // Context name for fast lookup NSLOCTEXT("Contexts", "PCGShaderTextEditorDocumentTextBox", "PCG HLSL Source Editor Document TextBox"), // Localized context name for display NAME_None, FAppStyle::GetAppStyleSetName() )
64 Пустое тело функции.
```

<a id="sym-585533"></a>

## FPCGCodeEditorTextBoxCommands::RegisterCommands

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 67 · function

```
void FPCGCodeEditorTextBoxCommands::RegisterCommands()
```

AST · строки 67–76

```
69 Вызывает UI_COMMAND(ApplyChanges, "Apply Changes", "Apply Changes", EUserInterfaceActionType::Button, FInputChord(EKeys::Enter, EModifierKey::Alt))
71 Вызывает UI_COMMAND(Search, "Search", "Search for a String", EUserInterfaceActionType::Button, FInputChord(EKeys::F, EModifierKey::Control))
72 Вызывает UI_COMMAND(NextOccurrence, "Next Occurrence", "Go to Next Occurrence", EUserInterfaceActionType::Button, FInputChord(EKeys::F3, EModifierKey::None))
73 Вызывает UI_COMMAND(PreviousOccurrence, "Previous Occurrence", "Go to Previous Occurrence", EUserInterfaceActionType::Button, FInputChord(EKeys::F3, EModifierKey::Shift))
75 Вызывает UI_COMMAND(ToggleComment, "Toggle Comment", "Comment/Uncomment selected lines", EUserInterfaceActionType::Button, FInputChord(EKeys::Slash, EModifierKey::Control))
```

<a id="sym-585534"></a>

## SPCGCodeEditorTextBox::SPCGCodeEditorTextBox

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 78 · function

```
SPCGCodeEditorTextBox::SPCGCodeEditorTextBox()
```

AST · строки 78–83

```
79 Инициализирует — : bIsSearchBarHidden(true) , TopLevelCommandList(MakeShared<FUICommandList>()) , TextCommandList(MakeShared<FUICommandList>())
82 Пустое тело функции.
```

<a id="sym-585535"></a>

## SPCGCodeEditorTextBox::~SPCGCodeEditorTextBox

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 85 · function

```
SPCGCodeEditorTextBox::~SPCGCodeEditorTextBox()
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-585536"></a>

## SPCGCodeEditorTextBox::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 89 · function

```
void SPCGCodeEditorTextBox::Construct(const FArguments & InArgs)
```

AST · строки 89–171

```
91 Вызывает RegisterCommands()
93 Записывает в OnTextChangesAppliedCallback значение InArgs._OnTextChangesApplied
95 Объявляет — const TSharedPtr<SScrollBar> HScrollBar = SNew(SScrollBar) .Orientation(EOrientation::Orient_Horizontal);
98 Объявляет — const TSharedPtr<SScrollBar> VScrollBar = SNew(SScrollBar) .Orientation(EOrientation::Orient_Vertical);
101 Объявляет — const FTextBlockStyle& TextStyle = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("MessageLog");
102 Объявляет — const FSlateFontInfo &Font = TextStyle.Font;
104 Объявляет — const bool bReadOnly = InArgs._IsReadOnly.Get();
105 Объявляет — const FPCGCodeEditorTextBoxCommands& Commands = FPCGCodeEditorTextBoxCommands::Get();
107 Записывает в Text значение SNew(SMultiLineEditableText) .Font(Font) .TextStyle(&TextStyle) .Text(InArgs._Text) .OnTextChanged(InArgs._OnTextChanged) .OnTextCommitted(InArgs._OnTextCommitted) .OnKeyCharHandler(this, &SPCGCodeEditorTextBox::OnTextKeyChar) .OnKeyDownHandler(this, &SPCGCodeEditorTextBox::OnTextKeyDown) // By default, the Tab key gets routed to "next widget". We want to disable that behaviour. .OnIsTypedCharValid_Lambda([](const TCHAR InChar) { return true; }) .Marshaller(InArgs._Marshaller) .AutoWrapText(false) .ClearTextSelectionOnFocusLoss(false) .AllowContextMenu(true) .ContextMenuExtender( FMenuExtensionDelegate::CreateLambda( [this, bReadOnly, Commands](FMenuBuilder& InBuilder) { if (!bReadOnly) { InBuilder.PushCommandList(TextCommandList); InBuilder.AddMenuEntry(Commands.ApplyChanges); InBuilder.AddMenuEntry(Commands.ToggleComment); InBuilder.PopCommandList(); } })) .IsReadOnly(this, &SPCGCodeEditorTextBox::IsReadOnly) .HScrollBar(HScrollBar) .VScrollBar(VScrollBar)
138 Записывает в SearchBar значение SNew(SPCGShaderTextSearchWidget) .OnTextChanged(this, &SPCGCodeEditorTextBox::OnSearchTextChanged) .OnTextCommitted(this, &SPCGCodeEditorTextBox::OnSearchTextCommitted) .SearchResultData(this, &SPCGCodeEditorTextBox::GetSearchResultData) .OnResultNavigationButtonClicked(this, &SPCGCodeEditorTextBox::OnSearchResultNavigationButtonClicked)
144 Операция — ChildSlot [ SAssignNew(TabBody, SVerticalBox) +SVerticalBox::Slot() [ SNew(SBorder) .BorderImage(FPCGEditorStyle::Get().GetBrush("TextEditor.Border")) .BorderBackgroundColor(this, &SPCGCodeEditorTextBox::GetBorderBackgroundColor) [ SNew(SGridPanel) .FillColumn(0,1.0f) .FillRow(0,1.0f) +SGridPanel::Slot(0,0) [ Text.ToSharedRef() ] +SGridPanel::Slot(1,0) [ VScrollBar.ToSharedRef() ] +SGridPanel::Slot(0,1) [ HScrollBar.ToSharedRef() ] ] ] ]
```

<a id="sym-585537"></a>

## SPCGCodeEditorTextBox::Construct::__anon61c4300d0102

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 116 · function

```
SPCGCodeEditorTextBox::Construct::__anon61c4300d0102(const TCHAR InChar)
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — []
116 Возвращает true
```

<a id="sym-585538"></a>

## SPCGCodeEditorTextBox::Construct::__anon61c4300d0202

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 124 · function

```
SPCGCodeEditorTextBox::Construct::__anon61c4300d0202(FMenuBuilder& InBuilder)
```

Лямбда AST · строки 124–133

```
123 Захват лямбды — [this, bReadOnly, Commands]
125 Если (!bReadOnly)
127   Вызывает InBuilder.PushCommandList(TextCommandList)
128   Вызывает InBuilder.AddMenuEntry(Commands.ApplyChanges)
129   Вызывает InBuilder.AddMenuEntry(Commands.ToggleComment)
130   Вызывает InBuilder.PopCommandList()
```

<a id="sym-585539"></a>

## SPCGCodeEditorTextBox::SetTextProviderObject

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 173 · function

```
void SPCGCodeEditorTextBox::SetTextProviderObject(UObject * InProviderObject)
```

AST · строки 173–178

```
175 Записывает в ShaderTextProviderObject значение InProviderObject
177 Вызывает Refresh()
```

<a id="sym-585540"></a>

## SPCGCodeEditorTextBox::RegisterCommands

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 180 · function

```
void SPCGCodeEditorTextBox::RegisterCommands()
```

AST · строки 180–189

```
182 Объявляет — const FPCGCodeEditorTextBoxCommands& Commands = FPCGCodeEditorTextBoxCommands::Get();
184 Вызывает TopLevelCommandList->MapAction(Commands.Search, FExecuteAction::CreateSP(this, &SPCGCodeEditorTextBox::OnTriggerSearch))
185 Вызывает TopLevelCommandList->MapAction(Commands.NextOccurrence, FExecuteAction::CreateSP(this, &SPCGCodeEditorTextBox::OnGoToNextOccurrence))
186 Вызывает TopLevelCommandList->MapAction(Commands.PreviousOccurrence, FExecuteAction::CreateSP(this, &SPCGCodeEditorTextBox::OnGoToPreviousOccurrence))
187 Вызывает TextCommandList->MapAction(Commands.ApplyChanges, FExecuteAction::CreateSP(this, &SPCGCodeEditorTextBox::OnApplyChanges))
188 Вызывает TextCommandList->MapAction(Commands.ToggleComment, FExecuteAction::CreateSP(this, &SPCGCodeEditorTextBox::OnToggleComment))
```

<a id="sym-585541"></a>

## SPCGCodeEditorTextBox::OnPreviewKeyDown

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 191 · function

```
FReply SPCGCodeEditorTextBox::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 191–209

```
193 Объявляет — const FKey Key = InKeyEvent.GetKey();
195 Если (Key == EKeys::Escape)
197   Если (HandleEscape())
199     Возвращает FReply::Handled()
203 Если (TopLevelCommandList->ProcessCommandBindings(InKeyEvent))
205   Возвращает FReply::Handled()
208 Возвращает SCompoundWidget::OnPreviewKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-585542"></a>

## SPCGCodeEditorTextBox::HandleEscape

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 211 · function

```
bool SPCGCodeEditorTextBox::HandleEscape()
```

AST · строки 211–219

```
213 Если (HideSearchBar())
215   Возвращает true
218 Возвращает false
```

<a id="sym-585543"></a>

## SPCGCodeEditorTextBox::ShowSearchBar

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 221 · function

```
void SPCGCodeEditorTextBox::ShowSearchBar()
```

AST · строки 221–233

```
223 Если (bIsSearchBarHidden)
225   Записывает в bIsSearchBarHidden значение false
227   Операция — TabBody->InsertSlot(0) .AutoHeight() [ SearchBar.ToSharedRef() ]
```

<a id="sym-585544"></a>

## SPCGCodeEditorTextBox::HideSearchBar

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 235 · function

```
bool SPCGCodeEditorTextBox::HideSearchBar()
```

AST · строки 235–251

```
237 Если (!bIsSearchBarHidden)
239   Записывает в bIsSearchBarHidden значение true
240   Вызывает SearchBar->ClearSearchText()
241   Вызывает TabBody->RemoveSlot(SearchBar.ToSharedRef())
243   Вызывает FSlateApplication::Get().ForEachUser([&](FSlateUser& User) { User.SetFocus(Text.ToSharedRef(), EFocusCause::SetDirectly); })
247   Возвращает true
250 Возвращает false
```

<a id="sym-585545"></a>

## SPCGCodeEditorTextBox::HideSearchBar::__anon61c4300d0302

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 243 · function

```
SPCGCodeEditorTextBox::HideSearchBar::__anon61c4300d0302(FSlateUser& User)
```

Лямбда AST · строки 243–245

```
243 Захват лямбды — [&]
244 Вызывает User.SetFocus(Text.ToSharedRef(), EFocusCause::SetDirectly)
```

<a id="sym-585546"></a>

## SPCGCodeEditorTextBox::OnTriggerSearch

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 253 · function

```
void SPCGCodeEditorTextBox::OnTriggerSearch()
```

AST · строки 253–260

```
255 Вызывает ShowSearchBar()
257 Объявляет — FText SelectedText = Text->GetSelectedText();
259 Вызывает SearchBar->TriggerSearch(SelectedText)
```

<a id="sym-585547"></a>

## SPCGCodeEditorTextBox::Refresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 262 · function

```
void SPCGCodeEditorTextBox::Refresh() const
```

AST · строки 262–266

```
264 Вызывает check(IsInGameThread())
265 Вызывает Text->Refresh()
```

<a id="sym-585548"></a>

## SPCGCodeEditorTextBox::OnSearchTextChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 268 · function

```
void SPCGCodeEditorTextBox::OnSearchTextChanged(const FText & InTextToSearch)
```

AST · строки 268–275

```
272 Вызывает Text->GoTo(Text->GetSelection().GetBeginning())
274 Вызывает Text->SetSearchText(InTextToSearch)
```

<a id="sym-585549"></a>

## SPCGCodeEditorTextBox::OnSearchTextCommitted

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 277 · function

```
void SPCGCodeEditorTextBox::OnSearchTextCommitted(const FText & InTextToSearch,ETextCommit::Type InCommitType)
```

AST · строки 277–290

```
279 Если (!InTextToSearch.EqualTo(Text->GetSearchText()))
281   Вызывает Text->SetSearchText(InTextToSearch)
283 Иначе
285   Если (InCommitType == ETextCommit::Type::OnEnter)
287     Вызывает OnSearchResultNavigationButtonClicked(SSearchBox::SearchDirection::Next)
```

<a id="sym-585550"></a>

## SPCGCodeEditorTextBox::GetSearchResultData

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 292 · function

```
TOptional<SSearchBox::FSearchResultData> SPCGCodeEditorTextBox::GetSearchResultData() const
```

AST · строки 292–306

```
294 Объявляет — FText SearchText = Text->GetSearchText();
296 Если (!SearchText.IsEmpty())
298   Объявляет — SSearchBox::FSearchResultData Result;
299   Записывает в Result.CurrentSearchResultIndex значение Text->GetSearchResultIndex()
300   Записывает в Result.NumSearchResults значение Text->GetNumSearchResults()
302   Возвращает Result
305 Возвращает TOptional<SSearchBox::FSearchResultData>()
```

<a id="sym-585551"></a>

## SPCGCodeEditorTextBox::OnSearchResultNavigationButtonClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 308 · function

```
void SPCGCodeEditorTextBox::OnSearchResultNavigationButtonClicked(SSearchBox::SearchDirection InDirection)
```

Передаёт управление Text->AdvanceSearch с аргументами InDirection == SSearchBox::SearchDirection::Previous. Сам вызов записан как отдельная инструкция.

AST · строки 308–311

```
310 Вызывает Text->AdvanceSearch(InDirection == SSearchBox::SearchDirection::Previous)
```

<a id="sym-585552"></a>

## SPCGCodeEditorTextBox::OnGoToNextOccurrence

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 313 · function

```
void SPCGCodeEditorTextBox::OnGoToNextOccurrence()
```

Передаёт управление OnSearchResultNavigationButtonClicked с аргументами SSearchBox::SearchDirection::Next. Сам вызов записан как отдельная инструкция.

AST · строки 313–316

```
315 Вызывает OnSearchResultNavigationButtonClicked(SSearchBox::SearchDirection::Next)
```

<a id="sym-585553"></a>

## SPCGCodeEditorTextBox::OnGoToPreviousOccurrence

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 318 · function

```
void SPCGCodeEditorTextBox::OnGoToPreviousOccurrence()
```

Передаёт управление OnSearchResultNavigationButtonClicked с аргументами SSearchBox::SearchDirection::Previous. Сам вызов записан как отдельная инструкция.

AST · строки 318–321

```
320 Вызывает OnSearchResultNavigationButtonClicked(SSearchBox::SearchDirection::Previous)
```

<a id="sym-585554"></a>

## SPCGCodeEditorTextBox::OnTextKeyDown

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 323 · function

```
FReply SPCGCodeEditorTextBox::OnTextKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent) const
```

AST · строки 323–334

```
327 Если (TextCommandList->ProcessCommandBindings(InKeyEvent))
329   Возвращает FReply::Handled()
333 Возвращает FReply::Unhandled()
```

<a id="sym-585555"></a>

## SPCGCodeEditorTextBox::OnApplyChanges

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 336 · function

```
void SPCGCodeEditorTextBox::OnApplyChanges() const
```

Передаёт управление OnTextChangesAppliedCallback.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает OnTextChangesAppliedCallback.ExecuteIfBound()
```

<a id="sym-585556"></a>

## SPCGCodeEditorTextBox::OnToggleComment

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 341 · function

```
void SPCGCodeEditorTextBox::OnToggleComment() const
```

AST · строки 341–457

```
343 Объявляет — SMultiLineEditableText::FScopedEditableTextTransaction Transaction(Text);
345 Объявляет — const FTextLocation CursorLocation = Text->GetCursorLocation();
347 Объявляет — const FTextSelection Selection = Text->GetSelection();
348 Объявляет — const FTextLocation SelectionStart = CursorLocation == Selection.GetBeginning() ? Selection.GetEnd() : Selection.GetBeginning();
352 Объявляет — FTextLocation NewCursorLocation = CursorLocation;
353 Объявляет — FTextLocation NewSelectionStart = SelectionStart;
355 Объявляет — const int32 StartLine = Selection.GetBeginning().GetLineIndex();
356 Объявляет — const int32 EndLine = Selection.GetEnd().GetLineIndex();
358 Объявляет — bool bShouldComment = false;
359 Объявляет — bool bAreAllLinesEmpty = true;
360 Объявляет — int32 MinNumLeadingSpaces = INDEX_NONE;
361 Цикл — for (int32 Index = StartLine; Index <= EndLine; Index++)
363   Объявляет — FString Line;
364   Вызывает Text->GetTextLine(Index, Line)
366   Объявляет — const int32 NumSpaces = GetNumSpacesAtStartOfLine(Line);
367   Если (NumSpaces >= Line.Len())
369     Переходит к следующей итерации — continue;
372   Записывает в bAreAllLinesEmpty значение false
374   Объявляет — FStringView LineView(&Line[NumSpaces]);
375   Если (!LineView.StartsWith(TEXT("//")))
377     Записывает в bShouldComment значение true
380   Записывает в MinNumLeadingSpaces значение MinNumLeadingSpaces == INDEX_NONE ? NumSpaces : FMath::Min(MinNumLeadingSpaces, NumSpaces)
386 Записывает в MinNumLeadingSpaces значение MinNumLeadingSpaces / 4 * 4
389 Объявляет — const bool bShouldGoToNewLine = !Text->AnyTextSelected() && (bShouldComment || bAreAllLinesEmpty);
391 Цикл — for (int32 Index = StartLine; Index <= EndLine; Index++)
393   Объявляет — FString Line;
394   Вызывает Text->GetTextLine(Index, Line)
396   Если (!Line.IsEmpty())
398     Объявляет — const int32 NumSpaces = GetNumSpacesAtStartOfLine(Line);
399     Если (NumSpaces < Line.Len())
401       Объявляет — int32 LineShift = 0;
402       Если (bShouldComment)
404         Вызывает Text->GoTo(FTextLocation(Index, MinNumLeadingSpaces))
405         Вызывает Text->InsertTextAtCursor(TEXT("// "))
406         Записывает в LineShift значение 3
408       Иначе
410         Объявляет — int32 CommentOffset = Line.Find("//");
411         Если (ensure(CommentOffset != INDEX_NONE))
413           Объявляет — int32 ContentOffset = Line.IsValidIndex(CommentOffset+2) && Line[CommentOffset+2] == TEXT(' ') ? 3 : 2;
416           Вызывает Text->SelectText({Index, CommentOffset}, {Index, CommentOffset+ContentOffset})
417           Вызывает Text->DeleteSelectedText()
418           Записывает в LineShift значение -ContentOffset
422       Если (Index == CursorLocation.GetLineIndex())
424         Записывает в NewCursorLocation значение FTextLocation(CursorLocation, LineShift)
427       Если (Index == SelectionStart.GetLineIndex())
429         Записывает в NewSelectionStart значение FTextLocation(SelectionStart, LineShift)
435 Если (bShouldGoToNewLine)
438   Объявляет — int32 LineIndex = CursorLocation.GetLineIndex() + 1;
439   Если (LineIndex < const_cast<const SMultiLineEditableText*>(Text.Get())->GetTextLineCount())
441     Объявляет — FString Line;
442     Вызывает Text->GetTextLine(LineIndex, Line)
444     Объявляет — int32 Offset = FMath::Min(CursorLocation.GetOffset(), Line.Len());
446     Вызывает Text->GoTo({LineIndex, Offset})
448   Иначе
450     Вызывает Text->GoTo(NewCursorLocation)
453 Иначе
455   Вызывает Text->SelectText(NewSelectionStart, NewCursorLocation)
```

<a id="sym-585557"></a>

## SPCGCodeEditorTextBox::OnTextKeyChar

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 459 · function

```
FReply SPCGCodeEditorTextBox::OnTextKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent) const
```

AST · строки 459–678

```
463 Если (Text->IsTextReadOnly())
465   Возвращает FReply::Unhandled()
468 Объявляет — const TCHAR Character = InCharacterEvent.GetCharacter();
470 Если (Character == TEXT('\b'))
472   Если (!Text->AnyTextSelected())
476     Объявляет — const FTextLocation CursorLocation = Text->GetCursorLocation();
477     Объявляет — const int Offset = CursorLocation.GetOffset();
478     Объявляет — FString Line;
479     Вызывает Text->GetTextLine(CursorLocation.GetLineIndex(), Line)
481     Если (Line.IsValidIndex(Offset) && Line.IsValidIndex(Offset-1))
483       Если (IsOpenBrace(Line[Offset-1]))
485         Если (Line[Offset] == GetMatchedCloseBrace(Line[Offset-1]))
487           Объявляет — SMultiLineEditableText::FScopedEditableTextTransaction ScopedTransaction(Text);
488           Вызывает Text->SelectText(FTextLocation(CursorLocation, -1),FTextLocation(CursorLocation, 1))
489           Вызывает Text->DeleteSelectedText()
490           Вызывает Text->GoTo(FTextLocation(CursorLocation, -1))
491           Возвращает FReply::Handled()
497   Возвращает FReply::Unhandled()
499 Иначе
499   Если (Character == TEXT('\t'))
501     Объявляет — SMultiLineEditableText::FScopedEditableTextTransaction Transaction(Text);
503     Объявляет — const FTextLocation CursorLocation = Text->GetCursorLocation();
505     Объявляет — const bool bShouldIncreaseIndentation = InCharacterEvent.GetModifierKeys().IsShiftDown() ? false : true;
508     Объявляет — const bool bShouldIndentLine = Text->AnyTextSelected() || (!Text->AnyTextSelected() && !bShouldIncreaseIndentation);
510     Если (bShouldIndentLine)
513       Объявляет — const FTextSelection Selection = Text->GetSelection();
514       Объявляет — const FTextLocation SelectionStart = CursorLocation == Selection.GetBeginning() ? Selection.GetEnd() : Selection.GetBeginning();
518       Объявляет — FTextLocation NewCursorLocation;
519       Объявляет — FTextLocation NewSelectionStart;
521       Объявляет — const int32 StartLine = Selection.GetBeginning().GetLineIndex();
522       Объявляет — const int32 EndLine = Selection.GetEnd().GetLineIndex();
524       Цикл — for (int32 Index = StartLine; Index <= EndLine; Index++)
526         Объявляет — const FTextLocation LineStart(Index, 0);
527         Вызывает Text->GoTo(LineStart)
529         Объявляет — FString Line;
530         Вызывает Text->GetTextLine(Index, Line)
531         Объявляет — const int32 NumSpaces = GetNumSpacesAtStartOfLine(Line);
532         Объявляет — const int32 NumExtraSpaces = NumSpaces % 4;
535         Объявляет — int32 NumSpacesForIndentation;
536         Если (bShouldIncreaseIndentation)
538           Записывает в NumSpacesForIndentation значение NumExtraSpaces == 0 ? 4 : 4 - NumExtraSpaces
539           Вызывает Text->InsertTextAtCursor(FString::ChrN(NumSpacesForIndentation, TEXT(' ')))
541         Иначе
543           Записывает в NumSpacesForIndentation значение NumExtraSpaces == 0 ? FMath::Min(4, NumSpaces) : NumExtraSpaces
544           Вызывает Text->SelectText(LineStart,FTextLocation(LineStart, NumSpacesForIndentation))
545           Вызывает Text->DeleteSelectedText()
548         Объявляет — const int32 CursorShiftDirection = bShouldIncreaseIndentation ? 1 : -1;
549         Объявляет — const int32 CursorShift = NumSpacesForIndentation * CursorShiftDirection;
551         Если (Index == CursorLocation.GetLineIndex())
553           Записывает в NewCursorLocation значение FTextLocation(CursorLocation, CursorShift)
556         Если (Index == SelectionStart.GetLineIndex())
558           Записывает в NewSelectionStart значение FTextLocation(SelectionStart, CursorShift)
562       Вызывает Text->SelectText(NewSelectionStart, NewCursorLocation)
564     Иначе
566       Объявляет — FString Line;
567       Вызывает Text->GetCurrentTextLine(Line)
569       Объявляет — const int32 Offset = CursorLocation.GetOffset();
572       Если (ensure(bShouldIncreaseIndentation))
574         Объявляет — const int32 NumSpacesForIndentation = 4 - Offset % 4;
575         Вызывает Text->InsertTextAtCursor(FString::ChrN(NumSpacesForIndentation, TEXT(' ')))
579     Возвращает FReply::Handled()
581   Иначе
581     Если (Character == TEXT('\n') || Character == TEXT('\r'))
583       Объявляет — SMultiLineEditableText::FScopedEditableTextTransaction Transaction(Text);
586       Вызывает HandleAutoIndent()
588       Возвращает FReply::Handled()
590     Иначе
590       Если (IsOpenBrace(Character))
592         Объявляет — const TCHAR CloseBrace = GetMatchedCloseBrace(Character);
593         Объявляет — const FTextLocation CursorLocation = Text->GetCursorLocation();
594         Объявляет — FString Line;
595         Вызывает Text->GetCurrentTextLine(Line)
597         Объявляет — bool bShouldAutoInsertBraces = false;
599         Если (CursorLocation.GetOffset() < Line.Len())
601           Объявляет — const TCHAR NextChar = Text->GetCharacterAt(CursorLocation);
603           Если (IsWhiteSpace(NextChar))
605             Записывает в bShouldAutoInsertBraces значение true
607           Иначе
607             Если (IsCloseBrace(NextChar))
609               Объявляет — int32 BraceBalancePrior = 0;
610               Цикл — for (int32 Index = 0; Index < CursorLocation.GetOffset() && Index < Line.Len(); Index++)
612                 Обновляет BraceBalancePrior операцией += с (Line[Index] == Character)
613                 Обновляет BraceBalancePrior операцией -= с (Line[Index] == CloseBrace)
616               Объявляет — int32 BraceBalanceLater = 0;
617               Цикл — for (int32 Index = CursorLocation.GetOffset(); Index < Line.Len(); Index++)
619                 Обновляет BraceBalanceLater операцией += с (Line[Index] == Character)
620                 Обновляет BraceBalanceLater операцией -= с (Line[Index] == CloseBrace)
623               Если (BraceBalancePrior >= -BraceBalanceLater)
625                 Записывает в bShouldAutoInsertBraces значение true
629         Иначе
631           Записывает в bShouldAutoInsertBraces значение true
636         Если (bShouldAutoInsertBraces)
639           Объявляет — SMultiLineEditableText::FScopedEditableTextTransaction Transaction(Text);
640           Вызывает Text->InsertTextAtCursor(FString::Chr(Character))
641           Вызывает Text->InsertTextAtCursor(FString::Chr(CloseBrace))
642           Объявляет — const FTextLocation NewCursorLocation(Text->GetCursorLocation(), -1);
643           Вызывает Text->GoTo(NewCursorLocation)
644           Возвращает FReply::Handled()
647         Возвращает FReply::Unhandled()
649       Иначе
649         Если (IsCloseBrace(Character))
651           Если (!Text->AnyTextSelected())
653             Объявляет — const FTextLocation CursorLocation = Text->GetCursorLocation();
654             Объявляет — FString Line;
655             Вызывает Text->GetTextLine(CursorLocation.GetLineIndex(), Line)
657             Объявляет — const int32 Offset =CursorLocation.GetOffset();
659             Если (Line.IsValidIndex(Offset))
661               Если (Line[Offset] == Character)
665                 Вызывает Text->GoTo(FTextLocation(CursorLocation, 1))
666                 Возвращает FReply::Handled()
671           Возвращает FReply::Unhandled()
673         Иначе
676           Возвращает FReply::Unhandled()
```

<a id="sym-585558"></a>

## SPCGCodeEditorTextBox::HandleAutoIndent

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 680 · function

```
void SPCGCodeEditorTextBox::HandleAutoIndent() const
```

AST · строки 680–749

```
682 Объявляет — const FTextLocation CursorLocation = Text->GetCursorLocation();
683 Объявляет — const int32 CurLineIndex = CursorLocation.GetLineIndex();
684 Объявляет — const int32 LastLineIndex = CurLineIndex - 1;
686 Если (LastLineIndex > 0)
688   Объявляет — FString LastLine;
689   Вызывает Text->GetTextLine(LastLineIndex, LastLine)
691   Объявляет — const int32 NumSpaces = GetNumSpacesAtStartOfLine(LastLine);
693   Объявляет — const int32 NumSpacesForCurrentIndentation = NumSpaces/4*4;
694   Объявляет — const FString CurrentIndentation = FString::ChrN(NumSpacesForCurrentIndentation, TEXT(' '));
695   Объявляет — const FString NextIndentation = FString::ChrN(NumSpacesForCurrentIndentation + 4, TEXT(' '));
698   Объявляет — int32 BraceBalance = 0;
699   Перебор — for (const TCHAR Char : LastLine)
701     Обновляет BraceBalance операцией += с (Char == TEXT('{'))
702     Обновляет BraceBalance операцией -= с (Char == TEXT('}'))
705   Если (BraceBalance <= 0)
707     Вызывает Text->InsertTextAtCursor(CurrentIndentation)
709   Иначе
711     Вызывает Text->InsertTextAtCursor(NextIndentation)
714     Объявляет — FString CurLine;
715     Вызывает Text->GetTextLine(CurLineIndex, CurLine)
717     Записывает в BraceBalance значение 0
718     Объявляет — int32 CloseBraceOffset = 0;
719     Перебор — for (const TCHAR Char : CurLine)
721       Обновляет BraceBalance операцией += с (Char == TEXT('{'))
722       Обновляет BraceBalance операцией -= с (Char == TEXT('}'))
725       Если (BraceBalance < 0)
727         Выходит из ближайшего цикла или switch — break;
730       Операция — CloseBraceOffset++
733     Если (BraceBalance < 0)
735       Объявляет — const FTextLocation SavedCursorLocation = Text->GetCursorLocation();
736       Объявляет — const FTextLocation CloseBraceLocation(CurLineIndex, CloseBraceOffset);
739       Объявляет — FString NewLineAndIndent(TEXT("\n"));
740       Вызывает NewLineAndIndent.Append(CurrentIndentation)
742       Вызывает Text->GoTo(CloseBraceLocation)
743       Вызывает Text->InsertTextAtCursor(NewLineAndIndent)
745       Вызывает Text->GoTo(SavedCursorLocation)
```

<a id="sym-585559"></a>

## SPCGCodeEditorTextBox::IsReadOnly

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 751 · function

```
bool SPCGCodeEditorTextBox::IsReadOnly() const
```

AST · строки 751–759

```
753 Если (IPCGCodeEditorTextProvider* Provider = Cast<IPCGCodeEditorTextProvider>(ShaderTextProviderObject))
755   Возвращает Provider->IsReadOnly()
758 Возвращает true
```

<a id="sym-585560"></a>

## SPCGCodeEditorTextBox::GetBorderBackgroundColor

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.cpp, строка 761 · function

```
FSlateColor SPCGCodeEditorTextBox::GetBorderBackgroundColor() const
```

AST · строки 761–765

```
764 Возвращает IsReadOnly() ? FLinearColor(0.72f, 0.72f, 0.72f, 1.0f) : FLinearColor(0.4f, 0.4f, 0.4f, 1.0f)
```

<a id="sym-585561"></a>

## FPCGCodeEditorTextBoxCommands::FPCGCodeEditorTextBoxCommands

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 21 · prototype

```
FPCGCodeEditorTextBoxCommands::FPCGCodeEditorTextBoxCommands()
```

[Разбор связанной реализации](symbols-0586.md#sym-585532)

<a id="sym-585562"></a>

## FPCGCodeEditorTextBoxCommands::RegisterCommands

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 24 · prototype

```
void FPCGCodeEditorTextBoxCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0586.md#sym-585533)

Комментарий исходника

```
TCommands<> overrides
```

<a id="sym-585563"></a>

## SPCGCodeEditorTextBox::SPCGCodeEditorTextBox

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 38 · prototype

```
SPCGCodeEditorTextBox::SPCGCodeEditorTextBox()
```

[Разбор связанной реализации](symbols-0586.md#sym-585534)

<a id="sym-585564"></a>

## SPCGCodeEditorTextBox::DECLARE_DELEGATE

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 41 · prototype

```
SPCGCodeEditorTextBox::DECLARE_DELEGATE(FOnTextChangesApplied)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTextChangesApplied). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-585565"></a>

## SPCGCodeEditorTextBox::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 43 · function

```
SPCGCodeEditorTextBox::SLATE_BEGIN_ARGS(SPCGCodeEditorTextBox)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-585566"></a>

## SPCGCodeEditorTextBox::SLATE_ATTRIBUTE

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 45 · prototype

```
SPCGCodeEditorTextBox::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The initial text that will appear in the widget.
```

<a id="sym-585567"></a>

## SPCGCodeEditorTextBox::Refresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 68 · prototype

```
void SPCGCodeEditorTextBox::Refresh() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585547)

<a id="sym-585568"></a>

## SPCGCodeEditorTextBox::SetTextProviderObject

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 70 · prototype

```
void SPCGCodeEditorTextBox::SetTextProviderObject(UObject * InProviderObject)
```

[Разбор связанной реализации](symbols-0586.md#sym-585539)

<a id="sym-585569"></a>

## SPCGCodeEditorTextBox::OnPreviewKeyDown

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 75 · prototype

```
FReply SPCGCodeEditorTextBox::OnPreviewKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0586.md#sym-585541)

Комментарий исходника

```
~ Begin SWidget interface
Use Preview Key Down so that the commands related to this tab is given the priority
```

<a id="sym-585570"></a>

## SPCGCodeEditorTextBox::RegisterCommands

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 78 · prototype

```
void SPCGCodeEditorTextBox::RegisterCommands()
```

[Разбор связанной реализации](symbols-0586.md#sym-585540)

<a id="sym-585571"></a>

## SPCGCodeEditorTextBox::HandleEscape

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 80 · prototype

```
bool SPCGCodeEditorTextBox::HandleEscape()
```

[Разбор связанной реализации](symbols-0586.md#sym-585542)

<a id="sym-585572"></a>

## SPCGCodeEditorTextBox::ShowSearchBar

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 82 · prototype

```
void SPCGCodeEditorTextBox::ShowSearchBar()
```

[Разбор связанной реализации](symbols-0586.md#sym-585543)

<a id="sym-585573"></a>

## SPCGCodeEditorTextBox::HideSearchBar

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 83 · prototype

```
bool SPCGCodeEditorTextBox::HideSearchBar()
```

[Разбор связанной реализации](symbols-0586.md#sym-585544)

<a id="sym-585574"></a>

## SPCGCodeEditorTextBox::OnTriggerSearch

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 85 · prototype

```
void SPCGCodeEditorTextBox::OnTriggerSearch()
```

[Разбор связанной реализации](symbols-0586.md#sym-585546)

<a id="sym-585575"></a>

## SPCGCodeEditorTextBox::OnSearchTextChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 86 · prototype

```
void SPCGCodeEditorTextBox::OnSearchTextChanged(const FText & InTextToSearch)
```

[Разбор связанной реализации](symbols-0586.md#sym-585548)

<a id="sym-585576"></a>

## SPCGCodeEditorTextBox::OnSearchTextCommitted

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 87 · prototype

```
void SPCGCodeEditorTextBox::OnSearchTextCommitted(const FText & InTextToSearch,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0586.md#sym-585549)

<a id="sym-585577"></a>

## SPCGCodeEditorTextBox::GetSearchResultData

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 88 · prototype

```
TOptional<SSearchBox::FSearchResultData> SPCGCodeEditorTextBox::GetSearchResultData() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585550)

<a id="sym-585578"></a>

## SPCGCodeEditorTextBox::OnSearchResultNavigationButtonClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 89 · prototype

```
void SPCGCodeEditorTextBox::OnSearchResultNavigationButtonClicked(SSearchBox::SearchDirection InDirection)
```

[Разбор связанной реализации](symbols-0586.md#sym-585551)

<a id="sym-585579"></a>

## SPCGCodeEditorTextBox::OnGoToNextOccurrence

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 90 · prototype

```
void SPCGCodeEditorTextBox::OnGoToNextOccurrence()
```

[Разбор связанной реализации](symbols-0586.md#sym-585552)

<a id="sym-585580"></a>

## SPCGCodeEditorTextBox::OnGoToPreviousOccurrence

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 91 · prototype

```
void SPCGCodeEditorTextBox::OnGoToPreviousOccurrence()
```

[Разбор связанной реализации](symbols-0586.md#sym-585553)

<a id="sym-585581"></a>

## SPCGCodeEditorTextBox::OnTextKeyDown

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 93 · prototype

```
FReply SPCGCodeEditorTextBox::OnTextKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InCharacterEvent) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585554)

<a id="sym-585582"></a>

## SPCGCodeEditorTextBox::OnApplyChanges

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 95 · prototype

```
void SPCGCodeEditorTextBox::OnApplyChanges() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585555)

<a id="sym-585583"></a>

## SPCGCodeEditorTextBox::OnToggleComment

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 97 · prototype

```
void SPCGCodeEditorTextBox::OnToggleComment() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585556)

<a id="sym-585584"></a>

## SPCGCodeEditorTextBox::OnTextKeyChar

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 99 · prototype

```
FReply SPCGCodeEditorTextBox::OnTextKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585557)

<a id="sym-585585"></a>

## SPCGCodeEditorTextBox::HandleAutoIndent

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 102 · prototype

```
void SPCGCodeEditorTextBox::HandleAutoIndent() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585558)

Комментарий исходника

```
Figure out if we need to auto-indent.
```

<a id="sym-585586"></a>

## SPCGCodeEditorTextBox::IsReadOnly

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 104 · prototype

```
bool SPCGCodeEditorTextBox::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585559)

<a id="sym-585587"></a>

## SPCGCodeEditorTextBox::GetBorderBackgroundColor

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGCodeEditorTextBox.h, строка 105 · prototype

```
FSlateColor SPCGCodeEditorTextBox::GetBorderBackgroundColor() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585560)

<a id="sym-585588"></a>

## SPCGGraphActionWidget::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphActionWidget.h, строка 18 · function

```
SPCGGraphActionWidget::SLATE_BEGIN_ARGS(SPCGGraphActionWidget)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-585589"></a>

## SPCGGraphActionWidget::SLATE_ARGUMENT

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphActionWidget.h, строка 19 · function

```
SPCGGraphActionWidget::SLATE_ARGUMENT(TSharedPtr<SWidget>,NameWidget)
```

Границы Ctags · строки 19–98

```
24 Вызывает check(InCreateData->Action.IsValid())
26 Объявляет — TSharedRef<SWidget> IconWidget = SNullWidget::NullWidget;
27 Записывает в ActionPtr значение InCreateData->Action
28 Записывает в MouseButtonDownDelegate значение InCreateData->MouseButtonDownDelegate
30 Если (const FSlateBrush* const PrimaryIcon = InCreateData->Action->GetPaletteIcon())
33   Объявляет — const FSlateBrush* const SecondaryIcon = nullptr;
34   Объявляет — const FLinearColor SecondaryColor = FLinearColor::White;
36   Вызывает SAssignNew(IconWidget, SLayeredImage, SecondaryIcon, SecondaryColor) .DesiredSizeOverride(FVector2D(16)) .Image(PrimaryIcon)
41 Объявляет — const TSharedPtr<FPCGEditorGraphSchemaActionBase> PCGAction = StaticCastSharedPtr<FPCGEditorGraphSchemaActionBase>(InCreateData->Action);
42 Объявляет — TSharedRef<SWidget> NameSlotWidget = InArgs._NameWidget ? InArgs._NameWidget.ToSharedRef() : SNew(STextBlock) .Text(PCGAction->GetMenuDescriptionOverride());
49 Объявляет — TSharedRef<SWidget> BadgeWidget = SNullWidget::NullWidget;
50 Если (InCreateData->Action->GetTypeId() == FPCGEditorGraphSchemaAction_NewNativeElement::StaticGetTypeId())
52   Объявляет — const FPCGEditorGraphSchemaAction_NewNativeElement* NativeAction = static_cast<const FPCGEditorGraphSchemaAction_NewNativeElement*>(InCreateData->Action.Get());
53   Если (NativeAction->SettingsClass && NativeAction->SettingsClass.GetDefaultObject()->IsGPUFriendly(&NativeAction->PreconfiguredInfo))
55     Объявляет — const FText TooltipText = NSLOCTEXT("SPCGGraphActionWidget", "GPUCompatibleTooltip", "This node is GPU friendly; it either executes on the GPU or it executes on the CPU but does not force data uploads or readbacks.");
57     Объявляет — static const FSlateRoundedBoxBrush BadgeBorderBrush(FLinearColor::Transparent, /*Radius=*/7.0f, FLinearColor(0.45f, 0.45f, 0.45f, 0.5f), /*Stroke=*/1.0f);
58     Объявляет — static const FLinearColor BadgeTextColor(0.45f, 0.45f, 0.45f, 0.8f);
60     Записывает в BadgeWidget значение SNew(SBorder) .BorderImage(&BadgeBorderBrush) .Padding(FMargin(4, 1)) .ToolTipText(TooltipText) [ SNew(STextBlock) .TextStyle(FPCGEditorStyle::Get(), "PCG.Node.AdditionalOverlayWidgetText") .Text(NSLOCTEXT("SPCGGraphActionWidget", "GPULabel", "GPU")) .Justification(ETextJustify::Center) .ColorAndOpacity(BadgeTextColor) ]
74 Операция — this->ChildSlot [ SNew(SHorizontalBox) .ToolTipText(InCreateData->Action->GetTooltipDescription()) + SHorizontalBox::Slot() .AutoWidth() [ IconWidget ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4, 0, 0, 0) [ MoveTemp(NameSlotWidget) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(8, 0, 4, 0) [ MoveTemp(BadgeWidget) ] ]
```

<a id="sym-585590"></a>

## SPCGGraphActionWidget::OnMouseButtonDown

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphActionWidget.h, строка 100 · function

```
FReply SPCGGraphActionWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 100–108

```
102 Если (MouseButtonDownDelegate.Execute(ActionPtr))
104   Возвращает FReply::Handled()
107 Возвращает FReply::Unhandled()
```

<a id="sym-585591"></a>

## PCGEditorGraphAttributeListView::IsGraphCacheDebuggingEnabled

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 59 · function

```
bool PCGEditorGraphAttributeListView::IsGraphCacheDebuggingEnabled()
```

AST · строки 59–64

```
61 Объявляет — UWorld* World = GEditor ? (GEditor->PlayWorld ? GEditor->PlayWorld.Get() : GEditor->GetEditorWorldContext().World()) : nullptr;
62 Объявляет — UPCGSubsystem* Subsystem = UPCGSubsystem::GetInstance(World);
63 Возвращает Subsystem && Subsystem->IsGraphCacheDebuggingEnabled()
```

<a id="sym-585592"></a>

## PCGEditorGraphAttributeListView::CalculateColumnWidth

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 66 · function

```
float PCGEditorGraphAttributeListView::CalculateColumnWidth(const FText & InText,bool bClampToMaxColumnWidth=true)
```

AST · строки 66–76

```
68 Вызывает check(FSlateApplication::Get().GetRenderer())
69 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
70 Объявляет — const FSlateFontInfo FontInfo = FAppStyle::GetFontStyle(TEXT("NormalText"));
72 Объявляет — const float TextWidth = FontMeasure->Measure(InText, FontInfo).X;
73 Объявляет — constexpr float ColumnPadding = 22.0f;
74 Объявляет — const float ColumnWidth = TextWidth + ColumnPadding;
75 Возвращает bClampToMaxColumnWidth ? FMath::Min(ColumnWidth, MaxColumnWidth) : ColumnWidth
```

<a id="sym-585593"></a>

## PCGEditorGraphAttributeListView::ExtractText

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 93 · function

```
FPCGListViewItemRowTextInfo PCGEditorGraphAttributeListView::ExtractText(FPCGColumnData * PCGColumnData,int32 Index,const FName & ColumnId)
```

AST · строки 93–218

```
95 Объявляет — FPCGListViewItemRowTextInfo Result{};
97 Если (Index == -1 && !PCGColumnData->DataAccessor->IsAttribute())
99   Записывает в Result.RowText значение ColumnId == PCGDataVisualizationConstants::NAME_Index ? LOCTEXT("DefaultIndex", "Default") : FText{}
100   Возвращает Result
103 Объявляет — const FPCGMetadataAttributeDesc& Desc = PCGColumnData->DataAccessor->GetUnderlyingDesc();
106 Если (Desc.IsArray())
109   Записывает в Result.bShowText значение true
111   Объявляет — auto CallbackArray = [&PCGColumnData, Index, &Result]<typename ValueType>(ValueType) { PCG::TPCGArrayAccessorWrapper<ValueType> Value{}; static const FPCGAttributeAccessorKeysEntries DefaultKeys(PCGInvalidEntryKey); const IPCGAttributeAccessorKeys& DataKeys = (Index == -1 && PCGColumnData->DataAccessor->IsAttribute()) ? DefaultKeys : *PCGColumnData->DataKeys; if (!PCGColumnData->DataAccessor->Get(Value, Index == -1 ? 0 : Index, DataKeys)) { return false; } if (PCG::Private::IsOfTypes<ValueType, FString, FName, FSoftClassPath, FSoftObjectPath>()) { Result.bShouldComputeCellWidth = true; } Result.OverflowPolicy = GetDefault<UPCGEditorSettings>()->AttributeListViewSettings.StringOverflowPolicy; constexpr int32 MaxElements = 3; const int32 NumElements = Value.GetView().Num(); auto Projection = [](const ValueType& Item) { // To be consistent with FText::AsNumber if constexpr (FTextAsNumberIsValid<ValueType>::value && !std::is_same_v<ValueType, bool>) { static const FDecimalNumberFormattingRules DefaultFormattingRules{}; static const FNumberFormattingOptions DefaultFormattingOptions{}; return FastDecimalFormat::NumberToString(Item, DefaultFormattingRules, DefaultFormattingOptions); } else { return PCG::Private::MetadataTraits<ValueType>::ToString(Item); } }; TStringBuilder<256> Builder; Builder += TEXT("{ "); Builder += FString::JoinBy(MakeConstArrayView(Value.GetView().GetData(), FMath::Min(MaxElements, NumElements)), TEXT(", "), Projection); if (NumElements > MaxElements) { Builder += TEXT(", ..."); } Builder += TEXT(" }"); Result.RowText = FText::FromStringView(Builder.ToView()); return true; };
161   Если (!PCGMetadataAttribute::CallbackWithRightType(static_cast<uint16>(Desc.ValueType), CallbackArray))
163     Записывает в Result.RowText значение INVTEXT("{ (...) }")
166   Возвращает Result
169 Объявляет — auto Callback = [&PCGColumnData, Index, &Result]<typename ValueType>(ValueType) { ValueType Value = PCG::Private::MetadataTraits<ValueType>::ZeroValue(); static const FPCGAttributeAccessorKeysEntries DefaultKeys(PCGInvalidEntryKey); const IPCGAttributeAccessorKeys& DataKeys = (Index == -1 && PCGColumnData->DataAccessor->IsAttribute()) ? DefaultKeys : *PCGColumnData->DataKeys; if (PCGColumnData->DataAccessor->Get<ValueType>(Value, Index == -1 ? 0 : Index, DataKeys)) { Result.bShowText = true; if constexpr (PCG::Private::IsOfTypes<ValueType, bool>()) { Result.RowText = FText::FromString(LexToString(Value)); } else if constexpr (PCG::Private::IsOfTypes<ValueType, FString>()) { Result.RowText = FText::FromString(Value); Result.bShouldComputeCellWidth = true; Result.OverflowPolicy = GetDefault<UPCGEditorSettings>()->AttributeListViewSettings.StringOverflowPolicy; } else if constexpr (PCG::Private::IsOfTypes<ValueType, FName>()) { Result.RowText = FText::FromName(Value); Result.bShouldComputeCellWidth = true; Result.OverflowPolicy = GetDefault<UPCGEditorSettings>()->AttributeListViewSettings.NameOverflowPolicy; } else if constexpr (FTextAsNumberIsValid<ValueType>::value) { Result.RowText = FText::AsNumber(Value); } else if constexpr (PCG::Private::IsOfTypes<ValueType, FSoftObjectPath, FSoftClassPath>()) { Result.RowText = FText::FromString(Value.ToString()); Result.bShouldComputeCellWidth = true; Result.bIsClickable = true; Result.OverflowPolicy = GetDefault<UPCGEditorSettings>()->AttributeListViewSettings.HyperLinkOverflowPolicy; } else { ensureMsgf(false, TEXT("Unsupported Data Type")); Result.RowText = LOCTEXT("UnsupportedDataTypeError", "Unsupported Data Type"); } } };
215 Вызывает PCGMetadataAttribute::CallbackWithRightType(PCGColumnData->DataAccessor->GetUnderlyingType(), Callback)
217 Возвращает Result
```

<a id="sym-585594"></a>

## PCGEditorGraphAttributeListView::ExtractText::__anon8c921dc10102

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 134 · function

```
PCGEditorGraphAttributeListView::ExtractText::__anon8c921dc10102(const ValueType& Item)
```

Лямбда AST · строки 134–146

```
133 Захват лямбды — []
136 Если (FTextAsNumberIsValid<ValueType>::value && !std::is_same_v<ValueType, bool>)
138   Объявляет — static const FDecimalNumberFormattingRules DefaultFormattingRules{};
139   Объявляет — static const FNumberFormattingOptions DefaultFormattingOptions{};
140   Возвращает FastDecimalFormat::NumberToString(Item, DefaultFormattingRules, DefaultFormattingOptions)
142 Иначе
144   Возвращает PCG::Private::MetadataTraits<ValueType>::ToString(Item)
```

<a id="sym-585595"></a>

## FPCGListViewUpdater::IsCompleted

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 221 · function

```
bool FPCGListViewUpdater::IsCompleted() const
```

Возвращает результат UpdateTask.IsCompleted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает UpdateTask.IsCompleted()
```

<a id="sym-585596"></a>

## FPCGListViewUpdater::Launch

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 226 · function

```
void FPCGListViewUpdater::Launch()
```

AST · строки 226–234

```
229 Записывает в UpdateTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [SharedContext = SharedThis(this)]() { SharedContext->AsyncFilter(); SharedContext->AsyncSort(); })
```

<a id="sym-585597"></a>

## FPCGListViewUpdater::Launch::__anon8c921dc10202

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 230 · function

```
FPCGListViewUpdater::Launch::__anon8c921dc10202()
```

Лямбда AST · строки 230–233

```
229 Захват лямбды — [SharedContext = SharedThis(this)]
231 Вызывает SharedContext->AsyncFilter()
232 Вызывает SharedContext->AsyncSort()
```

<a id="sym-585598"></a>

## FPCGListViewUpdater::AsyncSort

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 236 · function

```
void FPCGListViewUpdater::AsyncSort()
```

AST · строки 236–246

```
238 Если (const FPCGColumnData* Data = ColumnData.Find(SortingColumn))
240   Если (Data->DataAccessor.IsValid() && Data->DataKeys.IsValid() && Data->DataKeys->GetNum() == ListViewItems.Num())
243     Вызывает PCGAttributeAccessorHelpers::SortByAttribute(*Data->DataAccessor, *Data->DataKeys, ListViewItems, !(SortMode & EColumnSortMode::Descending), [this](int Index) { return ListViewItems[Index]->Index; })
```

<a id="sym-585599"></a>

## FPCGListViewUpdater::AsyncSort::__anon8c921dc10302

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 243 · function

```
FPCGListViewUpdater::AsyncSort::__anon8c921dc10302(int Index)
```

Лямбда AST · строки 243–243

```
243 Захват лямбды — [this]
243 Возвращает ListViewItems[Index]->Index
```

<a id="sym-585600"></a>

## FPCGListViewUpdater::AsyncFilter

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 248 · function

```
void FPCGListViewUpdater::AsyncFilter()
```

AST · строки 248–263

```
250 Объявляет — TArray<PCGListViewItemPtr> FilteredListViewItems;
251 Вызывает FilteredListViewItems.Reserve(ListViewItems.Num())
253 Перебор — for (const PCGListViewItemPtr& ListViewItem : ListViewItems)
255   Объявляет — const FPCGPointFilterExpressionContext PointFilterContext(ListViewItem.Get(), &ColumnData);
256   Если (TextFilter->TestTextFilter(PointFilterContext))
258     Вызывает FilteredListViewItems.Add(ListViewItem)
262 Записывает в ListViewItems значение MoveTemp(FilteredListViewItems)
```

<a id="sym-585601"></a>

## SPCGListViewItemRow::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 265 · function

```
void SPCGListViewItemRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 265–275

```
267 Вызывает check(InArgs._ListViewItem && InArgs._AttributeListView)
268 Записывает в InternalItem значение InArgs._ListViewItem
269 Записывает в AttributeListView значение InArgs._AttributeListView
271 Вызывает SMultiColumnTableRow<PCGListViewItemPtr>::Construct( SMultiColumnTableRow::FArguments() .Style(FAppStyle::Get(), "DataTableEditor.CellListViewRow"), InOwnerTableView)
```

<a id="sym-585602"></a>

## SPCGListViewItemRow::GenerateWidgetForColumn

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 277 · function

```
TSharedRef<SWidget> SPCGListViewItemRow::GenerateWidgetForColumn(const FName & ColumnId)
```

AST · строки 277–384

```
279 Объявляет — PCGEditorGraphAttributeListView::FPCGListViewItemRowTextInfo RowTextInfo{};
281 Объявляет — const TSharedPtr<SPCGEditorGraphAttributeListView> SharedAttributeListView = AttributeListView.Pin();
282 Вызывает check(SharedAttributeListView.IsValid())
284 Объявляет — TOptional<TTuple<const FPCGMetadataAttributeBase*, PCGMetadataEntryKey>> AttrAndKey{};
286 Объявляет — const int32 Index = InternalItem->Index;
288 Если (FPCGColumnData* PCGColumnData = SharedAttributeListView->PCGColumnData.Find(ColumnId))
290   Если (PCGColumnData->DataKeys.IsValid() && PCGColumnData->UnderlyingAttribute)
292     Объявляет — const PCGMetadataEntryKey* Key = nullptr;
293     Если (PCGColumnData->DataKeys->GetKey<PCGMetadataEntryKey>(Index, Key))
295       Записывает в AttrAndKey значение MakeTuple(PCGColumnData->UnderlyingAttribute, *Key)
300   Если (ensure(SharedAttributeListView->DataPtr) && PCGColumnData->DataAccessor.IsValid() && PCGColumnData->DataKeys.IsValid())
302     Записывает в RowTextInfo значение PCGEditorGraphAttributeListView::ExtractText(PCGColumnData, Index, ColumnId)
306 Если (RowTextInfo.bShouldComputeCellWidth)
308   Объявляет — float& CurrentColumnWidth = SharedAttributeListView->ColumnsMaxWidthMapping[ColumnId];
309   Объявляет — const float TextWidth = PCGEditorGraphAttributeListView::CalculateColumnWidth(RowTextInfo.RowText, /*bClampToMaxColumnWidth=*/false);
310   Если (TextWidth > CurrentColumnWidth)
312     Записывает в CurrentColumnWidth значение TextWidth
316 Объявляет — const FMargin Margin = FMargin(2.0f, 0.0f);
319 Объявляет — static const FTextBlockStyle NormalTextStyle = FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
320 Объявляет — static const FTextBlockStyle ItalicTextStyle = FTextBlockStyle(NormalTextStyle) .SetFont(FCoreStyle::Get().GetFontStyle("NormalFontItalic"));
324 Объявляет — const FTextBlockStyle* TextStyle = InternalItem->Index == -1 ? &ItalicTextStyle : &NormalTextStyle;
326 Если (RowTextInfo.bIsClickable)
328   Объявляет — TSharedPtr<SHyperlink> Hyperlink;
329   Вызывает SAssignNew(Hyperlink, SHyperlink) .Text(RowTextInfo.RowText) .ToolTipText(LOCTEXT("Hyperlink", "Ctrl + Click to jump to the asset.")) .Style(FAppStyle::Get(), "HoverOnlyHyperlink") .TextStyle(TextStyle) .Padding(Margin) .OverflowPolicy(RowTextInfo.OverflowPolicy) .OnNavigate(FSimpleDelegate::CreateLambda([Text = MoveTemp(RowTextInfo.RowText)](){ SPCGListViewItemRow::OnSoftObjectPathHyperlinkClicked(Text); }))
338   Возвращает Hyperlink.ToSharedRef()
340 Иначе
340   Если (!AttrAndKey.IsSet())
342     Возвращает SNew(STextBlock) .Text(MoveTemp(RowTextInfo.RowText)) .OverflowPolicy(RowTextInfo.OverflowPolicy) .Margin(Margin) .TextStyle(TextStyle)
348   Иначе
348     Если (AttrAndKey.IsSet() && AttrAndKey->Get<0>() && SharedAttributeListView->DataPtr)
350       Объявляет — auto CreateDetails = [AttrAndKey, WeakData = TWeakObjectPtr<const UPCGData>(SharedAttributeListView->DataPtr)]() { TSharedRef<SWindow> ModalWindow = SNew(SWindow) .Title(INVTEXT("Viewer")) .ClientSize(FVector2D(700, 700)); TSharedRef<SPCGMetadataAttributeGenericViewer> Viewer = SNew(SPCGMetadataAttributeGenericViewer); Viewer->Setup(WeakData, AttrAndKey->Get<0>(), AttrAndKey->Get<1>()); ModalWindow->SetContent(Viewer); GEditor->EditorAddModalWindow(ModalWindow); };
364       Объявляет — TSharedPtr<SHyperlink> Hyperlink;
365       Вызывает SAssignNew(Hyperlink, SHyperlink) .Text(RowTextInfo.bShowText ? RowTextInfo.RowText : INVTEXT("(...)")) .ToolTipText(LOCTEXT("HyperlinkGeneric", "Click to open a details view for this complex value.")) .Style(FAppStyle::Get(), "HoverOnlyHyperlink") .TextStyle(TextStyle) .Padding(Margin) .OverflowPolicy(RowTextInfo.OverflowPolicy) .OnNavigate(FSimpleDelegate::CreateLambda(CreateDetails))
374       Возвращает Hyperlink.ToSharedRef()
376     Иначе
378       Возвращает SNew(STextBlock) .Text(INVTEXT("")) .OverflowPolicy(RowTextInfo.OverflowPolicy) .Margin(Margin) .TextStyle(TextStyle)
```

<a id="sym-585603"></a>

## SPCGListViewItemRow::GenerateWidgetForColumn::__anon8c921dc10402

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 336 · function

```
SPCGListViewItemRow::GenerateWidgetForColumn::__anon8c921dc10402()
```

Лямбда AST · строки 336–336

```
336 Захват лямбды — [Text = MoveTemp(RowTextInfo.RowText)]
336 Вызывает SPCGListViewItemRow::OnSoftObjectPathHyperlinkClicked(Text)
```

<a id="sym-585604"></a>

## SPCGListViewItemRow::GenerateWidgetForColumn::__anon8c921dc10502

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 351 · function

```
SPCGListViewItemRow::GenerateWidgetForColumn::__anon8c921dc10502()
```

Лямбда AST · строки 351–362

```
350 Захват лямбды — [AttrAndKey, WeakData = TWeakObjectPtr<const UPCGData>(SharedAttributeListView->DataPtr)]
352 Объявляет — TSharedRef<SWindow> ModalWindow = SNew(SWindow) .Title(INVTEXT("Viewer")) .ClientSize(FVector2D(700, 700));
356 Объявляет — TSharedRef<SPCGMetadataAttributeGenericViewer> Viewer = SNew(SPCGMetadataAttributeGenericViewer);
357 Вызывает Viewer->Setup(WeakData, AttrAndKey->Get<0>(), AttrAndKey->Get<1>())
359 Вызывает ModalWindow->SetContent(Viewer)
361 Вызывает GEditor->EditorAddModalWindow(ModalWindow)
```

<a id="sym-585605"></a>

## SPCGListViewItemRow::OnSoftObjectPathHyperlinkClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 386 · function

```
void SPCGListViewItemRow::OnSoftObjectPathHyperlinkClicked(const FText & InText)
```

AST · строки 386–392

```
388 Если (FSlateApplication::Get().GetModifierKeys().IsControlDown())
390   Вызывает PCGEditorUtils::OpenAssetOrMoveToActorOrComponent(FSoftObjectPath(InText.ToString()))
```

<a id="sym-585606"></a>

## FPCGPointFilterExpressionContext::FPCGPointFilterExpressionContext

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 394 · function

```
FPCGPointFilterExpressionContext::FPCGPointFilterExpressionContext(const FPCGListViewItem * InRowItem,const TMap<FName,FPCGColumnData> * InPCGColumnData)
```

AST · строки 394–399

```
395 Инициализирует — : RowItem(InRowItem) , PCGColumnData(InPCGColumnData)
398 Вызывает check(InRowItem)
```

<a id="sym-585607"></a>

## FPCGPointFilterExpressionContext::TestBasicStringExpression

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 401 · function

```
bool FPCGPointFilterExpressionContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 401–405

```
404 Возвращает false
```

<a id="sym-585608"></a>

## FPCGPointFilterExpressionContext::TestComplexExpression

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 407 · function

```
bool FPCGPointFilterExpressionContext::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 407–465

```
409 Объявляет — const int32 Index = RowItem->Index;
411 Если (PCGEditorGraphAttributeListView::TEXT_IndexLabel.EqualToCaseIgnored(FText::FromName(InKey)))
413   Объявляет — const FTextFilterString PointValue(FString::FromInt(Index));
414   Возвращает TextFilterUtils::TestComplexExpression(PointValue, InValue, InComparisonOperation, InTextComparisonMode)
416 Иначе
416   Если (const FPCGColumnData* PCGColumnInfo = PCGColumnData->Find(InKey))
418     Если (PCGColumnInfo->DataAccessor.IsValid() && PCGColumnInfo->DataKeys.IsValid())
420       Объявляет — auto Callback = [&PCGColumnInfo, Index, &InValue, &InComparisonOperation, &InTextComparisonMode] (auto Dummy) { using ValueType = decltype(Dummy); ValueType Value{}; if (PCGColumnInfo->DataAccessor->Get<ValueType>(Value, Index, *PCGColumnInfo->DataKeys)) { FText TextValue; bool bInvalid = false; if constexpr (PCG::Private::IsOfTypes<ValueType, bool>()) { TextValue = FText::FromString(LexToString(Value)); } else if constexpr (PCG::Private::IsOfTypes<ValueType, FString>()) { TextValue = FText::FromString(Value); } else if constexpr (PCG::Private::IsOfTypes<ValueType, FName>()) { TextValue = FText::FromName(Value); } else if constexpr (FTextAsNumberIsValid<ValueType>::value) { TextValue = FText::AsNumber(Value, &FNumberFormattingOptions::DefaultNoGrouping()); } else { ensureMsgf(false, TEXT("Unsupported Data Type")); bInvalid = true; } if (!bInvalid) { const FTextFilterString PointValue(TextValue.ToString()); return TextFilterUtils::TestComplexExpression(PointValue, InValue, InComparisonOperation, InTextComparisonMode); } } return false; };
460       Возвращает PCGMetadataAttribute::CallbackWithRightType(PCGColumnInfo->DataAccessor->GetUnderlyingType(), Callback)
464 Возвращает true
```

<a id="sym-585609"></a>

## FPCGPointFilterExpressionContext::TestComplexExpression::__anon8c921dc10602

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 421 · function

```
FPCGPointFilterExpressionContext::TestComplexExpression::__anon8c921dc10602(auto Dummy)
```

Лямбда AST · строки 421–458

```
420 Захват лямбды — [&PCGColumnInfo, Index, &InValue, &InComparisonOperation, &InTextComparisonMode]
422 Операция — using ValueType = decltype(Dummy);
423 Объявляет — ValueType Value{};
424 Если (PCGColumnInfo->DataAccessor->Get<ValueType>(Value, Index, *PCGColumnInfo->DataKeys))
426   Объявляет — FText TextValue;
427   Объявляет — bool bInvalid = false;
428   Если (PCG::Private::IsOfTypes<ValueType, bool>())
430     Записывает в TextValue значение FText::FromString(LexToString(Value))
432   Иначе
432     Если (PCG::Private::IsOfTypes<ValueType, FString>())
434       Записывает в TextValue значение FText::FromString(Value)
436     Иначе
436       Если (PCG::Private::IsOfTypes<ValueType, FName>())
438         Записывает в TextValue значение FText::FromName(Value)
440       Иначе
440         Если (FTextAsNumberIsValid<ValueType>::value)
442           Записывает в TextValue значение FText::AsNumber(Value, &FNumberFormattingOptions::DefaultNoGrouping())
444         Иначе
446           Вызывает ensureMsgf(false, TEXT("Unsupported Data Type"))
447           Записывает в bInvalid значение true
450   Если (!bInvalid)
452     Объявляет — const FTextFilterString PointValue(TextValue.ToString());
453     Возвращает TextFilterUtils::TestComplexExpression(PointValue, InValue, InComparisonOperation, InTextComparisonMode)
457 Возвращает false
```

<a id="sym-585610"></a>

## SPCGEditorGraphAttributeListView::~SPCGEditorGraphAttributeListView

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 467 · function

```
SPCGEditorGraphAttributeListView::~SPCGEditorGraphAttributeListView()
```

AST · строки 467–475

```
469 Если (PCGEditorPtr.IsValid())
471   Вызывает PCGEditorPtr.Pin()->GetInspectionDataManager().OnInspectedStackChangedDelegate.RemoveAll(this)
474 Записывает в DataPtr значение nullptr
```

<a id="sym-585611"></a>

## SPCGEditorGraphAttributeListView::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 477 · function

```
void SPCGEditorGraphAttributeListView::Construct(const FArguments & InArgs,TSharedPtr<FPCGEditor> InPCGEditor)
```

AST · строки 477–771

```
479 Записывает в WidgetEntryNumber значение InArgs._WidgetEntryNumber
481 Вызывает check(InPCGEditor.IsValid())
483 Записывает в PCGEditorPtr значение InPCGEditor
484 Вызывает PCGEditorPtr.Pin()->GetInspectionDataManager().OnInspectedStackChangedDelegate.AddSP(this, &SPCGEditorGraphAttributeListView::OnInspectedStackChanged)
486 Записывает в TextFilter значение MakeShareable(new FTextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::Complex))
488 Вызывает ColumnWidthVisibilityCache.Empty(PCGEditorGraphAttributeListView::MaxNodeColumnWidthCachedItems)
490 Записывает в ListViewHeader значение CreateHeaderRowWidget()
492 Записывает в ListViewCommands значение MakeShareable(new FUICommandList)
493 Вызывает ListViewCommands->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SPCGEditorGraphAttributeListView::CopySelectionToClipboard), FCanExecuteAction::CreateSP(this, &SPCGEditorGraphAttributeListView::CanCopySelectionToClipboard))
497 Объявляет — const TSharedRef<SScrollBar> HorizontalScrollBar = SNew(SScrollBar) .Orientation(Orient_Horizontal) .Thickness(FVector2D(12.0f, 12.0f));
501 Объявляет — const TSharedRef<SScrollBar> VerticalScrollBar = SNew(SScrollBar) .Orientation(Orient_Vertical) .Thickness(FVector2D(12.0f, 12.0f));
505 Объявляет — auto VisibilityTest = [this]() { return (ListViewItems.IsEmpty() && ListViewHeader->GetColumns().IsEmpty()) ? EVisibility::Hidden : EVisibility::Visible; };
510 Вызывает SAssignNew(ListView, SListView<PCGListViewItemPtr>) .ListItemsSource(&ListViewItems) .HeaderRow(ListViewHeader) .OnGenerateRow(this, &SPCGEditorGraphAttributeListView::OnGenerateRow) .OnMouseButtonDoubleClick(this, &SPCGEditorGraphAttributeListView::OnItemDoubleClicked) .OnContextMenuOpening(this, &SPCGEditorGraphAttributeListView::OnItemsContextMenu) .AllowOverscroll(EAllowOverscroll::No) .ExternalScrollbar(VerticalScrollBar) .Visibility_Lambda(VisibilityTest) .OnKeyDownHandler(this, &SPCGEditorGraphAttributeListView::OnListViewKeyDown) .ConsumeMouseWheel(EConsumeMouseWheel::Always)
522 Операция — SAssignNew(PinComboBox, SComboBox<TSharedPtr<FPinComboBoxItem>>) .OptionsSource(&PinComboBoxItems) .OnGenerateWidget(this, &SPCGEditorGraphAttributeListView::OnGeneratePinWidget) .OnSelectionChanged(this, &SPCGEditorGraphAttributeListView::OnSelectionChangedPin) [ SNew(STextBlock) .Text(this, &SPCGEditorGraphAttributeListView::OnGenerateSelectedPinText) ]
531 Операция — SAssignNew(DataComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&DataComboBoxItems) .OnGenerateWidget(this, &SPCGEditorGraphAttributeListView::OnGenerateDataWidget) .OnSelectionChanged(this, &SPCGEditorGraphAttributeListView::OnSelectionChanged) [ SNew(STextBlock) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Text(this, &SPCGEditorGraphAttributeListView::OnGenerateSelectedDataText) ]
541 Операция — SAssignNew(DomainsComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&DomainsComboBoxItems) .OnGenerateWidget(this, &SPCGEditorGraphAttributeListView::OnGenerateDataWidget) .OnSelectionChanged(this, &SPCGEditorGraphAttributeListView::OnSelectionChanged) [ SNew(STextBlock) .Text(this, &SPCGEditorGraphAttributeListView::OnGenerateSelectedDomainText) ]
550 Объявляет — TSharedPtr<SLayeredImage> FilterImage = SNew(SLayeredImage) .Image(FAppStyle::Get().GetBrush("Icons.Filter")) .ColorAndOpacity(FSlateColor::UseForeground());
554 Вызывает FilterImage->AddLayer(TAttribute<const FSlateBrush*>(this, &SPCGEditorGraphAttributeListView::GetFilterBadgeIcon))
556 Объявляет — TSharedPtr<SButton> LockButton = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SPCGEditorGraphAttributeListView::OnLockClick) .ContentPadding(FMargin(4, 2)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("LockSelectionButton_ToolTip", "Locks the current attribute list view to this selection.")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SPCGEditorGraphAttributeListView::OnGetLockButtonImageResource) ];
569 Объявляет — TSharedPtr<SButton> FrameDataButton = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SPCGEditorGraphAttributeListView::OnFocusOnDataClicked) .IsEnabled(this, &SPCGEditorGraphAttributeListView::IsFocusOnDataEnabled) .ContentPadding(FMargin(4, 2)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("FocusOnDataButton_ToolTip", "Zoom to selected data.")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FPCGEditorStyle::Get().GetBrush("PCG.Editor.ZoomToSelection")) ];
583 Объявляет — TSharedPtr<SButton> OpenViewportButton = SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([this]() -> FReply { if (const TSharedPtr<const FPCGEditor> SharedPtr = PCGEditorPtr.Pin()) { SharedPtr->BringFocusToPanel(ViewportEditorPanel); bViewportNeedsRefresh = true; } return FReply::Handled(); }) .Visibility_Lambda([this]() { const TSharedPtr<const FPCGEditor> SharedPtr = PCGEditorPtr.Pin(); return (SharedPtr.IsValid() && SharedPtr->IsPanelCurrentlyOpen(ViewportEditorPanel)) ? EVisibility::Collapsed : EVisibility::Visible; }) .ContentPadding(FMargin(4, 2)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ToolTipText(LOCTEXT("OpenDataViewport_ToolTip", "Opens Data Viewport Panel.")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("ClassIcon.CameraComponent")) ];
610 Объявляет — TSharedPtr<SComboButton> FilterButton = SNew(SComboButton) .ForegroundColor(FSlateColor::UseStyle()) .HasDownArrow(false) .OnGetMenuContent(this, &SPCGEditorGraphAttributeListView::OnGenerateFilterMenu) .ContentPadding(1) .ButtonContent() [ FilterImage.ToSharedRef() ];
620 Объявляет — TSharedPtr<SComboButton> AdditionalOperationsButton = SNew(SComboButton) .ForegroundColor(FSlateColor::UseStyle()) .HasDownArrow(false) .OnGetMenuContent(this, &SPCGEditorGraphAttributeListView::OnGenerateAdditionalOperationsMenu) .ContentPadding(1) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::GetBrush("EditorViewportToolBar.OptionsDropdown")) .ColorAndOpacity(FSlateColor::UseForeground()) ];
632 Вызывает SAssignNew(SearchBoxWidget, SSearchBox) .MinDesiredWidth(100.0f) .InitialText(ActiveFilterText) .OnTextChanged(this, &SPCGEditorGraphAttributeListView::OnFilterTextChanged) .OnTextCommitted(this, &SPCGEditorGraphAttributeListView::OnFilterTextCommitted) .DelayChangeNotificationsWhileTyping(true) .DelayChangeNotificationsWhileTypingSeconds(0.5f)
640 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(1.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 0.0f) [ LockButton->AsShared() ] +SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 0.0f) [ FrameDataButton->AsShared() ] +SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 0.0f) [ OpenViewportButton->AsShared() ] +SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 0.0f) [ FilterButton->AsShared() ] +SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 0.0f) [ PinComboBox->AsShared() ] +SHorizontalBox::Slot() .MinWidth(100.0) .FillWidth(1.0) .Padding(1.0f, 0.0f) [ DataComboBox->AsShared() ] +SHorizontalBox::Slot() .AutoWidth() .Padding(1.0f, 0.0f) [ DomainsComboBox->AsShared() ] +SHorizontalBox::Slot() .MinWidth(100.0) .MaxWidth(300.0) .Padding(1.0f, 0.0f) [ SearchBoxWidget->AsShared() ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SPCGEditorGraphAttributeListView::OnNodeNameClicked) [ SAssignNew(NodeNameTextBlock, STextBlock) .Text(PCGEditorGraphAttributeListView::NoNodeInspectedText) .ToolTipText(PCGEditorGraphAttributeListView::NoNodeInspectedToolTip) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) .Padding(1.0f, 0.0f) [ AdditionalOperationsButton->AsShared() ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(4.0f, 0.0f) [ SAssignNew(InfoTextBlock, STextBlock) ] ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SScrollBox) .Orientation(Orient_Horizontal) .ExternalScrollbar(HorizontalScrollBar) +SScrollBox::Slot() [ ListView->AsShared() ] ] +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SCircularThrobber) .Radius(12.0f) .Visibility_Lambda([this](){return CurrentUpdateTask.IsValid() && !CurrentUpdateTask->IsCompleted() ? EVisibility::Visible : EVisibility::Hidden; }) ] ] +SHorizontalBox::Slot() .AutoWidth() [ VerticalScrollBar ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ HorizontalScrollBar ] ] ]
```

<a id="sym-585612"></a>

## SPCGEditorGraphAttributeListView::Construct::__anon8c921dc10702

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 506 · function

```
SPCGEditorGraphAttributeListView::Construct::__anon8c921dc10702()
```

Лямбда AST · строки 506–508

```
505 Захват лямбды — [this]
507 Возвращает (ListViewItems.IsEmpty() && ListViewHeader->GetColumns().IsEmpty()) ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-585613"></a>

## SPCGEditorGraphAttributeListView::Construct::__anon8c921dc10802

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 586 · function

```
FReply SPCGEditorGraphAttributeListView::Construct::__anon8c921dc10802()
```

Лямбда AST · строки 586–594

```
585 Захват лямбды — [this]
587 Если (const TSharedPtr<const FPCGEditor> SharedPtr = PCGEditorPtr.Pin())
589   Вызывает SharedPtr->BringFocusToPanel(ViewportEditorPanel)
590   Записывает в bViewportNeedsRefresh значение true
593 Возвращает FReply::Handled()
```

<a id="sym-585614"></a>

## SPCGEditorGraphAttributeListView::Construct::__anon8c921dc10902

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 596 · function

```
SPCGEditorGraphAttributeListView::Construct::__anon8c921dc10902()
```

Лямбда AST · строки 596–599

```
595 Захват лямбды — [this]
597 Объявляет — const TSharedPtr<const FPCGEditor> SharedPtr = PCGEditorPtr.Pin();
598 Возвращает (SharedPtr.IsValid() && SharedPtr->IsPanelCurrentlyOpen(ViewportEditorPanel)) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-585615"></a>

## SPCGEditorGraphAttributeListView::Construct::__anon8c921dc10a02

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 752 · function

```
SPCGEditorGraphAttributeListView::Construct::__anon8c921dc10a02()
```

Лямбда AST · строки 752–752

```
752 Захват лямбды — [this]
752 Возвращает CurrentUpdateTask.IsValid() && !CurrentUpdateTask->IsCompleted() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-585616"></a>

## SPCGEditorGraphAttributeListView::Tick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 773 · function

```
void SPCGEditorGraphAttributeListView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 773–778

```
775 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
777 Вызывает OnTick()
```

<a id="sym-585617"></a>

## SPCGEditorGraphAttributeListView::OnTick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 780 · function

```
void SPCGEditorGraphAttributeListView::OnTick()
```

AST · строки 780–856

```
782 Если (bNeedsRefresh)
784   Объявляет — bool bKeepSelection = !bPCGEditorGraphNodeChanged;
785   Записывает в bPCGEditorGraphNodeChanged значение false
787   Объявляет — bool bSelectionChanged = false;
788   Вызывает RefreshPinComboBox(bKeepSelection, bSelectionChanged)
791   Если (!ReadbackGPUData())
793     Завершает вызов без значения
796   Обновляет bKeepSelection операцией &= с !bSelectionChanged
798   Вызывает RefreshDataComboBox(bKeepSelection || bKeepDataComboBoxSelection)
799   Вызывает RefreshAttributeList()
801   Записывает в bKeepDataComboBoxSelection значение false
803   Записывает в bNeedsRefresh значение false
806 Если (bViewportNeedsRefresh)
808   Записывает в bViewportNeedsRefresh значение false
809   Вызывает RefreshViewport()
812 Если (CurrentUpdateTask.IsValid() && CurrentUpdateTask->IsCompleted())
815   Если (bShowDefaultValue && !ListViewItems.IsEmpty())
817     Записывает в FilteredListViewItems значение {ListViewItems[0]}
818     Вызывает FilteredListViewItems.Append(MoveTemp(CurrentUpdateTask->ListViewItems))
820   Иначе
822     Записывает в FilteredListViewItems значение CurrentUpdateTask->ListViewItems
825   Если (ListView.IsValid())
827     Вызывает ListView->SetItemsSource(&FilteredListViewItems)
828     Вызывает ListView->RequestListRefresh()
831     Объявляет — const int32 FilteredNum = bShowDefaultValue ? FMath::Max(FilteredListViewItems.Num() - 1, 0) : FilteredListViewItems.Num();
832     Объявляет — const int32 NonFilteredNum = bShowDefaultValue ? FMath::Max(ListViewItems.Num() - 1, 0) : ListViewItems.Num();
834     Вызывает InfoTextBlock->SetText(FText::Format(LOCTEXT("InfoTextBlockFmt", "Showing {0}/{1} entries"), FilteredNum, NonFilteredNum))
836     Если (PCGEditorGraphAttributeListView::IsGraphCacheDebuggingEnabled())
839       Объявляет — const FPCGDataCollection* InspectionData = GetInspectionData();
840       Объявляет — const int32 DataIndex = GetSelectedDataIndex();
841       Объявляет — const FPCGCrc Crc = (InspectionData && InspectionData->DataCrcs.IsValidIndex(DataIndex)) ? InspectionData->DataCrcs[DataIndex] : FPCGCrc(0);
842       Вызывает InfoTextBlock->SetText(FText::Format(PCGEditorGraphAttributeListView::CrcLabelFormat, InfoTextBlock->GetText(), Crc.GetValue()))
845     Если (DataPtr && DataPtr->HasCachedLastSelector())
847       Объявляет — const FText LastSelector = DataPtr->GetCachedLastSelector().GetDisplayText();
848       Вызывает InfoTextBlock->SetText(FText::Format(PCGEditorGraphAttributeListView::LastLabelFormat, InfoTextBlock->GetText(), LastSelector))
852   Вызывает CurrentUpdateTask.Reset()
855 Записывает в bTickForced значение false
```

<a id="sym-585618"></a>

## SPCGEditorGraphAttributeListView::ReadbackGPUData

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 858 · function

```
bool SPCGEditorGraphAttributeListView::ReadbackGPUData() const
```

AST · строки 858–879

```
860 Объявляет — bool bAllDataReady = true;
862 Если (const FPCGDataCollection* InspectionData = GetInspectionData())
864   Цикл — for (int32 DataIndex = 0; DataIndex < InspectionData->TaggedData.Num(); ++DataIndex)
866     Если (const UPCGProxyForGPUData* Proxy = Cast<UPCGProxyForGPUData>(InspectionData->TaggedData[DataIndex].Data))
869       Обновляет bAllDataReady операцией &= с Proxy->GetCPUData(/*InContext=*/nullptr).bComplete
871     Иначе
871       Если (const UPCGTexture2DSingleBaseData* TextureData = Cast<UPCGTexture2DSingleBaseData>(InspectionData->TaggedData[DataIndex].Data))
873         Обновляет bAllDataReady операцией &= с TextureData->RequestCPUReadback()
878 Возвращает bAllDataReady
```

<a id="sym-585619"></a>

## SPCGEditorGraphAttributeListView::RequestRefresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 881 · function

```
void SPCGEditorGraphAttributeListView::RequestRefresh()
```

AST с фрагментами · строки 881–911

```
883 Записывает в bNeedsRefresh значение true
885 Записывает в DataPtr значение nullptr
887 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-585620"></a>

## SPCGEditorGraphAttributeListView::RequestRefresh::__anon8c921dc10b02

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 898 · function

```
SPCGEditorGraphAttributeListView::RequestRefresh::__anon8c921dc10b02()
```

Лямбда AST · строки 898–904

```
897 Захват лямбды — [WeakThis=AsWeak()]
899 Если (SPCGEditorGraphAttributeListView* This = static_cast<SPCGEditorGraphAttributeListView*>(WeakThis.Pin().Get()))
901   Вызывает This->OnTick()
903 Возвращает false
```

<a id="sym-585621"></a>

## SPCGEditorGraphAttributeListView::RequestViewportRefresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 913 · function

```
void SPCGEditorGraphAttributeListView::RequestViewportRefresh()
```

AST · строки 913–917

```
915 Записывает в bViewportNeedsRefresh значение true
916 Записывает в bRefreshLoadHandles значение true
```

<a id="sym-585622"></a>

## SPCGEditorGraphAttributeListView::CreateHeaderRowWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 919 · function

```
TSharedRef<SHeaderRow> SPCGEditorGraphAttributeListView::CreateHeaderRowWidget() const
```

Возвращает результат SNew с аргументами SHeaderRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 919–922

```
921 Возвращает SNew(SHeaderRow)
```

<a id="sym-585623"></a>

## SPCGEditorGraphAttributeListView::GetExecutionSource

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 924 · function

```
TWeakInterfacePtr<IPCGGraphExecutionSource> SPCGEditorGraphAttributeListView::GetExecutionSource() const
```

AST · строки 924–927

```
926 Возвращает PCGEditorPtr.IsValid() ? PCGEditorPtr.Pin()->GetPCGSourceBeingInspected() : nullptr
```

<a id="sym-585624"></a>

## SPCGEditorGraphAttributeListView::OnInspectedStackChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 929 · function

```
void SPCGEditorGraphAttributeListView::OnInspectedStackChanged(const FPCGStack & InPCGStack)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 929–932

```
931 Вызывает RequestRefresh()
```

<a id="sym-585625"></a>

## SPCGEditorGraphAttributeListView::GetNodeBeingInspected

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 934 · function

```
UPCGEditorGraphNodeBase * SPCGEditorGraphAttributeListView::GetNodeBeingInspected() const
```

Возвращает результат PCGEditorGraphNode.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 934–937

```
936 Возвращает PCGEditorGraphNode.Get()
```

<a id="sym-585626"></a>

## SPCGEditorGraphAttributeListView::SetNodeBeingInspected

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 939 · function

```
void SPCGEditorGraphAttributeListView::SetNodeBeingInspected(UPCGEditorGraphNodeBase * InPCGEditorGraphNode)
```

AST · строки 939–972

```
941 Если (PCGEditorGraphNode == InPCGEditorGraphNode)
943   Завершает вызов без значения
946 Вызывает CacheColumnWidthVisibility()
948 Записывает в PCGEditorGraphNode значение InPCGEditorGraphNode
950 Если (PCGEditorGraphNode.IsValid())
952   Вызывает NodeNameTextBlock->SetText(PCGEditorGraphNode->GetNodeTitle(ENodeTitleType::ListView))
953   Вызывает NodeNameTextBlock->SetToolTipText(PCGEditorGraphNode->GetTooltipText())
955 Иначе
957   Вызывает NodeNameTextBlock->SetText(PCGEditorGraphAttributeListView::NoNodeInspectedText)
958   Вызывает NodeNameTextBlock->SetToolTipText(PCGEditorGraphAttributeListView::NoNodeInspectedToolTip)
962 Записывает в bIsLocked значение false
964 Записывает в bPCGEditorGraphNodeChanged значение true
966 Если (ViewportWidget.IsValid())
968   Вызывает ViewportWidget->OnNewNodeInspected()
971 Вызывает RequestRefresh()
```

<a id="sym-585627"></a>

## SPCGEditorGraphAttributeListView::SetViewportWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 974 · function

```
void SPCGEditorGraphAttributeListView::SetViewportWidget(TSharedPtr<SPCGEditorViewport> InViewportWidget,FName InViewportEditorPanel)
```

AST · строки 974–978

```
976 Записывает в ViewportWidget значение InViewportWidget
977 Записывает в ViewportEditorPanel значение InViewportEditorPanel
```

<a id="sym-585628"></a>

## SPCGEditorGraphAttributeListView::ResetViewport

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 980 · function

```
void SPCGEditorGraphAttributeListView::ResetViewport()
```

Передаёт управление ViewportWidget->ResetScene без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 980–983

```
982 Вызывает ViewportWidget->ResetScene()
```

<a id="sym-585629"></a>

## SPCGEditorGraphAttributeListView::AddReferencedObjects

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 985 · function

```
void SPCGEditorGraphAttributeListView::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 985–993

```
987 Вызывает Collector.AddReferencedObject(DataPtr)
989 Если (ViewportWidget)
991   Вызывает ViewportWidget->AddReferencedObjects(Collector)
```

<a id="sym-585630"></a>

## SPCGEditorGraphAttributeListView::GetInspectionDataPtr

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 995 · function

```
TSharedPtr<FPCGInspectionData> SPCGEditorGraphAttributeListView::GetInspectionDataPtr(const TSharedPtr<FPinComboBoxItem> & EditorPin) const
```

AST · строки 995–1011

```
997 Если (!EditorPin)
999   Возвращает nullptr
1002 Если (TSharedPtr<FPCGEditor> PCGEditor = PCGEditorPtr.Pin())
1004   Объявляет — const FPCGEditorInspectionDataEntrySetupParams Params{WidgetEntryNumber, PCGEditorGraphNode.Get(), EditorPin->PinIndex, EditorPin->bIsOutputPin};
1005   Возвращает PCGEditor->GetInspectionDataManager().GetInspectionDataPtr(Params)
1007 Иначе
1009   Возвращает nullptr
```

<a id="sym-585631"></a>

## SPCGEditorGraphAttributeListView::InspectData

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1013 · function

```
bool SPCGEditorGraphAttributeListView::InspectData(const TSharedPtr<FPinComboBoxItem> & EditorPin,TFunctionRef<void (const FPCGDataCollection &)> InspectFunc) const
```

AST · строки 1013–1029

```
1015 Если (!EditorPin)
1017   Возвращает false
1020 Если (TSharedPtr<FPCGEditor> PCGEditor = PCGEditorPtr.Pin())
1022   Объявляет — const FPCGEditorInspectionDataEntrySetupParams Params{ WidgetEntryNumber, PCGEditorGraphNode.Get(), EditorPin->PinIndex, EditorPin->bIsOutputPin };
1023   Возвращает PCGEditor->GetInspectionDataManager().InspectData(Params, InspectFunc)
1025 Иначе
1027   Возвращает false
```

<a id="sym-585632"></a>

## SPCGEditorGraphAttributeListView::GetInspectionData

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1031 · function

```
const FPCGDataCollection * SPCGEditorGraphAttributeListView::GetInspectionData() const
```

AST · строки 1031–1040

```
1033 Если (!PCGEditorPtr.IsValid())
1035   Возвращает nullptr
1038 Объявляет — const FPCGEditorInspectionDataEntry& Entry = PCGEditorPtr.Pin()->GetInspectionDataManager().GetInspectionEntry(WidgetEntryNumber);
1039 Возвращает &Entry.InspectionData
```

<a id="sym-585633"></a>

## SPCGEditorGraphAttributeListView::RefreshAttributeList

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1042 · function

```
void SPCGEditorGraphAttributeListView::RefreshAttributeList()
```

AST · строки 1042–1175

```
1045 Если (!IsOpen())
1047   Завершает вызов без значения
1050 Вызывает CacheColumnWidthVisibility()
1052 Записывает в HiddenAttributes значение ListViewHeader->GetHiddenColumnIds()
1055 Объявляет — static const TArray<PCGListViewItemPtr> EmptyList;
1056 Вызывает ListView->SetItemsSource(&EmptyList)
1058 Вызывает PCGColumnData.Empty()
1059 Вызывает ColumnsMaxWidthMapping.Empty()
1060 Вызывает ListViewItems.Empty()
1061 Вызывает ListViewHeader->ClearColumns()
1062 Вызывает InfoTextBlock->SetText(FText::GetEmpty())
1063 Записывает в DataPtr значение nullptr
1064 Записывает в bViewportNeedsRefresh значение true
1066 Объявляет — const FPCGDataCollection* InspectionData = GetInspectionData();
1067 Если (!InspectionData)
1069   Завершает вызов без значения
1072 Объявляет — const int32 DataIndex = GetSelectedDataIndex();
1073 Если (!InspectionData->TaggedData.IsValidIndex(DataIndex))
1075   Завершает вызов без значения
1078 Объявляет — const int32 DomainIndex = GetSelectedDomainIndex();
1079 Если (!DomainsComboBoxIds.IsValidIndex(DomainIndex))
1081   Завершает вызов без значения
1084 Объявляет — const FPCGTaggedData& TaggedData = InspectionData->TaggedData[DataIndex];
1085 Объявляет — const UPCGData* PCGData = TaggedData.Data;
1086 Объявляет — const FPCGMetadataDomainID& MetadataDomainID = DomainsComboBoxIds[DomainIndex];
1087 Объявляет — const FPCGCrc Crc = InspectionData->DataCrcs.IsValidIndex(DataIndex) ? InspectionData->DataCrcs[DataIndex] : FPCGCrc(0);
1089 Если (!PCGData)
1091   Завершает вызов без значения
1095 Объявляет — const UPCGProxyForGPUData* Proxy = Cast<UPCGProxyForGPUData>(PCGData);
1096 Если (Proxy)
1098   Объявляет — UPCGProxyForGPUData::FReadbackResult Result = Proxy->GetCPUData(/*InContext=*/nullptr);
1100   Если (!Result.bComplete)
1103     Записывает в bNeedsRefresh значение true
1104     Завершает вызов без значения
1107   Если (!Result.TaggedData.Data)
1109     Завершает вызов без значения
1112   Записывает в PCGData значение Result.TaggedData.Data
1114 Иначе
1114   Если (const UPCGTexture2DSingleBaseData* TextureData = Cast<UPCGTexture2DSingleBaseData>(PCGData))
1116     Если (!TextureData->RequestCPUReadback())
1118       Записывает в bNeedsRefresh значение true
1119       Завершает вызов без значения
1123 Объявляет — const FPCGDataVisualizationRegistry& DataVisRegistry = FPCGModule::GetConstPCGDataVisualizationRegistry();
1124 Объявляет — const UPCGData* DataToVisualize = PCGData;
1126 Если (const IPCGDataVisualization* DataVisualization = DataVisRegistry.GetDataVisualization(PCGData->GetClass()))
1128   Объявляет — const FPCGTableVisualizerInfo TableVisualizerInfo = DataVisualization->GetTableVisualizerInfoWithDomain(PCGData, MetadataDomainID);
1129   Записывает в DataToVisualize значение TableVisualizerInfo.Data
1131   Объявляет — int32 NumEntries = 0;
1133   Перебор — for (const FPCGTableVisualizerColumnInfo& ColumnInfo : TableVisualizerInfo.ColumnInfos)
1135     Вызывает AddColumn(ColumnInfo)
1136     Записывает в NumEntries значение FMath::Max(NumEntries, ColumnInfo.AccessorKeys.IsValid() ? ColumnInfo.AccessorKeys->GetNum() : 0)
1139   Записывает в SortingColumn значение TableVisualizerInfo.SortingColumn
1140   Записывает в SortMode значение (EColumnSortMode::Type)TableVisualizerInfo.SortingMode
1141   Записывает в FocusOnDataCallback значение TableVisualizerInfo.FocusOnDataCallback
1143   Вызывает ListViewItems.Reserve(NumEntries)
1145   Объявляет — int32 StartIndex = bShowDefaultValue ? -1 : 0;
1147   Цикл — for (int32 Index = StartIndex; Index < NumEntries; ++Index)
1149     Объявляет — PCGListViewItemPtr ListViewItem = MakeShared<FPCGListViewItem>();
1150     Записывает в ListViewItem->Index значение Index
1151     Вызывает ListViewItems.Add(ListViewItem)
1154 Иначе
1156   Записывает в SortingColumn значение NAME_None
1157   Записывает в SortMode значение EColumnSortMode::Type::Ascending
1158   Вызывает FocusOnDataCallback.Reset()
1161 Если (DataPtr.Get() != DataToVisualize)
1164   Записывает в bRefreshLoadHandles значение true
1167 Записывает в DataPtr значение DataToVisualize
1169 Вызывает ListView->SetItemsSource(&ListViewItems)
1170 Вызывает ListView->RequestListRefresh()
1172 Вызывает RestoreColumnWidthVisibility()
1174 Вызывает LaunchUpdateTask()
```

<a id="sym-585634"></a>

## SPCGEditorGraphAttributeListView::RefreshPinComboBox

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1177 · function

```
void SPCGEditorGraphAttributeListView::RefreshPinComboBox(bool bKeepSelection,bool & OutSelectionChanged)
```

AST · строки 1177–1232

```
1179 Записывает в OutSelectionChanged значение !bKeepSelection
1180 Объявляет — const int32 PinComboBoxItemSelectedIndex = bKeepSelection ? PinComboBoxItems.IndexOfByKey(PinComboBox->GetSelectedItem()) : INDEX_NONE;
1181 Вызывает PinComboBoxItems.Empty()
1182 Вызывает PinComboBox->ClearSelection()
1183 Вызывает PinComboBox->RefreshOptions()
1185 Объявляет — const UPCGNode* PCGNode = PCGEditorGraphNode.IsValid() ? PCGEditorGraphNode->GetPCGNode() : nullptr;
1186 Если (!PCGNode)
1188   Завершает вызов без значения
1193 Объявляет — auto PopulatePins = []( const TArray<TObjectPtr<UPCGPin>>& InPins, const FString& InFormatText, TArray<TSharedPtr<FPinComboBoxItem>>& InOutItems, int32* OutFirstConnectedItemIndex) { for (int32 PinIndex = 0; PinIndex < InPins.Num(); ++PinIndex) { const UPCGPin* PCGPin = InPins[PinIndex]; const bool bIsOutputPin = PCGPin->IsOutputPin(); // Pin is included in list if it is connected, or if it is an output pin. if ((PCGPin->IsConnected() || bIsOutputPin) && !PCGPin->Properties.bInvisiblePin && !PCGPin->Properties.IsDatalessPin()) { FString ItemName = FString::Format(*InFormatText, { PCGPin->Properties.Label.ToString() }); InOutItems.Add(MakeShared<FPinComboBoxItem>(FName(ItemName), PinIndex, bIsOutputPin)); // Look for first connected, null pointer once found so only first is taken. if (OutFirstConnectedItemIndex && PCGPin->IsConnected()) { *OutFirstConnectedItemIndex = InOutItems.Num() - 1; OutFirstConnectedItemIndex = nullptr; } } } };
1220 Объявляет — int32 FirstConnectedItemIndex = 0;
1221 Вызывает PopulatePins(PCGNode->GetOutputPins(), TEXT("Output: {0}"), PinComboBoxItems, &FirstConnectedItemIndex)
1222 Вызывает PopulatePins(PCGNode->GetInputPins(), TEXT("Input: {0}"), PinComboBoxItems, nullptr)
1224 Объявляет — bool bResetDataComboBoxItemsSelectedIndex = true;
1225 Объявляет — int32 SelectedIndex = PinComboBoxItems.IsValidIndex(PinComboBoxItemSelectedIndex) ? PinComboBoxItemSelectedIndex : FirstConnectedItemIndex;
1226 Если (PinComboBoxItems.Num() > 0 && ensure(PinComboBoxItems.IsValidIndex(SelectedIndex)))
1228   Вызывает PinComboBox->SetSelectedItem(PinComboBoxItems[SelectedIndex])
1230   Записывает в OutSelectionChanged значение SelectedIndex != PinComboBoxItemSelectedIndex
```

<a id="sym-585635"></a>

## SPCGEditorGraphAttributeListView::RefreshPinComboBox::__anon8c921dc10c02

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1198 · function

```
SPCGEditorGraphAttributeListView::RefreshPinComboBox::__anon8c921dc10c02( const TArray<TObjectPtr<UPCGPin>>& InPins, const FString& InFormatText, TArray<TSharedPtr<FPinComboBoxItem>>& InOutItems, int32* OutFirstConnectedItemIndex)
```

Лямбда AST · строки 1198–1217

```
1193 Захват лямбды — []
1199 Цикл — for (int32 PinIndex = 0; PinIndex < InPins.Num(); ++PinIndex)
1201   Объявляет — const UPCGPin* PCGPin = InPins[PinIndex];
1202   Объявляет — const bool bIsOutputPin = PCGPin->IsOutputPin();
1204   Если ((PCGPin->IsConnected() || bIsOutputPin) && !PCGPin->Properties.bInvisiblePin && !PCGPin->Properties.IsDatalessPin())
1206     Объявляет — FString ItemName = FString::Format(*InFormatText, { PCGPin->Properties.Label.ToString() });
1207     Вызывает InOutItems.Add(MakeShared<FPinComboBoxItem>(FName(ItemName), PinIndex, bIsOutputPin))
1210     Если (OutFirstConnectedItemIndex && PCGPin->IsConnected())
1212       Записывает в *OutFirstConnectedItemIndex значение InOutItems.Num() - 1
1213       Записывает в OutFirstConnectedItemIndex значение nullptr
```

<a id="sym-585636"></a>

## SPCGEditorGraphAttributeListView::RefreshDataComboBox

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1234 · function

```
void SPCGEditorGraphAttributeListView::RefreshDataComboBox(bool bKeepSelection)
```

AST · строки 1234–1301

```
1239 Если (!DataComboBoxItems.IsEmpty())
1241   Записывает в DataComboBoxItemsSelectedIndex значение GetSelectedDataIndex()
1244 Если (!bKeepSelection)
1246   Записывает в DataComboBoxItemsSelectedIndex значение INDEX_NONE
1249 Вызывает DataComboBoxItems.Empty()
1250 Вызывает DataComboBox->ClearSelection()
1251 Вызывает DataComboBox->RefreshOptions()
1253 Объявляет — const FPCGDataCollection* InspectionData = GetInspectionData();
1254 Если (!InspectionData)
1256   Вызывает RefreshDomainComboBox(bKeepSelection)
1257   Завершает вызов без значения
1260 Цикл — for (int32 TaggedDataIndex = 0; TaggedDataIndex < InspectionData->TaggedData.Num(); ++TaggedDataIndex)
1262   Объявляет — const FPCGTaggedData& TaggedData = InspectionData->TaggedData[TaggedDataIndex];
1263   Объявляет — const UPCGData* Data = TaggedData.Data;
1265   Если (const UPCGProxyForGPUData* ProxyData = Cast<UPCGProxyForGPUData>(Data))
1267     Объявляет — UPCGProxyForGPUData::FReadbackResult Readback = ProxyData->GetCPUData(nullptr);
1268     Если (ensure(Readback.bComplete))
1270       Записывает в Data значение Readback.TaggedData.Data
1274   Объявляет — FString ItemName = FString::Format( TEXT("[{0}] {1}"), { FText::AsNumber(TaggedDataIndex).ToString(), (Data ? Data->GetClass()->GetDisplayNameText().ToString(): TEXT("No Data")) });
1278   Если (!TaggedData.Tags.IsEmpty())
1280     Вызывает ItemName.Append(FString::Format(TEXT(": ({0})"), { FString::Join(TaggedData.Tags, TEXT(", ")) }))
1283   Вызывает DataComboBoxItems.Add(MakeShared<FString>(ItemName))
1286 Объявляет — bool bKeepDomainComboBox = false;
1288 Если (DataComboBoxItems.IsValidIndex(DataComboBoxItemsSelectedIndex))
1290   Вызывает DataComboBox->SetSelectedItem(DataComboBoxItems[DataComboBoxItemsSelectedIndex])
1291   Записывает в bKeepDomainComboBox значение true
1293 Иначе
1293   Если (DataComboBoxItems.Num() > 0)
1295     Вызывает DataComboBox->SetSelectedItem(DataComboBoxItems[0])
1298 Записывает в DataComboBoxItemsSelectedIndex значение INDEX_NONE
1300 Вызывает RefreshDomainComboBox(bKeepDomainComboBox)
```

<a id="sym-585637"></a>

## SPCGEditorGraphAttributeListView::RefreshDomainComboBox

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1303 · function

```
void SPCGEditorGraphAttributeListView::RefreshDomainComboBox(bool bKeepSelection)
```

AST · строки 1303–1387

```
1308 Если (!DomainsComboBoxItems.IsEmpty())
1310   Объявляет — const int32 SelectedDomainIndex = GetSelectedDomainIndex();
1311   Записывает в DomainsComboBoxItemsSelectedDomain значение DomainsComboBoxIds.IsValidIndex(SelectedDomainIndex) ? DomainsComboBoxIds[SelectedDomainIndex] : PCGMetadataDomainID::Invalid
1314 Если (!bKeepSelection)
1316   Записывает в DomainsComboBoxItemsSelectedDomain значение PCGMetadataDomainID::Invalid
1319 Вызывает DomainsComboBoxItems.Empty()
1320 Вызывает DomainsComboBoxIds.Empty()
1321 Вызывает DomainsComboBox->ClearSelection()
1322 Вызывает DomainsComboBox->RefreshOptions()
1324 Объявляет — const FPCGDataCollection* InspectionData = GetInspectionData();
1325 Если (!InspectionData)
1327   Завершает вызов без значения
1330 Объявляет — const int32 DataIndex = GetSelectedDataIndex();
1331 Если (!InspectionData->TaggedData.IsValidIndex(DataIndex))
1333   Завершает вызов без значения
1336 Объявляет — const FPCGTaggedData& TaggedData = InspectionData->TaggedData[DataIndex];
1337 Объявляет — const UPCGData* PCGData = TaggedData.Data;
1339 Если (const UPCGProxyForGPUData* ProxyData = Cast<UPCGProxyForGPUData>(PCGData))
1341   Объявляет — UPCGProxyForGPUData::FReadbackResult Readback = ProxyData->GetCPUData(nullptr);
1342   Если (ensure(Readback.bComplete))
1344     Записывает в PCGData значение Readback.TaggedData.Data
1348 Если (!PCGData)
1350   Завершает вызов без значения
1353 Объявляет — const FPCGDataVisualizationRegistry& DataVisRegistry = FPCGModule::GetConstPCGDataVisualizationRegistry();
1355 Объявляет — const IPCGDataVisualization* DataVisualization = DataVisRegistry.GetDataVisualization(PCGData->GetClass());
1356 Если (!DataVisualization)
1358   Завершает вызов без значения
1361 Объявляет — const FPCGMetadataDomainID DefaultDomainID = DataVisualization->GetDefaultDomainForInspection(PCGData);
1362 Объявляет — int32 DefaultIndex = 0;
1363 Объявляет — int32 PreviousDomainIndex = INDEX_NONE;
1364 Перебор — for (const FPCGMetadataDomainID& DomainID : DataVisualization->GetAllSupportedDomainsForInspection(PCGData))
1366   Если (DomainsComboBoxItemsSelectedDomain == DomainID)
1368     Записывает в PreviousDomainIndex значение DomainsComboBoxItems.Num()
1371   Если (DomainID == DefaultDomainID)
1373     Записывает в DefaultIndex значение DomainsComboBoxItems.Num()
1376   Вызывает DomainsComboBoxItems.Add(MakeShared<FString>(DataVisualization->GetDomainDisplayNameForInspection(PCGData, DomainID)))
1377   Вызывает DomainsComboBoxIds.Add(DomainID)
1380 Если (DomainsComboBoxItems.Num() > 0)
1382   Объявляет — const int32 Index = PreviousDomainIndex != INDEX_NONE ? PreviousDomainIndex : DefaultIndex;
1383   Вызывает DomainsComboBox->SetSelectedItem(DomainsComboBoxItems[Index])
1386 Записывает в DomainsComboBoxItemsSelectedDomain значение PCGMetadataDomainID::Invalid
```

<a id="sym-585638"></a>

## SPCGEditorGraphAttributeListView::RefreshViewport

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1389 · function

```
void SPCGEditorGraphAttributeListView::RefreshViewport()
```

AST · строки 1389–1495

```
1391 Если (!IsViewportOpen())
1393   Завершает вызов без значения
1396 Вызывает ResetViewport()
1398 Объявляет — const FPCGDataCollection* InspectionData = GetInspectionData();
1399 Если (!InspectionData)
1401   Завершает вызов без значения
1404 Объявляет — const int32 DataIndex = GetSelectedDataIndex();
1405 Если (!InspectionData->TaggedData.IsValidIndex(DataIndex))
1407   Завершает вызов без значения
1410 Объявляет — const int32 DomainIndex = GetSelectedDomainIndex();
1411 Если (!DomainsComboBoxIds.IsValidIndex(DomainIndex))
1413   Завершает вызов без значения
1416 Объявляет — const UPCGData* Data = InspectionData->TaggedData[DataIndex].Data;
1418 Если (!Data)
1420   Завершает вызов без значения
1424 Если (const UPCGProxyForGPUData* Proxy = Cast<UPCGProxyForGPUData>(Data))
1426   Объявляет — UPCGProxyForGPUData::FReadbackResult Result = Proxy->GetCPUData(/*InContext=*/nullptr);
1428   Если (!Result.bComplete)
1431     Записывает в bViewportNeedsRefresh значение true
1432     Завершает вызов без значения
1435   Если (!Result.TaggedData.Data)
1437     Завершает вызов без значения
1440   Записывает в Data значение Result.TaggedData.Data
1442 Иначе
1442   Если (const UPCGTexture2DSingleBaseData* TextureData = Cast<UPCGTexture2DSingleBaseData>(Data))
1444     Если (!TextureData->RequestCPUReadback())
1446       Записывает в bViewportNeedsRefresh значение true
1447       Завершает вызов без значения
1451 Объявляет — const FPCGDataVisualizationRegistry& DataVisRegistry = FPCGModule::GetConstPCGDataVisualizationRegistry();
1452 Объявляет — const IPCGDataVisualization* DataVisualization = DataVisRegistry.GetDataVisualization(Data->GetClass());
1454 Если (!DataVisualization)
1456   Завершает вызов без значения
1459 Если (bRefreshLoadHandles)
1461   Записывает в LoadHandles значение DataVisualization->LoadRequiredResources(Data)
1464 Объявляет — bool bAllResourcesLoaded = true;
1465 Объявляет — TArray<UObject*> LoadedResources;
1467 Перебор — for (TSharedPtr<FStreamableHandle> LoadHandle : LoadHandles)
1469   Если (!LoadHandle.IsValid())
1471     Переходит к следующей итерации — continue;
1474   Если (LoadHandle->HasLoadCompleted())
1476     Вызывает LoadedResources.Add(LoadHandle->GetLoadedAsset())
1478   Иначе
1480     Записывает в bAllResourcesLoaded значение false
1484 Если (!bAllResourcesLoaded)
1487   Записывает в bViewportNeedsRefresh значение true
1488   Завершает вызов без значения
1491 Объявляет — const UPCGNode* PCGNode = PCGEditorGraphNode.IsValid() ? PCGEditorGraphNode->GetPCGNode() : nullptr;
1492 Объявляет — const UPCGSettingsInterface* Settings = PCGNode ? PCGNode->GetSettingsInterface() : nullptr;
1494 Вызывает ViewportWidget->SetupScene(LoadedResources, DataVisualization->GetViewportSetupFunc(Settings, Data))
```

<a id="sym-585639"></a>

## SPCGEditorGraphAttributeListView::LaunchUpdateTask

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1497 · function

```
void SPCGEditorGraphAttributeListView::LaunchUpdateTask()
```

AST · строки 1497–1510

```
1503 Вызывает CurrentUpdateTask.Reset()
1504 Записывает в CurrentUpdateTask значение MakeShared<FPCGListViewUpdater>(bShowDefaultValue ? MakeArrayView(ListViewItems).RightChop(1) : MakeArrayView(ListViewItems), PCGColumnData, SortMode, SortingColumn, TextFilter)
1509 Вызывает CurrentUpdateTask->Launch()
```

<a id="sym-585640"></a>

## SPCGEditorGraphAttributeListView::GetFilterBadgeIcon

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1512 · function

```
const FSlateBrush * SPCGEditorGraphAttributeListView::GetFilterBadgeIcon() const
```

AST · строки 1512–1523

```
1514 Перебор — for (const SHeaderRow::FColumn& Column : ListViewHeader->GetColumns())
1516   Если (!Column.bIsVisible)
1518     Возвращает FAppStyle::Get().GetBrush("Icons.BadgeModified")
1522 Возвращает nullptr
```

<a id="sym-585641"></a>

## SPCGEditorGraphAttributeListView::OnGenerateFilterMenu

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1525 · function

```
TSharedRef<SWidget> SPCGEditorGraphAttributeListView::OnGenerateFilterMenu()
```

AST · строки 1525–1558

```
1527 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
1529 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleAllAttributes", "Toggle All"), LOCTEXT("ToggleAllAttributesTooltip", "Toggle visibility for all attributes"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SPCGEditorGraphAttributeListView::ToggleAllAttributes), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SPCGEditorGraphAttributeListView::GetAnyAttributeEnabledState)), NAME_None, EUserInterfaceActionType::ToggleButton)
1539 Вызывает MenuBuilder.AddSeparator()
1541 Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = ListViewHeader->GetColumns();
1542 Объявляет — TArray<FName> HiddenColumns = ListViewHeader->GetHiddenColumnIds();
1544 Перебор — for (const SHeaderRow::FColumn& Column : Columns)
1546   Вызывает MenuBuilder.AddMenuEntry( Column.DefaultText, Column.DefaultTooltip, FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SPCGEditorGraphAttributeListView::ToggleAttribute, Column.ColumnId), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SPCGEditorGraphAttributeListView::IsAttributeEnabled, Column.ColumnId)), NAME_None, EUserInterfaceActionType::ToggleButton)
1557 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-585642"></a>

## SPCGEditorGraphAttributeListView::OnGenerateAdditionalOperationsMenu

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1560 · function

```
TSharedRef<SWidget> SPCGEditorGraphAttributeListView::OnGenerateAdditionalOperationsMenu()
```

AST · строки 1560–1624

```
1562 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
1564 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SaveThisData", "Save this data"), LOCTEXT("SaveThisDataTooltip", "Saves this data to a PCG Data Asset."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Download"), FUIAction(FExecuteAction::CreateSP(this, &SPCGEditorGraphAttributeListView::SaveData, true, true), FCanExecuteAction::CreateSP(this, &SPCGEditorGraphAttributeListView::CanSaveData, true, true)), NAME_None, EUserInterfaceActionType::Button)
1573 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SaveThisPinData", "Save pin data"), LOCTEXT("SaveThisPinDataTooltip", "Saves all data from the selected pin to a PCG Data Asset."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Download"), FUIAction(FExecuteAction::CreateSP(this, &SPCGEditorGraphAttributeListView::SaveData, true, false), FCanExecuteAction::CreateSP(this, &SPCGEditorGraphAttributeListView::CanSaveData, true, false)), NAME_None, EUserInterfaceActionType::Button)
1582 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SaveAllData", "Save all"), LOCTEXT("SaveAllDataTooltip", "Saves all the input or output data to a PCG Data Asset."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Download"), FUIAction(FExecuteAction::CreateSP(this, &SPCGEditorGraphAttributeListView::SaveData, false, false), FCanExecuteAction::CreateSP(this, &SPCGEditorGraphAttributeListView::CanSaveData, false, false)), NAME_None, EUserInterfaceActionType::Button)
1591 Вызывает MenuBuilder.AddSeparator()
1593 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ResetDefaultWidth", "Reset columns to default width"), LOCTEXT("ResetDefaultWidthTooltip", "Resets all the columns width to their default."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SPCGEditorGraphAttributeListView::ResetColumnsWidthToDefault)), NAME_None, EUserInterfaceActionType::Button)
1601 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ExpendMaxWidth", "Expend columns to max width"), LOCTEXT("ExpendMaxWidthTooltip", "Expends all the columns width to their maximum to see their content."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SPCGEditorGraphAttributeListView::ExpendAllColumnToMaxWidth)), NAME_None, EUserInterfaceActionType::Button)
1609 Вызывает MenuBuilder.AddSeparator()
1611 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowDefaultValue", "Show Default Value for Attributes"), LOCTEXT("ShowDefaultValueTooltip", "[ADVANCED] For all non-$ attributes, show the underlying default value. For all $ attributes, it will be 0. Stick at the top"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SPCGEditorGraphAttributeListView::OnToggleShowDefaultValue), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SPCGEditorGraphAttributeListView::IsShowingDefaultValue) ), NAME_None, EUserInterfaceActionType::ToggleButton)
1623 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-585643"></a>

## SPCGEditorGraphAttributeListView::BuildDataCollectionForSave

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1626 · function

```
bool SPCGEditorGraphAttributeListView::BuildDataCollectionForSave(bool bUsePinComboIndex,bool bUseDataComboIndex,FPCGDataCollection * OutSaveData) const
```

AST · строки 1626–1681

```
1629 Объявляет — bool bDataToSave = false;
1632 Вызывает check(!bUseDataComboIndex || bUsePinComboIndex)
1634 Если (!bUsePinComboIndex)
1636   Перебор — for (const auto& PinComboBoxItem : PinComboBoxItems)
1638     Вызывает InspectData(PinComboBoxItem, [&bDataToSave, OutSaveData](const FPCGDataCollection& InspectionData) { if(InspectionData.TaggedData.Num() > 0) { bDataToSave = true; } if (OutSaveData) { OutSaveData->TaggedData.Append(InspectionData.TaggedData); } })
1652 Иначе
1654   Если (const FPCGDataCollection* PinInspectionData = GetInspectionData())
1656     Если (!bUseDataComboIndex)
1658       Если (PinInspectionData->TaggedData.Num() > 0)
1660         Записывает в bDataToSave значение true
1663       Если (OutSaveData)
1665         Записывает в *OutSaveData значение *PinInspectionData
1668     Иначе
1668       Если (int SelectedIndex = GetSelectedDataIndex(); PinInspectionData->TaggedData.IsValidIndex(SelectedIndex))
1670         Записывает в bDataToSave значение true
1672         Если (OutSaveData)
1674           Вызывает OutSaveData->TaggedData.Add(PinInspectionData->TaggedData[SelectedIndex])
1680 Возвращает bDataToSave
```

<a id="sym-585644"></a>

## SPCGEditorGraphAttributeListView::BuildDataCollectionForSave::__anon8c921dc10d02

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1639 · function

```
SPCGEditorGraphAttributeListView::BuildDataCollectionForSave::__anon8c921dc10d02(const FPCGDataCollection& InspectionData)
```

Лямбда AST · строки 1639–1649

```
1638 Захват лямбды — [&bDataToSave, OutSaveData]
1640 Если (InspectionData.TaggedData.Num() > 0)
1642   Записывает в bDataToSave значение true
1645 Если (OutSaveData)
1647   Вызывает OutSaveData->TaggedData.Append(InspectionData.TaggedData)
```

<a id="sym-585645"></a>

## SPCGEditorGraphAttributeListView::SaveData

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1683 · function

```
void SPCGEditorGraphAttributeListView::SaveData(bool bUsePinComboIndex,bool bUseDataComboIndex)
```

AST · строки 1683–1698

```
1686 Объявляет — FPCGInspectionData SaveData;
1687 Записывает в SaveData.Data значение MakeShared<FPCGDataCollection>()
1688 Если (!BuildDataCollectionForSave(bUsePinComboIndex, bUseDataComboIndex, SaveData.Data.Get()))
1690   Завершает вызов без значения
1693 Объявляет — UPCGDataCollectionExporter* Exporter = NewObject<UPCGDataCollectionExporter>();
1694 Записывает в Exporter->Data значение *SaveData.Data
1696 Объявляет — FPCGAssetExporterParameters Parameters;
1697 Вызывает UPCGAssetExporterUtils::CreateAsset(Exporter, Parameters)
```

<a id="sym-585646"></a>

## SPCGEditorGraphAttributeListView::CanSaveData

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1700 · function

```
bool SPCGEditorGraphAttributeListView::CanSaveData(bool bUsePinComboIndex,bool bUseDataComboIndex) const
```

Возвращает результат BuildDataCollectionForSave с аргументами bUsePinComboIndex, bUseDataComboIndex, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1700–1704

```
1703 Возвращает BuildDataCollectionForSave(bUsePinComboIndex, bUseDataComboIndex, nullptr)
```

<a id="sym-585647"></a>

## SPCGEditorGraphAttributeListView::OnGenerateSelectedPinText

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1706 · function

```
FText SPCGEditorGraphAttributeListView::OnGenerateSelectedPinText() const
```

AST · строки 1706–1716

```
1708 Если (const TSharedPtr<FPinComboBoxItem> SelectedPin = PinComboBox->GetSelectedItem())
1710   Возвращает FText::FromName(SelectedPin->Name)
1712 Иначе
1714   Возвращает PCGEditorGraphAttributeListView::NoPinAvailableText
```

<a id="sym-585648"></a>

## SPCGEditorGraphAttributeListView::OnSelectionChangedPin

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1718 · function

```
void SPCGEditorGraphAttributeListView::OnSelectionChangedPin(TSharedPtr<FPinComboBoxItem> InItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 1718–1732

```
1720 Объявляет — TSharedPtr<FPinComboBoxItem> SelectedPin = PinComboBox->GetSelectedItem();
1723 Объявляет — const FPCGEditorInspectionDataEntrySetupParams Params{WidgetEntryNumber, PCGEditorGraphNode.Get(), SelectedPin ? SelectedPin->PinIndex : INDEX_NONE, SelectedPin ? SelectedPin->bIsOutputPin : false};
1725 Если (PCGEditorPtr.IsValid())
1727   Вызывает PCGEditorPtr.Pin()->GetInspectionDataManager().SetupInspectionEntry(Params)
1730 Записывает в bKeepDataComboBoxSelection значение InSelectInfo == ESelectInfo::Direct
1731 Вызывает RequestRefresh()
```

<a id="sym-585649"></a>

## SPCGEditorGraphAttributeListView::OnGeneratePinWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1734 · function

```
TSharedRef<SWidget> SPCGEditorGraphAttributeListView::OnGeneratePinWidget(TSharedPtr<FPinComboBoxItem> InItem) const
```

AST · строки 1734–1737

```
1736 Возвращает SNew(STextBlock).Text(FText::FromName(InItem.IsValid() ? InItem->Name : NAME_None))
```

<a id="sym-585650"></a>

## SPCGEditorGraphAttributeListView::OnGenerateDataWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1739 · function

```
TSharedRef<SWidget> SPCGEditorGraphAttributeListView::OnGenerateDataWidget(TSharedPtr<FString> InItem) const
```

AST · строки 1739–1742

```
1741 Возвращает SNew(STextBlock).Text(InItem.IsValid() ? FText::FromString(*InItem) : FText()).OverflowPolicy(ETextOverflowPolicy::Ellipsis)
```

<a id="sym-585651"></a>

## SPCGEditorGraphAttributeListView::OnSelectionChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1744 · function

```
void SPCGEditorGraphAttributeListView::OnSelectionChanged(TSharedPtr<FString> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 1744–1750

```
1746 Если (SelectInfo != ESelectInfo::Direct)
1748   Вызывает RefreshAttributeList()
```

<a id="sym-585652"></a>

## SPCGEditorGraphAttributeListView::OnGenerateSelectedDataText

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1752 · function

```
FText SPCGEditorGraphAttributeListView::OnGenerateSelectedDataText() const
```

AST · строки 1752–1762

```
1754 Если (const TSharedPtr<FString> SelectedDataName = DataComboBox->GetSelectedItem())
1756   Возвращает FText::FromString(*SelectedDataName)
1758 Иначе
1760   Возвращает PCGEditorGraphAttributeListView::NoDataAvailableText
```

<a id="sym-585653"></a>

## SPCGEditorGraphAttributeListView::OnGenerateSelectedDomainText

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1764 · function

```
FText SPCGEditorGraphAttributeListView::OnGenerateSelectedDomainText() const
```

AST · строки 1764–1774

```
1766 Если (const TSharedPtr<FString> SelectedDataName = DomainsComboBox->GetSelectedItem())
1768   Возвращает FText::FromString(*SelectedDataName)
1770 Иначе
1772   Возвращает PCGEditorGraphAttributeListView::NoDataAvailableText
```

<a id="sym-585654"></a>

## SPCGEditorGraphAttributeListView::GetSelectedDataIndex

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1776 · function

```
int32 SPCGEditorGraphAttributeListView::GetSelectedDataIndex() const
```

AST · строки 1776–1785

```
1778 Объявляет — int32 Index = INDEX_NONE;
1779 Если (const TSharedPtr<FString> SelectedItem = DataComboBox->GetSelectedItem())
1781   Вызывает DataComboBoxItems.Find(SelectedItem, Index)
1784 Возвращает Index
```

<a id="sym-585655"></a>

## SPCGEditorGraphAttributeListView::GetSelectedDomainIndex

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1787 · function

```
int32 SPCGEditorGraphAttributeListView::GetSelectedDomainIndex() const
```

AST · строки 1787–1796

```
1789 Объявляет — int32 Index = INDEX_NONE;
1790 Если (const TSharedPtr<FString> SelectedItem = DomainsComboBox->GetSelectedItem())
1792   Вызывает DomainsComboBoxItems.Find(SelectedItem, Index)
1795 Возвращает Index
```

<a id="sym-585656"></a>

## SPCGEditorGraphAttributeListView::ToggleAllAttributes

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1798 · function

```
void SPCGEditorGraphAttributeListView::ToggleAllAttributes()
```

AST · строки 1798–1816

```
1800 Объявляет — const TArray<FName> HiddenColumns = ListViewHeader->GetHiddenColumnIds();
1801 Если (HiddenColumns.Num() > 0)
1803   Перебор — for (const FName& HiddenColumn : HiddenColumns)
1805     Вызывает ListViewHeader->SetShowGeneratedColumn(HiddenColumn, /*InShow=*/true)
1808 Иначе
1810   Объявляет — const TIndirectArray<SHeaderRow::FColumn>& Columns = ListViewHeader->GetColumns();
1811   Перебор — for (const SHeaderRow::FColumn& Column : Columns)
1813     Вызывает ListViewHeader->SetShowGeneratedColumn(Column.ColumnId, /*InShow=*/false)
```

<a id="sym-585657"></a>

## SPCGEditorGraphAttributeListView::ToggleAttribute

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1818 · function

```
void SPCGEditorGraphAttributeListView::ToggleAttribute(FName InAttributeName)
```

AST · строки 1818–1821

```
1820 Вызывает ListViewHeader->SetShowGeneratedColumn(InAttributeName, !ListViewHeader->IsColumnVisible(InAttributeName))
```

<a id="sym-585658"></a>

## SPCGEditorGraphAttributeListView::GetAnyAttributeEnabledState

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1823 · function

```
ECheckBoxState SPCGEditorGraphAttributeListView::GetAnyAttributeEnabledState() const
```

AST · строки 1823–1846

```
1825 Объявляет — bool bAllEnabled = true;
1826 Объявляет — bool bAnyEnabled = false;
1828 Перебор — for (const SHeaderRow::FColumn& Column : ListViewHeader->GetColumns())
1830   Обновляет bAllEnabled операцией &= с Column.bIsVisible
1831   Обновляет bAnyEnabled операцией |= с Column.bIsVisible
1834 Если (bAllEnabled)
1836   Возвращает ECheckBoxState::Checked
1838 Иначе
1838   Если (bAnyEnabled)
1840     Возвращает ECheckBoxState::Undetermined
1842   Иначе
1844     Возвращает ECheckBoxState::Unchecked
```

<a id="sym-585659"></a>

## SPCGEditorGraphAttributeListView::IsAttributeEnabled

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1848 · function

```
bool SPCGEditorGraphAttributeListView::IsAttributeEnabled(FName InAttributeName) const
```

Возвращает результат ListViewHeader->IsColumnVisible с аргументами InAttributeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1848–1851

```
1850 Возвращает ListViewHeader->IsColumnVisible(InAttributeName)
```

<a id="sym-585660"></a>

## SPCGEditorGraphAttributeListView::OnGenerateRow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1853 · function

```
TSharedRef<ITableRow> SPCGEditorGraphAttributeListView::OnGenerateRow(PCGListViewItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1853–1858

```
1855 Возвращает SNew(SPCGListViewItemRow, OwnerTable) .AttributeListView(SharedThis(this)) .ListViewItem(Item)
```

<a id="sym-585661"></a>

## SPCGEditorGraphAttributeListView::OnItemDoubleClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1860 · function

```
void SPCGEditorGraphAttributeListView::OnItemDoubleClicked(PCGListViewItemPtr Item) const
```

AST · строки 1860–1867

```
1862 Вызывает check(Item)
1863 Если (FocusOnDataCallback && DataPtr.Get())
1865   Вызывает FocusOnDataCallback(DataPtr.Get(), { Item->Index })
```

<a id="sym-585662"></a>

## SPCGEditorGraphAttributeListView::OnItemsContextMenu

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1869 · function

```
TSharedPtr<SWidget> SPCGEditorGraphAttributeListView::OnItemsContextMenu()
```

AST · строки 1869–1891

```
1871 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, /*InCommandList=*/nullptr);
1872 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowInViewport", "Zoom to selection"), LOCTEXT("ShowInViewport_Tooltip", "Frames the viewport so that all selected entries are visible."), FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.Editor.ZoomToSelection"), FUIAction(FExecuteAction::CreateSP(this, &SPCGEditorGraphAttributeListView::FocusOnSelection), FCanExecuteAction::CreateSP(this, &SPCGEditorGraphAttributeListView::CanFocusOnSelection)), NAME_None, EUserInterfaceActionType::Button)
1881 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyToClipboard", "Copy to clipboard"), LOCTEXT("CopyToClipboard_Tooltip", "Copies the contents of the entries to the clipboard."), FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.Editor.CopyToClipboard"), FUIAction(FExecuteAction::CreateSP(this, &SPCGEditorGraphAttributeListView::CopySelectionToClipboard), FCanExecuteAction::CreateSP(this, &SPCGEditorGraphAttributeListView::CanCopySelectionToClipboard)), NAME_None, EUserInterfaceActionType::Button)
1890 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-585663"></a>

## SPCGEditorGraphAttributeListView::OnColumnSortModeChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1893 · function

```
void SPCGEditorGraphAttributeListView::OnColumnSortModeChanged(const EColumnSortPriority::Type InSortPriority,const FName & InColumnId,const EColumnSortMode::Type InNewSortMode)
```

AST · строки 1893–1907

```
1895 Если (SortingColumn == InColumnId)
1898   Записывает в SortMode значение static_cast<EColumnSortMode::Type>((SortMode + 1) % 3)
1900 Иначе
1902   Записывает в SortingColumn значение InColumnId
1903   Записывает в SortMode значение InNewSortMode
1906 Вызывает LaunchUpdateTask()
```

<a id="sym-585664"></a>

## SPCGEditorGraphAttributeListView::GetColumnSortMode

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1909 · function

```
EColumnSortMode::Type SPCGEditorGraphAttributeListView::GetColumnSortMode(const FName InColumnId) const
```

AST · строки 1909–1917

```
1911 Если (SortingColumn != InColumnId)
1913   Возвращает EColumnSortMode::None
1916 Возвращает SortMode
```

<a id="sym-585665"></a>

## SPCGEditorGraphAttributeListView::OnFilterTextChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1919 · function

```
void SPCGEditorGraphAttributeListView::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 1919–1931

```
1921 Записывает в ActiveFilterText значение InFilterText
1922 Вызывает TextFilter->SetFilterText(InFilterText)
1924 Объявляет — const FText ErrorText = TextFilter->GetFilterErrorText();
1925 Если (ErrorText.IsEmpty())
1927   Вызывает LaunchUpdateTask()
1930 Вызывает SearchBoxWidget->SetError(ErrorText)
```

<a id="sym-585666"></a>

## SPCGEditorGraphAttributeListView::OnFilterTextCommitted

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1933 · function

```
void SPCGEditorGraphAttributeListView::OnFilterTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 1933–1940

```
1935 Если (CommitInfo == ETextCommit::OnCleared)
1937   Вызывает SearchBoxWidget->SetText(FText::GetEmpty())
1938   Вызывает OnFilterTextChanged(FText::GetEmpty())
```

<a id="sym-585667"></a>

## SPCGEditorGraphAttributeListView::OnListViewKeyDown

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1942 · function

```
FReply SPCGEditorGraphAttributeListView::OnListViewKeyDown(const FGeometry &,const FKeyEvent & InKeyEvent) const
```

AST · строки 1942–1950

```
1944 Если (ListViewCommands->ProcessCommandBindings(InKeyEvent))
1946   Возвращает FReply::Handled()
1949 Возвращает FReply::Unhandled()
```

<a id="sym-585668"></a>

## SPCGEditorGraphAttributeListView::AddColumn

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1952 · function

```
void SPCGEditorGraphAttributeListView::AddColumn(const FPCGTableVisualizerColumnInfo & InColumnInfo)
```

AST · строки 1952–1991

```
1954 Объявляет — FPCGColumnData& ColumnData = PCGColumnData.Add(InColumnInfo.Id);
1955 Записывает в ColumnData.DataAccessor значение InColumnInfo.Accessor
1956 Записывает в ColumnData.DataKeys значение InColumnInfo.AccessorKeys
1957 Записывает в ColumnData.UnderlyingAttribute значение InColumnInfo.UnderlyingAttribute
1959 Объявляет — const float ColumnWidth = InColumnInfo.Width < 0.0f ? PCGEditorGraphAttributeListView::CalculateColumnWidth(InColumnInfo.Label) : InColumnInfo.Width;
1960 Записывает в ColumnsMaxWidthMapping.FindOrAdd(InColumnInfo.Id) значение ColumnWidth
1962 Объявляет — SHeaderRow::FColumn::FArguments Arguments;
1963 Вызывает Arguments.ColumnId(InColumnInfo.Id)
1964 Вызывает Arguments.DefaultLabel(InColumnInfo.Label)
1965 Вызывает Arguments.DefaultTooltip(InColumnInfo.Tooltip)
1966 Вызывает Arguments.ManualWidth(ColumnWidth)
1967 Вызывает Arguments.HAlignHeader(HAlign_Center)
1968 Вызывает Arguments.HAlignCell((EHorizontalAlignment)InColumnInfo.CellAlignment)
1969 Вызывает Arguments.SortMode(this, &SPCGEditorGraphAttributeListView::GetColumnSortMode, InColumnInfo.Id)
1970 Вызывает Arguments.OnSort(this, &SPCGEditorGraphAttributeListView::OnColumnSortModeChanged)
1971 Вызывает Arguments.OverflowPolicy(GetDefault<UPCGEditorSettings>()->AttributeListViewSettings.ColumnNameOverflowPolicy)
1972 Вызывает Arguments.HeaderComboVisibility(EHeaderComboVisibility::Never)
1973 Операция — Arguments.MenuContent() [ GenerateColumnMenu(InColumnInfo.Id) ]
1977 Вызывает Arguments.OnColumnSplitterDoubleClick_Lambda([WeakThis = AsWeak(), ColumnId = InColumnInfo.Id](const FGeometry&, const FPointerEvent&) -> FReply { if (SPCGEditorGraphAttributeListView* This = static_cast<SPCGEditorGraphAttributeListView*>(WeakThis.Pin().Get())) { This->ResizeColumnToMaxWidth(ColumnId); return FReply::Handled(); } return FReply::Unhandled(); })
1988 Объявляет — SHeaderRow::FColumn* NewColumn = new SHeaderRow::FColumn(Arguments);
1989 Записывает в NewColumn->bIsVisible значение !HiddenAttributes.Contains(InColumnInfo.Id)
1990 Вызывает ListViewHeader->AddColumn(*NewColumn)
```

<a id="sym-585669"></a>

## SPCGEditorGraphAttributeListView::AddColumn::__anon8c921dc10e02

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1978 · function

```
FReply SPCGEditorGraphAttributeListView::AddColumn::__anon8c921dc10e02(const FGeometry&, const FPointerEvent&)
```

Лямбда AST · строки 1978–1986

```
1977 Захват лямбды — [WeakThis = AsWeak(), ColumnId = InColumnInfo.Id]
1979 Если (SPCGEditorGraphAttributeListView* This = static_cast<SPCGEditorGraphAttributeListView*>(WeakThis.Pin().Get()))
1981   Вызывает This->ResizeColumnToMaxWidth(ColumnId)
1982   Возвращает FReply::Handled()
1985 Возвращает FReply::Unhandled()
```

<a id="sym-585670"></a>

## SPCGEditorGraphAttributeListView::ResizeColumnToMaxWidth

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1993 · function

```
void SPCGEditorGraphAttributeListView::ResizeColumnToMaxWidth(const FName ColumnId)
```

Передаёт управление ListViewHeader->SetColumnWidth с аргументами ColumnId, ColumnsMaxWidthMapping[ColumnId]. Сам вызов записан как отдельная инструкция.

AST · строки 1993–1996

```
1995 Вызывает ListViewHeader->SetColumnWidth(ColumnId, ColumnsMaxWidthMapping[ColumnId])
```

<a id="sym-585671"></a>

## SPCGEditorGraphAttributeListView::ResetColumnsWidthToDefault

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 1998 · function

```
void SPCGEditorGraphAttributeListView::ResetColumnsWidthToDefault()
```

AST · строки 1998–2009

```
2000 Если (!ListViewHeader.IsValid())
2002   Завершает вызов без значения
2005 Перебор — for (const SHeaderRow::FColumn& Column : ListViewHeader->GetColumns())
2007   Вызывает ListViewHeader->SetColumnWidth(Column.ColumnId, PCGEditorGraphAttributeListView::CalculateColumnWidth(Column.DefaultText.Get()))
```

<a id="sym-585672"></a>

## SPCGEditorGraphAttributeListView::ExpendAllColumnToMaxWidth

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2011 · function

```
void SPCGEditorGraphAttributeListView::ExpendAllColumnToMaxWidth()
```

AST · строки 2011–2022

```
2013 Если (!ListViewHeader.IsValid())
2015   Завершает вызов без значения
2018 Перебор — for (const SHeaderRow::FColumn& Column : ListViewHeader->GetColumns())
2020   Вызывает ResizeColumnToMaxWidth(Column.ColumnId)
```

<a id="sym-585673"></a>

## SPCGEditorGraphAttributeListView::CacheColumnWidthVisibility

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2024 · function

```
void SPCGEditorGraphAttributeListView::CacheColumnWidthVisibility()
```

AST · строки 2024–2052

```
2026 Если (!PCGEditorGraphNode.IsValid() || !ListViewHeader.IsValid() || ListViewHeader->GetColumns().IsEmpty())
2028   Завершает вызов без значения
2031 Объявляет — const TObjectKey<UPCGEditorGraphNodeBase> NodeKey(PCGEditorGraphNode.Get());
2033 Объявляет — FNodeKeyToColumnWidthVisibilityMap* It = Algo::FindBy(ColumnWidthVisibilityCache, NodeKey, [](const FNodeKeyToColumnWidthVisibilityMap& It) { return It.Get<0>(); });
2038 Если (!It)
2040   Объявляет — FNodeKeyToColumnWidthVisibilityMap KeyAndCache;
2041   Записывает в KeyAndCache.Get<0>() значение NodeKey
2042   Записывает в It значение &ColumnWidthVisibilityCache.Add_GetRef(std::move(KeyAndCache))
2045 Вызывает check(It)
2046 Перебор — for (const SHeaderRow::FColumn& Column : ListViewHeader->GetColumns())
2048   Объявляет — TTuple<float, bool>& WidthVisiblity = It->Get<1>().FindOrAdd(Column.ColumnId);
2049   Записывает в WidthVisiblity.Get<0>() значение Column.GetWidth()
2050   Записывает в WidthVisiblity.Get<1>() значение Column.bIsVisible
```

<a id="sym-585674"></a>

## SPCGEditorGraphAttributeListView::CacheColumnWidthVisibility::__anon8c921dc10f02

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2034 · function

```
SPCGEditorGraphAttributeListView::CacheColumnWidthVisibility::__anon8c921dc10f02(const FNodeKeyToColumnWidthVisibilityMap& It)
```

Лямбда AST · строки 2034–2036

```
2033 Захват лямбды — []
2035 Возвращает It.Get<0>()
```

<a id="sym-585675"></a>

## SPCGEditorGraphAttributeListView::RestoreColumnWidthVisibility

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2054 · function

```
void SPCGEditorGraphAttributeListView::RestoreColumnWidthVisibility()
```

AST · строки 2054–2081

```
2056 Если (!PCGEditorGraphNode.IsValid() || !ListViewHeader.IsValid() || ListViewHeader->GetColumns().IsEmpty())
2058   Завершает вызов без значения
2061 Объявляет — const TObjectKey<UPCGEditorGraphNodeBase> NodeKey(PCGEditorGraphNode.Get());
2063 Объявляет — const FNodeKeyToColumnWidthVisibilityMap* It = Algo::FindBy(ColumnWidthVisibilityCache, NodeKey, [](const FNodeKeyToColumnWidthVisibilityMap& It) { return It.Get<0>(); });
2068 Если (!It)
2070   Завершает вызов без значения
2073 Перебор — for (const SHeaderRow::FColumn& Column : ListViewHeader->GetColumns())
2075   Если (const TTuple<float, bool>* WidthVisibility = It->Get<1>().Find(Column.ColumnId))
2077     Вызывает ListViewHeader->SetColumnWidth(Column.ColumnId, WidthVisibility->Get<0>())
2078     Вызывает ListViewHeader->SetShowGeneratedColumn(Column.ColumnId, WidthVisibility->Get<1>())
```

<a id="sym-585676"></a>

## SPCGEditorGraphAttributeListView::RestoreColumnWidthVisibility::__anon8c921dc11002

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2064 · function

```
SPCGEditorGraphAttributeListView::RestoreColumnWidthVisibility::__anon8c921dc11002(const FNodeKeyToColumnWidthVisibilityMap& It)
```

Лямбда AST · строки 2064–2066

```
2063 Захват лямбды — []
2065 Возвращает It.Get<0>()
```

<a id="sym-585677"></a>

## SPCGEditorGraphAttributeListView::GenerateColumnMenu

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2083 · function

```
TSharedRef<SWidget> SPCGEditorGraphAttributeListView::GenerateColumnMenu(FName ColumnId)
```

AST · строки 2083–2117

```
2085 Объявляет — FMenuBuilder MenuBuilder(/*bShouldCloseAfterMenuSelection=*/true, nullptr);
2086 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyAttributeNameToClipboard", "Copy attribute name"), LOCTEXT("CopyAttributeNameToClipboardTooltip", "Copies the attribute name to the clipboard."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([ColumnId]() { FString ColumnIdString = ColumnId.ToString(); // TODO[UE-221219]: until we support @None as an actual valid token, we need to replace it with None. ColumnIdString = ColumnIdString.Replace(TEXT("@None"), TEXT("None")); FPlatformApplicationMisc::ClipboardCopy(*ColumnIdString); })), NAME_None, EUserInterfaceActionType::Button)
2102 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ResizeColumnToMaxWidth", "Resize Column width to match content"), LOCTEXT("ResizeColumnToMaxWidthTooltip", "Resizes column width to match the content width."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([WeakThis = AsWeak(), ColumnId]() { if (SPCGEditorGraphAttributeListView* This = static_cast<SPCGEditorGraphAttributeListView*>(WeakThis.Pin().Get())) { This->ResizeColumnToMaxWidth(ColumnId); } })), NAME_None, EUserInterfaceActionType::Button)
2116 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-585678"></a>

## SPCGEditorGraphAttributeListView::GenerateColumnMenu::__anon8c921dc11102

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2091 · function

```
SPCGEditorGraphAttributeListView::GenerateColumnMenu::__anon8c921dc11102()
```

Лямбда AST · строки 2091–2098

```
2090 Захват лямбды — [ColumnId]
2092 Объявляет — FString ColumnIdString = ColumnId.ToString();
2095 Записывает в ColumnIdString значение ColumnIdString.Replace(TEXT("@None"), TEXT("None"))
2097 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ColumnIdString)
```

<a id="sym-585679"></a>

## SPCGEditorGraphAttributeListView::GenerateColumnMenu::__anon8c921dc11202

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2107 · function

```
SPCGEditorGraphAttributeListView::GenerateColumnMenu::__anon8c921dc11202()
```

Лямбда AST · строки 2107–2112

```
2106 Захват лямбды — [WeakThis = AsWeak(), ColumnId]
2108 Если (SPCGEditorGraphAttributeListView* This = static_cast<SPCGEditorGraphAttributeListView*>(WeakThis.Pin().Get()))
2110   Вызывает This->ResizeColumnToMaxWidth(ColumnId)
```

<a id="sym-585680"></a>

## SPCGEditorGraphAttributeListView::CopySelectionToClipboard

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2119 · function

```
void SPCGEditorGraphAttributeListView::CopySelectionToClipboard() const
```

AST · строки 2119–2186

```
2121 Объявляет — constexpr TCHAR Delimiter = TEXT(',');
2122 Объявляет — constexpr TCHAR LineEnd = TEXT('\n');
2124 Объявляет — const TArray<FName> HiddenColumnIds = ListViewHeader->GetHiddenColumnIds();
2126 Объявляет — TArray<TPair<FName, FPCGColumnData>> FilteredPCGColumnData;
2127 Перебор — for (const TPair<FName, FPCGColumnData>& Data : PCGColumnData)
2129   Если (!HiddenColumnIds.Contains(Data.Key))
2131     Вызывает FilteredPCGColumnData.Add(Data)
2135 Объявляет — TStringBuilder<2048> CSVExport;
2138 Цикл — for (int ColumnIndex = 0; ColumnIndex < FilteredPCGColumnData.Num(); ColumnIndex++)
2140   Объявляет — const TPair<FName, FPCGColumnData>& Data = FilteredPCGColumnData[ColumnIndex];
2142   Если (ColumnIndex > 0)
2144     Обновляет CSVExport операцией += с Delimiter
2146   Обновляет CSVExport операцией += с Data.Key.ToString()
2150 Объявляет — TArray<PCGListViewItemPtr> SelectedListViewItems = ListView->GetSelectedItems();
2151 Если (const FPCGColumnData* ColumnData = PCGColumnData.Find(SortingColumn))
2153   Если (ColumnData->DataAccessor.IsValid() && ColumnData->DataKeys.IsValid())
2156     Вызывает PCGAttributeAccessorHelpers::SortByAttribute(*ColumnData->DataAccessor, *ColumnData->DataKeys, SelectedListViewItems, !(SortMode & EColumnSortMode::Descending), [&SelectedListViewItems](int Index) { return SelectedListViewItems[Index]->Index; })
2161 Перебор — for (const PCGListViewItemPtr& ListViewItem : SelectedListViewItems)
2163   Обновляет CSVExport операцией += с LineEnd
2165   Цикл — for (int ColumnIndex = 0; ColumnIndex < FilteredPCGColumnData.Num(); ColumnIndex++)
2167     Если (ColumnIndex > 0)
2169       Обновляет CSVExport операцией += с Delimiter
2172     Объявляет — const TPair<FName, FPCGColumnData>& Data = FilteredPCGColumnData[ColumnIndex];
2173     Объявляет — const FPCGColumnData& ColumnData = Data.Value;
2174     Если (ColumnData.DataAccessor.IsValid() && ColumnData.DataKeys.IsValid())
2176       Объявляет — FString RowString;
2177       Если (ColumnData.DataAccessor->Get<FString>(RowString, ListViewItem->Index, *ColumnData.DataKeys, EPCGAttributeAccessorFlags::AllowBroadcast))
2179         Обновляет CSVExport операцией += с RowString
2185 Вызывает FPlatformApplicationMisc::ClipboardCopy(*CSVExport)
```

<a id="sym-585681"></a>

## SPCGEditorGraphAttributeListView::CopySelectionToClipboard::__anon8c921dc11302

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2156 · function

```
SPCGEditorGraphAttributeListView::CopySelectionToClipboard::__anon8c921dc11302(int Index)
```

Лямбда AST · строки 2156–2156

```
2156 Захват лямбды — [&SelectedListViewItems]
2156 Возвращает SelectedListViewItems[Index]->Index
```

<a id="sym-585682"></a>

## SPCGEditorGraphAttributeListView::CanCopySelectionToClipboard

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2188 · function

```
bool SPCGEditorGraphAttributeListView::CanCopySelectionToClipboard() const
```

AST · строки 2188–2191

```
2190 Возвращает ListView->GetNumItemsSelected() > 0
```

<a id="sym-585683"></a>

## SPCGEditorGraphAttributeListView::OnGetLockButtonImageResource

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2193 · function

```
const FSlateBrush * SPCGEditorGraphAttributeListView::OnGetLockButtonImageResource() const
```

AST · строки 2193–2196

```
2195 Возвращает FAppStyle::GetBrush(bIsLocked ? TEXT("PropertyWindow.Locked") : TEXT("PropertyWindow.Unlocked"))
```

<a id="sym-585684"></a>

## SPCGEditorGraphAttributeListView::OnLockClick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2198 · function

```
FReply SPCGEditorGraphAttributeListView::OnLockClick()
```

AST · строки 2198–2202

```
2200 Записывает в bIsLocked значение !bIsLocked
2201 Возвращает FReply::Handled()
```

<a id="sym-585685"></a>

## SPCGEditorGraphAttributeListView::OnNodeNameClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2204 · function

```
FReply SPCGEditorGraphAttributeListView::OnNodeNameClicked()
```

AST · строки 2204–2212

```
2206 Если (PCGEditorGraphNode.Get() && PCGEditorPtr.IsValid())
2208   Вызывает PCGEditorPtr.Pin()->JumpToNode(PCGEditorGraphNode.Get())
2211 Возвращает FReply::Handled()
```

<a id="sym-585686"></a>

## SPCGEditorGraphAttributeListView::OnFocusOnDataClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2214 · function

```
FReply SPCGEditorGraphAttributeListView::OnFocusOnDataClicked() const
```

AST · строки 2214–2222

```
2216 Если (IsFocusOnDataEnabled() && DataPtr.Get())
2218   Вызывает FocusOnDataCallback(DataPtr.Get(), {})
2221 Возвращает FReply::Handled()
```

<a id="sym-585687"></a>

## SPCGEditorGraphAttributeListView::IsFocusOnDataEnabled

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2224 · function

```
bool SPCGEditorGraphAttributeListView::IsFocusOnDataEnabled() const
```

AST · строки 2224–2227

```
2226 Возвращает (!ListViewItems.IsEmpty() && FocusOnDataCallback)
```

<a id="sym-585688"></a>

## SPCGEditorGraphAttributeListView::FocusOnSelection

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2229 · function

```
void SPCGEditorGraphAttributeListView::FocusOnSelection() const
```

AST · строки 2229–2250

```
2231 Если (!IsFocusOnDataEnabled() || !DataPtr.Get())
2233   Завершает вызов без значения
2237 Объявляет — const TArray<PCGListViewItemPtr> SelectedItems = ListView->GetSelectedItems();
2238 Объявляет — TArray<int> Indices;
2239 Вызывает Indices.Reserve(SelectedItems.Num())
2241 Перебор — for (PCGListViewItemPtr SelectedItem : SelectedItems)
2243   Если (SelectedItem)
2245     Вызывает Indices.Add(SelectedItem->Index)
2249 Вызывает FocusOnDataCallback(DataPtr.Get(), Indices)
```

<a id="sym-585689"></a>

## SPCGEditorGraphAttributeListView::CanFocusOnSelection

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2252 · function

```
bool SPCGEditorGraphAttributeListView::CanFocusOnSelection() const
```

AST · строки 2252–2255

```
2254 Возвращает ListView->GetNumItemsSelected() > 0
```

<a id="sym-585690"></a>

## SPCGEditorGraphAttributeListView::IsViewportOpen

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2257 · function

```
bool SPCGEditorGraphAttributeListView::IsViewportOpen() const
```

AST · строки 2257–2260

```
2259 Возвращает PCGEditorPtr.IsValid() && PCGEditorPtr.Pin()->IsPanelCurrentlyOpen(ViewportEditorPanel)
```

<a id="sym-585691"></a>

## SPCGEditorGraphAttributeListView::IsOpen

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2262 · function

```
bool SPCGEditorGraphAttributeListView::IsOpen() const
```

AST · строки 2262–2265

```
2264 Возвращает PCGEditorPtr.IsValid() && (WidgetEntryNumber >= 0) && (WidgetEntryNumber < PCGEditorTabs::NumAttributeTabs) && PCGEditorPtr.Pin()->IsPanelCurrentlyOpen(PCGEditorTabs::AttributesID[WidgetEntryNumber])
```

<a id="sym-585692"></a>

## SPCGEditorGraphAttributeListView::OnToggleShowDefaultValue

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2268 · function

```
void SPCGEditorGraphAttributeListView::OnToggleShowDefaultValue()
```

AST · строки 2268–2272

```
2270 Записывает в bShowDefaultValue значение !bShowDefaultValue
2271 Вызывает RequestRefresh()
```

<a id="sym-585693"></a>

## SPCGEditorGraphAttributeListView::IsShowingDefaultValue

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.cpp, строка 2274 · function

```
bool SPCGEditorGraphAttributeListView::IsShowingDefaultValue() const
```

AST · строки 2274–2277

```
2276 Возвращает bShowDefaultValue
```

<a id="sym-585694"></a>

## FPCGListViewUpdater::FPCGListViewUpdater

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 76 · function

```
FPCGListViewUpdater::FPCGListViewUpdater(const TArrayView<const PCGListViewItemPtr> & InListViewItems,const TMap<FName,FPCGColumnData> & InColumnData,const EColumnSortMode::Type InSortMode,const FName InSortingColumn,const TSharedPtr<FTextFilterExpressionEvaluator> & InTextFilter)
```

AST · строки 76–87

```
82 Инициализирует — : ListViewItems(InListViewItems) , ColumnData(InColumnData) , SortMode(InSortMode) , SortingColumn(InSortingColumn) , TextFilter(InTextFilter)
87 Пустое тело функции.
```

<a id="sym-585695"></a>

## FPCGListViewUpdater::IsCompleted

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 89 · prototype

```
bool FPCGListViewUpdater::IsCompleted() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585595)

<a id="sym-585696"></a>

## FPCGListViewUpdater::Launch

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 90 · prototype

```
void FPCGListViewUpdater::Launch()
```

[Разбор связанной реализации](symbols-0586.md#sym-585596)

<a id="sym-585697"></a>

## FPCGListViewUpdater::AsyncSort

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 95 · prototype

```
void FPCGListViewUpdater::AsyncSort()
```

[Разбор связанной реализации](symbols-0586.md#sym-585598)

<a id="sym-585698"></a>

## FPCGListViewUpdater::AsyncFilter

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 96 · prototype

```
void FPCGListViewUpdater::AsyncFilter()
```

[Разбор связанной реализации](symbols-0586.md#sym-585600)

<a id="sym-585699"></a>

## SPCGListViewItemRow::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 111 · function

```
SPCGListViewItemRow::SLATE_BEGIN_ARGS(SPCGListViewItemRow)
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-585700"></a>

## SPCGListViewItemRow::SLATE_ARGUMENT

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 112 · prototype

```
SPCGListViewItemRow::SLATE_ARGUMENT(TSharedPtr<SPCGEditorGraphAttributeListView>,AttributeListView)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-585701"></a>

## SPCGListViewItemRow::GenerateWidgetForColumn

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 118 · prototype

```
TSharedRef<SWidget> SPCGListViewItemRow::GenerateWidgetForColumn(const FName & ColumnId)
```

[Разбор связанной реализации](symbols-0586.md#sym-585602)

<a id="sym-585702"></a>

## SPCGListViewItemRow::OnSoftObjectPathHyperlinkClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 120 · prototype

```
void SPCGListViewItemRow::OnSoftObjectPathHyperlinkClicked(const FText & InText)
```

[Разбор связанной реализации](symbols-0586.md#sym-585605)

<a id="sym-585703"></a>

## FPCGPointFilterExpressionContext::FPCGPointFilterExpressionContext

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 130 · prototype

```
FPCGPointFilterExpressionContext::FPCGPointFilterExpressionContext(const FPCGListViewItem * InRowItem,const TMap<FName,FPCGColumnData> * InPCGColumnData)
```

[Разбор связанной реализации](symbols-0586.md#sym-585606)

<a id="sym-585704"></a>

## FPCGPointFilterExpressionContext::TestBasicStringExpression

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 133 · prototype

```
bool FPCGPointFilterExpressionContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585607)

Комментарий исходника

```
~Begin ITextFilterExpressionContext interface
```

<a id="sym-585705"></a>

## FPCGPointFilterExpressionContext::TestComplexExpression

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 134 · prototype

```
bool FPCGPointFilterExpressionContext::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585608)

<a id="sym-585706"></a>

## SPCGEditorGraphAttributeListView::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 147 · function

```
SPCGEditorGraphAttributeListView::SLATE_BEGIN_ARGS(SPCGEditorGraphAttributeListView)
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-585707"></a>

## SPCGEditorGraphAttributeListView::SLATE_ARGUMENT

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 148 · prototype

```
SPCGEditorGraphAttributeListView::SLATE_ARGUMENT(int32,WidgetEntryNumber)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-585708"></a>

## SPCGEditorGraphAttributeListView::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 153 · prototype

```
void SPCGEditorGraphAttributeListView::Construct(const FArguments & InArgs,TSharedPtr<FPCGEditor> InPCGEditor)
```

[Разбор связанной реализации](symbols-0586.md#sym-585611)

<a id="sym-585709"></a>

## SPCGEditorGraphAttributeListView::Tick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 155 · prototype

```
void SPCGEditorGraphAttributeListView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0586.md#sym-585616)

<a id="sym-585710"></a>

## SPCGEditorGraphAttributeListView::RequestRefresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 157 · prototype

```
void SPCGEditorGraphAttributeListView::RequestRefresh()
```

[Разбор связанной реализации](symbols-0586.md#sym-585619)

<a id="sym-585711"></a>

## SPCGEditorGraphAttributeListView::RequestViewportRefresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 158 · prototype

```
void SPCGEditorGraphAttributeListView::RequestViewportRefresh()
```

[Разбор связанной реализации](symbols-0586.md#sym-585621)

<a id="sym-585712"></a>

## SPCGEditorGraphAttributeListView::GetNodeBeingInspected

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 160 · prototype

```
UPCGEditorGraphNodeBase * SPCGEditorGraphAttributeListView::GetNodeBeingInspected() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585625)

<a id="sym-585713"></a>

## SPCGEditorGraphAttributeListView::SetNodeBeingInspected

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 161 · prototype

```
void SPCGEditorGraphAttributeListView::SetNodeBeingInspected(UPCGEditorGraphNodeBase * InNode)
```

[Разбор связанной реализации](symbols-0586.md#sym-585626)

<a id="sym-585714"></a>

## SPCGEditorGraphAttributeListView::IsLocked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 163 · function

```
bool SPCGEditorGraphAttributeListView::IsLocked() const
```

AST · строки 163–163

```
163 Возвращает bIsLocked
```

<a id="sym-585715"></a>

## SPCGEditorGraphAttributeListView::SetIsLocked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 164 · function

```
void SPCGEditorGraphAttributeListView::SetIsLocked(bool bInIsLocked)
```

Выполняет присваивание bIsLocked из bInIsLocked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–164

```
164 Записывает в bIsLocked значение bInIsLocked
```

<a id="sym-585716"></a>

## SPCGEditorGraphAttributeListView::GetViewportWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 166 · function

```
TSharedPtr<SPCGEditorViewport> SPCGEditorGraphAttributeListView::GetViewportWidget() const
```

AST · строки 166–166

```
166 Возвращает ViewportWidget
```

<a id="sym-585717"></a>

## SPCGEditorGraphAttributeListView::SetViewportWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 167 · prototype

```
void SPCGEditorGraphAttributeListView::SetViewportWidget(TSharedPtr<SPCGEditorViewport> InViewportWidget,FName InViewportEditorPanel)
```

[Разбор связанной реализации](symbols-0586.md#sym-585627)

<a id="sym-585718"></a>

## SPCGEditorGraphAttributeListView::ResetViewport

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 170 · prototype

```
void SPCGEditorGraphAttributeListView::ResetViewport()
```

[Разбор связанной реализации](symbols-0586.md#sym-585628)

Комментарий исходника

```
Resets/clears the viewport scene.
```

<a id="sym-585719"></a>

## SPCGEditorGraphAttributeListView::AddReferencedObjects

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 173 · prototype

```
void SPCGEditorGraphAttributeListView::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0586.md#sym-585629)

Комментарий исходника

```
Add UObject references for GC
```

<a id="sym-585720"></a>

## SPCGEditorGraphAttributeListView::OnTick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 175 · prototype

```
void SPCGEditorGraphAttributeListView::OnTick()
```

[Разбор связанной реализации](symbols-0586.md#sym-585617)

<a id="sym-585721"></a>

## SPCGEditorGraphAttributeListView::CreateHeaderRowWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 176 · prototype

```
TSharedRef<SHeaderRow> SPCGEditorGraphAttributeListView::CreateHeaderRowWidget() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585622)

<a id="sym-585722"></a>

## SPCGEditorGraphAttributeListView::ReadbackGPUData

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 179 · prototype

```
bool SPCGEditorGraphAttributeListView::ReadbackGPUData() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585618)

Комментарий исходника

```
Read back any GPU data in the inspection data. Returns true when read backs complete.
```

<a id="sym-585723"></a>

## SPCGEditorGraphAttributeListView::OnInspectedStackChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 181 · prototype

```
void SPCGEditorGraphAttributeListView::OnInspectedStackChanged(const FPCGStack & InPCGStack)
```

[Разбор связанной реализации](symbols-0586.md#sym-585624)

<a id="sym-585724"></a>

## SPCGEditorGraphAttributeListView::ResizeColumnToMaxWidth

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 183 · prototype

```
void SPCGEditorGraphAttributeListView::ResizeColumnToMaxWidth(FName InColumnId)
```

[Разбор связанной реализации](symbols-0586.md#sym-585670)

<a id="sym-585725"></a>

## SPCGEditorGraphAttributeListView::ResetColumnsWidthToDefault

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 184 · prototype

```
void SPCGEditorGraphAttributeListView::ResetColumnsWidthToDefault()
```

[Разбор связанной реализации](symbols-0586.md#sym-585671)

<a id="sym-585726"></a>

## SPCGEditorGraphAttributeListView::ExpendAllColumnToMaxWidth

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 185 · prototype

```
void SPCGEditorGraphAttributeListView::ExpendAllColumnToMaxWidth()
```

[Разбор связанной реализации](symbols-0586.md#sym-585672)

<a id="sym-585727"></a>

## SPCGEditorGraphAttributeListView::CacheColumnWidthVisibility

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 186 · prototype

```
void SPCGEditorGraphAttributeListView::CacheColumnWidthVisibility()
```

[Разбор связанной реализации](symbols-0586.md#sym-585673)

<a id="sym-585728"></a>

## SPCGEditorGraphAttributeListView::RestoreColumnWidthVisibility

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 187 · prototype

```
void SPCGEditorGraphAttributeListView::RestoreColumnWidthVisibility()
```

[Разбор связанной реализации](symbols-0586.md#sym-585675)

<a id="sym-585729"></a>

## SPCGEditorGraphAttributeListView::RefreshAttributeList

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 189 · prototype

```
void SPCGEditorGraphAttributeListView::RefreshAttributeList()
```

[Разбор связанной реализации](symbols-0586.md#sym-585633)

<a id="sym-585730"></a>

## SPCGEditorGraphAttributeListView::RefreshPinComboBox

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 190 · prototype

```
void SPCGEditorGraphAttributeListView::RefreshPinComboBox(bool bKeepSelection,bool & bOutSelectionChanged)
```

[Разбор связанной реализации](symbols-0586.md#sym-585634)

<a id="sym-585731"></a>

## SPCGEditorGraphAttributeListView::RefreshDataComboBox

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 191 · prototype

```
void SPCGEditorGraphAttributeListView::RefreshDataComboBox(bool bKeepSelection)
```

[Разбор связанной реализации](symbols-0586.md#sym-585636)

<a id="sym-585732"></a>

## SPCGEditorGraphAttributeListView::RefreshDomainComboBox

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 192 · prototype

```
void SPCGEditorGraphAttributeListView::RefreshDomainComboBox(bool bKeepSelection)
```

[Разбор связанной реализации](symbols-0586.md#sym-585637)

<a id="sym-585733"></a>

## SPCGEditorGraphAttributeListView::RefreshViewport

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 193 · prototype

```
void SPCGEditorGraphAttributeListView::RefreshViewport()
```

[Разбор связанной реализации](symbols-0586.md#sym-585638)

<a id="sym-585734"></a>

## SPCGEditorGraphAttributeListView::LaunchUpdateTask

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 195 · prototype

```
void SPCGEditorGraphAttributeListView::LaunchUpdateTask()
```

[Разбор связанной реализации](symbols-0586.md#sym-585639)

<a id="sym-585735"></a>

## SPCGEditorGraphAttributeListView::FPinComboBoxItem::FPinComboBoxItem

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 200 · function

```
SPCGEditorGraphAttributeListView::FPinComboBoxItem::FPinComboBoxItem(FName InName,int32 InPinIndex,bool bInIsOutputPin)
```

AST · строки 200–204

```
201 Инициализирует — : Name(InName) , PinIndex(InPinIndex) , bIsOutputPin(bInIsOutputPin)
204 Пустое тело функции.
```

<a id="sym-585736"></a>

## SPCGEditorGraphAttributeListView::GetInspectionDataPtr

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 211 · prototype

```
TSharedPtr<FPCGInspectionData> SPCGEditorGraphAttributeListView::GetInspectionDataPtr(const TSharedPtr<FPinComboBoxItem> & EditorPin) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585630)

<a id="sym-585737"></a>

## SPCGEditorGraphAttributeListView::InspectData

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 212 · prototype

```
bool SPCGEditorGraphAttributeListView::InspectData(const TSharedPtr<FPinComboBoxItem> & EditorPin,TFunctionRef<void (const FPCGDataCollection &)> InspectFunc) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585631)

<a id="sym-585738"></a>

## SPCGEditorGraphAttributeListView::GetInspectionData

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 213 · prototype

```
const FPCGDataCollection * SPCGEditorGraphAttributeListView::GetInspectionData() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585632)

<a id="sym-585739"></a>

## SPCGEditorGraphAttributeListView::OnGenerateSelectedPinText

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 215 · prototype

```
FText SPCGEditorGraphAttributeListView::OnGenerateSelectedPinText() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585647)

<a id="sym-585740"></a>

## SPCGEditorGraphAttributeListView::OnSelectionChangedPin

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 216 · prototype

```
void SPCGEditorGraphAttributeListView::OnSelectionChangedPin(TSharedPtr<FPinComboBoxItem> InItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0586.md#sym-585648)

<a id="sym-585741"></a>

## SPCGEditorGraphAttributeListView::OnGeneratePinWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 217 · prototype

```
TSharedRef<SWidget> SPCGEditorGraphAttributeListView::OnGeneratePinWidget(TSharedPtr<FPinComboBoxItem> InItem) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585649)

<a id="sym-585742"></a>

## SPCGEditorGraphAttributeListView::GetFilterBadgeIcon

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 219 · prototype

```
const FSlateBrush * SPCGEditorGraphAttributeListView::GetFilterBadgeIcon() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585640)

<a id="sym-585743"></a>

## SPCGEditorGraphAttributeListView::OnGenerateFilterMenu

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 220 · prototype

```
TSharedRef<SWidget> SPCGEditorGraphAttributeListView::OnGenerateFilterMenu()
```

[Разбор связанной реализации](symbols-0586.md#sym-585641)

<a id="sym-585744"></a>

## SPCGEditorGraphAttributeListView::OnGenerateAdditionalOperationsMenu

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 221 · prototype

```
TSharedRef<SWidget> SPCGEditorGraphAttributeListView::OnGenerateAdditionalOperationsMenu()
```

[Разбор связанной реализации](symbols-0586.md#sym-585642)

<a id="sym-585745"></a>

## SPCGEditorGraphAttributeListView::OnGenerateDataWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 222 · prototype

```
TSharedRef<SWidget> SPCGEditorGraphAttributeListView::OnGenerateDataWidget(TSharedPtr<FString> InItem) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585650)

<a id="sym-585746"></a>

## SPCGEditorGraphAttributeListView::OnSelectionChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 223 · prototype

```
void SPCGEditorGraphAttributeListView::OnSelectionChanged(TSharedPtr<FString> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0586.md#sym-585651)

<a id="sym-585747"></a>

## SPCGEditorGraphAttributeListView::OnGenerateSelectedDataText

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 224 · prototype

```
FText SPCGEditorGraphAttributeListView::OnGenerateSelectedDataText() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585652)

<a id="sym-585748"></a>

## SPCGEditorGraphAttributeListView::OnGenerateSelectedDomainText

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 225 · prototype

```
FText SPCGEditorGraphAttributeListView::OnGenerateSelectedDomainText() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585653)

<a id="sym-585749"></a>

## SPCGEditorGraphAttributeListView::GetSelectedDataIndex

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 226 · prototype

```
int32 SPCGEditorGraphAttributeListView::GetSelectedDataIndex() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585654)

<a id="sym-585750"></a>

## SPCGEditorGraphAttributeListView::GetSelectedDomainIndex

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 227 · prototype

```
int32 SPCGEditorGraphAttributeListView::GetSelectedDomainIndex() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585655)

<a id="sym-585751"></a>

## SPCGEditorGraphAttributeListView::ToggleAllAttributes

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 229 · prototype

```
void SPCGEditorGraphAttributeListView::ToggleAllAttributes()
```

[Разбор связанной реализации](symbols-0586.md#sym-585656)

<a id="sym-585752"></a>

## SPCGEditorGraphAttributeListView::ToggleAttribute

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 230 · prototype

```
void SPCGEditorGraphAttributeListView::ToggleAttribute(FName InAttributeName)
```

[Разбор связанной реализации](symbols-0586.md#sym-585657)

<a id="sym-585753"></a>

## SPCGEditorGraphAttributeListView::GetAnyAttributeEnabledState

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 231 · prototype

```
ECheckBoxState SPCGEditorGraphAttributeListView::GetAnyAttributeEnabledState() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585658)

<a id="sym-585754"></a>

## SPCGEditorGraphAttributeListView::IsAttributeEnabled

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 232 · prototype

```
bool SPCGEditorGraphAttributeListView::IsAttributeEnabled(FName InAttributeName) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585659)

<a id="sym-585755"></a>

## SPCGEditorGraphAttributeListView::BuildDataCollectionForSave

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 234 · prototype

```
bool SPCGEditorGraphAttributeListView::BuildDataCollectionForSave(bool bUsePinComboIndex,bool bUseDataComboIndex,FPCGDataCollection * OutData) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585643)

<a id="sym-585756"></a>

## SPCGEditorGraphAttributeListView::SaveData

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 235 · prototype

```
void SPCGEditorGraphAttributeListView::SaveData(bool bUsePinIndex,bool bUseDataIndex)
```

[Разбор связанной реализации](symbols-0586.md#sym-585645)

<a id="sym-585757"></a>

## SPCGEditorGraphAttributeListView::CanSaveData

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 236 · prototype

```
bool SPCGEditorGraphAttributeListView::CanSaveData(bool bUsePinIndex,bool bUseDataIndex) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585646)

<a id="sym-585758"></a>

## SPCGEditorGraphAttributeListView::OnToggleShowDefaultValue

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 238 · prototype

```
void SPCGEditorGraphAttributeListView::OnToggleShowDefaultValue()
```

[Разбор связанной реализации](symbols-0586.md#sym-585692)

<a id="sym-585759"></a>

## SPCGEditorGraphAttributeListView::IsShowingDefaultValue

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 239 · prototype

```
bool SPCGEditorGraphAttributeListView::IsShowingDefaultValue() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585693)

<a id="sym-585760"></a>

## SPCGEditorGraphAttributeListView::OnGenerateRow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 241 · prototype

```
TSharedRef<ITableRow> SPCGEditorGraphAttributeListView::OnGenerateRow(PCGListViewItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0586.md#sym-585660)

<a id="sym-585761"></a>

## SPCGEditorGraphAttributeListView::OnItemDoubleClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 242 · prototype

```
void SPCGEditorGraphAttributeListView::OnItemDoubleClicked(PCGListViewItemPtr Item) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585661)

<a id="sym-585762"></a>

## SPCGEditorGraphAttributeListView::OnItemsContextMenu

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 243 · prototype

```
TSharedPtr<SWidget> SPCGEditorGraphAttributeListView::OnItemsContextMenu()
```

[Разбор связанной реализации](symbols-0586.md#sym-585662)

<a id="sym-585763"></a>

## SPCGEditorGraphAttributeListView::OnColumnSortModeChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 245 · prototype

```
void SPCGEditorGraphAttributeListView::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0586.md#sym-585663)

<a id="sym-585764"></a>

## SPCGEditorGraphAttributeListView::GetColumnSortMode

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 246 · prototype

```
EColumnSortMode::Type SPCGEditorGraphAttributeListView::GetColumnSortMode(const FName InColumnId) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585664)

<a id="sym-585765"></a>

## SPCGEditorGraphAttributeListView::GenerateColumnMenu

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 247 · prototype

```
TSharedRef<SWidget> SPCGEditorGraphAttributeListView::GenerateColumnMenu(FName ColumnId)
```

[Разбор связанной реализации](symbols-0586.md#sym-585677)

<a id="sym-585766"></a>

## SPCGEditorGraphAttributeListView::OnFilterTextChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 249 · prototype

```
void SPCGEditorGraphAttributeListView::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0586.md#sym-585665)

<a id="sym-585767"></a>

## SPCGEditorGraphAttributeListView::OnFilterTextCommitted

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 250 · prototype

```
void SPCGEditorGraphAttributeListView::OnFilterTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0586.md#sym-585666)

<a id="sym-585768"></a>

## SPCGEditorGraphAttributeListView::OnListViewKeyDown

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 252 · prototype

```
FReply SPCGEditorGraphAttributeListView::OnListViewKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585667)

<a id="sym-585769"></a>

## SPCGEditorGraphAttributeListView::AddColumn

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 254 · prototype

```
void SPCGEditorGraphAttributeListView::AddColumn(const FPCGTableVisualizerColumnInfo & InColumnInfo)
```

[Разбор связанной реализации](symbols-0586.md#sym-585668)

<a id="sym-585770"></a>

## SPCGEditorGraphAttributeListView::CopySelectionToClipboard

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 256 · prototype

```
void SPCGEditorGraphAttributeListView::CopySelectionToClipboard() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585680)

<a id="sym-585771"></a>

## SPCGEditorGraphAttributeListView::CanCopySelectionToClipboard

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 257 · prototype

```
bool SPCGEditorGraphAttributeListView::CanCopySelectionToClipboard() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585682)

<a id="sym-585772"></a>

## SPCGEditorGraphAttributeListView::OnGetLockButtonImageResource

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 260 · prototype

```
const FSlateBrush * SPCGEditorGraphAttributeListView::OnGetLockButtonImageResource() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585683)

Комментарий исходника

```
@return the Slate brush to use for the lock image
```

<a id="sym-585773"></a>

## SPCGEditorGraphAttributeListView::OnLockClick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 262 · prototype

```
FReply SPCGEditorGraphAttributeListView::OnLockClick()
```

[Разбор связанной реализации](symbols-0586.md#sym-585684)

<a id="sym-585774"></a>

## SPCGEditorGraphAttributeListView::OnNodeNameClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 263 · prototype

```
FReply SPCGEditorGraphAttributeListView::OnNodeNameClicked()
```

[Разбор связанной реализации](symbols-0586.md#sym-585685)

<a id="sym-585775"></a>

## SPCGEditorGraphAttributeListView::OnFocusOnDataClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 265 · prototype

```
FReply SPCGEditorGraphAttributeListView::OnFocusOnDataClicked() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585686)

<a id="sym-585776"></a>

## SPCGEditorGraphAttributeListView::IsFocusOnDataEnabled

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 266 · prototype

```
bool SPCGEditorGraphAttributeListView::IsFocusOnDataEnabled() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585687)

<a id="sym-585777"></a>

## SPCGEditorGraphAttributeListView::FocusOnSelection

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 268 · prototype

```
void SPCGEditorGraphAttributeListView::FocusOnSelection() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585688)

<a id="sym-585778"></a>

## SPCGEditorGraphAttributeListView::CanFocusOnSelection

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 269 · prototype

```
bool SPCGEditorGraphAttributeListView::CanFocusOnSelection() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585689)

<a id="sym-585779"></a>

## SPCGEditorGraphAttributeListView::IsViewportOpen

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 271 · prototype

```
bool SPCGEditorGraphAttributeListView::IsViewportOpen() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585690)

<a id="sym-585780"></a>

## SPCGEditorGraphAttributeListView::IsOpen

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 272 · prototype

```
bool SPCGEditorGraphAttributeListView::IsOpen() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585691)

<a id="sym-585781"></a>

## SPCGEditorGraphAttributeListView::GetExecutionSource

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphAttributeListView.h, строка 275 · prototype

```
TWeakInterfacePtr<IPCGGraphExecutionSource> SPCGEditorGraphAttributeListView::GetExecutionSource() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585623)

Комментарий исходника

```
Returns the current PCG component
```

<a id="sym-585782"></a>

## SPCGDataOverrideRow::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 40 · function

```
void SPCGDataOverrideRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 40–56

```
42 Записывает в Item значение InArgs._Item
43 Вызывает check(Item.IsValid())
45 Объявляет — FSuperRowType::FArguments Arguments;
46 Если (Item->OrphanStatus == EPCGDeltaOrphanStatus::Orphaned)
48   Вызывает Arguments.Style(&FPCGEditorStyle::Get().GetWidgetStyle<FTableRowStyle>(PCGDataOverride::Constants::OrphanedOverrideRowStyleName))
50 Иначе
52   Вызывает Arguments.Style(FAppStyle::Get(), "DataTableEditor.CellListViewRow")
55 Вызывает SMultiColumnTableRow::Construct(Arguments, InOwnerTableView)
```

<a id="sym-585783"></a>

## SPCGDataOverrideRow::GenerateWidgetForColumn

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 58 · function

```
TSharedRef<SWidget> SPCGDataOverrideRow::GenerateWidgetForColumn(const FName & InColumnID)
```

AST · строки 58–83

```
60 Если (!Item.IsValid() || !Item->Visualizer)
62   Возвращает SNullWidget::NullWidget
66 Объявляет — const FConstStructView DeltaView(Item->DeltaStruct.GetScriptStruct(), Item->DeltaStruct.GetMemory());
67 Объявляет — const TSharedPtr<SWidget> CustomWidget = Item->Visualizer->CreateCellWidget(InColumnID, Item->DeltaKey, DeltaView);
68 Если (CustomWidget.IsValid())
70   Возвращает CustomWidget.ToSharedRef()
74 Объявляет — const FText CellText = Item->Visualizer->GetCellText(InColumnID, Item->DeltaKey, DeltaView);
76 Возвращает SNew(SBox) .Padding(FMargin(PCGDataOverride::Constants::CellPadding, 0)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(CellText) ]
```

<a id="sym-585784"></a>

## SPCGEditorGraphDataOverridesView::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 85 · function

```
void SPCGEditorGraphDataOverridesView::Construct(const FArguments & InArgs,TSharedPtr<FPCGEditor> InPCGEditor)
```

AST · строки 85–179

```
87 Вызывает check(InPCGEditor.IsValid())
89 Записывает в PCGEditorPtr значение InPCGEditor
91 Вызывает InPCGEditor->GetInspectionDataManager().OnInspectedStackChangedDelegate.AddSP(this, &SPCGEditorGraphDataOverridesView::OnInspectedStackChanged)
93 Операция — namespace Constants = PCGDataOverride::Constants;
96 Записывает в HeaderRow значение SNew(SHeaderRow)
98 Объявляет — const TSharedRef<SScrollBar> HorizontalScrollBar = SNew(SScrollBar) .Orientation(Orient_Horizontal) .Thickness(FVector2D(Constants::ScrollBarThickness));
102 Объявляет — const TSharedRef<SScrollBar> VerticalScrollBar = SNew(SScrollBar) .Orientation(Orient_Vertical) .Thickness(FVector2D(Constants::ScrollBarThickness));
106 Вызывает SAssignNew(ListView, SListView<FPCGDeltaOverrideItemPtr>) .ListItemsSource(&ListViewItems) .OnGenerateRow(this, &SPCGEditorGraphDataOverridesView::OnGenerateRow) .OnContextMenuOpening(this, &SPCGEditorGraphDataOverridesView::OnListViewContextMenuOpening) .HeaderRow(HeaderRow) .SelectionMode(ESelectionMode::Single) .AllowOverscroll(EAllowOverscroll::No) .ExternalScrollbar(VerticalScrollBar) .ConsumeMouseWheel(EConsumeMouseWheel::Always)
116 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("ClearOrphanedOverridesTooltip", "Clear all orphaned overrides for this node (deltas that failed to resolve in the last execution)")) .ContentPadding(FMargin(2, 2)) .IsEnabled(this, &SPCGEditorGraphDataOverridesView::HasOrphanedDeltas) .OnClicked(this, &SPCGEditorGraphDataOverridesView::OnClearOrphanedOverrides) [ SNew(SImage) .Image(this, &SPCGEditorGraphDataOverridesView::GetClearOrphanedOverridesBrush) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("ClearNodeOverridesTooltip", "Clear all overrides for this node")) .ContentPadding(FMargin(2, 2)) .OnClicked(this, &SPCGEditorGraphDataOverridesView::OnClearNodeOverrides) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] + SVerticalBox::Slot() .FillHeight(1) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SScrollBox) .Orientation(Orient_Horizontal) .ExternalScrollbar(HorizontalScrollBar) + SScrollBox::Slot() [ ListView.ToSharedRef() ] ] + SHorizontalBox::Slot() .AutoWidth() [ VerticalScrollBar ] ] + SVerticalBox::Slot() .AutoHeight() [ HorizontalScrollBar ] ]
```

<a id="sym-585785"></a>

## SPCGEditorGraphDataOverridesView::~SPCGEditorGraphDataOverridesView

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 181 · function

```
SPCGEditorGraphDataOverridesView::~SPCGEditorGraphDataOverridesView()
```

AST · строки 181–187

```
183 Если (const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorPtr.Pin())
185   Вызывает PCGEditor->GetInspectionDataManager().OnInspectedStackChangedDelegate.RemoveAll(this)
```

<a id="sym-585786"></a>

## SPCGEditorGraphDataOverridesView::Tick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 189 · function

```
void SPCGEditorGraphDataOverridesView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 189–198

```
191 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
193 Если (bNeedsRefresh)
195   Записывает в bNeedsRefresh значение false
196   Вызывает RefreshDataOverrides()
```

<a id="sym-585787"></a>

## SPCGEditorGraphDataOverridesView::SetNodeBeingInspected

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 200 · function

```
void SPCGEditorGraphDataOverridesView::SetNodeBeingInspected(UPCGEditorGraphNodeBase * InNode)
```

AST · строки 200–209

```
202 Если (PCGEditorGraphNode.Get() == InNode)
204   Завершает вызов без значения
207 Записывает в PCGEditorGraphNode значение InNode
208 Вызывает RequestRefresh()
```

<a id="sym-585788"></a>

## SPCGEditorGraphDataOverridesView::GetNodeBeingInspected

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 211 · function

```
UPCGEditorGraphNodeBase * SPCGEditorGraphDataOverridesView::GetNodeBeingInspected() const
```

Возвращает результат PCGEditorGraphNode.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает PCGEditorGraphNode.Get()
```

<a id="sym-585789"></a>

## SPCGEditorGraphDataOverridesView::ClearItems

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 216 · function

```
void SPCGEditorGraphDataOverridesView::ClearItems()
```

AST · строки 216–220

```
218 Вызывает ListViewItems.Empty()
219 Вызывает RequestRefresh()
```

<a id="sym-585790"></a>

## SPCGEditorGraphDataOverridesView::RequestRefresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 222 · function

```
void SPCGEditorGraphDataOverridesView::RequestRefresh()
```

Выполняет присваивание bNeedsRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 222–225

```
224 Записывает в bNeedsRefresh значение true
```

<a id="sym-585791"></a>

## SPCGEditorGraphDataOverridesView::OnGenerateRow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 227 · function

```
TSharedRef<ITableRow> SPCGEditorGraphDataOverridesView::OnGenerateRow(FPCGDeltaOverrideItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 227–230

```
229 Возвращает SNew(SPCGDataOverrideRow, InOwnerTable).Item(InItem)
```

<a id="sym-585792"></a>

## SPCGEditorGraphDataOverridesView::OnInspectedStackChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 232 · function

```
void SPCGEditorGraphDataOverridesView::OnInspectedStackChanged(const FPCGStack & InPCGStack)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает RequestRefresh()
```

<a id="sym-585793"></a>

## SPCGEditorGraphDataOverridesView::RebuildHeaderRow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 237 · function

```
void SPCGEditorGraphDataOverridesView::RebuildHeaderRow()
```

AST · строки 237–281

```
239 Если (!HeaderRow.IsValid())
241   Завершает вызов без значения
244 Вызывает HeaderRow->ClearColumns()
247 Перебор — for (const FPCGDeltaVisualizerColumnInfo& ColumnInfo : ActiveColumns)
249   Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs;
250   Вызывает ColumnArgs.ColumnId(ColumnInfo.Id)
251   Вызывает ColumnArgs.DefaultLabel(ColumnInfo.Label)
252   Вызывает ColumnArgs.DefaultTooltip(ColumnInfo.Tooltip)
254   Если (ColumnInfo.Width > 0.f)
256     Вызывает ColumnArgs.ManualWidth(ColumnInfo.Width)
258   Иначе
260     Вызывает ColumnArgs.FillWidth(1.0f)
263   Выбор ветви — switch (ColumnInfo.CellAlignment)
265     Ветка EPCGTableVisualizerCellAlignment::Left
266       Вызывает ColumnArgs.HAlignCell(HAlign_Left)
267       Выходит из ближайшего цикла или switch — break;
268     Ветка EPCGTableVisualizerCellAlignment::Center
269       Вызывает ColumnArgs.HAlignCell(HAlign_Center)
270       Вызывает ColumnArgs.HAlignHeader(HAlign_Center)
271       Выходит из ближайшего цикла или switch — break;
272     Ветка EPCGTableVisualizerCellAlignment::Right
273       Вызывает ColumnArgs.HAlignCell(HAlign_Right)
274       Выходит из ближайшего цикла или switch — break;
275     Ветка default
276       Выходит из ближайшего цикла или switch — break;
279   Вызывает HeaderRow->AddColumn(ColumnArgs)
```

<a id="sym-585794"></a>

## SPCGEditorGraphDataOverridesView::RefreshDataOverrides

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 283 · function

```
void SPCGEditorGraphDataOverridesView::RefreshDataOverrides()
```

AST · строки 283–452

```
285 Вызывает ListViewItems.Empty()
286 Вызывает ActiveColumns.Empty()
288 Объявляет — const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorPtr.Pin();
289 Если (!PCGEditor.IsValid() || !PCGEditorGraphNode.IsValid())
291   Вызывает RebuildHeaderRow()
293   Если (ListView.IsValid())
295     Вызывает ListView->RequestListRefresh()
298   Завершает вызов без значения
301 Объявляет — const FPCGEditorInspectionDataManager& InspectionDataManager = PCGEditor->GetInspectionDataManager();
303 Объявляет — IPCGGraphExecutionSource* ExecutionSource = InspectionDataManager.GetPCGSourceBeingInspected();
304 Объявляет — const FPCGSourceDataContainer* DataContainer = ExecutionSource ? ExecutionSource->GetExecutionState().GetSourceDataContainer() : nullptr;
306 Объявляет — const UPCGNode* PCGNode = PCGEditorGraphNode->GetPCGNode();
308 Если (!DataContainer || !PCGNode)
310   Вызывает RebuildHeaderRow()
312   Если (ListView.IsValid())
314     Вызывает ListView->RequestListRefresh()
317   Завершает вызов без значения
323 Объявляет — const FPCGGraphExecutionInspection& Inspection = ExecutionSource->GetExecutionState().GetInspection();
324 Объявляет — const TSet<FPCGGraphExecutionInspection::FNodeExecutedNotificationData> StackSet = Inspection.GetExecutedNodeStacks(PCGNode);
325 Если (StackSet.IsEmpty())
327   Вызывает RebuildHeaderRow()
329   Если (ListView.IsValid())
331     Вызывает ListView->RequestListRefresh()
334   Завершает вызов без значения
337 Объявляет — const FPCGDeltaVisualizationRegistry& Registry = FPCGEditorModule::GetConstDeltaVisualizationRegistry();
340 Объявляет — TSet<FName> TrackedColumnIds;
341 Объявляет — TSet<const IPCGDeltaVisualization*> TrackedVisualizers;
343 Объявляет — using namespace PCG::DataOverride;
346 Объявляет — auto ProcessDeltaCollection = [this, &Registry, &TrackedColumnIds, &TrackedVisualizers](const FPCGDeltaCollection* DeltaCollection, FName PinLabel, const FPCGSourceDataStorageKey& StorageKey) { DeltaCollection->ForEachDelta([this, &Registry, &TrackedColumnIds, &TrackedVisualizers, PinLabel, &StorageKey](const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& DeltaStruct) -> bool { const UScriptStruct* ScriptStruct = DeltaStruct.GetScriptStruct(); const IPCGDeltaVisualization* Visualizer = Registry.GetDeltaVisualization(ScriptStruct); // Merge visualizer columns into ActiveColumns (deduplicate by Id). Skip if this visualizer is already tracked. bool bVisualizerIsAlreadyTracked = false; if (Visualizer) { TrackedVisualizers.Add(Visualizer, &bVisualizerIsAlreadyTracked); } if (Visualizer && !bVisualizerIsAlreadyTracked) { for (const FPCGDeltaVisualizerColumnInfo& ColumnInfo : Visualizer->GetColumnInfos()) { bool bColumnAlreadyTracked = false; TrackedColumnIds.Add(ColumnInfo.Id, &bColumnAlreadyTracked); if (!bColumnAlreadyTracked) { ActiveColumns.Add(ColumnInfo); } } } // Create the item. TSharedPtr<FPCGDeltaOverrideItem> NewItem = MakeShared<FPCGDeltaOverrideItem>(); NewItem->DeltaKey = DeltaKey; NewItem->DeltaStruct = DeltaStruct; // Copy NewItem->Visualizer = Visualizer; NewItem->PinLabel = PinLabel; NewItem->OrphanStatus = EPCGDeltaOrphanStatus::Unknown; NewItem->StorageKey = StorageKey; ListViewItems.Emplace(MoveTemp(NewItem)); return true; }); };
387 Объявляет — const TArray<TObjectPtr<UPCGPin>>* OverridePins = Helpers::GetOverridePins(PCGNode);
390 Перебор — for (const FPCGGraphExecutionInspection::FNodeExecutedNotificationData& StackData : StackSet)
392   Объявляет — const FPCGStack& ExecutionStack = StackData.Stack;
393   Объявляет — const FXxHash64 NodeKey = Helpers::ComputeNodeOverrideKey(ExecutionStack, PCGNode);
396   Объявляет — bool bFoundAnyPinData = false;
397   Если (OverridePins)
399     Перебор — for (const UPCGPin* Pin : *OverridePins)
401       Если (!Pin)
403         Переходит к следующей итерации — continue;
406       Объявляет — const FName PinLabel = Pin->Properties.Label;
407       Объявляет — const FPCGSourceDataStorageKey PinDataKey(Constants::DefaultOverrideLabel, Helpers::ComputePinOverrideKey(NodeKey, PinLabel).Hash);
408       Объявляет — FConstSharedStruct SharedStruct = DataContainer->Get<FPCGDeltaCollection>(PinDataKey);
409       Объявляет — const FPCGDeltaCollection* DeltaCollection = SharedStruct.IsValid() ? SharedStruct.GetPtr<const FPCGDeltaCollection>() : nullptr;
411       Если (!DeltaCollection || DeltaCollection->IsEmpty())
413         Переходит к следующей итерации — continue;
416       Записывает в bFoundAnyPinData значение true
417       Вызывает ProcessDeltaCollection(DeltaCollection, PinLabel, PinDataKey)
422   Если (!bFoundAnyPinData)
424     Объявляет — const FPCGSourceDataStorageKey NodeDataKey(Constants::DefaultOverrideLabel, NodeKey.Hash);
425     Объявляет — FConstSharedStruct SharedStruct = DataContainer->Get<FPCGDeltaCollection>(NodeDataKey);
426     Объявляет — const FPCGDeltaCollection* DeltaCollection = SharedStruct.IsValid() ? SharedStruct.GetPtr<const FPCGDeltaCollection>() : nullptr;
428     Если (DeltaCollection && !DeltaCollection->IsEmpty())
430       Вызывает ProcessDeltaCollection(DeltaCollection, NAME_None, NodeDataKey)
436 Перебор — for (const FPCGDeltaOverrideItemPtr& Item : ListViewItems)
438   Если (!Item.IsValid())
440     Переходит к следующей итерации — continue;
443   Записывает в Item->OrphanStatus значение Inspection.IsDeltaResolved(Item->StorageKey, Item->DeltaKey) ? EPCGDeltaOrphanStatus::Resolved : EPCGDeltaOrphanStatus::Orphaned
446 Вызывает RebuildHeaderRow()
448 Если (ListView.IsValid())
450   Вызывает ListView->RequestListRefresh()
```

<a id="sym-585795"></a>

## SPCGEditorGraphDataOverridesView::RefreshDataOverrides::__anon0f32bb430102

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 347 · function

```
SPCGEditorGraphDataOverridesView::RefreshDataOverrides::__anon0f32bb430102(const FPCGDeltaCollection* DeltaCollection, FName PinLabel, const FPCGSourceDataStorageKey& StorageKey)
```

Лямбда AST · строки 347–385

```
346 Захват лямбды — [this, &Registry, &TrackedColumnIds, &TrackedVisualizers]
348 Вызывает DeltaCollection->ForEachDelta([this, &Registry, &TrackedColumnIds, &TrackedVisualizers, PinLabel, &StorageKey](const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& DeltaStruct) -> bool { const UScriptStruct* ScriptStruct = DeltaStruct.GetScriptStruct(); const IPCGDeltaVisualization* Visualizer = Registry.GetDeltaVisualization(ScriptStruct); // Merge visualizer columns into ActiveColumns (deduplicate by Id). Skip if this visualizer is already tracked. bool bVisualizerIsAlreadyTracked = false; if (Visualizer) { TrackedVisualizers.Add(Visualizer, &bVisualizerIsAlreadyTracked); } if (Visualizer && !bVisualizerIsAlreadyTracked) { for (const FPCGDeltaVisualizerColumnInfo& ColumnInfo : Visualizer->GetColumnInfos()) { bool bColumnAlreadyTracked = false; TrackedColumnIds.Add(ColumnInfo.Id, &bColumnAlreadyTracked); if (!bColumnAlreadyTracked) { ActiveColumns.Add(ColumnInfo); } } } // Create the item. TSharedPtr<FPCGDeltaOverrideItem> NewItem = MakeShared<FPCGDeltaOverrideItem>(); NewItem->DeltaKey = DeltaKey; NewItem->DeltaStruct = DeltaStruct; // Copy NewItem->Visualizer = Visualizer; NewItem->PinLabel = PinLabel; NewItem->OrphanStatus = EPCGDeltaOrphanStatus::Unknown; NewItem->StorageKey = StorageKey; ListViewItems.Emplace(MoveTemp(NewItem)); return true; })
```

<a id="sym-585796"></a>

## SPCGEditorGraphDataOverridesView::RefreshDataOverrides::__anon0f32bb430102::__anon0f32bb430202

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 349 · function

```
bool SPCGEditorGraphDataOverridesView::RefreshDataOverrides::__anon0f32bb430102::__anon0f32bb430202(const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& DeltaStruct)
```

Лямбда AST · строки 349–384

```
348 Захват лямбды — [this, &Registry, &TrackedColumnIds, &TrackedVisualizers, PinLabel, &StorageKey]
350 Объявляет — const UScriptStruct* ScriptStruct = DeltaStruct.GetScriptStruct();
351 Объявляет — const IPCGDeltaVisualization* Visualizer = Registry.GetDeltaVisualization(ScriptStruct);
354 Объявляет — bool bVisualizerIsAlreadyTracked = false;
355 Если (Visualizer)
357   Вызывает TrackedVisualizers.Add(Visualizer, &bVisualizerIsAlreadyTracked)
360 Если (Visualizer && !bVisualizerIsAlreadyTracked)
362   Перебор — for (const FPCGDeltaVisualizerColumnInfo& ColumnInfo : Visualizer->GetColumnInfos())
364     Объявляет — bool bColumnAlreadyTracked = false;
365     Вызывает TrackedColumnIds.Add(ColumnInfo.Id, &bColumnAlreadyTracked)
366     Если (!bColumnAlreadyTracked)
368       Вызывает ActiveColumns.Add(ColumnInfo)
374 Объявляет — TSharedPtr<FPCGDeltaOverrideItem> NewItem = MakeShared<FPCGDeltaOverrideItem>();
375 Записывает в NewItem->DeltaKey значение DeltaKey
376 Записывает в NewItem->DeltaStruct значение DeltaStruct
377 Записывает в NewItem->Visualizer значение Visualizer
378 Записывает в NewItem->PinLabel значение PinLabel
379 Записывает в NewItem->OrphanStatus значение EPCGDeltaOrphanStatus::Unknown
380 Записывает в NewItem->StorageKey значение StorageKey
382 Вызывает ListViewItems.Emplace(MoveTemp(NewItem))
383 Возвращает true
```

<a id="sym-585797"></a>

## SPCGEditorGraphDataOverridesView::OnClearNodeOverrides

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 455 · function

```
FReply SPCGEditorGraphDataOverridesView::OnClearNodeOverrides()
```

AST · строки 455–498

```
457 Объявляет — using namespace PCG::DataOverride;
459 Объявляет — const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorPtr.Pin();
460 Если (!PCGEditor.IsValid() || !PCGEditorGraphNode.IsValid())
462   Возвращает FReply::Handled()
465 Объявляет — IPCGGraphExecutionSource* ExecutionSource = PCGEditor->GetInspectionDataManager().GetPCGSourceBeingInspected();
466 Объявляет — FPCGSourceDataContainer* DataContainer = Helpers::GetMutableSourceDataContainer(ExecutionSource);
467 Объявляет — const UPCGNode* PCGNode = PCGEditorGraphNode->GetPCGNode();
468 Если (!DataContainer || !PCGNode)
470   Возвращает FReply::Handled()
474 Объявляет — UObject* SourceObject = Cast<UObject>(ExecutionSource);
475 Если (SourceObject)
477   Вызывает GEditor->BeginTransaction(LOCTEXT("ClearNodeOverrides", "PCG: Clear All Node Overrides"))
478   Вызывает SourceObject->Modify()
481 Перебор — for (const FPCGSourceDataStorageKey& Key : Helpers::CollectNodeStorageKeys(PCGNode, ExecutionSource))
483   Вызывает DataContainer->Remove(Key)
486 Вызывает DataContainer->MarkDirty()
488 Если (SourceObject)
490   Вызывает GEditor->EndTransaction()
493 Вызывает Helpers::RefreshExecutionSource(ExecutionSource)
495 Вызывает RequestRefresh()
497 Возвращает FReply::Handled()
```

<a id="sym-585798"></a>

## SPCGEditorGraphDataOverridesView::GetClearOrphanedOverridesBrush

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 500 · function

```
const FSlateBrush * SPCGEditorGraphDataOverridesView::GetClearOrphanedOverridesBrush() const
```

AST · строки 500–503

```
502 Возвращает FAppStyle::Get().GetBrush(HasOrphanedDeltas() ? "Icons.Unlink" : "Icons.Link")
```

<a id="sym-585799"></a>

## SPCGEditorGraphDataOverridesView::HasOrphanedDeltas

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 505 · function

```
bool SPCGEditorGraphDataOverridesView::HasOrphanedDeltas() const
```

AST · строки 505–511

```
507 Возвращает Algo::AnyOf(ListViewItems, [](const FPCGDeltaOverrideItemPtr& Item) { return Item.IsValid() && Item->OrphanStatus == EPCGDeltaOrphanStatus::Orphaned; })
```

<a id="sym-585800"></a>

## SPCGEditorGraphDataOverridesView::HasOrphanedDeltas::__anon0f32bb430302

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 508 · function

```
SPCGEditorGraphDataOverridesView::HasOrphanedDeltas::__anon0f32bb430302(const FPCGDeltaOverrideItemPtr& Item)
```

Лямбда AST · строки 508–510

```
507 Захват лямбды — []
509 Возвращает Item.IsValid() && Item->OrphanStatus == EPCGDeltaOrphanStatus::Orphaned
```

<a id="sym-585801"></a>

## SPCGEditorGraphDataOverridesView::OnClearOrphanedOverrides

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 514 · function

```
FReply SPCGEditorGraphDataOverridesView::OnClearOrphanedOverrides()
```

AST · строки 514–532

```
516 Объявляет — TArray<FPCGDeltaOverrideItemPtr> OrphanedItems;
517 Вызывает OrphanedItems.Reserve(ListViewItems.Num())
518 Перебор — for (const FPCGDeltaOverrideItemPtr& Item : ListViewItems)
520   Если (Item.IsValid() && Item->OrphanStatus == EPCGDeltaOrphanStatus::Orphaned)
522     Вызывает OrphanedItems.Add(Item)
526 Если (!OrphanedItems.IsEmpty())
528   Вызывает RemoveDeltaItems(MoveTemp(OrphanedItems), PCGDataOverride::Constants::ClearOrphanedOverrides)
531 Возвращает FReply::Handled()
```

<a id="sym-585802"></a>

## SPCGEditorGraphDataOverridesView::OnListViewContextMenuOpening

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 534 · function

```
TSharedPtr<SWidget> SPCGEditorGraphDataOverridesView::OnListViewContextMenuOpening()
```

AST · строки 534–563

```
536 Если (!ListView.IsValid())
538   Возвращает nullptr
541 Объявляет — TArray<FPCGDeltaOverrideItemPtr> SelectedItems = ListView->GetSelectedItems();
542 Вызывает SelectedItems.RemoveAll([](const FPCGDeltaOverrideItemPtr& Item) { return !Item.IsValid(); })
543 Если (SelectedItems.IsEmpty())
545   Возвращает nullptr
548 Объявляет — using namespace PCGDataOverride::Constants;
549 Объявляет — const FText& Label = (SelectedItems.Num() > 1) ? ClearOverrides : ClearOverride;
551 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, /*CommandList=*/nullptr);
552 Вызывает MenuBuilder.BeginSection("PCGDataOverridesContextMenu", LOCTEXT("DataOverridesContextMenuHeader", "Data Override"))
554 Вызывает MenuBuilder.AddMenuEntry( Label, LOCTEXT("ClearOverrideTooltip", "Removes the selected delta overrides from the inspected node and re-executes the graph"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Delete"), FUIAction(FExecuteAction::CreateSP(this, &SPCGEditorGraphDataOverridesView::OnClearSelectedOverrides, MoveTemp(SelectedItems))))
560 Вызывает MenuBuilder.EndSection()
562 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-585803"></a>

## SPCGEditorGraphDataOverridesView::OnListViewContextMenuOpening::__anon0f32bb430402

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 542 · function

```
SPCGEditorGraphDataOverridesView::OnListViewContextMenuOpening::__anon0f32bb430402(const FPCGDeltaOverrideItemPtr& Item)
```

Лямбда AST · строки 542–542

```
542 Захват лямбды — []
542 Возвращает !Item.IsValid()
```

<a id="sym-585804"></a>

## SPCGEditorGraphDataOverridesView::OnClearSelectedOverrides

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 566 · function

```
void SPCGEditorGraphDataOverridesView::OnClearSelectedOverrides(TArray<FPCGDeltaOverrideItemPtr> InItems)
```

AST · строки 566–571

```
568 Объявляет — using namespace PCGDataOverride::Constants;
569 Объявляет — const FText& TransactionText = (InItems.Num() > 1) ? ClearOverrides : ClearOverride;
570 Вызывает RemoveDeltaItems(MoveTemp(InItems), TransactionText)
```

<a id="sym-585805"></a>

## SPCGEditorGraphDataOverridesView::RemoveDeltaItems

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.cpp, строка 573 · function

```
void SPCGEditorGraphDataOverridesView::RemoveDeltaItems(TArray<FPCGDeltaOverrideItemPtr> InItems,const FText & InTransactionText)
```

AST · строки 573–630

```
575 Если (InItems.IsEmpty())
577   Завершает вызов без значения
580 Объявляет — const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorPtr.Pin();
581 Объявляет — IPCGGraphExecutionSource* ExecutionSource = PCGEditor.IsValid() ? PCGEditor->GetInspectionDataManager().GetPCGSourceBeingInspected() : nullptr;
582 Объявляет — FPCGSourceDataContainer* DataContainer = ExecutionSource ? ExecutionSource->GetExecutionState().GetSourceDataContainer() : nullptr;
583 Если (!DataContainer)
585   Завершает вызов без значения
589 Объявляет — UObject* SourceObject = Cast<UObject>(ExecutionSource);
590 Если (SourceObject)
592   Вызывает GEditor->BeginTransaction(InTransactionText)
593   Вызывает SourceObject->Modify()
596 Перебор — for (const FPCGDeltaOverrideItemPtr& Item : InItems)
598   Если (!Item.IsValid())
600     Переходит к следующей итерации — continue;
603   Объявляет — FSharedStruct MutableCollection = DataContainer->GetMutable<FPCGDeltaCollection>(Item->StorageKey);
604   Объявляет — FPCGDeltaCollection* DeltaCollection = MutableCollection.GetPtr<FPCGDeltaCollection>();
605   Если (!DeltaCollection)
607     Переходит к следующей итерации — continue;
610   Вызывает DeltaCollection->Remove(Item->DeltaKey)
613   Если (DeltaCollection->IsEmpty())
615     Вызывает DataContainer->Remove(Item->StorageKey)
619 Вызывает DataContainer->MarkDirty()
621 Если (SourceObject)
623   Вызывает GEditor->EndTransaction()
627 Вызывает PCG::DataOverride::Helpers::RefreshExecutionSource(ExecutionSource)
629 Вызывает RequestRefresh()
```

<a id="sym-585806"></a>

## SPCGDataOverrideRow::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.h, строка 44 · function

```
SPCGDataOverrideRow::SLATE_BEGIN_ARGS(SPCGDataOverrideRow)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-585807"></a>

## SPCGDataOverrideRow::SLATE_ARGUMENT

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.h, строка 45 · prototype

```
SPCGDataOverrideRow::SLATE_ARGUMENT(FPCGDeltaOverrideItemPtr,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-585808"></a>

## SPCGDataOverrideRow::GenerateWidgetForColumn

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.h, строка 49 · prototype

```
TSharedRef<SWidget> SPCGDataOverrideRow::GenerateWidgetForColumn(const FName & InColumnID)
```

[Разбор связанной реализации](symbols-0586.md#sym-585783)

<a id="sym-585809"></a>

## SPCGEditorGraphDataOverridesView::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.h, строка 62 · function

```
SPCGEditorGraphDataOverridesView::SLATE_BEGIN_ARGS(SPCGEditorGraphDataOverridesView)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-585810"></a>

## SPCGEditorGraphDataOverridesView::SLATE_END_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.h, строка 63 · prototype

```
SPCGEditorGraphDataOverridesView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-585811"></a>

## SPCGEditorGraphDataOverridesView::Tick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.h, строка 68 · prototype

```
void SPCGEditorGraphDataOverridesView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0586.md#sym-585786)

<a id="sym-585812"></a>

## SPCGEditorGraphDataOverridesView::SetNodeBeingInspected

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.h, строка 71 · prototype

```
void SPCGEditorGraphDataOverridesView::SetNodeBeingInspected(UPCGEditorGraphNodeBase * InNode)
```

[Разбор связанной реализации](symbols-0586.md#sym-585787)

Комментарий исходника

```
To mirror the ALV
```

<a id="sym-585813"></a>

## SPCGEditorGraphDataOverridesView::GetNodeBeingInspected

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.h, строка 72 · prototype

```
UPCGEditorGraphNodeBase * SPCGEditorGraphDataOverridesView::GetNodeBeingInspected() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585788)

<a id="sym-585814"></a>

## SPCGEditorGraphDataOverridesView::ClearItems

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.h, строка 74 · prototype

```
void SPCGEditorGraphDataOverridesView::ClearItems()
```

[Разбор связанной реализации](symbols-0586.md#sym-585789)

<a id="sym-585815"></a>

## SPCGEditorGraphDataOverridesView::RequestRefresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.h, строка 75 · prototype

```
void SPCGEditorGraphDataOverridesView::RequestRefresh()
```

[Разбор связанной реализации](symbols-0586.md#sym-585790)

<a id="sym-585816"></a>

## SPCGEditorGraphDataOverridesView::OnClearNodeOverrides

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.h, строка 78 · prototype

```
FReply SPCGEditorGraphDataOverridesView::OnClearNodeOverrides()
```

[Разбор связанной реализации](symbols-0586.md#sym-585797)

<a id="sym-585817"></a>

## SPCGEditorGraphDataOverridesView::OnClearOrphanedOverrides

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.h, строка 79 · prototype

```
FReply SPCGEditorGraphDataOverridesView::OnClearOrphanedOverrides()
```

[Разбор связанной реализации](symbols-0586.md#sym-585801)

<a id="sym-585818"></a>

## SPCGEditorGraphDataOverridesView::HasOrphanedDeltas

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.h, строка 80 · prototype

```
bool SPCGEditorGraphDataOverridesView::HasOrphanedDeltas() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585799)

<a id="sym-585819"></a>

## SPCGEditorGraphDataOverridesView::GetClearOrphanedOverridesBrush

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.h, строка 81 · prototype

```
const FSlateBrush * SPCGEditorGraphDataOverridesView::GetClearOrphanedOverridesBrush() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585798)

<a id="sym-585820"></a>

## SPCGEditorGraphDataOverridesView::OnClearSelectedOverrides

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.h, строка 82 · prototype

```
void SPCGEditorGraphDataOverridesView::OnClearSelectedOverrides(TArray<FPCGDeltaOverrideItemPtr> InItems)
```

[Разбор связанной реализации](symbols-0586.md#sym-585804)

<a id="sym-585821"></a>

## SPCGEditorGraphDataOverridesView::RemoveDeltaItems

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.h, строка 83 · prototype

```
void SPCGEditorGraphDataOverridesView::RemoveDeltaItems(TArray<FPCGDeltaOverrideItemPtr> InItems,const FText & InTransactionText)
```

[Разбор связанной реализации](symbols-0586.md#sym-585805)

<a id="sym-585822"></a>

## SPCGEditorGraphDataOverridesView::OnGenerateRow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.h, строка 85 · prototype

```
TSharedRef<ITableRow> SPCGEditorGraphDataOverridesView::OnGenerateRow(FPCGDeltaOverrideItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0586.md#sym-585791)

<a id="sym-585823"></a>

## SPCGEditorGraphDataOverridesView::OnListViewContextMenuOpening

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.h, строка 86 · prototype

```
TSharedPtr<SWidget> SPCGEditorGraphDataOverridesView::OnListViewContextMenuOpening()
```

[Разбор связанной реализации](symbols-0586.md#sym-585802)

<a id="sym-585824"></a>

## SPCGEditorGraphDataOverridesView::OnInspectedStackChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.h, строка 88 · prototype

```
void SPCGEditorGraphDataOverridesView::OnInspectedStackChanged(const FPCGStack & InPCGStack)
```

[Разбор связанной реализации](symbols-0586.md#sym-585792)

<a id="sym-585825"></a>

## SPCGEditorGraphDataOverridesView::RefreshDataOverrides

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.h, строка 89 · prototype

```
void SPCGEditorGraphDataOverridesView::RefreshDataOverrides()
```

[Разбор связанной реализации](symbols-0586.md#sym-585794)

<a id="sym-585826"></a>

## SPCGEditorGraphDataOverridesView::RebuildHeaderRow

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDataOverrides.h, строка 90 · prototype

```
void SPCGEditorGraphDataOverridesView::RebuildHeaderRow()
```

[Разбор связанной реализации](symbols-0586.md#sym-585793)

<a id="sym-585827"></a>

## PCGEditorGraphDebugObjectTree::GetRowIconState

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 38 · function

```
void PCGEditorGraphDebugObjectTree::GetRowIconState(FPCGEditorGraphDebugObjectItemPtr Item,const FSlateBrush * & OutBrush,FLinearColor & OutColorAndOpacity)
```

AST · строки 38–45

```
40 Записывает в OutBrush значение Item->GetIcon()
42 Объявляет — const FLinearColor DefaultGraphColor = CastChecked<UAssetDefinition_PCGGraphInterface>(UAssetDefinition_PCGGraphInterface::StaticClass()->GetDefaultObject(false))->GetAssetColor();
44 Записывает в OutColorAndOpacity значение Item->IsDebuggable() ? DefaultGraphColor : FLinearColor(1.0f, 1.0f, 1.0f, 0.5f)
```

<a id="sym-585828"></a>

## PCGEditorGraphDebugObjectTree::StackContainsErrorOrWarning

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 47 · function

```
bool PCGEditorGraphDebugObjectTree::StackContainsErrorOrWarning(const FPCGStack * InStack)
```

AST · строки 47–75

```
49 Если (!InStack)
51   Возвращает false
54 Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
56   Объявляет — bool bHasErrorOrWarning = false;
57   Вызывает PCGEditorModule->GetNodeVisualLogs().ForAllMatchingLogs(*InStack, [&bHasErrorOrWarning](const FPCGStack& InStack, const FPCGPerNodeVisualLogs& InLogs) { for(const FPCGNodeLogEntry& LogEntry : InLogs) { if (LogEntry.Verbosity > ELogVerbosity::NoLogging && LogEntry.Verbosity <= ELogVerbosity::Warning) { bHasErrorOrWarning = true; return false; } } return true; })
71   Возвращает bHasErrorOrWarning
74 Возвращает false
```

<a id="sym-585829"></a>

## PCGEditorGraphDebugObjectTree::StackContainsErrorOrWarning::__anonbef254840102

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 58 · function

```
PCGEditorGraphDebugObjectTree::StackContainsErrorOrWarning::__anonbef254840102(const FPCGStack& InStack, const FPCGPerNodeVisualLogs& InLogs)
```

Лямбда AST · строки 58–69

```
57 Захват лямбды — [&bHasErrorOrWarning]
59 Перебор — for(const FPCGNodeLogEntry& LogEntry : InLogs)
61   Если (LogEntry.Verbosity > ELogVerbosity::NoLogging && LogEntry.Verbosity <= ELogVerbosity::Warning)
63     Записывает в bHasErrorOrWarning значение true
64     Возвращает false
68 Возвращает true
```

<a id="sym-585830"></a>

## PCGEditorGraphDebugObjectTree::GetErrorInfoInternal

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 77 · function

```
void PCGEditorGraphDebugObjectTree::GetErrorInfoInternal(FPCGEditorGraphDebugObjectItemPtr Item,ELogVerbosity::Type & OutMinVerbosity,ELogVerbosity::Type & OutMinLocalVerbosity,FPCGPerNodeVisualLogs & OutLogs)
```

AST · строки 77–106

```
79 Если (!Item || !ensure(Item->GetPCGStack()))
81   Завершает вызов без значения
84 Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
86   Вызывает PCGEditorModule->GetNodeVisualLogs().ForAllMatchingLogs(*Item->GetPCGStack(), [&Item, &OutLogs, &OutMinVerbosity, &OutMinLocalVerbosity](const FPCGStack& InStack, const FPCGPerNodeVisualLogs& InLogs) { // Need to verify this, and clarify this when it's a loop item. // i.e. should get the graph + loop index and compare const bool bIsLocal = Item->GetPCGStack()->GetGraphForCurrentFrame() == InStack.GetGraphForCurrentFrame(); for (const FPCGNodeLogEntry& LogEntry : InLogs) { OutMinVerbosity = FMath::Min(OutMinVerbosity, LogEntry.Verbosity); if (bIsLocal) { OutMinLocalVerbosity = FMath::Min(OutMinLocalVerbosity, LogEntry.Verbosity); } } OutLogs.Append(InLogs); return true; })
```

<a id="sym-585831"></a>

## PCGEditorGraphDebugObjectTree::GetErrorInfoInternal::__anonbef254840202

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 87 · function

```
PCGEditorGraphDebugObjectTree::GetErrorInfoInternal::__anonbef254840202(const FPCGStack& InStack, const FPCGPerNodeVisualLogs& InLogs)
```

Лямбда AST · строки 87–104

```
86 Захват лямбды — [&Item, &OutLogs, &OutMinVerbosity, &OutMinLocalVerbosity]
90 Объявляет — const bool bIsLocal = Item->GetPCGStack()->GetGraphForCurrentFrame() == InStack.GetGraphForCurrentFrame();
92 Перебор — for (const FPCGNodeLogEntry& LogEntry : InLogs)
94   Записывает в OutMinVerbosity значение FMath::Min(OutMinVerbosity, LogEntry.Verbosity)
96   Если (bIsLocal)
98     Записывает в OutMinLocalVerbosity значение FMath::Min(OutMinLocalVerbosity, LogEntry.Verbosity)
102 Вызывает OutLogs.Append(InLogs)
103 Возвращает true
```

<a id="sym-585832"></a>

## PCGEditorGraphDebugObjectTree::GetSubtreeErrorInfo

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 111 · function

```
void PCGEditorGraphDebugObjectTree::GetSubtreeErrorInfo(const FPCGEditorGraphDebugObjectItemPtr & Item,ELogVerbosity::Type & OutMinVerbosity,FPCGPerNodeVisualLogs & OutLogs)
```

AST · строки 111–127

```
113 Перебор — for (const FPCGEditorGraphDebugObjectItemPtr& Child : Item->GetChildren())
116   Объявляет — ELogVerbosity::Type DummyLocalVerbosity = ELogVerbosity::All;
117   Объявляет — FPCGPerNodeVisualLogs ChildLogs;
118   Вызывает GetErrorInfoInternal(Child, OutMinVerbosity, DummyLocalVerbosity, ChildLogs)
120   Перебор — for (const FPCGNodeLogEntry& Entry : ChildLogs)
122     Вызывает OutLogs.AddUnique(Entry)
125   Вызывает GetSubtreeErrorInfo(Child, OutMinVerbosity, OutLogs)
```

<a id="sym-585833"></a>

## PCGEditorGraphDebugObjectTree::GetErrorInfo

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 129 · function

```
void PCGEditorGraphDebugObjectTree::GetErrorInfo(FPCGEditorGraphDebugObjectItemPtr Item,EVisibility & OutIconVisibility,FText & OutIconTooltipText,FLinearColor & OutIconColorAndOpacity,FLinearColor & OutRowTextColorAndOpacity)
```

AST · строки 129–172

```
131 Записывает в OutIconVisibility значение EVisibility::Hidden
132 Записывает в OutIconTooltipText значение FText()
133 Записывает в OutIconColorAndOpacity значение FLinearColor::White
134 Записывает в OutRowTextColorAndOpacity значение FLinearColor::White
136 Объявляет — ELogVerbosity::Type MinLocalVerbosity = ELogVerbosity::All;
137 Объявляет — ELogVerbosity::Type MinVerbosity = ELogVerbosity::All;
138 Объявляет — FPCGPerNodeVisualLogs Logs;
140 Если (Item)
144   Если (!Item->IsRootGenerationItem())
146     Вызывает GetErrorInfoInternal(Item, MinVerbosity, MinLocalVerbosity, Logs)
150   Вызывает GetSubtreeErrorInfo(Item, MinVerbosity, Logs)
153 Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
155   Записывает в OutIconTooltipText значение PCGEditorModule->GetNodeVisualLogs().GetSummaryTextWithSources(Logs, nullptr)
158 Записывает в OutIconVisibility значение OutIconTooltipText.IsEmpty() ? EVisibility::Hidden : EVisibility::Visible
160 Объявляет — constexpr FLinearColor WarningColor(1.0f, 0.75f, 0.0f, 0.9f);
161 Объявляет — constexpr FLinearColor ErrorColor(1.0f, 0.0f, 0.0f, 0.9f);
163 Если (MinLocalVerbosity < ELogVerbosity::All)
165   Записывает в OutRowTextColorAndOpacity значение MinLocalVerbosity <= ELogVerbosity::Error ? ErrorColor : WarningColor
168 Если (MinVerbosity < ELogVerbosity::All)
170   Записывает в OutIconColorAndOpacity значение MinVerbosity <= ELogVerbosity::Error ? ErrorColor : WarningColor
```

<a id="sym-585834"></a>

## PCGEditorGraphDebugObjectTree::GetStringFromName

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 174 · function

```
FString PCGEditorGraphDebugObjectTree::GetStringFromName(FName InName,bool bForSorting)
```

AST · строки 174–184

```
176 Если (bForSorting)
178   Возвращает InName.GetPlainNameString() + FString::Printf(TEXT("%06d"), InName.GetNumber())
180 Иначе
182   Возвращает InName.ToString()
```

<a id="sym-585835"></a>

## PCGEditorGraphDebugObjectTree::GetRowFont

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 186 · function

```
FSlateFontInfo PCGEditorGraphDebugObjectTree::GetRowFont(FPCGEditorGraphDebugObjectItemPtr Item)
```

AST · строки 186–207

```
188 Объявляет — const bool bUseBold = Item->IsSelected();
189 Объявляет — const bool bUseItalic = Item->IsDynamic();
191 Если (!bUseBold && !bUseItalic)
193   Возвращает FAppStyle::GetFontStyle("NormalFont")
195 Иначе
195   Если (bUseBold && !bUseItalic)
197     Возвращает FAppStyle::GetFontStyle("NormalFontBold")
199   Иначе
199     Если (!bUseBold && bUseItalic)
201       Возвращает FAppStyle::GetFontStyle("NormalFontItalic")
203     Иначе
205       Возвращает FAppStyle::GetFontStyle("NormalFontBoldItalic")
```

<a id="sym-585836"></a>

## FPCGEditorGraphDebugObjectItem::AddChild

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 210 · function

```
void FPCGEditorGraphDebugObjectItem::AddChild(TSharedRef<FPCGEditorGraphDebugObjectItem> InChild)
```

AST · строки 210–215

```
212 Вызывает check(!Children.Contains(InChild))
213 Записывает в InChild->Parent значение AsShared()
214 Вызывает Children.Add(MoveTemp(InChild))
```

<a id="sym-585837"></a>

## FPCGEditorGraphDebugObjectItem::GetIcon

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 217 · function

```
const FSlateBrush * FPCGEditorGraphDebugObjectItem::GetIcon() const
```

AST · строки 217–220

```
219 Возвращает FSlateIconFinder::FindIconBrushForClass(UPCGGraph::StaticClass())
```

<a id="sym-585838"></a>

## FPCGEditorGraphDebugObjectItem::GetChildren

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 222 · function

```
const TSet<TSharedPtr<FPCGEditorGraphDebugObjectItem>> & FPCGEditorGraphDebugObjectItem::GetChildren() const
```

Границы Ctags · строки 222–225

```
224 Возвращает Children
```

<a id="sym-585839"></a>

## FPCGEditorGraphDebugObjectItem::GetParent

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 227 · function

```
FPCGEditorGraphDebugObjectItemPtr FPCGEditorGraphDebugObjectItem::GetParent() const
```

Возвращает результат Parent.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает Parent.Pin()
```

<a id="sym-585840"></a>

## FPCGEditorGraphDebugObjectItem::SortChildren

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 232 · function

```
void FPCGEditorGraphDebugObjectItem::SortChildren(bool bIsAscending,bool bIsRecursive)
```

AST · строки 232–264

```
234 Вызывает Children.Sort([bIsAscending](const FPCGEditorGraphDebugObjectItemPtr& InLHS, const FPCGEditorGraphDebugObjectItemPtr& InRHS) { // If both items have an explicit sort priority like a loop index, this is the primary sort key. const int32 IndexLHS = InLHS->GetSortPriority(); const int32 IndexRHS = InRHS->GetSortPriority(); if (IndexLHS != INDEX_NONE && IndexRHS != INDEX_NONE) { return (IndexLHS < IndexRHS) == bIsAscending; } // Next sort priority is presence or not of children. Items without children are shown first to reduce the possibility that // a child item ends up displayed far away from its parent item when the tree is expanded. const int HasChildrenLHS = InLHS->Children.Num() ? 1 : 0; const int HasChildrenRHS = InRHS->Children.Num() ? 1 : 0; if (HasChildrenLHS != HasChildrenRHS) { return (HasChildrenLHS < HasChildrenRHS) == bIsAscending; } // Otherwise fall back to alphanumeric order. return (InLHS->GetLabel(/*bForSorting=*/true) < InRHS->GetLabel(/*bForSorting=*/true)) == bIsAscending; })
257 Если (bIsRecursive)
259   Перебор — for (const FPCGEditorGraphDebugObjectItemPtr& Child : Children)
261     Вызывает Child->SortChildren(bIsAscending, bIsRecursive)
```

<a id="sym-585841"></a>

## FPCGEditorGraphDebugObjectItem::SortChildren::__anonbef254840302

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 235 · function

```
FPCGEditorGraphDebugObjectItem::SortChildren::__anonbef254840302(const FPCGEditorGraphDebugObjectItemPtr& InLHS, const FPCGEditorGraphDebugObjectItemPtr& InRHS)
```

Лямбда AST · строки 235–255

```
234 Захват лямбды — [bIsAscending]
237 Объявляет — const int32 IndexLHS = InLHS->GetSortPriority();
238 Объявляет — const int32 IndexRHS = InRHS->GetSortPriority();
239 Если (IndexLHS != INDEX_NONE && IndexRHS != INDEX_NONE)
241   Возвращает (IndexLHS < IndexRHS) == bIsAscending
246 Объявляет — const int HasChildrenLHS = InLHS->Children.Num() ? 1 : 0;
247 Объявляет — const int HasChildrenRHS = InRHS->Children.Num() ? 1 : 0;
248 Если (HasChildrenLHS != HasChildrenRHS)
250   Возвращает (HasChildrenLHS < HasChildrenRHS) == bIsAscending
254 Возвращает (InLHS->GetLabel(/*bForSorting=*/true) < InRHS->GetLabel(/*bForSorting=*/true)) == bIsAscending
```

<a id="sym-585842"></a>

## FPCGEditorGraphDebugObjectItem_Actor::GetLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 266 · function

```
FString FPCGEditorGraphDebugObjectItem_Actor::GetLabel(bool bForSorting) const
```

AST · строки 266–276

```
268 Если (Actor.IsValid())
270   Возвращает PCGHelpers::IsServer(Actor->GetWorld()) ? (Actor->GetActorNameOrLabel() + FString(TEXT(" (Server)"))) : Actor->GetActorNameOrLabel()
272 Иначе
274   Возвращает FString()
```

<a id="sym-585843"></a>

## FPCGEditorGraphDebugObjectItem_Actor::GetIcon

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 278 · function

```
const FSlateBrush * FPCGEditorGraphDebugObjectItem_Actor::GetIcon() const
```

AST · строки 278–282

```
280 Объявляет — const UObject* Object = Actor.Get();
281 Возвращает FSlateIconFinder::FindIconBrushForClass(Object ? Object->GetClass() : AActor::StaticClass())
```

<a id="sym-585844"></a>

## FPCGEditorGraphDebugObjectItem_PCGSource::GetLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 284 · function

```
FString FPCGEditorGraphDebugObjectItem_PCGSource::GetLabel(bool bForSorting) const
```

AST · строки 284–322

```
287 Если (LabelOverride.IsSet())
289   Возвращает LabelOverride.GetValue()
292 Объявляет — const IPCGGraphExecutionSource* Source = Cast<IPCGGraphExecutionSource>(PCGSource.GetObject());
293 Если (!Source)
295   Возвращает FString()
299 Если (bUseHierarchicalLabel)
301   Если (Source->GetExecutionState().IsLocalSource())
303     Объявляет — const uint32 GridSize = Source->GetExecutionState().GetGenerationGridSize();
304     Объявляет — const FIntVector GridCoords = Source->GetExecutionState().GetGenerationGridCoords();
305     Возвращает FString::Printf(TEXT("%gm (%d, %d, %d)"), GridSize / 100.0, GridCoords.X, GridCoords.Y, GridCoords.Z)
308   Если (Source->GetExecutionState().IsPartitioned())
310     Возвращает TEXT("Unbounded (UB)")
314 Если (PCGGraph.IsValid())
316   Возвращает Source->GetExecutionState().GetDebugName() + FString(TEXT(" - ")) + (PCGGraph->GetTitleOverride().IsSet() ? PCGGraph->GetTitleOverride().GetValue().ToString() : PCGEditorGraphDebugObjectTree::GetStringFromName(PCGGraph->GetFName(), bForSorting))
321 Возвращает FString()
```

<a id="sym-585845"></a>

## FPCGEditorGraphDebugObjectItem_PCGSubgraph::GetLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 324 · function

```
FString FPCGEditorGraphDebugObjectItem_PCGSubgraph::GetLabel(bool bForSorting) const
```

AST · строки 324–334

```
326 Если (PCGNode.IsValid() && PCGGraph.IsValid())
328   Возвращает (PCGGraph->GetTitleOverride().IsSet() ? PCGGraph->GetTitleOverride().GetValue().ToString() : PCGEditorGraphDebugObjectTree::GetStringFromName(PCGGraph->GetFName(), bForSorting)) + FString(TEXT(" - ")) + (PCGNode->HasAuthoredTitle() ? PCGNode->GetAuthoredTitleLine().ToString() : PCGEditorGraphDebugObjectTree::GetStringFromName(PCGNode->GetFName(), bForSorting))
333 Возвращает FString()
```

<a id="sym-585846"></a>

## FPCGEditorGraphDebugObjectItem_PCGSubgraph::GetIcon

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 336 · function

```
const FSlateBrush * FPCGEditorGraphDebugObjectItem_PCGSubgraph::GetIcon() const
```

AST · строки 336–346

```
338 Если (SubgraphType == EPCGEditorSubgraphNodeType::LoopSubgraph)
340   Возвращает FAppStyle::Get().GetBrush("GraphEditor.Macro.Loop_16x")
342 Иначе
344   Возвращает FPCGEditorGraphDebugObjectItem::GetIcon()
```

<a id="sym-585847"></a>

## FPCGEditorGraphDebugObjectItem_PCGLoopIndex::GetLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 348 · function

```
FString FPCGEditorGraphDebugObjectItem_PCGLoopIndex::GetLabel(bool bForSorting) const
```

AST · строки 348–351

```
350 Возвращает FString::Format(TEXT("{0}"), { LoopIndex })
```

<a id="sym-585848"></a>

## SPCGEditorGraphDebugObjectItemRow::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 353 · function

```
void SPCGEditorGraphDebugObjectItemRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,FPCGEditorGraphDebugObjectItemPtr InItem)
```

AST · строки 353–451

```
355 Записывает в Item значение InItem
358 Записывает в OnDoubleClick значение InArgs._OnDoubleClick
359 Записывает в OnJumpTo значение InArgs._OnJumpTo
360 Записывает в OnFocus значение InArgs._OnFocus
361 Записывает в CanJumpTo значение InArgs._CanJumpTo
362 Записывает в CanFocus значение InArgs._CanFocus
365 Объявляет — const FSlateBrush* RowIcon = nullptr;
366 Объявляет — FLinearColor RowIconColorAndOpacity;
367 Вызывает PCGEditorGraphDebugObjectTree::GetRowIconState(Item, RowIcon, RowIconColorAndOpacity)
370 Объявляет — FText ErrorIconTooltipText;
371 Объявляет — EVisibility ErrorIconVisibility;
372 Объявляет — FLinearColor ErrorIconColorAndOpacity;
373 Объявляет — FLinearColor RowTextColorAndOpacity;
374 Вызывает PCGEditorGraphDebugObjectTree::GetErrorInfo(InItem, ErrorIconVisibility, ErrorIconTooltipText, ErrorIconColorAndOpacity, RowTextColorAndOpacity)
377 Если (ErrorIconVisibility != EVisibility::Hidden && RowTextColorAndOpacity != FLinearColor::White)
379   Объявляет — const float OriginalOpacity = RowIconColorAndOpacity.A;
380   Записывает в RowIconColorAndOpacity значение RowTextColorAndOpacity
381   Записывает в RowIconColorAndOpacity.A значение OriginalOpacity
384 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(6.0f, 0.0f) [ SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .ColorAndOpacity(RowIconColorAndOpacity) .Image(RowIcon) ] +SHorizontalBox::Slot() [ SNew(STextBlock) .Text(FText::FromString(Item->GetLabel())) .ToolTipText(FText::FromString(Item->GetLabel())) .Font_Lambda([this]() { return PCGEditorGraphDebugObjectTree::GetRowFont(Item); }) // Highlight based on data available for currently inspected node. Computed dynamically in lambda to respond to inspection changes. .ColorAndOpacity_Lambda([this, RowTextColorAndOpacity](){ return Item->IsGrayedOut() ? FColor(75, 75, 75) : RowTextColorAndOpacity; }) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SImage) .Visibility(ErrorIconVisibility) .ToolTipText(ErrorIconTooltipText) .Image(FAppStyle::Get().GetBrush("Icons.Error")) .ColorAndOpacity(ErrorIconColorAndOpacity) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .Visibility_Lambda([this]() { return IsHovered() ? EVisibility::Visible : EVisibility::Hidden; }) .OnClicked(this, &SPCGEditorGraphDebugObjectItemRow::FocusClicked) .IsEnabled(this, &SPCGEditorGraphDebugObjectItemRow::IsFocusEnabled) .ToolTipText(LOCTEXT("FocusOnNode", "Show the calling node in the current graph.")) .ContentPadding(0.0f) [ SNew(SImage) .Image(FPCGEditorStyle::Get().GetBrush("PCG.Editor.ZoomToSelection")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .Visibility_Lambda([this]() { return IsHovered() ? EVisibility::Visible : EVisibility::Hidden; }) .OnClicked(this, &SPCGEditorGraphDebugObjectItemRow::JumpToClicked) .IsEnabled(this, &SPCGEditorGraphDebugObjectItemRow::IsJumpToEnabled) .ToolTipText(LOCTEXT("JumpToGraph", "Jump to graph, with this debug object context.")) .ContentPadding(0.0f) [ SNew(SImage) .Image(FPCGEditorStyle::Get().GetBrush("PCG.Editor.JumpTo")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-585849"></a>

## SPCGEditorGraphDebugObjectItemRow::Construct::__anonbef254840402

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 401 · function

```
SPCGEditorGraphDebugObjectItemRow::Construct::__anonbef254840402()
```

Лямбда AST · строки 401–401

```
401 Захват лямбды — [this]
401 Возвращает PCGEditorGraphDebugObjectTree::GetRowFont(Item)
```

<a id="sym-585850"></a>

## SPCGEditorGraphDebugObjectItemRow::Construct::__anonbef254840502

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 403 · function

```
SPCGEditorGraphDebugObjectItemRow::Construct::__anonbef254840502()
```

Лямбда AST · строки 403–403

```
403 Захват лямбды — [this, RowTextColorAndOpacity]
403 Возвращает Item->IsGrayedOut() ? FColor(75, 75, 75) : RowTextColorAndOpacity
```

<a id="sym-585851"></a>

## SPCGEditorGraphDebugObjectItemRow::Construct::__anonbef254840602

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 422 · function

```
SPCGEditorGraphDebugObjectItemRow::Construct::__anonbef254840602()
```

Лямбда AST · строки 422–422

```
422 Захват лямбды — [this]
422 Возвращает IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-585852"></a>

## SPCGEditorGraphDebugObjectItemRow::Construct::__anonbef254840702

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 439 · function

```
SPCGEditorGraphDebugObjectItemRow::Construct::__anonbef254840702()
```

Лямбда AST · строки 439–439

```
439 Захват лямбды — [this]
439 Возвращает IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-585853"></a>

## SPCGEditorGraphDebugObjectItemRow::OnMouseButtonDoubleClick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 453 · function

```
FReply SPCGEditorGraphDebugObjectItemRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 453–461

```
455 Если (Item.IsValid() && OnDoubleClick.IsBound())
457   Вызывает OnDoubleClick.Execute(Item)
460 Возвращает FReply::Handled()
```

<a id="sym-585854"></a>

## SPCGEditorGraphDebugObjectItemRow::FocusClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 463 · function

```
FReply SPCGEditorGraphDebugObjectItemRow::FocusClicked() const
```

AST · строки 463–471

```
465 Если (Item.IsValid() && OnFocus.IsBound())
467   Вызывает OnFocus.Execute(Item)
470 Возвращает FReply::Handled()
```

<a id="sym-585855"></a>

## SPCGEditorGraphDebugObjectItemRow::JumpToClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 473 · function

```
FReply SPCGEditorGraphDebugObjectItemRow::JumpToClicked() const
```

AST · строки 473–481

```
475 Если (Item.IsValid() && OnJumpTo.IsBound())
477   Вызывает OnJumpTo.Execute(Item)
480 Возвращает FReply::Handled()
```

<a id="sym-585856"></a>

## SPCGEditorGraphDebugObjectItemRow::IsJumpToEnabled

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 483 · function

```
bool SPCGEditorGraphDebugObjectItemRow::IsJumpToEnabled() const
```

AST · строки 483–493

```
485 Если (Item.IsValid() && CanJumpTo.IsBound())
487   Возвращает CanJumpTo.Execute(Item)
489 Иначе
491   Возвращает true
```

<a id="sym-585857"></a>

## SPCGEditorGraphDebugObjectItemRow::IsFocusEnabled

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 495 · function

```
bool SPCGEditorGraphDebugObjectItemRow::IsFocusEnabled() const
```

AST · строки 495–505

```
497 Если (Item.IsValid() && CanFocus.IsBound())
499   Возвращает CanFocus.Execute(Item)
501 Иначе
503   Возвращает true
```

<a id="sym-585858"></a>

## SPCGEditorGraphDebugObjectTree::~SPCGEditorGraphDebugObjectTree

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 507 · function

```
SPCGEditorGraphDebugObjectTree::~SPCGEditorGraphDebugObjectTree()
```

Передаёт управление USelection::SelectionChangedEvent.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 507–510

```
509 Вызывает USelection::SelectionChangedEvent.RemoveAll(this)
```

<a id="sym-585859"></a>

## SPCGEditorGraphDebugObjectTree::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 512 · function

```
void SPCGEditorGraphDebugObjectTree::Construct(const FArguments & InArgs,TSharedPtr<FPCGEditor> InPCGEditor)
```

AST · строки 512–633

```
514 Вызывает check(InPCGEditor)
515 Записывает в PCGEditor значение InPCGEditor
517 Вызывает GConfig->GetBool(TEXT("PCGDebugObjectTree"), TEXT("bUseHierarchicalView"), bUseHierarchicalView, GEditorPerProjectIni)
519 Вызывает USelection::SelectionChangedEvent.AddSP(this, &SPCGEditorGraphDebugObjectTree::OnEditorSelectionChanged)
521 Объявляет — const TSharedRef<SScrollBar> VerticalScrollBar = SNew(SScrollBar) .Orientation(Orient_Vertical) .Thickness(FVector2D(12.0f, 12.0f));
525 Записывает в DebugObjectTreeView значение SNew(STreeView<FPCGEditorGraphDebugObjectItemPtr>) .TreeItemsSource(&RootItems) .OnGenerateRow(this, &SPCGEditorGraphDebugObjectTree::MakeTreeRowWidget) .OnGetChildren(this, &SPCGEditorGraphDebugObjectTree::OnGetChildren) .OnSelectionChanged(this, &SPCGEditorGraphDebugObjectTree::OnSelectionChanged) .OnExpansionChanged(this, &SPCGEditorGraphDebugObjectTree::OnExpansionChanged) .OnSetExpansionRecursive(this, &SPCGEditorGraphDebugObjectTree::OnSetExpansionRecursive) .SelectionMode(ESelectionMode::SingleToggle) .AllowOverscroll(EAllowOverscroll::No) .ExternalScrollbar(VerticalScrollBar) .ConsumeMouseWheel(EConsumeMouseWheel::Always) .OnContextMenuOpening(FOnContextMenuOpening::CreateSP(this, &SPCGEditorGraphDebugObjectTree::OpenContextMenu))
538 Объявляет — const TSharedRef<SWidget> SetButton = PropertyCustomizationHelpers::MakeUseSelectedButton( FSimpleDelegate::CreateSP(this, &SPCGEditorGraphDebugObjectTree::SetDebugObjectFromSelection_OnClicked), LOCTEXT("SetDebugObject", "Set debug object from Level Editor selection."), TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(this, &SPCGEditorGraphDebugObjectTree::IsSetDebugObjectFromSelectionButtonEnabled)));
543 Объявляет — TSharedPtr<SLayeredImage> FilterImage = SNew(SLayeredImage) .Image(FAppStyle::Get().GetBrush("DetailsView.ViewOptions")) .ColorAndOpacity(FSlateColor::UseForeground());
547 Вызывает FilterImage->AddLayer(TAttribute<const FSlateBrush*>(this, &SPCGEditorGraphDebugObjectTree::GetFilterBadgeIcon))
549 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f) [ SetButton ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SPCGEditorGraphDebugObjectTree::FocusOnDebugObject_OnClicked) .IsEnabled(this, &SPCGEditorGraphDebugObjectTree::IsFocusOnDebugObjectButtonEnabled) .ToolTipText(LOCTEXT("DebugSelectActor", "Select and frame the debug actor in the Level Editor.")) .ContentPadding(0.0f) [ SNew(SImage) .Image(FPCGEditorStyle::Get().GetBrush("PCG.Editor.ZoomToSelection")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f) [ SNew(SCheckBox) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox")) .IsChecked(this, &SPCGEditorGraphDebugObjectTree::IsUsingHierarchicalView) .OnCheckStateChanged_Lambda([this](ECheckBoxState) { ToggleHierarchicalView(); }) .ToolTipText(LOCTEXT("ToggleHierarchicalView", "Hierarchical grid view: groups sources by original actor with nested grid hierarchy instead of showing partition actors.")) .Padding(4.0f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("LevelEditor.Tabs.Outliner")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f) [ SNew(SComboButton) .HasDownArrow(false) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnGetMenuContent(this, &SPCGEditorGraphDebugObjectTree::OpenFilterMenu) .ContentPadding(0.0f) .ButtonContent() [ FilterImage.ToSharedRef() ] ] ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ DebugObjectTreeView.ToSharedRef() ] +SHorizontalBox::Slot() .AutoWidth() [ VerticalScrollBar ] ] ]
632 Вызывает RequestRefresh()
```

<a id="sym-585860"></a>

## SPCGEditorGraphDebugObjectTree::Construct::__anonbef254840802

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 589 · function

```
SPCGEditorGraphDebugObjectTree::Construct::__anonbef254840802(ECheckBoxState)
```

Лямбда AST · строки 589–589

```
589 Захват лямбды — [this]
589 Вызывает ToggleHierarchicalView()
```

<a id="sym-585861"></a>

## SPCGEditorGraphDebugObjectTree::Tick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 635 · function

```
void SPCGEditorGraphDebugObjectTree::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 635–640

```
637 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
639 Вызывает OnTick(InCurrentTime)
```

<a id="sym-585862"></a>

## SPCGEditorGraphDebugObjectTree::OnTick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 642 · function

```
void SPCGEditorGraphDebugObjectTree::OnTick(double InCurrentTime,bool bForceRefresh)
```

AST · строки 642–689

```
644 Объявляет — bool bRefreshDone = false;
645 Если (bNeedsRefresh && (bForceRefresh || InCurrentTime >= NextRefreshTime))
649   Объявляет — const IPCGGraphExecutionSource* InspectedSource = SelectedStack.GetRootSource();
650   Если (InspectedSource == nullptr || !InspectedSource->GetExecutionState().IsGenerating())
652     Записывает в bNeedsRefresh значение false
653     Вызывает RefreshTree()
655     Объявляет — constexpr double RefreshCooldownTime = 0.25f;
656     Записывает в NextRefreshTime значение InCurrentTime + RefreshCooldownTime
657     Записывает в bRefreshDone значение true
661 Если (!IsSetDebugObjectFromSelectionEnabled.IsSet())
663   Вызывает UpdateIsSetDebugObjectFromSelectionEnabled()
666 Если (bRefreshDone && bShouldSelectStackOnNextRefresh)
668   Если (SelectedStack.GetStackFrames().IsEmpty())
670     Если (IsSetDebugObjectFromSelectionEnabled.IsSet() && IsSetDebugObjectFromSelectionEnabled.GetValue())
672       Вызывает SetDebugObjectFromSelection_OnClicked()
674     Иначе
676       Перебор — for (const FPCGEditorGraphDebugObjectItemPtr& Item : AllGraphItems)
678         Если (Item->GetPCGStack() && IsMainOrEmbeddedGraph(Item->GetPCGStack()->GetGraphForCurrentFrame()))
680           Вызывает ExpandAndSelectDebugObject(Item)
681           Выходит из ближайшего цикла или switch — break;
687   Записывает в bShouldSelectStackOnNextRefresh значение false
```

<a id="sym-585863"></a>

## SPCGEditorGraphDebugObjectTree::RequestRefresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 691 · function

```
void SPCGEditorGraphDebugObjectTree::RequestRefresh(bool bForce)
```

AST · строки 691–700

```
693 Записывает в bNeedsRefresh значение true
695 Если (!IsOpen() && bForce)
698   Вызывает OnTick(NextRefreshTime, /*bForceRefresh=*/true)
```

<a id="sym-585864"></a>

## SPCGEditorGraphDebugObjectTree::SetNodeBeingInspected

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 702 · function

```
void SPCGEditorGraphDebugObjectTree::SetNodeBeingInspected(const UPCGNode * InPCGNode)
```

AST · строки 702–712

```
704 Записывает в PCGNodeBeingInspected значение IsValid(InPCGNode) ? InPCGNode : nullptr
706 Если (PCGNodeBeingInspected && SelectedStack.GetStackFrames().IsEmpty())
708   Записывает в bShouldSelectStackOnNextRefresh значение true
711 Вызывает RequestRefresh(/*bForce=*/true)
```

<a id="sym-585865"></a>

## SPCGEditorGraphDebugObjectTree::FocusOnDebugObject_OnClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 714 · function

```
FReply SPCGEditorGraphDebugObjectTree::FocusOnDebugObject_OnClicked() const
```

AST · строки 714–729

```
716 Если (UPCGComponent* PCGComponent = Cast<UPCGComponent>(PCGEditor.Pin()->GetPCGSourceBeingInspected()))
718   Объявляет — AActor* Actor = PCGComponent->GetOwner();
719   Если (Actor && GEditor && GUnrealEd && GEditor->CanSelectActor(Actor, /*bInSelected=*/true))
721     Вызывает GEditor->SelectNone(/*bNoteSelectionChange=*/false, /*bDeselectBSPSurfs=*/true, /*WarnAboutManyActors=*/false)
722     Вызывает GEditor->SelectActor(Actor, /*bInSelected=*/true, /*bNotify=*/true, /*bSelectEvenIfHidden=*/true)
723     Вызывает GUnrealEd->Exec(Actor->GetWorld(), TEXT("CAMERA ALIGN ACTIVEVIEWPORTONLY"))
724     Вызывает GEditor->SelectComponent(PCGComponent, /*bInSelected=*/true, /*bNotify=*/true, /*bSelectEvenIfHidden=*/true)
728 Возвращает FReply::Handled()
```

<a id="sym-585866"></a>

## SPCGEditorGraphDebugObjectTree::IsFocusOnDebugObjectButtonEnabled

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 731 · function

```
bool SPCGEditorGraphDebugObjectTree::IsFocusOnDebugObjectButtonEnabled() const
```

AST · строки 731–734

```
733 Возвращает PCGEditor.IsValid() && (Cast<UPCGComponent>(PCGEditor.Pin()->GetPCGSourceBeingInspected()) != nullptr)
```

<a id="sym-585867"></a>

## SPCGEditorGraphDebugObjectTree::SetDebugObjectFromSelection_OnClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 736 · function

```
void SPCGEditorGraphDebugObjectTree::SetDebugObjectFromSelection_OnClicked()
```

AST · строки 736–742

```
738 Если (FPCGEditorGraphDebugObjectItemPtr Item = GetFirstDebugObjectFromSelection())
740   Вызывает ExpandAndSelectFirstGraphDebugObject(Item)
```

<a id="sym-585868"></a>

## SPCGEditorGraphDebugObjectTree::SetDebugObjectFromStackFromAnotherEditor

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 744 · function

```
bool SPCGEditorGraphDebugObjectTree::SetDebugObjectFromStackFromAnotherEditor(const FPCGStack & InStack)
```

AST · строки 744–771

```
746 Вызывает RefreshTree()
749 Если (IsMainOrEmbeddedGraph(InStack.GetGraphForCurrentFrame()))
751   Если (FPCGEditorGraphDebugObjectItemPtr Item = GetItemFromStack(InStack))
753     Вызывает ExpandAndSelectDebugObject(Item)
754     Возвращает true
759 Перебор — for (const FPCGEditorGraphDebugObjectItemPtr& Item : AllGraphItems)
761   Объявляет — const FPCGStack* ItemStack = Item->GetPCGStack();
763   Если (ItemStack && ItemStack->BeginsWith(InStack) && IsMainOrEmbeddedGraph(ItemStack->GetGraphForCurrentFrame()))
765     Вызывает ExpandAndSelectDebugObject(Item)
766     Возвращает true
770 Возвращает false
```

<a id="sym-585869"></a>

## SPCGEditorGraphDebugObjectTree::ExpandAndSelectDebugObject

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 773 · function

```
void SPCGEditorGraphDebugObjectTree::ExpandAndSelectDebugObject(const FPCGEditorGraphDebugObjectItemPtr & InItem)
```

AST · строки 773–789

```
775 Если (!InItem)
777   Завершает вызов без значения
780 Объявляет — FPCGEditorGraphDebugObjectItemPtr Parent = InItem->GetParent();
781 Цикл с условием — while (Parent)
783   Вызывает DebugObjectTreeView->SetItemExpansion(Parent, true)
784   Записывает в Parent значение Parent->GetParent()
787 Вызывает DebugObjectTreeView->SetSelection(InItem)
788 Вызывает DebugObjectTreeView->RequestScrollIntoView(InItem)
```

<a id="sym-585870"></a>

## SPCGEditorGraphDebugObjectTree::GetItemFromStack

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 791 · function

```
FPCGEditorGraphDebugObjectItemPtr SPCGEditorGraphDebugObjectTree::GetItemFromStack(const FPCGStack & InStack) const
```

AST · строки 791–802

```
793 Перебор — for (const FPCGEditorGraphDebugObjectItemPtr& Item : AllGraphItems)
795   Если (Item->GetPCGStack() && *(Item->GetPCGStack()) == InStack)
797     Возвращает Item
801 Возвращает nullptr
```

<a id="sym-585871"></a>

## SPCGEditorGraphDebugObjectTree::GetFirstStackFromSelection

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 804 · function

```
bool SPCGEditorGraphDebugObjectTree::GetFirstStackFromSelection(const UPCGNode * InNode,const UPCGGraph * InGraph,FPCGStack & OutStack) const
```

AST · строки 804–866

```
806 Если (SelectedStack.GetStackFrames().IsEmpty())
808   Возвращает false
811 Перебор — for (const FPCGEditorGraphDebugObjectItemPtr& Item : AllGraphItems)
813   Объявляет — const FPCGStack* ItemStack = Item->GetPCGStack();
816   Если (!ItemStack || !ItemStack->BeginsWith(SelectedStack))
818     Переходит к следующей итерации — continue;
822   Объявляет — const TArray<FPCGStackFrame>& ItemStackFrames = ItemStack->GetStackFrames();
824   Объявляет — const UPCGNode* ItemNode = nullptr;
825   Объявляет — int NodeIndex = SelectedStack.GetStackFrames().Num();
826   Цикл с условием — while (NodeIndex < ItemStackFrames.Num())
828     Записывает в ItemNode значение ItemStackFrames[NodeIndex].GetObject_GameThread<UPCGNode>()
829     Если (ItemNode)
831       Выходит из ближайшего цикла или switch — break;
833     Иначе
835       Операция — ++NodeIndex
839   Если (ItemNode != InNode)
841     Переходит к следующей итерации — continue;
846   Объявляет — const UPCGGraph* ItemGraph = nullptr;
848   Если (ItemStackFrames.IsValidIndex(NodeIndex + 1))
850     Записывает в ItemGraph значение ItemStackFrames[NodeIndex + 1].GetObject_GameThread<UPCGGraph>()
853   Если (!ItemGraph && ItemStackFrames.IsValidIndex(NodeIndex + 2))
855     Записывает в ItemGraph значение ItemStackFrames[NodeIndex + 2].GetObject_GameThread<UPCGGraph>()
858   Если (ItemGraph && (!InGraph || ItemGraph == InGraph))
860     Записывает в OutStack значение *Item->GetPCGStack()
861     Возвращает true
865 Возвращает false
```

<a id="sym-585872"></a>

## SPCGEditorGraphDebugObjectTree::IsOpen

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 868 · function

```
bool SPCGEditorGraphDebugObjectTree::IsOpen() const
```

AST · строки 868–871

```
870 Возвращает PCGEditor.IsValid() && PCGEditor.Pin()->IsPanelCurrentlyForeground(PCGEditorTabs::DebugObjectID)
```

<a id="sym-585873"></a>

## SPCGEditorGraphDebugObjectTree::GetFirstDebugObjectFromSelection

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 873 · function

```
FPCGEditorGraphDebugObjectItemPtr SPCGEditorGraphDebugObjectTree::GetFirstDebugObjectFromSelection() const
```

AST · строки 873–938

```
875 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPCGEditorGraphDebugObjectTree::GetFirstDebugObjectFromSelection)
876 Объявляет — const UPCGGraph* MainGraph = GetMainGraph();
877 Если (!MainGraph)
879   Возвращает nullptr
882 Вызывает check(GEditor)
883 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
884 Если (!IsValid(SelectedActors))
886   Возвращает nullptr
889 Объявляет — IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get();
891 Цикл — for (FSelectionIterator It(*SelectedActors); It; ++It)
893   Объявляет — const AActor* SelectedActor = Cast<AActor>(*It);
894   Если (!IsValid(SelectedActor))
896     Переходит к следующей итерации — continue;
899   Объявляет — TArray<const UPCGComponent*> PCGComponents;
900   Вызывает SelectedActor->GetComponents<const UPCGComponent>(PCGComponents, /*bIncludeFromChildActors=*/true)
902   Перебор — for (const UPCGComponent* PCGComponent : PCGComponents)
904     Если (!IsValid(PCGComponent))
906       Переходит к следующей итерации — continue;
910     Объявляет — FPCGStackContext StackContext;
911     Если (PCGComponent->GetStackContext(StackContext))
913       Перебор — for (const FPCGStack& Stack : StackContext.GetStacks())
915         Если (FPCGEditorGraphDebugObjectItemPtr Item = GetItemFromStack(Stack))
917           Возвращает Item
923     Если (PCGEditorModule)
925       Объявляет — TArray<FPCGStackSharedPtr> ExecutedStacks = PCGEditorModule->GetExecutedStacksPtrs(PCGComponent, MainGraph);
926       Перебор — for (const FPCGStackSharedPtr& Stack : ExecutedStacks)
928         Если (FPCGEditorGraphDebugObjectItemPtr Item = GetItemFromStack(*Stack))
930           Возвращает Item
937 Возвращает nullptr
```

<a id="sym-585874"></a>

## SPCGEditorGraphDebugObjectTree::UpdateIsSetDebugObjectFromSelectionEnabled

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 940 · function

```
void SPCGEditorGraphDebugObjectTree::UpdateIsSetDebugObjectFromSelectionEnabled()
```

AST · строки 940–943

```
942 Записывает в IsSetDebugObjectFromSelectionEnabled значение (GetFirstDebugObjectFromSelection() != nullptr)
```

<a id="sym-585875"></a>

## SPCGEditorGraphDebugObjectTree::AddStacksToTree

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 945 · function

```
void SPCGEditorGraphDebugObjectTree::AddStacksToTree(const TArray<FPCGStackSharedPtr> & Stacks,FHierarchyContext & InOutContext)
```

AST · строки 945–958

```
947 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPCGEditorGraphDebugObjectTree::AddStacksToTree)
948 Объявляет — const UPCGGraph* MainGraph = GetMainGraph();
949 Если (!MainGraph)
951   Завершает вызов без значения
954 Перебор — for (const FPCGStackSharedPtr& Stack : Stacks)
956   Вызывает AddStackToTree(*Stack, MainGraph, InOutContext)
```

<a id="sym-585876"></a>

## SPCGEditorGraphDebugObjectTree::AddStacksToTree

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 960 · function

```
void SPCGEditorGraphDebugObjectTree::AddStacksToTree(const TArray<FPCGStack> & Stacks,FHierarchyContext & InOutContext)
```

AST · строки 960–973

```
962 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPCGEditorGraphDebugObjectTree::AddStacksToTree)
963 Объявляет — const UPCGGraph* MainGraph = GetMainGraph();
964 Если (!MainGraph)
966   Завершает вызов без значения
969 Перебор — for (const FPCGStack& Stack : Stacks)
971   Вызывает AddStackToTree(Stack, MainGraph, InOutContext)
```

<a id="sym-585877"></a>

## SPCGEditorGraphDebugObjectTree::AddStackToTree

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 975 · function

```
void SPCGEditorGraphDebugObjectTree::AddStackToTree(const FPCGStack & Stack,const UPCGGraph * GraphBeingEdited,FHierarchyContext & InOutContext)
```

AST · строки 975–1304

```
977 Вызывает check(GraphBeingEdited)
981 Если (!Stack.HasObject(GraphBeingEdited) || (!bShowDownstream && Stack.GetGraphForCurrentFrame() != GraphBeingEdited) || (bShowOnlyErrorsAndWarnings && !PCGEditorGraphDebugObjectTree::StackContainsErrorOrWarning(&Stack)))
985   Завершает вызов без значения
988 Объявляет — IPCGGraphExecutionSource* PCGSource = const_cast<IPCGGraphExecutionSource*>(Stack.GetRootSource());
990 Если (!PCGSource)
992   Завершает вызов без значения
996 Если (PCGHelpers::IsRuntimeOrPIE())
998   Если (UWorld* World = PCGSource->GetExecutionState().GetWorld())
1000     Если (!World->IsGameWorld())
1002       Завершает вызов без значения
1007 Объявляет — int32 TopGraphIndex = INDEX_NONE;
1008 Объявляет — UPCGGraph* TopGraph = const_cast<UPCGGraph*>(Stack.GetRootGraph(&TopGraphIndex));
1009 Если (!TopGraph)
1011   Завершает вызов без значения
1015 Объявляет — bool bDisplayGrayedOut = false;
1016 Если (PCGNodeBeingInspected.IsValid())
1018   Объявляет — const UPCGSettings* Settings = PCGNodeBeingInspected->GetSettings();
1019   Объявляет — const bool bGPUNode = Settings && Settings->bEnabled && Settings->ShouldExecuteOnGPU();
1023   Записывает в bDisplayGrayedOut значение !bGPUNode && !PCGSource->GetExecutionState().GetInspection().HasNodeProducedData(PCGNodeBeingInspected.Get(), Stack)
1026 Объявляет — UPCGComponent* PCGComponent = Cast<UPCGComponent>(PCGSource);
1029 Если (PCGComponent && PCGComponent->UseActorComponentlessGeneration() && PCGComponent->GetExecutionState().IsManagedByRuntimeGenSystem())
1031   Завершает вызов без значения
1035 Объявляет — FPCGEditorGraphDebugObjectItemPtr OwnerItem;
1036 Объявляет — uint32 SourceGridSize = PCGHiGenGrid::UnboundedGridSize();
1037 Объявляет — FIntVector SourceGridCoords = FIntVector::ZeroValue;
1039 Если (InOutContext.bHierarchical)
1042   Объявляет — IPCGGraphExecutionSource* OriginalSource = PCGSource->GetExecutionState().GetOriginalSource();
1043   Объявляет — AActor* OriginalActor = OriginalSource ? OriginalSource->GetExecutionState().GetTypedTarget<AActor>() : nullptr;
1044   Записывает в SourceGridSize значение PCGSource->GetExecutionState().IsLocalSource() ? PCGSource->GetExecutionState().GetGenerationGridSize() : PCGHiGenGrid::UnboundedGridSize()
1045   Записывает в SourceGridCoords значение PCGSource->GetExecutionState().GetGenerationGridCoords()
1047   Если (OriginalActor)
1049     Объявляет — TObjectKey<UObject> OriginalOwnerKey(OriginalActor);
1051     Если (FPCGEditorGraphDebugObjectItemPtr* FoundActorItem = InOutContext.OwnerItems.Find(OriginalOwnerKey))
1053       Записывает в OwnerItem значение *FoundActorItem
1054       Вызывает OwnerItem->UpdateGrayedOut(bDisplayGrayedOut)
1056     Иначе
1058       Записывает в OwnerItem значение InOutContext.OwnerItems.Emplace(OriginalOwnerKey, MakeShared<FPCGEditorGraphDebugObjectItem_Actor>(OriginalActor, bDisplayGrayedOut))
1059       Вызывает AllGraphItems.Add(OwnerItem)
1063     Если (PCGSource->GetExecutionState().IsLocalSource())
1065       Если (const TArray<uint32>* OwnerGridSizes = InOutContext.OwnerGridSizes.Find(OriginalOwnerKey))
1067         Перебор — for (const uint32 CandidateGridSize : *OwnerGridSizes)
1069           Если (CandidateGridSize <= SourceGridSize)
1071             Переходит к следующей итерации — continue;
1074           Объявляет — const FVector SourcePosition = FVector(SourceGridCoords) * SourceGridSize;
1075           Объявляет — const FIntVector ParentCoords = (CandidateGridSize != PCGHiGenGrid::UnboundedGridSize()) ? UPCGActorHelpers::GetCellCoord(SourcePosition, CandidateGridSize, PCGSource->GetExecutionState().Use2DGrid()) : FIntVector::ZeroValue;
1079           Объявляет — FSourceItemKey ParentKey{ TObjectKey<UObject>(OriginalActor), CandidateGridSize, ParentCoords };
1080           Если (FPCGEditorGraphDebugObjectItemPtr* ParentSourceItem = InOutContext.SourceItems.Find(ParentKey))
1082             Записывает в OwnerItem значение *ParentSourceItem
1083             Выходит из ближайшего цикла или switch — break;
1090 Иначе
1093   Если (AActor* Actor = PCGSource ? PCGSource->GetExecutionState().GetTypedTarget<AActor>() : nullptr)
1095     Объявляет — TObjectKey<UObject> ActorKey(Actor);
1096     Если (FPCGEditorGraphDebugObjectItemPtr* FoundActorItem = InOutContext.OwnerItems.Find(ActorKey))
1098       Записывает в OwnerItem значение *FoundActorItem
1099       Вызывает OwnerItem->UpdateGrayedOut(bDisplayGrayedOut)
1101     Иначе
1103       Записывает в OwnerItem значение InOutContext.OwnerItems.Emplace(ActorKey, MakeShared<FPCGEditorGraphDebugObjectItem_Actor>(Actor, bDisplayGrayedOut))
1104       Вызывает AllGraphItems.Add(OwnerItem)
1107   Иначе
1107     Если (PCGComponent)
1109       Завершает вызов без значения
1113 Объявляет — const TArray<FPCGStackFrame>& StackFrames = Stack.GetStackFrames();
1116 Объявляет — auto AddToGraphItemsAndAttachItemToParent = [&InOutContext, this](FPCGStack& GraphStack, FPCGEditorGraphDebugObjectItemPtr GraphItem) { //TRACE_CPUPROFILER_EVENT_SCOPE(SPCGEditorGraphDebugObjectTree::AddStacksToTree::PerStackLoop::PerFrame::AddToGraphItemsAndAttachItemToParent); AllGraphItems.Add(GraphItem); TArray<FPCGStackFrame>& LoopGraphStackFrames = GraphStack.GetStackFramesMutable(); while (LoopGraphStackFrames.Num() > 0) { LoopGraphStackFrames.SetNum(LoopGraphStackFrames.Num() - 1, EAllowShrinking::No); if (FPCGEditorGraphDebugObjectItemPtr* ParentItem = InOutContext.StackToItem.Find(GraphStack)) { (*ParentItem)->AddChild(GraphItem.ToSharedRef()); break; } } };
1135 Объявляет — auto AddSubgraphOrLoopItemToStack = [&Stack, &InOutContext, &AddToGraphItemsAndAttachItemToParent](const UPCGGraph* InGraph, const UPCGNode* InSubgraphNode, int FrameCutoff, bool bInIsDebuggable, bool bInDisplayGrayedOut, EPCGEditorSubgraphNodeType InSubgraphType) { //TRACE_CPUPROFILER_EVENT_SCOPE(SPCGEditorGraphDebugObjectTree::AddStacksToTree::PerStackLoop::PerFrame::AddSubgraphOrLoopItemToStack); FPCGStack GraphStack = Stack; GraphStack.GetStackFramesMutable().SetNum(FrameCutoff, EAllowShrinking::No); if (FPCGEditorGraphDebugObjectItemPtr* ExistingGraphItem = InOutContext.StackToItem.Find(GraphStack)) { (*ExistingGraphItem)->UpdateGrayedOut(bInDisplayGrayedOut); } else { FPCGEditorGraphDebugObjectItemPtr GraphItem = InOutContext.StackToItem.Emplace( GraphStack, MakeShared<FPCGEditorGraphDebugObjectItem_PCGSubgraph>(InSubgraphNode, InGraph, GraphStack, bInIsDebuggable, bInDisplayGrayedOut, InSubgraphType)); AddToGraphItemsAndAttachItemToParent(GraphStack, GraphItem); } };
1162 Объявляет — int FrameIndex = StackFrames.Num() - 1;
1167 Объявляет — FPCGStack UnrollStack = Stack;
1168 Объявляет — TArray<FPCGStackFrame>& UnrollFrames = UnrollStack.GetStackFramesMutable();
1170 Цикл с условием — while (FrameIndex > 1)
1172   Если (InOutContext.StackToItem.Contains(UnrollStack))
1174     Выходит из ближайшего цикла или switch — break;
1176   Иначе
1178     Операция — --FrameIndex
1179     Вызывает UnrollFrames.Pop(EAllowShrinking::No)
1184 Если (PCGNodeBeingInspected.IsValid() && !bDisplayGrayedOut)
1186   Цикл с условием — while (!UnrollFrames.IsEmpty())
1188     Если (FPCGEditorGraphDebugObjectItemPtr* ExistingItem = InOutContext.StackToItem.Find(UnrollStack))
1192       Если (!(*ExistingItem)->UpdateGrayedOut(bDisplayGrayedOut))
1194         Выходит из ближайшего цикла или switch — break;
1197     Вызывает UnrollFrames.Pop(EAllowShrinking::No)
1202 Цикл — for(; FrameIndex < StackFrames.Num(); ++FrameIndex)
1205   Объявляет — const FPCGStackFrame& StackFrame = StackFrames[FrameIndex];
1206   Объявляет — const FPCGStackFrame& PreviousStackFrame = StackFrames[FrameIndex - 1];
1207   Объявляет — FPCGEditorGraphDebugObjectItemPtr CurrentItem;
1210   Если (const UPCGGraph* StackGraph = StackFrame.GetObject_GameThread<UPCGGraph>())
1212     Объявляет — const bool bIsDebuggable = IsMainOrEmbeddedGraph(StackGraph);
1215     Если (FrameIndex == TopGraphIndex && StackGraph == TopGraph)
1217       Объявляет — FPCGStack GraphStack = Stack;
1218       Вызывает GraphStack.GetStackFramesMutable().SetNum(FrameIndex + 1)
1220       Если (FPCGEditorGraphDebugObjectItemPtr* ExistingTopGraphItem = InOutContext.StackToItem.Find(GraphStack))
1222         Вызывает (*ExistingTopGraphItem)->UpdateGrayedOut(bDisplayGrayedOut)
1224       Иначе
1226         Объявляет — TSharedPtr<FPCGEditorGraphDebugObjectItem_PCGSource> Item = MakeShared<FPCGEditorGraphDebugObjectItem_PCGSource>(PCGSource, StackGraph, GraphStack, bIsDebuggable, bDisplayGrayedOut, InOutContext.bHierarchical);
1227         Если (UObject* DefaultExecutionSource = PCGEditor.Pin()->GetDefaultExecutionSource(); PCGSource == Cast<IPCGGraphExecutionSource>(DefaultExecutionSource))
1229           Вызывает Item->SetLabel(TEXT("Standalone Graph"))
1232         Объявляет — FPCGEditorGraphDebugObjectItemPtr TopGraphItem = InOutContext.StackToItem.Emplace( GraphStack, MoveTemp(Item));
1236         Вызывает AllGraphItems.Add(TopGraphItem)
1238         Если (OwnerItem)
1240           Вызывает OwnerItem->AddChild(TopGraphItem.ToSharedRef())
1242         Иначе
1245           Вызывает InOutContext.OwnerItems.Emplace(TObjectKey<UObject>(Cast<UObject>(PCGSource)), TopGraphItem)
1246           Записывает в OwnerItem значение TopGraphItem
1250         Если (InOutContext.bHierarchical)
1252           Если (UObject* OriginalOwner = PCGSource->GetExecutionState().GetOriginalSource() ? PCGSource->GetExecutionState().GetOriginalSource()->GetExecutionState().GetTarget() : nullptr)
1254             Объявляет — FSourceItemKey SourceKey{ TObjectKey<UObject>(OriginalOwner), SourceGridSize, SourceGridCoords };
1255             Вызывает InOutContext.SourceItems.Add(SourceKey, TopGraphItem)
1261     Иначе
1261       Если (const UPCGNode* SubgraphNode = PreviousStackFrame.GetObject_GameThread<UPCGNode>())
1263         Вызывает AddSubgraphOrLoopItemToStack(StackGraph, SubgraphNode, FrameIndex + 1, bIsDebuggable, bDisplayGrayedOut, EPCGEditorSubgraphNodeType::StaticSubgraph)
1266       Иначе
1266         Если (FrameIndex >= 2 && (PreviousStackFrame.LoopIndex != INDEX_NONE))
1268           Объявляет — const UPCGNode* LoopSubgraphNode = StackFrames[FrameIndex - 2].GetObject_GameThread<UPCGNode>();
1269           Если (ensure(LoopSubgraphNode))
1272             Вызывает AddSubgraphOrLoopItemToStack(StackGraph, LoopSubgraphNode, FrameIndex - 1, /*bIsDebuggable=*/false, /*bIsGrayedOut=*/bDisplayGrayedOut, EPCGEditorSubgraphNodeType::LoopSubgraph)
1275             Объявляет — FPCGStack LoopIterationStack = Stack;
1276             Вызывает LoopIterationStack.GetStackFramesMutable().SetNum(FrameIndex + 1)
1278             Если (FPCGEditorGraphDebugObjectItemPtr* ExistingLoopIterationItem = InOutContext.StackToItem.Find(LoopIterationStack))
1280               Вызывает (*ExistingLoopIterationItem)->UpdateGrayedOut(bDisplayGrayedOut)
1282             Иначе
1284               Объявляет — FPCGEditorGraphDebugObjectItemPtr LoopIterationItem = InOutContext.StackToItem.Emplace( LoopIterationStack, MakeShared<FPCGEditorGraphDebugObjectItem_PCGLoopIndex>(PreviousStackFrame.LoopIndex, StackGraph, LoopIterationStack, bIsDebuggable, bDisplayGrayedOut));
1288               Вызывает AddToGraphItemsAndAttachItemToParent(LoopIterationStack, LoopIterationItem)
1293         Иначе
1293           Если (FrameIndex >= 2 && !PreviousStackFrame.IsValid())
1295             Объявляет — const UPCGNode* DynamicSubgraphNode = StackFrames[FrameIndex - 2].GetObject_GameThread<UPCGNode>();
1296             Если (DynamicSubgraphNode)
1298               Вызывает AddSubgraphOrLoopItemToStack(StackGraph, DynamicSubgraphNode, FrameIndex + 1, bIsDebuggable, bDisplayGrayedOut, EPCGEditorSubgraphNodeType::DynamicSubgraph)
```

<a id="sym-585878"></a>

## SPCGEditorGraphDebugObjectTree::AddStackToTree::__anonbef254840902

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1117 · function

```
SPCGEditorGraphDebugObjectTree::AddStackToTree::__anonbef254840902(FPCGStack& GraphStack, FPCGEditorGraphDebugObjectItemPtr GraphItem)
```

Лямбда AST · строки 1117–1132

```
1116 Захват лямбды — [&InOutContext, this]
1119 Вызывает AllGraphItems.Add(GraphItem)
1121 Объявляет — TArray<FPCGStackFrame>& LoopGraphStackFrames = GraphStack.GetStackFramesMutable();
1122 Цикл с условием — while (LoopGraphStackFrames.Num() > 0)
1124   Вызывает LoopGraphStackFrames.SetNum(LoopGraphStackFrames.Num() - 1, EAllowShrinking::No)
1126   Если (FPCGEditorGraphDebugObjectItemPtr* ParentItem = InOutContext.StackToItem.Find(GraphStack))
1128     Вызывает (*ParentItem)->AddChild(GraphItem.ToSharedRef())
1129     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-585879"></a>

## SPCGEditorGraphDebugObjectTree::AddStackToTree::__anonbef254840a02

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1136 · function

```
SPCGEditorGraphDebugObjectTree::AddStackToTree::__anonbef254840a02(const UPCGGraph* InGraph, const UPCGNode* InSubgraphNode, int FrameCutoff, bool bInIsDebuggable, bool bInDisplayGrayedOut, EPCGEditorSubgraphNodeType InSubgraphType)
```

Лямбда AST · строки 1136–1153

```
1135 Захват лямбды — [&Stack, &InOutContext, &AddToGraphItemsAndAttachItemToParent]
1138 Объявляет — FPCGStack GraphStack = Stack;
1139 Вызывает GraphStack.GetStackFramesMutable().SetNum(FrameCutoff, EAllowShrinking::No)
1141 Если (FPCGEditorGraphDebugObjectItemPtr* ExistingGraphItem = InOutContext.StackToItem.Find(GraphStack))
1143   Вызывает (*ExistingGraphItem)->UpdateGrayedOut(bInDisplayGrayedOut)
1145 Иначе
1147   Объявляет — FPCGEditorGraphDebugObjectItemPtr GraphItem = InOutContext.StackToItem.Emplace( GraphStack, MakeShared<FPCGEditorGraphDebugObjectItem_PCGSubgraph>(InSubgraphNode, InGraph, GraphStack, bInIsDebuggable, bInDisplayGrayedOut, InSubgraphType));
1151   Вызывает AddToGraphItemsAndAttachItemToParent(GraphStack, GraphItem)
```

<a id="sym-585880"></a>

## SPCGEditorGraphDebugObjectTree::RefreshTree

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1306 · function

```
void SPCGEditorGraphDebugObjectTree::RefreshTree()
```

AST · строки 1306–1464

```
1308 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPCGEditorGraphDebugObjectTree::RefreshTree)
1309 Вызывает RootItems.Empty()
1310 Вызывает AllGraphItems.Empty()
1311 Вызывает DebugObjectTreeView->RequestTreeRefresh()
1313 Объявляет — UPCGGraph* MainGraph = GetMainGraph();
1314 Если (!MainGraph)
1316   Завершает вызов без значения
1319 Объявляет — IPCGBaseSubsystem* Subsystem = PCGEditor.Pin()->GetSubsystem();
1320 Если (!Subsystem)
1322   Завершает вызов без значения
1325 Объявляет — FPCGGraphExecutionRegistry& GraphExecutionRegistry = FPCGModule::GetGraphExecutionRegistry();
1326 Объявляет — TArray<FPCGGraphExecutionSourceDescriptor> ExecutionSourceDescriptors = GraphExecutionRegistry.GatherExecutionSources();
1328 Если (!ExecutionSourceDescriptors.IsEmpty())
1331   Вызывает ExecutionSourceDescriptors.RemoveAll([](const FPCGGraphExecutionSourceDescriptor& Desc) { if (!Desc.ExecutionSource || !Desc.bShowInDebugger) { return true; } const UWorld* ExecutionStateWorld = Desc.ExecutionSource->GetExecutionState().GetWorld(); return ExecutionStateWorld && (ExecutionStateWorld->WorldType == EWorldType::Inactive || ExecutionStateWorld->WorldType == EWorldType::EditorPreview); })
1342   Объявляет — FHierarchyContext HierarchyContext;
1343   Записывает в HierarchyContext.bHierarchical значение bUseHierarchicalView
1345   Операция — using FGraphContextMapKey = TTuple<UPCGGraph*, uint32 /*GenerationGridSize*/, bool /*IsPartitioned*/>;
1346   Операция — using FGraphContextMapValue = TTuple<FPCGStackContext, bool /*bContainsGraph*/>;
1347   Объявляет — TMap<FGraphContextMapKey, FGraphContextMapValue> GraphToContexts;
1352   Если (bUseHierarchicalView)
1354     Объявляет — auto GetSourceGridSize = [](IPCGGraphExecutionSource* InSource) -> uint32 { return InSource->GetExecutionState().IsLocalSource() ? InSource->GetExecutionState().GetGenerationGridSize() : PCGHiGenGrid::UnboundedGridSize(); };
1359     Перебор — for (const FPCGGraphExecutionSourceDescriptor& Desc : ExecutionSourceDescriptors)
1362       Объявляет — IPCGGraphExecutionSource* PCGSource = Desc.ExecutionSource;
1363       Вызывает check(PCGSource)
1364       Объявляет — IPCGGraphExecutionSource* OriginalSource = PCGSource->GetExecutionState().GetOriginalSource();
1365       Объявляет — UObject* OriginalOwner = OriginalSource ? OriginalSource->GetExecutionState().GetTarget() : nullptr;
1367       Если (OriginalOwner)
1369         Объявляет — TArray<uint32>& GridSizes = HierarchyContext.OwnerGridSizes.FindOrAdd(TObjectKey<UObject>(OriginalOwner));
1370         Вызывает GridSizes.AddUnique(GetSourceGridSize(PCGSource))
1375     Перебор — for (auto& [OwnerKey, GridSizes] : HierarchyContext.OwnerGridSizes)
1377       Вызывает GridSizes.Sort()
1381     Вызывает ExecutionSourceDescriptors.Sort([&GetSourceGridSize](const FPCGGraphExecutionSourceDescriptor& A, const FPCGGraphExecutionSourceDescriptor& B) { const uint32 GridA = A.ExecutionSource ? GetSourceGridSize(A.ExecutionSource) : 0; const uint32 GridB = B.ExecutionSource ? GetSourceGridSize(B.ExecutionSource) : 0; return GridA > GridB; })
1389   Перебор — for (const FPCGGraphExecutionSourceDescriptor& ExecutionSourceDescriptor : ExecutionSourceDescriptors)
1391     Объявляет — IPCGGraphExecutionSource* PCGSource = ExecutionSourceDescriptor.ExecutionSource;
1393     Объявляет — const bool bIsPartitioned = PCGSource->GetExecutionState().IsPartitioned();
1394     Объявляет — const uint32 GridSize = PCGSource->GetExecutionState().IsLocalSource() ? PCGSource->GetExecutionState().GetGenerationGridSize() : PCGHiGenGrid::UnboundedGridSize();
1400     Объявляет — UPCGGraph* ComponentGraph = PCGSource->GetExecutionState().GetGraph();
1401     Объявляет — FGraphContextMapKey MapKey(ComponentGraph, GridSize, bIsPartitioned);
1402     Объявляет — FGraphContextMapValue* MapValue = GraphToContexts.Find(MapKey);
1404     Если (!MapValue)
1406       Объявляет — FPCGStackContext GraphStackContext;
1407       Объявляет — bool bSomeStacksContainCurrentGraph = false;
1408       Если (Subsystem->GetStackContext(MapKey.Get<0>(), MapKey.Get<1>(), MapKey.Get<2>(), GraphStackContext))
1410         Записывает в bSomeStacksContainCurrentGraph значение Algo::AnyOf(GraphStackContext.GetStacks(), [MainGraph](const FPCGStack& Stack) { return Stack.HasObject(MainGraph); })
1413       Записывает в MapValue значение &(GraphToContexts.Add(MapKey, FGraphContextMapValue(std::move(GraphStackContext), bSomeStacksContainCurrentGraph)))
1416     Вызывает check(MapValue)
1417     Если (MapValue->Get<1>())
1419       Объявляет — FPCGStack SourceStack;
1420       Вызывает SourceStack.PushFrame(Cast<UObject>(PCGSource))
1421       Объявляет — FPCGStackContext SourceContext(MapValue->Get<0>(), SourceStack);
1426       Объявляет — const bool bFilterStaticStacks = bUseHierarchicalView && (bIsPartitioned || PCGSource->GetExecutionState().IsLocalSource());
1427       Если (bFilterStaticStacks)
1429         Перебор — for (const FPCGStack& Stack : SourceContext.GetStacks())
1431           Объявляет — int32 RootGraphIndex = INDEX_NONE;
1432           Вызывает Stack.GetRootGraph(&RootGraphIndex)
1433           Если (RootGraphIndex != INDEX_NONE && Stack.GetStackFrames().Num() == RootGraphIndex + 1)
1435             Вызывает AddStackToTree(Stack, MainGraph, HierarchyContext)
1439       Иначе
1441         Вызывает AddStacksToTree(SourceContext.GetStacks(), HierarchyContext)
1449   Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
1451     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPCGEditorGraphDebugObjectTree::RefreshTree::DynamicStacks)
1452     Объявляет — TArray<FPCGStackSharedPtr> GraphStacks = PCGEditorModule->GetExecutedStacksPtrs(nullptr, MainGraph, /*bOnlyWithSubgraphAsCurrentFrame=*/!bShowDownstream);
1453     Вызывает AddStacksToTree(GraphStacks, HierarchyContext)
1456   Перебор — for (auto& [OwnerKey, OwnerItem] : HierarchyContext.OwnerItems)
1458     Вызывает RootItems.Add(MoveTemp(OwnerItem))
1462 Вызывает SortTreeItems()
1463 Вызывает RestoreTreeState()
```

<a id="sym-585881"></a>

## SPCGEditorGraphDebugObjectTree::RefreshTree::__anonbef254840b02

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1332 · function

```
SPCGEditorGraphDebugObjectTree::RefreshTree::__anonbef254840b02(const FPCGGraphExecutionSourceDescriptor& Desc)
```

Лямбда AST · строки 1332–1340

```
1331 Захват лямбды — []
1333 Если (!Desc.ExecutionSource || !Desc.bShowInDebugger)
1335   Возвращает true
1338 Объявляет — const UWorld* ExecutionStateWorld = Desc.ExecutionSource->GetExecutionState().GetWorld();
1339 Возвращает ExecutionStateWorld && (ExecutionStateWorld->WorldType == EWorldType::Inactive || ExecutionStateWorld->WorldType == EWorldType::EditorPreview)
```

<a id="sym-585882"></a>

## SPCGEditorGraphDebugObjectTree::RefreshTree::__anonbef254840c02

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1355 · function

```
uint32 SPCGEditorGraphDebugObjectTree::RefreshTree::__anonbef254840c02(IPCGGraphExecutionSource* InSource)
```

Лямбда AST · строки 1355–1357

```
1354 Захват лямбды — []
1356 Возвращает InSource->GetExecutionState().IsLocalSource() ? InSource->GetExecutionState().GetGenerationGridSize() : PCGHiGenGrid::UnboundedGridSize()
```

<a id="sym-585883"></a>

## SPCGEditorGraphDebugObjectTree::RefreshTree::__anonbef254840d02

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1382 · function

```
SPCGEditorGraphDebugObjectTree::RefreshTree::__anonbef254840d02(const FPCGGraphExecutionSourceDescriptor& A, const FPCGGraphExecutionSourceDescriptor& B)
```

Лямбда AST · строки 1382–1386

```
1381 Захват лямбды — [&GetSourceGridSize]
1383 Объявляет — const uint32 GridA = A.ExecutionSource ? GetSourceGridSize(A.ExecutionSource) : 0;
1384 Объявляет — const uint32 GridB = B.ExecutionSource ? GetSourceGridSize(B.ExecutionSource) : 0;
1385 Возвращает GridA > GridB
```

<a id="sym-585884"></a>

## SPCGEditorGraphDebugObjectTree::RefreshTree::__anonbef254840e02

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1410 · function

```
SPCGEditorGraphDebugObjectTree::RefreshTree::__anonbef254840e02(const FPCGStack& Stack)
```

Лямбда AST · строки 1410–1410

```
1410 Захват лямбды — [MainGraph]
1410 Возвращает Stack.HasObject(MainGraph)
```

<a id="sym-585885"></a>

## SPCGEditorGraphDebugObjectTree::SortTreeItems

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1466 · function

```
void SPCGEditorGraphDebugObjectTree::SortTreeItems(bool bIsAscending,bool bIsRecursive)
```

AST · строки 1466–1481

```
1468 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPCGEditorGraphDebugObjectTree::SortTreeItems)
1469 Вызывает RootItems.Sort([bIsAscending](const FPCGEditorGraphDebugObjectItemPtr& InLHS, const FPCGEditorGraphDebugObjectItemPtr& InRHS) { return (InLHS->GetLabel(/*bForSorting=*/true) < InRHS->GetLabel(/*bForSorting=*/true)) == bIsAscending; })
1474 Если (bIsRecursive)
1476   Перебор — for (const FPCGEditorGraphDebugObjectItemPtr& Item : RootItems)
1478     Вызывает Item->SortChildren(bIsAscending, bIsRecursive)
```

<a id="sym-585886"></a>

## SPCGEditorGraphDebugObjectTree::SortTreeItems::__anonbef254840f02

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1470 · function

```
SPCGEditorGraphDebugObjectTree::SortTreeItems::__anonbef254840f02(const FPCGEditorGraphDebugObjectItemPtr& InLHS, const FPCGEditorGraphDebugObjectItemPtr& InRHS)
```

Лямбда AST · строки 1470–1472

```
1469 Захват лямбды — [bIsAscending]
1471 Возвращает (InLHS->GetLabel(/*bForSorting=*/true) < InRHS->GetLabel(/*bForSorting=*/true)) == bIsAscending
```

<a id="sym-585887"></a>

## SPCGEditorGraphDebugObjectTree::RestoreTreeState

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1483 · function

```
void SPCGEditorGraphDebugObjectTree::RestoreTreeState()
```

AST · строки 1483–1593

```
1485 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SPCGEditorGraphDebugObjectTree::RestoreTreeState)
1487 Объявляет — TSet<FPCGStack> ExpandedStacksBefore = std::move(ExpandedStacks);
1488 Вызывает ExpandedStacks.Empty(ExpandedStacksBefore.Num())
1489 Перебор — for (const FPCGStack& ExpandedStack : ExpandedStacksBefore)
1491   Если (FPCGEditorGraphDebugObjectItemPtr Item = GetItemFromStack(ExpandedStack))
1493     Вызывает DebugObjectTreeView->SetItemExpansion(Item, true)
1497 Объявляет — bool bFoundMatchingStack = false;
1500 Если (FPCGEditorGraphDebugObjectItemPtr ExactMatchItem = GetItemFromStack(SelectedStack))
1502   Если (!DebugObjectTreeView->IsItemSelected(ExactMatchItem))
1504     Вызывает DebugObjectTreeView->SetItemSelection(ExactMatchItem, true)
1507   Записывает в bFoundMatchingStack значение true
1511 Если (!bFoundMatchingStack)
1513   Перебор — for (FPCGEditorGraphDebugObjectItemPtr& Item : AllGraphItems)
1515     Объявляет — const FPCGStack* ItemStack = Item->GetPCGStack();
1517     Объявляет — bool bFuzzyMatch = false;
1519     Если (ItemStack && SelectedGraph.Get() == ItemStack->GetRootGraph())
1521       Объявляет — const IPCGGraphExecutionSource* RootSource = ItemStack->GetRootSource();
1522       Объявляет — const UPCGComponent* RootComponent = Cast<UPCGComponent>(RootSource);
1523       Объявляет — const AActor* RootOwner = RootComponent ? RootComponent->GetOwner() : nullptr;
1524       Объявляет — const APCGPartitionActor* RootPartitionActor = Cast<APCGPartitionActor>(RootOwner);
1526       Если (RootComponent && RootPartitionActor)
1528         Объявляет — const UPCGComponent* SelectedOriginalComponent = Cast<UPCGComponent>(SelectedOriginalSource.Get());
1531         Записывает в bFuzzyMatch значение SelectedGridSize == RootComponent->GetGenerationGridSize() && SelectedGridCoord == RootPartitionActor->GetGridCoord() && SelectedOriginalComponent == RootPartitionActor->GetOriginalComponent(RootComponent) && (IsValid(SelectedOriginalComponent) && SelectedOriginalComponent->IsManagedByRuntimeGenSystem() == RootComponent->IsManagedByRuntimeGenSystem())
1536       Иначе
1540         Если (SelectedOwner.Get() == RootOwner && Item->GetParent() && Item->GetParent()->GetChildren().Num() == 1)
1542           Объявляет — int32 ItemRootGraphIndex = INDEX_NONE;
1543           Объявляет — int32 SelectedRootGraphIndex = INDEX_NONE;
1545           Вызывает ItemStack->GetRootGraph(&ItemRootGraphIndex)
1546           Вызывает SelectedStack.GetRootGraph(&SelectedRootGraphIndex)
1548           Объявляет — const TArray<FPCGStackFrame>& ItemStackFrames = ItemStack->GetStackFrames();
1549           Объявляет — const TArray<FPCGStackFrame>& SelectedStackFrames = SelectedStack.GetStackFrames();
1552           Если (ItemRootGraphIndex != INDEX_NONE && ItemRootGraphIndex == SelectedRootGraphIndex && ItemStackFrames.Num() == SelectedStackFrames.Num())
1554             Объявляет — bool bAllStackFramesMatch = true;
1556             Цикл — for (int I = ItemRootGraphIndex; I < ItemStackFrames.Num(); ++I)
1558               Если (!ItemStackFrames[I].IsValid() || ItemStackFrames[I] != SelectedStackFrames[I])
1560                 Записывает в bAllStackFramesMatch значение false
1561                 Выходит из ближайшего цикла или switch — break;
1565             Если (bAllStackFramesMatch)
1567               Записывает в bFuzzyMatch значение true
1574     Если (bFuzzyMatch)
1577       Объявляет — FPCGEditorGraphDebugObjectItemPtr Parent = Item->GetParent();
1578       Цикл с условием — while (Parent)
1580         Вызывает DebugObjectTreeView->SetItemExpansion(Parent, true)
1581         Записывает в Parent значение Parent->GetParent()
1584       Если (!DebugObjectTreeView->IsItemSelected(Item))
1586         Вызывает DebugObjectTreeView->SetItemSelection(Item, true)
1589       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-585888"></a>

## SPCGEditorGraphDebugObjectTree::OnEditorSelectionChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1595 · function

```
void SPCGEditorGraphDebugObjectTree::OnEditorSelectionChanged(UObject * InObject)
```

Передаёт управление IsSetDebugObjectFromSelectionEnabled.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1595–1598

```
1597 Вызывает IsSetDebugObjectFromSelectionEnabled.Reset()
```

<a id="sym-585889"></a>

## SPCGEditorGraphDebugObjectTree::GetFocusedGraph

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1600 · function

```
UPCGGraph * SPCGEditorGraphDebugObjectTree::GetFocusedGraph() const
```

AST · строки 1600–1604

```
1602 Объявляет — const TSharedPtr<FPCGEditor> PCGEditorPtr = PCGEditor.Pin();
1603 Возвращает PCGEditorPtr.IsValid() ? PCGEditorPtr->GetFocusedGraph() : nullptr
```

<a id="sym-585890"></a>

## SPCGEditorGraphDebugObjectTree::GetMainGraph

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1606 · function

```
UPCGGraph * SPCGEditorGraphDebugObjectTree::GetMainGraph() const
```

AST · строки 1606–1610

```
1608 Объявляет — const TSharedPtr<FPCGEditor> PCGEditorPtr = PCGEditor.Pin();
1609 Возвращает PCGEditorPtr.IsValid() ? PCGEditorPtr->GetMainGraph() : nullptr
```

<a id="sym-585891"></a>

## SPCGEditorGraphDebugObjectTree::MakeTreeRowWidget

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1612 · function

```
TSharedRef<ITableRow> SPCGEditorGraphDebugObjectTree::MakeTreeRowWidget(FPCGEditorGraphDebugObjectItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 1612–1623

```
1614 Возвращает SNew( STableRow<TSharedPtr<SPCGEditorGraphDebugObjectItemRow>>, InOwnerTable) [ SNew(SPCGEditorGraphDebugObjectItemRow, InOwnerTable, InItem) .OnDoubleClick(this, &SPCGEditorGraphDebugObjectTree::ExpandAndSelectFirstGraphDebugObject) .OnJumpTo(this, &SPCGEditorGraphDebugObjectTree::JumpToGraphInTree) .CanJumpTo(this, &SPCGEditorGraphDebugObjectTree::CanJumpToGraphInTree) .OnFocus(this, &SPCGEditorGraphDebugObjectTree::FocusOnItem) .CanFocus(this, &SPCGEditorGraphDebugObjectTree::CanFocusOnItem) ]
```

<a id="sym-585892"></a>

## SPCGEditorGraphDebugObjectTree::OnGetChildren

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1625 · function

```
void SPCGEditorGraphDebugObjectTree::OnGetChildren(FPCGEditorGraphDebugObjectItemPtr InItem,TArray<FPCGEditorGraphDebugObjectItemPtr> & OutChildren) const
```

AST · строки 1625–1635

```
1627 Если (InItem.IsValid())
1629   Перебор — for (TWeakPtr<FPCGEditorGraphDebugObjectItem> ChildItem : InItem->GetChildren())
1631     Объявляет — FPCGEditorGraphDebugObjectItemPtr ChildItemPtr = ChildItem.Pin();
1632     Вызывает OutChildren.Add(ChildItemPtr)
```

<a id="sym-585893"></a>

## SPCGEditorGraphDebugObjectTree::OnSelectionChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1637 · function

```
void SPCGEditorGraphDebugObjectTree::OnSelectionChanged(FPCGEditorGraphDebugObjectItemPtr InItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 1637–1714

```
1640 Если (FPCGEditorGraphDebugObjectItemPtr PreviousItem = GetItemFromStack(SelectedStack))
1642   Вызывает PreviousItem->SetSelected(false)
1646 Записывает в SelectedStack значение FPCGStack()
1647 Записывает в SelectedGraph значение nullptr
1648 Записывает в SelectedOwner значение nullptr
1649 Записывает в SelectedGridSize значение PCGHiGenGrid::UnboundedGridSize()
1650 Записывает в SelectedGridCoord значение FIntVector::ZeroValue
1651 Вызывает SelectedOriginalSource.Reset()
1653 Если (const FPCGStack* Stack = InItem ? InItem->GetPCGStack() : nullptr)
1655   Записывает в SelectedStack значение *Stack
1656   Записывает в SelectedGraph значение SelectedStack.GetRootGraph()
1658   Если (const IPCGGraphExecutionSource* RootSource = SelectedStack.GetRootSource())
1660     Объявляет — const UPCGComponent* RootComponent = Cast<UPCGComponent>(RootSource);
1661     Записывает в SelectedOwner значение RootComponent ? RootComponent->GetOwner() : nullptr
1663     Если (const APCGPartitionActor* PartitionActor = Cast<APCGPartitionActor>(SelectedOwner.Get()))
1665       Вызывает check(RootComponent)
1666       Записывает в SelectedGridSize значение RootComponent->GetGenerationGridSize()
1667       Записывает в SelectedGridCoord значение PartitionActor->GetGridCoord()
1668       Записывает в SelectedOriginalSource значение PartitionActor->GetOriginalComponent(RootComponent)
1670     Иначе
1672       Записывает в SelectedOriginalSource значение RootSource
1677 Объявляет — const UPCGGraph* MainGraph = GetMainGraph();
1678 Объявляет — bool bStackInspectedSet = false;
1681 Если (InItem)
1684   Если (SelectedStack.HasObject(MainGraph))
1687     Объявляет — TArray<FPCGStackFrame>& StackFrames = SelectedStack.GetStackFramesMutable();
1688     Цикл с условием — while(!StackFrames.IsEmpty() && !IsMainOrEmbeddedGraph(StackFrames.Last().GetObject_GameThread<UPCGGraph>()))
1690       Вызывает StackFrames.Pop()
1693     Если (ensure(!SelectedStack.GetStackFrames().IsEmpty()))
1695       Вызывает PCGEditor.Pin()->SetStackBeingInspected(SelectedStack)
1696       Записывает в bStackInspectedSet значение true
1701 Если (!bStackInspectedSet)
1703   Вызывает PCGEditor.Pin()->ClearStackBeingInspected()
1707 Если (IsMainOrEmbeddedGraph(SelectedStack.GetGraphForCurrentFrame()))
1709   Если (FPCGEditorGraphDebugObjectItemPtr CurrentSelectedItem = GetItemFromStack(SelectedStack))
1711     Вызывает CurrentSelectedItem->SetSelected(true)
```

<a id="sym-585894"></a>

## SPCGEditorGraphDebugObjectTree::OnExpansionChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1716 · function

```
void SPCGEditorGraphDebugObjectTree::OnExpansionChanged(FPCGEditorGraphDebugObjectItemPtr InItem,bool bInIsExpanded)
```

AST · строки 1716–1736

```
1718 Если (!InItem.IsValid())
1720   Завершает вызов без значения
1723 Вызывает InItem->SetExpanded(bInIsExpanded)
1725 Если (const FPCGStack* Stack = InItem->GetPCGStack())
1727   Если (bInIsExpanded)
1729     Вызывает ExpandedStacks.Add(*Stack)
1731   Иначе
1733     Вызывает ExpandedStacks.Remove(*Stack)
```

<a id="sym-585895"></a>

## SPCGEditorGraphDebugObjectTree::OnSetExpansionRecursive

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1738 · function

```
void SPCGEditorGraphDebugObjectTree::OnSetExpansionRecursive(FPCGEditorGraphDebugObjectItemPtr InItem,bool bInExpand) const
```

AST · строки 1738–1755

```
1740 Если (!InItem.IsValid() || !DebugObjectTreeView.IsValid())
1742   Завершает вызов без значения
1745 Вызывает DebugObjectTreeView->SetItemExpansion(InItem, bInExpand)
1746 Вызывает InItem->SetExpanded(bInExpand)
1748 Перебор — for (const FPCGEditorGraphDebugObjectItemPtr& ChildItem : InItem->GetChildren())
1750   Если (ChildItem.IsValid())
1752     Вызывает OnSetExpansionRecursive(ChildItem, bInExpand)
```

<a id="sym-585896"></a>

## SPCGEditorGraphDebugObjectTree::IsMainOrEmbeddedGraph

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1757 · function

```
bool SPCGEditorGraphDebugObjectTree::IsMainOrEmbeddedGraph(const UPCGGraph * InGraph) const
```

AST · строки 1757–1766

```
1759 Если (!InGraph)
1761   Возвращает false
1764 Объявляет — const UPCGGraph* MainGraph = GetMainGraph();
1765 Возвращает InGraph == MainGraph || InGraph->GetEmbeddedParentGraph() == MainGraph
```

<a id="sym-585897"></a>

## SPCGEditorGraphDebugObjectTree::ExpandAndSelectFirstGraphDebugObject

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1768 · function

```
void SPCGEditorGraphDebugObjectTree::ExpandAndSelectFirstGraphDebugObject(const FPCGEditorGraphDebugObjectItemPtr & InItem)
```

AST · строки 1768–1801

```
1770 Если (!InItem.IsValid())
1772   Завершает вызов без значения
1776 Вызывает DebugObjectTreeView->SetItemExpansion(InItem, true)
1779 Объявляет — FPCGEditorGraphDebugObjectItemPtr ItemToSelect;
1781 Объявляет — TArray<FPCGEditorGraphDebugObjectItemPtr> ToVisit({ InItem });
1782 Объявляет — int32 VisitIndex = 0;
1784 Цикл с условием — while (VisitIndex < ToVisit.Num())
1786   Объявляет — const FPCGEditorGraphDebugObjectItemPtr& Item = ToVisit[VisitIndex];
1787   Операция — ++VisitIndex
1789   Объявляет — const FPCGStack* ItemStack = Item ? Item->GetPCGStack() : nullptr;
1790   Если (ItemStack && !ItemStack->GetStackFrames().IsEmpty() && IsMainOrEmbeddedGraph(ItemStack->GetStackFrames().Last().GetObject_GameThread<UPCGGraph>()))
1792     Записывает в ItemToSelect значение Item
1793     Выходит из ближайшего цикла или switch — break;
1796   Вызывает ToVisit.Append(Item->GetChildren().Array())
1800 Вызывает ExpandAndSelectDebugObject(ItemToSelect.IsValid() ? ItemToSelect : InItem)
```

<a id="sym-585898"></a>

## SPCGEditorGraphDebugObjectTree::GetFilterBadgeIcon

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1803 · function

```
const FSlateBrush * SPCGEditorGraphDebugObjectTree::GetFilterBadgeIcon() const
```

AST · строки 1803–1813

```
1805 Если (!bShowDownstream || bShowOnlyErrorsAndWarnings)
1807   Возвращает FAppStyle::Get().GetBrush("Icons.BadgeModified")
1809 Иначе
1811   Возвращает nullptr
```

<a id="sym-585899"></a>

## SPCGEditorGraphDebugObjectTree::OpenFilterMenu

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1815 · function

```
TSharedRef<SWidget> SPCGEditorGraphDebugObjectTree::OpenFilterMenu()
```

AST · строки 1815–1840

```
1817 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, /*InCommandList=*/nullptr);
1819 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleShowOnlyErrorsAndWarnings", "Show only errors/warnings"), LOCTEXT("ToggleShowOnlyErrorsAndWarningsTooltip", "Toggles whether only executions that had errors and warnings are shown."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SPCGEditorGraphDebugObjectTree::ToggleShowOnlyErrorsAndWarnings), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SPCGEditorGraphDebugObjectTree::IsShowingOnlyErrorsAndWarnings)), NAME_None, EUserInterfaceActionType::ToggleButton)
1829 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleShowGraphsDownstream", "Show downstream"), LOCTEXT("ToggleShowGraphsDownstreamTooltip", "Toggles whether all graphs downstream to this current graph are shown."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SPCGEditorGraphDebugObjectTree::ToggleShowDownstream), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SPCGEditorGraphDebugObjectTree::IsShowingDownstream)), NAME_None, EUserInterfaceActionType::ToggleButton)
1839 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-585900"></a>

## SPCGEditorGraphDebugObjectTree::OpenContextMenu

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1842 · function

```
TSharedPtr<SWidget> SPCGEditorGraphDebugObjectTree::OpenContextMenu()
```

AST · строки 1842–1853

```
1844 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, /*InCommandList=*/nullptr);
1845 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("JumpToSelectedGraph", "Jump To"), LOCTEXT("JumpToSelectedGraphTooltip", "Jumps to the selected graph."), FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.Editor.JumpTo"), FUIAction(FExecuteAction::CreateSP(this, &SPCGEditorGraphDebugObjectTree::ContextMenu_JumpToGraphInTree), FCanExecuteAction::CreateSP(this, &SPCGEditorGraphDebugObjectTree::ContextMenu_JumpToGraphInTree_CanExecute)) )
1852 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-585901"></a>

## SPCGEditorGraphDebugObjectTree::ContextMenu_JumpToGraphInTree

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1855 · function

```
void SPCGEditorGraphDebugObjectTree::ContextMenu_JumpToGraphInTree()
```

AST · строки 1855–1862

```
1857 Объявляет — const TArray<FPCGEditorGraphDebugObjectItemPtr> SelectedItems = DebugObjectTreeView->GetSelectedItems();
1858 Перебор — for (const FPCGEditorGraphDebugObjectItemPtr& SelectedItem : SelectedItems)
1860   Вызывает JumpToGraphInTree(SelectedItem)
```

<a id="sym-585902"></a>

## SPCGEditorGraphDebugObjectTree::JumpToGraphInTree

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1864 · function

```
void SPCGEditorGraphDebugObjectTree::JumpToGraphInTree(const FPCGEditorGraphDebugObjectItemPtr & Item)
```

AST · строки 1864–1931

```
1866 Если (!Item || !Item->GetPCGStack())
1868   Завершает вызов без значения
1871 Объявляет — FPCGStack Stack = *Item->GetPCGStack();
1879 Объявляет — UPCGGraph* JumpToPCGGraph = nullptr;
1880 Объявляет — UPCGNode* JumpToPCGNode = nullptr;
1884 Если (Item->IsDebuggable() && !IsMainOrEmbeddedGraph(Item->GetPCGGraph()))
1888   Цикл — for (int i = Stack.GetStackFrames().Num() - 2; i > 0; --i)
1890     Если (const UPCGGraph* PCGGraph = Stack.GetStackFrames()[i].GetObject_GameThread<UPCGGraph>())
1892       Записывает в JumpToPCGGraph значение const_cast<UPCGGraph*>(PCGGraph)
1893       Записывает в JumpToPCGNode значение const_cast<UPCGNode*>(Stack.GetStackFrames()[i + 1].GetObject_GameThread<UPCGNode>())
1896       Вызывает Stack.GetStackFramesMutable().SetNum(i)
1898       Выходит из ближайшего цикла или switch — break;
1902 Иначе
1905   Записывает в JumpToPCGGraph значение const_cast<UPCGGraph*>(Item->GetPCGGraph())
1908 Если (JumpToPCGGraph)
1910   Если (TSharedPtr<FPCGEditor> PinnedEditor = PCGEditor.Pin())
1912     Объявляет — FPCGEditor* CurrentPCGEditor = PinnedEditor->OpenEditorForGraph(JumpToPCGGraph);
1913     Если (!CurrentPCGEditor)
1915       Завершает вызов без значения
1918     Если (CurrentPCGEditor != PinnedEditor.Get())
1922       Вызывает CurrentPCGEditor->SetStackBeingInspectedFromAnotherEditor(Stack)
1925     Если (JumpToPCGNode)
1927       Вызывает CurrentPCGEditor->JumpToNode(JumpToPCGNode)
```

<a id="sym-585903"></a>

## SPCGEditorGraphDebugObjectTree::ContextMenu_JumpToGraphInTree_CanExecute

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1933 · function

```
bool SPCGEditorGraphDebugObjectTree::ContextMenu_JumpToGraphInTree_CanExecute() const
```

AST · строки 1933–1945

```
1935 Объявляет — const TArray<FPCGEditorGraphDebugObjectItemPtr> SelectedItems = DebugObjectTreeView->GetSelectedItems();
1936 Перебор — for (const FPCGEditorGraphDebugObjectItemPtr& SelectedItem : SelectedItems)
1938   Если (CanJumpToGraphInTree(SelectedItem))
1940     Возвращает true
1944 Возвращает false
```

<a id="sym-585904"></a>

## SPCGEditorGraphDebugObjectTree::CanJumpToGraphInTree

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1947 · function

```
bool SPCGEditorGraphDebugObjectTree::CanJumpToGraphInTree(const FPCGEditorGraphDebugObjectItemPtr & Item) const
```

AST · строки 1947–1951

```
1950 Возвращает Item && (Item->GetPCGGraph() || Item->IsLoopIteration())
```

<a id="sym-585905"></a>

## SPCGEditorGraphDebugObjectTree::FocusOnItem

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1953 · function

```
void SPCGEditorGraphDebugObjectTree::FocusOnItem(const FPCGEditorGraphDebugObjectItemPtr & Item)
```

AST · строки 1953–1986

```
1955 Если (!Item || !Item->GetPCGStack())
1957   Завершает вызов без значения
1960 Объявляет — const FPCGStack& Stack = *Item->GetPCGStack();
1961 Объявляет — const UPCGGraph* FocusedGraph = GetFocusedGraph();
1962 Объявляет — bool bFoundCurrentGraph = false;
1963 Объявляет — const UPCGNode* LastNode = nullptr;
1966 Цикл — for (int i = Stack.GetStackFrames().Num() - 1; i >= 0; --i)
1968   Объявляет — const FPCGStackFrame& StackFrame = Stack.GetStackFrames()[i];
1969   Объявляет — const UObject* Object = StackFrame.GetObject_GameThread();
1971   Если (Object == FocusedGraph)
1973     Записывает в bFoundCurrentGraph значение true
1974     Выходит из ближайшего цикла или switch — break;
1976   Иначе
1976     Если (const UPCGNode* Node = Cast<const UPCGNode>(Object))
1978       Записывает в LastNode значение Node
1982 Если (bFoundCurrentGraph && LastNode)
1984   Вызывает PCGEditor.Pin()->JumpToNode(LastNode)
```

<a id="sym-585906"></a>

## SPCGEditorGraphDebugObjectTree::CanFocusOnItem

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 1988 · function

```
bool SPCGEditorGraphDebugObjectTree::CanFocusOnItem(const FPCGEditorGraphDebugObjectItemPtr & Item) const
```

AST · строки 1988–2010

```
1990 Если (!Item)
1992   Возвращает false
1996 Объявляет — FPCGEditorGraphDebugObjectItemPtr Parent = Item->GetParent();
1997 Цикл с условием — while (Parent)
1999   Если (Parent->IsDebuggable())
2001     Возвращает true
2003   Иначе
2005     Записывает в Parent значение Parent->GetParent()
2009 Возвращает false
```

<a id="sym-585907"></a>

## SPCGEditorGraphDebugObjectTree::ToggleShowOnlyErrorsAndWarnings

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 2012 · function

```
void SPCGEditorGraphDebugObjectTree::ToggleShowOnlyErrorsAndWarnings()
```

AST · строки 2012–2016

```
2014 Записывает в bShowOnlyErrorsAndWarnings значение !bShowOnlyErrorsAndWarnings
2015 Вызывает RequestRefresh()
```

<a id="sym-585908"></a>

## SPCGEditorGraphDebugObjectTree::IsShowingOnlyErrorsAndWarnings

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 2018 · function

```
ECheckBoxState SPCGEditorGraphDebugObjectTree::IsShowingOnlyErrorsAndWarnings() const
```

Выбирает возвращаемое выражение по условию bShowOnlyErrorsAndWarnings. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 2018–2021

```
2020 Возвращает bShowOnlyErrorsAndWarnings ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-585909"></a>

## SPCGEditorGraphDebugObjectTree::ToggleShowDownstream

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 2023 · function

```
void SPCGEditorGraphDebugObjectTree::ToggleShowDownstream()
```

AST · строки 2023–2027

```
2025 Записывает в bShowDownstream значение !bShowDownstream
2026 Вызывает RequestRefresh()
```

<a id="sym-585910"></a>

## SPCGEditorGraphDebugObjectTree::IsShowingDownstream

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 2029 · function

```
ECheckBoxState SPCGEditorGraphDebugObjectTree::IsShowingDownstream() const
```

Выбирает возвращаемое выражение по условию bShowDownstream. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 2029–2032

```
2031 Возвращает bShowDownstream ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-585911"></a>

## SPCGEditorGraphDebugObjectTree::ToggleHierarchicalView

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 2034 · function

```
void SPCGEditorGraphDebugObjectTree::ToggleHierarchicalView()
```

AST · строки 2034–2039

```
2036 Записывает в bUseHierarchicalView значение !bUseHierarchicalView
2037 Вызывает GConfig->SetBool(TEXT("PCGDebugObjectTree"), TEXT("bUseHierarchicalView"), bUseHierarchicalView, GEditorPerProjectIni)
2038 Вызывает RequestRefresh()
```

<a id="sym-585912"></a>

## SPCGEditorGraphDebugObjectTree::IsUsingHierarchicalView

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.cpp, строка 2041 · function

```
ECheckBoxState SPCGEditorGraphDebugObjectTree::IsUsingHierarchicalView() const
```

Выбирает возвращаемое выражение по условию bUseHierarchicalView. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 2041–2044

```
2043 Возвращает bUseHierarchicalView ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-585913"></a>

## FPCGEditorGraphDebugObjectItem::FPCGEditorGraphDebugObjectItem

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 25 · prototype

```
FPCGEditorGraphDebugObjectItem::FPCGEditorGraphDebugObjectItem()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-585914"></a>

## FPCGEditorGraphDebugObjectItem::FPCGEditorGraphDebugObjectItem

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 27 · function

```
FPCGEditorGraphDebugObjectItem::FPCGEditorGraphDebugObjectItem(bool bInGrayedOut)
```

AST · строки 27–30

```
28 Инициализирует — : bGrayedOut(bInGrayedOut)
29 Пустое тело функции.
```

<a id="sym-585915"></a>

## FPCGEditorGraphDebugObjectItem::~FPCGEditorGraphDebugObjectItem

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 32 · prototype

```
FPCGEditorGraphDebugObjectItem::~FPCGEditorGraphDebugObjectItem()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-585916"></a>

## FPCGEditorGraphDebugObjectItem::AddChild

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 34 · prototype

```
void FPCGEditorGraphDebugObjectItem::AddChild(TSharedRef<FPCGEditorGraphDebugObjectItem> InChild)
```

[Разбор связанной реализации](symbols-0586.md#sym-585836)

<a id="sym-585917"></a>

## FPCGEditorGraphDebugObjectItem::GetChildren

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 35 · prototype

```
const TSet<TSharedPtr<FPCGEditorGraphDebugObjectItem>> & FPCGEditorGraphDebugObjectItem::GetChildren() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585838)

<a id="sym-585918"></a>

## FPCGEditorGraphDebugObjectItem::GetParent

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 36 · prototype

```
FPCGEditorGraphDebugObjectItemPtr FPCGEditorGraphDebugObjectItem::GetParent() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585839)

<a id="sym-585919"></a>

## FPCGEditorGraphDebugObjectItem::SortChildren

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 37 · prototype

```
void FPCGEditorGraphDebugObjectItem::SortChildren(bool bIsAscending,bool bIsRecursive)
```

[Разбор связанной реализации](symbols-0586.md#sym-585840)

<a id="sym-585920"></a>

## FPCGEditorGraphDebugObjectItem::IsExpanded

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 39 · function

```
bool FPCGEditorGraphDebugObjectItem::IsExpanded() const
```

AST · строки 39–39

```
39 Возвращает bIsExpanded
```

<a id="sym-585921"></a>

## FPCGEditorGraphDebugObjectItem::SetExpanded

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 40 · function

```
void FPCGEditorGraphDebugObjectItem::SetExpanded(bool bInIsExpanded)
```

Выполняет присваивание bIsExpanded из bInIsExpanded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в bIsExpanded значение bInIsExpanded
```

<a id="sym-585922"></a>

## FPCGEditorGraphDebugObjectItem::IsGrayedOut

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 42 · function

```
bool FPCGEditorGraphDebugObjectItem::IsGrayedOut() const
```

AST · строки 42–42

```
42 Возвращает bGrayedOut
```

<a id="sym-585923"></a>

## FPCGEditorGraphDebugObjectItem::UpdateGrayedOut

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 43 · function

```
bool FPCGEditorGraphDebugObjectItem::UpdateGrayedOut(bool bInGrayedOut)
```

AST · строки 43–48

```
45 Объявляет — const bool bWasGrayedOut = bGrayedOut;
46 Обновляет bGrayedOut операцией &= с bInGrayedOut
47 Возвращает bWasGrayedOut
```

<a id="sym-585924"></a>

## FPCGEditorGraphDebugObjectItem::IsSelected

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 50 · function

```
bool FPCGEditorGraphDebugObjectItem::IsSelected() const
```

AST · строки 50–50

```
50 Возвращает bSelected
```

<a id="sym-585925"></a>

## FPCGEditorGraphDebugObjectItem::SetSelected

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 51 · function

```
void FPCGEditorGraphDebugObjectItem::SetSelected(bool bInSelected)
```

Выполняет присваивание bSelected из bInSelected. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в bSelected значение bInSelected
```

<a id="sym-585926"></a>

## FPCGEditorGraphDebugObjectItem::GetSortPriority

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 54 · function

```
int32 FPCGEditorGraphDebugObjectItem::GetSortPriority() const
```

AST · строки 54–54

```
54 Возвращает INDEX_NONE
```

<a id="sym-585927"></a>

## FPCGEditorGraphDebugObjectItem::IsDebuggable

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 57 · function

```
bool FPCGEditorGraphDebugObjectItem::IsDebuggable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-585928"></a>

## FPCGEditorGraphDebugObjectItem::IsDynamic

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 59 · function

```
bool FPCGEditorGraphDebugObjectItem::IsDynamic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–59

```
59 Возвращает false
```

<a id="sym-585929"></a>

## FPCGEditorGraphDebugObjectItem::IsRootGenerationItem

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 61 · function

```
bool FPCGEditorGraphDebugObjectItem::IsRootGenerationItem() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-585930"></a>

## FPCGEditorGraphDebugObjectItem::GetLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 63 · prototype

```
FString FPCGEditorGraphDebugObjectItem::GetLabel(bool bForSorting=false) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-585931"></a>

## FPCGEditorGraphDebugObjectItem::GetPCGStack

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 64 · function

```
const FPCGStack * FPCGEditorGraphDebugObjectItem::GetPCGStack() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 64–64

```
64 Возвращает nullptr
```

<a id="sym-585932"></a>

## FPCGEditorGraphDebugObjectItem::GetPCGGraph

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 65 · function

```
const UPCGGraph * FPCGEditorGraphDebugObjectItem::GetPCGGraph() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 65–65

```
65 Возвращает nullptr
```

<a id="sym-585933"></a>

## FPCGEditorGraphDebugObjectItem::IsLoopIteration

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 66 · function

```
bool FPCGEditorGraphDebugObjectItem::IsLoopIteration() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–66

```
66 Возвращает false
```

<a id="sym-585934"></a>

## FPCGEditorGraphDebugObjectItem::GetIcon

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 67 · prototype

```
const FSlateBrush * FPCGEditorGraphDebugObjectItem::GetIcon() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585837)

<a id="sym-585935"></a>

## FPCGEditorGraphDebugObjectItem::GetMutablePCGStack

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 70 · function

```
FPCGStack * FPCGEditorGraphDebugObjectItem::GetMutablePCGStack()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 70–70

```
70 Возвращает nullptr
```

<a id="sym-585936"></a>

## FPCGEditorGraphDebugObjectItem_Actor::FPCGEditorGraphDebugObjectItem_Actor

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 82 · function

```
FPCGEditorGraphDebugObjectItem_Actor::FPCGEditorGraphDebugObjectItem_Actor(TWeakObjectPtr<AActor> InActor,bool bInHasInspectionData)
```

AST · строки 82–87

```
83 Инициализирует — : FPCGEditorGraphDebugObjectItem(bInHasInspectionData) , Actor(InActor)
86 Вызывает PCGStack.PushFrame(InActor.Get())
```

<a id="sym-585937"></a>

## FPCGEditorGraphDebugObjectItem_Actor::GetLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 89 · prototype

```
FString FPCGEditorGraphDebugObjectItem_Actor::GetLabel(bool bForSorting=false) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585842)

<a id="sym-585938"></a>

## FPCGEditorGraphDebugObjectItem_Actor::GetPCGStack

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 90 · function

```
const FPCGStack * FPCGEditorGraphDebugObjectItem_Actor::GetPCGStack() const
```

Применяет унарный оператор & к PCGStack и возвращает результат.

AST · строки 90–90

```
90 Возвращает &PCGStack
```

<a id="sym-585939"></a>

## FPCGEditorGraphDebugObjectItem_Actor::GetIcon

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 91 · prototype

```
const FSlateBrush * FPCGEditorGraphDebugObjectItem_Actor::GetIcon() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585843)

<a id="sym-585940"></a>

## FPCGEditorGraphDebugObjectItem_Actor::IsRootGenerationItem

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 92 · function

```
bool FPCGEditorGraphDebugObjectItem_Actor::IsRootGenerationItem() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 92–92

```
92 Возвращает true
```

<a id="sym-585941"></a>

## FPCGEditorGraphDebugObjectItem_Actor::GetMutablePCGStack

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 95 · function

```
FPCGStack * FPCGEditorGraphDebugObjectItem_Actor::GetMutablePCGStack()
```

Применяет унарный оператор & к PCGStack и возвращает результат.

AST · строки 95–95

```
95 Возвращает &PCGStack
```

<a id="sym-585942"></a>

## FPCGEditorGraphDebugObjectItem_PCGSource::FPCGEditorGraphDebugObjectItem_PCGSource

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 105 · function

```
FPCGEditorGraphDebugObjectItem_PCGSource::FPCGEditorGraphDebugObjectItem_PCGSource(IPCGGraphExecutionSource * InSource,const UPCGGraph * InPCGGraph,const FPCGStack & InPCGStack,bool bInIsDebuggable,bool bInHasInspectionData,bool bInUseHierarchicalLabel)
```

AST · строки 105–118

```
112 Инициализирует — : FPCGEditorGraphDebugObjectItem(bInHasInspectionData) , PCGSource(InSource) , PCGGraph(InPCGGraph) , PCGStack(InPCGStack) , bIsDebuggable(bInIsDebuggable) , bUseHierarchicalLabel(bInUseHierarchicalLabel)
118 Пустое тело функции.
```

<a id="sym-585943"></a>

## FPCGEditorGraphDebugObjectItem_PCGSource::GetLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 120 · prototype

```
FString FPCGEditorGraphDebugObjectItem_PCGSource::GetLabel(bool bForSorting=false) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585844)

<a id="sym-585944"></a>

## FPCGEditorGraphDebugObjectItem_PCGSource::SetLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 121 · function

```
void FPCGEditorGraphDebugObjectItem_PCGSource::SetLabel(const FString & InLabel)
```

Выполняет присваивание LabelOverride из InLabel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–121

```
121 Записывает в LabelOverride значение InLabel
```

<a id="sym-585945"></a>

## FPCGEditorGraphDebugObjectItem_PCGSource::GetPCGStack

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 122 · function

```
const FPCGStack * FPCGEditorGraphDebugObjectItem_PCGSource::GetPCGStack() const
```

Применяет унарный оператор & к PCGStack и возвращает результат.

AST · строки 122–122

```
122 Возвращает &PCGStack
```

<a id="sym-585946"></a>

## FPCGEditorGraphDebugObjectItem_PCGSource::IsDebuggable

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 123 · function

```
bool FPCGEditorGraphDebugObjectItem_PCGSource::IsDebuggable() const
```

AST · строки 123–123

```
123 Возвращает bIsDebuggable
```

<a id="sym-585947"></a>

## FPCGEditorGraphDebugObjectItem_PCGSource::GetPCGGraph

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 124 · function

```
const UPCGGraph * FPCGEditorGraphDebugObjectItem_PCGSource::GetPCGGraph() const
```

Возвращает результат PCGGraph.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает PCGGraph.Get()
```

<a id="sym-585948"></a>

## FPCGEditorGraphDebugObjectItem_PCGSource::GetMutablePCGStack

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 127 · function

```
FPCGStack * FPCGEditorGraphDebugObjectItem_PCGSource::GetMutablePCGStack()
```

Применяет унарный оператор & к PCGStack и возвращает результат.

AST · строки 127–127

```
127 Возвращает &PCGStack
```

<a id="sym-585949"></a>

## FPCGEditorGraphDebugObjectItem_PCGSubgraph::FPCGEditorGraphDebugObjectItem_PCGSubgraph

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 148 · function

```
FPCGEditorGraphDebugObjectItem_PCGSubgraph::FPCGEditorGraphDebugObjectItem_PCGSubgraph(TWeakObjectPtr<const UPCGNode> InPCGNode,TWeakObjectPtr<const UPCGGraph> InPCGGraph,const FPCGStack & InPCGStack,bool bInIsDebuggable,bool bInHasInspectionData,EPCGEditorSubgraphNodeType InSubgraphType)
```

AST · строки 148–161

```
155 Инициализирует — : FPCGEditorGraphDebugObjectItem(bInHasInspectionData) , PCGNode(InPCGNode) , PCGGraph(InPCGGraph) , PCGStack(InPCGStack) , bIsDebuggable(bInIsDebuggable) , SubgraphType(InSubgraphType)
161 Пустое тело функции.
```

<a id="sym-585950"></a>

## FPCGEditorGraphDebugObjectItem_PCGSubgraph::GetLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 163 · prototype

```
FString FPCGEditorGraphDebugObjectItem_PCGSubgraph::GetLabel(bool bForSorting=false) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585845)

<a id="sym-585951"></a>

## FPCGEditorGraphDebugObjectItem_PCGSubgraph::GetPCGStack

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 164 · function

```
const FPCGStack * FPCGEditorGraphDebugObjectItem_PCGSubgraph::GetPCGStack() const
```

Применяет унарный оператор & к PCGStack и возвращает результат.

AST · строки 164–164

```
164 Возвращает &PCGStack
```

<a id="sym-585952"></a>

## FPCGEditorGraphDebugObjectItem_PCGSubgraph::IsDebuggable

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 165 · function

```
bool FPCGEditorGraphDebugObjectItem_PCGSubgraph::IsDebuggable() const
```

AST · строки 165–165

```
165 Возвращает bIsDebuggable
```

<a id="sym-585953"></a>

## FPCGEditorGraphDebugObjectItem_PCGSubgraph::IsDynamic

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 166 · function

```
bool FPCGEditorGraphDebugObjectItem_PCGSubgraph::IsDynamic() const
```

Результат определяет оператор != для левого операнда SubgraphType и правого операнда EPCGEditorSubgraphNodeType::StaticSubgraph.

AST · строки 166–166

```
166 Возвращает SubgraphType != EPCGEditorSubgraphNodeType::StaticSubgraph
```

<a id="sym-585954"></a>

## FPCGEditorGraphDebugObjectItem_PCGSubgraph::GetPCGGraph

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 167 · function

```
const UPCGGraph * FPCGEditorGraphDebugObjectItem_PCGSubgraph::GetPCGGraph() const
```

Возвращает результат PCGGraph.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает PCGGraph.Get()
```

<a id="sym-585955"></a>

## FPCGEditorGraphDebugObjectItem_PCGSubgraph::GetIcon

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 168 · prototype

```
const FSlateBrush * FPCGEditorGraphDebugObjectItem_PCGSubgraph::GetIcon() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585846)

<a id="sym-585956"></a>

## FPCGEditorGraphDebugObjectItem_PCGSubgraph::GetMutablePCGStack

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 171 · function

```
FPCGStack * FPCGEditorGraphDebugObjectItem_PCGSubgraph::GetMutablePCGStack()
```

Применяет унарный оператор & к PCGStack и возвращает результат.

AST · строки 171–171

```
171 Возвращает &PCGStack
```

<a id="sym-585957"></a>

## FPCGEditorGraphDebugObjectItem_PCGLoopIndex::FPCGEditorGraphDebugObjectItem_PCGLoopIndex

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 184 · function

```
FPCGEditorGraphDebugObjectItem_PCGLoopIndex::FPCGEditorGraphDebugObjectItem_PCGLoopIndex(int32 InLoopIndex,TWeakObjectPtr<const UObject> InLoopedPCGGraph,const FPCGStack & InPCGStack,bool bInIsDebuggable,bool bInHasInspectionData)
```

AST · строки 184–195

```
190 Инициализирует — : FPCGEditorGraphDebugObjectItem(bInHasInspectionData) , LoopIndex(InLoopIndex) , LoopedPCGGraph(InLoopedPCGGraph) , PCGStack(InPCGStack) , bIsDebuggable(bInIsDebuggable)
195 Пустое тело функции.
```

<a id="sym-585958"></a>

## FPCGEditorGraphDebugObjectItem_PCGLoopIndex::GetLoopIndex

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 197 · function

```
int32 FPCGEditorGraphDebugObjectItem_PCGLoopIndex::GetLoopIndex() const
```

AST · строки 197–197

```
197 Возвращает LoopIndex
```

<a id="sym-585959"></a>

## FPCGEditorGraphDebugObjectItem_PCGLoopIndex::GetLabel

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 199 · prototype

```
FString FPCGEditorGraphDebugObjectItem_PCGLoopIndex::GetLabel(bool bForSorting=false) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585847)

<a id="sym-585960"></a>

## FPCGEditorGraphDebugObjectItem_PCGLoopIndex::GetPCGStack

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 200 · function

```
const FPCGStack * FPCGEditorGraphDebugObjectItem_PCGLoopIndex::GetPCGStack() const
```

Применяет унарный оператор & к PCGStack и возвращает результат.

AST · строки 200–200

```
200 Возвращает &PCGStack
```

<a id="sym-585961"></a>

## FPCGEditorGraphDebugObjectItem_PCGLoopIndex::GetSortPriority

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 201 · function

```
int32 FPCGEditorGraphDebugObjectItem_PCGLoopIndex::GetSortPriority() const
```

AST · строки 201–201

```
201 Возвращает LoopIndex
```

<a id="sym-585962"></a>

## FPCGEditorGraphDebugObjectItem_PCGLoopIndex::IsDebuggable

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 202 · function

```
bool FPCGEditorGraphDebugObjectItem_PCGLoopIndex::IsDebuggable() const
```

AST · строки 202–202

```
202 Возвращает bIsDebuggable
```

<a id="sym-585963"></a>

## FPCGEditorGraphDebugObjectItem_PCGLoopIndex::IsLoopIteration

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 203 · function

```
bool FPCGEditorGraphDebugObjectItem_PCGLoopIndex::IsLoopIteration() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 203–203

```
203 Возвращает true
```

<a id="sym-585964"></a>

## FPCGEditorGraphDebugObjectItem_PCGLoopIndex::GetPCGGraph

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 204 · function

```
const UPCGGraph * FPCGEditorGraphDebugObjectItem_PCGLoopIndex::GetPCGGraph() const
```

AST · строки 204–204

```
204 Возвращает Cast<UPCGGraph>(LoopedPCGGraph.Get())
```

<a id="sym-585965"></a>

## FPCGEditorGraphDebugObjectItem_PCGLoopIndex::GetMutablePCGStack

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 207 · function

```
FPCGStack * FPCGEditorGraphDebugObjectItem_PCGLoopIndex::GetMutablePCGStack()
```

Применяет унарный оператор & к PCGStack и возвращает результат.

AST · строки 207–207

```
207 Возвращает &PCGStack
```

<a id="sym-585966"></a>

## SPCGEditorGraphDebugObjectItemRow::DECLARE_DELEGATE_OneParam

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 219 · prototype

```
SPCGEditorGraphDebugObjectItemRow::DECLARE_DELEGATE_OneParam(FPCGDebugObjectItemRowAction,const FPCGEditorGraphDebugObjectItemPtr &)
```

Явное объявление · строки 219–219

```
Объявляет одноадресный делегат. Аргументы объявления — (FPCGDebugObjectItemRowAction,const FPCGEditorGraphDebugObjectItemPtr &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-585967"></a>

## SPCGEditorGraphDebugObjectItemRow::DECLARE_DELEGATE_RetVal_OneParam

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 220 · prototype

```
SPCGEditorGraphDebugObjectItemRow::DECLARE_DELEGATE_RetVal_OneParam(bool,FPCGDebugObjectItemRowPredicate,const FPCGEditorGraphDebugObjectItemPtr &)
```

Явное объявление · строки 220–220

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FPCGDebugObjectItemRowPredicate,const FPCGEditorGraphDebugObjectItemPtr &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-585968"></a>

## SPCGEditorGraphDebugObjectItemRow::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 222 · function

```
SPCGEditorGraphDebugObjectItemRow::SLATE_BEGIN_ARGS(SPCGEditorGraphDebugObjectItemRow)
```

AST · строки 222–223

```
223 Пустое тело функции.
```

<a id="sym-585969"></a>

## SPCGEditorGraphDebugObjectItemRow::SLATE_EVENT

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 224 · prototype

```
SPCGEditorGraphDebugObjectItemRow::SLATE_EVENT(FPCGDebugObjectItemRowAction,OnDoubleClick)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-585970"></a>

## SPCGEditorGraphDebugObjectItemRow::OnMouseButtonDoubleClick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 234 · prototype

```
FReply SPCGEditorGraphDebugObjectItemRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0586.md#sym-585853)

Комментарий исходника

```
~Begin SWidget Interface
```

<a id="sym-585971"></a>

## SPCGEditorGraphDebugObjectItemRow::FocusClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 237 · prototype

```
FReply SPCGEditorGraphDebugObjectItemRow::FocusClicked() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585854)

<a id="sym-585972"></a>

## SPCGEditorGraphDebugObjectItemRow::JumpToClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 238 · prototype

```
FReply SPCGEditorGraphDebugObjectItemRow::JumpToClicked() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585855)

<a id="sym-585973"></a>

## SPCGEditorGraphDebugObjectItemRow::IsJumpToEnabled

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 239 · prototype

```
bool SPCGEditorGraphDebugObjectItemRow::IsJumpToEnabled() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585856)

<a id="sym-585974"></a>

## SPCGEditorGraphDebugObjectItemRow::IsFocusEnabled

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 240 · prototype

```
bool SPCGEditorGraphDebugObjectItemRow::IsFocusEnabled() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585857)

<a id="sym-585975"></a>

## SPCGEditorGraphDebugObjectTree::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 260 · function

```
SPCGEditorGraphDebugObjectTree::SLATE_BEGIN_ARGS(SPCGEditorGraphDebugObjectTree)
```

AST · строки 260–260

```
260 Пустое тело функции.
```

<a id="sym-585976"></a>

## SPCGEditorGraphDebugObjectTree::~SPCGEditorGraphDebugObjectTree

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 263 · prototype

```
SLATE_END_ARGS () SPCGEditorGraphDebugObjectTree::~SPCGEditorGraphDebugObjectTree()
```

Реализация для этой записи пока не установлена.

<a id="sym-585977"></a>

## SPCGEditorGraphDebugObjectTree::Construct

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 265 · prototype

```
void SPCGEditorGraphDebugObjectTree::Construct(const FArguments & InArgs,TSharedPtr<FPCGEditor> InPCGEditor)
```

[Разбор связанной реализации](symbols-0586.md#sym-585859)

<a id="sym-585978"></a>

## SPCGEditorGraphDebugObjectTree::Tick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 267 · prototype

```
void SPCGEditorGraphDebugObjectTree::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0586.md#sym-585861)

<a id="sym-585979"></a>

## SPCGEditorGraphDebugObjectTree::RequestRefresh

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 270 · prototype

```
void SPCGEditorGraphDebugObjectTree::RequestRefresh(bool bForce=false)
```

[Разбор связанной реализации](symbols-0586.md#sym-585863)

Комментарий исходника

```
Request a refresh of the widget. If bForce is true, will ask for refresh even if the widget is closed.
```

<a id="sym-585980"></a>

## SPCGEditorGraphDebugObjectTree::SetNodeBeingInspected

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 272 · prototype

```
void SPCGEditorGraphDebugObjectTree::SetNodeBeingInspected(const UPCGNode * InPCGNode)
```

[Разбор связанной реализации](symbols-0586.md#sym-585864)

<a id="sym-585981"></a>

## SPCGEditorGraphDebugObjectTree::SetDebugObjectFromStackFromAnotherEditor

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 275 · prototype

```
bool SPCGEditorGraphDebugObjectTree::SetDebugObjectFromStackFromAnotherEditor(const FPCGStack & InStack)
```

[Разбор связанной реализации](symbols-0586.md#sym-585868)

Комментарий исходника

```
If the stack matches to an item, Expands the tree view to make that item visible and select it, and return true. Otherwise, return false.
```

<a id="sym-585982"></a>

## SPCGEditorGraphDebugObjectTree::GetFirstStackFromSelection

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 278 · prototype

```
bool SPCGEditorGraphDebugObjectTree::GetFirstStackFromSelection(const UPCGNode * InNode,const UPCGGraph * InGraph,FPCGStack & OutStack) const
```

[Разбор связанной реализации](symbols-0586.md#sym-585871)

Комментарий исходника

```
Return the first stack downstream of the currently selected stack with the provided node & graph. Return false if nothing is found.
```

<a id="sym-585983"></a>

## SPCGEditorGraphDebugObjectTree::OnTick

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 281 · prototype

```
void SPCGEditorGraphDebugObjectTree::OnTick(double InCurrentTime,bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-0586.md#sym-585862)

<a id="sym-585984"></a>

## SPCGEditorGraphDebugObjectTree::IsOpen

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 283 · prototype

```
bool SPCGEditorGraphDebugObjectTree::IsOpen() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585872)

<a id="sym-585985"></a>

## SPCGEditorGraphDebugObjectTree::FocusOnDebugObject_OnClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 285 · prototype

```
FReply SPCGEditorGraphDebugObjectTree::FocusOnDebugObject_OnClicked() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585865)

<a id="sym-585986"></a>

## SPCGEditorGraphDebugObjectTree::IsFocusOnDebugObjectButtonEnabled

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 286 · prototype

```
bool SPCGEditorGraphDebugObjectTree::IsFocusOnDebugObjectButtonEnabled() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585866)

<a id="sym-585987"></a>

## SPCGEditorGraphDebugObjectTree::GetFirstDebugObjectFromSelection

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 288 · prototype

```
FPCGEditorGraphDebugObjectItemPtr SPCGEditorGraphDebugObjectTree::GetFirstDebugObjectFromSelection() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585873)

<a id="sym-585988"></a>

## SPCGEditorGraphDebugObjectTree::SetDebugObjectFromSelection_OnClicked

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 289 · prototype

```
void SPCGEditorGraphDebugObjectTree::SetDebugObjectFromSelection_OnClicked()
```

[Разбор связанной реализации](symbols-0586.md#sym-585867)

<a id="sym-585989"></a>

## SPCGEditorGraphDebugObjectTree::IsSetDebugObjectFromSelectionButtonEnabled

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 290 · function

```
bool SPCGEditorGraphDebugObjectTree::IsSetDebugObjectFromSelectionButtonEnabled() const
```

AST · строки 290–290

```
290 Возвращает IsSetDebugObjectFromSelectionEnabled.IsSet() && IsSetDebugObjectFromSelectionEnabled.GetValue()
```

<a id="sym-585990"></a>

## SPCGEditorGraphDebugObjectTree::UpdateIsSetDebugObjectFromSelectionEnabled

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 291 · prototype

```
void SPCGEditorGraphDebugObjectTree::UpdateIsSetDebugObjectFromSelectionEnabled()
```

[Разбор связанной реализации](symbols-0586.md#sym-585874)

<a id="sym-585991"></a>

## SPCGEditorGraphDebugObjectTree::RefreshTree

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 293 · prototype

```
void SPCGEditorGraphDebugObjectTree::RefreshTree()
```

[Разбор связанной реализации](symbols-0586.md#sym-585880)

<a id="sym-585992"></a>

## SPCGEditorGraphDebugObjectTree::SortTreeItems

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 294 · prototype

```
void SPCGEditorGraphDebugObjectTree::SortTreeItems(bool bIsAscending=true,bool bIsRecursive=true)
```

[Разбор связанной реализации](symbols-0586.md#sym-585885)

<a id="sym-585993"></a>

## SPCGEditorGraphDebugObjectTree::RestoreTreeState

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 295 · prototype

```
void SPCGEditorGraphDebugObjectTree::RestoreTreeState()
```

[Разбор связанной реализации](symbols-0586.md#sym-585887)

<a id="sym-585994"></a>

## SPCGEditorGraphDebugObjectTree::operator ==

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 304 · function

```
bool SPCGEditorGraphDebugObjectTree::operator ==(const FSourceItemKey & A,const FSourceItemKey & B)
```

AST · строки 304–307

```
306 Возвращает A.OriginalOwner == B.OriginalOwner && A.GridSize == B.GridSize && A.GridCoords == B.GridCoords
```

<a id="sym-585995"></a>

## SPCGEditorGraphDebugObjectTree::GetTypeHash

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 309 · function

```
uint32 SPCGEditorGraphDebugObjectTree::GetTypeHash(const FSourceItemKey & Key)
```

AST · строки 309–312

```
311 Возвращает HashCombine(GetTypeHash(Key.OriginalOwner), HashCombine(GetTypeHash(Key.GridSize), GetTypeHash(Key.GridCoords)))
```

<a id="sym-585996"></a>

## SPCGEditorGraphDebugObjectTree::AddStacksToTree

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 331 · prototype

```
void SPCGEditorGraphDebugObjectTree::AddStacksToTree(const TArray<FPCGStackSharedPtr> & Stacks,FHierarchyContext & InOutContext)
```

[Разбор связанной реализации](symbols-0586.md#sym-585875)

<a id="sym-585997"></a>

## SPCGEditorGraphDebugObjectTree::AddStacksToTree

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 332 · prototype

```
void SPCGEditorGraphDebugObjectTree::AddStacksToTree(const TArray<FPCGStack> & Stacks,FHierarchyContext & InOutContext)
```

[Разбор связанной реализации](symbols-0586.md#sym-585876)

<a id="sym-585998"></a>

## SPCGEditorGraphDebugObjectTree::AddStackToTree

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 333 · prototype

```
void SPCGEditorGraphDebugObjectTree::AddStackToTree(const FPCGStack & Stack,const UPCGGraph * GraphBeingEdited,FHierarchyContext & InOutContext)
```

[Разбор связанной реализации](symbols-0586.md#sym-585877)

<a id="sym-585999"></a>

## SPCGEditorGraphDebugObjectTree::OnEditorSelectionChanged

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 335 · prototype

```
void SPCGEditorGraphDebugObjectTree::OnEditorSelectionChanged(UObject * InObject)
```

[Разбор связанной реализации](symbols-0586.md#sym-585888)

<a id="sym-586000"></a>

## SPCGEditorGraphDebugObjectTree::GetFocusedGraph

Plugins/PCG/Source/PCGEditor/Private/Widgets/SPCGEditorGraphDebugObjectTree.h, строка 337 · prototype

```
UPCGGraph * SPCGEditorGraphDebugObjectTree::GetFocusedGraph() const
```

[Разбор связанной реализации](symbols-0586.md#sym-585889)

