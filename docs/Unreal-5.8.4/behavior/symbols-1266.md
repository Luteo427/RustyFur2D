# Записи 1265001–1266000

[По модулям](README.md) · [Предыдущий том](symbols-1265.md) · [Следующий том](symbols-1267.md)

<a id="sym-1265001"></a>

## UE::CoreUObject::Private::Tests::MockReadOnlyFileHandle::SeekFromEnd

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 47 · function

```
bool UE::CoreUObject::Private::Tests::MockReadOnlyFileHandle::SeekFromEnd(int64 NewPositionRelativeToEnd=0)
```

AST · строки 47–51

```
49 Записывает в Pos значение Size - NewPositionRelativeToEnd
50 Возвращает true
```

<a id="sym-1265002"></a>

## UE::CoreUObject::Private::Tests::MockReadOnlyFileHandle::Read

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 53 · function

```
bool UE::CoreUObject::Private::Tests::MockReadOnlyFileHandle::Read(uint8 * Destination,int64 BytesToRead)
```

AST · строки 53–57

```
55 Вызывает FMemory::Memcpy(Destination, Data + Pos, BytesToRead)
56 Возвращает true
```

<a id="sym-1265003"></a>

## UE::CoreUObject::Private::Tests::MockReadOnlyFileHandle::ReadAt

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 59 · function

```
bool UE::CoreUObject::Private::Tests::MockReadOnlyFileHandle::ReadAt(uint8 * Destination,int64 BytesToRead,int64 Offset)
```

AST · строки 59–63

```
61 Вызывает FMemory::Memcpy(Destination, Data + Offset, BytesToRead)
62 Возвращает true
```

<a id="sym-1265004"></a>

## UE::CoreUObject::Private::Tests::MockReadOnlyFileHandle::Tell

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 65 · function

```
int64 UE::CoreUObject::Private::Tests::MockReadOnlyFileHandle::Tell()
```

AST · строки 65–65

```
65 Возвращает Pos
```

<a id="sym-1265005"></a>

## UE::CoreUObject::Private::Tests::MockReadOnlyFileHandle::Write

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 66 · function

```
bool UE::CoreUObject::Private::Tests::MockReadOnlyFileHandle::Write(const uint8 * Source,int64 BytesToWrite)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–66

```
66 Возвращает false
```

<a id="sym-1265006"></a>

## UE::CoreUObject::Private::Tests::MockReadOnlyFileHandle::Flush

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 67 · function

```
bool UE::CoreUObject::Private::Tests::MockReadOnlyFileHandle::Flush(const bool bFullFlush=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-1265007"></a>

## UE::CoreUObject::Private::Tests::MockReadOnlyFileHandle::Truncate

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 68 · function

```
bool UE::CoreUObject::Private::Tests::MockReadOnlyFileHandle::Truncate(int64 NewSize)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-1265008"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::MockPlatformFile

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 79 · function

```
UE::CoreUObject::Private::Tests::MockPlatformFile::MockPlatformFile(IPlatformFile & File)
```

AST · строки 79–82

```
80 Инициализирует — : PlatformFile(File)
81 Пустое тело функции.
```

<a id="sym-1265009"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::Initialize

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 84 · function

```
bool UE::CoreUObject::Private::Tests::MockPlatformFile::Initialize(IPlatformFile * Inner,const TCHAR * CmdLine)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 84–84

```
84 Возвращает false
```

<a id="sym-1265010"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::GetLowerLevel

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 85 · function

```
IPlatformFile * UE::CoreUObject::Private::Tests::MockPlatformFile::GetLowerLevel()
```

Применяет унарный оператор & к PlatformFile и возвращает результат.

AST · строки 85–85

```
85 Возвращает &PlatformFile
```

<a id="sym-1265011"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::SetLowerLevel

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 86 · function

```
void UE::CoreUObject::Private::Tests::MockPlatformFile::SetLowerLevel(IPlatformFile * NewLowerLevel)
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1265012"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::GetName

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 87 · function

```
const TCHAR * UE::CoreUObject::Private::Tests::MockPlatformFile::GetName() const
```

Возвращает результат TEXT с аргументами "MockPlatformFile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает TEXT("MockPlatformFile")
```

<a id="sym-1265013"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::FileExists

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 88 · function

```
bool UE::CoreUObject::Private::Tests::MockPlatformFile::FileExists(const TCHAR * Filename)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–88

```
88 Возвращает false
```

<a id="sym-1265014"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::FileSize

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 89 · function

```
int64 UE::CoreUObject::Private::Tests::MockPlatformFile::FileSize(const TCHAR * Filename)
```

AST · строки 89–89

```
89 Возвращает 0
```

<a id="sym-1265015"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::DeleteFile

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 90 · function

```
bool UE::CoreUObject::Private::Tests::MockPlatformFile::DeleteFile(const TCHAR * Filename)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–90

```
90 Возвращает false
```

<a id="sym-1265016"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::IsReadOnly

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 91 · function

```
bool UE::CoreUObject::Private::Tests::MockPlatformFile::IsReadOnly(const TCHAR * Filename)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–91

```
91 Возвращает false
```

<a id="sym-1265017"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::MoveFile

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 92 · function

```
bool UE::CoreUObject::Private::Tests::MockPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–92

```
92 Возвращает false
```

<a id="sym-1265018"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::SetReadOnly

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 93 · function

```
bool UE::CoreUObject::Private::Tests::MockPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 93–93

```
93 Возвращает false
```

<a id="sym-1265019"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::GetTimeStamp

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 94 · function

```
FDateTime UE::CoreUObject::Private::Tests::MockPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

Возвращает результат FDateTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает FDateTime()
```

<a id="sym-1265020"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::SetTimeStamp

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 95 · function

```
void UE::CoreUObject::Private::Tests::MockPlatformFile::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1265021"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::GetAccessTimeStamp

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 96 · function

```
FDateTime UE::CoreUObject::Private::Tests::MockPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

Возвращает результат FDateTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает FDateTime()
```

<a id="sym-1265022"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::GetFilenameOnDisk

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 97 · function

```
FString UE::CoreUObject::Private::Tests::MockPlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает TEXT("")
```

<a id="sym-1265023"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::OpenWrite

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 98 · function

```
IFileHandle * UE::CoreUObject::Private::Tests::MockPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend=false,bool bAllowRead=false)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 98–98

```
98 Возвращает nullptr
```

<a id="sym-1265024"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::DirectoryExists

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 99 · function

```
bool UE::CoreUObject::Private::Tests::MockPlatformFile::DirectoryExists(const TCHAR * Directory)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 99–99

```
99 Возвращает false
```

<a id="sym-1265025"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::CreateDirectory

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 100 · function

```
bool UE::CoreUObject::Private::Tests::MockPlatformFile::CreateDirectory(const TCHAR * Directory)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–100

```
100 Возвращает false
```

<a id="sym-1265026"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::DeleteDirectory

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 101 · function

```
bool UE::CoreUObject::Private::Tests::MockPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–101

```
101 Возвращает false
```

<a id="sym-1265027"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::GetStatData

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 102 · function

```
FFileStatData UE::CoreUObject::Private::Tests::MockPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

Возвращает результат FFileStatData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает FFileStatData()
```

<a id="sym-1265028"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::IterateDirectory

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 103 · function

```
bool UE::CoreUObject::Private::Tests::MockPlatformFile::IterateDirectory(const TCHAR * Directory,FDirectoryVisitor & Visitor)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–103

```
103 Возвращает false
```

<a id="sym-1265029"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::IterateDirectoryStat

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 104 · function

```
bool UE::CoreUObject::Private::Tests::MockPlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitor & Visitor)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 104–104

```
104 Возвращает false
```

<a id="sym-1265030"></a>

## UE::CoreUObject::Private::Tests::MockPlatformFile::OpenRead

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 106 · function

```
IFileHandle * UE::CoreUObject::Private::Tests::MockPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite=false)
```

AST · строки 106–114

```
108 Объявляет — TFunction<IFileHandle* ()>* Handle = Files.Find(Filename);
109 Если (Handle)
111   Возвращает (*Handle)()
113 Возвращает nullptr
```

<a id="sym-1265031"></a>

## UE::CoreUObject::Private::Tests::FProcessor::HandleTokenStreamObjectReference

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 123 · prototype

```
void UE::CoreUObject::Private::Tests::FProcessor::HandleTokenStreamObjectReference(FGCArrayStruct & ObjectsToSerializeStruct,UObject * ReferencingObject,UObject * & Object,UE::GC::FTokenId,EGCTokenType,bool)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265032)

<a id="sym-1265032"></a>

## UE::CoreUObject::Private::Tests::FProcessor::HandleTokenStreamObjectReference

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 126 · function

```
void UE::CoreUObject::Private::Tests::FProcessor::HandleTokenStreamObjectReference(FGCArrayStruct & ObjectsToSerializeStruct,UObject * ReferencingObject,UObject * & Object,UE::GC::FTokenId,EGCTokenType,bool)
```

AST · строки 126–128

```
127 Пустое тело функции.
```

<a id="sym-1265033"></a>

## UE::CoreUObject::Private::Tests::FPlatformFileManager::Get

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 138 · prototype

```
MockPlatformFile MockFile (.GetPlatformFile ()) UE::CoreUObject::Private::Tests::FPlatformFileManager::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265034"></a>

## UE::CoreUObject::Private::Tests::__anon98888e390102

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 140 · function

```
UE::CoreUObject::Private::Tests::__anon98888e390102()
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [PluginText]
141 Возвращает new MockReadOnlyFileHandle((const uint8*)PluginText, FCStringAnsi::Strlen(PluginText), 0u )
```

<a id="sym-1265035"></a>

## UE::CoreUObject::Private::Tests::FPlatformFileManager::Get

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 144 · prototype

```
UE::CoreUObject::Private::Tests::FPlatformFileManager::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265036"></a>

## UE::CoreUObject::Private::Tests::CHECK

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 147 · prototype

```
UE::CoreUObject::Private::Tests::CHECK(RenamedLeakedPackages)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1265037"></a>

## UE::CoreUObject::Private::Tests::CHECK

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 148 · prototype

```
UE::CoreUObject::Private::Tests::CHECK(LeakSeverity)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1265038"></a>

## UE::CoreUObject::Private::Tests::CHECK

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 162 · prototype

```
UE::CoreUObject::Private::Tests::CHECK(Plugin)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1265039"></a>

## UE::CoreUObject::Private::Tests::__anon98888e390202

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 185 · function

```
UE::CoreUObject::Private::Tests::__anon98888e390202(const TCHAR* Message, ELogVerbosity::Type Verbosity, const FName& Category)
```

Лямбда AST · строки 185–188

```
184 Захват лямбды — []
186 Объявляет — bool bFiltered = FCString::Strncmp(Message, TEXT("Marking leaking package"), FCString::Strlen(TEXT("Marking leaking package"))) == 0 && Verbosity == ELogVerbosity::Type::Warning && Category == TEXT("PluginHandlerLog");
187 Возвращает bFiltered
```

<a id="sym-1265040"></a>

## UE::CoreUObject::Private::Tests::FTSTicker::GetCoreTicker

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 191 · prototype

```
UE::CoreUObject::Private::Tests::FTSTicker::GetCoreTicker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265041"></a>

## UE::CoreUObject::Private::Tests::FPlatformFileManager::Get

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 209 · prototype

```
MockPlatformFile MockFile (.GetPlatformFile ()) UE::CoreUObject::Private::Tests::FPlatformFileManager::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265042"></a>

## UE::CoreUObject::Private::Tests::__anon98888e390302

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 211 · function

```
UE::CoreUObject::Private::Tests::__anon98888e390302()
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [PluginText]
212 Возвращает new MockReadOnlyFileHandle((const uint8*)PluginText, FCStringAnsi::Strlen(PluginText), 0u)
```

<a id="sym-1265043"></a>

## UE::CoreUObject::Private::Tests::FPlatformFileManager::Get

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 215 · prototype

```
UE::CoreUObject::Private::Tests::FPlatformFileManager::Get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265044"></a>

## UE::CoreUObject::Private::Tests::CHECK

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 225 · prototype

```
UE::CoreUObject::Private::Tests::CHECK(Plugin)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1265045"></a>

## UE::CoreUObject::Private::Tests::AssetPath

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 235 · prototype

```
FTopLevelAssetPath UE::CoreUObject::Private::Tests::AssetPath(Obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265046"></a>

## UE::CoreUObject::Private::Tests::CHECK

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 236 · prototype

```
UE::CoreUObject::Private::Tests::CHECK(FindObject<UObjectPtrTestClass> (AssetPath))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1265047"></a>

## UE::CoreUObject::Private::Tests::FTSTicker::GetCoreTicker

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 240 · prototype

```
UE::CoreUObject::Private::Tests::FTSTicker::GetCoreTicker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265048"></a>

## __anon40d32cea0102

Source/Runtime/CoreUObject/Tests/PropertyClassTest.cpp, строка 21 · function

```
__anon40d32cea0102(const FObjectRef&, UPackage*, UObject*)
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — []
22 Вызывает FAIL("Unexpected resolve during CheckValidObject")
```

<a id="sym-1265049"></a>

## SUPPRESS_BAD_QUOTED_STRING_WARNING

Source/Runtime/CoreUObject/Tests/PropertyHelpersTest.cpp, строка 219 · prototype

```
SUPPRESS_BAD_QUOTED_STRING_WARNING()
```

[Одноимённые определения макроса](macros.md#macro-1849)

<a id="sym-1265050"></a>

## SUPPRESS_BAD_QUOTED_STRING_WARNING

Source/Runtime/CoreUObject/Tests/PropertyHelpersTest.cpp, строка 230 · prototype

```
SUPPRESS_BAD_QUOTED_STRING_WARNING()
```

[Одноимённые определения макроса](macros.md#macro-1849)

<a id="sym-1265051"></a>

## UE::CreatePayload

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 18 · function

```
FUniqueBuffer UE::CreatePayload(uint64 Size,uint64 Seed=0)
```

AST · строки 18–30

```
20 Объявляет — FUniqueBuffer Buffer = FUniqueBuffer::Alloc(Size);
21 Объявляет — TArrayView<uint64> Values(static_cast<uint64*>(Buffer.GetData()), IntCastChecked<int32>(Size / sizeof(uint64)));
23 Объявляет — uint64 Index = Seed;
24 Перебор — for (uint64& Value : Values)
26   Записывает в Value значение ++Index
29 Возвращает Buffer
```

<a id="sym-1265052"></a>

## UE::CopyPayload

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 32 · function

```
void UE::CopyPayload(FBulkData & BulkData,FMemoryView Src)
```

AST · строки 32–38

```
34 Вызывает BulkData.Lock(LOCK_READ_WRITE)
35 Объявляет — FMutableMemoryView Dst(BulkData.Realloc(Src.GetSize(), 1), Src.GetSize());
36 Вызывает Dst.CopyFrom(Src)
37 Вызывает BulkData.Unlock()
```

<a id="sym-1265053"></a>

## UE::TestBulkDataFlags

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 41 · function

```
bool UE::TestBulkDataFlags(FBulkData & BulkData,uint32 Flags,T && IsSet)
```

AST · строки 41–53

```
43 Объявляет — bool bOk = false;
45 Если (IsSet() == false)
47   Вызывает BulkData.SetBulkDataFlags(Flags)
48   Записывает в bOk значение IsSet()
50 Вызывает BulkData.ResetBulkDataFlags(0)
52 Возвращает bOk
```

<a id="sym-1265054"></a>

## UE::FIoDispatcherTestScope::FIoDispatcherTestScope

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 59 · function

```
UE::FIoDispatcherTestScope::FIoDispatcherTestScope()
```

AST · строки 59–67

```
61 Если (!FIoDispatcher::IsInitialized())
63   Вызывает FIoDispatcher::Initialize()
64   Записывает в bIoDispatcherInitialized значение true
66 Вызывает FIoDispatcher::InitializePostSettings()
```

<a id="sym-1265055"></a>

## UE::FIoDispatcherTestScope::~FIoDispatcherTestScope

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 69 · function

```
UE::FIoDispatcherTestScope::~FIoDispatcherTestScope()
```

AST · строки 69–75

```
71 Если (bIoDispatcherInitialized)
73   Вызывает FIoDispatcher::Shutdown()
```

<a id="sym-1265056"></a>

## UE::Unlock

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 97 · prototype

```
BulkData. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265057"></a>

## UE::Unlock

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 99 · prototype

```
BulkData. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265058"></a>

## UE::Unlock

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 101 · prototype

```
BulkData. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265059"></a>

## UE::Unlock

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 114 · prototype

```
BulkData. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265060"></a>

## UE::DstView

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 148 · prototype

```
FMemoryView UE::DstView(Dst,ExpectedPayloadSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265061"></a>

## UE::DstView

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 168 · prototype

```
FMemoryView UE::DstView(Dst,ExpectedPayloadSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265062"></a>

## UE::SetBulkDataFlags

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 172 · prototype

```
BulkData. UE::SetBulkDataFlags(BULKDATA_AlwaysAllowDiscard)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265063"></a>

## UE::FMemory::Free

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 180 · prototype

```
UE::FMemory::Free(Dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265064"></a>

## UE::Unlock

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 204 · prototype

```
BulkData. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265065"></a>

## UE::SetBulkDataFlags

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 207 · prototype

```
BulkData. UE::SetBulkDataFlags(BULKDATA_AlwaysAllowDiscard)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265066"></a>

## UE::CopyPayload

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 225 · prototype

```
UE::CopyPayload(BulkData,Payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265067"></a>

## UE::RemoveBulkData

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 228 · prototype

```
BulkData. UE::RemoveBulkData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265068"></a>

## UE::__anond0a074d70102

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 236 · function

```
UE::__anond0a074d70102()
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — [&BulkData]
236 Возвращает !BulkData.IsInlined()
```

<a id="sym-1265069"></a>

## UE::__anond0a074d70202

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 237 · function

```
UE::__anond0a074d70202()
```

Лямбда AST · строки 237–237

```
237 Захват лямбды — [&BulkData]
237 Возвращает BulkData.IsInSeparateFile()
```

<a id="sym-1265070"></a>

## UE::__anond0a074d70302

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 238 · function

```
UE::__anond0a074d70302()
```

Лямбда AST · строки 238–238

```
238 Захват лямбды — [&BulkData]
238 Возвращает BulkData.IsOptional()
```

<a id="sym-1265071"></a>

## UE::__anond0a074d70402

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 239 · function

```
UE::__anond0a074d70402()
```

Лямбда AST · строки 239–239

```
239 Захват лямбды — [&BulkData]
239 Возвращает BulkData.IsDuplicateNonOptional()
```

<a id="sym-1265072"></a>

## UE::__anond0a074d70502

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 240 · function

```
UE::__anond0a074d70502()
```

Лямбда AST · строки 240–240

```
240 Захват лямбды — [&BulkData]
240 Возвращает BulkData.IsDataMemoryMapped()
```

<a id="sym-1265073"></a>

## UE::__anond0a074d70602

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 241 · function

```
UE::__anond0a074d70602()
```

Лямбда AST · строки 241–241

```
241 Захват лямбды — [&BulkData]
241 Возвращает BulkData.IsSingleUse()
```

<a id="sym-1265074"></a>

## UE::__anond0a074d70702

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 242 · function

```
UE::__anond0a074d70702()
```

Лямбда AST · строки 242–242

```
242 Захват лямбды — [&BulkData]
242 Возвращает BulkData.IsUsingIODispatcher()
```

<a id="sym-1265075"></a>

## UE::SetIsPersistent

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 258 · prototype

```
Ar. UE::SetIsPersistent(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265076"></a>

## UE::CopyPayload

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 262 · prototype

```
UE::CopyPayload(BulkData,Payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265077"></a>

## UE::SetIsPersistent

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 269 · prototype

```
ReaderAr. UE::SetIsPersistent(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265078"></a>

## UE::Unlock

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 281 · prototype

```
BulkData. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265079"></a>

## UE::SetIsPersistent

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 292 · prototype

```
Ar. UE::SetIsPersistent(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265080"></a>

## UE::SetBulkDataFlags

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 296 · prototype

```
BulkData. UE::SetBulkDataFlags(InvalidFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265081"></a>

## UE::SetIsPersistent

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 304 · prototype

```
ReaderAr. UE::SetIsPersistent(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265082"></a>

## UE::Emplace

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 321 · prototype

```
ExpectedPayloads. UE::Emplace(CreatePayload (PayloadSizes[Idx],Idx))
```

Реализация для этой записи пока не установлена.

<a id="sym-1265083"></a>

## UE::SetIsPersistent

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 325 · prototype

```
Ar. UE::SetIsPersistent(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265084"></a>

## UE::CopyPayload

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 330 · prototype

```
UE::CopyPayload(BulkData,Payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265085"></a>

## UE::SetIsPersistent

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 337 · prototype

```
ReaderAr. UE::SetIsPersistent(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265086"></a>

## UE::Unlock

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 350 · prototype

```
BulkData. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265087"></a>

## UE::SetIsPersistent

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 361 · prototype

```
Ar. UE::SetIsPersistent(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265088"></a>

## UE::CopyPayload

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 365 · prototype

```
UE::CopyPayload(BulkData,Payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265089"></a>

## UE::SetBulkDataFlags

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 366 · prototype

```
BulkData. UE::SetBulkDataFlags(BULKDATA_SerializeCompressedZLIB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265090"></a>

## UE::SetIsPersistent

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 372 · prototype

```
ReaderAr. UE::SetIsPersistent(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265091"></a>

## UE::SetIsPersistent

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 398 · prototype

```
ArFullPayload. UE::SetIsPersistent(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265092"></a>

## UE::SetIsPersistent

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 399 · prototype

```
ArZeroPayload. UE::SetIsPersistent(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265093"></a>

## UE::CopyPayload

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 404 · prototype

```
UE::CopyPayload(BulkData,Payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265094"></a>

## UE::RemoveBulkData

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 409 · prototype

```
BulkData. UE::RemoveBulkData()
```

Комментарий исходника

```
Remove the payload and zero ElementCount
```

<a id="sym-1265095"></a>

## UE::SetIsPersistent

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 421 · prototype

```
ReaderArFullPayload. UE::SetIsPersistent(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265096"></a>

## UE::Unlock

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 432 · prototype

```
BulkData. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265097"></a>

## UE::SetIsPersistent

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 437 · prototype

```
ReaderArZeroPayload. UE::SetIsPersistent(true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265098"></a>

## UE::Lock

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 460 · prototype

```
BulkData. UE::Lock(LOCK_READ_WRITE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265099"></a>

## UE::Unlock

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 462 · prototype

```
BulkData. UE::Unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265100"></a>

## UE::WriteLock

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 465 · prototype

```
TBulkDataScopedWriteLock UE::WriteLock(BulkData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265101"></a>

## UE::ReadLock

Source/Runtime/CoreUObject/Tests/Serialization/BulkDataTests.cpp, строка 492 · prototype

```
TBulkDataScopedReadLock UE::ReadLock(BulkData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265102"></a>

## UE::DerivedDataTest::Private::MakeSharedBuffer

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 25 · function

```
FSharedBuffer UE::DerivedDataTest::Private::MakeSharedBuffer(uint64 & Counter,uint64 Size)
```

AST · строки 25–37

```
27 Объявляет — FUniqueBuffer Unique = FUniqueBuffer::Alloc(Size);
28 Объявляет — TArrayView<uint64> Values(static_cast<uint64*>(Unique.GetData()), IntCastChecked<int32>(Size / sizeof(uint64)));
29 Объявляет — uint64 Index = 0;
30 Перебор — for (uint64& Value : Values)
32   Записывает в Value значение ++Index * Size + Counter
34 Вызывает FMemory::Memset(Values.GetData() + Values.Num(), 0, Size - Values.Num() * sizeof(uint64))
35 Операция — ++Counter
36 Возвращает Unique.MoveToShared()
```

<a id="sym-1265103"></a>

## UE::CHECK_FALSE

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 54 · prototype

```
UE::CHECK_FALSE(Request)
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 64](symbols-1266.md#sym-1265291) · [строка 91](symbols-1266.md#sym-1265294) · [строка 123](symbols-1266.md#sym-1265299) · [строка 148](symbols-1266.md#sym-1265302)

<a id="sym-1265104"></a>

## UE::CHECK_FALSE

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 62 · prototype

```
UE::CHECK_FALSE(DerivedData)
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 64](symbols-1266.md#sym-1265291) · [строка 91](symbols-1266.md#sym-1265294) · [строка 123](symbols-1266.md#sym-1265299) · [строка 148](symbols-1266.md#sym-1265302)

<a id="sym-1265105"></a>

## UE::CHECK_FALSE

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 75 · prototype

```
UE::CHECK_FALSE(Response)
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 64](symbols-1266.md#sym-1265291) · [строка 91](symbols-1266.md#sym-1265294) · [строка 123](symbols-1266.md#sym-1265299) · [строка 148](symbols-1266.md#sym-1265302)

<a id="sym-1265106"></a>

## UE::__anon58b3ea790102

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 88 · function

```
UE::__anon58b3ea790102
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — [&Event]
88 Вызывает Event->Trigger()
```

<a id="sym-1265107"></a>

## UE::CHECK

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 95 · prototype

```
UE::CHECK(Response)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 163](symbols-1266.md#sym-1265111) · [строка 193](symbols-1266.md#sym-1265112) · [строка 252](symbols-1266.md#sym-1265116) · [строка 282](symbols-1266.md#sym-1265117)

<a id="sym-1265108"></a>

## UE::Source

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 119 · prototype

```
const FCompositeBuffer UE::Source(MakeSharedBuffer (Counter,HalfSize),MakeSharedBuffer (Counter,HalfSize))
```

Реализация для этой записи пока не установлена.

<a id="sym-1265109"></a>

## UE::CHECK

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 125 · prototype

```
UE::CHECK(DerivedData)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 163](symbols-1266.md#sym-1265111) · [строка 193](symbols-1266.md#sym-1265112) · [строка 252](symbols-1266.md#sym-1265116) · [строка 282](symbols-1266.md#sym-1265117)

<a id="sym-1265110"></a>

## UE::__anon58b3ea790202

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 149 · function

```
UE::__anon58b3ea790202
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — [&Event]
149 Вызывает Event->Trigger()
```

<a id="sym-1265111"></a>

## UE::CHECKED_IF

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 161 · function

```
UE::CHECKED_IF(RequestHash)
```

Передаёт управление CHECK с аргументами *RequestHash == SourceHash. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает CHECK(*RequestHash == SourceHash)
```

<a id="sym-1265112"></a>

## UE::CHECKED_IF

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 191 · function

```
UE::CHECKED_IF(Compressed)
```

AST · строки 191–195

```
193 Вызывает CHECK(Compressed->GetRawHash() == SourceHash)
194 Вызывает CHECK(Compressed->GetRawSize() == HalfSize * 2)
```

<a id="sym-1265113"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 198 · prototype

```
Response. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265114"></a>

## UE::CHECK

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 213 · prototype

```
UE::CHECK(DerivedData)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 163](symbols-1266.md#sym-1265111) · [строка 193](symbols-1266.md#sym-1265112) · [строка 252](symbols-1266.md#sym-1265116) · [строка 282](symbols-1266.md#sym-1265117)

<a id="sym-1265115"></a>

## UE::__anon58b3ea790302

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 238 · function

```
UE::__anon58b3ea790302
```

Лямбда AST · строки 238–238

```
238 Захват лямбды — [&Event]
238 Вызывает Event->Trigger()
```

<a id="sym-1265116"></a>

## UE::CHECKED_IF

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 250 · function

```
UE::CHECKED_IF(RequestHash)
```

AST · строки 250–253

```
252 Вызывает CHECK(*RequestHash == Source.GetRawHash())
```

<a id="sym-1265117"></a>

## UE::CHECKED_IF

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 280 · function

```
UE::CHECKED_IF(Compressed)
```

AST · строки 280–286

```
282 Вызывает CHECK(Compressed->GetRawHash() == Source.GetRawHash())
283 Вызывает CHECK(Compressed->GetRawSize() == Source.GetRawSize())
284 Вызывает CHECK(Compressed->GetCompressedSize() == Source.GetCompressedSize())
285 Вызывает CHECK(Algo::Compare(Compressed->GetCompressed().GetSegments(), Source.GetCompressed().GetSegments()))
```

<a id="sym-1265118"></a>

## UE::RecordBuilder

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 298 · prototype

```
FCacheRecordBuilder UE::RecordBuilder(Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265119"></a>

## UE::AddValue

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 299 · prototype

```
RecordBuilder. UE::AddValue(ValueId,Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265120"></a>

## UE::PutOwner

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 301 · prototype

```
FRequestOwner UE::PutOwner(EPriority::Blocking)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265121"></a>

## UE::GetCache

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 302 · prototype

```
UE::GetCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265122"></a>

## UE::Wait

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 303 · prototype

```
PutOwner. UE::Wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265123"></a>

## UE::CHECK

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 309 · prototype

```
UE::CHECK(DerivedData)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 163](symbols-1266.md#sym-1265111) · [строка 193](symbols-1266.md#sym-1265112) · [строка 252](symbols-1266.md#sym-1265116) · [строка 282](symbols-1266.md#sym-1265117)

<a id="sym-1265124"></a>

## UE::__anon58b3ea790402

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 333 · function

```
UE::__anon58b3ea790402
```

Лямбда AST · строки 333–333

```
333 Захват лямбды — [&Event]
333 Вызывает Event->Trigger()
```

<a id="sym-1265125"></a>

## UE::CHECKED_IF

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 346 · function

```
UE::CHECKED_IF(RequestHash)
```

AST · строки 346–349

```
348 Вызывает CHECK(*RequestHash == Value.GetRawHash())
```

<a id="sym-1265126"></a>

## UE::CHECKED_IF

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 352 · function

```
UE::CHECKED_IF(CacheKey)
```

Передаёт управление CHECK с аргументами *CacheKey == Key. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает CHECK(*CacheKey == Key)
```

<a id="sym-1265127"></a>

## UE::CHECKED_IF

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 358 · function

```
UE::CHECKED_IF(CacheValueId)
```

Передаёт управление CHECK с аргументами *CacheValueId == ValueId. Сам вызов записан как отдельная инструкция.

AST · строки 358–361

```
360 Вызывает CHECK(*CacheValueId == ValueId)
```

<a id="sym-1265128"></a>

## UE::CHECKED_IF

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 386 · function

```
UE::CHECKED_IF(Compressed)
```

AST · строки 386–390

```
388 Вызывает CHECK(Compressed->GetRawHash() == Value.GetRawHash())
389 Вызывает CHECK(Compressed->GetRawSize() == Value.GetRawSize())
```

<a id="sym-1265129"></a>

## UE::PutOwner

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 401 · prototype

```
FRequestOwner UE::PutOwner(EPriority::Blocking)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265130"></a>

## UE::GetCache

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 402 · prototype

```
UE::GetCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265131"></a>

## UE::Wait

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 403 · prototype

```
PutOwner. UE::Wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265132"></a>

## UE::CHECK

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 409 · prototype

```
UE::CHECK(DerivedData)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 163](symbols-1266.md#sym-1265111) · [строка 193](symbols-1266.md#sym-1265112) · [строка 252](symbols-1266.md#sym-1265116) · [строка 282](symbols-1266.md#sym-1265117)

<a id="sym-1265133"></a>

## UE::__anon58b3ea790502

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 433 · function

```
UE::__anon58b3ea790502
```

Лямбда AST · строки 433–433

```
433 Захват лямбды — [&Event]
433 Вызывает Event->Trigger()
```

<a id="sym-1265134"></a>

## UE::CHECKED_IF

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 446 · function

```
UE::CHECKED_IF(RequestHash)
```

AST · строки 446–449

```
448 Вызывает CHECK(*RequestHash == Value.GetRawHash())
```

<a id="sym-1265135"></a>

## UE::CHECKED_IF

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 452 · function

```
UE::CHECKED_IF(CacheKey)
```

Передаёт управление CHECK с аргументами *CacheKey == Key. Сам вызов записан как отдельная инструкция.

AST · строки 452–455

```
454 Вызывает CHECK(*CacheKey == Key)
```

<a id="sym-1265136"></a>

## UE::CHECKED_IF

Source/Runtime/CoreUObject/Tests/Serialization/DerivedDataTest.cpp, строка 482 · function

```
UE::CHECKED_IF(Compressed)
```

AST · строки 482–486

```
484 Вызывает CHECK(Compressed->GetRawHash() == Value.GetRawHash())
485 Вызывает CHECK(Compressed->GetRawSize() == Value.GetRawSize())
```

<a id="sym-1265137"></a>

## UE::Serialization::IsBulkDataRegistryEnabled

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 32 · function

```
bool UE::Serialization::IsBulkDataRegistryEnabled()
```

AST · строки 32–39

```
34 Ветка препроцессора — #if WITH_EDITOR
35   Возвращает IBulkDataRegistry::IsEnabled()
36   Ветка препроцессора — #else
37     Возвращает false
```

<a id="sym-1265138"></a>

## UE::Serialization::CreateRandomData

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 42 · function

```
TUniquePtr<uint8[]> UE::Serialization::CreateRandomData(uint64 BufferSize)
```

AST · строки 42–52

```
44 Объявляет — TUniquePtr<uint8[]> Buffer = MakeUnique<uint8[]>(BufferSize);
46 Цикл — for (uint64 Index = 0; Index < BufferSize; ++Index)
48   Записывает в Buffer[Index] значение (uint8)(FMath::Rand() % 255)
51 Возвращает Buffer
```

<a id="sym-1265139"></a>

## UE::Serialization::CreateRandomPayload

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 55 · function

```
FSharedBuffer UE::Serialization::CreateRandomPayload(int64 BufferSize)
```

AST с фрагментами · строки 55–60

```
57 Объявляет — TUniquePtr<uint8[]> Data = CreateRandomData(BufferSize);
59 Возвращает FSharedBuffer::TakeOwnership(Data.Release(), BufferSize, [](void* Ptr, uint64) { delete[](uint8*)Ptr; })
```

<a id="sym-1265140"></a>

## UE::Serialization::CreateRandomPayload::__anon664535be0102

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 59 · function

```
UE::Serialization::CreateRandomPayload::__anon664535be0102(void* Ptr, uint64)
```

Лямбда AST с фрагментами · строки 59–59

```
59 Захват лямбды — []
59 Операция — delete[](uint8*)Ptr
```

<a id="sym-1265141"></a>

## UE::Serialization::CreatePayload

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 63 · function

```
FSharedBuffer UE::Serialization::CreatePayload(int64 BufferSize,int64 Stride)
```

AST с фрагментами · строки 63–82

```
65 Объявляет — TUniquePtr<uint8[]> Data = CreateRandomData(BufferSize);
67 Объявляет — uint8 Value = (uint8)(FMath::Rand() % 255);
68 Объявляет — int64 SpanCount = 0;
70 Цикл — for (int64 Index = 0; Index < BufferSize; ++Index)
72   Записывает в Data[Index] значение Value
74   Если (++SpanCount >= Stride)
76     Записывает в Value значение (uint8)(FMath::Rand() % 255)
77     Записывает в SpanCount значение 0
81 Возвращает FSharedBuffer::TakeOwnership(Data.Release(), BufferSize, [](void* Ptr, uint64) { delete[](uint8*)Ptr; })
```

<a id="sym-1265142"></a>

## UE::Serialization::CreatePayload::__anon664535be0202

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 81 · function

```
UE::Serialization::CreatePayload::__anon664535be0202(void* Ptr, uint64)
```

Лямбда AST с фрагментами · строки 81–81

```
81 Захват лямбды — []
81 Операция — delete[](uint8*)Ptr
```

<a id="sym-1265143"></a>

## UE::Serialization::CompareSharedBufferContents

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 84 · function

```
bool UE::Serialization::CompareSharedBufferContents(const FSharedBuffer & LHS,const FSharedBuffer & RHS)
```

AST · строки 84–92

```
86 Если (LHS.GetSize() != RHS.GetSize())
88   Возвращает false
91 Возвращает FMemory::Memcmp(LHS.GetData(), RHS.GetData(), LHS.GetSize()) == 0
```

<a id="sym-1265144"></a>

## UE::Serialization::__anon664535be0302

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 105 · function

```
UE::Serialization::__anon664535be0302(const FEditorBulkData& BulkDataToValidate, const TCHAR* Label)
```

Лямбда AST · строки 105–109

```
104 Захват лямбды — [&SourceBuffer, BufferSize]
106 Объявляет — FSharedBuffer RetrievedBuffer = BulkDataToValidate.GetPayload().Get();
107 Вызывает CHECK((int64)RetrievedBuffer.GetSize() == BufferSize)
108 Вызывает CHECK(FMemory::Memcmp(SourceBuffer.Get(), RetrievedBuffer.GetData(), BufferSize) == 0)
```

<a id="sym-1265145"></a>

## UE::Serialization::BulkDataCopy

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 119 · prototype

```
FEditorBulkData UE::Serialization::BulkDataCopy(BulkData)
```

Комментарий исходника

```
Create a new bulkdata object via the copy constructor
```

<a id="sym-1265146"></a>

## UE::Serialization::Reset

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 131 · prototype

```
BulkData. UE::Serialization::Reset()
```

Комментарий исходника

```
Should not affect BulkDataAssignment/BulkDataCopy
```

<a id="sym-1265147"></a>

## UE::Serialization::__anon664535be0402

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 145 · function

```
UE::Serialization::__anon664535be0402(const TCHAR* Id, const FEditorBulkData& BulkData)
```

Лямбда AST · строки 145–157

```
144 Захват лямбды — []
147 Вызывает CHECK_EQUALS(FString::Printf(TEXT("(%s) Return value of ::GetBulkDataSize()"), Id), BulkData.GetPayloadSize(), (int64)0)
148 Вызывает CHECK_MESSAGE(FString::Printf(TEXT("(%s) Payload key is invalid"), Id), BulkData.GetPayloadId().IsZero())
149 Вызывает CHECK_FALSE_MESSAGE(FString::Printf(TEXT("(%s) Return value of ::DoesPayloadNeedLoading()"), Id), BulkData.DoesPayloadNeedLoading())
152 Объявляет — FSharedBuffer Payload = BulkData.GetPayload().Get();
153 Вызывает CHECK_MESSAGE(FString::Printf(TEXT("(%s) The payload from the GetPayload TFuture is null"), Id), Payload.IsNull())
155 Объявляет — FCompressedBuffer CompressedPayload = BulkData.GetCompressedPayload().Get();
156 Вызывает CHECK_MESSAGE(FString::Printf(TEXT("(%s) The payload from the GetCompressedPayload TFuture is null"), Id), Payload.IsNull())
```

<a id="sym-1265148"></a>

## UE::Serialization::UpdatePayload

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 163 · prototype

```
NullPayloadBulkData. UE::Serialization::UpdatePayload(FSharedBuffer ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1265149"></a>

## UE::Serialization::UpdatePayload

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 205 · prototype

```
BulkData. UE::Serialization::UpdatePayload(EditedPayload)
```

Комментарий исходника

```
Update the bulkdata object with the new edited payload
```

<a id="sym-1265150"></a>

## UE::Serialization::__anon664535be0502

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 212 · function

```
UE::Serialization::__anon664535be0502(uint8 Val)
```

Лямбда AST · строки 212–214

```
211 Захват лямбды — [NewValue]
213 Возвращает Val == NewValue
```

<a id="sym-1265151"></a>

## UE::Serialization::CHECK

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 216 · prototype

```
UE::Serialization::CHECK(bAllElementsCorrect)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 107](symbols-1266.md#sym-1265144)

<a id="sym-1265152"></a>

## UE::Serialization::__anon664535be0602

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 226 · function

```
UE::Serialization::__anon664535be0602(void* Ptr, uint64)
```

Лямбда AST с фрагментами · строки 226–226

```
226 Захват лямбды — []
226 Операция — delete[] (uint8*)Ptr
```

<a id="sym-1265153"></a>

## UE::Serialization::__anon664535be0702

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 234 · function

```
UE::Serialization::__anon664535be0702(uint8 Val)
```

Лямбда AST · строки 234–236

```
233 Захват лямбды — []
235 Возвращает Val == 0
```

<a id="sym-1265154"></a>

## UE::Serialization::CHECK

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 238 · prototype

```
UE::Serialization::CHECK(bAllElementsCorrect)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 107](symbols-1266.md#sym-1265144)

<a id="sym-1265155"></a>

## UE::Serialization::UpdatePayload

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 255 · prototype

```
BulkData. UE::Serialization::UpdatePayload(UncompressedPayload,nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265156"></a>

## UE::Serialization::CHECK

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 260 · prototype

```
UE::Serialization::CHECK(CompareSharedBufferContents (BulkDataPayload,BulkDataPayload))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 107](symbols-1266.md#sym-1265144)

<a id="sym-1265157"></a>

## UE::Serialization::UpdatePayload

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 271 · prototype

```
BulkData. UE::Serialization::UpdatePayload(CompressedPayload,nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265158"></a>

## UE::Serialization::CHECK

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 276 · prototype

```
UE::Serialization::CHECK(CompareSharedBufferContents (BulkDataPayload,BulkDataPayload))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 107](symbols-1266.md#sym-1265144)

<a id="sym-1265159"></a>

## UE::Serialization::WriterAr

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 300 · prototype

```
FEditorBulkDataWriter UE::Serialization::WriterAr(BulkData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265160"></a>

## UE::Serialization::ReaderAr

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 306 · prototype

```
FEditorBulkDataReader UE::Serialization::ReaderAr(BulkData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265161"></a>

## UE::Serialization::CHECK

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 312 · prototype

```
UE::Serialization::CHECK(bMemCmpResult)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 107](symbols-1266.md#sym-1265144)

<a id="sym-1265162"></a>

## UE::Serialization::WriterAr

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 318 · prototype

```
FEditorBulkDataWriter UE::Serialization::WriterAr(EmptyBulkData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265163"></a>

## UE::Serialization::ReaderAr

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 319 · prototype

```
FEditorBulkDataReader UE::Serialization::ReaderAr(EmptyBulkData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265164"></a>

## UE::Serialization::WriterAr

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 346 · prototype

```
FMemoryWriter UE::Serialization::WriterAr(MemoryBuffer,bIsArPersistent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265165"></a>

## UE::Serialization::Serialize

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 348 · prototype

```
ValidBulkData. UE::Serialization::Serialize(WriterAr,nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265166"></a>

## UE::Serialization::Serialize

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 349 · prototype

```
EmptyBulkData. UE::Serialization::Serialize(WriterAr,nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265167"></a>

## UE::Serialization::Serialize

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 350 · prototype

```
ValidBulkData. UE::Serialization::Serialize(WriterAr,nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265168"></a>

## UE::Serialization::Serialize

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 351 · prototype

```
EmptyBulkData. UE::Serialization::Serialize(WriterAr,nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265169"></a>

## UE::Serialization::ReaderAr

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 359 · prototype

```
FMemoryReader UE::Serialization::ReaderAr(MemoryBuffer,bIsArPersistent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265170"></a>

## UE::Serialization::Serialize

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 361 · prototype

```
SerializedBulkData. UE::Serialization::Serialize(ReaderAr,nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265171"></a>

## UE::Serialization::Serialize

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 373 · prototype

```
SerializedBulkData. UE::Serialization::Serialize(ReaderAr,nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265172"></a>

## UE::Serialization::Serialize

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 377 · prototype

```
SerializedBulkData. UE::Serialization::Serialize(ReaderAr,nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265173"></a>

## UE::Serialization::Serialize

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 389 · prototype

```
SerializedBulkData. UE::Serialization::Serialize(ReaderAr,nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265174"></a>

## UE::Serialization::ReaderAr

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 400 · prototype

```
FMemoryReader UE::Serialization::ReaderAr(MemoryBuffer,bIsArPersistent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265175"></a>

## UE::Serialization::Serialize

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 402 · prototype

```
SerializedBulkData. UE::Serialization::Serialize(ReaderAr,nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265176"></a>

## UE::Serialization::Serialize

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 406 · prototype

```
SerializedBulkData. UE::Serialization::Serialize(ReaderAr,nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265177"></a>

## UE::Serialization::Serialize

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 410 · prototype

```
SerializedBulkData. UE::Serialization::Serialize(ReaderAr,nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265178"></a>

## UE::Serialization::Serialize

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 414 · prototype

```
SerializedBulkData. UE::Serialization::Serialize(ReaderAr,nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265179"></a>

## UE::Serialization::CopiedBulkData

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 431 · prototype

```
FEditorBulkData UE::Serialization::CopiedBulkData(BulkData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265180"></a>

## UE::Serialization::CopiedBulkData

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 450 · prototype

```
FEditorBulkData UE::Serialization::CopiedBulkData(BulkData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265181"></a>

## UE::Serialization::Add

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 500 · prototype

```
BulkDataArray. UE::Serialization::Add(FEditorBulkData ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1265182"></a>

## UE::Serialization::FEditorBulkData

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 522 · prototype

```
BulkDataArray.Insert (,0) UE::Serialization::FEditorBulkData()
```

Комментарий исходника

```
Now insert a new item, moving all of the existing entries and make sure that
the identifiers are unchanged.
```

<a id="sym-1265183"></a>

## UE::Serialization::Reset

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 538 · prototype

```
BulkData. UE::Serialization::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265184"></a>

## UE::Serialization::WriterAr

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 563 · prototype

```
FMemoryWriter UE::Serialization::WriterAr(MemoryBuffer,bIsArPersistent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265185"></a>

## UE::Serialization::Serialize

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 564 · prototype

```
SrcData. UE::Serialization::Serialize(WriterAr,nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265186"></a>

## UE::Serialization::ReaderAr

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 569 · prototype

```
FMemoryReader UE::Serialization::ReaderAr(MemoryBuffer,bIsArPersistent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265187"></a>

## UE::Serialization::Serialize

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 570 · prototype

```
DstData. UE::Serialization::Serialize(ReaderAr,nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265188"></a>

## UE::Serialization::WriterAr

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 598 · prototype

```
FMemoryWriter UE::Serialization::WriterAr(MemoryBuffer,bIsArPersistent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265189"></a>

## UE::Serialization::Serialize

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 599 · prototype

```
SrcData. UE::Serialization::Serialize(WriterAr,nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265190"></a>

## UE::Serialization::ReaderAr

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 604 · prototype

```
FMemoryReader UE::Serialization::ReaderAr(MemoryBuffer,bIsArPersistent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265191"></a>

## UE::Serialization::Serialize

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 605 · prototype

```
DstData. UE::Serialization::Serialize(ReaderAr,nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265192"></a>

## UE::Serialization::Serialize

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 630 · prototype

```
EmptySrc. UE::Serialization::Serialize(ArWrite,nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265193"></a>

## UE::Serialization::Serialize

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 635 · prototype

```
EmptyDst. UE::Serialization::Serialize(ArRead,nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265194"></a>

## UE::Serialization::KnownHash

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 670 · prototype

```
FIoHash UE::Serialization::KnownHash(KnownHashData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265195"></a>

## UE::Serialization::CHECK_EQUAL

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 674 · prototype

```
UE::Serialization::CHECK_EQUAL(KnownGuid,KnownResult)
```

[Одноимённые определения макроса](macros.md#macro-176)

<a id="sym-1265196"></a>

## UE::Serialization::UpdatePayload

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 684 · prototype

```
BulkDataFromSharedId. UE::Serialization::UpdatePayload(MoveTemp (SharedId))
```

Реализация для этой записи пока не установлена.

<a id="sym-1265197"></a>

## UE::Serialization::SharedId

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 696 · prototype

```
FEditorBulkData::FSharedBufferWithID UE::Serialization::SharedId(NullBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265198"></a>

## UE::Serialization::UpdatePayload

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 698 · prototype

```
BulkDataFromSharedId. UE::Serialization::UpdatePayload(MoveTemp (SharedId))
```

Реализация для этой записи пока не установлена.

<a id="sym-1265199"></a>

## UE::Serialization::UpdatePayload

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 701 · prototype

```
BulkData. UE::Serialization::UpdatePayload(NullBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265200"></a>

## UE::Serialization::SharedId

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 711 · prototype

```
FEditorBulkData::FSharedBufferWithID UE::Serialization::SharedId(ZeroLengthBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265201"></a>

## UE::Serialization::UpdatePayload

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 713 · prototype

```
BulkDataFromSharedId. UE::Serialization::UpdatePayload(MoveTemp (SharedId))
```

Реализация для этой записи пока не установлена.

<a id="sym-1265202"></a>

## UE::Serialization::UpdatePayload

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 716 · prototype

```
BulkData. UE::Serialization::UpdatePayload(ZeroLengthBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265203"></a>

## UE::Serialization::SharedId

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 728 · prototype

```
FEditorBulkData::FSharedBufferWithID UE::Serialization::SharedId(RandomData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265204"></a>

## UE::Serialization::UpdatePayload

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 730 · prototype

```
BulkDataFromSharedId. UE::Serialization::UpdatePayload(MoveTemp (SharedId))
```

Реализация для этой записи пока не установлена.

<a id="sym-1265205"></a>

## UE::Serialization::UpdatePayload

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 733 · prototype

```
BulkData. UE::Serialization::UpdatePayload(RandomData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265206"></a>

## UE::Serialization::Reserve

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 752 · prototype

```
Payloads. UE::Serialization::Reserve(NumPayloadsToTest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265207"></a>

## UE::Serialization::Add

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 757 · prototype

```
Payloads. UE::Serialization::Add(CreateRandomPayload (BufferSize))
```

Реализация для этой записи пока не установлена.

<a id="sym-1265208"></a>

## UE::Serialization::__anon664535be0802

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 763 · function

```
UE::Serialization::__anon664535be0802(int32 Index)
```

Лямбда AST · строки 763–765

```
762 Захват лямбды — [&Payloads, &BulkData]
764 Вызывает BulkData.UpdatePayload(Payloads[Index])
```

<a id="sym-1265209"></a>

## UE::Serialization::REQUIRE_EQUAL

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 776 · prototype

```
UE::Serialization::REQUIRE_EQUAL(FIoHash::HashBuffer (FinalPayload),FinalId)
```

[Одноимённые определения макроса](macros.md#macro-1732)

Комментарий исходника

```
Make sure that the hash of the payload matches the value stored in the object
```

<a id="sym-1265210"></a>

## UE::Serialization::SetNum

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 788 · prototype

```
BulkDatas. UE::Serialization::SetNum(NumBulkDataToTest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265211"></a>

## UE::Serialization::UpdatePayload

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 793 · prototype

```
BulkDatas[Index]. UE::Serialization::UpdatePayload(CreateRandomPayload (PayloadSize))
```

Реализация для этой записи пока не установлена.

<a id="sym-1265212"></a>

## UE::Serialization::Reserve

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 797 · prototype

```
CompletionEvents. UE::Serialization::Reserve(NumThreads)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265213"></a>

## UE::Serialization::__anon664535be0902

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 802 · function

```
UE::Serialization::__anon664535be0902()
```

Лямбда AST · строки 802–810

```
801 Захват лямбды — [&BulkDatas, NumAssignments]
803 Цикл — for (int32 Index = 0; Index < NumAssignments; ++Index)
805   Объявляет — const int32 DstIndex = FMath::RandRange(0, BulkDatas.Num() - 1);
806   Объявляет — const int32 SrcIndex = FMath::RandRange(0, BulkDatas.Num() - 1);
808   Записывает в BulkDatas[DstIndex] значение BulkDatas[SrcIndex]
```

<a id="sym-1265214"></a>

## UE::Serialization::Emplace

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 812 · prototype

```
CompletionEvents. UE::Serialization::Emplace(MoveTemp (Task))
```

Реализация для этой записи пока не установлена.

<a id="sym-1265215"></a>

## UE::Serialization::UE::Tasks::Wait

Source/Runtime/CoreUObject/Tests/Serialization/EditorBulkDataTests.cpp, строка 815 · prototype

```
UE::Serialization::UE::Tasks::Wait(CompletionEvents)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265216"></a>

## FTestReferencecollector::IsIgnoringArchetypeRef

Source/Runtime/CoreUObject/Tests/Serialization/ReferenceCollectorTest.cpp, строка 14 · function

```
bool FTestReferencecollector::IsIgnoringArchetypeRef() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 14–17

```
16 Возвращает true
```

<a id="sym-1265217"></a>

## FTestReferencecollector::IsIgnoringTransient

Source/Runtime/CoreUObject/Tests/Serialization/ReferenceCollectorTest.cpp, строка 19 · function

```
bool FTestReferencecollector::IsIgnoringTransient() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–22

```
21 Возвращает true
```

<a id="sym-1265218"></a>

## FTestReferencecollector::HandleObjectReference

Source/Runtime/CoreUObject/Tests/Serialization/ReferenceCollectorTest.cpp, строка 24 · function

```
void FTestReferencecollector::HandleObjectReference(UObject * & InObject,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 24–27

```
26 Операция — ++Count
```

<a id="sym-1265219"></a>

## ObjPtr

Source/Runtime/CoreUObject/Tests/Serialization/ReferenceCollectorTest.cpp, строка 46 · prototype

```
FObjectPtr ObjPtr(MakeUnresolvedHandle (Inner))
```

Реализация для этой записи пока не установлена.

<a id="sym-1265220"></a>

## Ar

Source/Runtime/CoreUObject/Tests/Serialization/ReferenceCollectorTest.cpp, строка 55 · prototype

```
FReferenceCollectorArchive Ar(nullptr,Collector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265221"></a>

## UE::InstanceGraph

Source/Runtime/CoreUObject/Tests/UObject/ObjectInstancingGraphTest.cpp, строка 24 · prototype

```
FObjectInstancingGraph UE::InstanceGraph(EObjectInstancingGraphOptions::DisableInstancing)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265222"></a>

## UE::InstanceGraph

Source/Runtime/CoreUObject/Tests/UObject/ObjectInstancingGraphTest.cpp, строка 33 · prototype

```
FObjectInstancingGraph UE::InstanceGraph(RootObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265223"></a>

## UE::AddNewObject

Source/Runtime/CoreUObject/Tests/UObject/ObjectInstancingGraphTest.cpp, строка 44 · prototype

```
InstanceGraph. UE::AddNewObject(RootObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265224"></a>

## UE::AddPropertyToSubobjectExclusionList

Source/Runtime/CoreUObject/Tests/UObject/ObjectInstancingGraphTest.cpp, строка 59 · prototype

```
InstanceGraph. UE::AddPropertyToSubobjectExclusionList(InnerObjectProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265225"></a>

## UE::Params

Source/Runtime/CoreUObject/Tests/UObject/ObjectInstancingGraphTest.cpp, строка 61 · prototype

```
FStaticConstructObjectParameters UE::Params(TestClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265226"></a>

## UE::AddPropertyToSubobjectExclusionList

Source/Runtime/CoreUObject/Tests/UObject/ObjectInstancingGraphTest.cpp, строка 88 · prototype

```
InstanceGraph. UE::AddPropertyToSubobjectExclusionList(InnerObjectProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265227"></a>

## UE::Params

Source/Runtime/CoreUObject/Tests/UObject/ObjectInstancingGraphTest.cpp, строка 90 · prototype

```
FStaticConstructObjectParameters UE::Params(TestClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265228"></a>

## UE::AddPropertyToSubobjectExclusionList

Source/Runtime/CoreUObject/Tests/UObject/ObjectInstancingGraphTest.cpp, строка 117 · prototype

```
InstanceGraph. UE::AddPropertyToSubobjectExclusionList(NonNativeInnerObjectProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265229"></a>

## UE::Params

Source/Runtime/CoreUObject/Tests/UObject/ObjectInstancingGraphTest.cpp, строка 119 · prototype

```
FStaticConstructObjectParameters UE::Params(TestClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265230"></a>

## UE::AddPropertyToSubobjectExclusionList

Source/Runtime/CoreUObject/Tests/UObject/ObjectInstancingGraphTest.cpp, строка 143 · prototype

```
InstanceGraph. UE::AddPropertyToSubobjectExclusionList(NonNativeInnerObjectProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265231"></a>

## UE::Params

Source/Runtime/CoreUObject/Tests/UObject/ObjectInstancingGraphTest.cpp, строка 145 · prototype

```
FStaticConstructObjectParameters UE::Params(TestClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265232"></a>

## UE::__anond53f01550102

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 32 · function

```
UE::__anond53f01550102
```

Лямбда AST · строки 32–36

```
31 Захват лямбды — []
33 Объявляет — FPropertyTypeNameBuilder TypeName;
34 Вызывает TypeName.AddName(NAME_FloatProperty)
35 Возвращает TypeName.Build()
```

<a id="sym-1265233"></a>

## UE::__anond53f01550202

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 74 · function

```
FPropertyPathName UE::__anond53f01550202(std::initializer_list<FPropertyReference> Segments)
```

Лямбда AST · строки 74–93

```
73 Захват лямбды — []
75 Объявляет — FPropertyPathName PathName;
76 Перебор — for (const FPropertyReference& Segment : Segments)
78   Объявляет — FName PropertyName = Segment.PropertyName;
79   Объявляет — FPropertyTypeName TypeName;
80   Если (Segment.Struct)
82     Объявляет — FProperty* Property = Segment.Struct->FindPropertyByName(PropertyName);
83     Вызывает CAPTURE(Segment.PropertyName)
84     Вызывает CHECK(Property)
85     Если (Property)
87       Записывает в TypeName значение FPropertyTypeName(Property)
90   Вызывает PathName.Push({PropertyName, TypeName, Segment.ArrayIndex})
92 Возвращает PathName
```

<a id="sym-1265234"></a>

## UE::Resolver

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 328 · prototype

```
FPropertyPathNameResolver UE::Resolver(Path,TestObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265235"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 329 · prototype

```
UE::REQUIRE(Resolver)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265236"></a>

## UE::Next

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 338 · prototype

```
Resolver. UE::Next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265237"></a>

## UE::Resolver

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 346 · prototype

```
FPropertyPathNameResolver UE::Resolver(Path,TestObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265238"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 347 · prototype

```
UE::REQUIRE(Resolver)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265239"></a>

## UE::Next

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 358 · prototype

```
Resolver. UE::Next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265240"></a>

## UE::Resolver

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 366 · prototype

```
FPropertyPathNameResolver UE::Resolver(Path,TestObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265241"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 367 · prototype

```
UE::REQUIRE(Resolver)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265242"></a>

## UE::Next

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 378 · prototype

```
Resolver. UE::Next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265243"></a>

## UE::Resolver

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 386 · prototype

```
FPropertyPathNameResolver UE::Resolver(Path,TestObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265244"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 387 · prototype

```
UE::REQUIRE(Resolver)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265245"></a>

## UE::Next

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 396 · prototype

```
Resolver. UE::Next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265246"></a>

## UE::Resolver

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 404 · prototype

```
FPropertyPathNameResolver UE::Resolver(Path,TestObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265247"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 405 · prototype

```
UE::REQUIRE(Resolver)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265248"></a>

## UE::Next

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 414 · prototype

```
Resolver. UE::Next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265249"></a>

## UE::Resolver

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 422 · prototype

```
FPropertyPathNameResolver UE::Resolver(Path,TestObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265250"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 423 · prototype

```
UE::REQUIRE(Resolver)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265251"></a>

## UE::Next

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 435 · prototype

```
Resolver. UE::Next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265252"></a>

## UE::Resolver

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 443 · prototype

```
FPropertyPathNameResolver UE::Resolver(Path,TestObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265253"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 444 · prototype

```
UE::REQUIRE(Resolver)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265254"></a>

## UE::Next

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 456 · prototype

```
Resolver. UE::Next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265255"></a>

## UE::Resolver

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 464 · prototype

```
FPropertyPathNameResolver UE::Resolver(Path,TestObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265256"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 465 · prototype

```
UE::REQUIRE(Resolver)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265257"></a>

## UE::Next

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.cpp, строка 476 · prototype

```
Resolver. UE::Next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265258"></a>

## FTestPropertyPathFunctionsStructKey::FTestPropertyPathFunctionsStructKey

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.h, строка 31 · prototype

```
FTestPropertyPathFunctionsStructKey::FTestPropertyPathFunctionsStructKey()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1265259"></a>

## FTestPropertyPathFunctionsStructKey::FTestPropertyPathFunctionsStructKey

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.h, строка 33 · function

```
FTestPropertyPathFunctionsStructKey::FTestPropertyPathFunctionsStructKey(int32 InKey)
```

AST · строки 33–36

```
34 Инициализирует — : Key(InKey)
35 Пустое тело функции.
```

<a id="sym-1265260"></a>

## FTestPropertyPathFunctionsStructKey::operator ==

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.h, строка 38 · function

```
bool FTestPropertyPathFunctionsStructKey::operator ==(const FTestPropertyPathFunctionsStructKey & Other) const
```

Результат определяет оператор == для левого операнда Key и правого операнда Other.Key.

AST · строки 38–41

```
40 Возвращает Key == Other.Key
```

<a id="sym-1265261"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathFunctionsTest.h, строка 43 · function

```
uint32 GetTypeHash(const FTestPropertyPathFunctionsStructKey & Value)
```

Возвращает результат GetTypeHashHelper с аргументами Value.Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает GetTypeHashHelper(Value.Key)
```

<a id="sym-1265262"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTest.cpp, строка 18 · prototype

```
TypeBuilder. UE::AddName(NAME_IntProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265263"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTest.cpp, строка 68 · prototype

```
ArrayTypeBuilder. UE::AddName(NAME_ArrayProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265264"></a>

## UE::BeginParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTest.cpp, строка 69 · prototype

```
ArrayTypeBuilder. UE::BeginParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265265"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTest.cpp, строка 70 · prototype

```
ArrayTypeBuilder. UE::AddName(NAME_StructProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265266"></a>

## UE::BeginParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTest.cpp, строка 71 · prototype

```
ArrayTypeBuilder. UE::BeginParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265267"></a>

## UE::EndParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTest.cpp, строка 73 · prototype

```
ArrayTypeBuilder. UE::EndParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265268"></a>

## UE::EndParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTest.cpp, строка 74 · prototype

```
ArrayTypeBuilder. UE::EndParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265269"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTest.cpp, строка 77 · prototype

```
VectorTypeBuilder. UE::AddName(NAME_StructProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265270"></a>

## UE::BeginParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTest.cpp, строка 78 · prototype

```
VectorTypeBuilder. UE::BeginParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265271"></a>

## UE::EndParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTest.cpp, строка 80 · prototype

```
VectorTypeBuilder. UE::EndParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265272"></a>

## UE::Pop

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTest.cpp, строка 113 · prototype

```
PathName. UE::Pop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265273"></a>

## UE::Pop

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTest.cpp, строка 116 · prototype

```
PathName. UE::Pop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265274"></a>

## UE::Pop

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTest.cpp, строка 119 · prototype

```
PathName. UE::Pop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265275"></a>

## UE::Empty

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTest.cpp, строка 126 · prototype

```
PathName. UE::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265276"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTest.cpp, строка 133 · prototype

```
PathName. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265277"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTest.cpp, строка 143 · prototype

```
TypeBuilder. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265278"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTest.cpp, строка 144 · prototype

```
TypeBuilder. UE::AddName(NAME_BoolProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265279"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 18 · prototype

```
TypeBuilder. UE::AddName(NAME_IntProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265280"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 21 · prototype

```
TypeBuilder. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265281"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 22 · prototype

```
TypeBuilder. UE::AddName(NAME_FloatProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265282"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 25 · prototype

```
TypeBuilder. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265283"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 26 · prototype

```
TypeBuilder. UE::AddName(NAME_StructProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265284"></a>

## UE::BeginParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 27 · prototype

```
TypeBuilder. UE::BeginParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265285"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 28 · prototype

```
TypeBuilder. UE::AddName(NAME_Vector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265286"></a>

## UE::EndParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 29 · prototype

```
TypeBuilder. UE::EndParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265287"></a>

## UE::Add

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 39 · prototype

```
Tree. UE::Add(PathName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265288"></a>

## UE::Empty

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 42 · prototype

```
Tree. UE::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265289"></a>

## UE::Add

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 51 · prototype

```
Tree. UE::Add(PathName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265290"></a>

## UE::CHECK

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 53 · prototype

```
UE::CHECK(Node)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 163](symbols-1266.md#sym-1265111) · [строка 193](symbols-1266.md#sym-1265112) · [строка 252](symbols-1266.md#sym-1265116) · [строка 282](symbols-1266.md#sym-1265117)

<a id="sym-1265291"></a>

## UE::CHECKED_IF

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 59 · function

```
UE::CHECKED_IF(It)
```

AST · строки 59–70

```
61 Вызывает CHECK(It.GetName() == CountName)
62 Вызывает CHECK(It.GetType().IsEmpty())
63 Вызывает CHECK(It.GetNode())
64 Вызывает CHECK_FALSE(It.GetNode().GetSubTree())
65 Вызывает CHECK_FALSE(It.GetNode().GetTag())
66 Операция — ++It
67 Вызывает CHECK_FALSE(It)
68 Вызывает CHECK_FALSE(First == It)
69 Вызывает CHECK(First != It)
```

<a id="sym-1265292"></a>

## UE::Add

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 78 · prototype

```
Tree. UE::Add(PathName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265293"></a>

## UE::CHECK

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 80 · prototype

```
UE::CHECK(Node)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 163](symbols-1266.md#sym-1265111) · [строка 193](symbols-1266.md#sym-1265112) · [строка 252](symbols-1266.md#sym-1265116) · [строка 282](symbols-1266.md#sym-1265117)

<a id="sym-1265294"></a>

## UE::CHECKED_IF

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 86 · function

```
UE::CHECKED_IF(It)
```

AST · строки 86–96

```
88 Вызывает CHECK(It.GetName() == CountName)
89 Вызывает CHECK(It.GetType() == IntType)
90 Вызывает CHECK(It.GetNode())
91 Вызывает CHECK_FALSE(It.GetNode().GetSubTree())
92 Операция — ++It
93 Вызывает CHECK_FALSE(It)
94 Вызывает CHECK_FALSE(First == It)
95 Вызывает CHECK(First != It)
```

<a id="sym-1265295"></a>

## UE::Add

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 104 · prototype

```
Tree. UE::Add(PathName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265296"></a>

## UE::Add

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 109 · prototype

```
Tree. UE::Add(PathName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265297"></a>

## UE::SetIndex

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 110 · prototype

```
PathName. UE::SetIndex(INDEX_NONE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265298"></a>

## UE::CHECK

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 112 · prototype

```
UE::CHECK(Node)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 163](symbols-1266.md#sym-1265111) · [строка 193](symbols-1266.md#sym-1265112) · [строка 252](symbols-1266.md#sym-1265116) · [строка 282](symbols-1266.md#sym-1265117)

<a id="sym-1265299"></a>

## UE::CHECKED_IF

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 118 · function

```
UE::CHECKED_IF(It)
```

AST · строки 118–128

```
120 Вызывает CHECK(It.GetName() == CountName)
121 Вызывает CHECK(It.GetType() == IntType)
122 Вызывает CHECK(It.GetNode())
123 Вызывает CHECK_FALSE(It.GetNode().GetSubTree())
124 Операция — ++It
125 Вызывает CHECK_FALSE(It)
126 Вызывает CHECK_FALSE(First == It)
127 Вызывает CHECK(First != It)
```

<a id="sym-1265300"></a>

## UE::Add

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 138 · prototype

```
Tree. UE::Add(PathNameInt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265301"></a>

## UE::Add

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 139 · prototype

```
Tree. UE::Add(PathNameFloat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265302"></a>

## UE::CHECKED_IF

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 144 · function

```
UE::CHECKED_IF(It)
```

AST · строки 144–158

```
146 Вызывает CHECK(It.GetType() == IntType)
147 Вызывает CHECK(It.GetNode())
148 Вызывает CHECK_FALSE(It.GetNode().GetSubTree())
149 Операция — ++It
150 Вложенное определение — CHECKED_IF(It)
```

<a id="sym-1265303"></a>

## UE::Add

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 168 · prototype

```
Tree. UE::Add(PathNameCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265304"></a>

## UE::Add

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 169 · prototype

```
Tree. UE::Add(PathNameSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265305"></a>

## UE::CHECKED_IF

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 174 · function

```
UE::CHECKED_IF(It)
```

AST · строки 174–188

```
176 Вызывает CHECK(It.GetName() == CountName)
177 Вызывает CHECK(It.GetNode())
178 Вызывает CHECK_FALSE(It.GetNode().GetSubTree())
179 Операция — ++It
180 Вложенное определение — CHECKED_IF(It)
```

<a id="sym-1265306"></a>

## UE::Add

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 200 · prototype

```
Tree. UE::Add(PathNameA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265307"></a>

## UE::Add

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 201 · prototype

```
Tree. UE::Add(PathNameB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265308"></a>

## UE::CHECKED_IF

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 207 · function

```
UE::CHECKED_IF(ParentIt)
```

AST · строки 207–233

```
209 Вызывает CHECK(ParentIt.GetName() == NAME_Vector)
210 Вызывает CHECK(ParentIt.GetType() == VectorType)
211 Объявляет — const FPropertyPathNameTree* ChildTree = ParentIt.GetNode().GetSubTree();
212 Операция — ++ParentIt
213 Вызывает CHECK_FALSE(ParentIt)
214 Вложенное определение — CHECKED_IF(ChildTree)
```

<a id="sym-1265309"></a>

## UE::CHECK

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 236 · prototype

```
UE::CHECK(ChildNode)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 163](symbols-1266.md#sym-1265111) · [строка 193](symbols-1266.md#sym-1265112) · [строка 252](symbols-1266.md#sym-1265116) · [строка 282](symbols-1266.md#sym-1265117)

<a id="sym-1265310"></a>

## UE::CHECKED_IF

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 238 · function

```
UE::CHECKED_IF(ChildTree)
```

AST · строки 238–242

```
240 Вызывает CHECK(ChildTree->Find(PathNameA, 1))
241 Вызывает CHECK(ChildTree->Find(PathNameB, 1))
```

<a id="sym-1265311"></a>

## UE::Add

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 256 · prototype

```
Tree. UE::Add(PathNameA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265312"></a>

## UE::Add

Source/Runtime/CoreUObject/Tests/UObject/PropertyPathNameTreeTest.cpp, строка 257 · prototype

```
Tree. UE::Add(PathNameB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265313"></a>

## UE::__anoncaddb2430102

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 30 · function

```
UE::__anoncaddb2430102(FInitializedPropertyValueState& InitializedState, TArray<uint8>& OutFlags)
```

Лямбда AST · строки 30–35

```
29 Захват лямбды — []
31 Объявляет — FMemoryWriter Ar(OutFlags, /*bIsPersistent*/ true);
32 Объявляет — FBinaryArchiveFormatter Formatter(Ar);
33 Объявляет — FStructuredArchive StructuredAr(Formatter);
34 Вызывает InitializedState.Serialize(StructuredAr.Open().EnterRecord())
```

<a id="sym-1265314"></a>

## UE::__anoncaddb2430202

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 38 · function

```
UE::__anoncaddb2430202(FInitializedPropertyValueState& InitializedState, TArray<uint8>& OutFlags)
```

Лямбда AST · строки 38–43

```
37 Захват лямбды — []
39 Объявляет — FMemoryReader Ar(OutFlags, /*bIsPersistent*/ true);
40 Объявляет — FBinaryArchiveFormatter Formatter(Ar);
41 Объявляет — FStructuredArchive StructuredAr(Formatter);
42 Вызывает InitializedState.Serialize(StructuredAr.Open().EnterRecord())
```

<a id="sym-1265315"></a>

## UE::InitializedState

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 49 · prototype

```
FInitializedPropertyValueState UE::InitializedState(BaseObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265316"></a>

## UE::SavePropertyValueInitializedFlags

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 56 · prototype

```
UE::SavePropertyValueInitializedFlags(InitializedState,FlagsData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265317"></a>

## UE::LoadPropertyValueInitializedFlags

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 57 · prototype

```
UE::LoadPropertyValueInitializedFlags(InitializedState,FlagsData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265318"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 70 · prototype

```
UE::REQUIRE(AProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265319"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 71 · prototype

```
UE::REQUIRE(BProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265320"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 72 · prototype

```
UE::REQUIRE(CProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265321"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 73 · prototype

```
UE::REQUIRE(DProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265322"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 74 · prototype

```
UE::REQUIRE(EProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265323"></a>

## UE::Set

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 87 · prototype

```
InitializedState. UE::Set(CProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265324"></a>

## UE::Set

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 88 · prototype

```
InitializedState. UE::Set(EProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265325"></a>

## UE::SavePropertyValueInitializedFlags

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 100 · prototype

```
UE::SavePropertyValueInitializedFlags(InitializedState,FlagsData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265326"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 102 · prototype

```
InitializedState. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265327"></a>

## UE::LoadPropertyValueInitializedFlags

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 113 · prototype

```
UE::LoadPropertyValueInitializedFlags(InitializedState,FlagsData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265328"></a>

## UE::EmptyInitializedState

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 125 · prototype

```
FInitializedPropertyValueState UE::EmptyInitializedState(EmptyObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265329"></a>

## UE::LoadPropertyValueInitializedFlags

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 127 · prototype

```
UE::LoadPropertyValueInitializedFlags(EmptyInitializedState,FlagsData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265330"></a>

## UE::InitializedState

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 148 · prototype

```
FInitializedPropertyValueState UE::InitializedState(TestObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265331"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 150 · prototype

```
InitializedState. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265332"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 161 · prototype

```
UE::REQUIRE(AProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265333"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 162 · prototype

```
UE::REQUIRE(BProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265334"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 163 · prototype

```
UE::REQUIRE(CProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265335"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 164 · prototype

```
UE::REQUIRE(DProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265336"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 165 · prototype

```
UE::REQUIRE(EProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265337"></a>

## UE::Set

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 178 · prototype

```
InitializedState. UE::Set(CProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265338"></a>

## UE::Set

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 179 · prototype

```
InitializedState. UE::Set(EProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265339"></a>

## UE::SavePropertyValueInitializedFlags

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 191 · prototype

```
UE::SavePropertyValueInitializedFlags(InitializedState,FlagsData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265340"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 193 · prototype

```
InitializedState. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265341"></a>

## UE::LoadPropertyValueInitializedFlags

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 204 · prototype

```
UE::LoadPropertyValueInitializedFlags(InitializedState,FlagsData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265342"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 219 · prototype

```
UE::REQUIRE(StructProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265343"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 225 · prototype

```
InitializedState. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265344"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 231 · prototype

```
UE::REQUIRE(AProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265345"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 232 · prototype

```
UE::REQUIRE(BProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265346"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 233 · prototype

```
UE::REQUIRE(CProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265347"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 234 · prototype

```
UE::REQUIRE(DProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265348"></a>

## UE::Set

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 241 · prototype

```
InitializedState. UE::Set(AProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265349"></a>

## UE::Set

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 242 · prototype

```
InitializedState. UE::Set(CProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265350"></a>

## UE::Clear

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 248 · prototype

```
InitializedState. UE::Clear(AProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265351"></a>

## UE::Clear

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 249 · prototype

```
InitializedState. UE::Clear(CProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265352"></a>

## UE::Set

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 253 · prototype

```
InitializedState. UE::Set(BProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265353"></a>

## UE::Set

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 254 · prototype

```
InitializedState. UE::Set(DProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265354"></a>

## UE::SavePropertyValueInitializedFlags

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 257 · prototype

```
UE::SavePropertyValueInitializedFlags(InitializedState,FlagsData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265355"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 259 · prototype

```
InitializedState. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265356"></a>

## UE::LoadPropertyValueInitializedFlags

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 265 · prototype

```
UE::LoadPropertyValueInitializedFlags(InitializedState,FlagsData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265357"></a>

## UE::UnknownEnumNames

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 278 · prototype

```
FUnknownEnumNames UE::UnknownEnumNames(BaseObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265358"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 293 · prototype

```
UE::REQUIRE(StructProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265359"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 301 · prototype

```
UE::REQUIRE(BirdProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265360"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 302 · prototype

```
UE::REQUIRE(GrainProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265361"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 303 · prototype

```
UE::REQUIRE(FruitProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265362"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 304 · prototype

```
UE::REQUIRE(DirectionProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265363"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 305 · prototype

```
UE::REQUIRE(FullFlagsProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265364"></a>

## UE::InitializedState

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 322 · prototype

```
FInitializedPropertyValueState UE::InitializedState(TestObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265365"></a>

## UE::ActivateTracking

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 324 · prototype

```
InitializedState. UE::ActivateTracking()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265366"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 327 · prototype

```
UE::REQUIRE(StructProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265367"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 328 · prototype

```
UE::REQUIRE(TestClass)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265368"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 334 · prototype

```
UE::REQUIRE(AProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265369"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 335 · prototype

```
UE::REQUIRE(BProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265370"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 336 · prototype

```
UE::REQUIRE(CProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265371"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 337 · prototype

```
UE::REQUIRE(DProperty)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265372"></a>

## UE::Set

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 350 · prototype

```
InitializedState. UE::Set(BProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265373"></a>

## UE::Set

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 351 · prototype

```
InitializedState. UE::Set(DProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265374"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 358 · prototype

```
FMemoryWriter UE::Ar(BinaryData,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265375"></a>

## UE::Formatter

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 359 · prototype

```
FBinaryArchiveFormatter UE::Formatter(Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265376"></a>

## UE::StructuredAr

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 360 · prototype

```
FStructuredArchive UE::StructuredAr(Formatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265377"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 367 · prototype

```
FMemoryWriter UE::Ar(JsonData,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265378"></a>

## UE::Formatter

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 368 · prototype

```
FJsonArchiveOutputFormatter UE::Formatter(Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265379"></a>

## UE::StructuredAr

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 369 · prototype

```
FStructuredArchive UE::StructuredAr(Formatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265380"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 382 · prototype

```
InitializedState. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265381"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 385 · prototype

```
FMemoryReader UE::Ar(BinaryData,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265382"></a>

## UE::Formatter

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 386 · prototype

```
FBinaryArchiveFormatter UE::Formatter(Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265383"></a>

## UE::StructuredAr

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 387 · prototype

```
FStructuredArchive UE::StructuredAr(Formatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265384"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 416 · prototype

```
InitializedState. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265385"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 419 · prototype

```
FMemoryReader UE::Ar(JsonData,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265386"></a>

## UE::Formatter

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 420 · prototype

```
FJsonArchiveInputFormatter UE::Formatter(Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265387"></a>

## UE::StructuredAr

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 421 · prototype

```
FStructuredArchive UE::StructuredAr(Formatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265388"></a>

## UE::__anoncaddb2430302

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 447 · function

```
UE::__anoncaddb2430302(FName Name)
```

Лямбда AST · строки 447–451

```
446 Захват лямбды — []
448 Объявляет — FPropertyTypeNameBuilder Builder;
449 Вызывает Builder.AddName(Name)
450 Возвращает Builder.Build()
```

<a id="sym-1265389"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 481 · prototype

```
FMemoryWriter UE::Ar(BinaryData,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265390"></a>

## UE::Formatter

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 482 · prototype

```
FBinaryArchiveFormatter UE::Formatter(Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265391"></a>

## UE::StructuredAr

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 483 · prototype

```
FStructuredArchive UE::StructuredAr(Formatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265392"></a>

## UE::FTestInstanceDataObjectStructAlternate::StaticStruct

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 484 · prototype

```
UE::FTestInstanceDataObjectStructAlternate::StaticStruct()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265393"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 490 · prototype

```
FMemoryWriter UE::Ar(JsonData,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265394"></a>

## UE::Formatter

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 491 · prototype

```
FJsonArchiveOutputFormatter UE::Formatter(Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265395"></a>

## UE::StructuredAr

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 492 · prototype

```
FStructuredArchive UE::StructuredAr(Formatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265396"></a>

## UE::FTestInstanceDataObjectStructAlternate::StaticStruct

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 493 · prototype

```
UE::FTestInstanceDataObjectStructAlternate::StaticStruct()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265397"></a>

## UE::LOG_SCOPE_VERBOSITY_OVERRIDE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 497 · prototype

```
UE::LOG_SCOPE_VERBOSITY_OVERRIDE(LogClass,ELogVerbosity::Error)
```

[Одноимённые определения макроса](macros.md#macro-1529)

<a id="sym-1265398"></a>

## UE::LOG_SCOPE_VERBOSITY_OVERRIDE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 498 · prototype

```
UE::LOG_SCOPE_VERBOSITY_OVERRIDE(LogEnum,ELogVerbosity::Error)
```

[Одноимённые определения макроса](macros.md#macro-1529)

<a id="sym-1265399"></a>

## UE::TreeAccessor

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 500 · prototype

```
FUnknownPropertyTree UE::TreeAccessor(Owner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265400"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 506 · prototype

```
FMemoryReader UE::Ar(BinaryData,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265401"></a>

## UE::Formatter

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 507 · prototype

```
FBinaryArchiveFormatter UE::Formatter(Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265402"></a>

## UE::StructuredAr

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 508 · prototype

```
FStructuredArchive UE::StructuredAr(Formatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265403"></a>

## UE::FTestInstanceDataObjectStruct::StaticStruct

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 509 · prototype

```
UE::FTestInstanceDataObjectStruct::StaticStruct()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265404"></a>

## UE::REQUIRE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 532 · prototype

```
UE::REQUIRE(Tree)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1265405"></a>

## UE::CHECKED_IF

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 548 · function

```
UE::CHECKED_IF(PointProperty)
```

AST · строки 548–566

```
550 Объявляет — FSerializedPropertyPathScope Path(SerializeContext, {"Point", FPropertyTypeName(PointProperty)});
551 Вызывает CHECK(Tree->Find(SerializeContext->SerializedPropertyPath))
552 Ветка препроцессора — #if WITH_METADATA
554   Объявляет — FSerializedPropertyPathScope SubPath(SerializeContext, {"U", MakePropertyTypeName(NAME_IntProperty)});
555   Вызывает CHECK(Tree->Find(SerializeContext->SerializedPropertyPath))
558   Объявляет — FSerializedPropertyPathScope SubPath(SerializeContext, {"V", MakePropertyTypeName(NAME_IntProperty)});
559   Вызывает CHECK(Tree->Find(SerializeContext->SerializedPropertyPath))
562   Объявляет — FSerializedPropertyPathScope SubPath(SerializeContext, {"W", MakePropertyTypeName(NAME_IntProperty)});
563   Вызывает CHECK_FALSE(Tree->Find(SerializeContext->SerializedPropertyPath))
```

<a id="sym-1265406"></a>

## UE::Destroy

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 584 · prototype

```
TreeAccessor. UE::Destroy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265407"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 591 · prototype

```
FMemoryReader UE::Ar(JsonData,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265408"></a>

## UE::Formatter

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 592 · prototype

```
FJsonArchiveInputFormatter UE::Formatter(Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265409"></a>

## UE::StructuredAr

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 593 · prototype

```
FStructuredArchive UE::StructuredAr(Formatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265410"></a>

## UE::FTestInstanceDataObjectStruct::StaticStruct

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 594 · prototype

```
UE::FTestInstanceDataObjectStruct::StaticStruct()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265411"></a>

## UE::Destroy

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 618 · prototype

```
TreeAccessor. UE::Destroy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265412"></a>

## UE::__anoncaddb2430402

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 626 · function

```
UE::__anoncaddb2430402(const UEnum* Enum)
```

Лямбда AST · строки 626–630

```
625 Захват лямбды — []
627 Объявляет — FPropertyTypeNameBuilder Builder;
628 Вызывает Builder.AddPath(Enum)
629 Возвращает Builder.Build()
```

<a id="sym-1265413"></a>

## UE::__anoncaddb2430502

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 633 · function

```
FPropertyTypeName UE::__anoncaddb2430502(const TCHAR* Name)
```

Лямбда AST · строки 633–637

```
632 Захват лямбды — []
634 Объявляет — FPropertyTypeNameBuilder Builder;
635 Вызывает CHECK(Builder.TryParse(Name))
636 Возвращает Builder.Build()
```

<a id="sym-1265414"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 664 · prototype

```
FMemoryWriter UE::Ar(BinaryData,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265415"></a>

## UE::Formatter

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 665 · prototype

```
FBinaryArchiveFormatter UE::Formatter(Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265416"></a>

## UE::StructuredAr

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 666 · prototype

```
FStructuredArchive UE::StructuredAr(Formatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265417"></a>

## UE::FTestInstanceDataObjectStructAlternate::StaticStruct

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 667 · prototype

```
UE::FTestInstanceDataObjectStructAlternate::StaticStruct()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265418"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 673 · prototype

```
FMemoryWriter UE::Ar(JsonData,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265419"></a>

## UE::Formatter

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 674 · prototype

```
FJsonArchiveOutputFormatter UE::Formatter(Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265420"></a>

## UE::StructuredAr

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 675 · prototype

```
FStructuredArchive UE::StructuredAr(Formatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265421"></a>

## UE::FTestInstanceDataObjectStructAlternate::StaticStruct

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 676 · prototype

```
UE::FTestInstanceDataObjectStructAlternate::StaticStruct()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265422"></a>

## UE::LOG_SCOPE_VERBOSITY_OVERRIDE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 680 · prototype

```
UE::LOG_SCOPE_VERBOSITY_OVERRIDE(LogClass,ELogVerbosity::Error)
```

[Одноимённые определения макроса](macros.md#macro-1529)

<a id="sym-1265423"></a>

## UE::LOG_SCOPE_VERBOSITY_OVERRIDE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 681 · prototype

```
UE::LOG_SCOPE_VERBOSITY_OVERRIDE(LogEnum,ELogVerbosity::Error)
```

[Одноимённые определения макроса](macros.md#macro-1529)

<a id="sym-1265424"></a>

## UE::UnknownEnumNames

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 687 · prototype

```
FUnknownEnumNames UE::UnknownEnumNames(Owner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265425"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 694 · prototype

```
FMemoryReader UE::Ar(BinaryData,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265426"></a>

## UE::Formatter

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 695 · prototype

```
FBinaryArchiveFormatter UE::Formatter(Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265427"></a>

## UE::StructuredAr

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 696 · prototype

```
FStructuredArchive UE::StructuredAr(Formatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265428"></a>

## UE::FTestInstanceDataObjectStruct::StaticStruct

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 697 · prototype

```
UE::FTestInstanceDataObjectStruct::StaticStruct()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265429"></a>

## UE::Find

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 709 · prototype

```
UnknownEnumNames. UE::Find(GrainTypeName,Names,bHasFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265430"></a>

## UE::CHECK_FALSE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 714 · prototype

```
UE::CHECK_FALSE(bHasFlags)
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 64](symbols-1266.md#sym-1265291) · [строка 91](symbols-1266.md#sym-1265294) · [строка 123](symbols-1266.md#sym-1265299) · [строка 148](symbols-1266.md#sym-1265302)

<a id="sym-1265431"></a>

## UE::Find

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 716 · prototype

```
UnknownEnumNames. UE::Find(FruitTypeName,Names,bHasFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265432"></a>

## UE::CHECK_FALSE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 721 · prototype

```
UE::CHECK_FALSE(bHasFlags)
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 64](symbols-1266.md#sym-1265291) · [строка 91](symbols-1266.md#sym-1265294) · [строка 123](symbols-1266.md#sym-1265299) · [строка 148](symbols-1266.md#sym-1265302)

<a id="sym-1265433"></a>

## UE::Find

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 723 · prototype

```
UnknownEnumNames. UE::Find(DirectionTypeName,Names,bHasFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265434"></a>

## UE::CHECK

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 729 · prototype

```
UE::CHECK(bHasFlags)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 163](symbols-1266.md#sym-1265111) · [строка 193](symbols-1266.md#sym-1265112) · [строка 252](symbols-1266.md#sym-1265116) · [строка 282](symbols-1266.md#sym-1265117)

<a id="sym-1265435"></a>

## UE::CHECK_FALSE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 736 · prototype

```
UE::CHECK_FALSE(bHasFlags)
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 64](symbols-1266.md#sym-1265291) · [строка 91](symbols-1266.md#sym-1265294) · [строка 123](symbols-1266.md#sym-1265299) · [строка 148](symbols-1266.md#sym-1265302)

<a id="sym-1265436"></a>

## UE::CHECK_FALSE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 743 · prototype

```
UE::CHECK_FALSE(bHasFlags)
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 64](symbols-1266.md#sym-1265291) · [строка 91](symbols-1266.md#sym-1265294) · [строка 123](symbols-1266.md#sym-1265299) · [строка 148](symbols-1266.md#sym-1265302)

<a id="sym-1265437"></a>

## UE::CHECK

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 751 · prototype

```
UE::CHECK(bHasFlags)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 163](symbols-1266.md#sym-1265111) · [строка 193](symbols-1266.md#sym-1265112) · [строка 252](symbols-1266.md#sym-1265116) · [строка 282](symbols-1266.md#sym-1265117)

<a id="sym-1265438"></a>

## UE::Destroy

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 754 · prototype

```
UnknownEnumNames. UE::Destroy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265439"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 760 · prototype

```
FMemoryReader UE::Ar(JsonData,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265440"></a>

## UE::Formatter

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 761 · prototype

```
FJsonArchiveInputFormatter UE::Formatter(Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265441"></a>

## UE::StructuredAr

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 762 · prototype

```
FStructuredArchive UE::StructuredAr(Formatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265442"></a>

## UE::FTestInstanceDataObjectStruct::StaticStruct

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 763 · prototype

```
UE::FTestInstanceDataObjectStruct::StaticStruct()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265443"></a>

## UE::Find

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 775 · prototype

```
UnknownEnumNames. UE::Find(GrainTypeName,Names,bHasFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265444"></a>

## UE::CHECK_FALSE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 780 · prototype

```
UE::CHECK_FALSE(bHasFlags)
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 64](symbols-1266.md#sym-1265291) · [строка 91](symbols-1266.md#sym-1265294) · [строка 123](symbols-1266.md#sym-1265299) · [строка 148](symbols-1266.md#sym-1265302)

<a id="sym-1265445"></a>

## UE::Find

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 782 · prototype

```
UnknownEnumNames. UE::Find(FruitTypeName,Names,bHasFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265446"></a>

## UE::CHECK_FALSE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 787 · prototype

```
UE::CHECK_FALSE(bHasFlags)
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 64](symbols-1266.md#sym-1265291) · [строка 91](symbols-1266.md#sym-1265294) · [строка 123](symbols-1266.md#sym-1265299) · [строка 148](symbols-1266.md#sym-1265302)

<a id="sym-1265447"></a>

## UE::Find

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 789 · prototype

```
UnknownEnumNames. UE::Find(DirectionTypeName,Names,bHasFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265448"></a>

## UE::CHECK

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 795 · prototype

```
UE::CHECK(bHasFlags)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 163](symbols-1266.md#sym-1265111) · [строка 193](symbols-1266.md#sym-1265112) · [строка 252](symbols-1266.md#sym-1265116) · [строка 282](symbols-1266.md#sym-1265117)

<a id="sym-1265449"></a>

## UE::Destroy

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 800 · prototype

```
UnknownEnumNames. UE::Destroy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265450"></a>

## UE::__anoncaddb2430602

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 814 · function

```
UE::__anoncaddb2430602
```

Лямбда AST · строки 814–818

```
813 Захват лямбды — []
815 Объявляет — FPropertyTypeNameBuilder Builder;
816 Вызывает Builder.AddPath(StaticEnum<ETestInstanceDataObjectFruit>())
817 Возвращает Builder.Build()
```

<a id="sym-1265451"></a>

## UE::UnknownEnumNames

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 820 · prototype

```
FUnknownEnumNames UE::UnknownEnumNames(Owner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265452"></a>

## UE::Find

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 822 · prototype

```
UnknownEnumNames. UE::Find(FruitTypeName,Names,bHasFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265453"></a>

## UE::CHECK_FALSE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 824 · prototype

```
UE::CHECK_FALSE(bHasFlags)
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 64](symbols-1266.md#sym-1265291) · [строка 91](symbols-1266.md#sym-1265294) · [строка 123](symbols-1266.md#sym-1265299) · [строка 148](symbols-1266.md#sym-1265302)

<a id="sym-1265454"></a>

## UE::Add

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 829 · prototype

```
UnknownEnumNames. UE::Add(nullptr,FruitTypeName,NAME_Pear)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265455"></a>

## UE::Add

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 832 · prototype

```
UnknownEnumNames. UE::Add(nullptr,FruitTypeName,NAME_Cherry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265456"></a>

## UE::Find

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 834 · prototype

```
UnknownEnumNames. UE::Find(FruitTypeName,Names,bHasFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265457"></a>

## UE::CHECK_FALSE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 840 · prototype

```
UE::CHECK_FALSE(bHasFlags)
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 64](symbols-1266.md#sym-1265291) · [строка 91](symbols-1266.md#sym-1265294) · [строка 123](symbols-1266.md#sym-1265299) · [строка 148](symbols-1266.md#sym-1265302)

<a id="sym-1265458"></a>

## UE::__anoncaddb2430702

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 845 · function

```
UE::__anoncaddb2430702
```

Лямбда AST · строки 845–849

```
844 Захват лямбды — []
846 Объявляет — FPropertyTypeNameBuilder Builder;
847 Вызывает Builder.AddPath(StaticEnum<ETestInstanceDataObjectDirection>())
848 Возвращает Builder.Build()
```

<a id="sym-1265459"></a>

## UE::Add

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 858 · prototype

```
UnknownEnumNames. UE::Add(nullptr,FlagsTypeName,NAME_Down)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265460"></a>

## UE::Find

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 861 · prototype

```
UnknownEnumNames. UE::Find(FlagsTypeName,Names,bHasFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265461"></a>

## UE::CHECK

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 868 · prototype

```
UE::CHECK(bHasFlags)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 163](symbols-1266.md#sym-1265111) · [строка 193](symbols-1266.md#sym-1265112) · [строка 252](symbols-1266.md#sym-1265116) · [строка 282](symbols-1266.md#sym-1265117)

<a id="sym-1265462"></a>

## UE::Destroy

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 872 · prototype

```
UnknownEnumNames. UE::Destroy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265463"></a>

## UE::Find

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 874 · prototype

```
UnknownEnumNames. UE::Find(FlagsTypeName,Names,bHasFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265464"></a>

## UE::CHECK_FALSE

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 876 · prototype

```
UE::CHECK_FALSE(bHasFlags)
```

[Одноимённые определения макроса](macros.md#macro-177)

Употребления имени в той же области · [строка 64](symbols-1266.md#sym-1265291) · [строка 91](symbols-1266.md#sym-1265294) · [строка 123](symbols-1266.md#sym-1265299) · [строка 148](symbols-1266.md#sym-1265302)

<a id="sym-1265465"></a>

## UE::Find

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 882 · prototype

```
UnknownEnumNames. UE::Find(FlagsTypeName,Names,bHasFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265466"></a>

## UE::CHECK

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 884 · prototype

```
UE::CHECK(bHasFlags)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 163](symbols-1266.md#sym-1265111) · [строка 193](symbols-1266.md#sym-1265112) · [строка 252](symbols-1266.md#sym-1265116) · [строка 282](symbols-1266.md#sym-1265117)

<a id="sym-1265467"></a>

## UE::Find

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 888 · prototype

```
UnknownEnumNames. UE::Find(FlagsTypeName,Names,bHasFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265468"></a>

## UE::CHECK

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.cpp, строка 894 · prototype

```
UE::CHECK(bHasFlags)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 163](symbols-1266.md#sym-1265111) · [строка 193](symbols-1266.md#sym-1265112) · [строка 252](symbols-1266.md#sym-1265116) · [строка 282](symbols-1266.md#sym-1265117)

<a id="sym-1265469"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.h, строка 113 · prototype

```
ENUM_CLASS_FLAGS(ETestInstanceDataObjectDirection)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1265470"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.h, строка 127 · prototype

```
ENUM_CLASS_FLAGS(ETestInstanceDataObjectDirectionAlternate)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1265471"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Tests/UObject/PropertyStateTrackingTest.h, строка 143 · prototype

```
ENUM_CLASS_FLAGS(ETestInstanceDataObjectFullFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1265472"></a>

## UE::PropertyTypeNameTest::CreateInt

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 23 · function

```
FPropertyTypeName UE::PropertyTypeNameTest::CreateInt()
```

AST · строки 23–28

```
25 Объявляет — FPropertyTypeNameBuilder Builder;
26 Вызывает Builder.AddName(NAME_IntProperty)
27 Возвращает Builder.Build()
```

<a id="sym-1265473"></a>

## UE::PropertyTypeNameTest::CreateVectorArray

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 30 · function

```
FPropertyTypeName UE::PropertyTypeNameTest::CreateVectorArray()
```

AST · строки 30–45

```
32 Объявляет — FPropertyTypeNameBuilder Builder;
33 Вызывает Builder.AddName(NAME_ArrayProperty)
35 Вызывает Builder.BeginParameters()
36 Вызывает Builder.AddName(NAME_StructProperty)
38 Вызывает Builder.BeginParameters()
39 Вызывает Builder.AddName(NAME_Vector)
40 Вызывает Builder.EndParameters()
42 Вызывает Builder.EndParameters()
44 Возвращает Builder.Build()
```

<a id="sym-1265474"></a>

## UE::PropertyTypeNameTest::CreateEnumMap

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 47 · function

```
FPropertyTypeName UE::PropertyTypeNameTest::CreateEnumMap()
```

AST · строки 47–70

```
49 Объявляет — FPropertyTypeNameBuilder Builder;
50 Вызывает Builder.AddName(NAME_MapProperty)
52 Вызывает Builder.BeginParameters()
53 Вызывает Builder.AddName(NAME_EnumProperty)
55 Вызывает Builder.BeginParameters()
56 Вызывает Builder.AddName(TEXT("Key"))
57 Вызывает Builder.AddName(NAME_ByteProperty)
58 Вызывает Builder.EndParameters()
60 Вызывает Builder.AddName(NAME_EnumProperty)
62 Вызывает Builder.BeginParameters()
63 Вызывает Builder.AddName(TEXT("Value"))
64 Вызывает Builder.AddName(NAME_ByteProperty)
65 Вызывает Builder.EndParameters()
67 Вызывает Builder.EndParameters()
69 Возвращает Builder.Build()
```

<a id="sym-1265475"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 97 · prototype

```
Builder. UE::AddName(NAME_ArrayProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265476"></a>

## UE::BeginParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 99 · prototype

```
Builder. UE::BeginParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265477"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 100 · prototype

```
Builder. UE::AddName(NAME_IntProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265478"></a>

## UE::EndParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 101 · prototype

```
Builder. UE::EndParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265479"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 132 · prototype

```
Builder. UE::AddName(NAME_MapProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265480"></a>

## UE::BeginParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 134 · prototype

```
Builder. UE::BeginParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265481"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 135 · prototype

```
Builder. UE::AddName(NAME_Int32Property)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265482"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 136 · prototype

```
Builder. UE::AddName(NAME_UInt32Property)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265483"></a>

## UE::EndParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 137 · prototype

```
Builder. UE::EndParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265484"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 175 · prototype

```
Builder. UE::AddName(NAME_StructProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265485"></a>

## UE::FPropertyTypeName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 177 · prototype

```
CHECK_FALSE (.IsStruct (NAME_Vector)) UE::FPropertyTypeName()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265486"></a>

## UE::PropertyTypeNameTest::CreateVectorArray

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 178 · prototype

```
CHECK (.GetParameter (0).IsStruct (NAME_Vector)) UE::PropertyTypeNameTest::CreateVectorArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265487"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 185 · prototype

```
Builder. UE::AddName(NAME_EnumProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265488"></a>

## UE::FPropertyTypeName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 187 · prototype

```
CHECK_FALSE (.IsEnum (EnumName)) UE::FPropertyTypeName()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265489"></a>

## UE::PropertyTypeNameTest::CreateEnumMap

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 188 · prototype

```
CHECK (.GetParameter (0).IsEnum (EnumName)) UE::PropertyTypeNameTest::CreateEnumMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265490"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 195 · prototype

```
Builder. UE::AddName(NAME_ByteProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265491"></a>

## UE::FPropertyTypeName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 197 · prototype

```
CHECK_FALSE (.IsEnum (EnumName)) UE::FPropertyTypeName()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265492"></a>

## UE::BeginParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 198 · prototype

```
Builder. UE::BeginParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265493"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 199 · prototype

```
Builder. UE::AddName(EnumName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265494"></a>

## UE::EndParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 200 · prototype

```
Builder. UE::EndParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265495"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 210 · prototype

```
Builder. UE::AddName(NAME_MapProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265496"></a>

## UE::BeginParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 211 · prototype

```
Builder. UE::BeginParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265497"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 212 · prototype

```
Builder. UE::AddName(NAME_IntProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265498"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 213 · prototype

```
Builder. UE::AddName(NAME_IntProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265499"></a>

## UE::EndParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 214 · prototype

```
Builder. UE::EndParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265500"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 217 · prototype

```
Builder. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265501"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 218 · prototype

```
Builder. UE::AddName(NAME_MapProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265502"></a>

## UE::BeginParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 219 · prototype

```
Builder. UE::BeginParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265503"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 220 · prototype

```
Builder. UE::AddName(NAME_IntProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265504"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 221 · prototype

```
Builder. UE::AddName(NAME_MapProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265505"></a>

## UE::BeginParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 223 · prototype

```
Builder. UE::BeginParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265506"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 224 · prototype

```
Builder. UE::AddName(NAME_IntProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265507"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 225 · prototype

```
Builder. UE::AddName(NAME_IntProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265508"></a>

## UE::EndParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 226 · prototype

```
Builder. UE::EndParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265509"></a>

## UE::EndParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 228 · prototype

```
Builder. UE::EndParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265510"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 231 · prototype

```
Builder. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265511"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 232 · prototype

```
Builder. UE::AddName(NAME_MapProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265512"></a>

## UE::BeginParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 233 · prototype

```
Builder. UE::BeginParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265513"></a>

## UE::AddName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 234 · prototype

```
Builder. UE::AddName(NAME_IntProperty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265514"></a>

## UE::AddType

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 235 · prototype

```
Builder. UE::AddType(MapIntToInt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265515"></a>

## UE::EndParameters

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 236 · prototype

```
Builder. UE::EndParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265516"></a>

## UE::FPropertyTypeName

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 239 · prototype

```
CHECK (==FPropertyTypeName ()) UE::FPropertyTypeName()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265517"></a>

## UE::GetTypeHash

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 240 · prototype

```
CHECK (==GetTypeHash (FPropertyTypeName ())) UE::GetTypeHash(FPropertyTypeName ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1265518"></a>

## UE::GetTypeHash

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 244 · prototype

```
CHECK (==GetTypeHash (CopyTemp (Int))) UE::GetTypeHash(Int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265519"></a>

## UE::GetTypeHash

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 251 · prototype

```
CHECK_FALSE (==GetTypeHash (VectorArray)) UE::GetTypeHash(Int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265520"></a>

## UE::GetTypeHash

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 252 · prototype

```
CHECK_FALSE (==GetTypeHash (FPropertyTypeName ())) UE::GetTypeHash(Int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265521"></a>

## UE::GetTypeHash

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 262 · prototype

```
CHECK (==GetTypeHash (MapIntToInt.GetParameter (0))) UE::GetTypeHash(Int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265522"></a>

## UE::GetTypeHash

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 263 · prototype

```
CHECK_FALSE (==GetTypeHash (MapIntToInt)) UE::GetTypeHash(Int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265523"></a>

## UE::GetTypeHash

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 264 · prototype

```
CHECK_FALSE (==GetTypeHash (Int)) UE::GetTypeHash(MapIntToInt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265524"></a>

## UE::GetTypeHash

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 273 · prototype

```
CHECK (==GetTypeHash (MapIntToIntToInt.GetParameter (1))) UE::GetTypeHash(MapIntToInt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265525"></a>

## UE::GetTypeHash

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 274 · prototype

```
CHECK_FALSE (==GetTypeHash (MapIntToIntToInt)) UE::GetTypeHash(MapIntToInt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265526"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 288 · prototype

```
FMemoryWriter UE::Ar(PersistentData,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265527"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 294 · prototype

```
FMemoryWriter UE::Ar(MemoryData,false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265528"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 300 · prototype

```
FMemoryWriter UE::Ar(BinaryData,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265529"></a>

## UE::Formatter

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 301 · prototype

```
FBinaryArchiveFormatter UE::Formatter(Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265530"></a>

## UE::StructuredAr

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 302 · prototype

```
FStructuredArchive UE::StructuredAr(Formatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265531"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 313 · prototype

```
FMemoryWriter UE::Ar(JsonData,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265532"></a>

## UE::Formatter

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 314 · prototype

```
FJsonArchiveOutputFormatter UE::Formatter(Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265533"></a>

## UE::StructuredAr

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 315 · prototype

```
FStructuredArchive UE::StructuredAr(Formatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265534"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 330 · prototype

```
FMemoryReader UE::Ar(PersistentData,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265535"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 339 · prototype

```
IntCopy. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265536"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 340 · prototype

```
EnumMapCopy. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265537"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 341 · prototype

```
VectorArrayCopy. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265538"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 344 · prototype

```
FMemoryReader UE::Ar(MemoryData,false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265539"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 353 · prototype

```
IntCopy. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265540"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 354 · prototype

```
EnumMapCopy. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265541"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 355 · prototype

```
VectorArrayCopy. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265542"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 358 · prototype

```
FMemoryReader UE::Ar(BinaryData,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265543"></a>

## UE::Formatter

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 359 · prototype

```
FBinaryArchiveFormatter UE::Formatter(Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265544"></a>

## UE::StructuredAr

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 360 · prototype

```
FStructuredArchive UE::StructuredAr(Formatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265545"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 373 · prototype

```
IntCopy. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265546"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 374 · prototype

```
EnumMapCopy. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265547"></a>

## UE::Reset

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 375 · prototype

```
VectorArrayCopy. UE::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265548"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 379 · prototype

```
FMemoryReader UE::Ar(JsonData,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265549"></a>

## UE::Formatter

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 380 · prototype

```
FJsonArchiveInputFormatter UE::Formatter(Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265550"></a>

## UE::StructuredAr

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 381 · prototype

```
FStructuredArchive UE::StructuredAr(Formatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265551"></a>

## UE::__anon20cf56520102

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 396 · function

```
FPropertyTypeName UE::__anon20cf56520102(FStringView String)
```

Лямбда AST · строки 396–400

```
395 Захват лямбды — []
397 Объявляет — FPropertyTypeNameBuilder Builder;
398 Вызывает CHECK(Builder.TryParse(String))
399 Возвращает Builder.Build()
```

<a id="sym-1265552"></a>

## UE::__anon20cf56520202

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 402 · function

```
bool UE::__anon20cf56520202(FStringView String)
```

Лямбда AST · строки 402–405

```
401 Захват лямбды — []
403 Объявляет — FPropertyTypeNameBuilder Builder;
404 Возвращает Builder.TryParse(String)
```

<a id="sym-1265553"></a>

## UE::EmptyString

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 414 · prototype

```
TStringBuilder<128> UE::EmptyString(InPlace,Empty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265554"></a>

## UE::IntString

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 415 · prototype

```
TStringBuilder<128> UE::IntString(InPlace,Int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265555"></a>

## UE::EnumMapString

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 416 · prototype

```
TStringBuilder<128> UE::EnumMapString(InPlace,EnumMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265556"></a>

## UE::VectorArrayString

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 417 · prototype

```
TStringBuilder<128> UE::VectorArrayString(InPlace,VectorArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265557"></a>

## UE::__anon20cf56520302

Source/Runtime/CoreUObject/Tests/UObject/PropertyTypeNameTest.cpp, строка 461 · function

```
UE::__anon20cf56520302(int32 Index)
```

Лямбда AST · строки 461–490

```
460 Захват лямбды — [NAME_TestStruct = FName(ANSITEXTVIEW("TestStruct"))]
462 Объявляет — FPropertyTypeNameBuilder Builder;
464 Если (Index % 8 == 0)
466   Вызывает Builder.AddName(NAME_OptionalProperty)
467   Вызывает Builder.BeginParameters()
469 Если (Index % 4 == 0)
471   Вызывает Builder.AddName(NAME_ArrayProperty)
472   Вызывает Builder.BeginParameters()
475 Вызывает Builder.AddName(NAME_StructProperty)
476 Вызывает Builder.BeginParameters()
477 Вызывает Builder.AddName(FName(NAME_TestStruct, NAME_EXTERNAL_TO_INTERNAL(Index)))
478 Вызывает Builder.EndParameters()
480 Если (Index % 4 == 0)
482   Вызывает Builder.EndParameters()
484 Если (Index % 8 == 0)
486   Вызывает Builder.EndParameters()
489 Объявляет — FPropertyTypeName Name = Builder.Build();
```

<a id="sym-1265558"></a>

## USubobjectInstancingTestOuterObject::USubobjectInstancingTestOuterObject

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 12 · function

```
USubobjectInstancingTestOuterObject::USubobjectInstancingTestOuterObject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–135

```
13 Инициализирует — :Super(ObjectInitializer)
17 Записывает в SelfRef значение this
20 Записывает в NullObject значение nullptr
23 Записывает в InnerObject значение CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("InnerObject"))
27 Записывает в SharedObject значение CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("SharedObject"))
30 Записывает в ExternalObject значение NewObject<USubobjectInstancingTestObject>(GetTransientPackage(), TEXT("ExternalObject"))
34 Записывает в InternalObject значение InnerObject
37 Записывает в TransientInnerObject значение CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("TransientInnerObject"))
40 Записывает в EditTimeInnerObject значение nullptr
43 Записывает в TransientEditTimeInnerObject значение nullptr
46 Записывает в DuplicateTransientEditTimeInnerObject значение nullptr
50 Записывает в LocalOnlyInnerObject значение CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("LocalOnlyInnerObject"), /*bTransient =*/ true)
54 Записывает в InnerObjectFromType значение CreateDefaultSubobject<USubobjectInstancingDefaultToInstancedTestObject>(TEXT("InnerObjectFromType"))
58 Записывает в InnerObjectUsingNew значение NewObject<USubobjectInstancingTestObject>(this, TEXT("InnerObjectUsingNew"))
61 Записывает в TransientInnerObjectFromType значение CreateDefaultSubobject<USubobjectInstancingTransientTestObject>(TEXT("TransientInnerObjectFromType"))
64 Записывает в TransientInnerObjectUsingNew значение NewObject<USubobjectInstancingTestObject>(this, TEXT("TransientInnerObjectUsingNew"))
67 Записывает в DuplicateTransientInnerObjectUsingNew значение NewObject<USubobjectInstancingTestObject>(this, TEXT("DuplicateTransientInnerObjectUsingNew"))
70 Записывает в NonPIEDuplicateTransientInnerObjectUsingNew значение NewObject<USubobjectInstancingTestObject>(this, TEXT("NonPIEDuplicateTransientInnerObjectUsingNew"))
73 Вызывает InnerObjectArray.Add(CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("InnerObjectArrayElem_0")))
74 Вызывает InnerObjectArray.Add(CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("InnerObjectArrayElem_1")))
77 Вызывает TransientInnerObjectArray.Add(CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("TransientInnerObjectArrayElem_0")))
78 Вызывает TransientInnerObjectArray.Add(CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("TransientInnerObjectArrayElem_1")))
81 Вызывает InnerObjectFromTypeArray.Add(CreateDefaultSubobject<USubobjectInstancingDefaultToInstancedTestObject>(TEXT("InnerObjectFromTypeArrayElem_0")))
82 Вызывает InnerObjectFromTypeArray.Add(CreateDefaultSubobject<USubobjectInstancingDefaultToInstancedTestObject>(TEXT("InnerObjectFromTypeArrayElem_1")))
85 Вызывает InnerObjectSet.Add(CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("InnerObjectSetElem_0")))
86 Вызывает InnerObjectSet.Add(CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("InnerObjectSetElem_1")))
89 Вызывает TransientInnerObjectSet.Add(CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("TransientInnerObjectSetElem_0")))
90 Вызывает TransientInnerObjectSet.Add(CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("TransientInnerObjectSetElem_1")))
93 Вызывает InnerObjectFromTypeSet.Add(CreateDefaultSubobject<USubobjectInstancingDefaultToInstancedTestObject>(TEXT("InnerObjectFromTypeSetElem_0")))
94 Вызывает InnerObjectFromTypeSet.Add(CreateDefaultSubobject<USubobjectInstancingDefaultToInstancedTestObject>(TEXT("InnerObjectFromTypeSetElem_1")))
97 Вызывает InnerObjectMap.Add(CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("InnerObjectMapKey_0")), CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("InnerObjectMapVal_0")))
98 Вызывает InnerObjectMap.Add(CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("InnerObjectMapKey_1")), CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("InnerObjectMapVal_1")))
101 Вызывает InnerObjectFromTypeMap.Add(CreateDefaultSubobject<USubobjectInstancingDefaultToInstancedTestObject>(TEXT("InnerObjectFromTypeMapKey_0")), CreateDefaultSubobject<USubobjectInstancingDefaultToInstancedTestObject>(TEXT("InnerObjectFromTypeMapVal_0")))
102 Вызывает InnerObjectFromTypeMap.Add(CreateDefaultSubobject<USubobjectInstancingDefaultToInstancedTestObject>(TEXT("InnerObjectFromTypeMapKey_1")), CreateDefaultSubobject<USubobjectInstancingDefaultToInstancedTestObject>(TEXT("InnerObjectFromTypeMapVal_1")))
105 Вызывает TransientInnerObjectMap.Add(CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("TransientInnerObjectMapKey_0")), CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("TransientInnerObjectMapVal_0")))
106 Вызывает TransientInnerObjectMap.Add(CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("TransientInnerObjectMapKey_1")), CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("TransientInnerObjectMapVal_1")))
109 Записывает в StructWithInnerObjects.InnerObject значение CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("InnerObjectForStruct"))
110 Записывает в StructWithInnerObjects.InnerObjectFromType значение CreateDefaultSubobject<USubobjectInstancingDefaultToInstancedTestObject>(TEXT("InnerObjectFromTypeForStruct"))
111 Вызывает StructWithInnerObjects.InnerObjectArray.Add(CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("InnerObjectForStructArrayElem_0")))
112 Вызывает StructWithInnerObjects.InnerObjectArray.Add(CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("InnerObjectForStructArrayElem_1")))
116 Записывает в OptionalInnerObject значение CreateOptionalDefaultSubobject<USubobjectInstancingTestObject>(TEXT("OptionalInnerObject"))
119 Записывает в OptionalTransientInnerObject значение CreateOptionalDefaultSubobject<USubobjectInstancingTestObject>(TEXT("OptionalTransientInnerObject"))
122 Записывает в OptionalInnerObjectFromType значение CreateDefaultSubobject<USubobjectInstancingDefaultToInstancedTestObject>(TEXT("OptionalInnerObjectFromType"))
125 Вызывает OptionalInnerObjectArray.Emplace()
126 Вызывает OptionalInnerObjectArray->Add(CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("OptionalInnerObjectArrayElem_0")))
127 Вызывает OptionalInnerObjectArray->Add(CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("OptionalInnerObjectArrayElem_1")))
130 Записывает в InnerObjectWithDirectlyNestedObject значение CreateDefaultSubobject<USubobjectInstancingTestDirectlyNestedObject>(TEXT("InnerObjectWithDirectlyNestedObject"))
131 Записывает в InnerObjectWithDirectlyNestedObject->OwnerObject значение this
134 Записывает в InnerObjectWithIndirectlyNestedObject значение CreateDefaultSubobject<USubobjectInstancingTestIndirectlyNestedObject>(TEXT("InnerObjectWithIndirectlyNestedObject"))
```

<a id="sym-1265559"></a>

## USubobjectInstancingTestOuterObject::PostInitProperties

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 137 · function

```
void USubobjectInstancingTestOuterObject::PostInitProperties()
```

AST · строки 137–146

```
139 Вызывает Super::PostInitProperties()
142 Записывает в InnerObjectPostInit значение NewObject<USubobjectInstancingTestObject>(this, TEXT("InnerObjectPostInit"))
145 Записывает в TransientInnerObjectPostInit значение NewObject<USubobjectInstancingTestObject>(this, TEXT("TransientInnerObjectPostInit"))
```

<a id="sym-1265560"></a>

## USubobjectInstancingTestDirectlyNestedObject::USubobjectInstancingTestDirectlyNestedObject

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 148 · function

```
USubobjectInstancingTestDirectlyNestedObject::USubobjectInstancingTestDirectlyNestedObject()
```

AST · строки 148–158

```
151 Записывает в SelfRef значение this
154 Записывает в InnerObject значение CreateDefaultSubobject<USubobjectInstancingTestObject>(TEXT("InnerObject"))
157 Записывает в EditTimeInnerObject значение nullptr
```

<a id="sym-1265561"></a>

## USubobjectInstancingTestIndirectlyNestedObject::USubobjectInstancingTestIndirectlyNestedObject

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 160 · function

```
USubobjectInstancingTestIndirectlyNestedObject::USubobjectInstancingTestIndirectlyNestedObject()
```

AST · строки 160–164

```
162 Записывает в InnerObject значение CreateDefaultSubobject<USubobjectInstancingTestDirectlyNestedObject>(TEXT("InnerObject"))
163 Записывает в InnerObject->OwnerObject значение this
```

<a id="sym-1265562"></a>

## USubobjectInstancingTestDerivedOuterObjectWithTypeOverride::USubobjectInstancingTestDerivedOuterObjectWithTypeOverride

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 167 · function

```
USubobjectInstancingTestDerivedOuterObjectWithTypeOverride::USubobjectInstancingTestDerivedOuterObjectWithTypeOverride(const FObjectInitializer & ObjectInitializer)
```

AST · строки 167–170

```
168 Инициализирует — :Super(ObjectInitializer.SetDefaultSubobjectClass<USubobjectInstancingTestDerivedObject>("InnerObject"))
169 Пустое тело функции.
```

<a id="sym-1265563"></a>

## USubobjectInstancingTestDerivedOuterObjectWithDoNotCreateOverride::USubobjectInstancingTestDerivedOuterObjectWithDoNotCreateOverride

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 173 · function

```
USubobjectInstancingTestDerivedOuterObjectWithDoNotCreateOverride::USubobjectInstancingTestDerivedOuterObjectWithDoNotCreateOverride(const FObjectInitializer & ObjectInitializer)
```

AST · строки 173–176

```
174 Инициализирует — :Super(ObjectInitializer.DoNotCreateDefaultSubobject("OptionalInnerObject"))
175 Пустое тело функции.
```

<a id="sym-1265564"></a>

## UDynamicSubobjectInstancingTestClass::UDynamicSubobjectInstancingTestClass

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 178 · function

```
UDynamicSubobjectInstancingTestClass::UDynamicSubobjectInstancingTestClass()
```

Выполняет присваивание bNeedsDynamicSubobjectInstancing из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–181

```
180 Записывает в bNeedsDynamicSubobjectInstancing значение true
```

<a id="sym-1265565"></a>

## UE::SubobjectInstancingTest::Private::NewTestClass

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 200 · function

```
UClass * UE::SubobjectInstancingTest::Private::NewTestClass(UClass * SuperClass)
```

AST · строки 200–343

```
202 Если (!SuperClass)
204   Записывает в SuperClass значение USubobjectInstancingTestObject::StaticClass()
207 Объявляет — UClass* TestClass = NewObject<ClassType>(GetTransientPackage(), NAME_None, RF_Public | RF_Transient);
210 Обновляет TestClass->ClassFlags операцией |= с (SuperClass->ClassFlags & CLASS_Inherit) | CLASS_CompiledFromBlueprint
211 Обновляет TestClass->ClassCastFlags операцией |= с SuperClass->ClassCastFlags
214 Обновляет TestClass->ClassFlags операцией |= с CLASS_HasInstancedReference
216 Объявляет — FField::FLinkedListBuilder PropertyListBuilder(&TestClass->ChildProperties);
218 Объявляет — EPropertyFlags NonNativeObjectPropertyFlags = CPF_TObjectPtrWrapper;
219 Если (!TestClass->ShouldUseDynamicSubobjectInstancing())
221   Обновляет NonNativeObjectPropertyFlags операцией |= с CPF_InstancedReference | CPF_PersistentInstance
225 Объявляет — EPropertyFlags NonNativeSelfReferencePropertyFlags = NonNativeObjectPropertyFlags;
226 Если (!TestClass->ShouldUseDynamicSubobjectInstancing())
228   Обновляет NonNativeSelfReferencePropertyFlags операцией |= с CPF_AllowSelfReference
232 Объявляет — FObjectProperty* NonNativeSelfReferenceProperty = new FObjectProperty(TestClass, NonNativeSelfReferencePropertyName);
233 Вызывает NonNativeSelfReferenceProperty->SetPropertyFlags(NonNativeSelfReferencePropertyFlags)
234 Вызывает NonNativeSelfReferenceProperty->SetPropertyClass(UObject::StaticClass())
235 Вызывает PropertyListBuilder.AppendNoTerminate(*NonNativeSelfReferenceProperty)
238 Объявляет — FObjectProperty* NonNativeInnerObjectProperty = new FObjectProperty(TestClass, NonNativeInnerObjectPropertyName);
239 Вызывает NonNativeInnerObjectProperty->SetPropertyFlags(NonNativeObjectPropertyFlags)
240 Вызывает NonNativeInnerObjectProperty->SetPropertyClass(USubobjectInstancingTestObject::StaticClass())
241 Вызывает PropertyListBuilder.AppendNoTerminate(*NonNativeInnerObjectProperty)
244 Объявляет — FObjectProperty* NonNativeDirectlyNestedInnerObjectProperty = new FObjectProperty(TestClass, NonNativeDirectlyNestedInnerObjectPropertyName);
245 Вызывает NonNativeDirectlyNestedInnerObjectProperty->SetPropertyFlags(NonNativeObjectPropertyFlags)
246 Вызывает NonNativeDirectlyNestedInnerObjectProperty->SetPropertyClass(USubobjectInstancingTestDirectlyNestedObject::StaticClass())
247 Вызывает PropertyListBuilder.AppendNoTerminate(*NonNativeDirectlyNestedInnerObjectProperty)
250 Объявляет — FObjectProperty* NonNativeOuterObjectProperty = new FObjectProperty(TestClass, NonNativeOuterObjectPropertyName);
251 Вызывает NonNativeOuterObjectProperty->SetPropertyFlags(NonNativeObjectPropertyFlags)
252 Вызывает NonNativeOuterObjectProperty->SetPropertyClass(UObject::StaticClass())
253 Вызывает PropertyListBuilder.AppendNoTerminate(*NonNativeOuterObjectProperty)
256 Объявляет — FObjectProperty* NonNativeEditTimeInnerObjectProperty = new FObjectProperty(TestClass, NonNativeEditTimeInnerObjectPropertyName);
257 Вызывает NonNativeEditTimeInnerObjectProperty->SetPropertyFlags(NonNativeObjectPropertyFlags)
258 Вызывает NonNativeEditTimeInnerObjectProperty->SetPropertyClass(USubobjectInstancingTestObject::StaticClass())
259 Вызывает PropertyListBuilder.AppendNoTerminate(*NonNativeEditTimeInnerObjectProperty)
262 Объявляет — FObjectProperty* NonNativeTransientInnerObjectProperty = new FObjectProperty(TestClass, NonNativeTransientInnerObjectPropertyName);
263 Вызывает NonNativeTransientInnerObjectProperty->SetPropertyFlags(NonNativeObjectPropertyFlags | CPF_Transient)
264 Вызывает NonNativeTransientInnerObjectProperty->SetPropertyClass(USubobjectInstancingTestObject::StaticClass())
265 Вызывает PropertyListBuilder.AppendNoTerminate(*NonNativeTransientInnerObjectProperty)
268 Объявляет — FObjectProperty* NonNativeTransientEditTimeInnerObjectProperty = new FObjectProperty(TestClass, NonNativeTransientEditTimeInnerObjectPropertyName);
269 Вызывает NonNativeTransientEditTimeInnerObjectProperty->SetPropertyFlags(NonNativeObjectPropertyFlags | CPF_Transient)
270 Вызывает NonNativeTransientEditTimeInnerObjectProperty->SetPropertyClass(USubobjectInstancingTestObject::StaticClass())
271 Вызывает PropertyListBuilder.AppendNoTerminate(*NonNativeTransientEditTimeInnerObjectProperty)
274 Объявляет — EPropertyFlags NonNullableObjectPropertyFlags = (NonNativeObjectPropertyFlags & ~CPF_TObjectPtrWrapper) | CPF_NonNullable;
275 Объявляет — FObjectProperty* NonNullableInnerObjectProperty = new FObjectProperty(TestClass, NonNullableInnerObjectPropertyName);
276 Вызывает NonNullableInnerObjectProperty->SetPropertyFlags(NonNullableObjectPropertyFlags)
277 Вызывает NonNullableInnerObjectProperty->SetPropertyClass(USubobjectInstancingTestObject::StaticClass())
278 Вызывает PropertyListBuilder.AppendNoTerminate(*NonNullableInnerObjectProperty)
281 Объявляет — FObjectProperty* NonNullableTransientInnerObjectProperty = new FObjectProperty(TestClass, NonNullableTransientInnerObjectPropertyName);
282 Вызывает NonNullableTransientInnerObjectProperty->SetPropertyFlags(NonNullableObjectPropertyFlags | CPF_Transient)
283 Вызывает NonNullableTransientInnerObjectProperty->SetPropertyClass(USubobjectInstancingTestObject::StaticClass())
284 Вызывает PropertyListBuilder.AppendNoTerminate(*NonNullableTransientInnerObjectProperty)
288 Объявляет — FOptionalProperty* NonNullableOptionalInnerObjectProperty = new FOptionalProperty(TestClass, NonNullableOptionalInnerObjectPropertyName);
289 Объявляет — FObjectProperty* NonNullableOptionalInnerObjectValueProperty = new FObjectProperty(NonNullableOptionalInnerObjectProperty, NonNullableOptionalInnerObjectPropertyName);
290 Вызывает NonNullableOptionalInnerObjectProperty->SetPropertyFlags(CPF_ContainsInstancedReference)
291 Вызывает NonNullableOptionalInnerObjectValueProperty->SetPropertyFlags(NonNullableObjectPropertyFlags)
292 Вызывает NonNullableOptionalInnerObjectValueProperty->SetPropertyClass(USubobjectInstancingTestObject::StaticClass())
293 Вызывает NonNullableOptionalInnerObjectProperty->SetValueProperty(NonNullableOptionalInnerObjectValueProperty)
294 Вызывает PropertyListBuilder.AppendNoTerminate(*NonNullableOptionalInnerObjectProperty)
296 Вызывает TestClass->SetSuperStruct(SuperClass)
297 Вызывает TestClass->Bind()
298 Вызывает TestClass->StaticLink(/*bRelinkExistingProperties =*/ true)
299 Вызывает TestClass->AssembleReferenceTokenStream()
301 Объявляет — UObject* TestCDO = TestClass->GetDefaultObject(/*bCreateIfNeeded =*/ true);
302 Вызывает TestClass->PostLoadDefaultObject(TestCDO)
305 Вызывает NonNativeSelfReferenceProperty->SetObjectPropertyValue_InContainer(TestCDO, TestCDO)
309 Объявляет — static const FName NonNativeInnerObjectName("NonNativeInnerObject");
310 Объявляет — UObject* NonNativeInnerDefaultSubobject = NewObject<USubobjectInstancingTestObject>(TestCDO, NonNativeInnerObjectName, RF_ArchetypeObject | TestCDO->GetMaskedFlags(RF_PropagateToSubObjects));
311 Вызывает NonNativeInnerObjectProperty->SetObjectPropertyValue_InContainer(TestCDO, NonNativeInnerDefaultSubobject)
314 Объявляет — static const FName NonNativeDirectlyNestedInnerObjectName("NonNativeDirectlyNestedInnerObject");
315 Объявляет — USubobjectInstancingTestDirectlyNestedObject* NonNativeDirectlyNestedInnerDefaultSubobject = NewObject<USubobjectInstancingTestDirectlyNestedObject>(TestCDO, NonNativeDirectlyNestedInnerObjectName, RF_ArchetypeObject | TestCDO->GetMaskedFlags(RF_PropagateToSubObjects));
316 Вызывает NonNativeDirectlyNestedInnerObjectProperty->SetObjectPropertyValue_InContainer(TestCDO, NonNativeDirectlyNestedInnerDefaultSubobject)
319 Объявляет — static const FName NonNativeTransientInnerObjectName("NonNativeTransientInnerObject");
320 Объявляет — UObject* NonNativeTransientInnerDefaultSubobject = NewObject<USubobjectInstancingTestObject>(TestCDO, NonNativeTransientInnerObjectName, RF_ArchetypeObject | TestCDO->GetMaskedFlags(RF_PropagateToSubObjects));
321 Вызывает NonNativeTransientInnerObjectProperty->SetObjectPropertyValue_InContainer(TestCDO, NonNativeTransientInnerDefaultSubobject)
324 Вызывает NonNativeOuterObjectProperty->SetObjectPropertyValue_InContainer(TestCDO, nullptr)
327 Вызывает NonNativeEditTimeInnerObjectProperty->SetObjectPropertyValue_InContainer(TestCDO, nullptr)
330 Вызывает NonNativeTransientEditTimeInnerObjectProperty->SetObjectPropertyValue_InContainer(TestCDO, nullptr)
333 Объявляет — static const FName NonNullableInnerObjectName("NonNullableInnerObject");
334 Объявляет — UObject* NonNullableInnerDefaultSubobject = NewObject<USubobjectInstancingTestObject>(TestCDO, NonNullableInnerObjectName, RF_ArchetypeObject | TestCDO->GetMaskedFlags(RF_PropagateToSubObjects));
335 Вызывает NonNullableInnerObjectProperty->SetObjectPropertyValue_InContainer(TestCDO, NonNullableInnerDefaultSubobject)
338 Объявляет — static const FName NonNullableTransientInnerObjectName("NonNullableTransientInnerObject");
339 Объявляет — UObject* NonNullableTransientInnerDefaultSubobject = NewObject<USubobjectInstancingTestObject>(TestCDO, NonNullableTransientInnerObjectName, RF_ArchetypeObject | TestCDO->GetMaskedFlags(RF_PropagateToSubObjects));
340 Вызывает NonNullableTransientInnerObjectProperty->SetObjectPropertyValue_InContainer(TestCDO, NonNullableTransientInnerDefaultSubobject)
342 Возвращает TestClass
```

<a id="sym-1265566"></a>

## UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_Base

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 345 · function

```
void UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_Base(UClass * InstancingTestClass)
```

AST с фрагментами · строки 345–823

```
347 Вызывает SECTION("Null subobject initialized from CDO")
349 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
351 Вызывает CHECK(OuterObject->NullObject == nullptr)
354 Вызывает SECTION("Null subobject initialized from template")
356 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
357 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
359 Вызывает CHECK(OuterObject->NullObject == nullptr)
362 Вызывает SECTION("Default subobject initialized from CDO")
364 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
366 Вызывает REQUIRE(OuterObject->InnerObject != nullptr)
367 Вызывает CHECK(OuterObject->InnerObject->IsInOuter(OuterObject))
369 Вызывает CHECK(OuterObject->InnerObject->TestValue == 100)
371 Вызывает CHECK(OuterObject->InnerObject->HasAllFlags(RF_DefaultSubObject))
372 Вызывает CHECK(OuterObject->InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
374 Вызывает CHECK_FALSE(OuterObject->InnerObject->IsTemplate())
375 Вызывает CHECK(OuterObject->InnerObject->IsDefaultSubobject())
376 Вызывает CHECK_FALSE(OuterObject->InnerObject->IsTemplateForSubobjects())
378 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
379 Вызывает CHECK(OuterObject->InnerObject != NewOuterObject->InnerObject)
382 Вызывает SECTION("Default subobject initialized from template")
384 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
386 Вызывает REQUIRE(Template->InnerObject != nullptr)
387 Вызывает CHECK(Template->InnerObject->IsInOuter(Template))
389 Записывает в Template->InnerObject->TestValue значение 200
391 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
393 Вызывает REQUIRE(OuterObject->InnerObject != nullptr)
394 Вызывает CHECK(OuterObject->InnerObject->IsInOuter(OuterObject))
396 Вызывает CHECK(OuterObject->InnerObject->TestValue == 200)
398 Вызывает CHECK(OuterObject->InnerObject->HasAllFlags(RF_DefaultSubObject))
399 Вызывает CHECK(OuterObject->InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
401 Вызывает CHECK_FALSE(OuterObject->InnerObject->IsTemplate())
402 Вызывает CHECK(OuterObject->InnerObject->IsDefaultSubobject())
403 Вызывает CHECK_FALSE(OuterObject->InnerObject->IsTemplateForSubobjects())
405 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
406 Вызывает CHECK(OuterObject->InnerObject != NewOuterObject->InnerObject)
409 Вызывает SECTION("Default subobject from type initialized from CDO")
411 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
413 Вызывает REQUIRE(OuterObject->InnerObjectFromType != nullptr)
414 Вызывает CHECK(OuterObject->InnerObjectFromType->IsInOuter(OuterObject))
416 Вызывает CHECK(OuterObject->InnerObjectFromType->TestValue == 100)
418 Вызывает CHECK(OuterObject->InnerObjectFromType->HasAllFlags(RF_DefaultSubObject))
419 Вызывает CHECK(OuterObject->InnerObjectFromType->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
421 Вызывает CHECK_FALSE(OuterObject->InnerObjectFromType->IsTemplate())
422 Вызывает CHECK(OuterObject->InnerObjectFromType->IsDefaultSubobject())
423 Вызывает CHECK_FALSE(OuterObject->InnerObjectFromType->IsTemplateForSubobjects())
425 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
426 Вызывает CHECK(OuterObject->InnerObjectFromType != NewOuterObject->InnerObjectFromType)
429 Вызывает SECTION("Default subobject from type initialized from template")
431 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
432 Записывает в Template->InnerObjectFromType->TestValue значение 200
434 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
436 Вызывает REQUIRE(OuterObject->InnerObjectFromType != nullptr)
437 Вызывает CHECK(OuterObject->InnerObjectFromType->IsInOuter(OuterObject))
439 Вызывает CHECK(OuterObject->InnerObjectFromType->TestValue == 200)
441 Вызывает CHECK(OuterObject->InnerObjectFromType->HasAllFlags(RF_DefaultSubObject))
442 Вызывает CHECK(OuterObject->InnerObjectFromType->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
444 Вызывает CHECK_FALSE(OuterObject->InnerObjectFromType->IsTemplate())
445 Вызывает CHECK(OuterObject->InnerObjectFromType->IsDefaultSubobject())
446 Вызывает CHECK_FALSE(OuterObject->InnerObjectFromType->IsTemplateForSubobjects())
448 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
449 Вызывает CHECK(OuterObject->InnerObjectFromType != NewOuterObject->InnerObjectFromType)
452 Вызывает SECTION("Shared default subobject initialized from CDO")
454 Объявляет — const USubobjectInstancingTestOuterObject* CDO = CastChecked<USubobjectInstancingTestOuterObject>(InstancingTestClass->GetDefaultObject());
455 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
461 Вызывает REQUIRE(OuterObject->SharedObject != nullptr)
462 Вызывает CHECK(OuterObject->SharedObject->IsInOuter(OuterObject))
465 Записывает в OuterObject->SharedObject->TestValue значение 300
466 Вызывает CHECK(OuterObject->SharedObject->TestValue != CDO->SharedObject->TestValue)
468 Вызывает CHECK_FALSE(OuterObject->SharedObject->HasAllFlags(RF_ArchetypeObject))
469 Вызывает CHECK(OuterObject->SharedObject->HasAllFlags(RF_DefaultSubObject))
470 Вызывает CHECK(OuterObject->SharedObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
472 Вызывает CHECK_FALSE(OuterObject->SharedObject->IsTemplate())
473 Вызывает CHECK(OuterObject->SharedObject->IsDefaultSubobject())
474 Вызывает CHECK_FALSE(OuterObject->SharedObject->IsTemplateForSubobjects())
476 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
477 Вызывает CHECK(OuterObject->SharedObject != NewOuterObject->SharedObject)
480 Вызывает SECTION("Shared default subobject initialized from template")
482 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
483 Записывает в Template->SharedObject->TestValue значение 200
485 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
487 Вызывает REQUIRE(OuterObject->SharedObject != nullptr)
490 Если (InstancingTestClass->ShouldUseDynamicSubobjectInstancing())
493   Вызывает CHECK(OuterObject->SharedObject->IsInOuter(OuterObject))
495 Иначе
500   Вызывает CHECK(OuterObject->SharedObject->IsInOuter(Template))
503   Записывает в OuterObject->SharedObject->TestValue значение 300
504   Вызывает CHECK(OuterObject->SharedObject->TestValue == Template->SharedObject->TestValue)
506   Вызывает CHECK(OuterObject->SharedObject->HasAllFlags(RF_ArchetypeObject))
507   Вызывает CHECK(OuterObject->SharedObject->HasAllFlags(RF_DefaultSubObject))
508   Вызывает CHECK(OuterObject->SharedObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
510   Вызывает CHECK(OuterObject->SharedObject->IsTemplate())
511   Вызывает CHECK(OuterObject->SharedObject->IsDefaultSubobject())
512   Вызывает CHECK(OuterObject->SharedObject->IsTemplateForSubobjects())
514   Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
515   Вызывает CHECK(OuterObject->SharedObject == NewOuterObject->SharedObject)
519 Вызывает SECTION("Reference to external object initialized from CDO")
521 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
523 Вызывает REQUIRE(OuterObject->ExternalObject != nullptr)
524 Вызывает CHECK_FALSE(OuterObject->ExternalObject->IsInOuter(OuterObject))
527 Вызывает SECTION("Reference to external object initialized from template")
529 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
530 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
532 Вызывает REQUIRE(OuterObject->ExternalObject != nullptr)
533 Вызывает CHECK_FALSE(OuterObject->ExternalObject->IsInOuter(Template))
534 Вызывает CHECK_FALSE(OuterObject->ExternalObject->IsInOuter(OuterObject))
536 Вызывает CHECK(OuterObject->ExternalObject == Template->ExternalObject)
539 Вызывает SECTION("Transient default subobject initialized from CDO")
541 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
543 Вызывает REQUIRE(OuterObject->TransientInnerObject != nullptr)
544 Вызывает CHECK(OuterObject->TransientInnerObject->IsInOuter(OuterObject))
546 Вызывает CHECK(OuterObject->TransientInnerObject->TestValue == 100)
548 Вызывает CHECK(OuterObject->TransientInnerObject->HasAllFlags(RF_DefaultSubObject))
549 Вызывает CHECK(OuterObject->TransientInnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
552 Вызывает CHECK_FALSE(OuterObject->TransientInnerObject->HasAnyFlags(RF_Transient))
554 Вызывает CHECK_FALSE(OuterObject->TransientInnerObject->IsTemplate())
555 Вызывает CHECK(OuterObject->TransientInnerObject->IsDefaultSubobject())
556 Вызывает CHECK_FALSE(OuterObject->TransientInnerObject->IsTemplateForSubobjects())
558 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
559 Вызывает CHECK(OuterObject->TransientInnerObject != NewOuterObject->TransientInnerObject)
562 Вызывает SECTION("Transient default subobject initialized from template")
564 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
565 Записывает в Template->TransientInnerObject->TestValue значение 200
567 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
569 Вызывает REQUIRE(OuterObject->TransientInnerObject != nullptr)
570 Вызывает CHECK(OuterObject->TransientInnerObject->IsInOuter(OuterObject))
572 Вызывает CHECK(OuterObject->TransientInnerObject->TestValue == 200)
574 Вызывает CHECK(OuterObject->TransientInnerObject->HasAllFlags(RF_DefaultSubObject))
575 Вызывает CHECK(OuterObject->TransientInnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
578 Вызывает CHECK_FALSE(OuterObject->TransientInnerObject->HasAnyFlags(RF_Transient))
580 Вызывает CHECK_FALSE(OuterObject->TransientInnerObject->IsTemplate())
581 Вызывает CHECK(OuterObject->TransientInnerObject->IsDefaultSubobject())
582 Вызывает CHECK_FALSE(OuterObject->TransientInnerObject->IsTemplateForSubobjects())
584 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
585 Вызывает CHECK(OuterObject->TransientInnerObject != NewOuterObject->TransientInnerObject)
588 Вызывает SECTION("Local-only default subobject initialized from template with transient data")
590 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
592 Вызывает REQUIRE(Template->LocalOnlyInnerObject != nullptr)
593 Вызывает CHECK(Template->LocalOnlyInnerObject->TestValue == 100)
595 Записывает в Template->LocalOnlyInnerObject->TestValue значение 200
597 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
599 Вызывает CHECK(OuterObject->LocalOnlyInnerObject != nullptr)
600 Вызывает CHECK(OuterObject->LocalOnlyInnerObject->IsInOuter(OuterObject))
602 Если (InstancingTestClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
606   Вызывает CHECK(OuterObject->LocalOnlyInnerObject->TestValue == 200)
608 Иначе
611   Вызывает CHECK(OuterObject->LocalOnlyInnerObject->TestValue == 100)
614 Вызывает CHECK_FALSE(OuterObject->LocalOnlyInnerObject->IsTemplate())
615 Вызывает CHECK(OuterObject->LocalOnlyInnerObject->IsDefaultSubobject())
616 Вызывает CHECK_FALSE(OuterObject->LocalOnlyInnerObject->IsTemplateForSubobjects())
619 Вызывает SECTION("Native property initialized from CDO using NewObject()")
621 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
623 Вызывает REQUIRE(OuterObject->InnerObjectUsingNew != nullptr)
624 Вызывает CHECK(OuterObject->InnerObjectUsingNew->IsInOuter(OuterObject))
626 Вызывает CHECK(OuterObject->InnerObjectUsingNew->TestValue == 100)
628 Вызывает CHECK_FALSE(OuterObject->InnerObjectUsingNew->HasAllFlags(RF_DefaultSubObject))
629 Вызывает CHECK(OuterObject->InnerObjectUsingNew->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
631 Вызывает CHECK_FALSE(OuterObject->InnerObjectUsingNew->IsTemplate())
632 Вызывает CHECK(OuterObject->InnerObjectUsingNew->IsDefaultSubobject())
633 Вызывает CHECK_FALSE(OuterObject->InnerObjectUsingNew->IsTemplateForSubobjects())
635 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
636 Вызывает CHECK(OuterObject->InnerObjectUsingNew != NewOuterObject->InnerObjectUsingNew)
639 Вызывает SECTION("Native property initialized from template using NewObject()")
641 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
642 Записывает в Template->InnerObjectUsingNew->TestValue значение 200
644 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
646 Вызывает REQUIRE(OuterObject->InnerObjectUsingNew != nullptr)
647 Вызывает CHECK(OuterObject->InnerObjectUsingNew->IsInOuter(OuterObject))
649 Если (InstancingTestClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
654   Вызывает CHECK(OuterObject->InnerObjectUsingNew->TestValue == 200)
656 Иначе
660   Вызывает CHECK(OuterObject->InnerObjectUsingNew->TestValue == 100)
663 Вызывает CHECK_FALSE(OuterObject->InnerObjectUsingNew->HasAllFlags(RF_DefaultSubObject))
664 Вызывает CHECK(OuterObject->InnerObjectUsingNew->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
666 Вызывает CHECK_FALSE(OuterObject->InnerObjectUsingNew->IsTemplate())
667 Вызывает CHECK(OuterObject->InnerObjectUsingNew->IsDefaultSubobject())
668 Вызывает CHECK_FALSE(OuterObject->InnerObjectUsingNew->IsTemplateForSubobjects())
670 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
671 Вызывает CHECK(OuterObject->InnerObjectUsingNew != NewOuterObject->InnerObjectUsingNew)
674 Вызывает SECTION("Transient native property initialized from CDO using NewObject()")
676 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
680 Вызывает REQUIRE(OuterObject->TransientInnerObjectUsingNew != nullptr)
681 Вызывает CHECK(OuterObject->TransientInnerObjectUsingNew->IsInOuter(OuterObject))
683 Вызывает CHECK(OuterObject->TransientInnerObjectUsingNew->TestValue == 100)
685 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectUsingNew->HasAllFlags(RF_DefaultSubObject))
686 Вызывает CHECK(OuterObject->TransientInnerObjectUsingNew->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
688 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectUsingNew->IsTemplate())
689 Вызывает CHECK(OuterObject->TransientInnerObjectUsingNew->IsDefaultSubobject())
690 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectUsingNew->IsTemplateForSubobjects())
692 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
693 Вызывает CHECK(OuterObject->TransientInnerObjectUsingNew != NewOuterObject->TransientInnerObjectUsingNew)
696 Вызывает SECTION("Transient native property initialized from template using NewObject()")
698 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
699 Записывает в Template->TransientInnerObjectUsingNew->TestValue значение 200
701 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
703 Вызывает REQUIRE(OuterObject->TransientInnerObjectUsingNew != nullptr)
704 Вызывает CHECK(OuterObject->TransientInnerObjectUsingNew->IsInOuter(OuterObject))
713 Вызывает CHECK(OuterObject->TransientInnerObjectUsingNew->TestValue == 100)
715 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectUsingNew->HasAllFlags(RF_DefaultSubObject))
716 Вызывает CHECK(OuterObject->TransientInnerObjectUsingNew->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
718 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectUsingNew->IsTemplate())
719 Вызывает CHECK(OuterObject->TransientInnerObjectUsingNew->IsDefaultSubobject())
720 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectUsingNew->IsTemplateForSubobjects())
722 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
723 Вызывает CHECK(OuterObject->TransientInnerObjectUsingNew != NewOuterObject->TransientInnerObjectUsingNew)
726 Вызывает SECTION("DuplicateTransient native property initialized from CDO using NewObject()")
728 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
732 Вызывает REQUIRE(OuterObject->DuplicateTransientInnerObjectUsingNew != nullptr)
733 Вызывает CHECK(OuterObject->DuplicateTransientInnerObjectUsingNew->IsInOuter(OuterObject))
735 Вызывает CHECK(OuterObject->DuplicateTransientInnerObjectUsingNew->TestValue == 100)
737 Вызывает CHECK_FALSE(OuterObject->DuplicateTransientInnerObjectUsingNew->HasAllFlags(RF_DefaultSubObject))
738 Вызывает CHECK(OuterObject->DuplicateTransientInnerObjectUsingNew->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
740 Вызывает CHECK_FALSE(OuterObject->DuplicateTransientInnerObjectUsingNew->IsTemplate())
741 Вызывает CHECK(OuterObject->DuplicateTransientInnerObjectUsingNew->IsDefaultSubobject())
742 Вызывает CHECK_FALSE(OuterObject->DuplicateTransientInnerObjectUsingNew->IsTemplateForSubobjects())
744 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
745 Вызывает CHECK(OuterObject->DuplicateTransientInnerObjectUsingNew != NewOuterObject->DuplicateTransientInnerObjectUsingNew)
748 Вызывает SECTION("DuplicateTransient native property initialized from template using NewObject()")
750 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
751 Записывает в Template->DuplicateTransientInnerObjectUsingNew->TestValue значение 200
753 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
755 Вызывает REQUIRE(OuterObject->DuplicateTransientInnerObjectUsingNew != nullptr)
756 Вызывает CHECK(OuterObject->DuplicateTransientInnerObjectUsingNew->IsInOuter(OuterObject))
760 Вызывает CHECK(OuterObject->DuplicateTransientInnerObjectUsingNew->TestValue == 100)
762 Вызывает CHECK_FALSE(OuterObject->DuplicateTransientInnerObjectUsingNew->HasAllFlags(RF_DefaultSubObject))
763 Вызывает CHECK(OuterObject->DuplicateTransientInnerObjectUsingNew->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
765 Вызывает CHECK_FALSE(OuterObject->DuplicateTransientInnerObjectUsingNew->IsTemplate())
766 Вызывает CHECK(OuterObject->DuplicateTransientInnerObjectUsingNew->IsDefaultSubobject())
767 Вызывает CHECK_FALSE(OuterObject->DuplicateTransientInnerObjectUsingNew->IsTemplateForSubobjects())
769 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
770 Вызывает CHECK(OuterObject->DuplicateTransientInnerObjectUsingNew != NewOuterObject->DuplicateTransientInnerObjectUsingNew)
773 Вызывает SECTION("Native property initialized to a transient type instantiation from CDO")
775 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
777 Вызывает REQUIRE(OuterObject->TransientInnerObjectFromType != nullptr)
778 Вызывает CHECK(OuterObject->TransientInnerObjectFromType->IsInOuter(OuterObject))
780 Вызывает CHECK(OuterObject->TransientInnerObjectFromType->TestValue == 100)
783 Вызывает CHECK(OuterObject->TransientInnerObjectFromType->HasAllFlags(RF_Transient))
785 Вызывает CHECK(OuterObject->TransientInnerObjectFromType->HasAllFlags(RF_DefaultSubObject))
786 Вызывает CHECK(OuterObject->TransientInnerObjectFromType->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
788 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectFromType->IsTemplate())
789 Вызывает CHECK(OuterObject->TransientInnerObjectFromType->IsDefaultSubobject())
790 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectFromType->IsTemplateForSubobjects())
792 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
793 Вызывает CHECK(OuterObject->TransientInnerObjectFromType != NewOuterObject->TransientInnerObjectFromType)
796 Вызывает SECTION("Native property initialized to a transient type instantiation from template")
798 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
799 Записывает в Template->TransientInnerObjectFromType->TestValue значение 200
801 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
803 Вызывает REQUIRE(OuterObject->TransientInnerObjectFromType != nullptr)
804 Вызывает CHECK(OuterObject->TransientInnerObjectFromType->IsInOuter(OuterObject))
807 Вызывает CHECK(OuterObject->TransientInnerObjectFromType->TestValue == 200)
810 Вызывает CHECK(OuterObject->TransientInnerObjectFromType->HasAllFlags(RF_Transient))
811 Вызывает CHECK_FALSE(Template->TransientInnerObjectFromType->HasAnyFlags(RF_Transient))
813 Вызывает CHECK(OuterObject->TransientInnerObjectFromType->HasAllFlags(RF_DefaultSubObject))
814 Вызывает CHECK(OuterObject->TransientInnerObjectFromType->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
816 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectFromType->IsTemplate())
817 Вызывает CHECK(OuterObject->TransientInnerObjectFromType->IsDefaultSubobject())
818 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectFromType->IsTemplateForSubobjects())
820 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
821 Вызывает CHECK(OuterObject->TransientInnerObjectFromType != NewOuterObject->TransientInnerObjectFromType)
```

<a id="sym-1265567"></a>

## UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_Array

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 825 · function

```
void UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_Array(UClass * InstancingTestClass)
```

AST с фрагментами · строки 825–978

```
827 Вызывает SECTION("Array of default subobjects initialized from CDO")
829 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
831 Вызывает CHECK_FALSE(OuterObject->InnerObjectArray.IsEmpty())
832 Перебор — for (USubobjectInstancingTestObject* InnerObject : OuterObject->InnerObjectArray)
834   Вызывает REQUIRE(InnerObject != nullptr)
835   Вызывает CHECK(InnerObject->IsInOuter(OuterObject))
837   Вызывает CHECK(InnerObject->TestValue == 100)
839   Вызывает CHECK(InnerObject->HasAllFlags(RF_DefaultSubObject))
840   Вызывает CHECK(InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
842   Вызывает CHECK_FALSE(InnerObject->IsTemplate())
843   Вызывает CHECK(InnerObject->IsDefaultSubobject())
844   Вызывает CHECK_FALSE(InnerObject->IsTemplateForSubobjects())
848 Вызывает SECTION("Array of default subobjects initialized from template")
850 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
851 Перебор — for (USubobjectInstancingTestObject* InnerObject : Template->InnerObjectArray)
853   Записывает в InnerObject->TestValue значение 200
856 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
858 Вызывает CHECK_FALSE(OuterObject->InnerObjectArray.IsEmpty())
859 Перебор — for (USubobjectInstancingTestObject* InnerObject : OuterObject->InnerObjectArray)
861   Вызывает REQUIRE(InnerObject != nullptr)
862   Вызывает CHECK(InnerObject->IsInOuter(OuterObject))
864   Вызывает CHECK(InnerObject->TestValue == 200)
866   Вызывает CHECK(InnerObject->HasAllFlags(RF_DefaultSubObject))
867   Вызывает CHECK(InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
869   Вызывает CHECK_FALSE(InnerObject->IsTemplate())
870   Вызывает CHECK(InnerObject->IsDefaultSubobject())
871   Вызывает CHECK_FALSE(InnerObject->IsTemplateForSubobjects())
875 Вызывает SECTION("Array of default subobjects from type initialized from CDO")
877 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
879 Вызывает CHECK_FALSE(OuterObject->InnerObjectFromTypeArray.IsEmpty())
880 Перебор — for (USubobjectInstancingTestObject* InnerObjectFromType : OuterObject->InnerObjectFromTypeArray)
882   Вызывает REQUIRE(InnerObjectFromType != nullptr)
883   Вызывает CHECK(InnerObjectFromType->IsInOuter(OuterObject))
885   Вызывает CHECK(InnerObjectFromType->TestValue == 100)
887   Вызывает CHECK(InnerObjectFromType->HasAllFlags(RF_DefaultSubObject))
888   Вызывает CHECK(InnerObjectFromType->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
890   Вызывает CHECK_FALSE(InnerObjectFromType->IsTemplate())
891   Вызывает CHECK(InnerObjectFromType->IsDefaultSubobject())
892   Вызывает CHECK_FALSE(InnerObjectFromType->IsTemplateForSubobjects())
896 Вызывает SECTION("Array of default subobjects from type initialized from template")
898 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
899 Перебор — for (USubobjectInstancingTestObject* InnerObjectFromType : Template->InnerObjectFromTypeArray)
901   Записывает в InnerObjectFromType->TestValue значение 200
904 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
906 Вызывает CHECK_FALSE(OuterObject->InnerObjectFromTypeArray.IsEmpty())
907 Перебор — for (USubobjectInstancingTestObject* InnerObjectFromType : OuterObject->InnerObjectFromTypeArray)
909   Вызывает REQUIRE(InnerObjectFromType != nullptr)
910   Вызывает CHECK(InnerObjectFromType->IsInOuter(OuterObject))
912   Вызывает CHECK(InnerObjectFromType->TestValue == 200)
914   Вызывает CHECK(InnerObjectFromType->HasAllFlags(RF_DefaultSubObject))
915   Вызывает CHECK(InnerObjectFromType->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
917   Вызывает CHECK_FALSE(InnerObjectFromType->IsTemplate())
918   Вызывает CHECK(InnerObjectFromType->IsDefaultSubobject())
919   Вызывает CHECK_FALSE(InnerObjectFromType->IsTemplateForSubobjects())
923 Вызывает SECTION("Transient array of default subobjects initialized from CDO")
925 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
929 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectArray.IsEmpty())
930 Перебор — for (USubobjectInstancingTestObject* InnerObject : OuterObject->TransientInnerObjectArray)
932   Вызывает REQUIRE(InnerObject != nullptr)
933   Вызывает CHECK(InnerObject->IsInOuter(OuterObject))
935   Вызывает CHECK(InnerObject->TestValue == 100)
937   Вызывает CHECK(InnerObject->HasAllFlags(RF_DefaultSubObject))
938   Вызывает CHECK(InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
940   Вызывает CHECK_FALSE(InnerObject->HasAllFlags(RF_Transient))
942   Вызывает CHECK_FALSE(InnerObject->IsTemplate())
943   Вызывает CHECK(InnerObject->IsDefaultSubobject())
944   Вызывает CHECK_FALSE(InnerObject->IsTemplateForSubobjects())
948 Вызывает SECTION("Transient array of default subobjects initialized from template")
950 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
951 Перебор — for (USubobjectInstancingTestObject* InnerObject : Template->TransientInnerObjectArray)
953   Записывает в InnerObject->TestValue значение 200
956 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
961 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectArray.IsEmpty())
962 Перебор — for (USubobjectInstancingTestObject* InnerObject : OuterObject->TransientInnerObjectArray)
964   Вызывает REQUIRE(InnerObject != nullptr)
965   Вызывает CHECK(InnerObject->IsInOuter(OuterObject))
967   Вызывает CHECK(InnerObject->TestValue == 200)
969   Вызывает CHECK(InnerObject->HasAllFlags(RF_DefaultSubObject))
970   Вызывает CHECK(InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
971   Вызывает CHECK_FALSE(InnerObject->HasAllFlags(RF_Transient))
973   Вызывает CHECK_FALSE(InnerObject->IsTemplate())
974   Вызывает CHECK(InnerObject->IsDefaultSubobject())
975   Вызывает CHECK_FALSE(InnerObject->IsTemplateForSubobjects())
```

<a id="sym-1265568"></a>

## UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_Set

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 980 · function

```
void UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_Set(UClass * InstancingTestClass)
```

AST с фрагментами · строки 980–1133

```
982 Вызывает SECTION("Set of default subobjects initialized from CDO")
984 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
986 Вызывает CHECK_FALSE(OuterObject->InnerObjectSet.IsEmpty())
987 Перебор — for (USubobjectInstancingTestObject* InnerObject : OuterObject->InnerObjectSet)
989   Вызывает REQUIRE(InnerObject != nullptr)
990   Вызывает CHECK(InnerObject->IsInOuter(OuterObject))
992   Вызывает CHECK(InnerObject->TestValue == 100)
994   Вызывает CHECK(InnerObject->HasAllFlags(RF_DefaultSubObject))
995   Вызывает CHECK(InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
997   Вызывает CHECK_FALSE(InnerObject->IsTemplate())
998   Вызывает CHECK(InnerObject->IsDefaultSubobject())
999   Вызывает CHECK_FALSE(InnerObject->IsTemplateForSubobjects())
1003 Вызывает SECTION("Set of default subobjects initialized from template")
1005 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
1006 Перебор — for (USubobjectInstancingTestObject* InnerObject : Template->InnerObjectSet)
1008   Записывает в InnerObject->TestValue значение 200
1011 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
1013 Вызывает CHECK_FALSE(OuterObject->InnerObjectSet.IsEmpty())
1014 Перебор — for (USubobjectInstancingTestObject* InnerObject : OuterObject->InnerObjectSet)
1016   Вызывает REQUIRE(InnerObject != nullptr)
1017   Вызывает CHECK(InnerObject->IsInOuter(OuterObject))
1019   Вызывает CHECK(InnerObject->TestValue == 200)
1021   Вызывает CHECK(InnerObject->HasAllFlags(RF_DefaultSubObject))
1022   Вызывает CHECK(InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1024   Вызывает CHECK_FALSE(InnerObject->IsTemplate())
1025   Вызывает CHECK(InnerObject->IsDefaultSubobject())
1026   Вызывает CHECK_FALSE(InnerObject->IsTemplateForSubobjects())
1030 Вызывает SECTION("Set of default subobjects from type initialized from CDO")
1032 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1034 Вызывает CHECK_FALSE(OuterObject->InnerObjectFromTypeSet.IsEmpty())
1035 Перебор — for (USubobjectInstancingTestObject* InnerObjectFromType : OuterObject->InnerObjectFromTypeSet)
1037   Вызывает REQUIRE(InnerObjectFromType != nullptr)
1038   Вызывает CHECK(InnerObjectFromType->IsInOuter(OuterObject))
1040   Вызывает CHECK(InnerObjectFromType->TestValue == 100)
1042   Вызывает CHECK(InnerObjectFromType->HasAllFlags(RF_DefaultSubObject))
1043   Вызывает CHECK(InnerObjectFromType->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1045   Вызывает CHECK_FALSE(InnerObjectFromType->IsTemplate())
1046   Вызывает CHECK(InnerObjectFromType->IsDefaultSubobject())
1047   Вызывает CHECK_FALSE(InnerObjectFromType->IsTemplateForSubobjects())
1051 Вызывает SECTION("Set of default subobjects from type initialized from template")
1053 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
1054 Перебор — for (USubobjectInstancingTestObject* InnerObjectFromType : Template->InnerObjectFromTypeSet)
1056   Записывает в InnerObjectFromType->TestValue значение 200
1059 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
1061 Вызывает CHECK_FALSE(OuterObject->InnerObjectFromTypeSet.IsEmpty())
1062 Перебор — for (USubobjectInstancingTestObject* InnerObjectFromType : OuterObject->InnerObjectFromTypeSet)
1064   Вызывает REQUIRE(InnerObjectFromType != nullptr)
1065   Вызывает CHECK(InnerObjectFromType->IsInOuter(OuterObject))
1067   Вызывает CHECK(InnerObjectFromType->TestValue == 200)
1069   Вызывает CHECK(InnerObjectFromType->HasAllFlags(RF_DefaultSubObject))
1070   Вызывает CHECK(InnerObjectFromType->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1072   Вызывает CHECK_FALSE(InnerObjectFromType->IsTemplate())
1073   Вызывает CHECK(InnerObjectFromType->IsDefaultSubobject())
1074   Вызывает CHECK_FALSE(InnerObjectFromType->IsTemplateForSubobjects())
1078 Вызывает SECTION("Transient set of default subobjects initialized from CDO")
1080 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1084 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectSet.IsEmpty())
1085 Перебор — for (USubobjectInstancingTestObject* InnerObject : OuterObject->TransientInnerObjectSet)
1087   Вызывает REQUIRE(InnerObject != nullptr)
1088   Вызывает CHECK(InnerObject->IsInOuter(OuterObject))
1090   Вызывает CHECK(InnerObject->TestValue == 100)
1092   Вызывает CHECK(InnerObject->HasAllFlags(RF_DefaultSubObject))
1093   Вызывает CHECK(InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1095   Вызывает CHECK_FALSE(InnerObject->HasAllFlags(RF_Transient))
1097   Вызывает CHECK_FALSE(InnerObject->IsTemplate())
1098   Вызывает CHECK(InnerObject->IsDefaultSubobject())
1099   Вызывает CHECK_FALSE(InnerObject->IsTemplateForSubobjects())
1103 Вызывает SECTION("Transient set of default subobjects initialized from template")
1105 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
1106 Перебор — for (USubobjectInstancingTestObject* InnerObject : Template->TransientInnerObjectSet)
1108   Записывает в InnerObject->TestValue значение 200
1111 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
1116 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectSet.IsEmpty())
1117 Перебор — for (USubobjectInstancingTestObject* InnerObject : OuterObject->TransientInnerObjectSet)
1119   Вызывает REQUIRE(InnerObject != nullptr)
1120   Вызывает CHECK(InnerObject->IsInOuter(OuterObject))
1122   Вызывает CHECK(InnerObject->TestValue == 200)
1124   Вызывает CHECK(InnerObject->HasAllFlags(RF_DefaultSubObject))
1125   Вызывает CHECK(InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1126   Вызывает CHECK_FALSE(InnerObject->HasAllFlags(RF_Transient))
1128   Вызывает CHECK_FALSE(InnerObject->IsTemplate())
1129   Вызывает CHECK(InnerObject->IsDefaultSubobject())
1130   Вызывает CHECK_FALSE(InnerObject->IsTemplateForSubobjects())
```

<a id="sym-1265569"></a>

## UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_Map

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 1135 · function

```
void UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_Map(UClass * InstancingTestClass)
```

AST с фрагментами · строки 1135–1365

```
1137 Вызывает SECTION("Map of default subobjects initialized from CDO")
1139 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1141 Вызывает CHECK_FALSE(OuterObject->InnerObjectMap.IsEmpty())
1142 Перебор — for (TPair<USubobjectInstancingTestObject*, USubobjectInstancingTestObject*> InnerObjectPair : OuterObject->InnerObjectMap)
1144   Вызывает REQUIRE(InnerObjectPair.Key != nullptr)
1145   Вызывает CHECK(InnerObjectPair.Key->IsInOuter(OuterObject))
1147   Вызывает CHECK(InnerObjectPair.Key->TestValue == 100)
1149   Вызывает CHECK(InnerObjectPair.Key->HasAllFlags(RF_DefaultSubObject))
1150   Вызывает CHECK(InnerObjectPair.Key->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1152   Вызывает CHECK_FALSE(InnerObjectPair.Key->IsTemplate())
1153   Вызывает CHECK(InnerObjectPair.Key->IsDefaultSubobject())
1154   Вызывает CHECK_FALSE(InnerObjectPair.Key->IsTemplateForSubobjects())
1156   Вызывает REQUIRE(InnerObjectPair.Value != nullptr)
1157   Вызывает CHECK(InnerObjectPair.Value->IsInOuter(OuterObject))
1159   Вызывает CHECK(InnerObjectPair.Value->TestValue == 100)
1161   Вызывает CHECK(InnerObjectPair.Value->HasAllFlags(RF_DefaultSubObject))
1162   Вызывает CHECK(InnerObjectPair.Value->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1164   Вызывает CHECK_FALSE(InnerObjectPair.Value->IsTemplate())
1165   Вызывает CHECK(InnerObjectPair.Value->IsDefaultSubobject())
1166   Вызывает CHECK_FALSE(InnerObjectPair.Value->IsTemplateForSubobjects())
1170 Вызывает SECTION("Map of default subobjects initialized from template")
1172 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
1173 Перебор — for (TPair<USubobjectInstancingTestObject*, USubobjectInstancingTestObject*> InnerObjectPair : Template->InnerObjectMap)
1175   Записывает в InnerObjectPair.Key->TestValue значение 200
1176   Записывает в InnerObjectPair.Value->TestValue значение 300
1179 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
1181 Вызывает CHECK_FALSE(OuterObject->InnerObjectMap.IsEmpty())
1182 Перебор — for (TPair<USubobjectInstancingTestObject*, USubobjectInstancingTestObject*> InnerObjectPair : OuterObject->InnerObjectMap)
1184   Вызывает REQUIRE(InnerObjectPair.Key != nullptr)
1185   Вызывает CHECK(InnerObjectPair.Key->IsInOuter(OuterObject))
1187   Вызывает CHECK(InnerObjectPair.Key->TestValue == 200)
1189   Вызывает CHECK(InnerObjectPair.Key->HasAllFlags(RF_DefaultSubObject))
1190   Вызывает CHECK(InnerObjectPair.Key->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1192   Вызывает CHECK_FALSE(InnerObjectPair.Key->IsTemplate())
1193   Вызывает CHECK(InnerObjectPair.Key->IsDefaultSubobject())
1194   Вызывает CHECK_FALSE(InnerObjectPair.Key->IsTemplateForSubobjects())
1196   Вызывает REQUIRE(InnerObjectPair.Value != nullptr)
1197   Вызывает CHECK(InnerObjectPair.Value->IsInOuter(OuterObject))
1199   Вызывает CHECK(InnerObjectPair.Value->TestValue == 300)
1201   Вызывает CHECK(InnerObjectPair.Value->HasAllFlags(RF_DefaultSubObject))
1202   Вызывает CHECK(InnerObjectPair.Value->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1204   Вызывает CHECK_FALSE(InnerObjectPair.Value->IsTemplate())
1205   Вызывает CHECK(InnerObjectPair.Value->IsDefaultSubobject())
1206   Вызывает CHECK_FALSE(InnerObjectPair.Value->IsTemplateForSubobjects())
1210 Вызывает SECTION("Map of default subobjects from type initialized from CDO")
1212 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1214 Вызывает CHECK_FALSE(OuterObject->InnerObjectFromTypeMap.IsEmpty())
1215 Перебор — for (TPair<USubobjectInstancingTestObject*, USubobjectInstancingTestObject*> InnerObjectFromTypePair : OuterObject->InnerObjectFromTypeMap)
1217   Вызывает REQUIRE(InnerObjectFromTypePair.Key != nullptr)
1218   Вызывает CHECK(InnerObjectFromTypePair.Key->IsInOuter(OuterObject))
1220   Вызывает CHECK(InnerObjectFromTypePair.Key->TestValue == 100)
1222   Вызывает CHECK(InnerObjectFromTypePair.Key->HasAllFlags(RF_DefaultSubObject))
1223   Вызывает CHECK(InnerObjectFromTypePair.Key->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1225   Вызывает CHECK_FALSE(InnerObjectFromTypePair.Key->IsTemplate())
1226   Вызывает CHECK(InnerObjectFromTypePair.Key->IsDefaultSubobject())
1227   Вызывает CHECK_FALSE(InnerObjectFromTypePair.Key->IsTemplateForSubobjects())
1229   Вызывает REQUIRE(InnerObjectFromTypePair.Value != nullptr)
1230   Вызывает CHECK(InnerObjectFromTypePair.Value->IsInOuter(OuterObject))
1232   Вызывает CHECK(InnerObjectFromTypePair.Value->TestValue == 100)
1234   Вызывает CHECK(InnerObjectFromTypePair.Value->HasAllFlags(RF_DefaultSubObject))
1235   Вызывает CHECK(InnerObjectFromTypePair.Value->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1237   Вызывает CHECK_FALSE(InnerObjectFromTypePair.Value->IsTemplate())
1238   Вызывает CHECK(InnerObjectFromTypePair.Value->IsDefaultSubobject())
1239   Вызывает CHECK_FALSE(InnerObjectFromTypePair.Value->IsTemplateForSubobjects())
1243 Вызывает SECTION("Map of default subobjects from type initialized from template")
1245 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
1246 Перебор — for (TPair<USubobjectInstancingTestObject*, USubobjectInstancingTestObject*> InnerObjectFromTypePair : Template->InnerObjectFromTypeMap)
1248   Записывает в InnerObjectFromTypePair.Key->TestValue значение 200
1249   Записывает в InnerObjectFromTypePair.Value->TestValue значение 300
1252 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
1254 Вызывает CHECK_FALSE(OuterObject->InnerObjectFromTypeMap.IsEmpty())
1255 Перебор — for (TPair<USubobjectInstancingTestObject*, USubobjectInstancingTestObject*> InnerObjectFromTypePair : OuterObject->InnerObjectFromTypeMap)
1257   Вызывает REQUIRE(InnerObjectFromTypePair.Key != nullptr)
1258   Вызывает CHECK(InnerObjectFromTypePair.Key->IsInOuter(OuterObject))
1260   Вызывает CHECK(InnerObjectFromTypePair.Key->TestValue == 200)
1262   Вызывает CHECK(InnerObjectFromTypePair.Key->HasAllFlags(RF_DefaultSubObject))
1263   Вызывает CHECK(InnerObjectFromTypePair.Key->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1265   Вызывает CHECK_FALSE(InnerObjectFromTypePair.Key->IsTemplate())
1266   Вызывает CHECK(InnerObjectFromTypePair.Key->IsDefaultSubobject())
1267   Вызывает CHECK_FALSE(InnerObjectFromTypePair.Key->IsTemplateForSubobjects())
1269   Вызывает REQUIRE(InnerObjectFromTypePair.Value != nullptr)
1270   Вызывает CHECK(InnerObjectFromTypePair.Value->IsInOuter(OuterObject))
1272   Вызывает CHECK(InnerObjectFromTypePair.Value->TestValue == 300)
1274   Вызывает CHECK(InnerObjectFromTypePair.Value->HasAllFlags(RF_DefaultSubObject))
1275   Вызывает CHECK(InnerObjectFromTypePair.Value->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1277   Вызывает CHECK_FALSE(InnerObjectFromTypePair.Value->IsTemplate())
1278   Вызывает CHECK(InnerObjectFromTypePair.Value->IsDefaultSubobject())
1279   Вызывает CHECK_FALSE(InnerObjectFromTypePair.Value->IsTemplateForSubobjects())
1283 Вызывает SECTION("Transient map of default subobjects initialized from CDO")
1285 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1289 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectMap.IsEmpty())
1290 Перебор — for (TPair<USubobjectInstancingTestObject*, USubobjectInstancingTestObject*> InnerObjectPair : OuterObject->TransientInnerObjectMap)
1292   Вызывает REQUIRE(InnerObjectPair.Key != nullptr)
1293   Вызывает CHECK(InnerObjectPair.Key->IsInOuter(OuterObject))
1295   Вызывает CHECK(InnerObjectPair.Key->TestValue == 100)
1297   Вызывает CHECK(InnerObjectPair.Key->HasAllFlags(RF_DefaultSubObject))
1298   Вызывает CHECK(InnerObjectPair.Key->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1300   Вызывает CHECK_FALSE(InnerObjectPair.Key->HasAllFlags(RF_Transient))
1302   Вызывает CHECK_FALSE(InnerObjectPair.Key->IsTemplate())
1303   Вызывает CHECK(InnerObjectPair.Key->IsDefaultSubobject())
1304   Вызывает CHECK_FALSE(InnerObjectPair.Key->IsTemplateForSubobjects())
1306   Вызывает REQUIRE(InnerObjectPair.Value != nullptr)
1307   Вызывает CHECK(InnerObjectPair.Value->IsInOuter(OuterObject))
1309   Вызывает CHECK(InnerObjectPair.Value->TestValue == 100)
1311   Вызывает CHECK(InnerObjectPair.Value->HasAllFlags(RF_DefaultSubObject))
1312   Вызывает CHECK(InnerObjectPair.Value->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1313   Вызывает CHECK_FALSE(InnerObjectPair.Value->HasAllFlags(RF_Transient))
1315   Вызывает CHECK_FALSE(InnerObjectPair.Value->IsTemplate())
1316   Вызывает CHECK(InnerObjectPair.Value->IsDefaultSubobject())
1317   Вызывает CHECK_FALSE(InnerObjectPair.Value->IsTemplateForSubobjects())
1321 Вызывает SECTION("Transient map of default subobjects initialized from template")
1323 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
1324 Перебор — for (TPair<USubobjectInstancingTestObject*, USubobjectInstancingTestObject*> InnerObjectPair : Template->TransientInnerObjectMap)
1326   Записывает в InnerObjectPair.Key->TestValue значение 200
1327   Записывает в InnerObjectPair.Value->TestValue значение 300
1330 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
1335 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectMap.IsEmpty())
1336 Перебор — for (TPair<USubobjectInstancingTestObject*, USubobjectInstancingTestObject*> InnerObjectPair : OuterObject->TransientInnerObjectMap)
1338   Вызывает REQUIRE(InnerObjectPair.Key != nullptr)
1339   Вызывает CHECK(InnerObjectPair.Key->IsInOuter(OuterObject))
1341   Вызывает CHECK(InnerObjectPair.Key->TestValue == 200)
1343   Вызывает CHECK(InnerObjectPair.Key->HasAllFlags(RF_DefaultSubObject))
1344   Вызывает CHECK(InnerObjectPair.Key->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1345   Вызывает CHECK_FALSE(InnerObjectPair.Key->HasAllFlags(RF_Transient))
1347   Вызывает CHECK_FALSE(InnerObjectPair.Key->IsTemplate())
1348   Вызывает CHECK(InnerObjectPair.Key->IsDefaultSubobject())
1349   Вызывает CHECK_FALSE(InnerObjectPair.Key->IsTemplateForSubobjects())
1351   Вызывает REQUIRE(InnerObjectPair.Value != nullptr)
1352   Вызывает CHECK(InnerObjectPair.Value->IsInOuter(OuterObject))
1354   Вызывает CHECK(InnerObjectPair.Value->TestValue == 300)
1356   Вызывает CHECK(InnerObjectPair.Value->HasAllFlags(RF_DefaultSubObject))
1357   Вызывает CHECK(InnerObjectPair.Value->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1358   Вызывает CHECK_FALSE(InnerObjectPair.Value->HasAllFlags(RF_Transient))
1360   Вызывает CHECK_FALSE(InnerObjectPair.Value->IsTemplate())
1361   Вызывает CHECK(InnerObjectPair.Value->IsDefaultSubobject())
1362   Вызывает CHECK_FALSE(InnerObjectPair.Value->IsTemplateForSubobjects())
```

<a id="sym-1265570"></a>

## UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_Struct

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 1367 · function

```
void UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_Struct(UClass * InstancingTestClass)
```

AST с фрагментами · строки 1367–1502

```
1369 Вызывает SECTION("Struct member with default subobject initialized from CDO")
1371 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1373 Вызывает REQUIRE(OuterObject->StructWithInnerObjects.InnerObject != nullptr)
1374 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObject->IsInOuter(OuterObject))
1376 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObject->TestValue == 100)
1378 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObject->HasAllFlags(RF_DefaultSubObject))
1379 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1381 Вызывает CHECK_FALSE(OuterObject->StructWithInnerObjects.InnerObject->IsTemplate())
1382 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObject->IsDefaultSubobject())
1383 Вызывает CHECK_FALSE(OuterObject->StructWithInnerObjects.InnerObject->IsTemplateForSubobjects())
1385 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1386 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObject != NewOuterObject->StructWithInnerObjects.InnerObject)
1389 Вызывает SECTION("Struct member with default subobject initialized from template")
1391 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
1392 Записывает в Template->StructWithInnerObjects.InnerObject->TestValue значение 200
1394 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
1396 Вызывает REQUIRE(OuterObject->StructWithInnerObjects.InnerObject != nullptr)
1397 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObject->IsInOuter(OuterObject))
1399 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObject->TestValue == 200)
1401 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObject->HasAllFlags(RF_DefaultSubObject))
1402 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1404 Вызывает CHECK_FALSE(OuterObject->StructWithInnerObjects.InnerObject->IsTemplate())
1405 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObject->IsDefaultSubobject())
1406 Вызывает CHECK_FALSE(OuterObject->StructWithInnerObjects.InnerObject->IsTemplateForSubobjects())
1408 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
1409 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObject != NewOuterObject->StructWithInnerObjects.InnerObject)
1412 Вызывает SECTION("Struct member with default subobject from type initialized from CDO")
1414 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1416 Вызывает REQUIRE(OuterObject->StructWithInnerObjects.InnerObjectFromType != nullptr)
1417 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObjectFromType->IsInOuter(OuterObject))
1419 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObjectFromType->TestValue == 100)
1421 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObjectFromType->HasAllFlags(RF_DefaultSubObject))
1422 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObjectFromType->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1424 Вызывает CHECK_FALSE(OuterObject->StructWithInnerObjects.InnerObjectFromType->IsTemplate())
1425 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObjectFromType->IsDefaultSubobject())
1426 Вызывает CHECK_FALSE(OuterObject->StructWithInnerObjects.InnerObjectFromType->IsTemplateForSubobjects())
1428 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1429 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObjectFromType != NewOuterObject->StructWithInnerObjects.InnerObjectFromType)
1432 Вызывает SECTION("Struct member with default subobject from type initialized from template")
1434 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
1435 Записывает в Template->StructWithInnerObjects.InnerObjectFromType->TestValue значение 200
1437 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
1439 Вызывает REQUIRE(OuterObject->StructWithInnerObjects.InnerObjectFromType != nullptr)
1440 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObjectFromType->IsInOuter(OuterObject))
1442 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObjectFromType->TestValue == 200)
1444 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObjectFromType->HasAllFlags(RF_DefaultSubObject))
1445 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObjectFromType->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1447 Вызывает CHECK_FALSE(OuterObject->StructWithInnerObjects.InnerObjectFromType->IsTemplate())
1448 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObjectFromType->IsDefaultSubobject())
1449 Вызывает CHECK_FALSE(OuterObject->StructWithInnerObjects.InnerObjectFromType->IsTemplateForSubobjects())
1451 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
1452 Вызывает CHECK(OuterObject->StructWithInnerObjects.InnerObjectFromType != NewOuterObject->StructWithInnerObjects.InnerObjectFromType)
1455 Вызывает SECTION("Struct member with default subobject array initialized from CDO")
1457 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1459 Вызывает CHECK_FALSE(OuterObject->StructWithInnerObjects.InnerObjectArray.IsEmpty())
1460 Перебор — for (USubobjectInstancingTestObject* InnerObject : OuterObject->StructWithInnerObjects.InnerObjectArray)
1462   Вызывает REQUIRE(InnerObject != nullptr)
1463   Вызывает CHECK(InnerObject->IsInOuter(OuterObject))
1465   Вызывает CHECK(InnerObject->TestValue == 100)
1467   Вызывает CHECK(InnerObject->HasAllFlags(RF_DefaultSubObject))
1468   Вызывает CHECK(InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1470   Вызывает CHECK_FALSE(InnerObject->IsTemplate())
1471   Вызывает CHECK(InnerObject->IsDefaultSubobject())
1472   Вызывает CHECK_FALSE(InnerObject->IsTemplateForSubobjects())
1476 Вызывает SECTION("Struct member with default subobject array initialized from template")
1478 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
1479 Перебор — for (USubobjectInstancingTestObject* InnerObject : Template->StructWithInnerObjects.InnerObjectArray)
1481   Записывает в InnerObject->TestValue значение 200
1484 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
1486 Вызывает CHECK_FALSE(OuterObject->StructWithInnerObjects.InnerObjectArray.IsEmpty())
1487 Перебор — for (USubobjectInstancingTestObject* InnerObject : OuterObject->StructWithInnerObjects.InnerObjectArray)
1489   Вызывает REQUIRE(InnerObject != nullptr)
1490   Вызывает CHECK(InnerObject->IsInOuter(OuterObject))
1492   Вызывает CHECK(InnerObject->TestValue == 200)
1494   Вызывает CHECK(InnerObject->HasAllFlags(RF_DefaultSubObject))
1495   Вызывает CHECK(InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1497   Вызывает CHECK_FALSE(InnerObject->IsTemplate())
1498   Вызывает CHECK(InnerObject->IsDefaultSubobject())
1499   Вызывает CHECK_FALSE(InnerObject->IsTemplateForSubobjects())
```

<a id="sym-1265571"></a>

## UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_Optional

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 1504 · function

```
void UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_Optional(UClass * InstancingTestClass)
```

AST с фрагментами · строки 1504–1741

```
1506 Вызывает SECTION("Optional default subobject initialized from CDO")
1508 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1510 Вызывает CHECK(OuterObject->OptionalInnerObject.IsSet())
1512 Объявляет — USubobjectInstancingTestObject* InnerObject = OuterObject->OptionalInnerObject.GetValue();
1513 Вызывает REQUIRE(InnerObject != nullptr)
1514 Вызывает CHECK(InnerObject->IsInOuter(OuterObject))
1516 Вызывает CHECK(InnerObject->TestValue == 100)
1518 Вызывает CHECK(InnerObject->HasAllFlags(RF_DefaultSubObject))
1519 Вызывает CHECK(InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1521 Вызывает CHECK_FALSE(InnerObject->IsTemplate())
1522 Вызывает CHECK(InnerObject->IsDefaultSubobject())
1523 Вызывает CHECK_FALSE(InnerObject->IsTemplateForSubobjects())
1525 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1526 Вызывает CHECK(InnerObject != NewOuterObject->OptionalInnerObject.GetValue())
1529 Вызывает SECTION("Optional default subobject initialized from template")
1531 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
1532 Записывает в Template->OptionalInnerObject.GetValue()->TestValue значение 200
1534 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
1536 Вызывает CHECK(OuterObject->OptionalInnerObject.IsSet())
1538 Объявляет — USubobjectInstancingTestObject* InnerObject = OuterObject->OptionalInnerObject.GetValue();
1539 Вызывает REQUIRE(InnerObject != nullptr)
1540 Вызывает CHECK(InnerObject->IsInOuter(OuterObject))
1542 Вызывает CHECK(InnerObject->TestValue == 200)
1544 Вызывает CHECK(InnerObject->HasAllFlags(RF_DefaultSubObject))
1545 Вызывает CHECK(InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1547 Вызывает CHECK_FALSE(InnerObject->IsTemplate())
1548 Вызывает CHECK(InnerObject->IsDefaultSubobject())
1549 Вызывает CHECK_FALSE(InnerObject->IsTemplateForSubobjects())
1551 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1552 Вызывает CHECK(InnerObject != NewOuterObject->OptionalInnerObject.GetValue())
1555 Вызывает SECTION("Optional default subobject from type initialized from CDO")
1557 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1559 Вызывает CHECK(OuterObject->OptionalInnerObjectFromType.IsSet())
1561 Объявляет — USubobjectInstancingTestObject* InnerObject = OuterObject->OptionalInnerObjectFromType.GetValue();
1562 Вызывает REQUIRE(InnerObject != nullptr)
1563 Вызывает CHECK(InnerObject->IsInOuter(OuterObject))
1565 Вызывает CHECK(InnerObject->TestValue == 100)
1567 Вызывает CHECK(InnerObject->HasAllFlags(RF_DefaultSubObject))
1568 Вызывает CHECK(InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1570 Вызывает CHECK_FALSE(InnerObject->IsTemplate())
1571 Вызывает CHECK(InnerObject->IsDefaultSubobject())
1572 Вызывает CHECK_FALSE(InnerObject->IsTemplateForSubobjects())
1574 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1575 Вызывает CHECK(InnerObject != NewOuterObject->OptionalInnerObjectFromType.GetValue())
1578 Вызывает SECTION("Optional default subobject from type initialized from template")
1580 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
1581 Записывает в Template->OptionalInnerObjectFromType.GetValue()->TestValue значение 200
1583 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
1585 Вызывает CHECK(OuterObject->OptionalInnerObjectFromType.IsSet())
1587 Объявляет — USubobjectInstancingTestObject* InnerObject = OuterObject->OptionalInnerObjectFromType.GetValue();
1588 Вызывает REQUIRE(InnerObject != nullptr)
1589 Вызывает CHECK(InnerObject->IsInOuter(OuterObject))
1591 Вызывает CHECK(InnerObject->TestValue == 200)
1593 Вызывает CHECK(InnerObject->HasAllFlags(RF_DefaultSubObject))
1594 Вызывает CHECK(InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1596 Вызывает CHECK_FALSE(InnerObject->IsTemplate())
1597 Вызывает CHECK(InnerObject->IsDefaultSubobject())
1598 Вызывает CHECK_FALSE(InnerObject->IsTemplateForSubobjects())
1600 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1601 Вызывает CHECK(InnerObject != NewOuterObject->OptionalInnerObjectFromType.GetValue())
1604 Вызывает SECTION("Optional default subobject array initialized from CDO")
1606 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1608 Вызывает CHECK(OuterObject->OptionalInnerObjectArray.IsSet())
1610 Вызывает CHECK_FALSE(OuterObject->OptionalInnerObjectArray->IsEmpty())
1611 Перебор — for (USubobjectInstancingTestObject* InnerObject : OuterObject->OptionalInnerObjectArray.GetValue())
1613   Вызывает REQUIRE(InnerObject != nullptr)
1614   Вызывает CHECK(InnerObject->IsInOuter(OuterObject))
1616   Вызывает CHECK(InnerObject->TestValue == 100)
1618   Вызывает CHECK(InnerObject->HasAllFlags(RF_DefaultSubObject))
1619   Вызывает CHECK(InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1621   Вызывает CHECK_FALSE(InnerObject->IsTemplate())
1622   Вызывает CHECK(InnerObject->IsDefaultSubobject())
1623   Вызывает CHECK_FALSE(InnerObject->IsTemplateForSubobjects())
1627 Вызывает SECTION("Optional default subobject array initialized from template")
1629 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
1630 Перебор — for (USubobjectInstancingTestObject* InnerObject : Template->OptionalInnerObjectArray.GetValue())
1632   Записывает в InnerObject->TestValue значение 200
1635 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
1637 Вызывает CHECK(OuterObject->OptionalInnerObjectArray.IsSet())
1639 Вызывает CHECK_FALSE(OuterObject->OptionalInnerObjectArray->IsEmpty())
1640 Перебор — for (USubobjectInstancingTestObject* InnerObject : OuterObject->OptionalInnerObjectArray.GetValue())
1642   Вызывает REQUIRE(InnerObject != nullptr)
1643   Вызывает CHECK(InnerObject->IsInOuter(OuterObject))
1645   Вызывает CHECK(InnerObject->TestValue == 200)
1647   Вызывает CHECK(InnerObject->HasAllFlags(RF_DefaultSubObject))
1648   Вызывает CHECK(InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1650   Вызывает CHECK_FALSE(InnerObject->IsTemplate())
1651   Вызывает CHECK(InnerObject->IsDefaultSubobject())
1652   Вызывает CHECK_FALSE(InnerObject->IsTemplateForSubobjects())
1656 Вызывает SECTION("Unset optional default subobject initialized from CDO")
1658 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1660 Вызывает CHECK_FALSE(OuterObject->OptionalNullableInnerObjectUnset.IsSet())
1661 Вызывает CHECK(OuterObject->OptionalNullableInnerObjectUnset.GetPtrOrNull() == nullptr)
1664 Вызывает SECTION("Unset optional default subobject initialized from template")
1666 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
1668 Вызывает CHECK_FALSE(Template->OptionalNullableInnerObjectUnset.IsSet())
1670 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
1672 Вызывает CHECK_FALSE(OuterObject->OptionalNullableInnerObjectUnset.IsSet())
1674 Записывает в Template->OptionalNullableInnerObjectUnset значение nullptr
1676 Вызывает CHECK(Template->OptionalNullableInnerObjectUnset.IsSet())
1677 Вызывает CHECK(Template->OptionalNullableInnerObjectUnset.GetValue().Get() == nullptr)
1679 Записывает в OuterObject значение NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template)
1681 Вызывает CHECK(OuterObject->OptionalNullableInnerObjectUnset.IsSet())
1682 Вызывает CHECK(OuterObject->OptionalNullableInnerObjectUnset.GetValue().Get() == nullptr)
1685 Вызывает SECTION("Optional transient default subobject initialized from CDO")
1687 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1691 Вызывает CHECK(OuterObject->OptionalTransientInnerObject.IsSet())
1693 Объявляет — USubobjectInstancingTestObject* InnerObject = OuterObject->OptionalTransientInnerObject.GetValue();
1694 Вызывает REQUIRE(InnerObject != nullptr)
1695 Вызывает CHECK(InnerObject->IsInOuter(OuterObject))
1697 Вызывает CHECK(InnerObject->TestValue == 100)
1699 Вызывает CHECK(InnerObject->HasAllFlags(RF_DefaultSubObject))
1700 Вызывает CHECK(InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1702 Вызывает CHECK_FALSE(InnerObject->HasAllFlags(RF_Transient))
1704 Вызывает CHECK_FALSE(InnerObject->IsTemplate())
1705 Вызывает CHECK(InnerObject->IsDefaultSubobject())
1706 Вызывает CHECK_FALSE(InnerObject->IsTemplateForSubobjects())
1708 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1709 Вызывает CHECK(InnerObject != NewOuterObject->OptionalTransientInnerObject.GetValue())
1712 Вызывает SECTION("Optional transient default subobject initialized from template")
1714 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
1715 Записывает в Template->OptionalTransientInnerObject.GetValue()->TestValue значение 200
1717 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
1722 Вызывает CHECK(OuterObject->OptionalTransientInnerObject.IsSet())
1724 Объявляет — USubobjectInstancingTestObject* InnerObject = OuterObject->OptionalTransientInnerObject.GetValue();
1725 Вызывает REQUIRE(InnerObject != nullptr)
1726 Вызывает CHECK(InnerObject->IsInOuter(OuterObject))
1728 Вызывает CHECK(InnerObject->TestValue == 200)
1730 Вызывает CHECK(InnerObject->HasAllFlags(RF_DefaultSubObject))
1731 Вызывает CHECK(InnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1732 Вызывает CHECK_FALSE(InnerObject->HasAllFlags(RF_Transient))
1734 Вызывает CHECK_FALSE(InnerObject->IsTemplate())
1735 Вызывает CHECK(InnerObject->IsDefaultSubobject())
1736 Вызывает CHECK_FALSE(InnerObject->IsTemplateForSubobjects())
1738 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1739 Вызывает CHECK(InnerObject != NewOuterObject->OptionalTransientInnerObject.GetValue())
```

<a id="sym-1265572"></a>

## UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_Nested

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 1743 · function

```
void UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_Nested(UClass * InstancingTestClass)
```

AST с фрагментами · строки 1743–2035

```
1745 Вызывает SECTION("Nested default subobject initialized from CDO")
1747 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1749 Вызывает REQUIRE(OuterObject->InnerObjectWithDirectlyNestedObject->InnerObject != nullptr)
1750 Вызывает CHECK(OuterObject->InnerObjectWithDirectlyNestedObject->InnerObject->IsInOuter(OuterObject->InnerObjectWithDirectlyNestedObject))
1752 Вызывает CHECK(OuterObject->InnerObjectWithDirectlyNestedObject->InnerObject->TestValue == 100)
1754 Вызывает CHECK(OuterObject->InnerObjectWithDirectlyNestedObject->InnerObject->HasAllFlags(RF_DefaultSubObject))
1755 Вызывает CHECK(OuterObject->InnerObjectWithDirectlyNestedObject->InnerObject->HasAllFlags(OuterObject->InnerObjectWithDirectlyNestedObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1757 Вызывает CHECK_FALSE(OuterObject->InnerObjectWithDirectlyNestedObject->InnerObject->IsTemplate())
1758 Вызывает CHECK(OuterObject->InnerObjectWithDirectlyNestedObject->InnerObject->IsDefaultSubobject())
1759 Вызывает CHECK_FALSE(OuterObject->InnerObjectWithDirectlyNestedObject->InnerObject->IsTemplateForSubobjects())
1761 Вызывает CHECK(OuterObject->InnerObjectWithDirectlyNestedObject->SelfRef == OuterObject->InnerObjectWithDirectlyNestedObject)
1762 Если (InstancingTestClass->IsNative())
1764   Вызывает CHECK(OuterObject->InnerObjectWithDirectlyNestedObject->OwnerObject == OuterObject)
1766 Иначе
1770   Вызывает CHECK(OuterObject->InnerObjectWithDirectlyNestedObject->OwnerObject == InstancingTestClass->GetDefaultObject())
1773 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1774 Вызывает CHECK(OuterObject->InnerObjectWithDirectlyNestedObject->InnerObject != NewOuterObject->InnerObjectWithDirectlyNestedObject->InnerObject)
1777 Вызывает SECTION("Nested default subobject initialized from template")
1779 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
1780 Записывает в Template->InnerObjectWithDirectlyNestedObject->InnerObject->TestValue значение 200
1782 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
1784 Вызывает REQUIRE(OuterObject->InnerObjectWithDirectlyNestedObject->InnerObject != nullptr)
1785 Вызывает CHECK(OuterObject->InnerObjectWithDirectlyNestedObject->InnerObject->IsInOuter(OuterObject->InnerObjectWithDirectlyNestedObject))
1787 Вызывает CHECK(OuterObject->InnerObjectWithDirectlyNestedObject->InnerObject->TestValue == 200)
1789 Вызывает CHECK(OuterObject->InnerObjectWithDirectlyNestedObject->InnerObject->HasAllFlags(RF_DefaultSubObject))
1790 Вызывает CHECK(OuterObject->InnerObjectWithDirectlyNestedObject->InnerObject->HasAllFlags(OuterObject->InnerObjectWithDirectlyNestedObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1792 Вызывает CHECK_FALSE(OuterObject->InnerObjectWithDirectlyNestedObject->InnerObject->IsTemplate())
1793 Вызывает CHECK(OuterObject->InnerObjectWithDirectlyNestedObject->InnerObject->IsDefaultSubobject())
1794 Вызывает CHECK_FALSE(OuterObject->InnerObjectWithDirectlyNestedObject->InnerObject->IsTemplateForSubobjects())
1796 Вызывает CHECK(OuterObject->InnerObjectWithDirectlyNestedObject->SelfRef == OuterObject->InnerObjectWithDirectlyNestedObject)
1801 Вызывает CHECK(OuterObject->InnerObjectWithDirectlyNestedObject->OwnerObject == (InstancingTestClass->IsNative() ? Template : InstancingTestClass->GetDefaultObject()))
1803 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
1804 Вызывает CHECK(OuterObject->InnerObjectWithDirectlyNestedObject->InnerObject != NewOuterObject->InnerObjectWithDirectlyNestedObject->InnerObject)
1807 Вызывает SECTION("Deeply-nested default subobject initialized from CDO")
1809 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1811 Вызывает REQUIRE(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject != nullptr)
1812 Вызывает CHECK(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject->IsInOuter(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject))
1814 Вызывает CHECK(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject->TestValue == 100)
1816 Вызывает CHECK(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject->HasAllFlags(RF_DefaultSubObject))
1817 Вызывает CHECK(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject->HasAllFlags(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1819 Вызывает CHECK_FALSE(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject->IsTemplate())
1820 Вызывает CHECK(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject->IsDefaultSubobject())
1821 Вызывает CHECK_FALSE(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject->IsTemplateForSubobjects())
1823 Если (InstancingTestClass->IsNative())
1825   Вызывает CHECK(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->SelfRef == OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject)
1826   Вызывает CHECK(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->OwnerObject == OuterObject->InnerObjectWithIndirectlyNestedObject)
1828 Иначе
1833   Объявляет — USubobjectInstancingTestOuterObject* CDO = CastChecked<USubobjectInstancingTestOuterObject>(InstancingTestClass->GetDefaultObject());
1834   Вызывает CHECK(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->SelfRef == CDO->InnerObjectWithIndirectlyNestedObject->InnerObject->SelfRef)
1835   Вызывает CHECK(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->OwnerObject == CDO->InnerObjectWithIndirectlyNestedObject)
1838 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1839 Вызывает CHECK(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject != NewOuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject)
1842 Вызывает SECTION("Deeply-nested default subobject initialized from template")
1844 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
1845 Записывает в Template->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject->TestValue значение 200
1847 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
1849 Вызывает REQUIRE(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject != nullptr)
1850 Вызывает CHECK(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject->IsInOuter(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject))
1852 Вызывает CHECK(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject->TestValue == 200)
1854 Вызывает CHECK(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject->HasAllFlags(RF_DefaultSubObject))
1855 Вызывает CHECK(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject->HasAllFlags(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->GetMaskedFlags(RF_PropagateToSubObjects)))
1857 Вызывает CHECK_FALSE(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject->IsTemplate())
1858 Вызывает CHECK(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject->IsDefaultSubobject())
1859 Вызывает CHECK_FALSE(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject->IsTemplateForSubobjects())
1861 Если (InstancingTestClass->IsNative())
1863   Вызывает CHECK(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->SelfRef == OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject)
1868   Вызывает CHECK(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->OwnerObject == Template->InnerObjectWithIndirectlyNestedObject)
1870 Иначе
1876   Объявляет — USubobjectInstancingTestOuterObject* CDO = CastChecked<USubobjectInstancingTestOuterObject>(InstancingTestClass->GetDefaultObject());
1877   Вызывает CHECK(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->SelfRef == Template->InnerObjectWithIndirectlyNestedObject->InnerObject->SelfRef)
1878   Вызывает CHECK(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->OwnerObject == CDO->InnerObjectWithIndirectlyNestedObject)
1881 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
1882 Вызывает CHECK(OuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject != NewOuterObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject)
1885 Вызывает SECTION("Nested instanced subobject preserves transient flag")
1887 Если (InstancingTestClass->IsNative())
1891 Иначе
1893   Объявляет — FObjectProperty* NonNativeDirectlyNestedInnerObjectProperty = CastFieldChecked<FObjectProperty>(InstancingTestClass->FindPropertyByName(NonNativeDirectlyNestedInnerObjectPropertyName));
1895   Объявляет — USubobjectInstancingTestOuterObject* CDO = Cast<USubobjectInstancingTestOuterObject>(InstancingTestClass->GetDefaultObject());
1896   Вызывает REQUIRE(CDO != nullptr)
1899   Объявляет — USubobjectInstancingTestDirectlyNestedObject* NonNativeDirectlyNestedInnerObjectTemplate = CastChecked<USubobjectInstancingTestDirectlyNestedObject>(NonNativeDirectlyNestedInnerObjectProperty->GetObjectPropertyValue_InContainer(CDO));
1901   Вызывает REQUIRE(NonNativeDirectlyNestedInnerObjectTemplate != nullptr)
1902   Вызывает CHECK(NonNativeDirectlyNestedInnerObjectTemplate->IsTemplate())
1903   Вызывает CHECK(NonNativeDirectlyNestedInnerObjectTemplate->IsDefaultSubobject())
1904   Вызывает CHECK(NonNativeDirectlyNestedInnerObjectTemplate->IsTemplateForSubobjects())
1907   Вызывает CHECK(NonNativeDirectlyNestedInnerObjectTemplate->EditTimeInnerObject == nullptr)
1910   Записывает в NonNativeDirectlyNestedInnerObjectTemplate->EditTimeInnerObject значение NewObject<USubobjectInstancingTestObject>(NonNativeDirectlyNestedInnerObjectTemplate, TEXT("EditTimeInnerObject"), NonNativeDirectlyNestedInnerObjectTemplate->GetMaskedFlags(RF_PropagateToSubObjects) | RF_Transient)
1912   Вызывает REQUIRE(NonNativeDirectlyNestedInnerObjectTemplate->EditTimeInnerObject != nullptr)
1913   Вызывает CHECK(NonNativeDirectlyNestedInnerObjectTemplate->EditTimeInnerObject->IsTemplate())
1914   Вызывает CHECK_FALSE(NonNativeDirectlyNestedInnerObjectTemplate->EditTimeInnerObject->IsDefaultSubobject())
1915   Вызывает CHECK(NonNativeDirectlyNestedInnerObjectTemplate->EditTimeInnerObject->IsTemplateForSubobjects())
1917   Вызывает CHECK(NonNativeDirectlyNestedInnerObjectTemplate->EditTimeInnerObject->HasAllFlags(RF_Transient))
1920   Объявляет — USubobjectInstancingTestOuterObject* OuterInstance = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
1921   Вызывает REQUIRE(OuterInstance != nullptr)
1923   Объявляет — USubobjectInstancingTestDirectlyNestedObject* NonNativeDirectlyNestedInnerObject = CastChecked<USubobjectInstancingTestDirectlyNestedObject>(NonNativeDirectlyNestedInnerObjectProperty->GetObjectPropertyValue_InContainer(OuterInstance));
1925   Вызывает REQUIRE(NonNativeDirectlyNestedInnerObject != nullptr)
1926   Вызывает CHECK(NonNativeDirectlyNestedInnerObject != NonNativeDirectlyNestedInnerObjectTemplate)
1927   Вызывает CHECK(NonNativeDirectlyNestedInnerObject->IsInOuter(OuterInstance))
1930   Вызывает REQUIRE(NonNativeDirectlyNestedInnerObject->EditTimeInnerObject != nullptr)
1931   Вызывает CHECK(NonNativeDirectlyNestedInnerObject->EditTimeInnerObject != NonNativeDirectlyNestedInnerObjectTemplate->EditTimeInnerObject)
1932   Вызывает CHECK(NonNativeDirectlyNestedInnerObject->EditTimeInnerObject->IsInOuter(NonNativeDirectlyNestedInnerObject))
1934   Вызывает CHECK(NonNativeDirectlyNestedInnerObject->EditTimeInnerObject->HasAllFlags(RF_Transient))
1938 Вызывает SECTION("Default subobject with nested dynamically-instanced subobject")
1940 Если (InstancingTestClass->IsNative())
1944 Иначе
1948   Объявляет — UClass* TestClass = FSubobjectInstancingTestUtils::CreateDynamicallyInstancedTestClass(USubobjectInstancingTestDirectlyNestedObject::StaticClass());
1951   Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
1954   Объявляет — FObjectProperty* ObjectProperty = CastFieldChecked<FObjectProperty>(InstancingTestClass->FindPropertyByName(NonNativeEditTimeInnerObjectPropertyName));
1955   Объявляет — USubobjectInstancingTestDirectlyNestedObject* NonNativeEditTimeInnerObjectDefaultValue = NewObject<USubobjectInstancingTestDirectlyNestedObject>(Template, TestClass, TEXT("NonNativeEditTimeInnerObject"), Template->GetMaskedFlags(RF_PropagateToSubObjects));
1956   Вызывает ObjectProperty->SetObjectPropertyValue_InContainer(Template, NonNativeEditTimeInnerObjectDefaultValue)
1959   Записывает в NonNativeEditTimeInnerObjectDefaultValue->TestValue значение 200
1960   Вызывает CastFieldChecked<FObjectProperty>(TestClass->FindPropertyByName(Private::NonNativeOuterObjectPropertyName))->SetObjectPropertyValue_InContainer(NonNativeEditTimeInnerObjectDefaultValue, Template)
1961   Вызывает CastFieldChecked<FObjectProperty>(TestClass->FindPropertyByName(Private::NonNativeSelfReferencePropertyName))->SetObjectPropertyValue_InContainer(NonNativeEditTimeInnerObjectDefaultValue, NonNativeEditTimeInnerObjectDefaultValue)
1964   Объявляет — USubobjectInstancingTestObject* NestedNonNativeInnerObjectDefaultValue = CastChecked<USubobjectInstancingTestObject>(CastFieldChecked<FObjectProperty>(TestClass->FindPropertyByName(Private::NonNativeInnerObjectPropertyName))->GetObjectPropertyValue_InContainer(NonNativeEditTimeInnerObjectDefaultValue));
1965   Записывает в NestedNonNativeInnerObjectDefaultValue->TestValue значение 200
1968   Объявляет — USubobjectInstancingTestObject* NestedNonNativeTransientInnerObjectDefaultValue = CastChecked<USubobjectInstancingTestObject>(CastFieldChecked<FObjectProperty>(TestClass->FindPropertyByName(Private::NonNativeTransientInnerObjectPropertyName))->GetObjectPropertyValue_InContainer(NonNativeEditTimeInnerObjectDefaultValue));
1969   Записывает в NestedNonNativeTransientInnerObjectDefaultValue->TestValue значение 200
1972   Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
1973   Объявляет — USubobjectInstancingTestDirectlyNestedObject* NonNativeEditTimeInnerObject = CastChecked<USubobjectInstancingTestDirectlyNestedObject>(ObjectProperty->GetObjectPropertyValue_InContainer(OuterObject));
1975   Вызывает REQUIRE(NonNativeEditTimeInnerObject != nullptr)
1976   Вызывает CHECK(NonNativeEditTimeInnerObject->TestValue == 200)
1977   Вызывает CHECK(NonNativeEditTimeInnerObject->IsInOuter(OuterObject))
1980   Объявляет — UObject* NonNativeEditTimeInnerObject_NonNativeInnerObject = CastFieldChecked<FObjectProperty>(TestClass->FindPropertyByName(Private::NonNativeInnerObjectPropertyName))->GetObjectPropertyValue_InContainer(NonNativeEditTimeInnerObject);
1982   Вызывает REQUIRE(NonNativeEditTimeInnerObject_NonNativeInnerObject != nullptr)
1983   Вызывает CHECK(NonNativeEditTimeInnerObject_NonNativeInnerObject->IsInOuter(NonNativeEditTimeInnerObject))
1985   Объявляет — USubobjectInstancingTestObject* NestedNonNativeInnerObjectValue = Cast<USubobjectInstancingTestObject>(NonNativeEditTimeInnerObject_NonNativeInnerObject);
1987   Вызывает REQUIRE(NestedNonNativeInnerObjectValue != nullptr)
1989   Вызывает CHECK(NestedNonNativeInnerObjectValue != NestedNonNativeInnerObjectDefaultValue)
1990   Вызывает CHECK(NestedNonNativeInnerObjectValue->IsInOuter(NonNativeEditTimeInnerObject))
1991   Вызывает CHECK(NestedNonNativeInnerObjectValue->TestValue == NestedNonNativeInnerObjectDefaultValue->TestValue)
1997   Объявляет — UObject* NonNativeEditTimeInnerObject_NonNativeTransientInnerObject = CastFieldChecked<FObjectProperty>(TestClass->FindPropertyByName(Private::NonNativeTransientInnerObjectPropertyName))->GetObjectPropertyValue_InContainer(NonNativeEditTimeInnerObject);
1999   Вызывает REQUIRE(NonNativeEditTimeInnerObject_NonNativeTransientInnerObject != nullptr)
2000   Вызывает CHECK(NonNativeEditTimeInnerObject_NonNativeTransientInnerObject->IsInOuter(NonNativeEditTimeInnerObject))
2002   Объявляет — USubobjectInstancingTestObject* NestedNonNativeTransientInnerObjectValue = Cast<USubobjectInstancingTestObject>(NonNativeEditTimeInnerObject_NonNativeTransientInnerObject);
2004   Вызывает REQUIRE(NestedNonNativeTransientInnerObjectValue != nullptr)
2006   Вызывает CHECK(NestedNonNativeTransientInnerObjectValue != NestedNonNativeTransientInnerObjectDefaultValue)
2007   Вызывает CHECK(NestedNonNativeTransientInnerObjectValue->IsInOuter(NonNativeEditTimeInnerObject))
2008   Вызывает CHECK(NestedNonNativeTransientInnerObjectValue->TestValue == NestedNonNativeTransientInnerObjectDefaultValue->TestValue)
2013   Объявляет — UObject* NonNativeEditTimeInnerObject_NonNativeOuterObject = CastFieldChecked<FObjectProperty>(TestClass->FindPropertyByName(Private::NonNativeOuterObjectPropertyName))->GetObjectPropertyValue_InContainer(NonNativeEditTimeInnerObject);
2015   Вызывает CHECK(NonNativeEditTimeInnerObject_NonNativeOuterObject == OuterObject)
2019   Объявляет — UObject* NonNativeEditTimeInnerObject_NonNativeSelfReference = CastFieldChecked<FObjectProperty>(TestClass->FindPropertyByName(Private::NonNativeSelfReferencePropertyName))->GetObjectPropertyValue_InContainer(NonNativeEditTimeInnerObject);
2021   Вызывает CHECK(NonNativeEditTimeInnerObject_NonNativeSelfReference == NonNativeEditTimeInnerObject)
2024   Вызывает CHECK_FALSE(NonNativeEditTimeInnerObject->HasAllFlags(RF_DefaultSubObject))
2025   Вызывает CHECK(NonNativeEditTimeInnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
2027   Вызывает CHECK_FALSE(NonNativeEditTimeInnerObject->IsTemplate())
2028   Вызывает CHECK_FALSE(NonNativeEditTimeInnerObject->IsDefaultSubobject())
2029   Вызывает CHECK_FALSE(NonNativeEditTimeInnerObject->IsTemplateForSubobjects())
2031   Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
2032   Вызывает CHECK(NonNativeEditTimeInnerObject != ObjectProperty->GetObjectPropertyValue_InContainer(NewOuterObject))
```

<a id="sym-1265573"></a>

## UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_SelfReferencing

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 2037 · function

```
void UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_SelfReferencing(UClass * InstancingTestClass)
```

AST с фрагментами · строки 2037–2127

```
2039 Вызывает SECTION("Reference to native self property initialized from CDO")
2041 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2043 Вызывает CHECK(OuterObject->SelfRef == OuterObject)
2046 Вызывает SECTION("Reference to native self property initialized from template")
2048 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
2049 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
2053 Вызывает CHECK(OuterObject->SelfRef == Template)
2056 Вызывает SECTION("Reference to non-native self property initialized from CDO")
2058 Если (InstancingTestClass->IsNative())
2062 Иначе
2064   Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2065   Объявляет — FObjectProperty* ObjectProperty = CastFieldChecked<FObjectProperty>(InstancingTestClass->FindPropertyByName(NonNativeSelfReferencePropertyName));
2066   Объявляет — UObject* NonNativeSelfRef = ObjectProperty->GetObjectPropertyValue_InContainer(OuterObject);
2073   Если (InstancingTestClass->ShouldUseDynamicSubobjectInstancing() || ObjectProperty->HasAnyPropertyFlags(CPF_AllowSelfReference))
2076     Вызывает CHECK(NonNativeSelfRef == OuterObject)
2078   Иначе
2081     Вызывает CHECK(NonNativeSelfRef == InstancingTestClass->GetDefaultObject())
2086 Вызывает SECTION("Reference to non-native self property initialized from template")
2088 Если (InstancingTestClass->IsNative())
2092 Иначе
2094   Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
2095   Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
2096   Объявляет — FObjectProperty* ObjectProperty = CastFieldChecked<FObjectProperty>(InstancingTestClass->FindPropertyByName(Private::NonNativeSelfReferencePropertyName));
2097   Объявляет — UObject* NonNativeSelfRef = ObjectProperty->GetObjectPropertyValue_InContainer(OuterObject);
2100   Если (InstancingTestClass->ShouldUseDynamicSubobjectInstancing() || ObjectProperty->HasAnyPropertyFlags(CPF_AllowSelfReference))
2103     Вызывает CHECK(NonNativeSelfRef == OuterObject)
2105   Иначе
2108     Вызывает CHECK(NonNativeSelfRef == Template)
2113 Вызывает SECTION("Reference to inner object initialized from CDO")
2115 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2117 Вызывает CHECK(OuterObject->InternalObject == OuterObject->InnerObject)
2120 Вызывает SECTION("Reference to inner object initialized from template")
2122 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
2123 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
2125 Вызывает CHECK(OuterObject->InternalObject == OuterObject->InnerObject)
```

<a id="sym-1265574"></a>

## UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_Deferred

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 2129 · function

```
void UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_Deferred(UClass * InstancingTestClass)
```

AST с фрагментами · строки 2129–2727

```
2131 Вызывает SECTION("Simulate native property instanced at edit time on non-native CDO")
2133 Если (InstancingTestClass->IsNative())
2137 Иначе
2139   Объявляет — USubobjectInstancingTestOuterObject* CDO = Cast<USubobjectInstancingTestOuterObject>(InstancingTestClass->GetDefaultObject());
2142   Вызывает CHECK(CDO->EditTimeInnerObject == nullptr)
2145   Записывает в CDO->EditTimeInnerObject значение NewObject<USubobjectInstancingTestObject>(CDO, GET_MEMBER_NAME_CHECKED(USubobjectInstancingTestOuterObject, EditTimeInnerObject), CDO->GetMaskedFlags(RF_PropagateToSubObjects))
2146   Записывает в CDO->EditTimeInnerObject->TestValue значение 200
2148   Вызывает CHECK(CDO->EditTimeInnerObject->IsTemplate())
2151   Вызывает CHECK(CDO->EditTimeInnerObject->IsDefaultSubobject())
2152   Вызывает CHECK(CDO->EditTimeInnerObject->IsTemplateForSubobjects())
2154   Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2159   Вызывает CHECK(OuterObject->EditTimeInnerObject == nullptr)
2162   Вызывает CDO->EditTimeInnerObject->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
2163   Записывает в CDO->EditTimeInnerObject значение nullptr
2167 Вызывает SECTION("Simulate native property instanced at edit time on non-native template")
2169 Если (InstancingTestClass->IsNative())
2173 Иначе
2175   Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
2176   Вызывает CHECK(Template->EditTimeInnerObject == nullptr)
2179   Записывает в Template->EditTimeInnerObject значение NewObject<USubobjectInstancingTestObject>(Template, GET_MEMBER_NAME_CHECKED(USubobjectInstancingTestOuterObject, EditTimeInnerObject), Template->GetMaskedFlags(RF_PropagateToSubObjects))
2180   Записывает в Template->EditTimeInnerObject->TestValue значение 200
2182   Вызывает CHECK(Template->EditTimeInnerObject->IsTemplate())
2183   Вызывает CHECK_FALSE(Template->EditTimeInnerObject->IsDefaultSubobject())
2185   Вызывает CHECK_FALSE(Template->EditTimeInnerObject->IsTemplateForSubobjects())
2187   Вызывает CHECK(Template->EditTimeInnerObject->IsTemplateForSubobjects(RF_ArchetypeObject))
2189   Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
2191   Вызывает CHECK(OuterObject->EditTimeInnerObject != nullptr)
2192   Вызывает CHECK(OuterObject->EditTimeInnerObject->IsInOuter(OuterObject))
2194   Вызывает CHECK(OuterObject->EditTimeInnerObject->TestValue == 200)
2196   Вызывает CHECK_FALSE(OuterObject->EditTimeInnerObject->HasAllFlags(RF_DefaultSubObject))
2197   Вызывает CHECK(OuterObject->EditTimeInnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
2199   Вызывает CHECK_FALSE(OuterObject->EditTimeInnerObject->IsTemplate())
2200   Вызывает CHECK_FALSE(OuterObject->EditTimeInnerObject->IsDefaultSubobject())
2201   Вызывает CHECK_FALSE(OuterObject->EditTimeInnerObject->IsTemplateForSubobjects())
2205 Вызывает SECTION("Simulate native transient property instanced at edit time on non-native CDO")
2207 Если (InstancingTestClass->IsNative())
2211 Иначе
2213   Объявляет — USubobjectInstancingTestOuterObject* CDO = Cast<USubobjectInstancingTestOuterObject>(InstancingTestClass->GetDefaultObject());
2216   Вызывает CHECK(CDO->TransientEditTimeInnerObject == nullptr)
2219   Записывает в CDO->TransientEditTimeInnerObject значение NewObject<USubobjectInstancingTestObject>(CDO, GET_MEMBER_NAME_CHECKED(USubobjectInstancingTestOuterObject, TransientEditTimeInnerObject), CDO->GetMaskedFlags(RF_PropagateToSubObjects))
2220   Записывает в CDO->TransientEditTimeInnerObject->TestValue значение 200
2222   Вызывает CHECK(CDO->TransientEditTimeInnerObject->IsTemplate())
2223   Вызывает CHECK(CDO->TransientEditTimeInnerObject->IsDefaultSubobject())
2224   Вызывает CHECK(CDO->TransientEditTimeInnerObject->IsTemplateForSubobjects())
2226   Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2231   Вызывает CHECK(OuterObject->TransientEditTimeInnerObject == nullptr)
2234   Вызывает CDO->TransientEditTimeInnerObject->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
2235   Записывает в CDO->TransientEditTimeInnerObject значение nullptr
2239 Вызывает SECTION("Simulate native transient property instanced at edit time on non-native template")
2241 Если (InstancingTestClass->IsNative())
2245 Иначе
2247   Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
2248   Вызывает CHECK(Template->TransientEditTimeInnerObject == nullptr)
2251   Записывает в Template->TransientEditTimeInnerObject значение NewObject<USubobjectInstancingTestObject>(Template, GET_MEMBER_NAME_CHECKED(USubobjectInstancingTestOuterObject, TransientEditTimeInnerObject), Template->GetMaskedFlags(RF_PropagateToSubObjects))
2252   Записывает в Template->TransientEditTimeInnerObject->TestValue значение 200
2254   Вызывает CHECK(Template->TransientEditTimeInnerObject->IsTemplate())
2255   Вызывает CHECK_FALSE(Template->TransientEditTimeInnerObject->IsDefaultSubobject())
2257   Вызывает CHECK_FALSE(Template->TransientEditTimeInnerObject->IsTemplateForSubobjects())
2259   Вызывает CHECK(Template->TransientEditTimeInnerObject->IsTemplateForSubobjects(RF_ArchetypeObject))
2261   Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
2265   Вызывает CHECK(OuterObject->TransientEditTimeInnerObject == nullptr)
2269 Вызывает SECTION("Simulate native DuplicateTransient property instanced at edit time on non-native CDO")
2271 Если (InstancingTestClass->IsNative())
2275 Иначе
2277   Объявляет — USubobjectInstancingTestOuterObject* CDO = Cast<USubobjectInstancingTestOuterObject>(InstancingTestClass->GetDefaultObject());
2280   Вызывает CHECK(CDO->DuplicateTransientEditTimeInnerObject == nullptr)
2283   Записывает в CDO->DuplicateTransientEditTimeInnerObject значение NewObject<USubobjectInstancingTestObject>(CDO, GET_MEMBER_NAME_CHECKED(USubobjectInstancingTestOuterObject, DuplicateTransientEditTimeInnerObject), CDO->GetMaskedFlags(RF_PropagateToSubObjects))
2284   Записывает в CDO->DuplicateTransientEditTimeInnerObject->TestValue значение 200
2286   Вызывает CHECK(CDO->DuplicateTransientEditTimeInnerObject->IsTemplate())
2287   Вызывает CHECK(CDO->DuplicateTransientEditTimeInnerObject->IsDefaultSubobject())
2288   Вызывает CHECK(CDO->DuplicateTransientEditTimeInnerObject->IsTemplateForSubobjects())
2290   Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2295   Вызывает CHECK(OuterObject->DuplicateTransientEditTimeInnerObject == nullptr)
2298   Вызывает CDO->DuplicateTransientEditTimeInnerObject->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
2299   Записывает в CDO->DuplicateTransientEditTimeInnerObject значение nullptr
2303 Вызывает SECTION("Simulate native DuplicateTransient property instanced at edit time on non-native template")
2305 Если (InstancingTestClass->IsNative())
2309 Иначе
2311   Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
2312   Вызывает CHECK(Template->DuplicateTransientEditTimeInnerObject == nullptr)
2315   Записывает в Template->DuplicateTransientEditTimeInnerObject значение NewObject<USubobjectInstancingTestObject>(Template, GET_MEMBER_NAME_CHECKED(USubobjectInstancingTestOuterObject, DuplicateTransientEditTimeInnerObject), Template->GetMaskedFlags(RF_PropagateToSubObjects))
2316   Записывает в Template->DuplicateTransientEditTimeInnerObject->TestValue значение 200
2318   Вызывает CHECK(Template->DuplicateTransientEditTimeInnerObject->IsTemplate())
2319   Вызывает CHECK_FALSE(Template->DuplicateTransientEditTimeInnerObject->IsDefaultSubobject())
2320   Вызывает CHECK_FALSE(Template->DuplicateTransientEditTimeInnerObject->IsTemplateForSubobjects())
2321   Вызывает CHECK(Template->DuplicateTransientEditTimeInnerObject->IsTemplateForSubobjects(RF_ArchetypeObject))
2323   Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
2327   Вызывает CHECK(OuterObject->DuplicateTransientEditTimeInnerObject == nullptr)
2331 Вызывает SECTION("Simulate non-native property instanced at edit time on non-native CDO")
2333 Если (InstancingTestClass->IsNative())
2337 Иначе
2339   Объявляет — USubobjectInstancingTestOuterObject* CDO = Cast<USubobjectInstancingTestOuterObject>(InstancingTestClass->GetDefaultObject());
2341   Объявляет — FObjectProperty* ObjectProperty = CastFieldChecked<FObjectProperty>(InstancingTestClass->FindPropertyByName(Private::NonNativeEditTimeInnerObjectPropertyName));
2342   Объявляет — USubobjectInstancingTestObject* NonNativeEditTimeInnerObjectDefaultValue = Cast<USubobjectInstancingTestObject>(ObjectProperty->GetObjectPropertyValue_InContainer(CDO));
2345   Вызывает CHECK(NonNativeEditTimeInnerObjectDefaultValue == nullptr)
2348   Записывает в NonNativeEditTimeInnerObjectDefaultValue значение NewObject<USubobjectInstancingTestObject>(CDO, TEXT("NonNativeEditTimeInnerObject"), CDO->GetMaskedFlags(RF_PropagateToSubObjects))
2349   Записывает в NonNativeEditTimeInnerObjectDefaultValue->TestValue значение 200
2350   Вызывает ObjectProperty->SetObjectPropertyValue_InContainer(CDO, NonNativeEditTimeInnerObjectDefaultValue)
2352   Вызывает CHECK(NonNativeEditTimeInnerObjectDefaultValue->IsTemplate())
2355   Вызывает CHECK(NonNativeEditTimeInnerObjectDefaultValue->IsDefaultSubobject())
2356   Вызывает CHECK(NonNativeEditTimeInnerObjectDefaultValue->IsTemplateForSubobjects())
2358   Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2359   Объявляет — USubobjectInstancingTestObject* NonNativeEditTimeInnerObject = Cast<USubobjectInstancingTestObject>(ObjectProperty->GetObjectPropertyValue_InContainer(OuterObject));
2361   Вызывает REQUIRE(NonNativeEditTimeInnerObject != nullptr)
2362   Вызывает CHECK(NonNativeEditTimeInnerObject->IsInOuter(OuterObject))
2364   Вызывает CHECK(NonNativeEditTimeInnerObject->TestValue == 200)
2366   Вызывает CHECK_FALSE(NonNativeEditTimeInnerObject->HasAllFlags(RF_DefaultSubObject))
2367   Вызывает CHECK(NonNativeEditTimeInnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
2369   Вызывает CHECK_FALSE(NonNativeEditTimeInnerObject->IsTemplate())
2370   Вызывает CHECK(NonNativeEditTimeInnerObject->IsDefaultSubobject())
2371   Вызывает CHECK_FALSE(NonNativeEditTimeInnerObject->IsTemplateForSubobjects())
2373   Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2374   Вызывает CHECK(NonNativeEditTimeInnerObject != ObjectProperty->GetObjectPropertyValue_InContainer(NewOuterObject))
2377   Вызывает ObjectProperty->SetObjectPropertyValue_InContainer(CDO, nullptr)
2378   Вызывает NonNativeEditTimeInnerObjectDefaultValue->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
2382 Вызывает SECTION("Simulate non-native property instanced at edit time on non-native template")
2384 Если (InstancingTestClass->IsNative())
2388 Иначе
2390   Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
2392   Объявляет — FObjectProperty* ObjectProperty = CastFieldChecked<FObjectProperty>(InstancingTestClass->FindPropertyByName(Private::NonNativeEditTimeInnerObjectPropertyName));
2393   Объявляет — USubobjectInstancingTestObject* NonNativeEditTimeInnerObjectDefaultValue = Cast<USubobjectInstancingTestObject>(ObjectProperty->GetObjectPropertyValue_InContainer(Template));
2396   Вызывает CHECK(NonNativeEditTimeInnerObjectDefaultValue == nullptr)
2399   Записывает в NonNativeEditTimeInnerObjectDefaultValue значение NewObject<USubobjectInstancingTestObject>(Template, TEXT("NonNativeEditTimeInnerObject"), Template->GetMaskedFlags(RF_PropagateToSubObjects))
2400   Записывает в NonNativeEditTimeInnerObjectDefaultValue->TestValue значение 200
2401   Вызывает ObjectProperty->SetObjectPropertyValue_InContainer(Template, NonNativeEditTimeInnerObjectDefaultValue)
2403   Вызывает CHECK(NonNativeEditTimeInnerObjectDefaultValue->IsTemplate())
2405   Вызывает CHECK_FALSE(NonNativeEditTimeInnerObjectDefaultValue->IsDefaultSubobject())
2407   Вызывает CHECK_FALSE(NonNativeEditTimeInnerObjectDefaultValue->IsTemplateForSubobjects())
2408   Вызывает CHECK(NonNativeEditTimeInnerObjectDefaultValue->IsTemplateForSubobjects(RF_ArchetypeObject))
2410   Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
2411   Объявляет — USubobjectInstancingTestObject* NonNativeEditTimeInnerObject = Cast<USubobjectInstancingTestObject>(ObjectProperty->GetObjectPropertyValue_InContainer(OuterObject));
2413   Вызывает REQUIRE(NonNativeEditTimeInnerObject != nullptr)
2414   Вызывает CHECK(NonNativeEditTimeInnerObject->IsInOuter(OuterObject))
2416   Вызывает CHECK(NonNativeEditTimeInnerObject->TestValue == 200)
2418   Вызывает CHECK_FALSE(NonNativeEditTimeInnerObject->HasAllFlags(RF_DefaultSubObject))
2419   Вызывает CHECK(NonNativeEditTimeInnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
2421   Вызывает CHECK_FALSE(NonNativeEditTimeInnerObject->IsTemplate())
2422   Вызывает CHECK_FALSE(NonNativeEditTimeInnerObject->IsDefaultSubobject())
2423   Вызывает CHECK_FALSE(NonNativeEditTimeInnerObject->IsTemplateForSubobjects())
2425   Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2426   Вызывает CHECK(NonNativeEditTimeInnerObject != ObjectProperty->GetObjectPropertyValue_InContainer(NewOuterObject))
2430 Вызывает SECTION("Simulate non-native transient property instanced at edit time on non-native CDO")
2432 Если (InstancingTestClass->IsNative())
2436 Иначе
2438   Объявляет — USubobjectInstancingTestOuterObject* CDO = Cast<USubobjectInstancingTestOuterObject>(InstancingTestClass->GetDefaultObject());
2440   Объявляет — FObjectProperty* ObjectProperty = CastFieldChecked<FObjectProperty>(InstancingTestClass->FindPropertyByName(Private::NonNativeTransientEditTimeInnerObjectPropertyName));
2441   Объявляет — USubobjectInstancingTestObject* NonNativeTransientEditTimeInnerObjectDefaultValue = Cast<USubobjectInstancingTestObject>(ObjectProperty->GetObjectPropertyValue_InContainer(CDO));
2444   Вызывает CHECK(NonNativeTransientEditTimeInnerObjectDefaultValue == nullptr)
2447   Записывает в NonNativeTransientEditTimeInnerObjectDefaultValue значение NewObject<USubobjectInstancingTestObject>(CDO, TEXT("NonNativeTransientEditTimeInnerObject"), CDO->GetMaskedFlags(RF_PropagateToSubObjects))
2448   Записывает в NonNativeTransientEditTimeInnerObjectDefaultValue->TestValue значение 200
2449   Вызывает ObjectProperty->SetObjectPropertyValue_InContainer(CDO, NonNativeTransientEditTimeInnerObjectDefaultValue)
2451   Вызывает CHECK(NonNativeTransientEditTimeInnerObjectDefaultValue->IsTemplate())
2452   Вызывает CHECK(NonNativeTransientEditTimeInnerObjectDefaultValue->IsDefaultSubobject())
2453   Вызывает CHECK(NonNativeTransientEditTimeInnerObjectDefaultValue->IsTemplateForSubobjects())
2455   Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2456   Объявляет — USubobjectInstancingTestObject* NonNativeTransientEditTimeInnerObject = Cast<USubobjectInstancingTestObject>(ObjectProperty->GetObjectPropertyValue_InContainer(OuterObject));
2461   Если (InstancingTestClass->ShouldUseDynamicSubobjectInstancing())
2463     Вызывает REQUIRE(NonNativeTransientEditTimeInnerObject != nullptr)
2464     Вызывает CHECK(NonNativeTransientEditTimeInnerObject->IsInOuter(OuterObject))
2466     Вызывает CHECK(NonNativeTransientEditTimeInnerObject->TestValue == 200)
2468     Вызывает CHECK_FALSE(NonNativeTransientEditTimeInnerObject->HasAllFlags(RF_DefaultSubObject))
2469     Вызывает CHECK(NonNativeTransientEditTimeInnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
2471     Вызывает CHECK_FALSE(NonNativeTransientEditTimeInnerObject->IsTemplate())
2472     Вызывает CHECK(NonNativeTransientEditTimeInnerObject->IsDefaultSubobject())
2473     Вызывает CHECK_FALSE(NonNativeTransientEditTimeInnerObject->IsTemplateForSubobjects())
2475     Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2476     Вызывает CHECK(NonNativeTransientEditTimeInnerObject != ObjectProperty->GetObjectPropertyValue_InContainer(NewOuterObject))
2478   Иначе
2484     Вызывает CHECK(NonNativeTransientEditTimeInnerObject == nullptr)
2489   Вызывает ObjectProperty->SetObjectPropertyValue_InContainer(CDO, nullptr)
2490   Вызывает NonNativeTransientEditTimeInnerObjectDefaultValue->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
2494 Вызывает SECTION("Simulate non-native transient property instanced at edit time on non-native template")
2496 Если (InstancingTestClass->IsNative())
2500 Иначе
2502   Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
2504   Объявляет — FObjectProperty* ObjectProperty = CastFieldChecked<FObjectProperty>(InstancingTestClass->FindPropertyByName(Private::NonNativeTransientEditTimeInnerObjectPropertyName));
2505   Объявляет — USubobjectInstancingTestObject* NonNativeTransientEditTimeInnerObjectDefaultValue = Cast<USubobjectInstancingTestObject>(ObjectProperty->GetObjectPropertyValue_InContainer(Template));
2508   Вызывает CHECK(NonNativeTransientEditTimeInnerObjectDefaultValue == nullptr)
2511   Записывает в NonNativeTransientEditTimeInnerObjectDefaultValue значение NewObject<USubobjectInstancingTestObject>(Template, TEXT("NonNativeTransientEditTimeInnerObject"), Template->GetMaskedFlags(RF_PropagateToSubObjects))
2512   Записывает в NonNativeTransientEditTimeInnerObjectDefaultValue->TestValue значение 200
2513   Вызывает ObjectProperty->SetObjectPropertyValue_InContainer(Template, NonNativeTransientEditTimeInnerObjectDefaultValue)
2515   Вызывает CHECK(NonNativeTransientEditTimeInnerObjectDefaultValue->IsTemplate())
2517   Вызывает CHECK_FALSE(NonNativeTransientEditTimeInnerObjectDefaultValue->IsDefaultSubobject())
2519   Вызывает CHECK_FALSE(NonNativeTransientEditTimeInnerObjectDefaultValue->IsTemplateForSubobjects())
2520   Вызывает CHECK(NonNativeTransientEditTimeInnerObjectDefaultValue->IsTemplateForSubobjects(RF_ArchetypeObject))
2522   Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
2523   Объявляет — USubobjectInstancingTestObject* NonNativeTransientEditTimeInnerObject = Cast<USubobjectInstancingTestObject>(ObjectProperty->GetObjectPropertyValue_InContainer(OuterObject));
2526   Если (InstancingTestClass->ShouldUseDynamicSubobjectInstancing())
2528     Вызывает REQUIRE(NonNativeTransientEditTimeInnerObject != nullptr)
2529     Вызывает CHECK(NonNativeTransientEditTimeInnerObject->IsInOuter(OuterObject))
2531     Вызывает CHECK(NonNativeTransientEditTimeInnerObject->TestValue == 200)
2533     Вызывает CHECK_FALSE(NonNativeTransientEditTimeInnerObject->HasAllFlags(RF_DefaultSubObject))
2534     Вызывает CHECK(NonNativeTransientEditTimeInnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
2536     Вызывает CHECK_FALSE(NonNativeTransientEditTimeInnerObject->IsTemplate())
2537     Вызывает CHECK_FALSE(NonNativeTransientEditTimeInnerObject->IsDefaultSubobject())
2538     Вызывает CHECK_FALSE(NonNativeTransientEditTimeInnerObject->IsTemplateForSubobjects())
2540     Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2541     Вызывает CHECK(NonNativeTransientEditTimeInnerObject != ObjectProperty->GetObjectPropertyValue_InContainer(NewOuterObject))
2543   Иначе
2547     Вызывает CHECK(NonNativeTransientEditTimeInnerObject == nullptr)
2553 Вызывает SECTION("Non-native transient subobject initialized from CDO")
2555 Если (InstancingTestClass->IsNative())
2559 Иначе
2561   Объявляет — FObjectProperty* ObjectProperty = CastFieldChecked<FObjectProperty>(InstancingTestClass->FindPropertyByName(Private::NonNativeTransientInnerObjectPropertyName));
2562   Объявляет — USubobjectInstancingTestOuterObject* CDO = Cast<USubobjectInstancingTestOuterObject>(InstancingTestClass->GetDefaultObject());
2565   Объявляет — USubobjectInstancingTestObject* NonNativeTransientInnerObjectDefaultValue = Cast<USubobjectInstancingTestObject>(ObjectProperty->GetObjectPropertyValue_InContainer(CDO));
2566   Вызывает REQUIRE(NonNativeTransientInnerObjectDefaultValue != nullptr)
2567   Вызывает CHECK(NonNativeTransientInnerObjectDefaultValue->IsTemplate())
2568   Вызывает CHECK(NonNativeTransientInnerObjectDefaultValue->IsDefaultSubobject())
2569   Вызывает CHECK(NonNativeTransientInnerObjectDefaultValue->IsTemplateForSubobjects())
2571   Записывает в NonNativeTransientInnerObjectDefaultValue->TestValue значение 200
2573   Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2574   Объявляет — USubobjectInstancingTestObject* NonNativeTransientInnerObject = Cast<USubobjectInstancingTestObject>(ObjectProperty->GetObjectPropertyValue_InContainer(OuterObject));
2576   Если (InstancingTestClass->ShouldUseDynamicSubobjectInstancing())
2579     Вызывает REQUIRE(NonNativeTransientInnerObject != nullptr)
2580     Вызывает CHECK(NonNativeTransientInnerObject->IsInOuter(OuterObject))
2582     Вызывает CHECK(NonNativeTransientInnerObject->TestValue == 200)
2584     Вызывает CHECK_FALSE(NonNativeTransientInnerObject->HasAllFlags(RF_DefaultSubObject))
2585     Вызывает CHECK(NonNativeTransientInnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
2587     Вызывает CHECK_FALSE(NonNativeTransientInnerObject->IsTemplate())
2588     Вызывает CHECK(NonNativeTransientInnerObject->IsDefaultSubobject())
2589     Вызывает CHECK_FALSE(NonNativeTransientInnerObject->IsTemplateForSubobjects())
2591     Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2592     Вызывает CHECK(NonNativeTransientInnerObject != ObjectProperty->GetObjectPropertyValue_InContainer(NewOuterObject))
2594   Иначе
2598     Вызывает CHECK(NonNativeTransientInnerObject == nullptr)
2603   Записывает в NonNativeTransientInnerObjectDefaultValue->TestValue значение 100
2607 Вызывает SECTION("Non-native transient subobject initialized from template")
2609 Если (InstancingTestClass->IsNative())
2613 Иначе
2615   Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
2616   Объявляет — FObjectProperty* ObjectProperty = CastFieldChecked<FObjectProperty>(InstancingTestClass->FindPropertyByName(Private::NonNativeTransientInnerObjectPropertyName));
2617   Объявляет — USubobjectInstancingTestObject* NonNativeTransientInnerObjectTemplateValue = Cast<USubobjectInstancingTestObject>(ObjectProperty->GetObjectPropertyValue_InContainer(Template));
2619   Если (InstancingTestClass->ShouldUseDynamicSubobjectInstancing())
2622     Вызывает REQUIRE(NonNativeTransientInnerObjectTemplateValue != nullptr)
2623     Вызывает CHECK(NonNativeTransientInnerObjectTemplateValue->IsDefaultSubobject())
2624     Вызывает CHECK(NonNativeTransientInnerObjectTemplateValue->IsTemplateForSubobjects(RF_ArchetypeObject))
2626     Записывает в NonNativeTransientInnerObjectTemplateValue->TestValue значение 200
2628     Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
2629     Объявляет — USubobjectInstancingTestObject* NonNativeTransientInnerObject = Cast<USubobjectInstancingTestObject>(ObjectProperty->GetObjectPropertyValue_InContainer(OuterObject));
2631     Вызывает REQUIRE(NonNativeTransientInnerObject != nullptr)
2632     Вызывает CHECK(NonNativeTransientInnerObject->IsInOuter(OuterObject))
2634     Вызывает CHECK(NonNativeTransientInnerObject->TestValue == 200)
2636     Вызывает CHECK_FALSE(NonNativeTransientInnerObject->HasAllFlags(RF_DefaultSubObject))
2637     Вызывает CHECK(NonNativeTransientInnerObject->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
2639     Вызывает CHECK_FALSE(NonNativeTransientInnerObject->IsTemplate())
2640     Вызывает CHECK(NonNativeTransientInnerObject->IsDefaultSubobject())
2641     Вызывает CHECK_FALSE(NonNativeTransientInnerObject->IsTemplateForSubobjects())
2643     Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
2644     Вызывает CHECK(NonNativeTransientInnerObject != ObjectProperty->GetObjectPropertyValue_InContainer(NewOuterObject))
2646   Иначе
2650     Вызывает CHECK(NonNativeTransientInnerObjectTemplateValue == nullptr)
2652     Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
2653     Вызывает CHECK(Cast<USubobjectInstancingTestObject>(ObjectProperty->GetObjectPropertyValue_InContainer(OuterObject)) == nullptr)
2658 Вызывает SECTION("Native property initialized from template with deferred construction using NewObject()")
2660 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
2661 Записывает в Template->InnerObjectPostInit->TestValue значение 200
2663 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
2665 Вызывает REQUIRE(OuterObject->InnerObjectPostInit != nullptr)
2666 Вызывает CHECK(OuterObject->InnerObjectPostInit->IsInOuter(OuterObject))
2668 Вызывает CHECK(OuterObject->InnerObjectPostInit->TestValue == 200)
2670 Вызывает CHECK_FALSE(OuterObject->InnerObjectPostInit->HasAllFlags(RF_DefaultSubObject))
2671 Вызывает CHECK(OuterObject->InnerObjectPostInit->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
2673 Вызывает CHECK_FALSE(OuterObject->InnerObjectPostInit->IsTemplate())
2674 Вызывает CHECK(OuterObject->InnerObjectPostInit->IsDefaultSubobject())
2675 Вызывает CHECK_FALSE(OuterObject->InnerObjectPostInit->IsTemplateForSubobjects())
2677 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
2678 Вызывает CHECK(OuterObject->InnerObjectPostInit != NewOuterObject->InnerObjectPostInit)
2681 Вызывает SECTION("Native transient property initialized from CDO with deferred construction using NewObject()")
2683 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2687 Вызывает REQUIRE(OuterObject->TransientInnerObjectPostInit != nullptr)
2688 Вызывает CHECK(OuterObject->TransientInnerObjectPostInit->IsInOuter(OuterObject))
2690 Вызывает CHECK(OuterObject->TransientInnerObjectPostInit->TestValue == 100)
2692 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectPostInit->HasAllFlags(RF_DefaultSubObject))
2693 Вызывает CHECK(OuterObject->TransientInnerObjectPostInit->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
2695 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectPostInit->IsTemplate())
2696 Вызывает CHECK(OuterObject->TransientInnerObjectPostInit->IsDefaultSubobject())
2697 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectPostInit->IsTemplateForSubobjects())
2699 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2700 Вызывает CHECK(OuterObject->TransientInnerObjectPostInit != NewOuterObject->TransientInnerObjectPostInit)
2703 Вызывает SECTION("Native transient property initialized from template with deferred construction using NewObject()")
2705 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
2706 Записывает в Template->TransientInnerObjectPostInit->TestValue значение 200
2708 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
2710 Вызывает REQUIRE(OuterObject->TransientInnerObjectPostInit != nullptr)
2711 Вызывает CHECK(OuterObject->TransientInnerObjectPostInit->IsInOuter(OuterObject))
2715 Вызывает CHECK(OuterObject->TransientInnerObjectPostInit->TestValue == 100)
2717 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectPostInit->HasAllFlags(RF_DefaultSubObject))
2718 Вызывает CHECK(OuterObject->TransientInnerObjectPostInit->HasAllFlags(OuterObject->GetMaskedFlags(RF_PropagateToSubObjects)))
2720 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectPostInit->IsTemplate())
2721 Вызывает CHECK(OuterObject->TransientInnerObjectPostInit->IsDefaultSubobject())
2722 Вызывает CHECK_FALSE(OuterObject->TransientInnerObjectPostInit->IsTemplateForSubobjects())
2724 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
2725 Вызывает CHECK(OuterObject->TransientInnerObjectPostInit != NewOuterObject->TransientInnerObjectPostInit)
```

<a id="sym-1265575"></a>

## UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_NonNullable

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 2729 · function

```
void UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_NonNullable(UClass * InstancingTestClass)
```

AST с фрагментами · строки 2729–2896

```
2732 Если (InstancingTestClass->IsNative())
2734   Завершает вызов без значения
2737 Объявляет — const FObjectProperty* ObjectProperty = CastFieldChecked<FObjectProperty>(InstancingTestClass->FindPropertyByName(NonNullableInnerObjectPropertyName));
2738 Объявляет — const FObjectProperty* TransientProperty = CastFieldChecked<FObjectProperty>(InstancingTestClass->FindPropertyByName(NonNullableTransientInnerObjectPropertyName));
2739 Объявляет — const FOptionalProperty* OptionalProperty = CastFieldChecked<FOptionalProperty>(InstancingTestClass->FindPropertyByName(NonNullableOptionalInnerObjectPropertyName));
2741 Вызывает SECTION("Non-nullable subobject reference property semantics")
2743 Вызывает CHECK(ObjectProperty->HasIntrusiveUnsetOptionalState())
2746 Вызывает SECTION("Non-nullable subobject reference initialized from CDO")
2748 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2749 Объявляет — USubobjectInstancingTestObject* ObjectReference = Cast<USubobjectInstancingTestObject>(ObjectProperty->GetObjectPropertyValue_InContainer(OuterObject));
2751 Вызывает REQUIRE(ObjectReference != nullptr)
2752 Вызывает CHECK(ObjectReference->IsIn(OuterObject))
2753 Вызывает CHECK(ObjectReference->TestValue == 100)
2755 Вызывает CHECK_FALSE(ObjectReference->IsTemplate())
2756 Вызывает CHECK(ObjectReference->IsDefaultSubobject())
2757 Вызывает CHECK_FALSE(ObjectReference->IsTemplateForSubobjects())
2759 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2760 Вызывает CHECK(ObjectReference != ObjectProperty->GetObjectPropertyValue_InContainer(NewOuterObject))
2763 Вызывает SECTION("Non-nullable subobject reference initialized from template")
2765 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
2767 Объявляет — USubobjectInstancingTestObject* ObjectReference = Cast<USubobjectInstancingTestObject>(ObjectProperty->GetObjectPropertyValue_InContainer(Template));
2769 Вызывает REQUIRE(ObjectReference != nullptr)
2770 Вызывает CHECK(ObjectReference->IsIn(Template))
2771 Вызывает CHECK(ObjectReference->TestValue == 100)
2773 Записывает в ObjectReference->TestValue значение 200
2776 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
2778 Объявляет — USubobjectInstancingTestObject* ObjectReference = Cast<USubobjectInstancingTestObject>(ObjectProperty->GetObjectPropertyValue_InContainer(OuterObject));
2780 Вызывает REQUIRE(ObjectReference != nullptr)
2781 Вызывает CHECK(ObjectReference->IsIn(OuterObject))
2782 Вызывает CHECK(ObjectReference->TestValue == 200)
2784 Вызывает CHECK_FALSE(ObjectReference->IsTemplate())
2785 Вызывает CHECK(ObjectReference->IsDefaultSubobject())
2786 Вызывает CHECK_FALSE(ObjectReference->IsTemplateForSubobjects())
2788 Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
2789 Вызывает CHECK(ObjectReference != ObjectProperty->GetObjectPropertyValue_InContainer(NewOuterObject))
2793 Вызывает SECTION("Non-nullable transient subobject reference initialized from CDO")
2795 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2796 Объявляет — USubobjectInstancingTestObject* ObjectReference = Cast<USubobjectInstancingTestObject>(TransientProperty->GetObjectPropertyValue_InContainer(OuterObject));
2798 Если (InstancingTestClass->ShouldUseDynamicSubobjectInstancing())
2800   Вызывает REQUIRE(ObjectReference != nullptr)
2801   Вызывает CHECK(ObjectReference->IsIn(OuterObject))
2802   Вызывает CHECK(ObjectReference->TestValue == 100)
2804   Вызывает CHECK_FALSE(ObjectReference->IsTemplate())
2805   Вызывает CHECK(ObjectReference->IsDefaultSubobject())
2806   Вызывает CHECK_FALSE(ObjectReference->IsTemplateForSubobjects())
2808   Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2809   Вызывает CHECK(ObjectReference != TransientProperty->GetObjectPropertyValue_InContainer(NewOuterObject))
2811 Иначе
2816   Вызывает CHECK(ObjectReference == nullptr)
2820 Вызывает SECTION("Non-nullable transient subobject reference initialized from template")
2822 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
2824 Объявляет — USubobjectInstancingTestObject* ObjectReference = Cast<USubobjectInstancingTestObject>(TransientProperty->GetObjectPropertyValue_InContainer(Template));
2826 Если (InstancingTestClass->ShouldUseDynamicSubobjectInstancing())
2828   Вызывает REQUIRE(ObjectReference != nullptr)
2829   Вызывает CHECK(ObjectReference->IsIn(Template))
2830   Вызывает CHECK(ObjectReference->TestValue == 100)
2832   Записывает в ObjectReference->TestValue значение 200
2834 Иначе
2837   Вызывает CHECK(ObjectReference == nullptr)
2841 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
2843 Объявляет — USubobjectInstancingTestObject* ObjectReference = Cast<USubobjectInstancingTestObject>(TransientProperty->GetObjectPropertyValue_InContainer(OuterObject));
2845 Если (InstancingTestClass->ShouldUseDynamicSubobjectInstancing())
2847   Вызывает REQUIRE(ObjectReference != nullptr)
2848   Вызывает CHECK(ObjectReference->IsIn(OuterObject))
2849   Вызывает CHECK(ObjectReference->TestValue == 200)
2851   Вызывает CHECK_FALSE(ObjectReference->IsTemplate())
2852   Вызывает CHECK(ObjectReference->IsDefaultSubobject())
2853   Вызывает CHECK_FALSE(ObjectReference->IsTemplateForSubobjects())
2855   Объявляет — USubobjectInstancingTestOuterObject* NewOuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
2856   Вызывает CHECK(ObjectReference != TransientProperty->GetObjectPropertyValue_InContainer(NewOuterObject))
2858 Иначе
2861   Вызывает CHECK(ObjectReference == nullptr)
2866 Вызывает SECTION("Non-nullable optional subobject reference property semantics")
2868 Вызывает CHECK_FALSE(OptionalProperty->HasIntrusiveUnsetOptionalState())
2870 Объявляет — FProperty* ValueProperty = OptionalProperty->GetValueProperty();
2872 Вызывает REQUIRE(ValueProperty != nullptr)
2873 Вызывает CHECK(ValueProperty->HasIntrusiveUnsetOptionalState())
2877 Вызывает SECTION("Non-nullable optional subobject reference initialized from CDO - unset state")
2879 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2881 Вызывает CHECK_FALSE(OptionalProperty->IsSet(OptionalProperty->ContainerPtrToValuePtr<void>(OuterObject)))
2884 Вызывает SECTION("Non-nullable optional subobject reference initialized from template - unset state")
2886 Объявляет — USubobjectInstancingTestOuterObject* Template = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_ArchetypeObject);
2888 Вызывает CHECK_FALSE(OptionalProperty->IsSet(OptionalProperty->ContainerPtrToValuePtr<void>(Template)))
2891 Объявляет — USubobjectInstancingTestOuterObject* OuterObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass, NAME_None, RF_NoFlags, Template);
2893 Вызывает CHECK_FALSE(OptionalProperty->IsSet(OptionalProperty->ContainerPtrToValuePtr<void>(OuterObject)))
```

<a id="sym-1265576"></a>

## UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_Other

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 2898 · function

```
void UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests_Other(UClass * InstancingTestClass)
```

AST с фрагментами · строки 2898–3057

```
2900 Вызывает SECTION("StaticDuplicateObject() instancing")
2902 Объявляет — USubobjectInstancingTestOuterObject* SrcObject = NewObject<USubobjectInstancingTestOuterObject>(GetTransientPackage(), InstancingTestClass);
2904 Записывает в SrcObject->InnerObject->TestValue значение 200
2905 Записывает в SrcObject->SharedObject->TestValue значение 200
2906 Записывает в SrcObject->TransientInnerObject->TestValue значение 200
2907 Записывает в SrcObject->LocalOnlyInnerObject->TestValue значение 200
2908 Записывает в SrcObject->InnerObjectFromType->TestValue значение 200
2909 Записывает в SrcObject->InnerObjectUsingNew->TestValue значение 200
2910 Записывает в SrcObject->TransientInnerObjectUsingNew->TestValue значение 200
2911 Записывает в SrcObject->DuplicateTransientInnerObjectUsingNew->TestValue значение 200
2912 Записывает в SrcObject->InnerObjectPostInit->TestValue значение 200
2913 Записывает в SrcObject->TransientInnerObjectPostInit->TestValue значение 200
2914 Записывает в SrcObject->StructWithInnerObjects.InnerObject->TestValue значение 200
2915 Записывает в SrcObject->OptionalInnerObject.GetValue()->TestValue значение 200
2916 Перебор — for (USubobjectInstancingTestObject* InnerObject : SrcObject->InnerObjectArray)
2918   Записывает в InnerObject->TestValue значение 200
2921 Записывает в SrcObject->InnerObjectWithDirectlyNestedObject->TestValue значение 200
2922 Записывает в SrcObject->InnerObjectWithDirectlyNestedObject->InnerObject->TestValue значение 200
2924 Записывает в SrcObject->InnerObjectWithIndirectlyNestedObject->TestValue значение 200
2925 Записывает в SrcObject->InnerObjectWithIndirectlyNestedObject->InnerObject->TestValue значение 200
2926 Записывает в SrcObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject->TestValue значение 200
2929 Записывает в SrcObject->DuplicateTransientEditTimeInnerObject значение NewObject<USubobjectInstancingTestObject>(SrcObject, GET_MEMBER_NAME_CHECKED(USubobjectInstancingTestOuterObject, DuplicateTransientEditTimeInnerObject), SrcObject->GetMaskedFlags(RF_PropagateToSubObjects))
2930 Записывает в SrcObject->DuplicateTransientEditTimeInnerObject->TestValue значение 200
2933 Объявляет — FObjectDuplicationParameters Params = InitStaticDuplicateObjectParams(SrcObject, GetTransientPackage());
2934 Записывает в Params.PortFlags значение PPF_DuplicateForPIE
2936 Объявляет — USubobjectInstancingTestOuterObject* DstObject = CastChecked<USubobjectInstancingTestOuterObject>(StaticDuplicateObjectEx(Params));
2938 Вызывает CHECK(DstObject->SelfRef == DstObject)
2939 Вызывает CHECK(DstObject->NullObject == nullptr)
2941 Вызывает CHECK(DstObject->InnerObject != nullptr)
2942 Вызывает CHECK(DstObject->InnerObject->IsInOuter(DstObject))
2943 Вызывает CHECK(SrcObject->InnerObject != DstObject->InnerObject)
2944 Вызывает CHECK(SrcObject->InnerObject->TestValue == DstObject->InnerObject->TestValue)
2946 Вызывает CHECK(DstObject->SharedObject != nullptr)
2947 Вызывает CHECK(DstObject->SharedObject->IsInOuter(DstObject))
2948 Вызывает CHECK(SrcObject->SharedObject != DstObject->SharedObject)
2949 Вызывает CHECK(SrcObject->SharedObject->TestValue == DstObject->SharedObject->TestValue)
2951 Вызывает CHECK(DstObject->ExternalObject != nullptr)
2952 Вызывает CHECK_FALSE(DstObject->ExternalObject->IsInOuter(DstObject))
2953 Вызывает CHECK(SrcObject->ExternalObject == DstObject->ExternalObject)
2955 Вызывает CHECK(DstObject->TransientInnerObject != nullptr)
2956 Вызывает CHECK(DstObject->TransientInnerObject->IsInOuter(DstObject))
2957 Вызывает CHECK(DstObject->TransientInnerObject != SrcObject->TransientInnerObject)
2958 Вызывает CHECK(DstObject->TransientInnerObject->TestValue == SrcObject->TransientInnerObject->TestValue)
2960 Вызывает CHECK(DstObject->DuplicateTransientInnerObjectUsingNew != nullptr)
2961 Вызывает CHECK(DstObject->DuplicateTransientInnerObjectUsingNew->IsInOuter(DstObject))
2962 Вызывает CHECK(DstObject->DuplicateTransientInnerObjectUsingNew != SrcObject->DuplicateTransientInnerObjectUsingNew)
2967 Вызывает CHECK(SrcObject->DuplicateTransientInnerObjectUsingNew->IsDefaultSubobject())
2968 Вызывает CHECK(DstObject->DuplicateTransientInnerObjectUsingNew->TestValue == SrcObject->DuplicateTransientInnerObjectUsingNew->TestValue)
2972 Вызывает CHECK(SrcObject->DuplicateTransientEditTimeInnerObject != nullptr)
2973 Вызывает CHECK_FALSE(SrcObject->DuplicateTransientEditTimeInnerObject->IsDefaultSubobject())
2974 Вызывает CHECK_FALSE(DstObject->DuplicateTransientEditTimeInnerObject != nullptr)
2976 Вызывает CHECK(DstObject->LocalOnlyInnerObject != nullptr)
2977 Вызывает CHECK(DstObject->LocalOnlyInnerObject->IsInOuter(DstObject))
2978 Вызывает CHECK(DstObject->LocalOnlyInnerObject != SrcObject->LocalOnlyInnerObject)
2979 Вызывает CHECK(DstObject->LocalOnlyInnerObject->TestValue == SrcObject->LocalOnlyInnerObject->TestValue)
2981 Вызывает CHECK(DstObject->InnerObjectFromType != nullptr)
2982 Вызывает CHECK(DstObject->InnerObjectFromType->IsInOuter(DstObject))
2983 Вызывает CHECK(DstObject->InnerObjectFromType != SrcObject->LocalOnlyInnerObject)
2984 Вызывает CHECK(DstObject->InnerObjectFromType->TestValue == SrcObject->InnerObjectFromType->TestValue)
2986 Вызывает CHECK(DstObject->InnerObjectUsingNew != nullptr)
2987 Вызывает CHECK(DstObject->InnerObjectUsingNew->IsInOuter(DstObject))
2988 Вызывает CHECK(DstObject->InnerObjectUsingNew != SrcObject->InnerObjectUsingNew)
2989 Вызывает CHECK(DstObject->InnerObjectUsingNew->TestValue == SrcObject->InnerObjectUsingNew->TestValue)
2991 Вызывает CHECK(DstObject->TransientInnerObjectFromType != nullptr)
2992 Вызывает CHECK(DstObject->TransientInnerObjectFromType->IsInOuter(DstObject))
2993 Вызывает CHECK(DstObject->TransientInnerObjectFromType != SrcObject->TransientInnerObjectFromType)
2994 Вызывает CHECK(DstObject->TransientInnerObjectFromType->TestValue == SrcObject->TransientInnerObjectFromType->TestValue)
2996 Вызывает CHECK(DstObject->TransientInnerObjectUsingNew != nullptr)
2997 Вызывает CHECK(DstObject->TransientInnerObjectUsingNew->IsInOuter(DstObject))
2998 Вызывает CHECK(DstObject->TransientInnerObjectUsingNew != SrcObject->TransientInnerObjectUsingNew)
2999 Вызывает CHECK(DstObject->TransientInnerObjectUsingNew->TestValue == SrcObject->TransientInnerObjectUsingNew->TestValue)
3001 Вызывает CHECK(DstObject->InnerObjectPostInit != nullptr)
3002 Вызывает CHECK(DstObject->InnerObjectPostInit->IsInOuter(DstObject))
3003 Вызывает CHECK(DstObject->InnerObjectPostInit != SrcObject->InnerObjectPostInit)
3004 Вызывает CHECK(DstObject->InnerObjectPostInit->TestValue == SrcObject->InnerObjectPostInit->TestValue)
3006 Вызывает CHECK(DstObject->TransientInnerObjectPostInit != nullptr)
3007 Вызывает CHECK(DstObject->TransientInnerObjectPostInit->IsInOuter(DstObject))
3008 Вызывает CHECK(DstObject->TransientInnerObjectPostInit != SrcObject->TransientInnerObjectPostInit)
3009 Вызывает CHECK(DstObject->TransientInnerObjectPostInit->TestValue == SrcObject->TransientInnerObjectPostInit->TestValue)
3011 Вызывает CHECK(DstObject->StructWithInnerObjects.InnerObject != nullptr)
3012 Вызывает CHECK(DstObject->StructWithInnerObjects.InnerObject->IsInOuter(DstObject))
3013 Вызывает CHECK(DstObject->StructWithInnerObjects.InnerObject != SrcObject->StructWithInnerObjects.InnerObject)
3014 Вызывает CHECK(DstObject->StructWithInnerObjects.InnerObject->TestValue == SrcObject->StructWithInnerObjects.InnerObject->TestValue)
3016 Вызывает CHECK(DstObject->OptionalInnerObject.IsSet())
3017 Вызывает CHECK(DstObject->OptionalInnerObject.GetValue() != nullptr)
3018 Вызывает CHECK(DstObject->OptionalInnerObject.GetValue()->IsInOuter(DstObject))
3019 Вызывает CHECK(DstObject->OptionalInnerObject.GetValue() != SrcObject->OptionalInnerObject.GetValue())
3020 Вызывает CHECK(DstObject->OptionalInnerObject.GetValue()->TestValue == SrcObject->OptionalInnerObject.GetValue()->TestValue)
3022 Вызывает CHECK_FALSE(DstObject->InnerObjectArray.IsEmpty())
3023 Вызывает CHECK(DstObject->InnerObjectArray.Num() == SrcObject->InnerObjectArray.Num())
3024 Цикл — for (int32 ArrayIdx = 0; ArrayIdx < DstObject->InnerObjectArray.Num(); ++ArrayIdx)
3026   Вызывает CHECK(DstObject->InnerObjectArray[ArrayIdx] != nullptr)
3027   Вызывает CHECK(DstObject->InnerObjectArray[ArrayIdx]->IsInOuter(DstObject))
3028   Вызывает CHECK(DstObject->InnerObjectArray[ArrayIdx] != SrcObject->InnerObjectArray[ArrayIdx])
3029   Вызывает CHECK(DstObject->InnerObjectArray[ArrayIdx]->TestValue == SrcObject->InnerObjectArray[ArrayIdx]->TestValue)
3032 Вызывает CHECK(DstObject->InnerObjectWithDirectlyNestedObject != nullptr)
3033 Вызывает CHECK(DstObject->InnerObjectWithDirectlyNestedObject->IsInOuter(DstObject))
3034 Вызывает CHECK(DstObject->InnerObjectWithDirectlyNestedObject != SrcObject->InnerObjectWithDirectlyNestedObject)
3035 Вызывает CHECK(DstObject->InnerObjectWithDirectlyNestedObject->TestValue == SrcObject->InnerObjectWithDirectlyNestedObject->TestValue)
3037 Вызывает CHECK(DstObject->InnerObjectWithDirectlyNestedObject->InnerObject != nullptr)
3038 Вызывает CHECK(DstObject->InnerObjectWithDirectlyNestedObject->InnerObject->IsInOuter(DstObject->InnerObjectWithDirectlyNestedObject))
3039 Вызывает CHECK(DstObject->InnerObjectWithDirectlyNestedObject->InnerObject != SrcObject->InnerObjectWithDirectlyNestedObject->InnerObject)
3040 Вызывает CHECK(DstObject->InnerObjectWithDirectlyNestedObject->InnerObject->TestValue == SrcObject->InnerObjectWithDirectlyNestedObject->InnerObject->TestValue)
3042 Вызывает CHECK(DstObject->InnerObjectWithIndirectlyNestedObject != nullptr)
3043 Вызывает CHECK(DstObject->InnerObjectWithIndirectlyNestedObject->IsInOuter(DstObject))
3044 Вызывает CHECK(DstObject->InnerObjectWithIndirectlyNestedObject != SrcObject->InnerObjectWithIndirectlyNestedObject)
3045 Вызывает CHECK(DstObject->InnerObjectWithIndirectlyNestedObject->TestValue == SrcObject->InnerObjectWithIndirectlyNestedObject->TestValue)
3047 Вызывает CHECK(DstObject->InnerObjectWithIndirectlyNestedObject->InnerObject != nullptr)
3048 Вызывает CHECK(DstObject->InnerObjectWithIndirectlyNestedObject->InnerObject->IsInOuter(DstObject->InnerObjectWithIndirectlyNestedObject))
3049 Вызывает CHECK(DstObject->InnerObjectWithIndirectlyNestedObject->InnerObject != SrcObject->InnerObjectWithIndirectlyNestedObject->InnerObject)
3050 Вызывает CHECK(DstObject->InnerObjectWithIndirectlyNestedObject->InnerObject->TestValue == SrcObject->InnerObjectWithIndirectlyNestedObject->InnerObject->TestValue)
3052 Вызывает CHECK(DstObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject != nullptr)
3053 Вызывает CHECK(DstObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject->IsInOuter(DstObject->InnerObjectWithIndirectlyNestedObject->InnerObject))
3054 Вызывает CHECK(DstObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject != SrcObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject)
3055 Вызывает CHECK(DstObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject->TestValue == SrcObject->InnerObjectWithIndirectlyNestedObject->InnerObject->InnerObject->TestValue)
```

<a id="sym-1265577"></a>

## UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 3059 · function

```
void UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests(UClass * InstancingTestClass)
```

AST · строки 3059–3072

```
3061 Вызывает RunSubobjectInstancingTests_Base(InstancingTestClass)
3062 Вызывает RunSubobjectInstancingTests_Array(InstancingTestClass)
3063 Вызывает RunSubobjectInstancingTests_Set(InstancingTestClass)
3064 Вызывает RunSubobjectInstancingTests_Map(InstancingTestClass)
3065 Вызывает RunSubobjectInstancingTests_Optional(InstancingTestClass)
3066 Вызывает RunSubobjectInstancingTests_Struct(InstancingTestClass)
3067 Вызывает RunSubobjectInstancingTests_Nested(InstancingTestClass)
3068 Вызывает RunSubobjectInstancingTests_Deferred(InstancingTestClass)
3069 Вызывает RunSubobjectInstancingTests_SelfReferencing(InstancingTestClass)
3070 Вызывает RunSubobjectInstancingTests_NonNullable(InstancingTestClass)
3071 Вызывает RunSubobjectInstancingTests_Other(InstancingTestClass)
```

<a id="sym-1265578"></a>

## UE::FSubobjectInstancingTestUtils::GetNonNativeInnerObjectPropertyName

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 3075 · function

```
const FName UE::FSubobjectInstancingTestUtils::GetNonNativeInnerObjectPropertyName()
```

AST · строки 3075–3078

```
3077 Возвращает SubobjectInstancingTest::Private::NonNativeInnerObjectPropertyName
```

<a id="sym-1265579"></a>

## UE::FSubobjectInstancingTestUtils::GetNonNativeOuterObjectPropertyName

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 3080 · function

```
const FName UE::FSubobjectInstancingTestUtils::GetNonNativeOuterObjectPropertyName()
```

AST · строки 3080–3083

```
3082 Возвращает SubobjectInstancingTest::Private::NonNativeOuterObjectPropertyName
```

<a id="sym-1265580"></a>

## UE::FSubobjectInstancingTestUtils::GetNonNativeSelfReferencePropertyName

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 3085 · function

```
const FName UE::FSubobjectInstancingTestUtils::GetNonNativeSelfReferencePropertyName()
```

AST · строки 3085–3088

```
3087 Возвращает SubobjectInstancingTest::Private::NonNativeSelfReferencePropertyName
```

<a id="sym-1265581"></a>

## UE::FSubobjectInstancingTestUtils::GetNonNativeEditTimeInnerObjectPropertyName

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 3090 · function

```
const FName UE::FSubobjectInstancingTestUtils::GetNonNativeEditTimeInnerObjectPropertyName()
```

AST · строки 3090–3093

```
3092 Возвращает SubobjectInstancingTest::Private::NonNativeEditTimeInnerObjectPropertyName
```

<a id="sym-1265582"></a>

## UE::FSubobjectInstancingTestUtils::CreateNonNativeInstancingTestClass

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 3095 · function

```
UClass * UE::FSubobjectInstancingTestUtils::CreateNonNativeInstancingTestClass(UClass * SuperClass)
```

AST · строки 3095–3098

```
3097 Возвращает SubobjectInstancingTest::Private::NewTestClass<UClass>(SuperClass)
```

<a id="sym-1265583"></a>

## UE::FSubobjectInstancingTestUtils::CreateDynamicallyInstancedTestClass

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 3100 · function

```
UClass * UE::FSubobjectInstancingTestUtils::CreateDynamicallyInstancedTestClass(UClass * SuperClass)
```

AST · строки 3100–3103

```
3102 Возвращает SubobjectInstancingTest::Private::NewTestClass<UDynamicSubobjectInstancingTestClass>(SuperClass)
```

<a id="sym-1265584"></a>

## UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 3206 · prototype

```
UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests(NativeInstancingTestClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265585"></a>

## UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 3215 · prototype

```
UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests(NonNativeInstancingTestClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265586"></a>

## UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.cpp, строка 3225 · prototype

```
UE::SubobjectInstancingTest::Private::RunSubobjectInstancingTests(DynamicallyInstancedTestClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265587"></a>

## UE::FSubobjectInstancingTestUtils::GetNonNativeInnerObjectPropertyName

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.h, строка 16 · prototype

```
const FName UE::FSubobjectInstancingTestUtils::GetNonNativeInnerObjectPropertyName()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265578)

<a id="sym-1265588"></a>

## UE::FSubobjectInstancingTestUtils::GetNonNativeOuterObjectPropertyName

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.h, строка 17 · prototype

```
const FName UE::FSubobjectInstancingTestUtils::GetNonNativeOuterObjectPropertyName()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265579)

<a id="sym-1265589"></a>

## UE::FSubobjectInstancingTestUtils::GetNonNativeSelfReferencePropertyName

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.h, строка 18 · prototype

```
const FName UE::FSubobjectInstancingTestUtils::GetNonNativeSelfReferencePropertyName()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265580)

<a id="sym-1265590"></a>

## UE::FSubobjectInstancingTestUtils::GetNonNativeEditTimeInnerObjectPropertyName

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.h, строка 19 · prototype

```
const FName UE::FSubobjectInstancingTestUtils::GetNonNativeEditTimeInnerObjectPropertyName()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265581)

<a id="sym-1265591"></a>

## UE::FSubobjectInstancingTestUtils::CreateNonNativeInstancingTestClass

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.h, строка 21 · prototype

```
UClass * UE::FSubobjectInstancingTestUtils::CreateNonNativeInstancingTestClass(UClass * SuperClass=nullptr)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265582)

<a id="sym-1265592"></a>

## UE::FSubobjectInstancingTestUtils::CreateDynamicallyInstancedTestClass

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.h, строка 22 · prototype

```
UClass * UE::FSubobjectInstancingTestUtils::CreateDynamicallyInstancedTestClass(UClass * SuperClass=nullptr)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265583)

<a id="sym-1265593"></a>

## USubobjectInstancingTestDirectlyNestedObject::USubobjectInstancingTestDirectlyNestedObject

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.h, строка 49 · prototype

```
USubobjectInstancingTestDirectlyNestedObject::USubobjectInstancingTestDirectlyNestedObject()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265560)

<a id="sym-1265594"></a>

## USubobjectInstancingTestIndirectlyNestedObject::USubobjectInstancingTestIndirectlyNestedObject

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.h, строка 70 · prototype

```
USubobjectInstancingTestIndirectlyNestedObject::USubobjectInstancingTestIndirectlyNestedObject()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265561)

<a id="sym-1265595"></a>

## USubobjectInstancingTestOuterObject::USubobjectInstancingTestOuterObject

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.h, строка 109 · prototype

```
USubobjectInstancingTestOuterObject::USubobjectInstancingTestOuterObject(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1266.md#sym-1265558)

<a id="sym-1265596"></a>

## USubobjectInstancingTestOuterObject::PostInitProperties

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.h, строка 111 · prototype

```
void USubobjectInstancingTestOuterObject::PostInitProperties()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265559)

<a id="sym-1265597"></a>

## USubobjectInstancingTestDerivedOuterObjectWithTypeOverride::USubobjectInstancingTestDerivedOuterObjectWithTypeOverride

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.h, строка 228 · prototype

```
USubobjectInstancingTestDerivedOuterObjectWithTypeOverride::USubobjectInstancingTestDerivedOuterObjectWithTypeOverride(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265562)

<a id="sym-1265598"></a>

## USubobjectInstancingTestDerivedOuterObjectWithDoNotCreateOverride::USubobjectInstancingTestDerivedOuterObjectWithDoNotCreateOverride

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.h, строка 237 · prototype

```
USubobjectInstancingTestDerivedOuterObjectWithDoNotCreateOverride::USubobjectInstancingTestDerivedOuterObjectWithDoNotCreateOverride(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265563)

<a id="sym-1265599"></a>

## UDynamicSubobjectInstancingTestClass::UDynamicSubobjectInstancingTestClass

Source/Runtime/CoreUObject/Tests/UObject/SubobjectInstancingTest.h, строка 246 · prototype

```
UDynamicSubobjectInstancingTestClass::UDynamicSubobjectInstancingTestClass()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265564)

<a id="sym-1265600"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/TaggedPropertySerializationTest.cpp, строка 28 · prototype

```
FMemoryWriter UE::Ar(Data,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265601"></a>

## UE::FTestTaggedPropertySerializationBoolArray::StaticStruct

Source/Runtime/CoreUObject/Tests/UObject/TaggedPropertySerializationTest.cpp, строка 29 · prototype

```
UE::FTestTaggedPropertySerializationBoolArray::StaticStruct()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265602"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/TaggedPropertySerializationTest.cpp, строка 34 · prototype

```
FMemoryReader UE::Ar(Data,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265603"></a>

## UE::FTestTaggedPropertySerializationInt32Array::StaticStruct

Source/Runtime/CoreUObject/Tests/UObject/TaggedPropertySerializationTest.cpp, строка 35 · prototype

```
UE::FTestTaggedPropertySerializationInt32Array::StaticStruct()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265604"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/TaggedPropertySerializationTest.cpp, строка 49 · prototype

```
FMemoryWriter UE::Ar(JsonData,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265605"></a>

## UE::Formatter

Source/Runtime/CoreUObject/Tests/UObject/TaggedPropertySerializationTest.cpp, строка 50 · prototype

```
FJsonArchiveOutputFormatter UE::Formatter(Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265606"></a>

## UE::StructuredAr

Source/Runtime/CoreUObject/Tests/UObject/TaggedPropertySerializationTest.cpp, строка 51 · prototype

```
FStructuredArchive UE::StructuredAr(Formatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265607"></a>

## UE::FTestTaggedPropertySerializationBoolArray::StaticStruct

Source/Runtime/CoreUObject/Tests/UObject/TaggedPropertySerializationTest.cpp, строка 54 · prototype

```
UE::FTestTaggedPropertySerializationBoolArray::StaticStruct()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265608"></a>

## UE::Ar

Source/Runtime/CoreUObject/Tests/UObject/TaggedPropertySerializationTest.cpp, строка 59 · prototype

```
FMemoryReader UE::Ar(JsonData,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265609"></a>

## UE::Formatter

Source/Runtime/CoreUObject/Tests/UObject/TaggedPropertySerializationTest.cpp, строка 60 · prototype

```
FJsonArchiveInputFormatter UE::Formatter(Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265610"></a>

## UE::StructuredAr

Source/Runtime/CoreUObject/Tests/UObject/TaggedPropertySerializationTest.cpp, строка 61 · prototype

```
FStructuredArchive UE::StructuredAr(Formatter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1265611"></a>

## UE::FTestTaggedPropertySerializationInt32Array::StaticStruct

Source/Runtime/CoreUObject/Tests/UObject/TaggedPropertySerializationTest.cpp, строка 64 · prototype

```
UE::FTestTaggedPropertySerializationInt32Array::StaticStruct()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265612"></a>

## UWeakObjectPtrTest::UWeakObjectPtrTest

Source/Runtime/CoreUObject/Tests/WeakObjectPtrTest.cpp, строка 10 · function

```
UWeakObjectPtrTest::UWeakObjectPtrTest()
```

AST · строки 10–19

```
12 Вызывает InputRefWeakPtrDelegate.BindDynamic(this, &UWeakObjectPtrTest::InputRefWeakPtr)
13 Вызывает InputValWeakPtrDelegate.BindDynamic(this, &UWeakObjectPtrTest::InputValWeakPtr)
14 Вызывает InputRefWeakPtrMulticastDelegate.AddDynamic(this, &UWeakObjectPtrTest::InputRefWeakPtr)
15 Вызывает InputValWeakPtrMulticastDelegate.AddDynamic(this, &UWeakObjectPtrTest::InputValWeakPtr)
16 Вызывает InOutWeakPtrDelegate.BindDynamic(this, &UWeakObjectPtrTest::InOutWeakPtr)
17 Вызывает InOutWeakPtrMulticastDelegate.AddDynamic(this, &UWeakObjectPtrTest::InOutWeakPtr)
18 Вызывает ReturnWeakPtrDelegate.BindDynamic(this, &UWeakObjectPtrTest::ReturnWeakPtr)
```

<a id="sym-1265613"></a>

## UWeakObjectPtrTest::InputRefWeakPtr

Source/Runtime/CoreUObject/Tests/WeakObjectPtrTest.cpp, строка 21 · function

```
void UWeakObjectPtrTest::InputRefWeakPtr(const TWeakObjectPtr<UObject> & InWeakPtr)
```

AST · строки 21–26

```
23 Ветка препроцессора — #if WITH_LOW_LEVEL_TESTS
24   Вызывает CHECK(InWeakPtr == this)
```

<a id="sym-1265614"></a>

## UWeakObjectPtrTest::InputValWeakPtr

Source/Runtime/CoreUObject/Tests/WeakObjectPtrTest.cpp, строка 28 · function

```
void UWeakObjectPtrTest::InputValWeakPtr(TWeakObjectPtr<UObject> InWeakPtr)
```

AST · строки 28–33

```
30 Ветка препроцессора — #if WITH_LOW_LEVEL_TESTS
31   Вызывает CHECK(InWeakPtr == this)
```

<a id="sym-1265615"></a>

## UWeakObjectPtrTest::InOutWeakPtr

Source/Runtime/CoreUObject/Tests/WeakObjectPtrTest.cpp, строка 35 · function

```
void UWeakObjectPtrTest::InOutWeakPtr(TWeakObjectPtr<UObject> & InOutWeakPtr)
```

AST · строки 35–41

```
37 Ветка препроцессора — #if WITH_LOW_LEVEL_TESTS
38   Вызывает CHECK(InOutWeakPtr == nullptr)
40 Записывает в InOutWeakPtr значение this
```

<a id="sym-1265616"></a>

## UWeakObjectPtrTest::ReturnWeakPtr

Source/Runtime/CoreUObject/Tests/WeakObjectPtrTest.cpp, строка 43 · function

```
TWeakObjectPtr<UObject> UWeakObjectPtrTest::ReturnWeakPtr()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 43–46

```
45 Возвращает this
```

<a id="sym-1265617"></a>

## UWeakObjectPtrTest::RunTests

Source/Runtime/CoreUObject/Tests/WeakObjectPtrTest.cpp, строка 50 · function

```
void UWeakObjectPtrTest::RunTests()
```

AST · строки 50–77

```
53 Объявляет — TWeakObjectPtr<UObject> InRefPtr = this;
54 Вызывает InputRefWeakPtrDelegate.Execute(InRefPtr)
55 Объявляет — TWeakObjectPtr<UObject> InValPtr = this;
56 Вызывает InputValWeakPtrDelegate.Execute(InValPtr)
59 Объявляет — TWeakObjectPtr<UObject> InRefPtrMulticast = this;
60 Вызывает InputRefWeakPtrMulticastDelegate.Broadcast(InRefPtrMulticast)
61 Объявляет — TWeakObjectPtr<UObject> InValPtrMulticast = this;
62 Вызывает InputValWeakPtrMulticastDelegate.Broadcast(InValPtrMulticast)
65 Объявляет — TWeakObjectPtr<UObject> InOutPtr;
66 Вызывает InOutWeakPtrDelegate.Execute(InOutPtr)
67 Вызывает CHECK(InOutPtr == this)
70 Объявляет — TWeakObjectPtr<UObject> InOutPtrMulticast;
71 Вызывает InOutWeakPtrMulticastDelegate.Broadcast(InOutPtrMulticast)
72 Вызывает CHECK(InOutPtrMulticast == this)
75 Объявляет — TWeakObjectPtr<UObject> OutPtr = ReturnWeakPtrDelegate.Execute();
76 Вызывает CHECK(OutPtr == this)
```

<a id="sym-1265618"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Tests/WeakObjectPtrTest.h, строка 11 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FInputRefWeakPtrDelegate,const TWeakObjectPtr<UObject> &,WeakPtr)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (FInputRefWeakPtrDelegate,const TWeakObjectPtr<UObject> &,WeakPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1265619"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Tests/WeakObjectPtrTest.h, строка 12 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FInputValWeakPtrDelegate,TWeakObjectPtr<UObject>,WeakPtr)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FInputValWeakPtrDelegate,TWeakObjectPtr<UObject>,WeakPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1265620"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Tests/WeakObjectPtrTest.h, строка 13 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FInputRefWeakPtrMulticastDelegate,const TWeakObjectPtr<UObject> &,WeakPtr)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FInputRefWeakPtrMulticastDelegate,const TWeakObjectPtr<UObject> &,WeakPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1265621"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Tests/WeakObjectPtrTest.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FInputValWeakPtrMulticastDelegate,TWeakObjectPtr<UObject>,WeakPtr)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FInputValWeakPtrMulticastDelegate,TWeakObjectPtr<UObject>,WeakPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1265622"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/CoreUObject/Tests/WeakObjectPtrTest.h, строка 15 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FInOutWeakPtrDelegate,TWeakObjectPtr<UObject> &,WeakPtr)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FInOutWeakPtrDelegate,TWeakObjectPtr<UObject> &,WeakPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1265623"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Tests/WeakObjectPtrTest.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FInOutWeakPtrMulticastDelegate,TWeakObjectPtr<UObject> &,WeakPtr)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FInOutWeakPtrMulticastDelegate,TWeakObjectPtr<UObject> &,WeakPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1265624"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal

Source/Runtime/CoreUObject/Tests/WeakObjectPtrTest.h, строка 17 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal(TWeakObjectPtr<UObject>,FReturnWeakPtrDelegate)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (TWeakObjectPtr<UObject>,FReturnWeakPtrDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1265625"></a>

## UWeakObjectPtrTest::UWeakObjectPtrTest

Source/Runtime/CoreUObject/Tests/WeakObjectPtrTest.h, строка 25 · prototype

```
UWeakObjectPtrTest::UWeakObjectPtrTest()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265612)

<a id="sym-1265626"></a>

## UWeakObjectPtrTest::InputRefWeakPtr

Source/Runtime/CoreUObject/Tests/WeakObjectPtrTest.h, строка 49 · prototype

```
void UWeakObjectPtrTest::InputRefWeakPtr(const TWeakObjectPtr<UObject> & InWeakPtr)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265613)

<a id="sym-1265627"></a>

## UWeakObjectPtrTest::InputValWeakPtr

Source/Runtime/CoreUObject/Tests/WeakObjectPtrTest.h, строка 52 · prototype

```
void UWeakObjectPtrTest::InputValWeakPtr(TWeakObjectPtr<UObject> InWeakPtr)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265614)

<a id="sym-1265628"></a>

## UWeakObjectPtrTest::InOutWeakPtr

Source/Runtime/CoreUObject/Tests/WeakObjectPtrTest.h, строка 55 · prototype

```
void UWeakObjectPtrTest::InOutWeakPtr(TWeakObjectPtr<UObject> & InOutWeakPtr)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265615)

<a id="sym-1265629"></a>

## UWeakObjectPtrTest::ReturnWeakPtr

Source/Runtime/CoreUObject/Tests/WeakObjectPtrTest.h, строка 58 · prototype

```
TWeakObjectPtr<UObject> UWeakObjectPtrTest::ReturnWeakPtr()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265616)

<a id="sym-1265630"></a>

## UWeakObjectPtrTest::RunTests

Source/Runtime/CoreUObject/Tests/WeakObjectPtrTest.h, строка 60 · prototype

```
void UWeakObjectPtrTest::RunTests()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265617)

<a id="sym-1265631"></a>

## FAndroidErrorReport::Init

Source/Runtime/CrashReportCore/Private/Android/AndroidErrorReport.cpp, строка 20 · function

```
void FAndroidErrorReport::Init()
```

AST · строки 20–23

```
22 Записывает в AndroidErrorReport::CrashHelperModule значение &FModuleManager::LoadModuleChecked<FCrashDebugHelperModule>(FName("CrashDebugHelper"))
```

<a id="sym-1265632"></a>

## FAndroidErrorReport::ShutDown

Source/Runtime/CrashReportCore/Private/Android/AndroidErrorReport.cpp, строка 25 · function

```
void FAndroidErrorReport::ShutDown()
```

Передаёт управление AndroidErrorReport::CrashHelperModule->ShutdownModule без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает AndroidErrorReport::CrashHelperModule->ShutdownModule()
```

<a id="sym-1265633"></a>

## FAndroidErrorReport::FAndroidErrorReport

Source/Runtime/CrashReportCore/Private/Android/AndroidErrorReport.cpp, строка 30 · function

```
FAndroidErrorReport::FAndroidErrorReport(const FString & Directory)
```

AST · строки 30–57

```
31 Инициализирует — : FGenericErrorReport(Directory)
36 Объявляет — static const FMergeInfo MergeTypesOfInterest[] = { FMergeInfo(FString("AllThreads"), FMergeInfo::EMergeType::Threads), FMergeInfo(FString("PlatformProperties"), FMergeInfo::EMergeType::PlatformProperties) };
41 Перебор — for (const FMergeInfo& MergeSource : MergeTypesOfInterest)
43   Объявляет — const FString MergeFilePath(ReportDirectory / MergeSource.MergeName + TEXT(".txt"));
44   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
45   Объявляет — bool bHasFoundMergeFile = PlatformFile.FileExists(*MergeFilePath);
46   Если (bHasFoundMergeFile)
48     Объявляет — FString MergeTempFileName(MergeSource.MergeName +TEXT(".tmp"));
49     Объявляет — FString MergeTempPathName = ReportDirectory / MergeTempFileName;
50     Вызывает PlatformFile.MoveFile(*MergeTempPathName, *MergeFilePath)
51     Вызывает MergeSources.Add(FMergeInfo(MergeTempPathName, MergeSource.MergeType))
53     Вызывает ReportFilenames.Add(MergeTempFileName)
54     Вызывает ReportFilenames.RemoveSingle(MergeSource.MergeName + TEXT(".txt"))
```

<a id="sym-1265634"></a>

## FAndroidErrorReport::DiagnoseReport

Source/Runtime/CrashReportCore/Private/Android/AndroidErrorReport.cpp, строка 59 · function

```
FText FAndroidErrorReport::DiagnoseReport() const
```

AST · строки 59–106

```
61 Объявляет — auto MergeIntoReport = [](const FString & MergeFilePathName, FMergeInfo::EMergeType MergeType) { // Try to load the merge source file. FXmlFile MergeNode(MergeFilePathName); if (MergeNode.IsValid()) { bool bSuccess = false; FXmlNode* Root = MergeNode.GetRootNode(); if(ensure(Root)) { switch (MergeType) { case FMergeInfo::EMergeType::Threads: { if (Root->GetTag().Contains(TEXT("Threads"))) { FPrimaryCrashProperties::Get()->Threads = Root; bSuccess = true; } break; } case FMergeInfo::EMergeType::PlatformProperties: { FPrimaryCrashProperties::Get()->PlatformPropertiesExtras = Root; bSuccess = true; break; } } } if( bSuccess ) // Keep unmerged data for inspection. { // delete the file as it has been added to the primary report. IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile(); PlatformFile.DeleteFile(*MergeFilePathName); } } };
101 Перебор — for (const FMergeInfo& MergeSource : MergeSources)
103   Вызывает MergeIntoReport(MergeSource.MergeName, MergeSource.MergeType)
105 Возвращает FText()
```

<a id="sym-1265635"></a>

## FAndroidErrorReport::DiagnoseReport::__anond17d1bef0102

Source/Runtime/CrashReportCore/Private/Android/AndroidErrorReport.cpp, строка 62 · function

```
FAndroidErrorReport::DiagnoseReport::__anond17d1bef0102(const FString & MergeFilePathName, FMergeInfo::EMergeType MergeType)
```

Лямбда AST · строки 62–98

```
61 Захват лямбды — []
64 Объявляет — FXmlFile MergeNode(MergeFilePathName);
65 Если (MergeNode.IsValid())
67   Объявляет — bool bSuccess = false;
68   Объявляет — FXmlNode* Root = MergeNode.GetRootNode();
69   Если (ensure(Root))
71     Выбор ветви — switch (MergeType)
73       Ветка FMergeInfo::EMergeType::Threads
75         Если (Root->GetTag().Contains(TEXT("Threads")))
77           Записывает в FPrimaryCrashProperties::Get()->Threads значение Root
78           Записывает в bSuccess значение true
80         Выходит из ближайшего цикла или switch — break;
82       Ветка FMergeInfo::EMergeType::PlatformProperties
84         Записывает в FPrimaryCrashProperties::Get()->PlatformPropertiesExtras значение Root
85         Записывает в bSuccess значение true
86         Выходит из ближайшего цикла или switch — break;
91   Если ( bSuccess )
94     Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
95     Вызывает PlatformFile.DeleteFile(*MergeFilePathName)
```

<a id="sym-1265636"></a>

## FCrashProperty::FCrashProperty

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 23 · function

```
FCrashProperty::FCrashProperty(const FString & InMainCategory,const FString & InSecondCategory,FPrimaryCrashProperties * InOwner)
```

AST · строки 23–31

```
24 Инициализирует — : Owner( InOwner ) , CachedValue( TEXT("") ) , MainCategory( InMainCategory ) , SecondCategory( InSecondCategory ) , bSet( false )
29 Пустое тело функции.
```

<a id="sym-1265637"></a>

## FCrashProperty::operator =

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 33 · function

```
FCrashProperty & FCrashProperty::operator =(const FString & NewValue)
```

Границы Ctags · строки 33–39

```
35 Записывает в bSet значение true
36 Записывает в CachedValue значение NewValue
37 Вызывает Owner->SetCrashProperty( MainCategory, SecondCategory, CachedValue )
38 Возвращает *this
```

<a id="sym-1265638"></a>

## FCrashProperty::operator =

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 41 · function

```
FCrashProperty & FCrashProperty::operator =(const TCHAR * NewValue)
```

Границы Ctags · строки 41–47

```
43 Записывает в bSet значение true
44 Записывает в CachedValue значение NewValue
45 Вызывает Owner->SetCrashProperty( MainCategory, SecondCategory, CachedValue )
46 Возвращает *this
```

<a id="sym-1265639"></a>

## FCrashProperty::operator =

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 50 · function

```
FCrashProperty & FCrashProperty::operator =(const TArray<FString> & NewValue)
```

Границы Ctags · строки 50–56

```
52 Записывает в bSet значение true
53 Записывает в CachedValue значение Owner->EncodeArrayStringAsXMLString( NewValue )
54 Вызывает Owner->SetCrashProperty( MainCategory, SecondCategory, CachedValue )
55 Возвращает *this
```

<a id="sym-1265640"></a>

## FCrashProperty::operator =

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 59 · function

```
FCrashProperty & FCrashProperty::operator =(const bool NewValue)
```

Границы Ctags · строки 59–65

```
61 Записывает в bSet значение true
62 Записывает в CachedValue значение NewValue ? TEXT( "1" ) : TEXT( "0" )
63 Вызывает Owner->SetCrashProperty( MainCategory, SecondCategory, CachedValue )
64 Возвращает *this
```

<a id="sym-1265641"></a>

## FCrashProperty::operator =

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 67 · function

```
FCrashProperty & FCrashProperty::operator =(const int64 NewValue)
```

Границы Ctags · строки 67–73

```
69 Записывает в bSet значение true
70 Записывает в CachedValue значение LexToString( NewValue )
71 Вызывает Owner->SetCrashProperty( MainCategory, SecondCategory, CachedValue )
72 Возвращает *this
```

<a id="sym-1265642"></a>

## FCrashProperty::AsString

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 75 · function

```
const FString & FCrashProperty::AsString() const
```

Границы Ctags · строки 75–83

```
77 Если (!bSet)
79   Вызывает Owner->GetCrashProperty( CachedValue, MainCategory, SecondCategory )
80   Записывает в bSet значение true
82 Возвращает CachedValue
```

<a id="sym-1265643"></a>

## FCrashProperty::AsBool

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 86 · function

```
bool FCrashProperty::AsBool() const
```

AST · строки 86–89

```
88 Возвращает AsString().ToBool()
```

<a id="sym-1265644"></a>

## FCrashProperty::AsInt64

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 91 · function

```
int64 FCrashProperty::AsInt64() const
```

AST · строки 91–96

```
93 Объявляет — int64 Value = 0;
94 Вызывает TTypeFromString<int64>::FromString( Value, *AsString() )
95 Возвращает Value
```

<a id="sym-1265645"></a>

## FCrashPropertyXmlNode::FCrashPropertyXmlNode

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 98 · function

```
FCrashPropertyXmlNode::FCrashPropertyXmlNode(const FString & InMainCategory,const FString & InSecondCategory,FPrimaryCrashProperties * InOwner)
```

AST · строки 98–103

```
99 Инициализирует — : Owner(InOwner) , MainCategory(InMainCategory) , SecondCategory(InSecondCategory) , bSet(false)
103 Пустое тело функции.
```

<a id="sym-1265646"></a>

## FCrashPropertyXmlNode::operator =

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 105 · function

```
FCrashPropertyXmlNode & FCrashPropertyXmlNode::operator =(const FXmlNode * Node)
```

Границы Ctags · строки 105–110

```
107 Записывает в bSet значение true
108 Вызывает Owner->SetCrashProperty(MainCategory, SecondCategory, Node)
109 Возвращает *this
```

<a id="sym-1265647"></a>

## FCrashPropertyXmlNode::operator =

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 113 · function

```
FCrashPropertyXmlNode & FCrashPropertyXmlNode::operator =(const TArray<FCrashThreadInfo> & ThreadsInfo)
```

Границы Ctags · строки 113–139

```
115 Если (ThreadsInfo.Num() <= 0)
117   Возвращает *this
120 Записывает в bSet значение true
121 Объявляет — FXmlNode* RuntimePropertiesNode = Owner->XmlFile->GetRootNode()->FindChildNode( FGenericCrashContext::RuntimePropertiesTag );
122 Вызывает RuntimePropertiesNode->AppendChildNode(TEXT("Threads"))
123 Объявляет — FXmlNode* ThreadsNode = RuntimePropertiesNode->GetChildrenNodes().Last();
124 Цикл — for (int32 Idx = 0; Idx < ThreadsInfo.Num(); ++Idx)
126   Вызывает ThreadsNode->AppendChildNode(TEXT("Thread"))
127   Объявляет — FXmlNode* ThreadNode = ThreadsNode->GetChildrenNodes().Last();
129   Объявляет — const FCrashThreadInfo& ThreadInfo = ThreadsInfo[Idx];
130   Вызывает ThreadNode->AppendChildNode(TEXT("CallStack"), ThreadInfo.PortableCallStackString)
131   Вызывает ThreadNode->AppendChildNode(TEXT("IsCrashed"), ThreadInfo.IsCrashing ? TEXT("true") : TEXT("false"))
133   Вызывает ThreadNode->AppendChildNode(TEXT("Registers"))
134   Вызывает ThreadNode->AppendChildNode(TEXT("ThreadID"), FString::Printf(TEXT("%d"), ThreadInfo.ThreadId))
135   Вызывает ThreadNode->AppendChildNode(TEXT("ThreadName"), ThreadInfo.ThreadName)
138 Возвращает *this
```

<a id="sym-1265648"></a>

## FPrimaryCrashProperties::FPrimaryCrashProperties

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 149 · function

```
FPrimaryCrashProperties::FPrimaryCrashProperties()
```

AST · строки 149–189

```
151 Инициализирует — : EngineModeEx( FGenericCrashContext::RuntimePropertiesTag, TEXT("EngineModeEx"), this ) , PlatformFullName( FGenericCrashContext::RuntimePropertiesTag, TEXT( "PlatformFullName" ), this ) , CommandLine( FGenericCrashContext::RuntimePropertiesTag, TEXT( "CommandLine" ), this ) , UserName( FGenericCrashContext::RuntimePropertiesTag, TEXT("UserName"), this ) , LoginId( FGenericCrashContext::RuntimePropertiesTag, TEXT( "LoginId" ), this ) , EpicAccountId( FGenericCrashContext::RuntimePropertiesTag, TEXT( "EpicAccountId" ), this ) , GameSessionID( FGenericCrashContext::RuntimePropertiesTag, TEXT( "GameSessionID" ), this ) // Multiline properties , CallStack( FGenericCrashContext::RuntimePropertiesTag, TEXT( "CallStack" ), this ) , PCallStack( FGenericCrashContext::RuntimePropertiesTag, TEXT( "PCallStack" ), this ) , PCallStackHashProperty( FGenericCrashContext::RuntimePropertiesTag, TEXT( "PCallStackHash" ), this ) , SourceContext( FGenericCrashContext::RuntimePropertiesTag, TEXT( "SourceContext" ), this ) , Modules( FGenericCrashContext::RuntimePropertiesTag, TEXT( "Modules" ), this ) , UserDescription( FGenericCrashContext::RuntimePropertiesTag, TEXT( "UserDescription" ), this ) , UserActivityHint( FGenericCrashContext::RuntimePropertiesTag, TEXT( "UserActivityHint" ), this ) , ErrorMessage( FGenericCrashContext::RuntimePropertiesTag, TEXT( "ErrorMessage" ), this ) , FullCrashDumpLocation( FGenericCrashContext::RuntimePropertiesTag, TEXT( "FullCrashDumpLocation" ), this ) , TimeOfCrash( FGenericCrashContext::RuntimePropertiesTag, TEXT( "TimeOfCrash" ), this ) , bAllowToBeContacted( FGenericCrashContext::RuntimePropertiesTag, TEXT( "bAllowToBeContacted" ), this ) , CrashReporterMessage( FGenericCrashContext::RuntimePropertiesTag, TEXT( "CrashReporterMessage" ), this ) , PlatformCallbackResult(FGenericCrashContext::PlatformPropertiesTag, TEXT("PlatformCallbackResult"), this) , CrashReportClientVersion(FGenericCrashContext::RuntimePropertiesTag, TEXT("CrashReportClientVersion"), this) , CPUBrand(FGenericCrashContext::RuntimePropertiesTag, TEXT("CPUBrand"), this) , Threads(FGenericCrashContext::RuntimePropertiesTag, TEXT("Threads"), this) , PlatformPropertiesExtras(FGenericCrashContext::PlatformPropertiesTag, TEXT(""), this) , bIsOOM(false) , bLowMemoryWarning(false) , bInBackground(false) , bIsRequestingExit(false) , XmlFile( nullptr )
182 Записывает в CrashVersion значение ECrashDescVersions::VER_1_NewCrashFormat
183 Записывает в CrashDumpMode значение ECrashDumpMode::Default
184 Записывает в bHasMiniDumpFile значение false
185 Записывает в bHasLogFile значение false
186 Записывает в bHasPrimaryData значение false
187 Записывает в NumMinidumpFramesToIgnore значение 0
188 Записывает в CrashSignal значение 0
```

<a id="sym-1265649"></a>

## FPrimaryCrashProperties::Shutdown

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 191 · function

```
void FPrimaryCrashProperties::Shutdown()
```

AST · строки 191–194

```
193 Операция — delete Get()
```

<a id="sym-1265650"></a>

## FPrimaryCrashProperties::UpdateIDs

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 196 · function

```
void FPrimaryCrashProperties::UpdateIDs()
```

AST · строки 196–219

```
199 Объявляет — const bool bAddPersonalData = FCrashReportCoreConfig::Get().GetAllowToBeContacted();
200 Записывает в bAllowToBeContacted значение bAddPersonalData
201 Если (!bAddPersonalData)
203   Записывает в EpicAccountId значение FString()
207 Если (FEngineBuildSettings::IsInternalBuild())
211   Записывает в UserName значение FString( FPlatformProcess::UserName() ).Replace( TEXT( "." ), TEXT( "" ) )
213 Иначе
215   Записывает в UserName значение FString()
218 Записывает в LoginId значение FPlatformMisc::GetLoginId()
```

<a id="sym-1265651"></a>

## FPrimaryCrashProperties::ReadXML

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 221 · function

```
void FPrimaryCrashProperties::ReadXML(const FString & CrashContextFilepath,const TCHAR * Buffer)
```

AST · строки 221–238

```
223 Записывает в XmlFilepath значение CrashContextFilepath
225 Записывает в XmlFile значение new FXmlFile()
228 Вызывает XmlFile->EnableAttemptToPreserveWhitespaceHack()
230 Если (Buffer)
232   Вызывает XmlFile->LoadFile(Buffer, EConstructMethod::ConstructFromBuffer)
234 Иначе
236   Вызывает XmlFile->LoadFile(XmlFilepath)
```

<a id="sym-1265652"></a>

## FPrimaryCrashProperties::UpdateDefaults

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 240 · function

```
void FPrimaryCrashProperties::UpdateDefaults()
```

AST · строки 240–247

```
242 Если (XmlFile->IsValid())
244   Записывает в TimeOfCrash значение FDateTime::UtcNow().GetTicks()
245   Вызывает UpdateIDs()
```

<a id="sym-1265653"></a>

## FPrimaryCrashProperties::SetCrashGUID

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 249 · function

```
void FPrimaryCrashProperties::SetCrashGUID(const FString & Filepath)
```

AST · строки 249–255

```
251 Объявляет — FString CrashDirectory = FPaths::GetPath( Filepath );
252 Вызывает FPaths::NormalizeDirectoryName( CrashDirectory )
254 Записывает в CrashGUID значение FPaths::GetCleanFilename( CrashDirectory )
```

<a id="sym-1265654"></a>

## FPrimaryCrashProperties::EncodeArrayStringAsXMLString

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 257 · function

```
FString FPrimaryCrashProperties::EncodeArrayStringAsXMLString(const TArray<FString> & ArrayString) const
```

AST · строки 257–261

```
259 Объявляет — const FString Encoded = FString::Join( ArrayString, TEXT("\n") );
260 Возвращает Encoded
```

<a id="sym-1265655"></a>

## SendPreUploadEnsureAnalytics

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 294 · function

```
void SendPreUploadEnsureAnalytics(const TArray<FAnalyticsEventAttribute> & InCrashAttributes)
```

AST · строки 294–297

```
296 Вызывает FCrashReportAnalytics::GetProvider().RecordEvent(TEXT("CrashReportClient.ReportEnsure"), InCrashAttributes)
```

<a id="sym-1265656"></a>

## SendPreUploadCrashAnalytics

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 330 · function

```
void SendPreUploadCrashAnalytics(const TArray<FAnalyticsEventAttribute> & InCrashAttributes)
```

AST · строки 330–333

```
332 Вызывает FCrashReportAnalytics::GetProvider().RecordEvent(TEXT("CrashReportClient.ReportCrash"), InCrashAttributes)
```

<a id="sym-1265657"></a>

## FPrimaryCrashProperties::SendPreUploadAnalytics

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 335 · function

```
void FPrimaryCrashProperties::SendPreUploadAnalytics()
```

AST · строки 335–351

```
337 Объявляет — TArray<FAnalyticsEventAttribute> CrashAttributes;
338 Вызывает MakeCrashEventAttributes(CrashAttributes)
340 Если (FCrashReportAnalytics::IsAvailable())
342   Если (bIsEnsure)
344     Вызывает SendPreUploadEnsureAnalytics(CrashAttributes)
346   Иначе
348     Вызывает SendPreUploadCrashAnalytics(CrashAttributes)
```

<a id="sym-1265658"></a>

## SendPostUploadEnsureAnalytics

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 368 · function

```
void SendPostUploadEnsureAnalytics(const TArray<FAnalyticsEventAttribute> & InCrashAttributes)
```

AST · строки 368–371

```
370 Вызывает FCrashReportAnalytics::GetProvider().RecordEvent(TEXT("CrashReportClient.ReportEnsureUploaded"), InCrashAttributes)
```

<a id="sym-1265659"></a>

## SendPostUploadCrashAnalytics

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 387 · function

```
void SendPostUploadCrashAnalytics(const TArray<FAnalyticsEventAttribute> & InCrashAttributes)
```

AST · строки 387–390

```
389 Вызывает FCrashReportAnalytics::GetProvider().RecordEvent(TEXT("CrashReportClient.ReportCrashUploaded"), InCrashAttributes)
```

<a id="sym-1265660"></a>

## FPrimaryCrashProperties::SendPostUploadAnalytics

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 392 · function

```
void FPrimaryCrashProperties::SendPostUploadAnalytics(double Duration,bool bResult,int32 ResponseCode,uint32 PayloadSize,uint32 ReportCount)
```

AST · строки 392–413

```
394 Если (FCrashReportAnalytics::IsAvailable())
396   Объявляет — const TArray<FAnalyticsEventAttribute> CrashAttributes = { FAnalyticsEventAttribute(TEXT("Duration"), Duration), FAnalyticsEventAttribute(TEXT("Result"), bResult), FAnalyticsEventAttribute(TEXT("ResponseCode"), ResponseCode), FAnalyticsEventAttribute(TEXT("PayloadSize"), PayloadSize), FAnalyticsEventAttribute(TEXT("ReportCount"), ReportCount), };
404   Если (bIsEnsure)
406     Вызывает SendPostUploadEnsureAnalytics(CrashAttributes)
408   Иначе
410     Вызывает SendPostUploadCrashAnalytics(CrashAttributes)
```

<a id="sym-1265661"></a>

## CrashDescriptionInternal::FAnalyticsJsonWriter::FAnalyticsJsonWriter

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 422 · function

```
CrashDescriptionInternal::FAnalyticsJsonWriter::FAnalyticsJsonWriter(FString * Out)
```

AST · строки 422–424

```
422 Инициализирует — : TJsonStringWriter<FPrintPolicy>(Out, 0)
423 Пустое тело функции.
```

<a id="sym-1265662"></a>

## FPrimaryCrashProperties::MakeCrashEventAttributes

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 428 · function

```
void FPrimaryCrashProperties::MakeCrashEventAttributes(TArray<FAnalyticsEventAttribute> & OutCrashAttributes) const
```

AST · строки 428–521

```
430 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("bHasPrimaryData"), bHasPrimaryData))
431 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("CrashVersion"), (int32)CrashVersion))
432 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("CrashGUID"), CrashGUID))
433 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("PlatformCallbackResult"), PlatformCallbackResult.AsString()))
434 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("CrashType"), CrashType))
437 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("GameName"), GameName))
440 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("EngineVersion"), EngineVersion.ToString()))
442 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("CrashReportClientVersion"), CrashReportClientVersion.AsString()))
445 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("LoginID"), LoginId.AsString()))
446 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("UserName"), UserName.AsString()))
447 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("EpicAccountId"), EpicAccountId.AsString()))
449 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("Platform"), PlatformFullName.AsString()))
450 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("TimeOfCrash"), TimeOfCrash.AsString()))
451 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("EngineMode"), EngineMode))
452 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("EngineModeEx"), EngineModeEx.AsString()))
453 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("AppDefaultLocale"), AppDefaultLocale))
455 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("UserActivityHint"), UserActivityHint.AsString()))
456 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("GameSessionID"), GameSessionID.AsString()))
457 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("DeploymentName"), DeploymentName))
458 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("PCallStackHash"), PCallStackHash))
459 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("CrashSignal"), CrashSignal))
460 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("CPUBrand"), CPUBrand.AsString()))
461 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("bIsOOM"), bIsOOM ? TEXT("true") : TEXT("false")))
462 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("bLowMemoryWarning"), bLowMemoryWarning ? TEXT("true") : TEXT("false")))
463 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("bInBackground"), bInBackground ? TEXT("true") : TEXT("false")))
464 Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("bIsRequestingExit"), bIsRequestingExit ? TEXT("true") : TEXT("false")))
466 Если (XmlFile->IsValid())
469   Объявляет — const FXmlNode* PlatformPropertiesNode = XmlFile->GetRootNode()->FindChildNode( FGenericCrashContext::PlatformPropertiesTag );
470   Если (PlatformPropertiesNode)
472     Объявляет — FString PlatformPropertiesAttributes;
473     Объявляет — CrashDescriptionInternal::FAnalyticsJsonWriter JsonWriter(&PlatformPropertiesAttributes);
474     Вызывает JsonWriter.WriteObjectStart()
475     Перебор — for (const FXmlNode* ChildNode : PlatformPropertiesNode->GetChildrenNodes())
477       Вызывает JsonWriter.WriteValue(ChildNode->GetTag(), ChildNode->GetContent())
479     Вызывает JsonWriter.WriteObjectEnd()
480     Вызывает JsonWriter.Close()
481     Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("PlatformProperties"), FJsonFragment(MoveTemp(PlatformPropertiesAttributes))))
485   Объявляет — const FXmlNode* EngineNode = XmlFile->GetRootNode()->FindChildNode( FGenericCrashContext::EngineDataTag );
486   Если (EngineNode)
488     Объявляет — FString EngineDataAttributes;
489     Объявляет — CrashDescriptionInternal::FAnalyticsJsonWriter JsonWriter(&EngineDataAttributes);
490     Вызывает JsonWriter.WriteObjectStart()
491     Перебор — for (const FXmlNode* ChildNode : EngineNode->GetChildrenNodes())
493       Вызывает JsonWriter.WriteValue(ChildNode->GetTag(), ChildNode->GetContent())
495     Вызывает JsonWriter.WriteObjectEnd()
496     Вызывает JsonWriter.Close()
497     Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("EngineData"), FJsonFragment(MoveTemp(EngineDataAttributes))))
501   Объявляет — const FXmlNode* GameNode = XmlFile->GetRootNode()->FindChildNode( FGenericCrashContext::GameDataTag );
502   Если (GameNode)
504     Объявляет — FString GameDataAttributes;
505     Объявляет — CrashDescriptionInternal::FAnalyticsJsonWriter JsonWriter(&GameDataAttributes);
506     Вызывает JsonWriter.WriteObjectStart()
507     Перебор — for (const FXmlNode* ChildNode : GameNode->GetChildrenNodes())
509       Вызывает JsonWriter.WriteValue(ChildNode->GetTag(), ChildNode->GetContent())
511     Вызывает JsonWriter.WriteObjectEnd()
512     Вызывает JsonWriter.Close()
513     Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(TEXT("GameData"), FJsonFragment(MoveTemp(GameDataAttributes))))
516 Иначе
518   Объявляет — FString KeyName = FString("EngineData.InvalidXML");
519   Вызывает OutCrashAttributes.Add(FAnalyticsEventAttribute(*KeyName, true))
```

<a id="sym-1265663"></a>

## FPrimaryCrashProperties::Save

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 523 · function

```
void FPrimaryCrashProperties::Save()
```

AST · строки 523–529

```
525 Если (XmlFile->IsValid())
527   Вызывает XmlFile->Save( XmlFilepath )
```

<a id="sym-1265664"></a>

## FCrashContext::FCrashContext

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 535 · function

```
FCrashContext::FCrashContext(const FString & CrashContextFilepath,const TCHAR * Buffer,bool bIsReadOnly)
```

AST · строки 535–543

```
537 Вызывает ReadXML(CrashContextFilepath, Buffer)
538 Если (!bIsReadOnly)
540   Вызывает UpdateDefaults()
542 Вызывает SetupPrimaryCrashProperties()
```

<a id="sym-1265665"></a>

## FCrashContext::SetupPrimaryCrashProperties

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 545 · function

```
void FCrashContext::SetupPrimaryCrashProperties()
```

AST · строки 545–614

```
547 Объявляет — const bool bIsValid = XmlFile->IsValid();
548 Если (bIsValid)
550   Записывает в RestartCommandLine значение CommandLine.AsString()
553   Вызывает GetCrashProperty(CrashVersion, FGenericCrashContext::RuntimePropertiesTag, TEXT("CrashVersion"))
554   Вызывает GetCrashProperty(CrashGUID, FGenericCrashContext::RuntimePropertiesTag, TEXT("CrashGUID"))
555   Вызывает GetCrashProperty(CrashDumpMode, FGenericCrashContext::RuntimePropertiesTag, TEXT("CrashDumpMode"))
556   Вызывает GetCrashProperty(GameName, FGenericCrashContext::RuntimePropertiesTag, TEXT("GameName"))
557   Вызывает GetCrashProperty(ExecutableName, FGenericCrashContext::RuntimePropertiesTag, TEXT("ExecutableName"))
558   Вызывает GetCrashProperty(EngineVersion, FGenericCrashContext::RuntimePropertiesTag, TEXT("EngineVersion"))
560   Вызывает GetCrashProperty( BaseDir, FGenericCrashContext::RuntimePropertiesTag, TEXT( "BaseDir" ) )
561   Объявляет — FString Misc_OSVersionMajor;
562   Вызывает GetCrashProperty( Misc_OSVersionMajor, FGenericCrashContext::RuntimePropertiesTag, TEXT( "Misc.OSVersionMajor" ) )
563   Объявляет — FString Misc_OSVersionMinor;
564   Вызывает GetCrashProperty( Misc_OSVersionMinor, FGenericCrashContext::RuntimePropertiesTag, TEXT( "Misc.OSVersionMinor" ) )
566   Объявляет — bool Misc_Is64bitOperatingSystem = false;
567   Вызывает GetCrashProperty( Misc_Is64bitOperatingSystem, FGenericCrashContext::RuntimePropertiesTag, TEXT( "Misc.Is64bitOperatingSystem" ) )
570   Объявляет — TArray<FString> SubDirs;
571   Вызывает BaseDir.ParseIntoArray( SubDirs, TEXT( "/" ), true )
572   Объявляет — const int SubDirsNum = SubDirs.Num();
573   Объявляет — const FString PlatformName = SubDirsNum > 0 ? SubDirs[SubDirsNum - 1] : TEXT( "" );
574   Если (Misc_OSVersionMajor.Len() > 0)
576     Записывает в PlatformFullName значение FString::Printf( TEXT( "%s [%s %s %s]" ), *PlatformName, *Misc_OSVersionMajor, *Misc_OSVersionMinor, Misc_Is64bitOperatingSystem ? TEXT( "64b" ) : TEXT( "32b" ) )
578   Иначе
580     Записывает в PlatformFullName значение PlatformName
583   Вызывает GetCrashProperty( EngineMode, FGenericCrashContext::RuntimePropertiesTag, TEXT( "EngineMode" ) )
584   Вызывает GetCrashProperty( DeploymentName, FGenericCrashContext::RuntimePropertiesTag, TEXT( "DeploymentName" ) )
585   Вызывает GetCrashProperty( AppDefaultLocale, FGenericCrashContext::RuntimePropertiesTag, TEXT( "AppDefaultLocale" ) )
586   Вызывает GetCrashProperty( bIsEnsure, FGenericCrashContext::RuntimePropertiesTag, TEXT("IsEnsure"))
587   Вызывает GetCrashProperty( CrashType, FGenericCrashContext::RuntimePropertiesTag, TEXT("CrashType"))
588   Вызывает GetCrashProperty( NumMinidumpFramesToIgnore, FGenericCrashContext::RuntimePropertiesTag, TEXT("NumMinidumpFramesToIgnore"))
589   Вызывает GetCrashProperty( PCallStackHash, FGenericCrashContext::RuntimePropertiesTag, TEXT("PCallStackHash"))
590   Вызывает GetCrashProperty( CrashSignal, FGenericCrashContext::PlatformPropertiesTag, TEXT("CrashSignal"))
591   Вызывает GetCrashProperty( bIsOOM, FGenericCrashContext::RuntimePropertiesTag, TEXT("MemoryStats.bIsOOM"))
592   Вызывает GetCrashProperty( bLowMemoryWarning, FGenericCrashContext::GameDataTag, TEXT("bLowMemoryCalled"))
593   Вызывает GetCrashProperty( bInBackground, FGenericCrashContext::GameDataTag, TEXT("bInBackground"))
594   Вызывает GetCrashProperty( bIsRequestingExit, FGenericCrashContext::RuntimePropertiesTag, TEXT("IsRequestingExit"))
595   Вызывает GetCrashProperty( CrashScreenshotWidth, FGenericCrashContext::EngineDataTag, TEXT("CrashScreenshotWidth"))
596   Вызывает GetCrashProperty( CrashScreenshotHeight, FGenericCrashContext::EngineDataTag, TEXT("CrashScreenshotHeight"))
598   Объявляет — FString CPUBrandString;
599   Вызывает GetCrashProperty( CPUBrandString, FGenericCrashContext::RuntimePropertiesTag, TEXT("Misc.CPUBrand"))
600   Записывает в CPUBrand значение CPUBrandString
602   Если (CrashDumpMode == ECrashDumpMode::FullDump)
605     Объявляет — const FString LocationForBranch = FCrashReportCoreConfig::Get().GetFullCrashDumpLocationForBranch( EngineVersion.GetBranch() );
606     Если (!LocationForBranch.IsEmpty())
608       Записывает в FullCrashDumpLocation значение LocationForBranch / CrashGUID + TEXT("_") + EngineVersion.ToString()
612   Записывает в bHasPrimaryData значение true
```

<a id="sym-1265666"></a>

## FCrashWERContext::FCrashWERContext

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 620 · function

```
FCrashWERContext::FCrashWERContext(const FString & WERXMLFilepath,bool bIsReadOnly)
```

AST · строки 620–734

```
621 Инициализирует — : FPrimaryCrashProperties()
623 Вызывает ReadXML( WERXMLFilepath )
624 Если (!bIsReadOnly)
626   Вызывает UpdateDefaults()
628 Записывает в CrashGUID значение FPaths::GetCleanFilename( FPaths::GetPath( WERXMLFilepath ) )
630 Объявляет — const bool bIsValid = XmlFile->IsValid();
631 Если (bIsValid)
633   Объявляет — FString BuildVersion;
634   Объявляет — FString BranchName;
635   Объявляет — uint32 BuiltFromCL = 0;
636   Объявляет — int EngineVersionComponents = 0;
638   Вызывает GetCrashProperty( GameName, TEXT( "ProblemSignatures" ), TEXT( "Parameter0" ) )
640   Вызывает GetCrashProperty( BuildVersion, TEXT( "ProblemSignatures" ), TEXT( "Parameter1" ) )
641   Если (!BuildVersion.IsEmpty())
643     Операция — EngineVersionComponents++
646   Объявляет — FString Parameter8Value;
647   Вызывает GetCrashProperty( Parameter8Value, TEXT( "ProblemSignatures" ), TEXT( "Parameter8" ) )
648   Если (!Parameter8Value.IsEmpty())
650     Объявляет — TArray<FString> ParsedParameters8;
651     Вызывает Parameter8Value.ParseIntoArray( ParsedParameters8, TEXT( "!" ), false )
653     Если (ParsedParameters8.Num() > 1)
655       Записывает в CommandLine значение FGenericCrashContext::UnescapeXMLString( ParsedParameters8[1] )
656       Записывает в CrashDumpMode значение CommandLine.AsString().Contains( TEXT( "-fullcrashdump" ) ) ? ECrashDumpMode::FullDump : ECrashDumpMode::Default
659     Если (ParsedParameters8.Num() > 2)
661       Записывает в ErrorMessage значение ParsedParameters8[2]
665   Записывает в RestartCommandLine значение CommandLine.AsString()
667   Объявляет — FString Parameter9Value;
668   Вызывает GetCrashProperty( Parameter9Value, TEXT( "ProblemSignatures" ), TEXT( "Parameter9" ) )
669   Если (!Parameter9Value.IsEmpty())
671     Объявляет — TArray<FString> ParsedParameters9;
672     Вызывает Parameter9Value.ParseIntoArray( ParsedParameters9, TEXT( "!" ), false )
674     Если (ParsedParameters9.Num() > 0)
676       Записывает в BranchName значение ParsedParameters9[0].Replace( TEXT( "+" ), TEXT( "/" ), ESearchCase::CaseSensitive)
678       Объявляет — const FString DepotRoot = "//depot/";
679       Если (BranchName.StartsWith( DepotRoot ))
681         Вызывает BranchName.MidInline( DepotRoot.Len(), MAX_int32, EAllowShrinking::No )
683       Операция — EngineVersionComponents++
686     Если (ParsedParameters9.Num() > 1)
688       Объявляет — const FString BaseDirectory = ParsedParameters9[1];
690       Объявляет — TArray<FString> SubDirs;
691       Вызывает BaseDirectory.ParseIntoArray( SubDirs, TEXT( "/" ), true )
692       Объявляет — const int SubDirsNum = SubDirs.Num();
693       Объявляет — const FString PlatformName = SubDirsNum > 0 ? SubDirs[SubDirsNum - 1] : TEXT( "" );
695       Объявляет — FString Product;
696       Вызывает GetCrashProperty( Product, TEXT( "OSVersionInformation" ), TEXT( "Product" ) )
697       Если (Product.Len() > 0)
699         Записывает в PlatformFullName значение FString::Printf( TEXT( "%s [%s]" ), *PlatformName, *Product )
701       Иначе
703         Записывает в PlatformFullName значение PlatformName
707     Если (ParsedParameters9.Num() > 2)
709       Записывает в EngineMode значение ParsedParameters9[2]
712     Если (ParsedParameters9.Num() > 3)
714       Вызывает TTypeFromString<uint32>::FromString( BuiltFromCL, *ParsedParameters9[3] )
715       Операция — EngineVersionComponents++
720   Если (EngineVersionComponents == 3)
722     Вызывает InitializeEngineVersion( BuildVersion, BranchName, BuiltFromCL )
725   Вызывает GetCrashProperty(DeploymentName, TEXT("DynamicSignatures"), TEXT("DeploymentName"))
726   Вызывает GetCrashProperty(bIsEnsure, TEXT("DynamicSignatures"), TEXT("IsEnsure"))
728   Объявляет — FString EngineModeExString;
729   Вызывает GetCrashProperty(EngineModeExString, TEXT("DynamicSignatures"), TEXT("EngineModeEx"))
730   Записывает в EngineModeEx значение EngineModeExString
732   Записывает в bHasPrimaryData значение true
```

<a id="sym-1265667"></a>

## FCrashWERContext::InitializeEngineVersion

Source/Runtime/CrashReportCore/Private/CrashDescription.cpp, строка 736 · function

```
void FCrashWERContext::InitializeEngineVersion(const FString & BuildVersion,const FString & BranchName,uint32 BuiltFromCL)
```

AST · строки 736–761

```
738 Объявляет — uint16 Major = 0;
739 Объявляет — uint16 Minor = 0;
740 Объявляет — uint16 Patch = 0;
742 Объявляет — TArray<FString> ParsedBuildVersion;
743 Вызывает BuildVersion.ParseIntoArray( ParsedBuildVersion, TEXT( "." ), false )
745 Если (ParsedBuildVersion.Num() >= 3)
747   Вызывает TTypeFromString<uint16>::FromString( Patch, *ParsedBuildVersion[2] )
750 Если (ParsedBuildVersion.Num() >= 2)
752   Вызывает TTypeFromString<uint16>::FromString( Minor, *ParsedBuildVersion[1] )
755 Если (ParsedBuildVersion.Num() >= 1)
757   Вызывает TTypeFromString<uint16>::FromString( Major, *ParsedBuildVersion[0] )
760 Записывает в EngineVersion значение FEngineVersion( Major, Minor, Patch, BuiltFromCL, BranchName )
```

<a id="sym-1265668"></a>

## DefaultAnalyticsConfigFunc

Source/Runtime/CrashReportCore/Private/CrashReportAnalytics.cpp, строка 18 · function

```
FAnalyticsET::Config DefaultAnalyticsConfigFunc()
```

AST · строки 18–30

```
20 Объявляет — FAnalyticsET::Config Config = FAnalyticsET::Config();
22 Объявляет — FString Url = FPlatformMisc::GetEnvironmentVariable(TEXT("UE_CRC_TELEMETRY_URL"));
23 Объявляет — FString Key = FPlatformMisc::GetEnvironmentVariable(TEXT("UE_CRC_TELEMETRY_KEY"));
24 Если (!Url.IsEmpty() && !Key.IsEmpty())
26   Записывает в Config.APIServerET значение Url
27   Записывает в Config.APIKeyET значение Key
29 Возвращает Config
```

<a id="sym-1265669"></a>

## GetCrashReportAnalyticsConfigFunc

Source/Runtime/CrashReportCore/Private/CrashReportAnalytics.cpp, строка 37 · function

```
TFunction<FAnalyticsET::Config ()> & GetCrashReportAnalyticsConfigFunc()
```

Границы Ctags · строки 37–41

```
39 Объявляет — static TFunction<FAnalyticsET::Config()> Config = &DefaultAnalyticsConfigFunc;
40 Возвращает Config
```

<a id="sym-1265670"></a>

## FCrashReportAnalytics::GetProvider

Source/Runtime/CrashReportCore/Private/CrashReportAnalytics.cpp, строка 46 · function

```
IAnalyticsProviderET & FCrashReportAnalytics::GetProvider()
```

Границы Ctags · строки 46–50

```
48 Вызывает checkf(bIsInitialized && Analytics.IsValid(), TEXT("FCrashReportAnalytics::GetProvider called outside of Initialize/Shutdown."))
49 Возвращает *Analytics.Get()
```

<a id="sym-1265671"></a>

## FCrashReportAnalytics::Initialize

Source/Runtime/CrashReportCore/Private/CrashReportAnalytics.cpp, строка 52 · function

```
void FCrashReportAnalytics::Initialize(const FString & EpicAccountId)
```

AST · строки 52–78

```
54 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FCrashReportAnalytics::Initialize")
55 Вызывает checkf(!bIsInitialized, TEXT("FCrashReportAnalytics::Initialize called more than once."))
58 Ветка препроцессора — #if defined(CRC_TELEMETRY_URL) && defined(CRC_TELEMETRY_KEY)
59   Объявляет — FAnalyticsET::Config Config;
60   Записывает в Config.APIServerET значение TEXT(CRC_TELEMETRY_URL)
61   Записывает в Config.APIKeyET значение TEXT(CRC_TELEMETRY_KEY)
62   Ветка препроцессора — #else
63     Объявляет — FAnalyticsET::Config Config = GetCrashReportAnalyticsConfigFunc()();
66 Если (!Config.APIServerET.IsEmpty())
69   Записывает в Analytics значение FAnalyticsET::Get().CreateAnalyticsProvider(Config)
70   Если ( Analytics.IsValid() )
72     Объявляет — const FString AnalyticsEpicAccountId = EpicAccountId.IsEmpty() ? *FPlatformMisc::GetEpicAccountId() : *EpicAccountId;
73     Вызывает Analytics->SetUserID(FString::Printf(TEXT("%s|%s|%s"), *FPlatformMisc::GetLoginId(), *AnalyticsEpicAccountId, *FPlatformMisc::GetOperatingSystemId()))
74     Вызывает Analytics->StartSession()
77 Записывает в bIsInitialized значение true
```

<a id="sym-1265672"></a>

## FCrashReportAnalytics::Shutdown

Source/Runtime/CrashReportCore/Private/CrashReportAnalytics.cpp, строка 81 · function

```
void FCrashReportAnalytics::Shutdown()
```

AST · строки 81–86

```
83 Вызывает checkf(bIsInitialized, TEXT("FCrashReportAnalytics::Shutdown called outside of Initialize."))
84 Вызывает Analytics.Reset()
85 Записывает в bIsInitialized значение false
```

<a id="sym-1265673"></a>

## FCrashReportCoreConfig::FCrashReportCoreConfig

Source/Runtime/CrashReportCore/Private/CrashReportCoreConfig.cpp, строка 10 · function

```
FCrashReportCoreConfig::FCrashReportCoreConfig()
```

AST с фрагментами · строки 10–116

```
11 Инициализирует — : DiagnosticsFilename( TEXT( "Diagnostics.txt" ) ) , SectionName( TEXT( "CrashReportClient" ) )
14 Фрагмент с неоднозначным синтаксисом — const bool bUnattended =
15 Ветка препроцессора — #if CRASH_REPORT_UNATTENDED_ONLY
16   Операция — true
17   Ветка препроцессора — #else
18     Вызывает FApp::IsUnattended()
21 Если (!GConfig->GetString(*SectionName, TEXT("CrashReportClientVersion"), CrashReportClientVersion, GEngineIni))
23   Записывает в CrashReportClientVersion значение TEXT("0.0.0")
26 Если (!GConfig->GetString( *SectionName, TEXT( "CrashReportReceiverIP" ), CrashReportReceiverIP, GEngineIni ))
29   Записывает в CrashReportReceiverIP значение TEXT("")
32 Если (!GConfig->GetString(*SectionName, TEXT("DataRouterUrl"), DataRouterUrl, GEngineIni))
34   Ветка препроцессора — #if defined CRC_DEFAULT_URL
35     Записывает в DataRouterUrl значение TEXT(CRC_DEFAULT_URL)
36     Ветка препроцессора — #else
37       Записывает в DataRouterUrl значение TEXT("")
41 Если (FEngineBuildSettings::IsInternalBuild())
43   Записывает в bAllowToBeContacted значение true
45 Иначе
45   Если (!GConfig->GetBool(*SectionName, TEXT("bAllowToBeContacted"), bAllowToBeContacted, GEngineIni ))
48     Если (bUnattended)
50       Записывает в bAllowToBeContacted значение true
54 Если (!GConfig->GetBool(*SectionName, TEXT("bHideAllowToBeContactedOption"), bHideAllowToBeContactedOption, GEngineIni))
56   Записывает в bHideAllowToBeContactedOption значение false
59 Если (!GConfig->GetBool(*SectionName, TEXT("bSendLogFile"), bSendLogFile, GEngineIni ))
62   Если (bUnattended)
64     Записывает в bSendLogFile значение true
68 Если (!GConfig->GetInt(*SectionName, TEXT("UserCommentSizeLimit"), UserCommentSizeLimit, GEngineIni))
70   Записывает в UserCommentSizeLimit значение 4000
73 Если (!GConfig->GetBool(*SectionName, TEXT("bHideLogFilesOption"), bHideLogFilesOption, GEngineIni))
75   Записывает в bHideLogFilesOption значение false
78 Если (!GConfig->GetBool(*SectionName, TEXT("bHideRestartOption"), bHideRestartOption, GEngineIni))
80   Записывает в bHideRestartOption значение false
83 Если (!GConfig->GetBool(*SectionName, TEXT("bIsAllowedToCloseWithoutSending"), bIsAllowedToCloseWithoutSending, GEngineIni))
86   Записывает в bIsAllowedToCloseWithoutSending значение true
89 Если (!GConfig->GetBool(*SectionName, TEXT("bIsAllowedToSendWithoutDetailedInfo"), bIsAllowedToSendWithoutDetailedInfo, GEngineIni))
91   Записывает в bIsAllowedToSendWithoutDetailedInfo значение true
94 Если (!GConfig->GetBool(*SectionName, TEXT("bShowEndpointInTooltip"), bShowEndpointInTooltip, GEngineIni))
96   Записывает в bShowEndpointInTooltip значение false
99 Если (!GConfig->GetString(*SectionName, TEXT("CompanyName"), CompanyName, GEngineIni))
101   Ветка препроцессора — #if defined(CRC_DEFAULT_COMPANY_NAME)
102     Записывает в CompanyName значение TEXT(CRC_DEFAULT_COMPANY_NAME)
103     Ветка препроцессора — #else
104       Записывает в CompanyName значение TEXT("")
108 Ветка препроцессора — #if PLATFORM_WINDOWS
109   Если (!GConfig->GetBool(*SectionName, TEXT("bIsAllowedToCopyFilesToClipboard"), bIsAllowedToCopyFilesToClipboard, GEngineIni))
111     Записывает в bIsAllowedToCopyFilesToClipboard значение false
115 Вызывает ReadFullCrashDumpConfigurations()
```

<a id="sym-1265674"></a>

## FCrashReportCoreConfig::SetAllowToBeContacted

Source/Runtime/CrashReportCore/Private/CrashReportCoreConfig.cpp, строка 118 · function

```
void FCrashReportCoreConfig::SetAllowToBeContacted(bool bNewValue)
```

AST · строки 118–122

```
120 Записывает в bAllowToBeContacted значение bNewValue
121 Вызывает GConfig->SetBool( *SectionName, TEXT( "bAllowToBeContacted" ), bAllowToBeContacted, GEngineIni )
```

<a id="sym-1265675"></a>

## FCrashReportCoreConfig::SetSendLogFile

Source/Runtime/CrashReportCore/Private/CrashReportCoreConfig.cpp, строка 124 · function

```
void FCrashReportCoreConfig::SetSendLogFile(bool bNewValue)
```

AST · строки 124–128

```
126 Записывает в bSendLogFile значение bNewValue
127 Вызывает GConfig->SetBool( *SectionName, TEXT( "bSendLogFile" ), bSendLogFile, GEngineIni )
```

<a id="sym-1265676"></a>

## FCrashReportCoreConfig::ApplyProjectOverrides

Source/Runtime/CrashReportCore/Private/CrashReportCoreConfig.cpp, строка 130 · function

```
void FCrashReportCoreConfig::ApplyProjectOverrides(const FString & ConfigFilePath)
```

AST с фрагментами · строки 130–139

```
132 Если (FPaths::FileExists(ConfigFilePath))
134   Вызывает UE_LOGF(CrashReportCoreLog, Display, "Applying project settings from '%ls'.", *ConfigFilePath)
135   Объявляет — FConfigFile ProjectConfig;
136   Вызывает ProjectConfig.Read(ConfigFilePath)
137   Вызывает SetProjectConfigOverrides(ProjectConfig)
```

<a id="sym-1265677"></a>

## FCrashReportCoreConfig::SetProjectConfigOverrides

Source/Runtime/CrashReportCore/Private/CrashReportCoreConfig.cpp, строка 141 · function

```
void FCrashReportCoreConfig::SetProjectConfigOverrides(const FConfigFile & InConfigFile)
```

AST · строки 141–170

```
143 Вызывает InConfigFile.GetString(*SectionName, TEXT("CrashReportClientVersion"), CrashReportClientVersion)
144 Вызывает InConfigFile.GetString(*SectionName, TEXT("CrashReportReceiverIP"), CrashReportReceiverIP)
145 Вызывает InConfigFile.GetString(*SectionName, TEXT("DataRouterUrl"), DataRouterUrl)
146 Вызывает InConfigFile.GetBool(*SectionName, TEXT("bAllowToBeContacted"), bAllowToBeContacted)
147 Вызывает InConfigFile.GetBool(*SectionName, TEXT("bHideAllowToBeContactedOption"), bHideAllowToBeContactedOption)
148 Вызывает InConfigFile.GetBool(*SectionName, TEXT( "bSendLogFile" ), bSendLogFile)
149 Вызывает InConfigFile.GetInt(*SectionName, TEXT("UserCommentSizeLimit"), UserCommentSizeLimit)
150 Вызывает InConfigFile.GetBool(*SectionName, TEXT("bHideLogFilesOption"), bHideLogFilesOption)
151 Вызывает InConfigFile.GetBool(*SectionName, TEXT("bHideRestartOption"), bHideRestartOption)
152 Вызывает InConfigFile.GetBool(*SectionName, TEXT("bIsAllowedToCloseWithoutSending"), bIsAllowedToCloseWithoutSending)
153 Вызывает InConfigFile.GetBool(*SectionName, TEXT("bIsAllowedToSendWithoutDetailedInfo"), bIsAllowedToSendWithoutDetailedInfo)
154 Вызывает InConfigFile.GetBool(*SectionName, TEXT("bShowEndpointInTooltip"), bShowEndpointInTooltip)
155 Вызывает InConfigFile.GetString(*SectionName, TEXT("CompanyName"), CompanyName)
156 Ветка препроцессора — #if PLATFORM_WINDOWS
157   Вызывает InConfigFile.GetBool(*SectionName, TEXT("bIsAllowedToCopyFilesToClipboard"), bIsAllowedToCopyFilesToClipboard)
160 Объявляет — bool bUnixSocketEnabled = false;
161 Вызывает InConfigFile.GetBool(*SectionName, TEXT("bUnixSocketEnabled"), bUnixSocketEnabled)
162 Если (bUnixSocketEnabled)
164   Объявляет — FString UnixSocketPath;
165   Вызывает InConfigFile.GetString(*SectionName, TEXT("DataRouterUnixSocketsPath"), UnixSocketPath)
166   Объявляет — FString UnixSocketName;
167   Вызывает InConfigFile.GetString(*SectionName, TEXT("DataRouterUnixSocket"), UnixSocketName)
168   Записывает в DataRouterUnixSocket значение UnixSocketPath / UnixSocketName
```

<a id="sym-1265678"></a>

## FCrashReportCoreConfig::GetFullCrashDumpLocationForBranch

Source/Runtime/CrashReportCore/Private/CrashReportCoreConfig.cpp, строка 172 · function

```
FString FCrashReportCoreConfig::GetFullCrashDumpLocationForBranch(const FString & BranchName) const
```

AST · строки 172–189

```
174 Перебор — for (const auto& It : FullCrashDumpConfigurations)
176   Объявляет — const bool bExactMatch = It.bExactMatch;
177   Объявляет — const FString IterBranch = It.BranchName.Replace(TEXT("+"), TEXT("/"));
178   Если (bExactMatch && BranchName == IterBranch)
180     Возвращает It.Location
182   Иначе
182     Если (!bExactMatch && BranchName.Contains(IterBranch))
184       Возвращает It.Location
188 Возвращает TEXT( "" )
```

<a id="sym-1265679"></a>

## FCrashReportCoreConfig::ReadFullCrashDumpConfigurations

Source/Runtime/CrashReportCore/Private/CrashReportCoreConfig.cpp, строка 191 · function

```
void FCrashReportCoreConfig::ReadFullCrashDumpConfigurations()
```

AST · строки 191–217

```
193 Объявляет — auto GetKey = [this](const TCHAR* KeyName) -> FString { FString Result; if (!GConfig->GetString( *SectionName, KeyName, Result, GEngineIni )) { return TEXT( "" ); } return MoveTemp(Result); };
203 Цикл — for (int32 NumEntries = 0;; ++NumEntries)
205   Объявляет — FString Branch = GetKey( *FString::Printf( TEXT( "FullCrashDump_%i_Branch" ), NumEntries ) );
206   Если (Branch.IsEmpty())
208     Выходит из ближайшего цикла или switch — break;
211   Объявляет — const FString NetworkLocation = GetKey( *FString::Printf( TEXT( "FullCrashDump_%i_Location" ), NumEntries ) );
212   Объявляет — const bool bExactMatch = !Branch.EndsWith( TEXT( "*" ) );
213   Вызывает Branch.ReplaceInline( TEXT( "*" ), TEXT( "" ) )
215   Вызывает FullCrashDumpConfigurations.Add( FFullCrashDumpEntry( Branch, NetworkLocation, bExactMatch ) )
```

<a id="sym-1265680"></a>

## FCrashReportCoreConfig::ReadFullCrashDumpConfigurations::__anon9394a4440102

Source/Runtime/CrashReportCore/Private/CrashReportCoreConfig.cpp, строка 194 · function

```
FString FCrashReportCoreConfig::ReadFullCrashDumpConfigurations::__anon9394a4440102(const TCHAR* KeyName)
```

Лямбда AST · строки 194–201

```
193 Захват лямбды — [this]
195 Объявляет — FString Result;
196 Если (!GConfig->GetString( *SectionName, KeyName, Result, GEngineIni ))
198   Возвращает TEXT( "" )
200 Возвращает MoveTemp(Result)
```

<a id="sym-1265681"></a>

## FCrashReportCoreConfig::PrintSettingsToLog

Source/Runtime/CrashReportCore/Private/CrashReportCoreConfig.cpp, строка 219 · function

```
void FCrashReportCoreConfig::PrintSettingsToLog() const
```

AST · строки 219–242

```
221 Вызывает UE_LOGF(CrashReportCoreLog, Log, "CrashReportClientVersion=%ls", *CrashReportClientVersion)
222 Если (CrashReportReceiverIP.IsEmpty())
224   Вызывает UE_LOGF(CrashReportCoreLog, Log, "CrashReportReceiver disabled")
226 Иначе
228   Вызывает UE_LOGF(CrashReportCoreLog, Log, "CrashReportReceiverIP: %ls", *CrashReportReceiverIP)
230 Если (DataRouterUrl.IsEmpty())
232   Вызывает UE_LOGF(CrashReportCoreLog, Log, "DataRouter disabled")
234 Иначе
236   Вызывает UE_LOGF(CrashReportCoreLog, Log, "DataRouterUrl: %ls", *DataRouterUrl)
238 Перебор — for (auto Location : FullCrashDumpConfigurations)
240   Вызывает UE_LOGF( CrashReportCoreLog, Log, "FullCrashDump: %ls, NetworkLocation: %ls, bExactMatch:%i", *Location.BranchName, *Location.Location, Location.bExactMatch)
```

<a id="sym-1265682"></a>

## IMPLEMENT_MODULE

Source/Runtime/CrashReportCore/Private/CrashReportCoreModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FCrashReportCoreModule,CrashReportCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1265683"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CrashReportCore/Private/CrashReportCoreModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(CrashReportCoreLog)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1265684"></a>

## FCrashReportCoreModule::StartupModule

Source/Runtime/CrashReportCore/Private/CrashReportCoreModule.cpp, строка 10 · function

```
void FCrashReportCoreModule::StartupModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-1265685"></a>

## FCrashReportCoreModule::ShutdownModule

Source/Runtime/CrashReportCore/Private/CrashReportCoreModule.cpp, строка 14 · function

```
void FCrashReportCoreModule::ShutdownModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-1265686"></a>

## FCrashReportCoreUnattended::FCrashReportCoreUnattended

Source/Runtime/CrashReportCore/Private/CrashReportCoreUnattended.cpp, строка 9 · function

```
FCrashReportCoreUnattended::FCrashReportCoreUnattended(FPlatformErrorReport & InErrorReport,bool InExitWhenComplete)
```

AST · строки 9–25

```
10 Инициализирует — : ReceiverUploader(FCrashReportCoreConfig::Get().GetReceiverAddress()) , DataRouterUploader(FCrashReportCoreConfig::Get().GetDataRouterURL(), FCrashReportCoreConfig::Get().GetDataRouterUnixSocket()) , ErrorReport(InErrorReport) , bUploadComplete(false) , bExitWhenComplete(InExitWhenComplete)
16 Вызывает ErrorReport.TryReadDiagnosticsFile()
19 Вызывает ErrorReport.DiagnoseReport()
22 Вызывает ErrorReport.SetPrimaryCrashProperties( *FPrimaryCrashProperties::Get() )
24 Вызывает StartTicker()
```

<a id="sym-1265687"></a>

## FCrashReportCoreUnattended::Tick

Source/Runtime/CrashReportCore/Private/CrashReportCoreUnattended.cpp, строка 27 · function

```
bool FCrashReportCoreUnattended::Tick(float UnusedDeltaTime)
```

AST · строки 27–72

```
29 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCrashReportClientUnattended_Tick)
31 Если (!FCrashUploadBase::IsInitialized())
33   Вызывает FCrashUploadBase::StaticInitialize(ErrorReport)
36 Если (ReceiverUploader.IsEnabled())
38   Если (!ReceiverUploader.IsUploadCalled())
41     Вызывает ReceiverUploader.BeginUpload(ErrorReport)
46   Если (!ReceiverUploader.IsFinished())
49     Возвращает true
53 Если (DataRouterUploader.IsEnabled())
55   Если (!DataRouterUploader.IsUploadCalled())
58     Вызывает DataRouterUploader.BeginUpload(ErrorReport)
63   Если (!DataRouterUploader.IsFinished())
66     Возвращает true
70 Записывает в bUploadComplete значение true
71 Возвращает false
```

<a id="sym-1265688"></a>

## FCrashReportCoreUnattended::StartTicker

Source/Runtime/CrashReportCore/Private/CrashReportCoreUnattended.cpp, строка 74 · function

```
void FCrashReportCoreUnattended::StartTicker()
```

AST · строки 74–77

```
76 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FCrashReportCoreUnattended::Tick), 1.f)
```

<a id="sym-1265689"></a>

## FunctorDirectoryVisitor::Visit

Source/Runtime/CrashReportCore/Private/CrashReportUtil.h, строка 22 · function

```
bool FunctorDirectoryVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

Возвращает результат Functor с аргументами FilenameOrDirectory, bIsDirectory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает Functor(FilenameOrDirectory, bIsDirectory)
```

<a id="sym-1265690"></a>

## FunctorDirectoryVisitor::FunctorDirectoryVisitor

Source/Runtime/CrashReportCore/Private/CrashReportUtil.h, строка 30 · function

```
FunctorDirectoryVisitor::FunctorDirectoryVisitor(FunctorType && FunctorInstance)
```

AST · строки 30–33

```
31 Инициализирует — : Functor(MoveTemp(FunctorInstance))
32 Пустое тело функции.
```

<a id="sym-1265691"></a>

## MakeDirectoryVisitor

Source/Runtime/CrashReportCore/Private/CrashReportUtil.h, строка 46 · function

```
FunctorDirectoryVisitor<Functor> MakeDirectoryVisitor(Functor && FunctorInstance)
```

AST · строки 46–49

```
48 Возвращает FunctorDirectoryVisitor<Functor>(MoveTemp(FunctorInstance))
```

<a id="sym-1265692"></a>

## FCompressedCrashFile::FCompressedCrashFile

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 53 · function

```
FCompressedCrashFile::FCompressedCrashFile(int32 InCurrentFileIndex,const FString & InFilename,const TArray<uint8> & InFiledata)
```

AST · строки 53–58

```
54 Инициализирует — : CurrentFileIndex(InCurrentFileIndex) , Filename(InFilename) , Filedata(InFiledata)
57 Пустое тело функции.
```

<a id="sym-1265693"></a>

## operator <<

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 61 · function

```
FArchive & operator <<(FArchive & Ar,FCompressedCrashFile & Data)
```

Границы Ctags · строки 61–67

```
63 Операция — Ar << Data.CurrentFileIndex
64 Вызывает Data.Filename.SerializeAsANSICharArray(Ar, 260)
65 Операция — Ar << Data.Filedata
66 Возвращает Ar
```

<a id="sym-1265694"></a>

## operator <<

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 78 · function

```
FArchive & operator <<(FArchive & Ar,FCompressedHeader & Data)
```

Границы Ctags · строки 78–90

```
82 Объявляет — uint8 Version[] = {'C', 'R', '1'};
83 Вызывает Ar.Serialize(Version, sizeof(Version))
85 Вызывает Data.DirectoryName.SerializeAsANSICharArray(Ar, 260)
86 Вызывает Data.FileName.SerializeAsANSICharArray(Ar, 260)
87 Операция — Ar << Data.UncompressedSize
88 Операция — Ar << Data.FileCount
89 Возвращает Ar
```

<a id="sym-1265695"></a>

## FCrashUploadBase::FCrashUploadBase

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 105 · function

```
FCrashUploadBase::FCrashUploadBase()
```

AST · строки 105–112

```
106 Инициализирует — : bUploadCalled(false) , State(EUploadState::NotSet) , PauseState(EUploadState::Ready) , PendingReportDirectoryIndex(0)
110 Пустое тело функции.
```

<a id="sym-1265696"></a>

## FCrashUploadBase::~FCrashUploadBase

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 114 · function

```
FCrashUploadBase::~FCrashUploadBase()
```

AST · строки 114–117

```
116 Вызывает UE_LOGF(CrashReportCoreLog, Log, "Final state (Receiver) = %ls", ToString(State))
```

<a id="sym-1265697"></a>

## FCrashUploadBase::StaticInitialize

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 119 · function

```
void FCrashUploadBase::StaticInitialize(const FPlatformErrorReport & PlatformErrorReport)
```

AST · строки 119–126

```
121 Объявляет — FPendingReports PendingReports;
123 Записывает в PendingReportDirectories значение PendingReports.GetReportDirectories()
124 Вызывает PendingReports.Clear()
125 Вызывает PendingReports.Save()
```

<a id="sym-1265698"></a>

## FCrashUploadBase::StaticShutdown

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 128 · function

```
void FCrashUploadBase::StaticShutdown()
```

AST · строки 128–137

```
131 Объявляет — FPendingReports ReportsForNextTime;
132 Перебор — for (const FString& FailedReport : FailedReportDirectories)
134   Вызывает ReportsForNextTime.Add(FailedReport)
136 Вызывает ReportsForNextTime.Save()
```

<a id="sym-1265699"></a>

## FCrashUploadBase::CompressData

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 139 · function

```
bool FCrashUploadBase::CompressData(const TArray<FString> & InPendingFiles,FCompressedData & OutCompressedData,TArray<uint8> & OutPostData,FCompressedHeader * OptionalHeader)
```

AST · строки 139–268

```
141 Вызывает UE_LOGF(CrashReportCoreLog, Log, "CompressAndSendData have %d pending files", InPendingFiles.Num())
144 Объявляет — const int32 BufferSize = 32 * 1024 * 1024;
146 Объявляет — TArray<uint8> UncompressedData;
147 Вызывает UncompressedData.Reserve(BufferSize)
148 Объявляет — FMemoryWriter MemoryWriter(UncompressedData, false, true);
150 Если (OptionalHeader != nullptr)
153   Операция — MemoryWriter << *OptionalHeader
156 Объявляет — int32 CurrentFileIndex = 0;
158 Объявляет — const FString FullCrashDumpLocation = FPrimaryCrashProperties::Get()->FullCrashDumpLocation.AsString();
160 Объявляет — bool bIsFullDumpCrash = (FPrimaryCrashProperties::Get()->CrashDumpMode == ECrashDumpMode::FullDump || FPrimaryCrashProperties::Get()->CrashDumpMode == ECrashDumpMode::FullDumpAlways) && FPrimaryCrashProperties::Get()->CrashVersion >= ECrashDescVersions::VER_3_CrashContext;
165 Перебор — for (const FString& PathOfFileToUpload : InPendingFiles)
167   Объявляет — const FString Filename = FPaths::GetCleanFilename(PathOfFileToUpload);
169   Объявляет — const bool bIsFullDumpFile = Filename == FGenericCrashContext::UEMinidumpName && bIsFullDumpCrash;
170   Объявляет — const bool bValidFullDumpForCopy = bIsFullDumpFile && !FullCrashDumpLocation.IsEmpty();
172   Если (bIsFullDumpFile)
174     Если (bValidFullDumpForCopy)
176       Объявляет — const FString DestinationPath = FullCrashDumpLocation / FGenericCrashContext::UEMinidumpName;
177       Объявляет — const bool bCreated = IFileManager::Get().MakeDirectory(*FullCrashDumpLocation, true);
178       Если (!bCreated)
180         Вызывает UE_LOGF(CrashReportCoreLog, Error, "Couldn't create directory for full crash dump %ls", *DestinationPath)
182       Иначе
184         Вызывает UE_LOGF(CrashReportCoreLog, Warning, "Copying full crash minidump to %ls", *DestinationPath)
185         Вызывает IFileManager::Get().Copy(*DestinationPath, *PathOfFileToUpload, false)
189     Вызывает UE_LOGF(CrashReportCoreLog, Log, "Skipping upload of full crash dump")
190     Переходит к следующей итерации — continue;
193   Если (!FFileHelper::LoadFileToArray(OutPostData, *PathOfFileToUpload))
195     Вызывает UE_LOGF(CrashReportCoreLog, Warning, "Failed to load crash report file")
196     Переходит к следующей итерации — continue;
199   Объявляет — const bool bSkipLogFile = !FCrashReportCoreConfig::Get().GetSendLogFile() && PathOfFileToUpload.EndsWith(TEXT(".log"));
200   Если (bSkipLogFile)
202     Вызывает UE_LOGF(CrashReportCoreLog, Warning, "Skipping the %ls", *Filename)
203     Переходит к следующей итерации — continue;
217   Объявляет — const bool bSkipWERFile = PathOfFileToUpload.Contains(TEXT("Report.wer"));
218   Если (bSkipWERFile)
220     Вызывает UE_LOGF(CrashReportCoreLog, Warning, "Skipping the %ls", *Filename)
221     Переходит к следующей итерации — continue;
234   Вызывает UE_LOGF(CrashReportCoreLog, Log, "CompressAndSendData compressing %d bytes ('%ls')", OutPostData.Num(), *PathOfFileToUpload)
236   Объявляет — FCompressedCrashFile FileToCompress(CurrentFileIndex, Filename, OutPostData);
237   Операция — CurrentFileIndex++
239   Операция — MemoryWriter << FileToCompress
242 Если (OptionalHeader != nullptr)
244   Объявляет — FMemoryWriter MemoryHeaderWriter(UncompressedData);
246   Записывает в OptionalHeader->UncompressedSize значение UncompressedData.Num()
247   Записывает в OptionalHeader->FileCount значение CurrentFileIndex
249   Операция — MemoryHeaderWriter << *OptionalHeader
252 Объявляет — int UncompressedSize = UncompressedData.Num();
254 Объявляет — TArray<uint8> CompressedDataRaw;
255 Вызывает CompressedDataRaw.AddUninitialized(UncompressedSize)
257 Записывает в OutCompressedData.FileCount значение CurrentFileIndex
258 Записывает в OutCompressedData.CompressedSize значение UncompressedSize
259 Записывает в OutCompressedData.UncompressedSize значение UncompressedSize
260 Объявляет — const bool bResult = FCompression::CompressMemory(NAME_Zlib, CompressedDataRaw.GetData(), OutCompressedData.CompressedSize, UncompressedData.GetData(), OutCompressedData.UncompressedSize);
261 Если (bResult)
264   Вызывает OutCompressedData.Data.Append(CompressedDataRaw.GetData(), OutCompressedData.CompressedSize)
267 Возвращает bResult
```

<a id="sym-1265700"></a>

## FCrashUploadBase::ToString

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 270 · function

```
const TCHAR * FCrashUploadBase::ToString(EUploadState::Type State)
```

AST · строки 270–312

```
272 Выбор ветви — switch (State)
274   Ветка EUploadState::PingingServer
275     Возвращает TEXT("PingingServer")
277   Ветка EUploadState::Ready
278     Возвращает TEXT("Ready")
280   Ветка EUploadState::CheckingReport
281     Возвращает TEXT("CheckingReport")
283   Ветка EUploadState::CheckingReportDetail
284     Возвращает TEXT("CheckingReportDetail")
286   Ветка EUploadState::CompressAndSendData
287     Возвращает TEXT("SendingFiles")
289   Ветка EUploadState::WaitingToPostReportComplete
290     Возвращает TEXT("WaitingToPostReportComplete")
292   Ветка EUploadState::PostingReportComplete
293     Возвращает TEXT("PostingReportComplete")
295   Ветка EUploadState::Finished
296     Возвращает TEXT("Finished")
298   Ветка EUploadState::ServerNotAvailable
299     Возвращает TEXT("ServerNotAvailable")
301   Ветка EUploadState::UploadError
302     Возвращает TEXT("UploadError")
304   Ветка EUploadState::Cancelled
305     Возвращает TEXT("Cancelled")
307   Ветка default
308     Выходит из ближайшего цикла или switch — break;
311 Возвращает TEXT("Unknown UploadState value")
```

<a id="sym-1265701"></a>

## FCrashUploadBase::SetCurrentState

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 314 · function

```
void FCrashUploadBase::SetCurrentState(EUploadState::Type InState)
```

AST · строки 314–344

```
316 Если (State == EUploadState::NotSet)
318   Вызывает UE_LOGF(CrashReportCoreLog, Log, "Initial state = %ls", ToString(State))
320 Иначе
322   Вызывает UE_LOGF(CrashReportCoreLog, Log, "State change from %ls to %ls", ToString(State), ToString(InState))
325 Записывает в State значение InState
327 Выбор ветви — switch (State)
329   Ветка default
330     Выходит из ближайшего цикла или switch — break;
332   Ветка EUploadState::PingingServer
333     Записывает в UploadStateText значение LOCTEXT("PingingServer", "Pinging server")
334     Выходит из ближайшего цикла или switch — break;
336   Ветка EUploadState::Ready
337     Записывает в UploadStateText значение LOCTEXT("UploaderReady", "Ready to send to server")
338     Выходит из ближайшего цикла или switch — break;
340   Ветка EUploadState::ServerNotAvailable
341     Записывает в UploadStateText значение LOCTEXT("ServerNotAvailable", "Server not available - report will be stored for later upload")
342     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1265702"></a>

## FCrashUploadBase::AddReportToFailedList

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 346 · function

```
void FCrashUploadBase::AddReportToFailedList() const
```

AST · строки 346–352

```
348 Если (PendingFiles.Num() > 0)
350   Вызывает FailedReportDirectories.AddUnique(ErrorReport.GetReportDirectory())
```

<a id="sym-1265703"></a>

## FCrashUploadBase::CleanCrashReportDirectory

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 354 · function

```
void FCrashUploadBase::CleanCrashReportDirectory(const FString & CrashReportDirectory)
```

AST · строки 354–369

```
357 Если (FParse::Param(FCommandLine::Get(), TEXT("CleanCrashReports")))
360   Объявляет — FString NormalizedReportDirectory = CrashReportDirectory;
361   Вызывает FPaths::NormalizeDirectoryName(NormalizedReportDirectory)
362   Если (NormalizedReportDirectory.Contains(TEXT("/Saved/Crashes/")))
364     Вызывает UE_LOGF(CrashReportCoreLog, Log, "Removing crash report directory %ls", *CrashReportDirectory)
365     Объявляет — IFileManager& FileManager = IFileManager::Get();
366     Вызывает FileManager.DeleteDirectory(*CrashReportDirectory, false, true)
```

<a id="sym-1265704"></a>

## FCrashUploadToReceiver::FCrashUploadToReceiver

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 374 · function

```
FCrashUploadToReceiver::FCrashUploadToReceiver(const FString & InReceiverAddress)
```

AST · строки 374–386

```
375 Инициализирует — : UrlPrefix(InReceiverAddress.IsEmpty() ? TEXT("") : InReceiverAddress / TEXT("CrashReporter"))
377 Если (!UrlPrefix.IsEmpty())
380   Вызывает SendPingRequest()
382 Иначе
384   Вызывает SetCurrentState(EUploadState::Disabled)
```

<a id="sym-1265705"></a>

## FCrashUploadToReceiver::~FCrashUploadToReceiver

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 388 · function

```
FCrashUploadToReceiver::~FCrashUploadToReceiver()
```

AST · строки 388–390

```
389 Пустое тело функции.
```

<a id="sym-1265706"></a>

## FCrashUploadToReceiver::PingTimeout

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 392 · function

```
bool FCrashUploadToReceiver::PingTimeout(float DeltaTime)
```

AST · строки 392–409

```
394 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCrashUploadToReceiver_PingTimeout)
396 Если (EUploadState::PingingServer == State)
398   Вызывает SetCurrentState(EUploadState::ServerNotAvailable)
401   Если (PauseState > EUploadState::Ready)
403     Вызывает AddReportToFailedList()
408 Возвращает false
```

<a id="sym-1265707"></a>

## FCrashUploadToReceiver::BeginUpload

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 411 · function

```
void FCrashUploadToReceiver::BeginUpload(const FPlatformErrorReport & PlatformErrorReport)
```

AST · строки 411–428

```
413 Записывает в bUploadCalled значение true
415 Записывает в ErrorReport значение PlatformErrorReport
416 Записывает в PendingFiles значение FPlatformErrorReport( ErrorReport.GetReportDirectory() ).GetFilesToUpload()
417 Вызывает UE_LOGF(CrashReportCoreLog, Log, "Got %d pending files to upload from '%ls'", PendingFiles.Num(), *ErrorReport.GetReportDirectoryLeafName())
419 Записывает в PauseState значение EUploadState::Finished
420 Если (State == EUploadState::Ready)
422   Вызывает BeginUploadImpl()
424 Иначе
424   Если (State == EUploadState::ServerNotAvailable)
426     Вызывает AddReportToFailedList()
```

<a id="sym-1265708"></a>

## FCrashUploadToReceiver::SendCheckReportRequest

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 430 · function

```
bool FCrashUploadToReceiver::SendCheckReportRequest()
```

AST · строки 430–470

```
432 Объявляет — FString XMLString;
434 Объявляет — auto Request = CreateHttpRequest();
435 Если (State == EUploadState::CheckingReport)
437   Ветка препроцессора — #if PRIMARY_UPLOAD_RECEIVER
439     Вызывает FPrimaryCrashProperties::Get()->SendPreUploadAnalytics()
441   Вызывает AssignReportIdToPostDataBuffer()
442   Вызывает Request->SetURL(UrlPrefix / TEXT("CheckReport"))
443   Вызывает Request->SetHeader(TEXT("Content-Type"), TEXT("text/plain; charset=us-ascii"))
445   Вызывает UE_LOGF( CrashReportCoreLog, Log, "Sending HTTP request: %ls", *Request->GetURL() )
447 Иначе
450   Вызывает ErrorReport.LoadWindowsReportXmlFile( XMLString )
453   Объявляет — FTCHARToUTF8 Converter( (const TCHAR*)*XMLString, XMLString.Len() );
454   Объявляет — const int32 Length = Converter.Length();
455   Вызывает PostData.Reset( Length )
456   Вызывает PostData.AddUninitialized( Length )
457   Вызывает CopyAssignItems( (ANSICHAR*)PostData.GetData(), Converter.Get(), Length )
459   Вызывает Request->SetURL(UrlPrefix / TEXT("CheckReportDetail"))
460   Вызывает Request->SetHeader(TEXT("Content-Type"), TEXT("text/plain; charset=utf-8"))
462   Вызывает UE_LOGF( CrashReportCoreLog, Log, "Sending HTTP request: %ls", *Request->GetURL() )
465 Вызывает UE_LOGF( CrashReportCoreLog, Log, "PostData Num: %i", PostData.Num() )
466 Вызывает Request->SetVerb(TEXT("POST"))
467 Вызывает Request->SetContent(PostData)
469 Возвращает Request->ProcessRequest()
```

<a id="sym-1265709"></a>

## FCrashUploadToReceiver::CompressAndSendData

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 472 · function

```
void FCrashUploadToReceiver::CompressAndSendData()
```

AST · строки 472–509

```
474 Объявляет — FCompressedData CompressedData;
475 Если (!CompressData(PendingFiles, CompressedData, PostData))
477   Вызывает UE_LOGF(CrashReportCoreLog, Warning, "Couldn't compress the crash report files")
478   Вызывает SetCurrentState(EUploadState::Cancelled)
479   Завершает вызов без значения
482 Вызывает PendingFiles.Empty()
484 Объявляет — const FString Filename = ErrorReport.GetReportDirectoryLeafName() + TEXT(".uecrash");
487 Объявляет — auto Request = CreateHttpRequest();
488 Вызывает Request->SetVerb(TEXT("POST"))
489 Вызывает Request->SetHeader(TEXT("Content-Type"), TEXT("application/octet-stream"))
490 Вызывает Request->SetURL(UrlPrefix / TEXT("UploadReportFile"))
491 Вызывает Request->SetContent(CompressedData.Data)
492 Вызывает Request->SetHeader(TEXT("DirectoryName"), *ErrorReport.GetReportDirectoryLeafName())
493 Вызывает Request->SetHeader(TEXT("FileName"), Filename)
494 Вызывает Request->SetHeader(TEXT("FileLength"), TTypeToString<int32>::ToString(CompressedData.Data.Num()) )
495 Вызывает Request->SetHeader(TEXT("CompressedSize"), TTypeToString<int32>::ToString(CompressedData.CompressedSize) )
496 Вызывает Request->SetHeader(TEXT("UncompressedSize"), TTypeToString<int32>::ToString(CompressedData.UncompressedSize) )
497 Вызывает Request->SetHeader(TEXT("NumberOfFiles"), TTypeToString<int32>::ToString(CompressedData.FileCount) )
498 Вызывает UE_LOGF( CrashReportCoreLog, Log, "Sending HTTP request: %ls, Payload size: %d", *Request->GetURL(), CompressedData.Data.Num())
500 Если (Request->ProcessRequest())
502   Завершает вызов без значения
504 Иначе
506   Вызывает UE_LOGF(CrashReportCoreLog, Warning, "Failed to send file upload request")
507   Вызывает SetCurrentState(EUploadState::Cancelled)
```

<a id="sym-1265710"></a>

## FCrashUploadToReceiver::AssignReportIdToPostDataBuffer

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 511 · function

```
void FCrashUploadToReceiver::AssignReportIdToPostDataBuffer()
```

AST · строки 511–520

```
513 Объявляет — FString ReportDirectoryName = *ErrorReport.GetReportDirectoryLeafName();
514 Объявляет — const int32 DirectoryNameLength = ReportDirectoryName.Len();
515 Вызывает PostData.SetNum(DirectoryNameLength)
516 Цикл — for (int32 Index = 0; Index != DirectoryNameLength; ++Index)
518   Записывает в PostData[Index] значение ReportDirectoryName[Index]
```

<a id="sym-1265711"></a>

## FCrashUploadToReceiver::PostReportComplete

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 522 · function

```
void FCrashUploadToReceiver::PostReportComplete()
```

AST · строки 522–552

```
524 Если (PauseState == EUploadState::PostingReportComplete)
527   Вызывает SetCurrentState(EUploadState::WaitingToPostReportComplete)
528   Завершает вызов без значения
531 Вызывает AssignReportIdToPostDataBuffer()
533 Объявляет — auto Request = CreateHttpRequest();
534 Вызывает Request->SetVerb( TEXT( "POST" ) )
535 Вызывает Request->SetURL(UrlPrefix / TEXT("UploadComplete"))
536 Вызывает Request->SetHeader( TEXT( "Content-Type" ), TEXT( "text/plain; charset=us-ascii" ) )
537 Вызывает Request->SetContent(PostData)
538 Вызывает UE_LOGF( CrashReportCoreLog, Log, "Sending HTTP request: %ls, Payload size: %d", *Request->GetURL(), PostData.Num())
540 Если (Request->ProcessRequest())
542   Ветка препроцессора — #if PRIMARY_UPLOAD_RECEIVER
544     Вызывает FPrimaryCrashProperties::Get()->SendPostUploadAnalytics(0.0, false, 0, 0)
546   Вызывает SetCurrentState(EUploadState::PostingReportComplete)
548 Иначе
550   Вызывает CheckPendingReportsForFilesToUpload()
```

<a id="sym-1265712"></a>

## FCrashUploadToReceiver::OnProcessRequestComplete

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 554 · function

```
void FCrashUploadToReceiver::OnProcessRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 554–625

```
556 Вызывает UE_LOGF(CrashReportCoreLog, Log, "OnProcessRequestComplete(), State=%ls bSucceeded=%i", ToString(State), (int32)bSucceeded )
557 Выбор ветви — switch (State)
559   Ветка default
561     Выходит из ближайшего цикла или switch — break;
563   Ветка EUploadState::PingingServer
564     Если (bSucceeded)
566       Вызывает OnPingSuccess()
568     Иначе
570       Вызывает PingTimeout(0)
572     Выходит из ближайшего цикла или switch — break;
574   Ветка EUploadState::CheckingReport
575   Ветка EUploadState::CheckingReportDetail
577     Объявляет — bool bCheckedOkay = false;
579     Если (!bSucceeded || !ParseServerResponse(HttpResponse, bCheckedOkay))
581       Если (!bSucceeded)
583         Вызывает UE_LOGF(CrashReportCoreLog, Warning, "Request to server failed")
585       Иначе
587         Вызывает UE_LOGF(CrashReportCoreLog, Warning, "Did not get a valid server response.")
591       Вызывает AddReportToFailedList()
592       Вызывает CheckPendingReportsForFilesToUpload()
594     Иначе
594       Если (!bCheckedOkay)
597         Вызывает UE_LOGF(CrashReportCoreLog, Warning, "Did not get a valid server response.")
598         Вызывает CheckPendingReportsForFilesToUpload()
600       Иначе
602         Вызывает SetCurrentState(EUploadState::CompressAndSendData)
603         Вызывает CompressAndSendData()
606     Выходит из ближайшего цикла или switch — break;
608   Ветка EUploadState::CompressAndSendData
609     Если (!bSucceeded)
611       Вызывает UE_LOGF(CrashReportCoreLog, Warning, "File upload failed to receiver")
612       Вызывает AddReportToFailedList()
613       Вызывает SetCurrentState(EUploadState::Cancelled)
615     Иначе
617       Вызывает PostReportComplete()
619     Выходит из ближайшего цикла или switch — break;
621   Ветка EUploadState::PostingReportComplete
622     Вызывает CheckPendingReportsForFilesToUpload()
623     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1265713"></a>

## FCrashUploadToReceiver::OnPingSuccess

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 627 · function

```
void FCrashUploadToReceiver::OnPingSuccess()
```

AST · строки 627–638

```
629 Если (PauseState > EUploadState::Ready)
631   Вызывает BeginUploadImpl()
633 Иначе
636   Вызывает SetCurrentState(EUploadState::Ready)
```

<a id="sym-1265714"></a>

## FCrashUploadToReceiver::CheckPendingReportsForFilesToUpload

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 640 · function

```
void FCrashUploadToReceiver::CheckPendingReportsForFilesToUpload()
```

AST · строки 640–658

```
642 Вызывает SetCurrentState(EUploadState::CheckingReport)
644 Цикл — for (; PendingReportDirectoryIndex < PendingReportDirectories.Num(); PendingReportDirectoryIndex++)
646   Записывает в ErrorReport значение FPlatformErrorReport(PendingReportDirectories[PendingReportDirectoryIndex])
647   Записывает в PendingFiles значение ErrorReport.GetFilesToUpload()
649   Если (PendingFiles.Num() > 0 && SendCheckReportRequest())
651     Завершает вызов без значения
656 Вызывает UE_LOGF(CrashReportCoreLog, Log, "All uploads done")
657 Вызывает SetCurrentState(EUploadState::Finished)
```

<a id="sym-1265715"></a>

## FCrashUploadToReceiver::BeginUploadImpl

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 660 · function

```
void FCrashUploadToReceiver::BeginUploadImpl()
```

AST · строки 660–667

```
662 Вызывает SetCurrentState(EUploadState::CheckingReport)
663 Если (!SendCheckReportRequest())
665   Вызывает CheckPendingReportsForFilesToUpload()
```

<a id="sym-1265716"></a>

## FCrashUploadToReceiver::CreateHttpRequest

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 669 · function

```
TSharedRef<IHttpRequest,ESPMode::ThreadSafe> FCrashUploadToReceiver::CreateHttpRequest()
```

AST · строки 669–674

```
671 Объявляет — auto Request = FHttpModule::Get().CreateRequest();
672 Вызывает Request->OnProcessRequestComplete().BindRaw(this, &FCrashUploadToReceiver::OnProcessRequestComplete)
673 Возвращает Request
```

<a id="sym-1265717"></a>

## FCrashUploadToReceiver::SendPingRequest

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 676 · function

```
void FCrashUploadToReceiver::SendPingRequest()
```

AST · строки 676–693

```
678 Вызывает SetCurrentState(EUploadState::PingingServer)
680 Объявляет — auto Request = CreateHttpRequest();
681 Вызывает Request->SetVerb(TEXT("GET"))
682 Вызывает Request->SetURL(UrlPrefix / TEXT("Ping"))
683 Вызывает UE_LOGF( CrashReportCoreLog, Log, "Sending HTTP request: %ls", *Request->GetURL() )
685 Если (Request->ProcessRequest())
687   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FCrashUploadToReceiver::PingTimeout), CrashUploadDefs::PingTimeoutSeconds)
689 Иначе
691   Вызывает PingTimeout(0)
```

<a id="sym-1265718"></a>

## FCrashUploadToReceiver::ParseServerResponse

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 695 · function

```
bool FCrashUploadToReceiver::ParseServerResponse(FHttpResponsePtr Response,bool & OutValidReport)
```

AST · строки 695–719

```
697 Если (!Response.IsValid())
699   Возвращает false
702 Объявляет — FXmlFile ParsedResponse(FString("<Root>") + Response->GetContentAsString() + TEXT("</Root>"), EConstructMethod::ConstructFromBuffer);
703 Вызывает UE_LOGF(CrashReportCoreLog, Log, "Response->GetContentAsString(): '%ls'", *Response->GetContentAsString())
704 Если (!ParsedResponse.IsValid())
706   Вызывает UE_LOGF(CrashReportCoreLog, Log, "Invalid response!")
707   Записывает в OutValidReport значение false
708   Возвращает false
710 Если (auto ResultNode = ParsedResponse.GetRootNode()->FindChildNode(TEXT("CrashReporterResult")))
712   Вызывает UE_LOGF(CrashReportCoreLog, Log, "ResultNode->GetAttribute(TEXT(\"bSuccess\")) = %ls", *ResultNode->GetAttribute(TEXT("bSuccess")))
713   Записывает в OutValidReport значение ResultNode->GetAttribute(TEXT("bSuccess")) == TEXT("true")
714   Возвращает true
716 Вызывает UE_LOGF(CrashReportCoreLog, Log, "Could not find CrashReporterResult")
717 Записывает в OutValidReport значение false
718 Возвращает false
```

<a id="sym-1265719"></a>

## FCrashUploadToDataRouter::FCrashUploadToDataRouter

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 724 · function

```
FCrashUploadToDataRouter::FCrashUploadToDataRouter(const FString & InDataRouterUrl,const FString & InOptionalDataRouterUnixSocket)
```

AST · строки 724–742

```
725 Инициализирует — : DataRouterUrl(InDataRouterUrl) , DataRouterUnixSocket(InOptionalDataRouterUnixSocket) , Timer(Duration)
729 Если (!DataRouterUrl.IsEmpty())
731   Вызывает SetCurrentState(EUploadState::Ready)
733 Иначе
735   Вызывает SetCurrentState(EUploadState::Disabled)
738 Ветка препроцессора — #if PRIMARY_UPLOAD_DATAROUTER
740   Вызывает FPrimaryCrashProperties::Get()->SendPreUploadAnalytics()
```

<a id="sym-1265720"></a>

## FCrashUploadToDataRouter::~FCrashUploadToDataRouter

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 744 · function

```
FCrashUploadToDataRouter::~FCrashUploadToDataRouter()
```

AST · строки 744–751

```
746 Вызывает Timer.Stop()
747 Ветка препроцессора — #if PRIMARY_UPLOAD_DATAROUTER
749   Вызывает FPrimaryCrashProperties::Get()->SendPostUploadAnalytics(Duration, bResult, ResponseCode, PayloadSize, ReportCount)
```

<a id="sym-1265721"></a>

## FCrashUploadToDataRouter::BeginUpload

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 753 · function

```
void FCrashUploadToDataRouter::BeginUpload(const FPlatformErrorReport & PlatformErrorReport)
```

AST · строки 753–769

```
755 Записывает в bUploadCalled значение true
757 Вызывает Timer.Start()
759 Записывает в ErrorReport значение PlatformErrorReport
760 Записывает в PendingFiles значение FPlatformErrorReport(ErrorReport.GetReportDirectory()).GetFilesToUpload()
761 Вызывает UE_LOGF(CrashReportCoreLog, Log, "Got %d pending files to upload from '%ls'", PendingFiles.Num(), *ErrorReport.GetReportDirectoryLeafName())
763 Записывает в PauseState значение EUploadState::Finished
764 Если (State == EUploadState::Ready)
766   Вызывает SetCurrentState(EUploadState::CompressAndSendData)
767   Вызывает CompressAndSendData()
```

<a id="sym-1265722"></a>

## FCrashUploadToDataRouter::BeginUploadOptionalAttachments

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 771 · function

```
void FCrashUploadToDataRouter::BeginUploadOptionalAttachments(const FPlatformErrorReport & PlatformErrorReport)
```

AST · строки 771–784

```
773 Записывает в ErrorReport значение PlatformErrorReport
774 Записывает в PendingFiles значение FPlatformErrorReport(ErrorReport.GetReportDirectory()).GetOptionalAttachmentsToUpload()
775 Вызывает UE_LOGF(CrashReportCoreLog, Log, "Got %d pending optional attachment files to upload", PendingFiles.Num())
777 Записывает в PauseState значение EUploadState::Finished
779 Если (State == EUploadState::Finished)
781   Вызывает SetCurrentState(EUploadState::CompressAndSendData)
782   Вызывает CompressAndSendData()
```

<a id="sym-1265723"></a>

## FCrashUploadToDataRouter::CompressAndSendData

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 786 · function

```
void FCrashUploadToDataRouter::CompressAndSendData()
```

AST · строки 786–833

```
788 Объявляет — FCompressedHeader CompressedHeader;
789 Записывает в CompressedHeader.DirectoryName значение ErrorReport.GetReportDirectoryLeafName()
790 Записывает в CompressedHeader.FileName значение ErrorReport.GetReportDirectoryLeafName() + TEXT(".uecrash")
792 Объявляет — FCompressedData CompressedData;
793 Если (!CompressData(PendingFiles, CompressedData, PostData, &CompressedHeader))
795   Вызывает UE_LOGF(CrashReportCoreLog, Warning, "Couldn't compress the crash report files")
796   Вызывает SetCurrentState(EUploadState::Cancelled)
797   Завершает вызов без значения
800 Обновляет PayloadSize операцией += с CompressedData.Data.Num()
801 Операция — ++ReportCount
803 Вызывает PendingFiles.Empty()
805 Объявляет — FString UserId = FString::Printf(TEXT("%s|%s|%s"), *FPlatformMisc::GetLoginId(), *FPlatformMisc::GetEpicAccountId(), *FPlatformMisc::GetOperatingSystemId());
807 Объявляет — FString UrlParams = FString::Printf(TEXT("?AppID=%s&AppVersion=%s&AppEnvironment=%s&UploadType=%s&UserID=%s"), *FGenericPlatformHttp::UrlEncode(CrashUploadDefs::APIKey), *FGenericPlatformHttp::UrlEncode(FEngineVersion::Current().ToString()), *FGenericPlatformHttp::UrlEncode(FEngineBuildSettings::IsInternalBuild() ? CrashUploadDefs::AppEnvironmentInternal : CrashUploadDefs::AppEnvironmentExternal), *FGenericPlatformHttp::UrlEncode(CrashUploadDefs::UploadType), *FGenericPlatformHttp::UrlEncode(UserId));
815 Объявляет — auto Request = CreateHttpRequest();
816 Вызывает Request->SetVerb(TEXT("POST"))
817 Вызывает Request->SetHeader(TEXT("Content-Type"), TEXT("application/octet-stream"))
818 Вызывает Request->SetURL(DataRouterUrl + UrlParams)
819 Ветка препроцессора — #if UE_HTTP_SUPPORT_UNIX_SOCKET
820   Если (!DataRouterUnixSocket.IsEmpty())
822     Вызывает Request->SetOption(HttpRequestOptions::UnixSocketPath, DataRouterUnixSocket)
825 Вызывает Request->SetContent(CompressedData.Data)
826 Вызывает UE_LOGF(CrashReportCoreLog, Log, "Sending HTTP request: %ls, Payload size: %d", *Request->GetURL(), CompressedData.Data.Num())
828 Если (!Request->ProcessRequest())
830   Вызывает UE_LOGF(CrashReportCoreLog, Warning, "Failed to send file upload request")
831   Вызывает SetCurrentState(EUploadState::Cancelled)
```

<a id="sym-1265724"></a>

## FCrashUploadToDataRouter::CreateHttpRequest

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 835 · function

```
TSharedRef<IHttpRequest,ESPMode::ThreadSafe> FCrashUploadToDataRouter::CreateHttpRequest()
```

AST · строки 835–840

```
837 Объявляет — auto Request = FHttpModule::Get().CreateRequest();
838 Вызывает Request->OnProcessRequestComplete().BindRaw(this, &FCrashUploadToDataRouter::OnProcessRequestComplete)
839 Возвращает Request
```

<a id="sym-1265725"></a>

## FCrashUploadToDataRouter::OnProcessRequestComplete

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 842 · function

```
void FCrashUploadToDataRouter::OnProcessRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 842–877

```
844 Записывает в bResult значение bSucceeded
845 Записывает в ResponseCode значение HttpResponse.IsValid() ? HttpResponse->GetResponseCode() : -1
847 Вызывает UE_LOGF(CrashReportCoreLog, Log, "OnProcessRequestComplete(), State=%ls Response=%i ConnectedSuccesfully=%i", ToString(State), ResponseCode, (int32)bSucceeded)
849 Если (!EHttpResponseCodes::IsOk(ResponseCode))
851   Объявляет — const FText Description = GetDescription((EHttpResponseCodes::Type)ResponseCode);
852   Вызывает UE_LOGF(CrashReportCoreLog, Error, "Failed to send crash report. Server returned error code %u (%ls).", ResponseCode, *Description.ToString())
853   Вызывает SetCurrentState(EUploadState::Cancelled)
856 Выбор ветви — switch (State)
858   Ветка default
860     Выходит из ближайшего цикла или switch — break;
862   Ветка EUploadState::CompressAndSendData
863     Если (!bSucceeded)
865       Вызывает UE_LOGF(CrashReportCoreLog, Warning, "File upload failed to data router")
866       Вызывает AddReportToFailedList()
867       Вызывает SetCurrentState(EUploadState::Cancelled)
869     Иначе
872       Вызывает CleanCrashReportDirectory(ErrorReport.GetReportDirectory())
873       Вызывает CheckPendingReportsForFilesToUpload()
875     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1265726"></a>

## FCrashUploadToDataRouter::CheckPendingReportsForFilesToUpload

Source/Runtime/CrashReportCore/Private/CrashUpload.cpp, строка 879 · function

```
void FCrashUploadToDataRouter::CheckPendingReportsForFilesToUpload()
```

AST · строки 879–901

```
881 Если (!PendingReportDirectories.IsEmpty())
883   Вызывает UE_LOGF(CrashReportCoreLog, Log, "Found additional pending reports")
884   Вызывает SetCurrentState(EUploadState::CompressAndSendData)
885   Цикл — for (; PendingReportDirectoryIndex < PendingReportDirectories.Num(); PendingReportDirectoryIndex++)
887     Записывает в ErrorReport значение FPlatformErrorReport(PendingReportDirectories[PendingReportDirectoryIndex])
888     Записывает в PendingFiles значение ErrorReport.GetFilesToUpload()
890     Если (PendingFiles.Num() > 0)
892       Вызывает CompressAndSendData()
893       Завершает вызов без значения
899 Вызывает UE_LOGF(CrashReportCoreLog, Log, "All uploads done")
900 Вызывает SetCurrentState(EUploadState::Finished)
```

<a id="sym-1265727"></a>

## FGenericErrorReport::FGenericErrorReport

Source/Runtime/CrashReportCore/Private/GenericErrorReport.cpp, строка 43 · function

```
FGenericErrorReport::FGenericErrorReport(const FString & Directory)
```

AST · строки 43–66

```
44 Инициализирует — : ReportDirectory(Directory) , OptionalAttachmentsDirectory(FPaths::Combine(Directory, FGenericCrashContext::CrashReportOptionalAttachmentsDirName)) , bValidCallstack(true)
48 Объявляет — auto FilenamesVisitor = MakeDirectoryVisitor([this](const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (!bIsDirectory) { ReportFilenames.Push(FPaths::GetCleanFilename(FilenameOrDirectory)); } return true; });
56 Объявляет — auto OptionalFilenamesVisitor = MakeDirectoryVisitor([this](const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (!bIsDirectory) { OptionalAttachmentsFilenames.Push(FPaths::GetCleanFilename(FilenameOrDirectory)); } return true; });
64 Вызывает FPlatformFileManager::Get().GetPlatformFile().IterateDirectory(*ReportDirectory, FilenamesVisitor)
65 Вызывает FPlatformFileManager::Get().GetPlatformFile().IterateDirectory(*OptionalAttachmentsDirectory, OptionalFilenamesVisitor)
```

<a id="sym-1265728"></a>

## FGenericErrorReport::FGenericErrorReport::__anon7f69d6fb0202

Source/Runtime/CrashReportCore/Private/GenericErrorReport.cpp, строка 48 · function

```
FGenericErrorReport::FGenericErrorReport::__anon7f69d6fb0202(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 48–54

```
48 Захват лямбды — [this]
49 Если (!bIsDirectory)
51   Вызывает ReportFilenames.Push(FPaths::GetCleanFilename(FilenameOrDirectory))
53 Возвращает true
```

<a id="sym-1265729"></a>

## FGenericErrorReport::FGenericErrorReport::__anon7f69d6fb0302

Source/Runtime/CrashReportCore/Private/GenericErrorReport.cpp, строка 56 · function

```
FGenericErrorReport::FGenericErrorReport::__anon7f69d6fb0302(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 56–62

```
56 Захват лямбды — [this]
57 Если (!bIsDirectory)
59   Вызывает OptionalAttachmentsFilenames.Push(FPaths::GetCleanFilename(FilenameOrDirectory))
61 Возвращает true
```

<a id="sym-1265730"></a>

## FGenericErrorReport::SetUserComment

Source/Runtime/CrashReportCore/Private/GenericErrorReport.cpp, строка 68 · function

```
bool FGenericErrorReport::SetUserComment(const FText & UserComment)
```

AST · строки 68–186

```
70 Объявляет — const bool bAllowToBeContacted = FCrashReportCoreConfig::Get().GetAllowToBeContacted();
72 Объявляет — const FString UserName1 = FPlatformProcess::UserName( false );
73 Объявляет — const FString UserName2 = FPlatformProcess::UserName( true );
74 Объявляет — const TCHAR* Anonymous = TEXT( "Anonymous" );
76 Записывает в FPrimaryCrashProperties::Get()->UserDescription значение UserComment.ToString()
79 Объявляет — const bool bRemovePersonalData = !FEngineBuildSettings::IsInternalBuild();
80 Если ( bRemovePersonalData )
82   Записывает в FPrimaryCrashProperties::Get()->UserName значение TEXT( "" )
84   Записывает в FPrimaryCrashProperties::Get()->CommandLine значение TEXT( "CommandLineRemoved" )
88 Вызывает FPrimaryCrashProperties::Get()->Save()
92 Объявляет — FString XmlFilename;
93 Если (!FindFirstReportFileWithExtension(XmlFilename, TEXT(".xml")))
95   Возвращает false
98 Объявляет — FString XmlFilePath = GetReportDirectory() / XmlFilename;
100 Объявляет — FXmlFile XmlFile(XmlFilePath);
101 Объявляет — FXmlNode* DynamicSignaturesNode = XmlFile.IsValid() ? XmlFile.GetRootNode()->FindChildNode(TEXT("DynamicSignatures")) : nullptr;
105 Если (!DynamicSignaturesNode)
107   Возвращает false
110 Если (bRemovePersonalData)
112   Объявляет — FXmlNode* ProblemNode = XmlFile.GetRootNode()->FindChildNode( TEXT( "ProblemSignatures" ) );
113   Если (ProblemNode)
115     Объявляет — FXmlNode* Parameter8Node = ProblemNode->FindChildNode( TEXT( "Parameter8" ) );
116     Если (Parameter8Node)
119       Объявляет — FString Content = Parameter8Node->GetContent();
120       Записывает в Content значение Content.Replace( *UserName1, Anonymous )
121       Записывает в Content значение Content.Replace( *UserName2, Anonymous )
124       Объявляет — TArray<FString> ParsedParameters8;
125       Вызывает Content.ParseIntoArray( ParsedParameters8, TEXT( "!" ), false )
126       Если (ParsedParameters8.Num() > 1)
128         Записывает в ParsedParameters8[1] значение TEXT( "CommandLineRemoved" )
131       Записывает в Content значение FString::Join( ParsedParameters8, TEXT( "!" ) )
133       Вызывает Parameter8Node->SetContent( Content )
135     Объявляет — FXmlNode* Parameter9Node = ProblemNode->FindChildNode( TEXT( "Parameter9" ) );
136     Если (Parameter9Node)
139       Объявляет — FString Content = Parameter9Node->GetContent();
140       Записывает в Content значение Content.Replace( *UserName1, Anonymous )
141       Записывает в Content значение Content.Replace( *UserName2, Anonymous )
142       Вызывает Parameter9Node->SetContent( Content )
148 Объявляет — FXmlNode* Parameter3Node = DynamicSignaturesNode->FindChildNode(TEXT("Parameter3"));
149 Если ( Parameter3Node )
151   Вызывает Parameter3Node->SetContent(UserComment.ToString())
153 Иначе
155   Вызывает DynamicSignaturesNode->AppendChildNode(TEXT("Parameter3"), UserComment.ToString())
159 Объявляет — const FString EpicLoginAndUserNameIDs = FString::Printf( TEXT( "!LoginId:%s!EpicAccountId:%s!Name:%s" ), *FPrimaryCrashProperties::Get()->LoginId.AsString(), *FPrimaryCrashProperties::Get()->EpicAccountId.AsString(), *FPrimaryCrashProperties::Get()->UserName.AsString() );
162 Объявляет — FXmlNode* Parameter4Node = DynamicSignaturesNode->FindChildNode(TEXT("Parameter4"));
163 Если ( Parameter4Node )
165   Вызывает Parameter4Node->SetContent(EpicLoginAndUserNameIDs)
167 Иначе
169   Вызывает DynamicSignaturesNode->AppendChildNode(TEXT("Parameter4"), EpicLoginAndUserNameIDs)
173 Объявляет — const FString AllowToBeContacted = bAllowToBeContacted ? TEXT("true") : TEXT("false");
174 Объявляет — FXmlNode* AllowToBeContactedNode = DynamicSignaturesNode->FindChildNode(TEXT("bAllowToBeContacted"));
175 Если ( AllowToBeContactedNode )
177   Вызывает AllowToBeContactedNode->SetContent(AllowToBeContacted)
179 Иначе
181   Вызывает DynamicSignaturesNode->AppendChildNode(TEXT("bAllowToBeContacted"), AllowToBeContacted)
185 Возвращает XmlFile.Save(XmlFilePath)
```

<a id="sym-1265731"></a>

## FGenericErrorReport::SetPrimaryCrashProperties

Source/Runtime/CrashReportCore/Private/GenericErrorReport.cpp, строка 188 · function

```
void FGenericErrorReport::SetPrimaryCrashProperties(FPrimaryCrashProperties & out_PrimaryCrashProperties)
```

AST · строки 188–233

```
190 Ветка препроцессора — #if WITH_CRASHREPORTER
191   Объявляет — FCrashDebugHelperModule& CrashHelperModule = FModuleManager::LoadModuleChecked<FCrashDebugHelperModule>( FName( "CrashDebugHelper" ) );
192   Объявляет — ICrashDebugHelper* Helper = CrashHelperModule.Get();
193   Если (Helper && bValidCallstack)
195     Объявляет — TArray<FString> CallStack = Helper->CrashInfo.Exception.CallStackString;
196     Объявляет — TArray<FString> PCallStack = Helper->CrashInfo.Exception.PortableCallStackString;
199     Объявляет — int64 NumMinidumpFramesToIgnore = out_PrimaryCrashProperties.NumMinidumpFramesToIgnore;
200     Если (NumMinidumpFramesToIgnore > 0)
202       Вызывает CallStack.RemoveAt(0, FMath::Min(CallStack.Num(), (int32)NumMinidumpFramesToIgnore))
203       Вызывает PCallStack.RemoveAt(0, FMath::Min(PCallStack.Num(), (int32)NumMinidumpFramesToIgnore))
206     Если (CallStack.Num() > 0)
208       Записывает в out_PrimaryCrashProperties.CallStack значение CallStack
210     Если (PCallStack.Num() > 0)
212       Записывает в out_PrimaryCrashProperties.PCallStack значение PCallStack
214       Объявляет — FString StringToHash = out_PrimaryCrashProperties.PCallStack.AsString();
215       Объявляет — FSHAHash PCallStackHash;
216       Вызывает FSHA1::HashBuffer(*StringToHash, StringToHash.Len() * sizeof(FString::ElementType), PCallStackHash.Hash)
217       Записывает в out_PrimaryCrashProperties.PCallStackHashProperty значение PCallStackHash.ToString()
220     Записывает в out_PrimaryCrashProperties.Threads значение Helper->CrashInfo.Threads
221     Записывает в out_PrimaryCrashProperties.Modules значение Helper->CrashInfo.ModuleNames
222     Записывает в out_PrimaryCrashProperties.SourceContext значение Helper->CrashInfo.SourceContext
225     Если (out_PrimaryCrashProperties.ErrorMessage.AsString().Len() == 0)
227       Записывает в out_PrimaryCrashProperties.ErrorMessage значение Helper->CrashInfo.Exception.ExceptionString
230     Вызывает out_PrimaryCrashProperties.Save()
```

<a id="sym-1265732"></a>

## FGenericErrorReport::SetCrashReportClientVersion

Source/Runtime/CrashReportCore/Private/GenericErrorReport.cpp, строка 235 · function

```
void FGenericErrorReport::SetCrashReportClientVersion(const FString & InVersion)
```

AST · строки 235–239

```
237 Записывает в FPrimaryCrashProperties::Get()->CrashReportClientVersion значение InVersion
238 Вызывает FPrimaryCrashProperties::Get()->Save()
```

<a id="sym-1265733"></a>

## FGenericErrorReport::GetFilesToUpload

Source/Runtime/CrashReportCore/Private/GenericErrorReport.cpp, строка 241 · function

```
TArray<FString> FGenericErrorReport::GetFilesToUpload() const
```

AST · строки 241–250

```
243 Объявляет — TArray<FString> FilesToUpload;
245 Перебор — for (const auto& Filename: ReportFilenames)
247   Вызывает FilesToUpload.Push(ReportDirectory / Filename)
249 Возвращает FilesToUpload
```

<a id="sym-1265734"></a>

## FGenericErrorReport::GetOptionalAttachmentsToUpload

Source/Runtime/CrashReportCore/Private/GenericErrorReport.cpp, строка 252 · function

```
TArray<FString> FGenericErrorReport::GetOptionalAttachmentsToUpload() const
```

AST · строки 252–261

```
254 Объявляет — TArray<FString> FilesToUpload;
256 Перебор — for (const auto& Filename : OptionalAttachmentsFilenames)
258   Вызывает FilesToUpload.Push(OptionalAttachmentsDirectory / Filename)
260 Возвращает FilesToUpload
```

<a id="sym-1265735"></a>

## FGenericErrorReport::DeleteFiles

Source/Runtime/CrashReportCore/Private/GenericErrorReport.cpp, строка 263 · function

```
void FGenericErrorReport::DeleteFiles()
```

AST · строки 263–270

```
265 Перебор — for (const auto& Filename: ReportFilenames)
267   Вызывает IFileManager::Get().Delete(*(ReportDirectory / Filename))
269 Вызывает IFileManager::Get().DeleteDirectory(*ReportDirectory)
```

<a id="sym-1265736"></a>

## FGenericErrorReport::LoadWindowsReportXmlFile

Source/Runtime/CrashReportCore/Private/GenericErrorReport.cpp, строка 272 · function

```
bool FGenericErrorReport::LoadWindowsReportXmlFile(FString & OutString) const
```

AST · строки 272–282

```
275 Объявляет — FString XmlFilename;
276 Если (!FindFirstReportFileWithExtension(XmlFilename, TEXT(".xml")))
278   Возвращает false
281 Возвращает FFileHelper::LoadFileToString( OutString, *(ReportDirectory / XmlFilename) )
```

<a id="sym-1265737"></a>

## FGenericErrorReport::TryReadDiagnosticsFile

Source/Runtime/CrashReportCore/Private/GenericErrorReport.cpp, строка 284 · function

```
bool FGenericErrorReport::TryReadDiagnosticsFile()
```

AST · строки 284–356

```
286 Объявляет — FString FileContent;
287 Если (!FFileHelper::LoadFileToString(FileContent, *(ReportDirectory / FCrashReportCoreConfig::Get().GetDiagnosticsFilename())))
290   Возвращает false
293 Объявляет — FString Exception;
294 Объявляет — TArray<FString> Callstack;
296 Объявляет — static const TCHAR CallStackStartKey[] = TEXT("<CALLSTACK START>");
297 Объявляет — static const TCHAR CallStackEndKey[] = TEXT("<CALLSTACK END>");
298 Объявляет — static const TCHAR SourceContextStartKey[] = TEXT("<SOURCE START>");
299 Объявляет — static const TCHAR SourceContextEndKey[] = TEXT("<SOURCE END>");
300 Объявляет — static const TCHAR ExceptionLineStart[] = TEXT("Exception was ");
301 Объявляет — auto ReportSection = EReportSection::Other;
302 Объявляет — const TCHAR* Stream = *FileContent;
303 Объявляет — FString Line;
304 Цикл с условием — while (FParse::Line(&Stream, Line, true /* don't treat |s as new-lines! */))
306   Выбор ветви — switch (ReportSection)
309     Ветка EReportSection::CallStack
310       Если (Line.StartsWith(CallStackEndKey))
312         Записывает в ReportSection значение EReportSection::Other
314       Иначе
316         Вызывает Callstack.Push(Line)
318       Выходит из ближайшего цикла или switch — break;
319     Ветка EReportSection::SourceContext
320       Если (Line.StartsWith(SourceContextEndKey))
322         Записывает в ReportSection значение EReportSection::Other
324       Иначе
328       Выходит из ближайшего цикла или switch — break;
329     Ветка EReportSection::Other
330       Если (Line.StartsWith(CallStackStartKey))
332         Записывает в ReportSection значение EReportSection::CallStack
334       Иначе
334         Если (Line.StartsWith(SourceContextStartKey))
336           Записывает в ReportSection значение EReportSection::SourceContext
338         Иначе
338           Если (Line.StartsWith(ExceptionLineStart))
341             Записывает в Exception значение Line.RightChop(UE_ARRAY_COUNT(ExceptionLineStart)).LeftChop(1)
343       Выходит из ближайшего цикла или switch — break;
348 Записывает в FPrimaryCrashProperties::Get()->CallStack значение Callstack
350 Если (FPrimaryCrashProperties::Get()->ErrorMessage.AsString().Len() == 0)
352   Записывает в FPrimaryCrashProperties::Get()->ErrorMessage значение Exception
355 Возвращает true
```

<a id="sym-1265738"></a>

## FGenericErrorReport::FindFirstReportFileWithExtension

Source/Runtime/CrashReportCore/Private/GenericErrorReport.cpp, строка 358 · function

```
bool FGenericErrorReport::FindFirstReportFileWithExtension(FString & OutFilename,const TCHAR * Extension) const
```

AST · строки 358–369

```
360 Перебор — for (const auto& Filename: ReportFilenames)
362   Если (Filename.EndsWith(Extension))
364     Записывает в OutFilename значение Filename
365     Возвращает true
368 Возвращает false
```

<a id="sym-1265739"></a>

## FGenericErrorReport::FindCrashedAppName

Source/Runtime/CrashReportCore/Private/GenericErrorReport.cpp, строка 371 · function

```
FString FGenericErrorReport::FindCrashedAppName() const
```

AST · строки 371–380

```
373 Объявляет — FString AppPath = FindCrashedAppPath();
374 Если (!AppPath.IsEmpty())
376   Возвращает FPaths::GetCleanFilename(AppPath)
379 Возвращает AppPath
```

<a id="sym-1265740"></a>

## FGenericErrorReport::FindCrashedAppPath

Source/Runtime/CrashReportCore/Private/GenericErrorReport.cpp, строка 382 · function

```
FString FGenericErrorReport::FindCrashedAppPath() const
```

AST · строки 382–386

```
384 Вызывает UE_LOGF( LogTemp, Warning, "FGenericErrorReport::FindCrashedAppPath not implemented on this platform" )
385 Возвращает FString( "GenericAppPath" )
```

<a id="sym-1265741"></a>

## FIOSErrorReport::FIOSErrorReport

Source/Runtime/CrashReportCore/Private/IOS/IOSErrorReport.cpp, строка 22 · function

```
FIOSErrorReport::FIOSErrorReport(const FString & Directory)
```

AST · строки 22–25

```
23 Инициализирует — : FGenericErrorReport(Directory)
24 Пустое тело функции.
```

<a id="sym-1265742"></a>

## FIOSErrorReport::Init

Source/Runtime/CrashReportCore/Private/IOS/IOSErrorReport.cpp, строка 27 · function

```
void FIOSErrorReport::Init()
```

AST · строки 27–30

```
29 Записывает в CrashHelperModule значение &FModuleManager::LoadModuleChecked<FCrashDebugHelperModule>(FName("CrashDebugHelper"))
```

<a id="sym-1265743"></a>

## FIOSErrorReport::ShutDown

Source/Runtime/CrashReportCore/Private/IOS/IOSErrorReport.cpp, строка 32 · function

```
void FIOSErrorReport::ShutDown()
```

Передаёт управление CrashHelperModule->ShutdownModule без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает CrashHelperModule->ShutdownModule()
```

<a id="sym-1265744"></a>

## FIOSErrorReport::FindCrashedAppPath

Source/Runtime/CrashReportCore/Private/IOS/IOSErrorReport.cpp, строка 37 · function

```
FString FIOSErrorReport::FindCrashedAppPath() const
```

AST · строки 37–69

```
39 Объявляет — TArray<uint8> Data;
40 Если (FFileHelper::LoadFileToArray(Data, *(ReportDirectory / TEXT("Report.wer"))))
42   Объявляет — CFStringRef CFString = CFStringCreateWithBytes(NULL, Data.GetData(), Data.Num(), kCFStringEncodingUTF16LE, true);
43   Объявляет — FString FileData((NSString*)CFString);
44   Вызывает CFRelease(CFString)
46   Объявляет — static const TCHAR AppPathLineStart[] = TEXT("AppPath=");
47   Объявляет — static const int AppPathIdLength = UE_ARRAY_COUNT(AppPathLineStart) - 1;
48   Объявляет — int32 AppPathStart = FileData.Find(AppPathLineStart);
49   Если (AppPathStart >= 0)
51     Объявляет — FString PathData = FileData.Mid(AppPathStart + AppPathIdLength);
52     Объявляет — int32 LineEnd = -1;
53     Если (PathData.FindChar( TCHAR('\r'), LineEnd ))
55       Вызывает PathData.LeftInline(LineEnd, EAllowShrinking::No)
57     Если (PathData.FindChar( TCHAR('\n'), LineEnd ))
59       Вызывает PathData.LeftInline(LineEnd, EAllowShrinking::No)
61     Возвращает PathData
64 Иначе
66   Вызывает UE_LOGF(LogStreaming, Error, "Failed to read file '%ls' error.",*(ReportDirectory / TEXT("Report.wer")))
68 Возвращает ""
```

<a id="sym-1265745"></a>

## FIOSErrorReport::FindMostRecentErrorReports

Source/Runtime/CrashReportCore/Private/IOS/IOSErrorReport.cpp, строка 71 · function

```
void FIOSErrorReport::FindMostRecentErrorReports(TArray<FString> & ErrorReportPaths,const FTimespan & MaxCrashReportAge)
```

AST · строки 71–102

```
73 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
75 Объявляет — FDateTime MinCreationTime = FDateTime::UtcNow() - MaxCrashReportAge;
76 Объявляет — auto ReportFinder = MakeDirectoryVisitor([&](const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (bIsDirectory) { auto TimeStamp = PlatformFile.GetTimeStamp(FilenameOrDirectory); if (TimeStamp > MinCreationTime) { ErrorReportPaths.Add(FilenameOrDirectory); } } return true; });
89 Объявляет — FString AllReportsDirectory = FPaths::GameAgnosticSavedDir() / TEXT("Crashes");
91 Вызывает PlatformFile.IterateDirectory( *AllReportsDirectory, ReportFinder)
95 Вызывает ErrorReportPaths.Sort([&](const FString& L, const FString& R) { auto TimeStampL = PlatformFile.GetTimeStamp(*L); auto TimeStampR = PlatformFile.GetTimeStamp(*R); return TimeStampL > TimeStampR; })
```

<a id="sym-1265746"></a>

## FIOSErrorReport::FindMostRecentErrorReports::__anonc872a5c30202

Source/Runtime/CrashReportCore/Private/IOS/IOSErrorReport.cpp, строка 77 · function

```
FIOSErrorReport::FindMostRecentErrorReports::__anonc872a5c30202(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 77–87

```
76 Захват лямбды — [&]
78 Если (bIsDirectory)
80   Объявляет — auto TimeStamp = PlatformFile.GetTimeStamp(FilenameOrDirectory);
81   Если (TimeStamp > MinCreationTime)
83     Вызывает ErrorReportPaths.Add(FilenameOrDirectory)
86 Возвращает true
```

<a id="sym-1265747"></a>

## FIOSErrorReport::FindMostRecentErrorReports::__anonc872a5c30302

Source/Runtime/CrashReportCore/Private/IOS/IOSErrorReport.cpp, строка 96 · function

```
FIOSErrorReport::FindMostRecentErrorReports::__anonc872a5c30302(const FString& L, const FString& R)
```

Лямбда AST · строки 96–101

```
95 Захват лямбды — [&]
97 Объявляет — auto TimeStampL = PlatformFile.GetTimeStamp(*L);
98 Объявляет — auto TimeStampR = PlatformFile.GetTimeStamp(*R);
100 Возвращает TimeStampL > TimeStampR
```

<a id="sym-1265748"></a>

## FIOSErrorReport::DiagnoseReport

Source/Runtime/CrashReportCore/Private/IOS/IOSErrorReport.cpp, строка 104 · function

```
FText FIOSErrorReport::DiagnoseReport() const
```

AST · строки 104–147

```
107 Объявляет — ICrashDebugHelper* CrashDebugHelper = CrashHelperModule ? CrashHelperModule->GetNew() : nullptr;
108 Если (!CrashDebugHelper)
111   Возвращает FText::FromString(TEXT("Failed to load CrashDebugHelper."))
114 Объявляет — FString DumpFilename;
115 Если (!FindFirstReportFileWithExtension(DumpFilename, TEXT(".dmp")))
117   Если (!FindFirstReportFileWithExtension(DumpFilename, TEXT(".mdmp")))
119     Возвращает FText::FromString("No minidump found for this crash.")
123 Объявляет — FCrashDebugInfo DebugInfo;
124 Если (!CrashDebugHelper->ParseCrashDump(ReportDirectory / DumpFilename, DebugInfo))
126   Возвращает FText::FromString("No minidump found for this crash.")
129 Если ( !CrashDebugHelper->CreateMinidumpDiagnosticReport(ReportDirectory / DumpFilename) )
131   Возвращает LOCTEXT("NoDebuggingSymbols", "You do not have any debugging symbols required to display the callstack for this crash.")
133 Иначе
135   Объявляет — FString CrashDump;
136   Объявляет — FString DiagnosticsPath = ReportDirectory / FCrashReportCoreConfig::Get().GetDiagnosticsFilename();
137   Вызывает CrashDebugHelper->CrashInfo.GenerateReport( DiagnosticsPath )
138   Если ( FFileHelper::LoadFileToString( CrashDump, *(ReportDirectory / FCrashReportCoreConfig::Get().GetDiagnosticsFilename() ) ) )
140     Возвращает FText::FromString(CrashDump)
142   Иначе
144     Возвращает FText::FromString("Failed to create diagnosis information.")
```

<a id="sym-1265749"></a>

## FMacErrorReport::FMacErrorReport

Source/Runtime/CrashReportCore/Private/Mac/MacErrorReport.cpp, строка 26 · function

```
FMacErrorReport::FMacErrorReport(const FString & Directory)
```

AST · строки 26–29

```
27 Инициализирует — : FGenericErrorReport(Directory)
28 Пустое тело функции.
```

<a id="sym-1265750"></a>

## FMacErrorReport::Init

Source/Runtime/CrashReportCore/Private/Mac/MacErrorReport.cpp, строка 31 · function

```
void FMacErrorReport::Init()
```

AST · строки 31–36

```
33 Ветка препроцессора — #if WITH_CRASHREPORTER
34   Записывает в CrashHelperModule значение &FModuleManager::LoadModuleChecked<FCrashDebugHelperModule>(FName("CrashDebugHelper"))
```

<a id="sym-1265751"></a>

## FMacErrorReport::ShutDown

Source/Runtime/CrashReportCore/Private/Mac/MacErrorReport.cpp, строка 38 · function

```
void FMacErrorReport::ShutDown()
```

AST · строки 38–43

```
40 Ветка препроцессора — #if WITH_CRASHREPORTER
41   Вызывает CrashHelperModule->ShutdownModule()
```

<a id="sym-1265752"></a>

## FMacErrorReport::FindCrashedAppPath

Source/Runtime/CrashReportCore/Private/Mac/MacErrorReport.cpp, строка 45 · function

```
FString FMacErrorReport::FindCrashedAppPath() const
```

AST · строки 45–79

```
47 Ветка препроцессора — #if WITH_CRASHREPORTER
48   Объявляет — TArray<uint8> Data;
49   Если (FFileHelper::LoadFileToArray(Data, *(ReportDirectory / TEXT("Report.wer"))))
51     Объявляет — CFStringRef CFString = CFStringCreateWithBytes(NULL, Data.GetData(), Data.Num(), kCFStringEncodingUTF16LE, true);
52     Объявляет — FString FileData((NSString*)CFString);
53     Вызывает CFRelease(CFString)
55     Объявляет — static const TCHAR AppPathLineStart[] = TEXT("AppPath=");
56     Объявляет — static const int AppPathIdLength = UE_ARRAY_COUNT(AppPathLineStart) - 1;
57     Объявляет — int32 AppPathStart = FileData.Find(AppPathLineStart);
58     Если (AppPathStart >= 0)
60       Объявляет — FString PathData = FileData.Mid(AppPathStart + AppPathIdLength);
61       Объявляет — int32 LineEnd = -1;
62       Если (PathData.FindChar( TCHAR('\r'), LineEnd ))
64         Вызывает PathData.LeftInline(LineEnd, EAllowShrinking::No)
66       Если (PathData.FindChar( TCHAR('\n'), LineEnd ))
68         Вызывает PathData.LeftInline(LineEnd, EAllowShrinking::No)
70       Возвращает PathData
73   Иначе
75     Вызывает UE_LOGF(LogStreaming, Error, "Failed to read file '%ls' error.",*(ReportDirectory / TEXT("Report.wer")))
78 Возвращает ""
```

<a id="sym-1265753"></a>

## FMacErrorReport::FindMostRecentErrorReports

Source/Runtime/CrashReportCore/Private/Mac/MacErrorReport.cpp, строка 81 · function

```
void FMacErrorReport::FindMostRecentErrorReports(TArray<FString> & ErrorReportPaths,const FTimespan & MaxCrashReportAge)
```

AST · строки 81–114

```
83 Ветка препроцессора — #if WITH_CRASHREPORTER
84   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
86   Объявляет — FDateTime MinCreationTime = FDateTime::UtcNow() - MaxCrashReportAge;
87   Объявляет — auto ReportFinder = MakeDirectoryVisitor([&](const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (bIsDirectory) { auto TimeStamp = PlatformFile.GetTimeStamp(FilenameOrDirectory); if (TimeStamp > MinCreationTime) { ErrorReportPaths.Add(FilenameOrDirectory); } } return true; });
100   Объявляет — FString AllReportsDirectory = FPaths::GameAgnosticSavedDir() / TEXT("Crashes");
102   Вызывает PlatformFile.IterateDirectory( *AllReportsDirectory, ReportFinder)
106   Вызывает ErrorReportPaths.Sort([&](const FString& L, const FString& R) { auto TimeStampL = PlatformFile.GetTimeStamp(*L); auto TimeStampR = PlatformFile.GetTimeStamp(*R); return TimeStampL > TimeStampR; })
```

<a id="sym-1265754"></a>

## FMacErrorReport::FindMostRecentErrorReports::__anond77d1e0f0202

Source/Runtime/CrashReportCore/Private/Mac/MacErrorReport.cpp, строка 88 · function

```
FMacErrorReport::FindMostRecentErrorReports::__anond77d1e0f0202(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 88–98

```
87 Захват лямбды — [&]
89 Если (bIsDirectory)
91   Объявляет — auto TimeStamp = PlatformFile.GetTimeStamp(FilenameOrDirectory);
92   Если (TimeStamp > MinCreationTime)
94     Вызывает ErrorReportPaths.Add(FilenameOrDirectory)
97 Возвращает true
```

<a id="sym-1265755"></a>

## FMacErrorReport::FindMostRecentErrorReports::__anond77d1e0f0302

Source/Runtime/CrashReportCore/Private/Mac/MacErrorReport.cpp, строка 107 · function

```
FMacErrorReport::FindMostRecentErrorReports::__anond77d1e0f0302(const FString& L, const FString& R)
```

Лямбда AST · строки 107–112

```
106 Захват лямбды — [&]
108 Объявляет — auto TimeStampL = PlatformFile.GetTimeStamp(*L);
109 Объявляет — auto TimeStampR = PlatformFile.GetTimeStamp(*R);
111 Возвращает TimeStampL > TimeStampR
```

<a id="sym-1265756"></a>

## FMacErrorReport::DiagnoseReport

Source/Runtime/CrashReportCore/Private/Mac/MacErrorReport.cpp, строка 116 · function

```
FText FMacErrorReport::DiagnoseReport() const
```

AST · строки 116–163

```
118 Ветка препроцессора — #if WITH_CRASHREPORTER
120   Объявляет — ICrashDebugHelper* CrashDebugHelper = CrashHelperModule ? CrashHelperModule->Get() : nullptr;
121   Если (!CrashDebugHelper)
124     Возвращает FText::FromString(TEXT("Failed to load CrashDebugHelper."))
127   Объявляет — FString DumpFilename;
128   Если (!FindFirstReportFileWithExtension(DumpFilename, TEXT(".dmp")))
130     Если (!FindFirstReportFileWithExtension(DumpFilename, TEXT(".mdmp")))
132       Возвращает FText::FromString("No minidump found for this crash.")
136   Объявляет — FCrashDebugInfo DebugInfo;
137   Если (!CrashDebugHelper->ParseCrashDump(ReportDirectory / DumpFilename, DebugInfo))
139     Возвращает FText::FromString("No minidump found for this crash.")
142   Если ( !CrashDebugHelper->CreateMinidumpDiagnosticReport(ReportDirectory / DumpFilename) )
144     Возвращает LOCTEXT("NoDebuggingSymbols", "You do not have any debugging symbols required to display the callstack for this crash.")
146   Иначе
148     Объявляет — FString CrashDump;
149     Объявляет — FString DiagnosticsPath = ReportDirectory / FCrashReportCoreConfig::Get().GetDiagnosticsFilename();
150     Вызывает CrashDebugHelper->CrashInfo.GenerateReport( DiagnosticsPath )
151     Если ( FFileHelper::LoadFileToString( CrashDump, *(ReportDirectory / FCrashReportCoreConfig::Get().GetDiagnosticsFilename() ) ) )
153       Возвращает FText::FromString(CrashDump)
155     Иначе
157       Возвращает FText::FromString("Failed to create diagnosis information.")
160   Ветка препроцессора — #else
161     Возвращает FText::FromString(TEXT("Failed to load CrashDebugHelper."))
```

<a id="sym-1265757"></a>

## FPendingReports::FPendingReports

Source/Runtime/CrashReportCore/Private/PendingReports.cpp, строка 23 · function

```
FPendingReports::FPendingReports()
```

Передаёт управление Load без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Load()
```

<a id="sym-1265758"></a>

## FPendingReports::Add

Source/Runtime/CrashReportCore/Private/PendingReports.cpp, строка 28 · function

```
void FPendingReports::Add(const FString & Path)
```

AST · строки 28–33

```
30 Объявляет — FString NormalizedPath = Path;
31 Вызывает FPaths::NormalizeDirectoryName(NormalizedPath)
32 Вызывает Reports.AddUnique(NormalizedPath)
```

<a id="sym-1265759"></a>

## FPendingReports::Forget

Source/Runtime/CrashReportCore/Private/PendingReports.cpp, строка 35 · function

```
void FPendingReports::Forget(const FString & ReportDirectoryName)
```

AST · строки 35–45

```
37 Объявляет — auto Index = Reports.IndexOfByPredicate([&](const FString& Path) { return FPaths::GetCleanFilename(Path) == ReportDirectoryName; });
41 Если (Index != INDEX_NONE)
43   Вызывает Reports.RemoveAt(Index, 1 /* single item */, EAllowShrinking::No)
```

<a id="sym-1265760"></a>

## FPendingReports::Forget::__anon7a15640c0202

Source/Runtime/CrashReportCore/Private/PendingReports.cpp, строка 37 · function

```
FPendingReports::Forget::__anon7a15640c0202(const FString& Path)
```

Лямбда AST · строки 37–39

```
37 Захват лямбды — [&]
38 Возвращает FPaths::GetCleanFilename(Path) == ReportDirectoryName
```

<a id="sym-1265761"></a>

## FPendingReports::Save

Source/Runtime/CrashReportCore/Private/PendingReports.cpp, строка 47 · function

```
void FPendingReports::Save() const
```

AST · строки 47–70

```
49 Объявляет — auto PendingReportsPath = GetPendingReportsJsonFilepath();
52 Вызывает FPlatformFileManager::Get().GetPlatformFile().CreateDirectoryTree(*FPaths::GetPath(PendingReportsPath))
54 Объявляет — FJsonReportArray JsonReports;
55 Перебор — for (auto Path : Reports)
57   Вызывает JsonReports.Push(MakeShareable(new FJsonValueString(Path)))
60 Объявляет — TSharedRef<FJsonObject> JsonRootObject = MakeShareable(new FJsonObject);
61 Вызывает JsonRootObject->SetArrayField(ReportsArrayFieldName, JsonReports)
63 Объявляет — TUniquePtr<FArchive> FileWriter(IFileManager::Get().CreateFileWriter(*PendingReportsPath));
64 Если (!FileWriter)
66   Вызывает UE_LOGF(CrashReportCoreLog, Warning, "Failed to save pending reports JSON file")
67   Завершает вызов без значения
69 Вызывает FJsonSerializer::Serialize(JsonRootObject, FPrettyJsonWriter::Create(FileWriter.Get()))
```

<a id="sym-1265762"></a>

## FPendingReports::GetReportDirectories

Source/Runtime/CrashReportCore/Private/PendingReports.cpp, строка 72 · function

```
const TArray<FString> & FPendingReports::GetReportDirectories() const
```

Границы Ctags · строки 72–75

```
74 Возвращает Reports
```

<a id="sym-1265763"></a>

## FPendingReports::Load

Source/Runtime/CrashReportCore/Private/PendingReports.cpp, строка 77 · function

```
void FPendingReports::Load()
```

AST · строки 77–102

```
79 Объявляет — TUniquePtr<FArchive> FileReader(IFileManager::Get().CreateFileReader(*GetPendingReportsJsonFilepath()));
80 Если (!FileReader)
82   Завершает вызов без значения
85 Объявляет — TSharedPtr<FJsonObject> JsonRootObject;
86 Если (!FJsonSerializer::Deserialize(TJsonReader<>::Create(FileReader.Get()), JsonRootObject))
88   Завершает вызов без значения
92 Объявляет — auto ReportArray = JsonRootObject->GetArrayField(ReportsArrayFieldName);
94 Перебор — for (auto PathValue: ReportArray)
96   Объявляет — auto Path = PathValue->AsString();
97   Если (!Path.IsEmpty())
99     Вызывает Reports.Add(Path)
```

<a id="sym-1265764"></a>

## FPendingReports::GetPendingReportsJsonFilepath

Source/Runtime/CrashReportCore/Private/PendingReports.cpp, строка 104 · function

```
FString FPendingReports::GetPendingReportsJsonFilepath()
```

AST · строки 104–107

```
106 Возвращает FPaths::GameAgnosticSavedDir() / TEXT("crash-reports/pending-reports.json")
```

<a id="sym-1265765"></a>

## FPendingReports::FPendingReports

Source/Runtime/CrashReportCore/Private/PendingReports.h, строка 17 · prototype

```
FPendingReports::FPendingReports()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265757)

Комментарий исходника

```
Load the list of reports
```

<a id="sym-1265766"></a>

## FPendingReports::Add

Source/Runtime/CrashReportCore/Private/PendingReports.h, строка 23 · prototype

```
void FPendingReports::Add(const FString & Path)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265758)

Комментарий исходника

```
Add a pending report directory
@Path Full path to the directory containing the report
```

<a id="sym-1265767"></a>

## FPendingReports::Forget

Source/Runtime/CrashReportCore/Private/PendingReports.h, строка 29 · prototype

```
void FPendingReports::Forget(const FString & ReportDirectoryName)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265759)

Комментарий исходника

```
Remove a pending report directory if present
@ReportDirectoryName Leaf name of report directory to remove
```

<a id="sym-1265768"></a>

## FPendingReports::Clear

Source/Runtime/CrashReportCore/Private/PendingReports.h, строка 34 · function

```
void FPendingReports::Clear()
```

Передаёт управление Reports.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает Reports.Reset()
```

<a id="sym-1265769"></a>

## FPendingReports::Save

Source/Runtime/CrashReportCore/Private/PendingReports.h, строка 42 · prototype

```
void FPendingReports::Save() const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265761)

Комментарий исходника

```
Save out the list of reports to the user's application settings folder
```

<a id="sym-1265770"></a>

## FPendingReports::GetReportDirectories

Source/Runtime/CrashReportCore/Private/PendingReports.h, строка 48 · prototype

```
const TArray<FString> & FPendingReports::GetReportDirectories() const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265762)

Комментарий исходника

```
Access to report directories
@return Full paths to all pending report directories
```

<a id="sym-1265771"></a>

## FPendingReports::Load

Source/Runtime/CrashReportCore/Private/PendingReports.h, строка 54 · prototype

```
void FPendingReports::Load()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265763)

Комментарий исходника

```
Load the list of reports from the user's application settings folder
```

<a id="sym-1265772"></a>

## FPendingReports::GetPendingReportsJsonFilepath

Source/Runtime/CrashReportCore/Private/PendingReports.h, строка 60 · prototype

```
FString FPendingReports::GetPendingReportsJsonFilepath()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265764)

Комментарий исходника

```
Get the application settings location of the pending reports file
@return Full path to the file
```

<a id="sym-1265773"></a>

## FWindowsReportParser::Find

Source/Runtime/CrashReportCore/Private/Windows/WindowsErrorReport.cpp, строка 34 · function

```
FString FWindowsReportParser::Find(const FString & ReportDirectory,const TCHAR * Marker)
```

AST · строки 34–61

```
36 Объявляет — FString Result;
38 Объявляет — TArray<uint8> FileData;
39 Вызывает FFileHelper::LoadFileToArray( FileData, *(ReportDirectory / TEXT( "Report.wer" )) )
40 Вызывает FileData.Add( 0 )
41 Вызывает FileData.Add( 0 )
43 Объявляет — const FString FileAsString = reinterpret_cast<TCHAR*>(FileData.GetData());
45 Объявляет — TArray<FString> String;
46 Вызывает FileAsString.ParseIntoArray( String, TEXT( "\r\n" ), true )
48 Перебор — for( const auto& StringLine : String )
50   Если ( StringLine.Contains( Marker ) )
52     Объявляет — TArray<FString> SeparatedParameters;
53     Вызывает StringLine.ParseIntoArray( SeparatedParameters, Marker, true )
55     Записывает в Result значение SeparatedParameters[SeparatedParameters.Num()-1]
56     Выходит из ближайшего цикла или switch — break;
60 Возвращает Result
```

<a id="sym-1265774"></a>

## FWindowsErrorReport::FWindowsErrorReport

Source/Runtime/CrashReportCore/Private/Windows/WindowsErrorReport.cpp, строка 64 · function

```
FWindowsErrorReport::FWindowsErrorReport(const FString & Directory)
```

AST · строки 64–67

```
65 Инициализирует — : FGenericErrorReport(Directory)
66 Пустое тело функции.
```

<a id="sym-1265775"></a>

## FWindowsErrorReport::Init

Source/Runtime/CrashReportCore/Private/Windows/WindowsErrorReport.cpp, строка 69 · function

```
void FWindowsErrorReport::Init()
```

AST · строки 69–74

```
71 Ветка препроцессора — #if WITH_CRASHREPORTER
72   Записывает в CrashHelperModule значение &FModuleManager::LoadModuleChecked<FCrashDebugHelperModule>(FName("CrashDebugHelper"))
```

<a id="sym-1265776"></a>

## FWindowsErrorReport::ShutDown

Source/Runtime/CrashReportCore/Private/Windows/WindowsErrorReport.cpp, строка 76 · function

```
void FWindowsErrorReport::ShutDown()
```

AST · строки 76–81

```
78 Ветка препроцессора — #if WITH_CRASHREPORTER
79   Вызывает CrashHelperModule->ShutdownModule()
```

<a id="sym-1265777"></a>

## FWindowsErrorReport::FindCrashedAppPath

Source/Runtime/CrashReportCore/Private/Windows/WindowsErrorReport.cpp, строка 83 · function

```
FString FWindowsErrorReport::FindCrashedAppPath() const
```

AST · строки 83–88

```
85 Объявляет — FString AppPath = FPaths::Combine(FPrimaryCrashProperties::Get()->BaseDir, FPrimaryCrashProperties::Get()->ExecutableName);
86 Обновляет AppPath операцией += с TEXT(".exe")
87 Возвращает AppPath
```

<a id="sym-1265778"></a>

## FWindowsErrorReport::DiagnoseReport

Source/Runtime/CrashReportCore/Private/Windows/WindowsErrorReport.cpp, строка 90 · function

```
FText FWindowsErrorReport::DiagnoseReport() const
```

AST · строки 90–122

```
93 Записывает в bValidCallstack значение false
95 Ветка препроцессора — #if WITH_CRASHREPORTER
97   Объявляет — auto CrashDebugHelper = CrashHelperModule ? CrashHelperModule->GetNew() : nullptr;
98   Если (!CrashDebugHelper)
101     Возвращает FText::FromString(TEXT("Failed to load CrashDebugHelper."))
104   Объявляет — FString DumpFilename;
105   Если (!FindFirstReportFileWithExtension(DumpFilename, TEXT(".dmp")))
107     Если (!FindFirstReportFileWithExtension(DumpFilename, TEXT(".mdmp")))
109       Возвращает LOCTEXT("MinidumpNotFound", "No minidump found for this crash.")
113   Если (!CrashDebugHelper->CreateMinidumpDiagnosticReport(ReportDirectory / DumpFilename))
115     Возвращает LOCTEXT("NoDebuggingSymbols", "You do not have any debugging symbols required to display the callstack for this crash.")
119   Записывает в bValidCallstack значение true
121 Возвращает FText()
```

<a id="sym-1265779"></a>

## TryGetDirectoryCreationTimeUtc

Source/Runtime/CrashReportCore/Private/Windows/WindowsErrorReport.cpp, строка 124 · function

```
bool TryGetDirectoryCreationTimeUtc(const FString & InDirectoryName,FDateTime & OutCreationTime)
```

AST · строки 124–145

```
126 Объявляет — FString DirectoryName(InDirectoryName);
127 Вызывает FPaths::MakePlatformFilename(DirectoryName)
129 Объявляет — WIN32_FILE_ATTRIBUTE_DATA Info;
130 Если (!GetFileAttributesExW(*DirectoryName, GetFileExInfoStandard, &Info))
132   Записывает в OutCreationTime значение FDateTime()
133   Возвращает false
136 Объявляет — SYSTEMTIME SysTime;
137 Если (!FileTimeToSystemTime(&Info.ftCreationTime, &SysTime))
139   Записывает в OutCreationTime значение FDateTime()
140   Возвращает false
143 Записывает в OutCreationTime значение FDateTime(SysTime.wYear, SysTime.wMonth, SysTime.wDay, SysTime.wHour, SysTime.wMinute, SysTime.wSecond)
144 Возвращает true
```

<a id="sym-1265780"></a>

## FWindowsErrorReport::FindMostRecentErrorReports

Source/Runtime/CrashReportCore/Private/Windows/WindowsErrorReport.cpp, строка 147 · function

```
void FWindowsErrorReport::FindMostRecentErrorReports(TArray<FString> & ErrorReportPaths,const FTimespan & MaxCrashReportAge)
```

AST · строки 147–189

```
149 Ветка препроцессора — #if WITH_CRASHREPORTER
150   Объявляет — auto& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
152   Объявляет — FDateTime MinCreationTime = FDateTime::UtcNow() - MaxCrashReportAge;
153   Объявляет — auto ReportFinder = MakeDirectoryVisitor([&](const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (bIsDirectory) { FDateTime CreationTime; if (TryGetDirectoryCreationTimeUtc(FilenameOrDirectory, CreationTime) && CreationTime > MinCreationTime && FCString::Strstr(FilenameOrDirectory, TEXT("UE-"))) { ErrorReportPaths.Add(FilenameOrDirectory); } } return true; });
167   Объявляет — TCHAR LocalAppDataPath[MAX_PATH];
168   Вызывает SHGetFolderPath(0, CSIDL_LOCAL_APPDATA, NULL, 0, LocalAppDataPath)
169   Вызывает PlatformFile.IterateDirectory(*(FString(LocalAppDataPath) / TEXT("Microsoft/Windows/WER/ReportQueue")), ReportFinder)
172   Если (ErrorReportPaths.Num() == 0)
174     Объявляет — TCHAR LocalAppDataPath[MAX_PATH];
175     Вызывает SHGetFolderPath( 0, CSIDL_COMMON_APPDATA, NULL, 0, LocalAppDataPath )
176     Вызывает PlatformFile.IterateDirectory( *(FString( LocalAppDataPath ) / TEXT( "Microsoft/Windows/WER/ReportQueue" )), ReportFinder )
179   Вызывает ErrorReportPaths.Sort([](const FString& L, const FString& R) { FDateTime CreationTimeL; TryGetDirectoryCreationTimeUtc(L, CreationTimeL); FDateTime CreationTimeR; TryGetDirectoryCreationTimeUtc(R, CreationTimeR); return CreationTimeL > CreationTimeR; })
```

<a id="sym-1265781"></a>

## FWindowsErrorReport::FindMostRecentErrorReports::__anonbac5e9830202

Source/Runtime/CrashReportCore/Private/Windows/WindowsErrorReport.cpp, строка 154 · function

```
FWindowsErrorReport::FindMostRecentErrorReports::__anonbac5e9830202(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 154–164

```
153 Захват лямбды — [&]
155 Если (bIsDirectory)
157   Объявляет — FDateTime CreationTime;
158   Если (TryGetDirectoryCreationTimeUtc(FilenameOrDirectory, CreationTime) && CreationTime > MinCreationTime && FCString::Strstr(FilenameOrDirectory, TEXT("UE-")))
160     Вызывает ErrorReportPaths.Add(FilenameOrDirectory)
163 Возвращает true
```

<a id="sym-1265782"></a>

## FWindowsErrorReport::FindMostRecentErrorReports::__anonbac5e9830302

Source/Runtime/CrashReportCore/Private/Windows/WindowsErrorReport.cpp, строка 180 · function

```
FWindowsErrorReport::FindMostRecentErrorReports::__anonbac5e9830302(const FString& L, const FString& R)
```

Лямбда AST · строки 180–187

```
179 Захват лямбды — []
181 Объявляет — FDateTime CreationTimeL;
182 Вызывает TryGetDirectoryCreationTimeUtc(L, CreationTimeL)
183 Объявляет — FDateTime CreationTimeR;
184 Вызывает TryGetDirectoryCreationTimeUtc(R, CreationTimeR)
186 Возвращает CreationTimeL > CreationTimeR
```

<a id="sym-1265783"></a>

## FAndroidErrorReport::FAndroidErrorReport

Source/Runtime/CrashReportCore/Public/Android/AndroidErrorReport.h, строка 21 · function

```
FAndroidErrorReport::FAndroidErrorReport()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1265784"></a>

## FAndroidErrorReport::FAndroidErrorReport

Source/Runtime/CrashReportCore/Public/Android/AndroidErrorReport.h, строка 29 · prototype

```
FAndroidErrorReport::FAndroidErrorReport(const FString & Directory)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265633)

Комментарий исходника

```
Discover all files in the crash report directory
@param Directory Full path to directory containing the report
```

<a id="sym-1265785"></a>

## FAndroidErrorReport::Init

Source/Runtime/CrashReportCore/Public/Android/AndroidErrorReport.h, строка 34 · prototype

```
void FAndroidErrorReport::Init()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265631)

Комментарий исходника

```
Load helper modules
```

<a id="sym-1265786"></a>

## FAndroidErrorReport::ShutDown

Source/Runtime/CrashReportCore/Public/Android/AndroidErrorReport.h, строка 39 · prototype

```
void FAndroidErrorReport::ShutDown()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265632)

Комментарий исходника

```
Unload helper modules
```

<a id="sym-1265787"></a>

## FAndroidErrorReport::DiagnoseReport

Source/Runtime/CrashReportCore/Public/Android/AndroidErrorReport.h, строка 43 · prototype

```
FText FAndroidErrorReport::DiagnoseReport() const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265634)

<a id="sym-1265788"></a>

## FAndroidErrorReport::FindMostRecentErrorReports

Source/Runtime/CrashReportCore/Public/Android/AndroidErrorReport.h, строка 49 · function

```
void FAndroidErrorReport::FindMostRecentErrorReports(TArray<FString> & ErrorReportPaths,const FTimespan & MaxCrashReportAge)
```

AST · строки 49–52

```
50 Пустое тело функции.
```

<a id="sym-1265789"></a>

## FAndroidErrorReport::FindCrashedAppPath

Source/Runtime/CrashReportCore/Public/Android/AndroidErrorReport.h, строка 57 · function

```
FString FAndroidErrorReport::FindCrashedAppPath() const
```

AST · строки 57–61

```
59 Объявляет — FString AppPath = FPaths::Combine(FPrimaryCrashProperties::Get()->BaseDir, FPrimaryCrashProperties::Get()->ExecutableName);
60 Возвращает AppPath
```

<a id="sym-1265790"></a>

## FAndroidErrorReport::FMergeInfo::FMergeInfo

Source/Runtime/CrashReportCore/Public/Android/AndroidErrorReport.h, строка 66 · prototype

```
FAndroidErrorReport::FMergeInfo::FMergeInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1265791"></a>

## FAndroidErrorReport::FMergeInfo::FMergeInfo

Source/Runtime/CrashReportCore/Public/Android/AndroidErrorReport.h, строка 69 · function

```
FAndroidErrorReport::FMergeInfo::FMergeInfo(FString MergeNameIn,EMergeType MergeTypeIn)
```

AST · строки 69–70

```
69 Инициализирует — : MergeName(MergeNameIn), MergeType(MergeTypeIn)
70 Пустое тело функции.
```

<a id="sym-1265792"></a>

## LexFromString

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 90 · function

```
void LexFromString(ECrashDescVersions & OutValue,const TCHAR * Buffer)
```

AST · строки 90–93

```
92 Записывает в OutValue значение (ECrashDescVersions)FCString::Atoi( Buffer )
```

<a id="sym-1265793"></a>

## LexFromString

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 95 · function

```
void LexFromString(ECrashDumpMode & OutValue,const TCHAR * Buffer)
```

AST · строки 95–98

```
97 Записывает в OutValue значение (ECrashDumpMode)FCString::Atoi( Buffer )
```

<a id="sym-1265794"></a>

## LexFromString

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 100 · function

```
void LexFromString(FEngineVersion & OutValue,const TCHAR * Buffer)
```

Передаёт управление FEngineVersion::Parse с аргументами  Buffer, OutValue . Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает FEngineVersion::Parse( Buffer, OutValue )
```

<a id="sym-1265795"></a>

## FCrashProperty::FCrashProperty

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 112 · prototype

```
FCrashProperty::FCrashProperty(const FString & InMainCategory,const FString & InSecondCategory,FPrimaryCrashProperties * InOwner)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265636)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1265796"></a>

## FCrashProperty::operator =

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 116 · prototype

```
FCrashProperty & FCrashProperty::operator =(const FString & NewValue)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265637)

Комментарий исходника

```
Assignment operator for string.
```

<a id="sym-1265797"></a>

## FCrashProperty::operator =

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 119 · prototype

```
FCrashProperty & FCrashProperty::operator =(const TCHAR * NewValue)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265638)

Комментарий исходника

```
Assignment operator for TCHAR*.
```

<a id="sym-1265798"></a>

## FCrashProperty::operator =

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 122 · prototype

```
FCrashProperty & FCrashProperty::operator =(const TArray<FString> & NewValue)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265639)

Комментарий исходника

```
Assignment operator for arrays.
```

<a id="sym-1265799"></a>

## FCrashProperty::operator =

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 125 · prototype

```
FCrashProperty & FCrashProperty::operator =(const bool NewValue)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265640)

Комментарий исходника

```
Assignment operator for bool.
```

<a id="sym-1265800"></a>

## FCrashProperty::operator =

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 128 · prototype

```
FCrashProperty & FCrashProperty::operator =(const int64 NewValue)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265641)

Комментарий исходника

```
Assignment operator for int64.
```

<a id="sym-1265801"></a>

## FCrashProperty::AsString

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 131 · prototype

```
const FString & FCrashProperty::AsString() const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265642)

Комментарий исходника

```
Getter for string, default.
```

<a id="sym-1265802"></a>

## FCrashProperty::AsBool

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 134 · prototype

```
bool FCrashProperty::AsBool() const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265643)

Комментарий исходника

```
Getter for bool.
```

<a id="sym-1265803"></a>

## FCrashProperty::AsInt64

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 137 · prototype

```
int64 FCrashProperty::AsInt64() const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265644)

Комментарий исходника

```
Getter for int64.
```

<a id="sym-1265804"></a>

## FCrashPropertyXmlNode::operator =

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 159 · prototype

```
FCrashPropertyXmlNode & FCrashPropertyXmlNode::operator =(const FXmlNode * Node)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265646)

Комментарий исходника

```
Assignment operator for .
```

<a id="sym-1265805"></a>

## FCrashPropertyXmlNode::operator =

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 163 · prototype

```
FCrashPropertyXmlNode & FCrashPropertyXmlNode::operator =(const TArray<FCrashThreadInfo> & ThreadsInfo)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265647)

Комментарий исходника

```
Assignment operator for converting ThreadsInfo into xml nodes
```

<a id="sym-1265806"></a>

## FCrashPropertyXmlNode::FCrashPropertyXmlNode

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 168 · prototype

```
FCrashPropertyXmlNode::FCrashPropertyXmlNode(const FString & InMainCategory,const FString & InSecondCategory,FPrimaryCrashProperties * InOwner)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265645)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1265807"></a>

## FPrimaryCrashProperties::FPrimaryCrashProperties

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 484 · prototype

```
FPrimaryCrashProperties::FPrimaryCrashProperties()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265648)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1265808"></a>

## FPrimaryCrashProperties::~FPrimaryCrashProperties

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 487 · function

```
FPrimaryCrashProperties::~FPrimaryCrashProperties()
```

AST · строки 487–490

```
489 Операция — delete XmlFile
```

<a id="sym-1265809"></a>

## FPrimaryCrashProperties::Set

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 494 · function

```
void FPrimaryCrashProperties::Set(FPrimaryCrashProperties * NewInstance)
```

Выполняет присваивание Singleton из NewInstance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 494–497

```
496 Записывает в Singleton значение NewInstance
```

<a id="sym-1265810"></a>

## FPrimaryCrashProperties::Get

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 502 · function

```
FPrimaryCrashProperties * FPrimaryCrashProperties::Get()
```

AST · строки 502–505

```
504 Возвращает Singleton
```

<a id="sym-1265811"></a>

## FPrimaryCrashProperties::IsValid

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 510 · function

```
bool FPrimaryCrashProperties::IsValid()
```

Результат определяет оператор != для левого операнда Singleton и правого операнда nullptr.

AST · строки 510–513

```
512 Возвращает Singleton != nullptr
```

<a id="sym-1265812"></a>

## FPrimaryCrashProperties::Shutdown

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 516 · prototype

```
void FPrimaryCrashProperties::Shutdown()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265649)

Комментарий исходника

```
Shutdowns the global instance.
```

<a id="sym-1265813"></a>

## FPrimaryCrashProperties::HasProcessedData

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 519 · function

```
bool FPrimaryCrashProperties::HasProcessedData() const
```

AST · строки 519–522

```
521 Возвращает CallStack.AsString().Len() > 0 && ErrorMessage.AsString().Len() > 0
```

<a id="sym-1265814"></a>

## FPrimaryCrashProperties::UpdateIDs

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 525 · prototype

```
void FPrimaryCrashProperties::UpdateIDs()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265650)

Комментарий исходника

```
Updates following properties: UserName, LoginID and EpicAccountID.
```

<a id="sym-1265815"></a>

## FPrimaryCrashProperties::SendPreUploadAnalytics

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 528 · prototype

```
void FPrimaryCrashProperties::SendPreUploadAnalytics()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265657)

Комментарий исходника

```
Sends this crash for analytics (before upload).
```

<a id="sym-1265816"></a>

## FPrimaryCrashProperties::SendPostUploadAnalytics

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 531 · prototype

```
void FPrimaryCrashProperties::SendPostUploadAnalytics(double Duration,bool bResult,int32 ResponseCode,uint32 PayloadSize,uint32 ReportCount)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265660)

Комментарий исходника

```
Sends this crash for analytics (after upload) with additional stats about the upload.
```

<a id="sym-1265817"></a>

## FPrimaryCrashProperties::Save

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 534 · prototype

```
void FPrimaryCrashProperties::Save()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265663)

Комментарий исходника

```
Saves the data.
```

<a id="sym-1265818"></a>

## FPrimaryCrashProperties::GetXmlFilepath

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 537 · function

```
const FString & FPrimaryCrashProperties::GetXmlFilepath()
```

Границы Ctags · строки 537–537

```
537 Возвращает XmlFilepath
```

<a id="sym-1265819"></a>

## FPrimaryCrashProperties::ReadXML

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 541 · prototype

```
void FPrimaryCrashProperties::ReadXML(const FString & CrashContextFilepath,const TCHAR * Buffer=nullptr)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265651)

Комментарий исходника

```
Reads previously set XML file. Optionally give a buffer to parse from. Any changes will be stored to CrashContextFilePath.
```

<a id="sym-1265820"></a>

## FPrimaryCrashProperties::UpdateDefaults

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 544 · prototype

```
void FPrimaryCrashProperties::UpdateDefaults()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265652)

Комментарий исходника

```
Sets the TimeOfCrash and calls UpdateIDs if the XMLFile is valid
```

<a id="sym-1265821"></a>

## FPrimaryCrashProperties::SetCrashGUID

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 547 · prototype

```
void FPrimaryCrashProperties::SetCrashGUID(const FString & Filepath)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265653)

Комментарий исходника

```
Sets the CrashGUID based on the report's path.
```

<a id="sym-1265822"></a>

## FPrimaryCrashProperties::GetCrashProperty

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 551 · function

```
void FPrimaryCrashProperties::GetCrashProperty(Type & out_ReadValue,const FString & MainCategory,const FString & SecondCategory) const
```

AST · строки 551–565

```
553 Если (XmlFile->IsValid())
555   Объявляет — const FXmlNode* MainNode = XmlFile->GetRootNode()->FindChildNode( MainCategory );
556   Если (MainNode)
558     Объявляет — const FXmlNode* CategoryNode = MainNode->FindChildNode( SecondCategory );
559     Если (CategoryNode)
561       Вызывает LexFromString( out_ReadValue, *FGenericCrashContext::UnescapeXMLString( CategoryNode->GetContent() ) )
```

<a id="sym-1265823"></a>

## FPrimaryCrashProperties::SetCrashProperty

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 569 · function

```
void FPrimaryCrashProperties::SetCrashProperty(const FString & MainCategory,const FString & SecondCategory,const Type & Value)
```

AST · строки 569–572

```
571 Вызывает SetCrashProperty( MainCategory, SecondCategory, *TTypeToString<Type>::ToString( Value ) )
```

<a id="sym-1265824"></a>

## FPrimaryCrashProperties::SetCrashProperty

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 575 · function

```
void FPrimaryCrashProperties::SetCrashProperty(const FString & MainCategory,const FString & SecondCategory,const FString & NewValue)
```

AST · строки 575–595

```
577 Если (XmlFile->IsValid())
579   Объявляет — FXmlNode* MainNode = XmlFile->GetRootNode()->FindChildNode( MainCategory );
580   Если (MainNode)
582     Объявляет — FXmlNode* CategoryNode = MainNode->FindChildNode( SecondCategory );
583     Объявляет — FString EscapedValue;
584     Вызывает FGenericCrashContext::AppendEscapedXMLString(EscapedValue, *NewValue)
585     Если (CategoryNode)
587       Вызывает CategoryNode->SetContent( EscapedValue )
589     Иначе
591       Вызывает MainNode->AppendChildNode( SecondCategory, EscapedValue )
```

<a id="sym-1265825"></a>

## FPrimaryCrashProperties::SetCrashProperty

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 598 · function

```
void FPrimaryCrashProperties::SetCrashProperty(const FString & MainCategory,const FString & SecondCategory,const FXmlNode * NewNode)
```

AST · строки 598–625

```
600 Если (XmlFile->IsValid())
602   Объявляет — FXmlNode* MainNode = XmlFile->GetRootNode()->FindChildNode(MainCategory);
603   Если (MainNode)
605     Объявляет — FXmlNode* CategoryNode = MainNode->FindChildNode(SecondCategory);
606     Объявляет — const FString& Content = NewNode->GetContent();
608     Если (!CategoryNode)
610       Объявляет — TFunction<void(FXmlNode*, const FXmlNode*)> AppendNode;
611       Записывает в AppendNode значение [&AppendNode](FXmlNode* DestNode, const FXmlNode* SourceNode) { DestNode->AppendChildNode(SourceNode->GetTag(), SourceNode->GetContent()); for (const FXmlNode *SourceChild : SourceNode->GetChildrenNodes()) { const TArray<FXmlNode *>& DestChildren = DestNode->GetChildrenNodes(); AppendNode(DestChildren.Last(), SourceChild); } }
621       Вызывает AppendNode(MainNode, NewNode)
```

<a id="sym-1265826"></a>

## FPrimaryCrashProperties::SetCrashProperty::__anon218e90f60102

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 612 · function

```
FPrimaryCrashProperties::SetCrashProperty::__anon218e90f60102(FXmlNode* DestNode, const FXmlNode* SourceNode)
```

Лямбда AST · строки 612–619

```
611 Захват лямбды — [&AppendNode]
613 Вызывает DestNode->AppendChildNode(SourceNode->GetTag(), SourceNode->GetContent())
614 Перебор — for (const FXmlNode *SourceChild : SourceNode->GetChildrenNodes())
616   Объявляет — const TArray<FXmlNode *>& DestChildren = DestNode->GetChildrenNodes();
617   Вызывает AppendNode(DestChildren.Last(), SourceChild)
```

<a id="sym-1265827"></a>

## FPrimaryCrashProperties::EncodeArrayStringAsXMLString

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 629 · prototype

```
FString FPrimaryCrashProperties::EncodeArrayStringAsXMLString(const TArray<FString> & ArrayString) const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265654)

Комментарий исходника

```
Encodes multi line property to be saved as single line.
```

<a id="sym-1265828"></a>

## FPrimaryCrashProperties::MakeCrashEventAttributes

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 631 · prototype

```
void FPrimaryCrashProperties::MakeCrashEventAttributes(TArray<FAnalyticsEventAttribute> & OutCrashAttributes) const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265662)

<a id="sym-1265829"></a>

## FCrashContext::FCrashContext

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 654 · function

```
FCrashContext::FCrashContext(const FString & CrashContextFilepath,bool bIsReadOnly=false)
```

AST · строки 654–657

```
655 Инициализирует — : FCrashContext(CrashContextFilepath, nullptr, bIsReadOnly)
656 Пустое тело функции.
```

<a id="sym-1265830"></a>

## FCrashContext::FCrashContext

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 660 · prototype

```
FCrashContext::FCrashContext(const FString & CrashContextFilepath,const TCHAR * Buffer,bool bIsReadOnly=false)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265664)

Комментарий исходника

```
Initializes an instance based on a in memory buffer.
```

<a id="sym-1265831"></a>

## FCrashContext::FCrashContext

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 662 · prototype

```
FCrashContext::FCrashContext(const FCrashContext &)
```

Явное объявление · строки 662–662

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1265832"></a>

## FCrashContext::operator =

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 663 · prototype

```
FCrashContext & FCrashContext::operator =(const FCrashContext &)
```

Явное объявление · строки 663–663

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1265833"></a>

## FCrashContext::SetupPrimaryCrashProperties

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 668 · prototype

```
void FCrashContext::SetupPrimaryCrashProperties()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265665)

Комментарий исходника

```
Initializes the primary crash property fields from the xml file
```

<a id="sym-1265834"></a>

## FCrashWERContext::FCrashWERContext

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 675 · prototype

```
FCrashWERContext::FCrashWERContext(const FString & WERXMLFilepath,bool bIsReadOnly=false)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265666)

Комментарий исходника

```
Initializes instance based on specified WER XML filepath.
```

<a id="sym-1265835"></a>

## FCrashWERContext::FCrashWERContext

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 677 · prototype

```
FCrashWERContext::FCrashWERContext(const FCrashWERContext &)
```

Явное объявление · строки 677–677

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1265836"></a>

## FCrashWERContext::operator =

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 678 · prototype

```
FCrashWERContext & FCrashWERContext::operator =(const FCrashWERContext &)
```

Явное объявление · строки 678–678

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1265837"></a>

## FCrashWERContext::InitializeEngineVersion

Source/Runtime/CrashReportCore/Public/CrashDescription.h, строка 681 · prototype

```
void FCrashWERContext::InitializeEngineVersion(const FString & BuildVersion,const FString & BranchName,uint32 BuiltFromCL)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265667)

Комментарий исходника

```
Initializes engine version from the separate components.
```

<a id="sym-1265838"></a>

## FCrashReportAnalytics::GetProvider

Source/Runtime/CrashReportCore/Public/CrashReportAnalytics.h, строка 25 · prototype

```
IAnalyticsProviderET & FCrashReportAnalytics::GetProvider()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265670)

Комментарий исходника

```
Return the provider instance. Not valid outside of Initialize/Shutdown calls.
Note: must check IsAvailable() first else this code will assert if the provider is not valid.
```

<a id="sym-1265839"></a>

## FCrashReportAnalytics::IsAvailable

Source/Runtime/CrashReportCore/Public/CrashReportAnalytics.h, строка 27 · function

```
bool FCrashReportAnalytics::IsAvailable()
```

Возвращает результат Analytics.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает Analytics.IsValid()
```

<a id="sym-1265840"></a>

## FCrashReportAnalytics::Initialize

Source/Runtime/CrashReportCore/Public/CrashReportAnalytics.h, строка 32 · prototype

```
void FCrashReportAnalytics::Initialize(const FString & EpicAccountId=FString ())
```

[Разбор связанной реализации](symbols-1266.md#sym-1265671)

Комментарий исходника

```
Called to initialize the singleton.
```

<a id="sym-1265841"></a>

## FCrashReportAnalytics::Shutdown

Source/Runtime/CrashReportCore/Public/CrashReportAnalytics.h, строка 34 · prototype

```
void FCrashReportAnalytics::Shutdown()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265672)

Комментарий исходника

```
Called to shut down the singleton
```

<a id="sym-1265842"></a>

## FFullCrashDumpEntry::FFullCrashDumpEntry

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 30 · function

```
FFullCrashDumpEntry::FFullCrashDumpEntry(const FString & InBranchName,const FString & InLocation,const bool bInExactMatch)
```

AST · строки 30–34

```
31 Инициализирует — : BranchName( InBranchName ) , Location( InLocation ) , bExactMatch( bInExactMatch )
34 Пустое тело функции.
```

<a id="sym-1265843"></a>

## FCrashReportCoreConfig::Get

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 54 · function

```
FCrashReportCoreConfig & FCrashReportCoreConfig::Get()
```

Границы Ctags · строки 54–58

```
56 Объявляет — static FCrashReportCoreConfig Instance;
57 Возвращает Instance
```

<a id="sym-1265844"></a>

## FCrashReportCoreConfig::FCrashReportCoreConfig

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 61 · prototype

```
FCrashReportCoreConfig::FCrashReportCoreConfig()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265673)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1265845"></a>

## FCrashReportCoreConfig::GetVersion

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 63 · function

```
const FString & FCrashReportCoreConfig::GetVersion() const
```

Границы Ctags · строки 63–66

```
65 Возвращает CrashReportClientVersion
```

<a id="sym-1265846"></a>

## FCrashReportCoreConfig::GetReceiverAddress

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 68 · function

```
const FString & FCrashReportCoreConfig::GetReceiverAddress() const
```

Границы Ctags · строки 68–71

```
70 Возвращает CrashReportReceiverIP
```

<a id="sym-1265847"></a>

## FCrashReportCoreConfig::GetDataRouterURL

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 73 · function

```
const FString & FCrashReportCoreConfig::GetDataRouterURL() const
```

Границы Ctags · строки 73–76

```
75 Возвращает DataRouterUrl
```

<a id="sym-1265848"></a>

## FCrashReportCoreConfig::GetDataRouterUnixSocket

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 78 · function

```
const FString & FCrashReportCoreConfig::GetDataRouterUnixSocket() const
```

Границы Ctags · строки 78–81

```
80 Возвращает DataRouterUnixSocket
```

<a id="sym-1265849"></a>

## FCrashReportCoreConfig::GetDiagnosticsFilename

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 83 · function

```
const FString & FCrashReportCoreConfig::GetDiagnosticsFilename() const
```

Границы Ctags · строки 83–86

```
85 Возвращает DiagnosticsFilename
```

<a id="sym-1265850"></a>

## FCrashReportCoreConfig::GetAllowToBeContacted

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 88 · function

```
bool FCrashReportCoreConfig::GetAllowToBeContacted() const
```

AST · строки 88–91

```
90 Возвращает bAllowToBeContacted
```

<a id="sym-1265851"></a>

## FCrashReportCoreConfig::GetHideAllowToBeContactedOption

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 93 · function

```
bool FCrashReportCoreConfig::GetHideAllowToBeContactedOption() const
```

AST · строки 93–96

```
95 Возвращает bHideAllowToBeContactedOption
```

<a id="sym-1265852"></a>

## FCrashReportCoreConfig::GetSendLogFile

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 98 · function

```
bool FCrashReportCoreConfig::GetSendLogFile() const
```

AST · строки 98–101

```
100 Возвращает bSendLogFile
```

<a id="sym-1265853"></a>

## FCrashReportCoreConfig::GetHideLogFilesOption

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 103 · function

```
bool FCrashReportCoreConfig::GetHideLogFilesOption() const
```

AST · строки 103–106

```
105 Возвращает bHideLogFilesOption
```

<a id="sym-1265854"></a>

## FCrashReportCoreConfig::GetHideRestartOption

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 108 · function

```
bool FCrashReportCoreConfig::GetHideRestartOption() const
```

AST · строки 108–111

```
110 Возвращает bHideRestartOption
```

<a id="sym-1265855"></a>

## FCrashReportCoreConfig::IsAllowedToCloseWithoutSending

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 113 · function

```
bool FCrashReportCoreConfig::IsAllowedToCloseWithoutSending() const
```

AST · строки 113–116

```
115 Возвращает bIsAllowedToCloseWithoutSending
```

<a id="sym-1265856"></a>

## FCrashReportCoreConfig::IsAllowedToSendWithoutDetailedInfo

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 118 · function

```
bool FCrashReportCoreConfig::IsAllowedToSendWithoutDetailedInfo() const
```

AST · строки 118–121

```
120 Возвращает bIsAllowedToSendWithoutDetailedInfo
```

<a id="sym-1265857"></a>

## FCrashReportCoreConfig::GetShowEndpointInTooltip

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 123 · function

```
bool FCrashReportCoreConfig::GetShowEndpointInTooltip() const
```

AST · строки 123–126

```
125 Возвращает bShowEndpointInTooltip
```

<a id="sym-1265858"></a>

## FCrashReportCoreConfig::GetCompanyName

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 128 · function

```
const FString & FCrashReportCoreConfig::GetCompanyName() const
```

Границы Ctags · строки 128–131

```
130 Возвращает CompanyName
```

<a id="sym-1265859"></a>

## FCrashReportCoreConfig::IsAllowedToCopyFilesToClipboard

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 134 · function

```
bool FCrashReportCoreConfig::IsAllowedToCopyFilesToClipboard() const
```

AST · строки 134–137

```
136 Возвращает bIsAllowedToCopyFilesToClipboard
```

<a id="sym-1265860"></a>

## FCrashReportCoreConfig::GetUserCommentSizeLimit

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 140 · function

```
int FCrashReportCoreConfig::GetUserCommentSizeLimit() const
```

AST · строки 140–143

```
142 Возвращает UserCommentSizeLimit
```

<a id="sym-1265861"></a>

## FCrashReportCoreConfig::SetAllowToBeContacted

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 145 · prototype

```
void FCrashReportCoreConfig::SetAllowToBeContacted(bool bNewValue)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265674)

<a id="sym-1265862"></a>

## FCrashReportCoreConfig::SetSendLogFile

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 146 · prototype

```
void FCrashReportCoreConfig::SetSendLogFile(bool bNewValue)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265675)

<a id="sym-1265863"></a>

## FCrashReportCoreConfig::ApplyProjectOverrides

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 149 · prototype

```
void FCrashReportCoreConfig::ApplyProjectOverrides(const FString & ConfigFilePath)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265676)

<a id="sym-1265864"></a>

## FCrashReportCoreConfig::SetProjectConfigOverrides

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 152 · prototype

```
void FCrashReportCoreConfig::SetProjectConfigOverrides(const FConfigFile & InConfigFile)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265677)

Комментарий исходника

```
Set config values that are determined by the crashing application saving a config file to the crash folder
```

<a id="sym-1265865"></a>

## FCrashReportCoreConfig::GetFullCrashDumpLocationForBranch

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 157 · prototype

```
FString FCrashReportCoreConfig::GetFullCrashDumpLocationForBranch(const FString & BranchName) const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265678)

Комментарий исходника

```
@return location for full crash dump for the specified branch.
```

<a id="sym-1265866"></a>

## FCrashReportCoreConfig::PrintSettingsToLog

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 162 · prototype

```
void FCrashReportCoreConfig::PrintSettingsToLog() const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265681)

Комментарий исходника

```
Prints the current settings to the log. Call once all applicable overrides has been applied.
```

<a id="sym-1265867"></a>

## FCrashReportCoreConfig::ReadFullCrashDumpConfigurations

Source/Runtime/CrashReportCore/Public/CrashReportCoreConfig.h, строка 166 · prototype

```
void FCrashReportCoreConfig::ReadFullCrashDumpConfigurations()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265679)

Комментарий исходника

```
Reads FFullCrashDumpEntry config entries.
```

<a id="sym-1265868"></a>

## FCrashReportCoreModule::StartupModule

Source/Runtime/CrashReportCore/Public/CrashReportCoreModule.h, строка 14 · prototype

```
void FCrashReportCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265684)

<a id="sym-1265869"></a>

## FCrashReportCoreModule::ShutdownModule

Source/Runtime/CrashReportCore/Public/CrashReportCoreModule.h, строка 15 · prototype

```
void FCrashReportCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265685)

<a id="sym-1265870"></a>

## FCrashReportCoreUnattended::FCrashReportCoreUnattended

Source/Runtime/CrashReportCore/Public/CrashReportCoreUnattended.h, строка 19 · prototype

```
FCrashReportCoreUnattended::FCrashReportCoreUnattended(FPlatformErrorReport & InErrorReport,bool InExitWhenComplete=true)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265686)

Комментарий исходника

```
Set up uploader object
@param ErrorReport Error report to upload
```

<a id="sym-1265871"></a>

## FCrashReportCoreUnattended::IsUploadComplete

Source/Runtime/CrashReportCore/Public/CrashReportCoreUnattended.h, строка 21 · function

```
bool FCrashReportCoreUnattended::IsUploadComplete()
```

AST · строки 21–21

```
21 Возвращает bUploadComplete
```

<a id="sym-1265872"></a>

## FCrashReportCoreUnattended::Tick

Source/Runtime/CrashReportCore/Public/CrashReportCoreUnattended.h, строка 29 · prototype

```
bool FCrashReportCoreUnattended::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265687)

Комментарий исходника

```
Update received every second
@param DeltaTime Time since last update, unused
@return Whether the updates should continue
```

<a id="sym-1265873"></a>

## FCrashReportCoreUnattended::StartTicker

Source/Runtime/CrashReportCore/Public/CrashReportCoreUnattended.h, строка 34 · prototype

```
void FCrashReportCoreUnattended::StartTicker()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265688)

Комментарий исходника

```
Begin calling Tick once a second
```

<a id="sym-1265874"></a>

## FCrashUploadBase::FCrashUploadBase

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 21 · prototype

```
FCrashUploadBase::FCrashUploadBase()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265695)

<a id="sym-1265875"></a>

## FCrashUploadBase::~FCrashUploadBase

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 23 · prototype

```
FCrashUploadBase::~FCrashUploadBase()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265696)

<a id="sym-1265876"></a>

## FCrashUploadBase::IsEnabled

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 28 · function

```
bool FCrashUploadBase::IsEnabled() const
```

Результат определяет оператор != для левого операнда State и правого операнда EUploadState::Disabled.

AST · строки 28–28

```
28 Возвращает State != EUploadState::Disabled
```

<a id="sym-1265877"></a>

## FCrashUploadBase::IsUploadCalled

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 33 · function

```
bool FCrashUploadBase::IsUploadCalled() const
```

AST · строки 33–33

```
33 Возвращает bUploadCalled
```

<a id="sym-1265878"></a>

## FCrashUploadBase::GetStatusText

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 38 · function

```
const FText & FCrashUploadBase::GetStatusText() const
```

Границы Ctags · строки 38–38

```
38 Возвращает UploadStateText
```

<a id="sym-1265879"></a>

## FCrashUploadBase::IsFinished

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 44 · function

```
bool FCrashUploadBase::IsFinished() const
```

Результат определяет оператор >= для левого операнда State и правого операнда EUploadState::FirstCompletedState.

AST · строки 44–47

```
46 Возвращает State >= EUploadState::FirstCompletedState
```

<a id="sym-1265880"></a>

## FCrashUploadBase::IsFinishedSuccessfully

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 52 · function

```
bool FCrashUploadBase::IsFinishedSuccessfully() const
```

Результат определяет оператор == для левого операнда State и правого операнда EUploadState::Finished.

AST · строки 52–55

```
54 Возвращает State == EUploadState::Finished
```

<a id="sym-1265881"></a>

## FCrashUploadBase::Cancel

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 57 · function

```
void FCrashUploadBase::Cancel()
```

Передаёт управление SetCurrentState с аргументами EUploadState::Cancelled. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает SetCurrentState(EUploadState::Cancelled)
```

<a id="sym-1265882"></a>

## FCrashUploadBase::IsInitialized

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 62 · function

```
bool FCrashUploadBase::IsInitialized()
```

AST · строки 62–62

```
62 Возвращает bInitialized
```

<a id="sym-1265883"></a>

## FCrashUploadBase::StaticInitialize

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 64 · prototype

```
void FCrashUploadBase::StaticInitialize(const FPlatformErrorReport & PlatformErrorReport)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265697)

<a id="sym-1265884"></a>

## FCrashUploadBase::StaticShutdown

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 66 · prototype

```
void FCrashUploadBase::StaticShutdown()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265698)

<a id="sym-1265885"></a>

## FCrashUploadBase::CompressData

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 94 · prototype

```
bool FCrashUploadBase::CompressData(const TArray<FString> & InPendingFiles,struct FCompressedData & OutCompressedData,TArray<uint8> & OutPostData,struct FCompressedHeader * OptionalHeader=nullptr)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265699)

<a id="sym-1265886"></a>

## FCrashUploadBase::ToString

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 101 · prototype

```
const TCHAR * FCrashUploadBase::ToString(EUploadState::Type InState)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265700)

Комментарий исходника

```
Get a string representation of the state, for logging purposes
@param State Value to stringize
@return Literal string value
```

<a id="sym-1265887"></a>

## FCrashUploadBase::SetCurrentState

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 107 · prototype

```
void FCrashUploadBase::SetCurrentState(EUploadState::Type InState)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265701)

Комментарий исходника

```
Set the current state, also updating the status text where necessary
@param State State the uploader is now in
```

<a id="sym-1265888"></a>

## FCrashUploadBase::AddReportToFailedList

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 112 · prototype

```
void FCrashUploadBase::AddReportToFailedList() const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265702)

Комментарий исходника

```
When failed, add the report to a file list containing reports to upload next time
```

<a id="sym-1265889"></a>

## FCrashUploadBase::CleanCrashReportDirectory

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 118 · prototype

```
void FCrashUploadBase::CleanCrashReportDirectory(const FString & CrashReportDirectory)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265703)

Комментарий исходника

```
Removes crash report folder once submitted to the crash reporting backend, as to not fill up server
-CleanCrashReports must be specified on the crash report client command line
```

<a id="sym-1265890"></a>

## FCrashUploadToReceiver::FCrashUploadToReceiver

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 164 · prototype

```
FCrashUploadToReceiver::FCrashUploadToReceiver(const FString & InReceiverAddress)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265704)

Комментарий исходника

```
Constructor: pings server 
@param ServerAddress Host IP of the crash report server
```

<a id="sym-1265891"></a>

## FCrashUploadToReceiver::~FCrashUploadToReceiver

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 169 · prototype

```
FCrashUploadToReceiver::~FCrashUploadToReceiver()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265705)

Комментарий исходника

```
Destructor for logging
```

<a id="sym-1265892"></a>

## FCrashUploadToReceiver::BeginUpload

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 175 · prototype

```
void FCrashUploadToReceiver::BeginUpload(const FPlatformErrorReport & PlatformErrorReport)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265707)

Комментарий исходника

```
Commence upload when ready
@param PlatformErrorReport Error report to upload files from
```

<a id="sym-1265893"></a>

## FCrashUploadToReceiver::SendCheckReportRequest

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 182 · prototype

```
bool FCrashUploadToReceiver::SendCheckReportRequest()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265708)

Комментарий исходника

```
Send a request to see if the server will accept this report
@return Whether request was successfully sent
```

<a id="sym-1265894"></a>

## FCrashUploadToReceiver::CompressAndSendData

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 187 · prototype

```
void FCrashUploadToReceiver::CompressAndSendData()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265709)

Комментарий исходника

```
Compresses all crash report files and sends one compressed file.
```

<a id="sym-1265895"></a>

## FCrashUploadToReceiver::AssignReportIdToPostDataBuffer

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 192 · prototype

```
void FCrashUploadToReceiver::AssignReportIdToPostDataBuffer()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265710)

Комментарий исходника

```
Convert the report name to single byte non-zero-terminated HTTP post data
```

<a id="sym-1265896"></a>

## FCrashUploadToReceiver::PostReportComplete

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 197 · prototype

```
void FCrashUploadToReceiver::PostReportComplete()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265711)

Комментарий исходника

```
Send a POST request to the server indicating that all the files for the current report have been sent
```

<a id="sym-1265897"></a>

## FCrashUploadToReceiver::OnProcessRequestComplete

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 205 · prototype

```
void FCrashUploadToReceiver::OnProcessRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265712)

Комментарий исходника

```
Callback from HTTP library when a request has completed
@param HttpRequest The request object
@param HttpResponse The response from the server
@param bSucceeded Whether a response was successfully received
```

<a id="sym-1265898"></a>

## FCrashUploadToReceiver::OnPingSuccess

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 210 · prototype

```
void FCrashUploadToReceiver::OnPingSuccess()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265713)

Комментарий исходника

```
Start uploading if BeginUpload has been called
```

<a id="sym-1265899"></a>

## FCrashUploadToReceiver::PingTimeout

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 218 · prototype

```
bool FCrashUploadToReceiver::PingTimeout(float DeltaTime)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265706)

Комментарий исходника

```
Callback a set amount of time after ping request was sent
@note Gets fired no matter whether ping response was received
@param Unused time since last call
@return Always returns false, meaning one-shot
```

<a id="sym-1265900"></a>

## FCrashUploadToReceiver::CheckPendingReportsForFilesToUpload

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 223 · prototype

```
void FCrashUploadToReceiver::CheckPendingReportsForFilesToUpload()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265714)

Комментарий исходника

```
If there a no pending files, look through pending reports for files to upload
```

<a id="sym-1265901"></a>

## FCrashUploadToReceiver::BeginUploadImpl

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 228 · prototype

```
void FCrashUploadToReceiver::BeginUploadImpl()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265715)

Комментарий исходника

```
Start uploading files, either when user presses Submit or Ping request succeeds, whichever is later
```

<a id="sym-1265902"></a>

## FCrashUploadToReceiver::CreateHttpRequest

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 233 · prototype

```
TSharedRef<IHttpRequest,ESPMode::ThreadSafe> FCrashUploadToReceiver::CreateHttpRequest()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265716)

Комментарий исходника

```
Create a request object and bind this class's response handler to it
```

<a id="sym-1265903"></a>

## FCrashUploadToReceiver::SendPingRequest

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 238 · prototype

```
void FCrashUploadToReceiver::SendPingRequest()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265717)

Комментарий исходника

```
Send a ping request to the server
```

<a id="sym-1265904"></a>

## FCrashUploadToReceiver::ParseServerResponse

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 246 · prototype

```
bool FCrashUploadToReceiver::ParseServerResponse(FHttpResponsePtr Response,bool & OutValidReport)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265718)

Комментарий исходника

```
Parse an XML response from the server for the success field
@param Response			Response to get message to parse from
@param OutValidReport	Answer from the server on whether to continue with this report upload
@return					Whether a valid response was received from the server
```

<a id="sym-1265905"></a>

## FCrashUploadToDataRouter::FCrashUploadToDataRouter

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 262 · prototype

```
FCrashUploadToDataRouter::FCrashUploadToDataRouter(const FString & InDataRouterUrl,const FString & InOptionalDataRouterUnixSocket)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265719)

Комментарий исходника

```
Constructor: pings server
@param ServerAddress Host IP of the crash report server
```

<a id="sym-1265906"></a>

## FCrashUploadToDataRouter::~FCrashUploadToDataRouter

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 267 · prototype

```
FCrashUploadToDataRouter::~FCrashUploadToDataRouter()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265720)

Комментарий исходника

```
Destructor for logging
```

<a id="sym-1265907"></a>

## FCrashUploadToDataRouter::BeginUpload

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 269 · prototype

```
void FCrashUploadToDataRouter::BeginUpload(const FPlatformErrorReport & PlatformErrorReport)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265721)

<a id="sym-1265908"></a>

## FCrashUploadToDataRouter::BeginUploadOptionalAttachments

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 275 · prototype

```
void FCrashUploadToDataRouter::BeginUploadOptionalAttachments(const FPlatformErrorReport & PlatformErrorReport)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265722)

Комментарий исходника

```
Compresses all optional attachments files and sends one compressed file.
Requires the base report to have been already sent (via BeginUpload).
```

<a id="sym-1265909"></a>

## FCrashUploadToDataRouter::CompressAndSendData

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 280 · prototype

```
void FCrashUploadToDataRouter::CompressAndSendData()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265723)

Комментарий исходника

```
Compresses all crash report files and sends one compressed file.
```

<a id="sym-1265910"></a>

## FCrashUploadToDataRouter::CreateHttpRequest

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 285 · prototype

```
TSharedRef<IHttpRequest,ESPMode::ThreadSafe> FCrashUploadToDataRouter::CreateHttpRequest()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265724)

Комментарий исходника

```
Create a request object and bind this class's response handler to it
```

<a id="sym-1265911"></a>

## FCrashUploadToDataRouter::OnProcessRequestComplete

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 293 · prototype

```
void FCrashUploadToDataRouter::OnProcessRequestComplete(FHttpRequestPtr HttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265725)

Комментарий исходника

```
Callback from HTTP library when a request has completed
@param HttpRequest The request object
@param HttpResponse The response from the server
@param bSucceeded Whether a response was successfully received
```

<a id="sym-1265912"></a>

## FCrashUploadToDataRouter::CheckPendingReportsForFilesToUpload

Source/Runtime/CrashReportCore/Public/CrashUpload.h, строка 299 · prototype

```
void FCrashUploadToDataRouter::CheckPendingReportsForFilesToUpload()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265726)

Комментарий исходника

```
If there a no pending files, look through pending reports for files to upload
```

<a id="sym-1265913"></a>

## FGenericErrorReport::FGenericErrorReport

Source/Runtime/CrashReportCore/Public/GenericErrorReport.h, строка 25 · function

```
FGenericErrorReport::FGenericErrorReport()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-1265914"></a>

## FGenericErrorReport::FGenericErrorReport

Source/Runtime/CrashReportCore/Public/GenericErrorReport.h, строка 33 · prototype

```
FGenericErrorReport::FGenericErrorReport(const FString & Directory)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265727)

Комментарий исходника

```
Discover all files in the crash report directory
@param Directory Full path to directory containing the report
```

<a id="sym-1265915"></a>

## FGenericErrorReport::Init

Source/Runtime/CrashReportCore/Public/GenericErrorReport.h, строка 38 · function

```
void FGenericErrorReport::Init()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-1265916"></a>

## FGenericErrorReport::ShutDown

Source/Runtime/CrashReportCore/Public/GenericErrorReport.h, строка 45 · function

```
void FGenericErrorReport::ShutDown()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-1265917"></a>

## FGenericErrorReport::SetUserComment

Source/Runtime/CrashReportCore/Public/GenericErrorReport.h, строка 54 · prototype

```
bool FGenericErrorReport::SetUserComment(const FText & UserComment)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265730)

Комментарий исходника

```
Write the provided comment into the error report
@param UserComment Information provided by the user to add to the report
@return Whether the comment was successfully written to the report
```

<a id="sym-1265918"></a>

## FGenericErrorReport::SetPrimaryCrashProperties

Source/Runtime/CrashReportCore/Public/GenericErrorReport.h, строка 57 · prototype

```
void FGenericErrorReport::SetPrimaryCrashProperties(FPrimaryCrashProperties & out_PrimaryCrashProperties)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265731)

Комментарий исходника

```
Sets properties specific to the processed crash. Used to convert the old data into the crash context format.
```

<a id="sym-1265919"></a>

## FGenericErrorReport::SetCrashReportClientVersion

Source/Runtime/CrashReportCore/Public/GenericErrorReport.h, строка 60 · prototype

```
void FGenericErrorReport::SetCrashReportClientVersion(const FString & InVersion)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265732)

Комментарий исходника

```
Sets the version string in the error report and saves the change
```

<a id="sym-1265920"></a>

## FGenericErrorReport::GetFilesToUpload

Source/Runtime/CrashReportCore/Public/GenericErrorReport.h, строка 66 · prototype

```
TArray<FString> FGenericErrorReport::GetFilesToUpload() const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265733)

Комментарий исходника

```
Provide full paths to all the report files
@return List of paths
```

<a id="sym-1265921"></a>

## FGenericErrorReport::GetOptionalAttachmentsToUpload

Source/Runtime/CrashReportCore/Public/GenericErrorReport.h, строка 72 · prototype

```
TArray<FString> FGenericErrorReport::GetOptionalAttachmentsToUpload() const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265734)

Комментарий исходника

```
Provide full paths to all the report's optional attachment files
@return List of paths
```

<a id="sym-1265922"></a>

## FGenericErrorReport::LoadWindowsReportXmlFile

Source/Runtime/CrashReportCore/Public/GenericErrorReport.h, строка 81 · prototype

```
bool FGenericErrorReport::LoadWindowsReportXmlFile(FString & OutString) const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265736)

Комментарий исходника

```
Load the WER XML file for this report
@note This is Windows specific and so shouldn't really be part of the public interface, but currently the server
is Windows-specific in its checking of reports, so this is needed.
@param OutString String to load the file into
@return Whether finding and loading the file succeeded
```

<a id="sym-1265923"></a>

## FGenericErrorReport::TryReadDiagnosticsFile

Source/Runtime/CrashReportCore/Public/GenericErrorReport.h, строка 86 · prototype

```
bool FGenericErrorReport::TryReadDiagnosticsFile()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265737)

Комментарий исходника

```
@return Whether the file was found and successfully read
```

<a id="sym-1265924"></a>

## FGenericErrorReport::GetReportDirectory

Source/Runtime/CrashReportCore/Public/GenericErrorReport.h, строка 91 · function

```
FString FGenericErrorReport::GetReportDirectory() const
```

AST · строки 91–94

```
93 Возвращает ReportDirectory
```

<a id="sym-1265925"></a>

## FGenericErrorReport::GetReportDirectoryLeafName

Source/Runtime/CrashReportCore/Public/GenericErrorReport.h, строка 99 · function

```
FString FGenericErrorReport::GetReportDirectoryLeafName() const
```

Возвращает результат FPaths::GetPathLeaf с аргументами ReportDirectory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–103

```
102 Возвращает FPaths::GetPathLeaf(ReportDirectory)
```

<a id="sym-1265926"></a>

## FGenericErrorReport::FindCrashedAppName

Source/Runtime/CrashReportCore/Public/GenericErrorReport.h, строка 108 · prototype

```
FString FGenericErrorReport::FindCrashedAppName() const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265739)

Комментарий исходника

```
Get the name of the crashed app from the report
```

<a id="sym-1265927"></a>

## FGenericErrorReport::FindCrashedAppPath

Source/Runtime/CrashReportCore/Public/GenericErrorReport.h, строка 113 · prototype

```
FString FGenericErrorReport::FindCrashedAppPath() const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265740)

Комментарий исходника

```
Get the full path of the crashed app from the report
```

<a id="sym-1265928"></a>

## FGenericErrorReport::HasFilesToUpload

Source/Runtime/CrashReportCore/Public/GenericErrorReport.h, строка 118 · function

```
bool FGenericErrorReport::HasFilesToUpload() const
```

AST · строки 118–121

```
120 Возвращает ReportFilenames.Num() != 0
```

<a id="sym-1265929"></a>

## FGenericErrorReport::FindFirstReportFileWithExtension

Source/Runtime/CrashReportCore/Public/GenericErrorReport.h, строка 128 · prototype

```
bool FGenericErrorReport::FindFirstReportFileWithExtension(FString & OutFilename,const TCHAR * Extension) const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265738)

Комментарий исходника

```
Look thought the list of report files to find one with the given extension
@return Whether a file with the extension was found
```

<a id="sym-1265930"></a>

## FGenericErrorReport::DeleteFiles

Source/Runtime/CrashReportCore/Public/GenericErrorReport.h, строка 133 · prototype

```
void FGenericErrorReport::DeleteFiles()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265735)

Комментарий исходника

```
Delete files from disk
```

<a id="sym-1265931"></a>

## FIOSErrorReport::FIOSErrorReport

Source/Runtime/CrashReportCore/Public/IOS/IOSErrorReport.h, строка 16 · function

```
FIOSErrorReport::FIOSErrorReport()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1265932"></a>

## FIOSErrorReport::Init

Source/Runtime/CrashReportCore/Public/IOS/IOSErrorReport.h, строка 23 · prototype

```
void FIOSErrorReport::Init()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265742)

Комментарий исходника

```
Load helper modules
```

<a id="sym-1265933"></a>

## FIOSErrorReport::ShutDown

Source/Runtime/CrashReportCore/Public/IOS/IOSErrorReport.h, строка 28 · prototype

```
void FIOSErrorReport::ShutDown()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265743)

Комментарий исходника

```
Unload helper modules
```

<a id="sym-1265934"></a>

## FIOSErrorReport::FIOSErrorReport

Source/Runtime/CrashReportCore/Public/IOS/IOSErrorReport.h, строка 34 · prototype

```
FIOSErrorReport::FIOSErrorReport(const FString & Directory)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265741)

Комментарий исходника

```
Discover all files in the crash report directory
@param Directory Full path to directory containing the report
```

<a id="sym-1265935"></a>

## FIOSErrorReport::DiagnoseReport

Source/Runtime/CrashReportCore/Public/IOS/IOSErrorReport.h, строка 40 · prototype

```
FText FIOSErrorReport::DiagnoseReport() const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265748)

Комментарий исходника

```
Parse the callstack from the Apple-style crash report log
@return UE crash diagnosis text
```

<a id="sym-1265936"></a>

## FIOSErrorReport::FindCrashedAppPath

Source/Runtime/CrashReportCore/Public/IOS/IOSErrorReport.h, строка 45 · prototype

```
FString FIOSErrorReport::FindCrashedAppPath() const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265744)

Комментарий исходника

```
Get the full path of the crashed app from the report (hides implementation in FGenericErrorReport)
```

<a id="sym-1265937"></a>

## FIOSErrorReport::FindMostRecentErrorReports

Source/Runtime/CrashReportCore/Public/IOS/IOSErrorReport.h, строка 51 · prototype

```
void FIOSErrorReport::FindMostRecentErrorReports(TArray<FString> & ErrorReportPaths,const FTimespan & MaxCrashReportAge)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265745)

Комментарий исходника

```
Look for the most recent Mac Error Report
@return Full path to the most recent report, or an empty string if none found
```

<a id="sym-1265938"></a>

## FLinuxErrorReport::FLinuxErrorReport

Source/Runtime/CrashReportCore/Public/Linux/LinuxErrorReport.h, строка 21 · function

```
FLinuxErrorReport::FLinuxErrorReport()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1265939"></a>

## FLinuxErrorReport::FLinuxErrorReport

Source/Runtime/CrashReportCore/Public/Linux/LinuxErrorReport.h, строка 29 · function

```
FLinuxErrorReport::FLinuxErrorReport(const FString & Directory)
```

AST · строки 29–32

```
30 Инициализирует — : FGenericErrorReport(Directory)
31 Пустое тело функции.
```

<a id="sym-1265940"></a>

## FLinuxErrorReport::DiagnoseReport

Source/Runtime/CrashReportCore/Public/Linux/LinuxErrorReport.h, строка 38 · function

```
FText FLinuxErrorReport::DiagnoseReport() const
```

Возвращает результат FText::FromString с аргументами "No local diagnosis on Linux". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FText::FromString("No local diagnosis on Linux")
```

<a id="sym-1265941"></a>

## FLinuxErrorReport::FindMostRecentErrorReports

Source/Runtime/CrashReportCore/Public/Linux/LinuxErrorReport.h, строка 47 · function

```
void FLinuxErrorReport::FindMostRecentErrorReports(TArray<FString> & ErrorReportPaths,const FTimespan & MaxCrashReportAge)
```

AST · строки 47–50

```
48 Пустое тело функции.
```

<a id="sym-1265942"></a>

## FLinuxErrorReport::FindCrashedAppPath

Source/Runtime/CrashReportCore/Public/Linux/LinuxErrorReport.h, строка 55 · function

```
FString FLinuxErrorReport::FindCrashedAppPath() const
```

AST · строки 55–59

```
57 Объявляет — FString AppPath = FPaths::Combine(FPrimaryCrashProperties::Get()->BaseDir, FPrimaryCrashProperties::Get()->ExecutableName);
58 Возвращает AppPath
```

<a id="sym-1265943"></a>

## FMacErrorReport::FMacErrorReport

Source/Runtime/CrashReportCore/Public/Mac/MacErrorReport.h, строка 16 · function

```
FMacErrorReport::FMacErrorReport()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1265944"></a>

## FMacErrorReport::Init

Source/Runtime/CrashReportCore/Public/Mac/MacErrorReport.h, строка 23 · prototype

```
void FMacErrorReport::Init()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265750)

Комментарий исходника

```
Load helper modules
```

<a id="sym-1265945"></a>

## FMacErrorReport::ShutDown

Source/Runtime/CrashReportCore/Public/Mac/MacErrorReport.h, строка 28 · prototype

```
void FMacErrorReport::ShutDown()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265751)

Комментарий исходника

```
Unload helper modules
```

<a id="sym-1265946"></a>

## FMacErrorReport::FMacErrorReport

Source/Runtime/CrashReportCore/Public/Mac/MacErrorReport.h, строка 34 · prototype

```
FMacErrorReport::FMacErrorReport(const FString & Directory)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265749)

Комментарий исходника

```
Discover all files in the crash report directory
@param Directory Full path to directory containing the report
```

<a id="sym-1265947"></a>

## FMacErrorReport::DiagnoseReport

Source/Runtime/CrashReportCore/Public/Mac/MacErrorReport.h, строка 40 · prototype

```
FText FMacErrorReport::DiagnoseReport() const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265756)

Комментарий исходника

```
Parse the callstack from the Apple-style crash report log
@return UE crash diagnosis text
```

<a id="sym-1265948"></a>

## FMacErrorReport::FindCrashedAppPath

Source/Runtime/CrashReportCore/Public/Mac/MacErrorReport.h, строка 45 · prototype

```
FString FMacErrorReport::FindCrashedAppPath() const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265752)

Комментарий исходника

```
Get the full path of the crashed app from the report (hides implementation in FGenericErrorReport)
```

<a id="sym-1265949"></a>

## FMacErrorReport::FindMostRecentErrorReports

Source/Runtime/CrashReportCore/Public/Mac/MacErrorReport.h, строка 51 · prototype

```
void FMacErrorReport::FindMostRecentErrorReports(TArray<FString> & ErrorReportPaths,const FTimespan & MaxCrashReportAge)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265753)

Комментарий исходника

```
Look for the most recent Mac Error Report
@return Full path to the most recent report, or an empty string if none found
```

<a id="sym-1265950"></a>

## FWindowsErrorReport::FWindowsErrorReport

Source/Runtime/CrashReportCore/Public/Windows/WindowsErrorReport.h, строка 16 · function

```
FWindowsErrorReport::FWindowsErrorReport()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1265951"></a>

## FWindowsErrorReport::Init

Source/Runtime/CrashReportCore/Public/Windows/WindowsErrorReport.h, строка 23 · prototype

```
void FWindowsErrorReport::Init()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265775)

Комментарий исходника

```
Load helper modules
```

<a id="sym-1265952"></a>

## FWindowsErrorReport::ShutDown

Source/Runtime/CrashReportCore/Public/Windows/WindowsErrorReport.h, строка 28 · prototype

```
void FWindowsErrorReport::ShutDown()
```

[Разбор связанной реализации](symbols-1266.md#sym-1265776)

Комментарий исходника

```
Unload helper modules
```

<a id="sym-1265953"></a>

## FWindowsErrorReport::FWindowsErrorReport

Source/Runtime/CrashReportCore/Public/Windows/WindowsErrorReport.h, строка 34 · prototype

```
FWindowsErrorReport::FWindowsErrorReport(const FString & Directory)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265774)

Комментарий исходника

```
Discover all files in the crash report directory
@param Directory Full path to directory containing the report
```

<a id="sym-1265954"></a>

## FWindowsErrorReport::DiagnoseReport

Source/Runtime/CrashReportCore/Public/Windows/WindowsErrorReport.h, строка 40 · prototype

```
FText FWindowsErrorReport::DiagnoseReport() const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265778)

Комментарий исходника

```
Provide the exception and a call-stack as plain text if possible
@note This can take quite a long time
```

<a id="sym-1265955"></a>

## FWindowsErrorReport::FindCrashedAppPath

Source/Runtime/CrashReportCore/Public/Windows/WindowsErrorReport.h, строка 45 · prototype

```
FString FWindowsErrorReport::FindCrashedAppPath() const
```

[Разбор связанной реализации](symbols-1266.md#sym-1265777)

Комментарий исходника

```
Get the full path of the crashed app from the report
```

<a id="sym-1265956"></a>

## FWindowsErrorReport::FindMostRecentErrorReports

Source/Runtime/CrashReportCore/Public/Windows/WindowsErrorReport.h, строка 51 · prototype

```
void FWindowsErrorReport::FindMostRecentErrorReports(TArray<FString> & ErrorReportPaths,const FTimespan & MaxCrashReportAge)
```

[Разбор связанной реализации](symbols-1266.md#sym-1265780)

Комментарий исходника

```
Look for the most recent Windows Error Reports
@return Full path to the most recent report, or an empty string if none found
```

<a id="sym-1265957"></a>

## BuildComputeShaderRootSignature

Source/Runtime/D3D12RHI/Internal/D3D12ShaderUtils.h, строка 19 · prototype

```
bool BuildComputeShaderRootSignature(const TConstArrayView<uint8> & ShaderCode,D3D12_RESOURCE_BINDING_TIER ResourceBindingTier,TRefCountPtr<ID3DBlob> & OutRootSigBlob,int32 & OutNativeBytecodeOffset)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269619)

Комментарий исходника

```
Build a serialized root signature for a compute shader from its UE shader blob.
Uses the same root signature construction logic as RHICreateComputeShader.

@param ShaderCode            Full UE shader blob (SRT + native bytecode + optional data)
@param ResourceBindingTier   Resource binding tier to use for the root signature layout
@param OutRootSigBlob        Receives the serialized root signature blob
@param OutNativeBytecodeOffset  Receives the offset to native DXBC/DXIL bytecode within ShaderCode
@return true on success
```

<a id="sym-1265958"></a>

## BuildGraphicsShaderRootSignature

Source/Runtime/D3D12RHI/Internal/D3D12ShaderUtils.h, строка 34 · prototype

```
bool BuildGraphicsShaderRootSignature(const TArray<uint8> ShaderBlobs[SF_NumGraphicsFrequencies],D3D12_RESOURCE_BINDING_TIER ResourceBindingTier,bool bHasInputLayout,TRefCountPtr<ID3DBlob> & OutRootSigBlob)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269620)

Комментарий исходника

```
Build a serialized root signature for a graphics PSO from per-stage UE shader blobs.

@param ShaderBlobs           Fixed array of full UE shader blobs indexed by EShaderFrequency
@param ResourceBindingTier   Resource binding tier to use for the root signature layout
@param bHasInputLayout       Whether the PSO has a vertex input layout
@param OutRootSigBlob        Receives the serialized root signature blob
@return true on success
```

<a id="sym-1265959"></a>

## TranslateBlendState

Source/Runtime/D3D12RHI/Internal/D3D12ShaderUtils.h, строка 48 · prototype

```
void TranslateBlendState(const FBlendStateInitializerRHI & Initializer,uint32 NumActiveRTs,D3D12_BLEND_DESC & OutDesc)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268967)

Комментарий исходника

```
Translate FBlendStateInitializerRHI to D3D12_BLEND_DESC.

@param Initializer   RHI blend state initializer
@param NumActiveRTs  Number of active render targets; slots beyond this are zeroed
@param OutDesc       Receives the translated D3D12_BLEND_DESC
```

<a id="sym-1265960"></a>

## TranslateRasterizerState

Source/Runtime/D3D12RHI/Internal/D3D12ShaderUtils.h, строка 59 · prototype

```
void TranslateRasterizerState(const FRasterizerStateInitializerRHI & Initializer,D3D12_RASTERIZER_DESC & OutDesc)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268961)

Комментарий исходника

```
Translate FRasterizerStateInitializerRHI to D3D12_RASTERIZER_DESC.

@param Initializer   RHI rasterizer state initializer
@param OutDesc       Receives the translated D3D12_RASTERIZER_DESC
```

<a id="sym-1265961"></a>

## TranslateDepthStencilState

Source/Runtime/D3D12RHI/Internal/D3D12ShaderUtils.h, строка 70 · prototype

```
void TranslateDepthStencilState(const FDepthStencilStateInitializerRHI & Initializer,bool bDepthBounds,D3D12_DEPTH_STENCIL_DESC1 & OutDesc)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268964)

Комментарий исходника

```
Translate FDepthStencilStateInitializerRHI to D3D12_DEPTH_STENCIL_DESC1.

@param Initializer   RHI depth/stencil state initializer
@param bDepthBounds  Whether depth bounds testing is enabled (caller resolves GSupportsDepthBoundsTest)
@param OutDesc       Receives the translated D3D12_DEPTH_STENCIL_DESC1
```

<a id="sym-1265962"></a>

## TranslateVertexDeclaration

Source/Runtime/D3D12RHI/Internal/D3D12ShaderUtils.h, строка 81 · prototype

```
void TranslateVertexDeclaration(const FVertexDeclarationElementList & Elements,TArray<D3D12_INPUT_ELEMENT_DESC> & OutElements)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269678)

Комментарий исходника

```
Translate a FVertexDeclarationElementList to a TArray<D3D12_INPUT_ELEMENT_DESC>.

@param Elements      UE vertex declaration element list
@param OutElements   Receives the translated D3D12 input element descs
```

<a id="sym-1265963"></a>

## InitializeD3D12PixelFormats

Source/Runtime/D3D12RHI/Internal/D3D12ShaderUtils.h, строка 91 · prototype

```
void InitializeD3D12PixelFormats(bool bUseD24)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268978)

Комментарий исходника

```
Initialize the GPixelFormats platform format fields for D3D12.

@param bUseD24  If true, PF_DepthStencil maps to R24G8_TYPELESS (D24_UNORM_S8_UINT);
                if false (default), it maps to R32G8X24_TYPELESS (D32_FLOAT_S8X24_UINT).
```

<a id="sym-1265964"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/D3D12RHI/Private/D3D12Access.h, строка 62 · prototype

```
ENUM_CLASS_FLAGS(ED3D12Access)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1265965"></a>

## ConvertToD3D12Access

Source/Runtime/D3D12RHI/Private/D3D12Access.h, строка 64 · function

```
ED3D12Access ConvertToD3D12Access(ERHIAccess InRHIAccess)
```

AST · строки 64–67

```
66 Возвращает static_cast<ED3D12Access>((static_cast<D3D12AccessUnderlyingType>(InRHIAccess)))
```

<a id="sym-1265966"></a>

## IsInvalidAccess

Source/Runtime/D3D12RHI/Private/D3D12Access.h, строка 69 · function

```
bool IsInvalidAccess(ED3D12Access InD3D12Access)
```

AST · строки 69–76

```
71 Возвращает ((EnumHasAnyFlags(InD3D12Access, ED3D12Access::ReadOnlyExclusiveMask) && EnumHasAnyFlags(InD3D12Access, ED3D12Access::WritableMask)) || (EnumHasAnyFlags(InD3D12Access, ED3D12Access::WriteOnlyExclusiveMask) && EnumHasAnyFlags(InD3D12Access, ED3D12Access::ReadableMask)) // Common should always be by itself || (EnumHasAnyFlags(InD3D12Access, ED3D12Access::Common) && !EnumHasOneFlag(InD3D12Access)))
```

<a id="sym-1265967"></a>

## IsValidAccess

Source/Runtime/D3D12RHI/Private/D3D12Access.h, строка 78 · function

```
bool IsValidAccess(ED3D12Access InD3D12Access)
```

AST · строки 78–81

```
80 Возвращает !IsInvalidAccess(InD3D12Access)
```

<a id="sym-1265968"></a>

## D3D12_ShouldLogD3DDebugWarnings

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 86 · function

```
bool D3D12_ShouldLogD3DDebugWarnings()
```

AST · строки 86–89

```
88 Возвращает GD3D12DebugCvar.GetValueOnAnyThread() > 1
```

<a id="sym-1265969"></a>

## D3D12_ShouldBreakOnD3DDebugErrors

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 91 · function

```
bool D3D12_ShouldBreakOnD3DDebugErrors()
```

AST · строки 91–94

```
93 Возвращает GD3D12DebugCvar.GetValueOnAnyThread() > 0 && GD3D12DebugCvar.GetValueOnAnyThread() != 4
```

<a id="sym-1265970"></a>

## D3D12_ShouldBreakOnD3DDebugWarnings

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 96 · function

```
bool D3D12_ShouldBreakOnD3DDebugWarnings()
```

AST · строки 96–99

```
98 Возвращает GD3D12DebugCvar.GetValueOnAnyThread() == 3
```

<a id="sym-1265971"></a>

## GetImplementationTypeFromCVarValue

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 115 · function

```
ED3D12BarrierImplementationType GetImplementationTypeFromCVarValue(int32 CVarValue)
```

AST · строки 115–128

```
118 Выбор ветви — switch (CVarValue)
120   Ветка default
121   Ветка 0
122     Возвращает ED3D12BarrierImplementationType::Invalid
123   Ветка 1
124     Возвращает ED3D12BarrierImplementationType::Legacy
125   Ветка 2
126     Возвращает ED3D12BarrierImplementationType::Enhanced
```

<a id="sym-1265972"></a>

## GetImplementationTypeString

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 130 · function

```
const TCHAR * GetImplementationTypeString(ED3D12BarrierImplementationType ImplType)
```

AST · строки 130–142

```
132 Выбор ветви — switch (ImplType)
134   Ветка ED3D12BarrierImplementationType::Legacy
135     Возвращает TEXT("Legacy")
136   Ветка ED3D12BarrierImplementationType::Enhanced
137     Возвращает TEXT("Enhanced")
138   Ветка default
139     Вызывает checkNoEntry()
140     Возвращает TEXT("Unknown")
```

<a id="sym-1265973"></a>

## D3D12_GetDredMode

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 170 · function

```
ED3D12DredMode D3D12_GetDredMode()
```

AST · строки 170–187

```
172 Если (UE::RHI::ShouldEnableGPUCrashFeature(*CVarD3D12EnableDRED, TEXT("dred")))
174   Возвращает ED3D12DredMode::Full
176 Иначе
176   Если (UE::RHI::ShouldEnableGPUCrashFeature(*CVarD3D12EnableLightweightDRED, TEXT("lightdred")))
179     Возвращает IsRHIDeviceIntel() ? ED3D12DredMode::Disabled : ED3D12DredMode::Lightweight
183   Иначе
185     Возвращает ED3D12DredMode::Disabled
```

<a id="sym-1265974"></a>

## MessageFilter::MessageFilter

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 221 · function

```
MessageFilter::MessageFilter(D3D12_MESSAGE_ID ID,const TCHAR * MessageSubString)
```

AST · строки 221–222

```
221 Инициализирует — : MessageID(ID), SubString(MessageSubString)
222 Пустое тело функции.
```

<a id="sym-1265975"></a>

## IsMessageFilteredOut

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 231 · function

```
bool IsMessageFilteredOut(D3D12_MESSAGE_SEVERITY Severity,D3D12_MESSAGE_ID ID,LPCSTR pDescription)
```

AST · строки 231–250

```
233 Если (Severity > GDebugLayerMinimumSeverity)
235   Возвращает true
238 Перебор — for (const MessageFilter& MessageToFilter : GIgnoreD3D12MessageArray)
240   Если (ID == MessageToFilter.MessageID)
242     Если ((MessageToFilter.SubString.IsEmpty()) || (FCStringAnsi::Strstr(pDescription, TCHAR_TO_ANSI(*MessageToFilter.SubString)) != nullptr))
244       Возвращает true
249 Возвращает false
```

<a id="sym-1265976"></a>

## LogD3D12Message

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 254 · function

```
bool LogD3D12Message(D3D12_MESSAGE_SEVERITY Severity,D3D12_MESSAGE_ID ID,LPCSTR pDescription)
```

AST · строки 254–289

```
256 Объявляет — bool bBreakOnLog = false;
258 Если (pDescription)
260   Если (IsMessageFilteredOut(Severity, ID, pDescription))
262     Возвращает false
265   Выбор ветви — switch (Severity)
267     Ветка D3D12_MESSAGE_SEVERITY_CORRUPTION
268     Ветка D3D12_MESSAGE_SEVERITY_ERROR
270       Вызывает UE_LOGF(LogD3D12RHI, Error, "[D3DDebug] %ls", ANSI_TO_TCHAR(pDescription))
271       Записывает в bBreakOnLog значение D3D12_ShouldBreakOnD3DDebugErrors()
272       Выходит из ближайшего цикла или switch — break;
274     Ветка D3D12_MESSAGE_SEVERITY_WARNING
276       Вызывает UE_LOGF(LogD3D12RHI, Warning, "[D3DDebug] %ls", ANSI_TO_TCHAR(pDescription))
277       Записывает в bBreakOnLog значение D3D12_ShouldBreakOnD3DDebugWarnings()
278       Выходит из ближайшего цикла или switch — break;
280     Ветка default
282       Вызывает UE_LOGF(LogD3D12RHI, Log, "[D3DDebug] %ls", ANSI_TO_TCHAR(pDescription))
283       Выходит из ближайшего цикла или switch — break;
288 Возвращает bBreakOnLog
```

<a id="sym-1265977"></a>

## CheckD3DStoredMessages

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 291 · function

```
bool CheckD3DStoredMessages(ID3D12Device * Device)
```

AST · строки 291–348

```
293 Объявляет — bool bResult = false;
295 Объявляет — TRefCountPtr<ID3D12Debug> d3dDebug;
296 Если (SUCCEEDED(D3D12GetDebugInterface(__uuidof(ID3D12Debug), (void**)d3dDebug.GetInitReference())))
298   Объявляет — TRefCountPtr<ID3D12InfoQueue> d3dInfoQueue;
299   Если (SUCCEEDED(Device->QueryInterface(__uuidof(ID3D12InfoQueue), (void**)d3dInfoQueue.GetInitReference())))
301     Объявляет — D3D12_MESSAGE* d3dMessage = nullptr;
302     Объявляет — SIZE_T AllocateSize = 0;
304     Объявляет — int StoredMessageCount = d3dInfoQueue->GetNumStoredMessagesAllowedByRetrievalFilter();
305     Цикл — for (int MessageIndex = 0; MessageIndex < StoredMessageCount; MessageIndex++)
307       Объявляет — SIZE_T MessageLength = 0;
308       Объявляет — HRESULT hr = d3dInfoQueue->GetMessage(MessageIndex, nullptr, &MessageLength);
318       Если (MessageLength > AllocateSize)
320         Если (d3dMessage)
322           Вызывает FMemory::Free(d3dMessage)
323           Записывает в d3dMessage значение nullptr
324           Записывает в AllocateSize значение 0
327         Записывает в d3dMessage значение (D3D12_MESSAGE*)FMemory::Malloc(MessageLength)
328         Записывает в AllocateSize значение MessageLength
331       Если (d3dMessage)
334         Записывает в hr значение d3dInfoQueue->GetMessage(MessageIndex, d3dMessage, &MessageLength)
336         Записывает в bResult значение LogD3D12Message(d3dMessage->Severity, d3dMessage->ID, d3dMessage->pDescription)
339     Вызывает d3dInfoQueue->ClearStoredMessages()
340     Если (AllocateSize > 0)
342       Вызывает FMemory::Free(d3dMessage)
347 Возвращает bResult
```

<a id="sym-1265978"></a>

## D3DVectoredExceptionHandler

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 355 · function

```
LONG __stdcall D3DVectoredExceptionHandler(EXCEPTION_POINTERS * InInfo)
```

AST · строки 355–382

```
358 Если (InInfo->ExceptionRecord->ExceptionCode == _FACDXGI)
361   Если (GD3D12CallBackCookie == 0)
363     Объявляет — FD3D12DynamicRHI* const D3D12RHI = FD3D12DynamicRHI::GetD3DRHI();
364     Если (D3D12RHI && D3D12RHI->HasAdapter() && CheckD3DStoredMessages(D3D12RHI->GetAdapter().GetD3DDevice()))
367       Если (FPlatformMisc::IsDebuggerPresent())
371         Вызывает UE_DEBUG_BREAK()
377   Возвращает EXCEPTION_CONTINUE_EXECUTION
381 Возвращает EXCEPTION_CONTINUE_SEARCH
```

<a id="sym-1265979"></a>

## D3D12MessageCallBack

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 386 · function

```
void D3D12MessageCallBack(D3D12_MESSAGE_CATEGORY Category,D3D12_MESSAGE_SEVERITY Severity,D3D12_MESSAGE_ID ID,LPCSTR pDescription,void * pContext)
```

AST · строки 386–397

```
388 Объявляет — bool bBreakOnLog = LogD3D12Message(Severity, ID, pDescription);
390 Если (FPlatformMisc::IsDebuggerPresent() && bBreakOnLog)
393   Вызывает GLog->Flush()
394   Вызывает UE_DEBUG_BREAK()
```

<a id="sym-1265980"></a>

## FTransientUniformBufferAllocator::~FTransientUniformBufferAllocator

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 401 · function

```
FTransientUniformBufferAllocator::~FTransientUniformBufferAllocator()
```

AST · строки 401–407

```
403 Если (Adapter)
405   Вызывает Adapter->ReleaseTransientUniformBufferAllocator(this)
```

<a id="sym-1265981"></a>

## FTransientUniformBufferAllocator::Cleanup

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 409 · function

```
void FTransientUniformBufferAllocator::Cleanup()
```

AST · строки 409–413

```
411 Вызывает ClearResource()
412 Записывает в Adapter значение nullptr
```

<a id="sym-1265982"></a>

## FD3D12AdapterDesc::FD3D12AdapterDesc

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 415 · prototype

```
FD3D12AdapterDesc::FD3D12AdapterDesc()
```

Явное объявление · строки 415–415

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1265983"></a>

## FD3D12AdapterDesc::FD3D12AdapterDesc

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 417 · function

```
FD3D12AdapterDesc::FD3D12AdapterDesc(const DXGI_ADAPTER_DESC & InDesc,int32 InAdapterIndex,const FD3D12DeviceBasicInfo & DeviceInfo)
```

AST · строки 417–432

```
418 Инициализирует — : Desc(InDesc) , AdapterIndex(InAdapterIndex) , MaxSupportedFeatureLevel(DeviceInfo.MaxFeatureLevel) , MaxSupportedShaderModel(DeviceInfo.MaxShaderModel) , ResourceBindingTier(DeviceInfo.ResourceBindingTier) , ResourceHeapTier(DeviceInfo.ResourceHeapTier) , MaxRHIFeatureLevel(DeviceInfo.MaxRHIFeatureLevel) , bTileBasedRenderer(DeviceInfo.bTileBasedRenderer) , bUMA(DeviceInfo.bUMA) , bCacheCoherentUMA(DeviceInfo.bCacheCoherentUMA) , bSupportsGPUUploadHeaps(DeviceInfo.bSupportsGPUUploadHeaps) , bSupportsWaveOps(DeviceInfo.bSupportsWaveOps) , bSupportsAtomic64(DeviceInfo.bSupportsAtomic64)
431 Пустое тело функции.
```

<a id="sym-1265984"></a>

## FD3D12AdapterDesc::IsValid

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 434 · function

```
bool FD3D12AdapterDesc::IsValid() const
```

AST · строки 434–437

```
436 Возвращает MaxSupportedFeatureLevel != (D3D_FEATURE_LEVEL)0 && AdapterIndex >= 0
```

<a id="sym-1265985"></a>

## FD3D12AdapterDesc::EnumAdapters

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 440 · function

```
HRESULT FD3D12AdapterDesc::EnumAdapters(int32 AdapterIndex,DXGI_GPU_PREFERENCE GpuPreference,IDXGIFactory2 * DxgiFactory2,IDXGIFactory6 * DxgiFactory6,IDXGIAdapter ** TempAdapter)
```

AST · строки 440–450

```
442 Если (!DxgiFactory6 || GpuPreference == DXGI_GPU_PREFERENCE_UNSPECIFIED)
444   Возвращает DxgiFactory2->EnumAdapters(AdapterIndex, TempAdapter)
446 Иначе
448   Возвращает DxgiFactory6->EnumAdapterByGpuPreference(AdapterIndex, GpuPreference, IID_PPV_ARGS(TempAdapter))
```

<a id="sym-1265986"></a>

## FD3D12AdapterDesc::EnumAdapters

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 452 · function

```
HRESULT FD3D12AdapterDesc::EnumAdapters(IDXGIFactory2 * DxgiFactory2,IDXGIFactory6 * DxgiFactory6,IDXGIAdapter ** TempAdapter) const
```

Возвращает результат EnumAdapters с аргументами AdapterIndex, GpuPreference, DxgiFactory2, DxgiFactory6, TempAdapter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает EnumAdapters(AdapterIndex, GpuPreference, DxgiFactory2, DxgiFactory6, TempAdapter)
```

<a id="sym-1265987"></a>

## FD3D12Adapter::FD3D12Adapter

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 458 · function

```
FD3D12Adapter::FD3D12Adapter(FD3D12AdapterDesc & DescIn)
```

AST · строки 458–503

```
459 Инициализирует — : Desc(DescIn) , RootSignatureManager(this) , PipelineStateCache(this) , DefaultContextRedirector(this, ED3D12QueueType::Direct, true) #if USE_STATIC_ROOT_SIGNATURE , StaticGraphicsRootSignature(this) , StaticGraphicsWithConstantsRootSignature(this) , StaticComputeRootSignature(this) , StaticComputeWithConstantsRootSignature(this) #if PLATFORM_SUPPORTS_BINDLESS_RENDERING , StaticBindlessGraphicsRootSignature(this) , StaticBindlessGraphicsWithConstantsRootSignature(this) , StaticBindlessComputeRootSignature(this) , StaticBindlessComputeWithConstantsRootSignature(this) #endif , StaticRayTracingGlobalRootSignature(this) , StaticRayTracingLocalRootSignature(this) #endif #if PLATFORM_SUPPORTS_BINDLESS_RENDERING , BindlessDescriptorAllocator(this)
481 Вызывает FMemory::Memzero(&UploadHeapAllocator, sizeof(UploadHeapAllocator))
482 Вызывает FMemory::Memzero(&Devices, sizeof(Devices))
484 Объявляет — uint32 MaxGPUCount = 1;
485 Ветка препроцессора — #if WITH_MGPU
486   Вызывает FParse::Value(FCommandLine::Get(), TEXT("MaxGPUCount="), MaxGPUCount)
488   Если (FParse::Param(FCommandLine::Get(), TEXT("VMGPU")))
490     Записывает в GVirtualMGPU значение 1
491     Вызывает UE_LOGF(LogD3D12RHI, Log, "Enabling virtual multi-GPU mode")
495 Если (GVirtualMGPU)
497   Записывает в Desc.NumDeviceNodes значение FMath::Min<uint32>(MaxGPUCount, MAX_NUM_GPUS)
499 Иначе
501   Записывает в Desc.NumDeviceNodes значение FMath::Min3<uint32>(Desc.NumDeviceNodes, MaxGPUCount, (uint32)MAX_NUM_GPUS)
```

<a id="sym-1265988"></a>

## FD3D12Adapter::CreateRootDevice

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 505 · function

```
void FD3D12Adapter::CreateRootDevice(bool bWithDebug)
```

AST с фрагментами · строки 505–843

```
507 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FD3D12Adapter::CreateRootDevice)
511 Ветка препроцессора — #if PLATFORM_WINDOWS || !UE_BUILD_SHIPPING
512   Ветка препроцессора — #if PLATFORM_WINDOWS
513     Объявляет — bool bWithGPUValidation = (FParse::Param(FCommandLine::Get(), TEXT("d3d12gpuvalidation")) || FParse::Param(FCommandLine::Get(), TEXT("gpuvalidation")));
515     Обновляет bWithDebug операцией |= с bWithGPUValidation
517   Если (bWithDebug)
519     Объявляет — TRefCountPtr<ID3D12Debug> DebugController;
520     Объявляет — HRESULT hr = D3D12GetDebugInterface(IID_PPV_ARGS(DebugController.GetInitReference()));
521     Если (SUCCEEDED(hr))
523       Вызывает DebugController->EnableDebugLayer()
524       Записывает в bDebugDevice значение true
526       Ветка препроцессора — #if PLATFORM_WINDOWS
527         Если (bWithGPUValidation)
529           Объявляет — TRefCountPtr<ID3D12Debug1> DebugController1;
530           Вызывает VERIFYD3D12RESULT(DebugController->QueryInterface(IID_PPV_ARGS(DebugController1.GetInitReference())))
531           Вызывает DebugController1->SetEnableGPUBasedValidation(true)
532           Вызывает SetEmitDrawEvents(true)
536     Иначе
538       Вызывает UE_LOGF(LogD3D12RHI, Fatal, "Failed to create D3D debug interface, error %x. The debug interface requires the D3D12 SDK Layers. Please install the Graphics Tools for Windows. See: https://docs.microsoft.com/en-us/windows/uwp/gaming/use-the-directx-runtime-and-visual-studio-graphics-diagnostic-features", hr)
542   Вызывает FGenericCrashContext::SetEngineData(TEXT("RHI.D3DDebug"), bWithDebug ? TEXT("true") : TEXT("false"))
543   Ветка препроцессора — #if PLATFORM_WINDOWS
544     Вызывает UE_LOGF(LogD3D12RHI, Log, "InitD3DDevice: -D3DDebug = %ls -D3D12GPUValidation = %ls", bWithDebug ? TEXT("on") : TEXT("off"), bWithGPUValidation ? TEXT("on") : TEXT("off"))
545     Ветка препроцессора — #else
546       Вызывает UE_LOGF(LogD3D12RHI, Log, "InitD3DDevice: -D3DDebug = %ls -D3D12GPUValidation = off", bWithDebug ? TEXT("on") : TEXT("off"))
550 Ветка препроцессора — #if PLATFORM_WINDOWS
552   Ветка препроцессора — #if NV_AFTERMATH
553     Если (IsRHIDeviceNVIDIA())
555       Вызывает UE::RHICore::Nvidia::Aftermath::InitializeBeforeDeviceCreation()
556       Вызывает UE::RHICore::Nvidia::Aftermath::SetLateShaderAssociateCallback(UE::RHICore::Nvidia::Aftermath::D3D12::CreateShaderAssociations)
561   Объявляет — bool bDRED = false;
562   Объявляет — bool bDREDMarkersOnly = false;
563   Объявляет — bool bDREDContext = false;
565   Объявляет — HMODULE d3d12DllHandle = (HMODULE)FPlatformProcess::GetDllHandle(TEXT("d3d12.dll"));
566   Операция — typedef HRESULT(WINAPI* FD3D12GetInterface)(REFCLSID, REFIID, void**);
568   Если (d3d12DllHandle)
570     Объявляет — FD3D12GetInterface D3D12GetInterfaceFnPtr = (FD3D12GetInterface)(void*)(GetProcAddress(d3d12DllHandle, "D3D12GetInterface"));
572     Если (D3D12GetInterfaceFnPtr != nullptr)
574       Если (D3D12_GetDredMode() == ED3D12DredMode::Full)
576         Объявляет — TRefCountPtr<ID3D12DeviceRemovedExtendedDataSettings> DredSettings;
577         Объявляет — HRESULT hr = D3D12GetInterfaceFnPtr(CLSID_D3D12DeviceRemovedExtendedData, IID_PPV_ARGS(DredSettings.GetInitReference()));
580         Если (SUCCEEDED(hr))
583           Вызывает DredSettings->SetAutoBreadcrumbsEnablement(D3D12_DRED_ENABLEMENT_FORCED_ON)
584           Вызывает DredSettings->SetPageFaultEnablement(D3D12_DRED_ENABLEMENT_FORCED_ON)
586           Записывает в bDRED значение true
587           Записывает в bDREDMarkersOnly значение false
588           Вызывает SetEmitDrawEvents(true)
589           Вызывает UE_LOGF(LogD3D12RHI, Log, "[DRED] DRED enabled")
591         Иначе
593           Вызывает UE_LOGF(LogD3D12RHI, Log, "[DRED] DRED requested but interface was not found, hresult: %x. DRED only works on Windows 10 1903+.", hr)
596         Ветка препроцессора — #ifdef __ID3D12DeviceRemovedExtendedDataSettings1_INTERFACE_DEFINED__
597           Объявляет — TRefCountPtr<ID3D12DeviceRemovedExtendedDataSettings1> DredSettings1;
598           Записывает в hr значение D3D12GetInterfaceFnPtr(CLSID_D3D12DeviceRemovedExtendedData, IID_PPV_ARGS(DredSettings1.GetInitReference()))
600           Если (SUCCEEDED(hr))
602             Вызывает DredSettings1->SetBreadcrumbContextEnablement(D3D12_DRED_ENABLEMENT_FORCED_ON)
603             Записывает в bDREDContext значение true
604             Вызывает UE_LOGF(LogD3D12RHI, Log, "[DRED] Dred breadcrumb context enabled")
608       Иначе
608         Если (D3D12_GetDredMode() == ED3D12DredMode::Lightweight)
610           Ветка препроцессора — #ifdef __ID3D12DeviceRemovedExtendedDataSettings2_INTERFACE_DEFINED__
611             Объявляет — TRefCountPtr<ID3D12DeviceRemovedExtendedDataSettings2> DredSettings2;
612             Объявляет — HRESULT hr = D3D12GetInterfaceFnPtr(CLSID_D3D12DeviceRemovedExtendedData, IID_PPV_ARGS(DredSettings2.GetInitReference()));
614             Если (SUCCEEDED(hr))
616               Вызывает DredSettings2->SetBreadcrumbContextEnablement(D3D12_DRED_ENABLEMENT_FORCED_ON)
617               Записывает в bDREDContext значение true
618               Вызывает UE_LOGF(LogD3D12RHI, Log, "[DRED] Dred breadcrumb context enabled")
621               Вызывает DredSettings2->SetAutoBreadcrumbsEnablement(D3D12_DRED_ENABLEMENT_FORCED_ON)
622               Вызывает DredSettings2->SetPageFaultEnablement(D3D12_DRED_ENABLEMENT_FORCED_ON)
624               Записывает в bDREDMarkersOnly значение true
625               Вызывает DredSettings2->UseMarkersOnlyAutoBreadcrumbs(true)
626               Вызывает SetEmitDrawEvents(true)
627               Вызывает UE_LOGF(LogD3D12RHI, Log, "[DRED] Using lightweight DRED.")
629             Иначе
631               Вызывает UE_LOGF(LogD3D12RHI, Log, "[DRED] Lightweight DRED requested but interface was not found, hresult: %x. DRED only works on Windows 10 1903+.", hr)
633             Ветка препроцессора — #else
634               Вызывает UE_LOGF(LogD3D12RHI, Log, "[DRED] Lightweight DRED unsupported.")
641   Вызывает FGenericCrashContext::SetEngineData(TEXT("RHI.DRED"), bDRED ? TEXT("true") : TEXT("false"))
642   Вызывает FGenericCrashContext::SetEngineData(TEXT("RHI.DREDMarkersOnly"), bDREDMarkersOnly ? TEXT("true") : TEXT("false"))
643   Вызывает FGenericCrashContext::SetEngineData(TEXT("RHI.DREDContext"), bDREDContext && bDRED ? TEXT("true") : TEXT("false"))
647 Ветка препроцессора — #if USE_PIX
648   Вызывает UE_LOGF(LogD3D12RHI, Log, "Emitting draw events for PIX profiling.")
649   Вызывает SetEmitDrawEvents(true)
652 Вызывает CreateDXGIFactory(bWithDebug)
655 Объявляет — TRefCountPtr<IDXGIAdapter> TempAdapter;
657 Вызывает EnumAdapters(TempAdapter.GetInitReference())
659 Вызывает VERIFYD3D12RESULT(TempAdapter->QueryInterface(IID_PPV_ARGS(DxgiAdapter.GetInitReference())))
661 Объявляет — bool bDeviceCreated = false;
662 Ветка препроцессора — #if !PLATFORM_CPU_ARM_FAMILY && (PLATFORM_WINDOWS)
663   Если (IsRHIDeviceAMD() && FD3D12DynamicRHI::GetD3DRHI()->GetAmdAgsContext())
665     Объявляет — auto* CVarDisableEngineAndAppRegistration = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.DisableEngineAndAppRegistration"));
667     Объявляет — const bool bDisableEngineRegistration = IsShaderDevelopmentModeEnabled() || (CVarDisableEngineAndAppRegistration && CVarDisableEngineAndAppRegistration->GetValueOnAnyThread() != 0);
669     Объявляет — const bool bDisableAppRegistration = bDisableEngineRegistration || !FApp::HasProjectName();
672     Объявляет — AGSDX12DeviceCreationParams AmdDeviceCreationParams = { GetAdapter(), // IDXGIAdapter* pAdapter; __uuidof(**(RootDevice.GetInitReference())), // IID iid; GetFeatureLevel(), // D3D_FEATURE_LEVEL FeatureLevel; };
678     Объявляет — AGSDX12ExtensionParams AmdExtensionParams;
679     Вызывает FMemory::Memzero(&AmdExtensionParams, sizeof(AmdExtensionParams))
683     Объявляет — FString EngineName = FApp::GetEpicProductIdentifier() + FEngineVersion::Current().ToString(EVersionComponent::Minor);
684     Записывает в AmdExtensionParams.pEngineName значение bDisableEngineRegistration ? TEXT("") : *EngineName
685     Записывает в AmdExtensionParams.engineVersion значение AGS_UNSPECIFIED_VERSION
689     Записывает в AmdExtensionParams.pAppName значение bDisableAppRegistration ? TEXT("") : FApp::GetProjectName()
690     Записывает в AmdExtensionParams.appVersion значение AGS_UNSPECIFIED_VERSION
696     Записывает в AmdExtensionParams.uavSlot значение 0
698     Объявляет — AGSDX12ReturnedParams DeviceCreationReturnedParams;
699     Вызывает FMemory::Memzero(&DeviceCreationReturnedParams, sizeof(DeviceCreationReturnedParams))
700     Объявляет — AGSReturnCode DeviceCreation = agsDriverExtensionsDX12_CreateDevice( FD3D12DynamicRHI::GetD3DRHI()->GetAmdAgsContext(), &AmdDeviceCreationParams, &AmdExtensionParams, &DeviceCreationReturnedParams );
707     Если (DeviceCreation == AGS_SUCCESS)
709       Записывает в RootDevice значение DeviceCreationReturnedParams.pDevice
711       Операция — static_assert(sizeof(AGSDX12ReturnedParams::ExtensionsSupported) == sizeof(uint32));
712       Объявляет — uint32 AMDSupportedExtensionFlags;
713       Вызывает FMemory::Memcpy(&AMDSupportedExtensionFlags, &DeviceCreationReturnedParams.extensionsSupported, sizeof(uint32))
714       Вызывает FD3D12DynamicRHI::GetD3DRHI()->SetAmdSupportedExtensionFlags(AMDSupportedExtensionFlags)
716       Записывает в bDeviceCreated значение true
721 Ветка препроцессора — #if INTEL_EXTENSIONS
722   Если (IsRHIDeviceIntel() && UE::RHICore::AllowVendorDevice())
724     Объявляет — ID3D12Device* Device = nullptr;
726     Вызывает VERIFYD3D12RESULT(D3D12CreateDevice( GetAdapter(), D3D_FEATURE_LEVEL_11_0, IID_PPV_ARGS(&Device) ))
732     Объявляет — INTCExtensionInfo INTCExtensionInfo{};
733     Если (INTCExtensionContext* IntelExtensionContext = CreateIntelExtensionsContext(Device, INTCExtensionInfo, GetD3DAdapterDesc().DeviceId))
735       Вызывает EnableIntelAtomic64Support(IntelExtensionContext, INTCExtensionInfo)
737       Вызывает DestroyIntelExtensionsContext(IntelExtensionContext)
740     Вызывает Device->Release()
744 Если (!bDeviceCreated)
746   Ветка препроцессора — #if INTEL_EXTENSIONS
747     Если (IsRHIDeviceIntel() && UE::RHICore::AllowVendorDevice())
750       Вызывает EnableIntelAppDiscovery(GRHIDeviceId)
752       Ветка препроцессора — #if INTEL_GPU_CRASH_DUMPS
753         Вызывает UE::RHICore::Intel::GPUCrashDumps::InitializeBeforeDeviceCreation(GRHIDeviceId)
761   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(D3D12CreateDevice)
762   Вызывает VERIFYD3D12RESULT(D3D12CreateDevice( GetAdapter(), GetFeatureLevel(), IID_PPV_ARGS(RootDevice.GetInitReference()) ))
770 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
771   Если (!CVarResidencyManagement.GetValueOnAnyThread())
773     Вызывает UE_LOGF(LogD3D12RHI, Log, "D3D12 resource residency management is disabled.")
774     Записывает в GEnableResidencyManagement значение false
778 Ветка препроцессора — #if NV_AFTERMATH
779   Если (IsRHIDeviceNVIDIA())
781     Вызывает UE::RHICore::Nvidia::Aftermath::D3D12::InitializeDevice(RootDevice)
785 Ветка препроцессора — #if PLATFORM_WINDOWS
786   Если (bWithDebug)
789     Записывает в ExceptionHandlerHandle значение AddVectoredExceptionHandler(1, D3DVectoredExceptionHandler)
793 Ветка препроцессора — #if D3D12_SUPPORTS_DXGI_DEBUG
794   Если (bWithDebug)
797     Записывает в DxgiDebugDllHandle значение (HMODULE)FPlatformProcess::GetDllHandle(TEXT("dxgidebug.dll"))
798     Если (DxgiDebugDllHandle)
800       Операция — typedef HRESULT(WINAPI* FDXGIGetDebugInterface)(REFIID, void**);
801       Объявляет — FDXGIGetDebugInterface DXGIGetDebugInterfaceFnPtr = (FDXGIGetDebugInterface)(void*)(GetProcAddress(DxgiDebugDllHandle, "DXGIGetDebugInterface"));
802       Если (DXGIGetDebugInterfaceFnPtr != nullptr)
804         Вызывает DXGIGetDebugInterfaceFnPtr(IID_PPV_ARGS(DXGIDebug.GetInitReference()))
810 Ветка препроцессора — #if UE_BUILD_DEBUG && D3D12_SUPPORTS_INFO_QUEUE
812   Объявляет — TRefCountPtr<ID3D12Debug> d3dDebug;
813   Если (SUCCEEDED(RootDevice->QueryInterface(__uuidof(ID3D12Debug), (void**)d3dDebug.GetInitReference())))
815     Объявляет — TRefCountPtr<ID3D12InfoQueue> d3dInfoQueue;
816     Если (SUCCEEDED(d3dDebug->QueryInterface(__uuidof(ID3D12InfoQueue), (void**)d3dInfoQueue.GetInitReference())))
818       Вызывает d3dInfoQueue->SetBreakOnSeverity(D3D12_MESSAGE_SEVERITY_CORRUPTION, D3D12_ShouldBreakOnD3DDebugErrors())
819       Вызывает d3dInfoQueue->SetBreakOnSeverity(D3D12_MESSAGE_SEVERITY_ERROR, D3D12_ShouldBreakOnD3DDebugErrors())
820       Вызывает d3dInfoQueue->SetBreakOnSeverity(D3D12_MESSAGE_SEVERITY_WARNING, D3D12_ShouldBreakOnD3DDebugWarnings())
825 Ветка препроцессора — #if WITH_MGPU
826   Записывает в GNumExplicitGPUsForRendering значение 1
827   Если (Desc.NumDeviceNodes > 1)
829     Записывает в GNumExplicitGPUsForRendering значение Desc.NumDeviceNodes
830     Вызывает UE_LOGF(LogD3D12RHI, Log, "Enabling multi-GPU with %d nodes", Desc.NumDeviceNodes)
834 Если (RootDevice)
836   Если (CVarD3D12RHIStablePowerState.GetValueOnAnyThread() == 2)
838     Объявляет — bool bWorked = SUCCEEDED(RootDevice->SetStablePowerState(true));
840     Вызывает checkf(bWorked, TEXT("Enabling state power state requires Windows developer mode to be enabled."))
```

<a id="sym-1265989"></a>

## FD3D12Adapter::CreateD3DInfoQueue

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 846 · function

```
void FD3D12Adapter::CreateD3DInfoQueue()
```

AST с фрагментами · строки 846–1016

```
848 Ветка препроцессора — #if !(UE_BUILD_SHIPPING && WITH_EDITOR) && D3D12_SUPPORTS_INFO_QUEUE
849   Объявляет — ID3D12InfoQueue* pd3dInfoQueue = nullptr;
850   Вызывает VERIFYD3D12RESULT(RootDevice->QueryInterface(__uuidof(ID3D12InfoQueue), (void**)&pd3dInfoQueue))
851   Если (pd3dInfoQueue)
853     Объявляет — D3D12_INFO_QUEUE_FILTER NewFilter;
854     Вызывает FMemory::Memzero(&NewFilter, sizeof(NewFilter))
857     Объявляет — const bool bLogWarnings = D3D12_ShouldBreakOnD3DDebugWarnings() || D3D12_ShouldLogD3DDebugWarnings();
858     Объявляет — D3D12_MESSAGE_SEVERITY DenySeverity[] = { D3D12_MESSAGE_SEVERITY_INFO, D3D12_MESSAGE_SEVERITY_WARNING };
859     Записывает в NewFilter.DenyList.NumSeverities значение 1 + (bLogWarnings ? 0 : 1)
860     Записывает в NewFilter.DenyList.pSeverityList значение DenySeverity
862     Объявляет — TArray<D3D12_MESSAGE_ID, TInlineAllocator<16>> DenyIds = { // The Pixel Shader expects a Render Target View bound to slot 0, but the PSO indicates that none will be bound. // This typically happens when a non-depth-only pixel shader is used for depth-only rendering. D3D12_MESSAGE_ID_CREATEGRAPHICSPIPELINESTATE_RENDERTARGETVIEW_NOT_SET, // QUERY_BEGIN_ABANDONING_PREVIOUS_RESULTS - The RHI exposes the interface to make and issue queries and a separate interface to use that data. // Currently there is a situation where queries are issued and the results may be ignored on purpose. Filtering out this message so it doesn't
			//		swarm the debug spew and mask other important warnings
			//D3D12_MESSAGE_ID_QUERY_BEGIN_ABANDONING_PREVIOUS_RESULTS,
			//D3D12_MESSAGE_ID_QUERY_END_ABANDONING_PREVIOUS_RESULTS,

			// D3D12_MESSAGE_ID_CREATEINPUTLAYOUT_EMPTY_LAYOUT - This is a warning that gets triggered if you use a null vertex declaration,
			//       which we want to do when the vertex shader is generating vertices based on ID.
			D3D12_MESSAGE_ID_CREATEINPUTLAYOUT_EMPTY_LAYOUT,

			// D3D12_MESSAGE_ID_COMMAND_LIST_DRAW_INDEX_BUFFER_TOO_SMALL - This warning gets triggered by Slate draws which are actually using a valid index range.
			//		The invalid warning seems to only happen when VS 2012 is installed.  Reported to MS.  
			//		There is now an assert in DrawIndexedPrimitive to catch any valid errors reading from the index buffer outside of range.
			//D3D12_MESSAGE_ID_COMMAND_LIST_DRAW_INDEX_BUFFER_TOO_SMALL,

			// D3D12_MESSAGE_ID_DEVICE_DRAW_RENDERTARGETVIEW_NOT_SET - This warning gets triggered by shadow depth rendering because the shader outputs
			//		a color but we don't bind a color render target. That is safe as writes to unbound render targets are discarded. // Also, batched elements triggers it when rendering outside of scene rendering as it outputs to the GBuffer containing normals which is not bound. //(D3D12_MESSAGE_ID)3146081, // D3D12_MESSAGE_ID_DEVICE_DRAW_RENDERTARGETVIEW_NOT_SET, // BUGBUG: There is a D3D12_MESSAGE_ID_DEVICE_DRAW_DEPTHSTENCILVIEW_NOT_SET, why not one for RT? // D3D12_MESSAGE_ID_CLEARDEPTHSTENCILVIEW_MISMATCHINGCLEARVALUE/D3D12_MESSAGE_ID_CLEARRENDERTARGETVIEW_MISMATCHINGCLEARVALUE - // This warning gets triggered by ClearDepthStencilView/ClearRenderTargetView because when the resource was created // it wasn't passed an optimized clear color (see CreateCommitedResource). This shows up a lot and is very noisy.
			D3D12_MESSAGE_ID_CLEARRENDERTARGETVIEW_MISMATCHINGCLEARVALUE,
			D3D12_MESSAGE_ID_CLEARDEPTHSTENCILVIEW_MISMATCHINGCLEARVALUE,

			// D3D12_MESSAGE_ID_EXECUTECOMMANDLISTS_GPU_WRITTEN_READBACK_RESOURCE_MAPPED - This warning gets triggered by ExecuteCommandLists.
			//		if it contains a readback resource that still has mapped subresources when executing a command list that performs a copy operation to the resource.
			//		This may be ok if any data read from the readback resources was flushed by calling Unmap() after the resourcecopy operation completed.
			//		We intentionally keep the readback resources persistently mapped.
			D3D12_MESSAGE_ID_EXECUTECOMMANDLISTS_GPU_WRITTEN_READBACK_RESOURCE_MAPPED,

			// This error gets generated on the first run when you install a new driver. The code handles this error properly and resets the PipelineLibrary,
			// so we can safely ignore this message. It could possibly be avoided by adding driver version to the PSO cache filename, but an average user is unlikely
			// to be interested in keeping PSO caches associated with old drivers around on disk, so it's better to just reset. D3D12_MESSAGE_ID_CREATEPIPELINELIBRARY_DRIVERVERSIONMISMATCH, // D3D complain about overlapping GPU addresses when aliasing DataBuffers in the same command list when using the Transient Allocator - it looks like // it ignored the aliasing barriers to validate, and probably can't check them when called from IASetVertexBuffers because it only has GPU Virtual Addresses then
			D3D12_MESSAGE_ID_HEAP_ADDRESS_RANGE_INTERSECTS_MULTIPLE_BUFFERS,

			// Ignore draw vertex buffer not set or too small - these are warnings and if the shader doesn't read from it it's fine. This happens because vertex
			// buffers are not removed from the cache, but only get removed when another buffer is set at the same slot or when the buffer gets destroyed.
			D3D12_MESSAGE_ID_COMMAND_LIST_DRAW_VERTEX_BUFFER_NOT_SET,
			D3D12_MESSAGE_ID_COMMAND_LIST_DRAW_VERTEX_BUFFER_TOO_SMALL,

			// D3D12 complains when a buffer is created with a specific initial resource state while all buffers are currently created in COMMON state. The 
			// next transition is then done use state promotion. It's just a warning and we need to keep track of the correct initial state as well for upcoming // internal transitions. D3D12_MESSAGE_ID_CREATERESOURCE_STATE_IGNORED, #if ENABLE_RESIDENCY_MANAGEMENT // TODO: Remove this when the debug layers work for executions which are guarded by a fence D3D12_MESSAGE_ID_INVALID_USE_OF_NON_RESIDENT_RESOURCE, #endif // When optimizing the graph DirectML tries various configurations to check if meta command can be used. // If a particular configuration is not supported the debug log message will be displayed. // For large DirectML graphs there can be dozens of messages like this. // This is safe to ignore D3D12_MESSAGE_ID_META_COMMAND_UNSUPPORTED_PARAMS, // D3D Agility SDK bug (version 614) where scratch allocation memory for BuildRaytracingAccelerationStructure is always computed using build size // while operation is update and needs less memory (verified by MS and will be fixed in the next Agility SDK) // See: UE-222685 to remove again from Deny list after Agility SDK upgrade D3D12_MESSAGE_ID_HEAP_ADDRESS_RANGE_HAS_NO_RESOURCE, #if D3D12RHI_SUPPORTS_LEGACY_BARRIERS // This happens a lot because when we perform copies we'll transition a resource into the COPY_DEST or COPY_SRC state temporarily and then
			// transition it back into whatever state it was in before. Often there's no work done between that transition out of COPY_[DEST|SRC] and the next // transition. We already try to minimize this by identifying back-to-back barriers that can be combined, or nullify each other, but it still // happens when there are other barriers in-between. Short of tracking barriers by resource in the batcher, I don't see a way to avoid it given // current architecture. The warning is quite noisy so turning it off should help us recognize more actionable and important warnings. D3D12_MESSAGE_ID_RESOURCE_BARRIER_DUPLICATE_SUBRESOURCE_TRANSITIONS, #endif };
946     Ветка препроцессора — #if PLATFORM_DESKTOP
947       Если (!FWindowsPlatformMisc::VerifyWindowsVersion(10, 0, 18363))
950         Вызывает DenyIds.Add(D3D12_MESSAGE_ID_COPY_DESCRIPTORS_INVALID_RANGES)
954     Вызывает GIgnoreD3D12MessageArray.Add(MessageFilter(D3D12_MESSAGE_ID_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INVALID, TEXT("exceeds end of the virtual address range of Heap")))
956     Если (GSupportsEfficientAsyncCompute)
962       Вызывает GIgnoreD3D12MessageArray.Add(MessageFilter(D3D12_MESSAGE_ID_RESOURCE_BARRIER_BEFORE_AFTER_MISMATCH, TEXT("does not match with the state (0x40: D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE) specified in preceding")))
963       Вызывает GIgnoreD3D12MessageArray.Add(MessageFilter(D3D12_MESSAGE_ID_RESOURCE_BARRIER_BEFORE_AFTER_MISMATCH, TEXT("does not match with the state (0x8: D3D12_RESOURCE_STATE_UNORDERED_ACCESS) specified in preceding")))
967     Цикл — for (int i = 0; i < DenyIds.Num(); i++)
969       Вызывает GIgnoreD3D12MessageArray.Add(MessageFilter(DenyIds[i], TEXT("")))
972     Записывает в NewFilter.DenyList.NumIDs значение DenyIds.Num()
973     Записывает в NewFilter.DenyList.pIDList значение DenyIds.GetData()
975     Вызывает pd3dInfoQueue->PushStorageFilter(&NewFilter)
978     Вызывает pd3dInfoQueue->SetBreakOnSeverity(D3D12_MESSAGE_SEVERITY_ERROR, D3D12_ShouldBreakOnD3DDebugErrors())
984     Если (bLogWarnings)
986       Вызывает pd3dInfoQueue->SetBreakOnSeverity(D3D12_MESSAGE_SEVERITY_WARNING, D3D12_ShouldBreakOnD3DDebugWarnings())
991     Объявляет — ID3D12InfoQueue1* pd3dInfoQueue1 = nullptr;
992     Вызывает RootDevice->QueryInterface(__uuidof(ID3D12InfoQueue1), (void**)&pd3dInfoQueue1)
993     Если (pd3dInfoQueue1)
995       Объявляет — void* ParamContext = this;
998       Вызывает pd3dInfoQueue1->RegisterMessageCallback(D3D12MessageCallBack, D3D12_MESSAGE_CALLBACK_IGNORE_FILTERS, ParamContext, &GD3D12CallBackCookie)
999       Вызывает pd3dInfoQueue1->SetMuteDebugOutput(true)
1002       Записывает в GDebugLayerMinimumSeverity значение (bLogWarnings) ? D3D12_MESSAGE_SEVERITY_WARNING : D3D12_MESSAGE_SEVERITY_ERROR
1004       Если (GD3D12CallBackCookie == 0)
1006         Вызывает UE_LOGF(LogD3D12RHI, Log, "ID3D12InfoQueue1::RegisterMessageCallback failed.")
1009       Вызывает pd3dInfoQueue1->Release()
1013     Вызывает pd3dInfoQueue->Release()
```

<a id="sym-1265990"></a>

## FD3D12Adapter::GetOrCreateTransientHeapCache

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1018 · function

```
FD3D12TransientHeapCache & FD3D12Adapter::GetOrCreateTransientHeapCache()
```

Границы Ctags · строки 1018–1026

```
1020 Если (!TransientMemoryCache)
1022   Записывает в TransientMemoryCache значение FD3D12TransientHeapCache::Create(this)
1025 Возвращает static_cast<FD3D12TransientHeapCache&>(*TransientMemoryCache)
```

<a id="sym-1265991"></a>

## FD3D12Adapter::InitializeDevices

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1028 · function

```
void FD3D12Adapter::InitializeDevices()
```

AST с фрагментами · строки 1028–1638

```
1030 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FD3D12Adapter::InitializeDevices)
1032 Вызывает check(IsInGameThread())
1035 Вызывает FlushRenderingCommands()
1038 Объявляет — bool bWithD3DDebug = GRHIGlobals.IsDebugLayerEnabled;
1041 Если (!RootDevice)
1043   Вызывает CreateRootDevice(bWithD3DDebug)
1046   Если (D3D12RHI_ShouldForceCompatibility())
1048     Вызывает UE_LOGF(LogD3D12RHI, Log, "Forcing D3D12 compatibility.")
1050   Иначе
1052     Ветка препроцессора — #if D3D12_MAX_DEVICE_INTERFACE >= 1
1053       Если (SUCCEEDED(RootDevice->QueryInterface(IID_PPV_ARGS(RootDevice1.GetInitReference()))))
1055         Вызывает UE_LOGF(LogD3D12RHI, Log, "ID3D12Device1 is supported.")
1058     Ветка препроцессора — #if D3D12_MAX_DEVICE_INTERFACE >= 2
1059       Если (SUCCEEDED(RootDevice->QueryInterface(IID_PPV_ARGS(RootDevice2.GetInitReference()))))
1061         Вызывает UE_LOGF(LogD3D12RHI, Log, "ID3D12Device2 is supported.")
1064       Если (RootDevice1 == nullptr || RootDevice2 == nullptr)
1068         Вызывает UE_LOGF(LogD3D12RHI, Fatal, "Missing full support for Direct3D 12. Please update to the latest drivers.")
1071     Ветка препроцессора — #if D3D12_MAX_DEVICE_INTERFACE >= 3
1072       Если (SUCCEEDED(RootDevice->QueryInterface(IID_PPV_ARGS(RootDevice3.GetInitReference()))))
1074         Вызывает UE_LOGF(LogD3D12RHI, Log, "ID3D12Device3 is supported.")
1077     Ветка препроцессора — #if D3D12_MAX_DEVICE_INTERFACE >= 4
1078       Если (SUCCEEDED(RootDevice->QueryInterface(IID_PPV_ARGS(RootDevice4.GetInitReference()))))
1080         Вызывает UE_LOGF(LogD3D12RHI, Log, "ID3D12Device4 is supported.")
1083     Ветка препроцессора — #if D3D12_MAX_DEVICE_INTERFACE >= 5
1084       Если (SUCCEEDED(RootDevice->QueryInterface(IID_PPV_ARGS(RootDevice5.GetInitReference()))))
1086         Вызывает UE_LOGF(LogD3D12RHI, Log, "ID3D12Device5 is supported.")
1089     Ветка препроцессора — #if D3D12_MAX_DEVICE_INTERFACE >= 6
1090       Если (SUCCEEDED(RootDevice->QueryInterface(IID_PPV_ARGS(RootDevice6.GetInitReference()))))
1092         Вызывает UE_LOGF(LogD3D12RHI, Log, "ID3D12Device6 is supported.")
1095     Ветка препроцессора — #if D3D12_MAX_DEVICE_INTERFACE >= 7
1096       Если (SUCCEEDED(RootDevice->QueryInterface(IID_PPV_ARGS(RootDevice7.GetInitReference()))))
1098         Вызывает UE_LOGF(LogD3D12RHI, Log, "ID3D12Device7 is supported.")
1101     Ветка препроцессора — #if D3D12_MAX_DEVICE_INTERFACE >= 8
1102       Если (SUCCEEDED(RootDevice->QueryInterface(IID_PPV_ARGS(RootDevice8.GetInitReference()))))
1104         Вызывает UE_LOGF(LogD3D12RHI, Log, "ID3D12Device8 is supported.")
1107         Записывает в bHeapNotZeroedSupported значение true
1110         Записывает в bHeapCreateNotResidentSupported значение true
1113     Ветка препроцессора — #if D3D12_MAX_DEVICE_INTERFACE >= 9
1114       Если (SUCCEEDED(RootDevice->QueryInterface(IID_PPV_ARGS(RootDevice9.GetInitReference()))))
1116         Вызывает UE_LOGF(LogD3D12RHI, Log, "ID3D12Device9 is supported.")
1119     Ветка препроцессора — #if D3D12_MAX_DEVICE_INTERFACE >= 10
1120       Если (SUCCEEDED(RootDevice->QueryInterface(IID_PPV_ARGS(RootDevice10.GetInitReference()))))
1122         Вызывает UE_LOGF(LogD3D12RHI, Log, "ID3D12Device10 is supported.")
1125     Ветка препроцессора — #if D3D12_MAX_DEVICE_INTERFACE >= 11
1126       Если (SUCCEEDED(RootDevice->QueryInterface(IID_PPV_ARGS(RootDevice11.GetInitReference()))))
1128         Вызывает UE_LOGF(LogD3D12RHI, Log, "ID3D12Device11 is supported.")
1131     Ветка препроцессора — #if D3D12_MAX_DEVICE_INTERFACE >= 12
1132       Если (SUCCEEDED(RootDevice->QueryInterface(IID_PPV_ARGS(RootDevice12.GetInitReference()))))
1134         Вызывает UE_LOGF(LogD3D12RHI, Log, "ID3D12Device12 is supported.")
1138     Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
1140       Если (!bHeapCreateNotResidentSupported)
1142         Вызывает UE_LOGF(LogD3D12RHI, Log, "D3D12_HEAP_FLAG_CREATE_NOT_RESIDENT is not supported (requires ID3D12Device8); forcing resources to start resident.")
1143         Записывает в GD3D12StartResourceResident значение true
1147     Ветка препроцессора — #if D3D12_MAX_FEATURE_OPTIONS >= 19
1148       Объявляет — D3D12_FEATURE_DATA_D3D12_OPTIONS19 Features19{};
1149       Если (SUCCEEDED(RootDevice->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS19, &Features19, sizeof(Features19))))
1151         Записывает в MaxNonSamplerDescriptors значение Features19.MaxViewDescriptorHeapSize
1152         Записывает в MaxSamplerDescriptors значение Features19.MaxSamplerDescriptorHeapSizeWithStaticSamplers
1154       Фрагмент с неоднозначным синтаксисом — else
1156     Если (GetResourceBindingTier() == D3D12_RESOURCE_BINDING_TIER_1)
1158       Записывает в MaxNonSamplerDescriptors значение D3D12_MAX_SHADER_VISIBLE_DESCRIPTOR_HEAP_SIZE_TIER_1
1159       Записывает в MaxSamplerDescriptors значение D3D12_MAX_SHADER_VISIBLE_SAMPLER_HEAP_SIZE
1161     Иначе
1161       Если (GetResourceBindingTier() == D3D12_RESOURCE_BINDING_TIER_2)
1163         Записывает в MaxNonSamplerDescriptors значение D3D12_MAX_SHADER_VISIBLE_DESCRIPTOR_HEAP_SIZE_TIER_2
1164         Записывает в MaxSamplerDescriptors значение D3D12_MAX_SHADER_VISIBLE_SAMPLER_HEAP_SIZE
1166       Иначе
1168         Записывает в MaxNonSamplerDescriptors значение D3D12_MAX_SHADER_VISIBLE_DESCRIPTOR_HEAP_SIZE_TIER_2
1169         Записывает в MaxSamplerDescriptors значение D3D12_MAX_SHADER_VISIBLE_SAMPLER_HEAP_SIZE
1172     Если (GetResourceBindingTier() == D3D12_RESOURCE_BINDING_TIER_1)
1174       Записывает в GRHIGlobals.MaxSimultaneousUAVs значение Desc.MaxSupportedFeatureLevel > D3D_FEATURE_LEVEL_11_0 ? MAX_UAVS : 8
1176     Иначе
1178       Записывает в GRHIGlobals.MaxSimultaneousUAVs значение MAX_UAVS
1181     Объявляет — const bool bRenderDocPresent = D3D12RHI_IsRenderDocPresent(RootDevice);
1185     Если (GetHighestShaderModel() >= D3D_SHADER_MODEL_6_6 && GetResourceBindingTier() >= D3D12_RESOURCE_BINDING_TIER_3)
1187       Записывает в GRHIGlobals.bSupportsBindless значение (GMaxRHIFeatureLevel > ERHIFeatureLevel::SM5)
1188       Записывает в GRHIGlobals.bSupportsDescriptorRange значение GRHIGlobals.bSupportsBindless
1189       Вызывает UE_LOGF(LogD3D12RHI, Log, "Bindless is supported. MaxNonSamplerDescriptors: %d, MaxSamplerDescriptors: %d", MaxNonSamplerDescriptors, MaxSamplerDescriptors)
1193     Объявляет — D3D12_FEATURE_DATA_D3D12_OPTIONS Features{};
1194     Вызывает RootDevice->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS, &Features, sizeof(Features))
1196     Записывает в GRHISupportsStencilRefFromPixelShader значение (Features.PSSpecifiedStencilRefSupported != 0)
1197     Записывает в GRHISupportsRasterOrderViews значение (Features.ROVsSupported != 0)
1199     Вызывает UE_LOGF(LogD3D12RHI, Log, "Stencil ref from pixel shader is %ls", GRHISupportsStencilRefFromPixelShader ? TEXT("supported") : TEXT("not supported"))
1200     Вызывает UE_LOGF(LogD3D12RHI, Log, "Raster order views are %ls", GRHISupportsRasterOrderViews ? TEXT("supported") : TEXT("not supported"))
1205     Объявляет — D3D12_FEATURE_DATA_D3D12_OPTIONS1 Features{};
1206     Вызывает RootDevice->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS1, &Features, sizeof(Features))
1207     Записывает в GRHISupportsWaveOperations значение Features.WaveOps
1208     Записывает в GRHIMinimumWaveSize значение Features.WaveLaneCountMin
1209     Записывает в GRHIMaximumWaveSize значение Features.WaveLaneCountMax
1210     Если (GRHISupportsWaveOperations)
1212       Вызывает UE_LOGF(LogD3D12RHI, Log, "Wave Operations are supported (wave size: min=%d max=%d).", GRHIMinimumWaveSize, GRHIMaximumWaveSize)
1213       Объявляет — int32 MaximumWaveSizeLimit;
1214       Если (FParse::Value(FCommandLine::Get(), TEXT("-wavesizelimit="), MaximumWaveSizeLimit))
1216         Если (MaximumWaveSizeLimit > GRHIMinimumWaveSize)
1218           Если (MaximumWaveSizeLimit < GRHIMaximumWaveSize)
1220             Вызывает UE_LOGF(LogD3D12RHI, Log, "Wave Operations limited from %u to %d by -wavesizelimit", Features.WaveLaneCountMax, MaximumWaveSizeLimit)
1221             Записывает в GRHIMaximumWaveSize значение MaximumWaveSizeLimit
1223           Иначе
1225             Вызывает UE_LOGF(LogD3D12RHI, Warning, "Device WaveLaneCountMax %u is less than or equal to -wavesizelimit of %d so the limit was not applied.", Features.WaveLaneCountMax, MaximumWaveSizeLimit)
1228         Иначе
1230           Вызывает UE_LOGF(LogD3D12RHI, Warning, "Device WaveLaneCountMin %u is greater than or equal to -wavesizelimit of %d so the limit was not applied.", Features.WaveLaneCountMin, MaximumWaveSizeLimit)
1237     Объявляет — D3D12_FEATURE_DATA_D3D12_OPTIONS3 Features{};
1238     Вызывает RootDevice->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS3, &Features, sizeof(Features))
1239     Записывает в GRHIGlobals.SupportsBarycentricsSemantic значение Features.BarycentricsSupported
1243     Объявляет — D3D12_FEATURE_DATA_D3D12_OPTIONS4 Features{};
1244     Вызывает RootDevice->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS4, &Features, sizeof(Features))
1245     Записывает в GRHIGlobals.SupportsNative16BitOps значение Features.Native16BitShaderOpsSupported
1248     Объявляет — bool bEnhancedBarriersSupported = false;
1249     Ветка препроцессора — #if D3D12RHI_SUPPORTS_ENHANCED_BARRIERS
1251       Объявляет — D3D12_FEATURE_DATA_D3D12_OPTIONS12 options12 = {};
1252       Если (SUCCEEDED(RootDevice->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS12, &options12, sizeof(options12))))
1254         Записывает в bEnhancedBarriersSupported значение options12.EnhancedBarriersSupported
1258     Записывает в PreferredBarrierImplType значение [bEnhancedBarriersSupported]() { const ED3D12BarrierImplementationType CVarImplType = GetImplementationTypeFromCVarValue(GPreferredBarrierImplementation); switch (CVarImplType) { case ED3D12BarrierImplementationType::Invalid: return bEnhancedBarriersSupported ? ED3D12BarrierImplementationType::Enhanced : ED3D12BarrierImplementationType::Legacy; default: return CVarImplType; } }()
1274     Объявляет — const auto BoolToYesNo = [](bool bValue) { return bValue ? TEXT("Yes") : TEXT("No"); };
1275     Вызывает UE_LOGF(LogD3D12RHI, Log, "     Legacy Barriers Present in Build: %ls", BoolToYesNo(!!D3D12RHI_SUPPORTS_LEGACY_BARRIERS))
1276     Вызывает UE_LOGF(LogD3D12RHI, Log, "   Enhanced Barriers Present in Build: %ls", BoolToYesNo(!!D3D12RHI_SUPPORTS_ENHANCED_BARRIERS))
1277     Вызывает UE_LOGF(LogD3D12RHI, Log, "     Enhanced Barriers Driver Support: %ls", BoolToYesNo(bEnhancedBarriersSupported))
1278     Вызывает UE_LOGF(LogD3D12RHI, Log, "Preferred Barrier Implementation Type: %ls", GetImplementationTypeString(PreferredBarrierImplType))
1280     Вызывает check(!Barriers)
1281     Записывает в Barriers значение TUniquePtr<FD3D12BarriersFactory::BarriersForAdapterType>(FD3D12BarriersFactory::CreateBarriersForAdapter(PreferredBarrierImplType))
1282     Вызывает check(Barriers)
1283     Если (!Barriers)
1285       Вызывает UE_LOGF(LogD3D12RHI, Fatal, "Unable to find a D3D12 barrier implementation!")
1287     Вызывает UE_LOGF(LogD3D12RHI, Log, "        Chosen Barrier Implementation: %ls", Barriers->GetImplementationName())
1289     Записывает в GRHITransitionPrivateData_SizeInBytes значение Barriers->GetTransitionDataSizeBytes()
1290     Записывает в GRHITransitionPrivateData_AlignInBytes значение Barriers->GetTransitionDataAlignmentBytes()
1291     Вызывает Barriers->ConfigureDevice(RootDevice, bWithD3DDebug)
1293     Ветка препроцессора — #if D3D12_RHI_RAYTRACING
1294       Ветка препроцессора — #if PLATFORM_WINDOWS
1295         Объявляет — D3D12_FEATURE_DATA_D3D12_OPTIONS5 D3D12Caps5 = {};
1296         Если (SUCCEEDED(RootDevice->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS5, &D3D12Caps5, sizeof(D3D12Caps5))))
1298           Объявляет — const bool bRayTracingAllowedOnCurrentShaderPlatform = (GMaxRHIShaderPlatform == SP_PCD3D_SM6);
1300           Если (D3D12Caps5.RaytracingTier >= D3D12_RAYTRACING_TIER_1_0 && GetResourceBindingTier() >= D3D12_RESOURCE_BINDING_TIER_2 && RootDevice5 && FDataDrivenShaderPlatformInfo::GetSupportsRayTracing(GMaxRHIShaderPlatform) && !FParse::Param(FCommandLine::Get(), TEXT("noraytracing")))
1306             Если (D3D12Caps5.RaytracingTier >= D3D12_RAYTRACING_TIER_1_1 && GRHIGlobals.bSupportsBindless && RootDevice7)
1310               Если (bRayTracingAllowedOnCurrentShaderPlatform)
1312                 Вызывает UE_LOGF(LogD3D12RHI, Log, "D3D12 ray tracing tier 1.1 and bindless resources are supported.")
1314                 Записывает в GRHISupportsRayTracing значение RHISupportsRayTracing(GMaxRHIShaderPlatform)
1317                 Объявляет — const ERHIBindlessConfiguration BindlessConfiguration = UE::RHICore::GetBindlessConfigurationOnStartup(GMaxRHIShaderPlatform);
1318                 Записывает в GRHISupportsInlineRayTracing значение GRHISupportsRayTracing && RHISupportsInlineRayTracing(GMaxRHIShaderPlatform) && (GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM6) && !IsBindlessDisabled(BindlessConfiguration)
1321                 Записывает в GRHIGlobals.RayTracing.RequiresInlineRayTracingSBT значение GRHISupportsInlineRayTracing
1323                 Записывает в GRHISupportsRayTracingPSOAdditions значение true
1324                 Записывает в GRHISupportsRayTracingShaders значение GRHISupportsRayTracing && RHISupportsRayTracingShaders(GMaxRHIShaderPlatform) && UE::RHICore::AreRayTracingShadersEnabled()
1326               Иначе
1328                 Вызывает UE_LOGF(LogD3D12RHI, Log, "Ray tracing is disabled because SM6 shader platform is required.")
1331             Иначе
1331               Если (GRHIGlobals.bSupportsBindless)
1333                 Вызывает UE_LOGF(LogD3D12RHI, Log, "Ray tracing is disabled because bindless resources are not supported (Shader Model 6.6 and Resource Binding Tier 3 are required).")
1335               Иначе
1337                 Вызывает UE_LOGF(LogD3D12RHI, Log, "Ray tracing is disabled because D3D12 ray tracing tier 1.1 is required but only tier 1.0 is supported.")
1340           Иначе
1340             Если (D3D12Caps5.RaytracingTier == D3D12_RAYTRACING_TIER_NOT_SUPPORTED && bRenderDocPresent && !FParse::Param(FCommandLine::Get(), TEXT("noraytracing")))
1344               Вызывает UE_LOGF(LogD3D12RHI, Warning, "Ray Tracing is disabled because the RenderDoc plugin is currently not compatible with D3D12 ray tracing.")
1349       Объявляет — static auto CVarRayTracingAllowCompaction = IConsoleManager::Get().FindConsoleVariable(TEXT("r.D3D12.RayTracing.AllowCompaction"));
1350       Записывает в GRHIGlobals.RayTracing.SupportsAccelerationStructureCompaction значение CVarRayTracingAllowCompaction->GetInt() != 0
1352       Записывает в GRHIRayTracingAccelerationStructureAlignment значение uint32(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BYTE_ALIGNMENT)
1353       Записывает в GRHIRayTracingScratchBufferAlignment значение uint32(D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BYTE_ALIGNMENT)
1354       Записывает в GRHIRayTracingShaderTableAlignment значение uint32(D3D12_RAYTRACING_SHADER_TABLE_BYTE_ALIGNMENT)
1355       Записывает в GRHIRayTracingInstanceDescriptorSize значение uint32(sizeof(D3D12_RAYTRACING_INSTANCE_DESC))
1359     Ветка препроцессора — #if PLATFORM_WINDOWS
1361       Объявляет — D3D12_FEATURE_DATA_D3D12_OPTIONS7 D3D12Caps7 = {};
1362       Вызывает RootDevice->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS7, &D3D12Caps7, sizeof(D3D12Caps7))
1364       Объявляет — D3D12_FEATURE_DATA_D3D12_OPTIONS9 D3D12Caps9 = {};
1365       Вызывает RootDevice->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS9, &D3D12Caps9, sizeof(D3D12Caps9))
1367       Объявляет — D3D12_FEATURE_DATA_D3D12_OPTIONS11 D3D12Caps11 = {};
1368       Вызывает RootDevice->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS11, &D3D12Caps11, sizeof(D3D12Caps11))
1370       Если (GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM6)
1372         Записывает в GRHISupportsMeshShadersTier0 значение GRHISupportsMeshShadersTier1 = (D3D12Caps7.MeshShaderTier >= D3D12_MESH_SHADER_TIER_1)
1376       Если (Desc.MaxSupportedShaderModel >= D3D_SHADER_MODEL_6_0)
1378         Записывает в GRHIGlobals.PreferredPreviewShaderCodeFormat значение TEXT("DXIL")
1380       Иначе
1384         Записывает в GRHIGlobals.PreferredPreviewShaderCodeFormat значение TEXT("DXBC")
1387       Если (D3D12Caps7.MeshShaderTier >= D3D12_MESH_SHADER_TIER_1)
1389         Вызывает UE_LOGF(LogD3D12RHI, Log, "Mesh shader tier 1.0 is supported")
1392       Если (D3D12Caps9.AtomicInt64OnTypedResourceSupported)
1394         Вызывает UE_LOGF(LogD3D12RHI, Log, "AtomicInt64OnTypedResource is supported")
1395         Записывает в GRHISupportsAtomicUInt64 значение true
1398       Если (D3D12Caps9.AtomicInt64OnGroupSharedSupported)
1400         Вызывает UE_LOGF(LogD3D12RHI, Log, "AtomicInt64OnGroupShared is supported")
1403       Если (D3D12Caps11.AtomicInt64OnDescriptorHeapResourceSupported)
1405         Вызывает UE_LOGF(LogD3D12RHI, Log, "AtomicInt64OnDescriptorHeapResource is supported")
1408       Если (D3D12Caps9.AtomicInt64OnTypedResourceSupported && D3D12Caps11.AtomicInt64OnDescriptorHeapResourceSupported)
1410         Записывает в GRHISupportsDX12AtomicUInt64 значение true
1413       Если (GRHISupportsDX12AtomicUInt64)
1415         Вызывает UE_LOGF(LogD3D12RHI, Log, "Shader Model 6.6 atomic64 is supported")
1417       Иначе
1419         Вызывает UE_LOGF(LogD3D12RHI, Log, "Shader Model 6.6 atomic64 is not supported")
1422       Ветка препроцессора — #if D3D12_MAX_FEATURE_OPTIONS >= 21
1423         Объявляет — D3D12_FEATURE_DATA_D3D12_OPTIONS21 D3D12Caps21 = {};
1424         Вызывает RootDevice->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS21, &D3D12Caps21, sizeof(D3D12Caps21))
1426         Ветка препроцессора — #if D3D12_RHI_WORKGRAPHS
1427           Если (D3D12Caps21.WorkGraphsTier != D3D12_WORK_GRAPHS_TIER_NOT_SUPPORTED)
1429             Вызывает UE_LOGF(LogD3D12RHI, Log, "Work Graphs are supported")
1430             Записывает в GRHIGlobals.SupportsShaderWorkGraphsTier1 значение true
1433         Ветка препроцессора — #if D3D12_RHI_WORKGRAPHS_GRAPHICS
1434           Если (D3D12Caps21.WorkGraphsTier >= D3D12_WORK_GRAPHS_TIER_1_1)
1436             Вызывает UE_LOGF(LogD3D12RHI, Log, "Work Graphs Tier 1.1 is supported")
1437             Записывает в GRHIGlobals.SupportsShaderWorkGraphsTier1_1 значение true
1442       Записывает в GRHIGlobals.SupportsShaderTimestamp значение IsRHIDeviceNVIDIA()
1447   Если (FParse::Param(FCommandLine::Get(), TEXT("DisableAsyncCompute")))
1449     Записывает в GSupportsEfficientAsyncCompute значение false
1451   Иначе
1451     Если (FParse::Param(FCommandLine::Get(), TEXT("ForceAsyncCompute")))
1453       Записывает в GSupportsEfficientAsyncCompute значение true
1455     Иначе
1455       Если (!GSupportsEfficientAsyncCompute && GAllowAsyncCompute && GRHISupportsParallelRHIExecute)
1457         Если (IsRHIDeviceAMD())
1459           Записывает в GSupportsEfficientAsyncCompute значение true
1461         Ветка препроцессора — #if INTEL_EXTENSIONS
1462           Вложенное определение — else if (IsRHIDeviceIntel())
1471         Ветка препроцессора — #if PLATFORM_WINDOWS
1472           Вложенное определение — else if (IsRHIDeviceNVIDIA())
1487   Если (bWithD3DDebug)
1489     Вызывает CreateD3DInfoQueue()
1492   Если (!FPlatformMemory::SupportsFastVRAMMemory() && GSupportsEfficientAsyncCompute)
1494     Записывает в GRHIGlobals.SupportsAsyncComputeTransientAliasing значение true
1497   Ветка препроцессора — #if PLATFORM_WINDOWS
1498     Объявляет — D3D12_FEATURE_DATA_D3D12_OPTIONS2 D3D12Caps2 = {};
1499     Если (FAILED(RootDevice->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS2, &D3D12Caps2, sizeof(D3D12Caps2))))
1501       Записывает в D3D12Caps2.DepthBoundsTestSupported значение false
1502       Записывает в D3D12Caps2.ProgrammableSamplePositionsTier значение D3D12_PROGRAMMABLE_SAMPLE_POSITIONS_TIER_NOT_SUPPORTED
1504     Записывает в bDepthBoundsTestSupported значение !!D3D12Caps2.DepthBoundsTestSupported
1507   Объявляет — D3D12_FEATURE_DATA_ROOT_SIGNATURE D3D12RootSignatureCaps = {};
1508   Записывает в D3D12RootSignatureCaps.HighestVersion значение D3D_ROOT_SIGNATURE_VERSION_1_1
1509   Если (FAILED(RootDevice->CheckFeatureSupport(D3D12_FEATURE_ROOT_SIGNATURE, &D3D12RootSignatureCaps, sizeof(D3D12RootSignatureCaps))))
1511     Записывает в D3D12RootSignatureCaps.HighestVersion значение D3D_ROOT_SIGNATURE_VERSION_1_0
1513   Записывает в RootSignatureVersion значение D3D12RootSignatureCaps.HighestVersion
1516   Объявляет — D3D12_FEATURE_DATA_D3D12_OPTIONS3 D3D12Caps3 = {};
1517   Если (FAILED(RootDevice->CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS3, &D3D12Caps3, sizeof(D3D12Caps3))))
1519     Записывает в D3D12Caps3.CopyQueueTimestampQueriesSupported значение false
1525   Записывает в bCopyQueueTimestampQueriesSupported значение false
1528   Ветка препроцессора — #if TRACK_RESOURCE_ALLOCATIONS
1531     Объявляет — const bool bTraceMemAlloc = UE_TRACE_CHANNELEXPR_IS_ENABLED(MemAllocChannel);
1532     Записывает в bTrackAllAllocation значение (GD3D12TrackAllAllocations || UE::RHI::UseGPUCrashDebugging() || bTraceMemAlloc) && (GetResourceHeapTier() == D3D12_RESOURCE_HEAP_TIER_2)
1535   Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1536     Объявляет — ERHIBindlessConfiguration BindlessConfig = ERHIBindlessConfiguration::Disabled;
1538     Если (Desc.MaxSupportedFeatureLevel >= D3D_FEATURE_LEVEL_12_0 && Desc.MaxSupportedShaderModel >= D3D_SHADER_MODEL_6_6 && Desc.ResourceBindingTier >= D3D12_RESOURCE_BINDING_TIER_3)
1541       Вызывает BindlessDescriptorAllocator.Init()
1543       Записывает в BindlessConfig значение BindlessDescriptorAllocator.GetConfiguration()
1545       Записывает в GRHIGlobals.ShaderBundles.RequiresSharedBindlessParameters значение (BindlessConfig > ERHIBindlessConfiguration::RayTracing)
1556   Вызывает DefaultContextRedirector.SetPhysicalGPUMask(FRHIGPUMask::All())
1559   Перебор — for (uint32 GPUIndex : FRHIGPUMask::All())
1561     Записывает в Devices[GPUIndex] значение new FD3D12Device(FRHIGPUMask::FromIndex(GPUIndex), this)
1562     Вызывает Devices[GPUIndex]->SetupAfterDeviceCreation()
1565     Вызывает DefaultContextRedirector.SetPhysicalContext(&Devices[GPUIndex]->GetDefaultCommandContext())
1568   Записывает в FrameFence значение MakeUnique<FD3D12ManualFence>(this)
1570   Объявляет — const FString Name(L"Upload Buffer Allocator");
1571   Перебор — for (uint32 GPUIndex : FRHIGPUMask::All())
1574     Записывает в UploadHeapAllocator[GPUIndex] значение new FD3D12UploadHeapAllocator(this, Devices[GPUIndex], Name)
1575     Вызывает UploadHeapAllocator[GPUIndex]->Init()
1581   Объявляет — const FString UniqueDeviceCachePath = FString::Printf(TEXT("V%d_D%d_S%d_R%d.ushaderprecache"), Desc.Desc.VendorId, Desc.Desc.DeviceId, Desc.Desc.SubSysId, Desc.Desc.Revision);
1582   Объявляет — FString GraphicsCacheFile = PIPELINE_STATE_FILE_LOCATION / FString::Printf(TEXT("D3DGraphics_%s"), *UniqueDeviceCachePath);
1583   Объявляет — FString ComputeCacheFile = PIPELINE_STATE_FILE_LOCATION / FString::Printf(TEXT("D3DCompute_%s"), *UniqueDeviceCachePath);
1584   Объявляет — FString DriverBlobFilename = PIPELINE_STATE_FILE_LOCATION / FString::Printf(TEXT("D3DDriverByteCodeBlob_%s"), *UniqueDeviceCachePath);
1586   Вызывает PipelineStateCache.Init(GraphicsCacheFile, ComputeCacheFile, DriverBlobFilename)
1587   Вызывает PipelineStateCache.RebuildFromDiskCache()
1589   Ветка препроцессора — #if USE_STATIC_ROOT_SIGNATURE
1590     Объявляет — EShaderBindingLayoutFlags GraphicsFlags{};
1591     Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
1592       Вызывает EnumAddFlags(GraphicsFlags, EShaderBindingLayoutFlags::AllowMeshShaders)
1595     Вызывает StaticGraphicsRootSignature.InitStaticGraphicsRootSignature(GraphicsFlags)
1596     Вызывает StaticGraphicsWithConstantsRootSignature.InitStaticGraphicsRootSignature(GraphicsFlags | EShaderBindingLayoutFlags::RootConstants)
1597     Вызывает StaticComputeRootSignature.InitStaticComputeRootSignatureDesc(GraphicsFlags)
1598     Вызывает StaticComputeWithConstantsRootSignature.InitStaticComputeRootSignatureDesc(GraphicsFlags | EShaderBindingLayoutFlags::RootConstants)
1600     Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1601       Если (BindlessConfig > ERHIBindlessConfiguration::RayTracing)
1603         Вызывает EnumAddFlags(GraphicsFlags, EShaderBindingLayoutFlags::BindlessResources)
1604         Вызывает EnumAddFlags(GraphicsFlags, EShaderBindingLayoutFlags::BindlessSamplers)
1606         Вызывает StaticBindlessGraphicsRootSignature.InitStaticGraphicsRootSignature(GraphicsFlags)
1607         Вызывает StaticBindlessGraphicsWithConstantsRootSignature.InitStaticGraphicsRootSignature(GraphicsFlags | EShaderBindingLayoutFlags::RootConstants)
1608         Вызывает StaticBindlessComputeRootSignature.InitStaticComputeRootSignatureDesc(GraphicsFlags)
1609         Вызывает StaticBindlessComputeWithConstantsRootSignature.InitStaticComputeRootSignatureDesc(GraphicsFlags | EShaderBindingLayoutFlags::RootConstants)
1613     Ветка препроцессора — #if D3D12_RHI_RAYTRACING
1614       Объявляет — EShaderBindingLayoutFlags RayTracingFlags{};
1616       Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
1617         Если (BindlessConfig != ERHIBindlessConfiguration::Disabled)
1619           Вызывает EnumAddFlags(RayTracingFlags, EShaderBindingLayoutFlags::BindlessResources)
1620           Вызывает EnumAddFlags(RayTracingFlags, EShaderBindingLayoutFlags::BindlessSamplers)
1624       Если (RHIGetStaticShaderBindingLayoutSupport(GMaxRHIShaderPlatform) != ERHIStaticShaderBindingLayoutSupport::Unsupported)
1626         Вызывает check(EnumHasAllFlags(RayTracingFlags, EShaderBindingLayoutFlags::BindlessResources | EShaderBindingLayoutFlags::BindlessSamplers))
1627         Вызывает EnumAddFlags(RayTracingFlags, EShaderBindingLayoutFlags::ShaderBindingLayoutUsed)
1630       Вызывает StaticRayTracingGlobalRootSignature.InitStaticRayTracingGlobalRootSignatureDesc(RayTracingFlags)
1631       Вызывает StaticRayTracingLocalRootSignature.InitStaticRayTracingLocalRootSignatureDesc(RayTracingFlags)
1636   Вызывает CreateCommandSignatures()
```

<a id="sym-1265992"></a>

## FD3D12Adapter::InitializeDevices::__anone39282020102

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1260 · function

```
FD3D12Adapter::InitializeDevices::__anone39282020102()
```

Лямбда AST · строки 1260–1272

```
1259 Захват лямбды — [bEnhancedBarriersSupported]
1261 Объявляет — const ED3D12BarrierImplementationType CVarImplType = GetImplementationTypeFromCVarValue(GPreferredBarrierImplementation);
1263 Выбор ветви — switch (CVarImplType)
1265   Ветка ED3D12BarrierImplementationType::Invalid
1266     Возвращает bEnhancedBarriersSupported ? ED3D12BarrierImplementationType::Enhanced : ED3D12BarrierImplementationType::Legacy
1269   Ветка default
1270     Возвращает CVarImplType
```

<a id="sym-1265993"></a>

## FD3D12Adapter::InitializeDevices::__anone39282020202

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1274 · function

```
FD3D12Adapter::InitializeDevices::__anone39282020202(bool bValue)
```

Лямбда AST · строки 1274–1274

```
1274 Захват лямбды — []
1274 Возвращает bValue ? TEXT("Yes") : TEXT("No")
```

<a id="sym-1265994"></a>

## FD3D12Adapter::InitializeExplicitDescriptorHeap

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1639 · function

```
void FD3D12Adapter::InitializeExplicitDescriptorHeap()
```

AST · строки 1639–1645

```
1641 Перебор — for (uint32 GPUIndex : FRHIGPUMask::All())
1643   Вызывает Devices[GPUIndex]->InitExplicitDescriptorHeap()
```

<a id="sym-1265995"></a>

## FD3D12Adapter::InitializeRayTracing

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1647 · function

```
void FD3D12Adapter::InitializeRayTracing()
```

AST · строки 1647–1658

```
1649 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
1650   Перебор — for (uint32 GPUIndex : FRHIGPUMask::All())
1652     Если (Devices[GPUIndex]->GetParentAdapter()->GetD3DDevice5())
1654       Вызывает Devices[GPUIndex]->InitRayTracing()
```

<a id="sym-1265996"></a>

## FD3D12Adapter::CreateCommandSignatures

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1660 · function

```
void FD3D12Adapter::CreateCommandSignatures()
```

AST с фрагментами · строки 1660–1683

```
1662 Объявляет — ID3D12Device* Device = GetD3DDevice();
1665 Объявляет — D3D12_COMMAND_SIGNATURE_DESC commandSignatureDesc = {};
1666 Записывает в commandSignatureDesc.NumArgumentDescs значение 1
1667 Записывает в commandSignatureDesc.ByteStride значение 20
1668 Записывает в commandSignatureDesc.NodeMask значение FRHIGPUMask::All().GetNative()
1670 Объявляет — D3D12_INDIRECT_ARGUMENT_DESC indirectParameterDesc[1] = {};
1671 Записывает в commandSignatureDesc.pArgumentDescs значение indirectParameterDesc
1673 Записывает в indirectParameterDesc[0].Type значение D3D12_INDIRECT_ARGUMENT_TYPE_DRAW
1674 Записывает в commandSignatureDesc.ByteStride значение sizeof(D3D12_DRAW_ARGUMENTS)
1675 Вызывает VERIFYD3D12RESULT(Device->CreateCommandSignature(&commandSignatureDesc, nullptr, IID_PPV_ARGS(DrawIndirectCommandSignature.GetInitReference())))
1677 Записывает в indirectParameterDesc[0].Type значение D3D12_INDIRECT_ARGUMENT_TYPE_DRAW_INDEXED
1678 Записывает в commandSignatureDesc.ByteStride значение sizeof(D3D12_DRAW_INDEXED_ARGUMENTS)
1679 Вызывает VERIFYD3D12RESULT(Device->CreateCommandSignature(&commandSignatureDesc, nullptr, IID_PPV_ARGS(DrawIndexedIndirectCommandSignature.GetInitReference())))
1681 Вызывает checkf(DispatchIndirectGraphicsCommandSignature.IsValid(), TEXT("Indirect graphics dispatch command signature is expected to be created by platform-specific D3D12 adapter implementation."))
1682 Вызывает checkf(DispatchIndirectComputeCommandSignature.IsValid(), TEXT("Indirect compute dispatch command signature is expected to be created by platform-specific D3D12 adapter implementation."))
```

<a id="sym-1265997"></a>

## FD3D12Adapter::CleanupResources

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1685 · function

```
void FD3D12Adapter::CleanupResources()
```

AST · строки 1685–1699

```
1687 Перебор — for (auto& Viewport : Viewports)
1689   Вызывает Viewport->IssueFrameEvent()
1690   Вызывает Viewport->WaitForFrameEventCompletion()
1693 Записывает в TransientMemoryCache значение nullptr
1695 Перебор — for (uint32 GPUIndex : FRHIGPUMask::All())
1697   Вызывает Devices[GPUIndex]->CleanupResources()
```

<a id="sym-1265998"></a>

## FD3D12Adapter::~FD3D12Adapter

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1701 · function

```
FD3D12Adapter::~FD3D12Adapter()
```

AST · строки 1701–1790

```
1704 Перебор — for (FTransientUniformBufferAllocator* Allocator : TransientUniformBufferAllocators)
1706   Вызывает Allocator->Cleanup()
1708 Вызывает TransientUniformBufferAllocators.Empty()
1710 Вызывает Viewports.Empty()
1712 Перебор — for (uint32 GPUIndex : FRHIGPUMask::All())
1714   Если (UploadHeapAllocator[GPUIndex])
1716     Вызывает UploadHeapAllocator[GPUIndex]->Destroy()
1717     Операция — delete(UploadHeapAllocator[GPUIndex])
1718     Записывает в UploadHeapAllocator[GPUIndex] значение nullptr
1722 Перебор — for (uint32 GPUIndex : FRHIGPUMask::All())
1724   Операция — delete(Devices[GPUIndex])
1725   Записывает в Devices[GPUIndex] значение nullptr
1728 Записывает в FrameFence значение {}
1730 Вызывает TransientMemoryCache.Reset()
1732 Если (RootDevice)
1734   Вызывает PipelineStateCache.Close()
1736 Вызывает RootSignatureManager.Destroy()
1738 Вызывает DrawIndirectCommandSignature.SafeRelease()
1739 Вызывает DrawIndexedIndirectCommandSignature.SafeRelease()
1740 Вызывает DispatchIndirectGraphicsCommandSignature.SafeRelease()
1741 Вызывает DispatchIndirectComputeCommandSignature.SafeRelease()
1742 Вызывает DispatchRaysIndirectCommandSignature.SafeRelease()
1744 Ветка препроцессора — #if D3D12_SUPPORTS_DXGI_DEBUG
1746   Если (DXGIDebug != nullptr)
1748     Вызывает DXGIDebug->ReportLiveObjects( GUID{ 0xe48ae283, 0xda80, 0x490b, { 0x87, 0xe6, 0x43, 0xe9, 0xa9, 0xcf, 0xda, 0x8 } }, // DXGI_DEBUG_ALL DXGI_DEBUG_RLO_FLAGS(DXGI_DEBUG_RLO_DETAIL | DXGI_DEBUG_RLO_IGNORE_INTERNAL))
1751     Вызывает DXGIDebug.SafeRelease()
1753     Ветка препроцессора — #if D3D12_SUPPORTS_INFO_QUEUE
1754       Вызывает CheckD3DStoredMessages(RootDevice)
1756       Если (GD3D12CallBackCookie != 0)
1758         Объявляет — ID3D12InfoQueue1* pd3dInfoQueue1 = nullptr;
1759         Вызывает VERIFYD3D12RESULT(RootDevice->QueryInterface(__uuidof(ID3D12InfoQueue1), (void**)&pd3dInfoQueue1))
1760         Если (pd3dInfoQueue1)
1762           Вызывает pd3dInfoQueue1->UnregisterMessageCallback(GD3D12CallBackCookie)
1763           Записывает в GD3D12CallBackCookie значение 0
1770 Ветка препроцессора — #if PLATFORM_WINDOWS
1771   Если (GetD3DDevice() && GRHIGlobals.IsDebugLayerEnabled)
1773     Объявляет — TRefCountPtr<ID3D12DebugDevice> Debug;
1774     Если (SUCCEEDED(GetD3DDevice()->QueryInterface(IID_PPV_ARGS(Debug.GetInitReference()))))
1776       Объявляет — D3D12_RLDO_FLAGS rldoFlags = D3D12_RLDO_DETAIL;
1777       Вызывает Debug->ReportLiveDeviceObjects(rldoFlags)
1781   Если (ExceptionHandlerHandle != INVALID_HANDLE_VALUE)
1783     Вызывает RemoveVectoredExceptionHandler(ExceptionHandlerHandle)
1787 Ветка препроцессора — #if D3D12_SUPPORTS_DXGI_DEBUG
1788   Вызывает FPlatformProcess::FreeDllHandle(DxgiDebugDllHandle)
```

<a id="sym-1265999"></a>

## FD3D12Adapter::CreateDXGIFactory

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1792 · function

```
void FD3D12Adapter::CreateDXGIFactory(TRefCountPtr<IDXGIFactory2> & DxgiFactory2,bool bWithDebug)
```

AST · строки 1792–1798

```
1794 Ветка препроцессора — #if PLATFORM_WINDOWS
1795   Объявляет — const uint32 Flags = bWithDebug ? DXGI_CREATE_FACTORY_DEBUG : 0;
1796   Вызывает VERIFYD3D12RESULT(CreateDXGIFactory2(Flags, IID_PPV_ARGS(DxgiFactory2.GetInitReference())))
```

<a id="sym-1266000"></a>

## FD3D12Adapter::CreateDXGIFactory

Source/Runtime/D3D12RHI/Private/D3D12Adapter.cpp, строка 1800 · function

```
void FD3D12Adapter::CreateDXGIFactory(bool bWithDebug)
```

AST · строки 1800–1807

```
1802 Ветка препроцессора — #if PLATFORM_WINDOWS
1803   Вызывает CreateDXGIFactory(DxgiFactory2, bWithDebug)
1805   Вызывает InitDXGIFactoryVariants(DxgiFactory2)
```

