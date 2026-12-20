# Записи 1108001–1109000

[По модулям](README.md) · [Предыдущий том](symbols-1108.md) · [Следующий том](symbols-1110.md)

<a id="sym-1108001"></a>

## SSubobjectEditor::ForEachNode

Source/Editor/SubobjectEditor/Public/SSubobjectEditor.h, строка 816 · prototype

```
void SSubobjectEditor::ForEachNode(TFunctionRef<void (FSubobjectEditorTreeNode & Data)> Ftor)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107758)

<a id="sym-1108002"></a>

## SSubobjectInstanceEditor::SLATE_BEGIN_ARGS

Source/Editor/SubobjectEditor/Public/SSubobjectInstanceEditor.h, строка 16 · function

```
SSubobjectInstanceEditor::SLATE_BEGIN_ARGS(SSubobjectInstanceEditor)
```

AST · строки 16–20

```
17 Инициализирует — : _ObjectContext(nullptr) , _AllowEditing(true) , _OnSelectionUpdated()
20 Пустое тело функции.
```

<a id="sym-1108003"></a>

## SSubobjectInstanceEditor::SLATE_ATTRIBUTE

Source/Editor/SubobjectEditor/Public/SSubobjectInstanceEditor.h, строка 22 · prototype

```
SSubobjectInstanceEditor::SLATE_ATTRIBUTE(UObject *,ObjectContext)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1108004"></a>

## SSubobjectInstanceEditor::OnDeleteNodes

Source/Editor/SubobjectEditor/Public/SSubobjectInstanceEditor.h, строка 35 · prototype

```
UE_API void SSubobjectInstanceEditor::OnDeleteNodes()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107765)

Комментарий исходника

```
SSubobjectEditor interface
```

<a id="sym-1108005"></a>

## SSubobjectInstanceEditor::CopySelectedNodes

Source/Editor/SubobjectEditor/Public/SSubobjectInstanceEditor.h, строка 36 · prototype

```
UE_API void SSubobjectInstanceEditor::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107766)

<a id="sym-1108006"></a>

## SSubobjectInstanceEditor::OnDuplicateComponent

Source/Editor/SubobjectEditor/Public/SSubobjectInstanceEditor.h, строка 37 · prototype

```
UE_API void SSubobjectInstanceEditor::OnDuplicateComponent()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107767)

<a id="sym-1108007"></a>

## SSubobjectInstanceEditor::PasteNodes

Source/Editor/SubobjectEditor/Public/SSubobjectInstanceEditor.h, строка 38 · prototype

```
UE_API void SSubobjectInstanceEditor::PasteNodes()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107768)

<a id="sym-1108008"></a>

## SSubobjectInstanceEditor::OnAttachToDropAction

Source/Editor/SubobjectEditor/Public/SSubobjectInstanceEditor.h, строка 40 · prototype

```
UE_API void SSubobjectInstanceEditor::OnAttachToDropAction(FSubobjectEditorTreeNodePtrType DroppedOn,const TArray<FSubobjectEditorTreeNodePtrType> & DroppedNodePtrs)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107769)

<a id="sym-1108009"></a>

## SSubobjectInstanceEditor::OnDetachFromDropAction

Source/Editor/SubobjectEditor/Public/SSubobjectInstanceEditor.h, строка 41 · prototype

```
UE_API void SSubobjectInstanceEditor::OnDetachFromDropAction(const TArray<FSubobjectEditorTreeNodePtrType> & DroppedNodePtrs)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107770)

<a id="sym-1108010"></a>

## SSubobjectInstanceEditor::OnMakeNewRootDropAction

Source/Editor/SubobjectEditor/Public/SSubobjectInstanceEditor.h, строка 42 · prototype

```
UE_API void SSubobjectInstanceEditor::OnMakeNewRootDropAction(FSubobjectEditorTreeNodePtrType DroppedNodePtr)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107771)

<a id="sym-1108011"></a>

## SSubobjectInstanceEditor::PostDragDropAction

Source/Editor/SubobjectEditor/Public/SSubobjectInstanceEditor.h, строка 43 · prototype

```
UE_API void SSubobjectInstanceEditor::PostDragDropAction(bool bRegenerateTreeNodes)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107772)

<a id="sym-1108012"></a>

## SSubobjectInstanceEditor::UpdateTree

Source/Editor/SubobjectEditor/Public/SSubobjectInstanceEditor.h, строка 45 · prototype

```
UE_API void SSubobjectInstanceEditor::UpdateTree(bool bRegenerateTreeNodes=true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 228](symbols-1108.md#sym-1107761) · [строка 285](symbols-1108.md#sym-1107765) · [строка 336](symbols-1108.md#sym-1107767) · [строка 402](symbols-1108.md#sym-1107768)

<a id="sym-1108013"></a>

## SSubobjectInstanceEditor::BuildSceneRootDropActionMenu

Source/Editor/SubobjectEditor/Public/SSubobjectInstanceEditor.h, строка 48 · prototype

```
UE_API TSharedPtr<SWidget> SSubobjectInstanceEditor::BuildSceneRootDropActionMenu(FSubobjectEditorTreeNodePtrType DroppedOntoNodePtr,FSubobjectEditorTreeNodePtrType DroppedNodePtr)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107773)

Комментарий исходника

```
Builds a context menu popup for dropping a child node onto the scene root node
```

<a id="sym-1108014"></a>

## SSubobjectInstanceEditor::AddNewSubobject

Source/Editor/SubobjectEditor/Public/SSubobjectInstanceEditor.h, строка 49 · prototype

```
UE_API FSubobjectDataHandle SSubobjectInstanceEditor::AddNewSubobject(const FSubobjectDataHandle & ParentHandle,UClass * NewClass,UObject * AssetOverride,FText & OutFailReason,TUniquePtr<FScopedTransaction> InOngoingTransaction)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107774)

<a id="sym-1108015"></a>

## SSubobjectInstanceEditor::PopulateContextMenuImpl

Source/Editor/SubobjectEditor/Public/SSubobjectInstanceEditor.h, строка 50 · prototype

```
UE_API void SSubobjectInstanceEditor::PopulateContextMenuImpl(UToolMenu * InMenu,TArray<FSubobjectEditorTreeNodePtrType> & InSelectedItems,bool bIsChildActorSubtreeNodeSelected)
```

[Разбор связанной реализации](symbols-1108.md#sym-1107775)

<a id="sym-1108016"></a>

## SSubobjectInstanceEditor::CreateMenuBuilder

Source/Editor/SubobjectEditor/Public/SSubobjectInstanceEditor.h, строка 51 · prototype

```
UE_API FMenuBuilder SSubobjectInstanceEditor::CreateMenuBuilder()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107776)

<a id="sym-1108017"></a>

## SSubobjectInstanceEditor::OnGetApplyChangesToBlueprintTooltip

Source/Editor/SubobjectEditor/Public/SSubobjectInstanceEditor.h, строка 58 · prototype

```
UE_API FText SSubobjectInstanceEditor::OnGetApplyChangesToBlueprintTooltip() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107777)

Комментарий исходника

```
@return the tooltip describing how many properties will be applied to the blueprint
```

<a id="sym-1108018"></a>

## SSubobjectInstanceEditor::OnApplyChangesToBlueprint

Source/Editor/SubobjectEditor/Public/SSubobjectInstanceEditor.h, строка 61 · prototype

```
UE_API void SSubobjectInstanceEditor::OnApplyChangesToBlueprint() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107778)

Комментарий исходника

```
Propagates instance changes to the blueprint
```

<a id="sym-1108019"></a>

## SSubobjectInstanceEditor::OnResetToBlueprintDefaults

Source/Editor/SubobjectEditor/Public/SSubobjectInstanceEditor.h, строка 64 · prototype

```
UE_API void SSubobjectInstanceEditor::OnResetToBlueprintDefaults()
```

[Разбор связанной реализации](symbols-1108.md#sym-1107779)

Комментарий исходника

```
Resets instance changes to the blueprint default
```

<a id="sym-1108020"></a>

## SSubobjectInstanceEditor::OnGetResetToBlueprintDefaultsTooltip

Source/Editor/SubobjectEditor/Public/SSubobjectInstanceEditor.h, строка 67 · prototype

```
UE_API FText SSubobjectInstanceEditor::OnGetResetToBlueprintDefaultsTooltip() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107780)

Комментарий исходника

```
@return the tooltip describing how many properties will be reset to the blueprint default
```

<a id="sym-1108021"></a>

## USubobjectEditorMenuContext::GetSelectedObjects

Source/Editor/SubobjectEditor/Public/SubobjectEditorMenuContext.h, строка 26 · prototype

```
UE_API TArray<UObject * > USubobjectEditorMenuContext::GetSelectedObjects() const
```

[Разбор связанной реализации](symbols-1108.md#sym-1107760)

<a id="sym-1108022"></a>

## NSwarm::FSwarmInterfaceImpl::FSwarmInterfaceImpl

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 46 · prototype

```
NSwarm::FSwarmInterfaceImpl::FSwarmInterfaceImpl(void)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108059)

<a id="sym-1108023"></a>

## NSwarm::FSwarmInterfaceImpl::~FSwarmInterfaceImpl

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 47 · prototype

```
NSwarm::FSwarmInterfaceImpl::~FSwarmInterfaceImpl(void)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108060)

<a id="sym-1108024"></a>

## NSwarm::FSwarmInterfaceImpl::OpenConnection

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 48 · prototype

```
int32 NSwarm::FSwarmInterfaceImpl::OpenConnection(FConnectionCallback CallbackFunc,void * CallbackData,TLogFlags LoggingFlags,const TCHAR * OptionsFolder)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108061)

<a id="sym-1108025"></a>

## NSwarm::FSwarmInterfaceImpl::CloseConnection

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 49 · prototype

```
int32 NSwarm::FSwarmInterfaceImpl::CloseConnection(void)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108062)

<a id="sym-1108026"></a>

## NSwarm::FSwarmInterfaceImpl::SendMessage

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 50 · prototype

```
int32 NSwarm::FSwarmInterfaceImpl::SendMessage(const FMessage & Message)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108063)

<a id="sym-1108027"></a>

## NSwarm::FSwarmInterfaceImpl::AddChannel

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 51 · prototype

```
int32 NSwarm::FSwarmInterfaceImpl::AddChannel(const TCHAR * FullPath,const TCHAR * ChannelName)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108064)

<a id="sym-1108028"></a>

## NSwarm::FSwarmInterfaceImpl::TestChannel

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 52 · prototype

```
int32 NSwarm::FSwarmInterfaceImpl::TestChannel(const TCHAR * ChannelName)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108065)

<a id="sym-1108029"></a>

## NSwarm::FSwarmInterfaceImpl::OpenChannel

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 53 · prototype

```
int32 NSwarm::FSwarmInterfaceImpl::OpenChannel(const TCHAR * ChannelName,TChannelFlags ChannelFlags)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108066)

<a id="sym-1108030"></a>

## NSwarm::FSwarmInterfaceImpl::CloseChannel

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 54 · prototype

```
int32 NSwarm::FSwarmInterfaceImpl::CloseChannel(int32 Channel)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108067)

<a id="sym-1108031"></a>

## NSwarm::FSwarmInterfaceImpl::WriteChannel

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 55 · prototype

```
int32 NSwarm::FSwarmInterfaceImpl::WriteChannel(int32 Channel,const void * Data,int32 DataSize)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108068)

<a id="sym-1108032"></a>

## NSwarm::FSwarmInterfaceImpl::ReadChannel

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 56 · prototype

```
int32 NSwarm::FSwarmInterfaceImpl::ReadChannel(int32 Channel,void * Data,int32 DataSize)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108069)

<a id="sym-1108033"></a>

## NSwarm::FSwarmInterfaceImpl::OpenJob

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 57 · prototype

```
int32 NSwarm::FSwarmInterfaceImpl::OpenJob(const FGuid & JobGuid)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108070)

<a id="sym-1108034"></a>

## NSwarm::FSwarmInterfaceImpl::BeginJobSpecification

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 58 · prototype

```
int32 NSwarm::FSwarmInterfaceImpl::BeginJobSpecification(const FJobSpecification & Specification32,const FJobSpecification & Specification64)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108071)

<a id="sym-1108035"></a>

## NSwarm::FSwarmInterfaceImpl::AddTask

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 59 · prototype

```
int32 NSwarm::FSwarmInterfaceImpl::AddTask(const FTaskSpecification & Specification)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108072)

<a id="sym-1108036"></a>

## NSwarm::FSwarmInterfaceImpl::EndJobSpecification

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 60 · prototype

```
int32 NSwarm::FSwarmInterfaceImpl::EndJobSpecification(void)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108073)

<a id="sym-1108037"></a>

## NSwarm::FSwarmInterfaceImpl::CloseJob

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 61 · prototype

```
int32 NSwarm::FSwarmInterfaceImpl::CloseJob(void)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108074)

<a id="sym-1108038"></a>

## NSwarm::FSwarmInterfaceImpl::Log

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 62 · prototype

```
int32 NSwarm::FSwarmInterfaceImpl::Log(TVerbosityLevel Verbosity,TLogColour TextColour,const TCHAR * Message)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108075)

<a id="sym-1108039"></a>

## NSwarm::FSwarmInterfaceImpl::InitSwarmInterfaceManaged

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 63 · prototype

```
bool NSwarm::FSwarmInterfaceImpl::InitSwarmInterfaceManaged(const TCHAR * SwarmInterfacePath)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108076)

<a id="sym-1108040"></a>

## NSwarm::FSwarmInterface::Initialize

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 72 · function

```
bool NSwarm::FSwarmInterface::Initialize(const TCHAR * SwarmInterfacePath)
```

Внешние ветви препроцессора по исходному тексту

```
#if !USE_LOCAL_SWARM_INTERFACE
```

AST · строки 72–87

```
74 Если (GInstance == NULL)
76   Если (!FSwarmInterfaceImpl::InitSwarmInterfaceManaged(SwarmInterfacePath))
78     Возвращает false
80   Иначе
82     Записывает в GInstance значение new FSwarmInterfaceImpl()
86 Возвращает true
```

<a id="sym-1108041"></a>

## NSwarm::FSwarmInterface::Get

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 89 · function

```
FSwarmInterface & NSwarm::FSwarmInterface::Get(void)
```

Внешние ветви препроцессора по исходному тексту

```
#if !USE_LOCAL_SWARM_INTERFACE
```

Границы Ctags · строки 89–92

```
91 Возвращает ( *GInstance )
```

<a id="sym-1108042"></a>

## NSwarm::RegisterSwarmOpenConnectionProc

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 129 · function

```
DLLEXPORT void NSwarm::RegisterSwarmOpenConnectionProc(SwarmOpenConnectionProc Proc)
```

Выполняет присваивание SwarmOpenConnection из Proc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–129

```
129 Записывает в SwarmOpenConnection значение Proc
```

<a id="sym-1108043"></a>

## NSwarm::RegisterSwarmCloseConnectionProc

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 130 · function

```
DLLEXPORT void NSwarm::RegisterSwarmCloseConnectionProc(SwarmCloseConnectionProc Proc)
```

Выполняет присваивание SwarmCloseConnection из Proc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 130–130

```
130 Записывает в SwarmCloseConnection значение Proc
```

<a id="sym-1108044"></a>

## NSwarm::RegisterSwarmSendMessageProc

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 131 · function

```
DLLEXPORT void NSwarm::RegisterSwarmSendMessageProc(SwarmSendMessageProc Proc)
```

Выполняет присваивание SwarmSendMessage из Proc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–131

```
131 Записывает в SwarmSendMessage значение Proc
```

<a id="sym-1108045"></a>

## NSwarm::RegisterSwarmAddChannelProc

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 132 · function

```
DLLEXPORT void NSwarm::RegisterSwarmAddChannelProc(SwarmAddChannelProc Proc)
```

Выполняет присваивание SwarmAddChannel из Proc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–132

```
132 Записывает в SwarmAddChannel значение Proc
```

<a id="sym-1108046"></a>

## NSwarm::RegisterSwarmTestChannelProc

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 133 · function

```
DLLEXPORT void NSwarm::RegisterSwarmTestChannelProc(SwarmTestChannelProc Proc)
```

Выполняет присваивание SwarmTestChannel из Proc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–133

```
133 Записывает в SwarmTestChannel значение Proc
```

<a id="sym-1108047"></a>

## NSwarm::RegisterSwarmOpenChannelProc

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 134 · function

```
DLLEXPORT void NSwarm::RegisterSwarmOpenChannelProc(SwarmOpenChannelProc Proc)
```

Выполняет присваивание SwarmOpenChannel из Proc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–134

```
134 Записывает в SwarmOpenChannel значение Proc
```

<a id="sym-1108048"></a>

## NSwarm::RegisterSwarmCloseChannelProc

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 135 · function

```
DLLEXPORT void NSwarm::RegisterSwarmCloseChannelProc(SwarmCloseChannelProc Proc)
```

Выполняет присваивание SwarmCloseChannel из Proc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–135

```
135 Записывает в SwarmCloseChannel значение Proc
```

<a id="sym-1108049"></a>

## NSwarm::RegisterSwarmWriteChannelProc

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 136 · function

```
DLLEXPORT void NSwarm::RegisterSwarmWriteChannelProc(SwarmWriteChannelProc Proc)
```

Выполняет присваивание SwarmWriteChannel из Proc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–136

```
136 Записывает в SwarmWriteChannel значение Proc
```

<a id="sym-1108050"></a>

## NSwarm::RegisterSwarmReadChannelProc

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 137 · function

```
DLLEXPORT void NSwarm::RegisterSwarmReadChannelProc(SwarmReadChannelProc Proc)
```

Выполняет присваивание SwarmReadChannel из Proc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–137

```
137 Записывает в SwarmReadChannel значение Proc
```

<a id="sym-1108051"></a>

## NSwarm::RegisterSwarmOpenJobProc

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 138 · function

```
DLLEXPORT void NSwarm::RegisterSwarmOpenJobProc(SwarmOpenJobProc Proc)
```

Выполняет присваивание SwarmOpenJob из Proc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–138

```
138 Записывает в SwarmOpenJob значение Proc
```

<a id="sym-1108052"></a>

## NSwarm::RegisterSwarmBeginJobSpecificationProc

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 139 · function

```
DLLEXPORT void NSwarm::RegisterSwarmBeginJobSpecificationProc(SwarmBeginJobSpecificationProc Proc)
```

Выполняет присваивание SwarmBeginJobSpecification из Proc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–139

```
139 Записывает в SwarmBeginJobSpecification значение Proc
```

<a id="sym-1108053"></a>

## NSwarm::RegisterSwarmAddTaskProc

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 140 · function

```
DLLEXPORT void NSwarm::RegisterSwarmAddTaskProc(SwarmAddTaskProc Proc)
```

Выполняет присваивание SwarmAddTask из Proc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–140

```
140 Записывает в SwarmAddTask значение Proc
```

<a id="sym-1108054"></a>

## NSwarm::RegisterSwarmEndJobSpecificationProc

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 141 · function

```
DLLEXPORT void NSwarm::RegisterSwarmEndJobSpecificationProc(SwarmEndJobSpecificationProc Proc)
```

Выполняет присваивание SwarmEndJobSpecification из Proc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–141

```
141 Записывает в SwarmEndJobSpecification значение Proc
```

<a id="sym-1108055"></a>

## NSwarm::RegisterSwarmCloseJobProc

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 142 · function

```
DLLEXPORT void NSwarm::RegisterSwarmCloseJobProc(SwarmCloseJobProc Proc)
```

Выполняет присваивание SwarmCloseJob из Proc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–142

```
142 Записывает в SwarmCloseJob значение Proc
```

<a id="sym-1108056"></a>

## NSwarm::RegisterSwarmLogProc

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 143 · function

```
DLLEXPORT void NSwarm::RegisterSwarmLogProc(SwarmLogProc Proc)
```

Выполняет присваивание SwarmLog из Proc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–143

```
143 Записывает в SwarmLog значение Proc
```

<a id="sym-1108057"></a>

## NSwarm::DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 145 · prototype

```
NSwarm::DECLARE_LOG_CATEGORY_EXTERN(LogSwarmInterface,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1108058"></a>

## NSwarm::DEFINE_LOG_CATEGORY

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 146 · function

```
NSwarm::DEFINE_LOG_CATEGORY(LogSwarmInterface)
```

Границы Ctags · строки 146–162

```
150 Выбор ветви — switch (Verbosity)
152   Ветка VERBOSITY_Critical
153     Вызывает UE_LOG_CLINKAGE(LogSwarmInterface, Error, TEXT("%s"), Message)
154     Выходит из ближайшего цикла или switch — break;
155   Ветка VERBOSITY_Complex
156     Вызывает UE_LOG_CLINKAGE(LogSwarmInterface, Warning, TEXT("%s"), Message)
157     Выходит из ближайшего цикла или switch — break;
158   Ветка default
159     Вызывает UE_LOG_CLINKAGE(LogSwarmInterface, Log, TEXT("%s"), Message)
160     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1108059"></a>

## NSwarm::FSwarmInterfaceImpl::FSwarmInterfaceImpl

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 164 · function

```
NSwarm::FSwarmInterfaceImpl::FSwarmInterfaceImpl(void)
```

AST · строки 164–166

```
165 Пустое тело функции.
```

<a id="sym-1108060"></a>

## NSwarm::FSwarmInterfaceImpl::~FSwarmInterfaceImpl

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 168 · function

```
NSwarm::FSwarmInterfaceImpl::~FSwarmInterfaceImpl(void)
```

AST · строки 168–170

```
169 Пустое тело функции.
```

<a id="sym-1108061"></a>

## NSwarm::FSwarmInterfaceImpl::OpenConnection

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 179 · function

```
int32 NSwarm::FSwarmInterfaceImpl::OpenConnection(FConnectionCallback CallbackFunc,void * CallbackData,TLogFlags LoggingFlags,const TCHAR * OptionsFolder)
```

Возвращает результат SwarmOpenConnection с аргументами CallbackFunc, CallbackData, LoggingFlags, OptionsFolder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–184

```
183 Возвращает SwarmOpenConnection(CallbackFunc, CallbackData, LoggingFlags, OptionsFolder)
```

<a id="sym-1108062"></a>

## NSwarm::FSwarmInterfaceImpl::CloseConnection

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 191 · function

```
int32 NSwarm::FSwarmInterfaceImpl::CloseConnection(void)
```

Возвращает результат SwarmCloseConnection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает SwarmCloseConnection()
```

<a id="sym-1108063"></a>

## NSwarm::FSwarmInterfaceImpl::SendMessage

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 203 · function

```
int32 NSwarm::FSwarmInterfaceImpl::SendMessage(const FMessage & Message)
```

Возвращает результат SwarmSendMessage с аргументами &Message. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает SwarmSendMessage(&Message)
```

<a id="sym-1108064"></a>

## NSwarm::FSwarmInterfaceImpl::AddChannel

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 217 · function

```
int32 NSwarm::FSwarmInterfaceImpl::AddChannel(const TCHAR * FullPath,const TCHAR * ChannelName)
```

AST · строки 217–236

```
219 Если (FullPath == NULL)
221   Возвращает SWARM_ERROR_INVALID_ARG1
224 Если (ChannelName == NULL)
226   Возвращает SWARM_ERROR_INVALID_ARG2
229 Объявляет — int32 ReturnValue = SwarmAddChannel(FullPath, ChannelName);
230 Если (ReturnValue < 0)
232   Вызывает SendMessage(FInfoMessage(TEXT("Error, fatal in AddChannel")))
235 Возвращает ReturnValue
```

<a id="sym-1108065"></a>

## NSwarm::FSwarmInterfaceImpl::TestChannel

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 245 · function

```
int32 NSwarm::FSwarmInterfaceImpl::TestChannel(const TCHAR * ChannelName)
```

AST · строки 245–261

```
247 Если ( ChannelName == NULL )
249   Возвращает SWARM_ERROR_INVALID_ARG1
252 Объявляет — int32 ReturnValue = SwarmTestChannel( ChannelName );
254 Если ( ( ReturnValue < 0 ) && ( ReturnValue != SWARM_ERROR_FILE_FOUND_NOT ) )
257   Вызывает SendMessage( FInfoMessage( TEXT( "Error, fatal in TestChannel" ) ) )
260 Возвращает ( ReturnValue )
```

<a id="sym-1108066"></a>

## NSwarm::FSwarmInterfaceImpl::OpenChannel

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 271 · function

```
int32 NSwarm::FSwarmInterfaceImpl::OpenChannel(const TCHAR * ChannelName,TChannelFlags ChannelFlags)
```

AST · строки 271–285

```
273 Если ( ChannelName == NULL )
275   Возвращает ( SWARM_ERROR_INVALID_ARG1 )
278 Объявляет — int32 ReturnValue = SwarmOpenChannel( ChannelName, ChannelFlags );
279 Если ( ReturnValue < 0 && (ChannelFlags & SWARM_CHANNEL_ACCESS_WRITE) )
281   Вызывает SendMessage( FInfoMessage( TEXT( "Error, fatal in OpenChannel" ) ) )
284 Возвращает ( ReturnValue )
```

<a id="sym-1108067"></a>

## NSwarm::FSwarmInterfaceImpl::CloseChannel

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 294 · function

```
int32 NSwarm::FSwarmInterfaceImpl::CloseChannel(int32 Channel)
```

AST · строки 294–308

```
296 Если ( Channel < 0 )
298   Возвращает ( SWARM_ERROR_INVALID_ARG1 )
301 Объявляет — int32 ReturnValue = SwarmCloseChannel( Channel );
302 Если ( ReturnValue < 0 )
304   Вызывает SendMessage( FInfoMessage( TEXT( "Error, fatal in CloseChannel" ) ) )
307 Возвращает ( ReturnValue )
```

<a id="sym-1108068"></a>

## NSwarm::FSwarmInterfaceImpl::WriteChannel

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 319 · function

```
int32 NSwarm::FSwarmInterfaceImpl::WriteChannel(int32 Channel,const void * Data,int32 DataSize)
```

AST · строки 319–343

```
321 Если ( Channel < 0 )
323   Возвращает ( SWARM_ERROR_INVALID_ARG1 )
326 Если ( Data == NULL )
328   Возвращает ( SWARM_ERROR_INVALID_ARG2 )
331 Если ( DataSize < 0 )
333   Возвращает ( SWARM_ERROR_INVALID_ARG3 )
336 Объявляет — int32 ReturnValue = SwarmWriteChannel( Channel, Data, DataSize );
337 Если ( ReturnValue < 0 )
339   Вызывает SendMessage( FInfoMessage( TEXT( "Error, fatal in WriteChannel" ) ) )
342 Возвращает ( ReturnValue )
```

<a id="sym-1108069"></a>

## NSwarm::FSwarmInterfaceImpl::ReadChannel

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 354 · function

```
int32 NSwarm::FSwarmInterfaceImpl::ReadChannel(int32 Channel,void * Data,int32 DataSize)
```

AST · строки 354–378

```
356 Если ( Channel < 0 )
358   Возвращает ( SWARM_ERROR_INVALID_ARG1 )
361 Если ( Data == NULL )
363   Возвращает ( SWARM_ERROR_INVALID_ARG2 )
366 Если ( DataSize < 0 )
368   Возвращает ( SWARM_ERROR_INVALID_ARG3 )
371 Объявляет — int32 ReturnValue = SwarmReadChannel( Channel, Data, DataSize );
372 Если ( ReturnValue < 0 )
374   Вызывает SendMessage( FInfoMessage( TEXT( "Error, fatal in ReadChannel" ) ) )
377 Возвращает ( ReturnValue )
```

<a id="sym-1108070"></a>

## NSwarm::FSwarmInterfaceImpl::OpenJob

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 389 · function

```
int32 NSwarm::FSwarmInterfaceImpl::OpenJob(const FGuid & JobGuid)
```

AST · строки 389–398

```
391 Объявляет — int32 ReturnValue = SwarmOpenJob( &JobGuid );
392 Если ( ReturnValue < 0 )
394   Вызывает SendMessage( FInfoMessage( TEXT(" Error, fatal in OpenJob" ) ) )
397 Возвращает ( ReturnValue )
```

<a id="sym-1108071"></a>

## NSwarm::FSwarmInterfaceImpl::BeginJobSpecification

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 415 · function

```
int32 NSwarm::FSwarmInterfaceImpl::BeginJobSpecification(const FJobSpecification & Specification32,const FJobSpecification & Specification64)
```

AST · строки 415–442

```
417 Если ( Specification32.ExecutableName == NULL && Specification64.ExecutableName == NULL )
419   Возвращает ( SWARM_ERROR_INVALID_ARG )
422 Если ( Specification32.Parameters == NULL && Specification64.Parameters == NULL )
424   Возвращает ( SWARM_ERROR_INVALID_ARG )
427 Если ( (Specification32.RequiredDependencyCount > 0 && Specification32.RequiredDependencies == NULL) || (Specification32.OptionalDependencyCount > 0 && Specification32.OptionalDependencies == NULL) || (Specification64.RequiredDependencyCount > 0 && Specification64.RequiredDependencies == NULL) || (Specification64.OptionalDependencyCount > 0 && Specification64.OptionalDependencies == NULL) )
432   Возвращает ( SWARM_ERROR_INVALID_ARG )
435 Объявляет — int32 ReturnValue = SwarmBeginJobSpecification( &Specification32, &Specification64 );
436 Если ( ReturnValue < 0 )
438   Вызывает SendMessage( FInfoMessage( TEXT("Error, fatal in BeginJobSpecification" ) ) )
441 Возвращает ( ReturnValue )
```

<a id="sym-1108072"></a>

## NSwarm::FSwarmInterfaceImpl::AddTask

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 451 · function

```
int32 NSwarm::FSwarmInterfaceImpl::AddTask(const FTaskSpecification & Specification)
```

AST · строки 451–471

```
453 Если ( Specification.Parameters == NULL )
455   Возвращает ( SWARM_ERROR_INVALID_ARG )
458 Если ( ( Specification.DependencyCount > 0 ) && ( Specification.Dependencies == NULL ) )
461   Возвращает ( SWARM_ERROR_INVALID_ARG )
464 Объявляет — int32 ReturnValue = SwarmAddTask( &Specification );
465 Если ( ReturnValue < 0 )
467   Вызывает SendMessage( FInfoMessage( TEXT( "Error, fatal in AddTask" ) ) )
470 Возвращает ( ReturnValue )
```

<a id="sym-1108073"></a>

## NSwarm::FSwarmInterfaceImpl::EndJobSpecification

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 480 · function

```
int32 NSwarm::FSwarmInterfaceImpl::EndJobSpecification(void)
```

AST · строки 480–489

```
482 Объявляет — int32 ReturnValue = SwarmEndJobSpecification();
483 Если ( ReturnValue < 0 )
485   Вызывает SendMessage( FInfoMessage( TEXT("Error, fatal in EndJobSpecification" ) ) )
488 Возвращает ( ReturnValue )
```

<a id="sym-1108074"></a>

## NSwarm::FSwarmInterfaceImpl::CloseJob

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 498 · function

```
int32 NSwarm::FSwarmInterfaceImpl::CloseJob(void)
```

AST · строки 498–507

```
500 Объявляет — int32 ReturnValue = SwarmCloseJob();
501 Если ( ReturnValue < 0 )
503   Вызывает SendMessage( FInfoMessage( TEXT("Error, fatal in CloseJob" ) ) )
506 Возвращает ( ReturnValue )
```

<a id="sym-1108075"></a>

## NSwarm::FSwarmInterfaceImpl::Log

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 516 · function

```
int32 NSwarm::FSwarmInterfaceImpl::Log(TVerbosityLevel Verbosity,TLogColour TextColour,const TCHAR * Message)
```

AST · строки 516–526

```
518 Если ( Message == NULL )
520   Возвращает ( SWARM_ERROR_NULL_POINTER )
523 Объявляет — int32 ReturnValue = SwarmLog( Verbosity, TextColour, Message );
525 Возвращает ( ReturnValue )
```

<a id="sym-1108076"></a>

## NSwarm::FSwarmInterfaceImpl::InitSwarmInterfaceManaged

Source/Editor/SwarmInterface/Private/SwarmInterface.cpp, строка 528 · function

```
bool NSwarm::FSwarmInterfaceImpl::InitSwarmInterfaceManaged(const TCHAR * SwarmInterfaceDLLPath)
```

AST · строки 528–586

```
530 Ветка препроцессора — #if PLATFORM_WINDOWS && !PLATFORM_CPU_ARM_FAMILY
531   Объявляет — ICLRMetaHost *MetaHost = NULL;
532   Объявляет — ICLRRuntimeHost* RuntimeHost = NULL;
534   Объявляет — HRESULT Result = CLRCreateInstance(CLSID_CLRMetaHost, IID_ICLRMetaHost, (LPVOID*)&MetaHost);
536   Если ( ensureMsgf(SUCCEEDED(Result), TEXT("Error creating the Swarm instance.") ))
538     Объявляет — TCHAR NetFrameworkVersion[255];
539     Объявляет — uint32 VersionLength = 255;
540     Записывает в Result значение MetaHost->GetVersionFromFile(SwarmInterfaceDLLPath, NetFrameworkVersion, (unsigned long*)&VersionLength)
541     Если (FAILED(Result))
543       Записывает в SwarmInterfaceDLLPath значение TEXT("SwarmInterface.dll")
544       Записывает в Result значение MetaHost->GetVersionFromFile(SwarmInterfaceDLLPath, NetFrameworkVersion, (unsigned long*)&VersionLength)
547     Если (ensureMsgf(SUCCEEDED(Result), TEXT("Invalid Swarm version.")))
549       Объявляет — ICLRRuntimeInfo *RuntimeInfo = NULL;
550       Записывает в Result значение MetaHost->GetRuntime(NetFrameworkVersion, IID_ICLRRuntimeInfo, (LPVOID*)&RuntimeInfo)
552       Если (ensureMsgf(SUCCEEDED(Result), TEXT("Error requesting Swarm runtime info.")))
554         Записывает в Result значение RuntimeInfo->GetInterface(CLSID_CLRRuntimeHost, IID_ICLRRuntimeHost, (LPVOID*)&RuntimeHost)
555         Вызывает ensureMsgf( SUCCEEDED(Result), TEXT("Error requesting Swarm interface.") )
560   Если (SUCCEEDED(Result))
562     Записывает в Result значение RuntimeHost->Start()
563     Вызывает ensureMsgf(SUCCEEDED(Result), TEXT("Cannot start Swarm runtime host."))
566   Если (FAILED(Result))
568     Вызывает ensureMsgf( false, TEXT("Error initializing Swarm interface."))
569     Возвращает false
572   Объявляет — TCHAR SwarmInterfaceDllName[MAX_PATH];
573   Вызывает GetModuleFileName((HINSTANCE)&__ImageBase, SwarmInterfaceDllName, MAX_PATH)
575   Объявляет — uint32 ReturnValue = 0;
576   Записывает в Result значение RuntimeHost->ExecuteInDefaultAppDomain(SwarmInterfaceDLLPath, TEXT("NSwarm.FSwarmInterface"), TEXT("InitCppBridgeCallbacks"), SwarmInterfaceDllName, (unsigned long*)&ReturnValue)
578   Если (FAILED(Result))
580     Вызывает ensureMsgf(false, TEXT("Error creating Swarm instance bridge."))
581     Возвращает false
585 Возвращает true
```

<a id="sym-1108077"></a>

## NSwarm::FSwarmInterfaceLocalImpl::FSwarmInterfaceLocalImpl

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 35 · prototype

```
NSwarm::FSwarmInterfaceLocalImpl::FSwarmInterfaceLocalImpl(void)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108113)

<a id="sym-1108078"></a>

## NSwarm::FSwarmInterfaceLocalImpl::~FSwarmInterfaceLocalImpl

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 36 · prototype

```
NSwarm::FSwarmInterfaceLocalImpl::~FSwarmInterfaceLocalImpl(void)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108114)

<a id="sym-1108079"></a>

## NSwarm::FSwarmInterfaceLocalImpl::OpenConnection

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 37 · prototype

```
int32 NSwarm::FSwarmInterfaceLocalImpl::OpenConnection(FConnectionCallback CallbackFunc,void * CallbackData,TLogFlags LoggingFlags,const TCHAR * OptionsFolder)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108116)

<a id="sym-1108080"></a>

## NSwarm::FSwarmInterfaceLocalImpl::CloseConnection

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 38 · prototype

```
int32 NSwarm::FSwarmInterfaceLocalImpl::CloseConnection(void)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108117)

<a id="sym-1108081"></a>

## NSwarm::FSwarmInterfaceLocalImpl::SendMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 39 · prototype

```
int32 NSwarm::FSwarmInterfaceLocalImpl::SendMessage(const FMessage & Message)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108118)

<a id="sym-1108082"></a>

## NSwarm::FSwarmInterfaceLocalImpl::AddChannel

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 40 · prototype

```
int32 NSwarm::FSwarmInterfaceLocalImpl::AddChannel(const TCHAR * FullPath,const TCHAR * ChannelName)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108130)

<a id="sym-1108083"></a>

## NSwarm::FSwarmInterfaceLocalImpl::TestChannel

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 41 · prototype

```
int32 NSwarm::FSwarmInterfaceLocalImpl::TestChannel(const TCHAR * ChannelName)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108131)

<a id="sym-1108084"></a>

## NSwarm::FSwarmInterfaceLocalImpl::OpenChannel

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 42 · prototype

```
int32 NSwarm::FSwarmInterfaceLocalImpl::OpenChannel(const TCHAR * ChannelName,TChannelFlags ChannelFlags)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108132)

<a id="sym-1108085"></a>

## NSwarm::FSwarmInterfaceLocalImpl::CloseChannel

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 43 · prototype

```
int32 NSwarm::FSwarmInterfaceLocalImpl::CloseChannel(int32 Channel)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108133)

<a id="sym-1108086"></a>

## NSwarm::FSwarmInterfaceLocalImpl::WriteChannel

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 44 · prototype

```
int32 NSwarm::FSwarmInterfaceLocalImpl::WriteChannel(int32 Channel,const void * Data,int32 DataSize)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108134)

<a id="sym-1108087"></a>

## NSwarm::FSwarmInterfaceLocalImpl::ReadChannel

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 45 · prototype

```
int32 NSwarm::FSwarmInterfaceLocalImpl::ReadChannel(int32 Channel,void * Data,int32 DataSize)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108135)

<a id="sym-1108088"></a>

## NSwarm::FSwarmInterfaceLocalImpl::OpenJob

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 46 · prototype

```
int32 NSwarm::FSwarmInterfaceLocalImpl::OpenJob(const FGuid & JobGuid)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108136)

<a id="sym-1108089"></a>

## NSwarm::FSwarmInterfaceLocalImpl::BeginJobSpecification

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 47 · prototype

```
int32 NSwarm::FSwarmInterfaceLocalImpl::BeginJobSpecification(const FJobSpecification & Specification32,const FJobSpecification & Specification64)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108137)

<a id="sym-1108090"></a>

## NSwarm::FSwarmInterfaceLocalImpl::AddTask

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 48 · prototype

```
int32 NSwarm::FSwarmInterfaceLocalImpl::AddTask(const FTaskSpecification & Specification)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108138)

<a id="sym-1108091"></a>

## NSwarm::FSwarmInterfaceLocalImpl::EndJobSpecification

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 49 · prototype

```
int32 NSwarm::FSwarmInterfaceLocalImpl::EndJobSpecification(void)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108139)

<a id="sym-1108092"></a>

## NSwarm::FSwarmInterfaceLocalImpl::CloseJob

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 50 · prototype

```
int32 NSwarm::FSwarmInterfaceLocalImpl::CloseJob(void)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108140)

<a id="sym-1108093"></a>

## NSwarm::FSwarmInterfaceLocalImpl::Log

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 51 · prototype

```
int32 NSwarm::FSwarmInterfaceLocalImpl::Log(TVerbosityLevel Verbosity,TLogColour TextColour,const TCHAR * Message)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108142)

<a id="sym-1108094"></a>

## NSwarm::FSwarmInterfaceLocalImpl::SetJobGuid

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 52 · prototype

```
void NSwarm::FSwarmInterfaceLocalImpl::SetJobGuid(const FGuid & JobGuid)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108143)

<a id="sym-1108095"></a>

## NSwarm::FSwarmInterfaceLocalImpl::IsJobProcessRunning

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 53 · prototype

```
bool NSwarm::FSwarmInterfaceLocalImpl::IsJobProcessRunning(int32 * OutStatus)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108141)

<a id="sym-1108096"></a>

## NSwarm::FSwarmInterfaceLocalImpl::PrepareJobFiles

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 57 · prototype

```
int32 NSwarm::FSwarmInterfaceLocalImpl::PrepareJobFiles()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108144)

<a id="sym-1108097"></a>

## NSwarm::FSwarmInterfaceLocalImpl::CopyJobFile

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 58 · prototype

```
bool NSwarm::FSwarmInterfaceLocalImpl::CopyJobFile(const TCHAR * FilePath)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108145)

<a id="sym-1108098"></a>

## NSwarm::FSwarmInterfaceLocalImpl::PrepareTasksList

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 59 · prototype

```
void NSwarm::FSwarmInterfaceLocalImpl::PrepareTasksList()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108146)

<a id="sym-1108099"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandlePingMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 62 · prototype

```
void NSwarm::FSwarmInterfaceLocalImpl::HandlePingMessage(const FSwarmPingMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108119)

<a id="sym-1108100"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandlePongMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 63 · prototype

```
void NSwarm::FSwarmInterfaceLocalImpl::HandlePongMessage(const FSwarmPongMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108120)

<a id="sym-1108101"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandleInfoMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 64 · prototype

```
void NSwarm::FSwarmInterfaceLocalImpl::HandleInfoMessage(const FSwarmInfoMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108121)

<a id="sym-1108102"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandleAlertMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 65 · prototype

```
void NSwarm::FSwarmInterfaceLocalImpl::HandleAlertMessage(const FSwarmAlertMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108122)

<a id="sym-1108103"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandleTimingMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 66 · prototype

```
void NSwarm::FSwarmInterfaceLocalImpl::HandleTimingMessage(const FSwarmTimingMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108123)

<a id="sym-1108104"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandleTaskRequestReleaseMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 67 · prototype

```
void NSwarm::FSwarmInterfaceLocalImpl::HandleTaskRequestReleaseMessage(const FSwarmTaskRequestReleaseMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108124)

<a id="sym-1108105"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandleTaskRequestReservationMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 68 · prototype

```
void NSwarm::FSwarmInterfaceLocalImpl::HandleTaskRequestReservationMessage(const FSwarmTaskRequestReservationMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108125)

<a id="sym-1108106"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandleTaskRequestSpecificationMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 69 · prototype

```
void NSwarm::FSwarmInterfaceLocalImpl::HandleTaskRequestSpecificationMessage(const FSwarmTaskRequestSpecificationMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108126)

<a id="sym-1108107"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandleJobStateMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 70 · prototype

```
void NSwarm::FSwarmInterfaceLocalImpl::HandleJobStateMessage(const FSwarmJobStateMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108127)

<a id="sym-1108108"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandleTaskStateMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 71 · prototype

```
void NSwarm::FSwarmInterfaceLocalImpl::HandleTaskStateMessage(const FSwarmTaskStateMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108128)

<a id="sym-1108109"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandleQuitMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 72 · prototype

```
void NSwarm::FSwarmInterfaceLocalImpl::HandleQuitMessage(const FSwarmQuitMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108129)

<a id="sym-1108110"></a>

## NSwarm::FSwarmInterfaceLocalImpl::MessageSendReliable

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 90 · function

```
void NSwarm::FSwarmInterfaceLocalImpl::MessageSendReliable(MessageType * Message,const FMessageAddress & RecipientAddr)
```

AST · строки 90–94

```
92 Вызывает MessageEndpoint->Send(Message, MessageType::StaticStruct(), EMessageFlags::Reliable, nullptr, TArrayBuilder<FMessageAddress>().Add(RecipientAddr), FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-1108111"></a>

## NSwarm::FSwarmInterface::Initialize

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 104 · function

```
bool NSwarm::FSwarmInterface::Initialize(const TCHAR * SwarmInterfacePath)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_LOCAL_SWARM_INTERFACE
```

AST · строки 104–114

```
106 Если ( GInstance == NULL )
108   Записывает в GInstance значение new FSwarmInterfaceLocalImpl()
111 Вызывает FIPv4Endpoint::Initialize()
113 Возвращает true
```

<a id="sym-1108112"></a>

## NSwarm::FSwarmInterface::Get

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 116 · function

```
FSwarmInterface & NSwarm::FSwarmInterface::Get(void)
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_LOCAL_SWARM_INTERFACE
```

Границы Ctags · строки 116–119

```
118 Возвращает ( *GInstance )
```

<a id="sym-1108113"></a>

## NSwarm::FSwarmInterfaceLocalImpl::FSwarmInterfaceLocalImpl

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 122 · function

```
NSwarm::FSwarmInterfaceLocalImpl::FSwarmInterfaceLocalImpl(void)
```

AST · строки 122–131

```
123 Инициализирует — : CallbackFunc( NULL ) , CallbackData( NULL ) #if USE_LOCAL_SWARM_INTERFACE , bIsConnected( false ) , bIsEditor( false ) , LightmassProcHandle()
130 Пустое тело функции.
```

<a id="sym-1108114"></a>

## NSwarm::FSwarmInterfaceLocalImpl::~FSwarmInterfaceLocalImpl

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 133 · function

```
NSwarm::FSwarmInterfaceLocalImpl::~FSwarmInterfaceLocalImpl(void)
```

AST · строки 133–135

```
134 Пустое тело функции.
```

<a id="sym-1108115"></a>

## NSwarm::SwarmInterfaceLocalImpl::CanUseUMB

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 140 · function

```
bool NSwarm::SwarmInterfaceLocalImpl::CanUseUMB()
```

AST · строки 140–169

```
142 Объявляет — bool bCanUse = false;
144 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
145 Если (SocketSubsystem)
148   Объявляет — TSharedRef<FInternetAddr> BindAddr = FIPv4Endpoint::Any.ToInternetAddr();
149   Объявляет — FSocket* Socket = SocketSubsystem->CreateSocket(NAME_DGram, TEXT("TestSocket"), BindAddr->GetProtocolType());
150   Если (Socket)
152     Если (Socket->Bind(*BindAddr))
154       Если (Socket->SetBroadcast(true) && Socket->SetMulticastLoopback(true))
157         Если (Socket->JoinMulticastGroup(*FIPv4Endpoint(FIPv4Address(230, 0, 0, 1), 6666).ToInternetAddr()))
159           Записывает в bCanUse значение true
164     Вызывает SocketSubsystem->DestroySocket(Socket)
168 Возвращает bCanUse
```

<a id="sym-1108116"></a>

## NSwarm::FSwarmInterfaceLocalImpl::OpenConnection

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 173 · function

```
int32 NSwarm::FSwarmInterfaceLocalImpl::OpenConnection(FConnectionCallback InCallbackFunc,void * InCallbackData,TLogFlags LoggingFlags,const TCHAR * OptionsFolder)
```

AST · строки 173–217

```
177 Записывает в CallbackFunc значение InCallbackFunc
178 Записывает в CallbackData значение InCallbackData
180 Ветка препроцессора — #if USE_LOCAL_SWARM_INTERFACE
181   Записывает в bIsEditor значение !FString(FPlatformProcess::ExecutableName()).StartsWith(TEXT("UnrealLightmass"))
183   Если (!MessageEndpoint.IsValid())
185     Записывает в MessageEndpoint значение FMessageEndpoint::Builder("FSwarmInterfaceLocal") .Handling<FSwarmPingMessage>(this, &FSwarmInterfaceLocalImpl::HandlePingMessage) .Handling<FSwarmPongMessage>(this, &FSwarmInterfaceLocalImpl::HandlePongMessage) .Handling<FSwarmInfoMessage>(this, &FSwarmInterfaceLocalImpl::HandleInfoMessage) .Handling<FSwarmAlertMessage>(this, &FSwarmInterfaceLocalImpl::HandleAlertMessage) .Handling<FSwarmTimingMessage>(this, &FSwarmInterfaceLocalImpl::HandleTimingMessage) .Handling<FSwarmTaskRequestReleaseMessage>(this, &FSwarmInterfaceLocalImpl::HandleTaskRequestReleaseMessage) .Handling<FSwarmTaskRequestReservationMessage>(this, &FSwarmInterfaceLocalImpl::HandleTaskRequestReservationMessage) .Handling<FSwarmTaskRequestSpecificationMessage>(this, &FSwarmInterfaceLocalImpl::HandleTaskRequestSpecificationMessage) .Handling<FSwarmJobStateMessage>(this, &FSwarmInterfaceLocalImpl::HandleJobStateMessage) .Handling<FSwarmTaskStateMessage>(this, &FSwarmInterfaceLocalImpl::HandleTaskStateMessage) .Handling<FSwarmQuitMessage>(this, &FSwarmInterfaceLocalImpl::HandleQuitMessage)
197     Если (MessageEndpoint.IsValid())
199       Вызывает MessageEndpoint->Subscribe<FSwarmPingMessage>()
200       Вызывает MessageEndpoint->Publish(FMessageEndpoint::MakeMessage<FSwarmPingMessage>(), EMessageScope::Network)
203       Записывает в bIsConnected значение SwarmInterfaceLocalImpl::CanUseUMB()
205     Иначе
207       Вызывает UE_LOGF(LogInit, Error, "Could not open local SwarmInterface connection")
211   Вызывает PrepareTasksList()
213   Возвращает bIsConnected ? 1 : -1
214   Ветка препроцессора — #else
215     Возвращает 1
```

<a id="sym-1108117"></a>

## NSwarm::FSwarmInterfaceLocalImpl::CloseConnection

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 219 · function

```
int32 NSwarm::FSwarmInterfaceLocalImpl::CloseConnection(void)
```

AST · строки 219–234

```
221 Ветка препроцессора — #if USE_LOCAL_SWARM_INTERFACE
222   Если ( LightmassProcHandle.IsValid() )
224     Вызывает FPlatformProcess::TerminateProc(LightmassProcHandle, true)
225     Вызывает FPlatformProcess::CloseProc(LightmassProcHandle)
227   Записывает в Recipient значение FMessageAddress()
228   Вызывает MessageEndpoint.Reset()
229   Записывает в bIsConnected значение false
230   Записывает в CallbackFunc значение NULL
231   Записывает в CallbackData значение NULL
233 Возвращает 0
```

<a id="sym-1108118"></a>

## NSwarm::FSwarmInterfaceLocalImpl::SendMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 236 · function

```
int32 NSwarm::FSwarmInterfaceLocalImpl::SendMessage(const FMessage & Message)
```

AST · строки 236–325

```
238 Ветка препроцессора — #if USE_LOCAL_SWARM_INTERFACE
239   Объявляет — const double kMaxTimeToWaitSec = 60;
240   Объявляет — double TimeStartedWaiting = FPlatformTime::Seconds();
242   Цикл с условием — while (bIsConnected && !Recipient.IsValid())
244     Вызывает MessageEndpoint->Publish(FMessageEndpoint::MakeMessage<FSwarmPingMessage>(), EMessageScope::Network)
246     Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
247     Вызывает FPlatformProcess::Sleep(0.5f)
249     Объявляет — double TimeWaitingSec = FPlatformTime::Seconds() - TimeStartedWaiting;
250     Если (TimeWaitingSec >= kMaxTimeToWaitSec)
252       Вызывает UE_LOGF(LogInit, Error, "Timed out waiting for the recipient (TimeWaitingSec = %f)", TimeWaitingSec)
253       Возвращает -1
257   Если (Message.Type == MESSAGE_INFO)
259     Объявляет — FInfoMessage* InfoMessage = (FInfoMessage*)&Message;
260     Вызывает MessageSendReliable(FMessageEndpoint::MakeMessage<FSwarmInfoMessage>(InfoMessage->TextMessage), Recipient)
262   Иначе
262     Если (Message.Type == MESSAGE_ALERT)
264       Объявляет — FAlertMessage* AlertMessage = (FAlertMessage*)&Message;
265       Вызывает MessageSendReliable(FMessageEndpoint::MakeMessage<FSwarmAlertMessage>(AlertMessage->JobGuid, AlertMessage->AlertLevel, AlertMessage->ObjectGuid, AlertMessage->TypeId, AlertMessage->TextMessage), Recipient)
267     Иначе
267       Если (Message.Type == MESSAGE_TIMING)
269         Объявляет — FTimingMessage* TimingMessage = (FTimingMessage*)&Message;
270         Вызывает MessageSendReliable(FMessageEndpoint::MakeMessage<FSwarmTimingMessage>(TimingMessage->State, TimingMessage->ThreadNum), Recipient)
272       Иначе
272         Если (Message.Type == MESSAGE_TASK_REQUEST)
274           Объявляет — FScopeLock ScopedLock(&TasksCriticalSection);
275           Если (Tasks.Num() == 0)
277             Объявляет — FTaskRequestResponse Response(RESPONSE_TYPE_RELEASE);
278             Вызывает CallbackFunc( (FMessage*)&Response, CallbackData )
280           Иначе
282             Объявляет — FTaskSpecification TaskSpec = Tasks.Pop();
283             Вызывает CallbackFunc( (FMessage*)&TaskSpec, CallbackData )
285           Вызывает MessageSendReliable(FMessageEndpoint::MakeMessage<FSwarmTaskRequestMessage>(), Recipient)
287         Иначе
287           Если (Message.Type == MESSAGE_TASK_REQUEST_RESPONSE)
289             Объявляет — FTaskRequestResponse* ResponseMessage = (FTaskRequestResponse*)&Message;
290             Если (ResponseMessage->ResponseType == RESPONSE_TYPE_RELEASE)
292               Вызывает MessageSendReliable(FMessageEndpoint::MakeMessage<FSwarmTaskRequestReleaseMessage>(), Recipient)
294             Иначе
294               Если (ResponseMessage->ResponseType == RESPONSE_TYPE_RESERVATION)
296                 Вызывает MessageSendReliable(FMessageEndpoint::MakeMessage<FSwarmTaskRequestReservationMessage>(), Recipient)
298               Иначе
298                 Если (ResponseMessage->ResponseType == RESPONSE_TYPE_SPECIFICATION)
300                   Объявляет — FTaskSpecification* SpecificationMessage = (FTaskSpecification*)ResponseMessage;
301                   Объявляет — TArray<FString> Dependencies;
302                   Цикл — for (uint32 Index = 0; Index < SpecificationMessage->DependencyCount; Index++)
304                     Вызывает Dependencies.Add(SpecificationMessage->Dependencies[Index])
306                   Вызывает MessageSendReliable(FMessageEndpoint::MakeMessage<FSwarmTaskRequestSpecificationMessage>(SpecificationMessage->TaskGuid, SpecificationMessage->Parameters, SpecificationMessage->Flags, Dependencies), Recipient)
309           Иначе
309             Если (Message.Type == MESSAGE_JOB_STATE)
311               Объявляет — FJobState* StateMessage = (FJobState*)&Message;
312               Вызывает MessageSendReliable(FMessageEndpoint::MakeMessage<FSwarmJobStateMessage>(StateMessage->JobGuid, StateMessage->JobState, StateMessage->JobMessage, StateMessage->JobExitCode, StateMessage->JobRunningTime), Recipient)
314             Иначе
314               Если (Message.Type == MESSAGE_TASK_STATE)
316                 Объявляет — FTaskState* StateMessage = (FTaskState*)&Message;
317                 Вызывает MessageSendReliable(FMessageEndpoint::MakeMessage<FSwarmTaskStateMessage>(StateMessage->TaskGuid, StateMessage->TaskState, StateMessage->TaskMessage, StateMessage->TaskExitCode, StateMessage->TaskRunningTime), Recipient)
319               Иначе
319                 Если (Message.Type == MESSAGE_QUIT)
321                   Вызывает MessageSendReliable(FMessageEndpoint::MakeMessage<FSwarmQuitMessage>(), Recipient)
324 Возвращает 0
```

<a id="sym-1108119"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandlePingMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 328 · function

```
void NSwarm::FSwarmInterfaceLocalImpl::HandlePingMessage(const FSwarmPingMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 328–331

```
330 Вызывает MessageSendReliable(FMessageEndpoint::MakeMessage<FSwarmPongMessage>(bIsEditor, FPlatformProcess::ComputerName()), Context->GetSender())
```

<a id="sym-1108120"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandlePongMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 333 · function

```
void NSwarm::FSwarmInterfaceLocalImpl::HandlePongMessage(const FSwarmPongMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 333–339

```
335 Если (!Recipient.IsValid() && Message.bIsEditor != bIsEditor && Message.ComputerName == FPlatformProcess::ComputerName())
337   Записывает в Recipient значение Context->GetSender()
```

<a id="sym-1108121"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandleInfoMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 341 · function

```
void NSwarm::FSwarmInterfaceLocalImpl::HandleInfoMessage(const FSwarmInfoMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 341–348

```
343 Если ( CallbackFunc )
345   Объявляет — FInfoMessage InfoMessage(*Message.TextMessage);
346   Вызывает CallbackFunc((FMessage*)&InfoMessage, CallbackData)
```

<a id="sym-1108122"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandleAlertMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 350 · function

```
void NSwarm::FSwarmInterfaceLocalImpl::HandleAlertMessage(const FSwarmAlertMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 350–357

```
352 Если ( CallbackFunc )
354   Объявляет — FAlertMessage AlertMessage(Message.JobGuid, (TAlertLevel)Message.AlertLevel, Message.ObjectGuid, Message.TypeId, *Message.TextMessage);
355   Вызывает CallbackFunc((FMessage*)&AlertMessage, CallbackData)
```

<a id="sym-1108123"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandleTimingMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 359 · function

```
void NSwarm::FSwarmInterfaceLocalImpl::HandleTimingMessage(const FSwarmTimingMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 359–366

```
361 Если ( CallbackFunc )
363   Объявляет — FTimingMessage TimingMessage((TProgressionState)Message.State, Message.ThreadNum);
364   Вызывает CallbackFunc((FMessage*)&TimingMessage, CallbackData)
```

<a id="sym-1108124"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandleTaskRequestReleaseMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 368 · function

```
void NSwarm::FSwarmInterfaceLocalImpl::HandleTaskRequestReleaseMessage(const FSwarmTaskRequestReleaseMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 368–375

```
370 Если ( CallbackFunc )
372   Объявляет — FTaskRequestResponse TaskRequestReleaseMessage(RESPONSE_TYPE_RELEASE);
373   Вызывает CallbackFunc((FMessage*)&TaskRequestReleaseMessage, CallbackData)
```

<a id="sym-1108125"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandleTaskRequestReservationMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 377 · function

```
void NSwarm::FSwarmInterfaceLocalImpl::HandleTaskRequestReservationMessage(const FSwarmTaskRequestReservationMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 377–384

```
379 Если ( CallbackFunc )
381   Объявляет — FTaskRequestResponse TaskRequestReservationMessage(RESPONSE_TYPE_RESERVATION);
382   Вызывает CallbackFunc((FMessage*)&TaskRequestReservationMessage, CallbackData)
```

<a id="sym-1108126"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandleTaskRequestSpecificationMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 386 · function

```
void NSwarm::FSwarmInterfaceLocalImpl::HandleTaskRequestSpecificationMessage(const FSwarmTaskRequestSpecificationMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 386–407

```
388 Если ( CallbackFunc )
390   Объявляет — FTaskSpecification TaskRequestSpecificationMessage(Message.TaskGuid, *Message.Parameters, (TJobTaskFlags)Message.Flags);
391   Объявляет — TCHAR** Dependencies = (TCHAR**)FMemory::Malloc(Message.Dependencies.Num() * sizeof(TCHAR*));
392   Цикл — for (int32 Index = 0; Index < Message.Dependencies.Num(); Index++)
394     Записывает в Dependencies[Index] значение (TCHAR*)FMemory::Malloc(Message.Dependencies[Index].Len() + 1)
395     Вызывает FMemory::Memcpy(Dependencies[Index], *Message.Dependencies[Index], Message.Dependencies[Index].Len() + 1)
398   Вызывает TaskRequestSpecificationMessage.AddDependencies((const TCHAR**)Dependencies, Message.Dependencies.Num())
399   Вызывает CallbackFunc((FMessage*)&TaskRequestSpecificationMessage, CallbackData)
401   Цикл — for (int32 Index = 0; Index < Message.Dependencies.Num(); Index++)
403     Вызывает FMemory::Free(Dependencies[Index])
405   Вызывает FMemory::Free(Dependencies)
```

<a id="sym-1108127"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandleJobStateMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 409 · function

```
void NSwarm::FSwarmInterfaceLocalImpl::HandleJobStateMessage(const FSwarmJobStateMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 409–416

```
411 Если ( CallbackFunc )
413   Объявляет — FJobState JobStateMessage(Message.Guid, (TJobTaskState)Message.State);
414   Вызывает CallbackFunc((FMessage*)&JobStateMessage, CallbackData)
```

<a id="sym-1108128"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandleTaskStateMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 418 · function

```
void NSwarm::FSwarmInterfaceLocalImpl::HandleTaskStateMessage(const FSwarmTaskStateMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 418–425

```
420 Если ( CallbackFunc )
422   Объявляет — FTaskState TaskStateMessage(Message.Guid, (TJobTaskState)Message.State);
423   Вызывает CallbackFunc((FMessage*)&TaskStateMessage, CallbackData)
```

<a id="sym-1108129"></a>

## NSwarm::FSwarmInterfaceLocalImpl::HandleQuitMessage

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 427 · function

```
void NSwarm::FSwarmInterfaceLocalImpl::HandleQuitMessage(const FSwarmQuitMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 427–434

```
429 Если ( CallbackFunc )
431   Объявляет — FMessage QuitMessage(MESSAGE_QUIT);
432   Вызывает CallbackFunc(&QuitMessage, CallbackData)
```

<a id="sym-1108130"></a>

## NSwarm::FSwarmInterfaceLocalImpl::AddChannel

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 437 · function

```
int32 NSwarm::FSwarmInterfaceLocalImpl::AddChannel(const TCHAR * FullPath,const TCHAR * ChannelName)
```

AST · строки 437–452

```
439 Если (FullPath == NULL)
441   Возвращает SWARM_ERROR_INVALID_ARG1
444 Если (ChannelName == NULL)
446   Возвращает SWARM_ERROR_INVALID_ARG2
450 Вызывает check(0)
451 Возвращает 0
```

<a id="sym-1108131"></a>

## NSwarm::FSwarmInterfaceLocalImpl::TestChannel

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 454 · function

```
int32 NSwarm::FSwarmInterfaceLocalImpl::TestChannel(const TCHAR * ChannelName)
```

AST · строки 454–463

```
456 Если ( ChannelName == NULL )
458   Возвращает SWARM_ERROR_INVALID_ARG1
461 Объявляет — FString FullPath = JobFolder / ChannelName;
462 Возвращает FPaths::FileExists(FullPath) ? SWARM_SUCCESS : SWARM_ERROR_FILE_FOUND_NOT
```

<a id="sym-1108132"></a>

## NSwarm::FSwarmInterfaceLocalImpl::OpenChannel

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 465 · function

```
int32 NSwarm::FSwarmInterfaceLocalImpl::OpenChannel(const TCHAR * ChannelName,TChannelFlags ChannelFlags)
```

AST · строки 465–479

```
467 Если ( ChannelName == NULL )
469   Возвращает SWARM_ERROR_INVALID_ARG1
472 Объявляет — FString FullPath = JobFolder / ChannelName;
473 Объявляет — FArchive* ChannelFile = (ChannelFlags & SWARM_CHANNEL_ACCESS_WRITE) ? IFileManager::Get().CreateFileWriter(*FullPath, FILEWRITE_AllowRead) : IFileManager::Get().CreateFileReader(*FullPath);
474 Если (ChannelFile)
476   Возвращает Channels.Add(ChannelFile)
478 Возвращает SWARM_ERROR_CHANNEL_IO_FAILED
```

<a id="sym-1108133"></a>

## NSwarm::FSwarmInterfaceLocalImpl::CloseChannel

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 481 · function

```
int32 NSwarm::FSwarmInterfaceLocalImpl::CloseChannel(int32 Channel)
```

AST · строки 481–494

```
483 Если ( Channel < 0 )
485   Возвращает SWARM_ERROR_INVALID_ARG1
488 Объявляет — FArchive* ChannelFile = Channels[Channel];
489 Вызывает ChannelFile->Close()
490 Операция — delete ChannelFile
491 Записывает в Channels[Channel] значение NULL
493 Возвращает SWARM_SUCCESS
```

<a id="sym-1108134"></a>

## NSwarm::FSwarmInterfaceLocalImpl::WriteChannel

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 496 · function

```
int32 NSwarm::FSwarmInterfaceLocalImpl::WriteChannel(int32 Channel,const void * Data,int32 DataSize)
```

AST · строки 496–521

```
498 Если ( Channel < 0 )
500   Возвращает SWARM_ERROR_INVALID_ARG1
503 Если ( Data == NULL )
505   Возвращает SWARM_ERROR_INVALID_ARG2
508 Если ( DataSize < 0 )
510   Возвращает SWARM_ERROR_INVALID_ARG3
513 Если ( Channels[Channel] == NULL)
515   Возвращает SWARM_ERROR_CHANNEL_NOT_FOUND
518 Вызывает Channels[Channel]->Serialize((void*)Data, DataSize)
520 Возвращает DataSize
```

<a id="sym-1108135"></a>

## NSwarm::FSwarmInterfaceLocalImpl::ReadChannel

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 523 · function

```
int32 NSwarm::FSwarmInterfaceLocalImpl::ReadChannel(int32 Channel,void * Data,int32 DataSize)
```

AST · строки 523–548

```
525 Если ( Channel < 0 )
527   Возвращает SWARM_ERROR_INVALID_ARG1
530 Если ( Data == NULL )
532   Возвращает SWARM_ERROR_INVALID_ARG2
535 Если ( DataSize < 0 )
537   Возвращает SWARM_ERROR_INVALID_ARG3
540 Если ( Channels[Channel] == NULL)
542   Возвращает SWARM_ERROR_CHANNEL_NOT_FOUND
545 Вызывает Channels[Channel]->Serialize((void*)Data, DataSize)
547 Возвращает DataSize
```

<a id="sym-1108136"></a>

## NSwarm::FSwarmInterfaceLocalImpl::OpenJob

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 550 · function

```
int32 NSwarm::FSwarmInterfaceLocalImpl::OpenJob(const FGuid & JobGuid)
```

AST · строки 550–561

```
552 Объявляет — int32 ErrorCode = SWARM_INVALID;
554 Записывает в JobFolder значение FPaths::GameAgnosticSavedDir() / TEXT("Swarm") / TEXT("SwarmCache") / TEXT("Jobs") / FString::Printf(TEXT("Job-%08X-%08X-%08X-%08X"), JobGuid.A, JobGuid.B, JobGuid.C, JobGuid.D)
555 Если (IFileManager::Get().MakeDirectory(*JobFolder, true))
557   Записывает в ErrorCode значение SWARM_SUCCESS
560 Возвращает ErrorCode
```

<a id="sym-1108137"></a>

## NSwarm::FSwarmInterfaceLocalImpl::BeginJobSpecification

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 563 · function

```
int32 NSwarm::FSwarmInterfaceLocalImpl::BeginJobSpecification(const FJobSpecification & Specification32,const FJobSpecification & Specification64)
```

AST · строки 563–585

```
565 Если ( Specification32.ExecutableName == NULL && Specification64.ExecutableName == NULL )
567   Возвращает SWARM_ERROR_INVALID_ARG
570 Если ( Specification32.Parameters == NULL && Specification64.Parameters == NULL )
572   Возвращает SWARM_ERROR_INVALID_ARG
575 Если ( (Specification32.RequiredDependencyCount > 0 && Specification32.RequiredDependencies == NULL) || (Specification32.OptionalDependencyCount > 0 && Specification32.OptionalDependencies == NULL) || (Specification64.RequiredDependencyCount > 0 && Specification64.RequiredDependencies == NULL) || (Specification64.OptionalDependencyCount > 0 && Specification64.OptionalDependencies == NULL) )
580   Возвращает SWARM_ERROR_INVALID_ARG
583 Записывает в JobSpecification значение Specification32.ExecutableName ? Specification32 : Specification64
584 Возвращает PrepareJobFiles()
```

<a id="sym-1108138"></a>

## NSwarm::FSwarmInterfaceLocalImpl::AddTask

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 587 · function

```
int32 NSwarm::FSwarmInterfaceLocalImpl::AddTask(const FTaskSpecification & Specification)
```

AST · строки 587–610

```
589 Если ( Specification.Parameters == NULL )
591   Возвращает SWARM_ERROR_INVALID_ARG
594 Если ( ( Specification.DependencyCount > 0 ) && ( Specification.Dependencies == NULL ) )
597   Возвращает SWARM_ERROR_INVALID_ARG
600 Объявляет — FString TasksFolder = JobFolder / TEXT("Tasks");
601 Вызывает IFileManager::Get().MakeDirectory( *TasksFolder, true )
603 Объявляет — FString TaskFileName = FString::Printf(TEXT("%08X-%08X-%08X-%08X"), Specification.TaskGuid.A, Specification.TaskGuid.B, Specification.TaskGuid.C, Specification.TaskGuid.D);
604 Объявляет — FArchive* TaskFile = IFileManager::Get().CreateFileWriter( *( TasksFolder / TaskFileName ) );
605 Вызывает TaskFile->Serialize((void*)Specification.Parameters, FCString::Strlen(Specification.Parameters) * sizeof(TCHAR))
606 Вызывает TaskFile->Close()
607 Операция — delete TaskFile
609 Возвращает 0
```

<a id="sym-1108139"></a>

## NSwarm::FSwarmInterfaceLocalImpl::EndJobSpecification

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 612 · function

```
int32 NSwarm::FSwarmInterfaceLocalImpl::EndJobSpecification(void)
```

AST · строки 612–627

```
614 Ветка препроцессора — #if USE_LOCAL_SWARM_INTERFACE
615   Если (!(JobSpecification.Flags & JOB_FLAG_MANUAL_START))
617     Объявляет — FString Parameters = FString(JobSpecification.Parameters) + (FApp::IsEngineInstalled() ? TEXT(" -installed") : TEXT(""));
618     Записывает в LightmassProcHandle значение FPlatformProcess::CreateProc( JobSpecification.ExecutableName, *Parameters, true, false, false, NULL, 0, NULL, NULL)
619     Если (LightmassProcHandle.IsValid())
621       Возвращает 0
623     Возвращает SWARM_ERROR_CONNECTION_DISCONNECTED
626 Возвращает 0
```

<a id="sym-1108140"></a>

## NSwarm::FSwarmInterfaceLocalImpl::CloseJob

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 629 · function

```
int32 NSwarm::FSwarmInterfaceLocalImpl::CloseJob(void)
```

AST · строки 629–635

```
631 Объявляет — FScopeLock ScopedLock(&TasksCriticalSection);
632 Вызывает Channels.Empty()
633 Вызывает Tasks.Empty()
634 Возвращает SWARM_SUCCESS
```

<a id="sym-1108141"></a>

## NSwarm::FSwarmInterfaceLocalImpl::IsJobProcessRunning

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 637 · function

```
bool NSwarm::FSwarmInterfaceLocalImpl::IsJobProcessRunning(int32 * OutStatus)
```

AST · строки 637–649

```
639 Ветка препроцессора — #if USE_LOCAL_SWARM_INTERFACE
640   Объявляет — const bool bIsRunning = FPlatformProcess::IsProcRunning(LightmassProcHandle);
641   Если (!bIsRunning && OutStatus)
643     Вызывает FPlatformProcess::GetProcReturnCode(LightmassProcHandle, OutStatus)
645   Возвращает bIsRunning
646   Ветка препроцессора — #else
647     Возвращает false
```

<a id="sym-1108142"></a>

## NSwarm::FSwarmInterfaceLocalImpl::Log

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 651 · function

```
int32 NSwarm::FSwarmInterfaceLocalImpl::Log(TVerbosityLevel Verbosity,TLogColour TextColour,const TCHAR * Message)
```

AST · строки 651–661

```
653 Если ( Message == NULL )
655   Возвращает SWARM_ERROR_NULL_POINTER
660 Возвращает 0
```

<a id="sym-1108143"></a>

## NSwarm::FSwarmInterfaceLocalImpl::SetJobGuid

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 663 · function

```
void NSwarm::FSwarmInterfaceLocalImpl::SetJobGuid(const FGuid & JobGuid)
```

AST · строки 663–666

```
665 Записывает в JobFolder значение FPaths::GameAgnosticSavedDir() / TEXT("Swarm") / TEXT("SwarmCache") / TEXT("Jobs") / FString::Printf(TEXT("Job-%08X-%08X-%08X-%08X"), JobGuid.A, JobGuid.B, JobGuid.C, JobGuid.D)
```

<a id="sym-1108144"></a>

## NSwarm::FSwarmInterfaceLocalImpl::PrepareJobFiles

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 668 · function

```
int32 NSwarm::FSwarmInterfaceLocalImpl::PrepareJobFiles()
```

AST · строки 668–694

```
671 Ветка препроцессора — #if 0
672   Если ( !CopyJobFile(JobSpecification.ExecutableName) )
674     Возвращает SWARM_ERROR_FILE_FOUND_NOT
677   Цикл — for( uint32 Index = 0; Index < JobSpecification.RequiredDependencyCount; Index++ )
679     Если ( !CopyJobFile(JobSpecification.RequiredDependencies[Index]) )
681       Возвращает SWARM_ERROR_FILE_FOUND_NOT
685   Цикл — for( uint32 Index = 0; Index < JobSpecification.OptionalDependencyCount; Index++ )
687     Если ( !CopyJobFile(JobSpecification.OptionalDependencies[Index]) )
689       Возвращает SWARM_ERROR_FILE_FOUND_NOT
693 Возвращает SWARM_SUCCESS
```

<a id="sym-1108145"></a>

## NSwarm::FSwarmInterfaceLocalImpl::CopyJobFile

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 696 · function

```
bool NSwarm::FSwarmInterfaceLocalImpl::CopyJobFile(const TCHAR * FilePath)
```

AST · строки 696–700

```
698 Объявляет — FString FileName = FPaths::GetCleanFilename( FilePath );
699 Возвращает IFileManager::Get().Copy( *(JobFolder / FileName), FilePath ) == COPY_OK
```

<a id="sym-1108146"></a>

## NSwarm::FSwarmInterfaceLocalImpl::PrepareTasksList

Source/Editor/SwarmInterface/Private/SwarmInterfaceLocal.cpp, строка 702 · function

```
void NSwarm::FSwarmInterfaceLocalImpl::PrepareTasksList()
```

AST · строки 702–718

```
704 Объявляет — FString TasksFolder = JobFolder / TEXT("Tasks");
705 Объявляет — TArray<FString> TaskFiles;
706 Вызывает IFileManager::Get().FindFiles(TaskFiles, *(TasksFolder / TEXT("*")), true, false)
708 Объявляет — FScopeLock ScopedLock(&TasksCriticalSection);
710 Цикл — for (int32 FileIndex = 0; FileIndex < TaskFiles.Num(); FileIndex++)
712   Объявляет — FString& FileName = TaskFiles[FileIndex];
713   Объявляет — FGuid TaskGuid;
714   Вызывает FGuid::Parse(FileName, TaskGuid)
715   Объявляет — FTaskSpecification TaskSpec(TaskGuid, TEXT("TaskDesc"), JOB_FLAG_USE_DEFAULTS);
716   Вызывает Tasks.Push(TaskSpec)
```

<a id="sym-1108147"></a>

## FSwarmInterfaceModule::StartupModule

Source/Editor/SwarmInterface/Private/SwarmInterfaceModule.cpp, строка 14 · function

```
void FSwarmInterfaceModule::StartupModule()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1108148"></a>

## FSwarmInterfaceModule::ShutdownModule

Source/Editor/SwarmInterface/Private/SwarmInterfaceModule.cpp, строка 15 · function

```
void FSwarmInterfaceModule::ShutdownModule()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1108149"></a>

## IMPLEMENT_MODULE

Source/Editor/SwarmInterface/Private/SwarmInterfaceModule.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FSwarmInterfaceModule,SwarmInterface)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1108150"></a>

## FSwarmPongMessage::GENERATED_USTRUCT_BODY

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 22 · prototype

```
FSwarmPongMessage::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1108151"></a>

## FSwarmPongMessage::FSwarmPongMessage

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 30 · function

```
FSwarmPongMessage::FSwarmPongMessage()
```

AST · строки 30–32

```
31 Инициализирует — : bIsEditor(false)
32 Пустое тело функции.
```

<a id="sym-1108152"></a>

## FSwarmPongMessage::FSwarmPongMessage

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 34 · function

```
FSwarmPongMessage::FSwarmPongMessage(bool bInIsEditor,const TCHAR * InComputerName)
```

AST · строки 34–37

```
35 Инициализирует — : bIsEditor(bInIsEditor) , ComputerName(InComputerName)
37 Пустое тело функции.
```

<a id="sym-1108153"></a>

## FSwarmInfoMessage::GENERATED_USTRUCT_BODY

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 44 · prototype

```
FSwarmInfoMessage::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1108154"></a>

## FSwarmInfoMessage::FSwarmInfoMessage

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 49 · function

```
FSwarmInfoMessage::FSwarmInfoMessage()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1108155"></a>

## FSwarmInfoMessage::FSwarmInfoMessage

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 51 · function

```
FSwarmInfoMessage::FSwarmInfoMessage(const FString & InTextMessage)
```

AST · строки 51–53

```
52 Инициализирует — : TextMessage(InTextMessage)
53 Пустое тело функции.
```

<a id="sym-1108156"></a>

## FSwarmAlertMessage::GENERATED_USTRUCT_BODY

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 60 · prototype

```
FSwarmAlertMessage::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1108157"></a>

## FSwarmAlertMessage::FSwarmAlertMessage

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 82 · function

```
FSwarmAlertMessage::FSwarmAlertMessage()
```

AST · строки 82–85

```
83 Инициализирует — : AlertLevel(0) , TypeId(0)
85 Пустое тело функции.
```

<a id="sym-1108158"></a>

## FSwarmAlertMessage::FSwarmAlertMessage

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 87 · function

```
FSwarmAlertMessage::FSwarmAlertMessage(const FGuid & InJobGuid,NSwarm::TAlertLevel InAlertLevel,const FGuid & InObjectGuid,int32 InTypeId,const FString & InTextMessage)
```

AST · строки 87–93

```
88 Инициализирует — : JobGuid(InJobGuid) , AlertLevel(InAlertLevel) , ObjectGuid(InObjectGuid) , TypeId(InTypeId) , TextMessage(InTextMessage)
93 Пустое тело функции.
```

<a id="sym-1108159"></a>

## FSwarmTimingMessage::GENERATED_USTRUCT_BODY

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 100 · prototype

```
FSwarmTimingMessage::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1108160"></a>

## FSwarmTimingMessage::FSwarmTimingMessage

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 110 · function

```
FSwarmTimingMessage::FSwarmTimingMessage()
```

AST · строки 110–113

```
111 Инициализирует — : State(0) , ThreadNum(0)
113 Пустое тело функции.
```

<a id="sym-1108161"></a>

## FSwarmTimingMessage::FSwarmTimingMessage

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 115 · function

```
FSwarmTimingMessage::FSwarmTimingMessage(NSwarm::TProgressionState InState,int32 InThreadNum)
```

AST · строки 115–118

```
116 Инициализирует — : State(InState) , ThreadNum(InThreadNum)
118 Пустое тело функции.
```

<a id="sym-1108162"></a>

## FSwarmTaskRequestMessage::FSwarmTaskRequestMessage

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 127 · function

```
GENERATED_USTRUCT_BODY () FSwarmTaskRequestMessage::FSwarmTaskRequestMessage()
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1108163"></a>

## FSwarmTaskRequestReleaseMessage::FSwarmTaskRequestReleaseMessage

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 136 · function

```
GENERATED_USTRUCT_BODY () FSwarmTaskRequestReleaseMessage::FSwarmTaskRequestReleaseMessage()
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-1108164"></a>

## FSwarmTaskRequestReservationMessage::FSwarmTaskRequestReservationMessage

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 145 · function

```
GENERATED_USTRUCT_BODY () FSwarmTaskRequestReservationMessage::FSwarmTaskRequestReservationMessage()
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-1108165"></a>

## FSwarmTaskRequestSpecificationMessage::GENERATED_USTRUCT_BODY

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 152 · prototype

```
FSwarmTaskRequestSpecificationMessage::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1108166"></a>

## FSwarmTaskRequestSpecificationMessage::FSwarmTaskRequestSpecificationMessage

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 174 · function

```
FSwarmTaskRequestSpecificationMessage::FSwarmTaskRequestSpecificationMessage()
```

AST · строки 174–177

```
175 Инициализирует — : Flags(0) , Cost(0)
177 Пустое тело функции.
```

<a id="sym-1108167"></a>

## FSwarmTaskRequestSpecificationMessage::FSwarmTaskRequestSpecificationMessage

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 179 · function

```
FSwarmTaskRequestSpecificationMessage::FSwarmTaskRequestSpecificationMessage(FGuid InTaskGuid,const FString & InParameters,NSwarm::TJobTaskFlags InFlags,const TArray<FString> & InDependencies)
```

AST · строки 179–184

```
180 Инициализирует — : TaskGuid(InTaskGuid) , Parameters(InParameters) , Flags(InFlags) , Dependencies(InDependencies)
184 Пустое тело функции.
```

<a id="sym-1108168"></a>

## FSwarmJobStateMessage::GENERATED_USTRUCT_BODY

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 191 · prototype

```
FSwarmJobStateMessage::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1108169"></a>

## FSwarmJobStateMessage::FSwarmJobStateMessage

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 211 · function

```
FSwarmJobStateMessage::FSwarmJobStateMessage()
```

AST · строки 211–215

```
212 Инициализирует — : State(0) , ExitCode(0) , RunningTime(0.0)
215 Пустое тело функции.
```

<a id="sym-1108170"></a>

## FSwarmJobStateMessage::FSwarmJobStateMessage

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 217 · function

```
FSwarmJobStateMessage::FSwarmJobStateMessage(FGuid InGuid,NSwarm::TJobTaskState InState,const FString & InMessage,int32 InExitCode,double InRunningTime)
```

AST · строки 217–223

```
218 Инициализирует — : Guid(InGuid) , State(InState) , Message(InMessage) , ExitCode(InExitCode) , RunningTime(InRunningTime)
223 Пустое тело функции.
```

<a id="sym-1108171"></a>

## FSwarmTaskStateMessage::GENERATED_USTRUCT_BODY

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 230 · prototype

```
FSwarmTaskStateMessage::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1108172"></a>

## FSwarmTaskStateMessage::FSwarmTaskStateMessage

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 250 · function

```
FSwarmTaskStateMessage::FSwarmTaskStateMessage()
```

AST · строки 250–254

```
251 Инициализирует — : State(0) , ExitCode() , RunningTime(0.0)
254 Пустое тело функции.
```

<a id="sym-1108173"></a>

## FSwarmTaskStateMessage::FSwarmTaskStateMessage

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 256 · function

```
FSwarmTaskStateMessage::FSwarmTaskStateMessage(FGuid InGuid,NSwarm::TJobTaskState InState,const FString & InMessage,int32 InExitCode,double InRunningTime)
```

AST · строки 256–262

```
257 Инициализирует — : Guid(InGuid) , State(InState) , Message(InMessage) , ExitCode(InExitCode) , RunningTime(InRunningTime)
262 Пустое тело функции.
```

<a id="sym-1108174"></a>

## FSwarmQuitMessage::FSwarmQuitMessage

Source/Editor/SwarmInterface/Private/SwarmMessages.h, строка 271 · function

```
GENERATED_USTRUCT_BODY () FSwarmQuitMessage::FSwarmQuitMessage()
```

AST · строки 271–271

```
271 Пустое тело функции.
```

<a id="sym-1108175"></a>

## NSwarm::FMessage::FMessage

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 33 · function

```
NSwarm::FMessage::FMessage(void)
```

AST · строки 33–37

```
34 Инициализирует — : Version( VERSION_1_0 ) , Type( MESSAGE_NONE )
36 Пустое тело функции.
```

<a id="sym-1108176"></a>

## NSwarm::FMessage::FMessage

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 44 · function

```
NSwarm::FMessage::FMessage(TMessageType NewType)
```

AST · строки 44–48

```
45 Инициализирует — : Version( VERSION_1_0 ) , Type( NewType )
47 Пустое тело функции.
```

<a id="sym-1108177"></a>

## NSwarm::FMessage::FMessage

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 56 · function

```
NSwarm::FMessage::FMessage(TSwarmVersionValue NewVersion,TMessageType NewType)
```

AST · строки 56–60

```
57 Инициализирует — : Version( NewVersion ) , Type( NewType )
59 Пустое тело функции.
```

<a id="sym-1108178"></a>

## NSwarm::FInfoMessage::FInfoMessage

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 79 · function

```
NSwarm::FInfoMessage::FInfoMessage(const TCHAR * InTextMessage)
```

AST · строки 79–83

```
80 Инициализирует — : FMessage( VERSION_1_0, MESSAGE_INFO ) , TextMessage( InTextMessage )
82 Пустое тело функции.
```

<a id="sym-1108179"></a>

## NSwarm::FAlertMessage::FAlertMessage

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 109 · function

```
NSwarm::FAlertMessage::FAlertMessage(const FGuid & InJobGuid,TAlertLevel InAlertLevel,const FGuid & InObjectGuid,int InTypeId)
```

AST · строки 109–117

```
110 Инициализирует — : FMessage( VERSION_1_0, MESSAGE_ALERT ) , JobGuid(InJobGuid) , AlertLevel(InAlertLevel) , ObjectGuid(InObjectGuid) , TypeId(InTypeId) , TextMessage(NULL)
116 Пустое тело функции.
```

<a id="sym-1108180"></a>

## NSwarm::FAlertMessage::FAlertMessage

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 121 · function

```
NSwarm::FAlertMessage::FAlertMessage(const FGuid & InJobGuid,TAlertLevel InAlertLevel,const FGuid & InObjectGuid,int InTypeId,const TCHAR * InTextMessage)
```

AST · строки 121–129

```
122 Инициализирует — : FMessage( VERSION_1_0, MESSAGE_ALERT ) , JobGuid(InJobGuid) , AlertLevel(InAlertLevel) , ObjectGuid(InObjectGuid) , TypeId(InTypeId) , TextMessage( InTextMessage )
128 Пустое тело функции.
```

<a id="sym-1108181"></a>

## NSwarm::FTimingMessage::FTimingMessage

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 154 · function

```
NSwarm::FTimingMessage::FTimingMessage(TProgressionState NewState,int InThreadNum)
```

AST · строки 154–159

```
155 Инициализирует — : FMessage( VERSION_1_0, MESSAGE_TIMING ) , State( NewState ) , ThreadNum( InThreadNum )
158 Пустое тело функции.
```

<a id="sym-1108182"></a>

## NSwarm::FTaskRequestResponse::FTaskRequestResponse

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 187 · function

```
NSwarm::FTaskRequestResponse::FTaskRequestResponse(TTaskRequestResponseType NewResponseType)
```

AST · строки 187–191

```
188 Инициализирует — : FMessage( VERSION_1_0, MESSAGE_TASK_REQUEST_RESPONSE ) , ResponseType( NewResponseType )
190 Пустое тело функции.
```

<a id="sym-1108183"></a>

## NSwarm::FTaskSpecification::FTaskSpecification

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 209 · function

```
NSwarm::FTaskSpecification::FTaskSpecification(FGuid TaskTaskGuid,const TCHAR * TaskParameters,TJobTaskFlags TaskFlags)
```

AST · строки 209–217

```
210 Инициализирует — : FTaskRequestResponse( RESPONSE_TYPE_SPECIFICATION ) , TaskGuid( TaskTaskGuid ) , Parameters( TaskParameters ) , Flags( TaskFlags ) , Dependencies( NULL ) , DependencyCount( 0 )
216 Пустое тело функции.
```

<a id="sym-1108184"></a>

## NSwarm::FTaskSpecification::AddDependencies

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 227 · function

```
void NSwarm::FTaskSpecification::AddDependencies(const TCHAR ** NewDependencies,uint32 NewDependencyCount)
```

AST · строки 227–231

```
229 Записывает в Dependencies значение NewDependencies
230 Записывает в DependencyCount значение NewDependencyCount
```

<a id="sym-1108185"></a>

## NSwarm::FJobState::FJobState

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 262 · function

```
NSwarm::FJobState::FJobState(FGuid NewJobGuid,TJobTaskState NewJobState)
```

AST · строки 262–270

```
263 Инициализирует — : FMessage( VERSION_1_0, MESSAGE_JOB_STATE ) , JobGuid( NewJobGuid ) , JobState( NewJobState ) , JobMessage( NULL ) , JobExitCode( 0 ) , JobRunningTime( 0.0 )
269 Пустое тело функции.
```

<a id="sym-1108186"></a>

## NSwarm::FTaskState::FTaskState

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 296 · function

```
NSwarm::FTaskState::FTaskState(FGuid NewTaskGuid,TJobTaskState NewTaskState)
```

AST · строки 296–304

```
297 Инициализирует — : FMessage( VERSION_1_0, MESSAGE_TASK_STATE ) , TaskGuid( NewTaskGuid ) , TaskState( NewTaskState ) , TaskMessage( NULL ) , TaskExitCode( 0 ) , TaskRunningTime( 0.0 )
303 Пустое тело функции.
```

<a id="sym-1108187"></a>

## NSwarm::FJobSpecification::FJobSpecification

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 329 · function

```
NSwarm::FJobSpecification::FJobSpecification()
```

AST · строки 329–341

```
330 Инициализирует — : ExecutableName( NULL ) , Parameters( NULL ) , Flags( JOB_FLAG_USE_DEFAULTS ) , RequiredDependencies( NULL ) , RequiredDependencyCount( 0 ) , OptionalDependencies( NULL ) , OptionalDependencyCount( 0 ) , DescriptionKeys( NULL ) , DescriptionValues( NULL ) , DescriptionCount( 0 )
340 Пустое тело функции.
```

<a id="sym-1108188"></a>

## NSwarm::FJobSpecification::FJobSpecification

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 346 · function

```
NSwarm::FJobSpecification::FJobSpecification(const TCHAR * JobExecutableName,const TCHAR * JobParameters,TJobTaskFlags JobFlags)
```

AST · строки 346–358

```
347 Инициализирует — : ExecutableName( JobExecutableName ) , Parameters( JobParameters ) , Flags( JobFlags ) , RequiredDependencies( NULL ) , RequiredDependencyCount( 0 ) , OptionalDependencies( NULL ) , OptionalDependencyCount( 0 ) , DescriptionKeys( NULL ) , DescriptionValues( NULL ) , DescriptionCount( 0 )
357 Пустое тело функции.
```

<a id="sym-1108189"></a>

## NSwarm::FJobSpecification::AddDependencies

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 370 · function

```
void NSwarm::FJobSpecification::AddDependencies(const TCHAR ** NewRequiredDependencies,uint32 NewRequiredDependencyCount,const TCHAR ** NewOptionalDependencies,uint32 NewOptionalDependencyCount)
```

AST · строки 370–376

```
372 Записывает в RequiredDependencies значение NewRequiredDependencies
373 Записывает в RequiredDependencyCount значение NewRequiredDependencyCount
374 Записывает в OptionalDependencies значение NewOptionalDependencies
375 Записывает в OptionalDependencyCount значение NewOptionalDependencyCount
```

<a id="sym-1108190"></a>

## NSwarm::FJobSpecification::AddDescription

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 378 · function

```
void NSwarm::FJobSpecification::AddDescription(const TCHAR ** NewDescriptionKeys,const TCHAR ** NewDescriptionValues,uint32 NewDescriptionCount)
```

AST · строки 378–383

```
380 Записывает в DescriptionKeys значение NewDescriptionKeys
381 Записывает в DescriptionValues значение NewDescriptionValues
382 Записывает в DescriptionCount значение NewDescriptionCount
```

<a id="sym-1108191"></a>

## NSwarm::FSwarmInterface::Get

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 422 · prototype

```
FSwarmInterface & NSwarm::FSwarmInterface::Get(void)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1109.md#sym-1108041) · [вариант 2](symbols-1109.md#sym-1108112)

Комментарий исходника

```
@return The Swarm singleton
```

<a id="sym-1108192"></a>

## NSwarm::FSwarmInterface::Initialize

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 428 · prototype

```
bool NSwarm::FSwarmInterface::Initialize(const TCHAR * SwarmInterfacePath)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1109.md#sym-1108040) · [вариант 2](symbols-1109.md#sym-1108111)

Комментарий исходника

```
Initializes the Swarm singleton, must be called before FSwarmInterface::Get().

@return A boolean indicating if the initialization was successful
```

<a id="sym-1108193"></a>

## NSwarm::FSwarmInterface::OpenConnection

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 437 · prototype

```
int32 NSwarm::FSwarmInterface::OpenConnection(FConnectionCallback CallbackFunc,void * CallbackData,TLogFlags LoggingFlags,const TCHAR * OptionsFolder)
```

Явное объявление · строки 437–437

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108194"></a>

## NSwarm::FSwarmInterface::CloseConnection

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 444 · prototype

```
int32 NSwarm::FSwarmInterface::CloseConnection(void)
```

Явное объявление · строки 444–444

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108195"></a>

## NSwarm::FSwarmInterface::SendMessage

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 453 · prototype

```
int32 NSwarm::FSwarmInterface::SendMessage(const FMessage & Message)
```

Явное объявление · строки 453–453

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108196"></a>

## NSwarm::FSwarmInterface::AddChannel

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 464 · prototype

```
int32 NSwarm::FSwarmInterface::AddChannel(const TCHAR * FullPath,const TCHAR * ChannelName)
```

Явное объявление · строки 464–464

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108197"></a>

## NSwarm::FSwarmInterface::TestChannel

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 473 · prototype

```
int32 NSwarm::FSwarmInterface::TestChannel(const TCHAR * ChannelName)
```

Явное объявление · строки 473–473

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108198"></a>

## NSwarm::FSwarmInterface::OpenChannel

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 483 · prototype

```
int32 NSwarm::FSwarmInterface::OpenChannel(const TCHAR * ChannelName,TChannelFlags ChannelFlags)
```

Явное объявление · строки 483–483

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108199"></a>

## NSwarm::FSwarmInterface::CloseChannel

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 492 · prototype

```
int32 NSwarm::FSwarmInterface::CloseChannel(int32 Channel)
```

Явное объявление · строки 492–492

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108200"></a>

## NSwarm::FSwarmInterface::WriteChannel

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 503 · prototype

```
int32 NSwarm::FSwarmInterface::WriteChannel(int32 Channel,const void * Data,int32 DataSize)
```

Явное объявление · строки 503–503

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108201"></a>

## NSwarm::FSwarmInterface::ReadChannel

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 514 · prototype

```
int32 NSwarm::FSwarmInterface::ReadChannel(int32 Channel,void * Data,int32 DataSize)
```

Явное объявление · строки 514–514

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108202"></a>

## NSwarm::FSwarmInterface::OpenJob

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 525 · prototype

```
int32 NSwarm::FSwarmInterface::OpenJob(const FGuid & JobGuid)
```

Явное объявление · строки 525–525

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108203"></a>

## NSwarm::FSwarmInterface::BeginJobSpecification

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 542 · prototype

```
int32 NSwarm::FSwarmInterface::BeginJobSpecification(const FJobSpecification & Specification32,const FJobSpecification & Specification64)
```

Явное объявление · строки 542–542

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108204"></a>

## NSwarm::FSwarmInterface::AddTask

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 551 · prototype

```
int32 NSwarm::FSwarmInterface::AddTask(const FTaskSpecification & Specification)
```

Явное объявление · строки 551–551

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108205"></a>

## NSwarm::FSwarmInterface::EndJobSpecification

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 560 · prototype

```
int32 NSwarm::FSwarmInterface::EndJobSpecification(void)
```

Явное объявление · строки 560–560

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108206"></a>

## NSwarm::FSwarmInterface::CloseJob

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 567 · prototype

```
int32 NSwarm::FSwarmInterface::CloseJob(void)
```

Явное объявление · строки 567–567

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108207"></a>

## NSwarm::FSwarmInterface::Log

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 576 · prototype

```
int32 NSwarm::FSwarmInterface::Log(TVerbosityLevel Verbosity,TLogColour TextColour,const TCHAR * Message)
```

Явное объявление · строки 576–576

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108208"></a>

## NSwarm::FSwarmInterface::SetJobGuid

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 578 · function

```
void NSwarm::FSwarmInterface::SetJobGuid(const FGuid & JobGuid)
```

AST · строки 578–580

```
579 Пустое тело функции.
```

<a id="sym-1108209"></a>

## NSwarm::FSwarmInterface::IsJobProcessRunning

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 589 · function

```
bool NSwarm::FSwarmInterface::IsJobProcessRunning(int32 * OutStatus)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 589–592

```
591 Возвращает true
```

<a id="sym-1108210"></a>

## NSwarm::FSwarmInterface::FSwarmInterface

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 595 · function

```
NSwarm::FSwarmInterface::FSwarmInterface(void)
```

AST · строки 595–597

```
596 Пустое тело функции.
```

<a id="sym-1108211"></a>

## NSwarm::FSwarmInterface::~FSwarmInterface

Source/Editor/SwarmInterface/Public/SwarmInterface.h, строка 599 · prototype

```
NSwarm::FSwarmInterface::~FSwarmInterface(void)
```

Явное объявление · строки 599–599

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1108212"></a>

## FCurveLinearColorAtlasDetails::MakeInstance

Source/Editor/TextureEditor/Private/Customizations/CurveLinearColorAtlasDetailsCustomization.cpp, строка 19 · function

```
TSharedRef<IDetailCustomization> FCurveLinearColorAtlasDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FCurveLinearColorAtlasDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает MakeShareable(new FCurveLinearColorAtlasDetails)
```

<a id="sym-1108213"></a>

## FCurveLinearColorAtlasDetails::CustomizeDetails

Source/Editor/TextureEditor/Private/Customizations/CurveLinearColorAtlasDetailsCustomization.cpp, строка 24 · function

```
void FCurveLinearColorAtlasDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 24–31

```
26 Вызывает DetailBuilder.HideCategory("Compression")
27 Вызывает DetailBuilder.HideCategory("LevelOfDetail")
28 Вызывает DetailBuilder.HideCategory("Texture")
29 Вызывает DetailBuilder.HideCategory("File Path")
30 Вызывает DetailBuilder.HideCategory("Compositing")
```

<a id="sym-1108214"></a>

## FCurveLinearColorAtlasDetails::MakeInstance

Source/Editor/TextureEditor/Private/Customizations/CurveLinearColorAtlasDetailsCustomization.h, строка 18 · prototype

```
TSharedRef<IDetailCustomization> FCurveLinearColorAtlasDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108212)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1108215"></a>

## FCurveLinearColorAtlasDetails::FCurveLinearColorAtlasDetails

Source/Editor/TextureEditor/Private/Customizations/CurveLinearColorAtlasDetailsCustomization.h, строка 21 · function

```
FCurveLinearColorAtlasDetails::FCurveLinearColorAtlasDetails()
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-1108216"></a>

## FCurveLinearColorAtlasDetails::CustomizeDetails

Source/Editor/TextureEditor/Private/Customizations/CurveLinearColorAtlasDetailsCustomization.h, строка 25 · prototype

```
void FCurveLinearColorAtlasDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108213)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1108217"></a>

## FTextureDetails::MakeInstance

Source/Editor/TextureEditor/Private/Customizations/TextureDetailsCustomization.cpp, строка 22 · function

```
TSharedRef<IDetailCustomization> FTextureDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FTextureDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает MakeShareable(new FTextureDetails)
```

<a id="sym-1108218"></a>

## FTextureDetails::CustomizeDetails

Source/Editor/TextureEditor/Private/Customizations/TextureDetailsCustomization.cpp, строка 27 · function

```
void FTextureDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 27–204

```
29 Вызывает DetailBuilder.GetObjectsBeingCustomized(TexturesBeingCustomized)
31 Вызывает DetailBuilder.EditCategory("LevelOfDetail")
32 Вызывает DetailBuilder.EditCategory("Compression")
33 Вызывает DetailBuilder.EditCategory("Texture")
34 Вызывает DetailBuilder.EditCategory("Adjustments")
35 Вызывает DetailBuilder.EditCategory("File Path")
37 Записывает в OodleTextureSdkVersionPropertyHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UTexture, OodleTextureSdkVersion))
38 Записывает в MaxTextureSizePropertyHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UTexture, MaxTextureSize))
39 Записывает в VirtualTextureStreamingPropertyHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UTexture, VirtualTextureStreaming))
41 Если ( OodleTextureSdkVersionPropertyHandle->IsValidHandle() )
43   Объявляет — IDetailCategoryBuilder& CompressionCategory = DetailBuilder.EditCategory("Compression");
44   Объявляет — IDetailPropertyRow& OodleTextureSdkVersionPropertyRow = CompressionCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UTexture, OodleTextureSdkVersion));
45   Объявляет — TSharedPtr<SWidget> NameWidget;
46   Объявляет — TSharedPtr<SWidget> ValueWidget;
47   Объявляет — FDetailWidgetRow Row;
48   Вызывает OodleTextureSdkVersionPropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
50   Объявляет — const bool bShowChildren = true;
51   Операция — OodleTextureSdkVersionPropertyRow.CustomWidget(bShowChildren) .NameContent() .MinDesiredWidth(Row.NameWidget.MinWidth) .MaxDesiredWidth(Row.NameWidget.MaxWidth) [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(Row.ValueWidget.MinWidth) .MaxDesiredWidth(Row.ValueWidget.MaxWidth) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ ValueWidget.ToSharedRef() ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .OnClicked(this, &FTextureDetails::OnOodleTextureSdkVersionClicked) .ContentPadding(FMargin(2)) .Content() [ SNew(STextBlock) .Justification(ETextJustify::Center) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("OodleTextureSdkVersionLatest", "latest")) .ToolTipText(LOCTEXT("OodleTextureSdkVersionLatestTooltip", "Update SDK Version to Latest")) ] ] ]
90 Если ( MaxTextureSizePropertyHandle->IsValidHandle() && TexturesBeingCustomized.Num() == 1)
92   Объявляет — IDetailCategoryBuilder& CompressionCategory = DetailBuilder.EditCategory("Compression");
93   Объявляет — IDetailPropertyRow& MaxTextureSizePropertyRow = CompressionCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UTexture, MaxTextureSize));
94   Объявляет — TSharedPtr<SWidget> NameWidget;
95   Объявляет — TSharedPtr<SWidget> ValueWidget;
96   Объявляет — FDetailWidgetRow Row;
97   Вызывает MaxTextureSizePropertyRow.GetDefaultWidgets(NameWidget, ValueWidget, Row)
99   Объявляет — int32 MaxTextureSize = UTexture::GetMaximumDimensionOfNonVT();
101   Если (UTexture* Texture = Cast<UTexture>(TexturesBeingCustomized[0].Get()))
104     Записывает в MaxTextureSize значение FMath::Min<int32>( Texture->GetMaximumDimension(), MaxTextureSize )
113   Объявляет — const bool bShowChildren = true;
114   Операция — MaxTextureSizePropertyRow.CustomWidget(bShowChildren) .NameContent() .MinDesiredWidth(Row.NameWidget.MinWidth) .MaxDesiredWidth(Row.NameWidget.MaxWidth) [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(Row.ValueWidget.MinWidth) .MaxDesiredWidth(Row.ValueWidget.MaxWidth) [ SNew(SNumericEntryBox<int32>) .AllowSpin(true) .Value(this, &FTextureDetails::OnGetMaxTextureSize) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(0) .MaxValue(MaxTextureSize) .MinSliderValue(0) .MaxSliderValue(MaxTextureSize) .OnValueChanged(this, &FTextureDetails::OnMaxTextureSizeChanged) .OnValueCommitted(this, &FTextureDetails::OnMaxTextureSizeCommitted) .OnBeginSliderMovement(this, &FTextureDetails::OnBeginSliderMovement) .OnEndSliderMovement(this, &FTextureDetails::OnEndSliderMovement) ]
140 Если (VirtualTextureStreamingPropertyHandle.IsValid())
142   Вызывает DetailBuilder.HideProperty(VirtualTextureStreamingPropertyHandle)
145   Объявляет — static const auto CVarVirtualTexturesEnabled = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.VirtualTextures"));
146   Объявляет — const static bool bVirtualTextureEnabled = CVarVirtualTexturesEnabled && CVarVirtualTexturesEnabled->GetValueOnAnyThread() != 0;
148   Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
149   Вызывает DetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
150   Объявляет — const bool bIsValidObject = ObjectsBeingCustomized.Num() > 0;
152   Если (bVirtualTextureEnabled && bIsValidObject)
154     Объявляет — IDetailCategoryBuilder& TextureCategory = DetailBuilder.EditCategory("Texture");
155     Операция — TextureCategory.AddCustomRow(VirtualTextureStreamingPropertyHandle->GetPropertyDisplayName()) .NameContent() [ VirtualTextureStreamingPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SButton) .VAlign(VAlign_Center) .TextStyle(FAppStyle::Get(), "NormalText") .Text_Lambda([WeakObject = ObjectsBeingCustomized[0]]() { UTexture2D const* Texture = Cast<UTexture2D>(WeakObject.Get()); const bool bVirtualTextureStreaming = Texture != nullptr ? Texture->VirtualTextureStreaming != 0 : false; if (bVirtualTextureStreaming) { return LOCTEXT("Button_ConvertToRegularTexture", "Convert to Regular Texture"); } else { return LOCTEXT("Button_ConvertToVirtualTexture", "Convert to Virtual Texture"); } }) .OnClicked_Lambda([WeakObject = ObjectsBeingCustomized[0]]() { if (UTexture2D* Texture = Cast<UTexture2D>(WeakObject.Get())) { if (!Texture->Source.AreAllBlocksPowerOfTwo() && Texture->PowerOfTwoMode == ETexturePowerOfTwoSetting::None) { FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("Dialog_ConvertTexturePow2_Msg", "Failed to convert a non Power of Two sized texture.\nSet a valid Padding and Resizing mode."), LOCTEXT("Dialog_ConvertTexture_Title", "Convert Texture")); } else { TArray<UTexture2D*> Textures; Textures.Add(Texture); IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get(); AssetTools.ConvertVirtualTextures(Textures, Texture->VirtualTextureStreaming); return FReply::Handled(); } } return FReply::Unhandled(); }) ]
```

<a id="sym-1108219"></a>

## FTextureDetails::CustomizeDetails::__anon48443e880102

Source/Editor/TextureEditor/Private/Customizations/TextureDetailsCustomization.cpp, строка 167 · function

```
FTextureDetails::CustomizeDetails::__anon48443e880102()
```

Лямбда AST · строки 167–178

```
166 Захват лямбды — [WeakObject = ObjectsBeingCustomized[0]]
168 Объявляет — UTexture2D const* Texture = Cast<UTexture2D>(WeakObject.Get());
169 Объявляет — const bool bVirtualTextureStreaming = Texture != nullptr ? Texture->VirtualTextureStreaming != 0 : false;
170 Если (bVirtualTextureStreaming)
172   Возвращает LOCTEXT("Button_ConvertToRegularTexture", "Convert to Regular Texture")
174 Иначе
176   Возвращает LOCTEXT("Button_ConvertToVirtualTexture", "Convert to Virtual Texture")
```

<a id="sym-1108220"></a>

## FTextureDetails::CustomizeDetails::__anon48443e880202

Source/Editor/TextureEditor/Private/Customizations/TextureDetailsCustomization.cpp, строка 180 · function

```
FTextureDetails::CustomizeDetails::__anon48443e880202()
```

Лямбда AST · строки 180–200

```
179 Захват лямбды — [WeakObject = ObjectsBeingCustomized[0]]
181 Если (UTexture2D* Texture = Cast<UTexture2D>(WeakObject.Get()))
183   Если (!Texture->Source.AreAllBlocksPowerOfTwo() && Texture->PowerOfTwoMode == ETexturePowerOfTwoSetting::None)
185     Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("Dialog_ConvertTexturePow2_Msg", "Failed to convert a non Power of Two sized texture.\nSet a valid Padding and Resizing mode."), LOCTEXT("Dialog_ConvertTexture_Title", "Convert Texture"))
190   Иначе
192     Объявляет — TArray<UTexture2D*> Textures;
193     Вызывает Textures.Add(Texture)
194     Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
195     Вызывает AssetTools.ConvertVirtualTextures(Textures, Texture->VirtualTextureStreaming)
196     Возвращает FReply::Handled()
199 Возвращает FReply::Unhandled()
```

<a id="sym-1108221"></a>

## FTextureDetails::OnOodleTextureSdkVersionClicked

Source/Editor/TextureEditor/Private/Customizations/TextureDetailsCustomization.cpp, строка 206 · function

```
FReply FTextureDetails::OnOodleTextureSdkVersionClicked()
```

AST · строки 206–218

```
208 Перебор — for (const TWeakObjectPtr<UObject>& WeakTexture : TexturesBeingCustomized)
210   Если (UTexture* Texture = Cast<UTexture>(WeakTexture.Get()))
213     Вызывает Texture->UpdateOodleTextureSdkVersionToLatest(true)
217 Возвращает FReply::Handled()
```

<a id="sym-1108222"></a>

## FTextureDetails::OnGetMaxTextureSize

Source/Editor/TextureEditor/Private/Customizations/TextureDetailsCustomization.cpp, строка 221 · function

```
TOptional<int32> FTextureDetails::OnGetMaxTextureSize() const
```

AST · строки 221–231

```
223 Объявляет — int32 NumericVal;
224 Если (MaxTextureSizePropertyHandle->GetValue(NumericVal) == FPropertyAccess::Success)
226   Возвращает NumericVal
230 Возвращает TOptional<int32>()
```

<a id="sym-1108223"></a>

## FTextureDetails::OnMaxTextureSizeChanged

Source/Editor/TextureEditor/Private/Customizations/TextureDetailsCustomization.cpp, строка 233 · function

```
void FTextureDetails::OnMaxTextureSizeChanged(int32 NewValue)
```

AST · строки 233–252

```
235 Если (bIsUsingSlider)
237   Объявляет — int32 OrgValue(0);
238   Если (MaxTextureSizePropertyHandle->GetValue(OrgValue) != FPropertyAccess::Fail)
241     Если (OrgValue == NewValue)
243       Завершает вызов без значения
249   Объявляет — EPropertyValueSetFlags::Type Flags = (EPropertyValueSetFlags::InteractiveChange | EPropertyValueSetFlags::NotTransactable);
250   Вызывает MaxTextureSizePropertyHandle->SetValue(NewValue, Flags)
```

<a id="sym-1108224"></a>

## FTextureDetails::OnMaxTextureSizeCommitted

Source/Editor/TextureEditor/Private/Customizations/TextureDetailsCustomization.cpp, строка 254 · function

```
void FTextureDetails::OnMaxTextureSizeCommitted(int32 NewValue,ETextCommit::Type CommitInfo)
```

Передаёт управление MaxTextureSizePropertyHandle->SetValue с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 254–258

```
257 Вызывает MaxTextureSizePropertyHandle->SetValue(NewValue)
```

<a id="sym-1108225"></a>

## FTextureDetails::OnBeginSliderMovement

Source/Editor/TextureEditor/Private/Customizations/TextureDetailsCustomization.cpp, строка 263 · function

```
void FTextureDetails::OnBeginSliderMovement()
```

AST · строки 263–268

```
265 Записывает в bIsUsingSlider значение true
267 Вызывает GEditor->BeginTransaction(TEXT("TextureDetails"), LOCTEXT("SetMaximumTextureSize", "Edit Maximum Texture Size"), nullptr /* MaxTextureSizePropertyHandle->GetProperty() */ )
```

<a id="sym-1108226"></a>

## FTextureDetails::OnEndSliderMovement

Source/Editor/TextureEditor/Private/Customizations/TextureDetailsCustomization.cpp, строка 274 · function

```
void FTextureDetails::OnEndSliderMovement(int32 NewValue)
```

AST · строки 274–279

```
276 Записывает в bIsUsingSlider значение false
278 Вызывает GEditor->EndTransaction()
```

<a id="sym-1108227"></a>

## FTextureDetails::MakeInstance

Source/Editor/TextureEditor/Private/Customizations/TextureDetailsCustomization.h, строка 19 · prototype

```
TSharedRef<IDetailCustomization> FTextureDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108217)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1108228"></a>

## FTextureDetails::FTextureDetails

Source/Editor/TextureEditor/Private/Customizations/TextureDetailsCustomization.h, строка 22 · function

```
FTextureDetails::FTextureDetails()
```

AST · строки 22–24

```
23 Инициализирует — : bIsUsingSlider(false)
24 Пустое тело функции.
```

<a id="sym-1108229"></a>

## FTextureDetails::CustomizeDetails

Source/Editor/TextureEditor/Private/Customizations/TextureDetailsCustomization.h, строка 27 · prototype

```
void FTextureDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108218)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1108230"></a>

## FTextureDetails::OnGetMaxTextureSize

Source/Editor/TextureEditor/Private/Customizations/TextureDetailsCustomization.h, строка 29 · prototype

```
TOptional<int32> FTextureDetails::OnGetMaxTextureSize() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108222)

<a id="sym-1108231"></a>

## FTextureDetails::OnMaxTextureSizeChanged

Source/Editor/TextureEditor/Private/Customizations/TextureDetailsCustomization.h, строка 30 · prototype

```
void FTextureDetails::OnMaxTextureSizeChanged(int32 NewValue)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108223)

<a id="sym-1108232"></a>

## FTextureDetails::OnMaxTextureSizeCommitted

Source/Editor/TextureEditor/Private/Customizations/TextureDetailsCustomization.h, строка 31 · prototype

```
void FTextureDetails::OnMaxTextureSizeCommitted(int32 NewValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108224)

<a id="sym-1108233"></a>

## FTextureDetails::OnBeginSliderMovement

Source/Editor/TextureEditor/Private/Customizations/TextureDetailsCustomization.h, строка 32 · prototype

```
void FTextureDetails::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108225)

<a id="sym-1108234"></a>

## FTextureDetails::OnEndSliderMovement

Source/Editor/TextureEditor/Private/Customizations/TextureDetailsCustomization.h, строка 33 · prototype

```
void FTextureDetails::OnEndSliderMovement(int32 NewValue)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108226)

<a id="sym-1108235"></a>

## FTextureDetails::OnOodleTextureSdkVersionClicked

Source/Editor/TextureEditor/Private/Customizations/TextureDetailsCustomization.h, строка 34 · prototype

```
FReply FTextureDetails::OnOodleTextureSdkVersionClicked()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108221)

<a id="sym-1108236"></a>

## FTextureEditorViewOptionsMenu::MakeMenu

Source/Editor/TextureEditor/Private/Menus/TextureEditorViewOptionsMenu.h, строка 23 · function

```
void FTextureEditorViewOptionsMenu::MakeMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 23–48

```
26 Вызывает MenuBuilder.BeginSection("ViewportSection", LOCTEXT("ViewportSectionHeader", "Viewport Options"))
28 Вызывает MenuBuilder.AddMenuEntry(FTextureEditorCommands::Get().Desaturation)
30 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("Background", "Background"), LOCTEXT("BackgroundTooltip", "Set the viewport's background"), FNewMenuDelegate::CreateStatic(&FTextureEditorViewOptionsMenu::GenerateBackgroundMenuContent) )
36 Вызывает MenuBuilder.AddMenuEntry(FTextureEditorCommands::Get().TextureBorder)
38 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("Sampling", "Sampling Mode"), LOCTEXT("SamplingTooltip", "Set the texture sampling mode"), FNewMenuDelegate::CreateStatic(&FTextureEditorViewOptionsMenu::GenerateSamplingMenuContent) )
44 Вызывает MenuBuilder.EndSection()
46 Вызывает MenuBuilder.AddMenuSeparator()
47 Вызывает MenuBuilder.AddMenuEntry(FTextureEditorCommands::Get().Settings)
```

<a id="sym-1108237"></a>

## FTextureEditorViewOptionsMenu::GenerateBackgroundMenuContent

Source/Editor/TextureEditor/Private/Menus/TextureEditorViewOptionsMenu.h, строка 57 · function

```
void FTextureEditorViewOptionsMenu::GenerateBackgroundMenuContent(FMenuBuilder & MenuBuilder)
```

AST · строки 57–62

```
59 Вызывает MenuBuilder.AddMenuEntry(FTextureEditorCommands::Get().CheckeredBackground)
60 Вызывает MenuBuilder.AddMenuEntry(FTextureEditorCommands::Get().CheckeredBackgroundFill)
61 Вызывает MenuBuilder.AddMenuEntry(FTextureEditorCommands::Get().SolidBackground)
```

<a id="sym-1108238"></a>

## FTextureEditorViewOptionsMenu::GenerateSamplingMenuContent

Source/Editor/TextureEditor/Private/Menus/TextureEditorViewOptionsMenu.h, строка 69 · function

```
void FTextureEditorViewOptionsMenu::GenerateSamplingMenuContent(FMenuBuilder & MenuBuilder)
```

AST · строки 69–73

```
71 Вызывает MenuBuilder.AddMenuEntry(FTextureEditorCommands::Get().DefaultSampling)
72 Вызывает MenuBuilder.AddMenuEntry(FTextureEditorCommands::Get().PointSampling)
```

<a id="sym-1108239"></a>

## FTextureEditorCommands::RegisterCommands

Source/Editor/TextureEditor/Private/Models/TextureEditorCommands.cpp, строка 10 · function

```
void FTextureEditorCommands::RegisterCommands()
```

AST · строки 10–31

```
12 Вызывает UI_COMMAND(RedChannel, "Red", "Toggles the red channel", EUserInterfaceActionType::ToggleButton, FInputChord())
13 Вызывает UI_COMMAND(GreenChannel, "Green", "Toggles the green channel", EUserInterfaceActionType::ToggleButton, FInputChord())
14 Вызывает UI_COMMAND(BlueChannel, "Blue", "Toggles the blue channel", EUserInterfaceActionType::ToggleButton, FInputChord())
15 Вызывает UI_COMMAND(AlphaChannel, "Alpha", "Toggles the alpha channel", EUserInterfaceActionType::ToggleButton, FInputChord())
16 Вызывает UI_COMMAND(Desaturation, "Desaturation", "Toggles color desaturation", EUserInterfaceActionType::ToggleButton, FInputChord())
18 Вызывает UI_COMMAND(CheckeredBackground, "Checkered", "Checkered background pattern behind the texture", EUserInterfaceActionType::RadioButton, FInputChord())
19 Вызывает UI_COMMAND(CheckeredBackgroundFill, "Checkered (Fill)", "Checkered background pattern behind the entire viewport", EUserInterfaceActionType::RadioButton, FInputChord())
20 Вызывает UI_COMMAND(FitToViewport, "Scale To Fit", "Scales the texture down to fit within the viewport if needed", EUserInterfaceActionType::ToggleButton, FInputChord())
21 Вызывает UI_COMMAND(FillToViewport, "Scale To Fill", "Scales the texture to fill the viewport", EUserInterfaceActionType::ToggleButton, FInputChord())
22 Вызывает UI_COMMAND(ZoomToNatural, "Scale To 100%", "Resets the zoom level to 100%, displaying the texture at its natural size", EUserInterfaceActionType::ToggleButton, FInputChord())
23 Вызывает UI_COMMAND(SolidBackground, "Solid Color", "Solid color background", EUserInterfaceActionType::RadioButton, FInputChord())
24 Вызывает UI_COMMAND(TextureBorder, "Draw Border", "If enabled, a border is drawn around the texture", EUserInterfaceActionType::ToggleButton, FInputChord())
25 Вызывает UI_COMMAND(DefaultSampling, "Default Sampling", "Use default texture sampling", EUserInterfaceActionType::RadioButton, FInputChord())
26 Вызывает UI_COMMAND(PointSampling, "Nearest-Point Sampling", "Use nearest-point texture sampling", EUserInterfaceActionType::RadioButton, FInputChord())
28 Вызывает UI_COMMAND(CompressNow, "Compress", "Compress the texture", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(Reimport, "Reimport", "Reimports the texture from file", EUserInterfaceActionType::Button, FInputChord())
30 Вызывает UI_COMMAND(Settings, "Advanced Settings...", "Opens the advanced settings for the texture editor", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1108240"></a>

## FTextureEditorCommands::FTextureEditorCommands

Source/Editor/TextureEditor/Private/Models/TextureEditorCommands.h, строка 25 · function

```
FTextureEditorCommands::FTextureEditorCommands()
```

AST · строки 25–27

```
26 Инициализирует — : TCommands<FTextureEditorCommands>("TextureEditor", NSLOCTEXT("Contexts", "TextureEditor", "Texture Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
27 Пустое тело функции.
```

<a id="sym-1108241"></a>

## FTextureEditorCommands::RegisterCommands

Source/Editor/TextureEditor/Private/Models/TextureEditorCommands.h, строка 33 · prototype

```
void FTextureEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108239)

<a id="sym-1108242"></a>

## FTextureErrorLogger::FTextureErrorLogger

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 49 · function

```
FTextureErrorLogger::FTextureErrorLogger(UTexture * InTextureToMonitor)
```

AST · строки 49–53

```
51 Записывает в TextureToMonitor значение InTextureToMonitor
52 Вызывает GLog->AddOutputDevice(this)
```

<a id="sym-1108243"></a>

## FTextureErrorLogger::~FTextureErrorLogger

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 54 · function

```
FTextureErrorLogger::~FTextureErrorLogger()
```

Передаёт управление GLog->RemoveOutputDevice с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает GLog->RemoveOutputDevice(this)
```

<a id="sym-1108244"></a>

## FTextureErrorLogger::FTextureErrorLogger

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 58 · prototype

```
FTextureErrorLogger::FTextureErrorLogger(FTextureErrorLogger &&)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1108245"></a>

## FTextureErrorLogger::FTextureErrorLogger

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 59 · prototype

```
FTextureErrorLogger::FTextureErrorLogger(FTextureErrorLogger &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1108246"></a>

## FTextureErrorLogger::operator =

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 60 · prototype

```
FTextureErrorLogger & FTextureErrorLogger::operator =(FTextureErrorLogger &)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1108247"></a>

## FTextureErrorLogger::operator =

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 61 · prototype

```
FTextureErrorLogger & FTextureErrorLogger::operator =(FTextureErrorLogger &&)
```

Явное объявление · строки 61–61

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1108248"></a>

## FTextureErrorLogger::Serialize

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 64 · function

```
void FTextureErrorLogger::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 64–156

```
66 Если (TextureToMonitor == nullptr)
68   Завершает вызов без значения
74 Если (FCString::Stristr(V, *TextureToMonitor->GetName()))
80   Если (Verbosity == ELogVerbosity::Error || Verbosity == ELogVerbosity::Warning)
83     Записывает в bCurrentlyCapturing значение true
89   Если (FCString::Stristr(V, TEXT("Building textures")))
91     Объявляет — FScopeLock _(&LogLinesLock);
92     Вызывает RelevantLogLines.Empty()
93     Записывает в bCurrentlyCapturing значение true
95   Объявляет — static FName TextureBuildFunctionCategory = "LogTextureBuildFunction";
96   Если (Category == TextureBuildFunctionCategory)
98     Если (FCString::Stristr(V, TEXT("Compressing")))
100       Объявляет — FScopeLock _(&LogLinesLock);
101       Вызывает RelevantLogLines.Empty()
102       Записывает в bCurrentlyCapturing значение true
113 Если (bCurrentlyCapturing)
117   Если (CaptureUntilTime)
119     Объявляет — double CurrentTime = FPlatformTime::Seconds();
120     Если (CurrentTime > CaptureUntilTime)
122       Записывает в bCurrentlyCapturing значение false
123       Записывает в CaptureUntilTime значение 0
124       Завершает вызов без значения
127   Иначе
127     Если (TextureToMonitor->IsAsyncCacheComplete())
130       Записывает в CaptureUntilTime значение FPlatformTime::Seconds() + 1
134   Если (Verbosity == ELogVerbosity::Error || Verbosity == ELogVerbosity::Warning)
137     Объявляет — FScopeLock _(&LogLinesLock);
138     Если (Verbosity == ELogVerbosity::Error)
140       Вызывает RelevantLogLines.Add(TPair<bool, FString>(true, FString(V)))
142     Иначе
142       Если (Verbosity == ELogVerbosity::Warning)
144         Вызывает RelevantLogLines.Add(TPair<bool, FString>(false, FString(V)))
146     Если (RelevantLogLines.Num() == 10)
148       Вызывает RelevantLogLines.Add(TPair<bool, FString>(false, TEXT("Too much to show: check Output Log")))
149       Записывает в bCurrentlyCapturing значение false
150       Записывает в CaptureUntilTime значение 0
153   Завершает вызов без значения
```

<a id="sym-1108249"></a>

## FTextureEditorViewportClient::FTextureEditorViewportClient

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 162 · function

```
FTextureEditorViewportClient::FTextureEditorViewportClient(TWeakPtr<ITextureEditorToolkit> InTextureEditor,TWeakPtr<STextureEditorViewport> InTextureEditorViewport)
```

AST · строки 162–172

```
163 Инициализирует — : TextureEditorPtr(InTextureEditor) , TextureEditorViewportPtr(InTextureEditorViewport) , CheckerboardTexture(nullptr)
167 Вызывает check(TextureEditorPtr.IsValid() && TextureEditorViewportPtr.IsValid())
169 Вызывает ModifyCheckerboardTextureColors()
171 Записывает в TextureConsoleCapture значение MakeUnique<FTextureErrorLogger>(InTextureEditor.Pin()->GetTexture())
```

<a id="sym-1108250"></a>

## FTextureEditorViewportClient::~FTextureEditorViewportClient

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 175 · function

```
FTextureEditorViewportClient::~FTextureEditorViewportClient()
```

Передаёт управление DestroyCheckerboardTexture без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает DestroyCheckerboardTexture()
```

<a id="sym-1108251"></a>

## FTextureEditorViewportClient::Draw

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 184 · function

```
void FTextureEditorViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

AST с фрагментами · строки 184–557

```
186 Если (!TextureEditorPtr.IsValid())
188   Завершает вызов без значения
191 Объявляет — TSharedPtr<ITextureEditorToolkit> TextureEditorPinned = TextureEditorPtr.Pin();
192 Объявляет — const UTextureEditorSettings& Settings = *GetDefault<UTextureEditorSettings>();
194 Объявляет — UTexture* Texture = TextureEditorPinned->GetTexture();
195 Объявляет — FVector2D Ratio = FVector2D(GetViewportHorizontalScrollBarRatio(), GetViewportVerticalScrollBarRatio());
196 Объявляет — FVector2D ViewportSize = FVector2D(TextureEditorViewportPtr.Pin()->GetViewport()->GetSizeXY());
197 Объявляет — FVector2D ScrollBarPos = GetViewportScrollBarPositions();
198 Объявляет — int32 BorderSize = Settings.TextureBorderEnabled ? 1 : 0;
199 Объявляет — float YOffset = static_cast<float>((Ratio.Y > 1.0) ? ((ViewportSize.Y - (ViewportSize.Y / Ratio.Y)) * 0.5) : 0);
200 Объявляет — int32 YPos = (int32)FMath::Clamp(FMath::RoundToInt(YOffset - ScrollBarPos.Y + BorderSize), TNumericLimits<int32>::Min(), TNumericLimits<int32>::Max());
201 Объявляет — float XOffset = static_cast<float>((Ratio.X > 1.0) ? ((ViewportSize.X - (ViewportSize.X / Ratio.X)) * 0.5) : 0);
202 Объявляет — int32 XPos = (int32)FMath::Clamp(FMath::RoundToInt(XOffset - ScrollBarPos.X + BorderSize), TNumericLimits<int32>::Min(), TNumericLimits<int32>::Max());
204 Вызывает UpdateScrollBars()
206 Вызывает Canvas->Clear( Settings.BackgroundColor )
208 Объявляет — UFont* ReportingFont = GEngine->GetLargeFont();
209 Объявляет — constexpr double ReportingLineSpacing = 2;
210 Объявляет — double ReportingLineX = 8;
211 Объявляет — double ReportingLineY = 8;
212 Объявляет — float FontScale = 1.f;
214 Вызывает checkf(ReportingFont, TEXT("Texture Editor : Engine large font must be set"))
216 Объявляет — FSlateFontInfo FontInfo(ReportingFont, ReportingFont->LegacyFontSize);
217 Объявляет — double ReportingLineHeight = 0;
219 Объявляет — const UTextureEditorSettings* TextureEditorSettings = GetDefault<UTextureEditorSettings>();
220 Объявляет — const TSharedPtr<FSlateFontCache> FontCache = FEngineFontServices::Get().GetFontCache();
221 Если (TextureEditorSettings && FontCache)
223   Записывает в FontScale значение FMath::Max(0.1f, TextureEditorSettings->ViewportTextScale)
224   Записывает в ReportingLineHeight значение FontCache->GetCharacterList(FontInfo, FontScale).GetMaxHeight()
226 Иначе
228   Записывает в ReportingLineHeight значение FMath::CeilToInt(ReportingFont->GetMaxCharHeight())
230 Обновляет ReportingLineHeight операцией += с ReportingLineSpacing
233 Объявляет — auto DrawText = [&FontInfo, &Canvas, &FontScale](const double LineX, const double LineY, const FText& InText, const FLinearColor& InColor)->FVector2D { const FVector2D InPosition(LineX, LineY); FCanvasTextItem TextItem(InPosition, InText, FontInfo, InColor); TextItem.Scale = FVector2D(FontScale); Canvas->DrawItem(TextItem); return TextItem.DrawnSize; };
243 Операция — ON_SCOPE_EXIT { // Print any warnings/errors that we saw in the output log. FScopeLock _(&TextureConsoleCapture->LogLinesLock)
246 Перебор — for (TPair<bool, FString>& ReportedLine : TextureConsoleCapture->RelevantLogLines)
248   Обновляет ReportingLineY операцией += с DrawText(ReportingLineX, ReportingLineY, FText::FromString(ReportedLine.Value), ReportedLine.Key ? FLinearColor::Red : FLinearColor::Yellow).Y
249   Обновляет ReportingLineY операцией += с ReportingLineSpacing
```

<a id="sym-1108252"></a>

## FTextureEditorViewportClient::Draw::__anon2215c5670102

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 234 · function

```
FVector2D FTextureEditorViewportClient::Draw::__anon2215c5670102(const double LineX, const double LineY, const FText& InText, const FLinearColor& InColor)
```

Лямбда AST · строки 234–240

```
233 Захват лямбды — [&FontInfo, &Canvas, &FontScale]
235 Объявляет — const FVector2D InPosition(LineX, LineY);
236 Объявляет — FCanvasTextItem TextItem(InPosition, InText, FontInfo, InColor);
237 Записывает в TextItem.Scale значение FVector2D(FontScale)
238 Вызывает Canvas->DrawItem(TextItem)
239 Возвращает TextItem.DrawnSize
```

<a id="sym-1108253"></a>

## FTextureEditorViewportClient::Draw::__anon2215c5670202

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 434 · function

```
FTextureEditorViewportClient::Draw::__anon2215c5670202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 434–441

```
433 Захват лямбды — [InFeatureLevel, VTResource, ScreenSpaceSize, ViewportPositon, ViewportSize, UV0, UV1, MipLevel]
436 Объявляет — IAllocatedVirtualTexture* AllocatedVT = VTResource->AcquireAllocatedVT();
438 Объявляет — IRendererModule& RenderModule = GetRendererModule();
439 Вызывает RenderModule.RequestVirtualTextureTiles(AllocatedVT, ScreenSpaceSize, ViewportPositon, ViewportSize, UV0, UV1, (int32)MipLevel)
440 Вызывает RenderModule.LoadPendingVirtualTextureTiles(RHICmdList, InFeatureLevel)
```

<a id="sym-1108254"></a>

## FTextureEditorViewportClient::Draw::__anon2215c5670302

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 500 · function

```
FTextureEditorViewportClient::Draw::__anon2215c5670302()
```

Лямбда AST · строки 500–502

```
499 Захват лямбды — [&DrawText, &CurrentX, &ReportingLineY]
501 Обновляет CurrentX операцией += с DrawText(CurrentX, ReportingLineY, FText::FromString(TEXT(", ")), FLinearColor::Yellow).X
```

<a id="sym-1108255"></a>

## FTextureEditorViewportClient::InputKey

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 560 · function

```
bool FTextureEditorViewportClient::InputKey(const FInputKeyEventArgs & InEventArgs)
```

AST · строки 560–582

```
562 Если (InEventArgs.Event == IE_Pressed)
564   Если (InEventArgs.Key == EKeys::MouseScrollUp)
566     Вызывает TextureEditorPtr.Pin()->ZoomIn()
568     Возвращает true
570   Иначе
570     Если (InEventArgs.Key == EKeys::MouseScrollDown)
572       Вызывает TextureEditorPtr.Pin()->ZoomOut()
574       Возвращает true
576     Иначе
576       Если (InEventArgs.Key == EKeys::MiddleMouseButton && TextureEditorPtr.Pin()->IsUsingOrientation())
578         Вызывает TextureEditorPtr.Pin()->ResetOrientation()
581 Возвращает false
```

<a id="sym-1108256"></a>

## FTextureEditorViewportClient::InputAxis

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 584 · function

```
bool FTextureEditorViewportClient::InputAxis(const FInputKeyEventArgs & InEventArgs)
```

AST · строки 584–632

```
586 Объявляет — const FKey& Key = InEventArgs.Key;
587 Объявляет — FViewport* Viewport = InEventArgs.Viewport;
588 Объявляет — const float Delta = InEventArgs.AmountDepressed;
590 Если (Key == EKeys::MouseX || Key == EKeys::MouseY)
592   Объявляет — TSharedPtr<ITextureEditorToolkit> TextureEditorPinned = TextureEditorPtr.Pin();
593   Если (TextureEditorPinned->IsUsingOrientation() && Viewport->KeyState(EKeys::LeftMouseButton))
595     Объявляет — const float RotationSpeed = .2f;
596     Объявляет — FRotator DeltaOrientation = FRotator(Key == EKeys::MouseY ? Delta * RotationSpeed : 0, Key == EKeys::MouseX ? Delta * RotationSpeed : 0, 0);
597     Если (TextureEditorPinned->IsVolumeTexture())
599       Вызывает TextureEditorPinned->SetOrientation((FRotationMatrix::Make(DeltaOrientation) * FRotationMatrix::Make(TextureEditorPinned->GetOrientation())).Rotator())
601     Иначе
603       Вызывает TextureEditorPinned->SetOrientation(TextureEditorPinned->GetOrientation() + DeltaOrientation)
606   Иначе
606     Если (ShouldUseMousePanning(Viewport))
608       Объявляет — TSharedPtr<STextureEditorViewport> EditorViewport = TextureEditorViewportPtr.Pin();
610       Объявляет — int32 Width, Height, Depth, ArraySize;
611       Вызывает TextureEditorPinned->CalculateTextureDimensions(Width, Height, Depth, ArraySize, true)
613       Если (Key == EKeys::MouseY)
615         Объявляет — float VDistFromBottom = EditorViewport->GetVerticalScrollBar()->DistanceFromBottom();
616         Объявляет — float VRatio = GetViewportVerticalScrollBarRatio();
617         Объявляет — float localDelta = (Delta / static_cast<float>(Height));
618         Вызывает EditorViewport->GetVerticalScrollBar()->SetState(FMath::Clamp((1.f - VDistFromBottom - VRatio) + localDelta, 0.0f, 1.0f - VRatio), VRatio)
620       Иначе
622         Объявляет — float HDistFromBottom = EditorViewport->GetHorizontalScrollBar()->DistanceFromBottom();
623         Объявляет — float HRatio = GetViewportHorizontalScrollBarRatio();
624         Объявляет — float localDelta = (Delta / static_cast<float>(Width)) * -1.f;
625         Вызывает EditorViewport->GetHorizontalScrollBar()->SetState(FMath::Clamp((1.f - HDistFromBottom - HRatio) + localDelta, 0.0f, 1.0f - HRatio), HRatio)
628   Возвращает true
631 Возвращает false
```

<a id="sym-1108257"></a>

## FTextureEditorViewportClient::ShouldUseMousePanning

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 634 · function

```
bool FTextureEditorViewportClient::ShouldUseMousePanning(FViewport * Viewport) const
```

AST · строки 634–643

```
636 Если (Viewport->KeyState(EKeys::RightMouseButton))
638   Объявляет — TSharedPtr<STextureEditorViewport> EditorViewport = TextureEditorViewportPtr.Pin();
639   Возвращает EditorViewport.IsValid() && EditorViewport->GetVerticalScrollBar().IsValid() && EditorViewport->GetHorizontalScrollBar().IsValid()
642 Возвращает false
```

<a id="sym-1108258"></a>

## FTextureEditorViewportClient::GetCursor

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 645 · function

```
EMouseCursor::Type FTextureEditorViewportClient::GetCursor(FViewport * Viewport,int32 X,int32 Y)
```

AST · строки 645–648

```
647 Возвращает ShouldUseMousePanning(Viewport) ? EMouseCursor::GrabHandClosed : EMouseCursor::Default
```

<a id="sym-1108259"></a>

## FTextureEditorViewportClient::InputGesture

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 650 · function

```
bool FTextureEditorViewportClient::InputGesture(FViewport * Viewport,const FInputDeviceId DeviceId,EGestureEvent GestureType,EGesturePhase GesturePhase,const FVector2D & GestureDelta,bool bIsDirectionInvertedFromDevice,const uint64 Timestamp)
```

AST · строки 650–663

```
652 Объявляет — const bool LeftMouseButtonDown = Viewport->KeyState(EKeys::LeftMouseButton);
653 Объявляет — const bool RightMouseButtonDown = Viewport->KeyState(EKeys::RightMouseButton);
655 Если (GestureType == EGestureEvent::Scroll && !LeftMouseButtonDown && !RightMouseButtonDown)
657   Объявляет — double CurrentZoom = TextureEditorPtr.Pin()->GetCustomZoomLevel();
658   Вызывает TextureEditorPtr.Pin()->SetCustomZoomLevel(CurrentZoom + GestureDelta.Y * 0.01)
659   Возвращает true
662 Возвращает false
```

<a id="sym-1108260"></a>

## FTextureEditorViewportClient::AddReferencedObjects

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 666 · function

```
void FTextureEditorViewportClient::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами CheckerboardTexture. Сам вызов записан как отдельная инструкция.

AST · строки 666–669

```
668 Вызывает Collector.AddReferencedObject(CheckerboardTexture)
```

<a id="sym-1108261"></a>

## FTextureEditorViewportClient::ModifyCheckerboardTextureColors

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 672 · function

```
void FTextureEditorViewportClient::ModifyCheckerboardTextureColors()
```

AST · строки 672–678

```
674 Вызывает DestroyCheckerboardTexture()
676 Объявляет — const UTextureEditorSettings& Settings = *GetDefault<UTextureEditorSettings>();
677 Записывает в CheckerboardTexture значение FImageUtils::CreateCheckerboardTexture(Settings.CheckerColorOne, Settings.CheckerColorTwo, Settings.CheckerSize)
```

<a id="sym-1108262"></a>

## FTextureEditorViewportClient::GetDisplayedResolution

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 681 · function

```
FText FTextureEditorViewportClient::GetDisplayedResolution() const
```

AST · строки 681–709

```
684 Объявляет — int32 Height, Width, Depth, ArraySize;
685 Вызывает TextureEditorPtr.Pin()->CalculateTextureDimensions(Width, Height, Depth, ArraySize, false)
687 Объявляет — FText CubemapInfo;
688 Объявляет — UTexture* Texture = TextureEditorPtr.Pin()->GetTexture();
689 Если (Texture->IsA(UTextureCube::StaticClass()) || Texture->IsA(UTextureCubeArray::StaticClass()) || Texture->IsA(UTextureRenderTargetCube::StaticClass()))
691   Записывает в CubemapInfo значение NSLOCTEXT("TextureEditor", "DisplayedPerCubeSide", "*6 (CubeMap)")
694 Объявляет — FNumberFormattingOptions Options;
695 Записывает в Options.UseGrouping значение false
697 Если (Depth > 0)
699   Возвращает FText::Format(NSLOCTEXT("TextureEditor", "DisplayedResolutionThreeDimension", "Displayed: {0}x{1}x{2}"), FText::AsNumber(Width, &Options), FText::AsNumber(Height, &Options), FText::AsNumber(Depth, &Options))
701 Иначе
701   Если (ArraySize > 0)
703     Возвращает FText::Format(NSLOCTEXT("TextureEditor", "DisplayedResolution", "Displayed: {0}x{1}{2}*{3}"), FText::AsNumber(Width, &Options), FText::AsNumber(Height, &Options), CubemapInfo, FText::AsNumber(ArraySize, &Options))
705   Иначе
707     Возвращает FText::Format(NSLOCTEXT("TextureEditor", "DisplayedResolutionTwoDimension", "Displayed: {0}x{1}{2}"), FText::AsNumber(Width, &Options), FText::AsNumber(Height, &Options), CubemapInfo)
```

<a id="sym-1108263"></a>

## FTextureEditorViewportClient::GetViewportVerticalScrollBarRatio

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 712 · function

```
float FTextureEditorViewportClient::GetViewportVerticalScrollBarRatio() const
```

AST · строки 712–726

```
714 Объявляет — int32 Height = 1;
715 Объявляет — int32 Width = 1;
716 Объявляет — float WidgetHeight = 1.0f;
717 Если (TextureEditorViewportPtr.Pin()->GetVerticalScrollBar().IsValid())
719   Объявляет — int32 Depth, ArraySize;
720   Вызывает TextureEditorPtr.Pin()->CalculateTextureDimensions(Width, Height, Depth, ArraySize, true)
722   Записывает в WidgetHeight значение (float)(TextureEditorViewportPtr.Pin()->GetViewport()->GetSizeXY().Y)
725 Возвращает WidgetHeight / (float)Height
```

<a id="sym-1108264"></a>

## FTextureEditorViewportClient::GetViewportHorizontalScrollBarRatio

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 729 · function

```
float FTextureEditorViewportClient::GetViewportHorizontalScrollBarRatio() const
```

AST · строки 729–743

```
731 Объявляет — int32 Width = 1;
732 Объявляет — int32 Height = 1;
733 Объявляет — float WidgetWidth = 1.0f;
734 Если (TextureEditorViewportPtr.Pin()->GetHorizontalScrollBar().IsValid())
736   Объявляет — int32 Depth, ArraySize;
737   Вызывает TextureEditorPtr.Pin()->CalculateTextureDimensions(Width, Height, Depth, ArraySize, true)
739   Записывает в WidgetWidth значение (float)(TextureEditorViewportPtr.Pin()->GetViewport()->GetSizeXY().X)
742 Возвращает WidgetWidth / (float)Width
```

<a id="sym-1108265"></a>

## FTextureEditorViewportClient::UpdateScrollBars

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 746 · function

```
void FTextureEditorViewportClient::UpdateScrollBars()
```

AST · строки 746–785

```
748 Объявляет — TSharedPtr<STextureEditorViewport> Viewport = TextureEditorViewportPtr.Pin();
750 Если (!Viewport.IsValid() || !Viewport->GetVerticalScrollBar().IsValid() || !Viewport->GetHorizontalScrollBar().IsValid())
752   Завершает вызов без значения
755 Объявляет — float VRatio = GetViewportVerticalScrollBarRatio();
756 Объявляет — float HRatio = GetViewportHorizontalScrollBarRatio();
757 Объявляет — float VDistFromTop = Viewport->GetVerticalScrollBar()->DistanceFromTop();
758 Объявляет — float VDistFromBottom = Viewport->GetVerticalScrollBar()->DistanceFromBottom();
759 Объявляет — float HDistFromTop = Viewport->GetHorizontalScrollBar()->DistanceFromTop();
760 Объявляет — float HDistFromBottom = Viewport->GetHorizontalScrollBar()->DistanceFromBottom();
762 Если (VRatio < 1.0f)
764   Если (VDistFromBottom < 1.0f)
766     Вызывает Viewport->GetVerticalScrollBar()->SetState(FMath::Clamp((1.0f + VDistFromTop - VDistFromBottom - VRatio) * 0.5f, 0.0f, 1.0f - VRatio), VRatio)
768   Иначе
770     Вызывает Viewport->GetVerticalScrollBar()->SetState(0.0f, VRatio)
774 Если (HRatio < 1.0f)
776   Если (HDistFromBottom < 1.0f)
778     Вызывает Viewport->GetHorizontalScrollBar()->SetState(FMath::Clamp((1.0f + HDistFromTop - HDistFromBottom - HRatio) * 0.5f, 0.0f, 1.0f - HRatio), HRatio)
780   Иначе
782     Вызывает Viewport->GetHorizontalScrollBar()->SetState(0.0f, HRatio)
```

<a id="sym-1108266"></a>

## FTextureEditorViewportClient::GetViewportScrollBarPositions

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 788 · function

```
FVector2D FTextureEditorViewportClient::GetViewportScrollBarPositions() const
```

AST · строки 788–824

```
790 Объявляет — FVector2D Positions = FVector2D::ZeroVector;
791 Если (TextureEditorViewportPtr.Pin()->GetVerticalScrollBar().IsValid() && TextureEditorViewportPtr.Pin()->GetHorizontalScrollBar().IsValid())
793   Объявляет — int32 Width, Height, Depth, ArraySize;
794   Объявляет — UTexture* Texture = TextureEditorPtr.Pin()->GetTexture();
795   Объявляет — float VRatio = GetViewportVerticalScrollBarRatio();
796   Объявляет — float HRatio = GetViewportHorizontalScrollBarRatio();
797   Объявляет — float VDistFromTop = TextureEditorViewportPtr.Pin()->GetVerticalScrollBar()->DistanceFromTop();
798   Объявляет — float VDistFromBottom = TextureEditorViewportPtr.Pin()->GetVerticalScrollBar()->DistanceFromBottom();
799   Объявляет — float HDistFromTop = TextureEditorViewportPtr.Pin()->GetHorizontalScrollBar()->DistanceFromTop();
800   Объявляет — float HDistFromBottom = TextureEditorViewportPtr.Pin()->GetHorizontalScrollBar()->DistanceFromBottom();
802   Вызывает TextureEditorPtr.Pin()->CalculateTextureDimensions(Width, Height, Depth, ArraySize, true)
804   Если ((TextureEditorViewportPtr.Pin()->GetVerticalScrollBar()->GetVisibility() == EVisibility::Visible) && VDistFromBottom < 1.0f)
806     Записывает в Positions.Y значение FMath::Clamp((1.0f + VDistFromTop - VDistFromBottom - VRatio) * 0.5f, 0.0f, 1.0f - VRatio) * (float)Height
808   Иначе
810     Записывает в Positions.Y значение 0.0f
813   Если ((TextureEditorViewportPtr.Pin()->GetHorizontalScrollBar()->GetVisibility() == EVisibility::Visible) && HDistFromBottom < 1.0f)
815     Записывает в Positions.X значение FMath::Clamp((1.0f + HDistFromTop - HDistFromBottom - HRatio) * 0.5f, 0.0f, 1.0f - HRatio) * (float)Width
817   Иначе
819     Записывает в Positions.X значение 0.0f
823 Возвращает Positions
```

<a id="sym-1108267"></a>

## FTextureEditorViewportClient::DestroyCheckerboardTexture

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.cpp, строка 826 · function

```
void FTextureEditorViewportClient::DestroyCheckerboardTexture()
```

AST · строки 826–837

```
828 Если (CheckerboardTexture)
830   Если (CheckerboardTexture->GetResource())
832     Вызывает CheckerboardTexture->ReleaseResource()
834   Вызывает CheckerboardTexture->MarkAsGarbage()
835   Записывает в CheckerboardTexture значение NULL
```

<a id="sym-1108268"></a>

## FTextureEditorViewportClient::FTextureEditorViewportClient

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.h, строка 22 · prototype

```
FTextureEditorViewportClient::FTextureEditorViewportClient(TWeakPtr<ITextureEditorToolkit> InTextureEditor,TWeakPtr<STextureEditorViewport> InTextureEditorViewport)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108249)

Комментарий исходника

```
Constructor
```

<a id="sym-1108269"></a>

## FTextureEditorViewportClient::Draw

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.h, строка 26 · prototype

```
void FTextureEditorViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108251)

Комментарий исходника

```
FViewportClient interface
```

<a id="sym-1108270"></a>

## FTextureEditorViewportClient::InputKey

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.h, строка 27 · prototype

```
bool FTextureEditorViewportClient::InputKey(const FInputKeyEventArgs & InEventArgs)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108255)

<a id="sym-1108271"></a>

## FTextureEditorViewportClient::InputAxis

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.h, строка 28 · prototype

```
bool FTextureEditorViewportClient::InputAxis(const FInputKeyEventArgs & InEventArgs)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108256)

<a id="sym-1108272"></a>

## FTextureEditorViewportClient::InputGesture

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.h, строка 29 · prototype

```
bool FTextureEditorViewportClient::InputGesture(FViewport * Viewport,const FInputDeviceId DeviceId,EGestureEvent GestureType,EGesturePhase GesturePhase,const FVector2D & GestureDelta,bool bIsDirectionInvertedFromDevice,const uint64 Timestamp)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108259)

<a id="sym-1108273"></a>

## FTextureEditorViewportClient::GetWorld

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.h, строка 30 · function

```
UWorld * FTextureEditorViewportClient::GetWorld() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 30–30

```
30 Возвращает nullptr
```

<a id="sym-1108274"></a>

## FTextureEditorViewportClient::GetCursor

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.h, строка 31 · prototype

```
EMouseCursor::Type FTextureEditorViewportClient::GetCursor(FViewport * Viewport,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108258)

<a id="sym-1108275"></a>

## FTextureEditorViewportClient::AddReferencedObjects

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.h, строка 34 · prototype

```
void FTextureEditorViewportClient::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108260)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1108276"></a>

## FTextureEditorViewportClient::GetReferencerName

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.h, строка 35 · function

```
FString FTextureEditorViewportClient::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FTextureEditorViewportClient". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает TEXT("FTextureEditorViewportClient")
```

<a id="sym-1108277"></a>

## FTextureEditorViewportClient::ModifyCheckerboardTextureColors

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.h, строка 41 · prototype

```
void FTextureEditorViewportClient::ModifyCheckerboardTextureColors()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108261)

Комментарий исходника

```
Modifies the checkerboard texture's data
```

<a id="sym-1108278"></a>

## FTextureEditorViewportClient::GetDisplayedResolution

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.h, строка 44 · prototype

```
FText FTextureEditorViewportClient::GetDisplayedResolution() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108262)

Комментарий исходника

```
Returns a string representation of the currently displayed textures resolution
```

<a id="sym-1108279"></a>

## FTextureEditorViewportClient::GetViewportVerticalScrollBarRatio

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.h, строка 47 · prototype

```
float FTextureEditorViewportClient::GetViewportVerticalScrollBarRatio() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108263)

Комментарий исходника

```
Returns the ratio of the size of the Texture texture to the size of the viewport
```

<a id="sym-1108280"></a>

## FTextureEditorViewportClient::GetViewportHorizontalScrollBarRatio

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.h, строка 48 · prototype

```
float FTextureEditorViewportClient::GetViewportHorizontalScrollBarRatio() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108264)

<a id="sym-1108281"></a>

## FTextureEditorViewportClient::UpdateScrollBars

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.h, строка 52 · prototype

```
void FTextureEditorViewportClient::UpdateScrollBars()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108265)

Комментарий исходника

```
Updates the states of the scrollbars
```

<a id="sym-1108282"></a>

## FTextureEditorViewportClient::GetViewportScrollBarPositions

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.h, строка 55 · prototype

```
FVector2D FTextureEditorViewportClient::GetViewportScrollBarPositions() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108266)

Комментарий исходника

```
Returns the positions of the scrollbars relative to the Texture textures
```

<a id="sym-1108283"></a>

## FTextureEditorViewportClient::DestroyCheckerboardTexture

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.h, строка 58 · prototype

```
void FTextureEditorViewportClient::DestroyCheckerboardTexture()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108267)

Комментарий исходника

```
Destroy the checkerboard texture if one exists
```

<a id="sym-1108284"></a>

## FTextureEditorViewportClient::ShouldUseMousePanning

Source/Editor/TextureEditor/Private/Models/TextureEditorViewportClient.h, строка 61 · prototype

```
bool FTextureEditorViewportClient::ShouldUseMousePanning(FViewport * Viewport) const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108257)

Комментарий исходника

```
TRUE if right clicking and dragging for panning a texture 2D
```

<a id="sym-1108285"></a>

## UTextureEditorSettings::UTextureEditorSettings

Source/Editor/TextureEditor/Private/TextureEditorClasses.cpp, строка 10 · function

```
UTextureEditorSettings::UTextureEditorSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–22

```
11 Инициализирует — : Super(ObjectInitializer) , Background(TextureEditorBackground_Checkered) , Sampling(TextureEditorSampling_Default) , BackgroundColor(FColor::FromHex("242424FF")) , CheckerColorOne(FColor(128, 128, 128)) , CheckerColorTwo(FColor(64, 64, 64)) , CheckerSize(16) , FitToViewport(true) , ZoomMode(ETextureEditorZoomMode::Fit) , TextureBorderColor(FColor::White) , TextureBorderEnabled(true)
22 Пустое тело функции.
```

<a id="sym-1108286"></a>

## FTextureEditorModule::CreateTextureEditor

Source/Editor/TextureEditor/Private/TextureEditorModule.cpp, строка 35 · function

```
TSharedRef<ITextureEditorToolkit> FTextureEditorModule::CreateTextureEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UTexture * Texture)
```

AST · строки 35–42

```
37 Объявляет — TSharedRef<FTextureEditorToolkit> NewTextureEditor(new FTextureEditorToolkit());
38 Записывает в Texture->bMarkAsEditorStreamingPool значение true
39 Вызывает NewTextureEditor->InitTextureEditor(Mode, InitToolkitHost, Texture)
41 Возвращает NewTextureEditor
```

<a id="sym-1108287"></a>

## FTextureEditorModule::GetMenuExtensibilityManager

Source/Editor/TextureEditor/Private/TextureEditorModule.cpp, строка 44 · function

```
TSharedPtr<FExtensibilityManager> FTextureEditorModule::GetMenuExtensibilityManager()
```

AST · строки 44–47

```
46 Возвращает MenuExtensibilityManager
```

<a id="sym-1108288"></a>

## FTextureEditorModule::GetToolBarExtensibilityManager

Source/Editor/TextureEditor/Private/TextureEditorModule.cpp, строка 49 · function

```
TSharedPtr<FExtensibilityManager> FTextureEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 49–52

```
51 Возвращает ToolBarExtensibilityManager
```

<a id="sym-1108289"></a>

## FTextureEditorModule::StartupModule

Source/Editor/TextureEditor/Private/TextureEditorModule.cpp, строка 58 · function

```
void FTextureEditorModule::StartupModule()
```

AST · строки 58–79

```
61 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
62 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
65 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
67 Если (SettingsModule != nullptr)
69   Вызывает SettingsModule->RegisterSettings("Editor", "ContentEditors", "TextureEditor", LOCTEXT("TextureEditorSettingsName", "Texture Editor"), LOCTEXT("TextureEditorSettingsDescription", "Configure the look and feel of the Texture Editor."), GetMutableDefault<UTextureEditorSettings>() )
76 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
77 Вызывает PropertyModule.RegisterCustomClassLayout("Texture", FOnGetDetailCustomizationInstance::CreateStatic(&FTextureDetails::MakeInstance))
78 Вызывает PropertyModule.RegisterCustomClassLayout("CurveLinearColorAtlas", FOnGetDetailCustomizationInstance::CreateStatic(&FCurveLinearColorAtlasDetails::MakeInstance))
```

<a id="sym-1108290"></a>

## FTextureEditorModule::ShutdownModule

Source/Editor/TextureEditor/Private/TextureEditorModule.cpp, строка 81 · function

```
void FTextureEditorModule::ShutdownModule()
```

AST · строки 81–98

```
84 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
86 Если (SettingsModule != nullptr)
88   Вызывает SettingsModule->UnregisterSettings("Editor", "ContentEditors", "TextureEditor")
92 Вызывает MenuExtensibilityManager.Reset()
93 Вызывает ToolBarExtensibilityManager.Reset()
95 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
96 Вызывает PropertyModule.UnregisterCustomClassLayout("Texture")
97 Вызывает PropertyModule.UnregisterCustomClassLayout("CurveLinearColorAtlas")
```

<a id="sym-1108291"></a>

## IMPLEMENT_MODULE

Source/Editor/TextureEditor/Private/TextureEditorModule.cpp, строка 110 · prototype

```
IMPLEMENT_MODULE(FTextureEditorModule,TextureEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1108292"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 67 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTextureEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1108293"></a>

## GetBestFitForNumberOfTiles

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 93 · prototype

```
void GetBestFitForNumberOfTiles(int32 InSize,int32 & OutRatioX,int32 & OutRatioY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1108294"></a>

## GetPixelFormatChannelFlagForButton

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 95 · function

```
EPixelFormatChannelFlags GetPixelFormatChannelFlagForButton(ETextureChannelButton InButton)
```

AST · строки 95–122

```
97 Выбор ветви — switch (InButton)
99   Ветка ETextureChannelButton::Red
101     Возвращает EPixelFormatChannelFlags::R
103   Ветка ETextureChannelButton::Green
105     Возвращает EPixelFormatChannelFlags::G
107   Ветка ETextureChannelButton::Blue
109     Возвращает EPixelFormatChannelFlags::B
111   Ветка ETextureChannelButton::Alpha
113     Возвращает EPixelFormatChannelFlags::A
115   Ветка default
117     Вызывает check(false)
121 Возвращает EPixelFormatChannelFlags::None
```

<a id="sym-1108295"></a>

## CanRecompressTexture

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 126 · function

```
bool CanRecompressTexture(UTexture * Texture)
```

AST · строки 126–144

```
128 Если ( ! Texture->Source.IsValid() )
130   Возвращает false
135 Объявляет — ETextureClass TextureClass = Texture->GetTextureClass();
136 Если (TextureClass == ETextureClass::RenderTarget || TextureClass == ETextureClass::Other2DNoSource || TextureClass == ETextureClass::TwoDDynamic)
140   Возвращает false
143 Возвращает true
```

<a id="sym-1108296"></a>

## FTextureEditorToolkit::PostTextureRecode

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 146 · function

```
void FTextureEditorToolkit::PostTextureRecode()
```

AST · строки 146–164

```
148 Если ( ! CanRecompressTexture(Texture) )
150   Завершает вызов без значения
158 Объявляет — FProperty* Property = FindFProperty<FProperty>(UTexture::StaticClass(), "CompressionSettings");
159 Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property);
160 Вызывает Texture->PostEditChangeProperty(PropertyChangedEvent)
163 Вызывает OodleCompressedPreviewDDCKey.Set<FString>(FString())
```

<a id="sym-1108297"></a>

## FTextureEditorToolkit::FTextureEditorToolkit

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 170 · function

```
FTextureEditorToolkit::FTextureEditorToolkit()
```

AST · строки 170–174

```
171 Инициализирует — : Texture(nullptr) , VolumeOpacity(1.f)
173 Пустое тело функции.
```

<a id="sym-1108298"></a>

## FTextureEditorToolkit::~FTextureEditorToolkit

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 176 · function

```
FTextureEditorToolkit::~FTextureEditorToolkit()
```

AST · строки 176–223

```
179 Объявляет — UTexture2D* Texture2D = Cast<UTexture2D>(Texture);
180 Если (Texture2D && Texture2D->IsCurrentlyVirtualTextured())
182   Объявляет — FVirtualTexture2DResource* Resource = (FVirtualTexture2DResource*)Texture2D->GetResource();
183   Если (Resource)
185     Вызывает Resource->ReleaseAllocatedVT()
189 Вызывает FReimportManager::Instance()->OnPreReimport().RemoveAll(this)
190 Вызывает FReimportManager::Instance()->OnPostReimport().RemoveAll(this)
191 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.RemoveAll(this)
193 Вызывает GEditor->UnregisterForUndo(this)
197 Записывает в Texture->bMarkAsEditorStreamingPool значение false
199 Если ( Texture->DeferCompression || Texture->OverrideRunningPlatformName != NAME_None || CustomEncoding->bUseCustomEncode )
203   Вызывает Texture->BlockOnAnyAsyncBuild()
205   Записывает в Texture->DeferCompression значение false
210   Записывает в Texture->OverrideRunningPlatformName значение NAME_None
212   Записывает в CustomEncoding->bUseCustomEncode значение false
213   Записывает в Texture->TextureEditorCustomEncoding значение nullptr
218   Если ( CanRecompressTexture(Texture) )
220     Вызывает Texture->PostEditChange()
```

<a id="sym-1108299"></a>

## FTextureEditorToolkit::GetDocumentationLink

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 229 · function

```
FString FTextureEditorToolkit::GetDocumentationLink() const
```

AST · строки 229–232

```
231 Возвращает FString(TEXT("Engine/Content/Types/Textures/Properties/Interface"))
```

<a id="sym-1108300"></a>

## FTextureEditorToolkit::RegisterTabSpawners

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 235 · function

```
void FTextureEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 235–263

```
237 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_TextureEditor", "Texture Editor"))
238 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
240 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
242 Вызывает InTabManager->RegisterTabSpawner(ViewportTabId, FOnSpawnTab::CreateSP(this, &FTextureEditorToolkit::HandleTabSpawnerSpawnViewport)) .SetDisplayName(LOCTEXT("ViewportTab", "Viewport")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports")) .SetReadOnlyBehavior(ETabReadOnlyBehavior::Custom)
248 Вызывает InTabManager->RegisterTabSpawner(PropertiesTabId, FOnSpawnTab::CreateSP(this, &FTextureEditorToolkit::HandleTabSpawnerSpawnProperties)) .SetDisplayName(LOCTEXT("PropertiesTab", "Details") ) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")) .SetReadOnlyBehavior(ETabReadOnlyBehavior::Custom)
254 Вызывает InTabManager->RegisterTabSpawner(OodleTabId, FOnSpawnTab::CreateSP(this, &FTextureEditorToolkit::HandleTabSpawnerSpawnOodle)) .SetDisplayName(LOCTEXT("OodleTab", "Oodle")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
259 Вызывает InTabManager->RegisterTabSpawner(PlatformsTabId, FOnSpawnTab::CreateSP(this, &FTextureEditorToolkit::HandleTabSpawnerSpawnPlatforms)) .SetDisplayName(LOCTEXT("PlatformsTab", "Platforms")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
```

<a id="sym-1108301"></a>

## FTextureEditorToolkit::UnregisterTabSpawners

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 266 · function

```
void FTextureEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 266–274

```
268 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
270 Вызывает InTabManager->UnregisterTabSpawner(ViewportTabId)
271 Вызывает InTabManager->UnregisterTabSpawner(PropertiesTabId)
272 Вызывает InTabManager->UnregisterTabSpawner(OodleTabId)
273 Вызывает InTabManager->UnregisterTabSpawner(PlatformsTabId)
```

<a id="sym-1108302"></a>

## FTextureEditorToolkit::InitTextureEditor

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 277 · function

```
void FTextureEditorToolkit::InitTextureEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

AST · строки 277–430

```
279 Вызывает FReimportManager::Instance()->OnPreReimport().AddRaw(this, &FTextureEditorToolkit::HandleReimportManagerPreReimport)
280 Вызывает FReimportManager::Instance()->OnPostReimport().AddRaw(this, &FTextureEditorToolkit::HandleReimportManagerPostReimport)
281 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.AddRaw(this, &FTextureEditorToolkit::HandleAssetPostImport)
283 Записывает в Texture значение CastChecked<UTexture>(ObjectToEdit)
287 Вызывает Texture->BlockOnAnyAsyncBuild()
290 Вызывает Texture->SetFlags(RF_Transactional)
291 Вызывает GEditor->RegisterForUndo(this)
293 Записывает в CustomEncoding значение MakeShared<FTextureEditorCustomEncode>(FTextureEditorCustomEncode())
295 Вызывает check( CustomEncoding->bUseCustomEncode == false )
298 Вызывает check(Texture->TextureEditorCustomEncoding == nullptr)
302 Записывает в Texture->TextureEditorCustomEncoding значение CustomEncoding
305 Записывает в bIsRedChannel значение true
306 Записывает в bIsGreenChannel значение true
307 Записывает в bIsBlueChannel значение true
308 Записывает в bIsAlphaChannel значение false
310 Записывает в ExposureBias значение 0
312 Записывает в bIsVolumeTexture значение IsVolumeTexture()
314 Выбор ветви — switch (Texture->CompressionSettings)
316   Ветка default
317     Записывает в bIsAlphaChannel значение !Texture->CompressionNoAlpha
318     Выходит из ближайшего цикла или switch — break;
319   Ветка TC_Normalmap
320   Ветка TC_Grayscale
321   Ветка TC_Displacementmap
322   Ветка TC_VectorDisplacementmap
323   Ветка TC_DistanceFieldFont
324     Записывает в bIsAlphaChannel значение false
325     Выходит из ближайшего цикла или switch — break;
332 Если (Texture->GetTextureClass() == ETextureClass::RenderTarget)
334   Записывает в bIsAlphaChannel значение false
337 Записывает в bIsDesaturation значение false
339 Записывает в PreviewEffectiveTextureWidth значение 0
340 Записывает в PreviewEffectiveTextureHeight значение 0
342 Записывает в SpecifiedMipLevel значение 0
343 Записывает в bUseSpecifiedMipLevel значение false
345 Записывает в SpecifiedLayer значение 0
347 Записывает в SpecifiedSlice значение 0
348 Записывает в bUseSpecifiedSlice значение false
350 Записывает в SpecifiedFace значение 0
351 Записывает в bUseSpecifiedFace значение false
354 Объявляет — const UTextureEditorSettings& Settings = *GetDefault<UTextureEditorSettings>();
355 Записывает в ZoomMode значение Settings.ZoomMode
356 Записывает в VolumeViewMode значение Settings.VolumeViewMode
357 Записывает в CubemapViewMode значение Settings.CubemapViewMode
358 Записывает в Sampling значение Settings.Sampling
360 Вызывает ResetOrientation()
361 Записывает в Zoom значение 1.0f
364 Вызывает FTextureEditorCommands::Register()
366 Вызывает BindCommands()
367 Вызывает CreateInternalWidgets()
369 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_TextureEditor_Layout_v7") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->AddTab(ViewportTabId, ETabState::OpenedTab) ->SetHideTabWell(true) ->SetSizeCoefficient(0.9f) ) ) ->Split ( FTabManager::NewStack() ->AddTab(PropertiesTabId, ETabState::OpenedTab) ->AddTab(OodleTabId, ETabState::OpenedTab) ->AddTab(PlatformsTabId, ETabState::OpenedTab) ->SetForegroundTab(PropertiesTabId) ->SetSizeCoefficient(0.33f) ) );
397 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
398 Объявляет — const bool bCreateDefaultToolbar = true;
400 Вызывает FAssetEditorToolkit::InitAssetEditor(Mode, InitToolkitHost, TextureEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, ObjectToEdit)
402 Объявляет — ITextureEditorModule* TextureEditorModule = &FModuleManager::LoadModuleChecked<ITextureEditorModule>("TextureEditor");
403 Вызывает AddMenuExtender(TextureEditorModule->GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
405 Вызывает TexturePropertiesWidget->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateLambda([this] { return GetOpenMethod() == EAssetOpenMethod::Edit; }))
410 Вызывает ExtendToolBar()
412 Вызывает RegenerateMenusAndToolbars()
419 Записывает в Texture->CompressFinal значение ( Texture->Source.IsValid() && ( Texture->Source.GetTotalTopMipPixelCount() <= (int64)4096*4096 ) )
421 Вызывает PostTextureRecode()
```

<a id="sym-1108303"></a>

## FTextureEditorToolkit::InitTextureEditor::__anon25f848db0202

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 406 · function

```
FTextureEditorToolkit::InitTextureEditor::__anon25f848db0202
```

Лямбда AST · строки 406–408

```
405 Захват лямбды — [this]
407 Возвращает GetOpenMethod() == EAssetOpenMethod::Edit
```

<a id="sym-1108304"></a>

## FTextureEditorToolkit::CalculateTextureDimensions

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 436 · function

```
void FTextureEditorToolkit::CalculateTextureDimensions(int32 & OutWidth,int32 & OutHeight,int32 & OutDepth,int32 & OutArraySize,bool bInIncludeBorderSize) const
```

AST · строки 436–511

```
438 Записывает в OutWidth значение static_cast<int32>(Texture->GetSurfaceWidth())
439 Записывает в OutHeight значение static_cast<int32>(Texture->GetSurfaceHeight())
440 Записывает в OutDepth значение static_cast<int32>(Texture->GetSurfaceDepth())
441 Записывает в OutArraySize значение IsArrayTexture() ? (IsCubeTexture() ? Texture->GetSurfaceArraySize() / 6 : Texture->GetSurfaceArraySize()) : 0
442 Объявляет — const int32 BorderSize = GetDefault<UTextureEditorSettings>()->TextureBorderEnabled ? 1 : 0;
445 Если (UTexture2D* Texture2D = Cast<UTexture2D>(Texture))
448   Если (Texture2D->Availability == ETextureAvailability::CPU && Texture2D->IsAsyncCacheComplete())
451     Если (UTexture2D* CpuTexture = Texture2D->GetCPUCopyTexture())
453       Записывает в OutWidth значение CpuTexture->GetSurfaceWidth()
454       Записывает в OutHeight значение CpuTexture->GetSurfaceHeight()
455       Записывает в OutDepth значение 1
456       Записывает в OutArraySize значение 0
461 Если (!PreviewEffectiveTextureWidth || !PreviewEffectiveTextureHeight)
463   Записывает в OutWidth значение 0
464   Записывает в OutHeight значение 0
465   Записывает в OutDepth значение 0
466   Записывает в OutArraySize значение 0
467   Завершает вызов без значения
471 Объявляет — const ETextureEditorZoomMode CurrentZoomMode = GetZoomMode();
472 Если (CurrentZoomMode == ETextureEditorZoomMode::Fit || CurrentZoomMode == ETextureEditorZoomMode::Fill)
474   Объявляет — const int32 MaxWidth = FMath::Max(TextureViewport->GetViewport()->GetSizeXY().X - 2 * BorderSize, 0);
475   Объявляет — const int32 MaxHeight = FMath::Max(TextureViewport->GetViewport()->GetSizeXY().Y - 2 * BorderSize, 0);
477   Если (IsVolumeTexture() && GetVolumeViewMode() == ETextureEditorVolumeViewMode::TextureEditorVolumeViewMode_VolumeTrace)
479     Записывает в OutWidth значение OutHeight = FMath::Min(MaxWidth, MaxHeight)
481   Иначе
481     Если (MaxWidth * PreviewEffectiveTextureHeight < MaxHeight * PreviewEffectiveTextureWidth)
483       Записывает в OutWidth значение MaxWidth
484       Записывает в OutHeight значение FMath::DivideAndRoundNearest(OutWidth * PreviewEffectiveTextureHeight, PreviewEffectiveTextureWidth)
486     Иначе
488       Записывает в OutHeight значение MaxHeight
489       Записывает в OutWidth значение FMath::DivideAndRoundNearest(OutHeight * PreviewEffectiveTextureWidth, PreviewEffectiveTextureHeight)
494   Если (CurrentZoomMode == ETextureEditorZoomMode::Fit && (PreviewEffectiveTextureWidth < OutWidth || PreviewEffectiveTextureHeight < OutHeight))
496     Записывает в OutWidth значение PreviewEffectiveTextureWidth
497     Записывает в OutHeight значение PreviewEffectiveTextureHeight
500 Иначе
502   Записывает в OutWidth значение static_cast<int32>(PreviewEffectiveTextureWidth * Zoom)
503   Записывает в OutHeight значение static_cast<int32>(PreviewEffectiveTextureHeight * Zoom)
506 Если (bInIncludeBorderSize)
508   Обновляет OutWidth операцией += с 2 * BorderSize
509   Обновляет OutHeight операцией += с 2 * BorderSize
```

<a id="sym-1108305"></a>

## FTextureEditorToolkit::GetColourChannelBlendMode

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 514 · function

```
ESimpleElementBlendMode FTextureEditorToolkit::GetColourChannelBlendMode() const
```

AST · строки 514–534

```
516 Если (Texture && (Texture->CompressionSettings == TC_Grayscale || Texture->CompressionSettings == TC_Alpha))
518   Возвращает SE_BLEND_Opaque
522 Объявляет — uint32 Result = (uint32)SE_BLEND_RGBA_MASK_START;
523 Обновляет Result операцией += с bIsRedChannel ? (1 << 0) : 0
524 Обновляет Result операцией += с bIsGreenChannel ? (1 << 1) : 0
525 Обновляет Result операцией += с bIsBlueChannel ? (1 << 2) : 0
526 Обновляет Result операцией += с bIsAlphaChannel ? (1 << 3) : 0
529 Объявляет — const int32 NumColorChannelsActive = (bIsRedChannel ? 1 : 0) + (bIsGreenChannel ? 1 : 0) + (bIsBlueChannel ? 1 : 0);
530 Объявляет — const bool bIsDesaturationLocal = bIsDesaturation ? true : (NumColorChannelsActive==1);
531 Обновляет Result операцией += с bIsDesaturationLocal ? (1 << 4) : 0
533 Возвращает (ESimpleElementBlendMode)Result
```

<a id="sym-1108306"></a>

## FTextureEditorToolkit::IsFitToViewport

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 536 · function

```
bool FTextureEditorToolkit::IsFitToViewport() const
```

Возвращает результат IsCurrentZoomMode с аргументами ETextureEditorZoomMode::Fit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–539

```
538 Возвращает IsCurrentZoomMode(ETextureEditorZoomMode::Fit)
```

<a id="sym-1108307"></a>

## FTextureEditorToolkit::IsFillToViewport

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 541 · function

```
bool FTextureEditorToolkit::IsFillToViewport() const
```

Возвращает результат IsCurrentZoomMode с аргументами ETextureEditorZoomMode::Fill. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–544

```
543 Возвращает IsCurrentZoomMode(ETextureEditorZoomMode::Fill)
```

<a id="sym-1108308"></a>

## FTextureEditorToolkit::GetMipLevel

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 546 · function

```
int32 FTextureEditorToolkit::GetMipLevel() const
```

AST · строки 546–549

```
548 Возвращает GetUseSpecifiedMip() ? SpecifiedMipLevel : -1
```

<a id="sym-1108309"></a>

## FTextureEditorToolkit::GetLayer

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 551 · function

```
int32 FTextureEditorToolkit::GetLayer() const
```

AST · строки 551–554

```
553 Возвращает SpecifiedLayer
```

<a id="sym-1108310"></a>

## FTextureEditorToolkit::GetSlice

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 556 · function

```
int32 FTextureEditorToolkit::GetSlice() const
```

AST · строки 556–559

```
558 Возвращает GetUseSpecifiedSlice() ? HandleSliceEntryBoxValue().Get(-1) : -1
```

<a id="sym-1108311"></a>

## FTextureEditorToolkit::GetFace

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 561 · function

```
int32 FTextureEditorToolkit::GetFace() const
```

AST · строки 561–564

```
563 Возвращает GetUseSpecifiedFace() ? SpecifiedFace : -1
```

<a id="sym-1108312"></a>

## FTextureEditorToolkit::GetTexture

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 566 · function

```
UTexture * FTextureEditorToolkit::GetTexture() const
```

AST · строки 566–569

```
568 Возвращает Texture
```

<a id="sym-1108313"></a>

## FTextureEditorToolkit::HasValidTextureResource

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 572 · function

```
bool FTextureEditorToolkit::HasValidTextureResource() const
```

AST · строки 572–575

```
574 Возвращает Texture != nullptr && Texture->GetResource() != nullptr
```

<a id="sym-1108314"></a>

## FTextureEditorToolkit::GetUseSpecifiedMip

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 578 · function

```
bool FTextureEditorToolkit::GetUseSpecifiedMip() const
```

AST · строки 578–593

```
580 Если (GetMaxMipLevel().Get(MIPLEVEL_MAX) > 0)
582   Если (HandleMipLevelCheckBoxIsEnabled())
584     Возвращает bUseSpecifiedMipLevel
588   Возвращает true
592 Возвращает false
```

<a id="sym-1108315"></a>

## FTextureEditorToolkit::GetUseSpecifiedSlice

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 595 · function

```
bool FTextureEditorToolkit::GetUseSpecifiedSlice() const
```

AST · строки 595–598

```
597 Возвращает HandleSliceCheckBoxIsEnabled() && bUseSpecifiedSlice
```

<a id="sym-1108316"></a>

## FTextureEditorToolkit::GetUseSpecifiedFace

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 600 · function

```
bool FTextureEditorToolkit::GetUseSpecifiedFace() const
```

AST · строки 600–603

```
602 Возвращает bUseSpecifiedFace
```

<a id="sym-1108317"></a>

## FTextureEditorToolkit::GetCustomZoomLevel

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 605 · function

```
double FTextureEditorToolkit::GetCustomZoomLevel() const
```

AST · строки 605–608

```
607 Возвращает Zoom
```

<a id="sym-1108318"></a>

## FTextureEditorToolkit::PopulateQuickInfo

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 611 · function

```
void FTextureEditorToolkit::PopulateQuickInfo()
```

AST · строки 611–1207

```
613 Вызывает check( Texture != nullptr )
615 Если (Texture->IsDefaultTexture())
617   Вызывает ImportedText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_Imported_NA", "Imported: Computing..."))
618   Вызывает CurrentText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_Displayed_NA", "Displayed: Computing..."))
619   Вызывает MaxInGameText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_MaxInGame_NA", "Max In-Game: Computing..."))
620   Вызывает SizeText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_ResourceSize_NA", "Resource Size: Computing..."))
621   Вызывает MethodText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_Method_NA", "Method: Computing..."))
622   Вызывает LODBiasText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_LODBias_NA", "Combined LOD Bias: Computing..."))
623   Вызывает FormatText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_Format_NA", "Format: Computing..."))
624   Вызывает NumMipsText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_NumMips_NA", "Number of Mips: Computing..."))
625   Вызывает HasAlphaChannelText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_HasAlphaChannel_NA", "Format Supports Alpha: Computing..."))
626   Вызывает EncodeSpeedText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_EncodeSpeed_Computing", "Encode Speed: Computing..."))
627   Вызывает SceneCaptureSizeText->SetText(FText())
628   Вызывает SceneCaptureNameText->SetText(FText())
629   Завершает вызов без значения
632 Объявляет — FTexturePlatformData** PlatformDataPtr = Texture->GetRunningPlatformData();
633 Если (PlatformDataPtr && PlatformDataPtr[0])
635   Объявляет — FTexturePlatformData* PlatformData = PlatformDataPtr[0];
636   Объявляет — FTexturePlatformData::FTextureEncodeResultMetadata const& ResultMetadata = PlatformData->ResultMetadata;
637   Если (ResultMetadata.bIsValid == false)
639     Вызывает EncodeSpeedText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_EncodeSpeed_NA", "Encode Speed: N/A"))
641     Объявляет — FText OodleInfoMissing = NSLOCTEXT("TextureEditor", "QuickInfo_Oodle_Missing", "<Metadata Missing>");
642     Вызывает OodleEncoderText->SetText(OodleInfoMissing)
643     Вызывает OodleEncodeSpeedText->SetText(OodleInfoMissing)
644     Вызывает OodleRDOText->SetText(OodleInfoMissing)
645     Вызывает OodleEffortText->SetText(OodleInfoMissing)
646     Вызывает OodleTilingText->SetText(OodleInfoMissing)
647     Вызывает OodleRDOSourceText->SetText(OodleInfoMissing)
649     Вызывает OodleRDOText->SetVisibility(EVisibility::Hidden)
650     Вызывает OodleEffortText->SetVisibility(EVisibility::Hidden)
651     Вызывает OodleTilingText->SetVisibility(EVisibility::Hidden)
652     Вызывает OodleRDOSourceText->SetVisibility(EVisibility::Hidden)
654     Вызывает OodleRDOEnabledLabel->SetVisibility(EVisibility::Hidden)
655     Вызывает OodleRDOSourceLabel->SetVisibility(EVisibility::Hidden)
656     Вызывает OodleEffortLabel->SetVisibility(EVisibility::Hidden)
657     Вызывает OodleTilingLabel->SetVisibility(EVisibility::Hidden)
659   Иначе
665     Объявляет — bool AlreadyHaveResults = false;
666     Если (PlatformData->DerivedDataKey.GetIndex() == OodleCompressedPreviewDDCKey.GetIndex())
668       Если (PlatformData->DerivedDataKey.IsType<FString>())
670         Если (PlatformData->DerivedDataKey.Get<FString>() == OodleCompressedPreviewDDCKey.Get<FString>())
672           Записывает в AlreadyHaveResults значение true
675       Иначе
677         Если (*PlatformData->DerivedDataKey.Get<UE::DerivedData::FCacheKeyProxy>().AsCacheKey() == *OodleCompressedPreviewDDCKey.Get<UE::DerivedData::FCacheKeyProxy>().AsCacheKey())
679           Записывает в AlreadyHaveResults значение true
684     Если (AlreadyHaveResults == false)
686       Если (bEstimateCompressionEnabled)
688         Записывает в OutstandingEstimation значение PlatformData->LaunchEstimateOnDiskSizeTask(OodleCompressor, OodleCompressionLevel, CompressionBlockSize, Texture->GetPathName())
693       Вызывает PlatformTextureFormatList.Empty()
695       Объявляет — ITextureFormatManagerModule* TFMM = FModuleManager::GetModulePtr<ITextureFormatManagerModule>("TextureFormat");
696       Объявляет — ITargetPlatformManagerModule* TPM = GetTargetPlatformManager();
697       Если (TPM)
699         Перебор — for (FName PlatformName : AvailablePlatformNames)
701           Объявляет — ITargetPlatform* TargetPlatform = TPM->FindTargetPlatform(PlatformName);
702           Если (TargetPlatform)
704             Объявляет — TArray<TArray<FTextureBuildSettings>> Settings;
705             Вызывает Texture->GetTargetPlatformBuildSettings(TargetPlatform, Settings)
707             Если ( Settings.IsEmpty() || Settings[0].IsEmpty() )
709               Переходит к следующей итерации — continue;
712             Объявляет — FTextureBuildSettings& BuildSettings = Settings[0][0];
713             Объявляет — FName TextureFormatName = UE::TextureBuildUtilities::TextureFormatRemovePlatformPrefixFromName(BuildSettings.TextureFormatName);
715             Объявляет — ITextureFormat const* TextureFormat = TFMM->FindTextureFormat(BuildSettings.TextureFormatName);
716             Если (TextureFormat)
718               Объявляет — TSharedPtr<FPlatformTextureFormats> Formats = MakeShared<FPlatformTextureFormats>();
719               Записывает в Formats->PlatformName значение PlatformName
720               Записывает в Formats->TextureFormatName значение TextureFormatName
721               Записывает в Formats->PixelFormat_AlphaTrue значение TextureFormat->GetEncodedPixelFormat(BuildSettings, true)
722               Записывает в Formats->PixelFormat_AlphaFalse значение TextureFormat->GetEncodedPixelFormat(BuildSettings, false)
723               Записывает в Formats->bKnowAlphaTransparency значение BuildSettings.bKnowAlphaTransparency
724               Записывает в Formats->bHasTransparentAlpha значение BuildSettings.bHasTransparentAlpha
728               Если (Texture->VirtualTextureStreaming)
732                 Записывает в Formats->bIsVirtual значение true
734               Иначе
736                 Записывает в Formats->bIsVirtual значение false
738                 Объявляет — FTextureEngineParameters EngineParameters;
739                 Объявляет — FEncodedTextureDescription TextureDescription;
740                 Объявляет — FEncodedTextureExtendedData TextureExtendedData;
741                 Объявляет — bool bHaveEncodedTextureDescription = BuildSettings.GetEncodedTextureDescriptionFromSourceMips( &TextureDescription, TextureFormat, Texture->Source.GetSizeX(), Texture->Source.GetSizeY(), Texture->Source.GetNumSlices(), Texture->Source.GetNumMips(), Formats->bHasTransparentAlpha);
746                 Если (bHaveEncodedTextureDescription)
748                   Если (BuildSettings.TilerEvenIfNotSharedLinear)
750                     Записывает в TextureExtendedData значение BuildSettings.TilerEvenIfNotSharedLinear->GetExtendedDataForTexture(TextureDescription, BuildSettings.LODBias)
752                   Иначе
754                     Вызывает TextureDescription.GetLinearMipSizesInBytes(TextureExtendedData.MipSizesInBytes)
757                   Объявляет — const UTextureLODSettings* LODSettings = UDeviceProfileManager::Get().FindProfile(TargetPlatform->CookingDeviceProfileName())->GetTextureLODSettings();
759                   Объявляет — int32 FirstMipToSerialize = LODSettings->CalculateLODBias( TextureDescription.TopMipSizeX, TextureDescription.TopMipSizeY, Texture->GetMinTextureSize(), Texture->GetMaxTextureSize(), Texture->LODGroup, Texture->LODBias, 0, Texture->MipGenSettings, false, Texture->IsStreamable());
763                   Объявляет — int32 StrippedNumMips = TextureDescription.NumMips;
764                   Объявляет — const int32 LastMip = FMath::Max(StrippedNumMips - 1, 0);
765                   Объявляет — const int32 FirstMipTailMip = StrippedNumMips - TextureExtendedData.NumMipsInTail;
766                   Вызывает check(FirstMipTailMip >= 0)
767                   Записывает в FirstMipToSerialize значение FMath::Clamp(FirstMipToSerialize, 0, TextureExtendedData.NumMipsInTail > 0 ? FirstMipTailMip : LastMip)
768                   Записывает в StrippedNumMips значение FMath::Max(0, StrippedNumMips - FirstMipToSerialize)
771                   Объявляет — int32 NumNonStreamingMips = TextureDescription.GetNumNonStreamingMips(&TextureExtendedData, EngineParameters);
772                   Записывает в NumNonStreamingMips значение FMath::Min(NumNonStreamingMips, StrippedNumMips)
773                   Объявляет — int32 FirstInlineMip = StrippedNumMips - NumNonStreamingMips;
774                   Объявляет — int32 OptionalMipCount = 0;
776                   Если (StrippedNumMips > 0 )
778                     Объявляет — const int32 FirstMipWidth = TextureDescription.GetMipWidth(FirstMipToSerialize);
779                     Объявляет — const int32 FirstMipHeight = TextureDescription.GetMipHeight(FirstMipToSerialize);
781                     Записывает в OptionalMipCount значение LODSettings->CalculateNumOptionalMips(Texture->LODGroup, FirstMipWidth, FirstMipHeight, StrippedNumMips, FirstInlineMip, Texture->MipGenSettings)
784                     Вызывает check(OptionalMipCount <= FirstInlineMip)
787                   Записывает в Formats->LODBias значение FirstMipToSerialize
788                   Записывает в Formats->NumMips_TotalAfterLOD значение TextureDescription.NumMips - FirstMipToSerialize
789                   Записывает в Formats->Width значение TextureDescription.GetMipWidth(FirstMipToSerialize)
790                   Записывает в Formats->Height значение TextureDescription.GetMipHeight(FirstMipToSerialize)
791                   Записывает в Formats->NumMips_Tail значение TextureExtendedData.NumMipsInTail
794                   Объявляет — const int32 OptionalMipsEndAt = Formats->LODBias + OptionalMipCount;
795                   Объявляет — const int32 InlineMipsStartAt = Formats->LODBias + FirstInlineMip;
796                   Объявляет — const int32 NumAddressableMips = TextureDescription.NumMips - ((TextureExtendedData.NumMipsInTail > 0) ? (TextureExtendedData.NumMipsInTail - 1) : 0);
798                   Объявляет — int32 MipIndex = Formats->LODBias;
799                   Цикл — for (; MipIndex < OptionalMipsEndAt; MipIndex++)
801                     Обновляет Formats->MipChainSizeInBytes_Optional операцией += с TextureExtendedData.MipSizesInBytes[MipIndex]
802                     Операция — Formats->NumMips_Optional++
805                   Цикл — for (; MipIndex < InlineMipsStartAt; MipIndex++)
807                     Операция — Formats->NumMips_Streaming++
808                     Обновляет Formats->MipChainSizeInBytes_Streaming операцией += с TextureExtendedData.MipSizesInBytes[MipIndex]
811                   Цикл — for (; MipIndex < NumAddressableMips; MipIndex++)
813                     Обновляет Formats->MipChainSizeInBytes_Inline операцией += с TextureExtendedData.MipSizesInBytes[MipIndex]
816                   Записывает в Formats->MipSizesInBytes значение MoveTemp(TextureExtendedData.MipSizesInBytes)
820               Вызывает PlatformTextureFormatList.Add(Formats)
826       Вызывает PlatformTextureFormatsWidget->RebuildList()
830       Записывает в OodleCompressedPreviewDDCKey значение PlatformDataPtr[0]->DerivedDataKey
834     Если (OutstandingEstimation.IsValid())
836       Если (OutstandingEstimation.IsReady())
838         Объявляет — TTuple<uint64, uint64> Result = OutstandingEstimation.Get();
840         Вызывает OodleEstimateRaw->SetText(FText::AsMemory(Result.Get<1>()))
841         Вызывает OodleEstimateCompressed->SetText(FText::AsMemory(Result.Get<0>()))
843         Записывает в OutstandingEstimation значение TFuture<TTuple<uint64, uint64>>()
845       Иначе
847         Вызывает OodleEstimateRaw->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_Oodle_Working", "Working..."))
848         Вызывает OodleEstimateCompressed->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_Oodle_Working", "Working..."))
852     Вызывает OodleEncoderText->SetText(FText::FromName(ResultMetadata.Encoder))
854     Если (ResultMetadata.bSupportsEncodeSpeed == false)
856       Вызывает EncodeSpeedText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_EncodeSpeed_Unsup", "Encode Speed: Unsupported"))
857       Вызывает OodleEncodeSpeedText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_Oodle_SpeedUnsup", "Unsupported"))
859       Объявляет — FText OodleInfoNA = NSLOCTEXT("TextureEditor", "QuickInfo_Oodle_NA", "N/A");
860       Вызывает OodleRDOText->SetText(OodleInfoNA)
861       Вызывает OodleEffortText->SetText(OodleInfoNA)
862       Вызывает OodleTilingText->SetText(OodleInfoNA)
863       Вызывает OodleRDOSourceText->SetText(OodleInfoNA)
865       Вызывает OodleRDOText->SetVisibility(EVisibility::Hidden)
866       Вызывает OodleEffortText->SetVisibility(EVisibility::Hidden)
867       Вызывает OodleTilingText->SetVisibility(EVisibility::Hidden)
868       Вызывает OodleRDOSourceText->SetVisibility(EVisibility::Hidden)
870       Вызывает OodleRDOEnabledLabel->SetVisibility(EVisibility::Hidden)
871       Вызывает OodleRDOSourceLabel->SetVisibility(EVisibility::Hidden)
872       Вызывает OodleEffortLabel->SetVisibility(EVisibility::Hidden)
873       Вызывает OodleTilingLabel->SetVisibility(EVisibility::Hidden)
876     Иначе
878       Вызывает OodleRDOText->SetVisibility(EVisibility::Visible)
879       Вызывает OodleEffortText->SetVisibility(EVisibility::Visible)
880       Вызывает OodleTilingText->SetVisibility(EVisibility::Visible)
881       Вызывает OodleRDOSourceText->SetVisibility(EVisibility::Visible)
883       Вызывает OodleRDOEnabledLabel->SetVisibility(EVisibility::Visible)
884       Вызывает OodleRDOSourceLabel->SetVisibility(EVisibility::Visible)
885       Вызывает OodleEffortLabel->SetVisibility(EVisibility::Visible)
886       Вызывает OodleTilingLabel->SetVisibility(EVisibility::Visible)
888       Если (ResultMetadata.bWasEditorCustomEncoding)
890         Вызывает EncodeSpeedText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_EncodeSpeed_Custom", "Encode Speed: Custom"))
891         Вызывает OodleEncodeSpeedText->SetText(NSLOCTEXT("TextureEditor", "QuickInfoDetails_EncodeSpeed_Custom", "Custom"))
893       Иначе
895         Вызывает EncodeSpeedText->SetText( ResultMetadata.EncodeSpeed == (uint8)ETextureEncodeSpeed::Fast ? NSLOCTEXT("TextureEditor", "QuickInfo_EncodeSpeed_Fast", "Encode Speed: Fast") : NSLOCTEXT("TextureEditor", "QuickInfo_EncodeSpeed_Final", "Encode Speed: Final") )
900         Вызывает OodleEncodeSpeedText->SetText( ResultMetadata.EncodeSpeed == (uint8)ETextureEncodeSpeed::Fast ? NSLOCTEXT("TextureEditor", "QuickInfoDetails_EncodeSpeed_Fast", "Fast") : NSLOCTEXT("TextureEditor", "QuickInfoDetails_EncodeSpeed_Final", "Final") )
907       Если (ResultMetadata.OodleRDO == 0)
909         Объявляет — const FResolvedTextureEncodingSettings& Settings = FResolvedTextureEncodingSettings::Get();
910         Объявляет — const bool bDisabledGlobally = ResultMetadata.EncodeSpeed == (uint8)ETextureEncodeSpeed::Fast ? !Settings.Project.bFastUsesRDO : !Settings.Project.bFinalUsesRDO;
912         Вызывает OodleRDOText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_Oodle_RDODisable", "Disabled"))
913         Если (ResultMetadata.bWasEditorCustomEncoding)
915           Вызывает OodleRDOSourceText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_Oodle_RDOSource_Custom", "Custom"))
917         Иначе
917           Если (bDisabledGlobally)
919             Вызывает OodleRDOSourceText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_Oodle_RDOSourceDisableSettings", "Disabled By Project Settings"))
921           Иначе
923             Если (ResultMetadata.RDOSource == FTexturePlatformData::FTextureEncodeResultMetadata::OodleRDOSource::Default)
925               Вызывает OodleRDOSourceText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_Oodle_RDOSourceDisableLCA_Default", "Disabled By Project (Lossy Compression Amount)"))
927             Иначе
927               Если (ResultMetadata.RDOSource == FTexturePlatformData::FTextureEncodeResultMetadata::OodleRDOSource::Texture)
929                 Вызывает OodleRDOSourceText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_Oodle_RDOSourceDisableLCA_Texture", "Disabled By Texture (Lossy Compression Amount)"))
931               Иначе
931                 Если (ResultMetadata.RDOSource == FTexturePlatformData::FTextureEncodeResultMetadata::OodleRDOSource::LODGroup)
933                   Вызывает OodleRDOSourceText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_Oodle_RDOSourceDisableLCA_LODGroup", "Disabled By LODGroup (Lossy Compression Amount)"))
937       Иначе
939         Вызывает OodleRDOText->SetText(FText::AsNumber(ResultMetadata.OodleRDO))
941         Если (ResultMetadata.bWasEditorCustomEncoding)
943           Вызывает OodleRDOSourceText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_Oodle_RDOSource_Custom", "Custom"))
945         Иначе
945           Если (ResultMetadata.RDOSource == FTexturePlatformData::FTextureEncodeResultMetadata::OodleRDOSource::Default)
947             Вызывает OodleRDOSourceText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_Oodle_RDOSource_Default", "Project (Lambda)"))
949           Иначе
949             Если (ResultMetadata.RDOSource == FTexturePlatformData::FTextureEncodeResultMetadata::OodleRDOSource::Texture)
951               Вызывает OodleRDOSourceText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_Oodle_RDOSource_Texture", "Texture (Lossy Compression Amount)"))
953             Иначе
953               Если (ResultMetadata.RDOSource == FTexturePlatformData::FTextureEncodeResultMetadata::OodleRDOSource::LODGroup)
955                 Вызывает OodleRDOSourceText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_Oodle_RDOSource_LODGroup", "LODGroup (Lossy Compression Amount)"))
959       Объявляет — UEnum* EncodeEffortEnum = StaticEnum<ETextureEncodeEffort>();
960       Вызывает OodleEffortText->SetText(FText::AsCultureInvariant(EncodeEffortEnum->GetNameStringByValue(ResultMetadata.OodleEncodeEffort)))
962       Объявляет — UEnum* UniversalTilingEnum = StaticEnum<ETextureUniversalTiling>();
963       Вызывает OodleTilingText->SetText(FText::AsCultureInvariant(UniversalTilingEnum->GetNameStringByValue(ResultMetadata.OodleUniversalTiling)))
967   Если (Texture->Source.IsValid() && Texture->Source.HasLayerColorInfo())
972     Объявляет — TArray<FTextureSourceLayerColorInfo> LayerColorInfo;
973     Вызывает Texture->Source.GetLayerColorInfo(LayerColorInfo)
975     Объявляет — FImageView View(&LayerColorInfo[0].ColorMin, 1, 1);
977     Объявляет — bool bSourceAlphaDetected = FImageCore::DetectAlphaChannel(View);
978     Вызывает SourceMipsAlphaDetectedText->SetText(FText::Format(NSLOCTEXT("TextureEditor", "QuickInfo_SourceAlphaDetected", "Source Alpha Detected: {0}"), bSourceAlphaDetected ? NSLOCTEXT("TextureEditor", "True", "True") : NSLOCTEXT("TextureEditor", "False", "False")))
980     Вызывает DetectSourceAlphaButton->SetVisibility(EVisibility::Collapsed)
982   Иначе
984     Вызывает SourceMipsAlphaDetectedText->SetText(FText::Format(NSLOCTEXT("TextureEditor", "QuickInfo_SourceAlphaDetected", "Source Alpha Detected: {0}"), NSLOCTEXT("TextureEditor", "Unknown", "Unknown")))
986     Вызывает DetectSourceAlphaButton->SetVisibility(Texture->Source.IsValid() ? EVisibility::Visible : EVisibility::Collapsed)
990 Объявляет — UTexture2D* Texture2D = Cast<UTexture2D>(Texture);
993 Объявляет — const bool bIsVolume = IsVolumeTexture();
994 Объявляет — const bool bIsArray = IsArrayTexture();
995 Объявляет — const bool bIsCube = IsCubeTexture();
997 Объявляет — const int32 SurfaceWidth = static_cast<int32>(Texture->GetSurfaceWidth());
998 Объявляет — const int32 SurfaceHeight = static_cast<int32>(Texture->GetSurfaceHeight());
999 Объявляет — const int32 SurfaceDepth = static_cast<int32>(Texture->GetSurfaceDepth());
1000 Объявляет — const int32 NumSurfaces = Texture->GetSurfaceArraySize();
1001 Объявляет — const int32 ArraySize = bIsArray ? (bIsCube ? NumSurfaces / 6 : NumSurfaces) : 0;
1005 Объявляет — const int32 ImportedWidth = Texture->Source.IsValid() ? Texture->Source.GetSizeX() : SurfaceWidth;
1006 Объявляет — const int32 ImportedHeight = Texture->Source.IsValid() ? Texture->Source.GetSizeY() : SurfaceHeight;
1007 Объявляет — const int32 ImportedDepth = Texture->Source.IsValid() ? (bIsVolume ? Texture->Source.GetNumSlices() : 0) : SurfaceDepth;
1009 Объявляет — const int32 ImportedNumBlocks = Texture->Source.GetNumBlocks();
1010 Объявляет — const FIntPoint ImportedSizeInBlocks = Texture->Source.GetSizeInBlocks();
1012 Объявляет — const FStreamableRenderResourceState SRRState = Texture->GetStreamableResourceState();
1013 Объявляет — const int32 ActualMipBias = SRRState.IsValid() ? (SRRState.ResidentFirstLODIdx() + SRRState.AssetLODBias) : Texture->GetCachedLODBias();
1015 Объявляет — const int32 MipLevel = ActualMipBias + FMath::Max(GetMipLevel(), 0);
1016 Записывает в PreviewEffectiveTextureWidth значение SurfaceWidth ? FMath::Max(SurfaceWidth >> MipLevel, 1) : 0
1017 Записывает в PreviewEffectiveTextureHeight значение SurfaceHeight ? FMath::Max(SurfaceHeight >> MipLevel, 1) : 0
1018 Объявляет — const int32 PreviewEffectiveTextureDepth = SurfaceDepth ? FMath::Max(SurfaceDepth >> MipLevel, 1) : 0;
1021 Объявляет — const int32 MaxResMipBias = Texture2D ? (Texture2D->GetNumMips() - Texture2D->GetNumMipsAllowed(true)) : Texture->GetCachedLODBias();
1022 Объявляет — const int32 MaxInGameWidth = SurfaceWidth ? FMath::Max(SurfaceWidth >> MaxResMipBias, 1) : 0;
1023 Объявляет — const int32 MaxInGameHeight = SurfaceHeight ? FMath::Max(SurfaceHeight >> MaxResMipBias, 1) : 0;
1024 Объявляет — const int32 MaxInGameDepth = SurfaceDepth ? FMath::Max(SurfaceDepth >> MaxResMipBias, 1) : 0;
1027 Объявляет — const int64 ResourceSize = PlatformDataPtr && *PlatformDataPtr ? (*PlatformDataPtr)->GetPayloadSize(ActualMipBias) : Texture->GetResourceSizeBytes(EResourceSizeMode::Exclusive);
1029 Объявляет — FText ImportedCubemapInfo;
1030 Объявляет — FText DisplayedCubemapInfo;
1031 Объявляет — FText InGameCubemapInfo;
1032 Если (bIsCube)
1034   Записывает в InGameCubemapInfo значение NSLOCTEXT("TextureEditor", "QuickInfo_PerCubeSide", "*6 (Cubemap)")
1035   Записывает в ImportedCubemapInfo значение Texture->Source.IsLongLatCubemap() ? NSLOCTEXT("TextureEditor", "QuickInfo_LongLat", " (LongLat)") : InGameCubemapInfo
1036   Если (GetFace() >= 0)
1038     Записывает в DisplayedCubemapInfo значение NSLOCTEXT("TextureEditor", "QuickInfo_CubemapFace", " (Cubemap face)")
1040   Иначе
1040     Если (GetCubemapViewMode() == TextureEditorCubemapViewMode_2DView)
1043       Обновляет PreviewEffectiveTextureWidth операцией *= с 2
1044       Записывает в DisplayedCubemapInfo значение NSLOCTEXT("TextureEditor", "QuickInfo_LongLat", " (LongLat)")
1046     Иначе
1048       Записывает в DisplayedCubemapInfo значение InGameCubemapInfo
1052 Объявляет — FNumberFormattingOptions FormatOptions;
1053 Записывает в FormatOptions.UseGrouping значение false
1055 Если (bIsVolume)
1057   Вызывает ImportedText->SetText(FText::Format( NSLOCTEXT("TextureEditor", "QuickInfo_Imported_3x", "Imported: {0}x{1}x{2}"), FText::AsNumber(ImportedWidth, &FormatOptions), FText::AsNumber(ImportedHeight, &FormatOptions), FText::AsNumber(ImportedDepth, &FormatOptions)))
1058   Вызывает CurrentText->SetText(FText::Format( NSLOCTEXT("TextureEditor", "QuickInfo_Displayed_3x", "Displayed: {0}x{1}x{2}"), FText::AsNumber(PreviewEffectiveTextureWidth, &FormatOptions ), FText::AsNumber(PreviewEffectiveTextureHeight, &FormatOptions), FText::AsNumber(PreviewEffectiveTextureDepth, &FormatOptions)))
1059   Вызывает MaxInGameText->SetText(FText::Format( NSLOCTEXT("TextureEditor", "QuickInfo_MaxInGame_3x_v1", "Max In-Game: {0}x{1}x{2}"), FText::AsNumber(MaxInGameWidth, &FormatOptions), FText::AsNumber(MaxInGameHeight, &FormatOptions), FText::AsNumber(MaxInGameDepth, &FormatOptions)))
1061   Если (GetVolumeViewMode() == ETextureEditorVolumeViewMode::TextureEditorVolumeViewMode_VolumeTrace)
1063     Записывает в PreviewEffectiveTextureWidth значение PreviewEffectiveTextureHeight = FMath::Max(PreviewEffectiveTextureWidth, PreviewEffectiveTextureHeight)
1065   Иначе
1067     Объявляет — int32 NumTilesX = 0;
1068     Объявляет — int32 NumTilesY = 0;
1069     Вызывает GetBestFitForNumberOfTiles(PreviewEffectiveTextureDepth, NumTilesX, NumTilesY)
1070     Обновляет PreviewEffectiveTextureWidth операцией *= с NumTilesX
1071     Обновляет PreviewEffectiveTextureHeight операцией *= с NumTilesY
1074 Иначе
1074   Если (bIsArray)
1076     Вызывает ImportedText->SetText(FText::Format(NSLOCTEXT("TextureEditor", "QuickInfo_Imported_3x_v2", "Imported: {0}x{1}{2}*{3}"), FText::AsNumber(ImportedWidth, &FormatOptions), FText::AsNumber(ImportedHeight, &FormatOptions), ImportedCubemapInfo, FText::AsNumber(ArraySize, &FormatOptions)))
1077     Вызывает CurrentText->SetText(FText::Format(NSLOCTEXT("TextureEditor", "QuickInfo_Displayed_3x_v2", "Displayed: {0}x{1}{2}*{3}"), FText::AsNumber(PreviewEffectiveTextureWidth, &FormatOptions), FText::AsNumber(PreviewEffectiveTextureHeight, &FormatOptions), DisplayedCubemapInfo, FText::AsNumber(ArraySize, &FormatOptions)))
1078     Вызывает MaxInGameText->SetText(FText::Format(NSLOCTEXT("TextureEditor", "QuickInfo_MaxInGame_3x_v2", "Max In-Game: {0}x{1}{2}*{3}"), FText::AsNumber(MaxInGameWidth, &FormatOptions), FText::AsNumber(MaxInGameHeight, &FormatOptions), InGameCubemapInfo, FText::AsNumber(ArraySize, &FormatOptions)))
1080   Иначе
1082     Если ( ImportedNumBlocks > 1 )
1084       Вызывает ImportedText->SetText(FText::Format( NSLOCTEXT("TextureEditor", "QuickInfo_Imported_Blocks", "Imported: {0}x{1}x{2}x{3}"), FText::AsNumber(ImportedWidth, &FormatOptions), FText::AsNumber(ImportedHeight, &FormatOptions), FText::AsNumber(ImportedSizeInBlocks.X, &FormatOptions), FText::AsNumber(ImportedSizeInBlocks.Y, &FormatOptions)))
1088     Иначе
1090       Вызывает ImportedText->SetText(FText::Format( NSLOCTEXT("TextureEditor", "QuickInfo_Imported_2x", "Imported: {0}x{1}{2}"), FText::AsNumber(ImportedWidth, &FormatOptions), FText::AsNumber(ImportedHeight, &FormatOptions), ImportedCubemapInfo))
1093     Вызывает CurrentText->SetText(FText::Format( NSLOCTEXT("TextureEditor", "QuickInfo_Displayed_2x", "Displayed: {0}x{1}{2}"), FText::AsNumber(PreviewEffectiveTextureWidth, &FormatOptions ), FText::AsNumber(PreviewEffectiveTextureHeight, &FormatOptions), DisplayedCubemapInfo))
1094     Вызывает MaxInGameText->SetText(FText::Format( NSLOCTEXT("TextureEditor", "QuickInfo_MaxInGame_2x", "Max In-Game: {0}x{1}{2}"), FText::AsNumber(MaxInGameWidth, &FormatOptions), FText::AsNumber(MaxInGameHeight, &FormatOptions), InGameCubemapInfo))
1098 Если (Texture2D && Texture2D->Availability == ETextureAvailability::CPU && Texture2D->IsAsyncCacheComplete())
1102   Если (UTexture2D* CpuTexture = Texture2D->GetCPUCopyTexture(); CpuTexture)
1104     Записывает в PreviewEffectiveTextureWidth значение CpuTexture->GetSurfaceWidth()
1105     Записывает в PreviewEffectiveTextureHeight значение CpuTexture->GetSurfaceHeight()
1109 Если (ViewingPlatform != NAME_None)
1113   Вызывает SizeText->SetText(NSLOCTEXT("TextureEditor", "QuickInfo_ResourceSizeUnknown", "Resource Size: <unknown due to platform preview>"))
1115 Иначе
1117   Вызывает SizeText->SetText(FText::Format(NSLOCTEXT("TextureEditor", "QuickInfo_ResourceSize", "Resource Size: {0} KB"), FText::AsNumber(FMath::DivideAndRoundNearest(ResourceSize, (int64)1024), &FormatOptions)))
1120 Объявляет — ETextureStreamingMethod StreamingMethod = Texture->GetTextureStreamingMethod();
1121 Объявляет — FText Method;
1122 Выбор ветви — switch(StreamingMethod)
1124   Ветка default
1125   Ветка TSM_Invalid
1126     Записывает в Method значение NSLOCTEXT("TextureEditor", "QuickInfo_MethodInvalidStreamed", "Invalid")
1127     Выходит из ближайшего цикла или switch — break;
1128   Ветка TSM_NotStreamed
1129     Записывает в Method значение NSLOCTEXT("TextureEditor", "QuickInfo_MethodNotStreamed", "Not Streamed")
1130     Выходит из ближайшего цикла или switch — break;
1131   Ветка TSM_Streamed
1132     Записывает в Method значение NSLOCTEXT("TextureEditor", "QuickInfo_MethodStreamed", "Streamed")
1133     Выходит из ближайшего цикла или switch — break;
1134   Ветка TSM_VirtualStreamed
1135     Записывает в Method значение NSLOCTEXT("TextureEditor", "QuickInfo_MethodVirtualStreamed", "Virtual Streamed")
1136     Выходит из ближайшего цикла или switch — break;
1139 Вызывает MethodText->SetText(FText::Format(NSLOCTEXT("TextureEditor", "QuickInfo_Method", "Method: {0}"), Method))
1140 Вызывает LODBiasText->SetText(FText::Format(NSLOCTEXT("TextureEditor", "QuickInfo_LODBias", "Combined LOD Bias: {0}"), FText::AsNumber(Texture->GetCachedLODBias())))
1142 Объявляет — EPixelFormat TextureFormat = GetPixelFormat();
1143 Если (TextureFormat != PF_MAX)
1145   Если (ViewingPlatform != NAME_None)
1148     Объявляет — EPixelFormat EncodedPixelFormat = PF_Unknown;
1149     Если (PlatformDataPtr && PlatformDataPtr[0] && // Can be null if we haven't had a chance to call CachePlatformData on the texture (brand new) PlatformDataPtr[0]->ResultMetadata.bIsValid)
1153       Записывает в EncodedPixelFormat значение PlatformDataPtr[0]->ResultMetadata.EncodedFormat
1156     Вызывает FormatText->SetText(FText::Format(NSLOCTEXT("TextureEditor", "QuickInfo_PlatformFormat", "Format: Viewing {0} Actual {1}"), FText::FromString(GPixelFormats[(uint8)TextureFormat].Name), FText::FromString(GPixelFormats[(uint8)EncodedPixelFormat].Name)))
1160   Иначе
1162     Вызывает FormatText->SetText(FText::Format(NSLOCTEXT("TextureEditor", "QuickInfo_Format", "Format: {0}"), FText::FromString(GPixelFormats[(uint8)TextureFormat].Name)))
1168 Объявляет — EPixelFormatChannelFlags ValidTextureChannels = GetPixelFormatValidChannels(TextureFormat);
1169 Вызывает HasAlphaChannelText->SetText(FText::Format(NSLOCTEXT("TextureEditor", "QuickInfo_HasAlphaChannel", "Format Supports Alpha: {0}"), EnumHasAnyFlags(ValidTextureChannels, EPixelFormatChannelFlags::A) ? NSLOCTEXT("TextureEditor", "True", "True") : NSLOCTEXT("TextureEditor", "False", "False")))
1171 Вызывает HasAlphaChannelText->SetVisibility((ValidTextureChannels != EPixelFormatChannelFlags::None) ? EVisibility::Visible : EVisibility::Collapsed)
1173 Объявляет — int32 NumMips = GetNumMips();
1174 Вызывает NumMipsText->SetText(FText::Format(NSLOCTEXT("TextureEditor", "QuickInfo_NumMips", "Number of Mips: {0}"), FText::AsNumber(NumMips)))
1176 Объявляет — uint64 CaptureSize = 0;
1177 Объявляет — FName CaptureName;
1178 Если (Texture->GetTextureClass() == ETextureClass::RenderTarget)
1180   Цикл — for (TObjectIterator<USceneCaptureComponent2D> It; It; ++It)
1182     Объявляет — USceneCaptureComponent2D* SceneCaptureComponent = *It;
1183     Вызывает check( SceneCaptureComponent != nullptr )
1185     Если (SceneCaptureComponent->TextureTarget == Texture )
1187       Объявляет — TRefCountPtr<FSceneCaptureMemorySize> CaptureMemorySize = SceneCaptureComponent->CaptureMemorySize;
1188       Если ( CaptureMemorySize.IsValid())
1191         Обновляет CaptureSize операцией += с CaptureMemorySize->Size
1192         Записывает в CaptureName значение SceneCaptureComponent->GetOwner() ? SceneCaptureComponent->GetOwner()->GetFName() : FName()
1197 Если (CaptureSize)
1199   Вызывает SceneCaptureSizeText->SetText(FText::Format(NSLOCTEXT("TextureEditor", "QuickInfo_SceneCaptureSize", "Scene Capture: {0} KB"), FText::AsNumber(FMath::DivideAndRoundNearest(CaptureSize, (uint64)1024), &FormatOptions)))
1200   Вызывает SceneCaptureNameText->SetText(FText::Format(FText::FromString(TEXT("({0})")), FText::FromName(CaptureName)))
1202 Иначе
1204   Вызывает SceneCaptureSizeText->SetText(FText())
1205   Вызывает SceneCaptureNameText->SetText(FText())
```

<a id="sym-1108319"></a>

## FTextureEditorToolkit::SetZoomMode

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1210 · function

```
void FTextureEditorToolkit::SetZoomMode(const ETextureEditorZoomMode InZoomMode)
```

AST · строки 1210–1219

```
1213 Записывает в ZoomMode значение InZoomMode
1216 Объявляет — UTextureEditorSettings& Settings = *GetMutableDefault<UTextureEditorSettings>();
1217 Записывает в Settings.ZoomMode значение ZoomMode
1218 Вызывает Settings.PostEditChange()
```

<a id="sym-1108320"></a>

## FTextureEditorToolkit::GetZoomMode

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1221 · function

```
ETextureEditorZoomMode FTextureEditorToolkit::GetZoomMode() const
```

AST · строки 1221–1225

```
1224 Возвращает ZoomMode
```

<a id="sym-1108321"></a>

## FTextureEditorToolkit::CalculateDisplayedZoomLevel

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1227 · function

```
double FTextureEditorToolkit::CalculateDisplayedZoomLevel() const
```

AST · строки 1227–1249

```
1230 Если (GetZoomMode() == ETextureEditorZoomMode::Custom)
1232   Возвращает Zoom
1235 Объявляет — int32 DisplayWidth, DisplayHeight, DisplayDepth, DisplayArraySize;
1236 Вызывает CalculateTextureDimensions(DisplayWidth, DisplayHeight, DisplayDepth, DisplayArraySize, false)
1237 Если (PreviewEffectiveTextureHeight != 0)
1239   Возвращает (double)DisplayHeight / PreviewEffectiveTextureHeight
1241 Иначе
1241   Если (PreviewEffectiveTextureWidth != 0)
1243     Возвращает (double)DisplayWidth / PreviewEffectiveTextureWidth
1245   Иначе
1247     Возвращает 0
```

<a id="sym-1108322"></a>

## FTextureEditorToolkit::SetCustomZoomLevel

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1251 · function

```
void FTextureEditorToolkit::SetCustomZoomLevel(double ZoomValue)
```

AST · строки 1251–1270

```
1256 Объявляет — double LogZoom = log2(ZoomValue);
1259 Объявляет — double QuantizationSteps = ZoomFactorLogSteps*2.0;
1260 Объявляет — double LogZoomQuantized = (1.0/QuantizationSteps) * (double)FMath::RoundToInt( QuantizationSteps * LogZoom );
1261 Записывает в ZoomValue значение pow(2.0,LogZoomQuantized)
1263 Записывает в ZoomValue значение FMath::Clamp(ZoomValue, MinZoom, MaxZoom)
1266 Записывает в Zoom значение ZoomValue
1269 Вызывает SetZoomMode(ETextureEditorZoomMode::Custom)
```

<a id="sym-1108323"></a>

## FTextureEditorToolkit::ZoomIn

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1273 · function

```
void FTextureEditorToolkit::ZoomIn()
```

AST · строки 1273–1278

```
1276 Объявляет — const double CurrentZoom = CalculateDisplayedZoomLevel();
1277 Вызывает SetCustomZoomLevel(CurrentZoom * ZoomFactor)
```

<a id="sym-1108324"></a>

## FTextureEditorToolkit::ZoomOut

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1281 · function

```
void FTextureEditorToolkit::ZoomOut()
```

AST · строки 1281–1285

```
1283 Объявляет — const double CurrentZoom = CalculateDisplayedZoomLevel();
1284 Вызывает SetCustomZoomLevel(CurrentZoom / ZoomFactor)
```

<a id="sym-1108325"></a>

## FTextureEditorToolkit::GetVolumeOpacity

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1287 · function

```
float FTextureEditorToolkit::GetVolumeOpacity() const
```

AST · строки 1287–1290

```
1289 Возвращает VolumeOpacity
```

<a id="sym-1108326"></a>

## FTextureEditorToolkit::SetVolumeOpacity

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1292 · function

```
void FTextureEditorToolkit::SetVolumeOpacity(float InVolumeOpacity)
```

AST · строки 1292–1295

```
1294 Записывает в VolumeOpacity значение FMath::Clamp(InVolumeOpacity, 0.f, 1.f)
```

<a id="sym-1108327"></a>

## FTextureEditorToolkit::GetVolumeViewMode

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1297 · function

```
ETextureEditorVolumeViewMode FTextureEditorToolkit::GetVolumeViewMode() const
```

AST · строки 1297–1301

```
1300 Возвращает VolumeViewMode
```

<a id="sym-1108328"></a>

## FTextureEditorToolkit::SetVolumeViewMode

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1303 · function

```
void FTextureEditorToolkit::SetVolumeViewMode(const ETextureEditorVolumeViewMode InVolumeViewMode)
```

AST · строки 1303–1312

```
1306 Записывает в VolumeViewMode значение InVolumeViewMode
1309 Объявляет — UTextureEditorSettings& Settings = *GetMutableDefault<UTextureEditorSettings>();
1310 Записывает в Settings.VolumeViewMode значение VolumeViewMode
1311 Вызывает Settings.PostEditChange()
```

<a id="sym-1108329"></a>

## FTextureEditorToolkit::GetCubemapViewMode

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1314 · function

```
ETextureEditorCubemapViewMode FTextureEditorToolkit::GetCubemapViewMode() const
```

AST · строки 1314–1318

```
1317 Возвращает CubemapViewMode
```

<a id="sym-1108330"></a>

## FTextureEditorToolkit::SetCubemapViewMode

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1320 · function

```
void FTextureEditorToolkit::SetCubemapViewMode(const ETextureEditorCubemapViewMode InCubemapViewMode)
```

AST · строки 1320–1329

```
1323 Записывает в CubemapViewMode значение InCubemapViewMode
1326 Объявляет — UTextureEditorSettings& Settings = *GetMutableDefault<UTextureEditorSettings>();
1327 Записывает в Settings.CubemapViewMode значение CubemapViewMode
1328 Вызывает Settings.PostEditChange()
```

<a id="sym-1108331"></a>

## FTextureEditorToolkit::IsUsingOrientation

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1331 · function

```
bool FTextureEditorToolkit::IsUsingOrientation() const
```

AST · строки 1331–1335

```
1333 Возвращает (IsVolumeTexture() && GetVolumeViewMode() == TextureEditorVolumeViewMode_VolumeTrace) || (IsCubeTexture() && GetCubemapViewMode() == TextureEditorCubemapViewMode_3DView && GetFace() < 0)
```

<a id="sym-1108332"></a>

## FTextureEditorToolkit::GetOrientation

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1337 · function

```
const FRotator & FTextureEditorToolkit::GetOrientation() const
```

Границы Ctags · строки 1337–1340

```
1339 Возвращает Orientation
```

<a id="sym-1108333"></a>

## FTextureEditorToolkit::SetOrientation

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1342 · function

```
void FTextureEditorToolkit::SetOrientation(const FRotator & InOrientation)
```

Выполняет присваивание Orientation из InOrientation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1342–1345

```
1344 Записывает в Orientation значение InOrientation
```

<a id="sym-1108334"></a>

## FTextureEditorToolkit::ResetOrientation

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1347 · function

```
void FTextureEditorToolkit::ResetOrientation()
```

AST · строки 1347–1350

```
1349 Вызывает SetOrientation(IsVolumeTexture() ? FRotator(90, 0, -90) : FRotator(0, 0, 0))
```

<a id="sym-1108335"></a>

## FTextureEditorToolkit::GetSampling

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1352 · function

```
ETextureEditorSampling FTextureEditorToolkit::GetSampling() const
```

AST · строки 1352–1355

```
1354 Возвращает Sampling
```

<a id="sym-1108336"></a>

## FTextureEditorToolkit::GetBaseToolkitName

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1360 · function

```
FText FTextureEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Texture Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1360–1363

```
1362 Возвращает LOCTEXT("AppLabel", "Texture Editor")
```

<a id="sym-1108337"></a>

## FTextureEditorToolkit::GetToolkitFName

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1366 · function

```
FName FTextureEditorToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "TextureEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1366–1369

```
1368 Возвращает FName("TextureEditor")
```

<a id="sym-1108338"></a>

## FTextureEditorToolkit::GetWorldCentricTabColorScale

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1372 · function

```
FLinearColor FTextureEditorToolkit::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.3f, 0.2f, 0.5f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1372–1375

```
1374 Возвращает FLinearColor(0.3f, 0.2f, 0.5f, 0.5f)
```

<a id="sym-1108339"></a>

## FTextureEditorToolkit::GetWorldCentricTabPrefix

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1378 · function

```
FString FTextureEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 1378–1381

```
1380 Возвращает LOCTEXT("WorldCentricTabPrefix", "Texture ").ToString()
```

<a id="sym-1108340"></a>

## FTextureEditorToolkit::AddReferencedObjects

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1387 · function

```
void FTextureEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1387–1391

```
1389 Вызывает Collector.AddReferencedObject(Texture)
1390 Вызывает TextureViewport->AddReferencedObjects(Collector)
```

<a id="sym-1108341"></a>

## FTextureEditorToolkit::PostUndo

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1397 · function

```
void FTextureEditorToolkit::PostUndo(bool bSuccess)
```

AST · строки 1397–1399

```
1398 Пустое тело функции.
```

<a id="sym-1108342"></a>

## FTextureEditorToolkit::PostRedo

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1402 · function

```
void FTextureEditorToolkit::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 1402–1405

```
1404 Вызывает PostUndo(bSuccess)
```

<a id="sym-1108343"></a>

## FTextureEditorToolkit::BindCommands

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1411 · function

```
void FTextureEditorToolkit::BindCommands()
```

AST · строки 1411–1503

```
1413 Объявляет — const FTextureEditorCommands& Commands = FTextureEditorCommands::Get();
1415 Вызывает ToolkitCommands->MapAction( Commands.RedChannel, FExecuteAction::CreateSP(this, &FTextureEditorToolkit::OnChannelButtonCheckStateChanged, ETextureChannelButton::Red), FCanExecuteAction())
1420 Вызывает ToolkitCommands->MapAction( Commands.GreenChannel, FExecuteAction::CreateSP(this, &FTextureEditorToolkit::OnChannelButtonCheckStateChanged, ETextureChannelButton::Green), FCanExecuteAction())
1425 Вызывает ToolkitCommands->MapAction( Commands.BlueChannel, FExecuteAction::CreateSP(this, &FTextureEditorToolkit::OnChannelButtonCheckStateChanged, ETextureChannelButton::Blue), FCanExecuteAction())
1430 Вызывает ToolkitCommands->MapAction( Commands.AlphaChannel, FExecuteAction::CreateSP(this, &FTextureEditorToolkit::OnChannelButtonCheckStateChanged, ETextureChannelButton::Alpha), FCanExecuteAction())
1435 Вызывает ToolkitCommands->MapAction( Commands.Desaturation, FExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleDesaturationChannelActionExecute), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FTextureEditorToolkit::HandleDesaturationChannelActionIsChecked))
1441 Вызывает ToolkitCommands->MapAction( Commands.FillToViewport, FExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleFillToViewportActionExecute))
1445 Вызывает ToolkitCommands->MapAction( Commands.FitToViewport, FExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleFitToViewportActionExecute))
1449 Вызывает ToolkitCommands->MapAction( Commands.ZoomToNatural, FExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleZoomToNaturalActionExecute))
1454 Вызывает ToolkitCommands->MapAction( Commands.CheckeredBackground, FExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleCheckeredBackgroundActionExecute, TextureEditorBackground_Checkered), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FTextureEditorToolkit::HandleCheckeredBackgroundActionIsChecked, TextureEditorBackground_Checkered))
1460 Вызывает ToolkitCommands->MapAction( Commands.CheckeredBackgroundFill, FExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleCheckeredBackgroundActionExecute, TextureEditorBackground_CheckeredFill), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FTextureEditorToolkit::HandleCheckeredBackgroundActionIsChecked, TextureEditorBackground_CheckeredFill))
1466 Вызывает ToolkitCommands->MapAction( Commands.SolidBackground, FExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleCheckeredBackgroundActionExecute, TextureEditorBackground_SolidColor), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FTextureEditorToolkit::HandleCheckeredBackgroundActionIsChecked, TextureEditorBackground_SolidColor))
1472 Вызывает ToolkitCommands->MapAction( Commands.TextureBorder, FExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleTextureBorderActionExecute), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FTextureEditorToolkit::HandleTextureBorderActionIsChecked))
1478 Вызывает ToolkitCommands->MapAction( Commands.DefaultSampling, FExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleSamplingActionExecute, TextureEditorSampling_Default), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FTextureEditorToolkit::HandleSamplingActionIsChecked, TextureEditorSampling_Default))
1484 Вызывает ToolkitCommands->MapAction( Commands.PointSampling, FExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleSamplingActionExecute, TextureEditorSampling_Point), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FTextureEditorToolkit::HandleSamplingActionIsChecked, TextureEditorSampling_Point))
1490 Вызывает ToolkitCommands->MapAction( Commands.CompressNow, FExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleCompressNowActionExecute), FCanExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleCompressNowActionCanExecute))
1495 Вызывает ToolkitCommands->MapAction( Commands.Reimport, FExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleReimportActionExecute), FCanExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleReimportActionCanExecute))
1500 Вызывает ToolkitCommands->MapAction( Commands.Settings, FExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleSettingsActionExecute))
```

<a id="sym-1108344"></a>

## FTextureEditorToolkit::BuildTexturePropertiesWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1506 · function

```
TSharedRef<SWidget> FTextureEditorToolkit::BuildTexturePropertiesWidget()
```

AST · строки 1506–1521

```
1508 Объявляет — FDetailsViewArgs Args;
1509 Записывает в Args.bHideSelectionTip значение true
1511 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
1512 Записывает в TexturePropertiesWidget значение PropertyModule.CreateDetailView(Args)
1513 Вызывает TexturePropertiesWidget->SetObject(Texture)
1520 Возвращает TexturePropertiesWidget.ToSharedRef()
```

<a id="sym-1108345"></a>

## SPlatformTextureFormatRow::SLATE_BEGIN_ARGS

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1527 · function

```
SPlatformTextureFormatRow::SLATE_BEGIN_ARGS(SPlatformTextureFormatRow)
```

AST · строки 1527–1527

```
1527 Пустое тело функции.
```

<a id="sym-1108346"></a>

## SPlatformTextureFormatRow::SLATE_END_ARGS

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1528 · function

```
SPlatformTextureFormatRow::SLATE_END_ARGS()
```

Границы Ctags · строки 1528–1539

```
1532 Записывает в Node значение InNode
1534 Объявляет — FSuperRowType::FArguments StyleArguments = FSuperRowType::FArguments() .Padding(1.0f) .Style(&FAppStyle().GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow"));
1538 Вызывает SMultiColumnTableRow::Construct(StyleArguments, InOwnerTable)
```

<a id="sym-1108347"></a>

## SPlatformTextureFormatRow::GenerateMipSizeToolTip

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1541 · function

```
FText SPlatformTextureFormatRow::GenerateMipSizeToolTip() const
```

AST · строки 1541–1583

```
1543 Объявляет — TStringBuilder<64> MipSizes;
1544 Объявляет — int32 Count = 0;
1545 Перебор — for (uint64 MipSize : Node->MipSizesInBytes)
1547   Если (Count)
1549     Операция — MipSizes << TEXT('\n')
1551   Операция — Count++
1553   Если (Node->NumMips_Tail && Count == Node->MipSizesInBytes.Num())
1555     Операция — MipSizes << Count << TEXTVIEW("..") << Count + Node->NumMips_Tail << TEXTVIEW(" - ")
1557   Иначе
1559     Операция — MipSizes << Count << TEXTVIEW(" - ")
1562   Операция — MipSizes << FText::AsNumber(MipSize).ToString()
1564   Если (Count <= Node->LODBias)
1566     Операция — MipSizes << TEXTVIEW(" X")
1568   Иначе
1568     Если (Count <= Node->LODBias + Node->NumMips_Optional)
1570       Операция — MipSizes << TEXTVIEW(" O")
1572     Иначе
1572       Если (Count <= Node->LODBias + Node->NumMips_Optional + Node->NumMips_Streaming)
1574         Операция — MipSizes << TEXTVIEW(" S")
1576       Иначе
1578         Операция — MipSizes << TEXTVIEW(" I")
1582 Возвращает FText::AsCultureInvariant(MipSizes.ToString())
```

<a id="sym-1108348"></a>

## SPlatformTextureFormatRow::GenerateWidgetForColumn

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1585 · function

```
TSharedRef<SWidget> SPlatformTextureFormatRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 1585–1689

```
1587 Если (InColumnName == PlatformsColumnId_Platform)
1589   Возвращает SNew(STextBlock).Text(FText::FromName(Node->PlatformName)).Margin(FMargin(2, 0, 2, 0))
1591 Иначе
1591   Если (InColumnName == PlatformsColumnId_TextureFormat)
1593     Возвращает SNew(STextBlock).Text(FText::FromName(Node->TextureFormatName)).Margin(FMargin(2, 0, 2, 0))
1595   Иначе
1595     Если (InColumnName == PlatformsColumnId_LODBias)
1597       Если (Node->bIsVirtual)
1599         Возвращает SNew(STextBlock)
1601       Возвращает SNew(STextBlock).Text(FText::AsNumber(Node->LODBias)).Margin(FMargin(2, 0, 2, 0)).Justification(ETextJustify::Right)
1603     Иначе
1603       Если (InColumnName == PlatformsColumnId_NumMips)
1605         Если (Node->bIsVirtual)
1607           Возвращает SNew(STextBlock)
1609         Объявляет — TStringBuilder<32> Mips;
1610         Вызывает Mips.Appendf(TEXT("%d / %d / %d / %d"), Node->NumMips_TotalAfterLOD, Node->NumMips_Optional, Node->NumMips_Streaming, Node->NumMips_Tail)
1611         Возвращает SNew(STextBlock) .Text(FText::AsCultureInvariant(Mips.ToString())) .ToolTipText(NSLOCTEXT("TextureEditor", "MipInfoTT", "Total After LODBias / Optional / Streaming / PackedTail")) .Margin(FMargin(2, 0, 2, 0))
1616       Иначе
1616         Если (InColumnName == PlatformsColumnId_Dims)
1618           Если (Node->bIsVirtual)
1620             Возвращает SNew(STextBlock).Text(NSLOCTEXT("TextureEditor", "CantBecauseVT", "N/A - VirtualTexture"))
1622           Объявляет — TStringBuilder<32> Dims;
1623           Операция — Dims << Node->Width << TEXT('x') << Node->Height
1624           Возвращает SNew(STextBlock).Text(FText::AsCultureInvariant(Dims.ToString())).Margin(FMargin(2, 0, 2, 0))
1626         Иначе
1626           Если (InColumnName == PlatformsColumnId_SizeOptional)
1628             Если (Node->bIsVirtual)
1630               Возвращает SNew(STextBlock)
1632             Возвращает SNew(STextBlock) .Text(FText::AsNumber(Node->MipChainSizeInBytes_Optional)) .ToolTipText(GenerateMipSizeToolTip()) .Margin(FMargin(2, 0, 2, 0)) .Justification(ETextJustify::Right)
1638           Иначе
1638             Если (InColumnName == PlatformsColumnId_SizeInline)
1640               Если (Node->bIsVirtual)
1642                 Возвращает SNew(STextBlock)
1644               Возвращает SNew(STextBlock) .Text(FText::AsNumber(Node->MipChainSizeInBytes_Inline)) .ToolTipText(GenerateMipSizeToolTip()) .Margin(FMargin(2, 0, 2, 0)) .Justification(ETextJustify::Right)
1650             Иначе
1650               Если (InColumnName == PlatformsColumnId_SizeStreaming)
1652                 Если (Node->bIsVirtual)
1654                   Возвращает SNew(STextBlock)
1656                 Возвращает SNew(STextBlock) .Text(FText::AsNumber(Node->MipChainSizeInBytes_Streaming)) .ToolTipText(GenerateMipSizeToolTip()) .Margin(FMargin(2, 0, 2, 0)) .Justification(ETextJustify::Right)
1662               Иначе
1666                 Если (Node->PixelFormat_AlphaTrue == Node->PixelFormat_AlphaFalse)
1668                   Возвращает SNew(STextBlock).Text(FText::AsCultureInvariant(GetPixelFormatString(Node->PixelFormat_AlphaFalse))).Margin(FMargin(2, 0, 2, 0))
1671                 Если (Node->bKnowAlphaTransparency)
1673                   Объявляет — EPixelFormat PF = Node->PixelFormat_AlphaFalse;
1674                   Если (Node->bHasTransparentAlpha)
1676                     Записывает в PF значение Node->PixelFormat_AlphaTrue
1678                   Возвращает SNew(STextBlock).Text(FText::AsCultureInvariant(GetPixelFormatString(PF))).Margin(FMargin(2, 0, 2, 0))
1682                 Объявляет — TStringBuilder<128> Str;
1683                 Операция — Str << GetPixelFormatString(Node->PixelFormat_AlphaFalse) << " or " << GetPixelFormatString(Node->PixelFormat_AlphaTrue)
1684                 Возвращает SNew(STextBlock) .Text(FText::AsCultureInvariant(Str.ToString())) .ToolTipText(NSLOCTEXT("TextureEditor", "ResolveAlphaChannel", "We don't have alpha information in the source texture data - in the Details tab there is a \"Detect\" button in the quick info that can resolve this.")) .Margin(FMargin(2, 0, 2, 0))
```

<a id="sym-1108349"></a>

## FTextureEditorToolkit::MakePlatformTextureFormatWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1694 · function

```
TSharedRef<ITableRow> FTextureEditorToolkit::MakePlatformTextureFormatWidget(TSharedPtr<FPlatformTextureFormats> PlatformTextureFormat,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами SPlatformTextureFormatRow, OwnerTable, PlatformTextureFormat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1694–1697

```
1696 Возвращает SNew(SPlatformTextureFormatRow, OwnerTable, PlatformTextureFormat)
```

<a id="sym-1108350"></a>

## FTextureEditorToolkit::CreateInternalWidgets

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 1699 · function

```
void FTextureEditorToolkit::CreateInternalWidgets()
```

AST · строки 1699–2382

```
1704 Объявляет — UProjectPackagingSettings const* ProjectSettings = GetDefault<UProjectPackagingSettings>();
1706 Вызывает PackagingSettingsNames.Add(MakeShared<FString>(TEXT("DebugDevelopment")))
1707 Вызывает PackagingSettingsNames.Add(MakeShared<FString>(TEXT("TestShipping")))
1708 Вызывает PackagingSettingsNames.Add(MakeShared<FString>(TEXT("Distribution")))
1711 Объявляет — TSharedPtr<FString> InitialPackagingSetting = PackagingSettingsNames[2];
1714 Объявляет — const TCHAR* CompressorName = 0;
1717 Объявляет — const FString& LookupCompressor = ProjectSettings->PackageCompressionMethod;
1718 Объявляет — FOodleDataCompression::ECompressor PackageCompressor = FOodleDataCompression::ECompressor::Kraken;
1719 Если (FOodleDataCompression::ECompressorFromString(LookupCompressor, PackageCompressor))
1721   Записывает в OodleCompressor значение PackageCompressor
1723 Иначе
1725   Вызывает UE_LOGF(LogTextureEditor, Warning, "Project packaging settings not using Oodle? Failed to recognize compression: %ls - using Kraken for estimation.", *LookupCompressor)
1726   Записывает в OodleCompressor значение FOodleDataCompression::ECompressor::Kraken
1729 Вызывает FOodleDataCompression::ECompressorToString(OodleCompressor, &CompressorName)
1732 Записывает в OodleCompressionLevel значение FOodleDataCompression::ECompressionLevel::Optimal3
1733 Объявляет — const TCHAR* LevelName;
1735 Объявляет — int8 PackageCompressionLevel_Distribution8 = 0;
1736 Если (IntFitsIn<int8>(ProjectSettings->PackageCompressionLevel_Distribution))
1738   Записывает в PackageCompressionLevel_Distribution8 значение static_cast<int8>(ProjectSettings->PackageCompressionLevel_Distribution)
1740 Иначе
1742   Вызывает UE_LOGF(LogTextureEditor, Warning, "PackageCompressionLevel_Distribution in Project Settings is an invalid value = %d, must be [-128, 127]", ProjectSettings->PackageCompressionLevel_Distribution)
1744 Вызывает FOodleDataCompression::ECompressionLevelFromValue(PackageCompressionLevel_Distribution8, OodleCompressionLevel)
1745 Вызывает FOodleDataCompression::ECompressionLevelToString(OodleCompressionLevel, &LevelName)
1750 Объявляет — FString CompBlockSizeString;
1751 Если (FParse::Value(*ProjectSettings->PackageAdditionalCompressionOptions, TEXT("-compressionblocksize="), CompBlockSizeString) && FParse::Value(*ProjectSettings->PackageAdditionalCompressionOptions, TEXT("-compressionblocksize="), CompressionBlockSize))
1754   Если (CompBlockSizeString.EndsWith(TEXT("MB")))
1756     Обновляет CompressionBlockSize операцией *= с 1024 * 1024
1758   Иначе
1758     Если (CompBlockSizeString.EndsWith(TEXT("KB")))
1760       Обновляет CompressionBlockSize операцией *= с 1024
1763 Иначе
1765   Вызывает UE_LOGF(LogTextureEditor, Verbose, "No compression block size found in settings - using 64KB")
1766   Записывает в CompressionBlockSize значение 64*1024
1770 Записывает в TextureViewport значение SNew(STextureEditorViewport, SharedThis(this))
1772 Записывает в PlatformsTabContainer значение SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f) [ SAssignNew(PlatformTextureFormatsWidget, SListView<TSharedPtr<FPlatformTextureFormats>>) .ListItemsSource(&PlatformTextureFormatList) .SelectionMode(ESelectionMode::None) .HeaderRow( SNew(SHeaderRow) +SHeaderRow::Column(PlatformsColumnId_Platform) .DefaultLabel(LOCTEXT("TextureEditor_PlatformNameCol", "Platform")) .FillWidth(.2f) +SHeaderRow::Column(PlatformsColumnId_TextureFormat) .DefaultLabel(LOCTEXT("TextureEditor_TextureFormatCol", "Texture Format")) .FillWidth(.2f) +SHeaderRow::Column(PlatformsColumnId_PixelFormat) .DefaultLabel(LOCTEXT("TextureEditor_PixelFormatCol", "Pixel Format")) .DefaultTooltip(LOCTEXT("TextureEditor_PixelFormatColTT", "The pixel format that will be chosen for this platform. For texture formats that automatically select alpha or not (e.g. AutoDXT) this might not be known. Click \"Detect\" in the details panel to run the alpha scan and get the actual format")) .FillWidth(.15f) +SHeaderRow::Column(PlatformsColumnId_LODBias) .DefaultLabel(LOCTEXT("TextureEditor_LODBiasCol", "LODBias")) .DefaultTooltip(LOCTEXT("TextureEditor_LODBiasColTT", "The resolved LOD bias for this platform")) .FillWidth(.1f) +SHeaderRow::Column(PlatformsColumnId_Dims) .DefaultLabel(LOCTEXT("TextureEditor_DimsCol", "Size")) .DefaultTooltip(LOCTEXT("TextureEditor_DimsColTT", "The size of the top mip after LOD bias is applied.")) .FillWidth(.1f) +SHeaderRow::Column(PlatformsColumnId_NumMips) .DefaultLabel(LOCTEXT("TextureEditor_NumMipsCol", "Mips")) .DefaultTooltip(LOCTEXT("TextureEditor_NumMipsColTT", "The number of mips after LOD bias, with the associated number of mips assigned optional, streaming, and inline. Additionally, if the platform has packed mip tails the number of mips in that mip tail is shown.")) .FillWidth(.1f) +SHeaderRow::Column(PlatformsColumnId_SizeOptional) .DefaultLabel(LOCTEXT("TextureEditor_MipBytesSizeCol_Optional", "Optional")) .DefaultTooltip(LOCTEXT("TextureEditor_MipBytesSizeCol_OptionalTT", "The number of bytes of optional mips")) .FillWidth(.15f) +SHeaderRow::Column(PlatformsColumnId_SizeStreaming) .DefaultLabel(LOCTEXT("TextureEditor_MipBytesSizeCol_Streaming", "Streaming")) .DefaultTooltip(LOCTEXT("TextureEditor_MipBytesSizeCol_StreamingTT", "The number of bytes of streaming mips")) .FillWidth(.15f) +SHeaderRow::Column(PlatformsColumnId_SizeInline) .DefaultLabel(LOCTEXT("TextureEditor_MipBytesSizeCol_Inline", "Inline")) .DefaultTooltip(LOCTEXT("TextureEditor_MipBytesSizeCol_InlineTT", "The number of bytes of inline mips. If this is larger than you expect it's likely due to either platform alignment requirements or packed mip tails.")) .FillWidth(.15f) ) .OnGenerateRow(this, &FTextureEditorToolkit::MakePlatformTextureFormatWidget) ]
1820 Записывает в OodleTabContainer значение SNew(SVerticalBox) // // Oodle relevant details container // + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f) [ SNew(SHorizontalBox) // // Details label container // + SHorizontalBox::Slot() .FillWidth(0.5f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SNew(STextBlock) .Text(LOCTEXT("OodleTab_Label_Encoder", "Encoder:")) .ToolTipText(LOCTEXT("OodleTab_Tooltip_Encoder", "Which texture encoder was used to encode the texture.")) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SNew(STextBlock) .Text(LOCTEXT("OodleTab_Label_EncodeSpeed", "Encode Speed:")) .ToolTipText(LOCTEXT("OodleTab_Tooltip_EncodeSpeed", "Which of the encode speeds was used for this texture encode, if the encoder supports encode speed.")) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(OodleRDOEnabledLabel, STextBlock) .Text(LOCTEXT("OodleTab_Label_RDOEnabled", "RDO Lambda:")) .ToolTipText(LOCTEXT("OodleTab_Tooltip_RDOEnabled", "Whether or not the texture was encoded with RDO enabled. If enabled, shows the lambda used to encode. Excludes any global ini specific adjustments (e.g. GlobalLambdaMultiplier)")) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(OodleRDOSourceLabel, STextBlock) .Text(LOCTEXT("OodleTab_Label_RDOSource", "RDO Lambda Source:")) .ToolTipText(LOCTEXT("OodleTab_Tooltip_RDOSource", "This is where the build system found the lambda to use, due to defaults and fallbacks. (Lambda) means a direct lambda value (Lossy Compression Amount) means it was converted from that property.")) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(OodleEffortLabel, STextBlock) .Text(LOCTEXT("OodleTab_Label_Effort", "Effort:")) .ToolTipText(LOCTEXT("OodleTab_ToolTip_Effort", "Which effort value was used when encoding this texture. Pulled from the encode speed options. Effort represents how much CPU time was spent finding better results.")) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(OodleTilingLabel, STextBlock) .Text(LOCTEXT("OodleTab_Label_UniversalTiling", "Universal Tiling:")) .ToolTipText(LOCTEXT("OodleTab_ToolTip_UniversalTiling", "Which universal tiling setting was used when encoding this texture. Specified with encode speed. Universal Tiling is a technique to save on-disk space for platforms that expect tiled textures.")) ] ] // // Details controls container // + SHorizontalBox::Slot() .FillWidth(0.5f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(OodleEncoderText, STextBlock) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(OodleEncodeSpeedText, STextBlock) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(OodleRDOText, STextBlock) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(OodleRDOSourceText, STextBlock) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(OodleEffortText, STextBlock) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(OodleTilingText, STextBlock) ] ] ] // end oodle details. // // Header for oodle rdo experiments // + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) [ SNew(SHeader) .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(STextBlock) .Text(LOCTEXT("OodleTab_Label_TryHeader", "Try Encodings")) ] ] // // Container for oodle rdo experiments labels/controls // + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f) [ // // Labels for oodle rdo experiments. // SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.5f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(6) [ SNew(STextBlock) .Text(LOCTEXT("OodleTab_Label_OverrideCompression", "Enabled:")) .ToolTipText(LOCTEXT("OodleTab_ToolTip_OverrideEncoding", "If checked, allows you to experiment with Oodle RDO encoder settings to visualize results.")) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(6) [ SNew(STextBlock) .Text(LOCTEXT("OodleTab_Label_OverrideRDO", "RDO Lambda:")) .ToolTipText(LOCTEXT("OodleTab_ToolTip_OverrideRDO", "The RDO lambda to encode with for experimentation. 0 disables RDO entirely. 1 is largest filesize, 100 is smallest.")) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(6) [ SNew(STextBlock) .Text(LOCTEXT("OodleTab_Label_OverrideEffort", "Effort:")) .ToolTipText(LOCTEXT("OodleTab_ToolTip_OverrideEffort", "The encoding effort to try. Effort controls how much CPU time spent on finding better results. See the Oodle Texture documentation for detailed information.")) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(6) [ SNew(STextBlock) .Text(LOCTEXT("OodleTab_Label_OverrideTiling", "Universal Tiling:")) .ToolTipText(LOCTEXT("OodleTab_ToolTip_OverrideTiling", "The universal tiling to try. See the Oodle Texture documentation for detailed information.")) ] ] // // Controls for oodle rdo experiments // + SHorizontalBox::Slot() .FillWidth(0.5f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(2) [ SAssignNew(OodleOverrideCheck, SCheckBox) .OnCheckStateChanged(this, &FTextureEditorToolkit::OnUseEditorOodleSettingsChanged) .IsChecked(this, &FTextureEditorToolkit::UseEditorOodleSettingsChecked) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(2) [ SNew(SNumericEntryBox<int32>) .Value(this, &FTextureEditorToolkit::GetEditorOodleSettingsRDO) .OnValueCommitted(this, &FTextureEditorToolkit::EditorOodleSettingsRDOCommitted) .IsEnabled(this, &FTextureEditorToolkit::EditorOodleSettingsEnabled) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(2) [ SNew(SEnumComboBox, StaticEnum< ETextureEncodeEffort >()) .CurrentValue(this, &FTextureEditorToolkit::GetEditorOodleSettingsEffort) .OnEnumSelectionChanged(this, &FTextureEditorToolkit::EditorOodleSettingsEffortChanged) .IsEnabled(this, &FTextureEditorToolkit::EditorOodleSettingsEnabled) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(2) [ SNew(SEnumComboBox, StaticEnum< ETextureUniversalTiling >()) .CurrentValue(this, &FTextureEditorToolkit::GetEditorOodleSettingsTiling) .OnEnumSelectionChanged(this, &FTextureEditorToolkit::EditorOodleSettingsTilingChanged) .IsEnabled(this, &FTextureEditorToolkit::EditorOodleSettingsEnabled) ] ] // end controls ] // end oodle rdo experiment labels/controls // // Header for the on disk estimates // + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) [ SNew(SHeader) .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(STextBlock) .Text(LOCTEXT("OodleTab_Label_EstimatesHeader", "On-disk Sizes")) .ToolTipText(LOCTEXT("OodleTab_ToolTip_EstimatesHeader", "RDO encoding only helps on-disk texture sizes when package compression is enabled. It does not affect runtime memory usage.")) ] ] // // Container for the on disk estimate labels/controls. // + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f) [ // // Labels for the on disk estimates // SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.5f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(6) [ SNew(STextBlock) .Text(LOCTEXT("OodleTab_Label_EstimatesEnabled", "Enabled:")) .ToolTipText(LOCTEXT("OodleTab_ToolTip_EstimatesEnabled", "If checked, texture data will be compressed in the same manner as project packaging in order to estimate the benefits of RDO encoding of the texture.")) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(6) [ SNew(STextBlock) .Text(LOCTEXT("OodleTab_Label_EncoderSettings", "Packaging Configuration:")) .ToolTipText(LOCTEXT("OodleTab_ToolTip_CompressorSettings", "Which packaging configuration to pull from for determining which Oodle compressor and compression level to use.")) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(6) [ SNew(STextBlock) .Text(LOCTEXT("OodleTab_Label_EstimateCompressor", "Oodle Compressor:")) .ToolTipText(LOCTEXT("OodleTab_ToolTip_EstimateCompressor", "The oodle compressor to use for estimating. Pulled from the packaging configuration specified above.")) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(6) [ SNew(STextBlock) .Text(LOCTEXT("OodleTab_Label_EstimateLevel", "Oodle Compression Level:")) .ToolTipText(LOCTEXT("OodleTab_ToolTip_EstimateLevel", "The compression level. Pulled from the packaging configuration specified above.")) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(6) [ SNew(STextBlock) .Text(LOCTEXT("OodleTab_Label_BlockSize", "Compression Block Size:")) .ToolTipText(LOCTEXT("OodleTab_ToolTip_BlockSize", "The size of chunks used when compressing. Pulled from the packaging configuration 'Package Compression Commandline Options'.")) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(6) [ SNew(STextBlock) .Text(LOCTEXT("OodleTab_Label_EstimateRaw", "Uncompressed size:")) .ToolTipText(LOCTEXT("OodleTab_ToolTip_EstimateRaw", "The size of the mip or virtual texture data for the texture.")) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(6) [ SNew(STextBlock) .Text(LOCTEXT("OodleTab_Label_EstimateCompressed", "Compressed size (estimate):")) .ToolTipText(LOCTEXT("OodleTab_ToolTip_EstimateCompressed", "The size of the compressed mip or virtual texture data for the texture.")) ] ] // // Controls for the on disk estimates // + SHorizontalBox::Slot() .FillWidth(0.5f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(2) [ SAssignNew(OodleEstimateCheck, SCheckBox) .OnCheckStateChanged(this, &FTextureEditorToolkit::OnEstimateCompressionChanged) .IsChecked(this, &FTextureEditorToolkit::EstimateCompressionChecked) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(2) [ SNew(STextComboBox) .OptionsSource(&PackagingSettingsNames) .OnSelectionChanged(this, &FTextureEditorToolkit::PackagingSettingsChanged) .IsEnabled(this, &FTextureEditorToolkit::EstimateCompressionEnabled) .InitiallySelectedItem(InitialPackagingSetting) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(8) [ SAssignNew(OodleCompressorUsed, STextBlock) .Text(FText::AsCultureInvariant(CompressorName)) .IsEnabled(this, &FTextureEditorToolkit::EstimateCompressionEnabled) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(6) [ SAssignNew(OodleLevelUsed, STextBlock) .Text(FText::FromString(FString::Printf(TEXT("%s (%d)"), LevelName, (int8)OodleCompressionLevel))) .IsEnabled(this, &FTextureEditorToolkit::EstimateCompressionEnabled) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(6) [ SAssignNew(OodleCompressionBlockUsed, STextBlock) .Text(FText::AsMemory(CompressionBlockSize)) .IsEnabled(this, &FTextureEditorToolkit::EstimateCompressionEnabled) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(6) [ SAssignNew(OodleEstimateRaw, STextBlock) .IsEnabled(this, &FTextureEditorToolkit::EstimateCompressionEnabled) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(6) [ SAssignNew(OodleEstimateCompressed, STextBlock) .IsEnabled(this, &FTextureEditorToolkit::EstimateCompressionEnabled) ] ] ]
2233 Записывает в TextureProperties значение SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.5f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(ImportedText, STextBlock) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(CurrentText, STextBlock) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(MaxInGameText, STextBlock) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(SizeText, STextBlock) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.f) [ SAssignNew(SourceMipsAlphaDetectedText, STextBlock) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SAssignNew(DetectSourceAlphaButton, SButton) .Text(LOCTEXT("DetectSourceAlpha_Button", "Detect")) .OnClicked(this, &FTextureEditorToolkit::DetectSourceAlphaButton_Clicked) ] ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(SceneCaptureSizeText, STextBlock) ] ] + SHorizontalBox::Slot() .FillWidth(0.5f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(MethodText, STextBlock) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(FormatText, STextBlock) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(HasAlphaChannelText, STextBlock) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(LODBiasText, STextBlock) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(NumMipsText, STextBlock) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(EncodeSpeedText, STextBlock) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SAssignNew(SceneCaptureNameText, STextBlock) ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2.0f) [ BuildTexturePropertiesWidget() ]
```

<a id="sym-1108351"></a>

## FTextureEditorToolkit::ExtendToolBar

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2384 · function

```
void FTextureEditorToolkit::ExtendToolBar()
```

AST · строки 2384–2403

```
2386 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
2388 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, GetToolkitCommands(), FToolBarExtensionDelegate::CreateSP(this, &FTextureEditorToolkit::FillToolbar) )
2395 Вызывает AddToolbarExtender(ToolbarExtender)
2398 Если (GetOpenMethod() == EAssetOpenMethod::Edit)
2400   Объявляет — ITextureEditorModule* TextureEditorModule = &FModuleManager::LoadModuleChecked<ITextureEditorModule>("TextureEditor");
2401   Вызывает AddToolbarExtender(TextureEditorModule->GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-1108352"></a>

## FTextureEditorToolkit::FillToolbar

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2405 · function

```
void FTextureEditorToolkit::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 2405–2525

```
2407 Объявляет — TSharedRef<SWidget> ChannelControl = MakeChannelControlWidget();
2408 Объявляет — TSharedRef<SWidget> LODControl = MakeLODControlWidget();
2409 Объявляет — TSharedRef<SWidget> LayerControl = MakeLayerControlWidget();
2410 Объявляет — TSharedRef<SWidget> SliceControl = MakeSliceControlWidget();
2411 Объявляет — TSharedRef<SWidget> FaceControl = MakeFaceControlWidget();
2412 Объявляет — TSharedRef<SWidget> ExposureControl = MakeExposureContolWidget();
2413 Объявляет — TSharedPtr<SWidget> OptionalOpacityControl = IsVolumeTexture() ? TSharedPtr<SWidget>(MakeOpacityControlWidget()) : nullptr;
2414 Объявляет — TSharedRef<SWidget> ZoomControl = MakeZoomControlWidget();
2415 Объявляет — TSharedRef<SWidget> View3DControl = MakeView3DControlWidget();
2417 Объявляет — UCurveLinearColorAtlas* Atlas = Cast<UCurveLinearColorAtlas>(GetTexture());
2418 Объявляет — bool bCanRecompress = CanRecompressTexture(GetTexture());
2419 Объявляет — bool bIsAtlas = (Atlas != nullptr);
2421 Если ( bCanRecompress && ! bIsAtlas )
2424   Если (GetOpenMethod() == EAssetOpenMethod::Edit)
2426     Вызывает ToolbarBuilder.BeginSection("TextureMisc")
2428     Вызывает ToolbarBuilder.AddToolBarButton(FTextureEditorCommands::Get().CompressNow)
2429     Вызывает ToolbarBuilder.AddToolBarButton(FTextureEditorCommands::Get().Reimport)
2431     Вызывает ToolbarBuilder.EndSection()
2435 Если ( 1 )
2437   Вызывает ToolbarBuilder.BeginSection("Channels")
2439   Вызывает ToolbarBuilder.AddWidget(ChannelControl)
2441   Вызывает ToolbarBuilder.EndSection()
2443   Вызывает ToolbarBuilder.BeginSection("TextureMipAndExposure")
2445   Вызывает ToolbarBuilder.AddWidget(LODControl)
2446   Вызывает ToolbarBuilder.AddWidget(ExposureControl)
2448   Вызывает ToolbarBuilder.EndSection()
2450   Если (HasLayers())
2452     Вызывает ToolbarBuilder.BeginSection("Layers")
2454     Вызывает ToolbarBuilder.AddWidget(LayerControl)
2456     Вызывает ToolbarBuilder.EndSection()
2459   Если (HasSlices())
2461     Вызывает ToolbarBuilder.BeginSection("Slices")
2463     Вызывает ToolbarBuilder.AddWidget(SliceControl)
2465     Вызывает ToolbarBuilder.EndSection()
2468   Если (IsCubeTexture())
2470     Вызывает ToolbarBuilder.BeginSection("Faces")
2472     Вызывает ToolbarBuilder.AddWidget(FaceControl)
2474     Вызывает ToolbarBuilder.EndSection()
2477   Если (OptionalOpacityControl.IsValid())
2479     Вызывает ToolbarBuilder.BeginSection("Opacity")
2481     Вызывает ToolbarBuilder.AddWidget(OptionalOpacityControl.ToSharedRef())
2483     Вызывает ToolbarBuilder.EndSection()
2486   Если (IsCubeTexture() || IsVolumeTexture())
2488     Вызывает ToolbarBuilder.BeginSection("View3D")
2490     Вызывает ToolbarBuilder.AddWidget(View3DControl)
2492     Вызывает ToolbarBuilder.EndSection()
2495   Вызывает ToolbarBuilder.BeginSection("Zoom")
2497   Вызывает ToolbarBuilder.AddWidget(ZoomControl)
2499   Вызывает ToolbarBuilder.EndSection()
2502   Вызывает ToolbarBuilder.BeginSection("PlatformPreview")
2504   Вызывает ToolbarBuilder.AddWidget(MakePlatformSelectorWidget())
2506   Вызывает ToolbarBuilder.EndSection()
2510   Вызывает ToolbarBuilder.BeginSection("Settings")
2511   Вызывает ToolbarBuilder.BeginStyleOverride("CalloutToolbar")
2513   Вызывает ToolbarBuilder.AddWidget(SNew(SSpacer), NAME_None, false, HAlign_Right)
2514   Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &FTextureEditorToolkit::OnGenerateSettingsMenu), LOCTEXT("SettingsMenu", "View Settings"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Settings") )
2522   Вызывает ToolbarBuilder.EndStyleOverride()
2523   Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-1108353"></a>

## FTextureEditorToolkit::GetMaxMipLevel

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2527 · function

```
TOptional<int32> FTextureEditorToolkit::GetMaxMipLevel() const
```

AST · строки 2527–2536

```
2529 Объявляет — TOptional<int32> MaxMipLevel;
2530 Объявляет — int32 NumMips = GetNumMips();
2531 Если (NumMips > 0)
2533   Записывает в MaxMipLevel значение NumMips - 1
2535 Возвращает MaxMipLevel
```

<a id="sym-1108354"></a>

## FTextureEditorToolkit::GetNumMips

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2538 · function

```
int32 FTextureEditorToolkit::GetNumMips() const
```

AST · строки 2538–2586

```
2540 Если (const UTexture2D* Texture2D = Cast<UTexture2D>(Texture))
2542   Возвращает Texture2D->GetNumMips()
2544 Иначе
2544   Если (const UTextureCube* TextureCube = Cast<UTextureCube>(Texture))
2546     Возвращает TextureCube->GetNumMips()
2548   Иначе
2548     Если (const UTextureCubeArray* TextureCubeArray = Cast<UTextureCubeArray>(Texture))
2550       Возвращает TextureCubeArray->GetNumMips()
2552     Иначе
2552       Если (const UTexture2DArray* Texture2DArray = Cast<UTexture2DArray>(Texture))
2554         Возвращает Texture2DArray->GetNumMips()
2556       Иначе
2556         Если (const UVolumeTexture* VolumeTexture = Cast<UVolumeTexture>(Texture))
2558           Возвращает VolumeTexture->GetNumMips()
2560         Иначе
2560           Если (const UTextureRenderTarget2D* Texture2DRT = Cast<UTextureRenderTarget2D>(Texture))
2562             Возвращает Texture2DRT->GetNumMips()
2564           Иначе
2564             Если (const UTextureRenderTargetCube* TextureCubeRT = Cast<UTextureRenderTargetCube>(Texture))
2566               Возвращает TextureCubeRT->GetNumMips()
2568             Иначе
2568               Если (const UTextureRenderTarget2DArray* Texture2DArrayRT = Cast<UTextureRenderTarget2DArray>(Texture))
2570                 Возвращает Texture2DArrayRT->GetNumMips()
2572               Иначе
2572                 Если (const UTextureRenderTargetVolume* VolumeTextureRT = Cast<UTextureRenderTargetVolume>(Texture))
2574                   Возвращает VolumeTextureRT->GetNumMips()
2576                 Иначе
2576                   Если (const UTexture2DDynamic* Texture2DDynamic = Cast<UTexture2DDynamic>(Texture))
2578                     Возвращает Texture2DDynamic->NumMips
2580                   Иначе
2580                     Если (const UMediaTexture* MediaTexture = Cast<UMediaTexture>(Texture))
2582                       Возвращает MediaTexture->GetTextureNumMips()
2585 Возвращает MIPLEVEL_MAX
```

<a id="sym-1108355"></a>

## FTextureEditorToolkit::GetPixelFormat

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2588 · function

```
EPixelFormat FTextureEditorToolkit::GetPixelFormat() const
```

AST · строки 2588–2636

```
2590 Если (const UTexture2D* Texture2D = Cast<UTexture2D>(Texture))
2592   Возвращает Texture2D->GetPixelFormat(SpecifiedLayer)
2594 Иначе
2594   Если (const UTextureCube* TextureCube = Cast<UTextureCube>(Texture))
2596     Возвращает TextureCube->GetPixelFormat()
2598   Иначе
2598     Если (const UTexture2DArray* Texture2DArray = Cast<UTexture2DArray>(Texture))
2600       Возвращает Texture2DArray->GetPixelFormat()
2602     Иначе
2602       Если (const UTextureCubeArray* TextureCubeArray = Cast<UTextureCubeArray>(Texture))
2604         Возвращает TextureCubeArray->GetPixelFormat()
2606       Иначе
2606         Если (const UVolumeTexture* VolumeTexture = Cast<UVolumeTexture>(Texture))
2608           Возвращает VolumeTexture->GetPixelFormat()
2610         Иначе
2610           Если (const UTextureRenderTarget2D* Texture2DRT = Cast<UTextureRenderTarget2D>(Texture))
2612             Возвращает Texture2DRT->GetFormat()
2614           Иначе
2614             Если (const UTextureRenderTargetCube* TextureCubeRT = Cast<UTextureRenderTargetCube>(Texture))
2616               Возвращает TextureCubeRT->GetFormat()
2618             Иначе
2618               Если (const UTextureRenderTarget2DArray* Texture2DArrayRT = Cast<UTextureRenderTarget2DArray>(Texture))
2620                 Возвращает Texture2DArrayRT->GetFormat()
2622               Иначе
2622                 Если (const UTextureRenderTargetVolume* VolumeTextureRT = Cast<UTextureRenderTargetVolume>(Texture))
2624                   Возвращает VolumeTextureRT->GetFormat()
2626                 Иначе
2626                   Если (const UTexture2DDynamic* Texture2DDynamic = Cast<UTexture2DDynamic>(Texture))
2628                     Возвращает Texture2DDynamic->Format
2635 Возвращает PF_MAX
```

<a id="sym-1108356"></a>

## FTextureEditorToolkit::GetMaxLayer

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2638 · function

```
TOptional<int32> FTextureEditorToolkit::GetMaxLayer() const
```

AST · строки 2638–2641

```
2640 Возвращает FMath::Max(Texture->Source.GetNumLayers() - 1, 1)
```

<a id="sym-1108357"></a>

## FTextureEditorToolkit::GetMaxSlice

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2643 · function

```
TOptional<int32> FTextureEditorToolkit::GetMaxSlice() const
```

AST · строки 2643–2646

```
2645 Возвращает FMath::Max(0, GetNumSlices() - 1)
```

<a id="sym-1108358"></a>

## FTextureEditorToolkit::IsCubeTexture

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2648 · function

```
bool FTextureEditorToolkit::IsCubeTexture() const
```

AST · строки 2648–2651

```
2650 Возвращает (Texture->IsA(UTextureCube::StaticClass()) || Texture->IsA(UTextureCubeArray::StaticClass()) || Texture->IsA(UTextureRenderTargetCube::StaticClass()))
```

<a id="sym-1108359"></a>

## FTextureEditorToolkit::IsVolumeTexture

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2653 · function

```
bool FTextureEditorToolkit::IsVolumeTexture() const
```

AST · строки 2653–2656

```
2655 Возвращает (Texture->IsA(UVolumeTexture::StaticClass()) || Texture->IsA(UTextureRenderTargetVolume::StaticClass()))
```

<a id="sym-1108360"></a>

## FTextureEditorToolkit::Is2DArrayTexture

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2658 · function

```
bool FTextureEditorToolkit::Is2DArrayTexture() const
```

AST · строки 2658–2661

```
2660 Возвращает (Texture->IsA(UTexture2DArray::StaticClass()) || Texture->IsA(UTextureRenderTarget2DArray::StaticClass()))
```

<a id="sym-1108361"></a>

## FTextureEditorToolkit::IsArrayTexture

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2663 · function

```
bool FTextureEditorToolkit::IsArrayTexture() const
```

AST · строки 2663–2666

```
2665 Возвращает Is2DArrayTexture() || Texture->IsA(UTextureCubeArray::StaticClass())
```

<a id="sym-1108362"></a>

## FTextureEditorToolkit::OnGenerateMipMapLevelMenu

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2668 · function

```
TSharedRef<SWidget> FTextureEditorToolkit::OnGenerateMipMapLevelMenu()
```

AST · строки 2668–2689

```
2670 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
2672 Цикл — for (int32 MipLevel = MIPLEVEL_MIN; MipLevel <= GetMaxMipLevel().Get(MIPLEVEL_MAX); ++MipLevel)
2674   Объявляет — FText MipNumberText = FText::AsNumber(MipLevel);
2676   Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("MipLevel", "Mip Level {0}"), MipNumberText), FText::Format(LOCTEXT("MipLevel_Tooltip", "Display Mip Level {0}"), MipNumberText), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleMipLevelChanged, MipLevel), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, MipLevel]() {return SpecifiedMipLevel == MipLevel; }) ) )
2688 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1108363"></a>

## FTextureEditorToolkit::OnGenerateMipMapLevelMenu::__anon25f848db0302

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2683 · function

```
FTextureEditorToolkit::OnGenerateMipMapLevelMenu::__anon25f848db0302()
```

Лямбда AST · строки 2683–2683

```
2683 Захват лямбды — [this, MipLevel]
2683 Возвращает SpecifiedMipLevel == MipLevel
```

<a id="sym-1108364"></a>

## FTextureEditorToolkit::OnGenerateSettingsMenu

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2691 · function

```
TSharedRef<SWidget> FTextureEditorToolkit::OnGenerateSettingsMenu()
```

AST · строки 2691–2697

```
2693 Объявляет — FMenuBuilder MenuBuilder(true, ToolkitCommands);
2694 Вызывает FTextureEditorViewOptionsMenu::MakeMenu(MenuBuilder)
2696 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1108365"></a>

## FTextureEditorToolkit::IsChannelButtonEnabled

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2701 · function

```
bool FTextureEditorToolkit::IsChannelButtonEnabled(ETextureChannelButton Button) const
```

AST · строки 2701–2705

```
2703 Объявляет — EPixelFormatChannelFlags ValidTextureChannels = GetPixelFormatValidChannels(GetPixelFormat());
2704 Возвращает EnumHasAnyFlags(ValidTextureChannels, GetPixelFormatChannelFlagForButton(Button))
```

<a id="sym-1108366"></a>

## FTextureEditorToolkit::GetChannelButtonBackgroundColor

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2707 · function

```
FSlateColor FTextureEditorToolkit::GetChannelButtonBackgroundColor(ETextureChannelButton Button) const
```

AST · строки 2707–2725

```
2709 Объявляет — FSlateColor Dropdown = FAppStyle::Get().GetSlateColor("Colors.Dropdown");
2711 Выбор ветви — switch (Button)
2713   Ветка ETextureChannelButton::Red
2714     Возвращает bIsRedChannel ? FLinearColor::Red : FLinearColor::White
2715   Ветка ETextureChannelButton::Green
2716     Возвращает bIsGreenChannel ? FLinearColor::Green : FLinearColor::White
2717   Ветка ETextureChannelButton::Blue
2718     Возвращает bIsBlueChannel ? FLinearColor::Blue : FLinearColor::White
2719   Ветка ETextureChannelButton::Alpha
2720     Возвращает FLinearColor::White
2721   Ветка default
2722     Вызывает check(false)
2723     Возвращает FSlateColor()
```

<a id="sym-1108367"></a>

## FTextureEditorToolkit::GetChannelButtonForegroundColor

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2727 · function

```
FSlateColor FTextureEditorToolkit::GetChannelButtonForegroundColor(ETextureChannelButton Button) const
```

AST · строки 2727–2745

```
2729 Объявляет — FSlateColor DefaultForeground = FAppStyle::Get().GetSlateColor("Colors.Foreground");
2731 Выбор ветви — switch (Button)
2733   Ветка ETextureChannelButton::Red
2734     Возвращает bIsRedChannel ? FLinearColor::Black : DefaultForeground
2735   Ветка ETextureChannelButton::Green
2736     Возвращает bIsGreenChannel ? FLinearColor::Black : DefaultForeground
2737   Ветка ETextureChannelButton::Blue
2738     Возвращает bIsBlueChannel ? FLinearColor::Black : DefaultForeground
2739   Ветка ETextureChannelButton::Alpha
2740     Возвращает bIsAlphaChannel ? FLinearColor::Black : DefaultForeground
2741   Ветка default
2742     Вызывает check(false)
2743     Возвращает FSlateColor::UseForeground()
```

<a id="sym-1108368"></a>

## FTextureEditorToolkit::OnChannelButtonCheckStateChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2747 · function

```
void FTextureEditorToolkit::OnChannelButtonCheckStateChanged(ETextureChannelButton Button)
```

AST · строки 2747–2767

```
2749 Выбор ветви — switch (Button)
2751   Ветка ETextureChannelButton::Red
2752     Записывает в bIsRedChannel значение !bIsRedChannel
2753     Выходит из ближайшего цикла или switch — break;
2754   Ветка ETextureChannelButton::Green
2755     Записывает в bIsGreenChannel значение !bIsGreenChannel
2756     Выходит из ближайшего цикла или switch — break;
2757   Ветка ETextureChannelButton::Blue
2758     Записывает в bIsBlueChannel значение !bIsBlueChannel
2759     Выходит из ближайшего цикла или switch — break;
2760   Ветка ETextureChannelButton::Alpha
2761     Записывает в bIsAlphaChannel значение !bIsAlphaChannel
2762     Выходит из ближайшего цикла или switch — break;
2763   Ветка default
2764     Вызывает check(false)
2765     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1108369"></a>

## FTextureEditorToolkit::OnGetChannelButtonCheckState

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2769 · function

```
ECheckBoxState FTextureEditorToolkit::OnGetChannelButtonCheckState(ETextureChannelButton Button) const
```

AST · строки 2769–2785

```
2771 Выбор ветви — switch (Button)
2773   Ветка ETextureChannelButton::Red
2774     Возвращает bIsRedChannel ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2775   Ветка ETextureChannelButton::Green
2776     Возвращает bIsGreenChannel ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2777   Ветка ETextureChannelButton::Blue
2778     Возвращает bIsBlueChannel ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2779   Ветка ETextureChannelButton::Alpha
2780     Возвращает bIsAlphaChannel ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
2781   Ветка default
2782     Вызывает check(false)
2783     Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1108370"></a>

## FTextureEditorToolkit::HandleCheckeredBackgroundActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2788 · function

```
void FTextureEditorToolkit::HandleCheckeredBackgroundActionExecute(ETextureEditorBackgrounds Background)
```

AST · строки 2788–2793

```
2790 Объявляет — UTextureEditorSettings& Settings = *GetMutableDefault<UTextureEditorSettings>();
2791 Записывает в Settings.Background значение Background
2792 Вызывает Settings.PostEditChange()
```

<a id="sym-1108371"></a>

## FTextureEditorToolkit::HandleCheckeredBackgroundActionIsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2796 · function

```
bool FTextureEditorToolkit::HandleCheckeredBackgroundActionIsChecked(ETextureEditorBackgrounds Background)
```

AST · строки 2796–2801

```
2798 Объявляет — const UTextureEditorSettings& Settings = *GetDefault<UTextureEditorSettings>();
2800 Возвращает (Background == Settings.Background)
```

<a id="sym-1108372"></a>

## FTextureEditorToolkit::HandleSamplingActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2803 · function

```
void FTextureEditorToolkit::HandleSamplingActionExecute(ETextureEditorSampling InSampling)
```

AST · строки 2803–2811

```
2806 Записывает в Sampling значение InSampling
2808 Объявляет — UTextureEditorSettings& Settings = *GetMutableDefault<UTextureEditorSettings>();
2809 Записывает в Settings.Sampling значение InSampling
2810 Вызывает Settings.PostEditChange()
```

<a id="sym-1108373"></a>

## FTextureEditorToolkit::HandleSamplingActionIsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2814 · function

```
bool FTextureEditorToolkit::HandleSamplingActionIsChecked(ETextureEditorSampling InSampling)
```

Результат определяет оператор == для левого операнда InSampling и правого операнда Sampling.

AST · строки 2814–2817

```
2816 Возвращает InSampling == Sampling
```

<a id="sym-1108374"></a>

## FTextureEditorToolkit::HandleVolumeViewModeActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2820 · function

```
void FTextureEditorToolkit::HandleVolumeViewModeActionExecute(ETextureEditorVolumeViewMode InViewMode)
```

AST · строки 2820–2825

```
2822 Объявляет — UTextureEditorSettings& Settings = *GetMutableDefault<UTextureEditorSettings>();
2823 Записывает в Settings.VolumeViewMode значение InViewMode
2824 Вызывает Settings.PostEditChange()
```

<a id="sym-1108375"></a>

## FTextureEditorToolkit::HandleVolumeViewModeActionIsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2828 · function

```
bool FTextureEditorToolkit::HandleVolumeViewModeActionIsChecked(ETextureEditorVolumeViewMode InViewMode)
```

AST · строки 2828–2833

```
2830 Объявляет — const UTextureEditorSettings& Settings = *GetDefault<UTextureEditorSettings>();
2832 Возвращает (InViewMode == Settings.VolumeViewMode)
```

<a id="sym-1108376"></a>

## FTextureEditorToolkit::HandleCubemapViewModeActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2836 · function

```
void FTextureEditorToolkit::HandleCubemapViewModeActionExecute(ETextureEditorCubemapViewMode InViewMode)
```

AST · строки 2836–2841

```
2838 Объявляет — UTextureEditorSettings& Settings = *GetMutableDefault<UTextureEditorSettings>();
2839 Записывает в Settings.CubemapViewMode значение InViewMode
2840 Вызывает Settings.PostEditChange()
```

<a id="sym-1108377"></a>

## FTextureEditorToolkit::HandleCubemapViewModeActionIsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2844 · function

```
bool FTextureEditorToolkit::HandleCubemapViewModeActionIsChecked(ETextureEditorCubemapViewMode InViewMode)
```

AST · строки 2844–2848

```
2846 Объявляет — UTextureEditorSettings& Settings = *GetMutableDefault<UTextureEditorSettings>();
2847 Возвращает Settings.CubemapViewMode == InViewMode
```

<a id="sym-1108378"></a>

## FTextureEditorToolkit::HandleCompressNowActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2850 · function

```
void FTextureEditorToolkit::HandleCompressNowActionExecute()
```

AST · строки 2850–2872

```
2852 Если ( ! CanRecompressTexture(Texture) )
2854   Завершает вызов без значения
2857 Вызывает GWarn->BeginSlowTask(NSLOCTEXT("TextureEditor", "CompressNow", "Compressing 1 Textures that have Defer Compression set"), true)
2861 Если (Texture->DeferCompression)
2863   Вызывает Texture->BlockOnAnyAsyncBuild()
2864   Записывает в Texture->DeferCompression значение false
2866   Вызывает Texture->PostEditChange()
2868   Вызывает PopulateQuickInfo()
2871 Вызывает GWarn->EndSlowTask()
```

<a id="sym-1108379"></a>

## FTextureEditorToolkit::HandleCompressNowActionCanExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2875 · function

```
bool FTextureEditorToolkit::HandleCompressNowActionCanExecute() const
```

AST · строки 2875–2878

```
2877 Возвращает (Texture->DeferCompression != 0)
```

<a id="sym-1108380"></a>

## FTextureEditorToolkit::HandleFitToViewportActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2881 · function

```
void FTextureEditorToolkit::HandleFitToViewportActionExecute()
```

Передаёт управление SetZoomMode с аргументами ETextureEditorZoomMode::Fit. Сам вызов записан как отдельная инструкция.

AST · строки 2881–2884

```
2883 Вызывает SetZoomMode(ETextureEditorZoomMode::Fit)
```

<a id="sym-1108381"></a>

## FTextureEditorToolkit::HandleFillToViewportActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2887 · function

```
void FTextureEditorToolkit::HandleFillToViewportActionExecute()
```

Передаёт управление SetZoomMode с аргументами ETextureEditorZoomMode::Fill. Сам вызов записан как отдельная инструкция.

AST · строки 2887–2890

```
2889 Вызывает SetZoomMode(ETextureEditorZoomMode::Fill)
```

<a id="sym-1108382"></a>

## FTextureEditorToolkit::HandleZoomToNaturalActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2892 · function

```
void FTextureEditorToolkit::HandleZoomToNaturalActionExecute()
```

Передаёт управление SetCustomZoomLevel с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 2892–2895

```
2894 Вызывает SetCustomZoomLevel(1)
```

<a id="sym-1108383"></a>

## FTextureEditorToolkit::HandleMipLevelCheckBoxCheckedStateChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2897 · function

```
void FTextureEditorToolkit::HandleMipLevelCheckBoxCheckedStateChanged(ECheckBoxState InNewState)
```

AST · строки 2897–2900

```
2899 Записывает в bUseSpecifiedMipLevel значение InNewState == ECheckBoxState::Checked
```

<a id="sym-1108384"></a>

## FTextureEditorToolkit::HandleMipLevelCheckBoxIsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2903 · function

```
ECheckBoxState FTextureEditorToolkit::HandleMipLevelCheckBoxIsChecked() const
```

AST · строки 2903–2906

```
2905 Возвращает GetUseSpecifiedMip() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1108385"></a>

## FTextureEditorToolkit::HandleMipLevelCheckBoxIsEnabled

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2909 · function

```
bool FTextureEditorToolkit::HandleMipLevelCheckBoxIsEnabled() const
```

AST · строки 2909–2912

```
2911 Возвращает GetMaxMipLevel().Get(MIPLEVEL_MAX) > 0
```

<a id="sym-1108386"></a>

## FTextureEditorToolkit::HandleMipLevelChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2914 · function

```
void FTextureEditorToolkit::HandleMipLevelChanged(int32 NewMipLevel)
```

AST · строки 2914–2920

```
2916 Записывает в SpecifiedMipLevel значение FMath::Clamp<int32>(NewMipLevel, MIPLEVEL_MIN, GetMaxMipLevel().Get(MIPLEVEL_MAX))
2917 Вызывает PopulateQuickInfo()
2919 Вызывает MipLevelTextBlock->SetText(FText::Format(LOCTEXT("MipLevel", "Mip Level {0}"), SpecifiedMipLevel))
```

<a id="sym-1108387"></a>

## FTextureEditorToolkit::HandleMipLevelEntryBoxValue

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2922 · function

```
TOptional<int32> FTextureEditorToolkit::HandleMipLevelEntryBoxValue() const
```

AST · строки 2922–2925

```
2924 Возвращает SpecifiedMipLevel
```

<a id="sym-1108388"></a>

## FTextureEditorToolkit::HandleMipMapMinusButtonClicked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2927 · function

```
FReply FTextureEditorToolkit::HandleMipMapMinusButtonClicked()
```

AST · строки 2927–2932

```
2929 Вызывает HandleMipLevelChanged(--SpecifiedMipLevel)
2931 Возвращает FReply::Handled()
```

<a id="sym-1108389"></a>

## FTextureEditorToolkit::HandleMipMapPlusButtonClicked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2934 · function

```
FReply FTextureEditorToolkit::HandleMipMapPlusButtonClicked()
```

AST · строки 2934–2939

```
2936 Вызывает HandleMipLevelChanged(++SpecifiedMipLevel)
2938 Возвращает FReply::Handled()
```

<a id="sym-1108390"></a>

## FTextureEditorToolkit::HandleLayerEntryBoxChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2941 · function

```
void FTextureEditorToolkit::HandleLayerEntryBoxChanged(int32 NewLayer)
```

AST · строки 2941–2945

```
2943 Записывает в SpecifiedLayer значение FMath::Clamp<int32>(NewLayer, 0, Texture->Source.GetNumLayers() - 1)
2944 Вызывает PopulateQuickInfo()
```

<a id="sym-1108391"></a>

## FTextureEditorToolkit::HandleLayerEntryBoxValue

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2948 · function

```
TOptional<int32> FTextureEditorToolkit::HandleLayerEntryBoxValue() const
```

AST · строки 2948–2951

```
2950 Возвращает SpecifiedLayer
```

<a id="sym-1108392"></a>

## FTextureEditorToolkit::HasLayers

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2953 · function

```
bool FTextureEditorToolkit::HasLayers() const
```

AST · строки 2953–2956

```
2955 Возвращает Texture->Source.GetNumLayers() > 1
```

<a id="sym-1108393"></a>

## FTextureEditorToolkit::HasSlices

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2958 · function

```
bool FTextureEditorToolkit::HasSlices() const
```

Возвращает результат IsArrayTexture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2958–2962

```
2961 Возвращает IsArrayTexture()
```

<a id="sym-1108394"></a>

## FTextureEditorToolkit::GetNumSlices

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2964 · function

```
int32 FTextureEditorToolkit::GetNumSlices() const
```

AST · строки 2964–2980

```
2966 Если (Texture->IsA(UTexture2DArray::StaticClass()))
2968   Возвращает Cast<UTexture2DArray>(Texture)->GetArraySize()
2970 Иначе
2970   Если (Texture->IsA(UTextureRenderTarget2DArray::StaticClass()))
2972     Возвращает Cast<UTextureRenderTarget2DArray>(Texture)->GetSurfaceArraySize()
2974   Иначе
2974     Если (Texture->IsA(UTextureCubeArray::StaticClass()))
2977       Возвращает Cast<UTextureCubeArray>(Texture)->GetSurfaceArraySize() / 6
2979 Возвращает 1
```

<a id="sym-1108395"></a>

## FTextureEditorToolkit::HandleSliceCheckBoxIsEnabled

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2982 · function

```
bool FTextureEditorToolkit::HandleSliceCheckBoxIsEnabled() const
```

AST · строки 2982–2985

```
2984 Возвращает GetNumSlices() > 1
```

<a id="sym-1108396"></a>

## FTextureEditorToolkit::HandleSliceCheckBoxIsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2987 · function

```
ECheckBoxState FTextureEditorToolkit::HandleSliceCheckBoxIsChecked() const
```

AST · строки 2987–2990

```
2989 Возвращает GetUseSpecifiedSlice() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1108397"></a>

## FTextureEditorToolkit::HandleSliceCheckBoxCheckedStateChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2992 · function

```
void FTextureEditorToolkit::HandleSliceCheckBoxCheckedStateChanged(ECheckBoxState InNewState)
```

AST · строки 2992–2995

```
2994 Записывает в bUseSpecifiedSlice значение InNewState == ECheckBoxState::Checked
```

<a id="sym-1108398"></a>

## FTextureEditorToolkit::HandleSliceEntryBoxValue

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 2997 · function

```
TOptional<int32> FTextureEditorToolkit::HandleSliceEntryBoxValue() const
```

AST · строки 2997–3000

```
2999 Возвращает FMath::Clamp<int32>(SpecifiedSlice, 0, GetMaxSlice().Get(0))
```

<a id="sym-1108399"></a>

## FTextureEditorToolkit::HandleSliceEntryBoxChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3002 · function

```
void FTextureEditorToolkit::HandleSliceEntryBoxChanged(int32 NewSlice)
```

AST · строки 3002–3006

```
3004 Записывает в SpecifiedSlice значение FMath::Clamp<int32>(NewSlice, 0, GetMaxSlice().Get(0))
3005 Вызывает PopulateQuickInfo()
```

<a id="sym-1108400"></a>

## FTextureEditorToolkit::HandleFaceCheckBoxIsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3008 · function

```
ECheckBoxState FTextureEditorToolkit::HandleFaceCheckBoxIsChecked() const
```

AST · строки 3008–3011

```
3010 Возвращает GetUseSpecifiedFace() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1108401"></a>

## FTextureEditorToolkit::HandleFaceCheckBoxCheckedStateChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3013 · function

```
void FTextureEditorToolkit::HandleFaceCheckBoxCheckedStateChanged(ECheckBoxState InNewState)
```

AST · строки 3013–3016

```
3015 Записывает в bUseSpecifiedFace значение InNewState == ECheckBoxState::Checked
```

<a id="sym-1108402"></a>

## FTextureEditorToolkit::HandleFaceEntryBoxValue

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3018 · function

```
TOptional<int32> FTextureEditorToolkit::HandleFaceEntryBoxValue() const
```

AST · строки 3018–3021

```
3020 Возвращает FMath::Clamp<int32>(SpecifiedFace, 0, 5)
```

<a id="sym-1108403"></a>

## FTextureEditorToolkit::HandleFaceEntryBoxChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3023 · function

```
void FTextureEditorToolkit::HandleFaceEntryBoxChanged(int32 NewFace)
```

AST · строки 3023–3027

```
3025 Записывает в SpecifiedFace значение FMath::Clamp<int32>(NewFace, 0, 5)
3026 Вызывает PopulateQuickInfo()
```

<a id="sym-1108404"></a>

## FTextureEditorToolkit::HandleView3DCheckBoxIsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3029 · function

```
ECheckBoxState FTextureEditorToolkit::HandleView3DCheckBoxIsChecked() const
```

AST · строки 3029–3040

```
3031 Если (IsVolumeTexture())
3033   Возвращает GetVolumeViewMode() == TextureEditorVolumeViewMode_VolumeTrace ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
3035 Иначе
3037   Вызывает check(IsCubeTexture())
3038   Возвращает GetCubemapViewMode() == TextureEditorCubemapViewMode_3DView ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1108405"></a>

## FTextureEditorToolkit::HandleView3DCheckBoxCheckedStateChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3042 · function

```
void FTextureEditorToolkit::HandleView3DCheckBoxCheckedStateChanged(ECheckBoxState InNewState)
```

AST · строки 3042–3053

```
3044 Если (IsVolumeTexture())
3046   Вызывает SetVolumeViewMode(InNewState == ECheckBoxState::Checked ? TextureEditorVolumeViewMode_VolumeTrace : TextureEditorVolumeViewMode_DepthSlices)
3048 Иначе
3050   Вызывает check(IsCubeTexture())
3051   Вызывает SetCubemapViewMode(InNewState == ECheckBoxState::Checked ? TextureEditorCubemapViewMode_3DView : TextureEditorCubemapViewMode_2DView)
```

<a id="sym-1108406"></a>

## FTextureEditorToolkit::HandleReimportActionCanExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3055 · function

```
bool FTextureEditorToolkit::HandleReimportActionCanExecute() const
```

AST · строки 3055–3063

```
3057 Если (Texture->IsA<ULightMapTexture2D>() || Texture->IsA<UShadowMapTexture2D>() || Texture->IsA<UTexture2DDynamic>() || Texture->IsA<UTextureRenderTarget>() || Texture->IsA<UCurveLinearColorAtlas>())
3059   Возвращает false
3062 Возвращает true
```

<a id="sym-1108407"></a>

## FTextureEditorToolkit::HandleReimportActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3066 · function

```
void FTextureEditorToolkit::HandleReimportActionExecute()
```

AST · строки 3066–3069

```
3068 Вызывает FReimportManager::Instance()->ReimportAsync(Texture, /*bAskForNewFileIfMissing=*/true)
```

<a id="sym-1108408"></a>

## FTextureEditorToolkit::HandleReimportManagerPostReimport

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3072 · function

```
void FTextureEditorToolkit::HandleReimportManagerPostReimport(UObject * InObject,bool bSuccess)
```

AST · строки 3072–3082

```
3075 Если (InObject != Texture)
3077   Завершает вызов без значения
3081 Вызывает TextureViewport->EnableRendering()
```

<a id="sym-1108409"></a>

## FTextureEditorToolkit::HandleReimportManagerPreReimport

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3085 · function

```
void FTextureEditorToolkit::HandleReimportManagerPreReimport(UObject * InObject)
```

AST · строки 3085–3095

```
3088 Если (InObject != Texture)
3090   Завершает вызов без значения
3094 Вызывает TextureViewport->DisableRendering()
```

<a id="sym-1108410"></a>

## FTextureEditorToolkit::HandleAssetPostImport

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3097 · function

```
void FTextureEditorToolkit::HandleAssetPostImport(UFactory * InFactory,UObject * InObject)
```

AST · строки 3097–3104

```
3099 Если (Cast<UTexture>(InObject) != nullptr && InObject == Texture && TexturePropertiesWidget != nullptr )
3102   Вызывает TexturePropertiesWidget->SetObject(InObject)
```

<a id="sym-1108411"></a>

## FTextureEditorToolkit::HandleDesaturationChannelActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3106 · function

```
void FTextureEditorToolkit::HandleDesaturationChannelActionExecute()
```

AST · строки 3106–3109

```
3108 Записывает в bIsDesaturation значение !bIsDesaturation
```

<a id="sym-1108412"></a>

## FTextureEditorToolkit::HandleDesaturationChannelActionIsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3112 · function

```
bool FTextureEditorToolkit::HandleDesaturationChannelActionIsChecked() const
```

AST · строки 3112–3115

```
3114 Возвращает bIsDesaturation
```

<a id="sym-1108413"></a>

## FTextureEditorToolkit::HandleSettingsActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3118 · function

```
void FTextureEditorToolkit::HandleSettingsActionExecute()
```

AST · строки 3118–3121

```
3120 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "ContentEditors", "TextureEditor")
```

<a id="sym-1108414"></a>

## FTextureEditorToolkit::HandleTabSpawnerSpawnPlatforms

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3124 · function

```
TSharedRef<SDockTab> FTextureEditorToolkit::HandleTabSpawnerSpawnPlatforms(const FSpawnTabArgs & Args)
```

AST · строки 3124–3135

```
3126 Вызывает check(Args.GetTabId() == PlatformsTabId)
3128 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("TexturePlatformsTitle", "Platforms")) [ PlatformsTabContainer.ToSharedRef() ];
3134 Возвращает SpawnedTab
```

<a id="sym-1108415"></a>

## FTextureEditorToolkit::HandleTabSpawnerSpawnOodle

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3137 · function

```
TSharedRef<SDockTab> FTextureEditorToolkit::HandleTabSpawnerSpawnOodle(const FSpawnTabArgs & Args)
```

AST · строки 3137–3148

```
3139 Вызывает check(Args.GetTabId() == OodleTabId)
3141 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("TextureOodleTitle", "Oodle")) [ OodleTabContainer.ToSharedRef() ];
3147 Возвращает SpawnedTab
```

<a id="sym-1108416"></a>

## FTextureEditorToolkit::HandleTabSpawnerSpawnProperties

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3150 · function

```
TSharedRef<SDockTab> FTextureEditorToolkit::HandleTabSpawnerSpawnProperties(const FSpawnTabArgs & Args)
```

AST · строки 3150–3163

```
3152 Вызывает check(Args.GetTabId() == PropertiesTabId)
3154 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("TexturePropertiesTitle", "Details")) [ TextureProperties.ToSharedRef() ];
3160 Вызывает PopulateQuickInfo()
3162 Возвращает SpawnedTab
```

<a id="sym-1108417"></a>

## FTextureEditorToolkit::HandleTabSpawnerSpawnViewport

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3166 · function

```
TSharedRef<SDockTab> FTextureEditorToolkit::HandleTabSpawnerSpawnViewport(const FSpawnTabArgs & Args)
```

AST · строки 3166–3175

```
3168 Вызывает check(Args.GetTabId() == ViewportTabId)
3170 Возвращает SNew(SDockTab) .Label(LOCTEXT("TextureViewportTitle", "Viewport")) [ TextureViewport.ToSharedRef() ]
```

<a id="sym-1108418"></a>

## FTextureEditorToolkit::HandleTextureBorderActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3178 · function

```
void FTextureEditorToolkit::HandleTextureBorderActionExecute()
```

AST · строки 3178–3183

```
3180 Объявляет — UTextureEditorSettings& Settings = *GetMutableDefault<UTextureEditorSettings>();
3181 Записывает в Settings.TextureBorderEnabled значение !Settings.TextureBorderEnabled
3182 Вызывает Settings.PostEditChange()
```

<a id="sym-1108419"></a>

## FTextureEditorToolkit::HandleTextureBorderActionIsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3186 · function

```
bool FTextureEditorToolkit::HandleTextureBorderActionIsChecked() const
```

AST · строки 3186–3191

```
3188 Объявляет — const UTextureEditorSettings& Settings = *GetDefault<UTextureEditorSettings>();
3190 Возвращает Settings.TextureBorderEnabled
```

<a id="sym-1108420"></a>

## FTextureEditorToolkit::HandleExposureBiasWidgetVisibility

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3193 · function

```
EVisibility FTextureEditorToolkit::HandleExposureBiasWidgetVisibility() const
```

AST · строки 3193–3204

```
3195 Если (Texture)
3197   Объявляет — FTexturePlatformData** RunningPlatformDataPtr = Texture->GetRunningPlatformData();
3198   Если (RunningPlatformDataPtr && *RunningPlatformDataPtr && IsHDR((*RunningPlatformDataPtr)->PixelFormat))
3200     Возвращает EVisibility::Visible
3203 Возвращает EVisibility::Collapsed
```

<a id="sym-1108421"></a>

## FTextureEditorToolkit::HandleExposureBiasBoxValue

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3207 · function

```
TOptional<int32> FTextureEditorToolkit::HandleExposureBiasBoxValue() const
```

Возвращает результат GetExposureBias без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3207–3210

```
3209 Возвращает GetExposureBias()
```

<a id="sym-1108422"></a>

## FTextureEditorToolkit::HandleExposureBiasBoxValueChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3212 · function

```
void FTextureEditorToolkit::HandleExposureBiasBoxValueChanged(int32 NewExposure)
```

Выполняет присваивание ExposureBias из NewExposure. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3212–3215

```
3214 Записывает в ExposureBias значение NewExposure
```

<a id="sym-1108423"></a>

## FTextureEditorToolkit::HandleOpacitySliderChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3217 · function

```
void FTextureEditorToolkit::HandleOpacitySliderChanged(float NewValue)
```

Передаёт управление SetVolumeOpacity с аргументами NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 3217–3220

```
3219 Вызывает SetVolumeOpacity(NewValue)
```

<a id="sym-1108424"></a>

## FTextureEditorToolkit::HandleOpacitySliderValue

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3222 · function

```
TOptional<float> FTextureEditorToolkit::HandleOpacitySliderValue() const
```

Возвращает результат GetVolumeOpacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3222–3225

```
3224 Возвращает GetVolumeOpacity()
```

<a id="sym-1108425"></a>

## FTextureEditorToolkit::HandleViewOptionsMenuButtonClicked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3228 · function

```
FReply FTextureEditorToolkit::HandleViewOptionsMenuButtonClicked()
```

AST · строки 3228–3240

```
3230 Если (ViewOptionsMenuAnchor->ShouldOpenDueToClick())
3232   Вызывает ViewOptionsMenuAnchor->SetIsOpen(true)
3234 Иначе
3236   Вызывает ViewOptionsMenuAnchor->SetIsOpen(false)
3239 Возвращает FReply::Handled()
```

<a id="sym-1108426"></a>

## FTextureEditorToolkit::HandleZoomMenuEntryClicked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3242 · function

```
void FTextureEditorToolkit::HandleZoomMenuEntryClicked(double ZoomValue)
```

Передаёт управление SetCustomZoomLevel с аргументами ZoomValue. Сам вызов записан как отдельная инструкция.

AST · строки 3242–3245

```
3244 Вызывает SetCustomZoomLevel(ZoomValue)
```

<a id="sym-1108427"></a>

## FTextureEditorToolkit::HandleZoomMenuFillClicked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3247 · function

```
void FTextureEditorToolkit::HandleZoomMenuFillClicked()
```

Передаёт управление SetZoomMode с аргументами ETextureEditorZoomMode::Fill. Сам вызов записан как отдельная инструкция.

AST · строки 3247–3250

```
3249 Вызывает SetZoomMode(ETextureEditorZoomMode::Fill)
```

<a id="sym-1108428"></a>

## FTextureEditorToolkit::HandleZoomMenuFitClicked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3252 · function

```
void FTextureEditorToolkit::HandleZoomMenuFitClicked()
```

Передаёт управление SetZoomMode с аргументами ETextureEditorZoomMode::Fit. Сам вызов записан как отдельная инструкция.

AST · строки 3252–3255

```
3254 Вызывает SetZoomMode(ETextureEditorZoomMode::Fit)
```

<a id="sym-1108429"></a>

## FTextureEditorToolkit::IsZoomMenuFillChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3257 · function

```
bool FTextureEditorToolkit::IsZoomMenuFillChecked() const
```

Возвращает результат IsCurrentZoomMode с аргументами ETextureEditorZoomMode::Fill. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3257–3260

```
3259 Возвращает IsCurrentZoomMode(ETextureEditorZoomMode::Fill)
```

<a id="sym-1108430"></a>

## FTextureEditorToolkit::IsZoomMenuFitChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3262 · function

```
bool FTextureEditorToolkit::IsZoomMenuFitChecked() const
```

Возвращает результат IsCurrentZoomMode с аргументами ETextureEditorZoomMode::Fit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3262–3265

```
3264 Возвращает IsCurrentZoomMode(ETextureEditorZoomMode::Fit)
```

<a id="sym-1108431"></a>

## FTextureEditorToolkit::HandleZoomPercentageText

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3267 · function

```
FText FTextureEditorToolkit::HandleZoomPercentageText() const
```

AST · строки 3267–3288

```
3269 Объявляет — double DisplayedZoomLevel = CalculateDisplayedZoomLevel();
3270 Объявляет — FText ZoomLevelPercent = FText::AsPercent(DisplayedZoomLevel);
3273 Объявляет — static const FText ZoomModeWithPercentFormat = LOCTEXT("ZoomModeWithPercentFormat", "{ZoomMode} ({ZoomPercent})");
3274 Если (GetZoomMode() == ETextureEditorZoomMode::Fit)
3276   Объявляет — static const FText ZoomModeFit = LOCTEXT("ZoomModeFit", "Fit");
3277   Возвращает FText::FormatNamed(ZoomModeWithPercentFormat, TEXT("ZoomMode"), ZoomModeFit, TEXT("ZoomPercent"), ZoomLevelPercent)
3280 Если (GetZoomMode() == ETextureEditorZoomMode::Fill)
3282   Объявляет — static const FText ZoomModeFill = LOCTEXT("ZoomModeFill", "Fill");
3283   Возвращает FText::FormatNamed(ZoomModeWithPercentFormat, TEXT("ZoomMode"), ZoomModeFill, TEXT("ZoomPercent"), ZoomLevelPercent)
3287 Возвращает ZoomLevelPercent
```

<a id="sym-1108432"></a>

## FTextureEditorToolkit::HandleZoomSliderChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3290 · function

```
void FTextureEditorToolkit::HandleZoomSliderChanged(float SliderValue)
```

AST · строки 3290–3297

```
3293 Объявляет — double Octaves = log2( MaxZoom/MinZoom );
3294 Объявляет — double ZoomValue = pow(2.0,SliderValue * Octaves) * MinZoom;
3296 Вызывает SetCustomZoomLevel((float)ZoomValue)
```

<a id="sym-1108433"></a>

## FTextureEditorToolkit::HandleZoomSliderValue

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3299 · function

```
float FTextureEditorToolkit::HandleZoomSliderValue() const
```

AST · строки 3299–3306

```
3301 Объявляет — double ZoomValue = CalculateDisplayedZoomLevel();
3302 Объявляет — double Octaves = log2( MaxZoom/MinZoom );
3303 Объявляет — double SliderValue = log2( ZoomValue/MinZoom ) / Octaves;
3305 Возвращает (float)SliderValue
```

<a id="sym-1108434"></a>

## FTextureEditorToolkit::GetEditorOodleSettingsEffort

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3308 · function

```
int32 FTextureEditorToolkit::GetEditorOodleSettingsEffort() const
```

AST · строки 3308–3311

```
3310 Возвращает CustomEncoding->OodleEncodeEffort
```

<a id="sym-1108435"></a>

## FTextureEditorToolkit::EditorOodleSettingsEffortChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3313 · function

```
void FTextureEditorToolkit::EditorOodleSettingsEffortChanged(int32 NewValue,ESelectInfo::Type SelectionType)
```

AST · строки 3313–3323

```
3315 Объявляет — bool bChanged = CustomEncoding->OodleEncodeEffort != NewValue;
3317 Записывает в CustomEncoding->OodleEncodeEffort значение IntCastChecked<uint8>(NewValue)
3319 Если (CustomEncoding->bUseCustomEncode && bChanged)
3321   Вызывает PostTextureRecode()
```

<a id="sym-1108436"></a>

## FTextureEditorToolkit::GetEditorOodleSettingsTiling

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3325 · function

```
int32 FTextureEditorToolkit::GetEditorOodleSettingsTiling() const
```

AST · строки 3325–3328

```
3327 Возвращает CustomEncoding->OodleUniversalTiling
```

<a id="sym-1108437"></a>

## FTextureEditorToolkit::EditorOodleSettingsTilingChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3330 · function

```
void FTextureEditorToolkit::EditorOodleSettingsTilingChanged(int32 NewValue,ESelectInfo::Type SelectionType)
```

AST · строки 3330–3339

```
3332 Объявляет — bool bChanged = CustomEncoding->OodleUniversalTiling != NewValue;
3333 Записывает в CustomEncoding->OodleUniversalTiling значение IntCastChecked<uint8>(NewValue)
3335 Если (CustomEncoding->bUseCustomEncode && bChanged)
3337   Вызывает PostTextureRecode()
```

<a id="sym-1108438"></a>

## FTextureEditorToolkit::GetEditorOodleSettingsRDO

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3341 · function

```
TOptional<int32> FTextureEditorToolkit::GetEditorOodleSettingsRDO() const
```

AST · строки 3341–3344

```
3343 Возвращает CustomEncoding->OodleRDOLambda
```

<a id="sym-1108439"></a>

## FTextureEditorToolkit::EditorOodleSettingsRDOCommitted

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3346 · function

```
void FTextureEditorToolkit::EditorOodleSettingsRDOCommitted(int32 NewValue,ETextCommit::Type CommitType)
```

AST · строки 3346–3365

```
3348 Если (NewValue > 100)
3350   Записывает в NewValue значение 100
3352 Если (NewValue < 0)
3354   Записывает в NewValue значение 0
3357 Объявляет — bool bChanged = CustomEncoding->OodleRDOLambda != (int8)NewValue;
3359 Записывает в CustomEncoding->OodleRDOLambda значение (int8)NewValue
3361 Если (CustomEncoding->bUseCustomEncode && bChanged)
3363   Вызывает PostTextureRecode()
```

<a id="sym-1108440"></a>

## FTextureEditorToolkit::EditorOodleSettingsEnabled

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3368 · function

```
bool FTextureEditorToolkit::EditorOodleSettingsEnabled() const
```

AST · строки 3368–3371

```
3370 Возвращает CustomEncoding->bUseCustomEncode
```

<a id="sym-1108441"></a>

## FTextureEditorToolkit::UseEditorOodleSettingsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3373 · function

```
ECheckBoxState FTextureEditorToolkit::UseEditorOodleSettingsChecked() const
```

Выбирает возвращаемое выражение по условию CustomEncoding->bUseCustomEncode. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 3373–3376

```
3375 Возвращает CustomEncoding->bUseCustomEncode ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1108442"></a>

## FTextureEditorToolkit::OnUseEditorOodleSettingsChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3378 · function

```
void FTextureEditorToolkit::OnUseEditorOodleSettingsChanged(ECheckBoxState NewState)
```

AST · строки 3378–3385

```
3382 Записывает в CustomEncoding->bUseCustomEncode значение NewState == ECheckBoxState::Checked ? true : false
3384 Вызывает PostTextureRecode()
```

<a id="sym-1108443"></a>

## FTextureEditorToolkit::MakeChannelControlWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3387 · function

```
TSharedRef<SWidget> FTextureEditorToolkit::MakeChannelControlWidget()
```

AST · строки 3387–3471

```
3389 Объявляет — auto OnChannelCheckStateChanged = [this](ECheckBoxState NewState, ETextureChannelButton Button) { OnChannelButtonCheckStateChanged(Button); };
3394 Объявляет — TSharedRef<SWidget> ChannelControl = SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f) .AutoWidth() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "TextureEditor.ChannelButtonStyle") .BorderBackgroundColor(this, &FTextureEditorToolkit::GetChannelButtonBackgroundColor, ETextureChannelButton::Red) .ForegroundColor(this, &FTextureEditorToolkit::GetChannelButtonForegroundColor, ETextureChannelButton::Red) .OnCheckStateChanged_Lambda(OnChannelCheckStateChanged, ETextureChannelButton::Red) .IsChecked(this, &FTextureEditorToolkit::OnGetChannelButtonCheckState, ETextureChannelButton::Red) .IsEnabled(this, &FTextureEditorToolkit::IsChannelButtonEnabled, ETextureChannelButton::Red) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("TextureEditor.ChannelButtonFont")) .Text(FText::FromString("R")) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f) .AutoWidth() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "TextureEditor.ChannelButtonStyle") .BorderBackgroundColor(this, &FTextureEditorToolkit::GetChannelButtonBackgroundColor, ETextureChannelButton::Green) .ForegroundColor(this, &FTextureEditorToolkit::GetChannelButtonForegroundColor, ETextureChannelButton::Green) .OnCheckStateChanged_Lambda(OnChannelCheckStateChanged, ETextureChannelButton::Green) .IsChecked(this, &FTextureEditorToolkit::OnGetChannelButtonCheckState, ETextureChannelButton::Green) .IsEnabled(this, &FTextureEditorToolkit::IsChannelButtonEnabled, ETextureChannelButton::Green) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("TextureEditor.ChannelButtonFont")) .Text(FText::FromString("G")) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f) .AutoWidth() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "TextureEditor.ChannelButtonStyle") .BorderBackgroundColor(this, &FTextureEditorToolkit::GetChannelButtonBackgroundColor, ETextureChannelButton::Blue) .ForegroundColor(this, &FTextureEditorToolkit::GetChannelButtonForegroundColor, ETextureChannelButton::Blue) .OnCheckStateChanged_Lambda(OnChannelCheckStateChanged, ETextureChannelButton::Blue) .IsChecked(this, &FTextureEditorToolkit::OnGetChannelButtonCheckState, ETextureChannelButton::Blue) .IsEnabled(this, &FTextureEditorToolkit::IsChannelButtonEnabled, ETextureChannelButton::Blue) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("TextureEditor.ChannelButtonFont")) .Text(FText::FromString("B")) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f) .AutoWidth() [ SNew(SCheckBox) .Style(FAppStyle::Get(), "TextureEditor.ChannelButtonStyle") .BorderBackgroundColor(this, &FTextureEditorToolkit::GetChannelButtonBackgroundColor, ETextureChannelButton::Alpha) .ForegroundColor(this, &FTextureEditorToolkit::GetChannelButtonForegroundColor, ETextureChannelButton::Alpha) .OnCheckStateChanged_Lambda(OnChannelCheckStateChanged, ETextureChannelButton::Alpha) .IsChecked(this, &FTextureEditorToolkit::OnGetChannelButtonCheckState, ETextureChannelButton::Alpha) .IsEnabled(this, &FTextureEditorToolkit::IsChannelButtonEnabled, ETextureChannelButton::Alpha) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("TextureEditor.ChannelButtonFont")) .Text(FText::FromString("A")) ] ];
3470 Возвращает ChannelControl
```

<a id="sym-1108444"></a>

## FTextureEditorToolkit::MakeChannelControlWidget::__anon25f848db0402

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3390 · function

```
FTextureEditorToolkit::MakeChannelControlWidget::__anon25f848db0402(ECheckBoxState NewState, ETextureChannelButton Button)
```

Лямбда AST · строки 3390–3392

```
3389 Захват лямбды — [this]
3391 Вызывает OnChannelButtonCheckStateChanged(Button)
```

<a id="sym-1108445"></a>

## FTextureEditorToolkit::MakeLODControlWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3473 · function

```
TSharedRef<SWidget> FTextureEditorToolkit::MakeLODControlWidget()
```

AST · строки 3473–3535

```
3475 Объявляет — TSharedRef<SWidget> LODControl = SNew(SBox) .WidthOverride(212.0f) [ SNew(SHorizontalBox) .IsEnabled(this, &FTextureEditorToolkit::HandleMipLevelCheckBoxIsEnabled) + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 2.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &FTextureEditorToolkit::HandleMipLevelCheckBoxIsChecked) .OnCheckStateChanged(this, &FTextureEditorToolkit::HandleMipLevelCheckBoxCheckedStateChanged) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f, 4.0f, 0.0f) [ SNew(SComboButton) .IsEnabled(this, &FTextureEditorToolkit::GetUseSpecifiedMip) .OnGetMenuContent(this, &FTextureEditorToolkit::OnGenerateMipMapLevelMenu) .ButtonContent() [ SAssignNew(MipLevelTextBlock, STextBlock) .Text(FText::Format(LOCTEXT("MipLevel", "Mip Level {0}"), SpecifiedMipLevel)) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "TextureEditor.MipmapButtonStyle") .OnClicked(this, &FTextureEditorToolkit::HandleMipMapPlusButtonClicked) .IsEnabled(this, &FTextureEditorToolkit::GetUseSpecifiedMip) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Plus")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "TextureEditor.MipmapButtonStyle") .OnClicked(this, &FTextureEditorToolkit::HandleMipMapMinusButtonClicked) .IsEnabled(this, &FTextureEditorToolkit::GetUseSpecifiedMip) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Minus")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ];
3534 Возвращает LODControl
```

<a id="sym-1108446"></a>

## FTextureEditorToolkit::MakeLayerControlWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3537 · function

```
TSharedRef<SWidget> FTextureEditorToolkit::MakeLayerControlWidget()
```

AST · строки 3537–3565

```
3539 Объявляет — TSharedRef<SWidget> LayerControl = SNew(SBox) .WidthOverride(160.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 4.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(NSLOCTEXT("TextureEditor", "Layer", "Layer")) ] + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<int32>) .AllowSpin(true) .MinSliderValue(0) .MaxSliderValue(this, &FTextureEditorToolkit::GetMaxLayer) .Value(this, &FTextureEditorToolkit::HandleLayerEntryBoxValue) .OnValueChanged(this, &FTextureEditorToolkit::HandleLayerEntryBoxChanged) ] ];
3564 Возвращает LayerControl
```

<a id="sym-1108447"></a>

## FTextureEditorToolkit::MakeSliceControlWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3567 · function

```
TSharedRef<SWidget> FTextureEditorToolkit::MakeSliceControlWidget()
```

AST · строки 3567–3606

```
3569 Объявляет — TSharedRef<SWidget> SliceControl = SNew(SBox) .WidthOverride(212.0f) [ SNew(SHorizontalBox) .IsEnabled(this, &FTextureEditorToolkit::HandleSliceCheckBoxIsEnabled) + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 4.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(NSLOCTEXT("TextureEditor", "Slice", "Slice")) ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 2.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &FTextureEditorToolkit::HandleSliceCheckBoxIsChecked) .OnCheckStateChanged(this, &FTextureEditorToolkit::HandleSliceCheckBoxCheckedStateChanged) ] + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<int32>) .IsEnabled(this, &FTextureEditorToolkit::GetUseSpecifiedSlice) .AllowSpin(true) .MinSliderValue(0) .MaxSliderValue(this, &FTextureEditorToolkit::GetMaxSlice) .Value(this, &FTextureEditorToolkit::HandleSliceEntryBoxValue) .OnValueChanged(this, &FTextureEditorToolkit::HandleSliceEntryBoxChanged) ] ];
3605 Возвращает SliceControl
```

<a id="sym-1108448"></a>

## FTextureEditorToolkit::MakeFaceControlWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3608 · function

```
TSharedRef<SWidget> FTextureEditorToolkit::MakeFaceControlWidget()
```

AST · строки 3608–3646

```
3610 Объявляет — TSharedRef<SWidget> FaceControl = SNew(SBox) .WidthOverride(212.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 4.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(NSLOCTEXT("TextureEditor", "Face", "Face")) ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 2.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &FTextureEditorToolkit::HandleFaceCheckBoxIsChecked) .OnCheckStateChanged(this, &FTextureEditorToolkit::HandleFaceCheckBoxCheckedStateChanged) ] + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<int32>) .IsEnabled(this, &FTextureEditorToolkit::GetUseSpecifiedFace) .AllowSpin(true) .MinSliderValue(0) .MaxSliderValue(5) .Value(this, &FTextureEditorToolkit::HandleFaceEntryBoxValue) .OnValueChanged(this, &FTextureEditorToolkit::HandleFaceEntryBoxChanged) ] ];
3645 Возвращает FaceControl
```

<a id="sym-1108449"></a>

## FTextureEditorToolkit::MakeExposureContolWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3648 · function

```
TSharedRef<SWidget> FTextureEditorToolkit::MakeExposureContolWidget()
```

AST · строки 3648–3680

```
3650 Объявляет — TSharedRef<SWidget> ExposureControl = SNew(SBox) .WidthOverride(160.0f) .Visibility(this, &FTextureEditorToolkit::HandleExposureBiasWidgetVisibility) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(8.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ExposureBiasLabel", "Exposure Bias")) ] + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<int32>) .AllowSpin(true) .MinSliderValue(MinExposure) .MaxSliderValue(MaxExposure) .Value(this, &FTextureEditorToolkit::HandleExposureBiasBoxValue) .OnValueChanged(this, &FTextureEditorToolkit::HandleExposureBiasBoxValueChanged) ] ] ];
3679 Возвращает ExposureControl
```

<a id="sym-1108450"></a>

## FTextureEditorToolkit::MakeOpacityControlWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3682 · function

```
TSharedRef<SWidget> FTextureEditorToolkit::MakeOpacityControlWidget()
```

AST · строки 3682–3710

```
3684 Объявляет — TSharedRef<SWidget> OpacityControl = SNew(SBox) .WidthOverride(160.0f) [ // opacity slider SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("OpacityLabel", "Opacity")) ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SNumericEntryBox<float>) .AllowSpin(true) .MinSliderValue(0.0f) .MaxSliderValue(1.0f) .OnValueChanged(this, &FTextureEditorToolkit::HandleOpacitySliderChanged) .Value(this, &FTextureEditorToolkit::HandleOpacitySliderValue) ] ];
3709 Возвращает OpacityControl
```

<a id="sym-1108451"></a>

## FTextureEditorToolkit::MakePlatformSelectorWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3713 · function

```
TSharedRef<SWidget> FTextureEditorToolkit::MakePlatformSelectorWidget()
```

AST · строки 3713–3834

```
3716 Если (AvailablePlatforms.Num() == 0)
3718   Объявляет — FProjectStatus ProjectStatus;
3719   Объявляет — bool bProjectStatusIsValid = IProjectManager::Get().QueryStatusForCurrentProject(ProjectStatus);
3721   Вызывает AvailablePlatforms.Add(MakeShared<FString>(LOCTEXT("TextureViewEditorPlatform", "Editor Platform").ToString()))
3722   Вызывает AvailablePlatformNames.Add(NAME_None)
3724   Перебор — for (const auto& Pair : FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos())
3726     Если (Pair.Value.bIsFakePlatform || Pair.Value.bEnabledForUse == false)
3728       Переходит к следующей итерации — continue;
3731     Объявляет — FName PlatformName = Pair.Key;
3732     Объявляет — const FDataDrivenPlatformInfo& Info = Pair.Value;
3733     Если (FDataDrivenPlatformInfoRegistry::IsPlatformHiddenFromUI(PlatformName))
3735       Переходит к следующей итерации — continue;
3738     Если (!FDataDrivenPlatformInfoRegistry::HasCompiledSupportForPlatform(PlatformName, FDataDrivenPlatformInfoRegistry::EPlatformNameType::Ini))
3740       Переходит к следующей итерации — continue;
3743     Если (bProjectStatusIsValid && !ProjectStatus.IsTargetPlatformSupported(PlatformName))
3745       Переходит к следующей итерации — continue;
3748     Объявляет — const PlatformInfo::FTargetPlatformInfo* VanillaInfo = PlatformInfo::FindVanillaPlatformInfo(Pair.Key);
3750     Если ( VanillaInfo == nullptr )
3752       Переходит к следующей итерации — continue;
3755     Объявляет — const TArray<const PlatformInfo::FTargetPlatformInfo*> ValidFlavors = VanillaInfo->Flavors.FilterByPredicate([](const PlatformInfo::FTargetPlatformInfo* Target) { // Editor isn't a valid platform type that users can target // The Build Target will choose client or server, so no need to show them as well return Target->PlatformType != EBuildTargetType::Editor && Target->PlatformType != EBuildTargetType::Client && Target->PlatformType != EBuildTargetType::Server; });
3762     Если (ValidFlavors.Num())
3764       Перебор — for (const PlatformInfo::FTargetPlatformInfo* TPI : ValidFlavors)
3766         Вызывает AvailablePlatforms.Add(MakeShared<FString>(TPI->DisplayName.ToString()))
3767         Вызывает AvailablePlatformNames.Add(TPI->Name)
3770     Иначе
3772       Вызывает AvailablePlatforms.Add(MakeShared<FString>(PlatformName.ToString()))
3773       Вызывает AvailablePlatformNames.Add(PlatformName)
3778 Объявляет — TSharedPtr InitialSelection = AvailablePlatforms[0];
3779 Если (Texture->OverrideRunningPlatformName != NAME_None)
3781   Цикл — for (int32 PlatIndex = 1; PlatIndex < AvailablePlatforms.Num(); PlatIndex++)
3783     Если (AvailablePlatformNames[PlatIndex] == Texture->OverrideRunningPlatformName)
3785       Записывает в InitialSelection значение AvailablePlatforms[PlatIndex]
3786       Записывает в ViewingPlatform значение AvailablePlatformNames[PlatIndex]
3787       Выходит из ближайшего цикла или switch — break;
3792 Объявляет — TSharedRef<SWidget> PreviewPlatformControl = SNew(SBox) .WidthOverride(250.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("PlatformPreviewLabel", "Preview Platform:")) .ToolTipText(LOCTEXT("PlatformPreviewTT", "If a platform is chosen, the texture will be encoded as though cooked for that platform, then if necessary decoded so that it can be viewed on this platform. Requires: Texture source, non-virtual texture, and GPU availability.")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextComboBox) .OptionsSource(&AvailablePlatforms) .InitiallySelectedItem(InitialSelection) .IsEnabled(this, &FTextureEditorToolkit::CanPlatformPreview) .OnSelectionChanged_Lambda( [this] (TSharedPtr<FString> NewPlatformName, ESelectInfo::Type SelectInfo) { int32 Index = AvailablePlatforms.Find(NewPlatformName); if (Index != INDEX_NONE) { ViewingPlatform = AvailablePlatformNames[Index]; if( ViewingPlatform != Texture->OverrideRunningPlatformName ) { Texture->BlockOnAnyAsyncBuild(); // PreEditChange , but don't mark as modified ; same as Modify(false) Texture->OverrideRunningPlatformName = ViewingPlatform; Texture->PostEditChange(); } } }) ] ];
3833 Возвращает PreviewPlatformControl
```

<a id="sym-1108452"></a>

## FTextureEditorToolkit::MakePlatformSelectorWidget::__anon25f848db0502

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3756 · function

```
FTextureEditorToolkit::MakePlatformSelectorWidget::__anon25f848db0502(const PlatformInfo::FTargetPlatformInfo* Target)
```

Лямбда AST · строки 3756–3760

```
3755 Захват лямбды — []
3759 Возвращает Target->PlatformType != EBuildTargetType::Editor && Target->PlatformType != EBuildTargetType::Client && Target->PlatformType != EBuildTargetType::Server
```

<a id="sym-1108453"></a>

## FTextureEditorToolkit::MakePlatformSelectorWidget::__anon25f848db0602

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3817 · function

```
FTextureEditorToolkit::MakePlatformSelectorWidget::__anon25f848db0602(TSharedPtr<FString> NewPlatformName, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 3817–3829

```
3815 Захват лямбды — [this]
3818 Объявляет — int32 Index = AvailablePlatforms.Find(NewPlatformName);
3819 Если (Index != INDEX_NONE)
3821   Записывает в ViewingPlatform значение AvailablePlatformNames[Index]
3822   Если ( ViewingPlatform != Texture->OverrideRunningPlatformName )
3824     Вызывает Texture->BlockOnAnyAsyncBuild()
3825     Записывает в Texture->OverrideRunningPlatformName значение ViewingPlatform
3826     Вызывает Texture->PostEditChange()
```

<a id="sym-1108454"></a>

## FTextureEditorToolkit::MakeZoomControlWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3836 · function

```
TSharedRef<SWidget> FTextureEditorToolkit::MakeZoomControlWidget()
```

AST · строки 3836–3921

```
3838 Объявляет — const FMargin ToolbarSlotPadding(4.0f, 1.0f);
3839 Объявляет — const FMargin ToolbarButtonPadding(4.0f, 0.0f);
3841 Объявляет — FMenuBuilder ZoomMenuBuilder(true, NULL);
3843 Объявляет — FUIAction Zoom25Action(FExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleZoomMenuEntryClicked, 0.25));
3844 Вызывает ZoomMenuBuilder.AddMenuEntry(LOCTEXT("Zoom25Action", "25%"), LOCTEXT("Zoom25ActionHint", "Show the texture at a quarter of its size."), FSlateIcon(), Zoom25Action)
3846 Объявляет — FUIAction Zoom50Action(FExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleZoomMenuEntryClicked, 0.5));
3847 Вызывает ZoomMenuBuilder.AddMenuEntry(LOCTEXT("Zoom50Action", "50%"), LOCTEXT("Zoom50ActionHint", "Show the texture at half its size."), FSlateIcon(), Zoom50Action)
3849 Объявляет — FUIAction Zoom100Action(FExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleZoomMenuEntryClicked, 1.0));
3850 Вызывает ZoomMenuBuilder.AddMenuEntry(LOCTEXT("Zoom100Action", "100%"), LOCTEXT("Zoom100ActionHint", "Show the texture in its original size."), FSlateIcon(), Zoom100Action)
3852 Объявляет — FUIAction Zoom200Action(FExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleZoomMenuEntryClicked, 2.0));
3853 Вызывает ZoomMenuBuilder.AddMenuEntry(LOCTEXT("Zoom200Action", "200%"), LOCTEXT("Zoom200ActionHint", "Show the texture at twice its size."), FSlateIcon(), Zoom200Action)
3855 Объявляет — FUIAction Zoom400Action(FExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleZoomMenuEntryClicked, 4.0));
3856 Вызывает ZoomMenuBuilder.AddMenuEntry(LOCTEXT("Zoom400Action", "400%"), LOCTEXT("Zoom400ActionHint", "Show the texture at four times its size."), FSlateIcon(), Zoom400Action)
3858 Вызывает ZoomMenuBuilder.AddMenuSeparator()
3860 Объявляет — FUIAction ZoomFitAction( FExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleZoomMenuFitClicked), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FTextureEditorToolkit::IsZoomMenuFitChecked) );
3865 Вызывает ZoomMenuBuilder.AddMenuEntry(LOCTEXT("ZoomFitAction", "Scale To Fit"), LOCTEXT("ZoomFitActionHint", "Scales the texture down to fit within the viewport if needed."), FSlateIcon(), ZoomFitAction, NAME_None, EUserInterfaceActionType::RadioButton)
3867 Объявляет — FUIAction ZoomFillAction( FExecuteAction::CreateSP(this, &FTextureEditorToolkit::HandleZoomMenuFillClicked), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FTextureEditorToolkit::IsZoomMenuFillChecked) );
3872 Вызывает ZoomMenuBuilder.AddMenuEntry(LOCTEXT("ZoomFillAction", "Scale To Fill"), LOCTEXT("ZoomFillActionHint", "Scales the texture up and down to fill the viewport."), FSlateIcon(), ZoomFillAction, NAME_None, EUserInterfaceActionType::RadioButton)
3876 Объявляет — TSharedRef<SWidget> ZoomControl = SNew(SBox) .WidthOverride(250.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ZoomLabel", "Zoom")) ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(200.f) [ SNew(SSlider) .OnValueChanged(this, &FTextureEditorToolkit::HandleZoomSliderChanged) .Value(this, &FTextureEditorToolkit::HandleZoomSliderValue) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .ButtonContent() [ SNew(STextBlock) .Text(this, &FTextureEditorToolkit::HandleZoomPercentageText) ] .MenuContent() [ ZoomMenuBuilder.MakeWidget() ] ] ];
3920 Возвращает ZoomControl
```

<a id="sym-1108455"></a>

## FTextureEditorToolkit::MakeView3DControlWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3923 · function

```
TSharedRef<SWidget> FTextureEditorToolkit::MakeView3DControlWidget()
```

AST · строки 3923–3952

```
3928 Объявляет — TSharedRef<SWidget> View3DControl = SNew(SBox) .WidthOverride(80.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 4.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(NSLOCTEXT("TextureEditor", "3D View", "3D View")) ] + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 2.0f, 0.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SCheckBox) .IsChecked(this, &FTextureEditorToolkit::HandleView3DCheckBoxIsChecked) .OnCheckStateChanged(this, &FTextureEditorToolkit::HandleView3DCheckBoxCheckedStateChanged) ] ];
3951 Возвращает View3DControl
```

<a id="sym-1108456"></a>

## FTextureEditorToolkit::OnEstimateCompressionChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3954 · function

```
void FTextureEditorToolkit::OnEstimateCompressionChanged(ECheckBoxState NewState)
```

AST · строки 3954–3958

```
3956 Вызывает OodleCompressedPreviewDDCKey.Set<FString>(FString())
3957 Записывает в bEstimateCompressionEnabled значение NewState == ECheckBoxState::Checked
```

<a id="sym-1108457"></a>

## FTextureEditorToolkit::EstimateCompressionChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3959 · function

```
ECheckBoxState FTextureEditorToolkit::EstimateCompressionChecked() const
```

Выбирает возвращаемое выражение по условию bEstimateCompressionEnabled. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 3959–3962

```
3961 Возвращает bEstimateCompressionEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1108458"></a>

## FTextureEditorToolkit::PackagingSettingsChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 3964 · function

```
void FTextureEditorToolkit::PackagingSettingsChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

AST · строки 3964–4001

```
3966 Если (Selection.IsValid())
3968   Объявляет — UProjectPackagingSettings const* ProjectSettings = GetDefault<UProjectPackagingSettings>();
3969   Объявляет — int32 CompressionLevelFromSettings = (int32)FOodleDataCompression::ECompressionLevel::Optimal3;
3970   Если (*Selection == TEXT("DebugDevelopment"))
3972     Записывает в CompressionLevelFromSettings значение ProjectSettings->PackageCompressionLevel_DebugDevelopment
3974   Иначе
3974     Если (*Selection == TEXT("TestShipping"))
3976       Записывает в CompressionLevelFromSettings значение ProjectSettings->PackageCompressionLevel_TestShipping
3978     Иначе
3978       Если (*Selection == TEXT("Distribution"))
3980         Записывает в CompressionLevelFromSettings значение ProjectSettings->PackageCompressionLevel_Distribution
3983   Если (IntFitsIn<int8>(CompressionLevelFromSettings) == false)
3985     Вызывает UE_LOGF(LogTextureEditor, Warning, "PackageCompressionLevel_%ls in Project Settings is an invalid value = %d, must be [-128, 127]", **Selection, CompressionLevelFromSettings)
3986     Записывает в CompressionLevelFromSettings значение (int32)FOodleDataCompression::ECompressionLevel::Optimal3
3989   Объявляет — FOodleDataCompression::ECompressionLevel OldLevel = OodleCompressionLevel;
3990   Вызывает FOodleDataCompression::ECompressionLevelFromValue(static_cast<int8>(CompressionLevelFromSettings), OodleCompressionLevel)
3992   Объявляет — const TCHAR* LevelName;
3993   Вызывает FOodleDataCompression::ECompressionLevelToString(OodleCompressionLevel, &LevelName)
3994   Вызывает OodleLevelUsed->SetText(FText::FromString(FString::Printf(TEXT("%s (%d)"), LevelName, CompressionLevelFromSettings)))
3996   Если (OldLevel != OodleCompressionLevel)
3998     Вызывает OodleCompressedPreviewDDCKey.Set<FString>(FString())
```

<a id="sym-1108459"></a>

## FTextureEditorToolkit::DetectSourceAlphaButton_Clicked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 4003 · function

```
FReply FTextureEditorToolkit::DetectSourceAlphaButton_Clicked()
```

AST · строки 4003–4018

```
4005 Если (!Texture || !Texture->Source.IsValid() || !Texture->IsAsyncCacheComplete())
4009   Возвращает FReply::Handled()
4012 Вызывает Texture->PreEditChange(nullptr)
4013 Вызывает Texture->Source.UpdateChannelLinearMinMax()
4014 Вызывает Texture->PostEditChange()
4015 Вызывает OodleCompressedPreviewDDCKey.Set<FString>(FString())
4016 Вызывает PopulateQuickInfo()
4017 Возвращает FReply::Handled()
```

<a id="sym-1108460"></a>

## FTextureEditorToolkit::CanPlatformPreview

Source/Editor/TextureEditor/Private/TextureEditorToolkit.cpp, строка 4020 · function

```
bool FTextureEditorToolkit::CanPlatformPreview() const
```

AST · строки 4020–4026

```
4022 Возвращает Texture && !Texture->VirtualTextureStreaming && Texture->Availability == ETextureAvailability::GPU && CanRecompressTexture(Texture)
```

<a id="sym-1108461"></a>

## FTextureEditorToolkit::FTextureEditorToolkit

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 43 · prototype

```
FTextureEditorToolkit::FTextureEditorToolkit()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108297)

<a id="sym-1108462"></a>

## FTextureEditorToolkit::~FTextureEditorToolkit

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 48 · prototype

```
FTextureEditorToolkit::~FTextureEditorToolkit()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108298)

Комментарий исходника

```
Destructor.
```

<a id="sym-1108463"></a>

## FTextureEditorToolkit::InitTextureEditor

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 59 · prototype

```
void FTextureEditorToolkit::InitTextureEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108302)

Комментарий исходника

```
Edits the specified Texture object.

@param Mode The tool kit mode.
@param InitToolkitHost 
@param ObjectToEdit The texture object to edit.
```

<a id="sym-1108464"></a>

## FTextureEditorToolkit::GetDocumentationLink

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 63 · prototype

```
FString FTextureEditorToolkit::GetDocumentationLink() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108299)

Комментарий исходника

```
FAssetEditorToolkit interface
```

<a id="sym-1108465"></a>

## FTextureEditorToolkit::RegisterTabSpawners

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 64 · prototype

```
void FTextureEditorToolkit::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108300)

<a id="sym-1108466"></a>

## FTextureEditorToolkit::UnregisterTabSpawners

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 65 · prototype

```
void FTextureEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108301)

<a id="sym-1108467"></a>

## FTextureEditorToolkit::CalculateTextureDimensions

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 68 · prototype

```
void FTextureEditorToolkit::CalculateTextureDimensions(int32 & OutWidth,int32 & OutHeight,int32 & OutDepth,int32 & OutArraySize,bool bInIncludeBorderSize) const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108304)

Комментарий исходника

```
ITextureEditorToolkit interface
```

<a id="sym-1108468"></a>

## FTextureEditorToolkit::GetColourChannelBlendMode

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 69 · prototype

```
ESimpleElementBlendMode FTextureEditorToolkit::GetColourChannelBlendMode() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108305)

<a id="sym-1108469"></a>

## FTextureEditorToolkit::GetMipLevel

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 70 · prototype

```
int32 FTextureEditorToolkit::GetMipLevel() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108308)

<a id="sym-1108470"></a>

## FTextureEditorToolkit::GetLayer

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 71 · prototype

```
int32 FTextureEditorToolkit::GetLayer() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108309)

<a id="sym-1108471"></a>

## FTextureEditorToolkit::GetSlice

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 72 · prototype

```
int32 FTextureEditorToolkit::GetSlice() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108310)

<a id="sym-1108472"></a>

## FTextureEditorToolkit::GetFace

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 73 · prototype

```
int32 FTextureEditorToolkit::GetFace() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108311)

<a id="sym-1108473"></a>

## FTextureEditorToolkit::GetTexture

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 74 · prototype

```
UTexture * FTextureEditorToolkit::GetTexture() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108312)

<a id="sym-1108474"></a>

## FTextureEditorToolkit::HasValidTextureResource

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 75 · prototype

```
bool FTextureEditorToolkit::HasValidTextureResource() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108313)

<a id="sym-1108475"></a>

## FTextureEditorToolkit::GetUseSpecifiedMip

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 76 · prototype

```
bool FTextureEditorToolkit::GetUseSpecifiedMip() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108314)

<a id="sym-1108476"></a>

## FTextureEditorToolkit::GetUseSpecifiedSlice

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 77 · prototype

```
bool FTextureEditorToolkit::GetUseSpecifiedSlice() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108315)

<a id="sym-1108477"></a>

## FTextureEditorToolkit::GetUseSpecifiedFace

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 78 · prototype

```
bool FTextureEditorToolkit::GetUseSpecifiedFace() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108316)

<a id="sym-1108478"></a>

## FTextureEditorToolkit::GetCustomZoomLevel

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 79 · prototype

```
double FTextureEditorToolkit::GetCustomZoomLevel() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108317)

<a id="sym-1108479"></a>

## FTextureEditorToolkit::SetCustomZoomLevel

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 80 · prototype

```
void FTextureEditorToolkit::SetCustomZoomLevel(double ZoomValue)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108322)

<a id="sym-1108480"></a>

## FTextureEditorToolkit::PopulateQuickInfo

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 81 · prototype

```
void FTextureEditorToolkit::PopulateQuickInfo()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108318)

<a id="sym-1108481"></a>

## FTextureEditorToolkit::SetZoomMode

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 82 · prototype

```
void FTextureEditorToolkit::SetZoomMode(const ETextureEditorZoomMode ZoomMode)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108319)

<a id="sym-1108482"></a>

## FTextureEditorToolkit::GetZoomMode

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 83 · prototype

```
ETextureEditorZoomMode FTextureEditorToolkit::GetZoomMode() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108320)

<a id="sym-1108483"></a>

## FTextureEditorToolkit::CalculateDisplayedZoomLevel

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 84 · prototype

```
double FTextureEditorToolkit::CalculateDisplayedZoomLevel() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108321)

<a id="sym-1108484"></a>

## FTextureEditorToolkit::ZoomIn

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 85 · prototype

```
void FTextureEditorToolkit::ZoomIn()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108323)

<a id="sym-1108485"></a>

## FTextureEditorToolkit::ZoomOut

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 86 · prototype

```
void FTextureEditorToolkit::ZoomOut()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108324)

<a id="sym-1108486"></a>

## FTextureEditorToolkit::GetVolumeOpacity

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 87 · prototype

```
float FTextureEditorToolkit::GetVolumeOpacity() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108325)

<a id="sym-1108487"></a>

## FTextureEditorToolkit::SetVolumeOpacity

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 88 · prototype

```
void FTextureEditorToolkit::SetVolumeOpacity(float VolumeOpacity)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108326)

<a id="sym-1108488"></a>

## FTextureEditorToolkit::GetVolumeViewMode

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 89 · prototype

```
ETextureEditorVolumeViewMode FTextureEditorToolkit::GetVolumeViewMode() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108327)

<a id="sym-1108489"></a>

## FTextureEditorToolkit::SetVolumeViewMode

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 90 · prototype

```
void FTextureEditorToolkit::SetVolumeViewMode(const ETextureEditorVolumeViewMode VolumeViewMode)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108328)

<a id="sym-1108490"></a>

## FTextureEditorToolkit::GetCubemapViewMode

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 91 · prototype

```
ETextureEditorCubemapViewMode FTextureEditorToolkit::GetCubemapViewMode() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108329)

<a id="sym-1108491"></a>

## FTextureEditorToolkit::SetCubemapViewMode

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 92 · prototype

```
void FTextureEditorToolkit::SetCubemapViewMode(const ETextureEditorCubemapViewMode CubemapViewMode)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108330)

<a id="sym-1108492"></a>

## FTextureEditorToolkit::IsUsingOrientation

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 93 · prototype

```
bool FTextureEditorToolkit::IsUsingOrientation() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108331)

<a id="sym-1108493"></a>

## FTextureEditorToolkit::GetOrientation

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 94 · prototype

```
const FRotator & FTextureEditorToolkit::GetOrientation() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108332)

<a id="sym-1108494"></a>

## FTextureEditorToolkit::SetOrientation

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 95 · prototype

```
void FTextureEditorToolkit::SetOrientation(const FRotator & InOrientation)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108333)

<a id="sym-1108495"></a>

## FTextureEditorToolkit::ResetOrientation

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 96 · prototype

```
void FTextureEditorToolkit::ResetOrientation()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108334)

<a id="sym-1108496"></a>

## FTextureEditorToolkit::GetSampling

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 97 · prototype

```
ETextureEditorSampling FTextureEditorToolkit::GetSampling() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108335)

<a id="sym-1108497"></a>

## FTextureEditorToolkit::GetExposureBias

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 98 · function

```
int32 FTextureEditorToolkit::GetExposureBias() const
```

AST · строки 98–101

```
100 Возвращает ExposureBias
```

<a id="sym-1108498"></a>

## FTextureEditorToolkit::GetVisibilityWhileAssetCompiling

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 102 · function

```
EVisibility FTextureEditorToolkit::GetVisibilityWhileAssetCompiling() const
```

AST · строки 102–105

```
104 Возвращает EVisibility::Visible
```

<a id="sym-1108499"></a>

## FTextureEditorToolkit::GetBaseToolkitName

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 108 · prototype

```
FText FTextureEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108336)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1108500"></a>

## FTextureEditorToolkit::GetToolkitFName

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 109 · prototype

```
FName FTextureEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108337)

<a id="sym-1108501"></a>

## FTextureEditorToolkit::GetWorldCentricTabColorScale

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 110 · prototype

```
FLinearColor FTextureEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108338)

<a id="sym-1108502"></a>

## FTextureEditorToolkit::GetWorldCentricTabPrefix

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 111 · prototype

```
FString FTextureEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108339)

<a id="sym-1108503"></a>

## FTextureEditorToolkit::AddReferencedObjects

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 114 · prototype

```
void FTextureEditorToolkit::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108340)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1108504"></a>

## FTextureEditorToolkit::GetReferencerName

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 115 · function

```
FString FTextureEditorToolkit::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FTextureEditorToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает TEXT("FTextureEditorToolkit")
```

<a id="sym-1108505"></a>

## FTextureEditorToolkit::PostUndo

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 122 · prototype

```
void FTextureEditorToolkit::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108341)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-1108506"></a>

## FTextureEditorToolkit::PostRedo

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 123 · prototype

```
void FTextureEditorToolkit::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108342)

<a id="sym-1108507"></a>

## FTextureEditorToolkit::BindCommands

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 128 · prototype

```
void FTextureEditorToolkit::BindCommands()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108343)

Комментарий исходника

```
Binds the UI commands to delegates.
```

<a id="sym-1108508"></a>

## FTextureEditorToolkit::BuildTexturePropertiesWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 135 · prototype

```
TSharedRef<SWidget> FTextureEditorToolkit::BuildTexturePropertiesWidget()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108344)

Комментарий исходника

```
Creates the texture properties details widget.

@return The widget.
```

<a id="sym-1108509"></a>

## FTextureEditorToolkit::CreateInternalWidgets

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 140 · prototype

```
void FTextureEditorToolkit::CreateInternalWidgets()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108350)

Комментарий исходника

```
Creates all internal widgets for the tabs to point at.
```

<a id="sym-1108510"></a>

## FTextureEditorToolkit::ExtendToolBar

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 145 · prototype

```
void FTextureEditorToolkit::ExtendToolBar()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108351)

Комментарий исходника

```
Builds the toolbar widget for the Texture editor.
```

<a id="sym-1108511"></a>

## FTextureEditorToolkit::FillToolbar

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 147 · prototype

```
void FTextureEditorToolkit::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108352)

<a id="sym-1108512"></a>

## FTextureEditorToolkit::GetMaxMipLevel

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 153 · prototype

```
TOptional<int32> FTextureEditorToolkit::GetMaxMipLevel() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108353)

Комментарий исходника

```
Gets the highest mip map level that this texture supports.

@return Mip map level.
```

<a id="sym-1108513"></a>

## FTextureEditorToolkit::GetNumMips

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 158 · prototype

```
int32 FTextureEditorToolkit::GetNumMips() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108354)

Комментарий исходника

```
Gets the number of mips that this texture supports.
```

<a id="sym-1108514"></a>

## FTextureEditorToolkit::GetPixelFormat

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 163 · prototype

```
EPixelFormat FTextureEditorToolkit::GetPixelFormat() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108355)

Комментарий исходника

```
Gets the texture format of this texture.
```

<a id="sym-1108515"></a>

## FTextureEditorToolkit::GetMaxLayer

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 168 · prototype

```
TOptional<int32> FTextureEditorToolkit::GetMaxLayer() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108356)

Комментарий исходника

```
Gets the highest layer index for this texture.
```

<a id="sym-1108516"></a>

## FTextureEditorToolkit::GetMaxSlice

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 173 · prototype

```
TOptional<int32> FTextureEditorToolkit::GetMaxSlice() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108357)

Комментарий исходника

```
Gets the highest slice index for this texture.
```

<a id="sym-1108517"></a>

## FTextureEditorToolkit::IsCubeTexture

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 178 · prototype

```
bool FTextureEditorToolkit::IsCubeTexture() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108358)

Комментарий исходника

```
Checks whether the texture being edited is a cube map texture.
```

<a id="sym-1108518"></a>

## FTextureEditorToolkit::IsVolumeTexture

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 183 · prototype

```
bool FTextureEditorToolkit::IsVolumeTexture() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108359)

Комментарий исходника

```
Checks whether the texture being edited is a volume texture.
```

<a id="sym-1108519"></a>

## FTextureEditorToolkit::Is2DArrayTexture

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 188 · prototype

```
bool FTextureEditorToolkit::Is2DArrayTexture() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108360)

Комментарий исходника

```
Checks whether the texture being edited is a texture 2D array.
```

<a id="sym-1108520"></a>

## FTextureEditorToolkit::IsArrayTexture

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 193 · prototype

```
bool FTextureEditorToolkit::IsArrayTexture() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108361)

Комментарий исходника

```
Checks whether the texture being edited is a texture array (Cube or 2D).
```

<a id="sym-1108521"></a>

## FTextureEditorToolkit::OnGenerateMipMapLevelMenu

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 195 · prototype

```
TSharedRef<SWidget> FTextureEditorToolkit::OnGenerateMipMapLevelMenu()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108362)

<a id="sym-1108522"></a>

## FTextureEditorToolkit::OnGenerateSettingsMenu

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 196 · prototype

```
TSharedRef<SWidget> FTextureEditorToolkit::OnGenerateSettingsMenu()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108364)

<a id="sym-1108523"></a>

## FTextureEditorToolkit::IsChannelButtonEnabled

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 198 · prototype

```
bool FTextureEditorToolkit::IsChannelButtonEnabled(ETextureChannelButton Button) const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108365)

<a id="sym-1108524"></a>

## FTextureEditorToolkit::GetChannelButtonBackgroundColor

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 199 · prototype

```
FSlateColor FTextureEditorToolkit::GetChannelButtonBackgroundColor(ETextureChannelButton Button) const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108366)

<a id="sym-1108525"></a>

## FTextureEditorToolkit::GetChannelButtonForegroundColor

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 200 · prototype

```
FSlateColor FTextureEditorToolkit::GetChannelButtonForegroundColor(ETextureChannelButton Button) const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108367)

<a id="sym-1108526"></a>

## FTextureEditorToolkit::OnChannelButtonCheckStateChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 201 · prototype

```
void FTextureEditorToolkit::OnChannelButtonCheckStateChanged(ETextureChannelButton Button)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108368)

<a id="sym-1108527"></a>

## FTextureEditorToolkit::OnGetChannelButtonCheckState

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 202 · prototype

```
ECheckBoxState FTextureEditorToolkit::OnGetChannelButtonCheckState(ETextureChannelButton Button) const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108369)

<a id="sym-1108528"></a>

## FTextureEditorToolkit::HandleCheckeredBackgroundActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 205 · prototype

```
void FTextureEditorToolkit::HandleCheckeredBackgroundActionExecute(ETextureEditorBackgrounds Background)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108370)

Комментарий исходника

```
Callback for toggling the Checkered Background action.
```

<a id="sym-1108529"></a>

## FTextureEditorToolkit::HandleCheckeredBackgroundActionIsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 208 · prototype

```
bool FTextureEditorToolkit::HandleCheckeredBackgroundActionIsChecked(ETextureEditorBackgrounds Background)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108371)

Комментарий исходника

```
Callback for getting the checked state of the Checkered Background action.
```

<a id="sym-1108530"></a>

## FTextureEditorToolkit::HandleSamplingActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 211 · prototype

```
void FTextureEditorToolkit::HandleSamplingActionExecute(ETextureEditorSampling Sampling)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108372)

Комментарий исходника

```
Callback for toggling the Sampling action.
```

<a id="sym-1108531"></a>

## FTextureEditorToolkit::HandleSamplingActionIsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 214 · prototype

```
bool FTextureEditorToolkit::HandleSamplingActionIsChecked(ETextureEditorSampling Sampling)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108373)

Комментарий исходника

```
Callback for getting the checked state of the Sampling action.
```

<a id="sym-1108532"></a>

## FTextureEditorToolkit::HandleVolumeViewModeActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 217 · prototype

```
void FTextureEditorToolkit::HandleVolumeViewModeActionExecute(ETextureEditorVolumeViewMode InViewMode)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108374)

Комментарий исходника

```
Callback for toggling the volume view action.
```

<a id="sym-1108533"></a>

## FTextureEditorToolkit::HandleVolumeViewModeActionIsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 220 · prototype

```
bool FTextureEditorToolkit::HandleVolumeViewModeActionIsChecked(ETextureEditorVolumeViewMode InViewMode)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108375)

Комментарий исходника

```
Callback for getting the checked state of the volume view action.
```

<a id="sym-1108534"></a>

## FTextureEditorToolkit::HandleCubemapViewModeActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 223 · prototype

```
void FTextureEditorToolkit::HandleCubemapViewModeActionExecute(ETextureEditorCubemapViewMode InViewMode)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108376)

Комментарий исходника

```
Callback for toggling the cubemap view action.
```

<a id="sym-1108535"></a>

## FTextureEditorToolkit::HandleCubemapViewModeActionIsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 226 · prototype

```
bool FTextureEditorToolkit::HandleCubemapViewModeActionIsChecked(ETextureEditorCubemapViewMode InViewMode)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108377)

Комментарий исходника

```
Callback for getting the checked state of the cubemap view action.
```

<a id="sym-1108536"></a>

## FTextureEditorToolkit::HandleCompressNowActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 229 · prototype

```
void FTextureEditorToolkit::HandleCompressNowActionExecute()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108378)

Комментарий исходника

```
Callback for toggling the Compress Now action.
```

<a id="sym-1108537"></a>

## FTextureEditorToolkit::HandleCompressNowActionCanExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 232 · prototype

```
bool FTextureEditorToolkit::HandleCompressNowActionCanExecute() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108379)

Комментарий исходника

```
Callback for getting the checked state of the Compress Now action.
```

<a id="sym-1108538"></a>

## FTextureEditorToolkit::HandleFitToViewportActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 235 · prototype

```
void FTextureEditorToolkit::HandleFitToViewportActionExecute()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108380)

Комментарий исходника

```
Callback for executing the Fit To Viewport action.
```

<a id="sym-1108539"></a>

## FTextureEditorToolkit::HandleFillToViewportActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 238 · prototype

```
void FTextureEditorToolkit::HandleFillToViewportActionExecute()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108381)

Комментарий исходника

```
Callback for executing the Fill To Viewport action.
```

<a id="sym-1108540"></a>

## FTextureEditorToolkit::IsFitToViewport

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 240 · prototype

```
bool FTextureEditorToolkit::IsFitToViewport() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108306)

<a id="sym-1108541"></a>

## FTextureEditorToolkit::IsFillToViewport

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 241 · prototype

```
bool FTextureEditorToolkit::IsFillToViewport() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108307)

<a id="sym-1108542"></a>

## FTextureEditorToolkit::HandleZoomToNaturalActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 244 · prototype

```
void FTextureEditorToolkit::HandleZoomToNaturalActionExecute()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108382)

Комментарий исходника

```
Callback for executing the Fit To 100% action.
```

<a id="sym-1108543"></a>

## FTextureEditorToolkit::HandleMipLevelCheckBoxCheckedStateChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 247 · prototype

```
void FTextureEditorToolkit::HandleMipLevelCheckBoxCheckedStateChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108383)

Комментарий исходника

```
Callback for changing the checked state of the MipMap check box.
```

<a id="sym-1108544"></a>

## FTextureEditorToolkit::HandleMipLevelCheckBoxIsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 250 · prototype

```
ECheckBoxState FTextureEditorToolkit::HandleMipLevelCheckBoxIsChecked() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108384)

Комментарий исходника

```
Callback for getting the checked state of the MipMap check box.
```

<a id="sym-1108545"></a>

## FTextureEditorToolkit::HandleMipLevelCheckBoxIsEnabled

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 253 · prototype

```
bool FTextureEditorToolkit::HandleMipLevelCheckBoxIsEnabled() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108385)

Комментарий исходника

```
Callback for determining whether the MipMap check box is enabled.
```

<a id="sym-1108546"></a>

## FTextureEditorToolkit::HandleMipLevelChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 256 · prototype

```
void FTextureEditorToolkit::HandleMipLevelChanged(int32 NewMipLevel)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108386)

Комментарий исходника

```
Callback for changing the value of the mip map level entry box.
```

<a id="sym-1108547"></a>

## FTextureEditorToolkit::HandleMipLevelEntryBoxValue

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 259 · prototype

```
TOptional<int32> FTextureEditorToolkit::HandleMipLevelEntryBoxValue() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108387)

Комментарий исходника

```
Callback for getting the value of the mip map level entry box.
```

<a id="sym-1108548"></a>

## FTextureEditorToolkit::HandleMipMapMinusButtonClicked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 261 · prototype

```
FReply FTextureEditorToolkit::HandleMipMapMinusButtonClicked()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108388)

<a id="sym-1108549"></a>

## FTextureEditorToolkit::HandleMipMapPlusButtonClicked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 263 · prototype

```
FReply FTextureEditorToolkit::HandleMipMapPlusButtonClicked()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108389)

<a id="sym-1108550"></a>

## FTextureEditorToolkit::HandleLayerEntryBoxChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 265 · prototype

```
void FTextureEditorToolkit::HandleLayerEntryBoxChanged(int32 NewMipLevel)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108390)

<a id="sym-1108551"></a>

## FTextureEditorToolkit::HandleLayerEntryBoxValue

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 266 · prototype

```
TOptional<int32> FTextureEditorToolkit::HandleLayerEntryBoxValue() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108391)

<a id="sym-1108552"></a>

## FTextureEditorToolkit::HasLayers

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 268 · prototype

```
bool FTextureEditorToolkit::HasLayers() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108392)

<a id="sym-1108553"></a>

## FTextureEditorToolkit::HasSlices

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 271 · prototype

```
bool FTextureEditorToolkit::HasSlices() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108393)

Комментарий исходника

```
Returns true if the current texture supports slice selection.
```

<a id="sym-1108554"></a>

## FTextureEditorToolkit::GetNumSlices

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 274 · prototype

```
int32 FTextureEditorToolkit::GetNumSlices() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108394)

Комментарий исходника

```
Gets the number of slices that can be selected for this texture.
```

<a id="sym-1108555"></a>

## FTextureEditorToolkit::HandleSliceCheckBoxIsEnabled

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 277 · prototype

```
bool FTextureEditorToolkit::HandleSliceCheckBoxIsEnabled() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108395)

Комментарий исходника

```
Callback for determining whether the slice check box is enabled.
```

<a id="sym-1108556"></a>

## FTextureEditorToolkit::HandleSliceCheckBoxIsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 280 · prototype

```
ECheckBoxState FTextureEditorToolkit::HandleSliceCheckBoxIsChecked() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108396)

Комментарий исходника

```
Callback for getting the checked state of the slice check box.
```

<a id="sym-1108557"></a>

## FTextureEditorToolkit::HandleSliceCheckBoxCheckedStateChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 283 · prototype

```
void FTextureEditorToolkit::HandleSliceCheckBoxCheckedStateChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108397)

Комментарий исходника

```
Callback for changing the checked state of the slice check box.
```

<a id="sym-1108558"></a>

## FTextureEditorToolkit::HandleSliceEntryBoxValue

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 286 · prototype

```
TOptional<int32> FTextureEditorToolkit::HandleSliceEntryBoxValue() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108398)

Комментарий исходника

```
Callback for getting the value of the slice index entry box.
```

<a id="sym-1108559"></a>

## FTextureEditorToolkit::HandleSliceEntryBoxChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 289 · prototype

```
void FTextureEditorToolkit::HandleSliceEntryBoxChanged(int32 Slice)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108399)

Комментарий исходника

```
Callback for changing the value of the slice index entry box.
```

<a id="sym-1108560"></a>

## FTextureEditorToolkit::HandleFaceCheckBoxIsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 292 · prototype

```
ECheckBoxState FTextureEditorToolkit::HandleFaceCheckBoxIsChecked() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108400)

Комментарий исходника

```
Callback for getting the checked state of the face check box.
```

<a id="sym-1108561"></a>

## FTextureEditorToolkit::HandleFaceCheckBoxCheckedStateChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 295 · prototype

```
void FTextureEditorToolkit::HandleFaceCheckBoxCheckedStateChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108401)

Комментарий исходника

```
Callback for changing the checked state of the face check box.
```

<a id="sym-1108562"></a>

## FTextureEditorToolkit::HandleFaceEntryBoxValue

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 298 · prototype

```
TOptional<int32> FTextureEditorToolkit::HandleFaceEntryBoxValue() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108402)

Комментарий исходника

```
Callback for getting the value of the face index entry box.
```

<a id="sym-1108563"></a>

## FTextureEditorToolkit::HandleFaceEntryBoxChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 301 · prototype

```
void FTextureEditorToolkit::HandleFaceEntryBoxChanged(int32 Face)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108403)

Комментарий исходника

```
Callback for changing the value of the face index entry box.
```

<a id="sym-1108564"></a>

## FTextureEditorToolkit::HandleView3DCheckBoxIsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 304 · prototype

```
ECheckBoxState FTextureEditorToolkit::HandleView3DCheckBoxIsChecked() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108404)

Комментарий исходника

```
Callback for getting the checked state of the 3D View check box.
```

<a id="sym-1108565"></a>

## FTextureEditorToolkit::HandleView3DCheckBoxCheckedStateChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 307 · prototype

```
void FTextureEditorToolkit::HandleView3DCheckBoxCheckedStateChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108405)

Комментарий исходника

```
Callback for changing the checked state of the 3D View check box.
```

<a id="sym-1108566"></a>

## FTextureEditorToolkit::HandleReimportActionCanExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 310 · prototype

```
bool FTextureEditorToolkit::HandleReimportActionCanExecute() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108406)

Комментарий исходника

```
Callback for determining whether the Reimport action can execute.
```

<a id="sym-1108567"></a>

## FTextureEditorToolkit::HandleReimportActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 313 · prototype

```
void FTextureEditorToolkit::HandleReimportActionExecute()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108407)

Комментарий исходника

```
Callback for executing the Reimport action.
```

<a id="sym-1108568"></a>

## FTextureEditorToolkit::HandleReimportManagerPostReimport

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 316 · prototype

```
void FTextureEditorToolkit::HandleReimportManagerPostReimport(UObject * InObject,bool bSuccess)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108408)

Комментарий исходника

```
Callback that is executed after the reimport manager reimported an asset.
```

<a id="sym-1108569"></a>

## FTextureEditorToolkit::HandleReimportManagerPreReimport

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 319 · prototype

```
void FTextureEditorToolkit::HandleReimportManagerPreReimport(UObject * InObject)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108409)

Комментарий исходника

```
Callback that is executed before the reimport manager reimported an asset.
```

<a id="sym-1108570"></a>

## FTextureEditorToolkit::HandleAssetPostImport

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 322 · prototype

```
void FTextureEditorToolkit::HandleAssetPostImport(UFactory * InFactory,UObject * InObject)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108410)

Комментарий исходника

```
Callback that is executed once an asset is imported
```

<a id="sym-1108571"></a>

## FTextureEditorToolkit::HandleDesaturationChannelActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 325 · prototype

```
void FTextureEditorToolkit::HandleDesaturationChannelActionExecute()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108411)

Комментарий исходника

```
Callback for toggling the Desaturation channel action.
```

<a id="sym-1108572"></a>

## FTextureEditorToolkit::HandleDesaturationChannelActionIsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 328 · prototype

```
bool FTextureEditorToolkit::HandleDesaturationChannelActionIsChecked() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108412)

Комментарий исходника

```
Callback for getting the checked state of the Desaturation channel action.
```

<a id="sym-1108573"></a>

## FTextureEditorToolkit::HandleSettingsActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 331 · prototype

```
void FTextureEditorToolkit::HandleSettingsActionExecute()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108413)

Комментарий исходника

```
Callback for determining whether the Settings action can execute.
```

<a id="sym-1108574"></a>

## FTextureEditorToolkit::HandleTabSpawnerSpawnProperties

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 334 · prototype

```
TSharedRef<SDockTab> FTextureEditorToolkit::HandleTabSpawnerSpawnProperties(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108416)

Комментарий исходника

```
Tab spawner callbacks
```

<a id="sym-1108575"></a>

## FTextureEditorToolkit::HandleTabSpawnerSpawnViewport

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 335 · prototype

```
TSharedRef<SDockTab> FTextureEditorToolkit::HandleTabSpawnerSpawnViewport(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108417)

<a id="sym-1108576"></a>

## FTextureEditorToolkit::HandleTabSpawnerSpawnOodle

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 336 · prototype

```
TSharedRef<SDockTab> FTextureEditorToolkit::HandleTabSpawnerSpawnOodle(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108415)

<a id="sym-1108577"></a>

## FTextureEditorToolkit::HandleTabSpawnerSpawnPlatforms

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 337 · prototype

```
TSharedRef<SDockTab> FTextureEditorToolkit::HandleTabSpawnerSpawnPlatforms(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108414)

<a id="sym-1108578"></a>

## FTextureEditorToolkit::HandleTextureBorderActionExecute

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 340 · prototype

```
void FTextureEditorToolkit::HandleTextureBorderActionExecute()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108418)

Комментарий исходника

```
Callback for toggling the Texture Border action.
```

<a id="sym-1108579"></a>

## FTextureEditorToolkit::HandleTextureBorderActionIsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 343 · prototype

```
bool FTextureEditorToolkit::HandleTextureBorderActionIsChecked() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108419)

Комментарий исходника

```
Callback for getting the checked state of the Texture Border action.
```

<a id="sym-1108580"></a>

## FTextureEditorToolkit::HandleExposureBiasWidgetVisibility

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 346 · prototype

```
EVisibility FTextureEditorToolkit::HandleExposureBiasWidgetVisibility() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108420)

Комментарий исходника

```
Callback for getting the visibility of the exposure bias widget.
```

<a id="sym-1108581"></a>

## FTextureEditorToolkit::HandleExposureBiasBoxValue

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 349 · prototype

```
TOptional<int32> FTextureEditorToolkit::HandleExposureBiasBoxValue() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108421)

Комментарий исходника

```
Callback for getting the exposure bias.
```

<a id="sym-1108582"></a>

## FTextureEditorToolkit::HandleExposureBiasBoxValueChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 352 · prototype

```
void FTextureEditorToolkit::HandleExposureBiasBoxValueChanged(int32 NewExposure)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108422)

Комментарий исходника

```
Callback for changing the exposure bias.
```

<a id="sym-1108583"></a>

## FTextureEditorToolkit::HandleOpacitySliderChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 355 · prototype

```
void FTextureEditorToolkit::HandleOpacitySliderChanged(float NewValue)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108423)

Комментарий исходника

```
Callback for changes in the zoom slider.
```

<a id="sym-1108584"></a>

## FTextureEditorToolkit::HandleOpacitySliderValue

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 358 · prototype

```
TOptional<float> FTextureEditorToolkit::HandleOpacitySliderValue() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108424)

Комментарий исходника

```
Callback for getting the zoom slider's value.
```

<a id="sym-1108585"></a>

## FTextureEditorToolkit::HandleZoomMenuEntryClicked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 361 · prototype

```
void FTextureEditorToolkit::HandleZoomMenuEntryClicked(double ZoomValue)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108426)

Комментарий исходника

```
Callback for clicking an item in the 'Zoom' menu.
```

<a id="sym-1108586"></a>

## FTextureEditorToolkit::HandleZoomMenuFillClicked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 364 · prototype

```
void FTextureEditorToolkit::HandleZoomMenuFillClicked()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108427)

Комментарий исходника

```
Callback for clicking the 'Fill' item in the 'Zoom' menu.
```

<a id="sym-1108587"></a>

## FTextureEditorToolkit::IsZoomMenuFillChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 367 · prototype

```
bool FTextureEditorToolkit::IsZoomMenuFillChecked() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108429)

Комментарий исходника

```
Callback for setting the checked state of the 'Fill' item in the 'Zoom' menu.
```

<a id="sym-1108588"></a>

## FTextureEditorToolkit::HandleZoomMenuFitClicked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 370 · prototype

```
void FTextureEditorToolkit::HandleZoomMenuFitClicked()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108428)

Комментарий исходника

```
Callback for clicking the 'Fit' item in the 'Zoom' menu.
```

<a id="sym-1108589"></a>

## FTextureEditorToolkit::IsZoomMenuFitChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 373 · prototype

```
bool FTextureEditorToolkit::IsZoomMenuFitChecked() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108430)

Комментарий исходника

```
Callback for setting the checked state of the 'Fit' item in the 'Zoom' menu.
```

<a id="sym-1108590"></a>

## FTextureEditorToolkit::HandleZoomPercentageText

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 376 · prototype

```
FText FTextureEditorToolkit::HandleZoomPercentageText() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108431)

Комментарий исходника

```
Callback for getting the zoom percentage text.
```

<a id="sym-1108591"></a>

## FTextureEditorToolkit::HandleZoomSliderChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 379 · prototype

```
void FTextureEditorToolkit::HandleZoomSliderChanged(float NewValue)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108432)

Комментарий исходника

```
Callback for changes in the zoom slider.
```

<a id="sym-1108592"></a>

## FTextureEditorToolkit::HandleZoomSliderValue

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 382 · prototype

```
float FTextureEditorToolkit::HandleZoomSliderValue() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108433)

Комментарий исходника

```
Callback for getting the zoom slider's value.
```

<a id="sym-1108593"></a>

## FTextureEditorToolkit::HandleViewOptionsMenuButtonClicked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 385 · prototype

```
FReply FTextureEditorToolkit::HandleViewOptionsMenuButtonClicked()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108425)

Комментарий исходника

```
Callback for clicking the View Options menu button.
```

<a id="sym-1108594"></a>

## FTextureEditorToolkit::MakeChannelControlWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 387 · prototype

```
TSharedRef<SWidget> FTextureEditorToolkit::MakeChannelControlWidget()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108443)

<a id="sym-1108595"></a>

## FTextureEditorToolkit::MakeLODControlWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 388 · prototype

```
TSharedRef<SWidget> FTextureEditorToolkit::MakeLODControlWidget()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108445)

<a id="sym-1108596"></a>

## FTextureEditorToolkit::MakeLayerControlWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 389 · prototype

```
TSharedRef<SWidget> FTextureEditorToolkit::MakeLayerControlWidget()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108446)

<a id="sym-1108597"></a>

## FTextureEditorToolkit::MakeSliceControlWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 390 · prototype

```
TSharedRef<SWidget> FTextureEditorToolkit::MakeSliceControlWidget()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108447)

<a id="sym-1108598"></a>

## FTextureEditorToolkit::MakeFaceControlWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 391 · prototype

```
TSharedRef<SWidget> FTextureEditorToolkit::MakeFaceControlWidget()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108448)

<a id="sym-1108599"></a>

## FTextureEditorToolkit::MakeExposureContolWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 392 · prototype

```
TSharedRef<SWidget> FTextureEditorToolkit::MakeExposureContolWidget()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108449)

<a id="sym-1108600"></a>

## FTextureEditorToolkit::MakeOpacityControlWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 393 · prototype

```
TSharedRef<SWidget> FTextureEditorToolkit::MakeOpacityControlWidget()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108450)

<a id="sym-1108601"></a>

## FTextureEditorToolkit::MakeZoomControlWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 394 · prototype

```
TSharedRef<SWidget> FTextureEditorToolkit::MakeZoomControlWidget()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108454)

<a id="sym-1108602"></a>

## FTextureEditorToolkit::MakeView3DControlWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 395 · prototype

```
TSharedRef<SWidget> FTextureEditorToolkit::MakeView3DControlWidget()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108455)

<a id="sym-1108603"></a>

## FTextureEditorToolkit::MakePlatformSelectorWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 396 · prototype

```
TSharedRef<SWidget> FTextureEditorToolkit::MakePlatformSelectorWidget()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108451)

<a id="sym-1108604"></a>

## FTextureEditorToolkit::MakePlatformTextureFormatWidget

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 550 · prototype

```
TSharedRef<ITableRow> FTextureEditorToolkit::MakePlatformTextureFormatWidget(TSharedPtr<FPlatformTextureFormats> PlatformTextureFormat,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108349)

<a id="sym-1108605"></a>

## FTextureEditorToolkit::OnUseEditorOodleSettingsChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 556 · prototype

```
void FTextureEditorToolkit::OnUseEditorOodleSettingsChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108442)

<a id="sym-1108606"></a>

## FTextureEditorToolkit::UseEditorOodleSettingsChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 557 · prototype

```
ECheckBoxState FTextureEditorToolkit::UseEditorOodleSettingsChecked() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108441)

<a id="sym-1108607"></a>

## FTextureEditorToolkit::DetectSourceAlphaButton_Clicked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 559 · prototype

```
FReply FTextureEditorToolkit::DetectSourceAlphaButton_Clicked()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108459)

<a id="sym-1108608"></a>

## FTextureEditorToolkit::CanPlatformPreview

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 560 · prototype

```
bool FTextureEditorToolkit::CanPlatformPreview() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108460)

<a id="sym-1108609"></a>

## FTextureEditorToolkit::EditorOodleSettingsEnabled

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 563 · prototype

```
bool FTextureEditorToolkit::EditorOodleSettingsEnabled() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108440)

Комментарий исходника

```
callback for enabling custom encoding sub-controls
```

<a id="sym-1108610"></a>

## FTextureEditorToolkit::GetEditorOodleSettingsEffort

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 566 · prototype

```
int32 FTextureEditorToolkit::GetEditorOodleSettingsEffort() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108434)

Комментарий исходника

```
accessor callbacks for custom encoding sub controls
```

<a id="sym-1108611"></a>

## FTextureEditorToolkit::EditorOodleSettingsEffortChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 567 · prototype

```
void FTextureEditorToolkit::EditorOodleSettingsEffortChanged(int32 NewValue,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108435)

<a id="sym-1108612"></a>

## FTextureEditorToolkit::GetEditorOodleSettingsRDO

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 568 · prototype

```
TOptional<int32> FTextureEditorToolkit::GetEditorOodleSettingsRDO() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108438)

<a id="sym-1108613"></a>

## FTextureEditorToolkit::EditorOodleSettingsRDOCommitted

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 569 · prototype

```
void FTextureEditorToolkit::EditorOodleSettingsRDOCommitted(int32 NewValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108439)

<a id="sym-1108614"></a>

## FTextureEditorToolkit::GetEditorOodleSettingsTiling

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 570 · prototype

```
int32 FTextureEditorToolkit::GetEditorOodleSettingsTiling() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108436)

<a id="sym-1108615"></a>

## FTextureEditorToolkit::EditorOodleSettingsTilingChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 571 · prototype

```
void FTextureEditorToolkit::EditorOodleSettingsTilingChanged(int32 NewValue,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108437)

<a id="sym-1108616"></a>

## FTextureEditorToolkit::EstimateCompressionEnabled

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 581 · function

```
bool FTextureEditorToolkit::EstimateCompressionEnabled() const
```

AST · строки 581–581

```
581 Возвращает bEstimateCompressionEnabled
```

<a id="sym-1108617"></a>

## FTextureEditorToolkit::OnEstimateCompressionChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 593 · prototype

```
void FTextureEditorToolkit::OnEstimateCompressionChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108456)

<a id="sym-1108618"></a>

## FTextureEditorToolkit::EstimateCompressionChecked

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 594 · prototype

```
ECheckBoxState FTextureEditorToolkit::EstimateCompressionChecked() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108457)

<a id="sym-1108619"></a>

## FTextureEditorToolkit::PackagingSettingsChanged

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 604 · prototype

```
void FTextureEditorToolkit::PackagingSettingsChanged(TSharedPtr<FString> Selection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108458)

<a id="sym-1108620"></a>

## FTextureEditorToolkit::PostTextureRecode

Source/Editor/TextureEditor/Private/TextureEditorToolkit.h, строка 609 · prototype

```
void FTextureEditorToolkit::PostTextureRecode()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108296)

<a id="sym-1108621"></a>

## STextureEditorViewport::AddReferencedObjects

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.cpp, строка 17 · function

```
void STextureEditorViewport::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление ViewportClient->AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает ViewportClient->AddReferencedObjects(Collector)
```

<a id="sym-1108622"></a>

## STextureEditorViewport::Construct

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.cpp, строка 22 · function

```
void STextureEditorViewport::Construct(const FArguments & InArgs,const TSharedRef<ITextureEditorToolkit> & InToolkit)
```

AST · строки 22–69

```
24 Записывает в bIsRenderingEnabled значение true
25 Записывает в ToolkitPtr значение InToolkit
27 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SOverlay) // viewport canvas + SOverlay::Slot() .Padding(5.0f, 0.0f) [ SAssignNew(ViewportWidget, SViewport) .EnableGammaCorrection(false) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .ShowEffectWhenDisabled(false) .EnableBlending(true) .ToolTip(SNew(SToolTip).Text(this, &STextureEditorViewport::GetDisplayedResolution)) ] + SOverlay::Slot() .HAlign(HAlign_Right) [ // vertical scroll bar SAssignNew(TextureViewportVerticalScrollBar, SScrollBar) .Visibility(this, &STextureEditorViewport::HandleVerticalScrollBarVisibility) .OnUserScrolled(this, &STextureEditorViewport::HandleVerticalScrollBarScrolled) ] ] + SVerticalBox::Slot() .AutoHeight() [ // horizontal scrollbar SAssignNew(TextureViewportHorizontalScrollBar, SScrollBar) .Orientation( Orient_Horizontal ) .Visibility(this, &STextureEditorViewport::HandleHorizontalScrollBarVisibility) .OnUserScrolled(this, &STextureEditorViewport::HandleHorizontalScrollBarScrolled) ] ]
66 Записывает в ViewportClient значение MakeShareable(new FTextureEditorViewportClient(ToolkitPtr, SharedThis(this)))
68 Записывает в Viewport значение FSceneViewport::Create(ViewportClient, ViewportWidget)
```

<a id="sym-1108623"></a>

## STextureEditorViewport::ModifyCheckerboardTextureColors

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.cpp, строка 71 · function

```
void STextureEditorViewport::ModifyCheckerboardTextureColors()
```

AST · строки 71–77

```
73 Если (ViewportClient.IsValid())
75   Вызывает ViewportClient->ModifyCheckerboardTextureColors()
```

<a id="sym-1108624"></a>

## STextureEditorViewport::EnableRendering

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.cpp, строка 79 · function

```
void STextureEditorViewport::EnableRendering()
```

Выполняет присваивание bIsRenderingEnabled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в bIsRenderingEnabled значение true
```

<a id="sym-1108625"></a>

## STextureEditorViewport::DisableRendering

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.cpp, строка 84 · function

```
void STextureEditorViewport::DisableRendering()
```

Выполняет присваивание bIsRenderingEnabled из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в bIsRenderingEnabled значение false
```

<a id="sym-1108626"></a>

## STextureEditorViewport::GetViewport

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.cpp, строка 89 · function

```
TSharedPtr<FSceneViewport> STextureEditorViewport::GetViewport() const
```

AST · строки 89–92

```
91 Возвращает Viewport
```

<a id="sym-1108627"></a>

## STextureEditorViewport::GetViewportWidget

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.cpp, строка 94 · function

```
TSharedPtr<SViewport> STextureEditorViewport::GetViewportWidget() const
```

AST · строки 94–97

```
96 Возвращает ViewportWidget
```

<a id="sym-1108628"></a>

## STextureEditorViewport::GetVerticalScrollBar

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.cpp, строка 99 · function

```
TSharedPtr<SScrollBar> STextureEditorViewport::GetVerticalScrollBar() const
```

AST · строки 99–102

```
101 Возвращает TextureViewportVerticalScrollBar
```

<a id="sym-1108629"></a>

## STextureEditorViewport::GetHorizontalScrollBar

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.cpp, строка 104 · function

```
TSharedPtr<SScrollBar> STextureEditorViewport::GetHorizontalScrollBar() const
```

AST · строки 104–107

```
106 Возвращает TextureViewportHorizontalScrollBar
```

<a id="sym-1108630"></a>

## STextureEditorViewport::Tick

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.cpp, строка 113 · function

```
void STextureEditorViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 113–119

```
115 Если (bIsRenderingEnabled)
117   Вызывает Viewport->Invalidate()
```

<a id="sym-1108631"></a>

## STextureEditorViewport::GetDisplayedResolution

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.cpp, строка 125 · function

```
FText STextureEditorViewport::GetDisplayedResolution() const
```

Возвращает результат ViewportClient->GetDisplayedResolution без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает ViewportClient->GetDisplayedResolution()
```

<a id="sym-1108632"></a>

## STextureEditorViewport::HandleHorizontalScrollBarScrolled

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.cpp, строка 134 · function

```
void STextureEditorViewport::HandleHorizontalScrollBarScrolled(float InScrollOffsetFraction)
```

AST · строки 134–141

```
136 Объявляет — const float Ratio = ViewportClient->GetViewportHorizontalScrollBarRatio();
137 Объявляет — const float MaxOffset = (Ratio < 1.0f) ? 1.0f - Ratio : 0.0f;
138 Записывает в InScrollOffsetFraction значение FMath::Clamp(InScrollOffsetFraction, 0.0f, MaxOffset)
140 Вызывает TextureViewportHorizontalScrollBar->SetState(InScrollOffsetFraction, Ratio)
```

<a id="sym-1108633"></a>

## STextureEditorViewport::HandleHorizontalScrollBarVisibility

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.cpp, строка 143 · function

```
EVisibility STextureEditorViewport::HandleHorizontalScrollBarVisibility() const
```

AST · строки 143–151

```
145 Если (ViewportClient->GetViewportHorizontalScrollBarRatio() < 1.0f)
147   Возвращает EVisibility::Visible
150 Возвращает EVisibility::Collapsed
```

<a id="sym-1108634"></a>

## STextureEditorViewport::HandleVerticalScrollBarScrolled

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.cpp, строка 153 · function

```
void STextureEditorViewport::HandleVerticalScrollBarScrolled(float InScrollOffsetFraction)
```

AST · строки 153–160

```
155 Объявляет — const float Ratio = ViewportClient->GetViewportVerticalScrollBarRatio();
156 Объявляет — const float MaxOffset = (Ratio < 1.0f) ? 1.0f - Ratio : 0.0f;
157 Записывает в InScrollOffsetFraction значение FMath::Clamp(InScrollOffsetFraction, 0.0f, MaxOffset)
159 Вызывает TextureViewportVerticalScrollBar->SetState(InScrollOffsetFraction, Ratio)
```

<a id="sym-1108635"></a>

## STextureEditorViewport::HandleVerticalScrollBarVisibility

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.cpp, строка 162 · function

```
EVisibility STextureEditorViewport::HandleVerticalScrollBarVisibility() const
```

AST · строки 162–170

```
164 Если (ViewportClient->GetViewportVerticalScrollBarRatio() < 1.0f)
166   Возвращает EVisibility::Visible
169 Возвращает EVisibility::Collapsed
```

<a id="sym-1108636"></a>

## STextureEditorViewport::SLATE_BEGIN_ARGS

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.h, строка 24 · function

```
STextureEditorViewport::SLATE_BEGIN_ARGS(STextureEditorViewport)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1108637"></a>

## STextureEditorViewport::SLATE_END_ARGS

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.h, строка 25 · prototype

```
STextureEditorViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1108638"></a>

## STextureEditorViewport::Construct

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.h, строка 36 · prototype

```
void STextureEditorViewport::Construct(const FArguments & InArgs,const TSharedRef<ITextureEditorToolkit> & InToolkit)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108622)

Комментарий исходника

```
Constructs the widget.

@param InArgs The construction arguments.
```

<a id="sym-1108639"></a>

## STextureEditorViewport::ModifyCheckerboardTextureColors

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.h, строка 41 · prototype

```
void STextureEditorViewport::ModifyCheckerboardTextureColors()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108623)

Комментарий исходника

```
Modifies the checkerboard texture's data.
```

<a id="sym-1108640"></a>

## STextureEditorViewport::EnableRendering

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.h, строка 45 · prototype

```
void STextureEditorViewport::EnableRendering()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108624)

Комментарий исходника

```
Enable viewport rendering
```

<a id="sym-1108641"></a>

## STextureEditorViewport::DisableRendering

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.h, строка 48 · prototype

```
void STextureEditorViewport::DisableRendering()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108625)

Комментарий исходника

```
Disable viewport rendering
```

<a id="sym-1108642"></a>

## STextureEditorViewport::GetViewport

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.h, строка 50 · prototype

```
TSharedPtr<FSceneViewport> STextureEditorViewport::GetViewport() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108626)

<a id="sym-1108643"></a>

## STextureEditorViewport::GetViewportWidget

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.h, строка 51 · prototype

```
TSharedPtr<SViewport> STextureEditorViewport::GetViewportWidget() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108627)

<a id="sym-1108644"></a>

## STextureEditorViewport::GetVerticalScrollBar

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.h, строка 52 · prototype

```
TSharedPtr<SScrollBar> STextureEditorViewport::GetVerticalScrollBar() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108628)

<a id="sym-1108645"></a>

## STextureEditorViewport::GetHorizontalScrollBar

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.h, строка 53 · prototype

```
TSharedPtr<SScrollBar> STextureEditorViewport::GetHorizontalScrollBar() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108629)

<a id="sym-1108646"></a>

## STextureEditorViewport::Tick

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.h, строка 59 · prototype

```
void STextureEditorViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108630)

<a id="sym-1108647"></a>

## STextureEditorViewport::GetDisplayedResolution

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.h, строка 68 · prototype

```
FText STextureEditorViewport::GetDisplayedResolution() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108631)

Комментарий исходника

```
Gets the displayed textures resolution as a string.

@return Texture resolution string.
```

<a id="sym-1108648"></a>

## STextureEditorViewport::HandleHorizontalScrollBarScrolled

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.h, строка 73 · prototype

```
void STextureEditorViewport::HandleHorizontalScrollBarScrolled(float InScrollOffsetFraction)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108632)

Комментарий исходника

```
Callback for the horizontal scroll bar.
```

<a id="sym-1108649"></a>

## STextureEditorViewport::HandleHorizontalScrollBarVisibility

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.h, строка 76 · prototype

```
EVisibility STextureEditorViewport::HandleHorizontalScrollBarVisibility() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108633)

Комментарий исходника

```
Callback for getting the visibility of the horizontal scroll bar.
```

<a id="sym-1108650"></a>

## STextureEditorViewport::HandleVerticalScrollBarScrolled

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.h, строка 79 · prototype

```
void STextureEditorViewport::HandleVerticalScrollBarScrolled(float InScrollOffsetFraction)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108634)

Комментарий исходника

```
Callback for the vertical scroll bar.
```

<a id="sym-1108651"></a>

## STextureEditorViewport::HandleVerticalScrollBarVisibility

Source/Editor/TextureEditor/Private/Widgets/STextureEditorViewport.h, строка 82 · prototype

```
EVisibility STextureEditorViewport::HandleVerticalScrollBarVisibility() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108635)

Комментарий исходника

```
Callback for getting the visibility of the horizontal scroll bar.
```

<a id="sym-1108652"></a>

## ITextureEditorModule::CreateTextureEditor

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorModule.h, строка 29 · prototype

```
TSharedRef<ITextureEditorToolkit> ITextureEditorModule::CreateTextureEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UTexture * Texture)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108653"></a>

## ITextureEditorToolkit::GetTexture

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 21 · prototype

```
UTexture * ITextureEditorToolkit::GetTexture() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108654"></a>

## ITextureEditorToolkit::HasValidTextureResource

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 24 · prototype

```
bool ITextureEditorToolkit::HasValidTextureResource() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108655"></a>

## ITextureEditorToolkit::PopulateQuickInfo

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 27 · prototype

```
void ITextureEditorToolkit::PopulateQuickInfo()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108656"></a>

## ITextureEditorToolkit::CalculateTextureDimensions

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 30 · prototype

```
void ITextureEditorToolkit::CalculateTextureDimensions(int32 & OutWidth,int32 & OutHeight,int32 & OutDepth,int32 & OutArraySize,bool bInIncludeBorderSize) const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108657"></a>

## ITextureEditorToolkit::GetMipLevel

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 33 · prototype

```
int32 ITextureEditorToolkit::GetMipLevel() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108658"></a>

## ITextureEditorToolkit::GetLayer

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 34 · prototype

```
int32 ITextureEditorToolkit::GetLayer() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108659"></a>

## ITextureEditorToolkit::GetSlice

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 35 · prototype

```
int32 ITextureEditorToolkit::GetSlice() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108660"></a>

## ITextureEditorToolkit::GetFace

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 36 · prototype

```
int32 ITextureEditorToolkit::GetFace() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108661"></a>

## ITextureEditorToolkit::GetColourChannelBlendMode

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 37 · prototype

```
ESimpleElementBlendMode ITextureEditorToolkit::GetColourChannelBlendMode() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108662"></a>

## ITextureEditorToolkit::GetUseSpecifiedMip

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 38 · prototype

```
bool ITextureEditorToolkit::GetUseSpecifiedMip() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108663"></a>

## ITextureEditorToolkit::GetUseSpecifiedSlice

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 39 · prototype

```
bool ITextureEditorToolkit::GetUseSpecifiedSlice() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108664"></a>

## ITextureEditorToolkit::GetUseSpecifiedFace

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 40 · prototype

```
bool ITextureEditorToolkit::GetUseSpecifiedFace() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108665"></a>

## ITextureEditorToolkit::GetCustomZoomLevel

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 41 · prototype

```
double ITextureEditorToolkit::GetCustomZoomLevel() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108666"></a>

## ITextureEditorToolkit::SetCustomZoomLevel

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 42 · prototype

```
void ITextureEditorToolkit::SetCustomZoomLevel(double ZoomValue)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108667"></a>

## ITextureEditorToolkit::ZoomIn

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 43 · prototype

```
void ITextureEditorToolkit::ZoomIn()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108668"></a>

## ITextureEditorToolkit::ZoomOut

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 44 · prototype

```
void ITextureEditorToolkit::ZoomOut()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108669"></a>

## ITextureEditorToolkit::GetZoomMode

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 45 · prototype

```
ETextureEditorZoomMode ITextureEditorToolkit::GetZoomMode() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108670"></a>

## ITextureEditorToolkit::SetZoomMode

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 46 · prototype

```
void ITextureEditorToolkit::SetZoomMode(const ETextureEditorZoomMode ZoomMode)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108671"></a>

## ITextureEditorToolkit::CalculateDisplayedZoomLevel

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 47 · prototype

```
double ITextureEditorToolkit::CalculateDisplayedZoomLevel() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108672"></a>

## ITextureEditorToolkit::GetVolumeOpacity

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 48 · prototype

```
float ITextureEditorToolkit::GetVolumeOpacity() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108673"></a>

## ITextureEditorToolkit::SetVolumeOpacity

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 49 · prototype

```
void ITextureEditorToolkit::SetVolumeOpacity(float VolumeOpacity)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108674"></a>

## ITextureEditorToolkit::GetVolumeViewMode

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 50 · prototype

```
ETextureEditorVolumeViewMode ITextureEditorToolkit::GetVolumeViewMode() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108675"></a>

## ITextureEditorToolkit::SetVolumeViewMode

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 51 · prototype

```
void ITextureEditorToolkit::SetVolumeViewMode(const ETextureEditorVolumeViewMode VolumeViewMode)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108676"></a>

## ITextureEditorToolkit::GetCubemapViewMode

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 52 · prototype

```
ETextureEditorCubemapViewMode ITextureEditorToolkit::GetCubemapViewMode() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108677"></a>

## ITextureEditorToolkit::SetCubemapViewMode

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 53 · prototype

```
void ITextureEditorToolkit::SetCubemapViewMode(const ETextureEditorCubemapViewMode CubemapViewMode)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108678"></a>

## ITextureEditorToolkit::IsUsingOrientation

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 54 · prototype

```
bool ITextureEditorToolkit::IsUsingOrientation() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108679"></a>

## ITextureEditorToolkit::GetOrientation

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 55 · prototype

```
const FRotator & ITextureEditorToolkit::GetOrientation() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108680"></a>

## ITextureEditorToolkit::SetOrientation

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 56 · prototype

```
void ITextureEditorToolkit::SetOrientation(const FRotator & InOrientation)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108681"></a>

## ITextureEditorToolkit::ResetOrientation

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 57 · prototype

```
void ITextureEditorToolkit::ResetOrientation()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108682"></a>

## ITextureEditorToolkit::GetSampling

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 58 · prototype

```
ETextureEditorSampling ITextureEditorToolkit::GetSampling() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108683"></a>

## ITextureEditorToolkit::GetExposureBias

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 59 · prototype

```
int32 ITextureEditorToolkit::GetExposureBias() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108684"></a>

## ITextureEditorToolkit::IsVolumeTexture

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 60 · prototype

```
bool ITextureEditorToolkit::IsVolumeTexture() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108685"></a>

## ITextureEditorToolkit::ToggleFitToViewport

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 67 · function

```
void ITextureEditorToolkit::ToggleFitToViewport()
```

AST · строки 67–77

```
69 Если (IsCurrentZoomMode(ETextureEditorZoomMode::Fit))
71   Вызывает SetZoomMode(ETextureEditorZoomMode::Custom)
73 Иначе
75   Вызывает SetZoomMode(ETextureEditorZoomMode::Fit)
```

<a id="sym-1108686"></a>

## ITextureEditorToolkit::IsCurrentZoomMode

Source/Editor/TextureEditor/Public/Interfaces/ITextureEditorToolkit.h, строка 82 · function

```
bool ITextureEditorToolkit::IsCurrentZoomMode(ETextureEditorZoomMode ZoomMode) const
```

AST · строки 82–85

```
84 Возвращает GetZoomMode() == ZoomMode
```

<a id="sym-1108687"></a>

## SVisibilityEditWidget::SLATE_BEGIN_ARGS

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 41 · function

```
SVisibilityEditWidget::SLATE_BEGIN_ARGS(SVisibilityEditWidget)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1108688"></a>

## SVisibilityEditWidget::SLATE_END_ARGS

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 42 · function

```
SVisibilityEditWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 42–55

```
47 Записывает в BaseWidget значение InBaseWidget
48 Записывает в Block значение InBlock
49 Записывает в DialogWidget значение InDialogWidget
51 Вызывает SImage::Construct( SImage::FArguments() .Image(this, &SVisibilityEditWidget::GetBrush) )
```

<a id="sym-1108689"></a>

## SVisibilityEditWidget::HandleClick

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 59 · function

```
FReply SVisibilityEditWidget::HandleClick()
```

AST · строки 59–63

```
61 Вызывает ToggleVisible()
62 Возвращает FReply::Handled()
```

<a id="sym-1108690"></a>

## SVisibilityEditWidget::OnMouseButtonDoubleClick

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 65 · function

```
FReply SVisibilityEditWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат HandleClick без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает HandleClick()
```

<a id="sym-1108691"></a>

## SVisibilityEditWidget::OnMouseButtonDown

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 70 · function

```
FReply SVisibilityEditWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 70–78

```
72 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
74   Возвращает FReply::Unhandled()
77 Возвращает HandleClick()
```

<a id="sym-1108692"></a>

## SVisibilityEditWidget::OnMouseButtonUp

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 80 · function

```
FReply SVisibilityEditWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 80–88

```
82 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
84   Возвращает FReply::Handled()
87 Возвращает FReply::Unhandled()
```

<a id="sym-1108693"></a>

## SVisibilityEditWidget::GetBrush

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 90 · function

```
const FSlateBrush * SVisibilityEditWidget::GetBrush() const
```

AST · строки 90–106

```
92 Если (IsVisible())
94   Объявляет — static const FName NAME_VisibleHoveredBrush("Level.VisibleHighlightIcon16x");
95   Объявляет — static const FName NAME_VisibleNotHoveredBrush("Level.VisibleIcon16x");
96   Возвращает IsHovered() ? FAppStyle::GetBrush(NAME_VisibleHoveredBrush) : FAppStyle::GetBrush(NAME_VisibleNotHoveredBrush)
99 Иначе
101   Объявляет — static const FName NAME_NotVisibleHoveredBrush("Level.NotVisibleHighlightIcon16x");
102   Объявляет — static const FName NAME_NotVisibleNotHoveredBrush("Level.NotVisibleIcon16x");
103   Возвращает IsHovered() ? FAppStyle::GetBrush(NAME_NotVisibleHoveredBrush) : FAppStyle::GetBrush(NAME_NotVisibleNotHoveredBrush)
```

<a id="sym-1108694"></a>

## SVisibilityEditWidget::IsVisible

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 108 · function

```
bool SVisibilityEditWidget::IsVisible() const
```

AST · строки 108–136

```
110 Объявляет — const FName ItemName = Block->GetExtensionHook();
111 Если (ItemName == NAME_None)
113   Возвращает true
116 Объявляет — UToolMenuBase* ToolMenu = BaseWidget.IsValid() ? BaseWidget.Pin()->GetMultiBox()->GetToolMenu() : nullptr;
117 Если (!ToolMenu)
119   Возвращает true
122 Объявляет — FCustomizedToolMenuHierarchy MenuCustomizationHierarchy = ToolMenu->GetMenuCustomizationHierarchy();
123 Если (MenuCustomizationHierarchy.Hierarchy.Num() > 0)
125   Если (Block->GetType() == EMultiBlockType::Heading)
127     Возвращает !MenuCustomizationHierarchy.IsSectionHidden(ItemName)
129   Иначе
131     Возвращает !MenuCustomizationHierarchy.IsEntryHidden(ItemName)
135 Возвращает true
```

<a id="sym-1108695"></a>

## SVisibilityEditWidget::ToggleVisible

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 138 · function

```
void SVisibilityEditWidget::ToggleVisible()
```

AST · строки 138–144

```
140 Если (DialogWidget.IsValid())
142   Вызывает DialogWidget.Pin()->OnToggleVisibleClicked(Block.ToSharedRef(), BaseWidget)
```

<a id="sym-1108696"></a>

## SMultiBlockDragHandle::SLATE_BEGIN_ARGS

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 153 · function

```
SMultiBlockDragHandle::SLATE_BEGIN_ARGS(SMultiBlockDragHandle)
```

AST · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-1108697"></a>

## SMultiBlockDragHandle::SLATE_END_ARGS

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 154 · prototype

```
SMultiBlockDragHandle::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1108698"></a>

## SMultiBlockDragHandle::OnMouseButtonDown

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 158 · prototype

```
FReply SMultiBlockDragHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108706)

<a id="sym-1108699"></a>

## SMultiBlockDragHandle::OnMouseButtonUp

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 159 · prototype

```
FReply SMultiBlockDragHandle::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108707)

<a id="sym-1108700"></a>

## SMultiBlockDragHandle::OnDragEnter

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 161 · prototype

```
void SMultiBlockDragHandle::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108708)

<a id="sym-1108701"></a>

## SMultiBlockDragHandle::OnDragOver

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 162 · prototype

```
FReply SMultiBlockDragHandle::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108709)

<a id="sym-1108702"></a>

## SMultiBlockDragHandle::OnDrop

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 163 · prototype

```
FReply SMultiBlockDragHandle::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108710)

<a id="sym-1108703"></a>

## SMultiBlockDragHandle::OnDragDetected

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 164 · prototype

```
FReply SMultiBlockDragHandle::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108711)

<a id="sym-1108704"></a>

## SMultiBlockDragHandle::OnPaint

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 166 · function

```
int32 SMultiBlockDragHandle::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 166–197

```
168 Записывает в LayerId значение SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
170 Объявляет — bool bIsDropDestination = false;
171 Объявляет — bool bInsertAfter = false;
172 Если (BaseWidget.IsValid() && Block.IsValid())
174   Объявляет — const EVisibility Status = BaseWidget.Pin()->GetCustomizationBorderDragVisibility(Block->GetExtensionHook(), Block->GetType(), bInsertAfter);
175   Если (Status == EVisibility::Visible)
177     Записывает в bIsDropDestination значение true
181 Если (bIsDropDestination)
183   Объявляет — const FSlateBrush* DropIndicatorBrush = FAppStyle::GetBrush(bInsertAfter ? "MultiBox.DragBelow" : "MultiBox.DragAbove");
185   Вызывает FSlateDrawElement::MakeBox ( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), DropIndicatorBrush, ESlateDrawEffect::None, DropIndicatorBrush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
196 Возвращает LayerId
```

<a id="sym-1108705"></a>

## SMultiBlockDragHandle::Construct

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 207 · function

```
void SMultiBlockDragHandle::Construct(const FArguments & InArgs,TSharedRef<SMultiBoxWidget> InBaseWidget,TSharedRef<const FMultiBlock> InBlock,bool bInIsBlockNamedAndToolMenu)
```

AST · строки 207–212

```
209 Записывает в BaseWidget значение InBaseWidget
210 Записывает в Block значение InBlock
211 Записывает в bIsBlockNamedAndToolMenu значение bInIsBlockNamedAndToolMenu
```

<a id="sym-1108706"></a>

## SMultiBlockDragHandle::OnMouseButtonDown

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 214 · function

```
FReply SMultiBlockDragHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 214–225

```
216 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
218   Если (Block->GetExtensionHook() != NAME_None && bIsBlockNamedAndToolMenu)
220     Возвращает FReply::Handled().DetectDrag(SharedThis(this), MouseEvent.GetEffectingButton())
224 Возвращает FReply::Unhandled()
```

<a id="sym-1108707"></a>

## SMultiBlockDragHandle::OnMouseButtonUp

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 227 · function

```
FReply SMultiBlockDragHandle::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 227–235

```
229 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
231   Вызывает BaseWidget.Pin()->GetMultiBox()->OnEditSelectionChanged().ExecuteIfBound(Block.ToSharedRef())
234 Возвращает FReply::Unhandled()
```

<a id="sym-1108708"></a>

## SMultiBlockDragHandle::OnDragEnter

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 237 · function

```
void SMultiBlockDragHandle::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 237–243

```
239 Если ( DragDropEvent.GetOperationAs<FUICommandDragDropOp>().IsValid() )
241   Вызывает BaseWidget.Pin()->OnCustomCommandDragEnter( Block.ToSharedRef(), MyGeometry, DragDropEvent )
```

<a id="sym-1108709"></a>

## SMultiBlockDragHandle::OnDragOver

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 245 · function

```
FReply SMultiBlockDragHandle::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 245–254

```
247 Если ( DragDropEvent.GetOperationAs<FUICommandDragDropOp>().IsValid() )
249   Вызывает BaseWidget.Pin()->OnCustomCommandDragged( Block.ToSharedRef(), MyGeometry, DragDropEvent )
250   Возвращает FReply::Handled()
253 Возвращает FReply::Unhandled()
```

<a id="sym-1108710"></a>

## SMultiBlockDragHandle::OnDrop

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 256 · function

```
FReply SMultiBlockDragHandle::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 256–265

```
258 Если ( DragDropEvent.GetOperationAs<FUICommandDragDropOp>().IsValid() )
260   Вызывает BaseWidget.Pin()->OnCustomCommandDropped()
261   Возвращает FReply::Handled()
264 Возвращает FReply::Unhandled()
```

<a id="sym-1108711"></a>

## SMultiBlockDragHandle::OnDragDetected

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 267 · function

```
FReply SMultiBlockDragHandle::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 267–346

```
269 Объявляет — TSharedPtr<SWidget> CustomDecorator;
271 Объявляет — TSharedRef<SWidget> BlockWidget = Block->MakeWidget(BaseWidget.Pin().ToSharedRef(), EMultiBlockLocation::None, false, nullptr)->AsWidget();
273 Если (Block->IsSeparator())
275   Записывает в CustomDecorator значение SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SSeparator) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding( 20, 0, 40, 0 ) .AutoWidth() [ SNew(STextBlock) .Text(FText::FromName(Block->GetExtensionHook())) ] ]
301 Иначе
301   Если (Block->GetType() == EMultiBlockType::Heading)
303     Записывает в CustomDecorator значение SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SSeparator) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding( 20, 0, 40, 0 ) .AutoWidth() [ BlockWidget ] ]
328   Иначе
330     Записывает в CustomDecorator значение BlockWidget
333 Объявляет — TSharedRef<FUICommandDragDropOp> NewOp = FUICommandDragDropOp::New( Block->GetExtensionHook(), Block->GetType(), Block->IsPartOfHeading(), NAME_None, CustomDecorator, FVector2D(MyGeometry.AbsolutePosition)-MouseEvent.GetScreenSpacePosition() );
342 Вызывает NewOp->SetOnDropNotification( FSimpleDelegate::CreateSP( BaseWidget.Pin().ToSharedRef(), &SMultiBoxWidget::OnDropExternal ) )
344 Объявляет — TSharedRef<FDragDropOperation> DragDropOp = NewOp;
345 Возвращает FReply::Handled().BeginDragDrop( DragDropOp )
```

<a id="sym-1108712"></a>

## SEditToolMenuDialog::InitMenu

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 348 · function

```
void SEditToolMenuDialog::InitMenu(UToolMenu * InMenu)
```

AST · строки 348–370

```
350 Записывает в MenuDialogOpenedWith значение InMenu
352 Вызывает OriginalSettings.Reset()
353 Если (UToolMenu* GeneratedMenu = UToolMenus::Get()->GenerateMenuOrSubMenuForEdit(InMenu))
355   Перебор — for (const FCustomizedToolMenu* CustomizedToolMenu : GeneratedMenu->GetMenuCustomizationHierarchy().Hierarchy)
357     Если (CustomizedToolMenu)
359       Вызывает OriginalSettings.Add(*CustomizedToolMenu)
362   Записывает в CurrentGeneratedMenu значение GeneratedMenu
363   Записывает в MenuNames значение GeneratedMenu->GetMenuHierarchyNames(true)
365 Иначе
367   Записывает в CurrentGeneratedMenu значение nullptr
368   Вызывает MenuNames.Reset()
```

<a id="sym-1108713"></a>

## SEditToolMenuDialog::Construct

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 372 · function

```
void SEditToolMenuDialog::Construct(const FArguments & InArgs)
```

AST · строки 372–378

```
374 Вызывает InitMenu(InArgs._SourceMenu)
376 Вызывает SetSelectedItem(NAME_None, ESelectedEditMenuEntryType::Menu)
377 Вызывает BuildWidget()
```

<a id="sym-1108714"></a>

## SEditToolMenuDialog::HandleOnLiveCodingPatchComplete

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 380 · function

```
void SEditToolMenuDialog::HandleOnLiveCodingPatchComplete()
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 380–383

```
382 Вызывает Refresh()
```

<a id="sym-1108715"></a>

## SEditToolMenuDialog::OnSelectedEntryChanged

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 385 · function

```
void SEditToolMenuDialog::OnSelectedEntryChanged(TSharedRef<const FMultiBlock> InBlock)
```

AST · строки 385–413

```
387 Объявляет — UToolMenu* ToolMenu = CurrentGeneratedMenu.Get();
388 Объявляет — const FName BlockName = InBlock->GetExtensionHook();
390 Объявляет — ESelectedEditMenuEntryType SelectedType = ESelectedEditMenuEntryType::None;
391 Если (InBlock->IsPartOfHeading())
393   Записывает в SelectedType значение ESelectedEditMenuEntryType::Section
394   Если (!ToolMenu->ContainsSection(BlockName))
396     Завершает вызов без значения
399 Иначе
401   Записывает в SelectedType значение ESelectedEditMenuEntryType::Entry
402   Если (!ToolMenu->ContainsEntry(BlockName))
404     Завершает вызов без значения
408 Вызывает SetSelectedItem(BlockName, SelectedType)
409 Если (PropertiesWidget.IsValid())
411   Вызывает PropertiesWidget->SetObject(SelectedObject.Get())
```

<a id="sym-1108716"></a>

## SEditToolMenuDialog::SetSelectedItem

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 415 · function

```
void SEditToolMenuDialog::SetSelectedItem(const FName InName,ESelectedEditMenuEntryType InType)
```

AST · строки 415–446

```
417 Объявляет — UToolMenu* ToolMenu = CurrentGeneratedMenu.Get();
418 Если (!ToolMenu)
420   Вызывает SelectedObject.Reset()
421   Завершает вызов без значения
424 Если (ESelectedEditMenuEntryType::Entry == InType)
426   Объявляет — UToolMenuEditorDialogEntry* NewSelectedObject = NewObject<UToolMenuEditorDialogEntry>();
427   Вызывает NewSelectedObject->Init(ToolMenu, InName)
428   Записывает в SelectedObject значение TStrongObjectPtr<UToolMenuEditorDialogEntry>(NewSelectedObject)
430 Иначе
430   Если (ESelectedEditMenuEntryType::Section == InType)
432     Объявляет — UToolMenuEditorDialogSection* NewSelectedObject = NewObject<UToolMenuEditorDialogSection>();
433     Вызывает NewSelectedObject->Init(ToolMenu, InName)
434     Записывает в SelectedObject значение TStrongObjectPtr<UToolMenuEditorDialogSection>(NewSelectedObject)
436   Иначе
436     Если (ESelectedEditMenuEntryType::Menu == InType)
438       Объявляет — UToolMenuEditorDialogMenu* NewSelectedObject = NewObject<UToolMenuEditorDialogMenu>();
439       Вызывает NewSelectedObject->Init(ToolMenu, ToolMenu->GetMenuName())
440       Записывает в SelectedObject значение TStrongObjectPtr<UToolMenuEditorDialogMenu>(NewSelectedObject)
442     Иначе
444       Вызывает SelectedObject.Reset()
```

<a id="sym-1108717"></a>

## SEditToolMenuDialog::ModifyBlockWidgetAfterMake

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 448 · function

```
TSharedRef<SWidget> SEditToolMenuDialog::ModifyBlockWidgetAfterMake(const TSharedRef<SMultiBoxWidget> & InMultiBoxWidget,const FMultiBlock & InBlock,const TSharedRef<SWidget> & InBlockWidget)
```

AST · строки 448–571

```
450 Объявляет — TSharedRef<const FMultiBox> MultiBox = InMultiBoxWidget->GetMultiBox();
452 Объявляет — const bool bIsEditing = MultiBox->IsInEditMode();
454 Объявляет — static const FName SelectionColor("SelectionColor");
456 Объявляет — UToolMenuBase* ToolMenuBase = MultiBox->GetToolMenu();
457 Объявляет — const FName BlockName = InBlock.GetExtensionHook();
458 Объявляет — const EMultiBlockType BlockType = InBlock.GetType();
460 Объявляет — bool bIsBlockNamedAndToolMenu = false;
461 Если (BlockName != NAME_None && ToolMenuBase)
463   Если (InBlock.IsPartOfHeading())
465     Записывает в bIsBlockNamedAndToolMenu значение ToolMenuBase->ContainsSection(BlockName)
467   Иначе
469     Записывает в bIsBlockNamedAndToolMenu значение ToolMenuBase->ContainsEntry(BlockName)
473 Если (!bIsBlockNamedAndToolMenu)
475   Возвращает SNew(SOverlay) +SOverlay::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(36, 0, 0, 0) [ InBlockWidget ] ] +SOverlay::Slot() [ SNew( SMultiBlockDragHandle, InMultiBoxWidget, InBlock.AsShared(), bIsBlockNamedAndToolMenu ) ]
493 Иначе
493   Если (InBlock.IsSeparator() && InBlock.IsPartOfHeading())
495     Возвращает SNew(SOverlay) +SOverlay::Slot() [ InBlockWidget ] +SOverlay::Slot() [ SNew( SMultiBlockDragHandle, InMultiBoxWidget, InBlock.AsShared(), bIsBlockNamedAndToolMenu ) ]
507   Иначе
509     Возвращает SNew(SOverlay) +SOverlay::Slot() [ SNew(SHorizontalBox) // Drag handle +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(4, 0, 32, 0) .AutoHeight() [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("VerticalBoxDragIndicatorShort")) ] ] ] // Widget content +SHorizontalBox::Slot() [ SNew(SOverlay) +SOverlay::Slot() [ InBlockWidget ] ] ] // Prevent input from reaching BlockWidget and allow drag/drop +SOverlay::Slot() [ SNew( SMultiBlockDragHandle, InMultiBoxWidget, InBlock.AsShared(), bIsBlockNamedAndToolMenu ) ] // Toggle Hidden +SOverlay::Slot() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(20, 0, 0, 0) .AutoHeight() [ // TODO: need to be able to update the proxy object being displayed in details panel // or better, perhaps have the proxy object displayed in the details panel directly lookup the config from UToolMenus singleton? SNew(SVisibilityEditWidget, InMultiBoxWidget, InBlock.AsShared(), SharedThis(this)) ] ] ]
```

<a id="sym-1108718"></a>

## SEditToolMenuDialog::BuildWidget

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 573 · function

```
void SEditToolMenuDialog::BuildWidget()
```

AST · строки 573–723

```
575 Объявляет — UToolMenu* ToolMenu = CurrentGeneratedMenu.Get();
576 Если (!ToolMenu)
578   Операция — ChildSlot [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "LargeText") .Text(LOCTEXT("Unavailable", "Unavailable")) ]
585   Завершает вызов без значения
588 Вызывает ToolMenu->ModifyBlockWidgetAfterMake.BindSP(this, &SEditToolMenuDialog::ModifyBlockWidgetAfterMake)
589 Объявляет — TSharedRef<SWidget> MenuWidget = UToolMenus::Get()->GenerateWidget(ToolMenu);
591 Объявляет — TSharedRef<SMultiBoxWidget> MultiBoxWidget = StaticCastSharedRef<SMultiBoxWidget>(MenuWidget);
592 Объявляет — TSharedRef<FMultiBox> MultiBox = ConstCastSharedRef<FMultiBox>(MultiBoxWidget->GetMultiBox());
593 Вызывает MultiBox->OnEditSelectionChanged().BindSP(this, &SEditToolMenuDialog::OnSelectedEntryChanged)
595 Объявляет — TSharedRef<SWidget> DialogCenter = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ // Preview SNew(SScrollBox) +SScrollBox::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0, 8, 0, 8) [ MenuWidget ] ] ] +SHorizontalBox::Slot() .Padding(32, 0, 0, 0) [ SNew(SVerticalBox) // Dialog buttons Save/Cancel +SVerticalBox::Slot() .AutoHeight() .Padding(0) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("UndoAllChangesButtonText", "Undo all changes")) .ToolTipText(LOCTEXT("UndoAllChangesButtonTooltip", "Undos all changes made to these menus")) .OnClicked(this, &SEditToolMenuDialog::UndoAllChanges) ] +SHorizontalBox::Slot() .Padding(8, 0, 0, 0) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("ResetAllDefaultsButtonText", "Reset all to Defaults")) .ToolTipText(LOCTEXT("ResetAllDefaultsButtonTooltip", "Reset all settings for all menus to default values")) .OnClicked(this, &SEditToolMenuDialog::HandleResetAllClicked) ] +SHorizontalBox::Slot() .Padding(8, 0, 0, 0) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("ResetDefaultsButtonText", "Reset to Defaults")) .ToolTipText(LOCTEXT("ResetDefaultsButtonTooltip", "Reset settings for current menu to default values")) .OnClicked(this, &SEditToolMenuDialog::HandleResetClicked) ] ] +SVerticalBox::Slot() .AutoHeight() [ BuildMenuPropertiesWidget() ] ];
668 Вызывает MenuNameComboData.Reset()
669 Перебор — for (FName It : MenuNames)
671   Вызывает MenuNameComboData.Add(MakeShareable(new FName(It)))
675 Операция — ChildSlot [ SNew(SBorder) .Padding(20) .BorderImage( FAppStyle::GetBrush("Docking.Tab.ContentAreaBrush") ) [ SNew(SVerticalBox) // Title +SVerticalBox::Slot() .AutoHeight() .Padding(0) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "LargeText") .Text(FText::FromName(ToolMenu->MenuName)) ] // Menu names +SVerticalBox::Slot() .AutoHeight() .Padding(0) [ SNew(SComboBox< TSharedPtr<FName> >) .OptionsSource(&MenuNameComboData) .OnGenerateWidget(this, &SEditToolMenuDialog::MakeMenuNameComboEntryWidget) .OnSelectionChanged(this, &SEditToolMenuDialog::OnMenuNamesSelectionChanged) [ SNew(STextBlock) .Text(FText::FromName(ToolMenu->MenuName)) ] ] // Title spacer +SVerticalBox::Slot() .AutoHeight() .Padding(0, 16, 0, 8) [ SNew(SSeparator) ] // Middle of dialog +SVerticalBox::Slot() [ DialogCenter ] ] ]
```

<a id="sym-1108719"></a>

## SEditToolMenuDialog::BuildMenuPropertiesWidget

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 725 · function

```
TSharedRef<SWidget> SEditToolMenuDialog::BuildMenuPropertiesWidget()
```

AST · строки 725–735

```
727 Объявляет — FDetailsViewArgs Args;
728 Записывает в Args.bHideSelectionTip значение true
730 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
731 Записывает в PropertiesWidget значение PropertyModule.CreateDetailView(Args)
732 Вызывает PropertiesWidget->SetObject(SelectedObject.Get())
734 Возвращает PropertiesWidget.ToSharedRef()
```

<a id="sym-1108720"></a>

## SEditToolMenuDialog::MakeMenuNameComboEntryWidget

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 737 · function

```
TSharedRef<SWidget> SEditToolMenuDialog::MakeMenuNameComboEntryWidget(TSharedPtr<FName> InEntry)
```

AST · строки 737–741

```
739 Возвращает SNew(STextBlock) .Text(FText::FromName(*InEntry))
```

<a id="sym-1108721"></a>

## SEditToolMenuDialog::OnMenuNamesSelectionChanged

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 743 · function

```
void SEditToolMenuDialog::OnMenuNamesSelectionChanged(TSharedPtr<FName> InEntry,ESelectInfo::Type SelectInfo)
```

AST · строки 743–816

```
745 Объявляет — UToolMenu* SourceMenu = MenuDialogOpenedWith.Get();
746 Если (!SourceMenu)
748   Вызывает BuildWidget()
749   Завершает вызов без значения
752 Если (!InEntry.IsValid())
754   Вызывает BuildWidget()
755   Завершает вызов без значения
758 Объявляет — const FName* NewMenuNamePtr = InEntry.Get();
759 Объявляет — const FName NewMenuName = NewMenuNamePtr ? *NewMenuNamePtr : NAME_None;
761 Объявляет — FName OldMenuName;
762 Если (UToolMenu* ToolMenu = CurrentGeneratedMenu.Get())
764   Если (ToolMenu->GetMenuName() == NewMenuName)
766     Завершает вызов без значения
769   Записывает в OldMenuName значение ToolMenu->GetMenuName()
772 Объявляет — FToolMenuContext NewMenuContext = SourceMenu->Context;
773 Вызывает NewMenuContext.SetIsEditing(true)
775 Объявляет — TArray<const UToolMenu*> SubMenuChain = SourceMenu->GetSubMenuChain();
776 Если (!SourceMenu->SubMenuParent)
778   Записывает в CurrentGeneratedMenu значение UToolMenus::Get()->GenerateMenu(NewMenuName, NewMenuContext)
780 Иначе
780   Если (SubMenuChain.Num() > 0)
782     Объявляет — FString SubMenuNamePath = SourceMenu->GetSubMenuNamePath();
784     Объявляет — FString NewMenuNameString = NewMenuName.ToString();
785     Объявляет — int32 NumCharactersToKeep = NewMenuNameString.Len() - SubMenuNamePath.Len() - 1;
786     Если (NumCharactersToKeep > 0)
789       Объявляет — FString BaseMenuPath = NewMenuNameString.Left(NumCharactersToKeep);
792       Если (UToolMenu* NewMenu = UToolMenus::Get()->GenerateMenu(*BaseMenuPath, NewMenuContext))
794         Цикл — for (int32 i=1; i < SubMenuChain.Num(); ++i)
796           Если (UToolMenu* SubMenu = UToolMenus::Get()->GenerateSubMenu(NewMenu, SubMenuChain[i]->SubMenuSourceEntryName))
798             Записывает в NewMenu значение SubMenu
800           Иначе
802             Записывает в NewMenu значение nullptr
803             Выходит из ближайшего цикла или switch — break;
807         Если (NewMenu)
809           Записывает в CurrentGeneratedMenu значение NewMenu
815 Вызывает BuildWidget()
```

<a id="sym-1108722"></a>

## SEditToolMenuDialog::OnToggleVisibleClicked

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 818 · function

```
void SEditToolMenuDialog::OnToggleVisibleClicked(TSharedRef<const FMultiBlock> InBlock,TWeakPtr<SMultiBoxWidget> BaseWidget)
```

AST · строки 818–847

```
820 Объявляет — const FName ItemName = InBlock->GetExtensionHook();
821 Если (ItemName == NAME_None)
823   Завершает вызов без значения
826 Объявляет — UToolMenuBase* ToolMenu = BaseWidget.IsValid() ? BaseWidget.Pin()->GetMultiBox()->GetToolMenu() : nullptr;
827 Если (!ToolMenu)
829   Завершает вызов без значения
833 Объявляет — FCustomizedToolMenu* MenuCustomization = ToolMenu->AddMenuCustomization();
834 Объявляет — FCustomizedToolMenuHierarchy MenuCustomizationHierarchy = ToolMenu->GetMenuCustomizationHierarchy();
835 Если (InBlock->GetType() == EMultiBlockType::Heading)
837   Объявляет — bool bHidden = MenuCustomizationHierarchy.IsSectionHidden(ItemName);
838   Записывает в MenuCustomization->AddSection(ItemName)->Visibility значение bHidden ? ECustomizedToolMenuVisibility::Visible : ECustomizedToolMenuVisibility::Hidden
840 Иначе
842   Объявляет — bool bHidden = MenuCustomizationHierarchy.IsEntryHidden(ItemName);
843   Записывает в MenuCustomization->AddEntry(ItemName)->Visibility значение bHidden ? ECustomizedToolMenuVisibility::Visible : ECustomizedToolMenuVisibility::Hidden
846 Вызывает LoadSelectedObjectState()
```

<a id="sym-1108723"></a>

## SEditToolMenuDialog::LoadSelectedObjectState

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 849 · function

```
void SEditToolMenuDialog::LoadSelectedObjectState()
```

AST · строки 849–860

```
851 Если (SelectedObject.IsValid())
853   Вызывает SelectedObject->LoadState()
854   Вызывает SelectedObject->PostEditChange()
855   Если (PropertiesWidget.IsValid())
857     Вызывает PropertiesWidget->ForceRefresh()
```

<a id="sym-1108724"></a>

## SEditToolMenuDialog::CloseContainingWindow

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 862 · function

```
void SEditToolMenuDialog::CloseContainingWindow()
```

AST · строки 862–869

```
864 Объявляет — TSharedPtr<SWindow> ContainingWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
865 Если (ContainingWindow.IsValid())
867   Вызывает ContainingWindow->RequestDestroyWindow()
```

<a id="sym-1108725"></a>

## SEditToolMenuDialog::Refresh

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 871 · function

```
FReply SEditToolMenuDialog::Refresh()
```

AST · строки 871–884

```
873 Если (UToolMenu* ToolMenu = CurrentGeneratedMenu.Get())
875   Записывает в CurrentGeneratedMenu значение UToolMenus::Get()->GenerateMenuOrSubMenuForEdit(ToolMenu)
876   Вызывает UToolMenus::Get()->RefreshMenuWidget(ToolMenu->GetMenuName())
879 Вызывает BuildWidget()
881 Вызывает LoadSelectedObjectState()
883 Возвращает FReply::Handled()
```

<a id="sym-1108726"></a>

## SEditToolMenuDialog::HandleResetClicked

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 886 · function

```
FReply SEditToolMenuDialog::HandleResetClicked()
```

AST · строки 886–895

```
888 Если (UToolMenu* ToolMenu = CurrentGeneratedMenu.Get())
890   Вызывает UToolMenus::Get()->RemoveCustomization(ToolMenu->GetMenuName())
891   Вызывает Refresh()
894 Возвращает FReply::Handled()
```

<a id="sym-1108727"></a>

## SEditToolMenuDialog::HandleResetAllClicked

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 897 · function

```
FReply SEditToolMenuDialog::HandleResetAllClicked()
```

AST · строки 897–907

```
899 Если (FMessageDialog::Open(EAppMsgType::YesNo, EAppReturnType::No, LOCTEXT("ResetAllQuestion", "Remove all menu customizations for all menus?"), LOCTEXT("ResetAllQuestion_Question", "Question")) == EAppReturnType::Yes)
901   Вызывает UToolMenus::Get()->RemoveAllCustomizations()
902   Вызывает OriginalSettings.Reset()
903   Вызывает Refresh()
906 Возвращает FReply::Handled()
```

<a id="sym-1108728"></a>

## SEditToolMenuDialog::SaveSettingsToDisk

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 909 · function

```
void SEditToolMenuDialog::SaveSettingsToDisk()
```

AST · строки 909–912

```
911 Вызывает UToolMenus::Get()->SaveCustomizations()
```

<a id="sym-1108729"></a>

## SEditToolMenuDialog::UndoAllChanges

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 914 · function

```
FReply SEditToolMenuDialog::UndoAllChanges()
```

AST · строки 914–930

```
916 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
917 Перебор — for (const FName& HierarchyMenuName : MenuNames)
919   Вызывает ToolMenus->RemoveCustomization(HierarchyMenuName)
922 Перебор — for (const FCustomizedToolMenu& Original : OriginalSettings)
924   Объявляет — FCustomizedToolMenu* Destination = ToolMenus->AddMenuCustomization(Original.Name);
925   Записывает в *Destination значение Original
928 Вызывает Refresh()
929 Возвращает FReply::Handled()
```

<a id="sym-1108730"></a>

## SEditToolMenuDialog::OnWindowClosed

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.cpp, строка 932 · function

```
void SEditToolMenuDialog::OnWindowClosed(const TSharedRef<SWindow> & Window)
```

AST · строки 932–936

```
934 Вызывает SaveSettingsToDisk()
935 Вызывает UToolMenus::Get()->RefreshAllWidgets()
```

<a id="sym-1108731"></a>

## SEditToolMenuDialog::SLATE_BEGIN_ARGS

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.h, строка 29 · function

```
SEditToolMenuDialog::SLATE_BEGIN_ARGS(SEditToolMenuDialog)
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-1108732"></a>

## SEditToolMenuDialog::SLATE_ARGUMENT

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.h, строка 33 · prototype

```
SEditToolMenuDialog::SLATE_ARGUMENT(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
A reference to the parent window
```

<a id="sym-1108733"></a>

## SEditToolMenuDialog::OnToggleVisibleClicked

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.h, строка 42 · prototype

```
void SEditToolMenuDialog::OnToggleVisibleClicked(TSharedRef<const FMultiBlock> InBlock,TWeakPtr<SMultiBoxWidget> BaseWidget)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108722)

<a id="sym-1108734"></a>

## SEditToolMenuDialog::CloseContainingWindow

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.h, строка 45 · prototype

```
void SEditToolMenuDialog::CloseContainingWindow()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108724)

Комментарий исходника

```
Closes the window that contains this widget
```

<a id="sym-1108735"></a>

## SEditToolMenuDialog::OnWindowClosed

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.h, строка 47 · prototype

```
void SEditToolMenuDialog::OnWindowClosed(const TSharedRef<SWindow> & Window)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108730)

<a id="sym-1108736"></a>

## SEditToolMenuDialog::ModifyBlockWidgetAfterMake

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.h, строка 51 · prototype

```
TSharedRef<SWidget> SEditToolMenuDialog::ModifyBlockWidgetAfterMake(const TSharedRef<SMultiBoxWidget> & InMultiBoxWidget,const FMultiBlock & InBlock,const TSharedRef<SWidget> & InBlockWidget)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108717)

<a id="sym-1108737"></a>

## SEditToolMenuDialog::BuildWidget

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.h, строка 53 · prototype

```
void SEditToolMenuDialog::BuildWidget()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108718)

<a id="sym-1108738"></a>

## SEditToolMenuDialog::HandleOnLiveCodingPatchComplete

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.h, строка 54 · prototype

```
void SEditToolMenuDialog::HandleOnLiveCodingPatchComplete()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108714)

<a id="sym-1108739"></a>

## SEditToolMenuDialog::InitMenu

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.h, строка 56 · prototype

```
void SEditToolMenuDialog::InitMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108712)

<a id="sym-1108740"></a>

## SEditToolMenuDialog::Refresh

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.h, строка 58 · prototype

```
FReply SEditToolMenuDialog::Refresh()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108725)

<a id="sym-1108741"></a>

## SEditToolMenuDialog::HandleResetClicked

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.h, строка 59 · prototype

```
FReply SEditToolMenuDialog::HandleResetClicked()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108726)

<a id="sym-1108742"></a>

## SEditToolMenuDialog::HandleResetAllClicked

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.h, строка 60 · prototype

```
FReply SEditToolMenuDialog::HandleResetAllClicked()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108727)

<a id="sym-1108743"></a>

## SEditToolMenuDialog::UndoAllChanges

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.h, строка 61 · prototype

```
FReply SEditToolMenuDialog::UndoAllChanges()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108729)

<a id="sym-1108744"></a>

## SEditToolMenuDialog::LoadSelectedObjectState

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.h, строка 63 · prototype

```
void SEditToolMenuDialog::LoadSelectedObjectState()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108723)

<a id="sym-1108745"></a>

## SEditToolMenuDialog::SaveSettingsToDisk

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.h, строка 64 · prototype

```
void SEditToolMenuDialog::SaveSettingsToDisk()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108728)

<a id="sym-1108746"></a>

## SEditToolMenuDialog::BuildMenuPropertiesWidget

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.h, строка 66 · prototype

```
TSharedRef<SWidget> SEditToolMenuDialog::BuildMenuPropertiesWidget()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108719)

<a id="sym-1108747"></a>

## SEditToolMenuDialog::MakeMenuNameComboEntryWidget

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.h, строка 67 · prototype

```
TSharedRef<SWidget> SEditToolMenuDialog::MakeMenuNameComboEntryWidget(TSharedPtr<FName> InEntry)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108720)

<a id="sym-1108748"></a>

## SEditToolMenuDialog::OnMenuNamesSelectionChanged

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.h, строка 68 · prototype

```
void SEditToolMenuDialog::OnMenuNamesSelectionChanged(TSharedPtr<FName> InEntry,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108721)

<a id="sym-1108749"></a>

## SEditToolMenuDialog::OnSelectedEntryChanged

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.h, строка 70 · prototype

```
void SEditToolMenuDialog::OnSelectedEntryChanged(TSharedRef<const FMultiBlock> InBlock)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108715)

<a id="sym-1108750"></a>

## SEditToolMenuDialog::SetSelectedItem

Source/Editor/ToolMenusEditor/Private/SEditToolMenuDialog.h, строка 72 · prototype

```
void SEditToolMenuDialog::SetSelectedItem(const FName InName,ESelectedEditMenuEntryType InType)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108716)

<a id="sym-1108751"></a>

## UToolMenuEditorDialogMenu::Init

Source/Editor/ToolMenusEditor/Private/ToolMenusEditor.cpp, строка 8 · function

```
void UToolMenuEditorDialogMenu::Init(UToolMenu * InMenu,const FName InName)
```

AST · строки 8–14

```
10 Записывает в Menu значение InMenu
11 Записывает в Name значение InName
13 Вызывает LoadState()
```

<a id="sym-1108752"></a>

## UToolMenuEditorDialogSection::Init

Source/Editor/ToolMenusEditor/Private/ToolMenusEditor.cpp, строка 16 · function

```
void UToolMenuEditorDialogSection::Init(UToolMenu * InMenu,const FName InName)
```

AST · строки 16–23

```
18 Записывает в Name значение InName
19 Записывает в Type значение ESelectedEditMenuEntryType::Section
20 Записывает в Menu значение InMenu
22 Вызывает LoadState()
```

<a id="sym-1108753"></a>

## UToolMenuEditorDialogSection::LoadState

Source/Editor/ToolMenusEditor/Private/ToolMenusEditor.cpp, строка 25 · function

```
void UToolMenuEditorDialogSection::LoadState()
```

AST · строки 25–41

```
27 Вызывает Super::LoadState()
29 Записывает в Visibility значение ECustomizedToolMenuVisibility::None
31 Если (Menu && Name != NAME_None)
33   Если (FCustomizedToolMenu* CustomizedToolMenu = Menu->FindMenuCustomization())
35     Если (FCustomizedToolMenuSection* Found = CustomizedToolMenu->Sections.Find(Name))
37       Записывает в Visibility значение Found->Visibility
```

<a id="sym-1108754"></a>

## UToolMenuEditorDialogSection::PostEditChangeProperty

Source/Editor/ToolMenusEditor/Private/ToolMenusEditor.cpp, строка 43 · function

```
void UToolMenuEditorDialogSection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 43–56

```
45 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
47 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
48 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UToolMenuEditorDialogEntry, Visibility))
50   Если (Menu)
52     Объявляет — FCustomizedToolMenu* CustomizedToolMenu = Menu->AddMenuCustomization();
53     Записывает в CustomizedToolMenu->AddSection(Name)->Visibility значение Visibility
```

<a id="sym-1108755"></a>

## UToolMenuEditorDialogEntry::Init

Source/Editor/ToolMenusEditor/Private/ToolMenusEditor.cpp, строка 58 · function

```
void UToolMenuEditorDialogEntry::Init(UToolMenu * InMenu,const FName InName)
```

AST · строки 58–98

```
60 Записывает в Name значение InName
61 Записывает в Type значение ESelectedEditMenuEntryType::Entry
62 Записывает в Menu значение InMenu
64 Записывает в OwnerName значение TEXT("")
65 Записывает в ScriptObject значение TEXT("")
66 Записывает в ScriptObjectClass значение TEXT("")
68 Если (Menu)
70   Перебор — for (const FToolMenuSection& Section : Menu->Sections)
72     Если (const FToolMenuEntry* FoundEntry = Section.FindEntry(Name))
74       Если (FoundEntry->Owner.IsSet())
76         Если (!FoundEntry->Owner.TryGetName().IsNone())
78           Записывает в OwnerName значение FoundEntry->Owner.TryGetName().ToString()
80         Иначе
82           Записывает в OwnerName значение TEXT("<Pointer>")
86       Если (UToolMenuEntryScript* EntryScriptObject = FoundEntry->ScriptObject)
88         Записывает в ScriptObject значение EntryScriptObject->GetFullName()
89         Записывает в ScriptObjectClass значение EntryScriptObject->GetClass()->GetFullName()
92       Выходит из ближайшего цикла или switch — break;
97 Вызывает LoadState()
```

<a id="sym-1108756"></a>

## UToolMenuEditorDialogEntry::LoadState

Source/Editor/ToolMenusEditor/Private/ToolMenusEditor.cpp, строка 100 · function

```
void UToolMenuEditorDialogEntry::LoadState()
```

AST · строки 100–116

```
102 Вызывает Super::LoadState()
104 Записывает в Visibility значение ECustomizedToolMenuVisibility::None
106 Если (Menu && Name != NAME_None)
108   Если (FCustomizedToolMenu* CustomizedToolMenu = Menu->FindMenuCustomization())
110     Если (FCustomizedToolMenuEntry* Found = CustomizedToolMenu->Entries.Find(Name))
112       Записывает в Visibility значение Found->Visibility
```

<a id="sym-1108757"></a>

## UToolMenuEditorDialogEntry::PostEditChangeProperty

Source/Editor/ToolMenusEditor/Private/ToolMenusEditor.cpp, строка 118 · function

```
void UToolMenuEditorDialogEntry::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 118–131

```
120 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
122 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
123 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UToolMenuEditorDialogEntry, Visibility))
125   Если (Menu)
127     Объявляет — FCustomizedToolMenu* CustomizedToolMenu = Menu->AddMenuCustomization();
128     Записывает в CustomizedToolMenu->AddEntry(Name)->Visibility значение Visibility
```

<a id="sym-1108758"></a>

## FToolMenusEditorModule::StartupModule

Source/Editor/ToolMenusEditor/Private/ToolMenusEditorModule.cpp, строка 31 · function

```
void FToolMenusEditorModule::StartupModule()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1108759"></a>

## FToolMenusEditorModule::ShutdownModule

Source/Editor/ToolMenusEditor/Private/ToolMenusEditorModule.cpp, строка 35 · function

```
void FToolMenusEditorModule::ShutdownModule()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1108760"></a>

## FToolMenusEditorModule::RegisterShowEditMenusModeCheckbox

Source/Editor/ToolMenusEditor/Private/ToolMenusEditorModule.cpp, строка 41 · function

```
void FToolMenusEditorModule::RegisterShowEditMenusModeCheckbox() const
```

AST · строки 41–67

```
43 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Window");
44 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("WindowLayout");
46 Если (!Section.FindEntry("EnableMenuEditing"))
48   Вызывает Section.AddMenuEntry( "EnableMenuEditing", LOCTEXT("EnableMenuEditing", "Enable Menu Editing"), LOCTEXT("EnableMenuEditing_ToolTip", "Adds command to each menu and toolbar for editing"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { UToolMenus* ToolMenus = UToolMenus::Get(); ToolMenus->SetEditMenusMode(!ToolMenus->GetEditMenusMode()); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([]() { return UToolMenus::Get()->GetEditMenusMode() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })), EUserInterfaceActionType::ToggleButton )
```

<a id="sym-1108761"></a>

## FToolMenusEditorModule::RegisterShowEditMenusModeCheckbox::__anon8b1cc8250102

Source/Editor/ToolMenusEditor/Private/ToolMenusEditorModule.cpp, строка 55 · function

```
FToolMenusEditorModule::RegisterShowEditMenusModeCheckbox::__anon8b1cc8250102()
```

Лямбда AST · строки 55–58

```
54 Захват лямбды — []
56 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
57 Вызывает ToolMenus->SetEditMenusMode(!ToolMenus->GetEditMenusMode())
```

<a id="sym-1108762"></a>

## FToolMenusEditorModule::RegisterShowEditMenusModeCheckbox::__anon8b1cc8250202

Source/Editor/ToolMenusEditor/Private/ToolMenusEditorModule.cpp, строка 61 · function

```
FToolMenusEditorModule::RegisterShowEditMenusModeCheckbox::__anon8b1cc8250202()
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — []
62 Возвращает UToolMenus::Get()->GetEditMenusMode() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1108763"></a>

## FToolMenusEditorModule::OpenEditToolMenuDialog

Source/Editor/ToolMenusEditor/Private/ToolMenusEditorModule.cpp, строка 69 · function

```
void FToolMenusEditorModule::OpenEditToolMenuDialog(UToolMenu * ToolMenu) const
```

AST · строки 69–101

```
71 Объявляет — TSharedPtr<SWindow> ParentWindow = FGlobalTabmanager::Get()->GetRootWindow();
72 Объявляет — const FVector2D WindowSize = FVector2D(940, 540);
73 Объявляет — FText WindowTitle = LOCTEXT("EditMenu_Title", "Edit Menu");
75 Объявляет — TSharedRef<SWindow> EditMenuWindow = SNew(SWindow) .Title(WindowTitle) .ClientSize(WindowSize) .SupportsMinimize(true) .SupportsMaximize(true) .MinWidth(620) .MinHeight(260);
84 Объявляет — TSharedRef<SEditToolMenuDialog> NewDialog = SNew(SEditToolMenuDialog) .ParentWindow(EditMenuWindow) .SourceMenu(ToolMenu);
89 Вызывает EditMenuWindow->SetContent(NewDialog)
91 Вызывает EditMenuWindow->SetOnWindowClosed(FOnWindowClosed::CreateSP(NewDialog, &SEditToolMenuDialog::OnWindowClosed))
93 Если (ToolMenusEditWindowModalCVar)
95   Вызывает FSlateApplication::Get().AddModalWindow(EditMenuWindow, ParentWindow)
97 Иначе
99   Вызывает FSlateApplication::Get().AddWindow(EditMenuWindow)
```

<a id="sym-1108764"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/ToolMenusEditor/Public/IToolMenusEditorModule.h, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogToolMenusEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1108765"></a>

## IToolMenusEditorModule::Get

Source/Editor/ToolMenusEditor/Public/IToolMenusEditorModule.h, строка 17 · function

```
IToolMenusEditorModule & IToolMenusEditorModule::Get()
```

Границы Ctags · строки 17–20

```
19 Возвращает FModuleManager::LoadModuleChecked<IToolMenusEditorModule>("ToolMenusEditor")
```

<a id="sym-1108766"></a>

## IToolMenusEditorModule::IsAvailable

Source/Editor/ToolMenusEditor/Public/IToolMenusEditorModule.h, строка 27 · function

```
bool IToolMenusEditorModule::IsAvailable()
```

AST · строки 27–30

```
29 Возвращает FModuleManager::Get().IsModuleLoaded("ToolMenusEditor")
```

<a id="sym-1108767"></a>

## IToolMenusEditorModule::OpenEditToolMenuDialog

Source/Editor/ToolMenusEditor/Public/IToolMenusEditorModule.h, строка 37 · prototype

```
void IToolMenusEditorModule::OpenEditToolMenuDialog(class UToolMenu * ToolMenu) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108768"></a>

## IToolMenusEditorModule::RegisterShowEditMenusModeCheckbox

Source/Editor/ToolMenusEditor/Public/IToolMenusEditorModule.h, строка 42 · prototype

```
void IToolMenusEditorModule::RegisterShowEditMenusModeCheckbox() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108769"></a>

## UToolMenuEditorDialogObject::LoadState

Source/Editor/ToolMenusEditor/Public/ToolMenusEditor.h, строка 28 · function

```
void UToolMenuEditorDialogObject::LoadState()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1108770"></a>

## UToolMenuEditorDialogMenu::Init

Source/Editor/ToolMenusEditor/Public/ToolMenusEditor.h, строка 38 · prototype

```
void UToolMenuEditorDialogMenu::Init(class UToolMenu * InMenu,const FName InName)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108751)

<a id="sym-1108771"></a>

## UToolMenuEditorDialogSection::Init

Source/Editor/ToolMenusEditor/Public/ToolMenusEditor.h, строка 83 · prototype

```
void UToolMenuEditorDialogSection::Init(class UToolMenu * InMenu,const FName InName)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108752)

<a id="sym-1108772"></a>

## UToolMenuEditorDialogSection::LoadState

Source/Editor/ToolMenusEditor/Public/ToolMenusEditor.h, строка 85 · prototype

```
void UToolMenuEditorDialogSection::LoadState()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108753)

<a id="sym-1108773"></a>

## UToolMenuEditorDialogSection::PostEditChangeProperty

Source/Editor/ToolMenusEditor/Public/ToolMenusEditor.h, строка 87 · prototype

```
void UToolMenuEditorDialogSection::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108754)

<a id="sym-1108774"></a>

## UToolMenuEditorDialogEntry::Init

Source/Editor/ToolMenusEditor/Public/ToolMenusEditor.h, строка 97 · prototype

```
void UToolMenuEditorDialogEntry::Init(class UToolMenu * InMenu,const FName InName)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108755)

<a id="sym-1108775"></a>

## UToolMenuEditorDialogEntry::LoadState

Source/Editor/ToolMenusEditor/Public/ToolMenusEditor.h, строка 99 · prototype

```
void UToolMenuEditorDialogEntry::LoadState()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108756)

<a id="sym-1108776"></a>

## UToolMenuEditorDialogEntry::PostEditChangeProperty

Source/Editor/ToolMenusEditor/Public/ToolMenusEditor.h, строка 101 · prototype

```
void UToolMenuEditorDialogEntry::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108757)

<a id="sym-1108777"></a>

## FTurnkeyEditorSupport::GetUATOptions

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.cpp, строка 45 · function

```
FString FTurnkeyEditorSupport::GetUATOptions()
```

AST · строки 45–55

```
47 Ветка препроцессора — #if WITH_EDITOR
48   Объявляет — FString Options;
49   Обновляет Options операцией += с FString::Printf(TEXT(" -unrealexe=\"%s\""), *FUnrealEdMisc::Get().GetExecutableForCommandlets())
51   Возвращает Options
52   Ветка препроцессора — #else
53     Возвращает TEXT("")
```

<a id="sym-1108778"></a>

## FTurnkeyEditorSupport::AddEditorOptions

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.cpp, строка 58 · function

```
void FTurnkeyEditorSupport::AddEditorOptions(FToolMenuSection & Section)
```

AST · строки 58–78

```
60 Ветка препроцессора — #if WITH_EDITOR
61   Вызывает Section.AddSeparator("TurnkeyOptionsSeparator")
63   Вызывает Section.AddMenuEntry( NAME_None, LOCTEXT("OpenPackagingSettings", "Packaging Settings..."), LOCTEXT("OpenPackagingSettings_ToolTip", "Opens the settings for project packaging."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([] { FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Project", "Project", "Packaging"); })) )
72   Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuDelegateLegacy::CreateLambda([](FMenuBuilder& MenuBuilder, UToolMenu* Menu) { FModuleManager::LoadModuleChecked<IProjectTargetPlatformEditorModule>("ProjectTargetPlatformEditor").AddOpenProjectTargetPlatformEditorMenuItem(MenuBuilder); }) )
```

<a id="sym-1108779"></a>

## FTurnkeyEditorSupport::AddEditorOptions::__anonc94984ca0202

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.cpp, строка 68 · function

```
FTurnkeyEditorSupport::AddEditorOptions::__anonc94984ca0202
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — []
68 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Project", "Project", "Packaging")
```

<a id="sym-1108780"></a>

## FTurnkeyEditorSupport::AddEditorOptions::__anonc94984ca0302

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.cpp, строка 73 · function

```
FTurnkeyEditorSupport::AddEditorOptions::__anonc94984ca0302(FMenuBuilder& MenuBuilder, UToolMenu* Menu)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — []
74 Вызывает FModuleManager::LoadModuleChecked<IProjectTargetPlatformEditorModule>("ProjectTargetPlatformEditor").AddOpenProjectTargetPlatformEditorMenuItem(MenuBuilder)
```

<a id="sym-1108781"></a>

## FTurnkeyEditorSupport::PrepareToLaunchRunningMap

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.cpp, строка 80 · function

```
void FTurnkeyEditorSupport::PrepareToLaunchRunningMap(const FString & DeviceId,const FString & DeviceName)
```

AST · строки 80–93

```
82 Ветка препроцессора — #if WITH_EDITOR
83   Объявляет — ULevelEditorPlaySettings* PlaySettings = GetMutableDefault<ULevelEditorPlaySettings>();
85   Записывает в PlaySettings->LastExecutedLaunchModeType значение LaunchMode_OnDevice
86   Записывает в PlaySettings->LastExecutedLaunchDevice значение DeviceId
87   Записывает в PlaySettings->LastExecutedLaunchName значение DeviceName
89   Вызывает PlaySettings->PostEditChange()
91   Вызывает PlaySettings->SaveConfig()
```

<a id="sym-1108782"></a>

## FTurnkeyEditorSupport::LaunchRunningMap

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.cpp, строка 95 · function

```
void FTurnkeyEditorSupport::LaunchRunningMap(const FString & DeviceId,const FString & DeviceName,const FString & ProjectPath,bool bUseTurnkey,bool bOnSimulator,FStringView Architecture)
```

AST · строки 95–205

```
97 Ветка препроцессора — #if WITH_EDITOR
98   Объявляет — FTargetDeviceId TargetDeviceId;
99   Если (FTargetDeviceId::Parse(DeviceId, TargetDeviceId))
101     Объявляет — const PlatformInfo::FTargetPlatformInfo* PlatformInfo = nullptr;
102     Если (FApp::IsInstalled())
104       Записывает в PlatformInfo значение PlatformInfo::FindPlatformInfo(*TargetDeviceId.GetPlatformName())
106     Иначе
108       Записывает в PlatformInfo значение PlatformInfo::FindPlatformInfo(GetDefault<UPlatformsMenuSettings>()->GetTargetFlavorForPlatform(*TargetDeviceId.GetPlatformName()))
111     Объявляет — FString UBTPlatformName = PlatformInfo->DataDrivenPlatformInfo->UBTPlatformString;
112     Объявляет — FString IniPlatformName = PlatformInfo->IniPlatformName.ToString();
114     Вызывает check(PlatformInfo)
116     Если (FInstalledPlatformInfo::Get().IsPlatformMissingRequiredFile(UBTPlatformName))
118       Если (!FInstalledPlatformInfo::OpenInstallerOptions())
120         Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("MissingPlatformFilesLaunch", "Missing required files to launch on this platform."))
122       Завершает вызов без значения
125     Если (FModuleManager::LoadModuleChecked<IProjectTargetPlatformEditorModule>("ProjectTargetPlatformEditor").ShowUnsupportedTargetWarning(*TargetDeviceId.GetPlatformName()))
127       Вызывает GUnrealEd->CancelPlayingViaLauncher()
129       Объявляет — FRequestPlaySessionParams::FLauncherDeviceInfo DeviceInfo;
130       Записывает в DeviceInfo.DeviceId значение DeviceId
131       Записывает в DeviceInfo.DeviceName значение DeviceName
134       Записывает в DeviceInfo.bUpdateDeviceFlash значение false
135       Записывает в DeviceInfo.bIsSimulator значение bOnSimulator
136       Записывает в DeviceInfo.Architecture значение Architecture
138       Объявляет — FRequestPlaySessionParams SessionParams;
139       Записывает в SessionParams.SessionDestination значение EPlaySessionDestinationType::Launcher
140       Записывает в SessionParams.LauncherTargetDevice значение MoveTemp(DeviceInfo)
143       Если (bUseTurnkey)
145         Объявляет — const FString& RealDeviceName = TargetDeviceId.GetDeviceName();
146         Объявляет — const bool bSkipPlatformCheck = VerifiedPlatformsAndDevices.Contains(UBTPlatformName);
147         Объявляет — const bool bSkipDeviceCheck = VerifiedPlatformsAndDevices.Contains(RealDeviceName);
149         Объявляет — FString CommandLine;
150         Если (bSkipPlatformCheck && bSkipDeviceCheck)
152           Вызывает GUnrealEd->RequestPlaySession(SessionParams)
153           Завершает вызов без значения
155         Иначе
155           Если (bSkipPlatformCheck && !bSkipDeviceCheck)
157             Записывает в CommandLine значение FString::Printf(TEXT("Turnkey -command=VerifySdk -UpdateIfNeeded -platform=%s -SkipPlatform -noturnkeyvariables -device=%s -utf8output -WaitForUATMutex %s %s"), *UBTPlatformName, *RealDeviceName, *PlatformInfo->UATCommandLine, *ITurnkeyIOModule::Get().GetUATParams())
159           Иначе
161             Записывает в CommandLine значение FString::Printf(TEXT("Turnkey -command=VerifySdk -UpdateIfNeeded -platform=%s -noturnkeyvariables -device=%s -utf8output -WaitForUATMutex %s %s"), *UBTPlatformName, *RealDeviceName, *PlatformInfo->UATCommandLine, *ITurnkeyIOModule::Get().GetUATParams())
164         Если (!ProjectPath.IsEmpty())
166           Записывает в CommandLine значение FString::Printf(TEXT(" -ScriptsForProject=\"%s\" %s -project=\"%s\""), *ProjectPath, *CommandLine, *ProjectPath)
168         Объявляет — FText TaskName = LOCTEXT("VerifyingSDK", "Verifying SDK and Device");
170         Вызывает IUATHelperModule::Get().CreateUatTask(CommandLine, FText::FromString(IniPlatformName), TaskName, TaskName, FAppStyle::Get().GetBrush(TEXT("MainFrame.PackageProject")), nullptr, [SessionParams, RealDeviceName, UBTPlatformName](FString Result, double) { // unfortunate string comparison for success bool bWasSuccessful = Result == TEXT("Completed"); AsyncTask(ENamedThreads::GameThread, [SessionParams, bWasSuccessful, RealDeviceName, UBTPlatformName]() { if (bWasSuccessful) { GUnrealEd->RequestPlaySession(SessionParams); VerifiedPlatformsAndDevices.Add(RealDeviceName); VerifiedPlatformsAndDevices.Add(UBTPlatformName); } else { TSharedRef<SWindow> Win = OpenMsgDlgInt_NonModal(EAppMsgType::YesNo, LOCTEXT("SDKCheckFailed", "SDK Verification failed. Would you like to attempt the Launch On anyway?"), LOCTEXT("SDKCheckFailedTitle", "SDK Verification"), FOnMsgDlgResult::CreateLambda([SessionParams](const TSharedRef<SWindow>&, EAppReturnType::Type Choice) { if (Choice == EAppReturnType::Yes) { GUnrealEd->RequestPlaySession(SessionParams); } })); Win->ShowWindow(); } }); })
198       Иначе
200         Вызывает GUnrealEd->RequestPlaySession(SessionParams)
```

<a id="sym-1108783"></a>

## FTurnkeyEditorSupport::LaunchRunningMap::__anonc94984ca0402

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.cpp, строка 172 · function

```
FTurnkeyEditorSupport::LaunchRunningMap::__anonc94984ca0402(FString Result, double)
```

Лямбда AST · строки 172–196

```
171 Захват лямбды — [SessionParams, RealDeviceName, UBTPlatformName]
174 Объявляет — bool bWasSuccessful = Result == TEXT("Completed");
175 Вызывает AsyncTask(ENamedThreads::GameThread, [SessionParams, bWasSuccessful, RealDeviceName, UBTPlatformName]() { if (bWasSuccessful) { GUnrealEd->RequestPlaySession(SessionParams); VerifiedPlatformsAndDevices.Add(RealDeviceName); VerifiedPlatformsAndDevices.Add(UBTPlatformName); } else { TSharedRef<SWindow> Win = OpenMsgDlgInt_NonModal(EAppMsgType::YesNo, LOCTEXT("SDKCheckFailed", "SDK Verification failed. Would you like to attempt the Launch On anyway?"), LOCTEXT("SDKCheckFailedTitle", "SDK Verification"), FOnMsgDlgResult::CreateLambda([SessionParams](const TSharedRef<SWindow>&, EAppReturnType::Type Choice) { if (Choice == EAppReturnType::Yes) { GUnrealEd->RequestPlaySession(SessionParams); } })); Win->ShowWindow(); } })
```

<a id="sym-1108784"></a>

## FTurnkeyEditorSupport::LaunchRunningMap::__anonc94984ca0402::__anonc94984ca0502

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.cpp, строка 176 · function

```
FTurnkeyEditorSupport::LaunchRunningMap::__anonc94984ca0402::__anonc94984ca0502()
```

Лямбда AST · строки 176–195

```
175 Захват лямбды — [SessionParams, bWasSuccessful, RealDeviceName, UBTPlatformName]
177 Если (bWasSuccessful)
179   Вызывает GUnrealEd->RequestPlaySession(SessionParams)
180   Вызывает VerifiedPlatformsAndDevices.Add(RealDeviceName)
181   Вызывает VerifiedPlatformsAndDevices.Add(UBTPlatformName)
183 Иначе
185   Объявляет — TSharedRef<SWindow> Win = OpenMsgDlgInt_NonModal(EAppMsgType::YesNo, LOCTEXT("SDKCheckFailed", "SDK Verification failed. Would you like to attempt the Launch On anyway?"), LOCTEXT("SDKCheckFailedTitle", "SDK Verification"), FOnMsgDlgResult::CreateLambda([SessionParams](const TSharedRef<SWindow>&, EAppReturnType::Type Choice) { if (Choice == EAppReturnType::Yes) { GUnrealEd->RequestPlaySession(SessionParams); } }));
193   Вызывает Win->ShowWindow()
```

<a id="sym-1108785"></a>

## FTurnkeyEditorSupport::LaunchRunningMap::__anonc94984ca0402::__anonc94984ca0502::__anonc94984ca0602

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.cpp, строка 187 · function

```
FTurnkeyEditorSupport::LaunchRunningMap::__anonc94984ca0402::__anonc94984ca0502::__anonc94984ca0602(const TSharedRef<SWindow>&, EAppReturnType::Type Choice)
```

Лямбда AST · строки 187–192

```
186 Захват лямбды — [SessionParams]
188 Если (Choice == EAppReturnType::Yes)
190   Вызывает GUnrealEd->RequestPlaySession(SessionParams)
```

<a id="sym-1108786"></a>

## FTurnkeyEditorSupport::SaveAll

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.cpp, строка 207 · function

```
void FTurnkeyEditorSupport::SaveAll()
```

AST · строки 207–219

```
209 Ветка препроцессора — #if WITH_EDITOR
210   Вызывает FEditorFileUtils::SaveDirtyPackages(false /*bPromptUserToSave*/ , true /*bSaveMapPackages*/ , true /*bSaveContentPackages*/ , false /*bFastSave*/ , false /*bNotifyNoPackagesSaved*/ , false /*bCanBeDeclined*/)
216   Ветка препроцессора — #else
217     Вызывает unimplemented()
```

<a id="sym-1108787"></a>

## FTurnkeyEditorSupport::DoesProjectHaveCode

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.cpp, строка 221 · function

```
bool FTurnkeyEditorSupport::DoesProjectHaveCode()
```

AST · строки 221–230

```
223 Ветка препроцессора — #if WITH_EDITOR
224   Объявляет — FGameProjectGenerationModule& GameProjectModule = FModuleManager::LoadModuleChecked<FGameProjectGenerationModule>(TEXT("GameProjectGeneration"));
225   Возвращает GameProjectModule.Get().ProjectHasCodeFiles()
226   Ветка препроцессора — #else
227     Вызывает unimplemented()
228     Возвращает false
```

<a id="sym-1108788"></a>

## FTurnkeyEditorSupport::RunUAT

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.cpp, строка 232 · function

```
void FTurnkeyEditorSupport::RunUAT(const FString & CommandLine,const FText & PlatformDisplayName,const FText & TaskName,const FText & TaskShortName,const FSlateBrush * TaskIcon,const TArray<FAnalyticsEventAttribute> * OptionalAnalyticsParamArray,TFunction<void (FString,double)> ResultCallback,const FText & ExtraSubText)
```

AST · строки 232–240

```
234 Ветка препроцессора — #if WITH_EDITOR
235   Объявляет — const FString ResultLocation;
236   Вызывает IUATHelperModule::Get().CreateUatTask(CommandLine, PlatformDisplayName, TaskName, TaskShortName, TaskIcon, OptionalAnalyticsParamArray, ResultCallback, ResultLocation, ExtraSubText)
237   Ветка препроцессора — #else
238     Вызывает unimplemented()
```

<a id="sym-1108789"></a>

## FTurnkeyEditorSupport::ShowOKCancelDialog

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.cpp, строка 245 · function

```
bool FTurnkeyEditorSupport::ShowOKCancelDialog(FText Message,FText Title)
```

AST · строки 245–259

```
247 Ветка препроцессора — #if WITH_EDITOR
248   Объявляет — FSuppressableWarningDialog::FSetupInfo Info(Message, Title, TEXT("TurkeyEditorDialog"));
250   Записывает в Info.ConfirmText значение LOCTEXT("TurnkeyDialog_Confirm", "Continue")
251   Записывает в Info.CancelText значение LOCTEXT("TurnkeyDialogK_Cancel", "Cancel")
252   Объявляет — FSuppressableWarningDialog Dialog(Info);
254   Возвращает Dialog.ShowModal() != FSuppressableWarningDialog::EResult::Cancel
255   Ветка препроцессора — #else
256     Вызывает unimplemented()
257     Возвращает false
```

<a id="sym-1108790"></a>

## FTurnkeyEditorSupport::ShowRestartToast

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.cpp, строка 261 · function

```
void FTurnkeyEditorSupport::ShowRestartToast()
```

AST · строки 261–267

```
263 Ветка препроцессора — #if WITH_EDITOR
265   Вызывает FModuleManager::GetModuleChecked<ISettingsEditorModule>("SettingsEditor").OnApplicationRestartRequired()
```

<a id="sym-1108791"></a>

## FTurnkeyEditorSupport::ShowRebuildToast

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.cpp, строка 269 · function

```
void FTurnkeyEditorSupport::ShowRebuildToast()
```

AST · строки 269–279

```
271 Ветка препроцессора — #if WITH_EDITOR
274   Объявляет — FNotificationInfo* Info = new FNotificationInfo( LOCTEXT("Turnkey_RebuildRequired", "The editor must be rebuilt to include support for the new platform") );
275   Записывает в Info->ExpireDuration значение 8.0f
276   Записывает в Info->Image значение FAppStyle::GetBrush("Icons.InfoWithColor")
277   Вызывает FSlateNotificationManager::Get().QueueNotification(Info)
```

<a id="sym-1108792"></a>

## FTurnkeyEditorSupport::CheckSupportedPlatforms

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.cpp, строка 281 · function

```
bool FTurnkeyEditorSupport::CheckSupportedPlatforms(FName IniPlatformName)
```

AST · строки 281–288

```
283 Ветка препроцессора — #if WITH_EDITOR
284   Возвращает FModuleManager::LoadModuleChecked<IProjectTargetPlatformEditorModule>("ProjectTargetPlatformEditor").ShowUnsupportedTargetWarning(IniPlatformName)
285   Ветка препроцессора — #else
286     Возвращает true
```

<a id="sym-1108793"></a>

## FTurnkeyEditorSupport::ShowInstallationHelp

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.cpp, строка 290 · function

```
void FTurnkeyEditorSupport::ShowInstallationHelp(FName IniPlatformName,FString DocLink)
```

AST · строки 290–299

```
292 Ветка препроцессора — #if WITH_EDITOR
294   Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::GetModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
295   Вызывает MainFrameModule.BroadcastMainFrameSDKNotInstalled(IniPlatformName.ToString(), DocLink)
296   Ветка препроцессора — #else
297     Вызывает unimplemented()
```

<a id="sym-1108794"></a>

## FTurnkeyEditorSupport::IsPIERunning

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.cpp, строка 301 · function

```
bool FTurnkeyEditorSupport::IsPIERunning()
```

AST · строки 301–308

```
303 Ветка препроцессора — #if WITH_EDITOR
304   Возвращает GEditor->PlayWorld != NULL
305   Ветка препроцессора — #else
306     Возвращает false
```

<a id="sym-1108795"></a>

## FTurnkeyEditorSupport::GetUATOptions

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.h, строка 14 · prototype

```
FString FTurnkeyEditorSupport::GetUATOptions()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108777)

<a id="sym-1108796"></a>

## FTurnkeyEditorSupport::PrepareToLaunchRunningMap

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.h, строка 16 · prototype

```
void FTurnkeyEditorSupport::PrepareToLaunchRunningMap(const FString & DeviceId,const FString & DeviceName)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108781)

<a id="sym-1108797"></a>

## FTurnkeyEditorSupport::LaunchRunningMap

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.h, строка 17 · prototype

```
void FTurnkeyEditorSupport::LaunchRunningMap(const FString & DeviceId,const FString & DeviceName,const FString & ProjectPath,bool bUseTurnkey,bool bOnSimulator=false,FStringView Architecture={})
```

[Разбор связанной реализации](symbols-1109.md#sym-1108782)

<a id="sym-1108798"></a>

## FTurnkeyEditorSupport::AddEditorOptions

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.h, строка 18 · prototype

```
void FTurnkeyEditorSupport::AddEditorOptions(struct FToolMenuSection & MenuBuilder)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108778)

<a id="sym-1108799"></a>

## FTurnkeyEditorSupport::SaveAll

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.h, строка 20 · prototype

```
void FTurnkeyEditorSupport::SaveAll()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108786)

<a id="sym-1108800"></a>

## FTurnkeyEditorSupport::DoesProjectHaveCode

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.h, строка 21 · prototype

```
bool FTurnkeyEditorSupport::DoesProjectHaveCode()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108787)

<a id="sym-1108801"></a>

## FTurnkeyEditorSupport::RunUAT

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.h, строка 22 · prototype

```
void FTurnkeyEditorSupport::RunUAT(const FString & CommandLine,const FText & PlatformDisplayName,const FText & TaskName,const FText & TaskShortName,const struct FSlateBrush * TaskIcon,const TArray<struct FAnalyticsEventAttribute> * OptionalAnalyticsParamArray=nullptr,TFunction<void (FString,double)> ResultCallback=TFunction<void (FString,double)> (),const FText & ExtraSubText=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-1109.md#sym-1108788)

<a id="sym-1108802"></a>

## FTurnkeyEditorSupport::ShowOKCancelDialog

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.h, строка 24 · prototype

```
bool FTurnkeyEditorSupport::ShowOKCancelDialog(FText Message,FText Title)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108789)

<a id="sym-1108803"></a>

## FTurnkeyEditorSupport::ShowRestartToast

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.h, строка 25 · prototype

```
void FTurnkeyEditorSupport::ShowRestartToast()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108790)

<a id="sym-1108804"></a>

## FTurnkeyEditorSupport::ShowRebuildToast

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.h, строка 26 · prototype

```
void FTurnkeyEditorSupport::ShowRebuildToast()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108791)

<a id="sym-1108805"></a>

## FTurnkeyEditorSupport::CheckSupportedPlatforms

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.h, строка 27 · prototype

```
bool FTurnkeyEditorSupport::CheckSupportedPlatforms(FName IniPlatformName)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108792)

<a id="sym-1108806"></a>

## FTurnkeyEditorSupport::ShowInstallationHelp

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.h, строка 28 · prototype

```
void FTurnkeyEditorSupport::ShowInstallationHelp(FName IniPlatformName,FString DocLink)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108793)

<a id="sym-1108807"></a>

## FTurnkeyEditorSupport::IsPIERunning

Source/Editor/TurnkeySupport/Private/TurnkeyEditorSupport.h, строка 29 · prototype

```
bool FTurnkeyEditorSupport::IsPIERunning()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108794)

<a id="sym-1108808"></a>

## FTurnkeySupportModule::MakeTurnkeyMenu

Source/Editor/TurnkeySupport/Private/TurnkeySupportModule.h, строка 24 · prototype

```
void FTurnkeySupportModule::MakeTurnkeyMenu(FToolMenuSection & MenuSection,const FToolMenuInsert & InsertPosition) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1108809"></a>

## FTurnkeySupportModule::MakeQuickLaunchItems

Source/Editor/TurnkeySupport/Private/TurnkeySupportModule.h, строка 25 · prototype

```
void FTurnkeySupportModule::MakeQuickLaunchItems(class UToolMenu * Menu,FOnQuickLaunchSelected ExternalOnClickDelegate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1108810"></a>

## FTurnkeySupportModule::RepeatQuickLaunch

Source/Editor/TurnkeySupport/Private/TurnkeySupportModule.h, строка 26 · prototype

```
void FTurnkeySupportModule::RepeatQuickLaunch(FString DeviceId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1108811"></a>

## FTurnkeySupportModule::UpdateSdkInfo

Source/Editor/TurnkeySupport/Private/TurnkeySupportModule.h, строка 30 · prototype

```
void FTurnkeySupportModule::UpdateSdkInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1108812"></a>

## FTurnkeySupportModule::UpdateSdkInfoForAllDevices

Source/Editor/TurnkeySupport/Private/TurnkeySupportModule.h, строка 31 · prototype

```
void FTurnkeySupportModule::UpdateSdkInfoForAllDevices()
```

Реализация для этой записи пока не установлена.

<a id="sym-1108813"></a>

## FTurnkeySupportModule::UpdateSdkInfoForProxy

Source/Editor/TurnkeySupport/Private/TurnkeySupportModule.h, строка 32 · prototype

```
void FTurnkeySupportModule::UpdateSdkInfoForProxy(const TSharedRef<class ITargetDeviceProxy> & AddedProxy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1108814"></a>

## FTurnkeySupportModule::UpdateSdkInfoForDevices

Source/Editor/TurnkeySupport/Private/TurnkeySupportModule.h, строка 33 · prototype

```
void FTurnkeySupportModule::UpdateSdkInfoForDevices(TArray<FString> DeviceIds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1108815"></a>

## FTurnkeySupportModule::GetSdkInfo

Source/Editor/TurnkeySupport/Private/TurnkeySupportModule.h, строка 35 · prototype

```
FTurnkeySdkInfo FTurnkeySupportModule::GetSdkInfo(FName PlatformName,bool bBlockIfQuerying=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1108816"></a>

## FTurnkeySupportModule::GetSdkInfoForDeviceId

Source/Editor/TurnkeySupport/Private/TurnkeySupportModule.h, строка 36 · prototype

```
FTurnkeySdkInfo FTurnkeySupportModule::GetSdkInfoForDeviceId(const FString & DeviceId) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1108817"></a>

## FTurnkeySupportModule::ClearDeviceStatus

Source/Editor/TurnkeySupport/Private/TurnkeySupportModule.h, строка 37 · prototype

```
void FTurnkeySupportModule::ClearDeviceStatus(FName PlatformName=NAME_None)
```

Реализация для этой записи пока не установлена.

<a id="sym-1108818"></a>

## FTurnkeySupportModule::StartupModule

Source/Editor/TurnkeySupport/Private/TurnkeySupportModule.h, строка 42 · prototype

```
void FTurnkeySupportModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1108819"></a>

## FTurnkeySupportModule::ShutdownModule

Source/Editor/TurnkeySupport/Private/TurnkeySupportModule.h, строка 43 · prototype

```
void FTurnkeySupportModule::ShutdownModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1108820"></a>

## FTurnkeySupportModule::SupportsDynamicReloading

Source/Editor/TurnkeySupport/Private/TurnkeySupportModule.h, строка 45 · function

```
bool FTurnkeySupportModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–48

```
47 Возвращает true
```

<a id="sym-1108821"></a>

## FTurnkeySupportModule::MakeTurnkeyMenuWidget

Source/Editor/TurnkeySupport/Private/TurnkeySupportModule.h, строка 60 · prototype

```
TSharedRef<SWidget> FTurnkeySupportModule::MakeTurnkeyMenuWidget() const
```

Комментарий исходника

```
menu helpers
```

<a id="sym-1108822"></a>

## FTurnkeySupportModule::Exec_Editor

Source/Editor/TurnkeySupport/Private/TurnkeySupportModule.h, строка 64 · prototype

```
bool FTurnkeySupportModule::Exec_Editor(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Комментарий исходника

```
FSelfRegisteringExec interface
```

<a id="sym-1108823"></a>

## ConvertToDDPIPlatform

Source/Editor/TurnkeySupport/Private/TurnkeyWrapper.cpp, строка 16 · function

```
FString ConvertToDDPIPlatform(const FString & Platform)
```

AST · строки 16–24

```
18 Объявляет — FString New = Platform.Replace(TEXT("Editor"), TEXT("")).Replace(TEXT("Client"), TEXT("")).Replace(TEXT("Server"), TEXT(""));
19 Если (New == TEXT("Win64"))
21   Записывает в New значение TEXT("Windows")
23 Возвращает New
```

<a id="sym-1108824"></a>

## ConvertToDDPIPlatform

Source/Editor/TurnkeySupport/Private/TurnkeyWrapper.cpp, строка 26 · function

```
FName ConvertToDDPIPlatform(const FName & Platform)
```

AST · строки 26–29

```
28 Возвращает FName(*ConvertToDDPIPlatform(Platform.ToString()))
```

<a id="sym-1108825"></a>

## ConvertToUATPlatform

Source/Editor/TurnkeySupport/Private/TurnkeyWrapper.cpp, строка 31 · function

```
FString ConvertToUATPlatform(const FString & Platform)
```

AST · строки 31–39

```
33 Объявляет — FString New = ConvertToDDPIPlatform(Platform);
34 Если (New == TEXT("Windows"))
36   Записывает в New значение TEXT("Win64")
38 Возвращает New
```

<a id="sym-1108826"></a>

## ConvertToUATDeviceId

Source/Editor/TurnkeySupport/Private/TurnkeyWrapper.cpp, строка 41 · function

```
FString ConvertToUATDeviceId(const FString & DeviceId)
```

AST · строки 41–51

```
43 Объявляет — TArray<FString> PlatformAndDevice;
44 Объявляет — int32 NumElems = DeviceId.ParseIntoArray(PlatformAndDevice, TEXT("@"), true);
45 Если (NumElems < 2)
47   Вызывает UE_LOGF(LogTurnkeySupport, Fatal, "Badly formatted deviceId: %ls", *DeviceId)
50 Возвращает FString::Printf(TEXT("%s@%s"), *ConvertToUATPlatform(PlatformAndDevice[0]), *PlatformAndDevice[1])
```

<a id="sym-1108827"></a>

## ConvertToDDPIDeviceId

Source/Editor/TurnkeySupport/Private/TurnkeyWrapper.cpp, строка 53 · function

```
FString ConvertToDDPIDeviceId(const FString & DeviceId)
```

AST · строки 53–63

```
55 Объявляет — TArray<FString> PlatformAndDevice;
56 Объявляет — int32 NumElems = DeviceId.ParseIntoArray(PlatformAndDevice, TEXT("@"), true);
57 Если (NumElems < 2)
59   Вызывает UE_LOGF(LogTurnkeySupport, Fatal, "Badly formatted deviceId: %ls", *DeviceId)
62 Возвращает FString::Printf(TEXT("%s@%s"), *ConvertToDDPIPlatform(PlatformAndDevice[0]), *PlatformAndDevice[1])
```

<a id="sym-1108828"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/TurnkeySupport/Public/Interfaces/ITurnkeySupportModule.h, строка 61 · prototype

```
DECLARE_DELEGATE_OneParam(FOnQuickLaunchSelected,FString)
```

Явное объявление · строки 61–61

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQuickLaunchSelected,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1108829"></a>

## ITurnkeySupportModule::MakeTurnkeyMenu

Source/Editor/TurnkeySupport/Public/Interfaces/ITurnkeySupportModule.h, строка 75 · prototype

```
void ITurnkeySupportModule::MakeTurnkeyMenu(FToolMenuSection & MenuSection,const FToolMenuInsert & InsertPosition) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108830"></a>

## ITurnkeySupportModule::MakeQuickLaunchItems

Source/Editor/TurnkeySupport/Public/Interfaces/ITurnkeySupportModule.h, строка 80 · prototype

```
void ITurnkeySupportModule::MakeQuickLaunchItems(class UToolMenu * Menu,FOnQuickLaunchSelected ExternalOnClickDelegate) const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108831"></a>

## ITurnkeySupportModule::RepeatQuickLaunch

Source/Editor/TurnkeySupport/Public/Interfaces/ITurnkeySupportModule.h, строка 85 · prototype

```
void ITurnkeySupportModule::RepeatQuickLaunch(FString DeviceId)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108832"></a>

## ITurnkeySupportModule::UpdateSdkInfo

Source/Editor/TurnkeySupport/Public/Interfaces/ITurnkeySupportModule.h, строка 90 · prototype

```
void ITurnkeySupportModule::UpdateSdkInfo()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108833"></a>

## ITurnkeySupportModule::UpdateSdkInfoForDevices

Source/Editor/TurnkeySupport/Public/Interfaces/ITurnkeySupportModule.h, строка 95 · prototype

```
void ITurnkeySupportModule::UpdateSdkInfoForDevices(TArray<FString> DeviceIds)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108834"></a>

## ITurnkeySupportModule::GetSdkInfo

Source/Editor/TurnkeySupport/Public/Interfaces/ITurnkeySupportModule.h, строка 98 · prototype

```
FTurnkeySdkInfo ITurnkeySupportModule::GetSdkInfo(FName PlatformName,bool bBlockIfQuerying=true) const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108835"></a>

## ITurnkeySupportModule::GetSdkInfoForDeviceId

Source/Editor/TurnkeySupport/Public/Interfaces/ITurnkeySupportModule.h, строка 99 · prototype

```
FTurnkeySdkInfo ITurnkeySupportModule::GetSdkInfoForDeviceId(const FString & DeviceId) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108836"></a>

## ITurnkeySupportModule::ClearDeviceStatus

Source/Editor/TurnkeySupport/Public/Interfaces/ITurnkeySupportModule.h, строка 101 · prototype

```
void ITurnkeySupportModule::ClearDeviceStatus(FName PlatformName=NAME_None)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108837"></a>

## ITurnkeySupportModule::Get

Source/Editor/TurnkeySupport/Public/Interfaces/ITurnkeySupportModule.h, строка 111 · function

```
ITurnkeySupportModule & ITurnkeySupportModule::Get()
```

Границы Ctags · строки 111–115

```
113 Объявляет — static const FName TurnkeySupportModuleName = "TurnkeySupport";
114 Возвращает FModuleManager::LoadModuleChecked<ITurnkeySupportModule>(TurnkeySupportModuleName)
```

<a id="sym-1108838"></a>

## ITurnkeySupportModule::~ITurnkeySupportModule

Source/Editor/TurnkeySupport/Public/Interfaces/ITurnkeySupportModule.h, строка 122 · prototype

```
ITurnkeySupportModule::~ITurnkeySupportModule()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1108839"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/TurnkeySupport/Public/TurnkeySupport.h, строка 26 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTurnkeySupport,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1108840"></a>

## ConvertToDDPIPlatform

Source/Editor/TurnkeySupport/Public/TurnkeySupport.h, строка 28 · prototype

```
FString ConvertToDDPIPlatform(const FString & Platform)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108823)

<a id="sym-1108841"></a>

## ConvertToDDPIPlatform

Source/Editor/TurnkeySupport/Public/TurnkeySupport.h, строка 29 · prototype

```
FName ConvertToDDPIPlatform(const FName & Platform)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108824)

<a id="sym-1108842"></a>

## ConvertToUATPlatform

Source/Editor/TurnkeySupport/Public/TurnkeySupport.h, строка 30 · prototype

```
FString ConvertToUATPlatform(const FString & Platform)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108825)

<a id="sym-1108843"></a>

## ConvertToUATDeviceId

Source/Editor/TurnkeySupport/Public/TurnkeySupport.h, строка 31 · prototype

```
FString ConvertToUATDeviceId(const FString & DeviceId)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108826)

<a id="sym-1108844"></a>

## ConvertToDDPIDeviceId

Source/Editor/TurnkeySupport/Public/TurnkeySupport.h, строка 32 · prototype

```
FString ConvertToDDPIDeviceId(const FString & DeviceId)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108827)

<a id="sym-1108845"></a>

## IUATHelperModule::Get

Source/Editor/UATHelper/Public/IUATHelperModule.h, строка 25 · function

```
IUATHelperModule & IUATHelperModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked< IUATHelperModule >( "UATHelper" )
```

<a id="sym-1108846"></a>

## IUATHelperModule::IsAvailable

Source/Editor/UATHelper/Public/IUATHelperModule.h, строка 35 · function

```
bool IUATHelperModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "UATHelper" )
```

<a id="sym-1108847"></a>

## IUATHelperModule::CreateUatTask

Source/Editor/UATHelper/Public/IUATHelperModule.h, строка 47 · prototype

```
void IUATHelperModule::CreateUatTask(const FString & CommandLine,const FText & PlatformDisplayName,const FText & TaskName,const FText & TaskShortName,const FSlateBrush * TaskIcon,const TArray<struct FAnalyticsEventAttribute> * OptionalAnalyticsParamArray=nullptr,UatTaskResultCallack ResultCallback=UatTaskResultCallack (),const FString & ResultLocation=FString (),const FText & ExtraSubText=FText::GetEmpty ())
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1108848"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UATHelper/UATHelperModule.cpp, строка 44 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(UATHelper,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1108849"></a>

## FMainFrameActionsNotificationTask::FMainFrameActionsNotificationTask

Source/Editor/UATHelper/UATHelperModule.cpp, строка 64 · function

```
FMainFrameActionsNotificationTask::FMainFrameActionsNotificationTask(TWeakPtr<SNotificationItem> InNotificationItemPtr,SNotificationItem::ECompletionState InCompletionState,const FText & InText,const FText & InLinkText=FText (),bool InExpireAndFadeout=true,const TOptional<FText> & InSubText=TOptional<FText> ())
```

AST · строки 64–71

```
65 Инициализирует — : CompletionState(InCompletionState) , NotificationItemPtr(InNotificationItemPtr) , Text(InText) , LinkText(InLinkText) , bExpireAndFadeout(InExpireAndFadeout) , SubText(InSubText)
71 Пустое тело функции.
```

<a id="sym-1108850"></a>

## FMainFrameActionsNotificationTask::HandleHyperlinkNavigate

Source/Editor/UATHelper/UATHelperModule.cpp, строка 73 · function

```
void FMainFrameActionsNotificationTask::HandleHyperlinkNavigate()
```

AST · строки 73–76

```
75 Вызывает FMessageLog("PackagingResults").Open(EMessageSeverity::Error, true)
```

<a id="sym-1108851"></a>

## FMainFrameActionsNotificationTask::HandleDismissButtonClicked

Source/Editor/UATHelper/UATHelperModule.cpp, строка 78 · function

```
void FMainFrameActionsNotificationTask::HandleDismissButtonClicked()
```

AST · строки 78–90

```
80 Объявляет — TSharedPtr<SNotificationItem> NotificationItem = ExpireNotificationItemPtr.Pin();
81 Если (NotificationItem.IsValid())
84   Вызывает NotificationItem->SetExpireDuration(0.0f)
85   Вызывает NotificationItem->SetFadeOutDuration(0.0f)
86   Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Fail)
87   Вызывает NotificationItem->ExpireAndFadeout()
88   Вызывает ExpireNotificationItemPtr.Reset()
```

<a id="sym-1108852"></a>

## FMainFrameActionsNotificationTask::DoTask

Source/Editor/UATHelper/UATHelperModule.cpp, строка 92 · function

```
void FMainFrameActionsNotificationTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 92–154

```
94 Если ( NotificationItemPtr.IsValid() )
96   Если (CompletionState == SNotificationItem::CS_Fail)
98     Вызывает GEditor->PlayEditorSound(TEXT("/Engine/EditorSounds/Notifications/CompileFailed_Cue.CompileFailed_Cue"))
100   Иначе
102     Вызывает GEditor->PlayEditorSound(TEXT("/Engine/EditorSounds/Notifications/CompileSuccess_Cue.CompileSuccess_Cue"))
105   Объявляет — TSharedPtr<SNotificationItem> NotificationItem = NotificationItemPtr.Pin();
106   Вызывает NotificationItem->SetText(Text)
108   Если (SubText.IsSet())
110     Вызывает NotificationItem->SetSubText(SubText.GetValue())
113   Если (!LinkText.IsEmpty())
115     Объявляет — FText VLinkText(LinkText);
116     Объявляет — const TAttribute<FText> Message = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateLambda([VLinkText]() { return VLinkText; }));
121     Вызывает NotificationItem->SetHyperlink(FSimpleDelegate::CreateStatic(&HandleHyperlinkNavigate), Message)
125   Записывает в ExpireNotificationItemPtr значение NotificationItem
126   Если (bExpireAndFadeout)
128     Вызывает NotificationItem->SetExpireDuration(6.0f)
129     Вызывает NotificationItem->SetFadeOutDuration(0.5f)
130     Вызывает NotificationItem->SetCompletionState(CompletionState)
131     Вызывает NotificationItem->ExpireAndFadeout()
133   Иначе
136     Вызывает NotificationItem->SetCompletionState(CompletionState)
140   Объявляет — const UEditorPerProjectUserSettings* SettingsPtr = GetDefault<UEditorPerProjectUserSettings>();
141   Если (SettingsPtr->bGetAttentionOnUATCompletion)
143     Объявляет — IMainFrameModule* MainFrame = FModuleManager::LoadModulePtr<IMainFrameModule>("MainFrame");
144     Если (MainFrame != nullptr)
146       Объявляет — TSharedPtr<SWindow> ParentWindow = MainFrame->GetParentWindow();
147       Если (ParentWindow != nullptr)
149         Вызывает ParentWindow->DrawAttention(FWindowDrawAttentionParameters(EWindowDrawAttentionRequestType::UntilActivated))
```

<a id="sym-1108853"></a>

## FMainFrameActionsNotificationTask::DoTask::__anon10c5e4f50102

Source/Editor/UATHelper/UATHelperModule.cpp, строка 117 · function

```
FMainFrameActionsNotificationTask::DoTask::__anon10c5e4f50102()
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — [VLinkText]
118 Возвращает VLinkText
```

<a id="sym-1108854"></a>

## FMainFrameActionsNotificationTask::GetSubsequentsMode

Source/Editor/UATHelper/UATHelperModule.cpp, строка 156 · function

```
ESubsequentsMode::Type FMainFrameActionsNotificationTask::GetSubsequentsMode()
```

AST · строки 156–156

```
156 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1108855"></a>

## FMainFrameActionsNotificationTask::GetDesiredThread

Source/Editor/UATHelper/UATHelperModule.cpp, строка 157 · function

```
ENamedThreads::Type FMainFrameActionsNotificationTask::GetDesiredThread()
```

AST · строки 157–157

```
157 Возвращает ENamedThreads::GameThread
```

<a id="sym-1108856"></a>

## FMainFrameActionsNotificationTask::GetStatId

Source/Editor/UATHelper/UATHelperModule.cpp, строка 158 · function

```
TStatId FMainFrameActionsNotificationTask::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FMainFrameActionsNotificationTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FMainFrameActionsNotificationTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1108857"></a>

## FPackagingErrorHandler::AddMessageToMessageLog

Source/Editor/UATHelper/UATHelperModule.cpp, строка 194 · function

```
void FPackagingErrorHandler::AddMessageToMessageLog(FString MessageString,EMessageSeverity::Type MessageType)
```

AST · строки 194–256

```
196 Если ((MessageType == EMessageSeverity::Error || MessageType == EMessageSeverity::Warning))
198   Объявляет — FAssetData AssetData;
201   Объявляет — TArray<FString> MessageArray;
202   Вызывает MessageString.ParseIntoArray(MessageArray, TEXT(": "), true)
204   Объявляет — FString AssetPath = MessageArray.Num() > 0 ? MessageArray[0] : TEXT("");
205   Если (AssetPath.Len())
208     Объявляет — FString LongPackageName;
209     Вызывает FPaths::NormalizeFilename(AssetPath)
210     Если (!FPaths::IsRelative(AssetPath) && FPackageName::TryConvertFilenameToLongPackageName(AssetPath, LongPackageName))
213       Записывает в AssetPath значение LongPackageName + TEXT(".") + FPackageName::GetShortName(LongPackageName)
214       Объявляет — FSoftObjectPath SoftAssetPath(AssetPath);
215       Если (!SoftAssetPath.IsNull())
217         Объявляет — static const FName AssetRegistryModuleName(TEXT("AssetRegistry"));
218         Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryModuleName);
219         Записывает в AssetData значение AssetRegistryModule.Get().GetAssetByObjectPath(SoftAssetPath, true)
225   Если (AssetData.IsValid())
228     Если (MessageType == EMessageSeverity::Error)
230       Записывает в bHasAssetErrors значение true
233     Объявляет — FMessageLog Message("PackagingResults");
234     Объявляет — TSharedRef<FTokenizedMessage> PackagingMsg = MessageType == EMessageSeverity::Error ? Message.Error() : Message.Warning();
236     Вызывает PackagingMsg->AddToken(FTextToken::Create(FText::FromString(MessageArray.Num() > 1 ? MessageArray[1] : MessageString)))
238     Если (AssetData.IsValid())
240       Вызывает PackagingMsg->AddToken(FUObjectToken::Create(AssetData.GetAsset()))
248 Объявляет — FText MsgText = FText::FromString(MessageString);
250 Объявляет — TSharedRef<FTokenizedMessage> Message = FTokenizedMessage::Create(MessageType);
251 Вызывает Message->AddToken(FTextToken::Create(MsgText))
253 Объявляет — FMessageLog MessageLog("PackagingResults");
254 Вызывает MessageLog.AddMessage(Message)
```

<a id="sym-1108858"></a>

## FPackagingErrorHandler::SyncMessageWithMessageLog

Source/Editor/UATHelper/UATHelperModule.cpp, строка 264 · function

```
void FPackagingErrorHandler::SyncMessageWithMessageLog(FString MessageString,EMessageSeverity::Type MessageType)
```

AST · строки 264–282

```
266 Вызывает DECLARE_CYCLE_STAT(TEXT("FSimpleDelegateGraphTask.SendPackageErrorToMessageLog"), STAT_FSimpleDelegateGraphTask_SendPackageErrorToMessageLog, STATGROUP_TaskGraphTasks)
271 Вызывает MessageString.ReplaceInline(TEXT("\r"), TEXT(""))
272 Вызывает MessageString.ReplaceInline(TEXT("\n"), TEXT(""))
277 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateStatic(&FPackagingErrorHandler::AddMessageToMessageLog, MessageString, MessageType), GET_STATID(STAT_FSimpleDelegateGraphTask_SendPackageErrorToMessageLog), nullptr, ENamedThreads::GameThread )
```

<a id="sym-1108859"></a>

## FPackagingErrorHandler::ProcessAndHandleCookMessageOutput

Source/Editor/UATHelper/UATHelperModule.cpp, строка 294 · function

```
bool FPackagingErrorHandler::ProcessAndHandleCookMessageOutput(FString UATOutput)
```

AST · строки 294–310

```
296 Объявляет — FString LhsUATOutputMsg, ParsedCookIssue;
297 Если (UATOutput.Split(TEXT("Shaders left to compile "), &LhsUATOutputMsg, &ParsedCookIssue))
299   Если (GShaderCompilingManager)
301     Если (ParsedCookIssue.IsNumeric())
303       Объявляет — int32 ShadersLeft = FCString::Atoi(*ParsedCookIssue);
304       Вызывает GShaderCompilingManager->SetExternalJobs(ShadersLeft)
307   Возвращает false
309 Возвращает true
```

<a id="sym-1108860"></a>

## FPackagingErrorHandler::ProcessAndHandleCookErrorOutput

Source/Editor/UATHelper/UATHelperModule.cpp, строка 317 · function

```
void FPackagingErrorHandler::ProcessAndHandleCookErrorOutput(FString UATOutput)
```

AST · строки 317–338

```
319 Объявляет — FString LhsUATOutputMsg, ParsedCookIssue;
322 Если (UATOutput.Split(TEXT("CookResults:Warning: "), &LhsUATOutputMsg, &ParsedCookIssue) )
324   Вызывает SyncMessageWithMessageLog(ParsedCookIssue, EMessageSeverity::Warning)
326 Иначе
326   Если (UATOutput.Split(TEXT("CookResults:Error: "), &LhsUATOutputMsg, &ParsedCookIssue) )
328     Вызывает SyncMessageWithMessageLog(ParsedCookIssue, EMessageSeverity::Error)
330   Иначе
330     Если (UATOutput.Split(TEXT("Warning: "), &LhsUATOutputMsg, &ParsedCookIssue))
332       Вызывает SyncMessageWithMessageLog(ParsedCookIssue, EMessageSeverity::Warning)
334     Иначе
334       Если (UATOutput.Split(TEXT("Error: "), &LhsUATOutputMsg, &ParsedCookIssue))
336         Вызывает SyncMessageWithMessageLog(ParsedCookIssue, EMessageSeverity::Error)
```

<a id="sym-1108861"></a>

## FPackagingErrorHandler::SendPackagingErrorToMessageLog

Source/Editor/UATHelper/UATHelperModule.cpp, строка 345 · function

```
void FPackagingErrorHandler::SendPackagingErrorToMessageLog(int32 ErrorCode)
```

AST · строки 345–348

```
347 Вызывает SyncMessageWithMessageLog(FEditorAnalytics::TranslateErrorCode(ErrorCode), EMessageSeverity::Error)
```

<a id="sym-1108862"></a>

## FPackagingErrorHandler::GetHasAssetErrors

Source/Editor/UATHelper/UATHelperModule.cpp, строка 353 · function

```
bool FPackagingErrorHandler::GetHasAssetErrors()
```

AST · строки 353–353

```
353 Возвращает bHasAssetErrors
```

<a id="sym-1108863"></a>

## FPackagingErrorHandler::ClearAssetErrors

Source/Editor/UATHelper/UATHelperModule.cpp, строка 358 · function

```
void FPackagingErrorHandler::ClearAssetErrors()
```

Выполняет присваивание bHasAssetErrors из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 358–358

```
358 Записывает в bHasAssetErrors значение false
```

<a id="sym-1108864"></a>

## FUATHelperModule::FUATHelperModule

Source/Editor/UATHelper/UATHelperModule.cpp, строка 370 · function

```
FUATHelperModule::FUATHelperModule()
```

AST · строки 370–372

```
371 Пустое тело функции.
```

<a id="sym-1108865"></a>

## FUATHelperModule::StartupModule

Source/Editor/UATHelper/UATHelperModule.cpp, строка 374 · function

```
void FUATHelperModule::StartupModule()
```

AST · строки 374–376

```
375 Пустое тело функции.
```

<a id="sym-1108866"></a>

## FUATHelperModule::ShutdownModule

Source/Editor/UATHelper/UATHelperModule.cpp, строка 378 · function

```
void FUATHelperModule::ShutdownModule()
```

AST · строки 378–380

```
379 Пустое тело функции.
```

<a id="sym-1108867"></a>

## FUATHelperModule::CreateUatTask

Source/Editor/UATHelper/UATHelperModule.cpp, строка 382 · function

```
void FUATHelperModule::CreateUatTask(const FString & CommandLine,const FText & PlatformDisplayName,const FText & TaskName,const FText & TaskShortName,const FSlateBrush * TaskIcon,const TArray<FAnalyticsEventAttribute> * OptionalAnalyticsParamArray,UatTaskResultCallack ResultCallback,const FString & ResultLocation,const FText & ExtraSubText)
```

AST · строки 382–491

```
385 Если (!TaskShortName.CompareToCaseIgnored(FText::FromString(TEXT("Packaging"))) || !TaskShortName.CompareToCaseIgnored(FText::FromString(TEXT("Cooking"))))
388   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
389   Если (MessageLogModule.IsRegisteredLogListing(TEXT("PackagingResults")))
391     Объявляет — TSharedRef<IMessageLogListing> PackagingResultsListing = MessageLogModule.GetLogListing(TEXT("PackagingResults"));
392     Вызывает PackagingResultsListing->ClearMessages()
396 Объявляет — FGameProjectGenerationModule& GameProjectModule = FModuleManager::LoadModuleChecked<FGameProjectGenerationModule>(TEXT("GameProjectGeneration"));
397 Объявляет — bool bHasCode = GameProjectModule.Get().ProjectHasCodeFiles();
400 Если (!FPaths::FileExists(FSerializedUATProcess::GetUATPath()))
402   Объявляет — FFormatNamedArguments Arguments;
403   Вызывает Arguments.Add(TEXT("File"), FText::FromString(FSerializedUATProcess::GetUATPath()))
404   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("RequiredFileNotFoundMessage", "A required file could not be found:\n{File}"), Arguments))
406   Объявляет — TArray<FAnalyticsEventAttribute> ParamArray;
407   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("Time"), 0.0))
408   Объявляет — FString EventName = (CommandLine.Contains(TEXT("-package")) ? TEXT("Editor.Package") : TEXT("Editor.Cook"));
409   Вызывает FEditorAnalytics::ReportEvent(EventName + TEXT(".Failed"), PlatformDisplayName.ToString(), bHasCode, EAnalyticsErrorCodes::UATNotFound, ParamArray)
411   Завершает вызов без значения
414 Объявляет — TSharedPtr<FSerializedUATProcess> UatProcess = MakeShareable(new FSerializedUATProcess(CommandLine));
416 Вызывает FPackagingErrorHandler::ClearAssetErrors()
419 Объявляет — FFormatNamedArguments Arguments;
420 Вызывает Arguments.Add(TEXT("Platform"), PlatformDisplayName)
421 Вызывает Arguments.Add(TEXT("TaskName"), TaskName)
422 Объявляет — FText NotificationFormat = (PlatformDisplayName.IsEmpty()) ? LOCTEXT("UatTaskInProgressNotificationNoPlatform", "{TaskName}...") : LOCTEXT("UatTaskInProgressNotification", "{TaskName} for {Platform}...");
423 Объявляет — FNotificationInfo Info( FText::Format( NotificationFormat, Arguments) );
425 Записывает в Info.Image значение TaskIcon
426 Записывает в Info.bFireAndForget значение false
427 Записывает в Info.FadeOutDuration значение 0.0f
428 Записывает в Info.ExpireDuration значение 0.0f
429 Записывает в Info.Hyperlink значение FSimpleDelegate::CreateStatic(&FUATHelperModule::HandleUatHyperlinkNavigate)
430 Записывает в Info.HyperlinkText значение LOCTEXT("ShowOutputLogHyperlink", "Show Output Log")
431 Записывает в Info.SubText значение ExtraSubText
432 Вызывает Info.ButtonDetails.Add( FNotificationButtonInfo( LOCTEXT("UatTaskCancel", "Cancel"), LOCTEXT("UatTaskCancelToolTip", "Cancels execution of this task."), FSimpleDelegate::CreateStatic(&FUATHelperModule::HandleUatCancelButtonClicked, UatProcess), SNotificationItem::CS_Pending ) )
440 Вызывает Info.ButtonDetails.Add( FNotificationButtonInfo( LOCTEXT("UatTaskDismiss", "Dismiss"), FText(), FSimpleDelegate::CreateStatic(&FMainFrameActionsNotificationTask::HandleDismissButtonClicked), SNotificationItem::CS_Fail ) )
449 Объявляет — TSharedPtr<SNotificationItem> NotificationItem = FSlateNotificationManager::Get().AddNotification(Info);
450 Объявляет — TSharedPtr<SNotificationItem> OldNotification = NotificationItemPtr.Pin();
451 Если (OldNotification.IsValid())
453   Вызывает OldNotification->Fadeout()
456 Если (!NotificationItem.IsValid())
458   Завершает вызов без значения
461 Объявляет — FString EventName = (CommandLine.Contains(TEXT("-package")) ? TEXT("Editor.Package") : TEXT("Editor.Cook"));
462 Если (OptionalAnalyticsParamArray != nullptr)
464   Вызывает FEditorAnalytics::ReportEvent(EventName + TEXT(".Start"), PlatformDisplayName.ToString(), bHasCode, *OptionalAnalyticsParamArray)
466 Иначе
468   Вызывает FEditorAnalytics::ReportEvent(EventName + TEXT(".Start"), PlatformDisplayName.ToString(), bHasCode)
471 Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Pending)
474 Записывает в NotificationItemPtr значение NotificationItem
476 Объявляет — EventData Data;
477 Записывает в Data.StartTime значение FPlatformTime::Seconds()
478 Записывает в Data.EventName значение EventName
479 Записывает в Data.bProjectHasCode значение bHasCode
480 Записывает в Data.ResultCallback значение ResultCallback
481 Вызывает UatProcess->OnCanceled().BindStatic(&FUATHelperModule::HandleUatProcessCanceled, NotificationItemPtr, PlatformDisplayName, TaskShortName, Data)
482 Вызывает UatProcess->OnCompleted().BindStatic(&FUATHelperModule::HandleUatProcessCompleted, NotificationItemPtr, PlatformDisplayName, TaskShortName, Data, ResultLocation)
483 Вызывает UatProcess->OnOutput().BindStatic(&FUATHelperModule::HandleUatProcessOutput, NotificationItemPtr, PlatformDisplayName, TaskShortName)
484 Вызывает UatProcess->OnLaunchFailed().BindStatic(&FUATHelperModule::HandleUatLaunchFailed, NotificationItemPtr, PlatformDisplayName, TaskShortName, Data)
486 Объявляет — TWeakPtr<FSerializedUATProcess> UatProcessPtr(UatProcess);
487 Вызывает FEditorDelegates::OnShutdownPostPackagesSaved.Add(FSimpleDelegate::CreateStatic(&FUATHelperModule::HandleUatCancelButtonClicked, UatProcessPtr))
489 Вызывает UatProcess->Launch()
490 Вызывает GEditor->PlayEditorSound(TEXT("/Engine/EditorSounds/Notifications/CompileStart_Cue.CompileStart_Cue"))
```

<a id="sym-1108868"></a>

## FUATHelperModule::HandleUatHyperlinkNavigate

Source/Editor/UATHelper/UATHelperModule.cpp, строка 493 · function

```
void FUATHelperModule::HandleUatHyperlinkNavigate()
```

AST · строки 493–497

```
495 Объявляет — FOutputLogModule& OutputLogModule = FOutputLogModule::Get();
496 Вызывает OutputLogModule.FocusOutputLog()
```

<a id="sym-1108869"></a>

## FUATHelperModule::HandleUatResultHyperlinkNavigate

Source/Editor/UATHelper/UATHelperModule.cpp, строка 499 · function

```
void FUATHelperModule::HandleUatResultHyperlinkNavigate(FString ResultLocation)
```

AST · строки 499–505

```
501 Если (!ResultLocation.IsEmpty())
503   Вызывает FPlatformProcess::ExploreFolder(*(ResultLocation))
```

<a id="sym-1108870"></a>

## FUATHelperModule::HandleUatCancelButtonClicked

Source/Editor/UATHelper/UATHelperModule.cpp, строка 507 · function

```
void FUATHelperModule::HandleUatCancelButtonClicked(TSharedPtr<FSerializedUATProcess> PackagerProcess)
```

AST · строки 507–513

```
509 Если ( PackagerProcess.IsValid() )
511   Вызывает PackagerProcess->Cancel(true)
```

<a id="sym-1108871"></a>

## FUATHelperModule::HandleUatCancelButtonClicked

Source/Editor/UATHelper/UATHelperModule.cpp, строка 515 · function

```
void FUATHelperModule::HandleUatCancelButtonClicked(TWeakPtr<FSerializedUATProcess> PackagerProcessPtr)
```

AST · строки 515–522

```
517 Объявляет — TSharedPtr<FMonitoredProcess> PackagerProcess = PackagerProcessPtr.Pin();
518 Если ( PackagerProcess.IsValid() )
520   Вызывает PackagerProcess->Cancel(true)
```

<a id="sym-1108872"></a>

## FUATHelperModule::HandleUatProcessCanceled

Source/Editor/UATHelper/UATHelperModule.cpp, строка 524 · function

```
void FUATHelperModule::HandleUatProcessCanceled(TWeakPtr<SNotificationItem> NotificationItemPtr,FText PlatformDisplayName,FText TaskName,EventData Event)
```

AST · строки 524–555

```
526 Объявляет — FFormatNamedArguments Arguments;
527 Вызывает Arguments.Add(TEXT("Platform"), PlatformDisplayName)
528 Вызывает Arguments.Add(TEXT("TaskName"), TaskName)
530 Объявляет — const FText NoLinkText;
531 Объявляет — const FText ClearedSubText;
532 Объявляет — const bool bExpireAndFadeout = true;
533 Вызывает TGraphTask<FMainFrameActionsNotificationTask>::CreateTask().ConstructAndDispatchWhenReady( NotificationItemPtr, SNotificationItem::CS_Fail, FText::Format(LOCTEXT("UatProcessFailedNotification", "{TaskName} canceled!"), Arguments), NoLinkText, bExpireAndFadeout, ClearedSubText )
542 Объявляет — TArray<FAnalyticsEventAttribute> ParamArray;
543 Объявляет — const double TimeSec = FPlatformTime::Seconds() - Event.StartTime;
544 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("Time"), TimeSec))
545 Вызывает FEditorAnalytics::ReportEvent(Event.EventName + TEXT(".Canceled"), PlatformDisplayName.ToString(), Event.bProjectHasCode, ParamArray)
546 Если (Event.ResultCallback)
548   Вызывает Event.ResultCallback(TEXT("Canceled"), TimeSec)
550 Если (GShaderCompilingManager)
552   Вызывает GShaderCompilingManager->SetExternalJobs(0)
```

<a id="sym-1108873"></a>

## FUATHelperModule::HandleUatProcessCompleted

Source/Editor/UATHelper/UATHelperModule.cpp, строка 557 · function

```
void FUATHelperModule::HandleUatProcessCompleted(int32 ReturnCode,TWeakPtr<SNotificationItem> NotificationItemPtr,FText PlatformDisplayName,FText TaskName,EventData Event,FString ResultLocation)
```

AST · строки 557–638

```
559 Объявляет — FFormatNamedArguments Arguments;
560 Вызывает Arguments.Add(TEXT("Platform"), PlatformDisplayName)
561 Вызывает Arguments.Add(TEXT("TaskName"), TaskName)
562 Объявляет — const double TimeSec = FPlatformTime::Seconds() - Event.StartTime;
564 Если ( ReturnCode == 0 )
566   Если (!ResultLocation.IsEmpty())
568     Если (TSharedPtr<SNotificationItem> SharedNotificationItemPtr = NotificationItemPtr.Pin())
570       Вызывает SharedNotificationItemPtr->SetHyperlink(FSimpleDelegate::CreateStatic(&FUATHelperModule::HandleUatResultHyperlinkNavigate, ResultLocation), LOCTEXT("ShowOutputLocation", "Show in Explorer"))
575   Вызывает TGraphTask<FMainFrameActionsNotificationTask>::CreateTask().ConstructAndDispatchWhenReady( NotificationItemPtr, SNotificationItem::CS_Success, FText::Format(LOCTEXT("UatProcessSucceededNotification", "{TaskName} complete!"), Arguments) )
581   Объявляет — TArray<FAnalyticsEventAttribute> ParamArray;
582   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("Time"), TimeSec))
583   Вызывает FEditorAnalytics::ReportEvent(Event.EventName + TEXT(".Completed"), PlatformDisplayName.ToString(), Event.bProjectHasCode, ParamArray)
584   Если (Event.ResultCallback)
586     Вызывает Event.ResultCallback(TEXT("Completed"), TimeSec)
591 Иначе
593   Объявляет — const FText ResultsLinkText = FPackagingErrorHandler::GetHasAssetErrors() ? LOCTEXT("ShowResultsLogHyperlink", "Show Results Log") : FText();
594   Объявляет — const FText ClearedSubText;
595   Объявляет — const bool bExpireAndFadeout = false;
596   Вызывает TGraphTask<FMainFrameActionsNotificationTask>::CreateTask().ConstructAndDispatchWhenReady( NotificationItemPtr, SNotificationItem::CS_Fail, FText::Format(LOCTEXT("PackagerFailedNotification", "{TaskName} failed!"), Arguments), ResultsLinkText, bExpireAndFadeout, ClearedSubText )
605   Объявляет — TArray<FAnalyticsEventAttribute> ParamArray;
606   Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("Time"), TimeSec))
607   Вызывает FEditorAnalytics::ReportEvent(Event.EventName + TEXT(".Failed"), PlatformDisplayName.ToString(), Event.bProjectHasCode, ReturnCode, ParamArray)
608   Если (Event.ResultCallback)
610     Вызывает Event.ResultCallback(TEXT("Failed"), TimeSec)
614   Если ( TaskName.EqualTo(LOCTEXT("PackagingTaskName", "Packaging")) )
616     Вызывает FPackagingErrorHandler::SendPackagingErrorToMessageLog(ReturnCode)
620   Если ( FEditorAnalytics::ShouldElevateMessageThroughDialog(ReturnCode) )
622     Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateLambda([=] (){ FMessageDialog::Open(EAppMsgType::Ok, FText::FromString(FEditorAnalytics::TranslateErrorCode(ReturnCode))); }), GET_STATID(STAT_FUATHelperModule_HandleUatProcessCompleted_DialogMessage), nullptr, ENamedThreads::GameThread )
634 Если (GShaderCompilingManager)
636   Вызывает GShaderCompilingManager->SetExternalJobs(0)
```

<a id="sym-1108874"></a>

## FUATHelperModule::HandleUatProcessCompleted::__anon10c5e4f50202

Source/Editor/UATHelper/UATHelperModule.cpp, строка 623 · function

```
FUATHelperModule::HandleUatProcessCompleted::__anon10c5e4f50202()
```

Лямбда AST · строки 623–625

```
623 Захват лямбды — [=]
624 Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::FromString(FEditorAnalytics::TranslateErrorCode(ReturnCode)))
```

<a id="sym-1108875"></a>

## FUATHelperModule::GetVerbosityFromStructuredLogString

Source/Editor/UATHelper/UATHelperModule.cpp, строка 640 · function

```
ELogVerbosity::Type FUATHelperModule::GetVerbosityFromStructuredLogString(FStringView Level)
```

AST · строки 640–666

```
642 Если (Level == TEXT("Information"))
644   Возвращает ELogVerbosity::Log
646 Иначе
646   Если (Level == TEXT("Debug"))
648     Возвращает ELogVerbosity::Verbose
650   Иначе
650     Если (Level == TEXT("Warning"))
652       Возвращает ELogVerbosity::Warning
654     Иначе
654       Если (Level == TEXT("Error"))
656         Возвращает ELogVerbosity::Error
658       Иначе
658         Если (Level == TEXT("Critical"))
660           Возвращает ELogVerbosity::Error
662         Иначе
664           Возвращает ELogVerbosity::Log
```

<a id="sym-1108876"></a>

## FUATHelperModule::HandleUatProcessOutput

Source/Editor/UATHelper/UATHelperModule.cpp, строка 668 · function

```
void FUATHelperModule::HandleUatProcessOutput(FString Output,TWeakPtr<SNotificationItem> NotificationItemPtr,FText PlatformDisplayName,FText TaskName)
```

AST · строки 668–719

```
670 Если (Output.IsEmpty() || Output.Equals("\r"))
672   Завершает вызов без значения
675 Объявляет — ELogVerbosity::Type Verbosity = ELogVerbosity::Log;
676 Объявляет — FString Message = Output;
677 Объявляет — bool bStructuredMessage = false;
680 Объявляет — TSharedRef< TJsonReader<> > JsonReader = FJsonStringReader::Create(Output);
681 Объявляет — TSharedPtr<FJsonObject> JsonData;
682 Если (FJsonSerializer::Deserialize(JsonReader, JsonData))
684   Объявляет — TSharedPtr<FJsonValue> LevelField = JsonData->TryGetField(TEXT("level"));
685   Объявляет — TSharedPtr<FJsonValue> MessageField = JsonData->TryGetField(TEXT("message"));
687   Объявляет — FString LevelString;
688   Объявляет — FString MessageString;
690   Если (LevelField && LevelField->TryGetString(LevelString) && MessageField && MessageField->TryGetString(Message))
693     Записывает в Verbosity значение GetVerbosityFromStructuredLogString(LevelString)
694     Записывает в bStructuredMessage значение true
700 Объявляет — bool bDisplayLog = true;
701 Если (TaskName.EqualTo(LOCTEXT("PackagingTaskName", "Packaging")))
704   Записывает в bDisplayLog значение FPackagingErrorHandler::ProcessAndHandleCookMessageOutput(Output)
706 Если (bDisplayLog)
708   Вызывает FMsg::Logf(__FILE__, __LINE__, UATHelper.GetCategoryName(), Verbosity, TEXT("%s (%s): %s"), *TaskName.ToString(), *PlatformDisplayName.ToString(), *Message)
715 Если (!bStructuredMessage && (TaskName.EqualTo(LOCTEXT("PackagingTaskName", "Packaging")) || TaskName.EqualTo(LOCTEXT("CookingTaskName", "Cooking"))))
717   Вызывает FPackagingErrorHandler::ProcessAndHandleCookErrorOutput(Output)
```

<a id="sym-1108877"></a>

## FUATHelperModule::HandleUatLaunchFailed

Source/Editor/UATHelper/UATHelperModule.cpp, строка 721 · function

```
void FUATHelperModule::HandleUatLaunchFailed(TWeakPtr<SNotificationItem> NotificationItemPtr,FText PlatformDisplayName,FText TaskName,EventData Event)
```

AST · строки 721–738

```
723 Вызывает GEditor->PlayEditorSound(TEXT("/Engine/EditorSounds/Notifications/CompileFailed_Cue.CompileFailed_Cue"))
725 Вызывает TGraphTask<FMainFrameActionsNotificationTask>::CreateTask().ConstructAndDispatchWhenReady( NotificationItemPtr, SNotificationItem::CS_Fail, LOCTEXT("UatLaunchFailedNotification", "Failed to launch Unreal Automation Tool (UAT)!") )
731 Объявляет — TArray<FAnalyticsEventAttribute> ParamArray;
732 Вызывает ParamArray.Add(FAnalyticsEventAttribute(TEXT("Time"), 0.0))
733 Вызывает FEditorAnalytics::ReportEvent(Event.EventName + TEXT(".Failed"), PlatformDisplayName.ToString(), Event.bProjectHasCode, EAnalyticsErrorCodes::UATLaunchFailure, ParamArray)
734 Если (Event.ResultCallback)
736   Вызывает Event.ResultCallback(TEXT("FailedToStart"), 0.0f)
```

<a id="sym-1108878"></a>

## UK2Node_WidgetAnimationEvent::PostDuplicate

Source/Editor/UMGEditor/Classes/K2Node_WidgetAnimationEvent.h, строка 41 · prototype

```
void UK2Node_WidgetAnimationEvent::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110294)

<a id="sym-1108879"></a>

## UK2Node_WidgetAnimationEvent::GetNodeTitle

Source/Editor/UMGEditor/Classes/K2Node_WidgetAnimationEvent.h, строка 44 · prototype

```
FText UK2Node_WidgetAnimationEvent::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110296)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-1108880"></a>

## UK2Node_WidgetAnimationEvent::GetTooltipText

Source/Editor/UMGEditor/Classes/K2Node_WidgetAnimationEvent.h, строка 45 · prototype

```
FText UK2Node_WidgetAnimationEvent::GetTooltipText() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110297)

<a id="sym-1108881"></a>

## UK2Node_WidgetAnimationEvent::IsCompatibleWithGraph

Source/Editor/UMGEditor/Classes/K2Node_WidgetAnimationEvent.h, строка 46 · prototype

```
bool UK2Node_WidgetAnimationEvent::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110302)

<a id="sym-1108882"></a>

## UK2Node_WidgetAnimationEvent::IsActionFilteredOut

Source/Editor/UMGEditor/Classes/K2Node_WidgetAnimationEvent.h, строка 47 · prototype

```
bool UK2Node_WidgetAnimationEvent::IsActionFilteredOut(FBlueprintActionFilter const & Filter)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110303)

<a id="sym-1108883"></a>

## UK2Node_WidgetAnimationEvent::ValidateNodeDuringCompilation

Source/Editor/UMGEditor/Classes/K2Node_WidgetAnimationEvent.h, строка 51 · prototype

```
void UK2Node_WidgetAnimationEvent::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110298)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-1108884"></a>

## UK2Node_WidgetAnimationEvent::ShouldShowNodeProperties

Source/Editor/UMGEditor/Classes/K2Node_WidgetAnimationEvent.h, строка 52 · function

```
bool UK2Node_WidgetAnimationEvent::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-1108885"></a>

## UK2Node_WidgetAnimationEvent::GetDynamicBindingClass

Source/Editor/UMGEditor/Classes/K2Node_WidgetAnimationEvent.h, строка 53 · prototype

```
UClass * UK2Node_WidgetAnimationEvent::GetDynamicBindingClass() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110299)

<a id="sym-1108886"></a>

## UK2Node_WidgetAnimationEvent::RegisterDynamicBinding

Source/Editor/UMGEditor/Classes/K2Node_WidgetAnimationEvent.h, строка 54 · prototype

```
void UK2Node_WidgetAnimationEvent::RegisterDynamicBinding(UDynamicBlueprintBinding * BindingObject) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110300)

<a id="sym-1108887"></a>

## UK2Node_WidgetAnimationEvent::HandleVariableRenamed

Source/Editor/UMGEditor/Classes/K2Node_WidgetAnimationEvent.h, строка 55 · prototype

```
void UK2Node_WidgetAnimationEvent::HandleVariableRenamed(UBlueprint * InBlueprint,UClass * InVariableClass,UEdGraph * InGraph,const FName & InOldVarName,const FName & InNewVarName)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110301)

<a id="sym-1108888"></a>

## UK2Node_WidgetAnimationEvent::GetMenuActions

Source/Editor/UMGEditor/Classes/K2Node_WidgetAnimationEvent.h, строка 56 · prototype

```
void UK2Node_WidgetAnimationEvent::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110304)

<a id="sym-1108889"></a>

## UK2Node_WidgetAnimationEvent::GetMenuCategory

Source/Editor/UMGEditor/Classes/K2Node_WidgetAnimationEvent.h, строка 57 · prototype

```
FText UK2Node_WidgetAnimationEvent::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110307)

<a id="sym-1108890"></a>

## UK2Node_WidgetAnimationEvent::GetSignature

Source/Editor/UMGEditor/Classes/K2Node_WidgetAnimationEvent.h, строка 58 · prototype

```
FBlueprintNodeSignature UK2Node_WidgetAnimationEvent::GetSignature() const
```

[Разбор связанной реализации](symbols-1111.md#sym-1110308)

<a id="sym-1108891"></a>

## UK2Node_WidgetAnimationEvent::MarkDirty

Source/Editor/UMGEditor/Classes/K2Node_WidgetAnimationEvent.h, строка 61 · prototype

```
void UK2Node_WidgetAnimationEvent::MarkDirty()
```

[Разбор связанной реализации](symbols-1111.md#sym-1110295)

<a id="sym-1108892"></a>

## UK2Node_WidgetAnimationEvent::Initialize

Source/Editor/UMGEditor/Classes/K2Node_WidgetAnimationEvent.h, строка 64 · prototype

```
void UK2Node_WidgetAnimationEvent::Initialize(const UWidgetBlueprint * InSourceBlueprint,UWidgetAnimation * InAnimation,EWidgetAnimationEvent InAction)
```

[Разбор связанной реализации](symbols-1111.md#sym-1110293)

<a id="sym-1108893"></a>

## UWidgetBlueprintFactory::ConfigureProperties

Source/Editor/UMGEditor/Classes/WidgetBlueprintFactory.h, строка 26 · prototype

```
bool UWidgetBlueprintFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-1112.md#sym-1111297)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-1108894"></a>

## UWidgetBlueprintFactory::ShouldShowInNewMenu

Source/Editor/UMGEditor/Classes/WidgetBlueprintFactory.h, строка 27 · prototype

```
bool UWidgetBlueprintFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111298)

<a id="sym-1108895"></a>

## UWidgetBlueprintFactory::FactoryCreateNew

Source/Editor/UMGEditor/Classes/WidgetBlueprintFactory.h, строка 28 · prototype

```
UObject * UWidgetBlueprintFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111299)

<a id="sym-1108896"></a>

## UWidgetBlueprintFactory::FactoryCreateNew

Source/Editor/UMGEditor/Classes/WidgetBlueprintFactory.h, строка 29 · prototype

```
UObject * UWidgetBlueprintFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-1112.md#sym-1111300)

<a id="sym-1108897"></a>

## UWidgetGraphSchema::BackwardCompatibilityNodeConversion

Source/Editor/UMGEditor/Classes/WidgetGraphSchema.h, строка 19 · prototype

```
void UWidgetGraphSchema::BackwardCompatibilityNodeConversion(UEdGraph * Graph,bool bOnlySafeChanges) const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111350)

<a id="sym-1108898"></a>

## UWidgetGraphSchema::ConvertAnimationEventNodes

Source/Editor/UMGEditor/Classes/WidgetGraphSchema.h, строка 22 · prototype

```
void UWidgetGraphSchema::ConvertAnimationEventNodes(UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111351)

<a id="sym-1108899"></a>

## UWidgetGraphSchema::ConvertAddAnimationDelegate

Source/Editor/UMGEditor/Classes/WidgetGraphSchema.h, строка 24 · prototype

```
void UWidgetGraphSchema::ConvertAddAnimationDelegate(UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111352)

<a id="sym-1108900"></a>

## UWidgetGraphSchema::ConvertRemoveAnimationDelegate

Source/Editor/UMGEditor/Classes/WidgetGraphSchema.h, строка 25 · prototype

```
void UWidgetGraphSchema::ConvertRemoveAnimationDelegate(UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111353)

<a id="sym-1108901"></a>

## UWidgetGraphSchema::ConvertClearAnimationDelegate

Source/Editor/UMGEditor/Classes/WidgetGraphSchema.h, строка 26 · prototype

```
void UWidgetGraphSchema::ConvertClearAnimationDelegate(UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111354)

<a id="sym-1108902"></a>

## UWidgetGraphSchema::ReplaceAnimationFunctionAndAllocateDefaultPins

Source/Editor/UMGEditor/Classes/WidgetGraphSchema.h, строка 28 · prototype

```
void UWidgetGraphSchema::ReplaceAnimationFunctionAndAllocateDefaultPins(UEdGraph * Graph,UK2Node * OldNode,UK2Node_CallFunction * NewFunctionNode) const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111355)

<a id="sym-1108903"></a>

## UWidgetGraphSchema::FixDefaultToSelfForAnimation

Source/Editor/UMGEditor/Classes/WidgetGraphSchema.h, строка 30 · prototype

```
void UWidgetGraphSchema::FixDefaultToSelfForAnimation(UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-1112.md#sym-1111356)

<a id="sym-1108904"></a>

## UWidgetPaletteFavorites::UWidgetPaletteFavorites

Source/Editor/UMGEditor/Classes/WidgetPaletteFavorites.cpp, строка 9 · function

```
UWidgetPaletteFavorites::UWidgetPaletteFavorites(FObjectInitializer const & ObjectInitializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-1108905"></a>

## UWidgetPaletteFavorites::Add

Source/Editor/UMGEditor/Classes/WidgetPaletteFavorites.cpp, строка 14 · function

```
void UWidgetPaletteFavorites::Add(const FString & InWidgetTemplateName)
```

AST · строки 14–21

```
16 Вызывает Favorites.AddUnique(InWidgetTemplateName)
18 Вызывает SaveConfig()
20 Вызывает OnFavoritesUpdated.Broadcast()
```

<a id="sym-1108906"></a>

## UWidgetPaletteFavorites::Remove

Source/Editor/UMGEditor/Classes/WidgetPaletteFavorites.cpp, строка 23 · function

```
void UWidgetPaletteFavorites::Remove(const FString & InWidgetTemplateName)
```

AST · строки 23–30

```
25 Вызывает Favorites.RemoveSingle(InWidgetTemplateName)
27 Вызывает SaveConfig()
29 Вызывает OnFavoritesUpdated.Broadcast()
```

<a id="sym-1108907"></a>

## UWidgetPaletteFavorites::Add

Source/Editor/UMGEditor/Classes/WidgetPaletteFavorites.h, строка 21 · prototype

```
UE_API void UWidgetPaletteFavorites::Add(const FString & InWidgetTemplateName)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108905)

<a id="sym-1108908"></a>

## UWidgetPaletteFavorites::Remove

Source/Editor/UMGEditor/Classes/WidgetPaletteFavorites.h, строка 22 · prototype

```
UE_API void UWidgetPaletteFavorites::Remove(const FString & InWidgetTemplateName)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108906)

<a id="sym-1108909"></a>

## UWidgetPaletteFavorites::GetFavorites

Source/Editor/UMGEditor/Classes/WidgetPaletteFavorites.h, строка 24 · function

```
TArray<FString> UWidgetPaletteFavorites::GetFavorites() const
```

AST · строки 24–24

```
24 Возвращает Favorites
```

<a id="sym-1108910"></a>

## UWidgetPaletteFavorites::DECLARE_MULTICAST_DELEGATE

Source/Editor/UMGEditor/Classes/WidgetPaletteFavorites.h, строка 26 · prototype

```
UWidgetPaletteFavorites::DECLARE_MULTICAST_DELEGATE(FOnFavoritesUpdated)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFavoritesUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1108911"></a>

## FMarginTrackEditor::CreateTrackEditor

Source/Editor/UMGEditor/Private/Animation/MarginTrackEditor.cpp, строка 26 · function

```
TSharedRef<ISequencerTrackEditor> FMarginTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 26–29

```
28 Возвращает MakeShareable( new FMarginTrackEditor( InSequencer ) )
```

<a id="sym-1108912"></a>

## FMarginTrackEditor::GetDisplayName

Source/Editor/UMGEditor/Private/Animation/MarginTrackEditor.cpp, строка 31 · function

```
FText FMarginTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MarginTrackEditor_DisplayName", "Margin". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает LOCTEXT("MarginTrackEditor_DisplayName", "Margin")
```

<a id="sym-1108913"></a>

## FMarginTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/UMGEditor/Private/Animation/MarginTrackEditor.cpp, строка 36 · function

```
void FMarginTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

AST · строки 36–52

```
38 Объявляет — FPropertyPath StructPath = PropertyChangedParams.StructPathToKey;
39 Объявляет — FName ChannelName = StructPath.GetNumProperties() != 0 ? StructPath.GetLeafMostProperty().Property->GetFName() : NAME_None;
41 Объявляет — FMargin Margin = PropertyChangedParams.GetPropertyValue<FMargin>();
43 Объявляет — const bool bKeyLeft = ChannelName == NAME_None || ChannelName == LeftName;
44 Объявляет — const bool bKeyTop = ChannelName == NAME_None || ChannelName == TopName;
45 Объявляет — const bool bKeyRight = ChannelName == NAME_None || ChannelName == RightName;
46 Объявляет — const bool bKeyBottom = ChannelName == NAME_None || ChannelName == BottomName;
48 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneFloatChannel>(0, Margin.Left, bKeyLeft))
49 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneFloatChannel>(1, Margin.Top, bKeyTop))
50 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneFloatChannel>(2, Margin.Right, bKeyRight))
51 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneFloatChannel>(3, Margin.Bottom, bKeyBottom))
```

<a id="sym-1108914"></a>

## FMarginTrackEditor::FMarginTrackEditor

Source/Editor/UMGEditor/Private/Animation/MarginTrackEditor.h, строка 33 · function

```
FMarginTrackEditor::FMarginTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 33–36

```
34 Инициализирует — : FPropertyTrackEditor( InSequencer, GetAnimatedPropertyTypes() )
35 Пустое тело функции.
```

<a id="sym-1108915"></a>

## FMarginTrackEditor::GetAnimatedPropertyTypes

Source/Editor/UMGEditor/Private/Animation/MarginTrackEditor.h, строка 41 · function

```
TArray<FAnimatedPropertyKey,TInlineAllocator<1>> FMarginTrackEditor::GetAnimatedPropertyTypes()
```

AST · строки 41–44

```
43 Возвращает TArray<FAnimatedPropertyKey, TInlineAllocator<1>>({ FAnimatedPropertyKey::FromStructType("Margin") })
```

<a id="sym-1108916"></a>

## FMarginTrackEditor::CreateTrackEditor

Source/Editor/UMGEditor/Private/Animation/MarginTrackEditor.h, строка 54 · prototype

```
TSharedRef<ISequencerTrackEditor> FMarginTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108911)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer 

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-1108917"></a>

## FMarginTrackEditor::GetDisplayName

Source/Editor/UMGEditor/Private/Animation/MarginTrackEditor.h, строка 59 · prototype

```
FText FMarginTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108912)

Комментарий исходника

```
~ FPropertyTrackEditor Interface
```

<a id="sym-1108918"></a>

## FMarginTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/UMGEditor/Private/Animation/MarginTrackEditor.h, строка 60 · prototype

```
void FMarginTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108913)

<a id="sym-1108919"></a>

## FMovieSceneSequenceEditor_WidgetAnimation::CanCreateEvents

Source/Editor/UMGEditor/Private/Animation/MovieSceneSequenceEditor_WidgetAnimation.h, строка 16 · function

```
bool FMovieSceneSequenceEditor_WidgetAnimation::CanCreateEvents(UMovieSceneSequence * InSequence) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–19

```
18 Возвращает true
```

<a id="sym-1108920"></a>

## FMovieSceneSequenceEditor_WidgetAnimation::CanCreateDirectorBlueprint

Source/Editor/UMGEditor/Private/Animation/MovieSceneSequenceEditor_WidgetAnimation.h, строка 21 · function

```
bool FMovieSceneSequenceEditor_WidgetAnimation::CanCreateDirectorBlueprint(UMovieSceneSequence * Sequence) const
```

AST · строки 21–35

```
23 Ветка препроцессора — #if WITH_EDITOR
24   Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
25   Объявляет — const TSharedPtr<IClassViewerFilter>& GlobalClassFilter = ClassViewerModule.GetGlobalClassViewerFilter();
26   Объявляет — TSharedRef<FClassViewerFilterFuncs> ClassFilterFuncs = ClassViewerModule.CreateFilterFuncs();
27   Объявляет — FClassViewerInitializationOptions ClassViewerOptions = {};
29   Если (GlobalClassFilter.IsValid())
31     Возвращает GlobalClassFilter->IsClassAllowed(ClassViewerOptions, UBlueprint::StaticClass(), ClassFilterFuncs)
34 Возвращает true
```

<a id="sym-1108921"></a>

## FMovieSceneSequenceEditor_WidgetAnimation::GetBlueprintForSequence

Source/Editor/UMGEditor/Private/Animation/MovieSceneSequenceEditor_WidgetAnimation.h, строка 37 · function

```
UBlueprint * FMovieSceneSequenceEditor_WidgetAnimation::GetBlueprintForSequence(UMovieSceneSequence * InSequence) const
```

AST · строки 37–40

```
39 Возвращает InSequence->GetTypedOuter<UBlueprint>()
```

<a id="sym-1108922"></a>

## F2DTransformSection::BuildSectionContextMenu

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformSection.cpp, строка 29 · function

```
void F2DTransformSection::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & InObjectBinding)
```

AST · строки 29–137

```
31 Объявляет — UMovieScene2DTransformSection* TransformSection = CastChecked<UMovieScene2DTransformSection>(WeakSection.Get());
32 Объявляет — TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin();
34 Объявляет — auto MakeUIAction = [=](EMovieScene2DTransformChannel ChannelsToToggle) { return FUIAction( FExecuteAction::CreateLambda([=] { FScopedTransaction Transaction(LOCTEXT("SetActiveChannelsTransaction", "Set Active Channels")); TransformSection->Modify(); EMovieScene2DTransformChannel Channels = TransformSection->GetMask().GetChannels(); if (EnumHasAllFlags(Channels, ChannelsToToggle) || (Channels & ChannelsToToggle) == EMovieScene2DTransformChannel::None) { TransformSection->SetMask(TransformSection->GetMask().GetChannels() ^ ChannelsToToggle); } else { TransformSection->SetMask(TransformSection->GetMask().GetChannels() | ChannelsToToggle); } // Restore pre-animated state for the bound objects so that inactive channels will return to their default values. for (TWeakObjectPtr<> WeakObject : SequencerPtr->FindBoundObjects(InObjectBinding, SequencerPtr->GetFocusedTemplateID())) { if (UObject* Object = WeakObject.Get()) { SequencerPtr->RestorePreAnimatedState(); } } SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged); } ), FCanExecuteAction(), FGetActionCheckState::CreateLambda([=] { EMovieScene2DTransformChannel Channels = TransformSection->GetMask().GetChannels(); if (EnumHasAllFlags(Channels, ChannelsToToggle)) { return ECheckBoxState::Checked; } else if (EnumHasAnyFlags(Channels, ChannelsToToggle)) { return ECheckBoxState::Undetermined; } return ECheckBoxState::Unchecked; }) ); };
81 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("TransformChannelsText", "Active Channels"))
83 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AllTranslation", "Translation"), LOCTEXT("AllTranslation_ToolTip", "Causes this section to affect the translation of the transform"), FNewMenuDelegate::CreateLambda([=](FMenuBuilder& SubMenuBuilder){ SubMenuBuilder.AddMenuEntry( LOCTEXT("TranslationX", "X"), LOCTEXT("TranslationX_ToolTip", "Causes this section to affect the X channel of the transform's translation"), FSlateIcon(), MakeUIAction(EMovieScene2DTransformChannel::TranslationX), NAME_None, EUserInterfaceActionType::ToggleButton); SubMenuBuilder.AddMenuEntry( LOCTEXT("TranslationY", "Y"), LOCTEXT("TranslationY_ToolTip", "Causes this section to affect the Y channel of the transform's translation"), FSlateIcon(), MakeUIAction(EMovieScene2DTransformChannel::TranslationY), NAME_None, EUserInterfaceActionType::ToggleButton); }), MakeUIAction(EMovieScene2DTransformChannel::Translation), NAME_None, EUserInterfaceActionType::ToggleButton)
97 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AllRotation", "Rotation"), LOCTEXT("AllRotation_ToolTip", "Causes this section to affect the rotation of the transform"), FNewMenuDelegate::CreateLambda([=](FMenuBuilder& SubMenuBuilder){ SubMenuBuilder.AddMenuEntry( LOCTEXT("Angle", "Angle"), LOCTEXT("Angle_ToolTip", "Causes this section to affect the transform's rotation"), FSlateIcon(), MakeUIAction(EMovieScene2DTransformChannel::Rotation), NAME_None, EUserInterfaceActionType::ToggleButton); }), MakeUIAction(EMovieScene2DTransformChannel::Rotation), NAME_None, EUserInterfaceActionType::ToggleButton)
108 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AllScale", "Scale"), LOCTEXT("AllScale_ToolTip", "Causes this section to affect the scale of the transform"), FNewMenuDelegate::CreateLambda([=](FMenuBuilder& SubMenuBuilder){ SubMenuBuilder.AddMenuEntry( LOCTEXT("ScaleX", "X"), LOCTEXT("ScaleX_ToolTip", "Causes this section to affect the X channel of the transform's scale"), FSlateIcon(), MakeUIAction(EMovieScene2DTransformChannel::ScaleX), NAME_None, EUserInterfaceActionType::ToggleButton); SubMenuBuilder.AddMenuEntry( LOCTEXT("ScaleY", "Y"), LOCTEXT("ScaleY_ToolTip", "Causes this section to affect the Y channel of the transform's scale"), FSlateIcon(), MakeUIAction(EMovieScene2DTransformChannel::ScaleY), NAME_None, EUserInterfaceActionType::ToggleButton); }), MakeUIAction(EMovieScene2DTransformChannel::Scale), NAME_None, EUserInterfaceActionType::ToggleButton)
122 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("AllShear", "Shear"), LOCTEXT("AllShear_ToolTip", "Causes this section to affect the shear of the transform"), FNewMenuDelegate::CreateLambda([=](FMenuBuilder& SubMenuBuilder){ SubMenuBuilder.AddMenuEntry( LOCTEXT("ShearX", "X"), LOCTEXT("ShearX_ToolTip", "Causes this section to affect the X channel of the transform's shear"), FSlateIcon(), MakeUIAction(EMovieScene2DTransformChannel::ShearX), NAME_None, EUserInterfaceActionType::ToggleButton); SubMenuBuilder.AddMenuEntry( LOCTEXT("ShearY", "Y"), LOCTEXT("ShearY_ToolTip", "Causes this section to affect the Y channel of the transform's shear"), FSlateIcon(), MakeUIAction(EMovieScene2DTransformChannel::ShearY), NAME_None, EUserInterfaceActionType::ToggleButton); }), MakeUIAction(EMovieScene2DTransformChannel::Shear), NAME_None, EUserInterfaceActionType::ToggleButton)
136 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1108923"></a>

## F2DTransformSection::BuildSectionContextMenu::__anonb48cdc160102

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformSection.cpp, строка 35 · function

```
F2DTransformSection::BuildSectionContextMenu::__anonb48cdc160102(EMovieScene2DTransformChannel ChannelsToToggle)
```

Лямбда AST · строки 35–79

```
34 Захват лямбды — [=]
36 Возвращает FUIAction( FExecuteAction::CreateLambda([=] { FScopedTransaction Transaction(LOCTEXT("SetActiveChannelsTransaction", "Set Active Channels")); TransformSection->Modify(); EMovieScene2DTransformChannel Channels = TransformSection->GetMask().GetChannels(); if (EnumHasAllFlags(Channels, ChannelsToToggle) || (Channels & ChannelsToToggle) == EMovieScene2DTransformChannel::None) { TransformSection->SetMask(TransformSection->GetMask().GetChannels() ^ ChannelsToToggle); } else { TransformSection->SetMask(TransformSection->GetMask().GetChannels() | ChannelsToToggle); } // Restore pre-animated state for the bound objects so that inactive channels will return to their default values. for (TWeakObjectPtr<> WeakObject : SequencerPtr->FindBoundObjects(InObjectBinding, SequencerPtr->GetFocusedTemplateID())) { if (UObject* Object = WeakObject.Get()) { SequencerPtr->RestorePreAnimatedState(); } } SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged); } ), FCanExecuteAction(), FGetActionCheckState::CreateLambda([=] { EMovieScene2DTransformChannel Channels = TransformSection->GetMask().GetChannels(); if (EnumHasAllFlags(Channels, ChannelsToToggle)) { return ECheckBoxState::Checked; } else if (EnumHasAnyFlags(Channels, ChannelsToToggle)) { return ECheckBoxState::Undetermined; } return ECheckBoxState::Unchecked; }) )
```

<a id="sym-1108924"></a>

## F2DTransformSection::BuildSectionContextMenu::__anonb48cdc160102::__anonb48cdc160202

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformSection.cpp, строка 38 · function

```
F2DTransformSection::BuildSectionContextMenu::__anonb48cdc160102::__anonb48cdc160202
```

Лямбда AST · строки 38–62

```
37 Захват лямбды — [=]
39 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetActiveChannelsTransaction", "Set Active Channels"));
40 Вызывает TransformSection->Modify()
41 Объявляет — EMovieScene2DTransformChannel Channels = TransformSection->GetMask().GetChannels();
43 Если (EnumHasAllFlags(Channels, ChannelsToToggle) || (Channels & ChannelsToToggle) == EMovieScene2DTransformChannel::None)
45   Вызывает TransformSection->SetMask(TransformSection->GetMask().GetChannels() ^ ChannelsToToggle)
47 Иначе
49   Вызывает TransformSection->SetMask(TransformSection->GetMask().GetChannels() | ChannelsToToggle)
53 Перебор — for (TWeakObjectPtr<> WeakObject : SequencerPtr->FindBoundObjects(InObjectBinding, SequencerPtr->GetFocusedTemplateID()))
55   Если (UObject* Object = WeakObject.Get())
57     Вызывает SequencerPtr->RestorePreAnimatedState()
61 Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
```

<a id="sym-1108925"></a>

## F2DTransformSection::BuildSectionContextMenu::__anonb48cdc160102::__anonb48cdc160302

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformSection.cpp, строка 66 · function

```
F2DTransformSection::BuildSectionContextMenu::__anonb48cdc160102::__anonb48cdc160302
```

Лямбда AST · строки 66–77

```
65 Захват лямбды — [=]
67 Объявляет — EMovieScene2DTransformChannel Channels = TransformSection->GetMask().GetChannels();
68 Если (EnumHasAllFlags(Channels, ChannelsToToggle))
70   Возвращает ECheckBoxState::Checked
72 Иначе
72   Если (EnumHasAnyFlags(Channels, ChannelsToToggle))
74     Возвращает ECheckBoxState::Undetermined
76 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1108926"></a>

## F2DTransformSection::BuildSectionContextMenu::__anonb48cdc160402

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformSection.cpp, строка 85 · function

```
F2DTransformSection::BuildSectionContextMenu::__anonb48cdc160402(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 85–92

```
85 Захват лямбды — [=]
86 Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("TranslationX", "X"), LOCTEXT("TranslationX_ToolTip", "Causes this section to affect the X channel of the transform's translation"), FSlateIcon(), MakeUIAction(EMovieScene2DTransformChannel::TranslationX), NAME_None, EUserInterfaceActionType::ToggleButton)
89 Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("TranslationY", "Y"), LOCTEXT("TranslationY_ToolTip", "Causes this section to affect the Y channel of the transform's translation"), FSlateIcon(), MakeUIAction(EMovieScene2DTransformChannel::TranslationY), NAME_None, EUserInterfaceActionType::ToggleButton)
```

<a id="sym-1108927"></a>

## F2DTransformSection::BuildSectionContextMenu::__anonb48cdc160502

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformSection.cpp, строка 99 · function

```
F2DTransformSection::BuildSectionContextMenu::__anonb48cdc160502(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 99–103

```
99 Захват лямбды — [=]
100 Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("Angle", "Angle"), LOCTEXT("Angle_ToolTip", "Causes this section to affect the transform's rotation"), FSlateIcon(), MakeUIAction(EMovieScene2DTransformChannel::Rotation), NAME_None, EUserInterfaceActionType::ToggleButton)
```

<a id="sym-1108928"></a>

## F2DTransformSection::BuildSectionContextMenu::__anonb48cdc160602

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformSection.cpp, строка 110 · function

```
F2DTransformSection::BuildSectionContextMenu::__anonb48cdc160602(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 110–117

```
110 Захват лямбды — [=]
111 Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("ScaleX", "X"), LOCTEXT("ScaleX_ToolTip", "Causes this section to affect the X channel of the transform's scale"), FSlateIcon(), MakeUIAction(EMovieScene2DTransformChannel::ScaleX), NAME_None, EUserInterfaceActionType::ToggleButton)
114 Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("ScaleY", "Y"), LOCTEXT("ScaleY_ToolTip", "Causes this section to affect the Y channel of the transform's scale"), FSlateIcon(), MakeUIAction(EMovieScene2DTransformChannel::ScaleY), NAME_None, EUserInterfaceActionType::ToggleButton)
```

<a id="sym-1108929"></a>

## F2DTransformSection::BuildSectionContextMenu::__anonb48cdc160702

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformSection.cpp, строка 124 · function

```
F2DTransformSection::BuildSectionContextMenu::__anonb48cdc160702(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 124–131

```
124 Захват лямбды — [=]
125 Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("ShearX", "X"), LOCTEXT("ShearX_ToolTip", "Causes this section to affect the X channel of the transform's shear"), FSlateIcon(), MakeUIAction(EMovieScene2DTransformChannel::ShearX), NAME_None, EUserInterfaceActionType::ToggleButton)
128 Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("ShearY", "Y"), LOCTEXT("ShearY_ToolTip", "Causes this section to affect the Y channel of the transform's shear"), FSlateIcon(), MakeUIAction(EMovieScene2DTransformChannel::ShearY), NAME_None, EUserInterfaceActionType::ToggleButton)
```

<a id="sym-1108930"></a>

## F2DTransformSection::RequestDeleteCategory

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformSection.cpp, строка 139 · function

```
bool F2DTransformSection::RequestDeleteCategory(const TArray<FName> & CategoryNamePaths)
```

AST · строки 139–162

```
141 Объявляет — UMovieScene2DTransformSection* TransformSection = CastChecked<UMovieScene2DTransformSection>(WeakSection.Get());
142 Объявляет — TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin();
144 Объявляет — const FScopedTransaction Transaction( LOCTEXT( "DeleteTransformCategory", "Delete transform category" ) );
146 Если (TransformSection->TryModify())
148   Объявляет — FName CategoryName = CategoryNamePaths[CategoryNamePaths.Num()-1];
150   Объявляет — EMovieScene2DTransformChannel Channel = TransformSection->GetMask().GetChannels();
151   Объявляет — EMovieScene2DTransformChannel ChannelToRemove = TransformSection->GetMaskByName(CategoryName).GetChannels();
153   Обновляет Channel операцией &= с ~ChannelToRemove
155   Вызывает TransformSection->SetMask(Channel)
157   Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
158   Возвращает true
161 Возвращает false
```

<a id="sym-1108931"></a>

## F2DTransformSection::RequestDeleteKeyArea

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformSection.cpp, строка 164 · function

```
bool F2DTransformSection::RequestDeleteKeyArea(const TArray<FName> & KeyAreaNamePaths)
```

AST · строки 164–188

```
166 Объявляет — UMovieScene2DTransformSection* TransformSection = CastChecked<UMovieScene2DTransformSection>(WeakSection.Get());
167 Объявляет — TSharedPtr<ISequencer> SequencerPtr = WeakSequencer.Pin();
169 Объявляет — const FScopedTransaction Transaction( LOCTEXT( "DeleteTransformChannel", "Delete transform channel" ) );
171 Если (TransformSection->TryModify())
174   Объявляет — FName KeyAreaName = KeyAreaNamePaths[KeyAreaNamePaths.Num()-1];
176   Объявляет — EMovieScene2DTransformChannel Channel = TransformSection->GetMask().GetChannels();
177   Объявляет — EMovieScene2DTransformChannel ChannelToRemove = TransformSection->GetMaskByName(KeyAreaName).GetChannels();
179   Обновляет Channel операцией &= с ~ChannelToRemove
181   Вызывает TransformSection->SetMask(Channel)
183   Вызывает SequencerPtr->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemsChanged)
184   Возвращает true
187 Возвращает true
```

<a id="sym-1108932"></a>

## F2DTransformSection::F2DTransformSection

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformSection.h, строка 28 · function

```
F2DTransformSection::F2DTransformSection(UMovieSceneSection & InSection,TWeakPtr<ISequencer> InSequencer)
```

AST · строки 28–31

```
29 Инициализирует — : FSequencerSection(InSection), WeakSequencer(InSequencer)
30 Пустое тело функции.
```

<a id="sym-1108933"></a>

## F2DTransformSection::BuildSectionContextMenu

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformSection.h, строка 35 · prototype

```
void F2DTransformSection::BuildSectionContextMenu(FMenuBuilder & MenuBuilder,const FGuid & InObjectBinding)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108922)

<a id="sym-1108934"></a>

## F2DTransformSection::RequestDeleteCategory

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformSection.h, строка 39 · prototype

```
bool F2DTransformSection::RequestDeleteCategory(const TArray<FName> & CategoryNamePath)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108930)

<a id="sym-1108935"></a>

## F2DTransformSection::RequestDeleteKeyArea

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformSection.h, строка 40 · prototype

```
bool F2DTransformSection::RequestDeleteKeyArea(const TArray<FName> & KeyAreaNamePath)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108931)

<a id="sym-1108936"></a>

## F2DTransformTrackEditor::CreateTrackEditor

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformTrackEditor.cpp, строка 51 · function

```
TSharedRef<ISequencerTrackEditor> F2DTransformTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 51–54

```
53 Возвращает MakeShareable( new F2DTransformTrackEditor( InSequencer ) )
```

<a id="sym-1108937"></a>

## F2DTransformTrackEditor::GetDisplayName

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformTrackEditor.cpp, строка 56 · function

```
FText F2DTransformTrackEditor::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "2DTransformTrackEditor_DisplayName", "2D Transform". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает LOCTEXT("2DTransformTrackEditor_DisplayName", "2D Transform")
```

<a id="sym-1108938"></a>

## F2DTransformTrackEditor::MakeSectionInterface

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformTrackEditor.cpp, строка 61 · function

```
TSharedRef<ISequencerSection> F2DTransformTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

AST · строки 61–65

```
63 Вызывает check(SupportsType(SectionObject.GetOuter()->GetClass()))
64 Возвращает MakeShared<F2DTransformSection>(SectionObject, GetSequencer())
```

<a id="sym-1108939"></a>

## F2DTransformTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformTrackEditor.cpp, строка 67 · function

```
void F2DTransformTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

AST · строки 67–140

```
69 Объявляет — FPropertyPath StructPath = PropertyChangedParams.StructPathToKey;
71 Объявляет — bool bKeyTranslationX = false;
72 Объявляет — bool bKeyTranslationY = false;
73 Объявляет — bool bKeyAngle = false;
74 Объявляет — bool bKeyScaleX = false;
75 Объявляет — bool bKeyScaleY = false;
76 Объявляет — bool bKeyShearX = false;
77 Объявляет — bool bKeyShearY = false;
79 Если (StructPath.GetNumProperties() == 0)
81   Записывает в bKeyTranslationX значение bKeyTranslationY = bKeyAngle = bKeyScaleX = bKeyScaleY = bKeyShearX = bKeyShearY = true
83 Иначе
85   Если (StructPath.GetRootProperty().Property->GetFName() == TranslationName)
87     Если (StructPath.GetLeafMostProperty() != StructPath.GetRootProperty())
89       Записывает в bKeyTranslationX значение StructPath.GetLeafMostProperty().Property->GetFName() == ChannelXName
90       Записывает в bKeyTranslationY значение StructPath.GetLeafMostProperty().Property->GetFName() == ChannelYName
92     Иначе
94       Записывает в bKeyTranslationX значение bKeyTranslationY = true
98   Если (StructPath.GetRootProperty().Property->GetFName() == AngleName)
100     Записывает в bKeyAngle значение true
103   Если (StructPath.GetRootProperty().Property->GetFName() == ScaleName)
105     Если (StructPath.GetLeafMostProperty() != StructPath.GetRootProperty())
107       Записывает в bKeyScaleX значение StructPath.GetLeafMostProperty().Property->GetFName() == ChannelXName
108       Записывает в bKeyScaleY значение StructPath.GetLeafMostProperty().Property->GetFName() == ChannelYName
110     Иначе
112       Записывает в bKeyScaleX значение bKeyScaleY = true
116   Если (StructPath.GetRootProperty().Property->GetFName() == ShearName)
118     Если (StructPath.GetLeafMostProperty() != StructPath.GetRootProperty())
120       Записывает в bKeyShearX значение StructPath.GetLeafMostProperty().Property->GetFName() == ChannelXName
121       Записывает в bKeyShearY значение StructPath.GetLeafMostProperty().Property->GetFName() == ChannelYName
123     Иначе
125       Записывает в bKeyShearX значение bKeyShearY = true
130 Объявляет — FWidgetTransform CurrentTransform = PropertyChangedParams.GetPropertyValue<FWidgetTransform>();
131 Объявляет — FWidgetTransform RecomposedTransform = RecomposeTransform(CurrentTransform, PropertyChangedParams.ObjectsThatChanged[0], SectionToKey);
133 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneFloatChannel, float>(0, RecomposedTransform.Translation.X, bKeyTranslationX))
134 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneFloatChannel, float>(1, RecomposedTransform.Translation.Y, bKeyTranslationY))
135 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneFloatChannel>(2, RecomposedTransform.Angle, bKeyAngle))
136 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneFloatChannel, float>(3, RecomposedTransform.Scale.X, bKeyScaleX))
137 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneFloatChannel, float>(4, RecomposedTransform.Scale.Y, bKeyScaleY))
138 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneFloatChannel, float>(5, RecomposedTransform.Shear.X, bKeyShearX))
139 Вызывает OutGeneratedKeys.Add(FMovieSceneChannelValueSetter::Create<FMovieSceneFloatChannel, float>(6, RecomposedTransform.Shear.Y, bKeyShearY))
```

<a id="sym-1108940"></a>

## F2DTransformTrackEditor::RecomposeTransform

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformTrackEditor.cpp, строка 142 · function

```
FWidgetTransform F2DTransformTrackEditor::RecomposeTransform(const FWidgetTransform & InTransform,UObject * AnimatedObject,UMovieSceneSection * Section)
```

AST · строки 142–165

```
144 Объявляет — using namespace UE::MovieScene;
146 Объявляет — const FMovieSceneRootEvaluationTemplateInstance& EvaluationTemplate = GetSequencer()->GetEvaluationTemplate();
148 Объявляет — UMovieSceneEntitySystemLinker* EntityLinker = EvaluationTemplate.GetEntitySystemLinker();
149 Объявляет — FMovieSceneEntityID EntityID = EvaluationTemplate.FindEntityFromOwner(Section, 0, GetSequencer()->GetFocusedTemplateID());
151 Если (EntityLinker && EntityID)
153   Объявляет — UMovieScenePropertyInstantiatorSystem* System = EntityLinker->FindSystem<UMovieScenePropertyInstantiatorSystem>();
154   Если (System)
156     Объявляет — FDecompositionQuery Query;
157     Записывает в Query.Entities значение MakeArrayView(&EntityID, 1)
158     Записывает в Query.Object значение AnimatedObject
160     Возвращает System->RecomposeBlend(FMovieSceneUMGComponentTypes::Get()->WidgetTransform, Query, InTransform).Values[0]
164 Возвращает InTransform
```

<a id="sym-1108941"></a>

## F2DTransformTrackEditor::ProcessKeyOperation

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformTrackEditor.cpp, строка 167 · function

```
void F2DTransformTrackEditor::ProcessKeyOperation(FFrameNumber InKeyTime,const UE::Sequencer::FKeyOperation & Operation,ISequencer & InSequencer,TArray<UE::Sequencer::FAddKeyResult> * OutResults)
```

AST · строки 167–191

```
169 Объявляет — using namespace UE::Sequencer;
171 Объявляет — auto Iterator = [this, InKeyTime, &Operation, &InSequencer, OutResults](UMovieSceneTrack* Track, TArrayView<const UE::Sequencer::FKeySectionOperation> Operations) { FGuid ObjectBinding = Track->FindObjectBindingGuid(); if (ObjectBinding.IsValid()) { for (TWeakObjectPtr<> WeakObject : InSequencer.FindBoundObjects(ObjectBinding, InSequencer.GetFocusedTemplateID())) { if (UObject* Object = WeakObject.Get()) { this->ProcessKeyOperation(Object, Operations, InSequencer, InKeyTime, OutResults); return; } } } // Default behavior FKeyOperation::ApplyOperations(InKeyTime, Operations, ObjectBinding, InSequencer, OutResults); };
190 Вызывает Operation.IterateOperations(Iterator)
```

<a id="sym-1108942"></a>

## F2DTransformTrackEditor::ProcessKeyOperation::__anond1a14b1d0102

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformTrackEditor.cpp, строка 172 · function

```
F2DTransformTrackEditor::ProcessKeyOperation::__anond1a14b1d0102(UMovieSceneTrack* Track, TArrayView<const UE::Sequencer::FKeySectionOperation> Operations)
```

Лямбда AST · строки 172–188

```
171 Захват лямбды — [this, InKeyTime, &Operation, &InSequencer, OutResults]
173 Объявляет — FGuid ObjectBinding = Track->FindObjectBindingGuid();
174 Если (ObjectBinding.IsValid())
176   Перебор — for (TWeakObjectPtr<> WeakObject : InSequencer.FindBoundObjects(ObjectBinding, InSequencer.GetFocusedTemplateID()))
178     Если (UObject* Object = WeakObject.Get())
180       Вызывает this->ProcessKeyOperation(Object, Operations, InSequencer, InKeyTime, OutResults)
181       Завершает вызов без значения
187 Вызывает FKeyOperation::ApplyOperations(InKeyTime, Operations, ObjectBinding, InSequencer, OutResults)
```

<a id="sym-1108943"></a>

## F2DTransformTrackEditor::ProcessKeyOperation

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformTrackEditor.cpp, строка 193 · function

```
void F2DTransformTrackEditor::ProcessKeyOperation(UObject * ObjectToKey,TArrayView<const UE::Sequencer::FKeySectionOperation> SectionsToKey,ISequencer & InSequencer,FFrameNumber KeyTime,TArray<UE::Sequencer::FAddKeyResult> * OutResults)
```

AST · строки 193–243

```
195 Объявляет — using namespace UE::Sequencer;
197 Перебор — for (const FKeySectionOperation& Operation : SectionsToKey)
199   Объявляет — UMovieScene2DTransformSection* SectionObject = Cast<UMovieScene2DTransformSection>(Operation.Section->GetSectionObject());
200   Если (!SectionObject)
202     Переходит к следующей итерации — continue;
205   Объявляет — FWidgetTransform CurrentTransform = SectionObject->GetCurrentValue(ObjectToKey);
206   Объявляет — FWidgetTransform RecomposedTransform = RecomposeTransform(CurrentTransform, ObjectToKey, SectionObject);
208   Перебор — for (TSharedPtr<IKeyArea> KeyArea : Operation.KeyAreas)
210     Объявляет — FMovieSceneChannelHandle Handle = KeyArea->GetChannel();
211     Объявляет — FMovieSceneChannel* Channel = Handle.Get();
213     Если (Channel)
215       Объявляет — float Value = 0.f;
216       Выбор ветви — switch ( Handle.GetChannelIndex() )
218         Ветка 0
218           Записывает в Value значение RecomposedTransform.Translation.X
218           Выходит из ближайшего цикла или switch — break;
219         Ветка 1
219           Записывает в Value значение RecomposedTransform.Translation.Y
219           Выходит из ближайшего цикла или switch — break;
220         Ветка 2
220           Записывает в Value значение RecomposedTransform.Angle
220           Выходит из ближайшего цикла или switch — break;
221         Ветка 3
221           Записывает в Value значение RecomposedTransform.Scale.X
221           Выходит из ближайшего цикла или switch — break;
222         Ветка 4
222           Записывает в Value значение RecomposedTransform.Scale.Y
222           Выходит из ближайшего цикла или switch — break;
223         Ветка 5
223           Записывает в Value значение RecomposedTransform.Shear.X
223           Выходит из ближайшего цикла или switch — break;
224         Ветка 6
224           Записывает в Value значение RecomposedTransform.Shear.Y
224           Выходит из ближайшего цикла или switch — break;
225         Ветка default
225           Вызывает KeyArea->AddOrUpdateKey(KeyTime, FGuid(), InSequencer)
225           Переходит к следующей итерации — continue;
228       Если (Handle.GetChannelTypeName() == FMovieSceneFloatChannel::StaticStruct()->GetFName())
230         Объявляет — FKeyHandle KeyHandle = AddKeyToChannel(static_cast<FMovieSceneFloatChannel*>(Channel), KeyTime, Value, InSequencer.GetKeyInterpolation());
232         Если (OutResults)
234           Объявляет — FAddKeyResult Result;
235           Записывает в Result.KeyArea значение KeyArea
236           Записывает в Result.KeyHandle значение KeyHandle
237           Вызывает OutResults->Add(Result)
```

<a id="sym-1108944"></a>

## F2DTransformTrackEditor::F2DTransformTrackEditor

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformTrackEditor.h, строка 42 · function

```
F2DTransformTrackEditor::F2DTransformTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 42–45

```
43 Инициализирует — : FPropertyTrackEditor( InSequencer, GetAnimatedPropertyTypes() )
44 Пустое тело функции.
```

<a id="sym-1108945"></a>

## F2DTransformTrackEditor::GetAnimatedPropertyTypes

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformTrackEditor.h, строка 50 · function

```
TArray<FAnimatedPropertyKey,TInlineAllocator<1>> F2DTransformTrackEditor::GetAnimatedPropertyTypes()
```

AST · строки 50–53

```
52 Возвращает TArray<FAnimatedPropertyKey, TInlineAllocator<1>>({ FAnimatedPropertyKey::FromStructType("WidgetTransform") })
```

<a id="sym-1108946"></a>

## F2DTransformTrackEditor::CreateTrackEditor

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformTrackEditor.h, строка 61 · prototype

```
TSharedRef<ISequencerTrackEditor> F2DTransformTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108936)

Комментарий исходника

```
Creates an instance of this class.  Called by a sequencer 

@param OwningSequencer The sequencer instance to be used by this tool
@return The new instance of this class
```

<a id="sym-1108947"></a>

## F2DTransformTrackEditor::GetDisplayName

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformTrackEditor.h, строка 66 · prototype

```
FText F2DTransformTrackEditor::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108937)

Комментарий исходника

```
ISequencerTrackEditor interface
```

<a id="sym-1108948"></a>

## F2DTransformTrackEditor::MakeSectionInterface

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformTrackEditor.h, строка 67 · prototype

```
TSharedRef<ISequencerSection> F2DTransformTrackEditor::MakeSectionInterface(UMovieSceneSection & SectionObject,UMovieSceneTrack & Track,FGuid ObjectBinding)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108938)

<a id="sym-1108949"></a>

## F2DTransformTrackEditor::ProcessKeyOperation

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformTrackEditor.h, строка 68 · prototype

```
void F2DTransformTrackEditor::ProcessKeyOperation(FFrameNumber InKeyTime,const UE::Sequencer::FKeyOperation & Operation,ISequencer & InSequencer,TArray<UE::Sequencer::FAddKeyResult> * OutResults=nullptr)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108941)

<a id="sym-1108950"></a>

## F2DTransformTrackEditor::GenerateKeysFromPropertyChanged

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformTrackEditor.h, строка 71 · prototype

```
void F2DTransformTrackEditor::GenerateKeysFromPropertyChanged(const FPropertyChangedParams & PropertyChangedParams,UMovieSceneSection * SectionToKey,FGeneratedTrackKeys & OutGeneratedKeys)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108939)

<a id="sym-1108951"></a>

## F2DTransformTrackEditor::RecomposeTransform

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformTrackEditor.h, строка 73 · prototype

```
FWidgetTransform F2DTransformTrackEditor::RecomposeTransform(const FWidgetTransform & InTransform,UObject * AnimatedObject,UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108940)

<a id="sym-1108952"></a>

## F2DTransformTrackEditor::ProcessKeyOperation

Source/Editor/UMGEditor/Private/Animation/Sequencer2DTransformTrackEditor.h, строка 75 · prototype

```
void F2DTransformTrackEditor::ProcessKeyOperation(UObject * ObjectToKey,TArrayView<const UE::Sequencer::FKeySectionOperation> SectionsToKey,ISequencer & InSequencer,FFrameNumber KeyTime,TArray<UE::Sequencer::FAddKeyResult> * OutResults=nullptr)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108943)

<a id="sym-1108953"></a>

## FUMGDetailKeyframeHandler::FUMGDetailKeyframeHandler

Source/Editor/UMGEditor/Private/Animation/UMGDetailKeyframeHandler.cpp, строка 9 · function

```
FUMGDetailKeyframeHandler::FUMGDetailKeyframeHandler(TSharedPtr<FWidgetBlueprintEditor> InBlueprintEditor)
```

AST · строки 9–11

```
10 Инициализирует — : BlueprintEditor( InBlueprintEditor )
11 Пустое тело функции.
```

<a id="sym-1108954"></a>

## FUMGDetailKeyframeHandler::IsPropertyKeyable

Source/Editor/UMGEditor/Private/Animation/UMGDetailKeyframeHandler.cpp, строка 13 · function

```
bool FUMGDetailKeyframeHandler::IsPropertyKeyable(const UClass * InObjectClass,const IPropertyHandle & InPropertyHandle) const
```

AST · строки 13–16

```
15 Возвращает BlueprintEditor.Pin()->GetSequencer()->CanKeyProperty(FCanKeyPropertyParams(InObjectClass, InPropertyHandle))
```

<a id="sym-1108955"></a>

## FUMGDetailKeyframeHandler::IsPropertyKeyingEnabled

Source/Editor/UMGEditor/Private/Animation/UMGDetailKeyframeHandler.cpp, строка 18 · function

```
bool FUMGDetailKeyframeHandler::IsPropertyKeyingEnabled() const
```

AST · строки 18–23

```
21 Объявляет — UMovieSceneSequence* Sequence = BlueprintEditor.Pin()->GetSequencer()->GetRootMovieSceneSequence();
22 Возвращает Sequence != nullptr && Sequence != UWidgetAnimation::GetNullAnimation()
```

<a id="sym-1108956"></a>

## FUMGDetailKeyframeHandler::IsPropertyAnimated

Source/Editor/UMGEditor/Private/Animation/UMGDetailKeyframeHandler.cpp, строка 25 · function

```
bool FUMGDetailKeyframeHandler::IsPropertyAnimated(const IPropertyHandle & PropertyHandle,UObject * ParentObject) const
```

AST · строки 25–44

```
27 Объявляет — TSharedPtr<ISequencer> Sequencer = BlueprintEditor.Pin()->GetSequencer();
28 Если (Sequencer.IsValid() && Sequencer->GetFocusedMovieSceneSequence())
30   Объявляет — constexpr bool bCreateHandleIfMissing = false;
31   Объявляет — FGuid ObjectHandle = Sequencer->GetHandleToObject(ParentObject, bCreateHandleIfMissing);
32   Если (ObjectHandle.IsValid())
34     Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
35     Объявляет — FProperty* Property = PropertyHandle.GetProperty();
36     Объявляет — TSharedRef<FPropertyPath> PropertyPath = FPropertyPath::CreateEmpty();
37     Вызывает PropertyPath->AddProperty(FPropertyInfo(Property))
38     Объявляет — FName PropertyName(*PropertyPath->ToString(TEXT(".")));
39     Объявляет — TSubclassOf<UMovieSceneTrack> TrackClass;
40     Возвращает MovieScene->FindTrack(TrackClass, ObjectHandle, PropertyName) != nullptr
43 Возвращает false
```

<a id="sym-1108957"></a>

## FUMGDetailKeyframeHandler::GetPropertyKeyedStatus

Source/Editor/UMGEditor/Private/Animation/UMGDetailKeyframeHandler.cpp, строка 46 · function

```
EPropertyKeyedStatus FUMGDetailKeyframeHandler::GetPropertyKeyedStatus(const IPropertyHandle & PropertyHandle) const
```

AST · строки 46–54

```
48 Объявляет — TSharedPtr<ISequencer> Sequencer = BlueprintEditor.Pin()->GetSequencer();
49 Если (Sequencer.IsValid())
51   Возвращает Sequencer->GetPropertyKeyedStatus(PropertyHandle)
53 Возвращает EPropertyKeyedStatus::NotKeyed
```

<a id="sym-1108958"></a>

## FUMGDetailKeyframeHandler::OnKeyPropertyClicked

Source/Editor/UMGEditor/Private/Animation/UMGDetailKeyframeHandler.cpp, строка 56 · function

```
void FUMGDetailKeyframeHandler::OnKeyPropertyClicked(const IPropertyHandle & KeyedPropertyHandle)
```

AST · строки 56–64

```
58 Объявляет — TArray<UObject*> Objects;
59 Вызывает KeyedPropertyHandle.GetOuterObjects( Objects )
61 Объявляет — FKeyPropertyParams KeyPropertyParams(Objects, KeyedPropertyHandle, ESequencerKeyMode::ManualKeyForced);
63 Вызывает BlueprintEditor.Pin()->GetSequencer()->KeyProperty(KeyPropertyParams)
```

<a id="sym-1108959"></a>

## FUMGDetailKeyframeHandler::FUMGDetailKeyframeHandler

Source/Editor/UMGEditor/Private/Animation/UMGDetailKeyframeHandler.h, строка 14 · prototype

```
FUMGDetailKeyframeHandler::FUMGDetailKeyframeHandler(TSharedPtr<class FWidgetBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108953)

<a id="sym-1108960"></a>

## FUMGDetailKeyframeHandler::IsPropertyKeyable

Source/Editor/UMGEditor/Private/Animation/UMGDetailKeyframeHandler.h, строка 16 · prototype

```
bool FUMGDetailKeyframeHandler::IsPropertyKeyable(const UClass * InObjectClass,const class IPropertyHandle & PropertyHandle) const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108954)

<a id="sym-1108961"></a>

## FUMGDetailKeyframeHandler::IsPropertyKeyingEnabled

Source/Editor/UMGEditor/Private/Animation/UMGDetailKeyframeHandler.h, строка 18 · prototype

```
bool FUMGDetailKeyframeHandler::IsPropertyKeyingEnabled() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108955)

<a id="sym-1108962"></a>

## FUMGDetailKeyframeHandler::OnKeyPropertyClicked

Source/Editor/UMGEditor/Private/Animation/UMGDetailKeyframeHandler.h, строка 20 · prototype

```
void FUMGDetailKeyframeHandler::OnKeyPropertyClicked(const IPropertyHandle & KeyedPropertyHandle)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108958)

<a id="sym-1108963"></a>

## FUMGDetailKeyframeHandler::IsPropertyAnimated

Source/Editor/UMGEditor/Private/Animation/UMGDetailKeyframeHandler.h, строка 22 · prototype

```
bool FUMGDetailKeyframeHandler::IsPropertyAnimated(const class IPropertyHandle & PropertyHandle,UObject * ParentObject) const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108956)

<a id="sym-1108964"></a>

## FUMGDetailKeyframeHandler::GetPropertyKeyedStatus

Source/Editor/UMGEditor/Private/Animation/UMGDetailKeyframeHandler.h, строка 24 · prototype

```
EPropertyKeyedStatus FUMGDetailKeyframeHandler::GetPropertyKeyedStatus(const IPropertyHandle & PropertyHandle) const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108957)

<a id="sym-1108965"></a>

## FWidgetMaterialTrackEditor::FWidgetMaterialTrackEditor

Source/Editor/UMGEditor/Private/Animation/WidgetMaterialTrackEditor.cpp, строка 21 · function

```
FWidgetMaterialTrackEditor::FWidgetMaterialTrackEditor(TSharedRef<ISequencer> InSequencer)
```

AST · строки 21–24

```
22 Инициализирует — : FMaterialTrackEditor( InSequencer )
23 Пустое тело функции.
```

<a id="sym-1108966"></a>

## FWidgetMaterialTrackEditor::CreateTrackEditor

Source/Editor/UMGEditor/Private/Animation/WidgetMaterialTrackEditor.cpp, строка 27 · function

```
TSharedRef<ISequencerTrackEditor> FWidgetMaterialTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

AST · строки 27–30

```
29 Возвращает MakeShareable( new FWidgetMaterialTrackEditor( OwningSequencer ) )
```

<a id="sym-1108967"></a>

## FWidgetMaterialTrackEditor::SupportsType

Source/Editor/UMGEditor/Private/Animation/WidgetMaterialTrackEditor.cpp, строка 33 · function

```
bool FWidgetMaterialTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

AST · строки 33–36

```
35 Возвращает Type == UMovieSceneWidgetMaterialTrack::StaticClass()
```

<a id="sym-1108968"></a>

## FWidgetMaterialTrackEditor::GetMaterialInterfaceForTrack

Source/Editor/UMGEditor/Private/Animation/WidgetMaterialTrackEditor.cpp, строка 39 · function

```
UMaterialInterface * FWidgetMaterialTrackEditor::GetMaterialInterfaceForTrack(FGuid ObjectBinding,UMovieSceneMaterialTrack * MaterialTrack)
```

AST · строки 39–55

```
41 Перебор — for (TWeakObjectPtr<> WeakObjectPtr : GetSequencer()->FindObjectsInCurrentSequence(ObjectBinding))
43   Объявляет — UWidget* Widget = Cast<UWidget>( WeakObjectPtr.Get() );
44   Объявляет — UMovieSceneWidgetMaterialTrack* WidgetMaterialTrack = Cast<UMovieSceneWidgetMaterialTrack>( MaterialTrack );
45   Если ( Widget != nullptr && WidgetMaterialTrack != nullptr )
47     Объявляет — FWidgetMaterialHandle Handle = WidgetMaterialTrackUtilities::GetMaterialHandle( Widget, WidgetMaterialTrack->GetBrushPropertyNamePath() );
48     Если (Handle.IsValid() )
50       Возвращает Handle.GetMaterial()
54 Возвращает nullptr
```

<a id="sym-1108969"></a>

## FWidgetMaterialTrackEditor::FWidgetMaterialTrackEditor

Source/Editor/UMGEditor/Private/Animation/WidgetMaterialTrackEditor.h, строка 24 · prototype

```
FWidgetMaterialTrackEditor::FWidgetMaterialTrackEditor(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108965)

<a id="sym-1108970"></a>

## FWidgetMaterialTrackEditor::CreateTrackEditor

Source/Editor/UMGEditor/Private/Animation/WidgetMaterialTrackEditor.h, строка 26 · prototype

```
TSharedRef<ISequencerTrackEditor> FWidgetMaterialTrackEditor::CreateTrackEditor(TSharedRef<ISequencer> OwningSequencer)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108966)

<a id="sym-1108971"></a>

## FWidgetMaterialTrackEditor::SupportsType

Source/Editor/UMGEditor/Private/Animation/WidgetMaterialTrackEditor.h, строка 32 · prototype

```
bool FWidgetMaterialTrackEditor::SupportsType(TSubclassOf<UMovieSceneTrack> Type) const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108967)

<a id="sym-1108972"></a>

## FWidgetMaterialTrackEditor::GetMaterialInterfaceForTrack

Source/Editor/UMGEditor/Private/Animation/WidgetMaterialTrackEditor.h, строка 38 · prototype

```
UMaterialInterface * FWidgetMaterialTrackEditor::GetMaterialInterfaceForTrack(FGuid ObjectBinding,UMovieSceneMaterialTrack * MaterialTrack)
```

[Разбор связанной реализации](symbols-1109.md#sym-1108968)

<a id="sym-1108973"></a>

## UAssetDefinition_SlateVectorArtData::GetAssetDisplayName

Source/Editor/UMGEditor/Private/AssetDefinition_SlateVectorArtData.h, строка 14 · function

```
FText UAssetDefinition_SlateVectorArtData::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_SlateVectorArtData", "Slate Vector Art Data". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_SlateVectorArtData", "Slate Vector Art Data")
```

<a id="sym-1108974"></a>

## UAssetDefinition_SlateVectorArtData::GetAssetColor

Source/Editor/UMGEditor/Private/AssetDefinition_SlateVectorArtData.h, строка 15 · function

```
FLinearColor UAssetDefinition_SlateVectorArtData::GetAssetColor() const
```

Возвращает результат FColor с аргументами 105, 165, 60. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FColor(105, 165, 60)
```

<a id="sym-1108975"></a>

## UAssetDefinition_SlateVectorArtData::GetAssetClass

Source/Editor/UMGEditor/Private/AssetDefinition_SlateVectorArtData.h, строка 16 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SlateVectorArtData::GetAssetClass() const
```

Возвращает результат USlateVectorArtData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает USlateVectorArtData::StaticClass()
```

<a id="sym-1108976"></a>

## UAssetDefinition_SlateVectorArtData::GetAssetCategories

Source/Editor/UMGEditor/Private/AssetDefinition_SlateVectorArtData.h, строка 17 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SlateVectorArtData::GetAssetCategories() const
```

AST · строки 17–21

```
19 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::UI, NSLOCTEXT("AssetDefinition", "AssetDefinition_SlateVectorArtDataSubMenu", "Slate"), ECategoryMenuType::Section) };
20 Возвращает Categories
```

<a id="sym-1108977"></a>

## UAssetDefinition_WidgetBlueprint::UAssetDefinition_WidgetBlueprint

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprint.cpp, строка 13 · prototype

```
UAssetDefinition_WidgetBlueprint::UAssetDefinition_WidgetBlueprint()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1108978"></a>

## UAssetDefinition_WidgetBlueprint::~UAssetDefinition_WidgetBlueprint

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprint.cpp, строка 15 · prototype

```
UAssetDefinition_WidgetBlueprint::~UAssetDefinition_WidgetBlueprint()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1108979"></a>

## UAssetDefinition_WidgetBlueprint::GetAssetDisplayName

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprint.cpp, строка 17 · function

```
FText UAssetDefinition_WidgetBlueprint::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_WidgetBlueprint", "Widget Blueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает LOCTEXT("AssetTypeActions_WidgetBlueprint", "Widget Blueprint")
```

<a id="sym-1108980"></a>

## UAssetDefinition_WidgetBlueprint::GetAssetColor

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprint.cpp, строка 22 · function

```
FLinearColor UAssetDefinition_WidgetBlueprint::GetAssetColor() const
```

AST · строки 22–25

```
24 Возвращает FLinearColor(FColor(44, 89, 180))
```

<a id="sym-1108981"></a>

## UAssetDefinition_WidgetBlueprint::GetAssetClass

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprint.cpp, строка 27 · function

```
TSoftClassPtr<> UAssetDefinition_WidgetBlueprint::GetAssetClass() const
```

Возвращает результат UWidgetBlueprint::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает UWidgetBlueprint::StaticClass()
```

<a id="sym-1108982"></a>

## UAssetDefinition_WidgetBlueprint::GetAssetCategories

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprint.cpp, строка 32 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_WidgetBlueprint::GetAssetCategories() const
```

AST · строки 32–36

```
34 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::UI, LOCTEXT("WidgetBlueprint_SubMenu", "Widget"), ECategoryMenuType::Section) };
35 Возвращает Categories
```

<a id="sym-1108983"></a>

## UAssetDefinition_WidgetBlueprint::OpenAssets

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprint.cpp, строка 38 · function

```
EAssetCommandResult UAssetDefinition_WidgetBlueprint::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 38–65

```
40 Объявляет — EToolkitMode::Type Mode = OpenArgs.GetToolkitMode();
42 Объявляет — EAssetCommandResult Result = EAssetCommandResult::Unhandled;
44 Перебор — for (UBlueprint* Blueprint : OpenArgs.LoadObjects<UBlueprint>())
46   Если (Blueprint && Blueprint->SkeletonGeneratedClass && Blueprint->GeneratedClass)
48     Объявляет — TSharedRef<FWidgetBlueprintEditor> NewBlueprintEditor(new FWidgetBlueprintEditor);
50     Объявляет — const bool bShouldOpenInDefaultsMode = false;
51     Объявляет — TArray<UBlueprint*> Blueprints;
52     Вызывает Blueprints.Add(Blueprint)
54     Вызывает NewBlueprintEditor->InitWidgetBlueprintEditor(Mode, OpenArgs.ToolkitHost, Blueprints, bShouldOpenInDefaultsMode)
56   Иначе
58     Вызывает FMessageDialog::Open( EAppMsgType::Ok, LOCTEXT("FailedToLoadWidgetBlueprint", "Widget Blueprint could not be loaded because it derives from an invalid class.\nCheck to make sure the parent class for this blueprint hasn't been removed!"))
61   Записывает в Result значение EAssetCommandResult::Handled
64 Возвращает Result
```

<a id="sym-1108984"></a>

## UAssetDefinition_WidgetBlueprint::PerformAssetDiff

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprint.cpp, строка 67 · function

```
EAssetCommandResult UAssetDefinition_WidgetBlueprint::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

AST · строки 67–74

```
69 Объявляет — const UBlueprint* OldBlueprint = Cast<UBlueprint>(DiffArgs.OldAsset);
70 Объявляет — const UBlueprint* NewBlueprint = Cast<UBlueprint>(DiffArgs.NewAsset);
71 Объявляет — UClass* AssetClass = GetAssetClass().Get();
72 Вызывает SBlueprintDiff::CreateDiffWindow(OldBlueprint, NewBlueprint, DiffArgs.OldRevision, DiffArgs.NewRevision, AssetClass)
73 Возвращает EAssetCommandResult::Handled
```

<a id="sym-1108985"></a>

## UAssetDefinition_WidgetBlueprint::GetAssetDescription

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprint.cpp, строка 76 · function

```
FText UAssetDefinition_WidgetBlueprint::GetAssetDescription(const FAssetData & AssetData) const
```

AST · строки 76–86

```
78 Объявляет — FString Description = AssetData.GetTagValueRef<FString>( GET_MEMBER_NAME_CHECKED( UBlueprint, BlueprintDescription ) );
79 Если ( !Description.IsEmpty() )
81   Вызывает Description.ReplaceInline( TEXT( "\\n" ), TEXT( "\n" ) )
82   Возвращает FText::FromString( MoveTemp(Description) )
85 Возвращает FText::GetEmpty()
```

<a id="sym-1108986"></a>

## UAssetDefinition_WidgetBlueprint::UAssetDefinition_WidgetBlueprint

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprint.h, строка 16 · prototype

```
UAssetDefinition_WidgetBlueprint::UAssetDefinition_WidgetBlueprint()
```

[Разбор связанной реализации](symbols-1109.md#sym-1108977)

<a id="sym-1108987"></a>

## UAssetDefinition_WidgetBlueprint::GetAssetDisplayName

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprint.h, строка 20 · prototype

```
FText UAssetDefinition_WidgetBlueprint::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108979)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-1108988"></a>

## UAssetDefinition_WidgetBlueprint::GetAssetColor

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprint.h, строка 21 · prototype

```
FLinearColor UAssetDefinition_WidgetBlueprint::GetAssetColor() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108980)

<a id="sym-1108989"></a>

## UAssetDefinition_WidgetBlueprint::GetAssetClass

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprint.h, строка 22 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_WidgetBlueprint::GetAssetClass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1108990"></a>

## UAssetDefinition_WidgetBlueprint::GetAssetCategories

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprint.h, строка 23 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_WidgetBlueprint::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108982)

<a id="sym-1108991"></a>

## UAssetDefinition_WidgetBlueprint::OpenAssets

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprint.h, строка 24 · prototype

```
EAssetCommandResult UAssetDefinition_WidgetBlueprint::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108983)

<a id="sym-1108992"></a>

## UAssetDefinition_WidgetBlueprint::PerformAssetDiff

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprint.h, строка 25 · prototype

```
EAssetCommandResult UAssetDefinition_WidgetBlueprint::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108984)

<a id="sym-1108993"></a>

## UAssetDefinition_WidgetBlueprint::GetAssetDescription

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprint.h, строка 26 · prototype

```
FText UAssetDefinition_WidgetBlueprint::GetAssetDescription(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-1109.md#sym-1108985)

<a id="sym-1108994"></a>

## UAssetDefinition_WidgetBlueprintGeneratedClass::UAssetDefinition_WidgetBlueprintGeneratedClass

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprintGeneratedClass.cpp, строка 17 · prototype

```
UAssetDefinition_WidgetBlueprintGeneratedClass::UAssetDefinition_WidgetBlueprintGeneratedClass()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1108995"></a>

## UAssetDefinition_WidgetBlueprintGeneratedClass::~UAssetDefinition_WidgetBlueprintGeneratedClass

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprintGeneratedClass.cpp, строка 19 · prototype

```
UAssetDefinition_WidgetBlueprintGeneratedClass::~UAssetDefinition_WidgetBlueprintGeneratedClass()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1108996"></a>

## UAssetDefinition_WidgetBlueprintGeneratedClass::GetAssetDisplayName

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprintGeneratedClass.cpp, строка 21 · function

```
FText UAssetDefinition_WidgetBlueprintGeneratedClass::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_WidgetBlueprintGeneratedClass", "Compiled Widget Blueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_WidgetBlueprintGeneratedClass", "Compiled Widget Blueprint")
```

<a id="sym-1108997"></a>

## UAssetDefinition_WidgetBlueprintGeneratedClass::GetAssetColor

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprintGeneratedClass.cpp, строка 26 · function

```
FLinearColor UAssetDefinition_WidgetBlueprintGeneratedClass::GetAssetColor() const
```

Возвращает результат FColor с аргументами 121,149,207. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FColor(121,149,207)
```

<a id="sym-1108998"></a>

## UAssetDefinition_WidgetBlueprintGeneratedClass::GetAssetClass

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprintGeneratedClass.cpp, строка 31 · function

```
TSoftClassPtr<> UAssetDefinition_WidgetBlueprintGeneratedClass::GetAssetClass() const
```

Возвращает результат UWidgetBlueprintGeneratedClass::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает UWidgetBlueprintGeneratedClass::StaticClass()
```

<a id="sym-1108999"></a>

## UAssetDefinition_WidgetBlueprintGeneratedClass::GetAssetCategories

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprintGeneratedClass.cpp, строка 36 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_WidgetBlueprintGeneratedClass::GetAssetCategories() const
```

AST · строки 36–40

```
38 Объявляет — static const auto Categories = { EAssetCategoryPaths::UI };
39 Возвращает Categories
```

<a id="sym-1109000"></a>

## MenuExtension_WidgetBlueprintGeneratedClass::GetParentClass

Source/Editor/UMGEditor/Private/AssetDefinition_WidgetBlueprintGeneratedClass.cpp, строка 44 · function

```
UClass * MenuExtension_WidgetBlueprintGeneratedClass::GetParentClass(const FAssetData & AssetData)
```

AST · строки 44–59

```
46 Объявляет — UClass* ParentClass = nullptr;
47 Объявляет — FString ParentClassName;
48 Если (!AssetData.GetTagValue(FBlueprintTags::NativeParentClassPath, ParentClassName))
50   Вызывает AssetData.GetTagValue(FBlueprintTags::ParentClassPath, ParentClassName)
53 Если (!ParentClassName.IsEmpty())
55   Записывает в ParentClass значение UClass::TryFindTypeSlow<UClass>(FPackageName::ExportTextPathToObjectPath(ParentClassName))
58 Возвращает ParentClass
```

