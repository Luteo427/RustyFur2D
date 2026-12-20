# Записи 49001–50000

[По модулям](README.md) · [Предыдущий том](symbols-0049.md) · [Следующий том](symbols-0051.md)

<a id="sym-49001"></a>

## SRigHierarchy::IsMultiSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 171 · prototype

```
bool SRigHierarchy::IsMultiSelected(bool bIncludeProcedural) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48877)

<a id="sym-49002"></a>

## SRigHierarchy::IsSingleSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 172 · prototype

```
bool SRigHierarchy::IsSingleSelected(bool bIncludeProcedural) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48878)

<a id="sym-49003"></a>

## SRigHierarchy::IsSingleBoneSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 173 · prototype

```
bool SRigHierarchy::IsSingleBoneSelected(bool bIncludeProcedural) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48879)

<a id="sym-49004"></a>

## SRigHierarchy::IsSingleNullSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 174 · prototype

```
bool SRigHierarchy::IsSingleNullSelected(bool bIncludeProcedural) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48880)

<a id="sym-49005"></a>

## SRigHierarchy::IsControlSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 175 · prototype

```
bool SRigHierarchy::IsControlSelected(bool bIncludeProcedural) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48881)

<a id="sym-49006"></a>

## SRigHierarchy::IsControlOrNullSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 176 · prototype

```
bool SRigHierarchy::IsControlOrNullSelected(bool bIncludeProcedural) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48882)

<a id="sym-49007"></a>

## SRigHierarchy::IsProceduralSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 177 · prototype

```
bool SRigHierarchy::IsProceduralSelected() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48883)

<a id="sym-49008"></a>

## SRigHierarchy::IsNonProceduralSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 178 · prototype

```
bool SRigHierarchy::IsNonProceduralSelected() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48884)

<a id="sym-49009"></a>

## SRigHierarchy::CanAddElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 179 · prototype

```
bool SRigHierarchy::CanAddElement(const ERigElementType ElementType) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48885)

<a id="sym-49010"></a>

## SRigHierarchy::CanAddAnimationChannel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 180 · prototype

```
bool SRigHierarchy::CanAddAnimationChannel() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48886)

<a id="sym-49011"></a>

## SRigHierarchy::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 182 · prototype

```
URigHierarchy * SRigHierarchy::GetHierarchy() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48910)

<a id="sym-49012"></a>

## SRigHierarchy::GetDefaultHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 183 · prototype

```
URigHierarchy * SRigHierarchy::GetDefaultHierarchy() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48911)

<a id="sym-49013"></a>

## SRigHierarchy::GetHierarchyForTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 184 · function

```
const URigHierarchy * SRigHierarchy::GetHierarchyForTreeView() const
```

Возвращает результат GetHierarchy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает GetHierarchy()
```

<a id="sym-49014"></a>

## SRigHierarchy::OnGetResolvedKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 185 · prototype

```
FRigHierarchyKey SRigHierarchy::OnGetResolvedKey(const FRigHierarchyKey & InKey)
```

[Разбор связанной реализации](symbols-0049.md#sym-48874)

<a id="sym-49015"></a>

## SRigHierarchy::OnRequestDetailsInspection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 186 · prototype

```
void SRigHierarchy::OnRequestDetailsInspection(const FRigHierarchyKey & InKey)
```

[Разбор связанной реализации](symbols-0049.md#sym-48875)

<a id="sym-49016"></a>

## SRigHierarchy::ImportHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 188 · prototype

```
void SRigHierarchy::ImportHierarchy(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0049.md#sym-48876)

<a id="sym-49017"></a>

## SRigHierarchy::CreateImportMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 189 · prototype

```
void SRigHierarchy::CreateImportMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0049.md#sym-48873)

<a id="sym-49018"></a>

## SRigHierarchy::CreateRefreshMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 190 · prototype

```
void SRigHierarchy::CreateRefreshMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0049.md#sym-48867)

<a id="sym-49019"></a>

## SRigHierarchy::CreateResetCurvesMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 191 · prototype

```
void SRigHierarchy::CreateResetCurvesMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0049.md#sym-48870)

<a id="sym-49020"></a>

## SRigHierarchy::ShouldFilterOnImport

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 192 · prototype

```
bool SRigHierarchy::ShouldFilterOnImport(const FAssetData & AssetData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-49021"></a>

## SRigHierarchy::RefreshHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 193 · prototype

```
void SRigHierarchy::RefreshHierarchy(const FAssetData & InAssetData,bool bOnlyResetCurves,bool bRestrictToMeshBones)
```

[Разбор связанной реализации](symbols-0049.md#sym-48872)

<a id="sym-49022"></a>

## SRigHierarchy::UpdateMesh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 194 · prototype

```
void SRigHierarchy::UpdateMesh(USkeletalMesh * InMesh,const bool bImport) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48871)

<a id="sym-49023"></a>

## SRigHierarchy::HandleResetTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 196 · prototype

```
void SRigHierarchy::HandleResetTransform(bool bSelectionOnly)
```

[Разбор связанной реализации](symbols-0049.md#sym-48923)

<a id="sym-49024"></a>

## SRigHierarchy::HandleZeroControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 199 · prototype

```
void SRigHierarchy::HandleZeroControls()
```

[Разбор связанной реализации](symbols-0049.md#sym-48924)

Комментарий исходника

```
Sets the transform of the control as offset, zeroes the initial and current transform
```

<a id="sym-49025"></a>

## SRigHierarchy::CanHandleZeroControls

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 200 · prototype

```
bool SRigHierarchy::CanHandleZeroControls() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48925)

<a id="sym-49026"></a>

## SRigHierarchy::HandleZeroControlsFromClosestBone

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 203 · prototype

```
void SRigHierarchy::HandleZeroControlsFromClosestBone()
```

[Разбор связанной реализации](symbols-0049.md#sym-48927)

Комментарий исходника

```
Sets the offset to the transform of the closest bone, zeroes the initial and current transform
```

<a id="sym-49027"></a>

## SRigHierarchy::CanHandleZeroControlsFromClosestBone

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 204 · prototype

```
bool SRigHierarchy::CanHandleZeroControlsFromClosestBone() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48928)

<a id="sym-49028"></a>

## SRigHierarchy::HandleZeroControlShape

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 207 · prototype

```
void SRigHierarchy::HandleZeroControlShape()
```

[Разбор связанной реализации](symbols-0049.md#sym-48930)

Комментарий исходника

```
Sets the current shape relative to the control's offset, zeroes the control's initial and current transform
```

<a id="sym-49029"></a>

## SRigHierarchy::CanHandleZeroControlShape

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 208 · prototype

```
bool SRigHierarchy::CanHandleZeroControlShape() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48931)

<a id="sym-49030"></a>

## SRigHierarchy::HandleSetInitialTransformsAsCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 211 · prototype

```
void SRigHierarchy::HandleSetInitialTransformsAsCurrent()
```

[Разбор связанной реализации](symbols-0049.md#sym-48933)

Комментарий исходника

```
Set the current transform of selected bone, null or connector as its initial and current transform
```

<a id="sym-49031"></a>

## SRigHierarchy::CanHandleSetInitialTransformsAsCurrent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 212 · prototype

```
bool SRigHierarchy::CanHandleSetInitialTransformsAsCurrent() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48934)

<a id="sym-49032"></a>

## SRigHierarchy::HandleFrameSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 214 · prototype

```
void SRigHierarchy::HandleFrameSelection(const bool bFrameInViewport)
```

[Разбор связанной реализации](symbols-0049.md#sym-48936)

<a id="sym-49033"></a>

## SRigHierarchy::HandleControlBoneOrSpaceTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 215 · prototype

```
void SRigHierarchy::HandleControlBoneOrSpaceTransform()
```

[Разбор связанной реализации](symbols-0049.md#sym-48937)

<a id="sym-49034"></a>

## SRigHierarchy::HandleUnparent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 216 · prototype

```
void SRigHierarchy::HandleUnparent()
```

[Разбор связанной реализации](symbols-0049.md#sym-48938)

<a id="sym-49035"></a>

## SRigHierarchy::FindClosestBone

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 217 · prototype

```
bool SRigHierarchy::FindClosestBone(const FVector & Point,FName & OutRigElementName,FTransform & OutGlobalTransform) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48939)

<a id="sym-49036"></a>

## SRigHierarchy::HandleTestSpaceSwitching

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 218 · prototype

```
void SRigHierarchy::HandleTestSpaceSwitching()
```

[Разбор связанной реализации](symbols-0049.md#sym-48941)

<a id="sym-49037"></a>

## SRigHierarchy::HandleParent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 220 · prototype

```
void SRigHierarchy::HandleParent(const FToolMenuContext & Context)
```

[Разбор связанной реализации](symbols-0049.md#sym-48942)

<a id="sym-49038"></a>

## SRigHierarchy::HandleAlign

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 221 · prototype

```
void SRigHierarchy::HandleAlign(const FToolMenuContext & Context)
```

[Разбор связанной реализации](symbols-0049.md#sym-48943)

<a id="sym-49039"></a>

## SRigHierarchy::ReparentOrMatchTransform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 222 · prototype

```
FReply SRigHierarchy::ReparentOrMatchTransform(const TArray<FRigHierarchyKey> & DraggedKeys,FRigHierarchyKey TargetKey,bool bReparentItems,int32 LocalIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0049.md#sym-48944)

<a id="sym-49040"></a>

## SRigHierarchy::ResolveConnector

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 223 · prototype

```
FReply SRigHierarchy::ResolveConnector(const FRigElementKey & DraggedKey,const FRigElementKey & TargetKey)
```

[Разбор связанной реализации](symbols-0049.md#sym-48945)

<a id="sym-49041"></a>

## SRigHierarchy::ResolveConnectorToArray

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 224 · prototype

```
FReply SRigHierarchy::ResolveConnectorToArray(const FRigElementKey & DraggedKey,const TArray<FRigElementKey> & TargetKeys)
```

[Разбор связанной реализации](symbols-0049.md#sym-48946)

<a id="sym-49042"></a>

## SRigHierarchy::CreateUniqueName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 226 · prototype

```
FName SRigHierarchy::CreateUniqueName(const FName & InBaseName,ERigElementType InElementType) const
```

[Разбор связанной реализации](symbols-0049.md#sym-48912)

<a id="sym-49043"></a>

## SRigHierarchy::ClearDetailPanel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 228 · prototype

```
void SRigHierarchy::ClearDetailPanel() const
```

[Разбор связанной реализации](symbols-0049.md#sym-48844)

<a id="sym-49044"></a>

## SRigHierarchy::OnHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 231 · prototype

```
void SRigHierarchy::OnHierarchyModified(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

[Разбор связанной реализации](symbols-0049.md#sym-48832)

<a id="sym-49045"></a>

## SRigHierarchy::OnHierarchyModified_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 232 · prototype

```
void SRigHierarchy::OnHierarchyModified_AnyThread(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

[Разбор связанной реализации](symbols-0049.md#sym-48833)

<a id="sym-49046"></a>

## SRigHierarchy::OnModularRigModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 233 · prototype

```
void SRigHierarchy::OnModularRigModified(EModularRigNotification InNotif,const FRigModuleReference * InModule)
```

[Разбор связанной реализации](symbols-0049.md#sym-48835)

<a id="sym-49047"></a>

## SRigHierarchy::HandleRefreshEditorFromBlueprint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 234 · prototype

```
void SRigHierarchy::HandleRefreshEditorFromBlueprint(FRigVMEditorAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0049.md#sym-48837)

<a id="sym-49048"></a>

## SRigHierarchy::HandleSetObjectBeingDebugged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 235 · prototype

```
void SRigHierarchy::HandleSetObjectBeingDebugged(UObject * InObject)
```

[Разбор связанной реализации](symbols-0049.md#sym-48838)

<a id="sym-49049"></a>

## SRigHierarchy::OnPreConstruction_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 236 · prototype

```
void SRigHierarchy::OnPreConstruction_AnyThread(UControlRig * InRig,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0049.md#sym-48839)

<a id="sym-49050"></a>

## SRigHierarchy::OnPostConstruction_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 237 · prototype

```
void SRigHierarchy::OnPostConstruction_AnyThread(UControlRig * InRig,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0049.md#sym-48840)

<a id="sym-49051"></a>

## SRigHierarchy::OnNavigateToFirstConnectorWarning

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 238 · prototype

```
void SRigHierarchy::OnNavigateToFirstConnectorWarning()
```

[Разбор связанной реализации](symbols-0049.md#sym-48843)

<a id="sym-49052"></a>

## SRigHierarchy::HandleRenameElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 247 · prototype

```
FName SRigHierarchy::HandleRenameElement(const FRigHierarchyKey & OldKey,const FString & NewName)
```

[Разбор связанной реализации](symbols-0049.md#sym-48920)

<a id="sym-49053"></a>

## SRigHierarchy::HandleVerifyNameChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 248 · prototype

```
bool SRigHierarchy::HandleVerifyNameChanged(const FRigHierarchyKey & OldKey,const FString & NewName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0049.md#sym-48921)

<a id="sym-49054"></a>

## SRigHierarchy::OnDrop

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Views/SRigHierarchy.h, строка 251 · prototype

```
FReply SRigHierarchy::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0049.md#sym-48922)

Комментарий исходника

```
SWidget Overrides
```

<a id="sym-49055"></a>

## SModularRigHierarchySearchableTreeView::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchySearchableTreeView.cpp, строка 8 · function

```
void SModularRigHierarchySearchableTreeView::Construct(const FArguments & InArgs,const TSharedRef<FModularRigHierarchyViewModel> & InViewModel,const FName & InViewName)
```

AST · строки 8–34

```
10 Объявляет — FModularRigHierarchyTreeDelegates TreeDelegates = InArgs._RigTreeDelegates;
12 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) .HAlign(HAlign_Fill) .Padding(0.0f, 0.0f) [ SNew(SScrollBox) + SScrollBox::Slot() [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("SCSEditor.TreePanel")) [ SAssignNew(TreeView, SModularRigHierarchyTreeView, InViewModel, InViewName) .RigTreeDelegates(TreeDelegates) ] ] ] ]
```

<a id="sym-49056"></a>

## SModularRigHierarchySearchableTreeView::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchySearchableTreeView.h, строка 17 · function

```
SModularRigHierarchySearchableTreeView::SLATE_BEGIN_ARGS(SModularRigHierarchySearchableTreeView)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-49057"></a>

## SModularRigHierarchySearchableTreeView::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchySearchableTreeView.h, строка 18 · prototype

```
SModularRigHierarchySearchableTreeView::SLATE_ARGUMENT(FModularRigHierarchyTreeDelegates,RigTreeDelegates)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-49058"></a>

## SModularRigHierarchySearchableTreeView::~SModularRigHierarchySearchableTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchySearchableTreeView.h, строка 31 · prototype

```
SModularRigHierarchySearchableTreeView::~SModularRigHierarchySearchableTreeView()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-49059"></a>

## SModularRigHierarchySearchableTreeView::GetTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchySearchableTreeView.h, строка 32 · function

```
TSharedRef<SModularRigHierarchyTreeView> SModularRigHierarchySearchableTreeView::GetTreeView() const
```

Возвращает результат TreeView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает TreeView.ToSharedRef()
```

<a id="sym-49060"></a>

## SModularRigHierarchyTreeItem::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 20 · function

```
void SModularRigHierarchyTreeItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,const TSharedRef<FModularRigHierarchyTreeElement> & InRigTreeElement,const TSharedPtr<SModularRigHierarchyTreeView> & InTreeView,bool bPinned)
```

AST · строки 20–52

```
27 Записывает в WeakTreeView значение InTreeView
28 Записывает в WeakRigTreeElement значение InRigTreeElement
29 Записывает в Delegates значение InTreeView->GetRigTreeDelegates()
31 Если (InRigTreeElement->GetKey().IsEmpty())
33   Вызывает SMultiColumnTableRow<TSharedPtr<FModularRigHierarchyTreeElement>>::Construct( SMultiColumnTableRow<TSharedPtr<FModularRigHierarchyTreeElement>>::FArguments() .ShowSelection(false) .OnCanAcceptDrop(Delegates.OnCanAcceptDrop) .OnAcceptDrop(Delegates.OnAcceptDrop) , OwnerTable)
39   Завершает вызов без значения
42 Объявляет — const FString& ModuleName = InRigTreeElement->GetModuleName().ToString();
43 Объявляет — const FRigHierarchyModulePath ConnectorModulePath(ModuleName, InRigTreeElement->GetConnectorName());
44 Записывает в ConnectorKey значение FRigElementKey(ConnectorModulePath.GetPathFName(), ERigElementType::Connector)
46 Вызывает SMultiColumnTableRow<TSharedPtr<FModularRigHierarchyTreeElement>>::Construct( SMultiColumnTableRow<TSharedPtr<FModularRigHierarchyTreeElement>>::FArguments() .OnDragDetected(Delegates.OnDragDetected) .OnCanAcceptDrop(Delegates.OnCanAcceptDrop) .OnAcceptDrop(Delegates.OnAcceptDrop) .ShowWires(true), OwnerTable)
```

<a id="sym-49061"></a>

## SModularRigHierarchyTreeItem::OnConnectorTargetChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 54 · function

```
bool SModularRigHierarchyTreeItem::OnConnectorTargetChanged(TArray<FRigElementKey> InTargets,const FRigElementKey InConnectorKey)
```

AST · строки 54–59

```
56 Объявляет — FScopedTransaction Transaction(LOCTEXT("ModuleHierarchyResolveConnector", "Resolve Connector"));
57 Вызывает Delegates.HandleResolveConnector(InConnectorKey, InTargets)
58 Возвращает false
```

<a id="sym-49062"></a>

## SModularRigHierarchyTreeItem::OnNameCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 61 · function

```
void SModularRigHierarchyTreeItem::OnNameCommitted(const FText & InText,ETextCommit::Type InCommitType) const
```

AST · строки 61–72

```
65 Если (WeakRigTreeElement.IsValid() && InCommitType == ETextCommit::OnEnter)
68   Объявляет — const FScopedTransaction RenameModuleTransaction(LOCTEXT("RenameModuleTransaction", "Rename Module"));
70   Вызывает WeakRigTreeElement.Pin()->SetModuleName(InText)
```

<a id="sym-49063"></a>

## SModularRigHierarchyTreeItem::OnVerifyNameChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 74 · function

```
bool SModularRigHierarchyTreeItem::OnVerifyNameChanged(const FText & InText,FText & OutErrorMessage)
```

AST · строки 74–82

```
76 Если (WeakRigTreeElement.IsValid())
78   Возвращает WeakRigTreeElement.Pin()->VerifyModuleName(InText, OutErrorMessage)
81 Возвращает false
```

<a id="sym-49064"></a>

## SModularRigHierarchyTreeItem::OnMouseButtonDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 84 · function

```
FReply SModularRigHierarchyTreeItem::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 84–103

```
88 Объявляет — const TSharedPtr<SModularRigHierarchyTreeView> TreeView = WeakTreeView.Pin();
89 Объявляет — const TSharedPtr<FModularRigHierarchyTreeElement> Element = WeakRigTreeElement.Pin();
90 Если (TreeView.IsValid() && Element.IsValid() && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && !MouseEvent.GetModifierKeys().AnyModifiersDown() && IsSelected())
96   Вызывает TreeView->ClearSelection()
97   Вызывает TreeView->SetItemSelection(Element, true, ESelectInfo::OnMouseClick)
99   Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
102 Возвращает Super::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-49065"></a>

## SModularRigHierarchyTreeItem::GenerateWidgetForColumn

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 105 · function

```
TSharedRef<SWidget> SModularRigHierarchyTreeItem::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 105–130

```
107 Если (ColumnName == SModularRigHierarchyTreeView::Column_ModuleName)
109   Возвращает CreateModuleNameWidget()
111 Если (ColumnName == SModularRigHierarchyTreeView::Column_Warnings)
113   Возвращает CreateWarningsWidget()
115 Если (ColumnName == SModularRigHierarchyTreeView::Column_Connector)
117   Возвращает CreateConnectorWidget()
119 Если (ColumnName == SModularRigHierarchyTreeView::Column_ModuleClass)
121   Возвращает CreateModuleClassWidget()
123 Если (ColumnName == SModularRigHierarchyTreeView::Column_ModuleTags)
125   Возвращает CreateModuleTagsWidget()
128 Вызывает ensureMsgf(0, TEXT("Unhandled collumn name, creating null widget for Column %s"), *ColumnName.ToString())
129 Возвращает SNullWidget::NullWidget
```

<a id="sym-49066"></a>

## SModularRigHierarchyTreeItem::CreateModuleNameWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 132 · function

```
TSharedRef<SWidget> SModularRigHierarchyTreeItem::CreateModuleNameWidget()
```

AST · строки 132–213

```
134 Объявляет — constexpr float TopPadding = 2.f;
136 Объявляет — TSharedPtr<SInlineEditableTextBlock> InlineWidget;
138 Объявляет — const TSharedRef<SWidget> Widget = SNew(SHorizontalBox) .ToolTipText(GetModuleNameTooltip()) +SHorizontalBox::Slot() .AutoWidth() .Padding(6, TopPadding, 0, 0) .VAlign(VAlign_Fill) [ SNew(SExpanderArrow, SharedThis(this)) .IndentAmount(12) .ShouldDrawWires(true) ] +SHorizontalBox::Slot() .MaxWidth(25) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(0.f, TopPadding, 3.f, 0.f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .MaxHeight(25) [ SNew(SImage) .Image_Lambda([this]() -> const FSlateBrush* { if (WeakRigTreeElement.IsValid()) { return WeakRigTreeElement.Pin()->GetIconBrush(); } return nullptr; }) .ColorAndOpacity_Lambda([this]() { if (WeakRigTreeElement.IsValid()) { return WeakRigTreeElement.Pin()->GetIconColor(); } return FSlateColor::UseForeground(); }) .DesiredSizeOverride(FVector2D(16.0, 16.0)) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, TopPadding, 0, 0) [ SAssignNew(InlineWidget, SInlineEditableTextBlock) .Text(this, &SModularRigHierarchyTreeItem::GetModuleName, true) .MaximumLength(NAME_SIZE-1) .OnVerifyTextChanged(this, &SModularRigHierarchyTreeItem::OnVerifyNameChanged) .OnTextCommitted(this, &SModularRigHierarchyTreeItem::OnNameCommitted) .MultiLine(false) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .ColorAndOpacity_Lambda([this]() { if(WeakRigTreeElement.IsValid()) { return WeakRigTreeElement.Pin()->GetTextColor(); } return FSlateColor::UseForeground(); }) ];
207 Если (WeakRigTreeElement.IsValid())
209   Вызывает WeakRigTreeElement.Pin()->OnRenameRequested.BindSP(InlineWidget.Get(), &SInlineEditableTextBlock::EnterEditingMode)
212 Возвращает Widget
```

<a id="sym-49067"></a>

## SModularRigHierarchyTreeItem::CreateModuleNameWidget::__anon583bbf5c0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 164 · function

```
const FSlateBrush * SModularRigHierarchyTreeItem::CreateModuleNameWidget::__anon583bbf5c0102()
```

Лямбда AST · строки 164–171

```
163 Захват лямбды — [this]
165 Если (WeakRigTreeElement.IsValid())
167   Возвращает WeakRigTreeElement.Pin()->GetIconBrush()
170 Возвращает nullptr
```

<a id="sym-49068"></a>

## SModularRigHierarchyTreeItem::CreateModuleNameWidget::__anon583bbf5c0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 173 · function

```
SModularRigHierarchyTreeItem::CreateModuleNameWidget::__anon583bbf5c0202()
```

Лямбда AST · строки 173–180

```
172 Захват лямбды — [this]
174 Если (WeakRigTreeElement.IsValid())
176   Возвращает WeakRigTreeElement.Pin()->GetIconColor()
179 Возвращает FSlateColor::UseForeground()
```

<a id="sym-49069"></a>

## SModularRigHierarchyTreeItem::CreateModuleNameWidget::__anon583bbf5c0302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 198 · function

```
SModularRigHierarchyTreeItem::CreateModuleNameWidget::__anon583bbf5c0302()
```

Лямбда AST · строки 198–204

```
197 Захват лямбды — [this]
199 Если (WeakRigTreeElement.IsValid())
201   Возвращает WeakRigTreeElement.Pin()->GetTextColor()
203 Возвращает FSlateColor::UseForeground()
```

<a id="sym-49070"></a>

## SModularRigHierarchyTreeItem::CreateWarningsWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 215 · function

```
TSharedRef<SWidget> SModularRigHierarchyTreeItem::CreateWarningsWidget()
```

AST · строки 215–251

```
217 Объявляет — using namespace UE::ControlRigEditor;
219 Объявляет — const TSharedRef<SWidget> Widget = SNew(SImage) .ToolTipText(GetModuleNameTooltip()) .Visibility_Lambda([this]() { const TSharedPtr<FModularRigHierarchyTreeElement> TreeElement = WeakRigTreeElement.IsValid() ? WeakRigTreeElement.Pin() : nullptr; const TSharedPtr<FModularRigHierarchyConnectorWarning>& Warning = TreeElement.IsValid() ? TreeElement->GetWarning() : nullptr; const EVisibility Visiblity = Warning.IsValid() ? EVisibility::Visible : EVisibility::Hidden; return Visiblity; }) .ToolTipText_Lambda([this]() { const TSharedPtr<FModularRigHierarchyTreeElement> TreeElement = WeakRigTreeElement.IsValid() ? WeakRigTreeElement.Pin() : nullptr; const TSharedPtr<FModularRigHierarchyConnectorWarning>& Warning = TreeElement.IsValid() ? TreeElement->GetWarning() : nullptr; const FText& WarningText = Warning.IsValid() ? Warning->GetTooltip() : FText::GetEmpty(); return WarningText; }) .Image_Lambda([this]() { const TSharedPtr<FModularRigHierarchyTreeElement> TreeElement = WeakRigTreeElement.IsValid() ? WeakRigTreeElement.Pin() : nullptr; const TSharedPtr<FModularRigHierarchyConnectorWarning>& Warning = TreeElement.IsValid() ? TreeElement->GetWarning() : nullptr; const FSlateBrush* Brush = Warning.IsValid() ? Warning->GetBrush() : nullptr; return Brush; }) .DesiredSizeOverride(FVector2D(16, 16));
250 Возвращает Widget
```

<a id="sym-49071"></a>

## SModularRigHierarchyTreeItem::CreateWarningsWidget::__anon583bbf5c0402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 222 · function

```
SModularRigHierarchyTreeItem::CreateWarningsWidget::__anon583bbf5c0402()
```

Лямбда AST · строки 222–229

```
221 Захват лямбды — [this]
223 Объявляет — const TSharedPtr<FModularRigHierarchyTreeElement> TreeElement = WeakRigTreeElement.IsValid() ? WeakRigTreeElement.Pin() : nullptr;
224 Объявляет — const TSharedPtr<FModularRigHierarchyConnectorWarning>& Warning = TreeElement.IsValid() ? TreeElement->GetWarning() : nullptr;
226 Объявляет — const EVisibility Visiblity = Warning.IsValid() ? EVisibility::Visible : EVisibility::Hidden;
228 Возвращает Visiblity
```

<a id="sym-49072"></a>

## SModularRigHierarchyTreeItem::CreateWarningsWidget::__anon583bbf5c0502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 231 · function

```
SModularRigHierarchyTreeItem::CreateWarningsWidget::__anon583bbf5c0502()
```

Лямбда AST · строки 231–238

```
230 Захват лямбды — [this]
232 Объявляет — const TSharedPtr<FModularRigHierarchyTreeElement> TreeElement = WeakRigTreeElement.IsValid() ? WeakRigTreeElement.Pin() : nullptr;
233 Объявляет — const TSharedPtr<FModularRigHierarchyConnectorWarning>& Warning = TreeElement.IsValid() ? TreeElement->GetWarning() : nullptr;
235 Объявляет — const FText& WarningText = Warning.IsValid() ? Warning->GetTooltip() : FText::GetEmpty();
237 Возвращает WarningText
```

<a id="sym-49073"></a>

## SModularRigHierarchyTreeItem::CreateWarningsWidget::__anon583bbf5c0602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 240 · function

```
SModularRigHierarchyTreeItem::CreateWarningsWidget::__anon583bbf5c0602()
```

Лямбда AST · строки 240–247

```
239 Захват лямбды — [this]
241 Объявляет — const TSharedPtr<FModularRigHierarchyTreeElement> TreeElement = WeakRigTreeElement.IsValid() ? WeakRigTreeElement.Pin() : nullptr;
242 Объявляет — const TSharedPtr<FModularRigHierarchyConnectorWarning>& Warning = TreeElement.IsValid() ? TreeElement->GetWarning() : nullptr;
244 Объявляет — const FSlateBrush* Brush = Warning.IsValid() ? Warning->GetBrush() : nullptr;
246 Возвращает Brush
```

<a id="sym-49074"></a>

## SModularRigHierarchyTreeItem::CreateConnectorWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 253 · function

```
TSharedRef<SWidget> SModularRigHierarchyTreeItem::CreateConnectorWidget()
```

AST · строки 253–432

```
255 Объявляет — const bool bIsArrayConnector = [this]() { const UModularRig* ModularRig = Delegates.GetModularRig(); const URigHierarchy* Hierarchy = ModularRig ? ModularRig->GetHierarchy() : nullptr; const FRigBaseElement* Element = Hierarchy ? Hierarchy->Find(ConnectorKey) : nullptr; if (const FRigConnectorElement* ConnectorElement = Cast<FRigConnectorElement>(Element)) { return ConnectorElement->IsArrayConnector(); } return false; }();
269 Объявляет — FRigHierarchyTreeDelegates RigTreeDelegates;
270 Записывает в RigTreeDelegates.OnGetHierarchy значение FOnGetRigTreeHierarchy::CreateLambda( [WeakThis = AsWeak(), this]() -> const URigHierarchy* { if (WeakThis.IsValid()) { const UModularRig* ModularRig = Delegates.GetModularRig(); if (ModularRig) { return ModularRig->GetHierarchy(); } } return nullptr; })
285 Объявляет — const TSharedRef<SWidget> Widget = SNew(SHorizontalBox) .ToolTipText(GetModuleNameTooltip()) // Connector + SHorizontalBox::Slot() .FillContentWidth(0.f, 1.f) .Padding(2.f, 0.f, 0.f, 0.f) [ SNew(SRigConnectorTargetWidget) .Clipping(EWidgetClipping::ClipToBoundsAlways) .ToolTipText(GetModuleNameTooltip()) .Outer(const_cast<UModularRig*>(Delegates.GetModularRig())) .ConnectorKey(ConnectorKey) .IsArray(bIsArrayConnector) .Targets(GetTargetKeys()) .OnSetTargetArray(FRigConnectorTargetWidget_SetTargetArray::CreateSP(this, &SModularRigHierarchyTreeItem::OnConnectorTargetChanged, ConnectorKey)) .RigTreeDelegates(RigTreeDelegates) ] // Reset button +SHorizontalBox::Slot() .Padding(4.f, 0.f) .FillContentWidth(1.f, 0.f) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ResetConnectorButton, SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ButtonColorAndOpacity_Lambda([this]() { return ResetConnectorButton.IsValid() && ResetConnectorButton->IsHovered() ? FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.8f)) : FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.4f)); }) .OnClicked_Lambda([this]() { Delegates.HandleDisconnectConnector(ConnectorKey); return FReply::Handled(); }) .ContentPadding(1.f) .ToolTipText(NSLOCTEXT("ControlRigModuleDetails", "Reset_Connector", "Reset Connector")) [ SNew(SImage) .ColorAndOpacity_Lambda( [this]() { return ResetConnectorButton.IsValid() && ResetConnectorButton->IsHovered() ? FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.8f)) : FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.4f)); }) .Image(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "PropertyWindow.DiffersFromDefault").GetIcon()) ] ] // Use button +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(UseSelectedButton, SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ButtonColorAndOpacity_Lambda([this]() { return UseSelectedButton.IsValid() && UseSelectedButton->IsHovered() ? FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.8f)) : FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.4f)); }) .OnClicked_Lambda([this]() { if (const UModularRig* ModularRig = Delegates.GetModularRig()) { const TArray<FRigElementKey>& Selected = ModularRig->GetHierarchy()->GetSelectedKeys(); if (Selected.Num() > 0) { Delegates.HandleResolveConnector(ConnectorKey, Selected); } } return FReply::Handled(); }) .ContentPadding(1.f) .ToolTipText(NSLOCTEXT("ControlRigModuleDetails", "Use_Selected", "Use Selected")) [ SNew(SImage) .ColorAndOpacity_Lambda( [this]() { return UseSelectedButton.IsValid() && UseSelectedButton->IsHovered() ? FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.8f)) : FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.4f)); }) .Image(FAppStyle::GetBrush("Icons.CircleArrowLeft")) ] ] // Select in hierarchy button +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(SelectElementButton, SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ButtonColorAndOpacity_Lambda([this]() { return SelectElementButton.IsValid() && SelectElementButton->IsHovered() ? FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.8f)) : FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.4f)); }) .OnClicked_Lambda([this]() { if (const UModularRig* ModularRig = Delegates.GetModularRig()) { const FRigElementKeyRedirector& Redirector = ModularRig->GetElementKeyRedirector(); if (const FRigElementKeyRedirector::FKeyArray* TargetKeys = Redirector.FindExternalKey(ConnectorKey)) { bool bClearSelection = true; for(const FRigElementKey& TargetKey : *TargetKeys) { ModularRig->GetHierarchy()->GetController()->SelectElement(TargetKey, true, bClearSelection); bClearSelection = false; } } } return FReply::Handled(); }) .ContentPadding(1.f) .ToolTipText(NSLOCTEXT("ControlRigModuleDetails", "Select_Element", "Select Element")) [ SNew(SImage) .ColorAndOpacity_Lambda( [this]() { return SelectElementButton.IsValid() && SelectElementButton->IsHovered() ? FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.8f)) : FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.4f)); }) .Image(FAppStyle::GetBrush("Icons.Search")) ] ] ];
431 Возвращает Widget
```

<a id="sym-49075"></a>

## SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c0702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 256 · function

```
SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c0702()
```

Лямбда AST · строки 256–267

```
255 Захват лямбды — [this]
257 Объявляет — const UModularRig* ModularRig = Delegates.GetModularRig();
258 Объявляет — const URigHierarchy* Hierarchy = ModularRig ? ModularRig->GetHierarchy() : nullptr;
259 Объявляет — const FRigBaseElement* Element = Hierarchy ? Hierarchy->Find(ConnectorKey) : nullptr;
261 Если (const FRigConnectorElement* ConnectorElement = Cast<FRigConnectorElement>(Element))
263   Возвращает ConnectorElement->IsArrayConnector()
266 Возвращает false
```

<a id="sym-49076"></a>

## SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c0802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 272 · function

```
const URigHierarchy * SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c0802()
```

Лямбда AST · строки 272–283

```
271 Захват лямбды — [WeakThis = AsWeak(), this]
273 Если (WeakThis.IsValid())
275   Объявляет — const UModularRig* ModularRig = Delegates.GetModularRig();
276   Если (ModularRig)
278     Возвращает ModularRig->GetHierarchy()
282 Возвращает nullptr
```

<a id="sym-49077"></a>

## SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c0902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 321 · function

```
SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c0902()
```

Лямбда AST · строки 321–325

```
320 Захват лямбды — [this]
322 Возвращает ResetConnectorButton.IsValid() && ResetConnectorButton->IsHovered() ? FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.8f)) : FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.4f))
```

<a id="sym-49078"></a>

## SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c0a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 327 · function

```
SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c0a02()
```

Лямбда AST · строки 327–330

```
326 Захват лямбды — [this]
328 Вызывает Delegates.HandleDisconnectConnector(ConnectorKey)
329 Возвращает FReply::Handled()
```

<a id="sym-49079"></a>

## SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c0b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 336 · function

```
SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c0b02()
```

Лямбда AST · строки 336–340

```
335 Захват лямбды — [this]
337 Возвращает ResetConnectorButton.IsValid() && ResetConnectorButton->IsHovered() ? FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.8f)) : FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.4f))
```

<a id="sym-49080"></a>

## SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c0c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 354 · function

```
SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c0c02()
```

Лямбда AST · строки 354–358

```
353 Захват лямбды — [this]
355 Возвращает UseSelectedButton.IsValid() && UseSelectedButton->IsHovered() ? FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.8f)) : FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.4f))
```

<a id="sym-49081"></a>

## SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c0d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 360 · function

```
SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c0d02()
```

Лямбда AST · строки 360–370

```
359 Захват лямбды — [this]
361 Если (const UModularRig* ModularRig = Delegates.GetModularRig())
363   Объявляет — const TArray<FRigElementKey>& Selected = ModularRig->GetHierarchy()->GetSelectedKeys();
364   Если (Selected.Num() > 0)
366     Вызывает Delegates.HandleResolveConnector(ConnectorKey, Selected)
369 Возвращает FReply::Handled()
```

<a id="sym-49082"></a>

## SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c0e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 376 · function

```
SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c0e02()
```

Лямбда AST · строки 376–380

```
375 Захват лямбды — [this]
377 Возвращает UseSelectedButton.IsValid() && UseSelectedButton->IsHovered() ? FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.8f)) : FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.4f))
```

<a id="sym-49083"></a>

## SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c0f02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 394 · function

```
SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c0f02()
```

Лямбда AST · строки 394–398

```
393 Захват лямбды — [this]
395 Возвращает SelectElementButton.IsValid() && SelectElementButton->IsHovered() ? FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.8f)) : FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.4f))
```

<a id="sym-49084"></a>

## SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c1002

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 400 · function

```
SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c1002()
```

Лямбда AST · строки 400–415

```
399 Захват лямбды — [this]
401 Если (const UModularRig* ModularRig = Delegates.GetModularRig())
403   Объявляет — const FRigElementKeyRedirector& Redirector = ModularRig->GetElementKeyRedirector();
404   Если (const FRigElementKeyRedirector::FKeyArray* TargetKeys = Redirector.FindExternalKey(ConnectorKey))
406     Объявляет — bool bClearSelection = true;
407     Перебор — for(const FRigElementKey& TargetKey : *TargetKeys)
409       Вызывает ModularRig->GetHierarchy()->GetController()->SelectElement(TargetKey, true, bClearSelection)
410       Записывает в bClearSelection значение false
414 Возвращает FReply::Handled()
```

<a id="sym-49085"></a>

## SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c1102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 421 · function

```
SModularRigHierarchyTreeItem::CreateConnectorWidget::__anon583bbf5c1102()
```

Лямбда AST · строки 421–425

```
420 Захват лямбды — [this]
422 Возвращает SelectElementButton.IsValid() && SelectElementButton->IsHovered() ? FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.8f)) : FSlateColor(FLinearColor(1.f, 1.f, 1.f, 0.4f))
```

<a id="sym-49086"></a>

## SModularRigHierarchyTreeItem::CreateModuleClassWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 434 · function

```
TSharedRef<SWidget> SModularRigHierarchyTreeItem::CreateModuleClassWidget()
```

AST · строки 434–449

```
436 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Text(this, &SModularRigHierarchyTreeItem::GetModuleAssetName) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) ]
```

<a id="sym-49087"></a>

## SModularRigHierarchyTreeItem::CreateModuleTagsWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 451 · function

```
TSharedRef<SWidget> SModularRigHierarchyTreeItem::CreateModuleTagsWidget()
```

AST · строки 451–487

```
453 Объявляет — const TScriptInterface<const IRigVMAssetInterface> AssetInterface = GetModuleRigVMAsset();
454 Если (AssetInterface && !AssetInterface->GetAssetVariant().Tags.IsEmpty())
457   Объявляет — const TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
458   Перебор — for (const FRigVMTag& AssetTag : AssetInterface->GetAssetVariant().Tags)
460     Операция — HorizontalBox->AddSlot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(SBorder) .Padding(2.f) .BorderImage(FControlRigEditorStyle::Get().GetBrush(TEXT("ModularRig.Tree.RoundedBox"))) .BorderBackgroundColor(AssetTag.Color.CopyWithNewOpacity(0.45f)) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(FMargin(0.f, 1.f)) [ SNew(STextBlock) .Text(FText::FromString(AssetTag.GetLabel())) .ColorAndOpacity(FSlateColor::UseForeground()) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .ToolTipText(AssetTag.ToolTip) ] ] ]
483   Возвращает HorizontalBox
486 Возвращает SNullWidget::NullWidget
```

<a id="sym-49088"></a>

## SModularRigHierarchyTreeItem::GetModuleNameTooltip

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 489 · function

```
FText SModularRigHierarchyTreeItem::GetModuleNameTooltip() const
```

AST · строки 489–521

```
491 Объявляет — const FText Tooltip = [this]() { constexpr bool bShortName = false; const FText FullName = GetModuleName(bShortName); const UModularRig* ModularRig = Delegates.GetModularRig(); URigHierarchy* Hierarchy = ModularRig ? ModularRig->GetHierarchy() : nullptr; const FRigConnectorElement* ConnectorElement = Hierarchy ? Cast<FRigConnectorElement>(Hierarchy->Find(ConnectorKey)) : nullptr; if (ConnectorElement && !ConnectorElement->Settings.Description.IsEmpty()) { const FText& ConnectorDescription = FText::FromString(ConnectorElement->Settings.Description); return FText::Format(FText::FromString("{0} - {1}"), FullName, ConnectorDescription); } else { return FullName; } }();
511 Объявляет — constexpr bool bShortName = true;
512 Объявляет — const FText ShortName = GetModuleName(bShortName);
513 Если (Tooltip.EqualTo(ShortName))
515   Возвращает FText()
517 Иначе
519   Возвращает Tooltip
```

<a id="sym-49089"></a>

## SModularRigHierarchyTreeItem::GetModuleNameTooltip::__anon583bbf5c1202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 492 · function

```
SModularRigHierarchyTreeItem::GetModuleNameTooltip::__anon583bbf5c1202()
```

Лямбда AST · строки 492–509

```
491 Захват лямбды — [this]
493 Объявляет — constexpr bool bShortName = false;
494 Объявляет — const FText FullName = GetModuleName(bShortName);
496 Объявляет — const UModularRig* ModularRig = Delegates.GetModularRig();
497 Объявляет — URigHierarchy* Hierarchy = ModularRig ? ModularRig->GetHierarchy() : nullptr;
498 Объявляет — const FRigConnectorElement* ConnectorElement = Hierarchy ? Cast<FRigConnectorElement>(Hierarchy->Find(ConnectorKey)) : nullptr;
499 Если (ConnectorElement && !ConnectorElement->Settings.Description.IsEmpty())
502   Объявляет — const FText& ConnectorDescription = FText::FromString(ConnectorElement->Settings.Description);
503   Возвращает FText::Format(FText::FromString("{0} - {1}"), FullName, ConnectorDescription)
505 Иначе
507   Возвращает FullName
```

<a id="sym-49090"></a>

## SModularRigHierarchyTreeItem::GetTargetKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 523 · function

```
TArray<FRigElementKey> SModularRigHierarchyTreeItem::GetTargetKeys() const
```

AST · строки 523–531

```
525 Объявляет — TArray<FRigElementKey> Result;
526 Если (const UModularRig* ModularRig = Delegates.GetModularRig())
528   Записывает в Result значение ModularRig->GetModularRigModel().Connections.FindTargetsFromConnector(ConnectorKey)
530 Возвращает Result
```

<a id="sym-49091"></a>

## SModularRigHierarchyTreeItem::GetModuleName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 533 · function

```
FText SModularRigHierarchyTreeItem::GetModuleName(bool bUseShortName) const
```

AST · строки 533–545

```
535 Если (WeakRigTreeElement.IsValid())
537   Если (bUseShortName)
539     Возвращает (FText::FromName(WeakRigTreeElement.Pin()->GetShortModuleName()))
541   Возвращает (FText::FromName(WeakRigTreeElement.Pin()->GetModuleName()))
544 Возвращает FText::GetEmpty()
```

<a id="sym-49092"></a>

## SModularRigHierarchyTreeItem::GetModuleAssetName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 547 · function

```
FText SModularRigHierarchyTreeItem::GetModuleAssetName() const
```

AST · строки 547–557

```
549 Объявляет — const TScriptInterface<const IRigVMAssetInterface> AssetInterface = GetModuleRigVMAsset();
550 Объявляет — const UObject* AssetObject = AssetInterface ? AssetInterface.GetObject() : nullptr;
551 Если (AssetObject)
553   Возвращает FText::FromString(AssetObject->GetName())
556 Возвращает FText::GetEmpty()
```

<a id="sym-49093"></a>

## SModularRigHierarchyTreeItem::GetModuleRigVMAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.cpp, строка 559 · function

```
const TScriptInterface<const IRigVMEditorAssetInterface> SModularRigHierarchyTreeItem::GetModuleRigVMAsset() const
```

AST · строки 559–585

```
561 Объявляет — const UModularRig* ModularRig = Delegates.GetModularRig();
563 Объявляет — const FRigModuleInstance* Module = ModularRig && WeakRigTreeElement.IsValid() ? ModularRig->FindModule(WeakRigTreeElement.Pin()->GetModuleName()) : nullptr;
567 Объявляет — const UControlRig* ModuleRig = Module ? Module->GetRig() : nullptr;
569 Если (ModuleRig && ModuleRig->GetClass()->ClassGeneratedBy && ModuleRig->GetClass()->ClassGeneratedBy->Implements<URigVMEditorAssetInterface>())
573   Возвращает TScriptInterface<const IRigVMEditorAssetInterface>(ModuleRig->GetClass()->ClassGeneratedBy)
576 Если (ModuleRig)
578   Если (TScriptInterface<IRigVMRuntimeAssetInterface> GeneratedByAsset = ModuleRig->GetGeneratedByAsset())
580     Возвращает TScriptInterface<const IRigVMEditorAssetInterface>(GeneratedByAsset->GetEditorOnlyData())
584 Возвращает nullptr
```

<a id="sym-49094"></a>

## SModularRigHierarchyTreeItem::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.h, строка 25 · prototype

```
void SModularRigHierarchyTreeItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,const TSharedRef<FModularRigHierarchyTreeElement> & InRigTreeElement,const TSharedPtr<SModularRigHierarchyTreeView> & InTreeView,bool bPinned)
```

[Разбор связанной реализации](symbols-0050.md#sym-49060)

<a id="sym-49095"></a>

## SModularRigHierarchyTreeItem::OnConnectorTargetChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.h, строка 32 · prototype

```
bool SModularRigHierarchyTreeItem::OnConnectorTargetChanged(TArray<FRigElementKey> InTargets,const FRigElementKey InConnectorKey)
```

[Разбор связанной реализации](symbols-0050.md#sym-49061)

<a id="sym-49096"></a>

## SModularRigHierarchyTreeItem::OnNameCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.h, строка 34 · prototype

```
void SModularRigHierarchyTreeItem::OnNameCommitted(const FText & InText,ETextCommit::Type InCommitType) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49062)

<a id="sym-49097"></a>

## SModularRigHierarchyTreeItem::OnVerifyNameChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.h, строка 35 · prototype

```
bool SModularRigHierarchyTreeItem::OnVerifyNameChanged(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0050.md#sym-49063)

<a id="sym-49098"></a>

## SModularRigHierarchyTreeItem::GenerateWidgetForColumn

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.h, строка 37 · prototype

```
TSharedRef<SWidget> SModularRigHierarchyTreeItem::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0050.md#sym-49065)

<a id="sym-49099"></a>

## SModularRigHierarchyTreeItem::OnMouseButtonDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.h, строка 41 · prototype

```
FReply SModularRigHierarchyTreeItem::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0050.md#sym-49064)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-49100"></a>

## SModularRigHierarchyTreeItem::CreateModuleNameWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.h, строка 46 · prototype

```
TSharedRef<SWidget> SModularRigHierarchyTreeItem::CreateModuleNameWidget()
```

[Разбор связанной реализации](symbols-0050.md#sym-49066)

Комментарий исходника

```
Creates the widget for the module column
```

<a id="sym-49101"></a>

## SModularRigHierarchyTreeItem::CreateWarningsWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.h, строка 49 · prototype

```
TSharedRef<SWidget> SModularRigHierarchyTreeItem::CreateWarningsWidget()
```

[Разбор связанной реализации](symbols-0050.md#sym-49070)

Комментарий исходника

```
Creates the widget for the warnings column
```

<a id="sym-49102"></a>

## SModularRigHierarchyTreeItem::CreateConnectorWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.h, строка 52 · prototype

```
TSharedRef<SWidget> SModularRigHierarchyTreeItem::CreateConnectorWidget()
```

[Разбор связанной реализации](symbols-0050.md#sym-49074)

Комментарий исходника

```
Creates the widget for the connector column
```

<a id="sym-49103"></a>

## SModularRigHierarchyTreeItem::CreateModuleClassWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.h, строка 55 · prototype

```
TSharedRef<SWidget> SModularRigHierarchyTreeItem::CreateModuleClassWidget()
```

[Разбор связанной реализации](symbols-0050.md#sym-49086)

Комментарий исходника

```
Creates the widget for the module class column
```

<a id="sym-49104"></a>

## SModularRigHierarchyTreeItem::CreateModuleTagsWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.h, строка 58 · prototype

```
TSharedRef<SWidget> SModularRigHierarchyTreeItem::CreateModuleTagsWidget()
```

[Разбор связанной реализации](symbols-0050.md#sym-49087)

Комментарий исходника

```
Creates the widget for the module tags column
```

<a id="sym-49105"></a>

## SModularRigHierarchyTreeItem::GetTargetKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.h, строка 60 · prototype

```
TArray<FRigElementKey> SModularRigHierarchyTreeItem::GetTargetKeys() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49090)

<a id="sym-49106"></a>

## SModularRigHierarchyTreeItem::GetModuleName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.h, строка 63 · prototype

```
FText SModularRigHierarchyTreeItem::GetModuleName(bool bUseShortName) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49091)

Комментарий исходника

```
Returns the name of the module displayed in this row
```

<a id="sym-49107"></a>

## SModularRigHierarchyTreeItem::GetModuleNameTooltip

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.h, строка 66 · prototype

```
FText SModularRigHierarchyTreeItem::GetModuleNameTooltip() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49088)

Комментарий исходника

```
Returns the tooltip displayed when the module name is hovered
```

<a id="sym-49108"></a>

## SModularRigHierarchyTreeItem::GetModuleAssetName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.h, строка 69 · prototype

```
FText SModularRigHierarchyTreeItem::GetModuleAssetName() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49092)

Комментарий исходника

```
Returns the name of the module asset displayed in this row
```

<a id="sym-49109"></a>

## SModularRigHierarchyTreeItem::GetModuleRigVMAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeItem.h, строка 72 · prototype

```
const TScriptInterface<const IRigVMEditorAssetInterface> SModularRigHierarchyTreeItem::GetModuleRigVMAsset() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49093)

Комментарий исходника

```
Returns the rig vm asset of the module displayed in this row, or nullptr if no module blueprint can be found
```

<a id="sym-49110"></a>

## SModularRigHierarchyTreeView::~SModularRigHierarchyTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 25 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS SModularRigHierarchyTreeView::~SModularRigHierarchyTreeView()
```

AST · строки 25–38

```
27 Объявляет — using namespace UE::ControlRigEditor;
30 Если (FRigHierarchyTreePersistentStateStore::IsFeatureEnabled())
32   Объявляет — const UModularRig* ModularRig = WeakViewModel.IsValid() ? WeakViewModel.Pin()->GetModularRig() : nullptr;
33   Если (ModularRig)
35     Вызывает FRigHierarchyTreePersistentStateStore::Get().StorePersistentState(*ModularRig, *this, ViewName)
```

<a id="sym-49111"></a>

## SModularRigHierarchyTreeView::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 41 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void SModularRigHierarchyTreeView::Construct(const FArguments & InArgs,const TSharedRef<FModularRigHierarchyViewModel> & InViewModel,const FName & InViewName)
```

AST · строки 41–84

```
43 Записывает в WeakViewModel значение InViewModel
44 Записывает в ViewName значение InViewName
46 Записывает в Delegates значение InArgs._RigTreeDelegates
47 Записывает в bAutoScrollEnabled значение InArgs._AutoScrollEnabled
48 Записывает в FilterText значение InArgs._FilterText
50 Объявляет — STreeView<TSharedPtr<FModularRigHierarchyTreeElement>>::FArguments SuperArgs;
51 Вызывает SuperArgs.HeaderRow(InArgs._HeaderRow)
52 Вызывает SuperArgs.TreeItemsSource(&RootElements)
53 Вызывает SuperArgs.SelectionMode(ESelectionMode::Multi)
54 Вызывает SuperArgs.OnGenerateRow(this, &SModularRigHierarchyTreeView::MakeTableRowWidget, false)
55 Вызывает SuperArgs.OnGetChildren(this, &SModularRigHierarchyTreeView::HandleGetChildrenForTree)
56 Вызывает SuperArgs.OnSelectionChanged(this, &SModularRigHierarchyTreeView::OnSelectionChanged)
57 Вызывает SuperArgs.OnContextMenuOpening(Delegates.OnContextMenuOpening)
58 Вызывает SuperArgs.HighlightParentNodesForSelection(true)
59 Вызывает SuperArgs.AllowInvisibleItemSelection(true)
60 Вызывает SuperArgs.OnMouseButtonClick(Delegates.OnMouseButtonClick)
61 Вызывает SuperArgs.OnMouseButtonDoubleClick(Delegates.OnMouseButtonDoubleClick)
62 Вызывает SuperArgs.OnSetExpansionRecursive(this, &SModularRigHierarchyTreeView::SetExpansionRecursive)
64 Вызывает SuperArgs.ShouldStackHierarchyHeaders_Lambda([]() -> bool { return UControlRigEditorSettings::Get()->bShowStackedHierarchy; })
67 Вызывает SuperArgs.OnGeneratePinnedRow(this, &SModularRigHierarchyTreeView::MakeTableRowWidget, true)
68 Вызывает SuperArgs.MaxPinnedItems_Lambda([]() -> int32 { return FMath::Max<int32>(1, UControlRigEditorSettings::Get()->MaxStackSize); })
73 Вызывает STreeView<TSharedPtr<FModularRigHierarchyTreeElement>>::Construct(SuperArgs)
75 Если (UModularRigController* ModularRigController = InViewModel->GetModularRigController())
77   Вызывает ModularRigController->OnModified().AddSP(this, &SModularRigHierarchyTreeView::OnModularRigControllerModified)
80 Если (const FControlRigAssetInterfacePtr ControlRigEditorAssetInterface = InViewModel->GetControlRigAssetInterface())
82   Вызывает ControlRigEditorAssetInterface->OnModularRigCompiled().AddSP(this, &SModularRigHierarchyTreeView::OnPostCompileModularRigs)
```

<a id="sym-49112"></a>

## SModularRigHierarchyTreeView::Construct::__anon0987e7880102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 64 · function

```
bool SModularRigHierarchyTreeView::Construct::__anon0987e7880102()
```

Лямбда AST · строки 64–66

```
64 Захват лямбды — []
65 Возвращает UControlRigEditorSettings::Get()->bShowStackedHierarchy
```

<a id="sym-49113"></a>

## SModularRigHierarchyTreeView::Construct::__anon0987e7880202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 69 · function

```
int32 SModularRigHierarchyTreeView::Construct::__anon0987e7880202()
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — []
70 Возвращает FMath::Max<int32>(1, UControlRigEditorSettings::Get()->MaxStackSize)
```

<a id="sym-49114"></a>

## SModularRigHierarchyTreeView::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 86 · function

```
void SModularRigHierarchyTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 86–160

```
88 Вызывает STreeView<TSharedPtr<FModularRigHierarchyTreeElement, ESPMode::ThreadSafe>>::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
90 Объявляет — const FGeometry PaintGeometry = GetPaintSpaceGeometry();
91 Объявляет — const FVector2D MousePosition = FSlateApplication::Get().GetCursorPos();
93 Если (PaintGeometry.IsUnderLocation(MousePosition))
95   Объявляет — const FVector2D WidgetPosition = PaintGeometry.AbsoluteToLocal(MousePosition);
97   Объявляет — static constexpr float SteadyMousePositionTolerance = 5.f;
99   Если (LastMousePosition.Equals(MousePosition, SteadyMousePositionTolerance))
101     Обновляет TimeAtMousePosition операцией += с InDeltaTime
103   Иначе
105     Записывает в LastMousePosition значение MousePosition
106     Записывает в TimeAtMousePosition значение 0.0
109   Объявляет — static constexpr float AutoScrollStartDuration = 0.5f;
110   Объявляет — static constexpr float AutoScrollDistance = 24.f;
111   Объявляет — static constexpr float AutoScrollSpeed = 150.f;
113   Если (TimeAtMousePosition > AutoScrollStartDuration && FSlateApplication::Get().IsDragDropping())
115     Если ((WidgetPosition.Y < AutoScrollDistance) || (WidgetPosition.Y > PaintGeometry.Size.Y - AutoScrollDistance))
117       Если (bAutoScrollEnabled)
119         Объявляет — const bool bScrollUp = (WidgetPosition.Y < AutoScrollDistance);
121         Объявляет — const float DeltaInSlateUnits = (bScrollUp ? -InDeltaTime : InDeltaTime) * AutoScrollSpeed;
122         Вызывает ScrollBy(GetCachedGeometry(), DeltaInSlateUnits, EAllowOverscroll::No)
125     Иначе
127       Объявляет — const TSharedPtr<FModularRigHierarchyTreeElement>* Item = FindItemAtPosition(MousePosition);
128       Если (Item && Item->IsValid())
130         Если (!IsItemExpanded(*Item))
132           Вызывает SetItemExpansion(*Item, true)
139 Если (bRequestRenameSelected)
141   Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda([this](double, float) { TArray<TSharedPtr<FModularRigHierarchyTreeElement>> SelectedItems = GetSelectedItems(); if (SelectedItems.Num() == 1) { SelectedItems[0]->RequestRename(); } return EActiveTimerReturnType::Stop; }))
149   Записывает в bRequestRenameSelected значение false
153 Объявляет — const TSharedPtr<FDragDropOperation> DragDropOp = FSlateApplication::Get().GetDragDroppingContent();
154 Объявляет — const bool bIsDragDropping = DragDropOp.IsValid() && DragDropOp->IsOfType<FModularRigHierarchyElementDragDropOp>();
155 Если (bIsDragDropping)
157   Объявляет — constexpr bool bForceShowSchematicViewport = true;
158   Вызывает ShowSchematicViewportOverride.OverrideDuringDragDrop(bForceShowSchematicViewport)
```

<a id="sym-49115"></a>

## SModularRigHierarchyTreeView::Tick::__anon0987e7880302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 141 · function

```
SModularRigHierarchyTreeView::Tick::__anon0987e7880302(double, float)
```

Лямбда AST · строки 141–148

```
141 Захват лямбды — [this]
142 Объявляет — TArray<TSharedPtr<FModularRigHierarchyTreeElement>> SelectedItems = GetSelectedItems();
143 Если (SelectedItems.Num() == 1)
145   Вызывает SelectedItems[0]->RequestRename()
147 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-49116"></a>

## SModularRigHierarchyTreeView::FindElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 162 · function

```
TSharedPtr<FModularRigHierarchyTreeElement> SModularRigHierarchyTreeView::FindElement(const FString & InElementKey)
```

AST · строки 162–173

```
164 Перебор — for (TSharedPtr<FModularRigHierarchyTreeElement> Root : RootElements)
166   Если (TSharedPtr<FModularRigHierarchyTreeElement> Found = FindElement(InElementKey, Root))
168     Возвращает Found
172 Возвращает TSharedPtr<FModularRigHierarchyTreeElement>()
```

<a id="sym-49117"></a>

## SModularRigHierarchyTreeView::FindElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 175 · function

```
TSharedPtr<FModularRigHierarchyTreeElement> SModularRigHierarchyTreeView::FindElement(const FString & InElementKey,TSharedPtr<FModularRigHierarchyTreeElement> CurrentItem)
```

AST · строки 175–192

```
177 Если (CurrentItem->GetKey() == InElementKey)
179   Возвращает CurrentItem
182 Цикл — for (int32 ChildIndex = 0; ChildIndex < CurrentItem->GetChildren().Num(); ++ChildIndex)
184   Объявляет — TSharedPtr<FModularRigHierarchyTreeElement> Found = FindElement(InElementKey, CurrentItem->GetChildren()[ChildIndex]);
185   Если (Found.IsValid())
187     Возвращает Found
191 Возвращает TSharedPtr<FModularRigHierarchyTreeElement>()
```

<a id="sym-49118"></a>

## SModularRigHierarchyTreeView::AddElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 194 · function

```
bool SModularRigHierarchyTreeView::AddElement(FString InKey,FString InParentKey,bool bApplyFilterText)
```

AST · строки 194–359

```
196 Если (!WeakViewModel.IsValid())
198   Возвращает false
200 Объявляет — const TSharedRef<FModularRigHierarchyViewModel> ViewModel = WeakViewModel.Pin().ToSharedRef();
202 Объявляет — using namespace UE::ControlRigEditor;
204 Если (ElementMap.Contains(InKey))
206   Возвращает false
209 Если (!InKey.IsEmpty())
211   Объявляет — const FString ModulePath = InKey;
213   Объявляет — const UControlRigEditorSettings* Settings = GetDefault<UControlRigEditorSettings>();
214   Объявляет — const bool bModuleClassColumnVisible = !Settings->ModularRigHierarchyHiddenColums.Contains(Column_ModuleClass);
217   Объявляет — bool bFilteredOutModuleClass = !bModuleClassColumnVisible;
218   Объявляет — bool bFilteredOutConnector = false;
220   Объявляет — const FString FilterTextString = FilterText.Get().ToString();
221   Если (!FilterTextString.IsEmpty())
223     Объявляет — FString KeyStringToSearch = InKey;
224     Вызывает FRigHierarchyModulePath(KeyStringToSearch).Split(nullptr, &KeyStringToSearch)
226     Если (!KeyStringToSearch.Contains(FilterTextString, ESearchCase::IgnoreCase))
228       Обновляет bFilteredOutConnector операцией |= с true
231     Если (bModuleClassColumnVisible)
233       Объявляет — const FControlRigAssetSoftReference SoftModuleSource = ViewModel->GetModuleAssetReference(*ModulePath);
234       Если (!SoftModuleSource.IsValid() && !SoftModuleSource.GetPathName().Contains(FilterTextString, ESearchCase::IgnoreCase))
237         Обновляет bFilteredOutModuleClass операцией |= с true
242   Объявляет — TArray<FRigHierarchyModulePath> FilteredConnectors;
243   Если (const UModularRig* ModularRig = Delegates.GetModularRig())
245     Объявляет — const FModularRigModel& Model = ModularRig->GetModularRigModel();
247     Если (const FRigModuleInstance* Module = ModularRig->FindModule(*ModulePath))
249       Если (const UControlRig* ModuleRig = Module->GetRig())
251         Объявляет — const TArray<FRigModuleConnector>& Connectors = ModuleRig->GetAssetReference().GetRigModuleSettings().ExposedConnectors;
253         Перебор — for (const FRigModuleConnector& Connector : Connectors)
255           Если (Connector.IsPrimary())
257             Переходит к следующей итерации — continue;
260           Объявляет — const FRigHierarchyModulePath Key(ModulePath, Connector.Name);
261           Объявляет — bool bShouldFilterByConnectorType = true;
263           Если (!FilterTextString.IsEmpty())
265             Объявляет — const bool bMatchesFilter = Connector.Name.Contains(FilterTextString, ESearchCase::IgnoreCase);
266             Если (bFilteredOutConnector)
268               Если (!bMatchesFilter)
270                 Переходит к следующей итерации — continue;
273             Записывает в bShouldFilterByConnectorType значение !bMatchesFilter
276           Если (bShouldFilterByConnectorType)
278             Если (Delegates.ShouldAlwaysShowConnector(Key.GetPathFName()))
280               Записывает в bShouldFilterByConnectorType значение false
284           Если (bShouldFilterByConnectorType)
286             Объявляет — const bool bIsConnected = Model.Connections.HasConnection(FRigElementKey(Key.GetPathFName(), ERigElementType::Connector));
288             Объявляет — const bool bShowUnresolvedConnectors = Settings->HasAnyModularRigHierarchyConnectorVisibilityFlags(EModularRigHierarchyEditorConnectorVisibilityFlags::ShowUnresolvedConnectors);
289             Объявляет — const bool bShowOptionalConnectors = Settings->HasAnyModularRigHierarchyConnectorVisibilityFlags(EModularRigHierarchyEditorConnectorVisibilityFlags::ShowOptionalConnectors);
290             Объявляет — const bool bShowSecondaryConnectors = Settings->HasAnyModularRigHierarchyConnectorVisibilityFlags(EModularRigHierarchyEditorConnectorVisibilityFlags::ShowSecondaryConnectors);
292             Если (bIsConnected || !bShowUnresolvedConnectors)
294               Если (Connector.IsOptional())
296                 Если (!bShowOptionalConnectors)
298                   Переходит к следующей итерации — continue;
301               Иначе
301                 Если (Connector.IsSecondary())
303                   Если (!bShowSecondaryConnectors)
305                     Переходит к следующей итерации — continue;
311           Вызывает FilteredConnectors.Add(Key)
317   Если (bFilteredOutConnector && bFilteredOutModuleClass && bApplyFilterText && FilteredConnectors.IsEmpty())
322     Возвращает false
325   Объявляет — constexpr bool bIsParentPrimary = true;
326   Объявляет — const TSharedRef<FModularRigHierarchyTreeElement> NewItem = MakeShared<FModularRigHierarchyTreeElement>(ViewModel, InKey, bIsParentPrimary);
328   Вызывает ElementMap.Add(InKey, NewItem)
329   Если (!InParentKey.IsEmpty())
331     Вызывает ParentMap.Add(InKey, InParentKey)
333     Объявляет — TSharedPtr<FModularRigHierarchyTreeElement>* FoundItem = ElementMap.Find(InParentKey);
334     Вызывает check(FoundItem)
335     Вызывает FoundItem->Get()->AddChild(NewItem)
337   Иначе
339     Вызывает RootElements.Add(NewItem)
342   Если (!FRigHierarchyTreePersistentStateStore::IsFeatureEnabled())
344     Вызывает SetItemExpansion(NewItem, true)
347   Перебор — for (const FString& Key : FilteredConnectors)
349     Объявляет — constexpr bool bIsChildPrimary = false;
351     Объявляет — TSharedPtr<FModularRigHierarchyTreeElement> ConnectorItem = MakeShared<FModularRigHierarchyTreeElement>(ViewModel, Key, bIsChildPrimary);
352     Вызывает NewItem->AddChild(ConnectorItem)
353     Вызывает ElementMap.Add(Key, ConnectorItem)
354     Вызывает ParentMap.Add(Key, InKey)
358 Возвращает true
```

<a id="sym-49119"></a>

## SModularRigHierarchyTreeView::AddElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 361 · function

```
bool SModularRigHierarchyTreeView::AddElement(const FRigModuleInstance * InElement,bool bApplyFilterText)
```

AST · строки 361–398

```
363 Вызывает check(InElement)
365 Если (ElementMap.Contains(InElement->Name.ToString()))
367   Возвращает false
370 Объявляет — const UModularRig* ModularRig = Delegates.GetModularRig();
372 Если (!AddElement(InElement->Name.ToString(), FString(), bApplyFilterText))
374   Возвращает false
377 Если (ElementMap.Contains(InElement->Name.ToString()))
379   Если (ModularRig)
381     Объявляет — const FName ParentModuleName = ModularRig->GetParentModuleName(InElement->Name);
382     Если (!ParentModuleName.IsNone())
384       Если (const FRigModuleInstance* ParentElement = ModularRig->FindModule(ParentModuleName))
386         Вызывает AddElement(ParentElement, false)
388         Если (ElementMap.Contains(ParentModuleName.ToString()))
390           Вызывает ReparentElement(InElement->Name.ToString(), ParentModuleName.ToString())
397 Возвращает true
```

<a id="sym-49120"></a>

## SModularRigHierarchyTreeView::AddSpacerElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 400 · function

```
void SModularRigHierarchyTreeView::AddSpacerElement()
```

AST · строки 400–403

```
402 Вызывает AddElement(FString(), FString())
```

<a id="sym-49121"></a>

## SModularRigHierarchyTreeView::ReparentElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 405 · function

```
bool SModularRigHierarchyTreeView::ReparentElement(const FString InKey,const FString InParentKey)
```

AST · строки 405–458

```
407 Если (InKey.IsEmpty() || InKey == InParentKey)
409   Возвращает false
412 Объявляет — TSharedPtr<FModularRigHierarchyTreeElement>* FoundItem = ElementMap.Find(InKey);
413 Если (FoundItem == nullptr)
415   Возвращает false
418 Если (const FString* ExistingParentKey = ParentMap.Find(InKey))
420   Если (*ExistingParentKey == InParentKey)
422     Возвращает false
425   Если (TSharedPtr<FModularRigHierarchyTreeElement>* ExistingParent = ElementMap.Find(*ExistingParentKey))
427     Вызывает (*ExistingParent)->RemoveChild(*FoundItem)
430   Вызывает ParentMap.Remove(InKey)
432 Иначе
434   Если (InParentKey.IsEmpty())
436     Возвращает false
439   Вызывает RootElements.Remove(*FoundItem)
442 Если (!InParentKey.IsEmpty())
444   Вызывает ParentMap.Add(InKey, InParentKey)
446   Объявляет — TSharedPtr<FModularRigHierarchyTreeElement>* FoundParent = ElementMap.Find(InParentKey);
447   Если (FoundParent)
449     Вызывает (*FoundParent)->AddChild(*FoundItem)
452 Иначе
454   Вызывает RootElements.Add(*FoundItem)
457 Возвращает true
```

<a id="sym-49122"></a>

## SModularRigHierarchyTreeView::RefreshTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 460 · function

```
void SModularRigHierarchyTreeView::RefreshTreeView(const bool bRebuildContent,const FOnRigHierarchyTreePersistentStateRestored & OnStateRestored)
```

AST с фрагментами · строки 460–635

```
462 Объявляет — using namespace UE::ControlRigEditor;
464 Если (!WeakViewModel.IsValid())
466   Вызывает OnStateRestored.ExecuteIfBound()
467   Завершает вызов без значения
469 Объявляет — const FModularRigHierarchyScopedSuspendDetailsPanelRefresh SuspendDetailsPanelRefresh(WeakViewModel.Pin().ToSharedRef());
471 Если (FRigHierarchyTreePersistentStateStore::IsFeatureEnabled())
474   Объявляет — const UControlRig* ControlRig = Delegates.GetModularRig();
475   Если (!ControlRig)
477     Вызывает OnStateRestored.ExecuteIfBound()
478     Завершает вызов без значения
481   Обновляет bRebuildContentRequested операцией |= с bRebuildContent
483   Объявляет — const TSharedRef<STreeView<TSharedPtr<FModularRigHierarchyTreeElement>>> ThisAsTreeView = StaticCastSharedRef<STreeView<TSharedPtr<FModularRigHierarchyTreeElement>>>(SharedThis(this));
486   Объявляет — const TSharedPtr<IControlRigBaseEditor> ControlRigEditor = WeakViewModel.IsValid() ? WeakViewModel.Pin()->GetControlRigEditor() : nullptr;
488   Вызывает FRigHierarchyTreePersistentStateStore::Get().RequestTreeRefresh( *ControlRig, ThisAsTreeView, ViewName, ControlRigEditor, FRigHierarchyTreePersistentStateRebuildItemsRequested::CreateLambda( [WeakThis = AsWeak(), this]() { if (!WeakThis.IsValid()) { return; } if (bRebuildContentRequested) { RootElements.Reset(); ElementMap.Reset(); ParentMap.Reset(); const UModularRig* ModularRig = Delegates.GetModularRig(); if (ModularRig) { ModularRig->ForEachModule([&](const FRigModuleInstance* Element) { constexpr bool bApplyFilterText = true; AddElement(Element, bApplyFilterText); return true; }); if (RootElements.Num() > 0) { AddSpacerElement(); } } bRebuildContentRequested = false; } }), OnStateRestored )
529   Завершает вызов без значения
533 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TMap<FString, bool> ExpansionState;
536 Объявляет — TArray<FName> Selection;
538 Если (bRebuildContent)
540   Перебор — for (TPair<FString, TSharedPtr<FModularRigHierarchyTreeElement>> Pair : ElementMap)
542     Записывает в ExpansionState.FindOrAdd(Pair.Key) значение IsItemExpanded(Pair.Value)
546   Вызывает SaveAndClearSparseItemInfos()
548   Вызывает RootElements.Reset()
549   Вызывает ElementMap.Reset()
550   Вызывает ParentMap.Reset()
552   Записывает в Selection значение GetSelectedModuleNames()
555 Если (bRebuildContent)
557   Объявляет — const UModularRig* ModularRig = Delegates.GetModularRig();
558   Если (ModularRig)
560     Вызывает ModularRig->ForEachModule([&](const FRigModuleInstance* Element) { AddElement(Element, true); return true; })
566     Вызывает ModularRig->GetModularRigModel().ForEachModule([&](const FRigModuleReference* Reference) { if (!ModularRig->FindModule(Reference->Name)) { AddElement(Reference->Name.ToString()); } return true; })
576     Если (ExpansionState.Num() < ElementMap.Num())
578       Перебор — for (const TPair<FString, TSharedPtr<FModularRigHierarchyTreeElement>>& Element : ElementMap)
580         Если (!ExpansionState.Contains(Element.Key))
582           Вызывает SetItemExpansion(Element.Value, true)
587     Перебор — for (const auto& Pair : ElementMap)
589       Вызывает RestoreSparseItemInfos(Pair.Value)
592     Если (RootElements.Num() > 0)
594       Вызывает AddSpacerElement()
598 Иначе
600   Если (RootElements.Num()> 0)
604     Вызывает RootElements.RemoveAll([](TSharedPtr<FModularRigHierarchyTreeElement> InElement) { return InElement->GetKey() == FString(); })
608     Вызывает AddSpacerElement()
612 Вызывает RequestTreeRefresh()
614 Объявляет — TGuardValue<bool> Guard(Delegates.bSuspendSelectionDelegate, true);
615 Вызывает ClearSelection()
617 Если (!Selection.IsEmpty())
619   Объявляет — TArray<TSharedPtr<FModularRigHierarchyTreeElement>> SelectedElements;
620   Перебор — for(const FName& SelectedModuleName : Selection)
622     Если (const TSharedPtr<FModularRigHierarchyTreeElement> ElementToSelect = FindElement(SelectedModuleName.ToString()))
624       Вызывает SelectedElements.Add(ElementToSelect)
627   Если (!SelectedElements.IsEmpty())
629     Вызывает SetSelection(SelectedElements, ESelectInfo::OnNavigation)
634 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-49123"></a>

## SModularRigHierarchyTreeView::RefreshTreeView::__anon0987e7880402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 495 · function

```
SModularRigHierarchyTreeView::RefreshTreeView::__anon0987e7880402()
```

Лямбда AST · строки 495–525

```
494 Захват лямбды — [WeakThis = AsWeak(), this]
496 Если (!WeakThis.IsValid())
498   Завершает вызов без значения
501 Если (bRebuildContentRequested)
503   Вызывает RootElements.Reset()
504   Вызывает ElementMap.Reset()
505   Вызывает ParentMap.Reset()
507   Объявляет — const UModularRig* ModularRig = Delegates.GetModularRig();
508   Если (ModularRig)
510     Вызывает ModularRig->ForEachModule([&](const FRigModuleInstance* Element) { constexpr bool bApplyFilterText = true; AddElement(Element, bApplyFilterText); return true; })
517     Если (RootElements.Num() > 0)
519       Вызывает AddSpacerElement()
523   Записывает в bRebuildContentRequested значение false
```

<a id="sym-49124"></a>

## SModularRigHierarchyTreeView::RefreshTreeView::__anon0987e7880402::__anon0987e7880502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 511 · function

```
SModularRigHierarchyTreeView::RefreshTreeView::__anon0987e7880402::__anon0987e7880502(const FRigModuleInstance* Element)
```

Лямбда AST · строки 511–515

```
510 Захват лямбды — [&]
512 Объявляет — constexpr bool bApplyFilterText = true;
513 Вызывает AddElement(Element, bApplyFilterText)
514 Возвращает true
```

<a id="sym-49125"></a>

## SModularRigHierarchyTreeView::RefreshTreeView::__anon0987e7880602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 561 · function

```
SModularRigHierarchyTreeView::RefreshTreeView::__anon0987e7880602(const FRigModuleInstance* Element)
```

Лямбда AST · строки 561–564

```
560 Захват лямбды — [&]
562 Вызывает AddElement(Element, true)
563 Возвращает true
```

<a id="sym-49126"></a>

## SModularRigHierarchyTreeView::RefreshTreeView::__anon0987e7880702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 567 · function

```
SModularRigHierarchyTreeView::RefreshTreeView::__anon0987e7880702(const FRigModuleReference* Reference)
```

Лямбда AST · строки 567–573

```
566 Захват лямбды — [&]
568 Если (!ModularRig->FindModule(Reference->Name))
570   Вызывает AddElement(Reference->Name.ToString())
572 Возвращает true
```

<a id="sym-49127"></a>

## SModularRigHierarchyTreeView::RefreshTreeView::__anon0987e7880802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 605 · function

```
SModularRigHierarchyTreeView::RefreshTreeView::__anon0987e7880802(TSharedPtr<FModularRigHierarchyTreeElement> InElement)
```

Лямбда AST · строки 605–607

```
604 Захват лямбды — []
606 Возвращает InElement->GetKey() == FString()
```

<a id="sym-49128"></a>

## SModularRigHierarchyTreeView::MakeTableRowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 637 · function

```
TSharedRef<ITableRow> SModularRigHierarchyTreeView::MakeTableRowWidget(TSharedPtr<FModularRigHierarchyTreeElement> InItem,const TSharedRef<STableViewBase> & OwnerTable,bool bPinned)
```

AST · строки 637–641

```
640 Возвращает InItem->MakeTreeRowWidget(OwnerTable, InItem.ToSharedRef(), SharedThis(this), bPinned)
```

<a id="sym-49129"></a>

## SModularRigHierarchyTreeView::HandleGetChildrenForTree

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 643 · function

```
void SModularRigHierarchyTreeView::HandleGetChildrenForTree(TSharedPtr<FModularRigHierarchyTreeElement> InItem,TArray<TSharedPtr<FModularRigHierarchyTreeElement>> & OutChildren)
```

AST · строки 643–647

```
646 Записывает в OutChildren значение InItem.Get()->GetChildren()
```

<a id="sym-49130"></a>

## SModularRigHierarchyTreeView::GetSelectedModuleNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 649 · function

```
TArray<FName> SModularRigHierarchyTreeView::GetSelectedModuleNames() const
```

AST · строки 649–661

```
651 Объявляет — TArray<FName> ModuleNames;
652 Объявляет — TArray<TSharedPtr<FModularRigHierarchyTreeElement>> SelectedElements = GetSelectedItems();
653 Перебор — for(const TSharedPtr<FModularRigHierarchyTreeElement>& SelectedElement : SelectedElements)
655   Если (SelectedElement.IsValid())
657     Вызывает ModuleNames.AddUnique(SelectedElement->GetModuleName())
660 Возвращает ModuleNames
```

<a id="sym-49131"></a>

## SModularRigHierarchyTreeView::SetSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 663 · function

```
void SModularRigHierarchyTreeView::SetSelection(const TArray<TSharedPtr<FModularRigHierarchyTreeElement>> & InSelection,const ESelectInfo::Type SelectInfo)
```

AST · строки 663–667

```
665 Вызывает ClearSelection()
666 Вызывает SetItemSelection(InSelection, true, SelectInfo)
```

<a id="sym-49132"></a>

## SModularRigHierarchyTreeView::FindItemAtPosition

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 669 · function

```
const TSharedPtr<FModularRigHierarchyTreeElement> * SModularRigHierarchyTreeView::FindItemAtPosition(FVector2D InScreenSpacePosition) const
```

AST · строки 669–694

```
671 Если (ItemsPanel.IsValid() && SListView<TSharedPtr<FModularRigHierarchyTreeElement>>::HasValidItemsSource())
673   Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
674   Объявляет — const int32 Index = FindChildUnderPosition(ArrangedChildren, InScreenSpacePosition);
675   Если (ArrangedChildren.IsValidIndex(Index))
677     Объявляет — TSharedRef<SModularRigHierarchyTreeItem> ItemWidget = StaticCastSharedRef<SModularRigHierarchyTreeItem>(ArrangedChildren[Index].Widget);
678     Если (ItemWidget->WeakRigTreeElement.IsValid())
680       Объявляет — const FString& Key = ItemWidget->WeakRigTreeElement.Pin()->GetKey();
681       Объявляет — const TSharedPtr<FModularRigHierarchyTreeElement>* ResultPtr = SListView<TSharedPtr<FModularRigHierarchyTreeElement>>::GetItems().FindByPredicate([Key](const TSharedPtr<FModularRigHierarchyTreeElement>& Item) -> bool { return Item->GetKey() == Key; });
686       Если (ResultPtr)
688         Возвращает ResultPtr
693 Возвращает nullptr
```

<a id="sym-49133"></a>

## SModularRigHierarchyTreeView::FindItemAtPosition::__anon0987e7880902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 682 · function

```
bool SModularRigHierarchyTreeView::FindItemAtPosition::__anon0987e7880902(const TSharedPtr<FModularRigHierarchyTreeElement>& Item)
```

Лямбда AST · строки 682–684

```
681 Захват лямбды — [Key]
683 Возвращает Item->GetKey() == Key
```

<a id="sym-49134"></a>

## SModularRigHierarchyTreeView::OnSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 696 · function

```
void SModularRigHierarchyTreeView::OnSelectionChanged(TSharedPtr<FModularRigHierarchyTreeElement> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 696–711

```
698 Если (SelectInfo == ESelectInfo::Direct || bIsPerformingSelection || !WeakViewModel.IsValid())
702   Завершает вызов без значения
705 Объявляет — const TGuardValue<bool> GuardSelection(bIsPerformingSelection, true);
707 Вызывает ClearHighlightedItems()
709 Объявляет — const TArray<FName> NewSelection = GetSelectedModuleNames();
710 Вызывает WeakViewModel.Pin()->SelectModules(NewSelection)
```

<a id="sym-49135"></a>

## SModularRigHierarchyTreeView::OnModularRigControllerModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 713 · function

```
void SModularRigHierarchyTreeView::OnModularRigControllerModified(EModularRigNotification Notif,const FRigModuleReference * Module)
```

AST · строки 713–758

```
715 Выбор ветви — switch (Notif)
717   Ветка EModularRigNotification::ModuleSelected
718   Ветка EModularRigNotification::ModuleDeselected
720     Если (!bIsPerformingSelection && WeakViewModel.IsValid())
723       Объявляет — const TGuardValue<bool> GuardSelection(bIsPerformingSelection, true);
725       Объявляет — const TArray<FName> SelectedModuleNames = WeakViewModel.Pin()->GetSelection();
726       Объявляет — TArray<TSharedPtr<FModularRigHierarchyTreeElement>> NewSelection;
727       Перебор — for (const FName& SelectedModuleName : SelectedModuleNames)
729         Если (const TSharedPtr<FModularRigHierarchyTreeElement> ModuleTreeElement = FindElement(SelectedModuleName.ToString()))
731           Вызывает NewSelection.Add(ModuleTreeElement)
735       Вызывает SetSelection(NewSelection, ESelectInfo::OnNavigation)
737     Выходит из ближайшего цикла или switch — break;
739   Ветка EModularRigNotification::ModuleAdded
740   Ветка EModularRigNotification::ModuleRenamed
741   Ветка EModularRigNotification::ModuleRemoved
742   Ветка EModularRigNotification::ModuleReparented
743   Ветка EModularRigNotification::ModuleReordered
744   Ветка EModularRigNotification::ConnectionChanged
745   Ветка EModularRigNotification::ModuleConfigValueChanged
746   Ветка EModularRigNotification::ModuleShortNameChanged
747   Ветка EModularRigNotification::ModuleClassChanged
749     Вызывает RefreshTreeView()
751     Выходит из ближайшего цикла или switch — break;
753   Ветка default
755     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-49136"></a>

## SModularRigHierarchyTreeView::OnPostCompileModularRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 760 · function

```
void SModularRigHierarchyTreeView::OnPostCompileModularRigs(FRigVMEditorAssetInterfacePtr InBlueprint)
```

AST · строки 760–775

```
762 Вызывает RefreshTreeView()
764 Объявляет — const TSharedPtr<FModularRigHierarchyViewModel> ViewModel = WeakViewModel.IsValid() ? WeakViewModel.Pin() : nullptr;
765 Если (ViewModel.IsValid())
767   Объявляет — TArray<TSharedPtr<FModularRigHierarchyTreeElement>> SelectedElements;
768   Вызывает Algo::Transform(ViewModel->GetSelection(), SelectedElements, [this](const FName& ModuleName) { return FindElement(ModuleName.ToString()); })
773   Вызывает SetSelection(SelectedElements, ESelectInfo::OnNavigation)
```

<a id="sym-49137"></a>

## SModularRigHierarchyTreeView::OnPostCompileModularRigs::__anon0987e7880a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 769 · function

```
SModularRigHierarchyTreeView::OnPostCompileModularRigs::__anon0987e7880a02(const FName& ModuleName)
```

Лямбда AST · строки 769–771

```
768 Захват лямбды — [this]
770 Возвращает FindElement(ModuleName.ToString())
```

<a id="sym-49138"></a>

## SModularRigHierarchyTreeView::SetExpansionRecursive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.cpp, строка 777 · function

```
void SModularRigHierarchyTreeView::SetExpansionRecursive(TSharedPtr<FModularRigHierarchyTreeElement> InElement,bool bShouldBeExpanded)
```

AST · строки 777–785

```
779 Вызывает SetItemExpansion(InElement, bShouldBeExpanded)
781 Цикл — for (int32 ChildIndex = 0; ChildIndex < InElement->GetChildren().Num(); ++ChildIndex)
783   Вызывает SetExpansionRecursive(InElement->GetChildren()[ChildIndex], bShouldBeExpanded)
```

<a id="sym-49139"></a>

## SModularRigHierarchyTreeView::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 38 · function

```
SModularRigHierarchyTreeView::SLATE_BEGIN_ARGS(SModularRigHierarchyTreeView)
```

AST · строки 38–41

```
39 Инициализирует — : _AutoScrollEnabled(false) , _FilterText()
41 Пустое тело функции.
```

<a id="sym-49140"></a>

## SModularRigHierarchyTreeView::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 42 · prototype

```
SModularRigHierarchyTreeView::SLATE_ARGUMENT(TSharedPtr<SHeaderRow>,HeaderRow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-49141"></a>

## SModularRigHierarchyTreeView::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 57 · prototype

```
void SModularRigHierarchyTreeView::Construct(const FArguments & InArgs,const TSharedRef<FModularRigHierarchyViewModel> & ViewModel,const FName & InViewName)
```

[Разбор связанной реализации](symbols-0050.md#sym-49111)

Комментарий исходника

```
Constructs this widget 

@param InArgs			Slate Arguments
@param ViewModel			The model for the Modular Rig Hierarchy View this tree resides in 
@param InViewName		The name of this view to clearly identify it amongst other rig hierarchies in the control rig editor
```

<a id="sym-49142"></a>

## SModularRigHierarchyTreeView::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 60 · prototype

```
void SModularRigHierarchyTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0050.md#sym-49114)

Комментарий исходника

```
Performs auto scroll
```

<a id="sym-49143"></a>

## SModularRigHierarchyTreeView::SaveAndClearSparseItemInfos

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 66 · function

```
void SModularRigHierarchyTreeView::SaveAndClearSparseItemInfos()
```

AST с фрагментами · строки 66–76

```
68 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Only save the info if there is something to save (do not overwrite info with an empty map) if (!SparseItemInfos.IsEmpty())
72 Записывает в OldSparseItemInfos значение SparseItemInfos
74 Вызывает ClearExpandedItems()
75 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-49144"></a>

## SModularRigHierarchyTreeView::RestoreSparseItemInfos

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 80 · function

```
void SModularRigHierarchyTreeView::RestoreSparseItemInfos(TSharedPtr<FModularRigHierarchyTreeElement> ItemPtr)
```

AST с фрагментами · строки 80–93

```
82 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
92 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-49145"></a>

## SModularRigHierarchyTreeView::FindElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 95 · prototype

```
TSharedPtr<FModularRigHierarchyTreeElement> SModularRigHierarchyTreeView::FindElement(const FString & InElementKey)
```

[Разбор связанной реализации](symbols-0050.md#sym-49116)

<a id="sym-49146"></a>

## SModularRigHierarchyTreeView::FindElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 96 · prototype

```
TSharedPtr<FModularRigHierarchyTreeElement> SModularRigHierarchyTreeView::FindElement(const FString & InElementKey,TSharedPtr<FModularRigHierarchyTreeElement> CurrentItem)
```

[Разбор связанной реализации](symbols-0050.md#sym-49117)

<a id="sym-49147"></a>

## SModularRigHierarchyTreeView::AddElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 97 · prototype

```
bool SModularRigHierarchyTreeView::AddElement(FString InKey,FString InParentKey=FString (),bool bApplyFilterText=true)
```

[Разбор связанной реализации](symbols-0050.md#sym-49118)

<a id="sym-49148"></a>

## SModularRigHierarchyTreeView::AddElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 98 · prototype

```
bool SModularRigHierarchyTreeView::AddElement(const FRigModuleInstance * InElement,bool bApplyFilterText)
```

[Разбор связанной реализации](symbols-0050.md#sym-49119)

<a id="sym-49149"></a>

## SModularRigHierarchyTreeView::AddSpacerElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 99 · prototype

```
void SModularRigHierarchyTreeView::AddSpacerElement()
```

[Разбор связанной реализации](symbols-0050.md#sym-49120)

<a id="sym-49150"></a>

## SModularRigHierarchyTreeView::ReparentElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 100 · prototype

```
bool SModularRigHierarchyTreeView::ReparentElement(const FString InKey,const FString InParentKey)
```

[Разбор связанной реализации](symbols-0050.md#sym-49121)

<a id="sym-49151"></a>

## SModularRigHierarchyTreeView::RefreshTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 101 · prototype

```
void SModularRigHierarchyTreeView::RefreshTreeView(const bool bRebuildContent=true,const FOnRigHierarchyTreePersistentStateRestored & OnStateRestored=FOnRigHierarchyTreePersistentStateRestored ())
```

[Разбор связанной реализации](symbols-0050.md#sym-49122)

<a id="sym-49152"></a>

## SModularRigHierarchyTreeView::MakeTableRowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 102 · prototype

```
TSharedRef<ITableRow> SModularRigHierarchyTreeView::MakeTableRowWidget(TSharedPtr<FModularRigHierarchyTreeElement> InItem,const TSharedRef<STableViewBase> & OwnerTable,bool bPinned)
```

[Разбор связанной реализации](symbols-0050.md#sym-49128)

<a id="sym-49153"></a>

## SModularRigHierarchyTreeView::HandleGetChildrenForTree

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 103 · prototype

```
void SModularRigHierarchyTreeView::HandleGetChildrenForTree(TSharedPtr<FModularRigHierarchyTreeElement> InItem,TArray<TSharedPtr<FModularRigHierarchyTreeElement>> & OutChildren)
```

[Разбор связанной реализации](symbols-0050.md#sym-49129)

<a id="sym-49154"></a>

## SModularRigHierarchyTreeView::GetSelectedModuleNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 105 · prototype

```
TArray<FName> SModularRigHierarchyTreeView::GetSelectedModuleNames() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49130)

<a id="sym-49155"></a>

## SModularRigHierarchyTreeView::SetSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 106 · prototype

```
void SModularRigHierarchyTreeView::SetSelection(const TArray<TSharedPtr<FModularRigHierarchyTreeElement>> & InSelection,const ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0050.md#sym-49131)

<a id="sym-49156"></a>

## SModularRigHierarchyTreeView::GetRootElements

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 107 · function

```
const TArray<TSharedPtr<FModularRigHierarchyTreeElement>> & SModularRigHierarchyTreeView::GetRootElements() const
```

Границы Ctags · строки 107–107

```
107 Возвращает RootElements
```

<a id="sym-49157"></a>

## SModularRigHierarchyTreeView::GetRigTreeDelegates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 108 · function

```
FModularRigHierarchyTreeDelegates & SModularRigHierarchyTreeView::GetRigTreeDelegates()
```

Границы Ctags · строки 108–108

```
108 Возвращает Delegates
```

<a id="sym-49158"></a>

## SModularRigHierarchyTreeView::FindItemAtPosition

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 111 · prototype

```
const TSharedPtr<FModularRigHierarchyTreeElement> * SModularRigHierarchyTreeView::FindItemAtPosition(FVector2D InScreenSpacePosition) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49132)

Комментарий исходника

```
Given a position, return the item under that position. If nothing is there, return null.
```

<a id="sym-49159"></a>

## SModularRigHierarchyTreeView::OnSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 115 · prototype

```
void SModularRigHierarchyTreeView::OnSelectionChanged(TSharedPtr<FModularRigHierarchyTreeElement> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0050.md#sym-49134)

Комментарий исходника

```
Called when the tree selection changed
```

<a id="sym-49160"></a>

## SModularRigHierarchyTreeView::OnModularRigControllerModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 118 · prototype

```
void SModularRigHierarchyTreeView::OnModularRigControllerModified(EModularRigNotification Notif,const FRigModuleReference * Module)
```

[Разбор связанной реализации](symbols-0050.md#sym-49135)

Комментарий исходника

```
Called when the modular rig controller was modified
```

<a id="sym-49161"></a>

## SModularRigHierarchyTreeView::OnPostCompileModularRigs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 121 · prototype

```
void SModularRigHierarchyTreeView::OnPostCompileModularRigs(FRigVMEditorAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0050.md#sym-49136)

Комментарий исходника

```
Called after modular rigs were compiled
```

<a id="sym-49162"></a>

## SModularRigHierarchyTreeView::SetExpansionRecursive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SModularRigHierarchyTreeView.h, строка 124 · prototype

```
void SModularRigHierarchyTreeView::SetExpansionRecursive(TSharedPtr<FModularRigHierarchyTreeElement> InItem,bool bShouldBeExpanded)
```

[Разбор связанной реализации](symbols-0050.md#sym-49138)

Комментарий исходника

```
Called when the user shift clicks the expand button, so children are expanded/collapsed along with their parent
```

<a id="sym-49163"></a>

## SRigHierarchyItem::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyItem.cpp, строка 13 · function

```
void SRigHierarchyItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FRigHierarchyTreeElement> InRigTreeElement,TSharedPtr<SRigHierarchyTreeView> InTreeView,const FRigHierarchyTreeDisplaySettings & InSettings,bool bPinned)
```

AST · строки 13–157

```
15 Объявляет — using namespace UE::ControlRigEditor;
17 Записывает в WeakRigTreeElement значение InRigTreeElement
18 Записывает в Delegates значение InTreeView->GetRigTreeDelegates()
19 Объявляет — FRigHierarchyTreeDisplaySettings DisplaySettings = Delegates.GetDisplaySettings();
21 Если (!InRigTreeElement->Key.IsValid())
23   Вызывает STableRow<TSharedPtr<FRigHierarchyTreeElement>>::Construct( STableRow<TSharedPtr<FRigHierarchyTreeElement>>::FArguments() .ShowSelection(false) .OnCanAcceptDrop(Delegates.OnCanAcceptDrop) .OnAcceptDrop(Delegates.OnAcceptDrop) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(200.f) [ SNew(SSpacer) ] ], OwnerTable)
39   Завершает вызов без значения
42 Объявляет — TSharedPtr< SInlineEditableTextBlock > InlineWidget;
43 Объявляет — TSharedPtr< SHorizontalBox > HorizontalBox;
45 Вызывает STableRow<TSharedPtr<FRigHierarchyTreeElement>>::Construct( STableRow<TSharedPtr<FRigHierarchyTreeElement>>::FArguments() .Padding(FMargin(0, 1, 1, 1)) .OnDragDetected(Delegates.OnDragDetected) .OnCanAcceptDrop(Delegates.OnCanAcceptDrop) .OnAcceptDrop(Delegates.OnAcceptDrop) .ShowWires(true) .Content() [ SAssignNew(HorizontalBox, SHorizontalBox) + SHorizontalBox::Slot() .MaxWidth(18) .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 3.f, 0.f)) [ SNew(SImage) .Image_Lambda([this]() -> const FSlateBrush* { if (WeakRigTreeElement.IsValid()) { return WeakRigTreeElement.Pin()->IconBrush; } return nullptr; }) .ColorAndOpacity_Lambda([this]() { if (WeakRigTreeElement.IsValid()) { return WeakRigTreeElement.Pin()->GetIconColor(); } return FSlateColor::UseForeground(); }) .DesiredSizeOverride(FVector2D(16, 16)) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(InlineWidget, SInlineEditableTextBlock) .Text(this, &SRigHierarchyItem::GetNameForUI) .ToolTipText(this, &SRigHierarchyItem::GetItemTooltip) .OnVerifyTextChanged(this, &SRigHierarchyItem::OnVerifyNameChanged) .OnTextCommitted(this, &SRigHierarchyItem::OnNameCommitted) .MultiLine(false) .ColorAndOpacity_Lambda([this]() { if (WeakRigTreeElement.IsValid()) { return WeakRigTreeElement.Pin()->GetTextColor(); } return FSlateColor::UseForeground(); }) ] ], OwnerTable)
104 Объявляет — const bool bHasAnyTags = !InRigTreeElement->ConnectorTags.IsEmpty() || !InRigTreeElement->ConnectorResolveWarningTags.IsEmpty();
105 Если (bHasAnyTags)
107   Операция — HorizontalBox->AddSlot() .FillWidth(1.f) [ SNew(SSpacer) ]
114   Перебор — for (const FRigHierarchyConnectorUnresolvedWarningTag& ConnectorResolveWarningTag : InRigTreeElement->ConnectorResolveWarningTags)
116     Объявляет — SRigHierarchyTagWidget::FArguments Args;
117     Если (!ConnectorResolveWarningTag.MakeTagWidgetArgs(Args))
119       Переходит к следующей итерации — continue;
122     Объявляет — const TSharedRef<SRigHierarchyTagWidget> TagWidget = SArgumentNew(Args, SRigHierarchyTagWidget);
124     Операция — HorizontalBox->AddSlot() .AutoWidth() [ TagWidget ]
131   Перебор — for (const FRigHierarchyValidConnectorTag& ConnectorTag : InRigTreeElement->ConnectorTags)
133     Объявляет — SRigHierarchyTagWidget::FArguments Args;
134     Если (!ConnectorTag.MakeTagWidgetArgs(Args))
136       Переходит к следующей итерации — continue;
139     Объявляет — const TSharedRef<SRigHierarchyTagWidget> TagWidget = SArgumentNew(Args, SRigHierarchyTagWidget);
141     Объявляет — const bool bCanDragDropTag = ConnectorTag.GetTagDisplayMode() == ERigHierarchyConnectorTagDisplayMode::Individual;
142     Если (bCanDragDropTag)
144       Вызывает TagWidget->OnElementKeyDragDetected().BindSP(InTreeView.Get(), &SRigHierarchyTreeView::OnElementKeyTagDragDetected)
147     Операция — HorizontalBox->AddSlot() .Padding(4.f, 0.f, 0.f, 0.f) .AutoWidth() [ TagWidget ]
156 Вызывает InRigTreeElement->OnRenameRequested.BindSP(InlineWidget.Get(), &SInlineEditableTextBlock::EnterEditingMode)
```

<a id="sym-49164"></a>

## SRigHierarchyItem::Construct::__anonb37f5e180102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyItem.cpp, строка 65 · function

```
const FSlateBrush * SRigHierarchyItem::Construct::__anonb37f5e180102()
```

Лямбда AST · строки 65–71

```
64 Захват лямбды — [this]
66 Если (WeakRigTreeElement.IsValid())
68   Возвращает WeakRigTreeElement.Pin()->IconBrush
70 Возвращает nullptr
```

<a id="sym-49165"></a>

## SRigHierarchyItem::Construct::__anonb37f5e180202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyItem.cpp, строка 73 · function

```
SRigHierarchyItem::Construct::__anonb37f5e180202()
```

Лямбда AST · строки 73–79

```
72 Захват лямбды — [this]
74 Если (WeakRigTreeElement.IsValid())
76   Возвращает WeakRigTreeElement.Pin()->GetIconColor()
78 Возвращает FSlateColor::UseForeground()
```

<a id="sym-49166"></a>

## SRigHierarchyItem::Construct::__anonb37f5e180302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyItem.cpp, строка 94 · function

```
SRigHierarchyItem::Construct::__anonb37f5e180302()
```

Лямбда AST · строки 94–100

```
93 Захват лямбды — [this]
95 Если (WeakRigTreeElement.IsValid())
97   Возвращает WeakRigTreeElement.Pin()->GetTextColor()
99 Возвращает FSlateColor::UseForeground()
```

<a id="sym-49167"></a>

## SRigHierarchyItem::GetNameForUI

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyItem.cpp, строка 159 · function

```
FText SRigHierarchyItem::GetNameForUI() const
```

AST · строки 159–162

```
161 Возвращает GetName(Delegates.GetDisplaySettings().NameDisplayMode)
```

<a id="sym-49168"></a>

## SRigHierarchyItem::GetName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyItem.cpp, строка 164 · function

```
FText SRigHierarchyItem::GetName(EElementNameDisplayMode InNameDisplayMode) const
```

AST · строки 164–208

```
166 Объявляет — const TSharedPtr<FRigHierarchyTreeElement> RigTreeElement = WeakRigTreeElement.IsValid() ? WeakRigTreeElement.Pin() : nullptr;
167 Если (!ensureMsgf(RigTreeElement.IsValid(), TEXT("Unexpected view without model")))
169   Возвращает LOCTEXT("DestroyedControlLabel", "Destroyed Control")
172 Если (RigTreeElement->bIsTransient)
174   Возвращает LOCTEXT("TemporaryControlLabel", "Temporary Control")
177 Если (RigTreeElement->bIsAnimationChannel)
179   Возвращает FText::FromName(RigTreeElement->ChannelName)
182 Если (InNameDisplayMode == EElementNameDisplayMode::AssetDefault)
184   Если (const URigHierarchy* Hierarchy = Delegates.GetHierarchy())
186     Если (const UControlRig* ControlRig = Cast<UControlRig>(Hierarchy->GetOuter()))
188       Записывает в InNameDisplayMode значение ControlRig->HierarchySettings.ElementNameDisplayMode
193 Если (InNameDisplayMode == EElementNameDisplayMode::Auto)
195   Если (const URigHierarchy* Hierarchy = Delegates.GetHierarchy())
197     Объявляет — const FRigElementKey& Key = WeakRigTreeElement.Pin()->Key.GetElement();
198     Записывает в InNameDisplayMode значение Hierarchy->HasUniqueShortName(Key.Type, Key.Name) ? EElementNameDisplayMode::ForceShort : EElementNameDisplayMode::ForceLong
202 Если (InNameDisplayMode == EElementNameDisplayMode::ForceShort)
204   Возвращает WeakRigTreeElement.Pin()->ShortName
207 Возвращает WeakRigTreeElement.Pin()->LongName
```

<a id="sym-49169"></a>

## SRigHierarchyItem::GetItemTooltip

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyItem.cpp, строка 210 · function

```
FText SRigHierarchyItem::GetItemTooltip() const
```

AST · строки 210–229

```
212 Если (Delegates.OnRigTreeGetItemToolTip.IsBound())
214   Объявляет — const TOptional<FText> ToolTip = Delegates.OnRigTreeGetItemToolTip.Execute(WeakRigTreeElement.Pin()->Key);
215   Если (ToolTip.IsSet())
217     Возвращает ToolTip.GetValue()
221 Объявляет — const FText FullName = GetName(EElementNameDisplayMode::ForceLong);
222 Объявляет — const FText ShortName = GetName(EElementNameDisplayMode::ForceShort);
223 Если (FullName.EqualTo(ShortName))
225   Возвращает FText()
228 Возвращает FullName
```

<a id="sym-49170"></a>

## SRigHierarchyItem::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyItem.h, строка 18 · prototype

```
void SRigHierarchyItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FRigHierarchyTreeElement> InRigTreeElement,TSharedPtr<SRigHierarchyTreeView> InTreeView,const FRigHierarchyTreeDisplaySettings & InSettings,bool bPinned)
```

[Разбор связанной реализации](symbols-0050.md#sym-49163)

<a id="sym-49171"></a>

## SRigHierarchyItem::OnNameCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyItem.h, строка 19 · prototype

```
void SRigHierarchyItem::OnNameCommitted(const FText & InText,ETextCommit::Type InCommitType) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49243)

<a id="sym-49172"></a>

## SRigHierarchyItem::OnVerifyNameChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyItem.h, строка 20 · prototype

```
bool SRigHierarchyItem::OnVerifyNameChanged(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0050.md#sym-49240)

<a id="sym-49173"></a>

## SRigHierarchyItem::GetBrushForElementType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyItem.h, строка 21 · prototype

```
TPair<const FSlateBrush *,FSlateColor> SRigHierarchyItem::GetBrushForElementType(const URigHierarchy * InHierarchy,const FRigHierarchyKey & InKey)
```

[Разбор связанной реализации](symbols-0050.md#sym-49241)

<a id="sym-49174"></a>

## SRigHierarchyItem::GetColorForControlType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyItem.h, строка 22 · prototype

```
FLinearColor SRigHierarchyItem::GetColorForControlType(ERigControlType InControlType,UEnum * InControlEnum)
```

[Разбор связанной реализации](symbols-0050.md#sym-49242)

<a id="sym-49175"></a>

## SRigHierarchyItem::GetNameForUI

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyItem.h, строка 28 · prototype

```
FText SRigHierarchyItem::GetNameForUI() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49167)

<a id="sym-49176"></a>

## SRigHierarchyItem::GetName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyItem.h, строка 29 · prototype

```
FText SRigHierarchyItem::GetName(EElementNameDisplayMode InNameDisplayMode) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49168)

<a id="sym-49177"></a>

## SRigHierarchyItem::GetItemTooltip

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyItem.h, строка 30 · prototype

```
FText SRigHierarchyItem::GetItemTooltip() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49169)

<a id="sym-49178"></a>

## SRigHierarchySearchableTreeView::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchySearchableTreeView.cpp, строка 9 · function

```
void SRigHierarchySearchableTreeView::Construct(const FArguments & InArgs,const FName & InViewName,const TSharedPtr<IControlRigBaseEditor> & InControlRigEditor)
```

AST · строки 9–46

```
14 Объявляет — FRigHierarchyTreeDelegates TreeDelegates = InArgs._RigTreeDelegates;
15 Записывает в SuperGetRigTreeDisplaySettings значение TreeDelegates.OnGetDisplaySettings
17 Вызывает TreeDelegates.OnGetDisplaySettings.BindSP(this, &SRigHierarchySearchableTreeView::GetDisplaySettings)
19 Объявляет — TSharedPtr<SVerticalBox> VerticalBox;
20 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("SCSEditor.TreePanel")) [ SAssignNew(VerticalBox, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SearchBox, SSearchBox) .InitialText(InArgs._InitialFilterText) .OnTextChanged(this, &SRigHierarchySearchableTreeView::OnFilterTextChanged) ] +SVerticalBox::Slot() [ SNew(SScrollBox) + SScrollBox::Slot() [ SAssignNew(TreeView, SRigHierarchyTreeView, InViewName, InControlRigEditor) .RigTreeDelegates(TreeDelegates) .ForModalWindow(InArgs._ForModalWindow) ] ] ] ]
```

<a id="sym-49179"></a>

## SRigHierarchySearchableTreeView::GetDisplaySettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchySearchableTreeView.cpp, строка 48 · function

```
const FRigHierarchyTreeDisplaySettings & SRigHierarchySearchableTreeView::GetDisplaySettings()
```

Границы Ctags · строки 48–56

```
50 Если (SuperGetRigTreeDisplaySettings.IsBound())
52   Записывает в Settings значение SuperGetRigTreeDisplaySettings.Execute()
54 Записывает в Settings.FilterText значение FilterText
55 Возвращает Settings
```

<a id="sym-49180"></a>

## SRigHierarchySearchableTreeView::OnFilterTextChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchySearchableTreeView.cpp, строка 58 · function

```
void SRigHierarchySearchableTreeView::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 58–62

```
60 Записывает в FilterText значение SearchText
61 Вызывает GetTreeView()->RefreshTreeView()
```

<a id="sym-49181"></a>

## SRigHierarchySearchableTreeView::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchySearchableTreeView.h, строка 18 · function

```
SRigHierarchySearchableTreeView::SLATE_BEGIN_ARGS(SRigHierarchySearchableTreeView)
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-49182"></a>

## SRigHierarchySearchableTreeView::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchySearchableTreeView.h, строка 21 · prototype

```
SRigHierarchySearchableTreeView::SLATE_ARGUMENT(FRigHierarchyTreeDelegates,RigTreeDelegates)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-49183"></a>

## SRigHierarchySearchableTreeView::GetSearchBox

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchySearchableTreeView.h, строка 41 · function

```
TSharedRef<SSearchBox> SRigHierarchySearchableTreeView::GetSearchBox() const
```

Возвращает результат SearchBox.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает SearchBox.ToSharedRef()
```

<a id="sym-49184"></a>

## SRigHierarchySearchableTreeView::GetTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchySearchableTreeView.h, строка 42 · function

```
TSharedRef<SRigHierarchyTreeView> SRigHierarchySearchableTreeView::GetTreeView() const
```

Возвращает результат TreeView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает TreeView.ToSharedRef()
```

<a id="sym-49185"></a>

## SRigHierarchySearchableTreeView::GetDisplaySettings

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchySearchableTreeView.h, строка 43 · prototype

```
const FRigHierarchyTreeDisplaySettings & SRigHierarchySearchableTreeView::GetDisplaySettings()
```

[Разбор связанной реализации](symbols-0050.md#sym-49179)

<a id="sym-49186"></a>

## SRigHierarchySearchableTreeView::OnFilterTextChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchySearchableTreeView.h, строка 47 · prototype

```
void SRigHierarchySearchableTreeView::OnFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0050.md#sym-49180)

<a id="sym-49187"></a>

## SRigHierarchyTagWidget::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTagWidget.cpp, строка 19 · function

```
void SRigHierarchyTagWidget::Construct(const FArguments & InArgs)
```

AST · строки 19–94

```
21 Записывает в Text значение InArgs._Text
22 Записывает в Icon значение InArgs._Icon
23 Записывает в IconColor значение InArgs._IconColor
24 Записывает в Color значение InArgs._Color
25 Записывает в Radius значение InArgs._Radius
26 Записывает в Identifier значение InArgs._Identifier
27 Записывает в bAllowDragDrop значение InArgs._AllowDragDrop
28 Записывает в OnClicked значение InArgs._OnClicked
29 Записывает в OnRenamed значение InArgs._OnRenamed
30 Записывает в OnVerifyRename значение InArgs._OnVerifyRename
32 Вызывает SetVisibility(InArgs._Visibility)
34 Объявляет — const bool bWithIcon = Icon.IsSet() && Icon.Get() != nullptr;
35 Объявляет — const bool bWithText = Text.IsSet() && !Text.Get().IsEmpty();
36 Если (!ensureMsgf(bWithIcon || bWithText, TEXT("Constructing a SRigHierarchyTagWidget that has neither an icon nor a text. This widget will never be visible.")))
38   Завершает вызов без значения
41 Записывает в CombinedPadding значение bWithIcon && bWithText ? FMargin(2.f, 1.f, 2.f, 1.f) : FMargin(1.f)
43 Объявляет — const TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox) .ToolTipText(InArgs._TooltipText);
47 Если (bWithIcon)
49   Объявляет — const EHorizontalAlignment HorizontalAlignment = bWithText ? HAlign_Left : HAlign_Center;
50   Объявляет — const FMargin IconPadding = bWithText ? FMargin(2.f, 1.f, 1.f, 1.f) : FMargin(1.f);
52   Операция — HorizontalBox->AddSlot() .AutoWidth() .HAlign(HorizontalAlignment) .VAlign(VAlign_Center) .Padding(IconPadding) [ SNew(SImage) .Visibility_Lambda([this]() { return Icon.Get() ? EVisibility::Visible : EVisibility::Collapsed; }) .Image(Icon) .ColorAndOpacity(IconColor) .DesiredSizeOverride(InArgs._IconSize) ]
69 Если (bWithText)
71   Объявляет — const EHorizontalAlignment HorizontalAlignment = bWithIcon ? HAlign_Right : HAlign_Center;
72   Объявляет — const FMargin TextPadding = bWithIcon ? FMargin(1.f, 1.f, 2.f, 1.f) : FMargin(1.f);
74   Операция — HorizontalBox->AddSlot() .AutoWidth() .HAlign(HorizontalAlignment) .VAlign(VAlign_Center) .Padding(TextPadding) [ SNew(SInlineEditableTextBlock) .Text(Text) .ColorAndOpacity(InArgs._TextColor) .Font(IDetailLayoutBuilder::GetDetailFont()) .IsReadOnly_Lambda([this](){ return !OnRenamed.IsBound(); }) .OnTextCommitted(this, &SRigHierarchyTagWidget::HandleElementRenamed) .OnVerifyTextChanged(this, &SRigHierarchyTagWidget::HandleVerifyRename) ]
90 Операция — ChildSlot [ HorizontalBox ]
```

<a id="sym-49188"></a>

## SRigHierarchyTagWidget::Construct::__anonaf655f690102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTagWidget.cpp, строка 60 · function

```
SRigHierarchyTagWidget::Construct::__anonaf655f690102()
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [this]
61 Возвращает Icon.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-49189"></a>

## SRigHierarchyTagWidget::Construct::__anonaf655f690202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTagWidget.cpp, строка 84 · function

```
SRigHierarchyTagWidget::Construct::__anonaf655f690202()
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — [this]
84 Возвращает !OnRenamed.IsBound()
```

<a id="sym-49190"></a>

## SRigHierarchyTagWidget::OnPaint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTagWidget.cpp, строка 96 · function

```
int32 SRigHierarchyTagWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 96–113

```
100 Объявляет — const FSlateRoundedBoxBrush RoundedBoxBrush(FLinearColor::White, Radius);
101 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry( AllottedGeometry.GetLocalSize() - CombinedPadding.GetDesiredSize(), FSlateLayoutTransform(FVector2d(CombinedPadding.Left, CombinedPadding.Top)) ), &RoundedBoxBrush, ESlateDrawEffect::NoPixelSnapping, Color.Get() )
112 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-49191"></a>

## SRigHierarchyTagWidget::OnMouseButtonDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTagWidget.cpp, строка 115 · function

```
FReply SRigHierarchyTagWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 115–126

```
117 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
119   Если (OnClicked.IsBound())
121     Вызывает OnClicked.Execute()
123   Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
125 Возвращает FReply::Unhandled()
```

<a id="sym-49192"></a>

## SRigHierarchyTagWidget::OnDragDetected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTagWidget.cpp, строка 128 · function

```
FReply SRigHierarchyTagWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 128–148

```
130 Если (bAllowDragDrop && (Identifier.IsSet() || Identifier.IsBound()))
132   Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && !Identifier.Get().IsEmpty())
134     Объявляет — TSharedRef<FRigHierarchyTagDragDropOp> DragDropOp = FRigHierarchyTagDragDropOp::New(SharedThis(this));
136     Объявляет — FRigElementKey DraggedKey;
137     Вызывает FRigElementKey::StaticStruct()->ImportText(*Identifier.Get(), &DraggedKey, nullptr, EPropertyPortFlags::PPF_None, nullptr, FRigElementKey::StaticStruct()->GetName(), true)
139     Если (DraggedKey.IsValid())
141       Операция — (void)OnElementKeyDragDetectedDelegate.ExecuteIfBound(DraggedKey)
144     Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
147 Возвращает FReply::Unhandled()
```

<a id="sym-49193"></a>

## SRigHierarchyTagWidget::HandleElementRenamed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTagWidget.cpp, строка 150 · function

```
void SRigHierarchyTagWidget::HandleElementRenamed(const FText & InNewName,ETextCommit::Type InCommitType)
```

AST · строки 150–159

```
152 Если (InCommitType == ETextCommit::OnEnter)
154   Если (OnRenamed.IsBound())
156     Вызывает OnRenamed.Execute(InNewName, InCommitType)
```

<a id="sym-49194"></a>

## SRigHierarchyTagWidget::HandleVerifyRename

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTagWidget.cpp, строка 161 · function

```
bool SRigHierarchyTagWidget::HandleVerifyRename(const FText & InText,FText & OutError)
```

AST · строки 161–168

```
163 Если (OnVerifyRename.IsBound())
165   Возвращает OnVerifyRename.Execute(InText, OutError)
167 Возвращает false
```

<a id="sym-49195"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTagWidget.h, строка 11 · prototype

```
DECLARE_DELEGATE_OneParam(FOnRigTreeElementKeyTagDragDetected,const FRigElementKey &)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRigTreeElementKeyTagDragDetected,const FRigElementKey &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-49196"></a>

## SRigHierarchyTagWidget::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTagWidget.h, строка 16 · function

```
SRigHierarchyTagWidget::SLATE_BEGIN_ARGS(SRigHierarchyTagWidget)
```

AST · строки 16–29

```
17 Инициализирует — : _Text() , _TooltipText() , _Icon(nullptr) , _Color(FLinearColor(.2f, .2f, .2f)) , _IconColor(FLinearColor::White) , _TextColor(FLinearColor(.8f, .8f, .8f)) , _Radius(5) , _Identifier() , _AllowDragDrop(false) , _OnClicked() , _OnRenamed() , _OnVerifyRename()
29 Пустое тело функции.
```

<a id="sym-49197"></a>

## SRigHierarchyTagWidget::SLATE_ATTRIBUTE

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTagWidget.h, строка 30 · prototype

```
SRigHierarchyTagWidget::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-49198"></a>

## SRigHierarchyTagWidget::OnPaint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTagWidget.h, строка 46 · prototype

```
int32 SRigHierarchyTagWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49190)

<a id="sym-49199"></a>

## SRigHierarchyTagWidget::OnMouseButtonDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTagWidget.h, строка 47 · prototype

```
FReply SRigHierarchyTagWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0050.md#sym-49191)

<a id="sym-49200"></a>

## SRigHierarchyTagWidget::OnDragDetected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTagWidget.h, строка 48 · prototype

```
FReply SRigHierarchyTagWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0050.md#sym-49192)

<a id="sym-49201"></a>

## SRigHierarchyTagWidget::OnElementKeyDragDetected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTagWidget.h, строка 50 · function

```
FOnRigTreeElementKeyTagDragDetected & SRigHierarchyTagWidget::OnElementKeyDragDetected()
```

Границы Ctags · строки 50–50

```
50 Возвращает OnElementKeyDragDetectedDelegate
```

<a id="sym-49202"></a>

## SRigHierarchyTagWidget::HandleElementRenamed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTagWidget.h, строка 53 · prototype

```
void SRigHierarchyTagWidget::HandleElementRenamed(const FText & InNewName,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0050.md#sym-49193)

<a id="sym-49203"></a>

## SRigHierarchyTagWidget::HandleVerifyRename

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTagWidget.h, строка 54 · prototype

```
bool SRigHierarchyTagWidget::HandleVerifyRename(const FText & InText,FText & OutError)
```

[Разбор связанной реализации](symbols-0050.md#sym-49194)

<a id="sym-49204"></a>

## SRigHierarchyTreeView::~SRigHierarchyTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 22 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS SRigHierarchyTreeView::~SRigHierarchyTreeView()
```

AST · строки 22–37

```
24 Объявляет — using namespace UE::ControlRigEditor;
```

<a id="sym-49205"></a>

## SRigHierarchyTreeView::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 40 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void SRigHierarchyTreeView::Construct(const FArguments & InArgs,const FName & InViewName,const TSharedPtr<IControlRigBaseEditor> & InControlRigEditor)
```

AST · строки 40–80

```
42 Записывает в WeakControlRigEditor значение InControlRigEditor
43 Записывает в ViewName значение InViewName
45 Записывает в Delegates значение InArgs._RigTreeDelegates
46 Записывает в bAutoScrollEnabled значение InArgs._AutoScrollEnabled
47 Записывает в bForModalWindow значение InArgs._ForModalWindow
49 Объявляет — STreeView<TSharedPtr<FRigHierarchyTreeElement>>::FArguments SuperArgs;
50 Вызывает SuperArgs.TreeItemsSource(&RootElements)
51 Вызывает SuperArgs.SelectionMode(ESelectionMode::Multi)
52 Вызывает SuperArgs.OnGenerateRow(this, &SRigHierarchyTreeView::MakeTableRowWidget, false)
53 Вызывает SuperArgs.OnGetChildren(this, &SRigHierarchyTreeView::HandleGetChildrenForTree)
54 Вызывает SuperArgs.OnSelectionChanged(FOnRigTreeSelectionChanged::CreateRaw(&Delegates, &FRigHierarchyTreeDelegates::HandleSelectionChanged))
55 Вызывает SuperArgs.OnContextMenuOpening(Delegates.OnContextMenuOpening)
56 Вызывает SuperArgs.OnMouseButtonClick(Delegates.OnMouseButtonClick)
57 Вызывает SuperArgs.OnMouseButtonDoubleClick(Delegates.OnMouseButtonDoubleClick)
58 Вызывает SuperArgs.OnSetExpansionRecursive(Delegates.OnSetExpansionRecursive)
59 Вызывает SuperArgs.HighlightParentNodesForSelection(true)
60 Вызывает SuperArgs.AllowInvisibleItemSelection(true)
62 Вызывает SuperArgs.ShouldStackHierarchyHeaders_Lambda([]() -> bool { return UControlRigEditorSettings::Get()->bShowStackedHierarchy; })
65 Вызывает SuperArgs.OnGeneratePinnedRow(this, &SRigHierarchyTreeView::MakeTableRowWidget, true)
66 Вызывает SuperArgs.MaxPinnedItems_Lambda([]() -> int32 { return FMath::Max<int32>(1, UControlRigEditorSettings::Get()->MaxStackSize); })
71 Вызывает STreeView<TSharedPtr<FRigHierarchyTreeElement>>::Construct(SuperArgs)
73 Записывает в LastMousePosition значение FVector2D::ZeroVector
74 Записывает в TimeAtMousePosition значение 0.0
76 Если (InArgs._PopulateOnConstruct)
78   Вызывает RefreshTreeView()
```

<a id="sym-49206"></a>

## SRigHierarchyTreeView::Construct::__anon0ca044740102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 62 · function

```
bool SRigHierarchyTreeView::Construct::__anon0ca044740102()
```

Лямбда AST · строки 62–64

```
62 Захват лямбды — []
63 Возвращает UControlRigEditorSettings::Get()->bShowStackedHierarchy
```

<a id="sym-49207"></a>

## SRigHierarchyTreeView::Construct::__anon0ca044740202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 67 · function

```
int32 SRigHierarchyTreeView::Construct::__anon0ca044740202()
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — []
68 Возвращает FMath::Max<int32>(1, UControlRigEditorSettings::Get()->MaxStackSize)
```

<a id="sym-49208"></a>

## SRigHierarchyTreeView::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 82 · function

```
void SRigHierarchyTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 82–134

```
84 Вызывает STreeView<TSharedPtr<FRigHierarchyTreeElement, ESPMode::ThreadSafe>>::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
86 Объявляет — const FGeometry PaintGeometry = GetPaintSpaceGeometry();
87 Объявляет — const FVector2D MousePosition = FSlateApplication::Get().GetCursorPos();
89 Если (PaintGeometry.IsUnderLocation(MousePosition))
91   Объявляет — const FVector2D WidgetPosition = PaintGeometry.AbsoluteToLocal(MousePosition);
93   Объявляет — static constexpr float SteadyMousePositionTolerance = 5.f;
95   Если (LastMousePosition.Equals(MousePosition, SteadyMousePositionTolerance))
97     Обновляет TimeAtMousePosition операцией += с InDeltaTime
99   Иначе
101     Записывает в LastMousePosition значение MousePosition
102     Записывает в TimeAtMousePosition значение 0.0
105   Объявляет — static constexpr float AutoScrollStartDuration = 0.5f;
106   Объявляет — static constexpr float AutoScrollDistance = 24.f;
107   Объявляет — static constexpr float AutoScrollSpeed = 150.f;
109   Если (TimeAtMousePosition > AutoScrollStartDuration && FSlateApplication::Get().IsDragDropping())
111     Если ((WidgetPosition.Y < AutoScrollDistance) || (WidgetPosition.Y > PaintGeometry.Size.Y - AutoScrollDistance))
113       Если (bAutoScrollEnabled)
115         Объявляет — const bool bScrollUp = (WidgetPosition.Y < AutoScrollDistance);
117         Объявляет — const float DeltaInSlateUnits = (bScrollUp ? -InDeltaTime : InDeltaTime) * AutoScrollSpeed;
118         Вызывает ScrollBy(GetCachedGeometry(), DeltaInSlateUnits, EAllowOverscroll::No)
121     Иначе
123       Объявляет — const TSharedPtr<FRigHierarchyTreeElement>* Item = FindItemAtPosition(MousePosition);
124       Если (Item && Item->IsValid())
126         Если (!IsItemExpanded(*Item))
128           Вызывает SetItemExpansion(*Item, true)
```

<a id="sym-49209"></a>

## SRigHierarchyTreeView::FindElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 136 · function

```
TSharedPtr<FRigHierarchyTreeElement> SRigHierarchyTreeView::FindElement(const FRigHierarchyKey & InElementKey) const
```

AST · строки 136–147

```
138 Цикл — for (int32 RootIndex = 0; RootIndex < RootElements.Num(); ++RootIndex)
140   Объявляет — TSharedPtr<FRigHierarchyTreeElement> Found = FindElement(InElementKey, RootElements[RootIndex]);
141   Если (Found.IsValid())
143     Возвращает Found
146 Возвращает TSharedPtr<FRigHierarchyTreeElement>()
```

<a id="sym-49210"></a>

## SRigHierarchyTreeView::FindElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 149 · function

```
TSharedPtr<FRigHierarchyTreeElement> SRigHierarchyTreeView::FindElement(const FRigHierarchyKey & InElementKey,TSharedPtr<FRigHierarchyTreeElement> CurrentItem)
```

AST · строки 149–166

```
151 Если (CurrentItem->Key == InElementKey)
153   Возвращает CurrentItem
156 Цикл — for (int32 ChildIndex = 0; ChildIndex < CurrentItem->Children.Num(); ++ChildIndex)
158   Объявляет — TSharedPtr<FRigHierarchyTreeElement> Found = FindElement(InElementKey, CurrentItem->Children[ChildIndex]);
159   Если (Found.IsValid())
161     Возвращает Found
165 Возвращает TSharedPtr<FRigHierarchyTreeElement>()
```

<a id="sym-49211"></a>

## SRigHierarchyTreeView::AddElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 168 · function

```
bool SRigHierarchyTreeView::AddElement(FRigHierarchyKey InKey,FRigHierarchyKey InParentKey)
```

AST · строки 168–288

```
170 Если (ElementMap.Contains(InKey))
172   Возвращает false
176 Если (InKey.IsElement())
178   Если (const URigHierarchy* Hierarchy = Delegates.GetHierarchy())
180     Если (const FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(InKey.GetElement()))
182       Если (ControlElement->Settings.bIsTransientControl)
184         Возвращает false
190 Объявляет — const FRigHierarchyTreeDisplaySettings& Settings = Delegates.GetDisplaySettings();
191 Объявляет — const bool bSupportsRename = Delegates.OnRenameElement.IsBound();
193 Объявляет — const FString FilteredString = Settings.FilterText.ToString();
194 Объявляет — bool bAnyFilteredOut = Delegates.OnRigTreeIsItemVisible.IsBound();
195 Если (!bAnyFilteredOut)
197   Записывает в bAnyFilteredOut значение !FilteredString.IsEmpty() && InKey.IsValid()
200 Если (!bAnyFilteredOut)
202   Объявляет — TSharedPtr<FRigHierarchyTreeElement> NewItem = MakeShared<FRigHierarchyTreeElement>(InKey, SharedThis(this), bSupportsRename, ERigTreeFilterResult::Shown);
204   Если (InKey.IsValid())
206     Вызывает ElementMap.Add(InKey, NewItem)
207     Если (InParentKey.IsValid())
209       Вызывает ParentMap.Add(InKey, InParentKey)
212     Если (InParentKey.IsValid())
214       Объявляет — TSharedPtr<FRigHierarchyTreeElement>* FoundItem = ElementMap.Find(InParentKey);
215       Вызывает check(FoundItem)
216       Вызывает FoundItem->Get()->Children.Add(NewItem)
218     Иначе
220       Вызывает RootElements.Add(NewItem)
223   Иначе
225     Вызывает RootElements.Add(NewItem)
228 Иначе
230   Объявляет — bool bIsFilteredOut = false;
231   Если (Delegates.OnRigTreeIsItemVisible.IsBound())
233     Записывает в bIsFilteredOut значение !Delegates.OnRigTreeIsItemVisible.Execute(InKey)
236   Объявляет — const URigHierarchy* Hierarchy = Delegates.GetHierarchy();
237   Объявляет — auto GetFirstParent = [Hierarchy](const FRigHierarchyKey& InKey) -> FRigHierarchyKey { if(InKey.IsElement()) { return Hierarchy->GetFirstParent(InKey.GetElement());; } if(InKey.IsComponent()) { return InKey.GetComponent().ElementKey; } return FRigHierarchyKey(); };
250   Объявляет — FString FilteredStringUnderScores = FilteredString.Replace(TEXT(" "), TEXT("_"));
251   Если (!bIsFilteredOut && (InKey.GetName().Contains(FilteredString) || InKey.GetName().Contains(FilteredStringUnderScores)))
253     Объявляет — TSharedPtr<FRigHierarchyTreeElement> NewItem = MakeShared<FRigHierarchyTreeElement>(InKey, SharedThis(this), bSupportsRename, ERigTreeFilterResult::Shown);
254     Вызывает ElementMap.Add(InKey, NewItem)
255     Вызывает RootElements.Add(NewItem)
257     Если (!Settings.bFlattenHierarchyOnFilter && !Settings.bHideParentsOnFilter)
259       Если (Hierarchy)
261         Объявляет — TSharedPtr<FRigHierarchyTreeElement> ChildItem = NewItem;
262         Объявляет — FRigHierarchyKey ParentKey = GetFirstParent(InKey);
263         Цикл с условием — while (ParentKey.IsValid())
265           Если (!ElementMap.Contains(ParentKey))
267             Объявляет — TSharedPtr<FRigHierarchyTreeElement> ParentItem = MakeShared<FRigHierarchyTreeElement>(ParentKey, SharedThis(this), bSupportsRename, ERigTreeFilterResult::ShownDescendant);
268             Вызывает ElementMap.Add(ParentKey, ParentItem)
269             Вызывает RootElements.Add(ParentItem)
271             Вызывает ReparentElement(ChildItem->Key, ParentKey)
273             Записывает в ChildItem значение ParentItem
274             Записывает в ParentKey значение GetFirstParent(ParentKey)
276           Иначе
278             Вызывает ReparentElement(ChildItem->Key, ParentKey)
279             Выходит из ближайшего цикла или switch — break;
287 Возвращает true
```

<a id="sym-49212"></a>

## SRigHierarchyTreeView::AddElement::__anon0ca044740302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 238 · function

```
FRigHierarchyKey SRigHierarchyTreeView::AddElement::__anon0ca044740302(const FRigHierarchyKey& InKey)
```

Лямбда AST · строки 238–248

```
237 Захват лямбды — [Hierarchy]
239 Если (InKey.IsElement())
241   Возвращает Hierarchy->GetFirstParent(InKey.GetElement())
241   Операция — ;
243 Если (InKey.IsComponent())
245   Возвращает InKey.GetComponent().ElementKey
247 Возвращает FRigHierarchyKey()
```

<a id="sym-49213"></a>

## SRigHierarchyTreeView::AddElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 290 · function

```
bool SRigHierarchyTreeView::AddElement(const FRigBaseElement * InElement)
```

AST · строки 290–471

```
292 Объявляет — using namespace UE::ControlRigEditor;
294 Объявляет — const URigHierarchy* Hierarchy = Delegates.GetHierarchy();
295 Объявляет — UControlRig* ControlRig = Hierarchy ? Hierarchy->GetTypedOuter<UControlRig>() : nullptr;
296 Если (!InElement || !Hierarchy || !ControlRig)
300   Возвращает false
303 Объявляет — const bool bAlreadyAdded = ElementMap.Contains(InElement->GetKey());
304 Если (bAlreadyAdded)
306   Возвращает false
309 Объявляет — const FRigHierarchyTreeDisplaySettings& Settings = Delegates.GetDisplaySettings();
311 Если (InElement->GetType() == ERigElementType::Physics || InElement->GetType() == ERigElementType::Curve)
314   Возвращает false
316 Иначе
316   Если (InElement->GetType() == ERigElementType::Bone)
318     Если (!Settings.bShowBones)
320       Возвращает false
323     Объявляет — const FRigBoneElement* BoneElement = CastChecked<FRigBoneElement>(InElement);
324     Если (!Settings.bShowImportedBones && BoneElement->BoneType == ERigBoneType::Imported)
326       Возвращает false
329   Иначе
329     Если (InElement->GetType() == ERigElementType::Null)
331       Если (!Settings.bShowNulls)
333         Возвращает false
336     Иначе
336       Если (InElement->GetType() == ERigElementType::Control)
338         Если (!Settings.bShowControls)
340           Возвращает false
343       Иначе
343         Если (InElement->GetType() == ERigElementType::Reference)
345           Если (!Settings.bShowReferences)
347             Возвращает false
350         Иначе
350           Если (InElement->GetType() == ERigElementType::Socket)
352             Если (!Settings.bShowSockets)
354               Возвращает false
357           Иначе
357             Если (InElement->GetType() == ERigElementType::Connector)
360               Объявляет — const FRigConnectorElement* ConnectorElement = Cast<FRigConnectorElement>(InElement);
361               Если (!ConnectorElement)
363                 Возвращает false
366               Объявляет — FRigElementKeyRedirector& Redirector = ControlRig->GetElementKeyRedirector();
367               Объявляет — FRigElementKeyRedirector::FCachedKeyArray* Cache = Redirector.Find(InElement->GetKey());
368               Если (Cache)
371                 Объявляет — bool bValid = true;
372                 Объявляет — TArray<TSharedRef<FRigHierarchyTreeElement>> TargetElements;
374                 Перебор — for (FCachedRigElement& CachedRigElement : *Cache)
376                   Если (!CachedRigElement.UpdateCache(Hierarchy))
378                     Записывает в bValid значение false
381                   Если (const TSharedPtr<FRigHierarchyTreeElement>* TargetElementPtr = ElementMap.Find(CachedRigElement.GetKey()))
383                     Если (TargetElementPtr->IsValid())
385                       Вызывает TargetElements.Add((*TargetElementPtr).ToSharedRef())
390                 Если (bValid)
392                   Вызывает AddConnectorTagToElements(TargetElements, *ConnectorElement, *ControlRig)
393                   Возвращает true
398 Если (!AddElement(InElement->GetKey(), FRigHierarchyKey()))
400   Возвращает false
403 Если (ElementMap.Contains(InElement->GetKey()))
405   Если (Hierarchy)
407     Если (InElement->GetType() == ERigElementType::Connector)
409       Если (const FRigConnectorElement* Connector = Cast<FRigConnectorElement>(InElement))
411         Вызывает AddConnectorResolveWarningTagToElement(ElementMap.FindChecked(InElement->GetKey()).ToSharedRef(), *Connector, *ControlRig)
415     Объявляет — auto FindParentKey = [&](const FRigBaseElement* InElement) { FRigElementKey ParentKey = Hierarchy->GetFirstParent(InElement->GetKey()); if (InElement->GetType() == ERigElementType::Connector) { ParentKey = Delegates.GetResolvedKey(InElement->GetKey()).GetElement(); if (ParentKey == InElement->GetKey()) { ParentKey.Reset(); } } if (FRigBaseElement* Parent = Hierarchy->GetActiveParent(InElement)) { ParentKey = Parent->GetKey(); } return ParentKey; };
434     Объявляет — FRigElementKey ParentKey = FindParentKey(InElement);
435     Если (ParentKey.IsValid())
437       Объявляет — bool bReparented = false;
438       Тело цикла — do
440         Если (const FRigBaseElement* ParentElement = Hierarchy->Find(ParentKey))
442           Вызывает AddElement(ParentElement)
444           Если (ElementMap.Contains(ParentKey))
446             Вызывает ReparentElement(InElement->GetKey(), ParentKey)
447             Записывает в bReparented значение true
450           Если (!bReparented)
452             Записывает в ParentKey значение FindParentKey(ParentElement)
455         Иначе
457           Вызывает ParentKey.Reset()
438       Условие продолжения — (!bReparented && ParentKey.IsValid())
465 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < InElement->NumComponents(); ComponentIndex++)
467   Вызывает AddComponent(InElement->GetComponent(ComponentIndex))
470 Возвращает true
```

<a id="sym-49214"></a>

## SRigHierarchyTreeView::AddElement::__anon0ca044740402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 416 · function

```
SRigHierarchyTreeView::AddElement::__anon0ca044740402(const FRigBaseElement* InElement)
```

Лямбда AST · строки 416–433

```
415 Захват лямбды — [&]
417 Объявляет — FRigElementKey ParentKey = Hierarchy->GetFirstParent(InElement->GetKey());
418 Если (InElement->GetType() == ERigElementType::Connector)
420   Записывает в ParentKey значение Delegates.GetResolvedKey(InElement->GetKey()).GetElement()
421   Если (ParentKey == InElement->GetKey())
423     Вызывает ParentKey.Reset()
427 Если (FRigBaseElement* Parent = Hierarchy->GetActiveParent(InElement))
429   Записывает в ParentKey значение Parent->GetKey()
432 Возвращает ParentKey
```

<a id="sym-49215"></a>

## SRigHierarchyTreeView::AddComponent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 473 · function

```
bool SRigHierarchyTreeView::AddComponent(const FRigBaseComponent * InComponent)
```

AST · строки 473–494

```
475 Вызывает check(InComponent)
477 Если (ElementMap.Contains(InComponent->GetKey()))
479   Возвращает false
482 Объявляет — const FRigHierarchyTreeDisplaySettings& Settings = Delegates.GetDisplaySettings();
483 Если (!Settings.bShowComponents)
485   Возвращает false
488 Если (!AddElement(InComponent->GetKey(), InComponent->GetElementKey()))
490   Возвращает false
493 Возвращает true
```

<a id="sym-49216"></a>

## SRigHierarchyTreeView::AddSpacerElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 496 · function

```
void SRigHierarchyTreeView::AddSpacerElement()
```

AST · строки 496–499

```
498 Вызывает AddElement(FRigElementKey(), FRigHierarchyKey())
```

<a id="sym-49217"></a>

## SRigHierarchyTreeView::ReparentElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 501 · function

```
bool SRigHierarchyTreeView::ReparentElement(FRigHierarchyKey InKey,FRigHierarchyKey InParentKey)
```

AST · строки 501–569

```
503 Если (!InKey.IsValid() || InKey == InParentKey)
505   Возвращает false
508 Если (InKey.IsElement())
510   Если (InKey.GetElement().Type == ERigElementType::Connector)
512     Возвращает false
516 Объявляет — const FRigHierarchyTreeDisplaySettings& Settings = Delegates.GetDisplaySettings();
518 Объявляет — TSharedPtr<FRigHierarchyTreeElement>* FoundItem = ElementMap.Find(InKey);
519 Если (FoundItem == nullptr)
521   Возвращает false
524 Если (!Settings.FilterText.IsEmpty() && Settings.bFlattenHierarchyOnFilter)
526   Возвращает false
529 Если (const FRigHierarchyKey* ExistingParentKey = ParentMap.Find(InKey))
531   Если (*ExistingParentKey == InParentKey)
533     Возвращает false
536   Если (TSharedPtr<FRigHierarchyTreeElement>* ExistingParent = ElementMap.Find(*ExistingParentKey))
538     Вызывает (*ExistingParent)->Children.Remove(*FoundItem)
541   Вызывает ParentMap.Remove(InKey)
543 Иначе
545   Если (!InParentKey.IsValid())
547     Возвращает false
550   Вызывает RootElements.Remove(*FoundItem)
553 Если (InParentKey.IsValid())
555   Вызывает ParentMap.Add(InKey, InParentKey)
557   Объявляет — TSharedPtr<FRigHierarchyTreeElement>* FoundParent = ElementMap.Find(InParentKey);
558   Если (FoundParent)
560     Вызывает FoundParent->Get()->Children.Add(*FoundItem)
563 Иначе
565   Вызывает RootElements.Add(*FoundItem)
568 Возвращает true
```

<a id="sym-49218"></a>

## SRigHierarchyTreeView::RemoveElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 571 · function

```
bool SRigHierarchyTreeView::RemoveElement(FRigHierarchyKey InKey)
```

AST · строки 571–583

```
573 Объявляет — TSharedPtr<FRigHierarchyTreeElement>* FoundItem = ElementMap.Find(InKey);
574 Если (FoundItem == nullptr)
576   Возвращает false
579 Вызывает ReparentElement(InKey, FRigHierarchyKey())
581 Вызывает RootElements.Remove(*FoundItem)
582 Возвращает ElementMap.Remove(InKey) > 0
```

<a id="sym-49219"></a>

## SRigHierarchyTreeView::RefreshTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 585 · function

```
void SRigHierarchyTreeView::RefreshTreeView(const bool bRebuildContent,const FOnRigHierarchyTreePersistentStateRestored & OnStateRestored)
```

AST с фрагментами · строки 585–892

```
587 Объявляет — using namespace UE::ControlRigEditor;
589 Объявляет — const TSharedPtr<IControlRigBaseEditor> ControlRigEditor = WeakControlRigEditor.IsValid() ? WeakControlRigEditor.Pin() : nullptr;
591 Объявляет — const bool bCanUsePersistentStateStore = !bForModalWindow;
592 Если (bCanUsePersistentStateStore && FRigHierarchyTreePersistentStateStore::IsFeatureEnabled())
596   Объявляет — const URigHierarchy* Hierarchy = Delegates.GetHierarchy();
597   Объявляет — const UControlRig* ControlRig = Hierarchy ? Hierarchy->GetTypedOuter<UControlRig>() : nullptr;
598   Если (!Hierarchy || !ControlRig)
600     Вызывает OnStateRestored.ExecuteIfBound()
601     Завершает вызов без значения
604   Обновляет bRebuildContentRequested операцией |= с bRebuildContent
606   Объявляет — const TSharedRef<STreeView<TSharedPtr<FRigHierarchyTreeElement>>> ThisAsTreeView = StaticCastSharedRef<STreeView<TSharedPtr<FRigHierarchyTreeElement>>>(SharedThis(this));
609   Вызывает FRigHierarchyTreePersistentStateStore::Get().RequestTreeRefresh( *ControlRig, ThisAsTreeView, ViewName, ControlRigEditor, FRigHierarchyTreePersistentStateRebuildItemsRequested::CreateLambda( [WeakThis = AsWeak(), this]() { if (!WeakThis.IsValid()) { return; } if (bRebuildContentRequested) { RootElements.Reset(); ElementMap.Reset(); ParentMap.Reset(); ClearSelection(); const URigHierarchy* Hierarchy = Delegates.GetHierarchy(); if (!Hierarchy) { return; } TArray<const FRigSocketElement*> Sockets; TArray<const FRigConnectorElement*> Connectors; TArray<const FRigBaseElement*> EverythingElse; TMap<const FRigBaseElement*, int32> ElementDepth; Sockets.Reserve(Hierarchy->Num(ERigElementType::Socket)); Connectors.Reserve(Hierarchy->Num(ERigElementType::Connector)); EverythingElse.Reserve(Hierarchy->Num() - Hierarchy->Num(ERigElementType::Socket) - Hierarchy->Num(ERigElementType::Connector)); Hierarchy->Traverse([&](FRigBaseElement* Element, bool& bContinue) { int32& Depth = ElementDepth.Add(Element, 0); if (const FRigBaseElement* ParentElement = Hierarchy->GetFirstParent(Element)) { if (int32* ParentDepth = ElementDepth.Find(ParentElement)) { Depth = *ParentDepth + 1; } } if (const FRigSocketElement* Socket = Cast<FRigSocketElement>(Element)) { Sockets.AddUnique(Socket); } else if (const FRigConnectorElement* Connector = Cast<FRigConnectorElement>(Element)) { Connectors.AddUnique(Connector); } else { EverythingElse.AddUnique(Element); } bContinue = true; }, true, true); // sort the sockets by depth Algo::SortBy(Sockets, [ElementDepth](const FRigSocketElement* Socket) -> int32 { return ElementDepth.FindChecked(Socket); }); for (const FRigSocketElement* Socket : Sockets) { AddElement(Socket); } // add everything but connectors and sockets for (const FRigBaseElement* Element : EverythingElse) { AddElement(Element); } // add all of the connectors. their parent relationship in the tree represents resolve for (const FRigConnectorElement* Connector : Connectors) { AddElement(Connector); } if (Delegates.OnCompareKeys.IsBound()) { Algo::Sort(RootElements, [&](const TSharedPtr<FRigHierarchyTreeElement>& A, const TSharedPtr<FRigHierarchyTreeElement>& B) { return Delegates.OnCompareKeys.Execute(A->Key, B->Key); }); } if (RootElements.Num() > 0) { AddSpacerElement(); } { ClearSelection(); TArray<FRigHierarchyKey> Selection = Delegates.GetSelection(); for (const FRigHierarchyKey& Key : Selection) { for (int32 RootIndex = 0; RootIndex < RootElements.Num(); ++RootIndex) { TSharedPtr<FRigHierarchyTreeElement> Found = FindElement(Key, RootElements[RootIndex]); if (Found.IsValid()) { SetItemSelection(Found, true, ESelectInfo::OnNavigation); } } } } bRebuildContentRequested = false; } }), OnStateRestored )
727   Завершает вызов без значения
731 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bool bDummySuspensionFlag = false;
734 Объявляет — bool* SuspensionFlagPtr = &bDummySuspensionFlag;
735 Если (ControlRigEditor.IsValid())
737   Записывает в SuspensionFlagPtr значение &ControlRigEditor->GetSuspendDetailsPanelRefreshFlag()
739 Объявляет — TGuardValue<bool> SuspendDetailsPanelRefreshGuard(*SuspensionFlagPtr, true);
741 Объявляет — TMap<FRigHierarchyKey, bool> ExpansionState;
743 Если (bRebuildContent)
745   Перебор — for (TPair<FRigHierarchyKey, TSharedPtr<FRigHierarchyTreeElement>> Pair : ElementMap)
747     Записывает в ExpansionState.FindOrAdd(Pair.Key) значение IsItemExpanded(Pair.Value)
751   Вызывает SaveAndClearSparseItemInfos()
753   Вызывает RootElements.Reset()
754   Вызывает ElementMap.Reset()
755   Вызывает ParentMap.Reset()
758 Если (bRebuildContent)
760   Объявляет — const URigHierarchy* Hierarchy = Delegates.GetHierarchy();
761   Если (ensure(Hierarchy))
763     Объявляет — TArray<const FRigSocketElement*> Sockets;
764     Объявляет — TArray<const FRigConnectorElement*> Connectors;
765     Объявляет — TArray<const FRigBaseElement*> EverythingElse;
766     Объявляет — TMap<const FRigBaseElement*, int32> ElementDepth;
767     Вызывает Sockets.Reserve(Hierarchy->Num(ERigElementType::Socket))
768     Вызывает Connectors.Reserve(Hierarchy->Num(ERigElementType::Connector))
769     Вызывает EverythingElse.Reserve(Hierarchy->Num() - Hierarchy->Num(ERigElementType::Socket) - Hierarchy->Num(ERigElementType::Connector))
771     Вызывает Hierarchy->Traverse([&](FRigBaseElement* Element, bool& bContinue) { int32& Depth = ElementDepth.Add(Element, 0); if(const FRigBaseElement* ParentElement = Hierarchy->GetFirstParent(Element)) { if (int32* ParentDepth = ElementDepth.Find(ParentElement)) { Depth = *ParentDepth + 1; } } if(const FRigSocketElement* Socket = Cast<FRigSocketElement>(Element)) { Sockets.AddUnique(Socket); } else if(const FRigConnectorElement* Connector = Cast<FRigConnectorElement>(Element)) { Connectors.AddUnique(Connector); } else { EverythingElse.AddUnique(Element); } bContinue = true; }, true, true)
798     Вызывает Algo::SortBy(Sockets, [ElementDepth](const FRigSocketElement* Socket) -> int32 { return ElementDepth.FindChecked(Socket); })
802     Перебор — for(const FRigSocketElement* Socket : Sockets)
804       Вызывает AddElement(Socket)
808     Перебор — for(const FRigBaseElement* Element : EverythingElse)
810       Вызывает AddElement(Element)
814     Перебор — for(const FRigConnectorElement* Connector : Connectors)
816       Вызывает AddElement(Connector)
820     Если (ExpansionState.Num() == 0)
822       Перебор — for (TSharedPtr<FRigHierarchyTreeElement> RootElement : RootElements)
824         Вызывает SetExpansionRecursive(RootElement, false, true)
827     Иначе
827       Если (ExpansionState.Num() < ElementMap.Num())
829         Перебор — for (const TPair<FRigHierarchyKey, TSharedPtr<FRigHierarchyTreeElement>>& Element : ElementMap)
831           Если (!ExpansionState.Contains(Element.Key))
833             Вызывает SetItemExpansion(Element.Value, true)
838     Перебор — for (const auto& Pair : ElementMap)
840       Вызывает RestoreSparseItemInfos(Pair.Value)
843     Если (Delegates.OnCompareKeys.IsBound())
845       Вызывает Algo::Sort(RootElements, [&](const TSharedPtr<FRigHierarchyTreeElement>& A, const TSharedPtr<FRigHierarchyTreeElement>& B) { return Delegates.OnCompareKeys.Execute(A->Key, B->Key); })
851     Если (RootElements.Num() > 0)
853       Вызывает AddSpacerElement()
857 Иначе
859   Если (RootElements.Num()> 0)
863     Вызывает RootElements.RemoveAll([](TSharedPtr<FRigHierarchyTreeElement> InElement) { return InElement.Get()->Key == FRigElementKey(); })
867     Вызывает AddSpacerElement()
871 Вызывает RequestTreeRefresh()
873 Вызывает ClearSelection()
875 Объявляет — TArray<FRigHierarchyKey> Selection = Delegates.GetSelection();
876 Перебор — for (const FRigHierarchyKey& Key : Selection)
878   Цикл — for (int32 RootIndex = 0; RootIndex < RootElements.Num(); ++RootIndex)
880     Объявляет — TSharedPtr<FRigHierarchyTreeElement> Found = FindElement(Key, RootElements[RootIndex]);
881     Если (Found.IsValid())
883       Вызывает SetItemSelection(Found, true, ESelectInfo::OnNavigation)
889 Вызывает OnStateRestored.ExecuteIfBound()
891 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-49220"></a>

## SRigHierarchyTreeView::RefreshTreeView::__anon0ca044740502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 616 · function

```
SRigHierarchyTreeView::RefreshTreeView::__anon0ca044740502()
```

Лямбда AST · строки 616–723

```
615 Захват лямбды — [WeakThis = AsWeak(), this]
617 Если (!WeakThis.IsValid())
619   Завершает вызов без значения
622 Если (bRebuildContentRequested)
624   Вызывает RootElements.Reset()
625   Вызывает ElementMap.Reset()
626   Вызывает ParentMap.Reset()
627   Вызывает ClearSelection()
629   Объявляет — const URigHierarchy* Hierarchy = Delegates.GetHierarchy();
630   Если (!Hierarchy)
632     Завершает вызов без значения
635   Объявляет — TArray<const FRigSocketElement*> Sockets;
636   Объявляет — TArray<const FRigConnectorElement*> Connectors;
637   Объявляет — TArray<const FRigBaseElement*> EverythingElse;
638   Объявляет — TMap<const FRigBaseElement*, int32> ElementDepth;
639   Вызывает Sockets.Reserve(Hierarchy->Num(ERigElementType::Socket))
640   Вызывает Connectors.Reserve(Hierarchy->Num(ERigElementType::Connector))
641   Вызывает EverythingElse.Reserve(Hierarchy->Num() - Hierarchy->Num(ERigElementType::Socket) - Hierarchy->Num(ERigElementType::Connector))
643   Вызывает Hierarchy->Traverse([&](FRigBaseElement* Element, bool& bContinue) { int32& Depth = ElementDepth.Add(Element, 0); if (const FRigBaseElement* ParentElement = Hierarchy->GetFirstParent(Element)) { if (int32* ParentDepth = ElementDepth.Find(ParentElement)) { Depth = *ParentDepth + 1; } } if (const FRigSocketElement* Socket = Cast<FRigSocketElement>(Element)) { Sockets.AddUnique(Socket); } else if (const FRigConnectorElement* Connector = Cast<FRigConnectorElement>(Element)) { Connectors.AddUnique(Connector); } else { EverythingElse.AddUnique(Element); } bContinue = true; }, true, true)
670   Вызывает Algo::SortBy(Sockets, [ElementDepth](const FRigSocketElement* Socket) -> int32 { return ElementDepth.FindChecked(Socket); })
674   Перебор — for (const FRigSocketElement* Socket : Sockets)
676     Вызывает AddElement(Socket)
680   Перебор — for (const FRigBaseElement* Element : EverythingElse)
682     Вызывает AddElement(Element)
686   Перебор — for (const FRigConnectorElement* Connector : Connectors)
688     Вызывает AddElement(Connector)
691   Если (Delegates.OnCompareKeys.IsBound())
693     Вызывает Algo::Sort(RootElements, [&](const TSharedPtr<FRigHierarchyTreeElement>& A, const TSharedPtr<FRigHierarchyTreeElement>& B) { return Delegates.OnCompareKeys.Execute(A->Key, B->Key); })
699   Если (RootElements.Num() > 0)
701     Вызывает AddSpacerElement()
705   Вызывает ClearSelection()
707   Объявляет — TArray<FRigHierarchyKey> Selection = Delegates.GetSelection();
708   Перебор — for (const FRigHierarchyKey& Key : Selection)
710     Цикл — for (int32 RootIndex = 0; RootIndex < RootElements.Num(); ++RootIndex)
712       Объявляет — TSharedPtr<FRigHierarchyTreeElement> Found = FindElement(Key, RootElements[RootIndex]);
713       Если (Found.IsValid())
715         Вызывает SetItemSelection(Found, true, ESelectInfo::OnNavigation)
721   Записывает в bRebuildContentRequested значение false
```

<a id="sym-49221"></a>

## SRigHierarchyTreeView::RefreshTreeView::__anon0ca044740502::__anon0ca044740602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 644 · function

```
SRigHierarchyTreeView::RefreshTreeView::__anon0ca044740502::__anon0ca044740602(FRigBaseElement* Element, bool& bContinue)
```

Лямбда AST · строки 644–667

```
643 Захват лямбды — [&]
645 Объявляет — int32& Depth = ElementDepth.Add(Element, 0);
646 Если (const FRigBaseElement* ParentElement = Hierarchy->GetFirstParent(Element))
648   Если (int32* ParentDepth = ElementDepth.Find(ParentElement))
650     Записывает в Depth значение *ParentDepth + 1
654 Если (const FRigSocketElement* Socket = Cast<FRigSocketElement>(Element))
656   Вызывает Sockets.AddUnique(Socket)
658 Иначе
658   Если (const FRigConnectorElement* Connector = Cast<FRigConnectorElement>(Element))
660     Вызывает Connectors.AddUnique(Connector)
662   Иначе
664     Вызывает EverythingElse.AddUnique(Element)
666 Записывает в bContinue значение true
```

<a id="sym-49222"></a>

## SRigHierarchyTreeView::RefreshTreeView::__anon0ca044740502::__anon0ca044740702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 671 · function

```
int32 SRigHierarchyTreeView::RefreshTreeView::__anon0ca044740502::__anon0ca044740702(const FRigSocketElement* Socket)
```

Лямбда AST · строки 671–673

```
670 Захват лямбды — [ElementDepth]
672 Возвращает ElementDepth.FindChecked(Socket)
```

<a id="sym-49223"></a>

## SRigHierarchyTreeView::RefreshTreeView::__anon0ca044740502::__anon0ca044740802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 694 · function

```
SRigHierarchyTreeView::RefreshTreeView::__anon0ca044740502::__anon0ca044740802(const TSharedPtr<FRigHierarchyTreeElement>& A, const TSharedPtr<FRigHierarchyTreeElement>& B)
```

Лямбда AST · строки 694–696

```
693 Захват лямбды — [&]
695 Возвращает Delegates.OnCompareKeys.Execute(A->Key, B->Key)
```

<a id="sym-49224"></a>

## SRigHierarchyTreeView::RefreshTreeView::__anon0ca044740902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 772 · function

```
SRigHierarchyTreeView::RefreshTreeView::__anon0ca044740902(FRigBaseElement* Element, bool& bContinue)
```

Лямбда AST · строки 772–795

```
771 Захват лямбды — [&]
773 Объявляет — int32& Depth = ElementDepth.Add(Element, 0);
774 Если (const FRigBaseElement* ParentElement = Hierarchy->GetFirstParent(Element))
776   Если (int32* ParentDepth = ElementDepth.Find(ParentElement))
778     Записывает в Depth значение *ParentDepth + 1
782 Если (const FRigSocketElement* Socket = Cast<FRigSocketElement>(Element))
784   Вызывает Sockets.AddUnique(Socket)
786 Иначе
786   Если (const FRigConnectorElement* Connector = Cast<FRigConnectorElement>(Element))
788     Вызывает Connectors.AddUnique(Connector)
790   Иначе
792     Вызывает EverythingElse.AddUnique(Element)
794 Записывает в bContinue значение true
```

<a id="sym-49225"></a>

## SRigHierarchyTreeView::RefreshTreeView::__anon0ca044740a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 799 · function

```
int32 SRigHierarchyTreeView::RefreshTreeView::__anon0ca044740a02(const FRigSocketElement* Socket)
```

Лямбда AST · строки 799–801

```
798 Захват лямбды — [ElementDepth]
800 Возвращает ElementDepth.FindChecked(Socket)
```

<a id="sym-49226"></a>

## SRigHierarchyTreeView::RefreshTreeView::__anon0ca044740b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 846 · function

```
SRigHierarchyTreeView::RefreshTreeView::__anon0ca044740b02(const TSharedPtr<FRigHierarchyTreeElement>& A, const TSharedPtr<FRigHierarchyTreeElement>& B)
```

Лямбда AST · строки 846–848

```
845 Захват лямбды — [&]
847 Возвращает Delegates.OnCompareKeys.Execute(A->Key, B->Key)
```

<a id="sym-49227"></a>

## SRigHierarchyTreeView::RefreshTreeView::__anon0ca044740c02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 864 · function

```
SRigHierarchyTreeView::RefreshTreeView::__anon0ca044740c02(TSharedPtr<FRigHierarchyTreeElement> InElement)
```

Лямбда AST · строки 864–866

```
863 Захват лямбды — []
865 Возвращает InElement.Get()->Key == FRigElementKey()
```

<a id="sym-49228"></a>

## SRigHierarchyTreeView::SetExpansionRecursive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 894 · function

```
void SRigHierarchyTreeView::SetExpansionRecursive(TSharedPtr<FRigHierarchyTreeElement> InElement,bool bTowardsParent,bool bShouldBeExpanded)
```

AST · строки 894–916

```
897 Вызывает SetItemExpansion(InElement, bShouldBeExpanded)
899 Если (bTowardsParent)
901   Если (const FRigHierarchyKey* ParentKey = ParentMap.Find(InElement->Key))
903     Если (TSharedPtr<FRigHierarchyTreeElement>* ParentItem = ElementMap.Find(*ParentKey))
905       Вызывает SetExpansionRecursive(*ParentItem, bTowardsParent, bShouldBeExpanded)
909 Иначе
911   Цикл — for (int32 ChildIndex = 0; ChildIndex < InElement->Children.Num(); ++ChildIndex)
913     Вызывает SetExpansionRecursive(InElement->Children[ChildIndex], bTowardsParent, bShouldBeExpanded)
```

<a id="sym-49229"></a>

## SRigHierarchyTreeView::MakeTableRowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 918 · function

```
TSharedRef<ITableRow> SRigHierarchyTreeView::MakeTableRowWidget(TSharedPtr<FRigHierarchyTreeElement> InItem,const TSharedRef<STableViewBase> & OwnerTable,bool bPinned)
```

AST · строки 918–923

```
921 Объявляет — const FRigHierarchyTreeDisplaySettings& Settings = Delegates.GetDisplaySettings();
922 Возвращает InItem->MakeTreeRowWidget(OwnerTable, InItem.ToSharedRef(), SharedThis(this), Settings, bPinned)
```

<a id="sym-49230"></a>

## SRigHierarchyTreeView::HandleGetChildrenForTree

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 925 · function

```
void SRigHierarchyTreeView::HandleGetChildrenForTree(TSharedPtr<FRigHierarchyTreeElement> InItem,TArray<TSharedPtr<FRigHierarchyTreeElement>> & OutChildren)
```

AST · строки 925–929

```
928 Записывает в OutChildren значение InItem.Get()->Children
```

<a id="sym-49231"></a>

## SRigHierarchyTreeView::OnElementKeyTagDragDetected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 931 · function

```
void SRigHierarchyTreeView::OnElementKeyTagDragDetected(const FRigElementKey & InDraggedTag)
```

AST · строки 931–934

```
933 Операция — (void)Delegates.OnRigTreeElementKeyTagDragDetected.ExecuteIfBound(InDraggedTag)
```

<a id="sym-49232"></a>

## SRigHierarchyTreeView::GetSelectedKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 936 · function

```
TArray<FRigHierarchyKey> SRigHierarchyTreeView::GetSelectedKeys() const
```

AST · строки 936–945

```
938 Объявляет — TArray<FRigHierarchyKey> Keys;
939 Объявляет — TArray<TSharedPtr<FRigHierarchyTreeElement>> SelectedElements = GetSelectedItems();
940 Перебор — for(const TSharedPtr<FRigHierarchyTreeElement>& SelectedElement : SelectedElements)
942   Вызывает Keys.Add(SelectedElement->Key)
944 Возвращает Keys
```

<a id="sym-49233"></a>

## SRigHierarchyTreeView::FindItemAtPosition

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 947 · function

```
const TSharedPtr<FRigHierarchyTreeElement> * SRigHierarchyTreeView::FindItemAtPosition(FVector2D InScreenSpacePosition) const
```

AST · строки 947–972

```
949 Если (ItemsPanel.IsValid() && SListView<TSharedPtr<FRigHierarchyTreeElement>>::HasValidItemsSource())
951   Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
952   Объявляет — const int32 Index = FindChildUnderPosition(ArrangedChildren, InScreenSpacePosition);
953   Если (ArrangedChildren.IsValidIndex(Index))
955     Объявляет — TSharedRef<SRigHierarchyItem> ItemWidget = StaticCastSharedRef<SRigHierarchyItem>(ArrangedChildren[Index].Widget);
956     Если (ItemWidget->WeakRigTreeElement.IsValid())
958       Объявляет — const FRigHierarchyKey Key = ItemWidget->WeakRigTreeElement.Pin()->Key;
959       Объявляет — const TSharedPtr<FRigHierarchyTreeElement>* ResultPtr = SListView<TSharedPtr<FRigHierarchyTreeElement>>::GetItems().FindByPredicate([Key](const TSharedPtr<FRigHierarchyTreeElement>& Item) -> bool { return Item->Key == Key; });
964       Если (ResultPtr)
966         Возвращает ResultPtr
971 Возвращает nullptr
```

<a id="sym-49234"></a>

## SRigHierarchyTreeView::FindItemAtPosition::__anon0ca044740d02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 960 · function

```
bool SRigHierarchyTreeView::FindItemAtPosition::__anon0ca044740d02(const TSharedPtr<FRigHierarchyTreeElement>& Item)
```

Лямбда AST · строки 960–962

```
959 Захват лямбды — [Key]
961 Возвращает Item->Key == Key
```

<a id="sym-49235"></a>

## SRigHierarchyTreeView::AddConnectorTagToElements

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 974 · function

```
void SRigHierarchyTreeView::AddConnectorTagToElements(const TArray<TSharedRef<FRigHierarchyTreeElement>> TargetElements,const FRigConnectorElement & ConnectorElement,const UControlRig & ControlRig)
```

AST · строки 974–1029

```
979 Объявляет — using namespace UE::ControlRigEditor;
981 Объявляет — const FRigElementKey ConnectorKey = ConnectorElement.GetKey();
983 Объявляет — const ERigHierarchyConnectorTagDisplayMode TagDisplayMode = Delegates.GetTagDisplayMode();
985 Если (TagDisplayMode == ERigHierarchyConnectorTagDisplayMode::Single)
988   Перебор — for (const TSharedRef<FRigHierarchyTreeElement>& TargetElement : TargetElements)
990     Если (TargetElement->ConnectorTags.IsEmpty())
992       Объявляет — const FRigHierarchyValidConnectorTag NewTag = FRigHierarchyValidConnectorTag::BuildTag(TagDisplayMode);
994       Вызывает TargetElement->ConnectorTags.Add(NewTag)
996     Вызывает check(!TargetElement->ConnectorTags.IsEmpty())
998     Вызывает TargetElement->ConnectorTags[0].AddConnector(ControlRig, Delegates.GetDisplaySettings(), ConnectorElement)
1001 Иначе
1001   Если (TagDisplayMode == ERigHierarchyConnectorTagDisplayMode::Individual)
1004     Объявляет — const FRigHierarchyValidConnectorTag ElementTag = FRigHierarchyValidConnectorTag::BuildTag(TagDisplayMode) .AddConnector(ControlRig, Delegates.GetDisplaySettings(), ConnectorElement) .SetOnClicked(FSimpleDelegate::CreateLambda([ConnectorKey, this]() { Delegates.RequestDetailsInspection(ConnectorKey); })) .SetOnRenamed(FOnTextCommitted::CreateLambda([ConnectorKey, this](const FText& InNewName, ETextCommit::Type InCommitType) { (void)Delegates.HandleRenameElement(ConnectorKey, InNewName.ToString()); })) .SetOnVerifyRename(FOnVerifyTextChanged::CreateLambda([ConnectorKey, this](const FText& InText, FText& OutError) { return Delegates.HandleVerifyElementNameChanged(ConnectorKey, InText.ToString(), OutError); }));
1020     Перебор — for (const TSharedRef<FRigHierarchyTreeElement>& TargetElement : TargetElements)
1022       Вызывает TargetElement->ConnectorTags.Add(ElementTag)
1025   Иначе
1027     Вызывает ensureMsgf(0, TEXT("Unhandled enum value"))
```

<a id="sym-49236"></a>

## SRigHierarchyTreeView::AddConnectorTagToElements::__anon0ca044740e02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 1008 · function

```
SRigHierarchyTreeView::AddConnectorTagToElements::__anon0ca044740e02()
```

Лямбда AST · строки 1008–1010

```
1007 Захват лямбды — [ConnectorKey, this]
1009 Вызывает Delegates.RequestDetailsInspection(ConnectorKey)
```

<a id="sym-49237"></a>

## SRigHierarchyTreeView::AddConnectorTagToElements::__anon0ca044740f02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 1012 · function

```
SRigHierarchyTreeView::AddConnectorTagToElements::__anon0ca044740f02(const FText& InNewName, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 1012–1014

```
1011 Захват лямбды — [ConnectorKey, this]
1013 Операция — (void)Delegates.HandleRenameElement(ConnectorKey, InNewName.ToString())
```

<a id="sym-49238"></a>

## SRigHierarchyTreeView::AddConnectorTagToElements::__anon0ca044741002

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 1016 · function

```
SRigHierarchyTreeView::AddConnectorTagToElements::__anon0ca044741002(const FText& InText, FText& OutError)
```

Лямбда AST · строки 1016–1018

```
1015 Захват лямбды — [ConnectorKey, this]
1017 Возвращает Delegates.HandleVerifyElementNameChanged(ConnectorKey, InText.ToString(), OutError)
```

<a id="sym-49239"></a>

## SRigHierarchyTreeView::AddConnectorResolveWarningTagToElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 1031 · function

```
void SRigHierarchyTreeView::AddConnectorResolveWarningTagToElement(const TSharedRef<FRigHierarchyTreeElement> TreeElement,const FRigConnectorElement & ConnectorElement,const UControlRig & ControlRig)
```

AST · строки 1031–1046

```
1036 Объявляет — using namespace UE::ControlRigEditor;
1038 Если (ConnectorElement.IsOptional())
1040   Завершает вызов без значения
1043 Объявляет — const FRigHierarchyConnectorUnresolvedWarningTag NewTag(ControlRig, Delegates.GetDisplaySettings(), ConnectorElement);
1045 Вызывает TreeElement->ConnectorResolveWarningTags.Add(NewTag)
```

<a id="sym-49240"></a>

## SRigHierarchyItem::OnVerifyNameChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 1048 · function

```
bool SRigHierarchyItem::OnVerifyNameChanged(const FText & InText,FText & OutErrorMessage)
```

AST · строки 1048–1053

```
1050 Объявляет — const FString NewName = InText.ToString();
1051 Объявляет — const FRigHierarchyKey OldKey = WeakRigTreeElement.Pin()->Key;
1052 Возвращает Delegates.HandleVerifyElementNameChanged(OldKey, NewName, OutErrorMessage)
```

<a id="sym-49241"></a>

## SRigHierarchyItem::GetBrushForElementType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 1055 · function

```
TPair<const FSlateBrush *,FSlateColor> SRigHierarchyItem::GetBrushForElementType(const URigHierarchy * InHierarchy,const FRigHierarchyKey & InKey)
```

AST · строки 1055–1205

```
1057 Объявляет — static const FSlateBrush* ProxyControlBrush = FControlRigEditorStyle::Get().GetBrush("ControlRig.Tree.ProxyControl");
1058 Объявляет — static const FSlateBrush* ControlBrush = FControlRigEditorStyle::Get().GetBrush("ControlRig.Tree.Control");
1059 Объявляет — static const FSlateBrush* NullBrush = FControlRigEditorStyle::Get().GetBrush("ControlRig.Tree.Null");
1060 Объявляет — static const FSlateBrush* BoneImportedBrush = FControlRigEditorStyle::Get().GetBrush("ControlRig.Tree.BoneImported");
1061 Объявляет — static const FSlateBrush* BoneUserBrush = FControlRigEditorStyle::Get().GetBrush("ControlRig.Tree.BoneUser");
1062 Объявляет — static const FSlateBrush* PhysicsBrush = FControlRigEditorStyle::Get().GetBrush("ControlRig.Tree.RigidBody");
1063 Объявляет — static const FSlateBrush* SocketOpenBrush = FControlRigEditorStyle::Get().GetBrush("ControlRig.Tree.Socket_Open");
1064 Объявляет — static const FSlateBrush* SocketClosedBrush = FControlRigEditorStyle::Get().GetBrush("ControlRig.Tree.Socket_Closed");
1065 Объявляет — static const FSlateBrush* PrimaryConnectorBrush = FControlRigEditorStyle::Get().GetBrush("ControlRig.ConnectorPrimary");
1066 Объявляет — static const FSlateBrush* SecondaryConnectorBrush = FControlRigEditorStyle::Get().GetBrush("ControlRig.ConnectorSecondary");
1067 Объявляет — static const FSlateBrush* OptionalConnectorBrush = FControlRigEditorStyle::Get().GetBrush("ControlRig.ConnectorOptional");
1069 Объявляет — const FSlateBrush* Brush = nullptr;
1070 Объявляет — FSlateColor Color = FSlateColor::UseForeground();
1072 Если (!InHierarchy)
1074   Записывает в Brush значение FAppStyle::Get().GetBrush("Icons.Warning")
1075   Записывает в Color значение FAppStyle::Get().GetSlateColor("Colors.AccentYellow")
1077 Иначе
1077   Если (InKey.IsElement())
1079     Выбор ветви — switch (InKey.GetElement().Type)
1081       Ветка ERigElementType::Control
1083         Если (const FRigControlElement* Control = InHierarchy->Find<FRigControlElement>(InKey.GetElement()))
1085           Объявляет — FLinearColor ShapeColor = FLinearColor::White;
1087           Если (Control->Settings.SupportsShape())
1089             Если (Control->Settings.AnimationType == ERigControlAnimationType::ProxyControl)
1091               Записывает в Brush значение ProxyControlBrush
1093             Иначе
1095               Записывает в Brush значение ControlBrush
1097             Записывает в ShapeColor значение Control->Settings.ShapeColor
1099           Иначе
1101             Объявляет — static const FLazyName TypeIcon(TEXT("Kismet.VariableList.TypeIcon"));
1102             Записывает в Brush значение FAppStyle::GetBrush(TypeIcon)
1103             Записывает в ShapeColor значение GetColorForControlType(Control->Settings.ControlType, Control->Settings.ControlEnum)
1107           Записывает в ShapeColor.A значение 1.f
1108           Записывает в Color значение FSlateColor(ShapeColor)
1110         Иначе
1112           Записывает в Brush значение ControlBrush
1114         Выходит из ближайшего цикла или switch — break;
1116       Ветка ERigElementType::Null
1118         Записывает в Brush значение NullBrush
1119         Выходит из ближайшего цикла или switch — break;
1121       Ветка ERigElementType::Bone
1123         Объявляет — ERigBoneType BoneType = ERigBoneType::User;
1125         Если (InHierarchy)
1127           Объявляет — const FRigBoneElement* BoneElement = InHierarchy->Find<FRigBoneElement>(InKey.GetElement());
1128           Если (BoneElement)
1130             Записывает в BoneType значение BoneElement->BoneType
1134         Выбор ветви — switch (BoneType)
1136           Ветка ERigBoneType::Imported
1138             Записывает в Brush значение BoneImportedBrush
1139             Выходит из ближайшего цикла или switch — break;
1141           Ветка ERigBoneType::User
1142           Ветка default
1144             Записывает в Brush значение BoneUserBrush
1145             Выходит из ближайшего цикла или switch — break;
1149         Выходит из ближайшего цикла или switch — break;
1151       Ветка ERigElementType::Physics
1153         Записывает в Brush значение PhysicsBrush
1154         Выходит из ближайшего цикла или switch — break;
1156       Ветка ERigElementType::Reference
1157       Ветка ERigElementType::Socket
1159         Записывает в Brush значение SocketOpenBrush
1161         Если (UControlRig* ControlRig = Cast<UControlRig>(InHierarchy->GetOuter()))
1163           Если (const FRigElementKey* ConnectorKey = ControlRig->GetElementKeyRedirector().FindReverse(InKey.GetElement()))
1165             Если (ConnectorKey->Type == ERigElementType::Connector)
1167               Записывает в Brush значение SocketClosedBrush
1172         Если (const FRigSocketElement* Socket = InHierarchy->Find<FRigSocketElement>(InKey.GetElement()))
1174           Записывает в Color значение Socket->GetColor(InHierarchy)
1176         Выходит из ближайшего цикла или switch — break;
1178       Ветка ERigElementType::Connector
1180         Записывает в Brush значение PrimaryConnectorBrush
1181         Если (const FRigConnectorElement* Connector = InHierarchy->Find<FRigConnectorElement>(InKey.GetElement()))
1183           Если (!Connector->IsPrimary())
1185             Записывает в Brush значение Connector->IsOptional() ? OptionalConnectorBrush : SecondaryConnectorBrush
1188         Выходит из ближайшего цикла или switch — break;
1190       Ветка default
1192         Выходит из ближайшего цикла или switch — break;
1196   Иначе
1196     Если (InKey.IsComponent())
1198       Если (const FRigBaseComponent* Component = InHierarchy->FindComponent(InKey.GetComponent()))
1200         Записывает в Brush значение Component->GetIconForUI().GetIcon()
1204 Возвращает TPair<const FSlateBrush*, FSlateColor>(Brush, Color)
```

<a id="sym-49242"></a>

## SRigHierarchyItem::GetColorForControlType

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 1207 · function

```
FLinearColor SRigHierarchyItem::GetColorForControlType(ERigControlType InControlType,UEnum * InControlEnum)
```

AST · строки 1207–1266

```
1209 Объявляет — FEdGraphPinType PinType;
1210 Выбор ветви — switch(InControlType)
1212   Ветка ERigControlType::Bool
1214     Записывает в PinType значение RigVMTypeUtils::PinTypeFromCPPType(RigVMTypeUtils::BoolTypeName, nullptr)
1215     Выходит из ближайшего цикла или switch — break;
1217   Ветка ERigControlType::Float
1218   Ветка ERigControlType::ScaleFloat
1220     Записывает в PinType значение RigVMTypeUtils::PinTypeFromCPPType(RigVMTypeUtils::FloatTypeName, nullptr)
1221     Выходит из ближайшего цикла или switch — break;
1223   Ветка ERigControlType::Integer
1225     Если (InControlEnum)
1227       Записывает в PinType значение RigVMTypeUtils::PinTypeFromCPPType(NAME_None, InControlEnum)
1229     Иначе
1231       Записывает в PinType значение RigVMTypeUtils::PinTypeFromCPPType(RigVMTypeUtils::Int32TypeName, nullptr)
1233     Выходит из ближайшего цикла или switch — break;
1235   Ветка ERigControlType::Vector2D
1237     Объявляет — UScriptStruct* Struct = TBaseStructure<FVector2D>::Get();
1238     Записывает в PinType значение RigVMTypeUtils::PinTypeFromCPPType(*RigVMTypeUtils::GetUniqueStructTypeName(Struct), Struct)
1239     Выходит из ближайшего цикла или switch — break;
1241   Ветка ERigControlType::Position
1242   Ветка ERigControlType::Scale
1244     Объявляет — UScriptStruct* Struct = TBaseStructure<FVector>::Get();
1245     Записывает в PinType значение RigVMTypeUtils::PinTypeFromCPPType(*RigVMTypeUtils::GetUniqueStructTypeName(Struct), Struct)
1246     Выходит из ближайшего цикла или switch — break;
1248   Ветка ERigControlType::Rotator
1250     Объявляет — UScriptStruct* Struct = TBaseStructure<FRotator>::Get();
1251     Записывает в PinType значение RigVMTypeUtils::PinTypeFromCPPType(*RigVMTypeUtils::GetUniqueStructTypeName(Struct), Struct)
1252     Выходит из ближайшего цикла или switch — break;
1254   Ветка ERigControlType::Transform
1255   Ветка ERigControlType::TransformNoScale
1256   Ветка ERigControlType::EulerTransform
1257   Ветка default
1259     Объявляет — UScriptStruct* Struct = TBaseStructure<FTransform>::Get();
1260     Записывает в PinType значение RigVMTypeUtils::PinTypeFromCPPType(*RigVMTypeUtils::GetUniqueStructTypeName(Struct), Struct)
1261     Выходит из ближайшего цикла или switch — break;
1264 Объявляет — const UControlRigGraphSchema* Schema = GetDefault<UControlRigGraphSchema>();
1265 Возвращает Schema->GetPinTypeColor(PinType)
```

<a id="sym-49243"></a>

## SRigHierarchyItem::OnNameCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.cpp, строка 1268 · function

```
void SRigHierarchyItem::OnNameCommitted(const FText & InText,ETextCommit::Type InCommitType) const
```

AST · строки 1268–1289

```
1272 Если (InCommitType == ETextCommit::OnEnter)
1274   Объявляет — FString NewName = InText.ToString();
1275   Объявляет — const FRigHierarchyKey OldKey = WeakRigTreeElement.Pin()->Key;
1277   Объявляет — const FName NewSanitizedName = Delegates.HandleRenameElement(OldKey, NewName);
1278   Если (NewSanitizedName.IsNone())
1280     Завершает вызов без значения
1282   Записывает в NewName значение NewSanitizedName.ToString()
1284   Если (WeakRigTreeElement.IsValid())
1286     Вызывает WeakRigTreeElement.Pin()->Key.SetName(*NewName)
```

<a id="sym-49244"></a>

## SRigHierarchyTreeView::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 24 · function

```
SRigHierarchyTreeView::SLATE_BEGIN_ARGS(SRigHierarchyTreeView)
```

AST · строки 24–28

```
25 Инициализирует — : _AutoScrollEnabled(false) , _PopulateOnConstruct(false) , _ForModalWindow(false)
28 Пустое тело функции.
```

<a id="sym-49245"></a>

## SRigHierarchyTreeView::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 29 · prototype

```
SRigHierarchyTreeView::SLATE_ARGUMENT(FRigHierarchyTreeDelegates,RigTreeDelegates)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-49246"></a>

## SRigHierarchyTreeView::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 47 · prototype

```
void SRigHierarchyTreeView::Construct(const FArguments & InArgs,const FName & InViewName,const TSharedPtr<IControlRigBaseEditor> & InControlRigEditor=nullptr)
```

[Разбор связанной реализации](symbols-0050.md#sym-49205)

Комментарий исходника

```
Constructs this widget 

@param InArgs				Slate Arguments
@param InViewName			The name of this view to clearly identify it amongst other rig hierarchies in the control rig editor
@param InControlRigEditor	(optional) The editor that displays this widget. When set, supends details updates during tree refresh.
```

<a id="sym-49247"></a>

## SRigHierarchyTreeView::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 53 · prototype

```
void SRigHierarchyTreeView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0050.md#sym-49208)

Комментарий исходника

```
Performs auto scroll
```

<a id="sym-49248"></a>

## SRigHierarchyTreeView::OnFocusReceived

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 55 · function

```
FReply SRigHierarchyTreeView::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 55–62

```
57 Объявляет — FReply Reply = STreeView<TSharedPtr<FRigHierarchyTreeElement>>::OnFocusReceived(MyGeometry, InFocusEvent);
59 Записывает в LastClickCycles значение FPlatformTime::Cycles()
61 Возвращает Reply
```

<a id="sym-49249"></a>

## SRigHierarchyTreeView::SaveAndClearSparseItemInfos

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 68 · function

```
void SRigHierarchyTreeView::SaveAndClearSparseItemInfos()
```

AST с фрагментами · строки 68–78

```
70 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Only save the info if there is something to save (do not overwrite info with an empty map) if (!SparseItemInfos.IsEmpty())
74 Записывает в OldSparseItemInfos значение SparseItemInfos
76 Вызывает ClearExpandedItems()
77 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-49250"></a>

## SRigHierarchyTreeView::RestoreSparseItemInfos

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 82 · function

```
void SRigHierarchyTreeView::RestoreSparseItemInfos(TSharedPtr<FRigHierarchyTreeElement> ItemPtr)
```

AST с фрагментами · строки 82–95

```
84 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
94 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-49251"></a>

## SRigHierarchyTreeView::FindElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 97 · prototype

```
TSharedPtr<FRigHierarchyTreeElement> SRigHierarchyTreeView::FindElement(const FRigHierarchyKey & InElementKey) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49209)

<a id="sym-49252"></a>

## SRigHierarchyTreeView::FindElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 98 · prototype

```
TSharedPtr<FRigHierarchyTreeElement> SRigHierarchyTreeView::FindElement(const FRigHierarchyKey & InElementKey,TSharedPtr<FRigHierarchyTreeElement> CurrentItem)
```

[Разбор связанной реализации](symbols-0050.md#sym-49210)

<a id="sym-49253"></a>

## SRigHierarchyTreeView::AddElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 99 · prototype

```
bool SRigHierarchyTreeView::AddElement(FRigHierarchyKey InKey,FRigHierarchyKey InParentKey=FRigHierarchyKey ())
```

[Разбор связанной реализации](symbols-0050.md#sym-49211)

<a id="sym-49254"></a>

## SRigHierarchyTreeView::AddElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 100 · prototype

```
bool SRigHierarchyTreeView::AddElement(const FRigBaseElement * InElement)
```

[Разбор связанной реализации](symbols-0050.md#sym-49213)

<a id="sym-49255"></a>

## SRigHierarchyTreeView::AddComponent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 101 · prototype

```
bool SRigHierarchyTreeView::AddComponent(const FRigBaseComponent * InComponent)
```

[Разбор связанной реализации](symbols-0050.md#sym-49215)

<a id="sym-49256"></a>

## SRigHierarchyTreeView::AddSpacerElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 102 · prototype

```
void SRigHierarchyTreeView::AddSpacerElement()
```

[Разбор связанной реализации](symbols-0050.md#sym-49216)

<a id="sym-49257"></a>

## SRigHierarchyTreeView::ReparentElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 103 · prototype

```
bool SRigHierarchyTreeView::ReparentElement(FRigHierarchyKey InKey,FRigHierarchyKey InParentKey)
```

[Разбор связанной реализации](symbols-0050.md#sym-49217)

<a id="sym-49258"></a>

## SRigHierarchyTreeView::RemoveElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 104 · prototype

```
bool SRigHierarchyTreeView::RemoveElement(FRigHierarchyKey InKey)
```

[Разбор связанной реализации](symbols-0050.md#sym-49218)

<a id="sym-49259"></a>

## SRigHierarchyTreeView::RefreshTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 105 · prototype

```
void SRigHierarchyTreeView::RefreshTreeView(const bool bRebuildContent=true,const FOnRigHierarchyTreePersistentStateRestored & OnStateRestored=FOnRigHierarchyTreePersistentStateRestored ())
```

[Разбор связанной реализации](symbols-0050.md#sym-49219)

<a id="sym-49260"></a>

## SRigHierarchyTreeView::SetExpansionRecursive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 106 · prototype

```
void SRigHierarchyTreeView::SetExpansionRecursive(TSharedPtr<FRigHierarchyTreeElement> InElement,bool bTowardsParent,bool bShouldBeExpanded)
```

[Разбор связанной реализации](symbols-0050.md#sym-49228)

<a id="sym-49261"></a>

## SRigHierarchyTreeView::MakeTableRowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 107 · prototype

```
TSharedRef<ITableRow> SRigHierarchyTreeView::MakeTableRowWidget(TSharedPtr<FRigHierarchyTreeElement> InItem,const TSharedRef<STableViewBase> & OwnerTable,bool bPinned)
```

[Разбор связанной реализации](symbols-0050.md#sym-49229)

<a id="sym-49262"></a>

## SRigHierarchyTreeView::HandleGetChildrenForTree

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 108 · prototype

```
void SRigHierarchyTreeView::HandleGetChildrenForTree(TSharedPtr<FRigHierarchyTreeElement> InItem,TArray<TSharedPtr<FRigHierarchyTreeElement>> & OutChildren)
```

[Разбор связанной реализации](symbols-0050.md#sym-49230)

<a id="sym-49263"></a>

## SRigHierarchyTreeView::OnElementKeyTagDragDetected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 109 · prototype

```
void SRigHierarchyTreeView::OnElementKeyTagDragDetected(const FRigElementKey & InDraggedTag)
```

[Разбор связанной реализации](symbols-0050.md#sym-49231)

<a id="sym-49264"></a>

## SRigHierarchyTreeView::GetSelectedKeys

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 111 · prototype

```
TArray<FRigHierarchyKey> SRigHierarchyTreeView::GetSelectedKeys() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49232)

<a id="sym-49265"></a>

## SRigHierarchyTreeView::GetRootElements

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 112 · function

```
const TArray<TSharedPtr<FRigHierarchyTreeElement>> & SRigHierarchyTreeView::GetRootElements() const
```

Границы Ctags · строки 112–112

```
112 Возвращает RootElements
```

<a id="sym-49266"></a>

## SRigHierarchyTreeView::GetRigTreeDelegates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 113 · function

```
FRigHierarchyTreeDelegates & SRigHierarchyTreeView::GetRigTreeDelegates()
```

Границы Ctags · строки 113–113

```
113 Возвращает Delegates
```

<a id="sym-49267"></a>

## SRigHierarchyTreeView::FindItemAtPosition

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 116 · prototype

```
const TSharedPtr<FRigHierarchyTreeElement> * SRigHierarchyTreeView::FindItemAtPosition(FVector2D InScreenSpacePosition) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49233)

Комментарий исходника

```
Given a position, return the item under that position. If nothing is there, return null.
```

<a id="sym-49268"></a>

## SRigHierarchyTreeView::AddConnectorTagToElements

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 120 · prototype

```
void SRigHierarchyTreeView::AddConnectorTagToElements(const TArray<TSharedRef<FRigHierarchyTreeElement>> TargetElements,const FRigConnectorElement & ConnectorElement,const UControlRig & ControlRig)
```

[Разбор связанной реализации](symbols-0050.md#sym-49235)

Комментарий исходника

```
Addds a connector tag to the tree elements
```

<a id="sym-49269"></a>

## SRigHierarchyTreeView::AddConnectorResolveWarningTagToElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/Hierarchy/Widgets/SRigHierarchyTreeView.h, строка 126 · prototype

```
void SRigHierarchyTreeView::AddConnectorResolveWarningTagToElement(const TSharedRef<FRigHierarchyTreeElement> TreeElement,const FRigConnectorElement & ConnectorElement,const UControlRig & ControlRig)
```

[Разбор связанной реализации](symbols-0050.md#sym-49239)

Комментарий исходника

```
Adds a warning tag to the tree element indicating the connector could not be resolved
```

<a id="sym-49270"></a>

## FModularRigEventQueueCommands::RegisterCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigEventQueueCommands.cpp, строка 7 · function

```
void FModularRigEventQueueCommands::RegisterCommands()
```

AST · строки 7–10

```
9 Вызывает UI_COMMAND(FocusOnSelection, "Focus On Selection", "Finds the selected event's module in the modular rig tree.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-49271"></a>

## FModularRigEventQueueCommands::FModularRigEventQueueCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigEventQueueCommands.h, строка 11 · function

```
FModularRigEventQueueCommands::FModularRigEventQueueCommands()
```

AST · строки 11–18

```
11 Инициализирует — : TCommands<FModularRigEventQueueCommands> ( "FModularRigEventQueue", NSLOCTEXT("Contexts", "ModularRig", "Event Queue"), NAME_None, // "MainFrame" // @todo Fix this crash "ControlRigEditorStyle" // Icon Style Set )
18 Пустое тело функции.
```

<a id="sym-49272"></a>

## FModularRigEventQueueCommands::RegisterCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigEventQueueCommands.h, строка 26 · prototype

```
void FModularRigEventQueueCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0050.md#sym-49270)

Комментарий исходника

```
Initialize commands
```

<a id="sym-49273"></a>

## FModularRigEventQueueTabSummoner::FModularRigEventQueueTabSummoner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigEventQueueTabSummoner.cpp, строка 9 · function

```
FModularRigEventQueueTabSummoner::FModularRigEventQueueTabSummoner(const TSharedRef<IControlRigBaseEditor> & InControlRigEditor)
```

AST · строки 9–20

```
10 Инициализирует — : FWorkflowTabFactory(TabID, InControlRigEditor->GetHostingApp()) , ControlRigEditor(InControlRigEditor)
13 Записывает в TabLabel значение LOCTEXT("ModularRigEventQueueTabLabel", "Event Queue")
14 Записывает в TabIcon значение FSlateIcon(TEXT("RigVMEditorStyle"), "ExecutionStack.TabIcon")
16 Записывает в bIsSingleton значение true
18 Записывает в ViewMenuDescription значение LOCTEXT("ModularRigEventQueue_ViewMenu_Desc", "Event Queue")
19 Записывает в ViewMenuTooltip значение LOCTEXT("ModularRigEventQueue_ViewMenu_ToolTip", "Show the Event Queue tab")
```

<a id="sym-49274"></a>

## FModularRigEventQueueTabSummoner::CreateTabBody

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigEventQueueTabSummoner.cpp, строка 22 · function

```
TSharedRef<SWidget> FModularRigEventQueueTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 22–25

```
24 Возвращает SNew(SModularRigEventQueueView, ControlRigEditor.Pin().ToSharedRef())
```

<a id="sym-49275"></a>

## FModularRigEventQueueTabSummoner::FModularRigEventQueueTabSummoner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigEventQueueTabSummoner.h, строка 19 · prototype

```
UE_API FModularRigEventQueueTabSummoner::FModularRigEventQueueTabSummoner(const TSharedRef<IControlRigBaseEditor> & InControlRigEditor)
```

[Разбор связанной реализации](symbols-0050.md#sym-49273)

<a id="sym-49276"></a>

## FModularRigEventQueueTabSummoner::CreateTabBody

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigEventQueueTabSummoner.h, строка 21 · prototype

```
UE_API TSharedRef<SWidget> FModularRigEventQueueTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49274)

<a id="sym-49277"></a>

## UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::TryCreate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigHierarchyConnectorWarning.cpp, строка 16 · function

```
TSharedPtr<FModularRigHierarchyConnectorWarning> UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::TryCreate(const TSharedRef<IControlRigBaseEditor> InControlRigEditor,const FRigElementKey & InConnectorKey,const FName & InTargetModuleName)
```

AST · строки 16–48

```
21 Объявляет — const UModularRig* ModularRig = Cast<UModularRig>(InControlRigEditor->GetControlRig());
22 Объявляет — const URigHierarchy* Hierarchy = InControlRigEditor->GetHierarchyBeingDebugged();
23 Если (ModularRig && Hierarchy)
26   Объявляет — const FRigModuleInstance* Module = ModularRig->FindModule(InTargetModuleName);
27   Объявляет — const FRigConnectorElement* ConnectorElement = Cast<FRigConnectorElement>(Hierarchy->Find(InConnectorKey));
29   Если (Module && ConnectorElement)
32     Объявляет — const TSharedRef<FModularRigHierarchyConnectorWarning> Instance = MakeShared<FModularRigHierarchyConnectorWarning>( FModularRigHierarchyConnectorWarning::FPrivateToken{}, *ModularRig, *Hierarchy, *ConnectorElement, *Module);
40     Если (Instance->Flags != EModularRigHierarchyConnectorWarningFlags::NoWarning)
42       Возвращает Instance
47 Возвращает nullptr
```

<a id="sym-49278"></a>

## UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::FModularRigHierarchyConnectorWarning

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigHierarchyConnectorWarning.cpp, строка 50 · function

```
UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::FModularRigHierarchyConnectorWarning(FModularRigHierarchyConnectorWarning::FPrivateToken,const UModularRig & ModularRig,const URigHierarchy & Hierarchy,const FRigConnectorElement & Connector,const FRigModuleInstance & Module)
```

AST · строки 50–61

```
57 Вызывает Initialize(ModularRig, Hierarchy, Connector, Module)
59 Вызывает UpdateTooltipText(ModularRig, Hierarchy, Connector, Module)
60 Вызывает UpdateBrush()
```

<a id="sym-49279"></a>

## UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::Initialize

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigHierarchyConnectorWarning.cpp, строка 63 · function

```
void UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::Initialize(const UModularRig & ModularRig,const URigHierarchy & Hierarchy,const FRigConnectorElement & Connector,const FRigModuleInstance & Module)
```

AST · строки 63–112

```
69 Записывает в CurrentTargets значение ModularRig.GetModularRigModel().Connections.FindTargetsFromConnector(Connector.GetKey())
71 Вызывает CurrentTargets.RemoveAll([](const FRigElementKey& Target) { return !Target.IsValid(); })
76 Если (Connector.IsPrimary())
79   Если (!ModularRig.GetModularRigModel().FindModule(Module.Name))
81     Обновляет Flags операцией |= с EModularRigHierarchyConnectorWarningFlags::NotInModularRigModel
84   Если (!ModularRig.FindModule(Module.Name))
86     Обновляет Flags операцией |= с EModularRigHierarchyConnectorWarningFlags::NotInModularRig
89   Если (const TScriptInterface<const IRigVMEditorAssetInterface> ModuleAsset = GetModuleRigVMAsset(Module))
91     Объявляет — const bool bMarkSubjectAsInvalid = ModuleAsset->GetAssetVariant().Tags.ContainsByPredicate( [](const FRigVMTag& AssetTag) { return AssetTag.bMarksSubjectAsInvalid; });
97     Если (bMarkSubjectAsInvalid)
99       Обновляет Flags операцией |= с EModularRigHierarchyConnectorWarningFlags::MarkedAsInvalid
104 Объявляет — const bool bConnected = ModularRig.GetModularRigModel().Connections.HasConnection(Connector.GetKey());
105 Если (!Connector.IsOptional() && !bConnected)
108   Обновляет Flags операцией |= с EModularRigHierarchyConnectorWarningFlags::NotConnected
111 Вызывает AddFlagsFromArraySizeRule(ModularRig, Hierarchy, Connector, Module)
```

<a id="sym-49280"></a>

## UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::Initialize::__anon2ee8bc170102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigHierarchyConnectorWarning.cpp, строка 72 · function

```
UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::Initialize::__anon2ee8bc170102(const FRigElementKey& Target)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — []
73 Возвращает !Target.IsValid()
```

<a id="sym-49281"></a>

## UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::Initialize::__anon2ee8bc170202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigHierarchyConnectorWarning.cpp, строка 93 · function

```
UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::Initialize::__anon2ee8bc170202(const FRigVMTag& AssetTag)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — []
94 Возвращает AssetTag.bMarksSubjectAsInvalid
```

<a id="sym-49282"></a>

## UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::AddFlagsFromArraySizeRule

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigHierarchyConnectorWarning.cpp, строка 114 · function

```
void UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::AddFlagsFromArraySizeRule(const UModularRig & ModularRig,const URigHierarchy & Hierarchy,const FRigConnectorElement & Connector,const FRigModuleInstance & Module)
```

AST · строки 114–177

```
120 Если (!Connector.Settings.bIsArray)
122   Завершает вызов без значения
125 Перебор — for (const FRigConnectionRuleStash& Stash : Connector.Settings.Rules)
127   Если (!Stash.IsValid())
129     Переходит к следующей итерации — continue;
131   Объявляет — TSharedPtr<FStructOnScope> Storage;
133   Объявляет — const FRigConnectionRule* Rule = Stash.Get(Storage);
134   Если (Rule && Rule->GetScriptStruct() == FRigArraySizeConnectionRule::StaticStruct())
137     Объявляет — const FRigArraySizeConnectionRule* ArraySizeRule = static_cast<const FRigArraySizeConnectionRule*>(Rule);
138     Если (const TOptional<int32> OtherMinArraySize = ArraySizeRule->GetMinNumConnections())
140       Если (MinArraySize.IsSet())
142         Записывает в MinArraySize значение FMath::Min(MinArraySize.GetValue(), OtherMinArraySize.GetValue())
143         Обновляет Flags операцией |= с EModularRigHierarchyConnectorWarningFlags::MultipleArraySizeRules
145       Иначе
145         Если (OtherMinArraySize.IsSet())
147           Записывает в MinArraySize значение OtherMinArraySize
151     Если (const TOptional<int32> OtherMaxArraySize = ArraySizeRule->GetMaxNumConnections())
153       Если (MaxArraySize.IsSet())
155         Записывает в MaxArraySize значение FMath::Max(MaxArraySize.GetValue(), OtherMaxArraySize.GetValue())
156         Обновляет Flags операцией |= с EModularRigHierarchyConnectorWarningFlags::MultipleArraySizeRules
158       Иначе
158         Если (OtherMaxArraySize.IsSet())
160           Записывает в MaxArraySize значение OtherMaxArraySize
166 Если (MinArraySize.IsSet() && CurrentTargets.Num() < MinArraySize.GetValue())
169   Обновляет Flags операцией |= с EModularRigHierarchyConnectorWarningFlags::ExeedsMinArraySizeRule
172 Если (MaxArraySize.IsSet() && CurrentTargets.Num() > MaxArraySize.GetValue())
175   Обновляет Flags операцией |= с EModularRigHierarchyConnectorWarningFlags::ExeedsMaxArraySizeRule
```

<a id="sym-49283"></a>

## UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::UpdateTooltipText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigHierarchyConnectorWarning.cpp, строка 179 · function

```
void UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::UpdateTooltipText(const UModularRig & ModularRig,const URigHierarchy & Hierarchy,const FRigConnectorElement & Connector,const FRigModuleInstance & Module)
```

AST · строки 179–265

```
185 Объявляет — const TScriptInterface<const IRigVMEditorAssetInterface> ModuleAsset = GetModuleRigVMAsset(Module);
186 Если (!ModuleAsset)
188   Завершает вызов без значения
191 Объявляет — TArray<FString> ToolTipArray;
194 Если (EnumHasAnyFlags(Flags, EModularRigHierarchyConnectorWarningFlags::MarkedAsInvalid))
196   Перебор — for (const FRigVMTag& AssetTag : ModuleAsset->GetAssetVariant().Tags)
198     Если (AssetTag.bMarksSubjectAsInvalid)
200       Вызывает ToolTipArray.Add(FString::Printf(TEXT("%s: %s"), *AssetTag.Label, *AssetTag.ToolTip.ToString()))
201       Вызывает ToolTipArray.Add(LOCTEXT("MarkedAsInvalidTooltip", "Right click on the module to swap it to a newer variant.").ToString())
207 Если (EnumHasAnyFlags(Flags, EModularRigHierarchyConnectorWarningFlags::NotInModularRig | EModularRigHierarchyConnectorWarningFlags::NotInModularRigModel))
211   Объявляет — const FName& ModuleName = Module.Name;
212   Если (!ModularRig.FindModule(ModuleName))
214     Если (const FRigModuleReference* Reference = ModularRig.GetModularRigModel().FindModule(ModuleName))
216       Объявляет — const FText FormatText = LOCTEXT("MissingModuleTooltip", "Could not find RigModule class {0}");
217       Объявляет — const FText TooltipText = FText::Format(FormatText, FText::FromString(*Reference->ControlRigAssetReference.GetPathName()));
219       Вызывает ToolTipArray.Add(TooltipText.ToString())
225 Если (EnumHasAnyFlags(Flags, EModularRigHierarchyConnectorWarningFlags::NotConnected))
227   Объявляет — const FText TooltipText = LOCTEXT("NotConnectedTooltip", "Missing Connector");
229   Вызывает ToolTipArray.Add(TooltipText.ToString())
233 Если (EnumHasAnyFlags(Flags, EModularRigHierarchyConnectorWarningFlags::MultipleArraySizeRules))
235   Объявляет — const FText TooltipText = LOCTEXT("MultipleArraySizeRulesTooltip", "Found more than one Array Size Rule, using the largest extents.");
237   Вызывает ToolTipArray.Add(TooltipText.ToString())
241 Если (EnumHasAnyFlags(Flags, EModularRigHierarchyConnectorWarningFlags::ExeedsMinArraySizeRule) && MinArraySize.IsSet())
244   Объявляет — const FText TooltipText = FText::Format( LOCTEXT("ExceedsArrayMinTooltip", "Expects min {0} {1}|plural(one=Connection,other=Connections) but got {2}"), MinArraySize.GetValue(), MinArraySize.GetValue(), CurrentTargets.Num());
250   Вызывает ToolTipArray.Add(TooltipText.ToString())
252 Иначе
252   Если (EnumHasAnyFlags(Flags, EModularRigHierarchyConnectorWarningFlags::ExeedsMaxArraySizeRule) && MaxArraySize.IsSet())
255     Объявляет — const FText TooltipText = FText::Format( LOCTEXT("ExceedsArrayMaxTooltip", "Expects max {0} {1}|plural(one=Connection,other=Connections) but got {2}"), MaxArraySize.GetValue(), MaxArraySize.GetValue(), CurrentTargets.Num());
261     Вызывает ToolTipArray.Add(TooltipText.ToString())
264 Записывает в Tooltip значение FText::FromString(FString::Join(ToolTipArray, TEXT("\n")))
```

<a id="sym-49284"></a>

## UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::UpdateBrush

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigHierarchyConnectorWarning.cpp, строка 267 · function

```
void UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::UpdateBrush()
```

AST · строки 267–288

```
269 Объявляет — const bool bShowError = EnumHasAnyFlags(Flags, EModularRigHierarchyConnectorWarningFlags::MarkedAsInvalid | EModularRigHierarchyConnectorWarningFlags::NotInModularRigModel);
273 Объявляет — const bool bShowWarning = EnumHasAnyFlags(Flags, EModularRigHierarchyConnectorWarningFlags::NotInModularRig | EModularRigHierarchyConnectorWarningFlags::NotConnected | EModularRigHierarchyConnectorWarningFlags::ExeedsMinArraySizeRule | EModularRigHierarchyConnectorWarningFlags::ExeedsMaxArraySizeRule | EModularRigHierarchyConnectorWarningFlags::MultipleArraySizeRules);
280 Если (bShowError)
282   Записывает в Brush значение FAppStyle::Get().GetBrush("Icons.ErrorWithColor")
284 Иначе
284   Если (bShowWarning)
286     Записывает в Brush значение FAppStyle::Get().GetBrush("Icons.WarningWithColor")
```

<a id="sym-49285"></a>

## UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::GetModuleRigVMAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigHierarchyConnectorWarning.cpp, строка 290 · function

```
const TScriptInterface<const IRigVMEditorAssetInterface> UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::GetModuleRigVMAsset(const FRigModuleInstance & Module)
```

AST · строки 290–309

```
292 Объявляет — const UControlRig* ModuleRig = Module.GetRig();
293 Если (ModuleRig && ModuleRig->GetClass()->ClassGeneratedBy && ModuleRig->GetClass()->ClassGeneratedBy->Implements<URigVMEditorAssetInterface>())
297   Возвращает TScriptInterface<const IRigVMEditorAssetInterface>(ModuleRig->GetClass()->ClassGeneratedBy)
300 Если (ModuleRig)
302   Если (TScriptInterface<IRigVMRuntimeAssetInterface> GeneratedByAsset = ModuleRig->GetGeneratedByAsset())
304     Возвращает TScriptInterface<const IRigVMEditorAssetInterface>(GeneratedByAsset->GetEditorOnlyData())
308 Возвращает nullptr
```

<a id="sym-49286"></a>

## UE::ControlRigEditor::ENUM_CLASS_FLAGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigHierarchyConnectorWarning.h, строка 50 · prototype

```
UE::ControlRigEditor::ENUM_CLASS_FLAGS(EModularRigHierarchyConnectorWarningFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-49287"></a>

## UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::FPrivateToken::FPrivateToken

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigHierarchyConnectorWarning.h, строка 57 · prototype

```
UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-49288"></a>

## UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::TryCreate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigHierarchyConnectorWarning.h, строка 61 · prototype

```
TSharedPtr<FModularRigHierarchyConnectorWarning> UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::TryCreate(const TSharedRef<IControlRigBaseEditor> InControlRigEditor,const FRigElementKey & InConnectorKey,const FName & InTargetModuleName)
```

[Разбор связанной реализации](symbols-0050.md#sym-49277)

Комментарий исходника

```
Tries to create a warning, returns nullptr if there is no warning for this data
```

<a id="sym-49289"></a>

## UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::GetTooltip

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigHierarchyConnectorWarning.h, строка 66 · function

```
const FText & UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::GetTooltip() const
```

Границы Ctags · строки 66–66

```
66 Возвращает Tooltip
```

<a id="sym-49290"></a>

## UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::GetBrush

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigHierarchyConnectorWarning.h, строка 68 · function

```
const FSlateBrush * UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::GetBrush() const
```

AST · строки 68–68

```
68 Возвращает Brush
```

<a id="sym-49291"></a>

## UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::FModularRigHierarchyConnectorWarning

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigHierarchyConnectorWarning.h, строка 70 · prototype

```
UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::FModularRigHierarchyConnectorWarning(FModularRigHierarchyConnectorWarning::FPrivateToken,const UModularRig & ModularRig,const URigHierarchy & Hierarchy,const FRigConnectorElement & Connector,const FRigModuleInstance & Module)
```

[Разбор связанной реализации](symbols-0050.md#sym-49278)

<a id="sym-49292"></a>

## UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::Initialize

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigHierarchyConnectorWarning.h, строка 79 · prototype

```
void UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::Initialize(const UModularRig & ModularRig,const URigHierarchy & Hierarchy,const FRigConnectorElement & Connector,const FRigModuleInstance & Module)
```

[Разбор связанной реализации](symbols-0050.md#sym-49279)

Комментарий исходника

```
Initializes all members
```

<a id="sym-49293"></a>

## UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::AddFlagsFromArraySizeRule

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigHierarchyConnectorWarning.h, строка 86 · prototype

```
void UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::AddFlagsFromArraySizeRule(const UModularRig & ModularRig,const URigHierarchy & Hierarchy,const FRigConnectorElement & Connector,const FRigModuleInstance & Module)
```

[Разбор связанной реализации](symbols-0050.md#sym-49282)

Комментарий исходника

```
Adds flags resulting from the array size rule if any is present
```

<a id="sym-49294"></a>

## UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::UpdateTooltipText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigHierarchyConnectorWarning.h, строка 93 · prototype

```
void UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::UpdateTooltipText(const UModularRig & ModularRig,const URigHierarchy & Hierarchy,const FRigConnectorElement & Connector,const FRigModuleInstance & Module)
```

[Разбор связанной реализации](symbols-0050.md#sym-49283)

Комментарий исходника

```
Updates the tooltip text member
```

<a id="sym-49295"></a>

## UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::UpdateBrush

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigHierarchyConnectorWarning.h, строка 100 · prototype

```
void UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::UpdateBrush()
```

[Разбор связанной реализации](symbols-0050.md#sym-49284)

Комментарий исходника

```
Inits the brush member
```

<a id="sym-49296"></a>

## UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::GetModuleRigVMAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigHierarchyConnectorWarning.h, строка 103 · prototype

```
const TScriptInterface<const IRigVMEditorAssetInterface> UE::ControlRigEditor::FModularRigHierarchyConnectorWarning::GetModuleRigVMAsset(const FRigModuleInstance & Module)
```

[Разбор связанной реализации](symbols-0050.md#sym-49285)

Комментарий исходника

```
Returns the Rig VM Asset of the Module the warning relates to
```

<a id="sym-49297"></a>

## FModularRigModelTabSummoner::FModularRigModelTabSummoner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigModelTabSummoner.cpp, строка 13 · function

```
FModularRigModelTabSummoner::FModularRigModelTabSummoner(const TSharedRef<IControlRigBaseEditor> & InControlRigEditor)
```

AST · строки 13–22

```
14 Инициализирует — : FWorkflowTabFactory(TabID, InControlRigEditor->GetHostingApp()) , WeakControlRigEditor(InControlRigEditor)
17 Записывает в TabLabel значение LOCTEXT("ModularRigHierarchyTabLabel", "Module Hierarchy")
18 Записывает в TabIcon значение FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), "ModularRigHierarchy.TabIcon")
20 Записывает в ViewMenuDescription значение LOCTEXT("ModularRigHierarchy_ViewMenu_Desc", "Module Hierarchy")
21 Записывает в ViewMenuTooltip значение LOCTEXT("ModularRigHierarchy_ViewMenu_ToolTip", "Show the Module Hierarchy tab")
```

<a id="sym-49298"></a>

## FModularRigModelTabSummoner::RegisterTabSpawner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigModelTabSummoner.cpp, строка 24 · function

```
FTabSpawnerEntry & FModularRigModelTabSummoner::RegisterTabSpawner(TSharedRef<FTabManager> InTabManager,const FApplicationMode * CurrentApplicationMode) const
```

Границы Ctags · строки 24–35

```
26 Объявляет — FTabSpawnerEntry& SpawnerEntry = FWorkflowTabFactory::RegisterTabSpawner(InTabManager, CurrentApplicationMode);
28 Вызывает SpawnerEntry.SetReuseTabMethod(FOnFindTabToReuse::CreateLambda([](const FTabId& InTabId) ->TSharedPtr<SDockTab> { return TSharedPtr<SDockTab>(); }))
34 Возвращает SpawnerEntry
```

<a id="sym-49299"></a>

## FModularRigModelTabSummoner::RegisterTabSpawner::__anon99872d150102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigModelTabSummoner.cpp, строка 28 · function

```
TSharedPtr<SDockTab> FModularRigModelTabSummoner::RegisterTabSpawner::__anon99872d150102(const FTabId& InTabId)
```

Лямбда AST · строки 28–32

```
28 Захват лямбды — []
30 Возвращает TSharedPtr<SDockTab>()
```

<a id="sym-49300"></a>

## FModularRigModelTabSummoner::CreateTabBody

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigModelTabSummoner.cpp, строка 37 · function

```
TSharedRef<SWidget> FModularRigModelTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 37–49

```
39 Объявляет — const TSharedPtr<IControlRigBaseEditor> ControlRigEditor = WeakControlRigEditor.IsValid() ? WeakControlRigEditor.Pin() : nullptr;
40 Если (ControlRigEditor.IsValid())
42   Объявляет — constexpr const TCHAR* ViewName = TEXT("ModularRigHierarchy");
44   Вызывает ControlRigEditor->IncreaseModularRigHierarchyTabCount()
45   Возвращает SNew(SModularRigHierarchy, ControlRigEditor.ToSharedRef(), ViewName)
48 Возвращает SNullWidget::NullWidget
```

<a id="sym-49301"></a>

## FModularRigModelTabSummoner::SpawnTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigModelTabSummoner.cpp, строка 51 · function

```
TSharedRef<SDockTab> FModularRigModelTabSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 51–91

```
53 Объявляет — const TSharedPtr<IControlRigBaseEditor> ControlRigEditor = WeakControlRigEditor.IsValid() ? WeakControlRigEditor.Pin() : nullptr;
55 Объявляет — TSharedRef<SDockTab> DockTab = FWorkflowTabFactory::SpawnTab(Info);
56 Объявляет — TWeakPtr<SDockTab> WeakDockTab = DockTab;
57 Вызывает DockTab->SetCanCloseTab(SDockTab::FCanCloseTab::CreateLambda([WeakDockTab, CapturedWeakControlRigEditor = WeakControlRigEditor]() { int32 HierarchyTabCount = 0; if (TSharedPtr<SDockTab> SharedDocTab = WeakDockTab.Pin()) { if(SWidget* Content = &SharedDocTab->GetContent().Get()) { SModularRigHierarchy* RigHierarchy = (SModularRigHierarchy*)Content; const TSharedPtr<IControlRigBaseEditor> ControlRigEditor = CapturedWeakControlRigEditor.IsValid() ? CapturedWeakControlRigEditor.Pin() : nullptr; if (ControlRigEditor.IsValid()) { HierarchyTabCount = ControlRigEditor->GetModularRigHierarchyTabCount(); } else { return true; // if the editor has been already destroyed, allow closing the tab, so it does not stay alive and crash next frame } } } return HierarchyTabCount > 0; }))
78 Вызывает DockTab->SetOnTabClosed( SDockTab::FOnTabClosedCallback::CreateLambda([CapturedWeakControlRigEditor = WeakControlRigEditor](TSharedRef<SDockTab> DockTab) { if(SWidget* Content = &DockTab->GetContent().Get()) { SModularRigHierarchy* RigHierarchy = (SModularRigHierarchy*)Content; const TSharedPtr<IControlRigBaseEditor> ControlRigEditor = CapturedWeakControlRigEditor.IsValid() ? CapturedWeakControlRigEditor.Pin() : nullptr; if (ControlRigEditor.IsValid()) { ControlRigEditor->DecreaseModularRigHierarchyTabCount(); } } }))
90 Возвращает DockTab
```

<a id="sym-49302"></a>

## FModularRigModelTabSummoner::SpawnTab::__anon99872d150202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigModelTabSummoner.cpp, строка 58 · function

```
FModularRigModelTabSummoner::SpawnTab::__anon99872d150202()
```

Лямбда AST · строки 58–77

```
57 Захват лямбды — [WeakDockTab, CapturedWeakControlRigEditor = WeakControlRigEditor]
59 Объявляет — int32 HierarchyTabCount = 0;
60 Если (TSharedPtr<SDockTab> SharedDocTab = WeakDockTab.Pin())
62   Если (SWidget* Content = &SharedDocTab->GetContent().Get())
64     Объявляет — SModularRigHierarchy* RigHierarchy = (SModularRigHierarchy*)Content;
65     Объявляет — const TSharedPtr<IControlRigBaseEditor> ControlRigEditor = CapturedWeakControlRigEditor.IsValid() ? CapturedWeakControlRigEditor.Pin() : nullptr;
66     Если (ControlRigEditor.IsValid())
68       Записывает в HierarchyTabCount значение ControlRigEditor->GetModularRigHierarchyTabCount()
70     Иначе
72       Возвращает true
76 Возвращает HierarchyTabCount > 0
```

<a id="sym-49303"></a>

## FModularRigModelTabSummoner::SpawnTab::__anon99872d150302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigModelTabSummoner.cpp, строка 79 · function

```
FModularRigModelTabSummoner::SpawnTab::__anon99872d150302(TSharedRef<SDockTab> DockTab)
```

Лямбда AST · строки 79–89

```
78 Захват лямбды — [CapturedWeakControlRigEditor = WeakControlRigEditor]
80 Если (SWidget* Content = &DockTab->GetContent().Get())
82   Объявляет — SModularRigHierarchy* RigHierarchy = (SModularRigHierarchy*)Content;
83   Объявляет — const TSharedPtr<IControlRigBaseEditor> ControlRigEditor = CapturedWeakControlRigEditor.IsValid() ? CapturedWeakControlRigEditor.Pin() : nullptr;
84   Если (ControlRigEditor.IsValid())
86     Вызывает ControlRigEditor->DecreaseModularRigHierarchyTabCount()
```

<a id="sym-49304"></a>

## FModularRigModelTabSummoner::FModularRigModelTabSummoner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigModelTabSummoner.h, строка 16 · prototype

```
FModularRigModelTabSummoner::FModularRigModelTabSummoner(const TSharedRef<IControlRigBaseEditor> & InControlRigEditor)
```

[Разбор связанной реализации](symbols-0050.md#sym-49297)

<a id="sym-49305"></a>

## FModularRigModelTabSummoner::RegisterTabSpawner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigModelTabSummoner.h, строка 18 · prototype

```
FTabSpawnerEntry & FModularRigModelTabSummoner::RegisterTabSpawner(TSharedRef<FTabManager> TabManager,const FApplicationMode * CurrentApplicationMode) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49298)

<a id="sym-49306"></a>

## FModularRigModelTabSummoner::CreateTabBody

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigModelTabSummoner.h, строка 19 · prototype

```
TSharedRef<SWidget> FModularRigModelTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49300)

<a id="sym-49307"></a>

## FModularRigModelTabSummoner::SpawnTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/ModularRigModelTabSummoner.h, строка 20 · prototype

```
TSharedRef<SDockTab> FModularRigModelTabSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49301)

<a id="sym-49308"></a>

## FRigAnimAttributeTabSummoner::FRigAnimAttributeTabSummoner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigAnimAttributeTabSummoner.cpp, строка 12 · function

```
FRigAnimAttributeTabSummoner::FRigAnimAttributeTabSummoner(const TSharedRef<IControlRigBaseEditor> & InControlRigEditor)
```

AST · строки 12–23

```
13 Инициализирует — : FWorkflowTabFactory(TabID, InControlRigEditor->GetHostingApp()) , ControlRigEditor(InControlRigEditor)
16 Записывает в TabLabel значение LOCTEXT("RigAnimAttributeTabLabel", "Animation Attributes")
17 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "AnimGraph.Attribute.Attributes.Icon")
19 Записывает в bIsSingleton значение true
21 Записывает в ViewMenuDescription значение LOCTEXT("RigAnimAttribute_ViewMenu_Desc", "Animation Attribute")
22 Записывает в ViewMenuTooltip значение LOCTEXT("RigAnimAttribute_ViewMenu_ToolTip", "Show the Animation Attribute tab")
```

<a id="sym-49309"></a>

## FRigAnimAttributeTabSummoner::CreateTabBody

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigAnimAttributeTabSummoner.cpp, строка 25 · function

```
TSharedRef<SWidget> FRigAnimAttributeTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 25–28

```
27 Возвращает SNew(SControlRigAnimAttributeView, ControlRigEditor.Pin().ToSharedRef())
```

<a id="sym-49310"></a>

## FRigAnimAttributeTabSummoner::FRigAnimAttributeTabSummoner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigAnimAttributeTabSummoner.h, строка 16 · prototype

```
FRigAnimAttributeTabSummoner::FRigAnimAttributeTabSummoner(const TSharedRef<IControlRigBaseEditor> & InControlRigEditor)
```

[Разбор связанной реализации](symbols-0050.md#sym-49308)

<a id="sym-49311"></a>

## FRigAnimAttributeTabSummoner::CreateTabBody

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigAnimAttributeTabSummoner.h, строка 18 · prototype

```
TSharedRef<SWidget> FRigAnimAttributeTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49309)

<a id="sym-49312"></a>

## FCurveContainerCommands::RegisterCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigCurveContainerCommands.cpp, строка 7 · function

```
void FCurveContainerCommands::RegisterCommands()
```

AST · строки 7–10

```
9 Вызывает UI_COMMAND( AddCurve, "Add Curve", "Add a curve to the ControlRig", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-49313"></a>

## FCurveContainerCommands::FCurveContainerCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigCurveContainerCommands.h, строка 15 · function

```
FCurveContainerCommands::FCurveContainerCommands()
```

AST · строки 15–23

```
16 Инициализирует — : TCommands<FCurveContainerCommands> ( TEXT("CurveContainer"), // Context name for fast lookup NSLOCTEXT("Contexts", "CurveContainer", "Curve Viewer"), // Localized context name for displaying NAME_None, // Parent context name. FAppStyle::GetAppStyleSetName() // Icon Style Set )
23 Пустое тело функции.
```

<a id="sym-49314"></a>

## FCurveContainerCommands::RegisterCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigCurveContainerCommands.h, строка 26 · prototype

```
void FCurveContainerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0050.md#sym-49312)

Комментарий исходника

```
Initialize commands
```

<a id="sym-49315"></a>

## FRigCurveContainerTabSummoner::FRigCurveContainerTabSummoner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigCurveContainerTabSummoner.cpp, строка 12 · function

```
FRigCurveContainerTabSummoner::FRigCurveContainerTabSummoner(const TSharedRef<IControlRigBaseEditor> & InControlRigEditor)
```

AST · строки 12–23

```
13 Инициализирует — : FWorkflowTabFactory(TabID, InControlRigEditor->GetHostingApp()) , ControlRigEditor(InControlRigEditor)
16 Записывает в TabLabel значение LOCTEXT("RigCurveContainerTabLabel", "Curve Container")
17 Записывает в TabIcon значение FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), "CurveContainer.TabIcon")
19 Записывает в bIsSingleton значение true
21 Записывает в ViewMenuDescription значение LOCTEXT("RigCurveContainer_ViewMenu_Desc", "Curve Container")
22 Записывает в ViewMenuTooltip значение LOCTEXT("RigCurveContainer_ViewMenu_ToolTip", "Show the Rig Curve Container tab")
```

<a id="sym-49316"></a>

## FRigCurveContainerTabSummoner::CreateTabBody

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigCurveContainerTabSummoner.cpp, строка 25 · function

```
TSharedRef<SWidget> FRigCurveContainerTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 25–28

```
27 Возвращает SNew(SRigCurveContainer, ControlRigEditor.Pin().ToSharedRef())
```

<a id="sym-49317"></a>

## FRigCurveContainerTabSummoner::FRigCurveContainerTabSummoner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigCurveContainerTabSummoner.h, строка 16 · prototype

```
FRigCurveContainerTabSummoner::FRigCurveContainerTabSummoner(const TSharedRef<IControlRigBaseEditor> & InControlRigEditor)
```

[Разбор связанной реализации](symbols-0050.md#sym-49315)

<a id="sym-49318"></a>

## FRigCurveContainerTabSummoner::CreateTabBody

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigCurveContainerTabSummoner.h, строка 18 · prototype

```
TSharedRef<SWidget> FRigCurveContainerTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49316)

<a id="sym-49319"></a>

## FRigHierarchyTabSummoner::FRigHierarchyTabSummoner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigHierarchyTabSummoner.cpp, строка 14 · function

```
FRigHierarchyTabSummoner::FRigHierarchyTabSummoner(const TSharedRef<IControlRigBaseEditor> & InControlRigEditor)
```

AST · строки 14–23

```
15 Инициализирует — : FWorkflowTabFactory(TabID, InControlRigEditor->GetHostingApp()) , ControlRigEditor(InControlRigEditor)
18 Записывает в TabLabel значение LOCTEXT("RigHierarchyTabLabel", "Rig Hierarchy")
19 Записывает в TabIcon значение FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), "RigHierarchy.TabIcon")
21 Записывает в ViewMenuDescription значение LOCTEXT("RigHierarchy_ViewMenu_Desc", "Rig Hierarchy")
22 Записывает в ViewMenuTooltip значение LOCTEXT("RigHierarchy_ViewMenu_ToolTip", "Show the Rig Hierarchy tab")
```

<a id="sym-49320"></a>

## FRigHierarchyTabSummoner::RegisterTabSpawner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigHierarchyTabSummoner.cpp, строка 25 · function

```
FTabSpawnerEntry & FRigHierarchyTabSummoner::RegisterTabSpawner(TSharedRef<FTabManager> InTabManager,const FApplicationMode * CurrentApplicationMode) const
```

Границы Ctags · строки 25–36

```
27 Объявляет — FTabSpawnerEntry& SpawnerEntry = FWorkflowTabFactory::RegisterTabSpawner(InTabManager, CurrentApplicationMode);
29 Вызывает SpawnerEntry.SetReuseTabMethod(FOnFindTabToReuse::CreateLambda([](const FTabId& InTabId) ->TSharedPtr<SDockTab> { return TSharedPtr<SDockTab>(); }))
35 Возвращает SpawnerEntry
```

<a id="sym-49321"></a>

## FRigHierarchyTabSummoner::RegisterTabSpawner::__anon35f101af0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigHierarchyTabSummoner.cpp, строка 29 · function

```
TSharedPtr<SDockTab> FRigHierarchyTabSummoner::RegisterTabSpawner::__anon35f101af0102(const FTabId& InTabId)
```

Лямбда AST · строки 29–33

```
29 Захват лямбды — []
31 Возвращает TSharedPtr<SDockTab>()
```

<a id="sym-49322"></a>

## FRigHierarchyTabSummoner::CreateTabBody

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigHierarchyTabSummoner.cpp, строка 38 · function

```
TSharedRef<SWidget> FRigHierarchyTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 38–44

```
40 Объявляет — constexpr const TCHAR* ViewName = TEXT("RigHierarchy");
42 Вызывает ControlRigEditor.Pin()->IncreaseRigHierarchyTabCount()
43 Возвращает SNew(SRigHierarchy, ControlRigEditor.Pin().ToSharedRef(), ViewName)
```

<a id="sym-49323"></a>

## FRigHierarchyTabSummoner::SpawnTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigHierarchyTabSummoner.cpp, строка 46 · function

```
TSharedRef<SDockTab> FRigHierarchyTabSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 46–82

```
48 Объявляет — TSharedRef<SDockTab> DockTab = FWorkflowTabFactory::SpawnTab(Info);
49 Объявляет — TWeakPtr<SDockTab> WeakDockTab = DockTab;
50 Вызывает DockTab->SetCanCloseTab(SDockTab::FCanCloseTab::CreateLambda([WeakDockTab]() { int32 HierarchyTabCount = 0; if (TSharedPtr<SDockTab> SharedDocTab = WeakDockTab.Pin()) { if(SWidget* Content = &SharedDocTab->GetContent().Get()) { SRigHierarchy* RigHierarchy = (SRigHierarchy*)Content; if(IControlRigBaseEditor* ControlRigEditorForTab = RigHierarchy->GetControlRigEditor()) { HierarchyTabCount = ControlRigEditorForTab->GetRigHierarchyTabCount(); } else { return true; // if the editor has been already destroyed, allow closing the tab, so it does not stay alive and crash next frame } } } return HierarchyTabCount > 0; }))
70 Вызывает DockTab->SetOnTabClosed( SDockTab::FOnTabClosedCallback::CreateLambda([](TSharedRef<SDockTab> DockTab) { if(SWidget* Content = &DockTab->GetContent().Get()) { SRigHierarchy* RigHierarchy = (SRigHierarchy*)Content; if(IControlRigBaseEditor* ControlRigEditorForTab = RigHierarchy->GetControlRigEditor()) { ControlRigEditorForTab->DecreaseRigHierarchyTabCount(); } } }))
81 Возвращает DockTab
```

<a id="sym-49324"></a>

## FRigHierarchyTabSummoner::SpawnTab::__anon35f101af0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigHierarchyTabSummoner.cpp, строка 51 · function

```
FRigHierarchyTabSummoner::SpawnTab::__anon35f101af0202()
```

Лямбда AST · строки 51–69

```
50 Захват лямбды — [WeakDockTab]
52 Объявляет — int32 HierarchyTabCount = 0;
53 Если (TSharedPtr<SDockTab> SharedDocTab = WeakDockTab.Pin())
55   Если (SWidget* Content = &SharedDocTab->GetContent().Get())
57     Объявляет — SRigHierarchy* RigHierarchy = (SRigHierarchy*)Content;
58     Если (IControlRigBaseEditor* ControlRigEditorForTab = RigHierarchy->GetControlRigEditor())
60       Записывает в HierarchyTabCount значение ControlRigEditorForTab->GetRigHierarchyTabCount()
62     Иначе
64       Возвращает true
68 Возвращает HierarchyTabCount > 0
```

<a id="sym-49325"></a>

## FRigHierarchyTabSummoner::SpawnTab::__anon35f101af0302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigHierarchyTabSummoner.cpp, строка 71 · function

```
FRigHierarchyTabSummoner::SpawnTab::__anon35f101af0302(TSharedRef<SDockTab> DockTab)
```

Лямбда AST · строки 71–80

```
70 Захват лямбды — []
72 Если (SWidget* Content = &DockTab->GetContent().Get())
74   Объявляет — SRigHierarchy* RigHierarchy = (SRigHierarchy*)Content;
75   Если (IControlRigBaseEditor* ControlRigEditorForTab = RigHierarchy->GetControlRigEditor())
77     Вызывает ControlRigEditorForTab->DecreaseRigHierarchyTabCount()
```

<a id="sym-49326"></a>

## FRigHierarchyTabSummoner::FRigHierarchyTabSummoner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigHierarchyTabSummoner.h, строка 16 · prototype

```
FRigHierarchyTabSummoner::FRigHierarchyTabSummoner(const TSharedRef<IControlRigBaseEditor> & InControlRigEditor)
```

[Разбор связанной реализации](symbols-0050.md#sym-49319)

<a id="sym-49327"></a>

## FRigHierarchyTabSummoner::RegisterTabSpawner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigHierarchyTabSummoner.h, строка 18 · prototype

```
FTabSpawnerEntry & FRigHierarchyTabSummoner::RegisterTabSpawner(TSharedRef<FTabManager> TabManager,const FApplicationMode * CurrentApplicationMode) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49320)

<a id="sym-49328"></a>

## FRigHierarchyTabSummoner::CreateTabBody

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigHierarchyTabSummoner.h, строка 19 · prototype

```
TSharedRef<SWidget> FRigHierarchyTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49322)

<a id="sym-49329"></a>

## FRigHierarchyTabSummoner::SpawnTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigHierarchyTabSummoner.h, строка 20 · prototype

```
TSharedRef<SDockTab> FRigHierarchyTabSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49323)

<a id="sym-49330"></a>

## FRigInfluenceMapTabSummoner::FRigInfluenceMapTabSummoner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigInfluenceMapTabSummoner.cpp, строка 19 · function

```
FRigInfluenceMapTabSummoner::FRigInfluenceMapTabSummoner(const TSharedRef<IControlRigBaseEditor> & InControlRigEditor)
```

AST · строки 19–30

```
20 Инициализирует — : FWorkflowTabFactory(TabID, InControlRigEditor->GetHostingApp()) , ControlRigEditor(InControlRigEditor)
23 Записывает в TabLabel значение LOCTEXT("RigInfluenceMapTabLabel", "Rig Influence Map")
24 Записывает в TabIcon значение FSlateIcon(FRigVMEditorStyle::Get().GetStyleSetName(), "RigVM.TabIcon")
26 Записывает в bIsSingleton значение true
28 Записывает в ViewMenuDescription значение LOCTEXT("RigInfluenceMap_ViewMenu_Desc", "Rig Influence Map")
29 Записывает в ViewMenuTooltip значение LOCTEXT("RigInfluenceMap_ViewMenu_ToolTip", "Show the Rig Influence Map tab")
```

<a id="sym-49331"></a>

## FRigInfluenceMapTabSummoner::CreateTabBody

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigInfluenceMapTabSummoner.cpp, строка 32 · function

```
TSharedRef<SWidget> FRigInfluenceMapTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 32–52

```
34 Ветка препроцессора — #if WITH_RIGVMLEGACYEDITOR
35   Объявляет — TSharedRef<SKismetInspector> KismetInspector = SNew(SKismetInspector);
36   Ветка препроцессора — #else
37     Объявляет — TSharedRef<SRigVMDetailsInspector> KismetInspector = SNew(SRigVMDetailsInspector);
40 Если (TSharedPtr<IControlRigBaseEditor> Editor = ControlRigEditor.Pin())
42   Если (FControlRigAssetInterfacePtr RigBlueprint = Editor->GetControlRigAssetInterface())
44     Объявляет — TSharedPtr<FStructOnScope> StructToDisplay = MakeShareable(new FStructOnScope( FRigInfluenceMapPerEvent::StaticStruct(), (uint8*)&RigBlueprint->GetInfluences()));
46     Вызывает StructToDisplay->SetPackage(RigBlueprint.GetObject()->GetOutermost())
47     Вызывает KismetInspector->ShowSingleStruct(StructToDisplay)
51 Возвращает KismetInspector
```

<a id="sym-49332"></a>

## FRigInfluenceMapTabSummoner::FRigInfluenceMapTabSummoner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigInfluenceMapTabSummoner.h, строка 16 · prototype

```
FRigInfluenceMapTabSummoner::FRigInfluenceMapTabSummoner(const TSharedRef<IControlRigBaseEditor> & InControlRigEditor)
```

[Разбор связанной реализации](symbols-0050.md#sym-49330)

<a id="sym-49333"></a>

## FRigInfluenceMapTabSummoner::CreateTabBody

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigInfluenceMapTabSummoner.h, строка 18 · prototype

```
TSharedRef<SWidget> FRigInfluenceMapTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49331)

<a id="sym-49334"></a>

## FRigModuleAssetBrowserTabSummoner::FRigModuleAssetBrowserTabSummoner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigModuleAssetBrowserTabSummoner.cpp, строка 12 · function

```
FRigModuleAssetBrowserTabSummoner::FRigModuleAssetBrowserTabSummoner(const TSharedPtr<FAssetEditorToolkit> & InEditorToolkit)
```

AST · строки 12–22

```
13 Инициализирует — : FWorkflowTabFactory(TabID, InEditorToolkit)
15 Записывает в bIsSingleton значение true
17 Записывает в TabLabel значение LOCTEXT("RigModuleAssetBrowserTabLabel", "Module Assets")
18 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.TabIcon")
20 Записывает в ViewMenuDescription значение LOCTEXT("RigModuleAssetBrowser_ViewMenu_Desc", "Module Assets")
21 Записывает в ViewMenuTooltip значение LOCTEXT("RigModuleAssetBrowser_ViewMenu_ToolTip", "Show the Module Assets Tab")
```

<a id="sym-49335"></a>

## FRigModuleAssetBrowserTabSummoner::CreateTabToolTipWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigModuleAssetBrowserTabSummoner.cpp, строка 24 · function

```
TSharedPtr<SToolTip> FRigModuleAssetBrowserTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 24–27

```
26 Возвращает IDocumentation::Get()->CreateToolTip(LOCTEXT("RigModuleAssetBrowserTooltip", "Drag and drop the rig modules into the Modular Rig Hierarchy tab."), NULL, TEXT("Shared/Editors/Persona"), TEXT("RigModuleAssetBrowser_Window"))
```

<a id="sym-49336"></a>

## FRigModuleAssetBrowserTabSummoner::CreateTabBody

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigModuleAssetBrowserTabSummoner.cpp, строка 29 · function

```
TSharedRef<SWidget> FRigModuleAssetBrowserTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат SNew с аргументами SRigModuleAssetBrowser. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает SNew(SRigModuleAssetBrowser)
```

<a id="sym-49337"></a>

## FRigModuleAssetBrowserTabSummoner::SpawnTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigModuleAssetBrowserTabSummoner.cpp, строка 34 · function

```
TSharedRef<SDockTab> FRigModuleAssetBrowserTabSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат FWorkflowTabFactory::SpawnTab с аргументами Info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает FWorkflowTabFactory::SpawnTab(Info)
```

<a id="sym-49338"></a>

## FRigModuleAssetBrowserTabSummoner::FRigModuleAssetBrowserTabSummoner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigModuleAssetBrowserTabSummoner.h, строка 15 · prototype

```
FRigModuleAssetBrowserTabSummoner::FRigModuleAssetBrowserTabSummoner(const TSharedPtr<FAssetEditorToolkit> & InEditorToolkit)
```

[Разбор связанной реализации](symbols-0050.md#sym-49334)

<a id="sym-49339"></a>

## FRigModuleAssetBrowserTabSummoner::CreateTabBody

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigModuleAssetBrowserTabSummoner.h, строка 16 · prototype

```
TSharedRef<SWidget> FRigModuleAssetBrowserTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49336)

<a id="sym-49340"></a>

## FRigModuleAssetBrowserTabSummoner::CreateTabToolTipWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigModuleAssetBrowserTabSummoner.h, строка 17 · prototype

```
TSharedPtr<SToolTip> FRigModuleAssetBrowserTabSummoner::CreateTabToolTipWidget(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49335)

<a id="sym-49341"></a>

## FRigModuleAssetBrowserTabSummoner::SpawnTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigModuleAssetBrowserTabSummoner.h, строка 18 · prototype

```
TSharedRef<SDockTab> FRigModuleAssetBrowserTabSummoner::SpawnTab(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49337)

<a id="sym-49342"></a>

## FRigOverrideListTabSummoner::FRigOverrideListTabSummoner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigOverrideListTabSummoner.cpp, строка 13 · function

```
FRigOverrideListTabSummoner::FRigOverrideListTabSummoner(const TSharedRef<IControlRigBaseEditor> & InControlRigEditor)
```

AST · строки 13–24

```
14 Инициализирует — : FWorkflowTabFactory(TabID, InControlRigEditor->GetHostingApp()) , ControlRigEditor(InControlRigEditor)
17 Записывает в TabLabel значение LOCTEXT("OverrideListTabLabel", "Active Overrides")
18 Записывает в TabIcon значение FSlateIcon(FAppStyle::Get().GetStyleSetName(), "DetailsView.OverrideInside.Hovered")
20 Записывает в bIsSingleton значение true
22 Записывает в ViewMenuDescription значение LOCTEXT("OverrideList_ViewMenu_Desc", "Active Overrides")
23 Записывает в ViewMenuTooltip значение LOCTEXT("OverrideList_ViewMenu_ToolTip", "Show the Active Overrides tab")
```

<a id="sym-49343"></a>

## FRigOverrideListTabSummoner::CreateTabBody

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigOverrideListTabSummoner.cpp, строка 26 · function

```
TSharedRef<SWidget> FRigOverrideListTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 26–41

```
28 Если (TSharedPtr<IControlRigBaseEditor> Editor = ControlRigEditor.Pin())
30   Если (FControlRigAssetInterfacePtr RigBlueprint = Editor->GetControlRigAssetInterface())
32     Вызывает check(RigBlueprint->IsModularRig())
34     Возвращает SNew(SOverrideListWidget) .SubjectsHash_Raw(RigBlueprint.GetInterface(), &IControlRigEditorAssetInterface::GetOverrideSubjectsHash) .Subjects_Raw(RigBlueprint.GetInterface(), &IControlRigEditorAssetInterface::GetOverrideSubjects)
40 Возвращает SNullWidget::NullWidget
```

<a id="sym-49344"></a>

## FRigOverrideListTabSummoner::FRigOverrideListTabSummoner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigOverrideListTabSummoner.h, строка 16 · prototype

```
FRigOverrideListTabSummoner::FRigOverrideListTabSummoner(const TSharedRef<IControlRigBaseEditor> & InControlRigEditor)
```

[Разбор связанной реализации](symbols-0050.md#sym-49342)

<a id="sym-49345"></a>

## FRigOverrideListTabSummoner::CreateTabBody

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigOverrideListTabSummoner.h, строка 18 · prototype

```
TSharedRef<SWidget> FRigOverrideListTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49343)

<a id="sym-49346"></a>

## FRigValidationTabSummoner::FRigValidationTabSummoner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigValidationTabSummoner.cpp, строка 14 · function

```
FRigValidationTabSummoner::FRigValidationTabSummoner(const TSharedRef<IControlRigBaseEditor> & InControlRigEditor)
```

AST · строки 14–25

```
15 Инициализирует — : FWorkflowTabFactory(TabID, InControlRigEditor->GetHostingApp()) , WeakControlRigEditor(InControlRigEditor)
18 Записывает в TabLabel значение LOCTEXT("RigValidationTabLabel", "Rig Validation")
19 Записывает в TabIcon значение FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), "RigValidation.TabIcon")
21 Записывает в bIsSingleton значение true
23 Записывает в ViewMenuDescription значение LOCTEXT("RigValidation_ViewMenu_Desc", "Rig Validation")
24 Записывает в ViewMenuTooltip значение LOCTEXT("RigValidation_ViewMenu_ToolTip", "Show the Rig Validation tab")
```

<a id="sym-49347"></a>

## FRigValidationTabSummoner::CreateTabBody

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigValidationTabSummoner.cpp, строка 27 · function

```
TSharedRef<SWidget> FRigValidationTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 27–47

```
29 Вызывает ensure(WeakControlRigEditor.IsValid())
30 Объявляет — TSharedRef<IRigVMEditor> EditorRef = WeakControlRigEditor.Pin()->SharedRigVMEditorRef();
31 Объявляет — TSharedPtr<FRigVMEditorBase> EditorPtr = StaticCastSharedPtr<FRigVMEditorBase>(EditorRef.ToSharedPtr());
33 Если (TSharedPtr<FRigVMEditorBase> Editor = EditorPtr)
35   Объявляет — FControlRigAssetInterfacePtr RigBlueprint(Editor->GetRigVMAssetInterface()->GetObject());
36   Вызывает check(RigBlueprint)
38   Объявляет — UControlRigValidator* Validator = RigBlueprint->GetValidator();
39   Вызывает check(Validator)
41   Объявляет — TSharedRef<SControlRigValidationWidget> ValidationWidget = SNew(SControlRigValidationWidget, Validator);
42   Вызывает Validator->SetControlRig(Cast<UControlRig>(RigBlueprint->GetObjectBeingDebugged()))
43   Возвращает ValidationWidget
46 Возвращает SNullWidget::NullWidget
```

<a id="sym-49348"></a>

## FRigValidationTabSummoner::FRigValidationTabSummoner

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigValidationTabSummoner.h, строка 16 · prototype

```
FRigValidationTabSummoner::FRigValidationTabSummoner(const TSharedRef<IControlRigBaseEditor> & InControlRigEditor)
```

[Разбор связанной реализации](symbols-0050.md#sym-49346)

<a id="sym-49349"></a>

## FRigValidationTabSummoner::CreateTabBody

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/RigValidationTabSummoner.h, строка 18 · prototype

```
TSharedRef<SWidget> FRigValidationTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49347)

<a id="sym-49350"></a>

## SControlRigAnimAttributeView::~SControlRigAnimAttributeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigAnimAttributeView.cpp, строка 17 · function

```
SControlRigAnimAttributeView::~SControlRigAnimAttributeView()
```

AST · строки 17–22

```
19 Вызывает StopObservingCurrentControlRig()
21 Вызывает ControlRigBlueprint->GetRigVMAssetInterface()->OnSetObjectBeingDebugged().RemoveAll(this)
```

<a id="sym-49351"></a>

## SControlRigAnimAttributeView::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigAnimAttributeView.cpp, строка 24 · function

```
void SControlRigAnimAttributeView::Construct(const FArguments & InArgs,TSharedRef<IControlRigBaseEditor> InControlRigEditor)
```

AST · строки 24–41

```
26 Вызывает SAssignNew(AttributeView, SAnimAttributeView)
28 Операция — ChildSlot [ AttributeView.ToSharedRef() ]
33 Записывает в ControlRigEditor значение InControlRigEditor
34 Записывает в ControlRigBlueprint значение ControlRigEditor.Pin()->GetControlRigAssetInterface()
35 Вызывает ControlRigBlueprint->GetRigVMAssetInterface()->OnSetObjectBeingDebugged().AddRaw(this, &SControlRigAnimAttributeView::HandleSetObjectBeingDebugged)
37 Если (UControlRig* ControlRig = Cast<UControlRig>(ControlRigBlueprint->GetObjectBeingDebugged()))
39   Вызывает StartObservingNewControlRig(ControlRig)
```

<a id="sym-49352"></a>

## SControlRigAnimAttributeView::HandleSetObjectBeingDebugged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigAnimAttributeView.cpp, строка 43 · function

```
void SControlRigAnimAttributeView::HandleSetObjectBeingDebugged(UObject * InObject)
```

AST · строки 43–56

```
45 Если (ControlRigBeingDebuggedPtr.Get() == InObject)
47   Завершает вызов без значения
50 Вызывает StopObservingCurrentControlRig()
52 Если (UControlRig* ControlRig = Cast<UControlRig>(InObject))
54   Вызывает StartObservingNewControlRig(ControlRig)
```

<a id="sym-49353"></a>

## SControlRigAnimAttributeView::StartObservingNewControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigAnimAttributeView.cpp, строка 59 · function

```
void SControlRigAnimAttributeView::StartObservingNewControlRig(UControlRig * InControlRig)
```

AST · строки 59–69

```
61 Если (InControlRig)
63   Вызывает InControlRig->OnPostForwardsSolve_AnyThread().RemoveAll(this)
64   Вызывает InControlRig->OnPostForwardsSolve_AnyThread().AddRaw(this, &SControlRigAnimAttributeView::HandleControlRigPostForwardSolve)
65   Вызывает InControlRig->SetEnableAnimAttributeTrace(true)
68 Записывает в ControlRigBeingDebuggedPtr значение InControlRig
```

<a id="sym-49354"></a>

## SControlRigAnimAttributeView::StopObservingCurrentControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigAnimAttributeView.cpp, строка 71 · function

```
void SControlRigAnimAttributeView::StopObservingCurrentControlRig()
```

AST · строки 71–86

```
73 Если (ControlRigBeingDebuggedPtr.IsValid())
75   Если (UControlRig* ControlRig = ControlRigBeingDebuggedPtr.Get())
77     Если (!URigVMHost::IsGarbageOrDestroyed(ControlRig))
79       Вызывает ControlRig->OnPostForwardsSolve_AnyThread().RemoveAll(this)
80       Вызывает ControlRig->SetEnableAnimAttributeTrace(false)
85 Вызывает ControlRigBeingDebuggedPtr.Reset()
```

<a id="sym-49355"></a>

## SControlRigAnimAttributeView::HandleControlRigPostForwardSolve

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigAnimAttributeView.cpp, строка 88 · function

```
void SControlRigAnimAttributeView::HandleControlRigPostForwardSolve(UControlRig * InControlRig,const FName & InEventName) const
```

AST · строки 88–114

```
92 Если (IsValid(InControlRig) && ensure(InControlRig == ControlRigBeingDebuggedPtr))
94   Если (InEventName == FRigUnit_BeginExecution::EventName)
96     Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(InControlRig->OuterSceneComponent.Get()))
98       Объявляет — const UE::Anim::FMeshAttributeContainer& InputSnapshot = InControlRig->InputAnimAttributeSnapshot;
99       Объявляет — const UE::Anim::FMeshAttributeContainer& OutputSnapshot = InControlRig->OutputAnimAttributeSnapshot;
101       Объявляет — const TArray<TTuple<FName, const UE::Anim::FMeshAttributeContainer&>> Snapshots = { {TEXT("Input") , InputSnapshot }, {TEXT("Output"), OutputSnapshot } };
107       Вызывает AttributeView->DisplayNewAttributeContainerSnapshots(Snapshots, SkeletalMeshComponent)
108       Завершает вызов без значения
113 Вызывает AttributeView->ClearListView()
```

<a id="sym-49356"></a>

## SControlRigAnimAttributeView::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigAnimAttributeView.h, строка 18 · function

```
SControlRigAnimAttributeView::SLATE_BEGIN_ARGS(SControlRigAnimAttributeView)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-49357"></a>

## SControlRigAnimAttributeView::~SControlRigAnimAttributeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigAnimAttributeView.h, строка 23 · prototype

```
SLATE_END_ARGS () SControlRigAnimAttributeView::~SControlRigAnimAttributeView()
```

Реализация для этой записи пока не установлена.

<a id="sym-49358"></a>

## SControlRigAnimAttributeView::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigAnimAttributeView.h, строка 25 · prototype

```
void SControlRigAnimAttributeView::Construct(const FArguments & InArgs,TSharedRef<IControlRigBaseEditor> InControlRigEditor)
```

[Разбор связанной реализации](symbols-0050.md#sym-49351)

<a id="sym-49359"></a>

## SControlRigAnimAttributeView::HandleSetObjectBeingDebugged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigAnimAttributeView.h, строка 27 · prototype

```
void SControlRigAnimAttributeView::HandleSetObjectBeingDebugged(UObject * InObject)
```

[Разбор связанной реализации](symbols-0050.md#sym-49352)

<a id="sym-49360"></a>

## SControlRigAnimAttributeView::StartObservingNewControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigAnimAttributeView.h, строка 29 · prototype

```
void SControlRigAnimAttributeView::StartObservingNewControlRig(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0050.md#sym-49353)

<a id="sym-49361"></a>

## SControlRigAnimAttributeView::StopObservingCurrentControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigAnimAttributeView.h, строка 30 · prototype

```
void SControlRigAnimAttributeView::StopObservingCurrentControlRig()
```

[Разбор связанной реализации](symbols-0050.md#sym-49354)

<a id="sym-49362"></a>

## SControlRigAnimAttributeView::HandleControlRigPostForwardSolve

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigAnimAttributeView.h, строка 32 · prototype

```
void SControlRigAnimAttributeView::HandleControlRigPostForwardSolve(UControlRig * InControlRig,const FName & InEventName) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49355)

<a id="sym-49363"></a>

## SControlRigShapeNameList::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.cpp, строка 12 · function

```
void SControlRigShapeNameList::Construct(const FArguments & InArgs,FRigControlElement * ControlElement,FControlRigAssetInterfacePtr InBlueprint)
```

AST · строки 12–17

```
14 Объявляет — TArray<FRigControlElement*> ControlElements;
15 Вызывает ControlElements.Add(ControlElement)
16 Возвращает Construct(InArgs, ControlElements, InBlueprint)
```

<a id="sym-49364"></a>

## SControlRigShapeNameList::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.cpp, строка 19 · function

```
void SControlRigShapeNameList::Construct(const FArguments & InArgs,TArray<FRigControlElement * > ControlElements,FControlRigAssetInterfacePtr InBlueprint)
```

AST · строки 19–32

```
21 Записывает в this->OnGetNameListContent значение InArgs._OnGetNameListContent
22 Вызывает this->ControlKeys.Reset()
24 Перебор — for(FRigControlElement* ControlElement : ControlElements)
26   Вызывает this->ControlKeys.Add(ControlElement->GetKey())
28 Записывает в this->Blueprint значение InBlueprint
29 Вызывает ensure(Blueprint)
31 Вызывает ConstructCommon()
```

<a id="sym-49365"></a>

## SControlRigShapeNameList::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.cpp, строка 34 · function

```
void SControlRigShapeNameList::Construct(const FArguments & InArgs,TArray<FRigControlElement> ControlElements,FControlRigAssetInterfacePtr InBlueprint)
```

AST · строки 34–47

```
36 Записывает в this->OnGetNameListContent значение InArgs._OnGetNameListContent
37 Вызывает this->ControlKeys.Reset()
39 Перебор — for(const FRigControlElement& ControlElement : ControlElements)
41   Вызывает this->ControlKeys.Add(ControlElement.GetKey())
43 Записывает в this->Blueprint значение InBlueprint
44 Вызывает ensure(Blueprint)
46 Вызывает ConstructCommon()
```

<a id="sym-49366"></a>

## SControlRigShapeNameList::BeginDestroy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.cpp, строка 49 · function

```
void SControlRigShapeNameList::BeginDestroy()
```

AST · строки 49–55

```
51 Если (NameListComboBox.IsValid())
53   Вызывает NameListComboBox->SetOptionsSource(&GetEmptyList())
```

<a id="sym-49367"></a>

## SControlRigShapeNameList::ConstructCommon

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.cpp, строка 57 · function

```
void SControlRigShapeNameList::ConstructCommon()
```

AST · строки 57–88

```
59 Вызывает SBox::Construct(SBox::FArguments())
61 Объявляет — TSharedPtr<FRigVMStringWithTag> InitialSelected;
62 Перебор — for (TSharedPtr<FRigVMStringWithTag> Item : GetNameList())
64   Если (Item->Equals(GetNameListText().ToString()))
66     Записывает в InitialSelected значение Item
70 Вызывает SetContent( SNew(SBox) .MinDesiredWidth(150) .MaxDesiredWidth(400) [ SAssignNew(NameListComboBox, SRigVMGraphPinNameListValueWidget) .OptionsSource(&GetNameList()) .OnGenerateWidget(this, &SControlRigShapeNameList::MakeNameListItemWidget) .OnSelectionChanged(this, &SControlRigShapeNameList::OnNameListChanged) .OnComboBoxOpening(this, &SControlRigShapeNameList::OnNameListComboBox) .InitiallySelectedItem(InitialSelected) .Content() [ SNew(STextBlock) .Text(this, &SControlRigShapeNameList::GetNameListText) ] ] )
```

<a id="sym-49368"></a>

## SControlRigShapeNameList::GetNameList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.cpp, строка 90 · function

```
const TArray<TSharedPtr<FRigVMStringWithTag>> & SControlRigShapeNameList::GetNameList() const
```

Границы Ctags · строки 90–97

```
92 Если (OnGetNameListContent.IsBound())
94   Возвращает OnGetNameListContent.Execute()
96 Возвращает GetEmptyList()
```

<a id="sym-49369"></a>

## SControlRigShapeNameList::GetNameListText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.cpp, строка 99 · function

```
FText SControlRigShapeNameList::GetNameListText() const
```

AST · строки 99–123

```
101 Объявляет — FName FirstName = NAME_None;
102 Объявляет — FText Text;
103 Цикл — for(int32 KeyIndex = 0; KeyIndex < ControlKeys.Num(); KeyIndex++)
105   Объявляет — const int32 ControlIndex = Blueprint->GetHierarchy()->GetIndex(ControlKeys[KeyIndex]);
106   Если (ControlIndex != INDEX_NONE)
108     Объявляет — const FName ShapeName = Blueprint->GetHierarchy()->GetChecked<FRigControlElement>(ControlIndex)->Settings.ShapeName;
109     Если (KeyIndex == 0)
111       Записывает в Text значение FText::FromName(ShapeName)
112       Записывает в FirstName значение ShapeName
114     Иначе
114       Если (FirstName != ShapeName)
116         Объявляет — static const FString MultipleValues = TEXT("Multiple Values");
117         Записывает в Text значение FText::FromString(MultipleValues)
118         Выходит из ближайшего цикла или switch — break;
122 Возвращает Text
```

<a id="sym-49370"></a>

## SControlRigShapeNameList::SetNameListText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.cpp, строка 125 · function

```
void SControlRigShapeNameList::SetNameListText(const FText & NewTypeInValue,ETextCommit::Type)
```

AST · строки 125–148

```
127 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("ControlRigEditor", "ChangeShapeName", "Change Shape Name"));
129 Цикл — for(int32 KeyIndex = 0; KeyIndex < ControlKeys.Num(); KeyIndex++)
131   Объявляет — const int32 ControlIndex = Blueprint->GetHierarchy()->GetIndex(ControlKeys[KeyIndex]);
132   Если (ControlIndex != INDEX_NONE)
134     Объявляет — const FName NewName = *NewTypeInValue.ToString();
135     Объявляет — URigHierarchy* Hierarchy = Blueprint->GetHierarchy();
137     Объявляет — FRigControlElement* ControlElement = Hierarchy->Get<FRigControlElement>(ControlIndex);
138     Если ((ControlElement != nullptr) && (ControlElement->Settings.ShapeName != NewName))
140       Вызывает Hierarchy->Modify()
142       Объявляет — FRigControlSettings Settings = ControlElement->Settings;
143       Записывает в Settings.ShapeName значение NewName
144       Вызывает Hierarchy->SetControlSettings(ControlElement, Settings, true, true, true)
```

<a id="sym-49371"></a>

## SControlRigShapeNameList::MakeNameListItemWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.cpp, строка 150 · function

```
TSharedRef<SWidget> SControlRigShapeNameList::MakeNameListItemWidget(TSharedPtr<FRigVMStringWithTag> InItem)
```

AST · строки 150–153

```
152 Возвращает SNew(STextBlock).Text(FText::FromString(InItem->GetString()))
```

<a id="sym-49372"></a>

## SControlRigShapeNameList::OnNameListChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.cpp, строка 155 · function

```
void SControlRigShapeNameList::OnNameListChanged(TSharedPtr<FRigVMStringWithTag> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 155–169

```
157 Если (SelectInfo != ESelectInfo::Direct)
159   Если (NewSelection.IsValid())
161     Объявляет — const FString& NewValue = NewSelection->GetString();
162     Вызывает SetNameListText(FText::FromString(NewValue), ETextCommit::OnEnter)
164   Иначе
166     Вызывает SetNameListText(FText(), ETextCommit::OnEnter)
```

<a id="sym-49373"></a>

## SControlRigShapeNameList::OnNameListComboBox

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.cpp, строка 171 · function

```
void SControlRigShapeNameList::OnNameListComboBox()
```

AST · строки 171–182

```
173 Объявляет — TSharedPtr<FRigVMStringWithTag> CurrentlySelected;
174 Перебор — for (TSharedPtr<FRigVMStringWithTag> Item : GetNameList())
176   Если (Item->Equals(GetNameListText().ToString()))
178     Записывает в CurrentlySelected значение Item
181 Вызывает NameListComboBox->SetSelectedItem(CurrentlySelected)
```

<a id="sym-49374"></a>

## SControlRigShapeNameList::DECLARE_DELEGATE_RetVal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.h, строка 17 · prototype

```
SControlRigShapeNameList::DECLARE_DELEGATE_RetVal(const TArray<TSharedPtr<FRigVMStringWithTag>> &,FOnGetNameListContent)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (const TArray<TSharedPtr<FRigVMStringWithTag>> &,FOnGetNameListContent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-49375"></a>

## SControlRigShapeNameList::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.h, строка 19 · function

```
SControlRigShapeNameList::SLATE_BEGIN_ARGS(SControlRigShapeNameList)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-49376"></a>

## SControlRigShapeNameList::SLATE_EVENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.h, строка 21 · function

```
SControlRigShapeNameList::SLATE_EVENT(FOnGetNameListContent,OnGetNameListContent)
```

Границы Ctags · строки 21–26

```
26 Пустое тело функции.
```

<a id="sym-49377"></a>

## SControlRigShapeNameList::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.h, строка 28 · function

```
void SControlRigShapeNameList::Construct(const FArguments & InArgs,TArray<FRigControlElement * > ControlElements,UControlRigBlueprint * InBlueprint)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-49378"></a>

## SControlRigShapeNameList::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.h, строка 30 · function

```
void SControlRigShapeNameList::Construct(const FArguments & InArgs,TArray<FRigControlElement> ControlElements,UControlRigBlueprint * InBlueprint)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-49379"></a>

## SControlRigShapeNameList::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.h, строка 32 · prototype

```
void SControlRigShapeNameList::Construct(const FArguments & InArgs,FRigControlElement * ControlElement,FControlRigAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0050.md#sym-49363)

<a id="sym-49380"></a>

## SControlRigShapeNameList::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.h, строка 33 · prototype

```
void SControlRigShapeNameList::Construct(const FArguments & InArgs,TArray<FRigControlElement * > ControlElements,FControlRigAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0050.md#sym-49364)

<a id="sym-49381"></a>

## SControlRigShapeNameList::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.h, строка 34 · prototype

```
void SControlRigShapeNameList::Construct(const FArguments & InArgs,TArray<FRigControlElement> ControlElements,FControlRigAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0050.md#sym-49365)

<a id="sym-49382"></a>

## SControlRigShapeNameList::BeginDestroy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.h, строка 35 · prototype

```
void SControlRigShapeNameList::BeginDestroy()
```

[Разбор связанной реализации](symbols-0050.md#sym-49366)

<a id="sym-49383"></a>

## SControlRigShapeNameList::ConstructCommon

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.h, строка 39 · prototype

```
void SControlRigShapeNameList::ConstructCommon()
```

[Разбор связанной реализации](symbols-0050.md#sym-49367)

<a id="sym-49384"></a>

## SControlRigShapeNameList::GetNameList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.h, строка 41 · prototype

```
const TArray<TSharedPtr<FRigVMStringWithTag>> & SControlRigShapeNameList::GetNameList() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49368)

<a id="sym-49385"></a>

## SControlRigShapeNameList::GetNameListText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.h, строка 42 · prototype

```
FText SControlRigShapeNameList::GetNameListText() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49369)

<a id="sym-49386"></a>

## SControlRigShapeNameList::SetNameListText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.h, строка 43 · prototype

```
void SControlRigShapeNameList::SetNameListText(const FText & NewTypeInValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0050.md#sym-49370)

<a id="sym-49387"></a>

## SControlRigShapeNameList::MakeNameListItemWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.h, строка 45 · prototype

```
TSharedRef<SWidget> SControlRigShapeNameList::MakeNameListItemWidget(TSharedPtr<FRigVMStringWithTag> InItem)
```

[Разбор связанной реализации](symbols-0050.md#sym-49371)

<a id="sym-49388"></a>

## SControlRigShapeNameList::OnNameListChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.h, строка 46 · prototype

```
void SControlRigShapeNameList::OnNameListChanged(TSharedPtr<FRigVMStringWithTag> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0050.md#sym-49372)

<a id="sym-49389"></a>

## SControlRigShapeNameList::OnNameListComboBox

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.h, строка 47 · prototype

```
void SControlRigShapeNameList::OnNameListComboBox()
```

[Разбор связанной реализации](symbols-0050.md#sym-49373)

<a id="sym-49390"></a>

## SControlRigShapeNameList::GetEmptyList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigGizmoNameList.h, строка 49 · function

```
const TArray<TSharedPtr<FRigVMStringWithTag>> & SControlRigShapeNameList::GetEmptyList()
```

Границы Ctags · строки 49–53

```
51 Объявляет — static const TArray< TSharedPtr<FRigVMStringWithTag> > EmptyList;
52 Возвращает EmptyList
```

<a id="sym-49391"></a>

## SControlRigValidationPassTableRow::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.cpp, строка 35 · function

```
void SControlRigValidationPassTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,SControlRigValidationWidget * InValidationWidget,TSharedRef<FControlRigValidationPassItem> InPassItem)
```

AST с фрагментами · строки 35–87

```
37 Вызывает STableRow<TSharedPtr<FControlRigValidationPassItem>>::Construct( STableRow<TSharedPtr<FControlRigValidationPassItem>>::FArguments() .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.0f, 4.0f, 0.f, 0.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 12.f, 0.f) [ SNew(STextBlock) .Text(InPassItem->DisplayText) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(InValidationWidget, &SControlRigValidationWidget::IsClassEnabled, InPassItem->Class) .OnCheckStateChanged(InValidationWidget, &SControlRigValidationWidget::SetClassEnabled, InPassItem->Class) ] ] + SVerticalBox::Slot() .Padding(24.0f, 4.0f, 0.f, 0.f) .AutoHeight() [ #if WITH_RIGVMLEGACYEDITOR SAssignNew(KismetInspector, SKismetInspector) #else SAssignNew(KismetInspector, SRigVMDetailsInspector) #endif .Visibility(InValidationWidget, &SControlRigValidationWidget::IsClassVisible, InPassItem->Class) .ShowTitleArea(false) ] ] , OwnerTable )
86 Вызывает RefreshDetails(InValidationWidget->Validator, InPassItem->Class)
```

<a id="sym-49392"></a>

## SControlRigValidationPassTableRow::RefreshDetails

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.cpp, строка 89 · function

```
void SControlRigValidationPassTableRow::RefreshDetails(UControlRigValidator * InValidator,UClass * InClass)
```

AST · строки 89–101

```
91 Вызывает check(InValidator)
93 Если (UControlRigValidationPass* Pass = InValidator->FindPass(InClass))
95   Вызывает KismetInspector->ShowDetailsForSingleObject(Pass)
97 Иначе
99   Вызывает KismetInspector->ShowDetailsForSingleObject(nullptr)
```

<a id="sym-49393"></a>

## SControlRigValidationWidget::SControlRigValidationWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.cpp, строка 107 · function

```
SControlRigValidationWidget::SControlRigValidationWidget()
```

AST · строки 107–113

```
108 Инициализирует — : ListingModel(FMessageLogListingModel::Create(TEXT("ValidationLog"))) , ListingView(FMessageLogListingViewModel::Create(ListingModel, LOCTEXT("ValidationLog", "Validation Log")))
111 Записывает в Validator значение nullptr
112 Вызывает ListingView->OnMessageTokenClicked().AddRaw(this, &SControlRigValidationWidget::HandleMessageTokenClicked)
```

<a id="sym-49394"></a>

## SControlRigValidationWidget::~SControlRigValidationWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.cpp, строка 115 · function

```
SControlRigValidationWidget::~SControlRigValidationWidget()
```

AST · строки 115–123

```
117 Если (Validator)
119   Вызывает Validator->SetControlRig(nullptr)
120   Вызывает Validator->OnClear().Unbind()
121   Вызывает Validator->OnReport().Unbind()
```

<a id="sym-49395"></a>

## SControlRigValidationWidget::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.cpp, строка 125 · function

```
void SControlRigValidationWidget::Construct(const FArguments & InArgs,UControlRigValidator * InValidator)
```

AST · строки 125–168

```
127 Записывает в Validator значение InValidator
129 Вызывает ClassItems.Reset()
130 Цикл — for (TObjectIterator<UClass> ClassIterator; ClassIterator; ++ClassIterator)
132   Объявляет — const bool bIsValidationPassChild = ClassIterator->IsChildOf(UControlRigValidationPass::StaticClass());
133   Если (bIsValidationPassChild && !ClassIterator->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
135     Вызывает ClassItems.Add(MakeShared<FControlRigValidationPassItem>(*ClassIterator))
139 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.0f, 4.0f, 0.f, 0.f) .AutoHeight() [ SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(SListView<TSharedPtr<FControlRigValidationPassItem>>) .ListItemsSource(&ClassItems) .OnGenerateRow(this, &SControlRigValidationWidget::GenerateClassListRow) .SelectionMode(ESelectionMode::None) ] ] + SVerticalBox::Slot() .Padding(4.0f, 4.0f, 0.f, 0.f) .AutoHeight() [ SNew(SMessageLogListing, ListingView) ] ]
166 Вызывает Validator->OnClear().BindRaw(this, &SControlRigValidationWidget::HandleClearMessages)
167 Вызывает Validator->OnReport().BindRaw(this, &SControlRigValidationWidget::HandleMessageReported)
```

<a id="sym-49396"></a>

## SControlRigValidationWidget::GenerateClassListRow

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.cpp, строка 170 · function

```
TSharedRef<ITableRow> SControlRigValidationWidget::GenerateClassListRow(TSharedPtr<FControlRigValidationPassItem> InItem,const TSharedRef<STableViewBase> & InOwningTable)
```

AST · строки 170–175

```
172 Объявляет — TSharedRef<SControlRigValidationPassTableRow> TableRow = SNew(SControlRigValidationPassTableRow, InOwningTable, this, InItem.ToSharedRef());
173 Вызывает TableRows.Add(InItem->Class, TableRow)
174 Возвращает TableRow
```

<a id="sym-49397"></a>

## SControlRigValidationWidget::IsClassEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.cpp, строка 177 · function

```
ECheckBoxState SControlRigValidationWidget::IsClassEnabled(UClass * InClass) const
```

AST · строки 177–184

```
179 Если (Validator)
181   Возвращает Validator->FindPass(InClass) != nullptr ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
183 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-49398"></a>

## SControlRigValidationWidget::IsClassVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.cpp, строка 186 · function

```
EVisibility SControlRigValidationWidget::IsClassVisible(UClass * InClass) const
```

AST · строки 186–193

```
188 Если (IsClassEnabled(InClass) == ECheckBoxState::Checked)
190   Возвращает EVisibility::Visible
192 Возвращает EVisibility::Collapsed
```

<a id="sym-49399"></a>

## SControlRigValidationWidget::SetClassEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.cpp, строка 195 · function

```
void SControlRigValidationWidget::SetClassEnabled(ECheckBoxState NewState,UClass * InClass)
```

AST · строки 195–214

```
197 Если (Validator)
199   Если (NewState == ECheckBoxState::Checked)
201     Вызывает Validator->AddPass(InClass)
203   Иначе
205     Вызывает Validator->RemovePass(InClass)
208   Если (TSharedRef<SControlRigValidationPassTableRow>* TableRowPtr = TableRows.Find(InClass))
210     Объявляет — TSharedRef<SControlRigValidationPassTableRow>& TableRow = *TableRowPtr;
211     Вызывает TableRow->RefreshDetails(Validator, InClass)
```

<a id="sym-49400"></a>

## SControlRigValidationWidget::HandleClearMessages

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.cpp, строка 216 · function

```
void SControlRigValidationWidget::HandleClearMessages()
```

Передаёт управление ListingModel->ClearMessages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает ListingModel->ClearMessages()
```

<a id="sym-49401"></a>

## SControlRigValidationWidget::HandleMessageReported

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.cpp, строка 221 · function

```
void SControlRigValidationWidget::HandleMessageReported(EMessageSeverity::Type InSeverity,const FRigElementKey & InKey,float InQuality,const FString & InMessage)
```

AST · строки 221–246

```
223 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(InSeverity);
225 Если (InKey.IsValid())
227   Объявляет — FString TypeString = StaticEnum<ERigElementType>()->GetDisplayNameTextByValue((int64)InKey.Type).ToString();
228   Объявляет — FString KeyString = FString::Printf(TEXT("%s %s"), *TypeString, *InKey.Name.ToString());
229   Вызывает Message->AddToken(FAssetNameToken::Create(KeyString))
240 Если (!InMessage.IsEmpty())
242   Вызывает Message->AddToken(FTextToken::Create(FText::FromString(InMessage)))
245 Вызывает ListingModel->AddMessage(Message, false, true)
```

<a id="sym-49402"></a>

## SControlRigValidationWidget::HandleMessageTokenClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.cpp, строка 248 · function

```
void SControlRigValidationWidget::HandleMessageTokenClicked(const TSharedRef<class IMessageToken> & InToken)
```

AST · строки 248–279

```
250 Если (UControlRig* ControlRig = Validator->GetControlRig())
252   Если (InToken->GetType() == EMessageToken::AssetName)
254     Объявляет — FString Content = StaticCastSharedRef<FAssetNameToken>(InToken)->GetAssetName();
256     Объявляет — FString Left, Right;
257     Если (Content.Split(TEXT(" "), &Left, &Right))
259       Объявляет — int32 TypeIndex = StaticEnum<ERigElementType>()->GetIndexByNameString(Left);
260       Если (TypeIndex != INDEX_NONE)
262         Объявляет — FRigElementKey Key(*Right, (ERigElementType)StaticEnum<ERigElementType>()->GetValueByIndex(TypeIndex));
264         Если (FControlRigAssetInterfacePtr EditorAsset = ControlRig->GetAssetReference().GetEditorAsset())
266           Вызывает EditorAsset->GetHierarchyController()->ClearSelection()
267           Вызывает EditorAsset->GetHierarchyController()->SelectElement(Key, true)
269           Если (URigHierarchyController* Controller = ControlRig->GetHierarchy()->GetController())
271             Вызывает Controller->ClearSelection()
272             Вызывает Controller->SelectElement(Key, true)
```

<a id="sym-49403"></a>

## FControlRigValidationPassItem::FControlRigValidationPassItem

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.h, строка 25 · function

```
FControlRigValidationPassItem::FControlRigValidationPassItem(UClass * InClass)
```

AST · строки 25–30

```
26 Инициализирует — : Class(InClass)
28 Объявляет — static const FName DisplayName(TEXT("DisplayName"));
29 Записывает в DisplayText значение FText::FromString(Class->GetMetaData(DisplayName))
```

<a id="sym-49404"></a>

## SControlRigValidationPassTableRow::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.h, строка 41 · function

```
SControlRigValidationPassTableRow::SLATE_BEGIN_ARGS(SControlRigValidationPassTableRow)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-49405"></a>

## SControlRigValidationPassTableRow::SLATE_END_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.h, строка 42 · prototype

```
SControlRigValidationPassTableRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-49406"></a>

## SControlRigValidationPassTableRow::RefreshDetails

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.h, строка 45 · prototype

```
void SControlRigValidationPassTableRow::RefreshDetails(UControlRigValidator * InValidator,UClass * InClass)
```

[Разбор связанной реализации](symbols-0050.md#sym-49392)

<a id="sym-49407"></a>

## SControlRigValidationWidget::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.h, строка 58 · function

```
SControlRigValidationWidget::SLATE_BEGIN_ARGS(SControlRigValidationWidget)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-49408"></a>

## SControlRigValidationWidget::SControlRigValidationWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.h, строка 61 · prototype

```
SLATE_END_ARGS () SControlRigValidationWidget::SControlRigValidationWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-49409"></a>

## SControlRigValidationWidget::~SControlRigValidationWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.h, строка 62 · prototype

```
SControlRigValidationWidget::~SControlRigValidationWidget()
```

[Разбор связанной реализации](symbols-0050.md#sym-49394)

<a id="sym-49410"></a>

## SControlRigValidationWidget::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.h, строка 64 · prototype

```
void SControlRigValidationWidget::Construct(const FArguments & InArgs,UControlRigValidator * InValidator)
```

[Разбор связанной реализации](symbols-0050.md#sym-49395)

<a id="sym-49411"></a>

## SControlRigValidationWidget::GenerateClassListRow

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.h, строка 66 · prototype

```
TSharedRef<ITableRow> SControlRigValidationWidget::GenerateClassListRow(TSharedPtr<FControlRigValidationPassItem> InItem,const TSharedRef<STableViewBase> & InOwningTable)
```

[Разбор связанной реализации](symbols-0050.md#sym-49396)

<a id="sym-49412"></a>

## SControlRigValidationWidget::IsClassEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.h, строка 67 · prototype

```
ECheckBoxState SControlRigValidationWidget::IsClassEnabled(UClass * InClass) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49397)

<a id="sym-49413"></a>

## SControlRigValidationWidget::IsClassVisible

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.h, строка 68 · prototype

```
EVisibility SControlRigValidationWidget::IsClassVisible(UClass * InClass) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49398)

<a id="sym-49414"></a>

## SControlRigValidationWidget::SetClassEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.h, строка 69 · prototype

```
void SControlRigValidationWidget::SetClassEnabled(ECheckBoxState NewState,UClass * InClass)
```

[Разбор связанной реализации](symbols-0050.md#sym-49399)

<a id="sym-49415"></a>

## SControlRigValidationWidget::HandleClearMessages

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.h, строка 73 · prototype

```
void SControlRigValidationWidget::HandleClearMessages()
```

[Разбор связанной реализации](symbols-0050.md#sym-49400)

<a id="sym-49416"></a>

## SControlRigValidationWidget::HandleMessageReported

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.h, строка 74 · prototype

```
void SControlRigValidationWidget::HandleMessageReported(EMessageSeverity::Type InSeverity,const FRigElementKey & InKey,float InQuality,const FString & InMessage)
```

[Разбор связанной реализации](symbols-0050.md#sym-49401)

<a id="sym-49417"></a>

## SControlRigValidationWidget::HandleMessageTokenClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SControlRigValidationWidget.h, строка 75 · prototype

```
void SControlRigValidationWidget::HandleMessageTokenClicked(const TSharedRef<class IMessageToken> & InToken)
```

[Разбор связанной реализации](symbols-0050.md#sym-49402)

<a id="sym-49418"></a>

## FModularRigEventEntry::FModularRigEventEntry

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 25 · function

```
FModularRigEventEntry::FModularRigEventEntry(int32 InEventIndex,const FName & InEventName,const FModuleInstanceHandle & InModule,bool InExecuted,double InDurationMicroSeconds)
```

AST · строки 25–32

```
26 Инициализирует — : EventIndex(InEventIndex) , EventName(InEventName) , Module(InModule) , bExecuted(InExecuted)
31 Вызывает UpdateDurationMicroSeconds(InDurationMicroSeconds)
```

<a id="sym-49419"></a>

## FModularRigEventEntry::MakeTreeRowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 34 · function

```
TSharedRef<ITableRow> FModularRigEventEntry::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FModularRigEventEntry> InEntry,TSharedRef<FUICommandList> InCommandList,TSharedPtr<SModularRigEventQueueView> InEventQueueView)
```

Возвращает результат SNew с аргументами SModularRigEventItem, InOwnerTable, InEntry, InCommandList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает SNew(SModularRigEventItem, InOwnerTable, InEntry, InCommandList)
```

<a id="sym-49420"></a>

## FModularRigEventEntry::UpdateDurationMicroSeconds

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 39 · function

```
void FModularRigEventEntry::UpdateDurationMicroSeconds(double InDurationMicroSeconds)
```

AST · строки 39–58

```
41 Записывает в MicroSeconds значение 0
42 Если (!bExecuted)
44   Завершает вызов без значения
47 Если (MicroSecondsFrames.Num() == 100)
49   Вызывает MicroSecondsFrames.RemoveAt(0, EAllowShrinking::No)
51 Вызывает MicroSecondsFrames.Add(InDurationMicroSeconds)
53 Перебор — for (const double& Frame : MicroSecondsFrames)
55   Обновляет MicroSeconds операцией += с Frame
57 Обновляет MicroSeconds операцией /= с static_cast<double>(MicroSecondsFrames.Num())
```

<a id="sym-49421"></a>

## SModularRigEventItem::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 63 · function

```
void SModularRigEventItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FModularRigEventEntry> InEventEntry,TSharedRef<FUICommandList> InCommandList)
```

AST · строки 63–157

```
65 Записывает в WeakEventEntry значение InEventEntry
66 Записывает в WeakCommandList значение InCommandList
68 Объявляет — TSharedPtr< STextBlock > NumberWidget;
69 Объявляет — TSharedPtr< STextBlock > TextWidget;
71 Объявляет — const FSlateBrush* Icon = FSlateIcon(TEXT("RigVMEditor"), "RigVM.Unit").GetIcon();
73 Вызывает STableRow<TSharedPtr<FModularRigEventEntry>>::Construct( STableRow<TSharedPtr<FModularRigEventEntry>>::FArguments() .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .MaxWidth(35.f) .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SAssignNew(NumberWidget, STextBlock) .Text(this, &SModularRigEventItem::GetIndexText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SHorizontalBox::Slot() .MaxWidth(22.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(Icon) ] + SHorizontalBox::Slot() .Padding(4.f, 1, 1, 1) .FillWidth(1.f) .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SAssignNew(TextWidget, STextBlock) .Text(this, &SModularRigEventItem::GetEventLabelText) .Font(this, &SModularRigEventItem::GetEventLabelFont) .ToolTipText(this, &SModularRigEventItem::GetTooltip) .Justification(ETextJustify::Left) ] + SHorizontalBox::Slot() .Padding(8.f, 1, 1, 1) .FillWidth(1.f) .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SAssignNew(TextWidget, STextBlock) .Text(this, &SModularRigEventItem::GetModuleLabelText) .Font(this, &SModularRigEventItem::GetModuleLabelFont) .ToolTipText(this, &SModularRigEventItem::GetTooltip) .Justification(ETextJustify::Left) ] ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(20, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(this, &SModularRigEventItem::GetDurationText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ], OwnerTable)
```

<a id="sym-49422"></a>

## SModularRigEventItem::GetIndexText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 159 · function

```
FText SModularRigEventItem::GetIndexText() const
```

AST · строки 159–163

```
161 Объявляет — const FString IndexStr = FString::FromInt(WeakEventEntry.Pin()->EventIndex) + TEXT(".");
162 Возвращает FText::FromString(IndexStr)
```

<a id="sym-49423"></a>

## SModularRigEventItem::GetModuleLabelText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 165 · function

```
FText SModularRigEventItem::GetModuleLabelText() const
```

AST · строки 165–168

```
167 Возвращает (FText::FromName(WeakEventEntry.Pin()->Module.GetModuleName()))
```

<a id="sym-49424"></a>

## SModularRigEventItem::GetModuleLabelFont

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 170 · function

```
FSlateFontInfo SModularRigEventItem::GetModuleLabelFont() const
```

Возвращает результат IDetailLayoutBuilder::GetDetailFontBold без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает IDetailLayoutBuilder::GetDetailFontBold()
```

<a id="sym-49425"></a>

## SModularRigEventItem::GetEventLabelText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 175 · function

```
FText SModularRigEventItem::GetEventLabelText() const
```

AST · строки 175–178

```
177 Возвращает (FText::FromName(WeakEventEntry.Pin()->EventName))
```

<a id="sym-49426"></a>

## SModularRigEventItem::GetEventLabelFont

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 180 · function

```
FSlateFontInfo SModularRigEventItem::GetEventLabelFont() const
```

Возвращает результат IDetailLayoutBuilder::GetDetailFont без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает IDetailLayoutBuilder::GetDetailFont()
```

<a id="sym-49427"></a>

## SModularRigEventItem::GetTooltip

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 185 · function

```
FText SModularRigEventItem::GetTooltip() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–189

```
188 Возвращает FText()
```

<a id="sym-49428"></a>

## SModularRigEventItem::GetDurationText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 191 · function

```
FText SModularRigEventItem::GetDurationText() const
```

AST · строки 191–204

```
193 Если (WeakEventEntry.IsValid())
195   Если (TSharedPtr<FModularRigEventEntry> Entry = WeakEventEntry.Pin())
197     Если (!Entry->MicroSecondsFrames.IsEmpty())
199       Возвращает FText::FromString(FString::Printf(TEXT("%.02f µs"), (float)Entry->MicroSeconds))
203 Возвращает FText()
```

<a id="sym-49429"></a>

## SModularRigEventQueueView::~SModularRigEventQueueView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 210 · function

```
SModularRigEventQueueView::~SModularRigEventQueueView()
```

AST · строки 210–226

```
212 Если (TSharedPtr<IControlRigBaseEditor> Editor = WeakEditor.Pin())
214   Если (OnControlRigExecutedHandle.IsValid())
216     Если (URigVMHost* ModularRig = Editor->GetRigVMHost())
218       Вызывает ModularRig->OnExecuted_AnyThread().Remove(OnControlRigExecutedHandle)
221   Если (OnPreviewHostUpdatedHandle.IsValid())
223     Вызывает Editor->SharedRigVMEditorRef()->OnPreviewHostUpdated().Remove(OnPreviewHostUpdatedHandle)
```

<a id="sym-49430"></a>

## SModularRigEventQueueView::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 228 · function

```
void SModularRigEventQueueView::Construct(const FArguments & InArgs,TSharedRef<IControlRigBaseEditor> InControlRigEditor)
```

AST · строки 228–289

```
230 Записывает в WeakEditor значение InControlRigEditor
231 Записывает в CommandList значение MakeShared<FUICommandList>()
233 Вызывает BindCommands()
235 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) .Padding(0.0f) [ SNew(SBorder) .Padding(0.0f) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Top) [ SNew(SHorizontalBox) //.Visibility(this, &SRigHierarchy::IsSearchbarVisible) +SHorizontalBox::Slot() .AutoWidth() +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(3.0f, 1.0f) [ SAssignNew(FilterBox, SSearchBox) .OnTextChanged(this, &SModularRigEventQueueView::OnFilterTextChanged) ] ] ] ] +SVerticalBox::Slot() .Padding(0.0f, 0.0f) [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("SCSEditor.TreePanel")) [ SAssignNew(TreeView, STreeView<TSharedPtr<FModularRigEventEntry>>) .TreeItemsSource(&Events) .SelectionMode(ESelectionMode::Multi) .OnGenerateRow(this, &SModularRigEventQueueView::MakeTableRowWidget) .OnGetChildren(this, &SModularRigEventQueueView::HandleGetChildrenForTree) .OnSelectionChanged(this, &SModularRigEventQueueView::OnSelectionChanged) ] ] ]
284 Если (TSharedPtr<IControlRigBaseEditor> Editor = WeakEditor.Pin())
286   Записывает в OnPreviewHostUpdatedHandle значение Editor->SharedRigVMEditorRef()->OnPreviewHostUpdated().AddSP(this, &SModularRigEventQueueView::HandlePreviewHostUpdated)
287   Вызывает HandlePreviewHostUpdated(&Editor->SharedRigVMEditorRef().Get())
```

<a id="sym-49431"></a>

## SModularRigEventQueueView::OnSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 291 · function

```
void SModularRigEventQueueView::OnSelectionChanged(TSharedPtr<FModularRigEventEntry> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 291–344

```
293 Если (bIsSelecting)
295   Завершает вызов без значения
297 Объявляет — TGuardValue<bool> SelectionGuard(bIsSelecting, true);
299 Если (!WeakModularRigController.IsValid())
301   Завершает вызов без значения
304 Объявляет — UModularRigController* ModularRigController = WeakModularRigController.Get();
305 Если (ModularRigController == nullptr)
307   Завершает вызов без значения
310 Объявляет — TArray<TSharedPtr<FModularRigEventEntry>> SelectedItems = TreeView->GetSelectedItems();
311 Если (SelectedItems.Num() > 0)
313   Если (TSharedPtr<IControlRigBaseEditor> Editor = WeakEditor.Pin())
315     Объявляет — TArray<FName> SelectedModules;
316     Перебор — for (const TSharedPtr<FModularRigEventEntry>& Item : SelectedItems)
318       Вызывает SelectedModules.AddUnique(Item->Module.GetModuleName())
321     Объявляет — const TArray<FName> PreviouslySelectedModules = Editor->GetSelectedModules();
323     Если (SelectedModules.Num() == PreviouslySelectedModules.Num())
325       Объявляет — bool bFoundDifference = false;
326       Перебор — for (const FName& SelectedModule : SelectedModules)
328         Если (!PreviouslySelectedModules.Contains(SelectedModule))
330           Записывает в bFoundDifference значение true
331           Выходит из ближайшего цикла или switch — break;
335       Если (!bFoundDifference)
337         Завершает вызов без значения
341     Вызывает ModularRigController->SetModuleSelection(SelectedModules)
```

<a id="sym-49432"></a>

## SModularRigEventQueueView::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 346 · function

```
void SModularRigEventQueueView::BindCommands()
```

AST · строки 346–351

```
349 Объявляет — const FModularRigEventQueueCommands& Commands = FModularRigEventQueueCommands::Get();
350 Вызывает CommandList->MapAction(Commands.FocusOnSelection, FExecuteAction::CreateSP(this, &SModularRigEventQueueView::HandleFocusOnSelectedModule))
```

<a id="sym-49433"></a>

## SModularRigEventQueueView::MakeTableRowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 353 · function

```
TSharedRef<ITableRow> SModularRigEventQueueView::MakeTableRowWidget(TSharedPtr<FModularRigEventEntry> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 353–356

```
355 Возвращает InItem->MakeTreeRowWidget(OwnerTable, InItem.ToSharedRef(), CommandList.ToSharedRef(), SharedThis(this))
```

<a id="sym-49434"></a>

## SModularRigEventQueueView::HandleGetChildrenForTree

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 358 · function

```
void SModularRigEventQueueView::HandleGetChildrenForTree(TSharedPtr<FModularRigEventEntry> InItem,TArray<TSharedPtr<FModularRigEventEntry>> & OutChildren)
```

AST · строки 358–362

```
360 Пустое тело функции.
```

<a id="sym-49435"></a>

## SModularRigEventQueueView::PopulateEventQueueView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 364 · function

```
bool SModularRigEventQueueView::PopulateEventQueueView(const UModularRig * InModularRig)
```

AST · строки 364–406

```
366 Если (InModularRig)
368   Объявляет — const FString FilterString = FilterText.ToString();
371   Объявляет — const FRigModuleExecutionQueue Queue = InModularRig->GetLastExecutionQueue();
372   Объявляет — const uint32 Hash = HashCombine(GetTypeHash(Queue), GetTypeHash(FilterString));
373   Если (Hash != LastHash)
375     Вызывает Events.Reset()
377     Цикл — for (int32 Index = 0; Index < Queue.Elements.Num(); Index++)
379       Объявляет — const FRigModuleExecutionElement& Element = Queue.Elements[Index];
380       Если (!FilterString.IsEmpty())
382         Если (!Element.EventName.ToString().Contains(FilterString, ESearchCase::IgnoreCase) && !Element.ModuleName.ToString().Contains(FilterString, ESearchCase::IgnoreCase))
385           Переходит к следующей итерации — continue;
388       Объявляет — TSharedPtr<FModularRigEventEntry> NewEntry = MakeShared<FModularRigEventEntry>(Index, Element.EventName, FModuleInstanceHandle(InModularRig, Element.ModuleInstance), Element.bExecuted, Element.DurationInMicroSeconds);
389       Вызывает Events.Add(NewEntry)
392     Записывает в LastHash значение Hash
393     Возвращает true
395   Иначе
397     Цикл — for (int32 Index = 0; Index < Events.Num(); Index++)
399       Объявляет — const int32 QueueIndex = Events[Index]->EventIndex;
400       Вызывает Events[Index]->UpdateDurationMicroSeconds(Queue.Elements[QueueIndex].DurationInMicroSeconds)
405 Возвращает false
```

<a id="sym-49436"></a>

## SModularRigEventQueueView::RefreshTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 408 · function

```
void SModularRigEventQueueView::RefreshTreeView(const UModularRig * InModularRig)
```

AST · строки 408–414

```
410 Если (PopulateEventQueueView(InModularRig))
412   Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-49437"></a>

## SModularRigEventQueueView::HandleFocusOnSelectedModule

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 416 · function

```
void SModularRigEventQueueView::HandleFocusOnSelectedModule()
```

AST · строки 416–419

```
418 Вызывает OnSelectionChanged(TSharedPtr<FModularRigEventEntry>(), ESelectInfo::Direct)
```

<a id="sym-49438"></a>

## SModularRigEventQueueView::OnFilterTextChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 421 · function

```
void SModularRigEventQueueView::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 421–428

```
423 Записывает в FilterText значение SearchText
424 Если (const UModularRig* ModularRig = WeakModularRig.Get())
426   Вызывает RefreshTreeView(ModularRig)
```

<a id="sym-49439"></a>

## SModularRigEventQueueView::HandleModularRigExecuted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 430 · function

```
void SModularRigEventQueueView::HandleModularRigExecuted(class URigVMHost * InModularRig,const FName & InEventName)
```

AST · строки 430–443

```
432 Если (!WeakModularRig.IsValid())
434   Завершает вызов без значения
437 Если (WeakModularRig.Get() != InModularRig)
439   Завершает вызов без значения
442 Вызывает RefreshTreeView(Cast<UModularRig>(InModularRig))
```

<a id="sym-49440"></a>

## SModularRigEventQueueView::HandleModularRigModelModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 445 · function

```
void SModularRigEventQueueView::HandleModularRigModelModified(EModularRigNotification InNotification,const FRigModuleReference * InModuleReference)
```

AST · строки 445–473

```
447 Если (bIsSelecting)
449   Завершает вызов без значения
451 Объявляет — TGuardValue<bool> SelectionGuard(bIsSelecting, true);
453 Если (InNotification == EModularRigNotification::ModuleSelected)
455   Перебор — for (const TSharedPtr<FModularRigEventEntry>& Entry : Events)
457     Если (Entry->Module.GetModuleName() == InModuleReference->GetName())
459       Вызывает TreeView->SetItemSelection(Entry, true, ESelectInfo::Type::Direct)
463 Иначе
463   Если (InNotification == EModularRigNotification::ModuleDeselected)
465     Перебор — for (const TSharedPtr<FModularRigEventEntry>& Entry : Events)
467       Если (Entry->Module.GetModuleName() == InModuleReference->GetName())
469         Вызывает TreeView->SetItemSelection(Entry, false, ESelectInfo::Type::Direct)
```

<a id="sym-49441"></a>

## SModularRigEventQueueView::HandlePreviewHostUpdated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.cpp, строка 475 · function

```
void SModularRigEventQueueView::HandlePreviewHostUpdated(IRigVMEditor * InEditor)
```

AST · строки 475–512

```
477 Если (WeakModularRig.IsValid() && OnControlRigExecutedHandle.IsValid())
479   Если (UModularRig* ModularRig = WeakModularRig.Get())
481     Вызывает ModularRig->OnExecuted_AnyThread().Remove(OnControlRigExecutedHandle)
485 Если (WeakModularRigController.IsValid())
487   Если (UModularRigController* Controller = WeakModularRigController.Get())
489     Вызывает Controller->OnModified().Remove(OnModularRigModelModifiedHandle)
493 Вызывает WeakModularRig.Reset()
494 Вызывает WeakModularRigController.Reset()
496 Если (UModularRig* ModularRig = Cast<UModularRig>(InEditor->GetRigVMHost()))
498   Записывает в WeakModularRig значение ModularRig
500   Записывает в OnControlRigExecutedHandle значение ModularRig->OnExecuted_AnyThread().AddSP(this, &SModularRigEventQueueView::HandleModularRigExecuted)
501   Вызывает RefreshTreeView(ModularRig)
503   Если (UControlRigBlueprint* ControlRigBlueprint = Cast<UControlRigBlueprint>(ModularRig->GetClass()->ClassGeneratedBy))
505     Если (UModularRigController* Controller = ControlRigBlueprint->GetModularRigController())
507       Записывает в WeakModularRigController значение Controller
508       Вызывает Controller->OnModified().AddSP(this, &SModularRigEventQueueView::HandleModularRigModelModified)
```

<a id="sym-49442"></a>

## FModularRigEventEntry::FModularRigEventEntry

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 21 · prototype

```
UE_API FModularRigEventEntry::FModularRigEventEntry(int32 InEventIndex,const FName & InEventName,const FModuleInstanceHandle & InModule,bool InExecuted,double InDurationMicroSeconds)
```

[Разбор связанной реализации](symbols-0050.md#sym-49418)

<a id="sym-49443"></a>

## FModularRigEventEntry::MakeTreeRowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 23 · prototype

```
UE_API TSharedRef<ITableRow> FModularRigEventEntry::MakeTreeRowWidget(const TSharedRef<STableViewBase> & InOwnerTable,TSharedRef<FModularRigEventEntry> InEntry,TSharedRef<FUICommandList> InCommandList,TSharedPtr<SModularRigEventQueueView> InEventQueueView)
```

[Разбор связанной реализации](symbols-0050.md#sym-49419)

<a id="sym-49444"></a>

## FModularRigEventEntry::UpdateDurationMicroSeconds

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 25 · prototype

```
void FModularRigEventEntry::UpdateDurationMicroSeconds(double InDurationMicroSeconds)
```

[Разбор связанной реализации](symbols-0050.md#sym-49420)

<a id="sym-49445"></a>

## SModularRigEventItem::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 37 · function

```
SModularRigEventItem::SLATE_BEGIN_ARGS(SModularRigEventItem)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-49446"></a>

## SModularRigEventItem::SLATE_END_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 38 · prototype

```
SModularRigEventItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-49447"></a>

## SModularRigEventItem::GetIndexText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 46 · prototype

```
FText SModularRigEventItem::GetIndexText() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49422)

<a id="sym-49448"></a>

## SModularRigEventItem::GetModuleLabelText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 47 · prototype

```
FText SModularRigEventItem::GetModuleLabelText() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49423)

<a id="sym-49449"></a>

## SModularRigEventItem::GetModuleLabelFont

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 48 · prototype

```
FSlateFontInfo SModularRigEventItem::GetModuleLabelFont() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49424)

<a id="sym-49450"></a>

## SModularRigEventItem::GetEventLabelText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 49 · prototype

```
FText SModularRigEventItem::GetEventLabelText() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49425)

<a id="sym-49451"></a>

## SModularRigEventItem::GetEventLabelFont

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 50 · prototype

```
FSlateFontInfo SModularRigEventItem::GetEventLabelFont() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49426)

<a id="sym-49452"></a>

## SModularRigEventItem::GetTooltip

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 51 · prototype

```
FText SModularRigEventItem::GetTooltip() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49427)

<a id="sym-49453"></a>

## SModularRigEventItem::GetDurationText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 52 · prototype

```
FText SModularRigEventItem::GetDurationText() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49428)

<a id="sym-49454"></a>

## SModularRigEventQueueView::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 58 · function

```
SModularRigEventQueueView::SLATE_BEGIN_ARGS(SModularRigEventQueueView)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-49455"></a>

## SModularRigEventQueueView::SLATE_END_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 59 · prototype

```
SModularRigEventQueueView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-49456"></a>

## SModularRigEventQueueView::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 63 · prototype

```
UE_API void SModularRigEventQueueView::Construct(const FArguments & InArgs,TSharedRef<IControlRigBaseEditor> InControlRigEditor)
```

[Разбор связанной реализации](symbols-0050.md#sym-49430)

<a id="sym-49457"></a>

## SModularRigEventQueueView::OnSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 66 · prototype

```
UE_API void SModularRigEventQueueView::OnSelectionChanged(TSharedPtr<FModularRigEventEntry> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0050.md#sym-49431)

Комментарий исходника

```
Set Selection Changed
```

<a id="sym-49458"></a>

## SModularRigEventQueueView::RefreshTreeView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 71 · prototype

```
UE_API void SModularRigEventQueueView::RefreshTreeView(const UModularRig * InModularRig)
```

[Разбор связанной реализации](symbols-0050.md#sym-49436)

Комментарий исходника

```
Rebuild the tree view
```

<a id="sym-49459"></a>

## SModularRigEventQueueView::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 76 · prototype

```
UE_API void SModularRigEventQueueView::BindCommands()
```

[Разбор связанной реализации](symbols-0050.md#sym-49432)

Комментарий исходника

```
Bind commands that this widget handles
```

<a id="sym-49460"></a>

## SModularRigEventQueueView::MakeTableRowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 79 · prototype

```
UE_API TSharedRef<ITableRow> SModularRigEventQueueView::MakeTableRowWidget(TSharedPtr<FModularRigEventEntry> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0050.md#sym-49433)

Комментарий исходника

```
Make a row widget for the table
```

<a id="sym-49461"></a>

## SModularRigEventQueueView::HandleGetChildrenForTree

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 82 · prototype

```
UE_API void SModularRigEventQueueView::HandleGetChildrenForTree(TSharedPtr<FModularRigEventEntry> InItem,TArray<TSharedPtr<FModularRigEventEntry>> & OutChildren)
```

[Разбор связанной реализации](symbols-0050.md#sym-49434)

Комментарий исходника

```
Get children for the tree
```

<a id="sym-49462"></a>

## SModularRigEventQueueView::HandleFocusOnSelectedModule

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 85 · prototype

```
UE_API void SModularRigEventQueueView::HandleFocusOnSelectedModule()
```

[Разбор связанной реализации](symbols-0050.md#sym-49437)

Комментарий исходника

```
Focus on the selected module in the rig
```

<a id="sym-49463"></a>

## SModularRigEventQueueView::OnFilterTextChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 90 · prototype

```
UE_API void SModularRigEventQueueView::OnFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0050.md#sym-49438)

<a id="sym-49464"></a>

## SModularRigEventQueueView::HandlePreviewHostUpdated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 92 · prototype

```
UE_API void SModularRigEventQueueView::HandlePreviewHostUpdated(IRigVMEditor * InEditor)
```

[Разбор связанной реализации](symbols-0050.md#sym-49441)

<a id="sym-49465"></a>

## SModularRigEventQueueView::HandleModularRigExecuted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 93 · prototype

```
UE_API void SModularRigEventQueueView::HandleModularRigExecuted(class URigVMHost * InModularRig,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0050.md#sym-49439)

<a id="sym-49466"></a>

## SModularRigEventQueueView::HandleModularRigModelModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 94 · prototype

```
UE_API void SModularRigEventQueueView::HandleModularRigModelModified(EModularRigNotification InNotification,const FRigModuleReference * InModuleReference)
```

[Разбор связанной реализации](symbols-0050.md#sym-49440)

<a id="sym-49467"></a>

## SModularRigEventQueueView::PopulateEventQueueView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SModularRigEventQueueView.h, строка 100 · prototype

```
UE_API bool SModularRigEventQueueView::PopulateEventQueueView(const UModularRig * InModularRig)
```

[Разбор связанной реализации](symbols-0050.md#sym-49435)

Комментарий исходника

```
Populate the event queue with descriptive names for each event
Returns true if the treeview has to refresh.
```

<a id="sym-49468"></a>

## SRigConnectorTargetComboButton::~SRigConnectorTargetComboButton

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 27 · function

```
SRigConnectorTargetComboButton::~SRigConnectorTargetComboButton()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-49469"></a>

## SRigConnectorTargetComboButton::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 31 · function

```
void SRigConnectorTargetComboButton::Construct(const FArguments & InArgs)
```

AST · строки 31–95

```
33 Объявляет — using namespace UE::ControlRigEditor;
35 Записывает в ConnectorKey значение InArgs._ConnectorKey
36 Записывает в TargetKey значение InArgs._TargetKey
37 Записывает в ArrayIndex значение InArgs._ArrayIndex
38 Записывает в RigTreeDelegates значение InArgs._RigTreeDelegates
39 Записывает в OnSetTarget значение InArgs._OnSetTarget
41 Вызывает RigTreeDelegates.OnGetSelection.BindLambda([WeakThis = AsWeak(), this]() -> TArray<FRigHierarchyKey> { if (WeakThis.IsValid()) { return { TargetKey.Get() }; } return { }; })
50 Вызывает RigTreeDelegates.OnSelectionChanged.BindSP(this, &SRigConnectorTargetComboButton::OnConnectorTargetPicked)
52 Записывает в RigTreeDelegates.OnGetTagDisplayMode значение FOnRigTreeGetTagDisplayMode::CreateLambda([]() { return ERigHierarchyConnectorTagDisplayMode::Single; } )
58 Объявляет — constexpr const TCHAR* ConnecterTargetRigHierarchyView = TEXT("ConnecterTargetRigHierarchyView");
60 Записывает в SearchableTreeView значение SNew(SRigHierarchySearchableTreeView, ConnecterTargetRigHierarchyView) .RigTreeDelegates(RigTreeDelegates)
63 Объявляет — SComboButton::FArguments ComboButtonArgs;
64 Вызывает ComboButtonArgs.ContentPadding(InArgs._ContentPadding)
65 Вызывает ComboButtonArgs.MenuPlacement(InArgs._MenuPlacement)
66 Вызывает ComboButtonArgs.OnComboBoxOpened(this, &SRigConnectorTargetComboButton::OnComboBoxOpened)
67 Операция — ComboButtonArgs.ButtonContent() [ // Wrap in configurable box to restrain height/width of menu SNew(SBox) .MinDesiredWidth(InArgs._ButtonMinDesiredWith) .Padding(FMargin(0, 2, 0, 2)) [ SAssignNew(VerticalButtonBox, SVerticalBox) ] ]
77 Операция — ComboButtonArgs.MenuContent() [ SNew(SBorder) .Visibility(EVisibility::Visible) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0) .MaxWidth(900) [ SearchableTreeView.ToSharedRef() ] ] ]
93 Вызывает SComboButton::Construct(ComboButtonArgs)
94 Вызывает PopulateButtonBox()
```

<a id="sym-49470"></a>

## SRigConnectorTargetComboButton::Construct::__anon0d95c34c0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 42 · function

```
TArray<FRigHierarchyKey> SRigConnectorTargetComboButton::Construct::__anon0d95c34c0102()
```

Лямбда AST · строки 42–49

```
41 Захват лямбды — [WeakThis = AsWeak(), this]
43 Если (WeakThis.IsValid())
45   Возвращает { TargetKey.Get() }
48 Возвращает { }
```

<a id="sym-49471"></a>

## SRigConnectorTargetComboButton::Construct::__anon0d95c34c0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 53 · function

```
SRigConnectorTargetComboButton::Construct::__anon0d95c34c0202()
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — []
54 Возвращает ERigHierarchyConnectorTagDisplayMode::Single
```

<a id="sym-49472"></a>

## SRigConnectorTargetComboButton::OnComboBoxOpened

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 97 · function

```
void SRigConnectorTargetComboButton::OnComboBoxOpened()
```

AST · строки 97–110

```
99 Вызывает SearchableTreeView->GetTreeView()->RefreshTreeView()
102 Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda([this](double,float) { FSlateApplication::Get().ForEachUser([this](FSlateUser& User) { User.SetFocus(SearchableTreeView->GetSearchBox()); }); return EActiveTimerReturnType::Stop; }))
```

<a id="sym-49473"></a>

## SRigConnectorTargetComboButton::OnComboBoxOpened::__anon0d95c34c0302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 103 · function

```
SRigConnectorTargetComboButton::OnComboBoxOpened::__anon0d95c34c0302(double,float)
```

Лямбда AST · строки 103–109

```
102 Захват лямбды — [this]
104 Вызывает FSlateApplication::Get().ForEachUser([this](FSlateUser& User) { User.SetFocus(SearchableTreeView->GetSearchBox()); })
108 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-49474"></a>

## SRigConnectorTargetComboButton::OnComboBoxOpened::__anon0d95c34c0302::__anon0d95c34c0402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 105 · function

```
SRigConnectorTargetComboButton::OnComboBoxOpened::__anon0d95c34c0302::__anon0d95c34c0402(FSlateUser& User)
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [this]
106 Вызывает User.SetFocus(SearchableTreeView->GetSearchBox())
```

<a id="sym-49475"></a>

## SRigConnectorTargetComboButton::PopulateButtonBox

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 112 · function

```
void SRigConnectorTargetComboButton::PopulateButtonBox()
```

AST · строки 112–191

```
114 Объявляет — const URigHierarchy* Hierarchy = RigTreeDelegates.GetHierarchy();
115 Если (!Hierarchy)
117   Завершает вызов без значения
120 Объявляет — static const FSlateBrush* RoundedBoxBrush = FControlRigEditorStyle::Get().GetBrush(TEXT("ControlRig.SpacePicker.RoundedRect"));
122 Объявляет — const TWeakObjectPtr<const URigHierarchy> WeakHierarchy = Hierarchy;
123 Объявляет — auto GetIconAndColor = [WeakHierarchy, this]() -> TPair<const FSlateBrush*, FSlateColor> { if (WeakHierarchy.IsValid()) { FRigElementKey CurrentTargetKey(NAME_None, ERigElementType::Bone); if (TargetKey.IsSet() || TargetKey.IsBound()) { CurrentTargetKey = TargetKey.Get(); } return SRigHierarchyItem::GetBrushForElementType(WeakHierarchy.Get(), CurrentTargetKey); } return TPair<const FSlateBrush*, FSlateColor>(nullptr, FSlateColor::UseForeground()); };
138 Объявляет — TSharedPtr<SHorizontalBox> RowBox, ButtonBox;
139 Операция — VerticalButtonBox->AddSlot() .AutoHeight() .VAlign(VAlign_Top) .HAlign(HAlign_Fill) .Padding(0.0, 0.0, 4.0, 0.0) [ SNew(SBorder) .Padding(FMargin(2.0, 2.0, 5.0, 2.0)) .BorderImage(RoundedBoxBrush) .BorderBackgroundColor(FSlateColor(FLinearColor::Transparent)) .Content() [ SAssignNew(ButtonBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(0.f, 0.f, 3.f, 0.f)) [ SNew(SImage) .Image_Lambda([GetIconAndColor]() { return GetIconAndColor().Key; }) .ColorAndOpacity_Lambda([GetIconAndColor]() { return GetIconAndColor().Value; }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(0) [ SNew( STextBlock ) .OverflowPolicy(ETextOverflowPolicy::Clip) .Text_Lambda([WeakHierarchy, this]() { if (WeakHierarchy.IsValid()) { const EElementNameDisplayMode NameDisplayMode = RigTreeDelegates.GetDisplaySettings().NameDisplayMode; return WeakHierarchy->GetDisplayNameForUI(TargetKey.Get(), NameDisplayMode); } return FText::GetEmpty(); }) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] ] ]
```

<a id="sym-49476"></a>

## SRigConnectorTargetComboButton::PopulateButtonBox::__anon0d95c34c0502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 124 · function

```
TPair<const FSlateBrush *,FSlateColor> SRigConnectorTargetComboButton::PopulateButtonBox::__anon0d95c34c0502()
```

Лямбда AST · строки 124–136

```
123 Захват лямбды — [WeakHierarchy, this]
125 Если (WeakHierarchy.IsValid())
127   Объявляет — FRigElementKey CurrentTargetKey(NAME_None, ERigElementType::Bone);
128   Если (TargetKey.IsSet() || TargetKey.IsBound())
130     Записывает в CurrentTargetKey значение TargetKey.Get()
132   Возвращает SRigHierarchyItem::GetBrushForElementType(WeakHierarchy.Get(), CurrentTargetKey)
135 Возвращает TPair<const FSlateBrush*, FSlateColor>(nullptr, FSlateColor::UseForeground())
```

<a id="sym-49477"></a>

## SRigConnectorTargetComboButton::PopulateButtonBox::__anon0d95c34c0602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 160 · function

```
SRigConnectorTargetComboButton::PopulateButtonBox::__anon0d95c34c0602()
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — [GetIconAndColor]
161 Возвращает GetIconAndColor().Key
```

<a id="sym-49478"></a>

## SRigConnectorTargetComboButton::PopulateButtonBox::__anon0d95c34c0702

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 164 · function

```
SRigConnectorTargetComboButton::PopulateButtonBox::__anon0d95c34c0702()
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — [GetIconAndColor]
165 Возвращает GetIconAndColor().Value
```

<a id="sym-49479"></a>

## SRigConnectorTargetComboButton::PopulateButtonBox::__anon0d95c34c0802

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 178 · function

```
SRigConnectorTargetComboButton::PopulateButtonBox::__anon0d95c34c0802()
```

Лямбда AST · строки 178–186

```
177 Захват лямбды — [WeakHierarchy, this]
179 Если (WeakHierarchy.IsValid())
181   Объявляет — const EElementNameDisplayMode NameDisplayMode = RigTreeDelegates.GetDisplaySettings().NameDisplayMode;
182   Возвращает WeakHierarchy->GetDisplayNameForUI(TargetKey.Get(), NameDisplayMode)
185 Возвращает FText::GetEmpty()
```

<a id="sym-49480"></a>

## SRigConnectorTargetComboButton::OnConnectorTargetPicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 193 · function

```
void SRigConnectorTargetComboButton::OnConnectorTargetPicked(TSharedPtr<FRigHierarchyTreeElement> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 193–206

```
195 Если (SelectInfo == ESelectInfo::OnNavigation)
197   Завершает вызов без значения
199 Если (OnSetTarget.IsBound() && Selection.IsValid())
201   Если (Selection->Key != TargetKey.Get())
203     Операция — (void)OnSetTarget.Execute(Selection->Key.GetElement())
```

<a id="sym-49481"></a>

## SRigConnectorTargetWidget::~SRigConnectorTargetWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 208 · function

```
SRigConnectorTargetWidget::~SRigConnectorTargetWidget()
```

AST · строки 208–210

```
209 Пустое тело функции.
```

<a id="sym-49482"></a>

## SRigConnectorTargetWidget::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 212 · function

```
void SRigConnectorTargetWidget::Construct(const FArguments & InArgs)
```

AST · строки 212–350

```
214 Вызывает check(InArgs._Outer)
216 Вызывает SetPadding(InArgs._Padding)
217 Записывает в bIsArray значение InArgs._IsArray
218 Записывает в Connector значение InArgs._ConnectorKey
219 Записывает в RigTreeDelegates значение InArgs._RigTreeDelegates
221 Если (!RigTreeDelegates.OnRigTreeIsItemVisible.IsBound())
223   Объявляет — TArray<FRigElementKey> PotentialTargets;
224   Если (URigHierarchy* Hierarchy = RigTreeDelegates.GetHierarchy())
226     Если (const UControlRig* ControlRig = Hierarchy->GetTypedOuter<UControlRig>())
228       Если (const FRigConnectorElement* ConnectorElement = Hierarchy->Find<FRigConnectorElement>(Connector))
230         Объявляет — const UModularRig* ModularRig = Cast<UModularRig>(ControlRig);
234         Объявляет — const FRigModuleInstance* Module = ModularRig ? ModularRig->FindModule(ConnectorElement) : nullptr;
236         Если (ModularRig == nullptr || Module != nullptr)
238           Объявляет — const UModularRigRuleManager* RuleManager = Hierarchy->GetRuleManager();
239           Объявляет — TArray<FRigElementResolveResult> Matches = RuleManager->FindMatches(ConnectorElement, Module, ControlRig->GetElementKeyRedirector()).GetMatches();
240           Вызывает PotentialTargets.Reserve(Matches.Num())
241           Перебор — for(const FRigElementResolveResult& SingleMatch : Matches)
243             Вызывает PotentialTargets.Add(SingleMatch.GetKey())
250   Вызывает RigTreeDelegates.OnRigTreeIsItemVisible.BindLambda([PotentialTargets](const FRigHierarchyKey& InItem) { return InItem.IsValid() && InItem.IsElement() && (PotentialTargets.IsEmpty() || PotentialTargets.Contains(InItem.GetElement())); })
256 Записывает в OnSetTargetArray значение InArgs._OnSetTargetArray
258 Если (bIsArray)
260   Записывает в TargetsDetailWrapper значение TStrongObjectPtr<URigConnectorTargetsDetailWrapper>(NewObject<URigConnectorTargetsDetailWrapper>(InArgs._Outer, NAME_None, RF_Public | RF_Transient | RF_TextExportTransient | RF_DuplicateTransient))
261   Записывает в TargetsDetailWrapper->Connector значение Connector
262   Записывает в TargetsDetailWrapper->RigTreeDelegates значение &RigTreeDelegates
264 Вызывает HandleTargetsChangedInClient(InArgs._Targets)
266 Если (bIsArray)
268   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
270   Объявляет — FDetailsViewArgs DetailsViewArgs;
271   Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
272   Записывает в DetailsViewArgs.bAllowSearch значение false
273   Записывает в DetailsViewArgs.bShowOptions значение false
274   Записывает в DetailsViewArgs.bShowSectionSelector значение false
275   Записывает в DetailsViewArgs.bShowObjectLabel значение false
276   Записывает в DetailsViewArgs.bHideSelectionTip значение true
277   Записывает в DetailsViewArgs.bShowScrollBar значение false
278   Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
279   Записывает в DetailsViewArgs.bLockable значение false
280   Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
281   Записывает в DetailsViewArgs.ColumnWidth значение .93f
283   Объявляет — const TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
289   Объявляет — constexpr float MinHeight = 28.f;
291   Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0) .FillWidth(1.f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(0) .FillHeight(1.f) .MinHeight(MinHeight) [ DetailsView ] ] ]
311   Вызывает DetailsView->OnFinishedChangingProperties().AddSP(this, &SRigConnectorTargetWidget::OnFinishedChangingProperties)
313   Вызывает DetailsView->RegisterInstancedCustomPropertyTypeLayout( FRigElementKey::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateSP(this, &SRigConnectorTargetWidget::GetRigElementKeyCustomization) )
318   Объявляет — TArray<UObject*> Objects = {TargetsDetailWrapper.Get()};
319   Вызывает DetailsView->SetObjects(Objects, true)
321 Иначе
323   Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0) .AutoWidth() [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(0) .FillHeight(1) [ SNew(SRigConnectorTargetComboButton) .ConnectorKey(Connector) .TargetKey(this, &SRigConnectorTargetWidget::GetSingleTargetKey) .ContentPadding(FMargin(0, 3, 3, 0)) .OnSetTarget_Lambda([this](FRigElementKey InTarget) -> bool { SingleTarget = InTarget; OnPropertyChanged(); return true; }) .RigTreeDelegates(RigTreeDelegates) ] ] ]
```

<a id="sym-49483"></a>

## SRigConnectorTargetWidget::Construct::__anon0d95c34c0902

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 251 · function

```
SRigConnectorTargetWidget::Construct::__anon0d95c34c0902(const FRigHierarchyKey& InItem)
```

Лямбда AST · строки 251–253

```
250 Захват лямбды — [PotentialTargets]
252 Возвращает InItem.IsValid() && InItem.IsElement() && (PotentialTargets.IsEmpty() || PotentialTargets.Contains(InItem.GetElement()))
```

<a id="sym-49484"></a>

## SRigConnectorTargetWidget::Construct::__anon0d95c34c0a02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 340 · function

```
bool SRigConnectorTargetWidget::Construct::__anon0d95c34c0a02(FRigElementKey InTarget)
```

Лямбда AST · строки 340–344

```
339 Захват лямбды — [this]
341 Записывает в SingleTarget значение InTarget
342 Вызывает OnPropertyChanged()
343 Возвращает true
```

<a id="sym-49485"></a>

## SRigConnectorTargetWidget::HandleTargetsChangedInClient

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 352 · function

```
void SRigConnectorTargetWidget::HandleTargetsChangedInClient(TArray<FRigElementKey> InTargets)
```

AST · строки 352–366

```
354 Записывает в SingleTarget значение FRigElementKey(NAME_None, ERigElementType::Bone)
355 Если (bIsArray)
357   Записывает в TargetsDetailWrapper->TargetArray значение InTargets
359 Иначе
361   Если (InTargets.Num() == 1)
363     Записывает в SingleTarget значение InTargets[0]
```

<a id="sym-49486"></a>

## SRigConnectorTargetWidget::OnFinishedChangingProperties

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 368 · function

```
void SRigConnectorTargetWidget::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление OnPropertyChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает OnPropertyChanged()
```

<a id="sym-49487"></a>

## SRigConnectorTargetWidget::OnPropertyChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 373 · function

```
void SRigConnectorTargetWidget::OnPropertyChanged()
```

AST · строки 373–387

```
375 Если (!OnSetTargetArray.IsBound())
377   Завершает вызов без значения
379 Если (bIsArray)
381   Операция — (void)OnSetTargetArray.Execute(TargetsDetailWrapper->TargetArray)
383 Иначе
385   Операция — (void)OnSetTargetArray.Execute({SingleTarget})
```

<a id="sym-49488"></a>

## SRigConnectorTargetWidget::GetRigElementKeyCustomization

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 389 · function

```
TSharedRef<IPropertyTypeCustomization> SRigConnectorTargetWidget::GetRigElementKeyCustomization() const
```

Возвращает результат MakeShareable с аргументами new FRigConnectorTargetWidgetCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–392

```
391 Возвращает MakeShareable(new FRigConnectorTargetWidgetCustomization)
```

<a id="sym-49489"></a>

## SRigConnectorTargetWidget::GetSingleTargetKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 394 · function

```
FRigElementKey SRigConnectorTargetWidget::GetSingleTargetKey() const
```

AST · строки 394–397

```
396 Возвращает SingleTarget
```

<a id="sym-49490"></a>

## FRigConnectorTargetWidgetCustomization::CustomizeHeader

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 399 · function

```
void FRigConnectorTargetWidgetCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 399–453

```
402 Записывает в StructPropertyHandle значение InStructPropertyHandle.ToSharedPtr()
404 Объявляет — TArray<UObject*> Objects;
405 Вызывает InStructPropertyHandle->GetOuterObjects(Objects)
406 Перебор — for (UObject* Object : Objects)
408   Если (Object->IsA<URigConnectorTargetsDetailWrapper>())
410     Записывает в TargetsDetailWrapper значение Cast<URigConnectorTargetsDetailWrapper>(Object)
411     Выходит из ближайшего цикла или switch — break;
415 Операция — HeaderRow.NameContent() .MaxDesiredWidth(30) [ SNullWidget::NullWidget ]
421 Если (TargetsDetailWrapper.IsValid())
423   Объявляет — const TWeakPtr<IPropertyHandle> WeakStructPropertyHandle = InStructPropertyHandle;
425   Объявляет — const int32 ArrayIndex = InStructPropertyHandle->GetArrayIndex();
426   Объявляет — TSharedPtr<SRigConnectorTargetComboButton> ComboButton;
427   Если (TargetsDetailWrapper->TargetArray.IsValidIndex(ArrayIndex))
429     Операция — HeaderRow.ValueContent() .HAlign(HAlign_Fill) [ SAssignNew(ComboButton, SRigConnectorTargetComboButton) .Clipping(EWidgetClipping::ClipToBounds) .ConnectorKey(TargetsDetailWrapper->Connector) .TargetKey(this, &FRigConnectorTargetWidgetCustomization::GetElementKey) .ContentPadding(FMargin(0, 3, 3, 0)) .OnSetTarget_Lambda([WeakStructPropertyHandle, this, ArrayIndex](FRigElementKey InTarget) -> bool { if (WeakStructPropertyHandle.IsValid() && WeakStructPropertyHandle.Pin()->IsValidHandle()) { TargetsDetailWrapper->TargetArray[ArrayIndex] = InTarget; WeakStructPropertyHandle.Pin()->NotifyFinishedChangingProperties(); return true; } return false; }) .RigTreeDelegates(*TargetsDetailWrapper->GetRigTreeDelegates()) ]
```

<a id="sym-49491"></a>

## FRigConnectorTargetWidgetCustomization::CustomizeHeader::__anon0d95c34c0b02

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 438 · function

```
bool FRigConnectorTargetWidgetCustomization::CustomizeHeader::__anon0d95c34c0b02(FRigElementKey InTarget)
```

Лямбда AST · строки 438–448

```
437 Захват лямбды — [WeakStructPropertyHandle, this, ArrayIndex]
439 Если (WeakStructPropertyHandle.IsValid() && WeakStructPropertyHandle.Pin()->IsValidHandle())
442   Записывает в TargetsDetailWrapper->TargetArray[ArrayIndex] значение InTarget
443   Вызывает WeakStructPropertyHandle.Pin()->NotifyFinishedChangingProperties()
444   Возвращает true
447 Возвращает false
```

<a id="sym-49492"></a>

## FRigConnectorTargetWidgetCustomization::CustomizeChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 455 · function

```
void FRigConnectorTargetWidgetCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 455–459

```
457 Пустое тело функции.
```

<a id="sym-49493"></a>

## FRigConnectorTargetWidgetCustomization::GetElementKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.cpp, строка 461 · function

```
FRigElementKey FRigConnectorTargetWidgetCustomization::GetElementKey() const
```

AST · строки 461–469

```
463 Объявляет — void* Data = nullptr;
464 Если (FPropertyAccess::Success == StructPropertyHandle->GetValueData(Data))
466   Возвращает *reinterpret_cast<FRigElementKey*>(Data)
468 Возвращает FRigElementKey()
```

<a id="sym-49494"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 19 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FRigConnectorTargetWidget_SetTarget,FRigElementKey)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigConnectorTargetWidget_SetTarget,FRigElementKey). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-49495"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 20 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FRigConnectorTargetWidget_SetTargetArray,TArray<FRigElementKey>)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRigConnectorTargetWidget_SetTargetArray,TArray<FRigElementKey>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-49496"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 21 · prototype

```
DECLARE_DELEGATE_OneParam(FRigConnectorTargetWidget_HandleTargetsChangedInClient,TArray<FRigElementKey>)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FRigConnectorTargetWidget_HandleTargetsChangedInClient,TArray<FRigElementKey>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-49497"></a>

## URigConnectorTargetsDetailWrapper::URigConnectorTargetsDetailWrapper

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 30 · function

```
URigConnectorTargetsDetailWrapper::URigConnectorTargetsDetailWrapper()
```

AST · строки 30–33

```
31 Инициализирует — : Connector(NAME_None, ERigElementType::Connector)
32 Пустое тело функции.
```

<a id="sym-49498"></a>

## URigConnectorTargetsDetailWrapper::GetRigTreeDelegates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 41 · function

```
FRigHierarchyTreeDelegates * URigConnectorTargetsDetailWrapper::GetRigTreeDelegates() const
```

AST · строки 41–44

```
43 Возвращает RigTreeDelegates
```

<a id="sym-49499"></a>

## SRigConnectorTargetComboButton::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 58 · function

```
SRigConnectorTargetComboButton::SLATE_BEGIN_ARGS(SRigConnectorTargetComboButton)
```

AST · строки 58–65

```
59 Инициализирует — : _Padding(0) , _ContentPadding(3) , _MenuPlacement(EMenuPlacement::MenuPlacement_BelowAnchor) , _ConnectorKey(NAME_None, ERigElementType::Connector) , _ArrayIndex(INDEX_NONE) , _ButtonMinDesiredWith(150.f)
65 Пустое тело функции.
```

<a id="sym-49500"></a>

## SRigConnectorTargetComboButton::SLATE_ATTRIBUTE

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 66 · prototype

```
SRigConnectorTargetComboButton::SLATE_ATTRIBUTE(FMargin,Padding)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-49501"></a>

## SRigConnectorTargetComboButton::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 79 · prototype

```
void SRigConnectorTargetComboButton::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0050.md#sym-49469)

<a id="sym-49502"></a>

## SRigConnectorTargetComboButton::OnComboBoxOpened

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 83 · prototype

```
void SRigConnectorTargetComboButton::OnComboBoxOpened()
```

[Разбор связанной реализации](symbols-0050.md#sym-49472)

<a id="sym-49503"></a>

## SRigConnectorTargetComboButton::PopulateButtonBox

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 84 · prototype

```
void SRigConnectorTargetComboButton::PopulateButtonBox()
```

[Разбор связанной реализации](symbols-0050.md#sym-49475)

<a id="sym-49504"></a>

## SRigConnectorTargetComboButton::OnConnectorTargetPicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 85 · prototype

```
void SRigConnectorTargetComboButton::OnConnectorTargetPicked(TSharedPtr<FRigHierarchyTreeElement> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0050.md#sym-49480)

<a id="sym-49505"></a>

## SRigConnectorTargetWidget::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 100 · function

```
SRigConnectorTargetWidget::SLATE_BEGIN_ARGS(SRigConnectorTargetWidget)
```

AST · строки 100–108

```
101 Инициализирует — : _Outer(nullptr) , _ConnectorKey(NAME_None, ERigElementType::Connector) , _IsArray(false) , _ExpandArrayByDefault(false) , _RespectConnectorRules(true) , _HandleTargetsChangedInClient(nullptr) , _Padding(FMargin(0))
108 Пустое тело функции.
```

<a id="sym-49506"></a>

## SRigConnectorTargetWidget::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 109 · prototype

```
SRigConnectorTargetWidget::SLATE_ARGUMENT(UObject *,Outer)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-49507"></a>

## SRigConnectorTargetWidget::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 123 · prototype

```
void SRigConnectorTargetWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0050.md#sym-49482)

<a id="sym-49508"></a>

## SRigConnectorTargetWidget::HandleTargetsChangedInClient

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 127 · prototype

```
void SRigConnectorTargetWidget::HandleTargetsChangedInClient(TArray<FRigElementKey> InTargets)
```

[Разбор связанной реализации](symbols-0050.md#sym-49485)

<a id="sym-49509"></a>

## SRigConnectorTargetWidget::OnFinishedChangingProperties

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 128 · prototype

```
void SRigConnectorTargetWidget::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0050.md#sym-49486)

<a id="sym-49510"></a>

## SRigConnectorTargetWidget::OnPropertyChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 129 · prototype

```
void SRigConnectorTargetWidget::OnPropertyChanged()
```

[Разбор связанной реализации](symbols-0050.md#sym-49487)

<a id="sym-49511"></a>

## SRigConnectorTargetWidget::GetRigElementKeyCustomization

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 130 · prototype

```
TSharedRef<IPropertyTypeCustomization> SRigConnectorTargetWidget::GetRigElementKeyCustomization() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49488)

<a id="sym-49512"></a>

## SRigConnectorTargetWidget::GetSingleTargetKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 132 · prototype

```
FRigElementKey SRigConnectorTargetWidget::GetSingleTargetKey() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49489)

<a id="sym-49513"></a>

## FRigConnectorTargetWidgetCustomization::CustomizeHeader

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 147 · prototype

```
void FRigConnectorTargetWidgetCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0050.md#sym-49490)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-49514"></a>

## FRigConnectorTargetWidgetCustomization::CustomizeChildren

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 148 · prototype

```
void FRigConnectorTargetWidgetCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InStructPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0050.md#sym-49492)

<a id="sym-49515"></a>

## FRigConnectorTargetWidgetCustomization::GetElementKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigConnectorTargetWidget.h, строка 152 · prototype

```
FRigElementKey FRigConnectorTargetWidgetCustomization::GetElementKey() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49493)

<a id="sym-49516"></a>

## SRigCurveListRow::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 35 · function

```
void SRigCurveListRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 35–46

```
37 Записывает в Item значение InArgs._Item
38 Записывает в OnTextCommitted значение InArgs._OnTextCommitted
39 Записывает в OnSetRigCurveValue значение InArgs._OnSetRigCurveValue
40 Записывает в OnGetRigCurveValue значение InArgs._OnGetRigCurveValue
41 Записывает в OnGetFilterText значение InArgs._OnGetFilterText
43 Вызывает check( Item.IsValid() )
45 Вызывает SMultiColumnTableRow< FDisplayedRigCurveInfoPtr >::Construct( FSuperRowType::FArguments(), InOwnerTableView )
```

<a id="sym-49517"></a>

## SRigCurveListRow::GenerateWidgetForColumn

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 48 · function

```
TSharedRef<SWidget> SRigCurveListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 48–88

```
50 Если ( ColumnName == ColumnId_RigCurveNameLabel )
52   Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4) .VAlign(VAlign_Center) [ SAssignNew(Item->EditableText, SInlineEditableTextBlock) .OnTextCommitted(OnTextCommitted) .ColorAndOpacity(Item->TextColor) .IsSelected(this, &SRigCurveListRow::IsSelected) .Text(this, &SRigCurveListRow::GetItemName) .HighlightText(this, &SRigCurveListRow::GetFilterText) ]
68 Иначе
68   Если ( ColumnName == ColumnID_RigCurveValueLabel )
71     Возвращает SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() .Padding( 0.0f, 1.0f ) .VAlign( VAlign_Center ) [ SNew( SSpinBox<float> ) .Value( this, &SRigCurveListRow::GetValue ) .OnValueChanged( this, &SRigCurveListRow::OnRigCurveValueChanged ) .OnValueCommitted( this, &SRigCurveListRow::OnRigCurveValueValueCommitted ) .IsEnabled(false) ]
87 Возвращает SNullWidget::NullWidget
```

<a id="sym-49518"></a>

## SRigCurveListRow::OnRigCurveValueChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 90 · function

```
void SRigCurveListRow::OnRigCurveValueChanged(float NewValue)
```

AST · строки 90–95

```
92 Записывает в Item->Value значение NewValue
94 Вызывает OnSetRigCurveValue.ExecuteIfBound(Item->CurveName, NewValue)
```

<a id="sym-49519"></a>

## SRigCurveListRow::OnRigCurveValueValueCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 97 · function

```
void SRigCurveListRow::OnRigCurveValueValueCommitted(float NewValue,ETextCommit::Type CommitType)
```

AST · строки 97–103

```
99 Если (CommitType == ETextCommit::OnEnter || CommitType == ETextCommit::OnUserMovedFocus)
101   Вызывает OnRigCurveValueChanged(NewValue)
```

<a id="sym-49520"></a>

## SRigCurveListRow::GetItemName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 106 · function

```
FText SRigCurveListRow::GetItemName() const
```

Возвращает результат FText::FromName с аргументами Item->CurveName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает FText::FromName(Item->CurveName)
```

<a id="sym-49521"></a>

## SRigCurveListRow::GetFilterText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 111 · function

```
FText SRigCurveListRow::GetFilterText() const
```

AST · строки 111–121

```
113 Если (OnGetFilterText.IsBound())
115   Возвращает OnGetFilterText.Execute()
117 Иначе
119   Возвращает FText::GetEmpty()
```

<a id="sym-49522"></a>

## SRigCurveListRow::GetValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 124 · function

```
float SRigCurveListRow::GetValue() const
```

AST · строки 124–132

```
126 Если (OnGetRigCurveValue.IsBound())
128   Возвращает OnGetRigCurveValue.Execute(Item->CurveName)
131 Возвращает 0.f
```

<a id="sym-49523"></a>

## SRigCurveContainer::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 137 · function

```
void SRigCurveContainer::Construct(const FArguments & InArgs,TSharedRef<IControlRigBaseEditor> InControlRigEditor)
```

AST · строки 137–224

```
139 Записывает в ControlRigEditor значение InControlRigEditor
140 Записывает в ControlRigBlueprint значение InControlRigEditor.Get().GetControlRigAssetInterface()
141 Записывает в bIsChangingRigHierarchy значение false
143 Объявляет — const TSharedRef<IRigVMEditor> RigVMEditor = InControlRigEditor->SharedRigVMEditorRef();
144 Объявляет — const TScriptInterface<IRigVMEditorAssetInterface> AssetInterface = RigVMEditor->GetRigVMAssetInterface();
145 Если (AssetInterface)
147   Записывает в EdGraphNodeFunctionRegistry значение FRigVMEdGraphNodeRegistry::GetOrCreateRegistry(AssetInterface, URigVMUnitNode::StaticClass())
150 Вызывает ControlRigBlueprint->GetHierarchy()->OnModified().AddRaw(this, &SRigCurveContainer::OnHierarchyModified_AnyThread)
151 Вызывает ControlRigBlueprint->GetRigVMAssetInterface()->OnSetObjectBeingDebugged().AddRaw(this, &SRigCurveContainer::HandleSetObjectBeingDebugged)
152 Вызывает ControlRigBlueprint->GetRigVMAssetInterface()->OnRefreshEditor().AddRaw(this, &SRigCurveContainer::HandleRefreshEditorFromBlueprint)
154 Объявляет — UEditorEngine* Editor = Cast<UEditorEngine>(GEngine);
155 Если (Editor != nullptr)
157   Вызывает Editor->RegisterForUndo(this)
162 Вызывает FCurveContainerCommands::Register()
163 Вызывает BindCommands()
165 Операция — ChildSlot [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() .Padding(0,2) [ SNew(SHorizontalBox) // Filter entry +SHorizontalBox::Slot() .FillWidth( 1 ) [ SAssignNew( NameFilterBox, SSearchBox ) .SelectAllTextWhenFocused( true ) .OnTextChanged( this, &SRigCurveContainer::OnFilterTextChanged ) .OnTextCommitted( this, &SRigCurveContainer::OnFilterTextCommitted ) ] ] + SVerticalBox::Slot() .FillHeight( 1.0f ) // This is required to make the scrollbar work, as content overflows Slate containers by default [ SAssignNew( RigCurveListView, SRigCurveListType ) .ListItemsSource( &RigCurveList ) .OnGenerateRow( this, &SRigCurveContainer::GenerateRigCurveRow ) .OnContextMenuOpening( this, &SRigCurveContainer::OnGetContextMenuContent ) .SelectionMode(ESelectionMode::Multi) .OnSelectionChanged( this, &SRigCurveContainer::OnSelectionChanged ) .HeaderRow ( SNew( SHeaderRow ) + SHeaderRow::Column( ColumnId_RigCurveNameLabel ) .FillWidth(1.f) .DefaultLabel( LOCTEXT( "RigCurveNameLabel", "Curve" ) ) + SHeaderRow::Column( ColumnID_RigCurveValueLabel ) .FillWidth(1.f) .DefaultLabel( LOCTEXT( "RigCurveValueLabel", "Value" ) ) ) ] ]
208 Вызывает CreateRigCurveList()
210 Если (ControlRigEditor.IsValid())
212   Вызывает ControlRigEditor.Pin()->OnEditorClosed().AddSP(this, &SRigCurveContainer::OnEditorClose)
217 Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda([this](double, float) { if(ControlRigBlueprint.IsValid()) { (void)HandleSetObjectBeingDebugged(ControlRigBlueprint->GetDebuggedControlRig()); } return EActiveTimerReturnType::Stop; }))
```

<a id="sym-49524"></a>

## SRigCurveContainer::Construct::__anon454609fe0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 217 · function

```
SRigCurveContainer::Construct::__anon454609fe0102(double, float)
```

Лямбда AST · строки 217–223

```
217 Захват лямбды — [this]
218 Если (ControlRigBlueprint.IsValid())
220   Операция — (void)HandleSetObjectBeingDebugged(ControlRigBlueprint->GetDebuggedControlRig())
222 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-49525"></a>

## SRigCurveContainer::~SRigCurveContainer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 226 · function

```
SRigCurveContainer::~SRigCurveContainer()
```

AST · строки 226–230

```
228 Объявляет — IControlRigBaseEditor* Editor = ControlRigEditor.IsValid() ? ControlRigEditor.Pin().Get() : nullptr;
229 Вызывает OnEditorClose(Editor, ControlRigBlueprint.ToScriptInterface())
```

<a id="sym-49526"></a>

## SRigCurveContainer::OnKeyDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 232 · function

```
FReply SRigCurveContainer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 232–239

```
234 Если (UICommandList.IsValid() && UICommandList->ProcessCommandBindings(InKeyEvent))
236   Возвращает FReply::Handled()
238 Возвращает FReply::Unhandled()
```

<a id="sym-49527"></a>

## SRigCurveContainer::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 241 · function

```
void SRigCurveContainer::BindCommands()
```

AST · строки 241–269

```
244 Вызывает check(!UICommandList.IsValid())
246 Записывает в UICommandList значение MakeShareable(new FUICommandList)
248 Объявляет — FUICommandList& CommandList = *UICommandList;
251 Объявляет — const FCurveContainerCommands& MenuActions = FCurveContainerCommands::Get();
255 Вызывает CommandList.MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SRigCurveContainer::OnRenameClicked), FCanExecuteAction::CreateSP(this, &SRigCurveContainer::CanRename))
260 Вызывает CommandList.MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SRigCurveContainer::OnDeleteNameClicked), FCanExecuteAction::CreateSP(this, &SRigCurveContainer::CanDelete))
265 Вызывает CommandList.MapAction( MenuActions.AddCurve, FExecuteAction::CreateSP(this, &SRigCurveContainer::OnAddClicked), FCanExecuteAction())
```

<a id="sym-49528"></a>

## SRigCurveContainer::OnPreviewMeshChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 271 · function

```
void SRigCurveContainer::OnPreviewMeshChanged(class USkeletalMesh * OldPreviewMesh,class USkeletalMesh * NewPreviewMesh)
```

Передаёт управление RefreshCurveList_AnyThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 271–274

```
273 Вызывает RefreshCurveList_AnyThread()
```

<a id="sym-49529"></a>

## SRigCurveContainer::OnFilterTextChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 276 · function

```
void SRigCurveContainer::OnFilterTextChanged(const FText & SearchText)
```

AST · строки 276–281

```
278 Записывает в FilterText значение SearchText
280 Вызывает RefreshCurveList_AnyThread()
```

<a id="sym-49530"></a>

## SRigCurveContainer::OnFilterTextCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 283 · function

```
void SRigCurveContainer::OnFilterTextCommitted(const FText & SearchText,ETextCommit::Type CommitInfo)
```

Передаёт управление OnFilterTextChanged с аргументами  SearchText . Сам вызов записан как отдельная инструкция.

AST · строки 283–287

```
286 Вызывает OnFilterTextChanged( SearchText )
```

<a id="sym-49531"></a>

## SRigCurveContainer::GenerateRigCurveRow

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 289 · function

```
TSharedRef<ITableRow> SRigCurveContainer::GenerateRigCurveRow(FDisplayedRigCurveInfoPtr InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 289–300

```
291 Вызывает check( InInfo.IsValid() )
293 Возвращает SNew( SRigCurveListRow, OwnerTable) .Item( InInfo ) .OnTextCommitted(this, &SRigCurveContainer::OnNameCommitted, InInfo) .OnSetRigCurveValue(this, &SRigCurveContainer::SetCurveValue) .OnGetRigCurveValue(this, &SRigCurveContainer::GetCurveValue) .OnGetFilterText(this, &SRigCurveContainer::GetFilterText)
```

<a id="sym-49532"></a>

## SRigCurveContainer::OnGetContextMenuContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 302 · function

```
TSharedPtr<SWidget> SRigCurveContainer::OnGetContextMenuContent() const
```

AST · строки 302–325

```
304 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
305 Объявляет — FMenuBuilder MenuBuilder( bShouldCloseWindowAfterMenuSelection, UICommandList);
307 Объявляет — const FCurveContainerCommands& Actions = FCurveContainerCommands::Get();
309 Вызывает MenuBuilder.BeginSection("RigCurveAction", LOCTEXT( "CurveAction", "Curve Actions" ) )
311 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename, NAME_None, LOCTEXT("RenameSmartNameLabel", "Rename Curve"), LOCTEXT("RenameSmartNameToolTip", "Rename the selected curve"))
312 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete, NAME_None, LOCTEXT("DeleteSmartNameLabel", "Delete Curve"), LOCTEXT("DeleteSmartNameToolTip", "Delete the selected curve"))
313 Вызывает MenuBuilder.AddMenuEntry(Actions.AddCurve)
314 Вызывает MenuBuilder.AddMenuSeparator()
315 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ImportSubMenu", "Import"), LOCTEXT("ImportSubMenu_ToolTip", "Import curves to the current rig. This only imports non-existing curve."), FNewMenuDelegate::CreateSP(const_cast<SRigCurveContainer*>(this), &SRigCurveContainer::CreateImportMenu) )
322 Вызывает MenuBuilder.EndSection()
324 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-49533"></a>

## SRigCurveContainer::OnEditorClose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 327 · function

```
void SRigCurveContainer::OnEditorClose(IControlRigBaseEditor * InEditor,FControlRigAssetInterfacePtr InBlueprint)
```

AST · строки 327–343

```
329 Если (InBlueprint)
331   Вызывает InBlueprint->GetHierarchy()->OnModified().RemoveAll(this)
332   Вызывает InBlueprint->GetRigVMAssetInterface()->OnRefreshEditor().RemoveAll(this)
333   Вызывает InBlueprint->GetRigVMAssetInterface()->OnSetObjectBeingDebugged().RemoveAll(this)
336 Если (InEditor)
338   Вызывает InEditor->OnEditorClosed().RemoveAll(this)
341 Вызывает ControlRigBlueprint.Reset()
342 Вызывает ControlRigEditor.Reset()
```

<a id="sym-49534"></a>

## SRigCurveContainer::OnRenameClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 345 · function

```
void SRigCurveContainer::OnRenameClicked()
```

AST · строки 345–353

```
347 Объявляет — TArray< FDisplayedRigCurveInfoPtr > SelectedItems = RigCurveListView->GetSelectedItems();
349 Если (!SelectedItems.IsEmpty())
351   Вызывает SelectedItems[0]->EditableText->EnterEditingMode()
```

<a id="sym-49535"></a>

## SRigCurveContainer::CanRename

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 355 · function

```
bool SRigCurveContainer::CanRename()
```

AST · строки 355–358

```
357 Возвращает RigCurveListView->GetNumItemsSelected() == 1
```

<a id="sym-49536"></a>

## SRigCurveContainer::OnAddClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 360 · function

```
void SRigCurveContainer::OnAddClicked()
```

AST · строки 360–375

```
362 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("NewSmartnameLabel", "New Name")) .OnTextCommitted(this, &SRigCurveContainer::CreateNewNameEntry);
367 Объявляет — FSlateApplication& SlateApp = FSlateApplication::Get();
368 Вызывает SlateApp.PushMenu( AsShared(), FWidgetPath(), TextEntry, SlateApp.GetCursorPos(), FPopupTransitionEffect::TypeInPopup )
```

<a id="sym-49537"></a>

## SRigCurveContainer::CreateNewNameEntry

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 378 · function

```
void SRigCurveContainer::CreateNewNameEntry(const FText & CommittedText,ETextCommit::Type CommitType)
```

AST · строки 378–401

```
380 Вызывает FSlateApplication::Get().DismissAllMenus()
381 Если (!CommittedText.IsEmpty() && CommitType == ETextCommit::OnEnter)
383   Объявляет — URigHierarchy* Hierarchy = GetDefaultHierarchy();
384   Если (Hierarchy)
386     Объявляет — TGuardValue<bool> GuardReentry(bIsChangingRigHierarchy, true);
388     Объявляет — const FName NewName = FName(*CommittedText.ToString());
390     Если (URigHierarchyController* Controller = Hierarchy->GetController())
392       Объявляет — const FRigElementKey CurveKey = Controller->AddCurve(NewName, 0.f, true);
393       Вызывает Controller->ClearSelection()
394       Вызывает Controller->SelectElement(CurveKey)
398   Вызывает FSlateApplication::Get().DismissAllMenus()
399   Вызывает RefreshCurveList()
```

<a id="sym-49538"></a>

## SRigCurveContainer::CreateRigCurveList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 403 · function

```
void SRigCurveContainer::CreateRigCurveList(const FString & SearchText)
```

AST · строки 403–466

```
405 Если (bIsChangingRigHierarchy)
407   Завершает вызов без значения
409 Объявляет — TGuardValue<bool> GuardReentry(bIsChangingRigHierarchy, true);
411 Если (!ControlRigBlueprint.IsValid())
413   Завершает вызов без значения
416 Объявляет — URigHierarchy* Hierarchy = GetDefaultHierarchy();
417 Если (Hierarchy)
419   Вызывает RigCurveList.Reset()
422   Вызывает Hierarchy->ForEach<FRigCurveElement>([this](FRigCurveElement* CurveElement) -> bool { const FString CurveString = CurveElement->GetName(); // See if we pass the search filter if (!FilterText.IsEmpty() && !CurveString.Contains(*FilterText.ToString())) { return true; } const FSlateColor ItemTextColor = IsCurveElementUsedInGraph(*CurveElement) ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground(); const TSharedRef<FDisplayedRigCurveInfo> NewItem = FDisplayedRigCurveInfo::Make(CurveElement->GetFName(), ItemTextColor); RigCurveList.Add(NewItem); return true; })
443   Операция — struct FSortNamesAlphabetically { bool operator()(const FDisplayedRigCurveInfoPtr& A, const FDisplayedRigCurveInfoPtr& B) const { return (A.Get()->CurveName.Compare(B.Get()->CurveName) < 0); } }
451   Вызывает RigCurveList.Sort(FSortNamesAlphabetically())
453 Вызывает RigCurveListView->RequestListRefresh()
455 Если (Hierarchy)
457   Объявляет — TArray<FRigElementKey> SelectedCurveKeys = Hierarchy->GetSelectedKeys(ERigElementType::Curve);
458   Перебор — for (const FRigElementKey& SelectedCurveKey : SelectedCurveKeys)
460     Если (FRigCurveElement* CurveElement = Hierarchy->Find<FRigCurveElement>(SelectedCurveKey))
462       Вызывает OnHierarchyModified(ERigHierarchyNotification::ElementSelected, Hierarchy, CurveElement)
```

<a id="sym-49539"></a>

## SRigCurveContainer::CreateRigCurveList::__anon454609fe0202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 423 · function

```
bool SRigCurveContainer::CreateRigCurveList::__anon454609fe0202(FRigCurveElement* CurveElement)
```

Лямбда AST · строки 423–440

```
422 Захват лямбды — [this]
424 Объявляет — const FString CurveString = CurveElement->GetName();
427 Если (!FilterText.IsEmpty() && !CurveString.Contains(*FilterText.ToString()))
429   Возвращает true
432 Объявляет — const FSlateColor ItemTextColor = IsCurveElementUsedInGraph(*CurveElement) ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground();
436 Объявляет — const TSharedRef<FDisplayedRigCurveInfo> NewItem = FDisplayedRigCurveInfo::Make(CurveElement->GetFName(), ItemTextColor);
437 Вызывает RigCurveList.Add(NewItem)
439 Возвращает true
```

<a id="sym-49540"></a>

## SRigCurveContainer::CreateRigCurveList::FSortNamesAlphabetically::operator ()

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 445 · function

```
bool SRigCurveContainer::CreateRigCurveList::FSortNamesAlphabetically::operator ()(const FDisplayedRigCurveInfoPtr & A,const FDisplayedRigCurveInfoPtr & B) const
```

AST · строки 445–448

```
447 Возвращает (A.Get()->CurveName.Compare(B.Get()->CurveName) < 0)
```

<a id="sym-49541"></a>

## SRigCurveContainer::IsCurveElementUsedInGraph

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 468 · function

```
bool SRigCurveContainer::IsCurveElementUsedInGraph(const FRigCurveElement & CurveElement) const
```

AST · строки 468–510

```
470 Если (!ensure(EdGraphNodeFunctionRegistry.IsValid()))
472   Возвращает false
475 Объявляет — const TArray<TWeakObjectPtr<URigVMEdGraphNode>>& WeakConnectedEdGraphNodes = EdGraphNodeFunctionRegistry->GetConnectedEdGrapNodes();
477 Возвращает WeakConnectedEdGraphNodes.ContainsByPredicate( [&CurveElement](const TWeakObjectPtr<URigVMEdGraphNode>& WeakEdGraphNode) { const URigVMUnitNode* UnitNode = WeakEdGraphNode.IsValid() ? Cast<URigVMUnitNode>(WeakEdGraphNode->GetModelNode()) : nullptr; const UScriptStruct* ScriptStruct = UnitNode ? UnitNode->GetScriptStruct() : nullptr; if (UnitNode && ScriptStruct) { if (ScriptStruct == FRigUnit_CurveExists::StaticStruct()) { const URigVMPin* CurvePin = UnitNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_CurveExists, Curve)); return CurvePin && CurvePin->GetDefaultValue() == CurveElement.GetName(); } else if (ScriptStruct == FRigUnit_GetCurveValue::StaticStruct()) { const URigVMPin* CurvePin = UnitNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_GetCurveValue, Curve)); return CurvePin && CurvePin->GetDefaultValue() == CurveElement.GetName(); } else if (ScriptStruct == FRigUnit_SetCurveValue::StaticStruct()) { const URigVMPin* CurvePin = UnitNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SetCurveValue, Curve)); return CurvePin && CurvePin->GetDefaultValue() == CurveElement.GetName(); } else if (ScriptStruct == FRigUnit_UnsetCurveValue::StaticStruct()) { const URigVMPin* CurvePin = UnitNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_UnsetCurveValue, Curve)); return CurvePin && CurvePin->GetDefaultValue() == CurveElement.GetName(); } } return false; })
```

<a id="sym-49542"></a>

## SRigCurveContainer::IsCurveElementUsedInGraph::__anon454609fe0302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 480 · function

```
SRigCurveContainer::IsCurveElementUsedInGraph::__anon454609fe0302(const TWeakObjectPtr<URigVMEdGraphNode>& WeakEdGraphNode)
```

Лямбда AST · строки 480–509

```
479 Захват лямбды — [&CurveElement]
481 Объявляет — const URigVMUnitNode* UnitNode = WeakEdGraphNode.IsValid() ? Cast<URigVMUnitNode>(WeakEdGraphNode->GetModelNode()) : nullptr;
482 Объявляет — const UScriptStruct* ScriptStruct = UnitNode ? UnitNode->GetScriptStruct() : nullptr;
484 Если (UnitNode && ScriptStruct)
486   Если (ScriptStruct == FRigUnit_CurveExists::StaticStruct())
488     Объявляет — const URigVMPin* CurvePin = UnitNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_CurveExists, Curve));
489     Возвращает CurvePin && CurvePin->GetDefaultValue() == CurveElement.GetName()
491   Иначе
491     Если (ScriptStruct == FRigUnit_GetCurveValue::StaticStruct())
493       Объявляет — const URigVMPin* CurvePin = UnitNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_GetCurveValue, Curve));
494       Возвращает CurvePin && CurvePin->GetDefaultValue() == CurveElement.GetName()
496     Иначе
496       Если (ScriptStruct == FRigUnit_SetCurveValue::StaticStruct())
498         Объявляет — const URigVMPin* CurvePin = UnitNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_SetCurveValue, Curve));
499         Возвращает CurvePin && CurvePin->GetDefaultValue() == CurveElement.GetName()
501       Иначе
501         Если (ScriptStruct == FRigUnit_UnsetCurveValue::StaticStruct())
503           Объявляет — const URigVMPin* CurvePin = UnitNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_UnsetCurveValue, Curve));
504           Возвращает CurvePin && CurvePin->GetDefaultValue() == CurveElement.GetName()
508 Возвращает false
```

<a id="sym-49543"></a>

## SRigCurveContainer::RefreshCurveList_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 512 · function

```
void SRigCurveContainer::RefreshCurveList_AnyThread()
```

AST · строки 512–525

```
514 Если (IsInGameThread())
516   Вызывает RefreshCurveList()
518 Иначе
520   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this]() { RefreshCurveList(); })
```

<a id="sym-49544"></a>

## SRigCurveContainer::RefreshCurveList_AnyThread::__anon454609fe0402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 521 · function

```
SRigCurveContainer::RefreshCurveList_AnyThread::__anon454609fe0402()
```

Лямбда AST · строки 521–523

```
520 Захват лямбды — [this]
522 Вызывает RefreshCurveList()
```

<a id="sym-49545"></a>

## SRigCurveContainer::RefreshCurveList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 527 · function

```
void SRigCurveContainer::RefreshCurveList()
```

AST · строки 527–530

```
529 Вызывает CreateRigCurveList(FilterText.ToString())
```

<a id="sym-49546"></a>

## SRigCurveContainer::OnNameCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 532 · function

```
void SRigCurveContainer::OnNameCommitted(const FText & InNewName,ETextCommit::Type CommitType,FDisplayedRigCurveInfoPtr Item)
```

AST · строки 532–547

```
534 Объявляет — URigHierarchy* Hierarchy = GetDefaultHierarchy();
535 Если (Hierarchy)
537   Если (CommitType == ETextCommit::OnEnter)
539     Если (URigHierarchyController* Controller = Hierarchy->GetController())
541       Объявляет — FName NewName = FName(*InNewName.ToString());
542       Объявляет — FName OldName = Item->CurveName;
543       Вызывает Controller->RenameElement(FRigElementKey(OldName, ERigElementType::Curve), NewName, true, true)
```

<a id="sym-49547"></a>

## SRigCurveContainer::PostUndo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 549 · function

```
void SRigCurveContainer::PostUndo(bool bSuccess)
```

AST · строки 549–555

```
551 Если (bSuccess)
553   Вызывает RefreshCurveList()
```

<a id="sym-49548"></a>

## SRigCurveContainer::PostRedo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 557 · function

```
void SRigCurveContainer::PostRedo(bool bSuccess)
```

AST · строки 557–563

```
559 Если (bSuccess)
561   Вызывает RefreshCurveList()
```

<a id="sym-49549"></a>

## SRigCurveContainer::OnDeleteNameClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 565 · function

```
void SRigCurveContainer::OnDeleteNameClicked()
```

AST · строки 565–584

```
567 Объявляет — URigHierarchy* Hierarchy = GetDefaultHierarchy();
568 Если (Hierarchy)
570   Объявляет — TGuardValue<bool> SuspendBlueprintNotifs(ControlRigBlueprint->GetRigVMAssetInterface()->bSuspendAllNotifications, true);
572   Объявляет — TArray< FDisplayedRigCurveInfoPtr > SelectedItems = RigCurveListView->GetSelectedItems();
573   Перебор — for (auto Item : SelectedItems)
575     Если (URigHierarchyController* Controller = Hierarchy->GetController())
577       Вызывает Controller->RemoveElement(FRigElementKey(Item->CurveName, ERigElementType::Curve), true, true)
582 Вызывает ControlRigBlueprint->PropagateHierarchyFromBPToInstances()
583 Вызывает RefreshCurveList()
```

<a id="sym-49550"></a>

## SRigCurveContainer::CanDelete

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 586 · function

```
bool SRigCurveContainer::CanDelete()
```

AST · строки 586–589

```
588 Возвращает RigCurveListView->GetNumItemsSelected() > 0
```

<a id="sym-49551"></a>

## SRigCurveContainer::SetCurveValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 591 · function

```
void SRigCurveContainer::SetCurveValue(const FName & CurveName,float CurveValue)
```

AST · строки 591–598

```
593 Объявляет — URigHierarchy* Hierarchy = GetDefaultHierarchy();
594 Если (Hierarchy)
596   Вызывает Hierarchy->SetCurveValue(FRigElementKey(CurveName, ERigElementType::Curve), CurveValue, true)
```

<a id="sym-49552"></a>

## SRigCurveContainer::GetCurveValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 600 · function

```
float SRigCurveContainer::GetCurveValue(const FName & CurveName)
```

AST · строки 600–610

```
604 Объявляет — URigHierarchy* Hierarchy = GetHierarchy();
605 Если (Hierarchy)
607   Возвращает Hierarchy->GetCurveValue(FRigElementKey(CurveName, ERigElementType::Curve))
609 Возвращает 0.f
```

<a id="sym-49553"></a>

## SRigCurveContainer::ChangeCurveName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 612 · function

```
void SRigCurveContainer::ChangeCurveName(const FName & OldName,const FName & NewName)
```

AST · строки 612–624

```
614 Объявляет — TGuardValue<bool> GuardReentry(bIsChangingRigHierarchy, true);
616 Объявляет — URigHierarchy* Hierarchy = GetDefaultHierarchy();
617 Если (Hierarchy)
619   Если (URigHierarchyController* Controller = Hierarchy->GetController())
621     Вызывает Controller->RenameElement(FRigElementKey(OldName, ERigElementType::Curve), NewName, true, true)
```

<a id="sym-49554"></a>

## SRigCurveContainer::OnSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 626 · function

```
void SRigCurveContainer::OnSelectionChanged(FDisplayedRigCurveInfoPtr Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 626–669

```
628 Если (bIsChangingRigHierarchy)
630   Завершает вызов без значения
633 Объявляет — URigHierarchy* Hierarchy = GetDefaultHierarchy();
634 Если (Hierarchy)
636   Объявляет — URigHierarchyController* Controller = Hierarchy->GetController();
637   Если (Controller == nullptr)
639     Завершает вызов без значения
642   Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("SelectCurveTransaction", "Select Curve"), !GIsTransacting);
644   Объявляет — TGuardValue<bool> GuardRigHierarchyChanges(bIsChangingRigHierarchy, true);
646   Объявляет — TArray<FRigElementKey> OldSelection = Hierarchy->GetSelectedKeys(ERigElementType::Curve);
647   Объявляет — TArray<FRigElementKey> NewSelection;
649   Объявляет — TArray<FDisplayedRigCurveInfoPtr> SelectedItems = RigCurveListView->GetSelectedItems();
650   Перебор — for (const FDisplayedRigCurveInfoPtr& SelectedItem : SelectedItems)
652     Вызывает NewSelection.Add(FRigElementKey(SelectedItem->CurveName, ERigElementType::Curve))
655   Перебор — for (const FRigElementKey& PreviouslySelected : OldSelection)
657     Если (NewSelection.Contains(PreviouslySelected))
659       Переходит к следующей итерации — continue;
661     Вызывает Controller->DeselectElement(PreviouslySelected)
664   Перебор — for (const FRigElementKey& NewlySelected : NewSelection)
666     Вызывает Controller->SelectElement(NewlySelected)
```

<a id="sym-49555"></a>

## SRigCurveContainer::OnHierarchyModified_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 671 · function

```
void SRigCurveContainer::OnHierarchyModified_AnyThread(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

AST · строки 671–714

```
673 Если (bIsChangingRigHierarchy)
675   Завершает вызов без значения
678 Если (!ControlRigBeingDebuggedPtr.IsValid())
680   Завершает вызов без значения
683 Если (InHierarchy != ControlRigBeingDebuggedPtr->GetHierarchy())
685   Завершает вызов без значения
688 Если (IsInGameThread())
690   Вызывает OnHierarchyModified(InNotif, InHierarchy, InSubject)
692 Иначе
694   Объявляет — FRigElementKey Key;
695   Если (const FRigBaseElement* InElement = InSubject.Element)
697     Записывает в Key значение InElement->GetKey()
700   Объявляет — TWeakObjectPtr<URigHierarchy> WeakHierarchy = InHierarchy;
701   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this, InNotif, WeakHierarchy,Key]() { if(!WeakHierarchy.IsValid()) { return; } if (const FRigBaseElement* Element = WeakHierarchy.Get()->Find(Key)) { OnHierarchyModified(InNotif, WeakHierarchy.Get(), Element); } })
```

<a id="sym-49556"></a>

## SRigCurveContainer::OnHierarchyModified_AnyThread::__anon454609fe0502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 702 · function

```
SRigCurveContainer::OnHierarchyModified_AnyThread::__anon454609fe0502()
```

Лямбда AST · строки 702–712

```
701 Захват лямбды — [this, InNotif, WeakHierarchy,Key]
703 Если (!WeakHierarchy.IsValid())
705   Завершает вызов без значения
708 Если (const FRigBaseElement* Element = WeakHierarchy.Get()->Find(Key))
710   Вызывает OnHierarchyModified(InNotif, WeakHierarchy.Get(), Element)
```

<a id="sym-49557"></a>

## SRigCurveContainer::OnHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 716 · function

```
void SRigCurveContainer::OnHierarchyModified(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

AST · строки 716–773

```
718 Если (bIsChangingRigHierarchy)
720   Завершает вызов без значения
723 Объявляет — const FRigBaseElement* InElement = InSubject.Element;
724 Если (InElement)
726   Если (!InElement->IsTypeOf(ERigElementType::Curve))
728     Завершает вызов без значения
732 Если (ControlRigBlueprint.IsValid())
734   Если (ControlRigBlueprint->GetRigVMAssetInterface()->bSuspendAllNotifications)
736     Завершает вызов без значения
740 Выбор ветви — switch(InNotif)
742   Ветка ERigHierarchyNotification::ElementAdded
743   Ветка ERigHierarchyNotification::ElementRemoved
744   Ветка ERigHierarchyNotification::ElementRenamed
745   Ветка ERigHierarchyNotification::ElementReordered
746   Ветка ERigHierarchyNotification::HierarchyReset
748     Вызывает RefreshCurveList_AnyThread()
749     Выходит из ближайшего цикла или switch — break;
751   Ветка ERigHierarchyNotification::ElementSelected
752   Ветка ERigHierarchyNotification::ElementDeselected
754     Если (InElement)
756       Объявляет — const bool bSelected = InNotif == ERigHierarchyNotification::ElementSelected;
757       Перебор — for(const FDisplayedRigCurveInfoPtr& Item : RigCurveList)
759         Если (Item->CurveName == InElement->GetFName())
761           Вызывает RigCurveListView->SetItemSelection(Item, bSelected)
762           Выходит из ближайшего цикла или switch — break;
766     Выходит из ближайшего цикла или switch — break;
768   Ветка default
770     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-49558"></a>

## SRigCurveContainer::OnPostConstruction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 775 · function

```
void SRigCurveContainer::OnPostConstruction(UControlRig * InControlRig,const FName & InName)
```

Передаёт управление RefreshCurveList_AnyThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 775–778

```
777 Вызывает RefreshCurveList_AnyThread()
```

<a id="sym-49559"></a>

## SRigCurveContainer::HandleSetObjectBeingDebugged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 780 · function

```
void SRigCurveContainer::HandleSetObjectBeingDebugged(UObject * InObject)
```

AST · строки 780–813

```
782 Если (ControlRigBeingDebuggedPtr.Get() == InObject)
784   Завершает вызов без значения
787 Если (ControlRigBeingDebuggedPtr.IsValid())
789   Если (UControlRig* ControlRigBeingDebugged = ControlRigBeingDebuggedPtr.Get())
791     Если (!URigVMHost::IsGarbageOrDestroyed(ControlRigBeingDebugged))
793       Вызывает ControlRigBeingDebugged->GetHierarchy()->OnModified().RemoveAll(this)
798 Вызывает ControlRigBeingDebuggedPtr.Reset()
800 Если (UControlRig* ControlRig = Cast<UControlRig>(InObject))
802   Записывает в ControlRigBeingDebuggedPtr значение ControlRig
803   Если (URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
805     Вызывает Hierarchy->OnModified().RemoveAll(this)
806     Вызывает Hierarchy->OnModified().AddSP(this, &SRigCurveContainer::OnHierarchyModified_AnyThread)
808   Вызывает ControlRig->OnPostConstruction_AnyThread().RemoveAll(this)
809   Вызывает ControlRig->OnPostConstruction_AnyThread().AddSP(this, &SRigCurveContainer::OnPostConstruction)
812 Вызывает RefreshCurveList_AnyThread()
```

<a id="sym-49560"></a>

## SRigCurveContainer::HandleRefreshEditorFromBlueprint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 815 · function

```
void SRigCurveContainer::HandleRefreshEditorFromBlueprint(FRigVMEditorAssetInterfacePtr InBlueprint)
```

Передаёт управление RefreshCurveList_AnyThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 815–818

```
817 Вызывает RefreshCurveList_AnyThread()
```

<a id="sym-49561"></a>

## SRigCurveContainer::CreateImportMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 820 · function

```
void SRigCurveContainer::CreateImportMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 820–846

```
822 Вызывает MenuBuilder.AddWidget( SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(3) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("ControlRig.Curve.Menu")) .Text(LOCTEXT("ImportMesh_Title", "Select Mesh")) .ToolTipText(LOCTEXT("ImportMesh_Tooltip", "Select Mesh to import Curve from... It will only import if the node doesn't exist in the current Curve.")) ] + SVerticalBox::Slot() .AutoHeight() .Padding(3) [ SNew(SObjectPropertyEntryBox) //.ObjectPath_UObject(this, &SRigCurveContainer::GetCurrentHierarchy) .OnShouldFilterAsset(this, &SRigCurveContainer::ShouldFilterOnImport) .OnObjectChanged(this, &SRigCurveContainer::ImportCurve) ] , FText() )
```

<a id="sym-49562"></a>

## SRigCurveContainer::ShouldFilterOnImport

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 848 · function

```
bool SRigCurveContainer::ShouldFilterOnImport(const FAssetData & AssetData) const
```

AST · строки 848–852

```
850 Возвращает (AssetData.AssetClassPath != USkeletalMesh::StaticClass()->GetClassPathName() && AssetData.AssetClassPath != USkeleton::StaticClass()->GetClassPathName())
```

<a id="sym-49563"></a>

## SRigCurveContainer::ImportCurve

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 854 · function

```
void SRigCurveContainer::ImportCurve(const FAssetData & InAssetData)
```

AST · строки 854–900

```
856 Объявляет — URigHierarchy* Hierarchy = GetDefaultHierarchy();
857 Если (Hierarchy)
859   Объявляет — TGuardValue<bool> SuspendBlueprintNotifs(ControlRigBlueprint->GetRigVMAssetInterface()->bSuspendAllNotifications, true);
861   Объявляет — USkeleton* Skeleton = nullptr;
862   Объявляет — USkeletalMesh* Mesh = Cast<USkeletalMesh>(InAssetData.GetAsset());
863   Если (Mesh)
865     Записывает в Skeleton значение Mesh->GetSkeleton()
866     Записывает в ControlRigBlueprint->GetSourceCurveImport() значение Skeleton
868   Иначе
870     Записывает в Skeleton значение Cast<USkeleton>(InAssetData.GetAsset())
871     Записывает в ControlRigBlueprint->GetSourceCurveImport() значение Skeleton
874   Если (Skeleton)
876     Объявляет — TGuardValue<bool> GuardReentry(bIsChangingRigHierarchy, true);
878     Объявляет — FScopedTransaction Transaction(LOCTEXT("CurveImport", "Import Curve"));
879     Вызывает ControlRigBlueprint->Modify()
881     Если (URigHierarchyController* Controller = Hierarchy->GetController())
883       Вызывает Controller->ClearSelection()
884       Если (Mesh)
886         Вызывает Controller->ImportCurvesFromSkeletalMesh(Mesh, NAME_None, false, true, true)
888       Иначе
890         Вызывает Controller->ImportCurves(Skeleton, NAME_None, false, true, true)
894     Вызывает FSlateApplication::Get().DismissAllMenus()
898 Вызывает RefreshCurveList()
899 Вызывает ControlRigBlueprint->PropagateHierarchyFromBPToInstances()
```

<a id="sym-49564"></a>

## SRigCurveContainer::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 902 · function

```
URigHierarchy * SRigCurveContainer::GetHierarchy() const
```

AST · строки 902–919

```
904 Если (ControlRigBlueprint.IsValid())
906   Если (UControlRig* DebuggedRig = ControlRigBeingDebuggedPtr.Get())
908     Возвращает DebuggedRig->GetHierarchy()
911 Если (ControlRigEditor.IsValid())
913   Если (UControlRig* CurrentRig = ControlRigEditor.Pin()->GetControlRig())
915     Возвращает CurrentRig->GetHierarchy()
918 Возвращает GetDefaultHierarchy()
```

<a id="sym-49565"></a>

## SRigCurveContainer::GetDefaultHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.cpp, строка 921 · function

```
URigHierarchy * SRigCurveContainer::GetDefaultHierarchy() const
```

AST · строки 921–928

```
923 Если (ControlRigBlueprint.IsValid())
925   Возвращает ControlRigBlueprint->GetHierarchy()
927 Возвращает nullptr
```

<a id="sym-49566"></a>

## FDisplayedRigCurveInfo::Make

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 33 · function

```
TSharedRef<FDisplayedRigCurveInfo> FDisplayedRigCurveInfo::Make(const FName & InCurveName,const FSlateColor & InTextColor)
```

AST · строки 33–36

```
35 Возвращает MakeShareable(new FDisplayedRigCurveInfo(InCurveName, InTextColor))
```

<a id="sym-49567"></a>

## FDisplayedRigCurveInfo::FDisplayedRigCurveInfo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 43 · function

```
FDisplayedRigCurveInfo::FDisplayedRigCurveInfo(const FName & InCurveName,const FSlateColor & InTextColor)
```

AST · строки 43–47

```
44 Инициализирует — : CurveName(InCurveName) , TextColor(InTextColor) , Value(0.f)
47 Пустое тело функции.
```

<a id="sym-49568"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 56 · prototype

```
DECLARE_DELEGATE_TwoParams(FSetRigCurveValue,const FName &,float)
```

Явное объявление · строки 56–56

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetRigCurveValue,const FName &,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-49569"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 57 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(float,FGetRigCurveValue,const FName &)
```

Явное объявление · строки 57–57

```
Объявляет одноадресный делегат. Аргументы объявления — (float,FGetRigCurveValue,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-49570"></a>

## DECLARE_DELEGATE_RetVal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 58 · prototype

```
DECLARE_DELEGATE_RetVal(FText &,FGetFilterText)
```

Явное объявление · строки 58–58

```
Объявляет одноадресный делегат. Аргументы объявления — (FText &,FGetFilterText). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-49571"></a>

## SRigCurveListRow::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 64 · function

```
SRigCurveListRow::SLATE_BEGIN_ARGS(SRigCurveListRow)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-49572"></a>

## SRigCurveListRow::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 67 · prototype

```
SRigCurveListRow::SLATE_ARGUMENT(FDisplayedRigCurveInfoPtr,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The item for this row *
```

<a id="sym-49573"></a>

## SRigCurveListRow::GenerateWidgetForColumn

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 86 · prototype

```
TSharedRef<SWidget> SRigCurveListRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0050.md#sym-49517)

Комментарий исходника

```
Overridden from SMultiColumnTableRow.  Generates a widget for this column of the tree row.
```

<a id="sym-49574"></a>

## SRigCurveListRow::OnRigCurveValueChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 98 · prototype

```
void SRigCurveListRow::OnRigCurveValueChanged(float NewValue)
```

[Разбор связанной реализации](symbols-0050.md#sym-49518)

Комментарий исходника

```
Called when the user changes the value of the SSpinBox

@param NewValue - The new number the SSpinBox is set to
this may not work right if the rig is being evaluated
this just overwrite the data when it's written
```

<a id="sym-49575"></a>

## SRigCurveListRow::OnRigCurveValueValueCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 106 · prototype

```
void SRigCurveListRow::OnRigCurveValueValueCommitted(float NewValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0050.md#sym-49519)

Комментарий исходника

```
Called when the user types the value and enters

@param NewValue - The new number the SSpinBox is set to
```

<a id="sym-49576"></a>

## SRigCurveListRow::GetValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 109 · prototype

```
float SRigCurveListRow::GetValue() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49522)

Комментарий исходника

```
Returns the Value of this curve
```

<a id="sym-49577"></a>

## SRigCurveListRow::GetItemName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 111 · prototype

```
FText SRigCurveListRow::GetItemName() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49520)

Комментарий исходника

```
Returns name of this curve
```

<a id="sym-49578"></a>

## SRigCurveListRow::GetFilterText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 113 · prototype

```
FText SRigCurveListRow::GetFilterText() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49521)

Комментарий исходника

```
Get text we are filtering for
```

<a id="sym-49579"></a>

## SRigCurveContainer::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 132 · function

```
SRigCurveContainer::SLATE_BEGIN_ARGS(SRigCurveContainer)
```

AST · строки 132–133

```
133 Пустое тело функции.
```

<a id="sym-49580"></a>

## SRigCurveContainer::SLATE_END_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 135 · prototype

```
SRigCurveContainer::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-49581"></a>

## SRigCurveContainer::~SRigCurveContainer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 149 · prototype

```
SRigCurveContainer::~SRigCurveContainer()
```

[Разбор связанной реализации](symbols-0050.md#sym-49525)

Комментарий исходника

```
Destructor - resets the animation curve
```

<a id="sym-49582"></a>

## SRigCurveContainer::OnKeyDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 152 · prototype

```
FReply SRigCurveContainer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0050.md#sym-49526)

Комментарий исходника

```
SWidget interface
```

<a id="sym-49583"></a>

## SRigCurveContainer::OnPreviewMeshChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 160 · prototype

```
void SRigCurveContainer::OnPreviewMeshChanged(class USkeletalMesh * OldPreviewMesh,class USkeletalMesh * NewPreviewMesh)
```

[Разбор связанной реализации](symbols-0050.md#sym-49528)

Комментарий исходника

```
Is registered with ControlRig Editor to handle when its preview mesh is changed.

@param NewPreviewMesh - The new preview mesh being used by ControlRig Editor
```

<a id="sym-49584"></a>

## SRigCurveContainer::OnPreviewAssetChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 167 · prototype

```
void SRigCurveContainer::OnPreviewAssetChanged(class UAnimationAsset * NewPreviewAsset)
```

Комментарий исходника

```
Is registered with ControlRig Editor to handle when its preview asset is changed.

Pose Asset will have to add curve manually
```

<a id="sym-49585"></a>

## SRigCurveContainer::OnFilterTextChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 175 · prototype

```
void SRigCurveContainer::OnFilterTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0050.md#sym-49529)

Комментарий исходника

```
Filters the SListView when the user changes the search text box (NameFilterBox)

@param SearchText - The text the user has typed
```

<a id="sym-49586"></a>

## SRigCurveContainer::OnFilterTextCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 186 · prototype

```
void SRigCurveContainer::OnFilterTextCommitted(const FText & SearchText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0050.md#sym-49530)

Комментарий исходника

```
Filters the SListView when the user hits enter or clears the search box
Simply calls OnFilterTextChanged

@param SearchText - The text the user has typed
@param CommitInfo - Not used
```

<a id="sym-49587"></a>

## SRigCurveContainer::GenerateRigCurveRow

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 196 · prototype

```
TSharedRef<ITableRow> SRigCurveContainer::GenerateRigCurveRow(FDisplayedRigCurveInfoPtr InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0050.md#sym-49531)

Комментарий исходника

```
Create a widget for an entry in the tree from an info

@param InInfo - Shared pointer to the morph target we're generating a row for
@param OwnerTable - The table that owns this row

@return A new Slate widget, containing the UI for this row
```

<a id="sym-49588"></a>

## SRigCurveContainer::GetFilterText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 202 · function

```
FText & SRigCurveContainer::GetFilterText()
```

Границы Ctags · строки 202–202

```
202 Возвращает FilterText
```

<a id="sym-49589"></a>

## SRigCurveContainer::RefreshCurveList_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 204 · prototype

```
void SRigCurveContainer::RefreshCurveList_AnyThread()
```

[Разбор связанной реализации](symbols-0050.md#sym-49543)

<a id="sym-49590"></a>

## SRigCurveContainer::RefreshCurveList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 205 · prototype

```
void SRigCurveContainer::RefreshCurveList()
```

[Разбор связанной реализации](symbols-0050.md#sym-49545)

<a id="sym-49591"></a>

## SRigCurveContainer::OnNameCommitted

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 208 · prototype

```
void SRigCurveContainer::OnNameCommitted(const FText & NewName,ETextCommit::Type CommitType,FDisplayedRigCurveInfoPtr Item)
```

[Разбор связанной реализации](symbols-0050.md#sym-49546)

Комментарий исходника

```
When a name is committed after being edited in the list
```

<a id="sym-49592"></a>

## SRigCurveContainer::PostUndo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 211 · prototype

```
void SRigCurveContainer::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0050.md#sym-49547)

Комментарий исходника

```
FEditorUndoClient
```

<a id="sym-49593"></a>

## SRigCurveContainer::PostRedo

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 212 · prototype

```
void SRigCurveContainer::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0050.md#sym-49548)

<a id="sym-49594"></a>

## SRigCurveContainer::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 216 · prototype

```
void SRigCurveContainer::BindCommands()
```

[Разбор связанной реализации](symbols-0050.md#sym-49527)

<a id="sym-49595"></a>

## SRigCurveContainer::OnGetContextMenuContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 219 · prototype

```
TSharedPtr<SWidget> SRigCurveContainer::OnGetContextMenuContent() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49532)

Комментарий исходника

```
Handler for context menus
```

<a id="sym-49596"></a>

## SRigCurveContainer::OnEditorClose

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 221 · prototype

```
void SRigCurveContainer::OnEditorClose(IControlRigBaseEditor * InEditor,FControlRigAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0050.md#sym-49533)

<a id="sym-49597"></a>

## SRigCurveContainer::CreateRigCurveList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 229 · prototype

```
void SRigCurveContainer::CreateRigCurveList(const FString & SearchText=FString ())
```

[Разбор связанной реализации](symbols-0050.md#sym-49538)

Комментарий исходника

```
Clears and rebuilds the table, according to an optional search string

@param SearchText - Optional search string
```

<a id="sym-49598"></a>

## SRigCurveContainer::IsCurveElementUsedInGraph

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 232 · prototype

```
bool SRigCurveContainer::IsCurveElementUsedInGraph(const FRigCurveElement & CurveElement) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49541)

Комментарий исходника

```
Returns true if the curve is used in the graph
```

<a id="sym-49599"></a>

## SRigCurveContainer::OnDeleteNameClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 234 · prototype

```
void SRigCurveContainer::OnDeleteNameClicked()
```

[Разбор связанной реализации](symbols-0050.md#sym-49549)

<a id="sym-49600"></a>

## SRigCurveContainer::CanDelete

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 235 · prototype

```
bool SRigCurveContainer::CanDelete()
```

[Разбор связанной реализации](symbols-0050.md#sym-49550)

<a id="sym-49601"></a>

## SRigCurveContainer::OnRenameClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 237 · prototype

```
void SRigCurveContainer::OnRenameClicked()
```

[Разбор связанной реализации](symbols-0050.md#sym-49534)

<a id="sym-49602"></a>

## SRigCurveContainer::CanRename

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 238 · prototype

```
bool SRigCurveContainer::CanRename()
```

[Разбор связанной реализации](symbols-0050.md#sym-49535)

<a id="sym-49603"></a>

## SRigCurveContainer::OnAddClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 240 · prototype

```
void SRigCurveContainer::OnAddClicked()
```

[Разбор связанной реализации](symbols-0050.md#sym-49536)

<a id="sym-49604"></a>

## SRigCurveContainer::CreateNewNameEntry

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 243 · prototype

```
void SRigCurveContainer::CreateNewNameEntry(const FText & CommittedText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0050.md#sym-49537)

Комментарий исходника

```
Adds a new smartname entry to the skeleton in the container we are managing
```

<a id="sym-49605"></a>

## SRigCurveContainer::SetCurveValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 246 · prototype

```
void SRigCurveContainer::SetCurveValue(const FName & CurveName,float CurveValue)
```

[Разбор связанной реализации](symbols-0050.md#sym-49551)

Комментарий исходника

```
delegate for changing info
```

<a id="sym-49606"></a>

## SRigCurveContainer::GetCurveValue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 247 · prototype

```
float SRigCurveContainer::GetCurveValue(const FName & CurveName)
```

[Разбор связанной реализации](symbols-0050.md#sym-49552)

<a id="sym-49607"></a>

## SRigCurveContainer::ChangeCurveName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 248 · prototype

```
void SRigCurveContainer::ChangeCurveName(const FName & OldName,const FName & NewName)
```

[Разбор связанной реализации](symbols-0050.md#sym-49553)

<a id="sym-49608"></a>

## SRigCurveContainer::OnSelectionChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 250 · prototype

```
void SRigCurveContainer::OnSelectionChanged(FDisplayedRigCurveInfoPtr Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0050.md#sym-49554)

<a id="sym-49609"></a>

## SRigCurveContainer::OnHierarchyModified_AnyThread

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 253 · prototype

```
void SRigCurveContainer::OnHierarchyModified_AnyThread(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

[Разбор связанной реализации](symbols-0050.md#sym-49555)

<a id="sym-49610"></a>

## SRigCurveContainer::OnHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 254 · prototype

```
void SRigCurveContainer::OnHierarchyModified(ERigHierarchyNotification InNotif,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

[Разбор связанной реализации](symbols-0050.md#sym-49557)

<a id="sym-49611"></a>

## SRigCurveContainer::OnPostConstruction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 255 · prototype

```
void SRigCurveContainer::OnPostConstruction(UControlRig * InControlRig,const FName & InName)
```

[Разбор связанной реализации](symbols-0050.md#sym-49558)

<a id="sym-49612"></a>

## SRigCurveContainer::HandleSetObjectBeingDebugged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 256 · prototype

```
void SRigCurveContainer::HandleSetObjectBeingDebugged(UObject * InObject)
```

[Разбор связанной реализации](symbols-0050.md#sym-49559)

<a id="sym-49613"></a>

## SRigCurveContainer::HandleRefreshEditorFromBlueprint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 257 · prototype

```
void SRigCurveContainer::HandleRefreshEditorFromBlueprint(FRigVMEditorAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0050.md#sym-49560)

<a id="sym-49614"></a>

## SRigCurveContainer::ImportCurve

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 260 · prototype

```
void SRigCurveContainer::ImportCurve(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0050.md#sym-49563)

Комментарий исходника

```
import curve part
```

<a id="sym-49615"></a>

## SRigCurveContainer::CreateImportMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 261 · prototype

```
void SRigCurveContainer::CreateImportMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0050.md#sym-49561)

<a id="sym-49616"></a>

## SRigCurveContainer::ShouldFilterOnImport

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 262 · prototype

```
bool SRigCurveContainer::ShouldFilterOnImport(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49562)

<a id="sym-49617"></a>

## SRigCurveContainer::GetHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 287 · prototype

```
URigHierarchy * SRigCurveContainer::GetHierarchy() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49564)

<a id="sym-49618"></a>

## SRigCurveContainer::GetDefaultHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigCurveContainer.h, строка 288 · prototype

```
URigHierarchy * SRigCurveContainer::GetDefaultHierarchy() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49565)

<a id="sym-49619"></a>

## UE::Editor::ContentBrowser::IsNewStyleEnabled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 26 · function

```
bool UE::Editor::ContentBrowser::IsNewStyleEnabled()
```

AST · строки 26–39

```
28 Объявляет — static bool bIsNewStyleEnabled = [&]() { if (const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("ContentBrowser.EnableNewStyle"))) { ensureAlwaysMsgf(!EnumHasAnyFlags(CVar->GetFlags(), ECVF_Default), TEXT("The CVar should have already been set from commandline, @see: UnrealEdGlobals.cpp, UE::Editor::ContentBrowser::EnableContentBrowserNewStyleCVarRegistration.")); return CVar->GetBool(); } return false; }();
38 Возвращает bIsNewStyleEnabled
```

<a id="sym-49620"></a>

## UE::Editor::ContentBrowser::IsNewStyleEnabled::__anon05bdf1e00102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 29 · function

```
UE::Editor::ContentBrowser::IsNewStyleEnabled::__anon05bdf1e00102()
```

Лямбда AST · строки 29–36

```
28 Захват лямбды — [&]
30 Если (const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("ContentBrowser.EnableNewStyle")))
32   Вызывает ensureAlwaysMsgf(!EnumHasAnyFlags(CVar->GetFlags(), ECVF_Default), TEXT("The CVar should have already been set from commandline, @see: UnrealEdGlobals.cpp, UE::Editor::ContentBrowser::EnableContentBrowserNewStyleCVarRegistration."))
33   Возвращает CVar->GetBool()
35 Возвращает false
```

<a id="sym-49621"></a>

## SRigModuleAssetBrowser::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 42 · function

```
void SRigModuleAssetBrowser::Construct(const FArguments & InArgs)
```

AST · строки 42–74

```
45 Записывает в bAllowDragging значение InArgs._bAllowDragging
46 Записывает в AssetViewType значение InArgs._AssetViewType
47 Записывает в CommandList значение MakeShared<FUICommandList>()
49 Объявляет — const FGlobalEditorCommonCommands& GlobalCommands = FGlobalEditorCommonCommands::Get();
50 Вызывает CommandList->MapAction( GlobalCommands.FindInContentBrowser, FExecuteAction::CreateSP(this, &SRigModuleAssetBrowser::ExecuteFindInContentBrowserAction), FCanExecuteAction::CreateSP(this, &SRigModuleAssetBrowser::CanExecuteFindInContentBrowserAction) )
56 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SAssignNew(AssetBrowserBox, SBox) ] ]
65 Вызывает RefreshView()
68 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
69 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
71 Записывает в OnAssetAddedHandle значение AssetRegistry.OnAssetAdded().AddSP(this, &SRigModuleAssetBrowser::OnAssetAdded)
72 Записывает в OnAssetRemovedHandle значение AssetRegistry.OnAssetRemoved().AddSP(this, &SRigModuleAssetBrowser::OnAssetRemoved)
73 Записывает в OnAssetRenamedHandle значение AssetRegistry.OnAssetRenamed().AddSP(this, &SRigModuleAssetBrowser::OnAssetRenamed)
```

<a id="sym-49622"></a>

## SRigModuleAssetBrowser::~SRigModuleAssetBrowser

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 76 · function

```
SRigModuleAssetBrowser::~SRigModuleAssetBrowser()
```

AST · строки 76–94

```
79 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>("AssetRegistry"))
81   Объявляет — IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet();
82   Если (AssetRegistry)
84     Вызывает AssetRegistry->OnAssetAdded().Remove(OnAssetAddedHandle)
85     Вызывает AssetRegistry->OnAssetRemoved().Remove(OnAssetRemovedHandle)
86     Вызывает AssetRegistry->OnAssetRenamed().Remove(OnAssetRenamedHandle)
90 Если (GEditor)
92   Вызывает GEditor->GetTimerManager()->ClearTimer(DeferredRefreshHandle)
```

<a id="sym-49623"></a>

## SRigModuleAssetBrowser::RefreshView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 96 · function

```
void SRigModuleAssetBrowser::RefreshView()
```

AST · строки 96–184

```
99 Объявляет — TMap<FString, bool> SavedFilterStates;
100 Перебор — for (const TSharedRef<FRigVMFilterTag>& Filter : CurrentFilters)
102   Вызывает SavedFilterStates.Add(Filter->GetName(), Filter->IsActive())
105 Объявляет — FAssetPickerConfig AssetPickerConfig;
108 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UControlRigEditorAssetInterface::StaticClass()->GetClassPathName())
109 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UControlRigRuntimeAssetInterface::StaticClass()->GetClassPathName())
110 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
111 Записывает в AssetPickerConfig.InitialAssetViewType значение AssetViewType
112 Записывает в AssetPickerConfig.bAddFilterUI значение true
113 Записывает в AssetPickerConfig.bShowPathInColumnView значение true
114 Записывает в AssetPickerConfig.bShowTypeInColumnView значение true
115 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateSP(this, &SRigModuleAssetBrowser::OnShouldFilterOutAsset)
116 Записывает в AssetPickerConfig.DefaultFilterMenuExpansion значение EAssetTypeCategories::Blueprint
117 Записывает в AssetPickerConfig.OnGetAssetContextMenu значение FOnGetAssetContextMenu::CreateSP(this, &SRigModuleAssetBrowser::OnGetAssetContextMenu)
118 Вызывает AssetPickerConfig.GetCurrentSelectionDelegates.Add(&GetCurrentSelectionDelegate)
119 Записывает в AssetPickerConfig.bAllowNullSelection значение false
120 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение false
121 Записывает в AssetPickerConfig.bAllowDragging значение bAllowDragging
122 Если (bAllowDragging)
124   Вызывает AssetPickerConfig.OnAssetsDragged.BindSP(this, &SRigModuleAssetBrowser::OnAssetsDragged)
126 Записывает в AssetPickerConfig.bAllowRename значение false
127 Записывает в AssetPickerConfig.bForceShowPluginContent значение true
128 Записывает в AssetPickerConfig.bForceShowEngineContent значение true
129 Записывает в AssetPickerConfig.InitialThumbnailSize значение EThumbnailSize::Small
130 Записывает в AssetPickerConfig.OnGetCustomAssetToolTip значение FOnGetCustomAssetToolTip::CreateSP(this, &SRigModuleAssetBrowser::CreateCustomAssetToolTip)
133 Объявляет — UObject* DefaultControlRigBlueprint = UControlRigBlueprint::StaticClass()->GetDefaultObject();
134 Объявляет — FAssetRegistryTagsContextData Context(DefaultControlRigBlueprint, EAssetRegistryTagsCaller::Uncategorized);
135 Вызывает DefaultControlRigBlueprint->GetAssetRegistryTags(Context)
136 Перебор — for (TPair<FName, UObject::FAssetRegistryTag>& AssetRegistryTagPair : Context.Tags)
138   Вызывает AssetPickerConfig.HiddenColumnNames.Add(AssetRegistryTagPair.Value.Name.ToString())
142 Вызывает AssetPickerConfig.HiddenColumnNames.Add(TEXT("Class"))
143 Вызывает AssetPickerConfig.HiddenColumnNames.Add(TEXT("Has Virtualized Data"))
146 Записывает в AssetPickerConfig.OnAssetDoubleClicked значение FOnAssetDoubleClicked::CreateSP(this, &SRigModuleAssetBrowser::OnAssetDoubleClicked)
148 Объявляет — TSharedRef<FFrontendFilterCategory> ControlRigFilterCategory = MakeShared<FFrontendFilterCategory>(LOCTEXT("ControlRigFilterCategoryName", "Control Rig Tags"), LOCTEXT("ControlRigFilterCategoryToolTip", "Filter ControlRigs by variant tags specified in ControlRig Blueprint class settings"));
149 Объявляет — const URigVMProjectSettings* Settings = GetDefault<URigVMProjectSettings>(URigVMProjectSettings::StaticClass());
150 Объявляет — TArray<FRigVMTag> AvailableTags = Settings->VariantTags;
152 Объявляет — TArray<TSharedRef<FRigVMFilterTag>> Filters;
153 Перебор — for (const FRigVMTag& CurTag : AvailableTags)
155   Если (CurTag.bShowInUserInterface)
157     Вызывает Filters.Add(MakeShared<FRigVMFilterTag>(ControlRigFilterCategory, CurTag))
158     Вызывает AssetPickerConfig.ExtraFrontendFilters.Add(Filters.Last())
162 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
163 Вызывает AssetBrowserBox->SetContent(ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig))
166 Вызывает CurrentFilters.Empty()
167 Перебор — for (TSharedRef<FRigVMFilterTag> Filter : Filters)
169   Вызывает CurrentFilters.Add(Filter)
172   Объявляет — const bool* SavedState = SavedFilterStates.Find(Filter->GetName());
173   Если (SavedState != nullptr)
176     Вызывает Filter->SetActive(*SavedState)
178   Иначе
181     Вызывает Filter->SetActive(Filter->ShouldBeMarkedAsInvalid())
```

<a id="sym-49624"></a>

## SRigModuleAssetBrowser::OnKeyDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 186 · function

```
FReply SRigModuleAssetBrowser::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 186–193

```
188 Если (CommandList && CommandList->ProcessCommandBindings(InKeyEvent))
190   Возвращает FReply::Handled()
192 Возвращает SBox::OnKeyDown(InGeometry, InKeyEvent)
```

<a id="sym-49625"></a>

## SRigModuleAssetBrowser::ExecuteFindInContentBrowserAction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 195 · function

```
void SRigModuleAssetBrowser::ExecuteFindInContentBrowserAction()
```

AST · строки 195–205

```
197 Если (!GetCurrentSelectionDelegate.IsBound())
199   Завершает вызов без значения
202 Объявляет — const TArray<FAssetData> SelectedAssets = GetCurrentSelectionDelegate.Execute();
203 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
204 Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(SelectedAssets)
```

<a id="sym-49626"></a>

## SRigModuleAssetBrowser::CanExecuteFindInContentBrowserAction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 207 · function

```
bool SRigModuleAssetBrowser::CanExecuteFindInContentBrowserAction()
```

AST · строки 207–210

```
209 Возвращает GetCurrentSelectionDelegate.IsBound() && !GetCurrentSelectionDelegate.Execute().IsEmpty()
```

<a id="sym-49627"></a>

## SRigModuleAssetBrowser::OnGetAssetContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 212 · function

```
TSharedPtr<SWidget> SRigModuleAssetBrowser::OnGetAssetContextMenu(const TArray<FAssetData> & SelectedAssets) const
```

AST · строки 212–229

```
214 Если (SelectedAssets.IsEmpty())
216   Возвращает nullptr
219 Объявляет — FMenuBuilder MenuBuilder(true, CommandList);
220 Вызывает MenuBuilder.BeginSection(TEXT("Asset"), LOCTEXT("AssetSectionLabel", "Asset"))
222 Объявляет — const TSharedPtr<FUICommandInfo> FindInContentBrowserCommand = FGlobalEditorCommonCommands::Get().FindInContentBrowser;
223 Вызывает checkf(FindInContentBrowserCommand.IsValid(), TEXT("FGlobalEditorCommonCommands::FindInContentBrowser command not found!"))
224 Вызывает MenuBuilder.AddMenuEntry(FindInContentBrowserCommand)
226 Вызывает MenuBuilder.EndSection()
228 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-49628"></a>

## SRigModuleAssetBrowser::OnShouldFilterOutAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 231 · function

```
bool SRigModuleAssetBrowser::OnShouldFilterOutAsset(const struct FAssetData & AssetData)
```

AST · строки 231–236

```
235 Возвращает !IsRigModuleAsset(AssetData)
```

<a id="sym-49629"></a>

## SRigModuleAssetBrowser::OnAssetDoubleClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 238 · function

```
void SRigModuleAssetBrowser::OnAssetDoubleClicked(const FAssetData & AssetData)
```

AST · строки 238–244

```
240 Если (UAssetEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
242   Вызывает EditorSubsystem->OpenEditorForAsset(AssetData.ToSoftObjectPath())
```

<a id="sym-49630"></a>

## SRigModuleAssetBrowser::OnAssetsDragged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 246 · function

```
void SRigModuleAssetBrowser::OnAssetsDragged(const TArray<FAssetData> & Assets)
```

AST · строки 246–259

```
250 Вызывает GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateLambda( [WeakThis = AsWeak(), this]() { if (WeakThis.IsValid()) { constexpr bool bForceShowSchematicViewport = true; ShowSchematicViewportOverride.OverrideDuringDragDrop(bForceShowSchematicViewport); } }))
```

<a id="sym-49631"></a>

## SRigModuleAssetBrowser::OnAssetsDragged::__anon05bdf1e00202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 252 · function

```
SRigModuleAssetBrowser::OnAssetsDragged::__anon05bdf1e00202()
```

Лямбда AST · строки 252–258

```
251 Захват лямбды — [WeakThis = AsWeak(), this]
253 Если (WeakThis.IsValid())
255   Объявляет — constexpr bool bForceShowSchematicViewport = true;
256   Вызывает ShowSchematicViewportOverride.OverrideDuringDragDrop(bForceShowSchematicViewport)
```

<a id="sym-49632"></a>

## SRigModuleAssetBrowser::CreateCustomAssetToolTip

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 261 · function

```
TSharedRef<SToolTip> SRigModuleAssetBrowser::CreateCustomAssetToolTip(FAssetData & AssetData)
```

AST · строки 261–464

```
263 Если (UE::Editor::ContentBrowser::IsNewStyleEnabled())
265   Возвращает CreateCustomAssetToolTipNewStyle(AssetData)
269 Объявляет — TArray<UObject::FAssetRegistryTag> Tags;
270 Объявляет — UClass* AssetClass = FindObject<UClass>(AssetData.AssetClassPath);
271 Вызывает check(AssetClass)
272 Объявляет — UObject* DefaultObject = AssetClass->GetDefaultObject();
273 Объявляет — FAssetRegistryTagsContextData TagsContext(DefaultObject, EAssetRegistryTagsCaller::Uncategorized);
274 Вызывает DefaultObject->GetAssetRegistryTags(TagsContext)
276 Объявляет — TArray<FName> TagsToShow;
277 Объявляет — static const FName ModulePath(TEXT("Path"));
278 Объявляет — static const FName ModuleSettings(TEXT("RigModuleSettings"));
279 Перебор — for (const TPair<FName, UObject::FAssetRegistryTag>& TagPair : TagsContext.Tags)
281   Если (TagPair.Key == ModulePath || TagPair.Key == ModuleSettings)
284     Вызывает TagsToShow.Add(TagPair.Key)
288 Объявляет — TMap<FName, FText> TagsAndValuesToShow;
291 Объявляет — TSharedRef<SVerticalBox> DescriptionBox = SNew(SVerticalBox);
293 Объявляет — static const FName AssetVariantPropertyName = TEXT("AssetVariant");
294 Объявляет — const FProperty* AssetVariantProperty = CastField<FProperty>(AssetData.GetClass()->FindPropertyByName(AssetVariantPropertyName));
295 Объявляет — const FString VariantStr = AssetData.GetTagValueRef<FString>(AssetVariantPropertyName);
296 Если (!VariantStr.IsEmpty())
298   Объявляет — FRigVMVariant AssetVariant;
299   Вызывает AssetVariantProperty->ImportText_Direct(*VariantStr, &AssetVariant, nullptr, EPropertyPortFlags::PPF_None)
301   Если (!AssetVariant.Tags.IsEmpty())
303     Операция — DescriptionBox->AddSlot() .AutoHeight() .Padding(0,0,5,0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("AssetBrowser_RigVMTagsLabel", "Tags :")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4, 0, 0, 0) [ SNew(SRigVMVariantTagWidget) .Visibility(EVisibility::Visible) .CanAddTags(false) .EnableContextMenu(false) .EnableTick(false) .Orientation(EOrientation::Orient_Horizontal) .OnGetTags_Lambda([AssetVariant]() { return AssetVariant.Tags; }) ] ]
336 Перебор — for(TPair<FName, FAssetTagValueRef> TagPair : AssetData.TagsAndValues)
338   Если (TagsToShow.Contains(TagPair.Key))
341     Объявляет — FName DisplayName;
342     Если (FProperty* Field = FindFProperty<FProperty>(AssetClass, TagPair.Key))
344       Записывает в DisplayName значение *Field->GetDisplayNameText().ToString()
346     Иначе
348       Записывает в DisplayName значение TagPair.Key
351     Если (TagPair.Key == ModuleSettings)
353       Объявляет — FRigModuleSettings Settings;
354       Объявляет — FRigVMPinDefaultValueImportErrorContext ErrorPipe;
355       Вызывает FRigModuleSettings::StaticStruct()->ImportText(*TagPair.Value.GetValue(), &Settings, nullptr, PPF_None, &ErrorPipe, FString())
356       Если (ErrorPipe.NumErrors == 0)
358         Вызывает TagsAndValuesToShow.Add(TEXT("Default Name"), FText::FromString(Settings.Identifier.Name))
359         Вызывает TagsAndValuesToShow.Add(TEXT("Category"), FText::FromString(Settings.Category))
360         Вызывает TagsAndValuesToShow.Add(TEXT("Keywords"), FText::FromString(Settings.Keywords))
361         Вызывает TagsAndValuesToShow.Add(TEXT("Description"), FText::FromString(Settings.Description))
364     Иначе
366       Вызывает TagsAndValuesToShow.Add(DisplayName, TagPair.Value.AsText())
371 Перебор — for (const TPair<FName, FText>& TagPair : TagsAndValuesToShow)
373   Операция — DescriptionBox->AddSlot() .AutoHeight() .Padding(0,0,5,0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("AssetTagKey", "{0}: "), FText::FromName(TagPair.Key))) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(TagPair.Value) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
396 Операция — DescriptionBox->AddSlot() .AutoHeight() .Padding(0,0,5,0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("AssetBrowser_FolderPathLabel", "Folder :")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::FromName(AssetData.PackagePath)) .ColorAndOpacity(FSlateColor::UseForeground()) .WrapTextAt(300.f) ] ]
419 Объявляет — TSharedPtr<SHorizontalBox> ContentBox = nullptr;
420 Объявляет — TSharedRef<SToolTip> ToolTipWidget = SNew(SToolTip) .TextMargin(1.f) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ToolTipBorder")) [ SNew(SBorder) .Padding(6.f) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.NonContentBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0,0,0,4) [ SNew(SBorder) .Padding(6.f) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ContentBorder")) [ SNew(SBox) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(FText::FromName(AssetData.AssetName)) .Font(FAppStyle::GetFontStyle("ContentBrowser.TileViewTooltip.NameFont")) ] ] ] + SVerticalBox::Slot() [ SAssignNew(ContentBox, SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .Padding(6.f) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ContentBorder")) [ DescriptionBox ] ] ] ] ];
463 Возвращает ToolTipWidget
```

<a id="sym-49633"></a>

## SRigModuleAssetBrowser::CreateCustomAssetToolTip::__anon05bdf1e00302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 330 · function

```
SRigModuleAssetBrowser::CreateCustomAssetToolTip::__anon05bdf1e00302()
```

Лямбда AST · строки 330–330

```
330 Захват лямбды — [AssetVariant]
330 Возвращает AssetVariant.Tags
```

<a id="sym-49634"></a>

## SRigModuleAssetBrowser::CreateCustomAssetToolTipNewStyle

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 466 · function

```
TSharedRef<SToolTip> SRigModuleAssetBrowser::CreateCustomAssetToolTipNewStyle(FAssetData & AssetData)
```

AST · строки 466–713

```
469 Объявляет — TArray<UObject::FAssetRegistryTag> Tags;
470 Объявляет — UClass* AssetClass = FindObject<UClass>(AssetData.AssetClassPath);
471 Вызывает check(AssetClass)
472 Объявляет — UObject* DefaultObject = AssetClass->GetDefaultObject();
473 Объявляет — FAssetRegistryTagsContextData TagsContext(DefaultObject, EAssetRegistryTagsCaller::Uncategorized);
474 Вызывает DefaultObject->GetAssetRegistryTags(TagsContext)
476 Объявляет — TArray<FName> TagsToShow;
477 Объявляет — static const FName ModulePath(TEXT("Path"));
478 Объявляет — static const FName ModuleSettings(TEXT("RigModuleSettings"));
479 Перебор — for (const TPair<FName, UObject::FAssetRegistryTag>& TagPair : TagsContext.Tags)
481   Если (TagPair.Key == ModulePath || TagPair.Key == ModuleSettings)
484     Вызывает TagsToShow.Add(TagPair.Key)
488 Объявляет — TSharedRef<SVerticalBox> OverallTooltipVBox = SNew(SVerticalBox);
492 Объявляет — const FSlateBrush* ClassIcon = FAppStyle::GetDefaultBrush();
493 Объявляет — TOptional<FLinearColor> Color;
494 Если (const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(AssetData.GetClass()))
496   Записывает в ClassIcon значение AssetDefinition->GetIconBrush(AssetData, AssetData.AssetClassPath.GetAssetName())
497   Записывает в Color значение AssetDefinition->GetAssetColor()
500 Если (ClassIcon == nullptr || ClassIcon == FAppStyle::GetDefaultBrush())
502   Записывает в ClassIcon значение FSlateIconFinder::FindIconForClass(AssetData.GetClass()).GetIcon()
505 Объявляет — FText ClassNameText = LOCTEXT("ClassNameText", "Not Found");
506 Если (AssetClass != NULL)
508   Записывает в ClassNameText значение AssetClass->GetDisplayNameText()
510 Иначе
510   Если (!AssetData.AssetClassPath.IsNull())
512     Записывает в ClassNameText значение FText::FromString(AssetData.AssetClassPath.ToString())
515 Объявляет — const FText NameText = FText::FromString(AssetData.AssetName.ToString());
518 Операция — OverallTooltipVBox->AddSlot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.f, 0.f, 0.f, 6.f) .AutoHeight() [ SNew(STextBlock) .Text(NameText) .ColorAndOpacity(FStyleColors::White) ] + SVerticalBox::Slot() .Padding(0.f, 0.f, 0.f, 6.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) [ SNew(SImage) .Image(ClassIcon) .ColorAndOpacity_Lambda([Color] () { return Color.IsSet() ? Color.GetValue() : FStyleColors::White;}) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(ClassNameText) ] ] ]
564 Операция — OverallTooltipVBox->AddSlot() .Padding(0.f,0.f, 0.f, 6.f) .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(1.f) .ColorAndOpacity(COLOR("#484848FF")) .SeparatorImage(FAppStyle::Get().GetBrush("WhiteBrush")) ]
576 Объявляет — TMap<FName, FText> TagsAndValuesToShow;
578 Объявляет — static const FName AssetVariantPropertyName = TEXT("AssetVariant");
579 Объявляет — const FProperty* AssetVariantProperty = CastField<FProperty>(AssetData.GetClass()->FindPropertyByName(AssetVariantPropertyName));
580 Объявляет — const FString VariantStr = AssetData.GetTagValueRef<FString>(AssetVariantPropertyName);
581 Если (!VariantStr.IsEmpty())
583   Объявляет — FRigVMVariant AssetVariant;
584   Вызывает AssetVariantProperty->ImportText_Direct(*VariantStr, &AssetVariant, nullptr, EPropertyPortFlags::PPF_None)
586   Если (!AssetVariant.Tags.IsEmpty())
588     Операция — OverallTooltipVBox->AddSlot() .AutoHeight() .Padding(0,0,5,0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("AssetBrowser_RigVMTagsLabel_NewStyle", "Tags :")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4, 0, 0, 0) [ SNew(SRigVMVariantTagWidget) .CapsuleTagBorder(FRigVMEditorStyle::Get().GetBrush("RigVM.TagCapsuleDark")) .Visibility(EVisibility::Visible) .CanAddTags(false) .EnableContextMenu(false) .EnableTick(false) .Orientation(EOrientation::Orient_Horizontal) .OnGetTags_Lambda([AssetVariant]() { return AssetVariant.Tags; }) ] ]
622 Перебор — for(TPair<FName, FAssetTagValueRef> TagPair : AssetData.TagsAndValues)
624   Если (TagsToShow.Contains(TagPair.Key))
627     Объявляет — FName DisplayName;
628     Если (FProperty* Field = FindFProperty<FProperty>(AssetClass, TagPair.Key))
630       Записывает в DisplayName значение *Field->GetDisplayNameText().ToString()
632     Иначе
634       Записывает в DisplayName значение TagPair.Key
637     Если (TagPair.Key == ModuleSettings)
639       Объявляет — FRigModuleSettings Settings;
640       Объявляет — FRigVMPinDefaultValueImportErrorContext ErrorPipe;
641       Вызывает FRigModuleSettings::StaticStruct()->ImportText(*TagPair.Value.GetValue(), &Settings, nullptr, PPF_None, &ErrorPipe, FString())
642       Если (ErrorPipe.NumErrors == 0)
644         Вызывает TagsAndValuesToShow.Add(TEXT("Default Name"), FText::FromString(Settings.Identifier.Name))
645         Вызывает TagsAndValuesToShow.Add(TEXT("Category"), FText::FromString(Settings.Category))
646         Вызывает TagsAndValuesToShow.Add(TEXT("Keywords"), FText::FromString(Settings.Keywords))
647         Вызывает TagsAndValuesToShow.Add(TEXT("Description"), FText::FromString(Settings.Description))
650     Иначе
652       Вызывает TagsAndValuesToShow.Add(DisplayName, TagPair.Value.AsText())
657 Перебор — for (const TPair<FName, FText>& TagPair : TagsAndValuesToShow)
659   Операция — OverallTooltipVBox->AddSlot() .AutoHeight() .Padding(0,0,5,0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::Format(LOCTEXT("AssetTagKey_NewStyle", "{0}: "), FText::FromName(TagPair.Key))) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(TagPair.Value) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
682 Операция — OverallTooltipVBox->AddSlot() .AutoHeight() .Padding(0,0,5,0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("AssetBrowser_FolderPathLabel_NewStyle", "Folder :")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::FromName(AssetData.PackagePath)) .ColorAndOpacity(FSlateColor::UseForeground()) .WrapTextAt(300.f) ] ]
705 Объявляет — TSharedRef<SToolTip> ToolTipWidget = SNew(SToolTip) .TextMargin(FMargin(12.f, 8.f, 12.f, 8.f)) .BorderImage(FAppStyle::GetBrush("AssetThumbnail.Tooltip.Border")) [ OverallTooltipVBox ];
712 Возвращает ToolTipWidget
```

<a id="sym-49635"></a>

## SRigModuleAssetBrowser::CreateCustomAssetToolTipNewStyle::__anon05bdf1e00402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 548 · function

```
SRigModuleAssetBrowser::CreateCustomAssetToolTipNewStyle::__anon05bdf1e00402()
```

Лямбда AST · строки 548–548

```
548 Захват лямбды — [Color]
548 Возвращает Color.IsSet() ? Color.GetValue() : FStyleColors::White
```

<a id="sym-49636"></a>

## SRigModuleAssetBrowser::CreateCustomAssetToolTipNewStyle::__anon05bdf1e00502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 616 · function

```
SRigModuleAssetBrowser::CreateCustomAssetToolTipNewStyle::__anon05bdf1e00502()
```

Лямбда AST · строки 616–616

```
616 Захват лямбды — [AssetVariant]
616 Возвращает AssetVariant.Tags
```

<a id="sym-49637"></a>

## SRigModuleAssetBrowser::GetSelectedAssets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 715 · function

```
TArray<FAssetData> SRigModuleAssetBrowser::GetSelectedAssets() const
```

AST · строки 715–722

```
717 Если (GetCurrentSelectionDelegate.IsBound())
719   Возвращает GetCurrentSelectionDelegate.Execute()
721 Возвращает TArray<FAssetData>()
```

<a id="sym-49638"></a>

## SRigModuleAssetBrowser::RequestDeferredRefresh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 724 · function

```
void SRigModuleAssetBrowser::RequestDeferredRefresh()
```

AST · строки 724–733

```
728 Вызывает GEditor->GetTimerManager()->SetTimer( DeferredRefreshHandle, // Reusing handle cancels previous timer FTimerDelegate::CreateSP(this, &SRigModuleAssetBrowser::RefreshView), 0.1f, false)
```

<a id="sym-49639"></a>

## SRigModuleAssetBrowser::OnAssetAdded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 735 · function

```
void SRigModuleAssetBrowser::OnAssetAdded(const FAssetData & AssetData)
```

AST · строки 735–743

```
738 Если (AssetData.GetClass()->ImplementsInterface(UControlRigRuntimeAssetInterface::StaticClass()) || AssetData.GetClass()->ImplementsInterface(UControlRigEditorAssetInterface::StaticClass()))
741   Вызывает RequestDeferredRefresh()
```

<a id="sym-49640"></a>

## SRigModuleAssetBrowser::OnAssetRemoved

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 745 · function

```
void SRigModuleAssetBrowser::OnAssetRemoved(const FAssetData & AssetData)
```

AST · строки 745–752

```
748 Если (IsRigModuleAsset(AssetData))
750   Вызывает RequestDeferredRefresh()
```

<a id="sym-49641"></a>

## SRigModuleAssetBrowser::OnAssetRenamed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 754 · function

```
void SRigModuleAssetBrowser::OnAssetRenamed(const FAssetData & AssetData,const FString & OldObjectPath)
```

AST · строки 754–761

```
757 Если (IsRigModuleAsset(AssetData))
759   Вызывает RequestDeferredRefresh()
```

<a id="sym-49642"></a>

## SRigModuleAssetBrowser::IsRigModuleAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.cpp, строка 763 · function

```
bool SRigModuleAssetBrowser::IsRigModuleAsset(const FAssetData & AssetData) const
```

AST · строки 763–787

```
765 Если (AssetData.GetClass() == nullptr)
767   Возвращает false
771 Если (!AssetData.GetClass()->ImplementsInterface(UControlRigRuntimeAssetInterface::StaticClass()) && !AssetData.GetClass()->ImplementsInterface(UControlRigEditorAssetInterface::StaticClass()))
774   Возвращает false
778 Объявляет — static const UEnum* ControlTypeEnum = StaticEnum<EControlRigType>();
779 Объявляет — const FString ControlRigTypeStr = AssetData.GetTagValueRef<FString>(TEXT("ControlRigType"));
780 Если (ControlRigTypeStr.IsEmpty())
782   Возвращает false
785 Объявляет — const EControlRigType ControlRigType = (EControlRigType)(ControlTypeEnum->GetValueByName(*ControlRigTypeStr));
786 Возвращает ControlRigType == EControlRigType::RigModule
```

<a id="sym-49643"></a>

## SRigModuleAssetBrowser::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.h, строка 27 · function

```
SRigModuleAssetBrowser::SLATE_BEGIN_ARGS(SRigModuleAssetBrowser)
```

AST · строки 27–29

```
28 Инициализирует — : _bAllowDragging(true), _AssetViewType(EAssetViewType::Tile)
29 Пустое тело функции.
```

<a id="sym-49644"></a>

## SRigModuleAssetBrowser::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.h, строка 30 · prototype

```
SRigModuleAssetBrowser::SLATE_ARGUMENT(bool,bAllowDragging)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-49645"></a>

## SRigModuleAssetBrowser::~SRigModuleAssetBrowser

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.h, строка 35 · prototype

```
SRigModuleAssetBrowser::~SRigModuleAssetBrowser()
```

[Разбор связанной реализации](symbols-0050.md#sym-49622)

<a id="sym-49646"></a>

## SRigModuleAssetBrowser::GetSelectedAssets

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.h, строка 37 · prototype

```
TArray<FAssetData> SRigModuleAssetBrowser::GetSelectedAssets() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49637)

<a id="sym-49647"></a>

## SRigModuleAssetBrowser::RefreshView

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.h, строка 40 · prototype

```
void SRigModuleAssetBrowser::RefreshView()
```

[Разбор связанной реализации](symbols-0050.md#sym-49623)

<a id="sym-49648"></a>

## SRigModuleAssetBrowser::OnKeyDown

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.h, строка 43 · prototype

```
FReply SRigModuleAssetBrowser::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0050.md#sym-49624)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-49649"></a>

## SRigModuleAssetBrowser::ExecuteFindInContentBrowserAction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.h, строка 46 · prototype

```
void SRigModuleAssetBrowser::ExecuteFindInContentBrowserAction()
```

[Разбор связанной реализации](symbols-0050.md#sym-49625)

<a id="sym-49650"></a>

## SRigModuleAssetBrowser::CanExecuteFindInContentBrowserAction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.h, строка 47 · prototype

```
bool SRigModuleAssetBrowser::CanExecuteFindInContentBrowserAction()
```

[Разбор связанной реализации](symbols-0050.md#sym-49626)

<a id="sym-49651"></a>

## SRigModuleAssetBrowser::OnShouldFilterOutAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.h, строка 49 · prototype

```
bool SRigModuleAssetBrowser::OnShouldFilterOutAsset(const struct FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0050.md#sym-49628)

<a id="sym-49652"></a>

## SRigModuleAssetBrowser::OnGetAssetContextMenu

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.h, строка 50 · prototype

```
TSharedPtr<SWidget> SRigModuleAssetBrowser::OnGetAssetContextMenu(const TArray<FAssetData> & SelectedAssets) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49627)

<a id="sym-49653"></a>

## SRigModuleAssetBrowser::OnAssetDoubleClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.h, строка 51 · prototype

```
void SRigModuleAssetBrowser::OnAssetDoubleClicked(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0050.md#sym-49629)

<a id="sym-49654"></a>

## SRigModuleAssetBrowser::OnAssetsDragged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.h, строка 54 · prototype

```
void SRigModuleAssetBrowser::OnAssetsDragged(const TArray<FAssetData> & Assets)
```

[Разбор связанной реализации](symbols-0050.md#sym-49630)

Комментарий исходника

```
Called when assets where dragged
```

<a id="sym-49655"></a>

## SRigModuleAssetBrowser::CreateCustomAssetToolTip

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.h, строка 56 · prototype

```
TSharedRef<SToolTip> SRigModuleAssetBrowser::CreateCustomAssetToolTip(FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0050.md#sym-49632)

<a id="sym-49656"></a>

## SRigModuleAssetBrowser::CreateCustomAssetToolTipNewStyle

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.h, строка 57 · prototype

```
TSharedRef<SToolTip> SRigModuleAssetBrowser::CreateCustomAssetToolTipNewStyle(FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0050.md#sym-49634)

<a id="sym-49657"></a>

## SRigModuleAssetBrowser::RequestDeferredRefresh

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.h, строка 61 · prototype

```
void SRigModuleAssetBrowser::RequestDeferredRefresh()
```

[Разбор связанной реализации](symbols-0050.md#sym-49638)

<a id="sym-49658"></a>

## SRigModuleAssetBrowser::OnAssetAdded

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.h, строка 62 · prototype

```
void SRigModuleAssetBrowser::OnAssetAdded(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0050.md#sym-49639)

<a id="sym-49659"></a>

## SRigModuleAssetBrowser::OnAssetRemoved

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.h, строка 63 · prototype

```
void SRigModuleAssetBrowser::OnAssetRemoved(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0050.md#sym-49640)

<a id="sym-49660"></a>

## SRigModuleAssetBrowser::OnAssetRenamed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.h, строка 64 · prototype

```
void SRigModuleAssetBrowser::OnAssetRenamed(const FAssetData & AssetData,const FString & OldObjectPath)
```

[Разбор связанной реализации](symbols-0050.md#sym-49641)

<a id="sym-49661"></a>

## SRigModuleAssetBrowser::IsRigModuleAsset

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Editor/SRigModuleAssetBrowser.h, строка 68 · prototype

```
bool SRigModuleAssetBrowser::IsRigModuleAsset(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49642)

Комментарий исходника

```
Check if asset is a rig module
```

<a id="sym-49662"></a>

## FControlRigGraphPanelPinFactory::CreatePin

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Graph/ControlRigGraphPanelPinFactory.cpp, строка 27 · function

```
TSharedPtr<SGraphPin> FControlRigGraphPanelPinFactory::CreatePin(UEdGraphPin * InPin) const
```

AST · строки 27–125

```
29 Если (InPin == nullptr)
31   Возвращает nullptr
35 Если (const UEdGraphNode* OwningNode = InPin->GetOwningNode())
37   Объявляет — const UControlRigGraph* EdGraph = Cast<UControlRigGraph>(OwningNode->GetGraph());
38   Если (!EdGraph)
40     Возвращает nullptr
44 Объявляет — TSharedPtr<SGraphPin> InternalResult = CreatePin_Internal(InPin);
45 Если (InternalResult.IsValid())
47   Возвращает InternalResult
50 Объявляет — TSharedPtr<SGraphPin> K2PinWidget = FNodeFactory::CreateK2PinWidget(InPin);
51 Если (K2PinWidget.IsValid())
53   Если (InPin->Direction == EEdGraphPinDirection::EGPD_Input)
57     Если (InPin->PinType.PinSubCategoryObject == StaticEnum<ERigElementType>())
59       Если (InPin->ParentPin)
61         Если (InPin->ParentPin->PinType.PinSubCategoryObject == FRigElementKey::StaticStruct())
63           Объявляет — TSharedPtr<SWidget> ValueWidget = K2PinWidget->GetValueWidget();
64           Если (ValueWidget.IsValid())
66             Если (TSharedPtr<SPinComboBox> EnumCombo = StaticCastSharedPtr<SPinComboBox>(ValueWidget))
68               Если (EnumCombo.IsValid())
70                 Вызывает EnumCombo->RemoveItemByIndex(StaticEnum<ERigElementType>()->GetIndexByValue((int64)ERigElementType::All))
78     Объявляет — const UEnum* RigControlTransformChannelEnum = StaticEnum<ERigControlTransformChannel>();
79     Если (InPin->PinType.PinSubCategoryObject == RigControlTransformChannelEnum)
81       Объявляет — TSharedPtr<SWidget> ValueWidget = K2PinWidget->GetValueWidget();
82       Если (ValueWidget.IsValid())
84         Если (TSharedPtr<SPinComboBox> EnumCombo = StaticCastSharedPtr<SPinComboBox>(ValueWidget))
86           Если (EnumCombo.IsValid())
88             Если (const UControlRigGraphNode* RigNode = Cast<UControlRigGraphNode>(InPin->GetOwningNode()))
90               Если (const URigVMPin* ModelPin = RigNode->GetModelPinFromPinPath(InPin->GetName()))
92                 Если (const URigVMUnitNode* UnitNode = Cast<URigVMUnitNode>(ModelPin->GetNode()))
94                   Если (UnitNode->GetScriptStruct() && UnitNode->GetScriptStruct()->IsChildOf(FRigUnit_HierarchyAddControlElement::StaticStruct()))
97                     Объявляет — const TSharedPtr<FStructOnScope> StructInstanceScope = UnitNode->ConstructStructInstance();
98                     Объявляет — const FRigUnit_HierarchyAddControlElement* StructInstance = (const FRigUnit_HierarchyAddControlElement*)StructInstanceScope->GetStructMemory();
101                     Если (const TArray<ERigControlTransformChannel>* VisibleChannels = FRigControlTransformChannelDetails::GetVisibleChannelsForControlType(StructInstance->GetControlTypeToSpawn()))
104                       Цикл — for(int32 Index = 0; Index < RigControlTransformChannelEnum->NumEnums(); Index++)
106                         Объявляет — const ERigControlTransformChannel Value = (ERigControlTransformChannel)RigControlTransformChannelEnum->GetValueByIndex(Index);
108                         Если (!VisibleChannels->Contains(Value))
110                           Вызывает EnumCombo->RemoveItemByIndex(Index)
124 Возвращает K2PinWidget
```

<a id="sym-49663"></a>

## FControlRigGraphPanelPinFactory::GetFactoryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Graph/ControlRigGraphPanelPinFactory.cpp, строка 127 · function

```
FName FControlRigGraphPanelPinFactory::GetFactoryName() const
```

AST · строки 127–130

```
129 Возвращает IControlRigEditorAssetInterface::ControlRigPanelNodeFactoryName
```

<a id="sym-49664"></a>

## FControlRigGraphPanelPinFactory::CreatePin_Internal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Graph/ControlRigGraphPanelPinFactory.cpp, строка 132 · function

```
TSharedPtr<SGraphPin> FControlRigGraphPanelPinFactory::CreatePin_Internal(UEdGraphPin * InPin) const
```

AST · строки 132–627

```
134 Объявляет — TSharedPtr<SGraphPin> SuperResult = FRigVMEdGraphPanelPinFactory::CreatePin_Internal(InPin);
135 Если (SuperResult.IsValid())
137   Возвращает SuperResult
140 Если (InPin)
142   Если (const UEdGraphNode* OwningNode = InPin->GetOwningNode())
145     Если (const URigVMEdGraph* EdGraph = Cast<URigVMEdGraph>(OwningNode->GetGraph()))
147       Если ((Cast<UControlRigGraph>(EdGraph) == nullptr) && !EdGraph->IsPreviewGraph())
150         Возвращает nullptr
155   Если (UControlRigGraphNode* RigNode = Cast<UControlRigGraphNode>(InPin->GetOwningNode()))
157     Объявляет — UControlRigGraph* RigGraph = Cast<UControlRigGraph>(RigNode->GetGraph());
159     Если (URigVMPin* ModelPin = RigNode->GetModelPinFromPinPath(InPin->GetName()))
161       Если (ModelPin->GetDirection() != ERigVMPinDirection::Input && ModelPin->GetDirection() != ERigVMPinDirection::IO && ModelPin->GetDirection() != ERigVMPinDirection::Visible)
165         Возвращает nullptr
168       Объявляет — FName CustomWidgetName = ModelPin->GetCustomWidgetName();
169       Если (CustomWidgetName == TEXT("BoneName"))
171         Возвращает SNew(SRigVMGraphPinNameList, InPin) .ModelPin(ModelPin) .OnGetNameFromSelection_UObject(RigGraph, &UControlRigGraph::GetSelectedElementsNameList) .OnGetNameListContent_UObject(RigGraph, &UControlRigGraph::GetBoneNameList) .OnGetSelectedClicked_UObject(RigGraph, &UControlRigGraph::HandleGetSelectedClicked) .OnBrowseClicked_UObject(RigGraph, &UControlRigGraph::HandleBrowseClicked)
178       Иначе
178         Если (CustomWidgetName == TEXT("ControlName"))
180           Возвращает SNew(SRigVMGraphPinNameList, InPin) .ModelPin(ModelPin) .OnGetNameFromSelection_UObject(RigGraph, &UControlRigGraph::GetSelectedElementsNameList) .OnGetNameListContent_UObject(RigGraph, &UControlRigGraph::GetControlNameListWithoutAnimationChannels) .OnGetNameListContentForValidation_UObject(RigGraph, &UControlRigGraph::GetControlNameList) .OnGetSelectedClicked_UObject(RigGraph, &UControlRigGraph::HandleGetSelectedClicked) .OnBrowseClicked_UObject(RigGraph, &UControlRigGraph::HandleBrowseClicked)
188         Иначе
188           Если (CustomWidgetName == TEXT("SpaceName") || CustomWidgetName == TEXT("NullName"))
190             Возвращает SNew(SRigVMGraphPinNameList, InPin) .ModelPin(ModelPin) .OnGetNameFromSelection_UObject(RigGraph, &UControlRigGraph::GetSelectedElementsNameList) .OnGetNameListContent_UObject(RigGraph, &UControlRigGraph::GetNullNameList) .OnGetSelectedClicked_UObject(RigGraph, &UControlRigGraph::HandleGetSelectedClicked) .OnBrowseClicked_UObject(RigGraph, &UControlRigGraph::HandleBrowseClicked)
197           Иначе
197             Если (CustomWidgetName == TEXT("CurveName"))
199               Возвращает SNew(SRigVMGraphPinNameList, InPin) .ModelPin(ModelPin) .OnGetNameFromSelection_UObject(RigGraph, &UControlRigGraph::GetSelectedElementsNameList) .OnGetNameListContent_UObject(RigGraph, &UControlRigGraph::GetCurveNameList)
204             Иначе
204               Если (CustomWidgetName == TEXT("ElementName"))
206                 Возвращает SNew(SRigVMGraphPinNameList, InPin) .ModelPin(ModelPin) .OnGetNameFromSelection_UObject(RigGraph, &UControlRigGraph::GetSelectedElementsNameList) .OnGetNameListContent_UObject(RigGraph, &UControlRigGraph::GetElementNameList) .OnGetSelectedClicked_UObject(RigGraph, &UControlRigGraph::HandleGetSelectedClicked) .OnBrowseClicked_UObject(RigGraph, &UControlRigGraph::HandleBrowseClicked)
213               Иначе
213                 Если (CustomWidgetName == TEXT("ConnectorName"))
215                   Возвращает SNew(SRigVMGraphPinNameList, InPin) .ModelPin(ModelPin) .OnGetNameFromSelection_UObject(RigGraph, &UControlRigGraph::GetSelectedElementsNameList) .OnGetNameListContent_UObject(RigGraph, &UControlRigGraph::GetConnectorNameList) .OnGetSelectedClicked_UObject(RigGraph, &UControlRigGraph::HandleGetSelectedClicked) .OnBrowseClicked_UObject(RigGraph, &UControlRigGraph::HandleBrowseClicked)
222                 Иначе
222                   Если (CustomWidgetName == TEXT("DrawingName"))
224                     Возвращает SNew(SRigVMGraphPinNameList, InPin) .ModelPin(ModelPin) .OnGetNameFromSelection_UObject(RigGraph, &UControlRigGraph::GetSelectedElementsNameList) .OnGetNameListContent_UObject(RigGraph, &UControlRigGraph::GetDrawingNameList)
229                   Иначе
229                     Если (CustomWidgetName == TEXT("ShapeName"))
231                       Возвращает SNew(SRigVMGraphPinNameList, InPin) .ModelPin(ModelPin) .OnGetNameListContent_UObject(RigGraph, &UControlRigGraph::GetShapeNameList)
235                     Иначе
235                       Если (CustomWidgetName == TEXT("ComponentName"))
237                         Операция — struct FCachedComponentNames { int32 TopologyVersion; TSharedPtr<TArray<TSharedPtr<FRigVMStringWithTag>>> Names; FCachedComponentNames() : TopologyVersion(INDEX_NONE) {} }
247                         Возвращает SNew(SRigVMGraphPinNameList, InPin) .ModelPin(ModelPin) .OnGetNameListContent_Lambda([RigGraph](const URigVMPin* InPin) { if (FControlRigAssetInterfacePtr Asset = IControlRigEditorAssetInterface::GetInterfaceOuter(RigGraph)) { FRigElementKey ElementKey; // find the pin that holds the element if(const URigVMPin* ParentPin = InPin->GetParentPin()) { if(const URigVMPin* ElementPin = ParentPin->FindSubPin(GET_MEMBER_NAME_STRING_CHECKED(FRigComponentKey, ElementKey))) { if(ElementPin->GetCPPType() == RigVMTypeUtils::GetUniqueStructTypeName(FRigElementKey::StaticStruct())) { const FString DefaultValue = ElementPin->GetDefaultValue(); if(!DefaultValue.IsEmpty()) { FRigElementKey::StaticStruct()->ImportText(*DefaultValue, &ElementKey, nullptr, EPropertyPortFlags::PPF_None, nullptr, FRigElementKey::StaticStruct()->GetName(), true); } } } } const URigHierarchy* Hierarchy = Asset->GetHierarchy(); if (UControlRig* ControlRig = Cast<UControlRig>(Asset->GetObjectBeingDebugged())) { Hierarchy = ControlRig->GetHierarchy(); } if(Hierarchy->Find(ElementKey) == nullptr) { ElementKey.Reset(); } const FString MapHash = ElementKey.IsValid() ? Asset.GetObject()->GetPathName() + TEXT("|") + ElementKey.ToString() : FName(NAME_None).ToString(); static TMap<FString, FCachedComponentNames> ComponentNameLists; FCachedComponentNames& ComponentNames = ComponentNameLists.FindOrAdd(MapHash); bool bRefreshList = !ComponentNames.Names.IsValid(); if(!bRefreshList) { const int32 TopologyVersion = Hierarchy->GetTopologyVersion(); if(ComponentNames.TopologyVersion != TopologyVersion) { bRefreshList = true; ComponentNames.TopologyVersion = TopologyVersion; } } if(bRefreshList) { if(!ComponentNames.Names.IsValid()) { ComponentNames.Names = MakeShareable(new TArray<TSharedPtr<FRigVMStringWithTag>>()); } ComponentNames.Names->Reset(); ComponentNames.Names->Add(MakeShareable(new FRigVMStringWithTag(FName(NAME_None).ToString()))); if(const FRigBaseElement* Element = Hierarchy->Find<FRigBaseElement>(ElementKey)) { TArray<FRigComponentKey> ComponentKeys = Element->GetComponentKeys(); ComponentKeys.Sort(); for(const FRigComponentKey& ComponentKey : ComponentKeys) { ComponentNames.Names->Add(MakeShareable(new FRigVMStringWithTag(ComponentKey.Name.ToString()))); } } } return ComponentNames.Names.Get(); } static TArray<TSharedPtr<FRigVMStringWithTag>> EmptyNameList; return &EmptyNameList; }) .OnGetSelectedClicked_UObject(RigGraph, &UControlRigGraph::HandleGetSelectedClicked) .OnBrowseClicked_UObject(RigGraph, &UControlRigGraph::HandleBrowseClicked)
329                       Иначе
329                         Если (CustomWidgetName == TEXT("AnimationChannelName"))
331                           Операция — struct FCachedAnimationChannelNames { int32 TopologyVersion; TSharedPtr<TArray<TSharedPtr<FRigVMStringWithTag>>> Names; FCachedAnimationChannelNames() : TopologyVersion(INDEX_NONE) {} }
341                           Возвращает SNew(SRigVMGraphPinNameList, InPin) .ModelPin(ModelPin) .OnGetNameListContent_Lambda([RigGraph](const URigVMPin* InPin) { if (FControlRigAssetInterfacePtr Asset = IControlRigEditorAssetInterface::GetInterfaceOuter(RigGraph)) { FRigElementKey ControlKey; // find the pin that holds the control for(URigVMPin* Pin : InPin->GetRootPin()->GetNode()->GetPins()) { if(Pin->GetCPPType() == RigVMTypeUtils::FNameType && Pin->GetCustomWidgetName() == TEXT("ControlName")) { const FString DefaultValue = Pin->GetDefaultValue(); const FName ControlName = DefaultValue.IsEmpty() ? FName(NAME_None) : FName(*DefaultValue); ControlKey = FRigElementKey(ControlName, ERigElementType::Control); break; } if(Pin->GetCPPType() == RigVMTypeUtils::GetUniqueStructTypeName(FRigElementKey::StaticStruct())) { const FString DefaultValue = Pin->GetDefaultValue(); if(!DefaultValue.IsEmpty()) { FRigElementKey::StaticStruct()->ImportText(*DefaultValue, &ControlKey, nullptr, EPropertyPortFlags::PPF_None, nullptr, FRigElementKey::StaticStruct()->GetName(), true); } break; } } const URigHierarchy* Hierarchy = Asset->GetHierarchy(); if (UControlRig* ControlRig = Cast<UControlRig>(Asset->GetObjectBeingDebugged())) { Hierarchy = ControlRig->GetHierarchy(); } if(Hierarchy->Find<FRigControlElement>(ControlKey) == nullptr) { ControlKey.Reset(); } const FString MapHash = ControlKey.IsValid() ? Asset.GetObject()->GetPathName() + TEXT("|") + ControlKey.Name.ToString() : FName(NAME_None).ToString(); static TMap<FString, FCachedAnimationChannelNames> ChannelNameLists; FCachedAnimationChannelNames& ChannelNames = ChannelNameLists.FindOrAdd(MapHash); bool bRefreshList = !ChannelNames.Names.IsValid(); if(!bRefreshList) { const int32 TopologyVersion = Hierarchy->GetTopologyVersion(); if(ChannelNames.TopologyVersion != TopologyVersion) { bRefreshList = true; ChannelNames.TopologyVersion = TopologyVersion; } } if(bRefreshList) { if(!ChannelNames.Names.IsValid()) { ChannelNames.Names = MakeShareable(new TArray<TSharedPtr<FRigVMStringWithTag>>()); } ChannelNames.Names->Reset(); ChannelNames.Names->Add(MakeShareable(new FRigVMStringWithTag(FName(NAME_None).ToString()))); if(const FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(ControlKey)) { for(const FRigBaseElement* Child : Hierarchy->GetChildren(ControlElement)) { if(const FRigControlElement* ChildControl = Cast<FRigControlElement>(Child)) { if(ChildControl->IsAnimationChannel()) { ChannelNames.Names->Add(MakeShareable(new FRigVMStringWithTag(ChildControl->GetDisplayName().ToString()))); } } } } } return ChannelNames.Names.Get(); } static TArray<TSharedPtr<FRigVMStringWithTag>> EmptyNameList; return &EmptyNameList; }) .OnGetSelectedClicked_UObject(RigGraph, &UControlRigGraph::HandleGetSelectedClicked) .OnBrowseClicked_UObject(RigGraph, &UControlRigGraph::HandleBrowseClicked)
433                         Иначе
433                           Если (CustomWidgetName == TEXT("MetadataName"))
435                             Операция — struct FCachedMetadataNames { int32 MetadataVersion; TSharedPtr<TArray<TSharedPtr<FRigVMStringWithTag>>> Names; FCachedMetadataNames() : MetadataVersion(INDEX_NONE) {} }
445                             Возвращает SNew(SRigVMGraphPinNameList, InPin) .ModelPin(ModelPin) .SearchHintText(NSLOCTEXT("FControlRigGraphPanelPinFactory", "MetadataName", "Metadata Name")) .AllowUserProvidedText(true) .EnableNameListCache(false) .OnGetNameListContent_Lambda([RigGraph](const URigVMPin* InPin) { if (FControlRigAssetInterfacePtr Asset = IControlRigEditorAssetInterface::GetInterfaceOuter(RigGraph)) { if(UControlRig* ControlRig = Cast<UControlRig>(Asset->GetObjectBeingDebugged())) { const FString MapHash = Asset.GetObject()->GetPathName(); const int32 MetadataVersion = ControlRig->GetHierarchy()->GetMetadataVersion(); ERigMetaDataNameSpace NameSpace = ERigMetaDataNameSpace::None; if (const URigVMNode* ModelNode = InPin->GetNode()) { if(const URigVMPin* NameSpacePin = ModelNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HasMetadata, NameSpace))) { NameSpace = (ERigMetaDataNameSpace)StaticEnum<ERigMetaDataNameSpace>()->GetValueByNameString(NameSpacePin->GetDefaultValue()); } } const bool bUseShortNames = NameSpace != ERigMetaDataNameSpace::None; static TMap<FString, FCachedMetadataNames> MetadataNameLists; FCachedMetadataNames& MetadataNames = MetadataNameLists.FindOrAdd(MapHash); if(MetadataNames.MetadataVersion != MetadataVersion) { TArray<FName> Names; for(int32 ElementIndex=0; ElementIndex < ControlRig->GetHierarchy()->Num(); ElementIndex++) { const FRigBaseElement* OtherElement = ControlRig->GetHierarchy()->Get(ElementIndex); for(FName MetadataName: ControlRig->GetHierarchy()->GetMetadataNames(OtherElement->GetKey())) { Names.AddUnique(MetadataName); } } if(!MetadataNames.Names.IsValid()) { MetadataNames.Names = MakeShareable(new TArray<TSharedPtr<FRigVMStringWithTag>>()); } MetadataNames.Names->Reset(); for(const FName& Name : Names) { FString NameString = Name.ToString(); if(bUseShortNames) { int32 Index = INDEX_NONE; if(NameString.FindLastChar(FRigHierarchyModulePath::ModuleNameSuffixChar, Index)) { NameString.MidInline(Index + 1); } } MetadataNames.Names->Add(MakeShareable(new FRigVMStringWithTag(NameString))); } MetadataNames.Names->Sort([](const TSharedPtr<FRigVMStringWithTag>& A, const TSharedPtr<FRigVMStringWithTag>& B) { const FRigVMStringWithTag* StringA = A.Get(); const FRigVMStringWithTag* StringB = B.Get(); if(StringA && StringB) { return (*StringA) < (*StringB); } return false; }); MetadataNames.Names->Insert(MakeShareable(new FRigVMStringWithTag(FName(NAME_None).ToString())), 0); MetadataNames.MetadataVersion = MetadataVersion; } return MetadataNames.Names.Get(); } } static TArray<TSharedPtr<FRigVMStringWithTag>> EmptyNameList; return &EmptyNameList; })
527                           Иначе
527                             Если (CustomWidgetName == TEXT("MetadataTagName"))
529                               Операция — struct FCachedMetadataTagNames { int32 MetadataTagVersion; TSharedPtr<TArray<TSharedPtr<FRigVMStringWithTag>>> Names; FCachedMetadataTagNames() : MetadataTagVersion(INDEX_NONE) {} }
538                               Возвращает SNew(SRigVMGraphPinNameList, InPin) .ModelPin(ModelPin) .SearchHintText(NSLOCTEXT("FControlRigGraphPanelPinFactory", "TagName", "Tag Name")) .AllowUserProvidedText(true) .EnableNameListCache(false) .OnGetNameListContent_Lambda([RigGraph](const URigVMPin* InPin) { if (FControlRigAssetInterfacePtr Asset = IControlRigEditorAssetInterface::GetInterfaceOuter(RigGraph)) { if(UControlRig* ControlRig = Cast<UControlRig>(Asset->GetObjectBeingDebugged())) { const FString MapHash = Asset.GetObject()->GetPathName(); const int32 MetadataTagVersion = ControlRig->GetHierarchy()->GetMetadataTagVersion(); ERigMetaDataNameSpace NameSpace = ERigMetaDataNameSpace::None; if (const URigVMNode* ModelNode = InPin->GetNode()) { if(const URigVMPin* NameSpacePin = ModelNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HasMetadata, NameSpace))) { NameSpace = (ERigMetaDataNameSpace)StaticEnum<ERigMetaDataNameSpace>()->GetValueByNameString(NameSpacePin->GetDefaultValue()); } } const bool bUseShortNames = NameSpace != ERigMetaDataNameSpace::None; static TMap<FString, FCachedMetadataTagNames> MetadataTagNameLists; FCachedMetadataTagNames& MetadataTagNames = MetadataTagNameLists.FindOrAdd(MapHash); if(MetadataTagNames.MetadataTagVersion != MetadataTagVersion) { TArray<FName> Tags; for(int32 ElementIndex=0; ElementIndex < ControlRig->GetHierarchy()->Num(); ElementIndex++) { const FRigBaseElement* Element = ControlRig->GetHierarchy()->Get(ElementIndex); if(const FRigNameArrayMetadata* Md = Cast<FRigNameArrayMetadata>(Element->GetMetadata(URigHierarchy::TagMetadataName, ERigMetadataType::NameArray))) { for(const FName& Tag : Md->GetValue()) { Tags.AddUnique(Tag); } } } if(!MetadataTagNames.Names.IsValid()) { MetadataTagNames.Names = MakeShareable(new TArray<TSharedPtr<FRigVMStringWithTag>>()); } MetadataTagNames.Names->Reset(); for(const FName& Tag : Tags) { FString TagString = Tag.ToString(); if(bUseShortNames) { int32 Index = INDEX_NONE; if(TagString.FindLastChar(FRigHierarchyModulePath::ModuleNameSuffixChar, Index)) { TagString.MidInline(Index + 1); } } MetadataTagNames.Names->Add(MakeShareable(new FRigVMStringWithTag(TagString))); } MetadataTagNames.Names->Sort([](const TSharedPtr<FRigVMStringWithTag>& A, const TSharedPtr<FRigVMStringWithTag>& B) { const FRigVMStringWithTag* StringA = A.Get(); const FRigVMStringWithTag* StringB = B.Get(); if(StringA && StringB) { return (*StringA) < (*StringB); } return false; }); MetadataTagNames.Names->Insert(MakeShareable(new FRigVMStringWithTag(FName(NAME_None).ToString())), 0); MetadataTagNames.MetadataTagVersion = MetadataTagVersion; } return MetadataTagNames.Names.Get(); } } static TArray<TSharedPtr<FRigVMStringWithTag>> EmptyNameList; return &EmptyNameList; })
626 Возвращает nullptr
```

<a id="sym-49665"></a>

## FControlRigGraphPanelPinFactory::CreatePin_Internal::FCachedComponentNames::FCachedComponentNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Graph/ControlRigGraphPanelPinFactory.cpp, строка 242 · function

```
FControlRigGraphPanelPinFactory::CreatePin_Internal::FCachedComponentNames::FCachedComponentNames()
```

AST · строки 242–244

```
243 Инициализирует — : TopologyVersion(INDEX_NONE)
244 Пустое тело функции.
```

<a id="sym-49666"></a>

## FControlRigGraphPanelPinFactory::CreatePin_Internal::__anon168889100102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Graph/ControlRigGraphPanelPinFactory.cpp, строка 250 · function

```
FControlRigGraphPanelPinFactory::CreatePin_Internal::__anon168889100102(const URigVMPin* InPin)
```

Лямбда AST · строки 250–325

```
249 Захват лямбды — [RigGraph]
251 Если (FControlRigAssetInterfacePtr Asset = IControlRigEditorAssetInterface::GetInterfaceOuter(RigGraph))
253   Объявляет — FRigElementKey ElementKey;
256   Если (const URigVMPin* ParentPin = InPin->GetParentPin())
258     Если (const URigVMPin* ElementPin = ParentPin->FindSubPin(GET_MEMBER_NAME_STRING_CHECKED(FRigComponentKey, ElementKey)))
260       Если (ElementPin->GetCPPType() == RigVMTypeUtils::GetUniqueStructTypeName(FRigElementKey::StaticStruct()))
262         Объявляет — const FString DefaultValue = ElementPin->GetDefaultValue();
263         Если (!DefaultValue.IsEmpty())
265           Вызывает FRigElementKey::StaticStruct()->ImportText(*DefaultValue, &ElementKey, nullptr, EPropertyPortFlags::PPF_None, nullptr, FRigElementKey::StaticStruct()->GetName(), true)
271   Объявляет — const URigHierarchy* Hierarchy = Asset->GetHierarchy();
272   Если (UControlRig* ControlRig = Cast<UControlRig>(Asset->GetObjectBeingDebugged()))
274     Записывает в Hierarchy значение ControlRig->GetHierarchy()
277   Если (Hierarchy->Find(ElementKey) == nullptr)
279     Вызывает ElementKey.Reset()
282   Объявляет — const FString MapHash = ElementKey.IsValid() ? Asset.GetObject()->GetPathName() + TEXT("|") + ElementKey.ToString() : FName(NAME_None).ToString();
286   Объявляет — static TMap<FString, FCachedComponentNames> ComponentNameLists;
287   Объявляет — FCachedComponentNames& ComponentNames = ComponentNameLists.FindOrAdd(MapHash);
289   Объявляет — bool bRefreshList = !ComponentNames.Names.IsValid();
291   Если (!bRefreshList)
293     Объявляет — const int32 TopologyVersion = Hierarchy->GetTopologyVersion();
294     Если (ComponentNames.TopologyVersion != TopologyVersion)
296       Записывает в bRefreshList значение true
297       Записывает в ComponentNames.TopologyVersion значение TopologyVersion
301   Если (bRefreshList)
303     Если (!ComponentNames.Names.IsValid())
305       Записывает в ComponentNames.Names значение MakeShareable(new TArray<TSharedPtr<FRigVMStringWithTag>>())
307     Вызывает ComponentNames.Names->Reset()
308     Вызывает ComponentNames.Names->Add(MakeShareable(new FRigVMStringWithTag(FName(NAME_None).ToString())))
310     Если (const FRigBaseElement* Element = Hierarchy->Find<FRigBaseElement>(ElementKey))
312       Объявляет — TArray<FRigComponentKey> ComponentKeys = Element->GetComponentKeys();
313       Вызывает ComponentKeys.Sort()
314       Перебор — for(const FRigComponentKey& ComponentKey : ComponentKeys)
316         Вызывает ComponentNames.Names->Add(MakeShareable(new FRigVMStringWithTag(ComponentKey.Name.ToString())))
320   Возвращает ComponentNames.Names.Get()
323 Объявляет — static TArray<TSharedPtr<FRigVMStringWithTag>> EmptyNameList;
324 Возвращает &EmptyNameList
```

<a id="sym-49667"></a>

## FControlRigGraphPanelPinFactory::CreatePin_Internal::FCachedAnimationChannelNames::FCachedAnimationChannelNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Graph/ControlRigGraphPanelPinFactory.cpp, строка 336 · function

```
FControlRigGraphPanelPinFactory::CreatePin_Internal::FCachedAnimationChannelNames::FCachedAnimationChannelNames()
```

AST · строки 336–338

```
337 Инициализирует — : TopologyVersion(INDEX_NONE)
338 Пустое тело функции.
```

<a id="sym-49668"></a>

## FControlRigGraphPanelPinFactory::CreatePin_Internal::__anon168889100202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Graph/ControlRigGraphPanelPinFactory.cpp, строка 344 · function

```
FControlRigGraphPanelPinFactory::CreatePin_Internal::__anon168889100202(const URigVMPin* InPin)
```

Лямбда AST · строки 344–429

```
343 Захват лямбды — [RigGraph]
345 Если (FControlRigAssetInterfacePtr Asset = IControlRigEditorAssetInterface::GetInterfaceOuter(RigGraph))
347   Объявляет — FRigElementKey ControlKey;
350   Перебор — for(URigVMPin* Pin : InPin->GetRootPin()->GetNode()->GetPins())
352     Если (Pin->GetCPPType() == RigVMTypeUtils::FNameType && Pin->GetCustomWidgetName() == TEXT("ControlName"))
354       Объявляет — const FString DefaultValue = Pin->GetDefaultValue();
355       Объявляет — const FName ControlName = DefaultValue.IsEmpty() ? FName(NAME_None) : FName(*DefaultValue);
356       Записывает в ControlKey значение FRigElementKey(ControlName, ERigElementType::Control)
357       Выходит из ближайшего цикла или switch — break;
360     Если (Pin->GetCPPType() == RigVMTypeUtils::GetUniqueStructTypeName(FRigElementKey::StaticStruct()))
362       Объявляет — const FString DefaultValue = Pin->GetDefaultValue();
363       Если (!DefaultValue.IsEmpty())
365         Вызывает FRigElementKey::StaticStruct()->ImportText(*DefaultValue, &ControlKey, nullptr, EPropertyPortFlags::PPF_None, nullptr, FRigElementKey::StaticStruct()->GetName(), true)
367       Выходит из ближайшего цикла или switch — break;
371   Объявляет — const URigHierarchy* Hierarchy = Asset->GetHierarchy();
372   Если (UControlRig* ControlRig = Cast<UControlRig>(Asset->GetObjectBeingDebugged()))
374     Записывает в Hierarchy значение ControlRig->GetHierarchy()
377   Если (Hierarchy->Find<FRigControlElement>(ControlKey) == nullptr)
379     Вызывает ControlKey.Reset()
382   Объявляет — const FString MapHash = ControlKey.IsValid() ? Asset.GetObject()->GetPathName() + TEXT("|") + ControlKey.Name.ToString() : FName(NAME_None).ToString();
386   Объявляет — static TMap<FString, FCachedAnimationChannelNames> ChannelNameLists;
387   Объявляет — FCachedAnimationChannelNames& ChannelNames = ChannelNameLists.FindOrAdd(MapHash);
389   Объявляет — bool bRefreshList = !ChannelNames.Names.IsValid();
391   Если (!bRefreshList)
393     Объявляет — const int32 TopologyVersion = Hierarchy->GetTopologyVersion();
394     Если (ChannelNames.TopologyVersion != TopologyVersion)
396       Записывает в bRefreshList значение true
397       Записывает в ChannelNames.TopologyVersion значение TopologyVersion
401   Если (bRefreshList)
403     Если (!ChannelNames.Names.IsValid())
405       Записывает в ChannelNames.Names значение MakeShareable(new TArray<TSharedPtr<FRigVMStringWithTag>>())
407     Вызывает ChannelNames.Names->Reset()
408     Вызывает ChannelNames.Names->Add(MakeShareable(new FRigVMStringWithTag(FName(NAME_None).ToString())))
410     Если (const FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(ControlKey))
412       Перебор — for(const FRigBaseElement* Child : Hierarchy->GetChildren(ControlElement))
414         Если (const FRigControlElement* ChildControl = Cast<FRigControlElement>(Child))
416           Если (ChildControl->IsAnimationChannel())
418             Вызывает ChannelNames.Names->Add(MakeShareable(new FRigVMStringWithTag(ChildControl->GetDisplayName().ToString())))
424   Возвращает ChannelNames.Names.Get()
427 Объявляет — static TArray<TSharedPtr<FRigVMStringWithTag>> EmptyNameList;
428 Возвращает &EmptyNameList
```

<a id="sym-49669"></a>

## FControlRigGraphPanelPinFactory::CreatePin_Internal::FCachedMetadataNames::FCachedMetadataNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Graph/ControlRigGraphPanelPinFactory.cpp, строка 440 · function

```
FControlRigGraphPanelPinFactory::CreatePin_Internal::FCachedMetadataNames::FCachedMetadataNames()
```

AST · строки 440–442

```
441 Инициализирует — : MetadataVersion(INDEX_NONE)
442 Пустое тело функции.
```

<a id="sym-49670"></a>

## FControlRigGraphPanelPinFactory::CreatePin_Internal::__anon168889100302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Graph/ControlRigGraphPanelPinFactory.cpp, строка 451 · function

```
FControlRigGraphPanelPinFactory::CreatePin_Internal::__anon168889100302(const URigVMPin* InPin)
```

Лямбда AST · строки 451–525

```
450 Захват лямбды — [RigGraph]
452 Если (FControlRigAssetInterfacePtr Asset = IControlRigEditorAssetInterface::GetInterfaceOuter(RigGraph))
454   Если (UControlRig* ControlRig = Cast<UControlRig>(Asset->GetObjectBeingDebugged()))
456     Объявляет — const FString MapHash = Asset.GetObject()->GetPathName();
457     Объявляет — const int32 MetadataVersion = ControlRig->GetHierarchy()->GetMetadataVersion();
459     Объявляет — ERigMetaDataNameSpace NameSpace = ERigMetaDataNameSpace::None;
460     Если (const URigVMNode* ModelNode = InPin->GetNode())
462       Если (const URigVMPin* NameSpacePin = ModelNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HasMetadata, NameSpace)))
464         Записывает в NameSpace значение (ERigMetaDataNameSpace)StaticEnum<ERigMetaDataNameSpace>()->GetValueByNameString(NameSpacePin->GetDefaultValue())
468     Объявляет — const bool bUseShortNames = NameSpace != ERigMetaDataNameSpace::None;
470     Объявляет — static TMap<FString, FCachedMetadataNames> MetadataNameLists;
471     Объявляет — FCachedMetadataNames& MetadataNames = MetadataNameLists.FindOrAdd(MapHash);
473     Если (MetadataNames.MetadataVersion != MetadataVersion)
475       Объявляет — TArray<FName> Names;
476       Цикл — for(int32 ElementIndex=0; ElementIndex < ControlRig->GetHierarchy()->Num(); ElementIndex++)
478         Объявляет — const FRigBaseElement* OtherElement = ControlRig->GetHierarchy()->Get(ElementIndex);
479         Перебор — for(FName MetadataName: ControlRig->GetHierarchy()->GetMetadataNames(OtherElement->GetKey()))
481           Вызывает Names.AddUnique(MetadataName)
485       Если (!MetadataNames.Names.IsValid())
487         Записывает в MetadataNames.Names значение MakeShareable(new TArray<TSharedPtr<FRigVMStringWithTag>>())
489       Вызывает MetadataNames.Names->Reset()
491       Перебор — for(const FName& Name : Names)
493         Объявляет — FString NameString = Name.ToString();
494         Если (bUseShortNames)
496           Объявляет — int32 Index = INDEX_NONE;
497           Если (NameString.FindLastChar(FRigHierarchyModulePath::ModuleNameSuffixChar, Index))
499             Вызывает NameString.MidInline(Index + 1)
502         Вызывает MetadataNames.Names->Add(MakeShareable(new FRigVMStringWithTag(NameString)))
505       Вызывает MetadataNames.Names->Sort([](const TSharedPtr<FRigVMStringWithTag>& A, const TSharedPtr<FRigVMStringWithTag>& B) { const FRigVMStringWithTag* StringA = A.Get(); const FRigVMStringWithTag* StringB = B.Get(); if(StringA && StringB) { return (*StringA) < (*StringB); } return false; })
515       Вызывает MetadataNames.Names->Insert(MakeShareable(new FRigVMStringWithTag(FName(NAME_None).ToString())), 0)
517       Записывает в MetadataNames.MetadataVersion значение MetadataVersion
519     Возвращает MetadataNames.Names.Get()
523 Объявляет — static TArray<TSharedPtr<FRigVMStringWithTag>> EmptyNameList;
524 Возвращает &EmptyNameList
```

<a id="sym-49671"></a>

## FControlRigGraphPanelPinFactory::CreatePin_Internal::__anon168889100302::__anon168889100402

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Graph/ControlRigGraphPanelPinFactory.cpp, строка 506 · function

```
FControlRigGraphPanelPinFactory::CreatePin_Internal::__anon168889100302::__anon168889100402(const TSharedPtr<FRigVMStringWithTag>& A, const TSharedPtr<FRigVMStringWithTag>& B)
```

Лямбда AST · строки 506–514

```
505 Захват лямбды — []
507 Объявляет — const FRigVMStringWithTag* StringA = A.Get();
508 Объявляет — const FRigVMStringWithTag* StringB = B.Get();
509 Если (StringA && StringB)
511   Возвращает (*StringA) < (*StringB)
513 Возвращает false
```

<a id="sym-49672"></a>

## FControlRigGraphPanelPinFactory::CreatePin_Internal::FCachedMetadataTagNames::FCachedMetadataTagNames

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Graph/ControlRigGraphPanelPinFactory.cpp, строка 533 · function

```
FControlRigGraphPanelPinFactory::CreatePin_Internal::FCachedMetadataTagNames::FCachedMetadataTagNames()
```

AST · строки 533–535

```
534 Инициализирует — : MetadataTagVersion(INDEX_NONE)
535 Пустое тело функции.
```

<a id="sym-49673"></a>

## FControlRigGraphPanelPinFactory::CreatePin_Internal::__anon168889100502

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Graph/ControlRigGraphPanelPinFactory.cpp, строка 544 · function

```
FControlRigGraphPanelPinFactory::CreatePin_Internal::__anon168889100502(const URigVMPin* InPin)
```

Лямбда AST · строки 544–620

```
543 Захват лямбды — [RigGraph]
545 Если (FControlRigAssetInterfacePtr Asset = IControlRigEditorAssetInterface::GetInterfaceOuter(RigGraph))
547   Если (UControlRig* ControlRig = Cast<UControlRig>(Asset->GetObjectBeingDebugged()))
549     Объявляет — const FString MapHash = Asset.GetObject()->GetPathName();
550     Объявляет — const int32 MetadataTagVersion = ControlRig->GetHierarchy()->GetMetadataTagVersion();
552     Объявляет — ERigMetaDataNameSpace NameSpace = ERigMetaDataNameSpace::None;
553     Если (const URigVMNode* ModelNode = InPin->GetNode())
555       Если (const URigVMPin* NameSpacePin = ModelNode->FindPin(GET_MEMBER_NAME_STRING_CHECKED(FRigUnit_HasMetadata, NameSpace)))
557         Записывает в NameSpace значение (ERigMetaDataNameSpace)StaticEnum<ERigMetaDataNameSpace>()->GetValueByNameString(NameSpacePin->GetDefaultValue())
560     Объявляет — const bool bUseShortNames = NameSpace != ERigMetaDataNameSpace::None;
562     Объявляет — static TMap<FString, FCachedMetadataTagNames> MetadataTagNameLists;
563     Объявляет — FCachedMetadataTagNames& MetadataTagNames = MetadataTagNameLists.FindOrAdd(MapHash);
565     Если (MetadataTagNames.MetadataTagVersion != MetadataTagVersion)
567       Объявляет — TArray<FName> Tags;
568       Цикл — for(int32 ElementIndex=0; ElementIndex < ControlRig->GetHierarchy()->Num(); ElementIndex++)
570         Объявляет — const FRigBaseElement* Element = ControlRig->GetHierarchy()->Get(ElementIndex);
571         Если (const FRigNameArrayMetadata* Md = Cast<FRigNameArrayMetadata>(Element->GetMetadata(URigHierarchy::TagMetadataName, ERigMetadataType::NameArray)))
573           Перебор — for(const FName& Tag : Md->GetValue())
575             Вызывает Tags.AddUnique(Tag)
580       Если (!MetadataTagNames.Names.IsValid())
582         Записывает в MetadataTagNames.Names значение MakeShareable(new TArray<TSharedPtr<FRigVMStringWithTag>>())
584       Вызывает MetadataTagNames.Names->Reset()
586       Перебор — for(const FName& Tag : Tags)
588         Объявляет — FString TagString = Tag.ToString();
589         Если (bUseShortNames)
591           Объявляет — int32 Index = INDEX_NONE;
592           Если (TagString.FindLastChar(FRigHierarchyModulePath::ModuleNameSuffixChar, Index))
594             Вызывает TagString.MidInline(Index + 1)
597         Вызывает MetadataTagNames.Names->Add(MakeShareable(new FRigVMStringWithTag(TagString)))
599       Вызывает MetadataTagNames.Names->Sort([](const TSharedPtr<FRigVMStringWithTag>& A, const TSharedPtr<FRigVMStringWithTag>& B) { const FRigVMStringWithTag* StringA = A.Get(); const FRigVMStringWithTag* StringB = B.Get(); if(StringA && StringB) { return (*StringA) < (*StringB); } return false; })
609       Вызывает MetadataTagNames.Names->Insert(MakeShareable(new FRigVMStringWithTag(FName(NAME_None).ToString())), 0)
611       Записывает в MetadataTagNames.MetadataTagVersion значение MetadataTagVersion
614     Возвращает MetadataTagNames.Names.Get()
618 Объявляет — static TArray<TSharedPtr<FRigVMStringWithTag>> EmptyNameList;
619 Возвращает &EmptyNameList
```

<a id="sym-49674"></a>

## FControlRigGraphPanelPinFactory::CreatePin_Internal::__anon168889100502::__anon168889100602

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Graph/ControlRigGraphPanelPinFactory.cpp, строка 600 · function

```
FControlRigGraphPanelPinFactory::CreatePin_Internal::__anon168889100502::__anon168889100602(const TSharedPtr<FRigVMStringWithTag>& A, const TSharedPtr<FRigVMStringWithTag>& B)
```

Лямбда AST · строки 600–608

```
599 Захват лямбды — []
601 Объявляет — const FRigVMStringWithTag* StringA = A.Get();
602 Объявляет — const FRigVMStringWithTag* StringB = B.Get();
603 Если (StringA && StringB)
605   Возвращает (*StringA) < (*StringB)
607 Возвращает false
```

<a id="sym-49675"></a>

## FControlRigGraphPanelPinFactory::CreatePin

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Graph/ControlRigGraphPanelPinFactory.h, строка 11 · prototype

```
TSharedPtr<class SGraphPin> FControlRigGraphPanelPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49662)

Комментарий исходника

```
FGraphPanelPinFactory interface
```

<a id="sym-49676"></a>

## FControlRigGraphPanelPinFactory::GetFactoryName

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Graph/ControlRigGraphPanelPinFactory.h, строка 14 · prototype

```
FName FControlRigGraphPanelPinFactory::GetFactoryName() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49663)

Комментарий исходника

```
FRigVMEdGraphPanelPinFactory interface
```

<a id="sym-49677"></a>

## FControlRigGraphPanelPinFactory::CreatePin_Internal

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Graph/ControlRigGraphPanelPinFactory.h, строка 15 · prototype

```
TSharedPtr<class SGraphPin> FControlRigGraphPanelPinFactory::CreatePin_Internal(class UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49664)

<a id="sym-49678"></a>

## UE::ControlRigEditor::FFlyoutCommandArgs::FFlyoutCommandArgs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutCommandArgs.h, строка 18 · function

```
UE::ControlRigEditor::FFlyoutCommandArgs::FFlyoutCommandArgs(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 18–20

```
19 Инициализирует — : CommandList(InCommandList)
20 Пустое тело функции.
```

<a id="sym-49679"></a>

## UE::ControlRigEditor::FFlyoutCommandArgs::SetToggleVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutCommandArgs.h, строка 22 · function

```
FFlyoutCommandArgs & UE::ControlRigEditor::FFlyoutCommandArgs::SetToggleVisibility(TSharedPtr<FUICommandInfo> InCommand)
```

Границы Ctags · строки 22–22

```
22 Записывает в ToggleVisibilityCommand значение MoveTemp(InCommand)
22 Возвращает *this
```

<a id="sym-49680"></a>

## UE::ControlRigEditor::FFlyoutCommandArgs::SetSummonToCursor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutCommandArgs.h, строка 23 · function

```
FFlyoutCommandArgs & UE::ControlRigEditor::FFlyoutCommandArgs::SetSummonToCursor(TSharedPtr<FUICommandInfo> InCommand)
```

Границы Ctags · строки 23–23

```
23 Записывает в SummonToCursorCommand значение MoveTemp(InCommand)
23 Возвращает *this
```

<a id="sym-49681"></a>

## UE::ControlRigEditor::FFlyoutCommandBinder::FFlyoutCommandBinder

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutCommandBinder.cpp, строка 12 · function

```
UE::ControlRigEditor::FFlyoutCommandBinder::FFlyoutCommandBinder(FFlyoutOverlayManager & InManager,FFlyoutCommandArgs InArgs)
```

AST · строки 12–22

```
13 Инициализирует — : Manager(InManager) , Args(MoveTemp(InArgs))
16 Если (Args.SummonToCursorCommand)
18   Вызывает SummonCommand.Emplace(InManager, Args.SummonToCursorCommand.ToSharedRef())
21 Вызывает BindCommands()
```

<a id="sym-49682"></a>

## UE::ControlRigEditor::FFlyoutCommandBinder::~FFlyoutCommandBinder

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutCommandBinder.cpp, строка 24 · function

```
UE::ControlRigEditor::FFlyoutCommandBinder::~FFlyoutCommandBinder()
```

Передаёт управление UnbindCommands без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает UnbindCommands()
```

<a id="sym-49683"></a>

## UE::ControlRigEditor::FFlyoutCommandBinder::BindSummonCommand

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutCommandBinder.cpp, строка 29 · function

```
void UE::ControlRigEditor::FFlyoutCommandBinder::BindSummonCommand()
```

AST · строки 29–38

```
31 Если (Args.SummonToCursorCommand)
33   Вызывает GetCommandList()->MapAction( Args.SummonToCursorCommand, FExecuteAction::CreateRaw(this, &FFlyoutCommandBinder::HandleSummonToCursorCommand) )
```

<a id="sym-49684"></a>

## UE::ControlRigEditor::FFlyoutCommandBinder::UnbindSummonCommand

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutCommandBinder.cpp, строка 40 · function

```
void UE::ControlRigEditor::FFlyoutCommandBinder::UnbindSummonCommand()
```

AST · строки 40–46

```
42 Если (Args.SummonToCursorCommand)
44   Вызывает GetCommandList()->UnmapAction(Args.SummonToCursorCommand)
```

<a id="sym-49685"></a>

## UE::ControlRigEditor::FFlyoutCommandBinder::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutCommandBinder.cpp, строка 48 · function

```
void UE::ControlRigEditor::FFlyoutCommandBinder::BindCommands()
```

AST · строки 48–60

```
51 Если (Args.ToggleVisibilityCommand)
53   Вызывает GetCommandList()->MapAction( Args.ToggleVisibilityCommand, FExecuteAction::CreateRaw(this, &FFlyoutCommandBinder::HandleToggleVisibilityCommand) )
59 Вызывает BindSummonCommand()
```

<a id="sym-49686"></a>

## UE::ControlRigEditor::FFlyoutCommandBinder::UnbindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutCommandBinder.cpp, строка 62 · function

```
void UE::ControlRigEditor::FFlyoutCommandBinder::UnbindCommands()
```

AST · строки 62–70

```
64 Если (Args.ToggleVisibilityCommand)
66   Вызывает GetCommandList()->UnmapAction(Args.ToggleVisibilityCommand)
69 Вызывает UnbindSummonCommand()
```

<a id="sym-49687"></a>

## UE::ControlRigEditor::FFlyoutCommandBinder::HandleToggleVisibilityCommand

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutCommandBinder.cpp, строка 72 · function

```
void UE::ControlRigEditor::FFlyoutCommandBinder::HandleToggleVisibilityCommand()
```

Передаёт управление Manager.ToggleVisibility без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает Manager.ToggleVisibility()
```

<a id="sym-49688"></a>

## UE::ControlRigEditor::FFlyoutCommandBinder::HandleSummonToCursorCommand

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutCommandBinder.cpp, строка 77 · function

```
void UE::ControlRigEditor::FFlyoutCommandBinder::HandleSummonToCursorCommand()
```

Передаёт управление SummonCommand->Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает SummonCommand->Execute()
```

<a id="sym-49689"></a>

## UE::ControlRigEditor::FFlyoutCommandBinder::FFlyoutCommandBinder

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutCommandBinder.h, строка 23 · prototype

```
UE::ControlRigEditor::FFlyoutCommandBinder::FFlyoutCommandBinder(FFlyoutOverlayManager & InManager UE_LIFETIMEBOUND,FFlyoutCommandArgs InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-49690"></a>

## UE::ControlRigEditor::FFlyoutCommandBinder::~FFlyoutCommandBinder

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutCommandBinder.h, строка 24 · prototype

```
UE::ControlRigEditor::FFlyoutCommandBinder::~FFlyoutCommandBinder()
```

[Разбор связанной реализации](symbols-0050.md#sym-49682)

<a id="sym-49691"></a>

## UE::ControlRigEditor::FFlyoutCommandBinder::BindSummonCommand

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutCommandBinder.h, строка 26 · prototype

```
void UE::ControlRigEditor::FFlyoutCommandBinder::BindSummonCommand()
```

[Разбор связанной реализации](symbols-0050.md#sym-49683)

<a id="sym-49692"></a>

## UE::ControlRigEditor::FFlyoutCommandBinder::UnbindSummonCommand

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutCommandBinder.h, строка 27 · prototype

```
void UE::ControlRigEditor::FFlyoutCommandBinder::UnbindSummonCommand()
```

[Разбор связанной реализации](symbols-0050.md#sym-49684)

<a id="sym-49693"></a>

## UE::ControlRigEditor::FFlyoutCommandBinder::GetCommandList

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutCommandBinder.h, строка 40 · function

```
TSharedRef<FUICommandList> UE::ControlRigEditor::FFlyoutCommandBinder::GetCommandList() const
```

AST · строки 40–40

```
40 Возвращает Args.CommandList
```

<a id="sym-49694"></a>

## UE::ControlRigEditor::FFlyoutCommandBinder::BindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutCommandBinder.h, строка 42 · prototype

```
void UE::ControlRigEditor::FFlyoutCommandBinder::BindCommands()
```

[Разбор связанной реализации](symbols-0050.md#sym-49685)

<a id="sym-49695"></a>

## UE::ControlRigEditor::FFlyoutCommandBinder::UnbindCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutCommandBinder.h, строка 43 · prototype

```
void UE::ControlRigEditor::FFlyoutCommandBinder::UnbindCommands()
```

[Разбор связанной реализации](symbols-0050.md#sym-49686)

<a id="sym-49696"></a>

## UE::ControlRigEditor::FFlyoutCommandBinder::HandleToggleVisibilityCommand

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutCommandBinder.h, строка 45 · prototype

```
void UE::ControlRigEditor::FFlyoutCommandBinder::HandleToggleVisibilityCommand()
```

[Разбор связанной реализации](symbols-0050.md#sym-49687)

<a id="sym-49697"></a>

## UE::ControlRigEditor::FFlyoutCommandBinder::HandleSummonToCursorCommand

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutCommandBinder.h, строка 46 · prototype

```
void UE::ControlRigEditor::FFlyoutCommandBinder::HandleSummonToCursorCommand()
```

[Разбор связанной реализации](symbols-0050.md#sym-49688)

<a id="sym-49698"></a>

## UE::ControlRigEditor::Private::FSummonToCursorInputProcessor::FSummonToCursorInputProcessor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutSummonCommand.cpp, строка 20 · function

```
UE::ControlRigEditor::Private::FSummonToCursorInputProcessor::FSummonToCursorInputProcessor(TSharedPtr<FUICommandInfo> InSummonToCursorCommand,TSharedPtr<FFlyoutTemporaryPositionOverride> InKeepAliveOverride)
```

AST · строки 20–25

```
23 Инициализирует — : SummonToCursorCommand(MoveTemp(InSummonToCursorCommand)) , KeepAliveOverride(MoveTemp(InKeepAliveOverride))
25 Пустое тело функции.
```

<a id="sym-49699"></a>

## UE::ControlRigEditor::Private::FSummonToCursorInputProcessor::HandleKeyUpEvent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutSummonCommand.cpp, строка 27 · function

```
bool UE::ControlRigEditor::Private::FSummonToCursorInputProcessor::HandleKeyUpEvent(FSlateApplication &,const FKeyEvent & InKeyEvent)
```

AST · строки 27–60

```
29 Если (!SummonToCursorCommand)
31   Возвращает false
34 Объявляет — const FKey Key = InKeyEvent.GetKey();
36 Объявляет — bool bHasStoppedPressing = false;
37 Цикл — for (int32 ChordIndex = 0; ChordIndex < static_cast<int32>(EMultipleKeyBindingIndex::NumChords); ++ChordIndex)
39   Объявляет — const TSharedRef<const FInputChord> Chord = SummonToCursorCommand->GetActiveChord(static_cast<EMultipleKeyBindingIndex>(ChordIndex));
40   Если (!Chord->IsValidChord())
42     Переходит к следующей итерации — continue;
44   Если (Chord->Key == Key || (Chord->NeedsShift() && (Key == EKeys::LeftShift || Key == EKeys::RightShift)) || (Chord->NeedsAlt() && (Key == EKeys::LeftAlt || Key == EKeys::RightAlt)) || (Chord->NeedsControl() && (Key == EKeys::LeftControl || Key == EKeys::RightControl)) || (Chord->NeedsCommand() && (Key == EKeys::LeftCommand || Key == EKeys::RightCommand)))
50     Записывает в bHasStoppedPressing значение true
51     Выходит из ближайшего цикла или switch — break;
54 Если (bHasStoppedPressing)
56   Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(SharedThis(this))
59 Возвращает false
```

<a id="sym-49700"></a>

## UE::ControlRigEditor::Private::FSummonToCursorInputProcessor::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutSummonCommand.cpp, строка 62 · function

```
void UE::ControlRigEditor::Private::FSummonToCursorInputProcessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-49701"></a>

## UE::ControlRigEditor::FFlyoutSummonCommand::FFlyoutSummonCommand

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutSummonCommand.cpp, строка 66 · function

```
UE::ControlRigEditor::FFlyoutSummonCommand::FFlyoutSummonCommand(FFlyoutOverlayManager & InManager UE_LIFETIMEBOUND,const TSharedRef<FUICommandInfo> & InSummonToCursorCommand)
```

Границы Ctags · строки 66–75

```
73 Вызывает Manager.OnMouseLeftContent().AddRaw(this, &FFlyoutSummonCommand::OnMouseLeftContent)
74 Вызывает Manager.OnMenuClosedWhileActive().AddRaw(this, &FFlyoutSummonCommand::OnMenuClosed)
```

<a id="sym-49702"></a>

## UE::ControlRigEditor::FFlyoutSummonCommand::~FFlyoutSummonCommand

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutSummonCommand.cpp, строка 77 · function

```
UE::ControlRigEditor::FFlyoutSummonCommand::~FFlyoutSummonCommand()
```

AST · строки 77–81

```
79 Вызывает Manager.OnMouseLeftContent().RemoveAll(this)
80 Вызывает Manager.OnMenuClosedWhileActive().RemoveAll(this)
```

<a id="sym-49703"></a>

## UE::ControlRigEditor::FFlyoutSummonCommand::Execute

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutSummonCommand.cpp, строка 83 · function

```
void UE::ControlRigEditor::FFlyoutSummonCommand::Execute()
```

AST · строки 83–93

```
85 Если (!Manager.IsTemporarilyRepositioned() && !Manager.IsShowingWidget())
87   Объявляет — const ETemporaryFlyoutPositionFlags Flags = ETemporaryFlyoutPositionFlags::HideAtEnd;
88   Объявляет — const TSharedPtr<FFlyoutTemporaryPositionOverride> Override = Manager.TryTemporarilyPositionWidgetAtCursor(Flags);
90   Записывает в CommandTriggeredPositionOverride значение Override
91   Вызывает FSlateApplication::Get().RegisterInputPreProcessor(MakeShared<Private::FSummonToCursorInputProcessor>(SummonToCursorCommand, Override))
```

<a id="sym-49704"></a>

## UE::ControlRigEditor::FFlyoutSummonCommand::OnMouseLeftContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutSummonCommand.cpp, строка 95 · function

```
void UE::ControlRigEditor::FFlyoutSummonCommand::OnMouseLeftContent()
```

Передаёт управление CommandTriggeredPositionOverride.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает CommandTriggeredPositionOverride.Reset()
```

<a id="sym-49705"></a>

## UE::ControlRigEditor::FFlyoutSummonCommand::OnMenuClosed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutSummonCommand.cpp, строка 100 · function

```
void UE::ControlRigEditor::FFlyoutSummonCommand::OnMenuClosed()
```

Передаёт управление CommandTriggeredPositionOverride.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает CommandTriggeredPositionOverride.Reset()
```

<a id="sym-49706"></a>

## UE::ControlRigEditor::FFlyoutSummonCommand::FFlyoutSummonCommand

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutSummonCommand.h, строка 21 · prototype

```
UE::ControlRigEditor::FFlyoutSummonCommand::FFlyoutSummonCommand(FFlyoutOverlayManager & InManager UE_LIFETIMEBOUND,const TSharedRef<FUICommandInfo> & InSummonToCursorCommand)
```

[Разбор связанной реализации](symbols-0050.md#sym-49701)

<a id="sym-49707"></a>

## UE::ControlRigEditor::FFlyoutSummonCommand::~FFlyoutSummonCommand

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutSummonCommand.h, строка 25 · prototype

```
UE::ControlRigEditor::FFlyoutSummonCommand::~FFlyoutSummonCommand()
```

[Разбор связанной реализации](symbols-0050.md#sym-49702)

<a id="sym-49708"></a>

## UE::ControlRigEditor::FFlyoutSummonCommand::Execute

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutSummonCommand.h, строка 28 · prototype

```
void UE::ControlRigEditor::FFlyoutSummonCommand::Execute()
```

[Разбор связанной реализации](symbols-0050.md#sym-49703)

Комментарий исходника

```
Temporarily summons the flyout widget to the cursor.
```

<a id="sym-49709"></a>

## UE::ControlRigEditor::FFlyoutSummonCommand::OnMouseLeftContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutSummonCommand.h, строка 41 · prototype

```
void UE::ControlRigEditor::FFlyoutSummonCommand::OnMouseLeftContent()
```

[Разбор связанной реализации](symbols-0050.md#sym-49704)

<a id="sym-49710"></a>

## UE::ControlRigEditor::FFlyoutSummonCommand::OnMenuClosed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Command/FlyoutSummonCommand.h, строка 42 · prototype

```
void UE::ControlRigEditor::FFlyoutSummonCommand::OnMenuClosed()
```

[Разбор связанной реализации](symbols-0050.md#sym-49705)

<a id="sym-49711"></a>

## UE::ControlRigEditor::Private::SFlyoutWidgetWrapper::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 25 · function

```
UE::ControlRigEditor::Private::SFlyoutWidgetWrapper::SLATE_BEGIN_ARGS(SFlyoutWidgetWrapper)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-49712"></a>

## UE::ControlRigEditor::Private::SFlyoutWidgetWrapper::SLATE_NAMED_SLOT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 26 · function

```
UE::ControlRigEditor::Private::SFlyoutWidgetWrapper::SLATE_NAMED_SLOT(FArguments,Content)
```

Границы Ctags · строки 26–42

```
33 Записывает в OnMouseEnterDelegate значение InArgs._OnMouseEnter
34 Записывает в OnMouseLeftDelegate значение InArgs._OnMouseLeft
36 Операция — ChildSlot [ InArgs._Content.Widget ]
41 Вызывает SetVisibility(EVisibility::Visible)
```

<a id="sym-49713"></a>

## UE::ControlRigEditor::Private::SFlyoutWidgetWrapper::ClearChildContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 44 · function

```
void UE::ControlRigEditor::Private::SFlyoutWidgetWrapper::ClearChildContent()
```

AST · строки 44–47

```
46 Операция — ChildSlot[ SNullWidget::NullWidget ]
```

<a id="sym-49714"></a>

## UE::ControlRigEditor::Private::SFlyoutWidgetWrapper::DetectMouseLeave

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 49 · function

```
void UE::ControlRigEditor::Private::SFlyoutWidgetWrapper::DetectMouseLeave()
```

Выполняет присваивание bDetectMouseLeave из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в bDetectMouseLeave значение true
```

<a id="sym-49715"></a>

## UE::ControlRigEditor::Private::SFlyoutWidgetWrapper::OnMouseEnter

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 51 · function

```
void UE::ControlRigEditor::Private::SFlyoutWidgetWrapper::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 51–55

```
53 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
54 Вызывает OnMouseEnterDelegate.ExecuteIfBound()
```

<a id="sym-49716"></a>

## UE::ControlRigEditor::Private::SFlyoutWidgetWrapper::OnMouseLeave

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 57 · function

```
void UE::ControlRigEditor::Private::SFlyoutWidgetWrapper::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 57–62

```
59 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
60 Записывает в bDetectMouseLeave значение false
61 Вызывает OnMouseLeftDelegate.ExecuteIfBound()
```

<a id="sym-49717"></a>

## UE::ControlRigEditor::Private::SFlyoutWidgetWrapper::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 64 · function

```
void UE::ControlRigEditor::Private::SFlyoutWidgetWrapper::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 64–73

```
66 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
68 Если (bDetectMouseLeave && !AllottedGeometry.IsUnderLocation(FSlateApplication::Get().GetCursorPos()))
70   Записывает в bDetectMouseLeave значение false
71   Вызывает OnMouseLeftDelegate.ExecuteIfBound()
```

<a id="sym-49718"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::FFlyoutOverlayManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 77 · function

```
UE::ControlRigEditor::FFlyoutOverlayManager::FFlyoutOverlayManager(FFlyoutWidgetArgs InArgs)
```

AST · строки 77–90

```
78 Инициализирует — : Args(MoveTemp(InArgs))
80 Если (InArgs.StateToRestoreFrom && InArgs.StateToRestoreFrom->bWasVisible)
82   Вызывает ShowWidget()
85 Если (FSlateApplication::IsInitialized())
88   Вызывает FSlateApplication::Get().OnWindowBeingDestroyed().AddRaw(this, &FFlyoutOverlayManager::OnWindowDestroyed)
```

<a id="sym-49719"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::~FFlyoutOverlayManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 92 · function

```
UE::ControlRigEditor::FFlyoutOverlayManager::~FFlyoutOverlayManager()
```

AST · строки 92–108

```
94 Если (DragWidget)
96   Вызывает Args.WidgetHost->RemoveWidgetFromHost()
97   Вызывает ensureAlwaysMsgf(DragWidget.IsUnique(), TEXT("Widget not properly removed from hierarchy"))
101   Вызывает ContentWidget->ClearChildContent()
104 Если (FSlateApplication::IsInitialized())
106   Вызывает FSlateApplication::Get().OnWindowBeingDestroyed().RemoveAll(this)
```

<a id="sym-49720"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::ShowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 110 · function

```
void UE::ControlRigEditor::FFlyoutOverlayManager::ShowWidget()
```

AST · строки 110–152

```
112 Если (bShouldShowWidget)
114   Завершает вызов без значения
116 Записывает в bShouldShowWidget значение true
118 Если (!DragWidget)
120   Записывает в DragWidget значение SNew(ToolWidgets::SDraggableBoxOverlay) .OnUserDraggedToNewPosition_Raw(this, &FFlyoutOverlayManager::SaveWidgetState) .Draggable_Raw(this, &FFlyoutOverlayManager::CanDragWidget) .Visibility_Lambda([this] { // Don't show the widget while in PIE because it prevents interaction with UMG widgets.
				const bool bIsPlaying = GEditor && (GEditor->bIsSimulatingInEditor || GEditor->PlayWorld);
				// Use SelfHitTestInvisible (not Visible) so the overlay itself doesn't block mouse events in empty // areas of the viewport — only the SDraggableBox child (the actual content) is hit-testable. return !bIsPlaying && bShouldShowWidget ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed; }) .Content() [ SAssignNew(ContentWidget, Private::SFlyoutWidgetWrapper) .OnMouseEnter_Raw(this, &FFlyoutOverlayManager::HandleMouseEnterContent) .OnMouseLeft_Raw(this, &FFlyoutOverlayManager::HandleMouseLeftContent) .Content()[ Args.GetWidgetDelegate.Execute() ] ]
138   Вызывает Args.WidgetHost->AddWidgetToHost(DragWidget.ToSharedRef())
140   Если (Args.StateToRestoreFrom)
142     Вызывает DragWidget->SetDragBoxPosition(Args.StateToRestoreFrom->Position)
145   Вызывает TrySubdueContent()
149 Вызывает SaveWidgetState()
151 Вызывает OnVisibilityChangedDelegate.Broadcast(true)
```

<a id="sym-49721"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::ShowWidget::__anond7a8eaf80102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 124 · function

```
UE::ControlRigEditor::FFlyoutOverlayManager::ShowWidget::__anond7a8eaf80102
```

Лямбда AST · строки 124–130

```
123 Захват лямбды — [this]
126 Объявляет — const bool bIsPlaying = GEditor && (GEditor->bIsSimulatingInEditor || GEditor->PlayWorld);
129 Возвращает !bIsPlaying && bShouldShowWidget ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-49722"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::HideWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 154 · function

```
void UE::ControlRigEditor::FFlyoutOverlayManager::HideWidget()
```

AST · строки 154–170

```
156 Если (DragWidget && bShouldShowWidget)
158   Записывает в bShouldShowWidget значение false
160   Объявляет — constexpr bool bSkipHide = true;
161   Вызывает StopTemporaryWidgetPosition(bSkipHide)
162   Объявляет — constexpr bool bForceSubdue = true;
163   Вызывает TrySubdueContent(bForceSubdue)
166   Вызывает SaveWidgetState()
168   Вызывает OnVisibilityChangedDelegate.Broadcast(false)
```

<a id="sym-49723"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::DestroyWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 172 · function

```
void UE::ControlRigEditor::FFlyoutOverlayManager::DestroyWidget()
```

AST · строки 172–189

```
174 Если (DragWidget)
176   Если (bShouldShowWidget)
178     Вызывает HideWidget()
180   Вызывает Args.WidgetHost->RemoveWidgetFromHost()
181   Вызывает ensureAlwaysMsgf(DragWidget.IsUnique(), TEXT("Widget not properly removed from hierarchy"))
185   Вызывает ContentWidget->ClearChildContent()
186   Вызывает DragWidget.Reset()
187   Вызывает ContentWidget.Reset()
```

<a id="sym-49724"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::TryTemporarilyPositionWidgetAtCursor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 190 · function

```
TSharedPtr<FFlyoutTemporaryPositionOverride> UE::ControlRigEditor::FFlyoutOverlayManager::TryTemporarilyPositionWidgetAtCursor(ETemporaryFlyoutPositionFlags InFlags)
```

AST · строки 190–241

```
193 Если (TemporaryMoveOperation)
195   Возвращает nullptr
200 Объявляет — const bool bWasAlreadyVisible = IsShowingWidget();
201 Вызывает ShowWidget()
202 Если (!ensure(DragWidget))
204   Возвращает nullptr
208 Объявляет — const FVector2f LocalSize = DragWidget->GetTickSpaceGeometry().GetLocalSize();
209 Объявляет — const bool bWasEverTicked = !LocalSize.IsNearlyZero() && bWasAlreadyVisible;
210 Если (!bWasEverTicked)
212   Объявляет — const TSharedRef<FFlyoutTemporaryPositionOverride> LatentOverride = MakeShared<FFlyoutTemporaryPositionOverride>( FFlyoutTemporaryPositionOverride::FPrivateToken(), *this );
218   Вызывает ExecuteOnGameThread(TEXT("Defer PositionWidgetAtMouseCursor"), [this, InFlags, WeakWidget = DragWidget.ToWeakPtr(), LatentOverride] { // We assume that the DragWidget is destroyed when this FFlyoutOverlayManager is destroyed. // That may not be the case if RemoveFromOverlayDelegate does not remove the widget properly... in that case we'll get undefined behavior. const TSharedPtr<ToolWidgets::SDraggableBoxOverlay> ThisPin = WeakWidget.Pin(); if (!ThisPin) { return; } if (!LatentOverride->IsCancelled() && !TemporarilyMoveWidgetToCursor(InFlags)) { LatentOverride->Cancel(); } })
233   Возвращает LatentOverride
236 Если (TemporarilyMoveWidgetToCursor(InFlags))
238   Возвращает MakeShared<FFlyoutTemporaryPositionOverride>(FFlyoutTemporaryPositionOverride::FPrivateToken(), *this)
240 Возвращает nullptr
```

<a id="sym-49725"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::TryTemporarilyPositionWidgetAtCursor::__anond7a8eaf80202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 219 · function

```
UE::ControlRigEditor::FFlyoutOverlayManager::TryTemporarilyPositionWidgetAtCursor::__anond7a8eaf80202
```

Лямбда AST · строки 219–232

```
218 Захват лямбды — [this, InFlags, WeakWidget = DragWidget.ToWeakPtr(), LatentOverride]
222 Объявляет — const TSharedPtr<ToolWidgets::SDraggableBoxOverlay> ThisPin = WeakWidget.Pin();
223 Если (!ThisPin)
225   Завершает вызов без значения
228 Если (!LatentOverride->IsCancelled() && !TemporarilyMoveWidgetToCursor(InFlags))
230   Вызывает LatentOverride->Cancel()
```

<a id="sym-49726"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::TrySubdueContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 243 · function

```
void UE::ControlRigEditor::FFlyoutOverlayManager::TrySubdueContent(bool bForce) const
```

AST · строки 243–252

```
245 Если (bForce || // No subduing while the widget is temporarily moved to the mouse cursor (!TemporaryMoveOperation && Args.CanSubdueAttr.Get()) )
250   Вызывает ContentWidget->SetColorAndOpacity(Args.SubduedTintAttr.Get())
```

<a id="sym-49727"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::UnsubdueContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 254 · function

```
void UE::ControlRigEditor::FFlyoutOverlayManager::UnsubdueContent() const
```

AST · строки 254–257

```
256 Вызывает ContentWidget->SetColorAndOpacity(FLinearColor(1.f, 1.f, 1.f, 1.f))
```

<a id="sym-49728"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::TemporarilyMoveWidgetToCursor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 259 · function

```
bool UE::ControlRigEditor::FFlyoutOverlayManager::TemporarilyMoveWidgetToCursor(ETemporaryFlyoutPositionFlags InFlags)
```

AST · строки 259–288

```
261 Вызывает check(DragWidget)
264 Объявляет — const FToolWidget_DragBoxPosition SizeBeforeTemporaryMove = DragWidget->GetDragBoxPosition();
265 Объявляет — const bool bHideAtEnd = EnumHasAnyFlags(InFlags, ETemporaryFlyoutPositionFlags::HideAtEnd);
266 Объявляет — const bool bAllowCursorOutsideOfParent = EnumHasAnyFlags(InFlags, ETemporaryFlyoutPositionFlags::AllowCursorOutsideOfParent);
268 Объявляет — const FVector2f CursorPos = FSlateApplication::Get().GetCursorPos();
269 Объявляет — const FToolWidget_DragBoxPosition PositionBeforeMove = DragWidget->GetDragBoxPosition();
270 Если (InternalPositionWidgetAt(CursorPos + Args.AbsOffsetFromCursorAttr.Get(), bAllowCursorOutsideOfParent))
273   Вызывает ContentWidget->DetectMouseLeave()
276   Вызывает SaveWidgetState(SizeBeforeTemporaryMove)
278   Вызывает TemporaryMoveOperation.Emplace(PositionBeforeMove, bHideAtEnd)
279   Вызывает UnsubdueContent()
280   Возвращает true
283 Если (bHideAtEnd)
285   Вызывает HideWidget()
287 Возвращает false
```

<a id="sym-49729"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::StopTemporaryWidgetPosition

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 290 · function

```
void UE::ControlRigEditor::FFlyoutOverlayManager::StopTemporaryWidgetPosition(bool bSkipHideEvenIfRequested)
```

AST · строки 290–304

```
292 Если (TemporaryMoveOperation)
294   Вызывает DragWidget->SetDragBoxPosition(TemporaryMoveOperation->RestorePosition)
296   Объявляет — const bool bHide = TemporaryMoveOperation->bHideWidgetAtEnd;
297   Вызывает TemporaryMoveOperation.Reset()
299   Если (bHide && !bSkipHideEvenIfRequested)
301     Вызывает HideWidget()
```

<a id="sym-49730"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::InternalPositionWidgetAt

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 306 · function

```
bool UE::ControlRigEditor::FFlyoutOverlayManager::InternalPositionWidgetAt(const FVector2f & InAbsoluteScreenPosition,bool bAllowCursorOutsideOfParent) const
```

AST · строки 306–344

```
308 Объявляет — const FVector2f LocalSize = DragWidget->GetTickSpaceGeometry().GetLocalSize();
309 Если (!ensure(!LocalSize.IsNearlyZero()))
311   Возвращает false
313 Объявляет — const FSlateLayoutTransform AbsoluteToWidget = DragWidget->GetTickSpaceGeometry().GetAccumulatedLayoutTransform().Inverse();
318 Объявляет — const FVector2f CursorPos = FSlateApplication::Get().GetCursorPos();
319 Объявляет — const FVector2f LocalNormalizedCursorPosition = AbsoluteToWidget.TransformPoint(CursorPos) / LocalSize;
320 Объявляет — const bool bClickedOutsideOfParent = LocalNormalizedCursorPosition.X < 0.f || LocalNormalizedCursorPosition.X > 1.f || LocalNormalizedCursorPosition.Y < 0.f || LocalNormalizedCursorPosition.Y > 1.f;
322 Если (bClickedOutsideOfParent && !bAllowCursorOutsideOfParent)
324   Возвращает false
327 Объявляет — const FVector2f ContentSize = ContentWidget->GetTickSpaceGeometry().GetAbsoluteSize();
328 Объявляет — const FVector2f AbsFinalPosition = InAbsoluteScreenPosition // Position center of content widget in at the mouse cursor. - FVector2f(0.5f, 0.5f) * ContentSize;
331 Объявляет — const FVector2f LocalFinalPosition = AbsoluteToWidget.TransformPoint(AbsFinalPosition);
335 Объявляет — const FVector2f NormalizedLocalCoords = FVector2f::Clamp(LocalFinalPosition / LocalSize, FVector2f::ZeroVector, FVector2f(1.f, 1.f));
336 Объявляет — const FVector2f OffsetTopLeftCorner = NormalizedLocalCoords * LocalSize;
339 Вызывает DragWidget->SetBoxHorizontalAlignment(HAlign_Left)
340 Вызывает DragWidget->SetBoxVerticalAlignment(VAlign_Top)
341 Вызывает DragWidget->SetBoxAlignmentOffset(OffsetTopLeftCorner)
343 Возвращает true
```

<a id="sym-49731"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::SaveWidgetState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 346 · function

```
void UE::ControlRigEditor::FFlyoutOverlayManager::SaveWidgetState() const
```

AST · строки 346–349

```
348 Вызывает SaveWidgetState(DragWidget->GetDragBoxPosition())
```

<a id="sym-49732"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::SaveWidgetState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 351 · function

```
void UE::ControlRigEditor::FFlyoutOverlayManager::SaveWidgetState(const FToolWidget_DragBoxPosition & InPosition) const
```

AST · строки 351–360

```
353 Если (Args.SaveStateDelegate.IsBound() && ensure(DragWidget) // Invariant: We don't expect anything to trigger calling SaveWidgetState while position is temporarily moved. && ensureAlways(!TemporaryMoveOperation))
357   Объявляет — const FToolWidget_FlyoutSavedState SavedState { InPosition, bShouldShowWidget };
358   Вызывает Args.SaveStateDelegate.Execute(SavedState)
```

<a id="sym-49733"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::CanDragWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 362 · function

```
bool UE::ControlRigEditor::FFlyoutOverlayManager::CanDragWidget() const
```

AST · строки 362–365

```
364 Возвращает !TemporaryMoveOperation.IsSet()
```

<a id="sym-49734"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::HandleMouseEnterContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 367 · function

```
void UE::ControlRigEditor::FFlyoutOverlayManager::HandleMouseEnterContent()
```

Передаёт управление UnsubdueContent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 367–370

```
369 Вызывает UnsubdueContent()
```

<a id="sym-49735"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::HandleMouseLeftContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 372 · function

```
void UE::ControlRigEditor::FFlyoutOverlayManager::HandleMouseLeftContent()
```

AST · строки 372–381

```
376 Если (!FSlateApplication::Get().AnyMenusVisible())
378   Вызывает OnMouseLeftContentDelegate.Broadcast()
379   Вызывает TrySubdueContent()
```

<a id="sym-49736"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::OnWindowDestroyed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.cpp, строка 383 · function

```
void UE::ControlRigEditor::FFlyoutOverlayManager::OnWindowDestroyed(const SWindow &)
```

AST · строки 383–397

```
387 Если (ContentWidget // ... the menu may be set up to not hide after you click something in it. That gives the user the chance to hover the content again and // e.g. click the combo button that opened the menu... && !ContentWidget->IsHovered() // ... and here we handle that it's not a sub-menu that was just closed. && !FSlateApplication::Get().AnyMenusVisible())
394   Вызывает OnMenuClosedWhileActiveDelegate.Broadcast()
395   Вызывает TrySubdueContent()
```

<a id="sym-49737"></a>

## UE::ControlRigEditor::ENUM_CLASS_FLAGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 35 · prototype

```
UE::ControlRigEditor::ENUM_CLASS_FLAGS(ETemporaryFlyoutPositionFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-49738"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::FFlyoutOverlayManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 56 · prototype

```
UE::ControlRigEditor::FFlyoutOverlayManager::FFlyoutOverlayManager(FFlyoutWidgetArgs InArgs)
```

[Разбор связанной реализации](symbols-0050.md#sym-49718)

<a id="sym-49739"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::~FFlyoutOverlayManager

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 57 · prototype

```
UE::ControlRigEditor::FFlyoutOverlayManager::~FFlyoutOverlayManager()
```

[Разбор связанной реализации](symbols-0050.md#sym-49719)

<a id="sym-49740"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::IsShowingWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 59 · function

```
bool UE::ControlRigEditor::FFlyoutOverlayManager::IsShowingWidget() const
```

AST · строки 59–59

```
59 Возвращает bShouldShowWidget
```

<a id="sym-49741"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::ToggleVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 60 · function

```
void UE::ControlRigEditor::FFlyoutOverlayManager::ToggleVisibility()
```

AST · строки 60–60

```
60 Если (IsShowingWidget())
60   Вызывает HideWidget()
60 Иначе
60   Вызывает ShowWidget()
```

<a id="sym-49742"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::ShowWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 61 · prototype

```
void UE::ControlRigEditor::FFlyoutOverlayManager::ShowWidget()
```

[Разбор связанной реализации](symbols-0050.md#sym-49720)

<a id="sym-49743"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::HideWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 62 · prototype

```
void UE::ControlRigEditor::FFlyoutOverlayManager::HideWidget()
```

[Разбор связанной реализации](symbols-0050.md#sym-49722)

<a id="sym-49744"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::DestroyWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 63 · prototype

```
void UE::ControlRigEditor::FFlyoutOverlayManager::DestroyWidget()
```

[Разбор связанной реализации](symbols-0050.md#sym-49723)

<a id="sym-49745"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::IsTemporarilyRepositioned

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 65 · function

```
bool UE::ControlRigEditor::FFlyoutOverlayManager::IsTemporarilyRepositioned() const
```

Возвращает результат TemporaryMoveOperation.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает TemporaryMoveOperation.IsSet()
```

<a id="sym-49746"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::TryTemporarilyPositionWidgetAtCursor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 72 · prototype

```
TSharedPtr<FFlyoutTemporaryPositionOverride> UE::ControlRigEditor::FFlyoutOverlayManager::TryTemporarilyPositionWidgetAtCursor(ETemporaryFlyoutPositionFlags InFlags=ETemporaryFlyoutPositionFlags::None)
```

[Разбор связанной реализации](symbols-0050.md#sym-49724)

Комментарий исходника

```
Positions the widget at the mouse cursor until the returned FFlyoutTemporaryPositionOverride is destroyed.

If the widget has never been painted, the repositioning happens next tick. In that case this returns a valid FFlyoutTemporaryPositionOverride
but that may end up being cancelled next tick (e.g. if the cursor is outside of the viewport).
```

<a id="sym-49747"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::TrySubdueContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 77 · prototype

```
void UE::ControlRigEditor::FFlyoutOverlayManager::TrySubdueContent(bool bForce=false) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49726)

Комментарий исходника

```
Subdues the content if allowed.
```

<a id="sym-49748"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::UnsubdueContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 79 · prototype

```
void UE::ControlRigEditor::FFlyoutOverlayManager::UnsubdueContent() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49727)

Комментарий исходника

```
Shows the content normally again.
```

<a id="sym-49749"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 82 · prototype

```
UE::ControlRigEditor::FFlyoutOverlayManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnVisibilityChanged,bool)
```

Явное объявление · строки 82–82

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVisibilityChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-49750"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::OnVisibilityChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 83 · function

```
FOnVisibilityChanged & UE::ControlRigEditor::FFlyoutOverlayManager::OnVisibilityChanged()
```

Границы Ctags · строки 83–83

```
83 Возвращает OnVisibilityChangedDelegate
```

<a id="sym-49751"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::OnMouseLeftContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 85 · function

```
FSimpleMulticastDelegate & UE::ControlRigEditor::FFlyoutOverlayManager::OnMouseLeftContent()
```

Границы Ctags · строки 85–85

```
85 Возвращает OnMouseLeftContentDelegate
```

<a id="sym-49752"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::OnMenuClosedWhileActive

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 87 · function

```
FSimpleMulticastDelegate & UE::ControlRigEditor::FFlyoutOverlayManager::OnMenuClosedWhileActive()
```

Границы Ctags · строки 87–87

```
87 Возвращает OnMenuClosedWhileActiveDelegate
```

<a id="sym-49753"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::FTemporaryMoveData::FTemporaryMoveData

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 110 · function

```
UE::ControlRigEditor::FFlyoutOverlayManager::FTemporaryMoveData::FTemporaryMoveData(const FToolWidget_DragBoxPosition & InRestorePosition,bool bHideWidgetAtEnd)
```

AST · строки 110–112

```
111 Инициализирует — : RestorePosition(InRestorePosition), bHideWidgetAtEnd(bHideWidgetAtEnd)
112 Пустое тело функции.
```

<a id="sym-49754"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::TemporarilyMoveWidgetToCursor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 126 · prototype

```
bool UE::ControlRigEditor::FFlyoutOverlayManager::TemporarilyMoveWidgetToCursor(ETemporaryFlyoutPositionFlags InFlags)
```

[Разбор связанной реализации](symbols-0050.md#sym-49728)

Комментарий исходника

```
Moves the widget to the cursor until the cursor leaves the widget bounds. After leaving the widget bounds, move the widget back to where it was.
```

<a id="sym-49755"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::StopTemporaryWidgetPosition

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 128 · prototype

```
void UE::ControlRigEditor::FFlyoutOverlayManager::StopTemporaryWidgetPosition(bool bSkipHideEvenIfRequested=false)
```

[Разбор связанной реализации](symbols-0050.md#sym-49729)

Комментарий исходника

```
Moves the widget back to its original position.
```

<a id="sym-49756"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::InternalPositionWidgetAt

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 137 · prototype

```
bool UE::ControlRigEditor::FFlyoutOverlayManager::InternalPositionWidgetAt(const FVector2f & InAbsoluteScreenPosition,bool bAllowCursorOutsideOfParent=false) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49730)

Комментарий исходника

```
Places the widget at the given position. If the position is outside the viewport bounds, nothing happens.

@param bAllowCursorOutsideOfParent If true, InAbsoluteScreenPosition is snapped to the parent widget draw space.
If false, nothing happens if the user clicks outside.
@return Whether the widget was moved.
```

<a id="sym-49757"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::SaveWidgetState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 140 · prototype

```
void UE::ControlRigEditor::FFlyoutOverlayManager::SaveWidgetState() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49731)

Комментарий исходника

```
Saves the current widget state, if supported.
```

<a id="sym-49758"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::SaveWidgetState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 141 · prototype

```
void UE::ControlRigEditor::FFlyoutOverlayManager::SaveWidgetState(const FToolWidget_DragBoxPosition & InPosition) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49732)

<a id="sym-49759"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::CanDragWidget

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 143 · prototype

```
bool UE::ControlRigEditor::FFlyoutOverlayManager::CanDragWidget() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49733)

Комментарий исходника

```
@return Whether to allow the content widget to be dragged. False while the widget is temporarily moved.
```

<a id="sym-49760"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::HandleMouseEnterContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 146 · prototype

```
void UE::ControlRigEditor::FFlyoutOverlayManager::HandleMouseEnterContent()
```

[Разбор связанной реализации](symbols-0050.md#sym-49734)

Комментарий исходника

```
Invokes when the mouse hovers the content area.
```

<a id="sym-49761"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::HandleMouseLeftContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 148 · prototype

```
void UE::ControlRigEditor::FFlyoutOverlayManager::HandleMouseLeftContent()
```

[Разбор связанной реализации](symbols-0050.md#sym-49735)

Комментарий исходника

```
Invoked when the mouse has left the content area.
```

<a id="sym-49762"></a>

## UE::ControlRigEditor::FFlyoutOverlayManager::OnWindowDestroyed

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutOverlayManager.h, строка 156 · prototype

```
void UE::ControlRigEditor::FFlyoutOverlayManager::OnWindowDestroyed(const SWindow &)
```

[Разбор связанной реализации](symbols-0050.md#sym-49736)

Комментарий исходника

```
Used to detect when menu window is destroyed, so we can subdue the content widget.

This is called shortly after FSlateApplication::OnMenuBeingDestroyed; during OnMenuBeingDestroyed, FSlateApplication::AnyMenusVisible still
returns true broadcast timing. OnWindowDestroyed is called right after, when AnyMenusVisible returns the updated value.
```

<a id="sym-49763"></a>

## UE::ControlRigEditor::DECLARE_DELEGATE_OneParam

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutSavedState.h, строка 27 · prototype

```
UE::ControlRigEditor::DECLARE_DELEGATE_OneParam(FSaveFlyoutState,FFlyoutSavedState)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FSaveFlyoutState,FFlyoutSavedState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-49764"></a>

## UE::ControlRigEditor::FFlyoutWidgetArgs::FFlyoutWidgetArgs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutWidgetArgs.h, строка 23 · function

```
UE::ControlRigEditor::FFlyoutWidgetArgs::FFlyoutWidgetArgs(FGetFlyoutWidgetContent InGetWidgetDelegate,const TSharedRef<IWidgetHost> & InWidgetHost)
```

AST · строки 23–31

```
27 Инициализирует — : GetWidgetDelegate(MoveTemp(InGetWidgetDelegate)) , WidgetHost(InWidgetHost)
30 Вызывает check(GetWidgetDelegate.IsBound())
```

<a id="sym-49765"></a>

## UE::ControlRigEditor::FFlyoutWidgetArgs::__anonff03dbb10102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutWidgetArgs.h, строка 38 · function

```
UE::ControlRigEditor::FFlyoutWidgetArgs::__anonff03dbb10102
```

Лямбда AST · строки 38–38

```
38 Захват лямбды — [InContentWidget]
38 Возвращает InContentWidget
```

<a id="sym-49766"></a>

## UE::ControlRigEditor::FFlyoutWidgetArgs::FFlyoutWidgetArgs

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutWidgetArgs.h, строка 33 · function

```
UE::ControlRigEditor::FFlyoutWidgetArgs::FFlyoutWidgetArgs(const TSharedRef<SWidget> & InContentWidget,const TSharedRef<IWidgetHost> & InWidgetHost)
```

AST · строки 33–41

```
37 Инициализирует — : FFlyoutWidgetArgs( FGetFlyoutWidgetContent::CreateLambda([InContentWidget]{ return InContentWidget; }), InWidgetHost )
41 Пустое тело функции.
```

<a id="sym-49767"></a>

## UE::ControlRigEditor::FFlyoutWidgetArgs::SetStateToRestoreFrom

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutWidgetArgs.h, строка 43 · function

```
FFlyoutWidgetArgs & UE::ControlRigEditor::FFlyoutWidgetArgs::SetStateToRestoreFrom(FFlyoutSavedState InState)
```

Границы Ctags · строки 43–43

```
43 Записывает в StateToRestoreFrom значение InState
43 Возвращает *this
```

<a id="sym-49768"></a>

## UE::ControlRigEditor::FFlyoutWidgetArgs::SetSaveStateDelegate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutWidgetArgs.h, строка 44 · function

```
FFlyoutWidgetArgs & UE::ControlRigEditor::FFlyoutWidgetArgs::SetSaveStateDelegate(FSaveFlyoutState InDelegate)
```

Границы Ctags · строки 44–44

```
44 Записывает в SaveStateDelegate значение MoveTemp(InDelegate)
44 Возвращает *this
```

<a id="sym-49769"></a>

## UE::ControlRigEditor::FFlyoutWidgetArgs::SetCanSubdue

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutWidgetArgs.h, строка 45 · function

```
FFlyoutWidgetArgs & UE::ControlRigEditor::FFlyoutWidgetArgs::SetCanSubdue(TAttribute<bool> InCanSubdueAttr)
```

Границы Ctags · строки 45–45

```
45 Записывает в CanSubdueAttr значение MoveTemp(InCanSubdueAttr)
45 Возвращает *this
```

<a id="sym-49770"></a>

## UE::ControlRigEditor::FFlyoutWidgetArgs::SetSubduedOpacity

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutWidgetArgs.h, строка 46 · function

```
FFlyoutWidgetArgs & UE::ControlRigEditor::FFlyoutWidgetArgs::SetSubduedOpacity(TAttribute<FLinearColor> InTintAttr)
```

Границы Ctags · строки 46–46

```
46 Записывает в SubduedTintAttr значение MoveTemp(InTintAttr)
46 Возвращает *this
```

<a id="sym-49771"></a>

## UE::ControlRigEditor::FFlyoutWidgetArgs::SetAbsOffsetFromCursor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/FlyoutWidgetArgs.h, строка 47 · function

```
FFlyoutWidgetArgs & UE::ControlRigEditor::FFlyoutWidgetArgs::SetAbsOffsetFromCursor(TAttribute<FVector2f> InOffsetAttr)
```

Границы Ctags · строки 47–47

```
47 Записывает в AbsOffsetFromCursorAttr значение MoveTemp(InOffsetAttr)
47 Возвращает *this
```

<a id="sym-49772"></a>

## UE::ControlRigEditor::IWidgetHost::AddWidgetToHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Host/IWidgetHost.h, строка 17 · prototype

```
void UE::ControlRigEditor::IWidgetHost::AddWidgetToHost(const TSharedRef<SWidget> & Widget)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-49773"></a>

## UE::ControlRigEditor::IWidgetHost::RemoveWidgetFromHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Host/IWidgetHost.h, строка 20 · prototype

```
void UE::ControlRigEditor::IWidgetHost::RemoveWidgetFromHost()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-49774"></a>

## UE::ControlRigEditor::IWidgetHost::~IWidgetHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Host/IWidgetHost.h, строка 22 · prototype

```
UE::ControlRigEditor::IWidgetHost::~IWidgetHost()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-49775"></a>

## UE::ControlRigEditor::FToolkitBasedWidgetHost::FToolkitBasedWidgetHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Host/ToolkitBasedWidgetHost.cpp, строка 9 · function

```
UE::ControlRigEditor::FToolkitBasedWidgetHost::FToolkitBasedWidgetHost(const TSharedRef<IToolkitHost> & InToolkitHost)
```

AST · строки 9–13

```
10 Инициализирует — : ToolkitHost(InToolkitHost)
12 Вызывает ToolkitHost->OnActiveViewportChanged().AddRaw(this, &FToolkitBasedWidgetHost::OnActiveViewportChanged)
```

<a id="sym-49776"></a>

## UE::ControlRigEditor::FToolkitBasedWidgetHost::~FToolkitBasedWidgetHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Host/ToolkitBasedWidgetHost.cpp, строка 15 · function

```
UE::ControlRigEditor::FToolkitBasedWidgetHost::~FToolkitBasedWidgetHost()
```

AST · строки 15–18

```
17 Вызывает ToolkitHost->OnActiveViewportChanged().RemoveAll(this)
```

<a id="sym-49777"></a>

## UE::ControlRigEditor::FToolkitBasedWidgetHost::AddWidgetToHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Host/ToolkitBasedWidgetHost.cpp, строка 20 · function

```
void UE::ControlRigEditor::FToolkitBasedWidgetHost::AddWidgetToHost(const TSharedRef<SWidget> & Widget)
```

AST · строки 20–25

```
22 Вызывает ensure(!HostedWidget.IsValid())
23 Записывает в HostedWidget значение Widget
24 Вызывает ToolkitHost->AddViewportOverlayWidget(Widget)
```

<a id="sym-49778"></a>

## UE::ControlRigEditor::FToolkitBasedWidgetHost::RemoveWidgetFromHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Host/ToolkitBasedWidgetHost.cpp, строка 27 · function

```
void UE::ControlRigEditor::FToolkitBasedWidgetHost::RemoveWidgetFromHost()
```

AST · строки 27–34

```
29 Если (ensure(HostedWidget))
31   Вызывает ToolkitHost->RemoveViewportOverlayWidget(HostedWidget.ToSharedRef())
33 Вызывает HostedWidget.Reset()
```

<a id="sym-49779"></a>

## UE::ControlRigEditor::FToolkitBasedWidgetHost::OnActiveViewportChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Host/ToolkitBasedWidgetHost.cpp, строка 36 · function

```
void UE::ControlRigEditor::FToolkitBasedWidgetHost::OnActiveViewportChanged(TSharedPtr<IAssetViewport> OldViewport,TSharedPtr<IAssetViewport> NewViewport) const
```

AST · строки 36–43

```
38 Если (HostedWidget)
40   Вызывает ToolkitHost->RemoveViewportOverlayWidget(HostedWidget.ToSharedRef(), OldViewport)
41   Вызывает ToolkitHost->AddViewportOverlayWidget(HostedWidget.ToSharedRef(), NewViewport)
```

<a id="sym-49780"></a>

## UE::ControlRigEditor::FToolkitBasedWidgetHost::FToolkitBasedWidgetHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Host/ToolkitBasedWidgetHost.h, строка 19 · prototype

```
UE::ControlRigEditor::FToolkitBasedWidgetHost::FToolkitBasedWidgetHost(const TSharedRef<IToolkitHost> & InToolkitHost)
```

[Разбор связанной реализации](symbols-0050.md#sym-49775)

<a id="sym-49781"></a>

## UE::ControlRigEditor::FToolkitBasedWidgetHost::AddWidgetToHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Host/ToolkitBasedWidgetHost.h, строка 23 · prototype

```
void UE::ControlRigEditor::FToolkitBasedWidgetHost::AddWidgetToHost(const TSharedRef<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-0050.md#sym-49777)

Комментарий исходника

```
~ Begin IWidgetHost Interface
```

<a id="sym-49782"></a>

## UE::ControlRigEditor::FToolkitBasedWidgetHost::RemoveWidgetFromHost

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Host/ToolkitBasedWidgetHost.h, строка 24 · prototype

```
void UE::ControlRigEditor::FToolkitBasedWidgetHost::RemoveWidgetFromHost()
```

[Разбор связанной реализации](symbols-0050.md#sym-49778)

<a id="sym-49783"></a>

## UE::ControlRigEditor::FToolkitBasedWidgetHost::OnActiveViewportChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/Host/ToolkitBasedWidgetHost.h, строка 36 · prototype

```
void UE::ControlRigEditor::FToolkitBasedWidgetHost::OnActiveViewportChanged(TSharedPtr<IAssetViewport> OldViewport,TSharedPtr<IAssetViewport> NewViewport) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49779)

Комментарий исходника

```
Moves HostedWidget to the new viewport.
```

<a id="sym-49784"></a>

## UE::ControlRigEditor::FFlyoutTemporaryPositionOverride::FFlyoutTemporaryPositionOverride

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/TemporaryPositionOverride.cpp, строка 9 · function

```
UE::ControlRigEditor::FFlyoutTemporaryPositionOverride::FFlyoutTemporaryPositionOverride(FPrivateToken,FFlyoutOverlayManager & InManager)
```

AST · строки 9–11

```
10 Инициализирует — : ManagerToRestore(&InManager)
11 Пустое тело функции.
```

<a id="sym-49785"></a>

## UE::ControlRigEditor::FFlyoutTemporaryPositionOverride::FFlyoutTemporaryPositionOverride

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/TemporaryPositionOverride.cpp, строка 13 · function

```
UE::ControlRigEditor::FFlyoutTemporaryPositionOverride::FFlyoutTemporaryPositionOverride(FFlyoutTemporaryPositionOverride && Other)
```

AST · строки 13–17

```
14 Инициализирует — : ManagerToRestore(Other.ManagerToRestore)
16 Вызывает Other.Cancel()
```

<a id="sym-49786"></a>

## UE::ControlRigEditor::FFlyoutTemporaryPositionOverride::~FFlyoutTemporaryPositionOverride

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/TemporaryPositionOverride.cpp, строка 19 · function

```
UE::ControlRigEditor::FFlyoutTemporaryPositionOverride::~FFlyoutTemporaryPositionOverride()
```

AST · строки 19–25

```
21 Если (ManagerToRestore)
23   Вызывает ManagerToRestore->StopTemporaryWidgetPosition()
```

<a id="sym-49787"></a>

## UE::ControlRigEditor::FFlyoutTemporaryPositionOverride::FPrivateToken::FPrivateToken

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/TemporaryPositionOverride.h, строка 15 · prototype

```
UE::ControlRigEditor::FFlyoutTemporaryPositionOverride::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-49788"></a>

## UE::ControlRigEditor::FFlyoutTemporaryPositionOverride::Cancel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/TemporaryPositionOverride.h, строка 20 · function

```
void UE::ControlRigEditor::FFlyoutTemporaryPositionOverride::Cancel()
```

Выполняет присваивание ManagerToRestore из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–20

```
20 Записывает в ManagerToRestore значение nullptr
```

<a id="sym-49789"></a>

## UE::ControlRigEditor::FFlyoutTemporaryPositionOverride::IsCancelled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/TemporaryPositionOverride.h, строка 21 · function

```
bool UE::ControlRigEditor::FFlyoutTemporaryPositionOverride::IsCancelled() const
```

Результат определяет оператор == для левого операнда ManagerToRestore и правого операнда nullptr.

AST · строки 21–21

```
21 Возвращает ManagerToRestore == nullptr
```

<a id="sym-49790"></a>

## UE::ControlRigEditor::FFlyoutTemporaryPositionOverride::FFlyoutTemporaryPositionOverride

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/TemporaryPositionOverride.h, строка 25 · prototype

```
UE::ControlRigEditor::FFlyoutTemporaryPositionOverride::FFlyoutTemporaryPositionOverride(FPrivateToken,FFlyoutOverlayManager & InManager)
```

[Разбор связанной реализации](symbols-0050.md#sym-49784)

<a id="sym-49791"></a>

## UE::ControlRigEditor::FFlyoutTemporaryPositionOverride::FFlyoutTemporaryPositionOverride

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/TemporaryPositionOverride.h, строка 26 · prototype

```
UE::ControlRigEditor::FFlyoutTemporaryPositionOverride::FFlyoutTemporaryPositionOverride(FFlyoutTemporaryPositionOverride && Other)
```

[Разбор связанной реализации](symbols-0050.md#sym-49785)

<a id="sym-49792"></a>

## UE::ControlRigEditor::FFlyoutTemporaryPositionOverride::operator =

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/TemporaryPositionOverride.h, строка 27 · prototype

```
FFlyoutTemporaryPositionOverride & UE::ControlRigEditor::FFlyoutTemporaryPositionOverride::operator =(FFlyoutTemporaryPositionOverride && Other)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-49793"></a>

## UE::ControlRigEditor::FFlyoutTemporaryPositionOverride::~FFlyoutTemporaryPositionOverride

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Flyout/TemporaryPositionOverride.h, строка 29 · prototype

```
UE::ControlRigEditor::FFlyoutTemporaryPositionOverride::~FFlyoutTemporaryPositionOverride()
```

[Разбор связанной реализации](symbols-0050.md#sym-49786)

<a id="sym-49794"></a>

## UE::ControlRigEditor::DetermineInitialSpacePickerSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/RigEditModeUtils.cpp, строка 10 · function

```
FInitialSpacePickerSelection UE::ControlRigEditor::DetermineInitialSpacePickerSelection(FControlRigEditMode & InEditMode)
```

AST · строки 10–31

```
12 Объявляет — TMap<UControlRig*, TArray<FRigElementKey>> RigToControlsMap;
13 Вызывает InEditMode.GetAllSelectedControls(RigToControlsMap)
15 Объявляет — FInitialSpacePickerSelection Result;
16 Вызывает Algo::TransformIf(RigToControlsMap, Result.WeakHierarchyToControlsMap, [](const TTuple<UControlRig*, TArray<FRigElementKey>>& RigToControlPair) { return RigToControlPair.Key && RigToControlPair.Key->GetHierarchy(); }, [](const TTuple<UControlRig*, TArray<FRigElementKey>>& RigToControlPair) { return MakeTuple( TWeakObjectPtr<URigHierarchy>(RigToControlPair.Key->GetHierarchy()), RigToControlPair.Value); })
30 Возвращает Result
```

<a id="sym-49795"></a>

## UE::ControlRigEditor::DetermineInitialSpacePickerSelection::__anon6334a0440102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/RigEditModeUtils.cpp, строка 18 · function

```
UE::ControlRigEditor::DetermineInitialSpacePickerSelection::__anon6334a0440102(const TTuple<UControlRig*, TArray<FRigElementKey>>& RigToControlPair)
```

Лямбда AST · строки 18–22

```
17 Захват лямбды — []
19 Возвращает RigToControlPair.Key && RigToControlPair.Key->GetHierarchy()
```

<a id="sym-49796"></a>

## UE::ControlRigEditor::DetermineInitialSpacePickerSelection::__anon6334a0440202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/RigEditModeUtils.cpp, строка 24 · function

```
UE::ControlRigEditor::DetermineInitialSpacePickerSelection::__anon6334a0440202(const TTuple<UControlRig*, TArray<FRigElementKey>>& RigToControlPair)
```

Лямбда AST · строки 24–28

```
23 Захват лямбды — []
25 Возвращает MakeTuple( TWeakObjectPtr<URigHierarchy>(RigToControlPair.Key->GetHierarchy()), RigToControlPair.Value)
```

<a id="sym-49797"></a>

## UE::ControlRigEditor::FInitialSpacePickerSelection::IsValid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/RigEditModeUtils.h, строка 24 · function

```
bool UE::ControlRigEditor::FInitialSpacePickerSelection::IsValid() const
```

AST · строки 24–24

```
24 Возвращает !WeakHierarchyToControlsMap.IsEmpty()
```

<a id="sym-49798"></a>

## UE::ControlRigEditor::DetermineInitialSpacePickerSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/RigEditModeUtils.h, строка 28 · prototype

```
FInitialSpacePickerSelection UE::ControlRigEditor::DetermineInitialSpacePickerSelection(FControlRigEditMode & InEditMode)
```

[Разбор связанной реализации](symbols-0050.md#sym-49794)

Комментарий исходника

```
@return The initial hierarchy and controls to select when constructing SRigSpaceEditor.
```

<a id="sym-49799"></a>

## UE::ControlRigEditor::GetCurveEditorFromSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/SequencerUtils.cpp, строка 10 · function

```
TSharedPtr<FCurveEditor> UE::ControlRigEditor::GetCurveEditorFromSequencer(const TSharedPtr<ISequencer> & InSequencer)
```

AST · строки 10–20

```
12 Если (!InSequencer)
14   Возвращает nullptr
17 Объявляет — const TSharedPtr<Sequencer::FSequencerEditorViewModel> SequencerViewModel = InSequencer->GetViewModel();
18 Объявляет — const Sequencer::FCurveEditorExtension* CurveEditorExtension = SequencerViewModel->CastDynamic<Sequencer::FCurveEditorExtension>();
19 Возвращает ensure(CurveEditorExtension) ? CurveEditorExtension->GetCurveEditor() : nullptr
```

<a id="sym-49800"></a>

## UE::ControlRigEditor::GetCurveEditorFromSequencer

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/SequencerUtils.h, строка 13 · prototype

```
TSharedPtr<FCurveEditor> UE::ControlRigEditor::GetCurveEditorFromSequencer(const TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0050.md#sym-49799)

Комментарий исходника

```
@return The curve editor used by sequencer
```

<a id="sym-49801"></a>

## UE::ControlRigEditor::InlineTabPanel::Transform

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/SInlineTabPanel.cpp, строка 18 · function

```
TArray<FTabEntry> UE::ControlRigEditor::InlineTabPanel::Transform(TConstArrayView<FInlineTabArgs> InArgs,const TSharedRef<SInlineTabPanel> & This)
```

AST · строки 18–66

```
20 Объявляет — const int32 Num = InArgs.Num();
22 Объявляет — TArray<FTabEntry> Result;
23 Вызывает Result.Reserve(Num)
25 Цикл — for (int32 Index = 0; Index < Num; ++Index)
27   Объявляет — const FInlineTabArgs& CurrentArgs = InArgs[Index];
29   Вызывает Result.Emplace()
30   Объявляет — FTabEntry& Entry = Result[Index];
32   Записывает в Entry.MinButtonSlotWidth значение 50.f
33   Записывает в Entry.ButtonContent.Widget значение SNew(SHorizontalBox) .ToolTipText(CurrentArgs.ToolTipText) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Visibility(CurrentArgs.Icon.IsSet() ? EVisibility::HitTestInvisible : EVisibility::Collapsed) .Image(CurrentArgs.Icon.GetIcon()) ] +SHorizontalBox::Slot() .FillContentWidth(1.f) // Reduce text desired size when user resizes button to be narrow... .MinWidth(20.f) // ... but force enough space to show the first letter ... .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(CurrentArgs.Label) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) // ... and cut off the rest of the text when there's not enough space ]
55   Вызывает Entry.OnTabSelected.BindLambda([Index, WeakOwnerPanel = This.ToWeakPtr(), Delegate = CurrentArgs.OnTabSelected]() { if (const TSharedPtr<SInlineTabPanel> OwnerPin = WeakOwnerPanel.Pin()) { OwnerPin->SwitchToTab(Index); Delegate.ExecuteIfBound(); } })
65 Возвращает Result
```

<a id="sym-49802"></a>

## UE::ControlRigEditor::InlineTabPanel::Transform::__anonf35760650102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/SInlineTabPanel.cpp, строка 56 · function

```
UE::ControlRigEditor::InlineTabPanel::Transform::__anonf35760650102()
```

Лямбда AST · строки 56–62

```
55 Захват лямбды — [Index, WeakOwnerPanel = This.ToWeakPtr(), Delegate = CurrentArgs.OnTabSelected]
57 Если (const TSharedPtr<SInlineTabPanel> OwnerPin = WeakOwnerPanel.Pin())
59   Вызывает OwnerPin->SwitchToTab(Index)
60   Вызывает Delegate.ExecuteIfBound()
```

<a id="sym-49803"></a>

## UE::ControlRigEditor::SInlineTabPanel::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/SInlineTabPanel.cpp, строка 69 · function

```
void UE::ControlRigEditor::SInlineTabPanel::Construct(const FArguments & InArgs)
```

AST · строки 69–116

```
71 Операция — ChildSlot [ SNew(SVerticalBox) // Toolbar +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) .Padding(0.0f) [ SAssignNew(TabArea, STabArea) .Tabs(InlineTabPanel::Transform(InArgs._Tabs, SharedThis(this))) .ActiveTabIndex(InArgs._ActiveTabIndex) .Padding(InArgs._Padding) ] ] // Separate the tabs & content +SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ SNew(SSeparator) ] // Tabs +SVerticalBox::Slot() .FillHeight(1.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(TabContentSwitcher, SWidgetSwitcher) ] ]
108 Цикл — for (int32 Index = 0; Index < InArgs._Tabs.Num(); ++Index)
110   Объявляет — const FInlineTabArgs& TabArgs = InArgs._Tabs[Index];
111   Операция — TabContentSwitcher->AddSlot() [ TabArgs.Content.Widget ]
```

<a id="sym-49804"></a>

## UE::ControlRigEditor::SInlineTabPanel::SwitchToTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/SInlineTabPanel.cpp, строка 118 · function

```
void UE::ControlRigEditor::SInlineTabPanel::SwitchToTab(int32 InIndex) const
```

AST · строки 118–125

```
120 Если (ensure(InIndex >= 0 && InIndex < TabContentSwitcher->GetNumWidgets()))
122   Вызывает TabArea->SetButtonActivated(InIndex)
123   Вызывает TabContentSwitcher->SetActiveWidgetIndex(InIndex)
```

<a id="sym-49805"></a>

## UE::ControlRigEditor::FInlineTabArgs::SetLabel

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/SInlineTabPanel.h, строка 32 · function

```
FInlineTabArgs & UE::ControlRigEditor::FInlineTabArgs::SetLabel(TAttribute<FText> InLabel)
```

Границы Ctags · строки 32–32

```
32 Записывает в Label значение MoveTemp(InLabel)
32 Возвращает *this
```

<a id="sym-49806"></a>

## UE::ControlRigEditor::FInlineTabArgs::SetToolTipText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/SInlineTabPanel.h, строка 33 · function

```
FInlineTabArgs & UE::ControlRigEditor::FInlineTabArgs::SetToolTipText(TAttribute<FText> InToolTipText)
```

Границы Ctags · строки 33–33

```
33 Записывает в ToolTipText значение MoveTemp(InToolTipText)
33 Возвращает *this
```

<a id="sym-49807"></a>

## UE::ControlRigEditor::FInlineTabArgs::SetIcon

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/SInlineTabPanel.h, строка 34 · function

```
FInlineTabArgs & UE::ControlRigEditor::FInlineTabArgs::SetIcon(const FSlateIcon & InIcon)
```

Границы Ctags · строки 34–34

```
34 Записывает в Icon значение InIcon
34 Возвращает *this
```

<a id="sym-49808"></a>

## UE::ControlRigEditor::FInlineTabArgs::SetContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/SInlineTabPanel.h, строка 35 · function

```
FInlineTabArgs & UE::ControlRigEditor::FInlineTabArgs::SetContent(TAlwaysValidWidget InWidget)
```

Границы Ctags · строки 35–35

```
35 Записывает в Content значение MoveTemp(InWidget)
35 Возвращает *this
```

<a id="sym-49809"></a>

## UE::ControlRigEditor::FInlineTabArgs::SetContent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/SInlineTabPanel.h, строка 36 · function

```
FInlineTabArgs & UE::ControlRigEditor::FInlineTabArgs::SetContent(const TSharedRef<SWidget> & InWidget)
```

Границы Ctags · строки 36–36

```
36 Записывает в Content.Widget значение InWidget
36 Возвращает *this
```

<a id="sym-49810"></a>

## UE::ControlRigEditor::FInlineTabArgs::SetOnTabSelected

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/SInlineTabPanel.h, строка 37 · function

```
FInlineTabArgs & UE::ControlRigEditor::FInlineTabArgs::SetOnTabSelected(FSimpleDelegate InOnTabSelected)
```

Границы Ctags · строки 37–37

```
37 Записывает в OnTabSelected значение MoveTemp(InOnTabSelected)
37 Возвращает *this
```

<a id="sym-49811"></a>

## UE::ControlRigEditor::SInlineTabPanel::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/SInlineTabPanel.h, строка 51 · function

```
UE::ControlRigEditor::SInlineTabPanel::SLATE_BEGIN_ARGS(SInlineTabPanel)
```

AST · строки 51–54

```
52 Инициализирует — : _ActiveTabIndex(0) , _Padding(3.f)
54 Пустое тело функции.
```

<a id="sym-49812"></a>

## UE::ControlRigEditor::SInlineTabPanel::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/SInlineTabPanel.h, строка 57 · prototype

```
UE::ControlRigEditor::SInlineTabPanel::SLATE_ARGUMENT(TArray<FInlineTabArgs>,Tabs)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The tabs to create
```

<a id="sym-49813"></a>

## UE::ControlRigEditor::SInlineTabPanel::SwitchToTab

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/SInlineTabPanel.h, строка 68 · prototype

```
void UE::ControlRigEditor::SInlineTabPanel::SwitchToTab(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49804)

Комментарий исходника

```
Shows the content of the specified tab index.
```

<a id="sym-49814"></a>

## UE::ControlRigEditor::STabArea::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/STabArea.cpp, строка 11 · function

```
void UE::ControlRigEditor::STabArea::Construct(const FArguments & InArgs)
```

AST · строки 11–49

```
13 Объявляет — const TSharedRef<SHorizontalBox> Content = SNew(SHorizontalBox);
14 Перебор — for (const FTabEntry& Entry : InArgs._Tabs)
16   Объявляет — const int32 ButtonIndex = TabButtons.Num();
18   Объявляет — TSharedPtr<STabButton> Button;
19   Операция — Content->AddSlot() .Padding(InArgs._Padding) .FillContentWidth(1.f) // This causes all buttons have the same width and grow until all their desired sizes have been reached. .MinWidth(Entry.MinButtonSlotWidth) [ SAssignNew(Button, STabButton) .OnActivated_Lambda([this, OnTabSelected = Entry.OnTabSelected, ButtonIndex]() { OnButtonActivated(ButtonIndex); OnTabSelected.ExecuteIfBound(); }) [ Entry.ButtonContent.Widget ] ]
35   Вызывает TabButtons.Emplace(Button.ToSharedRef())
38 Если (ensure(TabButtons.IsValidIndex(InArgs._ActiveTabIndex)))
40   Вызывает TabButtons[InArgs._ActiveTabIndex]->Activate()
43 Операция — ChildSlot // The buttons should be centered (i.e. padd equally on left and right if there's space left over) .HAlign(HAlign_Center) [ Content ]
```

<a id="sym-49815"></a>

## UE::ControlRigEditor::STabArea::Construct::__anon927c584f0102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/STabArea.cpp, строка 26 · function

```
UE::ControlRigEditor::STabArea::Construct::__anon927c584f0102()
```

Лямбда AST · строки 26–29

```
25 Захват лямбды — [this, OnTabSelected = Entry.OnTabSelected, ButtonIndex]
27 Вызывает OnButtonActivated(ButtonIndex)
28 Вызывает OnTabSelected.ExecuteIfBound()
```

<a id="sym-49816"></a>

## UE::ControlRigEditor::STabArea::SetButtonActivated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/STabArea.cpp, строка 51 · function

```
void UE::ControlRigEditor::STabArea::SetButtonActivated(int32 ButtonIndex)
```

AST · строки 51–58

```
53 Если (ensure(TabButtons.IsValidIndex(ButtonIndex)))
55   Вызывает TabButtons[ButtonIndex]->Activate()
56   Вызывает OnButtonActivated(ButtonIndex)
```

<a id="sym-49817"></a>

## UE::ControlRigEditor::STabArea::OnButtonActivated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/STabArea.cpp, строка 60 · function

```
void UE::ControlRigEditor::STabArea::OnButtonActivated(int32 ButtonIndex)
```

AST · строки 60–69

```
62 Цикл — for (int32 i = 0; i < TabButtons.Num(); ++i)
64   Если (ButtonIndex != i)
66     Вызывает TabButtons[i]->Deactivate()
```

<a id="sym-49818"></a>

## UE::ControlRigEditor::STabArea::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/STabArea.h, строка 29 · function

```
UE::ControlRigEditor::STabArea::SLATE_BEGIN_ARGS(STabArea)
```

AST · строки 29–32

```
30 Инициализирует — : _ActiveTabIndex(0) , _Padding(3.f)
32 Пустое тело функции.
```

<a id="sym-49819"></a>

## UE::ControlRigEditor::STabArea::SLATE_ARGUMENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/STabArea.h, строка 34 · prototype

```
UE::ControlRigEditor::STabArea::SLATE_ARGUMENT(TArray<FTabEntry>,Tabs)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The tabs to create
```

<a id="sym-49820"></a>

## UE::ControlRigEditor::STabArea::SetButtonActivated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/STabArea.h, строка 45 · prototype

```
void UE::ControlRigEditor::STabArea::SetButtonActivated(int32 ButtonIndex)
```

[Разбор связанной реализации](symbols-0050.md#sym-49816)

Комментарий исходника

```
Informs the owning view has manually changed to the content displayed by ButtonIndex. Make the button appear selected.
```

<a id="sym-49821"></a>

## UE::ControlRigEditor::STabArea::OnButtonActivated

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/STabArea.h, строка 53 · prototype

```
void UE::ControlRigEditor::STabArea::OnButtonActivated(int32 ButtonIndex)
```

[Разбор связанной реализации](symbols-0050.md#sym-49817)

Комментарий исходника

```
Called when the button at TabButtons[ButtonIndex] is activated.
```

<a id="sym-49822"></a>

## UE::ControlRigEditor::STabButton::Construct

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/STabButton.cpp, строка 10 · function

```
void UE::ControlRigEditor::STabButton::Construct(const FArguments & InArgs)
```

AST · строки 10–24

```
12 Записывает в OnActivatedDelegate значение InArgs._OnActivated
14 Операция — ChildSlot [ SNew(SCheckBox) .Style(FControlRigEditorStyle::Get(), TEXT("ControlRig.TabButton")) .IsChecked(this, &STabButton::IsChecked) .OnCheckStateChanged(this, &STabButton::OnButtonClicked) [ InArgs._ButtonContent.Widget ] ]
```

<a id="sym-49823"></a>

## UE::ControlRigEditor::STabButton::IsChecked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/STabButton.cpp, строка 26 · function

```
ECheckBoxState UE::ControlRigEditor::STabButton::IsChecked() const
```

Выбирает возвращаемое выражение по условию bIsActive. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 26–29

```
28 Возвращает bIsActive ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-49824"></a>

## UE::ControlRigEditor::STabButton::OnButtonClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/STabButton.cpp, строка 31 · function

```
void UE::ControlRigEditor::STabButton::OnButtonClicked(ECheckBoxState NewState)
```

AST · строки 31–38

```
33 Если (!bIsActive)
35   Записывает в bIsActive значение true
36   Вызывает OnActivatedDelegate.ExecuteIfBound()
```

<a id="sym-49825"></a>

## UE::ControlRigEditor::STabButton::SLATE_BEGIN_ARGS

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/STabButton.h, строка 18 · function

```
UE::ControlRigEditor::STabButton::SLATE_BEGIN_ARGS(STabButton)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-49826"></a>

## UE::ControlRigEditor::STabButton::SLATE_EVENT

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/STabButton.h, строка 20 · prototype

```
UE::ControlRigEditor::STabButton::SLATE_EVENT(FSimpleDelegate,OnActivated)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when this button is clicked and becomes active. Not trigger if it was already active.
```

<a id="sym-49827"></a>

## UE::ControlRigEditor::STabButton::Activate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/STabButton.h, строка 28 · function

```
void UE::ControlRigEditor::STabButton::Activate()
```

Выполняет присваивание bIsActive из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в bIsActive значение true
```

<a id="sym-49828"></a>

## UE::ControlRigEditor::STabButton::Deactivate

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/STabButton.h, строка 30 · function

```
void UE::ControlRigEditor::STabButton::Deactivate()
```

Выполняет присваивание bIsActive из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в bIsActive значение false
```

<a id="sym-49829"></a>

## UE::ControlRigEditor::STabButton::IsChecked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/STabButton.h, строка 40 · prototype

```
ECheckBoxState UE::ControlRigEditor::STabButton::IsChecked() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49823)

<a id="sym-49830"></a>

## UE::ControlRigEditor::STabButton::OnButtonClicked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/Misc/Tab/STabButton.h, строка 41 · prototype

```
void UE::ControlRigEditor::STabButton::OnButtonClicked(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0050.md#sym-49824)

<a id="sym-49831"></a>

## FRigDependencyConnectionDrawingPolicy::DetermineWiringStyle

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyConnectionDrawingPolicy.cpp, строка 8 · function

```
void FRigDependencyConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

AST · строки 8–38

```
10 Объявляет — const URigDependencyGraphNode* OutputNode = Cast<URigDependencyGraphNode>(OutputPin->GetOwningNode());
11 Объявляет — const URigDependencyGraphNode* InputNode = Cast<URigDependencyGraphNode>(InputPin->GetOwningNode());
13 Если (OutputNode && InputNode)
15   Если (OutputNode->GetNodeId().IsElement() && InputNode->GetNodeId().IsElement())
17     Объявляет — static const FLinearColor ParentChildWireColor = FLinearColor(FColor::FromHex(TEXT("#AAAAAA")));
18     Объявляет — static const FLinearColor ControlSpaceWireColor = FLinearColor(FColor::FromHex(TEXT("#22AA22")));
19     Записывает в Params.WireColor значение ParentChildWireColor
21     Если (const URigDependencyGraph* DependencyGraph = Cast<URigDependencyGraph>(OutputNode->GetGraph()))
23       Объявляет — const uint32 SpaceToControlhash = HashCombine(GetTypeHash(OutputNode->GetNodeId().Index), GetTypeHash(InputNode->GetNodeId().Index));
24       Если (DependencyGraph->HierarchySpaceToControlHashes.Contains(SpaceToControlhash))
26         Записывает в Params.WireColor значение ControlSpaceWireColor
30     Записывает в Params.WireColor.A значение 0.75f
33   Объявляет — const float FadedState = FMath::Min(OutputNode->GetFadedOutState(), InputNode->GetFadedOutState());
34   Обновляет Params.WireColor.A операцией *= с FadedState
36   Записывает в Params.bUserFlag1 значение OutputNode->GetNodeId().IsInstruction() || InputNode->GetNodeId().IsInstruction()
```

<a id="sym-49832"></a>

## FRigDependencyConnectionDrawingPolicy::FRigDependencyConnectionDrawingPolicy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyConnectionDrawingPolicy.h, строка 10 · function

```
FRigDependencyConnectionDrawingPolicy::FRigDependencyConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements)
```

AST · строки 10–13

```
11 Инициализирует — : FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements)
12 Пустое тело функции.
```

<a id="sym-49833"></a>

## FRigDependencyConnectionDrawingPolicy::ComputeSplineTangent

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyConnectionDrawingPolicy.h, строка 15 · function

```
FVector2f FRigDependencyConnectionDrawingPolicy::ComputeSplineTangent(const FVector2f & Start,const FVector2f & End) const
```

AST · строки 15–19

```
17 Объявляет — const int32 Tension = FMath::Abs<int32>(Start.X - End.X);
18 Возвращает Tension * FVector2f(1.0f, 0.0f)
```

<a id="sym-49834"></a>

## FRigDependencyConnectionDrawingPolicy::DetermineWiringStyle

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyConnectionDrawingPolicy.h, строка 21 · prototype

```
void FRigDependencyConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-0050.md#sym-49831)

<a id="sym-49835"></a>

## URigDependencyGraph::URigDependencyGraph

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 14 · function

```
URigDependencyGraph::URigDependencyGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–27

```
15 Инициализирует — : Super(ObjectInitializer) , DefaultLayoutIterationsPerNode(50) , LayoutIterationsLeft(0) , LayoutIterationsTotal(0) , LayoutIterationsMax(DefaultLayoutIterationsPerNode * 1000) , bFollowParentRelationShips(true) , bFollowControlSpaceRelationships(true) , bFollowVMRelationShips(false) , bLockContent(false) , bIsPerformingGridLayout(true) , BlockSelectionCounter(2)
26 Пустое тело функции.
```

<a id="sym-49836"></a>

## URigDependencyGraph::Initialize

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 29 · function

```
void URigDependencyGraph::Initialize(const TSharedRef<IControlRigBaseEditor> & InControlRigEditor,const TWeakObjectPtr<UControlRig> & InControlRig)
```

AST · строки 29–88

```
31 Объявляет — const bool bIsFirstTime = !WeakControlRigEditor.IsValid();
33 Если (WeakControlRigEditor.IsValid())
35   Если (TSharedPtr<IControlRigBaseEditor> PreviousControlRigEditor = WeakControlRigEditor.Pin())
37     Вызывает PreviousControlRigEditor->GetControlRigAssetInterface()->GetRigVMAssetInterface()->OnSetObjectBeingDebugged().Remove(OnSetObjectBeingDebuggedHandle)
38     Вызывает PreviousControlRigEditor->GetControlRigAssetInterface()->GetRigVMAssetInterface()->OnVMCompiled().Remove(OnVMCompiledHandle)
39     Вызывает PreviousControlRigEditor->GetControlRigAssetInterface()->GetRigVMAssetInterface()->OnModified().Remove(OnRigVMGraphModifiedHandle)
43 Если (UControlRig* PreviousControlRig = GetControlRig())
45   Если (IsValid(PreviousControlRig))
47     Если (URigHierarchy* Hierarchy = PreviousControlRig->GetHierarchy())
49       Вызывает Hierarchy->OnModified().Remove(OnHierarchyModifiedHandle)
50       Вызывает Hierarchy->OnMetadataChanged().Remove(OnMetadataChangedHandle)
55 Записывает в WeakControlRigEditor значение InControlRigEditor
56 Записывает в WeakControlRig значение InControlRig
58 Если (WeakControlRig.IsValid() && WeakControlRig.Get())
60   Записывает в RigDependencyProvider значение MakeShareable(new FRigDependenciesProviderForControlRig(WeakControlRig.Get(), NAME_None, true))
62 Иначе
64   Записывает в RigDependencyProvider значение MakeShareable(new FEmptyRigDependenciesProvider())
67 Записывает в OnSetObjectBeingDebuggedHandle значение InControlRigEditor->GetControlRigAssetInterface()->GetRigVMAssetInterface()->OnSetObjectBeingDebugged().AddUObject(this, &URigDependencyGraph::OnSetObjectBeingDebugged)
68 Записывает в OnVMCompiledHandle значение InControlRigEditor->GetControlRigAssetInterface()->GetRigVMAssetInterface()->OnVMCompiled().AddUObject(this, &URigDependencyGraph::OnVMCompiled)
69 Записывает в OnRigVMGraphModifiedHandle значение InControlRigEditor->GetControlRigAssetInterface()->GetRigVMAssetInterface()->OnModified().AddUObject(this, &URigDependencyGraph::OnRigVMGraphModified)
71 Если (UControlRig* ControlRig = GetControlRig())
73   Если (URigHierarchy* Hierarchy = ControlRig->GetHierarchy())
75     Записывает в OnHierarchyModifiedHandle значение Hierarchy->OnModified().AddUObject(this, &URigDependencyGraph::OnHierarchyModified)
76     Записывает в OnMetadataChangedHandle значение Hierarchy->OnMetadataChanged().AddUObject(this, &URigDependencyGraph::OnMetadataChanged)
80 Если (bIsFirstTime && WeakControlRigEditor.IsValid())
82   Вызывает RebuildGraph(true)
84 Иначе
84   Если (RigDependencyProvider.IsValid())
86     Вызывает RigDependencyProvider->InvalidateCache()
```

<a id="sym-49837"></a>

## URigDependencyGraph::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 90 · function

```
UControlRig * URigDependencyGraph::GetControlRig() const
```

AST · строки 90–97

```
92 Если (WeakControlRig.IsValid())
94   Возвращает WeakControlRig.Get()
96 Возвращает nullptr
```

<a id="sym-49838"></a>

## URigDependencyGraph::GetRigHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 99 · function

```
URigHierarchy * URigDependencyGraph::GetRigHierarchy() const
```

AST · строки 99–106

```
101 Если (UControlRig* ControlRig = GetControlRig())
103   Возвращает ControlRig->GetHierarchy()
105 Возвращает nullptr
```

<a id="sym-49839"></a>

## URigDependencyGraph::GetRigVMClient

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 108 · function

```
const FRigVMClient * URigDependencyGraph::GetRigVMClient() const
```

AST · строки 108–112

```
110 Объявляет — TSharedRef<IControlRigBaseEditor> ControlRigEditor = GetControlRigEditor();
111 Возвращает ControlRigEditor->GetControlRigAssetInterface()->GetRigVMClient()
```

<a id="sym-49840"></a>

## URigDependencyGraph::RequestRefreshLayout

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 114 · function

```
void URigDependencyGraph::RequestRefreshLayout()
```

AST · строки 114–133

```
116 Вызывает UpdateNodeIndices()
118 Объявляет — int32 NumSimulatedNodes = 0;
119 Перебор — for (const TObjectPtr<URigDependencyGraphNode>& Node : DependencyGraphNodes)
121   Если (Node->FollowLayout.Get(true))
123     Операция — NumSimulatedNodes++
127 Записывает в LayoutIterationsLeft значение LayoutIterationsTotal = FMath::Min(LayoutIterationsMax, DefaultLayoutIterationsPerNode * NumSimulatedNodes)
130 Вызывает LayoutEdges.Reset()
132 Вызывает UpdateFadeOutStates()
```

<a id="sym-49841"></a>

## URigDependencyGraph::RequestRefreshLayout

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 135 · function

```
void URigDependencyGraph::RequestRefreshLayout(const TArray<FNodeId> & InNodes)
```

AST · строки 135–149

```
137 Перебор — for (const FNodeId& NodeId : InNodes)
139   Если (URigDependencyGraphNode* const* NodePtr = NodeIdLookup.Find(NodeId))
141     Объявляет — URigDependencyGraphNode* Node = *NodePtr;
142     Если (Node)
144       Вызывает Node->FollowLayout.Reset()
148 Вызывает RequestRefreshLayout()
```

<a id="sym-49842"></a>

## URigDependencyGraph::NeedsRefreshLayout

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 151 · function

```
bool URigDependencyGraph::NeedsRefreshLayout() const
```

Результат определяет оператор > для левого операнда LayoutIterationsLeft и правого операнда 0.

AST · строки 151–154

```
153 Возвращает LayoutIterationsLeft > 0
```

<a id="sym-49843"></a>

## URigDependencyGraph::GetRigDependencyProvider

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 156 · function

```
TSharedRef<IRigDependenciesProvider> URigDependencyGraph::GetRigDependencyProvider() const
```

Возвращает результат RigDependencyProvider.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает RigDependencyProvider.ToSharedRef()
```

<a id="sym-49844"></a>

## URigDependencyGraph::GetRigDependencyGraphSchema

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 161 · function

```
const URigDependencyGraphSchema * URigDependencyGraph::GetRigDependencyGraphSchema() const
```

AST · строки 161–164

```
163 Возвращает CastChecked<const URigDependencyGraphSchema>(GetSchema())
```

<a id="sym-49845"></a>

## URigDependencyGraph::FindNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 166 · function

```
const URigDependencyGraphNode * URigDependencyGraph::FindNode(const FNodeId & InNodeId) const
```

AST · строки 166–173

```
168 Если (URigDependencyGraphNode* const* NodePtr = NodeIdLookup.Find(InNodeId))
170   Возвращает *NodePtr
172 Возвращает nullptr
```

<a id="sym-49846"></a>

## URigDependencyGraph::FindNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 175 · function

```
URigDependencyGraphNode * URigDependencyGraph::FindNode(const FNodeId & InNodeId)
```

AST · строки 175–179

```
177 Объявляет — const URigDependencyGraph* ConstThis = this;
178 Возвращает const_cast<URigDependencyGraphNode*>(ConstThis->FindNode(InNodeId))
```

<a id="sym-49847"></a>

## URigDependencyGraph::Contains

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 181 · function

```
bool URigDependencyGraph::Contains(const FNodeId & InNodeId) const
```

AST · строки 181–184

```
183 Возвращает FindNode(InNodeId) != nullptr
```

<a id="sym-49848"></a>

## URigDependencyGraph::RebuildGraph

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 186 · function

```
void URigDependencyGraph::RebuildGraph(bool bExpand)
```

AST · строки 186–274

```
188 Объявляет — const URigHierarchy* Hierarchy = GetRigHierarchy();
189 Если (Hierarchy == nullptr)
191   Завершает вызов без значения
194 Объявляет — bool bNeedToRebuildGraph = false;
195 Объявляет — TArray<FNodeId> PreviousNodes;
196 Вызывает PreviousNodes.Reserve(DependencyGraphNodes.Num())
197 Объявляет — TMap<FNodeId, FVector2f> PreviousPositions;
198 Вызывает PreviousPositions.Reserve(DependencyGraphNodes.Num())
200 Перебор — for (const TObjectPtr<URigDependencyGraphNode>& PreviousNode : DependencyGraphNodes)
202   Объявляет — const FNodeId& PreviousNodeId = PreviousNode->NodeId;
204   Выбор ветви — switch (PreviousNodeId.Type)
206     Ветка FNodeId::EType_RigElement
207     Ветка FNodeId::EType_Metadata
209       Объявляет — const FRigBaseElement* Element = PreviousNode->GetRigElement();
210       Если (!Element)
212         Записывает в bNeedToRebuildGraph значение true
213         Переходит к следующей итерации — continue;
215       Если (!PreviousNodeId.IsMetadata())
217         Выходит из ближайшего цикла или switch — break;
219       Если (!Hierarchy->FindMetadataForElement(Element, PreviousNodeId.Name, ERigMetadataType::Invalid))
221         Записывает в bNeedToRebuildGraph значение true
222         Переходит к следующей итерации — continue;
224       Выходит из ближайшего цикла или switch — break;
226     Ветка FNodeId::EType_Instruction
228       Если (!PreviousNode->GetRigVMNodeForInstruction())
230         Записывает в bNeedToRebuildGraph значение true
231         Переходит к следующей итерации — continue;
233       Выходит из ближайшего цикла или switch — break;
235     Ветка FNodeId::EType_Variable
237       Если (!PreviousNode->GetExternalVariable()->IsValid())
239         Записывает в bNeedToRebuildGraph значение true
240         Переходит к следующей итерации — continue;
242       Выходит из ближайшего цикла или switch — break;
244     Ветка FNodeId::EType_Invalid
245     Ветка default
247       Записывает в bNeedToRebuildGraph значение true
248       Переходит к следующей итерации — continue;
252   Вызывает PreviousNodes.Add(PreviousNodeId)
253   Вызывает PreviousPositions.Add(PreviousNodeId, FVector2f(PreviousNode->NodePosX, PreviousNode->NodePosY))
256 Если (!bNeedToRebuildGraph)
258   Вызывает RebuildLinks()
259   Завершает вызов без значения
262 Вызывает RemoveAllNodes()
263 Вызывает ConstructNodes(PreviousNodes, bExpand)
265 Перебор — for (const TObjectPtr<URigDependencyGraphNode>& CurrentNode : DependencyGraphNodes)
267   Если (const FVector2f* PreviousPosition = PreviousPositions.Find(CurrentNode->NodeId))
269     Записывает в CurrentNode->NodePosX значение PreviousPosition->X
270     Записывает в CurrentNode->NodePosY значение PreviousPosition->Y
271     Записывает в CurrentNode->FollowLayout значение false
```

<a id="sym-49849"></a>

## URigDependencyGraph::RebuildLinks

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 276 · function

```
void URigDependencyGraph::RebuildLinks()
```

AST · строки 276–398

```
278 Перебор — for (const TObjectPtr<URigDependencyGraphNode>& Node : DependencyGraphNodes)
280   Вызывает Node->InputPin->BreakAllPinLinks()
281   Вызывает Node->OutputPin->BreakAllPinLinks()
284 Объявляет — auto MakeLink = [](URigDependencyGraphNode* InSourceNode, URigDependencyGraphNode* InTargetNode) { if (InTargetNode->NodeId == InSourceNode->NodeId) { return; } if (InTargetNode->GetNodeId().IsInstruction() && InTargetNode->OutputPin->LinkedTo.Contains(InSourceNode->InputPin)) { return; } if (!InSourceNode->OutputPin->LinkedTo.Contains(InTargetNode->InputPin)) { InSourceNode->OutputPin->MakeLinkTo(InTargetNode->InputPin); } if (InSourceNode->GetNodeId().IsInstruction() && InTargetNode->OutputPin->LinkedTo.Contains(InSourceNode->InputPin)) { InTargetNode->OutputPin->BreakLinkTo(InSourceNode->InputPin); } };
306 Вызывает HierarchySpaceToControlHashes.Reset()
307 Вызывает HierarchyControlToSpace.Reset()
308 Вызывает HierarchySpaceToControl.Reset()
310 Если (bFollowParentRelationShips)
312   Если (const URigHierarchy* Hierarchy = GetRigHierarchy())
314     Если (bFollowControlSpaceRelationships)
316       Вызывает ComputeControlToSpaceMap(Hierarchy, &HierarchySpaceToControlHashes, &HierarchyControlToSpace, &HierarchySpaceToControl)
319     Перебор — for (TObjectPtr<URigDependencyGraphNode>& ParentElementNode : DependencyGraphNodes)
321       Если (!ParentElementNode->NodeId.IsElement())
323         Переходит к следующей итерации — continue;
325       Если (Hierarchy->IsValidIndex(ParentElementNode->NodeId.Index))
327         Объявляет — TArray<int32> Children = Hierarchy->GetChildren(ParentElementNode->NodeId.Index);
328         Если (bFollowControlSpaceRelationships)
330           Если (const TArray<int32>* ControlsWithThisSpace = HierarchySpaceToControl.Find(ParentElementNode->NodeId.Index))
332             Вызывает Children.Append(*ControlsWithThisSpace)
336         Перебор — for (const int32& ChildIndex : Children)
338           Объявляет — const FNodeId ChildId(FNodeId::EType_RigElement, ChildIndex, NAME_None);
339           Если (URigDependencyGraphNode* ChildElementNode = FindNode(ChildId))
341             Вызывает MakeLink(ParentElementNode, ChildElementNode)
347     Перебор — for (TObjectPtr<URigDependencyGraphNode>& ChildElementNode : DependencyGraphNodes)
349       Если (!ChildElementNode->NodeId.IsElement())
351         Переходит к следующей итерации — continue;
353       Если (Hierarchy->IsValidIndex(ChildElementNode->NodeId.Index))
355         Объявляет — TArray<int32> Parents = Hierarchy->GetParents(ChildElementNode->NodeId.Index);
356         Если (bFollowControlSpaceRelationships)
358           Если (const TArray<int32>* Spaces = HierarchyControlToSpace.Find(ChildElementNode->NodeId.Index))
360             Вызывает Parents.Append(*Spaces)
364         Перебор — for (const int32& ParentIndex : Parents)
366           Объявляет — const FNodeId ParentId(FNodeId::EType_RigElement, ParentIndex, NAME_None);
367           Если (URigDependencyGraphNode* ParentElementNode = FindNode(ParentId))
369             Вызывает MakeLink(ParentElementNode, ChildElementNode)
377 Если (bFollowVMRelationShips)
379   Объявляет — const TRigHierarchyDependencyMap& Dependencies = RigDependencyProvider->GetRigHierarchyDependencies();
380   Перебор — for (TObjectPtr<URigDependencyGraphNode>& TargetNode : DependencyGraphNodes)
382     Если (const TSet<FRigHierarchyRecord>* Records = Dependencies.Find(TargetNode->NodeId))
384       Перебор — for (const FRigHierarchyRecord& DependencyRecord : *Records)
386         Если (URigDependencyGraphNode* SourceNode = FindNode(DependencyRecord))
388           Вызывает MakeLink(SourceNode, TargetNode)
395 Вызывает UpdatePinVisibility()
396 Вызывает UpdateFadeOutStates()
397 Вызывает RebuildIslands()
```

<a id="sym-49850"></a>

## URigDependencyGraph::RebuildLinks::__anon40ab06e00102

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 285 · function

```
URigDependencyGraph::RebuildLinks::__anon40ab06e00102(URigDependencyGraphNode* InSourceNode, URigDependencyGraphNode* InTargetNode)
```

Лямбда AST · строки 285–304

```
284 Захват лямбды — []
286 Если (InTargetNode->NodeId == InSourceNode->NodeId)
288   Завершает вызов без значения
290 Если (InTargetNode->GetNodeId().IsInstruction() && InTargetNode->OutputPin->LinkedTo.Contains(InSourceNode->InputPin))
293   Завершает вызов без значения
295 Если (!InSourceNode->OutputPin->LinkedTo.Contains(InTargetNode->InputPin))
297   Вызывает InSourceNode->OutputPin->MakeLinkTo(InTargetNode->InputPin)
299 Если (InSourceNode->GetNodeId().IsInstruction() && InTargetNode->OutputPin->LinkedTo.Contains(InSourceNode->InputPin))
302   Вызывает InTargetNode->OutputPin->BreakLinkTo(InSourceNode->InputPin)
```

<a id="sym-49851"></a>

## URigDependencyGraph::RebuildIslands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 400 · function

```
void URigDependencyGraph::RebuildIslands()
```

AST · строки 400–426

```
402 Вызывает NodeIslands.Reset()
403 Объявляет — TMap<FGuid, int32> GuidToIsland;
405 Перебор — for (const TObjectPtr<URigDependencyGraphNode>& Node : DependencyGraphNodes)
407   Вызывает Node->IslandGuid.Reset()
410 Перебор — for (const TObjectPtr<URigDependencyGraphNode>& Node : DependencyGraphNodes)
412   Объявляет — const FGuid& Guid = Node->GetIslandGuid();
413   Вызывает check(Guid.IsValid())
415   Если (const int32* ExistingIslandIndex = GuidToIsland.Find(Guid))
417     Вызывает NodeIslands[*ExistingIslandIndex].NodeIds.Add(Node->GetNodeId())
419   Иначе
421     Вызывает GuidToIsland.Add(Guid, NodeIslands.AddDefaulted(1))
422     Записывает в NodeIslands.Last().Guid значение Guid
423     Вызывает NodeIslands.Last().NodeIds.Add(Node->GetNodeId())
```

<a id="sym-49852"></a>

## URigDependencyGraph::UpdatePinVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 428 · function

```
void URigDependencyGraph::UpdatePinVisibility()
```

AST · строки 428–504

```
430 Объявляет — const URigHierarchy* Hierarchy = GetRigHierarchy();
432 Перебор — for (const TObjectPtr<URigDependencyGraphNode>& Node : DependencyGraphNodes)
434   Объявляет — const FNodeId& NodeId = Node->GetNodeId();
435   Объявляет — const uint32 OldHash = HashCombine(GetTypeHash(Node->InputPin->bHidden), GetTypeHash(Node->OutputPin->bHidden));
436   Записывает в Node->InputPin->bHidden значение false
437   Записывает в Node->OutputPin->bHidden значение false
439   Если (Node->InputPin->LinkedTo.IsEmpty())
441     Записывает в Node->InputPin->bHidden значение true
443     Если (Node->InputPin->bHidden && NodeId.IsElement() && Hierarchy && bFollowParentRelationShips)
445       Если (Hierarchy->GetNumberOfParents(NodeId.Index) > 0)
447         Записывает в Node->InputPin->bHidden значение false
449       Если (bFollowControlSpaceRelationships)
451         Если (HierarchyControlToSpace.Contains(NodeId.Index))
453           Записывает в Node->InputPin->bHidden значение false
458     Если (Node->InputPin->bHidden && RigDependencyProvider.IsValid() && bFollowVMRelationShips)
460       Если (const TSet<FNodeId>* Dependencies = RigDependencyProvider->GetRigHierarchyDependencies().Find(NodeId))
462         Записывает в Node->InputPin->bHidden значение false
467   Если (Node->OutputPin->LinkedTo.IsEmpty())
469     Записывает в Node->OutputPin->bHidden значение true
471     Если (Node->OutputPin->bHidden && NodeId.IsElement() && Hierarchy && bFollowParentRelationShips)
473       Если (Hierarchy->IsValidIndex(NodeId.Index))
475         Если (!Hierarchy->GetChildren(NodeId.Index).IsEmpty())
477           Записывает в Node->OutputPin->bHidden значение false
479         Если (bFollowControlSpaceRelationships)
481           Если (HierarchySpaceToControl.Contains(NodeId.Index))
483             Записывает в Node->OutputPin->bHidden значение false
489     Если (Node->OutputPin->bHidden && RigDependencyProvider.IsValid() && bFollowVMRelationShips)
491       Если (RigDependencyProvider->GetReverseRigHierarchyDependencies().Contains(NodeId))
493         Записывает в Node->OutputPin->bHidden значение false
498   Объявляет — const uint32 NewHash = HashCombine(GetTypeHash(Node->InputPin->bHidden), GetTypeHash(Node->OutputPin->bHidden));
499   Если (NewHash != OldHash)
501     Вызывает NotifyNodeChanged(Node)
```

<a id="sym-49853"></a>

## URigDependencyGraph::UpdateFadeOutStates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 506 · function

```
void URigDependencyGraph::UpdateFadeOutStates()
```

AST · строки 506–564

```
508 Если (SelectedNodes.IsEmpty())
510   Перебор — for (const TObjectPtr<URigDependencyGraphNode>& Node : DependencyGraphNodes)
512     Вызывает Node->bIsFadedOut.Reset()
514   Завершает вызов без значения
517 Перебор — for (const TObjectPtr<URigDependencyGraphNode>& Node : DependencyGraphNodes)
519   Записывает в Node->bIsFadedOut значение true
522 Объявляет — TArray<TPair<const URigDependencyGraphNode*, int32>> NodesOfInterest;
523 Вызывает NodesOfInterest.Reserve(DependencyGraphNodes.Num())
524 Перебор — for (const FNodeId& NodeId : SelectedNodes)
526   Если (const URigDependencyGraphNode* Node = FindNode(NodeId))
528     Вызывает NodesOfInterest.Emplace(Node, false)
532 Цикл — for (int32 Index = 0; Index < NodesOfInterest.Num(); Index++)
534   Объявляет — const URigDependencyGraphNode* Node = NodesOfInterest[Index].Key;
535   Если (Node->bIsFadedOut.IsSet() && Node->bIsFadedOut.GetValue() == false)
537     Переходит к следующей итерации — continue;
540   Объявляет — const int32 Direction = NodesOfInterest[Index].Value;
541   Записывает в Node->bIsFadedOut значение false
543   Если (Direction <= 0)
545     Перебор — for (const UEdGraphPin* LinkedPin : Node->InputPin->LinkedTo)
547       Если (const URigDependencyGraphNode* LinkedNode = Cast<URigDependencyGraphNode>(LinkedPin->GetOwningNode()))
549         Вызывает NodesOfInterest.Emplace(LinkedNode, -1)
553   Если (Direction >= 0)
555     Перебор — for (const UEdGraphPin* LinkedPin : Node->OutputPin->LinkedTo)
557       Если (const URigDependencyGraphNode* LinkedNode = Cast<URigDependencyGraphNode>(LinkedPin->GetOwningNode()))
559         Вызывает NodesOfInterest.Emplace(LinkedNode, 1)
```

<a id="sym-49854"></a>

## URigDependencyGraph::SetFollowParentRelationShips

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 566 · function

```
void URigDependencyGraph::SetFollowParentRelationShips(bool InFollowParentRelationShips)
```

AST · строки 566–570

```
568 Записывает в bFollowParentRelationShips значение InFollowParentRelationShips
569 Вызывает RebuildGraph(false)
```

<a id="sym-49855"></a>

## URigDependencyGraph::SetFollowControlSpaceRelationships

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 572 · function

```
void URigDependencyGraph::SetFollowControlSpaceRelationships(bool InFollowControlSpaceRelationships)
```

AST · строки 572–576

```
574 Записывает в bFollowControlSpaceRelationships значение InFollowControlSpaceRelationships
575 Вызывает RebuildGraph(false)
```

<a id="sym-49856"></a>

## URigDependencyGraph::SetFollowVMRelationShips

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 578 · function

```
void URigDependencyGraph::SetFollowVMRelationShips(bool InFollowVMRelationShips)
```

AST · строки 578–582

```
580 Записывает в bFollowVMRelationShips значение InFollowVMRelationShips
581 Вызывает RebuildGraph(false)
```

<a id="sym-49857"></a>

## URigDependencyGraph::SetContentLocked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 584 · function

```
void URigDependencyGraph::SetContentLocked(bool InLockContent)
```

Выполняет присваивание bLockContent из InLockContent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 584–587

```
586 Записывает в bLockContent значение InLockContent
```

<a id="sym-49858"></a>

## URigDependencyGraph::GetNodesToExpand

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 589 · function

```
TArray<URigDependencyGraph::FNodeId> URigDependencyGraph::GetNodesToExpand(const TArray<FNodeId> & InNodeIds,bool bExpandInputs,bool bExpandOutputs) const
```

AST · строки 589–697

```
591 Объявляет — TArray<FNodeId> NodesToExpand;
592 Если (!bExpandInputs && !bExpandOutputs)
594   Возвращает NodesToExpand
597 Объявляет — TArray<FNodeId> NodesToFollow = InNodeIds;
600 Если (bFollowVMRelationShips && RigDependencyProvider.IsValid())
602   Объявляет — const TRigHierarchyDependencyMap& Dependencies = RigDependencyProvider->GetRigHierarchyDependencies();
603   Объявляет — const TRigHierarchyDependencyMap& ReverseDependencies = RigDependencyProvider->GetReverseRigHierarchyDependencies();
605   Цикл — for (int32 NodeIndex = 0; NodeIndex < NodesToFollow.Num(); ++NodeIndex)
607     Объявляет — const FRigHierarchyRecord Record = NodesToFollow[NodeIndex];
608     Если (bExpandInputs)
610       Если (const TSet<FRigHierarchyRecord>* Records = Dependencies.Find(Record))
612         Перебор — for (const FRigHierarchyRecord& DependencyRecord : *Records)
614           Вызывает NodesToExpand.AddUnique(DependencyRecord)
616           Если (DependencyRecord.IsInstruction() || DependencyRecord.IsVariable() || DependencyRecord.IsMetadata())
618             Вызывает NodesToFollow.AddUnique(DependencyRecord)
623     Если (bExpandOutputs)
625       Если (const TSet<FRigHierarchyRecord>* ReverseRecords = ReverseDependencies.Find(Record))
627         Перебор — for (const FRigHierarchyRecord& DependentRecord : *ReverseRecords)
629           Вызывает NodesToExpand.AddUnique(DependentRecord)
636 Если (bFollowParentRelationShips)
638   Если (const URigHierarchy* Hierarchy = GetRigHierarchy())
640     Объявляет — TMap<int32, TArray<int32>> ControlToSpace, SpaceToControl;
641     Если (bFollowControlSpaceRelationships)
643       Вызывает ComputeControlToSpaceMap(Hierarchy, nullptr, &ControlToSpace, &SpaceToControl)
647     Цикл — for (int32 NodeIndex = 0; NodeIndex < InNodeIds.Num(); ++NodeIndex)
649       Если (InNodeIds[NodeIndex].Type != FNodeId::EType_RigElement)
651         Переходит к следующей итерации — continue;
654       Если (Hierarchy->IsValidIndex(InNodeIds[NodeIndex].Index))
656         Объявляет — TArray<int32> ParentsAndChildren;
657         Если (bExpandInputs)
659           Вызывает ParentsAndChildren.Append(Hierarchy->GetParents(InNodeIds[NodeIndex].Index))
660           Если (bFollowControlSpaceRelationships)
662             Если (const TArray<int32>* Spaces = ControlToSpace.Find(InNodeIds[NodeIndex].Index))
664               Вызывает ParentsAndChildren.Append(*Spaces)
668         Если (bExpandOutputs)
670           Вызывает ParentsAndChildren.Append(Hierarchy->GetChildren(InNodeIds[NodeIndex].Index))
671           Если (bFollowControlSpaceRelationships)
673             Если (const TArray<int32>* ControlsUsingThisSpace = SpaceToControl.Find(InNodeIds[NodeIndex].Index))
675               Вызывает ParentsAndChildren.Append(*ControlsUsingThisSpace)
680         Перебор — for (const int32& ParentOrChildIndex : ParentsAndChildren)
682           Объявляет — const FNodeId ParentOrChildId(FNodeId::EType_RigElement, ParentOrChildIndex, NAME_None);
683           Вызывает NodesToExpand.AddUnique(ParentOrChildId)
691 Вызывает NodesToExpand.RemoveAll([this](const FNodeId& InNodeId) -> bool { return FindNode(InNodeId) != nullptr; })
696 Возвращает NodesToExpand
```

<a id="sym-49859"></a>

## URigDependencyGraph::GetNodesToExpand::__anon40ab06e00202

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 692 · function

```
bool URigDependencyGraph::GetNodesToExpand::__anon40ab06e00202(const FNodeId& InNodeId)
```

Лямбда AST · строки 692–694

```
691 Захват лямбды — [this]
693 Возвращает FindNode(InNodeId) != nullptr
```

<a id="sym-49860"></a>

## URigDependencyGraph::GetRigVMNodeForInstruction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 699 · function

```
const URigVMNode * URigDependencyGraph::GetRigVMNodeForInstruction(const FNodeId & InNodeId) const
```

AST · строки 699–750

```
701 Если (!InNodeId.IsInstruction())
703   Возвращает nullptr
706 Объявляет — UControlRig* ControlRig = GetControlRig();
707 Если (!ControlRig)
709   Возвращает nullptr
712 Объявляет — UModularRig* ModularRig = Cast<UModularRig>(ControlRig);
715 Объявляет — const URigVM* VM = nullptr;
717 Если (InNodeId.Name.IsNone() || !ModularRig)
719   Записывает в VM значение ControlRig->GetVM()
721 Иначе
723   Объявляет — const FRigModuleInstance* RigModule = ModularRig->FindModule(InNodeId.Name);
724   Если (!RigModule)
726     Возвращает nullptr
728   Объявляет — UControlRig* ModuleRig = RigModule->GetRig();
729   Если (!ModuleRig)
731     Возвращает nullptr
733   Записывает в VM значение ModuleRig->GetVM()
736 Вызывает check(VM)
738 Если (!VM->GetByteCode().GetInstructions().IsValidIndex(InNodeId.Index))
740   Возвращает nullptr
743 Объявляет — const FRigVMInstruction Instruction = VM->GetByteCode().GetInstructions()[InNodeId.Index];
744 Если (Instruction.OpCode != ERigVMOpCode::Execute)
746   Возвращает nullptr
749 Возвращает Cast<URigVMNode>(VM->GetByteCode().GetSubjectForInstruction(InNodeId.Index))
```

<a id="sym-49861"></a>

## URigDependencyGraph::GetRecordForRigVMNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 752 · function

```
FRigHierarchyRecord URigDependencyGraph::GetRecordForRigVMNode(const URigVMNode * InNode) const
```

AST · строки 752–808

```
754 Если (!InNode)
756   Возвращает FRigHierarchyRecord()
759 Объявляет — UControlRig* ControlRig = GetControlRig();
760 Если (!ControlRig)
762   Возвращает FRigHierarchyRecord()
765 Объявляет — UModularRig* ModularRig = Cast<UModularRig>(ControlRig);
767 Объявляет — TArray<TTuple<const URigVM*, FName>> VMs;
767 Операция — ;
769 Если (!ModularRig)
771   Вызывает VMs.Emplace(ControlRig->GetVM(), NAME_None)
773 Иначе
775   Вызывает ModularRig->ForEachModule([&VMs](FRigModuleInstance* RigModuleInstance) { if (UControlRig* ModuleRig = RigModuleInstance->GetRig()) { VMs.Emplace(ModuleRig->GetVM(), RigModuleInstance->Name); } return true; })
785 Объявляет — TSharedRef<IRigDependenciesProvider> Provider = GetRigDependencyProvider();
786 Перебор — for (const TTuple<const URigVM*, FName>& Pair : VMs)
788   Объявляет — const URigVM* VM = Pair.Get<0>();
789   Объявляет — const TArray<int32>& InstructionIndices = VM->GetByteCode().GetAllInstructionIndicesForSubject(const_cast<URigVMNode*>(InNode));
790   Перебор — for (const int32& InstructionIndex : InstructionIndices)
792     Объявляет — const FRigVMInstruction Instruction = VM->GetByteCode().GetInstructions()[InstructionIndex];
793     Если (Instruction.OpCode != ERigVMOpCode::Execute)
795       Переходит к следующей итерации — continue;
798     Объявляет — const FRigHierarchyRecord Record(FRigHierarchyRecord::EType_Instruction, InstructionIndex, Pair.Get<1>());
799     Если (Provider->GetRigHierarchyDependencies().Contains(Record) || Provider->GetReverseRigHierarchyDependencies().Contains(Record))
802       Возвращает Record
807 Возвращает FRigHierarchyRecord()
```

<a id="sym-49862"></a>

## URigDependencyGraph::GetRecordForRigVMNode::__anon40ab06e00302

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 776 · function

```
URigDependencyGraph::GetRecordForRigVMNode::__anon40ab06e00302(FRigModuleInstance* RigModuleInstance)
```

Лямбда AST · строки 776–782

```
775 Захват лямбды — [&VMs]
777 Если (UControlRig* ModuleRig = RigModuleInstance->GetRig())
779   Вызывает VMs.Emplace(ModuleRig->GetVM(), RigModuleInstance->Name)
781 Возвращает true
```

<a id="sym-49863"></a>

## URigDependencyGraph::GetExternalVariable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 810 · function

```
const FRigVMExternalVariableDef * URigDependencyGraph::GetExternalVariable(const FNodeId & InNodeId) const
```

AST · строки 810–857

```
812 Если (!InNodeId.IsVariable())
814   Возвращает nullptr
817 Объявляет — UControlRig* ControlRig = GetControlRig();
818 Если (!ControlRig)
820   Возвращает nullptr
823 Объявляет — UModularRig* ModularRig = Cast<UModularRig>(ControlRig);
826 Объявляет — const URigVM* VM = nullptr;
828 Если (InNodeId.Name.IsNone() || !ModularRig)
830   Записывает в VM значение ControlRig->GetVM()
832 Иначе
834   Объявляет — const FRigModuleInstance* RigModule = ModularRig->FindModule(InNodeId.Name);
835   Если (!RigModule)
837     Возвращает nullptr
839   Объявляет — UControlRig* ModuleRig = RigModule->GetRig();
840   Если (!ModuleRig)
842     Возвращает nullptr
844   Записывает в VM значение ModuleRig->GetVM()
847 Вызывает check(VM)
849 Объявляет — const TArray<FRigVMExternalVariableDef>& ExternalVariableDefs = VM->GetExternalVariableDefs();
851 Если (ExternalVariableDefs.IsValidIndex(InNodeId.Index))
853   Возвращает &ExternalVariableDefs[InNodeId.Index]
856 Возвращает nullptr
```

<a id="sym-49864"></a>

## URigDependencyGraph::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 859 · function

```
void URigDependencyGraph::Tick(float DeltaTime)
```

AST · строки 859–896

```
861 Если (--BlockSelectionCounter == 0)
863   Объявляет — UE::TScopeLock Lock(NodesToSelectCriticalSection);
864   Если (NodesToSelectDuringTick.IsSet())
866     Объявляет — const TArray<FNodeId> NodeIds = NodesToSelectDuringTick.GetValue();
867     Объявляет — bool bRemoveNodes = RemoveAllNodesDuringTick.Get(true);
869     Вызывает SelectedNodes.Reset()
870     Вызывает NodesToSelectDuringTick.Reset()
871     Вызывает RemoveAllNodesDuringTick.Reset()
872     Записывает в ZoomAndFitDuringLayout значение bRemoveNodes
874     Если (bRemoveNodes)
876       Вызывает RemoveAllNodes()
878     Вызывает ConstructNodes(NodeIds, bRemoveNodes)
879     Вызывает SelectNodes(NodeIds)
883 Если (LastRecordsHash.IsSet() && !bLockContent)
885   Если (const UControlRig* ControlRig = GetControlRig())
887     Объявляет — const FRigVMExtendedExecuteContext& ExtendedExecuteContext = ControlRig->GetRigVMExtendedExecuteContext();
888     Объявляет — const FControlRigExecuteContext& Context = ExtendedExecuteContext.GetPublicData<FControlRigExecuteContext>();
889     Если (LastRecordsHash.GetValue() != Context.GetInstructionRecordsHash())
891       Вызывает RebuildGraph(false)
892       Записывает в LastRecordsHash значение Context.GetInstructionRecordsHash()
```

<a id="sym-49865"></a>

## URigDependencyGraph::SelectAllNodes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 898 · function

```
void URigDependencyGraph::SelectAllNodes()
```

AST · строки 898–901

```
900 Вызывает SelectNodes(GetAllNodeIds())
```

<a id="sym-49866"></a>

## URigDependencyGraph::ConstructNodes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 903 · function

```
void URigDependencyGraph::ConstructNodes(const TArray<FNodeId> & InNodesToConstruct,bool bExpand)
```

AST · строки 903–967

```
905 Если (!RigDependencyProvider.IsValid())
907   Завершает вызов без значения
910 Объявляет — const URigHierarchy* Hierarchy = GetRigHierarchy();
911 Если (!Hierarchy)
913   Завершает вызов без значения
916 Объявляет — TArray<FNodeId> NodesToConstruct = InNodesToConstruct;
918 Если (bExpand)
920   Если (!NodesToConstruct.IsEmpty())
922     Объявляет — const TArray<FNodeId> NodesToExpand = GetNodesToExpand(InNodesToConstruct);
923     Перебор — for (const FNodeId& NodeId : NodesToExpand)
925       Вызывает NodesToConstruct.AddUnique(NodeId)
930 Объявляет — const TArray<FNodeId> PreviousSelection = SelectedNodes;
931 Вызывает SelectedNodes.Reset()
932 Объявляет — bool bCreatedAnyNodes = false;
934 Объявляет — TSet<const UEdGraphNode*> NodesToSelect;
935 Перебор — for (const FNodeId& NodeId : NodesToConstruct)
937   Объявляет — URigDependencyGraphNode* Node = FindNode(NodeId);
938   Если (!Node)
940     Записывает в Node значение GetRigDependencyGraphSchema()->CreateGraphNode(this, NodeId)
941     Записывает в bCreatedAnyNodes значение true
944   Если (PreviousSelection.Contains(NodeId))
946     Вызывает SelectedNodes.Add(NodeId)
947     Вызывает NodesToSelect.Add(Node)
951 Вызывает SelectNodeSet(NodesToSelect)
953 Вызывает RebuildLinks()
955 Если (bCreatedAnyNodes)
957   Вызывает RequestRefreshLayout()
958   Вызывает NotifyGraphChanged()
961 Если (const UControlRig* ControlRig = GetControlRig())
963   Объявляет — const FRigVMExtendedExecuteContext& ExtendedExecuteContext = ControlRig->GetRigVMExtendedExecuteContext();
964   Объявляет — const FControlRigExecuteContext& Context = ExtendedExecuteContext.GetPublicData<FControlRigExecuteContext>();
965   Записывает в LastRecordsHash значение Context.GetInstructionRecordsHash()
```

<a id="sym-49867"></a>

## URigDependencyGraph::RemoveAllNodes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 969 · function

```
void URigDependencyGraph::RemoveAllNodes()
```

AST · строки 969–988

```
971 Если (Nodes.IsEmpty())
973   Завершает вызов без значения
976 Объявляет — TArray<URigDependencyGraphNode*> NodesToRemove = DependencyGraphNodes;
977 Цикл — for (int32 NodeIndex = 0; NodeIndex < NodesToRemove.Num(); ++NodeIndex)
979   Вызывает RemoveDependencyGraphNode(NodesToRemove[NodeIndex])
982 Вызывает DependencyGraphNodes.Reset()
983 Вызывает LastRecordsHash.Reset()
984 Записывает в bIsPerformingGridLayout значение true
986 Вызывает RequestRefreshLayout()
987 Вызывает NotifyGraphChanged()
```

<a id="sym-49868"></a>

## URigDependencyGraph::GetAllNodeIds

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 990 · function

```
TArray<URigDependencyGraph::FNodeId> URigDependencyGraph::GetAllNodeIds() const
```

AST · строки 990–999

```
992 Объявляет — TArray<FNodeId> NodeIds;
993 Вызывает NodeIds.Reserve(DependencyGraphNodes.Num())
994 Перебор — for (const TObjectPtr<URigDependencyGraphNode>& Node : DependencyGraphNodes)
996   Вызывает NodeIds.Add(Node->GetNodeId())
998 Возвращает NodeIds
```

<a id="sym-49869"></a>

## URigDependencyGraph::RemoveSelectedNodes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 1001 · function

```
void URigDependencyGraph::RemoveSelectedNodes()
```

AST · строки 1001–1021

```
1003 Если (DependencyGraphNodes.IsEmpty() || SelectedNodes.IsEmpty())
1005   Завершает вызов без значения
1008 Объявляет — TArray<TObjectPtr<URigDependencyGraphNode>> NodesToRemove = DependencyGraphNodes;
1009 Цикл — for (int32 NodeIndex = 0; NodeIndex < NodesToRemove.Num(); ++NodeIndex)
1011   Если (!SelectedNodes.Contains(NodesToRemove[NodeIndex]->NodeId))
1013     Переходит к следующей итерации — continue;
1015   Вызывает RemoveDependencyGraphNode(NodesToRemove[NodeIndex])
1018 Вызывает SelectedNodes.Reset()
1019 Вызывает RequestRefreshLayout()
1020 Вызывает NotifyGraphChanged()
```

<a id="sym-49870"></a>

## URigDependencyGraph::RemoveUnselectedNodes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 1023 · function

```
void URigDependencyGraph::RemoveUnselectedNodes()
```

AST · строки 1023–1042

```
1025 Если (DependencyGraphNodes.IsEmpty() || SelectedNodes.IsEmpty())
1027   Завершает вызов без значения
1030 Объявляет — TArray<TObjectPtr<URigDependencyGraphNode>> NodesToRemove = DependencyGraphNodes;
1031 Цикл — for (int32 NodeIndex = 0; NodeIndex < NodesToRemove.Num(); ++NodeIndex)
1033   Если (SelectedNodes.Contains(NodesToRemove[NodeIndex]->NodeId))
1035     Переходит к следующей итерации — continue;
1037   Вызывает RemoveDependencyGraphNode(NodesToRemove[NodeIndex])
1040 Вызывает RequestRefreshLayout()
1041 Вызывает NotifyGraphChanged()
```

<a id="sym-49871"></a>

## URigDependencyGraph::RemoveUnrelatedNodes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 1044 · function

```
void URigDependencyGraph::RemoveUnrelatedNodes()
```

AST · строки 1044–1081

```
1046 Если (DependencyGraphNodes.IsEmpty() || SelectedNodes.IsEmpty())
1048   Завершает вызов без значения
1051 Объявляет — TArray<FGuid> Guids;
1052 Перебор — for (const FNodeId& NodeId : SelectedNodes)
1054   Если (const URigDependencyGraphNode* Node = FindNode(NodeId))
1056     Если (Node->IslandGuid.IsSet())
1058       Вызывает Guids.AddUnique(Node->IslandGuid.GetValue())
1063 Объявляет — bool bRemovedAnyNodes = false;
1064 Объявляет — TArray<TObjectPtr<URigDependencyGraphNode>> PreviousNodes = DependencyGraphNodes;
1065 Цикл — for (int32 NodeIndex = 0; NodeIndex < PreviousNodes.Num(); ++NodeIndex)
1067   Если (!Guids.Contains(PreviousNodes[NodeIndex]->IslandGuid.Get(FGuid())))
1069     Вызывает DependencyGraphNodes.Remove(PreviousNodes[NodeIndex])
1070     Вызывает SelectedNodes.Remove(PreviousNodes[NodeIndex]->NodeId)
1071     Вызывает RemoveDependencyGraphNode(PreviousNodes[NodeIndex])
1072     Записывает в bRemovedAnyNodes значение true
1076 Если (bRemovedAnyNodes)
1078   Вызывает RequestRefreshLayout()
1079   Вызывает NotifyGraphChanged()
```

<a id="sym-49872"></a>

## URigDependencyGraph::UpdateNodeIndices

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 1083 · function

```
void URigDependencyGraph::UpdateNodeIndices()
```

AST · строки 1083–1089

```
1085 Цикл — for (int32 NodeIndex = 0; NodeIndex < DependencyGraphNodes.Num(); ++NodeIndex)
1087   Записывает в DependencyGraphNodes[NodeIndex]->Index значение NodeIndex
```

<a id="sym-49873"></a>

## URigDependencyGraph::RemoveDependencyGraphNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 1091 · function

```
void URigDependencyGraph::RemoveDependencyGraphNode(URigDependencyGraphNode * InNode)
```

AST · строки 1091–1099

```
1093 Вызывает check(InNode)
1094 Вызывает SelectedNodes.Remove(InNode->GetNodeId())
1095 Вызывает DependencyGraphNodes.Remove(InNode)
1096 Вызывает NodeIdLookup.Remove(InNode->GetNodeId())
1097 Вызывает RemoveNode(InNode)
1098 Вызывает UpdateFadeOutStates()
```

<a id="sym-49874"></a>

## URigDependencyGraph::SelectLinkedNodes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 1101 · function

```
void URigDependencyGraph::SelectLinkedNodes(const TArray<FNodeId> & InNodeIds,bool bInputNodes,bool bClearSelection,bool bRecursive)
```

AST · строки 1101–1135

```
1103 Объявляет — TArray<FNodeId> NodesToSelect = InNodeIds;
1104 Цикл — for (int32 Index = 0; Index < NodesToSelect.Num(); ++Index)
1106   Если (!bRecursive)
1108     Если (!InNodeIds.Contains(NodesToSelect[Index]))
1110       Выходит из ближайшего цикла или switch — break;
1113   Если (const URigDependencyGraphNode* Node = FindNode(NodesToSelect[Index]))
1115     Объявляет — const TArray<UEdGraphPin*>& LinkedPins = bInputNodes ? Node->InputPin->LinkedTo : Node->OutputPin->LinkedTo;
1116     Перебор — for (const UEdGraphPin* LinkedPin : LinkedPins)
1118       Если (const URigDependencyGraphNode* LinkedNode = Cast<URigDependencyGraphNode>(LinkedPin->GetOwningNode()))
1120         Вызывает NodesToSelect.AddUnique(LinkedNode->GetNodeId())
1126 Если (!bClearSelection)
1128   Перебор — for (const FNodeId& SelectedNodeId : SelectedNodes)
1130     Вызывает NodesToSelect.AddUnique(SelectedNodeId)
1134 Вызывает SelectNodes(NodesToSelect)
```

<a id="sym-49875"></a>

## URigDependencyGraph::SelectNodeIsland

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 1137 · function

```
void URigDependencyGraph::SelectNodeIsland(const TArray<FNodeId> & InNodeIds,bool bClearSelection)
```

AST · строки 1137–1164

```
1139 Объявляет — TArray<FGuid> Guids;
1140 Перебор — for (const FNodeId& NodeId : InNodeIds)
1142   Если (const URigDependencyGraphNode* Node = FindNode(NodeId))
1144     Если (Node->IslandGuid.IsSet())
1146       Вызывает Guids.AddUnique(Node->IslandGuid.GetValue())
1151 Объявляет — TArray<FNodeId> NodesToSelect;
1152 Перебор — for (const FNodeIsland& Island : NodeIslands)
1154   Если (Guids.Contains(Island.Guid))
1156     Перебор — for (const FNodeId& NodeId : Island.NodeIds)
1158       Вызывает NodesToSelect.AddUnique(NodeId)
1163 Вызывает SelectNodes(NodesToSelect)
```

<a id="sym-49876"></a>

## URigDependencyGraph::GetAllNodesBounds

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 1166 · function

```
FBox2D URigDependencyGraph::GetAllNodesBounds() const
```

AST · строки 1166–1181

```
1168 Если (DependencyGraphNodes.IsEmpty())
1170   Возвращает FBox2D()
1173 Объявляет — FBox2D Bounds(EForceInit::ForceInit);
1174 Перебор — for (const TObjectPtr<URigDependencyGraphNode>& Node : DependencyGraphNodes)
1176   Объявляет — const FVector2D TopLeft(Node->NodePosX, Node->NodePosY);
1177   Обновляет Bounds операцией += с TopLeft
1178   Обновляет Bounds операцией += с TopLeft + Node->Dimensions
1180 Возвращает Bounds
```

<a id="sym-49877"></a>

## URigDependencyGraph::GetSelectedNodesBounds

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 1183 · function

```
FBox2D URigDependencyGraph::GetSelectedNodesBounds() const
```

AST · строки 1183–1191

```
1185 Если (DependencyGraphNodes.IsEmpty() || SelectedNodes.IsEmpty())
1187   Возвращает FBox2D()
1190 Возвращает GetNodesBounds(SelectedNodes)
```

<a id="sym-49878"></a>

## URigDependencyGraph::CancelLayout

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 1193 · function

```
void URigDependencyGraph::CancelLayout()
```

AST · строки 1193–1197

```
1195 Записывает в LayoutIterationsLeft значение 0
1196 Записывает в bIsPerformingGridLayout значение false
```

<a id="sym-49879"></a>

## URigDependencyGraph::OnHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 1199 · function

```
void URigDependencyGraph::OnHierarchyModified(ERigHierarchyNotification InNotification,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

AST · строки 1199–1251

```
1201 Если (InNotification == ERigHierarchyNotification::ElementSelected || InNotification == ERigHierarchyNotification::ElementDeselected)
1204   Объявляет — UE::TScopeLock Lock(NodesToSelectCriticalSection);
1206   Если (!NodesToSelectDuringTick.IsSet())
1208     Если (BlockSelectionCounter > 0)
1210       Завершает вызов без значения
1214   Объявляет — URigHierarchy* Hierarchy = GetRigHierarchy();
1215   Если (Hierarchy == nullptr)
1217     Завершает вызов без значения
1220   Объявляет — const TArray<FRigElementKey> SelectedElements = Hierarchy->GetSelectedKeys();
1222   Объявляет — bool bRequiresReconstruction = false;
1223   Объявляет — TArray<FNodeId> NodesToSelect;
1224   Перебор — for (const FRigElementKey& SelectedKey : SelectedElements)
1226     Объявляет — const FNodeId NodeId(FNodeId::EType_RigElement, Hierarchy->GetIndex(SelectedKey), NAME_None);
1227     Если (!bRequiresReconstruction && FindNode(NodeId) == nullptr)
1229       Если (bLockContent)
1231         Переходит к следующей итерации — continue;
1233       Записывает в bRequiresReconstruction значение true
1235     Вызывает NodesToSelect.Add(NodeId)
1239   Перебор — for (const FNodeId& SelectedNode : SelectedNodes)
1241     Если (!SelectedNode.IsElement() && !SelectedNode.IsMetadata())
1243       Вызывает NodesToSelect.Add(SelectedNode)
1247   Записывает в NodesToSelectDuringTick значение NodesToSelect
1248   Записывает в RemoveAllNodesDuringTick значение bRequiresReconstruction
1249   Записывает в BlockSelectionCounter значение 2
```

<a id="sym-49880"></a>

## URigDependencyGraph::OnMetadataChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 1253 · function

```
void URigDependencyGraph::OnMetadataChanged(const FRigElementKey & InKey,const FName & InMetadataName)
```

AST · строки 1253–1256

```
1254 Пустое тело функции.
```

<a id="sym-49881"></a>

## URigDependencyGraph::OnSetObjectBeingDebugged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 1258 · function

```
void URigDependencyGraph::OnSetObjectBeingDebugged(UObject * InObject)
```

AST · строки 1258–1271

```
1260 Если (!WeakControlRigEditor.IsValid())
1262   Завершает вызов без значения
1265 Объявляет — UControlRig* ControlRig = Cast<UControlRig>(InObject);
1266 Если (!ControlRig || !IsValid(ControlRig))
1268   Записывает в ControlRig значение nullptr
1270 Вызывает Initialize(GetControlRigEditor(), ControlRig)
```

<a id="sym-49882"></a>

## URigDependencyGraph::OnVMCompiled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 1273 · function

```
void URigDependencyGraph::OnVMCompiled(UObject * InAsset,URigVM * InVM,FRigVMExtendedExecuteContext & InExtendedContext)
```

AST · строки 1273–1284

```
1275 Перебор — for (const TObjectPtr<URigDependencyGraphNode>& DependencyGraphNode : DependencyGraphNodes)
1277   Вызывает DependencyGraphNode->InvalidateCache()
1280 Если (RigDependencyProvider.IsValid())
1282   Вызывает RigDependencyProvider->InvalidateCache()
```

<a id="sym-49883"></a>

## URigDependencyGraph::OnRigVMGraphModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 1286 · function

```
void URigDependencyGraph::OnRigVMGraphModified(ERigVMGraphNotifType InNotification,URigVMGraph * InRigVMGraph,UObject * InSubject)
```

AST · строки 1286–1356

```
1288 Если (!WeakControlRigEditor.IsValid())
1290   Завершает вызов без значения
1293 Если (InNotification == ERigVMGraphNotifType::NodeSelectionChanged)
1295   Объявляет — UE::TScopeLock Lock(NodesToSelectCriticalSection);
1297   Если (!NodesToSelectDuringTick.IsSet())
1299     Если (BlockSelectionCounter > 0)
1301       Завершает вызов без значения
1305   Вызывает check(InRigVMGraph)
1307   Объявляет — const TArray<FName> SelectNodeNames = InRigVMGraph->GetSelectNodes();
1309   Объявляет — TArray<FNodeId> NodesToSelect;
1310   Перебор — for (const FName& SelectedNodeName : SelectNodeNames)
1312     Если (const URigVMNode* SelectedNode = InRigVMGraph->FindNodeByName(SelectedNodeName))
1314       Перебор — for (const TObjectPtr<URigDependencyGraphNode>& DependencyGraphNode : DependencyGraphNodes)
1316         Если (DependencyGraphNode->GetRigVMNodeForInstruction() == SelectedNode)
1318           Вызывает NodesToSelect.Add(DependencyGraphNode->GetNodeId())
1324   Записывает в RemoveAllNodesDuringTick значение false
1326   Если (NodesToSelect.IsEmpty() && !bLockContent)
1330     Перебор — for (const FName& SelectedNodeName : SelectNodeNames)
1332       Если (const URigVMNode* SelectedNode = InRigVMGraph->FindNodeByName(SelectedNodeName))
1334         Объявляет — const FRigHierarchyRecord& Record = GetRecordForRigVMNode(SelectedNode);
1335         Если (Record.IsValid())
1337           Вызывает NodesToSelect.Add(Record)
1338           Записывает в RemoveAllNodesDuringTick значение true
1345   Перебор — for (const FNodeId& SelectedNode : SelectedNodes)
1347     Если (!SelectedNode.IsInstruction() || !SelectedNode.IsVariable())
1349       Вызывает NodesToSelect.Add(SelectedNode)
1353   Записывает в NodesToSelectDuringTick значение NodesToSelect
1354   Записывает в BlockSelectionCounter значение 2
```

<a id="sym-49884"></a>

## URigDependencyGraph::ComputeControlToSpaceMap

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 1358 · function

```
void URigDependencyGraph::ComputeControlToSpaceMap(const URigHierarchy * InHierarchy,TSet<uint32> * OutHashes,TMap<int32,TArray<int32>> * OutControlToSpace,TMap<int32,TArray<int32>> * OutSpaceToControl)
```

AST · строки 1358–1401

```
1360 Если (OutHashes)
1362   Вызывает OutHashes->Reset()
1364 Если (OutControlToSpace)
1366   Вызывает OutControlToSpace->Reset()
1368 Если (OutSpaceToControl)
1370   Вызывает OutSpaceToControl->Reset()
1372 Если (!InHierarchy || (!OutHashes && !OutControlToSpace && !OutSpaceToControl))
1374   Завершает вызов без значения
1377 Объявляет — TArray<FRigControlElement*> Controls = InHierarchy->GetControls();
1378 Перебор — for (const FRigControlElement* Control : Controls)
1380   Перебор — for (const FRigElementKeyWithLabel& AvailableSpace : Control->Settings.Customization.AvailableSpaces)
1382     Объявляет — const int32 SpaceIndex = InHierarchy->GetIndex(AvailableSpace.Key);
1383     Если (SpaceIndex == INDEX_NONE)
1385       Переходит к следующей итерации — continue;
1387     Если (OutHashes)
1389       Вызывает OutHashes->Add(HashCombine(GetTypeHash(SpaceIndex), GetTypeHash(Control->GetIndex())))
1391     Если (OutControlToSpace)
1393       Вызывает OutControlToSpace->FindOrAdd(Control->GetIndex()).Add(SpaceIndex)
1395     Если (OutSpaceToControl)
1397       Вызывает OutSpaceToControl->FindOrAdd(SpaceIndex).Add(Control->GetIndex())
```

<a id="sym-49885"></a>

## URigDependencyGraph::SelectNodes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 1403 · function

```
void URigDependencyGraph::SelectNodes(const TArray<FNodeId> & InNodeIds)
```

AST · строки 1403–1427

```
1405 Записывает в BlockSelectionCounter значение 2
1407 Вызывает SelectedNodes.Reset()
1409 Объявляет — TSet<const UEdGraphNode*> NodesToSelect;
1410 Перебор — for (const FNodeId& NodeId : InNodeIds)
1412   Если (const URigDependencyGraphNode* Node = FindNode(NodeId))
1414     Вызывает SelectedNodes.Add(NodeId)
1415     Вызывает NodesToSelect.Add(Node)
1419 Вызывает UpdateFadeOutStates()
1421 Если (NodesToSelect.IsEmpty())
1423   Вызывает ClearNodeSelection()
1424   Завершает вызов без значения
1426 Вызывает SelectNodeSet(NodesToSelect)
```

<a id="sym-49886"></a>

## URigDependencyGraph::ClearNodeSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.cpp, строка 1429 · function

```
void URigDependencyGraph::ClearNodeSelection()
```

AST · строки 1429–1432

```
1431 Операция — (void)OnClearSelection.ExecuteIfBound()
```

<a id="sym-49887"></a>

## URigDependencyGraph::Initialize

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 25 · prototype

```
void URigDependencyGraph::Initialize(const TSharedRef<IControlRigBaseEditor> & InControlRigEditor,const TWeakObjectPtr<UControlRig> & InControlRig)
```

[Разбор связанной реализации](symbols-0050.md#sym-49836)

<a id="sym-49888"></a>

## URigDependencyGraph::RebuildGraph

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 28 · prototype

```
void URigDependencyGraph::RebuildGraph(bool bExpand=false)
```

[Разбор связанной реализации](symbols-0050.md#sym-49848)

Комментарий исходника

```
Rebuilds graph from selection
```

<a id="sym-49889"></a>

## URigDependencyGraph::RebuildLinks

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 31 · prototype

```
void URigDependencyGraph::RebuildLinks()
```

[Разбор связанной реализации](symbols-0050.md#sym-49849)

Комментарий исходника

```
Rebuilds the links
```

<a id="sym-49890"></a>

## URigDependencyGraph::RebuildIslands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 34 · prototype

```
void URigDependencyGraph::RebuildIslands()
```

[Разбор связанной реализации](symbols-0050.md#sym-49851)

Комментарий исходника

```
Recomputes the islands based on the connectivity
```

<a id="sym-49891"></a>

## URigDependencyGraph::UpdatePinVisibility

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 37 · prototype

```
void URigDependencyGraph::UpdatePinVisibility()
```

[Разбор связанной реализации](symbols-0050.md#sym-49852)

Комментарий исходника

```
Update the input and output pins
```

<a id="sym-49892"></a>

## URigDependencyGraph::UpdateFadeOutStates

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 40 · prototype

```
void URigDependencyGraph::UpdateFadeOutStates()
```

[Разбор связанной реализации](symbols-0050.md#sym-49853)

Комментарий исходника

```
Update the nodes' fade out states
```

<a id="sym-49893"></a>

## URigDependencyGraph::SelectNodes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 43 · prototype

```
void URigDependencyGraph::SelectNodes(const TArray<FNodeId> & InNodeIds)
```

[Разбор связанной реализации](symbols-0050.md#sym-49885)

Комментарий исходника

```
Select the nodes
```

<a id="sym-49894"></a>

## URigDependencyGraph::ClearNodeSelection

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 46 · prototype

```
void URigDependencyGraph::ClearNodeSelection()
```

[Разбор связанной реализации](symbols-0050.md#sym-49886)

Комментарий исходника

```
Removes all nodes from the selection
```

<a id="sym-49895"></a>

## URigDependencyGraph::GetNodes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 49 · function

```
const TArray<URigDependencyGraphNode * > & URigDependencyGraph::GetNodes() const
```

Границы Ctags · строки 49–49

```
49 Возвращает DependencyGraphNodes
```

<a id="sym-49896"></a>

## URigDependencyGraph::FindNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 52 · prototype

```
const URigDependencyGraphNode * URigDependencyGraph::FindNode(const FNodeId & InNodeId) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49845)

Комментарий исходника

```
Returns the node given a Node Id
```

<a id="sym-49897"></a>

## URigDependencyGraph::FindNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 53 · prototype

```
URigDependencyGraphNode * URigDependencyGraph::FindNode(const FNodeId & InNodeId)
```

[Разбор связанной реализации](symbols-0050.md#sym-49846)

<a id="sym-49898"></a>

## URigDependencyGraph::Contains

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 56 · prototype

```
bool URigDependencyGraph::Contains(const FNodeId & InNodeId) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49847)

Комментарий исходника

```
Returns true if the node given a Node Id exists
```

<a id="sym-49899"></a>

## URigDependencyGraph::GetControlRigEditor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 59 · function

```
TSharedRef<IControlRigBaseEditor> URigDependencyGraph::GetControlRigEditor() const
```

AST · строки 59–59

```
59 Возвращает WeakControlRigEditor.Pin().ToSharedRef()
```

<a id="sym-49900"></a>

## URigDependencyGraph::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 62 · prototype

```
UControlRig * URigDependencyGraph::GetControlRig() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49837)

Комментарий исходника

```
Get the control rig we are displaying
```

<a id="sym-49901"></a>

## URigDependencyGraph::GetRigHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 65 · prototype

```
URigHierarchy * URigDependencyGraph::GetRigHierarchy() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49838)

Комментарий исходника

```
Get the hierarchy we are displaying
```

<a id="sym-49902"></a>

## URigDependencyGraph::GetRigVMClient

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 68 · prototype

```
const FRigVMClient * URigDependencyGraph::GetRigVMClient() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49839)

Комментарий исходника

```
Get the client to resolve a node for
```

<a id="sym-49903"></a>

## URigDependencyGraph::RequestRefreshLayout

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 71 · prototype

```
void URigDependencyGraph::RequestRefreshLayout()
```

[Разбор связанной реализации](symbols-0050.md#sym-49840)

Комментарий исходника

```
Requests a layout refresh
```

<a id="sym-49904"></a>

## URigDependencyGraph::RequestRefreshLayout

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 72 · prototype

```
void URigDependencyGraph::RequestRefreshLayout(const TArray<FNodeId> & InNodes)
```

[Разбор связанной реализации](symbols-0050.md#sym-49841)

<a id="sym-49905"></a>

## URigDependencyGraph::NeedsRefreshLayout

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 75 · prototype

```
bool URigDependencyGraph::NeedsRefreshLayout() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49842)

Комментарий исходника

```
Get whether a layout refresh was requested
```

<a id="sym-49906"></a>

## URigDependencyGraph::GetRigDependencyProvider

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 78 · prototype

```
TSharedRef<IRigDependenciesProvider> URigDependencyGraph::GetRigDependencyProvider() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49843)

Комментарий исходника

```
Get the dependency provider we are editing
```

<a id="sym-49907"></a>

## URigDependencyGraph::GetRigDependencyGraphSchema

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 81 · prototype

```
const URigDependencyGraphSchema * URigDependencyGraph::GetRigDependencyGraphSchema() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49844)

Комментарий исходника

```
Get the dependency graph schema
```

<a id="sym-49908"></a>

## URigDependencyGraph::DoesFollowParentRelationShips

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 83 · function

```
bool URigDependencyGraph::DoesFollowParentRelationShips() const
```

AST · строки 83–83

```
83 Возвращает bFollowParentRelationShips
```

<a id="sym-49909"></a>

## URigDependencyGraph::DoesFollowVMRelationShips

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 84 · function

```
bool URigDependencyGraph::DoesFollowVMRelationShips() const
```

AST · строки 84–84

```
84 Возвращает bFollowVMRelationShips
```

<a id="sym-49910"></a>

## URigDependencyGraph::IsContentLocked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 85 · function

```
bool URigDependencyGraph::IsContentLocked() const
```

AST · строки 85–85

```
85 Возвращает bLockContent
```

<a id="sym-49911"></a>

## URigDependencyGraph::SetFollowParentRelationShips

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 87 · prototype

```
void URigDependencyGraph::SetFollowParentRelationShips(bool InFollowParentRelationShips)
```

[Разбор связанной реализации](symbols-0050.md#sym-49854)

<a id="sym-49912"></a>

## URigDependencyGraph::SetFollowControlSpaceRelationships

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 88 · prototype

```
void URigDependencyGraph::SetFollowControlSpaceRelationships(bool InFollowControlSpaceRelationships)
```

[Разбор связанной реализации](symbols-0050.md#sym-49855)

<a id="sym-49913"></a>

## URigDependencyGraph::SetFollowVMRelationShips

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 89 · prototype

```
void URigDependencyGraph::SetFollowVMRelationShips(bool InFollowVMRelationShips)
```

[Разбор связанной реализации](symbols-0050.md#sym-49856)

<a id="sym-49914"></a>

## URigDependencyGraph::SetContentLocked

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 90 · prototype

```
void URigDependencyGraph::SetContentLocked(bool InLockContent)
```

[Разбор связанной реализации](symbols-0050.md#sym-49857)

<a id="sym-49915"></a>

## URigDependencyGraph::GetNodesToExpand

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 92 · prototype

```
TArray<FNodeId> URigDependencyGraph::GetNodesToExpand(const TArray<FNodeId> & InNodeIds,bool bExpandInputs=true,bool bExpandOutputs=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-49916"></a>

## URigDependencyGraph::GetRigVMNodeForInstruction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 94 · prototype

```
const URigVMNode * URigDependencyGraph::GetRigVMNodeForInstruction(const FNodeId & InNodeId) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49860)

<a id="sym-49917"></a>

## URigDependencyGraph::GetRecordForRigVMNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 95 · prototype

```
FRigHierarchyRecord URigDependencyGraph::GetRecordForRigVMNode(const URigVMNode * InNode) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49861)

<a id="sym-49918"></a>

## URigDependencyGraph::GetExternalVariable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 97 · prototype

```
const FRigVMExternalVariableDef * URigDependencyGraph::GetExternalVariable(const FNodeId & InNodeId) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49863)

<a id="sym-49919"></a>

## URigDependencyGraph::Tick

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 99 · prototype

```
void URigDependencyGraph::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0050.md#sym-49864)

<a id="sym-49920"></a>

## URigDependencyGraph::SelectAllNodes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 101 · prototype

```
void URigDependencyGraph::SelectAllNodes()
```

[Разбор связанной реализации](symbols-0050.md#sym-49865)

<a id="sym-49921"></a>

## URigDependencyGraph::RemoveAllNodes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 102 · prototype

```
void URigDependencyGraph::RemoveAllNodes()
```

[Разбор связанной реализации](symbols-0050.md#sym-49867)

<a id="sym-49922"></a>

## URigDependencyGraph::GetAllNodeIds

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 103 · prototype

```
TArray<FNodeId> URigDependencyGraph::GetAllNodeIds() const
```

Реализация для этой записи пока не установлена.

<a id="sym-49923"></a>

## URigDependencyGraph::GetSelectedNodeIds

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 104 · function

```
const TArray<FNodeId> & URigDependencyGraph::GetSelectedNodeIds() const
```

Границы Ctags · строки 104–104

```
104 Возвращает SelectedNodes
```

<a id="sym-49924"></a>

## URigDependencyGraph::RemoveSelectedNodes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 105 · prototype

```
void URigDependencyGraph::RemoveSelectedNodes()
```

[Разбор связанной реализации](symbols-0050.md#sym-49869)

<a id="sym-49925"></a>

## URigDependencyGraph::RemoveUnselectedNodes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 106 · prototype

```
void URigDependencyGraph::RemoveUnselectedNodes()
```

[Разбор связанной реализации](symbols-0050.md#sym-49870)

<a id="sym-49926"></a>

## URigDependencyGraph::RemoveUnrelatedNodes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 107 · prototype

```
void URigDependencyGraph::RemoveUnrelatedNodes()
```

[Разбор связанной реализации](symbols-0050.md#sym-49871)

<a id="sym-49927"></a>

## URigDependencyGraph::SelectLinkedNodes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 108 · prototype

```
void URigDependencyGraph::SelectLinkedNodes(const TArray<FNodeId> & InNodeIds,bool bInputNodes,bool bClearSelection,bool bRecursive)
```

[Разбор связанной реализации](symbols-0050.md#sym-49874)

<a id="sym-49928"></a>

## URigDependencyGraph::SelectNodeIsland

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 109 · prototype

```
void URigDependencyGraph::SelectNodeIsland(const TArray<FNodeId> & InNodeIds,bool bClearSelection)
```

[Разбор связанной реализации](symbols-0050.md#sym-49875)

<a id="sym-49929"></a>

## URigDependencyGraph::ConstructNodes

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 112 · prototype

```
void URigDependencyGraph::ConstructNodes(const TArray<FNodeId> & InNodesToConstruct,bool bExpand)
```

[Разбор связанной реализации](symbols-0050.md#sym-49866)

<a id="sym-49930"></a>

## URigDependencyGraph::UpdateNodeIndices

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 113 · prototype

```
void URigDependencyGraph::UpdateNodeIndices()
```

[Разбор связанной реализации](symbols-0050.md#sym-49872)

<a id="sym-49931"></a>

## URigDependencyGraph::RemoveDependencyGraphNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 114 · prototype

```
void URigDependencyGraph::RemoveDependencyGraphNode(URigDependencyGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0050.md#sym-49873)

<a id="sym-49932"></a>

## URigDependencyGraph::GetAllNodesBounds

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 116 · prototype

```
FBox2D URigDependencyGraph::GetAllNodesBounds() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49876)

<a id="sym-49933"></a>

## URigDependencyGraph::GetSelectedNodesBounds

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 117 · prototype

```
FBox2D URigDependencyGraph::GetSelectedNodesBounds() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49877)

<a id="sym-49934"></a>

## URigDependencyGraph::GetNodesBounds

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 120 · function

```
FBox2D URigDependencyGraph::GetNodesBounds(const RangeType & InNodeIds) const
```

AST · строки 120–132

```
122 Объявляет — FBox2D Bounds(EForceInit::ForceInit);
123 Перебор — for (const FNodeId& NodeId : InNodeIds)
125   Если (const URigDependencyGraphNode* Node = FindNode(NodeId))
127     Объявляет — const FVector2D TopLeft(Node->NodePosX, Node->NodePosY);
128     Обновляет Bounds операцией += с TopLeft + Node->Dimensions
131 Возвращает Bounds
```

<a id="sym-49935"></a>

## URigDependencyGraph::CancelLayout

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 134 · prototype

```
void URigDependencyGraph::CancelLayout()
```

[Разбор связанной реализации](symbols-0050.md#sym-49878)

<a id="sym-49936"></a>

## URigDependencyGraph::OnHierarchyModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 136 · prototype

```
void URigDependencyGraph::OnHierarchyModified(ERigHierarchyNotification InNotification,URigHierarchy * InHierarchy,const FRigNotificationSubject & InSubject)
```

[Разбор связанной реализации](symbols-0050.md#sym-49879)

<a id="sym-49937"></a>

## URigDependencyGraph::OnMetadataChanged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 139 · prototype

```
void URigDependencyGraph::OnMetadataChanged(const FRigElementKey & InKey,const FName & InMetadataName)
```

[Разбор связанной реализации](symbols-0050.md#sym-49880)

<a id="sym-49938"></a>

## URigDependencyGraph::OnSetObjectBeingDebugged

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 142 · prototype

```
void URigDependencyGraph::OnSetObjectBeingDebugged(UObject * InObject)
```

[Разбор связанной реализации](symbols-0050.md#sym-49881)

<a id="sym-49939"></a>

## URigDependencyGraph::OnVMCompiled

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 145 · prototype

```
void URigDependencyGraph::OnVMCompiled(UObject * InAsset,URigVM * InVM,FRigVMExtendedExecuteContext & InExtendedContext)
```

[Разбор связанной реализации](symbols-0050.md#sym-49882)

<a id="sym-49940"></a>

## URigDependencyGraph::OnRigVMGraphModified

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 148 · prototype

```
void URigDependencyGraph::OnRigVMGraphModified(ERigVMGraphNotifType InNotification,URigVMGraph * InRigVMGraph,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0050.md#sym-49883)

<a id="sym-49941"></a>

## URigDependencyGraph::ComputeControlToSpaceMap

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 153 · prototype

```
void URigDependencyGraph::ComputeControlToSpaceMap(const URigHierarchy * InHierarchy,TSet<uint32> * OutHashes,TMap<int32,TArray<int32>> * OutControlToSpace,TMap<int32,TArray<int32>> * OutSpaceToControl)
```

[Разбор связанной реализации](symbols-0050.md#sym-49884)

<a id="sym-49942"></a>

## URigDependencyGraph::FLayoutEdge::FLayoutEdge

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 191 · function

```
URigDependencyGraph::FLayoutEdge::FLayoutEdge()
```

AST · строки 191–198

```
192 Инициализирует — : NodeA(INDEX_NONE) , NodeB(INDEX_NONE) , AnchorA(FVector2D::ZeroVector) , AnchorB(FVector2D::ZeroVector) , Strength(0.f)
197 Пустое тело функции.
```

<a id="sym-49943"></a>

## URigDependencyGraph::FLayoutEdge::FLayoutEdge

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 200 · function

```
URigDependencyGraph::FLayoutEdge::FLayoutEdge(int32 InNodeA,int32 InNodeB,const FVector2D & InAnchorA,const FVector2D & InAnchorB,float InStrength)
```

AST · строки 200–212

```
201 Инициализирует — : NodeA(InNodeA) , NodeB(InNodeB) , AnchorA(InAnchorA) , AnchorB(InAnchorB) , Strength(InStrength)
207 Если (NodeA > NodeB)
209   Вызывает Swap(NodeA, NodeB)
210   Вызывает Swap(AnchorA, AnchorB)
```

<a id="sym-49944"></a>

## URigDependencyGraph::GetTypeHash

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 214 · function

```
uint32 URigDependencyGraph::GetTypeHash(const FLayoutEdge & InEdge)
```

AST · строки 214–217

```
216 Возвращает HashCombine(GetTypeHash(InEdge.NodeA), GetTypeHash(InEdge.NodeB))
```

<a id="sym-49945"></a>

## URigDependencyGraph::FLayoutEdge::operator ==

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 219 · function

```
bool URigDependencyGraph::FLayoutEdge::operator ==(const FLayoutEdge & InOther) const
```

AST · строки 219–222

```
221 Возвращает NodeA == InOther.NodeA && NodeB == InOther.NodeB
```

<a id="sym-49946"></a>

## URigDependencyGraph::FLayoutEdge::operator >

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 224 · function

```
bool URigDependencyGraph::FLayoutEdge::operator >(const FLayoutEdge & InOther) const
```

AST · строки 224–235

```
226 Если (NodeA > InOther.NodeA)
228   Возвращает true
230 Если (NodeA < InOther.NodeA)
232   Возвращает false
234 Возвращает NodeB > InOther.NodeB
```

<a id="sym-49947"></a>

## URigDependencyGraph::FLayoutEdge::operator <

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraph.h, строка 237 · function

```
bool URigDependencyGraph::FLayoutEdge::operator <(const FLayoutEdge & InOther) const
```

AST · строки 237–248

```
239 Если (NodeA < InOther.NodeA)
241   Возвращает true
243 Если (NodeA > InOther.NodeA)
245   Возвращает false
247 Возвращает NodeB < InOther.NodeB
```

<a id="sym-49948"></a>

## FRigDependencyGraphCommands::RegisterCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphCommands.cpp, строка 7 · function

```
void FRigDependencyGraphCommands::RegisterCommands()
```

AST · строки 7–27

```
9 Вызывает UI_COMMAND(FrameSelection, "Frame Selection", "Expands and frames the selection in the tree", EUserInterfaceActionType::Button, FInputChord(EKeys::F))
10 Вызывает UI_COMMAND(JumpToSource, "Jump to Source", "Jumps to the instruction node backing up the dependency node", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::J))
11 Вызывает UI_COMMAND(ShowParentChildRelationships, "Show Parent/Child", "Whether to show or hide parent and child relationships", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::P))
12 Вызывает UI_COMMAND(ShowControlSpaceRelationships, "Show Control Spaces", "Whether to show or hide space relationships for controls", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Shift, EKeys::P))
13 Вызывает UI_COMMAND(ShowInstructionRelationships, "Show VM Nodes", "Whether to show or hide VM based relationships", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::O))
14 Вызывает UI_COMMAND(LockContent, "Lock Content", "Whether or not to sync the content with selection in other views", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::L))
15 Вызывает UI_COMMAND(EnableFlashlight, "Enable Flashlight", "Enable a flashlight around the mouse cursor to brighten up faded out nodes", EUserInterfaceActionType::ToggleButton, FInputChord())
16 Вызывает UI_COMMAND(SelectAllNodes, "Select All", "Selects all nodes in the graph", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::A))
17 Вызывает UI_COMMAND(SelectInputNodes, "Select Inputs", "Selects the linked inputs", EUserInterfaceActionType::Button, FInputChord(EKeys::MiddleMouseButton))
18 Вызывает UI_COMMAND(SelectOutputNodes, "Select Outputs", "Selects the linked outputs", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::MiddleMouseButton))
19 Вызывает UI_COMMAND(SelectNodeIsland, "Select Island", "Selects the linked island", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::MiddleMouseButton))
20 Вызывает UI_COMMAND(RemoveAllNodes, "Clear View", "Hides all nodes", EUserInterfaceActionType::Button, FInputChord(EKeys::X))
21 Вызывает UI_COMMAND(RemoveSelected, "Hide Selection", "Hides the selected nodes", EUserInterfaceActionType::Button, FInputChord(EKeys::Delete))
22 Вызывает UI_COMMAND(RemoveUnrelated, "Hide Unrelated", "Hides nodes that not related to the selection", EUserInterfaceActionType::Button, FInputChord())
23 Вызывает UI_COMMAND(IsolateSelected, "Isolate Selection", "Hides all non-selected nodes", EUserInterfaceActionType::Button, FInputChord(EKeys::I))
24 Вызывает UI_COMMAND(RunLayoutSimulation, "Auto Layout", "Starts a layout simulation to relax the nodes", EUserInterfaceActionType::Button, FInputChord(EKeys::R))
25 Вызывает UI_COMMAND(CancelLayoutSimulation, "Cancel Layout", "Cancels the currently running layout simulation", EUserInterfaceActionType::Button, FInputChord(EKeys::Escape))
26 Вызывает UI_COMMAND(FindNodesByName, "Find Nodes By Name", "Finds nodes by name", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::F))
```

<a id="sym-49949"></a>

## FRigDependencyGraphCommands::FRigDependencyGraphCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphCommands.h, строка 12 · function

```
FRigDependencyGraphCommands::FRigDependencyGraphCommands()
```

AST · строки 12–19

```
12 Инициализирует — : TCommands<FRigDependencyGraphCommands> ( "ControlRigDependencyGraph", NSLOCTEXT("Contexts", "RigDependencyGraph", "Dependencies"), NAME_None, // "MainFrame" // @todo Fix this crash FControlRigEditorStyle::Get().GetStyleSetName() // Icon Style Set )
19 Пустое тело функции.
```

<a id="sym-49950"></a>

## FRigDependencyGraphCommands::RegisterCommands

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphCommands.h, строка 78 · prototype

```
void FRigDependencyGraphCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0050.md#sym-49948)

Комментарий исходника

```
Initialize commands
```

<a id="sym-49951"></a>

## URigDependencyGraphNode::URigDependencyGraphNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 21 · function

```
URigDependencyGraphNode::URigDependencyGraphNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–33

```
22 Инициализирует — : Super(ObjectInitializer)
24 Записывает в Index значение INDEX_NONE
25 Записывает в InputPin значение nullptr
26 Записывает в OutputPin значение nullptr
27 Записывает в NodeBodyColor значение FLinearColor::White
29 Записывает в LayoutPosition значение FVector2D::ZeroVector
30 Записывает в LayoutVelocity значение FVector2D::ZeroVector
31 Записывает в LayoutForce значение FVector2D::ZeroVector
32 Записывает в Dimensions значение FVector2D::ZeroVector
```

<a id="sym-49952"></a>

## URigDependencyGraphNode::SetupRigDependencyNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 35 · function

```
void URigDependencyGraphNode::SetupRigDependencyNode(const FNodeId & InNodeId)
```

AST · строки 35–168

```
37 Записывает в NodeId значение InNodeId
39 Объявляет — const URigHierarchy* Hierarchy = GetRigHierarchy();
40 Если (Hierarchy == nullptr)
42   Завершает вызов без значения
45 Выбор ветви — switch (NodeId.Type)
47   Ветка FNodeId::EType_RigElement
49     Объявляет — const FRigElementKey ElementKey = Hierarchy->GetKey(NodeId.Index);
50     Записывает в NodeTitle значение FText::FromName(ElementKey.Name)
51     Записывает в NodeTooltip значение FText::FromString(ElementKey.ToString())
53     Выбор ветви — switch (ElementKey.Type)
55       Ветка ERigElementType::Bone
57         Записывает в NodeBodyColor значение FControlRigEditorStyle::Get().GetColor(TEXT("ControlRig.DependencyGraph.Colors.Bone"))
58         Выходит из ближайшего цикла или switch — break;
60       Ветка ERigElementType::Control
62         Если (const FRigControlElement* ControlElement = Hierarchy->Find<FRigControlElement>(ElementKey))
64           Если (ControlElement->IsAnimationChannel())
66             Записывает в NodeBodyColor значение FControlRigEditorStyle::Get().GetColor(TEXT("ControlRig.DependencyGraph.Colors.AnimationChannel"))
67             Выходит из ближайшего цикла или switch — break;
70         Записывает в NodeBodyColor значение FControlRigEditorStyle::Get().GetColor(TEXT("ControlRig.DependencyGraph.Colors.Control"))
71         Выходит из ближайшего цикла или switch — break;
73       Ветка ERigElementType::Null
75         Записывает в NodeBodyColor значение FControlRigEditorStyle::Get().GetColor(TEXT("ControlRig.DependencyGraph.Colors.Null"))
76         Выходит из ближайшего цикла или switch — break;
78       Ветка ERigElementType::Socket
80         Записывает в NodeBodyColor значение FControlRigEditorStyle::Get().GetColor(TEXT("ControlRig.DependencyGraph.Colors.Socket"))
81         Выходит из ближайшего цикла или switch — break;
83       Ветка ERigElementType::Connector
85         Записывает в NodeBodyColor значение FControlRigEditorStyle::Get().GetColor(TEXT("ControlRig.DependencyGraph.Colors.Connector"))
86         Выходит из ближайшего цикла или switch — break;
88       Ветка default
90         Выходит из ближайшего цикла или switch — break;
93     Выходит из ближайшего цикла или switch — break;
95   Ветка FNodeId::EType_Metadata
97     Объявляет — const FRigElementKey ElementKey = Hierarchy->GetKey(NodeId.Index);
98     Записывает в NodeTitle значение FText::FromString( FString::Printf(TEXT("%s\n%s"), *NodeId.Name.ToString(), *ElementKey.ToString() ))
103     Записывает в NodeBodyColor значение FControlRigEditorStyle::Get().GetColor(TEXT("ControlRig.DependencyGraph.Colors.Metadata"))
104     Записывает в NodeTooltip значение NodeTitle
105     Выходит из ближайшего цикла или switch — break;
107   Ветка FNodeId::EType_Variable
109     Если (const FRigVMExternalVariableDef* Variable = GetExternalVariable())
111       Записывает в NodeTitle значение FText::FromString(Variable->GetName().ToString())
113     Записывает в NodeBodyColor значение FControlRigEditorStyle::Get().GetColor(TEXT("ControlRig.DependencyGraph.Colors.Variable"))
114     Записывает в NodeTooltip значение NodeTitle
115     Выходит из ближайшего цикла или switch — break;
117   Ветка FNodeId::EType_Instruction
119     Если (const URigVMNode* Node = GetRigVMNodeForInstruction())
121       Записывает в NodeTitle значение FText::FromString(Node->GetNodeTitle())
123       Объявляет — const URigVMFunctionLibrary* FunctionLibrary = Node->GetTypedOuter<URigVMFunctionLibrary>();
124       Если (FunctionLibrary)
126         Объявляет — FText FunctionName;
127         Объявляет — const UObject* Parent = Node->GetOuter();
128         Цикл с условием — while (Parent && Parent != FunctionLibrary)
130           Объявляет — const UObject* GrandParent = Parent->GetOuter();
131           Если (GrandParent == FunctionLibrary)
133             Если (const URigVMLibraryNode* LibraryNode = Cast<URigVMLibraryNode>(Parent))
135               Записывает в FunctionName значение FText::FromName(LibraryNode->GetFunctionIdentifier().GetFunctionFName())
137             Выходит из ближайшего цикла или switch — break;
139           Записывает в Parent значение GrandParent
142         Объявляет — FText Asset, AssetSuffix;
143         Если (FunctionLibrary->GetOutermost() != GetRigVMClient()->GetOuter()->GetOutermost())
145           Объявляет — FString AssetName = FunctionLibrary->GetOutermost()->GetName();
146           Вызывает AssetName.RightChopInline(1 + AssetName.Find(TEXT("/"), ESearchCase::IgnoreCase, ESearchDir::FromEnd))
147           Записывает в Asset значение FText::FromString(AssetName)
148           Записывает в AssetSuffix значение NSLOCTEXT("RigDependencyGraphNode", "AssetSuffix", " - ")
151         Объявляет — const FText NodeTitleFormat = NSLOCTEXT("RigDependencyGraphNode", "NodeTitleFormat", "{0}\n{1}{2}{3}");
152         Записывает в NodeTitle значение FText::Format(NodeTitleFormat, NodeTitle, Asset, AssetSuffix, FunctionName)
153         Записывает в NodeTooltip значение Node->GetToolTipText()
156       Записывает в NodeBodyColor значение FControlRigEditorStyle::Get().GetColor(TEXT("ControlRig.DependencyGraph.Colors.Instruction"))
158     Выходит из ближайшего цикла или switch — break;
160   Ветка default
162     Записывает в NodeTitle значение NSLOCTEXT("RigDependencyGraphNode", "Node", "Node")
163     Записывает в NodeTooltip значение NodeTitle
167 Обновляет NodeBodyColor операцией *= с FLinearColor(0.2f, 0.2f, 0.2f, 1.f)
```

<a id="sym-49953"></a>

## URigDependencyGraphNode::GetDetailsObject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 170 · function

```
UObject * URigDependencyGraphNode::GetDetailsObject()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 170–173

```
172 Возвращает nullptr
```

<a id="sym-49954"></a>

## URigDependencyGraphNode::GetRigDependencyGraph

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 175 · function

```
URigDependencyGraph * URigDependencyGraphNode::GetRigDependencyGraph() const
```

AST · строки 175–178

```
177 Возвращает CastChecked<URigDependencyGraph>(GetOuter())
```

<a id="sym-49955"></a>

## URigDependencyGraphNode::GetNodeTitle

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 180 · function

```
FText URigDependencyGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 180–183

```
182 Возвращает NodeTitle
```

<a id="sym-49956"></a>

## URigDependencyGraphNode::GetNodeBodyTintColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 185 · function

```
FLinearColor URigDependencyGraphNode::GetNodeBodyTintColor() const
```

AST · строки 185–188

```
187 Возвращает NodeBodyColor
```

<a id="sym-49957"></a>

## URigDependencyGraphNode::AllocateDefaultPins

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 190 · function

```
void URigDependencyGraphNode::AllocateDefaultPins()
```

AST · строки 190–196

```
192 Записывает в InputPin значение CreatePin(EEdGraphPinDirection::EGPD_Input, NAME_None, NAME_None, NAME_None)
194 Записывает в OutputPin значение CreatePin(EEdGraphPinDirection::EGPD_Output, NAME_None, NAME_None, NAME_None)
```

<a id="sym-49958"></a>

## URigDependencyGraphNode::GetIconAndTint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 198 · function

```
FSlateIcon URigDependencyGraphNode::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 198–271

```
200 Записывает в OutColor значение FLinearColor::White
202 Выбор ветви — switch (NodeId.Type)
204   Ветка FNodeId::EType_RigElement
206     Объявляет — static const FSlateIcon ControlIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.Tree.Control"));
207     Объявляет — static const FSlateIcon NullIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.Tree.Null"));
208     Объявляет — static const FSlateIcon BoneIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.Tree.BoneImported"));
209     Объявляет — static const FSlateIcon SocketIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.Tree.Socket_Open"));
210     Объявляет — static const FSlateIcon ConnectorIcon = FSlateIcon(FControlRigEditorStyle::Get().GetStyleSetName(), TEXT("ControlRig.ConnectorPrimary"));
211     Объявляет — static const FSlateIcon AnimationChannelIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Kismet.VariableList.TypeIcon"));
213     Если (const URigHierarchy* Hierarchy = GetRigHierarchy())
215       Объявляет — const FRigElementKey ElementKey = Hierarchy->GetKey(NodeId.Index);
217       Выбор ветви — switch (ElementKey.Type)
219         Ветка ERigElementType::Bone
221           Возвращает BoneIcon
223         Ветка ERigElementType::Control
225           Если (const UControlRig* ControlRig = GetControlRig())
227             Если (const FRigControlElement* Control = ControlRig->FindControl(ElementKey.Name))
229               Если (Control->IsAnimationChannel())
231                 Возвращает AnimationChannelIcon
235           Возвращает ControlIcon
237         Ветка ERigElementType::Socket
239           Возвращает SocketIcon
241         Ветка ERigElementType::Connector
243           Возвращает ConnectorIcon
245         Ветка default
247           Возвращает NullIcon
251     Выходит из ближайшего цикла или switch — break;
253   Ветка FNodeId::EType_Metadata
254   Ветка FNodeId::EType_Variable
256     Объявляет — static FSlateIcon TypeIcon(FAppStyle::GetAppStyleSetName(), "Kismet.VariableList.TypeIcon");
257     Возвращает TypeIcon
259   Ветка FNodeId::EType_Instruction
261     Объявляет — static const FSlateIcon NodeIcon(TEXT("RigVMEditorStyle"), TEXT("RigVM.Unit"));
262     Возвращает NodeIcon
264   Ветка default
266     Выходит из ближайшего цикла или switch — break;
270 Возвращает Super::GetIconAndTint(OutColor)
```

<a id="sym-49959"></a>

## URigDependencyGraphNode::GetInputPin

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 273 · function

```
UEdGraphPin & URigDependencyGraphNode::GetInputPin() const
```

Границы Ctags · строки 273–276

```
275 Возвращает *InputPin
```

<a id="sym-49960"></a>

## URigDependencyGraphNode::GetOutputPin

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 278 · function

```
UEdGraphPin & URigDependencyGraphNode::GetOutputPin() const
```

Границы Ctags · строки 278–281

```
280 Возвращает *OutputPin
```

<a id="sym-49961"></a>

## URigDependencyGraphNode::SetDimensions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 283 · function

```
void URigDependencyGraphNode::SetDimensions(const FVector2D & InDimensions)
```

Выполняет присваивание Dimensions из InDimensions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 283–286

```
285 Записывает в Dimensions значение InDimensions
```

<a id="sym-49962"></a>

## URigDependencyGraphNode::GetDependencyDepth

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 288 · function

```
int32 URigDependencyGraphNode::GetDependencyDepth() const
```

AST · строки 288–297

```
290 Если (DependencyDepth.IsSet())
292   Возвращает DependencyDepth.GetValue()
295 Объявляет — TArray<bool> Visited;
296 Возвращает GetDependencyDepth_Impl(Visited)
```

<a id="sym-49963"></a>

## URigDependencyGraphNode::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 299 · function

```
UControlRig * URigDependencyGraphNode::GetControlRig() const
```

AST · строки 299–306

```
301 Если (const URigDependencyGraph* Graph = GetRigDependencyGraph())
303   Возвращает Graph->GetControlRig()
305 Возвращает nullptr
```

<a id="sym-49964"></a>

## URigDependencyGraphNode::GetRigHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 308 · function

```
URigHierarchy * URigDependencyGraphNode::GetRigHierarchy() const
```

AST · строки 308–315

```
310 Если (const URigDependencyGraph* Graph = GetRigDependencyGraph())
312   Возвращает Graph->GetRigHierarchy()
314 Возвращает nullptr
```

<a id="sym-49965"></a>

## URigDependencyGraphNode::GetRigVMClient

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 317 · function

```
const FRigVMClient * URigDependencyGraphNode::GetRigVMClient() const
```

AST · строки 317–324

```
319 Если (const URigDependencyGraph* Graph = GetRigDependencyGraph())
321   Возвращает Graph->GetRigVMClient()
323 Возвращает nullptr
```

<a id="sym-49966"></a>

## URigDependencyGraphNode::GetRigElementKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 326 · function

```
FRigElementKey URigDependencyGraphNode::GetRigElementKey() const
```

AST · строки 326–336

```
328 Если (NodeId.IsElement() || NodeId.IsMetadata())
330   Если (const URigHierarchy* Hierarchy = GetRigHierarchy())
332     Возвращает Hierarchy->GetKey(NodeId.Index)
335 Возвращает FRigElementKey()
```

<a id="sym-49967"></a>

## URigDependencyGraphNode::GetRigElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 338 · function

```
const FRigBaseElement * URigDependencyGraphNode::GetRigElement() const
```

AST · строки 338–348

```
340 Если (NodeId.IsElement() || NodeId.IsMetadata())
342   Если (const URigHierarchy* Hierarchy = GetRigHierarchy())
344     Возвращает Hierarchy->Get(NodeId.Index)
347 Возвращает nullptr
```

<a id="sym-49968"></a>

## URigDependencyGraphNode::GetRigVMNodeForInstruction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 350 · function

```
const URigVMNode * URigDependencyGraphNode::GetRigVMNodeForInstruction() const
```

AST · строки 350–363

```
352 Если (CachedRigVMNode.IsValid())
354   Возвращает CachedRigVMNode.Get()
357 Объявляет — const URigVMNode* SubjectNode = GetRigDependencyGraph()->GetRigVMNodeForInstruction(NodeId);
358 Если (SubjectNode)
360   Записывает в CachedRigVMNode значение SubjectNode
362 Возвращает SubjectNode
```

<a id="sym-49969"></a>

## URigDependencyGraphNode::GetExternalVariable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 365 · function

```
const FRigVMExternalVariableDef * URigDependencyGraphNode::GetExternalVariable() const
```

AST · строки 365–375

```
367 Если (!CachedRigVMExternalVariableDef.IsValid())
369   Если (const FRigVMExternalVariableDef* ExternalVariable = GetRigDependencyGraph()->GetExternalVariable(NodeId))
371     Записывает в CachedRigVMExternalVariableDef значение *ExternalVariable
374 Возвращает &CachedRigVMExternalVariableDef
```

<a id="sym-49970"></a>

## URigDependencyGraphNode::IsFadedOut

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 377 · function

```
bool URigDependencyGraphNode::IsFadedOut() const
```

AST · строки 377–380

```
379 Возвращает GetFadedOutState() < 1.f - SMALL_NUMBER
```

<a id="sym-49971"></a>

## URigDependencyGraphNode::GetFadedOutState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 382 · function

```
float URigDependencyGraphNode::GetFadedOutState() const
```

AST · строки 382–389

```
384 Если (FadedOutOverride.IsSet())
386   Возвращает FadedOutOverride.GetValue()
388 Возвращает bIsFadedOut.Get(false) ? 0.25f : 1.f
```

<a id="sym-49972"></a>

## URigDependencyGraphNode::OverrideFadeOutState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 391 · function

```
void URigDependencyGraphNode::OverrideFadeOutState(TOptional<float> InFadedOutState)
```

Выполняет присваивание FadedOutOverride из InFadedOutState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 391–394

```
393 Записывает в FadedOutOverride значение InFadedOutState
```

<a id="sym-49973"></a>

## URigDependencyGraphNode::GetIslandGuid

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 396 · function

```
const FGuid & URigDependencyGraphNode::GetIslandGuid() const
```

Границы Ctags · строки 396–424

```
398 Если (IslandGuid.IsSet())
400   Возвращает IslandGuid.GetValue()
404 Записывает в IslandGuid значение FGuid()
406 Цикл — for (int32 Phase = 0; Phase < 2; Phase++)
408   Перебор — for (const UEdGraphPin* LinkedPin : (Phase == 0 ? InputPin : OutputPin)->LinkedTo)
410     Если (const URigDependencyGraphNode* LinkedNode = Cast<URigDependencyGraphNode>(LinkedPin->GetOwningNode()))
412       Объявляет — const FGuid& LinkedGuid = LinkedNode->GetIslandGuid();
413       Если (LinkedGuid.IsValid())
415         Записывает в IslandGuid значение LinkedGuid
416         Возвращает LinkedGuid
422 Записывает в IslandGuid значение FGuid::NewGuid()
423 Возвращает IslandGuid.GetValue()
```

<a id="sym-49974"></a>

## URigDependencyGraphNode::InvalidateCache

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 426 · function

```
void URigDependencyGraphNode::InvalidateCache()
```

AST · строки 426–430

```
428 Записывает в CachedRigVMExternalVariableDef значение FRigVMExternalVariableDef()
429 Вызывает CachedRigVMNode.Reset()
```

<a id="sym-49975"></a>

## URigDependencyGraphNode::GetDependencyDepth_Impl

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.cpp, строка 432 · function

```
int32 URigDependencyGraphNode::GetDependencyDepth_Impl(TArray<bool> & InOutVisited) const
```

AST · строки 432–470

```
434 Объявляет — URigDependencyGraph* DependencyGraph = GetRigDependencyGraph();
435 Если (DependencyGraph == nullptr)
437   Возвращает INDEX_NONE
440 Если (InOutVisited.IsEmpty())
442   Вызывает InOutVisited.AddZeroed(DependencyGraph->GetNodes().Num())
445 Если (InOutVisited[Index])
447   Если (!DependencyDepth.IsSet())
449     Записывает в DependencyDepth значение 0
451   Возвращает DependencyDepth.GetValue()
454 Записывает в InOutVisited[Index] значение true
456 Если (InputPin->LinkedTo.IsEmpty())
458   Записывает в DependencyDepth значение 0
459   Возвращает DependencyDepth.GetValue()
462 Перебор — for (const UEdGraphPin* SourcePin : InputPin->LinkedTo)
464   Объявляет — const URigDependencyGraphNode* SourceNode = CastChecked<URigDependencyGraphNode>(SourcePin->GetOwningNode());
465   Записывает в DependencyDepth значение FMath::Max<int32>(SourceNode->GetDependencyDepth_Impl(InOutVisited) + 1, DependencyDepth.Get(INDEX_NONE))
468 Вызывает check(DependencyDepth.IsSet())
469 Возвращает DependencyDepth.GetValue()
```

<a id="sym-49976"></a>

## URigDependencyGraphNode::SetupRigDependencyNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 28 · prototype

```
void URigDependencyGraphNode::SetupRigDependencyNode(const FNodeId & InNodeId)
```

[Разбор связанной реализации](symbols-0050.md#sym-49952)

<a id="sym-49977"></a>

## URigDependencyGraphNode::GetDetailsObject

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 29 · prototype

```
UObject * URigDependencyGraphNode::GetDetailsObject()
```

[Разбор связанной реализации](symbols-0050.md#sym-49953)

<a id="sym-49978"></a>

## URigDependencyGraphNode::GetRigDependencyGraph

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 31 · prototype

```
class:URigDependencyGraph * URigDependencyGraphNode::GetRigDependencyGraph() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49954)

<a id="sym-49979"></a>

## URigDependencyGraphNode::GetNodeTitle

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 34 · prototype

```
FText URigDependencyGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49955)

Комментарий исходника

```
UEdGraphNode implementation
```

<a id="sym-49980"></a>

## URigDependencyGraphNode::GetNodeBodyTintColor

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 35 · prototype

```
FLinearColor URigDependencyGraphNode::GetNodeBodyTintColor() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49956)

<a id="sym-49981"></a>

## URigDependencyGraphNode::GetTooltipText

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 36 · function

```
FText URigDependencyGraphNode::GetTooltipText() const
```

AST · строки 36–36

```
36 Возвращает NodeTooltip
```

<a id="sym-49982"></a>

## URigDependencyGraphNode::AllocateDefaultPins

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 37 · prototype

```
void URigDependencyGraphNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0050.md#sym-49957)

<a id="sym-49983"></a>

## URigDependencyGraphNode::ShowPaletteIconOnNode

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 38 · function

```
bool URigDependencyGraphNode::ShowPaletteIconOnNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-49984"></a>

## URigDependencyGraphNode::GetIconAndTint

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 39 · prototype

```
FSlateIcon URigDependencyGraphNode::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0050.md#sym-49958)

<a id="sym-49985"></a>

## URigDependencyGraphNode::GetIndex

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 41 · function

```
int32 URigDependencyGraphNode::GetIndex() const
```

AST · строки 41–41

```
41 Возвращает Index
```

<a id="sym-49986"></a>

## URigDependencyGraphNode::GetNodeId

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 42 · function

```
const FNodeId & URigDependencyGraphNode::GetNodeId() const
```

Границы Ctags · строки 42–42

```
42 Возвращает NodeId
```

<a id="sym-49987"></a>

## URigDependencyGraphNode::GetInputPin

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 44 · prototype

```
UEdGraphPin & URigDependencyGraphNode::GetInputPin() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49959)

<a id="sym-49988"></a>

## URigDependencyGraphNode::GetOutputPin

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 46 · prototype

```
UEdGraphPin & URigDependencyGraphNode::GetOutputPin() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49960)

<a id="sym-49989"></a>

## URigDependencyGraphNode::SetDimensions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 48 · prototype

```
void URigDependencyGraphNode::SetDimensions(const FVector2D & InDimensions)
```

[Разбор связанной реализации](symbols-0050.md#sym-49961)

<a id="sym-49990"></a>

## URigDependencyGraphNode::GetDimensions

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 49 · function

```
const FVector2D & URigDependencyGraphNode::GetDimensions() const
```

Границы Ctags · строки 49–49

```
49 Возвращает Dimensions
```

<a id="sym-49991"></a>

## URigDependencyGraphNode::GetDependencyDepth

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 51 · prototype

```
int32 URigDependencyGraphNode::GetDependencyDepth() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49962)

<a id="sym-49992"></a>

## URigDependencyGraphNode::GetControlRig

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 54 · prototype

```
UControlRig * URigDependencyGraphNode::GetControlRig() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49963)

Комментарий исходника

```
Get the control rig we are displaying
```

<a id="sym-49993"></a>

## URigDependencyGraphNode::GetRigHierarchy

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 57 · prototype

```
URigHierarchy * URigDependencyGraphNode::GetRigHierarchy() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49964)

Комментарий исходника

```
Get the hierarchy we are displaying
```

<a id="sym-49994"></a>

## URigDependencyGraphNode::GetRigVMClient

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 60 · prototype

```
const FRigVMClient * URigDependencyGraphNode::GetRigVMClient() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49965)

Комментарий исходника

```
Get the client to resolve a node for
```

<a id="sym-49995"></a>

## URigDependencyGraphNode::GetRigElementKey

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 62 · prototype

```
FRigElementKey URigDependencyGraphNode::GetRigElementKey() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49966)

<a id="sym-49996"></a>

## URigDependencyGraphNode::GetRigElement

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 63 · prototype

```
const FRigBaseElement * URigDependencyGraphNode::GetRigElement() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49967)

<a id="sym-49997"></a>

## URigDependencyGraphNode::GetRigVMNodeForInstruction

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 64 · prototype

```
const URigVMNode * URigDependencyGraphNode::GetRigVMNodeForInstruction() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49968)

<a id="sym-49998"></a>

## URigDependencyGraphNode::GetExternalVariable

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 65 · prototype

```
const FRigVMExternalVariableDef * URigDependencyGraphNode::GetExternalVariable() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49969)

<a id="sym-49999"></a>

## URigDependencyGraphNode::IsFadedOut

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 67 · prototype

```
bool URigDependencyGraphNode::IsFadedOut() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49970)

<a id="sym-50000"></a>

## URigDependencyGraphNode::GetFadedOutState

Plugins/Animation/ControlRig/Source/ControlRigEditor/Private/RigDependencyGraph/RigDependencyGraphNode.h, строка 68 · prototype

```
float URigDependencyGraphNode::GetFadedOutState() const
```

[Разбор связанной реализации](symbols-0050.md#sym-49971)

