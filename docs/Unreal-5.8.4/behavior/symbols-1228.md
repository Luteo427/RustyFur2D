# Записи 1227001–1228000

[По модулям](README.md) · [Предыдущий том](symbols-1227.md) · [Следующий том](symbols-1229.md)

<a id="sym-1227001"></a>

## FRemoteConfigAsyncTaskManager::Get

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 119 · prototype

```
FRemoteConfigAsyncTaskManager * FRemoteConfigAsyncTaskManager::Get()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200486)

Комментарий исходника

```
Returns a reference to the global FRemoteConfigAsyncTaskManager object.
```

<a id="sym-1227002"></a>

## FRemoteConfigAsyncTaskManager::Tick

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 122 · prototype

```
void FRemoteConfigAsyncTaskManager::Tick()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200487)

Комментарий исходника

```
Handles cached write tasks.
```

<a id="sym-1227003"></a>

## FRemoteConfigAsyncTaskManager::StartTask

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 125 · prototype

```
bool FRemoteConfigAsyncTaskManager::StartTask(const TCHAR * InFilename,const TCHAR * RemotePath,FRemoteConfigAsyncIOInfo & InIOInfo,FString * InContents,bool bInIsRead)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200489)

Комментарий исходника

```
Add an async IO task to the queue and kick it off.
```

<a id="sym-1227004"></a>

## FRemoteConfigAsyncTaskManager::IsFinished

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 128 · prototype

```
bool FRemoteConfigAsyncTaskManager::IsFinished(const TCHAR * InFilename)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200490)

Комментарий исходника

```
Returns true if the task has completed
```

<a id="sym-1227005"></a>

## FRemoteConfigAsyncTaskManager::AreAllTasksFinished

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 131 · prototype

```
bool FRemoteConfigAsyncTaskManager::AreAllTasksFinished(bool bDoRemoval)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200491)

Комментарий исходника

```
Returns true if the all tasks in the queue have completed (or, if the queue is empty).
```

<a id="sym-1227006"></a>

## FRemoteConfigAsyncTaskManager::GetReadData

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 134 · prototype

```
bool FRemoteConfigAsyncTaskManager::GetReadData(const TCHAR * InFilename,FRemoteConfigAsyncIOInfo & OutIOInfo)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200492)

Комментарий исходника

```
Safely retrieve the read data from the completed async task.
```

<a id="sym-1227007"></a>

## FRemoteConfigAsyncTaskManager::FindCachedWriteTask

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 139 · prototype

```
bool FRemoteConfigAsyncTaskManager::FindCachedWriteTask(const TCHAR * InFilename,bool bCompareContents,const TCHAR * InContents)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200488)

Комментарий исходника

```
Returns true if file exists in the cached task list.
```

<a id="sym-1227008"></a>

## FRemoteConfig::FRemoteConfig

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 160 · prototype

```
FRemoteConfig::FRemoteConfig()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200493)

Комментарий исходника

```
Constructor
```

<a id="sym-1227009"></a>

## FRemoteConfig::Get

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 163 · prototype

```
FRemoteConfig * FRemoteConfig::Get()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200494)

Комментарий исходника

```
Returns a reference to the global FRemoteConfig object.
```

<a id="sym-1227010"></a>

## FRemoteConfig::IsRemoteFile

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 166 · prototype

```
bool FRemoteConfig::IsRemoteFile(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200495)

Комментарий исходника

```
Returns true if the specified config file has been flagged as being remote.
```

<a id="sym-1227011"></a>

## FRemoteConfig::ShouldReadRemoteFile

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 169 · prototype

```
bool FRemoteConfig::ShouldReadRemoteFile(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200496)

Комментарий исходника

```
Returns true if the specified file is remote and still needs to be read.
```

<a id="sym-1227012"></a>

## FRemoteConfig::FindConfig

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 172 · prototype

```
FRemoteConfigAsyncIOInfo * FRemoteConfig::FindConfig(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200497)

Комментарий исходника

```
Simple accessor function.
```

<a id="sym-1227013"></a>

## FRemoteConfig::IsFinished

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 175 · prototype

```
bool FRemoteConfig::IsFinished(const TCHAR * InFilename)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200498)

Комментарий исходника

```
Returns true if the task has completed.
```

<a id="sym-1227014"></a>

## FRemoteConfig::Read

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 178 · prototype

```
bool FRemoteConfig::Read(const TCHAR * GeneratedIniFile,const TCHAR * DefaultIniFile)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200499)

Комментарий исходника

```
Queues up a new async task for reading a remote config file.
```

<a id="sym-1227015"></a>

## FRemoteConfig::Write

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 181 · prototype

```
bool FRemoteConfig::Write(const TCHAR * Filename,FString & Contents)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200500)

Комментарий исходника

```
Queues up a new async task for writing a remote config file.
```

<a id="sym-1227016"></a>

## FRemoteConfig::FinishRead

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 184 · prototype

```
void FRemoteConfig::FinishRead(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200501)

Комментарий исходника

```
Waits on the async read if it hasn't finished yet... times out if the operation has taken too long.
```

<a id="sym-1227017"></a>

## FRemoteConfig::Flush

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 187 · prototype

```
void FRemoteConfig::Flush()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200502)

Комментарий исходника

```
Finishes all pending async IO tasks.
```

<a id="sym-1227018"></a>

## FRemoteConfig::ReplaceIniCharWithSpecialChar

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 190 · prototype

```
FString FRemoteConfig::ReplaceIniCharWithSpecialChar(const FString & Str)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200503)

Комментарий исходника

```
Replaces chars used by the ini parser with "special chars".
```

<a id="sym-1227019"></a>

## FRemoteConfig::ReplaceIniSpecialCharWithChar

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 193 · prototype

```
FString FRemoteConfig::ReplaceIniSpecialCharWithChar(const FString & Str)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200504)

Комментарий исходника

```
Replaces "special chars" that have been inserted to avoid problems with the ini parser with equivalent regular chars.
```

<a id="sym-1227020"></a>

## FRemoteConfig::GenerateRemotePath

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 198 · prototype

```
FString FRemoteConfig::GenerateRemotePath(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200505)

Комментарий исходника

```
Creates the remote path string for the specified file.
```

<a id="sym-1227021"></a>

## IsUsingLocalIniFile

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 218 · prototype

```
bool IsUsingLocalIniFile(const TCHAR * FilenameToLoad,const TCHAR * IniFileName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200506)

Комментарий исходника

```
Returns true if no remote version of this config file exists and/or isn't being used.
```

<a id="sym-1227022"></a>

## ProcessIniContents

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 221 · prototype

```
void ProcessIniContents(const TCHAR * FilenameToLoad,const TCHAR * IniFileName,FConfigFile * Config,bool bDoEmptyConfig,bool bDoCombine)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200507)

Комментарий исходника

```
Contains the logic for processing config files, local or remote.
```

<a id="sym-1227023"></a>

## GetIniTimeStamp

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 224 · prototype

```
FDateTime GetIniTimeStamp(const TCHAR * FilenameToLoad,const TCHAR * IniFileName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200508)

Комментарий исходника

```
Returns the timestamp of the appropriate config file.
```

<a id="sym-1227024"></a>

## MakeLocalCopy

Source/Runtime/Core/Public/Misc/RemoteConfigIni.h, строка 227 · prototype

```
void MakeLocalCopy(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200509)

Комментарий исходника

```
Before overwriting the local file with the contents from the remote file, we save off a copy of the local file (if it exists).
```

<a id="sym-1227025"></a>

## TReversePointerIterator::TReversePointerIterator

Source/Runtime/Core/Public/Misc/ReverseIterate.h, строка 26 · function

```
TReversePointerIterator::TReversePointerIterator(T * InPtr UE_LIFETIMEBOUND)
```

AST · строки 26–29

```
27 Инициализирует — : Ptr(InPtr)
28 Пустое тело функции.
```

<a id="sym-1227026"></a>

## TReversePointerIterator::operator *

Source/Runtime/Core/Public/Misc/ReverseIterate.h, строка 31 · function

```
T & TReversePointerIterator::operator *() const
```

Границы Ctags · строки 31–34

```
33 Возвращает *(Ptr - 1)
```

<a id="sym-1227027"></a>

## TReversePointerIterator::operator ++

Source/Runtime/Core/Public/Misc/ReverseIterate.h, строка 36 · function

```
TReversePointerIterator & TReversePointerIterator::operator ++()
```

Границы Ctags · строки 36–40

```
38 Операция — --Ptr
39 Возвращает *this
```

<a id="sym-1227028"></a>

## TReversePointerIterator::operator !=

Source/Runtime/Core/Public/Misc/ReverseIterate.h, строка 42 · function

```
bool TReversePointerIterator::operator !=(const TReversePointerIterator & Rhs) const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда Rhs.Ptr.

AST · строки 42–45

```
44 Возвращает Ptr != Rhs.Ptr
```

<a id="sym-1227029"></a>

## UE::Core::Private::TReverseIterationAdapter::TReverseIterationAdapter

Source/Runtime/Core/Public/Misc/ReverseIterate.h, строка 56 · function

```
UE::Core::Private::TReverseIterationAdapter::TReverseIterationAdapter(RangeType & InRange UE_LIFETIMEBOUND)
```

AST · строки 56–59

```
57 Инициализирует — : Range(InRange)
58 Пустое тело функции.
```

<a id="sym-1227030"></a>

## UE::Core::Private::TReverseIterationAdapter::TReverseIterationAdapter

Source/Runtime/Core/Public/Misc/ReverseIterate.h, строка 61 · prototype

```
UE::Core::Private::TReverseIterationAdapter::TReverseIterationAdapter(TReverseIterationAdapter &&)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1227031"></a>

## UE::Core::Private::TReverseIterationAdapter::operator =

Source/Runtime/Core/Public/Misc/ReverseIterate.h, строка 62 · prototype

```
TReverseIterationAdapter & UE::Core::Private::TReverseIterationAdapter::operator =(TReverseIterationAdapter &&)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1227032"></a>

## UE::Core::Private::TReverseIterationAdapter::operator =

Source/Runtime/Core/Public/Misc/ReverseIterate.h, строка 63 · prototype

```
TReverseIterationAdapter & UE::Core::Private::TReverseIterationAdapter::operator =(const TReverseIterationAdapter &)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1227033"></a>

## UE::Core::Private::TReverseIterationAdapter::TReverseIterationAdapter

Source/Runtime/Core/Public/Misc/ReverseIterate.h, строка 64 · prototype

```
UE::Core::Private::TReverseIterationAdapter::TReverseIterationAdapter(const TReverseIterationAdapter &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1227034"></a>

## UE::Core::Private::TReverseIterationAdapter::~TReverseIterationAdapter

Source/Runtime/Core/Public/Misc/ReverseIterate.h, строка 65 · prototype

```
UE::Core::Private::TReverseIterationAdapter::~TReverseIterationAdapter()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1227035"></a>

## UE::Core::Private::TReverseIterationAdapter::begin

Source/Runtime/Core/Public/Misc/ReverseIterate.h, строка 67 · function

```
UE_FORCEINLINE_HINT auto UE::Core::Private::TReverseIterationAdapter::begin() const
```

Границы Ctags · строки 67–71

```
69 Объявляет — using std::rbegin;
70 Возвращает rbegin(Range)
```

<a id="sym-1227036"></a>

## UE::Core::Private::TReverseIterationAdapter::end

Source/Runtime/Core/Public/Misc/ReverseIterate.h, строка 73 · function

```
UE_FORCEINLINE_HINT auto UE::Core::Private::TReverseIterationAdapter::end() const
```

Границы Ctags · строки 73–77

```
75 Объявляет — using std::rend;
76 Возвращает rend(Range)
```

<a id="sym-1227037"></a>

## UE::Core::Private::TReverseIterationAdapter::TReverseIterationAdapter

Source/Runtime/Core/Public/Misc/ReverseIterate.h, строка 86 · function

```
UE::Core::Private::TReverseIterationAdapter::TReverseIterationAdapter(ElementType * InArray UE_LIFETIMEBOUND)
```

AST · строки 86–89

```
87 Инициализирует — : Array(InArray)
88 Пустое тело функции.
```

<a id="sym-1227038"></a>

## UE::Core::Private::TReverseIterationAdapter::TReverseIterationAdapter

Source/Runtime/Core/Public/Misc/ReverseIterate.h, строка 91 · prototype

```
UE::Core::Private::TReverseIterationAdapter::TReverseIterationAdapter(TReverseIterationAdapter &&)
```

Явное объявление · строки 91–91

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1227039"></a>

## UE::Core::Private::TReverseIterationAdapter::operator =

Source/Runtime/Core/Public/Misc/ReverseIterate.h, строка 92 · prototype

```
TReverseIterationAdapter & UE::Core::Private::TReverseIterationAdapter::operator =(TReverseIterationAdapter &&)
```

Явное объявление · строки 92–92

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1227040"></a>

## UE::Core::Private::TReverseIterationAdapter::operator =

Source/Runtime/Core/Public/Misc/ReverseIterate.h, строка 93 · prototype

```
TReverseIterationAdapter & UE::Core::Private::TReverseIterationAdapter::operator =(const TReverseIterationAdapter &)
```

Явное объявление · строки 93–93

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1227041"></a>

## UE::Core::Private::TReverseIterationAdapter::TReverseIterationAdapter

Source/Runtime/Core/Public/Misc/ReverseIterate.h, строка 94 · prototype

```
UE::Core::Private::TReverseIterationAdapter::TReverseIterationAdapter(const TReverseIterationAdapter &)
```

Явное объявление · строки 94–94

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1227042"></a>

## UE::Core::Private::TReverseIterationAdapter::~TReverseIterationAdapter

Source/Runtime/Core/Public/Misc/ReverseIterate.h, строка 95 · prototype

```
UE::Core::Private::TReverseIterationAdapter::~TReverseIterationAdapter()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1227043"></a>

## UE::Core::Private::TReverseIterationAdapter::begin

Source/Runtime/Core/Public/Misc/ReverseIterate.h, строка 97 · function

```
TReversePointerIterator<ElementType> UE::Core::Private::TReverseIterationAdapter::begin() const
```

Границы Ctags · строки 97–100

```
99 Возвращает TReversePointerIterator<ElementType>(Array + N)
```

<a id="sym-1227044"></a>

## UE::Core::Private::TReverseIterationAdapter::end

Source/Runtime/Core/Public/Misc/ReverseIterate.h, строка 102 · function

```
TReversePointerIterator<ElementType> UE::Core::Private::TReverseIterationAdapter::end() const
```

Границы Ctags · строки 102–105

```
104 Возвращает TReversePointerIterator<ElementType>(Array)
```

<a id="sym-1227045"></a>

## ReverseIterate

Source/Runtime/Core/Public/Misc/ReverseIterate.h, строка 136 · function

```
UE::Core::Private::TReverseIterationAdapter<RangeType> ReverseIterate(RangeType && Range UE_LIFETIMEBOUND)
```

Границы Ctags · строки 136–139

```
138 Возвращает UE::Core::Private::TReverseIterationAdapter<RangeType>(Range)
```

<a id="sym-1227046"></a>

## FRuntimeErrors::LogRuntimeIssue

Source/Runtime/Core/Public/Misc/RuntimeErrors.h, строка 32 · prototype

```
void FRuntimeErrors::LogRuntimeIssue(ELogVerbosity::Type Verbosity,const ANSICHAR * FileName,int32 LineNumber,const FText & Message)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200510)

Комментарий исходника

```
Prints out a runtime warning or error (typically by 'throwing' a BP script exception with the BP callstack)

@param	Verbosity	The verbosity of the issue (should be Warning or Error)
@param	File	File name ANSI string (__FILE__)
@param	Line	Line number (__LINE__)
@param	Message	Error or warning message to display, this may be surfaced to the user in the editor so make sure it is actionable (e.g., includes asset name or other useful info to help address the problem)

@return false in all cases.
```

<a id="sym-1227047"></a>

## FRuntimeErrors::DECLARE_DELEGATE_FourParams

Source/Runtime/Core/Public/Misc/RuntimeErrors.h, строка 35 · prototype

```
FRuntimeErrors::DECLARE_DELEGATE_FourParams(FRuntimeErrorDelegate,ELogVerbosity::Type,const ANSICHAR *,int32,const FText &)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FRuntimeErrorDelegate,ELogVerbosity::Type,const ANSICHAR *,int32,const FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1227048"></a>

## FRuntimeErrors::LogRuntimeIssueReturningFalse

Source/Runtime/Core/Public/Misc/RuntimeErrors.h, строка 49 · prototype

```
bool FRuntimeErrors::LogRuntimeIssueReturningFalse(const ANSICHAR * Expr,const ANSICHAR * File,int32 Line)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200511)

Комментарий исходника

```
Raises a runtime error and returns false.

@param	Expr	Code expression ANSI string (#code)
@param	File	File name ANSI string (__FILE__)
@param	Line	Line number (__LINE__)

@return false in all cases.
```

<a id="sym-1227049"></a>

## FRuntimeErrors::FRuntimeErrors

Source/Runtime/Core/Public/Misc/RuntimeErrors.h, строка 52 · function

```
FRuntimeErrors::FRuntimeErrors()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1227050"></a>

## ScopeExitSupport::TScopeGuard::TScopeGuard

Source/Runtime/Core/Public/Misc/ScopeExit.h, строка 15 · prototype

```
ScopeExitSupport::TScopeGuard::TScopeGuard(TScopeGuard &&)
```

Явное объявление · строки 15–15

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1227051"></a>

## ScopeExitSupport::TScopeGuard::TScopeGuard

Source/Runtime/Core/Public/Misc/ScopeExit.h, строка 16 · prototype

```
ScopeExitSupport::TScopeGuard::TScopeGuard(const TScopeGuard &)
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1227052"></a>

## ScopeExitSupport::TScopeGuard::operator =

Source/Runtime/Core/Public/Misc/ScopeExit.h, строка 17 · prototype

```
TScopeGuard & ScopeExitSupport::TScopeGuard::operator =(TScopeGuard &&)
```

Явное объявление · строки 17–17

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1227053"></a>

## ScopeExitSupport::TScopeGuard::operator =

Source/Runtime/Core/Public/Misc/ScopeExit.h, строка 18 · prototype

```
TScopeGuard & ScopeExitSupport::TScopeGuard::operator =(const TScopeGuard &)
```

Явное объявление · строки 18–18

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1227054"></a>

## ScopeExitSupport::TScopeGuard::TScopeGuard

Source/Runtime/Core/Public/Misc/ScopeExit.h, строка 22 · function

```
ScopeExitSupport::TScopeGuard::TScopeGuard(FuncType && InFunc)
```

AST · строки 22–25

```
23 Инициализирует — : Func((FuncType&&)InFunc)
24 Пустое тело функции.
```

<a id="sym-1227055"></a>

## ScopeExitSupport::TScopeGuard::~TScopeGuard

Source/Runtime/Core/Public/Misc/ScopeExit.h, строка 28 · function

```
ScopeExitSupport::TScopeGuard::~TScopeGuard()
```

Передаёт управление Func без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает Func()
```

<a id="sym-1227056"></a>

## ScopeExitSupport::FScopeGuardSyntaxSupport::operator +

Source/Runtime/Core/Public/Misc/ScopeExit.h, строка 41 · function

```
TScopeGuard<FuncType> ScopeExitSupport::FScopeGuardSyntaxSupport::operator +(FuncType && InFunc)
```

AST · строки 41–44

```
43 Возвращает TScopeGuard<FuncType>((FuncType&&)InFunc)
```

<a id="sym-1227057"></a>

## UE::TScopeLock::UE_NONCOPYABLE

Source/Runtime/Core/Public/Misc/ScopeLock.h, строка 23 · prototype

```
UE::TScopeLock::UE_NONCOPYABLE(TScopeLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1227058"></a>

## UE::TScopeLock::TScopeLock

Source/Runtime/Core/Public/Misc/ScopeLock.h, строка 25 · function

```
UE::TScopeLock::TScopeLock(MutexType & InMutex)
```

AST · строки 25–29

```
25 Инициализирует — : Mutex(&InMutex)
27 Вызывает check(Mutex)
28 Вызывает Mutex->Lock()
```

<a id="sym-1227059"></a>

## UE::TScopeLock::~TScopeLock

Source/Runtime/Core/Public/Misc/ScopeLock.h, строка 31 · function

```
UE::TScopeLock::~TScopeLock()
```

Передаёт управление Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Unlock()
```

<a id="sym-1227060"></a>

## UE::TScopeLock::Unlock

Source/Runtime/Core/Public/Misc/ScopeLock.h, строка 36 · function

```
void UE::TScopeLock::Unlock()
```

AST · строки 36–43

```
38 Если (Mutex)
40   Вызывает Mutex->Unlock()
41   Записывает в Mutex значение nullptr
```

<a id="sym-1227061"></a>

## UE::TConditionalScopeLock::UE_NONCOPYABLE

Source/Runtime/Core/Public/Misc/ScopeLock.h, строка 55 · prototype

```
UE::TConditionalScopeLock::UE_NONCOPYABLE(TConditionalScopeLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1227062"></a>

## UE::TConditionalScopeLock::TConditionalScopeLock

Source/Runtime/Core/Public/Misc/ScopeLock.h, строка 57 · function

```
UE::TConditionalScopeLock::TConditionalScopeLock(MutexType & InMutex,bool bShouldLock)
```

AST · строки 57–65

```
58 Инициализирует — : Mutex(bShouldLock ? &InMutex : nullptr)
60 Если (bShouldLock)
62   Вызывает check(Mutex)
63   Вызывает Mutex->Lock()
```

<a id="sym-1227063"></a>

## UE::TConditionalScopeLock::~TConditionalScopeLock

Source/Runtime/Core/Public/Misc/ScopeLock.h, строка 67 · function

```
UE::TConditionalScopeLock::~TConditionalScopeLock()
```

Передаёт управление Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает Unlock()
```

<a id="sym-1227064"></a>

## UE::TConditionalScopeLock::Unlock

Source/Runtime/Core/Public/Misc/ScopeLock.h, строка 72 · function

```
void UE::TConditionalScopeLock::Unlock()
```

AST · строки 72–79

```
74 Если (Mutex)
76   Вызывает Mutex->Unlock()
77   Записывает в Mutex значение nullptr
```

<a id="sym-1227065"></a>

## UE::TScopeUnlock::UE_NONCOPYABLE

Source/Runtime/Core/Public/Misc/ScopeLock.h, строка 100 · prototype

```
UE::TScopeUnlock::UE_NONCOPYABLE(TScopeUnlock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1227066"></a>

## UE::TScopeUnlock::TScopeUnlock

Source/Runtime/Core/Public/Misc/ScopeLock.h, строка 102 · function

```
UE::TScopeUnlock::TScopeUnlock(MutexType * InMutex)
```

AST · строки 102–108

```
102 Инициализирует — : Mutex(InMutex)
104 Если (Mutex)
106   Вызывает Mutex->Unlock()
```

<a id="sym-1227067"></a>

## UE::TScopeUnlock::~TScopeUnlock

Source/Runtime/Core/Public/Misc/ScopeLock.h, строка 110 · function

```
UE::TScopeUnlock::~TScopeUnlock()
```

AST · строки 110–116

```
112 Если (Mutex)
114   Вызывает Mutex->Lock()
```

<a id="sym-1227068"></a>

## FScopeLock::FScopeLock

Source/Runtime/Core/Public/Misc/ScopeLock.h, строка 148 · function

```
FScopeLock::FScopeLock(TNotNull<FCriticalSection * > InSyncObject)
```

AST · строки 148–150

```
148 Инициализирует — : UE::TScopeLock<FCriticalSection>(*InSyncObject)
149 Пустое тело функции.
```

<a id="sym-1227069"></a>

## FScopeUnlock::FScopeUnlock

Source/Runtime/Core/Public/Misc/ScopeLock.h, строка 179 · function

```
FScopeUnlock::FScopeUnlock(FCriticalSection * InSyncObject)
```

AST · строки 179–181

```
179 Инициализирует — : UE::TScopeUnlock<FCriticalSection>(InSyncObject)
180 Пустое тело функции.
```

<a id="sym-1227070"></a>

## UE::TReadScopeLock::UE_NONCOPYABLE

Source/Runtime/Core/Public/Misc/ScopeRWLock.h, строка 23 · prototype

```
UE::TReadScopeLock::UE_NONCOPYABLE(TReadScopeLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1227071"></a>

## UE::TReadScopeLock::TReadScopeLock

Source/Runtime/Core/Public/Misc/ScopeRWLock.h, строка 25 · function

```
UE_NODISCARD_CTOR UE::TReadScopeLock::TReadScopeLock(MutexType & InMutex)
```

Границы Ctags · строки 25–30

```
28 Вызывает check(Mutex)
29 Вызывает Mutex->ReadLock()
```

<a id="sym-1227072"></a>

## UE::TReadScopeLock::~TReadScopeLock

Source/Runtime/Core/Public/Misc/ScopeRWLock.h, строка 32 · function

```
UE::TReadScopeLock::~TReadScopeLock()
```

Передаёт управление ReadUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает ReadUnlock()
```

<a id="sym-1227073"></a>

## UE::TReadScopeLock::ReadUnlock

Source/Runtime/Core/Public/Misc/ScopeRWLock.h, строка 37 · function

```
void UE::TReadScopeLock::ReadUnlock()
```

AST · строки 37–44

```
39 Если (Mutex)
41   Вызывает Mutex->ReadUnlock()
42   Записывает в Mutex значение nullptr
```

<a id="sym-1227074"></a>

## UE::TWriteScopeLock::UE_NONCOPYABLE

Source/Runtime/Core/Public/Misc/ScopeRWLock.h, строка 62 · prototype

```
UE::TWriteScopeLock::UE_NONCOPYABLE(TWriteScopeLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1227075"></a>

## UE::TWriteScopeLock::TWriteScopeLock

Source/Runtime/Core/Public/Misc/ScopeRWLock.h, строка 64 · function

```
UE_NODISCARD_CTOR UE::TWriteScopeLock::TWriteScopeLock(MutexType & InMutex)
```

Границы Ctags · строки 64–69

```
67 Вызывает check(Mutex)
68 Вызывает Mutex->WriteLock()
```

<a id="sym-1227076"></a>

## UE::TWriteScopeLock::~TWriteScopeLock

Source/Runtime/Core/Public/Misc/ScopeRWLock.h, строка 71 · function

```
UE::TWriteScopeLock::~TWriteScopeLock()
```

Передаёт управление WriteUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает WriteUnlock()
```

<a id="sym-1227077"></a>

## UE::TWriteScopeLock::WriteUnlock

Source/Runtime/Core/Public/Misc/ScopeRWLock.h, строка 76 · function

```
void UE::TWriteScopeLock::WriteUnlock()
```

AST · строки 76–83

```
78 Если (Mutex)
80   Вызывает Mutex->WriteUnlock()
81   Записывает в Mutex значение nullptr
```

<a id="sym-1227078"></a>

## FReadScopeLock::FReadScopeLock

Source/Runtime/Core/Public/Misc/ScopeRWLock.h, строка 95 · function

```
UE_NODISCARD_CTOR FReadScopeLock::FReadScopeLock(FRWLock & InLock)
```

Передаёт управление Lock.ReadLock без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 95–99

```
98 Вызывает Lock.ReadLock()
```

<a id="sym-1227079"></a>

## FReadScopeLock::~FReadScopeLock

Source/Runtime/Core/Public/Misc/ScopeRWLock.h, строка 101 · function

```
FReadScopeLock::~FReadScopeLock()
```

Передаёт управление Lock.ReadUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает Lock.ReadUnlock()
```

<a id="sym-1227080"></a>

## FReadScopeLock::UE_NONCOPYABLE

Source/Runtime/Core/Public/Misc/ScopeRWLock.h, строка 109 · prototype

```
FReadScopeLock::UE_NONCOPYABLE(FReadScopeLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1227081"></a>

## FWriteScopeLock::FWriteScopeLock

Source/Runtime/Core/Public/Misc/ScopeRWLock.h, строка 116 · function

```
UE_NODISCARD_CTOR FWriteScopeLock::FWriteScopeLock(FRWLock & InLock)
```

Передаёт управление Lock.WriteLock без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 116–120

```
119 Вызывает Lock.WriteLock()
```

<a id="sym-1227082"></a>

## FWriteScopeLock::~FWriteScopeLock

Source/Runtime/Core/Public/Misc/ScopeRWLock.h, строка 122 · function

```
FWriteScopeLock::~FWriteScopeLock()
```

Передаёт управление Lock.WriteUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает Lock.WriteUnlock()
```

<a id="sym-1227083"></a>

## FWriteScopeLock::UE_NONCOPYABLE

Source/Runtime/Core/Public/Misc/ScopeRWLock.h, строка 130 · prototype

```
FWriteScopeLock::UE_NONCOPYABLE(FWriteScopeLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1227084"></a>

## UE::TRWScopeLock::UE_NONCOPYABLE

Source/Runtime/Core/Public/Misc/ScopeRWLock.h, строка 156 · prototype

```
UE::TRWScopeLock::UE_NONCOPYABLE(TRWScopeLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1227085"></a>

## UE::TRWScopeLock::TRWScopeLock

Source/Runtime/Core/Public/Misc/ScopeRWLock.h, строка 158 · function

```
UE_NODISCARD_CTOR UE::TRWScopeLock::TRWScopeLock(MutexType & InMutex,FRWScopeLockType InLockType)
```

Границы Ctags · строки 158–171

```
162 Вызывает check(Mutex)
163 Если (LockType == SLT_ReadOnly)
165   Вызывает Mutex->ReadLock()
167 Иначе
169   Вызывает Mutex->WriteLock()
```

<a id="sym-1227086"></a>

## UE::TRWScopeLock::~TRWScopeLock

Source/Runtime/Core/Public/Misc/ScopeRWLock.h, строка 173 · function

```
UE::TRWScopeLock::~TRWScopeLock()
```

AST · строки 173–183

```
175 Если (LockType == SLT_ReadOnly)
177   Вызывает Mutex->ReadUnlock()
179 Иначе
181   Вызывает Mutex->WriteUnlock()
```

<a id="sym-1227087"></a>

## FRWScopeLock::FRWScopeLock

Source/Runtime/Core/Public/Misc/ScopeRWLock.h, строка 201 · function

```
UE_NODISCARD_CTOR FRWScopeLock::FRWScopeLock(FRWLock & InLockObject,FRWScopeLockType InLockType)
```

Границы Ctags · строки 201–213

```
205 Если (LockType != SLT_ReadOnly)
207   Вызывает LockObject.WriteLock()
209 Иначе
211   Вызывает LockObject.ReadLock()
```

<a id="sym-1227088"></a>

## FRWScopeLock::ReleaseReadOnlyLockAndAcquireWriteLock_USE_WITH_CAUTION

Source/Runtime/Core/Public/Misc/ScopeRWLock.h, строка 219 · function

```
void FRWScopeLock::ReleaseReadOnlyLockAndAcquireWriteLock_USE_WITH_CAUTION()
```

AST · строки 219–227

```
221 Если (LockType == SLT_ReadOnly)
223   Вызывает LockObject.ReadUnlock()
224   Вызывает LockObject.WriteLock()
225   Записывает в LockType значение SLT_Write
```

<a id="sym-1227089"></a>

## FRWScopeLock::~FRWScopeLock

Source/Runtime/Core/Public/Misc/ScopeRWLock.h, строка 229 · function

```
FRWScopeLock::~FRWScopeLock()
```

AST · строки 229–239

```
231 Если (LockType == SLT_ReadOnly)
233   Вызывает LockObject.ReadUnlock()
235 Иначе
237   Вызывает LockObject.WriteUnlock()
```

<a id="sym-1227090"></a>

## FRWScopeLock::UE_NONCOPYABLE

Source/Runtime/Core/Public/Misc/ScopeRWLock.h, строка 242 · prototype

```
FRWScopeLock::UE_NONCOPYABLE(FRWScopeLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1227091"></a>

## UE::TScopeTryLock::TScopeTryLock

Source/Runtime/Core/Public/Misc/ScopeTryLock.h, строка 38 · function

```
UE::TScopeTryLock::TScopeTryLock(MutexType & InMutex)
```

AST · строки 38–44

```
40 Если (InMutex.TryLock())
42   Записывает в HeldMutex значение &InMutex
```

<a id="sym-1227092"></a>

## UE::TScopeTryLock::~TScopeTryLock

Source/Runtime/Core/Public/Misc/ScopeTryLock.h, строка 46 · function

```
UE::TScopeTryLock::~TScopeTryLock()
```

AST · строки 46–52

```
48 Если (HeldMutex)
50   Вызывает HeldMutex->Unlock()
```

<a id="sym-1227093"></a>

## UE::TScopeTryLock::IsLocked

Source/Runtime/Core/Public/Misc/ScopeTryLock.h, строка 54 · function

```
UE_FORCEINLINE_HINT bool UE::TScopeTryLock::IsLocked()
```

Результат определяет оператор != для левого операнда HeldMutex и правого операнда nullptr.

AST · строки 54–57

```
56 Возвращает HeldMutex != nullptr
```

<a id="sym-1227094"></a>

## UE::TScopeTryLock::TScopeTryLock

Source/Runtime/Core/Public/Misc/ScopeTryLock.h, строка 60 · prototype

```
UE::TScopeTryLock::TScopeTryLock(const TScopeTryLock &)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1227095"></a>

## UE::TScopeTryLock::operator =

Source/Runtime/Core/Public/Misc/ScopeTryLock.h, строка 61 · prototype

```
TScopeTryLock & UE::TScopeTryLock::operator =(TScopeTryLock &)
```

Явное объявление · строки 61–61

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1227096"></a>

## FScopeTryLock::FScopeTryLock

Source/Runtime/Core/Public/Misc/ScopeTryLock.h, строка 93 · function

```
FScopeTryLock::FScopeTryLock(TNotNull<FCriticalSection * > InCriticalSection)
```

AST · строки 93–95

```
93 Инициализирует — : UE::TScopeTryLock<FCriticalSection>(*InCriticalSection)
94 Пустое тело функции.
```

<a id="sym-1227097"></a>

## FScopedCVar::FScopedCVar

Source/Runtime/Core/Public/Misc/ScopedCVar.h, строка 18 · function

```
FScopedCVar::FScopedCVar(FString InConsoleVariableName,T Value,FName Tag="FScopedCVar")
```

AST · строки 18–27

```
19 Инициализирует — : CachedVariableName(InConsoleVariableName) , CachedTag(Tag)
22 Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(*CachedVariableName);
23 Если (ensure(ConsoleVariable))
25   Вызывает ConsoleVariable->Set(Value, ECVF_SetByTemp, Tag)
```

<a id="sym-1227098"></a>

## FScopedCVar::~FScopedCVar

Source/Runtime/Core/Public/Misc/ScopedCVar.h, строка 29 · function

```
FScopedCVar::~FScopedCVar()
```

AST · строки 29–36

```
31 Объявляет — IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(*CachedVariableName);
32 Если (ensure(ConsoleVariable))
34   Вызывает ConsoleVariable->Unset(ECVF_SetByTemp, CachedTag)
```

<a id="sym-1227099"></a>

## FScopedCVar::FScopedCVar

Source/Runtime/Core/Public/Misc/ScopedCVar.h, строка 38 · prototype

```
FScopedCVar::FScopedCVar(const FScopedCVar &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1227100"></a>

## FScopedCVar::operator =

Source/Runtime/Core/Public/Misc/ScopedCVar.h, строка 39 · prototype

```
FScopedCVar & FScopedCVar::operator =(const FScopedCVar &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1227101"></a>

## FScopedEvent::FScopedEvent

Source/Runtime/Core/Public/Misc/ScopedEvent.h, строка 23 · prototype

```
FScopedEvent::FScopedEvent()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193841)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1227102"></a>

## FScopedEvent::~FScopedEvent

Source/Runtime/Core/Public/Misc/ScopedEvent.h, строка 26 · prototype

```
FScopedEvent::~FScopedEvent()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193843)

Комментарий исходника

```
Destructor.
```

<a id="sym-1227103"></a>

## FScopedEvent::Trigger

Source/Runtime/Core/Public/Misc/ScopedEvent.h, строка 29 · function

```
void FScopedEvent::Trigger()
```

Передаёт управление Event->Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Event->Trigger()
```

<a id="sym-1227104"></a>

## FScopedEvent::IsReady

Source/Runtime/Core/Public/Misc/ScopedEvent.h, строка 40 · prototype

```
bool FScopedEvent::IsReady()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193842)

Комментарий исходника

```
Checks if the event has been triggered (used for special early out cases of scope event)
if this returns true once it will return true forever

@return returns true if the scoped event has been triggered once
```

<a id="sym-1227105"></a>

## FScopedEvent::Get

Source/Runtime/Core/Public/Misc/ScopedEvent.h, строка 47 · function

```
FEvent * FScopedEvent::Get()
```

AST · строки 47–50

```
49 Возвращает Event
```

<a id="sym-1227106"></a>

## FScopedSlowTask::FScopedSlowTask

Source/Runtime/Core/Public/Misc/ScopedSlowTask.h, строка 41 · function

```
FScopedSlowTask::FScopedSlowTask(float InAmountOfWork,const FText & InDefaultMessage=FText (),bool bInEnabled=true,FFeedbackContext & InContext=* GWarn)
```

AST · строки 41–45

```
42 Инициализирует — : FSlowTask(InAmountOfWork, InDefaultMessage, bInEnabled, InContext)
44 Вызывает Initialize()
```

<a id="sym-1227107"></a>

## FScopedSlowTask::~FScopedSlowTask

Source/Runtime/Core/Public/Misc/ScopedSlowTask.h, строка 47 · function

```
UE_FORCEINLINE_HINT FScopedSlowTask::~FScopedSlowTask()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Destroy()
```

<a id="sym-1227108"></a>

## FMD5::FMD5

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 60 · prototype

```
FMD5::FMD5()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200513)

<a id="sym-1227109"></a>

## FMD5::~FMD5

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 61 · prototype

```
FMD5::~FMD5()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200514)

<a id="sym-1227110"></a>

## FMD5::Update

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 70 · prototype

```
void FMD5::Update(const uint8 * input,uint64 inputLen)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200515)

Комментарий исходника

```
MD5 block update operation.  Continues an MD5 message-digest operation,
processing another message block, and updating the context.

@param input		input data
@param inputLen	length of the input data in bytes
```

<a id="sym-1227111"></a>

## FMD5::Final

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 79 · prototype

```
void FMD5::Final(uint8 * digest)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200516)

Комментарий исходника

```
MD5 finalization. Ends an MD5 message-digest operation, writing the
the message digest and zeroizing the context.
Digest is 16 BYTEs.

@param digest	pointer to a buffer where the digest should be stored ( must have at least 16 bytes )
```

<a id="sym-1227112"></a>

## FMD5::HashAnsiString

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 86 · function

```
FString FMD5::HashAnsiString(const TCHAR * String)
```

AST · строки 86–89

```
88 Возвращает HashBytes((unsigned char*)TCHAR_TO_ANSI(String), FCString::Strlen(String))
```

<a id="sym-1227113"></a>

## FMD5::HashBytes

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 96 · function

```
FString FMD5::HashBytes(const uint8 * input,uint64 inputLen)
```

AST · строки 96–111

```
98 Объявляет — uint8 Digest[16];
100 Объявляет — FMD5 Md5Gen;
102 Вызывает Md5Gen.Update(input, inputLen)
103 Вызывает Md5Gen.Final(Digest)
105 Объявляет — FString MD5;
106 Цикл — for (int32 i = 0; i < 16; i++)
108   Обновляет MD5 операцией += с FString::Printf(TEXT("%02x"), Digest[i])
110 Возвращает MD5
```

<a id="sym-1227114"></a>

## FMD5::Transform

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 121 · prototype

```
void FMD5::Transform(uint32 * state,const uint8 * block)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200517)

<a id="sym-1227115"></a>

## FMD5::Encode

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 122 · prototype

```
void FMD5::Encode(uint8 * output,const uint32 * input,int32 len)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200518)

<a id="sym-1227116"></a>

## FMD5::Decode

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 123 · prototype

```
void FMD5::Decode(uint32 * output,const uint8 * input,int32 len)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200519)

<a id="sym-1227117"></a>

## FMD5Hash::FMD5Hash

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 135 · function

```
FMD5Hash::FMD5Hash()
```

AST · строки 135–135

```
135 Инициализирует — : bIsValid(false)
135 Пустое тело функции.
```

<a id="sym-1227118"></a>

## FMD5Hash::IsValid

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 138 · function

```
bool FMD5Hash::IsValid() const
```

AST · строки 138–138

```
138 Возвращает bIsValid
```

<a id="sym-1227119"></a>

## FMD5Hash::Set

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 141 · function

```
void FMD5Hash::Set(FMD5 & MD5)
```

AST · строки 141–145

```
143 Вызывает MD5.Final(Bytes)
144 Записывает в bIsValid значение true
```

<a id="sym-1227120"></a>

## operator ==

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 148 · function

```
bool operator ==(const FMD5Hash & LHS,const FMD5Hash & RHS)
```

AST · строки 148–151

```
150 Возвращает LHS.bIsValid == RHS.bIsValid && (!LHS.bIsValid || FMemory::Memcmp(LHS.Bytes, RHS.Bytes, 16) == 0)
```

<a id="sym-1227121"></a>

## operator !=

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 154 · function

```
bool operator !=(const FMD5Hash & LHS,const FMD5Hash & RHS)
```

AST · строки 154–157

```
156 Возвращает LHS.bIsValid != RHS.bIsValid || (LHS.bIsValid && FMemory::Memcmp(LHS.Bytes, RHS.Bytes, 16) != 0)
```

<a id="sym-1227122"></a>

## operator <<

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 160 · function

```
FArchive & operator <<(FArchive & Ar,FMD5Hash & Hash)
```

Границы Ctags · строки 160–169

```
162 Операция — Ar << Hash.bIsValid
163 Если (Hash.bIsValid)
165   Вызывает Ar.Serialize(Hash.Bytes, 16)
168 Возвращает Ar
```

<a id="sym-1227123"></a>

## FMD5Hash::HashFile

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 172 · prototype

```
FMD5Hash FMD5Hash::HashFile(const TCHAR * InFilename,TArray<uint8> * Buffer=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200523)

Комментарий исходника

```
Hash the specified file contents (using the optionally supplied scratch buffer)
```

<a id="sym-1227124"></a>

## FMD5Hash::HashFileFromArchive

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 173 · prototype

```
FMD5Hash FMD5Hash::HashFileFromArchive(FArchive * Ar,TArray<uint8> * ScratchPad=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200524)

<a id="sym-1227125"></a>

## FMD5Hash::GetBytes

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 175 · function

```
const uint8 * FMD5Hash::GetBytes() const
```

AST · строки 175–175

```
175 Возвращает Bytes
```

<a id="sym-1227126"></a>

## FMD5Hash::GetSize

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 176 · function

```
const int32 FMD5Hash::GetSize() const
```

Возвращает результат sizeof с аргументами Bytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает sizeof(Bytes)
```

<a id="sym-1227127"></a>

## operator <<

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 185 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FMD5Hash & Hash)
```

Возвращает результат Hash.WriteCompactBinary с аргументами Writer. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 185–188

```
187 Возвращает Hash.WriteCompactBinary(Writer)
```

<a id="sym-1227128"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 189 · function

```
bool LoadFromCompactBinary(const FCbFieldView & Field,FMD5Hash & OutHash)
```

Возвращает результат OutHash.LoadFromCompactBinary с аргументами Field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает OutHash.LoadFromCompactBinary(Field)
```

<a id="sym-1227129"></a>

## LexToString

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 190 · function

```
FString LexToString(const FMD5Hash & InHash)
```

Возвращает результат InHash.LexToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает InHash.LexToString()
```

<a id="sym-1227130"></a>

## LexFromString

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 191 · function

```
void LexFromString(FMD5Hash & Hash,const TCHAR * InString)
```

Передаёт управление Hash.LexFromString с аргументами InString. Сам вызов записан как отдельная инструкция.

AST · строки 191–191

```
191 Вызывает Hash.LexFromString(InString)
```

<a id="sym-1227131"></a>

## FMD5Hash::WriteCompactBinary

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 193 · prototype

```
FCbWriter & FMD5Hash::WriteCompactBinary(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200525)

<a id="sym-1227132"></a>

## FMD5Hash::LoadFromCompactBinary

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 194 · prototype

```
bool FMD5Hash::LoadFromCompactBinary(const FCbFieldView & Field)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200526)

<a id="sym-1227133"></a>

## FMD5Hash::LexToString

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 195 · prototype

```
FString FMD5Hash::LexToString() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200520)

<a id="sym-1227134"></a>

## FMD5Hash::LexFromString

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 196 · prototype

```
void FMD5Hash::LexFromString(const TCHAR *)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200521)

<a id="sym-1227135"></a>

## MD5HashToGuid

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 203 · function

```
FGuid MD5HashToGuid(const FMD5Hash & Hash)
```

AST · строки 203–208

```
205 Объявляет — FGuid Result;
206 Вызывает FMemory::Memcpy(&Result, Hash.GetBytes(), sizeof(FGuid))
207 Возвращает Result
```

<a id="sym-1227136"></a>

## FSHAHash::FSHAHash

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 230 · function

```
FSHAHash::FSHAHash()
```

AST · строки 230–233

```
232 Вызывает FMemory::Memset(Hash, 0, sizeof(Hash))
```

<a id="sym-1227137"></a>

## FSHAHash::GetStringLen

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 235 · function

```
int32 FSHAHash::GetStringLen()
```

AST · строки 235–235

```
235 Возвращает UE_ARRAY_COUNT(Hash) * 2
```

<a id="sym-1227138"></a>

## FSHAHash::AppendString

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 237 · function

```
void FSHAHash::AppendString(FString & Out) const
```

AST · строки 237–240

```
239 Вызывает BytesToHex((const uint8*)Hash, sizeof(Hash), Out)
```

<a id="sym-1227139"></a>

## FSHAHash::ToString

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 242 · function

```
FString FSHAHash::ToString() const
```

AST · строки 242–245

```
244 Возвращает BytesToHex((const uint8*)Hash, sizeof(Hash))
```

<a id="sym-1227140"></a>

## FSHAHash::ToString

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 247 · function

```
void FSHAHash::ToString(TCHAR * Dest,bool bNullTerminate) const
```

AST · строки 247–261

```
249 Объявляет — constexpr auto Count = UE_ARRAY_COUNT(Hash);
250 Цикл — for (int i = 0; i < Count; ++i)
252   Объявляет — uint8 Val = Hash[i];
253   Записывает в Dest[i * 2] значение NibbleToTChar(Val >> 4)
254   Записывает в Dest[i * 2 + 1] значение NibbleToTChar(Val & 15)
257 Если (bNullTerminate)
259   Записывает в Dest[Count * 2] значение TEXT('\0')
```

<a id="sym-1227141"></a>

## FSHAHash::FromString

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 263 · function

```
void FSHAHash::FromString(const FStringView & Src)
```

AST · строки 263–267

```
265 Вызывает check(Src.Len() == GetStringLen())
266 Вызывает UE::String::HexToBytes(Src, Hash)
```

<a id="sym-1227142"></a>

## operator ==

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 269 · function

```
bool operator ==(const FSHAHash & X,const FSHAHash & Y)
```

AST · строки 269–272

```
271 Возвращает FMemory::Memcmp(&X.Hash, &Y.Hash, sizeof(X.Hash)) == 0
```

<a id="sym-1227143"></a>

## operator !=

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 274 · function

```
bool operator !=(const FSHAHash & X,const FSHAHash & Y)
```

AST · строки 274–277

```
276 Возвращает FMemory::Memcmp(&X.Hash, &Y.Hash, sizeof(X.Hash)) != 0
```

<a id="sym-1227144"></a>

## operator <

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 279 · function

```
bool operator <(const FSHAHash & X,const FSHAHash & Y)
```

AST · строки 279–282

```
281 Возвращает FMemory::Memcmp(&X.Hash, &Y.Hash, sizeof(X.Hash)) < 0
```

<a id="sym-1227145"></a>

## operator <<

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 284 · function

```
FArchive & operator <<(FArchive & Ar,FSHAHash & G)
```

Границы Ctags · строки 284–288

```
286 Вызывает Ar.Serialize(&G.Hash, sizeof(G.Hash))
287 Возвращает Ar
```

<a id="sym-1227146"></a>

## GetTypeHash

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 290 · function

```
uint32 GetTypeHash(const FSHAHash & InKey)
```

AST · строки 290–293

```
292 Возвращает *reinterpret_cast<const uint32*>(InKey.Hash)
```

<a id="sym-1227147"></a>

## LexToString

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 295 · function

```
FString LexToString(const FSHAHash & InHash)
```

Возвращает результат InHash.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–295

```
295 Возвращает InHash.ToString()
```

<a id="sym-1227148"></a>

## LexFromString

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 296 · function

```
void LexFromString(FSHAHash & InHash,const TCHAR * InString)
```

Передаёт управление InHash.FromString с аргументами InString. Сам вызов записан как отдельная инструкция.

AST · строки 296–296

```
296 Вызывает InHash.FromString(InString)
```

<a id="sym-1227149"></a>

## operator <<

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 297 · function

```
FStringBuilderBase & operator <<(FStringBuilderBase & Builder,const FSHAHash & InHash)
```

Границы Ctags · строки 297–297

```
297 Вызывает UE::String::BytesToHex(InHash.Hash, Builder)
297 Возвращает Builder
```

<a id="sym-1227150"></a>

## operator <<

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 298 · function

```
FAnsiStringBuilderBase & operator <<(FAnsiStringBuilderBase & Builder,const FSHAHash & InHash)
```

Границы Ctags · строки 298–298

```
298 Вызывает UE::String::BytesToHex(InHash.Hash, Builder)
298 Возвращает Builder
```

<a id="sym-1227151"></a>

## operator <<

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 299 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FSHAHash & InHash)
```

Возвращает результат InHash.WriteCompactBinary с аргументами Writer. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 299–299

```
299 Возвращает InHash.WriteCompactBinary(Writer)
```

<a id="sym-1227152"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 300 · function

```
bool LoadFromCompactBinary(const FCbFieldView & Field,FSHAHash & OutHash)
```

Возвращает результат OutHash.LoadFromCompactBinary с аргументами Field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–300

```
300 Возвращает OutHash.LoadFromCompactBinary(Field)
```

<a id="sym-1227153"></a>

## FSHAHash::LoadFromCompactBinary

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 302 · prototype

```
bool FSHAHash::LoadFromCompactBinary(const FCbFieldView & Field)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200527)

<a id="sym-1227154"></a>

## FSHAHash::WriteCompactBinary

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 303 · prototype

```
FCbWriter & FSHAHash::WriteCompactBinary(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200528)

<a id="sym-1227155"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 308 · prototype

```
void Freeze::IntrinsicToString(const FSHAHash & Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200529)

<a id="sym-1227156"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 311 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FSHAHash)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1227157"></a>

## FSHA1::FSHA1

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 319 · prototype

```
FSHA1::FSHA1()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200530)

Комментарий исходника

```
Constructor and Destructor
```

<a id="sym-1227158"></a>

## FSHA1::~FSHA1

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 320 · prototype

```
FSHA1::~FSHA1()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200531)

<a id="sym-1227159"></a>

## FSHA1::Reset

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 329 · prototype

```
void FSHA1::Reset()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200532)

<a id="sym-1227160"></a>

## FSHA1::Update

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 332 · prototype

```
void FSHA1::Update(const uint8 * data,uint64 len)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200538)

Комментарий исходника

```
Update the hash value
```

<a id="sym-1227161"></a>

## FSHA1::UpdateWithString

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 335 · prototype

```
void FSHA1::UpdateWithString(const TCHAR * data,uint32 len)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200539)

Комментарий исходника

```
Update the hash value with string
```

<a id="sym-1227162"></a>

## FSHA1::Update

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 339 · function

```
void FSHA1::Update(const Type & InData)
```

AST · строки 339–342

```
341 Вызывает Update(reinterpret_cast<const uint8*>(&InData), sizeof(Type))
```

<a id="sym-1227163"></a>

## FSHA1::Final

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 345 · prototype

```
void FSHA1::Final()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200540)

Комментарий исходника

```
Finalize hash and report
```

<a id="sym-1227164"></a>

## FSHA1::Finalize

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 348 · function

```
FSHAHash FSHA1::Finalize()
```

AST · строки 348–354

```
350 Вызывает Final()
351 Объявляет — FSHAHash Digest;
352 Вызывает GetHash(reinterpret_cast<uint8*>(&Digest))
353 Возвращает Digest
```

<a id="sym-1227165"></a>

## FSHA1::GetHash

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 357 · prototype

```
void FSHA1::GetHash(uint8 * puDest) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200541)

Комментарий исходника

```
Report functions: as pre-formatted and raw data
```

<a id="sym-1227166"></a>

## FSHA1::HashBuffer

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 366 · prototype

```
void FSHA1::HashBuffer(const void * Data,uint64 DataSize,uint8 * OutHash)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200542)

Комментарий исходника

```
Calculate the hash on a single block and return it

@param Data Input data to hash
@param DataSize Size of the Data block
@param OutHash Resulting hash value (20 byte buffer)
```

<a id="sym-1227167"></a>

## FSHA1::HashBuffer

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 375 · function

```
FSHAHash FSHA1::HashBuffer(const void * Data,uint64 DataSize)
```

AST · строки 375–380

```
377 Объявляет — FSHAHash Hash;
378 Вызывает HashBuffer(Data, DataSize, Hash.Hash)
379 Возвращает Hash
```

<a id="sym-1227168"></a>

## FSHA1::HMACBuffer

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 392 · prototype

```
void FSHA1::HMACBuffer(const void * Key,uint32 KeySize,const void * Data,uint64 DataSize,uint8 * OutHash)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200543)

Комментарий исходника

```
Generate the HMAC (Hash-based Message Authentication Code) for a block of data.
https://en.wikipedia.org/wiki/Hash-based_message_authentication_code

@param Key		The secret key to be used when generating the HMAC
@param KeySize	The size of the key
@param Data		Input data to hash
@param DataSize	Size of the Data block
@param OutHash	Resulting hash value (20 byte buffer)
```

<a id="sym-1227169"></a>

## FSHA1::InitializeFileHashesFromBuffer

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 402 · prototype

```
void FSHA1::InitializeFileHashesFromBuffer(uint8 * Buffer,uint64 BufferSize,bool bDuplicateKeyMemory=false)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200544)

Комментарий исходника

```
Shared hashes.sha reading code (each platform gets a buffer to the data,
then passes it to this function for processing)

@param Buffer Contents of hashes.sha (probably loaded from an a section in the executable)
@param BufferSize Size of Buffer
@param bDuplicateKeyMemory If Buffer is not always loaded, pass true so that the 20 byte hashes are duplicated
```

<a id="sym-1227170"></a>

## FSHA1::GetFileSHAHash

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 414 · prototype

```
bool FSHA1::GetFileSHAHash(const TCHAR * Pathname,uint8 Hash[20],bool bIsFullPackageHash=true)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200545)

Комментарий исходника

```
Gets the stored SHA hash from the platform, if it exists. This function
must be able to be called from any thread.

@param Pathname Pathname to the file to get the SHA for
@param Hash 20 byte array that receives the hash
@param bIsFullPackageHash true if we are looking for a full package hash, instead of a script code only hash

@return true if the hash was found, false otherwise
```

<a id="sym-1227171"></a>

## FSHA1::Transform

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 418 · prototype

```
void FSHA1::Transform(const uint8 * buffer,uint64 len)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200537)

Комментарий исходника

```
Private SHA-1 transformation
```

<a id="sym-1227172"></a>

## FAsyncSHAVerify::FAsyncSHAVerify

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 464 · function

```
FAsyncSHAVerify::FAsyncSHAVerify(void * InBuffer,uint64 InBufferSize,bool bInShouldDeleteBuffer,const TCHAR * InPathname,bool bInIsUnfoundHashAnError)
```

AST · строки 464–476

```
470 Инициализирует — : Buffer(InBuffer) , BufferSize(InBufferSize) , Pathname(InPathname) , bIsUnfoundHashAnError(bInIsUnfoundHashAnError) , bShouldDeleteBuffer(bInShouldDeleteBuffer)
475 Пустое тело функции.
```

<a id="sym-1227173"></a>

## FAsyncSHAVerify::DoWork

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 481 · prototype

```
void FAsyncSHAVerify::DoWork()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200546)

Комментарий исходника

```
Performs the async hash verification
```

<a id="sym-1227174"></a>

## FAsyncSHAVerify::CanAbandon

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 486 · function

```
bool FAsyncSHAVerify::CanAbandon()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 486–489

```
488 Возвращает true
```

<a id="sym-1227175"></a>

## FAsyncSHAVerify::Abandon

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 494 · function

```
void FAsyncSHAVerify::Abandon()
```

AST · строки 494–501

```
496 Если ( bShouldDeleteBuffer )
498   Вызывает FMemory::Free( Buffer )
499   Записывает в Buffer значение 0
```

<a id="sym-1227176"></a>

## FAsyncSHAVerify::GetStatId

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 503 · function

```
UE_FORCEINLINE_HINT TStatId FAsyncSHAVerify::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAsyncSHAVerify, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 503–506

```
505 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAsyncSHAVerify, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1227177"></a>

## appOnFailSHAVerification

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 518 · prototype

```
void appOnFailSHAVerification(const TCHAR * FailedPathname,bool bFailedDueToMissingHash)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200547)

Комментарий исходника

```
Callback that is called if the asynchronous SHA verification fails
This will be called from a pooled thread.

NOTE: Each platform is expected to implement this!

@param FailedPathname Pathname of file that failed to verify
@param bFailedDueToMissingHash true if the reason for the failure was that the hash was missing, and that was set as being an error condition
```

<a id="sym-1227178"></a>

## FBufferReaderWithSHA::FBufferReaderWithSHA

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 537 · function

```
FBufferReaderWithSHA::FBufferReaderWithSHA(void * Data,int64 Size,bool bInFreeOnClose,const TCHAR * SHASourcePathname,bool bIsPersistent=false,bool bInIsUnfoundHashAnError=false)
```

AST · строки 537–550

```
546 Инициализирует — : FBufferReaderBase(Data, Size, bInFreeOnClose, bIsPersistent) , SourcePathname(SHASourcePathname) , bIsUnfoundHashAnError(bInIsUnfoundHashAnError)
549 Пустое тело функции.
```

<a id="sym-1227179"></a>

## FBufferReaderWithSHA::~FBufferReaderWithSHA

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 552 · prototype

```
FBufferReaderWithSHA::~FBufferReaderWithSHA()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200548)

<a id="sym-1227180"></a>

## FBufferReaderWithSHA::Close

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 554 · prototype

```
bool FBufferReaderWithSHA::Close()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200549)

<a id="sym-1227181"></a>

## FBufferReaderWithSHA::GetArchiveName

Source/Runtime/Core/Public/Misc/SecureHash.h, строка 562 · function

```
FString FBufferReaderWithSHA::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FBufferReaderWithSHA". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–562

```
562 Возвращает TEXT("FBufferReaderWithSHA")
```

<a id="sym-1227182"></a>

## FSingleThreadEvent::FSingleThreadEvent

Source/Runtime/Core/Public/Misc/SingleThreadEvent.h, строка 24 · function

```
FSingleThreadEvent::FSingleThreadEvent()
```

AST · строки 24–27

```
25 Инициализирует — : bTriggered(false) , bManualReset(false)
27 Пустое тело функции.
```

<a id="sym-1227183"></a>

## FSingleThreadEvent::Create

Source/Runtime/Core/Public/Misc/SingleThreadEvent.h, строка 33 · function

```
bool FSingleThreadEvent::Create(bool bIsManualReset=false)
```

AST · строки 33–37

```
35 Записывает в bManualReset значение bIsManualReset
36 Возвращает true
```

<a id="sym-1227184"></a>

## FSingleThreadEvent::IsManualReset

Source/Runtime/Core/Public/Misc/SingleThreadEvent.h, строка 39 · function

```
bool FSingleThreadEvent::IsManualReset()
```

AST · строки 39–42

```
41 Возвращает bManualReset
```

<a id="sym-1227185"></a>

## FSingleThreadEvent::Trigger

Source/Runtime/Core/Public/Misc/SingleThreadEvent.h, строка 44 · function

```
void FSingleThreadEvent::Trigger()
```

Выполняет присваивание bTriggered из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в bTriggered значение true
```

<a id="sym-1227186"></a>

## FSingleThreadEvent::Reset

Source/Runtime/Core/Public/Misc/SingleThreadEvent.h, строка 49 · function

```
void FSingleThreadEvent::Reset()
```

Выполняет присваивание bTriggered из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–52

```
51 Записывает в bTriggered значение false
```

<a id="sym-1227187"></a>

## FSingleThreadEvent::Wait

Source/Runtime/Core/Public/Misc/SingleThreadEvent.h, строка 54 · function

```
bool FSingleThreadEvent::Wait(uint32 WaitTime,const bool bIgnoreThreadIdleStats=false)
```

AST · строки 54–61

```
58 Вызывает check(bTriggered)
59 Записывает в bTriggered значение bManualReset
60 Возвращает true
```

<a id="sym-1227188"></a>

## FSingleThreadRunnable::~FSingleThreadRunnable

Source/Runtime/Core/Public/Misc/SingleThreadRunnable.h, строка 15 · prototype

```
FSingleThreadRunnable::~FSingleThreadRunnable()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1227189"></a>

## FSingleThreadRunnable::Tick

Source/Runtime/Core/Public/Misc/SingleThreadRunnable.h, строка 18 · prototype

```
void FSingleThreadRunnable::Tick()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1227190"></a>

## FSlowTask::FSlowTask

Source/Runtime/Core/Public/Misc/SlowTask.h, строка 78 · prototype

```
FSlowTask::FSlowTask(const FSlowTask &)
```

Комментарий исходника

```
Prevent copying
```

<a id="sym-1227191"></a>

## FSlowTask::ForceRefresh

Source/Runtime/Core/Public/Misc/SlowTask.h, строка 81 · prototype

```
void FSlowTask::ForceRefresh(FFeedbackContext & Context)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200555)

Комментарий исходника

```
Whenever we encounter edge condition requiring to force a UI refresh
```

<a id="sym-1227192"></a>

## FSlowTask::MakeDialogIfNeeded

Source/Runtime/Core/Public/Misc/SlowTask.h, строка 84 · prototype

```
bool FSlowTask::MakeDialogIfNeeded()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200553)

Комментарий исходника

```
Handle dialog and delayed dialog creation logic
```

<a id="sym-1227193"></a>

## FSlowTask::MakeRecursiveDialogIfNeeded

Source/Runtime/Core/Public/Misc/SlowTask.h, строка 87 · prototype

```
void FSlowTask::MakeRecursiveDialogIfNeeded()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200552)

Комментарий исходника

```
Call MakeDialogIfNeeded on all scopes recursively to give them a chance to create a delayed dialog in the hierarchy
```

<a id="sym-1227194"></a>

## FSlowTask::ShouldCreateThrottledSlowTask

Source/Runtime/Core/Public/Misc/SlowTask.h, строка 94 · prototype

```
bool FSlowTask::ShouldCreateThrottledSlowTask()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200550)

Комментарий исходника

```
True if a slow task should be created. False if a slow task should not be created because another was created recently.
```

<a id="sym-1227195"></a>

## FSlowTask::FSlowTask

Source/Runtime/Core/Public/Misc/SlowTask.h, строка 103 · prototype

```
FSlowTask::FSlowTask(float InAmountOfWork,const FText & InDefaultMessage=FText (),bool bInEnabled=true,FFeedbackContext & InContext=* GWarn)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200551)

Комментарий исходника

```
Construct this scope from an amount of work to do, and a message to display
@param		InAmountOfWork			Arbitrary number of work units to perform (can be a percentage or number of steps).
									0 indicates that no progress frames are to be entered in this scope (automatically enters a frame encompassing the entire scope)
@param		InDefaultMessage		A message to display to the user to describe the purpose of the scope
@param		bInVisible				When false, this scope will have no effect. Allows for proper scoped objects that are conditionally hidden.
```

<a id="sym-1227196"></a>

## FSlowTask::Initialize

Source/Runtime/Core/Public/Misc/SlowTask.h, строка 106 · prototype

```
void FSlowTask::Initialize()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200554)

Комментарий исходника

```
Function that initializes the scope by adding it to its context's stack
```

<a id="sym-1227197"></a>

## FSlowTask::Destroy

Source/Runtime/Core/Public/Misc/SlowTask.h, строка 109 · prototype

```
void FSlowTask::Destroy()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200556)

Комментарий исходника

```
Function that finishes any remaining work and removes itself from the global scope stack
```

<a id="sym-1227198"></a>

## FSlowTask::MakeDialogDelayed

Source/Runtime/Core/Public/Misc/SlowTask.h, строка 117 · prototype

```
void FSlowTask::MakeDialogDelayed(float Threshold,bool bShowCancelButton=false,bool bAllowInPIE=false)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200557)

Комментарий исходника

```
Creates a new dialog for this slow task after the given time threshold. If the task completes before this time, no dialog will be shown.
@param		Threshold				Time in seconds before dialog will be shown.
@param		bShowCancelButton		Whether to show a cancel button on the dialog or not
@param		bAllowInPIE				Whether to allow this dialog in PIE. If false, this dialog will not appear during PIE sessions.
```

<a id="sym-1227199"></a>

## FSlowTask::MakeDialog

Source/Runtime/Core/Public/Misc/SlowTask.h, строка 124 · prototype

```
void FSlowTask::MakeDialog(bool bShowCancelButton=false,bool bAllowInPIE=false)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200562)

Комментарий исходника

```
Creates a new dialog for this slow task, if there is currently not one open
@param		bShowCancelButton		Whether to show a cancel button on the dialog or not
@param		bAllowInPIE				Whether to allow this dialog in PIE. If false, this dialog will not appear during PIE sessions.
```

<a id="sym-1227200"></a>

## FSlowTask::EnterProgressFrame

Source/Runtime/Core/Public/Misc/SlowTask.h, строка 131 · prototype

```
void FSlowTask::EnterProgressFrame(float ExpectedWorkThisFrame=1.f,const FText & Text=FText ())
```

[Разбор связанной реализации](symbols-1201.md#sym-1200558)

Комментарий исходника

```
Indicate that we are to enter a frame that will take up the specified amount of work. Completes any previous frames (potentially contributing to parent scopes' progress).
@param		ExpectedWorkThisFrame	The amount of work that will happen between now and the next frame, as a numerator of TotalAmountOfWork.
@param		Text					Optional text to describe this frame's purpose.
```

<a id="sym-1227201"></a>

## FSlowTask::TickProgress

Source/Runtime/Core/Public/Misc/SlowTask.h, строка 136 · prototype

```
void FSlowTask::TickProgress()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200559)

Комментарий исходника

```
Let the UI refresh but doesn't advance progress. This should be called at regular intervals even when no progress is being made to keep the UI responsive.
```

<a id="sym-1227202"></a>

## FSlowTask::ForceRefresh

Source/Runtime/Core/Public/Misc/SlowTask.h, строка 142 · prototype

```
void FSlowTask::ForceRefresh()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200560)

Комментарий исходника

```
Whenever we encounter edge condition requiring to force a UI refresh
(Like if another popup would show when the slow task finishes and you want it to show 100%)
```

<a id="sym-1227203"></a>

## FSlowTask::GetCurrentMessage

Source/Runtime/Core/Public/Misc/SlowTask.h, строка 147 · prototype

```
const FText & FSlowTask::GetCurrentMessage() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200561)

Комментарий исходника

```
Get the frame message or default message if empty
```

<a id="sym-1227204"></a>

## FSlowTask::ShouldCancel

Source/Runtime/Core/Public/Misc/SlowTask.h, строка 152 · prototype

```
bool FSlowTask::ShouldCancel() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200564)

Комментарий исходника

```
True if the user has requested that the slow task be canceled
```

<a id="sym-1227205"></a>

## FSlowTaskStack::GetProgressFraction

Source/Runtime/Core/Public/Misc/SlowTaskStack.h, строка 14 · prototype

```
float FSlowTaskStack::GetProgressFraction(int32 Index) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200566)

Комментарий исходника

```
Get the fraction of work that has been completed for the specified index in the stack (0=total progress)
```

<a id="sym-1227206"></a>

## UE::FSourceLocation::Current

Source/Runtime/Core/Public/Misc/SourceLocation.h, строка 107 · function

```
UE_CONSTEVAL FSourceLocation UE::FSourceLocation::Current(FSourceLocationImpl Impl=FSourceLocationImpl::current ())
```

AST · строки 107–110

```
109 Возвращает FSourceLocation(MoveTemp(Impl))
```

<a id="sym-1227207"></a>

## UE::FSourceLocation::GetLine

Source/Runtime/Core/Public/Misc/SourceLocation.h, строка 113 · function

```
uint32 UE::FSourceLocation::GetLine() const
```

Возвращает результат Impl.line без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает Impl.line()
```

<a id="sym-1227208"></a>

## UE::FSourceLocation::GetColumn

Source/Runtime/Core/Public/Misc/SourceLocation.h, строка 117 · function

```
uint32 UE::FSourceLocation::GetColumn() const
```

Возвращает результат Impl.column без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает Impl.column()
```

<a id="sym-1227209"></a>

## UE::FSourceLocation::GetFileName

Source/Runtime/Core/Public/Misc/SourceLocation.h, строка 121 · function

```
const char * UE::FSourceLocation::GetFileName() const
```

Возвращает результат Impl.file_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает Impl.file_name()
```

<a id="sym-1227210"></a>

## UE::FSourceLocation::GetFunctionName

Source/Runtime/Core/Public/Misc/SourceLocation.h, строка 125 · function

```
const char * UE::FSourceLocation::GetFunctionName() const
```

Возвращает результат Impl.function_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает Impl.function_name()
```

<a id="sym-1227211"></a>

## UE::FSourceLocation::FSourceLocation

Source/Runtime/Core/Public/Misc/SourceLocation.h, строка 131 · function

```
UE::FSourceLocation::FSourceLocation(FSourceLocationImpl && In)
```

AST · строки 131–134

```
132 Инициализирует — : Impl(MoveTemp(In))
133 Пустое тело функции.
```

<a id="sym-1227212"></a>

## UE::SourceLocation::Private::SerializeForLogFull

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 16 · prototype

```
void UE::SourceLocation::Private::SerializeForLogFull(FCbWriter & Writer,const FSourceLocation & Location)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200569)

<a id="sym-1227213"></a>

## UE::SourceLocation::Private::SerializeForLogFileAndLine

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 17 · prototype

```
void UE::SourceLocation::Private::SerializeForLogFileAndLine(FCbWriter & Writer,const FSourceLocation & Location)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200570)

<a id="sym-1227214"></a>

## UE::SourceLocation::FFullAdapter::ToString

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 36 · prototype

```
FString UE::SourceLocation::FFullAdapter::ToString() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200571)

Комментарий исходника

```
Converts the source location to a readable format with full information.

@return String representation of the source location.
```

<a id="sym-1227215"></a>

## UE::SourceLocation::FFullAdapter::ToUtf8String

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 37 · prototype

```
FUtf8String UE::SourceLocation::FFullAdapter::ToUtf8String() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200572)

Комментарий исходника

```
Converts the source location to a readable format with full information.

@return String representation of the source location.
```

<a id="sym-1227216"></a>

## UE::SourceLocation::FFullAdapter::ToString

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 44 · prototype

```
void UE::SourceLocation::FFullAdapter::ToString(FWideString & Out) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200573)

Комментарий исходника

```
Converts the source location to a readable format with full information, in place.

@param Out String to fill with the string representation of the source location.
```

<a id="sym-1227217"></a>

## UE::SourceLocation::FFullAdapter::ToString

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 45 · prototype

```
void UE::SourceLocation::FFullAdapter::ToString(FUtf8String & Out) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200574)

<a id="sym-1227218"></a>

## UE::SourceLocation::FFullAdapter::AppendString

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 52 · prototype

```
void UE::SourceLocation::FFullAdapter::AppendString(FWideStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200575)

Комментарий исходника

```
Converts the source location to a readable format with full information, appending to an existing string.

@param Out StringBuilder to append with the string representation of the source location.
```

<a id="sym-1227219"></a>

## UE::SourceLocation::FFullAdapter::AppendString

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 53 · prototype

```
void UE::SourceLocation::FFullAdapter::AppendString(FUtf8StringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200576)

<a id="sym-1227220"></a>

## UE::SourceLocation::SerializeForLog

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 55 · function

```
void UE::SourceLocation::SerializeForLog(FCbWriter & Writer,const FFullAdapter & Adapter)
```

Передаёт управление Private::SerializeForLogFull с аргументами Writer, Adapter.Location. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает Private::SerializeForLogFull(Writer, Adapter.Location)
```

<a id="sym-1227221"></a>

## UE::SourceLocation::operator <<

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 60 · function

```
FWideStringBuilderBase & UE::SourceLocation::operator <<(FWideStringBuilderBase & Builder,const FFullAdapter & Adapter)
```

Границы Ctags · строки 60–64

```
62 Вызывает Adapter.AppendString(Builder)
63 Возвращает Builder
```

<a id="sym-1227222"></a>

## UE::SourceLocation::operator <<

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 65 · function

```
FUtf8StringBuilderBase & UE::SourceLocation::operator <<(FUtf8StringBuilderBase & Builder,const FFullAdapter & Adapter)
```

Границы Ctags · строки 65–69

```
67 Вызывает Adapter.AppendString(Builder)
68 Возвращает Builder
```

<a id="sym-1227223"></a>

## UE::SourceLocation::FFileAndLineAdapter::ToString

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 84 · prototype

```
FString UE::SourceLocation::FFileAndLineAdapter::ToString() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200577)

Комментарий исходника

```
Converts the source location to a readable format with file and line information.

@return String representation of the source location.
```

<a id="sym-1227224"></a>

## UE::SourceLocation::FFileAndLineAdapter::ToUtf8String

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 85 · prototype

```
FUtf8String UE::SourceLocation::FFileAndLineAdapter::ToUtf8String() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200578)

Комментарий исходника

```
Converts the source location to a readable format with file and line information.

@return String representation of the source location.
```

<a id="sym-1227225"></a>

## UE::SourceLocation::FFileAndLineAdapter::ToString

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 92 · prototype

```
void UE::SourceLocation::FFileAndLineAdapter::ToString(FWideString & Out) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200579)

Комментарий исходника

```
Converts the source location to a readable format with file and line information, in place.

@param Out String to fill with the string representation of the source location.
```

<a id="sym-1227226"></a>

## UE::SourceLocation::FFileAndLineAdapter::ToString

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 93 · prototype

```
void UE::SourceLocation::FFileAndLineAdapter::ToString(FUtf8String & Out) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200580)

<a id="sym-1227227"></a>

## UE::SourceLocation::FFileAndLineAdapter::AppendString

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 100 · prototype

```
void UE::SourceLocation::FFileAndLineAdapter::AppendString(FWideStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200581)

Комментарий исходника

```
Converts the source location to a readable format with file and line information, appending to an existing string.

@param Out StringBuilder to append with the string representation of the source location.
```

<a id="sym-1227228"></a>

## UE::SourceLocation::FFileAndLineAdapter::AppendString

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 101 · prototype

```
void UE::SourceLocation::FFileAndLineAdapter::AppendString(FUtf8StringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200582)

<a id="sym-1227229"></a>

## UE::SourceLocation::SerializeForLog

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 103 · function

```
void UE::SourceLocation::SerializeForLog(FCbWriter & Writer,const FFileAndLineAdapter & Adapter)
```

Передаёт управление Private::SerializeForLogFileAndLine с аргументами Writer, Adapter.Location. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает Private::SerializeForLogFileAndLine(Writer, Adapter.Location)
```

<a id="sym-1227230"></a>

## UE::SourceLocation::operator <<

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 108 · function

```
FWideStringBuilderBase & UE::SourceLocation::operator <<(FWideStringBuilderBase & Builder,const FFileAndLineAdapter & Adapter)
```

Границы Ctags · строки 108–112

```
110 Вызывает Adapter.AppendString(Builder)
111 Возвращает Builder
```

<a id="sym-1227231"></a>

## UE::SourceLocation::operator <<

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 113 · function

```
FUtf8StringBuilderBase & UE::SourceLocation::operator <<(FUtf8StringBuilderBase & Builder,const FFileAndLineAdapter & Adapter)
```

Границы Ctags · строки 113–117

```
115 Вызывает Adapter.AppendString(Builder)
116 Возвращает Builder
```

<a id="sym-1227232"></a>

## UE::SourceLocation::Full

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 137 · function

```
FFullAdapter UE::SourceLocation::Full(const FSourceLocation & Location)
```

AST · строки 137–140

```
139 Возвращает { Location }
```

<a id="sym-1227233"></a>

## UE::SourceLocation::FileAndLine

Source/Runtime/Core/Public/Misc/SourceLocationUtils.h, строка 159 · function

```
FFileAndLineAdapter UE::SourceLocation::FileAndLine(const FSourceLocation & Location)
```

AST · строки 159–162

```
161 Возвращает { Location }
```

<a id="sym-1227234"></a>

## UE::FSpinLock::UE_NONCOPYABLE

Source/Runtime/Core/Public/Misc/SpinLock.h, строка 17 · prototype

```
UE::FSpinLock::UE_NONCOPYABLE(FSpinLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1227235"></a>

## UE::FSpinLock::FSpinLock

Source/Runtime/Core/Public/Misc/SpinLock.h, строка 19 · prototype

```
UE::FSpinLock::FSpinLock()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1227236"></a>

## UE::FSpinLock::Lock

Source/Runtime/Core/Public/Misc/SpinLock.h, строка 21 · function

```
void UE::FSpinLock::Lock()
```

AST · строки 21–35

```
23 Цикл с условием — while (true)
25   Если (!bFlag.exchange(true, std::memory_order_acquire))
27     Выходит из ближайшего цикла или switch — break;
30   Цикл с условием — while (bFlag.load(std::memory_order_relaxed))
32     Вызывает FPlatformProcess::Yield()
```

<a id="sym-1227237"></a>

## UE::FSpinLock::TryLock

Source/Runtime/Core/Public/Misc/SpinLock.h, строка 37 · function

```
bool UE::FSpinLock::TryLock()
```

AST · строки 37–40

```
39 Возвращает !bFlag.exchange(true, std::memory_order_acquire)
```

<a id="sym-1227238"></a>

## UE::FSpinLock::Unlock

Source/Runtime/Core/Public/Misc/SpinLock.h, строка 42 · function

```
void UE::FSpinLock::Unlock()
```

Передаёт управление bFlag.store с аргументами false, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает bFlag.store(false, std::memory_order_release)
```

<a id="sym-1227239"></a>

## UEStaticAssertCompleteType_Private::TUEStaticAssertTypeCheckerBase::Func

Source/Runtime/Core/Public/Misc/StaticAssertCompleteType.h, строка 20 · prototype

```
T & UEStaticAssertCompleteType_Private::TUEStaticAssertTypeCheckerBase::Func()
```

Реализация для этой записи пока не установлена.

<a id="sym-1227240"></a>

## UEStaticAssertCompleteType_Private::TUEStaticAssertTypeCheckerBase::Func

Source/Runtime/Core/Public/Misc/StaticAssertCompleteType.h, строка 25 · prototype

```
decltype(* +std::declval<T> ()) & UEStaticAssertCompleteType_Private::TUEStaticAssertTypeCheckerBase::Func()
```

Реализация для этой записи пока не установлена.

<a id="sym-1227241"></a>

## UEStaticAssertCompleteType_Private::TUEStaticAssertTypeCheckerBase::Func

Source/Runtime/Core/Public/Misc/StaticAssertCompleteType.h, строка 32 · prototype

```
T & UEStaticAssertCompleteType_Private::TUEStaticAssertTypeCheckerBase::Func()
```

Реализация для этой записи пока не установлена.

<a id="sym-1227242"></a>

## UEStaticAssertCompleteType_Private::TUEStaticAssertTypeCheckerBase::Func

Source/Runtime/Core/Public/Misc/StaticAssertCompleteType.h, строка 37 · prototype

```
T & UEStaticAssertCompleteType_Private::TUEStaticAssertTypeCheckerBase::Func()
```

Реализация для этой записи пока не установлена.

<a id="sym-1227243"></a>

## UEStaticAssertCompleteType_Private::TUEStaticAssertTypeChecker::Func

Source/Runtime/Core/Public/Misc/StaticAssertCompleteType.h, строка 47 · prototype

```
FIncompleteType UEStaticAssertCompleteType_Private::TUEStaticAssertTypeChecker::Func()
```

Комментарий исходника

```
Voids will give an unhelpful error message when trying to take a reference to them, so work around it
```

<a id="sym-1227244"></a>

## UEStaticAssertCompleteType_Private::TUEStaticAssertTypeChecker::Func

Source/Runtime/Core/Public/Misc/StaticAssertCompleteType.h, строка 48 · prototype

```
FIncompleteType UEStaticAssertCompleteType_Private::TUEStaticAssertTypeChecker::Func()
```

Комментарий исходника

```
Voids will give an unhelpful error message when trying to take a reference to them, so work around it
```

<a id="sym-1227245"></a>

## UEStaticAssertCompleteType_Private::TUEStaticAssertTypeChecker::Func

Source/Runtime/Core/Public/Misc/StaticAssertCompleteType.h, строка 49 · prototype

```
FIncompleteType UEStaticAssertCompleteType_Private::TUEStaticAssertTypeChecker::Func()
```

Комментарий исходника

```
Voids will give an unhelpful error message when trying to take a reference to them, so work around it
```

<a id="sym-1227246"></a>

## UEStaticAssertCompleteType_Private::TUEStaticAssertTypeChecker::Func

Source/Runtime/Core/Public/Misc/StaticAssertCompleteType.h, строка 50 · prototype

```
FIncompleteType UEStaticAssertCompleteType_Private::TUEStaticAssertTypeChecker::Func()
```

Комментарий исходника

```
Voids will give an unhelpful error message when trying to take a reference to them, so work around it
```

<a id="sym-1227247"></a>

## UEStaticAssertCompleteType_Private::TUEStaticAssertTypeChecker::Func

Source/Runtime/Core/Public/Misc/StaticAssertCompleteType.h, строка 54 · prototype

```
int UEStaticAssertCompleteType_Private::TUEStaticAssertTypeChecker::Func()
```

Комментарий исходника

```
References are always complete types, but as we're using sizeof to check and sizeof ignores
references, let's just return a known complete type to make it work.
```

<a id="sym-1227248"></a>

## UEStaticAssertCompleteType_Private::TUEStaticAssertTypeChecker::Func

Source/Runtime/Core/Public/Misc/StaticAssertCompleteType.h, строка 55 · prototype

```
int UEStaticAssertCompleteType_Private::TUEStaticAssertTypeChecker::Func()
```

Комментарий исходника

```
References are always complete types, but as we're using sizeof to check and sizeof ignores
references, let's just return a known complete type to make it work.
```

<a id="sym-1227249"></a>

## UEStaticAssertCompleteType_Private::TUEStaticAssertTypeChecker::Func

Source/Runtime/Core/Public/Misc/StaticAssertCompleteType.h, строка 58 · prototype

```
int UEStaticAssertCompleteType_Private::TUEStaticAssertTypeChecker::Func()
```

Комментарий исходника

```
Function types are complete types, but we can't form a reference to one, so let's just make those work too
```

<a id="sym-1227250"></a>

## UE::Core::Private::FDynamicStringBuilderToken::FDynamicStringBuilderToken

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 33 · prototype

```
UE::Core::Private::FDynamicStringBuilderToken::FDynamicStringBuilderToken()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1227251"></a>

## UE::Core::Private::FExternalStringBuilderToken::FExternalStringBuilderToken

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 40 · prototype

```
UE::Core::Private::FExternalStringBuilderToken::FExternalStringBuilderToken()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1227252"></a>

## TStringBuilderBase::TStringBuilderBase

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 89 · function

```
TStringBuilderBase::TStringBuilderBase()
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-1227253"></a>

## TStringBuilderBase::~TStringBuilderBase

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 93 · prototype

```
TStringBuilderBase::~TStringBuilderBase()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200583)

<a id="sym-1227254"></a>

## TStringBuilderBase::TStringBuilderBase

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 95 · prototype

```
TStringBuilderBase::TStringBuilderBase(const TStringBuilderBase &)
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1227255"></a>

## TStringBuilderBase::TStringBuilderBase

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 96 · prototype

```
TStringBuilderBase::TStringBuilderBase(TStringBuilderBase &&)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1227256"></a>

## TStringBuilderBase::operator =

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 98 · prototype

```
TStringBuilderBase & TStringBuilderBase::operator =(const TStringBuilderBase &)
```

Явное объявление · строки 98–98

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1227257"></a>

## TStringBuilderBase::operator =

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 99 · prototype

```
TStringBuilderBase & TStringBuilderBase::operator =(TStringBuilderBase &&)
```

Явное объявление · строки 99–99

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1227258"></a>

## TStringBuilderBase::operator =

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 101 · function

```
TStringBuilderBase & TStringBuilderBase::operator =(ViewType Str)
```

Границы Ctags · строки 101–105

```
103 Вызывает Reset()
104 Возвращает Append(Str)
```

<a id="sym-1227259"></a>

## TStringBuilderBase::operator =

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 107 · function

```
TStringBuilderBase & TStringBuilderBase::operator =(const CharType * Str)
```

Границы Ctags · строки 107–110

```
109 Возвращает *this = ViewType(Str)
```

<a id="sym-1227260"></a>

## TStringBuilderBase::TStringBuilderBase

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 113 · function

```
TStringBuilderBase::TStringBuilderBase(CharType * BufferPointer,int32 BufferCapacity)
```

AST · строки 113–116

```
114 Инициализирует — : TStringBuilderBase(BufferPointer, BufferCapacity, UE::Core::Private::FDynamicStringBuilderToken{})
115 Пустое тело функции.
```

<a id="sym-1227261"></a>

## TStringBuilderBase::Len

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 118 · function

```
int32 TStringBuilderBase::Len() const
```

Возвращает результат int32 с аргументами CurPos - Base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает int32(CurPos - Base)
```

<a id="sym-1227262"></a>

## TStringBuilderBase::GetData

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 124 · function

```
CharType * TStringBuilderBase::GetData()
```

Границы Ctags · строки 124–127

```
126 Возвращает Base
```

<a id="sym-1227263"></a>

## TStringBuilderBase::GetData

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 129 · function

```
const CharType * TStringBuilderBase::GetData() const
```

Границы Ctags · строки 129–132

```
131 Возвращает Base
```

<a id="sym-1227264"></a>

## TStringBuilderBase::ToString

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 139 · function

```
const CharType * TStringBuilderBase::ToString()
```

Границы Ctags · строки 139–143

```
141 Вызывает EnsureNulTerminated()
142 Возвращает Base
```

<a id="sym-1227265"></a>

## TStringBuilderBase::operator *

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 146 · function

```
const CharType * TStringBuilderBase::operator *()
```

Границы Ctags · строки 146–150

```
148 Вызывает EnsureNulTerminated()
149 Возвращает Base
```

<a id="sym-1227266"></a>

## TStringBuilderBase::ToView

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 153 · function

```
ViewType TStringBuilderBase::ToView() const
```

Границы Ctags · строки 153–156

```
155 Возвращает ViewType(Base, Len())
```

<a id="sym-1227267"></a>

## TStringBuilderBase::LastChar

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 159 · function

```
CharType TStringBuilderBase::LastChar() const
```

AST · строки 159–162

```
161 Возвращает *(CurPos - 1)
```

<a id="sym-1227268"></a>

## TStringBuilderBase::GetAllocatedSize

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 170 · function

```
SIZE_T TStringBuilderBase::GetAllocatedSize() const
```

AST · строки 170–173

```
172 Возвращает bIsDynamic ? (End - Base) * sizeof(CharType) : 0
```

<a id="sym-1227269"></a>

## TStringBuilderBase::Reset

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 178 · function

```
void TStringBuilderBase::Reset()
```

Выполняет присваивание CurPos из Base. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–181

```
180 Записывает в CurPos значение Base
```

<a id="sym-1227270"></a>

## TStringBuilderBase::AddUninitialized

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 190 · function

```
int32 TStringBuilderBase::AddUninitialized(int32 InCount)
```

AST · строки 190–196

```
192 Вызывает EnsureAdditionalCapacity(InCount)
193 Объявляет — const int32 OldCount = Len();
194 Обновляет CurPos операцией += с InCount
195 Возвращает OldCount
```

<a id="sym-1227271"></a>

## TStringBuilderBase::Reserve

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 205 · function

```
void TStringBuilderBase::Reserve(int32 InNewCapacity)
```

AST · строки 205–213

```
207 Вызывает checkSlow(InNewCapacity >= 0)
208 Объявляет — const int32 CurrentCapacity = (int32)(End - Base);
209 Если (CurrentCapacity < InNewCapacity)
211   Вызывает Extend(InNewCapacity - CurrentCapacity)
```

<a id="sym-1227272"></a>

## TStringBuilderBase::RemoveSuffix

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 218 · function

```
void TStringBuilderBase::RemoveSuffix(int32 InCount)
```

AST · строки 218–222

```
220 Вызывает check(InCount <= Len())
221 Обновляет CurPos операцией -= с InCount
```

<a id="sym-1227273"></a>

## TStringBuilderBase::Append

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 226 · function

```
BuilderType & TStringBuilderBase::Append(const OtherCharType * const String,const int32 Length)
```

Границы Ctags · строки 226–235

```
228 Объявляет — int32 ConvertedLength = FPlatformString::ConvertedLength<CharType>(String, Length);
229 Вызывает EnsureAdditionalCapacity(ConvertedLength)
230 Если (Length)
232   Записывает в CurPos значение FPlatformString::Convert(CurPos, ConvertedLength, String, Length)
234 Возвращает *this
```

<a id="sym-1227274"></a>

## TStringBuilderBase::Append

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 238 · function

```
decltype(Append (MakeStringView (Forward<CharRangeType> (Range)).GetData (),int32 (0))) TStringBuilderBase::Append(CharRangeType && Range)
```

AST · строки 238–242

```
240 Объявляет — const TStringView View = MakeStringView(Forward<CharRangeType>(Range));
241 Возвращает Append(View.GetData(), View.Len())
```

<a id="sym-1227275"></a>

## TStringBuilderBase::AppendChar

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 248 · function

```
BuilderType & TStringBuilderBase::AppendChar(AppendedCharType Char)
```

Границы Ctags · строки 248–262

```
250 Если (TIsCharEncodingSimplyConvertibleTo_V<AppendedCharType, CharType>)
252   Вызывает EnsureAdditionalCapacity(1)
253   Записывает в *CurPos++ значение (CharType)Char
255 Иначе
257   Объявляет — int32 ConvertedLength = FPlatformString::ConvertedLength<CharType>(&Char, 1);
258   Вызывает EnsureAdditionalCapacity(ConvertedLength)
259   Записывает в CurPos значение FPlatformString::Convert(CurPos, ConvertedLength, &Char, 1)
261 Возвращает *this
```

<a id="sym-1227276"></a>

## TStringBuilderBase::ReplaceAt

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 265 · function

```
void TStringBuilderBase::ReplaceAt(int32 Pos,int32 RemoveLen,ViewType Str)
```

AST · строки 265–296

```
267 Вызывает check(Pos >= 0)
268 Вызывает check(RemoveLen >= 0)
269 Вызывает check(Pos + RemoveLen <= Len())
271 Объявляет — const int DeltaLen = Str.Len() - RemoveLen;
272 Если (DeltaLen < 0)
274   Обновляет CurPos операцией += с DeltaLen
276   Цикл — for (CharType* It = Base + Pos, *NewEnd = CurPos; It != NewEnd; ++It)
278     Записывает в *It значение *(It - DeltaLen)
281 Иначе
281   Если (DeltaLen > 0)
283     Вызывает EnsureAdditionalCapacity(DeltaLen)
284     Обновляет CurPos операцией += с DeltaLen
286     Цикл — for (CharType* It = CurPos - 1, *StopIt = Base + Pos + Str.Len() - 1; It != StopIt; --It)
288       Записывает в *It значение *(It - DeltaLen)
292 Если (Str.Len())
294   Вызывает Str.CopyString(Base + Pos, Str.Len())
```

<a id="sym-1227277"></a>

## TStringBuilderBase::InsertAt

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 299 · function

```
void TStringBuilderBase::InsertAt(int32 Pos,ViewType Str)
```

Передаёт управление ReplaceAt с аргументами Pos, 0, Str. Сам вызов записан как отдельная инструкция.

AST · строки 299–302

```
301 Вызывает ReplaceAt(Pos, 0, Str)
```

<a id="sym-1227278"></a>

## TStringBuilderBase::RemoveAt

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 305 · function

```
void TStringBuilderBase::RemoveAt(int32 Pos,int32 RemoveLen)
```

AST · строки 305–308

```
307 Вызывает ReplaceAt(Pos, RemoveLen, ViewType())
```

<a id="sym-1227279"></a>

## TStringBuilderBase::Prepend

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 311 · function

```
void TStringBuilderBase::Prepend(ViewType Str)
```

Передаёт управление ReplaceAt с аргументами 0, 0, Str. Сам вызов записан как отдельная инструкция.

AST · строки 311–314

```
313 Вызывает ReplaceAt(0, 0, Str)
```

<a id="sym-1227280"></a>

## TStringBuilderBase::Add

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 318 · function

```
decltype(AppendChar (Char),(void)0) TStringBuilderBase::Add(AppendedCharType Char)
```

Передаёт управление AppendChar с аргументами Char. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 318–321

```
320 Вызывает AppendChar(Char)
```

<a id="sym-1227281"></a>

## TStringBuilderBase::Join

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 340 · function

```
BuilderType & TStringBuilderBase::Join(RangeType && InRange,const DelimiterType & InDelimiter)
```

Границы Ctags · строки 340–356

```
342 Объявляет — bool bFirst = true;
343 Перебор — for (auto&& Elem : Forward<RangeType>(InRange))
345   Если (bFirst)
347     Записывает в bFirst значение false
349   Иначе
351     Операция — *this << InDelimiter
353   Операция — *this << Elem
355 Возвращает *this
```

<a id="sym-1227282"></a>

## TStringBuilderBase::JoinQuoted

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 377 · function

```
BuilderType & TStringBuilderBase::JoinQuoted(RangeType && InRange,const DelimiterType & InDelimiter,const QuoteType & InQuote)
```

Границы Ctags · строки 377–393

```
379 Объявляет — bool bFirst = true;
380 Перебор — for (auto&& Elem : Forward<RangeType>(InRange))
382   Если (bFirst)
384     Записывает в bFirst значение false
386   Иначе
388     Операция — *this << InDelimiter
390   Операция — *this << InQuote << Elem << InQuote
392 Возвращает *this
```

<a id="sym-1227283"></a>

## TStringBuilderBase::Appendf

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 407 · function

```
BuilderType & TStringBuilderBase::Appendf(const FmtType & Fmt,Types...Args)
```

Границы Ctags · строки 407–411

```
409 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to Appendf.");
410 Возвращает AppendfImpl(*this, (const CharType*)Fmt, Forward<Types>(Args)...)
```

<a id="sym-1227284"></a>

## TStringBuilderBase::AppendV

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 418 · prototype

```
BuilderType & TStringBuilderBase::AppendV(const CharType * Fmt,va_list Args)
```

Комментарий исходника

```
Appends to the string builder similarly to how classic vsprintf works.

@param Fmt A format string that specifies how to format the additional arguments. Refer to standard printf format.
```

<a id="sym-1227285"></a>

## TStringBuilderBase::AppendfImpl

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 421 · prototype

```
BuilderType & VARARGS TStringBuilderBase::AppendfImpl(BuilderType & Self,const CharType * Fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 410](symbols-1228.md#sym-1227283)

<a id="sym-1227286"></a>

## begin

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 423 · function

```
CharType * begin(TStringBuilderBase & Builder)
```

Возвращает результат Builder.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–423

```
423 Возвращает Builder.GetData()
```

<a id="sym-1227287"></a>

## begin

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 424 · function

```
const CharType * begin(const TStringBuilderBase & Builder)
```

Возвращает результат Builder.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–424

```
424 Возвращает Builder.GetData()
```

<a id="sym-1227288"></a>

## end

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 425 · function

```
CharType * end(TStringBuilderBase & Builder)
```

AST · строки 425–425

```
425 Возвращает Builder.GetData() + Builder.Len()
```

<a id="sym-1227289"></a>

## end

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 426 · function

```
const CharType * end(const TStringBuilderBase & Builder)
```

AST · строки 426–426

```
426 Возвращает Builder.GetData() + Builder.Len()
```

<a id="sym-1227290"></a>

## TStringBuilderBase::TStringBuilderBase

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 429 · function

```
TStringBuilderBase::TStringBuilderBase(CharType * InBase,int32 InCapacity,UE::Core::Private::FDynamicStringBuilderToken)
```

AST · строки 429–434

```
430 Инициализирует — : Base(InBase) , CurPos(InBase) , End(InBase + InCapacity)
433 Пустое тело функции.
```

<a id="sym-1227291"></a>

## TStringBuilderBase::TStringBuilderBase

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 436 · function

```
TStringBuilderBase::TStringBuilderBase(CharType * InBase,int32 InCapacity,UE::Core::Private::FExternalStringBuilderToken)
```

AST · строки 436–442

```
437 Инициализирует — : Base(InBase) , CurPos(InBase) , End(InBase + InCapacity) , bIsExternal(true)
441 Пустое тело функции.
```

<a id="sym-1227292"></a>

## TStringBuilderBase::Initialize

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 445 · function

```
void TStringBuilderBase::Initialize(CharType * InBase,int32 InCapacity)
```

AST · строки 445–450

```
447 Записывает в Base значение InBase
448 Записывает в CurPos значение InBase
449 Записывает в End значение Base + InCapacity
```

<a id="sym-1227293"></a>

## TStringBuilderBase::EnsureNulTerminated

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 452 · function

```
void TStringBuilderBase::EnsureNulTerminated()
```

AST · строки 452–456

```
454 Вызывает EnsureAdditionalCapacity(1)
455 Записывает в *CurPos значение CharType(0)
```

<a id="sym-1227294"></a>

## TStringBuilderBase::EnsureAdditionalCapacity

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 458 · function

```
void TStringBuilderBase::EnsureAdditionalCapacity(int32 RequiredAdditionalCapacity)
```

AST · строки 458–468

```
462 Если (LIKELY((CurPos + RequiredAdditionalCapacity) <= End))
464   Завершает вызов без значения
467 Вызывает Extend(RequiredAdditionalCapacity)
```

<a id="sym-1227295"></a>

## TStringBuilderBase::Extend

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 470 · prototype

```
void TStringBuilderBase::Extend(SIZE_T ExtraCapacity)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200584)

<a id="sym-1227296"></a>

## TStringBuilderBase::AllocBuffer

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 472 · prototype

```
void * TStringBuilderBase::AllocBuffer(SIZE_T CharCount)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200585)

<a id="sym-1227297"></a>

## TStringBuilderBase::FreeBuffer

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 473 · prototype

```
void TStringBuilderBase::FreeBuffer(void * Buffer)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200586)

<a id="sym-1227298"></a>

## GetNum

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 483 · function

```
int32 GetNum(const TStringBuilderBase<CharType> & Builder)
```

Возвращает результат Builder.Len без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 483–486

```
485 Возвращает Builder.Len()
```

<a id="sym-1227299"></a>

## TStringBuilderWithBuffer::TStringBuilderWithBuffer

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 499 · function

```
TStringBuilderWithBuffer::TStringBuilderWithBuffer()
```

AST · строки 499–502

```
500 Инициализирует — : TStringBuilderBase<CharType>(StringBuffer, BufferSize, UE::Core::Private::FDynamicStringBuilderToken{})
501 Пустое тело функции.
```

<a id="sym-1227300"></a>

## TStringBuilderWithBuffer::TStringBuilderWithBuffer

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 508 · function

```
TStringBuilderWithBuffer::TStringBuilderWithBuffer(EInPlace,ArgTypes &&...Args)
```

AST · строки 508–512

```
509 Инициализирует — : TStringBuilderBase<CharType>(StringBuffer, BufferSize, UE::Core::Private::FDynamicStringBuilderToken{})
511 Операция — (*this << ... << (ArgTypes&&)Args)
```

<a id="sym-1227301"></a>

## TExternalStringBuilder::TExternalStringBuilder

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 531 · function

```
TExternalStringBuilder::TExternalStringBuilder(CharType * Buffer,int32 BufferSize)
```

AST · строки 531–534

```
532 Инициализирует — : TStringBuilderBase<CharType>(Buffer, BufferSize, UE::Core::Private::FExternalStringBuilderToken{})
533 Пустое тело функции.
```

<a id="sym-1227302"></a>

## operator <<

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 544 · function

```
decltype(Builder.Append (MakeStringView (Forward<CharRangeType> (Str)))) operator <<(TStringBuilderBase<CharType> & Builder,CharRangeType && Str)
```

AST · строки 544–555

```
547 Если (std::is_convertible_v<CharRangeType, FAnsiStringView>)
549   Возвращает Builder.Append(ImplicitConv<FAnsiStringView>(Forward<CharRangeType>(Str)))
551 Иначе
553   Возвращает Builder.Append(MakeStringView(Forward<CharRangeType>(Str)))
```

<a id="sym-1227303"></a>

## operator <<

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 557 · function

```
FAnsiStringBuilderBase & operator <<(FAnsiStringBuilderBase & Builder,ANSICHAR Char)
```

Возвращает результат Builder.AppendChar с аргументами Char. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 557–557

```
557 Возвращает Builder.AppendChar(Char)
```

<a id="sym-1227304"></a>

## operator <<

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 558 · prototype

```
FAnsiStringBuilderBase & operator <<(FAnsiStringBuilderBase & Builder,UTF8CHAR Char)
```

Явное объявление · строки 558–558

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1227305"></a>

## operator <<

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 559 · prototype

```
FAnsiStringBuilderBase & operator <<(FAnsiStringBuilderBase & Builder,WIDECHAR Char)
```

Явное объявление · строки 559–559

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1227306"></a>

## operator <<

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 560 · function

```
FWideStringBuilderBase & operator <<(FWideStringBuilderBase & Builder,ANSICHAR Char)
```

Возвращает результат Builder.AppendChar с аргументами Char. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 560–560

```
560 Возвращает Builder.AppendChar(Char)
```

<a id="sym-1227307"></a>

## operator <<

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 561 · prototype

```
FWideStringBuilderBase & operator <<(FWideStringBuilderBase & Builder,UTF8CHAR Char)
```

Явное объявление · строки 561–561

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1227308"></a>

## operator <<

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 562 · function

```
FWideStringBuilderBase & operator <<(FWideStringBuilderBase & Builder,WIDECHAR Char)
```

Возвращает результат Builder.AppendChar с аргументами Char. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 562–562

```
562 Возвращает Builder.AppendChar(Char)
```

<a id="sym-1227309"></a>

## operator <<

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 563 · function

```
FUtf8StringBuilderBase & operator <<(FUtf8StringBuilderBase & Builder,ANSICHAR Char)
```

Границы Ctags · строки 563–563

```
563 Возвращает Builder.AppendChar(UTF8CHAR(Char))
```

<a id="sym-1227310"></a>

## operator <<

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 564 · function

```
FUtf8StringBuilderBase & operator <<(FUtf8StringBuilderBase & Builder,UTF8CHAR Char)
```

Возвращает результат Builder.AppendChar с аргументами Char. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 564–564

```
564 Возвращает Builder.AppendChar(Char)
```

<a id="sym-1227311"></a>

## operator <<

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 565 · prototype

```
FUtf8StringBuilderBase & operator <<(FUtf8StringBuilderBase & Builder,WIDECHAR Char)
```

Явное объявление · строки 565–565

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1227312"></a>

## operator <<

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 566 · function

```
FWideStringBuilderBase & operator <<(FWideStringBuilderBase & Builder,UTF32CHAR Char)
```

Возвращает результат Builder.AppendChar с аргументами Char. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 566–566

```
566 Возвращает Builder.AppendChar(Char)
```

<a id="sym-1227313"></a>

## operator <<

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 567 · function

```
FUtf8StringBuilderBase & operator <<(FUtf8StringBuilderBase & Builder,UTF32CHAR Char)
```

Возвращает результат Builder.AppendChar с аргументами Char. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 567–567

```
567 Возвращает Builder.AppendChar(Char)
```

<a id="sym-1227314"></a>

## operator +=

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 570 · function

```
FStringBuilderBase & operator +=(FStringBuilderBase & Builder,ANSICHAR Char)
```

Возвращает результат Builder.AppendChar с аргументами Char. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 570–570

```
570 Возвращает Builder.AppendChar(Char)
```

<a id="sym-1227315"></a>

## operator +=

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 571 · function

```
FStringBuilderBase & operator +=(FStringBuilderBase & Builder,WIDECHAR Char)
```

Возвращает результат Builder.AppendChar с аргументами Char. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 571–571

```
571 Возвращает Builder.AppendChar(Char)
```

<a id="sym-1227316"></a>

## operator +=

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 572 · function

```
FStringBuilderBase & operator +=(FStringBuilderBase & Builder,UTF8CHAR Char)
```

Возвращает результат Builder.AppendChar с аргументами Char. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 572–572

```
572 Возвращает Builder.AppendChar(Char)
```

<a id="sym-1227317"></a>

## operator +=

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 573 · function

```
FStringBuilderBase & operator +=(FStringBuilderBase & Builder,FWideStringView Str)
```

Возвращает результат Builder.Append с аргументами Str. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 573–573

```
573 Возвращает Builder.Append(Str)
```

<a id="sym-1227318"></a>

## operator +=

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 574 · function

```
FStringBuilderBase & operator +=(FStringBuilderBase & Builder,FUtf8StringView Str)
```

Возвращает результат Builder.Append с аргументами Str. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 574–574

```
574 Возвращает Builder.Append(Str)
```

<a id="sym-1227319"></a>

## operator <<

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 579 · function

```
FAnsiStringBuilderBase & operator <<(FAnsiStringBuilderBase & Builder,T Value)
```

Возвращает результат Builder.Append с аргументами Value ? "true" : "false". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 579–579

```
579 Возвращает Builder.Append(Value ? "true" : "false")
```

<a id="sym-1227320"></a>

## operator <<

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 581 · function

```
FWideStringBuilderBase & operator <<(FWideStringBuilderBase & Builder,T Value)
```

Границы Ctags · строки 581–581

```
581 Возвращает Builder.Append(Value ? WIDETEXT("true") : WIDETEXT("false"))
```

<a id="sym-1227321"></a>

## operator <<

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 583 · function

```
FUtf8StringBuilderBase & operator <<(FUtf8StringBuilderBase & Builder,T Value)
```

Границы Ctags · строки 583–583

```
583 Возвращает Builder.Append(Value ? UTF8TEXT("true") : UTF8TEXT("false"))
```

<a id="sym-1227322"></a>

## operator <<

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 615 · function

```
TStringBuilderBase<CharType> & operator <<(TStringBuilderBase<CharType> & Builder,const T & Value)
```

Границы Ctags · строки 615–619

```
618 Возвращает Builder.Appendf(TFormatSpecifier<std::remove_cv_t<T>>::template GetFormatSpecifier<CharType>(), Value)
```

<a id="sym-1227323"></a>

## WriteToString

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 630 · function

```
TStringBuilderWithBuffer<TCHAR,BufferSize> WriteToString(ArgTypes &&...Args)
```

AST · строки 630–633

```
632 Возвращает TStringBuilderWithBuffer<TCHAR, BufferSize>(InPlace, (ArgTypes&&)Args...)
```

<a id="sym-1227324"></a>

## WriteToAnsiString

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 637 · function

```
TStringBuilderWithBuffer<ANSICHAR,BufferSize> WriteToAnsiString(ArgTypes &&...Args)
```

AST · строки 637–640

```
639 Возвращает TStringBuilderWithBuffer<ANSICHAR, BufferSize>(InPlace, (ArgTypes&&)Args...)
```

<a id="sym-1227325"></a>

## WriteToWideString

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 644 · function

```
TStringBuilderWithBuffer<WIDECHAR,BufferSize> WriteToWideString(ArgTypes &&...Args)
```

AST · строки 644–647

```
646 Возвращает TStringBuilderWithBuffer<WIDECHAR, BufferSize>(InPlace, (ArgTypes&&)Args...)
```

<a id="sym-1227326"></a>

## WriteToUtf8String

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 651 · function

```
TStringBuilderWithBuffer<UTF8CHAR,BufferSize> WriteToUtf8String(ArgTypes &&...Args)
```

AST · строки 651–654

```
653 Возвращает TStringBuilderWithBuffer<UTF8CHAR, BufferSize>(InPlace, (ArgTypes&&)Args...)
```

<a id="sym-1227327"></a>

## AppendChars

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 662 · function

```
auto AppendChars(TStringBuilderBase<CharType> & Builder)
```

AST · строки 662–670

```
664 Операция — struct FAppendChar { TStringBuilderBase<CharType>& Builder; inline void Add(CharType Char) { Builder.AppendChar(Char); } }
669 Возвращает FAppendChar{Builder}
```

<a id="sym-1227328"></a>

## AppendChars::FAppendChar::Add

Source/Runtime/Core/Public/Misc/StringBuilder.h, строка 667 · function

```
void AppendChars::FAppendChar::Add(CharType Char)
```

Передаёт управление Builder.AppendChar с аргументами Char. Сам вызов записан как отдельная инструкция.

AST · строки 667–667

```
667 Вызывает Builder.AppendChar(Char)
```

<a id="sym-1227329"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Public/Misc/StringFormatArg.h, строка 40 · prototype

```
FStringFormatArg::FStringFormatArg()
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1227330"></a>

## FStringFormatArg::~FStringFormatArg

Source/Runtime/Core/Public/Misc/StringFormatArg.h, строка 41 · prototype

```
FStringFormatArg::~FStringFormatArg()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1227331"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Public/Misc/StringFormatArg.h, строка 43 · prototype

```
FStringFormatArg::FStringFormatArg(const int32 Value)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200589)

<a id="sym-1227332"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Public/Misc/StringFormatArg.h, строка 44 · prototype

```
FStringFormatArg::FStringFormatArg(const uint32 Value)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200590)

<a id="sym-1227333"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Public/Misc/StringFormatArg.h, строка 45 · prototype

```
FStringFormatArg::FStringFormatArg(const int64 Value)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200591)

<a id="sym-1227334"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Public/Misc/StringFormatArg.h, строка 46 · prototype

```
FStringFormatArg::FStringFormatArg(const uint64 Value)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200592)

<a id="sym-1227335"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Public/Misc/StringFormatArg.h, строка 47 · prototype

```
FStringFormatArg::FStringFormatArg(const float Value)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200593)

<a id="sym-1227336"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Public/Misc/StringFormatArg.h, строка 48 · prototype

```
FStringFormatArg::FStringFormatArg(const double Value)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200594)

<a id="sym-1227337"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Public/Misc/StringFormatArg.h, строка 49 · prototype

```
FStringFormatArg::FStringFormatArg(FString Value)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200595)

<a id="sym-1227338"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Public/Misc/StringFormatArg.h, строка 50 · prototype

```
FStringFormatArg::FStringFormatArg(FStringView Value)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200596)

<a id="sym-1227339"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Public/Misc/StringFormatArg.h, строка 51 · prototype

```
FStringFormatArg::FStringFormatArg(const ANSICHAR * Value)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200597)

<a id="sym-1227340"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Public/Misc/StringFormatArg.h, строка 52 · prototype

```
FStringFormatArg::FStringFormatArg(const WIDECHAR * Value)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200598)

<a id="sym-1227341"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Public/Misc/StringFormatArg.h, строка 53 · prototype

```
FStringFormatArg::FStringFormatArg(const UCS2CHAR * Value)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200599)

<a id="sym-1227342"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Public/Misc/StringFormatArg.h, строка 54 · prototype

```
FStringFormatArg::FStringFormatArg(const UTF8CHAR * Value)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200600)

<a id="sym-1227343"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Public/Misc/StringFormatArg.h, строка 56 · function

```
FStringFormatArg::FStringFormatArg(const FStringFormatArg & Other)
```

AST · строки 56–59

```
58 Записывает в *this значение Other
```

<a id="sym-1227344"></a>

## FStringFormatArg::FStringFormatArg

Source/Runtime/Core/Public/Misc/StringFormatArg.h, строка 60 · function

```
FStringFormatArg::FStringFormatArg(FStringFormatArg && Other)
```

AST · строки 60–63

```
62 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1227345"></a>

## FStringFormatArg::operator =

Source/Runtime/Core/Public/Misc/StringFormatArg.h, строка 65 · prototype

```
FStringFormatArg & FStringFormatArg::operator =(const FStringFormatArg & Other)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200601)

<a id="sym-1227346"></a>

## FStringFormatArg::operator =

Source/Runtime/Core/Public/Misc/StringFormatArg.h, строка 66 · prototype

```
FStringFormatArg & FStringFormatArg::operator =(FStringFormatArg && Other)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200602)

<a id="sym-1227347"></a>

## TStringFormatter::TStringFormatter

Source/Runtime/Core/Public/Misc/StringFormatter.h, строка 17 · prototype

```
TStringFormatter::TStringFormatter()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200620)

<a id="sym-1227348"></a>

## TStringFormatter::Format

Source/Runtime/Core/Public/Misc/StringFormatter.h, строка 25 · function

```
TString<CharType> TStringFormatter::Format(const CharType * InExpression,const TMap<TString<CharType>,FStringFormatArg> & InArgs) const
```

AST · строки 25–34

```
27 Объявляет — auto Result = FormatInternal(InExpression, InArgs, false);
28 Если (ensure(Result.IsValid()))
30   Возвращает MoveTemp(Result.GetValue())
33 Возвращает InExpression
```

<a id="sym-1227349"></a>

## TStringFormatter::Format

Source/Runtime/Core/Public/Misc/StringFormatter.h, строка 42 · function

```
TString<CharType> TStringFormatter::Format(const CharType * InExpression,const TArray<FStringFormatArg> & InArgs) const
```

AST · строки 42–51

```
44 Объявляет — auto Result = FormatInternal(InExpression, InArgs, false);
45 Если (ensure(Result.IsValid()))
47   Возвращает MoveTemp(Result.GetValue())
50 Возвращает InExpression
```

<a id="sym-1227350"></a>

## TStringFormatter::FormatStrict

Source/Runtime/Core/Public/Misc/StringFormatter.h, строка 59 · function

```
TValueOrError<TString<CharType>,FExpressionError> TStringFormatter::FormatStrict(const CharType * InExpression,const TMap<TString<CharType>,FStringFormatArg> & InArgs) const
```

Возвращает результат FormatInternal с аргументами InExpression, InArgs, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает FormatInternal(InExpression, InArgs, true)
```

<a id="sym-1227351"></a>

## TStringFormatter::FormatStrict

Source/Runtime/Core/Public/Misc/StringFormatter.h, строка 70 · function

```
TValueOrError<TString<CharType>,FExpressionError> TStringFormatter::FormatStrict(const CharType * InExpression,const TArray<FStringFormatArg> & InArgs) const
```

Возвращает результат FormatInternal с аргументами InExpression, InArgs, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FormatInternal(InExpression, InArgs, true)
```

<a id="sym-1227352"></a>

## TStringFormatter::FormatInternal

Source/Runtime/Core/Public/Misc/StringFormatter.h, строка 78 · prototype

```
TValueOrError<TString<CharType>,FExpressionError> TStringFormatter::FormatInternal(const CharType * InExpression,const TMap<TString<CharType>,FStringFormatArg> & InArgs,bool bStrict) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200633)

Комментарий исходника

```
Internal formatting logic
```

<a id="sym-1227353"></a>

## TStringFormatter::FormatInternal

Source/Runtime/Core/Public/Misc/StringFormatter.h, строка 79 · prototype

```
TValueOrError<TString<CharType>,FExpressionError> TStringFormatter::FormatInternal(const CharType * InExpression,const TArray<FStringFormatArg> & InArgs,bool bStrict) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200634)

<a id="sym-1227354"></a>

## FStringOutputDevice::FStringOutputDevice

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 23 · function

```
FStringOutputDevice::FStringOutputDevice(const TCHAR * Prefix=TEXT (""))
```

AST · строки 23–27

```
24 Инициализирует — : FString(Prefix)
26 Записывает в bAutoEmitLineTerminator значение false
```

<a id="sym-1227355"></a>

## FStringOutputDevice::Serialize

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 29 · function

```
void FStringOutputDevice::Serialize(const TCHAR * InData,ELogVerbosity::Type Verbosity,const FName & Category)
```

AST · строки 29–36

```
31 Вызывает FString::operator+=((TCHAR*)InData)
32 Если (bAutoEmitLineTerminator)
34   Обновляет *this операцией += с LINE_TERMINATOR
```

<a id="sym-1227356"></a>

## FStringOutputDevice::FStringOutputDevice

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 38 · prototype

```
FStringOutputDevice::FStringOutputDevice(FStringOutputDevice &&)
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1227357"></a>

## FStringOutputDevice::FStringOutputDevice

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 39 · prototype

```
FStringOutputDevice::FStringOutputDevice(const FStringOutputDevice &)
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1227358"></a>

## FStringOutputDevice::operator =

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 40 · prototype

```
FStringOutputDevice & FStringOutputDevice::operator =(FStringOutputDevice &&)
```

Явное объявление · строки 40–40

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1227359"></a>

## FStringOutputDevice::operator =

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 41 · prototype

```
FStringOutputDevice & FStringOutputDevice::operator =(const FStringOutputDevice &)
```

Явное объявление · строки 41–41

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1227360"></a>

## FStringOutputDevice::operator +=

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 44 · function

```
FString & FStringOutputDevice::operator +=(const FString & Other)
```

Границы Ctags · строки 44–47

```
46 Возвращает FString::operator+=(Other)
```

<a id="sym-1227361"></a>

## FStringOutputDevice::UEOpEquals

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 49 · function

```
UE_REWRITE bool FStringOutputDevice::UEOpEquals(const FString & Rhs) const
```

Возвращает результат FString::UEOpEquals с аргументами Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает FString::UEOpEquals(Rhs)
```

<a id="sym-1227362"></a>

## FStringOutputDevice::UEOpLessThan

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 54 · function

```
UE_REWRITE bool FStringOutputDevice::UEOpLessThan(const FString & Rhs) const
```

Возвращает результат FString::UEOpLessThan с аргументами Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает FString::UEOpLessThan(Rhs)
```

<a id="sym-1227363"></a>

## FStringOutputDevice::UEOpGreaterThan

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 59 · function

```
UE_REWRITE bool FStringOutputDevice::UEOpGreaterThan(const FString & Rhs) const
```

Возвращает результат Rhs.UEOpLessThan с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает Rhs.UEOpLessThan(*this)
```

<a id="sym-1227364"></a>

## FStringOutputDeviceCountLines::FStringOutputDeviceCountLines

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 79 · function

```
FStringOutputDeviceCountLines::FStringOutputDeviceCountLines(const TCHAR * Prefix=TEXT (""))
```

AST · строки 79–82

```
80 Инициализирует — : Super(Prefix)
81 Пустое тело функции.
```

<a id="sym-1227365"></a>

## FStringOutputDeviceCountLines::Serialize

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 84 · function

```
void FStringOutputDeviceCountLines::Serialize(const TCHAR * InData,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 84–103

```
86 Вызывает Super::Serialize(InData, Verbosity, Category)
87 Объявляет — int32 TermLength = FCString::Strlen(LINE_TERMINATOR);
88 Цикл — for (;;)
90   Записывает в InData значение FCString::Strstr(InData, LINE_TERMINATOR)
91   Если (!InData)
93     Выходит из ближайшего цикла или switch — break;
95   Операция — LineCount++
96   Обновляет InData операцией += с TermLength
99 Если (bAutoEmitLineTerminator)
101   Операция — LineCount++
```

<a id="sym-1227366"></a>

## FStringOutputDeviceCountLines::operator +=

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 108 · function

```
FStringOutputDeviceCountLines & FStringOutputDeviceCountLines::operator +=(const FStringOutputDeviceCountLines & Other)
```

Границы Ctags · строки 108–115

```
110 Вызывает FString::operator+=(static_cast<const FString&>(Other))
112 Обновляет LineCount операцией += с Other.GetLineCount()
114 Возвращает *this
```

<a id="sym-1227367"></a>

## FStringOutputDeviceCountLines::operator +=

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 121 · function

```
FString & FStringOutputDeviceCountLines::operator +=(const FString & Other)
```

Границы Ctags · строки 121–126

```
123 Вызывает Log(Other)
125 Возвращает *this
```

<a id="sym-1227368"></a>

## FStringOutputDeviceCountLines::GetLineCount

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 128 · function

```
int32 FStringOutputDeviceCountLines::GetLineCount() const
```

AST · строки 128–131

```
130 Возвращает LineCount
```

<a id="sym-1227369"></a>

## FStringOutputDeviceCountLines::FStringOutputDeviceCountLines

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 133 · prototype

```
FStringOutputDeviceCountLines::FStringOutputDeviceCountLines(const FStringOutputDeviceCountLines &)
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1227370"></a>

## FStringOutputDeviceCountLines::operator =

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 134 · prototype

```
FStringOutputDeviceCountLines & FStringOutputDeviceCountLines::operator =(const FStringOutputDeviceCountLines &)
```

Явное объявление · строки 134–134

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1227371"></a>

## FStringOutputDeviceCountLines::FStringOutputDeviceCountLines

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 136 · function

```
FStringOutputDeviceCountLines::FStringOutputDeviceCountLines(FStringOutputDeviceCountLines && Other)
```

AST · строки 136–141

```
137 Инициализирует — : Super ((Super&&)Other) , LineCount(Other.LineCount)
140 Записывает в Other.LineCount значение 0
```

<a id="sym-1227372"></a>

## FStringOutputDeviceCountLines::operator =

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 143 · function

```
FStringOutputDeviceCountLines & FStringOutputDeviceCountLines::operator =(FStringOutputDeviceCountLines && Other)
```

Границы Ctags · строки 143–153

```
145 Если (this != &Other)
147   Операция — (Super&)*this = (Super&&)Other
148   Записывает в LineCount значение Other.LineCount
150   Записывает в Other.LineCount значение 0
152 Возвращает *this
```

<a id="sym-1227373"></a>

## TLogCategoryOutputDevice::TLogCategoryOutputDevice

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 172 · function

```
TLogCategoryOutputDevice::TLogCategoryOutputDevice(LogCategoryTypes &...InLogCategories UE_LIFETIMEBOUND)
```

AST · строки 172–176

```
173 Инициализирует — : LogCategories(&InLogCategories...)
175 Записывает в bAutoEmitLineTerminator значение true
```

<a id="sym-1227374"></a>

## TLogCategoryOutputDevice::Serialize

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 178 · function

```
void TLogCategoryOutputDevice::Serialize(const TCHAR * InData,ELogVerbosity::Type Verbosity,const FName & Category)
```

AST · строки 178–192

```
180 Объявляет — bool bFoundMatchingCategory = false;
181 Вызывает VisitTupleElements( [&bFoundMatchingCategory, &Category](auto& Elem) { bFoundMatchingCategory = bFoundMatchingCategory || (Category == Elem->GetCategoryName()); }, LogCategories)
188 Если (bFoundMatchingCategory)
190   Вызывает FStringOutputDevice::Serialize(InData, Verbosity, Category)
```

<a id="sym-1227375"></a>

## TLogCategoryOutputDevice::Serialize::__anone5aa7e070302

Source/Runtime/Core/Public/Misc/StringOutputDevice.h, строка 183 · function

```
TLogCategoryOutputDevice::Serialize::__anone5aa7e070302(auto& Elem)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — [&bFoundMatchingCategory, &Category]
184 Записывает в bFoundMatchingCategory значение bFoundMatchingCategory || (Category == Elem->GetCategoryName())
```

<a id="sym-1227376"></a>

## StringUtility::UnescapeURI

Source/Runtime/Core/Public/Misc/StringUtility.h, строка 17 · prototype

```
FString StringUtility::UnescapeURI(const FString & URLString)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200643)

Комментарий исходника

```
Unescapes a URI

@param URLString an escaped string (e.g. File%20Name)

@return un-escaped string (e.g. "File Name")
```

<a id="sym-1227377"></a>

## FStructBuilder::FStructBuilder

Source/Runtime/Core/Public/Misc/StructBuilder.h, строка 16 · function

```
FStructBuilder::FStructBuilder()
```

AST · строки 16–20

```
17 Инициализирует — : EndOfLastMember(0) , Alignment (0)
19 Пустое тело функции.
```

<a id="sym-1227378"></a>

## FStructBuilder::AddMember

Source/Runtime/Core/Public/Misc/StructBuilder.h, строка 30 · function

```
int32 FStructBuilder::AddMember(int32 MemberSize,int32 MemberAlignment)
```

AST · строки 30–36

```
32 Объявляет — int32 Result = Align(EndOfLastMember, MemberAlignment);
33 Записывает в EndOfLastMember значение Result + MemberSize
34 Записывает в Alignment значение FMath::Max(Alignment, MemberAlignment)
35 Возвращает Result
```

<a id="sym-1227379"></a>

## FStructBuilder::GetSize

Source/Runtime/Core/Public/Misc/StructBuilder.h, строка 43 · function

```
int32 FStructBuilder::GetSize() const
```

Возвращает результат Align с аргументами EndOfLastMember, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает Align(EndOfLastMember, Alignment)
```

<a id="sym-1227380"></a>

## FStructBuilder::GetAlignment

Source/Runtime/Core/Public/Misc/StructBuilder.h, строка 53 · function

```
int32 FStructBuilder::GetAlignment() const
```

AST · строки 53–56

```
55 Возвращает Alignment
```

<a id="sym-1227381"></a>

## operator <<

Source/Runtime/Core/Public/Misc/TVariant.h, строка 31 · function

```
FArchive & operator <<(FArchive & Ar,FEmptyVariantState &)
```

Границы Ctags · строки 31–34

```
33 Возвращает Ar
```

<a id="sym-1227382"></a>

## TVariant::TVariant

Source/Runtime/Core/Public/Misc/TVariant.h, строка 54 · function

```
TVariant::TVariant()
```

AST · строки 54–59

```
56 Операция — static_assert(std::is_constructible_v<T>, "To default-initialize a TVariant, the first type in the parameter pack must be default constructible. Use FEmptyVariantState as the first type if none of the other types can be listed first.");
57 Операция — ::new((void*)&UE::Core::Private::CastToStorage(*this).Storage) T()
58 Записывает в TypeIndex значение 0
```

<a id="sym-1227383"></a>

## TVariant::TVariant

Source/Runtime/Core/Public/Misc/TVariant.h, строка 67 · function

```
TVariant::TVariant(TInPlaceType<U> &&,ArgTypes &&...Args)
```

AST · строки 67–74

```
69 Объявляет — constexpr SIZE_T Index = UE::Core::Private::TParameterPackTypeIndex<U, T, Ts...>::Value;
70 Операция — static_assert(Index != (SIZE_T)-1, "The TVariant is not declared to hold the type being constructed");
72 Операция — ::new((void*)&UE::Core::Private::CastToStorage(*this).Storage) U(Forward<ArgTypes>(Args)...)
73 Записывает в TypeIndex значение (uint8)Index
```

<a id="sym-1227384"></a>

## TVariant::TVariant

Source/Runtime/Core/Public/Misc/TVariant.h, строка 77 · function

```
TVariant::TVariant(const TVariant & Other)
```

AST · строки 77–81

```
79 Записывает в TypeIndex значение Other.TypeIndex
80 Вызывает UE::Core::Private::TCopyConstructorLookup<T, Ts...>::Construct(TypeIndex, &UE::Core::Private::CastToStorage(*this).Storage, &UE::Core::Private::CastToStorage(Other).Storage)
```

<a id="sym-1227385"></a>

## TVariant::TVariant

Source/Runtime/Core/Public/Misc/TVariant.h, строка 84 · function

```
TVariant::TVariant(TVariant && Other)
```

AST · строки 84–88

```
86 Записывает в TypeIndex значение Other.TypeIndex
87 Вызывает UE::Core::Private::TMoveConstructorLookup<T, Ts...>::Construct(TypeIndex, &UE::Core::Private::CastToStorage(*this).Storage, &UE::Core::Private::CastToStorage(Other).Storage)
```

<a id="sym-1227386"></a>

## TVariant::operator =

Source/Runtime/Core/Public/Misc/TVariant.h, строка 91 · function

```
TVariant & TVariant::operator =(const TVariant & Other)
```

Границы Ctags · строки 91–99

```
93 Если (&Other != this)
95   Объявляет — TVariant Temp = Other;
96   Вызывает Swap(Temp, *this)
98 Возвращает *this
```

<a id="sym-1227387"></a>

## TVariant::operator =

Source/Runtime/Core/Public/Misc/TVariant.h, строка 102 · function

```
TVariant & TVariant::operator =(TVariant && Other)
```

Границы Ctags · строки 102–110

```
104 Если (&Other != this)
106   Объявляет — TVariant Temp = MoveTemp(Other);
107   Вызывает Swap(Temp, *this)
109 Возвращает *this
```

<a id="sym-1227388"></a>

## TVariant::~TVariant

Source/Runtime/Core/Public/Misc/TVariant.h, строка 113 · function

```
TVariant::~TVariant()
```

AST · строки 113–117

```
116 Вызывает UE::Core::Private::TDestructorLookup<T, Ts...>::Destruct(TypeIndex, &UE::Core::Private::CastToStorage(*this).Storage)
```

<a id="sym-1227389"></a>

## TVariant::~TVariant

Source/Runtime/Core/Public/Misc/TVariant.h, строка 118 · prototype

```
TVariant::~TVariant()
```

[Разбор связанной реализации](symbols-1228.md#sym-1227388)

<a id="sym-1227390"></a>

## TVariant::IsType

Source/Runtime/Core/Public/Misc/TVariant.h, строка 124 · function

```
bool TVariant::IsType() const
```

AST · строки 124–128

```
126 Операция — static_assert(UE::Core::Private::TParameterPackTypeIndex<U, T, Ts...>::Value != (SIZE_T)-1, "The TVariant is not declared to hold the type passed to IsType<>");
127 Возвращает UE::Core::Private::TIsType<U, T, Ts...>::IsSame(TypeIndex)
```

<a id="sym-1227391"></a>

## TVariant::Get

Source/Runtime/Core/Public/Misc/TVariant.h, строка 132 · function

```
U & TVariant::Get()
```

Границы Ctags · строки 132–141

```
134 Объявляет — constexpr SIZE_T Index = UE::Core::Private::TParameterPackTypeIndex<U, T, Ts...>::Value;
135 Операция — static_assert(Index != (SIZE_T)-1, "The TVariant is not declared to hold the type passed to Get<>");
137 Вызывает check(Index == TypeIndex)
140 Возвращает *reinterpret_cast<U*>(reinterpret_cast<void*>(&UE::Core::Private::CastToStorage(*this).Storage))
```

<a id="sym-1227392"></a>

## TVariant::Get

Source/Runtime/Core/Public/Misc/TVariant.h, строка 145 · function

```
const U & TVariant::Get() const
```

Границы Ctags · строки 145–149

```
148 Возвращает const_cast<TVariant*>(this)->template Get<U>()
```

<a id="sym-1227393"></a>

## TVariant::Get

Source/Runtime/Core/Public/Misc/TVariant.h, строка 153 · function

```
const U & TVariant::Get(const TIdentity_T<U> & DefaultValue UE_LIFETIMEBOUND) const
```

Границы Ctags · строки 153–156

```
155 Возвращает IsType<U>() ? Get<U>() : DefaultValue
```

<a id="sym-1227394"></a>

## TVariant::TryGet

Source/Runtime/Core/Public/Misc/TVariant.h, строка 160 · function

```
U * TVariant::TryGet()
```

Границы Ctags · строки 160–167

```
162 Объявляет — constexpr SIZE_T Index = UE::Core::Private::TParameterPackTypeIndex<U, T, Ts...>::Value;
163 Операция — static_assert(Index != (SIZE_T)-1, "The TVariant is not declared to hold the type passed to TryGet<>");
166 Возвращает Index == (SIZE_T)TypeIndex ? reinterpret_cast<U*>(reinterpret_cast<void*>(&UE::Core::Private::CastToStorage(*this).Storage)) : nullptr
```

<a id="sym-1227395"></a>

## TVariant::TryGet

Source/Runtime/Core/Public/Misc/TVariant.h, строка 171 · function

```
const U * TVariant::TryGet() const
```

Границы Ctags · строки 171–175

```
174 Возвращает const_cast<TVariant*>(this)->template TryGet<U>()
```

<a id="sym-1227396"></a>

## TVariant::Set

Source/Runtime/Core/Public/Misc/TVariant.h, строка 179 · function

```
void TVariant::Set(typename TIdentity<U>::Type && Value)
```

AST · строки 179–182

```
181 Вызывает Emplace<U>(MoveTemp(Value))
```

<a id="sym-1227397"></a>

## TVariant::Set

Source/Runtime/Core/Public/Misc/TVariant.h, строка 186 · function

```
void TVariant::Set(const typename TIdentity<U>::Type & Value)
```

AST · строки 186–189

```
188 Вызывает Emplace<U>(Value)
```

<a id="sym-1227398"></a>

## TVariant::Emplace

Source/Runtime/Core/Public/Misc/TVariant.h, строка 197 · function

```
void TVariant::Emplace(ArgTypes &&...Args)
```

AST · строки 197–205

```
199 Объявляет — constexpr SIZE_T Index = UE::Core::Private::TParameterPackTypeIndex<U, T, Ts...>::Value;
200 Операция — static_assert(Index != (SIZE_T)-1, "The TVariant is not declared to hold the type passed to Emplace<>");
202 Вызывает UE::Core::Private::TDestructorLookup<T, Ts...>::Destruct(TypeIndex, &UE::Core::Private::CastToStorage(*this).Storage)
203 Операция — ::new((void*)&UE::Core::Private::CastToStorage(*this).Storage) U(Forward<ArgTypes>(Args)...)
204 Записывает в TypeIndex значение (uint8)Index
```

<a id="sym-1227399"></a>

## TVariant::IndexOfType

Source/Runtime/Core/Public/Misc/TVariant.h, строка 209 · function

```
SIZE_T TVariant::IndexOfType()
```

AST · строки 209–214

```
211 Объявляет — constexpr SIZE_T Index = UE::Core::Private::TParameterPackTypeIndex<U, T, Ts...>::Value;
212 Операция — static_assert(Index != (SIZE_T)-1, "The TVariant is not declared to hold the type passed to IndexOfType<>");
213 Возвращает Index
```

<a id="sym-1227400"></a>

## TVariant::GetIndex

Source/Runtime/Core/Public/Misc/TVariant.h, строка 217 · function

```
SIZE_T TVariant::GetIndex() const
```

AST · строки 217–220

```
219 Возвращает (SIZE_T)TypeIndex
```

<a id="sym-1227401"></a>

## TVariant::TVariant

Source/Runtime/Core/Public/Misc/TVariant.h, строка 235 · function

```
TVariant::TVariant(UE::Core::Private::TUninitializedType<U> &&)
```

AST · строки 235–240

```
237 Объявляет — constexpr SIZE_T Index = UE::Core::Private::TParameterPackTypeIndex<U, T, Ts...>::Value;
238 Операция — static_assert(Index != (SIZE_T)-1, "The TVariant is not declared to store the specified type");
239 Записывает в TypeIndex значение (uint8)Index
```

<a id="sym-1227402"></a>

## Visit

Source/Runtime/Core/Public/Misc/TVariant.h, строка 253 · function

```
decltype(auto) Visit(Func && Callable,Variants &&...Args)
```

AST · строки 253–264

```
255 Объявляет — constexpr SIZE_T NumPermutations = (1 * ... * (TVariantSize_V<std::decay_t<Variants>>));
257 Возвращает UE::Core::Private::VisitImpl( UE::Core::Private::EncodeIndices(Args...), Forward<Func>(Callable), TMakeIntegerSequence<SIZE_T, NumPermutations>{}, TMakeIntegerSequence<SIZE_T, sizeof...(Variants)>{}, Forward<Variants>(Args)... )
```

<a id="sym-1227403"></a>

## operator <<

Source/Runtime/Core/Public/Misc/TVariant.h, строка 274 · function

```
FArchive & operator <<(typename UE::Core::Private::TAlwaysFArchive<TVariant<Ts...>>::Type & Ar,TVariant<Ts...> & Variant)
```

Границы Ctags · строки 274–294

```
276 Если (Ar.IsLoading())
278   Объявляет — uint8 Index;
279   Операция — Ar << Index
280   Вызывает check(Index < sizeof...(Ts))
282   Вызывает UE::Core::Private::TVariantLoadFromArchiveLookup<Ts...>::Load((SIZE_T)Index, Ar, Variant)
284 Иначе
286   Объявляет — uint8 Index = (uint8)Variant.GetIndex();
287   Операция — Ar << Index
288   Вызывает Visit([&Ar](auto& StoredValue) { Ar << StoredValue; }, Variant)
293 Возвращает Ar
```

<a id="sym-1227404"></a>

## operator <<::__anon62317e180102

Source/Runtime/Core/Public/Misc/TVariant.h, строка 289 · function

```
operator <<::__anon62317e180102(auto& StoredValue)
```

Лямбда AST · строки 289–291

```
288 Захват лямбды — [&Ar]
290 Операция — Ar << StoredValue
```

<a id="sym-1227405"></a>

## UE::Core::Private::TVariantStorage::MaxOf

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 92 · function

```
SIZE_T UE::Core::Private::TVariantStorage::MaxOf(const SIZE_T Sizes[])
```

AST · строки 92–103

```
94 Объявляет — SIZE_T MaxSize = 0;
95 Цикл — for (SIZE_T Itr = 0; Itr < sizeof...(Ts); ++Itr)
97   Если (Sizes[Itr] > MaxSize)
99     Записывает в MaxSize значение Sizes[Itr]
102 Возвращает MaxSize
```

<a id="sym-1227406"></a>

## UE::Core::Private::TVariantStorage::MaxSizeof

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 104 · function

```
SIZE_T UE::Core::Private::TVariantStorage::MaxSizeof()
```

AST · строки 104–108

```
106 Объявляет — constexpr SIZE_T Sizes[] = { sizeof(Ts)... };
107 Возвращает MaxOf(Sizes)
```

<a id="sym-1227407"></a>

## UE::Core::Private::TVariantStorage::MaxAlignof

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 109 · function

```
SIZE_T UE::Core::Private::TVariantStorage::MaxAlignof()
```

AST · строки 109–113

```
111 Объявляет — constexpr SIZE_T Sizes[] = { alignof(Ts)... };
112 Возвращает MaxOf(Sizes)
```

<a id="sym-1227408"></a>

## UE::Core::Private::TVariantStorage::GetValueAsIndexedType

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 122 · function

```
auto & UE::Core::Private::TVariantStorage::GetValueAsIndexedType()
```

Границы Ctags · строки 122–126

```
124 Операция — using ReturnType = typename TNthTypeFromParameterPack<N, Ts...>::Type;
125 Возвращает *reinterpret_cast<ReturnType*>(&Storage)
```

<a id="sym-1227409"></a>

## UE::Core::Private::TVariantStorage::GetValueAsIndexedType

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 130 · function

```
auto && UE::Core::Private::TVariantStorage::GetValueAsIndexedType()
```

Границы Ctags · строки 130–134

```
132 Операция — using ReturnType = typename TNthTypeFromParameterPack<N, Ts...>::Type;
133 Возвращает (ReturnType&&)GetValueAsIndexedType<N>()
```

<a id="sym-1227410"></a>

## UE::Core::Private::TVariantStorage::GetValueAsIndexedType

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 138 · function

```
const auto & UE::Core::Private::TVariantStorage::GetValueAsIndexedType() const
```

Границы Ctags · строки 138–142

```
141 Возвращает const_cast<TVariantStorage*>(this)->template GetValueAsIndexedType<N>()
```

<a id="sym-1227411"></a>

## UE::Core::Private::TDestructorCaller::Destruct

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 179 · function

```
void UE::Core::Private::TDestructorCaller::Destruct(void * Storage)
```

AST · строки 179–182

```
181 Вызывает DestructItem(static_cast<T*>(Storage))
```

<a id="sym-1227412"></a>

## UE::Core::Private::TDestructorLookup::Destruct

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 190 · function

```
void UE::Core::Private::TDestructorLookup::Destruct(SIZE_T TypeIndex,void * Value)
```

AST · строки 190–195

```
192 Объявляет — static constexpr void(*Destructors[])(void*) = { &TDestructorCaller<Ts>::Destruct... };
193 Вызывает check(TypeIndex < UE_ARRAY_COUNT(Destructors))
194 Вызывает Destructors[TypeIndex](Value)
```

<a id="sym-1227413"></a>

## UE::Core::Private::TCopyConstructorCaller::Construct

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 203 · function

```
void UE::Core::Private::TCopyConstructorCaller::Construct(void * Storage,const void * Value)
```

AST · строки 203–206

```
205 Операция — ::new(Storage) T(*static_cast<const T*>(Value))
```

<a id="sym-1227414"></a>

## UE::Core::Private::TCopyConstructorLookup::Construct

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 214 · function

```
void UE::Core::Private::TCopyConstructorLookup::Construct(SIZE_T TypeIndex,void * Storage,const void * Value)
```

AST · строки 214–219

```
216 Объявляет — static constexpr void(*CopyConstructors[])(void*, const void*) = { &TCopyConstructorCaller<Ts>::Construct... };
217 Вызывает check(TypeIndex < UE_ARRAY_COUNT(CopyConstructors))
218 Вызывает CopyConstructors[TypeIndex](Storage, Value)
```

<a id="sym-1227415"></a>

## UE::Core::Private::TMoveConstructorCaller::Construct

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 228 · function

```
void UE::Core::Private::TMoveConstructorCaller::Construct(void * Storage,void * Value)
```

AST · строки 228–231

```
230 Операция — ::new(Storage) T(MoveTemp(*static_cast<T*>(Value)))
```

<a id="sym-1227416"></a>

## UE::Core::Private::TMoveConstructorLookup::Construct

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 239 · function

```
void UE::Core::Private::TMoveConstructorLookup::Construct(SIZE_T TypeIndex,void * Target,void * Source)
```

AST · строки 239–244

```
241 Объявляет — static constexpr void(*MoveConstructors[])(void*, void*) = { &TMoveConstructorCaller<Ts>::Construct... };
242 Вызывает check(TypeIndex < UE_ARRAY_COUNT(MoveConstructors))
243 Вызывает MoveConstructors[TypeIndex](Target, Source)
```

<a id="sym-1227417"></a>

## UE::Core::Private::TVariantLoadFromArchiveCaller::Load

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 252 · function

```
void UE::Core::Private::TVariantLoadFromArchiveCaller::Load(FArchive & Ar,VariantType & OutVariant)
```

AST · строки 252–256

```
254 Вызывает OutVariant.template Emplace<T>()
255 Операция — Ar << OutVariant.template Get<T>()
```

<a id="sym-1227418"></a>

## UE::Core::Private::TVariantLoadFromArchiveLookup::Load

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 268 · function

```
void UE::Core::Private::TVariantLoadFromArchiveLookup::Load(SIZE_T TypeIndex,FArchive & Ar,VariantType & OutVariant)
```

AST · строки 268–273

```
270 Объявляет — static constexpr void(*Loaders[])(FArchive&, VariantType&) = { &TVariantLoadFromArchiveCaller<Ts, VariantType>::Load... };
271 Вызывает check(TypeIndex < UE_ARRAY_COUNT(Loaders))
272 Вызывает Loaders[TypeIndex](Ar, OutVariant)
```

<a id="sym-1227419"></a>

## UE::Core::Private::TIsType::IsSame

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 281 · function

```
bool UE::Core::Private::TIsType::IsSame(SIZE_T TypeIndex)
```

AST · строки 281–286

```
283 Объявляет — static constexpr bool bIsSameType[] = { std::is_same_v<Ts, LookupType>... };
284 Вызывает check(TypeIndex < UE_ARRAY_COUNT(bIsSameType))
285 Возвращает bIsSameType[TypeIndex]
```

<a id="sym-1227420"></a>

## UE::Core::Private::EncodeIndices

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 291 · function

```
SIZE_T UE::Core::Private::EncodeIndices(const T & Variant)
```

Возвращает результат Variant.GetIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает Variant.GetIndex()
```

<a id="sym-1227421"></a>

## UE::Core::Private::EncodeIndices

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 297 · function

```
SIZE_T UE::Core::Private::EncodeIndices(const Variant0 & First,const Variants &...Rest)
```

AST · строки 297–300

```
299 Возвращает First.GetIndex() + TVariantSize_V<Variant0> * EncodeIndices(Rest...)
```

<a id="sym-1227422"></a>

## UE::Core::Private::DecodeIndex

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 303 · function

```
SIZE_T UE::Core::Private::DecodeIndex(SIZE_T EncodedIndex,SIZE_T VariantIndex,const SIZE_T * VariantSizes)
```

AST · строки 303–312

```
305 Цикл с условием — while (VariantIndex)
307   Обновляет EncodedIndex операцией /= с *VariantSizes
308   Операция — --VariantIndex
309   Операция — ++VariantSizes
311 Возвращает EncodedIndex % *VariantSizes
```

<a id="sym-1227423"></a>

## UE::Core::Private::CastToStorage

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 316 · function

```
UE_FORCEINLINE_HINT TVariantStorage<Ts...> & UE::Core::Private::CastToStorage(TVariant<Ts...> & Variant)
```

Границы Ctags · строки 316–319

```
318 Возвращает *(TVariantStorage<Ts...>*)(&Variant)
```

<a id="sym-1227424"></a>

## UE::Core::Private::CastToStorage

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 322 · function

```
UE_FORCEINLINE_HINT TVariantStorage<Ts...> && UE::Core::Private::CastToStorage(TVariant<Ts...> && Variant)
```

Границы Ctags · строки 322–325

```
324 Возвращает (TVariantStorage<Ts...>&&)(*(TVariantStorage<Ts...>*)(&Variant))
```

<a id="sym-1227425"></a>

## UE::Core::Private::CastToStorage

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 328 · function

```
UE_FORCEINLINE_HINT const TVariantStorage<Ts...> & UE::Core::Private::CastToStorage(const TVariant<Ts...> & Variant)
```

Границы Ctags · строки 328–331

```
330 Возвращает *(const TVariantStorage<Ts...>*)(&Variant)
```

<a id="sym-1227426"></a>

## UE::Core::Private::VisitApplyEncoded

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 335 · function

```
decltype(auto) UE::Core::Private::VisitApplyEncoded(Func && Callable,Variants &&...Args)
```

AST · строки 335–339

```
337 Объявляет — constexpr SIZE_T VariantSizes[] = { TVariantSize_V<std::decay_t<Variants>>... };
338 Возвращает Callable(CastToStorage(Forward<Variants>(Args)).template GetValueAsIndexedType<DecodeIndex(EncodedIndex, VariantIndices, VariantSizes)>()...)
```

<a id="sym-1227427"></a>

## UE::Core::Private::VisitImpl

Source/Runtime/Core/Public/Misc/TVariantMeta.h, строка 358 · function

```
decltype(auto) UE::Core::Private::VisitImpl(SIZE_T EncodedIndex,Func && Callable,TIntegerSequence<SIZE_T,EncodedIndices...> &&,TIntegerSequence<SIZE_T,VariantIndices...> && VariantIndicesSeq,Variants &&...Args)
```

AST · строки 358–365

```
360 Операция — using ReturnType = decltype(VisitApplyEncoded<0, VariantIndices...>(Forward<Func>(Callable), Forward<Variants>(Args)...));
361 Операция — using InvokeFn = ReturnType(*)(Func&&, Variants&&...);
362 Операция — using WrapperType = TWrapper<InvokeFn, VariantIndices...>;
363 Объявляет — static constexpr InvokeFn Invokers[] = { WrapperType::template FuncPtr<EncodedIndices>... };
364 Возвращает Invokers[EncodedIndex](Forward<Func>(Callable), Forward<Variants>(Args)...)
```

<a id="sym-1227428"></a>

## TTextFilter::DECLARE_DELEGATE_TwoParams

Source/Runtime/Core/Public/Misc/TextFilter.h, строка 25 · prototype

```
TTextFilter::DECLARE_DELEGATE_TwoParams(FItemToStringArray,ItemType,OUT TArray<FString> &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FItemToStringArray,ItemType,OUT TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1227429"></a>

## TTextFilter::DECLARE_DELEGATE_RetVal_FiveParams

Source/Runtime/Core/Public/Misc/TextFilter.h, строка 28 · prototype

```
TTextFilter::DECLARE_DELEGATE_RetVal_FiveParams(bool,FItemTestComplexExpression,ItemType,const FName &,const FTextFilterString &,ETextFilterComparisonOperation,ETextFilterTextComparisonMode)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FItemTestComplexExpression,ItemType,const FName &,const FTextFilterString &,ETextFilterComparisonOperation,ETextFilterTextComparisonMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:90  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-1227430"></a>

## TTextFilter::TTextFilter

Source/Runtime/Core/Public/Misc/TextFilter.h, строка 35 · function

```
TTextFilter::TTextFilter(FItemToStringArray InTransformDelegate)
```

AST · строки 35–40

```
36 Инициализирует — : TextFilterExpressionContext( InTransformDelegate, FItemTestComplexExpression() ) , TextFilterExpressionEvaluator( ETextFilterExpressionEvaluatorMode::BasicString )
39 Вызывает check( InTransformDelegate.IsBound() )
```

<a id="sym-1227431"></a>

## TTextFilter::TTextFilter

Source/Runtime/Core/Public/Misc/TextFilter.h, строка 42 · function

```
TTextFilter::TTextFilter(FItemToStringArray InTransformDelegate,FItemTestComplexExpression InTestComplexExpressionDelegate)
```

AST · строки 42–48

```
43 Инициализирует — : TextFilterExpressionContext( InTransformDelegate, InTestComplexExpressionDelegate ) , TextFilterExpressionEvaluator( ETextFilterExpressionEvaluatorMode::Complex )
46 Вызывает check( InTransformDelegate.IsBound() )
47 Вызывает check( InTestComplexExpressionDelegate.IsBound() )
```

<a id="sym-1227432"></a>

## TTextFilter::DECLARE_DERIVED_EVENT

Source/Runtime/Core/Public/Misc/TextFilter.h, строка 50 · prototype

```
TTextFilter::DECLARE_DERIVED_EVENT(TTextFilter,IFilter<ItemType>::FChangedEvent,FChangedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1227433"></a>

## TTextFilter::OnChanged

Source/Runtime/Core/Public/Misc/TextFilter.h, строка 51 · function

```
FChangedEvent & TTextFilter::OnChanged()
```

Границы Ctags · строки 51–51

```
51 Возвращает ChangedEvent
```

<a id="sym-1227434"></a>

## TTextFilter::PassesFilter

Source/Runtime/Core/Public/Misc/TextFilter.h, строка 59 · function

```
bool TTextFilter::PassesFilter(ItemType InItem) const
```

AST · строки 59–70

```
61 Если (TextFilterExpressionEvaluator.GetFilterType() == ETextFilterExpressionType::Empty)
63   Возвращает true
66 Вызывает TextFilterExpressionContext.SetItem(&InItem)
67 Объявляет — const bool bResult = TextFilterExpressionEvaluator.TestTextFilter(TextFilterExpressionContext);
68 Вызывает TextFilterExpressionContext.ClearItem()
69 Возвращает bResult
```

<a id="sym-1227435"></a>

## TTextFilter::GetRawFilterText

Source/Runtime/Core/Public/Misc/TextFilter.h, строка 73 · function

```
FText TTextFilter::GetRawFilterText() const
```

Возвращает результат TextFilterExpressionEvaluator.GetFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает TextFilterExpressionEvaluator.GetFilterText()
```

<a id="sym-1227436"></a>

## TTextFilter::SetRawFilterText

Source/Runtime/Core/Public/Misc/TextFilter.h, строка 79 · function

```
void TTextFilter::SetRawFilterText(const FText & InFilterText)
```

AST · строки 79–85

```
81 Если (TextFilterExpressionEvaluator.SetFilterText(InFilterText))
83   Вызывает ChangedEvent.Broadcast()
```

<a id="sym-1227437"></a>

## TTextFilter::GetFilterErrorText

Source/Runtime/Core/Public/Misc/TextFilter.h, строка 88 · function

```
FText TTextFilter::GetFilterErrorText() const
```

Возвращает результат TextFilterExpressionEvaluator.GetFilterErrorText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает TextFilterExpressionEvaluator.GetFilterErrorText()
```

<a id="sym-1227438"></a>

## TTextFilter::FTextFilterExpressionContext::FTextFilterExpressionContext

Source/Runtime/Core/Public/Misc/TextFilter.h, строка 100 · function

```
TTextFilter::FTextFilterExpressionContext::FTextFilterExpressionContext(const FItemToStringArray & InTransformArrayDelegate,const FItemTestComplexExpression & InTestComplexExpressionDelegate)
```

AST · строки 100–105

```
101 Инициализирует — : TransformArrayDelegate(InTransformArrayDelegate) , TestComplexExpressionDelegate(InTestComplexExpressionDelegate) , ItemPtr(nullptr)
104 Пустое тело функции.
```

<a id="sym-1227439"></a>

## TTextFilter::FTextFilterExpressionContext::SetItem

Source/Runtime/Core/Public/Misc/TextFilter.h, строка 107 · function

```
void TTextFilter::FTextFilterExpressionContext::SetItem(ItemTypePtr InItem)
```

AST · строки 107–111

```
109 Записывает в ItemPtr значение InItem
110 Вызывает TransformArrayDelegate.Execute(*ItemPtr, ItemBasicStrings)
```

<a id="sym-1227440"></a>

## TTextFilter::FTextFilterExpressionContext::ClearItem

Source/Runtime/Core/Public/Misc/TextFilter.h, строка 113 · function

```
void TTextFilter::FTextFilterExpressionContext::ClearItem()
```

AST · строки 113–117

```
115 Записывает в ItemPtr значение nullptr
116 Вызывает ItemBasicStrings.Reset()
```

<a id="sym-1227441"></a>

## TTextFilter::FTextFilterExpressionContext::TestBasicStringExpression

Source/Runtime/Core/Public/Misc/TextFilter.h, строка 119 · function

```
bool TTextFilter::FTextFilterExpressionContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 119–129

```
121 Перебор — for (const FString& BasicString : ItemBasicStrings)
123   Если (TextFilterUtils::TestBasicStringExpression(BasicString, InValue, InTextComparisonMode))
125     Возвращает true
128 Возвращает false
```

<a id="sym-1227442"></a>

## TTextFilter::FTextFilterExpressionContext::TestComplexExpression

Source/Runtime/Core/Public/Misc/TextFilter.h, строка 131 · function

```
bool TTextFilter::FTextFilterExpressionContext::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 131–138

```
133 Если (ItemPtr && TestComplexExpressionDelegate.IsBound())
135   Возвращает TestComplexExpressionDelegate.Execute(*ItemPtr, InKey, InValue, InComparisonOperation, InTextComparisonMode)
137 Возвращает false
```

<a id="sym-1227443"></a>

## ITextFilterExpressionContext::TestBasicStringExpression

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 40 · prototype

```
bool ITextFilterExpressionContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1227444"></a>

## ITextFilterExpressionContext::TestComplexExpression

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 43 · prototype

```
bool ITextFilterExpressionContext::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1227445"></a>

## ITextFilterExpressionContext::~ITextFilterExpressionContext

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 46 · prototype

```
ITextFilterExpressionContext::~ITextFilterExpressionContext()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1227446"></a>

## FBasicStringFilterExpressionContext::FBasicStringFilterExpressionContext

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 53 · function

```
FBasicStringFilterExpressionContext::FBasicStringFilterExpressionContext(FString && InTestString)
```

AST · строки 53–56

```
54 Инициализирует — : TestString(InTestString)
55 Пустое тело функции.
```

<a id="sym-1227447"></a>

## FBasicStringFilterExpressionContext::FBasicStringFilterExpressionContext

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 57 · function

```
FBasicStringFilterExpressionContext::FBasicStringFilterExpressionContext(const FString & InTestString)
```

AST · строки 57–60

```
58 Инициализирует — : TestString(InTestString)
59 Пустое тело функции.
```

<a id="sym-1227448"></a>

## FBasicStringFilterExpressionContext::TestBasicStringExpression

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 62 · function

```
bool FBasicStringFilterExpressionContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

Возвращает результат TextFilterUtils::TestBasicStringExpression с аргументами TestString, InValue, InTextComparisonMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает TextFilterUtils::TestBasicStringExpression(TestString, InValue, InTextComparisonMode)
```

<a id="sym-1227449"></a>

## FBasicStringFilterExpressionContext::TestComplexExpression

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 67 · function

```
bool FBasicStringFilterExpressionContext::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–70

```
69 Возвращает false
```

<a id="sym-1227450"></a>

## TextFilterExpressionParser::FTextToken::FTextToken

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 87 · function

```
TextFilterExpressionParser::FTextToken::FTextToken(FTextFilterString InString,ETextFilterTextComparisonMode InTextComparisonMode,const EInvertResult InInvertResult)
```

AST · строки 87–92

```
88 Инициализирует — : String(MoveTemp(InString)) , TextComparisonMode(MoveTemp(InTextComparisonMode)) , InvertResult(InInvertResult)
91 Пустое тело функции.
```

<a id="sym-1227451"></a>

## TextFilterExpressionParser::FTextToken::FTextToken

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 94 · function

```
TextFilterExpressionParser::FTextToken::FTextToken(const FTextToken & Other)
```

AST · строки 94–99

```
95 Инициализирует — : String(Other.String) , TextComparisonMode(Other.TextComparisonMode) , InvertResult(Other.InvertResult)
98 Пустое тело функции.
```

<a id="sym-1227452"></a>

## TextFilterExpressionParser::FTextToken::FTextToken

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 101 · function

```
TextFilterExpressionParser::FTextToken::FTextToken(FTextToken && Other)
```

AST · строки 101–106

```
102 Инициализирует — : String(MoveTemp(Other.String)) , TextComparisonMode(Other.TextComparisonMode) , InvertResult(Other.InvertResult)
105 Пустое тело функции.
```

<a id="sym-1227453"></a>

## TextFilterExpressionParser::FTextToken::operator =

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 108 · function

```
FTextToken & TextFilterExpressionParser::FTextToken::operator =(const FTextToken & Other)
```

Границы Ctags · строки 108–114

```
110 Записывает в String значение Other.String
111 Записывает в TextComparisonMode значение Other.TextComparisonMode
112 Записывает в InvertResult значение Other.InvertResult
113 Возвращает *this
```

<a id="sym-1227454"></a>

## TextFilterExpressionParser::FTextToken::operator =

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 116 · function

```
FTextToken & TextFilterExpressionParser::FTextToken::operator =(FTextToken && Other)
```

Границы Ctags · строки 116–122

```
118 Записывает в String значение MoveTemp(Other.String)
119 Записывает в TextComparisonMode значение Other.TextComparisonMode
120 Записывает в InvertResult значение Other.InvertResult
121 Возвращает *this
```

<a id="sym-1227455"></a>

## TextFilterExpressionParser::FTextToken::GetString

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 124 · function

```
const FTextFilterString & TextFilterExpressionParser::FTextToken::GetString() const
```

Границы Ctags · строки 124–127

```
126 Возвращает String
```

<a id="sym-1227456"></a>

## TextFilterExpressionParser::FTextToken::EvaluateAsBasicStringExpression

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 129 · function

```
bool TextFilterExpressionParser::FTextToken::EvaluateAsBasicStringExpression(const ITextFilterExpressionContext * InContext) const
```

AST · строки 129–139

```
131 Если (String.IsEmpty())
134   Возвращает true
137 Объявляет — const bool bMatched = InContext->TestBasicStringExpression(String, TextComparisonMode);
138 Возвращает (InvertResult == EInvertResult::No) ? bMatched : !bMatched
```

<a id="sym-1227457"></a>

## TextFilterExpressionParser::FTextToken::EvaluateAsComplexExpression

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 141 · function

```
bool TextFilterExpressionParser::FTextToken::EvaluateAsComplexExpression(const ITextFilterExpressionContext * InContext,const FTextFilterString & InKey,const ETextFilterComparisonOperation InComparisonOperation) const
```

AST · строки 141–145

```
143 Объявляет — const bool bMatched = InContext->TestComplexExpression(InKey.AsName(), String, InComparisonOperation, TextComparisonMode);
144 Возвращает (InvertResult == EInvertResult::No) ? bMatched : !bMatched
```

<a id="sym-1227458"></a>

## TextFilterExpressionParser::FTextToken::GetTextComparisonMode

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 147 · function

```
ETextFilterTextComparisonMode TextFilterExpressionParser::FTextToken::GetTextComparisonMode() const
```

AST · строки 147–150

```
149 Возвращает TextComparisonMode
```

<a id="sym-1227459"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 194 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FTokenFunctionHandler,const FTextFilterString &)
```

Явное объявление · строки 194–194

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FTokenFunctionHandler,const FTextFilterString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1227460"></a>

## FTextFilterExpressionEvaluator::FTextFilterExpressionEvaluator

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 201 · prototype

```
FTextFilterExpressionEvaluator::FTextFilterExpressionEvaluator(const ETextFilterExpressionEvaluatorMode InMode)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200656)

Комментарий исходника

```
Construction and assignment
```

<a id="sym-1227461"></a>

## FTextFilterExpressionEvaluator::FTextFilterExpressionEvaluator

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 202 · prototype

```
FTextFilterExpressionEvaluator::FTextFilterExpressionEvaluator(const FTextFilterExpressionEvaluator & Other)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200657)

<a id="sym-1227462"></a>

## FTextFilterExpressionEvaluator::operator =

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 203 · prototype

```
FTextFilterExpressionEvaluator & FTextFilterExpressionEvaluator::operator =(const FTextFilterExpressionEvaluator & Other)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200659)

<a id="sym-1227463"></a>

## FTextFilterExpressionEvaluator::~FTextFilterExpressionEvaluator

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 204 · prototype

```
FTextFilterExpressionEvaluator::~FTextFilterExpressionEvaluator()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200658)

<a id="sym-1227464"></a>

## FTextFilterExpressionEvaluator::GetFilterType

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 207 · prototype

```
ETextFilterExpressionType FTextFilterExpressionEvaluator::GetFilterType() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200660)

Комментарий исходника

```
Get the complexity of the current filter terms
```

<a id="sym-1227465"></a>

## FTextFilterExpressionEvaluator::GetFilterText

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 210 · prototype

```
FText FTextFilterExpressionEvaluator::GetFilterText() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200661)

Комментарий исходника

```
Get the filter terms that we're currently using
```

<a id="sym-1227466"></a>

## FTextFilterExpressionEvaluator::SetFilterText

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 213 · prototype

```
bool FTextFilterExpressionEvaluator::SetFilterText(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200662)

Комментарий исходника

```
Set the filter terms to be compiled for evaluation later. Returns true if the filter was actually changed
```

<a id="sym-1227467"></a>

## FTextFilterExpressionEvaluator::GetFilterErrorText

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 216 · prototype

```
FText FTextFilterExpressionEvaluator::GetFilterErrorText() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200663)

Комментарий исходника

```
Get the last error returned from lexing or compiling the current filter text
```

<a id="sym-1227468"></a>

## FTextFilterExpressionEvaluator::GetFilterExpressionTokens

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 219 · prototype

```
const TArray<FExpressionToken> & FTextFilterExpressionEvaluator::GetFilterExpressionTokens() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200664)

Комментарий исходника

```
Get the filter expression tokens created from the current filter text
```

<a id="sym-1227469"></a>

## FTextFilterExpressionEvaluator::TestTextFilter

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 222 · prototype

```
bool FTextFilterExpressionEvaluator::TestTextFilter(const ITextFilterExpressionContext & InContext) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200665)

Комментарий исходника

```
Test our compiled filter using the given context
```

<a id="sym-1227470"></a>

## FTextFilterExpressionEvaluator::AddFunctionTokenCallback

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 225 · prototype

```
void FTextFilterExpressionEvaluator::AddFunctionTokenCallback(FString InFunctionName,FTokenFunctionHandler InCallback)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200666)

Комментарий исходника

```
Helper function to add callbacks for function tokens
```

<a id="sym-1227471"></a>

## FTextFilterExpressionEvaluator::SetupGrammar

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 229 · prototype

```
void FTextFilterExpressionEvaluator::SetupGrammar()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200667)

Комментарий исходника

```
Sets up grammar used for evaluation
```

<a id="sym-1227472"></a>

## FTextFilterExpressionEvaluator::ConstructExpressionParser

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 232 · prototype

```
void FTextFilterExpressionEvaluator::ConstructExpressionParser()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200668)

Комментарий исходника

```
Common function to construct the expression parser
```

<a id="sym-1227473"></a>

## FTextFilterExpressionEvaluator::EvaluateCompiledExpression

Source/Runtime/Core/Public/Misc/TextFilterExpressionEvaluator.h, строка 235 · prototype

```
bool FTextFilterExpressionEvaluator::EvaluateCompiledExpression(const ExpressionParser::CompileResultType & InCompiledResult,const ITextFilterExpressionContext & InContext,FText * OutErrorText) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200686)

Комментарий исходника

```
Evaluate the given compiled result, and optionally populate OutErrorText with any error information
```

<a id="sym-1227474"></a>

## FTextFilterString::FTextFilterString

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 41 · prototype

```
FTextFilterString::FTextFilterString()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200708)

Комментарий исходника

```
Default constructor
```

<a id="sym-1227475"></a>

## FTextFilterString::FTextFilterString

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 44 · prototype

```
FTextFilterString::FTextFilterString(const FTextFilterString & Other)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200709)

Комментарий исходника

```
Move and copy constructors
```

<a id="sym-1227476"></a>

## FTextFilterString::FTextFilterString

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 45 · prototype

```
FTextFilterString::FTextFilterString(FTextFilterString && Other)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200710)

<a id="sym-1227477"></a>

## FTextFilterString::FTextFilterString

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 48 · prototype

```
FTextFilterString::FTextFilterString(const FString & InString)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200711)

Комментарий исходника

```
Construct from a string
```

<a id="sym-1227478"></a>

## FTextFilterString::FTextFilterString

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 49 · prototype

```
FTextFilterString::FTextFilterString(FString && InString)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200712)

<a id="sym-1227479"></a>

## FTextFilterString::FTextFilterString

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 50 · prototype

```
FTextFilterString::FTextFilterString(FStringView InString)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200713)

<a id="sym-1227480"></a>

## FTextFilterString::FTextFilterString

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 51 · prototype

```
FTextFilterString::FTextFilterString(const TCHAR * InString)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200714)

<a id="sym-1227481"></a>

## FTextFilterString::FTextFilterString

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 54 · prototype

```
FTextFilterString::FTextFilterString(FName InName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200715)

Комментарий исходника

```
Construct from a name
```

<a id="sym-1227482"></a>

## FTextFilterString::operator =

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 57 · prototype

```
FTextFilterString & FTextFilterString::operator =(const FTextFilterString & Other)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200716)

Комментарий исходника

```
Move and copy assignment
```

<a id="sym-1227483"></a>

## FTextFilterString::operator =

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 58 · prototype

```
FTextFilterString & FTextFilterString::operator =(FTextFilterString && Other)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200717)

<a id="sym-1227484"></a>

## FTextFilterString::operator =

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 60 · prototype

```
FTextFilterString & FTextFilterString::operator =(const FString & InString)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200718)

<a id="sym-1227485"></a>

## FTextFilterString::operator =

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 61 · prototype

```
FTextFilterString & FTextFilterString::operator =(FStringView InString)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200719)

<a id="sym-1227486"></a>

## FTextFilterString::operator =

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 62 · prototype

```
FTextFilterString & FTextFilterString::operator =(const TCHAR * InString)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200720)

<a id="sym-1227487"></a>

## FTextFilterString::operator =

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 63 · prototype

```
FTextFilterString & FTextFilterString::operator =(FName InName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200721)

<a id="sym-1227488"></a>

## FTextFilterString::CompareText

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 66 · prototype

```
bool FTextFilterString::CompareText(const FTextFilterString & InOther,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200722)

Комментарий исходника

```
Compare this string against the other, using the text comparison mode provided
```

<a id="sym-1227489"></a>

## FTextFilterString::CompareFString

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 69 · prototype

```
bool FTextFilterString::CompareFString(const FString & InOther,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200723)

Комментарий исходника

```
Compare this string against the other FString, using the text comparison mode provided
```

<a id="sym-1227490"></a>

## FTextFilterString::CompareFStringView

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 72 · prototype

```
bool FTextFilterString::CompareFStringView(FStringView InOther,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200724)

Комментарий исходника

```
Compare this string against a string view which has previously been converted to uppercase
```

<a id="sym-1227491"></a>

## FTextFilterString::CompareName

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 75 · prototype

```
bool FTextFilterString::CompareName(const FName & InOther,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200725)

Комментарий исходника

```
Compare this string against the other FName, using the text comparison mode provided
```

<a id="sym-1227492"></a>

## FTextFilterString::CanCompareNumeric

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 78 · prototype

```
bool FTextFilterString::CanCompareNumeric(const FTextFilterString & InOther) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200726)

Комментарий исходника

```
Are the two given strings able to be compared numberically?
```

<a id="sym-1227493"></a>

## FTextFilterString::CompareNumeric

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 81 · prototype

```
bool FTextFilterString::CompareNumeric(const FTextFilterString & InOther,const ETextFilterComparisonOperation InComparisonOperation) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200727)

Комментарий исходника

```
Compare this string against the other, converting them to numbers and using the comparison operator provided - you should have tested CanCompareNumeric first!
```

<a id="sym-1227494"></a>

## FTextFilterString::AsString

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 84 · function

```
UE_FORCEINLINE_HINT const FString & FTextFilterString::AsString() const
```

Границы Ctags · строки 84–87

```
86 Возвращает InternalString
```

<a id="sym-1227495"></a>

## FTextFilterString::AsName

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 90 · function

```
UE_FORCEINLINE_HINT FName FTextFilterString::AsName() const
```

Возвращает результат FName с аргументами *InternalString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает FName(*InternalString)
```

<a id="sym-1227496"></a>

## FTextFilterString::IsEmpty

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 96 · function

```
UE_FORCEINLINE_HINT bool FTextFilterString::IsEmpty() const
```

Возвращает результат InternalString.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает InternalString.IsEmpty()
```

<a id="sym-1227497"></a>

## FTextFilterString::UppercaseInternalString

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 103 · prototype

```
void FTextFilterString::UppercaseInternalString()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200728)

Комментарий исходника

```
Inline convert our internal string to uppercase
```

<a id="sym-1227498"></a>

## TextFilterUtils::IntToStringBuffer

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 115 · function

```
void TextFilterUtils::IntToStringBuffer(CharType * Dest,int32 Source,int32 MaxLen)
```

AST · строки 115–155

```
117 Объявляет — int64 Num = Source;
118 Объявляет — bool bIsNumberNegative = false;
119 Объявляет — const int32 TempBufferSize = 16;
120 Объявляет — CharType TempNum[TempBufferSize];
121 Объявляет — int32 TempAt = TempBufferSize;
124 Если ( Num < 0 )
126   Записывает в bIsNumberNegative значение true
127   Записывает в Num значение -Num
130 Записывает в TempNum[--TempAt] значение 0
133 Тело цикла — do
135   Записывает в TempNum[--TempAt] значение CharType('0') + (Num % 10)
136   Обновляет Num операцией /= с 10
133 Условие продолжения — ( Num )
140 Если ( bIsNumberNegative )
142   Записывает в TempNum[--TempAt] значение CharType('-')
145 Объявляет — const CharType* CharPtr = TempNum + TempAt;
146 Объявляет — const int32 NumChars = TempBufferSize - TempAt - 1;
147 Если (NumChars < MaxLen)
149   Вызывает TCString<CharType>::Strncpy(Dest, CharPtr, NumChars + 1)
151 Иначе
151   Если (MaxLen > 0)
153     Записывает в *Dest значение 0
```

<a id="sym-1227499"></a>

## TextFilterUtils::FNameBufferWithNumber::FNameBufferWithNumber

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 164 · function

```
TextFilterUtils::FNameBufferWithNumber::FNameBufferWithNumber()
```

AST · строки 164–166

```
164 Инициализирует — : bIsWide(false)
165 Пустое тело функции.
```

<a id="sym-1227500"></a>

## TextFilterUtils::FNameBufferWithNumber::FNameBufferWithNumber

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 168 · function

```
TextFilterUtils::FNameBufferWithNumber::FNameBufferWithNumber(const FName & Name)
```

AST · строки 168–171

```
168 Инициализирует — : bIsWide(false)
170 Вызывает Init(Name.GetDisplayNameEntry(), Name.GetNumber())
```

<a id="sym-1227501"></a>

## TextFilterUtils::FNameBufferWithNumber::FNameBufferWithNumber

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 173 · function

```
TextFilterUtils::FNameBufferWithNumber::FNameBufferWithNumber(const FNameEntry * const NameEntry,int32 NumberInternal)
```

AST · строки 173–176

```
173 Инициализирует — : bIsWide(false)
175 Вызывает Init(NameEntry, NumberInternal)
```

<a id="sym-1227502"></a>

## TextFilterUtils::FNameBufferWithNumber::Init

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 178 · function

```
UE_FORCEINLINE_HINT void TextFilterUtils::FNameBufferWithNumber::Init(const FName & Name)
```

AST · строки 178–181

```
180 Вызывает Init(Name.GetDisplayNameEntry(), Name.GetNumber())
```

<a id="sym-1227503"></a>

## TextFilterUtils::FNameBufferWithNumber::Init

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 183 · function

```
void TextFilterUtils::FNameBufferWithNumber::Init(const FNameEntry * const NameEntry,int32 NumberInternal)
```

AST · строки 183–214

```
185 Если (NameEntry == nullptr)
187   Записывает в bIsWide значение true
188   Вызывает FCString::Strncpy(WideName, TEXT("*INVALID*"), NAME_SIZE)
189   Завершает вызов без значения
192 Если (NameEntry->IsWide())
194   Записывает в bIsWide значение true
195   Вызывает NameEntry->GetWideName(_WideName)
196   Если (NumberInternal != NAME_NO_NUMBER_INTERNAL)
198     Объявляет — int32 Len = FCStringWide::Strlen(WideName);
199     Записывает в WideName[Len++] значение TEXT('_')
200     Вызывает IntToStringBuffer(WideName + Len, NAME_INTERNAL_TO_EXTERNAL(NumberInternal), 16)
203 Иначе
205   Записывает в bIsWide значение false
206   Вызывает NameEntry->GetAnsiName(_AnsiName)
207   Если (NumberInternal != NAME_NO_NUMBER_INTERNAL)
209     Объявляет — int32 Len = FCStringAnsi::Strlen(AnsiName);
210     Записывает в AnsiName[Len++] значение '_'
211     Вызывает IntToStringBuffer(AnsiName + Len, NAME_INTERNAL_TO_EXTERNAL(NumberInternal), 16)
```

<a id="sym-1227504"></a>

## TextFilterUtils::FNameBufferWithNumber::IsWide

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 216 · function

```
UE_FORCEINLINE_HINT bool TextFilterUtils::FNameBufferWithNumber::IsWide() const
```

AST · строки 216–219

```
218 Возвращает bIsWide
```

<a id="sym-1227505"></a>

## TextFilterUtils::FNameBufferWithNumber::GetAnsiNamePtr

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 221 · function

```
ANSICHAR * TextFilterUtils::FNameBufferWithNumber::GetAnsiNamePtr()
```

AST · строки 221–225

```
223 Вызывает checkSlow(!IsWide())
224 Возвращает AnsiName
```

<a id="sym-1227506"></a>

## TextFilterUtils::FNameBufferWithNumber::GetWideNamePtr

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 227 · function

```
WIDECHAR * TextFilterUtils::FNameBufferWithNumber::GetWideNamePtr()
```

AST · строки 227–231

```
229 Вызывает checkSlow(IsWide())
230 Возвращает WideName
```

<a id="sym-1227507"></a>

## TextFilterUtils::FNameBufferWithNumber::GetMaxBufferLength

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 233 · function

```
UE_FORCEINLINE_HINT int32 TextFilterUtils::FNameBufferWithNumber::GetMaxBufferLength()
```

AST · строки 233–236

```
235 Возвращает NAME_WITH_NUMBER_SIZE
```

<a id="sym-1227508"></a>

## TextFilterUtils::TryConvertWideToAnsi

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 252 · prototype

```
bool TextFilterUtils::TryConvertWideToAnsi(const FString & SourceWideString,TArray<ANSICHAR> & DestAnsiString)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200729)

Комментарий исходника

```
Convert a wide string to ansi if all characters are ansi
```

<a id="sym-1227509"></a>

## TextFilterUtils::NameStrincmp

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 255 · prototype

```
int32 TextFilterUtils::NameStrincmp(const FName & Name,const FString & WideOther,const TArray<ANSICHAR> & AnsiOther,int32 Length)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200730)

Комментарий исходника

```
Compare FNameEntry vs Wide or Ansi string
```

<a id="sym-1227510"></a>

## TextFilterUtils::TestBasicStringExpression

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 258 · prototype

```
bool TextFilterUtils::TestBasicStringExpression(const FTextFilterString & InValue1,const FTextFilterString & InValue2,const ETextFilterTextComparisonMode InTextComparisonMode)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200731)

Комментарий исходника

```
Utility function to perform a basic string test for the given values
```

<a id="sym-1227511"></a>

## TextFilterUtils::TestComplexExpression

Source/Runtime/Core/Public/Misc/TextFilterUtils.h, строка 261 · prototype

```
bool TextFilterUtils::TestComplexExpression(const FTextFilterString & InValue1,const FTextFilterString & InValue2,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200732)

Комментарий исходника

```
Utility function to perform a complex expression test for the given values
```

<a id="sym-1227512"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Core/Public/Misc/TimeGuard.h, строка 25 · prototype

```
DECLARE_DELEGATE_RetVal(const FString,FTimerNameDelegate)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (const FString,FTimerNameDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1227513"></a>

## FTimeGuard::FGuardInfo::FGuardInfo

Source/Runtime/Core/Public/Misc/TimeGuard.h, строка 41 · function

```
FTimeGuard::FGuardInfo::FGuardInfo()
```

AST · строки 41–46

```
41 Инициализирует — : Count(0) , Min(FLT_MAX) , Max(-FLT_MAX) , Total(0)
46 Пустое тело функции.
```

<a id="sym-1227514"></a>

## FTimeGuard::FTimeGuard

Source/Runtime/Core/Public/Misc/TimeGuard.h, строка 52 · function

```
FTimeGuard::FTimeGuard(FTimerNameDelegate InNameDelegate,const float InTargetMS=0.0)
```

AST · строки 52–62

```
53 Инициализирует — : Name(nullptr), ObjectName(NAME_None)
55 Записывает в NameDelegate значение (bEnabled && IsInGameThread()) ? InNameDelegate : nullptr
57 Если (NameDelegate.IsBound())
59   Записывает в TargetTimeMS значение (InTargetMS > 0) ? InTargetMS : FrameTimeThresholdMS
60   Записывает в StartTime значение FPlatformTime::Seconds()
```

<a id="sym-1227515"></a>

## FTimeGuard::FTimeGuard

Source/Runtime/Core/Public/Misc/TimeGuard.h, строка 64 · function

```
FTimeGuard::FTimeGuard(TCHAR const * InName,FName InObjectName=NAME_None,const float InTargetMS=0.0)
```

AST · строки 64–75

```
65 Инициализирует — : Name(nullptr), ObjectName(NAME_None)
67 Записывает в Name значение (bEnabled && IsInGameThread()) ? InName : nullptr
69 Если (Name)
71   Записывает в ObjectName значение InObjectName
72   Записывает в TargetTimeMS значение (InTargetMS > 0) ? InTargetMS : FrameTimeThresholdMS
73   Записывает в StartTime значение FPlatformTime::Seconds()
```

<a id="sym-1227516"></a>

## FTimeGuard::~FTimeGuard

Source/Runtime/Core/Public/Misc/TimeGuard.h, строка 80 · function

```
FTimeGuard::~FTimeGuard()
```

AST · строки 80–108

```
82 Если (Name)
84   Объявляет — double delta = (FPlatformTime::Seconds() - StartTime) * 1000;
86   Если (delta > TargetTimeMS)
88     Если ( ObjectName != NAME_None )
90       Вызывает ReportHitch( *FString::Printf(TEXT("%s %s"), Name, *ObjectName.ToString()), delta, true )
92     Иначе
94       Вызывает ReportHitch(Name, delta, false)
98 Иначе
98   Если (NameDelegate.IsBound())
100     Объявляет — double delta = (FPlatformTime::Seconds() - StartTime) * 1000;
102     Если (delta > TargetTimeMS)
104       Объявляет — FString Temp = NameDelegate.Execute();
105       Вызывает ReportHitch(*Temp, delta, true)
```

<a id="sym-1227517"></a>

## FTimeGuard::ClearData

Source/Runtime/Core/Public/Misc/TimeGuard.h, строка 111 · prototype

```
void FTimeGuard::ClearData()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200736)

Комментарий исходника

```
Can be used externally to extract / clear data
```

<a id="sym-1227518"></a>

## FTimeGuard::SetEnabled

Source/Runtime/Core/Public/Misc/TimeGuard.h, строка 112 · prototype

```
void FTimeGuard::SetEnabled(bool InEnable)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200734)

<a id="sym-1227519"></a>

## FTimeGuard::SetFrameTimeThresholdMS

Source/Runtime/Core/Public/Misc/TimeGuard.h, строка 113 · prototype

```
void FTimeGuard::SetFrameTimeThresholdMS(float InTimeMS)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200735)

<a id="sym-1227520"></a>

## FTimeGuard::GetData

Source/Runtime/Core/Public/Misc/TimeGuard.h, строка 114 · prototype

```
void FTimeGuard::GetData(TMap<const TCHAR *,FGuardInfo,FDefaultSetAllocator,TStringPointerMapKeyFuncs_DEPRECATED<const TCHAR *,FGuardInfo>> & Dest)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200737)

<a id="sym-1227521"></a>

## FTimeGuard::ReportHitch

Source/Runtime/Core/Public/Misc/TimeGuard.h, строка 119 · prototype

```
void FTimeGuard::ReportHitch(const TCHAR * InName,float TimeMS,bool VolatileName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200738)

Комментарий исходника

```
Used for reporting
```

<a id="sym-1227522"></a>

## FTimecode::FTimecode

Source/Runtime/Core/Public/Misc/Timecode.h, строка 23 · function

```
FTimecode::FTimecode()
```

AST · строки 23–30

```
24 Инициализирует — : Hours(0) , Minutes(0) , Seconds(0) , Frames(0) , Subframe(0) , bDropFrameFormat(false)
30 Пустое тело функции.
```

<a id="sym-1227523"></a>

## FTimecode::FTimecode

Source/Runtime/Core/Public/Misc/Timecode.h, строка 38 · function

```
FTimecode::FTimecode(int32 InHours,int32 InMinutes,int32 InSeconds,int32 InFrames,bool InbDropFrame)
```

AST · строки 38–46

```
39 Инициализирует — : Hours(InHours) , Minutes(InMinutes) , Seconds(InSeconds) , Frames(InFrames) , bDropFrameFormat(InbDropFrame)
45 Вызывает checkSlow(IsValid())
```

<a id="sym-1227524"></a>

## FTimecode::FTimecode

Source/Runtime/Core/Public/Misc/Timecode.h, строка 54 · function

```
FTimecode::FTimecode(int32 InHours,int32 InMinutes,int32 InSeconds,int32 InFrames,float InSubframe,bool InbDropFrame)
```

AST · строки 54–63

```
55 Инициализирует — : Hours(InHours) , Minutes(InMinutes) , Seconds(InSeconds) , Frames(InFrames) , Subframe(InSubframe) , bDropFrameFormat(InbDropFrame)
62 Вызывает checkSlow(IsValid())
```

<a id="sym-1227525"></a>

## FTimecode::FTimecode

Source/Runtime/Core/Public/Misc/Timecode.h, строка 73 · function

```
FTimecode::FTimecode(double InSeconds,const FFrameRate & InFrameRate,bool InbDropFrame,bool InbRollover)
```

AST · строки 73–86

```
75 Если (InbRollover)
77   Объявляет — const int32 NumberOfSecondsPerDay = 60 * 60 * 24;
78   Объявляет — double IntegralPart = 0.0;
79   Объявляет — double Fractional = FMath::Modf(InSeconds, &IntegralPart);
80   Объявляет — const int32 CurrentRolloverSeconds = (int32)IntegralPart % NumberOfSecondsPerDay;
81   Записывает в InSeconds значение (double)CurrentRolloverSeconds + Fractional
84 Объявляет — const int32 NumberOfFrames = (int32)FMath::RoundToDouble(InSeconds * InFrameRate.AsDecimal());
85 Записывает в *this значение FromFrameNumber(FFrameNumber(NumberOfFrames), InFrameRate, InbDropFrame)
```

<a id="sym-1227526"></a>

## FTimecode::FTimecode

Source/Runtime/Core/Public/Misc/Timecode.h, строка 93 · function

```
FTimecode::FTimecode(double InSeconds,const FFrameRate & InFrameRate,bool InbRollover)
```

AST · строки 93–96

```
94 Инициализирует — : FTimecode(InSeconds, InFrameRate, UseDropFormatTimecode(InFrameRate), InbRollover)
95 Пустое тело функции.
```

<a id="sym-1227527"></a>

## FTimecode::ToFrameNumber

Source/Runtime/Core/Public/Misc/Timecode.h, строка 108 · function

```
FFrameNumber FTimecode::ToFrameNumber(const FFrameRate & InFrameRate) const
```

AST · строки 108–148

```
110 Объявляет — const int32 NumberOfFramesInSecond = FMath::CeilToInt((float)InFrameRate.AsDecimal());
111 Объявляет — const int32 NumberOfFramesInMinute = NumberOfFramesInSecond * 60;
112 Объявляет — const int32 NumberOfFramesInHour = NumberOfFramesInMinute * 60;
114 Если (NumberOfFramesInSecond <= 0)
116   Возвращает FFrameNumber()
120 Объявляет — int32 SafeSeconds = Seconds + Frames / NumberOfFramesInSecond;
121 Объявляет — int32 SafeFrames = Frames % NumberOfFramesInSecond;
123 Объявляет — int32 SafeMinutes = Minutes + SafeSeconds / 60;
124 Записывает в SafeSeconds значение SafeSeconds % 60
126 Объявляет — int32 SafeHours = Hours + SafeMinutes / 60;
127 Записывает в SafeMinutes значение SafeMinutes % 60
129 Если (bDropFrameFormat)
131   Объявляет — const int32 NumberOfTimecodesToDrop = NumberOfFramesInSecond <= 30 ? 2 : 4;
134   Объявляет — int32 TotalMinutes = (SafeHours * 60) + SafeMinutes;
137   Объявляет — int32 TotalDroppedFrames = NumberOfTimecodesToDrop * (TotalMinutes - (int32)FMath::RoundToZero(TotalMinutes / 10.0));
138   Объявляет — int32 TotalFrames = (SafeHours * NumberOfFramesInHour) + (SafeMinutes * NumberOfFramesInMinute) + (SafeSeconds * NumberOfFramesInSecond) + SafeFrames - TotalDroppedFrames;
141   Возвращает FFrameNumber(TotalFrames)
143 Иначе
145   Объявляет — int32 TotalFrames = (SafeHours *NumberOfFramesInHour) + (SafeMinutes * NumberOfFramesInMinute) + (SafeSeconds * NumberOfFramesInSecond) + SafeFrames;
146   Возвращает FFrameNumber(TotalFrames)
```

<a id="sym-1227528"></a>

## FTimecode::FromFrameNumber

Source/Runtime/Core/Public/Misc/Timecode.h, строка 161 · function

```
FTimecode FTimecode::FromFrameNumber(const FFrameNumber & InFrameNumber,const FFrameRate & InFrameRate,bool InbDropFrame)
```

AST · строки 161–237

```
163 Объявляет — const int32 NumberOfFramesInSecond = FMath::CeilToInt((float)InFrameRate.AsDecimal());
164 Объявляет — const int32 NumberOfFramesInMinute = NumberOfFramesInSecond * 60;
165 Объявляет — const int32 NumberOfFramesInHour = NumberOfFramesInMinute * 60;
167 Если (NumberOfFramesInSecond <= 0)
169   Возвращает FTimecode()
172 Если (InbDropFrame)
185   Объявляет — const int32 NumberOfTimecodesToDrop = NumberOfFramesInSecond <= 30 ? 2 : 4;
188   Объявляет — const int32 NumTrueFramesPerTenMinutes = FMath::FloorToInt((float)((60 * 10) * InFrameRate.AsDecimal()));
191   Объявляет — const int32 NumTimesSkippedDroppingFrames = FMath::Abs(InFrameNumber.Value) / NumTrueFramesPerTenMinutes;
194   Объявляет — const int32 NumFramesSkippedTotal = NumTimesSkippedDroppingFrames * 9 * NumberOfTimecodesToDrop;
196   Объявляет — int32 OffsetFrame = FMath::Abs(InFrameNumber.Value);
197   Объявляет — int FrameInTrueFrames = OffsetFrame % NumTrueFramesPerTenMinutes;
200   Если (FrameInTrueFrames < NumberOfTimecodesToDrop)
202     Обновляет OffsetFrame операцией += с NumFramesSkippedTotal
204   Иначе
208     Объявляет — const uint32 NumTrueFramesPerMinute = (uint32)FMath::FloorToInt(60 * (float)InFrameRate.AsDecimal());
211     Объявляет — int32 CurrentMinuteOfTen = (FrameInTrueFrames - NumberOfTimecodesToDrop) / NumTrueFramesPerMinute;
212     Объявляет — int NumAddedFrames = NumFramesSkippedTotal + (NumberOfTimecodesToDrop * CurrentMinuteOfTen);
213     Обновляет OffsetFrame операцией += с NumAddedFrames
217   Обновляет OffsetFrame операцией *= с FMath::Sign(InFrameNumber.Value)
220   Объявляет — int32 Hours = (int32)FMath::RoundToZero(OffsetFrame / (double)NumberOfFramesInHour);
221   Объявляет — int32 Minutes = (int32)FMath::RoundToZero(OffsetFrame / (double)NumberOfFramesInMinute) % 60;
222   Объявляет — int32 Seconds = (int32)FMath::RoundToZero(OffsetFrame / (double)NumberOfFramesInSecond) % 60;
223   Объявляет — int32 Frames = OffsetFrame % NumberOfFramesInSecond;
225   Возвращает FTimecode(Hours, Minutes, Seconds, Frames, true)
227 Иначе
230   Объявляет — int32 Hours = (int32)FMath::RoundToZero(InFrameNumber.Value / (double)NumberOfFramesInHour);
231   Объявляет — int32 Minutes = (int32)FMath::RoundToZero(InFrameNumber.Value / (double)NumberOfFramesInMinute) % 60;
232   Объявляет — int32 Seconds = (int32)FMath::RoundToZero(InFrameNumber.Value / (double)NumberOfFramesInSecond) % 60;
233   Объявляет — int32 Frames = InFrameNumber.Value % NumberOfFramesInSecond;
235   Возвращает FTimecode(Hours, Minutes, Seconds, Frames, false)
```

<a id="sym-1227529"></a>

## FTimecode::FromFrameNumber

Source/Runtime/Core/Public/Misc/Timecode.h, строка 246 · function

```
FTimecode FTimecode::FromFrameNumber(const FFrameNumber & InFrameNumber,const FFrameRate & InFrameRate)
```

AST · строки 246–249

```
248 Возвращает FromFrameNumber(InFrameNumber, InFrameRate, UseDropFormatTimecode(InFrameRate))
```

<a id="sym-1227530"></a>

## FTimecode::FromFrameTime

Source/Runtime/Core/Public/Misc/Timecode.h, строка 259 · function

```
FTimecode FTimecode::FromFrameTime(const FFrameTime & InFrameTime,const FFrameRate & InFrameRate,TOptional<bool> bDropFrame={})
```

AST · строки 259–265

```
261 Объявляет — bool bShouldUseDropFrame = bDropFrame ? *bDropFrame : UseDropFormatTimecode(InFrameRate);
262 Объявляет — FTimecode Timecode = FromFrameNumber(InFrameTime.FloorToFrame(), InFrameRate, bShouldUseDropFrame);
263 Записывает в Timecode.Subframe значение InFrameTime.GetSubFrame()
264 Возвращает Timecode
```

<a id="sym-1227531"></a>

## FTimecode::ToTimespan

Source/Runtime/Core/Public/Misc/Timecode.h, строка 270 · function

```
FTimespan FTimecode::ToTimespan(const FFrameRate & InFrameRate) const
```

AST · строки 270–275

```
272 Объявляет — const FFrameNumber ConvertedFrameNumber = ToFrameNumber(InFrameRate);
273 Объявляет — const double NumberOfSeconds = ConvertedFrameNumber.Value * InFrameRate.AsInterval();
274 Возвращает FTimespan::FromSeconds(NumberOfSeconds)
```

<a id="sym-1227532"></a>

## FTimecode::FromTimespan

Source/Runtime/Core/Public/Misc/Timecode.h, строка 289 · function

```
FTimecode FTimecode::FromTimespan(const FTimespan & InTimespan,const FFrameRate & InFrameRate,bool InbDropFrame,bool InbRollover)
```

AST · строки 289–292

```
291 Возвращает FTimecode(InTimespan.GetTotalSeconds(), InFrameRate, InbDropFrame, InbRollover)
```

<a id="sym-1227533"></a>

## FTimecode::FromTimespan

Source/Runtime/Core/Public/Misc/Timecode.h, строка 302 · function

```
FTimecode FTimecode::FromTimespan(const FTimespan & InTimespan,const FFrameRate & InFrameRate,bool InbRollover)
```

AST · строки 302–305

```
304 Возвращает FTimecode(InTimespan.GetTotalSeconds(), InFrameRate, UseDropFormatTimecode(InFrameRate), InbRollover)
```

<a id="sym-1227534"></a>

## FTimecode::IsDropFormatTimecodeSupported

Source/Runtime/Core/Public/Misc/Timecode.h, строка 308 · function

```
bool FTimecode::IsDropFormatTimecodeSupported(const double InRate)
```

AST · строки 308–312

```
310 Возвращает FMath::IsNearlyEqual(InRate, 30.0/1.001) || FMath::IsNearlyEqual(InRate, 60.0/1.001)
```

<a id="sym-1227535"></a>

## FTimecode::IsDropFormatTimecodeSupported

Source/Runtime/Core/Public/Misc/Timecode.h, строка 315 · function

```
bool FTimecode::IsDropFormatTimecodeSupported(const FFrameRate & InFrameRate)
```

AST · строки 315–320

```
317 Объявляет — const double InRate = InFrameRate.AsDecimal();
319 Возвращает IsDropFormatTimecodeSupported(InRate)
```

<a id="sym-1227536"></a>

## FTimecode::UseDropFormatTimecode

Source/Runtime/Core/Public/Misc/Timecode.h, строка 323 · function

```
bool FTimecode::UseDropFormatTimecode(const FFrameRate & InFrameRate)
```

AST · строки 323–326

```
325 Возвращает IsDropFormatTimecodeSupported(InFrameRate) && UseDropFormatTimecodeByDefaultWhenSupported()
```

<a id="sym-1227537"></a>

## FTimecode::UseDropFormatTimecodeByDefaultWhenSupported

Source/Runtime/Core/Public/Misc/Timecode.h, строка 329 · prototype

```
bool FTimecode::UseDropFormatTimecodeByDefaultWhenSupported()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200739)

Комментарий исходника

```
By default, should we generate a timecode in drop frame format when the frame rate does support it.
```

<a id="sym-1227538"></a>

## FTimecode::IsValidDropFormatTimecodeRate

Source/Runtime/Core/Public/Misc/Timecode.h, строка 336 · function

```
bool FTimecode::IsValidDropFormatTimecodeRate(const FString & InRateString)
```

AST · строки 336–342

```
338 Объявляет — const FString NTSC_30_DF = "29.97df";
339 Объявляет — const FString NTSC_60_DF = "59.94df";
341 Возвращает (InRateString == NTSC_30_DF || InRateString == NTSC_60_DF)
```

<a id="sym-1227539"></a>

## FTimecode::ToString

Source/Runtime/Core/Public/Misc/Timecode.h, строка 350 · prototype

```
FString FTimecode::ToString(bool bForceSignDisplay=false,bool bDisplaySubframe=false) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200748)

Комментарий исходника

```
Get the Qualified Timecode formatted in HH:MM:SS:FF or HH:MM:SS;FF depending on if this represents drop-frame timecode or not.
@param bForceSignDisplay - Forces the timecode to be prepended with a positive or negative sign.
Standard behavior is to only show the sign when the value is negative.
@param bDisplaySubframe - If subframe decimal digits are desired.
```

<a id="sym-1227540"></a>

## FTimecode::ParseTimecode

Source/Runtime/Core/Public/Misc/Timecode.h, строка 371 · prototype

```
TOptional<FTimecode> FTimecode::ParseTimecode(const FStringView InTimecodeString)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200747)

Комментарий исходника

```
Parses a string representation of a timecode.

Supported SMPTE drop frame (DF) and non-drop frame (NDF) formats variations:
- NDF: HH:MM:SS:FF
- DF: HH:MM:SS;FF or HH:MM:SS.FF or HH;MM;SS;FF or HH.MM.SS.FF.

The 2 digits per number is not enforced. It is possible to parse high frame numbers (above 60), such as for audio timecodes.
Full SMPTE compliance is not ensured by the parser (i.e. greater than 24h, negative time and any number of frames per second).

Sub-frame variation:
Supports the sub-frame variation where the frame number is a decimal number: HH:MM:SS:FF.ZZ.

Side effect of supporting sub-frame is that this function can't unambiguously parse partial timecodes.

@param InTimecodeString A string representation of a timecode

@return Parsed timecode if valid.
```

<a id="sym-1227541"></a>

## FTimecode::IsValid

Source/Runtime/Core/Public/Misc/Timecode.h, строка 382 · function

```
bool FTimecode::IsValid() const
```

AST · строки 382–389

```
384 Объявляет — auto InAbsRange = [](int32 Val, int32 MinVal, int32 MaxVal) { return FMath::Abs(Val) >= MinVal && FMath::Abs(Val) <= MaxVal; };
388 Возвращает InAbsRange(Minutes, 0, 59) && InAbsRange(Seconds, 0, 59) && Subframe >= 0
```

<a id="sym-1227542"></a>

## FTimecode::IsValid::__anon24c76d990102

Source/Runtime/Core/Public/Misc/Timecode.h, строка 385 · function

```
FTimecode::IsValid::__anon24c76d990102(int32 Val, int32 MinVal, int32 MaxVal)
```

Лямбда AST · строки 385–387

```
384 Захват лямбды — []
386 Возвращает FMath::Abs(Val) >= MinVal && FMath::Abs(Val) <= MaxVal
```

<a id="sym-1227543"></a>

## operator ==

Source/Runtime/Core/Public/Misc/Timecode.h, строка 412 · function

```
bool operator ==(const FTimecode & A,const FTimecode & B)
```

AST · строки 412–415

```
414 Возвращает A.Hours == B.Hours && A.Minutes == B.Minutes && A.Seconds == B.Seconds && A.Frames == B.Frames && A.Subframe == B.Subframe
```

<a id="sym-1227544"></a>

## operator !=

Source/Runtime/Core/Public/Misc/Timecode.h, строка 417 · function

```
bool operator !=(const FTimecode & A,const FTimecode & B)
```

AST · строки 417–420

```
419 Возвращает !(A == B)
```

<a id="sym-1227545"></a>

## UE::FTimeout::IsExpired

Source/Runtime/Core/Public/Misc/Timeout.h, строка 25 · function

```
bool UE::FTimeout::IsExpired() const
```

AST · строки 25–40

```
28 Если (WillNeverExpire())
30   Возвращает false
32 Иначе
32   Если (IsAlwaysExpired())
34     Возвращает true
36   Иначе
38     Возвращает FPlatformTime::Cycles64() > (StartCycles + TimeoutCycles)
```

<a id="sym-1227546"></a>

## UE::FTimeout::Never

Source/Runtime/Core/Public/Misc/Timeout.h, строка 43 · function

```
FTimeout UE::FTimeout::Never()
```

AST · строки 43–46

```
45 Возвращает FTimeout(FPlatformTime::Cycles64(), NeverExpireCycles)
```

<a id="sym-1227547"></a>

## UE::FTimeout::WillNeverExpire

Source/Runtime/Core/Public/Misc/Timeout.h, строка 49 · function

```
UE_FORCEINLINE_HINT bool UE::FTimeout::WillNeverExpire() const
```

Результат определяет оператор == для левого операнда TimeoutCycles и правого операнда NeverExpireCycles.

AST · строки 49–52

```
51 Возвращает TimeoutCycles == NeverExpireCycles
```

<a id="sym-1227548"></a>

## UE::FTimeout::AlwaysExpired

Source/Runtime/Core/Public/Misc/Timeout.h, строка 55 · function

```
FTimeout UE::FTimeout::AlwaysExpired()
```

AST · строки 55–58

```
57 Возвращает FTimeout(FPlatformTime::Cycles64(), 0)
```

<a id="sym-1227549"></a>

## UE::FTimeout::IsAlwaysExpired

Source/Runtime/Core/Public/Misc/Timeout.h, строка 61 · function

```
UE_FORCEINLINE_HINT bool UE::FTimeout::IsAlwaysExpired() const
```

Результат определяет оператор == для левого операнда TimeoutCycles и правого операнда 0.

AST · строки 61–64

```
63 Возвращает TimeoutCycles == 0
```

<a id="sym-1227550"></a>

## UE::FTimeout::SetToExpired

Source/Runtime/Core/Public/Misc/Timeout.h, строка 67 · function

```
void UE::FTimeout::SetToExpired()
```

Выполняет присваивание TimeoutCycles из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в TimeoutCycles значение 0
```

<a id="sym-1227551"></a>

## UE::FTimeout::FTimeout

Source/Runtime/Core/Public/Misc/Timeout.h, строка 76 · function

```
UE::FTimeout::FTimeout(double TimeoutSeconds)
```

AST · строки 76–80

```
77 Инициализирует — : StartCycles(FPlatformTime::Cycles64())
79 Вызывает SetTimeoutSeconds(TimeoutSeconds)
```

<a id="sym-1227552"></a>

## UE::FTimeout::FTimeout

Source/Runtime/Core/Public/Misc/Timeout.h, строка 83 · function

```
UE::FTimeout::FTimeout(const FTimeout & BaseTimeout,double TimeoutSeconds)
```

AST · строки 83–87

```
84 Инициализирует — : StartCycles(BaseTimeout.StartCycles)
86 Вызывает SetTimeoutSeconds(TimeoutSeconds)
```

<a id="sym-1227553"></a>

## UE::FTimeout::GetElapsedSeconds

Source/Runtime/Core/Public/Misc/Timeout.h, строка 90 · function

```
double UE::FTimeout::GetElapsedSeconds() const
```

AST · строки 90–94

```
93 Возвращает FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartCycles)
```

<a id="sym-1227554"></a>

## UE::FTimeout::GetRemainingSeconds

Source/Runtime/Core/Public/Misc/Timeout.h, строка 97 · function

```
double UE::FTimeout::GetRemainingSeconds() const
```

AST · строки 97–107

```
99 Если (WillNeverExpire())
101   Возвращает NeverExpireSeconds
106 Возвращает GetTimeoutSeconds() - GetElapsedSeconds()
```

<a id="sym-1227555"></a>

## UE::FTimeout::GetTimeoutSeconds

Source/Runtime/Core/Public/Misc/Timeout.h, строка 110 · function

```
double UE::FTimeout::GetTimeoutSeconds() const
```

Возвращает результат FPlatformTime::ToSeconds64 с аргументами TimeoutCycles. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает FPlatformTime::ToSeconds64(TimeoutCycles)
```

<a id="sym-1227556"></a>

## UE::FTimeout::SetTimeoutSeconds

Source/Runtime/Core/Public/Misc/Timeout.h, строка 116 · function

```
void UE::FTimeout::SetTimeoutSeconds(double TimeoutSeconds)
```

AST · строки 116–126

```
118 Если (TimeoutSeconds <= 0.0)
120   Вызывает SetToExpired()
122 Иначе
124   Записывает в TimeoutCycles значение FPlatformTime::SecondsToCycles64(TimeoutSeconds)
```

<a id="sym-1227557"></a>

## UE::FTimeout::ModifyTimeoutSeconds

Source/Runtime/Core/Public/Misc/Timeout.h, строка 129 · function

```
void UE::FTimeout::ModifyTimeoutSeconds(double DeltaTimeoutSeconds)
```

AST · строки 129–152

```
131 Если (IsAlwaysExpired() || WillNeverExpire())
133   Завершает вызов без значения
136 Если (DeltaTimeoutSeconds >= 0.0)
138   Обновляет TimeoutCycles операцией += с FPlatformTime::SecondsToCycles64(DeltaTimeoutSeconds)
140 Иначе
142   Объявляет — uint64 RemovedCycles = FPlatformTime::SecondsToCycles64(-DeltaTimeoutSeconds);
143   Если (RemovedCycles >= TimeoutCycles)
145     Вызывает SetToExpired()
147   Иначе
149     Обновляет TimeoutCycles операцией -= с RemovedCycles
```

<a id="sym-1227558"></a>

## UE::FTimeout::FTimeout

Source/Runtime/Core/Public/Misc/Timeout.h, строка 158 · function

```
UE::FTimeout::FTimeout(FTimespan TimeoutValue)
```

AST · строки 158–169

```
159 Инициализирует — : StartCycles(FPlatformTime::Cycles64())
161 Если (TimeoutValue == FTimespan::MaxValue())
163   Записывает в TimeoutCycles значение NeverExpireCycles
165 Иначе
167   Вызывает SetTimeoutSeconds(TimeoutValue.GetTotalSeconds())
```

<a id="sym-1227559"></a>

## UE::FTimeout::GetElapsedTime

Source/Runtime/Core/Public/Misc/Timeout.h, строка 172 · function

```
FTimespan UE::FTimeout::GetElapsedTime() const
```

AST · строки 172–175

```
174 Возвращает FTimespan::FromSeconds(GetElapsedSeconds())
```

<a id="sym-1227560"></a>

## UE::FTimeout::GetRemainingTime

Source/Runtime/Core/Public/Misc/Timeout.h, строка 178 · function

```
FTimespan UE::FTimeout::GetRemainingTime() const
```

AST · строки 178–186

```
180 Если (WillNeverExpire())
182   Возвращает FTimespan::MaxValue()
185 Возвращает FTimespan::FromSeconds(GetRemainingSeconds())
```

<a id="sym-1227561"></a>

## UE::FTimeout::GetTimeoutValue

Source/Runtime/Core/Public/Misc/Timeout.h, строка 189 · function

```
FTimespan UE::FTimeout::GetTimeoutValue() const
```

AST · строки 189–197

```
191 Если (WillNeverExpire())
193   Возвращает FTimespan::MaxValue()
196 Возвращает FTimespan::FromSeconds(GetTimeoutSeconds())
```

<a id="sym-1227562"></a>

## UE::FTimeout::GetRemainingRoundedUpMilliseconds

Source/Runtime/Core/Public/Misc/Timeout.h, строка 203 · function

```
uint32 UE::FTimeout::GetRemainingRoundedUpMilliseconds() const
```

AST · строки 203–214

```
205 Если (WillNeverExpire())
207   Возвращает MAX_uint32
210 Объявляет — int64 RemainingTicks = GetRemainingTime().GetTicks();
211 Объявляет — int64 RemainingMsecs = FMath::DivideAndRoundUp(RemainingTicks, ETimespan::TicksPerMillisecond);
212 Объявляет — int64 RemainingMsecsClamped = FMath::Clamp<int64>(RemainingMsecs, 0, MAX_uint32);
213 Возвращает (uint32)RemainingMsecsClamped
```

<a id="sym-1227563"></a>

## UE::operator ==

Source/Runtime/Core/Public/Misc/Timeout.h, строка 216 · function

```
bool UE::operator ==(FTimeout Left,FTimeout Right)
```

AST · строки 216–222

```
220 Возвращает Left.TimeoutCycles == Right.TimeoutCycles && (Left.WillNeverExpire() || Left.IsAlwaysExpired() || Left.StartCycles == Right.StartCycles)
```

<a id="sym-1227564"></a>

## UE::operator !=

Source/Runtime/Core/Public/Misc/Timeout.h, строка 224 · function

```
bool UE::operator !=(FTimeout Left,FTimeout Right)
```

AST · строки 224–227

```
226 Возвращает !operator==(Left, Right)
```

<a id="sym-1227565"></a>

## UE::FTimeout::FTimeout

Source/Runtime/Core/Public/Misc/Timeout.h, строка 230 · function

```
UE::FTimeout::FTimeout(uint64 StartValue,uint64 TimeoutValue)
```

AST · строки 230–234

```
231 Инициализирует — : StartCycles(StartValue) , TimeoutCycles(TimeoutValue)
233 Пустое тело функции.
```

<a id="sym-1227566"></a>

## FTimespan::FTimespan

Source/Runtime/Core/Public/Misc/Timespan.h, строка 80 · function

```
FTimespan::FTimespan()
```

AST · строки 80–82

```
81 Инициализирует — : Ticks(0)
82 Пустое тело функции.
```

<a id="sym-1227567"></a>

## FTimespan::FTimespan

Source/Runtime/Core/Public/Misc/Timespan.h, строка 92 · function

```
FTimespan::FTimespan(int64 InTicks)
```

AST · строки 92–96

```
93 Инициализирует — : Ticks(InTicks)
95 Вызывает check((InTicks >= ETimespan::MinTicks) && (InTicks <= ETimespan::MaxTicks))
```

<a id="sym-1227568"></a>

## FTimespan::FTimespan

Source/Runtime/Core/Public/Misc/Timespan.h, строка 108 · function

```
FTimespan::FTimespan(int32 Hours,int32 Minutes,int32 Seconds)
```

Передаёт управление Assign с аргументами 0, Hours, Minutes, Seconds, 0. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает Assign(0, Hours, Minutes, Seconds, 0)
```

<a id="sym-1227569"></a>

## FTimespan::FTimespan

Source/Runtime/Core/Public/Misc/Timespan.h, строка 124 · function

```
FTimespan::FTimespan(int32 Days,int32 Hours,int32 Minutes,int32 Seconds)
```

Передаёт управление Assign с аргументами Days, Hours, Minutes, Seconds, 0. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает Assign(Days, Hours, Minutes, Seconds, 0)
```

<a id="sym-1227570"></a>

## FTimespan::FTimespan

Source/Runtime/Core/Public/Misc/Timespan.h, строка 138 · function

```
FTimespan::FTimespan(int32 Days,int32 Hours,int32 Minutes,int32 Seconds,int32 FractionNano)
```

Передаёт управление Assign с аргументами Days, Hours, Minutes, Seconds, FractionNano. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает Assign(Days, Hours, Minutes, Seconds, FractionNano)
```

<a id="sym-1227571"></a>

## FTimespan::operator +

Source/Runtime/Core/Public/Misc/Timespan.h, строка 150 · function

```
FTimespan FTimespan::operator +(const FTimespan & Other) const
```

Возвращает результат FTimespan с аргументами Ticks + Other.Ticks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает FTimespan(Ticks + Other.Ticks)
```

<a id="sym-1227572"></a>

## FTimespan::operator +=

Source/Runtime/Core/Public/Misc/Timespan.h, строка 160 · function

```
FTimespan & FTimespan::operator +=(const FTimespan & Other)
```

Границы Ctags · строки 160–164

```
162 Обновляет Ticks операцией += с Other.Ticks
163 Возвращает *this
```

<a id="sym-1227573"></a>

## FTimespan::operator -

Source/Runtime/Core/Public/Misc/Timespan.h, строка 173 · function

```
FTimespan FTimespan::operator -() const
```

Возвращает результат FTimespan с аргументами -Ticks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает FTimespan(-Ticks)
```

<a id="sym-1227574"></a>

## FTimespan::operator -

Source/Runtime/Core/Public/Misc/Timespan.h, строка 184 · function

```
FTimespan FTimespan::operator -(const FTimespan & Other) const
```

Возвращает результат FTimespan с аргументами Ticks - Other.Ticks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает FTimespan(Ticks - Other.Ticks)
```

<a id="sym-1227575"></a>

## FTimespan::operator -=

Source/Runtime/Core/Public/Misc/Timespan.h, строка 195 · function

```
FTimespan & FTimespan::operator -=(const FTimespan & Other)
```

Границы Ctags · строки 195–199

```
197 Обновляет Ticks операцией -= с Other.Ticks
198 Возвращает *this
```

<a id="sym-1227576"></a>

## FTimespan::operator *

Source/Runtime/Core/Public/Misc/Timespan.h, строка 207 · function

```
FTimespan FTimespan::operator *(double Scalar) const
```

AST · строки 207–210

```
209 Возвращает FTimespan((int64)((double)Ticks * Scalar))
```

<a id="sym-1227577"></a>

## FTimespan::operator *=

Source/Runtime/Core/Public/Misc/Timespan.h, строка 218 · function

```
FTimespan & FTimespan::operator *=(double Scalar)
```

Границы Ctags · строки 218–222

```
220 Записывает в Ticks значение (int64)((double)Ticks * Scalar)
221 Возвращает *this
```

<a id="sym-1227578"></a>

## FTimespan::operator /

Source/Runtime/Core/Public/Misc/Timespan.h, строка 230 · function

```
FTimespan FTimespan::operator /(double Scalar) const
```

AST · строки 230–233

```
232 Возвращает FTimespan((int64)((double)Ticks / Scalar))
```

<a id="sym-1227579"></a>

## FTimespan::operator /=

Source/Runtime/Core/Public/Misc/Timespan.h, строка 241 · function

```
FTimespan & FTimespan::operator /=(double Scalar)
```

Границы Ctags · строки 241–245

```
243 Записывает в Ticks значение (int64)((double)Ticks / Scalar)
244 Возвращает *this
```

<a id="sym-1227580"></a>

## FTimespan::operator %

Source/Runtime/Core/Public/Misc/Timespan.h, строка 253 · function

```
FTimespan FTimespan::operator %(const FTimespan & Other) const
```

Возвращает результат FTimespan с аргументами Ticks % Other.Ticks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает FTimespan(Ticks % Other.Ticks)
```

<a id="sym-1227581"></a>

## FTimespan::operator %=

Source/Runtime/Core/Public/Misc/Timespan.h, строка 264 · function

```
FTimespan & FTimespan::operator %=(const FTimespan & Other)
```

Границы Ctags · строки 264–268

```
266 Записывает в Ticks значение Ticks % Other.Ticks
267 Возвращает *this
```

<a id="sym-1227582"></a>

## FTimespan::operator ==

Source/Runtime/Core/Public/Misc/Timespan.h, строка 276 · function

```
bool FTimespan::operator ==(const FTimespan & Other) const
```

AST · строки 276–279

```
278 Возвращает (Ticks == Other.Ticks)
```

<a id="sym-1227583"></a>

## FTimespan::operator !=

Source/Runtime/Core/Public/Misc/Timespan.h, строка 287 · function

```
bool FTimespan::operator !=(const FTimespan & Other) const
```

AST · строки 287–290

```
289 Возвращает (Ticks != Other.Ticks)
```

<a id="sym-1227584"></a>

## FTimespan::operator >

Source/Runtime/Core/Public/Misc/Timespan.h, строка 298 · function

```
bool FTimespan::operator >(const FTimespan & Other) const
```

AST · строки 298–301

```
300 Возвращает (Ticks > Other.Ticks)
```

<a id="sym-1227585"></a>

## FTimespan::operator >=

Source/Runtime/Core/Public/Misc/Timespan.h, строка 309 · function

```
bool FTimespan::operator >=(const FTimespan & Other) const
```

AST · строки 309–312

```
311 Возвращает (Ticks >= Other.Ticks)
```

<a id="sym-1227586"></a>

## FTimespan::operator <

Source/Runtime/Core/Public/Misc/Timespan.h, строка 320 · function

```
bool FTimespan::operator <(const FTimespan & Other) const
```

AST · строки 320–323

```
322 Возвращает (Ticks < Other.Ticks)
```

<a id="sym-1227587"></a>

## FTimespan::operator <=

Source/Runtime/Core/Public/Misc/Timespan.h, строка 331 · function

```
bool FTimespan::operator <=(const FTimespan & Other) const
```

AST · строки 331–334

```
333 Возвращает (Ticks <= Other.Ticks)
```

<a id="sym-1227588"></a>

## FTimespan::ExportTextItem

Source/Runtime/Core/Public/Misc/Timespan.h, строка 349 · prototype

```
bool FTimespan::ExportTextItem(FString & ValueStr,FTimespan const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200749)

Комментарий исходника

```
Export this time span value to a string.

@param ValueStr Will hold the string value.
@param DefaultValue The default value.
@param Parent Not used.
@param PortFlags Not used.
@param ExportRootScope Not used.
@return true on success, false otherwise.
@see ImportTextItem
```

<a id="sym-1227589"></a>

## FTimespan::GetDays

Source/Runtime/Core/Public/Misc/Timespan.h, строка 356 · function

```
int32 FTimespan::GetDays() const
```

AST · строки 356–359

```
358 Возвращает (int32)(Ticks / ETimespan::TicksPerDay)
```

<a id="sym-1227590"></a>

## FTimespan::GetDuration

Source/Runtime/Core/Public/Misc/Timespan.h, строка 369 · function

```
FTimespan FTimespan::GetDuration()
```

Возвращает результат FTimespan с аргументами Ticks >= 0 ? Ticks : -Ticks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–372

```
371 Возвращает FTimespan(Ticks >= 0 ? Ticks : -Ticks)
```

<a id="sym-1227591"></a>

## FTimespan::GetFractionMicro

Source/Runtime/Core/Public/Misc/Timespan.h, строка 380 · function

```
int32 FTimespan::GetFractionMicro() const
```

AST · строки 380–383

```
382 Возвращает (int32)((Ticks % ETimespan::TicksPerSecond) / ETimespan::TicksPerMicrosecond)
```

<a id="sym-1227592"></a>

## FTimespan::GetFractionMilli

Source/Runtime/Core/Public/Misc/Timespan.h, строка 391 · function

```
int32 FTimespan::GetFractionMilli() const
```

AST · строки 391–394

```
393 Возвращает (int32)((Ticks % ETimespan::TicksPerSecond) / ETimespan::TicksPerMillisecond)
```

<a id="sym-1227593"></a>

## FTimespan::GetFractionNano

Source/Runtime/Core/Public/Misc/Timespan.h, строка 401 · function

```
int32 FTimespan::GetFractionNano() const
```

AST · строки 401–404

```
403 Возвращает (int32)((Ticks % ETimespan::TicksPerSecond) * ETimespan::NanosecondsPerTick)
```

<a id="sym-1227594"></a>

## FTimespan::GetFractionTicks

Source/Runtime/Core/Public/Misc/Timespan.h, строка 411 · function

```
int32 FTimespan::GetFractionTicks() const
```

AST · строки 411–414

```
413 Возвращает (int32)(Ticks % ETimespan::TicksPerSecond)
```

<a id="sym-1227595"></a>

## FTimespan::GetHours

Source/Runtime/Core/Public/Misc/Timespan.h, строка 422 · function

```
int32 FTimespan::GetHours() const
```

AST · строки 422–425

```
424 Возвращает (int32)((Ticks / ETimespan::TicksPerHour) % 24)
```

<a id="sym-1227596"></a>

## FTimespan::GetMinutes

Source/Runtime/Core/Public/Misc/Timespan.h, строка 433 · function

```
int32 FTimespan::GetMinutes() const
```

AST · строки 433–436

```
435 Возвращает (int32)((Ticks / ETimespan::TicksPerMinute) % 60)
```

<a id="sym-1227597"></a>

## FTimespan::GetSeconds

Source/Runtime/Core/Public/Misc/Timespan.h, строка 444 · function

```
int32 FTimespan::GetSeconds() const
```

AST · строки 444–447

```
446 Возвращает (int32)((Ticks / ETimespan::TicksPerSecond) % 60)
```

<a id="sym-1227598"></a>

## FTimespan::GetTicks

Source/Runtime/Core/Public/Misc/Timespan.h, строка 454 · function

```
int64 FTimespan::GetTicks() const
```

AST · строки 454–457

```
456 Возвращает Ticks
```

<a id="sym-1227599"></a>

## FTimespan::GetTotalDays

Source/Runtime/Core/Public/Misc/Timespan.h, строка 465 · function

```
double FTimespan::GetTotalDays() const
```

AST · строки 465–468

```
467 Возвращает ((double)Ticks / ETimespan::TicksPerDay)
```

<a id="sym-1227600"></a>

## FTimespan::GetTotalHours

Source/Runtime/Core/Public/Misc/Timespan.h, строка 476 · function

```
double FTimespan::GetTotalHours() const
```

AST · строки 476–479

```
478 Возвращает ((double)Ticks / ETimespan::TicksPerHour)
```

<a id="sym-1227601"></a>

## FTimespan::GetTotalMicroseconds

Source/Runtime/Core/Public/Misc/Timespan.h, строка 487 · function

```
double FTimespan::GetTotalMicroseconds() const
```

AST · строки 487–490

```
489 Возвращает ((double)Ticks / ETimespan::TicksPerMicrosecond)
```

<a id="sym-1227602"></a>

## FTimespan::GetTotalMilliseconds

Source/Runtime/Core/Public/Misc/Timespan.h, строка 498 · function

```
double FTimespan::GetTotalMilliseconds() const
```

AST · строки 498–501

```
500 Возвращает ((double)Ticks / ETimespan::TicksPerMillisecond)
```

<a id="sym-1227603"></a>

## FTimespan::GetTotalMinutes

Source/Runtime/Core/Public/Misc/Timespan.h, строка 509 · function

```
double FTimespan::GetTotalMinutes() const
```

AST · строки 509–512

```
511 Возвращает ((double)Ticks / ETimespan::TicksPerMinute)
```

<a id="sym-1227604"></a>

## FTimespan::GetTotalSeconds

Source/Runtime/Core/Public/Misc/Timespan.h, строка 520 · function

```
double FTimespan::GetTotalSeconds() const
```

AST · строки 520–523

```
522 Возвращает ((double)Ticks / ETimespan::TicksPerSecond)
```

<a id="sym-1227605"></a>

## FTimespan::ImportTextItem

Source/Runtime/Core/Public/Misc/Timespan.h, строка 535 · prototype

```
bool FTimespan::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200750)

Комментарий исходника

```
Import a time span value from a text buffer.

@param Buffer The text buffer to import from.
@param PortFlags Not used.
@param Parent Not used.
@param ErrorText The output device for error logging.
@return true on success, false otherwise.
@see ExportTextItem
```

<a id="sym-1227606"></a>

## FTimespan::IsZero

Source/Runtime/Core/Public/Misc/Timespan.h, строка 543 · function

```
bool FTimespan::IsZero() const
```

AST · строки 543–546

```
545 Возвращает (Ticks == 0LL)
```

<a id="sym-1227607"></a>

## FTimespan::Serialize

Source/Runtime/Core/Public/Misc/Timespan.h, строка 554 · prototype

```
bool FTimespan::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200751)

Комментарий исходника

```
Serialize this time span from or into the specified archive.

@param Ar The archive to serialize from or into.
@return true on success, false otherwise.
```

<a id="sym-1227608"></a>

## FTimespan::NetSerialize

Source/Runtime/Core/Public/Misc/Timespan.h, строка 559 · prototype

```
bool FTimespan::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200752)

Комментарий исходника

```
Serializes this date and time for network transmission
```

<a id="sym-1227609"></a>

## FTimespan::ToString

Source/Runtime/Core/Public/Misc/Timespan.h, строка 580 · prototype

```
FString FTimespan::ToString() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200753)

Комментарий исходника

```
Return the string representation of this time span using a default format.

The returned string has the following format:
	p[d.]hh:mm:ss.fff

Note that 'p' is the plus or minus sign, and the date component is
omitted for time spans that are shorter than one day.

Examples:
     -42.15:11:36.457 (45 days, 15 hours, 11 minutes, 36.457 seconds in the past)
     +42.15:11:36.457 (45 days, 15 hours, 11 minutes, 36.457 seconds in the future)
     +15:11:36.457 (15 hours, 11 minutes, 36.457 seconds in the future)
     +00:11:36.457 (11 minutes, 36.457 seconds in the future)
     +00:00:36.457 (36.457 seconds in the future)

@return String representation.
@see Parse
```

<a id="sym-1227610"></a>

## FTimespan::ToString

Source/Runtime/Core/Public/Misc/Timespan.h, строка 602 · prototype

```
FString FTimespan::ToString(const TCHAR * Format) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200754)

Комментарий исходника

```
Convert this time span to its string representation.

The following formatting codes are available:
	%d - prints the days component
	%D - prints the zero-padded days component (00000000..10675199)
	%h - prints the zero-padded hours component (00..23)
	%m - prints the zero-padded minutes component (00..59)
	%s - prints the zero-padded seconds component (00..59)
	%f - prints the zero-padded fractional seconds (000..999)
	%u - prints the zero-padded fractional seconds (000000..999999)
	%n - prints the zero-padded fractional seconds (000000000..999999999)

Depending on whether the time span is positive or negative, a plus or minus
sign character will always be added in front of the generated string.

@param Format The format of the returned string.
@return String representation.
@see Parse
```

<a id="sym-1227611"></a>

## FTimespan::FromDays

Source/Runtime/Core/Public/Misc/Timespan.h, строка 613 · function

```
FTimespan FTimespan::FromDays(double Days)
```

AST · строки 613–616

```
615 Возвращает FTimespan((int64)FMath::FloorToDouble(Days * ETimespan::TicksPerDay + 0.5))
```

<a id="sym-1227612"></a>

## FTimespan::FromHours

Source/Runtime/Core/Public/Misc/Timespan.h, строка 625 · function

```
FTimespan FTimespan::FromHours(double Hours)
```

AST · строки 625–628

```
627 Возвращает FTimespan((int64)FMath::FloorToDouble(Hours * ETimespan::TicksPerHour + 0.5))
```

<a id="sym-1227613"></a>

## FTimespan::FromMicroseconds

Source/Runtime/Core/Public/Misc/Timespan.h, строка 637 · function

```
FTimespan FTimespan::FromMicroseconds(double Microseconds)
```

AST · строки 637–640

```
639 Возвращает FTimespan((int64)FMath::FloorToDouble(Microseconds * ETimespan::TicksPerMicrosecond + 0.5))
```

<a id="sym-1227614"></a>

## FTimespan::FromMilliseconds

Source/Runtime/Core/Public/Misc/Timespan.h, строка 649 · function

```
FTimespan FTimespan::FromMilliseconds(double Milliseconds)
```

AST · строки 649–652

```
651 Возвращает FTimespan((int64)FMath::FloorToDouble(Milliseconds * ETimespan::TicksPerMillisecond + 0.5))
```

<a id="sym-1227615"></a>

## FTimespan::FromMinutes

Source/Runtime/Core/Public/Misc/Timespan.h, строка 661 · function

```
FTimespan FTimespan::FromMinutes(double Minutes)
```

AST · строки 661–664

```
663 Возвращает FTimespan((int64)FMath::FloorToDouble(Minutes * ETimespan::TicksPerMinute + 0.5))
```

<a id="sym-1227616"></a>

## FTimespan::FromSeconds

Source/Runtime/Core/Public/Misc/Timespan.h, строка 673 · function

```
FTimespan FTimespan::FromSeconds(double Seconds)
```

AST · строки 673–676

```
675 Возвращает FTimespan((int64)FMath::FloorToDouble(Seconds * ETimespan::TicksPerSecond + 0.5))
```

<a id="sym-1227617"></a>

## FTimespan::MaxValue

Source/Runtime/Core/Public/Misc/Timespan.h, строка 686 · function

```
FTimespan FTimespan::MaxValue()
```

Возвращает результат FTimespan с аргументами ETimespan::MaxTicks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 686–689

```
688 Возвращает FTimespan(ETimespan::MaxTicks)
```

<a id="sym-1227618"></a>

## FTimespan::MinValue

Source/Runtime/Core/Public/Misc/Timespan.h, строка 699 · function

```
FTimespan FTimespan::MinValue()
```

Возвращает результат FTimespan с аргументами ETimespan::MinTicks. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 699–702

```
701 Возвращает FTimespan(ETimespan::MinTicks)
```

<a id="sym-1227619"></a>

## FTimespan::Parse

Source/Runtime/Core/Public/Misc/Timespan.h, строка 720 · prototype

```
bool FTimespan::Parse(const FString & TimespanString,FTimespan & OutTimespan)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200755)

Комментарий исходника

```
Convert a string to a time span.

The string must be in one of the following formats:
   p[d.]hh::mm::ss.fff
   p[d.]hh::mm::ss.uuuuuu
   p[d.]hh::mm::ss.nnnnnnnnn

Note that 'p' is the plus or minus sign, and the date component may be
omitted for time spans that are shorter than one day.

@param TimespanString The string to convert.
@param OutTimespan Will contain the parsed time span.
@return true if the string was converted successfully, false otherwise.
@see ToString
```

<a id="sym-1227620"></a>

## FTimespan::Ratio

Source/Runtime/Core/Public/Misc/Timespan.h, строка 729 · function

```
double FTimespan::Ratio(FTimespan Dividend,FTimespan Divisor)
```

AST · строки 729–737

```
731 Если (Divisor == FTimespan::Zero())
733   Возвращает 0.0
736 Возвращает (double)Dividend.GetTicks() / (double)Divisor.GetTicks()
```

<a id="sym-1227621"></a>

## FTimespan::Zero

Source/Runtime/Core/Public/Misc/Timespan.h, строка 747 · function

```
FTimespan FTimespan::Zero()
```

Возвращает результат FTimespan с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–750

```
749 Возвращает FTimespan(0)
```

<a id="sym-1227622"></a>

## FTimespan::Assign

Source/Runtime/Core/Public/Misc/Timespan.h, строка 784 · prototype

```
void FTimespan::Assign(int32 Days,int32 Hours,int32 Minutes,int32 Seconds,int32 FractionNano)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200758)

Комментарий исходника

```
Assign the specified components to this time span.

@param Days The days component.
@param Hours The hours component.
@param Minutes The minutes component.
@param Seconds The seconds component.
@param FractionNano The fractional seconds (in nanosecond resolution).
```

<a id="sym-1227623"></a>

## TIntervalTraits::Max

Source/Runtime/Core/Public/Misc/Timespan.h, строка 798 · function

```
FTimespan TIntervalTraits::Max()
```

Возвращает результат FTimespan::MaxValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 798–801

```
800 Возвращает FTimespan::MaxValue()
```

<a id="sym-1227624"></a>

## TIntervalTraits::Lowest

Source/Runtime/Core/Public/Misc/Timespan.h, строка 803 · function

```
FTimespan TIntervalTraits::Lowest()
```

Возвращает результат FTimespan::MinValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 803–806

```
805 Возвращает FTimespan::MinValue()
```

<a id="sym-1227625"></a>

## operator *

Source/Runtime/Core/Public/Misc/Timespan.h, строка 815 · function

```
FTimespan operator *(float Scalar,const FTimespan & Timespan)
```

AST с фрагментами · строки 815–818

```
817 Возвращает Timespan.operator*(Scalar)
```

<a id="sym-1227626"></a>

## FTrackedActivity::FTrackedActivity

Source/Runtime/Core/Public/Misc/TrackedActivity.h, строка 52 · prototype

```
FTrackedActivity::FTrackedActivity(const TCHAR * Name,const TCHAR * Status=TEXT (""),ELight Light=ELight::None,EType Type=EType::Activity,int32 SortValue=100)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200772)

Комментарий исходника

```
Ctor
@param Name Name of tracked activity
@param Status Initial status of tracked activity
@param Light for the activity. Will show as a dot in front of activity in console
@param Type Decides where activity information show in console. Activity is to the left, Info to the right
@param SortValue Decides in what order within type the activity will show in console. Lower value means earlier
```

<a id="sym-1227627"></a>

## FTrackedActivity::~FTrackedActivity

Source/Runtime/Core/Public/Misc/TrackedActivity.h, строка 55 · prototype

```
FTrackedActivity::~FTrackedActivity()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200773)

Комментарий исходника

```
Dtor
```

<a id="sym-1227628"></a>

## FTrackedActivity::Push

Source/Runtime/Core/Public/Misc/TrackedActivity.h, строка 62 · prototype

```
uint32 FTrackedActivity::Push(const TCHAR * Status,bool bShowParent=false,ELight Light=ELight::Inherit)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200774)

Комментарий исходника

```
Pushes new status on to tracked activity, will require a pop to get back to previous status
ShowParent can be used to make sure Status of parent is visible in front of status of pushed scope.
```

<a id="sym-1227629"></a>

## FTrackedActivity::Pop

Source/Runtime/Core/Public/Misc/TrackedActivity.h, строка 63 · prototype

```
void FTrackedActivity::Pop()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200775)

<a id="sym-1227630"></a>

## FTrackedActivity::Update

Source/Runtime/Core/Public/Misc/TrackedActivity.h, строка 66 · prototype

```
void FTrackedActivity::Update(const TCHAR * Status,uint32 Index=~0u)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200776)

Комментарий исходника

```
Updates status. If Index is ~0u entry at top of stack will be updated (which is the one showing)
```

<a id="sym-1227631"></a>

## FTrackedActivity::Update

Source/Runtime/Core/Public/Misc/TrackedActivity.h, строка 67 · prototype

```
void FTrackedActivity::Update(const TCHAR * Status,ELight Light,uint32 Index=~0u)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200777)

<a id="sym-1227632"></a>

## FTrackedActivity::Update

Source/Runtime/Core/Public/Misc/TrackedActivity.h, строка 68 · prototype

```
void FTrackedActivity::Update(ELight Light,uint32 Index=~0u)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200778)

<a id="sym-1227633"></a>

## FTrackedActivity::GetEngineActivity

Source/Runtime/Core/Public/Misc/TrackedActivity.h, строка 75 · prototype

```
FTrackedActivity & FTrackedActivity::GetEngineActivity()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200779)

Комментарий исходника

```
Process Engine Activity. General status of the Engine. Used by Engine initialization etc.
By default, status light will stay yellow until main threads hits Tick update, then it turns green.
```

<a id="sym-1227634"></a>

## FTrackedActivity::GetIOActivity

Source/Runtime/Core/Public/Misc/TrackedActivity.h, строка 78 · prototype

```
FTrackedActivity & FTrackedActivity::GetIOActivity()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200780)

Комментарий исходника

```
I/O Activity.Shows current I / O operation.If plugin / game have their own I / O, scopes will need to be manually added
```

<a id="sym-1227635"></a>

## FTrackedActivity::TraverseActivities

Source/Runtime/Core/Public/Misc/TrackedActivity.h, строка 95 · prototype

```
void FTrackedActivity::TraverseActivities(const TFunction<void (const FInfo & Info)> & Func)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200783)

Комментарий исходника

```
Traverses all FTrackedActivities in the order they were added.
```

<a id="sym-1227636"></a>

## FTrackedActivity::RegisterEventListener

Source/Runtime/Core/Public/Misc/TrackedActivity.h, строка 110 · prototype

```
void FTrackedActivity::RegisterEventListener(TUniqueFunction<void (EEvent Event,const FInfo & Info)> && Func,uint32 MaxDepth=~0u)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200781)

Комментарий исходника

```
Register listener that can track adds, removes and changes when they happen.
Listener will be called from the same thread as the event happens, so make sure listener is threadsafe.
```

<a id="sym-1227637"></a>

## FTrackedActivity::UnregisterEventListener

Source/Runtime/Core/Public/Misc/TrackedActivity.h, строка 111 · prototype

```
void FTrackedActivity::UnregisterEventListener()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200782)

<a id="sym-1227638"></a>

## FTrackedActivity::FTrackedActivity

Source/Runtime/Core/Public/Misc/TrackedActivity.h, строка 115 · prototype

```
FTrackedActivity::FTrackedActivity(const FTrackedActivity & O)
```

Явное объявление · строки 115–115

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1227639"></a>

## FTrackedActivity::operator =

Source/Runtime/Core/Public/Misc/TrackedActivity.h, строка 116 · prototype

```
FTrackedActivity & FTrackedActivity::operator =(const FTrackedActivity & O)
```

Явное объявление · строки 116–116

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1227640"></a>

## FTrackedActivityScope::FTrackedActivityScope

Source/Runtime/Core/Public/Misc/TrackedActivity.h, строка 128 · prototype

```
FTrackedActivityScope::FTrackedActivityScope(FTrackedActivity & Activity,const TCHAR * Status,bool bShowParent=false,FTrackedActivity::ELight Light=FTrackedActivity::ELight::Inherit)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200784)

<a id="sym-1227641"></a>

## FTrackedActivityScope::~FTrackedActivityScope

Source/Runtime/Core/Public/Misc/TrackedActivity.h, строка 129 · prototype

```
FTrackedActivityScope::~FTrackedActivityScope()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200785)

<a id="sym-1227642"></a>

## FTransactionallySafeRWLock::ReadLock

Source/Runtime/Core/Public/Misc/TransactionallySafeRWLock.h, строка 25 · function

```
UE_REWRITE void FTransactionallySafeRWLock::ReadLock()
```

Передаёт управление Super::LockShared без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Super::LockShared()
```

<a id="sym-1227643"></a>

## FTransactionallySafeRWLock::ReadUnlock

Source/Runtime/Core/Public/Misc/TransactionallySafeRWLock.h, строка 30 · function

```
UE_REWRITE void FTransactionallySafeRWLock::ReadUnlock()
```

Передаёт управление Super::UnlockShared без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает Super::UnlockShared()
```

<a id="sym-1227644"></a>

## FTransactionallySafeRWLock::WriteLock

Source/Runtime/Core/Public/Misc/TransactionallySafeRWLock.h, строка 35 · function

```
UE_REWRITE void FTransactionallySafeRWLock::WriteLock()
```

Передаёт управление Super::Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает Super::Lock()
```

<a id="sym-1227645"></a>

## FTransactionallySafeRWLock::WriteUnlock

Source/Runtime/Core/Public/Misc/TransactionallySafeRWLock.h, строка 40 · function

```
UE_REWRITE void FTransactionallySafeRWLock::WriteUnlock()
```

Передаёт управление Super::Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает Super::Unlock()
```

<a id="sym-1227646"></a>

## FTransactionallySafeRWLock::TryReadLock

Source/Runtime/Core/Public/Misc/TransactionallySafeRWLock.h, строка 45 · function

```
UE_REWRITE bool FTransactionallySafeRWLock::TryReadLock()
```

Возвращает результат Super::TryLockShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает Super::TryLockShared()
```

<a id="sym-1227647"></a>

## FTransactionallySafeRWLock::TryWriteLock

Source/Runtime/Core/Public/Misc/TransactionallySafeRWLock.h, строка 50 · function

```
UE_REWRITE bool FTransactionallySafeRWLock::TryWriteLock()
```

Возвращает результат Super::TryLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает Super::TryLock()
```

<a id="sym-1227648"></a>

## TransformUtilities::GetRoundedTransformCRC32

Source/Runtime/Core/Public/Misc/TransformUtilities.h, строка 9 · prototype

```
uint32 TransformUtilities::GetRoundedTransformCRC32(const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200786)

<a id="sym-1227649"></a>

## TTypeContainer::IInstanceProvider::~IInstanceProvider

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 74 · prototype

```
TTypeContainer::IInstanceProvider::~IInstanceProvider()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1227650"></a>

## TTypeContainer::IInstanceProvider::GetInstance

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 81 · prototype

```
TSharedPtr<void,Mode> TTypeContainer::IInstanceProvider::GetInstance()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1227651"></a>

## TTypeContainer::TFunctionInstanceProvider::TFunctionInstanceProvider

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 89 · function

```
TTypeContainer::TFunctionInstanceProvider::TFunctionInstanceProvider(TFunction<TSharedPtr<void,Mode> ()> && InCreateFunc)
```

AST · строки 89–91

```
90 Инициализирует — : CreateFunc(MoveTemp(InCreateFunc))
91 Пустое тело функции.
```

<a id="sym-1227652"></a>

## TTypeContainer::TFunctionInstanceProvider::~TFunctionInstanceProvider

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 93 · prototype

```
TTypeContainer::TFunctionInstanceProvider::~TFunctionInstanceProvider()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1227653"></a>

## TTypeContainer::TFunctionInstanceProvider::GetInstance

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 95 · function

```
TSharedPtr<void,Mode> TTypeContainer::TFunctionInstanceProvider::GetInstance()
```

Возвращает результат CreateFunc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает CreateFunc()
```

<a id="sym-1227654"></a>

## TTypeContainer::TSharedInstanceProvider::TSharedInstanceProvider

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 109 · function

```
TTypeContainer::TSharedInstanceProvider::TSharedInstanceProvider(const TSharedRef<T,Mode> & InInstance)
```

AST · строки 109–111

```
110 Инициализирует — : Instance(InInstance)
111 Пустое тело функции.
```

<a id="sym-1227655"></a>

## TTypeContainer::TSharedInstanceProvider::~TSharedInstanceProvider

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 113 · prototype

```
TTypeContainer::TSharedInstanceProvider::~TSharedInstanceProvider()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1227656"></a>

## TTypeContainer::TSharedInstanceProvider::GetInstance

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 115 · function

```
TSharedPtr<void,Mode> TTypeContainer::TSharedInstanceProvider::GetInstance()
```

AST · строки 115–118

```
117 Возвращает Instance
```

<a id="sym-1227657"></a>

## TTypeContainer::FThreadInstanceProvider::FThreadInstanceProvider

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 128 · function

```
TTypeContainer::FThreadInstanceProvider::FThreadInstanceProvider(TFunction<TSharedPtr<void,Mode> ()> && InCreateFunc)
```

AST · строки 128–131

```
129 Инициализирует — : CreateFunc(MoveTemp(InCreateFunc)) , TlsSlot(FPlatformTLS::AllocTlsSlot())
131 Пустое тело функции.
```

<a id="sym-1227658"></a>

## TTypeContainer::FThreadInstanceProvider::~FThreadInstanceProvider

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 133 · function

```
TTypeContainer::FThreadInstanceProvider::~FThreadInstanceProvider()
```

Передаёт управление FPlatformTLS::FreeTlsSlot с аргументами TlsSlot. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает FPlatformTLS::FreeTlsSlot(TlsSlot)
```

<a id="sym-1227659"></a>

## TTypeContainer::TThreadInstanceProvider::TThreadInstanceProvider

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 150 · function

```
TTypeContainer::TThreadInstanceProvider::TThreadInstanceProvider(TFunction<TSharedPtr<void,Mode> ()> && InCreateFunc)
```

AST · строки 150–152

```
151 Инициализирует — : FThreadInstanceProvider(MoveTemp(InCreateFunc))
152 Пустое тело функции.
```

<a id="sym-1227660"></a>

## TTypeContainer::TThreadInstanceProvider::~TThreadInstanceProvider

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 154 · prototype

```
TTypeContainer::TThreadInstanceProvider::~TThreadInstanceProvider()
```

Явное объявление · строки 154–154

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1227661"></a>

## TTypeContainer::TThreadInstanceProvider::GetInstance

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 156 · function

```
TSharedPtr<void,Mode> TTypeContainer::TThreadInstanceProvider::GetInstance()
```

AST · строки 156–168

```
158 Объявляет — auto TlsValue = (TlsValueType*)FPlatformTLS::GetTlsValue(this->TlsSlot);
160 Если (TlsValue == nullptr)
162   Записывает в TlsValue значение new TlsValueType(StaticCastSharedPtr<T>(this->CreateFunc()))
163   Вызывает TlsValue->Register()
164   Вызывает FPlatformTLS::SetTlsValue(this->TlsSlot, TlsValue)
167 Возвращает TlsValue->Get()
```

<a id="sym-1227662"></a>

## TTypeContainer::GetInstance

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 181 · function

```
TSharedRef<R,Mode> TTypeContainer::GetInstance() const
```

AST · строки 181–190

```
183 Объявляет — FScopeLock Lock(&CriticalSection);
185 Объявляет — const TSharedPtr<IInstanceProvider>& Provider = Providers.FindRef(TNameOf<R>::GetName());
186 Вызывает check(Provider.IsValid())
188 Возвращает StaticCastSharedPtr<R>(Provider->GetInstance()).ToSharedRef()
```

<a id="sym-1227663"></a>

## TTypeContainer::GetInstanceRef

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 203 · function

```
TSharedRef<R,Mode> TTypeContainer::GetInstanceRef() const
```

AST · строки 203–206

```
205 Возвращает GetInstance<R>().ToSharedRef()
```

<a id="sym-1227664"></a>

## TTypeContainer::IsRegistered

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 215 · function

```
bool TTypeContainer::IsRegistered() const
```

AST · строки 215–221

```
217 Объявляет — FScopeLock Lock(&CriticalSection);
219 Возвращает Providers.Contains(TNameOf<R>::GetName())
```

<a id="sym-1227665"></a>

## TTypeContainer::RegisterClass

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 233 · function

```
void TTypeContainer::RegisterClass(ETypeContainerScope Scope=ETypeContainerScope::Process)
```

AST · строки 233–271

```
235 Операция — static_assert(TPointerIsConvertibleFromTo<T, R>::Value, "T must implement R");
237 Объявляет — TSharedPtr<IInstanceProvider> Provider;
239 Выбор ветви — switch(Scope)
241   Ветка ETypeContainerScope::Instance
242     Записывает в Provider значение MakeShareable( new TFunctionInstanceProvider<T>( [this]() -> TSharedPtr<void, Mode> { return MakeShareable(new T(GetInstance<P>()...)); } ) )
249     Выходит из ближайшего цикла или switch — break;
251   Ветка ETypeContainerScope::Thread
252     Записывает в Provider значение MakeShareable( new TThreadInstanceProvider<T>( [this]() -> TSharedPtr<void, Mode> { return MakeShareable(new T(GetInstance<P>()...)); } ) )
259     Выходит из ближайшего цикла или switch — break;
261   Ветка default
262     Записывает в Provider значение MakeShareable( new TSharedInstanceProvider<T>( MakeShareable(new T(GetInstance<P>()...)) ) )
267     Выходит из ближайшего цикла или switch — break;
270 Вызывает AddProvider(TNameOf<R>::GetName(), Provider)
```

<a id="sym-1227666"></a>

## TTypeContainer::RegisterClass::__anon9bc9def40102

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 244 · function

```
TSharedPtr<void,Mode> TTypeContainer::RegisterClass::__anon9bc9def40102()
```

Лямбда AST · строки 244–246

```
244 Захват лямбды — [this]
245 Возвращает MakeShareable(new T(GetInstance<P>()...))
```

<a id="sym-1227667"></a>

## TTypeContainer::RegisterClass::__anon9bc9def40202

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 254 · function

```
TSharedPtr<void,Mode> TTypeContainer::RegisterClass::__anon9bc9def40202()
```

Лямбда AST · строки 254–256

```
254 Захват лямбды — [this]
255 Возвращает MakeShareable(new T(GetInstance<P>()...))
```

<a id="sym-1227668"></a>

## TTypeContainer::RegisterDelegate

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 282 · function

```
void TTypeContainer::RegisterDelegate(D Delegate)
```

AST · строки 282–295

```
284 Операция — static_assert(std::is_same_v<TSharedRef<R, Mode>, typename D::RetValType>, "Delegate return type must be TSharedPtr<R>");
286 Объявляет — TSharedPtr<IInstanceProvider> Provider = MakeShareable( new TFunctionInstanceProvider<R>( [this, Delegate]() -> TSharedPtr<void, Mode> { return Delegate.Execute(GetInstance<P>()...); } ) );
294 Вызывает AddProvider(TNameOf<R>::GetName(), Provider)
```

<a id="sym-1227669"></a>

## TTypeContainer::RegisterDelegate::__anon9bc9def40302

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 288 · function

```
TSharedPtr<void,Mode> TTypeContainer::RegisterDelegate::__anon9bc9def40302()
```

Лямбда AST · строки 288–290

```
288 Захват лямбды — [this, Delegate]
289 Возвращает Delegate.Execute(GetInstance<P>()...)
```

<a id="sym-1227670"></a>

## TTypeContainer::RegisterFactory

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 306 · function

```
void TTypeContainer::RegisterFactory(const TFunction<TSharedRef<R,Mode> ()> & CreateFunc)
```

AST · строки 306–317

```
308 Объявляет — TSharedPtr<IInstanceProvider> Provider = MakeShareable( new TFunctionInstanceProvider<R>( [=, this]() -> TSharedPtr<void, Mode> { return CreateFunc(); } ) );
316 Вызывает AddProvider(TNameOf<R>::GetName(), Provider)
```

<a id="sym-1227671"></a>

## TTypeContainer::RegisterFactory::__anon9bc9def40402

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 310 · function

```
TSharedPtr<void,Mode> TTypeContainer::RegisterFactory::__anon9bc9def40402()
```

Лямбда AST · строки 310–312

```
310 Захват лямбды — [=, this]
311 Возвращает CreateFunc()
```

<a id="sym-1227672"></a>

## TTypeContainer::RegisterFactory

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 329 · function

```
void TTypeContainer::RegisterFactory(const TFunction<TSharedRef<R,Mode> (TSharedRef<P0,Mode>,TSharedRef<P,Mode>...)> & CreateFunc)
```

AST · строки 329–340

```
331 Объявляет — TSharedPtr<IInstanceProvider> Provider = MakeShareable( new TFunctionInstanceProvider<R>( [=, this]() -> TSharedPtr<void, Mode> { return CreateFunc(GetInstance<P0>(), GetInstance<P>()...); } ) );
339 Вызывает AddProvider(TNameOf<R>::GetName(), Provider)
```

<a id="sym-1227673"></a>

## TTypeContainer::RegisterFactory::__anon9bc9def40502

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 333 · function

```
TSharedPtr<void,Mode> TTypeContainer::RegisterFactory::__anon9bc9def40502()
```

Лямбда AST · строки 333–335

```
333 Захват лямбды — [=, this]
334 Возвращает CreateFunc(GetInstance<P0>(), GetInstance<P>()...)
```

<a id="sym-1227674"></a>

## TTypeContainer::RegisterFactory

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 354 · function

```
void TTypeContainer::RegisterFactory(TSharedRef<R,Mode> (* CreateFunc)(TSharedRef<P,Mode>...))
```

AST · строки 354–365

```
356 Объявляет — TSharedPtr<IInstanceProvider> Provider = MakeShareable( new TFunctionInstanceProvider<R>( [this, CreateFunc]() -> TSharedPtr<void, Mode> { return CreateFunc(GetInstance<P>()...); } ) );
364 Вызывает AddProvider(TNameOf<R>::GetName(), Provider)
```

<a id="sym-1227675"></a>

## TTypeContainer::RegisterFactory::__anon9bc9def40602

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 358 · function

```
TSharedPtr<void,Mode> TTypeContainer::RegisterFactory::__anon9bc9def40602()
```

Лямбда AST · строки 358–360

```
358 Захват лямбды — [this, CreateFunc]
359 Возвращает CreateFunc(GetInstance<P>()...)
```

<a id="sym-1227676"></a>

## TTypeContainer::RegisterInstance

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 377 · function

```
void TTypeContainer::RegisterInstance(const TSharedRef<T,Mode> & Instance)
```

AST · строки 377–382

```
379 Операция — static_assert(TPointerIsConvertibleFromTo<T, R>::Value, "T must implement R");
381 Вызывает AddProvider(TNameOf<R>::GetName(), MakeShareable(new TSharedInstanceProvider<R>(Instance)))
```

<a id="sym-1227677"></a>

## TTypeContainer::Unregister

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 391 · function

```
void TTypeContainer::Unregister()
```

AST · строки 391–397

```
393 Объявляет — FScopeLock Lock(&CriticalSection);
395 Вызывает Providers.Remove(TNameOf<R>::GetName())
```

<a id="sym-1227678"></a>

## TTypeContainer::AddProvider

Source/Runtime/Core/Public/Misc/TypeContainer.h, строка 407 · function

```
void TTypeContainer::AddProvider(const TCHAR * Name,const TSharedPtr<IInstanceProvider> & Provider)
```

AST · строки 407–413

```
409 Объявляет — FScopeLock Lock(&CriticalSection);
411 Вызывает Providers.Add(Name, Provider)
```

<a id="sym-1227679"></a>

## UE::Core::Private::ValidateUEOpsEquals

Source/Runtime/Core/Public/Misc/UEOps.h, строка 145 · function

```
bool UE::Core::Private::ValidateUEOpsEquals()
```

AST · строки 145–156

```
147 Если (CWithMismatchedConstUEOpEquals<LhsType, RhsType> || CWithMismatchedConstUEOpEquals<RhsType, LhsType>)
149   Операция — static_assert(sizeof(LhsType*) == 0, "UEOpEquals should be const and accept a const argument");
150   Возвращает false
152 Иначе
154   Возвращает true
```

<a id="sym-1227680"></a>

## UE::Core::Private::ValidateUEOpsLessAndGreater

Source/Runtime/Core/Public/Misc/UEOps.h, строка 159 · function

```
bool UE::Core::Private::ValidateUEOpsLessAndGreater()
```

AST · строки 159–185

```
161 Если (CWithMismatchedConstUEOpLess<LhsType, RhsType> || CWithMismatchedConstUEOpLess<RhsType, LhsType>)
163   Операция — static_assert(sizeof(LhsType*) == 0, "UEOpLessThan should be const and accept a const argument");
164   Возвращает false
166 Иначе
166   Если (CWithMismatchedConstUEOpGreater<LhsType, RhsType> || CWithMismatchedConstUEOpGreater<RhsType, LhsType>)
168     Операция — static_assert(sizeof(LhsType*) == 0, "UEOpGreaterThan should be const and accept a const argument");
169     Возвращает false
171   Иначе
171     Если (CWithMismatchedUEOpLess<LhsType, RhsType> || CWithMismatchedUEOpLess<RhsType, LhsType>)
173       Операция — static_assert(sizeof(LhsType*) == 0, "UEOpLessThan should be matched with UEOpGreaterThan of the same argument type");
174       Возвращает false
176     Иначе
176       Если (CWithMismatchedUEOpGreater<LhsType, RhsType> || CWithMismatchedUEOpGreater<RhsType, LhsType>)
178         Операция — static_assert(sizeof(LhsType*) == 0, "UEOpGreaterThan should be matched with UEOpLessThan of the same argument type");
179         Возвращает false
181       Иначе
183         Возвращает true
```

<a id="sym-1227681"></a>

## operator ==

Source/Runtime/Core/Public/Misc/UEOps.h, строка 209 · function

```
requires UE::Core::Private::CWithUEOpEquals<LhsType,decltype(nullptr) > UE_REWRITE bool operator ==(const LhsType & Lhs,int UE::Core::Private::FIncomplete::* Rhs)
```

AST · строки 209–219

```
211 Если (!UE::Core::Private::ValidateUEOpsEquals<LhsType, decltype(nullptr)>())
213   Возвращает false
215 Иначе
217   Возвращает Lhs.UEOpEquals(nullptr)
```

<a id="sym-1227682"></a>

## operator !=

Source/Runtime/Core/Public/Misc/UEOps.h, строка 242 · function

```
requires UE::Core::Private::CWithUEOpEquals<LhsType,decltype(nullptr) > UE_REWRITE bool operator !=(const LhsType & Lhs,int UE::Core::Private::FIncomplete::* Rhs)
```

AST · строки 242–252

```
244 Если (!UE::Core::Private::ValidateUEOpsEquals<LhsType, decltype(nullptr)>())
246   Возвращает false
248 Иначе
250   Возвращает !Lhs.UEOpEquals(nullptr)
```

<a id="sym-1227683"></a>

## operator !=

Source/Runtime/Core/Public/Misc/UEOps.h, строка 256 · function

```
requires UE::Core::Private::CWithUEOpEquals<RhsType,decltype(nullptr) > UE_REWRITE bool operator !=(int UE::Core::Private::FIncomplete::* Lhs,const RhsType & Rhs)
```

AST · строки 256–266

```
258 Если (!UE::Core::Private::ValidateUEOpsEquals<decltype(nullptr), RhsType>())
260   Возвращает false
262 Иначе
264   Возвращает !Rhs.UEOpEquals(nullptr)
```

<a id="sym-1227684"></a>

## FUProjectDictionary::FUProjectDictionary

Source/Runtime/Core/Public/Misc/UProjectInfo.h, строка 17 · prototype

```
FUProjectDictionary::FUProjectDictionary(const FString & InRootDir)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200789)

Комментарий исходника

```
Scans the engine root directory for all the known projects.
```

<a id="sym-1227685"></a>

## FUProjectDictionary::Refresh

Source/Runtime/Core/Public/Misc/UProjectInfo.h, строка 20 · prototype

```
void FUProjectDictionary::Refresh()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200790)

Комментарий исходника

```
Refreshes the list of known projects
```

<a id="sym-1227686"></a>

## FUProjectDictionary::IsForeignProject

Source/Runtime/Core/Public/Misc/UProjectInfo.h, строка 23 · prototype

```
bool FUProjectDictionary::IsForeignProject(const FString & ProjectFileName) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200791)

Комментарий исходника

```
Determines whether a project is a foreign project or not.
```

<a id="sym-1227687"></a>

## FUProjectDictionary::GetRelativeProjectPathForGame

Source/Runtime/Core/Public/Misc/UProjectInfo.h, строка 26 · prototype

```
FString FUProjectDictionary::GetRelativeProjectPathForGame(const TCHAR * GameName,const FString & BaseDir) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200792)

Комментарий исходника

```
Gets the project filename for the given game. Empty if not found.
```

<a id="sym-1227688"></a>

## FUProjectDictionary::GetProjectPathForGame

Source/Runtime/Core/Public/Misc/UProjectInfo.h, строка 29 · prototype

```
FString FUProjectDictionary::GetProjectPathForGame(const TCHAR * GameName) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200793)

Комментарий исходника

```
Gets the project filename for the given game. Empty if not found.
```

<a id="sym-1227689"></a>

## FUProjectDictionary::GetProjectPaths

Source/Runtime/Core/Public/Misc/UProjectInfo.h, строка 32 · prototype

```
TArray<FString> FUProjectDictionary::GetProjectPaths() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200794)

Комментарий исходника

```
Gets a list of all the known projects.
```

<a id="sym-1227690"></a>

## FUProjectDictionary::GetDefault

Source/Runtime/Core/Public/Misc/UProjectInfo.h, строка 35 · prototype

```
FUProjectDictionary & FUProjectDictionary::GetDefault()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200795)

Комментарий исходника

```
Gets the project dictionary for the active engine installation.
```

<a id="sym-1227691"></a>

## UE::Core::FURLRequestFilter::FURLRequestFilter

Source/Runtime/Core/Public/Misc/URLRequestFilter.h, строка 33 · prototype

```
UE::Core::FURLRequestFilter::FURLRequestFilter()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1227692"></a>

## UE::Core::FURLRequestFilter::FURLRequestFilter

Source/Runtime/Core/Public/Misc/URLRequestFilter.h, строка 46 · prototype

```
UE::Core::FURLRequestFilter::FURLRequestFilter(const TCHAR * ConfigSectionRootName,const FString & ConfigFileName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200796)

Комментарий исходника

```
Initializes the allowlist map based on ini configs. Example syntax:

[ConfigSectionRootName https]
!AllowedDomains=ClearArray
+AllowedDomains=epicgames.com

[ConfigSectionRootName http]
!AllowedDomains=ClearArray
+AllowedDomains=epicgames.com
```

<a id="sym-1227693"></a>

## UE::Core::FURLRequestFilter::FURLRequestFilter

Source/Runtime/Core/Public/Misc/URLRequestFilter.h, строка 51 · prototype

```
UE::Core::FURLRequestFilter::FURLRequestFilter(const FRequestMap & InAllowedRequests)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200797)

Комментарий исходника

```
Initializes the allowlist based on an explicit scheme/domain map
```

<a id="sym-1227694"></a>

## UE::Core::FURLRequestFilter::FURLRequestFilter

Source/Runtime/Core/Public/Misc/URLRequestFilter.h, строка 52 · prototype

```
UE::Core::FURLRequestFilter::FURLRequestFilter(FRequestMap && InAllowedRequests)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200798)

<a id="sym-1227695"></a>

## UE::Core::FURLRequestFilter::UpdateConfig

Source/Runtime/Core/Public/Misc/URLRequestFilter.h, строка 57 · prototype

```
void UE::Core::FURLRequestFilter::UpdateConfig(const TCHAR * ConfigSectionRootName,const FString & ConfigFileName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200799)

Комментарий исходника

```
Update the allow list by corresponding section in a config file
```

<a id="sym-1227696"></a>

## UE::Core::FURLRequestFilter::IsEmpty

Source/Runtime/Core/Public/Misc/URLRequestFilter.h, строка 62 · function

```
bool UE::Core::FURLRequestFilter::IsEmpty() const
```

Возвращает результат AllowedRequests.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает AllowedRequests.IsEmpty()
```

<a id="sym-1227697"></a>

## UE::Core::FURLRequestFilter::IsRequestAllowed

Source/Runtime/Core/Public/Misc/URLRequestFilter.h, строка 67 · prototype

```
bool UE::Core::FURLRequestFilter::IsRequestAllowed(FStringView InURL) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200801)

Комментарий исходника

```
Matches InURL against the configued list of allowed URL schemes and domains. Returns true if the URL is allowed.
```

<a id="sym-1227698"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 98 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 98–102

```
100 Операция — static_assert(!sizeof(T), "Variant trait must be specialized for this type.");
101 Возвращает EVariantTypes::Empty
```

<a id="sym-1227699"></a>

## FVariant::FVariant

Source/Runtime/Core/Public/Misc/Variant.h, строка 118 · function

```
FVariant::FVariant()
```

AST · строки 118–120

```
119 Инициализирует — : Type(EVariantTypes::Empty)
120 Пустое тело функции.
```

<a id="sym-1227700"></a>

## FVariant::FVariant

Source/Runtime/Core/Public/Misc/Variant.h, строка 122 · prototype

```
FVariant::FVariant(const FVariant &)
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1227701"></a>

## FVariant::operator =

Source/Runtime/Core/Public/Misc/Variant.h, строка 123 · prototype

```
FVariant & FVariant::operator =(const FVariant &)
```

Явное объявление · строки 123–123

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1227702"></a>

## FVariant::~FVariant

Source/Runtime/Core/Public/Misc/Variant.h, строка 124 · prototype

```
FVariant::~FVariant()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1227703"></a>

## FVariant::FVariant

Source/Runtime/Core/Public/Misc/Variant.h, строка 126 · function

```
FVariant::FVariant(FVariant && Other)
```

AST · строки 126–131

```
127 Инициализирует — : Type(Other.Type) , Value(MoveTemp(Other.Value))
130 Записывает в Other.Type значение EVariantTypes::Empty
```

<a id="sym-1227704"></a>

## FVariant::operator =

Source/Runtime/Core/Public/Misc/Variant.h, строка 133 · function

```
FVariant & FVariant::operator =(FVariant && Other)
```

Границы Ctags · строки 133–142

```
135 Если (&Other != this)
137   Записывает в Type значение Other.Type
138   Записывает в Value значение MoveTemp(Other.Value)
139   Записывает в Other.Type значение EVariantTypes::Empty
141 Возвращает *this
```

<a id="sym-1227705"></a>

## FVariant::FVariant

Source/Runtime/Core/Public/Misc/Variant.h, строка 150 · function

```
FVariant::FVariant(T InValue)
```

AST · строки 150–156

```
152 Объявляет — FMemoryWriter writer(Value, true);
153 Операция — writer << InValue
155 Записывает в Type значение TVariantTraits<T>::GetType()
```

<a id="sym-1227706"></a>

## FVariant::FVariant

Source/Runtime/Core/Public/Misc/Variant.h, строка 167 · function

```
FVariant::FVariant(TArray<uint8> && InArray)
```

AST · строки 167–170

```
168 Инициализирует — : Type(EVariantTypes::ByteArray) , Value(MoveTemp(InArray))
170 Пустое тело функции.
```

<a id="sym-1227707"></a>

## FVariant::FVariant

Source/Runtime/Core/Public/Misc/Variant.h, строка 171 · function

```
FVariant::FVariant(const TArray<uint8> & InArray)
```

AST · строки 171–174

```
172 Инициализирует — : Type(EVariantTypes::ByteArray) , Value(InArray)
174 Пустое тело функции.
```

<a id="sym-1227708"></a>

## FVariant::FVariant

Source/Runtime/Core/Public/Misc/Variant.h, строка 181 · function

```
FVariant::FVariant(const TCHAR * InString)
```

AST · строки 181–184

```
183 Записывает в *this значение FString(InString)
```

<a id="sym-1227709"></a>

## FVariant::operator =

Source/Runtime/Core/Public/Misc/Variant.h, строка 196 · function

```
FVariant & FVariant::operator =(T InValue)
```

Границы Ctags · строки 196–204

```
198 Объявляет — FMemoryWriter Writer(Value, true);
199 Операция — Writer << InValue
201 Записывает в Type значение TVariantTraits<T>::GetType()
203 Возвращает *this
```

<a id="sym-1227710"></a>

## FVariant::operator =

Source/Runtime/Core/Public/Misc/Variant.h, строка 216 · function

```
FVariant & FVariant::operator =(TArray<uint8> && InArray)
```

Границы Ctags · строки 216–222

```
218 Записывает в Type значение EVariantTypes::ByteArray
219 Записывает в Value значение MoveTemp(InArray)
221 Возвращает *this
```

<a id="sym-1227711"></a>

## FVariant::operator =

Source/Runtime/Core/Public/Misc/Variant.h, строка 223 · function

```
FVariant & FVariant::operator =(const TArray<uint8> & InArray)
```

Границы Ctags · строки 223–229

```
225 Записывает в Type значение EVariantTypes::ByteArray
226 Записывает в Value значение InArray
228 Возвращает *this
```

<a id="sym-1227712"></a>

## FVariant::operator =

Source/Runtime/Core/Public/Misc/Variant.h, строка 237 · function

```
FVariant & FVariant::operator =(const TCHAR * InString)
```

Границы Ctags · строки 237–242

```
239 Записывает в *this значение FString(InString)
241 Возвращает *this
```

<a id="sym-1227713"></a>

## FVariant::operator T

Source/Runtime/Core/Public/Misc/Variant.h, строка 252 · function

```
FVariant::operator T() const
```

Границы Ctags · строки 252–255

```
254 Возвращает GetValue<T>()
```

<a id="sym-1227714"></a>

## FVariant::operator ==

Source/Runtime/Core/Public/Misc/Variant.h, строка 265 · function

```
bool FVariant::operator ==(const FVariant & Other) const
```

AST · строки 265–268

```
267 Возвращает ((Type == Other.Type) && (Value == Other.Value))
```

<a id="sym-1227715"></a>

## FVariant::operator !=

Source/Runtime/Core/Public/Misc/Variant.h, строка 276 · function

```
bool FVariant::operator !=(const FVariant & Other) const
```

AST · строки 276–279

```
278 Возвращает ((Type != Other.Type) || (Value != Other.Value))
```

<a id="sym-1227716"></a>

## FVariant::Empty

Source/Runtime/Core/Public/Misc/Variant.h, строка 288 · function

```
void FVariant::Empty()
```

AST · строки 288–293

```
290 Записывает в Type значение EVariantTypes::Empty
292 Вызывает Value.Empty()
```

<a id="sym-1227717"></a>

## FVariant::IsEmpty

Source/Runtime/Core/Public/Misc/Variant.h, строка 302 · function

```
bool FVariant::IsEmpty() const
```

AST · строки 302–305

```
304 Возвращает (Type == EVariantTypes::Empty)
```

<a id="sym-1227718"></a>

## FVariant::GetBytes

Source/Runtime/Core/Public/Misc/Variant.h, строка 317 · function

```
const TArray<uint8> & FVariant::GetBytes() const
```

Границы Ctags · строки 317–320

```
319 Возвращает Value
```

<a id="sym-1227719"></a>

## FVariant::GetSize

Source/Runtime/Core/Public/Misc/Variant.h, строка 328 · function

```
int32 FVariant::GetSize() const
```

Возвращает результат Value.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает Value.Num()
```

<a id="sym-1227720"></a>

## FVariant::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 339 · function

```
EVariantTypes FVariant::GetType() const
```

AST · строки 339–342

```
341 Возвращает Type
```

<a id="sym-1227721"></a>

## FVariant::GetValue

Source/Runtime/Core/Public/Misc/Variant.h, строка 354 · function

```
T FVariant::GetValue() const
```

AST · строки 354–364

```
356 Вызывает check((Type == TVariantTraits<T>::GetType()) || ((TVariantTraits<T>::GetType() == EVariantTypes::UInt8) && (Type == EVariantTypes::Enum)))
358 Объявляет — T Result;
360 Объявляет — FMemoryReader Reader(Value, true);
361 Операция — Reader << Result
363 Возвращает Result
```

<a id="sym-1227722"></a>

## operator <<

Source/Runtime/Core/Public/Misc/Variant.h, строка 375 · function

```
FArchive & operator <<(FArchive & Ar,FVariant & Variant)
```

Границы Ctags · строки 375–378

```
377 Возвращает Ar << Variant.Type << Variant.Value
```

<a id="sym-1227723"></a>

## FVariant::GetValue

Source/Runtime/Core/Public/Misc/Variant.h, строка 403 · function

```
TArray<uint8> FVariant::GetValue() const
```

Границы Ctags · строки 403–408

```
405 Вызывает check(Type == EVariantTypes::ByteArray)
407 Возвращает Value
```

<a id="sym-1227724"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 417 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 417–417

```
417 Возвращает EVariantTypes::Ansichar
```

<a id="sym-1227725"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 424 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 424–424

```
424 Возвращает EVariantTypes::Bool
```

<a id="sym-1227726"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 431 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 431–431

```
431 Возвращает EVariantTypes::Box
```

<a id="sym-1227727"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 438 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 438–438

```
438 Возвращает EVariantTypes::BoxSphereBounds
```

<a id="sym-1227728"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 445 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 445–445

```
445 Возвращает EVariantTypes::ByteArray
```

<a id="sym-1227729"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 452 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 452–452

```
452 Возвращает EVariantTypes::Color
```

<a id="sym-1227730"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 459 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 459–459

```
459 Возвращает EVariantTypes::DateTime
```

<a id="sym-1227731"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 466 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 466–466

```
466 Возвращает EVariantTypes::Double
```

<a id="sym-1227732"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 473 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 473–473

```
473 Возвращает EVariantTypes::Enum
```

<a id="sym-1227733"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 480 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 480–480

```
480 Возвращает EVariantTypes::Float
```

<a id="sym-1227734"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 487 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 487–487

```
487 Возвращает EVariantTypes::Guid
```

<a id="sym-1227735"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 494 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 494–494

```
494 Возвращает EVariantTypes::Int8
```

<a id="sym-1227736"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 501 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 501–501

```
501 Возвращает EVariantTypes::Int16
```

<a id="sym-1227737"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 508 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 508–508

```
508 Возвращает EVariantTypes::Int32
```

<a id="sym-1227738"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 515 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 515–515

```
515 Возвращает EVariantTypes::Int64
```

<a id="sym-1227739"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 522 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 522–522

```
522 Возвращает EVariantTypes::IntPoint
```

<a id="sym-1227740"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 529 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 529–529

```
529 Возвращает EVariantTypes::IntVector
```

<a id="sym-1227741"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 536 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 536–536

```
536 Возвращает EVariantTypes::IntRect
```

<a id="sym-1227742"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 543 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 543–543

```
543 Возвращает EVariantTypes::LinearColor
```

<a id="sym-1227743"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 550 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 550–550

```
550 Возвращает EVariantTypes::Matrix
```

<a id="sym-1227744"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 557 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 557–557

```
557 Возвращает EVariantTypes::Plane
```

<a id="sym-1227745"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 564 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 564–564

```
564 Возвращает EVariantTypes::Quat
```

<a id="sym-1227746"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 571 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 571–571

```
571 Возвращает EVariantTypes::Name
```

<a id="sym-1227747"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 578 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 578–578

```
578 Возвращает EVariantTypes::RandomStream
```

<a id="sym-1227748"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 585 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 585–585

```
585 Возвращает EVariantTypes::Rotator
```

<a id="sym-1227749"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 592 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 592–592

```
592 Возвращает EVariantTypes::String
```

<a id="sym-1227750"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 599 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 599–599

```
599 Возвращает EVariantTypes::Widechar
```

<a id="sym-1227751"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 606 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 606–606

```
606 Возвращает EVariantTypes::Timespan
```

<a id="sym-1227752"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 613 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 613–613

```
613 Возвращает EVariantTypes::Transform
```

<a id="sym-1227753"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 620 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 620–620

```
620 Возвращает EVariantTypes::TwoVectors
```

<a id="sym-1227754"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 627 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 627–627

```
627 Возвращает EVariantTypes::UInt8
```

<a id="sym-1227755"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 634 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 634–634

```
634 Возвращает EVariantTypes::UInt16
```

<a id="sym-1227756"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 641 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 641–641

```
641 Возвращает EVariantTypes::UInt32
```

<a id="sym-1227757"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 648 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 648–648

```
648 Возвращает EVariantTypes::UInt64
```

<a id="sym-1227758"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 655 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 655–655

```
655 Возвращает EVariantTypes::Vector
```

<a id="sym-1227759"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 662 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 662–662

```
662 Возвращает EVariantTypes::Vector2d
```

<a id="sym-1227760"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 669 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 669–669

```
669 Возвращает EVariantTypes::Vector4
```

<a id="sym-1227761"></a>

## TVariantTraits::GetType

Source/Runtime/Core/Public/Misc/Variant.h, строка 676 · function

```
EVariantTypes TVariantTraits::GetType()
```

AST · строки 676–676

```
676 Возвращает EVariantTypes::NetworkGUID
```

<a id="sym-1227762"></a>

## FWildcardString::FWildcardString

Source/Runtime/Core/Public/Misc/WildcardString.h, строка 22 · function

```
FWildcardString::FWildcardString()
```

AST · строки 22–24

```
23 Инициализирует — : FString()
24 Пустое тело функции.
```

<a id="sym-1227763"></a>

## FWildcardString::FWildcardString

Source/Runtime/Core/Public/Misc/WildcardString.h, строка 31 · function

```
FWildcardString::FWildcardString(const FString & Pattern)
```

AST · строки 31–33

```
32 Инициализирует — : FString(Pattern)
33 Пустое тело функции.
```

<a id="sym-1227764"></a>

## FWildcardString::FWildcardString

Source/Runtime/Core/Public/Misc/WildcardString.h, строка 40 · function

```
FWildcardString::FWildcardString(const TCHAR * Pattern)
```

AST · строки 40–42

```
41 Инициализирует — : FString(Pattern)
42 Пустое тело функции.
```

<a id="sym-1227765"></a>

## FWildcardString::ContainsWildcards

Source/Runtime/Core/Public/Misc/WildcardString.h, строка 51 · function

```
bool FWildcardString::ContainsWildcards() const
```

Возвращает результат ContainsWildcards с аргументами **this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает ContainsWildcards(**this)
```

<a id="sym-1227766"></a>

## FWildcardString::IsMatch

Source/Runtime/Core/Public/Misc/WildcardString.h, строка 62 · function

```
bool FWildcardString::IsMatch(const TCHAR * Input) const
```

Возвращает результат IsMatch с аргументами **this, Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает IsMatch(**this, Input)
```

<a id="sym-1227767"></a>

## FWildcardString::IsMatch

Source/Runtime/Core/Public/Misc/WildcardString.h, строка 73 · function

```
bool FWildcardString::IsMatch(const FString & Input) const
```

Возвращает результат IsMatch с аргументами **this, *Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает IsMatch(**this, *Input)
```

<a id="sym-1227768"></a>

## FWildcardString::ContainsWildcards

Source/Runtime/Core/Public/Misc/WildcardString.h, строка 86 · prototype

```
bool FWildcardString::ContainsWildcards(const TCHAR * Pattern)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200805)

Комментарий исходника

```
Checks whether the specified pattern contains wild card characters.

@param Pattern The string to check.
@return true if the string contains wild cards, false otherwise.
```

<a id="sym-1227769"></a>

## FWildcardString::IsMatch

Source/Runtime/Core/Public/Misc/WildcardString.h, строка 94 · prototype

```
bool FWildcardString::IsMatch(const TCHAR * Pattern,const TCHAR * Input)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200806)

Комментарий исходника

```
Non-recursive wild card string matching algorithm.

@param Pattern The pattern to match.
@param Input The input string to check.
```

<a id="sym-1227770"></a>

## FWildcardString::IsMatchSubstring

Source/Runtime/Core/Public/Misc/WildcardString.h, строка 104 · prototype

```
bool FWildcardString::IsMatchSubstring(const TCHAR * Pattern,const TCHAR * Input,const TCHAR * InputEnd,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200807)

Комментарий исходника

```
As IsMatch, except can accept the end of the input string in order to facilitate
FStringView usage.

if ESearchCase::IgnoreCase is used, the pattern and input are ToLower()d before
comparison (note - does not apply locale and just uses c runtime style tolower)
```

<a id="sym-1227771"></a>

## UE::Core::Private::TIteratorTuple::operator *

Source/Runtime/Core/Public/Misc/Zip.h, строка 22 · function

```
decltype(auto) UE::Core::Private::TIteratorTuple::operator *() const
```

AST · строки 22–30

```
24 Возвращает this->Iterators.ApplyAfter( [](const auto&... Iters) { return TTuple<decltype(*Iters)...>(*Iters...); } )
```

<a id="sym-1227772"></a>

## UE::Core::Private::TIteratorTuple::operator *::__anon84db91a20102

Source/Runtime/Core/Public/Misc/Zip.h, строка 26 · function

```
UE::Core::Private::TIteratorTuple::operator *::__anon84db91a20102(const auto&... Iters)
```

Лямбда AST · строки 26–28

```
25 Захват лямбды — []
27 Возвращает TTuple<decltype(*Iters)...>(*Iters...)
```

<a id="sym-1227773"></a>

## UE::Core::Private::TIteratorTuple::operator ++

Source/Runtime/Core/Public/Misc/Zip.h, строка 32 · function

```
TIteratorTuple & UE::Core::Private::TIteratorTuple::operator ++()
```

Границы Ctags · строки 32–36

```
34 Вызывает VisitTupleElements([](auto& Iters){ ++Iters; }, this->Iterators)
35 Возвращает *this
```

<a id="sym-1227774"></a>

## UE::Core::Private::TIteratorTuple::operator ++::__anon84db91a20202

Source/Runtime/Core/Public/Misc/Zip.h, строка 34 · function

```
UE::Core::Private::TIteratorTuple::operator ++::__anon84db91a20202(auto& Iters)
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — []
34 Операция — ++Iters
```

<a id="sym-1227775"></a>

## UE::Core::Private::TIteratorTuple::operator ++

Source/Runtime/Core/Public/Misc/Zip.h, строка 38 · function

```
TIteratorTuple UE::Core::Private::TIteratorTuple::operator ++(int)
```

AST · строки 38–43

```
40 Объявляет — TIteratorTuple Result = *this;
41 Вызывает VisitTupleElements([](auto& Iters) { ++Iters; }, this->Iterators)
42 Возвращает Result
```

<a id="sym-1227776"></a>

## UE::Core::Private::TIteratorTuple::operator ++::__anon84db91a20302

Source/Runtime/Core/Public/Misc/Zip.h, строка 41 · function

```
UE::Core::Private::TIteratorTuple::operator ++::__anon84db91a20302(auto& Iters)
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — []
41 Операция — ++Iters
```

<a id="sym-1227777"></a>

## UE::Core::Private::TIteratorTuple::operator --

Source/Runtime/Core/Public/Misc/Zip.h, строка 45 · function

```
TIteratorTuple & UE::Core::Private::TIteratorTuple::operator --()
```

Границы Ctags · строки 45–49

```
47 Вызывает VisitTupleElements([](auto& Iters) { --Iters; }, this->Iterators)
48 Возвращает *this
```

<a id="sym-1227778"></a>

## UE::Core::Private::TIteratorTuple::operator --::__anon84db91a20402

Source/Runtime/Core/Public/Misc/Zip.h, строка 47 · function

```
UE::Core::Private::TIteratorTuple::operator --::__anon84db91a20402(auto& Iters)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — []
47 Операция — --Iters
```

<a id="sym-1227779"></a>

## UE::Core::Private::TIteratorTuple::operator --

Source/Runtime/Core/Public/Misc/Zip.h, строка 51 · function

```
TIteratorTuple UE::Core::Private::TIteratorTuple::operator --(int)
```

AST · строки 51–56

```
53 Объявляет — TIteratorTuple Result = *this;
54 Вызывает VisitTupleElements([](auto& Iters) { --Iters; }, this->Iterators)
55 Возвращает Result
```

<a id="sym-1227780"></a>

## UE::Core::Private::TIteratorTuple::operator --::__anon84db91a20502

Source/Runtime/Core/Public/Misc/Zip.h, строка 54 · function

```
UE::Core::Private::TIteratorTuple::operator --::__anon84db91a20502(auto& Iters)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — []
54 Операция — --Iters
```

<a id="sym-1227781"></a>

## UE::Core::Private::TIteratorTuple::operator +

Source/Runtime/Core/Public/Misc/Zip.h, строка 59 · function

```
TIteratorTuple UE::Core::Private::TIteratorTuple::operator +(T Num) const
```

AST · строки 59–64

```
61 Объявляет — TIteratorTuple Result = *this;
62 Вызывает VisitTupleElements([Num](auto& Iterator) { Iterator += Num; }, Result.Iterators)
63 Возвращает Result
```

<a id="sym-1227782"></a>

## UE::Core::Private::TIteratorTuple::operator +::__anon84db91a20602

Source/Runtime/Core/Public/Misc/Zip.h, строка 62 · function

```
UE::Core::Private::TIteratorTuple::operator +::__anon84db91a20602(auto& Iterator)
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — [Num]
62 Обновляет Iterator операцией += с Num
```

<a id="sym-1227783"></a>

## UE::Core::Private::TIteratorTuple::operator -

Source/Runtime/Core/Public/Misc/Zip.h, строка 67 · function

```
TIteratorTuple UE::Core::Private::TIteratorTuple::operator -(T Num) const
```

AST · строки 67–72

```
69 Объявляет — TIteratorTuple Result = *this;
70 Вызывает VisitTupleElements([Num](auto& Iterator) { Iterator -= Num; }, Result.Iterators)
71 Возвращает Result
```

<a id="sym-1227784"></a>

## UE::Core::Private::TIteratorTuple::operator -::__anon84db91a20702

Source/Runtime/Core/Public/Misc/Zip.h, строка 70 · function

```
UE::Core::Private::TIteratorTuple::operator -::__anon84db91a20702(auto& Iterator)
```

Лямбда AST · строки 70–70

```
70 Захват лямбды — [Num]
70 Обновляет Iterator операцией -= с Num
```

<a id="sym-1227785"></a>

## UE::Core::Private::TIteratorTuple::operator +=

Source/Runtime/Core/Public/Misc/Zip.h, строка 75 · function

```
TIteratorTuple & UE::Core::Private::TIteratorTuple::operator +=(T Num)
```

Границы Ctags · строки 75–79

```
77 Вызывает VisitTupleElements([Num](auto& Iterator) { Iterator += Num; }, this->Iterators)
78 Возвращает *this
```

<a id="sym-1227786"></a>

## UE::Core::Private::TIteratorTuple::operator +=::__anon84db91a20802

Source/Runtime/Core/Public/Misc/Zip.h, строка 77 · function

```
UE::Core::Private::TIteratorTuple::operator +=::__anon84db91a20802(auto& Iterator)
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — [Num]
77 Обновляет Iterator операцией += с Num
```

<a id="sym-1227787"></a>

## UE::Core::Private::TIteratorTuple::operator -=

Source/Runtime/Core/Public/Misc/Zip.h, строка 82 · function

```
TIteratorTuple & UE::Core::Private::TIteratorTuple::operator -=(T Num)
```

Границы Ctags · строки 82–86

```
84 Вызывает VisitTupleElements([Num](auto& Iterator) { Iterator -= Num; }, this->Iterators)
85 Возвращает *this
```

<a id="sym-1227788"></a>

## UE::Core::Private::TIteratorTuple::operator -=::__anon84db91a20902

Source/Runtime/Core/Public/Misc/Zip.h, строка 84 · function

```
UE::Core::Private::TIteratorTuple::operator -=::__anon84db91a20902(auto& Iterator)
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — [Num]
84 Обновляет Iterator операцией -= с Num
```

<a id="sym-1227789"></a>

## UE::Core::Private::TIteratorTuple::operator -

Source/Runtime/Core/Public/Misc/Zip.h, строка 88 · function

```
auto UE::Core::Private::TIteratorTuple::operator -(const TIteratorTuple & Rhs) const
```

AST · строки 88–91

```
90 Возвращает this->Iterators.template Get<0>() - Rhs.Iterators.template Get<0>()
```

<a id="sym-1227790"></a>

## UE::Core::Private::TIteratorTuple::operator []

Source/Runtime/Core/Public/Misc/Zip.h, строка 94 · function

```
decltype(auto) UE::Core::Private::TIteratorTuple::operator [](T Index) const
```

AST · строки 94–97

```
96 Возвращает *(*this + Index)
```

<a id="sym-1227791"></a>

## UE::Core::Private::TIteratorTuple::UEOpEquals

Source/Runtime/Core/Public/Misc/Zip.h, строка 99 · function

```
bool UE::Core::Private::TIteratorTuple::UEOpEquals(const TIteratorTuple & Rhs) const
```

AST · строки 99–108

```
101 Объявляет — bool bResult = this->Iterators.template Get<0>() == Rhs.Iterators.template Get<0>();
105 Вызывает checkfSlow(bResult || All(*this, Rhs, [](const auto& A, const auto& B) { return !(A == B); }), TEXT("UE::Zip - initial range is longer than other ranges"))
107 Возвращает bResult
```

<a id="sym-1227792"></a>

## UE::Core::Private::TIteratorTuple::UEOpEquals::__anon84db91a20a02

Source/Runtime/Core/Public/Misc/Zip.h, строка 105 · function

```
UE::Core::Private::TIteratorTuple::UEOpEquals::__anon84db91a20a02(const auto& A, const auto& B)
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — []
105 Возвращает !(A == B)
```

<a id="sym-1227793"></a>

## UE::Core::Private::TIteratorTuple::UEOpLessThan

Source/Runtime/Core/Public/Misc/Zip.h, строка 110 · function

```
bool UE::Core::Private::TIteratorTuple::UEOpLessThan(const TIteratorTuple & Rhs) const
```

AST · строки 110–119

```
112 Объявляет — bool bResult = this->Iterators.template Get<0>() < Rhs.Iterators.template Get<0>();
116 Вызывает checkfSlow(!bResult || All(*this, Rhs, [](const auto& A, const auto& B) { return A < B; }), TEXT("UE::Zip - initial range is longer than other ranges"))
118 Возвращает bResult
```

<a id="sym-1227794"></a>

## UE::Core::Private::TIteratorTuple::UEOpLessThan::__anon84db91a20b02

Source/Runtime/Core/Public/Misc/Zip.h, строка 116 · function

```
UE::Core::Private::TIteratorTuple::UEOpLessThan::__anon84db91a20b02(const auto& A, const auto& B)
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — []
116 Возвращает A < B
```

<a id="sym-1227795"></a>

## UE::Core::Private::TIteratorTuple::All

Source/Runtime/Core/Public/Misc/Zip.h, строка 123 · function

```
bool UE::Core::Private::TIteratorTuple::All(const TIteratorTuple & Lhs,const TIteratorTuple & Rhs,Predicate Pred)
```

AST · строки 123–137

```
125 Объявляет — bool bResult = true;
127 Вызывает VisitTupleElements( [&](const auto& LhsIterator, const auto& RhsIterator) { bResult = bResult && Pred(LhsIterator, RhsIterator); }, Lhs.Iterators, Rhs.Iterators )
136 Возвращает bResult
```

<a id="sym-1227796"></a>

## UE::Core::Private::TIteratorTuple::All::__anon84db91a20c02

Source/Runtime/Core/Public/Misc/Zip.h, строка 129 · function

```
UE::Core::Private::TIteratorTuple::All::__anon84db91a20c02(const auto& LhsIterator, const auto& RhsIterator)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [&]
130 Записывает в bResult значение bResult && Pred(LhsIterator, RhsIterator)
```

<a id="sym-1227797"></a>

## UE::Core::Private::MakeIteratorTuple

Source/Runtime/Core/Public/Misc/Zip.h, строка 141 · function

```
TIteratorTuple<std::decay_t<TupleType>> UE::Core::Private::MakeIteratorTuple(TupleType && Tuple)
```

AST · строки 141–144

```
143 Возвращает { (TupleType&&)Tuple }
```

<a id="sym-1227798"></a>

## UE::Core::Private::TRangeTuple::begin

Source/Runtime/Core/Public/Misc/Zip.h, строка 151 · function

```
auto UE::Core::Private::TRangeTuple::begin() const
```

AST · строки 151–154

```
153 Возвращает MakeIteratorTuple(TransformTuple(this->Ranges, [](auto& Range){ return std::begin(Range); }))
```

<a id="sym-1227799"></a>

## UE::Core::Private::TRangeTuple::begin::__anon84db91a20d02

Source/Runtime/Core/Public/Misc/Zip.h, строка 153 · function

```
UE::Core::Private::TRangeTuple::begin::__anon84db91a20d02(auto& Range)
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — []
153 Возвращает std::begin(Range)
```

<a id="sym-1227800"></a>

## UE::Core::Private::TRangeTuple::end

Source/Runtime/Core/Public/Misc/Zip.h, строка 156 · function

```
auto UE::Core::Private::TRangeTuple::end() const
```

AST · строки 156–159

```
158 Возвращает MakeIteratorTuple(TransformTuple(this->Ranges, [](auto& Range){ return std::end(Range); }))
```

<a id="sym-1227801"></a>

## UE::Core::Private::TRangeTuple::end::__anon84db91a20e02

Source/Runtime/Core/Public/Misc/Zip.h, строка 158 · function

```
UE::Core::Private::TRangeTuple::end::__anon84db91a20e02(auto& Range)
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — []
158 Возвращает std::end(Range)
```

<a id="sym-1227802"></a>

## UE::Zip

Source/Runtime/Core/Public/Misc/Zip.h, строка 194 · function

```
auto UE::Zip(Range0Type && Range0,OtherRangeTypes &&...OtherRanges)
```

AST · строки 194–197

```
196 Возвращает UE::Core::Private::TRangeTuple{ TTuple<Range0Type, OtherRangeTypes...>((Range0Type&&)Range0, (OtherRangeTypes&&)OtherRanges...) }
```

<a id="sym-1227803"></a>

## FBuildVersion::FBuildVersion

Source/Runtime/Core/Public/Modules/BuildVersion.h, строка 75 · prototype

```
FBuildVersion::FBuildVersion()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200810)

Комментарий исходника

```
Default constructor. Initializes the structure to empty.
```

<a id="sym-1227804"></a>

## FBuildVersion::GetEffectiveCompatibleChangelist

Source/Runtime/Core/Public/Modules/BuildVersion.h, строка 81 · prototype

```
int FBuildVersion::GetEffectiveCompatibleChangelist() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200811)

Комментарий исходника

```
<summary>
Gets the compatible changelist if set, otherwise the default compatible changelist
</summary>
<returns>The compatible changelist</returns>
```

<a id="sym-1227805"></a>

## FBuildVersion::GetEngineVersion

Source/Runtime/Core/Public/Modules/BuildVersion.h, строка 87 · prototype

```
FEngineVersion FBuildVersion::GetEngineVersion() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200812)

Комментарий исходника

```
<summary>
Get an engine version object for this build version
</summary>
<returns>New engine version object</returns>
```

<a id="sym-1227806"></a>

## FBuildVersion::GetCompatibleEngineVersion

Source/Runtime/Core/Public/Modules/BuildVersion.h, строка 93 · prototype

```
FEngineVersion FBuildVersion::GetCompatibleEngineVersion() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200813)

Комментарий исходника

```
<summary>
Get a compatible engine version object for this build version
</summary>
<returns>New engine version object</returns>
```

<a id="sym-1227807"></a>

## FBuildVersion::GetDefaultFileName

Source/Runtime/Core/Public/Modules/BuildVersion.h, строка 99 · prototype

```
FString FBuildVersion::GetDefaultFileName()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200814)

Комментарий исходника

```
<summary>
Get the default path to the build.version file on disk
</summary>
<returns>Path to the Build.version file</returns>
```

<a id="sym-1227808"></a>

## FBuildVersion::GetFileNameForCurrentExecutable

Source/Runtime/Core/Public/Modules/BuildVersion.h, строка 105 · prototype

```
FString FBuildVersion::GetFileNameForCurrentExecutable()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200815)

Комментарий исходника

```
<summary>
Get the path to the version file for the current executable.
</summary>
<returns>Path to the target's version file</returns>
```

<a id="sym-1227809"></a>

## FBuildVersion::TryRead

Source/Runtime/Core/Public/Modules/BuildVersion.h, строка 114 · prototype

```
bool FBuildVersion::TryRead(const FString & FileName,FBuildVersion & OutVersion)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200816)

Комментарий исходника

```
Try to read a version file from disk

@param FileName		Path to the version file
@param OutVersion	The version information
@return				True if the version was read successfully, false otherwise
```

<a id="sym-1227810"></a>

## FBuildVersion::TryReadFromString

Source/Runtime/Core/Public/Modules/BuildVersion.h, строка 123 · prototype

```
bool FBuildVersion::TryReadFromString(const FString & Text,FBuildVersion & OutVersion)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200817)

Комментарий исходника

```
Try to read version info from data stored in a string.

@param Text			The version info stored in string form
@param OutVersion	The version information
@return				True if the version was read successfully, false otherwise
```

<a id="sym-1227811"></a>

## IModuleInterface::~IModuleInterface

Source/Runtime/Core/Public/Modules/ModuleInterface.h, строка 38 · prototype

```
IModuleInterface::~IModuleInterface()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1227812"></a>

## IModuleInterface::StartupModule

Source/Runtime/Core/Public/Modules/ModuleInterface.h, строка 49 · function

```
void IModuleInterface::StartupModule()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-1227813"></a>

## IModuleInterface::PreUnloadCallback

Source/Runtime/Core/Public/Modules/ModuleInterface.h, строка 59 · function

```
void IModuleInterface::PreUnloadCallback()
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-1227814"></a>

## IModuleInterface::PostLoadCallback

Source/Runtime/Core/Public/Modules/ModuleInterface.h, строка 68 · function

```
void IModuleInterface::PostLoadCallback()
```

AST · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-1227815"></a>

## IModuleInterface::ShutdownModule

Source/Runtime/Core/Public/Modules/ModuleInterface.h, строка 79 · function

```
void IModuleInterface::ShutdownModule()
```

AST · строки 79–81

```
80 Пустое тело функции.
```

<a id="sym-1227816"></a>

## IModuleInterface::SupportsDynamicReloading

Source/Runtime/Core/Public/Modules/ModuleInterface.h, строка 88 · function

```
bool IModuleInterface::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–91

```
90 Возвращает true
```

<a id="sym-1227817"></a>

## IModuleInterface::SupportsAutomaticShutdown

Source/Runtime/Core/Public/Modules/ModuleInterface.h, строка 98 · function

```
bool IModuleInterface::SupportsAutomaticShutdown()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 98–101

```
100 Возвращает true
```

<a id="sym-1227818"></a>

## IModuleInterface::IsGameModule

Source/Runtime/Core/Public/Modules/ModuleInterface.h, строка 108 · function

```
bool IModuleInterface::IsGameModule() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 108–111

```
110 Возвращает false
```

<a id="sym-1227819"></a>

## GetClassesToReinstanceForHotReload

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 36 · prototype

```
TMap<UClass *,UClass * > & GetClassesToReinstanceForHotReload()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200822)

<a id="sym-1227820"></a>

## LexToString

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 64 · prototype

```
const TCHAR * LexToString(EModuleLoadResult LoadResult)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200857)

<a id="sym-1227821"></a>

## FModuleStatus::FModuleStatus

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 124 · function

```
FModuleStatus::FModuleStatus()
```

AST · строки 124–127

```
125 Инициализирует — : bIsLoaded(false) , bIsGameModule(false)
127 Пустое тело функции.
```

<a id="sym-1227822"></a>

## UE::Core::Private::GetModuleManagerSingleton

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 156 · prototype

```
TOptional<FModuleManager> & UE::Core::Private::GetModuleManagerSingleton()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200829)

<a id="sym-1227823"></a>

## FModuleManager::~FModuleManager

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 171 · prototype

```
FModuleManager::~FModuleManager()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200833)

Комментарий исходника

```
Destructor.
```

<a id="sym-1227824"></a>

## FModuleManager::Get

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 179 · prototype

```
FModuleManager & FModuleManager::Get()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200831)

Комментарий исходника

```
Gets the singleton instance of the module manager.

@return The module manager instance.
```

<a id="sym-1227825"></a>

## FModuleManager::TearDown

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 182 · prototype

```
void FModuleManager::TearDown()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200830)

Комментарий исходника

```
Destroys singleton if it exists. Get() must not be called after Destroy().
```

<a id="sym-1227826"></a>

## FModuleManager::AbandonModule

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 192 · prototype

```
void FModuleManager::AbandonModule(const FName InModuleName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200864)

Комментарий исходника

```
Abandons a loaded module, leaving it loaded in memory but no longer tracking it in the module manager.
Does not call @ref IModuleInterface::PreUnloadCallback. Calls @ref IModuleInterface::ShutdownModule.

@param InModuleName The name of the module to abandon.  Should not include path, extension or platform/configuration info.  This is just the "module name" part of the module file name.
@see IsModuleLoaded, LoadModule, LoadModuleWithFailureReason, UnloadModule
```

<a id="sym-1227827"></a>

## FModuleManager::AddModule

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 199 · prototype

```
void FModuleManager::AddModule(const FName InModuleName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200842)

Комментарий исходника

```
Adds a module to our list of modules, unless it's already known.

@param InModuleName The base name of the module file.  Should not include path, extension or platform/configuration info.  This is just the "name" part of the module file name.  Names should be globally unique.
```

<a id="sym-1227828"></a>

## FModuleManager::RefreshModuleFilenameFromManifest

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 202 · prototype

```
void FModuleManager::RefreshModuleFilenameFromManifest(const FName InModuleName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200844)

<a id="sym-1227829"></a>

## FModuleManager::GetModule

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 212 · prototype

```
IModuleInterface * FModuleManager::GetModule(const FName InModuleName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200868)

Комментарий исходника

```
Gets the specified module.

@param InModuleName Name of the module to return.
@return 	The module, or nullptr if the module is not loaded.
@see GetModuleChecked, GetModulePtr
```

<a id="sym-1227830"></a>

## FModuleManager::IsModuleSafeToUse

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 220 · prototype

```
bool FModuleManager::IsModuleSafeToUse(const FName InModuleName) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200869)

Комментарий исходника

```
Checks whether a module is compiled-in, or currently loaded, with all code inside safe to call.

@param InModuleName Name of the module to check.
@return true for a module that exists and is not compiled into the executable.
```

<a id="sym-1227831"></a>

## FModuleManager::IsModuleLoaded

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 231 · prototype

```
bool FModuleManager::IsModuleLoaded(const FName InModuleName) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200838)

Комментарий исходника

```
Checks whether the specified module is currently loaded.

This is an O(1) operation.

@param InModuleName The base name of the module file.  Should not include path, extension or platform/configuration info.  This is just the "module name" part of the module file name.  Names should be globally unique.
@return true if module is currently loaded, false otherwise.
@see AbandonModule, LoadModule, LoadModuleWithFailureReason, UnloadModule
```

<a id="sym-1227832"></a>

## FModuleManager::LoadModule

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 242 · prototype

```
IModuleInterface * FModuleManager::LoadModule(const FName InModuleName,ELoadModuleFlags InLoadModuleFlags=ELoadModuleFlags::None)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200855)

Комментарий исходника

```
Loads the specified module.
Calls @ref IModuleInterface::StartupModule. Does not call @ref IModuleInterface::PostLoadCallback.

@param InModuleName The base name of the module file.  Should not include path, extension or platform/configuration info.  This is just the "module name" part of the module file name.  Names should be globally unique.
@param InLoadModuleFlags Optional flags for module load operation.
@return The loaded module, or nullptr if the load operation failed.
@see AbandonModule, IsModuleLoaded, LoadModuleChecked, LoadModulePtr, LoadModuleWithFailureReason, UnloadModule
```

<a id="sym-1227833"></a>

## FModuleManager::LoadModuleChecked

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 251 · prototype

```
IModuleInterface & FModuleManager::LoadModuleChecked(const FName InModuleName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200858)

Комментарий исходника

```
Loads the specified module, checking to ensure it exists.

@param InModuleName The base name of the module file.  Should not include path, extension or platform/configuration info.  This is just the "module name" part of the module file name.  Names should be globally unique.
@return The loaded module.
@see AbandonModule, IsModuleLoaded, LoadModuleChecked, LoadModulePtr, LoadModuleWithFailureReason, UnloadModule
```

<a id="sym-1227834"></a>

## FModuleManager::LoadModuleWithCallback

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 262 · prototype

```
bool FModuleManager::LoadModuleWithCallback(const FName InModuleName,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200885)

Комментарий исходника

```
Loads a module in memory then calls PostLoad.
Calls @ref IModuleInterface::StartupModule and @ref IModuleInterface::PostLoadCallback.

@param InModuleName The name of the module to load.
@param Ar The archive to receive error messages, if any.
@return true on success, false otherwise.
@see UnloadOrAbandonModuleWithCallback
```

<a id="sym-1227835"></a>

## FModuleManager::LoadModuleWithFailureReason

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 274 · prototype

```
IModuleInterface * FModuleManager::LoadModuleWithFailureReason(const FName InModuleName,EModuleLoadResult & OutFailureReason,ELoadModuleFlags InLoadModuleFlags=ELoadModuleFlags::None)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200859)

Комментарий исходника

```
Loads the specified module and returns a result.
Calls @ref IModuleInterface::StartupModule. Does not call @ref IModuleInterface::PostLoadCallback.

@param InModuleName The base name of the module file.  Should not include path, extension or platform/configuration info.  This is just the "module name" part of the module file name.  Names should be globally unique.
@param OutFailureReason Will contain the result.
@param InLoadModuleFlags Optional flags for module load operation.
@return The loaded module (null if the load operation failed).
@see AbandonModule, IsModuleLoaded, LoadModule, LoadModuleChecked, LoadModulePtr, UnloadModule
```

<a id="sym-1227836"></a>

## FModuleManager::QueryModule

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 284 · prototype

```
bool FModuleManager::QueryModule(const FName InModuleName,FModuleStatus & OutModuleStatus) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200871)

Комментарий исходника

```
Queries information about a specific module name.

@param InModuleName Module to query status for.
@param OutModuleStatus Status of the specified module.
@return true if the module was found and the OutModuleStatus is valid, false otherwise.
@see QueryModules
```

<a id="sym-1227837"></a>

## FModuleManager::QueryModules

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 292 · prototype

```
void FModuleManager::QueryModules(TArray<FModuleStatus> & OutModuleStatuses) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200872)

Комментарий исходника

```
Queries information about all of the currently known modules.

@param OutModuleStatuses Status of all modules. Note that the array will be cleared before the results are added to it.
@see QueryModule
```

<a id="sym-1227838"></a>

## FModuleManager::UnloadModule

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 306 · prototype

```
bool FModuleManager::UnloadModule(const FName InModuleName,bool bIsShutdown=false,bool bAllowUnloadCode=true)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200862)

Комментарий исходника

```
Unloads a specific module
Does not call @ref IModuleInterface::PreUnloadCallback. Calls @ref IModuleInterface::ShutdownModule.
NOTE: You can manually unload a module before the normal shutdown occurs with this, but be careful as you may be unloading another
module's dependency too early!

@param InModuleName The name of the module to unload.  Should not include path, extension or platform/configuration info.  This is just the "module name" part of the module file name.
@param bIsShutdown Is this unload module call occurring at shutdown (default = false).
@param bAllowUnloadCode Allow unloading of code library if possible (default = true).
@return true if module was unloaded successfully, false otherwise.
@see AbandonModule, IsModuleLoaded, LoadModule, LoadModuleWithFailureReason
```

<a id="sym-1227839"></a>

## FModuleManager::UnloadOrAbandonModuleWithCallback

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 316 · prototype

```
void FModuleManager::UnloadOrAbandonModuleWithCallback(const FName InModuleName,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200883)

Комментарий исходника

```
Calls PreUnload then either unloads or abandons a module in memory, depending on whether the module supports unloading.
Calls @ref IModuleInterface::PreUnloadCallback and @ref IModuleInterface::ShutdownModule.

@param InModuleName The name of the module to unload.
@param Ar The archive to receive error messages, if any.
@see LoadModuleWithCallback
```

<a id="sym-1227840"></a>

## FModuleManager::AbandonModuleWithCallback

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 325 · prototype

```
void FModuleManager::AbandonModuleWithCallback(const FName InModuleName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200884)

Комментарий исходника

```
Calls PreUnload then abandons a module in memory.
Calls @ref IModuleInterface::PreUnloadCallback and @ref IModuleInterface::ShutdownModule.

@param InModuleName The name of the module to unload.
@see LoadModuleWithCallback
```

<a id="sym-1227841"></a>

## FModuleManager::AddExtraBinarySearchPaths

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 330 · prototype

```
void FModuleManager::AddExtraBinarySearchPaths()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200886)

Комментарий исходника

```
Add any extra search paths that may be required
```

<a id="sym-1227842"></a>

## FModuleManager::GetModuleChecked

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 342 · function

```
TModuleInterface & FModuleManager::GetModuleChecked(const FName ModuleName)
```

Границы Ctags · строки 342–348

```
344 Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
346 Вызывает checkf(ModuleManager.IsModuleLoaded(ModuleName), TEXT("Tried to get module interface for unloaded module: '%s'"), *(ModuleName.ToString()))
347 Возвращает static_cast<TModuleInterface&>(*ModuleManager.GetModule(ModuleName))
```

<a id="sym-1227843"></a>

## FModuleManager::GetModulePtr_Internal

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 351 · prototype

```
IModuleInterface * FModuleManager::GetModulePtr_Internal(FName ModuleName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200834)

<a id="sym-1227844"></a>

## FModuleManager::GetOrLoadModule

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 353 · prototype

```
IModuleInterface * FModuleManager::GetOrLoadModule(const FName InModuleName,EModuleLoadResult & OutFailureReason,ELoadModuleFlags InLoadModuleFlags=ELoadModuleFlags::None)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200856)

<a id="sym-1227845"></a>

## FModuleManager::GetModulePtr

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 365 · function

```
UE_FORCEINLINE_HINT TModuleInterface * FModuleManager::GetModulePtr(const FName ModuleName)
```

Границы Ctags · строки 365–368

```
367 Возвращает static_cast<TModuleInterface*>(GetModulePtr_Internal(ModuleName))
```

<a id="sym-1227846"></a>

## FModuleManager::LoadModuleChecked

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 382 · function

```
TModuleInterface & FModuleManager::LoadModuleChecked(const FName InModuleName)
```

Границы Ctags · строки 382–386

```
384 Объявляет — IModuleInterface& ModuleInterface = FModuleManager::Get().LoadModuleChecked(InModuleName);
385 Возвращает static_cast<TModuleInterface&>(ModuleInterface)
```

<a id="sym-1227847"></a>

## FModuleManager::LoadModulePtr

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 397 · function

```
TModuleInterface * FModuleManager::LoadModulePtr(const FName InModuleName)
```

AST · строки 397–400

```
399 Возвращает static_cast<TModuleInterface*>(FModuleManager::Get().LoadModule(InModuleName))
```

<a id="sym-1227848"></a>

## FModuleManager::FindModules

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 408 · prototype

```
void FModuleManager::FindModules(const TCHAR * WildcardWithoutExtension,TArray<FName> & OutModules) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200835)

Комментарий исходника

```
Finds module files on the disk for loadable modules matching the specified wildcard.

@param WildcardWithoutExtension Filename part (no path, no extension, no build config info) to search for.
@param OutModules List of modules found.
```

<a id="sym-1227849"></a>

## FModuleManager::FindModules

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 409 · prototype

```
void FModuleManager::FindModules(const TCHAR * WildcardWithoutExtension,TArray<FModuleDiskInfo> & OutModules) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200836)

<a id="sym-1227850"></a>

## FModuleManager::ModuleExists

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 420 · prototype

```
bool FModuleManager::ModuleExists(const TCHAR * ModuleName,FString * OutModuleFilePath=nullptr) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200837)

Комментарий исходника

```
Determines if a module with the given name exists, regardless of whether it is currently loaded.

@param ModuleName Name of the module to look for.
@param OutModuleFilePath If non-null, the assembly filename of the module will be written. 
       Empty string will be written if ModuleExists returns false or assembly is unknown due to e.g.
       Monolithic executable.
@return Whether the module exists.
```

<a id="sym-1227851"></a>

## FModuleManager::GetModuleCount

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 427 · prototype

```
int32 FModuleManager::GetModuleCount() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200896)

Комментарий исходника

```
Gets the number of loaded modules.

@return The number of modules.
```

<a id="sym-1227852"></a>

## FModuleManager::UnloadModulesAtShutdown

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 439 · prototype

```
void FModuleManager::UnloadModulesAtShutdown()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200865)

Комментарий исходника

```
Unloads modules during the shutdown process. Modules are unloaded in reverse order to when their StartupModule() FINISHES.
The practical implication of this is that if module A depends on another module B, and A loads B during A's StartupModule, 
that B will actually get Unloaded after A during shutdown. This allows A's ShutdownModule() call to still reference module B.
You can manually unload a module yourself which will change this ordering, but be careful as you may be unloading another 
module's dependency!
Calls @ref IModuleInterface::PreUnloadCallback and @ref IModuleInterface::ShutdownModule.

This method is Usually called at various points while exiting an application.
```

<a id="sym-1227853"></a>

## FModuleManager::RegisterStaticallyLinkedModule

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 454 · prototype

```
void FModuleManager::RegisterStaticallyLinkedModule(const FLazyName InModuleName,FInitializeStaticallyLinkedModuleRaw * InInitializer)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200889)

Комментарий исходника

```
Registers an initializer for a module that is statically linked.

@param InModuleName The name of this module.
@param InInitializerDelegate The delegate that will be called to initialize an instance of this module.
```

<a id="sym-1227854"></a>

## FModuleManager::StartProcessingNewlyLoadedObjects

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 460 · prototype

```
void FModuleManager::StartProcessingNewlyLoadedObjects()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200890)

Комментарий исходника

```
Called by the engine at startup to let the Module Manager know that it's now
safe to process new UObjects discovered by loading C++ modules.
```

<a id="sym-1227855"></a>

## FModuleManager::AddBinariesDirectory

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 463 · prototype

```
void FModuleManager::AddBinariesDirectory(const TCHAR * InDirectory,bool bIsGameDirectory)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200891)

Комментарий исходника

```
Adds an engine binaries directory.
```

<a id="sym-1227856"></a>

## FModuleManager::LoadModuleBinaryOnly

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 468 · prototype

```
void FModuleManager::LoadModuleBinaryOnly(FName ModuleName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200892)

Комментарий исходника

```
Will load the binary without doing initialization.
 Calling this will not make it possible to unload the module again
```

<a id="sym-1227857"></a>

## FModuleManager::SetGameBinariesDirectory

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 475 · prototype

```
void FModuleManager::SetGameBinariesDirectory(const TCHAR * InDirectory)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200893)

Комментарий исходника

```
Set the game binaries directory

@param InDirectory The game binaries directory.
```

<a id="sym-1227858"></a>

## FModuleManager::GetGameBinariesDirectory

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 480 · prototype

```
FString FModuleManager::GetGameBinariesDirectory() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200894)

Комментарий исходника

```
Gets the game binaries directory
```

<a id="sym-1227859"></a>

## FModuleManager::IsModuleUpToDate

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 489 · prototype

```
bool FModuleManager::IsModuleUpToDate(const FName InModuleName) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200839)

Комментарий исходника

```
Checks to see if the specified module exists and is compatible with the current engine version. 

@param InModuleName The base name of the module file.
@return true if module exists and is up to date, false otherwise.
```

<a id="sym-1227860"></a>

## FModuleManager::DoesLoadedModuleHaveUObjects

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 499 · prototype

```
bool FModuleManager::DoesLoadedModuleHaveUObjects(const FName ModuleName) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200895)

Комментарий исходника

```
Determines whether the specified module contains UObjects.  The module must already be loaded into
memory before calling this function.

@param ModuleName Name of the loaded module to check.
@return True if the module was found to contain UObjects, or false if it did not (or wasn't loaded.)
```

<a id="sym-1227861"></a>

## FModuleManager::GetUBTConfiguration

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 506 · prototype

```
const TCHAR * FModuleManager::GetUBTConfiguration()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200888)

Комментарий исходника

```
Gets the build configuration for compiling modules, as required by UBT.

@return	Configuration name for UBT.
```

<a id="sym-1227862"></a>

## FModuleManager::GetModuleFilename

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 510 · prototype

```
FString FModuleManager::GetModuleFilename(FName ModuleName) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200873)

Комментарий исходника

```
Gets the filename for a module. The return value is a full path of a module known to the module manager.
```

<a id="sym-1227863"></a>

## FModuleManager::SetModuleFilename

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 513 · prototype

```
void FModuleManager::SetModuleFilename(FName ModuleName,const FString & Filename)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200874)

Комментарий исходника

```
Sets the filename for a module. The module is not reloaded immediately, but the new name will be used for subsequent unload/load events.
```

<a id="sym-1227864"></a>

## FModuleManager::HasAnyOverridenModuleFilename

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 516 · prototype

```
bool FModuleManager::HasAnyOverridenModuleFilename() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200875)

Комментарий исходника

```
Determines if any non-default module instances are loaded (eg. hot reloaded modules)
```

<a id="sym-1227865"></a>

## FModuleManager::SaveCurrentStateForBootstrap

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 519 · prototype

```
void FModuleManager::SaveCurrentStateForBootstrap(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200876)

Комментарий исходника

```
Save the current module manager's state into a file for bootstrapping other processes.
```

<a id="sym-1227866"></a>

## FModuleManager::OnModulesChanged

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 531 · function

```
TTSMulticastDelegateRegistration<void (FName ModuleName,EModuleChangeReason ChangeReason)> & FModuleManager::OnModulesChanged()
```

Границы Ctags · строки 531–534

```
533 Возвращает ModulesChangedEvent
```

<a id="sym-1227867"></a>

## FModuleManager::OnProcessLoadedObjectsCallback

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 544 · function

```
TMulticastDelegateRegistration<void (FName,bool)> & FModuleManager::OnProcessLoadedObjectsCallback()
```

Границы Ctags · строки 544–547

```
546 Возвращает ProcessLoadedObjectsCallback
```

<a id="sym-1227868"></a>

## FModuleManager::OnModulesUnloaded

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 555 · function

```
TMulticastDelegateRegistration<void (TConstArrayView<FName>)> & FModuleManager::OnModulesUnloaded()
```

Границы Ctags · строки 555–558

```
557 Возвращает OnModulesUnloadCallback
```

<a id="sym-1227869"></a>

## FModuleManager::OnLibraryUnmount

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 566 · function

```
TTSMulticastDelegateRegistration<void ()> & FModuleManager::OnLibraryUnmount()
```

Границы Ctags · строки 566–569

```
568 Возвращает OnLibraryUnmountCallback
```

<a id="sym-1227870"></a>

## FModuleManager::OnCheckLiveObjectsInModulesCallback

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 576 · function

```
TDelegateRegistration<bool (TConstArrayView<FName>)> & FModuleManager::OnCheckLiveObjectsInModulesCallback()
```

Границы Ctags · строки 576–579

```
578 Возвращает CheckLiveObjectsInModulesCallback
```

<a id="sym-1227871"></a>

## FModuleManager::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 588 · prototype

```
FModuleManager::DECLARE_DELEGATE_RetVal_OneParam(bool,FIsPackageLoadedCallback,FName)
```

Явное объявление · строки 588–588

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsPackageLoadedCallback,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1227872"></a>

## FModuleManager::IsPackageLoadedCallback

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 589 · function

```
FIsPackageLoadedCallback & FModuleManager::IsPackageLoadedCallback()
```

Границы Ctags · строки 589–592

```
591 Возвращает IsPackageLoaded
```

<a id="sym-1227873"></a>

## FModuleManager::Exec_Dev

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 596 · prototype

```
bool FModuleManager::Exec_Dev(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200870)

Комментарий исходника

```
FSelfRegisteringExec interface.
```

<a id="sym-1227874"></a>

## FModuleManager::FPrivateToken::FPrivateToken

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 600 · prototype

```
FModuleManager::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 600–600

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1227875"></a>

## FModuleManager::FModuleManager

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 608 · prototype

```
FModuleManager::FModuleManager(FPrivateToken)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200832)

Комментарий исходника

```
Hidden constructor.

Use the static Get function to return the singleton instance.
```

<a id="sym-1227876"></a>

## FModuleManager::FModuleManager

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 609 · prototype

```
FModuleManager::FModuleManager(const FModuleManager &)
```

Явное объявление · строки 609–609

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1227877"></a>

## FModuleManager::operator =

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 610 · prototype

```
FModuleManager & FModuleManager::operator =(const FModuleManager &)
```

Явное объявление · строки 610–610

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1227878"></a>

## FModuleManager::FModuleInfo::FModuleInfo

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 647 · function

```
FModuleManager::FModuleInfo::FModuleInfo()
```

AST · строки 647–652

```
648 Инициализирует — : Handle(nullptr) , bWasUnloadedAtShutdown(false) , bIsReady(false) , LoadOrder(CurrentLoadOrder++)
652 Пустое тело функции.
```

<a id="sym-1227879"></a>

## FModuleManager::FModuleInfo::~FModuleInfo

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 654 · prototype

```
FModuleManager::FModuleInfo::~FModuleInfo()
```

Явное объявление · строки 654–654

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1227880"></a>

## FModuleManager::MakeUniqueModuleFilename

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 667 · prototype

```
void FModuleManager::MakeUniqueModuleFilename(const FName InModuleName,FString & UniqueSuffix,FString & UniqueModuleFileName) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200887)

Комментарий исходника

```
Generates a unique file name for the specified module name by adding a random suffix and checking for file collisions.
```

<a id="sym-1227881"></a>

## FModuleManager::AddModuleToModulesList

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 669 · prototype

```
void FModuleManager::AddModuleToModulesList(const FName InModuleName,FModuleManager::ModuleInfoRef & ModuleInfo)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200841)

<a id="sym-1227882"></a>

## FModuleManager::ResetModulePathsCache

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 672 · prototype

```
void FModuleManager::ResetModulePathsCache()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200879)

Комментарий исходника

```
Clears module path cache
```

<a id="sym-1227883"></a>

## FModuleManager::LogMergedLibraryUsage

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 677 · prototype

```
void FModuleManager::LogMergedLibraryUsage()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200851)

Комментарий исходника

```
Dump all module usage for each loaded merged library
```

<a id="sym-1227884"></a>

## FModuleManager::LoadAllModulesInMergedLibrary

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 680 · prototype

```
void FModuleManager::LoadAllModulesInMergedLibrary(FStringView LibraryName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200852)

Комментарий исходника

```
Load all modules from a merged library
```

<a id="sym-1227885"></a>

## FModuleManager::UnloadAllModulesInMergedLibrary

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 683 · prototype

```
void FModuleManager::UnloadAllModulesInMergedLibrary(FStringView LibraryName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200853)

Комментарий исходника

```
Unload all modules from a merged library
```

<a id="sym-1227886"></a>

## FModuleManager::OnObjectCleanup

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 688 · prototype

```
void FModuleManager::OnObjectCleanup()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200854)

Комментарий исходника

```
Signal that objects used by an unloading dynamic library should be cleaned up now
```

<a id="sym-1227887"></a>

## FModuleManager::WarnIfItWasntSafeToLoadHere

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 692 · prototype

```
void FModuleManager::WarnIfItWasntSafeToLoadHere(const FName InModuleName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200826)

<a id="sym-1227888"></a>

## FModuleManager::FindModule

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 695 · prototype

```
ModuleInfoPtr FModuleManager::FindModule(FName InModuleName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200827)

Комментарий исходника

```
Thread safe module finding routine.
```

<a id="sym-1227889"></a>

## FModuleManager::FindModuleChecked

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 696 · prototype

```
ModuleInfoRef FModuleManager::FindModuleChecked(FName InModuleName)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200828)

<a id="sym-1227890"></a>

## FModuleManager::FindModule

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 698 · function

```
UE_FORCEINLINE_HINT TSharedPtr<const FModuleInfo,ESPMode::ThreadSafe> FModuleManager::FindModule(FName InModuleName) const
```

AST · строки 698–701

```
700 Возвращает const_cast<FModuleManager*>(this)->FindModule(InModuleName)
```

<a id="sym-1227891"></a>

## FModuleManager::FindModuleChecked

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 703 · function

```
UE_FORCEINLINE_HINT TSharedRef<const FModuleInfo,ESPMode::ThreadSafe> FModuleManager::FindModuleChecked(FName InModuleName) const
```

AST · строки 703–706

```
705 Возвращает const_cast<FModuleManager*>(this)->FindModuleChecked(InModuleName)
```

<a id="sym-1227892"></a>

## FModuleManager::FindModulePaths

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 710 · prototype

```
void FModuleManager::FindModulePaths(const TCHAR * NamePattern,TMap<FName,FString> & OutModulePaths) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200880)

Комментарий исходника

```
Finds modules matching a given name wildcard.
```

<a id="sym-1227893"></a>

## FModuleManager::FindModulePathsInDirectory

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 713 · prototype

```
void FModuleManager::FindModulePathsInDirectory(const FString & DirectoryName,bool bIsGameDirectory,TMap<FName,FString> & OutModulePaths) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200881)

Комментарий исходника

```
Finds modules within a given directory.
```

<a id="sym-1227894"></a>

## FModuleManager::SerializeStateForBootstrap_Impl

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 716 · prototype

```
void FModuleManager::SerializeStateForBootstrap_Impl(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200878)

Комментарий исходника

```
Serialize a bootstrapping state into or from an archive.
```

<a id="sym-1227895"></a>

## FModuleManager::RefreshModuleFilenameFromManifestImpl

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 719 · prototype

```
void FModuleManager::RefreshModuleFilenameFromManifestImpl(const FName InModuleName,FModuleInfo & ModuleInfo)
```

Комментарий исходника

```
Refreshes the filename of a new module from the manifest
```

<a id="sym-1227896"></a>

## FModuleManager::InternalLoadLibrary

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 722 · prototype

```
void * FModuleManager::InternalLoadLibrary(FName ModuleName,const FString & ModuleFileToLoad)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200845)

Комментарий исходника

```
Load the library for a given module
```

<a id="sym-1227897"></a>

## FModuleManager::InternalFreeLibrary

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 725 · prototype

```
void FModuleManager::InternalFreeLibrary(FName ModuleName,void * Handle)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200846)

Комментарий исходника

```
Attempt to free the backing library for a module
```

<a id="sym-1227898"></a>

## FModuleManager::GetLoadedModulesForLibrary

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 730 · prototype

```
TArray<FName> FModuleManager::GetLoadedModulesForLibrary(const FString & LibraryFilename) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200848)

Комментарий исходника

```
Get all loaded modules linked into a particular merged library
```

<a id="sym-1227899"></a>

## FModuleManager::GetLoadedLibrariesForSharedLibrary

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 733 · prototype

```
TArray<FName> FModuleManager::GetLoadedLibrariesForSharedLibrary(const FString & LibraryFilename) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200849)

Комментарий исходника

```
Get all loaded merged libraries that depend on a particular shared merged library
```

<a id="sym-1227900"></a>

## FModuleManager::GetAllSharedLibrariesForLibrary

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 736 · prototype

```
TArray<FName> FModuleManager::GetAllSharedLibrariesForLibrary(const FString & LibraryFilename) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200850)

Комментарий исходника

```
Get all shared library dependencies, loaded or not, for a particular merged library
```

<a id="sym-1227901"></a>

## FModuleManager::ProcessPendingStaticallyLinkedModuleInitializers

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 743 · prototype

```
void FModuleManager::ProcessPendingStaticallyLinkedModuleInitializers() const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200882)

Комментарий исходника

```
Adds pending module initializer registrations to the StaticallyLinkedModuleInitializers map.
```

<a id="sym-1227902"></a>

## FStaticallyLinkedModuleRegistrant::FStaticallyLinkedModuleRegistrant

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 828 · function

```
FStaticallyLinkedModuleRegistrant::FStaticallyLinkedModuleRegistrant(FLazyName InModuleName)
```

Передаёт управление FModuleManager::RegisterStaticallyLinkedModule с аргументами  InModuleName, // Module name &InitializeModule . Сам вызов записан как отдельная инструкция.

AST · строки 828–833

```
830 Вызывает FModuleManager::RegisterStaticallyLinkedModule( InModuleName, // Module name &InitializeModule )
```

<a id="sym-1227903"></a>

## FStaticallyLinkedModuleRegistrant::InitializeModule

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 843 · function

```
IModuleInterface * FStaticallyLinkedModuleRegistrant::InitializeModule()
```

AST · строки 843–846

```
845 Возвращает new ModuleClass()
```

<a id="sym-1227904"></a>

## FModuleInitializerEntry::FModuleInitializerEntry

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 867 · prototype

```
FModuleInitializerEntry::FModuleInitializerEntry(const TCHAR * InName,FInitializeModuleFunctionPtr InFunction,const TCHAR * InName2=nullptr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200823)

<a id="sym-1227905"></a>

## FModuleInitializerEntry::~FModuleInitializerEntry

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 868 · prototype

```
FModuleInitializerEntry::~FModuleInitializerEntry()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200824)

<a id="sym-1227906"></a>

## FModuleInitializerEntry::FindModule

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 870 · prototype

```
FInitializeModuleFunctionPtr FModuleInitializerEntry::FindModule(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200825)

<a id="sym-1227907"></a>

## FDefaultGameModuleImpl::IsGameModule

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 900 · function

```
bool FDefaultGameModuleImpl::IsGameModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 900–903

```
902 Возвращает true
```

<a id="sym-1227908"></a>

## UE::Core::Private::ModuleNameEquals

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 924 · function

```
bool UE::Core::Private::ModuleNameEquals(const char * Lhs,const char * Rhs)
```

AST · строки 924–941

```
926 Цикл — for (;;)
928   Если (*Lhs != *Rhs)
930     Возвращает false
933   Если (*Lhs == '\0')
935     Возвращает true
938   Операция — ++Lhs
939   Операция — ++Rhs
```

<a id="sym-1227909"></a>

## GetActiveReloadType

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 1162 · prototype

```
EActiveReloadType GetActiveReloadType()
```

[Разбор связанной реализации](symbols-1228.md#sym-1227914)

Комментарий исходника

```
Return the currently active reload.  Check for None to see if reloading is not active.
This method respects the GIsHotReload setting.
```

<a id="sym-1227910"></a>

## GetActiveReloadInterface

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 1166 · prototype

```
IReload * GetActiveReloadInterface()
```

[Разбор связанной реализации](symbols-1228.md#sym-1227916)

Комментарий исходника

```
Get the currently active reload interface.
```

<a id="sym-1227911"></a>

## IsReloadActive

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 1172 · prototype

```
bool IsReloadActive()
```

[Разбор связанной реализации](symbols-1228.md#sym-1227915)

Комментарий исходника

```
Helper method to check to see if reloading is active.
This method respects the GIsHotReload setting.
```

<a id="sym-1227912"></a>

## BeginReload

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 1177 · prototype

```
void BeginReload(EActiveReloadType ActiveReloadType,IReload & Interface)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200898)

Комментарий исходника

```
Begins the reload process.
```

<a id="sym-1227913"></a>

## EndReload

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 1182 · prototype

```
void EndReload()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200899)

Комментарий исходника

```
Ends the reload process
```

<a id="sym-1227914"></a>

## GetActiveReloadType

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 1184 · function

```
EActiveReloadType GetActiveReloadType()
```

AST · строки 1184–1184

```
1184 Возвращает EActiveReloadType::None
```

<a id="sym-1227915"></a>

## IsReloadActive

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 1186 · function

```
bool IsReloadActive()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1186–1186

```
1186 Возвращает false
```

<a id="sym-1227916"></a>

## GetActiveReloadInterface

Source/Runtime/Core/Public/Modules/ModuleManager.h, строка 1188 · function

```
IReload * GetActiveReloadInterface()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1188–1188

```
1188 Возвращает nullptr
```

<a id="sym-1227917"></a>

## FModuleManifest::FModuleManifest

Source/Runtime/Core/Public/Modules/ModuleManifest.h, строка 23 · prototype

```
FModuleManifest::FModuleManifest()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200902)

Комментарий исходника

```
Default constructor
```

<a id="sym-1227918"></a>

## FModuleManifest::GetFileName

Source/Runtime/Core/Public/Modules/ModuleManifest.h, строка 32 · prototype

```
FString FModuleManifest::GetFileName(const FString & DirectoryName,bool bIsGameFolder)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200903)

Комментарий исходника

```
Gets the path to a version manifest for the given folder.

@param DirectoryName		Directory to read from
@param bIsGameFolder		Whether the directory is a game folder of not. Used to adjust the name if the application is running in DebugGame.
@return The filename of the version manifest.
```

<a id="sym-1227919"></a>

## FModuleManifest::TryRead

Source/Runtime/Core/Public/Modules/ModuleManifest.h, строка 39 · prototype

```
bool FModuleManifest::TryRead(const FString & FileName,FModuleManifest & Manifest)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200905)

Комментарий исходника

```
Read a version manifest from disk.

@param FileName		Filename to read from
```

<a id="sym-1227920"></a>

## FModuleObserver::FModuleObserver

Source/Runtime/Core/Public/Modules/ModuleObserver.h, строка 18 · function

```
FModuleObserver::FModuleObserver(FName InModuleName,FSimpleDelegate InOnModuleLoaded,FSimpleDelegate InOnModuleUnloaded)
```

AST · строки 18–31

```
19 Инициализирует — : ModuleName(InModuleName) , OnModuleLoaded(InOnModuleLoaded) , OnModuleUnloaded(InOnModuleUnloaded)
23 Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
25 Если (ModuleManager.IsModuleLoaded(ModuleName))
27   Вызывает OnModuleLoaded.ExecuteIfBound()
30 Вызывает ModuleManager.OnModulesChanged().AddRaw(this, &FModuleObserver::OnModulesChanged)
```

<a id="sym-1227921"></a>

## FModuleObserver::~FModuleObserver

Source/Runtime/Core/Public/Modules/ModuleObserver.h, строка 33 · function

```
FModuleObserver::~FModuleObserver()
```

AST · строки 33–43

```
35 Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
37 Если (ModuleManager.IsModuleLoaded(ModuleName))
39   Вызывает OnModuleUnloaded.ExecuteIfBound()
42 Вызывает ModuleManager.OnModulesChanged().RemoveAll(this)
```

<a id="sym-1227922"></a>

## FModuleObserver::OnModulesChanged

Source/Runtime/Core/Public/Modules/ModuleObserver.h, строка 48 · function

```
void FModuleObserver::OnModulesChanged(FName InModuleName,EModuleChangeReason Reason)
```

AST · строки 48–60

```
50 Если (InModuleName != ModuleName || Reason == EModuleChangeReason::PluginDirectoryChanged)
52   Завершает вызов без значения
55 Выбор ветви — switch (Reason)
57   Ветка EModuleChangeReason::ModuleLoaded
57     Вызывает OnModuleLoaded.ExecuteIfBound()
57     Выходит из ближайшего цикла или switch — break;
58   Ветка EModuleChangeReason::ModuleUnloaded
58     Вызывает OnModuleUnloaded.ExecuteIfBound()
58     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1227923"></a>

## UE::Core::FVisualizerDebuggingState::FVisualizerDebuggingState

Source/Runtime/Core/Public/Modules/VisualizerDebuggingState.h, строка 76 · prototype

```
UE::Core::FVisualizerDebuggingState::FVisualizerDebuggingState()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200927)

<a id="sym-1227924"></a>

## UE::Core::FVisualizerDebuggingState::FVisualizerDebuggingState

Source/Runtime/Core/Public/Modules/VisualizerDebuggingState.h, строка 78 · prototype

```
UE::Core::FVisualizerDebuggingState::FVisualizerDebuggingState(const FVisualizerDebuggingState &)
```

Явное объявление · строки 78–78

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1227925"></a>

## UE::Core::FVisualizerDebuggingState::operator =

Source/Runtime/Core/Public/Modules/VisualizerDebuggingState.h, строка 79 · prototype

```
void UE::Core::FVisualizerDebuggingState::operator =(const FVisualizerDebuggingState &)
```

Явное объявление · строки 79–79

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1227926"></a>

## UE::Core::FVisualizerDebuggingState::FVisualizerDebuggingState

Source/Runtime/Core/Public/Modules/VisualizerDebuggingState.h, строка 81 · prototype

```
UE::Core::FVisualizerDebuggingState::FVisualizerDebuggingState(FVisualizerDebuggingState &&)
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1227927"></a>

## UE::Core::FVisualizerDebuggingState::operator =

Source/Runtime/Core/Public/Modules/VisualizerDebuggingState.h, строка 82 · prototype

```
void UE::Core::FVisualizerDebuggingState::operator =(FVisualizerDebuggingState &&)
```

Явное объявление · строки 82–82

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1227928"></a>

## UE::Core::FVisualizerDebuggingState::~FVisualizerDebuggingState

Source/Runtime/Core/Public/Modules/VisualizerDebuggingState.h, строка 84 · prototype

```
UE::Core::FVisualizerDebuggingState::~FVisualizerDebuggingState()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200928)

<a id="sym-1227929"></a>

## UE::Core::FVisualizerDebuggingState::Assign

Source/Runtime/Core/Public/Modules/VisualizerDebuggingState.h, строка 95 · function

```
EVisualizerDebuggingStateResult UE::Core::FVisualizerDebuggingState::Assign(const FGuid & UniqueId,void * DebugPtr)
```

AST · строки 95–98

```
97 Возвращает EVisualizerDebuggingStateResult::FeatureDisabled
```

<a id="sym-1227930"></a>

## UE::Core::FVisualizerDebuggingState::Assign

Source/Runtime/Core/Public/Modules/VisualizerDebuggingState.h, строка 109 · prototype

```
EVisualizerDebuggingStateResult UE::Core::FVisualizerDebuggingState::Assign(const FGuid & UniqueId,void * DebugPtr)
```

[Разбор связанной реализации](symbols-1228.md#sym-1227929)

Комментарий исходника

```
Assign a globally accessible debugging state ptr by name, potentially overwriting a previously assigned ptr

@param UniqueId   A guid that uniquely identifies this debug ptr. This should be the same as is used to access the ptr inside a natvis file.
@param DebugPtr   The pointer that needs to be accessible from natvis
@return EVisualizerDebuggingStateResult::Success if the operation completed successfully, otherwise an error code
```

<a id="sym-1227931"></a>

## UE::Core::FVisualizerDebuggingState::AssignImpl

Source/Runtime/Core/Public/Modules/VisualizerDebuggingState.h, строка 118 · prototype

```
EVisualizerDebuggingStateResult UE::Core::FVisualizerDebuggingState::AssignImpl(const FGuid & UniqueId,void * DebugPtr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200931)

Комментарий исходника

```
Implementation function for Assign
```

<a id="sym-1227932"></a>

## UE::Core::FVisualizerDebuggingState::Find

Source/Runtime/Core/Public/Modules/VisualizerDebuggingState.h, строка 123 · prototype

```
void * UE::Core::FVisualizerDebuggingState::Find(const FGuid & UniqueId) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200930)

Комментарий исходника

```
Attempt to locate the index of the specified unique ID
```

<a id="sym-1227933"></a>

## StaticEnum

Source/Runtime/Core/Public/PixelFormat.h, строка 118 · prototype

```
UEnum * StaticEnum()
```

Реализация для этой записи пока не установлена.

<a id="sym-1227934"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/PixelFormat.h, строка 232 · prototype

```
ENUM_CLASS_FLAGS(EPixelFormatChannelFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1227935"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/PixelFormat.h, строка 273 · prototype

```
ENUM_CLASS_FLAGS(EPixelFormatCapabilities)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1227936"></a>

## IsETCBlockCompressedPixelFormat

Source/Runtime/Core/Public/PixelFormat.h, строка 280 · function

```
bool IsETCBlockCompressedPixelFormat(EPixelFormat PixelFormat)
```

AST · строки 280–293

```
282 Операция — PRAGMA_DISABLE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
283 Выбор ветви — switch (PixelFormat)
285   Ветка PF_ETC2_RGB
286   Ветка PF_ETC2_RGBA
287   Ветка PF_ETC2_R11_EAC
288   Ветка PF_ETC2_RG11_EAC
289     Возвращает true
291 Операция — PRAGMA_RESTORE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
292 Возвращает false
```

<a id="sym-1227937"></a>

## IsASTCBlockCompressedTextureFormat

Source/Runtime/Core/Public/PixelFormat.h, строка 295 · function

```
bool IsASTCBlockCompressedTextureFormat(EPixelFormat PixelFormat)
```

AST · строки 295–320

```
297 Операция — PRAGMA_DISABLE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
298 Выбор ветви — switch (PixelFormat)
300   Ветка PF_ASTC_4x4
301   Ветка PF_ASTC_6x6
302   Ветка PF_ASTC_8x8
303   Ветка PF_ASTC_10x10
304   Ветка PF_ASTC_12x12
305   Ветка PF_ASTC_4x4_HDR
306   Ветка PF_ASTC_6x6_HDR
307   Ветка PF_ASTC_8x8_HDR
308   Ветка PF_ASTC_10x10_HDR
309   Ветка PF_ASTC_12x12_HDR
310   Ветка PF_ASTC_4x4_NORM_RG
311   Ветка PF_ASTC_6x6_NORM_RG
312   Ветка PF_ASTC_8x8_NORM_RG
313   Ветка PF_ASTC_10x10_NORM_RG
314   Ветка PF_ASTC_12x12_NORM_RG
315     Возвращает true
316   Ветка default
317     Возвращает false
319 Операция — PRAGMA_RESTORE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
```

<a id="sym-1227938"></a>

## IsBlockCompressedFormat

Source/Runtime/Core/Public/PixelFormat.h, строка 322 · function

```
bool IsBlockCompressedFormat(EPixelFormat Format)
```

AST · строки 322–338

```
324 Операция — PRAGMA_DISABLE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
325 Выбор ветви — switch (Format)
327   Ветка PF_DXT1
328   Ветка PF_DXT3
329   Ветка PF_DXT5
330   Ветка PF_BC4
331   Ветка PF_BC5
332   Ветка PF_BC6H
333   Ветка PF_BC7
334     Возвращает true
336 Операция — PRAGMA_RESTORE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
337 Возвращает false
```

<a id="sym-1227939"></a>

## IsAnyBlockCompressedPixelFormat

Source/Runtime/Core/Public/PixelFormat.h, строка 340 · function

```
UE_FORCEINLINE_HINT bool IsAnyBlockCompressedPixelFormat(EPixelFormat PixelFormat)
```

AST · строки 340–343

```
342 Возвращает IsBlockCompressedFormat(PixelFormat) || IsASTCBlockCompressedTextureFormat(PixelFormat) || IsETCBlockCompressedPixelFormat(PixelFormat)
```

<a id="sym-1227940"></a>

## IsHDR

Source/Runtime/Core/Public/PixelFormat.h, строка 347 · function

```
bool IsHDR(EPixelFormat PixelFormat)
```

AST · строки 347–351

```
349 Возвращает PixelFormat == PF_FloatRGBA || PixelFormat == PF_BC6H || PixelFormat == PF_R16F || PixelFormat == PF_R32_FLOAT || PixelFormat == PF_A32B32G32R32F || PixelFormat == PF_ASTC_4x4_HDR || PixelFormat == PF_ASTC_6x6_HDR || PixelFormat == PF_ASTC_8x8_HDR || PixelFormat == PF_ASTC_10x10_HDR || PixelFormat == PF_ASTC_12x12_HDR
```

<a id="sym-1227941"></a>

## IsInteger

Source/Runtime/Core/Public/PixelFormat.h, строка 353 · function

```
bool IsInteger(EPixelFormat PixelFormat)
```

AST · строки 353–379

```
355 Операция — PRAGMA_DISABLE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
356 Выбор ветви — switch (PixelFormat)
358   Ветка PF_R32_UINT
359   Ветка PF_R32_SINT
360   Ветка PF_R16_UINT
361   Ветка PF_R16_SINT
362   Ветка PF_R16G16B16A16_UINT
363   Ветка PF_R16G16B16A16_SINT
364   Ветка PF_R32G32B32A32_UINT
365   Ветка PF_R16G16_UINT
366   Ветка PF_R8_UINT
367   Ветка PF_R8G8B8A8_UINT
368   Ветка PF_R32G32_UINT
369   Ветка PF_R8G8_UINT
370   Ветка PF_R32G32B32_UINT
371   Ветка PF_R32G32B32_SINT
372   Ветка PF_R8_SINT
373   Ветка PF_R64_UINT
374   Ветка PF_R16G16_SINT
375     Возвращает true
377 Операция — PRAGMA_RESTORE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
378 Возвращает false
```

<a id="sym-1227942"></a>

## IsFloatFormat

Source/Runtime/Core/Public/PixelFormat.h, строка 382 · function

```
bool IsFloatFormat(EPixelFormat Format)
```

AST · строки 382–401

```
384 Операция — PRAGMA_DISABLE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
385 Выбор ветви — switch (Format)
387   Ветка PF_A32B32G32R32F
388   Ветка PF_FloatRGB
389   Ветка PF_FloatRGBA
390   Ветка PF_R32_FLOAT
391   Ветка PF_G16R16F
392   Ветка PF_G16R16F_FILTER
393   Ветка PF_G32R32F
394   Ветка PF_R16F
395   Ветка PF_R16F_FILTER
396   Ветка PF_FloatR11G11B10
397     Возвращает true
399 Операция — PRAGMA_RESTORE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
400 Возвращает false
```

<a id="sym-1227943"></a>

## IsDepthOrStencilFormat

Source/Runtime/Core/Public/PixelFormat.h, строка 403 · function

```
bool IsDepthOrStencilFormat(EPixelFormat Format)
```

AST · строки 403–417

```
405 Операция — PRAGMA_DISABLE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
406 Выбор ветви — switch (Format)
408   Ветка PF_D24
409   Ветка PF_DepthStencil
410   Ветка PF_X24_G8
411   Ветка PF_ShadowDepth
412   Ветка PF_R32_FLOAT
413     Возвращает true
415 Операция — PRAGMA_RESTORE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
416 Возвращает false
```

<a id="sym-1227944"></a>

## IsStencilFormat

Source/Runtime/Core/Public/PixelFormat.h, строка 419 · function

```
bool IsStencilFormat(EPixelFormat Format)
```

AST · строки 419–430

```
421 Операция — PRAGMA_DISABLE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
422 Выбор ветви — switch (Format)
424   Ветка PF_DepthStencil
425   Ветка PF_X24_G8
426     Возвращает true
428 Операция — PRAGMA_RESTORE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
429 Возвращает false
```

<a id="sym-1227945"></a>

## IsDXTCBlockCompressedTextureFormat

Source/Runtime/Core/Public/PixelFormat.h, строка 432 · function

```
bool IsDXTCBlockCompressedTextureFormat(EPixelFormat PixelFormat)
```

AST · строки 432–449

```
434 Операция — PRAGMA_DISABLE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
435 Выбор ветви — switch (PixelFormat)
437   Ветка PF_DXT1
438   Ветка PF_DXT3
439   Ветка PF_DXT5
440   Ветка PF_BC4
441   Ветка PF_BC5
442   Ветка PF_BC6H
443   Ветка PF_BC7
444     Возвращает true
445   Ветка default
446     Возвращает false
448 Операция — PRAGMA_RESTORE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
```

<a id="sym-1227946"></a>

## RequiresBlock4Alignment

Source/Runtime/Core/Public/PixelFormat.h, строка 451 · function

```
UE_FORCEINLINE_HINT bool RequiresBlock4Alignment(EPixelFormat PixelFormat)
```

Возвращает результат IsDXTCBlockCompressedTextureFormat с аргументами PixelFormat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–455

```
454 Возвращает IsDXTCBlockCompressedTextureFormat(PixelFormat)
```

<a id="sym-1227947"></a>

## FPixelFormatInfo::FPixelFormatInfo

Source/Runtime/Core/Public/PixelFormat.h, строка 464 · prototype

```
FPixelFormatInfo::FPixelFormatInfo()
```

Явное объявление · строки 464–464

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1227948"></a>

## FPixelFormatInfo::FPixelFormatInfo

Source/Runtime/Core/Public/PixelFormat.h, строка 465 · prototype

```
FPixelFormatInfo::FPixelFormatInfo(EPixelFormat InUnrealFormat,const TCHAR * InName,int32 InBlockSizeX,int32 InBlockSizeY,int32 InBlockSizeZ,int32 InBlockBytes,int32 InNumComponents,bool InSupported)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200400)

<a id="sym-1227949"></a>

## FPixelFormatInfo::Get2DImageSizeInBytes

Source/Runtime/Core/Public/PixelFormat.h, строка 500 · prototype

```
uint64 FPixelFormatInfo::Get2DImageSizeInBytes(uint32 InWidth,uint32 InHeight) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200406)

Комментарий исходника

```
Get 2D/3D image/texture size in bytes. This is for storage of the encoded image data, and does not adjust
for any GPU alignment/padding constraints. It is also not valid for tiled or packed mip tails (i.e. cooked mips 
for consoles). Only use these when you know you're working with bog standard textures/images in block based pixel formats.
```

<a id="sym-1227950"></a>

## FPixelFormatInfo::Get2DTextureMipSizeInBytes

Source/Runtime/Core/Public/PixelFormat.h, строка 501 · prototype

```
uint64 FPixelFormatInfo::Get2DTextureMipSizeInBytes(uint32 InTextureWidth,uint32 InTextureHeight,uint32 InMipIndex) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200407)

<a id="sym-1227951"></a>

## FPixelFormatInfo::Get2DTextureSizeInBytes

Source/Runtime/Core/Public/PixelFormat.h, строка 502 · prototype

```
uint64 FPixelFormatInfo::Get2DTextureSizeInBytes(uint32 InTextureWidth,uint32 InTextureHeight,uint32 InMipCount) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200408)

<a id="sym-1227952"></a>

## FPixelFormatInfo::Get3DImageSizeInBytes

Source/Runtime/Core/Public/PixelFormat.h, строка 503 · prototype

```
uint64 FPixelFormatInfo::Get3DImageSizeInBytes(uint32 InWidth,uint32 InHeight,uint32 InDepth) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200401)

<a id="sym-1227953"></a>

## FPixelFormatInfo::Get3DTextureMipSizeInBytes

Source/Runtime/Core/Public/PixelFormat.h, строка 504 · prototype

```
uint64 FPixelFormatInfo::Get3DTextureMipSizeInBytes(uint32 InTextureWidth,uint32 InTextureHeight,uint32 InTextureDepth,uint32 InMipIndex) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200402)

<a id="sym-1227954"></a>

## FPixelFormatInfo::Get3DTextureSizeInBytes

Source/Runtime/Core/Public/PixelFormat.h, строка 505 · prototype

```
uint64 FPixelFormatInfo::Get3DTextureSizeInBytes(uint32 InTextureWidth,uint32 InTextureHeight,uint32 InTextureDepth,uint32 InMipCount) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200403)

<a id="sym-1227955"></a>

## FPixelFormatInfo::GetBlockCountForWidth

Source/Runtime/Core/Public/PixelFormat.h, строка 510 · prototype

```
uint64 FPixelFormatInfo::GetBlockCountForWidth(uint32 InWidth) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200404)

Комментарий исходника

```
Get the number of compressed blocks necessary to hold the given dimensions.
```

<a id="sym-1227956"></a>

## FPixelFormatInfo::GetBlockCountForHeight

Source/Runtime/Core/Public/PixelFormat.h, строка 511 · prototype

```
uint64 FPixelFormatInfo::GetBlockCountForHeight(uint32 InHeight) const
```

[Разбор связанной реализации](symbols-1201.md#sym-1200405)

<a id="sym-1227957"></a>

## GetPixelFormatString

Source/Runtime/Core/Public/PixelFormat.h, строка 520 · prototype

```
const TCHAR * GetPixelFormatString(EPixelFormat InPixelFormat)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200409)

Комментарий исходника

```
enum to string
Note this is not the FPixelFormatInfo::Name
@return e.g. "PF_B8G8R8A8"
```

<a id="sym-1227958"></a>

## GetPixelFormatFromString

Source/Runtime/Core/Public/PixelFormat.h, строка 526 · prototype

```
EPixelFormat GetPixelFormatFromString(const TCHAR * InPixelFormatStr)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200410)

Комментарий исходника

```
string to enum (not case sensitive)
Note this is not the FPixelFormatInfo::Name
@param InPixelFormatStr e.g. "PF_B8G8R8A8", must not not be 0
```

<a id="sym-1227959"></a>

## UE::PixelFormat::HasCapabilities

Source/Runtime/Core/Public/PixelFormat.h, строка 533 · function

```
bool UE::PixelFormat::HasCapabilities(EPixelFormat InFormat,EPixelFormatCapabilities InCapabilities)
```

Возвращает результат EnumHasAllFlags с аргументами GPixelFormats[InFormat].Capabilities, InCapabilities. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–536

```
535 Возвращает EnumHasAllFlags(GPixelFormats[InFormat].Capabilities, InCapabilities)
```

<a id="sym-1227960"></a>

## FPosixOSPlatformProcess::IsFirstInstance

Source/Runtime/Core/Public/PosixOS/PosixOSPlatformProcess.h, строка 16 · prototype

```
bool FPosixOSPlatformProcess::IsFirstInstance()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200932)

Комментарий исходника

```
FPlatformProcess API
```

<a id="sym-1227961"></a>

## FPosixOSPlatformProcess::CeaseBeingFirstInstance

Source/Runtime/Core/Public/PosixOS/PosixOSPlatformProcess.h, строка 17 · prototype

```
void FPosixOSPlatformProcess::CeaseBeingFirstInstance()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200933)

<a id="sym-1227962"></a>

## FPosixOSPlatformProcess::CreateProcessSentinelObject

Source/Runtime/Core/Public/PosixOS/PosixOSPlatformProcess.h, строка 18 · prototype

```
TSharedPtr<IProcessSentinel> FPosixOSPlatformProcess::CreateProcessSentinelObject()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200938)

<a id="sym-1227963"></a>

## FABTest::FABTest

Source/Runtime/Core/Public/ProfilingDebugging/ABTesting.h, строка 31 · prototype

```
FABTest::FABTest()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200939)

<a id="sym-1227964"></a>

## FABTest::TickAndGetCommand

Source/Runtime/Core/Public/ProfilingDebugging/ABTesting.h, строка 34 · prototype

```
const TCHAR * FABTest::TickAndGetCommand()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200942)

Комментарий исходника

```
returns a command to execute, if any.
```

<a id="sym-1227965"></a>

## FABTest::IsActive

Source/Runtime/Core/Public/ProfilingDebugging/ABTesting.h, строка 36 · function

```
bool FABTest::IsActive()
```

AST · строки 36–39

```
38 Возвращает bABTestActive
```

<a id="sym-1227966"></a>

## FABTest::ReportScopeTime

Source/Runtime/Core/Public/ProfilingDebugging/ABTesting.h, строка 41 · function

```
void FABTest::ReportScopeTime(double ScopeTime)
```

AST · строки 41–44

```
43 Обновляет TotalScopeTimeInFrame операцией += с ScopeTime
```

<a id="sym-1227967"></a>

## FABTest::GetDoFirstScopeTest

Source/Runtime/Core/Public/ProfilingDebugging/ABTesting.h, строка 46 · function

```
bool FABTest::GetDoFirstScopeTest() const
```

Результат определяет оператор == для левого операнда CurrentTest и правого операнда 0.

AST · строки 46–49

```
48 Возвращает CurrentTest == 0
```

<a id="sym-1227968"></a>

## FABTest::Get

Source/Runtime/Core/Public/ProfilingDebugging/ABTesting.h, строка 51 · prototype

```
FABTest & FABTest::Get()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200943)

<a id="sym-1227969"></a>

## FABTest::ABTestCmdFunc

Source/Runtime/Core/Public/ProfilingDebugging/ABTesting.h, строка 53 · prototype

```
void FABTest::ABTestCmdFunc(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200944)

<a id="sym-1227970"></a>

## FABTest::StaticIsActive

Source/Runtime/Core/Public/ProfilingDebugging/ABTesting.h, строка 55 · function

```
bool FABTest::StaticIsActive()
```

AST · строки 55–58

```
57 Возвращает Get().bABTestActive
```

<a id="sym-1227971"></a>

## FABTest::StartFrameLog

Source/Runtime/Core/Public/ProfilingDebugging/ABTesting.h, строка 62 · prototype

```
void FABTest::StartFrameLog()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200940)

<a id="sym-1227972"></a>

## FABTest::FrameLogTick

Source/Runtime/Core/Public/ProfilingDebugging/ABTesting.h, строка 63 · prototype

```
void FABTest::FrameLogTick(double Delta)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200941)

<a id="sym-1227973"></a>

## FABTest::Start

Source/Runtime/Core/Public/ProfilingDebugging/ABTesting.h, строка 65 · prototype

```
void FABTest::Start(FString * InABTestCmds,bool bScopeTest)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200946)

<a id="sym-1227974"></a>

## FABTest::Stop

Source/Runtime/Core/Public/ProfilingDebugging/ABTesting.h, строка 66 · prototype

```
void FABTest::Stop()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200945)

<a id="sym-1227975"></a>

## FABTest::SwitchTest

Source/Runtime/Core/Public/ProfilingDebugging/ABTesting.h, строка 68 · prototype

```
const TCHAR * FABTest::SwitchTest(int32 Index)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200947)

<a id="sym-1227976"></a>

## FScopedABTimer::FScopedABTimer

Source/Runtime/Core/Public/ProfilingDebugging/ABTesting.h, строка 114 · function

```
FScopedABTimer::FScopedABTimer()
```

AST · строки 114–119

```
115 Инициализирует — : FDurationTimer(TimerData) , TimerData(0)
118 Вызывает Start()
```

<a id="sym-1227977"></a>

## FScopedABTimer::~FScopedABTimer

Source/Runtime/Core/Public/ProfilingDebugging/ABTesting.h, строка 122 · function

```
FScopedABTimer::~FScopedABTimer()
```

AST · строки 122–126

```
124 Вызывает Stop()
125 Вызывает FABTest::Get().ReportScopeTime(Accumulator)
```

<a id="sym-1227978"></a>

## FABTest::StaticIsActive

Source/Runtime/Core/Public/ProfilingDebugging/ABTesting.h, строка 138 · function

```
bool FABTest::StaticIsActive()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–141

```
140 Возвращает false
```

<a id="sym-1227979"></a>

## FAllocOpBase::WriteHeader

Source/Runtime/Core/Public/ProfilingDebugging/AllocLogRecordingPlayback.h, строка 24 · function

```
int32 FAllocOpBase::WriteHeader(ANSICHAR * Dest)
```

Возвращает результат FCStringAnsi::Sprintf с аргументами Dest, "Operation,FrameNumber,AllocIndex". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает FCStringAnsi::Sprintf(Dest, "Operation,FrameNumber,AllocIndex")
```

<a id="sym-1227980"></a>

## FAllocOpBase::WriteValueStrings

Source/Runtime/Core/Public/ProfilingDebugging/AllocLogRecordingPlayback.h, строка 29 · function

```
int32 FAllocOpBase::WriteValueStrings(ANSICHAR * Dest) const
```

Возвращает результат FCStringAnsi::Sprintf с аргументами Dest, "%s,%d,%lld", bIsFree ? "Free" : "Alloc", FrameNumber, AllocIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FCStringAnsi::Sprintf(Dest, "%s,%d,%lld", bIsFree ? "Free" : "Alloc", FrameNumber, AllocIndex)
```

<a id="sym-1227981"></a>

## FAllocOpBase::ParseValueStrings

Source/Runtime/Core/Public/ProfilingDebugging/AllocLogRecordingPlayback.h, строка 34 · function

```
int32 FAllocOpBase::ParseValueStrings(const TArray<FString> & ValueStrings)
```

AST · строки 34–57

```
36 Если (ValueStrings.Num() < 3)
38   Возвращает -1
41 Если (ValueStrings[0] == TEXT("Alloc"))
43   Записывает в bIsFree значение false
45 Иначе
45   Если (ValueStrings[0] == TEXT("Free"))
47     Записывает в bIsFree значение true
49   Иначе
51     Возвращает -1
54 Записывает в FrameNumber значение FCString::Atoi(*ValueStrings[1])
55 Записывает в AllocIndex значение FCString::Atoi64(*ValueStrings[2])
56 Возвращает 3
```

<a id="sym-1227982"></a>

## TAllocRecordingLog::WriteLineBuffer

Source/Runtime/Core/Public/ProfilingDebugging/AllocLogRecordingPlayback.h, строка 85 · function

```
void TAllocRecordingLog::WriteLineBuffer(int32 NumCharacters)
```

AST · строки 85–91

```
87 Если (NumCharacters > 0 && NumCharacters < MAX_SPRINTF)
89   Вызывает OutputFile->Serialize((void*)LineBuffer, NumCharacters)
```

<a id="sym-1227983"></a>

## TAllocRecordingLog::TAllocRecordingLog

Source/Runtime/Core/Public/ProfilingDebugging/AllocLogRecordingPlayback.h, строка 101 · function

```
TAllocRecordingLog::TAllocRecordingLog(const FString & Filename,ArgTypes &&...Args)
```

AST · строки 101–112

```
102 Инициализирует — : FModifier(Forward<ArgTypes>(Args)...) , CurrentAllocationIndex(0)
105 Записывает в OutputFile значение MakeShareable(IFileManager::Get().CreateFileWriter(*Filename))
106 Если (!OutputFile)
108   Вызывает HandleFatalError(*FString::Printf(TEXT("Failed to create allocation log file \"%s\". Capture will not start."), *Filename))
110 Вызывает HandleDisplayMessage(*FString::Printf(TEXT("Recording allocations to file: %s"), *Filename))
111 Вызывает WriteLineBuffer(FAllocOp::WriteHeader(LineBuffer))
```

<a id="sym-1227984"></a>

## TAllocRecordingLog::RecordAlloc

Source/Runtime/Core/Public/ProfilingDebugging/AllocLogRecordingPlayback.h, строка 115 · function

```
int64 TAllocRecordingLog::RecordAlloc(ArgTypes &&...Args)
```

AST · строки 115–128

```
117 Объявляет — FAllocOp Op(Forward<ArgTypes>(Args)...);
118 Записывает в Op.bIsFree значение false
119 Если (ShouldRecordAlloc(Op))
121   Объявляет — FScopeLock Lock(&CS);
122   Записывает в Op.AllocIndex значение CurrentAllocationIndex++
123   Записывает в Op.FrameNumber значение GFrameNumberRenderThread
124   Вызывает WriteLineBuffer(Op.WriteValueStrings(LineBuffer))
125   Возвращает Op.AllocIndex
127 Возвращает INDEX_NONE
```

<a id="sym-1227985"></a>

## TAllocRecordingLog::RecordFree

Source/Runtime/Core/Public/ProfilingDebugging/AllocLogRecordingPlayback.h, строка 130 · function

```
void TAllocRecordingLog::RecordFree(int64 AllocIndex)
```

AST · строки 130–141

```
132 Если (AllocIndex != INDEX_NONE)
134   Объявляет — FScopeLock Lock(&CS);
135   Объявляет — FAllocOp Op;
136   Записывает в Op.bIsFree значение true
137   Записывает в Op.AllocIndex значение AllocIndex
138   Записывает в Op.FrameNumber значение GFrameNumberRenderThread
139   Вызывает WriteLineBuffer(Op.WriteValueStrings(LineBuffer))
```

<a id="sym-1227986"></a>

## TAllocPlaybackLog::TAllocPlaybackLog

Source/Runtime/Core/Public/ProfilingDebugging/AllocLogRecordingPlayback.h, строка 194 · function

```
TAllocPlaybackLog::TAllocPlaybackLog(FFilterType InFilter,ArgTypes &&...Args)
```

AST · строки 194–197

```
195 Инициализирует — : FModifier(Forward<ArgTypes>(Args)...) , CurrentFilter(InFilter)
197 Пустое тело функции.
```

<a id="sym-1227987"></a>

## TAllocPlaybackLog::Load

Source/Runtime/Core/Public/ProfilingDebugging/AllocLogRecordingPlayback.h, строка 199 · function

```
void TAllocPlaybackLog::Load(FString & Filename)
```

AST · строки 199–242

```
201 Объявляет — TArray<FString> AllocLog;
202 Если (!FFileHelper::LoadFileToStringArray(AllocLog, *Filename))
204   Вызывает HandleFatalError(*FString::Printf(TEXT("Failed to load alloc log %s"), *Filename))
207 Объявляет — TMap<int64, FFilterType> AllocFilters;
208 Цикл — for (int32 LineIndex = 1; LineIndex < AllocLog.Num(); ++LineIndex)
210   Объявляет — const FString& Line = AllocLog[LineIndex];
211   Объявляет — TArray<FString> ValueStrings;
212   Вызывает Line.ParseIntoArray(ValueStrings, TEXT(","))
214   Объявляет — FAllocOp Op;
215   Если (Op.ParseValueStrings(ValueStrings) < 0)
217     Переходит к следующей итерации — continue;
220   Если (Op.bIsFree)
223     Объявляет — const FFilterType* FilterFind = AllocFilters.Find(Op.AllocIndex);
224     Если (!FilterFind)
227       Переходит к следующей итерации — continue;
229     Вызывает Op.SetFilter(*FilterFind)
231   Иначе
233     Вызывает AllocFilters.Add(Op.AllocIndex, Op.GetFilter())
237   Если (Op.MatchFilter(CurrentFilter))
239     Вызывает Ops.Add(Op)
```

<a id="sym-1227988"></a>

## TAllocPlaybackLog::Play

Source/Runtime/Core/Public/ProfilingDebugging/AllocLogRecordingPlayback.h, строка 244 · function

```
void TAllocPlaybackLog::Play(int32 MaxOpCount=INT32_MAX)
```

AST · строки 244–300

```
246 Объявляет — const int32 NumIterations = OnPlaybackStart();
247 Объявляет — const int32 OpCount = FMath::Min(MaxOpCount, Ops.Num());
248 Объявляет — bool bStartNewFrame = true;
249 Объявляет — TMap<int64, FAllocType> AllocMap;
251 Цикл — for (int32 Iteration = 0; Iteration < NumIterations; ++Iteration)
253   Цикл — for (int32 OpIndex = 0; OpIndex < OpCount; ++OpIndex)
255     Объявляет — const FAllocOp& Op = Ops[OpIndex];
257     Если (bStartNewFrame)
259       Вызывает OnNewPlaybackFrame()
260       Записывает в bStartNewFrame значение false
263     Если (Op.bIsFree)
265       Объявляет — FAllocType* AllocEntry = AllocMap.Find(Op.AllocIndex);
266       Если (AllocEntry)
268         Вызывает OnFree(*AllocEntry)
269         Вызывает AllocMap.Remove(Op.AllocIndex)
272     Иначе
274       Объявляет — FAllocType Allocation = OnAlloc(Op);
275       Если (IsValidAllocation(Allocation))
277         Если (!AllocMap.Find(Op.AllocIndex))
279           Вызывает AllocMap.Add(Op.AllocIndex, MoveTemp(Allocation))
281         Иначе
283           Вызывает OnFree(Allocation)
284           Вызывает HandleErrorMessage(*FString::Printf(TEXT("Duplicated allocation with index %lld found. This should not happen. The log may be corrupted."), Op.AllocIndex))
290     Объявляет — int32 NextFrameNumber = OpIndex < OpCount - 1 ? Ops[OpIndex + 1].FrameNumber : -1;
291     Если (Op.FrameNumber != NextFrameNumber)
293       Вызывает OnEndPlaybackFrame()
294       Записывает в bStartNewFrame значение true
299 Вызывает OnPlaybackEnd(OpCount)
```

<a id="sym-1227989"></a>

## UE_TRACE_CHANNEL_EXTERN

Source/Runtime/Core/Public/ProfilingDebugging/AssetMetadataTrace.h, строка 20 · prototype

```
UE_TRACE_CHANNEL_EXTERN(AssetMetadataChannel)
```

[Одноимённые определения макроса](macros.md#macro-1989)

Комментарий исходника

```
Channel that asset metadata is output on
```

<a id="sym-1227990"></a>

## FBootProfiling::GetBootDuration

Source/Runtime/Core/Public/ProfilingDebugging/BootProfiling.h, строка 11 · prototype

```
double FBootProfiling::GetBootDuration()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200987)

<a id="sym-1227991"></a>

## FBootProfiling::GetPreInitPreStartupScreenDuration

Source/Runtime/Core/Public/ProfilingDebugging/BootProfiling.h, строка 12 · prototype

```
double FBootProfiling::GetPreInitPreStartupScreenDuration()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200988)

<a id="sym-1227992"></a>

## FBootProfiling::GetPreInitPostStartupScreenDuration

Source/Runtime/Core/Public/ProfilingDebugging/BootProfiling.h, строка 13 · prototype

```
double FBootProfiling::GetPreInitPostStartupScreenDuration()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200989)

<a id="sym-1227993"></a>

## FBootProfiling::GetEngineInitDuration

Source/Runtime/Core/Public/ProfilingDebugging/BootProfiling.h, строка 14 · prototype

```
double FBootProfiling::GetEngineInitDuration()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200990)

<a id="sym-1227994"></a>

## FBootProfiling::InitCounters

Source/Runtime/Core/Public/ProfilingDebugging/BootProfiling.h, строка 24 · prototype

```
void FBootProfiling::InitCounters()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200994)

Комментарий исходника

```
These are to be called at the appropriate time during EngineInit
```

<a id="sym-1227995"></a>

## FBootProfiling::OnPreInitPreStartupScreenComplete

Source/Runtime/Core/Public/ProfilingDebugging/BootProfiling.h, строка 25 · prototype

```
void FBootProfiling::OnPreInitPreStartupScreenComplete()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200991)

<a id="sym-1227996"></a>

## FBootProfiling::OnPreInitPostStartupScreenComplete

Source/Runtime/Core/Public/ProfilingDebugging/BootProfiling.h, строка 26 · prototype

```
void FBootProfiling::OnPreInitPostStartupScreenComplete()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200992)

<a id="sym-1227997"></a>

## FBootProfiling::OnInitComplete

Source/Runtime/Core/Public/ProfilingDebugging/BootProfiling.h, строка 27 · prototype

```
void FBootProfiling::OnInitComplete()
```

[Разбор связанной реализации](symbols-1201.md#sym-1200993)

<a id="sym-1227998"></a>

## FBootProfiling::AddBlockingDialogDuration

Source/Runtime/Core/Public/ProfilingDebugging/BootProfiling.h, строка 30 · prototype

```
void FBootProfiling::AddBlockingDialogDuration(double Seconds)
```

[Разбор связанной реализации](symbols-1201.md#sym-1201000)

Комментарий исходника

```
Accumulate time spent in blocking dialogs (e.g. driver denylist) during boot.
```

<a id="sym-1227999"></a>

## FBootProfiling::GetBlockingDialogDuration

Source/Runtime/Core/Public/ProfilingDebugging/BootProfiling.h, строка 33 · prototype

```
double FBootProfiling::GetBlockingDialogDuration()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201001)

Комментарий исходника

```
Returns total time spent in blocking dialogs during boot.
```

<a id="sym-1228000"></a>

## FBootProfiling::GetAppSuspendedCounter

Source/Runtime/Core/Public/ProfilingDebugging/BootProfiling.h, строка 38 · prototype

```
int FBootProfiling::GetAppSuspendedCounter(ECounterPhase phase)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200998)

Комментарий исходника

```
Returns the amount of times the app has been suspended (mobile/switch) during the specified phase.
NOTE: returns -1 when an incorrect phase is passed.
```

