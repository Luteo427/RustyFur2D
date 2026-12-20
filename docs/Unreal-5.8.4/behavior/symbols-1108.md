# Записи 1107001–1108000

[По модулям](README.md) · [Предыдущий том](symbols-1107.md) · [Следующий том](symbols-1109.md)

<a id="sym-1107001"></a>

## IMPLEMENT_MODULE

Source/Editor/StructViewer/Private/StructViewerModule.cpp, строка 24 · prototype

```
IMPLEMENT_MODULE(FStructViewerModule,StructViewer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1107002"></a>

## CreateStructPickerTab

Source/Editor/StructViewer/Private/StructViewerModule.cpp, строка 31 · function

```
TSharedRef<SDockTab> CreateStructPickerTab(const FSpawnTabArgs & Args)
```

AST · строки 31–43

```
33 Объявляет — FStructViewerInitializationOptions InitOptions;
34 Записывает в InitOptions.Mode значение EStructViewerMode::StructBrowsing
35 Записывает в InitOptions.DisplayMode значение EStructViewerDisplayMode::TreeView
37 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SStructViewer, InitOptions) .OnStructPickedDelegate(FOnStructPicked()) ]
```

<a id="sym-1107003"></a>

## FStructViewerModule::StartupModule

Source/Editor/StructViewer/Private/StructViewerModule.cpp, строка 46 · function

```
void FStructViewerModule::StartupModule()
```

AST · строки 46–64

```
48 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(StructViewerModule::StructViewerApp, FOnSpawnTab::CreateStatic(&CreateStructPickerTab)) .SetDisplayName(NSLOCTEXT("StructViewerApp", "TabTitle", "Struct Viewer")) .SetTooltipText(NSLOCTEXT("StructViewerApp", "TooltipText", "Displays all structs that exist within this project.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.UserDefinedStruct"))
54 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
55 Если (SettingsModule)
58   Вызывает SettingsModule->RegisterSettings("Project", "Editor", "StructViewer", LOCTEXT("StructViewerSettingsName", "Struct Viewer"), LOCTEXT("StructViewerSettingsDescription", "Configure options for the Struct Viewer."), GetMutableDefault<UStructViewerProjectSettings>() )
```

<a id="sym-1107004"></a>

## FStructViewerModule::ShutdownModule

Source/Editor/StructViewer/Private/StructViewerModule.cpp, строка 66 · function

```
void FStructViewerModule::ShutdownModule()
```

AST · строки 66–82

```
68 Если (FSlateApplication::IsInitialized())
70   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(StructViewerModule::StructViewerApp)
74 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
76 Если (SettingsModule)
78   Вызывает SettingsModule->UnregisterSettings("Project", "Editor", "StructViewer")
81 Вызывает SStructViewer::DestroyStructHierarchy()
```

<a id="sym-1107005"></a>

## FStructViewerModule::CreateStructViewer

Source/Editor/StructViewer/Private/StructViewerModule.cpp, строка 84 · function

```
TSharedRef<SWidget> FStructViewerModule::CreateStructViewer(const FStructViewerInitializationOptions & InitOptions,const FOnStructPicked & OnStructPickedDelegate)
```

AST · строки 84–88

```
86 Возвращает SNew(SStructViewer, InitOptions) .OnStructPickedDelegate(OnStructPickedDelegate)
```

<a id="sym-1107006"></a>

## FStructViewerNodeData::FStructViewerNodeData

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 20 · function

```
FStructViewerNodeData::FStructViewerNodeData()
```

AST · строки 20–24

```
21 Инициализирует — : StructName(TEXT("None")) , StructDisplayName(LOCTEXT("None", "None"))
23 Пустое тело функции.
```

<a id="sym-1107007"></a>

## FStructViewerNodeData::FStructViewerNodeData

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 26 · function

```
FStructViewerNodeData::FStructViewerNodeData(const UScriptStruct * InStruct)
```

AST · строки 26–36

```
27 Инициализирует — : StructName(InStruct->GetName()) , StructDisplayName(InStruct->GetDisplayNameText()) , StructPath(*InStruct->GetPathName()) , Struct(InStruct)
32 Если (const UScriptStruct* ParentStruct = Cast<UScriptStruct>(InStruct->GetSuperStruct()))
34   Записывает в ParentStructPath значение *ParentStruct->GetPathName()
```

<a id="sym-1107008"></a>

## FStructViewerNodeData::FStructViewerNodeData

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 38 · function

```
FStructViewerNodeData::FStructViewerNodeData(const FAssetData & InStructAsset)
```

AST · строки 38–49

```
39 Инициализирует — : StructName(InStructAsset.AssetName.ToString()) , StructPath(InStructAsset.GetSoftObjectPath())
43 Записывает в Struct значение FindObject<UScriptStruct>(nullptr, *StructPath.ToString())
46 Записывает в StructDisplayName значение Struct.IsValid() ? Struct->GetDisplayNameText() : FText::AsCultureInvariant(FName::NameToDisplayString(StructName, false))
```

<a id="sym-1107009"></a>

## FStructViewerNodeData::GetStruct

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 51 · function

```
const UScriptStruct * FStructViewerNodeData::GetStruct() const
```

Возвращает результат Struct.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает Struct.Get()
```

<a id="sym-1107010"></a>

## FStructViewerNodeData::GetStructAsset

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 56 · function

```
const UUserDefinedStruct * FStructViewerNodeData::GetStructAsset() const
```

AST · строки 56–59

```
58 Возвращает Cast<UUserDefinedStruct>(Struct.Get())
```

<a id="sym-1107011"></a>

## FStructViewerNodeData::LoadStruct

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 61 · function

```
bool FStructViewerNodeData::LoadStruct() const
```

AST · строки 61–85

```
63 Если (Struct.IsValid())
65   Возвращает true
69 Если (!StructPath.IsNull())
71   Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("LoadingStruct", "Loading Struct..."));
72   Вызывает SlowTask.MakeDialogDelayed(1.0f)
74   Записывает в Struct значение LoadObject<UScriptStruct>(nullptr, *StructPath.ToString())
78 Если (Struct.IsValid())
80   Записывает в StructDisplayName значение Struct->GetDisplayNameText()
81   Возвращает true
84 Возвращает false
```

<a id="sym-1107012"></a>

## FStructViewerNodeData::AddChild

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 87 · function

```
void FStructViewerNodeData::AddChild(const TSharedRef<FStructViewerNodeData> & InChild)
```

AST · строки 87–91

```
89 Записывает в InChild->ParentNode значение AsShared()
90 Вызывает ChildNodes.Add(InChild)
```

<a id="sym-1107013"></a>

## FStructViewerNodeData::AddUniqueChild

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 93 · function

```
void FStructViewerNodeData::AddUniqueChild(const TSharedRef<FStructViewerNodeData> & InChild)
```

AST · строки 93–104

```
95 Объявляет — const bool bAlreadyAChild = ChildNodes.ContainsByPredicate([&InChild](const TSharedPtr<FStructViewerNodeData>& InExistingChild) -> bool { return InExistingChild->GetStructPath() == InChild->GetStructPath(); });
100 Если (!bAlreadyAChild)
102   Вызывает AddChild(InChild)
```

<a id="sym-1107014"></a>

## FStructViewerNodeData::AddUniqueChild::__anon5bcc8b790102

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 96 · function

```
bool FStructViewerNodeData::AddUniqueChild::__anon5bcc8b790102(const TSharedPtr<FStructViewerNodeData>& InExistingChild)
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [&InChild]
97 Возвращает InExistingChild->GetStructPath() == InChild->GetStructPath()
```

<a id="sym-1107015"></a>

## FStructViewerNodeData::RemoveChild

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 106 · function

```
bool FStructViewerNodeData::RemoveChild(const FSoftObjectPath & InStructPath)
```

AST · строки 106–118

```
108 Цикл — for (auto ChildIt = ChildNodes.CreateIterator(); ChildIt; ++ChildIt)
110   Если ((*ChildIt)->GetStructPath() == InStructPath)
112     Вызывает ChildIt.RemoveCurrent()
113     Возвращает true
117 Возвращает false
```

<a id="sym-1107016"></a>

## FStructViewerNode::FStructViewerNode

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 121 · function

```
FStructViewerNode::FStructViewerNode()
```

AST · строки 121–125

```
122 Инициализирует — : NodeData(MakeShared<FStructViewerNodeData>()) , bPassedFilter(true)
124 Пустое тело функции.
```

<a id="sym-1107017"></a>

## FStructViewerNode::FStructViewerNode

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 127 · function

```
FStructViewerNode::FStructViewerNode(const TSharedRef<FStructViewerNodeData> & InData,const TSharedPtr<IPropertyHandle> & InPropertyHandle,const bool InPassedFilter)
```

AST · строки 127–132

```
128 Инициализирует — : NodeData(InData) , PropertyHandle(InPropertyHandle) , bPassedFilter(InPassedFilter)
131 Пустое тело функции.
```

<a id="sym-1107018"></a>

## FStructViewerNode::GetStructDisplayName

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 134 · function

```
FText FStructViewerNode::GetStructDisplayName(const EStructViewerNameTypeToDisplay InNameType) const
```

AST · строки 134–162

```
136 Выбор ветви — switch (InNameType)
138   Ветка EStructViewerNameTypeToDisplay::StructName
139     Возвращает FText::AsCultureInvariant(GetStructName())
141   Ветка EStructViewerNameTypeToDisplay::DisplayName
142     Возвращает GetStructDisplayName()
144   Ветка EStructViewerNameTypeToDisplay::Dynamic
146     Объявляет — const FText BasicName = FText::AsCultureInvariant(GetStructName());
147     Объявляет — const FText DisplayName = GetStructDisplayName();
148     Объявляет — const FString SynthesizedDisplayName = FName::NameToDisplayString(BasicName.ToString(), false);
151     Возвращает (DisplayName.IsEmpty() || DisplayName.ToString().Equals(BasicName.ToString()) || DisplayName.ToString().Equals(SynthesizedDisplayName)) ? BasicName : FText::Format(LOCTEXT("StructDynamicDisplayNameFmt", "{0} ({1})"), BasicName, DisplayName)
156   Ветка default
157     Выходит из ближайшего цикла или switch — break;
160 Вызывает ensureMsgf(false, TEXT("FStructViewerNode::GetStructName called with invalid name type."))
161 Возвращает GetStructDisplayName()
```

<a id="sym-1107019"></a>

## FStructViewerNode::AddChild

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 164 · function

```
void FStructViewerNode::AddChild(const TSharedRef<FStructViewerNode> & InChild)
```

AST · строки 164–168

```
166 Записывает в InChild->ParentNode значение AsShared()
167 Вызывает ChildNodes.Add(InChild)
```

<a id="sym-1107020"></a>

## FStructViewerNode::AddUniqueChild

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 170 · function

```
void FStructViewerNode::AddUniqueChild(const TSharedRef<FStructViewerNode> & InChild)
```

AST · строки 170–181

```
172 Объявляет — const bool bAlreadyAChild = ChildNodes.ContainsByPredicate([&InChild](const TSharedPtr<FStructViewerNode>& InExistingChild) -> bool { return InExistingChild->GetStructPath() == InChild->GetStructPath(); });
177 Если (!bAlreadyAChild)
179   Вызывает AddChild(InChild)
```

<a id="sym-1107021"></a>

## FStructViewerNode::AddUniqueChild::__anon5bcc8b790202

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 173 · function

```
bool FStructViewerNode::AddUniqueChild::__anon5bcc8b790202(const TSharedPtr<FStructViewerNode>& InExistingChild)
```

Лямбда AST · строки 173–175

```
172 Захват лямбды — [&InChild]
174 Возвращает InExistingChild->GetStructPath() == InChild->GetStructPath()
```

<a id="sym-1107022"></a>

## FStructViewerNode::SortChildrenRecursive

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 183 · function

```
void FStructViewerNode::SortChildrenRecursive()
```

AST · строки 183–190

```
185 Вызывает SortChildren()
186 Перебор — for (const TSharedPtr<FStructViewerNode>& ChildNode : ChildNodes)
188   Вызывает ChildNode->SortChildrenRecursive()
```

<a id="sym-1107023"></a>

## FStructViewerNode::SortChildren

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 192 · function

```
void FStructViewerNode::SortChildren()
```

Передаёт управление SortNodes с аргументами ChildNodes, PropertyHandle. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает SortNodes(ChildNodes, PropertyHandle)
```

<a id="sym-1107024"></a>

## FStructViewerNode::SortPredicate

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 197 · function

```
bool FStructViewerNode::SortPredicate(const TSharedPtr<FStructViewerNode> & InA,const TSharedPtr<FStructViewerNode> & InB)
```

AST · строки 197–206

```
199 Вызывает check(InA.IsValid())
200 Вызывает check(InB.IsValid())
202 Объявляет — const FString& AString = InA->GetStructName();
203 Объявляет — const FString& BString = InB->GetStructName();
205 Возвращает AString < BString
```

<a id="sym-1107025"></a>

## FStructViewerNode::SortNodes

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 208 · function

```
void FStructViewerNode::SortNodes(TArray<TSharedPtr<FStructViewerNode>> & Nodes,const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST с фрагментами · строки 208–267

```
210 Если (PropertyHandle.IsValid())
212   Объявляет — static const FName SortFunctionMetaName = "SortFunction";
214   Объявляет — const FString& FunctionName = PropertyHandle->GetMetaData(SortFunctionMetaName);
216   Если (!FunctionName.IsEmpty())
218     Объявляет — const UFunction* Function = nullptr;
221     Если (UE::String::FindFirstChar(FunctionName, TEXT('.')) != INDEX_NONE)
223       Записывает в Function значение FindObject<UFunction>(nullptr, *FunctionName, EFindObjectFlags::ExactClass)
225     Иначе
227       Объявляет — TArray<UObject*> Containers;
228       Вызывает PropertyHandle->GetOuterObjects(Containers)
230       Перебор — for (const UObject* Container : Containers)
232         Записывает в Function значение Container ? Container->FindFunction(FName(FunctionName)) : nullptr
233         Если (Function)
235           Выходит из ближайшего цикла или switch — break;
240     Если (ensureMsgf(Function && Function->HasAnyFunctionFlags(EFunctionFlags::FUNC_Static), TEXT("Invalid SortFunction: %s"), *FunctionName))
242       Фрагмент с неоднозначным синтаксисом — DECLARE_DELEGATE_RetVal_TwoParams(bool, FStructViewerUserCompare, const UScriptStruct*, const UScriptStruct*)
242       Операция — ;
244       Объявляет — UObject* Container = Function->GetOuterUClass()->GetDefaultObject();
245       Объявляет — FStructViewerUserCompare CompareFunc = FStructViewerUserCompare::CreateUFunction(Container, Function->GetFName());
247       Вызывает Nodes.Sort([&CompareFunc](const TSharedPtr<FStructViewerNode>& InA, const TSharedPtr<FStructViewerNode>& InB) { check(InA.IsValid() && InB.IsValid()); const UScriptStruct* AStruct = InA->GetStruct(); const UScriptStruct* BStruct = InB->GetStruct(); if (AStruct && BStruct) { return CompareFunc.Execute(InA->GetStruct(), InB->GetStruct()); } return SortPredicate(InA, InB); })
261       Завершает вызов без значения
266 Вызывает Nodes.Sort(&SortPredicate)
```

<a id="sym-1107026"></a>

## FStructViewerNode::SortNodes::__anon5bcc8b790302

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 248 · function

```
FStructViewerNode::SortNodes::__anon5bcc8b790302(const TSharedPtr<FStructViewerNode>& InA, const TSharedPtr<FStructViewerNode>& InB)
```

Лямбда AST · строки 248–259

```
247 Захват лямбды — [&CompareFunc]
249 Вызывает check(InA.IsValid() && InB.IsValid())
251 Объявляет — const UScriptStruct* AStruct = InA->GetStruct();
252 Объявляет — const UScriptStruct* BStruct = InB->GetStruct();
253 Если (AStruct && BStruct)
255   Возвращает CompareFunc.Execute(InA->GetStruct(), InB->GetStruct())
258 Возвращает SortPredicate(InA, InB)
```

<a id="sym-1107027"></a>

## FStructViewerNode::IsRestricted

Source/Editor/StructViewer/Private/StructViewerNode.cpp, строка 269 · function

```
bool FStructViewerNode::IsRestricted() const
```

AST · строки 269–272

```
271 Возвращает PropertyHandle && PropertyHandle->IsRestricted(GetStructName())
```

<a id="sym-1107028"></a>

## FStructViewerNodeData::FStructViewerNodeData

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 25 · prototype

```
FStructViewerNodeData::FStructViewerNodeData()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107006)

Комментарий исходника

```
Create a dummy node
```

<a id="sym-1107029"></a>

## FStructViewerNodeData::FStructViewerNodeData

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 28 · prototype

```
FStructViewerNodeData::FStructViewerNodeData(const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107007)

Комментарий исходника

```
Create a node representing the given struct
```

<a id="sym-1107030"></a>

## FStructViewerNodeData::FStructViewerNodeData

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 31 · prototype

```
FStructViewerNodeData::FStructViewerNodeData(const FAssetData & InStructAsset)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107008)

Комментарий исходника

```
Create a node representing the given struct asset (may be unloaded)
```

<a id="sym-1107031"></a>

## FStructViewerNodeData::GetStructName

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 34 · function

```
const FString & FStructViewerNodeData::GetStructName() const
```

Границы Ctags · строки 34–37

```
36 Возвращает StructName
```

<a id="sym-1107032"></a>

## FStructViewerNodeData::GetStructDisplayName

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 40 · function

```
FText FStructViewerNodeData::GetStructDisplayName() const
```

AST · строки 40–43

```
42 Возвращает StructDisplayName
```

<a id="sym-1107033"></a>

## FStructViewerNodeData::GetStructPath

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 46 · function

```
FSoftObjectPath FStructViewerNodeData::GetStructPath() const
```

AST · строки 46–49

```
48 Возвращает StructPath
```

<a id="sym-1107034"></a>

## FStructViewerNodeData::GetParentStructPath

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 52 · function

```
FSoftObjectPath FStructViewerNodeData::GetParentStructPath() const
```

AST · строки 52–55

```
54 Возвращает ParentStructPath
```

<a id="sym-1107035"></a>

## FStructViewerNodeData::GetStruct

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 58 · prototype

```
const UScriptStruct * FStructViewerNodeData::GetStruct() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107009)

Комментарий исходника

```
Get the struct that we represent (for loaded struct assets, or native structs)
```

<a id="sym-1107036"></a>

## FStructViewerNodeData::GetStructAsset

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 61 · prototype

```
const UUserDefinedStruct * FStructViewerNodeData::GetStructAsset() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107010)

Комментарий исходника

```
Get the struct asset that we represent (for loaded struct assets)
```

<a id="sym-1107037"></a>

## FStructViewerNodeData::LoadStruct

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 67 · prototype

```
bool FStructViewerNodeData::LoadStruct() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107011)

Комментарий исходника

```
Trigger a load of the struct we represent.
@return True if the struct was loaded (or was already loaded), false otherwise.
```

<a id="sym-1107038"></a>

## FStructViewerNodeData::GetParentNode

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 70 · function

```
TSharedPtr<FStructViewerNodeData> FStructViewerNodeData::GetParentNode() const
```

Возвращает результат ParentNode.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает ParentNode.Pin()
```

<a id="sym-1107039"></a>

## FStructViewerNodeData::GetChildNodes

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 76 · function

```
const TArray<TSharedPtr<FStructViewerNodeData>> & FStructViewerNodeData::GetChildNodes() const
```

Границы Ctags · строки 76–79

```
78 Возвращает ChildNodes
```

<a id="sym-1107040"></a>

## FStructViewerNodeData::AddChild

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 82 · prototype

```
void FStructViewerNodeData::AddChild(const TSharedRef<FStructViewerNodeData> & InChild)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107012)

Комментарий исходника

```
Adds the specified child to this node
```

<a id="sym-1107041"></a>

## FStructViewerNodeData::AddUniqueChild

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 85 · prototype

```
void FStructViewerNodeData::AddUniqueChild(const TSharedRef<FStructViewerNodeData> & InChild)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107013)

Комментарий исходника

```
Adds the specified child to this node, only if a node representing the struct doesn't already exist as a child
```

<a id="sym-1107042"></a>

## FStructViewerNodeData::RemoveChild

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 88 · prototype

```
bool FStructViewerNodeData::RemoveChild(const FSoftObjectPath & InStructPath)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107015)

Комментарий исходника

```
Remove the child representing the given struct path (if present)
```

<a id="sym-1107043"></a>

## FStructViewerNode::FStructViewerNode

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 118 · prototype

```
FStructViewerNode::FStructViewerNode()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107016)

Комментарий исходника

```
Create a dummy node
```

<a id="sym-1107044"></a>

## FStructViewerNode::FStructViewerNode

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 121 · prototype

```
FStructViewerNode::FStructViewerNode(const TSharedRef<FStructViewerNodeData> & InData,const TSharedPtr<IPropertyHandle> & InPropertyHandle,const bool InPassedFilter)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107017)

Комментарий исходника

```
Create a node representing the given data
```

<a id="sym-1107045"></a>

## FStructViewerNode::GetStructName

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 124 · function

```
const FString & FStructViewerNode::GetStructName() const
```

Возвращает результат NodeData->GetStructName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 124–127

```
126 Возвращает NodeData->GetStructName()
```

<a id="sym-1107046"></a>

## FStructViewerNode::GetStructDisplayName

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 130 · function

```
FText FStructViewerNode::GetStructDisplayName() const
```

Возвращает результат NodeData->GetStructDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает NodeData->GetStructDisplayName()
```

<a id="sym-1107047"></a>

## FStructViewerNode::GetStructDisplayName

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 136 · prototype

```
FText FStructViewerNode::GetStructDisplayName(const EStructViewerNameTypeToDisplay InNameType) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107018)

Комментарий исходника

```
Get the display name of the struct we represent, built based on the given option
```

<a id="sym-1107048"></a>

## FStructViewerNode::GetStructPath

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 139 · function

```
FSoftObjectPath FStructViewerNode::GetStructPath() const
```

Возвращает результат NodeData->GetStructPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает NodeData->GetStructPath()
```

<a id="sym-1107049"></a>

## FStructViewerNode::GetParentStructPath

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 145 · function

```
FSoftObjectPath FStructViewerNode::GetParentStructPath() const
```

Возвращает результат NodeData->GetParentStructPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает NodeData->GetParentStructPath()
```

<a id="sym-1107050"></a>

## FStructViewerNode::GetStruct

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 151 · function

```
const UScriptStruct * FStructViewerNode::GetStruct() const
```

Возвращает результат NodeData->GetStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает NodeData->GetStruct()
```

<a id="sym-1107051"></a>

## FStructViewerNode::GetStructAsset

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 157 · function

```
const UUserDefinedStruct * FStructViewerNode::GetStructAsset() const
```

Возвращает результат NodeData->GetStructAsset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает NodeData->GetStructAsset()
```

<a id="sym-1107052"></a>

## FStructViewerNode::LoadStruct

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 166 · function

```
bool FStructViewerNode::LoadStruct() const
```

Возвращает результат NodeData->LoadStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает NodeData->LoadStruct()
```

<a id="sym-1107053"></a>

## FStructViewerNode::GetParentNode

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 172 · function

```
TSharedPtr<FStructViewerNode> FStructViewerNode::GetParentNode() const
```

Возвращает результат ParentNode.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает ParentNode.Pin()
```

<a id="sym-1107054"></a>

## FStructViewerNode::GetChildNodes

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 178 · function

```
const TArray<TSharedPtr<FStructViewerNode>> & FStructViewerNode::GetChildNodes() const
```

Границы Ctags · строки 178–181

```
180 Возвращает ChildNodes
```

<a id="sym-1107055"></a>

## FStructViewerNode::AddChild

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 184 · prototype

```
void FStructViewerNode::AddChild(const TSharedRef<FStructViewerNode> & InChild)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107019)

Комментарий исходника

```
Adds the specified child to this node
```

<a id="sym-1107056"></a>

## FStructViewerNode::AddUniqueChild

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 187 · prototype

```
void FStructViewerNode::AddUniqueChild(const TSharedRef<FStructViewerNode> & InChild)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107020)

Комментарий исходника

```
Adds the specified child to this node, only if a node representing the struct doesn't already exist as a child
```

<a id="sym-1107057"></a>

## FStructViewerNode::SortChildren

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 190 · prototype

```
void FStructViewerNode::SortChildren()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107023)

Комментарий исходника

```
Sort the child nodes based on FStructViewerNode::SortPredicate
```

<a id="sym-1107058"></a>

## FStructViewerNode::SortChildrenRecursive

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 193 · prototype

```
void FStructViewerNode::SortChildrenRecursive()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107022)

Комментарий исходника

```
Sort the child nodes recursively based on FStructViewerNode::SortPredicate
```

<a id="sym-1107059"></a>

## FStructViewerNode::SortPredicate

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 196 · prototype

```
bool FStructViewerNode::SortPredicate(const TSharedPtr<FStructViewerNode> & InA,const TSharedPtr<FStructViewerNode> & InB)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107024)

Комментарий исходника

```
Predicate function that can be used to sort instances by struct name
```

<a id="sym-1107060"></a>

## FStructViewerNode::SortNodes

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 199 · prototype

```
void FStructViewerNode::SortNodes(TArray<TSharedPtr<FStructViewerNode>> & Nodes,const TSharedPtr<IPropertyHandle> & PropertyHandle={ })
```

[Разбор связанной реализации](symbols-1108.md#sym-1107025)

Комментарий исходника

```
Sorts the array of nodes either by a custom sort function, or by using the default one (::SortPredicate)
```

<a id="sym-1107061"></a>

## FStructViewerNode::IsRestricted

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 202 · prototype

```
bool FStructViewerNode::IsRestricted() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107027)

Комментарий исходника

```
Check whether this struct is restricted for the specific context
```

<a id="sym-1107062"></a>

## FStructViewerNode::GetPropertyHandle

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 205 · function

```
const TSharedPtr<IPropertyHandle> & FStructViewerNode::GetPropertyHandle() const
```

Границы Ctags · строки 205–208

```
207 Возвращает PropertyHandle
```

<a id="sym-1107063"></a>

## FStructViewerNode::PassedFilter

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 211 · function

```
bool FStructViewerNode::PassedFilter() const
```

AST · строки 211–214

```
213 Возвращает bPassedFilter
```

<a id="sym-1107064"></a>

## FStructViewerNode::PassedFilter

Source/Editor/StructViewer/Private/StructViewerNode.h, строка 217 · function

```
void FStructViewerNode::PassedFilter(const bool InPassedFilter)
```

Выполняет присваивание bPassedFilter из InPassedFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 217–220

```
219 Записывает в bPassedFilter значение InPassedFilter
```

<a id="sym-1107065"></a>

## UStructViewerProjectSettings::UStructViewerProjectSettings

Source/Editor/StructViewer/Private/StructViewerProjectSettings.cpp, строка 7 · function

```
UStructViewerProjectSettings::UStructViewerProjectSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — :Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1107066"></a>

## IStructViewerFilter::~IStructViewerFilter

Source/Editor/StructViewer/Public/StructViewerFilter.h, строка 14 · prototype

```
IStructViewerFilter::~IStructViewerFilter()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1107067"></a>

## IStructViewerFilter::IsStructAllowed

Source/Editor/StructViewer/Public/StructViewerFilter.h, строка 23 · prototype

```
bool IStructViewerFilter::IsStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const UScriptStruct * InStruct,TSharedRef<class FStructViewerFilterFuncs> InFilterFuncs)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1107068"></a>

## IStructViewerFilter::IsUnloadedStructAllowed

Source/Editor/StructViewer/Public/StructViewerFilter.h, строка 32 · prototype

```
bool IStructViewerFilter::IsUnloadedStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const FSoftObjectPath & InStructPath,TSharedRef<class FStructViewerFilterFuncs> InFilterFuncs)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1107069"></a>

## FStructViewerFilterFuncs::~FStructViewerFilterFuncs

Source/Editor/StructViewer/Public/StructViewerFilter.h, строка 44 · prototype

```
FStructViewerFilterFuncs::~FStructViewerFilterFuncs()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1107070"></a>

## FStructViewerFilterFuncs::IfInChildOfStructsSet

Source/Editor/StructViewer/Public/StructViewerFilter.h, строка 54 · prototype

```
UE_API EStructFilterReturn FStructViewerFilterFuncs::IfInChildOfStructsSet(TSet<const UScriptStruct * > & InSet,const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106858)

Комментарий исходника

```
Checks if the given struct is a child-of any of the structs in a set.

@param InSet				The set to test against.
@param InStruct			The struct to test against.

@return					EFilterReturn::Passed if it is a child-of a struct in the set, EFilterReturn::Failed if it is not, EFilterReturn::NoItems if the set is empty.
```

<a id="sym-1107071"></a>

## FStructViewerFilterFuncs::IfMatchesAllInChildOfStructsSet

Source/Editor/StructViewer/Public/StructViewerFilter.h, строка 64 · prototype

```
UE_API EStructFilterReturn FStructViewerFilterFuncs::IfMatchesAllInChildOfStructsSet(TSet<const UScriptStruct * > & InSet,const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106859)

Комментарий исходника

```
Checks if the given struct is a child-of ALL of the classes in a set.

@param InSet				The set to test against.
@param InStruct			The struct to test against.

@return					EFilterReturn::Passed if it is a child-of ALL the structs in the set, EFilterReturn::Failed if it is not, EFilterReturn::NoItems if the set is empty.
```

<a id="sym-1107072"></a>

## FStructViewerFilterFuncs::IfInStructsSet

Source/Editor/StructViewer/Public/StructViewerFilter.h, строка 74 · prototype

```
UE_API EStructFilterReturn FStructViewerFilterFuncs::IfInStructsSet(TSet<const UScriptStruct * > & InSet,const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-1107.md#sym-1106860)

Комментарий исходника

```
Checks if the struct is in the structs set.

@param InSet				The set to test against.
@param InStruct			The struct to test against.

@return					EFilterReturn::Passed if the struct is in the structs set, EFilterReturn::Failed if it is not, EFilterReturn::NoItems if the set is empty.
```

<a id="sym-1107073"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/StructViewer/Public/StructViewerModule.h, строка 18 · prototype

```
DECLARE_DELEGATE_OneParam(FOnStructPicked,const UScriptStruct *)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStructPicked,const UScriptStruct *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1107074"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/StructViewer/Public/StructViewerModule.h, строка 20 · prototype

```
DECLARE_DELEGATE_OneParam(FOnStructPickerOpened,const UScriptStruct *)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStructPickerOpened,const UScriptStruct *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1107075"></a>

## FStructViewerInitializationOptions::FStructViewerInitializationOptions

Source/Editor/StructViewer/Public/StructViewerModule.h, строка 106 · function

```
FStructViewerInitializationOptions::FStructViewerInitializationOptions()
```

AST · строки 106–118

```
107 Инициализирует — : Mode(EStructViewerMode::StructPicker) , DisplayMode(EStructViewerDisplayMode::DefaultView) , bShowUnloadedStructs(true) , bShowNoneOption(false) , bExpandRootNodes(true) , bEnableStructDynamicLoading(true) , NameTypeToDisplay(EStructViewerNameTypeToDisplay::StructName) , bAllowViewOptions(true) , bShowBackgroundBorder(true) , SelectedStruct(nullptr)
117 Пустое тело функции.
```

<a id="sym-1107076"></a>

## FStructViewerModule::StartupModule

Source/Editor/StructViewer/Public/StructViewerModule.h, строка 130 · prototype

```
void FStructViewerModule::StartupModule()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107003)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1107077"></a>

## FStructViewerModule::ShutdownModule

Source/Editor/StructViewer/Public/StructViewerModule.h, строка 135 · prototype

```
void FStructViewerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107004)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1107078"></a>

## FStructViewerModule::CreateStructViewer

Source/Editor/StructViewer/Public/StructViewerModule.h, строка 145 · prototype

```
TSharedRef<class SWidget> FStructViewerModule::CreateStructViewer(const FStructViewerInitializationOptions & InitOptions,const FOnStructPicked & OnStructPickedDelegate)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107005)

Комментарий исходника

```
Creates a struct viewer widget

@param	InitOptions						Programmer-driven configuration for this widget instance
@param	OnStructPickedDelegate			Optional callback when a struct is selected in 'struct picking' mode

@return	New struct viewer widget
```

<a id="sym-1107079"></a>

## FSubobjectData::FSubobjectData

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 33 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS PRAGMA_ENABLE_DEPRECATION_WARNINGS FSubobjectData::FSubobjectData()
```

AST · строки 33–40

```
34 Инициализирует — : WeakObjectPtr(nullptr) , ParentObjectHandle(FSubobjectDataHandle::InvalidHandle) , SCSNodePtr(nullptr)
37 Пустое тело функции.
```

<a id="sym-1107080"></a>

## FSubobjectData::FSubobjectData

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 42 · function

```
FSubobjectData::FSubobjectData(UObject * ContextObject,const FSubobjectDataHandle & InParentHandle,const bool bInIsInheritedSCS)
```

AST · строки 42–46

```
43 Инициализирует — : ParentObjectHandle(InParentHandle)
45 Вызывает Initialize(ContextObject, InParentHandle, bInIsInheritedSCS)
```

<a id="sym-1107081"></a>

## FSubobjectData::Initialize

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 48 · function

```
void FSubobjectData::Initialize(UObject * ContextObject,const FSubobjectDataHandle & InParentHandle,const bool bInIsInheritedSCS)
```

AST · строки 48–89

```
50 Записывает в WeakObjectPtr значение ContextObject
51 Записывает в ParentObjectHandle значение InParentHandle.GetSharedDataPtr()
52 Записывает в SCSNodePtr значение nullptr
54 Объявляет — FSubobjectDataSubsystemContextData_SingleUObjectContextObject SingleUObject(ContextObject);
55 Вызывает ContextData.InitializeAsScriptStruct(FSubobjectDataSubsystemContextData_SingleUObjectContextObject::StaticStruct(), reinterpret_cast<const uint8*>(&SingleUObject))
58 Если (USCS_Node* SCS = Cast<USCS_Node>(ContextObject))
60   Если (SCS->ComponentTemplate && SCS->ComponentTemplate->IsA<UChildActorComponent>())
62     Записывает в bIsChildActor значение true
65 Иначе
65   Если (ContextObject && ContextObject->IsA<UChildActorComponent>())
67     Записывает в bIsChildActor значение true
70 Если (UActorComponent* Component = Cast<UActorComponent>(ContextObject))
73   Если (bInIsInheritedSCS || Component->CreationMethod != EComponentCreationMethod::Instance)
75     Записывает в bIsInheritedSubobject значение true
78 Иначе
78   Если (USCS_Node* SCS = Cast<USCS_Node>(ContextObject))
80     Если (UActorComponent* Comp = SCS->ComponentTemplate)
82       Записывает в bIsInheritedSubobject значение (Comp->CreationMethod != EComponentCreationMethod::Instance)
86 Записывает в bIsInheritedSCS значение bInIsInheritedSCS && bIsInheritedSubobject
88 Вызывает AttemptToSetSCSNode()
```

<a id="sym-1107082"></a>

## FSubobjectData::Initialize

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 91 · function

```
void FSubobjectData::Initialize(TInstancedStruct<FSubobjectDataSubsystemContextDataBase> InContextData,const FSubobjectDataHandle & ParentHandle)
```

AST · строки 91–105

```
94 Если (ContextData.IsValid())
96   Завершает вызов без значения
99 Записывает в ContextData значение MoveTemp(InContextData)
100 Записывает в ParentObjectHandle значение ParentHandle
101 Если (ParentHandle.IsValid())
103   Вызывает ParentHandle.GetData()->AddChildHandleOnly(GetHandle())
```

<a id="sym-1107083"></a>

## FSubobjectData::CanEdit

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 107 · function

```
bool FSubobjectData::CanEdit() const
```

AST · строки 107–147

```
109 Вызывает REDIRECT_TO_ADAPTER(CanEdit)
111 Если (bIsInheritedSubobject)
113   Если (IsComponent())
115     Если (IsInstancedInheritedComponent())
117       Объявляет — const UActorComponent* Template = GetComponentTemplate();
118       Возвращает (Template ? Template->IsEditableWhenInherited() : false)
120     Иначе
120       Если (!IsNativeComponent())
122         Объявляет — USCS_Node* SCS_Node = GetSCSNode();
123         Возвращает (SCS_Node != nullptr)
125       Иначе
125         Если (const UActorComponent* ComponentTemplate = GetComponentTemplate())
127           Возвращает FComponentEditorUtils::GetPropertyForEditableNativeComponent(ComponentTemplate) != nullptr
133 Если (const AActor* ActorContext = GetObject<AActor>())
135   Возвращает true
139 Иначе
139   Если (const UActorComponent* Component = GetComponentTemplate())
141     Если (Component->CreationMethod == EComponentCreationMethod::Instance)
143       Возвращает true
146 Возвращает false
```

<a id="sym-1107084"></a>

## FSubobjectData::CanDelete

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 149 · function

```
bool FSubobjectData::CanDelete() const
```

AST · строки 149–192

```
151 Вызывает REDIRECT_TO_ADAPTER(CanDelete)
153 Если (bIsInheritedSubobject)
155   Если (IsInheritedComponent() || (IsDefaultSceneRoot() && SceneRootHasDefaultName()) || (GetSCSNode() != nullptr && IsInstancedInheritedComponent()) || IsChildActorSubtreeObject())
157     Возвращает false
160   Возвращает true
164 Если (const UActorComponent* ComponentTemplate = GetComponentTemplate())
167   Если (IsInheritedComponent() || IsChildActor())
169     Возвращает false
173   Иначе
173     Если (IsDefaultSceneRoot())
175       Если (const AActor* Actor = ComponentTemplate->GetOwner())
177         Возвращает Actor->GetClass()->IsNative()
181       Возвращает false
183     Иначе
186       Возвращает IsInstancedComponent()
191 Возвращает false
```

<a id="sym-1107085"></a>

## FSubobjectData::CanDuplicate

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 194 · function

```
bool FSubobjectData::CanDuplicate() const
```

AST · строки 194–199

```
196 Вызывает REDIRECT_TO_ADAPTER(CanDuplicate)
198 Возвращает CanCopy()
```

<a id="sym-1107086"></a>

## FSubobjectData::CanCopy

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 201 · function

```
bool FSubobjectData::CanCopy() const
```

AST · строки 201–211

```
203 Вызывает REDIRECT_TO_ADAPTER(CanCopy)
205 Если (IsInstancedInheritedComponent())
207   Возвращает FComponentEditorUtils::CanCopyComponent(GetComponentTemplate()) && !SceneRootHasDefaultName()
210 Возвращает FComponentEditorUtils::CanCopyComponent(GetComponentTemplate())
```

<a id="sym-1107087"></a>

## FSubobjectData::CanReparent

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 213 · function

```
bool FSubobjectData::CanReparent() const
```

AST · строки 213–228

```
215 Вызывает REDIRECT_TO_ADAPTER(CanReparent)
217 Если (IsComponent())
219   Если (GetSCSNode() != nullptr)
221     Возвращает !IsInstancedInheritedComponent() && !IsInheritedComponent()
224   Возвращает !IsInheritedComponent() && !IsDefaultSceneRoot() && IsSceneComponent()
227 Возвращает false
```

<a id="sym-1107088"></a>

## FSubobjectData::CanRename

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 230 · function

```
bool FSubobjectData::CanRename() const
```

AST · строки 230–254

```
232 Вызывает REDIRECT_TO_ADAPTER(CanRename)
234 Если (!IsValid())
236   Возвращает false
241 Если (IsActor())
243   Возвращает IsInstancedActor() && !IsChildActor()
248 Если (GetSCSNode() != nullptr && !IsInheritedSCSNode())
250   Возвращает !IsInstancedInheritedComponent() && !SceneRootHasDefaultName()
253 Возвращает !IsInheritedComponent() && !IsDefaultSceneRoot() && !IsChildActorSubtreeObject()
```

<a id="sym-1107089"></a>

## FSubobjectData::GetObjectForBlueprint

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 256 · function

```
const UObject * FSubobjectData::GetObjectForBlueprint(UBlueprint * Blueprint) const
```

AST · строки 256–290

```
258 Вызывает REDIRECT_TO_ADAPTER(GetObjectForBlueprint, Blueprint)
260 Объявляет — const bool bCanEdit = CanEdit();
262 Если (IsComponent() && bCanEdit && !IsNativeComponent() && IsInheritedSCSNode())
264   Объявляет — UActorComponent* OverriddenComponent = nullptr;
265   Объявляет — FComponentKey Key(GetSCSNode());
267   Объявляет — const bool bBlueprintCanOverrideComponentFromKey = Key.IsValid() && Blueprint && Blueprint->ParentClass && Blueprint->ParentClass->IsChildOf(Key.GetComponentOwner());
272   Если (bBlueprintCanOverrideComponentFromKey)
274     Объявляет — const bool bCreateIfNecessary = true;
275     Объявляет — UInheritableComponentHandler* InheritableComponentHandler = Blueprint->GetInheritableComponentHandler(bCreateIfNecessary);
276     Если (InheritableComponentHandler)
278       Записывает в OverriddenComponent значение InheritableComponentHandler->GetOverridenComponentTemplate(Key)
279       Если (!OverriddenComponent && bCreateIfNecessary)
281         Записывает в OverriddenComponent значение InheritableComponentHandler->CreateOverridenComponentTemplate(Key)
285   Возвращает OverriddenComponent
289 Возвращает bCanEdit ? WeakObjectPtr.Get() : nullptr
```

<a id="sym-1107090"></a>

## FSubobjectData::IsInstancedComponent

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 292 · function

```
bool FSubobjectData::IsInstancedComponent() const
```

AST · строки 292–299

```
294 Вызывает REDIRECT_TO_ADAPTER(IsInstancedComponent)
297 Объявляет — const UActorComponent* Component = GetComponentTemplate();
298 Возвращает Component && !Component->IsTemplate()
```

<a id="sym-1107091"></a>

## FSubobjectData::FindMutableComponentInstanceInActor

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 301 · function

```
UActorComponent * FSubobjectData::FindMutableComponentInstanceInActor(const AActor * InActor) const
```

AST · строки 301–352

```
303 Вызывает REDIRECT_TO_ADAPTER(FindMutableComponentInstanceInActor, InActor)
305 Объявляет — const USCS_Node* SCS_Node = GetSCSNode();
306 Объявляет — const UActorComponent* ComponentTemplate = GetComponentTemplate();
308 Объявляет — UActorComponent* ComponentInstance = nullptr;
309 Если (InActor)
311   Если (SCS_Node)
313     Объявляет — FName VariableName = SCS_Node->GetVariableName();
314     Если (VariableName != NAME_None)
316       Объявляет — UWorld* World = InActor->GetWorld();
317       Объявляет — FObjectPropertyBase* Property = FindFProperty<FObjectPropertyBase>(InActor->GetClass(), VariableName);
318       Если (Property != nullptr)
321         Записывает в ComponentInstance значение Cast<UActorComponent>(Property->GetObjectPropertyValue_InContainer(InActor))
323       Иначе
323         Если (World != nullptr && World->WorldType == EWorldType::EditorPreview)
326           Записывает в ComponentInstance значение SCS_Node->EditorComponentInstance.Get()
330   Иначе
330     Если (ComponentTemplate)
332       Объявляет — TInlineComponentArray<UActorComponent*> Components;
333       Вызывает InActor->GetComponents(Components)
334       Записывает в ComponentInstance значение FComponentEditorUtils::FindMatchingComponent(ComponentTemplate, Components)
337   Если (!ComponentInstance && SCS_Node)
339     Объявляет — TInlineComponentArray<UActorComponent*> Components;
340     Вызывает InActor->GetComponents(Components)
342     Объявляет — UActorComponent** MatchingArchetype = Components.FindByPredicate([SCS_Node](const UActorComponent* A) { return A && A->GetArchetype() == SCS_Node->ComponentTemplate; });
347     Записывает в ComponentInstance значение MatchingArchetype ? *MatchingArchetype : nullptr
351 Возвращает ComponentInstance
```

<a id="sym-1107092"></a>

## FSubobjectData::FindMutableComponentInstanceInActor::__anon8b82d90c0102

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 343 · function

```
FSubobjectData::FindMutableComponentInstanceInActor::__anon8b82d90c0102(const UActorComponent* A)
```

Лямбда AST · строки 343–345

```
342 Захват лямбды — [SCS_Node]
344 Возвращает A && A->GetArchetype() == SCS_Node->ComponentTemplate
```

<a id="sym-1107093"></a>

## FSubobjectData::GetBlueprint

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 354 · function

```
UBlueprint * FSubobjectData::GetBlueprint() const
```

AST · строки 354–388

```
356 Вызывает REDIRECT_TO_ADAPTER(GetBlueprint)
359 Если (UBlueprint* BP = Cast<UBlueprint>(WeakObjectPtr.Get()))
361   Возвращает BP
364 Иначе
364   Если (const AActor* DefaultActor = GetObject<AActor>())
366     Возвращает UBlueprint::GetBlueprintFromClass(DefaultActor->GetClass())
369   Иначе
369     Если (IsComponent())
371       Если (const USCS_Node* SCS_Node = GetSCSNode())
373         Если (const USimpleConstructionScript* SCS = SCS_Node->GetSCS())
375           Возвращает SCS->GetBlueprint()
378       Иначе
378         Если (const UActorComponent* ActorComponent = GetComponentTemplate())
380           Если (const AActor* Actor = ActorComponent->GetOwner())
382             Возвращает UBlueprint::GetBlueprintFromClass(Actor->GetClass())
387 Возвращает nullptr
```

<a id="sym-1107094"></a>

## FSubobjectData::GetBlueprintBeingEdited

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 390 · function

```
UBlueprint * FSubobjectData::GetBlueprintBeingEdited() const
```

AST · строки 390–427

```
392 Вызывает REDIRECT_TO_ADAPTER(GetBlueprintBeingEdited)
394 Объявляет — UObject* Object = WeakObjectPtr.Get();
395 Если (!Object)
397   Возвращает nullptr
400 Если (UBlueprint* BP = Cast<UBlueprint>(Object))
402   Возвращает BP
404 Иначе
407   Объявляет — FSubobjectDataHandle RootHandle = GetRootSubobject();
408   Если (const FSubobjectData* RootData = RootHandle.GetData())
410     Объявляет — UObject* Obj = RootData->WeakObjectPtr.Get();
411     Если (Obj && Obj->HasAnyFlags(RF_ClassDefaultObject))
413       Возвращает Cast<UBlueprint>(Obj->GetClass()->ClassGeneratedBy)
415     Иначе
415       Если (const UBlueprintGeneratedClass* BPGC = Cast<UBlueprintGeneratedClass>(Obj))
417         Возвращает Cast<UBlueprint>(BPGC->ClassGeneratedBy)
419       Иначе
421         Возвращает Cast<UBlueprint>(Obj)
426 Возвращает nullptr
```

<a id="sym-1107095"></a>

## FSubobjectData::GetDisplayString

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 429 · function

```
FString FSubobjectData::GetDisplayString(bool bShowNativeComponentNames) const
```

AST · строки 429–503

```
431 Вызывает REDIRECT_TO_ADAPTER(GetDisplayString, bShowNativeComponentNames)
433 Объявляет — FName VariableName = GetVariableName();
435 Объявляет — const UActorComponent* ComponentTemplate = GetComponentTemplate();
437 Объявляет — UBlueprint* Blueprint = GetBlueprint();
438 Объявляет — UClass* VariableOwner = (Blueprint != nullptr) ? *Blueprint->SkeletonGeneratedClass : nullptr;
439 Объявляет — FProperty* VariableProperty = FindFProperty<FProperty>(VariableOwner, VariableName);
441 Объявляет — bool const bHasValidVarName = (VariableName != NAME_None);
442 Объявляет — bool const bIsArrayVariable = bHasValidVarName && (VariableOwner != nullptr) && VariableProperty && VariableProperty->IsA<FArrayProperty>();
446 Если (ComponentTemplate && bHasValidVarName && !bIsArrayVariable)
448   Объявляет — const bool bIsNative = IsNativeComponent();
449   Объявляет — const bool bIsInherited = IsInheritedComponent();
450   Объявляет — const bool bIsInstance = IsInstancedComponent();
451   Объявляет — const bool bIsBlueprintInstanceInherited = bIsInherited && bIsInstance;
454   Если ((bIsNative || bIsInherited) && bShowNativeComponentNames)
456     Объявляет — FStringFormatNamedArguments Args;
457     Вызывает Args.Add(TEXT("VarName"), VariableProperty && VariableProperty->IsNative() ? VariableProperty->GetDisplayNameText().ToString() : VariableName.ToString())
458     Объявляет — FString CompName = TEXT(" (") + ComponentTemplate->GetName() + TEXT(")");
459     Вызывает Args.Add(TEXT("CompName"), bIsNative ? CompName : TEXT(""))
460     Возвращает FString::Format(TEXT("{VarName}{CompName}"), Args)
462   Иначе
464     Возвращает VariableName.ToString()
467 Иначе
467   Если (ComponentTemplate != nullptr)
469     Возвращает ComponentTemplate->GetFName().ToString()
471   Иначе
471     Если (const AActor* DefaultActor = GetObject<AActor>())
473       Объявляет — FString Name;
474       Если (Blueprint != nullptr && !IsInstancedActor())
476         Вызывает Blueprint->GetName(Name)
478       Иначе
480         Записывает в Name значение DefaultActor->GetActorLabel()
483       Объявляет — FStringFormatNamedArguments Args;
484       Вызывает Args.Add(TEXT("ActorName"), Name)
485       Возвращает FString::Format(TEXT("{ActorName}"), Args)
488     Иначе
488       Если (const UObject* Context = GetObject())
490         Объявляет — FString Name;
491         Вызывает Context->GetName(Name)
493         Возвращает Name
496       Иначе
498         Объявляет — FString UnnamedString = LOCTEXT("UnnamedToolTip", "Unnamed").ToString();
499         Объявляет — FString NativeString = IsNativeComponent() ? LOCTEXT("NativeToolTip", "Native ").ToString() : TEXT("");
501         Возвращает FString::Printf(TEXT("[%s %s]"), *UnnamedString, *NativeString)
```

<a id="sym-1107096"></a>

## FSubobjectData::GetDragDropDisplayText

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 505 · function

```
FText FSubobjectData::GetDragDropDisplayText() const
```

AST · строки 505–510

```
507 Вызывает REDIRECT_TO_ADAPTER(GetDragDropDisplayText)
509 Возвращает FText::FromString(GetDisplayString())
```

<a id="sym-1107097"></a>

## FSubobjectData::GetDisplayNameContextModifiers

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 512 · function

```
FText FSubobjectData::GetDisplayNameContextModifiers(bool bShowNativeComponentNames) const
```

AST · строки 512–571

```
514 Вызывает REDIRECT_TO_ADAPTER(GetDisplayNameContextModifiers, bShowNativeComponentNames)
516 Если (IsActor())
518   Если (IsChildActor())
520     Возвращает LOCTEXT("ActorContext_ChildActor", "(Child Actor)")
522   Иначе
524     Если (const AActor* DefaultActor = GetObject<AActor>())
526       Если (const UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(DefaultActor->GetClass()))
528         Возвращает LOCTEXT("ActorContext_self", "(Self)")
530       Иначе
532         Возвращает LOCTEXT("ActorContext_Instance", "(Instance)")
537 Иначе
537   Если (const UActorComponent* Template = GetComponentTemplate())
539     Объявляет — FName VariableName = GetVariableName();
540     Объявляет — UBlueprint* Blueprint = GetBlueprint();
541     Объявляет — UClass* VariableOwner = (Blueprint != nullptr) ? *Blueprint->SkeletonGeneratedClass : nullptr;
542     Объявляет — FProperty* VariableProperty = FindFProperty<FProperty>(VariableOwner, VariableName);
544     Объявляет — bool const bHasValidVarName = (VariableName != NAME_None);
545     Объявляет — bool const bIsArrayVariable = bHasValidVarName && (VariableOwner != nullptr) && VariableProperty && VariableProperty->IsA<FArrayProperty>();
546     Объявляет — const bool bIsBlueprintInstanceInherited = GetSCSNode() != nullptr && IsInstancedInheritedComponent();
548     Если (bIsBlueprintInstanceInherited)
550       Объявляет — FStringFormatNamedArguments Args;
551       Вызывает Args.Add(TEXT("InheritedText"), TEXT("(Inherited)"))
552       Возвращает FText::FromString(FString::Format(TEXT("{InheritedText}"), Args))
556     Если (bHasValidVarName && !bIsArrayVariable)
558       Объявляет — const bool bIsNative = IsNativeComponent();
559       Объявляет — const bool bIsInherited = IsInheritedSCSNode();
561       Если ((bIsNative || bIsInherited || bIsBlueprintInstanceInherited) && bShowNativeComponentNames)
563         Объявляет — FStringFormatNamedArguments Args;
564         Вызывает Args.Add(TEXT("InheritedText"), TEXT("(Inherited)"))
565         Возвращает FText::FromString(FString::Format(TEXT("{InheritedText}"), Args))
570 Возвращает FText::GetEmpty()
```

<a id="sym-1107098"></a>

## FSubobjectData::GetDisplayName

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 573 · function

```
FText FSubobjectData::GetDisplayName() const
```

AST · строки 573–607

```
575 Вызывает REDIRECT_TO_ADAPTER(GetDisplayName)
577 Если (bIsChildActor)
579   Если (const UChildActorComponent* CAC = GetObject<UChildActorComponent>())
581     Возвращает CAC->GetClass()->GetDisplayNameText()
584 Если (const AActor* DefaultActor = GetObject<AActor>())
586   Объявляет — FString Name;
587   Объявляет — UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(DefaultActor->GetClass());
588   Если (Blueprint != nullptr && !IsInstancedActor())
590     Вызывает Blueprint->GetName(Name)
592   Иначе
594     Записывает в Name значение DefaultActor->GetActorLabel()
596   Возвращает FText::FromString(Name)
598 Иначе
598   Если (const UObject* Context = GetObject())
600     Объявляет — FString Name;
601     Вызывает Context->GetName(Name)
603     Возвращает FText::FromString(Name)
606 Возвращает LOCTEXT("GetDisplayNameNotOverridden", "Unknown Subobject")
```

<a id="sym-1107099"></a>

## FSubobjectData::GetVariableName

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 609 · function

```
FName FSubobjectData::GetVariableName() const
```

AST · строки 609–630

```
611 Вызывает REDIRECT_TO_ADAPTER(GetVariableName)
613 Объявляет — FName VariableName = NAME_None;
615 Объявляет — const USCS_Node* SCS_Node = GetSCSNode();
616 Объявляет — const UActorComponent* ComponentTemplate = GetComponentTemplate();
618 Если (SCS_Node != nullptr)
621   Записывает в VariableName значение SCS_Node->GetVariableName()
623 Иначе
623   Если (ComponentTemplate != nullptr)
626     Записывает в VariableName значение FComponentEditorUtils::FindVariableNameGivenComponentInstance(ComponentTemplate)
629 Возвращает VariableName
```

<a id="sym-1107100"></a>

## FSubobjectData::GetSocketName

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 632 · function

```
FText FSubobjectData::GetSocketName() const
```

AST · строки 632–641

```
634 Вызывает REDIRECT_TO_ADAPTER(GetSocketName)
636 Если (USCS_Node* SCSNode = GetSCSNode())
638   Возвращает FText::FromName(SCSNode->AttachToName)
640 Возвращает FText::GetEmpty()
```

<a id="sym-1107101"></a>

## FSubobjectData::GetSocketFName

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 643 · function

```
FName FSubobjectData::GetSocketFName() const
```

AST · строки 643–652

```
645 Вызывает REDIRECT_TO_ADAPTER(GetSocketFName)
647 Если (USCS_Node* SCSNode = GetSCSNode())
649   Возвращает SCSNode->AttachToName
651 Возвращает NAME_None
```

<a id="sym-1107102"></a>

## FSubobjectData::HasValidSocket

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 654 · function

```
bool FSubobjectData::HasValidSocket() const
```

AST · строки 654–659

```
656 Вызывает REDIRECT_TO_ADAPTER(HasValidSocket)
658 Возвращает GetSCSNode() != nullptr
```

<a id="sym-1107103"></a>

## FSubobjectData::SetSocketName

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 661 · function

```
void FSubobjectData::SetSocketName(FName InNewName)
```

AST · строки 661–669

```
663 Вызывает REDIRECT_TO_ADAPTER(SetSocketName, InNewName)
665 Если (USCS_Node* SCS = GetSCSNode())
667   Записывает в SCS->AttachToName значение InNewName
```

<a id="sym-1107104"></a>

## FSubobjectData::SetupAttachment

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 671 · function

```
void FSubobjectData::SetupAttachment(FName SocketName,const FSubobjectDataHandle & AttachParentHandle)
```

AST · строки 671–692

```
673 Вызывает REDIRECT_TO_ADAPTER(SetupAttachment, SocketName, AttachParentHandle)
675 Объявляет — USceneComponent* SceneComponentTemplate = Cast<USceneComponent>(GetMutableComponentTemplate());
676 Если (!SceneComponentTemplate)
678   Завершает вызов без значения
681 Объявляет — FSubobjectData* AttachParentData = AttachParentHandle.GetData();
682 Объявляет — USceneComponent* AttachParent = AttachParentData ? Cast<USceneComponent>(AttachParentData->GetMutableComponentTemplate()) : SceneComponentTemplate->GetAttachParent();
686 Вызывает SceneComponentTemplate->SetupAttachment(AttachParent, NAME_None)
687 Если (USCS_Node* SCS_Node = GetSCSNode())
689   Вызывает SCS_Node->Modify()
690   Записывает в SCS_Node->AttachToName значение NAME_None
```

<a id="sym-1107105"></a>

## FSubobjectData::GetRootSubobject

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 694 · function

```
FSubobjectDataHandle FSubobjectData::GetRootSubobject() const
```

AST · строки 694–703

```
696 Объявляет — FSubobjectDataHandle Current = ParentObjectHandle;
697 Цикл с условием — while(Current.IsValid() && Current.GetSharedDataPtr()->HasParent())
699   Записывает в Current значение Current.GetSharedDataPtr()->GetParentHandle()
702 Возвращает Current
```

<a id="sym-1107106"></a>

## FSubobjectData::HasChild

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 705 · function

```
bool FSubobjectData::HasChild(const FSubobjectDataHandle & InChildHandle) const
```

AST · строки 705–715

```
707 Перебор — for(const FSubobjectDataHandle& MyChildHandle : ChildrenHandles)
709   Если (MyChildHandle == InChildHandle)
711     Возвращает true
714 Возвращает false
```

<a id="sym-1107107"></a>

## FSubobjectData::FindChild

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 717 · function

```
FSubobjectDataHandle FSubobjectData::FindChild(const FSubobjectDataHandle & InChildHandle) const
```

AST · строки 717–728

```
719 Перебор — for(const FSubobjectDataHandle& MyChildHandle : ChildrenHandles)
721   Если (MyChildHandle == InChildHandle)
723     Возвращает MyChildHandle
727 Возвращает FSubobjectDataHandle::InvalidHandle
```

<a id="sym-1107108"></a>

## FSubobjectData::FindChildByObject

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 730 · function

```
FSubobjectDataHandle FSubobjectData::FindChildByObject(UObject * ContextObject) const
```

AST с фрагментами · строки 730–751

```
732 Вызывает REDIRECT_TO_ADAPTER(FindChildByObject, ContextObject)
734 Если (!ContextObject)
736   Возвращает FSubobjectDataHandle::InvalidHandle
739 Перебор — for (const FSubobjectDataHandle& CurrentChild : ChildrenHandles)
741   Если (FSubobjectData* ChildData = CurrentChild.GetData())
743     Если (ChildData->GetObject() == ContextObject)
745       Возвращает CurrentChild
750 Возвращает FSubobjectDataHandle::InvalidHandle
```

<a id="sym-1107109"></a>

## FSubobjectData::AddChildHandleOnly

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 753 · function

```
bool FSubobjectData::AddChildHandleOnly(const FSubobjectDataHandle & InHandle)
```

AST · строки 753–768

```
756 Если (HasChild(InHandle) || !InHandle.IsValid() || InHandle == Handle)
758   Возвращает false
761 Вызывает ChildrenHandles.Add(InHandle)
762 Если (FSubobjectData* NewChildData = InHandle.GetData())
764   Вызывает NewChildData->SetParentHandle(Handle)
767 Возвращает true
```

<a id="sym-1107110"></a>

## FSubobjectData::RemoveChildHandleOnly

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 770 · function

```
bool FSubobjectData::RemoveChildHandleOnly(const FSubobjectDataHandle & InHandle)
```

AST · строки 770–778

```
772 Если (HasChild(InHandle))
774   Вызывает ChildrenHandles.Remove(InHandle)
775   Возвращает true
777 Возвращает false
```

<a id="sym-1107111"></a>

## FSubobjectData::GetAssetName

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 780 · function

```
FText FSubobjectData::GetAssetName() const
```

AST с фрагментами · строки 780–797

```
782 Вызывает REDIRECT_TO_ADAPTER(GetAssetName)
784 Объявляет — UActorComponent* Template = GetMutableComponentTemplate();
786 Объявляет — FText AssetName = LOCTEXT("None", "None");
787 Если (Template)
789   Объявляет — UObject* Asset = FComponentAssetBrokerage::GetAssetFromComponent(Template);
790   Если (Asset != nullptr)
792     Записывает в AssetName значение FText::FromString(Asset->GetName())
796 Возвращает AssetName
```

<a id="sym-1107112"></a>

## FSubobjectData::GetAssetPath

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 799 · function

```
FText FSubobjectData::GetAssetPath() const
```

AST с фрагментами · строки 799–817

```
801 Вызывает REDIRECT_TO_ADAPTER(GetAssetPath)
803 Объявляет — FText AssetName = LOCTEXT("None", "None");
805 Объявляет — UActorComponent* Template = GetMutableComponentTemplate();
807 Если (Template)
809   Объявляет — UObject* Asset = FComponentAssetBrokerage::GetAssetFromComponent(Template);
810   Если (Asset != nullptr)
812     Записывает в AssetName значение FText::FromString(Asset->GetPathName())
816 Возвращает AssetName
```

<a id="sym-1107113"></a>

## FSubobjectData::IsAssetVisible

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 819 · function

```
bool FSubobjectData::IsAssetVisible() const
```

AST с фрагментами · строки 819–831

```
821 Вызывает REDIRECT_TO_ADAPTER(IsAssetVisible)
823 Объявляет — UActorComponent* Template = GetMutableComponentTemplate();
825 Если (Template && FComponentAssetBrokerage::SupportsAssets(Template))
827   Возвращает true
830 Возвращает false
```

<a id="sym-1107114"></a>

## FSubobjectData::GetToolTipText

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 833 · function

```
FText FSubobjectData::GetToolTipText() const
```

AST с фрагментами · строки 833–849

```
835 Вызывает REDIRECT_TO_ADAPTER(GetToolTipText)
837 Объявляет — FText NodeDisplayName = FText::FromString(GetDisplayString());
839 Если (const UActorComponent* ComponentTemplate = GetComponentTemplate())
841   Объявляет — FFormatNamedArguments Args;
842   Вызывает Args.Add(TEXT("NodeName"), NodeDisplayName)
843   Вызывает Args.Add(TEXT("ClassName"), GetComponentTemplate()->GetClass()->GetDisplayNameText())
845   Возвращает FText::Format(LOCTEXT("ComponentTooltip", "{NodeName} ({ClassName})"), Args)
848 Возвращает NodeDisplayName
```

<a id="sym-1107115"></a>

## FSubobjectData::GetMobilityToolTipText

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 851 · function

```
FText FSubobjectData::GetMobilityToolTipText() const
```

AST с фрагментами · строки 851–884

```
853 Вызывает REDIRECT_TO_ADAPTER(GetMobilityToolTipText)
855 Объявляет — FText MobilityToolTip;
857 Если (const USceneComponent* SceneComponentTemplate = Cast<USceneComponent>(GetComponentTemplate()))
859   Если (SceneComponentTemplate->Mobility == EComponentMobility::Movable)
861     Записывает в MobilityToolTip значение LOCTEXT("MovableMobilityTooltip", "Movable")
863   Иначе
863     Если (SceneComponentTemplate->Mobility == EComponentMobility::Stationary)
865       Записывает в MobilityToolTip значение LOCTEXT("StationaryMobilityTooltip", "Stationary")
867     Иначе
867       Если (SceneComponentTemplate->Mobility == EComponentMobility::Static)
869         Записывает в MobilityToolTip значение LOCTEXT("StaticMobilityTooltip", "Static")
871       Иначе
874         Вызывает ensureMsgf(false, TEXT("Unhandled mobility type [%d], is this a new type that we don't handle here?"), SceneComponentTemplate->Mobility.GetValue())
875         Записывает в MobilityToolTip значение LOCTEXT("UnknownMobilityTooltip", "Component with unknown mobility")
878 Иначе
880   Записывает в MobilityToolTip значение LOCTEXT("NoMobilityTooltip", "Non-scene component")
883 Возвращает MobilityToolTip
```

<a id="sym-1107116"></a>

## FSubobjectData::GetComponentEditorOnlyTooltipText

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 886 · function

```
FText FSubobjectData::GetComponentEditorOnlyTooltipText() const
```

AST с фрагментами · строки 886–907

```
888 Вызывает REDIRECT_TO_ADAPTER(GetComponentEditorOnlyTooltipText)
890 Объявляет — FText ComponentType = LOCTEXT("ComponentEditorOnlyFalse", "False");
892 Если (IsComponent())
894   Если (const UActorComponent* Template = GetComponentTemplate())
896     Объявляет — UBlueprint* Blueprint = GetBlueprint();
897     Объявляет — FObjectProperty* Prop = Blueprint ? FindFProperty<FObjectProperty>(Blueprint->SkeletonGeneratedClass, GetVariableName()) : nullptr;
899     Если (Template->bIsEditorOnly || (Prop && Prop->HasAnyPropertyFlags(CPF_EditorOnly)))
901       Записывает в ComponentType значение LOCTEXT("ComponentEditorOnlyTrue", "True")
906 Возвращает ComponentType
```

<a id="sym-1107117"></a>

## FSubobjectData::GetIntroducedInToolTipText

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 909 · function

```
FText FSubobjectData::GetIntroducedInToolTipText() const
```

AST с фрагментами · строки 909–996

```
911 Вызывает REDIRECT_TO_ADAPTER(GetIntroducedInToolTipText)
913 Объявляет — FText IntroducedInTooltip = LOCTEXT("IntroducedInThisBPTooltip", "this class");
915 Если (IsInheritedComponent())
917   Если (const UActorComponent* ComponentTemplate = GetComponentTemplate())
919     Объявляет — UClass* BestClass = nullptr;
920     Объявляет — AActor* OwningActor = ComponentTemplate->GetOwner();
922     Если (IsNativeComponent() && (OwningActor != nullptr))
924       Цикл — for (UClass* TestClass = OwningActor->GetClass(); TestClass != AActor::StaticClass(); TestClass = TestClass->GetSuperClass())
926         Если (FindComponentInstanceInActor(Cast<AActor>(TestClass->GetDefaultObject())))
928           Записывает в BestClass значение TestClass
930         Иначе
932           Выходит из ближайшего цикла или switch — break;
936     Иначе
936       Если (!IsNativeComponent())
938         Объявляет — USCS_Node* SCSNode = GetSCSNode();
940         Если ((SCSNode == nullptr) && (OwningActor != nullptr))
942           Записывает в SCSNode значение FindSCSNodeForInstance(ComponentTemplate, OwningActor->GetClass())
945         Если (SCSNode != nullptr)
947           Если (UBlueprint* OwningBP = SCSNode->GetSCS()->GetBlueprint())
949             Записывает в BestClass значение OwningBP->GeneratedClass
952         Иначе
952           Если (OwningActor != nullptr)
954             Если (UBlueprint* OwningBP = UBlueprint::GetBlueprintFromClass(OwningActor->GetClass()))
956               Записывает в BestClass значение OwningBP->GeneratedClass
961     Если (BestClass == nullptr)
963       Если (ComponentTemplate->IsCreatedByConstructionScript())
965         Записывает в IntroducedInTooltip значение LOCTEXT("IntroducedInUnknownError", "Unknown Blueprint Class (via an Add Component call)")
967       Иначе
969         Записывает в IntroducedInTooltip значение LOCTEXT("IntroducedInNativeError", "Unknown native source (via C++ code)")
972     Иначе
972       Если (IsInstancedComponent() && ComponentTemplate->CreationMethod == EComponentCreationMethod::Native && !ComponentTemplate->HasAnyFlags(RF_DefaultSubObject))
974         Записывает в IntroducedInTooltip значение FText::Format(LOCTEXT("IntroducedInCPPErrorFmt", "{0} (via C++ code)"), FBlueprintEditorUtils::GetFriendlyClassDisplayName(BestClass))
976       Иначе
976         Если (IsInstancedComponent() && ComponentTemplate->CreationMethod == EComponentCreationMethod::UserConstructionScript)
978           Записывает в IntroducedInTooltip значение FText::Format(LOCTEXT("IntroducedInUCSErrorFmt", "{0} (via an Add Component call)"), FBlueprintEditorUtils::GetFriendlyClassDisplayName(BestClass))
980         Иначе
982           Записывает в IntroducedInTooltip значение FBlueprintEditorUtils::GetFriendlyClassDisplayName(BestClass)
985   Иначе
987     Записывает в IntroducedInTooltip значение LOCTEXT("IntroducedInNoTemplateError", "[no component template found]")
990 Иначе
990   Если (IsInstancedComponent())
992     Записывает в IntroducedInTooltip значение LOCTEXT("IntroducedInThisActorInstanceTooltip", "this actor instance")
995 Возвращает IntroducedInTooltip
```

<a id="sym-1107118"></a>

## FSubobjectData::GetActorDisplayText

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 998 · function

```
FText FSubobjectData::GetActorDisplayText() const
```

AST с фрагментами · строки 998–1025

```
1000 Вызывает REDIRECT_TO_ADAPTER(GetActorDisplayText)
1002 Если (bIsChildActor)
1004   Если (const AActor* ChildActor = GetObject<AActor>())
1006     Возвращает ChildActor->GetClass()->GetDisplayNameText()
1009 Если (const AActor* DefaultActor = GetObject<AActor>())
1011   Объявляет — FString Name;
1012   Объявляет — UBlueprint* Blueprint = UBlueprint::GetBlueprintFromClass(DefaultActor->GetClass());
1013   Если (Blueprint != nullptr && !IsInstancedActor())
1015     Вызывает Blueprint->GetName(Name)
1017   Иначе
1019     Записывает в Name значение DefaultActor->GetActorLabel()
1021   Возвращает FText::FromString(Name)
1024 Возвращает FText::GetEmpty()
```

<a id="sym-1107119"></a>

## FSubobjectData::DisposeUnsafe

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1027 · function

```
void FSubobjectData::DisposeUnsafe()
```

AST · строки 1027–1031

```
1029 Записывает в Handle значение FSubobjectDataHandle()
1030 Записывает в ParentObjectHandle значение FSubobjectDataHandle()
```

<a id="sym-1107120"></a>

## FSubobjectData::DisconnectFromParent

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1033 · function

```
void FSubobjectData::DisconnectFromParent()
```

AST · строки 1033–1040

```
1035 Если (ParentObjectHandle.IsValid())
1037   Вызывает ParentObjectHandle.GetData()->RemoveChildHandleOnly(GetHandle())
1039 Записывает в ParentObjectHandle значение FSubobjectDataHandle::InvalidHandle
```

<a id="sym-1107121"></a>

## FSubobjectData::GetObject

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1042 · function

```
const UObject * FSubobjectData::GetObject(bool bEvenIfPendingKill) const
```

Возвращает результат WeakObjectPtr.Get с аргументами bEvenIfPendingKill. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1042–1045

```
1044 Возвращает WeakObjectPtr.Get(bEvenIfPendingKill)
```

<a id="sym-1107122"></a>

## FSubobjectData::GetContextData

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1047 · function

```
const TInstancedStruct<FSubobjectDataSubsystemContextDataBase> & FSubobjectData::GetContextData() const
```

Границы Ctags · строки 1047–1050

```
1049 Возвращает ContextData
```

<a id="sym-1107123"></a>

## FSubobjectData::IsInstancedActor

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1052 · function

```
bool FSubobjectData::IsInstancedActor() const
```

AST с фрагментами · строки 1052–1062

```
1054 Вызывает REDIRECT_TO_ADAPTER(IsInstancedActor)
1056 Если (const AActor* Actor = GetObject<AActor>())
1058   Возвращает !Actor->IsTemplate()
1061 Возвращает false
```

<a id="sym-1107124"></a>

## FSubobjectData::IsNativeComponent

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1064 · function

```
bool FSubobjectData::IsNativeComponent() const
```

AST с фрагментами · строки 1064–1074

```
1066 Вызывает REDIRECT_TO_ADAPTER(IsNativeComponent)
1068 Если (const UActorComponent* Template = GetComponentTemplate())
1070   Возвращает Template->CreationMethod == EComponentCreationMethod::Native && GetSCSNode() == nullptr
1073 Возвращает false
```

<a id="sym-1107125"></a>

## FSubobjectData::IsBlueprintInheritedComponent

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1076 · function

```
bool FSubobjectData::IsBlueprintInheritedComponent() const
```

AST с фрагментами · строки 1076–1089

```
1078 Вызывает REDIRECT_TO_ADAPTER(IsBlueprintInheritedComponent)
1080 Если (const UActorComponent* Template = GetComponentTemplate())
1082   Если (GetSCSNode() != nullptr)
1084     Возвращает IsInheritedSCSNode()
1088 Возвращает false
```

<a id="sym-1107126"></a>

## FSubobjectData::IsInheritedComponent

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1091 · function

```
bool FSubobjectData::IsInheritedComponent() const
```

AST с фрагментами · строки 1091–1106

```
1093 Вызывает REDIRECT_TO_ADAPTER(IsInheritedComponent)
1096 Если (GetSCSNode() != nullptr)
1098   Возвращает IsInheritedSCSNode()
1100 Иначе
1100   Если (const UActorComponent* ComponentTemplate = GetComponentTemplate())
1102     Возвращает IsNativeComponent() || ComponentTemplate->CreationMethod != EComponentCreationMethod::Instance
1105 Возвращает false
```

<a id="sym-1107127"></a>

## FSubobjectData::IsSceneComponent

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1108 · function

```
bool FSubobjectData::IsSceneComponent() const
```

AST с фрагментами · строки 1108–1113

```
1110 Вызывает REDIRECT_TO_ADAPTER(IsSceneComponent)
1112 Возвращает Cast<USceneComponent>(GetComponentTemplate()) != nullptr
```

<a id="sym-1107128"></a>

## FSubobjectData::IsRootComponent

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1115 · function

```
bool FSubobjectData::IsRootComponent() const
```

AST с фрагментами · строки 1115–1149

```
1117 Фрагмент с неоднозначным синтаксисом — REDIRECT_TO_ADAPTER(IsRootComponent) const
1119 Объявляет — UActorComponent* ComponentTemplate = GetComponentTemplate();
1121 Если (!ComponentTemplate)
1123   Возвращает false
1126 Объявляет — const AActor* CDO = ComponentTemplate ? ComponentTemplate->GetOwner() : nullptr;
1128 Если (CDO && (IsInstancedComponent() || IsInheritedComponent()))
1130   Возвращает CDO->GetRootComponent() == ComponentTemplate
1133 Объявляет — bool bIsRoot = true;
1134 Если (USCS_Node* SCS_Node = GetSCSNode())
1136   Если (USimpleConstructionScript* SCS = SCS_Node->GetSCS())
1139     Записывает в bIsRoot значение SCS->GetRootNodes().Contains(SCS_Node) && SCS_Node->ParentComponentOrVariableName == NAME_None
1142 Иначе
1142   Если (ComponentTemplate && CDO)
1145     Записывает в bIsRoot значение (ComponentTemplate == CDO->GetRootComponent())
1148 Возвращает bIsRoot
```

<a id="sym-1107129"></a>

## FSubobjectData::IsDefaultSceneRoot

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1151 · function

```
bool FSubobjectData::IsDefaultSceneRoot() const
```

AST с фрагментами · строки 1151–1184

```
1153 Фрагмент с неоднозначным синтаксисом — REDIRECT_TO_ADAPTER(IsDefaultSceneRoot) // If this is a scene component and is instanced, then it will have a specific name const
1156 Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(GetComponentTemplate());
1157 Если (SceneComponent && !SceneComponent->IsTemplate())
1159   Объявляет — const AActor* OwningActor = SceneComponent->GetAttachmentRootActor();
1160   Возвращает SceneComponent->GetFName() == USceneComponent::GetDefaultSceneRootVariableName() || (OwningActor && SceneComponent == OwningActor->GetRootComponent())
1165 Иначе
1165   Если (const USCS_Node* SCS_Node = GetSCSNode())
1167     Если (USimpleConstructionScript* SCS = SCS_Node->GetSCS())
1169       Объявляет — const USceneComponent* SCS_Root = SCS->GetSceneRootComponentTemplate();
1171       Возвращает (SCS_Node == SCS->GetDefaultSceneRootNode()) || (SceneComponent && (SCS_Root == SceneComponent))
1176   Иначе
1176     Если (SceneComponent)
1178       Объявляет — const AActor* Owner = SceneComponent->GetOwner();
1179       Возвращает Owner && Owner->GetRootComponent() == SceneComponent
1183 Возвращает false
```

<a id="sym-1107130"></a>

## FSubobjectData::SceneRootHasDefaultName

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1186 · function

```
bool FSubobjectData::SceneRootHasDefaultName() const
```

AST с фрагментами · строки 1186–1200

```
1188 Фрагмент с неоднозначным синтаксисом — REDIRECT_TO_ADAPTER(SceneRootHasDefaultName) const
1190 Объявляет — UActorComponent* Template = GetComponentTemplate();
1191 Объявляет — const FName TemplateName = Template ? Template->GetFName() : NAME_None;
1196 Объявляет — const FSubobjectData* ParentData = GetParentHandle().GetData();
1197 Объявляет — const bool bIsAttachedToActor = ParentData ? ParentData->IsActor() : false;
1199 Возвращает bIsAttachedToActor && TemplateName.ToString().StartsWith(USceneComponent::GetDefaultSceneRootVariableName().ToString())
```

<a id="sym-1107131"></a>

## FSubobjectData::IsComponent

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1202 · function

```
bool FSubobjectData::IsComponent() const
```

AST с фрагментами · строки 1202–1208

```
1204 Вызывает REDIRECT_TO_ADAPTER(IsComponent)
1207 Возвращает GetComponentTemplate() != nullptr
```

<a id="sym-1107132"></a>

## FSubobjectData::IsChildActor

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1210 · function

```
bool FSubobjectData::IsChildActor() const
```

AST с фрагментами · строки 1210–1215

```
1212 Вызывает REDIRECT_TO_ADAPTER(IsChildActor)
1214 Возвращает bIsChildActor
```

<a id="sym-1107133"></a>

## FSubobjectData::IsChildActorSubtreeObject

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1217 · function

```
bool FSubobjectData::IsChildActorSubtreeObject() const
```

AST с фрагментами · строки 1217–1227

```
1219 Фрагмент с неоднозначным синтаксисом — REDIRECT_TO_ADAPTER(IsChildActorSubtreeObject) const
1221 Объявляет — FSubobjectDataHandle& RootActor = GetRootSubobject();
1222 Если (const FSubobjectData* RootData = RootActor.GetData())
1224   Возвращает RootData->IsChildActor()
1226 Возвращает false
```

<a id="sym-1107134"></a>

## FSubobjectData::IsRootActor

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1229 · function

```
bool FSubobjectData::IsRootActor() const
```

AST с фрагментами · строки 1229–1239

```
1231 Вызывает REDIRECT_TO_ADAPTER(IsRootActor)
1234 Если (const AActor* Actor = GetObject<AActor>())
1236   Возвращает !ParentObjectHandle.IsValid()
1238 Возвращает false
```

<a id="sym-1107135"></a>

## FSubobjectData::IsActor

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1241 · function

```
bool FSubobjectData::IsActor() const
```

AST с фрагментами · строки 1241–1246

```
1243 Вызывает REDIRECT_TO_ADAPTER(IsActor)
1245 Возвращает GetObject<AActor>() != nullptr
```

<a id="sym-1107136"></a>

## FSubobjectData::IsInstancedInheritedComponent

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1248 · function

```
bool FSubobjectData::IsInstancedInheritedComponent() const
```

AST с фрагментами · строки 1248–1266

```
1250 Вызывает REDIRECT_TO_ADAPTER(IsInstancedInheritedComponent)
1252 Если (!IsComponent())
1254   Возвращает false
1256 Объявляет — FSubobjectDataHandle CurrentHandle = ParentObjectHandle;
1257 Объявляет — FSubobjectData* CurrentData = CurrentHandle.GetData();
1259 Цикл с условием — while(CurrentHandle.IsValid() && CurrentData && !CurrentData->IsActor())
1261   Записывает в CurrentHandle значение CurrentData->GetParentHandle()
1262   Записывает в CurrentData значение CurrentHandle.GetData()
1265 Возвращает CurrentData && CurrentData->IsInstancedActor()
```

<a id="sym-1107137"></a>

## FSubobjectData::IsAttachedTo

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1268 · function

```
bool FSubobjectData::IsAttachedTo(const FSubobjectDataHandle & InHandle) const
```

AST с фрагментами · строки 1268–1285

```
1270 Вызывает REDIRECT_TO_ADAPTER(IsAttachedTo, InHandle)
1272 Объявляет — FSubobjectDataHandle TestParentHandle = ParentObjectHandle;
1274 Цикл с условием — while (TestParentHandle.IsValid())
1276   Если (TestParentHandle == InHandle)
1278     Возвращает true
1280   Объявляет — const FSubobjectData* TestParentData = TestParentHandle.GetData();
1281   Записывает в TestParentHandle значение TestParentData ? TestParentData->GetParentHandle() : FSubobjectDataHandle::InvalidHandle
1284 Возвращает false
```

<a id="sym-1107138"></a>

## FSubobjectData::GetMutableActorContext

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1287 · function

```
AActor * FSubobjectData::GetMutableActorContext()
```

AST · строки 1287–1302

```
1289 Если (AActor* Actor = GetMutableObject<AActor>())
1291   Возвращает Actor
1293 Иначе
1293   Если (UActorComponent* Component = GetMutableComponentTemplate())
1295     Возвращает Component->GetOwner()
1297   Иначе
1297     Если (UBlueprint* BP = GetBlueprint())
1299       Возвращает BP->GeneratedClass ? BP->GeneratedClass->GetDefaultObject<AActor>() : nullptr
1301 Возвращает nullptr
```

<a id="sym-1107139"></a>

## FSubobjectData::FindSCSNodeForInstance

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1304 · function

```
USCS_Node * FSubobjectData::FindSCSNodeForInstance(const UActorComponent * InstanceComponent,UClass * ClassToSearch)
```

AST · строки 1304–1327

```
1306 Если ((ClassToSearch != nullptr) && InstanceComponent->IsCreatedByConstructionScript())
1308   Объявляет — USCS_Node* Result = nullptr;
1309   Вызывает UBlueprintGeneratedClass::ForEachGeneratedClassInHierarchy(ClassToSearch, [InstanceComponent, &Result](const UBlueprintGeneratedClass* BPGClass) { if (BPGClass->SimpleConstructionScript != nullptr) { Result = BPGClass->SimpleConstructionScript->FindSCSNode(InstanceComponent->GetFName()); if (Result != nullptr) { // Stop traversing when we find the node. return false; } } return true; })
1323   Возвращает Result
1326 Возвращает nullptr
```

<a id="sym-1107140"></a>

## FSubobjectData::FindSCSNodeForInstance::__anon8b82d90c0202

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1310 · function

```
FSubobjectData::FindSCSNodeForInstance::__anon8b82d90c0202(const UBlueprintGeneratedClass* BPGClass)
```

Лямбда AST · строки 1310–1322

```
1309 Захват лямбды — [InstanceComponent, &Result]
1311 Если (BPGClass->SimpleConstructionScript != nullptr)
1313   Записывает в Result значение BPGClass->SimpleConstructionScript->FindSCSNode(InstanceComponent->GetFName())
1314   Если (Result != nullptr)
1317     Возвращает false
1321 Возвращает true
```

<a id="sym-1107141"></a>

## FSubobjectData::AttemptToSetSCSNode

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1329 · function

```
bool FSubobjectData::AttemptToSetSCSNode()
```

AST · строки 1329–1352

```
1331 Если (USCS_Node* PossibleSCS = Cast<USCS_Node>(WeakObjectPtr.Get()))
1333   Записывает в WeakObjectPtr значение PossibleSCS->ComponentTemplate
1334   Записывает в SCSNodePtr значение PossibleSCS
1335   Возвращает true
1338 Иначе
1338   Если (IsInstancedComponent())
1340     Объявляет — const UActorComponent* Template = GetComponentTemplate();
1341     Если (Template->GetOwner())
1343       Записывает в SCSNodePtr значение FindSCSNodeForInstance(Template, Template->GetOwner()->GetClass())
1344       Если (SCSNodePtr.IsValid())
1346         Записывает в WeakObjectPtr значение SCSNodePtr->ComponentTemplate
1347         Возвращает true
1351 Возвращает false
```

<a id="sym-1107142"></a>

## FSubobjectData::GetSCSNode

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1354 · function

```
USCS_Node * FSubobjectData::GetSCSNode(bool bEvenIfPendingKill) const
```

AST · строки 1354–1358

```
1357 Возвращает SCSNodePtr.IsValid() ? SCSNodePtr.Get() : Cast<USCS_Node>(WeakObjectPtr.Get(bEvenIfPendingKill))
```

<a id="sym-1107143"></a>

## FSubobjectData::IsInheritedSCSNode

Source/Editor/SubobjectDataInterface/Private/SubobjectData.cpp, строка 1360 · function

```
bool FSubobjectData::IsInheritedSCSNode() const
```

AST · строки 1360–1363

```
1362 Возвращает bIsInheritedSCS
```

<a id="sym-1107144"></a>

## FSubobjectDataSubsystemContextData_SingleUObjectContextObject::FSubobjectDataSubsystemContextData_SingleUObjectContextObject

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 14 · function

```
FSubobjectDataSubsystemContextData_SingleUObjectContextObject::FSubobjectDataSubsystemContextData_SingleUObjectContextObject()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-1107145"></a>

## FSubobjectDataSubsystemContextData_SingleUObjectContextObject::FSubobjectDataSubsystemContextData_SingleUObjectContextObject

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 18 · function

```
FSubobjectDataSubsystemContextData_SingleUObjectContextObject::FSubobjectDataSubsystemContextData_SingleUObjectContextObject(UObject * ContextObject)
```

AST · строки 18–21

```
19 Инициализирует — : Object(ContextObject)
20 Пустое тело функции.
```

<a id="sym-1107146"></a>

## FSubobjectDataSubsystemContextData_TedsRow::FSubobjectDataSubsystemContextData_TedsRow

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 23 · function

```
FSubobjectDataSubsystemContextData_TedsRow::FSubobjectDataSubsystemContextData_TedsRow()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1107147"></a>

## FSubobjectDataSubsystemContextData_TedsRow::FSubobjectDataSubsystemContextData_TedsRow

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 27 · function

```
FSubobjectDataSubsystemContextData_TedsRow::FSubobjectDataSubsystemContextData_TedsRow(UE::Editor::DataStorage::RowHandle InRowHandle)
```

AST · строки 27–40

```
29 Объявляет — using namespace UE::Editor::DataStorage;
30 Если (InRowHandle == InvalidRowHandle)
32   Завершает вызов без значения
34 Объявляет — ICoreProvider* EditorDataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
35 Если (!ensure(EditorDataStorage))
37   Завершает вызов без значения
39 Записывает в Row значение MakeShared<FScopedRow>(EditorDataStorage, InRowHandle)
```

<a id="sym-1107148"></a>

## FSubobjectDataSubsystemContextData_TedsRow::GetSubobjectItemTable

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 42 · function

```
UE::Editor::DataStorage::TableHandle FSubobjectDataSubsystemContextData_TedsRow::GetSubobjectItemTable(const UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 42–47

```
45 Объявляет — const USubobjectDataTedsFactory* Factory = DataStorage.FindFactory<USubobjectDataTedsFactory>();
46 Возвращает Factory->GetSubobjectDataTableHandle()
```

<a id="sym-1107149"></a>

## FSubobjectDataSubsystemAdapterBase::~FSubobjectDataSubsystemAdapterBase

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 49 · prototype

```
FSubobjectDataSubsystemAdapterBase::~FSubobjectDataSubsystemAdapterBase()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1107150"></a>

## FSubobjectDataSubsystemAdapterBase::CanIntercept_GatherSubobjectData

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 51 · function

```
bool FSubobjectDataSubsystemAdapterBase::CanIntercept_GatherSubobjectData(const UE::Editor::FSubobjectEditorContext & Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–54

```
53 Возвращает false
```

<a id="sym-1107151"></a>

## FSubobjectDataSubsystemAdapterBase::GatherSubobjectData

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 56 · function

```
void FSubobjectDataSubsystemAdapterBase::GatherSubobjectData(const UE::Editor::FSubobjectEditorContext & Context,TArray<FSubobjectDataHandle> & OutArray,TFunctionRef<FSubobjectDataHandle ()> CreateSubobjectData) const
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-1107152"></a>

## FSubobjectDataSubsystemAdapterBase::CanIntercept_FindSceneRootForSubobject

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 60 · function

```
bool FSubobjectDataSubsystemAdapterBase::CanIntercept_FindSceneRootForSubobject(const FSubobjectDataHandle & InHandle) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–63

```
62 Возвращает false
```

<a id="sym-1107153"></a>

## FSubobjectDataSubsystemAdapterBase::FindSceneRootForSubobject

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 65 · function

```
FSubobjectDataHandle FSubobjectDataSubsystemAdapterBase::FindSceneRootForSubobject(const FSubobjectDataHandle & InHandle) const
```

Возвращает результат FSubobjectDataHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает FSubobjectDataHandle()
```

<a id="sym-1107154"></a>

## FSubobjectDataSubsystemAdapterBase::CanIntercept_DeleteSubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 70 · function

```
bool FSubobjectDataSubsystemAdapterBase::CanIntercept_DeleteSubobjects(const FSubobjectDataHandle & ContextHandle,const TArray<FSubobjectDataHandle> & SubobjectsToDelete,UBlueprint * BPContext,bool bForce) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–74

```
73 Возвращает false
```

<a id="sym-1107155"></a>

## FSubobjectDataSubsystemAdapterBase::DeleteSubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 76 · function

```
int32 FSubobjectDataSubsystemAdapterBase::DeleteSubobjects(const FSubobjectDataHandle & ContextHandle,const TArray<FSubobjectDataHandle> & SubobjectsToDelete) const
```

AST · строки 76–81

```
80 Возвращает 0
```

<a id="sym-1107156"></a>

## FSubobjectDataSubsystemAdapterBase::CanIntercept_CanCopySubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 83 · function

```
bool FSubobjectDataSubsystemAdapterBase::CanIntercept_CanCopySubobjects(const TArray<FSubobjectDataHandle> & Handles) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–86

```
85 Возвращает false
```

<a id="sym-1107157"></a>

## FSubobjectDataSubsystemAdapterBase::CanCopySubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 88 · function

```
bool FSubobjectDataSubsystemAdapterBase::CanCopySubobjects(const TArray<FSubobjectDataHandle> & Handles) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–91

```
90 Возвращает false
```

<a id="sym-1107158"></a>

## FSubobjectDataSubsystemAdapterBase::CanIntercept_CopySubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 93 · function

```
bool FSubobjectDataSubsystemAdapterBase::CanIntercept_CopySubobjects(const TArray<FSubobjectDataHandle> & Handles,UBlueprint * BpContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 93–98

```
97 Возвращает false
```

<a id="sym-1107159"></a>

## FSubobjectDataSubsystemAdapterBase::CopySubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 100 · function

```
void FSubobjectDataSubsystemAdapterBase::CopySubobjects(const TArray<FSubobjectDataHandle> & Handles,UBlueprint * BpContext) const
```

AST · строки 100–104

```
103 Пустое тело функции.
```

<a id="sym-1107160"></a>

## FSubobjectDataSubsystemAdapterBase::CanIntercept_CanPasteSubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 106 · function

```
bool FSubobjectDataSubsystemAdapterBase::CanIntercept_CanPasteSubobjects(const FSubobjectDataHandle & RootHandle,UBlueprint * BPContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–109

```
108 Возвращает false
```

<a id="sym-1107161"></a>

## FSubobjectDataSubsystemAdapterBase::CanPasteSubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 111 · function

```
bool FSubobjectDataSubsystemAdapterBase::CanPasteSubobjects(const FSubobjectDataHandle & RootHandle,UBlueprint * Blueprint) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–114

```
113 Возвращает false
```

<a id="sym-1107162"></a>

## FSubobjectDataSubsystemAdapterBase::CanIntercept_PasteSubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 116 · function

```
bool FSubobjectDataSubsystemAdapterBase::CanIntercept_PasteSubobjects(const FSubobjectDataHandle & RootHandle,const TArray<FSubobjectDataHandle> & NewParentHandles,UBlueprint * BPContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–120

```
119 Возвращает false
```

<a id="sym-1107163"></a>

## FSubobjectDataSubsystemAdapterBase::PasteSubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 122 · function

```
void FSubobjectDataSubsystemAdapterBase::PasteSubobjects(const FSubobjectDataHandle & RootHandle,const TArray<FSubobjectDataHandle> & NewParentHandles,UBlueprint * Blueprint,TArray<FSubobjectDataHandle> & OutPastedHandles) const
```

AST · строки 122–125

```
124 Пустое тело функции.
```

<a id="sym-1107164"></a>

## FSubobjectDataSubsystemAdapterBase::CanIntercept_CanDuplicateSubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 127 · function

```
bool FSubobjectDataSubsystemAdapterBase::CanIntercept_CanDuplicateSubobjects(const FSubobjectDataHandle & Context,const TArray<FSubobjectDataHandle> & SubobjectsToDup) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 127–132

```
131 Возвращает false
```

<a id="sym-1107165"></a>

## FSubobjectDataSubsystemAdapterBase::CanDuplicateSubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 134 · function

```
bool FSubobjectDataSubsystemAdapterBase::CanDuplicateSubobjects(const FSubobjectDataHandle & Context,const TArray<FSubobjectDataHandle> & SubobjectsToDup) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 134–139

```
138 Возвращает false
```

<a id="sym-1107166"></a>

## FSubobjectDataSubsystemAdapterBase::CanIntercept_DuplicateSubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 141 · function

```
bool FSubobjectDataSubsystemAdapterBase::CanIntercept_DuplicateSubobjects(const FSubobjectDataHandle & Context,const TArray<FSubobjectDataHandle> & SubobjectsToDup,UBlueprint * BpContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 141–147

```
146 Возвращает false
```

<a id="sym-1107167"></a>

## FSubobjectDataSubsystemAdapterBase::DuplicateSubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 149 · function

```
void FSubobjectDataSubsystemAdapterBase::DuplicateSubobjects(const FSubobjectDataHandle & Context,const TArray<FSubobjectDataHandle> & SubobjectsToDup,UBlueprint * BpContext,TArray<FSubobjectDataHandle> & OutNewSubobjects) const
```

AST · строки 149–155

```
154 Пустое тело функции.
```

<a id="sym-1107168"></a>

## FSubobjectDataAdapterBase::~FSubobjectDataAdapterBase

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 157 · prototype

```
FSubobjectDataAdapterBase::~FSubobjectDataAdapterBase()
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1107169"></a>

## FSubobjectDataAdapterBase::CanEdit

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 159 · function

```
bool FSubobjectDataAdapterBase::CanEdit(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 159–162

```
161 Возвращает false
```

<a id="sym-1107170"></a>

## FSubobjectDataAdapterBase::CanDelete

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 164 · function

```
bool FSubobjectDataAdapterBase::CanDelete(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 164–167

```
166 Возвращает false
```

<a id="sym-1107171"></a>

## FSubobjectDataAdapterBase::CanDuplicate

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 169 · function

```
bool FSubobjectDataAdapterBase::CanDuplicate(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 169–172

```
171 Возвращает false
```

<a id="sym-1107172"></a>

## FSubobjectDataAdapterBase::CanCopy

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 174 · function

```
bool FSubobjectDataAdapterBase::CanCopy(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 174–177

```
176 Возвращает false
```

<a id="sym-1107173"></a>

## FSubobjectDataAdapterBase::CanReparent

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 179 · function

```
bool FSubobjectDataAdapterBase::CanReparent(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 179–182

```
181 Возвращает false
```

<a id="sym-1107174"></a>

## FSubobjectDataAdapterBase::CanRename

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 184 · function

```
bool FSubobjectDataAdapterBase::CanRename(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 184–187

```
186 Возвращает false
```

<a id="sym-1107175"></a>

## FSubobjectDataAdapterBase::GetObject

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 189 · function

```
const UObject * FSubobjectDataAdapterBase::GetObject(const FSubobjectData & Data,bool bEventIfPendingKill) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 189–192

```
191 Возвращает nullptr
```

<a id="sym-1107176"></a>

## FSubobjectDataAdapterBase::GetObjectForBlueprint

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 194 · function

```
const UObject * FSubobjectDataAdapterBase::GetObjectForBlueprint(const FSubobjectData & Data,UBlueprint * Blueprint) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 194–197

```
196 Возвращает nullptr
```

<a id="sym-1107177"></a>

## FSubobjectDataAdapterBase::GetComponentTemplate

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 199 · function

```
const UActorComponent * FSubobjectDataAdapterBase::GetComponentTemplate(const FSubobjectData & Data,bool bEvenIfPendingKill) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 199–202

```
201 Возвращает nullptr
```

<a id="sym-1107178"></a>

## FSubobjectDataAdapterBase::FindComponentInstanceInActor

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 204 · function

```
const UActorComponent * FSubobjectDataAdapterBase::FindComponentInstanceInActor(const FSubobjectData & Data,const AActor * InActor) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 204–207

```
206 Возвращает nullptr
```

<a id="sym-1107179"></a>

## FSubobjectDataAdapterBase::FindMutableComponentInstanceInActor

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 209 · function

```
UActorComponent * FSubobjectDataAdapterBase::FindMutableComponentInstanceInActor(const FSubobjectData & Data,const AActor * InActor) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 209–212

```
211 Возвращает nullptr
```

<a id="sym-1107180"></a>

## FSubobjectDataAdapterBase::GetBlueprint

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 214 · function

```
UBlueprint * FSubobjectDataAdapterBase::GetBlueprint(const FSubobjectData & Data) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 214–217

```
216 Возвращает nullptr
```

<a id="sym-1107181"></a>

## FSubobjectDataAdapterBase::GetBlueprintBeingEdited

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 219 · function

```
UBlueprint * FSubobjectDataAdapterBase::GetBlueprintBeingEdited(const FSubobjectData & Data) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 219–222

```
221 Возвращает nullptr
```

<a id="sym-1107182"></a>

## FSubobjectDataAdapterBase::IsInstancedComponent

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 224 · function

```
bool FSubobjectDataAdapterBase::IsInstancedComponent(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 224–227

```
226 Возвращает false
```

<a id="sym-1107183"></a>

## FSubobjectDataAdapterBase::IsInstancedActor

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 229 · function

```
bool FSubobjectDataAdapterBase::IsInstancedActor(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 229–232

```
231 Возвращает false
```

<a id="sym-1107184"></a>

## FSubobjectDataAdapterBase::IsNativeComponent

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 234 · function

```
bool FSubobjectDataAdapterBase::IsNativeComponent(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 234–237

```
236 Возвращает false
```

<a id="sym-1107185"></a>

## FSubobjectDataAdapterBase::IsBlueprintInheritedComponent

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 239 · function

```
bool FSubobjectDataAdapterBase::IsBlueprintInheritedComponent(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 239–242

```
241 Возвращает false
```

<a id="sym-1107186"></a>

## FSubobjectDataAdapterBase::IsInheritedComponent

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 244 · function

```
bool FSubobjectDataAdapterBase::IsInheritedComponent(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 244–247

```
246 Возвращает false
```

<a id="sym-1107187"></a>

## FSubobjectDataAdapterBase::IsSceneComponent

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 249 · function

```
bool FSubobjectDataAdapterBase::IsSceneComponent(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 249–252

```
251 Возвращает false
```

<a id="sym-1107188"></a>

## FSubobjectDataAdapterBase::IsRootComponent

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 254 · function

```
bool FSubobjectDataAdapterBase::IsRootComponent(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 254–257

```
256 Возвращает false
```

<a id="sym-1107189"></a>

## FSubobjectDataAdapterBase::IsDefaultSceneRoot

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 259 · function

```
bool FSubobjectDataAdapterBase::IsDefaultSceneRoot(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 259–262

```
261 Возвращает false
```

<a id="sym-1107190"></a>

## FSubobjectDataAdapterBase::SceneRootHasDefaultName

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 264 · function

```
bool FSubobjectDataAdapterBase::SceneRootHasDefaultName(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 264–267

```
266 Возвращает false
```

<a id="sym-1107191"></a>

## FSubobjectDataAdapterBase::IsComponent

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 269 · function

```
bool FSubobjectDataAdapterBase::IsComponent(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 269–272

```
271 Возвращает false
```

<a id="sym-1107192"></a>

## FSubobjectDataAdapterBase::IsChildActor

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 274 · function

```
bool FSubobjectDataAdapterBase::IsChildActor(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 274–277

```
276 Возвращает false
```

<a id="sym-1107193"></a>

## FSubobjectDataAdapterBase::IsChildActorSubtreeObject

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 279 · function

```
bool FSubobjectDataAdapterBase::IsChildActorSubtreeObject(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 279–282

```
281 Возвращает false
```

<a id="sym-1107194"></a>

## FSubobjectDataAdapterBase::IsRootActor

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 284 · function

```
bool FSubobjectDataAdapterBase::IsRootActor(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 284–287

```
286 Возвращает false
```

<a id="sym-1107195"></a>

## FSubobjectDataAdapterBase::IsActor

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 289 · function

```
bool FSubobjectDataAdapterBase::IsActor(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 289–292

```
291 Возвращает false
```

<a id="sym-1107196"></a>

## FSubobjectDataAdapterBase::IsInstancedInheritedComponent

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 294 · function

```
bool FSubobjectDataAdapterBase::IsInstancedInheritedComponent(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 294–297

```
296 Возвращает false
```

<a id="sym-1107197"></a>

## FSubobjectDataAdapterBase::IsAttachedTo

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 299 · function

```
bool FSubobjectDataAdapterBase::IsAttachedTo(const FSubobjectData & Data,const FSubobjectDataHandle & InHandle) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 299–302

```
301 Возвращает false
```

<a id="sym-1107198"></a>

## FSubobjectDataAdapterBase::GetDisplayString

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 304 · function

```
FString FSubobjectDataAdapterBase::GetDisplayString(const FSubobjectData & Data,bool bShowNativeComponentNames) const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает TEXT("")
```

<a id="sym-1107199"></a>

## FSubobjectDataAdapterBase::GetDragDropDisplayText

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 309 · function

```
FText FSubobjectDataAdapterBase::GetDragDropDisplayText(const FSubobjectData & Data) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает FText()
```

<a id="sym-1107200"></a>

## FSubobjectDataAdapterBase::GetDisplayNameContextModifiers

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 314 · function

```
FText FSubobjectDataAdapterBase::GetDisplayNameContextModifiers(const FSubobjectData & Data,bool bShowNativeComponentNames) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–318

```
317 Возвращает FText()
```

<a id="sym-1107201"></a>

## FSubobjectDataAdapterBase::GetDisplayName

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 320 · function

```
FText FSubobjectDataAdapterBase::GetDisplayName(const FSubobjectData & Data) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает FText()
```

<a id="sym-1107202"></a>

## FSubobjectDataAdapterBase::GetVariableName

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 325 · function

```
FName FSubobjectDataAdapterBase::GetVariableName(const FSubobjectData & Data) const
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает FName()
```

<a id="sym-1107203"></a>

## FSubobjectDataAdapterBase::GetSocketName

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 330 · function

```
FText FSubobjectDataAdapterBase::GetSocketName(const FSubobjectData & Data) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает FText()
```

<a id="sym-1107204"></a>

## FSubobjectDataAdapterBase::GetSocketFName

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 335 · function

```
FName FSubobjectDataAdapterBase::GetSocketFName(const FSubobjectData & Data) const
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–338

```
337 Возвращает FName()
```

<a id="sym-1107205"></a>

## FSubobjectDataAdapterBase::HasValidSocket

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 340 · function

```
bool FSubobjectDataAdapterBase::HasValidSocket(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 340–343

```
342 Возвращает false
```

<a id="sym-1107206"></a>

## FSubobjectDataAdapterBase::SetSocketName

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 345 · function

```
void FSubobjectDataAdapterBase::SetSocketName(FSubobjectData & Data,FName InNewName) const
```

AST · строки 345–347

```
346 Пустое тело функции.
```

<a id="sym-1107207"></a>

## FSubobjectDataAdapterBase::SetupAttachment

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 349 · function

```
void FSubobjectDataAdapterBase::SetupAttachment(FSubobjectData & Data,FName SocketName,const FSubobjectDataHandle & AttachParentHandle) const
```

AST · строки 349–351

```
350 Пустое тело функции.
```

<a id="sym-1107208"></a>

## FSubobjectDataAdapterBase::FindChildByObject

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 353 · function

```
FSubobjectDataHandle FSubobjectDataAdapterBase::FindChildByObject(const FSubobjectData & Data,UObject * ContextObject) const
```

Возвращает результат FSubobjectDataHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–356

```
355 Возвращает FSubobjectDataHandle()
```

<a id="sym-1107209"></a>

## FSubobjectDataAdapterBase::GetAssetName

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 358 · function

```
FText FSubobjectDataAdapterBase::GetAssetName(const FSubobjectData & Data) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает FText()
```

<a id="sym-1107210"></a>

## FSubobjectDataAdapterBase::GetAssetPath

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 363 · function

```
FText FSubobjectDataAdapterBase::GetAssetPath(const FSubobjectData & Data) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–366

```
365 Возвращает FText()
```

<a id="sym-1107211"></a>

## FSubobjectDataAdapterBase::IsAssetVisible

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 368 · function

```
bool FSubobjectDataAdapterBase::IsAssetVisible(const FSubobjectData & Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 368–371

```
370 Возвращает false
```

<a id="sym-1107212"></a>

## FSubobjectDataAdapterBase::GetToolTipText

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 373 · function

```
FText FSubobjectDataAdapterBase::GetToolTipText(const FSubobjectData & Data) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает FText()
```

<a id="sym-1107213"></a>

## FSubobjectDataAdapterBase::GetMobilityToolTipText

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 378 · function

```
FText FSubobjectDataAdapterBase::GetMobilityToolTipText(const FSubobjectData & Data) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–381

```
380 Возвращает FText()
```

<a id="sym-1107214"></a>

## FSubobjectDataAdapterBase::GetComponentEditorOnlyTooltipText

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 383 · function

```
FText FSubobjectDataAdapterBase::GetComponentEditorOnlyTooltipText(const FSubobjectData & Data) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–386

```
385 Возвращает FText()
```

<a id="sym-1107215"></a>

## FSubobjectDataAdapterBase::GetIntroducedInToolTipText

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 388 · function

```
FText FSubobjectDataAdapterBase::GetIntroducedInToolTipText(const FSubobjectData & Data) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–391

```
390 Возвращает FText()
```

<a id="sym-1107216"></a>

## FSubobjectDataAdapterBase::GetActorDisplayText

Source/Editor/SubobjectDataInterface/Private/SubobjectDataAdapterBase.cpp, строка 393 · function

```
FText FSubobjectDataAdapterBase::GetActorDisplayText(const FSubobjectData & Data) const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает FText()
```

<a id="sym-1107217"></a>

## USubobjectDataBlueprintFunctionLibrary::GetData

Source/Editor/SubobjectDataInterface/Private/SubobjectDataBlueprintFunctionLibrary.cpp, строка 9 · function

```
void USubobjectDataBlueprintFunctionLibrary::GetData(const FSubobjectDataHandle & DataHandle,FSubobjectData & OutData)
```

AST · строки 9–17

```
12 Объявляет — TSharedPtr<FSubobjectData> DataPtr = DataHandle.GetSharedDataPtr();
13 Если (DataPtr.IsValid())
15   Записывает в OutData значение *DataPtr.Get()
```

<a id="sym-1107218"></a>

## USubobjectDataBlueprintFunctionLibrary::GetObject

Source/Editor/SubobjectDataInterface/Private/SubobjectDataBlueprintFunctionLibrary.cpp, строка 19 · function

```
const UObject * USubobjectDataBlueprintFunctionLibrary::GetObject(const FSubobjectData & Data,bool bEvenIfPendingKill)
```

Возвращает результат Data.GetObject с аргументами bEvenIfPendingKill. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает Data.GetObject(bEvenIfPendingKill)
```

<a id="sym-1107219"></a>

## USubobjectDataBlueprintFunctionLibrary::GetAssociatedObject

Source/Editor/SubobjectDataInterface/Private/SubobjectDataBlueprintFunctionLibrary.cpp, строка 24 · function

```
const UObject * USubobjectDataBlueprintFunctionLibrary::GetAssociatedObject(const FSubobjectData & Data)
```

AST · строки 24–61

```
26 Если (!Data.IsValid())
28   Возвращает nullptr
31 Объявляет — FSubobjectDataHandle Root = Data.GetRootSubobject();
32 Если (Root != FSubobjectDataHandle())
35   Объявляет — const UObject* Object = Root.GetData()->GetObject();
36   Если (const UBlueprint* BP = Cast<UBlueprint>(Object))
38     Возвращает Data.GetObjectForBlueprint(const_cast<UBlueprint*>(BP))
40   Иначе
40     Если (const AActor* ActorContext = Cast<AActor>(Object))
42       Если (const UObject* Component = Data.FindComponentInstanceInActor(ActorContext))
44         Возвращает Component
51 Объявляет — const UObject* Object = Data.GetObject();
52 Если (const UBlueprint* BP = Cast<UBlueprint>(Object))
54   Возвращает BP->GeneratedClass ? BP->GeneratedClass->GetDefaultObject(false) : nullptr
56 Иначе
58   Возвращает Object
```

<a id="sym-1107220"></a>

## USubobjectDataBlueprintFunctionLibrary::GetObjectForBlueprint

Source/Editor/SubobjectDataInterface/Private/SubobjectDataBlueprintFunctionLibrary.cpp, строка 63 · function

```
const UObject * USubobjectDataBlueprintFunctionLibrary::GetObjectForBlueprint(const FSubobjectData & Data,UBlueprint * Blueprint)
```

Возвращает результат Data.GetObjectForBlueprint с аргументами Blueprint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает Data.GetObjectForBlueprint(Blueprint)
```

<a id="sym-1107221"></a>

## FSubobjectDataInterfaceModule::StartupModule

Source/Editor/SubobjectDataInterface/Private/SubobjectDataInterfaceModule.cpp, строка 9 · function

```
void FSubobjectDataInterfaceModule::StartupModule()
```

AST · строки 9–12

```
10 Пустое тело функции.
```

<a id="sym-1107222"></a>

## FSubobjectDataInterfaceModule::ShutdownModule

Source/Editor/SubobjectDataInterface/Private/SubobjectDataInterfaceModule.cpp, строка 14 · function

```
void FSubobjectDataInterfaceModule::ShutdownModule()
```

AST · строки 14–18

```
15 Пустое тело функции.
```

<a id="sym-1107223"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 48 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSubobjectSubsystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1107224"></a>

## BroadcastInstanceChanges

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 62 · function

```
void BroadcastInstanceChanges()
```

AST · строки 62–68

```
64 Ветка препроцессора — #if WITH_EDITOR
65   Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
66   Вызывает LevelEditor.BroadcastComponentsEdited()
```

<a id="sym-1107225"></a>

## USubobjectDataSubsystem::Initialize

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 73 · function

```
void USubobjectDataSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 73–75

```
74 Пустое тело функции.
```

<a id="sym-1107226"></a>

## USubobjectDataSubsystem::Deinitialize

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 77 · function

```
void USubobjectDataSubsystem::Deinitialize()
```

AST · строки 77–79

```
78 Пустое тело функции.
```

<a id="sym-1107227"></a>

## USubobjectDataSubsystem::Get

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 81 · function

```
USubobjectDataSubsystem * USubobjectDataSubsystem::Get()
```

AST · строки 81–84

```
83 Возвращает GEngine->GetEngineSubsystem<USubobjectDataSubsystem>()
```

<a id="sym-1107228"></a>

## USubobjectDataSubsystem::RegisterSubobjectDataAdapter

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 86 · function

```
FSubobjectDataAdapterHandle USubobjectDataSubsystem::RegisterSubobjectDataAdapter(FSubobjectDataAdapterFilter InSubobjectDataAdapterFilter,TUniquePtr<FSubobjectDataAdapterBase> InDataAdapter)
```

AST · строки 86–101

```
90 Объявляет — FSubobjectDataAdapterHandle Handle;
92 Записывает в Handle.Opaque значение ++DataAdapterHandleIndex
94 Вызывает DataAdapters.Emplace(FSubobjectDataAdapterEntry { .Adapter = MoveTemp(InDataAdapter), .Handle = Handle, .Filter = MoveTemp(InSubobjectDataAdapterFilter) })
100 Возвращает Handle
```

<a id="sym-1107229"></a>

## USubobjectDataSubsystem::UnregisterSubobjectDataAdapter

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 103 · function

```
void USubobjectDataSubsystem::UnregisterSubobjectDataAdapter(FSubobjectDataAdapterHandle Handle)
```

AST · строки 103–109

```
105 Вызывает DataAdapters.RemoveAll([Handle](const FSubobjectDataAdapterEntry& Entry) { return Entry.Handle.Opaque == Handle.Opaque; })
```

<a id="sym-1107230"></a>

## USubobjectDataSubsystem::UnregisterSubobjectDataAdapter::__anon735c76bb0102

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 106 · function

```
USubobjectDataSubsystem::UnregisterSubobjectDataAdapter::__anon735c76bb0102(const FSubobjectDataAdapterEntry& Entry)
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — [Handle]
107 Возвращает Entry.Handle.Opaque == Handle.Opaque
```

<a id="sym-1107231"></a>

## USubobjectDataSubsystem::FindDataAdapter

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 111 · function

```
const FSubobjectDataAdapterBase * USubobjectDataSubsystem::FindDataAdapter(const FSubobjectData & SubobjectData) const
```

AST · строки 111–121

```
113 Перебор — for (const FSubobjectDataAdapterEntry& Entry : DataAdapters)
115   Если (Entry.Filter(SubobjectData))
117     Возвращает Entry.Adapter.Get()
120 Возвращает nullptr
```

<a id="sym-1107232"></a>

## USubobjectDataSubsystem::RegisterSubsystemAdapter

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 124 · function

```
FSubobjectDataSubsystemAdapterHandle USubobjectDataSubsystem::RegisterSubsystemAdapter(TUniquePtr<FSubobjectDataSubsystemAdapterBase> InAdapter)
```

AST · строки 124–137

```
127 Объявляет — FSubobjectDataSubsystemAdapterHandle Handle;
129 Записывает в Handle.Opaque значение ++SubsystemAdapterHandleIndex
131 Вызывает SubsystemAdapters.Emplace(FSubsystemAdapterEntry { .Adapter = MoveTemp(InAdapter), .Handle = Handle })
136 Возвращает Handle
```

<a id="sym-1107233"></a>

## USubobjectDataSubsystem::UnregisterSubsystemAdapter

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 139 · function

```
void USubobjectDataSubsystem::UnregisterSubsystemAdapter(FSubobjectDataSubsystemAdapterHandle Handle)
```

AST · строки 139–145

```
141 Вызывает SubsystemAdapters.RemoveAll([Handle](const FSubsystemAdapterEntry& Entry) { return Entry.Handle.Opaque == Handle.Opaque; })
```

<a id="sym-1107234"></a>

## USubobjectDataSubsystem::UnregisterSubsystemAdapter::__anon735c76bb0202

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 142 · function

```
USubobjectDataSubsystem::UnregisterSubsystemAdapter::__anon735c76bb0202(const FSubsystemAdapterEntry& Entry)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [Handle]
143 Возвращает Entry.Handle.Opaque == Handle.Opaque
```

<a id="sym-1107235"></a>

## USubobjectDataSubsystem::K2_GatherSubobjectDataForBlueprint

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 147 · function

```
void USubobjectDataSubsystem::K2_GatherSubobjectDataForBlueprint(UBlueprint * Context,TArray<FSubobjectDataHandle> & OutArray)
```

AST · строки 147–154

```
150 Если (Context != nullptr && Context->GeneratedClass != nullptr)
152   Вызывает GatherSubobjectData(Context->GeneratedClass->GetDefaultObject(), OutArray)
```

<a id="sym-1107236"></a>

## USubobjectDataSubsystem::K2_GatherSubobjectDataForInstance

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 156 · function

```
void USubobjectDataSubsystem::K2_GatherSubobjectDataForInstance(AActor * Context,TArray<FSubobjectDataHandle> & OutArray)
```

Возвращает результат GatherSubobjectData с аргументами Context, OutArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает GatherSubobjectData(Context, OutArray)
```

<a id="sym-1107237"></a>

## USubobjectDataSubsystem::FindOrCreateAttachParentForComponent

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 161 · function

```
FSubobjectDataHandle USubobjectDataSubsystem::FindOrCreateAttachParentForComponent(UActorComponent * InActorComponent,const FSubobjectDataHandle & ActorRootHandle,TArray<FSubobjectDataHandle> & ExistingHandles)
```

AST · строки 161–228

```
163 Вызывает check(InActorComponent != nullptr)
164 Объявляет — const FSubobjectData* ActorRootData = ActorRootHandle.GetData();
166 Объявляет — USceneComponent* SceneComponent = Cast<USceneComponent>(InActorComponent);
167 Если (SceneComponent == nullptr)
169   Вызывает check(ActorRootData->IsValid())
170   Вызывает check(ActorRootData->IsActor())
171   Возвращает ActorRootData->GetHandle()
174 Объявляет — auto FindExistingHandle = [&ExistingHandles](USceneComponent* ComponentToFind) -> FSubobjectDataHandle { for (const FSubobjectDataHandle& Handle : ExistingHandles) { const FSubobjectData* Data = Handle.GetData(); if (Data && Data->GetComponentTemplate() == ComponentToFind) { return Handle; } } return FSubobjectDataHandle::InvalidHandle; };
187 Объявляет — FSubobjectDataHandle ParentHandle;
188 Если (SceneComponent->GetAttachParent() != nullptr)
191   Записывает в ParentHandle значение FindExistingHandle(SceneComponent->GetAttachParent())
192   Если (!ParentHandle.IsValid())
197     Записывает в ParentHandle значение FindExistingHandle(Cast<USceneComponent>(SceneComponent->GetAttachParent()->GetArchetype()))
198     Если (!ParentHandle.IsValid())
201       Записывает в ParentHandle значение FactoryCreateSubobjectDataWithParent(SceneComponent->GetAttachParent(), FindOrCreateAttachParentForComponent( SceneComponent->GetAttachParent(), ActorRootHandle, ExistingHandles) )
207       Если (ParentHandle.IsValid())
209         Вызывает ExistingHandles.Add(ParentHandle)
216 Если (!ParentHandle.IsValid())
218   Записывает в ParentHandle значение FindSceneRootForSubobject(ActorRootData->GetHandle())
222 Если (!ParentHandle.IsValid())
224   Записывает в ParentHandle значение ActorRootData->GetHandle()
227 Возвращает ParentHandle
```

<a id="sym-1107238"></a>

## USubobjectDataSubsystem::FindOrCreateAttachParentForComponent::__anon735c76bb0302

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 175 · function

```
FSubobjectDataHandle USubobjectDataSubsystem::FindOrCreateAttachParentForComponent::__anon735c76bb0302(USceneComponent* ComponentToFind)
```

Лямбда AST · строки 175–185

```
174 Захват лямбды — [&ExistingHandles]
176 Перебор — for (const FSubobjectDataHandle& Handle : ExistingHandles)
178   Объявляет — const FSubobjectData* Data = Handle.GetData();
179   Если (Data && Data->GetComponentTemplate() == ComponentToFind)
181     Возвращает Handle
184 Возвращает FSubobjectDataHandle::InvalidHandle
```

<a id="sym-1107239"></a>

## USubobjectDataSubsystem::FindAttachParentForInheritedComponent

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 230 · function

```
FSubobjectDataHandle USubobjectDataSubsystem::FindAttachParentForInheritedComponent(UActorComponent * InActorComponent,const FSubobjectDataHandle & InStartData,UBlueprint * BP)
```

AST · строки 230–272

```
232 Объявляет — FSubobjectDataHandle OutHandle = FSubobjectDataHandle::InvalidHandle;
234 Если (InActorComponent)
236   Если (const FSubobjectData* ActorRootData = InStartData.GetData())
243     Если (ActorRootData->GetObjectForBlueprint(BP) == InActorComponent)
245       Записывает в OutHandle значение ActorRootData->GetHandle()
247     Иначе
247       Если (ActorRootData->GetComponentTemplate() == InActorComponent)
249         Записывает в OutHandle значение ActorRootData->GetHandle()
251       Иначе
254         Записывает в OutHandle значение ActorRootData->FindChildByObject(InActorComponent)
255         Если (!OutHandle.IsValid())
257           Объявляет — const TArray<FSubobjectDataHandle>& ChildHandles = ActorRootData->GetChildrenHandles();
258           Перебор — for (const FSubobjectDataHandle& Handle : ChildHandles)
260             Записывает в OutHandle значение FindAttachParentForInheritedComponent(InActorComponent, Handle, BP)
261             Если (OutHandle.IsValid())
263               Выходит из ближайшего цикла или switch — break;
271 Возвращает OutHandle
```

<a id="sym-1107240"></a>

## USubobjectDataSubsystem::GatherSubobjectData

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 274 · function

```
void USubobjectDataSubsystem::GatherSubobjectData(UObject * ObjectContext,TArray<FSubobjectDataHandle> & OutArray)
```

AST · строки 274–279

```
276 Объявляет — UE::Editor::FSubobjectEditorContext Context;
277 Записывает в Context.ObjectContext значение ObjectContext
278 Вызывает GatherSubobjectData(Context, OutArray)
```

<a id="sym-1107241"></a>

## USubobjectDataSubsystem::GatherSubobjectData

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 281 · function

```
void USubobjectDataSubsystem::GatherSubobjectData(const UE::Editor::FSubobjectEditorContext & Context,TArray<FSubobjectDataHandle> & OutArray)
```

AST · строки 281–499

```
283 Вызывает OutArray.Reset()
285 Перебор — for (const auto& Entry : SubsystemAdapters)
287   Если (Entry.Adapter->CanIntercept_GatherSubobjectData(Context))
289     Возвращает Entry.Adapter->GatherSubobjectData( Context, OutArray, [this]() { return this->CreateSubobjectData(); })
296 Если (!Context.ObjectContext)
298   Вызывает UE_LOGF(LogSubobjectSubsystem, Warning, "Could not gather subobject data, there was no context given!")
299   Завершает вызов без значения
302 Объявляет — const AActor* ActorContext = Cast<AActor>(Context.ObjectContext);
303 Если (!ActorContext)
305   Завершает вызов без значения
308 Объявляет — FSubobjectDataHandle RootActorHandle = CreateSubobjectData(Context.ObjectContext);
309 Вызывает OutArray.Add(RootActorHandle)
310 Объявляет — const FSubobjectData* RootActorDataPtr = RootActorHandle.GetData();
311 Вызывает check(RootActorDataPtr)
314 Объявляет — const bool bIsInstanced = RootActorDataPtr->IsInstancedActor();
317 Если (!bIsInstanced)
320   Объявляет — TArray<UActorComponent*> Components;
321   Вызывает ActorContext->GetComponents(Components)
323   Объявляет — USceneComponent* RootComponent = ActorContext->GetRootComponent();
324   Объявляет — FSubobjectDataHandle RootComponentHandle;
325   Если (RootComponent != nullptr)
327     Вызывает Components.Remove(RootComponent)
328     Объявляет — const FSubobjectDataHandle& ParentHandle = FindOrCreateAttachParentForComponent(RootComponent, RootActorHandle, OutArray);
329     Записывает в RootComponentHandle значение FactoryCreateSubobjectDataWithParent(RootComponent, ParentHandle)
330     Вызывает OutArray.Add(RootComponentHandle)
336   Перебор — for (UActorComponent* Component : Components)
338     Объявляет — const FSubobjectDataHandle& ParentHandle = FindOrCreateAttachParentForComponent(Component, RootActorHandle, OutArray);
340     Объявляет — FSubobjectDataHandle NewComponentHandle = FactoryCreateSubobjectDataWithParent( /* Context = */ Component, /* ParentHandle = */ ParentHandle );
345     Вызывает ensureMsgf(NewComponentHandle.IsValid(), TEXT("Gathering of native components failed!"))
346     Вызывает OutArray.Add(NewComponentHandle)
350   Объявляет — TArray<UBlueprintGeneratedClass*> ParentBPStack;
351   Вызывает UBlueprint::GetBlueprintHierarchyFromClass(ActorContext->GetClass(), ParentBPStack)
353   Объявляет — UBlueprint* ActorBP = (ParentBPStack.Num() > 0 && ParentBPStack[0]) ? Cast<UBlueprint>(ParentBPStack[0]->ClassGeneratedBy) : nullptr;
354   Вызывает ensure(ActorBP)
357   Цикл — for (int32 StackIndex = ParentBPStack.Num() - 1; StackIndex >= 0; --StackIndex)
359     Объявляет — USimpleConstructionScript* ParentSCS = ParentBPStack[StackIndex] ? ParentBPStack[StackIndex]->SimpleConstructionScript.Get() : nullptr;
361     Если (ParentSCS)
363       Объявляет — const TArray<USCS_Node*>& SCS_RootNodes = ParentSCS->GetRootNodes();
364       Цикл — for (int32 NodeIndex = 0; NodeIndex < SCS_RootNodes.Num(); ++NodeIndex)
366         Объявляет — USCS_Node* SCS_Node = SCS_RootNodes[NodeIndex];
367         Вызывает check(SCS_Node != nullptr)
370         Объявляет — FSubobjectDataHandle NewHandle;
371         Объявляет — FSubobjectData* NewData = nullptr;
373         Если (SCS_Node->ParentComponentOrVariableName != NAME_None)
375           Если (USceneComponent* ParentComponent = SCS_Node->GetParentComponentTemplate(ActorBP))
377             Объявляет — FSubobjectDataHandle ParentHandle = FindAttachParentForInheritedComponent(ParentComponent, RootActorHandle, ActorBP);
378             Если (ParentHandle.IsValid())
380               Записывает в NewHandle значение FactoryCreateInheritedBpSubobject(SCS_Node, ParentHandle, /* bIsInherited = */ StackIndex > 0, OutArray)
385         Иначе
387           Объявляет — FSubobjectDataHandle& ParentHandle = RootActorHandle;
389           Если (RootComponentHandle.IsValid() && SCS_Node->ComponentTemplate && SCS_Node->ComponentTemplate->IsA<USceneComponent>())
391             Записывает в ParentHandle значение RootComponentHandle
393           Записывает в NewHandle значение FactoryCreateInheritedBpSubobject(SCS_Node, ParentHandle, /* bIsInherited = */ StackIndex > 0, OutArray)
395         Записывает в NewData значение NewHandle.GetData()
398         Если (NewData && StackIndex > 0)
402           Вызывает NewData->GetObjectForBlueprint(ActorBP)
403           Перебор — for (FSubobjectDataHandle ChildHandle : NewData->GetChildrenHandles())
405             Объявляет — FSubobjectData* ChildData = ChildHandle.GetData();
406             Если (ensure(ChildData != nullptr))
408               Вызывает ChildData->GetObjectForBlueprint(ActorBP)
417   Вызывает OutArray.Sort([](const FSubobjectDataHandle& A, const FSubobjectDataHandle& B) { return A.GetData()->IsActor() || (A.GetData()->IsSceneComponent() && !B.GetData()->IsActor()); })
423 Иначе
426   Объявляет — TSet<UActorComponent*> ComponentsToAdd(ActorContext->GetComponents());
428   Объявляет — const bool bHideConstructionScriptComponentsInDetailsView = GetDefault<UBlueprintEditorSettings>()->bHideConstructionScriptComponentsInDetailsView;
429   Объявляет — auto ShouldAddInstancedActorComponent = [bHideConstructionScriptComponentsInDetailsView](UActorComponent* ActorComp, USceneComponent* ParentSceneComp) { // Exclude nested DSOs attached to BP-constructed instances, which are not mutable. return (ActorComp != nullptr && (!ActorComp->IsVisualizationComponent()) && (ActorComp->CreationMethod != EComponentCreationMethod::UserConstructionScript || !bHideConstructionScriptComponentsInDetailsView) && (ParentSceneComp == nullptr || !ParentSceneComp->IsCreatedByConstructionScript() || !ActorComp->HasAnyFlags(RF_DefaultSubObject))) && (ActorComp->CreationMethod != EComponentCreationMethod::Native || FComponentEditorUtils::GetPropertyForEditableNativeComponent(ActorComp)); };
440   Цикл — for (TSet<UActorComponent*>::TIterator It(ComponentsToAdd.CreateIterator()); It; ++It)
442     Объявляет — UActorComponent* ActorComp = *It;
443     Объявляет — USceneComponent* SceneComp = Cast<USceneComponent>(ActorComp);
444     Объявляет — USceneComponent* ParentSceneComp = SceneComp != nullptr ? SceneComp->GetAttachParent() : nullptr;
445     Если (!ShouldAddInstancedActorComponent(ActorComp, ParentSceneComp))
447       Вызывает It.RemoveCurrent()
451   Объявляет — TFunction<void(USceneComponent*, FSubobjectDataHandle)> AddInstancedComponentsRecursive = [&](USceneComponent* Component, FSubobjectDataHandle ParentHandle) { if (Component != nullptr) { for (USceneComponent* ChildComponent : Component->GetAttachChildren()) { if (ComponentsToAdd.Contains(ChildComponent) && ChildComponent->GetOwner() == Component->GetOwner()) { ComponentsToAdd.Remove(ChildComponent); FSubobjectDataHandle NewParentHandle = FactoryCreateSubobjectDataWithParent(ChildComponent, ParentHandle); OutArray.Add(NewParentHandle); AddInstancedComponentsRecursive(ChildComponent, NewParentHandle); } } } };
469   Объявляет — USceneComponent* RootComponent = ActorContext->GetRootComponent();
472   Если (RootComponent != nullptr)
475     Вызывает ComponentsToAdd.Remove(RootComponent)
478     Объявляет — FSubobjectDataHandle RootCompHandle = FactoryCreateSubobjectDataWithParent(RootComponent, RootActorHandle);
479     Вызывает OutArray.Add(RootCompHandle)
482     Вызывает AddInstancedComponentsRecursive(RootComponent, RootCompHandle)
486   Вызывает ComponentsToAdd.StableSort([](const UActorComponent& A, const UActorComponent& /* B */) { return A.IsA<USceneComponent>(); })
493   Перебор — for (UActorComponent* ActorComp : ComponentsToAdd)
496     Вызывает OutArray.Add(FactoryCreateSubobjectDataWithParent(ActorComp, RootActorHandle))
```

<a id="sym-1107242"></a>

## USubobjectDataSubsystem::GatherSubobjectData::__anon735c76bb0402

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 292 · function

```
USubobjectDataSubsystem::GatherSubobjectData::__anon735c76bb0402()
```

Лямбда AST · строки 292–292

```
292 Захват лямбды — [this]
292 Возвращает this->CreateSubobjectData()
```

<a id="sym-1107243"></a>

## USubobjectDataSubsystem::GatherSubobjectData::__anon735c76bb0502

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 418 · function

```
USubobjectDataSubsystem::GatherSubobjectData::__anon735c76bb0502(const FSubobjectDataHandle& A, const FSubobjectDataHandle& B)
```

Лямбда AST · строки 418–420

```
417 Захват лямбды — []
419 Возвращает A.GetData()->IsActor() || (A.GetData()->IsSceneComponent() && !B.GetData()->IsActor())
```

<a id="sym-1107244"></a>

## USubobjectDataSubsystem::GatherSubobjectData::__anon735c76bb0602

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 430 · function

```
USubobjectDataSubsystem::GatherSubobjectData::__anon735c76bb0602(UActorComponent* ActorComp, USceneComponent* ParentSceneComp)
```

Лямбда AST · строки 430–437

```
429 Захват лямбды — [bHideConstructionScriptComponentsInDetailsView]
432 Возвращает (ActorComp != nullptr && (!ActorComp->IsVisualizationComponent()) && (ActorComp->CreationMethod != EComponentCreationMethod::UserConstructionScript || !bHideConstructionScriptComponentsInDetailsView) && (ParentSceneComp == nullptr || !ParentSceneComp->IsCreatedByConstructionScript() || !ActorComp->HasAnyFlags(RF_DefaultSubObject))) && (ActorComp->CreationMethod != EComponentCreationMethod::Native || FComponentEditorUtils::GetPropertyForEditableNativeComponent(ActorComp))
```

<a id="sym-1107245"></a>

## USubobjectDataSubsystem::GatherSubobjectData::__anon735c76bb0702

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 452 · function

```
USubobjectDataSubsystem::GatherSubobjectData::__anon735c76bb0702(USceneComponent* Component, FSubobjectDataHandle ParentHandle)
```

Лямбда AST · строки 452–467

```
451 Захват лямбды — [&]
453 Если (Component != nullptr)
455   Перебор — for (USceneComponent* ChildComponent : Component->GetAttachChildren())
457     Если (ComponentsToAdd.Contains(ChildComponent) && ChildComponent->GetOwner() == Component->GetOwner())
459       Вызывает ComponentsToAdd.Remove(ChildComponent)
460       Объявляет — FSubobjectDataHandle NewParentHandle = FactoryCreateSubobjectDataWithParent(ChildComponent, ParentHandle);
461       Вызывает OutArray.Add(NewParentHandle)
463       Вызывает AddInstancedComponentsRecursive(ChildComponent, NewParentHandle)
```

<a id="sym-1107246"></a>

## USubobjectDataSubsystem::GatherSubobjectData::__anon735c76bb0802

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 487 · function

```
USubobjectDataSubsystem::GatherSubobjectData::__anon735c76bb0802(const UActorComponent& A, const UActorComponent& )
```

Лямбда AST · строки 487–489

```
486 Захват лямбды — []
488 Возвращает A.IsA<USceneComponent>()
```

<a id="sym-1107247"></a>

## USubobjectDataSubsystem::FindAllSubobjectData

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 501 · function

```
void USubobjectDataSubsystem::FindAllSubobjectData(FSubobjectData * InData,TSet<FSubobjectData * > & OutVisited) const
```

AST · строки 501–514

```
503 Если (!InData || OutVisited.Contains(InData))
505   Завершает вызов без значения
508 Вызывает OutVisited.Add(InData)
510 Перебор — for (FSubobjectDataHandle ChildHandle : InData->GetChildrenHandles())
512   Вызывает FindAllSubobjectData(ChildHandle.GetData(), OutVisited)
```

<a id="sym-1107248"></a>

## USubobjectDataSubsystem::K2_FindSubobjectDataFromHandle

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 516 · function

```
bool USubobjectDataSubsystem::K2_FindSubobjectDataFromHandle(const FSubobjectDataHandle & Handle,FSubobjectData & OutData) const
```

AST · строки 516–528

```
518 Объявляет — const FSubobjectData* Data = Handle.GetData();
519 Если (Data)
521   Записывает в OutData значение *Data
522   Возвращает true
524 Иначе
526   Возвращает false
```

<a id="sym-1107249"></a>

## USubobjectDataSubsystem::FindHandleForObject

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 530 · function

```
FSubobjectDataHandle USubobjectDataSubsystem::FindHandleForObject(const FSubobjectDataHandle & Context,const UObject * ObjectToFind,UBlueprint * BPContext) const
```

AST · строки 530–603

```
532 Если (Context.IsValid())
534   Если (const UActorComponent* ComponentToFind = Cast<UActorComponent>(ObjectToFind))
537     Если (BPContext && !ComponentToFind->IsTemplate())
540       Вызывает check(ComponentToFind->GetOwner() != nullptr)
541       Объявляет — UClass* OwnerClass = ComponentToFind->GetOwner()->GetClass();
544       Если (ComponentToFind->IsCreatedByConstructionScript())
547         Объявляет — TArray<UBlueprintGeneratedClass*> ParentBPStack;
548         Вызывает UBlueprint::GetBlueprintHierarchyFromClass(OwnerClass, ParentBPStack)
550         Цикл — for(int32 StackIndex = ParentBPStack.Num() - 1; StackIndex >= 0; --StackIndex)
552           Объявляет — USimpleConstructionScript* ParentSCS = ParentBPStack[StackIndex] ? ParentBPStack[StackIndex]->SimpleConstructionScript.Get() : nullptr;
553           Если (ParentSCS)
556             Перебор — for (USCS_Node* SCS_Node : ParentSCS->GetAllNodes())
558               Вызывает check(SCS_Node != nullptr)
559               Если (SCS_Node->GetVariableName() == ComponentToFind->GetFName())
562                 Записывает в ObjectToFind значение SCS_Node->ComponentTemplate
563                 Выходит из ближайшего цикла или switch — break;
569       Иначе
572         Объявляет — const AActor* CDO = Cast<AActor>(OwnerClass->GetDefaultObject());
573         Если (CDO)
576           Перебор — for (UActorComponent* ComponentTemplate : CDO->GetComponents())
578             Если (ComponentTemplate && ComponentTemplate->GetFName() == ComponentToFind->GetFName())
581               Записывает в ObjectToFind значение ComponentTemplate
582               Выходит из ближайшего цикла или switch — break;
590   Объявляет — TSet<FSubobjectData*> OutData;
591   Вызывает FindAllSubobjectData(Context.GetSharedDataPtr().Get(), OutData)
593   Перебор — for(FSubobjectData* CurData : OutData)
595     Если (CurData->GetObject() == ObjectToFind)
597       Возвращает CurData->GetHandle()
602 Возвращает FSubobjectDataHandle::InvalidHandle
```

<a id="sym-1107250"></a>

## GetModuleForCppCreation

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 605 · function

```
TSharedPtr<FModuleContextInfo> GetModuleForCppCreation()
```

AST · строки 605–666

```
607 Объявляет — TSharedPtr<FModuleContextInfo> OutModuleInfo;
609 Объявляет — TArray<TSharedPtr<FModuleContextInfo>> AvailableModules;
612 Объявляет — TArray<FModuleContextInfo> CurrentModules = GameProjectUtils::GetCurrentProjectModules();
613 Вызывает check(CurrentModules.Num())
615 Объявляет — TArray<FModuleContextInfo> CurrentPluginModules = GameProjectUtils::GetCurrentProjectPluginModules();
617 Вызывает CurrentModules.Append(MoveTemp(CurrentPluginModules))
619 Вызывает AvailableModules.Reserve(CurrentModules.Num())
620 Перебор — for (const FModuleContextInfo& ModuleInfo : CurrentModules)
622   Вызывает AvailableModules.Emplace(MakeShareable(new FModuleContextInfo(ModuleInfo)))
626 Объявляет — const FString ProjectName = FApp::GetProjectName();
630 Объявляет — TSharedPtr<FModuleContextInfo> ProjectModule;
631 Объявляет — TSharedPtr<FModuleContextInfo> RuntimeModule;
633 Перебор — for (const auto& AvailableModule : AvailableModules)
635   Если (AvailableModule->ModuleName == ProjectName)
637     Записывает в ProjectModule значение AvailableModule
640   Если (AvailableModule->ModuleType == EHostType::Runtime)
642     Записывает в RuntimeModule значение AvailableModule
646 Если (!OutModuleInfo.IsValid())
648   Если (ProjectModule.IsValid())
651     Записывает в OutModuleInfo значение ProjectModule
653   Иначе
653     Если (RuntimeModule.IsValid())
656       Записывает в OutModuleInfo значение RuntimeModule
658     Иначе
661       Записывает в OutModuleInfo значение AvailableModules[0]
665 Возвращает OutModuleInfo
```

<a id="sym-1107251"></a>

## USubobjectDataSubsystem::CreateNewCPPComponent

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 668 · function

```
UClass * USubobjectDataSubsystem::CreateNewCPPComponent(TSubclassOf<UActorComponent> ComponentClass,const FString & NewClassPath,const FString & NewClassName)
```

AST с фрагментами · строки 668–707

```
670 Объявляет — UClass* NewClass = nullptr;
672 Если (ComponentClass && !NewClassName.IsEmpty() && !NewClassPath.IsEmpty())
674   Объявляет — FString HeaderFilePath;
675   Объявляет — FString CppFilePath;
676   Объявляет — FText FailReason;
678   Объявляет — TSharedPtr<FModuleContextInfo> SelectedModuleInfo = GetModuleForCppCreation();
679   Объявляет — FNewClassInfo NewClassInfo(ComponentClass);
682   Объявляет — const TSet<FString>& DisallowedHeaderNames = FSourceCodeNavigation::GetSourceFileDatabase().GetDisallowedHeaderNames();
683   Объявляет — const GameProjectUtils::EAddCodeToProjectResult AddCodeResult = GameProjectUtils::AddCodeToProject( NewClassName, NewClassPath, *SelectedModuleInfo, NewClassInfo, DisallowedHeaderNames, /*out*/ HeaderFilePath, /*out*/ CppFilePath, /*out*/ FailReason );
695   Если (AddCodeResult == GameProjectUtils::EAddCodeToProjectResult::Succeeded)
697     Объявляет — FString AddedClassName = FString::Printf(TEXT("/Script/%s.%s"), *SelectedModuleInfo->ModuleName, *NewClassName);
698     Записывает в NewClass значение LoadClass<UActorComponent>(nullptr, *AddedClassName, nullptr, LOAD_None, nullptr)
700   Иначе
702     Вызывает UE_LOGF(LogSubobjectSubsystem, Error, "Failed to create a new CPP component: %ls", *FailReason.ToString())
706 Возвращает NewClass
```

<a id="sym-1107252"></a>

## USubobjectDataSubsystem::CreateNewBPComponent

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 709 · function

```
UClass * USubobjectDataSubsystem::CreateNewBPComponent(TSubclassOf<UActorComponent> ComponentClass,const FString & NewClassPath,const FString & NewClassName)
```

AST · строки 709–761

```
711 Объявляет — UClass* NewClass = nullptr;
713 Если (ComponentClass)
717   Если (!FKismetEditorUtilities::CanCreateBlueprintOfClass(ComponentClass))
719     Вызывает UE_LOGF(LogSubobjectSubsystem, Warning, "Failed to Create new BP Component: '%ls' is not a blueprintable class!", *ComponentClass->GetDisplayNameText().ToString())
721   Иначе
721     Если (NewClassName.IsEmpty())
723       Вызывает UE_LOGF(LogSubobjectSubsystem, Warning, "Failed to Create new BP Component: An NewClassName was given!")
725     Иначе
725       Если (NewClassPath.IsEmpty())
727         Вызывает UE_LOGF(LogSubobjectSubsystem, Warning, "Failed to Create new BP Component: An invalid class path was given!")
729       Иначе
731         Объявляет — const FString PackagePath = NewClassPath / NewClassName;
734         Если (UObject* ExistingObject = StaticFindObject(UObject::StaticClass(), nullptr, *PackagePath))
736           Вызывает UE_LOGF(LogSubobjectSubsystem, Warning, "Failed to Create new BP Component: A class with a name '%ls' already exists!", *PackagePath)
737           Возвращает nullptr
740         Если (UPackage* Package = CreatePackage(*PackagePath))
743           Если (UBlueprint* NewBP = FKismetEditorUtilities::CreateBlueprint(ComponentClass, Package, FName(*NewClassName), BPTYPE_Normal, UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass()))
746             Вызывает FAssetRegistryModule::AssetCreated(NewBP)
749             Вызывает Package->MarkPackageDirty()
750             Записывает в NewClass значение NewBP->GeneratedClass
755 Иначе
757   Вызывает UE_LOGF(LogSubobjectSubsystem, Warning, "Failed to Create new BP Component: ComponentClass is required!")
760 Возвращает NewClass
```

<a id="sym-1107253"></a>

## SaveSCSCurrentState

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 763 · function

```
void SaveSCSCurrentState(USimpleConstructionScript * SCSObj)
```

AST · строки 763–769

```
765 Если (SCSObj)
767   Вызывает SCSObj->SaveToTransactionBuffer()
```

<a id="sym-1107254"></a>

## ConformTransformRelativeToParent

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 771 · function

```
void ConformTransformRelativeToParent(USceneComponent * SceneComponentTemplate,const USceneComponent * ParentSceneComponent)
```

AST · строки 771–803

```
774 Объявляет — FTransform ComponentToWorld(SceneComponentTemplate->GetRelativeRotation(), SceneComponentTemplate->GetRelativeLocation(), SceneComponentTemplate->GetRelativeScale3D());
775 Объявляет — FTransform ParentToWorld = (SceneComponentTemplate->GetAttachSocketName() != NAME_None) ? ParentSceneComponent->GetSocketTransform(SceneComponentTemplate->GetAttachSocketName(), RTS_World) : ParentSceneComponent->GetComponentToWorld();
776 Объявляет — FTransform RelativeTM = ComponentToWorld.GetRelativeTransform(ParentToWorld);
779 Если (!SceneComponentTemplate->IsUsingAbsoluteLocation())
781   Вызывает SceneComponentTemplate->SetRelativeLocation_Direct(RelativeTM.GetTranslation())
785 Если (!SceneComponentTemplate->IsUsingAbsoluteRotation())
787   Объявляет — FRotator RelativeRotation = RelativeTM.Rotator();
790   Если (RelativeRotation == FRotator{ 0.0, 0.0, -0.0 })
792     Записывает в RelativeRotation значение FRotator{ 0.0 }
795   Вызывает SceneComponentTemplate->SetRelativeRotation_Direct(RelativeRotation)
799 Если (!SceneComponentTemplate->IsUsingAbsoluteScale())
801   Вызывает SceneComponentTemplate->SetRelativeScale3D_Direct(RelativeTM.GetScale3D())
```

<a id="sym-1107255"></a>

## USubobjectDataSubsystem::FindSceneRootForSubobject

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 805 · function

```
FSubobjectDataHandle USubobjectDataSubsystem::FindSceneRootForSubobject(const FSubobjectDataHandle & InHandle) const
```

AST · строки 805–846

```
807 Если (!InHandle.IsValid())
809   Возвращает FSubobjectDataHandle::InvalidHandle
812 Перебор — for (const auto& Entry : SubsystemAdapters)
814   Если (Entry.Adapter->CanIntercept_FindSceneRootForSubobject(InHandle))
816     Возвращает Entry.Adapter->FindSceneRootForSubobject(InHandle)
820 Объявляет — FSubobjectDataHandle ActorHandle = InHandle;
821 Объявляет — FSubobjectData* ActorData = ActorHandle.GetData();
824 Цикл с условием — while (ActorData && !ActorData->IsActor())
826   Записывает в ActorHandle значение ActorData->GetParentHandle()
827   Записывает в ActorData значение ActorHandle.GetData()
831 Если (ensure(ActorData && ActorData->IsActor()))
833   Объявляет — TArray<FSubobjectDataHandle> ChildHandles = ActorData->GetChildrenHandles();
834   Перебор — for(const FSubobjectDataHandle& ChildHandle : ChildHandles)
836     Объявляет — FSubobjectData* ChildData = ChildHandle.GetData();
837     Если (ChildData && ChildData->IsDefaultSceneRoot())
839       Возвращает ChildHandle
845 Возвращает ActorHandle
```

<a id="sym-1107256"></a>

## USubobjectDataSubsystem::FindParentForNewSubobject

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 848 · function

```
FSubobjectDataHandle USubobjectDataSubsystem::FindParentForNewSubobject(const UObject * NewSubobject,const FSubobjectDataHandle & SelectedParent)
```

AST · строки 848–908

```
850 Объявляет — FSubobjectDataHandle TargetParentHandle = SelectedParent;
851 Вызывает check(TargetParentHandle.IsValid())
852 Объявляет — FSubobjectData* TargetParentData = TargetParentHandle.GetData();
855 Цикл с условием — while(TargetParentHandle.IsValid() && TargetParentData->IsChildActorSubtreeObject())
857   Записывает в TargetParentHandle значение TargetParentData->GetParentHandle()
858   Записывает в TargetParentData значение TargetParentHandle.GetData()
859   Вызывает check(TargetParentData)
862 Если (const USceneComponent* NewSceneComponent = Cast<USceneComponent>(NewSubobject))
864   Если (TargetParentData)
866     Если (TargetParentData->IsActor())
868       Объявляет — AActor* TargetActor = TargetParentData->GetMutableObject<AActor>();
869       Вызывает check(TargetActor)
870       Объявляет — USceneComponent* TargetRootComp = TargetActor ? TargetActor->GetDefaultAttachComponent() : nullptr;
872       Объявляет — FSubobjectDataHandle RootComponentHandle = FactoryCreateSubobjectDataWithParent( TargetRootComp ? Cast<UObject>(TargetRootComp) : Cast<UObject>(TargetActor), TargetParentData->GetHandle() );
877       Если (RootComponentHandle.IsValid())
879         Записывает в TargetParentHandle значение RootComponentHandle
880         Объявляет — const USceneComponent* CastTargetToSceneComponent = Cast<USceneComponent>(TargetParentData->GetComponentTemplate());
881         Если (CastTargetToSceneComponent == nullptr || !NewSceneComponent->CanAttachAsChild(CastTargetToSceneComponent, NAME_None))
883           Записывает в TargetParentHandle значение FindSceneRootForSubobject(SelectedParent)
887     Иначе
887       Если (TargetParentData->IsComponent())
889         Объявляет — const USceneComponent* CastTargetToSceneComponent = Cast<USceneComponent>(TargetParentData->GetComponentTemplate());
890         Если (CastTargetToSceneComponent == nullptr || !NewSceneComponent->CanAttachAsChild(CastTargetToSceneComponent, NAME_None))
892           Записывает в TargetParentHandle значение FindSceneRootForSubobject(SelectedParent)
896   Иначе
898     Записывает в TargetParentHandle значение FindSceneRootForSubobject(SelectedParent)
901 Иначе
904   Записывает в TargetParentHandle значение GetActorRootHandle(SelectedParent)
907 Возвращает TargetParentHandle
```

<a id="sym-1107257"></a>

## USubobjectDataSubsystem::GetActorRootHandle

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 910 · function

```
FSubobjectDataHandle USubobjectDataSubsystem::GetActorRootHandle(const FSubobjectDataHandle & StartingHandle)
```

AST · строки 910–942

```
912 Объявляет — FSubobjectDataHandle CurrentHandle = StartingHandle;
913 Объявляет — FSubobjectData* CurrentData = CurrentHandle.GetData();
915 Объявляет — TSet<FSubobjectDataHandle> VisitedHandles;
916 Вызывает VisitedHandles.Add(StartingHandle)
918 Цикл с условием — while (CurrentData && !CurrentData->IsActor())
920   Записывает в CurrentHandle значение CurrentData->GetParentHandle()
921   Записывает в CurrentData значение CurrentHandle.GetData()
924   Если (VisitedHandles.Contains(CurrentHandle))
926     Объявляет — const UObject* CurrentObj = CurrentData ? CurrentData->GetObject() : nullptr;
928     Вызывает ensureMsgf( false, TEXT("[%hs] Duplicate visits when getting that actor's root handle! Exiting to prevent an infinite loop. Duplicate object: '%s' Flags: %s"), __func__, *GetNameSafe(CurrentObj), *LexToString(CurrentObj ? CurrentObj->GetFlags() : RF_NoFlags))
935     Выходит из ближайшего цикла или switch — break;
938   Вызывает VisitedHandles.Add(CurrentHandle)
941 Возвращает CurrentHandle
```

<a id="sym-1107258"></a>

## USubobjectDataSubsystem::AddNewSubobject

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 944 · function

```
FSubobjectDataHandle USubobjectDataSubsystem::AddNewSubobject(const FAddNewSubobjectParams & Params,FText & FailReason)
```

AST · строки 944–1233

```
946 Объявляет — FSubobjectDataHandle NewDataHandle = FSubobjectDataHandle::InvalidHandle;
948 Если (!Params.ParentHandle.IsValid() || !Params.NewClass)
950   Возвращает NewDataHandle
953 Объявляет — UClass* NewClass = Params.NewClass;
954 Объявляет — UObject* Asset = Params.AssetOverride;
955 Объявляет — const FSubobjectDataHandle& ParentObjHandle = Params.ParentHandle;
957 Если (NewClass->ClassWithin && NewClass->ClassWithin != UObject::StaticClass())
959   Записывает в FailReason значение LOCTEXT("AddComponentFailed", "Cannot add components that have \"Within\" markup")
960   Возвращает NewDataHandle
965 Если (!NewClass->IsChildOf(UActorComponent::StaticClass()))
967   Объявляет — FFormatNamedArguments Arguments;
968   Вызывает Arguments.Add(TEXT("ClassName"), NewClass->GetDisplayNameText())
969   Записывает в FailReason значение FText::Format(LOCTEXT("AddComponentFailed_InvalidClassType", "Cannot add a subobject of class '{ClassName}'"), Arguments)
970   Возвращает NewDataHandle
973 Объявляет — FName TemplateVariableName;
974 Объявляет — const USCS_Node* SCSNode = Cast<const USCS_Node>(Asset);
975 Объявляет — UActorComponent* ComponentTemplate = (SCSNode ? ToRawPtr(SCSNode->ComponentTemplate) : Cast<UActorComponent>(Asset));
977 Если (SCSNode)
979   Записывает в TemplateVariableName значение SCSNode->GetVariableName()
980   Записывает в Asset значение nullptr
982 Иначе
982   Если (ComponentTemplate)
984     Записывает в Asset значение nullptr
988 Вызывает check(Params.ParentHandle.IsValid())
994 Объявляет — UBlueprint* Blueprint = Params.BlueprintContext;
995 Объявляет — const FSubobjectDataHandle& ParentActorRootHandle = GetActorRootHandle(ParentObjHandle);
996 Если (!Blueprint)
999   Записывает в Blueprint значение ParentObjHandle.GetData()->GetBlueprintBeingEdited()
1002 Если (Blueprint)
1004   Если (Blueprint->SimpleConstructionScript == nullptr)
1006     Объявляет — FFormatNamedArguments Arguments;
1007     Вызывает Arguments.Add(TEXT("BlueprintName"), FText::FromString(Blueprint->GetName()))
1008     Записывает в FailReason значение FText::Format(LOCTEXT("AddComponentFailed_NoSCS", "Cannot add a component to Blueprint '{BlueprintName}' because it has no construction script " "(it may be a const, level-script, interface, macro, or function-library Blueprint)."), Arguments)
1011     Возвращает NewDataHandle
1013   Вызывает Blueprint->Modify()
1014   Вызывает SaveSCSCurrentState(Blueprint->SimpleConstructionScript)
1015   Объявляет — UActorComponent* NewComponent = nullptr;
1018   Объявляет — const bool bMarkBlueprintModified = false;
1020   Объявляет — FName NewVariableName;
1021   Если (ComponentTemplate)
1023     Если (!TemplateVariableName.IsNone())
1025       Записывает в NewVariableName значение TemplateVariableName
1027     Иначе
1029       Объявляет — FString TemplateName = ComponentTemplate->GetName();
1030       Записывает в NewVariableName значение (TemplateName.EndsWith(USimpleConstructionScript::ComponentTemplateNameSuffix) ? FName(*TemplateName.LeftChop(USimpleConstructionScript::ComponentTemplateNameSuffix.Len())) : ComponentTemplate->GetFName())
1035   Иначе
1035     Если (Asset)
1037       Записывает в NewVariableName значение *FComponentEditorUtils::GenerateValidVariableNameFromAsset(Asset, nullptr)
1040   Объявляет — USCS_Node* NewSCSNode = Blueprint->SimpleConstructionScript->CreateNode(NewClass, NewVariableName);
1041   Вызывает NewSCSNode->Modify()
1042   Записывает в NewComponent значение NewSCSNode->ComponentTemplate
1045   Если (Asset)
1047     Вызывает FComponentAssetBrokerage::AssignAssetToComponent(NewComponent, Asset)
1050   Объявляет — FSubobjectDataHandle TargetAttachmentHandle = FindParentForNewSubobject(NewComponent, ParentObjHandle);
1051   Объявляет — FSubobjectData* TargetAttachment = TargetAttachmentHandle.GetData();
1052   Вызывает check(TargetAttachment)
1056   Записывает в NewDataHandle значение FactoryCreateSubobjectDataWithParent(NewSCSNode, TargetAttachment->GetHandle())
1059   Вызывает AttachSubobject(TargetAttachment->GetHandle(), NewDataHandle)
1062   Объявляет — const FName VariableName = NewSCSNode->GetVariableName();
1063   Если (VariableName != NAME_None)
1065     Вызывает FBlueprintEditorUtils::ValidateBlueprintChildVariables(Blueprint, VariableName)
1068   Если (ComponentTemplate)
1070     Вызывает UEngine::CopyPropertiesForUnrelatedObjects(ComponentTemplate, NewComponent)
1071     Вызывает NewComponent->UpdateComponentToWorld()
1074   Если (Params.bConformTransformToParent)
1076     Если (USceneComponent* AsSceneComp = Cast<USceneComponent>(NewComponent))
1079       Если (const USceneComponent* ParentSceneComp = CastChecked<USceneComponent>(TargetAttachment->GetComponentTemplate(), ECastCheckedType::NullAllowed))
1081         Вызывает ConformTransformRelativeToParent(AsSceneComp, ParentSceneComp)
1088   Если (!Params.bSkipMarkBlueprintModified)
1090     Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
1093 Иначе
1095   Объявляет — FSubobjectData* ParentObjData = ParentObjHandle.GetData();
1097   Вызывает check(ParentObjData)
1100   Если (ComponentTemplate)
1102     Объявляет — UActorComponent* NewComponent = FComponentEditorUtils::DuplicateComponent(ComponentTemplate);
1104     Записывает в NewDataHandle значение FactoryCreateSubobjectDataWithParent(NewComponent, ParentObjData->GetHandle())
1106   Иначе
1108     Объявляет — AActor* ActorInstance = ParentObjData->GetMutableActorContext();
1111     Если (!ActorInstance)
1113       Объявляет — const FSubobjectDataHandle& ActorRootHandle = GetActorRootHandle(ParentObjData->GetHandle());
1114       Если (FSubobjectData* ActorInstanceData = ActorRootHandle.GetData())
1116         Записывает в ActorInstance значение ActorInstanceData->GetMutableActorContext()
1120     Если (ActorInstance)
1122       Вызывает ActorInstance->Modify()
1125       Объявляет — FName NewComponentName = NAME_None;
1126       Если (Asset)
1128         Записывает в NewComponentName значение *FComponentEditorUtils::GenerateValidVariableNameFromAsset(Asset, ActorInstance)
1130       Иначе
1132         Записывает в NewComponentName значение *FComponentEditorUtils::GenerateValidVariableName(NewClass, ActorInstance)
1136       Объявляет — TInlineComponentArray<UActorComponent*> PreInstanceComponents;
1137       Вызывает ActorInstance->GetComponents(PreInstanceComponents)
1140       Объявляет — UActorComponent* NewInstanceComponent = NewObject<UActorComponent>(ActorInstance, NewClass, NewComponentName, RF_Transactional);
1143       Если (USceneComponent* NewSceneComponent = Cast<USceneComponent>(NewInstanceComponent))
1147         Если ((ParentObjData->IsActor() && ParentObjData->GetChildrenHandles().IsEmpty()) || ActorInstance->GetRootComponent() == nullptr)
1150           Вызывает ActorInstance->SetRootComponent(NewSceneComponent)
1152         Иначе
1154           Объявляет — USceneComponent* AttachTo = Cast<USceneComponent>(ParentObjData->GetMutableComponentTemplate());
1155           Если (AttachTo && AttachTo->IsTemplate())
1157             Объявляет — UActorComponent** ArchetypeAttachment = PreInstanceComponents.FindByPredicate([AttachTo](const UActorComponent* A) { return A && A->GetArchetype() == AttachTo; });
1162             Записывает в AttachTo значение ArchetypeAttachment ? CastChecked<USceneComponent>(*ArchetypeAttachment) : nullptr
1165           Если (AttachTo == nullptr)
1167             Записывает в AttachTo значение ActorInstance->GetRootComponent()
1169           Вызывает check(AttachTo != nullptr)
1172           Если (AttachTo->Mobility == EComponentMobility::Movable)
1174             Записывает в NewSceneComponent->Mobility значение EComponentMobility::Movable
1176           Иначе
1176             Если (AttachTo->Mobility == EComponentMobility::Stationary && NewSceneComponent->Mobility == EComponentMobility::Static)
1178               Записывает в NewSceneComponent->Mobility значение EComponentMobility::Stationary
1181           Вызывает NewSceneComponent->AttachToComponent(AttachTo, FAttachmentTransformRules::SnapToTargetNotIncludingScale)
1186       Если (Asset)
1188         Вызывает FComponentAssetBrokerage::AssignAssetToComponent(NewInstanceComponent, Asset)
1192       Вызывает ActorInstance->AddInstanceComponent(NewInstanceComponent)
1193       Вызывает NewInstanceComponent->OnComponentCreated()
1194       Вызывает NewInstanceComponent->RegisterComponent()
1197       Объявляет — TInlineComponentArray<UActorComponent*> PostInstanceComponents;
1198       Вызывает ActorInstance->GetComponents(PostInstanceComponents)
1199       Перебор — for (UActorComponent* ActorComponent : PostInstanceComponents)
1201         Если (!ActorComponent->IsRegistered() && ActorComponent->bAutoRegister && IsValidChecked(ActorComponent) && !PreInstanceComponents.Contains(ActorComponent))
1203           Вызывает ActorComponent->RegisterComponent()
1208       Вызывает ActorInstance->RerunConstructionScripts()
1211       Если (IsValidChecked(NewInstanceComponent))
1214         Записывает в NewDataHandle значение FactoryCreateSubobjectDataWithParent(NewInstanceComponent, ParentObjData->GetHandle())
1217       Вызывает BroadcastInstanceChanges()
1219     Иначе
1221       Записывает в FailReason значение LOCTEXT("AddComponentFailed_Inherited", "Cannot add components within an Inherited hierarchy")
1227 Если (const FSubobjectData* NewData = NewDataHandle.GetData())
1229   Вызывает OnNewSubobjectAdded_Delegate.Broadcast(*NewData)
1232 Возвращает NewDataHandle
```

<a id="sym-1107259"></a>

## USubobjectDataSubsystem::AddNewSubobject::__anon735c76bb0902

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1158 · function

```
USubobjectDataSubsystem::AddNewSubobject::__anon735c76bb0902(const UActorComponent* A)
```

Лямбда AST · строки 1158–1160

```
1157 Захват лямбды — [AttachTo]
1159 Возвращает A && A->GetArchetype() == AttachTo
```

<a id="sym-1107260"></a>

## USubobjectDataSubsystem::DeleteSubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1235 · function

```
int32 USubobjectDataSubsystem::DeleteSubobjects(const FSubobjectDataHandle & ContextHandle,const TArray<FSubobjectDataHandle> & SubobjectsToDelete,FSubobjectDataHandle & OutComponentToSelect,UBlueprint * BPContext,bool bForce)
```

AST · строки 1235–1424

```
1237 Объявляет — int32 NumDeletedSubobjects = 0;
1239 Если (!ContextHandle.IsValid() || SubobjectsToDelete.Num() == 0)
1241   Возвращает NumDeletedSubobjects
1243 Объявляет — const FSubobjectData* SubobjectData = ContextHandle.GetData();
1244 Если (!SubobjectData)
1246   Возвращает NumDeletedSubobjects
1249 Перебор — for (const auto& Entry : SubsystemAdapters)
1251   Если (Entry.Adapter->CanIntercept_DeleteSubobjects(ContextHandle, SubobjectsToDelete, BPContext, bForce))
1253     Записывает в NumDeletedSubobjects значение Entry.Adapter->DeleteSubobjects( ContextHandle, SubobjectsToDelete)
1256     Возвращает NumDeletedSubobjects
1260 Объявляет — UObject* ContextObj = SubobjectData->GetMutableObject();
1261 Вызывает check(ContextObj)
1263 Вызывает ContextObj->Modify()
1265 Если (BPContext)
1267   Перебор — for (const FSubobjectDataHandle& Handle : SubobjectsToDelete)
1269     Если (Handle.IsValid())
1271       Если (const FSubobjectData* Data = Handle.GetData())
1273         Если (!Data->CanDelete() && !bForce)
1275           Вызывает UE_LOGF(LogSubobjectSubsystem, Warning, "Cannot delete subobject '%ls' from '%ls'!", *Data->GetDisplayString(), *BPContext->GetFullName())
1276           Переходит к следующей итерации — continue;
1279         Объявляет — USCS_Node* SCS_Node = Data->GetSCSNode();
1281         Если (SCS_Node)
1283           Объявляет — USimpleConstructionScript* SCS = SCS_Node->GetSCS();
1284           Вызывает BPContext->Modify()
1285           Вызывает SaveSCSCurrentState(SCS)
1287           Вызывает FBlueprintEditorUtils::RemoveVariableNodes(BPContext, Data->GetVariableName())
1290           Объявляет — TArray<UK2Node_ComponentBoundEvent*> EventNodes;
1291           Вызывает FKismetEditorUtilities::FindAllBoundEventsForComponent(BPContext, SCS_Node->GetVariableName(), EventNodes)
1292           Если (EventNodes.Num() > 0)
1295             Объявляет — FCompilerResultsLog LogResults;
1296             Объявляет — FMessageLog MessageLog("BlueprintLog");
1299             Перебор — for (UK2Node_ComponentBoundEvent* Node : EventNodes)
1301               Вызывает LogResults.Error(*LOCTEXT("RemoveBoundEvent_Error", "The component that @@ was bound to has been deleted! This node is no longer valid").ToString(), Node)
1305             Вызывает MessageLog.NewPage(LOCTEXT("RemoveBoundEvent_Error_Label", "Removed Owner of Component Bound Event"))
1306             Вызывает MessageLog.AddMessages(LogResults.Messages)
1307             Вызывает MessageLog.Notify(LOCTEXT("RemoveBoundEvent_Error_Msg", "Removed Owner of Component Bound Event"))
1310             Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(EventNodes[0])
1314           Вызывает SCS->RemoveNodeAndPromoteChildren(SCS_Node)
1315           Операция — ++NumDeletedSubobjects
1318           Вызывает SCS_Node->SetOnNameChanged(FSCSNodeNameChanged())
1324           Если (!Data->IsDefaultSceneRoot() && SCS_Node->ComponentTemplate != nullptr)
1326             Объявляет — const FName TemplateName = SCS_Node->ComponentTemplate->GetFName();
1327             Объявляет — const FString RemovedName = SCS_Node->GetVariableName().ToString() + TEXT("_REMOVED_") + FGuid::NewGuid().ToString();
1329             Вызывает SCS_Node->ComponentTemplate->Modify()
1330             Вызывает SCS_Node->ComponentTemplate->Rename(*RemovedName, /*NewOuter =*/nullptr, REN_DontCreateRedirectors)
1332             Объявляет — TArray<UObject*> ArchetypeInstances;
1333             Объявляет — auto DestroyArchetypeInstances = [&ArchetypeInstances, &RemovedName](UActorComponent* ComponentTemplate) { ComponentTemplate->GetArchetypeInstances(ArchetypeInstances); for (UObject* ArchetypeInstance : ArchetypeInstances) { if (!ArchetypeInstance->HasAllFlags(RF_ArchetypeObject | RF_InheritableComponentTemplate)) { CastChecked<UActorComponent>(ArchetypeInstance)->DestroyComponent(); ArchetypeInstance->Rename(*RemovedName, nullptr, REN_DontCreateRedirectors); } } };
1346             Вызывает DestroyArchetypeInstances(SCS_Node->ComponentTemplate)
1348             Если (BPContext)
1351               Объявляет — TArray<UClass*> ChildrenOfClass;
1352               Вызывает GetDerivedClasses(BPContext->GeneratedClass, ChildrenOfClass)
1354               Перебор — for (UClass* ChildClass : ChildrenOfClass)
1356                 Объявляет — UBlueprintGeneratedClass* BPChildClass = CastChecked<UBlueprintGeneratedClass>(ChildClass);
1358                 Если (UActorComponent* Component = (UActorComponent*)FindObjectWithOuter(BPChildClass, UActorComponent::StaticClass(), TemplateName))
1360                   Вызывает Component->Modify()
1361                   Вызывает Component->Rename(*RemovedName, /*NewOuter =*/nullptr, REN_DontCreateRedirectors)
1363                   Вызывает DestroyArchetypeInstances(Component)
1368           Иначе
1368             Если (!bForce)
1370               Вызывает UE_LOGF(LogSubobjectSubsystem, Warning, "Cannot remove subobject '%ls' because it is the default scene root!", *Data->GetDisplayString())
1373           Если (Data->IsDefaultSceneRoot())
1377             Вызывает SCS_Node->SetVariableName(USceneComponent::GetDefaultSceneRootVariableName())
1385   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(BPContext)
1387 Иначе
1389   Объявляет — TArray<UActorComponent*> ComponentsToDelete;
1390   Перебор — for(const FSubobjectDataHandle& Handle : SubobjectsToDelete)
1392     Если (Handle.IsValid())
1394       Если (const FSubobjectData* Data = Handle.GetData())
1396         Если (!Data->CanDelete())
1398           Вызывает UE_LOGF(LogSubobjectSubsystem, Warning, "Cannot delete subobject '%ls' from '%ls'!", *Data->GetDisplayString(), *ContextObj->GetFullName())
1399           Переходит к следующей итерации — continue;
1402         Если (UActorComponent* Template = Data->GetMutableComponentTemplate())
1404           Вызывает ComponentsToDelete.Add(Template)
1411   Если (!ComponentsToDelete.IsEmpty())
1413     Объявляет — UActorComponent* ActorComponentToSelect = nullptr;
1414     Записывает в NumDeletedSubobjects значение FComponentEditorUtils::DeleteComponents(ComponentsToDelete, ActorComponentToSelect)
1415     Если (ActorComponentToSelect)
1417       Записывает в OutComponentToSelect значение FindHandleForObject(ContextHandle, ActorComponentToSelect)
1419     Вызывает BroadcastInstanceChanges()
1423 Возвращает NumDeletedSubobjects
```

<a id="sym-1107261"></a>

## USubobjectDataSubsystem::DeleteSubobjects::__anon735c76bb0a02

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1334 · function

```
USubobjectDataSubsystem::DeleteSubobjects::__anon735c76bb0a02(UActorComponent* ComponentTemplate)
```

Лямбда AST · строки 1334–1344

```
1333 Захват лямбды — [&ArchetypeInstances, &RemovedName]
1335 Вызывает ComponentTemplate->GetArchetypeInstances(ArchetypeInstances)
1336 Перебор — for (UObject* ArchetypeInstance : ArchetypeInstances)
1338   Если (!ArchetypeInstance->HasAllFlags(RF_ArchetypeObject | RF_InheritableComponentTemplate))
1340     Вызывает CastChecked<UActorComponent>(ArchetypeInstance)->DestroyComponent()
1341     Вызывает ArchetypeInstance->Rename(*RemovedName, nullptr, REN_DontCreateRedirectors)
```

<a id="sym-1107262"></a>

## USubobjectDataSubsystem::DeleteSubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1426 · function

```
int32 USubobjectDataSubsystem::DeleteSubobjects(const FSubobjectDataHandle & ContextHandle,const TArray<FSubobjectDataHandle> & SubobjectsToDelete,UBlueprint * BPContext)
```

AST · строки 1426–1430

```
1428 Объявляет — FSubobjectDataHandle Dummy;
1429 Возвращает DeleteSubobjects(ContextHandle, SubobjectsToDelete, Dummy, BPContext)
```

<a id="sym-1107263"></a>

## USubobjectDataSubsystem::K2_DeleteSubobjectFromInstance

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1432 · function

```
int32 USubobjectDataSubsystem::K2_DeleteSubobjectFromInstance(const FSubobjectDataHandle & ContextHandle,const FSubobjectDataHandle & SubobjectToDelete)
```

Возвращает результат DeleteSubobject с аргументами ContextHandle, SubobjectToDelete. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1432–1435

```
1434 Возвращает DeleteSubobject(ContextHandle, SubobjectToDelete)
```

<a id="sym-1107264"></a>

## USubobjectDataSubsystem::K2_DeleteSubobjectsFromInstance

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1437 · function

```
int32 USubobjectDataSubsystem::K2_DeleteSubobjectsFromInstance(const FSubobjectDataHandle & ContextHandle,const TArray<FSubobjectDataHandle> & SubobjectsToDelete)
```

Возвращает результат DeleteSubobjects с аргументами ContextHandle, SubobjectsToDelete. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1437–1440

```
1439 Возвращает DeleteSubobjects(ContextHandle, SubobjectsToDelete)
```

<a id="sym-1107265"></a>

## USubobjectDataSubsystem::DeleteSubobject

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1442 · function

```
int32 USubobjectDataSubsystem::DeleteSubobject(const FSubobjectDataHandle & ContextHandle,const FSubobjectDataHandle & SubobjectToDelete,UBlueprint * BPContext)
```

AST · строки 1442–1446

```
1444 Объявляет — TArray<FSubobjectDataHandle> Handles { SubobjectToDelete };
1445 Возвращает DeleteSubobjects(ContextHandle, Handles, BPContext)
```

<a id="sym-1107266"></a>

## USubobjectDataSubsystem::RenameSubobject

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1448 · function

```
bool USubobjectDataSubsystem::RenameSubobject(const FSubobjectDataHandle & Handle,const FText & InNewName)
```

AST · строки 1448–1521

```
1450 Объявляет — FText OutErrorMessage;
1451 Если (!IsValidRename(Handle, InNewName, OutErrorMessage))
1453   Возвращает false
1456 Объявляет — const FSubobjectData* Data = Handle.GetData();
1457 Если (!Data)
1459   Возвращает false
1463 Если (AActor* Actor = Data->GetMutableObject<AActor>())
1465   Если (Actor->IsActorLabelEditable() && !InNewName.ToString().Equals(Actor->GetActorLabel(), ESearchCase::CaseSensitive))
1467     Объявляет — const FScopedTransaction Transaction(LOCTEXT("SCSEditorRenameActorTransaction", "Rename Actor"));
1468     Вызывает FActorLabelUtilities::RenameExistingActor(Actor, InNewName.ToString())
1469     Возвращает true
1474 Если (UActorComponent* ComponentInstance = Data->GetMutableComponentTemplate())
1476   Объявляет — UBlueprint* BP = Data->GetBlueprint();
1477   Объявляет — const FString DesiredName = InNewName.ToString();
1478   Объявляет — auto ValidateNameInBP = [BP](const FString& DesiredName) { return FKismetNameValidator(BP).IsValid(DesiredName) == EValidatorResult::Ok ? FName(DesiredName) : FBlueprintEditorUtils::FindUniqueKismetName(BP, DesiredName); };
1486   Если (Data->IsInstancedComponent())
1490     Объявляет — const FString NewNameAsString = BP ? ValidateNameInBP(DesiredName).ToString() : FBlueprintEditorUtils::ReplaceInvalidBlueprintNameCharactersInline(DesiredName);
1495     Если (StaticFindObject(UObject::StaticClass(), ComponentInstance->GetOuter(), *NewNameAsString) == nullptr)
1497       Объявляет — const ERenameFlags RenameFlags = REN_DontCreateRedirectors;
1498       Вызывает ComponentInstance->Rename(*NewNameAsString, nullptr, RenameFlags)
1501     Возвращает true
1505   Если (BP)
1508     Объявляет — USCS_Node* SCSNode = Data->GetSCSNode();
1509     Если (SCSNode && SCSNode->GetVariableName().ToString().Equals(DesiredName))
1511       Возвращает true
1514     Объявляет — const FName ValidatedNewName = ValidateNameInBP(DesiredName);
1515     Вызывает FBlueprintEditorUtils::RenameComponentMemberVariable(BP, SCSNode, ValidatedNewName)
1516     Возвращает true
1520 Возвращает false
```

<a id="sym-1107267"></a>

## USubobjectDataSubsystem::RenameSubobject::__anon735c76bb0b02

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1479 · function

```
USubobjectDataSubsystem::RenameSubobject::__anon735c76bb0b02(const FString& DesiredName)
```

Лямбда AST · строки 1479–1483

```
1478 Захват лямбды — [BP]
1480 Возвращает FKismetNameValidator(BP).IsValid(DesiredName) == EValidatorResult::Ok ? FName(DesiredName) : FBlueprintEditorUtils::FindUniqueKismetName(BP, DesiredName)
```

<a id="sym-1107268"></a>

## USubobjectDataSubsystem::ChangeSubobjectClass

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1523 · function

```
bool USubobjectDataSubsystem::ChangeSubobjectClass(const FSubobjectDataHandle & Handle,const UClass * NewClass)
```

AST · строки 1523–1782

```
1525 Если (!GetAllowNativeComponentClassOverrides())
1527   Возвращает false
1530 Объявляет — const FSubobjectData* Data = Handle.GetData();
1531 Если (Data && Data->IsNativeComponent())
1534   Если (UActorComponent* ComponentTemplate = Data->GetMutableComponentTemplate())
1536     Если (UBlueprint* BlueprintObj = Data->GetBlueprint())
1538       Объявляет — UClass* BaseClass = ComponentTemplate->GetClass();
1540       Если (const FBPComponentClassOverride* Override = BlueprintObj->ComponentClassOverrides.FindByKey(ComponentTemplate->GetFName()))
1542         Объявляет — AActor* Owner = ComponentTemplate->GetOwner();
1543         Объявляет — AActor* OwnerArchetype = CastChecked<AActor>(Owner->GetArchetype());
1544         Если (UActorComponent* ArchetypeComponent = Cast<UActorComponent>((UObject*)FindObjectWithOuter(OwnerArchetype, UActorComponent::StaticClass(), ComponentTemplate->GetFName())))
1546           Записывает в BaseClass значение ArchetypeComponent->GetClass()
1550       Если (!NewClass->IsChildOf(BaseClass))
1552         Возвращает false
1555       Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetComponentClassOverride", "Set Component Class Override"));
1557       Объявляет — const FName ComponentTemplateName = ComponentTemplate->GetFName();
1559       Вызывает BlueprintObj->Modify()
1561       Если (FBPComponentClassOverride* Override = BlueprintObj->ComponentClassOverrides.FindByKey(ComponentTemplateName))
1563         Объявляет — bool bRemoveEntry = false;
1564         Объявляет — bool bFoundOverride = false;
1566         Объявляет — UBlueprint* ParentBP = UBlueprint::GetBlueprintFromClass(Cast<UBlueprintGeneratedClass>(BlueprintObj->ParentClass));
1567         Цикл с условием — while (ParentBP)
1569           Если (FBPComponentClassOverride* ParentOverride = BlueprintObj->ComponentClassOverrides.FindByKey(ComponentTemplateName))
1571             Записывает в bRemoveEntry значение (ParentOverride->ComponentClass == NewClass)
1572             Записывает в bFoundOverride значение true
1573             Выходит из ближайшего цикла или switch — break;
1576         Если (!bFoundOverride)
1578           Записывает в bRemoveEntry значение (ComponentTemplate->GetClass() == NewClass)
1580         Если (bRemoveEntry)
1582           Вызывает BlueprintObj->ComponentClassOverrides.RemoveAllSwap([ComponentTemplateName](const FBPComponentClassOverride& CCOverride) { return (CCOverride.ComponentName == ComponentTemplateName); })
1583           Если (UBlueprintGeneratedClass* Class = Cast<UBlueprintGeneratedClass>(BlueprintObj->GeneratedClass))
1585             Вызывает Class->Modify()
1586             Вызывает Class->ComponentClassOverrides.RemoveAllSwap([ComponentTemplateName](const FBPComponentClassOverride& CCOverride) { return (CCOverride.ComponentName == ComponentTemplateName); })
1589         Иначе
1591           Записывает в Override->ComponentClass значение NewClass
1594       Иначе
1596         Вызывает BlueprintObj->ComponentClassOverrides.Emplace(FBPComponentClassOverride(ComponentTemplateName, NewClass))
1597         Если (UBlueprintGeneratedClass* Class = Cast<UBlueprintGeneratedClass>(BlueprintObj->GeneratedClass))
1599           Вызывает Class->Modify()
1600           Вызывает Class->ComponentClassOverrides.Emplace(FBPComponentClassOverride(ComponentTemplateName, NewClass))
1605       Операция — struct FSubobjectClassChange : public FCommandChange { FSubobjectClassChange(FGuid InOperationGuid, FName InTemplateName, const UClass* InApplyClass, const UClass* InRevertClass) : OperationGuid(InOperationGuid) , TemplateName(InTemplateName) , ApplyClass(InApplyClass) , RevertClass(InRevertClass) { } // Utility function to assemble the name of the object in the transient package to use as template from replacement static FString MakeReplacementName(const FString& CurrentName, UObject* SubobjectOuter, const TCHAR* ReplaceName, FGuid OperationGuid) { return FString::Printf(TEXT("%s_%s_%s_%d"), *CurrentName, ReplaceName, *OperationGuid.ToString(), SubobjectOuter->GetUniqueID()); } // Swaps out all of the supplied subobject instances with objects of the new class void SwapObjects(TArrayView<UObject*> SubobjectInstances, const TCHAR* ReplaceName, const UClass* NewClass, TArrayView<UObject*> ReplacementTemplates = TArrayView<UObject*>()) { TMap<UObject*, UObject*> ReferenceReplacementMap; const FString TemplateNameStr = TemplateName.ToString(); for (int32 ObjectIndex = 0; ObjectIndex < SubobjectInstances.Num(); ++ObjectIndex) { UObject* Subobject = SubobjectInstances[ObjectIndex]; UObject* SubobjectOuter = Subobject->GetOuter(); const EObjectFlags SubobjectFlags = Subobject->GetFlags(); bool bWasRegistered = false; if (UActorComponent* Comp = Cast<UActorComponent>(Subobject)) { bWasRegistered = Comp->IsRegistered(); if (bWasRegistered) { Comp->UnregisterComponent(); } } Subobject->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional); Subobject->MarkAsGarbage(); UObject* NewInstance = nullptr; UObject* ReplaceTemplate = nullptr; if (ReplacementTemplates.Num() > 0) { ReplaceTemplate = ReplacementTemplates[ObjectIndex]; } else { ReplaceTemplate = static_cast<UObject*>(FindObjectWithOuter(GetTransientPackage(), nullptr, *MakeReplacementName(TemplateNameStr, SubobjectOuter, ReplaceName, OperationGuid))); } if (ReplaceTemplate) { NewInstance = StaticDuplicateObject(ReplaceTemplate, SubobjectOuter, TemplateName); } else { // Fallback if our replacement template was lost NewInstance = NewObject<UObject>(SubobjectOuter, NewClass, TemplateName, SubobjectFlags); UEngine::CopyPropertiesForUnrelatedObjects(Subobject, NewInstance); } if (bWasRegistered) { CastChecked<UActorComponent>(NewInstance)->RegisterComponent(); } ReferenceReplacementMap.Add(Subobject, NewInstance); FArchiveReplaceOrClearExternalReferences<UObject> ReplaceAr(SubobjectOuter, ReferenceReplacementMap, SubobjectOuter->GetOutermost()); } GEngine->NotifyToolsOfObjectReplacement(ReferenceReplacementMap); } void SwapObjects(UObject* Object, const bool bApply) { const TCHAR* ReplaceName = (bApply ? TEXT("REPLACEMENT") : TEXT("REPLACED")); const UClass* CurrentClass = (bApply ? ApplyClass : RevertClass); const UClass* NewClass = (bApply ? RevertClass : ApplyClass); UBlueprint* BP = CastChecked<UBlueprint>(Object); UObject* Template = static_cast<UObject*>(FindObjectWithOuter(BP->GeneratedClass->GetDefaultObject(), nullptr, TemplateName)); ensure(Template && Template->GetClass() == CurrentClass); TArray<UObject*> ArchetypeInstances; Template->GetArchetypeInstances(ArchetypeInstances); ArchetypeInstances.Add(Template); SwapObjects(ArchetypeInstances, ReplaceName, NewClass); FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(BP); } virtual void Apply(UObject* Object) override { SwapObjects(Object, true); } virtual void Revert(UObject* Object) override { SwapObjects(Object, false); } virtual void AddReferencedObjects(FReferenceCollector& Collector) override { Collector.AddReferencedObject(ApplyClass); Collector.AddReferencedObject(RevertClass); } virtual FString ToString() const override { return FString(); } FGuid OperationGuid; FName TemplateName; TObjectPtr<const UClass> ApplyClass; TObjectPtr<const UClass> RevertClass; }
1730       Операция — struct FDummySubobjectClassChange : FCommandChange { virtual void Apply(UObject* Object) override {} virtual void Revert(UObject* Object) override {} virtual FString ToString() const override { return FString(); } }
1737       Объявляет — const FGuid OperationGuid = FGuid::NewGuid();
1738       Объявляет — const FString CurrentName = ComponentTemplate->GetName();
1740       Объявляет — TArray<UObject*> ArchetypeInstances;
1741       Вызывает ComponentTemplate->GetArchetypeInstances(ArchetypeInstances)
1742       Вызывает ArchetypeInstances.Add(ComponentTemplate)
1744       Объявляет — TArray<UObject*> ReplacementObjects;
1745       Вызывает ReplacementObjects.Reserve(ArchetypeInstances.Num())
1747       Перебор — for (UObject* ArchetypeInstance : ArchetypeInstances)
1749         Вызывает GUndo->StoreUndo(ArchetypeInstance, MakeUnique<FDummySubobjectClassChange>())
1751         Объявляет — UObject* SubobjectOuter = ArchetypeInstance->GetOuter();
1752         Вызывает SubobjectOuter->Modify()
1755         Объявляет — const FString ReplacementName = FSubobjectClassChange::MakeReplacementName(CurrentName, SubobjectOuter, TEXT("REPLACEMENT"), OperationGuid);
1756         Объявляет — const FString ReplacedName = FSubobjectClassChange::MakeReplacementName(CurrentName, SubobjectOuter, TEXT("REPLACED"), OperationGuid);
1759         Объявляет — TGuardValue<ITransaction*> SuppressTransaction(GUndo, nullptr);
1760         Объявляет — UObject* NewInstance = NewObject<UObject>(GetTransientOuterForRename(const_cast<UClass*>(NewClass)), NewClass, *ReplacementName, ArchetypeInstance->GetFlags());
1762         Вызывает UEngine::CopyPropertiesForUnrelatedObjects(ArchetypeInstance, NewInstance)
1763         Вызывает ReplacementObjects.Add(NewInstance)
1765         Вызывает StaticDuplicateObject(ArchetypeInstance, GetTransientOuterForRename(const_cast<UClass*>(NewClass)), *ReplacedName)
1769       Объявляет — TUniquePtr<FSubobjectClassChange> SubobjectClassChange = MakeUnique<FSubobjectClassChange>(OperationGuid, ComponentTemplate->GetFName(), ComponentTemplate->GetClass(), NewClass);
1770       Вызывает SubobjectClassChange->SwapObjects(ArchetypeInstances, TEXT("REPLACEMENT"), NewClass, ReplacementObjects)
1772       Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(BlueprintObj)
1774       Вызывает GUndo->StoreUndo(BlueprintObj, MoveTemp(SubobjectClassChange))
1776       Возвращает true
1781 Возвращает false
```

<a id="sym-1107269"></a>

## USubobjectDataSubsystem::ChangeSubobjectClass::__anon735c76bb0c02

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1582 · function

```
USubobjectDataSubsystem::ChangeSubobjectClass::__anon735c76bb0c02(const FBPComponentClassOverride& CCOverride)
```

Лямбда AST · строки 1582–1582

```
1582 Захват лямбды — [ComponentTemplateName]
1582 Возвращает (CCOverride.ComponentName == ComponentTemplateName)
```

<a id="sym-1107270"></a>

## USubobjectDataSubsystem::ChangeSubobjectClass::__anon735c76bb0d02

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1586 · function

```
USubobjectDataSubsystem::ChangeSubobjectClass::__anon735c76bb0d02(const FBPComponentClassOverride& CCOverride)
```

Лямбда AST · строки 1586–1586

```
1586 Захват лямбды — [ComponentTemplateName]
1586 Возвращает (CCOverride.ComponentName == ComponentTemplateName)
```

<a id="sym-1107271"></a>

## USubobjectDataSubsystem::ChangeSubobjectClass::FSubobjectClassChange::FSubobjectClassChange

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1607 · function

```
USubobjectDataSubsystem::ChangeSubobjectClass::FSubobjectClassChange::FSubobjectClassChange(FGuid InOperationGuid,FName InTemplateName,const UClass * InApplyClass,const UClass * InRevertClass)
```

AST · строки 1607–1613

```
1608 Инициализирует — : OperationGuid(InOperationGuid) , TemplateName(InTemplateName) , ApplyClass(InApplyClass) , RevertClass(InRevertClass)
1612 Пустое тело функции.
```

<a id="sym-1107272"></a>

## USubobjectDataSubsystem::ChangeSubobjectClass::FSubobjectClassChange::MakeReplacementName

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1616 · function

```
FString USubobjectDataSubsystem::ChangeSubobjectClass::FSubobjectClassChange::MakeReplacementName(const FString & CurrentName,UObject * SubobjectOuter,const TCHAR * ReplaceName,FGuid OperationGuid)
```

AST · строки 1616–1619

```
1618 Возвращает FString::Printf(TEXT("%s_%s_%s_%d"), *CurrentName, ReplaceName, *OperationGuid.ToString(), SubobjectOuter->GetUniqueID())
```

<a id="sym-1107273"></a>

## USubobjectDataSubsystem::ChangeSubobjectClass::FSubobjectClassChange::SwapObjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1622 · function

```
void USubobjectDataSubsystem::ChangeSubobjectClass::FSubobjectClassChange::SwapObjects(TArrayView<UObject * > SubobjectInstances,const TCHAR * ReplaceName,const UClass * NewClass,TArrayView<UObject * > ReplacementTemplates=TArrayView<UObject * > ())
```

AST · строки 1622–1679

```
1624 Объявляет — TMap<UObject*, UObject*> ReferenceReplacementMap;
1625 Объявляет — const FString TemplateNameStr = TemplateName.ToString();
1627 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < SubobjectInstances.Num(); ++ObjectIndex)
1629   Объявляет — UObject* Subobject = SubobjectInstances[ObjectIndex];
1630   Объявляет — UObject* SubobjectOuter = Subobject->GetOuter();
1631   Объявляет — const EObjectFlags SubobjectFlags = Subobject->GetFlags();
1633   Объявляет — bool bWasRegistered = false;
1634   Если (UActorComponent* Comp = Cast<UActorComponent>(Subobject))
1636     Записывает в bWasRegistered значение Comp->IsRegistered()
1637     Если (bWasRegistered)
1639       Вызывает Comp->UnregisterComponent()
1643   Вызывает Subobject->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional)
1644   Вызывает Subobject->MarkAsGarbage()
1646   Объявляет — UObject* NewInstance = nullptr;
1647   Объявляет — UObject* ReplaceTemplate = nullptr;
1648   Если (ReplacementTemplates.Num() > 0)
1650     Записывает в ReplaceTemplate значение ReplacementTemplates[ObjectIndex]
1652   Иначе
1654     Записывает в ReplaceTemplate значение static_cast<UObject*>(FindObjectWithOuter(GetTransientPackage(), nullptr, *MakeReplacementName(TemplateNameStr, SubobjectOuter, ReplaceName, OperationGuid)))
1657   Если (ReplaceTemplate)
1659     Записывает в NewInstance значение StaticDuplicateObject(ReplaceTemplate, SubobjectOuter, TemplateName)
1661   Иначе
1664     Записывает в NewInstance значение NewObject<UObject>(SubobjectOuter, NewClass, TemplateName, SubobjectFlags)
1665     Вызывает UEngine::CopyPropertiesForUnrelatedObjects(Subobject, NewInstance)
1668   Если (bWasRegistered)
1670     Вызывает CastChecked<UActorComponent>(NewInstance)->RegisterComponent()
1673   Вызывает ReferenceReplacementMap.Add(Subobject, NewInstance)
1675   Объявляет — FArchiveReplaceOrClearExternalReferences<UObject> ReplaceAr(SubobjectOuter, ReferenceReplacementMap, SubobjectOuter->GetOutermost());
1678 Вызывает GEngine->NotifyToolsOfObjectReplacement(ReferenceReplacementMap)
```

<a id="sym-1107274"></a>

## USubobjectDataSubsystem::ChangeSubobjectClass::FSubobjectClassChange::SwapObjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1681 · function

```
void USubobjectDataSubsystem::ChangeSubobjectClass::FSubobjectClassChange::SwapObjects(UObject * Object,const bool bApply)
```

AST · строки 1681–1698

```
1683 Объявляет — const TCHAR* ReplaceName = (bApply ? TEXT("REPLACEMENT") : TEXT("REPLACED"));
1684 Объявляет — const UClass* CurrentClass = (bApply ? ApplyClass : RevertClass);
1685 Объявляет — const UClass* NewClass = (bApply ? RevertClass : ApplyClass);
1687 Объявляет — UBlueprint* BP = CastChecked<UBlueprint>(Object);
1688 Объявляет — UObject* Template = static_cast<UObject*>(FindObjectWithOuter(BP->GeneratedClass->GetDefaultObject(), nullptr, TemplateName));
1689 Вызывает ensure(Template && Template->GetClass() == CurrentClass)
1691 Объявляет — TArray<UObject*> ArchetypeInstances;
1692 Вызывает Template->GetArchetypeInstances(ArchetypeInstances)
1693 Вызывает ArchetypeInstances.Add(Template)
1695 Вызывает SwapObjects(ArchetypeInstances, ReplaceName, NewClass)
1697 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(BP)
```

<a id="sym-1107275"></a>

## USubobjectDataSubsystem::ChangeSubobjectClass::FSubobjectClassChange::Apply

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1700 · function

```
void USubobjectDataSubsystem::ChangeSubobjectClass::FSubobjectClassChange::Apply(UObject * Object)
```

Передаёт управление SwapObjects с аргументами Object, true. Сам вызов записан как отдельная инструкция.

AST · строки 1700–1703

```
1702 Вызывает SwapObjects(Object, true)
```

<a id="sym-1107276"></a>

## USubobjectDataSubsystem::ChangeSubobjectClass::FSubobjectClassChange::Revert

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1705 · function

```
void USubobjectDataSubsystem::ChangeSubobjectClass::FSubobjectClassChange::Revert(UObject * Object)
```

Передаёт управление SwapObjects с аргументами Object, false. Сам вызов записан как отдельная инструкция.

AST · строки 1705–1708

```
1707 Вызывает SwapObjects(Object, false)
```

<a id="sym-1107277"></a>

## USubobjectDataSubsystem::ChangeSubobjectClass::FSubobjectClassChange::AddReferencedObjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1710 · function

```
void USubobjectDataSubsystem::ChangeSubobjectClass::FSubobjectClassChange::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1710–1714

```
1712 Вызывает Collector.AddReferencedObject(ApplyClass)
1713 Вызывает Collector.AddReferencedObject(RevertClass)
```

<a id="sym-1107278"></a>

## USubobjectDataSubsystem::ChangeSubobjectClass::FSubobjectClassChange::ToString

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1716 · function

```
FString USubobjectDataSubsystem::ChangeSubobjectClass::FSubobjectClassChange::ToString() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1716–1719

```
1718 Возвращает FString()
```

<a id="sym-1107279"></a>

## USubobjectDataSubsystem::ChangeSubobjectClass::FDummySubobjectClassChange::Apply

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1732 · function

```
void USubobjectDataSubsystem::ChangeSubobjectClass::FDummySubobjectClassChange::Apply(UObject * Object)
```

AST · строки 1732–1732

```
1732 Пустое тело функции.
```

<a id="sym-1107280"></a>

## USubobjectDataSubsystem::ChangeSubobjectClass::FDummySubobjectClassChange::Revert

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1733 · function

```
void USubobjectDataSubsystem::ChangeSubobjectClass::FDummySubobjectClassChange::Revert(UObject * Object)
```

AST · строки 1733–1733

```
1733 Пустое тело функции.
```

<a id="sym-1107281"></a>

## USubobjectDataSubsystem::ChangeSubobjectClass::FDummySubobjectClassChange::ToString

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1734 · function

```
FString USubobjectDataSubsystem::ChangeSubobjectClass::FDummySubobjectClassChange::ToString() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1734–1734

```
1734 Возвращает FString()
```

<a id="sym-1107282"></a>

## USubobjectDataSubsystem::ReparentSubobject

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1784 · function

```
bool USubobjectDataSubsystem::ReparentSubobject(const FReparentSubobjectParams & Params,const FSubobjectDataHandle & ToReparentHandle)
```

AST · строки 1784–1790

```
1786 Объявляет — TArray<FSubobjectDataHandle> Handles;
1787 Вызывает Handles.Add(ToReparentHandle)
1789 Возвращает ReparentSubobjects(Params, Handles)
```

<a id="sym-1107283"></a>

## USubobjectDataSubsystem::MakeNewSceneRoot

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1792 · function

```
bool USubobjectDataSubsystem::MakeNewSceneRoot(const FSubobjectDataHandle & Context,const FSubobjectDataHandle & DroppedNewSceneRootHandle,UBlueprint * Blueprint)
```

AST · строки 1792–1963

```
1794 Если (!ensure(Context.IsValid()) || !ensure(DroppedNewSceneRootHandle.IsValid()))
1796   Вызывает UE_LOGF(LogSubobjectSubsystem, Warning, "Failed to make new scene root: Invalid context or scene root handle!")
1797   Возвращает false
1800 Объявляет — FSubobjectData* DroppedNewSceneRootData = DroppedNewSceneRootHandle.GetData();
1802 Объявляет — FSubobjectDataHandle StartingRootHandle = FindSceneRootForSubobject(Context);
1803 Объявляет — FSubobjectData* StartingRootData = StartingRootHandle.GetData();
1805 Объявляет — bool bWasDefaultSceneRoot = StartingRootData && StartingRootData->IsDefaultSceneRoot();
1807 Объявляет — FSubobjectDataHandle OldSceneRoot = FSubobjectDataHandle::InvalidHandle;
1809 Если (Blueprint)
1811   Вызывает check(Blueprint && Blueprint->SimpleConstructionScript)
1814   Если (DroppedNewSceneRootData->GetBlueprint() != Blueprint)
1816     Объявляет — UActorComponent* ComponentTemplate = DroppedNewSceneRootData->GetMutableComponentTemplate();
1817     Вызывает check(ComponentTemplate)
1818     Объявляет — FAddNewSubobjectParams Params;
1819     Записывает в Params.NewClass значение ComponentTemplate->GetClass()
1820     Записывает в Params.BlueprintContext значение Blueprint
1821     Записывает в Params.AssetOverride значение nullptr
1822     Записывает в Params.ParentHandle значение Context
1823     Объявляет — FText FailReason;
1826     Объявляет — FSubobjectDataHandle ClonedHandle = AddNewSubobject(Params, FailReason);
1827     Вызывает check(ClonedHandle.IsValid())
1828     Объявляет — UActorComponent* ClonedComponent = ClonedHandle.GetData()->GetMutableComponentTemplate();
1829     Вызывает check(ClonedComponent)
1832     Вызывает UEngine::CopyPropertiesForUnrelatedObjects(ComponentTemplate, ClonedComponent)
1834     Записывает в DroppedNewSceneRootData значение ClonedHandle.GetData()
1835     Вызывает check(DroppedNewSceneRootData->IsValid())
1838   Если (DroppedNewSceneRootData->GetParentHandle().IsValid() && DroppedNewSceneRootData->GetBlueprint() == Blueprint)
1841     Если (USceneComponent* SceneComponentTemplate = Cast<USceneComponent>(DroppedNewSceneRootData->GetMutableComponentTemplate()))
1844       Вызывает SceneComponentTemplate->Modify()
1847       Вызывает SceneComponentTemplate->SetupAttachment(SceneComponentTemplate->GetAttachParent(), NAME_None)
1849       Если (USCS_Node* SCS_Node = DroppedNewSceneRootData->GetSCSNode())
1851         Вызывает SCS_Node->Modify()
1852         Записывает в SCS_Node->AttachToName значение NAME_None
1856       Объявляет — const FVector OldRelativeLocation = SceneComponentTemplate->GetRelativeLocation();
1857       Объявляет — const FRotator OldRelativeRotation = SceneComponentTemplate->GetRelativeRotation();
1860       Вызывает SceneComponentTemplate->SetRelativeLocation(FVector::ZeroVector)
1861       Вызывает SceneComponentTemplate->SetRelativeRotation(FRotator::ZeroRotator)
1864       Объявляет — TArray<UObject*> ArchetypeInstances;
1865       Вызывает SceneComponentTemplate->GetArchetypeInstances(ArchetypeInstances)
1866       Объявляет — FDetachmentTransformRules DetachmentTransformRules(EDetachmentRule::KeepWorld, EDetachmentRule::KeepWorld, EDetachmentRule::KeepRelative, true);
1867       Цикл — for (int32 InstanceIndex = 0; InstanceIndex < ArchetypeInstances.Num(); ++InstanceIndex)
1869         Объявляет — USceneComponent* SceneComponentInstance = Cast<USceneComponent>(ArchetypeInstances[InstanceIndex]);
1870         Если (SceneComponentInstance != nullptr)
1873           Вызывает SceneComponentInstance->DetachFromComponent(DetachmentTransformRules)
1876           Вызывает FComponentEditorUtils::ApplyDefaultValueChange(SceneComponentInstance, SceneComponentInstance->GetRelativeLocation_DirectMutable(), OldRelativeLocation, SceneComponentTemplate->GetRelativeLocation())
1877           Вызывает FComponentEditorUtils::ApplyDefaultValueChange(SceneComponentInstance, SceneComponentInstance->GetRelativeRotation_DirectMutable(), OldRelativeRotation, SceneComponentTemplate->GetRelativeRotation())
1880           Объявляет — AActor* Owner = SceneComponentInstance->GetOwner();
1881           Если (Owner)
1883             Вызывает Owner->Modify()
1884             Вызывает Owner->SetRootComponent(SceneComponentInstance)
1891     Вызывает DetachSubobject(DroppedNewSceneRootData->GetParentHandle(), DroppedNewSceneRootData->GetHandle())
1894   Вызывает check(StartingRootData && (bWasDefaultSceneRoot || StartingRootData->CanReparent()))
1897   Вызывает Blueprint->SimpleConstructionScript->RemoveNode(StartingRootData->GetSCSNode(), /*bValidateSceneRootNodes=*/false)
1900   Записывает в OldSceneRoot значение StartingRootData->GetHandle()
1903   Вызывает Blueprint->SimpleConstructionScript->AddNode(DroppedNewSceneRootData->GetSCSNode())
1906   Если (OldSceneRoot.IsValid())
1908     Вызывает check(DroppedNewSceneRootData->CanReparent())
1911     Вызывает AttachSubobject(DroppedNewSceneRootData->GetHandle(), OldSceneRoot)
1912     Объявляет — FSubobjectData* OldData = OldSceneRoot.GetData();
1916     Если (OldData->GetSCSNode() == Blueprint->SimpleConstructionScript->GetDefaultSceneRootNode())
1918       Объявляет — TArray<FSubobjectDataHandle> ToDelete { OldSceneRoot };
1919       Объявляет — FSubobjectDataHandle NewSelection = FSubobjectDataHandle::InvalidHandle;
1920       Вызывает DeleteSubobjects(Context, ToDelete, NewSelection, Blueprint, /* bForce */ true)
1924 Иначе
1927   Если (DroppedNewSceneRootData->HasParent())
1929     Вызывает DetachSubobject(DroppedNewSceneRootData->GetParentHandle(), DroppedNewSceneRootData->GetHandle())
1933   Записывает в OldSceneRoot значение StartingRootHandle
1935   Если (OldSceneRoot.IsValid())
1938     Если (bWasDefaultSceneRoot)
1941       Объявляет — UActorComponent* OldRootInstance = OldSceneRoot.GetData()->GetMutableComponentTemplate();
1942       Вызывает OldRootInstance->Modify()
1943       Вызывает OldRootInstance->DestroyComponent(!bWasDefaultSceneRoot)
1946       Объявляет — AActor* ActorContext = Context.GetData()->GetMutableActorContext();
1947       Вызывает ActorContext->SetRootComponent(CastChecked<USceneComponent>(DroppedNewSceneRootData->GetMutableComponentTemplate()))
1950     Иначе
1952       Объявляет — FReparentSubobjectParams Params;
1953       Записывает в Params.BlueprintContext значение nullptr
1954       Записывает в Params.ActorPreviewContext значение nullptr
1955       Записывает в Params.NewParentHandle значение DroppedNewSceneRootHandle
1957       Вызывает ReparentSubobject(Params, OldSceneRoot)
1962 Возвращает true
```

<a id="sym-1107284"></a>

## USubobjectDataSubsystem::ReparentSubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 1965 · function

```
bool USubobjectDataSubsystem::ReparentSubobjects(const FReparentSubobjectParams & Params,const TArray<FSubobjectDataHandle> & HandlesToMove)
```

AST · строки 1965–2113

```
1967 Если (!Params.NewParentHandle.IsValid())
1969   Вызывает UE_LOGF(LogSubobjectSubsystem, Warning, "Failed to reparent: Invalid parent handle when reparenting!")
1970   Возвращает false
1973 Объявляет — FSubobjectData* NewParentData = Params.NewParentHandle.GetData();
1975 Если (!ensureMsgf(NewParentData, TEXT("There was no valid parent data given! Exiting...")))
1977   Возвращает false
1980 Если (Params.BlueprintContext)
1982   Если (!Params.ActorPreviewContext)
1984     Вызывает UE_LOGF(LogSubobjectSubsystem, Warning, "Failed to reparent: In a blueprint context there must be an actor preview!")
1985     Возвращает false
1988   Перебор — for (const FSubobjectDataHandle& HandleToMove : HandlesToMove)
1990     Объявляет — FSubobjectData* DroppedData = HandleToMove.GetSharedDataPtr().Get();
1991     Если (DroppedData->GetBlueprint() != Params.BlueprintContext)
1993       Объявляет — UActorComponent* ComponentTemplate = DroppedData->GetMutableComponentTemplate();
1994       Вызывает check(ComponentTemplate)
1996       Объявляет — FAddNewSubobjectParams AddNewParms;
1997       Записывает в AddNewParms.BlueprintContext значение Params.BlueprintContext
1998       Записывает в AddNewParms.NewClass значение ComponentTemplate->GetClass()
1999       Записывает в AddNewParms.ParentHandle значение NewParentData->GetHandle()
2002       Объявляет — FText FailReason;
2003       Объявляет — FSubobjectDataHandle ClonedSubobject = AddNewSubobject(AddNewParms, FailReason);
2004       Вызывает check(ClonedSubobject.IsValid())
2006       Объявляет — FSubobjectData* ClonedData = ClonedSubobject.GetSharedDataPtr().Get();
2007       Объявляет — UActorComponent* ClonedComponent = ClonedData->GetMutableComponentTemplate();
2009       Вызывает UEngine::CopyPropertiesForUnrelatedObjects(ComponentTemplate, ClonedComponent)
2011     Иначе
2013       Объявляет — USceneComponent* SceneComponentTemplate = Cast<USceneComponent>(DroppedData->GetMutableComponentTemplate());
2015       Объявляет — FVector OldRelativeLocation, OldRelativeScale3D;
2016       Объявляет — FRotator OldRelativeRotation;
2017       Если (SceneComponentTemplate)
2019         Записывает в OldRelativeLocation значение SceneComponentTemplate->GetRelativeLocation()
2020         Записывает в OldRelativeRotation значение SceneComponentTemplate->GetRelativeRotation()
2021         Записывает в OldRelativeScale3D значение SceneComponentTemplate->GetRelativeScale3D()
2024       Объявляет — FSubobjectDataHandle OldParentHandle = DroppedData->GetParentHandle();
2025       Объявляет — FSubobjectData* OldParentData = OldParentHandle.IsValid() ? OldParentHandle.GetSharedDataPtr().Get() : nullptr;
2027       Если (OldParentData)
2029         Вызывает DetachSubobject(OldParentHandle, DroppedData->GetHandle())
2031         Если (SceneComponentTemplate)
2034           Вызывает SceneComponentTemplate->Modify()
2037           Вызывает SceneComponentTemplate->SetupAttachment(SceneComponentTemplate->GetAttachParent(), NAME_None)
2038           Объявляет — USCS_Node* SCS_Node = DroppedData->GetSCSNode();
2039           Если (SCS_Node)
2041             Вызывает SCS_Node->Modify()
2042             Записывает в SCS_Node->AttachToName значение NAME_None
2046           Объявляет — const USceneComponent* InstancedSceneComponent = Cast<USceneComponent>(DroppedData->FindMutableComponentInstanceInActor(Params.ActorPreviewContext));
2047           Если (InstancedSceneComponent && InstancedSceneComponent->IsRegistered())
2050             Объявляет — const FTransform& ComponentToWorld = InstancedSceneComponent->GetComponentToWorld();
2051             Вызывает SceneComponentTemplate->SetRelativeTransform_Direct(ComponentToWorld)
2057       Вызывает AttachSubobject(NewParentData->GetHandle(), DroppedData->GetHandle())
2060       Объявляет — USceneComponent* ParentSceneComponent = Cast<USceneComponent>(NewParentData->FindMutableComponentInstanceInActor(Params.ActorPreviewContext));
2061       Если (SceneComponentTemplate && ParentSceneComponent && ParentSceneComponent->IsRegistered())
2063         Вызывает ConformTransformRelativeToParent(SceneComponentTemplate, ParentSceneComponent)
2067       Если (SceneComponentTemplate)
2069         Объявляет — TArray<UObject*> InstancedSceneComponents;
2070         Вызывает SceneComponentTemplate->GetArchetypeInstances(InstancedSceneComponents)
2071         Цикл — for(int32 InstanceIndex = 0; InstanceIndex < InstancedSceneComponents.Num(); ++InstanceIndex)
2073           Объявляет — USceneComponent* InstancedSceneComponent = Cast<USceneComponent>(InstancedSceneComponents[InstanceIndex]);
2074           Если (InstancedSceneComponent != nullptr)
2076             Вызывает FComponentEditorUtils::ApplyDefaultValueChange(InstancedSceneComponent, InstancedSceneComponent->GetRelativeLocation_DirectMutable(), OldRelativeLocation, SceneComponentTemplate->GetRelativeLocation())
2077             Вызывает FComponentEditorUtils::ApplyDefaultValueChange(InstancedSceneComponent, InstancedSceneComponent->GetRelativeRotation_DirectMutable(), OldRelativeRotation, SceneComponentTemplate->GetRelativeRotation())
2078             Вызывает FComponentEditorUtils::ApplyDefaultValueChange(InstancedSceneComponent, InstancedSceneComponent->GetRelativeScale3D_DirectMutable(), OldRelativeScale3D, SceneComponentTemplate->GetRelativeScale3D())
2085   Вызывает FBlueprintEditorUtils::PostEditChangeBlueprintActors(Params.BlueprintContext, true)
2086   Возвращает true
2088 Иначе
2090   Перебор — for (const FSubobjectDataHandle& HandleToMove : HandlesToMove)
2093     Объявляет — FSubobjectData* DataToMove = HandleToMove.GetData();
2095     Если (DataToMove->HasParent())
2097       Вызывает DetachSubobject(DataToMove->GetParentHandle(), HandleToMove)
2100     Вызывает AttachSubobject(Params.NewParentHandle, HandleToMove)
2104   Если (AActor* ActorInstance = NewParentData->GetMutableActorContext())
2106     Вызывает ActorInstance->RerunConstructionScripts()
2109   Вызывает BroadcastInstanceChanges()
2112 Возвращает true
```

<a id="sym-1107285"></a>

## USubobjectDataSubsystem::DetachSubobject

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 2115 · function

```
bool USubobjectDataSubsystem::DetachSubobject(const FSubobjectDataHandle & OwnerHandle,const FSubobjectDataHandle & ChildToRemove)
```

AST · строки 2115–2156

```
2117 Объявляет — FSubobjectData* OwnerData = OwnerHandle.GetData();
2118 Объявляет — FSubobjectData* ChildToRemoveData = ChildToRemove.GetData();
2119 Если (!OwnerData || !ChildToRemoveData)
2121   Возвращает false
2125 Вызывает OwnerData->RemoveChildHandleOnly(ChildToRemoveData->GetHandle())
2126 Вызывает ChildToRemoveData->ClearParentHandle()
2128 Если (ChildToRemoveData->IsInstancedComponent())
2130   Объявляет — USceneComponent* ChildInstance = Cast<USceneComponent>(ChildToRemoveData->GetMutableComponentTemplate());
2131   Если (ensure(ChildInstance))
2134     Вызывает ChildInstance->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
2136   Возвращает true
2140 Если (ChildToRemoveData->IsChildActorSubtreeObject())
2142   Возвращает true
2145 Если (USCS_Node* SCS_ChildNode = ChildToRemoveData->GetSCSNode())
2147   Объявляет — USimpleConstructionScript* SCS = SCS_ChildNode->GetSCS();
2149   Если (SCS != nullptr)
2151     Вызывает SCS->RemoveNode(SCS_ChildNode)
2155 Возвращает true
```

<a id="sym-1107286"></a>

## USubobjectDataSubsystem::AttachSubobject

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 2158 · function

```
bool USubobjectDataSubsystem::AttachSubobject(const FSubobjectDataHandle & OwnerHandle,const FSubobjectDataHandle & ChildToAddHandle)
```

AST · строки 2158–2258

```
2160 Объявляет — FSubobjectData* OwnerData = OwnerHandle.GetData();
2161 Объявляет — FSubobjectData* ChildToAddData = ChildToAddHandle.GetData();
2163 Если (!OwnerData || !ChildToAddData)
2165   Возвращает false
2169 Если (ChildToAddData->HasParent())
2171   Вызывает DetachSubobject(ChildToAddData->GetParentHandle(), ChildToAddHandle)
2174 Вызывает check(!ChildToAddData->HasParent())
2177 Вызывает OwnerData->AddChildHandleOnly(ChildToAddHandle)
2178 Вызывает ChildToAddData->SetParentHandle(OwnerHandle)
2180 Если (ChildToAddData->IsComponent())
2182   Объявляет — const UActorComponent* ComponentTemplate = OwnerData->GetObject<UActorComponent>();
2183   Объявляет — USceneComponent* ParentInstance = nullptr;
2184   Объявляет — bool bIsInstancedComponent = OwnerData->IsInstancedComponent();
2186   Если (ComponentTemplate)
2189     Объявляет — const FSubobjectDataHandle& ActorHandle = GetActorRootHandle(OwnerData->GetHandle());
2190     Объявляет — const FSubobjectData* ActorData = ActorHandle.GetData();
2191     Записывает в ParentInstance значение ActorData ? Cast<USceneComponent>(OwnerData->FindMutableComponentInstanceInActor(ActorData->GetObject<AActor>())) : nullptr
2192     Обновляет bIsInstancedComponent операцией |= с ParentInstance != nullptr
2196   Если (USCS_Node* SCS_ChildNode = ChildToAddData->GetSCSNode())
2198     Объявляет — USCS_Node* SCS_Node = OwnerData->GetSCSNode();
2200     Если (USimpleConstructionScript* SCS = SCS_ChildNode->GetSCS())
2202       Если (SCS_Node)
2205         Если (SCS_Node->GetSCS() == SCS)
2208           Если (!SCS_Node->GetChildNodes().Contains(SCS_ChildNode))
2210             Вызывает SCS_Node->AddChildNode(SCS_ChildNode)
2213         Иначе
2216           Вызывает SCS->AddNode(SCS_ChildNode)
2219           Вызывает SCS_ChildNode->SetParent(SCS_Node)
2222       Иначе
2222         Если (ComponentTemplate)
2225           Вызывает SCS->AddNode(SCS_ChildNode)
2228           Вызывает SCS_ChildNode->SetParent(Cast<const USceneComponent>(ComponentTemplate))
2230         Иначе
2233           Вызывает SCS->AddNode(SCS_ChildNode)
2237   Иначе
2237     Если (bIsInstancedComponent)
2239       Объявляет — USceneComponent* ChildInstance = Cast<USceneComponent>(ChildToAddData->GetMutableComponentTemplate());
2241       Если (ensure(ChildInstance && ParentInstance))
2244         Если (ChildInstance->GetAttachParent() != ParentInstance)
2246           Объявляет — AActor* Owner = ParentInstance->GetOwner();
2247           Если (Owner->GetRootComponent() == ChildInstance)
2249             Вызывает Owner->SetRootComponent(ParentInstance)
2251           Вызывает ChildInstance->AttachToComponent(ParentInstance, FAttachmentTransformRules::KeepWorldTransform)
2257 Возвращает true
```

<a id="sym-1107287"></a>

## USubobjectDataSubsystem::IsValidRename

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 2260 · function

```
bool USubobjectDataSubsystem::IsValidRename(const FSubobjectDataHandle & Handle,const FText & InNewText,FText & OutErrorMessage) const
```

AST · строки 2260–2349

```
2262 Объявляет — const FSubobjectData* Data = Handle.GetData();
2263 Если (!Data)
2265   Возвращает false
2268 Объявляет — const UBlueprint* Blueprint = Data->GetBlueprint();
2269 Объявляет — const FString& NewTextStr = InNewText.ToString();
2271 Если (!NewTextStr.IsEmpty())
2273   Если (Data->GetVariableName().ToString() == NewTextStr)
2275     Возвращает true
2278   Если (const UActorComponent* ComponentInstance = Data->GetComponentTemplate())
2280     Объявляет — AActor* ExistingNameSearchScope = ComponentInstance->GetOwner();
2281     Если ((ExistingNameSearchScope == nullptr) && (Blueprint != nullptr))
2283       Записывает в ExistingNameSearchScope значение Cast<AActor>(Blueprint->GeneratedClass->GetDefaultObject())
2286     Если (!FComponentEditorUtils::IsValidVariableNameString(ComponentInstance, NewTextStr))
2288       Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_EngineReservedName", "This name is reserved for engine use.")
2289       Возвращает false
2291     Иначе
2291       Если (NewTextStr.Len() >= NAME_SIZE)
2293         Объявляет — FFormatNamedArguments Arguments;
2294         Вызывает Arguments.Add(TEXT("CharCount"), NAME_SIZE - 1)
2295         Записывает в OutErrorMessage значение FText::Format(LOCTEXT("ComponentRenameFailed_TooLong", "Component name must be less than {CharCount} characters long."), Arguments)
2296         Возвращает false
2298       Иначе
2298         Если (!FComponentEditorUtils::IsComponentNameAvailable(NewTextStr, ExistingNameSearchScope, ComponentInstance) || !FComponentEditorUtils::IsComponentNameAvailable(NewTextStr, ComponentInstance->GetOuter(), ComponentInstance ))
2301           Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_ExistingName", "Another component already has the same name.")
2302           Возвращает false
2305   Иначе
2305     Если (const AActor* ActorInstance = Data->GetObject<AActor>())
2309     Иначе
2311       Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_InvalidComponentInstance", "This node is referencing an invalid component instance and cannot be renamed. Perhaps it was destroyed?")
2312       Возвращает false
2316 Объявляет — TSharedPtr<INameValidatorInterface> NameValidator;
2317 Если (Blueprint != nullptr)
2319   Записывает в NameValidator значение MakeShareable(new FKismetNameValidator(Blueprint, Data->GetVariableName()))
2321 Иначе
2321   Если (const UActorComponent* CompTemplate = Data->GetComponentTemplate())
2323     Записывает в NameValidator значение MakeShareable(new FStringSetNameValidator(CompTemplate->GetName()))
2326 Если (NameValidator)
2328   Объявляет — EValidatorResult ValidatorResult = NameValidator->IsValid(NewTextStr);
2329   Если (ValidatorResult == EValidatorResult::AlreadyInUse)
2331     Записывает в OutErrorMessage значение FText::Format(LOCTEXT("RenameFailed_InUse", "{0} is in use by another variable or function!"), InNewText)
2333   Иначе
2333     Если (ValidatorResult == EValidatorResult::EmptyName)
2335       Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_LeftBlank", "Names cannot be left blank!")
2337     Иначе
2337       Если (ValidatorResult == EValidatorResult::TooLong)
2339         Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_NameTooLong", "Names must have fewer than 100 characters!")
2343 Если (OutErrorMessage.IsEmpty())
2345   Возвращает true
2348 Возвращает false
```

<a id="sym-1107288"></a>

## USubobjectDataSubsystem::CanCopySubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 2351 · function

```
bool USubobjectDataSubsystem::CanCopySubobjects(const TArray<FSubobjectDataHandle> & Handles) const
```

AST · строки 2351–2394

```
2353 Перебор — for (const auto& Entry : SubsystemAdapters)
2355   Если (Entry.Adapter->CanIntercept_CanCopySubobjects(Handles))
2357     Возвращает Entry.Adapter->CanCopySubobjects(Handles)
2361 Объявляет — TArray<UActorComponent*> ComponentsToCopy;
2363 Перебор — for (const FSubobjectDataHandle& Handle : Handles)
2365   Если (FSubobjectData* Data = Handle.GetData())
2367     Если (!Data->CanCopy())
2369       Возвращает false
2373     Объявляет — UActorComponent* ComponentTemplate = nullptr;
2374     Объявляет — const FSubobjectDataHandle& ActorRootHandle = GetActorRootHandle(Handle);
2375     Если (const FSubobjectData* ActorData = ActorRootHandle.GetData())
2377       Записывает в ComponentTemplate значение Data->FindMutableComponentInstanceInActor(ActorData->GetObject<AActor>())
2380     Если (!ComponentTemplate)
2382       Записывает в ComponentTemplate значение Data->GetMutableComponentTemplate()
2385     Если (ComponentTemplate)
2387       Вызывает ComponentsToCopy.Add(ComponentTemplate)
2393 Возвращает FComponentEditorUtils::CanCopyComponents(ComponentsToCopy)
```

<a id="sym-1107289"></a>

## USubobjectDataSubsystem::CopySubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 2396 · function

```
void USubobjectDataSubsystem::CopySubobjects(const TArray<FSubobjectDataHandle> & Handles,UBlueprint * BpContext)
```

AST · строки 2396–2474

```
2398 Перебор — for (const auto& Entry : SubsystemAdapters)
2400   Если (Entry.Adapter->CanIntercept_CopySubobjects(Handles, BpContext))
2402     Вызывает Entry.Adapter->CopySubobjects(Handles, BpContext)
2403     Завершает вызов без значения
2407 Если (!CanCopySubobjects(Handles))
2409   Завершает вызов без значения
2412 Объявляет — TArray<UActorComponent*> ComponentsToCopy;
2414 Перебор — for (const FSubobjectDataHandle& Handle : Handles)
2416   Если (FSubobjectData* Data = Handle.GetData())
2418     Вызывает ensureMsgf(Data->CanCopy(), TEXT("A non-copiable subobject has been allowed to copy!"))
2421     Объявляет — UActorComponent* ComponentTemplate = nullptr;
2422     Объявляет — const FSubobjectDataHandle& ActorRootHandle = GetActorRootHandle(Handle);
2423     Если (const FSubobjectData* ActorData = ActorRootHandle.GetData())
2425       Записывает в ComponentTemplate значение Data->FindMutableComponentInstanceInActor(ActorData->GetObject<AActor>())
2428     Если (!ComponentTemplate)
2430       Записывает в ComponentTemplate значение Data->GetMutableComponentTemplate()
2434     Если (ComponentTemplate)
2436       Вызывает ComponentsToCopy.Add(ComponentTemplate)
2437       Если (BpContext && ComponentTemplate->CreationMethod != EComponentCreationMethod::UserConstructionScript)
2442         Если (USceneComponent* SceneTemplate = Cast<USceneComponent>(ComponentTemplate))
2444           Если (FSubobjectData* SelectedParentNodePtr = Data->GetParentHandle().GetData())
2446             Если (USceneComponent* ParentSceneTemplate = Cast<USceneComponent>(SelectedParentNodePtr->GetMutableComponentTemplate()))
2448               Вызывает SceneTemplate->SetupAttachment(ParentSceneTemplate)
2458 Вызывает FComponentEditorUtils::CopyComponents(ComponentsToCopy)
2460 Если (BpContext)
2462   Перебор — for (UActorComponent* ComponentTemplate : ComponentsToCopy)
2464     Если (ComponentTemplate->CreationMethod != EComponentCreationMethod::UserConstructionScript)
2466       Если (USceneComponent* SceneTemplate = Cast<USceneComponent>(ComponentTemplate))
2469         Вызывает SceneTemplate->SetupAttachment(nullptr)
```

<a id="sym-1107290"></a>

## USubobjectDataSubsystem::CanPasteSubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 2476 · function

```
bool USubobjectDataSubsystem::CanPasteSubobjects(const FSubobjectDataHandle & RootHandle,UBlueprint * BPContext) const
```

AST · строки 2476–2497

```
2478 Перебор — for (const auto& Entry : SubsystemAdapters)
2480   Если (Entry.Adapter->CanIntercept_CanPasteSubobjects(RootHandle, BPContext))
2482     Возвращает Entry.Adapter->CanPasteSubobjects(RootHandle, BPContext)
2486 Объявляет — const FSubobjectDataHandle& SceneRootHandle = FindSceneRootForSubobject(RootHandle);
2487 Объявляет — const FSubobjectData* RootData = SceneRootHandle.GetData();
2488 Объявляет — const USceneComponent* SceneComponent = Cast<USceneComponent>(RootData->GetComponentTemplate());
2489 Если (const AActor* RootActor = RootData->GetObject<AActor>())
2491   Записывает в SceneComponent значение RootActor->GetRootComponent()
2494 Возвращает (BPContext && RootData->IsActor()) || (SceneComponent && FComponentEditorUtils::CanPasteComponents(SceneComponent, RootData->IsDefaultSceneRoot(), true))
```

<a id="sym-1107291"></a>

## USubobjectDataSubsystem::PasteSubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 2499 · function

```
void USubobjectDataSubsystem::PasteSubobjects(const FSubobjectDataHandle & PasteToContext,const TArray<FSubobjectDataHandle> & NewParentHandles,UBlueprint * Blueprint,TArray<FSubobjectDataHandle> & OutPastedHandles)
```

AST · строки 2499–2658

```
2501 Если (!PasteToContext.IsValid() || NewParentHandles.IsEmpty())
2503   Завершает вызов без значения
2506 Перебор — for (const auto& Entry : SubsystemAdapters)
2508   Если (Entry.Adapter->CanIntercept_PasteSubobjects(PasteToContext, NewParentHandles, Blueprint))
2510     Вызывает Entry.Adapter->PasteSubobjects(PasteToContext, NewParentHandles, Blueprint, OutPastedHandles)
2511     Завершает вызов без значения
2515 Объявляет — FSubobjectData* PasteToContextData = PasteToContext.GetSharedDataPtr().Get();
2517 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PasteComponents", "Paste Component(s)"));
2518 Если (Blueprint)
2521   Объявляет — TMap<FName, FName> ParentMap;
2522   Объявляет — TMap<FName, UActorComponent*> NewObjectMap;
2523   Вызывает FComponentEditorUtils::GetComponentsFromClipboard(ParentMap, NewObjectMap, true)
2525   Вызывает check(Blueprint->SimpleConstructionScript != nullptr)
2527   Вызывает Blueprint->Modify()
2528   Вызывает SaveSCSCurrentState(Blueprint->SimpleConstructionScript)
2531   Объявляет — FSubobjectDataHandle FirstNode;
2532   Объявляет — TMap<FName, FSubobjectDataHandle> NewNodeMap;
2534   Перебор — for (const TPair<FName, UActorComponent*>& NewObjectPair : NewObjectMap)
2537     Объявляет — UActorComponent* NewActorComponent = NewObjectPair.Value;
2538     Вызывает check(NewActorComponent)
2541     Если (UE::SubobjectDataSubsystem::bForcePastedComponentsToSCS)
2543       Если (NewActorComponent->CreationMethod == EComponentCreationMethod::Instance)
2545         Записывает в NewActorComponent->CreationMethod значение EComponentCreationMethod::SimpleConstructionScript
2550     Объявляет — USCS_Node* NewSCSNode = Blueprint->SimpleConstructionScript->CreateNodeAndRenameComponent(NewActorComponent);
2551     Если (NewSCSNode)
2553       Вызывает NewSCSNode->Modify()
2554       Записывает в NewActorComponent значение ToRawPtr(NewSCSNode->ComponentTemplate)
2556     Иначе
2558       Записывает в NewActorComponent значение nullptr
2562     Объявляет — FSubobjectDataHandle TargetParentHandle = FindParentForNewSubobject(NewActorComponent, PasteToContext);
2566     Если (NewActorComponent && NewActorComponent->IsA<USceneComponent>())
2569       Записывает в TargetParentHandle значение FindSceneRootForSubobject(TargetParentHandle)
2572       Перебор — for (FSubobjectDataHandle SelectedNode : NewParentHandles)
2574         Объявляет — const FSubobjectData* SelectedData = SelectedNode.GetSharedDataPtr().Get();
2577         Если (SelectedData && SelectedData->IsSceneComponent() && SelectedData->HasParent())
2579           Объявляет — const FSubobjectData* ParentData = SelectedData->GetParentHandle().GetData();
2581           Если (ParentData && ParentData->IsSceneComponent())
2583             Записывает в TargetParentHandle значение SelectedData->GetParentHandle()
2584             Выходит из ближайшего цикла или switch — break;
2590     Объявляет — TSharedPtr<FSubobjectData> TargetData = TargetParentHandle.GetSharedDataPtr();
2594     Объявляет — FSubobjectDataHandle NewDataHandle = FactoryCreateSubobjectDataWithParent( NewSCSNode, TargetParentHandle, TargetData ? TargetData->IsInheritedSCSNode() : false );
2600     Вызывает AttachSubobject(TargetParentHandle, NewDataHandle)
2602     Вызывает OutPastedHandles.Add(NewDataHandle)
2604     Вызывает NewNodeMap.Add(NewObjectPair.Key, NewDataHandle)
2608   Перебор — for (const TPair<FName, FSubobjectDataHandle>& NewNodePair : NewNodeMap)
2611     Если (ParentMap.Contains(NewNodePair.Key))
2614       Объявляет — FName ParentName = ParentMap[NewNodePair.Key];
2615       Если (NewNodeMap.Contains(ParentName))
2618         Объявляет — const FSubobjectDataHandle& DesiredParentHandle = NewNodeMap[ParentName];
2619         Вызывает AttachSubobject(DesiredParentHandle, NewNodePair.Value)
2625   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
2627 Иначе
2627   Если (AActor* ActorContext = PasteToContextData->GetMutableObject<AActor>())
2630     Объявляет — USceneComponent* TargetComponent = ActorContext->GetRootComponent();
2631     Перебор — for (FSubobjectDataHandle SelectedNode : NewParentHandles)
2633       Объявляет — FSubobjectData* SelectedData = SelectedNode.GetSharedDataPtr().Get();
2634       Вызывает check(SelectedData)
2636       Если (USceneComponent* SceneComponent = Cast<USceneComponent>(SelectedData->GetMutableComponentTemplate()))
2638         Записывает в TargetComponent значение SceneComponent
2639         Выходит из ближайшего цикла или switch — break;
2644     Объявляет — TArray<UActorComponent*> PastedComponents;
2645     Вызывает FComponentEditorUtils::PasteComponents(PastedComponents, ActorContext, TargetComponent)
2648     Перебор — for(UActorComponent* PastedComponent : PastedComponents)
2650       Объявляет — FSubobjectDataHandle ParentHandle = FindHandleForObject(PasteToContext, PastedComponent->GetOuter());
2651       Объявляет — FSubobjectDataHandle PastedHandle = FactoryCreateSubobjectDataWithParent(PastedComponent, ParentHandle);
2652       Если (PastedHandle.IsValid())
2654         Вызывает OutPastedHandles.AddUnique(PastedHandle)
```

<a id="sym-1107292"></a>

## USubobjectDataSubsystem::CanDuplicateSubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 2660 · function

```
bool USubobjectDataSubsystem::CanDuplicateSubobjects(const FSubobjectDataHandle & Context,const TArray<FSubobjectDataHandle> & SubobjectsToDup)
```

AST · строки 2660–2672

```
2662 Перебор — for (const auto& Entry : SubsystemAdapters)
2664   Если (Entry.Adapter->CanIntercept_CanDuplicateSubobjects(Context, SubobjectsToDup))
2666     Возвращает Entry.Adapter->CanDuplicateSubobjects(Context, SubobjectsToDup)
2671 Возвращает CanCopySubobjects(SubobjectsToDup)
```

<a id="sym-1107293"></a>

## USubobjectDataSubsystem::DuplicateSubobjects

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 2674 · function

```
void USubobjectDataSubsystem::DuplicateSubobjects(const FSubobjectDataHandle & Context,const TArray<FSubobjectDataHandle> & SubobjectsToDup,UBlueprint * BpContext,TArray<FSubobjectDataHandle> & OutNewSubobjects)
```

AST · строки 2674–2789

```
2676 Если (!Context.IsValid() || SubobjectsToDup.IsEmpty())
2678   Завершает вызов без значения
2681 Перебор — for (const auto& Entry : SubsystemAdapters)
2683   Если (Entry.Adapter->CanIntercept_DuplicateSubobjects(Context, SubobjectsToDup, BpContext))
2685     Возвращает Entry.Adapter->DuplicateSubobjects(Context, SubobjectsToDup, BpContext, OutNewSubobjects)
2689 Объявляет — FAddNewSubobjectParams NewSubobjectParams;
2690 Записывает в NewSubobjectParams.BlueprintContext значение BpContext
2691 Записывает в NewSubobjectParams.ParentHandle значение Context
2692 Записывает в NewSubobjectParams.bConformTransformToParent значение false
2696 Если (BpContext)
2698   Записывает в NewSubobjectParams.bSkipMarkBlueprintModified значение true
2701 Объявляет — FText FailedAddReason = FText::GetEmpty();
2703 Объявляет — TMap<FSubobjectData*, FSubobjectData*> DuplicateSceneComponentMap;
2706 Перебор — for(const FSubobjectDataHandle& OriginalHandle : SubobjectsToDup)
2708   Если (!OriginalHandle.IsValid())
2710     Вызывает UE_LOGF(LogSubobjectSubsystem, Warning, "Could not duplicate one or more subobjects, an invalid SubobjectToDup was given!")
2711     Переходит к следующей итерации — continue;
2714   Объявляет — FSubobjectData* OriginalData = OriginalHandle.GetSharedDataPtr().Get();
2715   Записывает в NewSubobjectParams.ParentHandle значение OriginalData->GetHandle()
2717   Если (UActorComponent* ComponentTemplate = OriginalData->GetMutableComponentTemplate())
2719     Объявляет — USCS_Node* SCSNode = OriginalData->GetSCSNode();
2720     Вызывает check(SCSNode == nullptr || SCSNode->ComponentTemplate == ComponentTemplate)
2722     Записывает в NewSubobjectParams.NewClass значение ComponentTemplate->GetClass()
2723     Если (BpContext)
2725       Записывает в NewSubobjectParams.AssetOverride значение SCSNode ? (UObject*)SCSNode : ComponentTemplate
2727     Иначе
2729       Объявляет — FSubobjectData* ContextData = Context.GetData();
2730       Объявляет — AActor* ActorContext = ContextData->GetMutableActorContext();
2731       Объявляет — UActorComponent* InstanceComponent = OriginalData->FindMutableComponentInstanceInActor(ActorContext);
2733       Записывает в NewSubobjectParams.AssetOverride значение InstanceComponent
2736     Объявляет — FSubobjectDataHandle ClonedSubobject = AddNewSubobject(NewSubobjectParams, FailedAddReason);
2737     Если (ClonedSubobject.IsValid())
2739       Вызывает OutNewSubobjects.Add(ClonedSubobject)
2742     Объявляет — FSubobjectData* ClonedData = ClonedSubobject.GetSharedDataPtr().Get();
2744     Если (ClonedData && ClonedData->IsSceneComponent())
2746       Вызывает DuplicateSceneComponentMap.Add(OriginalData, ClonedData)
2751 Перебор — for (const TPair<FSubobjectData*, FSubobjectData*>& DuplicatedPair : DuplicateSceneComponentMap)
2753   Объявляет — FSubobjectData* OriginalData = DuplicatedPair.Key;
2754   Объявляет — FSubobjectData* NewData = DuplicatedPair.Value;
2756   Объявляет — USceneComponent* OriginalComponent = CastChecked<USceneComponent>(OriginalData->GetMutableComponentTemplate());
2757   Объявляет — USceneComponent* NewSceneComponent = CastChecked<USceneComponent>(NewData->GetMutableComponentTemplate());
2759   Если (BpContext)
2762     Вызывает NewSceneComponent->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
2767   Если (OriginalData->IsDefaultSceneRoot())
2769     Вызывает NewSceneComponent->SetRelativeScale3D_Direct(FVector(1.f))
2771   Иначе
2775     Объявляет — FSubobjectDataHandle ParentHandle = OriginalData->GetParentHandle();
2776     Если (ParentHandle.IsValid())
2778       Вызывает AttachSubobject(ParentHandle, NewData->GetHandle())
2785 Если (BpContext)
2787   Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(BpContext)
```

<a id="sym-1107294"></a>

## USubobjectDataSubsystem::BeginTransaction

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 2791 · function

```
FScopedTransaction * USubobjectDataSubsystem::BeginTransaction(const TArray<FSubobjectDataHandle> & Handles,const FText & Description,UBlueprint * InBlueprint)
```

AST · строки 2791–2822

```
2793 Объявляет — FScopedTransaction* OutTransaction = new FScopedTransaction(Description);
2794 Если (InBlueprint)
2796   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(InBlueprint)
2799 Перебор — for (const FSubobjectDataHandle& Handle : Handles)
2801   Если (FSubobjectData* Data = Handle.GetData())
2803     Если (USCS_Node* SCS_Node = Data->GetSCSNode())
2805       Объявляет — USimpleConstructionScript* SCS = SCS_Node->GetSCS();
2806       Объявляет — UBlueprint* Blueprint = SCS ? SCS->GetBlueprint() : nullptr;
2807       Если (Blueprint == InBlueprint)
2809         Вызывает SCS_Node->Modify()
2814     Если (UActorComponent* ComponentTemplate = Data->GetMutableObjectForBlueprint<UActorComponent>(InBlueprint))
2816       Вызывает ComponentTemplate->SetFlags(RF_Transactional)
2817       Вызывает ComponentTemplate->Modify()
2821 Возвращает OutTransaction
```

<a id="sym-1107295"></a>

## USubobjectDataSubsystem::CreateSubobjectData

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 2824 · function

```
FSubobjectDataHandle USubobjectDataSubsystem::CreateSubobjectData()
```

AST · строки 2824–2829

```
2826 Объявляет — TSharedPtr<FSubobjectData> SharedPtr = MakeShared<FSubobjectData>();
2827 Записывает в SharedPtr->Handle значение SharedPtr
2828 Возвращает SharedPtr->GetHandle()
```

<a id="sym-1107296"></a>

## USubobjectDataSubsystem::CreateSubobjectData

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 2831 · function

```
FSubobjectDataHandle USubobjectDataSubsystem::CreateSubobjectData(UObject * Context,const FSubobjectDataHandle & ParentHandle,bool bIsInheritedSCS)
```

AST · строки 2831–2841

```
2833 Объявляет — TSharedPtr<FSubobjectData> SharedPtr = TSharedPtr<FSubobjectData>(new FSubobjectData());
2834 Вызывает SharedPtr->Initialize(Context, ParentHandle, bIsInheritedSCS)
2836 Вызывает check(SharedPtr.IsValid())
2838 Записывает в SharedPtr->Handle значение SharedPtr
2840 Возвращает SharedPtr->GetHandle()
```

<a id="sym-1107297"></a>

## USubobjectDataSubsystem::FactoryCreateSubobjectDataWithParent

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 2843 · function

```
FSubobjectDataHandle USubobjectDataSubsystem::FactoryCreateSubobjectDataWithParent(UObject * Context,const FSubobjectDataHandle & ParentHandle,bool bIsInheritedSCS)
```

AST · строки 2843–2867

```
2845 Объявляет — FSubobjectData* ParentData = ParentHandle.GetSharedDataPtr().Get();
2846 Если (!ensureMsgf(ParentData, TEXT("Attempted to use an invalid parent subobject handle!")))
2848   Возвращает FSubobjectDataHandle::InvalidHandle
2853 Объявляет — const FSubobjectDataHandle& ExistingChild = ParentData->FindChildByObject(Context);
2854 Если (ExistingChild.IsValid())
2856   Возвращает ExistingChild
2860 Объявляет — FSubobjectDataHandle OutHandle = CreateSubobjectData(Context, ParentHandle, bIsInheritedSCS);
2863 Объявляет — const bool bSuccess = ParentData->AddChildHandleOnly(OutHandle);
2864 Вызывает ensureMsgf(bSuccess, TEXT("Failed to add a child to parent subobject!"))
2866 Возвращает OutHandle
```

<a id="sym-1107298"></a>

## USubobjectDataSubsystem::FactoryCreateInheritedBpSubobject

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 2869 · function

```
FSubobjectDataHandle USubobjectDataSubsystem::FactoryCreateInheritedBpSubobject(UObject * Context,const FSubobjectDataHandle & InParentHandle,bool bIsInherited,TArray<FSubobjectDataHandle> & OutArray)
```

AST · строки 2869–2948

```
2871 Объявляет — USCS_Node* InSCSNode = Cast<USCS_Node>(Context);
2873 Объявляет — FSubobjectDataHandle ParentHandle = InParentHandle;
2874 Объявляет — FSubobjectData* ParentData = ParentHandle.GetData();
2876 Вызывает check(InSCSNode && ParentData && ParentData->IsValid())
2878 Объявляет — FSubobjectDataHandle OutHandle = FactoryCreateSubobjectDataWithParent(InSCSNode, ParentHandle, bIsInherited);
2879 Вызывает check(OutHandle.IsValid())
2880 Объявляет — FSubobjectData* NewData = OutHandle.GetData();
2883 Объявляет — USimpleConstructionScript* NodeSCS = InSCSNode->GetSCS();
2885 Если ( InSCSNode->ComponentTemplate && InSCSNode->ComponentTemplate->IsA(USceneComponent::StaticClass()) && ParentData->IsComponent())
2889   Объявляет — bool bParentIsEditorOnly = ParentData->GetComponentTemplate()->IsEditorOnly();
2891   Если (bParentIsEditorOnly && !InSCSNode->ComponentTemplate->IsEditorOnly() && ParentData->CanReparent())
2893     Объявляет — FSubobjectData* OldParentPtr = ParentData;
2894     Объявляет — FSubobjectData* GrandparentPtr = OldParentPtr->GetParentHandle().GetData();
2896     Вызывает DetachSubobject(OldParentPtr->GetHandle(), NewData->GetHandle())
2897     Вызывает NodeSCS->RemoveNode(OldParentPtr->GetSCSNode())
2898     Объявляет — const bool bWasRemoved = OutArray.Remove(OldParentPtr->GetHandle()) > 0;
2899     Вызывает ensure(bWasRemoved)
2902     Если (!GrandparentPtr->IsValid())
2904       Вызывает NodeSCS->AddNode(NewData->GetSCSNode())
2906     Иначе
2908       Вызывает AttachSubobject(GrandparentPtr->GetHandle(), NewData->GetHandle())
2912     Вызывает AttachSubobject(NewData->GetHandle(), OldParentPtr->GetHandle())
2916 Иначе
2919   Если (NodeSCS != nullptr)
2921     Вызывает NodeSCS->AddNode(InSCSNode)
2926 Если (OutHandle.IsValid())
2928   Вызывает OutArray.Add(OutHandle)
2931   Объявляет — const TArray<USCS_Node*>& ChildNodes = InSCSNode->GetChildNodes();
2932   Цикл — for (int32 i = ChildNodes.Num() - 1; i >= 0; --i)
2934     Объявляет — USCS_Node* ChildNode = ChildNodes[i];
2935     Объявляет — FSubobjectDataHandle NewChildHandle = FactoryCreateInheritedBpSubobject(ChildNode, OutHandle, bIsInherited, OutArray);
2936     Вызывает ensure(NewChildHandle.IsValid())
2937     Вызывает OutArray.Add(NewChildHandle)
2940     Если (i >= ChildNodes.Num())
2942       Записывает в i значение ChildNodes.Num()
2947 Возвращает OutHandle
```

<a id="sym-1107299"></a>

## USubobjectDataSubsystem::RenameSubobjectMemberVariable

Source/Editor/SubobjectDataInterface/Private/SubobjectDataSubsystem.cpp, строка 2950 · function

```
void USubobjectDataSubsystem::RenameSubobjectMemberVariable(UBlueprint * BPContext,const FSubobjectDataHandle & InHandle,const FName NewName)
```

AST · строки 2950–2964

```
2952 Если (!BPContext || !InHandle.IsValid())
2954   Завершает вызов без значения
2957 Если (FSubobjectData* Data = InHandle.GetSharedDataPtr().Get())
2959   Если (USCS_Node* Node = Data->GetSCSNode())
2961     Вызывает FBlueprintEditorUtils::RenameComponentMemberVariable(BPContext, Node, NewName)
```

<a id="sym-1107300"></a>

## USubobjectDataTedsFactory::RegisterTables

Source/Editor/SubobjectDataInterface/Private/SubobjectDataTedsFactory.cpp, строка 13 · function

```
void USubobjectDataTedsFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 13–17

```
15 Записывает в SubobjectDataTableHandle значение DataStorage.RegisterTable<FSubobjectDataTag, FSubobjectDataSubsystemRowReferenceCollection>(TEXT("SubobjectDataTable"))
16 Вызывает Super::RegisterTables(DataStorage)
```

<a id="sym-1107301"></a>

## USubobjectDataTedsFactory::GetSubobjectDataTableHandle

Source/Editor/SubobjectDataInterface/Private/SubobjectDataTedsFactory.cpp, строка 19 · function

```
UE::Editor::DataStorage::TableHandle USubobjectDataTedsFactory::GetSubobjectDataTableHandle() const
```

AST · строки 19–22

```
21 Возвращает SubobjectDataTableHandle
```

<a id="sym-1107302"></a>

## USubobjectDataTedsFactory::~USubobjectDataTedsFactory

Source/Editor/SubobjectDataInterface/Private/SubobjectDataTedsFactory.h, строка 15 · prototype

```
USubobjectDataTedsFactory::~USubobjectDataTedsFactory()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1107303"></a>

## USubobjectDataTedsFactory::RegisterTables

Source/Editor/SubobjectDataInterface/Private/SubobjectDataTedsFactory.h, строка 17 · prototype

```
void USubobjectDataTedsFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107300)

<a id="sym-1107304"></a>

## USubobjectDataTedsFactory::GetSubobjectDataTableHandle

Source/Editor/SubobjectDataInterface/Private/SubobjectDataTedsFactory.h, строка 19 · prototype

```
UE::Editor::DataStorage::TableHandle USubobjectDataTedsFactory::GetSubobjectDataTableHandle() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107301)

<a id="sym-1107305"></a>

## FSubobjectData::FSubobjectData

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 34 · prototype

```
UE_API FSubobjectData::FSubobjectData()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107079)

<a id="sym-1107306"></a>

## FSubobjectData::FSubobjectData

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 37 · prototype

```
UE_API FSubobjectData::FSubobjectData(UObject * ContextObject,const FSubobjectDataHandle & ParentHandle,const bool bIsInheritedSCS)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107080)

<a id="sym-1107307"></a>

## FSubobjectData::Initialize

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 39 · prototype

```
UE_API void FSubobjectData::Initialize(UObject * ContextObject,const FSubobjectDataHandle & ParentHandle,const bool bIsInheritedSCS)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107081)

<a id="sym-1107308"></a>

## FSubobjectData::Initialize

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 42 · prototype

```
FSubobjectData::Initialize(TInstancedStruct<FSubobjectDataSubsystemContextDataBase> ContextData,const FSubobjectDataHandle & ParentHandle)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 45](symbols-1108.md#sym-1107080)

<a id="sym-1107309"></a>

## FSubobjectData::IsValid

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 45 · function

```
bool FSubobjectData::IsValid() const
```

Возвращает результат Handle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает Handle.IsValid()
```

<a id="sym-1107310"></a>

## FSubobjectData::GetObject

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 50 · prototype

```
UE_API const UObject * FSubobjectData::GetObject(bool bEvenIfPendingKill=false) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107121)

Комментарий исходника

```
@return	A read-only reference to the object represented by this node.
```

<a id="sym-1107311"></a>

## FSubobjectData::GetContextData

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 59 · prototype

```
FSubobjectData::GetContextData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1107312"></a>

## FSubobjectData::CanEdit

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 64 · prototype

```
UE_API bool FSubobjectData::CanEdit() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107083)

Комментарий исходника

```
@return Whether or not we can edit properties for this subobject
```

<a id="sym-1107313"></a>

## FSubobjectData::CanDelete

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 69 · prototype

```
UE_API bool FSubobjectData::CanDelete() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107084)

Комментарий исходника

```
@return Whether or not this object represents a subobject that can be deleted
```

<a id="sym-1107314"></a>

## FSubobjectData::CanDuplicate

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 74 · prototype

```
UE_API bool FSubobjectData::CanDuplicate() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107085)

Комментарий исходника

```
@return Whether or not this object represents a subobject that can be duplicated
```

<a id="sym-1107315"></a>

## FSubobjectData::CanCopy

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 79 · prototype

```
UE_API bool FSubobjectData::CanCopy() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107086)

Комментарий исходника

```
@return Whether or not this object represents a subobject that can be copied
```

<a id="sym-1107316"></a>

## FSubobjectData::CanReparent

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 85 · prototype

```
UE_API bool FSubobjectData::CanReparent() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107087)

Комментарий исходника

```
@return Whether or not this object represents a subobject that can 
be reparented to other subobjects based on its context.
```

<a id="sym-1107317"></a>

## FSubobjectData::CanRename

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 91 · prototype

```
UE_API bool FSubobjectData::CanRename() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107088)

Комментарий исходника

```
@return Whether or not this object represents a subobject that can 
be renamed.
```

<a id="sym-1107318"></a>

## FSubobjectData::GetObjectForBlueprint

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 99 · prototype

```
UE_API const UObject * FSubobjectData::GetObjectForBlueprint(UBlueprint * Blueprint) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107089)

Комментарий исходника

```
@param	InBlueprint			The Blueprint in which the object will be edited.

@note	May not be the same as the value returned by GetObject().
@return	A reference to the object represented by this node that can be modified within the given Blueprint.
```

<a id="sym-1107319"></a>

## FSubobjectData::GetObjectForBlueprint

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 102 · function

```
const T * FSubobjectData::GetObjectForBlueprint(UBlueprint * Blueprint) const
```

AST · строки 102–105

```
104 Возвращает Cast<T>(GetObjectForBlueprint(Blueprint))
```

<a id="sym-1107320"></a>

## FSubobjectData::GetObject

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 116 · function

```
const T * FSubobjectData::GetObject(bool bEvenIfPendingKill=false) const
```

AST · строки 116–119

```
118 Возвращает Cast<T>(WeakObjectPtr.Get(bEvenIfPendingKill))
```

<a id="sym-1107321"></a>

## FSubobjectData::GetComponentTemplate

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 130 · function

```
const UActorComponent * FSubobjectData::GetComponentTemplate(bool bEvenIfPendingKill=false) const
```

AST · строки 130–133

```
132 Возвращает Cast<UActorComponent>(WeakObjectPtr.Get(bEvenIfPendingKill))
```

<a id="sym-1107322"></a>

## FSubobjectData::FindComponentInstanceInActor

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 135 · function

```
const UActorComponent * FSubobjectData::FindComponentInstanceInActor(const AActor * InActor) const
```

Возвращает результат FindMutableComponentInstanceInActor с аргументами InActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает FindMutableComponentInstanceInActor(InActor)
```

<a id="sym-1107323"></a>

## FSubobjectData::GetBlueprint

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 137 · prototype

```
UE_API UBlueprint * FSubobjectData::GetBlueprint() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107093)

<a id="sym-1107324"></a>

## FSubobjectData::GetBlueprintBeingEdited

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 138 · prototype

```
UE_API UBlueprint * FSubobjectData::GetBlueprintBeingEdited() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107094)

<a id="sym-1107325"></a>

## FSubobjectData::IsInstancedComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 140 · prototype

```
UE_API bool FSubobjectData::IsInstancedComponent() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107090)

<a id="sym-1107326"></a>

## FSubobjectData::IsInstancedActor

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 141 · prototype

```
UE_API bool FSubobjectData::IsInstancedActor() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107123)

<a id="sym-1107327"></a>

## FSubobjectData::IsNativeComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 142 · prototype

```
UE_API bool FSubobjectData::IsNativeComponent() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107124)

<a id="sym-1107328"></a>

## FSubobjectData::IsBlueprintInheritedComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 143 · prototype

```
UE_API bool FSubobjectData::IsBlueprintInheritedComponent() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107125)

<a id="sym-1107329"></a>

## FSubobjectData::IsInheritedComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 144 · prototype

```
UE_API bool FSubobjectData::IsInheritedComponent() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107126)

<a id="sym-1107330"></a>

## FSubobjectData::IsSceneComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 145 · prototype

```
UE_API bool FSubobjectData::IsSceneComponent() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107127)

<a id="sym-1107331"></a>

## FSubobjectData::IsRootComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 146 · prototype

```
UE_API bool FSubobjectData::IsRootComponent() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107128)

<a id="sym-1107332"></a>

## FSubobjectData::IsDefaultSceneRoot

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 147 · prototype

```
UE_API bool FSubobjectData::IsDefaultSceneRoot() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107129)

<a id="sym-1107333"></a>

## FSubobjectData::SceneRootHasDefaultName

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 149 · prototype

```
UE_API bool FSubobjectData::SceneRootHasDefaultName() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107130)

Комментарий исходника

```
Returns true if the component template's FName starts with USceneComponent::GetDefaultSceneRootVariableName
```

<a id="sym-1107334"></a>

## FSubobjectData::IsComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 151 · prototype

```
UE_API bool FSubobjectData::IsComponent() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107131)

Комментарий исходника

```
Returns true if this subobject is a component.
```

<a id="sym-1107335"></a>

## FSubobjectData::IsChildActor

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 152 · prototype

```
UE_API bool FSubobjectData::IsChildActor() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107132)

<a id="sym-1107336"></a>

## FSubobjectData::IsChildActorSubtreeObject

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 155 · prototype

```
UE_API bool FSubobjectData::IsChildActorSubtreeObject() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107133)

Комментарий исходника

```
Returns true if this subobject is a part of a child actor's hierarchy and not the root actor.
```

<a id="sym-1107337"></a>

## FSubobjectData::IsRootActor

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 156 · prototype

```
UE_API bool FSubobjectData::IsRootActor() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107134)

<a id="sym-1107338"></a>

## FSubobjectData::IsActor

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 157 · prototype

```
UE_API bool FSubobjectData::IsActor() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107135)

<a id="sym-1107339"></a>

## FSubobjectData::IsInstancedInheritedComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 159 · prototype

```
UE_API bool FSubobjectData::IsInstancedInheritedComponent() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107136)

Комментарий исходника

```
True if this subobject is an instance of an inherited component (its owner is an instanced actor)
```

<a id="sym-1107340"></a>

## FSubobjectData::IsAttachedTo

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 161 · prototype

```
UE_API bool FSubobjectData::IsAttachedTo(const FSubobjectDataHandle & InHandle) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107137)

<a id="sym-1107341"></a>

## FSubobjectData::GetDisplayString

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 163 · prototype

```
UE_API FString FSubobjectData::GetDisplayString(bool bShowNativeComponentNames=true) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107095)

<a id="sym-1107342"></a>

## FSubobjectData::GetDragDropDisplayText

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 166 · prototype

```
UE_API FText FSubobjectData::GetDragDropDisplayText() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107096)

Комментарий исходника

```
Get the display name of this subobject that should be used during drag/drop operations
```

<a id="sym-1107343"></a>

## FSubobjectData::GetDisplayNameContextModifiers

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 173 · prototype

```
UE_API FText FSubobjectData::GetDisplayNameContextModifiers(bool bShowNativeComponentNames=true) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107097)

Комментарий исходника

```
Returns a string that gives details about this subobject. For Inherited
components it will return "(Inherited)". For native components
this function will return "(NativeComponentName) (Inherited)"
```

<a id="sym-1107344"></a>

## FSubobjectData::GetDisplayName

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 175 · prototype

```
UE_API FText FSubobjectData::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107098)

<a id="sym-1107345"></a>

## FSubobjectData::GetVariableName

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 177 · prototype

```
UE_API FName FSubobjectData::GetVariableName() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107099)

<a id="sym-1107346"></a>

## FSubobjectData::GetSocketName

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 180 · prototype

```
UE_API FText FSubobjectData::GetSocketName() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107100)

Комментарий исходника

```
Sockets for attaching in the viewport
```

<a id="sym-1107347"></a>

## FSubobjectData::GetSocketFName

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 181 · prototype

```
UE_API FName FSubobjectData::GetSocketFName() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107101)

<a id="sym-1107348"></a>

## FSubobjectData::HasValidSocket

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 182 · prototype

```
UE_API bool FSubobjectData::HasValidSocket() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107102)

<a id="sym-1107349"></a>

## FSubobjectData::SetSocketName

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 183 · prototype

```
UE_API void FSubobjectData::SetSocketName(FName InNewName)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107103)

<a id="sym-1107350"></a>

## FSubobjectData::SetupAttachment

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 184 · prototype

```
UE_API void FSubobjectData::SetupAttachment(FName SocketName,const FSubobjectDataHandle & AttachParentHandle=FSubobjectDataHandle::InvalidHandle)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107104)

<a id="sym-1107351"></a>

## FSubobjectData::GetHandle

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 186 · function

```
FSubobjectDataHandle FSubobjectData::GetHandle() const
```

AST · строки 186–186

```
186 Возвращает Handle
```

<a id="sym-1107352"></a>

## FSubobjectData::GetParentHandle

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 187 · function

```
FSubobjectDataHandle FSubobjectData::GetParentHandle() const
```

AST · строки 187–187

```
187 Возвращает ParentObjectHandle
```

<a id="sym-1107353"></a>

## FSubobjectData::GetParentData

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 188 · function

```
FSubobjectData * FSubobjectData::GetParentData() const
```

Возвращает результат ParentObjectHandle.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает ParentObjectHandle.GetData()
```

<a id="sym-1107354"></a>

## FSubobjectData::HasParent

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 189 · function

```
bool FSubobjectData::HasParent() const
```

Возвращает результат ParentObjectHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает ParentObjectHandle.IsValid()
```

<a id="sym-1107355"></a>

## FSubobjectData::GetChildrenHandles

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 190 · function

```
const TArray<FSubobjectDataHandle> & FSubobjectData::GetChildrenHandles() const
```

Границы Ctags · строки 190–190

```
190 Возвращает ChildrenHandles
```

<a id="sym-1107356"></a>

## FSubobjectData::GetRootSubobject

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 193 · prototype

```
UE_API FSubobjectDataHandle FSubobjectData::GetRootSubobject() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107105)

Комментарий исходника

```
Walks the parent hierarchy and returns the root subobject in this case
```

<a id="sym-1107357"></a>

## FSubobjectData::HasChild

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 196 · prototype

```
UE_API bool FSubobjectData::HasChild(const FSubobjectDataHandle & ChildHandle) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107106)

Комментарий исходника

```
Return true if the given handle is a child of this subobject
```

<a id="sym-1107358"></a>

## FSubobjectData::FindChild

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 199 · prototype

```
UE_API FSubobjectDataHandle FSubobjectData::FindChild(const FSubobjectDataHandle & ChildHandle) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107107)

Комментарий исходника

```
Attempt to find the given handle in out child array and return a pointer to it
```

<a id="sym-1107359"></a>

## FSubobjectData::FindChildByObject

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 200 · prototype

```
UE_API FSubobjectDataHandle FSubobjectData::FindChildByObject(UObject * ContextObject) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107108)

<a id="sym-1107360"></a>

## FSubobjectData::GetAssetName

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 203 · prototype

```
UE_API FText FSubobjectData::GetAssetName() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107111)

Комментарий исходника

```
Get the asset name of this subobject from the asset brokerage
```

<a id="sym-1107361"></a>

## FSubobjectData::GetAssetPath

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 206 · prototype

```
UE_API FText FSubobjectData::GetAssetPath() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107112)

Комментарий исходника

```
Get the asset path of this subobject from the asset brokerage
```

<a id="sym-1107362"></a>

## FSubobjectData::IsAssetVisible

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 209 · prototype

```
UE_API bool FSubobjectData::IsAssetVisible() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107113)

Комментарий исходника

```
Returns true if the asset this object represents is visible
```

<a id="sym-1107363"></a>

## FSubobjectData::GetToolTipText

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 216 · prototype

```
UE_API FText FSubobjectData::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107114)

Комментарий исходника

```
Retrieves tooltip text describing the specified component.

@returns An FText object containing a description of the component
```

<a id="sym-1107364"></a>

## FSubobjectData::GetMobilityToolTipText

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 223 · prototype

```
UE_API FText FSubobjectData::GetMobilityToolTipText() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107115)

Комментарий исходника

```
Retrieves tooltip text describing the specified component's mobility.

@returns An FText object containing a description of the component's mobility
```

<a id="sym-1107365"></a>

## FSubobjectData::GetComponentEditorOnlyTooltipText

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 230 · prototype

```
UE_API FText FSubobjectData::GetComponentEditorOnlyTooltipText() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107116)

Комментарий исходника

```
Retrieves a tooltip text describing if the component is marked Editor only or not

@returns An FText object containing a description of if the component is marked Editor only or not
```

<a id="sym-1107366"></a>

## FSubobjectData::GetIntroducedInToolTipText

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 237 · prototype

```
UE_API FText FSubobjectData::GetIntroducedInToolTipText() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107117)

Комментарий исходника

```
Retrieves tooltip text describing where the component was first introduced (for inherited components).

@returns An FText object containing a description of when the component was first introduced
```

<a id="sym-1107367"></a>

## FSubobjectData::GetActorDisplayText

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 239 · prototype

```
UE_API FText FSubobjectData::GetActorDisplayText() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107118)

<a id="sym-1107368"></a>

## FSubobjectData::DisposeUnsafe

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 245 · prototype

```
UE_API void FSubobjectData::DisposeUnsafe()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107119)

Комментарий исходника

```
This type has livliness problems due to cycles in the shared pointer graph. This function clears the pointers 
involved in cycles, but live FSubobjectDatas will start to behave strangely once it is called
```

<a id="sym-1107369"></a>

## FSubobjectData::DisconnectFromParent

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 251 · prototype

```
FSubobjectData::DisconnectFromParent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1107370"></a>

## FSubobjectData::AddChildHandleOnly

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 259 · prototype

```
UE_API bool FSubobjectData::AddChildHandleOnly(const FSubobjectDataHandle & InHandle)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107109)

Комментарий исходника

```
Add the given subobject handle as a child of this.
NOTE: This does NOT do any actual manipulation of the subobject structure.
This only updates this subobject to have the correct handles in it's child structure.
Actual manipulation of subobjects should be done via the SubobjectSubsystem.
```

<a id="sym-1107371"></a>

## FSubobjectData::RemoveChildHandleOnly

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 267 · prototype

```
UE_API bool FSubobjectData::RemoveChildHandleOnly(const FSubobjectDataHandle & InHandle)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107110)

Комментарий исходника

```
Add the given subobject handle as a child of this.
	* NOTE: This does NOT do any actual manipulation of the subobject structure.
This only updates this subobject to have the correct handles in it's child structure.
Actual manipulation of subobjects should be done via the SubobjectSubsystem.
```

<a id="sym-1107372"></a>

## FSubobjectData::SetParentHandle

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 269 · function

```
void FSubobjectData::SetParentHandle(const FSubobjectDataHandle & NewParentHandle)
```

Выполняет присваивание ParentObjectHandle из NewParentHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 269–269

```
269 Записывает в ParentObjectHandle значение NewParentHandle
```

<a id="sym-1107373"></a>

## FSubobjectData::ClearParentHandle

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 270 · function

```
void FSubobjectData::ClearParentHandle()
```

Выполняет присваивание ParentObjectHandle из FSubobjectDataHandle::InvalidHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 270–270

```
270 Записывает в ParentObjectHandle значение FSubobjectDataHandle::InvalidHandle
```

<a id="sym-1107374"></a>

## FSubobjectData::GetMutableObject

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 297 · function

```
UObject * FSubobjectData::GetMutableObject(bool bEvenIfPendingKill=false) const
```

Возвращает результат WeakObjectPtr.Get с аргументами bEvenIfPendingKill. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–297

```
297 Возвращает WeakObjectPtr.Get(bEvenIfPendingKill)
```

<a id="sym-1107375"></a>

## FSubobjectData::GetMutableActorContext

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 301 · prototype

```
UE_API AActor * FSubobjectData::GetMutableActorContext()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107138)

Комментарий исходника

```
If this subobject is an actor, then return a pointer to that. Otherwise, search for
the owning actor on this component and return it.
```

<a id="sym-1107376"></a>

## FSubobjectData::GetMutableObject

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 304 · function

```
T * FSubobjectData::GetMutableObject(bool bEvenIfPendingKill=false) const
```

AST · строки 304–307

```
306 Возвращает Cast<T>(WeakObjectPtr.Get(bEvenIfPendingKill))
```

<a id="sym-1107377"></a>

## FSubobjectData::GetMutableObjectForBlueprint

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 310 · function

```
T * FSubobjectData::GetMutableObjectForBlueprint(UBlueprint * Blueprint) const
```

AST · строки 310–313

```
312 Возвращает const_cast<T*>(GetObjectForBlueprint<T>(Blueprint))
```

<a id="sym-1107378"></a>

## FSubobjectData::GetMutableComponentTemplate

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 315 · function

```
UActorComponent * FSubobjectData::GetMutableComponentTemplate(bool bEvenIfPendingKill=false) const
```

AST · строки 315–318

```
317 Возвращает Cast<UActorComponent>(WeakObjectPtr.Get(bEvenIfPendingKill))
```

<a id="sym-1107379"></a>

## FSubobjectData::FindMutableComponentInstanceInActor

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 320 · prototype

```
UE_API UActorComponent * FSubobjectData::FindMutableComponentInstanceInActor(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107091)

<a id="sym-1107380"></a>

## FSubobjectData::FindSCSNodeForInstance

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 326 · prototype

```
UE_API USCS_Node * FSubobjectData::FindSCSNodeForInstance(const UActorComponent * InstanceComponent,UClass * ClassToSearch)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107139)

Комментарий исходника

```
Tries to find a SCS node that was likely responsible for creating the specified instance component.  Note: This is not always possible to do!
```

<a id="sym-1107381"></a>

## FSubobjectData::GetSCSNode

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 328 · prototype

```
UE_API USCS_Node * FSubobjectData::GetSCSNode(bool bEvenIfPendingKill=false) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107142)

<a id="sym-1107382"></a>

## FSubobjectData::AttemptToSetSCSNode

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 339 · prototype

```
UE_API bool FSubobjectData::AttemptToSetSCSNode()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107141)

Комментарий исходника

```
Attempts to set the SCS node member variable based on the WeakObjectPtr.
If the weak obj ptr _is_ an USCS_Node type, then we have to change the component
template.

If this is an instanced component, then we can find the scs node via FindSCSNodeForInstance.

@return True if an SCS node has been set
```

<a id="sym-1107383"></a>

## FSubobjectData::IsInheritedSCSNode

Source/Editor/SubobjectDataInterface/Public/SubobjectData.h, строка 350 · prototype

```
UE_API bool FSubobjectData::IsInheritedSCSNode() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107143)

Комментарий исходника

```
True if this SCS node's blueprint is a child of another Blueprint-generated class,
which means that we must use the InheritableComponentHandler
```

<a id="sym-1107384"></a>

## FSubobjectDataSubsystemContextData_SingleUObjectContextObject::FSubobjectDataSubsystemContextData_SingleUObjectContextObject

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 75 · prototype

```
UE_API FSubobjectDataSubsystemContextData_SingleUObjectContextObject::FSubobjectDataSubsystemContextData_SingleUObjectContextObject()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107144)

<a id="sym-1107385"></a>

## FSubobjectDataSubsystemContextData_SingleUObjectContextObject::FSubobjectDataSubsystemContextData_SingleUObjectContextObject

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 76 · prototype

```
UE_API FSubobjectDataSubsystemContextData_SingleUObjectContextObject::FSubobjectDataSubsystemContextData_SingleUObjectContextObject(UObject * ContextObject)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107145)

<a id="sym-1107386"></a>

## FSubobjectDataSubsystemContextData_TedsRow::FSubobjectDataSubsystemContextData_TedsRow

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 88 · prototype

```
UE_API FSubobjectDataSubsystemContextData_TedsRow::FSubobjectDataSubsystemContextData_TedsRow()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107146)

<a id="sym-1107387"></a>

## FSubobjectDataSubsystemContextData_TedsRow::FSubobjectDataSubsystemContextData_TedsRow

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 89 · prototype

```
UE_API FSubobjectDataSubsystemContextData_TedsRow::FSubobjectDataSubsystemContextData_TedsRow(UE::Editor::DataStorage::RowHandle InRowHandle)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107147)

<a id="sym-1107388"></a>

## FSubobjectDataSubsystemContextData_TedsRow::GetRow

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 91 · function

```
UE::Editor::DataStorage::RowHandle FSubobjectDataSubsystemContextData_TedsRow::GetRow() const
```

AST · строки 91–94

```
93 Возвращает Row ? Row->GetRow() : UE::Editor::DataStorage::InvalidRowHandle
```

<a id="sym-1107389"></a>

## FSubobjectDataSubsystemContextData_TedsRow::GetSubobjectItemTable

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 96 · prototype

```
UE_API UE::Editor::DataStorage::TableHandle FSubobjectDataSubsystemContextData_TedsRow::GetSubobjectItemTable(const UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107148)

<a id="sym-1107390"></a>

## FSubobjectDataSubsystemAdapterBase::~FSubobjectDataSubsystemAdapterBase

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 114 · prototype

```
UE_API FSubobjectDataSubsystemAdapterBase::~FSubobjectDataSubsystemAdapterBase()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107149)

<a id="sym-1107391"></a>

## FSubobjectDataSubsystemAdapterBase::CanIntercept_GatherSubobjectData

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 115 · prototype

```
UE_API bool FSubobjectDataSubsystemAdapterBase::CanIntercept_GatherSubobjectData(const UE::Editor::FSubobjectEditorContext & Context) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107150)

<a id="sym-1107392"></a>

## FSubobjectDataSubsystemAdapterBase::GatherSubobjectData

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 116 · prototype

```
UE_API void FSubobjectDataSubsystemAdapterBase::GatherSubobjectData(const UE::Editor::FSubobjectEditorContext & Context,TArray<FSubobjectDataHandle> & OutArray,TFunctionRef<FSubobjectDataHandle ()> CreateSubobjectData) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107151)

<a id="sym-1107393"></a>

## FSubobjectDataSubsystemAdapterBase::CanIntercept_FindSceneRootForSubobject

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 119 · prototype

```
UE_API bool FSubobjectDataSubsystemAdapterBase::CanIntercept_FindSceneRootForSubobject(const FSubobjectDataHandle & InHandle) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107152)

Комментарий исходника

```
Call this implementation of FindSceneRootForSubobject if returning true
```

<a id="sym-1107394"></a>

## FSubobjectDataSubsystemAdapterBase::FindSceneRootForSubobject

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 123 · prototype

```
UE_API FSubobjectDataHandle FSubobjectDataSubsystemAdapterBase::FindSceneRootForSubobject(const FSubobjectDataHandle & InHandle) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107153)

Комментарий исходника

```
Returns the subobject handle of the "scene root" object - the definition dependent on the implementation.
In legacy implementation - returns the actor that owns the provided component ~or~ returns the root SceneComponent of the provided Actor
```

<a id="sym-1107395"></a>

## FSubobjectDataSubsystemAdapterBase::CanIntercept_DeleteSubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 125 · prototype

```
UE_API bool FSubobjectDataSubsystemAdapterBase::CanIntercept_DeleteSubobjects(const FSubobjectDataHandle & ContextHandle,const TArray<FSubobjectDataHandle> & SubobjectsToDelete,UBlueprint * BPContext=nullptr,bool bForce=false) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107154)

<a id="sym-1107396"></a>

## FSubobjectDataSubsystemAdapterBase::DeleteSubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 126 · prototype

```
UE_API int32 FSubobjectDataSubsystemAdapterBase::DeleteSubobjects(const FSubobjectDataHandle & ContextHandle,const TArray<FSubobjectDataHandle> & SubobjectsToDelete) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107155)

<a id="sym-1107397"></a>

## FSubobjectDataSubsystemAdapterBase::CanIntercept_CanCopySubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 128 · prototype

```
UE_API bool FSubobjectDataSubsystemAdapterBase::CanIntercept_CanCopySubobjects(const TArray<FSubobjectDataHandle> & Handles) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107156)

<a id="sym-1107398"></a>

## FSubobjectDataSubsystemAdapterBase::CanCopySubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 129 · prototype

```
UE_API bool FSubobjectDataSubsystemAdapterBase::CanCopySubobjects(const TArray<FSubobjectDataHandle> & Handles) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107157)

<a id="sym-1107399"></a>

## FSubobjectDataSubsystemAdapterBase::CanIntercept_CopySubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 131 · prototype

```
UE_API bool FSubobjectDataSubsystemAdapterBase::CanIntercept_CopySubobjects(const TArray<FSubobjectDataHandle> & Handles,UBlueprint * BpContext) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107158)

<a id="sym-1107400"></a>

## FSubobjectDataSubsystemAdapterBase::CopySubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 132 · prototype

```
UE_API void FSubobjectDataSubsystemAdapterBase::CopySubobjects(const TArray<FSubobjectDataHandle> & Handles,UBlueprint * BpContext) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107159)

<a id="sym-1107401"></a>

## FSubobjectDataSubsystemAdapterBase::CanIntercept_CanPasteSubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 134 · prototype

```
UE_API bool FSubobjectDataSubsystemAdapterBase::CanIntercept_CanPasteSubobjects(const FSubobjectDataHandle & RootHandle,UBlueprint * BPContext) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107160)

<a id="sym-1107402"></a>

## FSubobjectDataSubsystemAdapterBase::CanPasteSubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 135 · prototype

```
UE_API bool FSubobjectDataSubsystemAdapterBase::CanPasteSubobjects(const FSubobjectDataHandle & RootHandle,UBlueprint * Blueprint) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107161)

<a id="sym-1107403"></a>

## FSubobjectDataSubsystemAdapterBase::CanIntercept_PasteSubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 137 · prototype

```
UE_API bool FSubobjectDataSubsystemAdapterBase::CanIntercept_PasteSubobjects(const FSubobjectDataHandle & RootHandle,const TArray<FSubobjectDataHandle> & NewParentHandles,UBlueprint * BPContext) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107162)

<a id="sym-1107404"></a>

## FSubobjectDataSubsystemAdapterBase::PasteSubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 138 · prototype

```
UE_API void FSubobjectDataSubsystemAdapterBase::PasteSubobjects(const FSubobjectDataHandle & RootHandle,const TArray<FSubobjectDataHandle> & NewParentHandles,UBlueprint * Blueprint,TArray<FSubobjectDataHandle> & OutPastedHandles) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107163)

<a id="sym-1107405"></a>

## FSubobjectDataSubsystemAdapterBase::CanIntercept_CanDuplicateSubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 140 · prototype

```
UE_API bool FSubobjectDataSubsystemAdapterBase::CanIntercept_CanDuplicateSubobjects(const FSubobjectDataHandle & Context,const TArray<FSubobjectDataHandle> & SubobjectsToDup) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107164)

<a id="sym-1107406"></a>

## FSubobjectDataSubsystemAdapterBase::CanDuplicateSubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 141 · prototype

```
UE_API bool FSubobjectDataSubsystemAdapterBase::CanDuplicateSubobjects(const FSubobjectDataHandle & Context,const TArray<FSubobjectDataHandle> & SubobjectsToDup) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107165)

<a id="sym-1107407"></a>

## FSubobjectDataSubsystemAdapterBase::CanIntercept_DuplicateSubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 143 · prototype

```
UE_API bool FSubobjectDataSubsystemAdapterBase::CanIntercept_DuplicateSubobjects(const FSubobjectDataHandle & Context,const TArray<FSubobjectDataHandle> & SubobjectsToDup,UBlueprint * BpContext) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107166)

<a id="sym-1107408"></a>

## FSubobjectDataSubsystemAdapterBase::DuplicateSubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 144 · prototype

```
UE_API void FSubobjectDataSubsystemAdapterBase::DuplicateSubobjects(const FSubobjectDataHandle & Context,const TArray<FSubobjectDataHandle> & SubobjectsToDup,UBlueprint * BpContext,TArray<FSubobjectDataHandle> & OutNewSubobjects) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107167)

<a id="sym-1107409"></a>

## FSubobjectDataAdapterBase::~FSubobjectDataAdapterBase

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 151 · prototype

```
UE_API FSubobjectDataAdapterBase::~FSubobjectDataAdapterBase()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107168)

<a id="sym-1107410"></a>

## FSubobjectDataAdapterBase::CanEdit

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 153 · prototype

```
UE_API bool FSubobjectDataAdapterBase::CanEdit(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107169)

<a id="sym-1107411"></a>

## FSubobjectDataAdapterBase::CanDelete

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 154 · prototype

```
UE_API bool FSubobjectDataAdapterBase::CanDelete(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107170)

<a id="sym-1107412"></a>

## FSubobjectDataAdapterBase::CanDuplicate

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 155 · prototype

```
UE_API bool FSubobjectDataAdapterBase::CanDuplicate(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107171)

<a id="sym-1107413"></a>

## FSubobjectDataAdapterBase::CanCopy

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 156 · prototype

```
UE_API bool FSubobjectDataAdapterBase::CanCopy(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107172)

<a id="sym-1107414"></a>

## FSubobjectDataAdapterBase::CanReparent

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 157 · prototype

```
UE_API bool FSubobjectDataAdapterBase::CanReparent(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107173)

<a id="sym-1107415"></a>

## FSubobjectDataAdapterBase::CanRename

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 158 · prototype

```
UE_API bool FSubobjectDataAdapterBase::CanRename(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107174)

<a id="sym-1107416"></a>

## FSubobjectDataAdapterBase::GetObject

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 160 · prototype

```
UE_API const UObject * FSubobjectDataAdapterBase::GetObject(const FSubobjectData & Data,bool bEventIfPendingKill=false) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107175)

<a id="sym-1107417"></a>

## FSubobjectDataAdapterBase::GetObjectForBlueprint

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 161 · prototype

```
UE_API const UObject * FSubobjectDataAdapterBase::GetObjectForBlueprint(const FSubobjectData & Data,UBlueprint * Blueprint) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107176)

<a id="sym-1107418"></a>

## FSubobjectDataAdapterBase::GetComponentTemplate

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 162 · prototype

```
UE_API const UActorComponent * FSubobjectDataAdapterBase::GetComponentTemplate(const FSubobjectData & Data,bool bEvenIfPendingKill=false) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107177)

<a id="sym-1107419"></a>

## FSubobjectDataAdapterBase::FindComponentInstanceInActor

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 163 · prototype

```
UE_API const UActorComponent * FSubobjectDataAdapterBase::FindComponentInstanceInActor(const FSubobjectData & Data,const AActor * InActor) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107178)

<a id="sym-1107420"></a>

## FSubobjectDataAdapterBase::FindMutableComponentInstanceInActor

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 164 · prototype

```
UE_API UActorComponent * FSubobjectDataAdapterBase::FindMutableComponentInstanceInActor(const FSubobjectData & Data,const AActor * InActor) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107179)

<a id="sym-1107421"></a>

## FSubobjectDataAdapterBase::GetBlueprint

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 166 · prototype

```
UE_API UBlueprint * FSubobjectDataAdapterBase::GetBlueprint(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107180)

<a id="sym-1107422"></a>

## FSubobjectDataAdapterBase::GetBlueprintBeingEdited

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 167 · prototype

```
UE_API UBlueprint * FSubobjectDataAdapterBase::GetBlueprintBeingEdited(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107181)

<a id="sym-1107423"></a>

## FSubobjectDataAdapterBase::IsInstancedComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 169 · prototype

```
UE_API bool FSubobjectDataAdapterBase::IsInstancedComponent(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107182)

<a id="sym-1107424"></a>

## FSubobjectDataAdapterBase::IsInstancedActor

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 170 · prototype

```
UE_API bool FSubobjectDataAdapterBase::IsInstancedActor(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107183)

<a id="sym-1107425"></a>

## FSubobjectDataAdapterBase::IsNativeComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 171 · prototype

```
UE_API bool FSubobjectDataAdapterBase::IsNativeComponent(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107184)

<a id="sym-1107426"></a>

## FSubobjectDataAdapterBase::IsBlueprintInheritedComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 172 · prototype

```
UE_API bool FSubobjectDataAdapterBase::IsBlueprintInheritedComponent(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107185)

<a id="sym-1107427"></a>

## FSubobjectDataAdapterBase::IsInheritedComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 173 · prototype

```
UE_API bool FSubobjectDataAdapterBase::IsInheritedComponent(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107186)

<a id="sym-1107428"></a>

## FSubobjectDataAdapterBase::IsSceneComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 174 · prototype

```
UE_API bool FSubobjectDataAdapterBase::IsSceneComponent(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107187)

<a id="sym-1107429"></a>

## FSubobjectDataAdapterBase::IsRootComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 175 · prototype

```
UE_API bool FSubobjectDataAdapterBase::IsRootComponent(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107188)

<a id="sym-1107430"></a>

## FSubobjectDataAdapterBase::IsDefaultSceneRoot

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 176 · prototype

```
UE_API bool FSubobjectDataAdapterBase::IsDefaultSceneRoot(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107189)

<a id="sym-1107431"></a>

## FSubobjectDataAdapterBase::SceneRootHasDefaultName

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 177 · prototype

```
UE_API bool FSubobjectDataAdapterBase::SceneRootHasDefaultName(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107190)

<a id="sym-1107432"></a>

## FSubobjectDataAdapterBase::IsComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 178 · prototype

```
UE_API bool FSubobjectDataAdapterBase::IsComponent(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107191)

<a id="sym-1107433"></a>

## FSubobjectDataAdapterBase::IsChildActor

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 179 · prototype

```
UE_API bool FSubobjectDataAdapterBase::IsChildActor(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107192)

<a id="sym-1107434"></a>

## FSubobjectDataAdapterBase::IsChildActorSubtreeObject

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 180 · prototype

```
UE_API bool FSubobjectDataAdapterBase::IsChildActorSubtreeObject(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107193)

<a id="sym-1107435"></a>

## FSubobjectDataAdapterBase::IsRootActor

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 181 · prototype

```
UE_API bool FSubobjectDataAdapterBase::IsRootActor(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107194)

<a id="sym-1107436"></a>

## FSubobjectDataAdapterBase::IsActor

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 182 · prototype

```
UE_API bool FSubobjectDataAdapterBase::IsActor(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107195)

<a id="sym-1107437"></a>

## FSubobjectDataAdapterBase::IsInstancedInheritedComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 183 · prototype

```
UE_API bool FSubobjectDataAdapterBase::IsInstancedInheritedComponent(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107196)

<a id="sym-1107438"></a>

## FSubobjectDataAdapterBase::IsAttachedTo

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 184 · prototype

```
UE_API bool FSubobjectDataAdapterBase::IsAttachedTo(const FSubobjectData & Data,const FSubobjectDataHandle & InHandle) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107197)

<a id="sym-1107439"></a>

## FSubobjectDataAdapterBase::GetDisplayString

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 185 · prototype

```
UE_API FString FSubobjectDataAdapterBase::GetDisplayString(const FSubobjectData & Data,bool bShowNativeComponentNames=true) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107198)

<a id="sym-1107440"></a>

## FSubobjectDataAdapterBase::GetDragDropDisplayText

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 186 · prototype

```
UE_API FText FSubobjectDataAdapterBase::GetDragDropDisplayText(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107199)

<a id="sym-1107441"></a>

## FSubobjectDataAdapterBase::GetDisplayNameContextModifiers

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 188 · prototype

```
UE_API FText FSubobjectDataAdapterBase::GetDisplayNameContextModifiers(const FSubobjectData & Data,bool bShowNativeComponentNames=true) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107200)

<a id="sym-1107442"></a>

## FSubobjectDataAdapterBase::GetDisplayName

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 190 · prototype

```
UE_API FText FSubobjectDataAdapterBase::GetDisplayName(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107201)

<a id="sym-1107443"></a>

## FSubobjectDataAdapterBase::GetVariableName

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 192 · prototype

```
UE_API FName FSubobjectDataAdapterBase::GetVariableName(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107202)

<a id="sym-1107444"></a>

## FSubobjectDataAdapterBase::GetSocketName

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 195 · prototype

```
UE_API FText FSubobjectDataAdapterBase::GetSocketName(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107203)

Комментарий исходника

```
Sockets for attaching in the viewport
```

<a id="sym-1107445"></a>

## FSubobjectDataAdapterBase::GetSocketFName

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 196 · prototype

```
UE_API FName FSubobjectDataAdapterBase::GetSocketFName(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107204)

<a id="sym-1107446"></a>

## FSubobjectDataAdapterBase::HasValidSocket

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 197 · prototype

```
UE_API bool FSubobjectDataAdapterBase::HasValidSocket(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107205)

<a id="sym-1107447"></a>

## FSubobjectDataAdapterBase::SetSocketName

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 198 · prototype

```
UE_API void FSubobjectDataAdapterBase::SetSocketName(FSubobjectData & Data,FName InNewName) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107206)

<a id="sym-1107448"></a>

## FSubobjectDataAdapterBase::SetupAttachment

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 199 · prototype

```
UE_API void FSubobjectDataAdapterBase::SetupAttachment(FSubobjectData & Data,FName SocketName,const FSubobjectDataHandle & AttachParentHandle) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107207)

<a id="sym-1107449"></a>

## FSubobjectDataAdapterBase::FindChildByObject

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 201 · prototype

```
UE_API FSubobjectDataHandle FSubobjectDataAdapterBase::FindChildByObject(const FSubobjectData & Data,UObject * ContextObject) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107208)

<a id="sym-1107450"></a>

## FSubobjectDataAdapterBase::GetAssetName

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 202 · prototype

```
UE_API FText FSubobjectDataAdapterBase::GetAssetName(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107209)

<a id="sym-1107451"></a>

## FSubobjectDataAdapterBase::GetAssetPath

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 203 · prototype

```
UE_API FText FSubobjectDataAdapterBase::GetAssetPath(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107210)

<a id="sym-1107452"></a>

## FSubobjectDataAdapterBase::IsAssetVisible

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 204 · prototype

```
UE_API bool FSubobjectDataAdapterBase::IsAssetVisible(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107211)

<a id="sym-1107453"></a>

## FSubobjectDataAdapterBase::GetToolTipText

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 205 · prototype

```
UE_API FText FSubobjectDataAdapterBase::GetToolTipText(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107212)

<a id="sym-1107454"></a>

## FSubobjectDataAdapterBase::GetMobilityToolTipText

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 206 · prototype

```
UE_API FText FSubobjectDataAdapterBase::GetMobilityToolTipText(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107213)

<a id="sym-1107455"></a>

## FSubobjectDataAdapterBase::GetComponentEditorOnlyTooltipText

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 207 · prototype

```
UE_API FText FSubobjectDataAdapterBase::GetComponentEditorOnlyTooltipText(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107214)

<a id="sym-1107456"></a>

## FSubobjectDataAdapterBase::GetIntroducedInToolTipText

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 208 · prototype

```
UE_API FText FSubobjectDataAdapterBase::GetIntroducedInToolTipText(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107215)

<a id="sym-1107457"></a>

## FSubobjectDataAdapterBase::GetActorDisplayText

Source/Editor/SubobjectDataInterface/Public/SubobjectDataAdapterBase.h, строка 210 · prototype

```
UE_API FText FSubobjectDataAdapterBase::GetActorDisplayText(const FSubobjectData & Data) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107216)

<a id="sym-1107458"></a>

## USubobjectDataBlueprintFunctionLibrary::IsValid

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 32 · function

```
bool USubobjectDataBlueprintFunctionLibrary::IsValid(const FSubobjectData & Data)
```

Возвращает результат Data.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает Data.IsValid()
```

<a id="sym-1107459"></a>

## USubobjectDataBlueprintFunctionLibrary::IsHandleValid

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 35 · function

```
bool USubobjectDataBlueprintFunctionLibrary::IsHandleValid(const FSubobjectDataHandle & DataHandle)
```

Возвращает результат DataHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает DataHandle.IsValid()
```

<a id="sym-1107460"></a>

## USubobjectDataBlueprintFunctionLibrary::GetData

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 38 · prototype

```
UE_API void USubobjectDataBlueprintFunctionLibrary::GetData(const FSubobjectDataHandle & DataHandle,FSubobjectData & OutData)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107217)

<a id="sym-1107461"></a>

## USubobjectDataBlueprintFunctionLibrary::GetHandle

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 44 · function

```
void USubobjectDataBlueprintFunctionLibrary::GetHandle(const FSubobjectData & Data,FSubobjectDataHandle & OutHandle)
```

AST · строки 44–44

```
44 Записывает в OutHandle значение Data.GetHandle()
```

<a id="sym-1107462"></a>

## USubobjectDataBlueprintFunctionLibrary::GetParentHandle

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 50 · function

```
void USubobjectDataBlueprintFunctionLibrary::GetParentHandle(const FSubobjectData & Data,FSubobjectDataHandle & OutHandle)
```

AST · строки 50–50

```
50 Записывает в OutHandle значение Data.GetParentHandle()
```

<a id="sym-1107463"></a>

## USubobjectDataBlueprintFunctionLibrary::GetDisplayName

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 53 · function

```
FText USubobjectDataBlueprintFunctionLibrary::GetDisplayName(const FSubobjectData & Data)
```

Возвращает результат Data.GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает Data.GetDisplayName()
```

<a id="sym-1107464"></a>

## USubobjectDataBlueprintFunctionLibrary::GetVariableName

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 56 · function

```
FName USubobjectDataBlueprintFunctionLibrary::GetVariableName(const FSubobjectData & Data)
```

Возвращает результат Data.GetVariableName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает Data.GetVariableName()
```

<a id="sym-1107465"></a>

## USubobjectDataBlueprintFunctionLibrary::IsAttachedTo

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 59 · function

```
bool USubobjectDataBlueprintFunctionLibrary::IsAttachedTo(const FSubobjectData & Data,const FSubobjectDataHandle & InHandle)
```

Возвращает результат Data.IsAttachedTo с аргументами InHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает Data.IsAttachedTo(InHandle)
```

<a id="sym-1107466"></a>

## USubobjectDataBlueprintFunctionLibrary::CanEdit

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 65 · function

```
bool USubobjectDataBlueprintFunctionLibrary::CanEdit(const FSubobjectData & Data)
```

Возвращает результат Data.CanEdit без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает Data.CanEdit()
```

<a id="sym-1107467"></a>

## USubobjectDataBlueprintFunctionLibrary::CanDelete

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 71 · function

```
bool USubobjectDataBlueprintFunctionLibrary::CanDelete(const FSubobjectData & Data)
```

Возвращает результат Data.CanDelete без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает Data.CanDelete()
```

<a id="sym-1107468"></a>

## USubobjectDataBlueprintFunctionLibrary::CanDuplicate

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 77 · function

```
bool USubobjectDataBlueprintFunctionLibrary::CanDuplicate(const FSubobjectData & Data)
```

Возвращает результат Data.CanDuplicate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает Data.CanDuplicate()
```

<a id="sym-1107469"></a>

## USubobjectDataBlueprintFunctionLibrary::CanCopy

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 83 · function

```
bool USubobjectDataBlueprintFunctionLibrary::CanCopy(const FSubobjectData & Data)
```

Возвращает результат Data.CanCopy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает Data.CanCopy()
```

<a id="sym-1107470"></a>

## USubobjectDataBlueprintFunctionLibrary::CanReparent

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 90 · function

```
bool USubobjectDataBlueprintFunctionLibrary::CanReparent(const FSubobjectData & Data)
```

Возвращает результат Data.CanReparent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает Data.CanReparent()
```

<a id="sym-1107471"></a>

## USubobjectDataBlueprintFunctionLibrary::CanRename

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 93 · function

```
bool USubobjectDataBlueprintFunctionLibrary::CanRename(const FSubobjectData & Data)
```

Возвращает результат Data.CanRename без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает Data.CanRename()
```

<a id="sym-1107472"></a>

## USubobjectDataBlueprintFunctionLibrary::GetObject

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 96 · prototype

```
UE_API const UObject * USubobjectDataBlueprintFunctionLibrary::GetObject(const FSubobjectData & Data,bool bEvenIfPendingKill=false)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107218)

<a id="sym-1107473"></a>

## USubobjectDataBlueprintFunctionLibrary::GetAssociatedObject

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 99 · prototype

```
UE_API const UObject * USubobjectDataBlueprintFunctionLibrary::GetAssociatedObject(const FSubobjectData & Data)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107219)

<a id="sym-1107474"></a>

## USubobjectDataBlueprintFunctionLibrary::GetObjectForBlueprint

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 102 · prototype

```
UE_API const UObject * USubobjectDataBlueprintFunctionLibrary::GetObjectForBlueprint(const FSubobjectData & Data,UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107220)

<a id="sym-1107475"></a>

## USubobjectDataBlueprintFunctionLibrary::GetBlueprint

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 105 · function

```
UBlueprint * USubobjectDataBlueprintFunctionLibrary::GetBlueprint(const FSubobjectData & Data)
```

Возвращает результат Data.GetBlueprint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает Data.GetBlueprint()
```

<a id="sym-1107476"></a>

## USubobjectDataBlueprintFunctionLibrary::IsInstancedComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 108 · function

```
bool USubobjectDataBlueprintFunctionLibrary::IsInstancedComponent(const FSubobjectData & Data)
```

Возвращает результат Data.IsInstancedComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает Data.IsInstancedComponent()
```

<a id="sym-1107477"></a>

## USubobjectDataBlueprintFunctionLibrary::IsInstancedActor

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 111 · function

```
bool USubobjectDataBlueprintFunctionLibrary::IsInstancedActor(const FSubobjectData & Data)
```

Возвращает результат Data.IsInstancedActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает Data.IsInstancedActor()
```

<a id="sym-1107478"></a>

## USubobjectDataBlueprintFunctionLibrary::IsNativeComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 114 · function

```
bool USubobjectDataBlueprintFunctionLibrary::IsNativeComponent(const FSubobjectData & Data)
```

Возвращает результат Data.IsNativeComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает Data.IsNativeComponent()
```

<a id="sym-1107479"></a>

## USubobjectDataBlueprintFunctionLibrary::IsInheritedComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 117 · function

```
bool USubobjectDataBlueprintFunctionLibrary::IsInheritedComponent(const FSubobjectData & Data)
```

Возвращает результат Data.IsInheritedComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает Data.IsInheritedComponent()
```

<a id="sym-1107480"></a>

## USubobjectDataBlueprintFunctionLibrary::IsSceneComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 120 · function

```
bool USubobjectDataBlueprintFunctionLibrary::IsSceneComponent(const FSubobjectData & Data)
```

Возвращает результат Data.IsSceneComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает Data.IsSceneComponent()
```

<a id="sym-1107481"></a>

## USubobjectDataBlueprintFunctionLibrary::IsRootComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 123 · function

```
bool USubobjectDataBlueprintFunctionLibrary::IsRootComponent(const FSubobjectData & Data)
```

Возвращает результат Data.IsRootComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает Data.IsRootComponent()
```

<a id="sym-1107482"></a>

## USubobjectDataBlueprintFunctionLibrary::IsDefaultSceneRoot

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 126 · function

```
bool USubobjectDataBlueprintFunctionLibrary::IsDefaultSceneRoot(const FSubobjectData & Data)
```

Возвращает результат Data.IsDefaultSceneRoot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает Data.IsDefaultSceneRoot()
```

<a id="sym-1107483"></a>

## USubobjectDataBlueprintFunctionLibrary::IsComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 130 · function

```
bool USubobjectDataBlueprintFunctionLibrary::IsComponent(const FSubobjectData & Data)
```

Возвращает результат Data.IsComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает Data.IsComponent()
```

<a id="sym-1107484"></a>

## USubobjectDataBlueprintFunctionLibrary::IsChildActor

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 133 · function

```
bool USubobjectDataBlueprintFunctionLibrary::IsChildActor(const FSubobjectData & Data)
```

Возвращает результат Data.IsChildActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает Data.IsChildActor()
```

<a id="sym-1107485"></a>

## USubobjectDataBlueprintFunctionLibrary::IsRootActor

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 136 · function

```
bool USubobjectDataBlueprintFunctionLibrary::IsRootActor(const FSubobjectData & Data)
```

Возвращает результат Data.IsRootActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает Data.IsRootActor()
```

<a id="sym-1107486"></a>

## USubobjectDataBlueprintFunctionLibrary::IsActor

Source/Editor/SubobjectDataInterface/Public/SubobjectDataBlueprintFunctionLibrary.h, строка 139 · function

```
bool USubobjectDataBlueprintFunctionLibrary::IsActor(const FSubobjectData & Data)
```

Возвращает результат Data.IsActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает Data.IsActor()
```

<a id="sym-1107487"></a>

## FSubobjectDataHandle::GENERATED_USTRUCT_BODY

Source/Editor/SubobjectDataInterface/Public/SubobjectDataHandle.h, строка 30 · prototype

```
FSubobjectDataHandle::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1107488"></a>

## FSubobjectDataHandle::FSubobjectDataHandle

Source/Editor/SubobjectDataInterface/Public/SubobjectDataHandle.h, строка 32 · function

```
FSubobjectDataHandle::FSubobjectDataHandle()
```

AST · строки 32–34

```
33 Инициализирует — : DataPtr(nullptr)
34 Пустое тело функции.
```

<a id="sym-1107489"></a>

## FSubobjectDataHandle::FSubobjectDataHandle

Source/Editor/SubobjectDataInterface/Public/SubobjectDataHandle.h, строка 35 · function

```
FSubobjectDataHandle::FSubobjectDataHandle(const TSharedPtr<FSubobjectData> Data)
```

AST · строки 35–37

```
36 Инициализирует — : DataPtr(Data)
37 Пустое тело функции.
```

<a id="sym-1107490"></a>

## FSubobjectDataHandle::~FSubobjectDataHandle

Source/Editor/SubobjectDataInterface/Public/SubobjectDataHandle.h, строка 39 · function

```
FSubobjectDataHandle::~FSubobjectDataHandle()
```

Выполняет присваивание DataPtr из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в DataPtr значение nullptr
```

<a id="sym-1107491"></a>

## FSubobjectDataHandle::IsValid

Source/Editor/SubobjectDataInterface/Public/SubobjectDataHandle.h, строка 49 · function

```
bool FSubobjectDataHandle::IsValid() const
```

Результат определяет оператор != для левого операнда DataPtr и правого операнда nullptr.

AST · строки 49–49

```
49 Возвращает DataPtr != nullptr
```

<a id="sym-1107492"></a>

## FSubobjectDataHandle::operator ==

Source/Editor/SubobjectDataInterface/Public/SubobjectDataHandle.h, строка 51 · function

```
bool FSubobjectDataHandle::operator ==(const FSubobjectDataHandle & Other) const
```

AST · строки 51–54

```
53 Возвращает DataPtr.Get() == Other.DataPtr.Get()
```

<a id="sym-1107493"></a>

## FSubobjectDataHandle::operator !=

Source/Editor/SubobjectDataInterface/Public/SubobjectDataHandle.h, строка 56 · function

```
bool FSubobjectDataHandle::operator !=(const FSubobjectDataHandle & Other) const
```

Результат определяет оператор != для левого операнда DataPtr и правого операнда Other.DataPtr.

AST · строки 56–59

```
58 Возвращает DataPtr != Other.DataPtr
```

<a id="sym-1107494"></a>

## FSubobjectDataHandle::GetSharedDataPtr

Source/Editor/SubobjectDataInterface/Public/SubobjectDataHandle.h, строка 62 · function

```
TSharedPtr<FSubobjectData> FSubobjectDataHandle::GetSharedDataPtr() const
```

AST · строки 62–62

```
62 Возвращает DataPtr
```

<a id="sym-1107495"></a>

## FSubobjectDataHandle::GetData

Source/Editor/SubobjectDataInterface/Public/SubobjectDataHandle.h, строка 63 · function

```
FSubobjectData * FSubobjectDataHandle::GetData() const
```

AST · строки 63–63

```
63 Возвращает DataPtr.IsValid() ? DataPtr.Get() : nullptr
```

<a id="sym-1107496"></a>

## GetTypeHash

Source/Editor/SubobjectDataInterface/Public/SubobjectDataHandle.h, строка 72 · function

```
uint32 GetTypeHash(const FSubobjectDataHandle & Key)
```

AST · строки 72–75

```
74 Возвращает PointerHash(Key.DataPtr.Get())
```

<a id="sym-1107497"></a>

## FSubobjectDataInterfaceModule::StartupModule

Source/Editor/SubobjectDataInterface/Public/SubobjectDataInterfaceModule.h, строка 13 · prototype

```
void FSubobjectDataInterfaceModule::StartupModule()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107221)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-1107498"></a>

## FSubobjectDataInterfaceModule::ShutdownModule

Source/Editor/SubobjectDataInterface/Public/SubobjectDataInterfaceModule.h, строка 14 · prototype

```
void FSubobjectDataInterfaceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107222)

<a id="sym-1107499"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnNewSubobjectAdded,const FSubobjectData &)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNewSubobjectAdded,const FSubobjectData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1107500"></a>

## FAddNewSubobjectParams::FAddNewSubobjectParams

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 28 · function

```
GENERATED_USTRUCT_BODY () FAddNewSubobjectParams::FAddNewSubobjectParams()
```

AST · строки 28–36

```
29 Инициализирует — : ParentHandle(FSubobjectDataHandle::InvalidHandle) , NewClass(nullptr) , AssetOverride(nullptr) , BlueprintContext(nullptr) , bSkipMarkBlueprintModified(false) , bConformTransformToParent(true)
35 Пустое тело функции.
```

<a id="sym-1107501"></a>

## FReparentSubobjectParams::FReparentSubobjectParams

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 70 · prototype

```
GENERATED_USTRUCT_BODY () FReparentSubobjectParams::FReparentSubobjectParams()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1107502"></a>

## USubobjectDataSubsystem::Initialize

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 124 · prototype

```
UE_API void USubobjectDataSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107225)

Комментарий исходника

```
Implement this for initialization of instances of the system
```

<a id="sym-1107503"></a>

## USubobjectDataSubsystem::Deinitialize

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 127 · prototype

```
UE_API void USubobjectDataSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107226)

Комментарий исходника

```
Implement this for deinitialization of instances of the system
```

<a id="sym-1107504"></a>

## USubobjectDataSubsystem::Get

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 133 · prototype

```
UE_API USubobjectDataSubsystem * USubobjectDataSubsystem::Get()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107227)

Комментарий исходника

```
Static wrapper for getting this engine subsystem. Will return nullptr
if the SubobjectDataInterface module has not been loaded yet.
```

<a id="sym-1107505"></a>

## USubobjectDataSubsystem::GatherSubobjectData

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 142 · prototype

```
UE_API void USubobjectDataSubsystem::GatherSubobjectData(UObject * ObjectContext,TArray<FSubobjectDataHandle> & OutArray)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107240)

Комментарий исходника

```
Gather all subobjects that the given UObject context has. Populates an array of 
handles that will have the given context and all it's subobjects.

@param ObjectContext	Object to gather subobjects for
@param OutArray		Array to populate (will be emptied first)
```

<a id="sym-1107506"></a>

## USubobjectDataSubsystem::GatherSubobjectData

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 152 · prototype

```
USubobjectDataSubsystem::GatherSubobjectData(const UE::Editor::FSubobjectEditorContext & Context,TArray<FSubobjectDataHandle> & OutArray)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 152](symbols-1108.md#sym-1107235) · [строка 158](symbols-1108.md#sym-1107236)

<a id="sym-1107507"></a>

## USubobjectDataSubsystem::OnNewSubobjectAdded

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 159 · function

```
FOnNewSubobjectAdded & USubobjectDataSubsystem::OnNewSubobjectAdded()
```

Границы Ctags · строки 159–159

```
159 Возвращает OnNewSubobjectAdded_Delegate
```

<a id="sym-1107508"></a>

## USubobjectDataSubsystem::RegisterSubobjectDataAdapter

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 164 · prototype

```
USubobjectDataSubsystem::RegisterSubobjectDataAdapter(FSubobjectDataAdapterFilter InFilter,TUniquePtr<FSubobjectDataAdapterBase> InDataAdapter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1107509"></a>

## USubobjectDataSubsystem::UnregisterSubobjectDataAdapter

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 166 · prototype

```
USubobjectDataSubsystem::UnregisterSubobjectDataAdapter(FSubobjectDataAdapterHandle Handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1107510"></a>

## USubobjectDataSubsystem::FindDataAdapter

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 168 · prototype

```
UE_EXPERIMENTAL (5.7,"Experimental adapter to adjust behavior of SubobjectData")const FSubobjectDataAdapterBase * USubobjectDataSubsystem::FindDataAdapter(const FSubobjectData & SubobjectData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1107511"></a>

## USubobjectDataSubsystem::RegisterSubsystemAdapter

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 173 · prototype

```
USubobjectDataSubsystem::RegisterSubsystemAdapter(TUniquePtr<FSubobjectDataSubsystemAdapterBase> InAdapter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1107512"></a>

## USubobjectDataSubsystem::UnregisterSubsystemAdapter

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 175 · prototype

```
USubobjectDataSubsystem::UnregisterSubsystemAdapter(FSubobjectDataSubsystemAdapterHandle Handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1107513"></a>

## USubobjectDataSubsystem::K2_GatherSubobjectDataForBlueprint

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 187 · prototype

```
UE_API void USubobjectDataSubsystem::K2_GatherSubobjectDataForBlueprint(UBlueprint * Context,TArray<FSubobjectDataHandle> & OutArray)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107235)

Комментарий исходника

```
Gather all subobjects that the given Blueprint context has. Populates an array of
handles that will have the given context and all it's subobjects.

@param Context		Object to gather subobjects for
@param OutArray		Array to populate (will be emptied first)
```

<a id="sym-1107514"></a>

## USubobjectDataSubsystem::K2_GatherSubobjectDataForInstance

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 197 · prototype

```
UE_API void USubobjectDataSubsystem::K2_GatherSubobjectDataForInstance(AActor * Context,TArray<FSubobjectDataHandle> & OutArray)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107236)

Комментарий исходника

```
Gather all subobjects that the given actor instance has. Populates an array of
handles that will have the given context and all it's subobjects.

@param Context		Object to gather subobjects for
@param OutArray		Array to populate (will be emptied first)
```

<a id="sym-1107515"></a>

## USubobjectDataSubsystem::K2_FindSubobjectDataFromHandle

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 209 · prototype

```
UE_API bool USubobjectDataSubsystem::K2_FindSubobjectDataFromHandle(const FSubobjectDataHandle & Handle,FSubobjectData & OutData) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107248)

Комментарий исходника

```
Attempt to find the subobject data for a given handle. OutData will only 
be valid if the function returns true.

@param Handle		Handle of the subobject data you want to acquire
@param OutData	Reference to the subobject data to populate

@return bool		true if the data was found
```

<a id="sym-1107516"></a>

## USubobjectDataSubsystem::FindHandleForObject

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 220 · prototype

```
UE_API FSubobjectDataHandle USubobjectDataSubsystem::FindHandleForObject(const FSubobjectDataHandle & Context,const UObject * ObjectToFind,UBlueprint * BPContext=nullptr) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107249)

Комментарий исходника

```
Attempt to find an existing handle for the given object. 

@param Context		The context that the object to find is within
@param ObjectToFind	The object that you want to find the handle for within the context

@return FSubobjectDataHandle	The subobject handle for the object, Invalid handle if not found.
```

<a id="sym-1107517"></a>

## USubobjectDataSubsystem::CreateNewCPPComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 232 · prototype

```
UE_API UClass * USubobjectDataSubsystem::CreateNewCPPComponent(TSubclassOf<UActorComponent> ComponentClass,const FString & NewClassPath,const FString & NewClassName)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107251)

Комментарий исходника

```
Creates a new C++ component from the specified class type
The user will be prompted to pick a new subclass name and code will be recompiled

@return The new class that was created
```

<a id="sym-1107518"></a>

## USubobjectDataSubsystem::CreateNewBPComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 241 · prototype

```
UE_API UClass * USubobjectDataSubsystem::CreateNewBPComponent(TSubclassOf<UActorComponent> ComponentClass,const FString & NewClassPath,const FString & NewClassName)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107252)

Комментарий исходника

```
Creates a new Blueprint component from the specified class type
The user will be prompted to pick a new subclass name and a blueprint asset will be created

@return The new class that was created
```

<a id="sym-1107519"></a>

## USubobjectDataSubsystem::AddNewSubobject

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 251 · prototype

```
UE_API FSubobjectDataHandle USubobjectDataSubsystem::AddNewSubobject(const FAddNewSubobjectParams & Params,FText & FailReason)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107258)

Комментарий исходника

```
Add a new subobject as a child to the given parent object 

@param Params			Options to consider when adding this subobject

@return FSubobjectDataHandle		Handle to the newly created subobject, Invalid handle if creation failed
```

<a id="sym-1107520"></a>

## USubobjectDataSubsystem::DeleteSubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 263 · prototype

```
UE_API int32 USubobjectDataSubsystem::DeleteSubobjects(const FSubobjectDataHandle & ContextHandle,const TArray<FSubobjectDataHandle> & SubobjectsToDelete,UBlueprint * BPContext=nullptr)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107262)

Комментарий исходника

```
Attempts to delete the given array of subobjects from their context 

@param ContextHandle			The owning context of the subobjects that should be removed
@param SubobjectsToDelete		Array of subobject handles that should be deleted
@param BPContext				The blueprint context for the given

@return 	The number of subobjects successfully deleted
```

<a id="sym-1107521"></a>

## USubobjectDataSubsystem::K2_DeleteSubobjectsFromInstance

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 274 · prototype

```
UE_API int32 USubobjectDataSubsystem::K2_DeleteSubobjectsFromInstance(const FSubobjectDataHandle & ContextHandle,const TArray<FSubobjectDataHandle> & SubobjectsToDelete)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107264)

Комментарий исходника

```
Attempts to delete the given array of subobjects from their context 

@param ContextHandle			The owning context of the subobjects that should be removed
@param SubobjectsToDelete		Array of subobject handles that should be deleted

@return 	The number of subobjects successfully deleted
```

<a id="sym-1107522"></a>

## USubobjectDataSubsystem::DeleteSubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 285 · prototype

```
UE_API int32 USubobjectDataSubsystem::DeleteSubobjects(const FSubobjectDataHandle & ContextHandle,const TArray<FSubobjectDataHandle> & SubobjectsToDelete,FSubobjectDataHandle & OutComponentToSelect,UBlueprint * BPContext=nullptr,bool bForce=false)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107260)

Комментарий исходника

```
Attempts to delete the given array of subobjects from their context 

@param ContextHandle			The owning context of the subobjects that should be removed
@param SubobjectsToDelete		Array of subobject handles that should be deleted
@param OutComponentToSelect	Populates this handle with a valid selection in the component hierarchy if desired
@param bForce					If true then this will attempt to delete a subobject even if the CanDelete function flags otherwise.
@return 	The number of subobjects successfully deleted
```

<a id="sym-1107523"></a>

## USubobjectDataSubsystem::DeleteSubobject

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 297 · prototype

```
UE_API int32 USubobjectDataSubsystem::DeleteSubobject(const FSubobjectDataHandle & ContextHandle,const FSubobjectDataHandle & SubobjectToDelete,UBlueprint * BPContext=nullptr)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107265)

Комментарий исходника

```
Attempts to delete the given subobject from its blueprint context 

@param ContextHandle			The owning context of the subobjects that should be removed
@param SubobjectToDelete		The subobject handles that should be deleted
@param BPContext				The blueprint context for the given 

@return 	The number of subobjects successfully deleted
```

<a id="sym-1107524"></a>

## USubobjectDataSubsystem::K2_DeleteSubobjectFromInstance

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 308 · prototype

```
UE_API int32 USubobjectDataSubsystem::K2_DeleteSubobjectFromInstance(const FSubobjectDataHandle & ContextHandle,const FSubobjectDataHandle & SubobjectToDelete)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107263)

Комментарий исходника

```
Attempts to delete the given subobject from its context 

@param ContextHandle			The owning context of the subobjects that should be removed
@param SubobjectToDelete		The subobject handles that should be deleted

@return 	The number of subobjects successfully deleted
```

<a id="sym-1107525"></a>

## USubobjectDataSubsystem::RenameSubobject

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 319 · prototype

```
UE_API bool USubobjectDataSubsystem::RenameSubobject(const FSubobjectDataHandle & Handle,const FText & InNewName)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107266)

Комментарий исходника

```
Attempts to rename the given subobject to the new name.

@param Handle			Handle to the subobject to rename
@param InNewName		The new name that is desired for the given subobject

@return True if the rename was successful, false otherwise.
```

<a id="sym-1107526"></a>

## USubobjectDataSubsystem::ChangeSubobjectClass

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 330 · prototype

```
UE_API bool USubobjectDataSubsystem::ChangeSubobjectClass(const FSubobjectDataHandle & Handle,const UClass * NewClass)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107268)

Комментарий исходника

```
Attempts to change the subclass of a native component

@param Handle			Handle to the subobject to change class of
@param NewClass		The new class that is desired for the given subobject

@return True if the class change was successful, false otherwise.
```

<a id="sym-1107527"></a>

## USubobjectDataSubsystem::ReparentSubobject

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 341 · prototype

```
UE_API bool USubobjectDataSubsystem::ReparentSubobject(const FReparentSubobjectParams & Params,const FSubobjectDataHandle & ToReparentHandle)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107282)

Комментарий исходника

```
Attempts to reparent the given subobject to the new parent

@param NewParentHandle		Handle of the new parent
@param ToReparentHandle		The handle of the subobject that will get moved

@return True if the reparent was successful, false otherwise.
```

<a id="sym-1107528"></a>

## USubobjectDataSubsystem::MakeNewSceneRoot

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 344 · prototype

```
UE_API bool USubobjectDataSubsystem::MakeNewSceneRoot(const FSubobjectDataHandle & Context,const FSubobjectDataHandle & NewSceneRoot,UBlueprint * BPContext)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107283)

<a id="sym-1107529"></a>

## USubobjectDataSubsystem::ReparentSubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 352 · prototype

```
UE_API bool USubobjectDataSubsystem::ReparentSubobjects(const FReparentSubobjectParams & Params,const TArray<FSubobjectDataHandle> & HandlesToMove)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107284)

Комментарий исходника

```
Attempts to reparent all subobjects in the HandlesToMove array to the new parent handle.

@param NewParentHandle		Handle of the new parent
```

<a id="sym-1107530"></a>

## USubobjectDataSubsystem::DetachSubobject

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 360 · prototype

```
UE_API bool USubobjectDataSubsystem::DetachSubobject(const FSubobjectDataHandle & OwnerHandle,const FSubobjectDataHandle & ChildToRemove)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107285)

Комментарий исходника

```
Remove the child subobject from the owner

@return True if the child was successfully removed.
```

<a id="sym-1107531"></a>

## USubobjectDataSubsystem::AttachSubobject

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 372 · prototype

```
UE_API bool USubobjectDataSubsystem::AttachSubobject(const FSubobjectDataHandle & OwnerHandle,const FSubobjectDataHandle & ChildToAddHandle)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107286)

Комментарий исходника

```
Add the given subobject to a new owner. This will remove the subobject from its previous 
owner if necessary.

@param OwnerHandle		The new owner to attach to
@param ChildToAddHandle	Handle to the subobject that will become a child of the owner

@return true if the child was added successfully
```

<a id="sym-1107532"></a>

## USubobjectDataSubsystem::IsValidRename

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 386 · prototype

```
UE_API bool USubobjectDataSubsystem::IsValidRename(const FSubobjectDataHandle & Handle,const FText & InNewText,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107287)

Комментарий исходника

```
Returns true if the given new text is a valid option to rename the
subobject with the given handle. Populates the OutErrorMessage if
it is not valid.

@param Handle			Handle to the subobject that is being checked
@param InNewText			The new name that is desired
@param OutErrorMessage	The reasoning for an invalid name

@return True if the rename is valid
```

<a id="sym-1107533"></a>

## USubobjectDataSubsystem::CanCopySubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 393 · prototype

```
UE_API bool USubobjectDataSubsystem::CanCopySubobjects(const TArray<FSubobjectDataHandle> & Handles) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107288)

Комментарий исходника

```
Returns true if the given array of handles represents subobjects that
can be copied.
```

<a id="sym-1107534"></a>

## USubobjectDataSubsystem::CopySubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 396 · prototype

```
UE_API void USubobjectDataSubsystem::CopySubobjects(const TArray<FSubobjectDataHandle> & Handles,UBlueprint * BpContext)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107289)

<a id="sym-1107535"></a>

## USubobjectDataSubsystem::CanPasteSubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 399 · prototype

```
UE_API bool USubobjectDataSubsystem::CanPasteSubobjects(const FSubobjectDataHandle & RootHandle,UBlueprint * BPContext=nullptr) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107290)

<a id="sym-1107536"></a>

## USubobjectDataSubsystem::PasteSubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 410 · prototype

```
UE_API void USubobjectDataSubsystem::PasteSubobjects(const FSubobjectDataHandle & PasteToContext,const TArray<FSubobjectDataHandle> & NewParentHandles,UBlueprint * BpContext,TArray<FSubobjectDataHandle> & OutPastedHandles)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107291)

Комментарий исходника

```
Pastes the given subobjects to the PasteToContext.

@param PasteToContext		The subobject to paste things onto
@param NewParentHandles	Array of Subobject Handles that you would like to paste
@param BpContext			Blueprint to use, if you are pasting to a blueprint. Null if pasting to an instanced object
@param OutPastedHandles	Array populated with the handles to the newly pasted subobjects
```

<a id="sym-1107537"></a>

## USubobjectDataSubsystem::CanDuplicateSubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 412 · prototype

```
UE_API bool USubobjectDataSubsystem::CanDuplicateSubobjects(const FSubobjectDataHandle & Context,const TArray<FSubobjectDataHandle> & SubobjectsToDup)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107292)

<a id="sym-1107538"></a>

## USubobjectDataSubsystem::DuplicateSubobjects

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 423 · prototype

```
UE_API void USubobjectDataSubsystem::DuplicateSubobjects(const FSubobjectDataHandle & Context,const TArray<FSubobjectDataHandle> & SubobjectsToDup,UBlueprint * BpContext,TArray<FSubobjectDataHandle> & OutNewSubobjects)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107293)

Комментарий исходника

```
Duplicate the given array of subobjects on the context. 

@param Context			The owning context that the subobjects to dup come from
@param SubobjectsToDup	Array of handles of existing subobjects you would like to have duplicated
@param BpContext			Pointer to the current blueprint context if necessary. Use nullptr if dealing with instances
@param OutNewSubobjects	Array that will be populated with any newly created subobjects
```

<a id="sym-1107539"></a>

## USubobjectDataSubsystem::BeginTransaction

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 425 · prototype

```
UE_API FScopedTransaction * USubobjectDataSubsystem::BeginTransaction(const TArray<FSubobjectDataHandle> & Handles,const FText & Description,UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107294)

<a id="sym-1107540"></a>

## USubobjectDataSubsystem::FindSceneRootForSubobject

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 432 · prototype

```
UE_API FSubobjectDataHandle USubobjectDataSubsystem::FindSceneRootForSubobject(const FSubobjectDataHandle & InHandle) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107255)

Комментарий исходника

```
Find the scene root for a given subobject handle.
If this is an actor, then it will return the handle pointing to its DefaultSceneRoot.
If this is a component, it will walk the parent chain until it finds the DefaultSceneRoot.
```

<a id="sym-1107541"></a>

## USubobjectDataSubsystem::RenameSubobjectMemberVariable

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 435 · prototype

```
UE_API void USubobjectDataSubsystem::RenameSubobjectMemberVariable(UBlueprint * BPContext,const FSubobjectDataHandle & InHandle,const FName NewName)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107299)

<a id="sym-1107542"></a>

## USubobjectDataSubsystem::GetActorRootHandle

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 444 · prototype

```
UE_API FSubobjectDataHandle USubobjectDataSubsystem::GetActorRootHandle(const FSubobjectDataHandle & StartingHandle)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107257)

Комментарий исходника

```
Walk the hierarchy up to find the AActor root for the given handle

@param StartingHandle		The handle to start walking the hierarchy at

@return The handle of the root actor if one exists, FSubobjectDataHandle::InvalidHandle otherwise.
```

<a id="sym-1107543"></a>

## USubobjectDataSubsystem::FindOrCreateAttachParentForComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 451 · prototype

```
UE_API FSubobjectDataHandle USubobjectDataSubsystem::FindOrCreateAttachParentForComponent(UActorComponent * InActorComponent,const FSubobjectDataHandle & ActorRootHandle,TArray<FSubobjectDataHandle> & ExistingHandles)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107237)

Комментарий исходника

```
Recursively add the attachment children of the given actor component
```

<a id="sym-1107544"></a>

## USubobjectDataSubsystem::FindAttachParentForInheritedComponent

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 456 · prototype

```
UE_API FSubobjectDataHandle USubobjectDataSubsystem::FindAttachParentForInheritedComponent(UActorComponent * InActorComponent,const FSubobjectDataHandle & ActorRootHandle,UBlueprint * BP)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107239)

Комментарий исходника

```
Recursively search for an attachment parent that matches the given InActorComponent on the blueprint
```

<a id="sym-1107545"></a>

## USubobjectDataSubsystem::FindAllSubobjectData

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 462 · prototype

```
UE_API void USubobjectDataSubsystem::FindAllSubobjectData(FSubobjectData * RootContext,TSet<FSubobjectData * > & OutVisited) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107247)

Комментарий исходника

```
Find all child subobject data related to the given root context.
Populates the OutVisited set with all data.
```

<a id="sym-1107546"></a>

## USubobjectDataSubsystem::CreateSubobjectData

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 468 · prototype

```
UE_API FSubobjectDataHandle USubobjectDataSubsystem::CreateSubobjectData()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107295)

Комментарий исходника

```
Creates an invalid SubobjectData and associates a handle
The SubobjectData can be initialized using the Initialize() function
```

<a id="sym-1107547"></a>

## USubobjectDataSubsystem::CreateSubobjectData

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 473 · prototype

```
UE_API FSubobjectDataHandle USubobjectDataSubsystem::CreateSubobjectData(UObject * Context,const FSubobjectDataHandle & ParentHandle=FSubobjectDataHandle::InvalidHandle,bool bIsInheritedSCS=false)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107296)

Комментарий исходника

```
Gets a ref to subobject data that has been initialized with the given context.
It will have a unique ID, but may be reused from the FreeData array.
```

<a id="sym-1107548"></a>

## USubobjectDataSubsystem::FactoryCreateSubobjectDataWithParent

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 479 · prototype

```
UE_API FSubobjectDataHandle USubobjectDataSubsystem::FactoryCreateSubobjectDataWithParent(UObject * Context,const FSubobjectDataHandle & ParentHandle,bool bIsInheritedSCS=false)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107297)

Комментарий исходника

```
Get a handle to the subobject with the given context with a specific parent.
If the context is already a known child of the parent, then it will return an existing subobject handle.
```

<a id="sym-1107549"></a>

## USubobjectDataSubsystem::FactoryCreateInheritedBpSubobject

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 486 · prototype

```
UE_API FSubobjectDataHandle USubobjectDataSubsystem::FactoryCreateInheritedBpSubobject(UObject * Context,const FSubobjectDataHandle & ParentHandle,bool bIsInherited,TArray<FSubobjectDataHandle> & OutArray)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107298)

Комментарий исходника

```
Create a subobject data and handle for an inherited blueprint context.
This will populate the given array of handles recursively with all possible children
(which are USCS_Node* in this case)
```

<a id="sym-1107550"></a>

## USubobjectDataSubsystem::FindParentForNewSubobject

Source/Editor/SubobjectDataInterface/Public/SubobjectDataSubsystem.h, строка 489 · prototype

```
UE_API FSubobjectDataHandle USubobjectDataSubsystem::FindParentForNewSubobject(const UObject * NewSubobject,const FSubobjectDataHandle & SelectedParent)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107256)

Комментарий исходника

```
Find the parent that this new subobject should attach to
```

<a id="sym-1107551"></a>

## FComponentElementSubobjectEditorCommonActionsCustomization::DuplicateElements

Source/Editor/SubobjectEditor/Private/Elements/Component/ComponentElementSubobjectEditorCommonActionsCustomization.cpp, строка 8 · function

```
void FComponentElementSubobjectEditorCommonActionsCustomization::DuplicateElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,const FVector & InLocationOffset,TArray<FTypedElementHandle> & OutNewElements)
```

AST · строки 8–37

```
10 Если (const TSharedPtr<SSubobjectEditor> Editor = GetSubobjectEditor())
12   Если (Editor->CanDuplicateComponent())
14     Вызывает Editor->OnDuplicateComponent()
19     Перебор — for (const FSubobjectDataHandle& Handle : Editor->GetSelectedHandles())
21       Если (const FSubobjectData* Data = Handle.GetData())
23         Если (const UActorComponent* Component = Data->GetComponentTemplate())
25           Если (FTypedElementHandle ElementHandle = UEngineElementsLibrary::AcquireEditorComponentElementHandle(Component))
27             Вызывает OutNewElements.Add(MoveTemp(ElementHandle))
32     Завершает вызов без значения
36 Вызывает Super::DuplicateElements(InWorldInterface, InElementHandles, InWorld, InLocationOffset, OutNewElements)
```

<a id="sym-1107552"></a>

## SSubobjectBlueprintEditor::Construct

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 43 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SSubobjectBlueprintEditor::Construct(const FArguments & InArgs)
```

AST · строки 43–208

```
45 Записывает в ObjectContext значение InArgs._ObjectContext
46 Записывает в PreviewActor значение InArgs._PreviewActor
47 Записывает в OnSelectionUpdated значение InArgs._OnSelectionUpdated
48 Записывает в OnItemDoubleClicked значение InArgs._OnItemDoubleClicked
49 Записывает в OnHighlightPropertyInDetailsView значение InArgs._OnHighlightPropertyInDetailsView
50 Записывает в AllowEditing значение InArgs._AllowEditing
51 Записывает в HideComponentClassCombo значение InArgs._HideComponentClassCombo
52 Записывает в bAllowTreeUpdates значение true
53 Записывает в UICustomization значение InArgs._SCSEditorUICustomization
55 Вызывает InitScopeRow(TEXT("Blueprint Subobject Editor"))
57 Вызывает CreateCommandList()
60 Объявляет — FSlateBrush const* MobilityHeaderBrush = FAppStyle::GetBrush(TEXT("ClassIcon.ComponentMobilityHeaderIcon"));
62 Вызывает ConstructTreeWidget()
65 Объявляет — const bool bInlineSearchBarWithButtons = ShowInlineSearchWithButtons();
67 Объявляет — TSharedPtr<SWidget> Contents;
69 Объявляет — TSharedPtr<SVerticalBox> HeaderBox;
70 Объявляет — TSharedPtr<SWidget> SearchBar = SAssignNew(FilterBox, SSearchBox) .HintText(!bInlineSearchBarWithButtons ? LOCTEXT("SearchComponentsHint", "Search Components") : LOCTEXT("SearchHint", "Search")) .OnTextChanged(this, &SSubobjectBlueprintEditor::OnFilterTextChanged) .Visibility(this, &SSubobjectBlueprintEditor::GetComponentsFilterBoxVisibility);
75 Объявляет — FMenuBuilder EditBlueprintMenuBuilder = CreateMenuBuilder();
77 Объявляет — USubobjectEditorExtensionContext* ExtensionContext = NewObject<USubobjectEditorExtensionContext>();
78 Записывает в ExtensionContext->SubobjectEditor значение SharedThis(this)
79 Вызывает ExtensionContext->AddToRoot()
81 Записывает в ButtonBox значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() [ SNew(SComponentClassCombo) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Actor.AddComponent"))) .Visibility(this, &SSubobjectBlueprintEditor::GetComponentClassComboButtonVisibility) .OnSubobjectClassSelected(this, &SSubobjectBlueprintEditor::PerformComboAddClass) .ToolTipText(LOCTEXT("AddComponent_Tooltip", "Adds a new component to this actor")) .IsEnabled(true) .CustomClassFilters(InArgs._SubobjectClassListFilters) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() [ SAssignNew(ExtensionPanel, SExtensionPanel) .ExtensionPanelID("SCSEditor.NextToAddComponentButton") .ExtensionContext(ExtensionContext) ] // horizontal slot index #2 => reserved for BP-editor search bar (see 'ButtonBox' and 'SearchBarHorizontalSlotIndex' usage below) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() [ SNew(SPositiveActionButton) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Actor.ConvertToBlueprint"))) .Visibility(this, &SSubobjectBlueprintEditor::GetPromoteToBlueprintButtonVisibility) .OnClicked(this, &SSubobjectBlueprintEditor::OnPromoteToBlueprintClicked) .Icon(FAppStyle::Get().GetBrush("Icons.Blueprints")) .ToolTip(IDocumentation::Get()->CreateToolTip( TAttribute<FText>(LOCTEXT("PromoteToBluerprintTooltip", "Converts this actor into a reusable Blueprint Class that can have script behavior")), nullptr, TEXT("Shared/LevelEditor"), TEXT("ConvertToBlueprint"))) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SPositiveActionButton) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Actor.EditBlueprint"))) .Visibility(this, &SSubobjectBlueprintEditor::GetEditBlueprintButtonVisibility) .ToolTipText(LOCTEXT("EditActorBlueprint_Tooltip", "Edit the Blueprint for this Actor")) .Icon(FAppStyle::Get().GetBrush("Icons.Blueprints")) .MenuContent() [ EditBlueprintMenuBuilder.MakeWidget() ] ]
138 Записывает в Contents значение SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) .Padding(4.f, 0, 4.f, 4.f) [ SAssignNew(HeaderBox, SVerticalBox) ] + SVerticalBox::Slot() [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("SCSEditor.Background")) .Padding(4.f) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ComponentsPanel"))) .Visibility(this, &SSubobjectBlueprintEditor::GetComponentsTreeVisibility) [ TreeWidget.ToSharedRef() ] ] + SOverlay::Slot() [ SAssignNew(TreeViewOverlay, SBox) .Visibility_Lambda([this]() { const bool bTreeIsVisible = GetComponentsTreeVisibility() == EVisibility::Visible; const bool bSupportsOverlay = UICustomization && UICustomization->SupportsTreeViewOverlay(*this); if (bTreeIsVisible && bSupportsOverlay) { const bool bIsDragging = FSlateApplication::Get().IsDragDropping(); return bIsDragging ? EVisibility::Visible : EVisibility::HitTestInvisible; } return EVisibility::Collapsed; }) [ UICustomization ? UICustomization->ConstructTreeViewOverlay(SharedThis(this)) : SNullWidget::NullWidget ] ] ]
183 Если (bInlineSearchBarWithButtons)
185   Операция — ButtonBox->AddSlot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(3.0f, 3.0f) [ SearchBar.ToSharedRef() ]
193   Операция — HeaderBox->AddSlot() .VAlign(VAlign_Center) .AutoHeight() [ ButtonBox.ToSharedRef() ]
201 Операция — this->ChildSlot [ Contents.ToSharedRef() ]
207 Вызывает UpdateTree()
```

<a id="sym-1107553"></a>

## SSubobjectBlueprintEditor::Construct::__anone5a12c5d0102

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 165 · function

```
SSubobjectBlueprintEditor::Construct::__anone5a12c5d0102()
```

Лямбда AST · строки 165–175

```
164 Захват лямбды — [this]
166 Объявляет — const bool bTreeIsVisible = GetComponentsTreeVisibility() == EVisibility::Visible;
167 Объявляет — const bool bSupportsOverlay = UICustomization && UICustomization->SupportsTreeViewOverlay(*this);
169 Если (bTreeIsVisible && bSupportsOverlay)
171   Объявляет — const bool bIsDragging = FSlateApplication::Get().IsDragDropping();
172   Возвращает bIsDragging ? EVisibility::Visible : EVisibility::HitTestInvisible
174 Возвращает EVisibility::Collapsed
```

<a id="sym-1107554"></a>

## SSubobjectBlueprintEditor::UpdateTree

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 212 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SSubobjectBlueprintEditor::UpdateTree(bool bRegenerateTreeNodes)
```

AST · строки 212–222

```
214 Вызывает SSubobjectEditor::UpdateTree(bRegenerateTreeNodes)
215 Если (TreeViewOverlay.IsValid())
217   Если (UICustomization && UICustomization->SupportsTreeViewOverlay(*this))
219     Вызывает TreeViewOverlay->SetContent(UICustomization->ConstructTreeViewOverlay(SharedThis(this)))
```

<a id="sym-1107555"></a>

## SSubobjectBlueprintEditor::OnDeleteNodes

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 224 · function

```
void SSubobjectBlueprintEditor::OnDeleteNodes()
```

AST · строки 224–317

```
226 Объявляет — const FScopedTransaction Transaction( LOCTEXT("RemoveComponents", "Remove Components") );
229 Вызывает GUnrealEd->ComponentVisManager.ClearActiveComponentVis()
231 Объявляет — UBlueprint* Blueprint = GetBlueprint();
234 Объявляет — FThumbnailRenderingInfo* RenderInfo = Blueprint ? GUnrealEd->GetThumbnailManager()->GetRenderingInfo( Blueprint ) : nullptr;
238 Объявляет — auto ConfirmDeleteLambda = [](const FSubobjectData* Data) -> FSuppressableWarningDialog::EResult { if (ensure(Data)) { FText VarNam = FText::FromName(Data->GetVariableName()); FText ConfirmDelete = FText::Format(LOCTEXT("ConfirmDeleteDynamicDelegate", "Component \"{0}\" has bound events in use! If you delete it then those nodes will become invalid. Are you sure you want to delete it?"), VarNam); // Warn the user that this may result in data loss FSuppressableWarningDialog::FSetupInfo Info(ConfirmDelete, LOCTEXT("DeleteComponent", "Delete Component"), "DeleteComponentInUse_Warning"); Info.ConfirmText = LOCTEXT("ConfirmDeleteDynamicDelegate_Yes", "Yes"); Info.CancelText = LOCTEXT("ConfirmDeleteDynamicDelegate_No", "No"); FSuppressableWarningDialog DeleteVariableInUse(Info); // If the user selects cancel then return false return DeleteVariableInUse.ShowModal(); } return FSuppressableWarningDialog::Cancel; };
260 Объявляет — TArray<FSubobjectDataHandle> HandlesToDelete;
261 Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = GetSelectedNodes();
262 Перебор — for(const FSubobjectEditorTreeNodePtrType& Node : SelectedNodes)
264   Вызывает check(Node->IsValid())
266   Если (const FSubobjectData* Data = Node->GetDataSource())
269     Если (FKismetEditorUtilities::PropertyHasBoundEvents(Blueprint, Data->GetVariableName()))
272       Если (ConfirmDeleteLambda(Data) == FSuppressableWarningDialog::Cancel)
274         Завершает вызов без значения
277     Вызывает HandlesToDelete.Add(Data->GetHandle())
281 Если (USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get())
283   Объявляет — FSubobjectDataHandle HandleToSelect;
285   Объявляет — int32 NumDeleted = System->DeleteSubobjects(RootNodes[0]->GetDataHandle(), HandlesToDelete, HandleToSelect, GetBlueprint());
287   Если (NumDeleted > 0)
289     Если (HandleToSelect.IsValid())
291       Объявляет — FSubobjectEditorTreeNodePtrType NodeToSelect = FindSlateNodeForHandle(HandleToSelect);
292       Если (NodeToSelect.IsValid())
294         Вызывает TreeWidget->SetSelection(NodeToSelect)
298     Вызывает UpdateTree()
302     Если (Blueprint && RenderInfo)
304       Объявляет — FThumbnailRenderingInfo* NewRenderInfo = GUnrealEd->GetThumbnailManager()->GetRenderingInfo(Blueprint);
305       Если (RenderInfo && !NewRenderInfo)
308         Объявляет — const FString BPFullName = FString::Printf(TEXT("%s %s"), *Blueprint->GetClass()->GetName(), *Blueprint->GetPathName());
309         Объявляет — UPackage* BPPackage = Blueprint->GetOutermost();
310         Вызывает ThumbnailTools::CacheEmptyThumbnail( BPFullName, BPPackage )
314     Вызывает UpdateSelectionFromNodes(TreeWidget->GetSelectedItems())
```

<a id="sym-1107556"></a>

## SSubobjectBlueprintEditor::OnDeleteNodes::__anone5a12c5d0202

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 239 · function

```
FSuppressableWarningDialog::EResult SSubobjectBlueprintEditor::OnDeleteNodes::__anone5a12c5d0202(const FSubobjectData* Data)
```

Лямбда AST · строки 239–257

```
238 Захват лямбды — []
240 Если (ensure(Data))
242   Объявляет — FText VarNam = FText::FromName(Data->GetVariableName());
243   Объявляет — FText ConfirmDelete = FText::Format(LOCTEXT("ConfirmDeleteDynamicDelegate", "Component \"{0}\" has bound events in use! If you delete it then those nodes will become invalid. Are you sure you want to delete it?"), VarNam);
246   Объявляет — FSuppressableWarningDialog::FSetupInfo Info(ConfirmDelete, LOCTEXT("DeleteComponent", "Delete Component"), "DeleteComponentInUse_Warning");
247   Записывает в Info.ConfirmText значение LOCTEXT("ConfirmDeleteDynamicDelegate_Yes", "Yes")
248   Записывает в Info.CancelText значение LOCTEXT("ConfirmDeleteDynamicDelegate_No", "No")
250   Объявляет — FSuppressableWarningDialog DeleteVariableInUse(Info);
253   Возвращает DeleteVariableInUse.ShowModal()
256 Возвращает FSuppressableWarningDialog::Cancel
```

<a id="sym-1107557"></a>

## SSubobjectBlueprintEditor::CopySelectedNodes

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 319 · function

```
void SSubobjectBlueprintEditor::CopySelectedNodes()
```

AST · строки 319–326

```
321 Объявляет — TArray<FSubobjectDataHandle> SelectedHandles = GetSelectedHandles();
322 Если (USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get())
324   Возвращает System->CopySubobjects(SelectedHandles, GetBlueprint())
```

<a id="sym-1107558"></a>

## SSubobjectBlueprintEditor::OnDuplicateComponent

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 328 · function

```
void SSubobjectBlueprintEditor::OnDuplicateComponent()
```

AST · строки 328–403

```
330 Объявляет — const TArray<FSubobjectDataHandle> SelectedNodes = GetSelectedHandles();
331 Если (SelectedNodes.Num() <= 0)
333   Завершает вызов без значения
336 Объявляет — USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get();
337 Если (!System)
339   Завершает вызов без значения
342 Объявляет — bool ClearedFocus = false;
345 Если (const TSharedPtr<SWidget> FocusedWidget = FSlateApplication::Get().GetKeyboardFocusedWidget())
347   Если (ShouldClearFocusOnDuplicate(FocusedWidget))
352     Вызывает FSlateApplication::Get().ClearKeyboardFocus()
354     Записывает в ClearedFocus значение true
358 Объявляет — TUniquePtr<FScopedTransaction> Transaction = MakeUnique<FScopedTransaction>(SelectedNodes.Num() > 1 ? LOCTEXT("DuplicateComponents", "Duplicate Components") : LOCTEXT("DuplicateComponent", "Duplicate Component"));
360 Объявляет — TArray<FSubobjectDataHandle> DuplicatedHandles;
361 Вызывает System->DuplicateSubobjects(GetObjectContextHandle(), SelectedNodes, GetBlueprint(), DuplicatedHandles)
362 Вызывает UpdateTree()
365 Если (DuplicatedHandles.Num() <= 0)
367   Завершает вызов без значения
370 Вызывает ClearSelection()
372 Объявляет — FSubobjectEditorTreeNodePtrType FirstNode = nullptr;
375 Перебор — for (const FSubobjectDataHandle& DataHandle : DuplicatedHandles)
377   Если (const FSubobjectEditorTreeNodePtrType NewNode = FindSlateNodeForHandle(DataHandle))
379     Если (!FirstNode)
381       Записывает в FirstNode значение NewNode
384     Вызывает SelectNode(NewNode, true)
389 Если (DuplicatedHandles.Num() == 1)
391   Вызывает OnRenameComponent(MoveTemp(Transaction))
394 Иначе
394   Если (FirstNode)
396     Вызывает TreeWidget->RequestScrollIntoView(FirstNode)
397     Если (ClearedFocus)
400       Вызывает FSlateApplication::Get().SetKeyboardFocus(TreeWidget, EFocusCause::SetDirectly)
```

<a id="sym-1107559"></a>

## SSubobjectBlueprintEditor::CanPasteNodes

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 405 · function

```
bool SSubobjectBlueprintEditor::CanPasteNodes() const
```

AST · строки 405–421

```
407 Если (!IsEditingAllowed())
409   Возвращает false
412 Если (FSubobjectEditorTreeNodePtrType SceneRoot = GetSceneRootNode())
414   Если (USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get())
416     Возвращает System->CanPasteSubobjects(SceneRoot->GetDataHandle(), GetBlueprint())
420 Возвращает false
```

<a id="sym-1107560"></a>

## SSubobjectBlueprintEditor::PasteNodes

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 423 · function

```
void SSubobjectBlueprintEditor::PasteNodes()
```

AST · строки 423–465

```
425 Если (USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get())
427   Объявляет — TArray<FSubobjectDataHandle> OutHandles;
430   Объявляет — bool bRestoreAllowTreeUpdates = bAllowTreeUpdates;
431   Записывает в bAllowTreeUpdates значение false
432   Объявляет — TArray<FSubobjectDataHandle> HandlesToPasteOnto = GetSelectedHandles();
433   Если (HandlesToPasteOnto.IsEmpty())
435     Если (FSubobjectEditorTreeNodePtrType RootPtr = GetSceneRootNode())
437       Если (RootPtr.IsValid())
439         Вызывает HandlesToPasteOnto.Emplace(RootPtr->GetDataHandle())
444   Вызывает System->PasteSubobjects(GetObjectContextHandle(), HandlesToPasteOnto, GetBlueprint(), OutHandles)
447   Записывает в bAllowTreeUpdates значение bRestoreAllowTreeUpdates
449   Если (OutHandles.Num() > 0)
452     Вызывает TreeWidget->ClearSelection()
453     Вызывает UpdateTree()
455     Перебор — for(const FSubobjectDataHandle& Handle : OutHandles)
457       Если (FSubobjectEditorTreeNodePtrType SlateNode = FindSlateNodeForHandle(Handle))
459         Вызывает TreeWidget->RequestScrollIntoView(SlateNode)
460         Вызывает TreeWidget->SetItemSelection(SlateNode, true)
```

<a id="sym-1107561"></a>

## SSubobjectBlueprintEditor::OnAttachToDropAction

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 467 · function

```
void SSubobjectBlueprintEditor::OnAttachToDropAction(FSubobjectEditorTreeNodePtrType DroppedOn,const TArray<FSubobjectEditorTreeNodePtrType> & DroppedNodePtrs)
```

AST · строки 467–494

```
470 Вызывает check(DroppedOn.IsValid())
471 Вызывает check(DroppedNodePtrs.Num() > 0)
473 Объявляет — USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get();
474 Вызывает check(System)
476 Объявляет — const FScopedTransaction TransactionContext(DroppedNodePtrs.Num() > 1 ? LOCTEXT("AttachComponents", "Attach Components") : LOCTEXT("AttachComponent", "Attach Component"));
477 Объявляет — TArray<FSubobjectDataHandle> HandlesToMove;
478 Перебор — for(const FSubobjectEditorTreeNodePtrType& DroppedNodePtr : DroppedNodePtrs)
480   Вызывает HandlesToMove.Add(DroppedNodePtr->GetDataHandle())
483 Объявляет — FReparentSubobjectParams Params;
484 Записывает в Params.NewParentHandle значение DroppedOn->GetDataHandle()
485 Записывает в Params.BlueprintContext значение GetBlueprint()
486 Записывает в Params.ActorPreviewContext значение GetActorPreview()
488 Вызывает System->ReparentSubobjects(Params, HandlesToMove)
490 Вызывает check(TreeWidget.IsValid())
491 Вызывает TreeWidget->SetItemExpansion(DroppedOn, true)
493 Вызывает PostDragDropAction(true)
```

<a id="sym-1107562"></a>

## SSubobjectBlueprintEditor::OnDetachFromDropAction

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 496 · function

```
void SSubobjectBlueprintEditor::OnDetachFromDropAction(const TArray<FSubobjectEditorTreeNodePtrType> & DroppedNodePtrs)
```

AST · строки 496–520

```
498 Вызывает check(DroppedNodePtrs.Num() > 0)
500 Объявляет — const FScopedTransaction TransactionContext(DroppedNodePtrs.Num() > 1 ? LOCTEXT("DetachComponents", "Detach Components") : LOCTEXT("DetachComponent", "Detach Component"));
502 Объявляет — TArray<FSubobjectDataHandle> HandlesToMove;
503 Вызывает Utils::PopulateHandlesArray(DroppedNodePtrs, HandlesToMove)
506 Объявляет — FSubobjectEditorTreeNodePtrType SceneRootNodePtr = GetSceneRootNode();
507 Вызывает check(SceneRootNodePtr.IsValid())
510 Если (USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get())
512   Объявляет — FReparentSubobjectParams Params;
513   Записывает в Params.NewParentHandle значение SceneRootNodePtr->GetDataHandle()
514   Записывает в Params.BlueprintContext значение GetBlueprint()
515   Записывает в Params.ActorPreviewContext значение GetActorPreview()
516   Вызывает System->ReparentSubobjects(Params, HandlesToMove)
519 Вызывает PostDragDropAction(true)
```

<a id="sym-1107563"></a>

## SSubobjectBlueprintEditor::OnMakeNewRootDropAction

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 522 · function

```
void SSubobjectBlueprintEditor::OnMakeNewRootDropAction(FSubobjectEditorTreeNodePtrType DroppedNodePtr)
```

AST · строки 522–546

```
525 Объявляет — FSubobjectEditorTreeNodePtrType SceneRootNodePtr = GetSceneRootNode();
528 Если (!ensure(SceneRootNodePtr.IsValid()))
530   Завершает вызов без значения
532 Если (!ensure(DroppedNodePtr.IsValid()))
534   Завершает вызов без значения
537 Объявляет — const FScopedTransaction TransactionContext(LOCTEXT("MakeNewSceneRoot", "Make New Scene Root"));
539 Объявляет — USubobjectDataSubsystem* Subsystem = USubobjectDataSubsystem::Get();
540 Объявляет — const bool bSuccess = Subsystem->MakeNewSceneRoot( GetObjectContextHandle(), DroppedNodePtr->GetDataHandle(), GetBlueprint());
545 Вызывает PostDragDropAction(true)
```

<a id="sym-1107564"></a>

## SSubobjectBlueprintEditor::PostDragDropAction

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 548 · function

```
void SSubobjectBlueprintEditor::PostDragDropAction(bool bRegenerateTreeNodes)
```

AST · строки 548–555

```
550 Вызывает GUnrealEd->ComponentVisManager.ClearActiveComponentVis()
552 Вызывает UpdateTree(bRegenerateTreeNodes)
554 Вызывает FBlueprintEditorUtils::PostEditChangeBlueprintActors(GetBlueprint(), true)
```

<a id="sym-1107565"></a>

## SSubobjectBlueprintEditor::BuildSceneRootDropActionMenu

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 557 · function

```
TSharedPtr<SWidget> SSubobjectBlueprintEditor::BuildSceneRootDropActionMenu(FSubobjectEditorTreeNodePtrType DroppedOntoNodePtr,FSubobjectEditorTreeNodePtrType DroppedNodePtr)
```

AST · строки 557–605

```
559 Объявляет — FMenuBuilder MenuBuilder(true, CommandList);
561 Объявляет — const FSubobjectData* DroppedNodeData = DroppedNodePtr->GetDataSource();
562 Объявляет — const FSubobjectData* DroppedOntoNodeData = DroppedOntoNodePtr->GetDataSource();
564 Вызывает check(DroppedNodeData)
566 Вызывает MenuBuilder.BeginSection("SceneRootNodeDropActions", LOCTEXT("SceneRootNodeDropActionContextMenu", "Drop Actions"))
568 Объявляет — const FText DroppedVariableNameText = FText::FromName( DroppedNodeData->GetVariableName() );
570 Объявляет — const FText NodeVariableNameText = FText::FromName( DroppedOntoNodeData->GetVariableName() );
572 Объявляет — bool bDroppedInSameBlueprint = true;
574 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DropActionLabel_AttachToRootNode", "Attach"), bDroppedInSameBlueprint ? FText::Format( LOCTEXT("DropActionToolTip_AttachToRootNode", "Attach {0} to {1}."), DroppedVariableNameText, NodeVariableNameText ) : FText::Format( LOCTEXT("DropActionToolTip_AttachToRootNodeFromCopy", "Copy {0} to a new variable and attach it to {1}."), DroppedVariableNameText, NodeVariableNameText ), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSubobjectEditor::OnAttachToDropAction, DroppedOntoNodePtr, DroppedNodePtr), FCanExecuteAction()))
584 Объявляет — const bool bIsDefaultSceneRoot = DroppedNodeData->IsDefaultSceneRoot();
586 Объявляет — FText NewRootNodeText = bIsDefaultSceneRoot ? FText::Format(LOCTEXT("DropActionToolTip_MakeNewRootNodeAndDelete", "Make {0} the new root. The default root will be deleted."), DroppedVariableNameText) : FText::Format(LOCTEXT("DropActionToolTip_MakeNewRootNode", "Make {0} the new root."), DroppedVariableNameText);
590 Объявляет — FText NewRootNodeFromCopyText = bIsDefaultSceneRoot ? FText::Format(LOCTEXT("DropActionToolTip_MakeNewRootNodeFromCopyAndDelete", "Copy {0} to a new variable and make it the new root. The default root will be deleted."), DroppedVariableNameText) : FText::Format(LOCTEXT("DropActionToolTip_MakeNewRootNodeFromCopy", "Copy {0} to a new variable and make it the new root."), DroppedVariableNameText);
594 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DropActionLabel_MakeNewRootNode", "Make New Root"), bDroppedInSameBlueprint ? NewRootNodeText : NewRootNodeFromCopyText, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSubobjectEditor::OnMakeNewRootDropAction, DroppedNodePtr), FCanExecuteAction()))
602 Вызывает MenuBuilder.EndSection()
604 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1107566"></a>

## SSubobjectBlueprintEditor::AddNewSubobject

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 607 · function

```
FSubobjectDataHandle SSubobjectBlueprintEditor::AddNewSubobject(const FSubobjectDataHandle & ParentHandle,UClass * NewClass,UObject * AssetOverride,FText & OutFailReason,TUniquePtr<FScopedTransaction> InOngoingTransaction)
```

AST · строки 607–620

```
609 Объявляет — FAddNewSubobjectParams Params;
610 Записывает в Params.ParentHandle значение ParentHandle
611 Записывает в Params.NewClass значение NewClass
612 Записывает в Params.AssetOverride значение AssetOverride
615 Записывает в Params.BlueprintContext значение GetBlueprint()
616 Объявляет — USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get();
617 Вызывает check(System)
619 Возвращает System->AddNewSubobject(Params, OutFailReason)
```

<a id="sym-1107567"></a>

## SSubobjectBlueprintEditor::PopulateContextMenuImpl

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 622 · function

```
void SSubobjectBlueprintEditor::PopulateContextMenuImpl(UToolMenu * InMenu,TArray<FSubobjectEditorTreeNodePtrType> & InSelectedItems,bool bIsChildActorSubtreeNodeSelected)
```

AST · строки 622–704

```
624 Объявляет — FToolMenuSection& BlueprintSCSSection = InMenu->AddSection("BlueprintSCS");
625 Если (InSelectedItems.Num() == 1)
627   Вызывает BlueprintSCSSection.AddSubMenu( FName("FindReferenceSubMenu"), LOCTEXT("FindReferences_Label", "Find References"), LOCTEXT("FindReferences_Tooltip", "Options for finding references to class members"), FNewToolMenuChoice(FNewMenuDelegate::CreateStatic(&FGraphEditorCommands::BuildFindReferencesMenu)) )
637 Если (IsEditingAllowed())
640   Объявляет — TArray<UClass*> SelectionClasses;
641   Цикл — for (auto NodeIter = InSelectedItems.CreateConstIterator(); NodeIter; ++NodeIter)
643     Объявляет — FSubobjectEditorTreeNodePtrType TreeNode = *NodeIter;
644     Объявляет — const FSubobjectData* Data = TreeNode->GetDataSource();
645     Вызывает check(Data)
647     Если (const UActorComponent* ComponentTemplate = TreeNode->GetComponentTemplate())
650       Если (!Data->IsNativeComponent() || FComponentEditorUtils::GetPropertyForEditableNativeComponent(ComponentTemplate))
652         Вызывает SelectionClasses.Add(ComponentTemplate->GetClass())
657   Если (SelectionClasses.Num())
660     Объявляет — UClass* SelectedClass = UClass::FindCommonBase(SelectionClasses);
662     Объявляет — UBlueprint* Blueprint = GetBlueprint();
663     Если (FBlueprintEditorUtils::CanClassGenerateEvents(SelectedClass) && Blueprint != nullptr)
665       Вызывает BlueprintSCSSection.AddSubMenu( "AddEventSubMenu", LOCTEXT("AddEventSubMenu", "Add Event"), LOCTEXT("ActtionsSubMenu_ToolTip", "Add Event"), FNewMenuDelegate::CreateStatic(&SSubobjectBlueprintEditor::BuildMenuEventsSection, Blueprint, SelectedClass, FCanExecuteAction::CreateSP(this, &SSubobjectEditor::IsEditingAllowed), FGetSelectedObjectsDelegate::CreateSP(this, &SSubobjectEditor::GetSelectedItemsForContextMenu)))
678 Объявляет — TArray<UActorComponent*> SelectedComponents;
679 Перебор — for(const FSubobjectEditorTreeNodePtrType& SelectedNodePtr : InSelectedItems)
681   Вызывает check(SelectedNodePtr->IsValid())
683   Объявляет — const UActorComponent* ComponentTemplate = SelectedNodePtr->GetComponentTemplate();
684   Если (ComponentTemplate)
687     Вызывает SelectedComponents.Add(const_cast<UActorComponent*>(ComponentTemplate))
692 Вызывает FComponentEditorUtils::FillComponentContextMenuOptions(InMenu, SelectedComponents)
695 Если (SelectedComponents.Num() == 1 && !bIsChildActorSubtreeNodeSelected)
698   Если (UChildActorComponent* SelectedChildActorComponent = Cast<UChildActorComponent>(SelectedComponents[0]))
701     Вызывает FChildActorComponentEditorUtils::FillComponentContextMenuOptions(InMenu, SelectedChildActorComponent)
```

<a id="sym-1107568"></a>

## SSubobjectBlueprintEditor::GetSceneRootNode

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 706 · function

```
FSubobjectEditorTreeNodePtrType SSubobjectBlueprintEditor::GetSceneRootNode() const
```

AST · строки 706–723

```
708 Если (RootNodes.Num() == 0)
710   Возвращает nullptr
714 Если (USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get())
716   Объявляет — FSubobjectDataHandle RootHandle = System->FindSceneRootForSubobject(RootNodes[0]->GetDataHandle());
717   Если (RootHandle.IsValid())
719     Возвращает FindSlateNodeForObject(RootHandle.GetSharedDataPtr()->GetObject(), true)
722 Возвращает nullptr
```

<a id="sym-1107569"></a>

## SSubobjectBlueprintEditor::FindSlateNodeForObject

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 725 · function

```
FSubobjectEditorTreeNodePtrType SSubobjectBlueprintEditor::FindSlateNodeForObject(const UObject * InObject,bool bIncludeAttachmentComponents) const
```

AST · строки 725–785

```
727 Если (const UActorComponent* ActorComponent = Cast<UActorComponent>(InObject))
730   Если (!ActorComponent->IsTemplate())
733     Вызывает check(ActorComponent->GetOwner() != NULL)
734     Объявляет — UClass* OwnerClass = ActorComponent->GetOwner()->GetClass();
737     Если (ActorComponent->IsCreatedByConstructionScript())
740       Объявляет — TArray<UBlueprintGeneratedClass*> ParentBPStack;
741       Вызывает UBlueprint::GetBlueprintHierarchyFromClass(OwnerClass, ParentBPStack)
743       Цикл — for (int32 StackIndex = ParentBPStack.Num() - 1; StackIndex >= 0; --StackIndex)
745         Объявляет — USimpleConstructionScript* ParentSCS = ParentBPStack[StackIndex] ? ParentBPStack[StackIndex]->SimpleConstructionScript.Get() : nullptr;
746         Если (ParentSCS)
749           Перебор — for (USCS_Node* SCS_Node : ParentSCS->GetAllNodes())
751             Вызывает check(SCS_Node != nullptr)
752             Если (SCS_Node->GetVariableName() == ActorComponent->GetFName())
755               Записывает в ActorComponent значение SCS_Node->ComponentTemplate
756               Выходит из ближайшего цикла или switch — break;
762     Иначе
765       Объявляет — const AActor* CDO = Cast<AActor>(OwnerClass->GetDefaultObject());
766       Если (CDO)
769         Перебор — for (UActorComponent* ComponentTemplate : CDO->GetComponents())
771           Если (ComponentTemplate && ComponentTemplate->GetFName() == ActorComponent->GetFName())
774             Записывает в ActorComponent значение ComponentTemplate
775             Выходит из ближайшего цикла или switch — break;
781   Записывает в InObject значение ActorComponent
784 Возвращает SSubobjectEditor::FindSlateNodeForObject(InObject, bIncludeAttachmentComponents)
```

<a id="sym-1107570"></a>

## SSubobjectBlueprintEditor::BuildMenuEventsSection

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 787 · function

```
void SSubobjectBlueprintEditor::BuildMenuEventsSection(FMenuBuilder & Menu,UBlueprint * Blueprint,UClass * SelectedClass,FCanExecuteAction CanExecuteActionDelegate,FGetSelectedObjectsDelegate GetSelectedObjectsDelegate)
```

AST · строки 787–854

```
790 Объявляет — TArray<FComponentEventConstructionData> SelectedNodes;
791 Вызывает GetSelectedObjectsDelegate.ExecuteIfBound(SelectedNodes)
793 Операция — struct FMenuEntry { FText Label; FText ToolTip; FUIAction UIAction; }
800 Объявляет — TArray<FMenuEntry> Actions;
801 Объявляет — TArray<FMenuEntry> NodeActions;
803 Цикл — for (TFieldIterator<FMulticastDelegateProperty> PropertyIt(SelectedClass, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
805   Объявляет — FMulticastDelegateProperty* Property = *PropertyIt;
808   Если (!Property->HasAnyPropertyFlags(CPF_Parm) && Property->HasAllPropertyFlags(CPF_BlueprintAssignable))
810     Объявляет — FName EventName = Property->GetFName();
811     Объявляет — int32 ComponentEventViewEntries = 0;
813     Цикл — for (auto NodeIter = SelectedNodes.CreateConstIterator(); NodeIter; ++NodeIter)
815       Если (NodeIter->Component.IsValid())
817         Объявляет — FName VariableName = NodeIter->VariableName;
818         Объявляет — FObjectProperty* VariableProperty = FindFProperty<FObjectProperty>( Blueprint->SkeletonGeneratedClass, VariableName );
820         Если (VariableProperty && FKismetEditorUtilities::FindBoundEventForComponent(Blueprint, EventName, VariableProperty->GetFName()))
822           Объявляет — FMenuEntry NewEntry;
823           Записывает в NewEntry.Label значение (SelectedNodes.Num() > 1) ? FText::Format( LOCTEXT("ViewEvent_ToolTipFor", "{0} for {1}"), FText::FromName(EventName), FText::FromName(VariableName)) : FText::Format( LOCTEXT("ViewEvent_ToolTip", "{0}"), FText::FromName(EventName))
825           Записывает в NewEntry.UIAction значение FUIAction(FExecuteAction::CreateStatic(&SSubobjectBlueprintEditor::ViewEvent, Blueprint, EventName, *NodeIter), CanExecuteActionDelegate)
826           Вызывает NodeActions.Add(NewEntry)
827           Операция — ComponentEventViewEntries++
831     Если (ComponentEventViewEntries < SelectedNodes.Num())
834       Объявляет — FMenuEntry NewEntry;
835       Записывает в NewEntry.Label значение FText::Format(LOCTEXT("AddEvent_ToolTip", "Add {0}" ), FText::FromName(EventName))
836       Записывает в NewEntry.UIAction значение FUIAction(FExecuteAction::CreateStatic(&SSubobjectBlueprintEditor::CreateEventsForSelection, Blueprint, EventName, GetSelectedObjectsDelegate), CanExecuteActionDelegate)
837       Вызывает Actions.Add(NewEntry)
842 Вызывает Menu.BeginSection("AddComponentActions", LOCTEXT("AddEventHeader", "Add Event"))
843 Цикл — for (auto ItemIter = Actions.CreateConstIterator(); ItemIter; ++ItemIter )
845   Вызывает Menu.AddMenuEntry( ItemIter->Label, ItemIter->ToolTip, FSlateIcon(), ItemIter->UIAction )
847 Вызывает Menu.EndSection()
848 Вызывает Menu.BeginSection("ViewComponentActions", LOCTEXT("ViewEventHeader", "View Existing Events"))
849 Цикл — for (auto ItemIter = NodeActions.CreateConstIterator(); ItemIter; ++ItemIter )
851   Вызывает Menu.AddMenuEntry( ItemIter->Label, ItemIter->ToolTip, FSlateIcon(), ItemIter->UIAction )
853 Вызывает Menu.EndSection()
```

<a id="sym-1107571"></a>

## SSubobjectBlueprintEditor::HighlightTreeNode

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 856 · function

```
void SSubobjectBlueprintEditor::HighlightTreeNode(FName TreeNodeName,const FPropertyPath & Property)
```

AST · строки 856–898

```
859 Если (RootNodes.Num() == 0)
861   Завершает вызов без значения
865 Объявляет — FSubobjectEditorTreeNodePtrType FoundNode = nullptr;
867 Объявляет — TSet<FSubobjectEditorTreeNodePtrType> VisitedNodes;
868 Вызывает DepthFirstTraversal(RootNodes[0], VisitedNodes, [&FoundNode, TreeNodeName]( const FSubobjectEditorTreeNodePtrType& CurNodePtr) { if (CurNodePtr->GetDataHandle().IsValid()) { if (CurNodePtr->GetDataHandle().GetSharedDataPtr()->GetVariableName() == TreeNodeName) { FoundNode = CurNodePtr; } } } )
884 Если (FoundNode)
886   Вызывает SelectNode(FoundNode->AsShared(), false)
888   Если (Property != FPropertyPath())
891     Вызывает OnHighlightPropertyInDetailsView.ExecuteIfBound(Property)
894   Завершает вызов без значения
897 Вызывает ClearSelection()
```

<a id="sym-1107572"></a>

## SSubobjectBlueprintEditor::HighlightTreeNode::__anone5a12c5d0302

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 871 · function

```
SSubobjectBlueprintEditor::HighlightTreeNode::__anone5a12c5d0302( const FSubobjectEditorTreeNodePtrType& CurNodePtr)
```

Лямбда AST · строки 871–879

```
869 Захват лямбды — [&FoundNode, TreeNodeName]
872 Если (CurNodePtr->GetDataHandle().IsValid())
874   Если (CurNodePtr->GetDataHandle().GetSharedDataPtr()->GetVariableName() == TreeNodeName)
876     Записывает в FoundNode значение CurNodePtr
```

<a id="sym-1107573"></a>

## SSubobjectBlueprintEditor::CreateEventsForSelection

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 900 · function

```
void SSubobjectBlueprintEditor::CreateEventsForSelection(UBlueprint * Blueprint,FName EventName,FGetSelectedObjectsDelegate GetSelectedObjectsDelegate)
```

AST · строки 900–912

```
902 Если (EventName != NAME_None)
904   Объявляет — TArray<FComponentEventConstructionData> SelectedNodes;
905   Вызывает GetSelectedObjectsDelegate.ExecuteIfBound(SelectedNodes)
907   Цикл — for (auto SelectionIter = SelectedNodes.CreateConstIterator(); SelectionIter; ++SelectionIter)
909     Вызывает ConstructEvent(Blueprint, EventName, *SelectionIter)
```

<a id="sym-1107574"></a>

## SSubobjectBlueprintEditor::ConstructEvent

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 914 · function

```
void SSubobjectBlueprintEditor::ConstructEvent(UBlueprint * Blueprint,const FName EventName,const FComponentEventConstructionData EventData)
```

AST · строки 914–926

```
917 Объявляет — FObjectProperty* VariableProperty = FindFProperty<FObjectProperty>(Blueprint->SkeletonGeneratedClass, EventData.VariableName );
919 Если (VariableProperty)
921   Если (!FKismetEditorUtilities::FindBoundEventForComponent(Blueprint, EventName, VariableProperty->GetFName()))
923     Вызывает FKismetEditorUtilities::CreateNewBoundEventForComponent(EventData.Component.Get(), EventName, Blueprint, VariableProperty)
```

<a id="sym-1107575"></a>

## SSubobjectBlueprintEditor::ViewEvent

Source/Editor/SubobjectEditor/Private/SSubobjectBlueprintEditor.cpp, строка 928 · function

```
void SSubobjectBlueprintEditor::ViewEvent(UBlueprint * Blueprint,const FName EventName,const FComponentEventConstructionData EventData)
```

AST · строки 928–941

```
931 Объявляет — FObjectProperty* VariableProperty = FindFProperty<FObjectProperty>(Blueprint->SkeletonGeneratedClass, EventData.VariableName);
933 Если (VariableProperty)
935   Объявляет — const UK2Node_ComponentBoundEvent* ExistingNode = FKismetEditorUtilities::FindBoundEventForComponent(Blueprint, EventName, VariableProperty->GetFName());
936   Если (ExistingNode)
938     Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(ExistingNode)
```

<a id="sym-1107576"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 76 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSubobjectEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1107577"></a>

## SubobjectEditorUtils::ContainsChildActorSubtreeNode

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 88 · function

```
bool SubobjectEditorUtils::ContainsChildActorSubtreeNode(const TArray<FSubobjectEditorTreeNodePtrType> & InNodePtrs)
```

AST · строки 88–100

```
90 Перебор — for (FSubobjectEditorTreeNodePtrType NodePtr : InNodePtrs)
92   Объявляет — const FSubobjectData* Data = NodePtr ? NodePtr->GetDataSource() : nullptr;
93   Если (Data && Data->IsChildActorSubtreeObject())
95     Возвращает true
99 Возвращает false
```

<a id="sym-1107578"></a>

## SubobjectEditorUtils::IsChildActorTreeViewExpansionEnabled

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 103 · function

```
bool SubobjectEditorUtils::IsChildActorTreeViewExpansionEnabled()
```

AST · строки 103–107

```
105 Объявляет — const UBlueprintEditorProjectSettings* EditorProjectSettings = GetDefault<UBlueprintEditorProjectSettings>();
106 Возвращает EditorProjectSettings->bEnableChildActorExpansionInTreeView
```

<a id="sym-1107579"></a>

## SubobjectEditorUtils::OnSetChildActorTreeViewVisualizationMode

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 109 · function

```
void SubobjectEditorUtils::OnSetChildActorTreeViewVisualizationMode(const UChildActorComponent * InChildActorComponent,EChildActorComponentTreeViewVisualizationMode InMode,TWeakPtr<SSubobjectEditor> InWeakSubobjectEditorPtr)
```

AST · строки 109–124

```
111 Если (!InChildActorComponent)
113   Завершает вызов без значения
117 Вызывает const_cast<UChildActorComponent*>(InChildActorComponent)->SetEditorTreeViewVisualizationMode(InMode)
119 Объявляет — TSharedPtr<SSubobjectEditor> SubobjectEditor = InWeakSubobjectEditorPtr.Pin();
120 Если (SubobjectEditor.IsValid())
122   Вызывает SubobjectEditor->UpdateTree()
```

<a id="sym-1107580"></a>

## SubobjectEditorUtils::FillChildActorContextMenuOptions

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 126 · function

```
void SubobjectEditorUtils::FillChildActorContextMenuOptions(UToolMenu * Menu,const FSubobjectEditorTreeNodePtrType InNodePtr)
```

AST · строки 126–169

```
128 Если (!IsChildActorTreeViewExpansionEnabled())
130   Завершает вызов без значения
133 Если (!InNodePtr || !InNodePtr->IsChildSubtreeNode())
135   Завершает вызов без значения
138 Вызывает check(InNodePtr.IsValid())
140 Объявляет — const UChildActorComponent* ChildActorComponent = Cast<UChildActorComponent>(InNodePtr->GetComponentTemplate());
141 Если (!ChildActorComponent)
143   Завершает вызов без значения
146 Объявляет — FToolMenuSection& Section = Menu->AddSection("ChildActor", LOCTEXT("ChildActorHeading", "Child Actor"));
148 Объявляет — TWeakPtr<SSubobjectEditor> WeakEditorPtr;
149 Если (USubobjectEditorMenuContext* MenuContext = Menu->FindContext<USubobjectEditorMenuContext>())
151   Записывает в WeakEditorPtr значение MenuContext->SubobjectEditor
154 Вызывает Section.AddMenuEntry( "SetChildActorOnlyMode", LOCTEXT("SetChildActorOnlyMode_Label", "Switch to Child Actor Only Mode"), LOCTEXT("SetChildActorOnlyMode_ToolTip", "Visualize this child actor's template/instance subtree in place of its parent component node."), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic( &SubobjectEditorUtils::OnSetChildActorTreeViewVisualizationMode, ChildActorComponent, EChildActorComponentTreeViewVisualizationMode::ChildActorOnly, WeakEditorPtr), FCanExecuteAction() ) )
```

<a id="sym-1107581"></a>

## FSubobjectEditorTreeNode::FSubobjectEditorTreeNode

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 175 · function

```
FSubobjectEditorTreeNode::FSubobjectEditorTreeNode(const FSubobjectDataHandle & SubobjectDataSource,bool InbIsSeperator)
```

AST · строки 175–181

```
176 Инициализирует — : DataHandle(SubobjectDataSource) , FilterFlags((uint8)EFilteredState::Unknown) , bIsSeperator(InbIsSeperator)
180 Вызывает check(IsValid())
```

<a id="sym-1107582"></a>

## FSubobjectEditorTreeNode::GetDisplayString

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 183 · function

```
FString FSubobjectEditorTreeNode::GetDisplayString() const
```

AST · строки 183–187

```
185 Объявляет — FSubobjectData* Data = GetDataSource();
186 Возвращает Data ? Data->GetDisplayString() : TEXT("Unknown")
```

<a id="sym-1107583"></a>

## FSubobjectEditorTreeNode::IsComponentNode

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 189 · function

```
bool FSubobjectEditorTreeNode::IsComponentNode() const
```

AST · строки 189–193

```
191 Объявляет — FSubobjectData* Data = GetDataSource();
192 Возвращает Data ? Data->IsComponent() : false
```

<a id="sym-1107584"></a>

## FSubobjectEditorTreeNode::IsNativeComponent

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 195 · function

```
bool FSubobjectEditorTreeNode::IsNativeComponent() const
```

AST · строки 195–199

```
197 Объявляет — FSubobjectData* Data = GetDataSource();
198 Возвращает Data ? Data->IsNativeComponent() : false
```

<a id="sym-1107585"></a>

## FSubobjectEditorTreeNode::IsRootActorNode

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 201 · function

```
bool FSubobjectEditorTreeNode::IsRootActorNode() const
```

Результат определяет оператор == для левого операнда ParentNodePtr и правого операнда nullptr.

AST · строки 201–205

```
204 Возвращает ParentNodePtr == nullptr
```

<a id="sym-1107586"></a>

## FSubobjectEditorTreeNode::GetVariableName

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 207 · function

```
FName FSubobjectEditorTreeNode::GetVariableName() const
```

AST · строки 207–211

```
209 Объявляет — const FSubobjectData* const Data = GetDataSource();
210 Возвращает Data->GetVariableName()
```

<a id="sym-1107587"></a>

## FSubobjectEditorTreeNode::CanReparent

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 213 · function

```
bool FSubobjectEditorTreeNode::CanReparent() const
```

AST · строки 213–217

```
215 Объявляет — const FSubobjectData* const Data = GetDataSource();
216 Возвращает Data->CanReparent()
```

<a id="sym-1107588"></a>

## FSubobjectEditorTreeNode::GetComponentTemplate

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 219 · function

```
const UActorComponent * FSubobjectEditorTreeNode::GetComponentTemplate() const
```

AST · строки 219–223

```
221 Объявляет — const FSubobjectData* Data = GetDataSource();
222 Возвращает Data ? Data->GetComponentTemplate() : nullptr
```

<a id="sym-1107589"></a>

## FSubobjectEditorTreeNode::GetObject

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 225 · function

```
const UObject * FSubobjectEditorTreeNode::GetObject(bool bEvenIfPendingKill) const
```

AST · строки 225–229

```
227 Объявляет — const FSubobjectData* Data = GetDataSource();
228 Возвращает Data ? Data->GetObject() : nullptr
```

<a id="sym-1107590"></a>

## FSubobjectEditorTreeNode::GetDataSource

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 231 · function

```
FSubobjectData * FSubobjectEditorTreeNode::GetDataSource() const
```

AST · строки 231–234

```
233 Возвращает DataHandle.GetSharedDataPtr().Get()
```

<a id="sym-1107591"></a>

## FSubobjectEditorTreeNode::IsChildSubtreeNode

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 236 · function

```
bool FSubobjectEditorTreeNode::IsChildSubtreeNode() const
```

AST · строки 236–240

```
238 Объявляет — const FSubobjectData* Data = GetDataSource();
239 Возвращает Data ? Data->IsChildActorSubtreeObject() : false
```

<a id="sym-1107592"></a>

## FSubobjectEditorTreeNode::IsAttachedTo

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 242 · function

```
bool FSubobjectEditorTreeNode::IsAttachedTo(FSubobjectEditorTreeNodePtrType InNodePtr) const
```

AST · строки 242–256

```
244 Объявляет — FSubobjectEditorTreeNodePtrType TestParentPtr = ParentNodePtr;
245 Цикл с условием — while (TestParentPtr.IsValid())
247   Если (TestParentPtr == InNodePtr)
249     Возвращает true
252   Записывает в TestParentPtr значение TestParentPtr->ParentNodePtr
255 Возвращает false
```

<a id="sym-1107593"></a>

## FSubobjectEditorTreeNode::IsDirectlyAttachedTo

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 258 · function

```
bool FSubobjectEditorTreeNode::IsDirectlyAttachedTo(FSubobjectEditorTreeNodePtrType InNodePtr) const
```

Результат определяет оператор == для левого операнда ParentNodePtr и правого операнда InNodePtr.

AST · строки 258–261

```
260 Возвращает ParentNodePtr == InNodePtr
```

<a id="sym-1107594"></a>

## FSubobjectEditorTreeNode::CanDelete

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 263 · function

```
bool FSubobjectEditorTreeNode::CanDelete() const
```

AST · строки 263–270

```
265 Если (const FSubobjectData* Data = GetDataSource())
267   Возвращает Data->CanDelete()
269 Возвращает false
```

<a id="sym-1107595"></a>

## FSubobjectEditorTreeNode::CanRename

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 272 · function

```
bool FSubobjectEditorTreeNode::CanRename() const
```

AST · строки 272–279

```
274 Если (const FSubobjectData* Data = GetDataSource())
276   Возвращает Data->CanRename()
278 Возвращает false
```

<a id="sym-1107596"></a>

## FSubobjectEditorTreeNode::AddChild

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 281 · function

```
void FSubobjectEditorTreeNode::AddChild(FSubobjectEditorTreeNodePtrType AttachToPtr)
```

AST · строки 281–293

```
283 Вызывает check(AttachToPtr->IsValid())
286 Если (AttachToPtr->GetParent())
288   Вызывает AttachToPtr->GetParent()->RemoveChild(AttachToPtr)
291 Вызывает Children.AddUnique(AttachToPtr)
292 Записывает в AttachToPtr->ParentNodePtr значение AsShared()
```

<a id="sym-1107597"></a>

## FSubobjectEditorTreeNode::RemoveChild

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 295 · function

```
void FSubobjectEditorTreeNode::RemoveChild(FSubobjectEditorTreeNodePtrType InChildNodePtr)
```

AST · строки 295–299

```
297 Вызывает Children.Remove(InChildNodePtr)
298 Вызывает InChildNodePtr->ParentNodePtr.Reset()
```

<a id="sym-1107598"></a>

## FSubobjectEditorTreeNode::FindChild

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 301 · function

```
FSubobjectEditorTreeNodePtrType FSubobjectEditorTreeNode::FindChild(const FSubobjectDataHandle & InHandle)
```

AST · строки 301–311

```
303 Перебор — for (const FSubobjectEditorTreeNodePtrType& Child : Children)
305   Если (Child->GetDataHandle() == InHandle)
307     Возвращает Child
310 Возвращает FSubobjectEditorTreeNodePtrType()
```

<a id="sym-1107599"></a>

## FSubobjectEditorTreeNode::IsFlaggedForFiltration

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 313 · function

```
bool FSubobjectEditorTreeNode::IsFlaggedForFiltration() const
```

AST · строки 313–316

```
315 Возвращает FilterFlags != EFilteredState::Unknown ? (FilterFlags & EFilteredState::FilteredInMask) == 0 : false
```

<a id="sym-1107600"></a>

## FSubobjectEditorTreeNode::SetCachedFilterState

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 318 · function

```
void FSubobjectEditorTreeNode::SetCachedFilterState(bool bMatchesFilter,bool bUpdateParent)
```

AST · строки 318–348

```
320 Объявляет — bool bFlagsChanged = false;
321 Если ((FilterFlags & EFilteredState::Unknown) == EFilteredState::Unknown)
323   Записывает в FilterFlags значение 0x00
324   Записывает в bFlagsChanged значение true
327 Если (bMatchesFilter)
329   Обновляет bFlagsChanged операцией |= с (FilterFlags & EFilteredState::MatchesFilter) == 0
330   Обновляет FilterFlags операцией |= с EFilteredState::MatchesFilter
332 Иначе
334   Обновляет bFlagsChanged операцией |= с (FilterFlags & EFilteredState::MatchesFilter) != 0
335   Обновляет FilterFlags операцией &= с ~EFilteredState::MatchesFilter
338 Объявляет — const bool bHadChildMatch = (FilterFlags & EFilteredState::ChildMatches) != 0;
341 Вызывает RefreshCachedChildFilterState(/*bUpdateParent =*/false)
343 Обновляет bFlagsChanged операцией |= с bHadChildMatch != ((FilterFlags & EFilteredState::ChildMatches) != 0)
344 Если (bUpdateParent && bFlagsChanged)
346   Вызывает ApplyFilteredStateToParent()
```

<a id="sym-1107601"></a>

## FSubobjectEditorTreeNode::ApplyFilteredStateToParent

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 350 · function

```
void FSubobjectEditorTreeNode::ApplyFilteredStateToParent()
```

AST · строки 350–395

```
352 Объявляет — FSubobjectEditorTreeNode* Child = this;
353 Цикл с условием — while (Child->ParentNodePtr.IsValid())
355   Объявляет — FSubobjectEditorTreeNode* Parent = Child->ParentNodePtr.Get();
357   Если (!IsFlaggedForFiltration())
359     Если ((Parent->FilterFlags & EFilteredState::ChildMatches) == 0)
361       Обновляет Parent->FilterFlags операцией |= с EFilteredState::ChildMatches
363     Иначе
366       Выходит из ближайшего цикла или switch — break;
370   Иначе
370     Если (Parent->FilterFlags & EFilteredState::ChildMatches)
372       Обновляет Parent->FilterFlags операцией &= с ~EFilteredState::ChildMatches
373       Перебор — for (const FSubobjectEditorTreeNodePtrType& Sibling : Parent->Children)
375         Если (Sibling.Get() == Child)
377           Переходит к следующей итерации — continue;
380         Если (Sibling->FilterFlags & EFilteredState::FilteredInMask)
382           Обновляет Parent->FilterFlags операцией |= с EFilteredState::ChildMatches
383           Выходит из ближайшего цикла или switch — break;
387       Если (Parent->FilterFlags & EFilteredState::ChildMatches)
390         Выходит из ближайшего цикла или switch — break;
393   Записывает в Child значение Parent
```

<a id="sym-1107602"></a>

## FSubobjectEditorTreeNode::RefreshCachedChildFilterState

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 397 · function

```
void FSubobjectEditorTreeNode::RefreshCachedChildFilterState(bool bUpdateParent)
```

AST · строки 397–423

```
399 Объявляет — const bool bContainedMatch = !IsFlaggedForFiltration();
401 Обновляет FilterFlags операцией &= с ~EFilteredState::ChildMatches
402 Перебор — for (FSubobjectEditorTreeNodePtrType Child : Children)
405   Если (Child->IsSeperator())
407     Переходит к следующей итерации — continue;
410   Если (!Child->IsFlaggedForFiltration())
412     Обновляет FilterFlags операцией |= с EFilteredState::ChildMatches
413     Выходит из ближайшего цикла или switch — break;
416 Объявляет — const bool bContainsMatch = !IsFlaggedForFiltration();
418 Объявляет — const bool bStateChange = bContainedMatch != bContainsMatch;
419 Если (bUpdateParent && bStateChange)
421   Вызывает ApplyFilteredStateToParent()
```

<a id="sym-1107603"></a>

## FSubobjectEditorTreeNode::RefreshFilteredState

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 425 · function

```
bool FSubobjectEditorTreeNode::RefreshFilteredState(const UClass * InFilterType,const TArray<FString> & InFilterTerms,bool bRecursive)
```

AST · строки 425–461

```
427 Объявляет — bool bHasAnyVisibleChildren = false;
428 Если (bRecursive)
430   Перебор — for (FSubobjectEditorTreeNodePtrType Child : GetChildren())
432     Обновляет bHasAnyVisibleChildren операцией |= с Child->RefreshFilteredState(InFilterType, InFilterTerms, bRecursive)
437 Если (IsRootActorNode())
439   Вызывает SetCachedFilterState(bHasAnyVisibleChildren, /*bUpdateParent =*/!bRecursive)
440   Возвращает bHasAnyVisibleChildren
443 Объявляет — bool bIsFilteredOut = InFilterType && !MatchesFilterType(InFilterType);
444 Если (!bIsFilteredOut && !IsSeperator())
446   Объявляет — FString DisplayStr = GetDisplayString();
447   Перебор — for (const FString& FilterTerm : InFilterTerms)
449     Если (!DisplayStr.Contains(FilterTerm))
451       Записывает в bIsFilteredOut значение true
458 Объявляет — const bool bUpdateParent = !bRecursive;
459 Вызывает SetCachedFilterState(!bIsFilteredOut, bUpdateParent)
460 Возвращает !bIsFilteredOut
```

<a id="sym-1107604"></a>

## FSubobjectEditorTreeNode::MatchesFilterType

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 463 · function

```
bool FSubobjectEditorTreeNode::MatchesFilterType(const UClass * InFilterType) const
```

AST · строки 463–482

```
465 Если (IsComponentNode())
467   Если (const UActorComponent* ComponentObject = GetComponentTemplate())
469     Объявляет — const UClass* ComponentClass = ComponentObject->GetClass();
470     Вызывает check(ComponentClass)
472     Если (ComponentClass->IsChildOf(InFilterType))
474       Возвращает true
477   Возвращает false
481 Возвращает true
```

<a id="sym-1107605"></a>

## FSubobjectEditorTreeNode::SetOngoingCreateTransaction

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 484 · function

```
void FSubobjectEditorTreeNode::SetOngoingCreateTransaction(TUniquePtr<FScopedTransaction> InTransaction)
```

AST · строки 484–487

```
486 Записывает в OngoingCreateTransaction значение MoveTemp(InTransaction)
```

<a id="sym-1107606"></a>

## FSubobjectEditorTreeNode::CloseOngoingCreateTransaction

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 489 · function

```
void FSubobjectEditorTreeNode::CloseOngoingCreateTransaction()
```

Передаёт управление OngoingCreateTransaction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 489–492

```
491 Вызывает OngoingCreateTransaction.Reset()
```

<a id="sym-1107607"></a>

## FSubobjectEditorTreeNode::ForEachNodeImpl

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 494 · function

```
void FSubobjectEditorTreeNode::ForEachNodeImpl(TFunctionRef<void (FSubobjectEditorTreeNode & Data)> Ftor)
```

AST · строки 494–502

```
496 Перебор — for(const FSubobjectEditorTreeNodePtrType& Child : Children)
498   Вызывает Child->ForEachNodeImpl(Ftor)
501 Вызывает Ftor(*this)
```

<a id="sym-1107608"></a>

## FSubobjectEditorTreeNode::DisposeUnsafe

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 504 · function

```
void FSubobjectEditorTreeNode::DisposeUnsafe()
```

AST · строки 504–511

```
506 Если (FSubobjectData* Data = GetDataSource())
508   Вызывает Data->DisposeUnsafe()
510 Записывает в ParentNodePtr значение FSubobjectEditorTreeNodePtrType()
```

<a id="sym-1107609"></a>

## FSubobjectRowDragDropOp::HoverTargetChanged

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 532 · prototype

```
void FSubobjectRowDragDropOp::HoverTargetChanged()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107614)

Комментарий исходника

```
FGraphEditorDragDropAction interface
```

<a id="sym-1107610"></a>

## FSubobjectRowDragDropOp::DroppedOnNode

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 533 · prototype

```
FReply FSubobjectRowDragDropOp::DroppedOnNode(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107615)

<a id="sym-1107611"></a>

## FSubobjectRowDragDropOp::DroppedOnPanel

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 534 · prototype

```
FReply FSubobjectRowDragDropOp::DroppedOnPanel(const TSharedRef<class SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107616)

<a id="sym-1107612"></a>

## FSubobjectRowDragDropOp::New

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 543 · prototype

```
TSharedRef<FSubobjectRowDragDropOp> FSubobjectRowDragDropOp::New(FName InVariableName,UStruct * InVariableSource,FNodeCreationAnalytic AnalyticCallback)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107613)

<a id="sym-1107613"></a>

## FSubobjectRowDragDropOp::New

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 546 · function

```
TSharedRef<FSubobjectRowDragDropOp> FSubobjectRowDragDropOp::New(FName InVariableName,UStruct * InVariableSource,FNodeCreationAnalytic AnalyticCallback)
```

AST · строки 546–554

```
548 Объявляет — TSharedPtr<FSubobjectRowDragDropOp> Operation = MakeShareable(new FSubobjectRowDragDropOp);
549 Записывает в Operation->VariableName значение InVariableName
550 Записывает в Operation->VariableSource значение InVariableSource
551 Записывает в Operation->AnalyticCallback значение AnalyticCallback
552 Вызывает Operation->Construct()
553 Возвращает Operation.ToSharedRef()
```

<a id="sym-1107614"></a>

## FSubobjectRowDragDropOp::HoverTargetChanged

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 556 · function

```
void FSubobjectRowDragDropOp::HoverTargetChanged()
```

AST · строки 556–608

```
558 Объявляет — bool bHoverHandled = false;
560 Объявляет — FSlateColor IconTint = FLinearColor::White;
561 Объявляет — const FSlateBrush* ErrorSymbol = FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
563 Если (SourceNodes.Num() > 1)
566   Объявляет — UK2Node_Variable* VarNodeUnderCursor = Cast<UK2Node_Variable>(GetHoveredNode());
567   Если (VarNodeUnderCursor != nullptr)
570     Объявляет — FText Message = LOCTEXT("InvalidMultiDropTarget", "Cannot replace node with multiple nodes");
571     Вызывает SetSimpleFeedbackMessage(ErrorSymbol, IconTint, Message)
573     Записывает в bHoverHandled значение true
577 Если (!bHoverHandled)
579   Если (SubobjectEditorUtils::ContainsChildActorSubtreeNode(SourceNodes))
582     Объявляет — FText Message = LOCTEXT("ChildActorDragDropAddVariableNode_Unsupported", "This operation is not currently supported for one or more of the selected components.");
583     Вызывает SetSimpleFeedbackMessage(ErrorSymbol, IconTint, Message)
585   Иначе
585     Если (FProperty* VariableProperty = GetVariableProperty())
587       Объявляет — const FSlateBrush* PrimarySymbol = nullptr;
588       Объявляет — const FSlateBrush* SecondarySymbol = nullptr;
589       Объявляет — FSlateColor PrimaryColor;
590       Объявляет — FSlateColor SecondaryColor;
591       Вызывает GetDefaultStatusSymbol(/*out*/ PrimarySymbol, /*out*/ PrimaryColor, /*out*/ SecondarySymbol, /*out*/ SecondaryColor)
594       Вызывает SetSimpleFeedbackMessage(PrimarySymbol, PrimaryColor, VariableProperty->GetDisplayNameText(), SecondarySymbol, SecondaryColor)
596     Иначе
598       Объявляет — FText Message = LOCTEXT("CannotFindProperty", "Cannot find corresponding variable (make sure component has been assigned to one)");
599       Вызывает SetSimpleFeedbackMessage(ErrorSymbol, IconTint, Message)
601   Записывает в bHoverHandled значение true
604 Если (!bHoverHandled)
606   Вызывает FKismetVariableDragDropAction::HoverTargetChanged()
```

<a id="sym-1107615"></a>

## FSubobjectRowDragDropOp::DroppedOnNode

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 610 · function

```
FReply FSubobjectRowDragDropOp::DroppedOnNode(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

AST · строки 610–618

```
613 Если (SourceNodes.Num() == 1)
615   Вызывает FKismetVariableDragDropAction::DroppedOnNode(ScreenPosition, GraphPosition)
617 Возвращает FReply::Handled()
```

<a id="sym-1107616"></a>

## FSubobjectRowDragDropOp::DroppedOnPanel

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 620 · function

```
FReply FSubobjectRowDragDropOp::DroppedOnPanel(const TSharedRef<class SWidget> & Panel,const FVector2f & ScreenPosition,const FVector2f & GraphPosition,UEdGraph & Graph)
```

AST · строки 620–658

```
622 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SSubobjectEditorAddMultipleNodes", "Add Component Nodes"));
624 Объявляет — TArray<UK2Node_VariableGet*> OriginalVariableNodes;
625 Вызывает Graph.GetNodesOfClass<UK2Node_VariableGet>(OriginalVariableNodes)
628 Объявляет — FVector2f GraphPositionToPlace = GraphPosition;
629 Перебор — for (FSubobjectEditorTreeNodePtrType& SourceNode : SourceNodes)
631   Объявляет — FSubobjectData* Data = SourceNode->GetDataSource();
632   Если (!Data)
634     Переходит к следующей итерации — continue;
637   Записывает в VariableName значение Data->GetVariableName()
638   Вызывает FKismetVariableDragDropAction::DroppedOnPanel(Panel, ScreenPosition, GraphPositionToPlace, Graph)
640   Обновляет GraphPositionToPlace.Y операцией += с 50.0f
643 Объявляет — TArray<UK2Node_VariableGet*> ResultVariableNodes;
644 Вызывает Graph.GetNodesOfClass<UK2Node_VariableGet>(ResultVariableNodes)
646 Если (ResultVariableNodes.Num() - OriginalVariableNodes.Num() > 1)
648   Объявляет — TSet<const UEdGraphNode*> NodeSelection;
651   Цикл — for (int32 NodeIdx = ResultVariableNodes.Num() - 1; NodeIdx >= OriginalVariableNodes.Num(); --NodeIdx)
653     Вызывает NodeSelection.Add(ResultVariableNodes[NodeIdx])
655   Вызывает Graph.SelectNodeSet(NodeSelection)
657 Возвращает FReply::Handled()
```

<a id="sym-1107617"></a>

## SSubobjectEditorDragDropTree::Construct

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 663 · function

```
void SSubobjectEditorDragDropTree::Construct(const FArguments & InArgs)
```

AST · строки 663–683

```
665 Объявляет — STreeView<FSubobjectEditorTreeNodePtrType>::FArguments BaseArgs;
666 Вызывает BaseArgs.OnGenerateRow(InArgs._OnGenerateRow) .OnItemScrolledIntoView(InArgs._OnItemScrolledIntoView) .OnGetChildren(InArgs._OnGetChildren) .OnSetExpansionRecursive(InArgs._OnSetExpansionRecursive) .TreeItemsSource(InArgs._TreeItemsSource) .OnContextMenuOpening(InArgs._OnContextMenuOpening) .OnMouseButtonDoubleClick(InArgs._OnMouseButtonDoubleClick) .OnSelectionChanged(InArgs._OnSelectionChanged) .SelectionMode(InArgs._SelectionMode) .HeaderRow(InArgs._HeaderRow) .ClearSelectionOnClick(InArgs._ClearSelectionOnClick) .ExternalScrollbar(InArgs._ExternalScrollbar) .OnEnteredBadState(InArgs._OnTableViewBadState) .HighlightParentNodesForSelection(true)
681 Записывает в SubobjectEditor значение InArgs._SubobjectEditor
682 Вызывает STreeView<FSubobjectEditorTreeNodePtrType>::Construct(BaseArgs)
```

<a id="sym-1107618"></a>

## SSubobjectEditorDragDropTree::OnDragOver

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 685 · function

```
FReply SSubobjectEditorDragDropTree::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 685–719

```
687 Объявляет — FReply Handled = FReply::Unhandled();
689 Если (SubobjectEditor != nullptr)
691   Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
692   Если (Operation.IsValid() && (Operation->IsOfType<FExternalDragOperation>() || Operation->IsOfType<FAssetDragDropOp>()))
694     Записывает в Handled значение AssetUtil::CanHandleAssetDrag(DragDropEvent)
696     Если (!Handled.IsEventHandled())
698       Если (Operation->IsOfType<FAssetDragDropOp>())
700         Объявляет — const TSharedPtr<FAssetDragDropOp> AssetDragDropOp = StaticCastSharedPtr<FAssetDragDropOp>(Operation);
702         Перебор — for (const FAssetData& AssetData : AssetDragDropOp->GetAssets())
704           Если (UClass* AssetClass = AssetData.GetClass())
706             Если (AssetClass->IsChildOf(UClass::StaticClass()))
708               Записывает в Handled значение FReply::Handled()
709               Выходит из ближайшего цикла или switch — break;
718 Возвращает Handled
```

<a id="sym-1107619"></a>

## SSubobjectEditorDragDropTree::OnDrop

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 721 · function

```
FReply SSubobjectEditorDragDropTree::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 721–731

```
723 Если (SubobjectEditor != nullptr)
725   Возвращает SubobjectEditor->TryHandleAssetDragDropOperation(DragDropEvent)
727 Иначе
729   Возвращает FReply::Unhandled()
```

<a id="sym-1107620"></a>

## SSubobject_RowWidget::Construct

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 736 · function

```
void SSubobject_RowWidget::Construct(const FArguments & InArgs,TWeakPtr<SSubobjectEditor> InEditor,FSubobjectEditorTreeNodePtrType InNodePtr,TSharedPtr<STableViewBase> InOwnerTableView)
```

AST · строки 736–757

```
738 Вызывает check(InNodePtr.IsValid())
739 Записывает в SubobjectEditor значение InEditor
740 Записывает в SubobjectPtr значение InNodePtr
742 Объявляет — bool bIsSeparator = InNodePtr->IsSeperator();
744 Объявляет — FSuperRowType::FArguments Args = FSuperRowType::FArguments() .Style(bIsSeparator ? &FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.NoHoverTableRow") : &FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow")) //@todo create editor style for the SCS tree .Padding(FMargin(0.f, 4.f, 0.f, 4.f)) .ShowSelection(!bIsSeparator) .OnDragDetected(this, &SSubobject_RowWidget::HandleOnDragDetected) .OnDragEnter(this, &SSubobject_RowWidget::HandleOnDragEnter) .OnDragLeave(this, &SSubobject_RowWidget::HandleOnDragLeave) .OnCanAcceptDrop(this, &SSubobject_RowWidget::HandleOnCanAcceptDrop) .OnAcceptDrop(this, &SSubobject_RowWidget::HandleOnAcceptDrop);
756 Вызывает SMultiColumnTableRow<FSubobjectEditorTreeNodePtrType>::Construct(Args, InOwnerTableView.ToSharedRef())
```

<a id="sym-1107621"></a>

## SSubobject_RowWidget::GenerateWidgetForColumn

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 760 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SSubobject_RowWidget::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 760–882

```
762 Объявляет — FSubobjectEditorTreeNodePtrType Node = GetSubobjectPtr();
763 Вызывает check(Node)
765 Если (Node->IsSeperator())
767   Возвращает SNew(SBox) .Padding(1.f) [ SNew(SSeparator) .SeparatorImage(FAppStyle::Get().GetBrush("Menu.Separator")) .Thickness(1.f) ]
776 Объявляет — FSubobjectData* Data = Node->GetDataSource();
778 Если (ColumnName == SubobjectTree_ColumnName_ComponentClass)
780   Записывает в InlineWidget значение SNew(SInlineEditableTextBlock) .Text(this, &SSubobject_RowWidget::GetNameLabel) .OnVerifyTextChanged(this, &SSubobject_RowWidget::OnNameTextVerifyChanged) .OnTextCommitted(this, &SSubobject_RowWidget::OnNameTextCommit) .IsSelected(this, &SSubobject_RowWidget::IsSelectedExclusively) .IsReadOnly(this, &SSubobject_RowWidget::IsReadOnly)
788   Вызывает Node->SetRenameRequestedDelegate(FSubobjectEditorTreeNode::FOnRenameRequested::CreateSP(InlineWidget.Get(), &SInlineEditableTextBlock::EnterEditingMode))
789   Вызывает InlineWidget->AddMetadata<FTagMetaData>(MakeShared<FTagMetaData>(SubobjectEditor_ClearFocusOnDuplicate))
791   Объявляет — const bool IsRootActorNode = Data->IsRootActor();
793   Объявляет — TSharedRef<SHorizontalBox> Contents = SNew(SHorizontalBox) .ToolTip(CreateToolTipWidget()) + SHorizontalBox::Slot() .Padding(FMargin(IsRootActorNode ? 0.f : 4.f, 0.f, 0.f, 0.f)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SExpanderArrow, SharedThis(this)) .Visibility(IsRootActorNode ? EVisibility::Collapsed : EVisibility::Visible) ] + SHorizontalBox::Slot() .Padding(FMargin(IsRootActorNode ? 4.f : 0.f, 0.f, 0.f, 0.f)) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(GetIconBrush()) .ColorAndOpacity(this, &SSubobject_RowWidget::GetColorTintForIcon) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() .Padding(6.f, 0.f, 0.f, 0.f) [ InlineWidget.ToSharedRef() ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(1.0f) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(this, &SSubobject_RowWidget::GetObjectContextText) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(4.f, 0.f, 4.f, 0.f) [ GetInheritedLinkWidget() ];
840   Возвращает Contents
842 Иначе
842   Если (ColumnName == SubobjectTree_ColumnName_Asset)
844     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility(this, &SSubobject_RowWidget::GetAssetVisibility) .Text(this, &SSubobject_RowWidget::GetAssetName) .ToolTipText(this, &SSubobject_RowWidget::GetAssetPath) ]
855   Иначе
855     Если (ColumnName == SubobjectTree_ColumnName_Mobility)
857       Если (Data && Data->GetComponentTemplate())
859         Объявляет — TSharedPtr<SToolTip> MobilityTooltip = SNew(SToolTip) .Text(this, &SSubobject_RowWidget::GetMobilityToolTipText);
862         Возвращает SNew(SHorizontalBox) .ToolTip(MobilityTooltip) .Visibility(EVisibility::Visible) // so we still get tooltip text for an empty SHorizontalBox + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(SImage) .Image(this, &SSubobject_RowWidget::GetMobilityIconImage) .ToolTip(MobilityTooltip) ]
874       Иначе
876         Возвращает SNew(SSpacer)
880 Возвращает SNew(STextBlock) .Text(LOCTEXT("UnknownColumn", "Unknown Column"))
```

<a id="sym-1107622"></a>

## SSubobject_RowWidget::GetNameLabel

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 885 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText SSubobject_RowWidget::GetNameLabel() const
```

AST · строки 885–895

```
887 Объявляет — FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr();
888 Объявляет — FSubobjectData* Data = NodePtr ? NodePtr->GetDataSource() : nullptr;
889 Если (Data)
892   Возвращает FText::FromString(NodePtr->GetDisplayString())
894 Возвращает LOCTEXT("UnknownDataSource", "Unknown Name Label")
```

<a id="sym-1107623"></a>

## SSubobject_RowWidget::GetAssetPath

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 897 · function

```
FText SSubobject_RowWidget::GetAssetPath() const
```

AST · строки 897–903

```
899 Объявляет — FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr();
900 Объявляет — FSubobjectData* Data = NodePtr->GetDataSource();
902 Возвращает Data ? Data->GetAssetPath() : FText::GetEmpty()
```

<a id="sym-1107624"></a>

## SSubobject_RowWidget::GetAssetName

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 905 · function

```
FText SSubobject_RowWidget::GetAssetName() const
```

AST · строки 905–914

```
907 Объявляет — FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr();
908 Если (FSubobjectData* Data = NodePtr->GetDataSource())
910   Возвращает Data->GetAssetName()
913 Возвращает FText::GetEmpty()
```

<a id="sym-1107625"></a>

## SSubobject_RowWidget::GetAssetVisibility

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 916 · function

```
EVisibility SSubobject_RowWidget::GetAssetVisibility() const
```

AST · строки 916–927

```
918 Объявляет — FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr();
919 Объявляет — FSubobjectData* Data = NodePtr ? NodePtr->GetDataSource() : nullptr;
921 Если (Data && Data->IsAssetVisible())
923   Возвращает EVisibility::Visible
926 Возвращает EVisibility::Hidden
```

<a id="sym-1107626"></a>

## SSubobject_RowWidget::GetIconBrush

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 929 · function

```
const FSlateBrush * SSubobject_RowWidget::GetIconBrush() const
```

AST · строки 929–960

```
931 Объявляет — const FSlateBrush* ComponentIcon = FAppStyle::GetBrush("SCS.NativeComponent");
933 Если (FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr())
935   Если (const FSubobjectData* Data = NodePtr->GetDataSource())
937     Объявляет — TSharedPtr<SSubobjectEditor> SubobjectEditorPinned = SubobjectEditor.Pin();
938     Объявляет — const ISCSEditorUICustomization* UICustomization = SubobjectEditorPinned ? SubobjectEditorPinned->GetUICustomization() : nullptr;
939     Если (UICustomization)
941       Объявляет — const FSlateBrush* SubobjectIcon = UICustomization->GetIconBrush(*Data);
942       Если (SubobjectIcon)
944         Возвращает SubobjectIcon
948     Если (const AActor* Actor = Data->GetObject<AActor>())
950       Возвращает FClassIconFinder::FindIconForActor(Actor)
952     Иначе
952       Если (const UActorComponent* ComponentTemplate = Data->GetComponentTemplate())
954         Записывает в ComponentIcon значение FSlateIconFinder::FindIconBrushForClass(ComponentTemplate->GetClass(), TEXT("SCS.Component"))
959 Возвращает ComponentIcon
```

<a id="sym-1107627"></a>

## SSubobject_RowWidget::GetColorTintForIcon

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 962 · function

```
FSlateColor SSubobject_RowWidget::GetColorTintForIcon() const
```

AST · строки 962–965

```
964 Возвращает SubobjectEditor.Pin()->GetColorTintForIcon(GetSubobjectPtr())
```

<a id="sym-1107628"></a>

## SSubobject_RowWidget::GetSelectionMode

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 967 · function

```
ESelectionMode::Type SSubobject_RowWidget::GetSelectionMode() const
```

AST · строки 967–976

```
969 Объявляет — FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr();
970 Если (NodePtr && NodePtr->IsSeperator())
972   Возвращает ESelectionMode::None
975 Возвращает SMultiColumnTableRow<FSubobjectEditorTreeNodePtrType>::GetSelectionMode()
```

<a id="sym-1107629"></a>

## SSubobject_RowWidget::HandleOnDragEnter

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 978 · function

```
void SSubobject_RowWidget::HandleOnDragEnter(const FDragDropEvent & DragDropEvent)
```

AST · строки 978–1291

```
980 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
981 Если (!Operation.IsValid())
983   Завершает вызов без значения
985 Объявляет — TSharedPtr<FSubobjectRowDragDropOp> DragRowOp = DragDropEvent.GetOperationAs<FSubobjectRowDragDropOp>();
987 Если (DragRowOp.IsValid())
989   Вызывает check(SubobjectEditor.IsValid())
991   Объявляет — FText Message;
992   Объявляет — FSlateColor IconColor = FLinearColor::White;
994   Перебор — for (const FSubobjectEditorTreeNodePtrType& SelectedNodePtr : DragRowOp->SourceNodes)
996     Объявляет — const FSubobjectData* Data = SelectedNodePtr->GetDataSource();
997     Если (!Data->CanReparent())
1000       Если (DragRowOp->SourceNodes.Num() == 1)
1002         Если (SelectedNodePtr->IsChildSubtreeNode())
1004           Записывает в Message значение LOCTEXT("DropActionToolTip_Error_CannotReparent_ChildActorSubTreeNodes", "The selected component is part of a child actor template and cannot be reordered here.")
1006         Иначе
1006           Если (!Data->IsSceneComponent())
1008             Записывает в Message значение LOCTEXT("DropActionToolTip_Error_CannotReparent_NotSceneComponent", "The selected component is not a scene component and cannot be attached to other components.")
1010           Иначе
1010             Если (Data->IsInheritedComponent())
1012               Записывает в Message значение LOCTEXT("DropActionToolTip_Error_CannotReparent_Inherited", "The selected component is inherited and cannot be reordered here.")
1014             Иначе
1016               Записывает в Message значение LOCTEXT("DropActionToolTip_Error_CannotReparent", "The selected component cannot be moved.")
1019       Иначе
1021         Записывает в Message значение LOCTEXT("DropActionToolTip_Error_CannotReparentMultiple", "One or more of the selected components cannot be attached.")
1023       Выходит из ближайшего цикла или switch — break;
1027   Если (Message.IsEmpty())
1029     Объявляет — FSubobjectEditorTreeNodePtrType SceneRootNodePtr = SubobjectEditor.Pin()->GetSceneRootNode();
1031     Объявляет — FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr();
1032     Объявляет — const FSubobjectData* NodeData = NodePtr->GetDataSource();
1034     Если (!NodePtr->IsComponentNode())
1037       Записывает в Message значение LOCTEXT("DropActionToolTip_FriendlyError_DragToAComponent", "Drag to another component in order to attach to that component or become the root component.\nDrag to a Blueprint graph in order to drop a reference.")
1039     Иначе
1039       Если (NodePtr->IsChildSubtreeNode())
1042         Записывает в Message значение LOCTEXT("DropActionToolTip_Error_ChildActorSubTree", "Cannot attach to this component as it is part of a child actor template.")
1046     Цикл — for (auto SourceNodeIter = DragRowOp->SourceNodes.CreateConstIterator(); SourceNodeIter && (Message.IsEmpty() || DragRowOp->PendingDropAction != FSubobjectRowDragDropOp::DropAction_None); ++SourceNodeIter)
1048       Объявляет — FSubobjectEditorTreeNodePtrType DraggedNodePtr = *SourceNodeIter;
1049       Объявляет — const FSubobjectData* const DraggedNodeData = DraggedNodePtr->GetDataSource();
1050       Вызывает check(DraggedNodePtr.IsValid())
1053       Записывает в DragRowOp->PendingDropAction значение FSubobjectRowDragDropOp::DropAction_None
1056       Объявляет — const USceneComponent* HoveredTemplate = Cast<USceneComponent>(NodePtr->GetComponentTemplate());
1057       Объявляет — const USceneComponent* DraggedTemplate = Cast<USceneComponent>(DraggedNodeData->GetComponentTemplate());
1059       Если (DraggedNodePtr == NodePtr)
1062         Если (DragRowOp->SourceNodes.Num() > 1)
1064           Записывает в Message значение FText::Format(LOCTEXT("DropActionToolTip_Error_CannotAttachToSelfWithMultipleSelection", "Cannot attach the selected components here because it would result in {0} being attached to itself. Remove it from the selection and try again."), DraggedNodeData->GetDragDropDisplayText())
1066         Иначе
1068           Записывает в Message значение FText::Format(LOCTEXT("DropActionToolTip_Error_CannotAttachToSelf", "Cannot attach {0} to itself."), DraggedNodeData->GetDragDropDisplayText())
1071       Иначе
1071         Если (NodePtr->IsAttachedTo(DraggedNodePtr))
1074           Если (DragRowOp->SourceNodes.Num() > 1)
1076             Записывает в Message значение FText::Format(LOCTEXT("DropActionToolTip_Error_CannotAttachToChildWithMultipleSelection", "Cannot attach the selected components here because it would result in {0} being attached to one of its children. Remove it from the selection and try again."), DraggedNodeData->GetDragDropDisplayText())
1078           Иначе
1080             Записывает в Message значение FText::Format(LOCTEXT("DropActionToolTip_Error_CannotAttachToChild", "Cannot attach {0} to one of its children."), DraggedNodeData->GetDragDropDisplayText())
1083         Иначе
1083           Если (HoveredTemplate == nullptr || DraggedTemplate == nullptr)
1085             Если (HoveredTemplate == nullptr)
1088               Записывает в Message значение LOCTEXT("DropActionToolTip_Error_NotAttachable_NotSceneComponent", "Cannot attach to this component as it is not a scene component.")
1090             Иначе
1093               Записывает в Message значение LOCTEXT("DropActionToolTip_Error_NotAttachable", "Cannot attach to this component.")
1096           Иначе
1096             Если (NodePtr == SceneRootNodePtr)
1098               Объявляет — bool bCanMakeNewRoot = false;
1099               Объявляет — bool bCanAttachToRoot = !DraggedNodePtr->IsDirectlyAttachedTo(NodePtr) && HoveredTemplate->CanAttachAsChild(DraggedTemplate, NAME_None) && DraggedTemplate->Mobility >= HoveredTemplate->Mobility && (!HoveredTemplate->IsEditorOnly() || DraggedTemplate->IsEditorOnly());
1104               Если (!NodePtr->CanReparent() && (!NodeData->IsDefaultSceneRoot() || NodeData->IsInheritedComponent() || NodeData->IsInstancedInheritedComponent()))
1107                 Записывает в Message значение LOCTEXT("DropActionToolTip_Error_CannotReparentRootNode", "The root component in this Blueprint is inherited and cannot be replaced.")
1109               Иначе
1109                 Если (DraggedTemplate->IsEditorOnly() && !HoveredTemplate->IsEditorOnly())
1112                   Записывает в Message значение LOCTEXT("DropActionToolTip_Error_CannotReparentEditorOnly", "Cannot re-parent game components under editor-only ones.")
1114                 Иначе
1114                   Если (DraggedTemplate->Mobility > HoveredTemplate->Mobility)
1117                     Записывает в Message значение LOCTEXT("DropActionToolTip_Error_CannotReparentNonMovable", "Cannot replace a non-movable scene root with a movable component.")
1119                   Иначе
1119                     Если (DragRowOp->SourceNodes.Num() > 1)
1121                       Записывает в Message значение LOCTEXT("DropActionToolTip_Error_CannotAssignMultipleRootNodes", "Cannot replace the scene root with multiple components. Please select only a single component and try again.")
1123                     Иначе
1125                       Записывает в bCanMakeNewRoot значение true
1128               Если (bCanMakeNewRoot && bCanAttachToRoot)
1131                 Записывает в Message значение LOCTEXT("DropActionToolTip_AttachToOrMakeNewRoot", "Drop here to see available actions.")
1132                 Записывает в DragRowOp->PendingDropAction значение FSubobjectRowDragDropOp::DropAction_AttachToOrMakeNewRoot
1134               Иначе
1134                 Если (SubobjectEditor.Pin()->CanMakeNewRootOnDrag(DraggedNodeData->GetBlueprint()))
1136                   Если (bCanMakeNewRoot)
1138                     Если (NodeData->IsDefaultSceneRoot())
1142                       Записывает в Message значение FText::Format(LOCTEXT("DropActionToolTip_DropMakeNewRootNodeFromCopyAndDelete", "Drop here to copy {0} to a new variable and make it the new root. The default root will be deleted."), DraggedNodeData->GetDragDropDisplayText())
1144                     Иначе
1147                       Записывает в Message значение FText::Format(LOCTEXT("DropActionToolTip_DropMakeNewRootNodeFromCopy", "Drop here to copy {0} to a new variable and make it the new root."), DraggedNodeData->GetDragDropDisplayText())
1149                     Записывает в DragRowOp->PendingDropAction значение FSubobjectRowDragDropOp::DropAction_MakeNewRoot
1151                   Иначе
1151                     Если (bCanAttachToRoot)
1154                       Если (DragRowOp->SourceNodes.Num() > 1)
1156                         Записывает в Message значение FText::Format(LOCTEXT("DropActionToolTip_AttachComponentsToThisNodeFromCopyWithMultipleSelection", "Drop here to copy the selected components to new variables and attach them to {0}."), NodeData->GetDragDropDisplayText())
1158                       Иначе
1160                         Записывает в Message значение FText::Format(LOCTEXT("DropActionToolTip_AttachToThisNodeFromCopy", "Drop here to copy {0} to a new variable and attach it to {1}."), DraggedNodeData->GetDragDropDisplayText(), NodeData->GetDragDropDisplayText())
1163                       Записывает в DragRowOp->PendingDropAction значение FSubobjectRowDragDropOp::DropAction_AttachTo
1166                 Иначе
1166                   Если (bCanMakeNewRoot)
1168                     Если (NodeData->IsDefaultSceneRoot())
1172                       Записывает в Message значение FText::Format(LOCTEXT("DropActionToolTip_DropMakeNewRootNodeAndDelete", "Drop here to make {0} the new root. The default root will be deleted."), DraggedNodeData->GetDragDropDisplayText())
1174                     Иначе
1177                       Записывает в Message значение FText::Format(LOCTEXT("DropActionToolTip_DropMakeNewRootNode", "Drop here to make {0} the new root."), DraggedNodeData->GetDragDropDisplayText())
1179                     Записывает в DragRowOp->PendingDropAction значение FSubobjectRowDragDropOp::DropAction_MakeNewRoot
1181                   Иначе
1181                     Если (bCanAttachToRoot)
1184                       Если (DragRowOp->SourceNodes.Num() > 1)
1186                         Записывает в Message значение FText::Format(LOCTEXT("DropActionToolTip_AttachToThisNodeWithMultipleSelection", "Drop here to attach the selected components to {0}."), NodeData->GetDragDropDisplayText())
1188                       Иначе
1190                         Записывает в Message значение FText::Format(LOCTEXT("DropActionToolTip_AttachToThisNode", "Drop here to attach {0} to {1}."), DraggedNodeData->GetDragDropDisplayText(), NodeData->GetDragDropDisplayText())
1193                       Записывает в DragRowOp->PendingDropAction значение FSubobjectRowDragDropOp::DropAction_AttachTo
1196             Иначе
1196               Если (DraggedNodePtr->IsDirectlyAttachedTo(NodePtr))
1199                 Если (DragRowOp->SourceNodes.Num() > 1)
1201                   Записывает в Message значение FText::Format(LOCTEXT("DropActionToolTip_DetachFromThisNodeWithMultipleSelection", "Drop here to detach the selected components from {0}."), NodeData->GetDragDropDisplayText())
1203                 Иначе
1205                   Записывает в Message значение FText::Format(LOCTEXT("DropActionToolTip_DetachFromThisNode", "Drop here to detach {0} from {1}."), DraggedNodeData->GetDragDropDisplayText(), NodeData->GetDragDropDisplayText())
1208                 Записывает в DragRowOp->PendingDropAction значение FSubobjectRowDragDropOp::DropAction_DetachFrom
1210               Иначе
1210                 Если (!DraggedTemplate->IsEditorOnly() && HoveredTemplate->IsEditorOnly())
1213                   Записывает в Message значение LOCTEXT("DropActionToolTip_Error_CannotAttachToEditorOnly", "Cannot attach game components to editor-only ones.")
1215                 Иначе
1215                   Если ((DraggedTemplate->Mobility == EComponentMobility::Static) && ((HoveredTemplate->Mobility == EComponentMobility::Movable) || (HoveredTemplate->Mobility == EComponentMobility::Stationary)))
1218                     Записывает в Message значение LOCTEXT("DropActionToolTip_Error_CannotAttachStatic", "Cannot attach Static components to movable ones.")
1220                   Иначе
1220                     Если ((DraggedTemplate->Mobility == EComponentMobility::Stationary) && (HoveredTemplate->Mobility == EComponentMobility::Movable))
1223                       Записывает в Message значение LOCTEXT("DropActionToolTip_Error_CannotAttachStationary", "Cannot attach Stationary components to movable ones.")
1225                     Иначе
1225                       Если ((NodeData->IsInstancedComponent() && HoveredTemplate->CreationMethod == EComponentCreationMethod::Native && !HoveredTemplate->HasAnyFlags(RF_DefaultSubObject)))
1228                         Записывает в Message значение LOCTEXT("DropActionToolTip_Error_CannotAttachCPPAdded", "Cannot attach to components added in post-construction C++ code.")
1230                       Иначе
1230                         Если (NodeData->IsInstancedComponent() && HoveredTemplate->CreationMethod == EComponentCreationMethod::UserConstructionScript)
1233                           Записывает в Message значение LOCTEXT("DropActionToolTip_Error_CannotAttachUCSAdded", "Cannot attach to components added in the Construction Script.")
1235                         Иначе
1235                           Если (HoveredTemplate->CanAttachAsChild(DraggedTemplate, NAME_None))
1238                             Если (DraggedNodeData->GetBlueprint() != NodeData->GetBlueprint())
1240                               Если (DragRowOp->SourceNodes.Num() > 1)
1242                                 Записывает в Message значение FText::Format(LOCTEXT("DropActionToolTip_AttachToThisNodeFromCopyWithMultipleSelection", "Drop here to copy the selected nodes to new variables and attach them to {0}."), NodeData->GetDragDropDisplayText())
1244                               Иначе
1246                                 Записывает в Message значение FText::Format(LOCTEXT("DropActionToolTip_AttachToThisNodeFromCopy", "Drop here to copy {0} to a new variable and attach it to {1}."), DraggedNodeData->GetDragDropDisplayText(), NodeData->GetDragDropDisplayText())
1249                             Иначе
1249                               Если (DragRowOp->SourceNodes.Num() > 1)
1251                                 Записывает в Message значение FText::Format(LOCTEXT("DropActionToolTip_AttachToThisNodeWithMultipleSelection", "Drop here to attach the selected components to {0}."), NodeData->GetDragDropDisplayText())
1253                               Иначе
1255                                 Записывает в Message значение FText::Format(LOCTEXT("DropActionToolTip_AttachToThisNode", "Drop here to attach {0} to {1}."), DraggedNodeData->GetDragDropDisplayText(), NodeData->GetDragDropDisplayText())
1258                             Записывает в DragRowOp->PendingDropAction значение FSubobjectRowDragDropOp::DropAction_AttachTo
1260                           Иначе
1263                             Записывает в Message значение FText::Format(LOCTEXT("DropActionToolTip_Error_TooManyAttachments", "Unable to attach {0} to {1}."), DraggedNodeData->GetDragDropDisplayText(), NodeData->GetDragDropDisplayText())
1268   Объявляет — const FSlateBrush* StatusSymbol = DragRowOp->PendingDropAction != FSubobjectRowDragDropOp::DropAction_None ? FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")) : FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
1272   Если (Message.IsEmpty())
1274     Вызывает DragRowOp->SetFeedbackMessage(nullptr)
1276   Иначе
1278     Вызывает DragRowOp->SetSimpleFeedbackMessage(StatusSymbol, FLinearColor::White, Message)
1281 Иначе
1281   Если (Operation->IsOfType<FExternalDragOperation>() || Operation->IsOfType<FAssetDragDropOp>())
1284     Объявляет — TSharedPtr<SSubobjectEditor> PinnedEditor = SubobjectEditor.Pin();
1285     Если ( PinnedEditor.IsValid() && PinnedEditor->GetDragDropTree().IsValid() )
1288       Вызывает PinnedEditor->GetDragDropTree()->OnDragEnter( FGeometry(), DragDropEvent )
```

<a id="sym-1107630"></a>

## SSubobject_RowWidget::HandleOnDragLeave

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1293 · function

```
void SSubobject_RowWidget::HandleOnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 1293–1316

```
1295 Объявляет — TSharedPtr<FSubobjectRowDragDropOp> DragRowOp = DragDropEvent.GetOperationAs<FSubobjectRowDragDropOp>();
1296 Если (DragRowOp.IsValid())
1298   Объявляет — bool bCanReparentAllNodes = true;
1299   Цикл — for(auto SourceNodeIter = DragRowOp->SourceNodes.CreateConstIterator(); SourceNodeIter && bCanReparentAllNodes; ++SourceNodeIter)
1301     Объявляет — FSubobjectEditorTreeNodePtrType DraggedNodePtr = *SourceNodeIter;
1302     Вызывает check(DraggedNodePtr.IsValid())
1303     Объявляет — const FSubobjectData* Data = DraggedNodePtr->GetDataSource();
1305     Записывает в bCanReparentAllNodes значение Data->CanReparent()
1309   Если (bCanReparentAllNodes)
1311     Объявляет — TSharedPtr<SWidget> NoWidget;
1312     Вызывает DragRowOp->SetFeedbackMessage(NoWidget)
1313     Записывает в DragRowOp->PendingDropAction значение FSubobjectRowDragDropOp::DropAction_None
```

<a id="sym-1107631"></a>

## SSubobject_RowWidget::HandleOnDragDetected

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1318 · function

```
FReply SSubobject_RowWidget::HandleOnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1318–1351

```
1320 Объявляет — TSharedPtr<SSubobjectEditor> SubobjectEditorPtr = SubobjectEditor.Pin();
1321 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && SubobjectEditorPtr.IsValid() && SubobjectEditorPtr->IsEditingAllowed())
1325   Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodePtrs = SubobjectEditorPtr->GetSelectedNodes();
1326   Если (SelectedNodePtrs.Num() == 0)
1328     Вызывает SelectedNodePtrs.Add(GetSubobjectPtr())
1331   Объявляет — FSubobjectEditorTreeNodePtrType FirstNode = SelectedNodePtrs[0];
1332   Объявляет — const FSubobjectData* Data = FirstNode->GetDataSource();
1334   Если (Data && FirstNode->IsComponentNode())
1337     Объявляет — UBlueprint* Blueprint = SubobjectEditorPtr->GetBlueprint();
1338     Объявляет — const FName VariableName = Data->GetVariableName();
1339     Объявляет — UStruct* VariableScope = (Blueprint != nullptr) ? *Blueprint->SkeletonGeneratedClass : nullptr;
1341     Объявляет — TSharedRef<FSubobjectRowDragDropOp> Operation = FSubobjectRowDragDropOp::New(VariableName, VariableScope, FNodeCreationAnalytic());
1342     Вызывает Operation->SetCtrlDrag(true)
1343     Записывает в Operation->PendingDropAction значение FSubobjectRowDragDropOp::DropAction_None
1344     Записывает в Operation->SourceNodes значение SelectedNodePtrs
1346     Возвращает FReply::Handled().BeginDragDrop(Operation)
1350 Возвращает FReply::Unhandled()
```

<a id="sym-1107632"></a>

## SSubobject_RowWidget::HandleOnCanAcceptDrop

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1353 · function

```
TOptional<EItemDropZone> SSubobject_RowWidget::HandleOnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,FSubobjectEditorTreeNodePtrType TargetItem)
```

AST · строки 1353–1377

```
1355 Объявляет — TOptional<EItemDropZone> ReturnDropZone;
1357 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
1358 Если (Operation.IsValid())
1360   Если (Operation->IsOfType<FSubobjectRowDragDropOp>() && ( Cast<USceneComponent>(GetSubobjectPtr()->GetComponentTemplate()) != nullptr ))
1362     Объявляет — TSharedPtr<FSubobjectRowDragDropOp> DragRowOp = StaticCastSharedPtr<FSubobjectRowDragDropOp>(Operation);
1363     Вызывает check(DragRowOp.IsValid())
1365     Если (DragRowOp->PendingDropAction != FSubobjectRowDragDropOp::DropAction_None)
1367       Записывает в ReturnDropZone значение EItemDropZone::OntoItem
1370   Иначе
1370     Если (Operation->IsOfType<FExternalDragOperation>() || Operation->IsOfType<FAssetDragDropOp>())
1372       Записывает в ReturnDropZone значение EItemDropZone::OntoItem
1376 Возвращает ReturnDropZone
```

<a id="sym-1107633"></a>

## SSubobject_RowWidget::HandleOnAcceptDrop

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1379 · function

```
FReply SSubobject_RowWidget::HandleOnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,FSubobjectEditorTreeNodePtrType TargetItem)
```

AST · строки 1379–1444

```
1381 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
1382 Если (!Operation.IsValid())
1384   Возвращает FReply::Handled()
1387 Объявляет — TSharedPtr<SSubobjectEditor> SubobjectEditorPtr = SubobjectEditor.Pin();
1388 Если (!SubobjectEditorPtr.IsValid())
1390   Возвращает FReply::Handled()
1393 Если (Operation->IsOfType<FSubobjectRowDragDropOp>() && (Cast<USceneComponent>(GetSubobjectPtr()->GetComponentTemplate()) != nullptr))
1395   Объявляет — TSharedPtr<FSubobjectRowDragDropOp> DragRowOp = StaticCastSharedPtr<FSubobjectRowDragDropOp>(Operation);
1396   Вызывает check(DragRowOp.IsValid())
1398   Выбор ветви — switch(DragRowOp->PendingDropAction)
1400     Ветка FSubobjectRowDragDropOp::DropAction_AttachTo
1401       Вызывает SubobjectEditorPtr->OnAttachToDropAction(GetSubobjectPtr(), DragRowOp->SourceNodes)
1402       Выходит из ближайшего цикла или switch — break;
1404     Ветка FSubobjectRowDragDropOp::DropAction_DetachFrom
1405       Вызывает SubobjectEditorPtr->OnDetachFromDropAction(DragRowOp->SourceNodes)
1406       Выходит из ближайшего цикла или switch — break;
1408     Ветка FSubobjectRowDragDropOp::DropAction_MakeNewRoot
1409       Вызывает check(DragRowOp->SourceNodes.Num() == 1)
1410       Вызывает SubobjectEditorPtr->OnMakeNewRootDropAction(DragRowOp->SourceNodes[0])
1411       Выходит из ближайшего цикла или switch — break;
1413     Ветка FSubobjectRowDragDropOp::DropAction_AttachToOrMakeNewRoot
1415       Вызывает check(DragRowOp->SourceNodes.Num() == 1)
1416       Объявляет — FWidgetPath WidgetPath = DragDropEvent.GetEventPath() != nullptr ? *DragDropEvent.GetEventPath() : FWidgetPath();
1417       Вызывает FSlateApplication::Get().PushMenu( SharedThis(this), WidgetPath, SubobjectEditorPtr->BuildSceneRootDropActionMenu(GetSubobjectPtr(), DragRowOp->SourceNodes[0]).ToSharedRef(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
1425       Выходит из ближайшего цикла или switch — break;
1427     Ветка FSubobjectRowDragDropOp::DropAction_None
1428     Ветка default
1429       Выходит из ближайшего цикла или switch — break;
1432 Иначе
1432   Если (Operation->IsOfType<FExternalDragOperation>() || Operation->IsOfType<FAssetDragDropOp>())
1435     Объявляет — TSharedPtr<SSubobjectEditor> PinnedEditor = SubobjectEditor.Pin();
1436     Объявляет — TSharedPtr<SSubobjectEditorDragDropTree> TreeWidget = PinnedEditor.IsValid() ? PinnedEditor->GetDragDropTree() : nullptr;
1437     Если (TreeWidget.IsValid())
1439       Возвращает PinnedEditor->TryHandleAssetDragDropOperation(DragDropEvent, TargetItem)
1443 Возвращает FReply::Handled()
```

<a id="sym-1107634"></a>

## SSubobject_RowWidget::AddToToolTipInfoBox

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1447 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SSubobject_RowWidget::AddToToolTipInfoBox(const TSharedRef<SVerticalBox> & InfoBox,const FText & Key,TSharedRef<SWidget> ValueIcon,const TAttribute<FText> & Value,bool bImportant)
```

AST · строки 1447–1480

```
1449 Операция — InfoBox->AddSlot() .AutoHeight() .Padding(0, 1) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), bImportant ? "SCSEditor.ComponentTooltip.ImportantLabel" : "SCSEditor.ComponentTooltip.Label") .Text(FText::Format(LOCTEXT("AssetViewTooltipFormat", "{0}:"), Key)) ] + SHorizontalBox::Slot() .AutoWidth() [ ValueIcon ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), bImportant ? "SCSEditor.ComponentTooltip.ImportantValue" : "SCSEditor.ComponentTooltip.Value") .Text(Value) ] ]
```

<a id="sym-1107635"></a>

## SSubobject_RowWidget::CreateToolTipWidget

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1483 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SToolTip> SSubobject_RowWidget::CreateToolTipWidget() const
```

AST · строки 1483–1498

```
1485 Объявляет — FSubobjectEditorTreeNodePtrType TreeNode = GetSubobjectPtr();
1486 Вызывает check(TreeNode)
1487 Объявляет — const FSubobjectData* TreeNodeData = TreeNode->GetDataSource();
1488 Вызывает check(TreeNodeData)
1490 Если (TreeNode->IsComponentNode())
1492   Возвращает CreateComponentTooltipWidget(TreeNode)
1494 Иначе
1496   Возвращает CreateActorTooltipWidget(TreeNode)
```

<a id="sym-1107636"></a>

## SSubobject_RowWidget::CreateComponentTooltipWidget

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1500 · function

```
TSharedRef<SToolTip> SSubobject_RowWidget::CreateComponentTooltipWidget(const FSubobjectEditorTreeNodePtrType & InNode) const
```

AST · строки 1500–1600

```
1503 Объявляет — TSharedRef<SVerticalBox> InfoBox = SNew(SVerticalBox);
1505 Если (FSubobjectEditorTreeNodePtrType TreeNode = GetSubobjectPtr())
1507   Объявляет — const FSubobjectData* TreeNodeData = TreeNode->GetDataSource();
1508   Вызывает check(TreeNodeData)
1509   Если (TreeNode->IsComponentNode())
1511     Если (const UActorComponent* Template = TreeNode->GetComponentTemplate())
1513       Объявляет — UClass* TemplateClass = Template->GetClass();
1514       Объявляет — FText ClassTooltip = TemplateClass->GetToolTipText(/*bShortTooltip=*/ true);
1516       Операция — InfoBox->AddSlot() .AutoHeight() .HAlign(HAlign_Center) .Padding(FMargin(0, 2, 0, 4)) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SCSEditor.ComponentTooltip.ClassDescription") .Text(ClassTooltip) .WrapTextAt(400.0f) ]
1529     Вызывает AddToToolTipInfoBox(InfoBox, LOCTEXT("TooltipAddType", "Source"), SNullWidget::NullWidget, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SSubobject_RowWidget::GetComponentAddSourceToolTipText)), false)
1530     Если (TreeNodeData->IsInheritedComponent())
1532       Вызывает AddToToolTipInfoBox(InfoBox, LOCTEXT("TooltipIntroducedIn", "Introduced in"), SNullWidget::NullWidget, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SSubobject_RowWidget::GetIntroducedInToolTipText)), false)
1536     Если (TreeNodeData->IsNativeComponent())
1538       Вызывает AddToToolTipInfoBox(InfoBox, LOCTEXT("TooltipNativeComponentName", "Native Component Name"), SNullWidget::NullWidget, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SSubobject_RowWidget::GetNativeComponentNameToolTipText)), false)
1542     Объявляет — TSharedRef<SImage> MobilityIcon = SNew(SImage).Image(this, &SSubobject_RowWidget::GetMobilityIconImage);
1543     Вызывает AddToToolTipInfoBox(InfoBox, LOCTEXT("TooltipMobility", "Mobility"), MobilityIcon, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SSubobject_RowWidget::GetMobilityToolTipText)), false)
1546     Если (GetAssetVisibility() == EVisibility::Visible)
1548       Операция — InfoBox->AddSlot()[SNew(SSpacer).Size(FVector2D(1.0f, 8.0f))]
1549       Вызывает AddToToolTipInfoBox(InfoBox, LOCTEXT("TooltipAsset", "Asset"), SNullWidget::NullWidget, TAttribute<FText>(this, &SSubobject_RowWidget::GetAssetName), false)
1554     Вызывает AddToToolTipInfoBox(InfoBox, LOCTEXT("TooltipEditorOnly", "Editor Only"), SNullWidget::NullWidget, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SSubobject_RowWidget::GetComponentEditorOnlyTooltipText)), false)
1558 Объявляет — TSharedRef<SBorder> TooltipContent = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(0) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 4) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SCSEditor.ComponentTooltip.Title") .Text(this, &SSubobject_RowWidget::GetToolTipText) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(2) [ InfoBox ] ] ];
1597 Возвращает IDocumentation::Get()->CreateToolTip(TAttribute<FText>(this, &SSubobject_RowWidget::GetToolTipText), TooltipContent, InfoBox, GetDocumentationLink(), GetDocumentationExcerptName())
```

<a id="sym-1107637"></a>

## SSubobject_RowWidget::CreateActorTooltipWidget

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1602 · function

```
TSharedRef<SToolTip> SSubobject_RowWidget::CreateActorTooltipWidget(const FSubobjectEditorTreeNodePtrType & InNode) const
```

AST · строки 1602–1658

```
1605 Объявляет — TSharedRef<SVerticalBox> InfoBox = SNew(SVerticalBox);
1608 Вызывает AddToToolTipInfoBox(InfoBox, LOCTEXT("TooltipClass", "Class"), SNullWidget::NullWidget, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SSubobject_RowWidget::GetActorClassNameText)), false)
1611 Вызывает AddToToolTipInfoBox(InfoBox, LOCTEXT("TooltipSuperClass", "Parent Class"), SNullWidget::NullWidget, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SSubobject_RowWidget::GetActorSuperClassNameText)), false)
1614 Вызывает AddToToolTipInfoBox(InfoBox, LOCTEXT("TooltipMobility", "Mobility"), SNullWidget::NullWidget, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &SSubobject_RowWidget::GetActorMobilityText)), false)
1616 Объявляет — TSharedRef<SBorder> TooltipContent = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(0) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 4) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "SCSEditor.ComponentTooltip.Title") .Text(this, &SSubobject_RowWidget::GetActorDisplayText) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(4) [ InfoBox ] ] ];
1657 Возвращает IDocumentation::Get()->CreateToolTip(TAttribute<FText>(this, &SSubobject_RowWidget::GetActorDisplayText), TooltipContent, InfoBox, TEXT(""), TEXT(""))
```

<a id="sym-1107638"></a>

## SSubobject_RowWidget::GetToolTipText

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1660 · function

```
FText SSubobject_RowWidget::GetToolTipText() const
```

AST · строки 1660–1694

```
1662 Объявляет — const FSubobjectData* Data = GetSubobjectPtr()->GetDataSource();
1664 Если (!Data)
1666   Возвращает FText::GetEmpty()
1669 Если (Data->IsDefaultSceneRoot())
1671   Если (Data->IsInheritedComponent())
1673     Возвращает LOCTEXT("InheritedDefaultSceneRootToolTip", "This is the default scene root component. It cannot be renamed or deleted.\nIt has been inherited from the parent class, so its properties cannot be edited here.\nNew scene components will automatically be attached to it.")
1676   Иначе
1678     Если (Data->CanDelete())
1680       Возвращает LOCTEXT("DefaultSceneRootDeletableToolTip", "This is the default scene root component.\nIt can be replaced by drag/dropping another scene component over it.")
1683     Иначе
1685       Возвращает LOCTEXT("DefaultSceneRootToolTip", "This is the default scene root component. It cannot be renamed or deleted.\nIt can be replaced by drag/dropping another scene component over it.")
1690 Иначе
1692   Возвращает Data->GetToolTipText()
```

<a id="sym-1107639"></a>

## SSubobject_RowWidget::GetActorClassNameText

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1696 · function

```
FText SSubobject_RowWidget::GetActorClassNameText() const
```

AST · строки 1696–1709

```
1698 Объявляет — FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr();
1699 Объявляет — const FSubobjectData* Data = NodePtr ? NodePtr->GetDataSource() : nullptr;
1700 Если (Data)
1702   Если (const AActor* DefaultActor = Data->GetObject<AActor>())
1704     Возвращает FText::FromString(DefaultActor->GetClass()->GetName())
1708 Возвращает FText::GetEmpty()
```

<a id="sym-1107640"></a>

## SSubobject_RowWidget::GetActorSuperClassNameText

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1711 · function

```
FText SSubobject_RowWidget::GetActorSuperClassNameText() const
```

AST · строки 1711–1724

```
1713 Объявляет — FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr();
1714 Объявляет — const FSubobjectData* Data = NodePtr ? NodePtr->GetDataSource() : nullptr;
1715 Если (Data)
1717   Если (const AActor* DefaultActor = Data->GetObject<AActor>())
1719     Возвращает FText::FromString(DefaultActor->GetClass()->GetSuperClass()->GetName())
1723 Возвращает FText::GetEmpty()
```

<a id="sym-1107641"></a>

## SSubobject_RowWidget::GetActorMobilityText

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1726 · function

```
FText SSubobject_RowWidget::GetActorMobilityText() const
```

AST · строки 1726–1759

```
1728 Объявляет — FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr();
1729 Объявляет — const FSubobjectData* Data = NodePtr ? NodePtr->GetDataSource() : nullptr;
1730 Если (Data)
1732   Если (const AActor* DefaultActor = Data->GetObject<AActor>())
1734     Объявляет — USceneComponent* RootComponent = DefaultActor->GetRootComponent();
1736     Если (RootComponent != nullptr)
1738       Если (RootComponent->Mobility == EComponentMobility::Static)
1740         Возвращает LOCTEXT("ComponentMobility_Static", "Static")
1742       Иначе
1742         Если (RootComponent->Mobility == EComponentMobility::Stationary)
1744           Возвращает LOCTEXT("ComponentMobility_Stationary", "Stationary")
1746         Иначе
1746           Если (RootComponent->Mobility == EComponentMobility::Movable)
1748             Возвращает LOCTEXT("ComponentMobility_Movable", "Movable")
1751     Иначе
1753       Возвращает LOCTEXT("ComponentMobility_NoRoot", "No root component, unknown mobility")
1758 Возвращает FText::GetEmpty()
```

<a id="sym-1107642"></a>

## SSubobject_RowWidget::GetInheritedLinkWidget

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1761 · function

```
TSharedRef<SWidget> SSubobject_RowWidget::GetInheritedLinkWidget()
```

AST · строки 1761–1811

```
1763 Объявляет — FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr();
1764 Объявляет — const FSubobjectData* Data = NodePtr ? NodePtr->GetDataSource() : nullptr;
1765 Если (!Data)
1767   Возвращает SNullWidget::NullWidget
1770 Если (TSharedPtr<SSubobjectEditor> PinnedSubobjectEditor = SubobjectEditor.Pin())
1772   Если (const ISCSEditorUICustomization* UICustomization = PinnedSubobjectEditor->GetUICustomization())
1774     Объявляет — TSharedRef<SSubobjectEditor> SubobjectEditorRef = PinnedSubobjectEditor.ToSharedRef();
1775     Если (TSharedPtr<SWidget> ControlsWidget = UICustomization->GetControlsWidget(SubobjectEditorRef, *Data))
1777       Возвращает ControlsWidget.ToSharedRef()
1783 Если (Data->IsNativeComponent())
1785   Объявляет — static const FText NativeCppLabel = LOCTEXT("NativeCppInheritedLabel", "Edit in C++");
1787   Возвращает SNew(SHyperlink) .Style(FAppStyle::Get(), "Common.GotoNativeCodeHyperlink") .OnNavigate(this, &SSubobject_RowWidget::OnEditNativeCppClicked) .Text(NativeCppLabel) .ToolTipText(FText::Format(LOCTEXT("GoToCode_ToolTip", "Click to open this source file in {0}"), FSourceCodeNavigation::GetSelectedSourceCodeIDE())) .Visibility(this, &SSubobject_RowWidget::GetEditNativeCppVisibility)
1795 Иначе
1795   Если (Data->IsInstancedInheritedComponent() || Data->IsBlueprintInheritedComponent())
1797     Если (const UBlueprint* BP = Data->GetBlueprint())
1799       Объявляет — static const FText InheritedBPLabel = LOCTEXT("InheritedBpLabel", "Edit in Blueprint");
1800       Возвращает SNew(SHyperlink) .Style(FAppStyle::Get(), "Common.GotoBlueprintHyperlink") .OnNavigate(this, &SSubobject_RowWidget::OnEditBlueprintClicked) .Text(InheritedBPLabel) .ToolTipText(LOCTEXT("EditBlueprint_ToolTip", "Click to edit the blueprint")) .Visibility(this, &SSubobject_RowWidget::GetEditBlueprintVisibility)
1810 Возвращает SNullWidget::NullWidget
```

<a id="sym-1107643"></a>

## SSubobject_RowWidget::GetObjectContextText

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1813 · function

```
FText SSubobject_RowWidget::GetObjectContextText() const
```

AST · строки 1813–1824

```
1815 Объявляет — FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr();
1816 Объявляет — const FSubobjectData* Data = NodePtr ? NodePtr->GetDataSource() : nullptr;
1819 Если (Data && Data->IsActor())
1821   Возвращает Data->GetDisplayNameContextModifiers(GetDefault<UEditorStyleSettings>()->bShowNativeComponentNames)
1823 Возвращает FText::GetEmpty()
```

<a id="sym-1107644"></a>

## SSubobject_RowWidget::OnEditBlueprintClicked

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1826 · function

```
void SSubobject_RowWidget::OnEditBlueprintClicked()
```

AST · строки 1826–1847

```
1828 Объявляет — FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr();
1829 Объявляет — const FSubobjectData* Data = NodePtr ? NodePtr->GetDataSource() : nullptr;
1830 Если (!Data)
1832   Завершает вызов без значения
1836 Если (UBlueprint* Blueprint = Data->GetBlueprint())
1838   Если (Blueprint->UbergraphPages.Num() > 0)
1840     Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(Blueprint->GetLastEditedUberGraph())
1842   Иначе
1844     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Blueprint)
```

<a id="sym-1107645"></a>

## SSubobject_RowWidget::GetEditBlueprintVisibility

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1849 · function

```
EVisibility SSubobject_RowWidget::GetEditBlueprintVisibility() const
```

AST · строки 1849–1865

```
1851 Объявляет — FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr();
1852 Объявляет — const FSubobjectData* Data = NodePtr ? NodePtr->GetDataSource() : nullptr;
1854 Если (!Data)
1856   Возвращает EVisibility::Collapsed
1859 Если (const UBlueprint* BP = Data->GetBlueprint())
1861   Возвращает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->IsAssetEditable(BP) ? EVisibility::Visible : EVisibility::Collapsed
1864 Возвращает EVisibility::Collapsed
```

<a id="sym-1107646"></a>

## SSubobject_RowWidget::GetEditNativeCppVisibility

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1867 · function

```
EVisibility SSubobject_RowWidget::GetEditNativeCppVisibility() const
```

AST · строки 1867–1870

```
1869 Возвращает ensure(GUnrealEd) && GUnrealEd->GetUnrealEdOptions()->IsCPPAllowed() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1107647"></a>

## SSubobject_RowWidget::OnEditNativeCppClicked

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1872 · function

```
void SSubobject_RowWidget::OnEditNativeCppClicked()
```

AST · строки 1872–1897

```
1874 Объявляет — FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr();
1875 Объявляет — const FSubobjectData* Data = NodePtr ? NodePtr->GetDataSource() : nullptr;
1876 Если (!Data)
1878   Завершает вызов без значения
1881 Объявляет — const FName VariableName = Data->GetVariableName();
1882 Объявляет — const UClass* ParentClass = nullptr;
1884 Если (UBlueprint* Blueprint = Data->GetBlueprint())
1886   Записывает в ParentClass значение Blueprint ? *Blueprint->SkeletonGeneratedClass : nullptr
1889 Иначе
1889   Если (const FSubobjectData* ParentData = Data->GetRootSubobject().GetData())
1891     Объявляет — const UObject* ParentObj = ParentData->GetObject();
1892     Записывает в ParentClass значение ParentObj ? ParentObj->GetClass() : nullptr
1895 Объявляет — const FProperty* VariableProperty = ParentClass ? FindFProperty<FProperty>(ParentClass, VariableName) : nullptr;
1896 Вызывает FSourceCodeNavigation::NavigateToProperty(VariableProperty)
```

<a id="sym-1107648"></a>

## SSubobject_RowWidget::GetDocumentationLink

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1899 · function

```
FString SSubobject_RowWidget::GetDocumentationLink() const
```

AST · строки 1899–1910

```
1901 Объявляет — FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr();
1902 Объявляет — const FSubobjectData* Data = NodePtr ? NodePtr->GetDataSource() : nullptr;
1904 Если (Data && (NodePtr == SubobjectEditor.Pin()->GetSceneRootNode() || Data->IsInheritedComponent()))
1906   Возвращает TEXT("Shared/Editors/BlueprintEditor/ComponentsMode")
1909 Возвращает TEXT("")
```

<a id="sym-1107649"></a>

## SSubobject_RowWidget::GetDocumentationExcerptName

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1912 · function

```
FString SSubobject_RowWidget::GetDocumentationExcerptName() const
```

AST · строки 1912–1934

```
1914 Объявляет — FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr();
1915 Объявляет — const FSubobjectData* Data = NodePtr ? NodePtr->GetDataSource() : nullptr;
1917 Если (NodePtr && Data)
1919   Если (NodePtr == SubobjectEditor.Pin()->GetSceneRootNode())
1921     Возвращает TEXT("RootComponent")
1923   Иначе
1923     Если (Data->IsNativeComponent())
1925       Возвращает TEXT("NativeComponents")
1927     Иначе
1927       Если (Data->IsInheritedComponent())
1929         Возвращает TEXT("InheritedComponents")
1933 Возвращает TEXT("")
```

<a id="sym-1107650"></a>

## SSubobject_RowWidget::GetMobilityToolTipText

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1936 · function

```
FText SSubobject_RowWidget::GetMobilityToolTipText() const
```

AST · строки 1936–1947

```
1938 Объявляет — const FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr();
1939 Объявляет — const FSubobjectData* Data = NodePtr ? NodePtr->GetDataSource() : nullptr;
1941 Если (Data)
1943   Возвращает Data->GetMobilityToolTipText()
1946 Возвращает LOCTEXT("ErrorNoMobilityTooltip", "Invalid component")
```

<a id="sym-1107651"></a>

## SSubobject_RowWidget::GetMobilityIconImage

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1949 · function

```
FSlateBrush const * SSubobject_RowWidget::GetMobilityIconImage() const
```

AST · строки 1949–1972

```
1951 Если (FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr())
1953   Если (FSubobjectData* Data = NodePtr->GetDataSource())
1955     Если (const USceneComponent* SceneComponentTemplate = Cast<USceneComponent>(Data->GetComponentTemplate()))
1957       Если (SceneComponentTemplate->Mobility == EComponentMobility::Movable)
1959         Возвращает FAppStyle::GetBrush(TEXT("ClassIcon.MovableMobilityIcon"))
1961       Иначе
1961         Если (SceneComponentTemplate->Mobility == EComponentMobility::Stationary)
1963           Возвращает FAppStyle::GetBrush(TEXT("ClassIcon.StationaryMobilityIcon"))
1971 Возвращает nullptr
```

<a id="sym-1107652"></a>

## SSubobject_RowWidget::GetIntroducedInToolTipText

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1974 · function

```
FText SSubobject_RowWidget::GetIntroducedInToolTipText() const
```

AST · строки 1974–1983

```
1976 Объявляет — FText IntroducedInTooltip = LOCTEXT("IntroducedInThisBPTooltip", "this class");
1977 Если (const FSubobjectData* TreeNode = SubobjectPtr->GetDataSource())
1979   Возвращает TreeNode->GetIntroducedInToolTipText()
1982 Возвращает IntroducedInTooltip
```

<a id="sym-1107653"></a>

## SSubobject_RowWidget::GetComponentAddSourceToolTipText

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 1985 · function

```
FText SSubobject_RowWidget::GetComponentAddSourceToolTipText() const
```

AST · строки 1985–2016

```
1987 Объявляет — FText NodeType;
1989 Если (const FSubobjectData* TreeNode = SubobjectPtr->GetDataSource())
1991   Если (TreeNode->IsInheritedComponent())
1993     Если (TreeNode->IsNativeComponent())
1995       Записывает в NodeType значение LOCTEXT("InheritedNativeComponent", "Inherited (C++)")
1997     Иначе
1999       Записывает в NodeType значение LOCTEXT("InheritedBlueprintComponent", "Inherited (Blueprint)")
2002   Иначе
2004     Если (TreeNode->IsInstancedComponent())
2006       Записывает в NodeType значение LOCTEXT("ThisInstanceAddedComponent", "This actor instance")
2008     Иначе
2010       Записывает в NodeType значение LOCTEXT("ThisBlueprintAddedComponent", "This Blueprint")
2015 Возвращает NodeType
```

<a id="sym-1107654"></a>

## SSubobject_RowWidget::GetComponentEditorOnlyTooltipText

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2018 · function

```
FText SSubobject_RowWidget::GetComponentEditorOnlyTooltipText() const
```

AST · строки 2018–2022

```
2020 Объявляет — const FSubobjectData* TreeNode = SubobjectPtr->GetDataSource();
2021 Возвращает TreeNode ? TreeNode->GetComponentEditorOnlyTooltipText() : LOCTEXT("ComponentEditorOnlyFalse", "False")
```

<a id="sym-1107655"></a>

## SSubobject_RowWidget::GetNativeComponentNameToolTipText

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2024 · function

```
FText SSubobject_RowWidget::GetNativeComponentNameToolTipText() const
```

AST · строки 2024–2037

```
2026 Объявляет — const FSubobjectData* TreeNode = SubobjectPtr->GetDataSource();
2027 Объявляет — const UActorComponent* Template = TreeNode ? TreeNode->GetComponentTemplate() : nullptr;
2029 Если (Template)
2031   Возвращает FText::FromName(Template->GetFName())
2033 Иначе
2035   Возвращает FText::GetEmpty()
```

<a id="sym-1107656"></a>

## SSubobject_RowWidget::GetActorDisplayText

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2039 · function

```
FText SSubobject_RowWidget::GetActorDisplayText() const
```

AST · строки 2039–2049

```
2041 Объявляет — const FSubobjectData* TreeNode = SubobjectPtr->GetDataSource();
2043 Если (TreeNode)
2045   Возвращает TreeNode->GetActorDisplayText()
2048 Возвращает FText::GetEmpty()
```

<a id="sym-1107657"></a>

## SSubobject_RowWidget::OnNameTextCommit

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2051 · function

```
void SSubobject_RowWidget::OnNameTextCommit(const FText & InNewName,ETextCommit::Type InTextCommit)
```

AST · строки 2051–2073

```
2054 Объявляет — FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr();
2055 Если (ensure(NodePtr))
2059   Объявляет — TUniquePtr<FScopedTransaction> Transaction;
2060   Вызывает NodePtr->GetOngoingCreateTransaction(Transaction)
2064   Объявляет — FScopedTransaction TransactionContext(LOCTEXT("RenameComponentVariable", "Rename Component Variable"));
2067   Объявляет — USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get();
2068   Вызывает check(System)
2069   Объявляет — const bool bSuccess = System->RenameSubobject(NodePtr->GetDataHandle(), InNewName);
2071   Вызывает Transaction.Reset()
```

<a id="sym-1107658"></a>

## SSubobject_RowWidget::OnNameTextVerifyChanged

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2075 · function

```
bool SSubobject_RowWidget::OnNameTextVerifyChanged(const FText & InNewText,FText & OutErrorMessage)
```

AST · строки 2075–2087

```
2077 Объявляет — const FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr();
2078 Если (ensure(NodePtr))
2081   Объявляет — const USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get();
2082   Вызывает check(System)
2083   Возвращает System->IsValidRename(NodePtr->GetDataHandle(), InNewText, OutErrorMessage)
2086 Возвращает false
```

<a id="sym-1107659"></a>

## SSubobject_RowWidget::IsReadOnly

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2089 · function

```
bool SSubobject_RowWidget::IsReadOnly() const
```

AST · строки 2089–2100

```
2091 Объявляет — FSubobjectEditorTreeNodePtrType NodePtr = GetSubobjectPtr();
2092 Объявляет — const FSubobjectData* Data = NodePtr ? NodePtr->GetDataSource() : nullptr;
2093 Если (Data)
2095   Возвращает !Data->CanRename() || (SubobjectEditor.IsValid() && !SubobjectEditor.Pin()->IsEditingAllowed())
2099 Возвращает true
```

<a id="sym-1107660"></a>

## SSubobjectEditor::CreateMenuBuilder

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2105 · function

```
FMenuBuilder SSubobjectEditor::CreateMenuBuilder()
```

AST · строки 2105–2132

```
2108 Объявляет — FMenuBuilder EditBlueprintMenuBuilder(true, nullptr);
2110 Вызывает EditBlueprintMenuBuilder.BeginSection( NAME_None, LOCTEXT("EditBlueprintMenu_ExistingBlueprintHeader", "Existing Blueprint"))
2113 Вызывает EditBlueprintMenuBuilder.AddMenuEntry ( LOCTEXT("OpenBlueprintEditor", "Open Blueprint Editor"), LOCTEXT("OpenBlueprintEditor_ToolTip", "Opens the blueprint editor for this asset"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSubobjectEditor::OnOpenBlueprintEditor, /*bForceCodeEditing=*/ false)) )
2122 Вызывает EditBlueprintMenuBuilder.AddMenuEntry ( LOCTEXT("OpenBlueprintEditorScriptMode", "Add or Edit Script"), LOCTEXT("OpenBlueprintEditorScriptMode_ToolTip", "Opens the blueprint editor for this asset, showing the event graph"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSubobjectEditor::OnOpenBlueprintEditor, /*bForceCodeEditing=*/ true)) )
2131 Возвращает EditBlueprintMenuBuilder
```

<a id="sym-1107661"></a>

## SSubobjectEditor::InitScopeRow

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2134 · function

```
void SSubobjectEditor::InitScopeRow(FStringView Label)
```

AST · строки 2134–2143

```
2136 Объявляет — using namespace UE::Editor::DataStorage;
2137 Объявляет — using namespace UE::Editor::DataStorage::Scope;
2138 Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
2140   Записывает в ScopeRow значение Storage->AddScopeRow(Label)
2141   Вызывает Storage->SetParentScope(ScopeRow, GetCurrentScope())
```

<a id="sym-1107662"></a>

## SSubobjectEditor::~SSubobjectEditor

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2145 · function

```
SSubobjectEditor::~SSubobjectEditor()
```

AST · строки 2145–2156

```
2147 Объявляет — using namespace UE::Editor::DataStorage;
2148 Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
2150   Если (Storage->IsRowAvailable(ScopeRow))
2152     Вызывает Storage->RemoveScopeRow(ScopeRow)
2155 Записывает в ScopeRow значение InvalidRowHandle
```

<a id="sym-1107663"></a>

## SSubobjectEditor::ConstructTreeWidget

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2158 · function

```
void SSubobjectEditor::ConstructTreeWidget()
```

AST · строки 2158–2185

```
2160 Объявляет — TSharedPtr<SHeaderRow> HeaderRow = SNew(SHeaderRow) + SHeaderRow::Column(SubobjectTree_ColumnName_ComponentClass) .DefaultLabel(LOCTEXT("Class", "Class")) .FillWidth(4);
2165 Записывает в TreeWidget значение SNew(SSubobjectEditorDragDropTree) .SubobjectEditor(this) .ToolTipText(LOCTEXT("DropAssetToAddComponent", "Drop asset here to add a component.")) .TreeItemsSource(&RootNodes) .SelectionMode(ESelectionMode::Multi) .OnGenerateRow(this, &SSubobjectEditor::MakeTableRowWidget) .OnGetChildren(this, &SSubobjectEditor::OnGetChildrenForTree) .OnSetExpansionRecursive(this, &SSubobjectEditor::SetItemExpansionRecursive) .OnSelectionChanged(this, &SSubobjectEditor::OnTreeSelectionChanged) .OnContextMenuOpening(this, &SSubobjectEditor::CreateContextMenu) .OnItemScrolledIntoView(this, &SSubobjectEditor::OnItemScrolledIntoView) .OnMouseButtonDoubleClick(this, &SSubobjectEditor::HandleItemDoubleClicked) .ClearSelectionOnClick(ClearSelectionOnClick()) .OnTableViewBadState(this, &SSubobjectEditor::DumpTree) .HeaderRow ( HeaderRow )
2184 Вызывает HeaderRow->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-1107664"></a>

## SSubobjectEditor::CreateCommandList

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2187 · function

```
void SSubobjectEditor::CreateCommandList()
```

AST · строки 2187–2240

```
2189 Записывает в CommandList значение MakeShareable(new FUICommandList)
2191 Вызывает CommandList->MapAction(FGenericCommands::Get().Cut, FUIAction(FExecuteAction::CreateSP(this, &SSubobjectEditor::CutSelectedNodes), FCanExecuteAction::CreateSP(this, &SSubobjectEditor::CanCutNodes)) )
2196 Вызывает CommandList->MapAction(FGenericCommands::Get().Copy, FUIAction(FExecuteAction::CreateSP(this, &SSubobjectEditor::CopySelectedNodes), FCanExecuteAction::CreateSP(this, &SSubobjectEditor::CanCopyNodes)) )
2201 Вызывает CommandList->MapAction(FGenericCommands::Get().Paste, FUIAction(FExecuteAction::CreateSP(this, &SSubobjectEditor::PasteNodes), FCanExecuteAction::CreateSP(this, &SSubobjectEditor::CanPasteNodes)) )
2206 Вызывает CommandList->MapAction(FGenericCommands::Get().Duplicate, FUIAction(FExecuteAction::CreateSP(this, &SSubobjectEditor::OnDuplicateComponent), FCanExecuteAction::CreateSP(this, &SSubobjectEditor::CanDuplicateComponent)) )
2211 Вызывает CommandList->MapAction(FGenericCommands::Get().Delete, FUIAction(FExecuteAction::CreateSP(this, &SSubobjectEditor::OnDeleteNodes), FCanExecuteAction::CreateSP(this, &SSubobjectEditor::CanDeleteNodes)) )
2216 Вызывает CommandList->MapAction(FGenericCommands::Get().Rename, FUIAction(FExecuteAction::CreateSP(this, &SSubobjectEditor::OnRenameComponent), FCanExecuteAction::CreateSP(this, &SSubobjectEditor::CanRenameComponent)) )
2221 Вызывает CommandList->MapAction(FGraphEditorCommands::Get().GetFindReferences(), FUIAction(FExecuteAction::CreateSP(this, &SSubobjectEditor::OnFindReferences, false, EGetFindReferenceSearchStringFlags::Legacy) ) )
2225 Вызывает CommandList->MapAction( FGraphEditorCommands::Get().FindReferencesByNameLocal, FUIAction( FExecuteAction::CreateSP( this, &SSubobjectEditor::OnFindReferences, false, EGetFindReferenceSearchStringFlags::None) ) )
2229 Вызывает CommandList->MapAction( FGraphEditorCommands::Get().FindReferencesByNameGlobal, FUIAction( FExecuteAction::CreateSP( this, &SSubobjectEditor::OnFindReferences, true, EGetFindReferenceSearchStringFlags::None) ) )
2233 Вызывает CommandList->MapAction( FGraphEditorCommands::Get().FindReferencesByClassMemberLocal, FUIAction( FExecuteAction::CreateSP( this, &SSubobjectEditor::OnFindReferences, false, EGetFindReferenceSearchStringFlags::UseSearchSyntax) ) )
2237 Вызывает CommandList->MapAction( FGraphEditorCommands::Get().FindReferencesByClassMemberGlobal, FUIAction( FExecuteAction::CreateSP( this, &SSubobjectEditor::OnFindReferences, true, EGetFindReferenceSearchStringFlags::UseSearchSyntax) ) )
```

<a id="sym-1107665"></a>

## SSubobjectEditor::IsComponentSelected

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2242 · function

```
bool SSubobjectEditor::IsComponentSelected(const UPrimitiveComponent * PrimComponent) const
```

AST · строки 2242–2275

```
2244 Вызывает check(PrimComponent)
2246 Если (TreeWidget.IsValid())
2248   Объявляет — FSubobjectEditorTreeNodePtrType NodePtr = FindSlateNodeForObject(PrimComponent, false);
2249   Если (NodePtr.IsValid())
2251     Возвращает TreeWidget->IsItemSelected(NodePtr)
2253   Иначе
2255     Объявляет — UChildActorComponent* PossiblySelectedComponent = nullptr;
2256     Объявляет — AActor* ComponentOwner = PrimComponent->GetOwner();
2257     Цикл с условием — while (ComponentOwner->IsChildActor())
2259       Записывает в PossiblySelectedComponent значение ComponentOwner->GetParentComponent()
2260       Записывает в ComponentOwner значение ComponentOwner->GetParentActor()
2263     Если (PossiblySelectedComponent)
2265       Записывает в NodePtr значение FindSlateNodeForObject(PossiblySelectedComponent, false)
2266       Если (NodePtr.IsValid())
2268         Возвращает TreeWidget->IsItemSelected(NodePtr)
2274 Возвращает false
```

<a id="sym-1107666"></a>

## SSubobjectEditor::SetSelectionOverride

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2277 · function

```
void SSubobjectEditor::SetSelectionOverride(UPrimitiveComponent * PrimComponent) const
```

AST · строки 2277–2281

```
2279 Записывает в PrimComponent->SelectionOverrideDelegate значение UPrimitiveComponent::FSelectionOverride::CreateSP(this, &SSubobjectEditor::IsComponentSelected)
2280 Вызывает PrimComponent->PushSelectionToProxy()
```

<a id="sym-1107667"></a>

## SSubobjectEditor::MakeTableRowWidget

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2283 · function

```
TSharedRef<ITableRow> SSubobjectEditor::MakeTableRowWidget(FSubobjectEditorTreeNodePtrType InNodePtr,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 2283–2296

```
2285 Объявляет — FGraphNodeMetaData TagMeta(TEXT("TableRow"));
2286 Объявляет — const UActorComponent* Template = InNodePtr && !InNodePtr->IsSeperator() ? InNodePtr->GetDataSource()->GetComponentTemplate() : nullptr;
2289 Если (Template)
2291   Записывает в TagMeta.FriendlyName значение FString::Printf(TEXT("TableRow,%s,0"), *Template->GetReadableName())
2294 Возвращает SNew(SSubobject_RowWidget, SharedThis(this), InNodePtr, OwnerTable) .AddMetaData<FTutorialMetaData>(TagMeta)
```

<a id="sym-1107668"></a>

## SSubobjectEditor::GetComponentsTreeVisibility

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2298 · function

```
EVisibility SSubobjectEditor::GetComponentsTreeVisibility() const
```

AST · строки 2298–2304

```
2300 Объявляет — UObject* ObjectContextPtr = GetObjectContext();
2301 Возвращает (UICustomization.IsValid() && UICustomization->HideComponentsTree(MakeArrayView(&ObjectContextPtr, 1))) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1107669"></a>

## SSubobjectEditor::OnGetChildrenForTree

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2306 · function

```
void SSubobjectEditor::OnGetChildrenForTree(FSubobjectEditorTreeNodePtrType InNodePtr,TArray<FSubobjectEditorTreeNodePtrType> & OutChildren)
```

AST · строки 2306–2332

```
2308 Если (InNodePtr)
2310   Объявляет — const TArray<FSubobjectEditorTreeNodePtrType>& Children = InNodePtr->GetChildren();
2311   Вызывает OutChildren.Reserve(Children.Num())
2313   Если (GetComponentTypeFilterToApply() || !GetFilterText().IsEmpty())
2315     Перебор — for(FSubobjectEditorTreeNodePtrType Child : Children)
2317       Если (!Child->IsFlaggedForFiltration())
2319         Вызывает OutChildren.Add(Child)
2323   Иначе
2325     Записывает в OutChildren значение Children
2328 Иначе
2330   Вызывает OutChildren.Empty()
```

<a id="sym-1107670"></a>

## SSubobjectEditor::GetSelectedNodes

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2334 · function

```
TArray<FSubobjectEditorTreeNodePtrType> SSubobjectEditor::GetSelectedNodes() const
```

AST с фрагментами · строки 2334–2351

```
2336 Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedTreeNodes = TreeWidget->GetSelectedItems();
2338 Операция — struct FCompareSelectedSubobjectEditorTreeNodes { FORCEINLINE bool operator()(const FSubobjectEditorTreeNodePtrType& A, const FSubobjectEditorTreeNodePtrType& B) const { return B.IsValid() && B->IsAttachedTo(A); } }
2348 Вызывает SelectedTreeNodes.Sort(FCompareSelectedSubobjectEditorTreeNodes())
2350 Возвращает SelectedTreeNodes
```

<a id="sym-1107671"></a>

## SSubobjectEditor::GetSelectedNodes::FCompareSelectedSubobjectEditorTreeNodes::operator ()

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2340 · function

```
bool SSubobjectEditor::GetSelectedNodes::FCompareSelectedSubobjectEditorTreeNodes::operator ()(const FSubobjectEditorTreeNodePtrType & A,const FSubobjectEditorTreeNodePtrType & B) const
```

AST · строки 2340–2344

```
2343 Возвращает B.IsValid() && B->IsAttachedTo(A)
```

<a id="sym-1107672"></a>

## SSubobjectEditor::GetSelectedHandles

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2353 · function

```
TArray<FSubobjectDataHandle> SSubobjectEditor::GetSelectedHandles() const
```

AST · строки 2353–2362

```
2355 Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = GetSelectedNodes();
2356 Объявляет — TArray<FSubobjectDataHandle> OutHandles;
2357 Перебор — for(FSubobjectEditorTreeNodePtrType& Ptr : SelectedNodes)
2359   Вызывает OutHandles.Add(Ptr->GetDataHandle())
2361 Возвращает OutHandles
```

<a id="sym-1107673"></a>

## SSubobjectEditor::GetSceneRootNode

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2364 · function

```
FSubobjectEditorTreeNodePtrType SSubobjectEditor::GetSceneRootNode() const
```

AST · строки 2364–2379

```
2367 Если (const AActor* ActorContext = Cast<AActor>(GetObjectContext()))
2369   Если (const USceneComponent* RootComp = ActorContext->GetRootComponent())
2371     Объявляет — TSet<FSubobjectEditorTreeNodePtrType> VisitedNodes;
2372     Объявляет — USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get();
2374     Возвращает FindSlateNodeForHandle(System->FindSceneRootForSubobject(GetObjectContextHandle()))
2378 Возвращает nullptr
```

<a id="sym-1107674"></a>

## SSubobjectEditor::GetDesiredVisibility

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2381 · function

```
EVisibility SSubobjectEditor::GetDesiredVisibility() const
```

AST · строки 2381–2393

```
2383 Объявляет — EVisibility CustomizationVisibility = EVisibility::Collapsed;
2384 Объявляет — UE::Editor::FSubobjectEditorContext Context;
2385 Записывает в Context.ObjectContext значение GetObjectContext()
2386 Записывает в Context.SelectionSet значение SelectionSet
2387 Если (UICustomization && UICustomization->OverrideDesiredVisibility(Context, CustomizationVisibility))
2389   Возвращает CustomizationVisibility
2392 Возвращает Context.ObjectContext ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1107675"></a>

## SSubobjectEditor::UpdateSelectionFromNodes

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2395 · function

```
void SSubobjectEditor::UpdateSelectionFromNodes(const TArray<FSubobjectEditorTreeNodePtrType> & SelectedNodes)
```

AST · строки 2395–2407

```
2397 Записывает в bUpdatingSelection значение true
2401 Объявляет — UE::Editor::DataStorage::Scope::FPushScopeGuard PushScopeGuard(ScopeRow);
2404 Вызывает OnSelectionUpdated.ExecuteIfBound(SelectedNodes)
2406 Записывает в bUpdatingSelection значение false
```

<a id="sym-1107676"></a>

## SSubobjectEditor::OnTreeSelectionChanged

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2409 · function

```
void SSubobjectEditor::OnTreeSelectionChanged(FSubobjectEditorTreeNodePtrType InSelectedNodePtr,ESelectInfo::Type SelectInfo)
```

AST · строки 2409–2412

```
2411 Вызывает UpdateSelectionFromNodes(TreeWidget->GetSelectedItems())
```

<a id="sym-1107677"></a>

## SSubobjectEditor::HandleItemDoubleClicked

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2414 · function

```
void SSubobjectEditor::HandleItemDoubleClicked(FSubobjectEditorTreeNodePtrType InItem)
```

Передаёт управление OnItemDoubleClicked.ExecuteIfBound с аргументами InItem. Сам вызов записан как отдельная инструкция.

AST · строки 2414–2417

```
2416 Вызывает OnItemDoubleClicked.ExecuteIfBound(InItem)
```

<a id="sym-1107678"></a>

## SSubobjectEditor::OnFindReferences

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2419 · function

```
void SSubobjectEditor::OnFindReferences(bool bSearchAllBlueprints,const EGetFindReferenceSearchStringFlags Flags)
```

AST · строки 2419–2441

```
2421 Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = TreeWidget->GetSelectedItems();
2422 Если (SelectedNodes.Num() == 1)
2424   Объявляет — TSharedPtr<IToolkit> FoundAssetEditor = FToolkitManager::Get().FindEditorForAsset(GetBlueprint());
2425   Объявляет — FSubobjectData* Data = SelectedNodes[0]->GetDataSource();
2426   Если (FoundAssetEditor.IsValid() && Data)
2428     Объявляет — const FString VariableName = Data->GetVariableName().ToString();
2430     Объявляет — FMemberReference MemberReference;
2431     Вызывает MemberReference.SetSelfMember(*VariableName)
2432     Объявляет — const FString SearchTerm = EnumHasAnyFlags(Flags, EGetFindReferenceSearchStringFlags::UseSearchSyntax) ? MemberReference.GetReferenceSearchString(GetBlueprint()->SkeletonGeneratedClass) : FString::Printf(TEXT("\"%s\""), *VariableName);
2434     Объявляет — TSharedRef<IBlueprintEditor> BlueprintEditor = StaticCastSharedRef<IBlueprintEditor>( FoundAssetEditor.ToSharedRef());
2437     Объявляет — const bool bSetFindWithinBlueprint = !bSearchAllBlueprints;
2438     Вызывает BlueprintEditor->SummonSearchUI(bSetFindWithinBlueprint, SearchTerm)
```

<a id="sym-1107679"></a>

## SSubobjectEditor::SelectRoot

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2443 · function

```
void SSubobjectEditor::SelectRoot()
```

AST · строки 2443–2449

```
2445 Если (RootNodes.Num() > 0)
2447   Вызывает TreeWidget->SetSelection(RootNodes[0])
```

<a id="sym-1107680"></a>

## SSubobjectEditor::GetColorTintForIcon

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2451 · function

```
FSlateColor SSubobjectEditor::GetColorTintForIcon(FSubobjectEditorTreeNodePtrType Node) const
```

Возвращает результат FSlateColor::UseForeground без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2451–2454

```
2453 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1107681"></a>

## SSubobjectEditor::SelectNodeFromHandle

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2456 · function

```
void SSubobjectEditor::SelectNodeFromHandle(const FSubobjectDataHandle & InHandle,bool bIsCntrlDown)
```

AST · строки 2456–2459

```
2458 Вызывает SelectNode(FindSlateNodeForHandle(InHandle), bIsCntrlDown)
```

<a id="sym-1107682"></a>

## SSubobjectEditor::SelectNode

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2461 · function

```
void SSubobjectEditor::SelectNode(FSubobjectEditorTreeNodePtrType InNodeToSelect,bool bIsCntrlDown)
```

AST · строки 2461–2474

```
2463 Если (TreeWidget.IsValid() && InNodeToSelect.IsValid())
2465   Если (!bIsCntrlDown)
2467     Вызывает TreeWidget->SetSelection(InNodeToSelect)
2469   Иначе
2471     Вызывает TreeWidget->SetItemSelection(InNodeToSelect, !TreeWidget->IsItemSelected(InNodeToSelect))
```

<a id="sym-1107683"></a>

## SSubobjectEditor::GetComponentsFilterBoxVisibility

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2476 · function

```
EVisibility SSubobjectEditor::GetComponentsFilterBoxVisibility() const
```

AST · строки 2476–2482

```
2478 Объявляет — UObject* ObjectContextPtr = GetObjectContext();
2479 Возвращает (UICustomization.IsValid() && UICustomization->HideComponentsFilterBox(MakeArrayView(&ObjectContextPtr, 1))) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1107684"></a>

## SSubobjectEditor::OnFilterTextChanged

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2484 · function

```
void SSubobjectEditor::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 2484–2542

```
2486 Операция — struct OnFilterTextChanged_Inner { static FSubobjectEditorTreeNodePtrType ExpandToFilteredChildren(SSubobjectEditor* SubobjectEditor, FSubobjectEditorTreeNodePtrType TreeNode) { FSubobjectEditorTreeNodePtrType NodeToFocus; const TArray<FSubobjectEditorTreeNodePtrType>& Children = TreeNode->GetChildren(); // iterate backwards so we select from the top down for (int32 ChildIndex = Children.Num() - 1; ChildIndex >= 0; --ChildIndex) { const FSubobjectEditorTreeNodePtrType& Child = Children[ChildIndex]; // Don't attempt to focus a separator or filtered node if (!Child->IsSeperator() && !Child->IsFlaggedForFiltration()) { SubobjectEditor->SetNodeExpansionState(TreeNode, /*bIsExpanded =*/true); NodeToFocus = ExpandToFilteredChildren(SubobjectEditor, Child); } } if (!NodeToFocus.IsValid() && !TreeNode->IsFlaggedForFiltration()) { NodeToFocus = TreeNode; } return NodeToFocus; } }
2514 Объявляет — FSubobjectEditorTreeNodePtrType NewSelection;
2516 Цикл — for (int32 ComponentIndex = RootNodes.Num() - 1; ComponentIndex >= 0; --ComponentIndex)
2518   Объявляет — FSubobjectEditorTreeNodePtrType Node = RootNodes[ComponentIndex];
2520   Объявляет — bool bIsRootVisible = !RefreshFilteredState(Node, true);
2521   Вызывает TreeWidget->SetItemExpansion(Node, bIsRootVisible)
2522   Если (bIsRootVisible)
2524     Если (!GetFilterText().IsEmpty())
2526       Записывает в NewSelection значение OnFilterTextChanged_Inner::ExpandToFilteredChildren(this, Node)
2531 Если (!NewSelection.IsValid() && RootNodes.Num() > 0)
2533   Записывает в NewSelection значение RootNodes[0]
2536 Если (NewSelection.IsValid() && !TreeWidget->IsItemSelected(NewSelection))
2538   Вызывает SelectNode(NewSelection, /*IsCntrlDown =*/false)
2541 Вызывает UpdateTree(/*bRegenerateTreeNodes =*/false)
```

<a id="sym-1107685"></a>

## SSubobjectEditor::OnFilterTextChanged::OnFilterTextChanged_Inner::ExpandToFilteredChildren

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2488 · function

```
FSubobjectEditorTreeNodePtrType SSubobjectEditor::OnFilterTextChanged::OnFilterTextChanged_Inner::ExpandToFilteredChildren(SSubobjectEditor * SubobjectEditor,FSubobjectEditorTreeNodePtrType TreeNode)
```

AST · строки 2488–2511

```
2491 Объявляет — FSubobjectEditorTreeNodePtrType NodeToFocus;
2493 Объявляет — const TArray<FSubobjectEditorTreeNodePtrType>& Children = TreeNode->GetChildren();
2495 Цикл — for (int32 ChildIndex = Children.Num() - 1; ChildIndex >= 0; --ChildIndex)
2497   Объявляет — const FSubobjectEditorTreeNodePtrType& Child = Children[ChildIndex];
2499   Если (!Child->IsSeperator() && !Child->IsFlaggedForFiltration())
2501     Вызывает SubobjectEditor->SetNodeExpansionState(TreeNode, /*bIsExpanded =*/true)
2502     Записывает в NodeToFocus значение ExpandToFilteredChildren(SubobjectEditor, Child)
2506 Если (!NodeToFocus.IsValid() && !TreeNode->IsFlaggedForFiltration())
2508   Записывает в NodeToFocus значение TreeNode
2510 Возвращает NodeToFocus
```

<a id="sym-1107686"></a>

## SSubobjectEditor::OnItemScrolledIntoView

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2544 · function

```
void SSubobjectEditor::OnItemScrolledIntoView(FSubobjectEditorTreeNodePtrType InItem,const TSharedPtr<ITableRow> & InWidget)
```

AST · строки 2544–2561

```
2546 Если (DeferredRenameRequest.IsValid())
2548   Объявляет — const FSubobjectDataHandle& ItemHandle = InItem->GetDataHandle();
2549   Если (DeferredRenameRequest == ItemHandle)
2551     Записывает в DeferredRenameRequest значение FSubobjectDataHandle::InvalidHandle
2555     Вызывает InItem->SetOngoingCreateTransaction(MoveTemp(DeferredOngoingCreateTransaction))
2558     Вызывает InItem->GetRenameRequestedDelegate().ExecuteIfBound()
```

<a id="sym-1107687"></a>

## SSubobjectEditor::UpdateTree

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2563 · function

```
void SSubobjectEditor::UpdateTree(bool bRegenerateTreeNodes)
```

AST · строки 2563–2683

```
2565 Вызывает check(TreeWidget.IsValid())
2568 Если (!bAllowTreeUpdates)
2570   Завершает вызов без значения
2573 Если (bRegenerateTreeNodes)
2576   Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedTreeNodes = GetSelectedNodes();
2579   Если (SelectedTreeNodes.Num() != 0)
2581     Вызывает TreeWidget->ClearSelection()
2585   Вызывает ForEachNode([](FSubobjectEditorTreeNode& Tree) { Tree.DisposeUnsafe(); } )
2590   Вызывает RootNodes.Empty()
2592   Если (GetDesiredVisibility() == EVisibility::Visible)
2594     Вызывает ensureMsgf(FModuleManager::Get().LoadModule("SubobjectDataInterface"), TEXT("The Subobject Data Interface module is required."))
2596     Объявляет — USubobjectDataSubsystem* DataSubsystem = USubobjectDataSubsystem::Get();
2597     Вызывает check(DataSubsystem)
2599     Объявляет — TArray<FSubobjectDataHandle> SubobjectData;
2601     Объявляет — UE::Editor::FSubobjectEditorContext Params;
2602     Записывает в Params.ObjectContext значение GetObjectContext()
2603     Записывает в Params.SelectionSet значение SelectionSet
2604     Вызывает DataSubsystem->GatherSubobjectData(Params, SubobjectData)
2606     Если (UICustomization)
2608       Вызывает UICustomization->FilterSubobjectData(SubobjectData)
2609       Вызывает UICustomization->SortSubobjectData(SubobjectData)
2612     Объявляет — FSubobjectEditorTreeNodePtrType SeperatorNode;
2613     Объявляет — TMap<FSubobjectDataHandle, FSubobjectEditorTreeNodePtrType> AddedNodes;
2616     Если (SubobjectData.Num() > 0)
2618       Объявляет — FSubobjectEditorTreeNodePtrType Node = MakeShareable<FSubobjectEditorTreeNode>( new FSubobjectEditorTreeNode(SubobjectData[0]));
2620       Вызывает RootNodes.Add(Node)
2621       Вызывает AddedNodes.Add(Node->GetDataHandle(), Node)
2622       Записывает в CachedRootHandle значение Node->GetDataHandle()
2624       Вызывает TreeWidget->SetItemExpansion(Node, true)
2625       Вызывает TreeWidget->SetItemExpansion(SeperatorNode, true)
2627       Вызывает RefreshFilteredState(Node, false)
2631     Перебор — for (FSubobjectDataHandle& Handle : SubobjectData)
2634       Объявляет — FSubobjectEditorTreeNodePtrType NewNode = SSubobjectEditor::FindOrCreateSlateNodeForHandle(Handle, AddedNodes);
2636       Объявляет — FSubobjectData* Data = Handle.GetData();
2638       Объявляет — const FSubobjectDataHandle& ParentHandle = Data->GetParentHandle();
2641       Если (ParentHandle.IsValid())
2644         Объявляет — FSubobjectEditorTreeNodePtrType ParentNode = SSubobjectEditor::FindOrCreateSlateNodeForHandle(ParentHandle, AddedNodes);
2646         Вызывает check(ParentNode)
2647         Вызывает ParentNode->AddChild(NewNode)
2648         Вызывает TreeWidget->SetItemExpansion(ParentNode, true)
2650         Объявляет — const bool bFilteredOut = RefreshFilteredState(NewNode, false);
2653         Если (!bFilteredOut && Data->IsDefaultSceneRoot() && Data->IsInheritedComponent() && SubobjectData.Find(Handle) < SubobjectData.Num() - 1)
2658           Записывает в SeperatorNode значение MakeShareable<FSubobjectEditorTreeNode>( new FSubobjectEditorTreeNode(FSubobjectDataHandle::InvalidHandle, /** bIsSeperator */true))
2660           Вызывает AddedNodes.Add(SeperatorNode->GetDataHandle(), SeperatorNode)
2661           Вызывает ParentNode->AddChild(SeperatorNode)
2665       Вызывает TreeWidget->SetItemExpansion(NewNode, true)
2668     Вызывает RestoreSelectionState(SelectedTreeNodes)
2671     Если (DeferredRenameRequest.IsValid())
2673       Объявляет — FSubobjectEditorTreeNodePtrType NodeToRenamePtr = FindSlateNodeForHandle(DeferredRenameRequest);
2674       Если (NodeToRenamePtr.IsValid())
2676         Вызывает TreeWidget->RequestScrollIntoView(NodeToRenamePtr)
2682 Вызывает TreeWidget->RequestTreeRefresh()
```

<a id="sym-1107688"></a>

## SSubobjectEditor::UpdateTree::__anonb815d6480102

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2586 · function

```
SSubobjectEditor::UpdateTree::__anonb815d6480102(FSubobjectEditorTreeNode& Tree)
```

Лямбда AST · строки 2586–2588

```
2585 Захват лямбды — []
2587 Вызывает Tree.DisposeUnsafe()
```

<a id="sym-1107689"></a>

## SSubobjectEditor::FindOrCreateSlateNodeForHandle

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2685 · function

```
FSubobjectEditorTreeNodePtrType SSubobjectEditor::FindOrCreateSlateNodeForHandle(const FSubobjectDataHandle & InHandle,TMap<FSubobjectDataHandle,FSubobjectEditorTreeNodePtrType> & ExistingNodes)
```

AST · строки 2685–2698

```
2688 Если (const FSubobjectEditorTreeNodePtrType* Found = ExistingNodes.Find(InHandle))
2690   Возвращает *Found
2694 Объявляет — FSubobjectEditorTreeNodePtrType NewNode = MakeShareable<FSubobjectEditorTreeNode>(new FSubobjectEditorTreeNode(InHandle));
2695 Вызывает ExistingNodes.Add(InHandle, NewNode)
2697 Возвращает NewNode
```

<a id="sym-1107690"></a>

## SSubobjectEditor::RefreshSelectionDetails

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2700 · function

```
void SSubobjectEditor::RefreshSelectionDetails()
```

AST · строки 2700–2703

```
2702 Вызывает UpdateSelectionFromNodes(TreeWidget->GetSelectedItems())
```

<a id="sym-1107691"></a>

## SSubobjectEditor::PrePotentialTargetChange

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2705 · function

```
void SSubobjectEditor::PrePotentialTargetChange()
```

AST · строки 2705–2711

```
2707 Если (UICustomization)
2709   Вызывает UICustomization->PrePotentialTargetChange(*this)
```

<a id="sym-1107692"></a>

## SSubobjectEditor::ClearSelection

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2713 · function

```
void SSubobjectEditor::ClearSelection()
```

AST · строки 2713–2720

```
2715 Если (bUpdatingSelection == false)
2717   Вызывает check(TreeWidget.IsValid())
2718   Вызывает TreeWidget->ClearSelection()
```

<a id="sym-1107693"></a>

## SSubobjectEditor::SelectDefaultSubobject

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2722 · function

```
void SSubobjectEditor::SelectDefaultSubobject()
```

AST · строки 2722–2732

```
2724 Если (UICustomization)
2726   Если (UICustomization->SelectDefaultSubobject(*this))
2728     Завершает вызов без значения
2731 Вызывает SelectRoot()
```

<a id="sym-1107694"></a>

## SSubobjectEditor::RestoreSelectionState

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2734 · function

```
void SSubobjectEditor::RestoreSelectionState(TArray<FSubobjectEditorTreeNodePtrType> & SelectedTreeNodes,bool bFallBackToVariableName)
```

AST · строки 2734–2776

```
2736 Если (SelectedTreeNodes.Num() > 0)
2739   Объявляет — ESelectInfo::Type SelectInfo = SelectedTreeNodes.Num() == 1 ? ESelectInfo::OnMouseClick : ESelectInfo::Direct;
2742   Цикл — for (int i = 0; i < SelectedTreeNodes.Num(); ++i)
2744     Если (RootNodes.Num() > 0 && SelectedTreeNodes[i] == RootNodes[0])
2746       Вызывает TreeWidget->SetItemSelection(RootNodes[0], true, SelectInfo)
2748     Иначе
2750       Объявляет — FSubobjectDataHandle CurrentNodeDataHandle = SelectedTreeNodes[i]->GetDataHandle();
2751       Объявляет — FSubobjectEditorTreeNodePtrType NodeToSelectPtr = FindSlateNodeForHandle(CurrentNodeDataHandle);
2755       Если (!NodeToSelectPtr.IsValid() && CurrentNodeDataHandle.IsValid() && bFallBackToVariableName)
2757         Записывает в NodeToSelectPtr значение FindSlateNodeForVariableName(CurrentNodeDataHandle.GetSharedDataPtr()->GetVariableName())
2760       Если (NodeToSelectPtr.IsValid())
2762         Вызывает TreeWidget->SetItemSelection(NodeToSelectPtr, true, SelectInfo)
```

<a id="sym-1107695"></a>

## SSubobjectEditor::OnKeyDown

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2778 · function

```
FReply SSubobjectEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 2778–2785

```
2780 Если (CommandList->ProcessCommandBindings(InKeyEvent))
2782   Возвращает FReply::Handled()
2784 Возвращает FReply::Unhandled()
```

<a id="sym-1107696"></a>

## SSubobjectEditor::SetSelectionSet

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2787 · function

```
void SSubobjectEditor::SetSelectionSet(UTypedElementSelectionSet * InSelectionSet)
```

Выполняет присваивание SelectionSet из InSelectionSet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2787–2790

```
2789 Записывает в SelectionSet значение InSelectionSet
```

<a id="sym-1107697"></a>

## SSubobjectEditor::GetSelectionSet

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2792 · function

```
UTypedElementSelectionSet * SSubobjectEditor::GetSelectionSet() const
```

Возвращает результат SelectionSet.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2792–2795

```
2794 Возвращает SelectionSet.Get()
```

<a id="sym-1107698"></a>

## SSubobjectEditor::TryHandleAssetDragDropOperation

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2797 · function

```
FReply SSubobjectEditor::TryHandleAssetDragDropOperation(const FDragDropEvent & DragDropEvent)
```

Возвращает результат TryHandleAssetDragDropOperation с аргументами DragDropEvent, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2797–2800

```
2799 Возвращает TryHandleAssetDragDropOperation(DragDropEvent, nullptr)
```

<a id="sym-1107699"></a>

## SSubobjectEditor::TryHandleAssetDragDropOperation

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2802 · function

```
FReply SSubobjectEditor::TryHandleAssetDragDropOperation(const FDragDropEvent & InDragDropEvent,FSubobjectEditorTreeNodePtrType InTargetItem)
```

AST · строки 2802–2933

```
2804 Объявляет — TSharedPtr<FDragDropOperation> Operation = InDragDropEvent.GetOperation();
2805 Если (Operation.IsValid() && (Operation->IsOfType<FExternalDragOperation>() || Operation->IsOfType<FAssetDragDropOp>()))
2807   Объявляет — TArray< FAssetData > DroppedAssetData = AssetUtil::ExtractAssetDataFromDrag(Operation);
2808   Объявляет — const int32 NumAssets = DroppedAssetData.Num();
2810   Если (NumAssets > 0)
2812     Вызывает GWarn->BeginSlowTask(LOCTEXT("LoadingAssets", "Loading Asset(s)"), true)
2813     Объявляет — bool bMarkBlueprintAsModified = false;
2815     Цикл — for (int32 DroppedAssetIdx = 0; DroppedAssetIdx < NumAssets; ++DroppedAssetIdx)
2817       Объявляет — const FAssetData& AssetData = DroppedAssetData[DroppedAssetIdx];
2819       Если (!AssetData.IsAssetLoaded())
2821         Вызывает GWarn->StatusUpdate(DroppedAssetIdx, NumAssets, FText::Format(LOCTEXT("LoadingAsset", "Loading Asset {0}"), FText::FromName(AssetData.AssetName)))
2824       Объявляет — UClass* AssetClass = AssetData.GetClass();
2825       Объявляет — UObject* Asset = AssetData.GetAsset();
2827       Объявляет — UBlueprint* BPClass = Cast<UBlueprint>(Asset);
2828       Объявляет — UClass* PotentialComponentClass = nullptr;
2829       Объявляет — UClass* PotentialActorClass = nullptr;
2831       Если ((BPClass != nullptr) && (BPClass->GeneratedClass != nullptr))
2833         Если (BPClass->GeneratedClass->IsChildOf(UActorComponent::StaticClass()))
2835           Записывает в PotentialComponentClass значение BPClass->GeneratedClass
2837         Иначе
2837           Если (BPClass->GeneratedClass->IsChildOf(AActor::StaticClass()))
2839             Записывает в PotentialActorClass значение BPClass->GeneratedClass
2842       Иначе
2842         Если (AssetClass && AssetClass->IsChildOf(UClass::StaticClass()))
2844           Объявляет — UClass* AssetAsClass = CastChecked<UClass>(Asset);
2845           Если (AssetAsClass->IsChildOf(UActorComponent::StaticClass()))
2847             Записывает в PotentialComponentClass значение AssetAsClass
2849           Иначе
2849             Если (AssetAsClass->IsChildOf(AActor::StaticClass()))
2851               Записывает в PotentialActorClass значение AssetAsClass
2855       Объявляет — USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get();
2856       Вызывает check(System)
2858       Объявляет — TUniquePtr<FScopedTransaction> AddTransaction = MakeUnique<FScopedTransaction>(LOCTEXT("AddComponent", "Add Component"));
2860       Объявляет — FAddNewSubobjectParams NewComponentParams;
2863       Если (InTargetItem)
2865         Записывает в NewComponentParams.ParentHandle значение InTargetItem->GetDataHandle()
2869       Если (!NewComponentParams.ParentHandle.IsValid())
2871         Объявляет — const TArray<FSubobjectDataHandle>& SelectedHandles = GetSelectedHandles();
2872         Записывает в NewComponentParams.ParentHandle значение SelectedHandles.IsEmpty() ? GetObjectContextHandle() : SelectedHandles[0]
2875       Записывает в NewComponentParams.BlueprintContext значение ShouldModifyBPOnAssetDrop() ? GetBlueprint() : nullptr
2877       Объявляет — FText FailReason;
2878       Записывает в NewComponentParams.bSkipMarkBlueprintModified значение true
2879       Объявляет — const bool bSetFocusToNewItem = (DroppedAssetIdx == NumAssets - 1);
2881       Объявляет — TSubclassOf<UActorComponent> MatchingComponentClassForAsset = FComponentAssetBrokerage::GetPrimaryComponentForAsset(AssetClass);
2882       Если (MatchingComponentClassForAsset != nullptr)
2884         Записывает в NewComponentParams.NewClass значение MatchingComponentClassForAsset
2885         Записывает в NewComponentParams.AssetOverride значение Asset
2886         Записывает в bMarkBlueprintAsModified значение true
2887         Вызывает System->AddNewSubobject(NewComponentParams, FailReason)
2889       Иначе
2889         Если ((PotentialComponentClass != nullptr) && !PotentialComponentClass->HasAnyClassFlags(CLASS_Deprecated | CLASS_Abstract | CLASS_NewerVersionExists))
2891           Если (PotentialComponentClass->HasMetaData(FBlueprintMetadata::MD_BlueprintSpawnableComponent))
2893             Записывает в NewComponentParams.NewClass значение PotentialComponentClass
2894             Записывает в NewComponentParams.AssetOverride значение nullptr
2895             Записывает в bMarkBlueprintAsModified значение true
2896             Вызывает System->AddNewSubobject(NewComponentParams, FailReason)
2899         Иначе
2899           Если ((PotentialActorClass != nullptr) && !PotentialActorClass->HasAnyClassFlags(CLASS_Deprecated | CLASS_Abstract | CLASS_NewerVersionExists | CLASS_NotPlaceable))
2901             Записывает в NewComponentParams.NewClass значение UChildActorComponent::StaticClass()
2902             Записывает в NewComponentParams.AssetOverride значение PotentialActorClass
2903             Записывает в bMarkBlueprintAsModified значение true
2904             Вызывает System->AddNewSubobject(NewComponentParams, FailReason)
2909     Если (bMarkBlueprintAsModified && ShouldModifyBPOnAssetDrop())
2911       Объявляет — UBlueprint* Blueprint = GetBlueprint();
2912       Вызывает check(Blueprint != nullptr && Blueprint->SimpleConstructionScript != nullptr)
2914       Вызывает Blueprint->Modify()
2915       Если (Blueprint->SimpleConstructionScript)
2917         Вызывает Blueprint->SimpleConstructionScript->SaveToTransactionBuffer()
2920       Записывает в bAllowTreeUpdates значение true
2921       Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
2924     Вызывает UpdateTree()
2926     Вызывает GWarn->EndSlowTask()
2929   Возвращает FReply::Handled()
2932 Возвращает FReply::Unhandled()
```

<a id="sym-1107700"></a>

## SSubobjectEditor::SetUICustomization

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2935 · function

```
void SSubobjectEditor::SetUICustomization(TSharedPtr<ISCSEditorUICustomization> InUICustomization)
```

AST · строки 2935–2940

```
2937 Записывает в UICustomization значение InUICustomization
2939 Вызывает UpdateTree(true /*bRegenerateTreeNodes*/)
```

<a id="sym-1107701"></a>

## SSubobjectEditor::GetUICustomization

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2942 · function

```
const ISCSEditorUICustomization * SSubobjectEditor::GetUICustomization() const
```

Возвращает результат UICustomization.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2942–2945

```
2944 Возвращает UICustomization.Get()
```

<a id="sym-1107702"></a>

## SSubobjectEditor::CanCutNodes

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2947 · function

```
bool SSubobjectEditor::CanCutNodes() const
```

AST · строки 2947–2950

```
2949 Возвращает CanCopyNodes() && CanDeleteNodes()
```

<a id="sym-1107703"></a>

## SSubobjectEditor::CutSelectedNodes

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2952 · function

```
void SSubobjectEditor::CutSelectedNodes()
```

AST · строки 2952–2980

```
2954 Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = GetSelectedNodes();
2955 Объявляет — const FScopedTransaction Transaction(SelectedNodes.Num() > 1 ? LOCTEXT("CutComponents", "Cut Components") : LOCTEXT("CutComponent", "Cut Component"));
2959 Объявляет — FSubobjectEditorTreeNodePtrType PostCutSelection = RootNodes.Num() > 0 ? RootNodes[0] : nullptr;
2960 Перебор — for(FSubobjectEditorTreeNodePtrType& SelectedNode : SelectedNodes)
2962   Если (FSubobjectEditorTreeNodePtrType ParentNode = SelectedNode->GetParent())
2964     Если (!SelectedNodes.Contains(ParentNode))
2966       Записывает в PostCutSelection значение ParentNode
2967       Выходит из ближайшего цикла или switch — break;
2972 Вызывает CopySelectedNodes()
2973 Вызывает OnDeleteNodes()
2976 Если (PostCutSelection.IsValid())
2978   Вызывает TreeWidget->SetSelection(PostCutSelection)
```

<a id="sym-1107704"></a>

## SSubobjectEditor::CanCopyNodes

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2982 · function

```
bool SSubobjectEditor::CanCopyNodes() const
```

AST · строки 2982–2990

```
2984 Объявляет — TArray<FSubobjectDataHandle> SelectedHandles = GetSelectedHandles();
2985 Если (USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get())
2987   Возвращает System->CanCopySubobjects(SelectedHandles)
2989 Возвращает false
```

<a id="sym-1107705"></a>

## SSubobjectEditor::CanPasteNodes

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 2992 · function

```
bool SSubobjectEditor::CanPasteNodes() const
```

AST · строки 2992–3008

```
2994 Если (!IsEditingAllowed())
2996   Возвращает false
2999 Если (FSubobjectEditorTreeNodePtrType SceneRoot = GetSceneRootNode())
3001   Если (USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get())
3003     Возвращает System->CanPasteSubobjects(SceneRoot->GetDataHandle())
3007 Возвращает false
```

<a id="sym-1107706"></a>

## SSubobjectEditor::ShouldClearFocusOnDuplicate

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3010 · function

```
bool SSubobjectEditor::ShouldClearFocusOnDuplicate(TSharedPtr<SWidget> InCurrentlyFocusedWidget)
```

AST · строки 3010–3027

```
3012 Объявляет — TSharedPtr<SWidget> CurrentWidget = InCurrentlyFocusedWidget;
3013 Цикл с условием — while (CurrentWidget)
3015   Перебор — for (const TSharedRef<FTagMetaData>& TagMetaData : CurrentWidget->GetAllMetaData<FTagMetaData>())
3017     Если (TagMetaData->Tag == SubobjectEditor_ClearFocusOnDuplicate)
3019       Возвращает true
3023   Записывает в CurrentWidget значение CurrentWidget->GetParentWidget()
3026 Возвращает false
```

<a id="sym-1107707"></a>

## SSubobjectEditor::CanDeleteNodes

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3029 · function

```
bool SSubobjectEditor::CanDeleteNodes() const
```

AST · строки 3029–3046

```
3031 Если (!IsEditingAllowed())
3033   Возвращает false
3036 Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = GetSelectedNodes();
3037 Перебор — for (const FSubobjectEditorTreeNodePtrType& SelectedNode : SelectedNodes)
3039   Если (!SelectedNode->IsValid() || !SelectedNode->CanDelete())
3041     Возвращает false
3045 Возвращает true
```

<a id="sym-1107708"></a>

## SSubobjectEditor::CanDuplicateComponent

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3048 · function

```
bool SSubobjectEditor::CanDuplicateComponent() const
```

AST · строки 3048–3065

```
3050 Если (!IsEditingAllowed())
3052   Возвращает false
3055 Объявляет — TArray<FSubobjectDataHandle> SelectedHandles = GetSelectedHandles();
3056 Если (USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get())
3058   Если (!RootNodes.IsEmpty())
3060     Возвращает System->CanDuplicateSubobjects(RootNodes[0]->GetDataHandle(), SelectedHandles)
3064 Возвращает CanCopyNodes()
```

<a id="sym-1107709"></a>

## SSubobjectEditor::CanRenameComponent

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3067 · function

```
bool SSubobjectEditor::CanRenameComponent() const
```

AST · строки 3067–3077

```
3069 Если (!IsEditingAllowed())
3071   Возвращает false
3074 Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedItems = TreeWidget->GetSelectedItems();
3076 Возвращает SelectedItems.Num() == 1 && SelectedItems[0]->CanRename()
```

<a id="sym-1107710"></a>

## SSubobjectEditor::OnRenameComponent

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3079 · function

```
void SSubobjectEditor::OnRenameComponent()
```

Передаёт управление OnRenameComponent с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 3079–3082

```
3081 Вызывает OnRenameComponent(nullptr)
```

<a id="sym-1107711"></a>

## SSubobjectEditor::OnRenameComponent

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3084 · function

```
void SSubobjectEditor::OnRenameComponent(TUniquePtr<FScopedTransaction> InComponentCreateTransaction)
```

AST · строки 3084–3105

```
3086 Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = GetSelectedNodes();
3089 Вызывает check(SelectedNodes.Num() == 1)
3091 Записывает в DeferredRenameRequest значение SelectedNodes[0]->GetDataHandle()
3094 Вызывает check(!DeferredOngoingCreateTransaction.IsValid())
3096 Записывает в DeferredOngoingCreateTransaction значение MoveTemp(InComponentCreateTransaction)
3098 Вызывает TreeWidget->RequestScrollIntoView(SelectedNodes[0])
3100 Если (DeferredOngoingCreateTransaction.IsValid() && !PostTickHandle.IsValid())
3103   Записывает в PostTickHandle значение FSlateApplication::Get().OnPostTick().AddSP(this, &SSubobjectEditor::OnPostTick)
```

<a id="sym-1107712"></a>

## SSubobjectEditor::OnPostTick

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3107 · function

```
void SSubobjectEditor::OnPostTick(float)
```

AST · строки 3107–3118

```
3113 Вызывает DeferredOngoingCreateTransaction.Reset()
3116 Вызывает FSlateApplication::Get().OnPostTick().Remove(PostTickHandle)
3117 Вызывает PostTickHandle.Reset()
```

<a id="sym-1107713"></a>

## SSubobjectEditor::GetObjectContext

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3120 · function

```
UObject * SSubobjectEditor::GetObjectContext() const
```

Возвращает результат ObjectContext.Get с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3120–3123

```
3122 Возвращает ObjectContext.Get(nullptr)
```

<a id="sym-1107714"></a>

## SSubobjectEditor::GetObjectContextHandle

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3125 · function

```
FSubobjectDataHandle SSubobjectEditor::GetObjectContextHandle() const
```

AST · строки 3125–3137

```
3127 Если (RootNodes.Num() > 0)
3129   Если (RootNodes[0]->GetObject() == GetObjectContext())
3131     Возвращает RootNodes[0]->GetDataHandle()
3135 Возвращает FSubobjectDataHandle::InvalidHandle
```

<a id="sym-1107715"></a>

## SSubobjectEditor::GetDataContextHandle

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3139 · function

```
FSubobjectData * SSubobjectEditor::GetDataContextHandle() const
```

AST · строки 3139–3146

```
3141 Если (RootNodes.Num() > 0)
3143   Возвращает RootNodes[0]->GetDataHandle().GetData()
3145 Возвращает nullptr
```

<a id="sym-1107716"></a>

## SSubobjectEditor::GetBlueprint

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3148 · function

```
UBlueprint * SSubobjectEditor::GetBlueprint() const
```

AST · строки 3148–3159

```
3150 Если (AActor* Actor = Cast<AActor>(GetObjectContext()))
3152   Объявляет — const UClass* ActorClass = Actor->GetClass();
3153   Вызывает check(ActorClass != nullptr)
3155   Возвращает UBlueprint::GetBlueprintFromClass(ActorClass)
3158 Возвращает nullptr
```

<a id="sym-1107717"></a>

## SSubobjectEditor::DepthFirstTraversal

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3161 · function

```
void SSubobjectEditor::DepthFirstTraversal(const FSubobjectEditorTreeNodePtrType & InNodePtr,TSet<FSubobjectEditorTreeNodePtrType> & OutVisitedNodes,const TFunctionRef<void (const FSubobjectEditorTreeNodePtrType &)> InFunction) const
```

AST · строки 3161–3176

```
3163 Если (InNodePtr.IsValid() && ensureMsgf(!OutVisitedNodes.Contains(InNodePtr), TEXT("Already visited node: %s (Parent: %s)"), *InNodePtr->GetDisplayString(), InNodePtr->GetParent().IsValid() ? *InNodePtr->GetParent()->GetDisplayString() : TEXT("NULL")))
3168   Вызывает InFunction(InNodePtr)
3169   Вызывает OutVisitedNodes.Add(InNodePtr)
3171   Перебор — for (const FSubobjectEditorTreeNodePtrType& Child : InNodePtr->GetChildren())
3173     Вызывает DepthFirstTraversal(Child, OutVisitedNodes, InFunction)
```

<a id="sym-1107718"></a>

## SSubobjectEditor::GetCollapsedNodes

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3178 · function

```
void SSubobjectEditor::GetCollapsedNodes(const FSubobjectEditorTreeNodePtrType & InNodePtr,TSet<FSubobjectEditorTreeNodePtrType> & OutCollapsedNodes) const
```

AST · строки 3178–3190

```
3180 Объявляет — TSet<FSubobjectEditorTreeNodePtrType> VisitedNodes;
3181 Вызывает DepthFirstTraversal(InNodePtr, VisitedNodes, [TreeWidget = this->TreeWidget, &OutCollapsedNodes]( const FSubobjectEditorTreeNodePtrType& InNodePtr) { if (InNodePtr->GetChildren().Num() > 0 && !TreeWidget->IsItemExpanded(InNodePtr)) { OutCollapsedNodes.Add(InNodePtr); } })
```

<a id="sym-1107719"></a>

## SSubobjectEditor::GetCollapsedNodes::__anonb815d6480202

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3184 · function

```
SSubobjectEditor::GetCollapsedNodes::__anonb815d6480202( const FSubobjectEditorTreeNodePtrType& InNodePtr)
```

Лямбда AST · строки 3184–3189

```
3182 Захват лямбды — [TreeWidget = this->TreeWidget, &OutCollapsedNodes]
3185 Если (InNodePtr->GetChildren().Num() > 0 && !TreeWidget->IsItemExpanded(InNodePtr))
3187   Вызывает OutCollapsedNodes.Add(InNodePtr)
```

<a id="sym-1107720"></a>

## SSubobjectEditor::FindSlateNodeForHandle

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3192 · function

```
FSubobjectEditorTreeNodePtrType SSubobjectEditor::FindSlateNodeForHandle(const FSubobjectDataHandle & InHandleToFind,FSubobjectEditorTreeNodePtrType InStartNodePtr) const
```

AST · строки 3192–3262

```
3194 Объявляет — FSubobjectEditorTreeNodePtrType OutNodePtr;
3195 Если (InHandleToFind.IsValid() && RootNodes.Num() > 0)
3197   Объявляет — const FSubobjectDataSubsystemContextData_SingleUObjectContextObject* const AsSingleUObject = InHandleToFind.GetData()->GetContextData().GetPtr<FSubobjectDataSubsystemContextData_SingleUObjectContextObject>();
3198   Объявляет — const FSubobjectDataSubsystemContextData_TedsRow* const AsTedsRow = InHandleToFind.GetData()->GetContextData().GetPtr<FSubobjectDataSubsystemContextData_TedsRow>();
3200   Если (AsSingleUObject)
3202     Объявляет — FSubobjectData* DataToFind = InHandleToFind.GetSharedDataPtr().Get();
3203     Объявляет — TSet<FSubobjectEditorTreeNodePtrType> VisitedNodes;
3204     Вызывает DepthFirstTraversal(RootNodes[0], VisitedNodes, [&OutNodePtr, &DataToFind]( const FSubobjectEditorTreeNodePtrType& CurNodePtr) { if (CurNodePtr->GetDataHandle().IsValid()) { if (CurNodePtr->GetDataHandle().GetSharedDataPtr()->GetObject() == DataToFind->GetObject()) { OutNodePtr = CurNodePtr; } } })
3217   Иначе
3217     Если (AsTedsRow)
3219       Объявляет — using namespace UE::Editor::DataStorage;
3220       Объявляет — const ICoreProvider* const CoreProvider = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
3221       Вызывает check(CoreProvider)
3223       Объявляет — auto GetObjectFromTedsRow = [CoreProvider](RowHandle Row) -> UObject* { if (const FSubobjectDataSubsystemRowReferenceCollection* const Collection = CoreProvider->GetColumn<FSubobjectDataSubsystemRowReferenceCollection>(Row)) { for (const RowHandle CollectionRow : Collection->Rows) { const FTypedElementUObjectColumn* const UObjectColumn = CoreProvider->GetColumn<FTypedElementUObjectColumn>(CollectionRow); if (UObjectColumn) { return UObjectColumn->Object.Get(); } } } return nullptr; };
3239       Если (const UObject* const QueryObject = GetObjectFromTedsRow(AsTedsRow->GetRow()))
3241         Объявляет — TSet<FSubobjectEditorTreeNodePtrType> VisitedNodes;
3242         Вызывает DepthFirstTraversal(RootNodes[0], VisitedNodes, [&OutNodePtr, QueryObject, GetObjectFromTedsRow, CoreProvider](const FSubobjectEditorTreeNodePtrType& CurNodePtr) { if (CurNodePtr->GetDataHandle().IsValid()) { if (const FSubobjectDataSubsystemContextData_TedsRow* const TestTedsRow = CurNodePtr->GetDataHandle().GetData()->GetContextData().GetPtr<FSubobjectDataSubsystemContextData_TedsRow>()) { const UObject* const TestObject = GetObjectFromTedsRow(TestTedsRow->GetRow()); if (QueryObject == TestObject) { OutNodePtr = CurNodePtr; } } } })
3261 Возвращает OutNodePtr
```

<a id="sym-1107721"></a>

## SSubobjectEditor::FindSlateNodeForHandle::__anonb815d6480302

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3207 · function

```
SSubobjectEditor::FindSlateNodeForHandle::__anonb815d6480302( const FSubobjectEditorTreeNodePtrType& CurNodePtr)
```

Лямбда AST · строки 3207–3215

```
3205 Захват лямбды — [&OutNodePtr, &DataToFind]
3208 Если (CurNodePtr->GetDataHandle().IsValid())
3210   Если (CurNodePtr->GetDataHandle().GetSharedDataPtr()->GetObject() == DataToFind->GetObject())
3212     Записывает в OutNodePtr значение CurNodePtr
```

<a id="sym-1107722"></a>

## SSubobjectEditor::FindSlateNodeForHandle::__anonb815d6480402

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3224 · function

```
UObject * SSubobjectEditor::FindSlateNodeForHandle::__anonb815d6480402(RowHandle Row)
```

Лямбда AST · строки 3224–3237

```
3223 Захват лямбды — [CoreProvider]
3225 Если (const FSubobjectDataSubsystemRowReferenceCollection* const Collection = CoreProvider->GetColumn<FSubobjectDataSubsystemRowReferenceCollection>(Row))
3227   Перебор — for (const RowHandle CollectionRow : Collection->Rows)
3229     Объявляет — const FTypedElementUObjectColumn* const UObjectColumn = CoreProvider->GetColumn<FTypedElementUObjectColumn>(CollectionRow);
3230     Если (UObjectColumn)
3232       Возвращает UObjectColumn->Object.Get()
3236 Возвращает nullptr
```

<a id="sym-1107723"></a>

## SSubobjectEditor::FindSlateNodeForHandle::__anonb815d6480502

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3243 · function

```
SSubobjectEditor::FindSlateNodeForHandle::__anonb815d6480502(const FSubobjectEditorTreeNodePtrType& CurNodePtr)
```

Лямбда AST · строки 3243–3255

```
3242 Захват лямбды — [&OutNodePtr, QueryObject, GetObjectFromTedsRow, CoreProvider]
3244 Если (CurNodePtr->GetDataHandle().IsValid())
3246   Если (const FSubobjectDataSubsystemContextData_TedsRow* const TestTedsRow = CurNodePtr->GetDataHandle().GetData()->GetContextData().GetPtr<FSubobjectDataSubsystemContextData_TedsRow>())
3248     Объявляет — const UObject* const TestObject = GetObjectFromTedsRow(TestTedsRow->GetRow());
3249     Если (QueryObject == TestObject)
3251       Записывает в OutNodePtr значение CurNodePtr
```

<a id="sym-1107724"></a>

## SSubobjectEditor::FindSlateNodeForVariableName

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3264 · function

```
FSubobjectEditorTreeNodePtrType SSubobjectEditor::FindSlateNodeForVariableName(FName InVariableName) const
```

AST · строки 3264–3285

```
3266 Объявляет — FSubobjectEditorTreeNodePtrType OutNodePtr;
3267 Если (RootNodes.Num() > 0)
3269   Объявляет — TSet<FSubobjectEditorTreeNodePtrType> VisitedNodes;
3270   Вызывает DepthFirstTraversal(RootNodes[0], VisitedNodes, [&OutNodePtr, InVariableName]( const FSubobjectEditorTreeNodePtrType& CurNodePtr) { if (CurNodePtr->GetDataHandle().IsValid()) { if (CurNodePtr->GetDataHandle().GetSharedDataPtr()->GetVariableName() == InVariableName) { OutNodePtr = CurNodePtr; } } })
3284 Возвращает OutNodePtr
```

<a id="sym-1107725"></a>

## SSubobjectEditor::FindSlateNodeForVariableName::__anonb815d6480602

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3273 · function

```
SSubobjectEditor::FindSlateNodeForVariableName::__anonb815d6480602( const FSubobjectEditorTreeNodePtrType& CurNodePtr)
```

Лямбда AST · строки 3273–3281

```
3271 Захват лямбды — [&OutNodePtr, InVariableName]
3274 Если (CurNodePtr->GetDataHandle().IsValid())
3276   Если (CurNodePtr->GetDataHandle().GetSharedDataPtr()->GetVariableName() == InVariableName)
3278     Записывает в OutNodePtr значение CurNodePtr
```

<a id="sym-1107726"></a>

## SSubobjectEditor::FindSlateNodeForObject

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3287 · function

```
FSubobjectEditorTreeNodePtrType SSubobjectEditor::FindSlateNodeForObject(const UObject * InObject,bool bIncludeAttachmentComponents) const
```

AST · строки 3287–3329

```
3289 Объявляет — FSubobjectEditorTreeNodePtrType OutNodePtr;
3291 Если (InObject && RootNodes.Num() > 0)
3293   Объявляет — TSet<FSubobjectEditorTreeNodePtrType> VisitedNodes;
3294   Объявляет — UBlueprint* BP = GetBlueprint();
3296   Вызывает DepthFirstTraversal(RootNodes[0], VisitedNodes, [&OutNodePtr, InObject, BP]( const FSubobjectEditorTreeNodePtrType& CurNodePtr) { if(CurNodePtr->GetDataHandle().IsValid()) { if (const FSubobjectData* Data = CurNodePtr->GetDataHandle().GetData()) { if (Data->GetObject() == InObject) { OutNodePtr = CurNodePtr; } // Handle BP inherited subobjects that are on instances else if (!OutNodePtr && Data->GetObjectForBlueprint(BP) == InObject->GetArchetype()) { OutNodePtr = CurNodePtr; } } } })
3318   Если (!OutNodePtr.IsValid() && bIncludeAttachmentComponents)
3320     Объявляет — const USceneComponent* SceneComponent = Cast<const USceneComponent>(InObject);
3321     Если (SceneComponent && SceneComponent->GetAttachParent())
3323       Возвращает FindSlateNodeForObject(SceneComponent->GetAttachParent(), bIncludeAttachmentComponents)
3328 Возвращает OutNodePtr
```

<a id="sym-1107727"></a>

## SSubobjectEditor::FindSlateNodeForObject::__anonb815d6480702

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3299 · function

```
SSubobjectEditor::FindSlateNodeForObject::__anonb815d6480702( const FSubobjectEditorTreeNodePtrType& CurNodePtr)
```

Лямбда AST · строки 3299–3315

```
3297 Захват лямбды — [&OutNodePtr, InObject, BP]
3300 Если (CurNodePtr->GetDataHandle().IsValid())
3302   Если (const FSubobjectData* Data = CurNodePtr->GetDataHandle().GetData())
3304     Если (Data->GetObject() == InObject)
3306       Записывает в OutNodePtr значение CurNodePtr
3309     Иначе
3309       Если (!OutNodePtr && Data->GetObjectForBlueprint(BP) == InObject->GetArchetype())
3311         Записывает в OutNodePtr значение CurNodePtr
```

<a id="sym-1107728"></a>

## SSubobjectEditor::SetNodeExpansionState

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3331 · function

```
void SSubobjectEditor::SetNodeExpansionState(FSubobjectEditorTreeNodePtrType InNodeToChange,const bool bIsExpanded)
```

AST · строки 3331–3337

```
3333 Если (TreeWidget.IsValid() && InNodeToChange.IsValid())
3335   Вызывает TreeWidget->SetItemExpansion(InNodeToChange, bIsExpanded)
```

<a id="sym-1107729"></a>

## SSubobjectEditor::SetItemExpansionRecursive

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3339 · function

```
void SSubobjectEditor::SetItemExpansionRecursive(FSubobjectEditorTreeNodePtrType Model,bool bInExpansionState)
```

AST · строки 3339–3349

```
3341 Вызывает SetNodeExpansionState(Model, bInExpansionState)
3342 Перебор — for (const FSubobjectEditorTreeNodePtrType& Child : Model->GetChildren())
3344   Если (Child.IsValid())
3346     Вызывает SetItemExpansionRecursive(Child, bInExpansionState)
```

<a id="sym-1107730"></a>

## SSubobjectEditor::DumpTree

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3351 · function

```
void SSubobjectEditor::DumpTree()
```

AST · строки 3351–3387

```
3378 Вызывает UE_LOGF(LogSubobjectEditor, Log, "---------------------")
3379 Вызывает UE_LOGF(LogSubobjectEditor, Log, " STreeView NODE DUMP")
3380 Вызывает UE_LOGF(LogSubobjectEditor, Log, "---------------------")
```

<a id="sym-1107731"></a>

## SSubobjectEditor::IsEditingAllowed

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3389 · function

```
bool SSubobjectEditor::IsEditingAllowed() const
```

AST · строки 3389–3392

```
3391 Возвращает AllowEditing.Get() && nullptr == GEditor->PlayWorld
```

<a id="sym-1107732"></a>

## SSubobjectEditor::GetToolButtonsBox

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3394 · function

```
TSharedPtr<SWidget> SSubobjectEditor::GetToolButtonsBox() const
```

AST · строки 3394–3397

```
3396 Возвращает ButtonBox
```

<a id="sym-1107733"></a>

## SSubobjectEditor::RegisterContextMenu

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3399 · function

```
void SSubobjectEditor::RegisterContextMenu()
```

AST · строки 3399–3414

```
3401 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
3402 Если (!ToolMenus->IsMenuRegistered(SubobjectTree_ContextMenuName))
3404   Объявляет — UToolMenu* Menu = ToolMenus->RegisterMenu(SubobjectTree_ContextMenuName);
3405   Вызывает Menu->AddDynamicSection("SCSEditorDynamic", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { USubobjectEditorMenuContext* ContextObject = InMenu->FindContext<USubobjectEditorMenuContext>(); if (ContextObject && ContextObject->SubobjectEditor.IsValid()) { ContextObject->SubobjectEditor.Pin()->PopulateContextMenu(InMenu); } }))
```

<a id="sym-1107734"></a>

## SSubobjectEditor::RegisterContextMenu::__anonb815d6480802

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3406 · function

```
SSubobjectEditor::RegisterContextMenu::__anonb815d6480802(UToolMenu* InMenu)
```

Лямбда AST · строки 3406–3412

```
3405 Захват лямбды — []
3407 Объявляет — USubobjectEditorMenuContext* ContextObject = InMenu->FindContext<USubobjectEditorMenuContext>();
3408 Если (ContextObject && ContextObject->SubobjectEditor.IsValid())
3410   Вызывает ContextObject->SubobjectEditor.Pin()->PopulateContextMenu(InMenu)
```

<a id="sym-1107735"></a>

## SSubobjectEditor::CreateContextMenu

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3416 · function

```
TSharedPtr<SWidget> SSubobjectEditor::CreateContextMenu()
```

AST · строки 3416–3429

```
3418 Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedItems = TreeWidget->GetSelectedItems();
3420 Если (SelectedItems.Num() > 0 || CanPasteNodes())
3422   Вызывает RegisterContextMenu()
3423   Объявляет — USubobjectEditorMenuContext* ContextObject = NewObject<USubobjectEditorMenuContext>();
3424   Записывает в ContextObject->SubobjectEditor значение SharedThis(this)
3425   Объявляет — FToolMenuContext ToolMenuContext(CommandList, TSharedPtr<FExtender>(), ContextObject);
3426   Возвращает UToolMenus::Get()->GenerateWidget(SubobjectTree_ContextMenuName, ToolMenuContext)
3428 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1107736"></a>

## SSubobjectEditor::PopulateContextMenu

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3431 · function

```
void SSubobjectEditor::PopulateContextMenu(UToolMenu * Menu)
```

AST · строки 3431–3506

```
3433 Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedItems = TreeWidget->GetSelectedItems();
3435 Если (SelectedItems.Num() > 0 || CanPasteNodes())
3437   Объявляет — bool bOnlyShowPasteOption = false;
3439   Если (SelectedItems.Num() > 0)
3441     Объявляет — FSubobjectData* SelectedData = SelectedItems[0]->GetDataSource();
3442     Объявляет — const AActor* SelectedActor = SelectedData->GetObject<AActor>();
3443     Если (SelectedItems.Num() == 1 && SelectedActor)
3445       Если (SelectedData->IsChildActor())
3448         Вызывает SubobjectEditorUtils::FillChildActorContextMenuOptions(Menu, SelectedItems[0])
3450       Иначе
3452         Записывает в bOnlyShowPasteOption значение true
3455     Иначе
3457       Перебор — for (const FSubobjectEditorTreeNodePtrType& SelectedNode : SelectedItems)
3459         Если (!SelectedNode->IsComponentNode())
3461           Записывает в bOnlyShowPasteOption значение true
3462           Выходит из ближайшего цикла или switch — break;
3466       Если (!bOnlyShowPasteOption)
3468         Объявляет — bool bIsChildActorSubtreeNodeSelected = false;
3470         Объявляет — TArray<UActorComponent*> SelectedComponents;
3471         Перебор — for(const FSubobjectEditorTreeNodePtrType& SelectedNodePtr : SelectedItems)
3473           Вызывает check(SelectedNodePtr->IsValid())
3475           Объявляет — const UActorComponent* ComponentTemplate = SelectedNodePtr->GetComponentTemplate();
3476           Если (ComponentTemplate)
3479             Вызывает SelectedComponents.Add(const_cast<UActorComponent*>(ComponentTemplate))
3483           Если (!bIsChildActorSubtreeNodeSelected)
3485             Записывает в bIsChildActorSubtreeNodeSelected значение SelectedNodePtr->IsChildSubtreeNode()
3489         Вызывает PopulateContextMenuImpl(Menu, SelectedItems, bIsChildActorSubtreeNodeSelected)
3493   Иначе
3495     Записывает в bOnlyShowPasteOption значение true
3498   Если (bOnlyShowPasteOption)
3500     Объявляет — FToolMenuSection& Section = Menu->AddSection("PasteComponent", LOCTEXT("EditComponentHeading", "Edit"));
3502     Вызывает Section.AddMenuEntry(FGenericCommands::Get().Paste)
```

<a id="sym-1107737"></a>

## SSubobjectEditor::GetSelectedItemsForContextMenu

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3508 · function

```
void SSubobjectEditor::GetSelectedItemsForContextMenu(TArray<FComponentEventConstructionData> & OutSelectedItems) const
```

AST · строки 3508–3569

```
3510 Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedTreeItems = TreeWidget->GetSelectedItems();
3511 Цикл — for (auto NodeIter = SelectedTreeItems.CreateConstIterator(); NodeIter; ++NodeIter)
3513   Объявляет — FComponentEventConstructionData NewItem;
3514   Объявляет — const FSubobjectEditorTreeNodePtrType& TreeNode = *NodeIter;
3515   Объявляет — const FSubobjectData* Data = TreeNode->GetDataSource();
3516   Записывает в NewItem.VariableName значение Data->GetVariableName()
3517   Объявляет — const UObject* ContextObject = GetObjectContext();
3518   Объявляет — const AActor* ContextAsActor = Cast<AActor>(ContextObject);
3519   Если (ContextObject && !ContextObject->HasAnyFlags(RF_ClassDefaultObject) && ContextAsActor)
3521     Записывает в NewItem.Component значение const_cast<UActorComponent*>(Data->FindComponentInstanceInActor(ContextAsActor))
3523   Иначе
3523     Если (const UObject* BlueprintObject = Data->GetObjectForBlueprint(GetBlueprint()))
3525       Записывает в NewItem.Component значение const_cast<UObject*>(BlueprintObject)
3527     Иначе
3527       Если (Data->GetContextData().IsValid())
3529         Объявляет — const TInstancedStruct<FSubobjectDataSubsystemContextDataBase>& ContextData = Data->GetContextData();
3530         Объявляет — const auto* AsTedsRow = ContextData.GetPtr<FSubobjectDataSubsystemContextData_TedsRow>();
3531         Объявляет — const auto* AsSingleUObject = ContextData.GetPtr<FSubobjectDataSubsystemContextData_SingleUObjectContextObject>();
3533         Если (AsTedsRow)
3535           Объявляет — using namespace UE::Editor::DataStorage;
3536           Объявляет — ICoreProvider* CoreProvider = UE::Editor::DataStorage::GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
3537           Вызывает check(CoreProvider)
3539           Объявляет — RowHandle ComponentRowHandle = AsTedsRow->GetRow();
3540           Если (const FSubobjectDataSubsystemRowReferenceCollection* Collection = CoreProvider->GetColumn<FSubobjectDataSubsystemRowReferenceCollection>(ComponentRowHandle))
3542             Перебор — for (UE::Editor::DataStorage::RowHandle Row : Collection->Rows)
3544               Объявляет — const FTypedElementUObjectColumn* UObjectColumn = CoreProvider->GetColumn<FTypedElementUObjectColumn>(Row);
3545               Если (UObjectColumn)
3547                 Объявляет — UObject* Object = UObjectColumn->Object.Get();
3548                 Объявляет — FComponentEventConstructionData& ContextItem = OutSelectedItems.AddDefaulted_GetRef();
3549                 Записывает в ContextItem.Component значение Object
3555         Иначе
3555           Если (AsSingleUObject)
3557             Если (TStrongObjectPtr<UObject> Object = AsSingleUObject->Object.Pin())
3559               Объявляет — FComponentEventConstructionData& ContextItem = OutSelectedItems.AddDefaulted_GetRef();
3560               Записывает в ContextItem.Component значение Object.Get()
3565         Переходит к следующей итерации — continue;
3567   Вызывает OutSelectedItems.Add(NewItem)
```

<a id="sym-1107738"></a>

## SSubobjectEditor::GetComponentTypeFilterToApply

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3571 · function

```
TSubclassOf<UActorComponent> SSubobjectEditor::GetComponentTypeFilterToApply() const
```

AST · строки 3571–3582

```
3573 Объявляет — UObject* ObjectContextPtr = GetObjectContext();
3574 Объявляет — TSubclassOf<UActorComponent> ComponentType = UICustomization.IsValid() ? UICustomization->GetComponentTypeFilter(MakeArrayView(&ObjectContextPtr, 1)) : nullptr;
3577 Если (!ComponentType)
3579   Записывает в ComponentType значение ComponentTypeFilter.Get()
3581 Возвращает ComponentType
```

<a id="sym-1107739"></a>

## SSubobjectEditor::RefreshFilteredState

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3584 · function

```
bool SSubobjectEditor::RefreshFilteredState(FSubobjectEditorTreeNodePtrType TreeNode,bool bRecursive)
```

AST · строки 3584–3594

```
3586 Объявляет — const UClass* FilterType = GetComponentTypeFilterToApply();
3588 Объявляет — FString FilterText = FText::TrimPrecedingAndTrailing(GetFilterText()).ToString();
3589 Объявляет — TArray<FString> FilterTerms;
3590 Вызывает FilterText.ParseIntoArray(FilterTerms, TEXT(" "), /*CullEmpty =*/true)
3592 Вызывает TreeNode->RefreshFilteredState(FilterType, FilterTerms, bRecursive)
3593 Возвращает TreeNode->IsFlaggedForFiltration()
```

<a id="sym-1107740"></a>

## SSubobjectEditor::GetFilterText

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3596 · function

```
FText SSubobjectEditor::GetFilterText() const
```

Возвращает результат FilterBox->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3596–3599

```
3598 Возвращает FilterBox->GetText()
```

<a id="sym-1107741"></a>

## SSubobjectEditor::PromoteToBlueprint

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3601 · function

```
void SSubobjectEditor::PromoteToBlueprint() const
```

AST · строки 3601–3607

```
3603 Если (AActor* ActorContext = Cast<AActor>(GetObjectContext()))
3605   Вызывает FCreateBlueprintFromActorDialog::OpenDialog(ECreateBlueprintFromActorMode::Subclass, ActorContext)
```

<a id="sym-1107742"></a>

## SSubobjectEditor::OnPromoteToBlueprintClicked

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3609 · function

```
FReply SSubobjectEditor::OnPromoteToBlueprintClicked()
```

AST · строки 3609–3613

```
3611 Вызывает PromoteToBlueprint()
3612 Возвращает FReply::Handled()
```

<a id="sym-1107743"></a>

## SSubobjectEditor::OnOpenBlueprintEditor

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3615 · function

```
void SSubobjectEditor::OnOpenBlueprintEditor(bool bForceCodeEditing) const
```

AST · строки 3615–3631

```
3617 Если (AActor* ActorInstance = Cast<AActor>(GetObjectContext()))
3619   Если (UBlueprint* Blueprint = Cast<UBlueprint>(ActorInstance->GetClass()->ClassGeneratedBy))
3621     Если (bForceCodeEditing && (Blueprint->UbergraphPages.Num() > 0))
3623       Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(Blueprint->GetLastEditedUberGraph())
3625     Иначе
3627       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Blueprint)
```

<a id="sym-1107744"></a>

## FComponentClassParentFilter::FComponentClassParentFilter

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3638 · function

```
FComponentClassParentFilter::FComponentClassParentFilter(const TSubclassOf<UActorComponent> & InComponentClass)
```

AST · строки 3638–3640

```
3638 Инициализирует — : ComponentClass(InComponentClass)
3639 Пустое тело функции.
```

<a id="sym-1107745"></a>

## FComponentClassParentFilter::IsClassAllowed

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3642 · function

```
bool FComponentClassParentFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

Возвращает результат InClass->IsChildOf с аргументами ComponentClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3642–3645

```
3644 Возвращает InClass->IsChildOf(ComponentClass)
```

<a id="sym-1107746"></a>

## FComponentClassParentFilter::IsUnloadedClassAllowed

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3647 · function

```
bool FComponentClassParentFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

Возвращает результат InUnloadedClassData->IsChildOf с аргументами ComponentClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3647–3650

```
3649 Возвращает InUnloadedClassData->IsChildOf(ComponentClass)
```

<a id="sym-1107747"></a>

## FBlueprintComponentClassParentFilter::FBlueprintComponentClassParentFilter

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3660 · function

```
FBlueprintComponentClassParentFilter::FBlueprintComponentClassParentFilter(const TSubclassOf<UActorComponent> & InComponentClass)
```

AST · строки 3660–3662

```
3661 Инициализирует — : FComponentClassParentFilter(InComponentClass)
3662 Пустое тело функции.
```

<a id="sym-1107748"></a>

## FBlueprintComponentClassParentFilter::IsClassAllowed

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3664 · function

```
bool FBlueprintComponentClassParentFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 3664–3669

```
3666 Возвращает FComponentClassParentFilter::IsClassAllowed(InInitOptions, InClass, InFilterFuncs) && FKismetEditorUtilities::CanCreateBlueprintOfClass(InClass)
```

<a id="sym-1107749"></a>

## SSubobjectEditor::SpawnCreateNewCppComponentWindow

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3672 · function

```
UClass * SSubobjectEditor::SpawnCreateNewCppComponentWindow(TSubclassOf<UActorComponent> ComponentClass)
```

AST · строки 3672–3699

```
3674 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(SharedThis(this));
3676 Объявляет — FString AddedClassName;
3677 Объявляет — auto OnCodeAddedToProject = [&AddedClassName](const FString& ClassName, const FString& ClassPath, const FString& ModuleName) { if (!ClassName.IsEmpty() && !ClassPath.IsEmpty()) { AddedClassName = FString::Printf(TEXT("/Script/%s.%s"), *ModuleName, *ClassName); } };
3686 Вызывает FGameProjectGenerationModule::Get().OpenAddCodeToProjectDialog( FAddToProjectConfig() .WindowTitle(LOCTEXT("AddNewC++Component", "Add C++ Component")) .ParentWindow(ParentWindow) .Modal() .OnAddedToProject(FOnAddedToProject::CreateLambda(OnCodeAddedToProject)) .FeatureComponentClasses() .AllowableParents(MakeShareable(new FNativeComponentClassParentFilter(ComponentClass))) .DefaultClassPrefix(TEXT("New")) )
3698 Возвращает LoadClass<UActorComponent>(nullptr, *AddedClassName, nullptr, LOAD_None, nullptr)
```

<a id="sym-1107750"></a>

## SSubobjectEditor::SpawnCreateNewCppComponentWindow::__anonb815d6480902

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3679 · function

```
SSubobjectEditor::SpawnCreateNewCppComponentWindow::__anonb815d6480902(const FString& ClassName, const FString& ClassPath, const FString& ModuleName)
```

Лямбда AST · строки 3679–3684

```
3677 Захват лямбды — [&AddedClassName]
3680 Если (!ClassName.IsEmpty() && !ClassPath.IsEmpty())
3682   Записывает в AddedClassName значение FString::Printf(TEXT("/Script/%s.%s"), *ModuleName, *ClassName)
```

<a id="sym-1107751"></a>

## SSubobjectEditor::SpawnCreateNewBPComponentWindow

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3701 · function

```
UClass * SSubobjectEditor::SpawnCreateNewBPComponentWindow(TSubclassOf<UActorComponent> ComponentClass)
```

AST · строки 3701–3738

```
3703 Объявляет — UClass* NewClass = nullptr;
3705 Объявляет — auto OnAddedToProject = [&](const FString& ClassName, const FString& PackagePath, const FString& ModuleName) { if (!ClassName.IsEmpty() && !PackagePath.IsEmpty()) { if (UPackage* Package = FindPackage(nullptr, *PackagePath)) { if (UBlueprint* NewBP = FindObjectFast<UBlueprint>(Package, *ClassName)) { NewClass = NewBP->GeneratedClass; TArray<UObject*> Objects; Objects.Emplace(NewBP); GEditor->SyncBrowserToObjects(Objects); // Open the editor for the new blueprint GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewBP); } } } };
3726 Вызывает FGameProjectGenerationModule::Get().OpenAddBlueprintToProjectDialog( FAddToProjectConfig() .WindowTitle(LOCTEXT("AddNewBlueprintComponent", "Add Blueprint Component")) .ParentWindow(FSlateApplication::Get().FindWidgetWindow(SharedThis(this))) .Modal() .AllowableParents(MakeShareable(new FBlueprintComponentClassParentFilter(ComponentClass))) .FeatureComponentClasses() .OnAddedToProject(FOnAddedToProject::CreateLambda(OnAddedToProject)) .DefaultClassPrefix(TEXT("New")) )
3737 Возвращает NewClass
```

<a id="sym-1107752"></a>

## SSubobjectEditor::SpawnCreateNewBPComponentWindow::__anonb815d6480a02

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3706 · function

```
SSubobjectEditor::SpawnCreateNewBPComponentWindow::__anonb815d6480a02(const FString& ClassName, const FString& PackagePath, const FString& ModuleName)
```

Лямбда AST · строки 3706–3724

```
3705 Захват лямбды — [&]
3707 Если (!ClassName.IsEmpty() && !PackagePath.IsEmpty())
3709   Если (UPackage* Package = FindPackage(nullptr, *PackagePath))
3711     Если (UBlueprint* NewBP = FindObjectFast<UBlueprint>(Package, *ClassName))
3713       Записывает в NewClass значение NewBP->GeneratedClass
3715       Объявляет — TArray<UObject*> Objects;
3716       Вызывает Objects.Emplace(NewBP)
3717       Вызывает GEditor->SyncBrowserToObjects(Objects)
3720       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewBP)
```

<a id="sym-1107753"></a>

## SSubobjectEditor::PerformComboAddClass

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3740 · function

```
FSubobjectDataHandle SSubobjectEditor::PerformComboAddClass(TSubclassOf<UActorComponent> ComponentClass,EComponentCreateAction::Type ComponentCreateAction,UObject * AssetOverride)
```

AST · строки 3740–3859

```
3742 Объявляет — FSubobjectDataHandle NewComponentHandle = FSubobjectDataHandle::InvalidHandle;
3745 Объявляет — UClass* NewClass = ComponentClass;
3748 Если (ComponentCreateAction == EComponentCreateAction::CreateNewCPPClass)
3750   Записывает в NewClass значение SpawnCreateNewCppComponentWindow(ComponentClass)
3752 Иначе
3752   Если (ComponentCreateAction == EComponentCreateAction::CreateNewBlueprintClass)
3754     Записывает в NewClass значение SpawnCreateNewBPComponentWindow(ComponentClass)
3757 Объявляет — USubobjectDataSubsystem* SubobjectSystem = USubobjectDataSubsystem::Get();
3759 Если (NewClass && SubobjectSystem)
3761   Объявляет — TUniquePtr<FScopedTransaction> AddTransaction = MakeUnique<FScopedTransaction>(LOCTEXT("AddComponent", "Add Component"));
3763   Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
3764   Объявляет — USelection* Selection = GEditor->GetSelectedObjects();
3766   Объявляет — bool bAddedComponent = false;
3767   Объявляет — FText OutFailReason;
3774   Если (Selection->Num() > 0 && !AssetOverride && NewClass != USceneComponent::StaticClass())
3776     Цикл — for (FSelectionIterator ObjectIter(*Selection); ObjectIter; ++ObjectIter)
3778       Объявляет — UObject* Object = *ObjectIter;
3779       Объявляет — UClass* Class = Object->GetClass();
3781       Объявляет — TArray<TSubclassOf<UActorComponent>> ComponentClasses = FComponentAssetBrokerage::GetComponentsForAsset(Object);
3784       Цикл — for (int32 ComponentIndex = 0; ComponentIndex < ComponentClasses.Num(); ComponentIndex++)
3786         Если (ComponentClasses[ComponentIndex]->IsChildOf(NewClass))
3788           Объявляет — const TArray<FSubobjectDataHandle>& SelectedHandles = GetSelectedHandles();
3789           Объявляет — const FSubobjectDataHandle& ParentHandle = SelectedHandles.Num() > 0 ? SelectedHandles[0] : CachedRootHandle;
3790           Вызывает ensureMsgf(ParentHandle.IsValid(), TEXT("Attempting to add a component from an invalid selection!"))
3792           Записывает в NewComponentHandle значение AddNewSubobject(ParentHandle, NewClass, Object, OutFailReason, MoveTemp(AddTransaction))
3793           Записывает в bAddedComponent значение true
3794           Выходит из ближайшего цикла или switch — break;
3800   Если (!bAddedComponent)
3803     Объявляет — FSubobjectDataHandle ParentHandle = SubobjectSystem->FindHandleForObject(CachedRootHandle, AssetOverride);
3805     Если (!ParentHandle.IsValid())
3808       Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedTreeNodes = TreeWidget->GetSelectedItems();
3809       Если (SelectedTreeNodes.Num() > 0)
3811         Записывает в ParentHandle значение SelectedTreeNodes[0]->GetDataHandle()
3814       Иначе
3816         Записывает в ParentHandle значение RootNodes.Num() > 0 ? RootNodes[0]->GetDataHandle() : FSubobjectDataHandle::InvalidHandle
3822     Если (ParentHandle.IsValid())
3824       Записывает в NewComponentHandle значение AddNewSubobject(ParentHandle, NewClass, AssetOverride, OutFailReason, MoveTemp(AddTransaction))
3829   Если (!NewComponentHandle.IsValid())
3831     Если (OutFailReason.IsEmpty())
3833       Записывает в OutFailReason значение LOCTEXT("AddComponentFailed_Generic", "Failed to add component!")
3836     Объявляет — FNotificationInfo Info(OutFailReason);
3837     Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("Icons.Error"))
3838     Записывает в Info.bFireAndForget значение true
3839     Записывает в Info.bUseSuccessFailIcons значение false
3840     Записывает в Info.ExpireDuration значение 5.0f
3842     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
3844   Иначе
3846     Вызывает UpdateTree()
3849     Объявляет — FSubobjectEditorTreeNodePtrType NewNode = FindSlateNodeForHandle(NewComponentHandle);
3850     Если (NewNode != nullptr)
3852       Вызывает TreeWidget->SetSelection(NewNode)
3853       Вызывает OnRenameComponent(MoveTemp(AddTransaction))
3858 Возвращает NewComponentHandle
```

<a id="sym-1107754"></a>

## SSubobjectEditor::GetPromoteToBlueprintButtonVisibility

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3861 · function

```
EVisibility SSubobjectEditor::GetPromoteToBlueprintButtonVisibility() const
```

AST · строки 3861–3869

```
3863 Объявляет — UObject* ObjectContextPtr = GetObjectContext();
3864 Возвращает (UICustomization.IsValid() && UICustomization->HideBlueprintButtons(MakeArrayView(&ObjectContextPtr, 1))) || (ShowInlineSearchWithButtons()) || (GetBlueprint() != nullptr) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1107755"></a>

## SSubobjectEditor::GetEditBlueprintButtonVisibility

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3871 · function

```
EVisibility SSubobjectEditor::GetEditBlueprintButtonVisibility() const
```

AST · строки 3871–3879

```
3873 Объявляет — UObject* ObjectContextPtr = GetObjectContext();
3874 Возвращает (UICustomization.IsValid() && UICustomization->HideBlueprintButtons(MakeArrayView(&ObjectContextPtr, 1))) || (ShowInlineSearchWithButtons()) || (GetBlueprint() == nullptr) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1107756"></a>

## SSubobjectEditor::GetComponentClassComboButtonVisibility

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3881 · function

```
EVisibility SSubobjectEditor::GetComponentClassComboButtonVisibility() const
```

AST · строки 3881–3887

```
3883 Объявляет — UObject* ObjectContextPtr = GetObjectContext();
3884 Возвращает (HideComponentClassCombo.Get() || (UICustomization.IsValid() && UICustomization->HideAddComponentButton(MakeArrayView(&ObjectContextPtr, 1)))) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1107757"></a>

## SSubobjectEditor::Utils::PopulateHandlesArray

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3889 · function

```
void SSubobjectEditor::Utils::PopulateHandlesArray(const TArray<FSubobjectEditorTreeNodePtrType> & SlateNodePtrs,TArray<FSubobjectDataHandle> & OutHandles)
```

Границы Ctags · строки 3889–3895

```
3891 Перебор — for(const FSubobjectEditorTreeNodePtrType& DroppedNodePtr : SlateNodePtrs)
3893   Вызывает OutHandles.Add(DroppedNodePtr->GetDataHandle())
```

<a id="sym-1107758"></a>

## SSubobjectEditor::ForEachNode

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3897 · function

```
void SSubobjectEditor::ForEachNode(TFunctionRef<void (FSubobjectEditorTreeNode & Data)> Ftor)
```

AST · строки 3897–3903

```
3899 Перебор — for(const TSharedPtr<class FSubobjectEditorTreeNode>& Node : RootNodes)
3901   Вызывает Node->ForEachNodeImpl(Ftor)
```

<a id="sym-1107759"></a>

## SSubobjectEditor::RefreshComponentTypesList

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3905 · function

```
void SSubobjectEditor::RefreshComponentTypesList()
```

AST · строки 3905–3911

```
3907 Если (ComponentClassCombo.IsValid())
3909   Вызывает ComponentClassCombo->UpdateComponentClassList()
```

<a id="sym-1107760"></a>

## USubobjectEditorMenuContext::GetSelectedObjects

Source/Editor/SubobjectEditor/Private/SSubobjectEditor.cpp, строка 3913 · function

```
TArray<UObject * > USubobjectEditorMenuContext::GetSelectedObjects() const
```

AST · строки 3913–3930

```
3915 Объявляет — TArray<UObject*> Result;
3916 Если (TSharedPtr<SSubobjectEditor> Pinned = SubobjectEditor.Pin())
3918   Объявляет — TArray<FComponentEventConstructionData> SelectedItems;
3919   Вызывает Pinned->GetSelectedItemsForContextMenu(SelectedItems)
3920   Перебор — for (FComponentEventConstructionData& SelectedItemConstructionData : SelectedItems)
3922     Если (UObject* SelectedObject = SelectedItemConstructionData.Component.Get())
3924       Вызывает Result.Add(SelectedObject)
3929 Возвращает Result
```

<a id="sym-1107761"></a>

## SSubobjectInstanceEditor::Construct

Source/Editor/SubobjectEditor/Private/SSubobjectInstanceEditor.cpp, строка 39 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SSubobjectInstanceEditor::Construct(const FArguments & InArgs)
```

AST · строки 39–229

```
41 Записывает в ObjectContext значение InArgs._ObjectContext
42 Записывает в OnSelectionUpdated значение InArgs._OnSelectionUpdated
43 Записывает в OnItemDoubleClicked значение InArgs._OnItemDoubleClicked
44 Записывает в AllowEditing значение InArgs._AllowEditing
45 Записывает в bAllowTreeUpdates значение true
46 Записывает в UICustomization значение InArgs._SCSEditorUICustomization
48 Вызывает InitScopeRow(TEXT("Instance Subobject Editor"))
50 Вызывает CreateCommandList()
53 Объявляет — FSlateBrush const* MobilityHeaderBrush = FAppStyle::GetBrush(TEXT("ClassIcon.ComponentMobilityHeaderIcon"));
55 Вызывает ConstructTreeWidget()
58 Объявляет — const bool bInlineSearchBarWithButtons = ShowInlineSearchWithButtons();
60 Объявляет — TSharedPtr<SWidget> Contents;
62 Объявляет — TSharedPtr<SVerticalBox> HeaderBox;
63 Объявляет — TSharedPtr<SWidget> SearchBar = SAssignNew(FilterBox, SSearchBox) .HintText(!bInlineSearchBarWithButtons ? LOCTEXT("SearchComponentsHint", "Search Components") : LOCTEXT("SearchHint", "Search")) .OnTextChanged(this, &SSubobjectInstanceEditor::OnFilterTextChanged) .Visibility(this, &SSubobjectInstanceEditor::GetComponentsFilterBoxVisibility);
68 Объявляет — FMenuBuilder EditBlueprintMenuBuilder = CreateMenuBuilder();
71 Объявляет — USubobjectEditorExtensionContext* ExtensionContext = NewObject<USubobjectEditorExtensionContext>();
72 Записывает в ExtensionContext->SubobjectEditor значение SharedThis(this)
73 Вызывает ExtensionContext->AddToRoot()
75 Записывает в ButtonBox значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() [ SNew(SComponentClassCombo) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Actor.AddComponent"))) .Visibility(this, &SSubobjectInstanceEditor::GetComponentClassComboButtonVisibility) .OnSubobjectClassSelected(this, &SSubobjectInstanceEditor::PerformComboAddClass) .ToolTipText(LOCTEXT("AddComponent_Tooltip", "Adds a new component to this actor")) .IsEnabled(true) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(ExtensionPanel, SExtensionPanel) .ExtensionPanelID("SCSEditor.NextToAddComponentButton") .ExtensionContext(ExtensionContext) ] // horizontal slot index #2 => reserved for BP-editor search bar (see 'ButtonBox' and 'SearchBarHorizontalSlotIndex' usage below) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "DetailsView.NameAreaButton") .ContentPadding(0) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Actor.ConvertToBlueprint"))) .Visibility(this, &SSubobjectInstanceEditor::GetPromoteToBlueprintButtonVisibility) .OnClicked(this, &SSubobjectInstanceEditor::OnPromoteToBlueprintClicked) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("PromoteToBluerprintTooltip", "Converts this actor into a reusable Blueprint Class that can have script behavior" ), nullptr, TEXT("Shared/LevelEditor"), TEXT("ConvertToBlueprint"))) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Blueprints")) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "DetailsView.NameAreaComboButton") .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ContentPadding(FMargin(0, 2, 0, 1)) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Actor.EditBlueprint"))) .Visibility(this, &SSubobjectInstanceEditor::GetEditBlueprintButtonVisibility) .ToolTipText(LOCTEXT("EditActorBlueprint_Tooltip", "Edit the Blueprint for this Actor")) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Blueprints")) ] .MenuContent() [ EditBlueprintMenuBuilder.MakeWidget() ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4, 0, 0, 0) .AutoWidth() [ FEditorClassUtils::GetDynamicDocumentationLinkWidget(TAttribute<const UClass*>::CreateLambda([this]() { UObject* Obj = GetObjectContext(); return Obj != nullptr ? Obj->GetClass() : nullptr; })) ]
155 Записывает в Contents значение SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) .Padding(4.f, 0, 4.f, 4.f) [ SAssignNew(HeaderBox, SVerticalBox) ] + SVerticalBox::Slot() [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("SCSEditor.Background")) .Padding(4.f) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("ComponentsPanel"))) .Visibility(this, &SSubobjectInstanceEditor::GetComponentsTreeVisibility) [ TreeWidget.ToSharedRef() ] ] + SOverlay::Slot() [ SAssignNew(TreeViewOverlay, SBox) .Visibility_Lambda([this]() { const bool bTreeIsVisible = GetComponentsTreeVisibility() == EVisibility::Visible; const bool bSupportsOverlay = UICustomization && UICustomization->SupportsTreeViewOverlay(*this); if (bTreeIsVisible && bSupportsOverlay) { // TODO: Could add more criteria like whether the thing we're dragging can actually be dropped here const bool bIsDragging = FSlateApplication::Get().IsDragDropping(); return bIsDragging ? EVisibility::Visible : EVisibility::HitTestInvisible; } return EVisibility::Collapsed; }) .Content() [ UICustomization ? UICustomization->ConstructTreeViewOverlay(SharedThis(this)) : SNullWidget::NullWidget ] ] ]
204 Если (bInlineSearchBarWithButtons)
206   Операция — ButtonBox->AddSlot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(3.0f, 3.0f) [ SearchBar.ToSharedRef() ]
214   Операция — HeaderBox->AddSlot() .VAlign(VAlign_Center) .AutoHeight() [ ButtonBox.ToSharedRef() ]
222 Операция — this->ChildSlot [ Contents.ToSharedRef() ]
228 Вызывает UpdateTree()
```

<a id="sym-1107762"></a>

## SSubobjectInstanceEditor::Construct::__anon1775883d0102

Source/Editor/SubobjectEditor/Private/SSubobjectInstanceEditor.cpp, строка 149 · function

```
SSubobjectInstanceEditor::Construct::__anon1775883d0102()
```

Лямбда AST · строки 149–152

```
148 Захват лямбды — [this]
150 Объявляет — UObject* Obj = GetObjectContext();
151 Возвращает Obj != nullptr ? Obj->GetClass() : nullptr
```

<a id="sym-1107763"></a>

## SSubobjectInstanceEditor::Construct::__anon1775883d0202

Source/Editor/SubobjectEditor/Private/SSubobjectInstanceEditor.cpp, строка 182 · function

```
SSubobjectInstanceEditor::Construct::__anon1775883d0202()
```

Лямбда AST · строки 182–194

```
181 Захват лямбды — [this]
183 Объявляет — const bool bTreeIsVisible = GetComponentsTreeVisibility() == EVisibility::Visible;
184 Объявляет — const bool bSupportsOverlay = UICustomization && UICustomization->SupportsTreeViewOverlay(*this);
186 Если (bTreeIsVisible && bSupportsOverlay)
189   Объявляет — const bool bIsDragging = FSlateApplication::Get().IsDragDropping();
190   Возвращает bIsDragging ? EVisibility::Visible : EVisibility::HitTestInvisible
193 Возвращает EVisibility::Collapsed
```

<a id="sym-1107764"></a>

## SSubobjectInstanceEditor::UpdateTree

Source/Editor/SubobjectEditor/Private/SSubobjectInstanceEditor.cpp, строка 232 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SSubobjectInstanceEditor::UpdateTree(bool bRegenerateTreeNodes)
```

AST · строки 232–243

```
234 Вызывает SSubobjectEditor::UpdateTree(bRegenerateTreeNodes)
236 Если (TreeViewOverlay.IsValid())
238   Если (UICustomization && UICustomization->SupportsTreeViewOverlay(*this))
240     Вызывает TreeViewOverlay->SetContent(UICustomization->ConstructTreeViewOverlay(SharedThis(this)))
```

<a id="sym-1107765"></a>

## SSubobjectInstanceEditor::OnDeleteNodes

Source/Editor/SubobjectEditor/Private/SSubobjectInstanceEditor.cpp, строка 246 · function

```
void SSubobjectInstanceEditor::OnDeleteNodes()
```

AST · строки 246–291

```
248 Объявляет — const FScopedTransaction Transaction( LOCTEXT("RemoveComponents", "Remove Components") );
251 Вызывает GUnrealEd->ComponentVisManager.ClearActiveComponentVis()
254 Объявляет — TArray<FSubobjectDataHandle> HandlesToDelete;
255 Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = GetSelectedNodes();
256 Перебор — for(const FSubobjectEditorTreeNodePtrType& Node : SelectedNodes)
258   Вызывает check(Node->IsValid())
259   Объявляет — const FSubobjectData* Data = Node->GetDataSource();
260   Если (Data && Data->IsComponent())
262     Вызывает HandlesToDelete.Add(Data->GetHandle())
266 Если (USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get())
268   Объявляет — FSubobjectDataHandle HandleToSelect;
269   Объявляет — int32 NumDeleted = System->DeleteSubobjects(RootNodes[0]->GetDataHandle(), HandlesToDelete, HandleToSelect);
271   Если (NumDeleted > 0)
273     Объявляет — FSubobjectEditorTreeNodePtrType NodeToSelect = HandleToSelect.IsValid() ? FindSlateNodeForHandle(HandleToSelect) : GetSceneRootNode();
274     Если (NodeToSelect.IsValid())
276       Вызывает TreeWidget->SetSelection(NodeToSelect)
280     Иначе
280       Если (!RootNodes.IsEmpty())
282         Вызывает TreeWidget->SetSelection(RootNodes[0])
285     Вызывает UpdateTree()
288     Вызывает UpdateSelectionFromNodes(TreeWidget->GetSelectedItems())
```

<a id="sym-1107766"></a>

## SSubobjectInstanceEditor::CopySelectedNodes

Source/Editor/SubobjectEditor/Private/SSubobjectInstanceEditor.cpp, строка 293 · function

```
void SSubobjectInstanceEditor::CopySelectedNodes()
```

AST · строки 293–300

```
295 Объявляет — TArray<FSubobjectDataHandle> SelectedHandles = GetSelectedHandles();
296 Если (USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get())
298   Возвращает System->CopySubobjects(SelectedHandles, /* BpContext = */ nullptr)
```

<a id="sym-1107767"></a>

## SSubobjectInstanceEditor::OnDuplicateComponent

Source/Editor/SubobjectEditor/Private/SSubobjectInstanceEditor.cpp, строка 302 · function

```
void SSubobjectInstanceEditor::OnDuplicateComponent()
```

AST · строки 302–377

```
304 Объявляет — TArray<FSubobjectDataHandle> SelectedNodes = GetSelectedHandles();
305 Если (SelectedNodes.Num() <= 0)
307   Завершает вызов без значения
310 Объявляет — USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get();
311 Если (!System)
313   Завершает вызов без значения
316 Объявляет — bool ClearedFocus = false;
319 Если (const TSharedPtr<SWidget> FocusedWidget = FSlateApplication::Get().GetKeyboardFocusedWidget())
321   Если (ShouldClearFocusOnDuplicate(FocusedWidget))
326     Вызывает FSlateApplication::Get().ClearKeyboardFocus()
328     Записывает в ClearedFocus значение true
332 Объявляет — TUniquePtr<FScopedTransaction> Transaction = MakeUnique<FScopedTransaction>(SelectedNodes.Num() > 1 ? LOCTEXT("DuplicateComponents", "Duplicate Components") : LOCTEXT("DuplicateComponent", "Duplicate Component"));
334 Объявляет — TArray<FSubobjectDataHandle> DuplicatedHandles;
335 Вызывает System->DuplicateSubobjects(GetObjectContextHandle(), SelectedNodes, /* BpContext = */ nullptr, DuplicatedHandles)
336 Вызывает UpdateTree()
339 Если (DuplicatedHandles.Num() <= 0)
341   Завершает вызов без значения
344 Вызывает ClearSelection()
346 Объявляет — FSubobjectEditorTreeNodePtrType FirstNode = nullptr;
349 Перебор — for (const FSubobjectDataHandle& DataHandle : DuplicatedHandles)
351   Если (const FSubobjectEditorTreeNodePtrType NewNode = FindSlateNodeForHandle(DataHandle))
353     Если (!FirstNode)
355       Записывает в FirstNode значение NewNode
358     Вызывает SelectNode(NewNode, true)
363 Если (DuplicatedHandles.Num() == 1)
365   Вызывает OnRenameComponent(MoveTemp(Transaction))
368 Иначе
368   Если (FirstNode)
370     Вызывает TreeWidget->RequestScrollIntoView(FirstNode)
371     Если (ClearedFocus)
374       Вызывает FSlateApplication::Get().SetKeyboardFocus(TreeWidget, EFocusCause::SetDirectly)
```

<a id="sym-1107768"></a>

## SSubobjectInstanceEditor::PasteNodes

Source/Editor/SubobjectEditor/Private/SSubobjectInstanceEditor.cpp, строка 379 · function

```
void SSubobjectInstanceEditor::PasteNodes()
```

AST · строки 379–414

```
381 Если (USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get())
383   Объявляет — TArray<FSubobjectDataHandle> OutHandles;
384   Объявляет — TArray<FSubobjectDataHandle> HandlesToPasteOnto = GetSelectedHandles();
385   Если (HandlesToPasteOnto.IsEmpty())
387     Если (FSubobjectEditorTreeNodePtrType RootPtr = GetSceneRootNode())
389       Если (RootPtr.IsValid())
391         Вызывает HandlesToPasteOnto.Emplace(RootPtr->GetDataHandle())
396   Вызывает System->PasteSubobjects(GetObjectContextHandle(), HandlesToPasteOnto, nullptr, OutHandles)
398   Если (OutHandles.Num() > 0)
401     Вызывает TreeWidget->ClearSelection()
402     Вызывает UpdateTree()
404     Перебор — for(const FSubobjectDataHandle& Handle : OutHandles)
406       Если (FSubobjectEditorTreeNodePtrType SlateNode = FindSlateNodeForHandle(Handle))
408         Вызывает TreeWidget->RequestScrollIntoView(SlateNode)
409         Вызывает TreeWidget->SetItemSelection(SlateNode, true)
```

<a id="sym-1107769"></a>

## SSubobjectInstanceEditor::OnAttachToDropAction

Source/Editor/SubobjectEditor/Private/SSubobjectInstanceEditor.cpp, строка 416 · function

```
void SSubobjectInstanceEditor::OnAttachToDropAction(FSubobjectEditorTreeNodePtrType DroppedOn,const TArray<FSubobjectEditorTreeNodePtrType> & DroppedNodePtrs)
```

AST · строки 416–438

```
419 Вызывает check(DroppedOn.IsValid())
420 Вызывает check(DroppedNodePtrs.Num() > 0)
422 Объявляет — USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get();
423 Вызывает check(System)
425 Объявляет — const FScopedTransaction TransactionContext(DroppedNodePtrs.Num() > 1 ? LOCTEXT("AttachComponents", "Attach Components") : LOCTEXT("AttachComponent", "Attach Component"));
427 Объявляет — TArray<FSubobjectDataHandle> HandlesToMove;
428 Вызывает Utils::PopulateHandlesArray(DroppedNodePtrs, HandlesToMove)
430 Объявляет — FReparentSubobjectParams Params;
431 Записывает в Params.NewParentHandle значение DroppedOn->GetDataHandle()
432 Вызывает System->ReparentSubobjects(Params, HandlesToMove)
434 Вызывает check(TreeWidget.IsValid())
435 Вызывает TreeWidget->SetItemExpansion(DroppedOn, true)
437 Вызывает PostDragDropAction(true)
```

<a id="sym-1107770"></a>

## SSubobjectInstanceEditor::OnDetachFromDropAction

Source/Editor/SubobjectEditor/Private/SSubobjectInstanceEditor.cpp, строка 440 · function

```
void SSubobjectInstanceEditor::OnDetachFromDropAction(const TArray<FSubobjectEditorTreeNodePtrType> & DroppedNodePtrs)
```

AST · строки 440–462

```
442 Вызывает check(DroppedNodePtrs.Num() > 0)
444 Объявляет — const FScopedTransaction TransactionContext(DroppedNodePtrs.Num() > 1 ? LOCTEXT("DetachComponents", "Detach Components") : LOCTEXT("DetachComponent", "Detach Component"));
446 Объявляет — TArray<FSubobjectDataHandle> HandlesToMove;
447 Вызывает Utils::PopulateHandlesArray(DroppedNodePtrs, HandlesToMove)
450 Объявляет — FSubobjectEditorTreeNodePtrType SceneRootNodePtr = GetSceneRootNode();
451 Вызывает check(SceneRootNodePtr.IsValid())
454 Если (USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get())
456   Объявляет — FReparentSubobjectParams Params;
457   Записывает в Params.NewParentHandle значение SceneRootNodePtr->GetDataHandle()
458   Вызывает System->ReparentSubobjects(Params, HandlesToMove)
461 Вызывает PostDragDropAction(true)
```

<a id="sym-1107771"></a>

## SSubobjectInstanceEditor::OnMakeNewRootDropAction

Source/Editor/SubobjectEditor/Private/SSubobjectInstanceEditor.cpp, строка 464 · function

```
void SSubobjectInstanceEditor::OnMakeNewRootDropAction(FSubobjectEditorTreeNodePtrType DroppedNodePtr)
```

AST · строки 464–479

```
467 Объявляет — FSubobjectEditorTreeNodePtrType SceneRootNodePtr = GetSceneRootNode();
470 Объявляет — const FScopedTransaction TransactionContext(LOCTEXT("MakeNewSceneRoot", "Make New Scene Root"));
472 Объявляет — USubobjectDataSubsystem* Subsystem = USubobjectDataSubsystem::Get();
473 Объявляет — const bool bSuccess = Subsystem->MakeNewSceneRoot( GetObjectContextHandle(), DroppedNodePtr->GetDataHandle(), nullptr);
478 Вызывает PostDragDropAction(true)
```

<a id="sym-1107772"></a>

## SSubobjectInstanceEditor::PostDragDropAction

Source/Editor/SubobjectEditor/Private/SSubobjectInstanceEditor.cpp, строка 481 · function

```
void SSubobjectInstanceEditor::PostDragDropAction(bool bRegenerateTreeNodes)
```

AST · строки 481–491

```
483 Вызывает GUnrealEd->ComponentVisManager.ClearActiveComponentVis()
485 Вызывает UpdateTree(bRegenerateTreeNodes)
487 Если (AActor* ActorInstance = Cast<AActor>(GetObjectContext()))
489   Вызывает ActorInstance->RerunConstructionScripts()
```

<a id="sym-1107773"></a>

## SSubobjectInstanceEditor::BuildSceneRootDropActionMenu

Source/Editor/SubobjectEditor/Private/SSubobjectInstanceEditor.cpp, строка 493 · function

```
TSharedPtr<SWidget> SSubobjectInstanceEditor::BuildSceneRootDropActionMenu(FSubobjectEditorTreeNodePtrType DroppedOntoNodePtr,FSubobjectEditorTreeNodePtrType DroppedNodePtr)
```

AST · строки 493–541

```
495 Объявляет — FMenuBuilder MenuBuilder(true, CommandList);
497 Объявляет — const FSubobjectData* DroppedNodeData = DroppedNodePtr->GetDataSource();
498 Объявляет — const FSubobjectData* DroppedOntoNodeData = DroppedOntoNodePtr->GetDataSource();
500 Вызывает check(DroppedNodeData)
502 Вызывает MenuBuilder.BeginSection("SceneRootNodeDropActions", LOCTEXT("SceneRootNodeDropActionContextMenu", "Drop Actions"))
504 Объявляет — const FText DroppedVariableNameText = FText::FromName( DroppedNodeData->GetVariableName() );
506 Объявляет — const FText NodeVariableNameText = FText::FromName( DroppedOntoNodeData->GetVariableName() );
508 Объявляет — bool bDroppedInSameBlueprint = true;
510 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DropActionLabel_AttachToRootNode", "Attach"), bDroppedInSameBlueprint ? FText::Format( LOCTEXT("DropActionToolTip_AttachToRootNode", "Attach {0} to {1}."), DroppedVariableNameText, NodeVariableNameText ) : FText::Format( LOCTEXT("DropActionToolTip_AttachToRootNodeFromCopy", "Copy {0} to a new variable and attach it to {1}."), DroppedVariableNameText, NodeVariableNameText ), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSubobjectEditor::OnAttachToDropAction, DroppedOntoNodePtr, DroppedNodePtr), FCanExecuteAction()))
520 Объявляет — const bool bIsDefaultSceneRoot = DroppedNodeData->IsDefaultSceneRoot();
522 Объявляет — FText NewRootNodeText = bIsDefaultSceneRoot ? FText::Format(LOCTEXT("DropActionToolTip_MakeNewRootNodeAndDelete", "Make {0} the new root. The default root will be deleted."), DroppedVariableNameText) : FText::Format(LOCTEXT("DropActionToolTip_MakeNewRootNode", "Make {0} the new root."), DroppedVariableNameText);
526 Объявляет — FText NewRootNodeFromCopyText = bIsDefaultSceneRoot ? FText::Format(LOCTEXT("DropActionToolTip_MakeNewRootNodeFromCopyAndDelete", "Copy {0} to a new variable and make it the new root. The default root will be deleted."), DroppedVariableNameText) : FText::Format(LOCTEXT("DropActionToolTip_MakeNewRootNodeFromCopy", "Copy {0} to a new variable and make it the new root."), DroppedVariableNameText);
530 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DropActionLabel_MakeNewRootNode", "Make New Root"), bDroppedInSameBlueprint ? NewRootNodeText : NewRootNodeFromCopyText, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SSubobjectEditor::OnMakeNewRootDropAction, DroppedNodePtr), FCanExecuteAction()))
538 Вызывает MenuBuilder.EndSection()
540 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1107774"></a>

## SSubobjectInstanceEditor::AddNewSubobject

Source/Editor/SubobjectEditor/Private/SSubobjectInstanceEditor.cpp, строка 543 · function

```
FSubobjectDataHandle SSubobjectInstanceEditor::AddNewSubobject(const FSubobjectDataHandle & ParentHandle,UClass * NewClass,UObject * AssetOverride,FText & OutFailReason,TUniquePtr<FScopedTransaction> InOngoingTransaction)
```

AST · строки 543–555

```
545 Объявляет — FAddNewSubobjectParams Params;
546 Записывает в Params.ParentHandle значение ParentHandle
547 Записывает в Params.NewClass значение NewClass
548 Записывает в Params.AssetOverride значение AssetOverride
550 Записывает в Params.BlueprintContext значение nullptr
551 Объявляет — USubobjectDataSubsystem* System = USubobjectDataSubsystem::Get();
552 Вызывает check(System)
554 Возвращает System->AddNewSubobject(Params,OutFailReason)
```

<a id="sym-1107775"></a>

## SSubobjectInstanceEditor::PopulateContextMenuImpl

Source/Editor/SubobjectEditor/Private/SSubobjectInstanceEditor.cpp, строка 557 · function

```
void SSubobjectInstanceEditor::PopulateContextMenuImpl(UToolMenu * InMenu,TArray<FSubobjectEditorTreeNodePtrType> & InSelectedItems,bool bIsChildActorSubtreeNodeSelected)
```

AST · строки 557–574

```
559 Объявляет — TArray<UActorComponent*> SelectedComponents;
560 Перебор — for(const FSubobjectEditorTreeNodePtrType& SelectedNodePtr : InSelectedItems)
562   Вызывает check(SelectedNodePtr->IsValid())
564   Объявляет — const UActorComponent* ComponentTemplate = SelectedNodePtr->GetComponentTemplate();
565   Если (ComponentTemplate)
568     Вызывает SelectedComponents.Add(const_cast<UActorComponent*>(ComponentTemplate))
573 Вызывает FComponentEditorUtils::FillComponentContextMenuOptions(InMenu, SelectedComponents)
```

<a id="sym-1107776"></a>

## SSubobjectInstanceEditor::CreateMenuBuilder

Source/Editor/SubobjectEditor/Private/SSubobjectInstanceEditor.cpp, строка 576 · function

```
FMenuBuilder SSubobjectInstanceEditor::CreateMenuBuilder()
```

AST · строки 576–610

```
578 Объявляет — FMenuBuilder EditBlueprintMenuBuilder = SSubobjectEditor::CreateMenuBuilder();
580 Вызывает EditBlueprintMenuBuilder.BeginSection(NAME_None, LOCTEXT("EditBlueprintMenu_InstanceHeader", "Instance modifications"))
582 Вызывает EditBlueprintMenuBuilder.AddMenuEntry ( LOCTEXT("PushChangesToBlueprint", "Apply Instance Changes to Blueprint"), TAttribute<FText>(this, &SSubobjectInstanceEditor::OnGetApplyChangesToBlueprintTooltip), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSubobjectInstanceEditor::OnApplyChangesToBlueprint)) )
590 Вызывает EditBlueprintMenuBuilder.AddMenuEntry ( LOCTEXT("ResetToDefault", "Reset Instance Changes to Blueprint Default"), TAttribute<FText>(this, &SSubobjectInstanceEditor::OnGetResetToBlueprintDefaultsTooltip), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSubobjectInstanceEditor::OnResetToBlueprintDefaults)) )
598 Вызывает EditBlueprintMenuBuilder.BeginSection(NAME_None, LOCTEXT("EditBlueprintMenu_NewHeader", "Create New"))
601 Вызывает EditBlueprintMenuBuilder.AddMenuEntry ( LOCTEXT("CreateChildBlueprint", "Create Child Blueprint Class"), LOCTEXT("CreateChildBlueprintTooltip", "Creates a Child Blueprint Class based on the current Blueprint, allowing you to create variants easily.  This replaces the current actor instance with a new one based on the new Child Blueprint Class."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSubobjectInstanceEditor::PromoteToBlueprint)) )
609 Возвращает EditBlueprintMenuBuilder
```

<a id="sym-1107777"></a>

## SSubobjectInstanceEditor::OnGetApplyChangesToBlueprintTooltip

Source/Editor/SubobjectEditor/Private/SSubobjectInstanceEditor.cpp, строка 612 · function

```
FText SSubobjectInstanceEditor::OnGetApplyChangesToBlueprintTooltip() const
```

AST · строки 612–642

```
614 Объявляет — int32 NumChangedProperties = 0;
616 Объявляет — AActor* Actor = Cast<AActor>(GetObjectContext());
617 Объявляет — UBlueprint* Blueprint = (Actor != nullptr) ? Cast<UBlueprint>(Actor->GetClass()->ClassGeneratedBy) : nullptr;
619 Если (Actor != nullptr && Blueprint != nullptr && Actor->GetClass()->ClassGeneratedBy == Blueprint)
621   Объявляет — AActor* BlueprintCDO = Actor->GetClass()->GetDefaultObject<AActor>();
622   Если (BlueprintCDO != nullptr)
624     Объявляет — const EditorUtilities::ECopyOptions::Type CopyOptions = (EditorUtilities::ECopyOptions::Type)(EditorUtilities::ECopyOptions::PreviewOnly | EditorUtilities::ECopyOptions::OnlyCopyEditOrInterpProperties | EditorUtilities::ECopyOptions::SkipInstanceOnlyProperties);
625     Обновляет NumChangedProperties операцией += с EditorUtilities::CopyActorProperties(Actor, BlueprintCDO, CopyOptions)
627   Обновляет NumChangedProperties операцией += с Actor->GetInstanceComponents().Num()
630 Если (NumChangedProperties == 0)
632   Возвращает LOCTEXT("DisabledPushToBlueprintDefaults_ToolTip", "Replaces the Blueprint's defaults with any altered property values.")
634 Иначе
634   Если (NumChangedProperties > 1)
636     Возвращает FText::Format(LOCTEXT("PushToBlueprintDefaults_ToolTip", "Click to apply {0} changed properties to the Blueprint."), FText::AsNumber(NumChangedProperties))
638   Иначе
640     Возвращает LOCTEXT("PushOneToBlueprintDefaults_ToolTip", "Click to apply 1 changed property to the Blueprint.")
```

<a id="sym-1107778"></a>

## SSubobjectInstanceEditor::OnApplyChangesToBlueprint

Source/Editor/SubobjectEditor/Private/SSubobjectInstanceEditor.cpp, строка 644 · function

```
void SSubobjectInstanceEditor::OnApplyChangesToBlueprint() const
```

AST · строки 644–689

```
646 Объявляет — AActor* Actor = Cast<AActor>(GetObjectContext());
647 Объявляет — const UBlueprint* const Blueprint = (Actor != nullptr) ? Cast<UBlueprint>(Actor->GetClass()->ClassGeneratedBy) : nullptr;
649 Если (Actor != nullptr && Blueprint != nullptr && Actor->GetClass()->ClassGeneratedBy.Get() == Blueprint)
651   Объявляет — const FString ActorLabel = Actor->GetActorLabel();
652   Объявляет — int32 NumChangedProperties = FKismetEditorUtilities::ApplyInstanceChangesToBlueprint(Actor);
655   Объявляет — FNotificationInfo NotificationInfo(FText::GetEmpty());
656   Записывает в NotificationInfo.FadeInDuration значение 1.0f
657   Записывает в NotificationInfo.FadeOutDuration значение 2.0f
658   Записывает в NotificationInfo.bUseLargeFont значение false
659   Объявляет — SNotificationItem::ECompletionState CompletionState;
660   Если (NumChangedProperties > 0)
662     Если (NumChangedProperties > 1)
664       Объявляет — FFormatNamedArguments Args;
665       Вызывает Args.Add(TEXT("BlueprintName"), FText::FromName(Blueprint->GetFName()))
666       Вызывает Args.Add(TEXT("NumChangedProperties"), NumChangedProperties)
667       Вызывает Args.Add(TEXT("ActorName"), FText::FromString(ActorLabel))
668       Записывает в NotificationInfo.Text значение FText::Format(LOCTEXT("PushToBlueprintDefaults_ApplySuccess", "Updated Blueprint {BlueprintName} ({NumChangedProperties} property changes applied from actor {ActorName})."), Args)
670     Иначе
672       Объявляет — FFormatNamedArguments Args;
673       Вызывает Args.Add(TEXT("BlueprintName"), FText::FromName(Blueprint->GetFName()))
674       Вызывает Args.Add(TEXT("ActorName"), FText::FromString(ActorLabel))
675       Записывает в NotificationInfo.Text значение FText::Format(LOCTEXT("PushOneToBlueprintDefaults_ApplySuccess", "Updated Blueprint {BlueprintName} (1 property change applied from actor {ActorName})."), Args)
677     Записывает в CompletionState значение SNotificationItem::CS_Success
679   Иначе
681     Записывает в NotificationInfo.Text значение LOCTEXT("PushToBlueprintDefaults_ApplyFailed", "No properties were copied")
682     Записывает в CompletionState значение SNotificationItem::CS_Fail
686   Объявляет — const TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo);
687   Вызывает Notification->SetCompletionState(CompletionState)
```

<a id="sym-1107779"></a>

## SSubobjectInstanceEditor::OnResetToBlueprintDefaults

Source/Editor/SubobjectEditor/Private/SSubobjectInstanceEditor.cpp, строка 691 · function

```
void SSubobjectInstanceEditor::OnResetToBlueprintDefaults()
```

AST · строки 691–750

```
693 Объявляет — int32 NumChangedProperties = 0;
695 Объявляет — AActor* Actor = Cast<AActor>(GetObjectContext());
696 Объявляет — UBlueprint* Blueprint = (Actor != nullptr) ? Cast<UBlueprint>(Actor->GetClass()->ClassGeneratedBy) : nullptr;
698 Если ((Actor != nullptr) && (Blueprint != nullptr) && (Actor->GetClass()->ClassGeneratedBy == Blueprint))
700   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ResetToBlueprintDefaults_Transaction", "Reset to Class Defaults"));
703   Объявляет — AActor* BlueprintCDO = Actor->GetClass()->GetDefaultObject<AActor>();
704   Если (BlueprintCDO != nullptr)
706     Объявляет — const EditorUtilities::ECopyOptions::Type CopyOptions = (EditorUtilities::ECopyOptions::Type)(EditorUtilities::ECopyOptions::OnlyCopyEditOrInterpProperties);
707     Записывает в NumChangedProperties значение EditorUtilities::CopyActorProperties(BlueprintCDO, Actor, CopyOptions)
709   Обновляет NumChangedProperties операцией += с Actor->GetInstanceComponents().Num()
710   Вызывает Actor->ClearInstanceComponents(true)
714   Объявляет — FNotificationInfo NotificationInfo(FText::GetEmpty());
715   Записывает в NotificationInfo.FadeInDuration значение 1.0f
716   Записывает в NotificationInfo.FadeOutDuration значение 2.0f
717   Записывает в NotificationInfo.bUseLargeFont значение false
718   Объявляет — SNotificationItem::ECompletionState CompletionState;
719   Если (NumChangedProperties > 0)
721     Если (NumChangedProperties > 1)
723       Объявляет — FFormatNamedArguments Args;
724       Вызывает Args.Add(TEXT("BlueprintName"), FText::FromName(Blueprint->GetFName()))
725       Вызывает Args.Add(TEXT("NumChangedProperties"), NumChangedProperties)
726       Вызывает Args.Add(TEXT("ActorName"), FText::FromString(Actor->GetActorLabel()))
727       Записывает в NotificationInfo.Text значение FText::Format(LOCTEXT("ResetToBlueprintDefaults_ApplySuccess", "Reset {ActorName} ({NumChangedProperties} property changes applied from Blueprint {BlueprintName})."), Args)
729     Иначе
731       Объявляет — FFormatNamedArguments Args;
732       Вызывает Args.Add(TEXT("BlueprintName"), FText::FromName(Blueprint->GetFName()))
733       Вызывает Args.Add(TEXT("ActorName"), FText::FromString(Actor->GetActorLabel()))
734       Записывает в NotificationInfo.Text значение FText::Format(LOCTEXT("ResetOneToBlueprintDefaults_ApplySuccess", "Reset {ActorName} (1 property change applied from Blueprint {BlueprintName})."), Args)
736     Записывает в CompletionState значение SNotificationItem::CS_Success
738   Иначе
740     Записывает в NotificationInfo.Text значение LOCTEXT("ResetToBlueprintDefaults_Failed", "No properties were reset")
741     Записывает в CompletionState значение SNotificationItem::CS_Fail
744   Вызывает UpdateTree()
747   Объявляет — const TSharedPtr<SNotificationItem> Notification = FSlateNotificationManager::Get().AddNotification(NotificationInfo);
748   Вызывает Notification->SetCompletionState(CompletionState)
```

<a id="sym-1107780"></a>

## SSubobjectInstanceEditor::OnGetResetToBlueprintDefaultsTooltip

Source/Editor/SubobjectEditor/Private/SSubobjectInstanceEditor.cpp, строка 752 · function

```
FText SSubobjectInstanceEditor::OnGetResetToBlueprintDefaultsTooltip() const
```

AST · строки 752–781

```
754 Объявляет — int32 NumChangedProperties = 0;
756 Объявляет — AActor* Actor = Cast<AActor>(GetObjectContext());
757 Объявляет — UBlueprint* Blueprint = (Actor != nullptr) ? Cast<UBlueprint>(Actor->GetClass()->ClassGeneratedBy) : nullptr;
758 Если (Actor != nullptr && Blueprint != nullptr && Actor->GetClass()->ClassGeneratedBy == Blueprint)
760   Объявляет — AActor* BlueprintCDO = Actor->GetClass()->GetDefaultObject<AActor>();
761   Если (BlueprintCDO != nullptr)
763     Объявляет — const EditorUtilities::ECopyOptions::Type CopyOptions = (EditorUtilities::ECopyOptions::Type)(EditorUtilities::ECopyOptions::PreviewOnly | EditorUtilities::ECopyOptions::OnlyCopyEditOrInterpProperties);
764     Обновляет NumChangedProperties операцией += с EditorUtilities::CopyActorProperties(BlueprintCDO, Actor, CopyOptions)
766   Обновляет NumChangedProperties операцией += с Actor->GetInstanceComponents().Num()
769 Если (NumChangedProperties == 0)
771   Возвращает LOCTEXT("DisabledResetBlueprintDefaults_ToolTip", "Resets altered properties back to their Blueprint default values.")
773 Иначе
773   Если (NumChangedProperties > 1)
775     Возвращает FText::Format(LOCTEXT("ResetToBlueprintDefaults_ToolTip", "Click to reset {0} changed properties to their Blueprint default values."), FText::AsNumber(NumChangedProperties))
777   Иначе
779     Возвращает LOCTEXT("ResetOneToBlueprintDefaults_ToolTip", "Click to reset 1 changed property to its Blueprint default value.")
```

<a id="sym-1107781"></a>

## FComponentElementSubobjectEditorCommonActionsCustomization::DuplicateElements

Source/Editor/SubobjectEditor/Public/Elements/Component/ComponentElementSubobjectEditorCommonActionsCustomization.h, строка 15 · prototype

```
UE_API void FComponentElementSubobjectEditorCommonActionsCustomization::DuplicateElements(ITypedElementWorldInterface * InWorldInterface,TArrayView<const FTypedElementHandle> InElementHandles,UWorld * InWorld,const FVector & InLocationOffset,TArray<FTypedElementHandle> & OutNewElements)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107551)

<a id="sym-1107782"></a>

## FTypedElementSubobjectEditorMixin::GetSubobjectEditor

Source/Editor/SubobjectEditor/Public/Elements/Framework/TypedElementSubobjectEditorMixin.h, строка 18 · function

```
TSharedPtr<SSubobjectEditor> FTypedElementSubobjectEditorMixin::GetSubobjectEditor() const
```

Возвращает результат SubobjectEditorWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает SubobjectEditorWeak.Pin()
```

<a id="sym-1107783"></a>

## FTypedElementSubobjectEditorMixin::SetSubobjectEditor

Source/Editor/SubobjectEditor/Public/Elements/Framework/TypedElementSubobjectEditorMixin.h, строка 26 · function

```
void FTypedElementSubobjectEditorMixin::SetSubobjectEditor(const TSharedPtr<SSubobjectEditor> & InSubobjectEditor)
```

Выполняет присваивание SubobjectEditorWeak из InSubobjectEditor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в SubobjectEditorWeak значение InSubobjectEditor
```

<a id="sym-1107784"></a>

## SSubobjectBlueprintEditor::DECLARE_DELEGATE_OneParam

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 17 · prototype

```
SSubobjectBlueprintEditor::DECLARE_DELEGATE_OneParam(FOnHighlightPropertyInDetailsView,const class FPropertyPath &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnHighlightPropertyInDetailsView,const class FPropertyPath &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1107785"></a>

## SSubobjectBlueprintEditor::SLATE_BEGIN_ARGS

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 20 · function

```
SSubobjectBlueprintEditor::SLATE_BEGIN_ARGS(SSubobjectBlueprintEditor)
```

AST · строки 20–27

```
21 Инициализирует — : _ObjectContext(nullptr) , _PreviewActor(nullptr) , _AllowEditing(true) , _HideComponentClassCombo(false) , _OnSelectionUpdated() , _OnHighlightPropertyInDetailsView()
27 Пустое тело функции.
```

<a id="sym-1107786"></a>

## SSubobjectBlueprintEditor::SLATE_ATTRIBUTE

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 29 · prototype

```
SSubobjectBlueprintEditor::SLATE_ATTRIBUTE(UObject *,ObjectContext)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1107787"></a>

## SSubobjectBlueprintEditor::ShouldModifyBPOnAssetDrop

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 49 · function

```
bool SSubobjectBlueprintEditor::ShouldModifyBPOnAssetDrop() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-1107788"></a>

## SSubobjectBlueprintEditor::OnDeleteNodes

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 50 · prototype

```
UE_API void SSubobjectBlueprintEditor::OnDeleteNodes()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107555)

<a id="sym-1107789"></a>

## SSubobjectBlueprintEditor::CopySelectedNodes

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 51 · prototype

```
UE_API void SSubobjectBlueprintEditor::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107557)

<a id="sym-1107790"></a>

## SSubobjectBlueprintEditor::OnDuplicateComponent

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 52 · prototype

```
UE_API void SSubobjectBlueprintEditor::OnDuplicateComponent()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107558)

<a id="sym-1107791"></a>

## SSubobjectBlueprintEditor::CanPasteNodes

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 53 · prototype

```
UE_API bool SSubobjectBlueprintEditor::CanPasteNodes() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107559)

<a id="sym-1107792"></a>

## SSubobjectBlueprintEditor::PasteNodes

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 54 · prototype

```
UE_API void SSubobjectBlueprintEditor::PasteNodes()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107560)

<a id="sym-1107793"></a>

## SSubobjectBlueprintEditor::UpdateTree

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 55 · prototype

```
UE_API void SSubobjectBlueprintEditor::UpdateTree(bool bRegenerateTreeNodes=true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 207](symbols-1108.md#sym-1107552) · [строка 298](symbols-1108.md#sym-1107555) · [строка 362](symbols-1108.md#sym-1107558) · [строка 453](symbols-1108.md#sym-1107560)

<a id="sym-1107794"></a>

## SSubobjectBlueprintEditor::OnAttachToDropAction

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 57 · prototype

```
UE_API void SSubobjectBlueprintEditor::OnAttachToDropAction(FSubobjectEditorTreeNodePtrType DroppedOn,const TArray<FSubobjectEditorTreeNodePtrType> & DroppedNodePtrs)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107561)

<a id="sym-1107795"></a>

## SSubobjectBlueprintEditor::OnDetachFromDropAction

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 58 · prototype

```
UE_API void SSubobjectBlueprintEditor::OnDetachFromDropAction(const TArray<FSubobjectEditorTreeNodePtrType> & DroppedNodePtrs)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107562)

<a id="sym-1107796"></a>

## SSubobjectBlueprintEditor::OnMakeNewRootDropAction

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 59 · prototype

```
UE_API void SSubobjectBlueprintEditor::OnMakeNewRootDropAction(FSubobjectEditorTreeNodePtrType DroppedNodePtr)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107563)

<a id="sym-1107797"></a>

## SSubobjectBlueprintEditor::PostDragDropAction

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 60 · prototype

```
UE_API void SSubobjectBlueprintEditor::PostDragDropAction(bool bRegenerateTreeNodes)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107564)

<a id="sym-1107798"></a>

## SSubobjectBlueprintEditor::BuildSceneRootDropActionMenu

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 63 · prototype

```
UE_API TSharedPtr<SWidget> SSubobjectBlueprintEditor::BuildSceneRootDropActionMenu(FSubobjectEditorTreeNodePtrType DroppedOntoNodePtr,FSubobjectEditorTreeNodePtrType DroppedNodePtr)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107565)

Комментарий исходника

```
Builds a context menu pop up for dropping a child node onto the scene root node
```

<a id="sym-1107799"></a>

## SSubobjectBlueprintEditor::ClearSelectionOnClick

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 64 · function

```
bool SSubobjectBlueprintEditor::ClearSelectionOnClick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–64

```
64 Возвращает true
```

<a id="sym-1107800"></a>

## SSubobjectBlueprintEditor::ShowInlineSearchWithButtons

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 65 · function

```
bool SSubobjectBlueprintEditor::ShowInlineSearchWithButtons() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-1107801"></a>

## SSubobjectBlueprintEditor::AddNewSubobject

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 66 · prototype

```
UE_API FSubobjectDataHandle SSubobjectBlueprintEditor::AddNewSubobject(const FSubobjectDataHandle & ParentHandle,UClass * NewClass,UObject * AssetOverride,FText & OutFailReason,TUniquePtr<FScopedTransaction> InOngoingTransaction)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107566)

<a id="sym-1107802"></a>

## SSubobjectBlueprintEditor::PopulateContextMenuImpl

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 67 · prototype

```
UE_API void SSubobjectBlueprintEditor::PopulateContextMenuImpl(UToolMenu * InMenu,TArray<FSubobjectEditorTreeNodePtrType> & InSelectedItems,bool bIsChildActorSubtreeNodeSelected)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107567)

<a id="sym-1107803"></a>

## SSubobjectBlueprintEditor::GetSceneRootNode

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 68 · prototype

```
UE_API FSubobjectEditorTreeNodePtrType SSubobjectBlueprintEditor::GetSceneRootNode() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107568)

<a id="sym-1107804"></a>

## SSubobjectBlueprintEditor::FindSlateNodeForObject

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 70 · prototype

```
UE_API FSubobjectEditorTreeNodePtrType SSubobjectBlueprintEditor::FindSlateNodeForObject(const UObject * InObject,bool bIncludeAttachmentComponents=true) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107569)

<a id="sym-1107805"></a>

## SSubobjectBlueprintEditor::BuildMenuEventsSection

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 86 · prototype

```
UE_API void SSubobjectBlueprintEditor::BuildMenuEventsSection(FMenuBuilder & Menu,UBlueprint * Blueprint,UClass * SelectedClass,FCanExecuteAction CanExecuteActionDelegate,FGetSelectedObjectsDelegate GetSelectedObjectsDelegate)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107570)

Комментарий исходника

```
Fills out an events section in ui.
@param Menu								the menu to add the events section into
@param Blueprint							the active blueprint context being edited
@param SelectedClass						the common component class to build the events list from
@param CanExecuteActionDelegate			the delegate to query whether or not to execute the UI action
@param GetSelectedObjectsDelegate		the delegate to fill the currently select variables / components
```

<a id="sym-1107806"></a>

## SSubobjectBlueprintEditor::HighlightTreeNode

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 94 · prototype

```
UE_API void SSubobjectBlueprintEditor::HighlightTreeNode(FName TreeNodeName,const class FPropertyPath & Property)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107571)

Комментарий исходника

```
Highlight a tree node and, optionally, a property with in it

@param TreeNodeName		Name of the treenode to be highlighted
@param Property	The name of the property to be highlighted in the details view
```

<a id="sym-1107807"></a>

## SSubobjectBlueprintEditor::CreateEventsForSelection

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 105 · prototype

```
UE_API void SSubobjectBlueprintEditor::CreateEventsForSelection(UBlueprint * Blueprint,FName EventName,FGetSelectedObjectsDelegate GetSelectedObjectsDelegate)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107573)

Комментарий исходника

```
Function to create events for the current selection
@param Blueprint						the active blueprint context
@param EventName						the event to add
@param GetSelectedObjectsDelegate	the delegate to gather information about current selection
@param NodeIndex						an index to a specified node to add event for or < 0 for all selected nodes.
```

<a id="sym-1107808"></a>

## SSubobjectBlueprintEditor::ConstructEvent

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 113 · prototype

```
UE_API void SSubobjectBlueprintEditor::ConstructEvent(UBlueprint * Blueprint,const FName EventName,const FComponentEventConstructionData EventData)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107574)

Комментарий исходника

```
Function to construct an event for a node
@param Blueprint						the nodes blueprint
@param EventName						the event to add
@param EventData						the event data structure describing the node
```

<a id="sym-1107809"></a>

## SSubobjectBlueprintEditor::ViewEvent

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 121 · prototype

```
UE_API void SSubobjectBlueprintEditor::ViewEvent(UBlueprint * Blueprint,const FName EventName,const FComponentEventConstructionData EventData)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107575)

Комментарий исходника

```
Function to view an event for a node
@param Blueprint						the nodes blueprint
@param EventName						the event to view
@param EventData						the event data structure describing the node
```

<a id="sym-1107810"></a>

## SSubobjectBlueprintEditor::GetActorPreview

Source/Editor/SubobjectEditor/Public/SSubobjectBlueprintEditor.h, строка 124 · function

```
AActor * SSubobjectBlueprintEditor::GetActorPreview() const
```

Возвращает результат PreviewActor.Get с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает PreviewActor.Get(nullptr)
```

<a id="sym-1107811"></a>

## FSubobjectEditorTreeNode::DECLARE_DELEGATE

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 49 · prototype

```
FSubobjectEditorTreeNode::DECLARE_DELEGATE(FOnRenameRequested)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenameRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1107812"></a>

## FSubobjectEditorTreeNode::FSubobjectEditorTreeNode

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 51 · prototype

```
UE_API FSubobjectEditorTreeNode::FSubobjectEditorTreeNode(const FSubobjectDataHandle & DataSource,bool InbIsSeperator=false)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107581)

<a id="sym-1107813"></a>

## FSubobjectEditorTreeNode::~FSubobjectEditorTreeNode

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 53 · prototype

```
FSubobjectEditorTreeNode::~FSubobjectEditorTreeNode()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1107814"></a>

## FSubobjectEditorTreeNode::IsSeperator

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 55 · function

```
bool FSubobjectEditorTreeNode::IsSeperator() const
```

AST · строки 55–55

```
55 Возвращает bIsSeperator
```

<a id="sym-1107815"></a>

## FSubobjectEditorTreeNode::GetComponentTemplate

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 59 · prototype

```
UE_API const UActorComponent * FSubobjectEditorTreeNode::GetComponentTemplate() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107588)

Комментарий исходника

```
If this subobject is an actor component, then return its template. Otherwise it will
return null
```

<a id="sym-1107816"></a>

## FSubobjectEditorTreeNode::GetObject

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 61 · prototype

```
UE_API const UObject * FSubobjectEditorTreeNode::GetObject(bool bEvenIfPendingKill=false) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107589)

<a id="sym-1107817"></a>

## FSubobjectEditorTreeNode::GetDataSource

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 64 · prototype

```
UE_API FSubobjectData * FSubobjectEditorTreeNode::GetDataSource() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107590)

Комментарий исходника

```
Get a pointer to the subobject data that this slate node is representing
```

<a id="sym-1107818"></a>

## FSubobjectEditorTreeNode::GetDataHandle

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 67 · function

```
FSubobjectDataHandle FSubobjectEditorTreeNode::GetDataHandle() const
```

AST · строки 67–67

```
67 Возвращает DataHandle
```

<a id="sym-1107819"></a>

## FSubobjectEditorTreeNode::GetParent

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 70 · function

```
FSubobjectEditorTreeNodePtrType FSubobjectEditorTreeNode::GetParent() const
```

AST · строки 70–70

```
70 Возвращает ParentNodePtr
```

<a id="sym-1107820"></a>

## FSubobjectEditorTreeNode::GetDisplayString

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 73 · prototype

```
UE_API FString FSubobjectEditorTreeNode::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107582)

Комментарий исходника

```
Get the display name of this single tree node
```

<a id="sym-1107821"></a>

## FSubobjectEditorTreeNode::IsComponentNode

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 75 · prototype

```
UE_API bool FSubobjectEditorTreeNode::IsComponentNode() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107583)

<a id="sym-1107822"></a>

## FSubobjectEditorTreeNode::IsRootActorNode

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 78 · prototype

```
UE_API bool FSubobjectEditorTreeNode::IsRootActorNode() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107585)

Комментарий исходника

```
Returns true if this is the root actor node of the tree
```

<a id="sym-1107823"></a>

## FSubobjectEditorTreeNode::CanReparent

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 80 · prototype

```
UE_API bool FSubobjectEditorTreeNode::CanReparent() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107587)

<a id="sym-1107824"></a>

## FSubobjectEditorTreeNode::GetVariableName

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 82 · prototype

```
UE_API FName FSubobjectEditorTreeNode::GetVariableName() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107586)

<a id="sym-1107825"></a>

## FSubobjectEditorTreeNode::IsValid

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 85 · function

```
bool FSubobjectEditorTreeNode::IsValid() const
```

AST · строки 85–85

```
85 Возвращает bIsSeperator || DataHandle.IsValid()
```

<a id="sym-1107826"></a>

## FSubobjectEditorTreeNode::IsChildSubtreeNode

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 87 · prototype

```
UE_API bool FSubobjectEditorTreeNode::IsChildSubtreeNode() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107591)

<a id="sym-1107827"></a>

## FSubobjectEditorTreeNode::IsNativeComponent

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 89 · prototype

```
UE_API bool FSubobjectEditorTreeNode::IsNativeComponent() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107584)

<a id="sym-1107828"></a>

## FSubobjectEditorTreeNode::IsAttachedTo

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 92 · prototype

```
UE_API bool FSubobjectEditorTreeNode::IsAttachedTo(FSubobjectEditorTreeNodePtrType InNodePtr) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107592)

Комментарий исходника

```
Returns true if this node is attached to the given slate node
```

<a id="sym-1107829"></a>

## FSubobjectEditorTreeNode::IsDirectlyAttachedTo

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 97 · prototype

```
UE_API bool FSubobjectEditorTreeNode::IsDirectlyAttachedTo(FSubobjectEditorTreeNodePtrType InNodePtr) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107593)

Комментарий исходника

```
@return Whether or not this node is a direct child of the given node.
```

<a id="sym-1107830"></a>

## FSubobjectEditorTreeNode::CanDelete

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 99 · prototype

```
UE_API bool FSubobjectEditorTreeNode::CanDelete() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107594)

<a id="sym-1107831"></a>

## FSubobjectEditorTreeNode::CanRename

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 101 · prototype

```
UE_API bool FSubobjectEditorTreeNode::CanRename() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107595)

<a id="sym-1107832"></a>

## FSubobjectEditorTreeNode::GetChildren

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 106 · function

```
const TArray<FSubobjectEditorTreeNodePtrType> & FSubobjectEditorTreeNode::GetChildren() const
```

Границы Ctags · строки 106–106

```
106 Возвращает Children
```

<a id="sym-1107833"></a>

## FSubobjectEditorTreeNode::AddChild

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 111 · prototype

```
UE_API void FSubobjectEditorTreeNode::AddChild(FSubobjectEditorTreeNodePtrType AttachToPtr)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107596)

Комментарий исходника

```
Add the given slate node to our child array and set it's parent to us
This had no effect on the actual structure of the subobjects this node represents
it is purely visual
```

<a id="sym-1107834"></a>

## FSubobjectEditorTreeNode::RemoveChild

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 114 · prototype

```
UE_API void FSubobjectEditorTreeNode::RemoveChild(FSubobjectEditorTreeNodePtrType InChildNodePtr)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107597)

Комментарий исходника

```
Remove the given slate node from our children array
```

<a id="sym-1107835"></a>

## FSubobjectEditorTreeNode::FindChild

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 117 · prototype

```
UE_API FSubobjectEditorTreeNodePtrType FSubobjectEditorTreeNode::FindChild(const FSubobjectDataHandle & InHandle)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107598)

Комментарий исходника

```
Attempts to find the given subobject handle in the slate children on this node. Nullptr if none are found.
```

<a id="sym-1107836"></a>

## FSubobjectEditorTreeNode::IsFlaggedForFiltration

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 120 · prototype

```
UE_API bool FSubobjectEditorTreeNode::IsFlaggedForFiltration() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107599)

Комментарий исходника

```
Query that determines if this item should be filtered out or not
```

<a id="sym-1107837"></a>

## FSubobjectEditorTreeNode::SetCachedFilterState

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 123 · prototype

```
UE_API void FSubobjectEditorTreeNode::SetCachedFilterState(bool bMatchesFilter,bool bUpdateParent)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107600)

Комментарий исходника

```
Sets this item's filtration state. Use bUpdateParent to make sure the parent's EFilteredState::ChildMatches flag is properly updated based off the new state
```

<a id="sym-1107838"></a>

## FSubobjectEditorTreeNode::ApplyFilteredStateToParent

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 126 · prototype

```
UE_API void FSubobjectEditorTreeNode::ApplyFilteredStateToParent()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107601)

Комментарий исходника

```
Used to update the EFilteredState::ChildMatches flag for parent nodes, when this item's filtration state has changed
```

<a id="sym-1107839"></a>

## FSubobjectEditorTreeNode::RefreshCachedChildFilterState

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 129 · prototype

```
UE_API void FSubobjectEditorTreeNode::RefreshCachedChildFilterState(bool bUpdateParent)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107602)

Комментарий исходника

```
Updates the EFilteredState::ChildMatches flag, based off of children's current state
```

<a id="sym-1107840"></a>

## FSubobjectEditorTreeNode::RefreshFilteredState

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 132 · prototype

```
UE_API bool FSubobjectEditorTreeNode::RefreshFilteredState(const UClass * InFilterType,const TArray<FString> & InFilterTerms,bool bRecursive)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107603)

Комментарий исходника

```
Refreshes this item's filtration state. Set bRecursive to 'true' to refresh any child nodes as well
```

<a id="sym-1107841"></a>

## FSubobjectEditorTreeNode::MatchesFilterType

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 135 · prototype

```
UE_API bool FSubobjectEditorTreeNode::MatchesFilterType(const UClass * InFilterType) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107604)

Комментарий исходника

```
Returns whether the node will match the given type (for filtering)
```

<a id="sym-1107842"></a>

## FSubobjectEditorTreeNode::SetOngoingCreateTransaction

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 137 · prototype

```
UE_API void FSubobjectEditorTreeNode::SetOngoingCreateTransaction(TUniquePtr<FScopedTransaction> InTransaction)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107605)

<a id="sym-1107843"></a>

## FSubobjectEditorTreeNode::CloseOngoingCreateTransaction

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 138 · prototype

```
UE_API void FSubobjectEditorTreeNode::CloseOngoingCreateTransaction()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107606)

<a id="sym-1107844"></a>

## FSubobjectEditorTreeNode::GetOngoingCreateTransaction

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 139 · function

```
void FSubobjectEditorTreeNode::GetOngoingCreateTransaction(TUniquePtr<FScopedTransaction> & OutPtr)
```

AST · строки 139–139

```
139 Записывает в OutPtr значение MoveTemp(OngoingCreateTransaction)
```

<a id="sym-1107845"></a>

## FSubobjectEditorTreeNode::HasOngoingTransaction

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 140 · function

```
bool FSubobjectEditorTreeNode::HasOngoingTransaction() const
```

Возвращает результат OngoingCreateTransaction.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает OngoingCreateTransaction.IsValid()
```

<a id="sym-1107846"></a>

## FSubobjectEditorTreeNode::SetRenameRequestedDelegate

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 143 · function

```
void FSubobjectEditorTreeNode::SetRenameRequestedDelegate(FOnRenameRequested InRenameRequested)
```

Выполняет присваивание RenameRequestedDelegate из InRenameRequested. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–143

```
143 Записывает в RenameRequestedDelegate значение InRenameRequested
```

<a id="sym-1107847"></a>

## FSubobjectEditorTreeNode::GetRenameRequestedDelegate

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 144 · function

```
FOnRenameRequested FSubobjectEditorTreeNode::GetRenameRequestedDelegate()
```

AST · строки 144–144

```
144 Возвращает RenameRequestedDelegate
```

<a id="sym-1107848"></a>

## FSubobjectEditorTreeNode::ForEachNodeImpl

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 146 · prototype

```
void FSubobjectEditorTreeNode::ForEachNodeImpl(TFunctionRef<void (FSubobjectEditorTreeNode & Data)> Ftor)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107607)

<a id="sym-1107849"></a>

## FSubobjectEditorTreeNode::DisposeUnsafe

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 147 · prototype

```
void FSubobjectEditorTreeNode::DisposeUnsafe()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107608)

<a id="sym-1107850"></a>

## SSubobjectEditorDragDropTree::SLATE_BEGIN_ARGS

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 190 · function

```
SSubobjectEditorDragDropTree::SLATE_BEGIN_ARGS(SSubobjectEditorDragDropTree)
```

AST · строки 190–206

```
191 Инициализирует — : _SubobjectEditor(nullptr) , _OnGenerateRow() , _OnGetChildren() , _OnSetExpansionRecursive() , _TreeItemsSource(static_cast<TArray<FSubobjectEditorTreeNodePtrType>*>(nullptr)) , _ItemHeight(16) , _OnContextMenuOpening() , _OnMouseButtonDoubleClick() , _OnSelectionChanged() , _SelectionMode(ESelectionMode::Multi) , _ClearSelectionOnClick(true) , _ExternalScrollbar() , _OnTableViewBadState()
205 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-1107851"></a>

## SSubobjectEditorDragDropTree::SLATE_ARGUMENT

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 208 · prototype

```
SSubobjectEditorDragDropTree::SLATE_ARGUMENT(SSubobjectEditor *,SubobjectEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1107852"></a>

## SSubobjectEditorDragDropTree::OnDragOver

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 244 · prototype

```
FReply SSubobjectEditorDragDropTree::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107618)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1107853"></a>

## SSubobjectEditorDragDropTree::OnDrop

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 245 · prototype

```
FReply SSubobjectEditorDragDropTree::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107619)

<a id="sym-1107854"></a>

## SSubobject_RowWidget::SLATE_BEGIN_ARGS

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 262 · function

```
SSubobject_RowWidget::SLATE_BEGIN_ARGS(SSubobject_RowWidget)
```

AST · строки 262–262

```
262 Пустое тело функции.
```

<a id="sym-1107855"></a>

## SSubobject_RowWidget::SLATE_END_ARGS

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 263 · prototype

```
SSubobject_RowWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1107856"></a>

## SSubobject_RowWidget::GenerateWidgetForColumn

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 268 · prototype

```
TSharedRef<SWidget> SSubobject_RowWidget::GenerateWidgetForColumn(const FName & ColumnName)
```

Комментарий исходника

```
SMultiColumnTableRow<T> interface
```

<a id="sym-1107857"></a>

## SSubobject_RowWidget::GetSelectionMode

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 271 · prototype

```
ESelectionMode::Type SSubobject_RowWidget::GetSelectionMode() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107628)

<a id="sym-1107858"></a>

## SSubobject_RowWidget::HandleOnDragEnter

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 275 · prototype

```
void SSubobject_RowWidget::HandleOnDragEnter(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107629)

Комментарий исходника

```
Drag-drop handlers
```

<a id="sym-1107859"></a>

## SSubobject_RowWidget::HandleOnDragLeave

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 276 · prototype

```
void SSubobject_RowWidget::HandleOnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107630)

<a id="sym-1107860"></a>

## SSubobject_RowWidget::HandleOnDragDetected

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 277 · prototype

```
FReply SSubobject_RowWidget::HandleOnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107631)

<a id="sym-1107861"></a>

## SSubobject_RowWidget::HandleOnCanAcceptDrop

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 278 · prototype

```
TOptional<EItemDropZone> SSubobject_RowWidget::HandleOnCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,FSubobjectEditorTreeNodePtrType TargetItem)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107632)

<a id="sym-1107862"></a>

## SSubobject_RowWidget::HandleOnAcceptDrop

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 279 · prototype

```
FReply SSubobject_RowWidget::HandleOnAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,FSubobjectEditorTreeNodePtrType TargetItem)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107633)

<a id="sym-1107863"></a>

## SSubobject_RowWidget::GetAssetName

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 283 · prototype

```
FText SSubobject_RowWidget::GetAssetName() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107624)

Комментарий исходника

```
Get the asset name of this subobject from the asset brokerage
```

<a id="sym-1107864"></a>

## SSubobject_RowWidget::GetAssetPath

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 286 · prototype

```
FText SSubobject_RowWidget::GetAssetPath() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107623)

Комментарий исходника

```
Get the asset path of this subobject from the asset brokerage
```

<a id="sym-1107865"></a>

## SSubobject_RowWidget::GetNameLabel

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 288 · prototype

```
FText SSubobject_RowWidget::GetNameLabel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1107866"></a>

## SSubobject_RowWidget::GetAssetVisibility

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 291 · prototype

```
EVisibility SSubobject_RowWidget::GetAssetVisibility() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107625)

Комментарий исходника

```
Check if this asset is visible from the asset brokerage
```

<a id="sym-1107867"></a>

## SSubobject_RowWidget::GetIconBrush

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 293 · prototype

```
const FSlateBrush * SSubobject_RowWidget::GetIconBrush() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107626)

<a id="sym-1107868"></a>

## SSubobject_RowWidget::GetColorTintForIcon

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 295 · prototype

```
FSlateColor SSubobject_RowWidget::GetColorTintForIcon() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107627)

<a id="sym-1107869"></a>

## SSubobject_RowWidget::GetSubobjectPtr

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 297 · function

```
FSubobjectEditorTreeNodePtrType SSubobject_RowWidget::GetSubobjectPtr() const
```

AST · строки 297–297

```
297 Возвращает SubobjectPtr
```

<a id="sym-1107870"></a>

## SSubobject_RowWidget::AddToToolTipInfoBox

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 301 · prototype

```
void SSubobject_RowWidget::AddToToolTipInfoBox(const TSharedRef<SVerticalBox> & InfoBox,const FText & Key,TSharedRef<SWidget> ValueIcon,const TAttribute<FText> & Value,bool bImportant)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1529](symbols-1108.md#sym-1107636) · [строка 1608](symbols-1108.md#sym-1107637)

<a id="sym-1107871"></a>

## SSubobject_RowWidget::CreateToolTipWidget

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 304 · prototype

```
TSharedRef<SToolTip> SSubobject_RowWidget::CreateToolTipWidget() const
```

Комментарий исходника

```
Creates a tooltip for this row
```

<a id="sym-1107872"></a>

## SSubobject_RowWidget::CreateComponentTooltipWidget

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 307 · prototype

```
TSharedRef<SToolTip> SSubobject_RowWidget::CreateComponentTooltipWidget(const FSubobjectEditorTreeNodePtrType & InNode) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107636)

Комментарий исходника

```
Create the tooltip for component subobjects
```

<a id="sym-1107873"></a>

## SSubobject_RowWidget::CreateActorTooltipWidget

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 310 · prototype

```
TSharedRef<SToolTip> SSubobject_RowWidget::CreateActorTooltipWidget(const FSubobjectEditorTreeNodePtrType & InNode) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107637)

Комментарий исходника

```
Create the tooltip for actor subobjects
```

<a id="sym-1107874"></a>

## SSubobject_RowWidget::GetToolTipText

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 312 · prototype

```
FText SSubobject_RowWidget::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107638)

<a id="sym-1107875"></a>

## SSubobject_RowWidget::GetActorClassNameText

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 314 · prototype

```
FText SSubobject_RowWidget::GetActorClassNameText() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107639)

<a id="sym-1107876"></a>

## SSubobject_RowWidget::GetActorSuperClassNameText

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 315 · prototype

```
FText SSubobject_RowWidget::GetActorSuperClassNameText() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107640)

<a id="sym-1107877"></a>

## SSubobject_RowWidget::GetActorMobilityText

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 316 · prototype

```
FText SSubobject_RowWidget::GetActorMobilityText() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107641)

<a id="sym-1107878"></a>

## SSubobject_RowWidget::GetInheritedLinkWidget

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 319 · prototype

```
TSharedRef<SWidget> SSubobject_RowWidget::GetInheritedLinkWidget()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107642)

Комментарий исходника

```
Returns a widget that represents the inheritance of this subobject which includes a hyperlink to edit the property
```

<a id="sym-1107879"></a>

## SSubobject_RowWidget::GetObjectContextText

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 322 · prototype

```
FText SSubobject_RowWidget::GetObjectContextText() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107643)

Комментарий исходника

```
Gets the context of this subobject, such as "(Self)" or "(Instance)" for actors.
```

<a id="sym-1107880"></a>

## SSubobject_RowWidget::GetDocumentationLink

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 324 · prototype

```
FString SSubobject_RowWidget::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107648)

<a id="sym-1107881"></a>

## SSubobject_RowWidget::GetDocumentationExcerptName

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 325 · prototype

```
FString SSubobject_RowWidget::GetDocumentationExcerptName() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107649)

<a id="sym-1107882"></a>

## SSubobject_RowWidget::OnEditBlueprintClicked

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 328 · prototype

```
void SSubobject_RowWidget::OnEditBlueprintClicked()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107644)

Комментарий исходника

```
Callback used when the user clicks on a blueprint inherited variable
```

<a id="sym-1107883"></a>

## SSubobject_RowWidget::GetEditBlueprintVisibility

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 330 · prototype

```
EVisibility SSubobject_RowWidget::GetEditBlueprintVisibility() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107645)

<a id="sym-1107884"></a>

## SSubobject_RowWidget::GetEditNativeCppVisibility

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 331 · prototype

```
EVisibility SSubobject_RowWidget::GetEditNativeCppVisibility() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107646)

<a id="sym-1107885"></a>

## SSubobject_RowWidget::OnEditNativeCppClicked

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 334 · prototype

```
void SSubobject_RowWidget::OnEditNativeCppClicked()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107647)

Комментарий исходника

```
Callback used when the user clicks on a native inherited variable
```

<a id="sym-1107886"></a>

## SSubobject_RowWidget::GetMobilityToolTipText

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 341 · prototype

```
FText SSubobject_RowWidget::GetMobilityToolTipText() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107650)

Комментарий исходника

```
Retrieves tooltip text describing the specified component's mobility.

@returns An FText object containing a description of the component's mobility
```

<a id="sym-1107887"></a>

## SSubobject_RowWidget::GetMobilityIconImage

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 348 · prototype

```
FSlateBrush const * SSubobject_RowWidget::GetMobilityIconImage() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107651)

Комментарий исходника

```
Retrieves an image brush signifying the specified component's mobility (could sometimes be NULL).

@returns A pointer to the FSlateBrush to use (NULL for Static and Non-SceneComponents)
```

<a id="sym-1107888"></a>

## SSubobject_RowWidget::GetIntroducedInToolTipText

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 355 · prototype

```
FText SSubobject_RowWidget::GetIntroducedInToolTipText() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107652)

Комментарий исходника

```
Retrieves tooltip text describing where the component was first introduced (for inherited components).

@returns An FText object containing a description of when the component was first introduced
```

<a id="sym-1107889"></a>

## SSubobject_RowWidget::GetComponentAddSourceToolTipText

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 362 · prototype

```
FText SSubobject_RowWidget::GetComponentAddSourceToolTipText() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107653)

Комментарий исходника

```
Retrieves tooltip text describing how the component was introduced

@returns An FText object containing a description of when the component was first introduced
```

<a id="sym-1107890"></a>

## SSubobject_RowWidget::GetComponentEditorOnlyTooltipText

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 369 · prototype

```
FText SSubobject_RowWidget::GetComponentEditorOnlyTooltipText() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107654)

Комментарий исходника

```
Retrieves a tooltip text describing if the component is marked Editor only or not

@returns An FText object containing a description of if the component is marked Editor only or not
```

<a id="sym-1107891"></a>

## SSubobject_RowWidget::GetNativeComponentNameToolTipText

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 376 · prototype

```
FText SSubobject_RowWidget::GetNativeComponentNameToolTipText() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107655)

Комментарий исходника

```
Retrieves tooltip text for the specified Native Component's underlying Name

@returns An FText object containing the Component's Name
```

<a id="sym-1107892"></a>

## SSubobject_RowWidget::GetActorDisplayText

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 378 · prototype

```
FText SSubobject_RowWidget::GetActorDisplayText() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107656)

<a id="sym-1107893"></a>

## SSubobject_RowWidget::OnNameTextCommit

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 381 · prototype

```
void SSubobject_RowWidget::OnNameTextCommit(const FText & InNewName,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107657)

Комментарий исходника

```
Commits the new name of the component
```

<a id="sym-1107894"></a>

## SSubobject_RowWidget::OnNameTextVerifyChanged

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 384 · prototype

```
bool SSubobject_RowWidget::OnNameTextVerifyChanged(const FText & InNewText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107658)

Комментарий исходника

```
Verifies the name of the component when changing it
```

<a id="sym-1107895"></a>

## SSubobject_RowWidget::IsReadOnly

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 386 · prototype

```
bool SSubobject_RowWidget::IsReadOnly() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107659)

<a id="sym-1107896"></a>

## SSubobjectEditor::DECLARE_DELEGATE_OneParam

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 406 · prototype

```
SSubobjectEditor::DECLARE_DELEGATE_OneParam(FOnSelectionUpdated,const TArray<FSubobjectEditorTreeNodePtrType> &)
```

Явное объявление · строки 406–406

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionUpdated,const TArray<FSubobjectEditorTreeNodePtrType> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1107897"></a>

## SSubobjectEditor::DECLARE_DELEGATE_OneParam

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 407 · prototype

```
SSubobjectEditor::DECLARE_DELEGATE_OneParam(FOnItemDoubleClicked,const FSubobjectEditorTreeNodePtrType)
```

Явное объявление · строки 407–407

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnItemDoubleClicked,const FSubobjectEditorTreeNodePtrType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1107898"></a>

## SSubobjectEditor::SSubobjectEditor

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 412 · prototype

```
SSubobjectEditor::SSubobjectEditor()
```

Явное объявление · строки 412–412

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1107899"></a>

## SSubobjectEditor::~SSubobjectEditor

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 414 · prototype

```
UE_API SSubobjectEditor::~SSubobjectEditor()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107662)

<a id="sym-1107900"></a>

## SSubobjectEditor::InitScopeRow

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 423 · prototype

```
UE_API void SSubobjectEditor::InitScopeRow(FStringView Label)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107661)

Комментарий исходника

```
Create and parent the Editor Scope Tree row.  Call once from derived Construct().
```

<a id="sym-1107901"></a>

## SSubobjectEditor::MakeTableRowWidget

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 446 · prototype

```
UE_API TSharedRef<ITableRow> SSubobjectEditor::MakeTableRowWidget(FSubobjectEditorTreeNodePtrType InNodePtr,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107667)

<a id="sym-1107902"></a>

## SSubobjectEditor::GetComponentsTreeVisibility

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 449 · prototype

```
UE_API EVisibility SSubobjectEditor::GetComponentsTreeVisibility() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107668)

Комментарий исходника

```
@return The visibility of the components tree
```

<a id="sym-1107903"></a>

## SSubobjectEditor::OnGetChildrenForTree

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 452 · prototype

```
UE_API void SSubobjectEditor::OnGetChildrenForTree(FSubobjectEditorTreeNodePtrType InNodePtr,TArray<FSubobjectEditorTreeNodePtrType> & OutChildren)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107669)

Комментарий исходника

```
Used by tree control - get children for a specified subobject node
```

<a id="sym-1107904"></a>

## SSubobjectEditor::UpdateSelectionFromNodes

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 455 · prototype

```
UE_API void SSubobjectEditor::UpdateSelectionFromNodes(const TArray<FSubobjectEditorTreeNodePtrType> & SelectedNodes)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107675)

Комментарий исходника

```
Update any associated selection (e.g. details view) from the passed in nodes
```

<a id="sym-1107905"></a>

## SSubobjectEditor::OnTreeSelectionChanged

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 458 · prototype

```
UE_API void SSubobjectEditor::OnTreeSelectionChanged(FSubobjectEditorTreeNodePtrType InSelectedNodePtr,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107676)

Комментарий исходника

```
Called when selection in the tree changes
```

<a id="sym-1107906"></a>

## SSubobjectEditor::HandleItemDoubleClicked

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 461 · prototype

```
UE_API void SSubobjectEditor::HandleItemDoubleClicked(FSubobjectEditorTreeNodePtrType InItem)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107677)

Комментарий исходника

```
Callback when a component item is double clicked.
```

<a id="sym-1107907"></a>

## SSubobjectEditor::OnFindReferences

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 463 · prototype

```
UE_API void SSubobjectEditor::OnFindReferences(bool bSearchAllBlueprints,const EGetFindReferenceSearchStringFlags Flags)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107678)

<a id="sym-1107908"></a>

## SSubobjectEditor::GetComponentsFilterBoxVisibility

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 466 · prototype

```
UE_API EVisibility SSubobjectEditor::GetComponentsFilterBoxVisibility() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107683)

Комментарий исходника

```
@return The visibility of the components filter box
```

<a id="sym-1107909"></a>

## SSubobjectEditor::OnFilterTextChanged

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 469 · prototype

```
UE_API void SSubobjectEditor::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107684)

Комментарий исходника

```
Recursively updates the filtered state for each component item
```

<a id="sym-1107910"></a>

## SSubobjectEditor::OnItemScrolledIntoView

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 472 · prototype

```
UE_API void SSubobjectEditor::OnItemScrolledIntoView(FSubobjectEditorTreeNodePtrType InItem,const TSharedPtr<ITableRow> & InWidget)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107686)

Комментарий исходника

```
Callback when a component item is scrolled into view
```

<a id="sym-1107911"></a>

## SSubobjectEditor::OnKeyDown

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 475 · prototype

```
UE_API FReply SSubobjectEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107695)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1107912"></a>

## SSubobjectEditor::SetSelectionSet

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 478 · prototype

```
UE_API void SSubobjectEditor::SetSelectionSet(UTypedElementSelectionSet * InSelectionSet)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107696)

<a id="sym-1107913"></a>

## SSubobjectEditor::GetSelectionSet

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 480 · prototype

```
UE_API UTypedElementSelectionSet * SSubobjectEditor::GetSelectionSet() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107697)

<a id="sym-1107914"></a>

## SSubobjectEditor::SelectNode

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 483 · prototype

```
UE_API void SSubobjectEditor::SelectNode(FSubobjectEditorTreeNodePtrType InNodeToSelect,bool bIsCntrlDown)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107682)

Комментарий исходника

```
Select the given tree node
```

<a id="sym-1107915"></a>

## SSubobjectEditor::SelectNodeFromHandle

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 486 · prototype

```
UE_API void SSubobjectEditor::SelectNodeFromHandle(const FSubobjectDataHandle & InHandle,bool bIsCntrlDown)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107681)

Комментарий исходника

```
Select the given tree node if there is on that matches the given handle
```

<a id="sym-1107916"></a>

## SSubobjectEditor::UpdateTree

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 489 · prototype

```
UE_API void SSubobjectEditor::UpdateTree(bool bRegenerateTreeNodes=true)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107687)

Комментарий исходника

```
Update the contents of the Subobject Tree based on the current context
```

<a id="sym-1107917"></a>

## SSubobjectEditor::DumpTree

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 492 · prototype

```
UE_API void SSubobjectEditor::DumpTree()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107730)

Комментарий исходника

```
Dumps out the tree view contents to the log (used to assist with debugging widget hierarchy issues)
```

<a id="sym-1107918"></a>

## SSubobjectEditor::RefreshSelectionDetails

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 495 · prototype

```
UE_API void SSubobjectEditor::RefreshSelectionDetails()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107690)

Комментарий исходника

```
Forces the details panel to refresh on the same objects
```

<a id="sym-1107919"></a>

## SSubobjectEditor::ClearSelection

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 498 · prototype

```
UE_API void SSubobjectEditor::ClearSelection()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107692)

Комментарий исходника

```
Clears the current selection
```

<a id="sym-1107920"></a>

## SSubobjectEditor::PrePotentialTargetChange

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 505 · prototype

```
SSubobjectEditor::PrePotentialTargetChange()
```

Реализация для этой записи пока не установлена.

<a id="sym-1107921"></a>

## SSubobjectEditor::SelectDefaultSubobject

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 509 · prototype

```
SSubobjectEditor::SelectDefaultSubobject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1107922"></a>

## SSubobjectEditor::SelectRoot

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 512 · prototype

```
UE_API void SSubobjectEditor::SelectRoot()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107679)

Комментарий исходника

```
Select the root of the tree
```

<a id="sym-1107923"></a>

## SSubobjectEditor::GetColorTintForIcon

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 515 · prototype

```
UE_API FSlateColor SSubobjectEditor::GetColorTintForIcon(FSubobjectEditorTreeNodePtrType Node) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107680)

Комментарий исходника

```
Get the tint color that any subobject editor icons should use. The default is the foreground color.
```

<a id="sym-1107924"></a>

## SSubobjectEditor::GetSelectedNodes

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 518 · prototype

```
UE_API TArray<FSubobjectEditorTreeNodePtrType> SSubobjectEditor::GetSelectedNodes() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107670)

Комментарий исходника

```
Get the currently selected nodes from the tree sorted in order from parent to child
```

<a id="sym-1107925"></a>

## SSubobjectEditor::GetNumSelectedNodes

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 521 · function

```
int32 SSubobjectEditor::GetNumSelectedNodes() const
```

AST · строки 521–521

```
521 Возвращает TreeWidget->GetSelectedItems().Num()
```

<a id="sym-1107926"></a>

## SSubobjectEditor::GetSelectedHandles

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 524 · prototype

```
UE_API TArray<FSubobjectDataHandle> SSubobjectEditor::GetSelectedHandles() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107672)

Комментарий исходника

```
Get the currently selected handles from the tree sorted in order from parent to child
```

<a id="sym-1107927"></a>

## SSubobjectEditor::GetSceneRootNode

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 526 · prototype

```
UE_API FSubobjectEditorTreeNodePtrType SSubobjectEditor::GetSceneRootNode() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107673)

<a id="sym-1107928"></a>

## SSubobjectEditor::GetDesiredVisibility

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 534 · prototype

```
UE_API EVisibility SSubobjectEditor::GetDesiredVisibility() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107674)

Комментарий исходника

```
Returns whether the editor wants to be visible, which can be optionally used by the containing
 widget. If not overriden by a customization, this will be Collapsed or Visible depending on 
 whether ObjectContext was null or not, respectively, but a customization can drive this by
 some other state.
```

<a id="sym-1107929"></a>

## SSubobjectEditor::TryHandleAssetDragDropOperation

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 537 · prototype

```
UE_API FReply SSubobjectEditor::TryHandleAssetDragDropOperation(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107698)

Комментарий исходника

```
Try to handle a drag-drop operation
```

<a id="sym-1107930"></a>

## SSubobjectEditor::TryHandleAssetDragDropOperation

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 540 · prototype

```
UE_API FReply SSubobjectEditor::TryHandleAssetDragDropOperation(const FDragDropEvent & InDragDropEvent,FSubobjectEditorTreeNodePtrType InTargetItem)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107699)

Комментарий исходника

```
Handle drag-drop operation on a tree item
```

<a id="sym-1107931"></a>

## SSubobjectEditor::SetUICustomization

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 543 · prototype

```
UE_API void SSubobjectEditor::SetUICustomization(TSharedPtr<ISCSEditorUICustomization> InUICustomization)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107700)

Комментарий исходника

```
Sets UI customizations of this SCSEditor.
```

<a id="sym-1107932"></a>

## SSubobjectEditor::GetUICustomization

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 546 · prototype

```
const ISCSEditorUICustomization * SSubobjectEditor::GetUICustomization() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107701)

Комментарий исходника

```
Internally linked function to allow the tree widgets to access customization functions
```

<a id="sym-1107933"></a>

## SSubobjectEditor::IsEditingAllowed

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 548 · prototype

```
UE_API bool SSubobjectEditor::IsEditingAllowed() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107731)

<a id="sym-1107934"></a>

## SSubobjectEditor::GetToolButtonsBox

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 551 · prototype

```
UE_API TSharedPtr<SWidget> SSubobjectEditor::GetToolButtonsBox() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107732)

Комментарий исходника

```
Return the button widgets that can add components or create/edit blueprints
```

<a id="sym-1107935"></a>

## SSubobjectEditor::GetCommandList

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 553 · function

```
TSharedPtr<FUICommandList> SSubobjectEditor::GetCommandList() const
```

AST · строки 553–553

```
553 Возвращает CommandList
```

<a id="sym-1107936"></a>

## SSubobjectEditor::GetDragDropTree

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 555 · function

```
TSharedPtr<SSubobjectEditorDragDropTree> SSubobjectEditor::GetDragDropTree() const
```

AST · строки 555–555

```
555 Возвращает TreeWidget
```

<a id="sym-1107937"></a>

## SSubobjectEditor::OnAttachToDropAction

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 559 · function

```
void SSubobjectEditor::OnAttachToDropAction(FSubobjectEditorTreeNodePtrType DroppedOn,FSubobjectEditorTreeNodePtrType DroppedNodePtr)
```

AST · строки 559–564

```
561 Объявляет — TArray<FSubobjectEditorTreeNodePtrType> DroppedNodePtrs;
562 Вызывает DroppedNodePtrs.Add(DroppedNodePtr)
563 Вызывает OnAttachToDropAction(DroppedOn, DroppedNodePtrs)
```

<a id="sym-1107938"></a>

## SSubobjectEditor::OnAttachToDropAction

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 566 · prototype

```
void SSubobjectEditor::OnAttachToDropAction(FSubobjectEditorTreeNodePtrType DroppedOn,const TArray<FSubobjectEditorTreeNodePtrType> & DroppedNodePtrs)
```

Явное объявление · строки 566–566

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1107939"></a>

## SSubobjectEditor::OnDetachFromDropAction

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 567 · prototype

```
void SSubobjectEditor::OnDetachFromDropAction(const TArray<FSubobjectEditorTreeNodePtrType> & DroppedNodePtrs)
```

Явное объявление · строки 567–567

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1107940"></a>

## SSubobjectEditor::OnMakeNewRootDropAction

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 568 · prototype

```
void SSubobjectEditor::OnMakeNewRootDropAction(FSubobjectEditorTreeNodePtrType DroppedNodePtr)
```

Явное объявление · строки 568–568

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1107941"></a>

## SSubobjectEditor::PostDragDropAction

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 569 · prototype

```
void SSubobjectEditor::PostDragDropAction(bool bRegenerateTreeNodes)
```

Явное объявление · строки 569–569

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1107942"></a>

## SSubobjectEditor::BuildSceneRootDropActionMenu

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 572 · prototype

```
TSharedPtr<SWidget> SSubobjectEditor::BuildSceneRootDropActionMenu(FSubobjectEditorTreeNodePtrType DroppedOntoNodePtr,FSubobjectEditorTreeNodePtrType DroppedNodePtr)
```

Явное объявление · строки 572–572

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1107943"></a>

## SSubobjectEditor::CanMakeNewRootOnDrag

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 574 · function

```
bool SSubobjectEditor::CanMakeNewRootOnDrag(UBlueprint * DraggedFromBlueprint) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 574–574

```
574 Возвращает false
```

<a id="sym-1107944"></a>

## SSubobjectEditor::GetBlueprint

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 577 · prototype

```
UE_API UBlueprint * SSubobjectEditor::GetBlueprint() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107716)

Комментарий исходника

```
Provides access to the Blueprint context that's being edited
```

<a id="sym-1107945"></a>

## SSubobjectEditor::FindSlateNodeForObject

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 580 · prototype

```
UE_API FSubobjectEditorTreeNodePtrType SSubobjectEditor::FindSlateNodeForObject(const UObject * InObject,bool bIncludeAttachmentComponents=true) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107726)

Комментарий исходника

```
Attempt to find an existing slate node that matches the given handle
```

<a id="sym-1107946"></a>

## SSubobjectEditor::IsComponentSelected

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 583 · prototype

```
UE_API bool SSubobjectEditor::IsComponentSelected(const UPrimitiveComponent * PrimComponent) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107665)

Комментарий исходника

```
Returns true if the specified component is currently selected
```

<a id="sym-1107947"></a>

## SSubobjectEditor::SetSelectionOverride

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 586 · prototype

```
UE_API void SSubobjectEditor::SetSelectionOverride(UPrimitiveComponent * PrimComponent) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107666)

Комментарий исходника

```
Assigns a selection override delegate to the specified component
```

<a id="sym-1107948"></a>

## SSubobjectEditor::GetSelectedItemsForContextMenu

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 592 · prototype

```
UE_API void SSubobjectEditor::GetSelectedItemsForContextMenu(TArray<FComponentEventConstructionData> & OutSelectedItems) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107737)

Комментарий исходника

```
Fills the supplied array with the currently selected objects
@param OutSelectedItems The array to fill.
```

<a id="sym-1107949"></a>

## SSubobjectEditor::GetRootNodes

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 595 · function

```
const TArray<FSubobjectEditorTreeNodePtrType> & SSubobjectEditor::GetRootNodes() const
```

Границы Ctags · строки 595–595

```
595 Возвращает RootNodes
```

<a id="sym-1107950"></a>

## SSubobjectEditor::FindSlateNodeForHandle

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 598 · prototype

```
UE_API FSubobjectEditorTreeNodePtrType SSubobjectEditor::FindSlateNodeForHandle(const FSubobjectDataHandle & Handle,FSubobjectEditorTreeNodePtrType InStartNodePtr=FSubobjectEditorTreeNodePtrType ()) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107720)

Комментарий исходника

```
Attempt to find an existing slate node that matches the given handle
```

<a id="sym-1107951"></a>

## SSubobjectEditor::FindSlateNodeForVariableName

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 601 · prototype

```
UE_API FSubobjectEditorTreeNodePtrType SSubobjectEditor::FindSlateNodeForVariableName(FName InVariableName) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107724)

Комментарий исходника

```
Attempt to find an existing slate node that has a given variable name
```

<a id="sym-1107952"></a>

## SSubobjectEditor::GetObjectContext

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 604 · prototype

```
UE_API UObject * SSubobjectEditor::GetObjectContext() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107713)

Комментарий исходника

```
Pointer to the current object that is represented by the subobject editor
```

<a id="sym-1107953"></a>

## SSubobjectEditor::GetObjectContextHandle

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 607 · prototype

```
UE_API FSubobjectDataHandle SSubobjectEditor::GetObjectContextHandle() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107714)

Комментарий исходника

```
SubobjectHandle of the current object that is represented by the subobject editor
```

<a id="sym-1107954"></a>

## SSubobjectEditor::GetDataContextHandle

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 615 · prototype

```
SSubobjectEditor::GetDataContextHandle() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1107955"></a>

## SSubobjectEditor::RefreshComponentTypesList

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 618 · prototype

```
UE_API void SSubobjectEditor::RefreshComponentTypesList()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107759)

Комментарий исходника

```
Refresh the type list presented by the add component button when clicked
```

<a id="sym-1107956"></a>

## SSubobjectEditor::RestoreSelectionState

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 623 · prototype

```
UE_API void SSubobjectEditor::RestoreSelectionState(TArray<FSubobjectEditorTreeNodePtrType> & SelectedTreeNodes,bool bFallBackToVariableName=true)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107694)

Комментарий исходника

```
Restore the previous selection state when updating the tree
```

<a id="sym-1107957"></a>

## SSubobjectEditor::ShouldModifyBPOnAssetDrop

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 626 · function

```
bool SSubobjectEditor::ShouldModifyBPOnAssetDrop() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 626–626

```
626 Возвращает false
```

<a id="sym-1107958"></a>

## SSubobjectEditor::CanCutNodes

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 628 · prototype

```
UE_API bool SSubobjectEditor::CanCutNodes() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107702)

<a id="sym-1107959"></a>

## SSubobjectEditor::CutSelectedNodes

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 629 · prototype

```
UE_API void SSubobjectEditor::CutSelectedNodes()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107703)

<a id="sym-1107960"></a>

## SSubobjectEditor::CanCopyNodes

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 631 · prototype

```
UE_API bool SSubobjectEditor::CanCopyNodes() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107704)

<a id="sym-1107961"></a>

## SSubobjectEditor::CopySelectedNodes

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 632 · prototype

```
void SSubobjectEditor::CopySelectedNodes()
```

Явное объявление · строки 632–632

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1107962"></a>

## SSubobjectEditor::CanPasteNodes

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 635 · prototype

```
UE_API bool SSubobjectEditor::CanPasteNodes() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107705)

Комментарий исходника

```
Pastes previously copied node(s)
```

<a id="sym-1107963"></a>

## SSubobjectEditor::PasteNodes

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 636 · prototype

```
void SSubobjectEditor::PasteNodes()
```

Явное объявление · строки 636–636

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1107964"></a>

## SSubobjectEditor::ShouldClearFocusOnDuplicate

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 639 · prototype

```
UE_API bool SSubobjectEditor::ShouldClearFocusOnDuplicate(TSharedPtr<SWidget> InCurrentlyFocusedWidget)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107706)

Комментарий исходника

```
Returns true if keyboard focus should be cleared in OnDuplicateComponent if the widget is currently focused
```

<a id="sym-1107965"></a>

## SSubobjectEditor::CanDeleteNodes

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 643 · prototype

```
UE_API bool SSubobjectEditor::CanDeleteNodes() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107707)

Комментарий исходника

```
Removes existing selected component nodes from the SCS
```

<a id="sym-1107966"></a>

## SSubobjectEditor::OnDeleteNodes

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 644 · prototype

```
void SSubobjectEditor::OnDeleteNodes()
```

Явное объявление · строки 644–644

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1107967"></a>

## SSubobjectEditor::CanDuplicateComponent

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 649 · prototype

```
UE_API bool SSubobjectEditor::CanDuplicateComponent() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107708)

<a id="sym-1107968"></a>

## SSubobjectEditor::OnDuplicateComponent

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 650 · prototype

```
void SSubobjectEditor::OnDuplicateComponent()
```

Явное объявление · строки 650–650

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1107969"></a>

## SSubobjectEditor::CanRenameComponent

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 653 · prototype

```
UE_API bool SSubobjectEditor::CanRenameComponent() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107709)

Комментарий исходника

```
Checks to see if renaming is allowed on the selected component
```

<a id="sym-1107970"></a>

## SSubobjectEditor::OnRenameComponent

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 654 · prototype

```
UE_API void SSubobjectEditor::OnRenameComponent()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107710)

<a id="sym-1107971"></a>

## SSubobjectEditor::OnRenameComponent

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 655 · prototype

```
UE_API void SSubobjectEditor::OnRenameComponent(TUniquePtr<FScopedTransaction> InComponentCreateTransaction)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107711)

<a id="sym-1107972"></a>

## SSubobjectEditor::OnPostTick

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 658 · prototype

```
UE_API void SSubobjectEditor::OnPostTick(float)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107712)

Комментарий исходника

```
Called at the end of each frame.
```

<a id="sym-1107973"></a>

## SSubobjectEditor::CreateMenuBuilder

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 709 · prototype

```
UE_API FMenuBuilder SSubobjectEditor::CreateMenuBuilder()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107660)

<a id="sym-1107974"></a>

## SSubobjectEditor::ConstructTreeWidget

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 712 · prototype

```
UE_API void SSubobjectEditor::ConstructTreeWidget()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107663)

Комментарий исходника

```
Constructs the slate drag/drop tree for this subobject editor
```

<a id="sym-1107975"></a>

## SSubobjectEditor::CreateCommandList

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 715 · prototype

```
UE_API void SSubobjectEditor::CreateCommandList()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107664)

Комментарий исходника

```
Creates a list of commands
```

<a id="sym-1107976"></a>

## SSubobjectEditor::DepthFirstTraversal

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 718 · prototype

```
UE_API void SSubobjectEditor::DepthFirstTraversal(const FSubobjectEditorTreeNodePtrType & InNodePtr,TSet<FSubobjectEditorTreeNodePtrType> & OutVisitedNodes,const TFunctionRef<void (const FSubobjectEditorTreeNodePtrType &)> InFunction) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107717)

Комментарий исходника

```
Recursively visits the given node + its children and invokes the given function for each.
```

<a id="sym-1107977"></a>

## SSubobjectEditor::GetCollapsedNodes

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 721 · prototype

```
UE_API void SSubobjectEditor::GetCollapsedNodes(const FSubobjectEditorTreeNodePtrType & InNodePtr,TSet<FSubobjectEditorTreeNodePtrType> & OutCollapsedNodes) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107718)

Комментарий исходника

```
Returns the set of expandable nodes that are currently collapsed in the UI
```

<a id="sym-1107978"></a>

## SSubobjectEditor::FindOrCreateSlateNodeForHandle

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 724 · prototype

```
UE_API FSubobjectEditorTreeNodePtrType SSubobjectEditor::FindOrCreateSlateNodeForHandle(const FSubobjectDataHandle & Handle,TMap<FSubobjectDataHandle,FSubobjectEditorTreeNodePtrType> & ExistingNodes)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107689)

Комментарий исходника

```
Attempt to find an existing slate node that matches the given handle
```

<a id="sym-1107979"></a>

## SSubobjectEditor::SetNodeExpansionState

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 732 · prototype

```
UE_API void SSubobjectEditor::SetNodeExpansionState(FSubobjectEditorTreeNodePtrType InNodeToChange,const bool bIsExpanded)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107728)

Комментарий исходника

```
Set the expansion state of a node

@param InNodeToChange	The node to be expanded/collapsed
@param bIsExpanded		True to expand the node, false to collapse it
```

<a id="sym-1107980"></a>

## SSubobjectEditor::SetItemExpansionRecursive

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 735 · prototype

```
UE_API void SSubobjectEditor::SetItemExpansionRecursive(FSubobjectEditorTreeNodePtrType Model,bool bInExpansionState)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107729)

Комментарий исходника

```
Handler for recursively expanding/collapsing items
```

<a id="sym-1107981"></a>

## SSubobjectEditor::RegisterContextMenu

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 738 · prototype

```
UE_API void SSubobjectEditor::RegisterContextMenu()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107733)

Комментарий исходника

```
Registers context menu by name for later access
```

<a id="sym-1107982"></a>

## SSubobjectEditor::CreateContextMenu

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 741 · prototype

```
UE_API TSharedPtr<SWidget> SSubobjectEditor::CreateContextMenu()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107735)

Комментарий исходника

```
Called to display context menu when right clicking on the widget
```

<a id="sym-1107983"></a>

## SSubobjectEditor::PopulateContextMenu

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 744 · prototype

```
UE_API void SSubobjectEditor::PopulateContextMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107736)

Комментарий исходника

```
Populate context menu on the fly
```

<a id="sym-1107984"></a>

## SSubobjectEditor::PopulateContextMenuImpl

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 747 · prototype

```
void SSubobjectEditor::PopulateContextMenuImpl(UToolMenu * InMenu,TArray<FSubobjectEditorTreeNodePtrType> & InSelectedItems,bool bIsChildActorSubtreeNodeSelected)
```

Явное объявление · строки 747–747

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1107985"></a>

## SSubobjectEditor::GetComponentTypeFilterToApply

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 750 · prototype

```
UE_API TSubclassOf<UActorComponent> SSubobjectEditor::GetComponentTypeFilterToApply() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107738)

Комментарий исходника

```
@return Type of component to filter the tree view with or nullptr if there's no filter.
```

<a id="sym-1107986"></a>

## SSubobjectEditor::RefreshFilteredState

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 757 · prototype

```
UE_API bool SSubobjectEditor::RefreshFilteredState(FSubobjectEditorTreeNodePtrType TreeNode,bool bRecursive)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107739)

Комментарий исходника

```
Compares the filter bar's text with the item's component name. Use
bRecursive to refresh the state of child nodes as well. Returns true if
the node is set to be filtered out
```

<a id="sym-1107987"></a>

## SSubobjectEditor::GetFilterText

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 760 · prototype

```
UE_API FText SSubobjectEditor::GetFilterText() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107740)

Комментарий исходника

```
Callback for the action trees to get the filter text
```

<a id="sym-1107988"></a>

## SSubobjectEditor::PromoteToBlueprint

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 763 · prototype

```
UE_API void SSubobjectEditor::PromoteToBlueprint() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107741)

Комментарий исходника

```
Converts the current actor instance to a blueprint
```

<a id="sym-1107989"></a>

## SSubobjectEditor::OnPromoteToBlueprintClicked

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 766 · prototype

```
UE_API FReply SSubobjectEditor::OnPromoteToBlueprintClicked()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107742)

Комментарий исходника

```
Called when the promote to blueprint button is clicked
```

<a id="sym-1107990"></a>

## SSubobjectEditor::OnOpenBlueprintEditor

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 769 · prototype

```
UE_API void SSubobjectEditor::OnOpenBlueprintEditor(bool bForceCodeEditing) const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107743)

Комментарий исходника

```
Opens the blueprint editor for the blueprint being viewed by the scseditor
```

<a id="sym-1107991"></a>

## SSubobjectEditor::SpawnCreateNewCppComponentWindow

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 777 · prototype

```
UE_API UClass * SSubobjectEditor::SpawnCreateNewCppComponentWindow(TSubclassOf<UActorComponent> ComponentClass)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107749)

Комментарий исходника

```
Spawns a new SWindow giving the user options for creating a new C++ component class.
The user will be prompted to pick a new subclass name and code will be recompiled

@return The new class that was created
```

<a id="sym-1107992"></a>

## SSubobjectEditor::SpawnCreateNewBPComponentWindow

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 785 · prototype

```
UE_API UClass * SSubobjectEditor::SpawnCreateNewBPComponentWindow(TSubclassOf<UActorComponent> ComponentClass)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107751)

Комментарий исходника

```
Spawns a new SWindow giving the user options for creating a new blueprint component class.
The user will be prompted to pick a new subclass name and a blueprint asset will be created

@return The new class that was created
```

<a id="sym-1107993"></a>

## SSubobjectEditor::PerformComboAddClass

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 788 · prototype

```
UE_API FSubobjectDataHandle SSubobjectEditor::PerformComboAddClass(TSubclassOf<UActorComponent> ComponentClass,EComponentCreateAction::Type ComponentCreateAction,UObject * AssetOverride)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107753)

Комментарий исходника

```
Add a component from the selection in the combo box
```

<a id="sym-1107994"></a>

## SSubobjectEditor::GetPromoteToBlueprintButtonVisibility

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 791 · prototype

```
UE_API EVisibility SSubobjectEditor::GetPromoteToBlueprintButtonVisibility() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107754)

Комментарий исходника

```
@return The visibility of the promote to blueprint button (only visible with an actor instance that is not created from a blueprint)
```

<a id="sym-1107995"></a>

## SSubobjectEditor::GetEditBlueprintButtonVisibility

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 794 · prototype

```
UE_API EVisibility SSubobjectEditor::GetEditBlueprintButtonVisibility() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107755)

Комментарий исходника

```
@return The visibility of the Edit Blueprint button (only visible with an actor instance that is created from a blueprint)
```

<a id="sym-1107996"></a>

## SSubobjectEditor::GetComponentClassComboButtonVisibility

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 797 · prototype

```
UE_API EVisibility SSubobjectEditor::GetComponentClassComboButtonVisibility() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107756)

Комментарий исходника

```
@return The visibility of the Add Component combo button
```

<a id="sym-1107997"></a>

## SSubobjectEditor::ClearSelectionOnClick

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 800 · function

```
bool SSubobjectEditor::ClearSelectionOnClick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 800–800

```
800 Возвращает false
```

<a id="sym-1107998"></a>

## SSubobjectEditor::ShowInlineSearchWithButtons

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 803 · function

```
bool SSubobjectEditor::ShowInlineSearchWithButtons() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 803–803

```
803 Возвращает false
```

<a id="sym-1107999"></a>

## SSubobjectEditor::AddNewSubobject

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 806 · prototype

```
FSubobjectDataHandle SSubobjectEditor::AddNewSubobject(const FSubobjectDataHandle & ParentHandle,UClass * NewClass,UObject * AssetOverride,FText & OutFailReason,TUniquePtr<FScopedTransaction> InOngoingTransaction)
```

Явное объявление · строки 806–806

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108000"></a>

## SSubobjectEditor::Utils::PopulateHandlesArray

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 813 · prototype

```
void SSubobjectEditor::Utils::PopulateHandlesArray(const TArray<FSubobjectEditorTreeNodePtrType> & SlateNodePtrs,TArray<FSubobjectDataHandle> & OutHandles)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107757)

Комментарий исходника

```
Populate an array of subobject handles based on an array of the slate node ptr
```

