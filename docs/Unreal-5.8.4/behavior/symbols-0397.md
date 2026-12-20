# Записи 396001–397000

[По модулям](README.md) · [Предыдущий том](symbols-0396.md) · [Следующий том](symbols-0398.md)

<a id="sym-396001"></a>

## FNiagaraMessageManager::GetMessageTopicBitflag

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 129 · prototype

```
uint32 FNiagaraMessageManager::GetMessageTopicBitflag(FName TopicName)
```

[Разбор связанной реализации](symbols-0385.md#sym-384953)

<a id="sym-396002"></a>

## FNiagaraMessageManager::SubscribeToAssetMessagesByTopic

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 131 · prototype

```
FNiagaraMessageTopicRegistrationHandle::FOnRequestRefresh & FNiagaraMessageManager::SubscribeToAssetMessagesByTopic(const FText & DebugNameText,const FGuid & MessageAssetKey,const TArray<FName> & MessageTopics,FGuid & OutMessageManagerRegistrationKey)
```

[Разбор связанной реализации](symbols-0385.md#sym-384960)

<a id="sym-396003"></a>

## FNiagaraMessageManager::SubscribeToAssetMessagesByObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 137 · prototype

```
FNiagaraMessageTopicRegistrationHandle::FOnRequestRefresh & FNiagaraMessageManager::SubscribeToAssetMessagesByObject(const FText & DebugNameText,const FGuid & MessageAssetKey,const FObjectKey & ObjectKey,FGuid & OutMessageManagerRegistrationKey)
```

[Разбор связанной реализации](symbols-0385.md#sym-384961)

<a id="sym-396004"></a>

## FNiagaraMessageManager::Unsubscribe

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 143 · prototype

```
void FNiagaraMessageManager::Unsubscribe(const FText & DebugNameText,const FGuid & MessageAssetKey,FGuid & MessageManagerRegistrationKey)
```

[Разбор связанной реализации](symbols-0385.md#sym-384962)

<a id="sym-396005"></a>

## FNiagaraMessageManager::GetAdditionalMessageLogTopics

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 145 · function

```
const TArray<FName> & FNiagaraMessageManager::GetAdditionalMessageLogTopics()
```

Границы Ctags · строки 145–145

```
145 Возвращает AdditionalMessageLogTopics
```

<a id="sym-396006"></a>

## FNiagaraMessageManager::Tick

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 148 · prototype

```
void FNiagaraMessageManager::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0385.md#sym-384954)

Комментарий исходника

```
~ Begin FTickableEditorObject Interface.
```

<a id="sym-396007"></a>

## FNiagaraMessageManager::GetTickableTickType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 150 · function

```
ETickableTickType FNiagaraMessageManager::GetTickableTickType() const
```

AST · строки 150–150

```
150 Возвращает ETickableTickType::Always
```

<a id="sym-396008"></a>

## FNiagaraMessageManager::GetStatId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 152 · function

```
TStatId FNiagaraMessageManager::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FNiagaraMessageManager, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 152–152

```
152 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FNiagaraMessageManager, STATGROUP_Tickables)
```

<a id="sym-396009"></a>

## FNiagaraMessageManager::FAssetMessageInfo::FAssetMessageInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 159 · function

```
FNiagaraMessageManager::FAssetMessageInfo::FAssetMessageInfo()
```

AST · строки 159–162

```
160 Инициализирует — : bDirty(false) , DirtyTopicBitfield(0)
162 Пустое тело функции.
```

<a id="sym-396010"></a>

## FNiagaraMessageManager::FMessageJobAndAssetKey::FMessageJobAndAssetKey

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 172 · function

```
FNiagaraMessageManager::FMessageJobAndAssetKey::FMessageJobAndAssetKey(const FGuid & InAssetKey)
```

AST · строки 172–174

```
173 Инициализирует — : AssetKey(InAssetKey)
174 Пустое тело функции.
```

<a id="sym-396011"></a>

## FNiagaraMessageManager::FNiagaraMessageManager

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 185 · prototype

```
FNiagaraMessageManager::FNiagaraMessageManager()
```

[Разбор связанной реализации](symbols-0385.md#sym-384943)

<a id="sym-396012"></a>

## FNiagaraMessageManager::DoMessageJobsTick

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 187 · prototype

```
void FNiagaraMessageManager::DoMessageJobsTick()
```

[Разбор связанной реализации](symbols-0385.md#sym-384955)

<a id="sym-396013"></a>

## FNiagaraMessageManager::TryFlushMessagesTick

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 188 · prototype

```
void FNiagaraMessageManager::TryFlushMessagesTick()
```

[Разбор связанной реализации](symbols-0385.md#sym-384956)

<a id="sym-396014"></a>

## FNiagaraMessageManager::FlushMessages

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 190 · prototype

```
void FNiagaraMessageManager::FlushMessages()
```

[Разбор связанной реализации](symbols-0385.md#sym-384957)

<a id="sym-396015"></a>

## FNiagaraMessageManager::SetRefreshTimerElapsed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 191 · prototype

```
void FNiagaraMessageManager::SetRefreshTimerElapsed()
```

[Разбор связанной реализации](symbols-0385.md#sym-384958)

<a id="sym-396016"></a>

## FNiagaraMessageManager::MakeBitfieldForMessageTopics

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageManager.h, строка 193 · prototype

```
uint32 FNiagaraMessageManager::MakeBitfieldForMessageTopics(const FText & DebugNameText,const TArray<FName> & MessageTopics)
```

[Разбор связанной реализации](symbols-0385.md#sym-384959)

<a id="sym-396017"></a>

## FNiagaraMessageUtilities::MakePostCompileSummaryText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageUtilities.h, строка 13 · prototype

```
FText FNiagaraMessageUtilities::MakePostCompileSummaryText(const FText & CompileObjectNameText,ENiagaraScriptCompileStatus LatestCompileStatus,const int32 & WarningCount,const int32 & ErrorCount)
```

[Разбор связанной реализации](symbols-0385.md#sym-384970)

<a id="sym-396018"></a>

## FNiagaraMessageUtilities::MessageToStackIssue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageUtilities.h, строка 15 · prototype

```
UNiagaraStackEntry::FStackIssue FNiagaraMessageUtilities::MessageToStackIssue(TSharedRef<const INiagaraMessage> InMessage,FString InStackEditorDataKey)
```

[Разбор связанной реализации](symbols-0385.md#sym-384971)

<a id="sym-396019"></a>

## FNiagaraMessageUtilities::StackMessageToStackIssue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageUtilities.h, строка 17 · prototype

```
UNiagaraStackEntry::FStackIssue FNiagaraMessageUtilities::StackMessageToStackIssue(const FNiagaraStackMessage & InMessage,FString InStackEditorDataKey,const TArray<FLinkNameAndDelegate> & InLinks)
```

[Разбор связанной реализации](symbols-0385.md#sym-384973)

<a id="sym-396020"></a>

## FNiagaraMessageUtilities::GetShortDescriptionFromSeverity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessageUtilities.h, строка 19 · prototype

```
FText FNiagaraMessageUtilities::GetShortDescriptionFromSeverity(EStackIssueSeverity Severity)
```

[Разбор связанной реализации](symbols-0385.md#sym-384975)

<a id="sym-396021"></a>

## FNiagaraScriptNameAndAssetPath::FNiagaraScriptNameAndAssetPath

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 35 · function

```
FNiagaraScriptNameAndAssetPath::FNiagaraScriptNameAndAssetPath(const FString & InScriptNameString,const FString & InScriptAssetPathString)
```

AST · строки 35–38

```
36 Инициализирует — : ScriptNameString(InScriptNameString) , ScriptAssetPathString(InScriptAssetPathString)
38 Пустое тело функции.
```

<a id="sym-396022"></a>

## FLinkNameAndDelegate::FLinkNameAndDelegate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 48 · prototype

```
FLinkNameAndDelegate::FLinkNameAndDelegate()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-396023"></a>

## FLinkNameAndDelegate::FLinkNameAndDelegate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 50 · function

```
FLinkNameAndDelegate::FLinkNameAndDelegate(const FText & InLinkNameText,const FSimpleDelegate & InLinkDelegate)
```

AST · строки 50–53

```
51 Инициализирует — : LinkNameText(InLinkNameText) , LinkDelegate(InLinkDelegate)
53 Пустое тело функции.
```

<a id="sym-396024"></a>

## INiagaraMessage::INiagaraMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 65 · function

```
INiagaraMessage::INiagaraMessage(const TArray<FObjectKey> & InAssociatedObjectKeys=TArray<FObjectKey> ())
```

AST · строки 65–68

```
66 Инициализирует — : AssociatedObjectKeys(InAssociatedObjectKeys) , MessageTopicBitflag(0)
68 Пустое тело функции.
```

<a id="sym-396025"></a>

## INiagaraMessage::~INiagaraMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 70 · prototype

```
INiagaraMessage::~INiagaraMessage()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-396026"></a>

## INiagaraMessage::GenerateMessageText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 72 · prototype

```
FText INiagaraMessage::GenerateMessageText() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-396027"></a>

## INiagaraMessage::GenerateMessageTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 75 · prototype

```
FText INiagaraMessage::GenerateMessageTitle() const
```

[Разбор связанной реализации](symbols-0385.md#sym-384976)

Комментарий исходника

```
Can optionally be overriden to give the message a title/short description.
```

<a id="sym-396028"></a>

## INiagaraMessage::GetDismissHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 77 · function

```
const FSimpleDelegate & INiagaraMessage::GetDismissHandler() const
```

Границы Ctags · строки 77–77

```
77 Возвращает DismissHandler
```

<a id="sym-396029"></a>

## INiagaraMessage::GenerateTokenizedMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 79 · prototype

```
TSharedRef<FTokenizedMessage> INiagaraMessage::GenerateTokenizedMessage() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-396030"></a>

## INiagaraMessage::GenerateLinks

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 81 · prototype

```
void INiagaraMessage::GenerateLinks(TArray<FText> & OutLinkDisplayNames,TArray<FSimpleDelegate> & OutLinkNavigationActions) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-396031"></a>

## INiagaraMessage::GetMessageTopic

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 83 · prototype

```
const FName INiagaraMessage::GetMessageTopic() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-396032"></a>

## INiagaraMessage::GetAssociatedObjectKeys

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 85 · function

```
const TArray<FObjectKey> & INiagaraMessage::GetAssociatedObjectKeys() const
```

Границы Ctags · строки 85–85

```
85 Возвращает AssociatedObjectKeys
```

<a id="sym-396033"></a>

## INiagaraMessage::GetMessageTopicBitflag

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 87 · prototype

```
const uint32 INiagaraMessage::GetMessageTopicBitflag() const
```

[Разбор связанной реализации](symbols-0385.md#sym-384994)

<a id="sym-396034"></a>

## INiagaraMessage::ShouldOnlyLog

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 90 · function

```
bool INiagaraMessage::ShouldOnlyLog() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–90

```
90 Возвращает false
```

<a id="sym-396035"></a>

## FNiagaraMessageCompileEvent::FNiagaraMessageCompileEvent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 101 · prototype

```
FNiagaraMessageCompileEvent::FNiagaraMessageCompileEvent(const FNiagaraCompileEvent & InCompileEvent,TArray<FNiagaraScriptNameAndAssetPath> & InContextScriptNamesAndAssetPaths,TOptional<const FText> & InOwningScriptNameAndUsageText,TOptional<const FNiagaraScriptNameAndAssetPath> & InCompiledScriptNameAndAssetPath,const TArray<FObjectKey> & InAssociatedObjectKeys)
```

[Разбор связанной реализации](symbols-0385.md#sym-384977)

<a id="sym-396036"></a>

## FNiagaraMessageCompileEvent::GenerateMessageText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 109 · prototype

```
FText FNiagaraMessageCompileEvent::GenerateMessageText() const
```

[Разбор связанной реализации](symbols-0385.md#sym-384979)

<a id="sym-396037"></a>

## FNiagaraMessageCompileEvent::GenerateMessageTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 111 · prototype

```
FText FNiagaraMessageCompileEvent::GenerateMessageTitle() const
```

[Разбор связанной реализации](symbols-0385.md#sym-384980)

<a id="sym-396038"></a>

## FNiagaraMessageCompileEvent::GenerateTokenizedMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 113 · prototype

```
TSharedRef<FTokenizedMessage> FNiagaraMessageCompileEvent::GenerateTokenizedMessage() const
```

[Разбор связанной реализации](symbols-0385.md#sym-384978)

<a id="sym-396039"></a>

## FNiagaraMessageCompileEvent::GenerateLinks

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 115 · prototype

```
void FNiagaraMessageCompileEvent::GenerateLinks(TArray<FText> & OutLinkDisplayNames,TArray<FSimpleDelegate> & OutLinkNavigationActions) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384981)

<a id="sym-396040"></a>

## FNiagaraMessageCompileEvent::GetMessageTopic

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 117 · function

```
const FName FNiagaraMessageCompileEvent::GetMessageTopic() const
```

AST · строки 117–117

```
117 Возвращает FNiagaraMessageTopics::CompilerTopicName
```

<a id="sym-396041"></a>

## FNiagaraMessageCompileEvent::ShouldOnlyLog

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 119 · function

```
bool FNiagaraMessageCompileEvent::ShouldOnlyLog() const
```

Результат определяет оператор == для левого операнда CompileEvent.Severity и правого операнда FNiagaraCompileEventSeverity::Log.

AST · строки 119–119

```
119 Возвращает CompileEvent.Severity == FNiagaraCompileEventSeverity::Log
```

<a id="sym-396042"></a>

## FNiagaraMessageCompileEvent::GetCompileEvent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 121 · function

```
const FNiagaraCompileEvent & FNiagaraMessageCompileEvent::GetCompileEvent() const
```

Границы Ctags · строки 121–121

```
121 Возвращает CompileEvent
```

<a id="sym-396043"></a>

## FNiagaraMessageText::FNiagaraMessageText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 133 · function

```
FNiagaraMessageText::FNiagaraMessageText(const FText & InMessageText,const FText & InShortDescription,const EMessageSeverity::Type & InMessageSeverity,const FName & InTopicName,const FSimpleDelegate & InDismissHandler=FSimpleDelegate (),const TArray<FObjectKey> & InAssociatedObjectKeys=TArray<FObjectKey> ())
```

AST · строки 133–141

```
134 Инициализирует — : INiagaraMessage(InAssociatedObjectKeys) , MessageText(InMessageText) , ShortDescription(InShortDescription) , MessageSeverity(InMessageSeverity) , TopicName(InTopicName) , DismissHandler(InDismissHandler)
140 Пустое тело функции.
```

<a id="sym-396044"></a>

## FNiagaraMessageText::FNiagaraMessageText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 143 · function

```
FNiagaraMessageText::FNiagaraMessageText(const FText & InMessageText,const EMessageSeverity::Type & InMessageSeverity,const FName & InTopicName,const FSimpleDelegate & InDismissHandler=FSimpleDelegate (),const TArray<FObjectKey> & InAssociatedObjectKeys=TArray<FObjectKey> ())
```

AST · строки 143–150

```
144 Инициализирует — : INiagaraMessage(InAssociatedObjectKeys) , MessageText(InMessageText) , MessageSeverity(InMessageSeverity) , TopicName(InTopicName) , DismissHandler(InDismissHandler)
149 Пустое тело функции.
```

<a id="sym-396045"></a>

## FNiagaraMessageText::GenerateMessageText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 152 · prototype

```
FText FNiagaraMessageText::GenerateMessageText() const
```

[Разбор связанной реализации](symbols-0385.md#sym-384992)

<a id="sym-396046"></a>

## FNiagaraMessageText::GenerateMessageTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 154 · prototype

```
FText FNiagaraMessageText::GenerateMessageTitle() const
```

[Разбор связанной реализации](symbols-0385.md#sym-384993)

<a id="sym-396047"></a>

## FNiagaraMessageText::GetDismissHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 156 · function

```
const FSimpleDelegate & FNiagaraMessageText::GetDismissHandler() const
```

Границы Ctags · строки 156–156

```
156 Возвращает DismissHandler
```

<a id="sym-396048"></a>

## FNiagaraMessageText::GenerateTokenizedMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 158 · prototype

```
TSharedRef<FTokenizedMessage> FNiagaraMessageText::GenerateTokenizedMessage() const
```

[Разбор связанной реализации](symbols-0385.md#sym-384991)

<a id="sym-396049"></a>

## FNiagaraMessageText::GenerateLinks

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 160 · function

```
void FNiagaraMessageText::GenerateLinks(TArray<FText> & OutLinkDisplayNames,TArray<FSimpleDelegate> & OutLinkNavigationActions) const
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-396050"></a>

## FNiagaraMessageText::GetMessageTopic

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 162 · function

```
const FName FNiagaraMessageText::GetMessageTopic() const
```

AST · строки 162–162

```
162 Возвращает TopicName
```

<a id="sym-396051"></a>

## FNiagaraMessageTextWithLinks::FNiagaraMessageTextWithLinks

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 175 · function

```
FNiagaraMessageTextWithLinks::FNiagaraMessageTextWithLinks(const FText & InMessageText,const FText & InShortDescription,const EMessageSeverity::Type & InMessageSeverity,const FName & InTopicName,const FSimpleDelegate & InDismissHandler,const TArray<FLinkNameAndDelegate> & InLinks,const TArray<FObjectKey> & InAssociatedObjectKeys=TArray<FObjectKey> ())
```

AST · строки 175–186

```
183 Инициализирует — : FNiagaraMessageText(InMessageText, InShortDescription, InMessageSeverity, InTopicName, InDismissHandler, InAssociatedObjectKeys) , Links(InLinks)
185 Пустое тело функции.
```

<a id="sym-396052"></a>

## FNiagaraMessageTextWithLinks::GenerateTokenizedMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 188 · prototype

```
TSharedRef<FTokenizedMessage> FNiagaraMessageTextWithLinks::GenerateTokenizedMessage() const
```

[Разбор связанной реализации](symbols-0385.md#sym-384998)

<a id="sym-396053"></a>

## FNiagaraMessageTextWithLinks::GenerateLinks

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 190 · prototype

```
void FNiagaraMessageTextWithLinks::GenerateLinks(TArray<FText> & OutLinkDisplayNames,TArray<FSimpleDelegate> & OutLinkNavigationActions) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384999)

<a id="sym-396054"></a>

## INiagaraMessageJob::GenerateNiagaraMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 202 · prototype

```
TSharedRef<const INiagaraMessage> INiagaraMessageJob::GenerateNiagaraMessage() const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-396055"></a>

## INiagaraMessageJob::~INiagaraMessageJob

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 204 · prototype

```
INiagaraMessageJob::~INiagaraMessageJob()
```

Явное объявление · строки 204–204

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-396056"></a>

## FNiagaraMessageJobCompileEvent::FNiagaraMessageJobCompileEvent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 210 · prototype

```
FNiagaraMessageJobCompileEvent::FNiagaraMessageJobCompileEvent(const FNiagaraCompileEvent & InCompileEvent,const TWeakObjectPtr<const UNiagaraScript> & InOriginatingScriptWeakObjPtr,FGuid InCompiledScriptVersion=FGuid (),const TOptional<const FString> & InOwningScriptNameString=TOptional<const FString> (),const TOptional<const FString> & InSourceScriptAssetPath=TOptional<const FString> ())
```

[Разбор связанной реализации](symbols-0385.md#sym-384984)

<a id="sym-396057"></a>

## FNiagaraMessageJobCompileEvent::GenerateNiagaraMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 218 · prototype

```
TSharedRef<const INiagaraMessage> FNiagaraMessageJobCompileEvent::GenerateNiagaraMessage() const
```

[Разбор связанной реализации](symbols-0385.md#sym-384985)

<a id="sym-396058"></a>

## FNiagaraMessageJobCompileEvent::RecursiveGetScriptNamesAndAssetPathsFromContextStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 222 · prototype

```
bool FNiagaraMessageJobCompileEvent::RecursiveGetScriptNamesAndAssetPathsFromContextStack(TArray<FGuid> & InContextStackNodeGuids,FGuid NodeGuid,const UNiagaraGraph * InGraphToSearch,TArray<FNiagaraScriptNameAndAssetPath> & OutContextScriptNamesAndAssetPaths,TOptional<const FString> & OutEmitterName,TOptional<const FText> & OutFailureReason,TArray<FObjectKey> & OutContextNodeObjectKeys) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384986)

<a id="sym-396059"></a>

## FNiagaraStackMessage::FNiagaraStackMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 244 · prototype

```
FNiagaraStackMessage::FNiagaraStackMessage()
```

[Разбор связанной реализации](symbols-0385.md#sym-384989)

<a id="sym-396060"></a>

## FNiagaraStackMessage::FNiagaraStackMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 246 · prototype

```
FNiagaraStackMessage::FNiagaraStackMessage(const FText & MessageText,const FText & ShortDescription,ENiagaraMessageSeverity Severity,bool bAllowDismissal,FGuid Guid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0385.md#sym-384990)

<a id="sym-396061"></a>

## FNiagaraStackNoteData::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 282 · function

```
bool FNiagaraStackNoteData::operator ==(const FNiagaraStackNoteData & Other) const
```

AST · строки 282–285

```
284 Возвращает MessageHeader.EqualTo(Other.MessageHeader) && Message.EqualTo(Other.Message)
```

<a id="sym-396062"></a>

## FNiagaraStackNoteData::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 287 · function

```
bool FNiagaraStackNoteData::IsValid() const
```

AST · строки 287–290

```
289 Возвращает MessageHeader.IsEmpty() == false || Message.IsEmpty() == false
```

<a id="sym-396063"></a>

## FGenerateNiagaraMessageInfo::FGenerateNiagaraMessageInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 296 · prototype

```
FGenerateNiagaraMessageInfo::FGenerateNiagaraMessageInfo()
```

Явное объявление · строки 296–296

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-396064"></a>

## FGenerateNiagaraMessageInfo::SetAssociatedObjectKeys

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 298 · function

```
void FGenerateNiagaraMessageInfo::SetAssociatedObjectKeys(const TArray<FObjectKey> & InAssociatedObjectKeys)
```

Выполняет присваивание AssociatedObjectKeys из InAssociatedObjectKeys. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 298–298

```
298 Записывает в AssociatedObjectKeys значение InAssociatedObjectKeys
```

<a id="sym-396065"></a>

## FGenerateNiagaraMessageInfo::GetAssociatedObjectKeys

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 299 · function

```
const TArray<FObjectKey> & FGenerateNiagaraMessageInfo::GetAssociatedObjectKeys() const
```

Границы Ctags · строки 299–299

```
299 Возвращает AssociatedObjectKeys
```

<a id="sym-396066"></a>

## FGenerateNiagaraMessageInfo::SetLinks

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 300 · function

```
void FGenerateNiagaraMessageInfo::SetLinks(const TArray<FLinkNameAndDelegate> & InLinks)
```

Выполняет присваивание Links из InLinks. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 300–300

```
300 Записывает в Links значение InLinks
```

<a id="sym-396067"></a>

## FGenerateNiagaraMessageInfo::GetLinks

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 301 · function

```
const TArray<FLinkNameAndDelegate> & FGenerateNiagaraMessageInfo::GetLinks() const
```

Границы Ctags · строки 301–301

```
301 Возвращает Links
```

<a id="sym-396068"></a>

## FGenerateNiagaraMessageInfo::SetDismissHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 302 · function

```
void FGenerateNiagaraMessageInfo::SetDismissHandler(const FSimpleDelegate & InDismissHandler)
```

Выполняет присваивание DismissHandler из InDismissHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 302–302

```
302 Записывает в DismissHandler значение InDismissHandler
```

<a id="sym-396069"></a>

## FGenerateNiagaraMessageInfo::GetDismissHandler

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 303 · function

```
const FSimpleDelegate & FGenerateNiagaraMessageInfo::GetDismissHandler() const
```

Границы Ctags · строки 303–303

```
303 Возвращает DismissHandler
```

<a id="sym-396070"></a>

## UNiagaraMessageData::GenerateNiagaraMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 317 · prototype

```
TSharedRef<const INiagaraMessage> UNiagaraMessageData::GenerateNiagaraMessage(const FGenerateNiagaraMessageInfo & InGenerateInfo=FGenerateNiagaraMessageInfo ()) const
```

Явное объявление · строки 317–317

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-396071"></a>

## UNiagaraMessageDataText::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 326 · prototype

```
void UNiagaraMessageDataText::Init(const FText & InMessageText,const ENiagaraMessageSeverity InMessageSeverity,const FName & InTopicName)
```

[Разбор связанной реализации](symbols-0385.md#sym-384995)

<a id="sym-396072"></a>

## UNiagaraMessageDataText::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 328 · prototype

```
void UNiagaraMessageDataText::Init(const FText & InMessageText,const FText & InShortDescription,const ENiagaraMessageSeverity InMessageSeverity,const FName & InTopicName)
```

[Разбор связанной реализации](symbols-0385.md#sym-384996)

<a id="sym-396073"></a>

## UNiagaraMessageDataText::GenerateNiagaraMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 330 · prototype

```
TSharedRef<const INiagaraMessage> UNiagaraMessageDataText::GenerateNiagaraMessage(const FGenerateNiagaraMessageInfo & InGenerateInfo=FGenerateNiagaraMessageInfo ()) const
```

[Разбор связанной реализации](symbols-0385.md#sym-384997)

<a id="sym-396074"></a>

## UNiagaraMessageDataText::GetAllowDismissal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 332 · function

```
bool UNiagaraMessageDataText::GetAllowDismissal() const
```

AST · строки 332–332

```
332 Возвращает bAllowDismissal
```

<a id="sym-396075"></a>

## UNiagaraMessageDataText::SetAllowDismissal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraMessages.h, строка 333 · function

```
void UNiagaraMessageDataText::SetAllowDismissal(bool bInAllowDismissal)
```

Выполняет присваивание bAllowDismissal из bInAllowDismissal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 333–333

```
333 Записывает в bAllowDismissal значение bInAllowDismissal
```

<a id="sym-396076"></a>

## UNiagaraNode::ReallocatePins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 35 · prototype

```
bool UNiagaraNode::ReallocatePins(bool bMarkNeedsResynchronizeOnChange=true)
```

[Разбор связанной реализации](symbols-0386.md#sym-385009)

<a id="sym-396077"></a>

## UNiagaraNode::CompileInputPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 37 · prototype

```
bool UNiagaraNode::CompileInputPins(FTranslator * Translator,TArray<int32> & OutCompiledInputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385014)

<a id="sym-396078"></a>

## UNiagaraNode::OnPostSynchronizationInReallocatePins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 39 · function

```
void UNiagaraNode::OnPostSynchronizationInReallocatePins()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-396079"></a>

## UNiagaraNode::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 43 · prototype

```
UNiagaraNode::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNodeVisualsChanged,UNiagaraNode *)
```

Явное объявление · строки 43–43

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNodeVisualsChanged,UNiagaraNode *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-396080"></a>

## UNiagaraNode::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 46 · prototype

```
void UNiagaraNode::PostLoad()
```

[Разбор связанной реализации](symbols-0386.md#sym-385001)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-396081"></a>

## UNiagaraNode::PostPlacedNewNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 50 · prototype

```
void UNiagaraNode::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-0386.md#sym-385016)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-396082"></a>

## UNiagaraNode::AutowireNewNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 51 · prototype

```
void UNiagaraNode::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385017)

<a id="sym-396083"></a>

## UNiagaraNode::PinDefaultValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 52 · prototype

```
void UNiagaraNode::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385032)

<a id="sym-396084"></a>

## UNiagaraNode::PinConnectionListChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 53 · prototype

```
void UNiagaraNode::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385036)

<a id="sym-396085"></a>

## UNiagaraNode::PinTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 54 · prototype

```
void UNiagaraNode::PinTypeChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385037)

<a id="sym-396086"></a>

## UNiagaraNode::OnRenameNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 55 · prototype

```
void UNiagaraNode::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0386.md#sym-385033)

<a id="sym-396087"></a>

## UNiagaraNode::OnPinRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 56 · prototype

```
void UNiagaraNode::OnPinRemoved(UEdGraphPin * InRemovedPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385034)

<a id="sym-396088"></a>

## UNiagaraNode::NodeConnectionListChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 57 · prototype

```
void UNiagaraNode::NodeConnectionListChanged()
```

[Разбор связанной реализации](symbols-0386.md#sym-385035)

<a id="sym-396089"></a>

## UNiagaraNode::CreateVisualWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 58 · prototype

```
TSharedPtr<SGraphNode> UNiagaraNode::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0386.md#sym-385022)

<a id="sym-396090"></a>

## UNiagaraNode::GetPinHoverText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 59 · prototype

```
void UNiagaraNode::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385023)

<a id="sym-396091"></a>

## UNiagaraNode::GetNodeContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 60 · prototype

```
void UNiagaraNode::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385026)

<a id="sym-396092"></a>

## UNiagaraNode::CanCreateUnderSpecifiedSchema

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 61 · prototype

```
bool UNiagaraNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385028)

<a id="sym-396093"></a>

## UNiagaraNode::CreateTitleRightWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 64 · prototype

```
TSharedRef<SWidget> UNiagaraNode::CreateTitleRightWidget()
```

[Разбор связанной реализации](symbols-0386.md#sym-385029)

<a id="sym-396094"></a>

## UNiagaraNode::GetCompactTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 67 · function

```
FText UNiagaraNode::GetCompactTitle() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает FText::GetEmpty()
```

<a id="sym-396095"></a>

## UNiagaraNode::ShouldShowPinNamesInCompactMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 68 · function

```
bool UNiagaraNode::ShouldShowPinNamesInCompactMode()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-396096"></a>

## UNiagaraNode::GetCompactModeFontSizeOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 69 · function

```
TOptional<float> UNiagaraNode::GetCompactModeFontSizeOverride() const
```

AST · строки 69–69

```
69 Возвращает {}
```

<a id="sym-396097"></a>

## UNiagaraNode::AddWidgetsToInputBox

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 72 · prototype

```
void UNiagaraNode::AddWidgetsToInputBox(TSharedPtr<SVerticalBox> InputBox)
```

[Разбор связанной реализации](symbols-0386.md#sym-385024)

Комментарий исходника

```
Virtual function to allow for custom widgets in the input or output box
```

<a id="sym-396098"></a>

## UNiagaraNode::AddWidgetsToOutputBox

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 73 · prototype

```
void UNiagaraNode::AddWidgetsToOutputBox(TSharedPtr<SVerticalBox> OutputBox)
```

[Разбор связанной реализации](symbols-0386.md#sym-385025)

<a id="sym-396099"></a>

## UNiagaraNode::GetNiagaraGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 76 · prototype

```
const class UNiagaraGraph * UNiagaraNode::GetNiagaraGraph() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385038)

Комментарий исходника

```
Get the Niagara graph that owns this node
```

<a id="sym-396100"></a>

## UNiagaraNode::GetNiagaraGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 77 · prototype

```
class:UNiagaraGraph * UNiagaraNode::GetNiagaraGraph()
```

[Разбор связанной реализации](symbols-0386.md#sym-385039)

<a id="sym-396101"></a>

## UNiagaraNode::GetSource

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 80 · prototype

```
class:UNiagaraScriptSource * UNiagaraNode::GetSource() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385040)

Комментарий исходника

```
Get the source object
```

<a id="sym-396102"></a>

## UNiagaraNode::GetReferencedAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 83 · function

```
UObject * UNiagaraNode::GetReferencedAsset() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 83–83

```
83 Возвращает nullptr
```

<a id="sym-396103"></a>

## UNiagaraNode::OpenReferencedAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 84 · function

```
void UNiagaraNode::OpenReferencedAsset() const
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-396104"></a>

## UNiagaraNode::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 87 · function

```
bool UNiagaraNode::RefreshFromExternalChanges()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–87

```
87 Возвращает false
```

<a id="sym-396105"></a>

## UNiagaraNode::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 89 · prototype

```
void UNiagaraNode::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385041)

<a id="sym-396106"></a>

## UNiagaraNode::GetInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 91 · prototype

```
UEdGraphPin * UNiagaraNode::GetInputPin(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385042)

<a id="sym-396107"></a>

## UNiagaraNode::GetOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 92 · prototype

```
UEdGraphPin * UNiagaraNode::GetOutputPin(int32 OutputIndex) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385045)

<a id="sym-396108"></a>

## UNiagaraNode::GetInputPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 95 · function

```
void UNiagaraNode::GetInputPins(ContainerType & OutInputPins) const
```

AST · строки 95–98

```
97 Вызывает GetInputPinsInternal<ContainerType>(OutInputPins)
```

<a id="sym-396109"></a>

## UNiagaraNode::GetOutputPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 100 · function

```
void UNiagaraNode::GetOutputPins(ContainerType & OutOutputPins) const
```

AST · строки 100–103

```
102 Вызывает GetOutputPinsInternal<ContainerType>(OutOutputPins)
```

<a id="sym-396110"></a>

## UNiagaraNode::GetPinByPersistentGuid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 105 · prototype

```
UEdGraphPin * UNiagaraNode::GetPinByPersistentGuid(const FGuid & InGuid) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385046)

<a id="sym-396111"></a>

## UNiagaraNode::ResolveNumerics

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 106 · prototype

```
void UNiagaraNode::ResolveNumerics(const UEdGraphSchema_Niagara * Schema,bool bSetInline,TMap<TPair<FGuid,class UEdGraphNode * >,FNiagaraTypeDefinition> * PinCache)
```

[Разбор связанной реализации](symbols-0386.md#sym-385049)

<a id="sym-396112"></a>

## UNiagaraNode::CanAddToGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 109 · prototype

```
bool UNiagaraNode::CanAddToGraph(UNiagaraGraph * TargetGraph,FString & OutErrorMsg) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385043)

Комментарий исходника

```
Apply any node-specific logic to determine if it is safe to add this node to the graph. This is meant to be called only in the Editor before placing the node.
```

<a id="sym-396113"></a>

## UNiagaraNode::RequestNewPinType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 112 · prototype

```
void UNiagaraNode::RequestNewPinType(UEdGraphPin * PinToChange,FNiagaraTypeDefinition NewType)
```

[Разбор связанной реализации](symbols-0386.md#sym-385015)

Комментарий исходника

```
Request a pin type change to a specific type.
```

<a id="sym-396114"></a>

## UNiagaraNode::AllowExternalPinTypeChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 115 · function

```
bool UNiagaraNode::AllowExternalPinTypeChanges(const UEdGraphPin * InGraphPin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–115

```
115 Возвращает false
```

<a id="sym-396115"></a>

## UNiagaraNode::AllowNiagaraTypeForPinTypeChange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 118 · function

```
bool UNiagaraNode::AllowNiagaraTypeForPinTypeChange(const FNiagaraTypeDefinition & InType,UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 118–118

```
118 Возвращает true
```

<a id="sym-396116"></a>

## UNiagaraNode::GetWildcardPinHoverConnectionTextAddition

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 119 · prototype

```
void UNiagaraNode::GetWildcardPinHoverConnectionTextAddition(const UEdGraphPin * WildcardPin,const UEdGraphPin * OtherPin,ECanCreateConnectionResponse ConnectionResponse,FString & OutString) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385050)

<a id="sym-396117"></a>

## UNiagaraNode::GetNumericOutputTypeSelectionMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 122 · prototype

```
ENiagaraNumericOutputTypeSelectionMode UNiagaraNode::GetNumericOutputTypeSelectionMode() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385051)

Комментарий исходника

```
Gets which mode to use when deducing the type of numeric output pins from the types of the input pins.
```

<a id="sym-396118"></a>

## UNiagaraNode::ConvertNumericPinToType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 125 · prototype

```
bool UNiagaraNode::ConvertNumericPinToType(UEdGraphPin * InGraphPin,FNiagaraTypeDefinition TypeDef)
```

[Разбор связанной реализации](symbols-0386.md#sym-385018)

Комментарий исходника

```
Convert the type of an existing numeric pin to a more known type.
```

<a id="sym-396119"></a>

## UNiagaraNode::IsPinNameEditable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 128 · function

```
bool UNiagaraNode::IsPinNameEditable(const UEdGraphPin * GraphPinObj) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–128

```
128 Возвращает false
```

<a id="sym-396120"></a>

## UNiagaraNode::IsPinNameEditableUponCreation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 131 · function

```
bool UNiagaraNode::IsPinNameEditableUponCreation(const UEdGraphPin * GraphPinObj) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 131–131

```
131 Возвращает false
```

<a id="sym-396121"></a>

## UNiagaraNode::VerifyEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 134 · function

```
bool UNiagaraNode::VerifyEditablePinName(const FText & InName,FText & OutErrorMessage,const UEdGraphPin * InGraphPinObj) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 134–134

```
134 Возвращает false
```

<a id="sym-396122"></a>

## UNiagaraNode::CommitEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 137 · function

```
bool UNiagaraNode::CommitEditablePinName(const FText & InName,UEdGraphPin * InGraphPinObj,bool bSuppressEvents=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 137–137

```
137 Возвращает false
```

<a id="sym-396123"></a>

## UNiagaraNode::CancelEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 139 · function

```
bool UNiagaraNode::CancelEditablePinName(const FText & InName,UEdGraphPin * InGraphPinObj)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 139–139

```
139 Возвращает false
```

<a id="sym-396124"></a>

## UNiagaraNode::GetIsPinRenamePending

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 142 · prototype

```
bool UNiagaraNode::GetIsPinRenamePending(const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385019)

Комментарий исходника

```
Returns whether or not the supplied pin has a rename pending.
```

<a id="sym-396125"></a>

## UNiagaraNode::SetIsPinRenamePending

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 145 · prototype

```
void UNiagaraNode::SetIsPinRenamePending(const UEdGraphPin * Pin,bool bInIsRenamePending)
```

[Разбор связанной реализации](symbols-0386.md#sym-385020)

Комментарий исходника

```
Sets whether or not the supplied pin has a rename pending.
```

<a id="sym-396126"></a>

## UNiagaraNode::IsParameterMapPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 147 · prototype

```
bool UNiagaraNode::IsParameterMapPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385021)

<a id="sym-396127"></a>

## UNiagaraNode::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 155 · prototype

```
void UNiagaraNode::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive=true,bool bFilterForCompilation=true) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385044)

Комментарий исходника

```
Adds the current node information to the parameter map history

 @Param	OutHistory				The resulting history
 @Param	bRecursive				If true then the history of all of this node's input pins will also be added
 @Param	bFilterForCompilation	If true, some nodes like static switches or reroute nodes are jumped over. The ui usually sets this to false to follow all possible paths.
```

<a id="sym-396128"></a>

## UNiagaraNode::GatherExternalDependencyData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 158 · function

```
void UNiagaraNode::GatherExternalDependencyData(ENiagaraScriptUsage InUsage,const FGuid & InUsageId,FNiagaraScriptHashCollector & HashCollector) const
```

Границы Ctags · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-396129"></a>

## UNiagaraNode::GetTracedOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 165 · prototype

```
UEdGraphPin * UNiagaraNode::GetTracedOutputPin(UEdGraphPin * LocallyOwnedOutputPin,bool bFilterForCompilation,TArray<const UNiagaraNode * > * OutNodesVisitedDuringTrace=nullptr) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385053)

Комментарий исходника

```
Traces one of this node's output pins to its source output pin.

 @Param	LocallyOwnedOutputPin	The pin to trace, must be a child of this node
 @Param	bFilterForCompilation	If true, some nodes like static switches or reroute nodes are jumped over. The ui usually sets this to false to follow all possible paths.
```

<a id="sym-396130"></a>

## UNiagaraNode::TraceOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 172 · prototype

```
UEdGraphPin * UNiagaraNode::TraceOutputPin(UEdGraphPin * LocallyOwnedOutputPin,bool bFilterForCompilation=true,TArray<const UNiagaraNode * > * OutNodesVisitedDuringTrace=nullptr)
```

[Разбор связанной реализации](symbols-0386.md#sym-385052)

Комментарий исходника

```
Traces a node's output pins to its source output pin.

 @Param	LocallyOwnedOutputPin	The pin to trace
 @Param	bFilterForCompilation	If true, some nodes like static switches or reroute nodes are jumped over. The ui usually sets this to false to follow all possible paths.
```

<a id="sym-396131"></a>

## UNiagaraNode::SubstituteCompiledPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 175 · prototype

```
bool UNiagaraNode::SubstituteCompiledPin(FTranslator * Translator,UEdGraphPin ** LocallyOwnedPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385054)

Комментарий исходника

```
Allows a node to replace a pin that is about to be compiled with another pin. This can be used for either optimizations or features such as the static switch. Returns true if the pin was successfully replaced, false otherwise.
```

<a id="sym-396132"></a>

## UNiagaraNode::GetPassThroughPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 177 · function

```
UEdGraphPin * UNiagaraNode::GetPassThroughPin(const UEdGraphPin * LocallyOwnedOutputPin) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 177–177

```
177 Возвращает nullptr
```

<a id="sym-396133"></a>

## UNiagaraNode::GetPassThroughPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 178 · function

```
UEdGraphPin * UNiagaraNode::GetPassThroughPin(const UEdGraphPin * LocallyOwnedOutputPin,ENiagaraScriptUsage InUsage) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 178–178

```
178 Возвращает nullptr
```

<a id="sym-396134"></a>

## UNiagaraNode::MarkNodeRequiresSynchronization

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 181 · prototype

```
void UNiagaraNode::MarkNodeRequiresSynchronization(FString Reason,bool bRaiseGraphNeedsRecompile)
```

[Разбор связанной реализации](symbols-0386.md#sym-385030)

Комментарий исходника

```
Identify that this node has undergone changes that will require synchronization with a compiled script.
```

<a id="sym-396135"></a>

## UNiagaraNode::GetChangeId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 184 · function

```
const FGuid & UNiagaraNode::GetChangeId() const
```

Границы Ctags · строки 184–184

```
184 Возвращает ChangeId
```

<a id="sym-396136"></a>

## UNiagaraNode::ForceChangeId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 187 · prototype

```
void UNiagaraNode::ForceChangeId(const FGuid & InId,bool bRaiseGraphNeedsRecompile)
```

[Разбор связанной реализации](symbols-0386.md#sym-385031)

Комментарий исходника

```
Set the change id for this node to an explicit value. This should only be called by internal code.
```

<a id="sym-396137"></a>

## UNiagaraNode::OnVisualsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 189 · prototype

```
FOnNodeVisualsChanged & UNiagaraNode::OnVisualsChanged()
```

[Разбор связанной реализации](symbols-0386.md#sym-385058)

<a id="sym-396138"></a>

## UNiagaraNode::UpdateFunctionAliasForContext

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 191 · function

```
void UNiagaraNode::UpdateFunctionAliasForContext(FNiagaraGraphFunctionAliasContext & InOutFunctionAliasContext) const
```

Границы Ctags · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-396139"></a>

## UNiagaraNode::UpdateCompileHashForNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 194 · prototype

```
void UNiagaraNode::UpdateCompileHashForNode(FSHA1 & HashState) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385059)

Комментарий исходника

```
Old style compile hash code. To be removed in the future.
```

<a id="sym-396140"></a>

## UNiagaraNode::AppendCompileHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 197 · prototype

```
bool UNiagaraNode::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385005)

Комментарий исходника

```
Entry point for generating the compile hash.
```

<a id="sym-396141"></a>

## UNiagaraNode::SetPinDefaultToTypeDefaultIfUnset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 199 · prototype

```
bool UNiagaraNode::SetPinDefaultToTypeDefaultIfUnset(UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385008)

<a id="sym-396142"></a>

## UNiagaraNode::OnNewPinTypeRequested

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 203 · function

```
bool UNiagaraNode::OnNewPinTypeRequested(UEdGraphPin * PinToChange,FNiagaraTypeDefinition NewType)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 203–203

```
203 Возвращает false
```

<a id="sym-396143"></a>

## UNiagaraNode::GenerateCompileHashForClassMembers

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 206 · prototype

```
bool UNiagaraNode::GenerateCompileHashForClassMembers(const UClass * InClass,FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385004)

Комментарий исходника

```
Go through all class members for a given UClass on this object and hash them into the visitor.
```

<a id="sym-396144"></a>

## UNiagaraNode::NiagaraNodeAppendCompileHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 209 · prototype

```
bool UNiagaraNode::NiagaraNodeAppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385007)

Комментарий исходника

```
Write out the specific entries for UNiagaraNode into the visitor hash.
```

<a id="sym-396145"></a>

## UNiagaraNode::PinAppendCompileHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 212 · prototype

```
bool UNiagaraNode::PinAppendCompileHash(const UEdGraphPin * InPin,FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385006)

Комментарий исходника

```
Write out the specific entries of this pin to the visitor hash.
```

<a id="sym-396146"></a>

## UNiagaraNode::NestedPropertiesAppendCompileHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 215 · prototype

```
bool UNiagaraNode::NestedPropertiesAppendCompileHash(const void * Container,const UStruct * Struct,EFieldIteratorFlags::SuperClassFlags IteratorFlags,const FString & BaseName,FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385002)

Комментарий исходника

```
Helper function to hash arbitrary UProperty entries (Arrays, Maps, Structs, etc).
```

<a id="sym-396147"></a>

## UNiagaraNode::PODPropertyAppendCompileHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 218 · prototype

```
bool UNiagaraNode::PODPropertyAppendCompileHash(const void * Container,FProperty * Property,const FString & PropertyName,FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385003)

Комментарий исходника

```
For a simple Plain old data type UProperty, hash the data.
```

<a id="sym-396148"></a>

## UNiagaraNode::CompileInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 220 · prototype

```
int32 UNiagaraNode::CompileInputPin(FTranslator * Translator,UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385012)

<a id="sym-396149"></a>

## UNiagaraNode::IsValidPinToCompile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 221 · prototype

```
bool UNiagaraNode::IsValidPinToCompile(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385013)

<a id="sym-396150"></a>

## UNiagaraNode::NumericResolutionByPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 223 · prototype

```
void UNiagaraNode::NumericResolutionByPins(const UEdGraphSchema_Niagara * Schema,TArrayView<UEdGraphPin * const> InputPins,TArrayView<UEdGraphPin * const> OutputPins,bool bFixInline,TMap<TPair<FGuid,UEdGraphNode * >,FNiagaraTypeDefinition> * PinCache)
```

[Разбор связанной реализации](symbols-0386.md#sym-385047)

<a id="sym-396151"></a>

## UNiagaraNode::ResolveCustomNumericType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 226 · prototype

```
FNiagaraTypeDefinition UNiagaraNode::ResolveCustomNumericType(const TArray<FNiagaraTypeDefinition> & NonNumericInputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385048)

<a id="sym-396152"></a>

## UNiagaraNode::RouteParameterMapAroundMe

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 230 · prototype

```
void UNiagaraNode::RouteParameterMapAroundMe(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385055)

Комментарий исходника

```
Route input parameter map to output parameter map if it exists. Note that before calling this function,
the input pins should have been visited already.
```

<a id="sym-396153"></a>

## UNiagaraNode::RegisterPassthroughPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 233 · prototype

```
void UNiagaraNode::RegisterPassthroughPin(FNiagaraParameterMapHistoryBuilder & OutHistory,UEdGraphPin * InputPin,UEdGraphPin * OutputPin,bool bFilterForCompilation,bool bVisitInputPin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385056)

Комментарий исходника

```
Basically routes the pin through the parameter map builder so that it looks like a regular pin. Handles visiting the node connected as well to the input pin.
```

<a id="sym-396154"></a>

## UNiagaraNode::GetTooltipTextForKnownPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 236 · prototype

```
bool UNiagaraNode::GetTooltipTextForKnownPin(const UEdGraphPin & Pin,FText & OutTooltip) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385057)

Комментарий исходника

```
If the pin is a known name (like Engine.DeltaTime) this tries to return a default tooltip for it.
```

<a id="sym-396155"></a>

## UNiagaraNode::GatherForLocalization

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 239 · prototype

```
void UNiagaraNode::GatherForLocalization(FPropertyLocalizationDataGatherer & PropertyLocalizationDataGatherer,const EPropertyLocalizationGathererTextFlags GatherTextFlags) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385060)

<a id="sym-396156"></a>

## UNiagaraNode::GetInputPinsInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 243 · function

```
void UNiagaraNode::GetInputPinsInternal(ContainerType & OutInputPins) const
```

AST · строки 243–254

```
245 Вызывает OutInputPins.Reset(Pins.Num())
247 Цикл — for (int32 PinIndex = 0; PinIndex < Pins.Num(); PinIndex++)
249   Если (Pins[PinIndex]->Direction == EGPD_Input)
251     Вызывает OutInputPins.Add(Pins[PinIndex])
```

<a id="sym-396157"></a>

## UNiagaraNode::GetOutputPinsInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 257 · function

```
void UNiagaraNode::GetOutputPinsInternal(ContainerType & OutOutputPins) const
```

AST · строки 257–268

```
259 Вызывает OutOutputPins.Reset(Pins.Num())
261 Цикл — for (int32 PinIndex = 0; PinIndex < Pins.Num(); PinIndex++)
263   Если (Pins[PinIndex]->Direction == EGPD_Output)
265     Вызывает OutOutputPins.Add(Pins[PinIndex])
```

<a id="sym-396158"></a>

## UNiagaraNode::GetCompilationInputPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 270 · prototype

```
void UNiagaraNode::GetCompilationInputPins(FPinCollectorArray & InputPins) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385061)

<a id="sym-396159"></a>

## UNiagaraNode::GetCompilationOutputPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNode.h, строка 271 · prototype

```
void UNiagaraNode::GetCompilationOutputPins(FPinCollectorArray & OutputPins) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385062)

<a id="sym-396160"></a>

## UNiagaraNodeAssignment::NumTargets

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 22 · function

```
int32 UNiagaraNodeAssignment::NumTargets() const
```

Возвращает результат AssignmentTargets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает AssignmentTargets.Num()
```

<a id="sym-396161"></a>

## UNiagaraNodeAssignment::FindAssignmentTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 24 · prototype

```
int32 UNiagaraNodeAssignment::FindAssignmentTarget(const FName & InName)
```

[Разбор связанной реализации](symbols-0386.md#sym-385084)

<a id="sym-396162"></a>

## UNiagaraNodeAssignment::FindAssignmentTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 25 · prototype

```
int32 UNiagaraNodeAssignment::FindAssignmentTarget(const FName & InName,const FNiagaraTypeDefinition & TypeDef)
```

[Разбор связанной реализации](symbols-0386.md#sym-385083)

<a id="sym-396163"></a>

## UNiagaraNodeAssignment::SetAssignmentTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 28 · prototype

```
bool UNiagaraNodeAssignment::SetAssignmentTarget(int32 Idx,const FNiagaraVariable & InVar,const FString * InDefaultValue=nullptr)
```

[Разбор связанной реализации](symbols-0386.md#sym-385086)

Комментарий исходника

```
Set the assignment target and default value. This does not call RefreshFromExternalChanges, which you will need to do to update the internal graph. Returns true if values were changed.
```

<a id="sym-396164"></a>

## UNiagaraNodeAssignment::AddAssignmentTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 29 · prototype

```
int32 UNiagaraNodeAssignment::AddAssignmentTarget(const FNiagaraVariable & InVar,const FString * InDefaultValue=nullptr)
```

[Разбор связанной реализации](symbols-0386.md#sym-385085)

<a id="sym-396165"></a>

## UNiagaraNodeAssignment::RenameAssignmentTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 32 · prototype

```
bool UNiagaraNodeAssignment::RenameAssignmentTarget(FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-0386.md#sym-385087)

Комментарий исходника

```
This will rename an existing input but will not refresh the underlying script.  RefreshFromExternalChanges must be called if this function returns true.
```

<a id="sym-396166"></a>

## UNiagaraNodeAssignment::GetAssignmentTarget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 34 · function

```
const FNiagaraVariable & UNiagaraNodeAssignment::GetAssignmentTarget(int32 Idx) const
```

Возвращает результат индексирования AssignmentTargets значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа AssignmentTargets.

Границы Ctags · строки 34–34

```
34 Возвращает AssignmentTargets[Idx]
```

<a id="sym-396167"></a>

## UNiagaraNodeAssignment::GetAssignmentTargets

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 36 · function

```
const TArray<FNiagaraVariable> & UNiagaraNodeAssignment::GetAssignmentTargets() const
```

Границы Ctags · строки 36–36

```
36 Возвращает AssignmentTargets
```

<a id="sym-396168"></a>

## UNiagaraNodeAssignment::GetAssignmentDefaults

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 37 · function

```
const TArray<FString> & UNiagaraNodeAssignment::GetAssignmentDefaults() const
```

Границы Ctags · строки 37–37

```
37 Возвращает AssignmentDefaultValues
```

<a id="sym-396169"></a>

## UNiagaraNodeAssignment::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 40 · prototype

```
void UNiagaraNodeAssignment::PostLoad()
```

[Разбор связанной реализации](symbols-0386.md#sym-385069)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-396170"></a>

## UNiagaraNodeAssignment::DeclareConstructClasses

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 42 · prototype

```
void UNiagaraNodeAssignment::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0386.md#sym-385071)

<a id="sym-396171"></a>

## UNiagaraNodeAssignment::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 44 · prototype

```
FText UNiagaraNodeAssignment::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385064)

<a id="sym-396172"></a>

## UNiagaraNodeAssignment::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 45 · prototype

```
void UNiagaraNodeAssignment::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385063)

<a id="sym-396173"></a>

## UNiagaraNodeAssignment::AllowDynamicPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 48 · function

```
bool UNiagaraNodeAssignment::AllowDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-396174"></a>

## UNiagaraNodeAssignment::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 49 · prototype

```
bool UNiagaraNodeAssignment::RefreshFromExternalChanges()
```

[Разбор связанной реализации](symbols-0386.md#sym-385068)

<a id="sym-396175"></a>

## UNiagaraNodeAssignment::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 50 · prototype

```
void UNiagaraNodeAssignment::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive=true,bool bFilterForCompilation=true) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385072)

<a id="sym-396176"></a>

## UNiagaraNodeAssignment::GatherExternalDependencyData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 51 · prototype

```
void UNiagaraNodeAssignment::GatherExternalDependencyData(ENiagaraScriptUsage InUsage,const FGuid & InUsageId,FNiagaraScriptHashCollector & HashCollector) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385073)

<a id="sym-396177"></a>

## UNiagaraNodeAssignment::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 53 · prototype

```
void UNiagaraNodeAssignment::AddParameter(FNiagaraVariable InVar,FString InDefaultValue)
```

[Разбор связанной реализации](symbols-0386.md#sym-385075)

<a id="sym-396178"></a>

## UNiagaraNodeAssignment::RemoveParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 54 · prototype

```
void UNiagaraNodeAssignment::RemoveParameter(const FNiagaraVariable & InVar)
```

[Разбор связанной реализации](symbols-0386.md#sym-385076)

<a id="sym-396179"></a>

## UNiagaraNodeAssignment::UpdateUsageBitmaskFromOwningScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 56 · prototype

```
void UNiagaraNodeAssignment::UpdateUsageBitmaskFromOwningScript()
```

[Разбор связанной реализации](symbols-0386.md#sym-385077)

<a id="sym-396180"></a>

## UNiagaraNodeAssignment::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 58 · prototype

```
FText UNiagaraNodeAssignment::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385066)

<a id="sym-396181"></a>

## UNiagaraNodeAssignment::OnAssignmentTargetsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 60 · function

```
FSimpleMulticastDelegate & UNiagaraNodeAssignment::OnAssignmentTargetsChanged()
```

Границы Ctags · строки 60–60

```
60 Возвращает AssignmentTargetsChangedDelegate
```

<a id="sym-396182"></a>

## UNiagaraNodeAssignment::CreateAddParameterMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 62 · prototype

```
TSharedRef<SWidget> UNiagaraNodeAssignment::CreateAddParameterMenu(const TSharedPtr<SComboButton> & AddButton)
```

[Разбор связанной реализации](symbols-0386.md#sym-385067)

<a id="sym-396183"></a>

## UNiagaraNodeAssignment::GenerateScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 86 · prototype

```
void UNiagaraNodeAssignment::GenerateScript()
```

[Разбор связанной реализации](symbols-0386.md#sym-385074)

<a id="sym-396184"></a>

## UNiagaraNodeAssignment::InitializeScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 88 · prototype

```
void UNiagaraNodeAssignment::InitializeScript(UNiagaraScript * NewScript)
```

[Разбор связанной реализации](symbols-0386.md#sym-385078)

<a id="sym-396185"></a>

## UNiagaraNodeAssignment::CalculateScriptUsageBitmask

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 90 · prototype

```
int32 UNiagaraNodeAssignment::CalculateScriptUsageBitmask()
```

[Разбор связанной реализации](symbols-0386.md#sym-385082)

<a id="sym-396186"></a>

## UNiagaraNodeAssignment::RefreshTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 92 · prototype

```
void UNiagaraNodeAssignment::RefreshTitle()
```

[Разбор связанной реализации](symbols-0386.md#sym-385065)

<a id="sym-396187"></a>

## UNiagaraNodeAssignment::PostLoad_LWCFixup

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeAssignment.h, строка 94 · prototype

```
bool UNiagaraNodeAssignment::PostLoad_LWCFixup(int32 NiagaraVersion)
```

[Разбор связанной реализации](symbols-0386.md#sym-385070)

<a id="sym-396188"></a>

## UNiagaraNodeCustomHlsl::GetCustomHlsl

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 19 · prototype

```
const FString & UNiagaraNodeCustomHlsl::GetCustomHlsl() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385151)

<a id="sym-396189"></a>

## UNiagaraNodeCustomHlsl::SetCustomHlsl

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 20 · prototype

```
void UNiagaraNodeCustomHlsl::SetCustomHlsl(const FString & InCustomHlsl)
```

[Разбор связанной реализации](symbols-0386.md#sym-385152)

<a id="sym-396190"></a>

## UNiagaraNodeCustomHlsl::IsShaderCodeShown

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 22 · prototype

```
bool UNiagaraNodeCustomHlsl::IsShaderCodeShown() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385153)

<a id="sym-396191"></a>

## UNiagaraNodeCustomHlsl::SetShaderCodeShown

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 23 · prototype

```
void UNiagaraNodeCustomHlsl::SetShaderCodeShown(bool bInShown)
```

[Разбор связанной реализации](symbols-0386.md#sym-385154)

<a id="sym-396192"></a>

## UNiagaraNodeCustomHlsl::GetIncludeFilePaths

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 25 · prototype

```
void UNiagaraNodeCustomHlsl::GetIncludeFilePaths(TArray<FNiagaraCustomHlslInclude> & OutCustomHlslIncludeFilePaths) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385155)

<a id="sym-396193"></a>

## UNiagaraNodeCustomHlsl::CreateVisualWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 30 · prototype

```
TSharedPtr<SGraphNode> UNiagaraNodeCustomHlsl::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0386.md#sym-385156)

<a id="sym-396194"></a>

## UNiagaraNodeCustomHlsl::OnRenameNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 31 · prototype

```
void UNiagaraNodeCustomHlsl::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0386.md#sym-385157)

<a id="sym-396195"></a>

## UNiagaraNodeCustomHlsl::GetNodeTitleColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 32 · prototype

```
FLinearColor UNiagaraNodeCustomHlsl::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385160)

<a id="sym-396196"></a>

## UNiagaraNodeCustomHlsl::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 33 · prototype

```
FText UNiagaraNodeCustomHlsl::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385161)

<a id="sym-396197"></a>

## UNiagaraNodeCustomHlsl::GetHlslText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 35 · prototype

```
FText UNiagaraNodeCustomHlsl::GetHlslText() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385158)

<a id="sym-396198"></a>

## UNiagaraNodeCustomHlsl::OnCustomHlslTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 36 · prototype

```
void UNiagaraNodeCustomHlsl::OnCustomHlslTextCommitted(const FText & InText,ETextCommit::Type InType)
```

[Разбор связанной реализации](symbols-0386.md#sym-385159)

<a id="sym-396199"></a>

## UNiagaraNodeCustomHlsl::GetTokens

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 38 · prototype

```
bool UNiagaraNodeCustomHlsl::GetTokens(TArray<FStringView> & OutTokens,bool IncludeComments=true,bool IncludeWhitespace=true) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385164)

<a id="sym-396200"></a>

## UNiagaraNodeCustomHlsl::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 40 · prototype

```
void UNiagaraNodeCustomHlsl::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive=true,bool bFilterForCompilation=true) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385177)

<a id="sym-396201"></a>

## UNiagaraNodeCustomHlsl::GatherExternalDependencyData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 41 · prototype

```
void UNiagaraNodeCustomHlsl::GatherExternalDependencyData(ENiagaraScriptUsage InUsage,const FGuid & InUsageId,FNiagaraScriptHashCollector & HashCollector) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385179)

<a id="sym-396202"></a>

## UNiagaraNodeCustomHlsl::ReplaceExactMatchTokens

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 44 · prototype

```
uint32 UNiagaraNodeCustomHlsl::ReplaceExactMatchTokens(TArray<FString> & Tokens,FStringView SrcString,FStringView ReplaceString,bool bAllowNamespaceSeparation)
```

[Разбор связанной реализации](symbols-0386.md#sym-385180)

Комментарий исходника

```
Replace items in the tokens array if they start with the src string or optionally src string and a namespace delimiter
```

<a id="sym-396203"></a>

## UNiagaraNodeCustomHlsl::AllowNiagaraTypeForAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 46 · prototype

```
bool UNiagaraNodeCustomHlsl::AllowNiagaraTypeForAddPin(const FNiagaraTypeDefinition & InType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385181)

<a id="sym-396204"></a>

## UNiagaraNodeCustomHlsl::AllowNiagaraTypeForAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 47 · prototype

```
bool UNiagaraNodeCustomHlsl::AllowNiagaraTypeForAddPin(const FNiagaraTypeDefinition & InType,EEdGraphPinDirection InDirection) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385182)

<a id="sym-396205"></a>

## UNiagaraNodeCustomHlsl::ReferencesVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 49 · prototype

```
bool UNiagaraNodeCustomHlsl::ReferencesVariable(const FNiagaraVariableBase & InVar) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385183)

<a id="sym-396206"></a>

## UNiagaraNodeCustomHlsl::GetTokensFromString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 51 · prototype

```
bool UNiagaraNodeCustomHlsl::GetTokensFromString(const FString & InHlsl,TArray<FStringView> & OutTokens,bool IncludeComments=true,bool IncludeWhitespace=true)
```

[Разбор связанной реализации](symbols-0386.md#sym-385162)

<a id="sym-396207"></a>

## UNiagaraNodeCustomHlsl::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 53 · prototype

```
void UNiagaraNodeCustomHlsl::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0386.md#sym-385165)

<a id="sym-396208"></a>

## UNiagaraNodeCustomHlsl::InitAsCustomHlslDynamicInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 55 · prototype

```
void UNiagaraNodeCustomHlsl::InitAsCustomHlslDynamicInput(const FNiagaraTypeDefinition & OutputType)
```

[Разбор связанной реализации](symbols-0386.md#sym-385166)

<a id="sym-396209"></a>

## UNiagaraNodeCustomHlsl::CallsImpureDataInterfaceFunctions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 57 · prototype

```
bool UNiagaraNodeCustomHlsl::CallsImpureDataInterfaceFunctions() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385167)

<a id="sym-396210"></a>

## UNiagaraNodeCustomHlsl::AllowDynamicPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 60 · function

```
bool UNiagaraNodeCustomHlsl::AllowDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–60

```
60 Возвращает true
```

<a id="sym-396211"></a>

## UNiagaraNodeCustomHlsl::GetValidateDataInterfaces

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 61 · function

```
bool UNiagaraNodeCustomHlsl::GetValidateDataInterfaces() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-396212"></a>

## UNiagaraNodeCustomHlsl::VerifyEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 62 · prototype

```
bool UNiagaraNodeCustomHlsl::VerifyEditablePinName(const FText & InName,FText & OutErrorMessage,const UEdGraphPin * InGraphPinObj) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385170)

<a id="sym-396213"></a>

## UNiagaraNodeCustomHlsl::IsPinNameEditableUponCreation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 63 · prototype

```
bool UNiagaraNodeCustomHlsl::IsPinNameEditableUponCreation(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385168)

<a id="sym-396214"></a>

## UNiagaraNodeCustomHlsl::IsPinNameEditable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 64 · prototype

```
bool UNiagaraNodeCustomHlsl::IsPinNameEditable(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385169)

<a id="sym-396215"></a>

## UNiagaraNodeCustomHlsl::CommitEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 65 · prototype

```
bool UNiagaraNodeCustomHlsl::CommitEditablePinName(const FText & InName,UEdGraphPin * InGraphPinObj,bool bSuppressEvents=false)
```

[Разбор связанной реализации](symbols-0386.md#sym-385171)

<a id="sym-396216"></a>

## UNiagaraNodeCustomHlsl::CancelEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 66 · prototype

```
bool UNiagaraNodeCustomHlsl::CancelEditablePinName(const FText & InName,UEdGraphPin * InGraphPinObj)
```

[Разбор связанной реализации](symbols-0386.md#sym-385172)

<a id="sym-396217"></a>

## UNiagaraNodeCustomHlsl::CanModifyPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 68 · function

```
bool UNiagaraNodeCustomHlsl::CanModifyPin(const UEdGraphPin * Pin) const
```

Возвращает результат UNiagaraNodeWithDynamicPins::CanModifyPin с аргументами Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает UNiagaraNodeWithDynamicPins::CanModifyPin(Pin)
```

<a id="sym-396218"></a>

## UNiagaraNodeCustomHlsl::CanRenamePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 69 · function

```
bool UNiagaraNodeCustomHlsl::CanRenamePin(const UEdGraphPin * Pin) const
```

Возвращает результат UNiagaraNodeWithDynamicPins::CanRenamePin с аргументами Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает UNiagaraNodeWithDynamicPins::CanRenamePin(Pin)
```

<a id="sym-396219"></a>

## UNiagaraNodeCustomHlsl::CanRemovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 70 · function

```
bool UNiagaraNodeCustomHlsl::CanRemovePin(const UEdGraphPin * Pin) const
```

Возвращает результат UNiagaraNodeWithDynamicPins::CanRemovePin с аргументами Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает UNiagaraNodeWithDynamicPins::CanRemovePin(Pin)
```

<a id="sym-396220"></a>

## UNiagaraNodeCustomHlsl::CanMovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 71 · function

```
bool UNiagaraNodeCustomHlsl::CanMovePin(const UEdGraphPin * Pin,int32 DirectionToMove) const
```

Возвращает результат UNiagaraNodeWithDynamicPins::CanMovePin с аргументами Pin, DirectionToMove. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает UNiagaraNodeWithDynamicPins::CanMovePin(Pin, DirectionToMove)
```

<a id="sym-396221"></a>

## UNiagaraNodeCustomHlsl::OnNewTypedPinAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 74 · prototype

```
void UNiagaraNodeCustomHlsl::OnNewTypedPinAdded(UEdGraphPin * & NewPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385173)

Комментарий исходника

```
Called when a new typed pin is added by the user.
```

<a id="sym-396222"></a>

## UNiagaraNodeCustomHlsl::OnPinRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 77 · prototype

```
void UNiagaraNodeCustomHlsl::OnPinRenamed(UEdGraphPin * RenamedPin,const FString & OldPinName)
```

[Разбор связанной реализации](symbols-0386.md#sym-385174)

Комментарий исходника

```
Called when a pin is renamed.
```

<a id="sym-396223"></a>

## UNiagaraNodeCustomHlsl::RemoveDynamicPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 80 · prototype

```
void UNiagaraNodeCustomHlsl::RemoveDynamicPin(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385175)

Комментарий исходника

```
Removes a pin from this node with a transaction.
```

<a id="sym-396224"></a>

## UNiagaraNodeCustomHlsl::MoveDynamicPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 82 · prototype

```
void UNiagaraNodeCustomHlsl::MoveDynamicPin(UEdGraphPin * Pin,int32 DirectionToMove)
```

[Разбор связанной реализации](symbols-0386.md#sym-385176)

<a id="sym-396225"></a>

## UNiagaraNodeCustomHlsl::RebuildSignatureFromPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeCustomHlsl.h, строка 84 · prototype

```
void UNiagaraNodeCustomHlsl::RebuildSignatureFromPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385184)

<a id="sym-396226"></a>

## UNiagaraNodeDataSetBase::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeDataSetBase.h, строка 32 · prototype

```
void UNiagaraNodeDataSetBase::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0386.md#sym-385188)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-396227"></a>

## UNiagaraNodeDataSetBase::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeDataSetBase.h, строка 33 · prototype

```
void UNiagaraNodeDataSetBase::PostLoad()
```

[Разбор связанной реализации](symbols-0386.md#sym-385191)

<a id="sym-396228"></a>

## UNiagaraNodeDataSetBase::GetNodeTitleColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeDataSetBase.h, строка 37 · prototype

```
FLinearColor UNiagaraNodeDataSetBase::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385189)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-396229"></a>

## UNiagaraNodeDataSetBase::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeDataSetBase.h, строка 41 · prototype

```
bool UNiagaraNodeDataSetBase::RefreshFromExternalChanges()
```

[Разбор связанной реализации](symbols-0386.md#sym-385195)

Комментарий исходника

```
~ Begin UNiagaraNode Interface
```

<a id="sym-396230"></a>

## UNiagaraNodeDataSetBase::InitializeFromStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeDataSetBase.h, строка 44 · prototype

```
bool UNiagaraNodeDataSetBase::InitializeFromStruct(const UStruct * ReferenceStruct)
```

[Разбор связанной реализации](symbols-0386.md#sym-385186)

<a id="sym-396231"></a>

## UNiagaraNodeDataSetBase::AddParameterMapPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeDataSetBase.h, строка 47 · prototype

```
void UNiagaraNodeDataSetBase::AddParameterMapPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385190)

<a id="sym-396232"></a>

## UNiagaraNodeDataSetBase::InitializeFromStructInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeDataSetBase.h, строка 48 · prototype

```
bool UNiagaraNodeDataSetBase::InitializeFromStructInternal(const UStruct * PayloadStruct)
```

[Разбор связанной реализации](symbols-0386.md#sym-385187)

<a id="sym-396233"></a>

## UNiagaraNodeDataSetBase::IsSynchronizedWithStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeDataSetBase.h, строка 50 · prototype

```
bool UNiagaraNodeDataSetBase::IsSynchronizedWithStruct(bool bIgnoreConditionVar,FString * Issues,bool bLogIssues=true) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385193)

<a id="sym-396234"></a>

## UNiagaraNodeDataSetBase::SynchronizeWithStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeDataSetBase.h, строка 51 · prototype

```
bool UNiagaraNodeDataSetBase::SynchronizeWithStruct()
```

[Разбор связанной реализации](symbols-0386.md#sym-385197)

<a id="sym-396235"></a>

## UNiagaraNodeDataSetBase::GetSupportedNiagaraTypeDef

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeDataSetBase.h, строка 52 · prototype

```
bool UNiagaraNodeDataSetBase::GetSupportedNiagaraTypeDef(const FProperty * Property,FNiagaraTypeDefinition & TypeDef) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385196)

<a id="sym-396236"></a>

## FNiagaraPropagatedVariable::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 22 · function

```
FNiagaraPropagatedVariable::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 22–26

```
26 Пустое тело функции.
```

<a id="sym-396237"></a>

## FNiagaraPropagatedVariable::FNiagaraPropagatedVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 28 · function

```
FNiagaraPropagatedVariable::FNiagaraPropagatedVariable(FNiagaraVariable SwitchParameter)
```

AST · строки 28–28

```
28 Инициализирует — : SwitchParameter(SwitchParameter), PropagatedName(FString())
28 Пустое тело функции.
```

<a id="sym-396238"></a>

## FNiagaraPropagatedVariable::ToVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 37 · function

```
FNiagaraVariable FNiagaraPropagatedVariable::ToVariable() const
```

AST · строки 37–45

```
39 Объявляет — FNiagaraVariable Copy = SwitchParameter;
40 Если (!PropagatedName.IsEmpty())
42   Вызывает Copy.SetName(FName(*PropagatedName))
44 Возвращает Copy
```

<a id="sym-396239"></a>

## FNiagaraPropagatedVariable::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 47 · function

```
bool FNiagaraPropagatedVariable::operator ==(const FNiagaraPropagatedVariable & Other) const
```

Результат определяет оператор == для левого операнда SwitchParameter и правого операнда Other.SwitchParameter.

AST · строки 47–50

```
49 Возвращает SwitchParameter == Other.SwitchParameter
```

<a id="sym-396240"></a>

## UNiagaraNodeFunctionCall::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 59 · prototype

```
UNiagaraNodeFunctionCall::DECLARE_MULTICAST_DELEGATE(FOnInputsChanged)
```

Явное объявление · строки 59–59

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInputsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-396241"></a>

## UNiagaraNodeFunctionCall::HasValidScriptAndGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 101 · prototype

```
bool UNiagaraNodeFunctionCall::HasValidScriptAndGraph() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385308)

<a id="sym-396242"></a>

## UNiagaraNodeFunctionCall::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 104 · prototype

```
void UNiagaraNodeFunctionCall::PostLoad()
```

[Разбор связанной реализации](symbols-0386.md#sym-385266)

Комментарий исходника

```
Begin UObject interface
```

<a id="sym-396243"></a>

## UNiagaraNodeFunctionCall::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 105 · prototype

```
void UNiagaraNodeFunctionCall::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0386.md#sym-385276)

<a id="sym-396244"></a>

## UNiagaraNodeFunctionCall::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 109 · prototype

```
void UNiagaraNodeFunctionCall::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385289)

Комментарий исходника

```
~ Begin UNiagaraNode Interface
```

<a id="sym-396245"></a>

## UNiagaraNodeFunctionCall::GetReferencedAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 110 · prototype

```
UObject * UNiagaraNodeFunctionCall::GetReferencedAsset() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385291)

<a id="sym-396246"></a>

## UNiagaraNodeFunctionCall::OpenReferencedAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 111 · prototype

```
void UNiagaraNodeFunctionCall::OpenReferencedAsset() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385292)

<a id="sym-396247"></a>

## UNiagaraNodeFunctionCall::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 112 · prototype

```
bool UNiagaraNodeFunctionCall::RefreshFromExternalChanges()
```

[Разбор связанной реализации](symbols-0386.md#sym-385299)

<a id="sym-396248"></a>

## UNiagaraNodeFunctionCall::GetNumericOutputTypeSelectionMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 113 · prototype

```
ENiagaraNumericOutputTypeSelectionMode UNiagaraNodeFunctionCall::GetNumericOutputTypeSelectionMode() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385321)

<a id="sym-396249"></a>

## UNiagaraNodeFunctionCall::CanAddToGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 114 · prototype

```
bool UNiagaraNodeFunctionCall::CanAddToGraph(UNiagaraGraph * TargetGraph,FString & OutErrorMsg) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385283)

<a id="sym-396250"></a>

## UNiagaraNodeFunctionCall::GatherExternalDependencyData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 115 · prototype

```
void UNiagaraNodeFunctionCall::GatherExternalDependencyData(ENiagaraScriptUsage InUsage,const FGuid & InUsageId,FNiagaraScriptHashCollector & HashCollector) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385300)

<a id="sym-396251"></a>

## UNiagaraNodeFunctionCall::UpdateCompileHashForNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 116 · prototype

```
void UNiagaraNodeFunctionCall::UpdateCompileHashForNode(FSHA1 & HashState) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385301)

<a id="sym-396252"></a>

## UNiagaraNodeFunctionCall::GetNodeContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 117 · prototype

```
void UNiagaraNodeFunctionCall::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385303)

<a id="sym-396253"></a>

## UNiagaraNodeFunctionCall::CreateTitleRightWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 118 · prototype

```
TSharedRef<SWidget> UNiagaraNodeFunctionCall::CreateTitleRightWidget()
```

[Разбор связанной реализации](symbols-0386.md#sym-385304)

<a id="sym-396254"></a>

## UNiagaraNodeFunctionCall::UpdateReferencedStaticsHashForNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 121 · prototype

```
void UNiagaraNodeFunctionCall::UpdateReferencedStaticsHashForNode(FSHA1 & HashState) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385302)

<a id="sym-396255"></a>

## UNiagaraNodeFunctionCall::AutowireNewNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 124 · prototype

```
void UNiagaraNodeFunctionCall::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385322)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-396256"></a>

## UNiagaraNodeFunctionCall::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 125 · prototype

```
void UNiagaraNodeFunctionCall::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385277)

<a id="sym-396257"></a>

## UNiagaraNodeFunctionCall::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 126 · prototype

```
FText UNiagaraNodeFunctionCall::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385280)

<a id="sym-396258"></a>

## UNiagaraNodeFunctionCall::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 127 · prototype

```
FText UNiagaraNodeFunctionCall::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385281)

<a id="sym-396259"></a>

## UNiagaraNodeFunctionCall::GetNodeTitleColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 128 · prototype

```
FLinearColor UNiagaraNodeFunctionCall::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385282)

<a id="sym-396260"></a>

## UNiagaraNodeFunctionCall::IsDeprecated

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 131 · prototype

```
bool UNiagaraNodeFunctionCall::IsDeprecated() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385278)

Комментарий исходника

```
Returns true if this node is deprecated
```

<a id="sym-396261"></a>

## UNiagaraNodeFunctionCall::CollectAddPinActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 135 · prototype

```
void UNiagaraNodeFunctionCall::CollectAddPinActions(FNiagaraMenuActionCollector & Collector,UEdGraphPin * AddPin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385307)

Комментарий исходника

```
~ Begin UNiagaraNodeWithDynamicPins Interface
```

<a id="sym-396262"></a>

## UNiagaraNodeFunctionCall::UpdateInputNameBinding

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 139 · prototype

```
void UNiagaraNodeFunctionCall::UpdateInputNameBinding(const FGuid & BoundVariableGuid,const FName & BoundName)
```

[Разбор связанной реализации](symbols-0386.md#sym-385279)

Комментарий исходника

```
When overriding an input value, this updates which variable guid was bound to which input name, so it can be reassigned when the input is renamed.
```

<a id="sym-396263"></a>

## UNiagaraNodeFunctionCall::FindAutoBoundInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 141 · prototype

```
bool UNiagaraNodeFunctionCall::FindAutoBoundInput(const UNiagaraNodeInput * InputNode,const UEdGraphPin * PinToAutoBind,FNiagaraVariable & OutFoundVar,ENiagaraInputNodeUsage & OutNodeUsage) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385331)

<a id="sym-396264"></a>

## UNiagaraNodeFunctionCall::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 143 · prototype

```
void UNiagaraNodeFunctionCall::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive=true,bool bFilterForCompilation=true) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385309)

<a id="sym-396265"></a>

## UNiagaraNodeFunctionCall::ChangeScriptVersion

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 146 · prototype

```
void UNiagaraNodeFunctionCall::ChangeScriptVersion(FGuid NewScriptVersion,const FNiagaraScriptVersionUpgradeContext & UpgradeContext,bool bShowNotesInStack=false,bool bDeferOverridePinUpdate=false)
```

[Разбор связанной реализации](symbols-0386.md#sym-385311)

Комментарий исходника

```
if bDeferOverridePinUpdate is true then it is the caller's responsibility to call UpdateOverridePins()
```

<a id="sym-396266"></a>

## UNiagaraNodeFunctionCall::UpdateOverridePins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 147 · prototype

```
void UNiagaraNodeFunctionCall::UpdateOverridePins(const FNiagaraScriptVersionUpgradeContext & UpgradeContext)
```

[Разбор связанной реализации](symbols-0386.md#sym-385312)

<a id="sym-396267"></a>

## UNiagaraNodeFunctionCall::GetFunctionName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 149 · function

```
FString UNiagaraNodeFunctionCall::GetFunctionName() const
```

AST · строки 149–149

```
149 Возвращает FunctionDisplayName
```

<a id="sym-396268"></a>

## UNiagaraNodeFunctionCall::GetCalledGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 150 · prototype

```
UNiagaraGraph * UNiagaraNodeFunctionCall::GetCalledGraph() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385284)

<a id="sym-396269"></a>

## UNiagaraNodeFunctionCall::GetCalledUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 151 · prototype

```
ENiagaraScriptUsage UNiagaraNodeFunctionCall::GetCalledUsage() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385285)

<a id="sym-396270"></a>

## UNiagaraNodeFunctionCall::GetFunctionScriptSource

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 152 · prototype

```
UNiagaraScriptSource * UNiagaraNodeFunctionCall::GetFunctionScriptSource() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385286)

<a id="sym-396271"></a>

## UNiagaraNodeFunctionCall::GetScriptData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 153 · prototype

```
FVersionedNiagaraScriptData * UNiagaraNodeFunctionCall::GetScriptData() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385287)

<a id="sym-396272"></a>

## UNiagaraNodeFunctionCall::FindParameterMapDefaultValuePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 156 · prototype

```
UEdGraphPin * UNiagaraNodeFunctionCall::FindParameterMapDefaultValuePin(const FName VariableName,ENiagaraScriptUsage InParentUsage,FCompileConstantResolver ConstantResolver) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385313)

Комментарий исходника

```
Walk through the internal script graph for an ParameterMapGet nodes and see if any of them specify a default for VariableName.
```

<a id="sym-396273"></a>

## UNiagaraNodeFunctionCall::FindParameterMapDefaultValuePins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 157 · prototype

```
void UNiagaraNodeFunctionCall::FindParameterMapDefaultValuePins(TConstArrayView<FName> VariableNames,ENiagaraScriptUsage InParentUsage,const FCompileConstantResolver & ConstantResolver,TArrayView<UEdGraphPin * > DefaultPins)
```

[Разбор связанной реализации](symbols-0386.md#sym-385314)

<a id="sym-396274"></a>

## UNiagaraNodeFunctionCall::FindStaticSwitchInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 160 · prototype

```
UEdGraphPin * UNiagaraNodeFunctionCall::FindStaticSwitchInputPin(const FName & VariableName) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385315)

Комментарий исходника

```
Attempts to find the input pin for a static switch with the given name in the internal script graph. Returns nullptr if no such pin can be found.
```

<a id="sym-396275"></a>

## UNiagaraNodeFunctionCall::ContainsDebugSwitch

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 163 · prototype

```
bool UNiagaraNodeFunctionCall::ContainsDebugSwitch() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385316)

Комментарий исходника

```
checks to see if this called function contains any debug switches
```

<a id="sym-396276"></a>

## UNiagaraNodeFunctionCall::SuggestName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 167 · prototype

```
void UNiagaraNodeFunctionCall::SuggestName(FString SuggestedName,bool bForceSuggestion=false)
```

[Разбор связанной реализации](symbols-0386.md#sym-385317)

Комментарий исходника

```
Tries to rename this function call to a new name.  The actual name that gets applied might be different due to conflicts with existing
nodes with the same name.
```

<a id="sym-396277"></a>

## UNiagaraNodeFunctionCall::OnInputsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 169 · prototype

```
FOnInputsChanged & UNiagaraNodeFunctionCall::OnInputsChanged()
```

[Разбор связанной реализации](symbols-0386.md#sym-385318)

<a id="sym-396278"></a>

## UNiagaraNodeFunctionCall::FindPropagatedVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 171 · prototype

```
FNiagaraPropagatedVariable * UNiagaraNodeFunctionCall::FindPropagatedVariable(const FNiagaraVariable & Variable)
```

[Разбор связанной реализации](symbols-0386.md#sym-385319)

<a id="sym-396279"></a>

## UNiagaraNodeFunctionCall::RemovePropagatedVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 172 · prototype

```
void UNiagaraNodeFunctionCall::RemovePropagatedVariable(const FNiagaraVariable & Variable)
```

[Разбор связанной реализации](symbols-0386.md#sym-385320)

<a id="sym-396280"></a>

## UNiagaraNodeFunctionCall::CleanupPropagatedSwitchValues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 173 · prototype

```
void UNiagaraNodeFunctionCall::CleanupPropagatedSwitchValues()
```

[Разбор связанной реализации](symbols-0386.md#sym-385329)

<a id="sym-396281"></a>

## UNiagaraNodeFunctionCall::UpgradeDIFunctionCalls

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 176 · prototype

```
void UNiagaraNodeFunctionCall::UpgradeDIFunctionCalls()
```

[Разбор связанной реализации](symbols-0386.md#sym-385268)

Комментарий исходника

```
Does any automated data manipulated required to update DI function call nodes to the current version.
```

<a id="sym-396282"></a>

## UNiagaraNodeFunctionCall::CreateVisualWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 178 · prototype

```
TSharedPtr<SGraphNode> UNiagaraNodeFunctionCall::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0386.md#sym-385269)

<a id="sym-396283"></a>

## UNiagaraNodeFunctionCall::GetMessageStore

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 181 · function

```
FNiagaraMessageStore & UNiagaraNodeFunctionCall::GetMessageStore()
```

Границы Ctags · строки 181–181

```
181 Возвращает MessageStore
```

<a id="sym-396284"></a>

## UNiagaraNodeFunctionCall::GetDeprecatedCustomNotes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 184 · function

```
const TArray<FNiagaraStackMessage> & UNiagaraNodeFunctionCall::GetDeprecatedCustomNotes() const
```

Границы Ctags · строки 184–184

```
184 Возвращает StackMessages
```

<a id="sym-396285"></a>

## UNiagaraNodeFunctionCall::GetBoundPinGuidsByName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 186 · prototype

```
TArray<FGuid> UNiagaraNodeFunctionCall::GetBoundPinGuidsByName(FName InputName) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385294)

<a id="sym-396286"></a>

## UNiagaraNodeFunctionCall::AddOrphanedStaticSwitchPinForDataRetention

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 190 · prototype

```
void UNiagaraNodeFunctionCall::AddOrphanedStaticSwitchPinForDataRetention(FNiagaraVariableBase StaticSwitchVariable,const FString & StaticSwitchPinDefault)
```

[Разбор связанной реализации](symbols-0386.md#sym-385270)

Комментарий исходника

```
Adds a static switch pin to this function call node by variable id and sets it's default value using the supplied data and marks it as
orphaned. This allows a previously available static switch value to be retained on the node even if the the switch is no longer exposed.
```

<a id="sym-396287"></a>

## UNiagaraNodeFunctionCall::GetValidateDataInterfaces

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 192 · function

```
bool UNiagaraNodeFunctionCall::GetValidateDataInterfaces() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 192–192

```
192 Возвращает true
```

<a id="sym-396288"></a>

## UNiagaraNodeFunctionCall::RemoveAllDynamicPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 194 · prototype

```
void UNiagaraNodeFunctionCall::RemoveAllDynamicPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385271)

<a id="sym-396289"></a>

## UNiagaraNodeFunctionCall::GetDIClass

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 197 · prototype

```
UClass * UNiagaraNodeFunctionCall::GetDIClass() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385272)

Комментарий исходника

```
If this is a DI function call, return the UClass of the DI. returns null for non DI function calls.
```

<a id="sym-396290"></a>

## UNiagaraNodeFunctionCall::SetFunctionSpecifier

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 199 · prototype

```
void UNiagaraNodeFunctionCall::SetFunctionSpecifier(FName Key,FName Value)
```

[Разбор связанной реализации](symbols-0386.md#sym-385273)

<a id="sym-396291"></a>

## UNiagaraNodeFunctionCall::AddStaticSwitchInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 202 · prototype

```
UEdGraphPin * UNiagaraNodeFunctionCall::AddStaticSwitchInputPin(FNiagaraVariable Input)
```

[Разбор связанной реализации](symbols-0386.md#sym-385274)

<a id="sym-396292"></a>

## UNiagaraNodeFunctionCall::AllowDynamicPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 204 · function

```
bool UNiagaraNodeFunctionCall::AllowDynamicPins() const
```

AST · строки 204–204

```
204 Возвращает Signature.VariadicInput() || Signature.VariadicOutput()
```

<a id="sym-396293"></a>

## UNiagaraNodeFunctionCall::CanModifyPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 205 · prototype

```
bool UNiagaraNodeFunctionCall::CanModifyPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385275)

<a id="sym-396294"></a>

## UNiagaraNodeFunctionCall::CanRenamePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 206 · function

```
bool UNiagaraNodeFunctionCall::CanRenamePin(const UEdGraphPin * Pin) const
```

AST · строки 206–206

```
206 Возвращает AllowDynamicPins() && Super::CanRenamePin(Pin)
```

<a id="sym-396295"></a>

## UNiagaraNodeFunctionCall::CanRemovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 207 · function

```
bool UNiagaraNodeFunctionCall::CanRemovePin(const UEdGraphPin * Pin) const
```

AST · строки 207–207

```
207 Возвращает AllowDynamicPins() && Super::CanRemovePin(Pin)
```

<a id="sym-396296"></a>

## UNiagaraNodeFunctionCall::CanMovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 208 · function

```
bool UNiagaraNodeFunctionCall::CanMovePin(const UEdGraphPin * Pin,int32 DirectionToMove) const
```

AST · строки 208–208

```
208 Возвращает AllowDynamicPins() && Super::CanMovePin(Pin, DirectionToMove)
```

<a id="sym-396297"></a>

## UNiagaraNodeFunctionCall::OnNewTypedPinAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 210 · function

```
void UNiagaraNodeFunctionCall::OnNewTypedPinAdded(UEdGraphPin * & NewPin)
```

AST · строки 210–210

```
210 Вызывает Super::OnNewTypedPinAdded(NewPin)
210 Вызывает RefreshSignature()
```

<a id="sym-396298"></a>

## UNiagaraNodeFunctionCall::OnPinRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 211 · function

```
void UNiagaraNodeFunctionCall::OnPinRenamed(UEdGraphPin * RenamedPin,const FString & OldPinName)
```

AST · строки 211–211

```
211 Вызывает Super::OnPinRenamed(RenamedPin, OldPinName)
211 Вызывает RefreshSignature()
```

<a id="sym-396299"></a>

## UNiagaraNodeFunctionCall::RemoveDynamicPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 212 · function

```
void UNiagaraNodeFunctionCall::RemoveDynamicPin(UEdGraphPin * Pin)
```

AST · строки 212–212

```
212 Вызывает Super::RemoveDynamicPin(Pin)
212 Вызывает RefreshSignature()
```

<a id="sym-396300"></a>

## UNiagaraNodeFunctionCall::MoveDynamicPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 213 · function

```
void UNiagaraNodeFunctionCall::MoveDynamicPin(UEdGraphPin * Pin,int32 MoveAmount)
```

AST · строки 213–213

```
213 Вызывает Super::MoveDynamicPin(Pin, MoveAmount)
213 Вызывает RefreshSignature()
```

<a id="sym-396301"></a>

## UNiagaraNodeFunctionCall::RefreshSignature

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 215 · prototype

```
void UNiagaraNodeFunctionCall::RefreshSignature()
```

[Разбор связанной реализации](symbols-0386.md#sym-385323)

<a id="sym-396302"></a>

## UNiagaraNodeFunctionCall::IsBaseSignatureOfDataInterfaceFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 217 · prototype

```
bool UNiagaraNodeFunctionCall::IsBaseSignatureOfDataInterfaceFunction(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385325)

<a id="sym-396303"></a>

## UNiagaraNodeFunctionCall::ComputeNodeName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 220 · prototype

```
void UNiagaraNodeFunctionCall::ComputeNodeName(FString SuggestedName=FString (),bool bForceSuggestion=false)
```

[Разбор связанной реализации](symbols-0386.md#sym-385327)

Комментарий исходника

```
Resets the node name based on the referenced script or signature. Guaranteed unique within a given graph instance.
```

<a id="sym-396304"></a>

## UNiagaraNodeFunctionCall::SetPinAutoGeneratedDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 222 · prototype

```
void UNiagaraNodeFunctionCall::SetPinAutoGeneratedDefaultValue(UEdGraphPin & FunctionInputPin,UNiagaraNodeInput & FunctionScriptInputNode)
```

[Разбор связанной реализации](symbols-0386.md#sym-385328)

<a id="sym-396305"></a>

## UNiagaraNodeFunctionCall::IsValidPropagatedVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 224 · prototype

```
bool UNiagaraNodeFunctionCall::IsValidPropagatedVariable(const FNiagaraVariable & Variable) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385330)

<a id="sym-396306"></a>

## UNiagaraNodeFunctionCall::UpdateNodeErrorMessage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 226 · prototype

```
void UNiagaraNodeFunctionCall::UpdateNodeErrorMessage()
```

[Разбор связанной реализации](symbols-0386.md#sym-385293)

<a id="sym-396307"></a>

## UNiagaraNodeFunctionCall::FixupFunctionScriptVersion

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 228 · prototype

```
void UNiagaraNodeFunctionCall::FixupFunctionScriptVersion()
```

[Разбор связанной реализации](symbols-0386.md#sym-385295)

<a id="sym-396308"></a>

## UNiagaraNodeFunctionCall::UpdatePinTooltips

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 230 · prototype

```
void UNiagaraNodeFunctionCall::UpdatePinTooltips()
```

[Разбор связанной реализации](symbols-0386.md#sym-385297)

<a id="sym-396309"></a>

## UNiagaraNodeFunctionCall::UpdateStaticSwitchPinsWithPersistentGuids

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeFunctionCall.h, строка 232 · prototype

```
void UNiagaraNodeFunctionCall::UpdateStaticSwitchPinsWithPersistentGuids()
```

[Разбор связанной реализации](symbols-0386.md#sym-385298)

<a id="sym-396310"></a>

## FNiagaraInputExposureOptions::FNiagaraInputExposureOptions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 21 · function

```
GENERATED_USTRUCT_BODY () FNiagaraInputExposureOptions::FNiagaraInputExposureOptions()
```

AST · строки 21–26

```
22 Инициализирует — : bExposed(1) , bRequired(1) , bCanAutoBind(0) , bHidden(0)
26 Пустое тело функции.
```

<a id="sym-396311"></a>

## UNiagaraNodeInput::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 67 · prototype

```
void UNiagaraNodeInput::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0386.md#sym-385384)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-396312"></a>

## UNiagaraNodeInput::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 68 · prototype

```
void UNiagaraNodeInput::PostLoad()
```

[Разбор связанной реализации](symbols-0386.md#sym-385385)

<a id="sym-396313"></a>

## UNiagaraNodeInput::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 72 · prototype

```
void UNiagaraNodeInput::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385388)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-396314"></a>

## UNiagaraNodeInput::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 73 · prototype

```
FText UNiagaraNodeInput::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385389)

<a id="sym-396315"></a>

## UNiagaraNodeInput::GetNodeTitleColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 74 · prototype

```
FLinearColor UNiagaraNodeInput::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385394)

<a id="sym-396316"></a>

## UNiagaraNodeInput::AutowireNewNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 75 · prototype

```
void UNiagaraNodeInput::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385396)

<a id="sym-396317"></a>

## UNiagaraNodeInput::CreateVisualWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 76 · prototype

```
TSharedPtr<SGraphNode> UNiagaraNodeInput::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0386.md#sym-385393)

<a id="sym-396318"></a>

## UNiagaraNodeInput::OnRenameNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 77 · prototype

```
void UNiagaraNodeInput::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0386.md#sym-385392)

<a id="sym-396319"></a>

## UNiagaraNodeInput::NotifyInputTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 81 · prototype

```
void UNiagaraNodeInput::NotifyInputTypeChanged()
```

[Разбор связанной реализации](symbols-0386.md#sym-385397)

Комментарий исходника

```
Notifies the node that the type of it's input has been changed externally.
```

<a id="sym-396320"></a>

## UNiagaraNodeInput::NotifyExposureOptionsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 84 · prototype

```
void UNiagaraNodeInput::NotifyExposureOptionsChanged()
```

[Разбор связанной реализации](symbols-0386.md#sym-385398)

Комментарий исходника

```
Notifies the node that the exposure options have changed externally.
```

<a id="sym-396321"></a>

## UNiagaraNodeInput::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 86 · prototype

```
void UNiagaraNodeInput::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385399)

<a id="sym-396322"></a>

## UNiagaraNodeInput::IsExposed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 88 · function

```
bool UNiagaraNodeInput::IsExposed() const
```

AST · строки 88–88

```
88 Возвращает ExposureOptions.bExposed && Usage == ENiagaraInputNodeUsage::Parameter
```

<a id="sym-396323"></a>

## UNiagaraNodeInput::IsRequired

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 89 · function

```
bool UNiagaraNodeInput::IsRequired() const
```

AST · строки 89–89

```
89 Возвращает IsExposed() && ExposureOptions.bRequired
```

<a id="sym-396324"></a>

## UNiagaraNodeInput::IsHidden

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 90 · function

```
bool UNiagaraNodeInput::IsHidden() const
```

AST · строки 90–90

```
90 Возвращает IsExposed() && ExposureOptions.bHidden
```

<a id="sym-396325"></a>

## UNiagaraNodeInput::CanAutoBind

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 91 · function

```
bool UNiagaraNodeInput::CanAutoBind() const
```

AST · строки 91–91

```
91 Возвращает IsExposed() && ExposureOptions.bCanAutoBind
```

<a id="sym-396326"></a>

## UNiagaraNodeInput::ReferencesSameInput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 93 · prototype

```
bool UNiagaraNodeInput::ReferencesSameInput(UNiagaraNodeInput * Other) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385395)

<a id="sym-396327"></a>

## UNiagaraNodeInput::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 95 · prototype

```
void UNiagaraNodeInput::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive=true,bool bFilterForCompilation=true) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385386)

<a id="sym-396328"></a>

## UNiagaraNodeInput::UpdateFunctionAliasForContext

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 96 · prototype

```
void UNiagaraNodeInput::UpdateFunctionAliasForContext(FNiagaraGraphFunctionAliasContext & InOutFunctionAliasContext) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385387)

<a id="sym-396329"></a>

## UNiagaraNodeInput::GenerateUniqueName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 102 · prototype

```
FName UNiagaraNodeInput::GenerateUniqueName(const UNiagaraGraph * Graph,FName & ProposedName,ENiagaraInputNodeUsage Usage)
```

[Разбор связанной реализации](symbols-0386.md#sym-385391)

Комментарий исходника

```
Generate a unique name based off of the existing names in the system.
```

<a id="sym-396330"></a>

## UNiagaraNodeInput::GenerateNewSortPriority

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 105 · prototype

```
int32 UNiagaraNodeInput::GenerateNewSortPriority(const UNiagaraGraph * Graph,FName & ProposedName,ENiagaraInputNodeUsage Usage)
```

[Разбор связанной реализации](symbols-0386.md#sym-385390)

Комментарий исходника

```
Generate a unique sort index based off the existing nodes in the system.
```

<a id="sym-396331"></a>

## UNiagaraNodeInput::SortNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 108 · prototype

```
void UNiagaraNodeInput::SortNodes(TArray<UNiagaraNodeInput * > & InOutNodes)
```

[Разбор связанной реализации](symbols-0386.md#sym-385400)

Комментарий исходника

```
Given an array of nodes, sort them in place by their sort order, then lexicographically if the same.
```

<a id="sym-396332"></a>

## UNiagaraNodeInput::IsDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 110 · prototype

```
bool UNiagaraNodeInput::IsDataInterface() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385402)

<a id="sym-396333"></a>

## UNiagaraNodeInput::IsObjectAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 111 · prototype

```
bool UNiagaraNodeInput::IsObjectAsset() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385403)

<a id="sym-396334"></a>

## UNiagaraNodeInput::GetDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 113 · prototype

```
UNiagaraDataInterface * UNiagaraNodeInput::GetDataInterface() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385404)

<a id="sym-396335"></a>

## UNiagaraNodeInput::SetDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 114 · prototype

```
void UNiagaraNodeInput::SetDataInterface(UNiagaraDataInterface * InDataInterface)
```

[Разбор связанной реализации](symbols-0386.md#sym-385405)

<a id="sym-396336"></a>

## UNiagaraNodeInput::GetObjectAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 116 · prototype

```
TObjectPtr<UObject> UNiagaraNodeInput::GetObjectAsset() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385406)

<a id="sym-396337"></a>

## UNiagaraNodeInput::SetObjectAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 117 · prototype

```
void UNiagaraNodeInput::SetObjectAsset(TObjectPtr<UObject> Object)
```

[Разбор связанной реализации](symbols-0386.md#sym-385407)

<a id="sym-396338"></a>

## UNiagaraNodeInput::DataInterfaceChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 120 · prototype

```
void UNiagaraNodeInput::DataInterfaceChanged()
```

[Разбор связанной реализации](symbols-0386.md#sym-385408)

<a id="sym-396339"></a>

## UNiagaraNodeInput::ValidateDataInterface

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeInput.h, строка 121 · prototype

```
void UNiagaraNodeInput::ValidateDataInterface()
```

[Разбор связанной реализации](symbols-0386.md#sym-385409)

<a id="sym-396340"></a>

## UNiagaraNodeOp::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 51 · prototype

```
void UNiagaraNodeOp::PostLoad()
```

[Разбор связанной реализации](symbols-0386.md#sym-385419)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-396341"></a>

## UNiagaraNodeOp::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 55 · prototype

```
void UNiagaraNodeOp::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385411)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-396342"></a>

## UNiagaraNodeOp::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 56 · prototype

```
FText UNiagaraNodeOp::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385412)

<a id="sym-396343"></a>

## UNiagaraNodeOp::GetTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 57 · prototype

```
FText UNiagaraNodeOp::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385413)

<a id="sym-396344"></a>

## UNiagaraNodeOp::GetNodeTitleColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 58 · prototype

```
FLinearColor UNiagaraNodeOp::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385414)

<a id="sym-396345"></a>

## UNiagaraNodeOp::PinTypeChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 59 · prototype

```
void UNiagaraNodeOp::PinTypeChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385415)

<a id="sym-396346"></a>

## UNiagaraNodeOp::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 63 · prototype

```
void UNiagaraNodeOp::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385418)

Комментарий исходника

```
~ Begin UNiagaraNode Interface
```

<a id="sym-396347"></a>

## UNiagaraNodeOp::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 64 · prototype

```
bool UNiagaraNodeOp::RefreshFromExternalChanges()
```

[Разбор связанной реализации](symbols-0386.md#sym-385421)

<a id="sym-396348"></a>

## UNiagaraNodeOp::GetNumericOutputTypeSelectionMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 65 · prototype

```
ENiagaraNumericOutputTypeSelectionMode UNiagaraNodeOp::GetNumericOutputTypeSelectionMode() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385422)

<a id="sym-396349"></a>

## UNiagaraNodeOp::GenerateCompileHashForClassMembers

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 66 · prototype

```
bool UNiagaraNodeOp::GenerateCompileHashForClassMembers(const UClass * InClass,FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385423)

<a id="sym-396350"></a>

## UNiagaraNodeOp::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 67 · prototype

```
void UNiagaraNodeOp::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive=true,bool bFilterForCompilation=true) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385433)

<a id="sym-396351"></a>

## UNiagaraNodeOp::GetCompactTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 68 · prototype

```
FText UNiagaraNodeOp::GetCompactTitle() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385435)

<a id="sym-396352"></a>

## UNiagaraNodeOp::ShouldShowPinNamesInCompactMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 69 · prototype

```
bool UNiagaraNodeOp::ShouldShowPinNamesInCompactMode()
```

[Разбор связанной реализации](symbols-0386.md#sym-385436)

<a id="sym-396353"></a>

## UNiagaraNodeOp::GetCompactModeFontSizeOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 70 · prototype

```
TOptional<float> UNiagaraNodeOp::GetCompactModeFontSizeOverride() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385437)

<a id="sym-396354"></a>

## UNiagaraNodeOp::AllowNiagaraTypeForAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 74 · prototype

```
bool UNiagaraNodeOp::AllowNiagaraTypeForAddPin(const FNiagaraTypeDefinition & InType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385424)

Комментарий исходника

```
~ Begin UNiagaraNodeWithDynamicPins Interface
```

<a id="sym-396355"></a>

## UNiagaraNodeOp::PinConnectionListChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 75 · prototype

```
void UNiagaraNodeOp::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385434)

<a id="sym-396356"></a>

## UNiagaraNodeOp::OnPinRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 81 · prototype

```
void UNiagaraNodeOp::OnPinRemoved(UEdGraphPin * PinToRemove)
```

[Разбор связанной реализации](symbols-0386.md#sym-385426)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-396357"></a>

## UNiagaraNodeOp::AllowDynamicPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 85 · prototype

```
bool UNiagaraNodeOp::AllowDynamicPins() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385428)

Комментарий исходника

```
~ Begin UNiagaraNodeWithDynamicPins Interface
```

<a id="sym-396358"></a>

## UNiagaraNodeOp::CanMovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 86 · function

```
bool UNiagaraNodeOp::CanMovePin(const UEdGraphPin * Pin,int32 DirectionToMove) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 86–86

```
86 Возвращает false
```

<a id="sym-396359"></a>

## UNiagaraNodeOp::OnNewTypedPinAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 87 · prototype

```
void UNiagaraNodeOp::OnNewTypedPinAdded(UEdGraphPin * & NewPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385429)

<a id="sym-396360"></a>

## UNiagaraNodeOp::OnPinRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 88 · prototype

```
void UNiagaraNodeOp::OnPinRenamed(UEdGraphPin * RenamedPin,const FString & OldName)
```

[Разбор связанной реализации](symbols-0386.md#sym-385430)

<a id="sym-396361"></a>

## UNiagaraNodeOp::CanRemovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 89 · prototype

```
bool UNiagaraNodeOp::CanRemovePin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385431)

<a id="sym-396362"></a>

## UNiagaraNodeOp::OnPostSynchronizationInReallocatePins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 92 · prototype

```
void UNiagaraNodeOp::OnPostSynchronizationInReallocatePins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385416)

<a id="sym-396363"></a>

## UNiagaraNodeOp::ResolveCustomNumericType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 93 · prototype

```
FNiagaraTypeDefinition UNiagaraNodeOp::ResolveCustomNumericType(const TArray<FNiagaraTypeDefinition> & NonNumericInputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385417)

<a id="sym-396364"></a>

## UNiagaraNodeOp::HandleStaticInputPinUpgrade

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 95 · prototype

```
void UNiagaraNodeOp::HandleStaticInputPinUpgrade(UEdGraphPin * InputPin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385438)

<a id="sym-396365"></a>

## UNiagaraNodeOp::HandleStaticOutputPinUpgrade

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 96 · prototype

```
void UNiagaraNodeOp::HandleStaticOutputPinUpgrade()
```

[Разбор связанной реализации](symbols-0386.md#sym-385439)

<a id="sym-396366"></a>

## UNiagaraNodeOp::GetUniqueAdditionalPinName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOp.h, строка 99 · prototype

```
FName UNiagaraNodeOp::GetUniqueAdditionalPinName() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385432)

<a id="sym-396367"></a>

## UNiagaraNodeOutput::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 34 · prototype

```
void UNiagaraNodeOutput::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0386.md#sym-385441)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-396368"></a>

## UNiagaraNodeOutput::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 35 · prototype

```
void UNiagaraNodeOutput::PostLoad()
```

[Разбор связанной реализации](symbols-0386.md#sym-385460)

<a id="sym-396369"></a>

## UNiagaraNodeOutput::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 39 · prototype

```
void UNiagaraNodeOutput::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385451)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-396370"></a>

## UNiagaraNodeOutput::CanUserDeleteNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 40 · prototype

```
bool UNiagaraNodeOutput::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385452)

<a id="sym-396371"></a>

## UNiagaraNodeOutput::CanDuplicateNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 41 · prototype

```
bool UNiagaraNodeOutput::CanDuplicateNode() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385453)

<a id="sym-396372"></a>

## UNiagaraNodeOutput::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 42 · prototype

```
FText UNiagaraNodeOutput::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385454)

<a id="sym-396373"></a>

## UNiagaraNodeOutput::GetNodeTitleColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 43 · prototype

```
FLinearColor UNiagaraNodeOutput::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385455)

<a id="sym-396374"></a>

## UNiagaraNodeOutput::GetNodeContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 44 · prototype

```
void UNiagaraNodeOutput::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385450)

<a id="sym-396375"></a>

## UNiagaraNodeOutput::IncludeParentNodeContextMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 45 · function

```
bool UNiagaraNodeOutput::IncludeParentNodeContextMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-396376"></a>

## UNiagaraNodeOutput::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 48 · prototype

```
void UNiagaraNodeOutput::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive=true,bool bFilterForCompilation=true) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385459)

<a id="sym-396377"></a>

## UNiagaraNodeOutput::NotifyOutputVariablesChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 51 · prototype

```
void UNiagaraNodeOutput::NotifyOutputVariablesChanged()
```

[Разбор связанной реализации](symbols-0386.md#sym-385456)

Комментарий исходника

```
Notifies the node that it's output variables have been modified externally.
```

<a id="sym-396378"></a>

## UNiagaraNodeOutput::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 53 · prototype

```
void UNiagaraNodeOutput::Compile(FTranslator * Translator,TArray<int32> & OutputExpressions) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385458)

<a id="sym-396379"></a>

## UNiagaraNodeOutput::GetOutputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 54 · function

```
const TArray<FNiagaraVariable> & UNiagaraNodeOutput::GetOutputs() const
```

Границы Ctags · строки 54–54

```
54 Возвращает Outputs
```

<a id="sym-396380"></a>

## UNiagaraNodeOutput::GetUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 57 · function

```
ENiagaraScriptUsage UNiagaraNodeOutput::GetUsage() const
```

AST · строки 57–57

```
57 Возвращает ScriptType
```

<a id="sym-396381"></a>

## UNiagaraNodeOutput::SetUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 58 · function

```
void UNiagaraNodeOutput::SetUsage(ENiagaraScriptUsage InUsage)
```

Выполняет присваивание ScriptType из InUsage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–58

```
58 Записывает в ScriptType значение InUsage
```

<a id="sym-396382"></a>

## UNiagaraNodeOutput::GetUsageId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 61 · function

```
FGuid UNiagaraNodeOutput::GetUsageId() const
```

AST · строки 61–61

```
61 Возвращает ScriptTypeId
```

<a id="sym-396383"></a>

## UNiagaraNodeOutput::SetUsageId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 62 · function

```
void UNiagaraNodeOutput::SetUsageId(FGuid InId)
```

Выполняет присваивание ScriptTypeId из InId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–62

```
62 Записывает в ScriptTypeId значение InId
```

<a id="sym-396384"></a>

## UNiagaraNodeOutput::GetStackContextOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 65 · prototype

```
TOptional<FName> UNiagaraNodeOutput::GetStackContextOverride() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385446)

Комментарий исходника

```
Gets the Stack Context replacement name if it is different than the default for this stage. Note that this doesn't work in cloned graphs during translation, but will work in general editor evaluation.
```

<a id="sym-396385"></a>

## UNiagaraNodeOutput::GetAllStackContextOverrides

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 67 · prototype

```
TArray<FName> UNiagaraNodeOutput::GetAllStackContextOverrides() const
```

[Разбор связанной реализации](symbols-0386.md#sym-385445)

Комментарий исходника

```
Gets the Stack Context replacement names for the owning emitter if it is different than the default for this stage. Note that this doesn't work in cloned graphs during translation, but will work in general editor evaluation.
```

<a id="sym-396386"></a>

## UNiagaraNodeOutput::CompileInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 70 · prototype

```
int32 UNiagaraNodeOutput::CompileInputPin(FTranslator * Translator,UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385457)

<a id="sym-396387"></a>

## UNiagaraNodeOutput::RemoveOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 73 · prototype

```
void UNiagaraNodeOutput::RemoveOutputPin(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385442)

Комментарий исходника

```
Removes a pin from this node with a transaction.
```

<a id="sym-396388"></a>

## UNiagaraNodeOutput::GetPinNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 78 · prototype

```
FText UNiagaraNodeOutput::GetPinNameText(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385444)

Комментарий исходника

```
Gets the display text for a pin.
```

<a id="sym-396389"></a>

## UNiagaraNodeOutput::VerifyPinNameTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 80 · prototype

```
bool UNiagaraNodeOutput::VerifyPinNameTextChanged(const FText & InText,FText & OutErrorMessage,UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385447)

<a id="sym-396390"></a>

## UNiagaraNodeOutput::PinNameTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeOutput.h, строка 83 · prototype

```
void UNiagaraNodeOutput::PinNameTextCommitted(const FText & Text,ETextCommit::Type CommitType,UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0386.md#sym-385448)

Комментарий исходника

```
Called when a pin's name text is committed.
```

<a id="sym-396391"></a>

## UNiagaraNodeReadDataSet::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeReadDataSet.h, строка 20 · prototype

```
void UNiagaraNodeReadDataSet::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0386.md#sym-385674)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-396392"></a>

## UNiagaraNodeReadDataSet::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeReadDataSet.h, строка 21 · prototype

```
FText UNiagaraNodeReadDataSet::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385675)

<a id="sym-396393"></a>

## UNiagaraNodeReadDataSet::CanAddToGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeReadDataSet.h, строка 25 · prototype

```
bool UNiagaraNodeReadDataSet::CanAddToGraph(UNiagaraGraph * TargetGraph,FString & OutErrorMsg) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385676)

Комментарий исходника

```
~Begin UNiagaraGraph Interface
```

<a id="sym-396394"></a>

## UNiagaraNodeReadDataSet::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeReadDataSet.h, строка 28 · prototype

```
void UNiagaraNodeReadDataSet::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385677)

Комментарий исходника

```
~End UNiagaraGraph Interface
```

<a id="sym-396395"></a>

## UNiagaraNodeReadDataSet::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeReadDataSet.h, строка 30 · prototype

```
void UNiagaraNodeReadDataSet::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive=true,bool bFilterForCompilation=true) const
```

[Разбор связанной реализации](symbols-0386.md#sym-385678)

<a id="sym-396396"></a>

## DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 14 · prototype

```
DECLARE_DELEGATE_OneParam(FOnAddParameter,const FNiagaraVariable &)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAddParameter,const FNiagaraVariable &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-396397"></a>

## UNiagaraNodeWithDynamicPins::PinConnectionListChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 24 · prototype

```
void UNiagaraNodeWithDynamicPins::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0387.md#sym-386034)

Комментарий исходника

```
~ UEdGraphNode interface
```

<a id="sym-396398"></a>

## UNiagaraNodeWithDynamicPins::GetNodeContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 25 · prototype

```
void UNiagaraNodeWithDynamicPins::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386048)

<a id="sym-396399"></a>

## UNiagaraNodeWithDynamicPins::IncludeParentNodeContextMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 26 · function

```
bool UNiagaraNodeWithDynamicPins::IncludeParentNodeContextMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-396400"></a>

## UNiagaraNodeWithDynamicPins::RequestNewTypedPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 29 · prototype

```
UEdGraphPin * UNiagaraNodeWithDynamicPins::RequestNewTypedPin(EEdGraphPinDirection Direction,const FNiagaraTypeDefinition & Type,FName InName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386038)

Комментарий исходника

```
Requests a new pin be added to the node with the specified direction, type, and name.
```

<a id="sym-396401"></a>

## UNiagaraNodeWithDynamicPins::RequestNewTypedPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 32 · prototype

```
UEdGraphPin * UNiagaraNodeWithDynamicPins::RequestNewTypedPin(EEdGraphPinDirection Direction,const FNiagaraTypeDefinition & Type)
```

[Разбор связанной реализации](symbols-0387.md#sym-386037)

Комментарий исходника

```
Requests a new pin be added to the node with the specified direction and type.
```

<a id="sym-396402"></a>

## UNiagaraNodeWithDynamicPins::IsAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 35 · prototype

```
bool UNiagaraNodeWithDynamicPins::IsAddPin(const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0387.md#sym-386040)

Комментарий исходника

```
Helper to identify if a pin is an Add pin.
```

<a id="sym-396403"></a>

## UNiagaraNodeWithDynamicPins::IsExecPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 38 · prototype

```
bool UNiagaraNodeWithDynamicPins::IsExecPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386041)

Комментарий исходника

```
Helper to identify if a pin is an Add pin.
```

<a id="sym-396404"></a>

## UNiagaraNodeWithDynamicPins::AllowNiagaraTypeForAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 41 · prototype

```
bool UNiagaraNodeWithDynamicPins::AllowNiagaraTypeForAddPin(const FNiagaraTypeDefinition & InType) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386036)

Комментарий исходника

```
Determine whether or not a Niagara type is supported for an Add Pin possibility.
```

<a id="sym-396405"></a>

## UNiagaraNodeWithDynamicPins::AllowNiagaraTypeForAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 42 · function

```
bool UNiagaraNodeWithDynamicPins::AllowNiagaraTypeForAddPin(const FNiagaraTypeDefinition & InType,EEdGraphPinDirection InDirection) const
```

Возвращает результат AllowNiagaraTypeForAddPin с аргументами InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает AllowNiagaraTypeForAddPin(InType)
```

<a id="sym-396406"></a>

## UNiagaraNodeWithDynamicPins::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 45 · prototype

```
void UNiagaraNodeWithDynamicPins::AddParameter(FNiagaraVariable Parameter,TEnumAsByte<EEdGraphPinDirection> Direction)
```

[Разбор связанной реализации](symbols-0387.md#sym-386051)

Комментарий исходника

```
Request a new pin.
```

<a id="sym-396407"></a>

## UNiagaraNodeWithDynamicPins::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 46 · prototype

```
void UNiagaraNodeWithDynamicPins::AddParameter(const UNiagaraScriptVariable * ScriptVar,TEnumAsByte<EEdGraphPinDirection> Direction)
```

[Разбор связанной реализации](symbols-0387.md#sym-386053)

<a id="sym-396408"></a>

## UNiagaraNodeWithDynamicPins::AddParameterPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 47 · prototype

```
UEdGraphPin * UNiagaraNodeWithDynamicPins::AddParameterPin(FNiagaraVariable Parameter,TEnumAsByte<EEdGraphPinDirection> Direction)
```

[Разбор связанной реализации](symbols-0387.md#sym-386052)

<a id="sym-396409"></a>

## UNiagaraNodeWithDynamicPins::AddParameterPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 48 · prototype

```
UEdGraphPin * UNiagaraNodeWithDynamicPins::AddParameterPin(const UNiagaraScriptVariable * ScriptVar,TEnumAsByte<EEdGraphPinDirection> Direction)
```

[Разбор связанной реализации](symbols-0387.md#sym-386054)

<a id="sym-396410"></a>

## UNiagaraNodeWithDynamicPins::AddExistingParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 49 · prototype

```
void UNiagaraNodeWithDynamicPins::AddExistingParameter(FNiagaraVariable Parameter,const UEdGraphPin * AddPin)
```

[Разбор связанной реализации](symbols-0387.md#sym-386055)

<a id="sym-396411"></a>

## UNiagaraNodeWithDynamicPins::GetPinDirectionForNewParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 52 · function

```
EEdGraphPinDirection UNiagaraNodeWithDynamicPins::GetPinDirectionForNewParameters()
```

AST · строки 52–52

```
52 Возвращает EEdGraphPinDirection::EGPD_MAX
```

<a id="sym-396412"></a>

## UNiagaraNodeWithDynamicPins::CollectAddPinActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 55 · function

```
void UNiagaraNodeWithDynamicPins::CollectAddPinActions(FNiagaraMenuActionCollector & Collector,UEdGraphPin * AddPin) const
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-396413"></a>

## UNiagaraNodeWithDynamicPins::AllowDynamicPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 58 · function

```
bool UNiagaraNodeWithDynamicPins::AllowDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–58

```
58 Возвращает true
```

<a id="sym-396414"></a>

## UNiagaraNodeWithDynamicPins::CreateAddPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 61 · prototype

```
void UNiagaraNodeWithDynamicPins::CreateAddPin(EEdGraphPinDirection Direction)
```

[Разбор связанной реализации](symbols-0387.md#sym-386039)

Комментарий исходника

```
Creates an add pin on the node for the specified direction.
```

<a id="sym-396415"></a>

## UNiagaraNodeWithDynamicPins::OnNewTypedPinAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 64 · function

```
void UNiagaraNodeWithDynamicPins::OnNewTypedPinAdded(UEdGraphPin * & NewPin)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-396416"></a>

## UNiagaraNodeWithDynamicPins::VerifyEditablePinName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 68 · function

```
bool UNiagaraNodeWithDynamicPins::VerifyEditablePinName(const FText & InName,FText & OutErrorMessage,const UEdGraphPin * InGraphPinObj) const
```

AST · строки 68–68

```
68 Записывает в OutErrorMessage значение FText::GetEmpty()
68 Возвращает true
```

<a id="sym-396417"></a>

## UNiagaraNodeWithDynamicPins::OnPinRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 71 · function

```
void UNiagaraNodeWithDynamicPins::OnPinRenamed(UEdGraphPin * RenamedPin,const FString & OldPinName)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-396418"></a>

## UNiagaraNodeWithDynamicPins::CanRenamePinFromContextMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 73 · function

```
bool UNiagaraNodeWithDynamicPins::CanRenamePinFromContextMenu(const UEdGraphPin * Pin) const
```

Возвращает результат CanRenamePin с аргументами Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает CanRenamePin(Pin)
```

<a id="sym-396419"></a>

## UNiagaraNodeWithDynamicPins::CanModifyPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 76 · prototype

```
bool UNiagaraNodeWithDynamicPins::CanModifyPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386042)

Комментарий исходника

```
Called to determine if this node can modify a given pin at all.
```

<a id="sym-396420"></a>

## UNiagaraNodeWithDynamicPins::CanRenamePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 79 · prototype

```
bool UNiagaraNodeWithDynamicPins::CanRenamePin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386043)

Комментарий исходника

```
Called to determine if a pin can be renamed by the user.
```

<a id="sym-396421"></a>

## UNiagaraNodeWithDynamicPins::CanRemovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 82 · prototype

```
bool UNiagaraNodeWithDynamicPins::CanRemovePin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386044)

Комментарий исходника

```
Called to determine if a pin can be removed by the user.
```

<a id="sym-396422"></a>

## UNiagaraNodeWithDynamicPins::CanMovePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 85 · prototype

```
bool UNiagaraNodeWithDynamicPins::CanMovePin(const UEdGraphPin * Pin,int32 DirectionToMove) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386045)

Комментарий исходника

```
Called to determine if a pin can be moved by the user. Negative values for up, positive for down.
```

<a id="sym-396423"></a>

## UNiagaraNodeWithDynamicPins::RemoveDynamicPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 88 · prototype

```
void UNiagaraNodeWithDynamicPins::RemoveDynamicPin(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0387.md#sym-386056)

Комментарий исходника

```
Removes a pin from this node with a transaction.
```

<a id="sym-396424"></a>

## UNiagaraNodeWithDynamicPins::MoveDynamicPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 91 · prototype

```
void UNiagaraNodeWithDynamicPins::MoveDynamicPin(UEdGraphPin * Pin,int32 MoveAmount)
```

[Разбор связанной реализации](symbols-0387.md#sym-386046)

Комментарий исходника

```
Moves a pin among the pins of the same direction. Negative values for up, positive for down.
```

<a id="sym-396425"></a>

## UNiagaraNodeWithDynamicPins::OnVerifyTextChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 93 · function

```
bool UNiagaraNodeWithDynamicPins::OnVerifyTextChanged(const FText & NewText,FText & OutMessage)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 93–93

```
93 Возвращает true
```

<a id="sym-396426"></a>

## UNiagaraNodeWithDynamicPins::IsValidPinToCompile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 95 · prototype

```
bool UNiagaraNodeWithDynamicPins::IsValidPinToCompile(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386047)

<a id="sym-396427"></a>

## UNiagaraNodeWithDynamicPins::GetCompilationInputPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 97 · prototype

```
void UNiagaraNodeWithDynamicPins::GetCompilationInputPins(FPinCollectorArray & InputPins) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386062)

<a id="sym-396428"></a>

## UNiagaraNodeWithDynamicPins::GetCompilationOutputPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 98 · prototype

```
void UNiagaraNodeWithDynamicPins::GetCompilationOutputPins(FPinCollectorArray & OutputPins) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386063)

<a id="sym-396429"></a>

## UNiagaraNodeWithDynamicPins::GetPinNameText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 103 · prototype

```
FText UNiagaraNodeWithDynamicPins::GetPinNameText(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386057)

Комментарий исходника

```
Gets the display text for a pin.
```

<a id="sym-396430"></a>

## UNiagaraNodeWithDynamicPins::PinNameTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 106 · prototype

```
void UNiagaraNodeWithDynamicPins::PinNameTextCommitted(const FText & Text,ETextCommit::Type CommitType,UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0387.md#sym-386058)

Комментарий исходника

```
Called when a pin's name text is committed.
```

<a id="sym-396431"></a>

## UNiagaraNodeWithDynamicPins::RenameDynamicPinFromMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 108 · prototype

```
void UNiagaraNodeWithDynamicPins::RenameDynamicPinFromMenu(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0387.md#sym-386059)

<a id="sym-396432"></a>

## UNiagaraNodeWithDynamicPins::RemoveDynamicPinFromMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 110 · prototype

```
void UNiagaraNodeWithDynamicPins::RemoveDynamicPinFromMenu(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0387.md#sym-386060)

<a id="sym-396433"></a>

## UNiagaraNodeWithDynamicPins::MoveDynamicPinFromMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWithDynamicPins.h, строка 112 · prototype

```
void UNiagaraNodeWithDynamicPins::MoveDynamicPinFromMenu(UEdGraphPin * Pin,int32 DirectionToMove)
```

[Разбор связанной реализации](symbols-0387.md#sym-386061)

<a id="sym-396434"></a>

## UNiagaraNodeWriteDataSet::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWriteDataSet.h, строка 27 · prototype

```
void UNiagaraNodeWriteDataSet::PostLoad()
```

[Разбор связанной реализации](symbols-0387.md#sym-386071)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-396435"></a>

## UNiagaraNodeWriteDataSet::AllocateDefaultPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWriteDataSet.h, строка 31 · prototype

```
void UNiagaraNodeWriteDataSet::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0387.md#sym-386066)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-396436"></a>

## UNiagaraNodeWriteDataSet::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWriteDataSet.h, строка 32 · prototype

```
FText UNiagaraNodeWriteDataSet::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386069)

<a id="sym-396437"></a>

## UNiagaraNodeWriteDataSet::Compile

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWriteDataSet.h, строка 35 · prototype

```
void UNiagaraNodeWriteDataSet::Compile(FTranslator * Translator,TArray<int32> & Outputs) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386070)

<a id="sym-396438"></a>

## UNiagaraNodeWriteDataSet::BuildParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWriteDataSet.h, строка 37 · prototype

```
void UNiagaraNodeWriteDataSet::BuildParameterMapHistory(FNiagaraParameterMapHistoryBuilder & OutHistory,bool bRecursive=true,bool bFilterForCompilation=true) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386072)

<a id="sym-396439"></a>

## UNiagaraNodeWriteDataSet::CreateVisualWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWriteDataSet.h, строка 38 · prototype

```
TSharedPtr<SGraphNode> UNiagaraNodeWriteDataSet::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0387.md#sym-386067)

<a id="sym-396440"></a>

## UNiagaraNodeWriteDataSet::SynchronizeWithStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWriteDataSet.h, строка 39 · prototype

```
bool UNiagaraNodeWriteDataSet::SynchronizeWithStruct()
```

[Разбор связанной реализации](symbols-0387.md#sym-386068)

<a id="sym-396441"></a>

## UNiagaraNodeWriteDataSet::AddConditionPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraNodeWriteDataSet.h, строка 41 · prototype

```
void UNiagaraNodeWriteDataSet::AddConditionPin(int32 PinIndex=-1)
```

[Разбор связанной реализации](symbols-0387.md#sym-386065)

<a id="sym-396442"></a>

## TNiagaraSelection::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraObjectSelection.h, строка 12 · prototype

```
TNiagaraSelection::DECLARE_MULTICAST_DELEGATE(FOnSelectedObjectsChanged)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectedObjectsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-396443"></a>

## TNiagaraSelection::GetSelectedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraObjectSelection.h, строка 15 · function

```
const TSet<SelectedItemType> & TNiagaraSelection::GetSelectedObjects() const
```

Границы Ctags · строки 15–18

```
17 Возвращает SelectedObjects
```

<a id="sym-396444"></a>

## TNiagaraSelection::GetAdditionalSelectionInfo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraObjectSelection.h, строка 20 · function

```
const void * TNiagaraSelection::GetAdditionalSelectionInfo() const
```

AST · строки 20–23

```
22 Возвращает AdditionalSelectionInfo
```

<a id="sym-396445"></a>

## TNiagaraSelection::SetSelectedObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraObjectSelection.h, строка 26 · function

```
void TNiagaraSelection::SetSelectedObject(SelectedItemType SelectedObject,const void * InSelectionInfo)
```

AST · строки 26–40

```
28 Записывает в AdditionalSelectionInfo значение InSelectionInfo
29 Если (SelectedObjects.Num() == 1 && SelectedObjects.Contains(SelectedObject))
33   Вызывает OnSelectedObjectsChangedDelegate.Broadcast()
34   Завершает вызов без значения
37 Вызывает SelectedObjects.Empty()
38 Вызывает SelectedObjects.Add(SelectedObject)
39 Вызывает OnSelectedObjectsChangedDelegate.Broadcast()
```

<a id="sym-396446"></a>

## TNiagaraSelection::SetSelectedObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraObjectSelection.h, строка 43 · function

```
void TNiagaraSelection::SetSelectedObject(SelectedItemType SelectedObject)
```

Передаёт управление SetSelectedObject с аргументами SelectedObject, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает SetSelectedObject(SelectedObject, nullptr)
```

<a id="sym-396447"></a>

## TNiagaraSelection::SetSelectedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraObjectSelection.h, строка 49 · function

```
void TNiagaraSelection::SetSelectedObjects(const TSet<SelectedItemType> & InSelectedObjects)
```

AST · строки 49–58

```
51 Если (FNiagaraEditorUtilities::SetsMatch(SelectedObjects, InSelectedObjects) == false)
53   Вызывает SelectedObjects.Empty()
54   Записывает в AdditionalSelectionInfo значение nullptr
55   Записывает в SelectedObjects значение InSelectedObjects
56   Вызывает OnSelectedObjectsChangedDelegate.Broadcast()
```

<a id="sym-396448"></a>

## TNiagaraSelection::SetSelectedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraObjectSelection.h, строка 61 · function

```
void TNiagaraSelection::SetSelectedObjects(const TArray<SelectedItemType> & InSelectedObjects)
```

AST · строки 61–70

```
63 Если (FNiagaraEditorUtilities::ArrayMatchesSet(InSelectedObjects, SelectedObjects) == false)
65   Вызывает SelectedObjects.Empty()
66   Записывает в AdditionalSelectionInfo значение nullptr
67   Вызывает SelectedObjects.Append(InSelectedObjects)
68   Вызывает OnSelectedObjectsChangedDelegate.Broadcast()
```

<a id="sym-396449"></a>

## TNiagaraSelection::ClearSelectedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraObjectSelection.h, строка 73 · function

```
void TNiagaraSelection::ClearSelectedObjects()
```

AST · строки 73–81

```
75 Если (SelectedObjects.Num() > 0)
77   Вызывает SelectedObjects.Empty()
78   Записывает в AdditionalSelectionInfo значение nullptr
79   Вызывает OnSelectedObjectsChangedDelegate.Broadcast()
```

<a id="sym-396450"></a>

## TNiagaraSelection::OnSelectedObjectsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraObjectSelection.h, строка 84 · function

```
FOnSelectedObjectsChanged & TNiagaraSelection::OnSelectedObjectsChanged()
```

Границы Ctags · строки 84–87

```
86 Возвращает OnSelectedObjectsChangedDelegate
```

<a id="sym-396451"></a>

## TNiagaraSelection::Refresh

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraObjectSelection.h, строка 90 · function

```
void TNiagaraSelection::Refresh()
```

Передаёт управление OnSelectedObjectsChangedDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает OnSelectedObjectsChangedDelegate.Broadcast()
```

<a id="sym-396452"></a>

## FNiagaraObjectSelection::GetFirstSelectedObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraObjectSelection.h, строка 110 · function

```
UObject * FNiagaraObjectSelection::GetFirstSelectedObject() const
```

AST · строки 110–120

```
112 Перебор — for (const FWeakObjectPtr& Obj : SelectedObjects)
114   Если (Obj.IsValid())
116     Возвращает Obj.Get()
119 Возвращает nullptr
```

<a id="sym-396453"></a>

## FNiagaraObjectSelection::GetSelectedObjectsResolved

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraObjectSelection.h, строка 122 · function

```
TSet<UObject * > FNiagaraObjectSelection::GetSelectedObjectsResolved() const
```

AST · строки 122–133

```
124 Объявляет — TSet<UObject*> Objects;
125 Перебор — for (const FWeakObjectPtr& Obj : SelectedObjects)
127   Если (Obj.IsValid())
129     Вызывает Objects.Add(Obj.Get())
132 Возвращает Objects
```

<a id="sym-396454"></a>

## FNiagaraObjectSelection::SetSelectedObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraObjectSelection.h, строка 135 · function

```
void FNiagaraObjectSelection::SetSelectedObject(UObject * SelectedObject,const void * InSelectionInfo)
```

AST · строки 135–149

```
137 Записывает в AdditionalSelectionInfo значение InSelectionInfo
138 Если (SelectedObjects.Num() == 1 && SelectedObjects.Contains(SelectedObject))
142   Вызывает OnSelectedObjectsChangedDelegate.Broadcast()
143   Завершает вызов без значения
146 Вызывает SelectedObjects.Empty()
147 Вызывает SelectedObjects.Add(SelectedObject)
148 Вызывает OnSelectedObjectsChangedDelegate.Broadcast()
```

<a id="sym-396455"></a>

## FNiagaraObjectSelection::SetSelectedObject

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraObjectSelection.h, строка 152 · function

```
void FNiagaraObjectSelection::SetSelectedObject(UObject * SelectedObject)
```

Передаёт управление SetSelectedObject с аргументами SelectedObject, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает SetSelectedObject(SelectedObject, nullptr)
```

<a id="sym-396456"></a>

## FNiagaraObjectSelection::SetSelectedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraObjectSelection.h, строка 158 · function

```
void FNiagaraObjectSelection::SetSelectedObjects(const TSet<UObject * > & InSelectedObjects)
```

AST · строки 158–170

```
160 Если (FNiagaraEditorUtilities::SetsMatch(GetSelectedObjectsResolved(), InSelectedObjects) == false)
162   Вызывает SelectedObjects.Empty()
163   Записывает в AdditionalSelectionInfo значение nullptr
164   Перебор — for (UObject* Obj : InSelectedObjects)
166     Вызывает SelectedObjects.Add(Obj)
168   Вызывает OnSelectedObjectsChangedDelegate.Broadcast()
```

<a id="sym-396457"></a>

## FNiagaraObjectSelection::SetSelectedObjects

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraObjectSelection.h, строка 173 · function

```
void FNiagaraObjectSelection::SetSelectedObjects(const TArray<UObject * > & InSelectedObjects)
```

AST · строки 173–185

```
175 Если (FNiagaraEditorUtilities::ArrayMatchesSet(InSelectedObjects, GetSelectedObjectsResolved()) == false)
177   Вызывает SelectedObjects.Empty()
178   Записывает в AdditionalSelectionInfo значение nullptr
179   Перебор — for (UObject* Obj : InSelectedObjects)
181     Вызывает SelectedObjects.Add(Obj)
183   Вызывает OnSelectedObjectsChangedDelegate.Broadcast()
```

<a id="sym-396458"></a>

## UNiagaraOverviewNode::UNiagaraOverviewNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraOverviewNode.h, строка 15 · prototype

```
UNiagaraOverviewNode::UNiagaraOverviewNode()
```

[Разбор связанной реализации](symbols-0387.md#sym-386111)

<a id="sym-396459"></a>

## UNiagaraOverviewNode::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraOverviewNode.h, строка 16 · prototype

```
void UNiagaraOverviewNode::Initialize(UNiagaraSystem * InOwningSystem)
```

[Разбор связанной реализации](symbols-0387.md#sym-386113)

<a id="sym-396460"></a>

## UNiagaraOverviewNode::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraOverviewNode.h, строка 17 · prototype

```
void UNiagaraOverviewNode::Initialize(UNiagaraSystem * InOwningSystem,FGuid InEmitterHandleGuid)
```

[Разбор связанной реализации](symbols-0387.md#sym-386114)

<a id="sym-396461"></a>

## UNiagaraOverviewNode::UpdateStatus

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraOverviewNode.h, строка 18 · prototype

```
void UNiagaraOverviewNode::UpdateStatus()
```

[Разбор связанной реализации](symbols-0387.md#sym-386115)

<a id="sym-396462"></a>

## UNiagaraOverviewNode::GetEmitterHandleGuid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraOverviewNode.h, строка 19 · prototype

```
const FGuid UNiagaraOverviewNode::GetEmitterHandleGuid() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386116)

<a id="sym-396463"></a>

## UNiagaraOverviewNode::TryGetEmitterHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraOverviewNode.h, строка 20 · prototype

```
struct:FNiagaraEmitterHandle * UNiagaraOverviewNode::TryGetEmitterHandle() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386117)

<a id="sym-396464"></a>

## UNiagaraOverviewNode::GetNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraOverviewNode.h, строка 24 · prototype

```
FText UNiagaraOverviewNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386118)

Комментарий исходника

```
Gets the name of this node, shown in title bar
```

<a id="sym-396465"></a>

## UNiagaraOverviewNode::GetNodeTitleColor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraOverviewNode.h, строка 26 · prototype

```
FLinearColor UNiagaraOverviewNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386119)

<a id="sym-396466"></a>

## UNiagaraOverviewNode::CanUserDeleteNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraOverviewNode.h, строка 29 · prototype

```
bool UNiagaraOverviewNode::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386122)

Комментарий исходника

```
Whether or not this node can be deleted by user action
```

<a id="sym-396467"></a>

## UNiagaraOverviewNode::CanDuplicateNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraOverviewNode.h, строка 32 · prototype

```
bool UNiagaraOverviewNode::CanDuplicateNode() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386123)

Комментарий исходника

```
Whether or not this node can be safely duplicated (via copy/paste, etc...) in the graph
```

<a id="sym-396468"></a>

## UNiagaraOverviewNode::OnRenameNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraOverviewNode.h, строка 34 · prototype

```
void UNiagaraOverviewNode::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386124)

<a id="sym-396469"></a>

## UNiagaraOverviewNode::GetCanRenameNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraOverviewNode.h, строка 36 · prototype

```
bool UNiagaraOverviewNode::GetCanRenameNode() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386121)

<a id="sym-396470"></a>

## UNiagaraOverviewNode::GetNodeContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraOverviewNode.h, строка 38 · prototype

```
void UNiagaraOverviewNode::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386125)

<a id="sym-396471"></a>

## UNiagaraOverviewNode::CanCreateUnderSpecifiedSchema

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraOverviewNode.h, строка 40 · prototype

```
bool UNiagaraOverviewNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386130)

<a id="sym-396472"></a>

## UNiagaraOverviewNode::GetOwningSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraOverviewNode.h, строка 43 · prototype

```
UNiagaraSystem * UNiagaraOverviewNode::GetOwningSystem() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386131)

<a id="sym-396473"></a>

## UNiagaraOverviewNode::RequestRename

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraOverviewNode.h, строка 45 · function

```
void UNiagaraOverviewNode::RequestRename()
```

Выполняет присваивание bRenamePending из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–45

```
45 Записывает в bRenamePending значение true
```

<a id="sym-396474"></a>

## UNiagaraOverviewNode::RenameStarted

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraOverviewNode.h, строка 46 · function

```
void UNiagaraOverviewNode::RenameStarted()
```

Выполняет присваивание bRenamePending из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–46

```
46 Записывает в bRenamePending значение false
```

<a id="sym-396475"></a>

## UNiagaraOverviewNode::IsRenamePending

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraOverviewNode.h, строка 47 · function

```
bool UNiagaraOverviewNode::IsRenamePending() const
```

AST · строки 47–47

```
47 Возвращает bRenamePending
```

<a id="sym-396476"></a>

## UNiagaraParameterCollectionFactoryNew::FactoryCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterCollectionFactoryNew.h, строка 16 · prototype

```
UObject * UNiagaraParameterCollectionFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0387.md#sym-386133)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-396477"></a>

## UNiagaraParameterCollectionInstanceFactoryNew::FactoryCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterCollectionFactoryNew.h, строка 28 · prototype

```
UObject * UNiagaraParameterCollectionInstanceFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0387.md#sym-386135)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-396478"></a>

## FParameterDefinitionsBindingNameSubscription::FParameterDefinitionsBindingNameSubscription

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 34 · function

```
FParameterDefinitionsBindingNameSubscription::FParameterDefinitionsBindingNameSubscription()
```

AST · строки 34–37

```
35 Инициализирует — : SubscribedParameterDefinitions(nullptr) , BindingNameSubscriptions(TArray<FScriptVarBindingNameSubscription>())
37 Пустое тело функции.
```

<a id="sym-396479"></a>

## UNiagaraParameterDefinitions::UNiagaraParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 56 · prototype

```
UNiagaraParameterDefinitions::UNiagaraParameterDefinitions(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0387.md#sym-386136)

<a id="sym-396480"></a>

## UNiagaraParameterDefinitions::~UNiagaraParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 57 · prototype

```
UNiagaraParameterDefinitions::~UNiagaraParameterDefinitions()
```

[Разбор связанной реализации](symbols-0387.md#sym-386137)

<a id="sym-396481"></a>

## UNiagaraParameterDefinitions::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 60 · prototype

```
void UNiagaraParameterDefinitions::PostLoad()
```

[Разбор связанной реализации](symbols-0387.md#sym-386138)

Комментарий исходника

```
~ UObject Interface
```

<a id="sym-396482"></a>

## UNiagaraParameterDefinitions::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 61 · prototype

```
void UNiagaraParameterDefinitions::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0387.md#sym-386139)

<a id="sym-396483"></a>

## UNiagaraParameterDefinitions::AddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 64 · prototype

```
void UNiagaraParameterDefinitions::AddParameter(const FNiagaraVariable & NewVariable)
```

[Разбор связанной реализации](symbols-0387.md#sym-386140)

<a id="sym-396484"></a>

## UNiagaraParameterDefinitions::HasParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 65 · prototype

```
bool UNiagaraParameterDefinitions::HasParameter(const FNiagaraVariable & Variable)
```

[Разбор связанной реализации](symbols-0387.md#sym-386141)

<a id="sym-396485"></a>

## UNiagaraParameterDefinitions::FindOrAddParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 66 · prototype

```
void UNiagaraParameterDefinitions::FindOrAddParameter(const FNiagaraVariable & Variable)
```

[Разбор связанной реализации](symbols-0387.md#sym-386143)

<a id="sym-396486"></a>

## UNiagaraParameterDefinitions::RemoveParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 67 · prototype

```
void UNiagaraParameterDefinitions::RemoveParameter(const FNiagaraVariable & VariableToRemove)
```

[Разбор связанной реализации](symbols-0387.md#sym-386145)

<a id="sym-396487"></a>

## UNiagaraParameterDefinitions::RenameParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 68 · prototype

```
void UNiagaraParameterDefinitions::RenameParameter(const FNiagaraVariable & VariableToRename,const FName NewName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386147)

<a id="sym-396488"></a>

## UNiagaraParameterDefinitions::GetParametersConst

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 69 · prototype

```
const TArray<UNiagaraScriptVariable * > & UNiagaraParameterDefinitions::GetParametersConst() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386149)

<a id="sym-396489"></a>

## UNiagaraParameterDefinitions::GetChangeIdHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 70 · prototype

```
int32 UNiagaraParameterDefinitions::GetChangeIdHash() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386150)

<a id="sym-396490"></a>

## UNiagaraParameterDefinitions::GetParameterIds

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 71 · prototype

```
TSet<FGuid> UNiagaraParameterDefinitions::GetParameterIds() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386151)

<a id="sym-396491"></a>

## UNiagaraParameterDefinitions::GetScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 76 · prototype

```
UNiagaraScriptVariable * UNiagaraParameterDefinitions::GetScriptVariable(const FNiagaraVariable & Var)
```

[Разбор связанной реализации](symbols-0387.md#sym-386152)

Комментарий исходника

```
Getters for script variables. 
 NOTE: These public getters are implemented to support details views. Editing UNiagaraScriptVariable definitions publicly should be done via the add/remove/rename interface otherwise.
```

<a id="sym-396492"></a>

## UNiagaraParameterDefinitions::GetScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 77 · prototype

```
UNiagaraScriptVariable * UNiagaraParameterDefinitions::GetScriptVariable(const FGuid & ScriptVarId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386154)

<a id="sym-396493"></a>

## UNiagaraParameterDefinitions::SubscribeBindingNameToExternalParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 80 · prototype

```
void UNiagaraParameterDefinitions::SubscribeBindingNameToExternalParameterDefinitions(UNiagaraParameterDefinitions * NewParameterDefinitions,const FGuid & ExternalScriptVarId,const FGuid & InternalScriptVarId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386156)

Комментарий исходника

```
~ Begin Subscribed ParameterDefinitions methods
```

<a id="sym-396494"></a>

## UNiagaraParameterDefinitions::UnsubscribeBindingNameFromExternalParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 81 · prototype

```
void UNiagaraParameterDefinitions::UnsubscribeBindingNameFromExternalParameterDefinitions(const FGuid & InternalScriptVarToUnsubscribeId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386159)

<a id="sym-396495"></a>

## UNiagaraParameterDefinitions::SynchronizeWithSubscribedParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 84 · prototype

```
void UNiagaraParameterDefinitions::SynchronizeWithSubscribedParameterDefinitions()
```

[Разбор связанной реализации](symbols-0387.md#sym-386160)

Комментарий исходника

```
Synchronize all parameter names in subscribed external parameter libraries to local parameters.
```

<a id="sym-396496"></a>

## UNiagaraParameterDefinitions::GetAvailableParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 87 · prototype

```
TArray<UNiagaraParameterDefinitions * > UNiagaraParameterDefinitions::GetAvailableParameterDefinitions(bool bSkipSubscribedParameterDefinitions) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386162)

Комментарий исходника

```
Get all parameter libraries under the editor and niagara packages, along with those that are in the same package as the UObject this viewmodel is editing.
```

<a id="sym-396497"></a>

## UNiagaraParameterDefinitions::NotifyParameterDefinitionsChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 90 · prototype

```
void UNiagaraParameterDefinitions::NotifyParameterDefinitionsChanged()
```

[Разбор связанной реализации](symbols-0387.md#sym-386166)

<a id="sym-396498"></a>

## UNiagaraParameterDefinitions::GetIsPromotedToTopInAddMenus

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 92 · function

```
bool UNiagaraParameterDefinitions::GetIsPromotedToTopInAddMenus() const
```

AST · строки 92–92

```
92 Возвращает bPromoteToTopInAddMenus
```

<a id="sym-396499"></a>

## UNiagaraParameterDefinitions::GetMenuSortOrder

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 94 · function

```
int32 UNiagaraParameterDefinitions::GetMenuSortOrder() const
```

AST · строки 94–94

```
94 Возвращает MenuSortOrder
```

<a id="sym-396500"></a>

## UNiagaraParameterDefinitions::GetSubscribedParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitions.h, строка 97 · prototype

```
const TArray<UNiagaraParameterDefinitions * > UNiagaraParameterDefinitions::GetSubscribedParameterDefinitions() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386165)

<a id="sym-396501"></a>

## UNiagaraParameterDefinitionsFactory::FactoryCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterDefinitionsFactory.h, строка 16 · prototype

```
UObject * UNiagaraParameterDefinitionsFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0387.md#sym-386168)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-396502"></a>

## FCompileConstantResolver::FCompileConstantResolver

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 27 · function

```
FCompileConstantResolver::FCompileConstantResolver()
```

AST · строки 27–27

```
27 Инициализирует — : Emitter(FVersionedNiagaraEmitter()), System(nullptr), Translator(nullptr), Usage(ENiagaraScriptUsage::Function), DebugState(ENiagaraFunctionDebugState::NoDebug)
27 Пустое тело функции.
```

<a id="sym-396503"></a>

## FCompileConstantResolver::FCompileConstantResolver

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 28 · function

```
FCompileConstantResolver::FCompileConstantResolver(const FVersionedNiagaraEmitter & Emitter,ENiagaraScriptUsage Usage,ENiagaraFunctionDebugState DebugState=ENiagaraFunctionDebugState::NoDebug)
```

AST · строки 28–28

```
28 Инициализирует — : Emitter(Emitter), System(nullptr), Translator(nullptr), Usage(Usage), DebugState(DebugState)
28 Пустое тело функции.
```

<a id="sym-396504"></a>

## FCompileConstantResolver::FCompileConstantResolver

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 29 · function

```
FCompileConstantResolver::FCompileConstantResolver(const UNiagaraSystem * System,ENiagaraScriptUsage Usage,ENiagaraFunctionDebugState DebugState=ENiagaraFunctionDebugState::NoDebug)
```

AST · строки 29–29

```
29 Инициализирует — : Emitter(FVersionedNiagaraEmitter()), System(System), Translator(nullptr), Usage(Usage), DebugState(DebugState)
29 Пустое тело функции.
```

<a id="sym-396505"></a>

## FCompileConstantResolver::FCompileConstantResolver

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 30 · function

```
FCompileConstantResolver::FCompileConstantResolver(const FNiagaraHlslTranslator * Translator,ENiagaraFunctionDebugState DebugState=ENiagaraFunctionDebugState::NoDebug)
```

AST · строки 30–30

```
30 Инициализирует — : Emitter(FVersionedNiagaraEmitter()), System(nullptr), Translator(Translator), Usage(ENiagaraScriptUsage::Function), DebugState(DebugState)
30 Пустое тело функции.
```

<a id="sym-396506"></a>

## FCompileConstantResolver::GetEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 32 · function

```
const UNiagaraEmitter * FCompileConstantResolver::GetEmitter() const
```

AST · строки 32–32

```
32 Возвращает Emitter.Emitter
```

<a id="sym-396507"></a>

## FCompileConstantResolver::GetSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 33 · function

```
const UNiagaraSystem * FCompileConstantResolver::GetSystem() const
```

AST · строки 33–33

```
33 Возвращает System
```

<a id="sym-396508"></a>

## FCompileConstantResolver::GetTranslator

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 34 · function

```
const FNiagaraHlslTranslator * FCompileConstantResolver::GetTranslator() const
```

AST · строки 34–34

```
34 Возвращает Translator
```

<a id="sym-396509"></a>

## FCompileConstantResolver::GetUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 35 · function

```
ENiagaraScriptUsage FCompileConstantResolver::GetUsage() const
```

AST · строки 35–35

```
35 Возвращает Usage
```

<a id="sym-396510"></a>

## FCompileConstantResolver::GetDebugState

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 36 · function

```
ENiagaraFunctionDebugState FCompileConstantResolver::GetDebugState() const
```

AST · строки 36–36

```
36 Возвращает DebugState
```

<a id="sym-396511"></a>

## FCompileConstantResolver::ResolveConstant

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 38 · prototype

```
bool FCompileConstantResolver::ResolveConstant(FNiagaraVariable & OutConstant) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386306)

<a id="sym-396512"></a>

## FCompileConstantResolver::CalculateDebugState

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 40 · prototype

```
ENiagaraFunctionDebugState FCompileConstantResolver::CalculateDebugState() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386307)

<a id="sym-396513"></a>

## FCompileConstantResolver::WithDebugState

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 41 · prototype

```
FCompileConstantResolver FCompileConstantResolver::WithDebugState(ENiagaraFunctionDebugState InDebugState) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386308)

<a id="sym-396514"></a>

## FCompileConstantResolver::WithUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 42 · prototype

```
FCompileConstantResolver FCompileConstantResolver::WithUsage(ENiagaraScriptUsage ScriptUsage) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386309)

<a id="sym-396515"></a>

## FCompileConstantResolver::AsEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 43 · prototype

```
FCompileConstantResolver FCompileConstantResolver::AsEmitter(const FVersionedNiagaraEmitter & InEmitter) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386310)

<a id="sym-396516"></a>

## FCompileConstantResolver::BuildTypeHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 48 · prototype

```
uint32 FCompileConstantResolver::BuildTypeHash() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386311)

Комментарий исходника

```
returns a hash of the data that is used when resolving constants using this resolver.  The specific
Emitter/System/Translator shouldn't be included but the values that it might use from those objects
should be
```

<a id="sym-396517"></a>

## TModuleScopedPin::TModuleScopedPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 61 · prototype

```
TModuleScopedPin::TModuleScopedPin()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-396518"></a>

## TModuleScopedPin::TModuleScopedPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 62 · function

```
TModuleScopedPin::TModuleScopedPin(const PinType * InPin,FName InName=NAME_None)
```

AST · строки 62–65

```
63 Инициализирует — : Pin(InPin) , ModuleName(InName)
65 Пустое тело функции.
```

<a id="sym-396519"></a>

## TModuleScopedPin::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 67 · function

```
bool TModuleScopedPin::operator ==(const TModuleScopedPin & Rhs) const
```

AST · строки 67–70

```
69 Возвращает Pin == Rhs.Pin && ModuleName == Rhs.ModuleName
```

<a id="sym-396520"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 75 · function

```
uint32 GetTypeHash(const TModuleScopedPin & ScopedPin)
```

AST · строки 75–78

```
77 Возвращает GetTypeHash(TTuple<const PinType*, FName>(ScopedPin.Pin, ScopedPin.ModuleName))
```

<a id="sym-396521"></a>

## FGraphTraversalHandle::FGraphTraversalHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 84 · function

```
FGraphTraversalHandle::FGraphTraversalHandle()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-396522"></a>

## FGraphTraversalHandle::FGraphTraversalHandle

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 85 · function

```
FGraphTraversalHandle::FGraphTraversalHandle(const TArray<FGuid> & InputPath,TArray<FString> InFriendlyPath)
```

AST · строки 85–85

```
85 Инициализирует — : Path(InputPath), FriendlyPath(InFriendlyPath)
85 Пустое тело функции.
```

<a id="sym-396523"></a>

## FGraphTraversalHandle::Append

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 87 · function

```
void FGraphTraversalHandle::Append(const FGuid & Guid,const FString & FriendlyName)
```

AST · строки 87–91

```
89 Вызывает FriendlyPath.Add(FriendlyName)
90 Вызывает Path.Add(Guid)
```

<a id="sym-396524"></a>

## FGraphTraversalHandle::PushNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 93 · prototype

```
void FGraphTraversalHandle::PushNode(const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-0387.md#sym-386171)

<a id="sym-396525"></a>

## FGraphTraversalHandle::PushNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 94 · prototype

```
void FGraphTraversalHandle::PushNode(const FNiagaraCompilationNode * Node)
```

[Разбор связанной реализации](symbols-0387.md#sym-386172)

<a id="sym-396526"></a>

## FGraphTraversalHandle::PopNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 95 · prototype

```
void FGraphTraversalHandle::PopNode()
```

[Разбор связанной реализации](symbols-0387.md#sym-386175)

<a id="sym-396527"></a>

## FGraphTraversalHandle::PushPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 97 · prototype

```
void FGraphTraversalHandle::PushPin(const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0387.md#sym-386173)

<a id="sym-396528"></a>

## FGraphTraversalHandle::PushPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 98 · prototype

```
void FGraphTraversalHandle::PushPin(const FNiagaraCompilationPin * Pin)
```

[Разбор связанной реализации](symbols-0387.md#sym-386174)

<a id="sym-396529"></a>

## FGraphTraversalHandle::PopPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 99 · prototype

```
void FGraphTraversalHandle::PopPin()
```

[Разбор связанной реализации](symbols-0387.md#sym-386176)

<a id="sym-396530"></a>

## FGraphTraversalHandle::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 101 · function

```
bool FGraphTraversalHandle::operator ==(const FGraphTraversalHandle & Rhs) const
```

Результат определяет оператор == для левого операнда Path и правого операнда Rhs.Path.

AST · строки 101–104

```
103 Возвращает Path == Rhs.Path
```

<a id="sym-396531"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 106 · function

```
uint32 GetTypeHash(const FGraphTraversalHandle & Ref)
```

AST · строки 106–112

```
108 Объявляет — uint32 Value = 0;
109 Цикл — for (int32 i = 0; i < Ref.Path.Num(); i++)
110   Записывает в Value значение HashCombine(Value, GetTypeHash(Ref.Path[i]))
111 Возвращает Value
```

<a id="sym-396532"></a>

## FGraphTraversalHandle::ToString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 114 · function

```
FString FGraphTraversalHandle::ToString(bool bVerbose=false) const
```

AST · строки 114–127

```
116 Объявляет — FString Output;
117 Перебор — for (const FString& Str : FriendlyPath)
118   Обновляет Output операцией += с TEXT("/") + Str
120 Если (bVerbose)
122   Обновляет Output операцией += с " GUID: "
123   Перебор — for (const FGuid& Guid : Path)
124     Обновляет Output операцией += с TEXT("/") + Guid.ToString()
126 Возвращает Output
```

<a id="sym-396533"></a>

## FNiagaraParameterUtilities::GetNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 147 · prototype

```
FString FNiagaraParameterUtilities::GetNamespace(const FNiagaraVariable & InVar,bool bIncludeDelimiter=true)
```

[Разбор связанной реализации](symbols-0387.md#sym-386180)

Комментарий исходника

```
Get the first namespace entry for this variable. Optionally includes the trailing period.
```

<a id="sym-396534"></a>

## FNiagaraParameterUtilities::ResolveEmitterAlias

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 150 · prototype

```
FName FNiagaraParameterUtilities::ResolveEmitterAlias(const FName & InName,const FString & InAlias)
```

[Разбор связанной реализации](symbols-0387.md#sym-386196)

<a id="sym-396535"></a>

## FNiagaraParameterUtilities::ResolveAsBasicAttribute

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 156 · prototype

```
FNiagaraVariable FNiagaraParameterUtilities::ResolveAsBasicAttribute(const FNiagaraVariable & InVar,bool bSanitizeInput=true)
```

[Разбор связанной реализации](symbols-0387.md#sym-386198)

Комментарий исходника

```
Remove the Particles namespace if it exists.
```

<a id="sym-396536"></a>

## FNiagaraParameterUtilities::BasicAttributeToNamespacedAttribute

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 162 · prototype

```
FNiagaraVariable FNiagaraParameterUtilities::BasicAttributeToNamespacedAttribute(const FNiagaraVariable & InVar,bool bSanitizeInput=true)
```

[Разбор связанной реализации](symbols-0387.md#sym-386199)

Комментарий исходника

```
Reverses ResolveAsBasicAttribute.
```

<a id="sym-396537"></a>

## FNiagaraParameterUtilities::VariableToNamespacedVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 166 · prototype

```
FNiagaraVariable FNiagaraParameterUtilities::VariableToNamespacedVariable(const FNiagaraVariable & InVar,FString Namespace)
```

[Разбор связанной реализации](symbols-0387.md#sym-386200)

Комментарий исходника

```
Prepends the namespace string to the variable name.
```

<a id="sym-396538"></a>

## FNiagaraParameterUtilities::IsAliasedModuleParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 172 · prototype

```
bool FNiagaraParameterUtilities::IsAliasedModuleParameter(const FNiagaraVariable & InVar)
```

[Разбор связанной реализации](symbols-0387.md#sym-386202)

Комментарий исходника

```
Does this parameter start with the "Module" namespace? Note that the emitter namespace is an alias
for all non-funcion/module script types and will be specialized to the function call node's name using the module.
```

<a id="sym-396539"></a>

## FNiagaraParameterUtilities::IsAliasedEmitterParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 178 · prototype

```
bool FNiagaraParameterUtilities::IsAliasedEmitterParameter(const FNiagaraVariable & InVar)
```

[Разбор связанной реализации](symbols-0387.md#sym-386203)

Комментарий исходника

```
Does this parameter start with the "Emitter" namespace? Note that the emitter namespace is an alias
for Emitter and System script types and will be specialized to the name of that specific emitter.
```

<a id="sym-396540"></a>

## FNiagaraParameterUtilities::IsAliasedEmitterParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 179 · prototype

```
bool FNiagaraParameterUtilities::IsAliasedEmitterParameter(const FString & InVarName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386204)

<a id="sym-396541"></a>

## FNiagaraParameterUtilities::IsSystemParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 181 · prototype

```
bool FNiagaraParameterUtilities::IsSystemParameter(const FNiagaraVariable & InVar)
```

[Разбор связанной реализации](symbols-0387.md#sym-386205)

Комментарий исходника

```
Is this parameter in the special "System" namespace?
```

<a id="sym-396542"></a>

## FNiagaraParameterUtilities::IsEngineParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 183 · prototype

```
bool FNiagaraParameterUtilities::IsEngineParameter(const FNiagaraVariable & InVar)
```

[Разбор связанной реализации](symbols-0387.md#sym-386206)

Комментарий исходника

```
Is this parameter in the special "Engine" namespace?
```

<a id="sym-396543"></a>

## FNiagaraParameterUtilities::IsPerInstanceEngineParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 185 · prototype

```
bool FNiagaraParameterUtilities::IsPerInstanceEngineParameter(const FNiagaraVariable & InVar,const FString & EmitterAlias)
```

[Разбор связанной реализации](symbols-0387.md#sym-386207)

Комментарий исходника

```
* Is per instance engine parameter.
```

<a id="sym-396544"></a>

## FNiagaraParameterUtilities::IsUserParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 186 · prototype

```
bool FNiagaraParameterUtilities::IsUserParameter(const FNiagaraVariable & InVar)
```

[Разбор связанной реализации](symbols-0387.md#sym-386208)

<a id="sym-396545"></a>

## FNiagaraParameterUtilities::IsRapidIterationParameter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 187 · prototype

```
bool FNiagaraParameterUtilities::IsRapidIterationParameter(const FNiagaraVariable & InVar)
```

[Разбор связанной реализации](symbols-0387.md#sym-386209)

<a id="sym-396546"></a>

## FNiagaraParameterUtilities::SplitRapidIterationParameterName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 188 · prototype

```
bool FNiagaraParameterUtilities::SplitRapidIterationParameterName(const FNiagaraVariable & InVar,ENiagaraScriptUsage InUsage,FString & EmitterName,FString & FunctionCallName,FString & InputName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386210)

<a id="sym-396547"></a>

## FNiagaraParameterUtilities::MakeSafeNamespaceString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 191 · prototype

```
FString FNiagaraParameterUtilities::MakeSafeNamespaceString(const FString & InStr)
```

[Разбор связанной реализации](symbols-0387.md#sym-386197)

Комментарий исходника

```
Take an input string and make it hlsl safe.
```

<a id="sym-396548"></a>

## FNiagaraParameterUtilities::IsInNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 194 · prototype

```
bool FNiagaraParameterUtilities::IsInNamespace(const FNiagaraVariableBase & InVar,const FString & Namespace)
```

[Разбор связанной реализации](symbols-0387.md#sym-386201)

Комментарий исходника

```
Does the variable start with this namespace?
```

<a id="sym-396549"></a>

## FNiagaraParameterUtilities::GetValidNamespacesForReading

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 196 · prototype

```
void FNiagaraParameterUtilities::GetValidNamespacesForReading(const UNiagaraScript * InScript,TArray<FString> & OutputNamespaces)
```

[Разбор связанной реализации](symbols-0387.md#sym-386178)

<a id="sym-396550"></a>

## FNiagaraParameterUtilities::GetValidNamespacesForReading

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 197 · prototype

```
void FNiagaraParameterUtilities::GetValidNamespacesForReading(ENiagaraScriptUsage InScriptUsage,int32 InUsageBitmask,TArray<FString> & OutputNamespaces)
```

[Разбор связанной реализации](symbols-0387.md#sym-386179)

<a id="sym-396551"></a>

## FNiagaraParameterUtilities::IsValidNamespaceForReading

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 198 · prototype

```
bool FNiagaraParameterUtilities::IsValidNamespaceForReading(ENiagaraScriptUsage InScriptUsage,int32 InUsageBitmask,FString Namespace)
```

[Разбор связанной реализации](symbols-0387.md#sym-386181)

<a id="sym-396552"></a>

## FNiagaraParameterUtilities::IsWrittenToScriptUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 199 · prototype

```
bool FNiagaraParameterUtilities::IsWrittenToScriptUsage(const FNiagaraVariable & InVar,ENiagaraScriptUsage InUsage,bool bAllowDataInterfaces)
```

[Разбор связанной реализации](symbols-0387.md#sym-386225)

<a id="sym-396553"></a>

## FNiagaraParameterUtilities::IsExportableExternalConstant

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 202 · prototype

```
bool FNiagaraParameterUtilities::IsExportableExternalConstant(const FNiagaraVariable & InVar,const UNiagaraScript * InScript)
```

[Разбор связанной реализации](symbols-0387.md#sym-386228)

Комментарий исходника

```
Are we required to export this variable as an external constant?
```

<a id="sym-396554"></a>

## FNiagaraParameterUtilities::IsExternalConstantNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 205 · prototype

```
bool FNiagaraParameterUtilities::IsExternalConstantNamespace(const FNiagaraVariable & InVar,const UNiagaraScript * InScript,const FGuid & VersionGuid)
```

[Разбор связанной реализации](symbols-0387.md#sym-386230)

Комментарий исходника

```
Does this variable belong in a namespace that needs to come in as an external constant to this script?
```

<a id="sym-396555"></a>

## FNiagaraParameterUtilities::IsExternalConstantNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 206 · prototype

```
bool FNiagaraParameterUtilities::IsExternalConstantNamespace(const FNiagaraVariable & InVar,ENiagaraScriptUsage InUsage,int32 InUsageBitmask)
```

[Разбор связанной реализации](symbols-0387.md#sym-386229)

<a id="sym-396556"></a>

## FNiagaraParameterUtilities::MoveToExternalConstantNamespaceVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 209 · prototype

```
FNiagaraVariable FNiagaraParameterUtilities::MoveToExternalConstantNamespaceVariable(const FNiagaraVariable & InVar,const UNiagaraScript * InScript)
```

[Разбор связанной реализации](symbols-0387.md#sym-386227)

Комментарий исходника

```
Take a non-namespaced variable and move it to an appropriate external constant namespace for this script type.
```

<a id="sym-396557"></a>

## FNiagaraParameterUtilities::MoveToExternalConstantNamespaceVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 210 · prototype

```
FNiagaraVariable FNiagaraParameterUtilities::MoveToExternalConstantNamespaceVariable(const FNiagaraVariable & InVar,ENiagaraScriptUsage InUsage)
```

[Разбор связанной реализации](symbols-0387.md#sym-386226)

<a id="sym-396558"></a>

## FNiagaraParameterUtilities::IsAttribute

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 214 · prototype

```
bool FNiagaraParameterUtilities::IsAttribute(const FNiagaraVariableBase & InVar)
```

[Разбор связанной реализации](symbols-0387.md#sym-386211)

Комментарий исходника

```
Does this parameter start with the "Particles" namespace?
```

<a id="sym-396559"></a>

## FNiagaraParameterUtilities::IsInitialValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 217 · prototype

```
bool FNiagaraParameterUtilities::IsInitialValue(const FNiagaraVariableBase & InVar)
```

[Разбор связанной реализации](symbols-0387.md#sym-386216)

Комментарий исходника

```
Does this parameter contain the "Initial" namespace as one of its intermediate namespaces?
```

<a id="sym-396560"></a>

## FNiagaraParameterUtilities::IsInitialName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 220 · prototype

```
bool FNiagaraParameterUtilities::IsInitialName(const FName & InVariableName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386215)

Комментарий исходника

```
Does this variable name contain the "Initial" namespace as one of its intermediate namespaces?
```

<a id="sym-396561"></a>

## FNiagaraParameterUtilities::IsPreviousValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 223 · prototype

```
bool FNiagaraParameterUtilities::IsPreviousValue(const FNiagaraVariableBase & InVar)
```

[Разбор связанной реализации](symbols-0387.md#sym-386218)

Комментарий исходника

```
Does this parameter contain the "Previous" namespace as one of its intermediate namespaces?
```

<a id="sym-396562"></a>

## FNiagaraParameterUtilities::IsPreviousName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 226 · prototype

```
bool FNiagaraParameterUtilities::IsPreviousName(const FName & InVariableName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386217)

Комментарий исходника

```
Does this variable name contain the "Previous" namespace as one of its intermediate namespaces?
```

<a id="sym-396563"></a>

## FNiagaraParameterUtilities::GetSourceForInitialValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 229 · prototype

```
FNiagaraVariable FNiagaraParameterUtilities::GetSourceForInitialValue(const FNiagaraVariable & InVar)
```

[Разбор связанной реализации](symbols-0387.md#sym-386219)

Комментарий исходника

```
Does this parameter contain the "Initial" namespace as one of its intermediate namespaces? If so, remove the "Initial" namespace and return the original value.
```

<a id="sym-396564"></a>

## FNiagaraParameterUtilities::GetSourceForInitialValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 232 · prototype

```
FName FNiagaraParameterUtilities::GetSourceForInitialValue(const FName & InVariableName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386220)

Комментарий исходника

```
Does this parameter contain the "Initial" namespace as one of its intermediate namespaces? If so, remove the "Initial" namespace and return the original value.
```

<a id="sym-396565"></a>

## FNiagaraParameterUtilities::GetSourceForPreviousValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 235 · prototype

```
FNiagaraVariable FNiagaraParameterUtilities::GetSourceForPreviousValue(const FNiagaraVariable & InVar)
```

[Разбор связанной реализации](symbols-0387.md#sym-386221)

Комментарий исходника

```
Does this parameter contain the "Previous" namespace as one of its intermediate namespaces? If so, remove the "Previous" namespace and return the original value.
```

<a id="sym-396566"></a>

## FNiagaraParameterUtilities::GetSourceForPreviousValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 238 · prototype

```
FName FNiagaraParameterUtilities::GetSourceForPreviousValue(const FName & InVariableName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386222)

Комментарий исходника

```
Does this parameter contain the "Previous" namespace as one of its intermediate namespaces? If so, remove the "Previous" namespace and return the original value.
```

<a id="sym-396567"></a>

## FNiagaraParameterUtilities::ConvertVariableToRapidIterationConstantName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 240 · prototype

```
FNiagaraVariable FNiagaraParameterUtilities::ConvertVariableToRapidIterationConstantName(FNiagaraVariable InVar,const TCHAR * InEmitterName,ENiagaraScriptUsage InUsage)
```

[Разбор связанной реализации](symbols-0387.md#sym-386232)

<a id="sym-396568"></a>

## TNiagaraParameterMapHistory::TNiagaraParameterMapHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 260 · prototype

```
TNiagaraParameterMapHistory::TNiagaraParameterMapHistory()
```

[Разбор связанной реализации](symbols-0387.md#sym-386177)

<a id="sym-396569"></a>

## TNiagaraParameterMapHistory::RegisterConstantPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 315 · prototype

```
void TNiagaraParameterMapHistory::RegisterConstantPin(const FGraphTraversalHandle & InTraversalPath,const FPin * InPin,const FString & InValue)
```

[Разбор связанной реализации](symbols-0387.md#sym-386183)

<a id="sym-396570"></a>

## TNiagaraParameterMapHistory::IsVariableFromCustomIterationNamespaceOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 317 · prototype

```
bool TNiagaraParameterMapHistory::IsVariableFromCustomIterationNamespaceOverride(const FNiagaraVariable & InVar) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386234)

<a id="sym-396571"></a>

## TNiagaraParameterMapHistory::RegisterParameterMapPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 322 · prototype

```
int32 TNiagaraParameterMapHistory::RegisterParameterMapPin(const FPin * Pin)
```

[Разбор связанной реализации](symbols-0387.md#sym-386182)

Комментарий исходника

```
Called in a depth-first traversal to identify a given Niagara Parameter Map pin that was touched during traversal.
```

<a id="sym-396572"></a>

## TNiagaraParameterMapHistory::RegisterConstantVariableWrite

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 324 · prototype

```
void TNiagaraParameterMapHistory::RegisterConstantVariableWrite(const FString & InValue,int32 InVarIdx,bool bIsSettingDefault,bool bIsLinkNotValue)
```

[Разбор связанной реализации](symbols-0387.md#sym-386184)

<a id="sym-396573"></a>

## TNiagaraParameterMapHistory::BeginNodeVisitation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 326 · prototype

```
uint32 TNiagaraParameterMapHistory::BeginNodeVisitation(const FNode * Node)
```

[Разбор связанной реализации](symbols-0387.md#sym-386185)

<a id="sym-396574"></a>

## TNiagaraParameterMapHistory::EndNodeVisitation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 327 · prototype

```
void TNiagaraParameterMapHistory::EndNodeVisitation(uint32 IndexFromBeginNode)
```

[Разбор связанной реализации](symbols-0387.md#sym-386186)

<a id="sym-396575"></a>

## TNiagaraParameterMapHistory::FindVariableByName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 332 · prototype

```
int32 TNiagaraParameterMapHistory::FindVariableByName(const FName & VariableName,bool bAllowPartialMatch=false) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386187)

Комментарий исходника

```
Find a variable by name with no concern for type.
```

<a id="sym-396576"></a>

## TNiagaraParameterMapHistory::FindVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 337 · prototype

```
int32 TNiagaraParameterMapHistory::FindVariable(const FName & VariableName,const FNiagaraTypeDefinition & Type) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386189)

Комментарий исходника

```
Find a variable by both name and type.
```

<a id="sym-396577"></a>

## TNiagaraParameterMapHistory::AddExternalVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 343 · prototype

```
int32 TNiagaraParameterMapHistory::AddExternalVariable(const FNiagaraVariable & InVar)
```

[Разбор связанной реализации](symbols-0387.md#sym-386193)

Комментарий исходника

```
Add a variable outside the normal get/set node paradigm.
```

<a id="sym-396578"></a>

## TNiagaraParameterMapHistory::GetOriginalPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 348 · prototype

```
const FPin * TNiagaraParameterMapHistory::GetOriginalPin() const
```

Комментарий исходника

```
Get the pin that added the parameter map to the graph.
```

<a id="sym-396579"></a>

## TNiagaraParameterMapHistory::GetFinalPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 353 · prototype

```
const FPin * TNiagaraParameterMapHistory::GetFinalPin() const
```

Комментарий исходника

```
Get the output pin that we traced to build this history object.
```

<a id="sym-396580"></a>

## TNiagaraParameterMapHistory::IsPrimaryDataSetOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 357 · prototype

```
bool TNiagaraParameterMapHistory::IsPrimaryDataSetOutput(const FNiagaraVariableBase & InVar,const UNiagaraScript * InScript,bool bAllowDataInterfaces=false,bool bAllowStatics=false) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386223)

Комментарий исходника

```
Called to determine if a given variable should be output from a script. It is not static as it requires the overall context to include emitter namespaces visited for system scripts.
```

<a id="sym-396581"></a>

## TNiagaraParameterMapHistory::IsPrimaryDataSetOutput

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 358 · prototype

```
bool TNiagaraParameterMapHistory::IsPrimaryDataSetOutput(const FNiagaraVariableBase & InVar,ENiagaraScriptUsage InUsage,bool bAllowDataInterfaces=false,bool bAllowStatics=false) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386224)

<a id="sym-396582"></a>

## TNiagaraParameterMapHistory::GetFinalOutputNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 361 · prototype

```
const FOutputNode * TNiagaraParameterMapHistory::GetFinalOutputNode() const
```

Комментарий исходника

```
Get the output node associated with this graph.
```

<a id="sym-396583"></a>

## TNiagaraParameterMapHistory::AddVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 366 · prototype

```
int32 TNiagaraParameterMapHistory::AddVariable(const FNiagaraVariable & InVar,const FNiagaraVariable & InAliasedVar,FName ModuleName,const FPin * InPin,TOptional<FNiagaraVariableMetaData> InMetaData=TOptional<FNiagaraVariableMetaData> ())
```

[Разбор связанной реализации](symbols-0387.md#sym-386192)

Комментарий исходника

```
Helper to add a variable to the known list for a parameter map.
```

<a id="sym-396584"></a>

## TNiagaraParameterMapHistory::GetDefaultValuePin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 369 · prototype

```
const FInputPin * TNiagaraParameterMapHistory::GetDefaultValuePin(int32 VarIdx) const
```

Комментарий исходника

```
Get the default value for this variable.
```

<a id="sym-396585"></a>

## TNiagaraParameterMapHistory::ShouldIgnoreVariableDefault

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 371 · prototype

```
bool TNiagaraParameterMapHistory::ShouldIgnoreVariableDefault(const FNiagaraVariable & Var) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386233)

<a id="sym-396586"></a>

## TNiagaraParameterMapHistory::ConditionalUpdateAliasedVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 373 · prototype

```
void TNiagaraParameterMapHistory::ConditionalUpdateAliasedVariable(int32 VariableIndex,const FNiagaraVariableBase & InAliasedVar)
```

[Разбор связанной реализации](symbols-0387.md#sym-386191)

<a id="sym-396587"></a>

## TNiagaraParameterMapHistoryBuilder::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 391 · prototype

```
TNiagaraParameterMapHistoryBuilder::DECLARE_MULTICAST_DELEGATE_OneParam(FOnNodeVisited,const FNode * Node)
```

Явное объявление · строки 391–391

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNodeVisited,const FNode * Node). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-396588"></a>

## TNiagaraParameterMapHistoryBuilder::TNiagaraParameterMapHistoryBuilder

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 397 · prototype

```
TNiagaraParameterMapHistoryBuilder::TNiagaraParameterMapHistoryBuilder()
```

[Разбор связанной реализации](symbols-0387.md#sym-386235)

Комментарий исходника

```
Constructor
```

<a id="sym-396589"></a>

## TNiagaraParameterMapHistoryBuilder::~TNiagaraParameterMapHistoryBuilder

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 399 · prototype

```
TNiagaraParameterMapHistoryBuilder::~TNiagaraParameterMapHistoryBuilder()
```

Явное объявление · строки 399–399

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-396590"></a>

## TNiagaraParameterMapHistoryBuilder::CreateParameterMap

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 402 · prototype

```
int32 TNiagaraParameterMapHistoryBuilder::CreateParameterMap()
```

[Разбор связанной реализации](symbols-0387.md#sym-386242)

Комментарий исходника

```
Add a new parameter map to the array.
```

<a id="sym-396591"></a>

## TNiagaraParameterMapHistoryBuilder::BuildParameterMaps

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 405 · prototype

```
void TNiagaraParameterMapHistoryBuilder::BuildParameterMaps(const FOutputNode * OutputNode,bool bRecursive=true)
```

[Разбор связанной реализации](symbols-0387.md#sym-386236)

Комментарий исходника

```
Called in order to set up the correct initial context for an Output node and invokes the UNiagaraNodeOutput's BuildParameterMapHistory method.
```

<a id="sym-396592"></a>

## TNiagaraParameterMapHistoryBuilder::RegisterNodeVisitation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 410 · prototype

```
void TNiagaraParameterMapHistoryBuilder::RegisterNodeVisitation(const FNode * Node)
```

[Разбор связанной реализации](symbols-0387.md#sym-386278)

Комментарий исходника

```
Called first during a node's visitation during traversal to identify that a node has been visited.
```

<a id="sym-396593"></a>

## TNiagaraParameterMapHistoryBuilder::RegisterParameterMapPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 413 · prototype

```
int32 TNiagaraParameterMapHistoryBuilder::RegisterParameterMapPin(int32 WhichParameterMap,const FPin * Pin)
```

[Разбор связанной реализации](symbols-0387.md#sym-386246)

Комментарий исходника

```
Important. Must be called for each routing of the parameter map. This feeds the list used by TraceParameterMapOutputPin.
```

<a id="sym-396594"></a>

## TNiagaraParameterMapHistoryBuilder::RegisterConstantPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 415 · prototype

```
int32 TNiagaraParameterMapHistoryBuilder::RegisterConstantPin(int32 WhichConstant,const FPin * Pin)
```

[Разбор связанной реализации](symbols-0387.md#sym-386247)

<a id="sym-396595"></a>

## TNiagaraParameterMapHistoryBuilder::RegisterConstantVariableWrite

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 416 · prototype

```
int32 TNiagaraParameterMapHistoryBuilder::RegisterConstantVariableWrite(int32 WhichParamMapIdx,int32 WhichConstant,int32 WhichVarIdx,bool bIsSettingDefault,bool bLinkNotValue)
```

[Разбор связанной реализации](symbols-0387.md#sym-386249)

<a id="sym-396596"></a>

## TNiagaraParameterMapHistoryBuilder::RegisterConstantFromInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 418 · prototype

```
int32 TNiagaraParameterMapHistoryBuilder::RegisterConstantFromInputPin(const FInputPin * InputPin,const FString & PinDefaultValue)
```

[Разбор связанной реализации](symbols-0387.md#sym-386252)

<a id="sym-396597"></a>

## TNiagaraParameterMapHistoryBuilder::GetConstantFromInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 420 · prototype

```
int32 TNiagaraParameterMapHistoryBuilder::GetConstantFromInputPin(const FInputPin * InputPin) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386253)

<a id="sym-396598"></a>

## TNiagaraParameterMapHistoryBuilder::GetConstantFromOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 421 · prototype

```
int32 TNiagaraParameterMapHistoryBuilder::GetConstantFromOutputPin(const FOutputPin * OutputPin) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386254)

<a id="sym-396599"></a>

## TNiagaraParameterMapHistoryBuilder::GetConstantFromVariableRead

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 422 · prototype

```
int32 TNiagaraParameterMapHistoryBuilder::GetConstantFromVariableRead(const FNiagaraVariableBase & InVar)
```

[Разбор связанной реализации](symbols-0387.md#sym-386255)

<a id="sym-396600"></a>

## TNiagaraParameterMapHistoryBuilder::AddOrGetConstantFromValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 423 · prototype

```
int32 TNiagaraParameterMapHistoryBuilder::AddOrGetConstantFromValue(const FString & Value)
```

[Разбор связанной реализации](symbols-0387.md#sym-386251)

<a id="sym-396601"></a>

## TNiagaraParameterMapHistoryBuilder::GetConstant

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 424 · prototype

```
FString TNiagaraParameterMapHistoryBuilder::GetConstant(int32 InIndex)
```

[Разбор связанной реализации](symbols-0387.md#sym-386250)

<a id="sym-396602"></a>

## TNiagaraParameterMapHistoryBuilder::RegisterDataSetWrite

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 427 · prototype

```
void TNiagaraParameterMapHistoryBuilder::RegisterDataSetWrite(int32 WhichParameterMap,const FNiagaraDataSetID & DataSet)
```

[Разбор связанной реализации](symbols-0387.md#sym-386245)

Комментарий исходника

```
Records a write to a DataSet in the appropriate parameter map history
```

<a id="sym-396603"></a>

## TNiagaraParameterMapHistoryBuilder::BeginNodeVisitation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 429 · prototype

```
uint32 TNiagaraParameterMapHistoryBuilder::BeginNodeVisitation(int32 WhichParameterMap,const FNode * Node)
```

[Разбор связанной реализации](symbols-0387.md#sym-386243)

<a id="sym-396604"></a>

## TNiagaraParameterMapHistoryBuilder::EndNodeVisitation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 430 · prototype

```
void TNiagaraParameterMapHistoryBuilder::EndNodeVisitation(int32 WhichParameterMap,uint32 IndexFromBeginNode)
```

[Разбор связанной реализации](symbols-0387.md#sym-386244)

<a id="sym-396605"></a>

## TNiagaraParameterMapHistoryBuilder::TraceParameterMapOutputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 433 · prototype

```
int32 TNiagaraParameterMapHistoryBuilder::TraceParameterMapOutputPin(const FOutputPin * OutputPin)
```

[Разбор связанной реализации](symbols-0387.md#sym-386256)

Комментарий исходника

```
Trace back a pin to whom it was connected to to find the current parameter map to use.
```

<a id="sym-396606"></a>

## TNiagaraParameterMapHistoryBuilder::BeginTranslation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 435 · prototype

```
void TNiagaraParameterMapHistoryBuilder::BeginTranslation(const UNiagaraScript * Script)
```

[Разбор связанной реализации](symbols-0387.md#sym-386261)

<a id="sym-396607"></a>

## TNiagaraParameterMapHistoryBuilder::EndTranslation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 437 · prototype

```
void TNiagaraParameterMapHistoryBuilder::EndTranslation(const UNiagaraScript * Script)
```

[Разбор связанной реализации](symbols-0387.md#sym-386262)

<a id="sym-396608"></a>

## TNiagaraParameterMapHistoryBuilder::BeginTranslation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 439 · prototype

```
void TNiagaraParameterMapHistoryBuilder::BeginTranslation(const FString & EmitterUniqueName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386265)

<a id="sym-396609"></a>

## TNiagaraParameterMapHistoryBuilder::EndTranslation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 440 · prototype

```
void TNiagaraParameterMapHistoryBuilder::EndTranslation(const FString & EmitterUniqueName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386266)

<a id="sym-396610"></a>

## TNiagaraParameterMapHistoryBuilder::BeginTranslation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 442 · prototype

```
void TNiagaraParameterMapHistoryBuilder::BeginTranslation(const UNiagaraEmitter * Emitter)
```

[Разбор связанной реализации](symbols-0387.md#sym-386263)

<a id="sym-396611"></a>

## TNiagaraParameterMapHistoryBuilder::EndTranslation

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 444 · prototype

```
void TNiagaraParameterMapHistoryBuilder::EndTranslation(const UNiagaraEmitter * Emitter)
```

[Разбор связанной реализации](symbols-0387.md#sym-386264)

<a id="sym-396612"></a>

## TNiagaraParameterMapHistoryBuilder::BeginUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 446 · prototype

```
void TNiagaraParameterMapHistoryBuilder::BeginUsage(ENiagaraScriptUsage InUsage,FName InStageName=FName ())
```

[Разбор связанной реализации](symbols-0387.md#sym-386267)

<a id="sym-396613"></a>

## TNiagaraParameterMapHistoryBuilder::EndUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 447 · prototype

```
void TNiagaraParameterMapHistoryBuilder::EndUsage()
```

[Разбор связанной реализации](symbols-0387.md#sym-386268)

<a id="sym-396614"></a>

## TNiagaraParameterMapHistoryBuilder::EnterFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 455 · prototype

```
void TNiagaraParameterMapHistoryBuilder::EnterFunction(const FString & InNodeName,const FGraph * InGraph,const FNode * Node)
```

[Разбор связанной реализации](symbols-0387.md#sym-386271)

Комментарий исходника

```
Record that we have entered a new function scope.
```

<a id="sym-396615"></a>

## TNiagaraParameterMapHistoryBuilder::ExitFunction

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 460 · prototype

```
void TNiagaraParameterMapHistoryBuilder::ExitFunction(const FNode * Node)
```

[Разбор связанной реализации](symbols-0387.md#sym-386272)

Комментарий исходника

```
Record that we have exited a function scope.
```

<a id="sym-396616"></a>

## TNiagaraParameterMapHistoryBuilder::EnterEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 465 · prototype

```
void TNiagaraParameterMapHistoryBuilder::EnterEmitter(const FString & InEmitterName,const FGraph * InGraph,const FNode * Node)
```

[Разбор связанной реализации](symbols-0387.md#sym-386273)

Комментарий исходника

```
Record that we have entered an emitter scope.
```

<a id="sym-396617"></a>

## TNiagaraParameterMapHistoryBuilder::ExitEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 470 · prototype

```
void TNiagaraParameterMapHistoryBuilder::ExitEmitter(const FString & InEmitterName,const FNode * Node)
```

[Разбор связанной реализации](symbols-0387.md#sym-386274)

Комментарий исходника

```
Record that we have exited an emitter scope.
```

<a id="sym-396618"></a>

## TNiagaraParameterMapHistoryBuilder::ResolveAliases

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 475 · prototype

```
FNiagaraVariable TNiagaraParameterMapHistoryBuilder::ResolveAliases(const FNiagaraVariable & InVar) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386277)

Комментарий исходника

```
Use the current alias map to resolve any aliases in this input variable name.
```

<a id="sym-396619"></a>

## TNiagaraParameterMapHistoryBuilder::GetPinPreviouslyVisited

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 480 · prototype

```
bool TNiagaraParameterMapHistoryBuilder::GetPinPreviouslyVisited(const FPin * InPin) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386257)

Комментарий исходника

```
Has RegisterNodeVisitation been called yet on the owning node of this pin?
```

<a id="sym-396620"></a>

## TNiagaraParameterMapHistoryBuilder::GetNodePreviouslyVisited

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 485 · prototype

```
bool TNiagaraParameterMapHistoryBuilder::GetNodePreviouslyVisited(const FNode * Node) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386258)

Комментарий исходника

```
Has RegisterNodeVisitation been called on the input node yet?
```

<a id="sym-396621"></a>

## TNiagaraParameterMapHistoryBuilder::VisitInputPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 488 · prototype

```
void TNiagaraParameterMapHistoryBuilder::VisitInputPins(const FNode *,bool bFilterForCompilation)
```

[Разбор связанной реализации](symbols-0387.md#sym-386282)

Комментарий исходника

```
If we haven't already visited the owning nodes, do so.
```

<a id="sym-396622"></a>

## TNiagaraParameterMapHistoryBuilder::VisitInputPin

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 491 · prototype

```
void TNiagaraParameterMapHistoryBuilder::VisitInputPin(const FInputPin * Pin,bool bFilterForCompilation)
```

[Разбор связанной реализации](symbols-0387.md#sym-386281)

Комментарий исходника

```
If we haven't already visited the owning node, do so.
```

<a id="sym-396623"></a>

## TNiagaraParameterMapHistoryBuilder::HandleVariableWrite

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 496 · prototype

```
int32 TNiagaraParameterMapHistoryBuilder::HandleVariableWrite(int32 ParameterMapIndex,const FInputPin * InPin)
```

[Разбор связанной реализации](symbols-0387.md#sym-386285)

Комментарий исходника

```
Record that a pin writes to the parameter map. The pin name is expected to be the namespaced parameter map version of the name. If any aliases are in place, they are removed.
```

<a id="sym-396624"></a>

## TNiagaraParameterMapHistoryBuilder::HandleVariableWrite

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 501 · prototype

```
int32 TNiagaraParameterMapHistoryBuilder::HandleVariableWrite(int32 ParameterMapIndex,const FNiagaraVariable & Var)
```

[Разбор связанной реализации](symbols-0387.md#sym-386287)

Комментарий исходника

```
Record that a variable write to the parameter map. The var name is expected to be the namespaced parameter map version of the name. If any aliases are in place, they are removed.
```

<a id="sym-396625"></a>

## TNiagaraParameterMapHistoryBuilder::HandleVariableRead

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 506 · prototype

```
int32 TNiagaraParameterMapHistoryBuilder::HandleVariableRead(int32 ParameterMapIndex,const FPin * InPin,bool RegisterReadsAsVariables,const FInputPin * InDefaultPin,bool bFilterForCompilation,bool & OutUsedDefault)
```

[Разбор связанной реализации](symbols-0387.md#sym-386288)

Комментарий исходника

```
Record that a pin reads from the parameter map. The pin name is expected to be the namespaced parameter map version of the name. If any aliases are in place, they are removed.
```

<a id="sym-396626"></a>

## TNiagaraParameterMapHistoryBuilder::HandleExternalVariableRead

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 508 · prototype

```
int32 TNiagaraParameterMapHistoryBuilder::HandleExternalVariableRead(int32 ParamMapIdx,const FName & InVarName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386295)

<a id="sym-396627"></a>

## TNiagaraParameterMapHistoryBuilder::HandleParameterCollectionRead

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 510 · prototype

```
void TNiagaraParameterMapHistoryBuilder::HandleParameterCollectionRead(const FNiagaraVariableBase & InVar,int32 ParamMapIndex)
```

[Разбор связанной реализации](symbols-0387.md#sym-386286)

<a id="sym-396628"></a>

## TNiagaraParameterMapHistoryBuilder::AddVariableToHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 516 · prototype

```
int32 TNiagaraParameterMapHistoryBuilder::AddVariableToHistory(FHistory & History,const FNiagaraVariable & InVar,const FNiagaraVariable & InAliasedVar,const FPin * InPin)
```

[Разбор связанной реализации](symbols-0387.md#sym-386304)

Комментарий исходника

```
Virtual wrapper to call correct AddVariable method on the target ParameterMapHistory.
```

<a id="sym-396629"></a>

## TNiagaraParameterMapHistoryBuilder::GetModuleAlias

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 521 · prototype

```
const FString * TNiagaraParameterMapHistoryBuilder::GetModuleAlias() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386279)

Комментарий исходника

```
Get the string that the "Module" namespace maps to currently (if it exists)
```

<a id="sym-396630"></a>

## TNiagaraParameterMapHistoryBuilder::GetEmitterAlias

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 526 · prototype

```
const FString * TNiagaraParameterMapHistoryBuilder::GetEmitterAlias() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386280)

Комментарий исходника

```
Get the string that the "Emitter" namespace maps to currently (if it exists)
```

<a id="sym-396631"></a>

## TNiagaraParameterMapHistoryBuilder::GetCallingContext

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 529 · prototype

```
const FNode * TNiagaraParameterMapHistoryBuilder::GetCallingContext() const
```

Комментарий исходника

```
Get the node calling this sub-graph.
```

<a id="sym-396632"></a>

## TNiagaraParameterMapHistoryBuilder::InTopLevelFunctionCall

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 532 · prototype

```
bool TNiagaraParameterMapHistoryBuilder::InTopLevelFunctionCall(ENiagaraScriptUsage InFilterScriptType) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386270)

Комментарий исходника

```
Are we currently in a top-level function call context (ie a node in the main graph or an argument into a function for the main graph.)
```

<a id="sym-396633"></a>

## TNiagaraParameterMapHistoryBuilder::FindMatchingParameterMapFromContextInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 535 · prototype

```
int32 TNiagaraParameterMapHistoryBuilder::FindMatchingParameterMapFromContextInputs(const FNiagaraVariable & InVar) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386259)

Комментарий исходника

```
Helper method to identify any matching input nodes from the calling context node to the input variable.
```

<a id="sym-396634"></a>

## TNiagaraParameterMapHistoryBuilder::FindMatchingStaticFromContextInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 537 · prototype

```
int32 TNiagaraParameterMapHistoryBuilder::FindMatchingStaticFromContextInputs(const FNiagaraVariable & InVar) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386260)

<a id="sym-396635"></a>

## TNiagaraParameterMapHistoryBuilder::EnableScriptAllowList

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 543 · prototype

```
void TNiagaraParameterMapHistoryBuilder::EnableScriptAllowList(bool bInEnable,ENiagaraScriptUsage InScriptType)
```

[Разбор связанной реализации](symbols-0387.md#sym-386237)

Комментарий исходника

```
In some cases, we don't want all the variables encountered in a traversal. In this case, you can filter 
 the map history to only include variables that are relevant to the specific script type. For instance, a System 
 script doesn't really care about the Particles namespace.
```

<a id="sym-396636"></a>

## TNiagaraParameterMapHistoryBuilder::HasCurrentUsageContext

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 545 · prototype

```
bool TNiagaraParameterMapHistoryBuilder::HasCurrentUsageContext() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386238)

<a id="sym-396637"></a>

## TNiagaraParameterMapHistoryBuilder::GetCurrentUsageContext

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 546 · prototype

```
ENiagaraScriptUsage TNiagaraParameterMapHistoryBuilder::GetCurrentUsageContext() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386240)

<a id="sym-396638"></a>

## TNiagaraParameterMapHistoryBuilder::GetBaseUsageContext

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 547 · prototype

```
ENiagaraScriptUsage TNiagaraParameterMapHistoryBuilder::GetBaseUsageContext() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386241)

<a id="sym-396639"></a>

## TNiagaraParameterMapHistoryBuilder::ContextContains

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 548 · prototype

```
bool TNiagaraParameterMapHistoryBuilder::ContextContains(ENiagaraScriptUsage InUsage) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386239)

<a id="sym-396640"></a>

## TNiagaraParameterMapHistoryBuilder::GetIgnoreDisabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 550 · function

```
bool TNiagaraParameterMapHistoryBuilder::GetIgnoreDisabled() const
```

AST · строки 550–550

```
550 Возвращает bIgnoreDisabled
```

<a id="sym-396641"></a>

## TNiagaraParameterMapHistoryBuilder::SetIgnoreDisabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 551 · function

```
void TNiagaraParameterMapHistoryBuilder::SetIgnoreDisabled(bool bInIgnore)
```

Выполняет присваивание bIgnoreDisabled из bInIgnore. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 551–551

```
551 Записывает в bIgnoreDisabled значение bInIgnore
```

<a id="sym-396642"></a>

## TNiagaraParameterMapHistoryBuilder::GetIgnoreStaticRapidIterationParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 553 · function

```
bool TNiagaraParameterMapHistoryBuilder::GetIgnoreStaticRapidIterationParameters() const
```

AST · строки 553–553

```
553 Возвращает bIgnoreStaticRapidIterationParameters
```

<a id="sym-396643"></a>

## TNiagaraParameterMapHistoryBuilder::SetIgnoreStaticRapidIterationParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 554 · function

```
void TNiagaraParameterMapHistoryBuilder::SetIgnoreStaticRapidIterationParameters(bool bInIgnore)
```

Выполняет присваивание bIgnoreStaticRapidIterationParameters из bInIgnore. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 554–554

```
554 Записывает в bIgnoreStaticRapidIterationParameters значение bInIgnore
```

<a id="sym-396644"></a>

## TNiagaraParameterMapHistoryBuilder::IsInEncounteredFunctionNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 556 · prototype

```
bool TNiagaraParameterMapHistoryBuilder::IsInEncounteredFunctionNamespace(const FNiagaraVariable & InVar) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386275)

<a id="sym-396645"></a>

## TNiagaraParameterMapHistoryBuilder::IsInEncounteredEmitterNamespace

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 557 · prototype

```
bool TNiagaraParameterMapHistoryBuilder::IsInEncounteredEmitterNamespace(const FNiagaraVariable & InVar) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386276)

<a id="sym-396646"></a>

## TNiagaraParameterMapHistoryBuilder::RegisterEncounterableVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 560 · prototype

```
void TNiagaraParameterMapHistoryBuilder::RegisterEncounterableVariables(TConstArrayView<FNiagaraVariable> Variables)
```

[Разбор связанной реализации](symbols-0387.md#sym-386292)

Комментарий исходника

```
Register any user or other external variables that could possibly be encountered but may not be declared explicitly.
```

<a id="sym-396647"></a>

## TNiagaraParameterMapHistoryBuilder::GetEncounterableVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 561 · function

```
const TArray<FNiagaraVariable> & TNiagaraParameterMapHistoryBuilder::GetEncounterableVariables() const
```

Границы Ctags · строки 561–561

```
561 Возвращает EncounterableExternalVariables
```

<a id="sym-396648"></a>

## TNiagaraParameterMapHistoryBuilder::RegisterExternalStaticVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 563 · prototype

```
void TNiagaraParameterMapHistoryBuilder::RegisterExternalStaticVariables(TConstArrayView<FNiagaraVariable> Variables)
```

[Разбор связанной реализации](symbols-0387.md#sym-386293)

<a id="sym-396649"></a>

## TNiagaraParameterMapHistoryBuilder::SetConstantByStaticVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 578 · prototype

```
void TNiagaraParameterMapHistoryBuilder::SetConstantByStaticVariable(int32 & OutValue,const FInputPin * InDefaultPin)
```

[Разбор связанной реализации](symbols-0387.md#sym-386298)

<a id="sym-396650"></a>

## TNiagaraParameterMapHistoryBuilder::SetConstantByStaticVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 579 · prototype

```
void TNiagaraParameterMapHistoryBuilder::SetConstantByStaticVariable(int32 & OutValue,const FNiagaraVariable & Var)
```

[Разбор связанной реализации](symbols-0387.md#sym-386302)

<a id="sym-396651"></a>

## TNiagaraParameterMapHistoryBuilder::FindStaticVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 580 · prototype

```
int32 TNiagaraParameterMapHistoryBuilder::FindStaticVariable(const FNiagaraVariable & Var) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386299)

<a id="sym-396652"></a>

## TNiagaraParameterMapHistoryBuilder::GetContextuallyVisitedNodes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 585 · function

```
void TNiagaraParameterMapHistoryBuilder::GetContextuallyVisitedNodes(TArray<const FNode * > & OutVistedNodes)
```

AST · строки 585–589

```
587 Если (ContextuallyVisitedNodes.Num() > 0)
588   Вызывает OutVistedNodes.Append(ContextuallyVisitedNodes.Last())
```

<a id="sym-396653"></a>

## TNiagaraParameterMapHistoryBuilder::IncludeStaticVariablesOnly

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 591 · function

```
void TNiagaraParameterMapHistoryBuilder::IncludeStaticVariablesOnly()
```

Выполняет присваивание StaticVariableSearchContext.bCollectingStaticVariablesOnly из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 591–594

```
593 Записывает в StaticVariableSearchContext.bCollectingStaticVariablesOnly значение true
```

<a id="sym-396654"></a>

## TNiagaraParameterMapHistoryBuilder::ShouldProcessDepthTraversal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 596 · prototype

```
bool TNiagaraParameterMapHistoryBuilder::ShouldProcessDepthTraversal(const FGraph * Graph)
```

[Разбор связанной реализации](symbols-0387.md#sym-386301)

<a id="sym-396655"></a>

## TNiagaraParameterMapHistoryBuilder::IsStaticVariableExportableToOuterScopeBasedOnCurrentContext

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 603 · prototype

```
bool TNiagaraParameterMapHistoryBuilder::IsStaticVariableExportableToOuterScopeBasedOnCurrentContext(const FNiagaraVariable & Var) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386248)

Комментарий исходника

```
Internal helper function to decide whether or not we should use this static variable when merging with other
graph traversal static variables, like Emitter graphs merging with System graphs.
```

<a id="sym-396656"></a>

## TNiagaraParameterMapHistoryBuilder::BuildCurrentAliases

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 608 · prototype

```
void TNiagaraParameterMapHistoryBuilder::BuildCurrentAliases()
```

[Разбор связанной реализации](symbols-0387.md#sym-386305)

Комментарий исходника

```
Generate the internal alias map from the current traversal state.
```

<a id="sym-396657"></a>

## TNiagaraParameterMapHistoryBuilder::ShouldTrackVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 611 · prototype

```
bool TNiagaraParameterMapHistoryBuilder::ShouldTrackVariable(const FNiagaraVariable & InVar)
```

[Разбор связанной реализации](symbols-0387.md#sym-386284)

Комментарий исходника

```
Helper function called when variables are added to enable the filtering specified in EnableScriptAllowList.
```

<a id="sym-396658"></a>

## TNiagaraParameterMapHistoryBuilder::IsNamespacedVariableRelevantToScriptType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 614 · prototype

```
bool TNiagaraParameterMapHistoryBuilder::IsNamespacedVariableRelevantToScriptType(const FNiagaraVariable & InVar,ENiagaraScriptUsage ScriptType)
```

[Разбор связанной реализации](symbols-0387.md#sym-386283)

Комментарий исходника

```
Helper method used to take in input script type and determine if the passed in namespaced variable is worth tracking.
```

<a id="sym-396659"></a>

## TNiagaraParameterMapHistoryBuilder::AddParameterCollection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 616 · prototype

```
bool TNiagaraParameterMapHistoryBuilder::AddParameterCollection(FParameterCollection Collection,int32 ParamMapIndex)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0387.md#sym-386296) · [вариант 2](symbols-0387.md#sym-386297)

Употребления имени в той же области · [строка 1771](symbols-0387.md#sym-386286)

<a id="sym-396660"></a>

## TNiagaraParameterMapHistoryWithMetaDataBuilder::AddGraphToCallingGraphContextStack

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 677 · prototype

```
void TNiagaraParameterMapHistoryWithMetaDataBuilder::AddGraphToCallingGraphContextStack(const FGraph * InGraph)
```

[Разбор связанной реализации](symbols-0387.md#sym-386319)

Комментарий исходника

```
** Add a graph to the calling graph context stack. Generally used to prime the context stack with the node graph deep copy during precompilation. */
```

<a id="sym-396661"></a>

## TNiagaraParameterMapHistoryWithMetaDataBuilder::AddVariableToHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 682 · prototype

```
int32 TNiagaraParameterMapHistoryWithMetaDataBuilder::AddVariableToHistory(FHistory & History,const FNiagaraVariable & InVar,const FNiagaraVariable & InAliasedVar,const FPin * InPin)
```

[Разбор связанной реализации](symbols-0387.md#sym-386312)

Комментарий исходника

```
Virtual wrapper to call correct AddVariable method on the target ParameterMapHistory.
```

<a id="sym-396662"></a>

## FNiagaraGraphCachedBuiltHistory::~FNiagaraGraphCachedBuiltHistory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 687 · prototype

```
FNiagaraGraphCachedBuiltHistory::~FNiagaraGraphCachedBuiltHistory()
```

Явное объявление · строки 687–687

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-396663"></a>

## FNiagaraGraphCachedBuiltHistory::GetStaticVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 688 · function

```
void FNiagaraGraphCachedBuiltHistory::GetStaticVariables(TArray<FNiagaraVariable> & OutVars)
```

Выполняет присваивание OutVars из StaticVariables. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 688–688

```
688 Записывает в OutVars значение StaticVariables
```

<a id="sym-396664"></a>

## FNiagaraGraphCachedBuiltHistory::IsValidForSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 690 · prototype

```
bool FNiagaraGraphCachedBuiltHistory::IsValidForSystem(const UNiagaraSystem * InSystem) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386315)

<a id="sym-396665"></a>

## FNiagaraGraphCachedBuiltHistory::SetSourceSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 691 · prototype

```
void FNiagaraGraphCachedBuiltHistory::SetSourceSystem(const UNiagaraSystem * InSystem)
```

[Разбор связанной реализации](symbols-0387.md#sym-386316)

<a id="sym-396666"></a>

## FNiagaraGraphCachedBuiltHistory::IsValidForEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 693 · prototype

```
bool FNiagaraGraphCachedBuiltHistory::IsValidForEmitter(const FVersionedNiagaraEmitterData * InEmitterData) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386317)

<a id="sym-396667"></a>

## FNiagaraGraphCachedBuiltHistory::SetSourceEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterMapHistory.h, строка 694 · prototype

```
void FNiagaraGraphCachedBuiltHistory::SetSourceEmitter(const FVersionedNiagaraEmitterData * InEmitterData)
```

[Разбор связанной реализации](symbols-0387.md#sym-386318)

<a id="sym-396668"></a>

## FNiagaraParameterPanelItemBase::FNiagaraParameterPanelItemBase

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 18 · prototype

```
FNiagaraParameterPanelItemBase::FNiagaraParameterPanelItemBase()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-396669"></a>

## FNiagaraParameterPanelItemBase::FNiagaraParameterPanelItemBase

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 20 · function

```
FNiagaraParameterPanelItemBase::FNiagaraParameterPanelItemBase(const UNiagaraScriptVariable * InScriptVariable,const FNiagaraNamespaceMetadata & InNamespaceMetaData)
```

AST · строки 20–27

```
24 Инициализирует — : ScriptVariable(InScriptVariable) , NamespaceMetaData(InNamespaceMetaData)
26 Пустое тело функции.
```

<a id="sym-396670"></a>

## FNiagaraParameterPanelItemBase::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 30 · function

```
bool FNiagaraParameterPanelItemBase::operator ==(const FNiagaraParameterPanelItemBase & Other) const
```

AST · строки 30–30

```
30 Возвращает GetVariable() == Other.GetVariable()
```

<a id="sym-396671"></a>

## FNiagaraParameterPanelItemBase::GetVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 33 · function

```
const FNiagaraVariable & FNiagaraParameterPanelItemBase::GetVariable() const
```

Границы Ctags · строки 33–33

```
33 Возвращает ScriptVariable->Variable
```

<a id="sym-396672"></a>

## FNiagaraParameterPanelItemBase::GetVariableMetaData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 34 · function

```
const FNiagaraVariableMetaData & FNiagaraParameterPanelItemBase::GetVariableMetaData() const
```

Границы Ctags · строки 34–34

```
34 Возвращает ScriptVariable->Metadata
```

<a id="sym-396673"></a>

## FNiagaraParameterReferencePath::FNiagaraParameterReferencePath

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 43 · prototype

```
FNiagaraParameterReferencePath::FNiagaraParameterReferencePath()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-396674"></a>

## FNiagaraParameterReferencePath::FNiagaraParameterReferencePath

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 44 · function

```
FNiagaraParameterReferencePath::FNiagaraParameterReferencePath(const UObject * InSourceObject,FName InModuleName)
```

AST · строки 44–48

```
45 Инициализирует — : SourceObject(InSourceObject) , ModuleName(InModuleName)
47 Пустое тело функции.
```

<a id="sym-396675"></a>

## FNiagaraParameterReferencePath::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 55 · function

```
bool FNiagaraParameterReferencePath::operator ==(const FNiagaraParameterReferencePath & Other) const
```

AST · строки 55–58

```
57 Возвращает Other.SourceObject == SourceObject && Other.ModuleName == ModuleName
```

<a id="sym-396676"></a>

## FNiagaraParameterPanelItem::DECLARE_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 64 · prototype

```
FNiagaraParameterPanelItem::DECLARE_DELEGATE(FOnRequestRename)
```

Явное объявление · строки 64–64

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestRename). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-396677"></a>

## FNiagaraParameterPanelItem::DECLARE_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 65 · prototype

```
FNiagaraParameterPanelItem::DECLARE_DELEGATE(FOnRequestRenameNamespaceModifier)
```

Явное объявление · строки 65–65

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestRenameNamespaceModifier). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-396678"></a>

## FNiagaraParameterPanelItem::FNiagaraParameterPanelItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 67 · prototype

```
FNiagaraParameterPanelItem::FNiagaraParameterPanelItem()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-396679"></a>

## FNiagaraParameterPanelItem::GetOnRequestRename

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 71 · function

```
FOnRequestRename & FNiagaraParameterPanelItem::GetOnRequestRename() const
```

Границы Ctags · строки 71–71

```
71 Возвращает OnRequestRenameDelegate
```

<a id="sym-396680"></a>

## FNiagaraParameterPanelItem::GetOnRequestRenameNamespaceModifier

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 72 · function

```
FOnRequestRenameNamespaceModifier & FNiagaraParameterPanelItem::GetOnRequestRenameNamespaceModifier() const
```

Границы Ctags · строки 72–72

```
72 Возвращает OnRequestRenameNamespaceModifierDelegate
```

<a id="sym-396681"></a>

## FNiagaraParameterPanelItem::RequestRename

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 74 · function

```
void FNiagaraParameterPanelItem::RequestRename() const
```

AST · строки 74–80

```
76 Если ( ensure(OnRequestRenameDelegate.IsBound()) )
78   Вызывает OnRequestRenameDelegate.Execute()
```

<a id="sym-396682"></a>

## FNiagaraParameterPanelItem::RequestRenameNamespaceModifier

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 82 · function

```
void FNiagaraParameterPanelItem::RequestRenameNamespaceModifier() const
```

AST · строки 82–88

```
84 Если ( ensure(OnRequestRenameNamespaceModifierDelegate.IsBound()) )
86   Вызывает OnRequestRenameNamespaceModifierDelegate.Execute()
```

<a id="sym-396683"></a>

## FNiagaraParameterPanelItem::AddToReadCount

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 90 · function

```
void FNiagaraParameterPanelItem::AddToReadCount(const FNiagaraParameterReferencePath & SourcePath)
```

AST · строки 90–99

```
92 Операция — ReadReferenceCount++
93 Объявляет — FNiagaraParameterReferencePath* RefPath = ReferencePaths.FindByKey(SourcePath);
94 Если (!RefPath)
96   Записывает в RefPath значение &ReferencePaths.Add_GetRef(SourcePath)
98 Записывает в RefPath->bRead значение true
```

<a id="sym-396684"></a>

## FNiagaraParameterPanelItem::AddToWriteCount

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 101 · function

```
void FNiagaraParameterPanelItem::AddToWriteCount(const FNiagaraParameterReferencePath & SourcePath)
```

AST · строки 101–110

```
103 Операция — WriteReferenceCount++
104 Объявляет — FNiagaraParameterReferencePath* RefPath = ReferencePaths.FindByKey(SourcePath);
105 Если (!RefPath)
107   Записывает в RefPath значение &ReferencePaths.Add_GetRef(SourcePath)
109 Записывает в RefPath->bWrite значение true
```

<a id="sym-396685"></a>

## FNiagaraParameterPanelCategory::FNiagaraParameterPanelCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 138 · prototype

```
FNiagaraParameterPanelCategory::FNiagaraParameterPanelCategory()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-396686"></a>

## FNiagaraParameterPanelCategory::FNiagaraParameterPanelCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 140 · function

```
FNiagaraParameterPanelCategory::FNiagaraParameterPanelCategory(const FNiagaraNamespaceMetadata & InNamespaceMetadata)
```

AST · строки 140–142

```
141 Инициализирует — :NamespaceMetaData(InNamespaceMetadata)
142 Пустое тело функции.
```

<a id="sym-396687"></a>

## FNiagaraParameterPanelCategory::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 144 · function

```
bool FNiagaraParameterPanelCategory::operator ==(const FNiagaraParameterPanelCategory & Other) const
```

Результат определяет оператор == для левого операнда NamespaceMetaData и правого операнда Other.NamespaceMetaData.

AST · строки 144–144

```
144 Возвращает NamespaceMetaData == Other.NamespaceMetaData
```

<a id="sym-396688"></a>

## FNiagaraParameterDefinitionsPanelItem::FNiagaraParameterDefinitionsPanelItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 153 · prototype

```
FNiagaraParameterDefinitionsPanelItem::FNiagaraParameterDefinitionsPanelItem()
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-396689"></a>

## FNiagaraParameterDefinitionsPanelItem::FNiagaraParameterDefinitionsPanelItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 155 · function

```
FNiagaraParameterDefinitionsPanelItem::FNiagaraParameterDefinitionsPanelItem(const UNiagaraScriptVariable * InScriptVariable,const FNiagaraNamespaceMetadata & InNamespaceMetaData,const FText & InParameterDefinitionsNameText,const FGuid & InParameterDefinitionsUniqueId)
```

AST · строки 155–164

```
161 Инициализирует — : FNiagaraParameterPanelItemBase(InScriptVariable, InNamespaceMetaData) , ParameterDefinitionsNameText(InParameterDefinitionsNameText) , ParameterDefinitionsUniqueId(InParameterDefinitionsUniqueId)
164 Пустое тело функции.
```

<a id="sym-396690"></a>

## FNiagaraParameterDefinitionsPanelCategory::FNiagaraParameterDefinitionsPanelCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 174 · prototype

```
FNiagaraParameterDefinitionsPanelCategory::FNiagaraParameterDefinitionsPanelCategory()
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-396691"></a>

## FNiagaraParameterDefinitionsPanelCategory::FNiagaraParameterDefinitionsPanelCategory

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 176 · function

```
FNiagaraParameterDefinitionsPanelCategory::FNiagaraParameterDefinitionsPanelCategory(const FText & InParameterDefinitionsNameText,const FGuid & InParameterDefinitionsUniqueId)
```

AST · строки 176–179

```
177 Инициализирует — : ParameterDefinitionsNameText(InParameterDefinitionsNameText) , ParameterDefinitionsUniqueId(InParameterDefinitionsUniqueId)
179 Пустое тело функции.
```

<a id="sym-396692"></a>

## FNiagaraParameterDefinitionsPanelCategory::operator ==

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraParameterPanelTypes.h, строка 181 · function

```
bool FNiagaraParameterDefinitionsPanelCategory::operator ==(const FNiagaraParameterDefinitionsPanelCategory & Other) const
```

Результат определяет оператор == для левого операнда ParameterDefinitionsUniqueId и правого операнда Other.ParameterDefinitionsUniqueId.

AST · строки 181–181

```
181 Возвращает ParameterDefinitionsUniqueId == Other.ParameterDefinitionsUniqueId
```

<a id="sym-396693"></a>

## FNiagaraRecentAndFavoritesManager::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.cpp, строка 13 · function

```
void FNiagaraRecentAndFavoritesManager::Initialize()
```

AST · строки 13–31

```
15 Записывает в RecentAndFavoriteEmittersAndSystem значение MakeUnique<FMainMRUFavoritesList>(TEXT("NiagaraRecent_EmittersAndSystems"), TEXT("NiagaraFavorites_EmittersAndSystems"),10)
16 Записывает в RecentAndFavoriteModules значение MakeUnique<FMainMRUFavoritesList>(TEXT("NiagaraRecent_Scripts"), TEXT("NiagaraFavorites_Scripts"),30)
17 Записывает в RecentAndFavoriteParameters значение MakeUnique<FMainMRUFavoritesList>(TEXT("NiagaraRecent_Parameters"), TEXT("NiagaraFavorites_Parameters"), 10)
19 Вызывает RecentAndFavoriteEmittersAndSystem->ReadFromINI()
20 Вызывает RecentAndFavoriteModules->ReadFromINI()
21 Вызывает RecentAndFavoriteParameters->ReadFromINI()
23 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
24 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddSP(this, &FNiagaraRecentAndFavoritesManager::OnAssetRemoved)
25 Вызывает AssetRegistryModule.Get().OnAssetRenamed().AddSP(this, &FNiagaraRecentAndFavoritesManager::OnAssetRenamed)
27 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
28 Вызывает PluginManager.OnLoadingPhaseComplete().AddRaw(this, &FNiagaraRecentAndFavoritesManager::OnPluginLoadingPhaseComplete)
30 Вызывает IPackageResourceManager::GetOnClearPackageResourceManagerDelegate().AddSP(this, &FNiagaraRecentAndFavoritesManager::OnPackageResourceManagerShutdown)
```

<a id="sym-396694"></a>

## FNiagaraRecentAndFavoritesManager::OnAssetAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.cpp, строка 33 · function

```
void FNiagaraRecentAndFavoritesManager::OnAssetAdded(const FAssetData & AssetData) const
```

AST · строки 33–43

```
35 Если (AssetData.GetClass() == UNiagaraEmitter::StaticClass() || AssetData.GetClass() == UNiagaraSystem::StaticClass())
37   Вызывает RecentAndFavoriteEmittersAndSystem->AddMRUItem(AssetData.PackageName.ToString())
39 Иначе
39   Если (AssetData.GetClass() == UNiagaraScript::StaticClass())
41     Вызывает RecentAndFavoriteModules->AddMRUItem(AssetData.PackageName.ToString())
```

<a id="sym-396695"></a>

## FNiagaraRecentAndFavoritesManager::OnAssetRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.cpp, строка 46 · function

```
void FNiagaraRecentAndFavoritesManager::OnAssetRemoved(const FAssetData & AssetData) const
```

AST · строки 46–66

```
48 Если (FMainMRUFavoritesList* RecentAssetsList = GetRecentsList(AssetData))
50   Объявляет — FString Identifier = AssetData.PackageName.ToString();
53   Если (FPackageName::IsValidLongPackageName(Identifier))
55     Если (RecentAssetsList->FindMRUItemIdx(Identifier) != INDEX_NONE)
57       Вызывает RecentAssetsList->RemoveMRUItem(Identifier)
60     Если (RecentAssetsList->ContainsFavoritesItem(Identifier))
62       Вызывает RecentAssetsList->RemoveFavoritesItem(Identifier)
```

<a id="sym-396696"></a>

## FNiagaraRecentAndFavoritesManager::OnAssetOpenedInEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.cpp, строка 68 · function

```
void FNiagaraRecentAndFavoritesManager::OnAssetOpenedInEditor(UObject * Object,IAssetEditorInstance * AssetEditorInstance) const
```

AST · строки 68–72

```
70 Объявляет — FAssetData AssetData(Object);
71 Вызывает OnAssetAdded(AssetData)
```

<a id="sym-396697"></a>

## FNiagaraRecentAndFavoritesManager::OnAssetRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.cpp, строка 74 · function

```
void FNiagaraRecentAndFavoritesManager::OnAssetRenamed(const FAssetData & AssetData,const FString & AssetOldName) const
```

AST · строки 74–98

```
76 Объявляет — FString OldPathName = FPaths::GetBaseFilename(AssetOldName, false);
77 Объявляет — FString NewPathName = FPaths::GetBaseFilename(AssetData.GetObjectPathString(), false);
80 Если (!FPackageName::IsValidLongPackageName(OldPathName) || !FPackageName::IsValidLongPackageName(NewPathName))
82   Завершает вызов без значения
85 Если (FMainMRUFavoritesList* RecentAssetsList = GetRecentsList(AssetData))
88   Если (RecentAssetsList->FindMRUItemIdx(OldPathName) == INDEX_NONE)
90     Завершает вызов без значения
95   Вызывает RecentAssetsList->RemoveMRUItem(OldPathName)
96   Вызывает RecentAssetsList->AddMRUItem(NewPathName)
```

<a id="sym-396698"></a>

## FNiagaraRecentAndFavoritesManager::OnPluginLoadingPhaseComplete

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.cpp, строка 100 · function

```
void FNiagaraRecentAndFavoritesManager::OnPluginLoadingPhaseComplete(ELoadingPhase::Type LoadingPhase,bool bSuccess)
```

AST · строки 100–114

```
102 Если (LoadingPhase == ELoadingPhase::PostEngineInit)
105   Если (GEditor)
107     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetOpenedInEditor().AddSP(this, &FNiagaraRecentAndFavoritesManager::OnAssetOpenedInEditor)
108     Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
109     Вызывает PluginManager.OnLoadingPhaseComplete().RemoveAll(this)
111     Вызывает GEditor->OnEditorClose().AddSP(this, &FNiagaraRecentAndFavoritesManager::OnEditorClose)
```

<a id="sym-396699"></a>

## FNiagaraRecentAndFavoritesManager::Shutdown

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.cpp, строка 116 · function

```
void FNiagaraRecentAndFavoritesManager::Shutdown()
```

AST · строки 116–123

```
118 Вызывает Save()
120 Вызывает RecentAndFavoriteEmittersAndSystem.Reset()
121 Вызывает RecentAndFavoriteModules.Reset()
122 Вызывает RecentAndFavoriteParameters.Reset()
```

<a id="sym-396700"></a>

## FNiagaraRecentAndFavoritesManager::Save

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.cpp, строка 125 · function

```
void FNiagaraRecentAndFavoritesManager::Save() const
```

AST · строки 125–157

```
127 Если (bCanCheckForPackages)
130   Цикл — for(int CurRecentIndex = 0; CurRecentIndex < RecentAndFavoriteEmittersAndSystem->GetNumItems(); ++CurRecentIndex)
132     Объявляет — const FString& RecentAsset = RecentAndFavoriteEmittersAndSystem->GetMRUItem(CurRecentIndex);
134     Если (!FPackageName::DoesPackageExist(RecentAsset))
136       Вызывает RecentAndFavoriteEmittersAndSystem->RemoveMRUItem(CurRecentIndex)
137       Операция — --CurRecentIndex
141   Цикл — for(int CurRecentIndex = 0; CurRecentIndex < RecentAndFavoriteModules->GetNumItems(); ++CurRecentIndex)
143     Объявляет — const FString& RecentAsset = RecentAndFavoriteModules->GetMRUItem(CurRecentIndex);
145     Если (!FPackageName::DoesPackageExist(RecentAsset))
147       Вызывает RecentAndFavoriteModules->RemoveMRUItem(CurRecentIndex)
148       Операция — --CurRecentIndex
154 Вызывает RecentAndFavoriteEmittersAndSystem->WriteToINI()
155 Вызывает RecentAndFavoriteModules->WriteToINI()
156 Вызывает RecentAndFavoriteParameters->WriteToINI()
```

<a id="sym-396701"></a>

## FNiagaraRecentAndFavoritesManager::EmitterUsed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.cpp, строка 159 · function

```
void FNiagaraRecentAndFavoritesManager::EmitterUsed(const UNiagaraEmitter & Emitter)
```

AST · строки 159–163

```
161 Объявляет — const FAssetData EmitterAssetData(&Emitter);
162 Вызывает OnAssetAdded(EmitterAssetData)
```

<a id="sym-396702"></a>

## FNiagaraRecentAndFavoritesManager::SystemUsed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.cpp, строка 165 · function

```
void FNiagaraRecentAndFavoritesManager::SystemUsed(const UNiagaraSystem & System)
```

AST · строки 165–169

```
167 Объявляет — const FAssetData SystemAssetData(&System);
168 Вызывает OnAssetAdded(SystemAssetData)
```

<a id="sym-396703"></a>

## FNiagaraRecentAndFavoritesManager::ModuleScriptUsed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.cpp, строка 171 · function

```
void FNiagaraRecentAndFavoritesManager::ModuleScriptUsed(const UNiagaraScript & Script)
```

AST · строки 171–175

```
173 Объявляет — const FAssetData ScriptAssetData(&Script);
174 Вызывает OnAssetAdded(ScriptAssetData)
```

<a id="sym-396704"></a>

## FNiagaraRecentAndFavoritesManager::ParameterUsed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.cpp, строка 177 · function

```
void FNiagaraRecentAndFavoritesManager::ParameterUsed(const FNiagaraVariable & VariableBase)
```

AST · строки 177–180

```
179 Вызывает RecentAndFavoriteParameters->AddMRUItem(VariableBase.ToString())
```

<a id="sym-396705"></a>

## FNiagaraRecentAndFavoritesManager::GetRecentsList

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.cpp, строка 182 · function

```
FMainMRUFavoritesList * FNiagaraRecentAndFavoritesManager::GetRecentsList(const FAssetData & AssetData) const
```

AST · строки 182–195

```
184 Объявляет — FMainMRUFavoritesList* RecentAssetsList = nullptr;
185 Если (AssetData.GetClass() == UNiagaraEmitter::StaticClass() || AssetData.GetClass() == UNiagaraSystem::StaticClass())
187   Записывает в RecentAssetsList значение RecentAndFavoriteEmittersAndSystem.Get()
189 Иначе
189   Если (AssetData.GetClass() == UNiagaraScript::StaticClass())
191     Записывает в RecentAssetsList значение RecentAndFavoriteModules.Get()
194 Возвращает RecentAssetsList
```

<a id="sym-396706"></a>

## FNiagaraRecentAndFavoritesManager::OnEditorClose

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.cpp, строка 197 · function

```
void FNiagaraRecentAndFavoritesManager::OnEditorClose()
```

AST · строки 197–201

```
199 Вызывает Save()
200 Вызывает GEditor->OnEditorClose().RemoveAll(this)
```

<a id="sym-396707"></a>

## FNiagaraRecentAndFavoritesManager::OnPackageResourceManagerShutdown

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.cpp, строка 203 · function

```
void FNiagaraRecentAndFavoritesManager::OnPackageResourceManagerShutdown()
```

AST · строки 203–207

```
205 Записывает в bCanCheckForPackages значение false
206 Вызывает IPackageResourceManager::GetOnClearPackageResourceManagerDelegate().RemoveAll(this)
```

<a id="sym-396708"></a>

## FNiagaraRecentAndFavoritesManager::Initialize

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.h, строка 18 · prototype

```
void FNiagaraRecentAndFavoritesManager::Initialize()
```

[Разбор связанной реализации](symbols-0397.md#sym-396693)

<a id="sym-396709"></a>

## FNiagaraRecentAndFavoritesManager::Shutdown

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.h, строка 19 · prototype

```
void FNiagaraRecentAndFavoritesManager::Shutdown()
```

[Разбор связанной реализации](symbols-0397.md#sym-396699)

<a id="sym-396710"></a>

## FNiagaraRecentAndFavoritesManager::Save

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.h, строка 21 · prototype

```
void FNiagaraRecentAndFavoritesManager::Save() const
```

[Разбор связанной реализации](symbols-0397.md#sym-396700)

<a id="sym-396711"></a>

## FNiagaraRecentAndFavoritesManager::EmitterUsed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.h, строка 23 · prototype

```
void FNiagaraRecentAndFavoritesManager::EmitterUsed(const UNiagaraEmitter & Emitter)
```

[Разбор связанной реализации](symbols-0397.md#sym-396701)

<a id="sym-396712"></a>

## FNiagaraRecentAndFavoritesManager::SystemUsed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.h, строка 24 · prototype

```
void FNiagaraRecentAndFavoritesManager::SystemUsed(const UNiagaraSystem & System)
```

[Разбор связанной реализации](symbols-0397.md#sym-396702)

<a id="sym-396713"></a>

## FNiagaraRecentAndFavoritesManager::ModuleScriptUsed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.h, строка 25 · prototype

```
void FNiagaraRecentAndFavoritesManager::ModuleScriptUsed(const UNiagaraScript & Script)
```

[Разбор связанной реализации](symbols-0397.md#sym-396703)

<a id="sym-396714"></a>

## FNiagaraRecentAndFavoritesManager::ParameterUsed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.h, строка 26 · prototype

```
void FNiagaraRecentAndFavoritesManager::ParameterUsed(const FNiagaraVariable & VariableBase)
```

[Разбор связанной реализации](symbols-0397.md#sym-396704)

<a id="sym-396715"></a>

## FNiagaraRecentAndFavoritesManager::GetRecentEmitterAndSystemsList

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.h, строка 28 · function

```
const FMainMRUFavoritesList * FNiagaraRecentAndFavoritesManager::GetRecentEmitterAndSystemsList() const
```

Возвращает результат RecentAndFavoriteEmittersAndSystem.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает RecentAndFavoriteEmittersAndSystem.Get()
```

<a id="sym-396716"></a>

## FNiagaraRecentAndFavoritesManager::GetRecentScriptsList

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.h, строка 29 · function

```
const FMainMRUFavoritesList * FNiagaraRecentAndFavoritesManager::GetRecentScriptsList() const
```

Возвращает результат RecentAndFavoriteModules.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает RecentAndFavoriteModules.Get()
```

<a id="sym-396717"></a>

## FNiagaraRecentAndFavoritesManager::GetRecentParametersList

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.h, строка 30 · function

```
const FMainMRUFavoritesList * FNiagaraRecentAndFavoritesManager::GetRecentParametersList() const
```

Возвращает результат RecentAndFavoriteParameters.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает RecentAndFavoriteParameters.Get()
```

<a id="sym-396718"></a>

## FNiagaraRecentAndFavoritesManager::GetRecentsList

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.h, строка 33 · prototype

```
FMainMRUFavoritesList * FNiagaraRecentAndFavoritesManager::GetRecentsList(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0397.md#sym-396705)

<a id="sym-396719"></a>

## FNiagaraRecentAndFavoritesManager::OnEditorClose

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.h, строка 34 · prototype

```
void FNiagaraRecentAndFavoritesManager::OnEditorClose()
```

[Разбор связанной реализации](symbols-0397.md#sym-396706)

<a id="sym-396720"></a>

## FNiagaraRecentAndFavoritesManager::OnPackageResourceManagerShutdown

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.h, строка 35 · prototype

```
void FNiagaraRecentAndFavoritesManager::OnPackageResourceManagerShutdown()
```

[Разбор связанной реализации](symbols-0397.md#sym-396707)

<a id="sym-396721"></a>

## FNiagaraRecentAndFavoritesManager::OnAssetAdded

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.h, строка 37 · prototype

```
void FNiagaraRecentAndFavoritesManager::OnAssetAdded(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0397.md#sym-396694)

<a id="sym-396722"></a>

## FNiagaraRecentAndFavoritesManager::OnAssetRemoved

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.h, строка 38 · prototype

```
void FNiagaraRecentAndFavoritesManager::OnAssetRemoved(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0397.md#sym-396695)

<a id="sym-396723"></a>

## FNiagaraRecentAndFavoritesManager::OnAssetOpenedInEditor

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.h, строка 39 · prototype

```
void FNiagaraRecentAndFavoritesManager::OnAssetOpenedInEditor(UObject * Object,IAssetEditorInstance * AssetEditorInstance) const
```

[Разбор связанной реализации](symbols-0397.md#sym-396696)

<a id="sym-396724"></a>

## FNiagaraRecentAndFavoritesManager::OnAssetRenamed

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.h, строка 40 · prototype

```
void FNiagaraRecentAndFavoritesManager::OnAssetRenamed(const FAssetData & AssetData,const FString & String) const
```

[Разбор связанной реализации](symbols-0397.md#sym-396697)

<a id="sym-396725"></a>

## FNiagaraRecentAndFavoritesManager::OnPluginLoadingPhaseComplete

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraRecentAndFavoritesManager.h, строка 42 · prototype

```
void FNiagaraRecentAndFavoritesManager::OnPluginLoadingPhaseComplete(ELoadingPhase::Type LoadingPhase,bool bSuccess)
```

[Разбор связанной реализации](symbols-0397.md#sym-396698)

<a id="sym-396726"></a>

## UNiagaraScriptFactoryNew::FactoryCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptFactoryNew.h, строка 18 · prototype

```
UObject * UNiagaraScriptFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0387.md#sym-386321)

Комментарий исходника

```
Begin UFactory Interface
```

<a id="sym-396727"></a>

## UNiagaraScriptFactoryNew::GetDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptFactoryNew.h, строка 19 · prototype

```
FText UNiagaraScriptFactoryNew::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386323)

<a id="sym-396728"></a>

## UNiagaraScriptFactoryNew::InitializeScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptFactoryNew.h, строка 23 · prototype

```
void UNiagaraScriptFactoryNew::InitializeScript(UNiagaraScript * Script)
```

[Разбор связанной реализации](symbols-0387.md#sym-386324)

<a id="sym-396729"></a>

## UNiagaraScriptFactoryNew::GetDefaultScriptFromSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptFactoryNew.h, строка 28 · prototype

```
const FSoftObjectPath & UNiagaraScriptFactoryNew::GetDefaultScriptFromSettings(const class UNiagaraEditorSettings * Settings)
```

[Разбор связанной реализации](symbols-0387.md#sym-386322)

Комментарий исходника

```
Gets the script asset to create a new one from that based on the script usage type.
```

<a id="sym-396730"></a>

## UNiagaraScriptFactoryNew::GetAssetTypeActionName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptFactoryNew.h, строка 31 · function

```
FName UNiagaraScriptFactoryNew::GetAssetTypeActionName() const
```

AST · строки 31–31

```
31 Возвращает NAME_None
```

<a id="sym-396731"></a>

## UNiagaraScriptFactoryNew::GetScriptUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptFactoryNew.h, строка 34 · prototype

```
ENiagaraScriptUsage UNiagaraScriptFactoryNew::GetScriptUsage() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386325)

Комментарий исходника

```
Give child factory classes the ability to define which script usage type it represent.
```

<a id="sym-396732"></a>

## UNiagaraModuleScriptFactory::GetNewAssetThumbnailOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptFactoryNew.h, строка 46 · prototype

```
FName UNiagaraModuleScriptFactory::GetNewAssetThumbnailOverride() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386327)

Комментарий исходника

```
Begin UFactory Interface
```

<a id="sym-396733"></a>

## UNiagaraModuleScriptFactory::GetAssetTypeActionName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptFactoryNew.h, строка 52 · prototype

```
FName UNiagaraModuleScriptFactory::GetAssetTypeActionName() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386328)

Комментарий исходника

```
Begin UNiagaraScriptFactoryNew Interface
```

<a id="sym-396734"></a>

## UNiagaraModuleScriptFactory::GetScriptUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptFactoryNew.h, строка 53 · prototype

```
ENiagaraScriptUsage UNiagaraModuleScriptFactory::GetScriptUsage() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386329)

<a id="sym-396735"></a>

## UNiagaraFunctionScriptFactory::GetNewAssetThumbnailOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptFactoryNew.h, строка 66 · prototype

```
FName UNiagaraFunctionScriptFactory::GetNewAssetThumbnailOverride() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386331)

Комментарий исходника

```
Begin UFactory Interface
```

<a id="sym-396736"></a>

## UNiagaraFunctionScriptFactory::GetAssetTypeActionName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptFactoryNew.h, строка 71 · prototype

```
FName UNiagaraFunctionScriptFactory::GetAssetTypeActionName() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386332)

Комментарий исходника

```
Begin UNiagaraScriptFactoryNew Interface
```

<a id="sym-396737"></a>

## UNiagaraFunctionScriptFactory::GetScriptUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptFactoryNew.h, строка 72 · prototype

```
ENiagaraScriptUsage UNiagaraFunctionScriptFactory::GetScriptUsage() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386333)

<a id="sym-396738"></a>

## UNiagaraDynamicInputScriptFactory::GetNewAssetThumbnailOverride

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptFactoryNew.h, строка 85 · prototype

```
FName UNiagaraDynamicInputScriptFactory::GetNewAssetThumbnailOverride() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386335)

Комментарий исходника

```
Begin UFactory Interface
```

<a id="sym-396739"></a>

## UNiagaraDynamicInputScriptFactory::GetAssetTypeActionName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptFactoryNew.h, строка 90 · prototype

```
FName UNiagaraDynamicInputScriptFactory::GetAssetTypeActionName() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386336)

Комментарий исходника

```
Begin UNiagaraScriptFactoryNew Interface
```

<a id="sym-396740"></a>

## UNiagaraDynamicInputScriptFactory::GetScriptUsage

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptFactoryNew.h, строка 91 · prototype

```
ENiagaraScriptUsage UNiagaraDynamicInputScriptFactory::GetScriptUsage() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386337)

<a id="sym-396741"></a>

## UNiagaraScriptSource::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 31 · prototype

```
void UNiagaraScriptSource::PostLoad()
```

[Разбор связанной реализации](symbols-0387.md#sym-386673)

Комментарий исходника

```
UObject interface
```

<a id="sym-396742"></a>

## UNiagaraScriptSource::CreateCompilationCopy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 33 · prototype

```
UNiagaraScriptSource * UNiagaraScriptSource::CreateCompilationCopy(const TArray<ENiagaraScriptUsage> & CompileUsages)
```

[Разбор связанной реализации](symbols-0387.md#sym-386674)

<a id="sym-396743"></a>

## UNiagaraScriptSource::ReleaseCompilationCopy

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 35 · prototype

```
void UNiagaraScriptSource::ReleaseCompilationCopy()
```

[Разбор связанной реализации](symbols-0387.md#sym-386675)

<a id="sym-396744"></a>

## UNiagaraScriptSource::IsSynchronized

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 39 · prototype

```
bool UNiagaraScriptSource::IsSynchronized(const FGuid & InChangeId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386676)

Комментарий исходника

```
UNiagaraScriptSourceBase interface.
virtual ENiagaraScriptCompileStatus Compile(UNiagaraScript* ScriptOwner, FString& OutGraphLevelErrorMessages) override;
```

<a id="sym-396745"></a>

## UNiagaraScriptSource::MarkNotSynchronized

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 40 · prototype

```
void UNiagaraScriptSource::MarkNotSynchronized(FString Reason)
```

[Разбор связанной реализации](symbols-0387.md#sym-386677)

<a id="sym-396746"></a>

## UNiagaraScriptSource::GetChangeID

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 42 · prototype

```
FGuid UNiagaraScriptSource::GetChangeID()
```

[Разбор связанной реализации](symbols-0387.md#sym-386689)

<a id="sym-396747"></a>

## UNiagaraScriptSource::GetOuterEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 43 · prototype

```
FVersionedNiagaraEmitter UNiagaraScriptSource::GetOuterEmitter() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386690)

<a id="sym-396748"></a>

## UNiagaraScriptSource::RegisterVMCompilationIdDependencies

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 45 · prototype

```
void UNiagaraScriptSource::RegisterVMCompilationIdDependencies(FNiagaraScriptHashCollector & Collector,ENiagaraScriptUsage InUsage,const FGuid & InUsageId) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386665)

<a id="sym-396749"></a>

## UNiagaraScriptSource::ComputeVMCompilationId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 46 · prototype

```
void UNiagaraScriptSource::ComputeVMCompilationId(FNiagaraVMExecutableDataId & Id,FNiagaraScriptHashCollector & HashCollector,ENiagaraScriptUsage InUsage,const FGuid & InUsageId) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386666)

<a id="sym-396750"></a>

## UNiagaraScriptSource::RefreshGraphCompileId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 49 · prototype

```
void UNiagaraScriptSource::RefreshGraphCompileId()
```

[Разбор связанной реализации](symbols-0387.md#sym-386667)

Комментарий исходника

```
Will conditionally refresh the graph's CompileId
```

<a id="sym-396751"></a>

## UNiagaraScriptSource::ReportAnalyticsData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 51 · prototype

```
void UNiagaraScriptSource::ReportAnalyticsData(FNiagaraScriptSourceAnalytics & InData) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386668)

<a id="sym-396752"></a>

## UNiagaraScriptSource::GetCompileBaseId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 53 · prototype

```
FGuid UNiagaraScriptSource::GetCompileBaseId(ENiagaraScriptUsage InUsage,const FGuid & InUsageId) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386669)

<a id="sym-396753"></a>

## UNiagaraScriptSource::GetCompileHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 55 · prototype

```
FNiagaraCompileHash UNiagaraScriptSource::GetCompileHash(ENiagaraScriptUsage InUsage,const FGuid & InUsageId) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386670)

<a id="sym-396754"></a>

## UNiagaraScriptSource::PostLoadFromEmitter

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 57 · prototype

```
void UNiagaraScriptSource::PostLoadFromEmitter(FVersionedNiagaraEmitter OwningEmitter)
```

[Разбор связанной реализации](symbols-0387.md#sym-386678)

<a id="sym-396755"></a>

## UNiagaraScriptSource::ComputeObjectNameMap

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 59 · prototype

```
TMap<FName,UNiagaraDataInterface * > UNiagaraScriptSource::ComputeObjectNameMap(UNiagaraSystem & System,ENiagaraScriptUsage Usage,FGuid UsageId,FString EmitterUniqueName) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386681)

<a id="sym-396756"></a>

## UNiagaraScriptSource::AddModuleIfMissing

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 61 · prototype

```
bool UNiagaraScriptSource::AddModuleIfMissing(FString ModulePath,ENiagaraScriptUsage Usage,bool & bOutFoundModule)
```

[Разбор связанной реализации](symbols-0387.md#sym-386682)

<a id="sym-396757"></a>

## UNiagaraScriptSource::MigrateParameterDataToHierarchyRoot

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 63 · prototype

```
void UNiagaraScriptSource::MigrateParameterDataToHierarchyRoot(FVersionedNiagaraScriptData & OwnerData)
```

[Разбор связанной реализации](symbols-0387.md#sym-386683)

<a id="sym-396758"></a>

## UNiagaraScriptSource::FixupRenamedParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 65 · prototype

```
void UNiagaraScriptSource::FixupRenamedParameters(UNiagaraNodeFunctionCall * FunctionCallNode,TConstArrayView<FNiagaraVariable> ModuleInputVariables,FNiagaraParameterStore & RapidIterationParameters,const TArray<FNiagaraVariable> & OldRapidIterationVariables,const FVersionedNiagaraEmitter & Emitter,ENiagaraScriptUsage ScriptUsage) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386684)

<a id="sym-396759"></a>

## UNiagaraScriptSource::InitializeNewParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 66 · prototype

```
void UNiagaraScriptSource::InitializeNewParameters(UNiagaraNodeFunctionCall * FunctionCallNode,TConstArrayView<FNiagaraVariable> ModuleInputVariables,FNiagaraParameterStore & RapidIterationParameters,const FVersionedNiagaraEmitter & VersionedEmitter,ENiagaraScriptUsage ScriptUsage,TSet<FNiagaraVariableBase> & ValidRapidIterationParameters) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386685)

<a id="sym-396760"></a>

## UNiagaraScriptSource::CleanUpOldAndInitializeNewRapidIterationParameters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 68 · prototype

```
void UNiagaraScriptSource::CleanUpOldAndInitializeNewRapidIterationParameters(const FVersionedNiagaraEmitter & Emitter,ENiagaraScriptUsage ScriptUsage,FGuid ScriptUsageId,FNiagaraParameterStore & RapidIterationParameters) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386686)

<a id="sym-396761"></a>

## UNiagaraScriptSource::ForceGraphToRecompileOnNextCheck

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 69 · prototype

```
void UNiagaraScriptSource::ForceGraphToRecompileOnNextCheck()
```

[Разбор связанной реализации](symbols-0387.md#sym-386671)

<a id="sym-396762"></a>

## UNiagaraScriptSource::RefreshFromExternalChanges

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 70 · prototype

```
void UNiagaraScriptSource::RefreshFromExternalChanges()
```

[Разбор связанной реализации](symbols-0387.md#sym-386672)

<a id="sym-396763"></a>

## UNiagaraScriptSource::CollectDataInterfaces

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 72 · prototype

```
void UNiagaraScriptSource::CollectDataInterfaces(TArray<const UNiagaraDataInterfaceBase * > & DataInterfaces) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386691)

<a id="sym-396764"></a>

## UNiagaraScriptSource::SynchronizeGraphParametersWithParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 82 · prototype

```
void UNiagaraScriptSource::SynchronizeGraphParametersWithParameterDefinitions(const TArray<UNiagaraParameterDefinitionsBase * > TargetDefinitions,const TArray<UNiagaraParameterDefinitionsBase * > AllDefinitions,const TSet<FGuid> & AllDefinitionsParameterIds,INiagaraParameterDefinitionsSubscriber * Subscriber,FSynchronizeWithParameterDefinitionsArgs Args)
```

[Разбор связанной реализации](symbols-0387.md#sym-386692)

Комментарий исходника

```
Synchronize all source script variables that have been changed or removed from the parameter definitions to all eligible destination script variables owned by the graph.

 @param TargetDefinitions			The set of parameter definitions that will be synchronized with the graph parameters.
@param AllDefinitions				All parameter definitions in the project. Used to add new subscriptions to definitions if specified in Args.
 @param AllDefinitionsParameterIds	All unique Ids of all parameter definitions.
@param Subscriber					The INiagaraParameterDefinitionsSubscriber that owns the graph. Used to add new subscriptions to definitions if specified in Args.
@param Args							Additional arguments that specify how to perform the synchronization.
```

<a id="sym-396765"></a>

## UNiagaraScriptSource::RenameGraphAssignmentAndSetNodePins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 93 · prototype

```
void UNiagaraScriptSource::RenameGraphAssignmentAndSetNodePins(const FName OldName,const FName NewName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386693)

Комментарий исходника

```
Rename all graph assignment and map set node pins.
 Used when synchronizing definitions with source scripts of systems and emitters.
```

<a id="sym-396766"></a>

## UNiagaraScriptSource::GetLinkedPositionTypeInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 95 · prototype

```
void UNiagaraScriptSource::GetLinkedPositionTypeInputs(const TArray<FNiagaraVariable> & ParametersToCheck,TSet<FNiagaraVariable> & OutLinkedParameters)
```

[Разбор связанной реализации](symbols-0387.md#sym-386694)

<a id="sym-396767"></a>

## UNiagaraScriptSource::ChangedLinkedInputTypes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 96 · prototype

```
void UNiagaraScriptSource::ChangedLinkedInputTypes(const FNiagaraVariable & ParametersToChange,const FNiagaraTypeDefinition & NewType)
```

[Разбор связанной реализации](symbols-0387.md#sym-386695)

<a id="sym-396768"></a>

## UNiagaraScriptSource::ReplaceScriptReferences

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 97 · prototype

```
void UNiagaraScriptSource::ReplaceScriptReferences(UNiagaraScript * OldScript,UNiagaraScript * NewScript)
```

[Разбор связанной реализации](symbols-0387.md#sym-386696)

<a id="sym-396769"></a>

## UNiagaraScriptSource::OnGraphChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 99 · prototype

```
void UNiagaraScriptSource::OnGraphChanged(const FEdGraphEditAction & Action)
```

[Разбор связанной реализации](symbols-0387.md#sym-386687)

<a id="sym-396770"></a>

## UNiagaraScriptSource::OnGraphDataInterfaceChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptSource.h, строка 100 · prototype

```
void UNiagaraScriptSource::OnGraphDataInterfaceChanged()
```

[Разбор связанной реализации](symbols-0387.md#sym-386688)

<a id="sym-396771"></a>

## FNiagaraScriptVariableData::FNiagaraScriptVariableData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 18 · prototype

```
GENERATED_USTRUCT_BODY () FNiagaraScriptVariableData::FNiagaraScriptVariableData()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-396772"></a>

## FNiagaraScriptVariableData::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 20 · prototype

```
void FNiagaraScriptVariableData::Init(const FNiagaraVariable & InVar,const FNiagaraVariableMetaData & InVarMetaData)
```

[Разбор связанной реализации](symbols-0387.md#sym-386707)

<a id="sym-396773"></a>

## FNiagaraScriptVariableData::InitFrom

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 21 · prototype

```
void FNiagaraScriptVariableData::InitFrom(const UNiagaraScriptVariable & Source,bool bCreateNewGuid=true)
```

[Разбор связанной реализации](symbols-0387.md#sym-386708)

<a id="sym-396774"></a>

## FNiagaraScriptVariableData::InitFrom

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 22 · prototype

```
void FNiagaraScriptVariableData::InitFrom(const FNiagaraScriptVariableData & Source,bool bCreateNewGuid=true)
```

[Разбор связанной реализации](symbols-0387.md#sym-386709)

<a id="sym-396775"></a>

## FNiagaraScriptVariableData::AppendCompileHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 41 · prototype

```
bool FNiagaraScriptVariableData::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386710)

Комментарий исходника

```
Entry point for generating the compile hash.
```

<a id="sym-396776"></a>

## FNiagaraScriptVariableData::GetIsStaticSwitch

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 43 · function

```
bool FNiagaraScriptVariableData::GetIsStaticSwitch() const
```

AST · строки 43–43

```
43 Возвращает bIsStaticSwitch
```

<a id="sym-396777"></a>

## FNiagaraScriptVariableData::SetIsStaticSwitch

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 44 · function

```
void FNiagaraScriptVariableData::SetIsStaticSwitch(bool bInIsStaticSwitch)
```

Выполняет присваивание bIsStaticSwitch из bInIsStaticSwitch. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–44

```
44 Записывает в bIsStaticSwitch значение bInIsStaticSwitch
```

<a id="sym-396778"></a>

## FNiagaraScriptVariableData::GetIsSubscribedToParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 46 · function

```
bool FNiagaraScriptVariableData::GetIsSubscribedToParameterDefinitions() const
```

AST · строки 46–46

```
46 Возвращает bSubscribedToParameterDefinitions
```

<a id="sym-396779"></a>

## FNiagaraScriptVariableData::SetIsSubscribedToParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 47 · prototype

```
void FNiagaraScriptVariableData::SetIsSubscribedToParameterDefinitions(bool bInSubscribedToParameterDefinitions)
```

Реализация для этой записи пока не установлена.

<a id="sym-396780"></a>

## FNiagaraScriptVariableData::GetIsOverridingParameterDefinitionsDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 49 · function

```
bool FNiagaraScriptVariableData::GetIsOverridingParameterDefinitionsDefaultValue() const
```

AST · строки 49–49

```
49 Возвращает bOverrideParameterDefinitionsDefaultValue
```

<a id="sym-396781"></a>

## FNiagaraScriptVariableData::SetIsOverridingParameterDefinitionsDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 50 · prototype

```
void FNiagaraScriptVariableData::SetIsOverridingParameterDefinitionsDefaultValue(bool bInOverridingParameterDefinitionsDefaultValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-396782"></a>

## FNiagaraScriptVariableData::GetChangeId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 52 · function

```
const FGuid & FNiagaraScriptVariableData::GetChangeId() const
```

Границы Ctags · строки 52–52

```
52 Возвращает ChangeId
```

<a id="sym-396783"></a>

## FNiagaraScriptVariableData::SetChangeId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 53 · function

```
void FNiagaraScriptVariableData::SetChangeId(const FGuid & NewId)
```

Выполняет присваивание ChangeId из NewId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в ChangeId значение NewId
```

<a id="sym-396784"></a>

## FNiagaraScriptVariableData::UpdateChangeId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 54 · function

```
void FNiagaraScriptVariableData::UpdateChangeId()
```

AST · строки 54–54

```
54 Записывает в ChangeId значение FGuid::NewGuid()
```

<a id="sym-396785"></a>

## FNiagaraScriptVariableData::GetDefaultValueVariant

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 56 · function

```
const FNiagaraVariant & FNiagaraScriptVariableData::GetDefaultValueVariant() const
```

Границы Ctags · строки 56–56

```
56 Возвращает DefaultValueVariant
```

<a id="sym-396786"></a>

## FNiagaraScriptVariableData::SetDefaultValueData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 58 · function

```
void FNiagaraScriptVariableData::SetDefaultValueData(const uint8 * Data)
```

AST · строки 58–64

```
60 Вызывает check(Data)
61 Вызывает AllocateData()
62 Вызывает DefaultValueVariant.SetBytes(Data, DefaultValueVariant.GetNumBytes())
63 Вызывает Variable.SetData(GetDefaultValueData())
```

<a id="sym-396787"></a>

## FNiagaraScriptVariableData::GetDefaultValueData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 66 · function

```
const uint8 * FNiagaraScriptVariableData::GetDefaultValueData() const
```

AST · строки 66–73

```
68 Если (DefaultValueVariant.GetMode() == ENiagaraVariantMode::Bytes)
70   Возвращает DefaultValueVariant.GetBytes()
72 Возвращает nullptr
```

<a id="sym-396788"></a>

## FNiagaraScriptVariableData::CopyDefaultValueDataTo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 75 · function

```
void FNiagaraScriptVariableData::CopyDefaultValueDataTo(uint8 * Dest) const
```

AST · строки 75–80

```
77 Вызывает check(Variable.GetSizeInBytes() == DefaultValueVariant.GetNumBytes())
78 Вызывает check(IsDataAllocated())
79 Вызывает FMemory::Memcpy(Dest, DefaultValueVariant.GetBytes(), DefaultValueVariant.GetNumBytes())
```

<a id="sym-396789"></a>

## FNiagaraScriptVariableData::SetStaticSwitchDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 82 · function

```
void FNiagaraScriptVariableData::SetStaticSwitchDefaultValue(const int32 Value)
```

Выполняет присваивание StaticSwitchDefaultValue из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–85

```
84 Записывает в StaticSwitchDefaultValue значение Value
```

<a id="sym-396790"></a>

## FNiagaraScriptVariableData::GetStaticSwitchDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 87 · function

```
int32 FNiagaraScriptVariableData::GetStaticSwitchDefaultValue() const
```

AST · строки 87–90

```
89 Возвращает StaticSwitchDefaultValue
```

<a id="sym-396791"></a>

## FNiagaraScriptVariableData::AllocateData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 93 · function

```
void FNiagaraScriptVariableData::AllocateData()
```

AST · строки 93–107

```
96 Если (Variable.GetType().IsValid())
98   Если (DefaultValueVariant.GetNumBytes() != Variable.GetSizeInBytes())
101     Объявляет — TArray<uint8> InitialAllocationBytes;
102     Вызывает InitialAllocationBytes.SetNumZeroed(Variable.GetSizeInBytes())
103     Записывает в DefaultValueVariant значение FNiagaraVariant(InitialAllocationBytes)
105   Вызывает Variable.AllocateData()
```

<a id="sym-396792"></a>

## FNiagaraScriptVariableData::IsDataAllocated

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 109 · function

```
bool FNiagaraScriptVariableData::IsDataAllocated() const
```

AST · строки 109–112

```
111 Возвращает DefaultValueVariant.GetNumBytes() > 0 && DefaultValueVariant.GetNumBytes() == Variable.GetSizeInBytes() && Variable.IsDataAllocated()
```

<a id="sym-396793"></a>

## UNiagaraScriptVariable::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 143 · prototype

```
UNiagaraScriptVariable::DECLARE_DELEGATE_OneParam(FOnChanged,const UNiagaraScriptVariable *)
```

Явное объявление · строки 143–143

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnChanged,const UNiagaraScriptVariable *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-396794"></a>

## UNiagaraScriptVariable::PostLoad

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 145 · prototype

```
void UNiagaraScriptVariable::PostLoad()
```

[Разбор связанной реализации](symbols-0387.md#sym-386701)

<a id="sym-396795"></a>

## UNiagaraScriptVariable::PostEditChangeProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 147 · prototype

```
void UNiagaraScriptVariable::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0387.md#sym-386698)

<a id="sym-396796"></a>

## UNiagaraScriptVariable::Init

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 149 · prototype

```
void UNiagaraScriptVariable::Init(const FNiagaraVariable & InVar,const FNiagaraVariableMetaData & InVarMetaData)
```

[Разбор связанной реализации](symbols-0387.md#sym-386699)

<a id="sym-396797"></a>

## UNiagaraScriptVariable::InitFrom

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 150 · prototype

```
void UNiagaraScriptVariable::InitFrom(const UNiagaraScriptVariable * Value,bool bCreateNewGuid=true)
```

[Разбор связанной реализации](symbols-0387.md#sym-386700)

<a id="sym-396798"></a>

## UNiagaraScriptVariable::AppendCompileHash

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 169 · prototype

```
bool UNiagaraScriptVariable::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386702)

Комментарий исходника

```
Entry point for generating the compile hash.
```

<a id="sym-396799"></a>

## UNiagaraScriptVariable::GetIsStaticSwitch

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 171 · function

```
bool UNiagaraScriptVariable::GetIsStaticSwitch() const
```

AST · строки 171–171

```
171 Возвращает bIsStaticSwitch
```

<a id="sym-396800"></a>

## UNiagaraScriptVariable::SetIsStaticSwitch

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 172 · function

```
void UNiagaraScriptVariable::SetIsStaticSwitch(bool bInIsStaticSwitch)
```

Выполняет присваивание bIsStaticSwitch из bInIsStaticSwitch. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–172

```
172 Записывает в bIsStaticSwitch значение bInIsStaticSwitch
```

<a id="sym-396801"></a>

## UNiagaraScriptVariable::GetIsSubscribedToParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 174 · function

```
bool UNiagaraScriptVariable::GetIsSubscribedToParameterDefinitions() const
```

AST · строки 174–174

```
174 Возвращает bSubscribedToParameterDefinitions
```

<a id="sym-396802"></a>

## UNiagaraScriptVariable::SetIsSubscribedToParameterDefinitions

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 175 · prototype

```
void UNiagaraScriptVariable::SetIsSubscribedToParameterDefinitions(bool bInSubscribedToParameterDefinitions)
```

[Разбор связанной реализации](symbols-0387.md#sym-386703)

<a id="sym-396803"></a>

## UNiagaraScriptVariable::GetIsOverridingParameterDefinitionsDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 177 · function

```
bool UNiagaraScriptVariable::GetIsOverridingParameterDefinitionsDefaultValue() const
```

AST · строки 177–177

```
177 Возвращает bOverrideParameterDefinitionsDefaultValue
```

<a id="sym-396804"></a>

## UNiagaraScriptVariable::SetIsOverridingParameterDefinitionsDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 178 · prototype

```
void UNiagaraScriptVariable::SetIsOverridingParameterDefinitionsDefaultValue(bool bInOverridingParameterDefinitionsDefaultValue)
```

[Разбор связанной реализации](symbols-0387.md#sym-386704)

<a id="sym-396805"></a>

## UNiagaraScriptVariable::GetChangeId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 180 · function

```
const FGuid & UNiagaraScriptVariable::GetChangeId() const
```

Границы Ctags · строки 180–180

```
180 Возвращает ChangeId
```

<a id="sym-396806"></a>

## UNiagaraScriptVariable::SetChangeId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 181 · function

```
void UNiagaraScriptVariable::SetChangeId(const FGuid & NewId)
```

Выполняет присваивание ChangeId из NewId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 181–181

```
181 Записывает в ChangeId значение NewId
```

<a id="sym-396807"></a>

## UNiagaraScriptVariable::UpdateChangeId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 182 · function

```
void UNiagaraScriptVariable::UpdateChangeId()
```

AST · строки 182–182

```
182 Записывает в ChangeId значение FGuid::NewGuid()
```

<a id="sym-396808"></a>

## UNiagaraScriptVariable::GetDefaultValueVariant

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 184 · function

```
const FNiagaraVariant & UNiagaraScriptVariable::GetDefaultValueVariant() const
```

Границы Ctags · строки 184–184

```
184 Возвращает DefaultValueVariant
```

<a id="sym-396809"></a>

## UNiagaraScriptVariable::SetDefaultValueData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 186 · function

```
void UNiagaraScriptVariable::SetDefaultValueData(const uint8 * Data)
```

AST · строки 186–192

```
188 Вызывает check(Data)
189 Вызывает AllocateData()
190 Вызывает DefaultValueVariant.SetBytes(Data, DefaultValueVariant.GetNumBytes())
191 Вызывает Variable.SetData(GetDefaultValueData())
```

<a id="sym-396810"></a>

## UNiagaraScriptVariable::GetDefaultValueData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 194 · function

```
const uint8 * UNiagaraScriptVariable::GetDefaultValueData() const
```

AST · строки 194–201

```
196 Если (DefaultValueVariant.GetMode() == ENiagaraVariantMode::Bytes)
198   Возвращает DefaultValueVariant.GetBytes()
200 Возвращает nullptr
```

<a id="sym-396811"></a>

## UNiagaraScriptVariable::CopyDefaultValueDataTo

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 203 · function

```
void UNiagaraScriptVariable::CopyDefaultValueDataTo(uint8 * Dest) const
```

AST · строки 203–208

```
205 Вызывает check(Variable.GetSizeInBytes() == DefaultValueVariant.GetNumBytes())
206 Вызывает check(IsDataAllocated())
207 Вызывает FMemory::Memcpy(Dest, DefaultValueVariant.GetBytes(), DefaultValueVariant.GetNumBytes())
```

<a id="sym-396812"></a>

## UNiagaraScriptVariable::SetStaticSwitchDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 210 · function

```
void UNiagaraScriptVariable::SetStaticSwitchDefaultValue(const int32 Value)
```

Выполняет присваивание StaticSwitchDefaultValue из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 210–213

```
212 Записывает в StaticSwitchDefaultValue значение Value
```

<a id="sym-396813"></a>

## UNiagaraScriptVariable::GetStaticSwitchDefaultValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 215 · function

```
int32 UNiagaraScriptVariable::GetStaticSwitchDefaultValue() const
```

AST · строки 215–218

```
217 Возвращает StaticSwitchDefaultValue
```

<a id="sym-396814"></a>

## UNiagaraScriptVariable::DefaultsAreEquivalent

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 220 · prototype

```
bool UNiagaraScriptVariable::DefaultsAreEquivalent(const UNiagaraScriptVariable * ScriptVarA,const UNiagaraScriptVariable * ScriptVarB)
```

[Разбор связанной реализации](symbols-0387.md#sym-386705)

<a id="sym-396815"></a>

## UNiagaraScriptVariable::GenerateStableGuid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 222 · prototype

```
FGuid UNiagaraScriptVariable::GenerateStableGuid(const UNiagaraScriptVariable * ScriptVariable)
```

[Разбор связанной реализации](symbols-0387.md#sym-386706)

<a id="sym-396816"></a>

## UNiagaraScriptVariable::AllocateData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 225 · function

```
void UNiagaraScriptVariable::AllocateData()
```

AST · строки 225–239

```
228 Если (Variable.GetType().IsValid())
230   Если (DefaultValueVariant.GetNumBytes() != Variable.GetSizeInBytes())
233     Объявляет — TArray<uint8> InitialAllocationBytes;
234     Вызывает InitialAllocationBytes.SetNumZeroed(Variable.GetSizeInBytes())
235     Записывает в DefaultValueVariant значение FNiagaraVariant(InitialAllocationBytes)
237   Вызывает Variable.AllocateData()
```

<a id="sym-396817"></a>

## UNiagaraScriptVariable::IsDataAllocated

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraScriptVariable.h, строка 241 · function

```
bool UNiagaraScriptVariable::IsDataAllocated() const
```

AST · строки 241–244

```
243 Возвращает DefaultValueVariant.GetNumBytes() > 0 && DefaultValueVariant.GetNumBytes() == Variable.GetSizeInBytes() && Variable.IsDataAllocated()
```

<a id="sym-396818"></a>

## FNiagaraSpawnShortcut::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSpawnShortcut.h, строка 12 · prototype

```
FNiagaraSpawnShortcut::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-396819"></a>

## UNiagaraStackEditorData::GetStackEntryIsRenamePending

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 44 · prototype

```
bool UNiagaraStackEditorData::GetStackEntryIsRenamePending(const FString & StackEntryKey) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386716)

Комментарий исходника

```
Gets whether or not a stack entry has a rename pending.
@param StackEntryKey A unique key for the stack entry.
```

<a id="sym-396820"></a>

## UNiagaraStackEditorData::SetStackEntryIsRenamePending

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 51 · prototype

```
void UNiagaraStackEditorData::SetStackEntryIsRenamePending(const FString & StackEntryKey,bool bIsRenamePending)
```

[Разбор связанной реализации](symbols-0387.md#sym-386717)

Комментарий исходника

```
Sets whether or not a stack entry has a rename pending.
@param StackEntryKey A unique key for the stack entry.
@param bIsRenamePending Whether or not the stack entry has a rename pending.
```

<a id="sym-396821"></a>

## UNiagaraStackEditorData::GetStackEntryIsExpanded

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 58 · prototype

```
bool UNiagaraStackEditorData::GetStackEntryIsExpanded(const FString & StackEntryKey,bool bIsExpandedDefault) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386718)

Комментарий исходника

```
Gets whether or not a stack entry is Expanded.
@param bIsExpandedDefault The default value to return if the expanded state hasn't been set for the stack entry.
@param StackItemKey A unique key for the entry.
```

<a id="sym-396822"></a>

## UNiagaraStackEditorData::SetStackEntryIsExpanded

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 65 · prototype

```
void UNiagaraStackEditorData::SetStackEntryIsExpanded(const FString & StackEntryKey,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0387.md#sym-386719)

Комментарий исходника

```
Sets whether or not a stack entry is Expanded.
@param StackEntryKey A unique key for the entry.
@param bIsExpanded Whether or not the entry is expanded.
```

<a id="sym-396823"></a>

## UNiagaraStackEditorData::GetStackEntryIsExpandedInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 72 · prototype

```
bool UNiagaraStackEditorData::GetStackEntryIsExpandedInOverview(const FString & StackEntryKey,bool bIsExpandedDefault) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386720)

Комментарий исходника

```
Gets whether or not a stack entry is Expanded.
@param bIsExpandedDefault The default value to return if the expanded state hasn't been set for the stack entry.
@param StackItemKey A unique key for the entry.
```

<a id="sym-396824"></a>

## UNiagaraStackEditorData::SetStackEntryIsExpandedInOverview

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 79 · prototype

```
void UNiagaraStackEditorData::SetStackEntryIsExpandedInOverview(const FString & StackEntryKey,bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0387.md#sym-386721)

Комментарий исходника

```
Sets whether or not a stack entry is Expanded.
@param StackEntryKey A unique key for the entry.
@param bIsExpanded Whether or not the entry is expanded.
```

<a id="sym-396825"></a>

## UNiagaraStackEditorData::GetStackEntryWasExpandedPreSearch

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 86 · prototype

```
bool UNiagaraStackEditorData::GetStackEntryWasExpandedPreSearch(const FString & StackEntryKey,bool bWasExpandedPreSearchDefault) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386722)

Комментарий исходника

```
Gets whether or not a stack entry was Expanded before triggering a stack search.
@param bWasExpandedPreSearchDefault The default value to to return if the pre-search expanded state hasn't been set for the stack entry.
@param StackEntryKey a unique key for the entry.
```

<a id="sym-396826"></a>

## UNiagaraStackEditorData::SetStackEntryWasExpandedPreSearch

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 93 · prototype

```
void UNiagaraStackEditorData::SetStackEntryWasExpandedPreSearch(const FString & StackEntryKey,bool bWasExpandedPreSearch)
```

[Разбор связанной реализации](symbols-0387.md#sym-386723)

Комментарий исходника

```
Sets whether or not a stack entry was Expanded before a stack search was triggered.
@param StackEntryKey A unique key for the entry.
@param bWasExpandedPreSearch Whether or not the entry was expanded pre-search.
```

<a id="sym-396827"></a>

## UNiagaraStackEditorData::GetAllStackNotes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 95 · prototype

```
const TMap<FString,FNiagaraStackNoteData> & UNiagaraStackEditorData::GetAllStackNotes()
```

[Разбор связанной реализации](symbols-0387.md#sym-386724)

<a id="sym-396828"></a>

## UNiagaraStackEditorData::GetStackNote

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 96 · prototype

```
TOptional<FNiagaraStackNoteData> UNiagaraStackEditorData::GetStackNote(const FString & StackEntryKey)
```

[Разбор связанной реализации](symbols-0387.md#sym-386725)

<a id="sym-396829"></a>

## UNiagaraStackEditorData::HasStackNote

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 97 · prototype

```
bool UNiagaraStackEditorData::HasStackNote(const FString & StackEntryKey)
```

[Разбор связанной реализации](symbols-0387.md#sym-386726)

<a id="sym-396830"></a>

## UNiagaraStackEditorData::AddOrReplaceStackNote

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 98 · prototype

```
void UNiagaraStackEditorData::AddOrReplaceStackNote(const FString & StackEntryKey,FNiagaraStackNoteData NewStackMessage,bool bBroadcast=true)
```

[Разбор связанной реализации](symbols-0387.md#sym-386727)

<a id="sym-396831"></a>

## UNiagaraStackEditorData::DeleteStackNote

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 99 · prototype

```
void UNiagaraStackEditorData::DeleteStackNote(const FString & StackEntryKey)
```

[Разбор связанной реализации](symbols-0387.md#sym-386728)

<a id="sym-396832"></a>

## UNiagaraStackEditorData::TransferDeprecatedStackNotes

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 101 · prototype

```
void UNiagaraStackEditorData::TransferDeprecatedStackNotes(const UNiagaraNodeFunctionCall & FunctionCallNode)
```

[Разбор связанной реализации](symbols-0387.md#sym-386729)

<a id="sym-396833"></a>

## UNiagaraStackEditorData::GetStackEntryInlineDisplayMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 106 · prototype

```
ENiagaraStackEntryInlineDisplayMode UNiagaraStackEditorData::GetStackEntryInlineDisplayMode(const FString & StackEntryKey) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386730)

Комментарий исходника

```
Gets whether or not this entry should display all of its content inline.
```

<a id="sym-396834"></a>

## UNiagaraStackEditorData::SetStackEntryInlineDisplayMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 111 · prototype

```
void UNiagaraStackEditorData::SetStackEntryInlineDisplayMode(const FString & StackEntryKey,ENiagaraStackEntryInlineDisplayMode InlineDisplayMode)
```

[Разбор связанной реализации](symbols-0387.md#sym-386731)

Комментарий исходника

```
Sets whether or not this entry should display all of its content inline.
```

<a id="sym-396835"></a>

## UNiagaraStackEditorData::GetStackItemShowAdvanced

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 118 · prototype

```
bool UNiagaraStackEditorData::GetStackItemShowAdvanced(const FString & StackEntryKey,bool bShowAdvancedDefault) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386732)

Комментарий исходника

```
Gets whether or not a stack item is showing advanced items.
@param StackItemKey A unique key for the entry.
@param bIsExpandedDefault The default value to return if the expanded state hasn't been set for the stack entry.
```

<a id="sym-396836"></a>

## UNiagaraStackEditorData::SetStackItemShowAdvanced

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 125 · prototype

```
void UNiagaraStackEditorData::SetStackItemShowAdvanced(const FString & StackEntryKey,bool bShowAdanced)
```

[Разбор связанной реализации](symbols-0387.md#sym-386733)

Комментарий исходника

```
Sets whether or not a stack entry is showing advanced items.
@param StackEntryKey A unique key for the entry.
@param bIsExpanded Whether or not the entry is expanded.
```

<a id="sym-396837"></a>

## UNiagaraStackEditorData::GetStackEntryActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 132 · prototype

```
FText UNiagaraStackEditorData::GetStackEntryActiveSection(const FString & StackEntryKey,FText ActiveSectionDefault) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386734)

Комментарий исходника

```
Gets the active section for a stack entry.
@param StackItemKey A unique key for the entry.
@param ActiveSectionDefault The default value to return if an active section has not been set before.
```

<a id="sym-396838"></a>

## UNiagaraStackEditorData::SetStackEntryActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 139 · prototype

```
void UNiagaraStackEditorData::SetStackEntryActiveSection(const FString & StackEntryKey,FText ActiveSection)
```

[Разбор связанной реализации](symbols-0387.md#sym-386735)

Комментарий исходника

```
Sets the active section for a stack entry.
@param StackItemKey A unique key for the entry.
@param SelectedSection The selected section for the entry.
```

<a id="sym-396839"></a>

## UNiagaraStackEditorData::ClearStackEntryActiveSection

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 141 · prototype

```
void UNiagaraStackEditorData::ClearStackEntryActiveSection(const FString & StackEntryKey)
```

[Разбор связанной реализации](symbols-0387.md#sym-386736)

<a id="sym-396840"></a>

## UNiagaraStackEditorData::GetStackEntryDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 147 · prototype

```
const FText * UNiagaraStackEditorData::GetStackEntryDisplayName(const FString & StackEntryKey) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386737)

Комментарий исходника

```
Gets a stack entry's display name. Returns null if none is found.
@param StackEntryKey A unique key for the stack entry.
```

<a id="sym-396841"></a>

## UNiagaraStackEditorData::GetAllStackEntryDisplayNames

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 152 · function

```
const TMap<FString,FText> & UNiagaraStackEditorData::GetAllStackEntryDisplayNames() const
```

Границы Ctags · строки 152–152

```
152 Возвращает StackEntryKeyToDisplayName
```

<a id="sym-396842"></a>

## UNiagaraStackEditorData::SetStackEntryDisplayName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 159 · prototype

```
void UNiagaraStackEditorData::SetStackEntryDisplayName(const FString & StackEntryKey,const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386738)

Комментарий исходника

```
Sets a stack entry's display name.
@param StackEntryKey A unique key for the stack entry.
@param InDisplayName The display name to set for this entry.
```

<a id="sym-396843"></a>

## UNiagaraStackEditorData::GetShowOnlyModified

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 162 · prototype

```
bool UNiagaraStackEditorData::GetShowOnlyModified() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386739)

Комментарий исходника

```
Gets whether or not only modified properties should be shown in the stack.
```

<a id="sym-396844"></a>

## UNiagaraStackEditorData::SetShowOnlyModified

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 165 · prototype

```
void UNiagaraStackEditorData::SetShowOnlyModified(bool bInShowOnlyModified)
```

[Разбор связанной реализации](symbols-0387.md#sym-386740)

Комментарий исходника

```
Sets whether or not only modified properties should be shown in the stack.
```

<a id="sym-396845"></a>

## UNiagaraStackEditorData::GetShowAllAdvanced

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 168 · prototype

```
bool UNiagaraStackEditorData::GetShowAllAdvanced() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386741)

Комментарий исходника

```
Gets whether or not all advanced items should be shown in the stack.
```

<a id="sym-396846"></a>

## UNiagaraStackEditorData::SetShowAllAdvanced

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 171 · prototype

```
void UNiagaraStackEditorData::SetShowAllAdvanced(bool bInShowAllAdvanced)
```

[Разбор связанной реализации](symbols-0387.md#sym-386742)

Комментарий исходника

```
Sets whether or not all advanced items should be shown in the stack.
```

<a id="sym-396847"></a>

## UNiagaraStackEditorData::GetShowOutputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 174 · prototype

```
bool UNiagaraStackEditorData::GetShowOutputs() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386743)

Комментарий исходника

```
Gets whether or not item outputs should be shown in the stack.
```

<a id="sym-396848"></a>

## UNiagaraStackEditorData::SetShowOutputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 177 · prototype

```
void UNiagaraStackEditorData::SetShowOutputs(bool bInShowOutputs)
```

[Разбор связанной реализации](symbols-0387.md#sym-386744)

Комментарий исходника

```
Sets whether or not item outputs should be shown in the stack.
```

<a id="sym-396849"></a>

## UNiagaraStackEditorData::GetShowLinkedInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 180 · prototype

```
bool UNiagaraStackEditorData::GetShowLinkedInputs() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386745)

Комментарий исходника

```
Gets whether or not item linked script inputs should be shown in the stack.
```

<a id="sym-396850"></a>

## UNiagaraStackEditorData::SetShowLinkedInputs

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 183 · prototype

```
void UNiagaraStackEditorData::SetShowLinkedInputs(bool bInShowLinkedInputs)
```

[Разбор связанной реализации](symbols-0387.md#sym-386746)

Комментарий исходника

```
Sets whether or not item linked script inputs should be shown in the stack.
```

<a id="sym-396851"></a>

## UNiagaraStackEditorData::GetShowOnlyIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 186 · prototype

```
bool UNiagaraStackEditorData::GetShowOnlyIssues() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386747)

Комментарий исходника

```
Gets whether or not only modules that have issues should be shown in the stack.
```

<a id="sym-396852"></a>

## UNiagaraStackEditorData::SetShowOnlyIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 189 · prototype

```
void UNiagaraStackEditorData::SetShowOnlyIssues(bool bInShowIssues)
```

[Разбор связанной реализации](symbols-0387.md#sym-386748)

Комментарий исходника

```
Sets whether or not only modules that haves issues should be shown in the stack.
```

<a id="sym-396853"></a>

## UNiagaraStackEditorData::GetLastScrollPosition

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 192 · prototype

```
double UNiagaraStackEditorData::GetLastScrollPosition() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386749)

Комментарий исходника

```
Gets the last scroll position for the associated stack.
```

<a id="sym-396854"></a>

## UNiagaraStackEditorData::SetLastScrollPosition

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 195 · prototype

```
void UNiagaraStackEditorData::SetLastScrollPosition(double InLastScrollPosition)
```

[Разбор связанной реализации](symbols-0387.md#sym-386750)

Комментарий исходника

```
Sets the last scroll position for the associated stack.
```

<a id="sym-396855"></a>

## UNiagaraStackEditorData::DismissStackIssue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 200 · prototype

```
void UNiagaraStackEditorData::DismissStackIssue(FString IssueId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386751)

Комментарий исходника

```
@param Issue the issue to be dismissed (not fixed).
```

<a id="sym-396856"></a>

## UNiagaraStackEditorData::UndismissAllIssues

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 203 · prototype

```
void UNiagaraStackEditorData::UndismissAllIssues()
```

[Разбор связанной реализации](symbols-0387.md#sym-386752)

Комментарий исходника

```
Restores all the dismissed issues so that the user can see them and choose what to do.
```

<a id="sym-396857"></a>

## UNiagaraStackEditorData::GetDismissedStackIssueIds

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 206 · prototype

```
const TArray<FString> & UNiagaraStackEditorData::GetDismissedStackIssueIds()
```

[Разбор связанной реализации](symbols-0387.md#sym-386753)

Комментарий исходника

```
Gets a reference to the dismissed stack issue array
```

<a id="sym-396858"></a>

## UNiagaraStackEditorData::GetStatelessModuleShowWhenDisabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 212 · prototype

```
bool UNiagaraStackEditorData::GetStatelessModuleShowWhenDisabled(const FString & StackEntryKey) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386754)

Комментарий исходника

```
Gets whether or not a stateless module item should be shown when it's disabled.
@param StackEntryKey A unique key for the entry.
```

<a id="sym-396859"></a>

## UNiagaraStackEditorData::SetStatelessModuleShowWhenDisabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackEditorData.h, строка 219 · prototype

```
void UNiagaraStackEditorData::SetStatelessModuleShowWhenDisabled(const FString & StackEntryKey,bool bInShowWhenDisabled)
```

[Разбор связанной реализации](symbols-0387.md#sym-386755)

Комментарий исходника

```
Sets whether or not a stateless module item should be shown when it's disabled.
@param StackEntryKey A unique key for the entry.
@param bInShowWhenDisabled Whether or not the item should be shown when disabled.
```

<a id="sym-396860"></a>

## FNiagaraStackFunctionInputBinder::FNiagaraStackFunctionInputBinder

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackFunctionInputBinder.h, строка 20 · prototype

```
FNiagaraStackFunctionInputBinder::FNiagaraStackFunctionInputBinder()
```

[Разбор связанной реализации](symbols-0387.md#sym-386756)

<a id="sym-396861"></a>

## FNiagaraStackFunctionInputBinder::TryBind

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackFunctionInputBinder.h, строка 22 · prototype

```
bool FNiagaraStackFunctionInputBinder::TryBind(UNiagaraScript * InScript,TArray<UNiagaraScript * > InDependentScripts,FCompileConstantResolver InConstantResolver,FString InOwningEmitterUniqueName,UNiagaraNodeFunctionCall * InFunctionCallNode,FName InMetaDataKey,FString InMetaDataValue,TOptional<FNiagaraTypeDefinition> InInputType,bool bInIsRequired,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0387.md#sym-386757)

<a id="sym-396862"></a>

## FNiagaraStackFunctionInputBinder::TryBind

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackFunctionInputBinder.h, строка 34 · prototype

```
bool FNiagaraStackFunctionInputBinder::TryBind(UNiagaraScript * InScript,TArray<UNiagaraScript * > InDependentScripts,FCompileConstantResolver InConstantResolver,FString InOwningEmitterUniqueName,UNiagaraNodeFunctionCall * InFunctionCallNode,FName InInputName,TOptional<FNiagaraTypeDefinition> InInputType,bool bInIsRequired,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0387.md#sym-386759)

<a id="sym-396863"></a>

## FNiagaraStackFunctionInputBinder::IsValid

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackFunctionInputBinder.h, строка 45 · prototype

```
bool FNiagaraStackFunctionInputBinder::IsValid() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386762)

<a id="sym-396864"></a>

## FNiagaraStackFunctionInputBinder::Reset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackFunctionInputBinder.h, строка 47 · prototype

```
void FNiagaraStackFunctionInputBinder::Reset()
```

[Разбор связанной реализации](symbols-0387.md#sym-386763)

<a id="sym-396865"></a>

## FNiagaraStackFunctionInputBinder::GetInputName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackFunctionInputBinder.h, строка 49 · prototype

```
FName FNiagaraStackFunctionInputBinder::GetInputName() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386764)

<a id="sym-396866"></a>

## FNiagaraStackFunctionInputBinder::GetInputType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackFunctionInputBinder.h, строка 51 · prototype

```
FNiagaraTypeDefinition FNiagaraStackFunctionInputBinder::GetInputType() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386765)

<a id="sym-396867"></a>

## FNiagaraStackFunctionInputBinder::GetFunctionCallNode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackFunctionInputBinder.h, строка 53 · prototype

```
UNiagaraNodeFunctionCall * FNiagaraStackFunctionInputBinder::GetFunctionCallNode() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386766)

<a id="sym-396868"></a>

## FNiagaraStackFunctionInputBinder::GetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackFunctionInputBinder.h, строка 56 · function

```
ValueType FNiagaraStackFunctionInputBinder::GetValue() const
```

AST · строки 56–62

```
58 Вызывает checkf(sizeof(ValueType) == InputType.GetSize(), TEXT("ValueType size doesn't match bound value size"))
59 Объявляет — ValueType Value;
60 Вызывает FMemory::Memcpy(&Value, GetData().GetData(), InputType.GetSize())
61 Возвращает Value
```

<a id="sym-396869"></a>

## FNiagaraStackFunctionInputBinder::SetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackFunctionInputBinder.h, строка 65 · function

```
void FNiagaraStackFunctionInputBinder::SetValue(const ValueType & InValue)
```

AST · строки 65–68

```
67 Вызывает SetData((uint8*)&InValue, sizeof(ValueType))
```

<a id="sym-396870"></a>

## FNiagaraStackFunctionInputBinder::GetData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackFunctionInputBinder.h, строка 70 · prototype

```
TArray<uint8> FNiagaraStackFunctionInputBinder::GetData() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386767)

<a id="sym-396871"></a>

## FNiagaraStackFunctionInputBinder::SetData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackFunctionInputBinder.h, строка 72 · prototype

```
void FNiagaraStackFunctionInputBinder::SetData(const uint8 * InValue,int32 InSize)
```

[Разбор связанной реализации](symbols-0387.md#sym-386768)

<a id="sym-396872"></a>

## FNiagaraStackFunctionInputBinder::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackFunctionInputBinder.h, строка 75 · prototype

```
FNiagaraStackFunctionInputBinder::DECLARE_DELEGATE_RetVal_OneParam(bool,FInputMatchesPredicate,FNiagaraVariable)
```

Явное объявление · строки 75–75

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FInputMatchesPredicate,FNiagaraVariable). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-396873"></a>

## FNiagaraStackFunctionInputBinder::TryBindInternal

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackFunctionInputBinder.h, строка 78 · prototype

```
bool FNiagaraStackFunctionInputBinder::TryBindInternal(UNiagaraScript * InScript,TArray<UNiagaraScript * > InDependentScripts,FCompileConstantResolver InConstantResolver,FString InOwningEmitterUniqueName,UNiagaraNodeFunctionCall * InFunctionCallNode,FInputMatchesPredicate InputMatchesCallback,FText InputMatchDescription,TOptional<FNiagaraTypeDefinition> InInputType,bool bInIsRequired,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0387.md#sym-386761)

<a id="sym-396874"></a>

## FNiagaraStackFunctionInputBinder::GetChangeIdFromFunctionScript

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackFunctionInputBinder.h, строка 90 · prototype

```
FGuid FNiagaraStackFunctionInputBinder::GetChangeIdFromFunctionScript() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386769)

<a id="sym-396875"></a>

## FNiagaraStackFunctionInputBinder::RefreshGraphPins

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackFunctionInputBinder.h, строка 92 · prototype

```
void FNiagaraStackFunctionInputBinder::RefreshGraphPins() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386770)

<a id="sym-396876"></a>

## FNiagaraStackFunctionInputBinder::GetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackFunctionInputBinder.h, строка 121 · function

```
bool FNiagaraStackFunctionInputBinder::GetValue() const
```

Границы Ctags · строки 121–127

```
123 Вызывает check(InputType.IsSameBaseDefinition(FNiagaraTypeDefinition::GetBoolDef()))
124 Объявляет — TArray<uint8> ValueData = GetData();
125 Объявляет — FNiagaraBool* BoolStruct = (FNiagaraBool*)ValueData.GetData();
126 Возвращает BoolStruct->GetValue()
```

<a id="sym-396877"></a>

## FNiagaraStackFunctionInputBinder::SetValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraStackFunctionInputBinder.h, строка 130 · function

```
void FNiagaraStackFunctionInputBinder::SetValue(const bool & bInValue)
```

Границы Ctags · строки 130–135

```
132 Вызывает check(InputType.IsSameBaseDefinition(FNiagaraTypeDefinition::GetBoolDef()))
133 Объявляет — FNiagaraBool BoolStruct(bInValue);
134 Вызывает SetData((uint8*)(&BoolStruct), sizeof(FNiagaraBool))
```

<a id="sym-396878"></a>

## UNiagaraSystemEditorFolder::GetFolderName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 23 · prototype

```
const FName UNiagaraSystemEditorFolder::GetFolderName() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386825)

<a id="sym-396879"></a>

## UNiagaraSystemEditorFolder::SetFolderName

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 25 · prototype

```
void UNiagaraSystemEditorFolder::SetFolderName(FName InFolderName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386826)

<a id="sym-396880"></a>

## UNiagaraSystemEditorFolder::GetChildFolders

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 27 · prototype

```
const TArray<UNiagaraSystemEditorFolder * > & UNiagaraSystemEditorFolder::GetChildFolders() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386827)

<a id="sym-396881"></a>

## UNiagaraSystemEditorFolder::AddChildFolder

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 29 · prototype

```
void UNiagaraSystemEditorFolder::AddChildFolder(UNiagaraSystemEditorFolder * ChildFolder)
```

[Разбор связанной реализации](symbols-0387.md#sym-386828)

<a id="sym-396882"></a>

## UNiagaraSystemEditorFolder::RemoveChildFolder

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 31 · prototype

```
void UNiagaraSystemEditorFolder::RemoveChildFolder(UNiagaraSystemEditorFolder * ChildFolder)
```

[Разбор связанной реализации](symbols-0387.md#sym-386829)

<a id="sym-396883"></a>

## UNiagaraSystemEditorFolder::GetChildEmitterHandleIds

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 33 · prototype

```
const TArray<FGuid> & UNiagaraSystemEditorFolder::GetChildEmitterHandleIds() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386830)

<a id="sym-396884"></a>

## UNiagaraSystemEditorFolder::AddChildEmitterHandleId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 35 · prototype

```
void UNiagaraSystemEditorFolder::AddChildEmitterHandleId(FGuid ChildEmitterHandleId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386831)

<a id="sym-396885"></a>

## UNiagaraSystemEditorFolder::RemoveChildEmitterHandleId

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 37 · prototype

```
void UNiagaraSystemEditorFolder::RemoveChildEmitterHandleId(FGuid ChildEmitterHandleId)
```

[Разбор связанной реализации](symbols-0387.md#sym-386832)

<a id="sym-396886"></a>

## UNiagaraSystemEditorData::UNiagaraSystemEditorData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 75 · prototype

```
UNiagaraSystemEditorData::UNiagaraSystemEditorData(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0387.md#sym-386833)

<a id="sym-396887"></a>

## UNiagaraSystemEditorData::PostInitProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 77 · prototype

```
void UNiagaraSystemEditorData::PostInitProperties()
```

[Разбор связанной реализации](symbols-0387.md#sym-386834)

<a id="sym-396888"></a>

## UNiagaraSystemEditorData::PostLoadFromOwner

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 79 · prototype

```
void UNiagaraSystemEditorData::PostLoadFromOwner(UObject * InOwner)
```

[Разбор связанной реализации](symbols-0387.md#sym-386835)

<a id="sym-396889"></a>

## UNiagaraSystemEditorData::DeclareConstructClasses

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 81 · prototype

```
void UNiagaraSystemEditorData::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0387.md#sym-386836)

<a id="sym-396890"></a>

## UNiagaraSystemEditorData::GetRootFolder

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 85 · prototype

```
UNiagaraSystemEditorFolder & UNiagaraSystemEditorData::GetRootFolder() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386837)

Комментарий исходника

```
Gets the root folder for UI folders for emitters.
```

<a id="sym-396891"></a>

## UNiagaraSystemEditorData::GetStackEditorData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 88 · prototype

```
UNiagaraStackEditorData & UNiagaraSystemEditorData::GetStackEditorData() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386838)

Комментарий исходника

```
Gets the stack editor data for the system.
```

<a id="sym-396892"></a>

## UNiagaraSystemEditorData::GetOwnerTransform

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 90 · function

```
const FTransform & UNiagaraSystemEditorData::GetOwnerTransform() const
```

Границы Ctags · строки 90–92

```
91 Возвращает OwnerTransform
```

<a id="sym-396893"></a>

## UNiagaraSystemEditorData::SetOwnerTransform

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 94 · function

```
void UNiagaraSystemEditorData::SetOwnerTransform(const FTransform & InTransform)
```

Выполняет присваивание OwnerTransform из InTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–96

```
95 Записывает в OwnerTransform значение InTransform
```

<a id="sym-396894"></a>

## UNiagaraSystemEditorData::GetPlaybackRange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 98 · prototype

```
TRange<float> UNiagaraSystemEditorData::GetPlaybackRange() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386839)

<a id="sym-396895"></a>

## UNiagaraSystemEditorData::SetPlaybackRange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 100 · prototype

```
void UNiagaraSystemEditorData::SetPlaybackRange(TRange<float> InPlaybackRange)
```

[Разбор связанной реализации](symbols-0387.md#sym-386840)

<a id="sym-396896"></a>

## UNiagaraSystemEditorData::GetPlaybackFrameRate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 102 · function

```
FFrameRate UNiagaraSystemEditorData::GetPlaybackFrameRate() const
```

AST · строки 102–102

```
102 Возвращает PlaybackFrameRate
```

<a id="sym-396897"></a>

## UNiagaraSystemEditorData::SetPlaybackFrameRate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 104 · prototype

```
void UNiagaraSystemEditorData::SetPlaybackFrameRate(const FFrameRate InPlaybackFrameRate)
```

[Разбор связанной реализации](symbols-0387.md#sym-386841)

<a id="sym-396898"></a>

## UNiagaraSystemEditorData::GetLockPlaybackFrameRate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 106 · function

```
bool UNiagaraSystemEditorData::GetLockPlaybackFrameRate() const
```

AST · строки 106–106

```
106 Возвращает bLockPlaybackFrameRate
```

<a id="sym-396899"></a>

## UNiagaraSystemEditorData::SetLockPlaybackFrameRate

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 108 · prototype

```
void UNiagaraSystemEditorData::SetLockPlaybackFrameRate(bool bInLockPlaybackFrameRate)
```

[Разбор связанной реализации](symbols-0387.md#sym-386842)

<a id="sym-396900"></a>

## UNiagaraSystemEditorData::GetSystemOverviewGraph

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 110 · prototype

```
UEdGraph * UNiagaraSystemEditorData::GetSystemOverviewGraph() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386843)

<a id="sym-396901"></a>

## UNiagaraSystemEditorData::GetSystemOverviewGraphViewSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 112 · prototype

```
const FNiagaraGraphViewSettings & UNiagaraSystemEditorData::GetSystemOverviewGraphViewSettings() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386844)

<a id="sym-396902"></a>

## UNiagaraSystemEditorData::SetSystemOverviewGraphViewSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 114 · prototype

```
void UNiagaraSystemEditorData::SetSystemOverviewGraphViewSettings(const FNiagaraGraphViewSettings & InOverviewGraphViewSettings)
```

[Разбор связанной реализации](symbols-0387.md#sym-386845)

<a id="sym-396903"></a>

## UNiagaraSystemEditorData::GetOwningSystemIsPlaceholder

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 116 · prototype

```
bool UNiagaraSystemEditorData::GetOwningSystemIsPlaceholder() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386846)

<a id="sym-396904"></a>

## UNiagaraSystemEditorData::SetOwningSystemIsPlaceholder

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 118 · prototype

```
void UNiagaraSystemEditorData::SetOwningSystemIsPlaceholder(bool bInSystemIsPlaceholder,UNiagaraSystem & OwnerSystem)
```

[Разбор связанной реализации](symbols-0387.md#sym-386847)

<a id="sym-396905"></a>

## UNiagaraSystemEditorData::SynchronizeOverviewGraphWithSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 120 · prototype

```
void UNiagaraSystemEditorData::SynchronizeOverviewGraphWithSystem(UNiagaraSystem & OwnerSystem)
```

[Разбор связанной реализации](symbols-0387.md#sym-386851)

<a id="sym-396906"></a>

## UNiagaraSystemEditorData::InitOnSyncScriptVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 122 · prototype

```
void UNiagaraSystemEditorData::InitOnSyncScriptVariables(UNiagaraSystem & System)
```

[Разбор связанной реализации](symbols-0387.md#sym-386854)

<a id="sym-396907"></a>

## UNiagaraSystemEditorData::SyncUserScriptVariables

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 124 · prototype

```
void UNiagaraSystemEditorData::SyncUserScriptVariables(UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0387.md#sym-386855)

<a id="sym-396908"></a>

## UNiagaraSystemEditorData::OnUserParameterScriptVariablesSynced

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 125 · function

```
FOnUserParameterScriptVariablesSynced & UNiagaraSystemEditorData::OnUserParameterScriptVariablesSynced()
```

Границы Ctags · строки 125–125

```
125 Возвращает OnUserParameterScriptVariablesSyncedDelegate
```

<a id="sym-396909"></a>

## UNiagaraSystemEditorData::FindOrAddUserScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 127 · prototype

```
UNiagaraScriptVariable * UNiagaraSystemEditorData::FindOrAddUserScriptVariable(FNiagaraVariable UserParameter,UNiagaraSystem & System)
```

[Разбор связанной реализации](symbols-0387.md#sym-386856)

<a id="sym-396910"></a>

## UNiagaraSystemEditorData::FindUserScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 128 · prototype

```
const UNiagaraScriptVariable * UNiagaraSystemEditorData::FindUserScriptVariable(FGuid UserParameterGuid) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386858)

<a id="sym-396911"></a>

## UNiagaraSystemEditorData::FindUserScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 129 · prototype

```
const UNiagaraScriptVariable * UNiagaraSystemEditorData::FindUserScriptVariable(FNiagaraVariable UserParameter,const UNiagaraSystem & System) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386860)

<a id="sym-396912"></a>

## UNiagaraSystemEditorData::RenameUserScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 130 · prototype

```
bool UNiagaraSystemEditorData::RenameUserScriptVariable(FNiagaraVariable OldVariable,FName NewName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386862)

<a id="sym-396913"></a>

## UNiagaraSystemEditorData::RemoveUserScriptVariable

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 131 · prototype

```
bool UNiagaraSystemEditorData::RemoveUserScriptVariable(FNiagaraVariable Variable)
```

[Разбор связанной реализации](symbols-0387.md#sym-386864)

<a id="sym-396914"></a>

## UNiagaraSystemEditorData::GetAssetViewportSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 133 · prototype

```
const FNiagaraPerAssetViewportSettings & UNiagaraSystemEditorData::GetAssetViewportSettings() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386866)

<a id="sym-396915"></a>

## UNiagaraSystemEditorData::SetAssetViewportSettings

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 134 · prototype

```
void UNiagaraSystemEditorData::SetAssetViewportSettings(FNiagaraPerAssetViewportSettings InSettings)
```

[Разбор связанной реализации](symbols-0387.md#sym-386867)

<a id="sym-396916"></a>

## UNiagaraSystemEditorData::SetUseOrbitMode

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 135 · prototype

```
void UNiagaraSystemEditorData::SetUseOrbitMode(bool bInUseOrbitMode)
```

[Разбор связанной реализации](symbols-0387.md#sym-386868)

<a id="sym-396917"></a>

## UNiagaraSystemEditorData::GetViewportManualFocusDistanceEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 137 · function

```
bool UNiagaraSystemEditorData::GetViewportManualFocusDistanceEnabled() const
```

AST · строки 137–137

```
137 Возвращает bViewportManualFocusDistanceEnabled
```

<a id="sym-396918"></a>

## UNiagaraSystemEditorData::SetViewportManualFocusDistanceEnabled

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 138 · function

```
void UNiagaraSystemEditorData::SetViewportManualFocusDistanceEnabled(bool bEnabled)
```

Выполняет присваивание bViewportManualFocusDistanceEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–138

```
138 Записывает в bViewportManualFocusDistanceEnabled значение bEnabled
```

<a id="sym-396919"></a>

## UNiagaraSystemEditorData::GetViewportManualFocusDistance

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 140 · function

```
float UNiagaraSystemEditorData::GetViewportManualFocusDistance() const
```

AST · строки 140–140

```
140 Возвращает ViewportManualFocusDistance
```

<a id="sym-396920"></a>

## UNiagaraSystemEditorData::SetViewportManualFocusDistance

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 141 · function

```
void UNiagaraSystemEditorData::SetViewportManualFocusDistance(float Distance)
```

AST · строки 141–141

```
141 Записывает в ViewportManualFocusDistance значение FMath::Max(Distance, 1.0f)
```

<a id="sym-396921"></a>

## UNiagaraSystemEditorData::UpdatePlaybackRangeFromEmitters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 148 · prototype

```
void UNiagaraSystemEditorData::UpdatePlaybackRangeFromEmitters(UNiagaraSystem & OwnerSystem)
```

[Разбор связанной реализации](symbols-0387.md#sym-386848)

<a id="sym-396922"></a>

## UNiagaraSystemEditorData::PostLoad_TransferModuleStackNotesToNewFormat

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemEditorData.h, строка 149 · prototype

```
void UNiagaraSystemEditorData::PostLoad_TransferModuleStackNotesToNewFormat(UObject * InOwner)
```

[Разбор связанной реализации](symbols-0387.md#sym-386849)

<a id="sym-396923"></a>

## UNiagaraSystemFactoryNew::UNiagaraSystemFactoryNew

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemFactoryNew.h, строка 21 · prototype

```
UNiagaraSystemFactoryNew::UNiagaraSystemFactoryNew()
```

[Разбор связанной реализации](symbols-0387.md#sym-386869)

<a id="sym-396924"></a>

## UNiagaraSystemFactoryNew::ConfigureProperties

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemFactoryNew.h, строка 28 · prototype

```
bool UNiagaraSystemFactoryNew::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0387.md#sym-386870)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-396925"></a>

## UNiagaraSystemFactoryNew::ConfigurePropertiesAsync

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemFactoryNew.h, строка 29 · prototype

```
bool UNiagaraSystemFactoryNew::ConfigurePropertiesAsync(FOnFactoryConfigurePropertiesAsyncComplete OnComplete,FOnFactoryConfigurePropertiesAsyncCancelled OnCancelled)
```

[Разбор связанной реализации](symbols-0387.md#sym-386871)

<a id="sym-396926"></a>

## UNiagaraSystemFactoryNew::FactoryCreateNew

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemFactoryNew.h, строка 30 · prototype

```
UObject * UNiagaraSystemFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0387.md#sym-386872)

<a id="sym-396927"></a>

## UNiagaraSystemFactoryNew::InitializeSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemFactoryNew.h, строка 34 · prototype

```
void UNiagaraSystemFactoryNew::InitializeSystem(UNiagaraSystem * System,bool bCreateDefaultNodes)
```

[Разбор связанной реализации](symbols-0387.md#sym-386873)

<a id="sym-396928"></a>

## UNiagaraSystemFactoryNew::TryAssignDefaultEffectType

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemFactoryNew.h, строка 37 · prototype

```
void UNiagaraSystemFactoryNew::TryAssignDefaultEffectType(UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0387.md#sym-386874)

<a id="sym-396929"></a>

## UNiagaraSystemFactoryNew::OnAssetsActivated

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemFactoryNew.h, строка 39 · prototype

```
void UNiagaraSystemFactoryNew::OnAssetsActivated(const TArray<FAssetData> & AssetData,EAssetTypeActivationMethod::Type ActivationMethod)
```

[Разбор связанной реализации](symbols-0387.md#sym-386875)

<a id="sym-396930"></a>

## UNiagaraSystemFactoryNew::OnAdditionalShouldFilterAsset

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemFactoryNew.h, строка 40 · prototype

```
bool UNiagaraSystemFactoryNew::OnAdditionalShouldFilterAsset(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386876)

<a id="sym-396931"></a>

## UNiagaraSystemFactoryNew::OnExtendAddFilterMenu

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemFactoryNew.h, строка 41 · prototype

```
void UNiagaraSystemFactoryNew::OnExtendAddFilterMenu(UToolMenu * ToolMenu) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386877)

<a id="sym-396932"></a>

## UNiagaraSystemFactoryNew::OnGetExtraFrontendFilters

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraSystemFactoryNew.h, строка 42 · prototype

```
TArray<TSharedRef<FFrontendFilter>> UNiagaraSystemFactoryNew::OnGetExtraFrontendFilters() const
```

[Разбор связанной реализации](symbols-0387.md#sym-386880)

<a id="sym-396933"></a>

## NiagaraValidation::HasValidationRules

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 23 · prototype

```
bool NiagaraValidation::HasValidationRules(UNiagaraSystem * NiagaraSystem)
```

[Разбор связанной реализации](symbols-0387.md#sym-386943)

<a id="sym-396934"></a>

## NiagaraValidation::ValidateAllRulesInSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 24 · prototype

```
void NiagaraValidation::ValidateAllRulesInSystem(TSharedPtr<FNiagaraSystemViewModel> ViewModel,TFunction<void (const FNiagaraValidationResult & Result)> ResultCallback)
```

[Разбор связанной реализации](symbols-0387.md#sym-386945)

<a id="sym-396935"></a>

## NiagaraValidation::GetStackEntries

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 27 · function

```
TArray<T * > NiagaraValidation::GetStackEntries(UNiagaraStackViewModel * StackViewModel,bool bRefresh=false)
```

AST · строки 27–49

```
29 Объявляет — TArray<T*> Results;
30 Объявляет — TArray<UNiagaraStackEntry*> EntriesToCheck;
31 Если (UNiagaraStackEntry* RootEntry = StackViewModel->GetRootEntry())
33   Если (bRefresh)
35     Вызывает RootEntry->RefreshChildren()
37   Вызывает RootEntry->GetUnfilteredChildren(EntriesToCheck)
39 Цикл с условием — while (EntriesToCheck.Num() > 0)
41   Объявляет — UNiagaraStackEntry* Entry = EntriesToCheck.Pop();
42   Если (T* ItemToCheck = Cast<T>(Entry))
44     Вызывает Results.Add(ItemToCheck)
46   Вызывает Entry->GetUnfilteredChildren(EntriesToCheck)
48 Возвращает Results
```

<a id="sym-396936"></a>

## NiagaraValidation::GetAllStackEntriesInSystem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 52 · function

```
TArray<T * > NiagaraValidation::GetAllStackEntriesInSystem(TSharedPtr<FNiagaraSystemViewModel> ViewModel,bool bRefresh=false)
```

AST · строки 52–65

```
54 Объявляет — TArray<T*> Results;
55 Вызывает Results.Append(NiagaraValidation::GetStackEntries<T>(ViewModel->GetSystemStackViewModel(), bRefresh))
56 Объявляет — TArray<TSharedRef<FNiagaraEmitterHandleViewModel>> EmitterHandleViewModels = ViewModel->GetEmitterHandleViewModels();
57 Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterHandleModel : EmitterHandleViewModels)
59   Если (EmitterHandleModel->GetIsEnabled())
61     Вызывает Results.Append(NiagaraValidation::GetStackEntries<T>(EmitterHandleModel.Get().GetEmitterStackViewModel(), bRefresh))
64 Возвращает Results
```

<a id="sym-396937"></a>

## NiagaraValidation::GetStackEntry

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 69 · function

```
T * NiagaraValidation::GetStackEntry(UNiagaraStackViewModel * StackViewModel,bool bRefresh=false)
```

AST · строки 69–77

```
71 Объявляет — TArray<T*> StackEntries = NiagaraValidation::GetStackEntries<T>(StackViewModel, bRefresh);
72 Если (StackEntries.Num() > 0)
74   Возвращает StackEntries[0]
76 Возвращает nullptr
```

<a id="sym-396938"></a>

## NiagaraValidation::GetRendererStackItem

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 80 · prototype

```
UNiagaraStackRendererItem * NiagaraValidation::GetRendererStackItem(UNiagaraStackViewModel * StackViewModel,UNiagaraRendererProperties * RendererProperties)
```

[Разбор связанной реализации](symbols-0387.md#sym-386947)

Комментарий исходника

```
helper function to get renderer stack item
```

<a id="sym-396939"></a>

## NiagaraValidation::AddGoToFXTypeLink

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 84 · prototype

```
void NiagaraValidation::AddGoToFXTypeLink(FNiagaraValidationResult & Result,UNiagaraEffectType * FXType)
```

[Разбор связанной реализации](symbols-0387.md#sym-386948)

Комментарий исходника

```
--------------------------------------------------------------------------------------------------------------------------------------------
Common fixes and links
```

<a id="sym-396940"></a>

## NiagaraValidation::MakeDisableGPUSimulationFix

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 85 · prototype

```
FNiagaraValidationFix NiagaraValidation::MakeDisableGPUSimulationFix(FVersionedNiagaraEmitterWeakPtr WeakEmitterPtr)
```

[Разбор связанной реализации](symbols-0387.md#sym-386950)

<a id="sym-396941"></a>

## NiagaraValidation::GatherPlatformSetConflicts

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 86 · prototype

```
TArray<FNiagaraPlatformSetConflictInfo> NiagaraValidation::GatherPlatformSetConflicts(const FNiagaraPlatformSet * SetA,const FNiagaraPlatformSet * SetB)
```

[Разбор связанной реализации](symbols-0387.md#sym-386952)

<a id="sym-396942"></a>

## NiagaraValidation::GetPlatformConflictsString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 87 · prototype

```
FString NiagaraValidation::GetPlatformConflictsString(TConstArrayView<FNiagaraPlatformSetConflictInfo> ConflictInfos,int MaxPlatformsToShow=4)
```

[Разбор связанной реализации](symbols-0387.md#sym-386953)

<a id="sym-396943"></a>

## NiagaraValidation::GetPlatformConflictsString

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 88 · prototype

```
FString NiagaraValidation::GetPlatformConflictsString(const FNiagaraPlatformSet & PlatformSetA,const FNiagaraPlatformSet & PlatformSetB,int MaxPlatformsToShow=4)
```

[Разбор связанной реализации](symbols-0387.md#sym-386954)

<a id="sym-396944"></a>

## NiagaraValidation::GetEmitterViewModel

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 89 · prototype

```
TSharedPtr<FNiagaraEmitterHandleViewModel> NiagaraValidation::GetEmitterViewModel(const FNiagaraValidationContext & Context,const UNiagaraEmitter * NiagaraEmitter)
```

[Разбор связанной реализации](symbols-0387.md#sym-386955)

<a id="sym-396945"></a>

## NiagaraValidation::GetModuleStaticInt32Value

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 90 · prototype

```
TOptional<int32> NiagaraValidation::GetModuleStaticInt32Value(const UNiagaraStackModuleItem * Module,FName ParameterName)
```

[Разбор связанной реализации](symbols-0387.md#sym-386957)

<a id="sym-396946"></a>

## NiagaraValidation::SetModuleStaticInt32Value

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 91 · prototype

```
void NiagaraValidation::SetModuleStaticInt32Value(UNiagaraStackModuleItem * Module,FName ParameterName,int32 NewValue)
```

[Разбор связанной реализации](symbols-0387.md#sym-386958)

<a id="sym-396947"></a>

## NiagaraValidation::StructContainsUObjectProperty

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 92 · prototype

```
bool NiagaraValidation::StructContainsUObjectProperty(UStruct * Struct)
```

[Разбор связанной реализации](symbols-0387.md#sym-386959)

<a id="sym-396948"></a>

## UNiagaraValidationRule_NoWarmupTime::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 105 · prototype

```
void UNiagaraValidationRule_NoWarmupTime::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386960)

<a id="sym-396949"></a>

## UNiagaraValidationRule_NoEvents::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 121 · prototype

```
void UNiagaraValidationRule_NoEvents::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386962)

<a id="sym-396950"></a>

## UNiagaraValidationRule_FixedGPUBoundsSet::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 130 · prototype

```
void UNiagaraValidationRule_FixedGPUBoundsSet::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386963)

<a id="sym-396951"></a>

## UNiagaraValidationRule_EmitterCount::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 168 · prototype

```
void UNiagaraValidationRule_EmitterCount::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386965)

<a id="sym-396952"></a>

## UNiagaraValidationRule_RendererCount::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 200 · prototype

```
void UNiagaraValidationRule_RendererCount::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386966)

<a id="sym-396953"></a>

## UNiagaraValidationRule_BannedRenderers::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 221 · prototype

```
void UNiagaraValidationRule_BannedRenderers::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386968)

<a id="sym-396954"></a>

## UNiagaraValidationRule_Lightweight::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 243 · prototype

```
void UNiagaraValidationRule_Lightweight::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386971)

<a id="sym-396955"></a>

## UNiagaraValidationRule_BannedModules::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 270 · prototype

```
void UNiagaraValidationRule_BannedModules::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386972)

<a id="sym-396956"></a>

## UNiagaraValidationRule_BannedDataInterfaces::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 295 · prototype

```
void UNiagaraValidationRule_BannedDataInterfaces::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386974)

<a id="sym-396957"></a>

## UNiagaraValidationRule_RendererSortingEnabled::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 311 · prototype

```
void UNiagaraValidationRule_RendererSortingEnabled::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386978)

<a id="sym-396958"></a>

## UNiagaraValidationRule_GpuUsage::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 327 · prototype

```
void UNiagaraValidationRule_GpuUsage::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386980)

<a id="sym-396959"></a>

## UNiagaraValidationRule_RibbonRenderer::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 354 · prototype

```
void UNiagaraValidationRule_RibbonRenderer::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386982)

<a id="sym-396960"></a>

## UNiagaraValidationRule_InvalidEffectType::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 363 · prototype

```
void UNiagaraValidationRule_InvalidEffectType::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386985)

<a id="sym-396961"></a>

## UNiagaraValidationRule_HasEffectType::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 375 · prototype

```
void UNiagaraValidationRule_HasEffectType::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386986)

<a id="sym-396962"></a>

## UDEPRECATED_NiagaraValidationRule_CheckDeprecatedEmitters::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 388 · prototype

```
void UDEPRECATED_NiagaraValidationRule_CheckDeprecatedEmitters::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386988)

<a id="sym-396963"></a>

## UNiagaraValidationRule_LWC::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 397 · prototype

```
void UNiagaraValidationRule_LWC::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386989)

<a id="sym-396964"></a>

## UNiagaraValidationRule_NoOpaqueRenderMaterial::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 406 · prototype

```
void UNiagaraValidationRule_NoOpaqueRenderMaterial::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386990)

<a id="sym-396965"></a>

## UNiagaraValidationRule_NoFixedDeltaTime::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 415 · prototype

```
void UNiagaraValidationRule_NoFixedDeltaTime::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386992)

<a id="sym-396966"></a>

## UNiagaraValidationRule_SimulationStageBudget::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 425 · prototype

```
void UNiagaraValidationRule_SimulationStageBudget::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386993)

<a id="sym-396967"></a>

## UNiagaraValidationRule_TickDependencyCheck::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 466 · prototype

```
void UNiagaraValidationRule_TickDependencyCheck::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386994)

<a id="sym-396968"></a>

## UNiagaraValidationRule_UserDataInterfaces::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 496 · prototype

```
void UNiagaraValidationRule_UserDataInterfaces::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386997)

<a id="sym-396969"></a>

## UNiagaraValidationRule_SingletonModule::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 522 · prototype

```
void UNiagaraValidationRule_SingletonModule::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-386998)

<a id="sym-396970"></a>

## UNiagaraValidationRule_NoMapForOnCpu::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 540 · prototype

```
void UNiagaraValidationRule_NoMapForOnCpu::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0387.md#sym-387000)

<a id="sym-396971"></a>

## UNiagaraValidationRule_ModuleSimTargetRestriction::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 563 · prototype

```
void UNiagaraValidationRule_ModuleSimTargetRestriction::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387001)

<a id="sym-396972"></a>

## UNiagaraValidationRule_MaterialUsage::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 583 · prototype

```
void UNiagaraValidationRule_MaterialUsage::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387004)

<a id="sym-396973"></a>

## UNiagaraValidationRule_RequireLatestParentEmitterVersion::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 597 · prototype

```
void UNiagaraValidationRule_RequireLatestParentEmitterVersion::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387006)

<a id="sym-396974"></a>

## UNiagaraValidationRule_RequireParentEmitter::CheckValidity

Plugins/FX/Niagara/Source/NiagaraEditor/Public/NiagaraValidationRules.h, строка 619 · prototype

```
void UNiagaraValidationRule_RequireParentEmitter::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0388.md#sym-387012)

<a id="sym-396975"></a>

## FCreateNiagaraWidgetForActionData::FCreateNiagaraWidgetForActionData

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraGraphActionWidget.h, строка 21 · function

```
FCreateNiagaraWidgetForActionData::FCreateNiagaraWidgetForActionData(const TSharedPtr<FNiagaraMenuAction_Generic> InAction)
```

AST · строки 21–23

```
22 Инициализирует — : Action(InAction)
23 Пустое тело функции.
```

<a id="sym-396976"></a>

## SNiagaraGraphActionWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraGraphActionWidget.h, строка 44 · function

```
SNiagaraGraphActionWidget::SLATE_BEGIN_ARGS(SNiagaraGraphActionWidget)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-396977"></a>

## SNiagaraGraphActionWidget::SLATE_ATTRIBUTE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraGraphActionWidget.h, строка 45 · prototype

```
SNiagaraGraphActionWidget::SLATE_ATTRIBUTE(FText,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-396978"></a>

## SNiagaraGraphActionWidget::OnMouseButtonDown

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraGraphActionWidget.h, строка 49 · prototype

```
FReply SNiagaraGraphActionWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0394.md#sym-393561)

<a id="sym-396979"></a>

## SNiagaraActionWidget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraGraphActionWidget.h, строка 63 · function

```
SNiagaraActionWidget::SLATE_BEGIN_ARGS(SNiagaraActionWidget)
```

AST · строки 63–65

```
64 Инициализирует — : _bShowTypeIfParameter(true)
65 Пустое тело функции.
```

<a id="sym-396980"></a>

## SNiagaraActionWidget::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraGraphActionWidget.h, строка 66 · prototype

```
SNiagaraActionWidget::SLATE_ARGUMENT(bool,bShowTypeIfParameter)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-396981"></a>

## SNiagaraActionWidget::CreateFavoriteActionWidget

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraGraphActionWidget.h, строка 73 · prototype

```
TSharedRef<SWidget> SNiagaraActionWidget::CreateFavoriteActionWidget()
```

[Разбор связанной реализации](symbols-0394.md#sym-393563)

<a id="sym-396982"></a>

## SNiagaraActionWidget::OnFavoriteStateChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraGraphActionWidget.h, строка 74 · prototype

```
FReply SNiagaraActionWidget::OnFavoriteStateChanged()
```

[Разбор связанной реализации](symbols-0394.md#sym-393564)

<a id="sym-396983"></a>

## SNiagaraActionWidget::OnGetIsFavorite

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraGraphActionWidget.h, строка 75 · prototype

```
ECheckBoxState SNiagaraActionWidget::OnGetIsFavorite() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393565)

<a id="sym-396984"></a>

## SNiagaraActionWidget::OnShouldShowFavoriteButton

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraGraphActionWidget.h, строка 76 · prototype

```
EVisibility SNiagaraActionWidget::OnShouldShowFavoriteButton() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393566)

<a id="sym-396985"></a>

## SNiagaraActionWidget::GetFavoriteBrush

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraGraphActionWidget.h, строка 77 · prototype

```
const FSlateBrush * SNiagaraActionWidget::GetFavoriteBrush() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393567)

<a id="sym-396986"></a>

## SNiagaraActionWidget::GetFavoriteButtonTooltipText

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraGraphActionWidget.h, строка 78 · prototype

```
FText SNiagaraActionWidget::GetFavoriteButtonTooltipText() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393568)

<a id="sym-396987"></a>

## SNiagaraActionWidget::GetCustomTooltip

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraGraphActionWidget.h, строка 79 · prototype

```
TSharedPtr<IToolTip> SNiagaraActionWidget::GetCustomTooltip() const
```

[Разбор связанной реализации](symbols-0394.md#sym-393569)

<a id="sym-396988"></a>

## SNiagaraParameterEditor::DECLARE_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 15 · prototype

```
SNiagaraParameterEditor::DECLARE_DELEGATE(FOnValueChange)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChange). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-396989"></a>

## SNiagaraParameterEditor::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 18 · function

```
SNiagaraParameterEditor::SLATE_BEGIN_ARGS(SNiagaraParameterEditor)
```

AST · строки 18–21

```
19 Инициализирует — : _HAlign(HAlign_Left) , _VAlign(VAlign_Center)
21 Пустое тело функции.
```

<a id="sym-396990"></a>

## SNiagaraParameterEditor::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 22 · prototype

```
SNiagaraParameterEditor::SLATE_ARGUMENT(EHorizontalAlignment,HAlign)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-396991"></a>

## SNiagaraParameterEditor::Construct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 28 · prototype

```
void SNiagaraParameterEditor::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0388.md#sym-387022)

<a id="sym-396992"></a>

## SNiagaraParameterEditor::UpdateInternalValueFromStruct

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 31 · prototype

```
void SNiagaraParameterEditor::UpdateInternalValueFromStruct(TSharedRef<FStructOnScope> Struct)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-396993"></a>

## SNiagaraParameterEditor::UpdateStructFromInternalValue

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 34 · prototype

```
void SNiagaraParameterEditor::UpdateStructFromInternalValue(TSharedRef<FStructOnScope> Struct)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-396994"></a>

## SNiagaraParameterEditor::GetIsEditingExclusively

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 39 · prototype

```
bool SNiagaraParameterEditor::GetIsEditingExclusively()
```

[Разбор связанной реализации](symbols-0388.md#sym-387033)

Комментарий исходника

```
Gets whether this is currently the exclusive editor of this parameter, meaning that the corresponding details view
should not be updated.  This hack is necessary because the details view closes all color pickers when
it's changed!
```

<a id="sym-396995"></a>

## SNiagaraParameterEditor::SetOnBeginValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 42 · prototype

```
void SNiagaraParameterEditor::SetOnBeginValueChange(FOnValueChange InOnBeginValueChange)
```

[Разбор связанной реализации](symbols-0388.md#sym-387023)

Комментарий исходника

```
Sets the OnBeginValueChange delegate which is run when a continuous internal value change begins.
```

<a id="sym-396996"></a>

## SNiagaraParameterEditor::SetOnEndValueChange

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 45 · prototype

```
void SNiagaraParameterEditor::SetOnEndValueChange(FOnValueChange InOnEndValueChange)
```

[Разбор связанной реализации](symbols-0388.md#sym-387024)

Комментарий исходника

```
Sets the OnBeginValueChange delegate which is run when a continuous internal value change ends.
```

<a id="sym-396997"></a>

## SNiagaraParameterEditor::SetOnValueChanged

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 48 · prototype

```
void SNiagaraParameterEditor::SetOnValueChanged(FOnValueChange InOnValueChanged)
```

[Разбор связанной реализации](symbols-0388.md#sym-387025)

Комментарий исходника

```
Sets the OnValueChanged delegate which is run when the internal value changes.
```

<a id="sym-396998"></a>

## SNiagaraParameterEditor::GetMinimumDesiredWidth

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 51 · prototype

```
const TOptional<float> & SNiagaraParameterEditor::GetMinimumDesiredWidth() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387026)

Комментарий исходника

```
Gets an optional minimum desired width for this parameter editor.
```

<a id="sym-396999"></a>

## SNiagaraParameterEditor::SetMinimumDesiredWidth

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 54 · prototype

```
void SNiagaraParameterEditor::SetMinimumDesiredWidth(TOptional<float> InMinimumDesiredWidth)
```

[Разбор связанной реализации](symbols-0388.md#sym-387027)

Комментарий исходника

```
Sets the minimum desired width for this parameter editor.  If the option parameter is not set it clears the current value.
```

<a id="sym-397000"></a>

## SNiagaraParameterEditor::GetMaximumDesiredWidth

Plugins/FX/Niagara/Source/NiagaraEditor/Public/SNiagaraParameterEditor.h, строка 57 · prototype

```
const TOptional<float> & SNiagaraParameterEditor::GetMaximumDesiredWidth() const
```

[Разбор связанной реализации](symbols-0388.md#sym-387028)

Комментарий исходника

```
Gets an optional maximum desired width for this parameter editor.
```

