# Записи 728001–729000

[По модулям](README.md) · [Предыдущий том](symbols-0728.md) · [Следующий том](symbols-0730.md)

<a id="sym-728001"></a>

## URigVMNativized::GetMemoryByType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMNativized.cpp, строка 71 · function

```
const FRigVMMemoryStorageStruct * URigVMNativized::GetMemoryByType(const FRigVMExtendedExecuteContext & Context,ERigVMMemoryType InMemoryType) const
```

Возвращает результат Super::GetMemoryByType с аргументами Context, InMemoryType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает Super::GetMemoryByType(Context, InMemoryType)
```

<a id="sym-728002"></a>

## URigVMNativized::GetInstructions

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMNativized.cpp, строка 76 · function

```
const FRigVMInstructionArray & URigVMNativized::GetInstructions()
```

Границы Ctags · строки 76–84

```
78 Если (URigVM* SourceVM = GetSourceVM())
80   Возвращает SourceVM->GetInstructions()
82 Объявляет — static const FRigVMInstructionArray EmptyInstructions;
83 Возвращает EmptyInstructions
```

<a id="sym-728003"></a>

## URigVMNativized::GetByteCode

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMNativized.cpp, строка 86 · function

```
const FRigVMByteCode & URigVMNativized::GetByteCode() const
```

Границы Ctags · строки 86–93

```
88 Если (const URigVM* SourceVM = GetSourceVM())
90   Возвращает SourceVM->GetByteCode()
92 Возвращает Super::GetByteCode()
```

<a id="sym-728004"></a>

## URigVMNativized::GetFunctions

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMNativized.cpp, строка 95 · function

```
const TArray<const FRigVMFunction * > & URigVMNativized::GetFunctions() const
```

Границы Ctags · строки 95–102

```
97 Если (const URigVM* SourceVM = GetSourceVM())
99   Возвращает SourceVM->GetFunctions()
101 Возвращает Super::GetFunctions()
```

<a id="sym-728005"></a>

## URigVMNativized::GetFunctionNames

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMNativized.cpp, строка 104 · function

```
const TArray<FName> & URigVMNativized::GetFunctionNames() const
```

Границы Ctags · строки 104–111

```
106 Если (const URigVM* SourceVM = GetSourceVM())
108   Возвращает SourceVM->GetFunctionNames()
110 Возвращает Super::GetFunctionNames()
```

<a id="sym-728006"></a>

## URigVMNativized::GetFactories

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMNativized.cpp, строка 113 · function

```
const TArray<const FRigVMDispatchFactory * > & URigVMNativized::GetFactories() const
```

Границы Ctags · строки 113–120

```
115 Если (const URigVM* SourceVM = GetSourceVM())
117   Возвращает SourceVM->GetFactories()
119 Возвращает Super::GetFactories()
```

<a id="sym-728007"></a>

## URigVMNativized::FindDispatchFunction

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMNativized.cpp, строка 122 · function

```
const FRigVMFunction * URigVMNativized::FindDispatchFunction(const FString & InIdentifier) const
```

AST · строки 122–129

```
124 Если (LocalizedRegistry.IsValid())
126   Возвращает LocalizedRegistry->FindFunction_NoLock(*InIdentifier)
128 Возвращает FRigVMRegistry::Get().FindFunction(*InIdentifier)
```

<a id="sym-728008"></a>

## URigVMNativized::GetSourceVM

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMNativized.cpp, строка 131 · function

```
URigVM * URigVMNativized::GetSourceVM() const
```

AST · строки 131–140

```
133 Ветка препроцессора — #if WITH_EDITOR
134   Если (WeakSourceVM.IsValid())
136     Возвращает WeakSourceVM.Get()
139 Возвращает nullptr
```

<a id="sym-728009"></a>

## URigVMNativized::SetSourceVM

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMNativized.cpp, строка 144 · function

```
void URigVMNativized::SetSourceVM(URigVM * InSourceVM)
```

Выполняет присваивание WeakSourceVM из InSourceVM. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–147

```
146 Записывает в WeakSourceVM значение InSourceVM
```

<a id="sym-728010"></a>

## URigVMNativized::FDefaultValueImportErrorPipe::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMNativized.cpp, строка 149 · function

```
void URigVMNativized::FDefaultValueImportErrorPipe::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

Границы Ctags · строки 149–156

```
151 Если (Verbosity == ELogVerbosity::Error || Verbosity == ELogVerbosity::Warning)
153   Вызывает UE_LOGF(LogRigVM, Error, "%ls: Error Importing Default Value: %ls", *Owner, V)
154   Операция — NumErrors++
```

<a id="sym-728011"></a>

## FRigVMPinCategory::GetName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMNodeLayout.cpp, строка 8 · function

```
FString FRigVMPinCategory::GetName() const
```

AST · строки 8–16

```
10 Объявляет — FString Left, Right;
11 Если (!RigVMStringUtils::SplitNodePathAtEnd(Path, Left, Right))
13   Записывает в Right значение Path
15 Возвращает Right
```

<a id="sym-728012"></a>

## FRigVMPinCategory::IsDefaultCategory

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMNodeLayout.cpp, строка 18 · function

```
bool FRigVMPinCategory::IsDefaultCategory() const
```

AST · строки 18–21

```
20 Возвращает Path.Equals(GetDefaultCategoryName(), ESearchCase::IgnoreCase)
```

<a id="sym-728013"></a>

## FRigVMPinCategory::GetDefaultCategoryName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMNodeLayout.cpp, строка 23 · function

```
const FString & FRigVMPinCategory::GetDefaultCategoryName()
```

Границы Ctags · строки 23–27

```
25 Объявляет — static const FString DefaultCategoryName = TEXT("Default");
26 Возвращает DefaultCategoryName
```

<a id="sym-728014"></a>

## FRigVMNodeLayout::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMNodeLayout.cpp, строка 29 · function

```
bool FRigVMNodeLayout::IsValid() const
```

AST · строки 29–39

```
31 Перебор — for(const FRigVMPinCategory& Category : Categories)
33   Если (!Category.Elements.IsEmpty())
35     Возвращает true
38 Возвращает false
```

<a id="sym-728015"></a>

## FRigVMNodeLayout::FindCategory

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMNodeLayout.cpp, строка 41 · function

```
const FString * FRigVMNodeLayout::FindCategory(const FString & InElement) const
```

AST · строки 41–51

```
43 Перебор — for(const FRigVMPinCategory& Category : Categories)
45   Если (Category.Elements.Contains(InElement))
47     Возвращает &Category.Path
50 Возвращает nullptr
```

<a id="sym-728016"></a>

## FRigVMNodeLayout::FindDisplayName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMNodeLayout.cpp, строка 53 · function

```
const FString * FRigVMNodeLayout::FindDisplayName(const FString & InElement) const
```

Возвращает результат DisplayNames.Find с аргументами InElement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает DisplayNames.Find(InElement)
```

<a id="sym-728017"></a>

## FRigVMObjectArchive::Reset

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 12 · function

```
void FRigVMObjectArchive::Reset()
```

AST · строки 12–17

```
14 Вызывает Buffer.Reset()
15 Записывает в bIsCompressed значение false
16 Записывает в CompressedSize значение UncompressedSize = INDEX_NONE
```

<a id="sym-728018"></a>

## FRigVMObjectArchive::Empty

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 19 · function

```
void FRigVMObjectArchive::Empty()
```

AST · строки 19–24

```
21 Вызывает Buffer.Empty()
22 Записывает в bIsCompressed значение false
23 Записывает в CompressedSize значение UncompressedSize = INDEX_NONE
```

<a id="sym-728019"></a>

## FRigVMObjectArchive::IsEmpty

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 26 · function

```
bool FRigVMObjectArchive::IsEmpty() const
```

Возвращает результат Buffer.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает Buffer.IsEmpty()
```

<a id="sym-728020"></a>

## FRigVMObjectArchive::Compress

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 31 · function

```
void FRigVMObjectArchive::Compress()
```

AST · строки 31–67

```
33 Если (IsCompressed())
35   Завершает вызов без значения
38 Записывает в UncompressedSize значение Buffer.Num()
40 Если (Buffer.IsEmpty())
42   Завершает вызов без значения
46 Записывает в CompressedSize значение FCompression::CompressMemoryBound(NAME_Zlib, UncompressedSize)
48 Объявляет — TArray<uint8> CompressedBuffer;
49 Вызывает CompressedBuffer.SetNumUninitialized(CompressedSize)
51 Если (FCompression::CompressMemory(NAME_Zlib, CompressedBuffer.GetData(), CompressedSize, Buffer.GetData(), Buffer.Num(), COMPRESS_BiasMemory))
54   Если (CompressedSize < UncompressedSize)
56     Вызывает CompressedBuffer.SetNum(CompressedSize)
57     Записывает в Buffer значение MoveTemp(CompressedBuffer)
58     Вызывает Buffer.Shrink()
59     Записывает в bIsCompressed значение true
61   Иначе
63     Записывает в CompressedSize значение INDEX_NONE
```

<a id="sym-728021"></a>

## FRigVMObjectArchive::Decompress

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 69 · function

```
bool FRigVMObjectArchive::Decompress()
```

AST · строки 69–88

```
71 Если (!IsCompressed())
73   Возвращает true
76 Записывает в CompressedSize значение Buffer.Num()
78 Объявляет — TArray<uint8> UncompressedBuffer;
79 Вызывает UncompressedBuffer.SetNumUninitialized(UncompressedSize)
81 Если (FCompression::UncompressMemory(NAME_Zlib, UncompressedBuffer.GetData(), UncompressedSize, Buffer.GetData(), Buffer.Num()))
83   Записывает в Buffer значение MoveTemp(UncompressedBuffer)
84   Записывает в bIsCompressed значение false
85   Возвращает true
87 Возвращает false
```

<a id="sym-728022"></a>

## FRigVMObjectArchive::ToString

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 90 · function

```
FString FRigVMObjectArchive::ToString()
```

AST · строки 90–107

```
92 Если (IsEmpty())
94   Возвращает FString()
97 Вызывает Compress()
99 Объявляет — TArray<FString> VersionStrings;
100 Перебор — for (const TPair<FGuid,int32>& Pair : Versions)
102   Вызывает VersionStrings.Add(FString::Printf(TEXT("%s=%d"), *Pair.Key.ToString(EGuidFormats::Base36Encoded), Pair.Value))
104 Объявляет — const FString VersionsString = RigVMStringUtils::JoinStrings(VersionStrings, TEXT("|"));
105 Объявляет — const FString Base64Header = FString::Printf(TEXT("%d,%d,%s,Base64:"), CompressedSize, UncompressedSize, *VersionsString);
106 Возвращает Base64Header + FBase64::Encode(Buffer.GetData(), Buffer.Num())
```

<a id="sym-728023"></a>

## FRigVMObjectArchive::SetFromString

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 109 · function

```
bool FRigVMObjectArchive::SetFromString(const FString & InString)
```

AST · строки 109–173

```
111 Вызывает Reset()
113 Вызывает check(!InString.IsEmpty())
114 Вызывает check(InString.Contains(TEXT(",Base64:"), ESearchCase::CaseSensitive))
116 Объявляет — FStringView CompleteView(InString);
117 Объявляет — int32 Separator = INDEX_NONE;
118 Если (!CompleteView.FindChar(TEXT(':'), Separator))
120   Вызывает Reset()
121   Возвращает false
123 Объявляет — FStringView Header = CompleteView.Left(Separator);
124 Объявляет — FStringView Data = CompleteView.Mid(Separator + 1);
126 Если (!Header.FindChar(TEXT(','), Separator))
128   Вызывает Reset()
129   Возвращает false
131 Записывает в CompressedSize значение FCString::Atoi(*FString(Header.Left(Separator)))
132 Записывает в Header значение Header.Mid(Separator + 1)
133 Если (!Header.FindChar(TEXT(','), Separator))
135   Вызывает Reset()
136   Возвращает false
138 Записывает в UncompressedSize значение FCString::Atoi(*FString(Header.Left(Separator)))
139 Записывает в Header значение Header.Mid(Separator + 1)
140 Если (!Header.FindChar(TEXT(','), Separator))
142   Вызывает Reset()
143   Возвращает false
145 Объявляет — const FString VersionsString = FString(Header.Left(Separator));
146 Объявляет — TArray<FString> VersionStrings;
147 Вызывает RigVMStringUtils::SplitString(VersionsString, TEXT("|"), VersionStrings)
148 Перебор — for (const FString& VersionString: VersionStrings)
150   Объявляет — FString Guid,Value;
151   Если (!VersionString.Split(TEXT("="), &Guid, &Value))
153     Вызывает Reset()
154     Возвращает false
156   Вызывает Versions.Add(FGuid(Guid), FCString::Atoi(*Value))
158 Записывает в Header значение Header.Mid(Separator + 1)
159 Если (Header != TEXT("Base64"))
161   Вызывает Reset()
162   Возвращает false
165 Если (!FBase64::Decode(FString(Data), Buffer))
167   Вызывает Reset()
168   Возвращает false
171 Записывает в bIsCompressed значение CompressedSize != INDEX_NONE && CompressedSize < UncompressedSize
172 Возвращает true
```

<a id="sym-728024"></a>

## FRigVMObjectArchive::SetVersionsFromArchive

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 175 · function

```
void FRigVMObjectArchive::SetVersionsFromArchive(const FArchive & Ar)
```

AST · строки 175–186

```
177 Объявляет — const FCustomVersionContainer& VersionContainer = Ar.GetCustomVersions();
178 Объявляет — const FCustomVersionArray& CustomVersions = VersionContainer.GetAllVersions();
180 Вызывает Versions.Reset()
181 Вызывает Versions.Reserve(CustomVersions.Num())
182 Перебор — for (const FCustomVersion& CustomVersion : CustomVersions)
184   Записывает в Versions.FindOrAdd(CustomVersion.Key, 0) значение CustomVersion.Version
```

<a id="sym-728025"></a>

## FRigVMObjectArchiveWriter::FRigVMObjectArchiveWriter

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 188 · function

```
FRigVMObjectArchiveWriter::FRigVMObjectArchiveWriter(FRigVMObjectArchive & InArchive,const UObject * InRoot)
```

AST · строки 188–199

```
189 Инициализирует — : Archive( InArchive ) , Offset(0) , Root( InRoot ) , RootPathName( InRoot ? InRoot->GetPathName() : FString() )
194 Вызывает SetIsSaving(true)
195 Вызывает SetIsLoading(false)
196 Вызывает UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
197 Вызывает UsingCustomVersion(FRigVMObjectVersion::GUID)
198 Записывает в ArIgnoreOuterRef значение 1
```

<a id="sym-728026"></a>

## FRigVMObjectArchiveWriter::~FRigVMObjectArchiveWriter

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 201 · function

```
FRigVMObjectArchiveWriter::~FRigVMObjectArchiveWriter()
```

Передаёт управление Archive.SetVersionsFromArchive с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает Archive.SetVersionsFromArchive(*this)
```

<a id="sym-728027"></a>

## FRigVMObjectArchiveWriter::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 206 · function

```
void FRigVMObjectArchiveWriter::Serialize(void * V,int64 Length)
```

AST · строки 206–237

```
208 Если (Length == 0)
210   Вызывает check(V == nullptr)
212 Иначе
214   Вызывает check(V)
215   Объявляет — int32 Start = IntCastChecked<int32, int64>(Offset);
217   Если (Archive.Buffer.IsValidIndex(Start))
219     Объявляет — const int32 MissingBytes = IntCastChecked<int32, int64>(Length) - (Archive.Buffer.Num() - Start);
220     Если (MissingBytes > 0)
222       Операция — (void)Archive.Buffer.AddUninitialized(MissingBytes)
225   Иначе
225     Если (Start == Archive.Buffer.Num())
227       Записывает в Start значение Archive.Buffer.AddUninitialized(IntCastChecked<int32, int64>(Length))
229     Иначе
231       Вызывает checkNoEntry()
234   Вызывает FMemory::Memcpy( &(Archive.Buffer[Start]), V, Length )
235   Обновляет Offset операцией += с Length
```

<a id="sym-728028"></a>

## FRigVMObjectArchiveWriter::Tell

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 239 · function

```
int64 FRigVMObjectArchiveWriter::Tell()
```

AST · строки 239–242

```
241 Возвращает Offset
```

<a id="sym-728029"></a>

## FRigVMObjectArchiveWriter::TotalSize

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 244 · function

```
int64 FRigVMObjectArchiveWriter::TotalSize()
```

Возвращает результат Archive.Buffer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает Archive.Buffer.Num()
```

<a id="sym-728030"></a>

## FRigVMObjectArchiveWriter::Seek

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 249 · function

```
void FRigVMObjectArchiveWriter::Seek(int64 InPos)
```

AST · строки 249–253

```
251 Вызывает check((InPos >= 0) && (InPos <= Archive.Buffer.Num()))
252 Записывает в Offset значение InPos
```

<a id="sym-728031"></a>

## FRigVMObjectArchiveWriter::operator <<

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 255 · function

```
FArchive & FRigVMObjectArchiveWriter::operator <<(UObject * & Obj)
```

Границы Ctags · строки 255–317

```
257 Если (Obj)
259   Объявляет — bool bStorePath = true;
260   Если (!VisitedObjects.Contains(Obj))
262     Если ((Obj == Root) || Obj->GetPathName().StartsWith(RootPathName, ESearchCase::CaseSensitive))
264       Вызывает VisitedObjects.Add(Obj)
265       Записывает в bStorePath значение false
267       Объявляет — uint8 State = StoringFullObject;
268       Операция — *this << State
269       Объявляет — FName ClassName = *Obj->GetClass()->GetPathName();
270       Операция — *this << ClassName
271       Объявляет — FName ObjectName = *Obj->GetName();
272       Операция — *this << ObjectName
273       Объявляет — int32 ObjectFlags = (int32)Obj->GetFlags();
274       Операция — *this << ObjectFlags
276       Объявляет — FName OuterPathName = FName(NAME_None);
277       Если (UObject* Outer = Obj->GetOuter())
279         Если (VisitedObjects.Contains(Outer))
281           Объявляет — FString OuterPathNameString = Outer->GetPathName();
282           Если (OuterPathNameString.StartsWith(RootPathName, ESearchCase::CaseSensitive))
284             Записывает в OuterPathNameString значение OuterPathNameString.Mid(RootPathName.Len())
286           Записывает в OuterPathName значение OuterPathNameString.IsEmpty() ? FName(NAME_None) : *OuterPathNameString
290       Операция — *this << OuterPathName
292       Вызывает Obj->Serialize(*this)
296   Если (bStorePath)
298     Объявляет — FString PathNameString = Obj->GetPathName();
299     Если (PathNameString.StartsWith(RootPathName, ESearchCase::CaseSensitive))
301       Записывает в PathNameString значение PathNameString.Mid(RootPathName.Len())
304     Объявляет — uint8 State = StoringArchiveLocalPath;
305     Операция — *this << State
306     Объявляет — FName PathName = *PathNameString;
307     Операция — *this << PathName
310 Иначе
312   Объявляет — uint8 State = StoringNullptr;
313   Операция — *this << State
316 Возвращает *this
```

<a id="sym-728032"></a>

## FRigVMObjectArchiveWriter::operator <<

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 319 · function

```
FArchive & FRigVMObjectArchiveWriter::operator <<(FName & Value)
```

Границы Ctags · строки 319–339

```
321 Если (const int64* NameOffsetPtr = NameToOffset.Find(Value))
323   Объявляет — uint8 State = StoringNameAsOffset;
324   Операция — *this << State
326   Объявляет — int64 NameOffset = *NameOffsetPtr;
327   Операция — *this << NameOffset
329 Иначе
331   Объявляет — uint8 State = StoringNameAsString;
332   Операция — *this << State
333   Вызывает NameToOffset.Add(Value, Tell())
334   Объявляет — FString NameAsString = Value.IsNone() ? FString() : Value.ToString();
335   Операция — *this << NameAsString
338 Возвращает *this
```

<a id="sym-728033"></a>

## FRigVMObjectArchiveWriter::operator <<

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 341 · function

```
FArchive & FRigVMObjectArchiveWriter::operator <<(FText & Value)
```

Границы Ctags · строки 341–346

```
343 Объявляет — FString ValueString = Value.ToString();
344 Операция — *this << ValueString
345 Возвращает *this
```

<a id="sym-728034"></a>

## FRigVMObjectArchiveReader::FRigVMObjectArchiveReader

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 348 · function

```
FRigVMObjectArchiveReader::FRigVMObjectArchiveReader(FRigVMObjectArchive & InArchive,const UObject * InRoot)
```

AST · строки 348–356

```
349 Инициализирует — : FRigVMObjectArchiveWriter(InArchive, InRoot)
351 Вызывает SetIsSaving(false)
352 Вызывает SetIsLoading(true)
353 Вызывает Archive.Decompress()
355 Вызывает ReadVersions()
```

<a id="sym-728035"></a>

## FRigVMObjectArchiveReader::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 358 · function

```
void FRigVMObjectArchiveReader::Serialize(void * V,int64 Length)
```

AST · строки 358–371

```
360 Если (Length == 0)
362   Вызывает check(V == nullptr)
364 Иначе
366   Вызывает check(V)
367   Вызывает check(Archive.Buffer.Num() >= Offset + Length)
368   Вызывает FMemory::Memcpy( V, &(Archive.Buffer[IntCastChecked<int32, int64>(Offset)]), Length )
369   Обновляет Offset операцией += с Length
```

<a id="sym-728036"></a>

## FRigVMObjectArchiveReader::operator <<

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 373 · function

```
FArchive & FRigVMObjectArchiveReader::operator <<(UObject * & Obj)
```

Границы Ctags · строки 373–461

```
375 Объявляет — uint8 State = UINT8_MAX;
376 Операция — *this << State
378 Если (State == StoringNullptr)
380   Записывает в Obj значение nullptr
382 Иначе
384   Если (State == StoringFullObject)
386     Объявляет — const FObjectHeader Header = ReadObjectHeader();
387     Вызывает check(Header.IsValid())
389     Объявляет — const EObjectFlags Flags = Header.Flags | RF_NeedPostLoad;
391     Если (Obj != Root)
393       Объявляет — UObject* Outer = const_cast<UObject*>(Root);
394       Если (!Header.OuterPathName.IsNone())
396         Записывает в Outer значение ReadObjects.FindChecked(Header.OuterPathName)
399       Записывает в Obj значение StaticFindObjectFast(Header.Class, Outer, Header.Name)
400       Если (Obj == nullptr || !IsValid(Obj))
402         Записывает в Obj значение NewObject<UObject>(Outer, Header.Class, Header.Name, Flags)
404       Иначе
406         Вызывает Obj->SetFlags(Flags)
409     Иначе
411       Вызывает check(IsValid(Obj))
414     Объявляет — FString PathNameString = Obj->GetPathName();
415     Если (PathNameString.StartsWith(RootPathName, ESearchCase::CaseSensitive))
417       Записывает в PathNameString значение PathNameString.Mid(RootPathName.Len())
419     Объявляет — const FName PathName = *PathNameString;
421     Вызывает check(!ReadObjects.Contains(PathName))
422     Вызывает ReadObjects.Add(PathName, Obj)
424     Вызывает Obj->Serialize(*this)
425     Вызывает DeserializedObjects.Add(Obj)
427   Иначе
427     Если (State == StoringArchiveLocalPath)
429       Объявляет — FName PathName;
430       Операция — *this << PathName
432       Если (UObject** PreviouslyReadObj = ReadObjects.Find(PathName))
434         Записывает в Obj значение *PreviouslyReadObj
435         Вызывает check(Obj)
437       Иначе
439         Записывает в Obj значение FindObject<UObject>(nullptr, *PathName.ToString(), EFindObjectFlags::None)
440         Вызывает check(Obj)
441         Вызывает ReadObjects.Add(PathName, Obj)
444     Иначе
446       Вызывает checkNoEntry()
450 Если (Obj == Root)
453   Перебор — for(UObject* DeserializedObject : DeserializedObjects)
455     Вызывает DeserializedObject->PostLoad()
456     Вызывает DeserializedObject->ClearFlags(RF_NeedPostLoad)
460 Возвращает *this
```

<a id="sym-728037"></a>

## FRigVMObjectArchiveReader::operator <<

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 463 · function

```
FArchive & FRigVMObjectArchiveReader::operator <<(FName & Value)
```

Границы Ctags · строки 463–512

```
465 Объявляет — uint8 State = UINT8_MAX;
466 Операция — *this << State
468 Объявляет — auto ReadNameString = [this, &Value]() { const int64 OffsetOfString = Tell(); FString NameAsString; *this << NameAsString; if(NameAsString.IsEmpty()) { Value = FName(NAME_None); } else { Value = *NameAsString; } OffsetToName.FindOrAdd(OffsetOfString) = Value; };
484 Если (State == StoringNameAsString)
487   Вызывает ReadNameString()
489 Иначе
489   Если (State == StoringNameAsOffset)
491     Объявляет — int64 OffsetOfString = -1;
492     Операция — *this << OffsetOfString
493     Вызывает check(Archive.Buffer.IsValidIndex(IntCastChecked<int32, int64>(OffsetOfString)))
495     Если (const FName* NamePtr = OffsetToName.Find(OffsetOfString))
497       Записывает в Value значение *NamePtr
499     Иначе
501       Объявляет — TGuardValue<int64> OffsetGuard(Offset, Offset);
502       Вызывает Seek(OffsetOfString)
503       Вызывает ReadNameString()
506   Иначе
508     Вызывает checkNoEntry()
511 Возвращает *this
```

<a id="sym-728038"></a>

## FRigVMObjectArchiveReader::operator <<::__anon9aafcd870102

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 469 · function

```
FRigVMObjectArchiveReader::operator <<::__anon9aafcd870102()
```

Лямбда AST · строки 469–482

```
468 Захват лямбды — [this, &Value]
470 Объявляет — const int64 OffsetOfString = Tell();
471 Объявляет — FString NameAsString;
472 Операция — *this << NameAsString
473 Если (NameAsString.IsEmpty())
475   Записывает в Value значение FName(NAME_None)
477 Иначе
479   Записывает в Value значение *NameAsString
481 Записывает в OffsetToName.FindOrAdd(OffsetOfString) значение Value
```

<a id="sym-728039"></a>

## FRigVMObjectArchiveReader::operator <<

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 514 · function

```
FArchive & FRigVMObjectArchiveReader::operator <<(FText & Value)
```

Границы Ctags · строки 514–520

```
516 Объявляет — FString ValueString;
517 Операция — *this << ValueString
518 Записывает в Value значение FText::FromString(ValueString)
519 Возвращает *this
```

<a id="sym-728040"></a>

## FRigVMObjectArchiveReader::ReadObjectHeader

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 522 · function

```
FRigVMObjectArchiveReader::FObjectHeader FRigVMObjectArchiveReader::ReadObjectHeader(int64 InPosition)
```

AST · строки 522–556

```
524 Объявляет — const int64 CurrentPosition = Tell();
525 Если (InPosition != INDEX_NONE)
527   Вызывает Seek(InPosition)
530 Объявляет — FObjectHeader Header;
531 Объявляет — FName ClassName = FName(NAME_None);
532 Операция — *this << ClassName
534 Если (UClass** ClassPtr = ReadClasses.Find(ClassName))
536   Записывает в Header.Class значение *ClassPtr
538 Иначе
540   Записывает в Header.Class значение FindObject<UClass>(nullptr, *ClassName.ToString(), EFindObjectFlags::None)
541   Вызывает ReadClasses.Add(ClassName, Header.Class)
544 Операция — *this << Header.Name
545 Объявляет — int32 ObjectFlags = (int32)Header.Flags;
546 Операция — *this << ObjectFlags
547 Записывает в Header.Flags значение (EObjectFlags)ObjectFlags
548 Операция — *this << Header.OuterPathName
550 Если (InPosition != INDEX_NONE)
552   Вызывает Seek(CurrentPosition)
555 Возвращает Header
```

<a id="sym-728041"></a>

## FRigVMObjectArchiveReader::GetRootObjectHeader

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 558 · function

```
FRigVMObjectArchiveReader::FObjectHeader FRigVMObjectArchiveReader::GetRootObjectHeader()
```

AST · строки 558–573

```
560 Объявляет — TGuardValue<int64> OffsetGuard(Offset, Offset);
562 Вызывает Seek(0)
564 Объявляет — uint8 State = UINT8_MAX;
565 Операция — *this << State
567 Если (State == StoringFullObject)
569   Возвращает ReadObjectHeader()
572 Возвращает FObjectHeader()
```

<a id="sym-728042"></a>

## FRigVMObjectArchiveReader::ReadVersions

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 575 · function

```
void FRigVMObjectArchiveReader::ReadVersions()
```

AST · строки 575–588

```
577 Если (Archive.Versions.IsEmpty())
579   Завершает вызов без значения
582 Объявляет — FCustomVersionContainer VersionContainer = GetCustomVersions();
583 Перебор — for (const TPair<FGuid,int32>& Pair : Archive.Versions)
585   Вызывает VersionContainer.SetVersion(Pair.Key, Pair.Value, VersionContainer.GetFriendlyName(Pair.Key))
587 Вызывает SetCustomVersions(VersionContainer)
```

<a id="sym-728043"></a>

## operator <<

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMObjectArchive.cpp, строка 590 · function

```
FArchive & operator <<(FArchive & Ar,FRigVMObjectArchive & Data)
```

Границы Ctags · строки 590–605

```
592 Если (!Ar.IsLoading() || Ar.CustomVer(FRigVMObjectVersion::GUID) >= FRigVMObjectVersion::ObjectArchiveVersionContainerSerialization)
594   Операция — Ar << Data.Versions
596 Иначе
598   Вызывает Data.SetVersionsFromArchive(Ar)
600 Операция — Ar << Data.Buffer
601 Операция — Ar << Data.UncompressedSize
602 Операция — Ar << Data.CompressedSize
603 Операция — Ar << Data.bIsCompressed
604 Возвращает Ar
```

<a id="sym-728044"></a>

## FRigVMInstructionVisitInfo::SetupInstructionTracking

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMProfilingInfo.cpp, строка 7 · function

```
void FRigVMInstructionVisitInfo::SetupInstructionTracking(int32 InInstructionCount,int32 InCallableCount)
```

AST · строки 7–17

```
9 Ветка препроцессора — #if WITH_EDITOR
10   Вызывает ResetInstructionVisitedDuringLastRun(InInstructionCount)
11   Вызывает SetNumInstructionVisitedDuringLastRunZeroed(InInstructionCount)
12   Вызывает ResetInstructionVisitOrder(InInstructionCount)
13   Вызывает ResetCallableVisitedDuringLastRun(InCallableCount)
14   Вызывает SetNumCallableVisitedDuringLastRunZeroed(InCallableCount)
15   Вызывает ResetCallableVisitOrder(InCallableCount)
```

<a id="sym-728045"></a>

## FRigVMProfilingInfo::SetupInstructionTracking

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMProfilingInfo.cpp, строка 19 · function

```
void FRigVMProfilingInfo::SetupInstructionTracking(int32 InInstructionCount,int32 InCallableCount,bool bEnableProfiling)
```

AST · строки 19–30

```
21 Ветка препроцессора — #if WITH_EDITOR
22   Вызывает ResetInstructionCyclesDuringLastRun(InInstructionCount)
23   Вызывает ResetCallableCyclesDuringLastRun(InCallableCount)
24   Если (bEnableProfiling)
26     Вызывает InitInstructionCyclesDuringLastRunValues(InInstructionCount, UINT64_MAX)
27     Вызывает InitCallableCyclesDuringLastRunValues(InCallableCount, UINT64_MAX)
```

<a id="sym-728046"></a>

## FRigVMProfilingInfo::StartProfiling

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMProfilingInfo.cpp, строка 32 · function

```
void FRigVMProfilingInfo::StartProfiling(bool bEnableProfiling)
```

AST · строки 32–42

```
34 Ветка препроцессора — #if WITH_EDITOR
35   Вызывает SetStartCycles(0)
36   Вызывает SetOverallCycles(0)
37   Если (bEnableProfiling)
39     Вызывает SetStartCycles(FPlatformTime::Cycles64())
```

<a id="sym-728047"></a>

## FRigVMProfilingInfo::StopProfiling

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMProfilingInfo.cpp, строка 44 · function

```
void FRigVMProfilingInfo::StopProfiling()
```

AST · строки 44–50

```
46 Ветка препроцессора — #if WITH_EDITOR
47   Объявляет — const uint64 Cycles = GetOverallCycles() > 0 ? GetOverallCycles() : (FPlatformTime::Cycles64() - GetStartCycles());
48   Записывает в LastExecutionMicroSeconds значение static_cast<double>(Cycles) * FPlatformTime::GetSecondsPerCycle() * 1000.0 * 1000.0
```

<a id="sym-728048"></a>

## FRigVMPropertyDescription::FRigVMPropertyDescription

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 16 · function

```
FRigVMPropertyDescription::FRigVMPropertyDescription(const FProperty * InProperty,const FString & InDefaultValue,const FName & InName,const bool bAllowSpacesInName)
```

AST · строки 16–128

```
17 Инициализирует — : Name(InName) , Property(InProperty) , CPPType() , CPPTypeObject(nullptr) , Containers() , DefaultValue(InDefaultValue)
24 Если (InName.IsNone() && Property != nullptr)
26   Записывает в Name значение Property->GetFName()
29 Если (CPPType.IsEmpty() && Property != nullptr)
31   Записывает в CPPType значение RigVMTypeUtils::GetCPPTypeFromProperty(Property)
33   Если (CPPType == RigVMTypeUtils::UInt8Type)
35     Если (CastField<FBoolProperty>(Property))
37       Записывает в CPPType значение RigVMTypeUtils::BoolType
40   Иначе
40     Если (CPPType == RigVMTypeUtils::UInt8ArrayType)
42       Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
44         Если (CastField<FBoolProperty>(ArrayProperty->Inner))
46           Записывает в CPPType значение RigVMTypeUtils::BoolArrayType
52 Если (CPPTypeObject == nullptr && Property != nullptr)
54   Объявляет — const FProperty* ValueProperty = Property;
55   Цикл с условием — while(const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(ValueProperty))
57     Записывает в ValueProperty значение ArrayProperty->Inner
59   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(ValueProperty))
61     Записывает в CPPTypeObject значение StructProperty->Struct
63   Ветка препроцессора — #if UE_RIGVM_UOBJECT_PROPERTIES_ENABLED
64     Вложенное определение — else if(const FClassProperty* ClassProperty = CastField<FClassProperty>(ValueProperty))
68     Вложенное определение — else if(const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(ValueProperty))
73   Ветка препроцессора — #if UE_RIGVM_UINTERFACE_PROPERTIES_ENABLED
74     Вложенное определение — else if (const FInterfaceProperty* InterfaceProperty = CastField<FInterfaceProperty>(ValueProperty))
79   Вложенное определение — else if(const FEnumProperty* EnumProperty = CastField<FEnumProperty>(ValueProperty))
83   Вложенное определение — else if(const FByteProperty* ByteProperty = CastField<FByteProperty>(ValueProperty))
90 Вызывает SanitizeName(bAllowSpacesInName)
94 Объявляет — const FProperty* ChildProperty = InProperty;
95 Тело цикла — do
97   Если (ChildProperty->IsA<FObjectProperty>() || ChildProperty->IsA<FSoftObjectProperty>())
100     Вызывает checkf(RigVMCore::SupportsUObjects(), TEXT("UClass types are not supported."))
103   Если (ChildProperty->IsA<FInterfaceProperty>())
105     Вызывает checkf(RigVMCore::SupportsUInterfaces(), TEXT("UInterface types are not supported."))
108   Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(ChildProperty))
110     Вызывает Containers.Add(EPinContainerType::Array)
111     Записывает в ChildProperty значение ArrayProperty->Inner
113   Иначе
113     Если (const FSetProperty* SetProperty = CastField<FSetProperty>(ChildProperty))
115       Вызывает checkNoEntry()
117     Иначе
117       Если (const FMapProperty* MapProperty = CastField<FMapProperty>(ChildProperty))
119         Вызывает Containers.Add(EPinContainerType::Map)
120         Записывает в ChildProperty значение MapProperty->ValueProp
122       Иначе
124         Записывает в ChildProperty значение nullptr
95 Условие продолжения — (ChildProperty)
```

<a id="sym-728049"></a>

## FRigVMPropertyDescription::FRigVMPropertyDescription

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 130 · function

```
FRigVMPropertyDescription::FRigVMPropertyDescription(const FName & InName,const FString & InCPPType,UObject * InCPPTypeObject,const FString & InDefaultValue,const bool bAllowSpacesInName)
```

AST · строки 130–181

```
131 Инициализирует — : Name(InName) , Property(nullptr) , CPPType(InCPPType) , CPPTypeObject(InCPPTypeObject) , Containers() , DefaultValue(InDefaultValue)
138 Если (CPPTypeObject)
140   Если (CPPTypeObject->IsA<UClass>())
142     Если (!RigVMCore::SupportsUInterfaces() || !Cast<UClass>(CPPTypeObject)->IsChildOf<UInterface>())
144       Вызывает checkf(RigVMCore::SupportsUObjects(), TEXT("UClass types are not supported."))
150 Вызывает SanitizeName(bAllowSpacesInName)
152 Объявляет — FString TailCPPType = CPPType;
156 Тело цикла — do
158   Если (TailCPPType.RemoveFromStart(ArrayPrefix))
160     Вызывает Containers.Add(EPinContainerType::Array)
161     Вызывает verify(TailCPPType.RemoveFromEnd(ContainerSuffix))
163   Иначе
163     Если (TailCPPType.RemoveFromStart(MapPrefix))
165       Вызывает Containers.Add(EPinContainerType::Map)
166       Вызывает verify(TailCPPType.RemoveFromEnd(ContainerSuffix))
168     Иначе
170       Выходит из ближайшего цикла или switch — break;
156 Условие продолжения — (!TailCPPType.IsEmpty())
176 Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(CPPTypeObject))
178   Вызывает checkf(TailCPPType == RigVMTypeUtils::GetUniqueStructTypeName(ScriptStruct), TEXT("CPPType '%s' doesn't match provided Struct '%s'"), *TailCPPType, *RigVMTypeUtils::GetUniqueStructTypeName(ScriptStruct))
```

<a id="sym-728050"></a>

## FRigVMPropertyDescription::FRigVMPropertyDescription

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 184 · function

```
FRigVMPropertyDescription::FRigVMPropertyDescription(const FName & InName,const FString & InCPPType,UObject * InCPPTypeObject,const FString & InDefaultValue,const EPropertyFlags InPropertyFlags,const TMap<FName,FString> & InMetaData,const bool bAllowSpacesInName)
```

AST · строки 184–194

```
188 Инициализирует — : FRigVMPropertyDescription(InName, InCPPType, InCPPTypeObject, InDefaultValue, bAllowSpacesInName)
190 Записывает в PropertyFlags значение InPropertyFlags
191 Ветка препроцессора — #if WITH_EDITOR
192   Записывает в MetaData значение InMetaData
```

<a id="sym-728051"></a>

## FRigVMPropertyDescription::SanitizeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 196 · function

```
FName FRigVMPropertyDescription::SanitizeName(const FName & InName,const bool bAllowSpaces)
```

AST · строки 196–208

```
198 Объявляет — FString NameString = InName.ToString();
199 Вызывает SanitizeName(NameString, bAllowSpaces)
201 Если (NameString != InName.ToString())
203   Возвращает *NameString
206 Возвращает InName
```

<a id="sym-728052"></a>

## FRigVMPropertyDescription::SanitizeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 210 · function

```
void FRigVMPropertyDescription::SanitizeName(FString & InString,const bool bAllowSpaces)
```

AST · строки 210–227

```
213 Цикл — for (int32 i = 0; i < InString.Len(); ++i)
215   Объявляет — TCHAR& C = InString[i];
217   Объявляет — const bool bGoodChar = FChar::IsAlpha(C) || // Any letter (C == '_') || // _ anytime (bAllowSpaces && (i > 0) && (C == ' ')) || // spaces after the first character ((i > 0) && (FChar::IsDigit(C)));
222   Если (!bGoodChar)
224     Записывает в C значение '_'
```

<a id="sym-728053"></a>

## FRigVMPropertyDescription::SanitizeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 229 · function

```
void FRigVMPropertyDescription::SanitizeName(const bool bAllowSpaces)
```

AST · строки 229–232

```
231 Записывает в Name значение SanitizeName(Name, bAllowSpaces)
```

<a id="sym-728054"></a>

## FRigVMPropertyDescription::GetTailCPPType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 234 · function

```
FString FRigVMPropertyDescription::GetTailCPPType() const
```

AST · строки 234–265

```
236 Объявляет — FString TailCPPType = CPPType;
240 Перебор — for(EPinContainerType Container : Containers)
242   Выбор ветви — switch(Container)
244     Ветка EPinContainerType::Array
246       Вызывает verify(TailCPPType.RemoveFromStart(ArrayPrefix))
247       Вызывает verify(TailCPPType.RemoveFromEnd(ContainerSuffix))
248       Выходит из ближайшего цикла или switch — break;
250     Ветка EPinContainerType::Map
252       Вызывает verify(TailCPPType.RemoveFromStart(MapPrefix))
253       Вызывает verify(TailCPPType.RemoveFromEnd(ContainerSuffix))
254       Выходит из ближайшего цикла или switch — break;
256     Ветка EPinContainerType::None
257     Ветка default
259       Выходит из ближайшего цикла или switch — break;
264 Возвращает TailCPPType
```

<a id="sym-728055"></a>

## FRigVMPropertyBag::FRigVMPropertyBag

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 269 · function

```
FRigVMPropertyBag::FRigVMPropertyBag()
```

AST · строки 269–272

```
270 Инициализирует — : FInstancedPropertyBag()
271 Пустое тело функции.
```

<a id="sym-728056"></a>

## FRigVMPropertyBag::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 274 · function

```
bool FRigVMPropertyBag::Serialize(FArchive & Ar)
```

AST · строки 274–289

```
276 Вызывает UE_RIGVM_ARCHIVETRACE_SCOPE(Ar, TEXT("FRigVMPropertyBag"))
277 Вызывает Super::Serialize(Ar)
278 Вызывает UE_RIGVM_ARCHIVETRACE_ENTRY(Ar, TEXT("Super::Serialize"))
280 Если (Ar.IsLoading())
283   Вызывает Refresh()
285   Записывает в CachedMemoryHash значение 0
288 Возвращает true
```

<a id="sym-728057"></a>

## FRigVMPropertyBag::AddStructReferencedObjects

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 291 · function

```
void FRigVMPropertyBag::AddStructReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Super::AddStructReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 291–294

```
293 Вызывает Super::AddStructReferencedObjects(Collector)
```

<a id="sym-728058"></a>

## FRigVMPropertyBag::GetUserDefinedDependencies

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 296 · function

```
void FRigVMPropertyBag::GetUserDefinedDependencies(TArray<const UObject * > & OutDependencies) const
```

AST · строки 296–302

```
298 Вызывает ForEachObjectDependency([&OutDependencies](const UObject* Dependency) { OutDependencies.AddUnique(Dependency); })
```

<a id="sym-728059"></a>

## FRigVMPropertyBag::GetUserDefinedDependencies::__anon5d87237d0102

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 299 · function

```
FRigVMPropertyBag::GetUserDefinedDependencies::__anon5d87237d0102(const UObject* Dependency)
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — [&OutDependencies]
300 Вызывает OutDependencies.AddUnique(Dependency)
```

<a id="sym-728060"></a>

## FRigVMPropertyBag::GetRequiredPlugins

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 304 · function

```
void FRigVMPropertyBag::GetRequiredPlugins(TArray<FString> & OutPlugins) const
```

AST · строки 304–314

```
306 Вызывает ForEachObjectDependency([&OutPlugins](const UObject* Dependency) { const FString PluginName = RigVMTypeUtils::GetPluginName(Dependency); if (!PluginName.IsEmpty()) { OutPlugins.AddUnique(PluginName); } })
```

<a id="sym-728061"></a>

## FRigVMPropertyBag::GetRequiredPlugins::__anon5d87237d0202

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 307 · function

```
FRigVMPropertyBag::GetRequiredPlugins::__anon5d87237d0202(const UObject* Dependency)
```

Лямбда AST · строки 307–313

```
306 Захват лямбды — [&OutPlugins]
308 Объявляет — const FString PluginName = RigVMTypeUtils::GetPluginName(Dependency);
309 Если (!PluginName.IsEmpty())
311   Вызывает OutPlugins.AddUnique(PluginName)
```

<a id="sym-728062"></a>

## FRigVMPropertyBag::ForEachObjectDependency

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 316 · function

```
void FRigVMPropertyBag::ForEachObjectDependency(const TFunction<void (const UObject *)> & InCallBack) const
```

AST · строки 316–380

```
318 Если (!InCallBack)
320   Завершает вызов без значения
323 Объявляет — const TArray<const FProperty*>& Properties = GetProperties();
324 Перебор — for (const FProperty* Property : Properties)
326   Объявляет — const FProperty* PropertyToVisit = Property;
327   Цикл с условием — while (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(PropertyToVisit))
329     Записывает в PropertyToVisit значение ArrayProperty->Inner
331   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(PropertyToVisit))
333     Если (const UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(StructProperty->Struct))
335       Вызывает InCallBack(UserDefinedStruct)
338   Иначе
338     Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(PropertyToVisit))
340       Если (const UUserDefinedEnum* UserDefinedEnum = Cast<UUserDefinedEnum>(EnumProperty->GetEnum()))
342         Вызывает InCallBack(UserDefinedEnum)
345     Иначе
345       Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(PropertyToVisit))
347         Если (const UUserDefinedEnum* UserDefinedEnum = Cast<UUserDefinedEnum>(ByteProperty->Enum))
349           Вызывает InCallBack(UserDefinedEnum)
352       Иначе
352         Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(PropertyToVisit))
355           Если (PropertyToVisit == Property)
357             Объявляет — const UObject* Dependency = ObjectProperty->GetObjectPropertyValue_InContainer(Value.GetMemory());
358             Если (Dependency && FInternalUObjectBaseUtilityIsValidFlagsChecker::CheckObjectValidBasedOnItsFlags(Dependency))
360               Вызывает InCallBack(Dependency)
363           Иначе
363             Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
365               Если (const FObjectProperty* InnerObjectProperty = CastField<FObjectProperty>(ArrayProperty->Inner))
367                 Объявляет — FScriptArrayHelper_InContainer ArrayHelper(ArrayProperty, Value.GetMemory());
368                 Цикл — for (int32 ElementIndex = 0; ElementIndex < ArrayHelper.Num(); ElementIndex++)
370                   Объявляет — UObject* Dependency = InnerObjectProperty->GetObjectPropertyValue(ArrayHelper.GetRawPtr(ElementIndex));
371                   Если (Dependency && FInternalUObjectBaseUtilityIsValidFlagsChecker::CheckObjectValidBasedOnItsFlags(Dependency))
373                     Вызывает InCallBack(Dependency)
```

<a id="sym-728063"></a>

## FRigVMPropertyBag::AddProperties

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 382 · function

```
void FRigVMPropertyBag::AddProperties(const TArray<FRigVMPropertyDescription> & InPropertyDescriptions)
```

AST · строки 382–411

```
384 Объявляет — TArray<FPropertyBagPropertyDesc> BagDescriptors;
385 Вызывает BagDescriptors.Reserve(InPropertyDescriptions.Num())
388 Перебор — for (const FRigVMPropertyDescription& RigVMDescriptor : InPropertyDescriptions)
390   Если (!ensure(BagDescriptors.FindByPredicate([&RigVMDescriptor](const FPropertyBagPropertyDesc& Desc) { return Desc.Name == RigVMDescriptor.Name; }) == nullptr))
392     Вызывает UE_LOGF(LogRigVM, Error, "Detected duplicated name in the generated properties : [%ls]", *RigVMDescriptor.Name.ToString())
395   Объявляет — const FPropertyBagPropertyDesc& PropertyBagDescriptor = GeneratePropertyBagDescriptor(RigVMDescriptor, !RigVMDescriptor.Guid.IsValid());
396   Если (PropertyBagDescriptor.ValueType != EPropertyBagPropertyType::None)
398     Вызывает BagDescriptors.Add(PropertyBagDescriptor)
403 Вызывает Super::AddProperties(BagDescriptors)
405 Вызывает Refresh()
408 Вызывает SetDefaultValuesOnTailProperties(InPropertyDescriptions)
410 Записывает в CachedMemoryHash значение 0
```

<a id="sym-728064"></a>

## FRigVMPropertyBag::AddProperties::__anon5d87237d0302

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 390 · function

```
FRigVMPropertyBag::AddProperties::__anon5d87237d0302(const FPropertyBagPropertyDesc& Desc)
```

Лямбда AST · строки 390–390

```
390 Захват лямбды — [&RigVMDescriptor]
390 Возвращает Desc.Name == RigVMDescriptor.Name
```

<a id="sym-728065"></a>

## FRigVMPropertyBag::RemovePropertyByName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 413 · function

```
EPropertyBagAlterationResult FRigVMPropertyBag::RemovePropertyByName(const FName & InPropertyName)
```

AST · строки 413–423

```
415 Объявляет — const FName SanitizedName = FInstancedPropertyBag::SanitizePropertyName(InPropertyName);
416 Объявляет — const EPropertyBagAlterationResult Result = Super::RemovePropertyByName(SanitizedName);
417 Если (Result == EPropertyBagAlterationResult::Success)
419   Вызывает Refresh()
422 Возвращает Result
```

<a id="sym-728066"></a>

## FRigVMPropertyBag::GetPropertyIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 425 · function

```
int32 FRigVMPropertyBag::GetPropertyIndex(const FProperty * InProperty) const
```

AST · строки 425–435

```
427 Если (InProperty != nullptr)
429   Объявляет — const TArray<const FProperty*>& Properties = GetProperties();
431   Возвращает Properties.IndexOfByKey(InProperty)
434 Возвращает INDEX_NONE
```

<a id="sym-728067"></a>

## FRigVMPropertyBag::GetPropertyIndexByName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 437 · function

```
int32 FRigVMPropertyBag::GetPropertyIndexByName(const FName & InName) const
```

AST · строки 437–441

```
439 Объявляет — const FProperty* Property = FindPropertyByName(InName);
440 Возвращает GetPropertyIndex(Property)
```

<a id="sym-728068"></a>

## FRigVMPropertyBag::FindPropertyByName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 443 · function

```
FProperty * FRigVMPropertyBag::FindPropertyByName(const FName & InName) const
```

AST · строки 443–447

```
445 Объявляет — const FName SanitizedName = FInstancedPropertyBag::SanitizePropertyName(InName);
446 Возвращает Value.GetScriptStruct() != nullptr ? Value.GetScriptStruct()->FindPropertyByName(SanitizedName) : nullptr
```

<a id="sym-728069"></a>

## FRigVMPropertyBag::GetContainerPtr

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 449 · function

```
void * FRigVMPropertyBag::GetContainerPtr() const
```

AST · строки 449–452

```
451 Возвращает (void*)GetValue().GetMemory()
```

<a id="sym-728070"></a>

## FRigVMPropertyBag::GetDataAsString

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 458 · function

```
FString FRigVMPropertyBag::GetDataAsString(int32 InPropertyIndex,int32 PortFlags) const
```

AST · строки 458–467

```
460 Вызывает check(IsValidIndex(InPropertyIndex))
463 Объявляет — FString RetValue;
464 Объявляет — const uint8* Data = GetData<uint8>(InPropertyIndex);
465 Вызывает GetProperty(InPropertyIndex)->ExportTextItem_Direct(RetValue, Data, Data, nullptr, PortFlags)
466 Возвращает RetValue
```

<a id="sym-728071"></a>

## FRigVMPropertyBag::GetDataAsStringSafe

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 469 · function

```
FString FRigVMPropertyBag::GetDataAsStringSafe(int32 InPropertyIndex,int32 PortFlags) const
```

AST · строки 469–476

```
471 Если (!IsValidIndex(InPropertyIndex))
473   Возвращает FString()
475 Возвращает GetDataAsString(InPropertyIndex, PortFlags)
```

<a id="sym-728072"></a>

## FRigVMPropertyBag::SetDataFromString

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 478 · function

```
bool FRigVMPropertyBag::SetDataFromString(int32 InPropertyIndex,const FString & InValue)
```

AST · строки 478–501

```
480 Вызывает check(IsValidIndex(InPropertyIndex))
481 Объявляет — uint8* Data = GetData<uint8>(InPropertyIndex);
483 Объявляет — const FProperty* Property = GetProperty(InPropertyIndex);
485 Объявляет — FRigVMMemoryStorageImportErrorContext ErrorPipe(false);
486 Вызывает Property->ImportText_Direct(*InValue, Data, nullptr, EPropertyPortFlags::PPF_None, &ErrorPipe)
488 Если (ErrorPipe.NumErrors > 0)
491   Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
493     Объявляет — const FString ValueWithBraces = FString::Printf(UE::RigVM::RigVMCore::Private::BraceFormat, *InValue);
495     Записывает в ErrorPipe значение FRigVMMemoryStorageImportErrorContext(false)
496     Вызывает Property->ImportText_Direct(*ValueWithBraces, Data, nullptr, EPropertyPortFlags::PPF_None, &ErrorPipe)
500 Возвращает ErrorPipe.NumErrors == 0
```

<a id="sym-728073"></a>

## FRigVMPropertyBag::CopyProperty

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 505 · function

```
bool FRigVMPropertyBag::CopyProperty(const FProperty * InTargetProperty,uint8 * InTargetPtr,const FProperty * InSourceProperty,const uint8 * InSourcePtr)
```

AST · строки 505–667

```
511 Вызывает check(InTargetProperty != nullptr)
512 Вызывает check(InSourceProperty != nullptr)
513 Вызывает check(InTargetPtr != nullptr)
514 Вызывает check(InSourcePtr != nullptr)
519 Если (!InTargetProperty->SameType(InSourceProperty))
521   Если (const FFloatProperty* TargetFloatProperty = CastField<FFloatProperty>(InTargetProperty))
523     Если (const FDoubleProperty* SourceDoubleProperty = CastField<FDoubleProperty>(InSourceProperty))
525       Если (TargetFloatProperty->ArrayDim == SourceDoubleProperty->ArrayDim)
527         Объявляет — float* TargetFloats = (float*)InTargetPtr;
528         Объявляет — double* SourceDoubles = (double*)InSourcePtr;
529         Цикл — for (int32 Index = 0; Index < TargetFloatProperty->ArrayDim; Index++)
531           Записывает в TargetFloats[Index] значение (float)SourceDoubles[Index]
533         Возвращает true
537   Иначе
537     Если (const FDoubleProperty* TargetDoubleProperty = CastField<FDoubleProperty>(InTargetProperty))
539       Если (const FFloatProperty* SourceFloatProperty = CastField<FFloatProperty>(InSourceProperty))
541         Если (TargetDoubleProperty->ArrayDim == SourceFloatProperty->ArrayDim)
543           Объявляет — double* TargetDoubles = (double*)InTargetPtr;
544           Объявляет — float* SourceFloats = (float*)InSourcePtr;
545           Цикл — for (int32 Index = 0; Index < TargetDoubleProperty->ArrayDim; Index++)
547             Записывает в TargetDoubles[Index] значение (double)SourceFloats[Index]
549           Возвращает true
553     Иначе
553       Если (const FByteProperty* TargetByteProperty = CastField<FByteProperty>(InTargetProperty))
555         Если (const FEnumProperty* SourceEnumProperty = CastField<FEnumProperty>(InSourceProperty))
557           Если (TargetByteProperty->Enum == SourceEnumProperty->GetEnum())
559             Вызывает InTargetProperty->CopyCompleteValue(InTargetPtr, InSourcePtr)
560             Возвращает true
564       Иначе
564         Если (const FEnumProperty* TargetEnumProperty = CastField<FEnumProperty>(InTargetProperty))
566           Если (const FByteProperty* SourceByteProperty = CastField<FByteProperty>(InSourceProperty))
568             Если (TargetEnumProperty->GetEnum() == SourceByteProperty->Enum)
570               Вызывает InTargetProperty->CopyCompleteValue(InTargetPtr, InSourcePtr)
571               Возвращает true
575         Иначе
575           Если (const FArrayProperty* TargetArrayProperty = CastField<FArrayProperty>(InTargetProperty))
577             Если (const FArrayProperty* SourceArrayProperty = CastField<FArrayProperty>(InSourceProperty))
579               Объявляет — FScriptArrayHelper TargetArray(TargetArrayProperty, InTargetPtr);
580               Объявляет — FScriptArrayHelper SourceArray(SourceArrayProperty, InSourcePtr);
582               Если (TargetArrayProperty->Inner->IsA<FFloatProperty>())
584                 Если (SourceArrayProperty->Inner->IsA<FDoubleProperty>())
586                   Вызывает TargetArray.Resize(SourceArray.Num())
587                   Цикл — for (int32 Index = 0; Index < TargetArray.Num(); Index++)
589                     Объявляет — float* TargetFloat = (float*)TargetArray.GetRawPtr(Index);
590                     Объявляет — const double* SourceDouble = (const double*)SourceArray.GetRawPtr(Index);
591                     Записывает в *TargetFloat значение (float)*SourceDouble
593                   Возвращает true
596               Иначе
596                 Если (TargetArrayProperty->Inner->IsA<FDoubleProperty>())
598                   Если (SourceArrayProperty->Inner->IsA<FFloatProperty>())
600                     Вызывает TargetArray.Resize(SourceArray.Num())
601                     Цикл — for (int32 Index = 0; Index < TargetArray.Num(); Index++)
603                       Объявляет — double* TargetDouble = (double*)TargetArray.GetRawPtr(Index);
604                       Объявляет — const float* SourceFloat = (const float*)SourceArray.GetRawPtr(Index);
605                       Записывает в *TargetDouble значение (double)*SourceFloat
607                     Возвращает true
610                 Иначе
610                   Если (FByteProperty* TargetArrayInnerByteProperty = CastField<FByteProperty>(TargetArrayProperty->Inner))
612                     Если (FEnumProperty* SourceArrayInnerEnumProperty = CastField<FEnumProperty>(SourceArrayProperty->Inner))
614                       Если (TargetArrayInnerByteProperty->Enum == SourceArrayInnerEnumProperty->GetEnum())
616                         Вызывает InTargetProperty->CopyCompleteValue(InTargetPtr, InSourcePtr)
617                         Возвращает true
621                   Иначе
621                     Если (FEnumProperty* TargetArrayInnerEnumProperty = CastField<FEnumProperty>(TargetArrayProperty->Inner))
623                       Если (FByteProperty* SourceArrayInnerByteProperty = CastField<FByteProperty>(SourceArrayProperty->Inner))
625                         Если (TargetArrayInnerEnumProperty->GetEnum() == SourceArrayInnerByteProperty->Enum)
627                           Вызывает InTargetProperty->CopyCompleteValue(InTargetPtr, InSourcePtr)
628                           Возвращает true
637   Если (!InTargetProperty->SameType(InSourceProperty))
640     Объявляет — static TSet<FString> ReportedErrors;
642     Объявляет — const FString TargetType = RigVMTypeUtils::GetCPPTypeFromProperty(InTargetProperty);
643     Объявляет — const FString SourceType = RigVMTypeUtils::GetCPPTypeFromProperty(InSourceProperty);
645     Объявляет — UPackage* Package = InTargetProperty->GetOutermost();
647     Объявляет — FString Message = FString::Printf(TEXT("Failed to copy %s (%s) to %s (%s) in package %s"), *InSourceProperty->GetName(), *SourceType, *InTargetProperty->GetName(), *TargetType, Package ? *Package->GetName() : TEXT("<Unknown Package>"));
654     Если (!ReportedErrors.Contains(Message))
656       Вызывает UE_LOGF(LogRigVM, Error, "%ls", *Message)
657       Вызывает ReportedErrors.Add(Message)
660     Возвращает false
665 Вызывает InTargetProperty->CopyCompleteValue(InTargetPtr, InSourcePtr)
666 Возвращает true
```

<a id="sym-728074"></a>

## FRigVMPropertyBag::Refresh

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 674 · function

```
void FRigVMPropertyBag::Refresh()
```

Передаёт управление RefreshLinkedProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 674–677

```
676 Вызывает RefreshLinkedProperties()
```

<a id="sym-728075"></a>

## FRigVMPropertyBag::RefreshLinkedProperties

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 679 · function

```
void FRigVMPropertyBag::RefreshLinkedProperties()
```

AST · строки 679–692

```
681 Вызывает LinkedProperties.Reset()
683 Если (const UPropertyBag* CurrentBagStruct = GetPropertyBagStruct())
685   Объявляет — const FProperty* Property = CastField<FProperty>(CurrentBagStruct->ChildProperties);
686   Цикл с условием — while (Property)
688     Вызывает LinkedProperties.Add(Property)
689     Записывает в Property значение CastField<FProperty>(Property->Next)
```

<a id="sym-728076"></a>

## FRigVMPropertyBag::SetDefaultValues

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 694 · function

```
void FRigVMPropertyBag::SetDefaultValues(const TArray<FRigVMPropertyDescription> & InPropertyDescriptions)
```

AST · строки 694–707

```
697 Объявляет — const TArray<const FProperty*>& Properties = GetProperties();
699 Объявляет — const int32 NumProperties = Properties.Num();
700 Если (!ensure(NumProperties == InPropertyDescriptions.Num()))
702   Вызывает UE_LOGF(LogRigVM, Error, "Number of properties in storage is different from descriptors, unsupported type or duplicated name in the generated properties")
703   Завершает вызов без значения
706 Вызывает SetDefaultValuesOnTailProperties(InPropertyDescriptions)
```

<a id="sym-728077"></a>

## FRigVMPropertyBag::SetDefaultValuesOnTailProperties

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 709 · function

```
void FRigVMPropertyBag::SetDefaultValuesOnTailProperties(const TArray<FRigVMPropertyDescription> & InPropertyDescriptions)
```

AST · строки 709–729

```
712 Объявляет — const TArray<const FProperty*>& Properties = GetProperties();
714 Объявляет — const int32 NumProperties = Properties.Num();
715 Объявляет — const int32 StartIndex = NumProperties - InPropertyDescriptions.Num();
717 Цикл — for (int32 PropertyIndex = StartIndex; PropertyIndex < NumProperties; PropertyIndex++)
719   Объявляет — const FRigVMPropertyDescription& RigVMDesc = InPropertyDescriptions[PropertyIndex-StartIndex];
720   Объявляет — const FString& DefaultValue = RigVMDesc.DefaultValue;
722   Если (DefaultValue.IsEmpty() || DefaultValue == UE::RigVM::RigVMCore::Private::EmptyBraces)
724     Переходит к следующей итерации — continue;
727   Вызывает SetDataFromString(PropertyIndex, DefaultValue)
```

<a id="sym-728078"></a>

## FRigVMPropertyBag::GeneratePropertyBagDescriptor

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 732 · function

```
FPropertyBagPropertyDesc FRigVMPropertyBag::GeneratePropertyBagDescriptor(const FRigVMPropertyDescription & RigVMDescriptor,bool bComputeID)
```

AST · строки 732–788

```
734 Объявляет — FPropertyBagPropertyDesc Result;
736 Объявляет — EPropertyBagPropertyType PropertyBagType = EPropertyBagPropertyType::None;
737 Объявляет — FPropertyBagContainerTypes PropertyBagContainerTypes;
739 Если (GetPropertyTypeDataFromVMDescriptor(RigVMDescriptor, PropertyBagType, PropertyBagContainerTypes))
741   Объявляет — const FName SanitizedName = FInstancedPropertyBag::SanitizePropertyName(RigVMDescriptor.Name);
742   Если (PropertyBagContainerTypes.Num() > 0)
744     Записывает в Result значение FPropertyBagPropertyDesc(SanitizedName, PropertyBagContainerTypes, PropertyBagType, RigVMDescriptor.CPPTypeObject)
746   Иначе
748     Записывает в Result значение FPropertyBagPropertyDesc(SanitizedName, PropertyBagType, RigVMDescriptor.CPPTypeObject)
751   Записывает в Result.PropertyFlags значение RigVMDescriptor.PropertyFlags
752   Ветка препроцессора — #if WITH_EDITOR
753     Перебор — for (const TTuple<FName, FString>& MetaData : RigVMDescriptor.MetaData)
755       Вызывает Result.SetMetaData(MetaData.Key, MetaData.Value)
758     Вызывает Result.SetMetaData(FRigVMPropertyDescription::MD_DisplayName, RigVMDescriptor.Name.ToString())
761   Если (bComputeID)
763     Объявляет — const FString SanitizedNameStr = SanitizedName.ToString();
764     Объявляет — FBlake3 Builder;
765     Вызывает Builder.Update(*SanitizedNameStr, SanitizedNameStr.Len() * sizeof(TCHAR))
766     Вызывает Builder.Update(*RigVMDescriptor.CPPType, RigVMDescriptor.CPPType.Len() * sizeof(TCHAR))
767     Вызывает Builder.Update(&RigVMDescriptor.PropertyFlags, sizeof(RigVMDescriptor.PropertyFlags))
768     Ветка препроцессора — #if WITH_EDITORONLY_DATA
769       Перебор — for (FPropertyBagPropertyDescMetaData& MetaData : Result.MetaData)
771         Объявляет — const FString Key = MetaData.Key.ToString();
772         Объявляет — const FString Value = MetaData.Value;
773         Вызывает Builder.Update(*Key, Key.Len() * sizeof(TCHAR))
774         Вызывает Builder.Update(*Value, Value.Len() * sizeof(TCHAR))
778     Объявляет — FBlake3Hash Hash = Builder.Finalize();
779     Записывает в Result.ID значение FGuid::NewGuidFromHash(Hash)
781   Иначе
783     Записывает в Result.ID значение RigVMDescriptor.Guid
787 Возвращает Result
```

<a id="sym-728079"></a>

## FRigVMPropertyBag::GetPropertyTypeDataFromVMDescriptor

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyBag.cpp, строка 790 · function

```
bool FRigVMPropertyBag::GetPropertyTypeDataFromVMDescriptor(const FRigVMPropertyDescription & RigVMDescriptor,EPropertyBagPropertyType & OutBagPropertyType,FPropertyBagContainerTypes & OutBagContainerTypes)
```

AST · строки 790–895

```
792 Объявляет — EPropertyBagPropertyType BagPropertyType = EPropertyBagPropertyType::None;
794 Объявляет — FString VMTypeString = *RigVMDescriptor.CPPType;
796 Вызывает OutBagContainerTypes.Reset()
798 Если (RigVMTypeUtils::IsArrayType(VMTypeString))
800   Объявляет — const int32 NumContainers = RigVMDescriptor.Containers.Num();
801   Цикл — for (int i= 0; i < NumContainers; ++i)
803     Выбор ветви — switch (RigVMDescriptor.Containers[i])
805       Ветка EPinContainerType::Array
806         Вызывает OutBagContainerTypes.Add(EPropertyBagContainerType::Array)
807         Выходит из ближайшего цикла или switch — break;
808       Ветка EPinContainerType::Set
809         Вызывает ensureMsgf(false, TEXT("Unsuported Set type container : %s"), *VMTypeString)
810         Выходит из ближайшего цикла или switch — break;
811       Ветка EPinContainerType::Map
812         Вызывает ensureMsgf(false, TEXT("Unsuported Map type container : %s"), *VMTypeString)
813         Выходит из ближайшего цикла или switch — break;
814       Ветка default
815         Выходит из ближайшего цикла или switch — break;
819   Записывает в VMTypeString значение RigVMDescriptor.GetTailCPPType()
822 Объявляет — FName VMType = *VMTypeString;
824 Если (VMType == RigVMTypeUtils::BoolTypeName)
826   Записывает в OutBagPropertyType значение EPropertyBagPropertyType::Bool
828 Иначе
828   Если (VMType == RigVMTypeUtils::UInt8TypeName)
830     Записывает в OutBagPropertyType значение EPropertyBagPropertyType::Byte
832   Иначе
832     Если (VMType == RigVMTypeUtils::Int32TypeName || VMType == RigVMTypeUtils::IntTypeName)
834       Записывает в OutBagPropertyType значение EPropertyBagPropertyType::Int32
836     Иначе
836       Если (VMType == RigVMTypeUtils::UInt32TypeName)
838         Записывает в OutBagPropertyType значение EPropertyBagPropertyType::UInt32
840       Иначе
840         Если (VMType == RigVMTypeUtils::Int64TypeName)
842           Записывает в OutBagPropertyType значение EPropertyBagPropertyType::Int64
844         Иначе
844           Если (VMType == RigVMTypeUtils::UInt64TypeName)
846             Записывает в OutBagPropertyType значение EPropertyBagPropertyType::UInt64
848           Иначе
848             Если (VMType == RigVMTypeUtils::FloatTypeName)
850               Записывает в OutBagPropertyType значение EPropertyBagPropertyType::Float
852             Иначе
852               Если (VMType == RigVMTypeUtils::DoubleTypeName)
854                 Записывает в OutBagPropertyType значение EPropertyBagPropertyType::Double
856               Иначе
856                 Если (VMType == RigVMTypeUtils::FNameTypeName)
858                   Записывает в OutBagPropertyType значение EPropertyBagPropertyType::Name
860                 Иначе
860                   Если (VMType == RigVMTypeUtils::FStringTypeName)
862                     Записывает в OutBagPropertyType значение EPropertyBagPropertyType::String
864                   Иначе
864                     Если (VMType == RigVMTypeUtils::FTextTypeName)
866                       Записывает в OutBagPropertyType значение EPropertyBagPropertyType::Text
868                     Иначе
868                       Если (Cast<UScriptStruct>(RigVMDescriptor.CPPTypeObject))
870                         Записывает в OutBagPropertyType значение EPropertyBagPropertyType::Struct
872                       Иначе
872                         Если (Cast<UEnum>(RigVMDescriptor.CPPTypeObject))
874                           Записывает в OutBagPropertyType значение EPropertyBagPropertyType::Enum
876                         Иначе
876                           Если (Cast<UObject>(RigVMDescriptor.CPPTypeObject))
878                             Объявляет — const bool bIsClass = RigVMTypeUtils::IsUClassType(RigVMDescriptor.CPPType);
879                             Если (bIsClass)
881                               Записывает в OutBagPropertyType значение EPropertyBagPropertyType::Class
883                             Иначе
885                               Записывает в OutBagPropertyType значение EPropertyBagPropertyType::Object
888                           Иначе
890                             Вызывает ensureMsgf(false, TEXT("Unsupported type : %s"), *VMTypeString)
891                             Записывает в OutBagPropertyType значение EPropertyBagPropertyType::None
894 Возвращает OutBagPropertyType != EPropertyBagPropertyType::None
```

<a id="sym-728080"></a>

## FRigVMPropertyPath::FRigVMPropertyPath

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyPath.cpp, строка 10 · function

```
FRigVMPropertyPath::FRigVMPropertyPath()
```

AST · строки 10–14

```
11 Инициализирует — : Path() , Segments()
13 Пустое тело функции.
```

<a id="sym-728081"></a>

## FRigVMPropertyPath::FRigVMPropertyPath

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyPath.cpp, строка 16 · function

```
FRigVMPropertyPath::FRigVMPropertyPath(const FProperty * InProperty,const FString & InSegmentPath)
```

AST с фрагментами · строки 16–132

```
17 Инициализирует — : Path() , Segments()
20 Вызывает check(InProperty)
21 Вызывает check(!InSegmentPath.IsEmpty())
25 Объявляет — FString WorkPath = InSegmentPath;
26 Записывает в WorkPath значение WorkPath.Replace(TEXT("["), TEXT("."))
27 Записывает в WorkPath значение WorkPath.Replace(TEXT("]"), TEXT("."))
28 Записывает в WorkPath значение WorkPath.Replace(TEXT(".."), TEXT("."))
29 Вызывает WorkPath.TrimCharInline('.', nullptr)
33 Объявляет — const FProperty* Property = InProperty;
34 Цикл с условием — while(!WorkPath.IsEmpty())
37   Объявляет — FString PathSegment, PathRemainder;
38   Если (!WorkPath.Split(TEXT("."), &PathSegment, &PathRemainder))
40     Записывает в PathSegment значение WorkPath
41     Вызывает PathRemainder.Empty()
44   Объявляет — FRigVMPropertyPathSegment Segment;
46   Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
48     Записывает в Segment.Type значение ERigVMPropertyPathSegmentType::StructMember
50     Если (const FProperty* MemberProperty = StructProperty->Struct->FindPropertyByName(*PathSegment))
52       Записывает в Segment.Name значение MemberProperty->GetFName()
53       Записывает в Segment.Index значение MemberProperty->GetOffset_ForInternal()
54       Записывает в Property значение Segment.Property = MemberProperty
56     Иначе
58       Вызывает Segments.Empty()
59       Ветка препроцессора — #if UE_BUILD_DEBUG
60         Вызывает UE_LOGF(LogRigVM, Warning, "Unable to resolve property path '%ls' for property '%ls'.", *InSegmentPath, *InProperty->GetPathName())
62       Завершает вызов без значения
65   Иначе
65     Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
67       Записывает в Segment.Type значение ERigVMPropertyPathSegmentType::ArrayElement
68       Объявляет — const FProperty* ElementProperty = ArrayProperty->Inner;
69       Записывает в Segment.Name значение ElementProperty->GetFName()
70       Записывает в Segment.Index значение FCString::Atoi(*PathSegment)
71       Записывает в Segment.Property значение ArrayProperty
72       Записывает в Property значение ElementProperty
74     Иначе
74       Если (const FMapProperty* MapProperty = CastField<FMapProperty>(Property))
76         Записывает в Segment.Type значение ERigVMPropertyPathSegmentType::MapValue
77         Объявляет — const FProperty* ValueProperty = MapProperty->ValueProp;
78         Записывает в Segment.Name значение *PathSegment
79         Записывает в Segment.Index значение INDEX_NONE
80         Записывает в Segment.Property значение MapProperty
81         Записывает в Property значение ValueProperty
83       Иначе
83         Если (CastField<FSetProperty>(Property))
85           Вызывает Segments.Empty()
86           Ветка препроцессора — #if UE_BUILD_DEBUG
87             Вызывает UE_LOGF(LogRigVM, Warning, "Unable to resolve property path '%ls' for property '%ls'. FSetProperty is not supported.", *InSegmentPath, *InProperty->GetPathName())
89           Завершает вызов без значения
91         Иначе
93           Вызывает Segments.Empty()
94           Завершает вызов без значения
97   Вызывает Segments.Add(Segment)
98   Записывает в WorkPath значение PathRemainder
102 Вызывает Path.Empty()
103 Перебор — for(const FRigVMPropertyPathSegment& Segment : Segments)
105   Выбор ветви — switch(Segment.Type)
107     Ветка ERigVMPropertyPathSegmentType::StructMember
109       Если (!Path.IsEmpty())
111         Обновляет Path операцией += с TEXT(".")
113       Обновляет Path операцией += с Segment.Name.ToString()
114       Выходит из ближайшего цикла или switch — break;
116     Ветка ERigVMPropertyPathSegmentType::ArrayElement
118       Обновляет Path операцией += с TEXT("[") + FString::FromInt(Segment.Index) + TEXT("]")
119       Выходит из ближайшего цикла или switch — break;
121     Ветка ERigVMPropertyPathSegmentType::MapValue
123       Обновляет Path операцией += с TEXT("[") + Segment.Name.ToString() + TEXT("]")
124       Выходит из ближайшего цикла или switch — break;
126     Ветка default
128       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-728082"></a>

## FRigVMPropertyPath::GetName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyPath.cpp, строка 134 · function

```
FString FRigVMPropertyPath::GetName() const
```

AST · строки 134–152

```
136 Объявляет — TArray<FString> Parts;
137 Вызывает Parts.Reset(Segments.Num() + 2)
138 Вызывает Parts.Add(TEXT("PropertyPath"))
139 Вызывает Parts.Add(GetHeadCPPType().Replace(TEXT("<"), TEXT("_")).Replace(TEXT(">"), TEXT("_")))
140 Перебор — for(const FRigVMPropertyPathSegment& Segment : Segments)
142   Если (Segment.Type == ERigVMPropertyPathSegmentType::ArrayElement)
144     Вызывает Parts.Add(FString::FromInt(Segment.Index))
146   Иначе
148     Вызывает Parts.Add(Segment.Name.ToString())
151 Возвращает RigVMStringUtils::JoinStrings(Parts, TEXT("_"))
```

<a id="sym-728083"></a>

## FRigVMPropertyPath::GetHeadCPPType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyPath.cpp, строка 154 · function

```
FString FRigVMPropertyPath::GetHeadCPPType() const
```

AST · строки 154–185

```
156 Если (Segments.IsEmpty())
158   Возвращает FString()
161 Объявляет — const FRigVMPropertyPathSegment& FirstSegment = Segments[0];
162 Выбор ветви — switch(FirstSegment.Type)
164   Ветка ERigVMPropertyPathSegmentType::ArrayElement
165   Ветка ERigVMPropertyPathSegmentType::MapValue
168     Объявляет — FString ExtendedType;
169     Объявляет — FString BaseType = FirstSegment.Property->GetCPPType(&ExtendedType);
170     Возвращает BaseType + ExtendedType
172   Ветка ERigVMPropertyPathSegmentType::StructMember
174     Объявляет — UScriptStruct* OwnerStruct = Cast<UScriptStruct>(FirstSegment.Property->GetOwnerStruct());
175     Вызывает check(OwnerStruct)
176     Возвращает OwnerStruct->GetStructCPPName()
178   Ветка default
180     Вызывает checkNoEntry()
181     Выходит из ближайшего цикла или switch — break;
184 Возвращает FString()
```

<a id="sym-728084"></a>

## FRigVMPropertyPath::GetTailProperty

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyPath.cpp, строка 187 · function

```
const FProperty * FRigVMPropertyPath::GetTailProperty() const
```

AST · строки 187–219

```
189 Если (Segments.IsEmpty())
191   Возвращает nullptr
194 Объявляет — const FRigVMPropertyPathSegment& LastSegment = Segments[Num() - 1];
195 Выбор ветви — switch(LastSegment.Type)
197   Ветка ERigVMPropertyPathSegmentType::ArrayElement
199     Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(LastSegment.Property);
200     Возвращает ArrayProperty->Inner
202   Ветка ERigVMPropertyPathSegmentType::MapValue
204     Объявляет — const FMapProperty* MapProperty = CastFieldChecked<FMapProperty>(LastSegment.Property);
205     Возвращает MapProperty->ValueProp
207   Ветка ERigVMPropertyPathSegmentType::StructMember
209     Возвращает LastSegment.Property
211   Ветка default
213     Вызывает checkNoEntry()
214     Выходит из ближайшего цикла или switch — break;
218 Возвращает nullptr
```

<a id="sym-728085"></a>

## FRigVMPropertyPath::GetData_Internal

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMPropertyPath.cpp, строка 221 · function

```
uint8 * FRigVMPropertyPath::GetData_Internal(uint8 * InPtr,const FProperty * InProperty) const
```

AST · строки 221–274

```
223 Перебор — for(const FRigVMPropertyPathSegment& Segment : Segments)
225   Выбор ветви — switch(Segment.Type)
227     Ветка ERigVMPropertyPathSegmentType::StructMember
229       Ветка препроцессора — #if UE_BUILD_DEBUG
232         Объявляет — const FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(InProperty);
234         Записывает в InProperty значение Segment.Property
237       Обновляет InPtr операцией += с Segment.Property->GetOffset_ForInternal()
238       Выходит из ближайшего цикла или switch — break;
240     Ветка ERigVMPropertyPathSegmentType::ArrayElement
242       Ветка препроцессора — #if UE_BUILD_DEBUG
244         Вызывает check(InProperty->SameType(Segment.Property))
245         Записывает в InProperty значение CastFieldChecked<FArrayProperty>(Segment.Property)->Inner
247       Объявляет — FScriptArrayHelper ArrayHelper(CastFieldChecked<FArrayProperty>(Segment.Property), InPtr);
248       Если (!ArrayHelper.IsValidIndex(Segment.Index))
250         Возвращает nullptr
252       Записывает в InPtr значение ArrayHelper.GetRawPtr(Segment.Index)
253       Выходит из ближайшего цикла или switch — break;
255     Ветка ERigVMPropertyPathSegmentType::MapValue
257       Ветка препроцессора — #if UE_BUILD_DEBUG
259         Вызывает check(InProperty->SameType(Segment.Property))
260         Записывает в InProperty значение CastFieldChecked<FMapProperty>(Segment.Property)->ValueProp
262       Объявляет — FScriptMapHelper MapHelper(CastFieldChecked<FMapProperty>(Segment.Property), InPtr);
263       Записывает в InPtr значение MapHelper.FindValueFromHash(&Segment.Name)
263       Операция — ;
264       Выходит из ближайшего цикла или switch — break;
266     Ветка default
268       Выходит из ближайшего цикла или switch — break;
273 Возвращает InPtr
```

<a id="sym-728086"></a>

## FRegisterRigVMStructs::FRegisterRigVMStructs

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 35 · function

```
FRegisterRigVMStructs::FRegisterRigVMStructs(TConstArrayView<FRigVMCompiledInStruct> InStructs)
```

AST · строки 35–40

```
36 Инициализирует — : Structs(InStructs)
38 Записывает в Next значение GRigVMStructsToRegister
39 Записывает в GRigVMStructsToRegister значение this
```

<a id="sym-728087"></a>

## RegisterRigVMStructs

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 42 · function

```
void RegisterRigVMStructs()
```

AST · строки 42–54

```
44 Объявляет — FRegisterRigVMStructs* Head = GRigVMStructsToRegister;
45 Записывает в GRigVMStructsToRegister значение nullptr
46 Объявляет — FRigVMRegistry& Registry = FRigVMRegistry::Get();
47 Цикл — for (; Head != nullptr; Head = Head->Next)
49   Перебор — for (const FRigVMCompiledInStruct& Struct : Head->Structs)
51     Вызывает Registry.RegisterCompiledInStruct(Struct.Struct, Struct.Functions)
```

<a id="sym-728088"></a>

## __anonec3bd7070102

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 57 · function

```
__anonec3bd7070102()
```

Лямбда AST · строки 57–73

```
56 Захват лямбды — []
58 Ветка препроцессора — #if IS_MONOLITHIC
63   Вызывает RegisterRigVMStructs()
66 Вызывает FCoreUObjectDelegates::CompiledInUObjectsRegisteredDelegate.AddLambda([](FName ModuleName, ECompiledInUObjectsRegisteredStatus Status) { if (Status != ECompiledInUObjectsRegisteredStatus::Delayed) { RegisterRigVMStructs(); } })
```

<a id="sym-728089"></a>

## __anonec3bd7070102::__anonec3bd7070202

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 67 · function

```
__anonec3bd7070102::__anonec3bd7070202(FName ModuleName, ECompiledInUObjectsRegisteredStatus Status)
```

Лямбда AST · строки 67–72

```
66 Захват лямбды — []
68 Если (Status != ECompiledInUObjectsRegisteredStatus::Delayed)
70   Вызывает RegisterRigVMStructs()
```

<a id="sym-728090"></a>

## FRigVMRegistry_NoLock::FRigVMRegistry_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 76 · function

```
FRigVMRegistry_NoLock::FRigVMRegistry_NoLock(bool InIsGlobalRegistry)
```

AST · строки 76–87

```
77 Инициализирует — : FGCObject(EFlags::RegisterLater) , ThisHandle(this) , bIsGlobalRegistry(InIsGlobalRegistry) , bAvoidTypePropagation(false) , bEverRefreshedEngineTypes(false) , bEverRefreshedDispatchFactoriesAfterEngineInit(false)
86 Вызывает RegisterGCObject()
```

<a id="sym-728091"></a>

## FRigVMRegistry_NoLock::CreateLocalizedRegistry

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 89 · function

```
TSharedRef<FRigVMRegistry_NoLock> FRigVMRegistry_NoLock::CreateLocalizedRegistry()
```

AST · строки 89–94

```
91 Объявляет — TSharedRef<FRigVMRegistry_NoLock> LocalizedRegistry = MakeShareable(new FRigVMRegistry_NoLock(false));
92 Вызывает LocalizedRegistry->InitializeBaseTypes_NoLock()
93 Возвращает LocalizedRegistry
```

<a id="sym-728092"></a>

## FRigVMRegistry_NoLock::CloneLocalizedRegistry

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 96 · function

```
TSharedRef<FRigVMRegistry_NoLock> FRigVMRegistry_NoLock::CloneLocalizedRegistry(FRigVMRegistry_NoLock * InRegistry)
```

AST · строки 96–133

```
98 Объявляет — TSharedRef<FRigVMRegistry_NoLock> ClonedRegistry = MakeShareable(new FRigVMRegistry_NoLock(false));
99 Записывает в ClonedRegistry->Types значение InRegistry->Types
100 Записывает в ClonedRegistry->TypeToIndex значение InRegistry->TypeToIndex
102 Вызывает ClonedRegistry->Factories.Reserve(InRegistry->Factories.Num())
103 Вызывает ClonedRegistry->FactoryNameToFactory.Reserve(InRegistry->Factories.Num())
104 Вызывает ClonedRegistry->FactoryStructToFactory.Reserve(InRegistry->Factories.Num())
106 Перебор — for (const FRigVMDispatchFactory* Factory : InRegistry->Factories)
108   Объявляет — const FRigVMTemplate* Template = Factory->GetTemplate_NoLock(InRegistry->GetHandle_NoLock());
109   Объявляет — const TArray<FRigVMTemplateArgumentInfo> FlattenedArguments = Template->GetFlattenedArgumentInfos_NoLock(InRegistry->GetHandle_NoLock());
111   Объявляет — const FRigVMDispatchFactory* ClonedFactory = ClonedRegistry->RegisterFactory_NoLock(Factory->GetScriptStruct(), FlattenedArguments);
112   Объявляет — const FRigVMTemplate* ClonedTemplate = ClonedFactory->GetTemplate_NoLock(ClonedRegistry->GetHandle_NoLock());
113   Записывает в const_cast<FRigVMTemplate*>(ClonedTemplate)->Permutations значение Template->Permutations
116 Перебор — for (FRigVMFunction& Function : InRegistry->Functions)
118   Если (Function.Struct)
120     Вызывает ClonedRegistry->Register_NoLock(*Function.Name, Function.FunctionPtr, Function.Struct, Function.Arguments)
122   Иначе
122     Если (Function.Factory)
125       Операция — (void)ClonedRegistry->FindFunction_NoLock(*Function.Name)
129 Записывает в ClonedRegistry->AllowedClasses значение InRegistry->AllowedClasses
130 Записывает в ClonedRegistry->AllowedStructs значение InRegistry->AllowedStructs
132 Возвращает ClonedRegistry
```

<a id="sym-728093"></a>

## FRigVMRegistry_NoLock::~FRigVMRegistry_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 135 · function

```
FRigVMRegistry_NoLock::~FRigVMRegistry_NoLock()
```

AST · строки 135–142

```
139 Вызывает UnregisterGCObject()
141 Вызывает FRigVMRegistry_NoLock::Reset_NoLock()
```

<a id="sym-728094"></a>

## FRigVMRegistry_NoLock::AddReferencedObjects

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 144 · function

```
void FRigVMRegistry_NoLock::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 144–218

```
146 Объявляет — auto AddReferenceLambda = [&Collector](TObjectPtr<UObject>& Object) { // the Object needs to be checked for validity since it may be a user defined type (struct or enum) // which is about to get removed. if (Object) { #if !UE_BUILD_SHIPPING // in non shipping builds, immediately run IsValidLowLevelFast such that // we can catch invalid types earlier via a direct crash more often if (Object->IsValidLowLevelFast()) { // By design, hold strong references only to non-native types if (!Object->IsNative()) { Collector.AddReferencedObject(Object); } } #else // in shipping builds, try to be as safe as possible if(IsValid(Object)) { if(Object->GetClass()) { if(Object->IsValidLowLevelFast() && !Object->IsNative() && !Object->IsUnreachable()) { // make sure the object is part of the GUObjectArray and can be retrieved // so that GC doesn't crash after receiving the referenced object const int32 ObjectIndex = GUObjectArray.ObjectToIndex(Object); if(ObjectIndex != INDEX_NONE) { if(const FUObjectItem* Item = GUObjectArray.IndexToObject(ObjectIndex)) { if(Item->GetObject() == Object) { Collector.AddReferencedObject(Object); } } } } } } #endif } };
196 Перебор — for (FTypeInfo& Type : Types)
198   Вызывает AddReferenceLambda(Type.Type.CPPTypeObject)
201 Перебор — for (const FRigVMFunction& Function : Functions)
203   Если (Function.IsValid())
205     Объявляет — TObjectPtr<UObject> StructPtr(Function.Struct);
206     Вызывает AddReferenceLambda(StructPtr)
210 Перебор — for (const FRigVMDispatchFactory* Factory : Factories)
212   Если (Factory)
214     Объявляет — TObjectPtr<UObject> FactoryPtr(Factory->GetScriptStruct());
215     Вызывает AddReferenceLambda(FactoryPtr)
```

<a id="sym-728095"></a>

## FRigVMRegistry_NoLock::AddReferencedObjects::__anonec3bd7070302

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 147 · function

```
FRigVMRegistry_NoLock::AddReferencedObjects::__anonec3bd7070302(TObjectPtr<UObject>& Object)
```

Лямбда AST · строки 147–191

```
146 Захват лямбды — [&Collector]
150 Если (Object)
152   Ветка препроцессора — #if !UE_BUILD_SHIPPING
155     Если (Object->IsValidLowLevelFast())
158       Если (!Object->IsNative())
160         Вызывает Collector.AddReferencedObject(Object)
163     Ветка препроцессора — #else
165       Если (IsValid(Object))
167         Если (Object->GetClass())
169           Если (Object->IsValidLowLevelFast() && !Object->IsNative() && !Object->IsUnreachable())
175             Объявляет — const int32 ObjectIndex = GUObjectArray.ObjectToIndex(Object);
176             Если (ObjectIndex != INDEX_NONE)
178               Если (const FUObjectItem* Item = GUObjectArray.IndexToObject(ObjectIndex))
180                 Если (Item->GetObject() == Object)
182                   Вызывает Collector.AddReferencedObject(Object)
```

<a id="sym-728096"></a>

## FRigVMRegistry_NoLock::GetReferencerName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 220 · function

```
FString FRigVMRegistry_NoLock::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FRigVMRegistry". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает TEXT("FRigVMRegistry")
```

<a id="sym-728097"></a>

## FRigVMRegistry_NoLock::GetMathTypes

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 225 · function

```
const TArray<UScriptStruct * > & FRigVMRegistry_NoLock::GetMathTypes()
```

Границы Ctags · строки 225–242

```
228 Объявляет — static const TArray<UScriptStruct*> MathTypes = { TBaseStructure<FRotator>::Get(), TBaseStructure<FQuat>::Get(), TBaseStructure<FTransform>::Get(), TBaseStructure<FLinearColor>::Get(), TBaseStructure<FColor>::Get(), TBaseStructure<FPlane>::Get(), TBaseStructure<FVector>::Get(), TBaseStructure<FVector2D>::Get(), TBaseStructure<FVector4>::Get(), TBaseStructure<FBox2D>::Get() };
241 Возвращает MathTypes
```

<a id="sym-728098"></a>

## FRigVMRegistry_NoLock::GetHashForType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 244 · function

```
uint32 FRigVMRegistry_NoLock::GetHashForType_NoLock(TRigVMTypeIndex InTypeIndex) const
```

AST · строки 244–284

```
246 Если (!Types.IsValidIndex(InTypeIndex))
248   Возвращает UINT32_MAX
251 Объявляет — const FTypeInfo& TypeInfo = Types[InTypeIndex];
253 Если (TypeInfo.Hash != UINT32_MAX)
255   Возвращает TypeInfo.Hash
258 Объявляет — uint32 Hash;
259 Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(TypeInfo.Type.CPPTypeObject))
261   Записывает в Hash значение GetHashForScriptStruct_NoLock(ScriptStruct, false)
263 Иначе
263   Если (const UStruct* Struct = Cast<UStruct>(TypeInfo.Type.CPPTypeObject))
265     Записывает в Hash значение GetHashForStruct_NoLock(Struct)
267   Иначе
267     Если (const UEnum* Enum = Cast<UEnum>(TypeInfo.Type.CPPTypeObject))
269       Записывает в Hash значение GetHashForEnum_NoLock(Enum, false)
271     Иначе
273       Записывает в Hash значение GetTypeHash(TypeInfo.Type.CPPType.ToString())
277 Если (Cast<UUserDefinedStruct>(TypeInfo.Type.CPPTypeObject))
279   Возвращает Hash
282 Записывает в TypeInfo.Hash значение Hash
283 Возвращает Hash
```

<a id="sym-728099"></a>

## FRigVMRegistry_NoLock::GetHashForScriptStruct_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 286 · function

```
uint32 FRigVMRegistry_NoLock::GetHashForScriptStruct_NoLock(const UScriptStruct * InScriptStruct,bool bCheckTypeIndex) const
```

AST · строки 286–299

```
288 Если (bCheckTypeIndex)
290   Объявляет — const TRigVMTypeIndex TypeIndex = GetTypeIndex_NoLock(*InScriptStruct->GetStructCPPName(), (UObject*)InScriptStruct);
291   Если (TypeIndex != INDEX_NONE)
293     Возвращает GetHashForType_NoLock(TypeIndex)
297 Объявляет — const uint32 NameHash = GetTypeHash(InScriptStruct->GetStructCPPName());
298 Возвращает HashCombine(NameHash, GetHashForStruct_NoLock(InScriptStruct))
```

<a id="sym-728100"></a>

## FRigVMRegistry_NoLock::GetHashForStruct_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 301 · function

```
uint32 FRigVMRegistry_NoLock::GetHashForStruct_NoLock(const UStruct * InStruct) const
```

AST · строки 301–313

```
303 Объявляет — uint32 Hash = GetTypeHash(InStruct->GetPathName());
304 Цикл — for (TFieldIterator<FProperty> It(InStruct); It; ++It)
306   Объявляет — const FProperty* Property = *It;
307   Если (IsAllowedType_NoLock(Property))
309     Записывает в Hash значение HashCombine(Hash, GetHashForProperty_NoLock(Property))
312 Возвращает Hash
```

<a id="sym-728101"></a>

## FRigVMRegistry_NoLock::GetHashForEnum_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 315 · function

```
uint32 FRigVMRegistry_NoLock::GetHashForEnum_NoLock(const UEnum * InEnum,bool bCheckTypeIndex) const
```

AST · строки 315–333

```
317 Если (bCheckTypeIndex)
319   Объявляет — const TRigVMTypeIndex TypeIndex = GetTypeIndex_NoLock(*InEnum->CppType, (UObject*)InEnum);
320   Если (TypeIndex != INDEX_NONE)
322     Возвращает GetHashForType_NoLock(TypeIndex)
326 Объявляет — uint32 Hash = GetTypeHash(InEnum->GetName());
327 Цикл — for(int32 Index = 0; Index < InEnum->NumEnums(); Index++)
329   Записывает в Hash значение HashCombine(Hash, GetTypeHash(InEnum->GetValueByIndex(Index)))
330   Записывает в Hash значение HashCombine(Hash, GetTypeHash(InEnum->GetDisplayNameTextByIndex(Index).ToString()))
332 Возвращает Hash
```

<a id="sym-728102"></a>

## FRigVMRegistry_NoLock::GetHashForProperty_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 335 · function

```
uint32 FRigVMRegistry_NoLock::GetHashForProperty_NoLock(const FProperty * InProperty) const
```

AST · строки 335–364

```
337 Объявляет — uint32 Hash = GetTypeHash(InProperty->GetName());
339 Объявляет — const FString CPPType = RigVMTypeUtils::GetCPPTypeFromProperty(InProperty);
340 Записывает в Hash значение HashCombine(Hash, GetTypeHash(CPPType))
342 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty))
344   Записывает в InProperty значение ArrayProperty->Inner
347 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
349   Записывает в Hash значение HashCombine(Hash, GetHashForStruct_NoLock(StructProperty->Struct))
351 Иначе
351   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(InProperty))
353     Если (ByteProperty->Enum)
355       Записывает в Hash значение HashCombine(Hash, GetHashForEnum_NoLock(ByteProperty->Enum))
358   Иначе
358     Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InProperty))
360       Записывает в Hash значение HashCombine(Hash, GetHashForEnum_NoLock(EnumProperty->GetEnum()))
363 Возвращает Hash
```

<a id="sym-728103"></a>

## FRigVMRegistry_NoLock::RebuildRegistry_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 366 · function

```
void FRigVMRegistry_NoLock::RebuildRegistry_NoLock()
```

AST · строки 366–388

```
368 Вызывает Reset_NoLock()
370 Вызывает Types.Reset()
371 Вызывает TypeToIndex.Reset()
372 Вызывает Functions.Empty()
373 Вызывает Templates.Empty()
374 Вызывает DeprecatedTemplates.Empty()
375 Вызывает Factories.Reset()
376 Вызывает FactoryNameToFactory.Reset()
377 Вызывает FactoryStructToFactory.Reset()
378 Вызывает FunctionNameToIndex.Reset()
379 Вызывает StructNameToPredicates.Reset()
380 Вызывает TemplateNotationToIndex.Reset()
381 Вызывает DeprecatedTemplateNotationToIndex.Reset()
382 Вызывает TypesPerCategory.Reset()
383 Вызывает TemplatesPerCategory.Reset()
384 Вызывает SoftObjectPathToTypeIndex.Reset()
385 Вызывает AllowedClasses.Reset()
387 Вызывает InitializeBaseTypes_NoLock()
```

<a id="sym-728104"></a>

## FRigVMRegistry_NoLock::FTypeInfo::Serialize_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 390 · function

```
void FRigVMRegistry_NoLock::FTypeInfo::Serialize_NoLock(FArchive & Ar)
```

Границы Ctags · строки 390–402

```
392 Вызывает Type.Serialize_NoLock(Ar)
394 Если (Ar.IsLoading())
396   Записывает в BaseTypeIndex значение INDEX_NONE
397   Записывает в ArrayTypeIndex значение INDEX_NONE
398   Записывает в bIsArray значение false
399   Записывает в bIsExecute значение false
400   Записывает в Hash значение UINT32_MAX
```

<a id="sym-728105"></a>

## FRigVMRegistry_NoLock::GetHandle_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 404 · function

```
const FRigVMRegistryHandle & FRigVMRegistry_NoLock::GetHandle_NoLock() const
```

Границы Ctags · строки 404–407

```
406 Возвращает ThisHandle
```

<a id="sym-728106"></a>

## FRigVMRegistry_NoLock::GetHandle_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 409 · function

```
FRigVMRegistryHandle & FRigVMRegistry_NoLock::GetHandle_NoLock()
```

Границы Ctags · строки 409–412

```
411 Возвращает ThisHandle
```

<a id="sym-728107"></a>

## FRigVMRegistry_NoLock::InitializeBaseTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 414 · function

```
void FRigVMRegistry_NoLock::InitializeBaseTypes_NoLock()
```

AST · строки 414–565

```
416 Вызывает Types.Reserve(bIsGlobalRegistry ? 512 : 0)
417 Вызывает TypeToIndex.Reserve(bIsGlobalRegistry ? 512 : 0)
418 Вызывает TypesPerCategory.Reserve(19)
419 Вызывает TemplatesPerCategory.Reserve(19)
421 Вызывает TypesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_Execute, TArray<TRigVMTypeIndex>()).Reserve(bIsGlobalRegistry ? 8 : 0)
422 Вызывает TypesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, TArray<TRigVMTypeIndex>()).Reserve(bIsGlobalRegistry ? 256 : 0)
423 Вызывает TypesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue, TArray<TRigVMTypeIndex>()).Reserve(bIsGlobalRegistry ? 256 : 0)
424 Вызывает TypesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayArrayAnyValue, TArray<TRigVMTypeIndex>()).Reserve(bIsGlobalRegistry ? 256 : 0)
425 Вызывает TypesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_SingleSimpleValue, TArray<TRigVMTypeIndex>()).Reserve(8)
426 Вызывает TypesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArraySimpleValue, TArray<TRigVMTypeIndex>()).Reserve(8)
427 Вызывает TypesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayArraySimpleValue, TArray<TRigVMTypeIndex>()).Reserve(8)
428 Вызывает TypesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_SingleMathStructValue, TArray<TRigVMTypeIndex>()).Reserve(GetMathTypes().Num())
429 Вызывает TypesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayMathStructValue, TArray<TRigVMTypeIndex>()).Reserve(GetMathTypes().Num())
430 Вызывает TypesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayArrayMathStructValue, TArray<TRigVMTypeIndex>()).Reserve(GetMathTypes().Num())
431 Вызывает TypesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_SingleScriptStructValue, TArray<TRigVMTypeIndex>()).Reserve(bIsGlobalRegistry ? 128 : 0)
432 Вызывает TypesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayScriptStructValue, TArray<TRigVMTypeIndex>()).Reserve(bIsGlobalRegistry ? 128 : 0)
433 Вызывает TypesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayArrayScriptStructValue, TArray<TRigVMTypeIndex>()).Reserve(bIsGlobalRegistry ? 128 : 0)
434 Вызывает TypesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_SingleEnumValue, TArray<TRigVMTypeIndex>()).Reserve(bIsGlobalRegistry ? 128 : 0)
435 Вызывает TypesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayEnumValue, TArray<TRigVMTypeIndex>()).Reserve(bIsGlobalRegistry ? 128 : 0)
436 Вызывает TypesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayArrayEnumValue, TArray<TRigVMTypeIndex>()).Reserve(bIsGlobalRegistry ? 128 : 0)
437 Вызывает TypesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_SingleObjectValue, TArray<TRigVMTypeIndex>()).Reserve(bIsGlobalRegistry ? 128 : 0)
438 Вызывает TypesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayObjectValue, TArray<TRigVMTypeIndex>()).Reserve(bIsGlobalRegistry ? 128 : 0)
439 Вызывает TypesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayArrayObjectValue, TArray<TRigVMTypeIndex>()).Reserve(bIsGlobalRegistry ? 128 : 0)
441 Вызывает TemplatesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_Execute, TArray<int32>()).Reserve(bIsGlobalRegistry ? 8 : 0)
442 Вызывает TemplatesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, TArray<int32>()).Reserve(bIsGlobalRegistry ? 64 : 0)
443 Вызывает TemplatesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue, TArray<int32>()).Reserve(bIsGlobalRegistry ? 64 : 0)
444 Вызывает TemplatesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayArrayAnyValue, TArray<int32>()).Reserve(bIsGlobalRegistry ? 64 : 0)
445 Вызывает TemplatesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_SingleSimpleValue, TArray<int32>()).Reserve(bIsGlobalRegistry ? 64 : 0)
446 Вызывает TemplatesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArraySimpleValue, TArray<int32>()).Reserve(bIsGlobalRegistry ? 64 : 0)
447 Вызывает TemplatesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayArraySimpleValue, TArray<int32>()).Reserve(bIsGlobalRegistry ? 64 : 0)
448 Вызывает TemplatesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_SingleMathStructValue, TArray<int32>()).Reserve(bIsGlobalRegistry ? 64 : 0)
449 Вызывает TemplatesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayMathStructValue, TArray<int32>()).Reserve(bIsGlobalRegistry ? 64 : 0)
450 Вызывает TemplatesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayArrayMathStructValue, TArray<int32>()).Reserve(bIsGlobalRegistry ? 64 : 0)
451 Вызывает TemplatesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_SingleScriptStructValue, TArray<int32>()).Reserve(bIsGlobalRegistry ? 64 : 0)
452 Вызывает TemplatesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayScriptStructValue, TArray<int32>()).Reserve(bIsGlobalRegistry ? 64 : 0)
453 Вызывает TemplatesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayArrayScriptStructValue, TArray<int32>()).Reserve(bIsGlobalRegistry ? 64 : 0)
454 Вызывает TemplatesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_SingleEnumValue, TArray<int32>()).Reserve(bIsGlobalRegistry ? 64 : 0)
455 Вызывает TemplatesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayEnumValue, TArray<int32>()).Reserve(bIsGlobalRegistry ? 64 : 0)
456 Вызывает TemplatesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayArrayEnumValue, TArray<int32>()).Reserve(bIsGlobalRegistry ? 64 : 0)
457 Вызывает TemplatesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_SingleObjectValue, TArray<int32>()).Reserve(bIsGlobalRegistry ? 64 : 0)
458 Вызывает TemplatesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayObjectValue, TArray<int32>()).Reserve(bIsGlobalRegistry ? 64 : 0)
459 Вызывает TemplatesPerCategory.Add(FRigVMTemplateArgument::ETypeCategory_ArrayArrayObjectValue, TArray<int32>()).Reserve(bIsGlobalRegistry ? 64 : 0)
463 Объявляет — TRigVMTypeIndex LocalExecuteIndex, LocalExecuteArrayIndex, LocalBoolIndex, LocalFloatIndex, LocalDoubleIndex, LocalInt32Index, LocalUInt32Index, LocalUInt8Index, LocalFNameIndex, LocalFStringIndex, LocalWildCardIndex, LocalBoolArrayIndex, LocalFloatArrayIndex, LocalDoubleArrayIndex, LocalInt32ArrayIndex, LocalUInt32ArrayIndex, LocalUInt8ArrayIndex, LocalFNameArrayIndex, LocalFStringArrayIndex, LocalWildCardArrayIndex;
467 Объявляет — const TGuardValue<bool> EnableAllArrayDimensions(bIsGlobalRegistry, true);
468 Записывает в LocalExecuteIndex значение FindOrAddType_NoLock(FRigVMTemplateArgumentType(FRigVMExecuteContext::StaticStruct()), false)
469 Записывает в LocalExecuteArrayIndex значение FindOrAddType_NoLock(FRigVMTemplateArgumentType(FRigVMExecuteContext::StaticStruct()).ConvertToArray(), false)
470 Записывает в LocalBoolIndex значение FindOrAddType_NoLock(FRigVMTemplateArgumentType(RigVMTypeUtils::BoolTypeName, nullptr), false)
471 Записывает в LocalFloatIndex значение FindOrAddType_NoLock(FRigVMTemplateArgumentType(RigVMTypeUtils::FloatTypeName, nullptr), false)
472 Записывает в LocalDoubleIndex значение FindOrAddType_NoLock(FRigVMTemplateArgumentType(RigVMTypeUtils::DoubleTypeName, nullptr), false)
473 Записывает в LocalInt32Index значение FindOrAddType_NoLock(FRigVMTemplateArgumentType(RigVMTypeUtils::Int32TypeName, nullptr), false)
474 Записывает в LocalUInt32Index значение FindOrAddType_NoLock(FRigVMTemplateArgumentType(RigVMTypeUtils::UInt32TypeName, nullptr), false)
475 Записывает в LocalUInt8Index значение FindOrAddType_NoLock(FRigVMTemplateArgumentType(RigVMTypeUtils::UInt8TypeName, nullptr), false)
476 Записывает в LocalFNameIndex значение FindOrAddType_NoLock(FRigVMTemplateArgumentType(RigVMTypeUtils::FNameTypeName, nullptr), false)
477 Записывает в LocalFStringIndex значение FindOrAddType_NoLock(FRigVMTemplateArgumentType(RigVMTypeUtils::FStringTypeName, nullptr), false)
478 Записывает в LocalWildCardIndex значение FindOrAddType_NoLock(FRigVMTemplateArgumentType(RigVMTypeUtils::GetWildCardCPPTypeName(), RigVMTypeUtils::GetWildCardCPPTypeObject()), false)
479 Записывает в LocalBoolArrayIndex значение FindOrAddType_NoLock(FRigVMTemplateArgumentType(RigVMTypeUtils::BoolArrayTypeName, nullptr), false)
480 Записывает в LocalFloatArrayIndex значение FindOrAddType_NoLock(FRigVMTemplateArgumentType(RigVMTypeUtils::FloatArrayTypeName, nullptr), false)
481 Записывает в LocalDoubleArrayIndex значение FindOrAddType_NoLock(FRigVMTemplateArgumentType(RigVMTypeUtils::DoubleArrayTypeName, nullptr), false)
482 Записывает в LocalInt32ArrayIndex значение FindOrAddType_NoLock(FRigVMTemplateArgumentType(RigVMTypeUtils::Int32ArrayTypeName, nullptr), false)
483 Записывает в LocalUInt32ArrayIndex значение FindOrAddType_NoLock(FRigVMTemplateArgumentType(RigVMTypeUtils::UInt32ArrayTypeName, nullptr), false)
484 Записывает в LocalUInt8ArrayIndex значение FindOrAddType_NoLock(FRigVMTemplateArgumentType(RigVMTypeUtils::UInt8ArrayTypeName, nullptr), false)
485 Записывает в LocalFNameArrayIndex значение FindOrAddType_NoLock(FRigVMTemplateArgumentType(RigVMTypeUtils::FNameArrayTypeName, nullptr), false)
486 Записывает в LocalFStringArrayIndex значение FindOrAddType_NoLock(FRigVMTemplateArgumentType(RigVMTypeUtils::FStringArrayTypeName, nullptr), false)
487 Записывает в LocalWildCardArrayIndex значение FindOrAddType_NoLock(FRigVMTemplateArgumentType(RigVMTypeUtils::GetWildCardArrayCPPTypeName(), RigVMTypeUtils::GetWildCardCPPTypeObject()), false)
490 Если (bIsGlobalRegistry)
492   Записывает в RigVMTypeUtils::TypeIndex::Execute значение LocalExecuteIndex
493   Записывает в RigVMTypeUtils::TypeIndex::ExecuteArray значение LocalExecuteArrayIndex
494   Записывает в RigVMTypeUtils::TypeIndex::Bool значение LocalBoolIndex
495   Записывает в RigVMTypeUtils::TypeIndex::Float значение LocalFloatIndex
496   Записывает в RigVMTypeUtils::TypeIndex::Double значение LocalDoubleIndex
497   Записывает в RigVMTypeUtils::TypeIndex::Int32 значение LocalInt32Index
498   Записывает в RigVMTypeUtils::TypeIndex::UInt32 значение LocalUInt32Index
499   Записывает в RigVMTypeUtils::TypeIndex::UInt8 значение LocalUInt8Index
500   Записывает в RigVMTypeUtils::TypeIndex::FName значение LocalFNameIndex
501   Записывает в RigVMTypeUtils::TypeIndex::FString значение LocalFStringIndex
502   Записывает в RigVMTypeUtils::TypeIndex::WildCard значение LocalWildCardIndex
503   Записывает в RigVMTypeUtils::TypeIndex::BoolArray значение LocalBoolArrayIndex
504   Записывает в RigVMTypeUtils::TypeIndex::FloatArray значение LocalFloatArrayIndex
505   Записывает в RigVMTypeUtils::TypeIndex::DoubleArray значение LocalDoubleArrayIndex
506   Записывает в RigVMTypeUtils::TypeIndex::Int32Array значение LocalInt32ArrayIndex
507   Записывает в RigVMTypeUtils::TypeIndex::UInt32Array значение LocalUInt32ArrayIndex
508   Записывает в RigVMTypeUtils::TypeIndex::UInt8Array значение LocalUInt8ArrayIndex
509   Записывает в RigVMTypeUtils::TypeIndex::FNameArray значение LocalFNameArrayIndex
510   Записывает в RigVMTypeUtils::TypeIndex::FStringArray значение LocalFStringArrayIndex
511   Записывает в RigVMTypeUtils::TypeIndex::WildCardArray значение LocalWildCardArrayIndex
514   Перебор — for(UScriptStruct* MathType : GetMathTypes())
516     Вызывает FindOrAddType_NoLock(FRigVMTemplateArgumentType(MathType), false)
520   Вызывает FCoreDelegates::OnExit.AddLambda([&]() { Reset_NoLock(); if (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>(TEXT("AssetRegistry"))) { if (AssetRegistryModule->TryGet()) { AssetRegistryModule->Get().OnAssetRemoved().RemoveAll(this); AssetRegistryModule->Get().OnAssetRenamed().RemoveAll(this); } } IPluginManager::Get().OnNewPluginMounted().RemoveAll(this); IPluginManager::Get().OnPluginUnmounted().RemoveAll(this); FModuleManager::Get().OnModulesUnloaded().RemoveAll(this); UE::Anim::AttributeTypes::GetOnAttributeTypesChanged().RemoveAll(this); FCoreDelegates::CleanupUnloadingObjects.RemoveAll(this); })
542 Иначе
544   Вызывает check(RigVMTypeUtils::TypeIndex::Execute == LocalExecuteIndex)
545   Вызывает check(RigVMTypeUtils::TypeIndex::ExecuteArray == LocalExecuteArrayIndex)
546   Вызывает check(RigVMTypeUtils::TypeIndex::Bool == LocalBoolIndex)
547   Вызывает check(RigVMTypeUtils::TypeIndex::Float == LocalFloatIndex)
548   Вызывает check(RigVMTypeUtils::TypeIndex::Double == LocalDoubleIndex)
549   Вызывает check(RigVMTypeUtils::TypeIndex::Int32 == LocalInt32Index)
550   Вызывает check(RigVMTypeUtils::TypeIndex::UInt32 == LocalUInt32Index)
551   Вызывает check(RigVMTypeUtils::TypeIndex::UInt8 == LocalUInt8Index)
552   Вызывает check(RigVMTypeUtils::TypeIndex::FName == LocalFNameIndex)
553   Вызывает check(RigVMTypeUtils::TypeIndex::FString == LocalFStringIndex)
554   Вызывает check(RigVMTypeUtils::TypeIndex::WildCard == LocalWildCardIndex)
555   Вызывает check(RigVMTypeUtils::TypeIndex::BoolArray == LocalBoolArrayIndex)
556   Вызывает check(RigVMTypeUtils::TypeIndex::FloatArray == LocalFloatArrayIndex)
557   Вызывает check(RigVMTypeUtils::TypeIndex::DoubleArray == LocalDoubleArrayIndex)
558   Вызывает check(RigVMTypeUtils::TypeIndex::Int32Array == LocalInt32ArrayIndex)
559   Вызывает check(RigVMTypeUtils::TypeIndex::UInt32Array == LocalUInt32ArrayIndex)
560   Вызывает check(RigVMTypeUtils::TypeIndex::UInt8Array == LocalUInt8ArrayIndex)
561   Вызывает check(RigVMTypeUtils::TypeIndex::FNameArray == LocalFNameArrayIndex)
562   Вызывает check(RigVMTypeUtils::TypeIndex::FStringArray == LocalFStringArrayIndex)
563   Вызывает check(RigVMTypeUtils::TypeIndex::WildCardArray == LocalWildCardArrayIndex)
```

<a id="sym-728108"></a>

## FRigVMRegistry_NoLock::InitializeBaseTypes_NoLock::__anonec3bd7070402

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 521 · function

```
FRigVMRegistry_NoLock::InitializeBaseTypes_NoLock::__anonec3bd7070402()
```

Лямбда AST · строки 521–540

```
520 Захват лямбды — [&]
522 Вызывает Reset_NoLock()
524 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>(TEXT("AssetRegistry")))
526   Если (AssetRegistryModule->TryGet())
528     Вызывает AssetRegistryModule->Get().OnAssetRemoved().RemoveAll(this)
529     Вызывает AssetRegistryModule->Get().OnAssetRenamed().RemoveAll(this)
533 Вызывает IPluginManager::Get().OnNewPluginMounted().RemoveAll(this)
534 Вызывает IPluginManager::Get().OnPluginUnmounted().RemoveAll(this)
535 Вызывает FModuleManager::Get().OnModulesUnloaded().RemoveAll(this)
537 Вызывает UE::Anim::AttributeTypes::GetOnAttributeTypesChanged().RemoveAll(this)
539 Вызывает FCoreDelegates::CleanupUnloadingObjects.RemoveAll(this)
```

<a id="sym-728109"></a>

## FRigVMRegistry_NoLock::Serialize_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 567 · function

```
void FRigVMRegistry_NoLock::Serialize_NoLock(FArchive & Ar,const UObject * Owner)
```

AST · строки 567–737

```
569 Вызывает check(!bIsGlobalRegistry)
571 Если (Ar.IsLoading())
573   Вызывает RebuildRegistry_NoLock()
574   Операция — Ar << AllowedClasses
578   Объявляет — int32 NumTypes = 0;
579   Операция — Ar << NumTypes
580   Вызывает Types.Reserve(NumTypes * 3)
582   Цикл — for(int32 TypeIndex = 0; TypeIndex < NumTypes; TypeIndex++)
584     Объявляет — FTypeInfo TypeInfo;
585     Вызывает TypeInfo.Serialize_NoLock(Ar)
586     Операция — (void)FindOrAddType_NoLock(TypeInfo.Type, true /* force loading of the type */)
592   Объявляет — int32 NumFactories = 0;
593   Операция — Ar << NumFactories
595   Цикл — for(int32 FactoryIndex = 0; FactoryIndex < NumFactories; FactoryIndex++)
597     Объявляет — UScriptStruct* FactoryScriptStruct = nullptr;
598     Операция — Ar << FactoryScriptStruct
600     Объявляет — int32 NumFlattenedArguments = 0;
601     Операция — Ar << NumFlattenedArguments
603     Объявляет — TArray<FRigVMTemplateArgumentInfo> FlattenedArguments;
604     Вызывает FlattenedArguments.Reserve(NumFlattenedArguments)
606     Цикл — for(int32 ArgumentIndex = 0; ArgumentIndex < NumFlattenedArguments; ArgumentIndex++)
608       Объявляет — FName ArgumentName(NAME_None);
609       Операция — Ar << ArgumentName
611       Объявляет — int32 Direction = 0;
612       Операция — Ar << Direction
614       Объявляет — int32 NumTypes = 0;
615       Операция — Ar << NumTypes
617       Объявляет — TArray<TRigVMTypeIndex> TypeIndices;
618       Вызывает TypeIndices.Reserve(NumTypes)
620       Цикл — for(int32 TypeIndex = 0; TypeIndex < NumTypes; TypeIndex++)
622         Объявляет — FName CPPType(NAME_None);
623         Операция — Ar << CPPType
625         Объявляет — UObject* CPPTypeObject = nullptr;
626         Операция — Ar << CPPTypeObject
628         Вызывает TypeIndices.Add(FindOrAddType_NoLock({CPPType, CPPTypeObject}))
631       Если (TypeIndices.Num() == 1)
633         Вызывает FlattenedArguments.Emplace(ArgumentName, static_cast<ERigVMPinDirection>(Direction), TypeIndices[0])
635       Иначе
637         Вызывает FlattenedArguments.Emplace(ArgumentName, static_cast<ERigVMPinDirection>(Direction), TypeIndices)
641     Если (const FRigVMDispatchFactory* Factory = RegisterFactory_NoLock(FactoryScriptStruct, FlattenedArguments))
644       Вызывает Factory->GetTemplate_NoLock(ThisHandle)
646     Иначе
648       Вызывает UE_LOGF(LogRigVM, Error, "Failed to register dispatch factory struct '%ls' when loading '%ls'", *FactoryScriptStruct->GetName(), *Ar.GetArchiveState().GetArchiveName())
655   Объявляет — int32 NumFunctions = 0;
656   Операция — Ar << NumFunctions
657   Цикл — for(int32 FunctionIndex = 0; FunctionIndex < NumFunctions; FunctionIndex++)
659     Объявляет — FRigVMFunction Function;
660     Вызывает Function.Serialize_NoLock(Ar, ThisHandle, Owner)
662     Если (Function.Struct)
664       Вызывает Register_NoLock(*Function.Name, Function.FunctionPtr, Function.Struct, Function.Arguments)
666     Иначе
666       Если (Function.Factory)
669         Операция — (void)FindFunction_NoLock(*Function.Name)
674 Иначе
674   Если (Ar.IsSaving() || Ar.IsCountingMemory() || Ar.IsObjectReferenceCollector())
676     Операция — Ar << AllowedClasses
680     Объявляет — int32 NumTypes = Types.Num();
681     Операция — Ar << NumTypes
682     Перебор — for(FTypeInfo& TypeInfo : Types)
684       Вызывает TypeInfo.Serialize_NoLock(Ar)
690     Объявляет — int32 NumFactories = Factories.Num();
691     Операция — Ar << NumFactories
692     Перебор — for(FRigVMDispatchFactory* Factory : Factories)
694       Объявляет — UScriptStruct* FactoryScriptStruct = Factory->GetScriptStruct();
695       Операция — Ar << FactoryScriptStruct
698       Объявляет — TArray<FRigVMTemplateArgumentInfo> FlattenedArguments = Factory->GetTemplate_NoLock(ThisHandle)->GetFlattenedArgumentInfos_NoLock(ThisHandle);
700       Объявляет — int32 NumFlattenedArguments = FlattenedArguments.Num();
701       Операция — Ar << NumFlattenedArguments
703       Цикл — for(int32 ArgumentIndex = 0; ArgumentIndex < NumFlattenedArguments; ArgumentIndex++)
705         Объявляет — FRigVMTemplateArgumentInfo& ArgumentInfo = FlattenedArguments[ArgumentIndex];
706         Объявляет — FRigVMTemplateArgument Argument = ArgumentInfo.GetArgument_NoLock(ThisHandle);
707         Вызывает check(!Argument.bUseCategories)
709         Операция — Ar << Argument.Name
711         Объявляет — int32 Direction = static_cast<int32>(Argument.Direction);
712         Операция — Ar << Direction
714         Объявляет — int32 NumTypes = Argument.TypeIndices.Num();
715         Операция — Ar << NumTypes
717         Цикл — for(int32 TypeIndex = 0; TypeIndex < NumTypes; TypeIndex++)
719           Объявляет — FRigVMTemplateArgumentType Type = GetType_NoLock(Argument.TypeIndices[TypeIndex]);
720           Операция — Ar << Type.CPPType
721           Операция — Ar << Type.CPPTypeObject
729     Объявляет — int32 NumFunctions = Functions.Num();
730     Операция — Ar << NumFunctions
731     Перебор — for(FRigVMFunction& Function : Functions)
733       Вызывает Function.Serialize_NoLock(Ar, ThisHandle, Owner)
```

<a id="sym-728110"></a>

## FRigVMRegistry_NoLock::RefreshEngineTypesIfRequired_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 739 · function

```
void FRigVMRegistry_NoLock::RefreshEngineTypesIfRequired_NoLock()
```

AST · строки 739–747

```
741 Если (bEverRefreshedEngineTypes)
743   Завершает вызов без значения
746 Вызывает RefreshEngineTypes_NoLock()
```

<a id="sym-728111"></a>

## FRigVMRegistry_NoLock::RefreshEngineTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 749 · function

```
void FRigVMRegistry_NoLock::RefreshEngineTypes_NoLock()
```

AST · строки 749–851

```
751 Ветка препроцессора — #if !WITH_EDITOR
754   Если (CVarRigVMEnableLocalizedRegistry.GetValueOnAnyThread() == true)
756     Завершает вызов без значения
760 Если (!bIsGlobalRegistry)
762   Завершает вызов без значения
765 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRigVMRegistry::RefreshEngineTypes)
767 Объявляет — TGuardValue<bool> AvoidTypePropagationGuard(bAvoidTypePropagation, true);
769 Объявляет — const int32 NumTypesBefore = Types.Num();
773 Объявляет — TArray<UScriptStruct*> DispatchFactoriesToRegister;
774 Вызывает DispatchFactoriesToRegister.Reserve(32)
776 Цикл — for (TObjectIterator<UScriptStruct> ScriptStructIt; ScriptStructIt; ++ScriptStructIt)
778   Объявляет — UScriptStruct* ScriptStruct = *ScriptStructIt;
781   Если (ScriptStruct->IsA<UUserDefinedStruct>() || ScriptStruct->IsChildOf(FRigVMExecutePin::StaticStruct()))
784     Если (IsAllowedType_NoLock(ScriptStruct))
786       Вызывает FindOrAddType_NoLock(FRigVMTemplateArgumentType(ScriptStruct), false)
789   Иначе
789     Если (ScriptStruct != FRigVMDispatchFactory::StaticStruct() && ScriptStruct->IsChildOf(FRigVMDispatchFactory::StaticStruct()))
792       Вызывает DispatchFactoriesToRegister.Add(ScriptStruct)
794     Иначе
794       Если (AllowedStructs.Contains(ScriptStruct))
796         Вызывает FindOrAddType_NoLock(FRigVMTemplateArgumentType(ScriptStruct))
800 Цикл — for (TObjectIterator<UEnum> EnumIt; EnumIt; ++EnumIt)
802   Объявляет — UEnum* Enum = *EnumIt;
803   Если (IsAllowedType_NoLock(Enum))
805     Объявляет — const FString CPPType = Enum->CppType.IsEmpty() ? Enum->GetName() : Enum->CppType;
806     Вызывает FindOrAddType_NoLock(FRigVMTemplateArgumentType(*CPPType, Enum), false)
810 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
812   Объявляет — UClass* Class = *ClassIt;
813   Если (IsAllowedType_NoLock(Class))
816     Вызывает FindOrAddType_NoLock(FRigVMTemplateArgumentType(Class, RigVMTypeUtils::EClassArgType::AsClass), false)
817     Вызывает FindOrAddType_NoLock(FRigVMTemplateArgumentType(Class, RigVMTypeUtils::EClassArgType::AsObject), false)
822 Перебор — for (UScriptStruct* DispatchFactoryStruct: DispatchFactoriesToRegister)
824   Вызывает RegisterFactory_NoLock(DispatchFactoryStruct)
827 Объявляет — const int32 NumTypesNow = Types.Num();
828 Если (NumTypesBefore != NumTypesNow)
831   Объявляет — TArray<bool> TemplateProcessed;
832   Вызывает TemplateProcessed.AddZeroed(Templates.Num())
833   Перебор — for(const TPair<FRigVMTemplateArgument::ETypeCategory, TArray<int32>>& Pair : TemplatesPerCategory)
835     Перебор — for(const int32 TemplateIndex : Pair.Value)
837       Если (!TemplateProcessed[TemplateIndex])
839         Объявляет — FRigVMTemplate& Template = Templates[TemplateIndex];
840         Операция — (void)Template.UpdateAllArgumentTypesSlow(ThisHandle)
841         Записывает в TemplateProcessed[TemplateIndex] значение true
848 Операция — (void)RefreshFunctionsAndDispatches_NoLock()
850 Записывает в bEverRefreshedEngineTypes значение true
```

<a id="sym-728112"></a>

## FRigVMRegistry_NoLock::RefreshFunctionsAndDispatches_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 853 · function

```
bool FRigVMRegistry_NoLock::RefreshFunctionsAndDispatches_NoLock()
```

AST · строки 853–878

```
855 Если (!CVarRigVMUpdateDispatchFactoriesGreedily->GetBool())
857   Возвращает false
862 Объявляет — bool bRegistryChanged = false;
866 Перебор — for(const FRigVMDispatchFactory* Factory : Factories)
871   Если (Factory->CachedTemplate == nullptr)
873     Операция — (void)Factory->GetTemplate_NoLock(ThisHandle)
874     Записывает в bRegistryChanged значение true
877 Возвращает bRegistryChanged
```

<a id="sym-728113"></a>

## FRigVMRegistry_NoLock::OnCleanupUnloadingObjects_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 880 · function

```
bool FRigVMRegistry_NoLock::OnCleanupUnloadingObjects_NoLock(const TArrayView<UObject * > InObjects)
```

AST · строки 880–896

```
882 Объявляет — bool bRemoved = false;
883 Перебор — for (UObject* Obj : InObjects)
885   Объявляет — const UObject* ObjectOuter = Obj ? Obj->GetOuter() : nullptr;
886   Если (ObjectOuter && (ObjectOuter->GetClass() == UPackage::StaticClass()))
888     Если (RemoveType_NoLock(FSoftObjectPath(Obj)))
890       Записывает в bRemoved значение true
895 Возвращает bRemoved
```

<a id="sym-728114"></a>

## FRigVMRegistry_NoLock::OnAssetRenamed_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 898 · function

```
void FRigVMRegistry_NoLock::OnAssetRenamed_NoLock(const FAssetData & InAssetData,const FString & InOldObjectPath)
```

AST · строки 898–908

```
900 Объявляет — const FSoftObjectPath OldPath(InOldObjectPath);
902 Если (const TRigVMTypeIndexTriple* TypeIndicesPtr = SoftObjectPathToTypeIndex.Find(OldPath))
904   Объявляет — const TRigVMTypeIndexTriple TypeIndices = *TypeIndicesPtr;
905   Вызывает SoftObjectPathToTypeIndex.Remove(OldPath)
906   Записывает в SoftObjectPathToTypeIndex.Add(InAssetData.ToSoftObjectPath()) значение TypeIndices
```

<a id="sym-728115"></a>

## FRigVMRegistry_NoLock::OnAssetRemoved_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 910 · function

```
bool FRigVMRegistry_NoLock::OnAssetRemoved_NoLock(const FAssetData & InAssetData)
```

AST · строки 910–913

```
912 Возвращает RemoveType_NoLock(InAssetData.ToSoftObjectPath())
```

<a id="sym-728116"></a>

## FRigVMRegistry_NoLock::OnPluginLoaded_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 915 · function

```
bool FRigVMRegistry_NoLock::OnPluginLoaded_NoLock(IPlugin & InPlugin)
```

AST · строки 915–923

```
918 Если (!bEverRefreshedDispatchFactoriesAfterEngineInit)
920   Возвращает false
922 Возвращает RefreshFunctionsAndDispatches_NoLock()
```

<a id="sym-728117"></a>

## FRigVMRegistry_NoLock::GetPluginModulePrefixes

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 925 · function

```
TArray<FString> FRigVMRegistry_NoLock::GetPluginModulePrefixes(const IPlugin & InPlugin)
```

Возвращает результат RigVMTypeUtils::GetPluginModulePrefixes с аргументами InPlugin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 925–928

```
927 Возвращает RigVMTypeUtils::GetPluginModulePrefixes(InPlugin)
```

<a id="sym-728118"></a>

## FRigVMRegistry_NoLock::IsWithinPlugin

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 930 · function

```
bool FRigVMRegistry_NoLock::IsWithinPlugin(const IPlugin & InPlugin,const UObject * InObject)
```

AST · строки 930–933

```
932 Возвращает IsWithinPlugin(GetPluginModulePrefixes(InPlugin), InObject)
```

<a id="sym-728119"></a>

## FRigVMRegistry_NoLock::IsWithinPlugin

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 935 · function

```
bool FRigVMRegistry_NoLock::IsWithinPlugin(const TArray<FString> & InModulePrefixes,const UObject * InObject)
```

AST · строки 935–954

```
937 Если (InObject == nullptr || !IsValid(InObject) || InModulePrefixes.IsEmpty())
939   Возвращает false
942 Объявляет — FNameBuilder PackagePathStr;
943 Вызывает FSoftObjectPath(InObject).AppendString(PackagePathStr)
944 Объявляет — const FStringView PackagePath = PackagePathStr.ToView();
945 Перебор — for (const FString& Prefix : InModulePrefixes)
947   Если (PackagePath.StartsWith(Prefix))
949     Возвращает true
953 Возвращает false
```

<a id="sym-728120"></a>

## FRigVMRegistry_NoLock::OnPluginUnloaded_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 956 · function

```
bool FRigVMRegistry_NoLock::OnPluginUnloaded_NoLock(IPlugin & InPlugin)
```

AST · строки 956–960

```
958 Объявляет — const TArray<FString> ModulePrefixes = GetPluginModulePrefixes(InPlugin);
959 Возвращает OnModulesUnloadedInternal(ModulePrefixes)
```

<a id="sym-728121"></a>

## FRigVMRegistry_NoLock::OnModulesUnloaded_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 962 · function

```
bool FRigVMRegistry_NoLock::OnModulesUnloaded_NoLock(TConstArrayView<FName> ModuleNames)
```

AST · строки 962–973

```
964 Объявляет — TArray<FString> ModulePrefixes;
966 Перебор — for (FName ModuleName : ModuleNames)
968   Объявляет — static constexpr TCHAR Format[] = TEXT("/Script/%s.");
969   Вызывает ModulePrefixes.Add(FString::Printf(Format, *ModuleName.ToString()))
972 Возвращает OnModulesUnloadedInternal(ModulePrefixes)
```

<a id="sym-728122"></a>

## FNoFalseSharingBoolSet::CalcNumBuckets

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 978 · function

```
int32 FNoFalseSharingBoolSet::CalcNumBuckets(int32 TotalNumberOfElements)
```

Возвращает результат FMath::DivideAndRoundUp с аргументами TotalNumberOfElements, NumBitsPerBucket. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 978–981

```
980 Возвращает FMath::DivideAndRoundUp(TotalNumberOfElements, NumBitsPerBucket)
```

<a id="sym-728123"></a>

## FNoFalseSharingBoolSet::CalcNumBitsInTheBucket

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 982 · function

```
int32 FNoFalseSharingBoolSet::CalcNumBitsInTheBucket(int32 BucketIdx,int32 TotalNumberOfElements)
```

Возвращает результат FMath::Min с аргументами NumBitsPerBucket, TotalNumberOfElements - BucketIdx * NumBitsPerBucket. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 982–985

```
984 Возвращает FMath::Min(NumBitsPerBucket, TotalNumberOfElements - BucketIdx * NumBitsPerBucket)
```

<a id="sym-728124"></a>

## FRigVMRegistry_NoLock::OnModulesUnloadedInternal

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 991 · function

```
bool FRigVMRegistry_NoLock::OnModulesUnloadedInternal(const TArray<FString> & ModulePrefixes)
```

AST · строки 991–1138

```
993 Если (ModulePrefixes.IsEmpty())
995   Возвращает false
998 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRigVMRegistry_NoLock::OnModulesUnloadedInternal)
1000 Объявляет — bool bRegistryChanged = false;
1001 Объявляет — FCriticalSection ParallelForDataLock;
1004 Объявляет — TArray<UScriptStruct*> FactoriesToRemove;
1005 Цикл — for (int32 Index = 0; Index < Factories.Num(); Index++)
1007   Если (!IsWithinPlugin(ModulePrefixes, Factories[Index]->GetScriptStruct()))
1009     Переходит к следующей итерации — continue;
1011   Вызывает FactoriesToRemove.AddUnique(Factories[Index]->GetScriptStruct())
1013 Перебор — for (UScriptStruct* FactoryToRemove : FactoriesToRemove)
1015   Если (RemoveFactory_NoLock(FactoryToRemove))
1017     Записывает в bRegistryChanged значение true
1022 Цикл — for (int32 Index = 0; Index < Templates.Num(); Index++)
1024   Если (Templates[Index].UsesDispatch())
1026     Переходит к следующей итерации — continue;
1029   Объявляет — bool bHasFunctionOutsideOfPlugin = false;
1030   Цикл — for (int32 FunctionIndex = 0; FunctionIndex < Templates[Index].NumPermutations_NoLock(ThisHandle); FunctionIndex++)
1032     Объявляет — const FRigVMFunction* Function = Templates[Index].GetPermutation_NoLock(FunctionIndex, ThisHandle);
1033     Если (Function == nullptr)
1035       Переходит к следующей итерации — continue;
1038     Вызывает check(Function->Struct)
1039     Вызывает check(Function->Factory == nullptr)
1041     Если (!IsWithinPlugin(ModulePrefixes, Function->Struct))
1043       Записывает в bHasFunctionOutsideOfPlugin значение true
1047   Если (bHasFunctionOutsideOfPlugin)
1049     Переходит к следующей итерации — continue;
1052   Если (RemoveTemplate_NoLock(Index))
1054     Записывает в bRegistryChanged значение true
1060 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRigVMRegistry_NoLock::OnModulesUnloadedInternal::Functions)
1062 Объявляет — TArray<FNoFalseSharingBoolSet> FunctionIndicesToRemove;
1063 Объявляет — const int32 TotalNumberOfElements = Functions.Num();
1064 Объявляет — const int32 NumBuckets = FNoFalseSharingBoolSet::CalcNumBuckets(TotalNumberOfElements);
1065 Вызывает FunctionIndicesToRemove.SetNum(NumBuckets)
1066 Вызывает ParallelFor(NumBuckets, [this, &ModulePrefixes, &FunctionIndicesToRemove, TotalNumberOfElements](int32 BucketIdx) { const int32 NumBitsInThisBucket = FNoFalseSharingBoolSet::CalcNumBitsInTheBucket(BucketIdx, TotalNumberOfElements); for (int32 Index = 0; Index < NumBitsInThisBucket; ++Index) { const int32 FuncIdx = Index + BucketIdx * FNoFalseSharingBoolSet::NumBitsPerBucket; FunctionIndicesToRemove[BucketIdx].Set[Index] = Functions[FuncIdx].IsValid() && Functions[FuncIdx].Struct != nullptr && IsWithinPlugin(ModulePrefixes, Functions[FuncIdx].Struct); } })
1079 Цикл — for (int32 BucketIdx = 0; BucketIdx < NumBuckets; ++BucketIdx)
1081   Объявляет — const int32 NumBitsInThisBucket = FNoFalseSharingBoolSet::CalcNumBitsInTheBucket(BucketIdx, TotalNumberOfElements);
1082   Цикл — for (int32 Index = 0; Index < NumBitsInThisBucket; ++Index)
1084     Если (FunctionIndicesToRemove[BucketIdx].Set[Index])
1086       Объявляет — const int32 FuncIdx = Index + BucketIdx * FNoFalseSharingBoolSet::NumBitsPerBucket;
1087       Если (RemoveFunction_NoLock(FuncIdx))
1089         Записывает в bRegistryChanged значение true
1098 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRigVMRegistry_NoLock::OnModulesUnloadedInternal::Types)
1100 Объявляет — TArray<FNoFalseSharingBoolSet> TypeIndicesToRemove;
1101 Объявляет — const int32 TotalNumberOfElements = Types.Num();
1102 Объявляет — const int32 NumBuckets = FNoFalseSharingBoolSet::CalcNumBuckets(TotalNumberOfElements);
1103 Вызывает TypeIndicesToRemove.SetNum(NumBuckets)
1104 Вызывает ParallelFor(NumBuckets, [this, &ModulePrefixes, &TypeIndicesToRemove, TotalNumberOfElements](int32 BucketIdx) { const int32 NumBitsInThisBucket = FNoFalseSharingBoolSet::CalcNumBitsInTheBucket(BucketIdx, TotalNumberOfElements); for (int32 Index = 0; Index < NumBitsInThisBucket; ++Index) { const int32 TypeIdx = Index + BucketIdx * FNoFalseSharingBoolSet::NumBitsPerBucket; TypeIndicesToRemove[BucketIdx].Set[Index] = !Types[TypeIdx].IsUnknownType() // avoid array types, the base type removal will clean up related array types. // For example removing FMyStruct will also clean up TArray<FMyStruct>. // Note: There's always a base type registered for an array type being present. && !Types[TypeIdx].bIsArray && IsWithinPlugin(ModulePrefixes, Types[TypeIdx].Type.CPPTypeObject); } })
1120 Цикл — for (int32 BucketIdx = 0; BucketIdx < NumBuckets; ++BucketIdx)
1122   Объявляет — const int32 NumBitsInThisBucket = FNoFalseSharingBoolSet::CalcNumBitsInTheBucket(BucketIdx, TotalNumberOfElements);
1123   Цикл — for (int32 Index = 0; Index < NumBitsInThisBucket; ++Index)
1125     Если (TypeIndicesToRemove[BucketIdx].Set[Index])
1127       Объявляет — const int32 TypeIdx = Index + BucketIdx * FNoFalseSharingBoolSet::NumBitsPerBucket;
1128       Если (RemoveType_NoLock(TypeIdx))
1130         Записывает в bRegistryChanged значение true
1137 Возвращает bRegistryChanged
```

<a id="sym-728125"></a>

## FRigVMRegistry_NoLock::OnModulesUnloadedInternal::__anonec3bd7070502

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1067 · function

```
FRigVMRegistry_NoLock::OnModulesUnloadedInternal::__anonec3bd7070502(int32 BucketIdx)
```

Лямбда AST · строки 1067–1077

```
1066 Захват лямбды — [this, &ModulePrefixes, &FunctionIndicesToRemove, TotalNumberOfElements]
1068 Объявляет — const int32 NumBitsInThisBucket = FNoFalseSharingBoolSet::CalcNumBitsInTheBucket(BucketIdx, TotalNumberOfElements);
1069 Цикл — for (int32 Index = 0; Index < NumBitsInThisBucket; ++Index)
1071   Объявляет — const int32 FuncIdx = Index + BucketIdx * FNoFalseSharingBoolSet::NumBitsPerBucket;
1072   Записывает в FunctionIndicesToRemove[BucketIdx].Set[Index] значение Functions[FuncIdx].IsValid() && Functions[FuncIdx].Struct != nullptr && IsWithinPlugin(ModulePrefixes, Functions[FuncIdx].Struct)
```

<a id="sym-728126"></a>

## FRigVMRegistry_NoLock::OnModulesUnloadedInternal::__anonec3bd7070602

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1105 · function

```
FRigVMRegistry_NoLock::OnModulesUnloadedInternal::__anonec3bd7070602(int32 BucketIdx)
```

Лямбда AST · строки 1105–1118

```
1104 Захват лямбды — [this, &ModulePrefixes, &TypeIndicesToRemove, TotalNumberOfElements]
1106 Объявляет — const int32 NumBitsInThisBucket = FNoFalseSharingBoolSet::CalcNumBitsInTheBucket(BucketIdx, TotalNumberOfElements);
1107 Цикл — for (int32 Index = 0; Index < NumBitsInThisBucket; ++Index)
1109   Объявляет — const int32 TypeIdx = Index + BucketIdx * FNoFalseSharingBoolSet::NumBitsPerBucket;
1110   Записывает в TypeIndicesToRemove[BucketIdx].Set[Index] значение !Types[TypeIdx].IsUnknownType() // avoid array types, the base type removal will clean up related array types. // For example removing FMyStruct will also clean up TArray<FMyStruct>. // Note: There's always a base type registered for an array type being present. && !Types[TypeIdx].bIsArray && IsWithinPlugin(ModulePrefixes, Types[TypeIdx].Type.CPPTypeObject)
```

<a id="sym-728127"></a>

## FRigVMRegistry_NoLock::OnAnimationAttributeTypesChanged_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1140 · function

```
void FRigVMRegistry_NoLock::OnAnimationAttributeTypesChanged_NoLock(const UScriptStruct * InStruct,bool bIsAdded)
```

AST · строки 1140–1151

```
1142 Если (!ensure(InStruct))
1144   Завершает вызов без значения
1147 Если (bIsAdded)
1149   Вызывает FindOrAddType_NoLock(FRigVMTemplateArgumentType(const_cast<UScriptStruct*>(InStruct)))
```

<a id="sym-728128"></a>

## FRigVMRegistry_NoLock::Reset_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1154 · function

```
void FRigVMRegistry_NoLock::Reset_NoLock()
```

AST · строки 1154–1167

```
1156 Перебор — for(FRigVMDispatchFactory* Factory : Factories)
1158   Если (const UScriptStruct* ScriptStruct = Factory->GetScriptStruct())
1160     Вызывает ScriptStruct->DestroyStruct(Factory, 1)
1162   Вызывает FMemory::Free(Factory)
1164 Вызывает Factories.Reset()
1165 Вызывает FactoryNameToFactory.Reset()
1166 Вызывает FactoryStructToFactory.Reset()
```

<a id="sym-728129"></a>

## FRigVMRegistry_NoLock::FindOrAddType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1169 · function

```
TRigVMTypeIndex FRigVMRegistry_NoLock::FindOrAddType_NoLock(const FRigVMTemplateArgumentType & InType,bool bForce)
```

AST с фрагментами · строки 1169–1512

```
1174 Объявляет — TRigVMTypeIndex Index = GetTypeIndex_NoLock(InType);
1175 Если (Index == INDEX_NONE)
1177   Объявляет — const bool bRegisterAllArrayDimensions = bIsGlobalRegistry;
1179   Объявляет — static constexpr int32 MaxArrayDimension = 3;
1181   Объявляет — FRigVMTemplateArgumentType ElementType = InType;
1182   Цикл с условием — while(ElementType.IsArray())
1184     Вызывает ElementType.ConvertToBaseElement()
1187   Объявляет — const UObject* CPPTypeObject = ElementType.CPPTypeObject;
1188   Если (!bForce && (CPPTypeObject != nullptr))
1190     Если (const UClass* Class = Cast<UClass>(CPPTypeObject))
1192       Если (!IsAllowedType_NoLock(Class))
1194         Возвращает Index
1197     Иначе
1197       Если (const UEnum* Enum = Cast<UEnum>(CPPTypeObject))
1199         Если (!IsAllowedType_NoLock(Enum))
1201           Возвращает Index
1204       Иначе
1204         Если (const UStruct* Struct = Cast<UStruct>(CPPTypeObject))
1206           Если (!IsAllowedType_NoLock(Struct))
1208             Возвращает Index
1213   Объявляет — bool bIsExecute = false;
1214   Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(CPPTypeObject))
1216     Записывает в bIsExecute значение ScriptStruct->IsChildOf(FRigVMExecutePin::StaticStruct())
1220   Объявляет — TArray<TRigVMTypeIndex, TInlineAllocator<3>> Indices;
1224   Если (ElementType.CPPTypeObject)
1226     Объявляет — const FSoftObjectPath SoftObjectPath(ElementType.CPPTypeObject);
1227     Если (const TRigVMTypeIndexTriple* ExistingIndices = SoftObjectPathToTypeIndex.Find(SoftObjectPath))
1231       Вызывает check(Types.IsValidIndex(ExistingIndices->Get<0>()))
1232       Вызывает check(Types.IsValidIndex(ExistingIndices->Get<1>()))
1233       Вызывает check(Types.IsValidIndex(ExistingIndices->Get<2>()))
1234       Вызывает Indices.Add(ExistingIndices->Get<0>())
1235       Вызывает Indices.Add(ExistingIndices->Get<1>())
1236       Вызывает Indices.Add(ExistingIndices->Get<2>())
1240   Объявляет — TArray<bool, TInlineAllocator<3>> AddedTypeIndex;
1241   Цикл — for (int32 ArrayDimension=0; ArrayDimension<MaxArrayDimension; ++ArrayDimension)
1243     Если (bIsExecute && ArrayDimension > 1)
1245       Выходит из ближайшего цикла или switch — break;
1248     Объявляет — FRigVMTemplateArgumentType CurType = ElementType;
1249     Цикл — for (int32 j=0; j<ArrayDimension; ++j)
1251       Вызывает CurType.ConvertToArray()
1254     Объявляет — FTypeInfo Info;
1255     Записывает в Info.Type значение CurType
1256     Записывает в Info.bIsArray значение ArrayDimension > 0
1257     Записывает в Info.bIsExecute значение bIsExecute
1260     Если (!bRegisterAllArrayDimensions)
1262       Если (const TRigVMTypeIndex* ExistingIndex = TypeToIndex.Find(CurType))
1264         Вызывает Indices.Add(*ExistingIndex)
1265         Вызывает AddedTypeIndex.Add(false)
1266         Переходит к следующей итерации — continue;
1270     Если (Indices.IsValidIndex(ArrayDimension))
1272       Записывает в Index значение Indices[ArrayDimension]
1273       Записывает в Types[Index] значение Info
1275     Иначе
1277       Записывает в Index значение Types.Add(Info)
1279     Ветка препроцессора — #if UE_RIGVM_DEBUG_TYPEINDEX
1280       Записывает в Index.Name значение Info.Type.CPPType
1282     Вызывает TypeToIndex.Add(CurType, Index)
1284     Если (!Indices.IsValidIndex(ArrayDimension))
1286       Вызывает Indices.Add(Index)
1288     Вызывает AddedTypeIndex.Add(true)
1291   Если (Indices.Num() > 1)
1293     Записывает в Types[Indices[1]].BaseTypeIndex значение Indices[0]
1294     Записывает в Types[Indices[0]].ArrayTypeIndex значение Indices[1]
1296     Если (!bIsExecute && Indices.Num() > 2)
1298       Записывает в Types[Indices[2]].BaseTypeIndex значение Indices[1]
1299       Записывает в Types[Indices[1]].ArrayTypeIndex значение Indices[2]
1304   Объявляет — TArray<TPair<FRigVMTemplateArgument::ETypeCategory, int32>> ToPropagate;
1305   Объявляет — auto RegisterNewType = [&](FRigVMTemplateArgument::ETypeCategory InCategory, TRigVMTypeIndex NewIndex) { RegisterTypeInCategory_NoLock(InCategory, NewIndex); ToPropagate.Emplace(InCategory, NewIndex); };
1311   Цикл — for (int32 ArrayDimension=0; ArrayDimension<MaxArrayDimension; ++ArrayDimension)
1313     Если (bIsExecute && ArrayDimension > 1)
1315       Выходит из ближайшего цикла или switch — break;
1317     Если (!AddedTypeIndex[ArrayDimension])
1319       Переходит к следующей итерации — continue;
1322     Записывает в Index значение Indices[ArrayDimension]
1326     Если (CPPTypeObject == nullptr)
1328       Выбор ветви — switch(ArrayDimension)
1330         Ветка default
1331         Ветка 0
1333           Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_SingleSimpleValue, Index)
1334           Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, Index)
1335           Выходит из ближайшего цикла или switch — break;
1337         Ветка 1
1339           Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_ArraySimpleValue, Index)
1340           Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue, Index)
1341           Выходит из ближайшего цикла или switch — break;
1343         Ветка 2
1345           Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_ArrayArraySimpleValue, Index)
1346           Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_ArrayArrayAnyValue, Index)
1347           Выходит из ближайшего цикла или switch — break;
1351     Иначе
1351       Если (CPPTypeObject->IsA<UClass>())
1353         Выбор ветви — switch(ArrayDimension)
1355           Ветка default
1356           Ветка 0
1358             Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_SingleObjectValue, Index)
1359             Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, Index)
1360             Выходит из ближайшего цикла или switch — break;
1362           Ветка 1
1364             Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_ArrayObjectValue, Index)
1365             Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue, Index)
1366             Выходит из ближайшего цикла или switch — break;
1368           Ветка 2
1370             Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_ArrayArrayObjectValue, Index)
1371             Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_ArrayArrayAnyValue, Index)
1372             Выходит из ближайшего цикла или switch — break;
1376       Иначе
1376         Если (CPPTypeObject->IsA<UEnum>())
1378           Выбор ветви — switch(ArrayDimension)
1380             Ветка default
1381             Ветка 0
1383               Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_SingleEnumValue, Index)
1384               Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, Index)
1385               Выходит из ближайшего цикла или switch — break;
1387             Ветка 1
1389               Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_ArrayEnumValue, Index)
1390               Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue, Index)
1391               Выходит из ближайшего цикла или switch — break;
1393             Ветка 2
1395               Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_ArrayArrayEnumValue, Index)
1396               Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_ArrayArrayAnyValue, Index)
1397               Выходит из ближайшего цикла или switch — break;
1401         Иначе
1401           Если (const UStruct* Struct = Cast<UStruct>(CPPTypeObject))
1403             Если (Struct->IsChildOf(FRigVMExecutePin::StaticStruct()))
1405               Если (ArrayDimension == 0)
1407                 Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_Execute, Index)
1410             Иначе
1412               Если (GetMathTypes().Contains(CPPTypeObject))
1414                 Выбор ветви — switch(ArrayDimension)
1416                   Ветка default
1417                   Ветка 0
1419                     Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_SingleMathStructValue, Index)
1420                     Выходит из ближайшего цикла или switch — break;
1422                   Ветка 1
1424                     Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_ArrayMathStructValue, Index)
1425                     Выходит из ближайшего цикла или switch — break;
1427                   Ветка 2
1429                     Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_ArrayArrayMathStructValue, Index)
1430                     Выходит из ближайшего цикла или switch — break;
1435               Выбор ветви — switch(ArrayDimension)
1437                 Ветка default
1438                 Ветка 0
1440                   Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_SingleScriptStructValue, Index)
1441                   Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, Index)
1442                   Выходит из ближайшего цикла или switch — break;
1444                 Ветка 1
1446                   Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_ArrayScriptStructValue, Index)
1447                   Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue, Index)
1448                   Выходит из ближайшего цикла или switch — break;
1450                 Ветка 2
1452                   Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_ArrayArrayScriptStructValue, Index)
1453                   Вызывает RegisterNewType(FRigVMTemplateArgument::ETypeCategory_ArrayArrayAnyValue, Index)
1454                   Выходит из ближайшего цикла или switch — break;
1462   Перебор — for (const auto& [Category, NewIndex]: ToPropagate)
1464     Вызывает PropagateTypeAddedToCategory_NoLock(Category, NewIndex)
1469   Если (const UStruct* Struct = Cast<UStruct>(CPPTypeObject))
1471     Цикл — for (TFieldIterator<FProperty> It(Struct); It; ++It)
1473       Объявляет — FProperty* Property = *It;
1474       Если (IsAllowedType_NoLock(Property))
1478         Операция — (void)FRigVMTemplateArgument::Make_NoLock(Property, ThisHandle)
1480       Ветка препроцессора — #if WITH_EDITOR
1481         Операция — else { // If the subproperty is not allowed, let's make sure it's hidden. Otherwise we end up with // subpins with invalid types check(FRigVMStruct::GetPinDirectionFromProperty(Property) == ERigVMPinDirection::Hidden); }
1491   Записывает в Index значение GetTypeIndex_NoLock(InType)
1492   Если (IsValid(CPPTypeObject))
1494     Если (CPPTypeObject->IsA<UUserDefinedStruct>() || CPPTypeObject->IsA<UUserDefinedEnum>())
1496       Объявляет — TRigVMTypeIndex ElementTypeIndex = GetTypeIndex_NoLock(ElementType);
1498       Объявляет — TRigVMTypeIndexTriple Triple;
1499       Записывает в Triple.Get<0>() значение ElementTypeIndex
1500       Записывает в Triple.Get<1>() значение GetArrayTypeFromBaseTypeIndex_NoLock(Triple.Get<0>())
1501       Записывает в Triple.Get<2>() значение GetArrayTypeFromBaseTypeIndex_NoLock(Triple.Get<1>())
1504       Записывает в SoftObjectPathToTypeIndex.FindOrAdd(CPPTypeObject) значение Triple
1508   Возвращает Index
1511 Возвращает Index
```

<a id="sym-728130"></a>

## FRigVMRegistry_NoLock::FindOrAddType_NoLock::__anonec3bd7070702

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1306 · function

```
FRigVMRegistry_NoLock::FindOrAddType_NoLock::__anonec3bd7070702(FRigVMTemplateArgument::ETypeCategory InCategory, TRigVMTypeIndex NewIndex)
```

Лямбда AST · строки 1306–1309

```
1305 Захват лямбды — [&]
1307 Вызывает RegisterTypeInCategory_NoLock(InCategory, NewIndex)
1308 Вызывает ToPropagate.Emplace(InCategory, NewIndex)
```

<a id="sym-728131"></a>

## FRigVMRegistry_NoLock::RegisterTypeInCategory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1514 · function

```
void FRigVMRegistry_NoLock::RegisterTypeInCategory_NoLock(FRigVMTemplateArgument::ETypeCategory InCategory,TRigVMTypeIndex InTypeIndex)
```

AST · строки 1514–1519

```
1516 Вызывает check(InCategory != FRigVMTemplateArgument::ETypeCategory_Invalid)
1518 Вызывает TypesPerCategory.FindChecked(InCategory).AddUnique(InTypeIndex)
```

<a id="sym-728132"></a>

## FRigVMRegistry_NoLock::PropagateTypeAddedToCategory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1521 · function

```
void FRigVMRegistry_NoLock::PropagateTypeAddedToCategory_NoLock(const FRigVMTemplateArgument::ETypeCategory InCategory,const TRigVMTypeIndex InTypeIndex)
```

AST · строки 1521–1539

```
1523 Если (bAvoidTypePropagation)
1525   Завершает вызов без значения
1528 Вызывает check(InCategory != FRigVMTemplateArgument::ETypeCategory_Invalid)
1529 Если ( ensure(TypesPerCategory.FindChecked(InCategory).Contains(InTypeIndex)) )
1532   Объявляет — const TArray<int32>& TemplatesToUseType = TemplatesPerCategory.FindChecked(InCategory);
1533   Перебор — for(const int32 TemplateIndex : TemplatesToUseType)
1535     Объявляет — FRigVMTemplate& Template = Templates[TemplateIndex];
1536     Операция — (void)Template.HandlePropagatedArgumentType(InTypeIndex, ThisHandle)
```

<a id="sym-728133"></a>

## FRigVMRegistry_NoLock::RemoveType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1541 · function

```
bool FRigVMRegistry_NoLock::RemoveType_NoLock(const FSoftObjectPath & InObjectPath)
```

AST · строки 1541–1571

```
1543 Если (const TRigVMTypeIndexTriple* TypeIndicesPtr = SoftObjectPathToTypeIndex.Find(InObjectPath))
1545   Объявляет — const TRigVMTypeIndexTriple& TypeIndices = *TypeIndicesPtr;
1546   Если (TypeIndices.Get<0>() == INDEX_NONE)
1548     Возвращает false
1551   Если (RemoveType_NoLock(TypeIndices.Get<0>()))
1553     Возвращает true
1556 Иначе
1556   Если (const UObject* ResolvedObject = InObjectPath.ResolveObject())
1558     Цикл — for (int32 Index = 0; Index < Types.Num(); Index++)
1560       Если (Types[Index].Type.CPPTypeObject == ResolvedObject)
1562         Если (RemoveType_NoLock(Index))
1564           Возвращает true
1570 Возвращает false
```

<a id="sym-728134"></a>

## FRigVMRegistry_NoLock::RemoveType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1573 · function

```
bool FRigVMRegistry_NoLock::RemoveType_NoLock(TRigVMTypeIndex InTypeIndex)
```

AST · строки 1573–1665

```
1575 Если (!Types.IsValidIndex(InTypeIndex))
1577   Возвращает false
1580 Если (Types[InTypeIndex].IsUnknownType())
1582   Возвращает false
1585 Вызывает check(!IsArrayType_NoLock(InTypeIndex))
1587 Объявляет — TStaticArray<TRigVMTypeIndex, 3> Indices {InPlace, INDEX_NONE};
1588 Записывает в Indices[0] значение InTypeIndex
1589 Записывает в Indices[1] значение GetArrayTypeFromBaseTypeIndex_NoLock(Indices[0])
1592 Если (ensure(Indices[1] != INDEX_NONE))
1594   Записывает в Indices[2] значение GetArrayTypeFromBaseTypeIndex_NoLock(Indices[1])
1597 Цикл — for (int32 ArrayDimension=0; ArrayDimension<3; ++ArrayDimension)
1599   Объявляет — const TRigVMTypeIndex Index = Indices[ArrayDimension];
1601   Если (Index == INDEX_NONE)
1603     Выходит из ближайшего цикла или switch — break;
1606   Выбор ветви — switch(ArrayDimension)
1608     Ветка default
1609     Ветка 0
1614       Если (const UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(Types[Index].Type.CPPTypeObject))
1616         Вызывает SoftObjectPathToTypeIndex.Remove(UserDefinedStruct)
1618       Иначе
1618         Если (const UUserDefinedEnum* UserDefinedEnum = Cast<UUserDefinedEnum>(Types[Index].Type.CPPTypeObject))
1620           Вызывает SoftObjectPathToTypeIndex.Remove(UserDefinedEnum)
1622         Иначе
1622           Если (Types[Index].Type.CPPTypeObject && IsValid(Types[Index].Type.CPPTypeObject))
1626             Записывает в SoftObjectPathToTypeIndex.FindOrAdd(Types[Index].Type.CPPTypeObject) значение {Indices[0], Indices[1], Indices[2]}
1629       Вызывает RemoveTypeInCategory_NoLock(FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, Index)
1630       Вызывает RemoveTypeInCategory_NoLock(FRigVMTemplateArgument::ETypeCategory_SingleSimpleValue, Index)
1631       Вызывает RemoveTypeInCategory_NoLock(FRigVMTemplateArgument::ETypeCategory_SingleMathStructValue, Index)
1632       Вызывает RemoveTypeInCategory_NoLock(FRigVMTemplateArgument::ETypeCategory_SingleScriptStructValue, Index)
1633       Вызывает RemoveTypeInCategory_NoLock(FRigVMTemplateArgument::ETypeCategory_SingleEnumValue, Index)
1634       Вызывает RemoveTypeInCategory_NoLock(FRigVMTemplateArgument::ETypeCategory_SingleObjectValue, Index)
1635       Выходит из ближайшего цикла или switch — break;
1637     Ветка 1
1639       Вызывает RemoveTypeInCategory_NoLock(FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue, Index)
1640       Вызывает RemoveTypeInCategory_NoLock(FRigVMTemplateArgument::ETypeCategory_ArraySimpleValue, Index)
1641       Вызывает RemoveTypeInCategory_NoLock(FRigVMTemplateArgument::ETypeCategory_ArrayMathStructValue, Index)
1642       Вызывает RemoveTypeInCategory_NoLock(FRigVMTemplateArgument::ETypeCategory_ArrayScriptStructValue, Index)
1643       Вызывает RemoveTypeInCategory_NoLock(FRigVMTemplateArgument::ETypeCategory_ArrayEnumValue, Index)
1644       Вызывает RemoveTypeInCategory_NoLock(FRigVMTemplateArgument::ETypeCategory_ArrayObjectValue, Index)
1645       Выходит из ближайшего цикла или switch — break;
1647     Ветка 2
1649       Вызывает RemoveTypeInCategory_NoLock(FRigVMTemplateArgument::ETypeCategory_ArrayArrayAnyValue, Index)
1650       Вызывает RemoveTypeInCategory_NoLock(FRigVMTemplateArgument::ETypeCategory_ArrayArraySimpleValue, Index)
1651       Вызывает RemoveTypeInCategory_NoLock(FRigVMTemplateArgument::ETypeCategory_ArrayArrayMathStructValue, Index)
1652       Вызывает RemoveTypeInCategory_NoLock(FRigVMTemplateArgument::ETypeCategory_ArrayArrayScriptStructValue, Index)
1653       Вызывает RemoveTypeInCategory_NoLock(FRigVMTemplateArgument::ETypeCategory_ArrayArrayEnumValue, Index)
1654       Вызывает RemoveTypeInCategory_NoLock(FRigVMTemplateArgument::ETypeCategory_ArrayArrayObjectValue, Index)
1655       Выходит из ближайшего цикла или switch — break;
1660   Вызывает TypeToIndex.Remove(Types[Index].Type)
1661   Записывает в Types[Index] значение FTypeInfo()
1664 Возвращает true
```

<a id="sym-728135"></a>

## FRigVMRegistry_NoLock::RemoveTypeInCategory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1667 · function

```
void FRigVMRegistry_NoLock::RemoveTypeInCategory_NoLock(FRigVMTemplateArgument::ETypeCategory InCategory,TRigVMTypeIndex InTypeIndex)
```

AST · строки 1667–1682

```
1669 Вызывает check(InCategory != FRigVMTemplateArgument::ETypeCategory_Invalid)
1671 Если (!TypesPerCategory.FindChecked(InCategory).Contains(InTypeIndex))
1673   Завершает вызов без значения
1676 Объявляет — const TArray<int32>& TemplatesToUseType = TemplatesPerCategory.FindChecked(InCategory);
1677 Перебор — for (const int32 TemplateIndex : TemplatesToUseType)
1679   Объявляет — FRigVMTemplate& Template = Templates[TemplateIndex];
1680   Вызывает Template.HandleTypeRemoval(InTypeIndex, ThisHandle)
```

<a id="sym-728136"></a>

## FRigVMRegistry_NoLock::OnEngineInit

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1684 · function

```
void FRigVMRegistry_NoLock::OnEngineInit()
```

AST · строки 1684–1689

```
1686 Объявляет — FRigVMRegistry_RWLock& Registry = FRigVMRegistry_RWLock::Get();
1687 Вызывает Registry.RefreshEngineTypes()
1688 Записывает в Registry.bEverRefreshedDispatchFactoriesAfterEngineInit значение true
```

<a id="sym-728137"></a>

## FRigVMRegistry_RWLock::Get

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1693 · function

```
FRigVMRegistry_RWLock & FRigVMRegistry_RWLock::Get()
```

Границы Ctags · строки 1693–1697

```
1695 Объявляет — static FRigVMRegistry_RWLock s_RigVMRegistry(true /* global */);
1696 Возвращает s_RigVMRegistry
```

<a id="sym-728138"></a>

## FRigVMRegistry_RWLock::OnCleanupUnloadingObjects

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1699 · function

```
void FRigVMRegistry_RWLock::OnCleanupUnloadingObjects(const TArrayView<UObject * > InObjects)
```

AST · строки 1699–1711

```
1701 Объявляет — bool bAssetRemoved;
1703 Объявляет — FConditionalWriteScopeLock _(*this);
1704 Записывает в bAssetRemoved значение Super::OnCleanupUnloadingObjects_NoLock(InObjects)
1707 Если (bAssetRemoved)
1709   Вызывает OnRigVMRegistryChangedDelegate.Broadcast()
```

<a id="sym-728139"></a>

## FRigVMRegistry_RWLock::OnAssetRemoved

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1713 · function

```
void FRigVMRegistry_RWLock::OnAssetRemoved(const FAssetData & InAssetData)
```

AST · строки 1713–1725

```
1715 Объявляет — bool bAssetRemoved;
1717 Объявляет — FConditionalWriteScopeLock _(*this);
1718 Записывает в bAssetRemoved значение Super::OnAssetRemoved_NoLock(InAssetData)
1721 Если (bAssetRemoved)
1723   Вызывает OnRigVMRegistryChangedDelegate.Broadcast()
```

<a id="sym-728140"></a>

## FRigVMRegistry_RWLock::OnPluginLoaded

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1727 · function

```
void FRigVMRegistry_RWLock::OnPluginLoaded(IPlugin & InPlugin)
```

AST · строки 1727–1740

```
1729 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FRigVMRegistry_RWLock::OnPluginLoaded")
1730 Объявляет — bool bRegistryChanged;
1732 Объявляет — FConditionalWriteScopeLock _(*this);
1733 Записывает в bRegistryChanged значение Super::OnPluginLoaded_NoLock(InPlugin)
1736 Если (bRegistryChanged)
1738   Вызывает OnRigVMRegistryChangedDelegate.Broadcast()
```

<a id="sym-728141"></a>

## FRigVMRegistry_RWLock::SuspendGlobalUnmount

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1746 · function

```
void FRigVMRegistry_RWLock::SuspendGlobalUnmount()
```

Передаёт управление GUnmountSuspendedCounter.fetch_add с аргументами 1, std::memory_order_acq_rel. Сам вызов записан как отдельная инструкция.

AST · строки 1746–1749

```
1748 Вызывает GUnmountSuspendedCounter.fetch_add(1, std::memory_order_acq_rel)
```

<a id="sym-728142"></a>

## FRigVMRegistry_RWLock::ResumeGlobalUnmount

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1751 · function

```
void FRigVMRegistry_RWLock::ResumeGlobalUnmount()
```

AST · строки 1751–1762

```
1753 Если (GUnmountSuspendedCounter.fetch_sub(1, std::memory_order_acq_rel) == 1)
1755   Объявляет — TArray<FString> LocalListOfModules;
1757   Объявляет — FScopeLock Guard(&GListToUnmountSync);
1758   Записывает в LocalListOfModules значение MoveTemp(GListOfModules)
1760   Вызывает Get().OnModulesUnloadedInternal(LocalListOfModules)
```

<a id="sym-728143"></a>

## FRigVMRegistry_RWLock::OnPluginUnloaded

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1764 · function

```
void FRigVMRegistry_RWLock::OnPluginUnloaded(IPlugin & InPlugin)
```

AST · строки 1764–1784

```
1766 Если (IsGlobalRegistry() && GUnmountSuspendedCounter.load(std::memory_order_acquire) > 0)
1768   Объявляет — TArray<FString> ModulesPrefixesList = GetPluginModulePrefixes(InPlugin);
1769   Объявляет — FScopeLock Guard(&GListToUnmountSync);
1770   Вызывает GListOfModules.Append(MoveTemp(ModulesPrefixesList))
1771   Завершает вызов без значения
1774 Объявляет — bool bRegistryChanged;
1776 Объявляет — FConditionalWriteScopeLock _(*this);
1777 Записывает в bRegistryChanged значение Super::OnPluginUnloaded_NoLock(InPlugin)
1780 Если (bRegistryChanged)
1782   Вызывает OnRigVMRegistryChangedDelegate.Broadcast()
```

<a id="sym-728144"></a>

## FRigVMRegistry_RWLock::OnModulesUnloaded

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1786 · function

```
void FRigVMRegistry_RWLock::OnModulesUnloaded(TConstArrayView<FName> ModuleNames)
```

AST · строки 1786–1798

```
1788 Объявляет — bool bRegistryChanged;
1790 Объявляет — FConditionalWriteScopeLock _(*this);
1791 Записывает в bRegistryChanged значение Super::OnModulesUnloaded_NoLock(ModuleNames)
1794 Если (bRegistryChanged)
1796   Вызывает OnRigVMRegistryChangedDelegate.Broadcast()
```

<a id="sym-728145"></a>

## FRigVMRegistry_RWLock::OnAnimationAttributeTypesChanged

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1800 · function

```
void FRigVMRegistry_RWLock::OnAnimationAttributeTypesChanged(const UScriptStruct * InStruct,bool bIsAdded)
```

AST · строки 1800–1811

```
1803 Объявляет — FConditionalWriteScopeLock _(*this);
1804 Вызывает Super::OnAnimationAttributeTypesChanged_NoLock(InStruct, bIsAdded)
1807 Если (bIsAdded)
1809   Вызывает OnRigVMRegistryChangedDelegate.Broadcast()
```

<a id="sym-728146"></a>

## FRigVMRegistry_NoLock::GetTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1813 · function

```
TRigVMTypeIndex FRigVMRegistry_NoLock::GetTypeIndex_NoLock(const FRigVMTemplateArgumentType & InType) const
```

AST · строки 1813–1820

```
1815 Если (const TRigVMTypeIndex* Index = TypeToIndex.Find(InType))
1817   Возвращает *Index
1819 Возвращает INDEX_NONE
```

<a id="sym-728147"></a>

## FRigVMRegistry_NoLock::GetType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1822 · function

```
const FRigVMTemplateArgumentType & FRigVMRegistry_NoLock::GetType_NoLock(TRigVMTypeIndex InTypeIndex) const
```

Границы Ctags · строки 1822–1830

```
1824 Если ((Types.IsValidIndex(InTypeIndex)))
1826   Возвращает Types[InTypeIndex].Type
1828 Объявляет — static FRigVMTemplateArgumentType EmptyType;
1829 Возвращает EmptyType
```

<a id="sym-728148"></a>

## FRigVMRegistry_NoLock::FindTypeFromCPPType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1832 · function

```
const FRigVMTemplateArgumentType & FRigVMRegistry_NoLock::FindTypeFromCPPType_NoLock(const FString & InCPPType) const
```

Границы Ctags · строки 1832–1842

```
1834 Объявляет — const int32 TypeIndex = GetTypeIndexFromCPPType_NoLock(InCPPType);
1835 Если (ensure(Types.IsValidIndex(TypeIndex)))
1837   Возвращает Types[TypeIndex].Type
1840 Объявляет — static FRigVMTemplateArgumentType EmptyType;
1841 Возвращает EmptyType
```

<a id="sym-728149"></a>

## FRigVMRegistry_NoLock::GetTypeIndexFromCPPType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1844 · function

```
TRigVMTypeIndex FRigVMRegistry_NoLock::GetTypeIndexFromCPPType_NoLock(const FString & InCPPType) const
```

AST · строки 1844–1918

```
1846 Объявляет — TRigVMTypeIndex Result = INDEX_NONE;
1847 Если (!InCPPType.IsEmpty())
1849   Объявляет — const FName CPPTypeName = *InCPPType;
1851   Объявляет — auto Predicate = [CPPTypeName](const FTypeInfo& Info) -> bool { return Info.Type.CPPType == CPPTypeName; };
1856   Записывает в Result значение Types.IndexOfByPredicate(Predicate)
1861   Если (Result == INDEX_NONE)
1863     Объявляет — const FName BaseCPPTypeName = RigVMTypeUtils::IsArrayType(InCPPType) ? *RigVMTypeUtils::BaseTypeFromArrayType(InCPPType) : *InCPPType;
1865     Цикл — for (TObjectIterator<UUserDefinedStruct> ScriptStructIt; ScriptStructIt; ++ScriptStructIt)
1867       Объявляет — UUserDefinedStruct* ScriptStruct = *ScriptStructIt;
1868       Объявляет — const FRigVMTemplateArgumentType ArgumentType(ScriptStruct);
1869       Если (ArgumentType.CPPType == BaseCPPTypeName)
1872         Если (IsAllowedType_NoLock(ScriptStruct))
1874           Вызывает const_cast<FRigVMRegistry_NoLock*>(this)->FindOrAddType_NoLock(ArgumentType, false)
1875           Записывает в Result значение Types.IndexOfByPredicate(Predicate)
1876           Выходит из ближайшего цикла или switch — break;
1880     Если (Result == INDEX_NONE)
1882       Цикл — for (TObjectIterator<UUserDefinedEnum> EnumIt; EnumIt; ++EnumIt)
1884         Объявляет — UUserDefinedEnum* Enum = *EnumIt;
1885         Объявляет — const FRigVMTemplateArgumentType ArgumentType(Enum);
1886         Если (ArgumentType.CPPType == BaseCPPTypeName)
1889           Если (IsAllowedType_NoLock(Enum))
1891             Вызывает const_cast<FRigVMRegistry_NoLock*>(this)->FindOrAddType_NoLock(ArgumentType, false)
1892             Записывает в Result значение Types.IndexOfByPredicate(Predicate)
1893             Выходит из ближайшего цикла или switch — break;
1898     Если (Result == INDEX_NONE)
1902       Вызывает const_cast<FRigVMRegistry_NoLock*>(this)->RefreshEngineTypes_NoLock()
1903       Записывает в Result значение Types.IndexOfByPredicate(Predicate)
1908   Если (Result == INDEX_NONE)
1910     Объявляет — const FString NewCPPType = RigVMTypeUtils::PostProcessCPPType(InCPPType);
1911     Записывает в Result значение Types.IndexOfByPredicate([NewCPPType](const FTypeInfo& Info) -> bool { return Info.Type.CPPType == *NewCPPType; })
1917 Возвращает Result
```

<a id="sym-728150"></a>

## FRigVMRegistry_NoLock::GetTypeIndexFromCPPType_NoLock::__anonec3bd7070802

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1852 · function

```
bool FRigVMRegistry_NoLock::GetTypeIndexFromCPPType_NoLock::__anonec3bd7070802(const FTypeInfo& Info)
```

Лямбда AST · строки 1852–1854

```
1851 Захват лямбды — [CPPTypeName]
1853 Возвращает Info.Type.CPPType == CPPTypeName
```

<a id="sym-728151"></a>

## FRigVMRegistry_NoLock::GetTypeIndexFromCPPType_NoLock::__anonec3bd7070902

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1912 · function

```
bool FRigVMRegistry_NoLock::GetTypeIndexFromCPPType_NoLock::__anonec3bd7070902(const FTypeInfo& Info)
```

Лямбда AST · строки 1912–1914

```
1911 Захват лямбды — [NewCPPType]
1913 Возвращает Info.Type.CPPType == *NewCPPType
```

<a id="sym-728152"></a>

## FRigVMRegistry_NoLock::IsArrayType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1920 · function

```
bool FRigVMRegistry_NoLock::IsArrayType_NoLock(TRigVMTypeIndex InTypeIndex) const
```

AST · строки 1920–1927

```
1922 Если ((Types.IsValidIndex(InTypeIndex)))
1924   Возвращает Types[InTypeIndex].bIsArray
1926 Возвращает false
```

<a id="sym-728153"></a>

## FRigVMRegistry_NoLock::IsExecuteType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1929 · function

```
bool FRigVMRegistry_NoLock::IsExecuteType_NoLock(TRigVMTypeIndex InTypeIndex) const
```

AST · строки 1929–1941

```
1931 Если (InTypeIndex == INDEX_NONE)
1933   Возвращает false
1936 Если (ensure(Types.IsValidIndex(InTypeIndex)))
1938   Возвращает Types[InTypeIndex].bIsExecute
1940 Возвращает false
```

<a id="sym-728154"></a>

## FRigVMRegistry_NoLock::ConvertExecuteContextToBaseType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1943 · function

```
bool FRigVMRegistry_NoLock::ConvertExecuteContextToBaseType_NoLock(TRigVMTypeIndex & InOutTypeIndex) const
```

AST · строки 1943–1974

```
1945 Если (InOutTypeIndex == INDEX_NONE)
1947   Возвращает false
1950 Если (InOutTypeIndex == RigVMTypeUtils::TypeIndex::Execute)
1952   Возвращает true
1955 Если (!IsExecuteType_NoLock(InOutTypeIndex))
1957   Возвращает false
1964 Если (IsArrayType_NoLock(InOutTypeIndex))
1966   Записывает в InOutTypeIndex значение GetArrayTypeFromBaseTypeIndex_NoLock(RigVMTypeUtils::TypeIndex::Execute)
1968 Иначе
1970   Записывает в InOutTypeIndex значение RigVMTypeUtils::TypeIndex::Execute
1973 Возвращает true
```

<a id="sym-728155"></a>

## FRigVMRegistry_NoLock::GetArrayDimensionsForType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1976 · function

```
int32 FRigVMRegistry_NoLock::GetArrayDimensionsForType_NoLock(TRigVMTypeIndex InTypeIndex) const
```

AST · строки 1976–1987

```
1978 Если (ensure(Types.IsValidIndex(InTypeIndex)))
1980   Объявляет — const FTypeInfo& Info = Types[InTypeIndex];
1981   Если (Info.bIsArray)
1983     Возвращает 1 + GetArrayDimensionsForType_NoLock(Info.BaseTypeIndex)
1986 Возвращает 0
```

<a id="sym-728156"></a>

## FRigVMRegistry_NoLock::IsWildCardType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1989 · function

```
bool FRigVMRegistry_NoLock::IsWildCardType_NoLock(TRigVMTypeIndex InTypeIndex) const
```

AST · строки 1989–1993

```
1991 Возвращает RigVMTypeUtils::TypeIndex::WildCard == InTypeIndex || RigVMTypeUtils::TypeIndex::WildCardArray == InTypeIndex
```

<a id="sym-728157"></a>

## FRigVMRegistry_NoLock::CanMatchTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 1995 · function

```
bool FRigVMRegistry_NoLock::CanMatchTypes_NoLock(TRigVMTypeIndex InTypeIndexA,TRigVMTypeIndex InTypeIndexB,bool bAllowFloatingPointCasts) const
```

AST · строки 1995–2030

```
1997 Если (!Types.IsValidIndex(InTypeIndexA) || !Types.IsValidIndex(InTypeIndexB))
1999   Возвращает false
2002 Если (InTypeIndexA == InTypeIndexB)
2004   Возвращает true
2008 Если (IsExecuteType_NoLock(InTypeIndexA) && IsExecuteType_NoLock(InTypeIndexB))
2010   Возвращает GetArrayDimensionsForType_NoLock(InTypeIndexA) == GetArrayDimensionsForType_NoLock(InTypeIndexB)
2013 Если (bAllowFloatingPointCasts)
2016   Если (InTypeIndexA > InTypeIndexB)
2018     Вызывает Swap(InTypeIndexA, InTypeIndexB)
2020   Если (InTypeIndexA == RigVMTypeUtils::TypeIndex::Float && InTypeIndexB == RigVMTypeUtils::TypeIndex::Double)
2022     Возвращает true
2024   Если (InTypeIndexA == RigVMTypeUtils::TypeIndex::FloatArray && InTypeIndexB == RigVMTypeUtils::TypeIndex::DoubleArray)
2026     Возвращает true
2029 Возвращает false
```

<a id="sym-728158"></a>

## FRigVMRegistry_NoLock::GetCompatibleTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2032 · function

```
const TArray<TRigVMTypeIndex> & FRigVMRegistry_NoLock::GetCompatibleTypes_NoLock(TRigVMTypeIndex InTypeIndex) const
```

Границы Ctags · строки 2032–2057

```
2034 Если (InTypeIndex == RigVMTypeUtils::TypeIndex::Float)
2036   Объявляет — static const TArray<TRigVMTypeIndex> CompatibleTypes = {RigVMTypeUtils::TypeIndex::Double};
2037   Возвращает CompatibleTypes
2039 Если (InTypeIndex == RigVMTypeUtils::TypeIndex::Double)
2041   Объявляет — static const TArray<TRigVMTypeIndex> CompatibleTypes = {RigVMTypeUtils::TypeIndex::Float};
2042   Возвращает CompatibleTypes
2044 Если (InTypeIndex == RigVMTypeUtils::TypeIndex::FloatArray)
2046   Объявляет — static const TArray<TRigVMTypeIndex> CompatibleTypes = {RigVMTypeUtils::TypeIndex::DoubleArray};
2047   Возвращает CompatibleTypes
2049 Если (InTypeIndex == RigVMTypeUtils::TypeIndex::DoubleArray)
2051   Объявляет — static const TArray<TRigVMTypeIndex> CompatibleTypes = {RigVMTypeUtils::TypeIndex::FloatArray};
2052   Возвращает CompatibleTypes
2055 Объявляет — static const TArray<TRigVMTypeIndex> EmptyTypes;
2056 Возвращает EmptyTypes
```

<a id="sym-728159"></a>

## FRigVMRegistry_NoLock::GetTypesForCategory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2059 · function

```
const TArray<TRigVMTypeIndex> & FRigVMRegistry_NoLock::GetTypesForCategory_NoLock(FRigVMTemplateArgument::ETypeCategory InCategory) const
```

Границы Ctags · строки 2059–2063

```
2061 Вызывает check(InCategory != FRigVMTemplateArgument::ETypeCategory_Invalid)
2062 Возвращает TypesPerCategory.FindChecked(InCategory)
```

<a id="sym-728160"></a>

## FRigVMRegistry_NoLock::GetArrayTypeFromBaseTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2065 · function

```
TRigVMTypeIndex FRigVMRegistry_NoLock::GetArrayTypeFromBaseTypeIndex_NoLock(TRigVMTypeIndex InTypeIndex) const
```

AST · строки 2065–2081

```
2067 Если (ensure(Types.IsValidIndex(InTypeIndex)))
2069   Ветка препроцессора — #if UE_RIGVM_DEBUG_TYPEINDEX
2070     Объявляет — TRigVMTypeIndex Result = Types[InTypeIndex].ArrayTypeIndex;
2071     Если (!InTypeIndex.Name.IsNone())
2073       Записывает в Result.Name значение *RigVMTypeUtils::ArrayTypeFromBaseType(InTypeIndex.Name.ToString())
2075     Возвращает Result
2076     Ветка препроцессора — #else
2077       Возвращает Types[InTypeIndex].ArrayTypeIndex
2080 Возвращает INDEX_NONE
```

<a id="sym-728161"></a>

## FRigVMRegistry_NoLock::GetBaseTypeFromArrayTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2083 · function

```
TRigVMTypeIndex FRigVMRegistry_NoLock::GetBaseTypeFromArrayTypeIndex_NoLock(TRigVMTypeIndex InTypeIndex) const
```

AST · строки 2083–2099

```
2085 Если (ensure(Types.IsValidIndex(InTypeIndex)))
2087   Ветка препроцессора — #if UE_RIGVM_DEBUG_TYPEINDEX
2088     Объявляет — TRigVMTypeIndex Result = Types[InTypeIndex].BaseTypeIndex;
2089     Если (!InTypeIndex.Name.IsNone())
2091       Записывает в Result.Name значение *RigVMTypeUtils::BaseTypeFromArrayType(InTypeIndex.Name.ToString())
2093     Возвращает Result
2094     Ветка препроцессора — #else
2095       Возвращает Types[InTypeIndex].BaseTypeIndex
2098 Возвращает INDEX_NONE
```

<a id="sym-728162"></a>

## FRigVMRegistry_NoLock::IsSpecificallyAllowedType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2101 · function

```
bool FRigVMRegistry_NoLock::IsSpecificallyAllowedType_NoLock(const UObject * InObject) const
```

AST · строки 2101–2112

```
2103 Если (const UClass* Class = Cast<UClass>(InObject))
2105   Возвращает AllowedClasses.Contains(Class)
2107 Если (const UScriptStruct* Struct = Cast<UScriptStruct>(InObject))
2109   Возвращает AllowedStructs.Contains(Struct)
2111 Возвращает false
```

<a id="sym-728163"></a>

## FRigVMRegistry_NoLock::AddSpecificallyAllowedType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2114 · function

```
void FRigVMRegistry_NoLock::AddSpecificallyAllowedType_NoLock(const UObject * InObject)
```

AST · строки 2114–2124

```
2116 Если (const UClass* Class = Cast<UClass>(InObject))
2118   Вызывает AllowedClasses.Add(Class)
2120 Если (const UScriptStruct* Struct = Cast<UScriptStruct>(InObject))
2122   Вызывает AllowedStructs.Add(Struct)
```

<a id="sym-728164"></a>

## FRigVMRegistry_NoLock::IsAllowedType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2126 · function

```
bool FRigVMRegistry_NoLock::IsAllowedType_NoLock(const FProperty * InProperty) const
```

AST · строки 2126–2179

```
2128 Если (InProperty->IsA<FBoolProperty>() || InProperty->IsA<FUInt32Property>() || InProperty->IsA<FInt8Property>() || InProperty->IsA<FInt16Property>() || InProperty->IsA<FIntProperty>() || InProperty->IsA<FInt64Property>() || InProperty->IsA<FFloatProperty>() || InProperty->IsA<FDoubleProperty>() || InProperty->IsA<FNumericProperty>() || InProperty->IsA<FNameProperty>() || InProperty->IsA<FStrProperty>())
2140   Возвращает true
2143 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty))
2145   Если (ArrayProperty->Inner)
2147     Возвращает IsAllowedType_NoLock(ArrayProperty->Inner)
2150 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty))
2152   Возвращает IsAllowedType_NoLock(StructProperty->Struct)
2154 Если (const FClassProperty* ClassProperty = CastField<FClassProperty>(InProperty))
2156   Возвращает IsAllowedType_NoLock(ClassProperty->MetaClass)
2158 Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InProperty))
2160   Возвращает IsAllowedType_NoLock(ObjectProperty->PropertyClass)
2162 Если (const FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(InProperty))
2164   Возвращает IsAllowedType_NoLock(SoftObjectProperty->PropertyClass)
2166 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InProperty))
2168   Возвращает IsAllowedType_NoLock(EnumProperty->GetEnum())
2170 Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(InProperty))
2172   Если (const UEnum* Enum = ByteProperty->Enum)
2174     Возвращает IsAllowedType_NoLock(Enum)
2176   Возвращает true
2178 Возвращает false
```

<a id="sym-728165"></a>

## FRigVMRegistry_NoLock::IsAllowedType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2181 · function

```
bool FRigVMRegistry_NoLock::IsAllowedType_NoLock(const UEnum * InEnum) const
```

AST · строки 2181–2201

```
2183 Если (!InEnum)
2185   Возвращает false
2189 Если (FPackageName::IsVersePackage(InEnum->GetPackage()->GetName()))
2191   Возвращает false
2194 Объявляет — static const FName VerseEnumName(TEXT("VerseEnum"));
2195 Если (IsTypeOfByName(InEnum, VerseEnumName))
2197   Возвращает false
2200 Возвращает !InEnum->HasAnyFlags(DisallowedFlags()) && InEnum->HasAllFlags(NeededFlags())
```

<a id="sym-728166"></a>

## FRigVMRegistry_NoLock::IsAllowedType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2203 · function

```
bool FRigVMRegistry_NoLock::IsAllowedType_NoLock(const UStruct * InStruct) const
```

AST · строки 2203–2255

```
2205 Если (!InStruct || InStruct->HasAnyFlags(DisallowedFlags()) || !InStruct->HasAllFlags(NeededFlags()))
2207   Возвращает false
2209 Если (InStruct->IsChildOf(FRigVMStruct::StaticStruct()) && !InStruct->IsChildOf(FRigVMTrait::StaticStruct()))
2212   Возвращает false
2214 Если (InStruct->IsChildOf(FRigVMDispatchFactory::StaticStruct()))
2216   Возвращает false
2220 Если (FPackageName::IsVersePackage(InStruct->GetPackage()->GetName()))
2222   Возвращает false
2225 Объявляет — static const FName VerseStructName(TEXT("VerseStruct"));
2226 Если (IsTypeOfByName(InStruct, VerseStructName))
2228   Возвращает false
2232 Если (InStruct->IsA<UUserDefinedStruct>())
2234   Возвращает true
2239 Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(InStruct))
2241   Если (AllowedStructs.Contains(ScriptStruct))
2243     Возвращает true
2247 Цикл — for (TFieldIterator<FProperty> It(InStruct); It; ++It)
2249   Если (!IsAllowedType_NoLock(*It))
2251     Возвращает false
2254 Возвращает true
```

<a id="sym-728167"></a>

## FRigVMRegistry_NoLock::IsAllowedType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2257 · function

```
bool FRigVMRegistry_NoLock::IsAllowedType_NoLock(const UClass * InClass) const
```

AST · строки 2257–2283

```
2259 Если (!InClass || InClass->HasAnyClassFlags(CLASS_Hidden))
2261   Возвращает false
2265 Если (!InClass->HasAnyClassFlags(CLASS_Native))
2267   Возвращает false
2271 Если (FPackageName::IsVersePackage(InClass->GetPackage()->GetName()))
2273   Возвращает false
2276 Объявляет — static const FName VerseClassName(TEXT("VerseClass"));
2277 Если (IsTypeOfByName(InClass, VerseClassName))
2279   Возвращает false
2282 Возвращает AllowedClasses.Contains(InClass)
```

<a id="sym-728168"></a>

## FRigVMRegistry_NoLock::IsTypeOfByName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2285 · function

```
bool FRigVMRegistry_NoLock::IsTypeOfByName(const UObject * InObject,const FName & InName)
```

AST · строки 2285–2303

```
2287 Если (!InObject || InName.IsNone())
2289   Возвращает false
2292 Объявляет — const UClass* Class = InObject->GetClass();
2293 Цикл с условием — while(Class)
2295   Если (Class->GetFName().IsEqual(InName, ENameCase::CaseSensitive))
2297     Возвращает true
2299   Записывает в Class значение Class->GetSuperClass()
2302 Возвращает false
```

<a id="sym-728169"></a>

## FRigVMRegistry_NoLock::Register_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2305 · function

```
void FRigVMRegistry_NoLock::Register_NoLock(const TCHAR * InName,FRigVMFunctionPtr InFunctionPtr,UScriptStruct * InStruct,const TArray<FRigVMFunctionArgument> & InArguments)
```

AST · строки 2305–2421

```
2307 Если (FindFunction_NoLock(InName) != nullptr)
2309   Завершает вызов без значения
2312 Ветка препроцессора — #if WITH_EDITOR
2313   Объявляет — FString StructureError;
2314   Если (!FRigVMStruct::ValidateStruct(InStruct, &StructureError))
2316     Вызывает UE_LOGF(LogRigVM, Error, "Failed to validate struct '%ls': %ls", *InStruct->GetName(), *StructureError)
2317     Завершает вызов без значения
2321 Объявляет — const FName FunctionName = InName;
2322 Объявляет — int32 FunctionIndex = Functions.Num();
2323 Если (const int32* ExistingFunctionIndex = PreviousFunctionNameToIndex.Find(FunctionName))
2325   Вызывает check(Functions.IsValidIndex(*ExistingFunctionIndex))
2326   Записывает в FunctionIndex значение *ExistingFunctionIndex
2329 Объявляет — const FRigVMFunction Function(InName, InFunctionPtr, InStruct, FunctionIndex, InArguments);
2330 Вызывает check(Function.Index == FunctionIndex)
2332 Если (FunctionIndex == Functions.Num())
2334   Вызывает Functions.AddElement(Function)
2336 Иначе
2338   Записывает в Functions[FunctionIndex] значение Function
2340 Записывает в Functions[FunctionIndex].OwnerRegistry значение this
2341 Вызывает FunctionNameToIndex.Add(FunctionName, FunctionIndex)
2343 Ветка препроцессора — #if !WITH_EDITOR
2346   Если (bIsGlobalRegistry && CVarRigVMEnableLocalizedRegistry.GetValueOnAnyThread() == true)
2348     Завершает вызов без значения
2353 Цикл — for (TFieldIterator<FProperty> It(InStruct); It; ++It)
2356   Операция — (void)FRigVMTemplateArgument::Make_NoLock(*It, ThisHandle)
2359 Ветка препроцессора — #if WITH_EDITOR
2361   Объявляет — FString TemplateMetadata;
2362   Если (InStruct->GetStringMetaDataHierarchical(TemplateNameMetaName, &TemplateMetadata))
2364     Объявляет — bool bIsDeprecated = InStruct->HasMetaData(FRigVMStruct::DeprecatedMetaName);
2365     Объявляет — TChunkedArray<FRigVMTemplate>& TemplateArray = (bIsDeprecated) ? DeprecatedTemplates : Templates;
2366     Объявляет — TMap<FName, int32>& NotationToIndex = (bIsDeprecated) ? DeprecatedTemplateNotationToIndex : TemplateNotationToIndex;
2368     Объявляет — FString MethodName;
2369     Если (FString(InName).Split(TEXT("::"), nullptr, &MethodName))
2371       Объявляет — const FString TemplateName = RigVMStringUtils::JoinStrings(TemplateMetadata, MethodName, TEXT("::"));
2372       Объявляет — FRigVMTemplate Template(InStruct, TemplateName, Function.Index, ThisHandle);
2373       Если (Template.IsValid())
2375         Записывает в Functions[Function.Index].PermutationIndex значение Template.NumPermutations_NoLock(ThisHandle) - 1
2377         Объявляет — bool bWasMerged = false;
2379         Объявляет — const int32* ExistingTemplateIndexPtr = NotationToIndex.Find(Template.GetNotation());
2380         Если (ExistingTemplateIndexPtr)
2382           Объявляет — FRigVMTemplate& ExistingTemplate = TemplateArray[*ExistingTemplateIndexPtr];
2383           Если (ExistingTemplate.Merge(Template, ThisHandle))
2385             Если (!bIsDeprecated)
2387               Записывает в Functions[Function.Index].TemplateIndex значение ExistingTemplate.Index
2388               Записывает в Functions[Function.Index].PermutationIndex значение ExistingTemplate.NumPermutations_NoLock(ThisHandle) - 1
2389               Ветка препроцессора — #if WITH_EDITOR
2390                 Объявляет — int32 MaxNumPermutations = 0;
2391                 Перебор — for(const FRigVMTemplateArgument& Argument : ExistingTemplate.Arguments)
2393                   Записывает в MaxNumPermutations значение FMath::Max(MaxNumPermutations, Argument.GetNumTypes_NoLock(ThisHandle))
2395                 Вызывает verify(MaxNumPermutations == ExistingTemplate.NumPermutations_NoLock(ThisHandle))
2398             Записывает в bWasMerged значение true
2402         Если (!bWasMerged)
2404           Записывает в Template.Index значение TemplateArray.Num()
2405           Если (!bIsDeprecated)
2407             Записывает в Functions[Function.Index].TemplateIndex значение Template.Index
2409           Вызывает TemplateArray.AddElement(Template)
2411           Если (ExistingTemplateIndexPtr == nullptr)
2413             Вызывает NotationToIndex.Add(Template.GetNotation(), Template.Index)
```

<a id="sym-728170"></a>

## FRigVMRegistry_NoLock::RegisterCompiledInStruct_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2423 · function

```
void FRigVMRegistry_NoLock::RegisterCompiledInStruct_NoLock(UScriptStruct * InStruct,TConstArrayView<FRigVMCompiledInFunction> InFunctions)
```

AST · строки 2423–2438

```
2425 Вызывает check(InStruct)
2426 Перебор — for (const FRigVMCompiledInFunction& Function : InFunctions)
2429   Если (Function.Function != nullptr)
2431     Вызывает Register_NoLock(Function.MethodName, Function.Function, InStruct, TArray<FRigVMFunctionArgument>(Function.Parameters))
2433   Иначе
2435     Вызывает RegisterPredicate_NoLock(InStruct, Function.MethodName, TArray<FRigVMFunctionArgument>(Function.Parameters))
```

<a id="sym-728171"></a>

## FRigVMRegistry_NoLock::RemoveFunction_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2440 · function

```
bool FRigVMRegistry_NoLock::RemoveFunction_NoLock(int32 InFunctionIndex)
```

AST · строки 2440–2455

```
2442 Вызывает check(Functions.IsValidIndex(InFunctionIndex))
2444 Если (!Functions[InFunctionIndex].IsValid())
2446   Возвращает false
2449 Объявляет — const FName PermutationName = *Functions[InFunctionIndex].GetName();
2450 Вызывает FunctionNameToIndex.Remove(PermutationName)
2451 Записывает в PreviousFunctionNameToIndex.FindOrAdd(PermutationName, INDEX_NONE) значение InFunctionIndex
2452 Записывает в Functions[InFunctionIndex] значение FRigVMFunction()
2454 Возвращает true
```

<a id="sym-728172"></a>

## FRigVMRegistry_NoLock::RegisterFactory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2457 · function

```
const FRigVMDispatchFactory * FRigVMRegistry_NoLock::RegisterFactory_NoLock(UScriptStruct * InFactoryStruct,const TArray<FRigVMTemplateArgumentInfo> & InArgumentInfos)
```

AST · строки 2457–2493

```
2459 Вызывает check(InFactoryStruct)
2460 Вызывает check(InFactoryStruct != FRigVMDispatchFactory::StaticStruct())
2461 Вызывает check(InFactoryStruct->IsChildOf(FRigVMDispatchFactory::StaticStruct()))
2464 Если (const FRigVMDispatchFactory* const* ExistingFactory = FactoryStructToFactory.Find(InFactoryStruct))
2466   Возвращает *ExistingFactory
2469 Ветка препроцессора — #if WITH_EDITOR
2470   Если (InFactoryStruct->HasMetaData(TEXT("Abstract")))
2472     Возвращает nullptr
2476 Объявляет — FRigVMDispatchFactory* Factory = (FRigVMDispatchFactory*)FMemory::Malloc(InFactoryStruct->GetStructureSize());
2477 Вызывает InFactoryStruct->InitializeStruct(Factory, 1)
2478 Записывает в Factory->FactoryScriptStruct значение InFactoryStruct
2479 Записывает в Factory->FactoryIndex значение Factories.Add(Factory)
2480 Записывает в Factory->FactoryName значение FRigVMDispatchFactory::GetFactoryName(InFactoryStruct)
2481 Записывает в Factory->FactoryNameString значение Factory->FactoryName.ToString()
2482 Записывает в Factory->OwnerRegistry значение this
2483 Вызывает FactoryNameToFactory.Add(Factory->FactoryName, Factory)
2484 Вызывает FactoryStructToFactory.Add(InFactoryStruct, Factory)
2485 Вызывает Factory->RegisterDependencyTypes_NoLock(ThisHandle)
2487 Если (!InArgumentInfos.IsEmpty())
2489   Вызывает Factory->CreateTemplateForArgumentInfos_NoLock(InArgumentInfos, ThisHandle)
2492 Возвращает Factory
```

<a id="sym-728173"></a>

## FRigVMRegistry_NoLock::RemoveFactory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2495 · function

```
bool FRigVMRegistry_NoLock::RemoveFactory_NoLock(UScriptStruct * InFactoryStruct)
```

AST · строки 2495–2524

```
2497 Объявляет — const int32 FactoryIndex = Factories.IndexOfByPredicate([InFactoryStruct](const FRigVMDispatchFactory* Factory) -> bool { return Factory->GetScriptStruct() == InFactoryStruct; });
2502 Если (FactoryIndex == INDEX_NONE)
2504   Возвращает false
2507 Вызывает check(Factories.IsValidIndex(FactoryIndex))
2509 Объявляет — const int32 TemplateIndex = Factories[FactoryIndex]->GetTemplate_NoLock(ThisHandle)->Index;
2511 Если (!RemoveTemplate_NoLock(TemplateIndex))
2513   Возвращает false
2516 Объявляет — const FName FactoryName = Factories[FactoryIndex]->GetFactoryName();
2517 Вызывает InFactoryStruct->DestroyStruct(Factories[FactoryIndex], 1)
2518 Вызывает FMemory::Free(Factories[FactoryIndex])
2520 Вызывает Factories.RemoveAt(FactoryIndex)
2521 Вызывает FactoryNameToFactory.Remove(FactoryName)
2522 Вызывает FactoryStructToFactory.Remove(InFactoryStruct)
2523 Возвращает true
```

<a id="sym-728174"></a>

## FRigVMRegistry_NoLock::RemoveFactory_NoLock::__anonec3bd7070a02

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2498 · function

```
bool FRigVMRegistry_NoLock::RemoveFactory_NoLock::__anonec3bd7070a02(const FRigVMDispatchFactory* Factory)
```

Лямбда AST · строки 2498–2500

```
2497 Захват лямбды — [InFactoryStruct]
2499 Возвращает Factory->GetScriptStruct() == InFactoryStruct
```

<a id="sym-728175"></a>

## FRigVMRegistry_NoLock::RemoveTemplate_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2526 · function

```
bool FRigVMRegistry_NoLock::RemoveTemplate_NoLock(int32 InTemplateIndex)
```

AST · строки 2526–2554

```
2528 Вызывает check(Templates.IsValidIndex(InTemplateIndex))
2530 Если (!Templates[InTemplateIndex].IsValid())
2532   Возвращает false
2535 Перебор — for (const int32& FunctionIndex : Templates[InTemplateIndex].Permutations)
2537   Если (FunctionIndex == INDEX_NONE)
2539     Переходит к следующей итерации — continue;
2541   Если (!RemoveFunction_NoLock(FunctionIndex))
2543     Возвращает false
2547 Объявляет — const FName Notation = Templates[InTemplateIndex].GetNotation();
2548 Вызывает TemplateNotationToIndex.Remove(Notation)
2549 Записывает в PreviousTemplateNotationToIndex.FindOrAdd(Notation, INDEX_NONE) значение InTemplateIndex
2550 Записывает в Templates[InTemplateIndex] значение FRigVMTemplate()
2552 Возвращает true
```

<a id="sym-728176"></a>

## FRigVMRegistry_NoLock::RegisterPredicate_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2556 · function

```
void FRigVMRegistry_NoLock::RegisterPredicate_NoLock(UScriptStruct * InStruct,const TCHAR * InName,const TArray<FRigVMFunctionArgument> & InArguments)
```

AST · строки 2556–2580

```
2558 Ветка препроцессора — #if !WITH_EDITOR
2561   Если (bIsGlobalRegistry && CVarRigVMEnableLocalizedRegistry.GetValueOnAnyThread() == true)
2563     Завершает вызов без значения
2568 Объявляет — TArray<FRigVMFunction>& Predicates = StructNameToPredicates.FindOrAdd(InStruct->GetFName());
2569 Если (Predicates.ContainsByPredicate([InName](const FRigVMFunction& Predicate) { return Predicate.Name == InName; }))
2575   Завершает вызов без значения
2578 Объявляет — FRigVMFunction Function(InName, nullptr, InStruct, Predicates.Num(), InArguments);
2579 Вызывает Predicates.Add(Function)
```

<a id="sym-728177"></a>

## FRigVMRegistry_NoLock::RegisterPredicate_NoLock::__anonec3bd7070b02

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2570 · function

```
FRigVMRegistry_NoLock::RegisterPredicate_NoLock::__anonec3bd7070b02(const FRigVMFunction& Predicate)
```

Лямбда AST · строки 2570–2572

```
2569 Захват лямбды — [InName]
2571 Возвращает Predicate.Name == InName
```

<a id="sym-728178"></a>

## FRigVMRegistry_NoLock::RegisterObjectTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2582 · function

```
void FRigVMRegistry_NoLock::RegisterObjectTypes_NoLock(TConstArrayView<TPair<UClass *,ERegisterObjectOperation>> InClasses)
```

AST · строки 2582–2622

```
2584 Перебор — for (TPair<UClass*, ERegisterObjectOperation> ClassOpPair : InClasses)
2586   Объявляет — UClass* Class = ClassOpPair.Key;
2587   Объявляет — ERegisterObjectOperation Operation = ClassOpPair.Value;
2590   Если (Class->HasAnyClassFlags(CLASS_Native))
2592     Выбор ветви — switch (Operation)
2594       Ветка ERegisterObjectOperation::Class
2595         Вызывает AllowedClasses.Add(Class)
2596         Выходит из ближайшего цикла или switch — break;
2597       Ветка ERegisterObjectOperation::ClassAndParents
2600         Тело цикла — do
2602           Вызывает AllowedClasses.Add(Class)
2603           Записывает в Class значение Class->GetSuperClass()
2600         Условие продолжения — (Class)
2605         Выходит из ближайшего цикла или switch — break;
2607       Ветка ERegisterObjectOperation::ClassAndChildren
2610         Объявляет — TArray<UClass*> DerivedClasses({ Class });
2611         Вызывает GetDerivedClasses(Class, DerivedClasses, /*bRecursive=*/true)
2612         Перебор — for (UClass* DerivedClass : DerivedClasses)
2614           Вызывает AllowedClasses.Add(DerivedClass)
2616         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-728179"></a>

## FRigVMRegistry_NoLock::RegisterStructTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2624 · function

```
void FRigVMRegistry_NoLock::RegisterStructTypes_NoLock(TConstArrayView<UScriptStruct * > InStructs)
```

AST · строки 2624–2633

```
2626 Перебор — for (UScriptStruct* Struct : InStructs)
2628   Если (!Struct->IsA<UUserDefinedStruct>())
2630     Вызывает AllowedStructs.Add(Struct)
```

<a id="sym-728180"></a>

## FRigVMRegistry_NoLock::FindFunction_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2635 · function

```
const FRigVMFunction * FRigVMRegistry_NoLock::FindFunction_NoLock(const TCHAR * InName,const FRigVMUserDefinedTypeResolver & InTypeResolver) const
```

AST · строки 2635–2713

```
2638 Если (const int32* FunctionIndexPtr = FunctionNameToIndex.Find(InName))
2640   Возвращает &Functions[*FunctionIndexPtr]
2644 Объявляет — const FString NameString(InName);
2645 Объявляет — FString StructOrFactoryName, SuffixString;
2646 Если (NameString.Split(TEXT("::"), &StructOrFactoryName, &SuffixString))
2649   Если (const FRigVMDispatchFactory* Factory = FindDispatchFactory_NoLock(*StructOrFactoryName))
2651     Если (const FRigVMTemplate* Template = Factory->GetTemplate_NoLock(ThisHandle))
2653       Объявляет — const FRigVMTemplateTypeMap ArgumentTypes = Template->GetArgumentTypesFromString_NoLock(SuffixString, &InTypeResolver, ThisHandle);
2654       Если (ArgumentTypes.Num() == Template->NumArguments())
2656         Объявляет — const int32 PermutationIndex = Template->FindPermutation_NoLock(ArgumentTypes, ThisHandle);
2657         Если (PermutationIndex != INDEX_NONE)
2659           Возвращает ((FRigVMTemplate*)Template)->GetOrCreatePermutation_NoLock(PermutationIndex, ThisHandle)
2668 Если (!StructOrFactoryName.IsEmpty())
2670   Объявляет — static const FString StructPrefix = TEXT("F");
2671   Объявляет — const bool bIsDispatchFactory = StructOrFactoryName.StartsWith(FRigVMDispatchFactory::DispatchPrefix, ESearchCase::CaseSensitive);
2672   Если (bIsDispatchFactory)
2674     Записывает в StructOrFactoryName значение StructOrFactoryName.Mid(FCString::Strlen(FRigVMDispatchFactory::DispatchPrefix))
2676   Иначе
2676     Если (StructOrFactoryName.StartsWith(StructPrefix, ESearchCase::CaseSensitive))
2678       Записывает в StructOrFactoryName значение StructOrFactoryName.Mid(StructPrefix.Len())
2681   Объявляет — const FCoreRedirectObjectName OldObjectName(StructOrFactoryName);
2682   Объявляет — TArray<const FCoreRedirect*> Redirects;
2683   Если (FCoreRedirects::GetMatchingRedirects(ECoreRedirectFlags::Type_Struct, OldObjectName, Redirects, ECoreRedirectMatchFlags::AllowPartialMatch))
2685     Перебор — for(const FCoreRedirect* Redirect : Redirects)
2687       Объявляет — FString NewStructOrFactoryName = Redirect->NewName.ObjectName.ToString();
2690       Если (NewStructOrFactoryName != StructOrFactoryName)
2692         Если (bIsDispatchFactory)
2694           Записывает в NewStructOrFactoryName значение FRigVMDispatchFactory::DispatchPrefix + NewStructOrFactoryName
2696         Иначе
2698           Записывает в NewStructOrFactoryName значение StructPrefix + NewStructOrFactoryName
2700         Объявляет — const FRigVMFunction* RedirectedFunction = FindFunction_NoLock(*(NewStructOrFactoryName + TEXT("::") + SuffixString), InTypeResolver);
2701         Если (RedirectedFunction)
2703           Объявляет — FRigVMRegistry_NoLock* MutableRegistry = const_cast<FRigVMRegistry_NoLock*>(this);
2704           Вызывает MutableRegistry->FunctionNameToIndex.Add(InName, RedirectedFunction->Index)
2705           Возвращает RedirectedFunction
2712 Возвращает nullptr
```

<a id="sym-728181"></a>

## FRigVMRegistry_NoLock::FindFunction_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2715 · function

```
const FRigVMFunction * FRigVMRegistry_NoLock::FindFunction_NoLock(UScriptStruct * InStruct,const TCHAR * InName,const FRigVMUserDefinedTypeResolver & InResolvalInfo) const
```

AST · строки 2715–2722

```
2717 Вызывает check(InStruct)
2718 Вызывает check(InName)
2720 Объявляет — const FString FunctionName = RigVMStringUtils::JoinStrings(InStruct->GetStructCPPName(), InName, TEXT("::"));
2721 Возвращает FindFunction_NoLock(*FunctionName, InResolvalInfo)
```

<a id="sym-728182"></a>

## FRigVMRegistry_NoLock::GetFunctions_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2724 · function

```
const TChunkedArray<FRigVMFunction> & FRigVMRegistry_NoLock::GetFunctions_NoLock() const
```

Границы Ctags · строки 2724–2727

```
2726 Возвращает Functions
```

<a id="sym-728183"></a>

## FRigVMRegistry_NoLock::FindTemplate_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2729 · function

```
const FRigVMTemplate * FRigVMRegistry_NoLock::FindTemplate_NoLock(const FName & InNotation,bool bIncludeDeprecated,bool bRemapToCoreDispatch) const
```

AST · строки 2729–2847

```
2731 Если (InNotation.IsNone())
2733   Возвращает nullptr
2736 Если (const int32* TemplateIndexPtr = TemplateNotationToIndex.Find(InNotation))
2738   Объявляет — const FRigVMTemplate* Template = &Templates[*TemplateIndexPtr];
2739   Если (!Template->IsValid())
2741     Возвращает nullptr
2743   Возвращает Template
2746 Объявляет — const FString NotationString(InNotation.ToString());
2747 Объявляет — FString FactoryName, ArgumentsString;
2748 Если (NotationString.Split(TEXT("("), &FactoryName, &ArgumentsString))
2750   Объявляет — FRigVMRegistry_NoLock* MutableThis = const_cast<FRigVMRegistry_NoLock*>(this);
2753   Объявляет — static const TMap<FString, FString> CoreDispatchMap = { { TEXT("Equals::Execute"), MutableThis->FindOrAddDispatchFactory_NoLock<FRigVMDispatch_CoreEquals>()->GetFactoryName().ToString() }, { TEXT("NotEquals::Execute"), MutableThis->FindOrAddDispatchFactory_NoLock<FRigVMDispatch_CoreNotEquals>()->GetFactoryName().ToString() }, };
2765   Если (bRemapToCoreDispatch)
2767     Если (const FString* RemappedDispatch = CoreDispatchMap.Find(FactoryName))
2769       Записывает в FactoryName значение *RemappedDispatch
2773   Если (const FRigVMDispatchFactory* Factory = FindDispatchFactory_NoLock(*FactoryName))
2775     Возвращает Factory->GetTemplate_NoLock(ThisHandle)
2779 Если (bIncludeDeprecated)
2781   Если (const int32* TemplateIndexPtr = DeprecatedTemplateNotationToIndex.Find(InNotation))
2783     Возвращает &DeprecatedTemplates[*TemplateIndexPtr]
2787 Объявляет — const FString OriginalNotation = InNotation.ToString();
2790 Ветка препроцессора — #if WITH_EDITOR
2791   Если (OriginalNotation.StartsWith(FRigVMDispatchFactory::DispatchPrefix))
2793     Объявляет — static const int32 PrefixLen = FCString::Strlen(FRigVMDispatchFactory::DispatchPrefix);
2794     Объявляет — const int32 BraceIndex = OriginalNotation.Find(TEXT("("));
2795     Объявляет — const FString OriginalDispatchFactoryName = OriginalNotation.Mid(PrefixLen, BraceIndex - PrefixLen);
2797     Объявляет — const FCoreRedirectObjectName OldObjectName(OriginalDispatchFactoryName);
2798     Объявляет — TArray<const FCoreRedirect*> Redirects;
2799     Если (FCoreRedirects::GetMatchingRedirects(ECoreRedirectFlags::Type_Struct, OldObjectName, Redirects, ECoreRedirectMatchFlags::AllowPartialMatch))
2801       Перебор — for(const FCoreRedirect* Redirect : Redirects)
2803         Объявляет — const FString NewDispatchFactoryName = FRigVMDispatchFactory::DispatchPrefix + Redirect->NewName.ObjectName.ToString();
2804         Если (const FRigVMDispatchFactory* NewDispatchFactory = FindDispatchFactory_NoLock(*NewDispatchFactoryName))
2806           Возвращает NewDispatchFactory->GetTemplate_NoLock(ThisHandle)
2815 Объявляет — FString SanitizedNotation = OriginalNotation;
2817 Объявляет — static const TArray<TPair<FString, FString>> ExecuteContextArgs = { { TEXT("FRigUnit_SequenceExecution::Execute(in ExecuteContext,out A,out B,out C,out D)"), TEXT("FRigUnit_SequenceExecution::Execute()") }, { TEXT("FRigUnit_SequenceAggregate::Execute(in ExecuteContext,out A,out B)"), TEXT("FRigUnit_SequenceAggregate::Execute()") }, { TEXT(",io ExecuteContext"), TEXT("") }, { TEXT("io ExecuteContext,"), TEXT("") }, { TEXT("(io ExecuteContext)"), TEXT("()") }, { TEXT(",out ExecuteContext"), TEXT("") }, { TEXT("out ExecuteContext,"), TEXT("") }, { TEXT("(out ExecuteContext)"), TEXT("()") }, { TEXT(",out Completed"), TEXT("") }, { TEXT("out Completed,"), TEXT("") }, { TEXT("(out Completed)"), TEXT("()") }, };
2831 Цикл — for(int32 Index = 0; Index < ExecuteContextArgs.Num(); Index++)
2833   Объявляет — const TPair<FString, FString>& Pair = ExecuteContextArgs[Index];
2834   Если (SanitizedNotation.Contains(Pair.Key))
2836     Записывает в SanitizedNotation значение SanitizedNotation.Replace(*Pair.Key, *Pair.Value)
2840 Если (SanitizedNotation != OriginalNotation)
2842   Возвращает FindTemplate_NoLock(*SanitizedNotation, bIncludeDeprecated)
2846 Возвращает nullptr
```

<a id="sym-728184"></a>

## FRigVMRegistry_NoLock::GetTemplates_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2849 · function

```
const TChunkedArray<FRigVMTemplate> & FRigVMRegistry_NoLock::GetTemplates_NoLock() const
```

Границы Ctags · строки 2849–2852

```
2851 Возвращает Templates
```

<a id="sym-728185"></a>

## FRigVMRegistry_NoLock::GetOrAddTemplateFromArguments_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2854 · function

```
const FRigVMTemplate * FRigVMRegistry_NoLock::GetOrAddTemplateFromArguments_NoLock(const FName & InName,const TArray<FRigVMTemplateArgumentInfo> & InInfos,const FRigVMTemplateDelegates & InDelegates)
```

AST · строки 2854–2865

```
2858 Объявляет — const FName Notation = FRigVMTemplateArgumentInfo::ComputeTemplateNotation(InName, InInfos);
2859 Если (const FRigVMTemplate* ExistingTemplate = FindTemplate_NoLock(Notation))
2861   Возвращает ExistingTemplate
2864 Возвращает AddTemplateFromArguments_NoLock(InName, InInfos, InDelegates)
```

<a id="sym-728186"></a>

## FRigVMRegistry_NoLock::AddTemplateFromArguments_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 2867 · function

```
const FRigVMTemplate * FRigVMRegistry_NoLock::AddTemplateFromArguments_NoLock(const FName & InName,const TArray<FRigVMTemplateArgumentInfo> & InInfos,const FRigVMTemplateDelegates & InDelegates)
```

AST · строки 2867–3031

```
2870 Объявляет — int32 NumPermutations = 0;
2871 Объявляет — FRigVMTemplate Template(InName, InInfos, ThisHandle);
2872 Перебор — for(const FRigVMTemplateArgument& Argument : Template.Arguments)
2874   Объявляет — const int32 NumIndices = Argument.GetNumTypes_NoLock(ThisHandle);
2875   Если (!Argument.IsSingleton_NoLock({}, ThisHandle) && NumPermutations > 1)
2877     Если (NumIndices != NumPermutations)
2879       Вызывает UE_LOGF(LogRigVM, Error, "Failed to add template '%ls' since the arguments' types counts don't match.", *InName.ToString())
2880       Возвращает nullptr
2883   Записывает в NumPermutations значение FMath::Max(NumPermutations, NumIndices)
2887 Перебор — for(FRigVMTemplateArgument& Argument : Template.Arguments)
2889   Объявляет — const int32 NumTypes = Argument.GetNumTypes_NoLock(ThisHandle);
2890   Если (NumTypes == 1)
2892     Объявляет — const TRigVMTypeIndex FirstTypeIndex = Argument.GetTypeIndex_NoLock(0, ThisHandle);
2893     Если (IsWildCardType_NoLock(FirstTypeIndex))
2895       Ветка препроцессора — #if WITH_EDITOR
2896         Вызывает Argument.InvalidatePermutations(FirstTypeIndex)
2898       Если (IsArrayType_NoLock(FirstTypeIndex))
2900         Вызывает Argument.TypeCategories.Add(FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue)
2902       Иначе
2904         Вызывает Argument.TypeCategories.Add(FRigVMTemplateArgument::ETypeCategory_SingleAnyValue)
2906       Записывает в Argument.bUseCategories значение true
2907       Вызывает Argument.TypeIndices.Reset()
2909       Записывает в NumPermutations значение FMath::Max(NumPermutations, Argument.GetNumTypes_NoLock(ThisHandle))
2921 Объявляет — TArray<FRigVMTypeCacheScope_NoLock> TypeCaches;
2922 Если (!Template.Arguments.IsEmpty())
2931   Объявляет — const int32 NumArguments = Template.Arguments.Num();
2932   Вызывает TypeCaches.SetNum(NumArguments)
2934   Объявляет — bool bAnyArgumentWithZeroTypes = false;
2935   Цикл — for(int32 ArgIndex = 0; ArgIndex < NumArguments; ArgIndex++)
2937     Операция — (void)TypeCaches[ArgIndex].UpdateIfRequired(ThisHandle, Template.Arguments[ArgIndex])
2938     Записывает в bAnyArgumentWithZeroTypes значение bAnyArgumentWithZeroTypes || TypeCaches[ArgIndex].GetNumTypes_NoLock() == 0
2992 Ветка препроцессора — #if WITH_EDITOR
2993   Перебор — for(FRigVMTemplateArgument& Argument : Template.Arguments)
2995     Вызывает Argument.UpdateTypeToPermutationsSlow(ThisHandle)
2999 Вызывает Template.Permutations.Init(INDEX_NONE, NumPermutations)
3000 Вызывает Template.RecomputeTypesHashToPermutations(TypeCaches, ThisHandle)
3002 Объявляет — int32 TemplateIndex = Templates.Num();
3003 Объявляет — const FName Notation = Template.GetNotation();
3004 Если (const int32* ExistingTemplateIndex = PreviousTemplateNotationToIndex.Find(Notation))
3006   Записывает в TemplateIndex значение *ExistingTemplateIndex
3009 Если (TemplateIndex == Templates.Num())
3011   Вызывает Templates.AddElement(Template)
3013 Иначе
3015   Записывает в Templates[TemplateIndex] значение Template
3017 Записывает в Templates[TemplateIndex].Index значение TemplateIndex
3018 Записывает в Templates[TemplateIndex].OwnerRegistry значение this
3019 Записывает в Templates[TemplateIndex].Delegates значение InDelegates
3020 Вызывает TemplateNotationToIndex.Add(Notation, TemplateIndex)
3022 Цикл — for(int32 ArgumentIndex=0; ArgumentIndex < Templates[TemplateIndex].Arguments.Num(); ArgumentIndex++)
3024   Перебор — for(const FRigVMTemplateArgument::ETypeCategory& ArgumentTypeCategory : Templates[TemplateIndex].Arguments[ArgumentIndex].TypeCategories)
3026     Вызывает TemplatesPerCategory.FindChecked(ArgumentTypeCategory).AddUnique(TemplateIndex)
3030 Возвращает &Templates[TemplateIndex]
```

<a id="sym-728187"></a>

## FRigVMRegistry_NoLock::FindDispatchFactory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 3033 · function

```
FRigVMDispatchFactory * FRigVMRegistry_NoLock::FindDispatchFactory_NoLock(const FName & InFactoryName) const
```

AST · строки 3033–3072

```
3035 Если (FRigVMDispatchFactory* const* ExistingFactory = FactoryNameToFactory.Find(InFactoryName))
3037   Возвращает *ExistingFactory
3040 Если (bIsGlobalRegistry)
3042   Если (InFactoryName.ToString().StartsWith(FRigVMDispatchFactory::DispatchPrefix))
3044     Объявляет — FRigVMDispatchFactory* FoundFactory = nullptr;
3047     Цикл — for (TObjectIterator<UScriptStruct> ScriptStructIt; ScriptStructIt; ++ScriptStructIt)
3049       Объявляет — static const UScriptStruct* SuperStruct = FRigVMDispatchFactory::StaticStruct();
3051       Объявляет — UScriptStruct* FactoryStruct = *ScriptStructIt;
3052       Если ((FactoryStruct == SuperStruct) || !FactoryStruct->IsChildOf(SuperStruct))
3054         Переходит к следующей итерации — continue;
3058       Объявляет — FRigVMRegistry_NoLock* MutableThis = const_cast<FRigVMRegistry_NoLock*>(this);
3059       Объявляет — FRigVMDispatchFactory* Factory = const_cast<FRigVMDispatchFactory*>(MutableThis->RegisterFactory_NoLock(FactoryStruct));
3061       Если (Factory && !FoundFactory && Factory->GetFactoryName().IsEqual(InFactoryName, ENameCase::IgnoreCase))
3063         Записывает в FoundFactory значение Factory
3067     Возвращает FoundFactory
3071 Возвращает nullptr
```

<a id="sym-728188"></a>

## FRigVMRegistry_NoLock::FindOrAddDispatchFactory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 3074 · function

```
FRigVMDispatchFactory * FRigVMRegistry_NoLock::FindOrAddDispatchFactory_NoLock(UScriptStruct * InFactoryStruct)
```

AST · строки 3074–3077

```
3076 Возвращает const_cast<FRigVMDispatchFactory*>(RegisterFactory_NoLock(InFactoryStruct))
```

<a id="sym-728189"></a>

## FRigVMRegistry_NoLock::FindOrAddSingletonDispatchFunction_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 3079 · function

```
FString FRigVMRegistry_NoLock::FindOrAddSingletonDispatchFunction_NoLock(UScriptStruct * InFactoryStruct)
```

AST · строки 3079–3099

```
3081 Если (const FRigVMDispatchFactory* Factory = FindOrAddDispatchFactory_NoLock(InFactoryStruct))
3083   Если (Factory->IsSingleton())
3085     Если (const FRigVMTemplate* Template = Factory->GetTemplate_NoLock(ThisHandle))
3089       Объявляет — const FRigVMTemplateTypeMap TypesForPrimaryPermutation = Template->GetTypesForPermutation_NoLock(0, ThisHandle);
3090       Объявляет — const FString Name = Factory->GetPermutationName_NoLock(TypesForPrimaryPermutation, ThisHandle);
3091       Если (const FRigVMFunction* Function = FindFunction_NoLock(*Name))
3093         Возвращает Function->Name
3098 Возвращает FString()
```

<a id="sym-728190"></a>

## FRigVMRegistry_NoLock::GetFactories_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 3101 · function

```
const TArray<FRigVMDispatchFactory * > & FRigVMRegistry_NoLock::GetFactories_NoLock() const
```

Границы Ctags · строки 3101–3103

```
3102 Возвращает Factories
```

<a id="sym-728191"></a>

## FRigVMRegistry_NoLock::GetPredicatesForStruct_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 3105 · function

```
const TArray<FRigVMFunction> * FRigVMRegistry_NoLock::GetPredicatesForStruct_NoLock(const FName & InStructName) const
```

Возвращает результат StructNameToPredicates.Find с аргументами InStructName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3105–3108

```
3107 Возвращает StructNameToPredicates.Find(InStructName)
```

<a id="sym-728192"></a>

## FRigVMRegistry_RWLock::FRigVMRegistry_RWLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 3110 · function

```
FRigVMRegistry_RWLock::FRigVMRegistry_RWLock(bool bInIsGlobalRegistry)
```

AST · строки 3110–3115

```
3111 Инициализирует — : FRigVMRegistry_NoLock(bInIsGlobalRegistry)
3113 Объявляет — FRigVMRegistryWriteLock WriteLock(*this);
3114 Вызывает Initialize_NoLock()
```

<a id="sym-728193"></a>

## FRigVMRegistry_RWLock::Initialize_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 3117 · function

```
void FRigVMRegistry_RWLock::Initialize_NoLock()
```

AST · строки 3117–3135

```
3119 Вызывает FRigVMRegistry_NoLock::InitializeBaseTypes_NoLock()
3121 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
3122 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddRaw(this, &FRigVMRegistry_RWLock::OnAssetRemoved)
3123 Вызывает AssetRegistryModule.Get().OnAssetRenamed().AddRaw(this, &FRigVMRegistry_RWLock::OnAssetRenamed)
3125 Если (bIsGlobalRegistry)
3127   Вызывает IPluginManager::Get().OnNewPluginMounted().AddRaw(this, &FRigVMRegistry_RWLock::OnPluginLoaded)
3128   Вызывает IPluginManager::Get().OnPluginUnmounted().AddRaw(this, &FRigVMRegistry_RWLock::OnPluginUnloaded)
3129   Вызывает FModuleManager::Get().OnModulesUnloaded().AddRaw(this, &FRigVMRegistry_RWLock::OnModulesUnloaded)
3132 Вызывает UE::Anim::AttributeTypes::GetOnAttributeTypesChanged().AddRaw(this, &FRigVMRegistry_RWLock::OnAnimationAttributeTypesChanged)
3134 Вызывает FCoreDelegates::CleanupUnloadingObjects.AddRaw(this, &FRigVMRegistry_RWLock::OnCleanupUnloadingObjects)
```

<a id="sym-728194"></a>

## FRigVMRegistry_RWLock::EnsureLocked

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistry.cpp, строка 3137 · function

```
void FRigVMRegistry_RWLock::EnsureLocked(ELockType InLockType)
```

AST с фрагментами · строки 3137–3171

```
3139 Вызывает check(InLockType != LockType_Invalid)
3141 Объявляет — const FRigVMRegistry_RWLock& Registry = Get();
3142 Объявляет — ELockType CurrentLockType = LockType_Invalid;
3144 Операция — UE_AUTORTFM_OPEN { CurrentLockType = Registry.LockType.load(); }
3149 Выбор ветви — switch (InLockType)
3151   Ветка LockType_Read
3153     Вызывает ensureMsgf( (CurrentLockType == LockType_Read) || (CurrentLockType == LockType_Write), TEXT("The Registry is not locked for reading yet - access to the NoLock registry is only possible after locking the RWLock registry (by using its public API calls)."))
3157     Выходит из ближайшего цикла или switch — break;
3159   Ветка LockType_Write
3161     Вызывает ensureMsgf( (CurrentLockType == LockType_Write), TEXT("The Registry is not locked for writing yet - access to the NoLock registry is only possible after locking the RWLock registry (by using its public API calls)."))
3164     Выходит из ближайшего цикла или switch — break;
3166   Ветка default
3168     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-728195"></a>

## FRigVMRegistryHandle::FRigVMRegistryHandle

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistryHandle.cpp, строка 6 · function

```
FRigVMRegistryHandle::FRigVMRegistryHandle(const FRigVMRegistry_NoLock * InRegistry)
```

AST · строки 6–9

```
7 Инициализирует — : Registry(const_cast<FRigVMRegistry_NoLock*>(InRegistry))
8 Пустое тело функции.
```

<a id="sym-728196"></a>

## FRigVMRegistryHandle::FRigVMRegistryHandle

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistryHandle.cpp, строка 11 · function

```
FRigVMRegistryHandle::FRigVMRegistryHandle()
```

AST · строки 11–14

```
12 Инициализирует — : Registry(nullptr)
13 Пустое тело функции.
```

<a id="sym-728197"></a>

## FRigVMRegistryHandle::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistryHandle.cpp, строка 16 · function

```
bool FRigVMRegistryHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Registry и правого операнда nullptr.

AST · строки 16–19

```
18 Возвращает Registry != nullptr
```

<a id="sym-728198"></a>

## FRigVMRegistryHandle::operator ->

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistryHandle.cpp, строка 21 · function

```
FRigVMRegistry_NoLock * FRigVMRegistryHandle::operator ->()
```

AST · строки 21–24

```
23 Возвращает Registry
```

<a id="sym-728199"></a>

## FRigVMRegistryHandle::operator ->

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistryHandle.cpp, строка 26 · function

```
const FRigVMRegistry_NoLock * FRigVMRegistryHandle::operator ->() const
```

AST · строки 26–29

```
28 Возвращает Registry
```

<a id="sym-728200"></a>

## FRigVMRegistryHandle::GetRegistry

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistryHandle.cpp, строка 31 · function

```
FRigVMRegistry_NoLock * FRigVMRegistryHandle::GetRegistry()
```

AST · строки 31–34

```
33 Возвращает Registry
```

<a id="sym-728201"></a>

## FRigVMRegistryHandle::GetRegistry

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMRegistryHandle.cpp, строка 36 · function

```
const FRigVMRegistry_NoLock * FRigVMRegistryHandle::GetRegistry() const
```

AST · строки 36–39

```
38 Возвращает Registry
```

<a id="sym-728202"></a>

## FRigVMUnitNodeCreatedContext::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 13 · function

```
bool FRigVMUnitNodeCreatedContext::IsValid() const
```

AST · строки 13–19

```
15 Возвращает Reason != ERigVMNodeCreatedReason::Unknown && AllExternalVariablesDelegate.IsBound() && CreateExternalVariableDelegate.IsBound() && BindPinToExternalVariableDelegate.IsBound()
```

<a id="sym-728203"></a>

## FRigVMUnitNodeCreatedContext::GetExternalVariables

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 21 · function

```
TArray<FRigVMExternalVariable> FRigVMUnitNodeCreatedContext::GetExternalVariables() const
```

AST · строки 21–31

```
23 Объявляет — TArray<FRigVMExternalVariable> ExternalVariables;
25 Если (AllExternalVariablesDelegate.IsBound())
27   Записывает в ExternalVariables значение AllExternalVariablesDelegate.Execute()
30 Возвращает ExternalVariables
```

<a id="sym-728204"></a>

## FRigVMUnitNodeCreatedContext::AddExternalVariable

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 33 · function

```
FName FRigVMUnitNodeCreatedContext::AddExternalVariable(const FRigVMExternalVariable & InVariableToCreate,FString InDefaultValue)
```

AST · строки 33–40

```
35 Если (CreateExternalVariableDelegate.IsBound())
37   Возвращает CreateExternalVariableDelegate.Execute(InVariableToCreate, InDefaultValue)
39 Возвращает NAME_None
```

<a id="sym-728205"></a>

## FRigVMUnitNodeCreatedContext::BindPinToExternalVariable

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 42 · function

```
bool FRigVMUnitNodeCreatedContext::BindPinToExternalVariable(FString InPinPath,FString InVariablePath)
```

AST · строки 42–50

```
44 Если (BindPinToExternalVariableDelegate.IsBound())
46   Объявляет — const FString NodePinPath = FString::Printf(TEXT("%s.%s"), *NodeName.ToString(), *InPinPath);
47   Возвращает BindPinToExternalVariableDelegate.Execute(NodePinPath, InVariablePath)
49 Возвращает false
```

<a id="sym-728206"></a>

## FRigVMUnitNodeCreatedContext::FindVariable

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 52 · function

```
FRigVMExternalVariable FRigVMUnitNodeCreatedContext::FindVariable(FName InVariableName) const
```

AST · строки 52–63

```
54 Объявляет — TArray<FRigVMExternalVariable> ExternalVariables = GetExternalVariables();
55 Перебор — for (FRigVMExternalVariable ExternalVariable : ExternalVariables)
57   Если (ExternalVariable.GetName() == InVariableName)
59     Возвращает ExternalVariable
62 Возвращает FRigVMExternalVariable()
```

<a id="sym-728207"></a>

## FRigVMUnitNodeCreatedContext::FindFirstVariableOfType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 65 · function

```
FName FRigVMUnitNodeCreatedContext::FindFirstVariableOfType(FName InCPPTypeName) const
```

AST · строки 65–76

```
67 Объявляет — TArray<FRigVMExternalVariable> ExternalVariables = GetExternalVariables();
68 Перебор — for (FRigVMExternalVariable ExternalVariable : ExternalVariables)
70   Если (ExternalVariable.GetExtendedCPPType() == InCPPTypeName)
72     Возвращает ExternalVariable.GetName()
75 Возвращает NAME_None
```

<a id="sym-728208"></a>

## FRigVMUnitNodeCreatedContext::FindFirstVariableOfType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 78 · function

```
FName FRigVMUnitNodeCreatedContext::FindFirstVariableOfType(UObject * InCPPTypeObject) const
```

AST · строки 78–89

```
80 Объявляет — TArray<FRigVMExternalVariable> ExternalVariables = GetExternalVariables();
81 Перебор — for (FRigVMExternalVariable ExternalVariable : ExternalVariables)
83   Если (ExternalVariable.GetCPPTypeObject() == InCPPTypeObject)
85     Возвращает ExternalVariable.GetName()
88 Возвращает NAME_None
```

<a id="sym-728209"></a>

## FRigVMStructUpgradeInfo::FRigVMStructUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 91 · function

```
FRigVMStructUpgradeInfo::FRigVMStructUpgradeInfo()
```

AST · строки 91–96

```
92 Инициализирует — : NodePath() , OldStruct(nullptr) , NewStruct(nullptr)
95 Пустое тело функции.
```

<a id="sym-728210"></a>

## FRigVMStructUpgradeInfo::MakeFromStructToFactory

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 98 · function

```
FRigVMStructUpgradeInfo FRigVMStructUpgradeInfo::MakeFromStructToFactory(UScriptStruct * InRigVMStruct,UScriptStruct * InFactoryStruct,const TMap<FName,FName> & InArgumentNameMap)
```

AST · строки 98–173

```
100 Вызывает check(InRigVMStruct)
101 Вызывает check(InFactoryStruct)
103 Объявляет — FRigVMRegistry& Registry = FRigVMRegistry::Get();
104 Объявляет — const FName FactoryName = FRigVMDispatchFactory::GetFactoryName(InFactoryStruct);
105 Объявляет — const FRigVMDispatchFactory* Factory = Registry.FindDispatchFactory(FactoryName);
106 Если (!Factory)
108   Записывает в Factory значение Registry.FindOrAddDispatchFactory(InFactoryStruct)
109   Вызывает check(Factory)
111 Объявляет — FRigVMTemplateTypeMap Types = GetTypeMapFromStruct(InRigVMStruct);
113 Объявляет — TArray<FRigVMTemplateArgumentInfo> Infos;
115 Объявляет — FRigVMRegistryReadLock ReadLock(Registry);
116 Записывает в Infos значение Factory->GetArgumentInfos(ReadLock)
120 Если (Types.Num() == 1 && Infos.Num() == 1)
122   Объявляет — FRigVMTemplateTypeMap NewTypes;
123   Вызывает NewTypes.Add(Infos[0].Name, Types.FindArbitraryElement()->Value)
124   Вызывает Swap(NewTypes, Types)
128 Иначе
130   Объявляет — FRigVMTemplateTypeMap NewTypes;
131   Перебор — for(const FRigVMTemplateArgumentInfo& Info : Infos)
133     Объявляет — FName ArgumentName = Info.Name;
134     Если (const FName* MappedArgumentName = InArgumentNameMap.FindKey(ArgumentName))
136       Записывает в ArgumentName значение *MappedArgumentName
139     Если (const TRigVMTypeIndex* TypeIndex = Types.Find(ArgumentName))
141       Вызывает NewTypes.Add(Info.Name, *TypeIndex)
143     Иначе
145       Вызывает UE_LOGF( LogRigVM, Error, "Cannot upgrade node using '%ls' to dispatch '%ls' - type for argument '%ls' cannot be determined.\nYou may need to provide the InArgumentNameMap.", *InRigVMStruct->GetName(), *InFactoryStruct->GetName(), *Info.Name.ToString() )
153       Возвращает FRigVMStructUpgradeInfo()
156   Вызывает Swap(NewTypes, Types)
160 Объявляет — const FString PermutationName = Factory->GetPermutationName(Types);
162 Объявляет — FRigVMStructUpgradeInfo Info;
163 Записывает в Info.OldStruct значение InRigVMStruct
164 Записывает в Info.NewStruct значение InFactoryStruct
165 Записывает в Info.NewDispatchFunction значение *PermutationName
167 Перебор — for(const TPair<FName, FName>& Pair : InArgumentNameMap)
169   Вызывает Info.AddRemappedPin(Pair.Key.ToString(), Pair.Value.ToString())
172 Возвращает Info
```

<a id="sym-728211"></a>

## FRigVMStructUpgradeInfo::GetTypeMapFromStruct

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 175 · function

```
FRigVMTemplateTypeMap FRigVMStructUpgradeInfo::GetTypeMapFromStruct(UScriptStruct * InScriptStruct)
```

AST · строки 175–199

```
177 Объявляет — FRigVMTemplateTypeMap Types;
178 Ветка препроцессора — #if WITH_EDITOR
179   Цикл — for (TFieldIterator<FProperty> It(InScriptStruct); It; ++It)
181     Если (It->HasAnyPropertyFlags(CPF_Transient))
183       Переходит к следующей итерации — continue;
186     Если (!It->HasMetaData(FRigVMStruct::InputMetaName) && !It->HasMetaData(FRigVMStruct::OutputMetaName) && !It->HasMetaData(FRigVMStruct::VisibleMetaName))
190       Переходит к следующей итерации — continue;
193     Объявляет — const FName PropertyName = It->GetFName();
194     Объявляет — const TRigVMTypeIndex TypeIndex = FRigVMTemplateArgument::Make(*It).GetTypeIndex(0);
195     Вызывает Types.Add(PropertyName, TypeIndex)
198 Возвращает Types
```

<a id="sym-728212"></a>

## FRigVMStructUpgradeInfo::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 201 · function

```
bool FRigVMStructUpgradeInfo::IsValid() const
```

AST · строки 201–204

```
203 Возвращает NodePath.IsEmpty() && (OldStruct != nullptr) && (NewStruct != nullptr)
```

<a id="sym-728213"></a>

## FRigVMStructUpgradeInfo::GetDefaultValueForPin

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 206 · function

```
const FString & FRigVMStructUpgradeInfo::GetDefaultValueForPin(const FName & InPinName) const
```

Границы Ctags · строки 206–214

```
208 Объявляет — static const FString EmptyString = FString();
209 Если (const FString* DefaultValue = DefaultValues.Find(InPinName))
211   Возвращает *DefaultValue
213 Возвращает EmptyString
```

<a id="sym-728214"></a>

## FRigVMStructUpgradeInfo::SetDefaultValueForPin

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 216 · function

```
void FRigVMStructUpgradeInfo::SetDefaultValueForPin(const FName & InPinName,const FString & InDefaultValue)
```

AST · строки 216–219

```
218 Записывает в DefaultValues.FindOrAdd(InPinName) значение InDefaultValue
```

<a id="sym-728215"></a>

## FRigVMStructUpgradeInfo::AddRemappedPin

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 221 · function

```
void FRigVMStructUpgradeInfo::AddRemappedPin(const FString & InOldPinPath,const FString & InNewPinPath,bool bAsInput,bool bAsOutput)
```

AST · строки 221–232

```
224 Если (bAsInput)
226   Вызывает InputLinkMap.Add(InOldPinPath, InNewPinPath)
228 Если (bAsOutput)
230   Вызывает OutputLinkMap.Add(InOldPinPath, InNewPinPath)
```

<a id="sym-728216"></a>

## FRigVMStructUpgradeInfo::RemapPin

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 234 · function

```
FString FRigVMStructUpgradeInfo::RemapPin(const FString & InPinPath,bool bIsInput,bool bContainsNodeName) const
```

AST · строки 234–283

```
236 Объявляет — FString NodeName;
237 Объявляет — FString PinPath = InPinPath;
239 Если (bContainsNodeName)
241   Если (!PinPath.Split(TEXT("."), &NodeName, &PinPath, ESearchCase::IgnoreCase, ESearchDir::FromStart))
243     Возвращает InPinPath
247 Объявляет — const TMap<FString, FString>& LinkMap = bIsInput ? InputLinkMap : OutputLinkMap;
249 Объявляет — int32 FoundMaxLength = 0;
250 Объявляет — FString FoundReplacement;
252 Перебор — for(const TPair<FString, FString>& Pair : LinkMap)
254   Если (Pair.Key == PinPath)
256     Записывает в PinPath значение Pair.Value
257     Вызывает FoundReplacement.Reset()
258     Выходит из ближайшего цикла или switch — break;
261   Объявляет — const FString KeyWithPeriod = Pair.Key + TEXT(".");
262   Если (PinPath.StartsWith(KeyWithPeriod))
264     Если (FoundMaxLength < KeyWithPeriod.Len())
266       Записывает в FoundMaxLength значение KeyWithPeriod.Len()
267       Записывает в FoundReplacement значение Pair.Value + PinPath.RightChop(Pair.Key.Len())
272 Если (!FoundReplacement.IsEmpty())
274   Записывает в PinPath значение FoundReplacement
277 Если (bContainsNodeName)
279   Записывает в PinPath значение FString::Printf(TEXT("%s.%s"), *NodeName, *PinPath)
282 Возвращает PinPath
```

<a id="sym-728217"></a>

## FRigVMStructUpgradeInfo::AddAggregatePin

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 285 · function

```
FString FRigVMStructUpgradeInfo::AddAggregatePin(FString InPinName)
```

AST · строки 285–328

```
287 Если (InPinName.IsEmpty())
289   Объявляет — FString LastPinName;
291   Объявляет — FStructOnScope StructOnScope(GetNewStruct());
292   Объявляет — const FRigVMStruct* StructMemory = (const FRigVMStruct*)StructOnScope.GetStructMemory();
294   Если (AggregatePins.IsEmpty())
296     Ветка препроцессора — #if WITH_EDITOR
297       Объявляет — FString LastInputPinName;
298       Объявляет — FString LastOutputPinName;
299       Цикл — for (TFieldIterator<FProperty> It(GetNewStruct()); It; ++It)
301         Если (It->HasMetaData(FRigVMStruct::AggregateMetaName))
303           Объявляет — FString& LastDeterminedPinName = It->HasMetaData(FRigVMStruct::InputMetaName) ? LastInputPinName : LastOutputPinName;
306           Если (!LastDeterminedPinName.IsEmpty())
308             Записывает в LastPinName значение It->GetName()
309             Выходит из ближайшего цикла или switch — break;
312           Записывает в LastDeterminedPinName значение It->GetName()
315       Ветка препроцессора — #else
316         Записывает в LastPinName значение TEXT("B")
319   Иначе
321     Записывает в LastPinName значение AggregatePins.Last()
324   Записывает в InPinName значение StructMemory->GetNextAggregateName(*LastPinName).ToString()
326 Вызывает AggregatePins.Add(InPinName)
327 Возвращает AggregatePins.Last()
```

<a id="sym-728218"></a>

## FRigVMStructUpgradeInfo::SetDefaultValues

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 330 · function

```
void FRigVMStructUpgradeInfo::SetDefaultValues(const void * InNewStructMemory)
```

AST · строки 330–335

```
332 Вызывает check(NewStruct)
333 Вызывает check(InNewStructMemory)
334 Записывает в DefaultValues значение FRigVMStruct::GetDefaultValues(InNewStructMemory, NewStruct)
```

<a id="sym-728219"></a>

## FRigVMStruct::GetRatioFromIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 339 · function

```
float FRigVMStruct::GetRatioFromIndex(int32 InIndex,int32 InCount)
```

AST · строки 339–346

```
341 Если (InCount <= 1)
343   Возвращает 0.f
345 Возвращает ((float)FMath::Clamp<int32>(InIndex, 0, InCount - 1)) / ((float)(InCount - 1))
```

<a id="sym-728220"></a>

## FRigVMStruct::IsForLoop

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 350 · function

```
bool FRigVMStruct::IsForLoop() const
```

AST · строки 350–365

```
352 Вызывает UE_LOGF(LogRigVM, Warning, "FRigVMStruct::IsForLoop is deprecated. Please call FRigVMStruct::IsControlFlowNode instead.")
354 Если (IsControlFlowNode())
356   Объявляет — static const TArray<FName> ExpectedLoopBlocks = {ExecuteContextName, ForLoopCompletedPinName};
357   Объявляет — const TArray<FName>& Blocks = GetControlFlowBlocks();
358   Если (Blocks.Num() == ExpectedLoopBlocks.Num())
360     Возвращает Blocks[0] == ExpectedLoopBlocks[0] && Blocks[1] == ExpectedLoopBlocks[1]
364 Возвращает false
```

<a id="sym-728221"></a>

## FRigVMStruct::IsControlFlowNode

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 367 · function

```
bool FRigVMStruct::IsControlFlowNode() const
```

AST · строки 367–370

```
369 Возвращает !GetControlFlowBlocks().IsEmpty()
```

<a id="sym-728222"></a>

## FRigVMStruct::GetControlFlowBlocks

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 372 · function

```
const TArray<FName> & FRigVMStruct::GetControlFlowBlocks() const
```

Границы Ctags · строки 372–379

```
374 Объявляет — const TArray<FName>& Blocks = GetControlFlowBlocks_Impl();
375 Ветка препроцессора — #if WITH_EDITOR
376   Вызывает ValidateControlFlowBlocks(Blocks)
378 Возвращает Blocks
```

<a id="sym-728223"></a>

## FRigVMStruct::GetWorkflows

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 382 · function

```
TArray<FRigVMUserWorkflow> FRigVMStruct::GetWorkflows(ERigVMUserWorkflowType InType,const UObject * InSubject) const
```

AST · строки 382–389

```
384 Возвращает GetSupportedWorkflows(InSubject).FilterByPredicate([InType](const FRigVMUserWorkflow& InWorkflow) -> bool { return uint32(InWorkflow.GetType()) & uint32(InType) && InWorkflow.IsValid(); })
```

<a id="sym-728224"></a>

## FRigVMStruct::GetWorkflows::__anon86f998730102

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 385 · function

```
bool FRigVMStruct::GetWorkflows::__anon86f998730102(const FRigVMUserWorkflow& InWorkflow)
```

Лямбда AST · строки 385–388

```
384 Захват лямбды — [InType]
386 Возвращает uint32(InWorkflow.GetType()) & uint32(InType) && InWorkflow.IsValid()
```

<a id="sym-728225"></a>

## FRigVMStruct::ValidateStruct

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 393 · function

```
bool FRigVMStruct::ValidateStruct(UScriptStruct * InStruct,FString * OutErrorMessage)
```

AST · строки 393–494

```
395 Если (!InStruct->IsChildOf(StaticStruct()))
397   Если (OutErrorMessage)
399     Записывает в *OutErrorMessage значение TEXT("Not a child of FRigVMStruct.")
401   Возвращает false
404 Объявляет — FStructOnScope StructOnScope(InStruct);
405 Объявляет — FRigVMStruct* StructMemory = (FRigVMStruct*)StructOnScope.GetStructMemory();
407 Если (StructMemory->IsControlFlowNode())
410   Если (!CheckPinExists(InStruct, ControlFlowBlockToRunName, TEXT("FName"), OutErrorMessage))
412     Возвращает false
416   Если (!CheckMetadata(InStruct, ControlFlowBlockToRunName, SingletonMetaName, OutErrorMessage))
418     Возвращает false
421   Если (!CheckPinDirection(InStruct, ControlFlowBlockToRunName, HiddenMetaName))
423     Если (OutErrorMessage)
425       Записывает в *OutErrorMessage значение FString::Printf(TEXT("The '%s' pin needs to be hidden (not an input nor an output)."), *ControlFlowBlockToRunName.ToString())
427     Возвращает false
432   Объявляет — const TArray<FName>& Blocks = StructMemory->GetControlFlowBlocks();
433   Перебор — for(const FName& Block : Blocks)
435     Если (!CheckPinExists(InStruct, Block, FRigVMExecuteContext::StaticStruct()->GetStructCPPName(), OutErrorMessage))
437       Возвращает false
439     Если (!CheckPinDirection(InStruct, Block, OutputMetaName) && !CheckPinDirection(InStruct, Block, IOMetaName))
442       Если (OutErrorMessage)
444         Записывает в *OutErrorMessage значение FString::Printf(TEXT("The '%s' pin needs to be either an IO or an output."), *Block.ToString())
446       Возвращает false
449     Если (StructMemory->IsControlFlowBlockSliced(Block))
451       Если (Block == ControlFlowCompletedName)
453         Если (OutErrorMessage)
455           Записывает в *OutErrorMessage значение FString::Printf(TEXT("The '%s' control flow block cannot be sliced."), *Block.ToString())
457         Возвращает false
459       Если (!CheckPinExists(InStruct, ControlFlowCountName, TEXT("int32"), OutErrorMessage))
461         Возвращает false
463       Если (!CheckPinDirection(InStruct, ControlFlowCountName, OutputMetaName) && !CheckPinDirection(InStruct, ControlFlowCountName, IOMetaName) && !CheckPinDirection(InStruct, ControlFlowCountName, HiddenMetaName) && !CheckPinDirection(InStruct, ControlFlowCountName, InputMetaName))
468         Если (OutErrorMessage)
470           Записывает в *OutErrorMessage значение FString::Printf(TEXT("The '%s' pin needs to be either an IO, input, output or hidden."), *ControlFlowCountName.ToString())
472         Возвращает false
475       Если (!CheckPinExists(InStruct, ControlFlowIndexName, TEXT("int32"), OutErrorMessage))
477         Возвращает false
479       Если (!CheckPinDirection(InStruct, ControlFlowIndexName, OutputMetaName) && !CheckPinDirection(InStruct, ControlFlowIndexName, IOMetaName) && !CheckPinDirection(InStruct, ControlFlowIndexName, HiddenMetaName))
483         Если (OutErrorMessage)
485           Записывает в *OutErrorMessage значение FString::Printf(TEXT("The '%s' pin needs to be either an IO, an output or hidden."), *ControlFlowIndexName.ToString())
487         Возвращает false
493 Возвращает true
```

<a id="sym-728226"></a>

## FRigVMStruct::CheckPinDirection

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 496 · function

```
bool FRigVMStruct::CheckPinDirection(UScriptStruct * InStruct,const FName & PinName,const FName & InDirectionMetaName)
```

AST · строки 496–511

```
498 Если (FProperty* Property = InStruct->FindPropertyByName(PinName))
500   Если (InDirectionMetaName == IOMetaName)
502     Возвращает Property->HasMetaData(InputMetaName) && Property->HasMetaData(OutputMetaName)
504   Иначе
504     Если (InDirectionMetaName == HiddenMetaName)
506       Возвращает !Property->HasMetaData(InputMetaName) && !Property->HasMetaData(OutputMetaName)
508   Возвращает Property->HasMetaData(InDirectionMetaName)
510 Возвращает true
```

<a id="sym-728227"></a>

## FRigVMStruct::CheckPinType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 513 · function

```
bool FRigVMStruct::CheckPinType(UScriptStruct * InStruct,const FName & PinName,const FString & ExpectedType,FString * OutErrorMessage)
```

AST · строки 513–539

```
515 Если (const FProperty* Property = InStruct->FindPropertyByName(PinName))
517   Если (Property->GetCPPType() != ExpectedType)
519     Если (ExpectedType == FRigVMExecuteContext::StaticStruct()->GetStructCPPName() || ExpectedType == FRigVMExecutePin::StaticStruct()->GetStructCPPName())
522       Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
524         Если (StructProperty->Struct->IsChildOf(FRigVMExecutePin::StaticStruct()))
526           Возвращает true
530     Если (OutErrorMessage)
532       Записывает в *OutErrorMessage значение FString::Printf(TEXT("The '%s' property needs to be of type '%s'."), *PinName.ToString(), *ExpectedType)
532       Операция — ;
534     Возвращает false
538 Возвращает true
```

<a id="sym-728228"></a>

## FRigVMStruct::CheckPinExists

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 541 · function

```
bool FRigVMStruct::CheckPinExists(UScriptStruct * InStruct,const FName & PinName,const FString & ExpectedType,FString * OutErrorMessage)
```

AST · строки 541–570

```
543 Если (InStruct->FindPropertyByName(PinName))
545   Если (!ExpectedType.IsEmpty())
547     Если (!CheckPinType(InStruct, PinName, ExpectedType, OutErrorMessage))
549       Возвращает false
553 Иначе
555   Если (OutErrorMessage)
557     Если (ExpectedType.IsEmpty())
559       Записывает в *OutErrorMessage значение FString::Printf(TEXT("Struct requires a '%s' property."), *PinName.ToString())
559       Операция — ;
561     Иначе
563       Записывает в *OutErrorMessage значение FString::Printf(TEXT("Struct requires a '%s' property of type '%s'."), *PinName.ToString(), *ExpectedType)
563       Операция — ;
566   Возвращает false
569 Возвращает true
```

<a id="sym-728229"></a>

## FRigVMStruct::CheckMetadata

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 572 · function

```
bool FRigVMStruct::CheckMetadata(UScriptStruct * InStruct,const FName & PinName,const FName & InMetadataKey,FString * OutErrorMessage)
```

AST · строки 572–595

```
574 Если (FProperty* Property = InStruct->FindPropertyByName(PinName))
576   Если (!Property->HasMetaData(InMetadataKey))
578     Если (OutErrorMessage)
580       Записывает в *OutErrorMessage значение FString::Printf(TEXT("Property '%s' requires a '%s' metadata tag."), *PinName.ToString(), *InMetadataKey.ToString())
580       Операция — ;
582     Возвращает false
585 Иначе
587   Если (OutErrorMessage)
589     Записывает в *OutErrorMessage значение FString::Printf(TEXT("Struct requires a '%s' property."), *PinName.ToString())
589     Операция — ;
591   Возвращает false
594 Возвращает true
```

<a id="sym-728230"></a>

## FRigVMStruct::CheckFunctionExists

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 597 · function

```
bool FRigVMStruct::CheckFunctionExists(UScriptStruct * InStruct,const FName & FunctionName,FString * OutErrorMessage)
```

AST · строки 597–609

```
599 Объявляет — FString Key = FString::Printf(TEXT("%s::%s"), *InStruct->GetStructCPPName(), *FunctionName.ToString());
600 Если (FRigVMRegistry::Get().FindFunction(*Key) == nullptr)
602   Если (OutErrorMessage)
604     Записывает в *OutErrorMessage значение FString::Printf(TEXT("Function '%s' not found, required for this type of struct."), *Key)
606   Возвращает false
608 Возвращает true
```

<a id="sym-728231"></a>

## FRigVMStruct::ShouldCreatePinForProperty

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 611 · function

```
bool FRigVMStruct::ShouldCreatePinForProperty(const FProperty * InProperty) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 611–614

```
613 Возвращает true
```

<a id="sym-728232"></a>

## FRigVMStruct::GetPinDirectionFromProperty

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 616 · function

```
ERigVMPinDirection FRigVMStruct::GetPinDirectionFromProperty(FProperty * InProperty)
```

AST · строки 616–680

```
618 Объявляет — const bool bIsInput = InProperty->HasMetaData(InputMetaName);
619 Объявляет — const bool bIsOutput = InProperty->HasMetaData(OutputMetaName);
620 Объявляет — const bool bIsIO = InProperty->HasMetaData(IOMetaName);
621 Объявляет — const bool bIsVisible = InProperty->HasMetaData(VisibleMetaName);
622 Объявляет — const bool bIsExternalVariable = InProperty->HasMetaData(ExternalVariableMetaName);
625 Если (bIsExternalVariable)
627   Если (bIsIO)
630     Вызывает UE_LOGF(LogRigVM, Warning, "Property '%ls' has ExternalVariable meta combined with IO — IO already implies mutability. Treating as Hidden.", *InProperty->GetName())
633     Возвращает ERigVMPinDirection::Hidden
635   Если (bIsOutput)
638     Вызывает UE_LOGF(LogRigVM, Warning, "Property '%ls' has ExternalVariable meta combined with Output — ExternalVariable is not compatible with Output. Treating as Hidden.", *InProperty->GetName())
641     Возвращает ERigVMPinDirection::Hidden
643   Если (!bIsInput)
646     Вызывает UE_LOGF(LogRigVM, Warning, "Property '%ls' has ExternalVariable meta without Input — ExternalVariable requires Input. Treating as Hidden.", *InProperty->GetName())
649     Возвращает ERigVMPinDirection::Hidden
651   Если (InProperty->HasMetaData(ConstantMetaName))
654     Вызывает UE_LOGF(LogRigVM, Warning, "Property '%ls' has ExternalVariable meta combined with Constant — these are contradictory. Treating as Hidden.", *InProperty->GetName())
657     Возвращает ERigVMPinDirection::Hidden
661   Возвращает ERigVMPinDirection::Input
664 Если (bIsVisible)
666   Возвращает ERigVMPinDirection::Visible
669 Если (bIsInput)
671   Возвращает bIsOutput ? ERigVMPinDirection::IO : ERigVMPinDirection::Input
674 Если (bIsOutput)
676   Возвращает ERigVMPinDirection::Output
679 Возвращает ERigVMPinDirection::Hidden
```

<a id="sym-728233"></a>

## FRigVMStruct::ExportToFullyQualifiedText

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 684 · function

```
FString FRigVMStruct::ExportToFullyQualifiedText(const FProperty * InMemberProperty,const uint8 * InMemberMemoryPtr,bool bUseQuotes)
```

AST · строки 684–736

```
686 Вызывает check(InMemberProperty)
687 Вызывает check(InMemberMemoryPtr)
689 Объявляет — FString DefaultValue;
691 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(InMemberProperty))
693   Записывает в DefaultValue значение ExportToFullyQualifiedText(StructProperty->Struct, InMemberMemoryPtr)
695 Иначе
695   Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InMemberProperty))
697     Объявляет — FScriptArrayHelper ScriptArrayHelper(ArrayProperty, InMemberMemoryPtr);
699     Объявляет — TArray<FString> ElementValues;
700     Цикл — for (int32 ElementIndex = 0; ElementIndex < ScriptArrayHelper.Num(); ElementIndex++)
702       Объявляет — const uint8* ElementMemoryPtr = ScriptArrayHelper.GetRawPtr(ElementIndex);
703       Вызывает ElementValues.Add(ExportToFullyQualifiedText(ArrayProperty->Inner, ElementMemoryPtr))
706     Записывает в DefaultValue значение RigVMStringUtils::JoinStrings(ElementValues, TEXT(","), TEXT("("), TEXT(")"))
708   Иначе
711     Вызывает InMemberProperty->ExportTextItem_Direct(DefaultValue, InMemberMemoryPtr, nullptr, nullptr, PPF_Delimited)
713     Если (CastField<FNameProperty>(InMemberProperty) != nullptr || CastField<FStrProperty>(InMemberProperty) != nullptr || CastField<FTextProperty>(InMemberProperty) != nullptr)
717       Если (bUseQuotes)
719         Если (DefaultValue.IsEmpty())
721           Записывает в DefaultValue значение TEXT("\"\"")
723         Иначе
723           Если (DefaultValue[0] != TCHAR('\"') && DefaultValue[DefaultValue.Len() - 1] != TCHAR('\"'))
725             Записывает в DefaultValue значение FString::Printf(TEXT("\"%s\""), *DefaultValue)
728       Иначе
730         Записывает в DefaultValue значение DefaultValue.TrimQuotes()
735 Возвращает DefaultValue
```

<a id="sym-728234"></a>

## FRigVMStruct::ExportToFullyQualifiedText

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 738 · function

```
FString FRigVMStruct::ExportToFullyQualifiedText(const UScriptStruct * InStruct,const uint8 * InStructMemoryPtr,bool bUseQuotes)
```

AST · строки 738–770

```
740 Вызывает check(InStruct)
741 Вызывает check(InStructMemoryPtr)
744 Если ((InStruct->StructFlags & (STRUCT_ImportTextItemNative | STRUCT_ExportTextItemNative)) != 0)
746   Объявляет — FInstancedStruct Defaults;
747   Вызывает Defaults.InitializeAs(InStruct)
748   Объявляет — FString Value;
749   Вызывает InStruct->ExportText(Value, InStructMemoryPtr, Defaults.GetMemory(), nullptr, PPF_None, nullptr)
750   Возвращает Value
752 Иначе
754   Объявляет — TArray<FString> FieldValues;
755   Цикл — for (TFieldIterator<FProperty> It(InStruct); It; ++It)
757     Если (It->HasAnyPropertyFlags(CPF_Transient))
759       Переходит к следующей итерации — continue;
762     Объявляет — FString PropertyName = It->GetName();
763     Объявляет — const uint8* StructMemberMemoryPtr = It->ContainerPtrToValuePtr<uint8>(InStructMemoryPtr);
764     Объявляет — FString DefaultValue = ExportToFullyQualifiedText(*It, StructMemberMemoryPtr, bUseQuotes);
765     Вызывает FieldValues.Add(FString::Printf(TEXT("%s=%s"), *PropertyName, *DefaultValue))
768   Возвращает RigVMStringUtils::JoinStrings(FieldValues, TEXT(","), TEXT("("), TEXT(")"))
```

<a id="sym-728235"></a>

## FRigVMStruct::ExportToFullyQualifiedText

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 772 · function

```
FString FRigVMStruct::ExportToFullyQualifiedText(const UScriptStruct * InScriptStruct,const FName & InPropertyName,const uint8 * InStructMemoryPointer,bool bUseQuotes) const
```

AST · строки 772–788

```
774 Вызывает check(InScriptStruct)
775 Если (InStructMemoryPointer == nullptr)
777   Записывает в InStructMemoryPointer значение (const uint8*)this
780 Объявляет — const FProperty* Property = InScriptStruct->FindPropertyByName(InPropertyName);
781 Если (Property == nullptr)
783   Возвращает FString()
786 Объявляет — const uint8* StructMemberMemoryPtr = Property->ContainerPtrToValuePtr<uint8>(InStructMemoryPointer);
787 Возвращает ExportToFullyQualifiedText(Property, StructMemberMemoryPtr, bUseQuotes)
```

<a id="sym-728236"></a>

## FRigVMStruct::GetNextAggregateName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 790 · function

```
FName FRigVMStruct::GetNextAggregateName(const FName & InLastAggregatePinName) const
```

AST · строки 790–823

```
792 Если (InLastAggregatePinName.IsNone())
794   Возвращает InLastAggregatePinName
797 Объявляет — const FString PinName = InLastAggregatePinName.ToString();
798 Если (PinName.IsNumeric())
800   Объявляет — const int32 Index = FCString::Atoi(*PinName);
801   Возвращает *FString::FormatAsNumber(Index+1)
804 Если (PinName.Len() == 1)
806   Объявляет — const TCHAR C = PinName[0];
807   Если ((C >='a' && C < 'z') || (C >='A' && C <'Z'))
809     Объявляет — FString Result;
810     Вызывает Result.AppendChar(C + 1)
811     Возвращает *Result
815 Если (PinName.Contains(TEXT("_")))
817   Объявляет — const FString Left = PinName.Left(PinName.Find(TEXT("_"), ESearchCase::IgnoreCase, ESearchDir::FromEnd));
818   Объявляет — const FString Right = PinName.Mid(PinName.Find(TEXT("_"), ESearchCase::IgnoreCase, ESearchDir::FromEnd)+1);
819   Возвращает *FString::Printf(TEXT("%s_%s"), *Left, *GetNextAggregateName(*Right).ToString())
822 Возвращает *FString::Printf(TEXT("%s_1"), *PinName)
```

<a id="sym-728237"></a>

## FRigVMStruct::GetDefaultValues

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 825 · function

```
TMap<FName,FString> FRigVMStruct::GetDefaultValues(UScriptStruct * InScriptStruct) const
```

Возвращает результат GetDefaultValues с аргументами this, InScriptStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 825–828

```
827 Возвращает GetDefaultValues(this, InScriptStruct)
```

<a id="sym-728238"></a>

## FRigVMStruct::GetDefaultValues

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 830 · function

```
TMap<FName,FString> FRigVMStruct::GetDefaultValues(const void * InValue,UScriptStruct * InScriptStruct)
```

AST · строки 830–862

```
832 Вызывает check(InScriptStruct)
834 Объявляет — TMap<FName, FString> DefaultValues;
836 Если ((InScriptStruct->StructFlags & (STRUCT_ImportTextItemNative | STRUCT_ExportTextItemNative)) == 0)
838   Цикл — for (TFieldIterator<FProperty> It(InScriptStruct); It; ++It)
840     Если (It->HasAnyPropertyFlags(CPF_Transient))
842       Переходит к следующей итерации — continue;
845     Ветка препроцессора — #if WITH_EDITOR
846       Если (!It->HasMetaData(FRigVMStruct::InputMetaName) && !It->HasMetaData(FRigVMStruct::OutputMetaName) && !It->HasMetaData(FRigVMStruct::VisibleMetaName))
850         Переходит к следующей итерации — continue;
854     Объявляет — const FName PropertyName = It->GetFName();
855     Объявляет — const uint8* StructMemberMemoryPtr = It->ContainerPtrToValuePtr<uint8>(InValue);
856     Объявляет — const FString DefaultValue = ExportToFullyQualifiedText(*It, StructMemberMemoryPtr, false);
857     Вызывает DefaultValues.Add(PropertyName, DefaultValue)
861 Возвращает DefaultValues
```

<a id="sym-728239"></a>

## FRigVMStructApplyUpgradeInfoErrorContext::FRigVMStructApplyUpgradeInfoErrorContext

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 873 · function

```
FRigVMStructApplyUpgradeInfoErrorContext::FRigVMStructApplyUpgradeInfoErrorContext(UScriptStruct * InOldStruct,UScriptStruct * InNewStruct,const FName & InPropertyName)
```

AST · строки 873–880

```
874 Инициализирует — : FOutputDevice() , NumErrors(0) , OldStruct(InOldStruct) , NewStruct(InNewStruct) , PropertyName(InPropertyName)
879 Пустое тело функции.
```

<a id="sym-728240"></a>

## FRigVMStructApplyUpgradeInfoErrorContext::Serialize

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 882 · function

```
void FRigVMStructApplyUpgradeInfoErrorContext::Serialize(const TCHAR * V,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 882–901

```
884 Если (Verbosity == ELogVerbosity::Error)
886   Вызывает UE_LOGF(LogRigVM, Warning, "Error when applying upgrade data from %ls to %ls, property %ls: %ls", *OldStruct->GetStructCPPName(), *NewStruct->GetStructCPPName(), *PropertyName.ToString(), V)
891   Операция — NumErrors++
893 Иначе
893   Если (Verbosity == ELogVerbosity::Warning)
895     Вызывает UE_LOGF(LogRigVM, Warning, "Warning when applying upgrade data from %ls to %ls, property %ls: %ls", *OldStruct->GetStructCPPName(), *NewStruct->GetStructCPPName(), *PropertyName.ToString(), V)
```

<a id="sym-728241"></a>

## FRigVMStruct::ApplyUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 904 · function

```
bool FRigVMStruct::ApplyUpgradeInfo(const FRigVMStructUpgradeInfo & InUpgradeInfo)
```

AST · строки 904–931

```
906 Вызывает check(InUpgradeInfo.IsValid())
908 Перебор — for(const TPair<FName, FString>& Pair : InUpgradeInfo.GetDefaultValues())
910   Объявляет — const FName& PropertyName = Pair.Key;
911   Объявляет — const FString& DefaultValue = Pair.Value;
913   Объявляет — const FProperty* Property = InUpgradeInfo.GetNewStruct()->FindPropertyByName(PropertyName);
914   Если (Property == nullptr)
916     Возвращает false
919   Объявляет — uint8* MemberMemory = Property->ContainerPtrToValuePtr<uint8>(this);
921   Объявляет — FRigVMStructApplyUpgradeInfoErrorContext ErrorPipe(InUpgradeInfo.GetOldStruct(), InUpgradeInfo.GetNewStruct(), PropertyName);
922   Вызывает Property->ImportText_Direct(*DefaultValue, MemberMemory, nullptr, PPF_None, &ErrorPipe)
924   Если (ErrorPipe.NumErrors > 0)
926     Возвращает false
930 Возвращает true
```

<a id="sym-728242"></a>

## FRigVMStruct::GetControlFlowBlocks_Impl

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 934 · function

```
const TArray<FName> & FRigVMStruct::GetControlFlowBlocks_Impl() const
```

Границы Ctags · строки 934–938

```
936 Объявляет — static const TArray<FName> EmptyArray;
937 Возвращает EmptyArray
```

<a id="sym-728243"></a>

## FRigVMStruct::ValidateControlFlowBlocks

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMStruct.cpp, строка 943 · function

```
void FRigVMStruct::ValidateControlFlowBlocks(const TArray<FName> & InBlocks)
```

AST · строки 943–958

```
945 Если (!InBlocks.IsEmpty())
947   Вызывает check(InBlocks.Num() > 0)
948   Вызывает check(InBlocks.Last() == ControlFlowCompletedName)
950   Объявляет — TArray<FName> UniqueBlocks;
951   Вызывает UniqueBlocks.Reserve(InBlocks.Num())
952   Перебор — for(const FName& Block : InBlocks)
954     Вызывает UniqueBlocks.AddUnique(Block)
956   Вызывает check(UniqueBlocks.Num() == InBlocks.Num())
```

<a id="sym-728244"></a>

## FRigVMTemplateArgumentType::FRigVMTemplateArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 19 · function

```
FRigVMTemplateArgumentType::FRigVMTemplateArgumentType(const FName & InCPPType,UObject * InCPPTypeObject,bool bIsSerializing)
```

AST · строки 19–42

```
20 Инициализирует — : CPPType(InCPPType) , CPPTypeObject(InCPPTypeObject)
26 Записывает в CPPType значение *RigVMTypeUtils::PostProcessCPPType(CPPType.ToString(), CPPTypeObject, nullptr, bIsSerializing)
27 Ветка препроцессора — #if WITH_EDITOR
28   Если (CPPType.IsNone())
30     Объявляет — const FString InCPPTypeString = CPPType.ToString();
31     Если (const UClass* ObjectClass = InCPPTypeObject ? InCPPTypeObject->GetClass() : nullptr)
33       Вызывает UE_LOGF(LogRigVM, Warning, "FRigVMTemplateArgumentType(): Input CPPType '%ls' (Input Object '%ls') could not be resolved.", *InCPPTypeString, *ObjectClass->GetName())
36     Иначе
38       Вызывает UE_LOGF(LogRigVM, Warning, "FRigVMTemplateArgumentType(): Input CPPType '%ls' could not be resolved.", *InCPPTypeString)
```

<a id="sym-728245"></a>

## FRigVMTemplateArgumentType::Serialize_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 44 · function

```
void FRigVMTemplateArgumentType::Serialize_NoLock(FArchive & Ar)
```

AST · строки 44–48

```
46 Операция — Ar << CPPType
47 Операция — Ar << CPPTypeObject
```

<a id="sym-728246"></a>

## FRigVMTemplateArgument::FRigVMTemplateArgument

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 50 · function

```
FRigVMTemplateArgument::FRigVMTemplateArgument()
```

AST · строки 50–51

```
51 Пустое тело функции.
```

<a id="sym-728247"></a>

## FRigVMTemplateArgument::FRigVMTemplateArgument

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 53 · function

```
FRigVMTemplateArgument::FRigVMTemplateArgument(const FName & InName,ERigVMPinDirection InDirection)
```

AST · строки 53–56

```
54 Инициализирует — : Name(InName) , Direction(InDirection)
56 Пустое тело функции.
```

<a id="sym-728248"></a>

## FRigVMTemplateArgument::FRigVMTemplateArgument

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 58 · function

```
FRigVMTemplateArgument::FRigVMTemplateArgument(FProperty * InProperty,FRigVMRegistryHandle & InRegistry)
```

AST · строки 58–76

```
59 Инициализирует — : Name(InProperty->GetFName())
61 Ветка препроцессора — #if WITH_EDITOR
62   Записывает в Direction значение FRigVMStruct::GetPinDirectionFromProperty(InProperty)
65 Объявляет — const FName CPPTypeName = *RigVMTypeUtils::GetCPPTypeFromProperty(InProperty);
66 Объявляет — UObject* CPPTypeObject = RigVMTypeUtils::GetCPPTypeObjectFromProperty(InProperty);
68 Объявляет — const FRigVMTemplateArgumentType Type(CPPTypeName, CPPTypeObject);
69 Объявляет — const TRigVMTypeIndex TypeIndex = InRegistry->FindOrAddType_NoLock(Type, true);
71 Вызывает TypeIndices.Add(TypeIndex)
72 Вызывает EnsureValidExecuteType_NoLock(InRegistry)
73 Ветка препроцессора — #if WITH_EDITOR
74   Вызывает UpdateTypeToPermutationsSlow(InRegistry)
```

<a id="sym-728249"></a>

## FRigVMTemplateArgument::Make

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 78 · function

```
FRigVMTemplateArgument FRigVMTemplateArgument::Make(FProperty * InProperty)
```

AST · строки 78–82

```
80 Объявляет — FRigVMRegistryReadLock Lock;
80 Операция — ;
81 Возвращает Make_NoLock(InProperty, Lock)
```

<a id="sym-728250"></a>

## FRigVMTemplateArgument::Make_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 84 · function

```
FRigVMTemplateArgument FRigVMTemplateArgument::Make_NoLock(FProperty * InProperty,FRigVMRegistryHandle & InRegistry)
```

Возвращает результат FRigVMTemplateArgument с аргументами InProperty, InRegistry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FRigVMTemplateArgument(InProperty, InRegistry)
```

<a id="sym-728251"></a>

## FRigVMTemplateArgument::FRigVMTemplateArgument

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 89 · function

```
FRigVMTemplateArgument::FRigVMTemplateArgument(const FName & InName,ERigVMPinDirection InDirection,TRigVMTypeIndex InTypeIndex,const FRigVMRegistryHandle & InRegistry)
```

AST · строки 89–98

```
90 Инициализирует — : Name(InName) , Direction(InDirection) , TypeIndices({InTypeIndex})
94 Вызывает EnsureValidExecuteType_NoLock(InRegistry)
95 Ветка препроцессора — #if WITH_EDITOR
96   Вызывает UpdateTypeToPermutationsSlow(InRegistry)
```

<a id="sym-728252"></a>

## FRigVMTemplateArgument::FRigVMTemplateArgument

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 100 · function

```
FRigVMTemplateArgument::FRigVMTemplateArgument(const FName & InName,ERigVMPinDirection InDirection,const TArray<TRigVMTypeIndex> & InTypeIndices,const FRigVMRegistryHandle & InRegistry)
```

AST · строки 100–110

```
101 Инициализирует — : Name(InName) , Direction(InDirection) , TypeIndices(InTypeIndices)
105 Вызывает check(TypeIndices.Num() > 0)
106 Вызывает EnsureValidExecuteType_NoLock(InRegistry)
107 Ветка препроцессора — #if WITH_EDITOR
108   Вызывает UpdateTypeToPermutationsSlow(InRegistry)
```

<a id="sym-728253"></a>

## FRigVMTemplateArgument::FRigVMTemplateArgument

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 112 · function

```
FRigVMTemplateArgument::FRigVMTemplateArgument(const FName & InName,ERigVMPinDirection InDirection,const TArray<ETypeCategory> & InTypeCategories,TFunction<bool (const TRigVMTypeIndex &,const FRigVMRegistryHandle &)> InFilterType,const FRigVMRegistryHandle & InRegistry)
```

AST · строки 112–177

```
113 Инициализирует — : Name(InName) , Direction(InDirection) , TypeCategories(InTypeCategories) , FilterType(InFilterType)
118 Объявляет — const int32 NumCategories = TypeCategories.Num();
119 Если (NumCategories > 0)
121   Объявляет — TSet<TRigVMTypeIndex> AllTypes;
123   Объявляет — TArray<int32> NumTypesByCategory, TypesAddedByCategory;
124   Вызывает TypesAddedByCategory.Reserve(NumCategories)
125   Вызывает NumTypesByCategory.Reserve(NumCategories)
127   Записывает в bUseCategories значение NumCategories == 1
128   Если (!bUseCategories)
132     Объявляет — int32 NumTypes = 0;
133     Перебор — for (const ETypeCategory TypeCategory : TypeCategories)
135       Обновляет NumTypes операцией += с InRegistry->GetTypesForCategory_NoLock(TypeCategory).Num()
137     Вызывает AllTypes.Reserve(NumTypes)
140     Перебор — for (const ETypeCategory TypeCategory : TypeCategories)
142       Объявляет — const TArray<TRigVMTypeIndex>& Types = InRegistry->GetTypesForCategory_NoLock(TypeCategory);
144       Перебор — for (const TRigVMTypeIndex Type: Types)
146         Вызывает AllTypes.Add(Type)
149       Вызывает NumTypesByCategory.Add(Types.Num())
150       Вызывает TypesAddedByCategory.Add(AllTypes.Num())
152     Записывает в bUseCategories значение NumTypesByCategory[0] == TypesAddedByCategory[0] && Algo::Accumulate(NumTypesByCategory, 0) == AllTypes.Num()
155   Если (bUseCategories)
157     Вызывает TypeIndices.Reset()
159   Иначе
161     Объявляет — TArray<TRigVMTypeIndex> Indices = AllTypes.Array();
162     Если (FilterType)
164       Записывает в Indices значение Indices.FilterByPredicate([this, &InRegistry](const TRigVMTypeIndex& Type) { return FilterType(Type, InRegistry); })
169     Записывает в TypeIndices значение MoveTemp(Indices)
170     Вызывает EnsureValidExecuteType_NoLock(InRegistry)
173   Ветка препроцессора — #if WITH_EDITOR
174     Вызывает UpdateTypeToPermutationsSlow(InRegistry)
```

<a id="sym-728254"></a>

## FRigVMTemplateArgument::FRigVMTemplateArgument::__anon6caa224a0102

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 165 · function

```
FRigVMTemplateArgument::FRigVMTemplateArgument::__anon6caa224a0102(const TRigVMTypeIndex& Type)
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — [this, &InRegistry]
166 Возвращает FilterType(Type, InRegistry)
```

<a id="sym-728255"></a>

## FRigVMTemplateArgument::EnsureValidExecuteType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 179 · function

```
void FRigVMTemplateArgument::EnsureValidExecuteType_NoLock(const FRigVMRegistryHandle & InRegistry)
```

AST · строки 179–185

```
181 Перебор — for(TRigVMTypeIndex& TypeIndex : TypeIndices)
183   Вызывает InRegistry->ConvertExecuteContextToBaseType_NoLock(TypeIndex)
```

<a id="sym-728256"></a>

## FRigVMTemplateArgument::UpdateTypeToPermutationsSlow

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 189 · function

```
void FRigVMTemplateArgument::UpdateTypeToPermutationsSlow(const FRigVMRegistryHandle & InRegistry)
```

AST · строки 189–200

```
191 Вызывает TypeToPermutations.Reset()
192 Вызывает TypeToPermutations.Reserve(GetNumTypes_NoLock(InRegistry))
194 Объявляет — int32 TypeIndex = 0;
195 Вызывает ForEachType([&](const TRigVMTypeIndex Type) { TypeToPermutations.FindOrAdd(Type).Add(TypeIndex++); return true; }, InRegistry)
```

<a id="sym-728257"></a>

## FRigVMTemplateArgument::UpdateTypeToPermutationsSlow::__anon6caa224a0202

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 196 · function

```
FRigVMTemplateArgument::UpdateTypeToPermutationsSlow::__anon6caa224a0202(const TRigVMTypeIndex Type)
```

Лямбда AST · строки 196–199

```
195 Захват лямбды — [&]
197 Вызывает TypeToPermutations.FindOrAdd(Type).Add(TypeIndex++)
198 Возвращает true
```

<a id="sym-728258"></a>

## FRigVMTemplateArgument::SupportsTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 202 · function

```
bool FRigVMTemplateArgument::SupportsTypeIndex(TRigVMTypeIndex InTypeIndex,TRigVMTypeIndex * OutTypeIndex) const
```

AST · строки 202–206

```
204 Объявляет — FRigVMRegistryReadLock Lock;
204 Операция — ;
205 Возвращает SupportsTypeIndex_NoLock(Lock, InTypeIndex, OutTypeIndex)
```

<a id="sym-728259"></a>

## FRigVMTemplateArgument::SupportsTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 208 · function

```
bool FRigVMTemplateArgument::SupportsTypeIndex_NoLock(const FRigVMRegistryHandle & InRegistry,TRigVMTypeIndex InTypeIndex,TRigVMTypeIndex * OutTypeIndex) const
```

AST · строки 208–252

```
210 Если (InTypeIndex == INDEX_NONE)
212   Возвращает false
216 Если (InRegistry->IsExecuteType_NoLock(InTypeIndex))
218   Объявляет — const bool bIsArray = InRegistry->IsArrayType_NoLock(InTypeIndex);
219   Записывает в InTypeIndex значение RigVMTypeUtils::TypeIndex::Execute
220   Если (bIsArray)
222     Записывает в InTypeIndex значение InRegistry->GetArrayTypeFromBaseTypeIndex_NoLock(InTypeIndex)
226 Объявляет — const TArray<int32>& Permutations = GetPermutations_NoLock(InTypeIndex, InRegistry);
227 Если (!Permutations.IsEmpty())
229   Если (OutTypeIndex)
231     Записывает в (*OutTypeIndex) значение GetTypeIndex_NoLock(Permutations[0], InRegistry)
233   Возвращает true
237 Объявляет — const TArray<TRigVMTypeIndex>& CompatibleTypes = InRegistry->GetCompatibleTypes_NoLock(InTypeIndex);
238 Перебор — for (const TRigVMTypeIndex& CompatibleTypeIndex : CompatibleTypes)
240   Объявляет — const TArray<int32>& CompatiblePermutations = GetPermutations_NoLock(CompatibleTypeIndex, InRegistry);
241   Если (!CompatiblePermutations.IsEmpty())
243     Если (OutTypeIndex)
245       Записывает в (*OutTypeIndex) значение GetTypeIndex_NoLock(CompatiblePermutations[0], InRegistry)
247     Возвращает true
251 Возвращает false
```

<a id="sym-728260"></a>

## FRigVMTemplateArgument::IsSingleton

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 256 · function

```
bool FRigVMTemplateArgument::IsSingleton(const TArray<int32> & InPermutationIndices) const
```

AST · строки 256–260

```
258 Объявляет — FRigVMRegistryReadLock Lock;
258 Операция — ;
259 Возвращает IsSingleton_NoLock(InPermutationIndices, Lock)
```

<a id="sym-728261"></a>

## FRigVMTemplateArgument::IsSingleton_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 262 · function

```
bool FRigVMTemplateArgument::IsSingleton_NoLock(const TArray<int32> & InPermutationIndices,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 262–290

```
264 Ветка препроцессора — #if WITH_EDITOR
265   Если (TypeToPermutations.Num() == 1)
267     Возвращает true
273 Если (bUseCategories)
275   Возвращает false
278 Объявляет — const bool bUsesPermutations = !InPermutationIndices.IsEmpty();
279 Объявляет — const int32 NumPermutations = bUsesPermutations ? InPermutationIndices.Num() : GetNumTypes_NoLock(InRegistry);
280 Объявляет — const TRigVMTypeIndex InType0 = GetTypeIndex_NoLock(bUsesPermutations ? InPermutationIndices[0] : 0, InRegistry);
281 Цикл — for (int32 PermutationIndex = 1; PermutationIndex < NumPermutations; PermutationIndex++)
283   Если (GetTypeIndex_NoLock(bUsesPermutations ? InPermutationIndices[PermutationIndex] : PermutationIndex, InRegistry) != InType0)
285     Возвращает false
289 Возвращает true
```

<a id="sym-728262"></a>

## FRigVMTemplateArgument::IsExecute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 292 · function

```
bool FRigVMTemplateArgument::IsExecute() const
```

AST · строки 292–295

```
294 Возвращает IsExecute_NoLock(FRigVMRegistryReadLock())
```

<a id="sym-728263"></a>

## FRigVMTemplateArgument::IsExecute_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 297 · function

```
bool FRigVMTemplateArgument::IsExecute_NoLock(const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 297–304

```
299 Объявляет — const int32 FoundAnyNotExec = IndexOfByPredicate([&InRegistry](const TRigVMTypeIndex Type) { return !InRegistry->IsExecuteType_NoLock(Type); }, InRegistry);
303 Возвращает FoundAnyNotExec == INDEX_NONE
```

<a id="sym-728264"></a>

## FRigVMTemplateArgument::IsExecute_NoLock::__anon6caa224a0302

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 300 · function

```
FRigVMTemplateArgument::IsExecute_NoLock::__anon6caa224a0302(const TRigVMTypeIndex Type)
```

Лямбда AST · строки 300–302

```
299 Захват лямбды — [&InRegistry]
301 Возвращает !InRegistry->IsExecuteType_NoLock(Type)
```

<a id="sym-728265"></a>

## FRigVMTemplateArgument::GetArrayType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 306 · function

```
FRigVMTemplateArgument::EArrayType FRigVMTemplateArgument::GetArrayType() const
```

AST · строки 306–309

```
308 Возвращает GetArrayType_NoLock(FRigVMRegistryReadLock())
```

<a id="sym-728266"></a>

## FRigVMTemplateArgument::GetArrayType_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 311 · function

```
FRigVMTemplateArgument::EArrayType FRigVMTemplateArgument::GetArrayType_NoLock(const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 311–353

```
313 Если (CachedArrayType.IsSet())
315   Возвращает CachedArrayType.GetValue()
318 Объявляет — TArray<TRigVMTypeIndex> Types;
318 Вызывает GetAllTypes_NoLock(Types, InRegistry)
320 Объявляет — const int32 NumTypes = Types.Num();
321 Если (NumTypes > 0)
323   Объявляет — const EArrayType ArrayType = InRegistry->IsArrayType_NoLock(Types[0]) ? EArrayType_ArrayValue : EArrayType_SingleValue;
325   Если (IsSingleton_NoLock({}, InRegistry))
327     Записывает в CachedArrayType значение ArrayType
328     Возвращает CachedArrayType.GetValue()
331   Цикл — for(int32 PermutationIndex=1; PermutationIndex<NumTypes;PermutationIndex++)
333     Объявляет — const TRigVMTypeIndex TypeIndex = Types[PermutationIndex];
335     Если (TypeIndex == INDEX_NONE)
337       Переходит к следующей итерации — continue;
340     Объявляет — const EArrayType OtherArrayType = InRegistry->IsArrayType_NoLock(TypeIndex) ? EArrayType_ArrayValue : EArrayType_SingleValue;
341     Если (OtherArrayType != ArrayType)
343       Записывает в CachedArrayType значение EArrayType_Mixed
344       Возвращает CachedArrayType.GetValue()
348   Записывает в CachedArrayType значение ArrayType
349   Возвращает CachedArrayType.GetValue()
352 Возвращает EArrayType_Invalid
```

<a id="sym-728267"></a>

## FRigVMTemplateArgument::GetPermutations

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 357 · function

```
const TArray<int32> & FRigVMTemplateArgument::GetPermutations(const TRigVMTypeIndex InType) const
```

Границы Ctags · строки 357–360

```
359 Возвращает GetPermutations_NoLock(InType, FRigVMRegistryReadLock())
```

<a id="sym-728268"></a>

## FRigVMTemplateArgument::GetPermutations_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 362 · function

```
const TArray<int32> & FRigVMTemplateArgument::GetPermutations_NoLock(const TRigVMTypeIndex InType,const FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 362–388

```
364 Если (const TArray<int32>* Found = TypeToPermutations.Find(InType))
366   Возвращает *Found
369 Объявляет — int32 IndexInTypes = 0;
370 Объявляет — TArray<int32> Permutations;
371 Вызывает ForEachType([&](const TRigVMTypeIndex Type) { if (Type == InType) { Permutations.Add(IndexInTypes); } IndexInTypes++; return true; }, InRegistry)
381 Если (!Permutations.IsEmpty())
383   Возвращает TypeToPermutations.Emplace(InType, MoveTemp(Permutations))
386 Объявляет — static const TArray<int32> Dummy;
387 Возвращает Dummy
```

<a id="sym-728269"></a>

## FRigVMTemplateArgument::GetPermutations_NoLock::__anon6caa224a0402

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 372 · function

```
FRigVMTemplateArgument::GetPermutations_NoLock::__anon6caa224a0402(const TRigVMTypeIndex Type)
```

Лямбда AST · строки 372–379

```
371 Захват лямбды — [&]
373 Если (Type == InType)
375   Вызывает Permutations.Add(IndexInTypes)
377 Операция — IndexInTypes++
378 Возвращает true
```

<a id="sym-728270"></a>

## FRigVMTemplateArgument::InvalidatePermutations

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 390 · function

```
void FRigVMTemplateArgument::InvalidatePermutations(const TRigVMTypeIndex InType)
```

Передаёт управление TypeToPermutations.Remove с аргументами InType. Сам вызов записан как отдельная инструкция.

AST · строки 390–393

```
392 Вызывает TypeToPermutations.Remove(InType)
```

<a id="sym-728271"></a>

## FRigVMTemplateArgument::GetAllTypes

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 397 · function

```
void FRigVMTemplateArgument::GetAllTypes(TArray<TRigVMTypeIndex> & OutTypes) const
```

AST · строки 397–400

```
399 Вызывает GetAllTypes_NoLock(OutTypes, FRigVMRegistryReadLock())
```

<a id="sym-728272"></a>

## FRigVMTemplateArgument::GetAllTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 402 · function

```
void FRigVMTemplateArgument::GetAllTypes_NoLock(TArray<TRigVMTypeIndex> & OutTypes,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 402–429

```
404 Если (!bUseCategories)
406   Записывает в OutTypes значение TypeIndices
407   Завершает вызов без значения
410 Вызывает OutTypes.Reset()
411 Перебор — for (const ETypeCategory Category: TypeCategories)
413   Если (FilterType == nullptr)
415     Вызывает OutTypes.Append(InRegistry->GetTypesForCategory_NoLock(Category))
417   Иначе
419     Объявляет — const TArray<TRigVMTypeIndex>& CategoryTypes = InRegistry->GetTypesForCategory_NoLock(Category);
420     Перебор — for (const TRigVMTypeIndex& Type : CategoryTypes)
422       Если (FilterType(Type, InRegistry))
424         Вызывает OutTypes.Add(Type)
```

<a id="sym-728273"></a>

## FRigVMTemplateArgument::GetTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 431 · function

```
TRigVMTypeIndex FRigVMTemplateArgument::GetTypeIndex(const int32 InIndex) const
```

AST · строки 431–434

```
433 Возвращает GetTypeIndex_NoLock(InIndex, FRigVMRegistryReadLock())
```

<a id="sym-728274"></a>

## FRigVMTemplateArgument::GetTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 436 · function

```
TRigVMTypeIndex FRigVMTemplateArgument::GetTypeIndex_NoLock(const int32 InIndex,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 436–468

```
438 Если (!bUseCategories)
440   Если (TypeIndices.IsEmpty())
442     Возвращает INDEX_NONE
444   Возвращает TypeIndices.IsValidIndex(InIndex) ? TypeIndices[InIndex] : TypeIndices[0]
447 Если (FilterType)
449   Объявляет — TRigVMTypeIndex ValidType = INDEX_NONE;
450   Объявляет — int32 ValidIndex = 0;
451   Вызывает CategoryViews(TypeCategories, InRegistry).ForEachType([this, &ValidIndex, InIndex, &ValidType, &InRegistry](const TRigVMTypeIndex& Type) -> bool { if (FilterType(Type, InRegistry)) { if (ValidIndex == InIndex) { ValidType = Type; return false; } ValidIndex++; } return true; })
464   Возвращает ValidType
467 Возвращает CategoryViews(TypeCategories, InRegistry).GetTypeIndex(InIndex)
```

<a id="sym-728275"></a>

## FRigVMTemplateArgument::GetTypeIndex_NoLock::__anon6caa224a0502

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 452 · function

```
bool FRigVMTemplateArgument::GetTypeIndex_NoLock::__anon6caa224a0502(const TRigVMTypeIndex& Type)
```

Лямбда AST · строки 452–463

```
451 Захват лямбды — [this, &ValidIndex, InIndex, &ValidType, &InRegistry]
453 Если (FilterType(Type, InRegistry))
455   Если (ValidIndex == InIndex)
457     Записывает в ValidType значение Type
458     Возвращает false
460   Операция — ValidIndex++
462 Возвращает true
```

<a id="sym-728276"></a>

## FRigVMTemplateArgument::TryToGetTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 470 · function

```
TOptional<TRigVMTypeIndex> FRigVMTemplateArgument::TryToGetTypeIndex(const int32 InIndex) const
```

AST · строки 470–473

```
472 Возвращает TryToGetTypeIndex_NoLock(InIndex, FRigVMRegistryReadLock())
```

<a id="sym-728277"></a>

## FRigVMTemplateArgument::TryToGetTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 475 · function

```
TOptional<TRigVMTypeIndex> FRigVMTemplateArgument::TryToGetTypeIndex_NoLock(const int32 InIndex,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 475–487

```
477 Если (IsSingleton_NoLock({}, InRegistry))
479   Возвращает GetTypeIndex_NoLock(0, InRegistry)
481 Объявляет — const TRigVMTypeIndex TypeIndex = GetTypeIndex_NoLock(InIndex, InRegistry);
482 Если (TypeIndex != INDEX_NONE)
484   Возвращает TypeIndex
486 Возвращает TOptional<TRigVMTypeIndex>()
```

<a id="sym-728278"></a>

## FRigVMTemplateArgument::FindTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 489 · function

```
int32 FRigVMTemplateArgument::FindTypeIndex(const TRigVMTypeIndex InTypeIndex,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 489–521

```
491 Если (!bUseCategories)
493   Возвращает TypeIndices.IndexOfByKey(InTypeIndex)
496 Если (FilterType)
498   Объявляет — bool bFound = false;
499   Объявляет — int32 ValidIndex = 0;
500   Вызывает CategoryViews(TypeCategories, InRegistry).ForEachType([this, &ValidIndex, &bFound, InTypeIndex, &InRegistry](const TRigVMTypeIndex& Type) -> bool { if (Type == InTypeIndex) { bFound = true; return false; } if (FilterType(Type, InRegistry)) { ValidIndex++; } return true; })
513   Если (bFound)
515     Возвращает ValidIndex
517   Возвращает INDEX_NONE
520 Возвращает CategoryViews(TypeCategories, InRegistry).FindIndex(InTypeIndex)
```

<a id="sym-728279"></a>

## FRigVMTemplateArgument::FindTypeIndex::__anon6caa224a0602

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 501 · function

```
bool FRigVMTemplateArgument::FindTypeIndex::__anon6caa224a0602(const TRigVMTypeIndex& Type)
```

Лямбда AST · строки 501–512

```
500 Захват лямбды — [this, &ValidIndex, &bFound, InTypeIndex, &InRegistry]
502 Если (Type == InTypeIndex)
504   Записывает в bFound значение true
505   Возвращает false
507 Если (FilterType(Type, InRegistry))
509   Операция — ValidIndex++
511 Возвращает true
```

<a id="sym-728280"></a>

## FRigVMTemplateArgument::GetNumTypes

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 523 · function

```
int32 FRigVMTemplateArgument::GetNumTypes(const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 523–548

```
525 Если (!bUseCategories)
527   Возвращает TypeIndices.Num()
530 Если (FilterType)
532   Объявляет — int32 NumTypes = 0;
533   Вызывает CategoryViews(TypeCategories, InRegistry).ForEachType([this, &NumTypes, &InRegistry](const TRigVMTypeIndex& Type) -> bool { if (FilterType(Type, InRegistry)) { NumTypes++; } return true; })
541   Возвращает NumTypes
544 Возвращает Algo::Accumulate(TypeCategories, 0, [&InRegistry](int32 Sum, const ETypeCategory Category) { return Sum + InRegistry->GetTypesForCategory_NoLock(Category).Num(); })
```

<a id="sym-728281"></a>

## FRigVMTemplateArgument::GetNumTypes::__anon6caa224a0702

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 534 · function

```
bool FRigVMTemplateArgument::GetNumTypes::__anon6caa224a0702(const TRigVMTypeIndex& Type)
```

Лямбда AST · строки 534–540

```
533 Захват лямбды — [this, &NumTypes, &InRegistry]
535 Если (FilterType(Type, InRegistry))
537   Операция — NumTypes++
539 Возвращает true
```

<a id="sym-728282"></a>

## FRigVMTemplateArgument::GetNumTypes::__anon6caa224a0802

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 545 · function

```
FRigVMTemplateArgument::GetNumTypes::__anon6caa224a0802(int32 Sum, const ETypeCategory Category)
```

Лямбда AST · строки 545–547

```
544 Захват лямбды — [&InRegistry]
546 Возвращает Sum + InRegistry->GetTypesForCategory_NoLock(Category).Num()
```

<a id="sym-728283"></a>

## FRigVMTemplateArgument::GetNumTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 550 · function

```
int32 FRigVMTemplateArgument::GetNumTypes_NoLock(const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 550–576

```
552 Если (!bUseCategories)
554   Возвращает TypeIndices.Num()
558 Если (FilterType)
560   Объявляет — int32 NumTypes = 0;
561   Вызывает CategoryViews(TypeCategories, InRegistry).ForEachType([this, &NumTypes, &InRegistry](const TRigVMTypeIndex& Type) -> bool { if (FilterType(Type, InRegistry)) { NumTypes++; } return true; })
569   Возвращает NumTypes
572 Возвращает Algo::Accumulate(TypeCategories, 0, [&InRegistry](int32 Sum, const ETypeCategory Category) { return Sum + InRegistry->GetTypesForCategory_NoLock(Category).Num(); })
```

<a id="sym-728284"></a>

## FRigVMTemplateArgument::GetNumTypes_NoLock::__anon6caa224a0902

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 562 · function

```
bool FRigVMTemplateArgument::GetNumTypes_NoLock::__anon6caa224a0902(const TRigVMTypeIndex& Type)
```

Лямбда AST · строки 562–568

```
561 Захват лямбды — [this, &NumTypes, &InRegistry]
563 Если (FilterType(Type, InRegistry))
565   Операция — NumTypes++
567 Возвращает true
```

<a id="sym-728285"></a>

## FRigVMTemplateArgument::GetNumTypes_NoLock::__anon6caa224a0a02

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 573 · function

```
FRigVMTemplateArgument::GetNumTypes_NoLock::__anon6caa224a0a02(int32 Sum, const ETypeCategory Category)
```

Лямбда AST · строки 573–575

```
572 Захват лямбды — [&InRegistry]
574 Возвращает Sum + InRegistry->GetTypesForCategory_NoLock(Category).Num()
```

<a id="sym-728286"></a>

## FRigVMTemplateArgument::AddTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 578 · function

```
void FRigVMTemplateArgument::AddTypeIndex(const TRigVMTypeIndex InTypeIndex)
```

AST · строки 578–582

```
580 Вызывает ensure( TypeCategories.IsEmpty() )
581 Вызывает TypeIndices.AddUnique(InTypeIndex)
```

<a id="sym-728287"></a>

## FRigVMTemplateArgument::RemoveType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 584 · function

```
void FRigVMTemplateArgument::RemoveType(const int32 InIndex)
```

AST · строки 584–588

```
586 Вызывает ensure( TypeCategories.IsEmpty() )
587 Вызывает TypeIndices.RemoveAt(InIndex)
```

<a id="sym-728288"></a>

## FRigVMTemplateArgument::ForEachType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 590 · function

```
void FRigVMTemplateArgument::ForEachType(TFunction<bool (const TRigVMTypeIndex InType)> && InCallback,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 590–611

```
592 Если (!bUseCategories)
594   Возвращает Algo::ForEach(TypeIndices, InCallback)
597 Если (FilterType)
599   Вызывает CategoryViews(TypeCategories, InRegistry).ForEachType([this, InCallback, &InRegistry](const TRigVMTypeIndex Type) { if (FilterType(Type, InRegistry)) { return InCallback(Type); } return true; })
607   Завершает вызов без значения
610 Возвращает CategoryViews(TypeCategories, InRegistry).ForEachType(MoveTemp(InCallback))
```

<a id="sym-728289"></a>

## FRigVMTemplateArgument::ForEachType::__anon6caa224a0b02

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 600 · function

```
FRigVMTemplateArgument::ForEachType::__anon6caa224a0b02(const TRigVMTypeIndex Type)
```

Лямбда AST · строки 600–606

```
599 Захват лямбды — [this, InCallback, &InRegistry]
601 Если (FilterType(Type, InRegistry))
603   Возвращает InCallback(Type)
605 Возвращает true
```

<a id="sym-728290"></a>

## FRigVMTemplateArgument::GetSupportedTypeIndices

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 613 · function

```
TArray<TRigVMTypeIndex> FRigVMTemplateArgument::GetSupportedTypeIndices(const TArray<int32> & InPermutationIndices) const
```

AST · строки 613–616

```
615 Возвращает GetSupportedTypeIndices_NoLock(InPermutationIndices, FRigVMRegistryReadLock())
```

<a id="sym-728291"></a>

## FRigVMTemplateArgument::GetSupportedTypeIndices_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 618 · function

```
TArray<TRigVMTypeIndex> FRigVMTemplateArgument::GetSupportedTypeIndices_NoLock(const TArray<int32> & InPermutationIndices,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 618–666

```
620 Ветка препроцессора — #if UE_RIGVM_DEBUG_TYPEINDEX
621   Объявляет — auto UpdateTypeIndex = [&InRegistry](const TRigVMTypeIndex& TypeIndex) -> TRigVMTypeIndex { if(TypeIndex.Name.IsNone()) { return InRegistry->GetTypeIndex_NoLock(InRegistry->GetType_NoLock(TypeIndex)); } return TypeIndex; };
631 Объявляет — TSet<TRigVMTypeIndex> SupportedTypes;
632 Если (InPermutationIndices.IsEmpty())
634   Вызывает ForEachType([&](const TRigVMTypeIndex TypeIndex) { // INDEX_NONE indicates deleted permutation if (TypeIndex != INDEX_NONE) { #if UE_RIGVM_DEBUG_TYPEINDEX SupportedTypes.Add(UpdateTypeIndex(TypeIndex)); #else SupportedTypes.Add(TypeIndex); #endif } return true; }, InRegistry)
648 Иначе
650   Вызывает SupportedTypes.Reserve(InPermutationIndices.Num())
651   Перебор — for(const int32 PermutationIndex : InPermutationIndices)
654     Объявляет — const TRigVMTypeIndex TypeIndex = GetTypeIndex_NoLock(PermutationIndex, InRegistry);
655     Если (TypeIndex != INDEX_NONE)
657       Ветка препроцессора — #if UE_RIGVM_DEBUG_TYPEINDEX
658         Вызывает SupportedTypes.Add(UpdateTypeIndex(TypeIndex))
659         Ветка препроцессора — #else
660           Вызывает SupportedTypes.Add(TypeIndex)
665 Возвращает SupportedTypes.Array()
```

<a id="sym-728292"></a>

## FRigVMTemplateArgument::GetSupportedTypeIndices_NoLock::__anon6caa224a0c02

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 622 · function

```
TRigVMTypeIndex FRigVMTemplateArgument::GetSupportedTypeIndices_NoLock::__anon6caa224a0c02(const TRigVMTypeIndex& TypeIndex)
```

Лямбда AST · строки 622–628

```
621 Захват лямбды — [&InRegistry]
623 Если (TypeIndex.Name.IsNone())
625   Возвращает InRegistry->GetTypeIndex_NoLock(InRegistry->GetType_NoLock(TypeIndex))
627 Возвращает TypeIndex
```

<a id="sym-728293"></a>

## FRigVMTemplateArgument::GetSupportedTypeIndices_NoLock::__anon6caa224a0d02

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 635 · function

```
FRigVMTemplateArgument::GetSupportedTypeIndices_NoLock::__anon6caa224a0d02(const TRigVMTypeIndex TypeIndex)
```

Лямбда AST · строки 635–646

```
634 Захват лямбды — [&]
637 Если (TypeIndex != INDEX_NONE)
639   Ветка препроцессора — #if UE_RIGVM_DEBUG_TYPEINDEX
640     Вызывает SupportedTypes.Add(UpdateTypeIndex(TypeIndex))
641     Ветка препроцессора — #else
642       Вызывает SupportedTypes.Add(TypeIndex)
645 Возвращает true
```

<a id="sym-728294"></a>

## FRigVMTemplateArgument::GetSupportedTypeStrings

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 670 · function

```
TArray<FString> FRigVMTemplateArgument::GetSupportedTypeStrings(const TArray<int32> & InPermutationIndices) const
```

AST · строки 670–673

```
672 Возвращает GetSupportedTypeStrings_NoLock(InPermutationIndices, FRigVMRegistryReadLock())
```

<a id="sym-728295"></a>

## FRigVMTemplateArgument::GetSupportedTypeStrings_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 675 · function

```
TArray<FString> FRigVMTemplateArgument::GetSupportedTypeStrings_NoLock(const TArray<int32> & InPermutationIndices,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 675–705

```
677 Объявляет — TArray<FString> SupportedTypes;
678 Если (InPermutationIndices.IsEmpty())
680   Вызывает ForEachType([&InRegistry, &SupportedTypes](const TRigVMTypeIndex TypeIndex) { // INDEX_NONE indicates deleted permutation if (TypeIndex != INDEX_NONE) { const FString TypeString = InRegistry->GetType_NoLock(TypeIndex).CPPType.ToString(); SupportedTypes.AddUnique(TypeString); } return true; }, InRegistry)
691 Иначе
693   Перебор — for(const int32 PermutationIndex : InPermutationIndices)
695     Объявляет — const TRigVMTypeIndex TypeIndex = GetTypeIndex_NoLock(PermutationIndex, InRegistry);
697     Если (TypeIndex != INDEX_NONE)
699       Объявляет — const FString TypeString = InRegistry->GetType_NoLock(TypeIndex).CPPType.ToString();
700       Вызывает SupportedTypes.AddUnique(TypeString)
704 Возвращает SupportedTypes
```

<a id="sym-728296"></a>

## FRigVMTemplateArgument::GetSupportedTypeStrings_NoLock::__anon6caa224a0e02

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 681 · function

```
FRigVMTemplateArgument::GetSupportedTypeStrings_NoLock::__anon6caa224a0e02(const TRigVMTypeIndex TypeIndex)
```

Лямбда AST · строки 681–689

```
680 Захват лямбды — [&InRegistry, &SupportedTypes]
683 Если (TypeIndex != INDEX_NONE)
685   Объявляет — const FString TypeString = InRegistry->GetType_NoLock(TypeIndex).CPPType.ToString();
686   Вызывает SupportedTypes.AddUnique(TypeString)
688 Возвращает true
```

<a id="sym-728297"></a>

## FRigVMTemplateArgument::CategoryViews::CategoryViews

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 710 · function

```
FRigVMTemplateArgument::CategoryViews::CategoryViews(const TArray<ETypeCategory> & InCategories,const FRigVMRegistryHandle & InRegistry)
```

Границы Ctags · строки 710–717

```
712 Вызывает Types.Reserve(InCategories.Num())
713 Перебор — for (const ETypeCategory Category: InCategories)
715   Вызывает Types.Emplace(InRegistry->GetTypesForCategory_NoLock(Category))
```

<a id="sym-728298"></a>

## FRigVMTemplateArgument::CategoryViews::ForEachType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 719 · function

```
void FRigVMTemplateArgument::CategoryViews::ForEachType(TFunction<bool (const TRigVMTypeIndex InType)> && InCallback) const
```

Границы Ctags · строки 719–731

```
721 Перебор — for (const TArrayView<const TRigVMTypeIndex>& TypeView: Types)
723   Перебор — for (const TRigVMTypeIndex& TypeIndex : TypeView)
725     Если (!InCallback(TypeIndex))
727       Завершает вызов без значения
```

<a id="sym-728299"></a>

## FRigVMTemplateArgument::CategoryViews::GetTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 733 · function

```
TRigVMTypeIndex FRigVMTemplateArgument::CategoryViews::GetTypeIndex(int32 InIndex) const
```

Границы Ctags · строки 733–744

```
735 Перебор — for (const TArrayView<const TRigVMTypeIndex>& TypeView: Types)
737   Если (TypeView.IsValidIndex(InIndex))
739     Возвращает TypeView[InIndex]
741   Обновляет InIndex операцией -= с TypeView.Num()
743 Возвращает INDEX_NONE
```

<a id="sym-728300"></a>

## FRigVMTemplateArgument::CategoryViews::FindIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 746 · function

```
int32 FRigVMTemplateArgument::CategoryViews::FindIndex(const TRigVMTypeIndex InTypeIndex) const
```

Границы Ctags · строки 746–759

```
748 Объявляет — int32 Offset = 0;
749 Перебор — for (const TArrayView<const TRigVMTypeIndex>& TypeView: Types)
751   Объявляет — const int32 Found = TypeView.IndexOfByKey(InTypeIndex);
752   Если (Found != INDEX_NONE)
754     Возвращает Found + Offset
756   Обновляет Offset операцией += с TypeView.Num()
758 Возвращает INDEX_NONE
```

<a id="sym-728301"></a>

## __anon6caa224a0f02

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 768 · function

```
__anon6caa224a0f02(const FName InName, ERigVMPinDirection InDirection, const FRigVMRegistryHandle& InRegistry)
```

Лямбда AST · строки 768–768

```
768 Захват лямбды — [InTypeIndices]
768 Возвращает FRigVMTemplateArgument(InName, InDirection, InTypeIndices, InRegistry)
```

<a id="sym-728302"></a>

## FRigVMTemplateArgumentInfo::FRigVMTemplateArgumentInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 765 · function

```
FRigVMTemplateArgumentInfo::FRigVMTemplateArgumentInfo(const FName InName,ERigVMPinDirection InDirection,const TArray<TRigVMTypeIndex> & InTypeIndices)
```

AST · строки 765–769

```
766 Инициализирует — : Name(InName) , Direction(InDirection) , FactoryCallback([InTypeIndices](const FName InName, ERigVMPinDirection InDirection, const FRigVMRegistryHandle& InRegistry){ return FRigVMTemplateArgument(InName, InDirection, InTypeIndices, InRegistry); } )
769 Пустое тело функции.
```

<a id="sym-728303"></a>

## __anon6caa224a1002

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 774 · function

```
__anon6caa224a1002(const FName InName, ERigVMPinDirection InDirection, const FRigVMRegistryHandle& InRegistry)
```

Лямбда AST · строки 774–774

```
774 Захват лямбды — [InTypeIndex]
774 Возвращает FRigVMTemplateArgument(InName, InDirection, InTypeIndex, InRegistry)
```

<a id="sym-728304"></a>

## FRigVMTemplateArgumentInfo::FRigVMTemplateArgumentInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 771 · function

```
FRigVMTemplateArgumentInfo::FRigVMTemplateArgumentInfo(const FName InName,ERigVMPinDirection InDirection,TRigVMTypeIndex InTypeIndex)
```

AST · строки 771–775

```
772 Инициализирует — : Name(InName) , Direction(InDirection) , FactoryCallback( [InTypeIndex](const FName InName, ERigVMPinDirection InDirection, const FRigVMRegistryHandle& InRegistry){ return FRigVMTemplateArgument(InName, InDirection, InTypeIndex, InRegistry); } )
775 Пустое тело функции.
```

<a id="sym-728305"></a>

## __anon6caa224a1102

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 783 · function

```
__anon6caa224a1102(const FName InName, ERigVMPinDirection InDirection, const FRigVMRegistryHandle& InRegistry)
```

Лямбда AST · строки 783–783

```
783 Захват лямбды — [InTypeCategories, InTypeFilter]
783 Возвращает FRigVMTemplateArgument(InName, InDirection, InTypeCategories, InTypeFilter, InRegistry)
```

<a id="sym-728306"></a>

## FRigVMTemplateArgumentInfo::FRigVMTemplateArgumentInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 777 · function

```
FRigVMTemplateArgumentInfo::FRigVMTemplateArgumentInfo(const FName InName,ERigVMPinDirection InDirection,const TArray<FRigVMTemplateArgument::ETypeCategory> & InTypeCategories,TypeFilterCallback InTypeFilter)
```

AST · строки 777–784

```
781 Инициализирует — : Name(InName) , Direction(InDirection) , FactoryCallback([InTypeCategories, InTypeFilter](const FName InName, ERigVMPinDirection InDirection, const FRigVMRegistryHandle& InRegistry){ return FRigVMTemplateArgument(InName, InDirection, InTypeCategories, InTypeFilter, InRegistry); })
784 Пустое тело функции.
```

<a id="sym-728307"></a>

## FRigVMTemplateArgumentInfo::FRigVMTemplateArgumentInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 786 · function

```
FRigVMTemplateArgumentInfo::FRigVMTemplateArgumentInfo(const FName InName,ERigVMPinDirection InDirection)
```

AST · строки 786–789

```
787 Инициализирует — : Name(InName) , Direction(InDirection)
789 Пустое тело функции.
```

<a id="sym-728308"></a>

## FRigVMTemplateArgumentInfo::FRigVMTemplateArgumentInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 791 · function

```
FRigVMTemplateArgumentInfo::FRigVMTemplateArgumentInfo(const FName InName,ERigVMPinDirection InDirection,ArgumentCallback && InCallback)
```

AST · строки 791–795

```
792 Инициализирует — : Name(InName) , Direction(InDirection) , FactoryCallback(InCallback)
795 Пустое тело функции.
```

<a id="sym-728309"></a>

## FRigVMTemplateArgumentInfo::MakeFlattenedFromTypeIndices

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 797 · function

```
FRigVMTemplateArgumentInfo FRigVMTemplateArgumentInfo::MakeFlattenedFromTypeIndices(const FName InName,ERigVMPinDirection InDirection,const TArray<TRigVMTypeIndex> & InTypeIndices)
```

AST · строки 797–802

```
799 Объявляет — FRigVMTemplateArgumentInfo Info(InName, InDirection);
800 Записывает в Info.TypeIndices значение InTypeIndices
801 Возвращает Info
```

<a id="sym-728310"></a>

## FRigVMTemplateArgumentInfo::GetArgument

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 804 · function

```
FRigVMTemplateArgument FRigVMTemplateArgumentInfo::GetArgument() const
```

AST · строки 804–807

```
806 Возвращает GetArgument_NoLock(FRigVMRegistryReadLock())
```

<a id="sym-728311"></a>

## FRigVMTemplateArgumentInfo::GetArgument_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 809 · function

```
FRigVMTemplateArgument FRigVMTemplateArgumentInfo::GetArgument_NoLock(const FRigVMRegistryHandle & InRegistry) const
```

AST с фрагментами · строки 809–819

```
811 Если (!TypeIndices.IsEmpty())
813   Возвращает FRigVMTemplateArgument(Name, Direction, TypeIndices, InRegistry)
816 Вызывает check (FactoryCallback)
817 Объявляет — FRigVMTemplateArgument Argument = FactoryCallback(Name, Direction, InRegistry);
818 Возвращает MoveTemp(Argument)
```

<a id="sym-728312"></a>

## FRigVMTemplateArgumentInfo::ComputeTemplateNotation

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 821 · function

```
FName FRigVMTemplateArgumentInfo::ComputeTemplateNotation(const FName InTemplateName,const TArray<FRigVMTemplateArgumentInfo> & InInfos)
```

AST · строки 821–842

```
823 Если (InInfos.IsEmpty())
825   Возвращает NAME_None
828 Объявляет — TArray<FString> ArgumentNotations;
829 Вызывает Algo::TransformIf( InInfos, ArgumentNotations, [](const FRigVMTemplateArgumentInfo& Info){ return Info.Direction != ERigVMPinDirection::Invalid && Info.Direction != ERigVMPinDirection::Hidden; }, [](const FRigVMTemplateArgumentInfo& Info){ return FRigVMTemplate::GetArgumentNotation(Info.Name, Info.Direction); } )
836 Если (ArgumentNotations.IsEmpty())
838   Возвращает NAME_None
841 Возвращает *RigVMStringUtils::MakeTemplateNotation(InTemplateName.ToString(), ArgumentNotations)
```

<a id="sym-728313"></a>

## FRigVMTemplateArgumentInfo::ComputeTemplateNotation::__anon6caa224a1202

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 832 · function

```
FRigVMTemplateArgumentInfo::ComputeTemplateNotation::__anon6caa224a1202(const FRigVMTemplateArgumentInfo& Info)
```

Лямбда AST · строки 832–832

```
832 Захват лямбды — []
832 Возвращает Info.Direction != ERigVMPinDirection::Invalid && Info.Direction != ERigVMPinDirection::Hidden
```

<a id="sym-728314"></a>

## FRigVMTemplateArgumentInfo::ComputeTemplateNotation::__anon6caa224a1302

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 833 · function

```
FRigVMTemplateArgumentInfo::ComputeTemplateNotation::__anon6caa224a1302(const FRigVMTemplateArgumentInfo& Info)
```

Лямбда AST · строки 833–833

```
833 Захват лямбды — []
833 Возвращает FRigVMTemplate::GetArgumentNotation(Info.Name, Info.Direction)
```

<a id="sym-728315"></a>

## FRigVMTemplateArgumentInfo::GetTypesFromCategories

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 844 · function

```
TArray<TRigVMTypeIndex> FRigVMTemplateArgumentInfo::GetTypesFromCategories(const TArray<FRigVMTemplateArgument::ETypeCategory> & InTypeCategories,const FRigVMTemplateArgument::FTypeFilter & InTypeFilter)
```

AST · строки 844–849

```
848 Возвращает GetTypesFromCategories_NoLock(InTypeCategories, InTypeFilter, FRigVMRegistryReadLock())
```

<a id="sym-728316"></a>

## FRigVMTemplateArgumentInfo::GetTypesFromCategories_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 851 · function

```
TArray<TRigVMTypeIndex> FRigVMTemplateArgumentInfo::GetTypesFromCategories_NoLock(const TArray<FRigVMTemplateArgument::ETypeCategory> & InTypeCategories,const FRigVMTemplateArgument::FTypeFilter & InTypeFilter,const FRigVMRegistryHandle & InRegistry)
```

AST · строки 851–891

```
856 Объявляет — TSet<TRigVMTypeIndex> AllTypes;
860 Объявляет — int32 NumTypes = 0;
861 Перебор — for (const FRigVMTemplateArgument::ETypeCategory TypeCategory : InTypeCategories)
863   Обновляет NumTypes операцией += с InRegistry->GetTypesForCategory_NoLock(TypeCategory).Num()
865 Вызывает AllTypes.Reserve(NumTypes)
868 Перебор — for (const FRigVMTemplateArgument::ETypeCategory TypeCategory : InTypeCategories)
870   Вызывает AllTypes.Append(InRegistry->GetTypesForCategory_NoLock(TypeCategory))
873 Объявляет — TArray<TRigVMTypeIndex> Types;
874 Если (!InTypeFilter.IsBound())
876   Записывает в Types значение AllTypes.Array()
878 Иначе
880   Вызывает Types.Reserve(AllTypes.Num())
881   Перебор — for (const TRigVMTypeIndex& Type : AllTypes)
883     Если (InTypeFilter.Execute(Type, InRegistry))
885       Вызывает Types.Add(Type)
890 Возвращает MoveTemp(Types)
```

<a id="sym-728317"></a>

## FRigVMTemplate::FRigVMTemplate

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 895 · function

```
FRigVMTemplate::FRigVMTemplate()
```

AST · строки 895–902

```
896 Инициализирует — : Index(INDEX_NONE) , Notation(NAME_None) , Hash(UINT32_MAX) , OwnerRegistry(nullptr)
900 Пустое тело функции.
```

<a id="sym-728318"></a>

## FRigVMTemplate::FRigVMTemplate

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 904 · function

```
FRigVMTemplate::FRigVMTemplate(UScriptStruct * InStruct,const FString & InTemplateName,int32 InFunctionIndex,FRigVMRegistryHandle & InRegistry)
```

AST · строки 904–957

```
905 Инициализирует — : Index(INDEX_NONE) , Notation(NAME_None) , Hash(UINT32_MAX) , OwnerRegistry(InRegistry.GetRegistry())
910 Объявляет — TArray<FString> ArgumentNotations;
913 Объявляет — TArray<UStruct*> Structs = GetSuperStructs(InStruct, true);
914 Перебор — for(UStruct* Struct : Structs)
917   Цикл — for (TFieldIterator<FProperty> It(Struct, EFieldIterationFlags::None); It; ++It)
919     Объявляет — FRigVMTemplateArgument Argument = FRigVMTemplateArgument::Make_NoLock(*It, InRegistry);
920     Записывает в Argument.Index значение Arguments.Num()
922     Если (!Argument.IsExecute_NoLock(InRegistry) && IsValidArgumentForTemplate(Argument.GetDirection()) && Argument.GetDirection() != ERigVMPinDirection::Hidden)
924       Вызывает Arguments.Add(Argument)
931 Цикл — for (TFieldIterator<FProperty> It(InStruct); It; ++It)
933   Если (const FRigVMTemplateArgument* Argument = FindArgument(It->GetFName()))
935     Если (!Argument->IsExecute_NoLock(InRegistry) && Argument->GetDirection() != ERigVMPinDirection::Hidden)
937       Вызывает ArgumentNotations.Add(GetArgumentNotation(Argument->Name, Argument->Direction))
942 Если (ArgumentNotations.Num() > 0)
944   Объявляет — const FString NotationStr = RigVMStringUtils::MakeTemplateNotation(InTemplateName, ArgumentNotations);
945   Записывает в Notation значение *NotationStr
946   Если (InFunctionIndex != INDEX_NONE)
948     Вызывает Permutations.Add(InFunctionIndex)
949     Перебор — for (const FRigVMTemplateArgument& Argument : Arguments)
951       Вызывает check(Argument.TypeIndices.Num() == 1)
955   Вызывает UpdateTypesHashToPermutation(Permutations.Num()-1, InRegistry)
```

<a id="sym-728319"></a>

## FRigVMTemplate::FRigVMTemplate

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 959 · function

```
FRigVMTemplate::FRigVMTemplate(const FName & InTemplateName,const TArray<FRigVMTemplateArgumentInfo> & InInfos,const FRigVMRegistryHandle & InRegistry)
```

AST · строки 959–977

```
960 Инициализирует — : Index(INDEX_NONE) , Notation(NAME_None) , Hash(UINT32_MAX) , OwnerRegistry(const_cast<FRigVMRegistry_NoLock*>(InRegistry.GetRegistry()))
965 Перебор — for (const FRigVMTemplateArgumentInfo& InInfo : InInfos)
967   Если (IsValidArgumentForTemplate(InInfo.Direction))
969     Объявляет — FRigVMTemplateArgument Argument = InInfo.GetArgument_NoLock(InRegistry);
970     Записывает в Argument.Index значение Arguments.Num()
971     Вызывает Arguments.Emplace(MoveTemp(Argument))
975 Записывает в Notation значение FRigVMTemplateArgumentInfo::ComputeTemplateNotation(InTemplateName, InInfos)
976 Вызывает UpdateTypesHashToPermutation(Permutations.Num()-1, InRegistry)
```

<a id="sym-728320"></a>

## FRigVMTemplate::GetColorFromMetadata

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 979 · function

```
FLinearColor FRigVMTemplate::GetColorFromMetadata(FString InMetadata)
```

AST · строки 979–1004

```
981 Объявляет — FLinearColor Color = FLinearColor::Black;
983 Объявляет — FString Metadata = InMetadata;
984 Вызывает Metadata.TrimStartAndEndInline()
985 Объявляет — static const FString SplitString(TEXT(" "));
986 Объявляет — FString Red, Green, Blue, GreenAndBlue;
987 Если (Metadata.Split(SplitString, &Red, &GreenAndBlue))
989   Вызывает Red.TrimEndInline()
990   Вызывает GreenAndBlue.TrimStartInline()
991   Если (GreenAndBlue.Split(SplitString, &Green, &Blue))
993     Вызывает Green.TrimEndInline()
994     Вызывает Blue.TrimStartInline()
996     Объявляет — const float RedValue = FCString::Atof(*Red);
997     Объявляет — const float GreenValue = FCString::Atof(*Green);
998     Объявляет — const float BlueValue = FCString::Atof(*Blue);
999     Записывает в Color значение FLinearColor(RedValue, GreenValue, BlueValue)
1003 Возвращает Color
```

<a id="sym-728321"></a>

## FRigVMTemplate::IsValidArgumentForTemplate

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1006 · function

```
bool FRigVMTemplate::IsValidArgumentForTemplate(const ERigVMPinDirection InDirection)
```

Результат определяет оператор != для левого операнда InDirection и правого операнда ERigVMPinDirection::Invalid.

AST · строки 1006–1009

```
1008 Возвращает InDirection != ERigVMPinDirection::Invalid
```

<a id="sym-728322"></a>

## FRigVMTemplate::GetDirectionPrefix

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1012 · function

```
const FString & FRigVMTemplate::GetDirectionPrefix(const ERigVMPinDirection InDirection)
```

Границы Ctags · строки 1012–1041

```
1014 Объявляет — static const FString EmptyPrefix = FString();
1015 Объявляет — static const FString InPrefix = TEXT("in ");
1016 Объявляет — static const FString OutPrefix = TEXT("out ");
1017 Объявляет — static const FString IOPrefix = TEXT("io ");
1019 Выбор ветви — switch(InDirection)
1021   Ветка ERigVMPinDirection::Input
1022   Ветка ERigVMPinDirection::Visible
1024     Возвращает InPrefix
1026   Ветка ERigVMPinDirection::Output
1028     Возвращает OutPrefix
1030   Ветка ERigVMPinDirection::IO
1032     Возвращает IOPrefix
1034   Ветка default
1036     Выходит из ближайшего цикла или switch — break;
1040 Возвращает EmptyPrefix
```

<a id="sym-728323"></a>

## FRigVMTemplate::GetArgumentNotation

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1043 · function

```
FString FRigVMTemplate::GetArgumentNotation(const FName InName,const ERigVMPinDirection InDirection)
```

AST · строки 1043–1046

```
1045 Возвращает GetDirectionPrefix(InDirection) + InName.ToString()
```

<a id="sym-728324"></a>

## FRigVMTemplate::ComputeNotationFromArguments

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1048 · function

```
void FRigVMTemplate::ComputeNotationFromArguments(const FString & InTemplateName)
```

AST · строки 1048–1061

```
1050 Объявляет — TArray<FString> ArgumentNotations;
1051 Перебор — for (const FRigVMTemplateArgument& Argument : Arguments)
1053   Если (IsValidArgumentForTemplate(Argument.GetDirection()))
1055     Вызывает ArgumentNotations.Add(GetArgumentNotation(Argument.Name, Argument.Direction))
1059 Объявляет — const FString NotationStr = RigVMStringUtils::MakeTemplateNotation(InTemplateName, ArgumentNotations);
1060 Записывает в Notation значение *NotationStr
```

<a id="sym-728325"></a>

## FRigVMTemplate::GetSuperStructs

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1063 · function

```
TArray<UStruct * > FRigVMTemplate::GetSuperStructs(UStruct * InStruct,bool bIncludeLeaf)
```

AST · строки 1063–1085

```
1066 Объявляет — TArray<UStruct*> SuperStructs = {InStruct};
1067 Цикл с условием — while(true)
1069   Если (UStruct* SuperStruct = SuperStructs[0]->GetSuperStruct())
1071     Вызывает SuperStructs.Insert(SuperStruct, 0)
1073   Иначе
1075     Выходит из ближайшего цикла или switch — break;
1079 Если (!bIncludeLeaf)
1081   Вызывает SuperStructs.Remove(SuperStructs.Last())
1084 Возвращает SuperStructs
```

<a id="sym-728326"></a>

## FRigVMTemplate::GetArgumentTypesFromString

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1087 · function

```
FRigVMTemplate::FTypeMap FRigVMTemplate::GetArgumentTypesFromString(const FString & InTypeString,const FRigVMUserDefinedTypeResolver * InTypeResolver) const
```

AST · строки 1087–1091

```
1089 Объявляет — FRigVMRegistryWriteLock Lock;
1090 Возвращает GetArgumentTypesFromString_NoLock(InTypeString, InTypeResolver, Lock)
```

<a id="sym-728327"></a>

## FRigVMTemplate::GetArgumentTypesFromString_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1093 · function

```
FRigVMTemplate::FTypeMap FRigVMTemplate::GetArgumentTypesFromString_NoLock(const FString & InTypeString,const FRigVMUserDefinedTypeResolver * InTypeResolver,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 1093–1150

```
1095 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
1097 Объявляет — FTypeMap Types;
1098 Если (!InTypeString.IsEmpty())
1100   Объявляет — FString Left, Right = InTypeString;
1101   Цикл с условием — while(!Right.IsEmpty())
1103     Если (!Right.Split(TEXT(","), &Left, &Right))
1105       Записывает в Left значение Right
1106       Вызывает Right.Reset()
1109     Объявляет — FString ArgumentName, TypeName;
1110     Если (Left.Split(TEXT(":"), &ArgumentName, &TypeName))
1112       Если (const FRigVMTemplateArgument* Argument = FindArgument(*ArgumentName))
1114         Объявляет — const FName TypeFName = *TypeName;
1115         Если (IsIgnoredType(TypeFName))
1117           Вызывает Types.Reset()
1118           Возвращает Types
1121         Объявляет — TRigVMTypeIndex TypeIndex = InRegistry->GetTypeIndexFromCPPType_NoLock(TypeName);
1124         Если (TypeIndex == INDEX_NONE && RigVMTypeUtils::RequiresCPPTypeObject(TypeName))
1126           Объявляет — UObject* CPPTypeObject = RigVMTypeUtils::ObjectFromCPPType(TypeName, true, InTypeResolver);
1127           Если (CPPTypeObject != nullptr)
1129             Объявляет — FRigVMTemplateArgumentType ArgType(TypeFName, CPPTypeObject);
1130             Записывает в TypeIndex значение InRegistry->FindOrAddType_NoLock(ArgType, false)
1132           Иначе
1134             Вызывает UE_LOGF(LogRigVM, Display, "RigVMTemplate '%ls' cannot resolve type '%ls' when solving permutation for '%ls'.", *GetNotation().ToString(), *TypeName, *InTypeString)
1141         Если (TypeIndex != INDEX_NONE)
1143           Вызывает Types.Add(Argument->GetName(), TypeIndex)
1149 Возвращает Types
```

<a id="sym-728328"></a>

## FRigVMTemplate::GetStringFromArgumentTypes

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1152 · function

```
FString FRigVMTemplate::GetStringFromArgumentTypes(const FTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry)
```

AST · строки 1152–1170

```
1154 Объявляет — TArray<FString> TypePairStrings;
1155 Перебор — for(const TPair<FName,TRigVMTypeIndex>& Pair : InTypes)
1157   Объявляет — const FRigVMTemplateArgumentType& Type = InRegistry->GetType_NoLock(Pair.Value);
1158   Объявляет — static constexpr TCHAR Format[] = TEXT("%s:%s");
1159   Объявляет — FString PairString;
1160   Объявляет — const FString KeyString = Pair.Key.ToString();
1161   Объявляет — const FString CPPTypeString = Type.CPPType.ToString();
1162   Вызывает PairString.Reserve(KeyString.Len() + CPPTypeString.Len() + 1)
1163   Вызывает PairString.Append(KeyString)
1164   Вызывает PairString.AppendChar(TEXT(':'))
1165   Вызывает PairString.Append(CPPTypeString)
1166   Вызывает TypePairStrings.Add(PairString)
1169 Возвращает RigVMStringUtils::JoinStrings(TypePairStrings, TEXT(","))
```

<a id="sym-728329"></a>

## FRigVMTemplate::IsValid

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1172 · function

```
bool FRigVMTemplate::IsValid() const
```

AST · строки 1172–1175

```
1174 Возвращает !Notation.IsNone()
```

<a id="sym-728330"></a>

## FRigVMTemplate::GetNotation

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1177 · function

```
const FName & FRigVMTemplate::GetNotation() const
```

Границы Ctags · строки 1177–1180

```
1179 Возвращает Notation
```

<a id="sym-728331"></a>

## FRigVMTemplate::GetName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1182 · function

```
FName FRigVMTemplate::GetName() const
```

AST · строки 1182–1194

```
1184 Объявляет — FString Left;
1185 Если (GetNotation().ToString().Split(TEXT("::"), &Left, nullptr))
1187   Возвращает *Left
1189 Если (GetNotation().ToString().Split(TEXT("("), &Left, nullptr))
1191   Возвращает *Left
1193 Возвращает NAME_None
```

<a id="sym-728332"></a>

## FRigVMTemplate::GetNodeName

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1196 · function

```
FName FRigVMTemplate::GetNodeName() const
```

AST · строки 1196–1216

```
1198 Ветка препроцессора — #if WITH_EDITOR
1199   Если (UsesDispatch())
1201     Если (const FRigVMDispatchFactory* Factory = GetDispatchFactory())
1203       Если (const UScriptStruct* FactoryStruct = Factory->GetScriptStruct())
1205         Объявляет — FString DisplayName = FactoryStruct->GetDisplayNameText().ToString();
1206         Вызывает RigVMStringUtils::SanitizeName(DisplayName, false, false, 100)
1207         Если (!DisplayName.IsEmpty())
1209           Возвращает *DisplayName
1215 Возвращает GetName()
```

<a id="sym-728333"></a>

## FRigVMTemplate::GetColor

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1220 · function

```
FLinearColor FRigVMTemplate::GetColor(const TArray<int32> & InPermutationIndices) const
```

AST · строки 1220–1284

```
1222 Если (const FRigVMDispatchFactory* Factory = GetDispatchFactory())
1224   Возвращает Factory->GetNodeColor()
1227 Объявляет — bool bFirstColorFound = false;
1228 Объявляет — FLinearColor ResolvedColor = FLinearColor::White;
1230 Объявляет — auto VisitPermutation = [&bFirstColorFound, &ResolvedColor, this](int32 InPermutationIndex) -> bool { static const FLazyName NodeColorName = TEXT("NodeColor"); FString NodeColorMetadata; // if we can't find one permutation we are not going to find any, so it's ok to return false here const FRigVMFunction* ResolvedFunction = GetPermutation(InPermutationIndex); if(ResolvedFunction == nullptr) { return false; } ResolvedFunction->Struct->GetStringMetaDataHierarchical(NodeColorName, &NodeColorMetadata); if (!NodeColorMetadata.IsEmpty()) { if(bFirstColorFound) { const FLinearColor NodeColor = GetColorFromMetadata(NodeColorMetadata); if(!ResolvedColor.Equals(NodeColor, 0.01f)) { ResolvedColor = FLinearColor::White; return false; } } else { ResolvedColor = GetColorFromMetadata(NodeColorMetadata); bFirstColorFound = true; } } return true; };
1263 Если (InPermutationIndices.IsEmpty())
1265   Цикл — for(int32 PermutationIndex = 0; PermutationIndex < Permutations.Num(); PermutationIndex++)
1267     Если (!VisitPermutation(PermutationIndex))
1269       Выходит из ближайшего цикла или switch — break;
1273 Иначе
1275   Перебор — for(const int32 PermutationIndex : InPermutationIndices)
1277     Если (!VisitPermutation(PermutationIndex))
1279       Выходит из ближайшего цикла или switch — break;
1283 Возвращает ResolvedColor
```

<a id="sym-728334"></a>

## FRigVMTemplate::GetColor::__anon6caa224a1402

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1231 · function

```
bool FRigVMTemplate::GetColor::__anon6caa224a1402(int32 InPermutationIndex)
```

Лямбда AST · строки 1231–1261

```
1230 Захват лямбды — [&bFirstColorFound, &ResolvedColor, this]
1232 Объявляет — static const FLazyName NodeColorName = TEXT("NodeColor");
1233 Объявляет — FString NodeColorMetadata;
1236 Объявляет — const FRigVMFunction* ResolvedFunction = GetPermutation(InPermutationIndex);
1237 Если (ResolvedFunction == nullptr)
1239   Возвращает false
1242 Вызывает ResolvedFunction->Struct->GetStringMetaDataHierarchical(NodeColorName, &NodeColorMetadata)
1243 Если (!NodeColorMetadata.IsEmpty())
1245   Если (bFirstColorFound)
1247     Объявляет — const FLinearColor NodeColor = GetColorFromMetadata(NodeColorMetadata);
1248     Если (!ResolvedColor.Equals(NodeColor, 0.01f))
1250       Записывает в ResolvedColor значение FLinearColor::White
1251       Возвращает false
1254   Иначе
1256     Записывает в ResolvedColor значение GetColorFromMetadata(NodeColorMetadata)
1257     Записывает в bFirstColorFound значение true
1260 Возвращает true
```

<a id="sym-728335"></a>

## FRigVMTemplate::GetTooltipText

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1286 · function

```
FText FRigVMTemplate::GetTooltipText(const TArray<int32> & InPermutationIndices) const
```

AST · строки 1286–1340

```
1288 Если (const FRigVMDispatchFactory* Factory = GetDispatchFactory())
1290   Объявляет — FTypeMap Types;
1291   Если (InPermutationIndices.Num() == 1)
1293     Записывает в Types значение GetTypesForPermutation(InPermutationIndices[0])
1295   Возвращает Factory->GetNodeTooltip(Types)
1298 Объявляет — FText ResolvedTooltipText;
1300 Объявляет — auto VisitPermutation = [&ResolvedTooltipText, this](int32 InPermutationIndex) -> bool { if (InPermutationIndex >= NumPermutations()) { return false; } // if we can't find one permutation we are not going to find any, so it's ok to return false here const FRigVMFunction* ResolvedFunction = GetPermutation(InPermutationIndex); if(ResolvedFunction == nullptr) { return false; } const FText TooltipText = ResolvedFunction->Struct->GetToolTipText(); if (!ResolvedTooltipText.IsEmpty()) { if(!ResolvedTooltipText.EqualTo(TooltipText)) { ResolvedTooltipText = FText::FromName(GetName()); return false; } } else { ResolvedTooltipText = TooltipText; } return true; };
1331 Цикл — for(int32 PermutationIndex = 0; PermutationIndex < Permutations.Num(); PermutationIndex++)
1333   Если (!VisitPermutation(PermutationIndex))
1335     Выходит из ближайшего цикла или switch — break;
1339 Возвращает ResolvedTooltipText
```

<a id="sym-728336"></a>

## FRigVMTemplate::GetTooltipText::__anon6caa224a1502

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1301 · function

```
bool FRigVMTemplate::GetTooltipText::__anon6caa224a1502(int32 InPermutationIndex)
```

Лямбда AST · строки 1301–1329

```
1300 Захват лямбды — [&ResolvedTooltipText, this]
1302 Если (InPermutationIndex >= NumPermutations())
1304   Возвращает false
1308 Объявляет — const FRigVMFunction* ResolvedFunction = GetPermutation(InPermutationIndex);
1309 Если (ResolvedFunction == nullptr)
1311   Возвращает false
1314 Объявляет — const FText TooltipText = ResolvedFunction->Struct->GetToolTipText();
1316 Если (!ResolvedTooltipText.IsEmpty())
1318   Если (!ResolvedTooltipText.EqualTo(TooltipText))
1320     Записывает в ResolvedTooltipText значение FText::FromName(GetName())
1321     Возвращает false
1324 Иначе
1326   Записывает в ResolvedTooltipText значение TooltipText
1328 Возвращает true
```

<a id="sym-728337"></a>

## FRigVMTemplate::GetDisplayNameForArgument

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1342 · function

```
FText FRigVMTemplate::GetDisplayNameForArgument(const FName & InArgumentName,const TArray<int32> & InPermutationIndices) const
```

AST · строки 1342–1416

```
1344 Если (const FRigVMDispatchFactory* Factory = GetDispatchFactory())
1346   Объявляет — FRigVMTemplateTypeMap Types;
1347   Если (InPermutationIndices.Num() == 1)
1349     Записывает в Types значение GetTypesForPermutation_NoLock(InPermutationIndices[0], FRigVMRegistryReadLock())
1352   Объявляет — const FName DisplayName = Factory->GetDisplayNameForArgument(InArgumentName, Types);
1353   Если (DisplayName.IsNone())
1355     Возвращает FText()
1357   Возвращает FText::FromName(DisplayName)
1360 Если (const FRigVMTemplateArgument* Argument = FindArgument(InArgumentName))
1362   Объявляет — FText ResolvedDisplayName;
1364   Объявляет — auto VisitPermutation = [InArgumentName, &ResolvedDisplayName, this](const int32 InPermutationIndex) -> bool { // if we can't find one permutation we are not going to find any, so it's ok to return false here const FRigVMFunction* ResolvedFunction = GetPermutation(InPermutationIndex); if(ResolvedFunction == nullptr) { return false; } if(const FProperty* Property = ResolvedFunction->Struct->FindPropertyByName(InArgumentName)) { const FText DisplayName = Property->GetDisplayNameText(); if (!ResolvedDisplayName.IsEmpty()) { if(!ResolvedDisplayName.EqualTo(DisplayName)) { ResolvedDisplayName = FText::FromName(InArgumentName); return false; } } else { ResolvedDisplayName = DisplayName; } } return true; };
1392   Если (InPermutationIndices.IsEmpty())
1394     Цикл — for(int32 PermutationIndex = 0; PermutationIndex < Permutations.Num(); PermutationIndex++)
1396       Если (!VisitPermutation(PermutationIndex))
1398         Выходит из ближайшего цикла или switch — break;
1402   Иначе
1404     Перебор — for(const int32 PermutationIndex : InPermutationIndices)
1406       Если (!VisitPermutation(PermutationIndex))
1408         Выходит из ближайшего цикла или switch — break;
1413   Возвращает ResolvedDisplayName
1415 Возвращает FText()
```

<a id="sym-728338"></a>

## FRigVMTemplate::GetDisplayNameForArgument::__anon6caa224a1602

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1365 · function

```
bool FRigVMTemplate::GetDisplayNameForArgument::__anon6caa224a1602(const int32 InPermutationIndex)
```

Лямбда AST · строки 1365–1390

```
1364 Захват лямбды — [InArgumentName, &ResolvedDisplayName, this]
1367 Объявляет — const FRigVMFunction* ResolvedFunction = GetPermutation(InPermutationIndex);
1368 Если (ResolvedFunction == nullptr)
1370   Возвращает false
1373 Если (const FProperty* Property = ResolvedFunction->Struct->FindPropertyByName(InArgumentName))
1375   Объявляет — const FText DisplayName = Property->GetDisplayNameText();
1376   Если (!ResolvedDisplayName.IsEmpty())
1378     Если (!ResolvedDisplayName.EqualTo(DisplayName))
1380       Записывает в ResolvedDisplayName значение FText::FromName(InArgumentName)
1381       Возвращает false
1384   Иначе
1386     Записывает в ResolvedDisplayName значение DisplayName
1389 Возвращает true
```

<a id="sym-728339"></a>

## FRigVMTemplate::GetArgumentMetaData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1418 · function

```
FString FRigVMTemplate::GetArgumentMetaData(const FName & InArgumentName,const FName & InMetaDataKey,const TArray<int32> & InPermutationIndices) const
```

AST · строки 1418–1486

```
1420 Если (const FRigVMDispatchFactory* Factory = GetDispatchFactory())
1422   Возвращает Factory->GetArgumentMetaData(InArgumentName, InMetaDataKey)
1425 Если (const FRigVMTemplateArgument* Argument = FindArgument(InArgumentName))
1427   Объявляет — FString ResolvedMetaData;
1429   Объявляет — auto VisitPermutation = [InArgumentName, &ResolvedMetaData, InMetaDataKey, this](const int32 InPermutationIndex) -> bool { // if we can't find one permutation we are not going to find any, so it's ok to return false here const FRigVMFunction* ResolvedFunction = GetPermutation(InPermutationIndex); if(ResolvedFunction == nullptr) { return false; } if(const FProperty* Property = ResolvedFunction->Struct->FindPropertyByName(InArgumentName)) { // Flag-style metadata (no value) returns empty from GetMetaData; use sentinel. FString MetaData = Property->GetMetaData(InMetaDataKey); if (MetaData.IsEmpty() && Property->HasMetaData(InMetaDataKey)) { MetaData = FRigVMDispatchFactory::TrueString; } if (!ResolvedMetaData.IsEmpty()) { if(!ResolvedMetaData.Equals(MetaData)) { ResolvedMetaData = FString(); return false; } } else { ResolvedMetaData = MetaData; } } return true; };
1462   Если (InPermutationIndices.IsEmpty())
1464     Цикл — for(int32 PermutationIndex = 0; PermutationIndex < Permutations.Num(); PermutationIndex++)
1466       Если (!VisitPermutation(PermutationIndex))
1468         Выходит из ближайшего цикла или switch — break;
1472   Иначе
1474     Перебор — for(const int32 PermutationIndex : InPermutationIndices)
1476       Если (!VisitPermutation(PermutationIndex))
1478         Выходит из ближайшего цикла или switch — break;
1483   Возвращает ResolvedMetaData
1485 Возвращает FString()
```

<a id="sym-728340"></a>

## FRigVMTemplate::GetArgumentMetaData::__anon6caa224a1702

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1430 · function

```
bool FRigVMTemplate::GetArgumentMetaData::__anon6caa224a1702(const int32 InPermutationIndex)
```

Лямбда AST · строки 1430–1460

```
1429 Захват лямбды — [InArgumentName, &ResolvedMetaData, InMetaDataKey, this]
1432 Объявляет — const FRigVMFunction* ResolvedFunction = GetPermutation(InPermutationIndex);
1433 Если (ResolvedFunction == nullptr)
1435   Возвращает false
1438 Если (const FProperty* Property = ResolvedFunction->Struct->FindPropertyByName(InArgumentName))
1441   Объявляет — FString MetaData = Property->GetMetaData(InMetaDataKey);
1442   Если (MetaData.IsEmpty() && Property->HasMetaData(InMetaDataKey))
1444     Записывает в MetaData значение FRigVMDispatchFactory::TrueString
1446   Если (!ResolvedMetaData.IsEmpty())
1448     Если (!ResolvedMetaData.Equals(MetaData))
1450       Записывает в ResolvedMetaData значение FString()
1451       Возвращает false
1454   Иначе
1456     Записывает в ResolvedMetaData значение MetaData
1459 Возвращает true
```

<a id="sym-728341"></a>

## FRigVMTemplate::Merge

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1490 · function

```
bool FRigVMTemplate::Merge(const FRigVMTemplate & InOther,const FRigVMRegistryHandle & InRegistry)
```

AST · строки 1490–1582

```
1492 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
1494 Если (!IsValid() || !InOther.IsValid())
1496   Возвращает false
1499 Если (Notation != InOther.Notation)
1501   Возвращает false
1504 Вызывает check(OwnerRegistry == InOther.OwnerRegistry)
1506 Если (InOther.GetExecuteContextStruct_NoLock(InRegistry) != GetExecuteContextStruct_NoLock(InRegistry))
1509   Вызывает UE_LOGF(LogRigVM, Display, "RigVMFunction '%ls' cannot be merged into the '%ls' template. ExecuteContext Types differ ('%ls' vs '%ls' from '%ls').", *InOther.GetPrimaryPermutation_NoLock(InRegistry)->Name, *GetNotation().ToString(), *InOther.GetExecuteContextStruct_NoLock(InRegistry)->GetStructCPPName(), *GetExecuteContextStruct_NoLock(InRegistry)->GetStructCPPName(), *GetPrimaryPermutation_NoLock(InRegistry)->Name)
1515   Возвращает false
1518 Если (InOther.Permutations.Num() != 1)
1520   Возвращает false
1524 Цикл — for(int32 PermutationIndex = 0;PermutationIndex<NumPermutations_NoLock(InRegistry);PermutationIndex++)
1526   Объявляет — int32 MatchingArguments = 0;
1527   Цикл — for(int32 ArgumentIndex = 0; ArgumentIndex < Arguments.Num(); ArgumentIndex++)
1529     Если (Arguments[ArgumentIndex].GetTypeIndex_NoLock(PermutationIndex, InRegistry) == InOther.Arguments[ArgumentIndex].GetTypeIndex_NoLock(0, InRegistry))
1531       Операция — MatchingArguments++
1534   Если (MatchingArguments == Arguments.Num())
1537     Вызывает UE_LOGF(LogRigVM, Display, "RigVMFunction '%ls' cannot be merged into the '%ls' template. It collides with '%ls'.", *InOther.GetPrimaryPermutation_NoLock(InRegistry)->Name, *GetNotation().ToString(), *GetPermutation_NoLock(PermutationIndex, InRegistry)->Name)
1541     Возвращает false
1545 Объявляет — TArray<FRigVMTemplateArgument> NewArgs;
1547 Цикл — for (int32 ArgumentIndex = 0; ArgumentIndex < Arguments.Num(); ArgumentIndex++)
1549   Объявляет — const FRigVMTemplateArgument& OtherArg = InOther.Arguments[ArgumentIndex];
1550   Если (OtherArg.GetNumTypes_NoLock(InRegistry) != 1)
1552     Возвращает false
1557   Объявляет — FRigVMTemplateArgument& NewArg = NewArgs.Add_GetRef(Arguments[ArgumentIndex]);
1558   Объявляет — const TRigVMTypeIndex OtherTypeIndex = OtherArg.GetTypeIndex_NoLock(0, InRegistry);
1559   Ветка препроцессора — #if WITH_EDITOR
1560     Объявляет — const int32 NewPermutationIndex = NewArg.GetNumTypes_NoLock(InRegistry);
1561     Если (TArray<int32>* ArgTypePermutations = NewArg.TypeToPermutations.Find(OtherTypeIndex))
1563       Вызывает ArgTypePermutations->Add(NewPermutationIndex)
1565     Иначе
1567       Вызывает NewArg.TypeToPermutations.Add(OtherTypeIndex, {NewPermutationIndex})
1570   Вызывает NewArg.TypeIndices.Add(OtherTypeIndex)
1574 Записывает в Arguments значение NewArgs
1576 Вызывает Permutations.Add(InOther.Permutations[0])
1578 Вызывает UpdateTypesIndicesToPermutationIndices(Permutations.Num() - 1, InRegistry)
1579 Вызывает UpdateTypesHashToPermutation(Permutations.Num()-1, InRegistry)
1581 Возвращает true
```

<a id="sym-728342"></a>

## FRigVMTemplate::FindArgument

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1584 · function

```
const FRigVMTemplateArgument * FRigVMTemplate::FindArgument(const FName & InArgumentName) const
```

AST · строки 1584–1590

```
1586 Возвращает Arguments.FindByPredicate([InArgumentName](const FRigVMTemplateArgument& Argument) -> bool { return Argument.GetName() == InArgumentName; })
```

<a id="sym-728343"></a>

## FRigVMTemplate::FindArgument::__anon6caa224a1802

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1587 · function

```
bool FRigVMTemplate::FindArgument::__anon6caa224a1802(const FRigVMTemplateArgument& Argument)
```

Лямбда AST · строки 1587–1589

```
1586 Захват лямбды — [InArgumentName]
1588 Возвращает Argument.GetName() == InArgumentName
```

<a id="sym-728344"></a>

## FRigVMTemplate::NumExecuteArguments

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1592 · function

```
int32 FRigVMTemplate::NumExecuteArguments(const FRigVMDispatchContext & InContext) const
```

AST · строки 1592–1595

```
1594 Возвращает GetExecuteArguments(InContext).Num()
```

<a id="sym-728345"></a>

## FRigVMTemplate::GetExecuteArgument

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1597 · function

```
const FRigVMExecuteArgument * FRigVMTemplate::GetExecuteArgument(int32 InIndex,const FRigVMDispatchContext & InContext) const
```

AST · строки 1597–1605

```
1599 Объявляет — const TArray<FRigVMExecuteArgument>& Args = GetExecuteArguments(InContext);
1600 Если (Args.IsValidIndex(InIndex))
1602   Возвращает &Args[InIndex]
1604 Возвращает nullptr
```

<a id="sym-728346"></a>

## FRigVMTemplate::FindExecuteArgument

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1607 · function

```
const FRigVMExecuteArgument * FRigVMTemplate::FindExecuteArgument(const FName & InArgumentName,const FRigVMDispatchContext & InContext) const
```

AST · строки 1607–1610

```
1609 Возвращает FindExecuteArgument_NoLock(InArgumentName, InContext, FRigVMRegistryReadLock())
```

<a id="sym-728347"></a>

## FRigVMTemplate::FindExecuteArgument_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1612 · function

```
const FRigVMExecuteArgument * FRigVMTemplate::FindExecuteArgument_NoLock(const FName & InArgumentName,const FRigVMDispatchContext & InContext,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 1612–1619

```
1614 Объявляет — const TArray<FRigVMExecuteArgument>& Args = GetExecuteArguments_NoLock(InContext, InRegistry);
1615 Возвращает Args.FindByPredicate([InArgumentName](const FRigVMExecuteArgument& Arg) -> bool { return Arg.Name == InArgumentName; })
```

<a id="sym-728348"></a>

## FRigVMTemplate::FindExecuteArgument_NoLock::__anon6caa224a1902

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1616 · function

```
bool FRigVMTemplate::FindExecuteArgument_NoLock::__anon6caa224a1902(const FRigVMExecuteArgument& Arg)
```

Лямбда AST · строки 1616–1618

```
1615 Захват лямбды — [InArgumentName]
1617 Возвращает Arg.Name == InArgumentName
```

<a id="sym-728349"></a>

## FRigVMTemplate::GetExecuteArguments

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1621 · function

```
const TArray<FRigVMExecuteArgument> & FRigVMTemplate::GetExecuteArguments(const FRigVMDispatchContext & InContext) const
```

Границы Ctags · строки 1621–1624

```
1623 Возвращает GetExecuteArguments_NoLock(InContext, FRigVMRegistryReadLock())
```

<a id="sym-728350"></a>

## FRigVMTemplate::GetExecuteArguments_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1626 · function

```
const TArray<FRigVMExecuteArgument> & FRigVMTemplate::GetExecuteArguments_NoLock(const FRigVMDispatchContext & InContext,const FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 1626–1661

```
1628 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
1630 Если (ExecuteArguments.IsEmpty())
1632   Если (UsesDispatch())
1634     Объявляет — const FRigVMDispatchFactory* Factory = Delegates.GetDispatchFactoryDelegate.Execute(InRegistry);
1635     Вызывает check(Factory)
1637     Записывает в ExecuteArguments значение Factory->GetExecuteArguments_NoLock(InContext, InRegistry)
1639   Иначе
1639     Если (const FRigVMFunction* PrimaryPermutation = GetPrimaryPermutation_NoLock(InRegistry))
1641       Если (PrimaryPermutation->Struct)
1643         Объявляет — FRigVMRegistryHandle& MutableRegistryHandle = *const_cast<FRigVMRegistryHandle*>(&InRegistry);
1644         Объявляет — TArray<UStruct*> Structs = GetSuperStructs(PrimaryPermutation->Struct, true);
1645         Перебор — for(const UStruct* Struct : Structs)
1648           Цикл — for (TFieldIterator<FProperty> It(Struct, EFieldIterationFlags::None); It; ++It)
1650             Объявляет — FRigVMTemplateArgument Argument = FRigVMTemplateArgument::Make_NoLock(*It, MutableRegistryHandle);
1651             Если (Argument.IsExecute_NoLock(InRegistry))
1653               Вызывает ExecuteArguments.Emplace(Argument.Name, Argument.Direction, Argument.GetTypeIndex_NoLock(0, InRegistry))
1660 Возвращает ExecuteArguments
```

<a id="sym-728351"></a>

## FRigVMTemplate::GetExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1663 · function

```
const UScriptStruct * FRigVMTemplate::GetExecuteContextStruct() const
```

AST · строки 1663–1666

```
1665 Возвращает GetExecuteContextStruct_NoLock(FRigVMRegistryReadLock())
```

<a id="sym-728352"></a>

## FRigVMTemplate::GetExecuteContextStruct_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1668 · function

```
const UScriptStruct * FRigVMTemplate::GetExecuteContextStruct_NoLock(const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 1668–1678

```
1670 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
1672 Если (const FRigVMDispatchFactory* Factory = GetDispatchFactory_NoLock(InRegistry))
1674   Возвращает Factory->GetExecuteContextStruct()
1676 Вызывает check(!Permutations.IsEmpty())
1677 Возвращает GetPrimaryPermutation_NoLock(InRegistry)->GetExecuteContextStruct_NoLock(InRegistry)
```

<a id="sym-728353"></a>

## FRigVMTemplate::SupportsExecuteContextStruct

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1680 · function

```
bool FRigVMTemplate::SupportsExecuteContextStruct(const UScriptStruct * InExecuteContextStruct) const
```

AST · строки 1680–1683

```
1682 Возвращает SupportsExecuteContextStruct_NoLock(InExecuteContextStruct, FRigVMRegistryReadLock())
```

<a id="sym-728354"></a>

## FRigVMTemplate::SupportsExecuteContextStruct_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1685 · function

```
bool FRigVMTemplate::SupportsExecuteContextStruct_NoLock(const UScriptStruct * InExecuteContextStruct,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 1685–1690

```
1687 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
1689 Возвращает InExecuteContextStruct->IsChildOf(GetExecuteContextStruct_NoLock(InRegistry))
```

<a id="sym-728355"></a>

## FRigVMTemplate::ArgumentSupportsTypeIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1694 · function

```
bool FRigVMTemplate::ArgumentSupportsTypeIndex(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,TRigVMTypeIndex * OutTypeIndex) const
```

AST · строки 1694–1701

```
1696 Если (const FRigVMTemplateArgument* Argument = FindArgument(InArgumentName))
1698   Возвращает Argument->SupportsTypeIndex(InTypeIndex, OutTypeIndex)
1700 Возвращает false
```

<a id="sym-728356"></a>

## FRigVMTemplate::NumPermutations

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1705 · function

```
int32 FRigVMTemplate::NumPermutations() const
```

AST · строки 1705–1708

```
1707 Возвращает NumPermutations_NoLock(FRigVMRegistryReadLock())
```

<a id="sym-728357"></a>

## FRigVMTemplate::GetPrimaryPermutation

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1710 · function

```
const FRigVMFunction * FRigVMTemplate::GetPrimaryPermutation() const
```

AST · строки 1710–1713

```
1712 Возвращает GetPrimaryPermutation_NoLock(FRigVMRegistryReadLock())
```

<a id="sym-728358"></a>

## FRigVMTemplate::GetPrimaryPermutation_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1715 · function

```
const FRigVMFunction * FRigVMTemplate::GetPrimaryPermutation_NoLock(const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 1715–1724

```
1717 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
1719 Если (NumPermutations_NoLock(InRegistry) > 0)
1721   Возвращает GetPermutation_NoLock(0, InRegistry)
1723 Возвращает nullptr
```

<a id="sym-728359"></a>

## FRigVMTemplate::GetPermutation

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1726 · function

```
const FRigVMFunction * FRigVMTemplate::GetPermutation(int32 InIndex) const
```

AST · строки 1726–1729

```
1728 Возвращает GetPermutation_NoLock(InIndex, FRigVMRegistryReadLock())
```

<a id="sym-728360"></a>

## FRigVMTemplate::GetPermutation_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1731 · function

```
const FRigVMFunction * FRigVMTemplate::GetPermutation_NoLock(int32 InIndex,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 1731–1746

```
1733 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
1735 Объявляет — const int32 FunctionIndex = Permutations[InIndex];
1736 Если (InRegistry->GetFunctions_NoLock().IsValidIndex(FunctionIndex))
1738   Объявляет — const FRigVMFunction* Function = &InRegistry->GetFunctions_NoLock()[Permutations[InIndex]];
1739   Если (Function && Function->TemplateIndex != INDEX_NONE)
1741     Вызывает check(Function->PermutationIndex == InIndex)
1743   Возвращает Function
1745 Возвращает nullptr
```

<a id="sym-728361"></a>

## FRigVMTemplate::GetOrCreatePermutation

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1748 · function

```
const FRigVMFunction * FRigVMTemplate::GetOrCreatePermutation(int32 InIndex)
```

AST · строки 1748–1752

```
1750 Объявляет — FRigVMRegistryWriteLock Lock;
1751 Возвращает GetOrCreatePermutation_NoLock(InIndex, Lock)
```

<a id="sym-728362"></a>

## FRigVMTemplate::GetOrCreatePermutation_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1754 · function

```
const FRigVMFunction * FRigVMTemplate::GetOrCreatePermutation_NoLock(int32 InIndex,FRigVMRegistryHandle & InRegistry)
```

AST · строки 1754–1836

```
1756 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
1758 Если (const FRigVMFunction* Function = GetPermutation_NoLock(InIndex, InRegistry))
1760   Возвращает Function
1763 Если (Permutations[InIndex] == INDEX_NONE && UsesDispatch())
1765   Объявляет — FTypeMap Types;
1766   Перебор — for(const FRigVMTemplateArgument& Argument : Arguments)
1768     Объявляет — const TRigVMTypeIndex TypeIndex = Argument.GetTypeIndex_NoLock(InIndex, InRegistry);
1769     Если (IsIgnoredType(TypeIndex))
1771       Возвращает nullptr
1773     Вызывает Types.Add(Argument.GetName(), TypeIndex)
1776   Объявляет — FRigVMDispatchFactory* Factory = Delegates.GetDispatchFactoryDelegate.Execute(InRegistry);
1777   Если (ensure(Factory))
1779     Объявляет — const FRigVMFunctionPtr DispatchFunction = Factory->CreateDispatchFunction_NoLock(Types, InRegistry);
1781     Объявляет — TArray<FRigVMFunctionArgument> FunctionArguments;
1782     Перебор — for(const FRigVMTemplateArgument& Argument : Arguments)
1784       Объявляет — const FRigVMTemplateArgumentType& Type = InRegistry->GetType_NoLock(Argument.GetTypeIndex_NoLock(InIndex, InRegistry));
1785       Вызывает FunctionArguments.Add(FRigVMFunctionArgument(Argument.Name.ToString(), Type.CPPType.ToString()))
1788     Объявляет — static constexpr TCHAR Format[] = TEXT("%s::%s");
1789     Объявляет — const FString PermutationName = Factory->GetPermutationNameImpl(Types, InRegistry);
1791     Объявляет — int32 FunctionIndex = InRegistry->Functions.Num();
1792     Если (const int32* ExistingFunctionIndex = InRegistry->PreviousFunctionNameToIndex.Find(*PermutationName))
1794       Записывает в FunctionIndex значение *ExistingFunctionIndex
1797     Записывает в Permutations[InIndex] значение FunctionIndex
1798     Вызывает UpdateTypesIndicesToPermutationIndices(InIndex, InRegistry)
1800     Если (FunctionIndex == InRegistry->Functions.Num())
1802       Вызывает InRegistry->Functions.AddElement( FRigVMFunction( PermutationName, DispatchFunction, Factory, FunctionIndex, FunctionArguments ) )
1812     Иначе
1814       Записывает в InRegistry->Functions[FunctionIndex] значение FRigVMFunction( PermutationName, DispatchFunction, Factory, FunctionIndex, FunctionArguments )
1823     Записывает в InRegistry->Functions[FunctionIndex].TemplateIndex значение Index
1824     Записывает в InRegistry->Functions[FunctionIndex].PermutationIndex значение InIndex
1825     Записывает в InRegistry->Functions[FunctionIndex].OwnerRegistry значение InRegistry.GetRegistry()
1826     Вызывает InRegistry->FunctionNameToIndex.Add(*PermutationName, FunctionIndex)
1828     Объявляет — TArray<FRigVMFunction> Predicates = Factory->CreateDispatchPredicates_NoLock(Types, InRegistry);
1829     Вызывает InRegistry->StructNameToPredicates.Add(*PermutationName, MoveTemp(Predicates))
1831     Возвращает &InRegistry->Functions[FunctionIndex]
1835 Возвращает nullptr
```

<a id="sym-728363"></a>

## FRigVMTemplate::ContainsPermutation

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1838 · function

```
bool FRigVMTemplate::ContainsPermutation(const FRigVMFunction * InPermutation) const
```

AST · строки 1838–1841

```
1840 Возвращает ContainsPermutation_NoLock(InPermutation, FRigVMRegistryReadLock())
```

<a id="sym-728364"></a>

## FRigVMTemplate::ContainsPermutation_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1843 · function

```
bool FRigVMTemplate::ContainsPermutation_NoLock(const FRigVMFunction * InPermutation,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 1843–1848

```
1845 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
1847 Возвращает FindPermutation_NoLock(InPermutation, InRegistry) != INDEX_NONE
```

<a id="sym-728365"></a>

## FRigVMTemplate::FindPermutation

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1850 · function

```
int32 FRigVMTemplate::FindPermutation(const FRigVMFunction * InPermutation) const
```

AST · строки 1850–1853

```
1852 Возвращает FindPermutation_NoLock(InPermutation, FRigVMRegistryReadLock())
```

<a id="sym-728366"></a>

## FRigVMTemplate::FindPermutation_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1855 · function

```
int32 FRigVMTemplate::FindPermutation_NoLock(const FRigVMFunction * InPermutation,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 1855–1862

```
1857 Вызывает check(InPermutation)
1858 Вызывает check(InPermutation->TemplateIndex == Index)
1859 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
1860 Вызывает check(Permutations.Find(InPermutation->Index) == InPermutation->PermutationIndex)
1861 Возвращает InPermutation->PermutationIndex
```

<a id="sym-728367"></a>

## FRigVMTemplate::FindPermutation

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1864 · function

```
int32 FRigVMTemplate::FindPermutation(const FTypeMap & InTypes) const
```

AST · строки 1864–1867

```
1866 Возвращает FindPermutation_NoLock(InTypes, FRigVMRegistryReadLock())
```

<a id="sym-728368"></a>

## FRigVMTemplate::FindPermutation_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1869 · function

```
int32 FRigVMTemplate::FindPermutation_NoLock(const FTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 1869–1880

```
1871 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
1873 Объявляет — FTypeMap Types = InTypes;
1874 Объявляет — int32 PermutationIndex = INDEX_NONE;
1875 Если (FullyResolve_NoLock(Types, PermutationIndex, InRegistry))
1877   Возвращает PermutationIndex
1879 Возвращает INDEX_NONE
```

<a id="sym-728369"></a>

## FRigVMTemplate::FullyResolve

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1882 · function

```
bool FRigVMTemplate::FullyResolve(FRigVMTemplate::FTypeMap & InOutTypes,int32 & OutPermutationIndex) const
```

AST · строки 1882–1885

```
1884 Возвращает FullyResolve_NoLock(InOutTypes, OutPermutationIndex, FRigVMRegistryReadLock())
```

<a id="sym-728370"></a>

## FRigVMTemplate::FullyResolve_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1887 · function

```
bool FRigVMTemplate::FullyResolve_NoLock(FTypeMap & InOutTypes,int32 & OutPermutationIndex,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 1887–1902

```
1889 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
1891 Объявляет — TArray<int32> PermutationIndices;
1892 Вызывает Resolve_NoLock(InOutTypes, PermutationIndices, false, InRegistry)
1893 Если (PermutationIndices.Num() == 1)
1895   Записывает в OutPermutationIndex значение PermutationIndices[0]
1897 Иначе
1899   Записывает в OutPermutationIndex значение INDEX_NONE
1901 Возвращает OutPermutationIndex != INDEX_NONE
```

<a id="sym-728371"></a>

## FRigVMTemplate::Resolve

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1904 · function

```
bool FRigVMTemplate::Resolve(FTypeMap & InOutTypes,TArray<int32> & OutPermutationIndices,bool bAllowFloatingPointCasts) const
```

AST · строки 1904–1907

```
1906 Возвращает Resolve_NoLock(InOutTypes, OutPermutationIndices, bAllowFloatingPointCasts, FRigVMRegistryReadLock())
```

<a id="sym-728372"></a>

## FRigVMTemplate::Resolve_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1909 · function

```
bool FRigVMTemplate::Resolve_NoLock(FTypeMap & InOutTypes,TArray<int32> & OutPermutationIndices,bool bAllowFloatingPointCasts,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 1909–2045

```
1911 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
1913 Объявляет — FTypeMap InputTypes = InOutTypes;
1914 Вызывает InOutTypes.Reset()
1916 Объявляет — const int32 CurrentNumPermutations = NumPermutations_NoLock(InRegistry);
1917 Вызывает OutPermutationIndices.Reset()
1918 Вызывает OutPermutationIndices.Reserve(CurrentNumPermutations)
1920 Цикл — for (int32 PermutationIndex = 0; PermutationIndex < CurrentNumPermutations; PermutationIndex++)
1922   Вызывает OutPermutationIndices.Add(PermutationIndex)
1925 Перебор — for (const FRigVMTemplateArgument& Argument : Arguments)
1927   Объявляет — const TRigVMTypeIndex* InputType = InputTypes.Find(Argument.Name);
1929   Если (Argument.IsSingleton_NoLock({}, InRegistry))
1933     Объявляет — const TRigVMTypeIndex SingleTypeIndex = Argument.GetTypeIndex_NoLock(0, InRegistry);
1934     Если (InputType)
1936       Если (!InRegistry->IsWildCardType_NoLock(*InputType))
1938         Если (!InRegistry->CanMatchTypes_NoLock(*InputType, SingleTypeIndex, bAllowFloatingPointCasts))
1940           Вызывает OutPermutationIndices.Reset()
1941           Возвращает false
1945     Вызывает InOutTypes.Add(Argument.Name, SingleTypeIndex)
1946     Переходит к следующей итерации — continue;
1948   Иначе
1948     Если (InputType)
1950       Объявляет — TArray<TRigVMTypeIndex> AllTypes;
1950       Вызывает Argument.GetAllTypes_NoLock(AllTypes, InRegistry)
1952       Объявляет — TRigVMTypeIndex MatchedType = *InputType;
1953       Объявляет — bool bFoundMatch = false;
1954       Объявляет — bool bFoundPerfectMatch = false;
1958       Объявляет — TMap<int32, bool> PermutationsToKeep;
1959       Объявляет — const int32 NumAllTypes = AllTypes.Num();
1960       Вызывает PermutationsToKeep.Reserve(NumAllTypes)
1962       Цикл — for (int32 PermutationIndex = 0; PermutationIndex < NumAllTypes; PermutationIndex++)
1964         Объявляет — const TRigVMTypeIndex& Type = AllTypes[PermutationIndex];
1965         Если (!InRegistry->CanMatchTypes_NoLock(Type, *InputType, bAllowFloatingPointCasts))
1967           Вызывает PermutationsToKeep.Add(PermutationIndex, false)
1969         Иначе
1971           Вызывает PermutationsToKeep.Add(PermutationIndex, true)
1972           Записывает в bFoundMatch значение true
1975           Если (!bFoundPerfectMatch)
1977             Записывает в MatchedType значение Type
1980             Если (Type == *InputType)
1982               Записывает в bFoundPerfectMatch значение true
1988       Записывает в OutPermutationIndices значение OutPermutationIndices.FilterByPredicate([&PermutationsToKeep](int32 PermutationIndex) -> bool { const bool* Value = PermutationsToKeep.Find(PermutationIndex); return Value ? *Value : false; })
1994       Если (bFoundMatch)
1996         Вызывает InOutTypes.Add(Argument.Name,MatchedType)
1998         Переходит к следующей итерации — continue;
2002   Объявляет — const FRigVMTemplateArgument::EArrayType ArrayType = Argument.GetArrayType_NoLock(InRegistry);
2003   Если (ArrayType == FRigVMTemplateArgument::EArrayType_Mixed)
2005     Вызывает InOutTypes.Add(Argument.Name, RigVMTypeUtils::TypeIndex::WildCard)
2007     Если (InputType)
2009       Если (InRegistry->IsArrayType_NoLock(*InputType))
2011         Записывает в InOutTypes.FindChecked(Argument.Name) значение RigVMTypeUtils::TypeIndex::WildCardArray
2015   Иначе
2015     Если (ArrayType == FRigVMTemplateArgument::EArrayType_ArrayValue)
2017       Вызывает InOutTypes.Add(Argument.Name, RigVMTypeUtils::TypeIndex::WildCardArray)
2019     Иначе
2021       Вызывает InOutTypes.Add(Argument.Name, RigVMTypeUtils::TypeIndex::WildCard)
2025 Если (OutPermutationIndices.Num() == 1)
2027   Вызывает InOutTypes.Reset()
2028   Перебор — for (const FRigVMTemplateArgument& Argument : Arguments)
2030     Вызывает InOutTypes.Add(Argument.Name, Argument.GetTypeIndex_NoLock(OutPermutationIndices[0], InRegistry))
2033 Иначе
2033   Если (OutPermutationIndices.Num() > 1)
2035     Перебор — for (const FRigVMTemplateArgument& Argument : Arguments)
2037       Если (Argument.IsSingleton_NoLock(OutPermutationIndices, InRegistry))
2039         Записывает в InOutTypes.FindChecked(Argument.Name) значение Argument.GetTypeIndex_NoLock(OutPermutationIndices[0], InRegistry)
2044 Возвращает !OutPermutationIndices.IsEmpty()
```

<a id="sym-728373"></a>

## FRigVMTemplate::Resolve_NoLock::__anon6caa224a1a02

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 1989 · function

```
bool FRigVMTemplate::Resolve_NoLock::__anon6caa224a1a02(int32 PermutationIndex)
```

Лямбда AST · строки 1989–1992

```
1988 Захват лямбды — [&PermutationsToKeep]
1990 Объявляет — const bool* Value = PermutationsToKeep.Find(PermutationIndex);
1991 Возвращает Value ? *Value : false
```

<a id="sym-728374"></a>

## FRigVMTemplate::GetTypesHashFromTypes

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2047 · function

```
uint32 FRigVMTemplate::GetTypesHashFromTypes(const FTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 2047–2075

```
2051 Объявляет — uint32 TypeHash = 0;
2052 Если (InTypes.Num() != NumArguments())
2054   Возвращает TypeHash
2057 Перебор — for (const TPair<FName, TRigVMTypeIndex>& Pair : InTypes)
2059   Если (InRegistry->IsWildCardType_NoLock(Pair.Value))
2061     Возвращает TypeHash
2065 Перебор — for (const FRigVMTemplateArgument& Argument : Arguments)
2067   Объявляет — const TRigVMTypeIndex* ArgType = InTypes.Find(Argument.Name);
2068   Если (!ArgType)
2070     Возвращает 0
2072   Записывает в TypeHash значение HashCombine(TypeHash, GetTypeHash(*ArgType))
2074 Возвращает TypeHash
```

<a id="sym-728375"></a>

## FRigVMTemplate::ContainsPermutation

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2077 · function

```
bool FRigVMTemplate::ContainsPermutation(const FTypeMap & InTypes) const
```

AST · строки 2077–2080

```
2079 Возвращает ContainsPermutation_NoLock(InTypes, FRigVMRegistryReadLock())
```

<a id="sym-728376"></a>

## FRigVMTemplate::ContainsPermutation_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2082 · function

```
bool FRigVMTemplate::ContainsPermutation_NoLock(const FTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 2082–2139

```
2084 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
2089 Объявляет — const uint32 TypesHash = GetTypesHashFromTypes(InTypes, InRegistry);
2090 Если (TypesHash != 0)
2092   Возвращает TypesHashToPermutation.Contains(TypesHash)
2095 Ветка препроцессора — #if WITH_EDITOR
2096   Объявляет — TArray<int32> PossiblePermutations;
2097   Перебор — for (const TPair<FName, TRigVMTypeIndex>& Pair : InTypes)
2099     Если (const FRigVMTemplateArgument* Argument = FindArgument(Pair.Key))
2101       Объявляет — const TArray<int32>& ArgumentPermutations = Argument->GetPermutations_NoLock(Pair.Value, InRegistry);
2102       Если (!ArgumentPermutations.IsEmpty())
2105         Если (PossiblePermutations.IsEmpty())
2107           Записывает в PossiblePermutations значение ArgumentPermutations
2109         Иначе
2112           Записывает в PossiblePermutations значение ArgumentPermutations.FilterByPredicate([PossiblePermutations](const int32& ArgPermutation) { return PossiblePermutations.Contains(ArgPermutation); })
2116           Если (PossiblePermutations.IsEmpty())
2118             Возвращает false
2122       Иначе
2125         Возвращает false
2128     Иначе
2131       Возвращает false
2135   Возвращает true
2136   Ветка препроцессора — #else
2137     Возвращает false
```

<a id="sym-728377"></a>

## FRigVMTemplate::ContainsPermutation_NoLock::__anon6caa224a1b02

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2113 · function

```
FRigVMTemplate::ContainsPermutation_NoLock::__anon6caa224a1b02(const int32& ArgPermutation)
```

Лямбда AST · строки 2113–2115

```
2112 Захват лямбды — [PossiblePermutations]
2114 Возвращает PossiblePermutations.Contains(ArgPermutation)
```

<a id="sym-728378"></a>

## FRigVMTemplate::ResolveArgument

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2141 · function

```
bool FRigVMTemplate::ResolveArgument(const FName & InArgumentName,const TRigVMTypeIndex InTypeIndex,FTypeMap & InOutTypes) const
```

AST · строки 2141–2145

```
2144 Возвращает ResolveArgument_NoLock(InArgumentName, InTypeIndex, InOutTypes, FRigVMRegistryReadLock())
```

<a id="sym-728379"></a>

## FRigVMTemplate::ResolveArgument_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2147 · function

```
bool FRigVMTemplate::ResolveArgument_NoLock(const FName & InArgumentName,const TRigVMTypeIndex InTypeIndex,FTypeMap & InOutTypes,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 2147–2233

```
2150 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
2152 Объявляет — auto RemoveWildCardTypes = [&InRegistry](const FTypeMap& InTypes) { FTypeMap FilteredTypes; for(const FTypePair& Pair: InTypes) { if(!InRegistry->IsWildCardType_NoLock(Pair.Value)) { FilteredTypes.Add(Pair); } } return FilteredTypes; };
2166 Записывает в InOutTypes значение RemoveWildCardTypes(InOutTypes)
2169 Объявляет — FTypeMap ResolvedTypes;
2170 Вызывает ResolvedTypes.Add(InArgumentName, InTypeIndex)
2171 Объявляет — TArray<int32> PermutationIndices;
2172 Объявляет — FTypeMap RemainingTypesToResolve;
2174 Если (Resolve_NoLock(ResolvedTypes, PermutationIndices, true, InRegistry))
2177   Объявляет — const TRigVMTypeIndex ResolvedInputType = ResolvedTypes.FindChecked(InArgumentName);
2178   Если (!InRegistry->CanMatchTypes_NoLock(ResolvedInputType, InTypeIndex, true))
2180     Возвращает false
2183   Записывает в ResolvedTypes значение RemoveWildCardTypes(ResolvedTypes)
2187   Объявляет — auto RemoveResolvedTypesFromRemainingList = []( FTypeMap& InOutTypes, const FTypeMap& InResolvedTypes, FTypeMap& InOutRemainingTypesToResolve) { InOutRemainingTypesToResolve = InOutTypes; for(const FTypePair& Pair: InOutTypes) { if(InResolvedTypes.Contains(Pair.Key)) { InOutRemainingTypesToResolve.Remove(Pair.Key); } } InOutTypes = InResolvedTypes; };
2201   Вызывает RemoveResolvedTypesFromRemainingList(InOutTypes, ResolvedTypes, RemainingTypesToResolve)
2206   Объявляет — bool bSuccessFullyResolvedRemainingTypes = true;
2207   Цикл с условием — while(!RemainingTypesToResolve.IsEmpty())
2209     Вызывает PermutationIndices.Reset()
2211     Объявляет — const FTypePair TypeToResolve = *RemainingTypesToResolve.begin();
2212     Объявляет — FTypeMap NewResolvedTypes = RemoveWildCardTypes(ResolvedTypes);
2213     Записывает в NewResolvedTypes.FindOrAdd(TypeToResolve.Key) значение TypeToResolve.Value
2215     Если (Resolve_NoLock(NewResolvedTypes, PermutationIndices, true, InRegistry))
2217       Записывает в ResolvedTypes значение NewResolvedTypes
2218       Вызывает RemoveResolvedTypesFromRemainingList(InOutTypes, ResolvedTypes, RemainingTypesToResolve)
2220     Иначе
2223       Вызывает RemainingTypesToResolve.Remove(TypeToResolve.Key)
2224       Записывает в bSuccessFullyResolvedRemainingTypes значение false
2229   Возвращает RemainingTypesToResolve.IsEmpty() && bSuccessFullyResolvedRemainingTypes
2232 Возвращает false
```

<a id="sym-728380"></a>

## FRigVMTemplate::ResolveArgument_NoLock::__anon6caa224a1c02

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2153 · function

```
FRigVMTemplate::ResolveArgument_NoLock::__anon6caa224a1c02(const FTypeMap& InTypes)
```

Лямбда AST · строки 2153–2163

```
2152 Захват лямбды — [&InRegistry]
2154 Объявляет — FTypeMap FilteredTypes;
2155 Перебор — for(const FTypePair& Pair: InTypes)
2157   Если (!InRegistry->IsWildCardType_NoLock(Pair.Value))
2159     Вызывает FilteredTypes.Add(Pair)
2162 Возвращает FilteredTypes
```

<a id="sym-728381"></a>

## FRigVMTemplate::ResolveArgument_NoLock::__anon6caa224a1d02

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2189 · function

```
FRigVMTemplate::ResolveArgument_NoLock::__anon6caa224a1d02( FTypeMap& InOutTypes, const FTypeMap& InResolvedTypes, FTypeMap& InOutRemainingTypesToResolve)
```

Лямбда AST · строки 2189–2199

```
2187 Захват лямбды — []
2190 Записывает в InOutRemainingTypesToResolve значение InOutTypes
2191 Перебор — for(const FTypePair& Pair: InOutTypes)
2193   Если (InResolvedTypes.Contains(Pair.Key))
2195     Вызывает InOutRemainingTypesToResolve.Remove(Pair.Key)
2198 Записывает в InOutTypes значение InResolvedTypes
```

<a id="sym-728382"></a>

## FRigVMTemplate::GetTypesForPermutation

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2235 · function

```
FRigVMTemplateTypeMap FRigVMTemplate::GetTypesForPermutation(const int32 InPermutationIndex) const
```

AST · строки 2235–2238

```
2237 Возвращает GetTypesForPermutation_NoLock(InPermutationIndex, FRigVMRegistryReadLock())
```

<a id="sym-728383"></a>

## FRigVMTemplate::GetTypesForPermutation_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2240 · function

```
FRigVMTemplateTypeMap FRigVMTemplate::GetTypesForPermutation_NoLock(const int32 InPermutationIndex,const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 2240–2265

```
2242 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
2244 Объявляет — FTypeMap TypeMap;
2245 Цикл — for (int32 ArgIndex = 0; ArgIndex < NumArguments(); ++ArgIndex)
2247   Объявляет — const FRigVMTemplateArgument* Argument = GetArgument(ArgIndex);
2248   Объявляет — const TOptional<TRigVMTypeIndex> TypeIndex = Argument->TryToGetTypeIndex_NoLock(InPermutationIndex, InRegistry);
2249   Если (TypeIndex.IsSet())
2251     Если (IsIgnoredType(TypeIndex.GetValue()))
2253       Вызывает TypeMap.Reset()
2254       Возвращает TypeMap
2256     Вызывает TypeMap.Add(Argument->GetName(), TypeIndex.GetValue())
2258   Иначе
2260     Вызывает TypeMap.Reset()
2261     Возвращает TypeMap
2264 Возвращает TypeMap
```

<a id="sym-728384"></a>

## FRigVMTemplate::GetCategory

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2269 · function

```
FString FRigVMTemplate::GetCategory() const
```

AST · строки 2269–2306

```
2271 Если (const FRigVMDispatchFactory* Factory = GetDispatchFactory())
2273   Возвращает Factory->GetCategory()
2276 Объявляет — FString Category;
2277 Вызывает GetPrimaryPermutation()->Struct->GetStringMetaDataHierarchical(FRigVMStruct::CategoryMetaName, &Category)
2279 Если (Category.IsEmpty())
2281   Возвращает Category
2284 Цикл — for (int32 PermutationIndex = 1; PermutationIndex < NumPermutations(); PermutationIndex++)
2286   Объявляет — FString OtherCategory;
2287   Если (GetPermutation(PermutationIndex)->Struct->GetStringMetaDataHierarchical(FRigVMStruct::CategoryMetaName, &OtherCategory))
2289     Цикл с условием — while (!OtherCategory.StartsWith(Category, ESearchCase::IgnoreCase))
2291       Объявляет — FString Left;
2292       Если (Category.Split(TEXT("|"), &Left, nullptr, ESearchCase::IgnoreCase, ESearchDir::FromEnd))
2294         Записывает в Category значение Left
2296       Иначе
2298         Возвращает FString()
2305 Возвращает Category
```

<a id="sym-728385"></a>

## FRigVMTemplate::GetKeywords

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2308 · function

```
FString FRigVMTemplate::GetKeywords() const
```

AST · строки 2308–2334

```
2310 Если (const FRigVMDispatchFactory* Factory = GetDispatchFactory())
2312   Возвращает Factory->GetKeywords()
2315 Объявляет — TArray<FString> KeywordsMetadata;
2316 Вызывает KeywordsMetadata.Add(GetName().ToString())
2318 Цикл — for (int32 PermutationIndex = 0; PermutationIndex < NumPermutations(); PermutationIndex++)
2320   Если (const FRigVMFunction* Function = GetPermutation(PermutationIndex))
2322     Вызывает KeywordsMetadata.Add(Function->Struct->GetDisplayNameText().ToString())
2324     Объявляет — FString FunctionKeyWordsMetadata;
2325     Вызывает Function->Struct->GetStringMetaDataHierarchical(FRigVMStruct::KeywordsMetaName, &FunctionKeyWordsMetadata)
2326     Если (!FunctionKeyWordsMetadata.IsEmpty())
2328       Вызывает KeywordsMetadata.Add(FunctionKeyWordsMetadata)
2333 Возвращает RigVMStringUtils::JoinStrings(KeywordsMetadata, TEXT(","))
```

<a id="sym-728386"></a>

## FRigVMTemplate::UpdateAllArgumentTypesSlow

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2338 · function

```
bool FRigVMTemplate::UpdateAllArgumentTypesSlow(FRigVMRegistryHandle & InRegistry)
```

AST · строки 2338–2401

```
2340 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
2342 Объявляет — const int32 PrimaryArgumentIndex = Arguments.IndexOfByPredicate([](const FRigVMTemplateArgument& Argument) { return Argument.bUseCategories; });
2348 Если (PrimaryArgumentIndex == INDEX_NONE)
2350   Возвращает true
2353 Вызывает InvalidateHash()
2355 Цикл — for(int32 ArgumentIndex = 0; ArgumentIndex < Arguments.Num(); ArgumentIndex++)
2357   Объявляет — FRigVMTemplateArgument& Argument = Arguments[ArgumentIndex];
2358   Если (Argument.bUseCategories || Argument.IsSingleton_NoLock({}, InRegistry))
2360     Переходит к следующей итерации — continue;
2363   Вызывает Argument.TypeIndices.Reset()
2364   Ветка препроцессора — #if WITH_EDITOR
2365     Вызывает Argument.TypeToPermutations.Reset()
2369 Объявляет — const FRigVMTemplateArgument& PrimaryArgument = Arguments[PrimaryArgumentIndex];
2370 Объявляет — TArray<FRigVMTemplateTypeMap, TInlineAllocator<1>> TypesArray;
2371 Объявляет — bool bResult = true;
2373 Объявляет — const FRigVMDispatchFactory* Factory = nullptr;
2374 Если (Delegates.GetDispatchFactoryDelegate.IsBound())
2376   Записывает в Factory значение Delegates.GetDispatchFactoryDelegate.Execute(InRegistry)
2377   Вызывает ensure(Factory)
2380 Вызывает PrimaryArgument.ForEachType([&](const TRigVMTypeIndex PrimaryTypeIndex) { if(!UpdateArgumentTypes_Impl(PrimaryArgument, PrimaryTypeIndex, InRegistry, Factory, TypesArray)) { bResult = false; } return true; }, InRegistry)
2389 Ветка препроцессора — #if WITH_EDITOR
2390   Цикл — for(int32 ArgumentIndex = 0; ArgumentIndex < Arguments.Num(); ArgumentIndex++)
2392     Объявляет — FRigVMTemplateArgument& Argument = Arguments[ArgumentIndex];
2393     Если (Argument.bUseCategories)
2395       Вызывает Argument.UpdateTypeToPermutationsSlow(InRegistry)
2400 Возвращает bResult
```

<a id="sym-728387"></a>

## FRigVMTemplate::UpdateAllArgumentTypesSlow::__anon6caa224a1e02

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2343 · function

```
FRigVMTemplate::UpdateAllArgumentTypesSlow::__anon6caa224a1e02(const FRigVMTemplateArgument& Argument)
```

Лямбда AST · строки 2343–2345

```
2342 Захват лямбды — []
2344 Возвращает Argument.bUseCategories
```

<a id="sym-728388"></a>

## FRigVMTemplate::UpdateAllArgumentTypesSlow::__anon6caa224a1f02

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2381 · function

```
FRigVMTemplate::UpdateAllArgumentTypesSlow::__anon6caa224a1f02(const TRigVMTypeIndex PrimaryTypeIndex)
```

Лямбда AST · строки 2381–2387

```
2380 Захват лямбды — [&]
2382 Если (!UpdateArgumentTypes_Impl(PrimaryArgument, PrimaryTypeIndex, InRegistry, Factory, TypesArray))
2384   Записывает в bResult значение false
2386 Возвращает true
```

<a id="sym-728389"></a>

## FRigVMTemplate::UpdateArgumentTypes_Impl

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2403 · function

```
bool FRigVMTemplate::UpdateArgumentTypes_Impl(const FRigVMTemplateArgument & InPrimaryArgument,const TRigVMTypeIndex InPrimaryTypeIndex,FRigVMRegistryHandle & InRegistry,const FRigVMDispatchFactory * InFactory,TArray<FRigVMTemplateTypeMap,TInlineAllocator<1>> & InOutTypesArray)
```

AST · строки 2403–2481

```
2410 Вызывает InOutTypesArray.Reset()
2411 Если (InFactory)
2413   Вызывает InFactory->GetPermutationsFromArgumentType(InPrimaryArgument.Name, InPrimaryTypeIndex, InOutTypesArray, InRegistry)
2415 Иначе
2415   Если (OnNewArgumentType().IsBound())
2417     Объявляет — FRigVMTemplateTypeMap Types = OnNewArgumentType().Execute(InPrimaryArgument.Name, InPrimaryTypeIndex, InRegistry);
2418     Вызывает InOutTypesArray.Add(Types)
2421 Если (!InOutTypesArray.IsEmpty())
2423   Перебор — for (FRigVMTemplateTypeMap& Types : InOutTypesArray)
2425     Если (Types.Num() == Arguments.Num())
2427       Перебор — for (TPair<FName, TRigVMTypeIndex>& ArgumentAndType : Types)
2430         Вызывает InRegistry->ConvertExecuteContextToBaseType_NoLock(ArgumentAndType.Value)
2434       Если (ContainsPermutation_NoLock(Types, InRegistry))
2436         Возвращает true
2439       Объявляет — uint32 TypeHash=0;
2440       Цикл — for(int32 ArgumentIndex = 0; ArgumentIndex < Arguments.Num(); ArgumentIndex++)
2442         Объявляет — FRigVMTemplateArgument& Argument = Arguments[ArgumentIndex];
2444         Объявляет — const TRigVMTypeIndex* TypeIndexPtr = Types.Find(Argument.Name);
2445         Если (TypeIndexPtr == nullptr)
2447           Возвращает false
2449         Если (*TypeIndexPtr == INDEX_NONE)
2451           Возвращает false
2454         Объявляет — const TRigVMTypeIndex& TypeIndex = *TypeIndexPtr;
2455         Записывает в TypeHash значение HashCombine(TypeHash, GetTypeHash(TypeIndex))
2456         Ветка препроцессора — #if WITH_EDITOR
2457           Вызывает Argument.TypeToPermutations.FindOrAdd(TypeIndex).Add(Permutations.Num())
2459         Если (Argument.bUseCategories || Argument.IsSingleton_NoLock({}, InRegistry))
2461           Переходит к следующей итерации — continue;
2463         Вызывает Argument.TypeIndices.Add(TypeIndex)
2466       Вызывает Permutations.Add(INDEX_NONE)
2467       Вызывает TypesHashToPermutation.Add(TypeHash, Permutations.Num()-1)
2469     Иначе
2471       Возвращает false
2475 Иначе
2477   Возвращает false
2480 Возвращает true
```

<a id="sym-728390"></a>

## FRigVMTemplate::IsIgnoredType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2483 · function

```
bool FRigVMTemplate::IsIgnoredType(const TRigVMTypeIndex & InTypeIndex) const
```

Возвращает результат TypeIndicesToIgnore.Contains с аргументами InTypeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2483–2486

```
2485 Возвращает TypeIndicesToIgnore.Contains(InTypeIndex)
```

<a id="sym-728391"></a>

## FRigVMTemplate::IsIgnoredType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2488 · function

```
bool FRigVMTemplate::IsIgnoredType(const FName & InTypeName) const
```

Возвращает результат TypeNamesToIgnore.Contains с аргументами InTypeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2488–2491

```
2490 Возвращает TypeNamesToIgnore.Contains(InTypeName)
```

<a id="sym-728392"></a>

## FRigVMTemplate::HandlePropagatedArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2493 · function

```
bool FRigVMTemplate::HandlePropagatedArgumentType(const TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry)
```

AST · строки 2493–2601

```
2495 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
2497 Объявляет — const int32 PrimaryArgumentIndex = Arguments.IndexOfByPredicate([](const FRigVMTemplateArgument& Argument) { return Argument.bUseCategories; });
2503 Если (PrimaryArgumentIndex == INDEX_NONE)
2505   Возвращает true
2509 Если (TypeIndicesToIgnore.Remove(InTypeIndex) > 0)
2511   Вызывает TypeNamesToIgnore.Remove(InRegistry->GetType_NoLock(InTypeIndex).CPPType)
2514 Вызывает InvalidateHash()
2516 Объявляет — const FRigVMTemplateArgument& PrimaryArgument = Arguments[PrimaryArgumentIndex];
2517 Объявляет — TArray<FRigVMTemplateTypeMap, TInlineAllocator<1>> TypesArray;
2519 Объявляет — const FRigVMDispatchFactory* Factory = nullptr;
2520 Если (Delegates.GetDispatchFactoryDelegate.IsBound())
2522   Записывает в Factory значение Delegates.GetDispatchFactoryDelegate.Execute(InRegistry)
2523   Вызывает ensure(Factory)
2526 Объявляет — const bool bResult = UpdateArgumentTypes_Impl(PrimaryArgument, InTypeIndex, InRegistry, Factory, TypesArray);
2527 Ветка препроцессора — #if WITH_EDITOR
2528   Если (bResult)
2530     Цикл — for(int32 ArgumentIndex = 0; ArgumentIndex < Arguments.Num(); ArgumentIndex++)
2532       Объявляет — FRigVMTemplateArgument& Argument = Arguments[ArgumentIndex];
2533       Если (Argument.bUseCategories)
2535         Вызывает Argument.UpdateTypeToPermutationsSlow(InRegistry)
2543 Объявляет — bool bUsesMultipleCategories = false;
2544 Цикл — for(int32 ArgumentIndex = 0; ArgumentIndex < Arguments.Num(); ArgumentIndex++)
2546   Объявляет — FRigVMTemplateArgument& Argument = Arguments[ArgumentIndex];
2547   Если (Argument.bUseCategories && Argument.TypeCategories.Num() > 1)
2549     Записывает в bUsesMultipleCategories значение true
2550     Выходит из ближайшего цикла или switch — break;
2553 Если (bUsesMultipleCategories)
2555   Объявляет — TArray<int32> ValidFunctionIndices;
2556   Объявляет — bool bHasChangedPermutations = false;
2558   Цикл — for(int32 PermutationIndex = 0; PermutationIndex < Permutations.Num(); PermutationIndex++)
2560     Объявляет — const int32& FunctionIndex = Permutations[PermutationIndex];
2561     Если (FunctionIndex == INDEX_NONE)
2563       Переходит к следующей итерации — continue;
2565     Вызывает ValidFunctionIndices.Add(FunctionIndex)
2567     Объявляет — FRigVMTemplateTypeMap Types;
2568     Вызывает Types.Reserve(OwnerRegistry->Functions[FunctionIndex].Arguments.Num())
2569     Перебор — for(const FRigVMFunctionArgument& Argument : OwnerRegistry->Functions[FunctionIndex].Arguments)
2571       Объявляет — const TRigVMTypeIndex TypeIndex = OwnerRegistry->GetTypeIndexFromCPPType_NoLock(Argument.Type);
2572       Вызывает check(TypeIndex != INDEX_NONE)
2573       Вызывает Types.Add(Argument.Name, TypeIndex)
2576     Объявляет — const int32 NewPermutationIndex = FindPermutation_NoLock(Types, InRegistry);
2577     Если (NewPermutationIndex != PermutationIndex)
2579       Записывает в OwnerRegistry->Functions[FunctionIndex].PermutationIndex значение NewPermutationIndex
2580       Записывает в bHasChangedPermutations значение true
2584   Если (bHasChangedPermutations)
2586     Цикл — for(int32 PermutationIndex = 0; PermutationIndex < Permutations.Num(); PermutationIndex++)
2588       Записывает в Permutations[PermutationIndex] значение INDEX_NONE
2589       Вызывает UpdateTypesIndicesToPermutationIndices(PermutationIndex, InRegistry)
2591     Перебор — for(int32 FunctionIndex : ValidFunctionIndices)
2593       Объявляет — int32 PermutationIndex = OwnerRegistry->Functions[FunctionIndex].PermutationIndex;
2594       Записывает в Permutations[PermutationIndex] значение FunctionIndex
2595       Вызывает UpdateTypesIndicesToPermutationIndices(PermutationIndex, InRegistry)
2600 Возвращает bResult
```

<a id="sym-728393"></a>

## FRigVMTemplate::HandlePropagatedArgumentType::__anon6caa224a2002

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2498 · function

```
FRigVMTemplate::HandlePropagatedArgumentType::__anon6caa224a2002(const FRigVMTemplateArgument& Argument)
```

Лямбда AST · строки 2498–2500

```
2497 Захват лямбды — []
2499 Возвращает Argument.bUseCategories
```

<a id="sym-728394"></a>

## FRigVMTemplate::UpdateTypesIndicesToPermutationIndices

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2603 · function

```
void FRigVMTemplate::UpdateTypesIndicesToPermutationIndices(int32 InPermutationIndex,const FRigVMRegistryHandle & InRegistry)
```

AST · строки 2603–2614

```
2605 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRigVMTemplate::UpdateTypesIndicesToPermutationIndices)
2607 Объявляет — const FRigVMTemplateTypeMap TypeMap = GetTypesForPermutation_NoLock(InPermutationIndex, InRegistry);
2609 Перебор — for (const TPair<FName, TRigVMTypeIndex>& Pair : TypeMap)
2611   Объявляет — TArray<int32>& PermutationIndices = TypesIndicesToPermutationIndices.FindOrAdd(Pair.Value);
2612   Вызывает PermutationIndices.AddUnique(InPermutationIndex)
```

<a id="sym-728395"></a>

## FRigVMTemplate::HandleTypeRemoval

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2616 · function

```
void FRigVMTemplate::HandleTypeRemoval(TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry)
```

AST · строки 2616–2706

```
2618 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRigVMTemplate::HandleTypeRemoval)
2620 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
2621 Если (IsIgnoredType(InTypeIndex))
2623   Завершает вызов без значения
2626 Вызывает InvalidateHash()
2628 Объявляет — TArray<int32> PermutationIndices;
2629 Объявляет — TArray<int32>* CachedPermutationIndices = TypesIndicesToPermutationIndices.Find(InTypeIndex);
2630 Если (CachedPermutationIndices)
2632   Перебор — for (int32 PermutationIndex : *CachedPermutationIndices)
2634     Если (!RemovedPermutationIndices.Contains(PermutationIndex))
2636       Вызывает PermutationIndices.Add(PermutationIndex)
2641 Ветка препроцессора — #if UE_BUILD_DEBUG
2644   Объявляет — TArray<int32> SlowPermutationIndices;
2645   Объявляет — const int32 CurrentNumPermutations = NumPermutations_NoLock(InRegistry);
2646   Цикл — for (int32 PermutationIndex = 0; PermutationIndex < CurrentNumPermutations; PermutationIndex++)
2648     Объявляет — const FRigVMTemplateTypeMap TypeMap = GetTypesForPermutation_NoLock(PermutationIndex, InRegistry);
2650     Перебор — for (const TPair<FName, TRigVMTypeIndex>& Pair : TypeMap)
2652       Если (Pair.Value == InTypeIndex)
2654         Если (const FRigVMFunction* Permutation = GetPermutation_NoLock(PermutationIndex, InRegistry))
2656           Вызывает SlowPermutationIndices.Add(PermutationIndex)
2658         Выходит из ближайшего цикла или switch — break;
2664   Если (PermutationIndices.Num() != SlowPermutationIndices.Num())
2666     Вызывает UE_LOGF(LogRigVM, Error, "HandleTypeRemoval: bad permutation count %d v %d (%d)", PermutationIndices.Num(), SlowPermutationIndices.Num(), PermutationIndices.Num() > 0 ? PermutationIndices[0] : SlowPermutationIndices[0])
2669   Иначе
2671     Цикл — for (int32 TestIndex = 0; TestIndex < PermutationIndices.Num(); TestIndex++)
2673       Если (PermutationIndices[TestIndex] != SlowPermutationIndices[TestIndex])
2675         Вызывает UE_LOGF(LogRigVM, Error, "HandleTypeRemoval: bad permutation index %d v %d", PermutationIndices[TestIndex], SlowPermutationIndices[TestIndex])
2681   Записывает в PermutationIndices значение SlowPermutationIndices
2685 Перебор — for (int32 PermutationIndex : PermutationIndices)
2687   Если (const FRigVMFunction* Permutation = GetPermutation_NoLock(PermutationIndex, InRegistry))
2689     Объявляет — const int32 FunctionIndex = Permutation->Index;
2690     Вызывает InRegistry->RemoveFunction_NoLock(FunctionIndex)
2691     Записывает в Permutations[PermutationIndex] значение INDEX_NONE
2694   Вызывает RemovedPermutationIndices.Add(PermutationIndex)
2697 Вызывает TypeIndicesToIgnore.Add(InTypeIndex)
2698 Вызывает TypeNamesToIgnore.Add(InRegistry->GetType_NoLock(InTypeIndex).CPPType)
2700 Ветка препроцессора — #if WITH_EDITOR
2701   Перебор — for (FRigVMTemplateArgument& Argument : Arguments)
2703     Вызывает Argument.TypeToPermutations.Remove(InTypeIndex)
```

<a id="sym-728396"></a>

## FRigVMTemplate::GetDispatchFactory

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2708 · function

```
const FRigVMDispatchFactory * FRigVMTemplate::GetDispatchFactory() const
```

AST · строки 2708–2712

```
2710 Объявляет — FRigVMRegistryReadLock Lock;
2711 Возвращает GetDispatchFactory_NoLock(Lock)
```

<a id="sym-728397"></a>

## FRigVMTemplate::GetDispatchFactory_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2714 · function

```
const FRigVMDispatchFactory * FRigVMTemplate::GetDispatchFactory_NoLock(const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 2714–2719

```
2716 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
2718 Возвращает UsesDispatch() ? Delegates.GetDispatchFactoryDelegate.Execute(InRegistry) : nullptr
```

<a id="sym-728398"></a>

## FRigVMTemplate::RecomputeTypesHashToPermutations

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2721 · function

```
void FRigVMTemplate::RecomputeTypesHashToPermutations(const FRigVMRegistryHandle & InRegistry)
```

AST · строки 2721–2734

```
2723 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
2725 Объявляет — TArray<FRigVMTypeCacheScope_NoLock> TypeCaches;
2726 Вызывает TypeCaches.SetNum(NumArguments())
2728 Цикл — for(int32 ArgIndex = 0; ArgIndex < NumArguments(); ArgIndex++)
2730   Операция — (void)TypeCaches[ArgIndex].UpdateIfRequired(InRegistry, Arguments[ArgIndex])
2733 Вызывает RecomputeTypesHashToPermutations(TypeCaches, InRegistry)
```

<a id="sym-728399"></a>

## FRigVMTemplate::RecomputeTypesHashToPermutations

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2736 · function

```
void FRigVMTemplate::RecomputeTypesHashToPermutations(const TArray<FRigVMTypeCacheScope_NoLock> & InTypeCaches,const FRigVMRegistryHandle & InRegistry)
```

AST · строки 2736–2760

```
2738 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
2740 Вызывает TypesHashToPermutation.Reset()
2742 Объявляет — bool bAnyArgumentWithZeroTypes = false;
2743 Цикл — for(int32 ArgIndex = 0; ArgIndex < InTypeCaches.Num(); ArgIndex++)
2745   Записывает в bAnyArgumentWithZeroTypes значение bAnyArgumentWithZeroTypes || InTypeCaches[ArgIndex].GetNumTypes_NoLock() == 0
2748 Если (!bAnyArgumentWithZeroTypes)
2750   Цикл — for (int32 PermutationIndex=0; PermutationIndex<NumPermutations_NoLock(InRegistry); ++PermutationIndex)
2752     Объявляет — uint32 TypesHash=0;
2753     Цикл — for (int32 ArgIndex=0; ArgIndex < InTypeCaches.Num(); ++ArgIndex)
2755       Записывает в TypesHash значение HashCombine(TypesHash, GetTypeHash(InTypeCaches[ArgIndex].GetTypeIndex_NoLock(PermutationIndex)))
2757     Вызывает TypesHashToPermutation.Add(TypesHash, PermutationIndex)
```

<a id="sym-728400"></a>

## FRigVMTemplate::UpdateTypesHashToPermutation

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2762 · function

```
void FRigVMTemplate::UpdateTypesHashToPermutation(const int32 InPermutation,const FRigVMRegistryHandle & InRegistry)
```

AST · строки 2762–2777

```
2764 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
2766 Если (!Permutations.IsValidIndex(InPermutation))
2768   Завершает вызов без значения
2771 Объявляет — uint32 TypeHash=0;
2772 Перебор — for (const FRigVMTemplateArgument& Argument : Arguments)
2774   Записывает в TypeHash значение HashCombine(TypeHash, GetTypeHash(Argument.GetTypeIndex_NoLock(InPermutation, InRegistry)))
2776 Вызывает TypesHashToPermutation.Add(TypeHash, InPermutation)
```

<a id="sym-728401"></a>

## FRigVMTemplate::GetFlattenedArgumentInfos_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2779 · function

```
TArray<FRigVMTemplateArgumentInfo> FRigVMTemplate::GetFlattenedArgumentInfos_NoLock(FRigVMRegistryHandle & InRegistry) const
```

AST · строки 2779–2800

```
2781 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
2783 Объявляет — TArray<FRigVMTemplateArgumentInfo> Infos;
2784 Перебор — for (const FRigVMTemplateArgument& Argument : Arguments)
2786   Объявляет — TArray<TRigVMTypeIndex> TypeIndices;
2787   Вызывает Argument.GetAllTypes_NoLock(TypeIndices, InRegistry)
2788   Вызывает check(!TypeIndices.IsEmpty())
2790   Если (Argument.IsSingleton_NoLock({}, InRegistry))
2792     Вызывает Infos.Add(FRigVMTemplateArgumentInfo::MakeFlattenedFromTypeIndices(Argument.Name, Argument.Direction, {TypeIndices[0]}))
2794   Иначе
2796     Вызывает Infos.Add(FRigVMTemplateArgumentInfo::MakeFlattenedFromTypeIndices(Argument.Name, Argument.Direction, TypeIndices))
2799 Возвращает Infos
```

<a id="sym-728402"></a>

## FRigVMTemplate::GetFlattenedArgumentInfosForFunctions_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2802 · function

```
TArray<FRigVMTemplateArgumentInfo> FRigVMTemplate::GetFlattenedArgumentInfosForFunctions_NoLock(const TArray<const FRigVMFunction * > & InFunctions,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 2802–2855

```
2804 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
2806 Объявляет — TMap<FName, TArray<TRigVMTypeIndex>> TypeIndices;
2808 Перебор — for(const FRigVMFunction* Function : InFunctions)
2810   Вызывает check(Function->OwnerRegistry == this->OwnerRegistry)
2811   Вызывает check(Function->TemplateIndex == this->Index)
2813   Объявляет — TArray<TRigVMTypeIndex> TypeIndicesForFunction;
2814   Вызывает Function->GetArgumentTypeIndices_NoLock(InRegistry, TypeIndicesForFunction)
2815   Вызывает check(TypeIndicesForFunction.Num() == Function->Arguments.Num())
2817   Цикл — for (int32 ArgumentIndex = 0; ArgumentIndex < Function->Arguments.Num(); ArgumentIndex++)
2819     Вызывает TypeIndices.FindOrAdd(Function->Arguments[ArgumentIndex].Name).Add(TypeIndicesForFunction[ArgumentIndex])
2823 Объявляет — TArray<FRigVMTemplateArgumentInfo> Infos;
2824 Перебор — for(const FRigVMTemplateArgument& Argument : Arguments)
2826   Объявляет — TArray<TRigVMTypeIndex> ArgumentTypeIndices = TypeIndices.FindChecked(Argument.Name);
2827   Вызывает check(!ArgumentTypeIndices.IsEmpty())
2829   Объявляет — bool bIsSingleton = false;
2830   Если (ArgumentTypeIndices.Num() > 1)
2832     Записывает в bIsSingleton значение true
2833     Объявляет — const TRigVMTypeIndex FirstTypeIndex = ArgumentTypeIndices[0];
2834     Перебор — for (const TRigVMTypeIndex& TypeIndex : ArgumentTypeIndices)
2836       Если (FirstTypeIndex != TypeIndex)
2838         Записывает в bIsSingleton значение false
2839         Выходит из ближайшего цикла или switch — break;
2844   Если (bIsSingleton)
2846     Вызывает Infos.Add(FRigVMTemplateArgumentInfo::MakeFlattenedFromTypeIndices(Argument.Name, Argument.Direction, {ArgumentTypeIndices[0]}))
2848   Иначе
2850     Вызывает Infos.Add(FRigVMTemplateArgumentInfo::MakeFlattenedFromTypeIndices(Argument.Name, Argument.Direction, ArgumentTypeIndices))
2854 Возвращает Infos
```

<a id="sym-728403"></a>

## GetTypeHash_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2892 · function

```
uint32 GetTypeHash_NoLock(const FRigVMTemplateArgument & InArgument,const FRigVMRegistryHandle & InRegistry)
```

AST · строки 2892–2902

```
2894 Объявляет — uint32 Hash = GetTypeHash(InArgument.Name.ToString());
2895 Записывает в Hash значение HashCombine(Hash, GetTypeHash((int32)InArgument.Direction))
2896 Вызывает InArgument.ForEachType([&](const TRigVMTypeIndex TypeIndex) { Hash = HashCombine(Hash, InRegistry->GetHashForType_NoLock(TypeIndex)); return true; }, InRegistry)
2901 Возвращает Hash
```

<a id="sym-728404"></a>

## GetTypeHash_NoLock::__anon6caa224a2102

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2897 · function

```
GetTypeHash_NoLock::__anon6caa224a2102(const TRigVMTypeIndex TypeIndex)
```

Лямбда AST · строки 2897–2900

```
2896 Захват лямбды — [&]
2898 Записывает в Hash значение HashCombine(Hash, InRegistry->GetHashForType_NoLock(TypeIndex))
2899 Возвращает true
```

<a id="sym-728405"></a>

## GetTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2904 · function

```
uint32 GetTypeHash(const FRigVMTemplate & InTemplate)
```

AST · строки 2904–2907

```
2906 Возвращает InTemplate.ComputeTypeHash(FRigVMRegistryReadLock())
```

<a id="sym-728406"></a>

## GetTypeHash_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2909 · function

```
uint32 GetTypeHash_NoLock(const FRigVMTemplate & InTemplate,const FRigVMRegistryHandle & InRegistry)
```

AST · строки 2909–2931

```
2911 Если (InTemplate.Hash != UINT32_MAX)
2913   Возвращает InTemplate.Hash
2916 Объявляет — uint32 Hash = GetTypeHash(InTemplate.GetNotation().ToString());
2917 Перебор — for(const FRigVMTemplateArgument& Argument : InTemplate.Arguments)
2919   Записывает в Hash значение HashCombine(Hash, GetTypeHash_NoLock(Argument, InRegistry))
2924 Если (const FRigVMDispatchFactory* Factory = InTemplate.GetDispatchFactory_NoLock(InRegistry))
2926   Записывает в Hash значение HashCombine(Hash, GetTypeHash(Factory->GetFactoryName().ToString()))
2929 Записывает в InTemplate.Hash значение Hash
2930 Возвращает Hash
```

<a id="sym-728407"></a>

## FRigVMTemplate::ComputeTypeHash

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2933 · function

```
uint32 FRigVMTemplate::ComputeTypeHash(const FRigVMRegistryHandle & InRegistry) const
```

AST · строки 2933–2938

```
2935 Вызывает check(InRegistry.GetRegistry() == OwnerRegistry)
2937 Возвращает GetTypeHash_NoLock(*this, InRegistry)
```

<a id="sym-728408"></a>

## FRigVMTypeCacheScope_NoLock::FRigVMTypeCacheScope_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2940 · function

```
FRigVMTypeCacheScope_NoLock::FRigVMTypeCacheScope_NoLock()
```

AST · строки 2940–2945

```
2941 Инициализирует — : Registry(nullptr) , Argument(nullptr) , bShouldCopyTypes(false)
2944 Пустое тело функции.
```

<a id="sym-728409"></a>

## FRigVMTypeCacheScope_NoLock::FRigVMTypeCacheScope_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2947 · function

```
FRigVMTypeCacheScope_NoLock::FRigVMTypeCacheScope_NoLock(const FRigVMRegistryHandle & InRegistry,const FRigVMTemplateArgument & InArgument)
```

AST · строки 2947–2952

```
2948 Инициализирует — : Registry(const_cast<FRigVMRegistry_NoLock*>(InRegistry.GetRegistry())) , Argument(&InArgument) , bShouldCopyTypes(InArgument.FilterType != nullptr)
2951 Пустое тело функции.
```

<a id="sym-728410"></a>

## FRigVMTypeCacheScope_NoLock::~FRigVMTypeCacheScope_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2954 · function

```
FRigVMTypeCacheScope_NoLock::~FRigVMTypeCacheScope_NoLock()
```

AST · строки 2954–2956

```
2955 Пустое тело функции.
```

<a id="sym-728411"></a>

## FRigVMTypeCacheScope_NoLock::UpdateIfRequired

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2958 · function

```
const FRigVMTypeCacheScope_NoLock & FRigVMTypeCacheScope_NoLock::UpdateIfRequired(const FRigVMRegistryHandle & InRegistry,const FRigVMTemplateArgument & InArgument)
```

Границы Ctags · строки 2958–2971

```
2960 Если (Registry != InRegistry.GetRegistry())
2962   Записывает в Registry значение const_cast<FRigVMRegistry_NoLock*>(InRegistry.GetRegistry())
2963   Записывает в Argument значение nullptr
2965 Если (Argument != &InArgument)
2967   Записывает в Argument значение &InArgument
2968   Записывает в bShouldCopyTypes значение InArgument.FilterType != nullptr
2970 Возвращает *this
```

<a id="sym-728412"></a>

## FRigVMTypeCacheScope_NoLock::GetNumTypes_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2973 · function

```
int32 FRigVMTypeCacheScope_NoLock::GetNumTypes_NoLock() const
```

AST · строки 2973–2990

```
2975 Вызывает check(Registry)
2976 Если (!NumTypes.IsSet())
2978   Если (bShouldCopyTypes)
2980     Вызывает UpdateTypesIfRequired()
2981     Записывает в NumTypes значение Types.GetValue().Num()
2983   Иначе
2985     Вызывает check(Argument)
2986     Записывает в NumTypes значение Argument->GetNumTypes_NoLock(Registry->GetHandle_NoLock())
2989 Возвращает NumTypes.GetValue()
```

<a id="sym-728413"></a>

## FRigVMTypeCacheScope_NoLock::GetTypeIndex_NoLock

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 2992 · function

```
TRigVMTypeIndex FRigVMTypeCacheScope_NoLock::GetTypeIndex_NoLock(int32 InIndex) const
```

AST · строки 2992–3010

```
2994 Вызывает check(Registry)
2995 Если (!Types.IsSet())
2997   Если (bShouldCopyTypes)
2999     Вызывает UpdateTypesIfRequired()
3001   Иначе
3003     Возвращает Argument->GetTypeIndex_NoLock(InIndex, Registry->GetHandle_NoLock())
3008 Объявляет — const TArray<TRigVMTypeIndex>& TypeArray = Types.GetValue();
3009 Возвращает TypeArray.IsValidIndex(InIndex) ? TypeArray[InIndex] : TypeArray[0]
```

<a id="sym-728414"></a>

## FRigVMTypeCacheScope_NoLock::UpdateTypesIfRequired

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 3012 · function

```
void FRigVMTypeCacheScope_NoLock::UpdateTypesIfRequired() const
```

AST · строки 3012–3029

```
3014 Вызывает check(Registry)
3015 Вызывает check(bShouldCopyTypes)
3016 Если (Types.IsSet())
3018   Завершает вызов без значения
3020 Записывает в Types значение TArray<TRigVMTypeIndex>()
3021 Объявляет — TArray<TRigVMTypeIndex>& TypesArray = Types.GetValue();
3022 Вызывает TypesArray.Reserve(Argument->GetNumTypes_NoLock(Registry->GetHandle_NoLock()))
3024 Вызывает Argument->ForEachType([&TypesArray](const TRigVMTypeIndex Type) { TypesArray.Add(Type); return true; }, Registry->GetHandle_NoLock())
```

<a id="sym-728415"></a>

## FRigVMTypeCacheScope_NoLock::UpdateTypesIfRequired::__anon6caa224a2202

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMTemplate.cpp, строка 3025 · function

```
FRigVMTypeCacheScope_NoLock::UpdateTypesIfRequired::__anon6caa224a2202(const TRigVMTypeIndex Type)
```

Лямбда AST · строки 3025–3028

```
3024 Захват лямбды — [&TypesArray]
3026 Вызывает TypesArray.Add(Type)
3027 Возвращает true
```

<a id="sym-728416"></a>

## URigVMUserWorkflowOptions::RequiresDialog

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMUserWorkflow.cpp, строка 11 · function

```
bool URigVMUserWorkflowOptions::RequiresDialog() const
```

AST · строки 11–24

```
13 Цикл — for (TFieldIterator<FProperty> It(GetClass()); It; ++It)
15   Если (const FProperty* Property = CastField<FProperty>(*It))
17     Если (RequiresDialog(Property))
19       Возвращает true
23 Возвращает false
```

<a id="sym-728417"></a>

## URigVMUserWorkflowOptions::RequiresDialog

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMUserWorkflow.cpp, строка 26 · function

```
bool URigVMUserWorkflowOptions::RequiresDialog(const FProperty * InProperty) const
```

AST · строки 26–37

```
28 Если (!InProperty->HasAnyPropertyFlags(CPF_Edit))
30   Возвращает false
32 Если (InProperty->HasAnyPropertyFlags(CPF_DisableEditOnInstance))
34   Возвращает false
36 Возвращает true
```

<a id="sym-728418"></a>

## URigVMUserWorkflowOptions::Report

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMUserWorkflow.cpp, строка 39 · function

```
void URigVMUserWorkflowOptions::Report(EMessageSeverity::Type InSeverity,const FString & InMessage) const
```

AST · строки 39–60

```
41 Если (ReportDelegate.IsBound())
43   Вызывает ReportDelegate.Execute(InSeverity, GetSubject(), InMessage)
45 Иначе
47   Если (InSeverity == EMessageSeverity::Error)
49     Вызывает FScriptExceptionHandler::Get().HandleException(ELogVerbosity::Error, *InMessage, *FString())
51   Иначе
51     Если (InSeverity == EMessageSeverity::Warning)
53       Вызывает FScriptExceptionHandler::Get().HandleException(ELogVerbosity::Warning, *InMessage, *FString())
55     Иначе
57       Вызывает UE_LOGF(LogRigVM, Display, "%ls", *InMessage)
```

<a id="sym-728419"></a>

## FRigVMUserWorkflow::Perform

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMUserWorkflow.cpp, строка 64 · function

```
bool FRigVMUserWorkflow::Perform(const URigVMUserWorkflowOptions * InOptions,UObject * InController) const
```

AST · строки 64–81

```
66 Если (!IsValid() || !ValidateOptions(InOptions))
68   Возвращает false
71 Если (PerformDelegate.IsBound())
73   Возвращает PerformDelegate.Execute(InOptions, InController)
75 Иначе
75   Если (PerformDynamicDelegate.IsBound())
77     Возвращает PerformDynamicDelegate.Execute(InOptions, InController)
80 Возвращает false
```

<a id="sym-728420"></a>

## FRigVMUserWorkflow::ValidateOptions

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMUserWorkflow.cpp, строка 83 · function

```
bool FRigVMUserWorkflow::ValidateOptions(const URigVMUserWorkflowOptions * InOptions) const
```

AST · строки 83–118

```
85 Объявляет — UClass* ExpectedOptionsClass = GetOptionsClass();
86 Если (!ensure(ExpectedOptionsClass != nullptr))
88   Возвращает false
91 Если (!ensure(ExpectedOptionsClass->IsChildOf(URigVMUserWorkflowOptions::StaticClass())))
93   Возвращает false
96 Если (!ensure(InOptions != nullptr))
98   Возвращает false
101 Если (!ensure(InOptions->IsValid()))
103   Возвращает false
106 Если (!ensure(InOptions->GetClass()->IsChildOf(ExpectedOptionsClass)))
108   Вызывает InOptions->Reportf( EMessageSeverity::Error, TEXT("Workflow '%s' cannot execute: Options are of type '%s' - expected was type '%s'."), *GetTitle(), *InOptions->GetClass()->GetName(), *ExpectedOptionsClass->GetName())
114   Возвращает false
117 Возвращает true
```

<a id="sym-728421"></a>

## FRigVMGraphVariableDescription::ToExternalVariable

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMVariableDescription.cpp, строка 7 · function

```
FRigVMExternalVariable FRigVMGraphVariableDescription::ToExternalVariable() const
```

Возвращает результат RigVMVariableUtils::ExternalVariableFromRigVMVariableDescription с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает RigVMVariableUtils::ExternalVariableFromRigVMVariableDescription(*this)
```

<a id="sym-728422"></a>

## FRigVMGraphVariableDescription::ChangeType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMVariableDescription.cpp, строка 12 · function

```
bool FRigVMGraphVariableDescription::ChangeType(const FString & InCPPType,UObject * InCPPTypeObject)
```

AST · строки 12–25

```
14 Записывает в CPPType значение InCPPType
15 Записывает в CPPTypeObject значение InCPPTypeObject
16 Если (CPPTypeObject)
18   Записывает в CPPTypeObjectPath значение *CPPTypeObject->GetPathName()
20 Иначе
22   Записывает в CPPTypeObjectPath значение NAME_None
24 Возвращает true
```

<a id="sym-728423"></a>

## RigVMVariableUtils::ExternalVariableFromRigVMVariableDescription

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMVariableDescription.cpp, строка 27 · function

```
FRigVMExternalVariable RigVMVariableUtils::ExternalVariableFromRigVMVariableDescription(const FRigVMGraphVariableDescription & InVariableDescription)
```

AST · строки 27–47

```
29 Объявляет — FString CPPTypeName = InVariableDescription.CPPType;
30 Если (UEnum* Enum = Cast<UEnum>(InVariableDescription.CPPTypeObject))
32   Записывает в CPPTypeName значение Enum->GetName()
33   Если (RigVMTypeUtils::IsArrayType(InVariableDescription.CPPType))
35     Записывает в CPPTypeName значение RigVMTypeUtils::ArrayTypeFromBaseType(CPPTypeName)
39 Объявляет — FRigVMExternalVariable Variable = FRigVMExternalVariable::Make( InVariableDescription.Guid, InVariableDescription.Name, CPPTypeName, InVariableDescription.CPPTypeObject, InVariableDescription.bPublic, false);
46 Возвращает Variable
```

<a id="sym-728424"></a>

## RigVMVariableUtils::VariableDescriptionFromPropertyDesc

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMVariableDescription.cpp, строка 49 · function

```
FRigVMGraphVariableDescription RigVMVariableUtils::VariableDescriptionFromPropertyDesc(const FPropertyBagPropertyDesc & InPropertyDesc)
```

AST · строки 49–143

```
51 Объявляет — FRigVMGraphVariableDescription Variable;
53 Ветка препроцессора — #if WITH_EDITOR
54   Записывает в Variable.Name значение *InPropertyDesc.GetMetaData(TEXT("DisplayName"))
55   Если (Variable.Name.IsNone())
59     Записывает в Variable.Name значение InPropertyDesc.Name
61   Ветка препроцессора — #else
62     Записывает в Variable.Name значение InPropertyDesc.Name
65 Выбор ветви — switch (InPropertyDesc.ValueType)
67   Ветка EPropertyBagPropertyType::Bool
67     Записывает в Variable.CPPType значение RigVMTypeUtils::BoolType
67     Выходит из ближайшего цикла или switch — break;
68   Ветка EPropertyBagPropertyType::Byte
68     Записывает в Variable.CPPType значение RigVMTypeUtils::UInt8Type
68     Выходит из ближайшего цикла или switch — break;
69   Ветка EPropertyBagPropertyType::Int32
69     Записывает в Variable.CPPType значение RigVMTypeUtils::Int32Type
69     Выходит из ближайшего цикла или switch — break;
70   Ветка EPropertyBagPropertyType::UInt32
70     Записывает в Variable.CPPType значение RigVMTypeUtils::UInt32Type
70     Выходит из ближайшего цикла или switch — break;
71   Ветка EPropertyBagPropertyType::Int64
71     Записывает в Variable.CPPType значение RigVMTypeUtils::Int64Type
71     Выходит из ближайшего цикла или switch — break;
72   Ветка EPropertyBagPropertyType::UInt64
72     Записывает в Variable.CPPType значение RigVMTypeUtils::UInt64Type
72     Выходит из ближайшего цикла или switch — break;
73   Ветка EPropertyBagPropertyType::Float
73     Записывает в Variable.CPPType значение RigVMTypeUtils::FloatType
73     Выходит из ближайшего цикла или switch — break;
74   Ветка EPropertyBagPropertyType::Double
74     Записывает в Variable.CPPType значение RigVMTypeUtils::DoubleType
74     Выходит из ближайшего цикла или switch — break;
75   Ветка EPropertyBagPropertyType::Name
75     Записывает в Variable.CPPType значение RigVMTypeUtils::FNameType
75     Выходит из ближайшего цикла или switch — break;
76   Ветка EPropertyBagPropertyType::String
76     Записывает в Variable.CPPType значение RigVMTypeUtils::FStringType
76     Выходит из ближайшего цикла или switch — break;
77   Ветка EPropertyBagPropertyType::Text
77     Записывает в Variable.CPPType значение RigVMTypeUtils::FTextType
77     Выходит из ближайшего цикла или switch — break;
78   Ветка EPropertyBagPropertyType::Struct
80     Объявляет — const UScriptStruct* Struct = CastChecked<const UScriptStruct>(InPropertyDesc.ValueTypeObject);
81     Записывает в Variable.CPPType значение RigVMTypeUtils::GetUniqueStructTypeName(Struct)
82     Выходит из ближайшего цикла или switch — break;
84   Ветка EPropertyBagPropertyType::Enum
86     Объявляет — const UEnum* Enum = CastChecked<const UEnum>(InPropertyDesc.ValueTypeObject);
87     Записывает в Variable.CPPType значение *RigVMTypeUtils::CPPTypeFromEnum(Enum)
88     Выходит из ближайшего цикла или switch — break;
90   Ветка EPropertyBagPropertyType::Class
92     Записывает в Variable.CPPType значение RigVMTypeUtils::CPPTypeFromObject(InPropertyDesc.ValueTypeObject, RigVMTypeUtils::EClassArgType::AsClass)
93     Выходит из ближайшего цикла или switch — break;
95   Ветка EPropertyBagPropertyType::Object
97     Записывает в Variable.CPPType значение RigVMTypeUtils::CPPTypeFromObject(InPropertyDesc.ValueTypeObject, RigVMTypeUtils::EClassArgType::AsObject)
98     Выходит из ближайшего цикла или switch — break;
101 Цикл — for (uint32 i=0; i<InPropertyDesc.ContainerTypes.Num(); ++i)
103   Если (InPropertyDesc.ContainerTypes[i] == EPropertyBagContainerType::Array)
105     Записывает в Variable.CPPType значение RigVMTypeUtils::ArrayTypeFromBaseType(Variable.CPPType)
109 Если (InPropertyDesc.ValueTypeObject != nullptr)
111   Записывает в Variable.CPPTypeObjectPath значение *InPropertyDesc.ValueTypeObject.GetPathName()
112   Записывает в Variable.CPPTypeObject значение RigVMTypeUtils::FindObjectFromCPPTypeObjectPath(Variable.CPPTypeObjectPath.ToString())
115 Ветка препроцессора — #if WITH_EDITOR
116   Если (InPropertyDesc.HasMetaData(FBlueprintMetadata::MD_Tooltip))
118     Записывает в Variable.Tooltip значение FText::FromString(InPropertyDesc.GetMetaData(FBlueprintMetadata::MD_Tooltip))
120   Если (InPropertyDesc.HasMetaData(FBlueprintMetadata::MD_ExposeOnSpawn))
122     Записывает в Variable.bExposedOnSpawn значение InPropertyDesc.GetMetaData(FBlueprintMetadata::MD_ExposeOnSpawn) == TEXT("true")
124   Если (InPropertyDesc.HasMetaData(FBlueprintMetadata::MD_Private))
126     Записывает в Variable.bPrivate значение InPropertyDesc.GetMetaData(FBlueprintMetadata::MD_Private) == TEXT("true")
128   Если (InPropertyDesc.HasMetaData(FBlueprintMetadata::MD_FunctionCategory))
130     Записывает в Variable.Category значение FText::FromString(InPropertyDesc.GetMetaData(FBlueprintMetadata::MD_FunctionCategory))
133 Если (InPropertyDesc.PropertyFlags & CPF_Interp)
135   Записывает в Variable.bExposeToCinematics значение true
137 Если ((InPropertyDesc.PropertyFlags & CPF_DisableEditOnInstance) == 0)
139   Записывает в Variable.bPublic значение true
141 Записывает в Variable.Guid значение InPropertyDesc.ID
142 Возвращает Variable
```

<a id="sym-728425"></a>

## RigVMVariableUtils::PropertyDescriptionFromVariableDescription

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMCore/RigVMVariableDescription.cpp, строка 145 · function

```
FRigVMPropertyDescription RigVMVariableUtils::PropertyDescriptionFromVariableDescription(const FRigVMGraphVariableDescription & InVariable,const bool bAllowSpacesInName)
```

AST · строки 145–175

```
147 Объявляет — EPropertyFlags PropertyFlags = CPF_Edit | CPF_BlueprintVisible | CPF_DisableEditOnInstance | CPF_Interp;
148 Если (InVariable.bPublic)
150   Обновляет PropertyFlags операцией &= с ~CPF_DisableEditOnInstance
152 Если (InVariable.bExposeToCinematics)
154   Обновляет PropertyFlags операцией |= с CPF_Interp
157 Ветка препроцессора — #if WITH_EDITOR
158   Объявляет — TMap<FName, FString> MetaData;
159   Вызывает MetaData.Add(FBlueprintMetadata::MD_Tooltip, InVariable.Tooltip.ToString())
160   Вызывает MetaData.Add(FBlueprintMetadata::MD_FunctionCategory, InVariable.Category.ToString())
161   Если (InVariable.bExposedOnSpawn)
163     Вызывает MetaData.Add(FBlueprintMetadata::MD_ExposeOnSpawn, TEXT("true"))
165   Если (InVariable.bPrivate)
167     Вызывает MetaData.Add(FBlueprintMetadata::MD_Private, TEXT("true"))
169   Объявляет — FRigVMPropertyDescription Result(InVariable.Name, InVariable.CPPType, InVariable.CPPTypeObject, InVariable.DefaultValue, PropertyFlags, MetaData, bAllowSpacesInName);
170   Ветка препроцессора — #else
171     Объявляет — FRigVMPropertyDescription Result(InVariable.Name, InVariable.CPPType, InVariable.CPPTypeObject, InVariable.DefaultValue, PropertyFlags, bAllowSpacesInName);
173 Записывает в Result.Guid значение InVariable.Guid
174 Возвращает Result
```

<a id="sym-728426"></a>

## FRigVMFunction_AnimEasingType_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Animation/RigVMFunction_AnimEasing.cpp, строка 7 · function

```
FRigVMFunction_AnimEasingType_Execute()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-728427"></a>

## FRigVMFunction_AnimEasing_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Animation/RigVMFunction_AnimEasing.cpp, строка 11 · function

```
FRigVMFunction_AnimEasing_Execute()
```

AST · строки 11–21

```
13 Если (FMath::IsNearlyEqual(SourceMinimum, SourceMaximum))
15   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("The source minimum and maximum are the same."))
18 Записывает в Result значение FMath::Clamp<float>((Value - SourceMinimum) / (SourceMaximum - SourceMinimum), 0.f, 1.f)
19 Записывает в Result значение FRigVMMathLibrary::EaseFloat(Result, Type)
20 Записывает в Result значение FMath::Lerp<float>(TargetMinimum, TargetMaximum, Result)
```

<a id="sym-728428"></a>

## FRigVMFunction_AnimEvalRichCurve_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Animation/RigVMFunction_AnimEvalRichCurve.cpp, строка 8 · function

```
FRigVMFunction_AnimEvalRichCurve_Execute()
```

AST · строки 8–23

```
10 Если (FMath::IsNearlyEqual(SourceMinimum, SourceMaximum))
12   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("The source minimum and maximum are the same."))
15 Записывает в Result значение FMath::Clamp<float>((Value - SourceMinimum) / (SourceMaximum - SourceMinimum), 0.f, 1.f)
17 Если (Curve.GetRichCurveConst()->GetNumKeys() > 0)
19   Записывает в Result значение Curve.GetRichCurveConst()->Eval(Result, 0.f)
22 Записывает в Result значение FMath::Lerp<float>(TargetMinimum, TargetMaximum, Result)
```

<a id="sym-728429"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Animation/RigVMFunction_AnimEvalRichCurve.cpp, строка 28 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_AnimEvalRichCurve)
```

AST · строки 28–43

```
30 Записывает в Unit.Value значение 0.f
31 Вызывает Execute()
32 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 0.f), TEXT("unexpected curve result"))
33 Записывает в Unit.Value значение 0.5f
34 Вызывает Execute()
35 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 0.5f), TEXT("unexpected curve result"))
36 Записывает в Unit.Value значение 1.f
37 Вызывает Execute()
38 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 1.f), TEXT("unexpected curve result"))
39 Записывает в Unit.Value значение 1.5f
40 Вызывает Execute()
41 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 1.f), TEXT("unexpected curve result"))
42 Возвращает true
```

<a id="sym-728430"></a>

## FRigVMFunction_AnimRichCurve_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Animation/RigVMFunction_AnimRichCurve.cpp, строка 7 · function

```
FRigVMFunction_AnimRichCurve_Execute()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-728431"></a>

## FRigVMFunction_GetDeltaTime_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Animation/RigVMFunction_GetDeltaTime.cpp, строка 7 · function

```
FRigVMFunction_GetDeltaTime_Execute()
```

AST · строки 7–10

```
9 Записывает в Result значение ExecuteContext.GetDeltaTime<float>()
```

<a id="sym-728432"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Animation/RigVMFunction_GetDeltaTime.cpp, строка 15 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_GetDeltaTime)
```

AST · строки 15–21

```
17 Вызывает ExecuteContext.SetDeltaTime(0.2)
18 Вызывает Execute()
19 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 0.2f), TEXT("unexpected delta time"))
20 Возвращает true
```

<a id="sym-728433"></a>

## FRigVMFunction_GetAbsoluteTime_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Animation/RigVMFunction_GetDeltaTime.cpp, строка 24 · function

```
FRigVMFunction_GetAbsoluteTime_Execute()
```

AST · строки 24–27

```
26 Записывает в Result значение ExecuteContext.GetAbsoluteTime<float>()
```

<a id="sym-728434"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Animation/RigVMFunction_GetDeltaTime.cpp, строка 31 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_GetAbsoluteTime)
```

AST · строки 31–37

```
33 Вызывает ExecuteContext.SetAbsoluteTime(7.0f)
34 Вызывает Execute()
35 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 7.0f), TEXT("unexpected absolute time"))
36 Возвращает true
```

<a id="sym-728435"></a>

## FRigVMFunction_GetWorldTime_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Animation/RigVMFunction_GetWorldTime.cpp, строка 7 · function

```
FRigVMFunction_GetWorldTime_Execute()
```

AST · строки 7–18

```
9 Объявляет — FDateTime Now = FDateTime::Now();
10 Записывает в Year значение (float)Now.GetYear()
11 Записывает в Month значение (float)Now.GetMonth()
12 Записывает в Day значение (float)Now.GetDay()
13 Записывает в WeekDay значение (float)Now.GetDayOfWeek()
14 Записывает в Hours значение (float)Now.GetHour()
15 Записывает в Minutes значение (float)Now.GetMinute()
16 Записывает в Seconds значение float(Now.GetSecond()) + float(Now.GetMillisecond()) * 0.001f
17 Записывает в OverallSeconds значение (float)FPlatformTime::Seconds()
```

<a id="sym-728436"></a>

## FRigVMFunction_FramesToSeconds_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Animation/RigVMFunction_TimeConversion.cpp, строка 7 · function

```
FRigVMFunction_FramesToSeconds_Execute()
```

AST · строки 7–17

```
9 Если (ExecuteContext.GetFramesPerSecond() > UE_SMALL_NUMBER)
11   Записывает в Seconds значение Frames / ExecuteContext.GetFramesPerSecond<float>()
13 Иначе
15   Записывает в Seconds значение 0.f
```

<a id="sym-728437"></a>

## FRigVMFunction_SecondsToFrames_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Animation/RigVMFunction_TimeConversion.cpp, строка 19 · function

```
FRigVMFunction_SecondsToFrames_Execute()
```

AST · строки 19–29

```
21 Если (ExecuteContext.GetFramesPerSecond() > UE_SMALL_NUMBER)
23   Записывает в Frames значение Seconds * ExecuteContext.GetFramesPerSecond<float>()
25 Иначе
27   Записывает в Frames значение 0.f
```

<a id="sym-728438"></a>

## FRigVMFunction_DebugLineNoSpace_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_DebugLine.cpp, строка 7 · function

```
FRigVMFunction_DebugLineNoSpace_Execute()
```

AST · строки 7–15

```
9 Если (ExecuteContext.GetDrawInterface() == nullptr || !bEnabled)
11   Завершает вызов без значения
14 Вызывает ExecuteContext.GetDrawInterface()->DrawLine(WorldOffset, A, B, Color, Thickness, DebugDrawSettings.DepthPriority, DebugDrawSettings.Lifetime)
```

<a id="sym-728439"></a>

## FRigVMFunction_DebugLineStripNoSpace_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_DebugLineStrip.cpp, строка 7 · function

```
FRigVMFunction_DebugLineStripNoSpace_Execute()
```

AST · строки 7–15

```
9 Если (ExecuteContext.GetDrawInterface() == nullptr || !bEnabled)
11   Завершает вызов без значения
14 Вызывает ExecuteContext.GetDrawInterface()->DrawLineStrip(WorldOffset, TArrayView<const FVector>(Points.GetData(), Points.Num()), Color, Thickness, DebugDrawSettings.DepthPriority, DebugDrawSettings.Lifetime)
```

<a id="sym-728440"></a>

## FRigVMFunction_DebugPoint_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_DebugPoint.cpp, строка 8 · function

```
FRigVMFunction_DebugPoint_Execute()
```

AST · строки 8–31

```
10 Если (ExecuteContext.GetDrawInterface() == nullptr || !bEnabled)
12   Завершает вызов без значения
15 Объявляет — static const FVector Center = FVector::ZeroVector;
16 Объявляет — const FVector DrawVector = Vector;
18 Выбор ветви — switch (Mode)
20   Ветка ERigUnitDebugPointMode::Point
22     Вызывает ExecuteContext.GetDrawInterface()->DrawPoint(WorldOffset, DrawVector, Scale, Color, DebugDrawSettings.DepthPriority, DebugDrawSettings.Lifetime)
23     Выходит из ближайшего цикла или switch — break;
25   Ветка ERigUnitDebugPointMode::Vector
27     Вызывает ExecuteContext.GetDrawInterface()->DrawLine(WorldOffset, Center, DrawVector, Color, Thickness, DebugDrawSettings.DepthPriority, DebugDrawSettings.Lifetime)
28     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-728441"></a>

## FRigVMFunction_DebugPoint::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_DebugPoint.cpp, строка 33 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_DebugPoint::GetUpgradeInfo() const
```

AST · строки 33–47

```
35 Объявляет — FRigVMFunction_VisualDebugVector NewNode;
36 Записывает в NewNode.Value значение Vector
37 Записывает в NewNode.Color значение Color
38 Записывает в NewNode.Thickness значение Thickness
39 Записывает в NewNode.BoneSpace значение Space
40 Записывает в NewNode.Scale значение Scale
41 Записывает в NewNode.bEnabled значение bEnabled
43 Объявляет — FRigVMStructUpgradeInfo Info(*this, NewNode);
44 Вызывает Info.AddRemappedPin(TEXT("Vector"), TEXT("Value"))
45 Вызывает Info.AddRemappedPin(TEXT("Space"), TEXT("BoneSpace"))
46 Возвращает Info
```

<a id="sym-728442"></a>

## FRigVMFunction_DebugPointMutable_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_DebugPoint.cpp, строка 49 · function

```
FRigVMFunction_DebugPointMutable_Execute()
```

AST · строки 49–72

```
51 Если (ExecuteContext.GetDrawInterface() == nullptr || !bEnabled)
53   Завершает вызов без значения
56 Объявляет — static const FVector Center = FVector::ZeroVector;
57 Объявляет — const FVector DrawVector = Vector;
59 Выбор ветви — switch (Mode)
61   Ветка ERigUnitDebugPointMode::Point
63     Вызывает ExecuteContext.GetDrawInterface()->DrawPoint(WorldOffset, DrawVector, Scale, Color, DebugDrawSettings.DepthPriority, DebugDrawSettings.Lifetime)
64     Выходит из ближайшего цикла или switch — break;
66   Ветка ERigUnitDebugPointMode::Vector
68     Вызывает ExecuteContext.GetDrawInterface()->DrawLine(WorldOffset, Center, DrawVector, Color, Thickness, DebugDrawSettings.DepthPriority, DebugDrawSettings.Lifetime)
69     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-728443"></a>

## FRigVMFunction_DebugPointMutable::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_DebugPoint.cpp, строка 74 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_DebugPointMutable::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–78

```
77 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-728444"></a>

## FRigVMFunction_DebugRectangle_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_DebugPrimitives.cpp, строка 7 · function

```
FRigVMFunction_DebugRectangle_Execute()
```

Передаёт управление FRigVMFunction_DebugRectangleNoSpace::StaticExecute с аргументами  ExecuteContext, Transform, Color, Scale, Thickness, WorldOffset, bEnabled, DebugDrawSettings. Сам вызов записан как отдельная инструкция.

AST · строки 7–18

```
9 Вызывает FRigVMFunction_DebugRectangleNoSpace::StaticExecute( ExecuteContext, Transform, Color, Scale, Thickness, WorldOffset, bEnabled, DebugDrawSettings)
```

<a id="sym-728445"></a>

## FRigVMFunction_DebugRectangle::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_DebugPrimitives.cpp, строка 20 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_DebugRectangle::GetUpgradeInfo() const
```

AST · строки 20–32

```
22 Объявляет — FRigVMFunction_DebugRectangleNoSpace NewNode;
23 Записывает в NewNode.Transform значение Transform
24 Записывает в NewNode.Color значение Color
25 Записывает в NewNode.Scale значение Scale
26 Записывает в NewNode.Thickness значение Thickness
27 Записывает в NewNode.WorldOffset значение WorldOffset
28 Записывает в NewNode.bEnabled значение bEnabled
30 Объявляет — FRigVMStructUpgradeInfo Info(*this, NewNode);
31 Возвращает Info
```

<a id="sym-728446"></a>

## FRigVMFunction_DebugRectangleNoSpace_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_DebugPrimitives.cpp, строка 34 · function

```
FRigVMFunction_DebugRectangleNoSpace_Execute()
```

AST · строки 34–42

```
36 Если (ExecuteContext.GetDrawInterface() == nullptr || !bEnabled)
38   Завершает вызов без значения
41 Вызывает ExecuteContext.GetDrawInterface()->DrawRectangle(WorldOffset, Transform, Scale, Color, Thickness, DebugDrawSettings.DepthPriority, DebugDrawSettings.Lifetime)
```

<a id="sym-728447"></a>

## FRigVMFunction_DebugArc_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_DebugPrimitives.cpp, строка 44 · function

```
FRigVMFunction_DebugArc_Execute()
```

Передаёт управление FRigVMFunction_DebugArcNoSpace::StaticExecute с аргументами  ExecuteContext, Transform, Color, Radius, MinimumDegrees, MaximumDegrees, Thickness, Detail, WorldOffset, bEnabled, DebugDrawSettings. Сам вызов записан как отдельная инструкция.

AST · строки 44–58

```
46 Вызывает FRigVMFunction_DebugArcNoSpace::StaticExecute( ExecuteContext, Transform, Color, Radius, MinimumDegrees, MaximumDegrees, Thickness, Detail, WorldOffset, bEnabled, DebugDrawSettings)
```

<a id="sym-728448"></a>

## FRigVMFunction_DebugArc::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_DebugPrimitives.cpp, строка 60 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_DebugArc::GetUpgradeInfo() const
```

AST · строки 60–75

```
62 Объявляет — FRigVMFunction_DebugArcNoSpace NewNode;
63 Записывает в NewNode.Transform значение Transform
64 Записывает в NewNode.Color значение Color
65 Записывает в NewNode.Radius значение Radius
66 Записывает в NewNode.MinimumDegrees значение MinimumDegrees
67 Записывает в NewNode.MaximumDegrees значение MaximumDegrees
68 Записывает в NewNode.Thickness значение Thickness
69 Записывает в NewNode.Detail значение Detail
70 Записывает в NewNode.WorldOffset значение WorldOffset
71 Записывает в NewNode.bEnabled значение bEnabled
73 Объявляет — FRigVMStructUpgradeInfo Info(*this, NewNode);
74 Возвращает Info
```

<a id="sym-728449"></a>

## FRigVMFunction_DebugArcNoSpace_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_DebugPrimitives.cpp, строка 77 · function

```
FRigVMFunction_DebugArcNoSpace_Execute()
```

AST · строки 77–85

```
79 Если (ExecuteContext.GetDrawInterface() == nullptr || !bEnabled)
81   Завершает вызов без значения
84 Вызывает ExecuteContext.GetDrawInterface()->DrawArc(WorldOffset, Transform, Radius, FMath::DegreesToRadians(MinimumDegrees), FMath::DegreesToRadians(MaximumDegrees), Color, Thickness, Detail, DebugDrawSettings.DepthPriority, DebugDrawSettings.Lifetime)
```

<a id="sym-728450"></a>

## FRigVMFunction_DebugBoxNoSpace_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_DebugPrimitives.cpp, строка 87 · function

```
FRigVMFunction_DebugBoxNoSpace_Execute()
```

AST · строки 87–98

```
89 Если (ExecuteContext.GetDrawInterface() == nullptr || !bEnabled || !Box.IsValid)
91   Завершает вызов без значения
94 Объявляет — FTransform Transform = FTransform::Identity;
95 Вызывает Transform.SetTranslation(Box.GetCenter())
96 Вызывает Transform.SetScale3D(Box.GetSize())
97 Вызывает ExecuteContext.GetDrawInterface()->DrawBox(WorldOffset, Transform, Color, Thickness, DebugDrawSettings.DepthPriority, DebugDrawSettings.Lifetime)
```

<a id="sym-728451"></a>

## FRigVMFunction_DebugTransformMutableNoSpace_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_DebugTransform.cpp, строка 8 · function

```
FRigVMFunction_DebugTransformMutableNoSpace_Execute()
```

AST · строки 8–36

```
10 Если (ExecuteContext.GetDrawInterface() == nullptr || !bEnabled)
12   Завершает вызов без значения
15 Объявляет — FTransform DrawTransform = Transform;
17 Выбор ветви — switch (Mode)
19   Ветка ERigUnitDebugTransformMode::Axes
21     Вызывает ExecuteContext.GetDrawInterface()->DrawAxes(WorldOffset, DrawTransform, Scale, Thickness, DebugDrawSettings.DepthPriority, DebugDrawSettings.Lifetime)
22     Выходит из ближайшего цикла или switch — break;
24   Ветка ERigUnitDebugTransformMode::Point
26     Вызывает ExecuteContext.GetDrawInterface()->DrawPoint(WorldOffset, DrawTransform.GetLocation(), Scale, Color, DebugDrawSettings.DepthPriority, DebugDrawSettings.Lifetime)
27     Выходит из ближайшего цикла или switch — break;
29   Ветка ERigUnitDebugTransformMode::Box
31     Вызывает DrawTransform.SetScale3D(DrawTransform.GetScale3D() * Scale)
32     Вызывает ExecuteContext.GetDrawInterface()->DrawBox(WorldOffset, DrawTransform, Color, Thickness, DebugDrawSettings.DepthPriority, DebugDrawSettings.Lifetime)
33     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-728452"></a>

## FRigVMFunction_DebugTransformArrayMutableNoSpace_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_DebugTransform.cpp, строка 38 · function

```
FRigVMFunction_DebugTransformArrayMutableNoSpace_Execute()
```

AST · строки 38–77

```
40 Если (ExecuteContext.GetDrawInterface() == nullptr || !bEnabled || Transforms.Num() == 0)
42   Завершает вызов без значения
45 Перебор — for(const FTransform& Transform : Transforms)
47   Вызывает FRigVMFunction_DebugTransformMutableNoSpace::StaticExecute( ExecuteContext, Transform, Mode, Color, Thickness, Scale, WorldOffset, bEnabled, DebugDrawSettings)
59 Если (ParentIndices.Num() == Transforms.Num())
61   Цикл — for(int32 Index = 0; Index < ParentIndices.Num(); Index++)
63     Если (Transforms.IsValidIndex(ParentIndices[Index]))
65       Вызывает ExecuteContext.GetDrawInterface()->DrawLine( WorldOffset, Transforms[Index].GetTranslation(), Transforms[ParentIndices[Index]].GetTranslation(), Color, Thickness, DebugDrawSettings.DepthPriority, DebugDrawSettings.Lifetime )
```

<a id="sym-728453"></a>

## FRigVMFunction_VisualDebugVector_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_VisualDebug.cpp, строка 7 · function

```
FRigVMFunction_VisualDebugVector_Execute()
```

Передаёт управление FRigVMFunction_VisualDebugVectorNoSpace::StaticExecute с аргументами ExecuteContext, Value, bEnabled, Mode, Color, Thickness, Scale, DebugDrawSettings. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает FRigVMFunction_VisualDebugVectorNoSpace::StaticExecute(ExecuteContext, Value, bEnabled, Mode, Color, Thickness, Scale, DebugDrawSettings)
```

<a id="sym-728454"></a>

## FRigVMFunction_VisualDebugVector::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_VisualDebug.cpp, строка 12 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_VisualDebugVector::GetUpgradeInfo() const
```

AST · строки 12–24

```
14 Объявляет — FRigVMFunction_VisualDebugVectorNoSpace NewNode;
15 Записывает в NewNode.Value значение Value
16 Записывает в NewNode.Color значение Color
17 Записывает в NewNode.Thickness значение Thickness
18 Записывает в NewNode.Scale значение Scale
19 Записывает в NewNode.bEnabled значение bEnabled
21 Объявляет — FRigVMStructUpgradeInfo Info(*this, NewNode);
22 Вызывает Info.AddRemappedPin(TEXT("BoneSpace"), TEXT("Space.Name"))
23 Возвращает Info
```

<a id="sym-728455"></a>

## FRigVMFunction_VisualDebugVectorNoSpace_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_VisualDebug.cpp, строка 26 · function

```
FRigVMFunction_VisualDebugVectorNoSpace_Execute()
```

AST · строки 26–52

```
28 Если (ExecuteContext.GetDrawInterface() == nullptr || !bEnabled)
30   Завершает вызов без значения
33 Объявляет — static const FTransform WorldOffset = FTransform::Identity;
35 Выбор ветви — switch(Mode)
37   Ветка ERigUnitVisualDebugPointMode::Point
39     Вызывает ExecuteContext.GetDrawInterface()->DrawPoint(WorldOffset, Value, Thickness, Color, DebugDrawSettings.DepthPriority, DebugDrawSettings.Lifetime)
40     Выходит из ближайшего цикла или switch — break;
42   Ветка ERigUnitVisualDebugPointMode::Vector
44     Вызывает ExecuteContext.GetDrawInterface()->DrawLine(WorldOffset, FVector::ZeroVector, Value * Scale, Color, Thickness, DebugDrawSettings.DepthPriority, DebugDrawSettings.Lifetime)
45     Выходит из ближайшего цикла или switch — break;
47   Ветка default
49     Вызывает checkNoEntry()
```

<a id="sym-728456"></a>

## FRigVMFunction_VisualDebugQuat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_VisualDebug.cpp, строка 54 · function

```
FRigVMFunction_VisualDebugQuat_Execute()
```

Передаёт управление FRigVMFunction_VisualDebugQuatNoSpace::StaticExecute с аргументами ExecuteContext, Value, bEnabled, Thickness, Scale, DebugDrawSettings. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает FRigVMFunction_VisualDebugQuatNoSpace::StaticExecute(ExecuteContext, Value, bEnabled, Thickness, Scale, DebugDrawSettings)
```

<a id="sym-728457"></a>

## FRigVMFunction_VisualDebugQuat::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_VisualDebug.cpp, строка 59 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_VisualDebugQuat::GetUpgradeInfo() const
```

AST · строки 59–70

```
61 Объявляет — FRigVMFunction_VisualDebugQuatNoSpace NewNode;
62 Записывает в NewNode.Value значение Value
63 Записывает в NewNode.Thickness значение Thickness
64 Записывает в NewNode.Scale значение Scale
65 Записывает в NewNode.bEnabled значение bEnabled
67 Объявляет — FRigVMStructUpgradeInfo Info(*this, NewNode);
68 Вызывает Info.AddRemappedPin(TEXT("BoneSpace"), TEXT("Space.Name"))
69 Возвращает Info
```

<a id="sym-728458"></a>

## FRigVMFunction_VisualDebugQuatNoSpace_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_VisualDebug.cpp, строка 72 · function

```
FRigVMFunction_VisualDebugQuatNoSpace_Execute()
```

AST · строки 72–78

```
74 Объявляет — FTransform Transform = FTransform::Identity;
75 Вызывает Transform.SetRotation(Value)
77 Вызывает FRigVMFunction_VisualDebugTransformNoSpace::StaticExecute(ExecuteContext, Transform, bEnabled, Thickness, Scale, DebugDrawSettings)
```

<a id="sym-728459"></a>

## FRigVMFunction_VisualDebugTransform_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_VisualDebug.cpp, строка 80 · function

```
FRigVMFunction_VisualDebugTransform_Execute()
```

Передаёт управление FRigVMFunction_VisualDebugTransformNoSpace::StaticExecute с аргументами ExecuteContext, Value, bEnabled, Thickness, Scale, DebugDrawSettings. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает FRigVMFunction_VisualDebugTransformNoSpace::StaticExecute(ExecuteContext, Value, bEnabled, Thickness, Scale, DebugDrawSettings)
```

<a id="sym-728460"></a>

## FRigVMFunction_VisualDebugTransform::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_VisualDebug.cpp, строка 85 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_VisualDebugTransform::GetUpgradeInfo() const
```

AST · строки 85–96

```
87 Объявляет — FRigVMFunction_VisualDebugTransformNoSpace NewNode;
88 Записывает в NewNode.Value значение Value
89 Записывает в NewNode.Thickness значение Thickness
90 Записывает в NewNode.Scale значение Scale
91 Записывает в NewNode.bEnabled значение bEnabled
93 Объявляет — FRigVMStructUpgradeInfo Info(*this, NewNode);
94 Вызывает Info.AddRemappedPin(TEXT("BoneSpace"), TEXT("Space.Name"))
95 Возвращает Info
```

<a id="sym-728461"></a>

## FRigVMFunction_VisualDebugTransformNoSpace_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_VisualDebug.cpp, строка 98 · function

```
FRigVMFunction_VisualDebugTransformNoSpace_Execute()
```

AST · строки 98–108

```
100 Если (ExecuteContext.GetDrawInterface() == nullptr || !bEnabled)
102   Завершает вызов без значения
105 Объявляет — static const FTransform WorldOffset = FTransform::Identity;
107 Вызывает ExecuteContext.GetDrawInterface()->DrawAxes(WorldOffset, Value, Scale, Thickness, DebugDrawSettings.DepthPriority, DebugDrawSettings.Lifetime)
```

<a id="sym-728462"></a>

## FRigVMFunction_VisualLogText_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_VisualLog.cpp, строка 13 · function

```
FRigVMFunction_VisualLogText_Execute()
```

AST · строки 13–18

```
15 Ветка препроцессора — #if ENABLE_VISUAL_LOG
16   Вызывает FVisualLogger::CategorizedLogf(ExecuteContext.GetOwningObject(), Category, UE::RigVM::Private::DefaultVerbosity, TEXT("%s"), *Text)
```

<a id="sym-728463"></a>

## FRigVMFunction_VisualLogLocation_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_VisualLog.cpp, строка 20 · function

```
FRigVMFunction_VisualLogLocation_Execute()
```

AST · строки 20–25

```
22 Ветка препроцессора — #if ENABLE_VISUAL_LOG
23   Вызывает FVisualLogger::LocationLogf(ExecuteContext.GetOwningObject(), Category, UE::RigVM::Private::DefaultVerbosity, Location, static_cast<uint16>(Radius), ObjectColor.ToFColor(true), TEXT("%s"), *Text)
```

<a id="sym-728464"></a>

## FRigVMFunction_VisualLogSphere_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_VisualLog.cpp, строка 27 · function

```
FRigVMFunction_VisualLogSphere_Execute()
```

AST · строки 27–32

```
29 Ветка препроцессора — #if ENABLE_VISUAL_LOG
30   Вызывает FVisualLogger::SphereLogf(ExecuteContext.GetOwningObject(), Category, UE::RigVM::Private::DefaultVerbosity, Center, Radius, ObjectColor.ToFColor(true), bWireframe, TEXT("%s"), *Text)
```

<a id="sym-728465"></a>

## FRigVMFunction_VisualLogCone_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_VisualLog.cpp, строка 34 · function

```
FRigVMFunction_VisualLogCone_Execute()
```

AST · строки 34–39

```
36 Ветка препроцессора — #if ENABLE_VISUAL_LOG
37   Вызывает FVisualLogger::ConeLogf(ExecuteContext.GetOwningObject(), Category, UE::RigVM::Private::DefaultVerbosity, Origin, Direction, Length, Angle, ObjectColor.ToFColor(true), bWireframe, TEXT("%s"), *Text)
```

<a id="sym-728466"></a>

## FRigVMFunction_VisualLogCylinder_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_VisualLog.cpp, строка 41 · function

```
FRigVMFunction_VisualLogCylinder_Execute()
```

AST · строки 41–46

```
43 Ветка препроцессора — #if ENABLE_VISUAL_LOG
44   Вызывает FVisualLogger::CylinderLogf(ExecuteContext.GetOwningObject(), Category, UE::RigVM::Private::DefaultVerbosity, Start, End, Radius, ObjectColor.ToFColor(true), bWireframe, TEXT("%s"), *Text)
```

<a id="sym-728467"></a>

## FRigVMFunction_VisualLogCapsule_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_VisualLog.cpp, строка 48 · function

```
FRigVMFunction_VisualLogCapsule_Execute()
```

AST · строки 48–53

```
50 Ветка препроцессора — #if ENABLE_VISUAL_LOG
51   Вызывает FVisualLogger::CapsuleLogf(ExecuteContext.GetOwningObject(), Category, UE::RigVM::Private::DefaultVerbosity, Base, HalfHeight, Radius, Rotation, ObjectColor.ToFColor(true), bWireframe, TEXT("%s"), *Text)
```

<a id="sym-728468"></a>

## FRigVMFunction_VisualLogBox_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_VisualLog.cpp, строка 55 · function

```
FRigVMFunction_VisualLogBox_Execute()
```

AST · строки 55–60

```
57 Ветка препроцессора — #if ENABLE_VISUAL_LOG
58   Вызывает FVisualLogger::BoxLogf(ExecuteContext.GetOwningObject(), Category, UE::RigVM::Private::DefaultVerbosity, Box, FMatrix::Identity, ObjectColor.ToFColor(true), bWireframe, TEXT("%s"), *Text)
```

<a id="sym-728469"></a>

## FRigVMFunction_VisualLogOrientedBox_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_VisualLog.cpp, строка 62 · function

```
FRigVMFunction_VisualLogOrientedBox_Execute()
```

AST · строки 62–67

```
64 Ветка препроцессора — #if ENABLE_VISUAL_LOG
65   Вызывает FVisualLogger::BoxLogf(ExecuteContext.GetOwningObject(), Category, UE::RigVM::Private::DefaultVerbosity, Box, Transform.ToMatrixWithScale(), ObjectColor.ToFColor(true), bWireframe, TEXT("%s"), *Text)
```

<a id="sym-728470"></a>

## FRigVMFunction_VisualLogArrow_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_VisualLog.cpp, строка 69 · function

```
FRigVMFunction_VisualLogArrow_Execute()
```

AST · строки 69–74

```
71 Ветка препроцессора — #if ENABLE_VISUAL_LOG
72   Вызывает FVisualLogger::ArrowLineLogf(ExecuteContext.GetOwningObject(), Category, UE::RigVM::Private::DefaultVerbosity, SegmentStart, SegmentEnd, ObjectColor.ToFColor(true), static_cast<uint16>(ArrowHeadSize), TEXT("%s"), *Text)
```

<a id="sym-728471"></a>

## FRigVMFunction_VisualLogCircle_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_VisualLog.cpp, строка 76 · function

```
FRigVMFunction_VisualLogCircle_Execute()
```

AST · строки 76–81

```
78 Ветка препроцессора — #if ENABLE_VISUAL_LOG
79   Вызывает FVisualLogger::DiscLogf(ExecuteContext.GetOwningObject(), Category, UE::RigVM::Private::DefaultVerbosity, Center, UpAxis, Radius, ObjectColor.ToFColor(true), static_cast<uint16>(Thickness), bWireframe, TEXT("%s"), *Text)
```

<a id="sym-728472"></a>

## FRigVMFunction_VisualLogSegment_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Debug/RigVMFunction_VisualLog.cpp, строка 83 · function

```
FRigVMFunction_VisualLogSegment_Execute()
```

AST · строки 83–88

```
85 Ветка препроцессора — #if ENABLE_VISUAL_LOG
86   Вызывает FVisualLogger::SegmentLogf(ExecuteContext.GetOwningObject(), Category, UE::RigVM::Private::DefaultVerbosity, SegmentStart, SegmentEnd, ObjectColor.ToFColor(true), static_cast<uint16>(Thickness), TEXT("%s"), *Text)
```

<a id="sym-728473"></a>

## FRigVMFunction_BreakFromLoop_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Execution/RigVMFunction_BreakLoop.cpp, строка 13 · function

```
FRigVMFunction_BreakFromLoop_Execute()
```

Выполняет присваивание BlockToRun из ControlFlowCompletedName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–18

```
17 Записывает в BlockToRun значение ControlFlowCompletedName
```

<a id="sym-728474"></a>

## FRigVMFunction_IsHostBeingDebugged_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Execution/RigVMFunction_Context.cpp, строка 7 · function

```
FRigVMFunction_IsHostBeingDebugged_Execute()
```

AST · строки 7–14

```
9 Ветка препроцессора — #if WITH_EDITOR
10   Записывает в Result значение ExecuteContext.IsHostBeingDebugged()
11   Ветка препроцессора — #else
12     Записывает в Result значение false
```

<a id="sym-728475"></a>

## FRigVMFunction_ContinueLoop_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Execution/RigVMFunction_ContinueLoop.cpp, строка 12 · function

```
FRigVMFunction_ContinueLoop_Execute()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-728476"></a>

## FRigVMFunction_ForLoopCount_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Execution/RigVMFunction_ForLoop.cpp, строка 7 · function

```
FRigVMFunction_ForLoopCount_Execute()
```

AST · строки 7–25

```
9 Если (BlockToRun.IsNone())
11   Записывает в Index значение 0
12   Записывает в BlockToRun значение ExecutePinName
14 Иначе
14   Если (BlockToRun == ExecutePinName)
16     Операция — Index++
19 Если (Index == Count)
21   Записывает в BlockToRun значение ControlFlowCompletedName
24 Записывает в Ratio значение GetRatioFromIndex(Index, Count)
```

<a id="sym-728477"></a>

## FRigVMFunction_Sequence_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Execution/RigVMFunction_Sequence.cpp, строка 7 · function

```
FRigVMFunction_Sequence_Execute()
```

AST · строки 7–11

```
8 Пустое тело функции.
```

<a id="sym-728478"></a>

## FRigVMFunction_UserDefinedEvent::GetUnitLabel

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Execution/RigVMFunction_UserDefinedEvent.cpp, строка 8 · function

```
FString FRigVMFunction_UserDefinedEvent::GetUnitLabel() const
```

AST · строки 8–16

```
10 Если (EventName.IsNone())
12   Объявляет — static const FString InvalidEvent = TEXT("Invalid Event");
13   Возвращает InvalidEvent
15 Возвращает *EventName.ToString()
```

<a id="sym-728479"></a>

## FRigVMFunction_UserDefinedEvent_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Execution/RigVMFunction_UserDefinedEvent.cpp, строка 18 · function

```
FRigVMFunction_UserDefinedEvent_Execute()
```

AST · строки 18–28

```
20 Если (EventName.IsNone())
22   Вызывает ExecuteContext.SetEventName(EventName)
24 Если (EventName.IsNone())
26   Вызывает UE_RIGVMSTRUCT_REPORT_ERROR(TEXT("Unable to run event - EventName is None."))
```

<a id="sym-728480"></a>

## FRigVMFunction_MathBoolMake_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBool.cpp, строка 9 · function

```
FRigVMFunction_MathBoolMake_Execute()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-728481"></a>

## FRigVMFunction_MathBoolMake::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBool.cpp, строка 13 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathBoolMake::GetUpgradeInfo() const
```

AST · строки 13–16

```
15 Возвращает FRigVMStructUpgradeInfo::MakeFromStructToFactory(StaticStruct(), FRigVMDispatch_Constant::StaticStruct())
```

<a id="sym-728482"></a>

## FRigVMFunction_MathBoolConstTrue_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBool.cpp, строка 18 · function

```
FRigVMFunction_MathBoolConstTrue_Execute()
```

AST · строки 18–21

```
19 Пустое тело функции.
```

<a id="sym-728483"></a>

## FRigVMFunction_MathBoolConstFalse_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBool.cpp, строка 23 · function

```
FRigVMFunction_MathBoolConstFalse_Execute()
```

AST · строки 23–26

```
24 Пустое тело функции.
```

<a id="sym-728484"></a>

## FRigVMFunction_MathBoolNot_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBool.cpp, строка 28 · function

```
FRigVMFunction_MathBoolNot_Execute()
```

AST · строки 28–31

```
30 Записывает в Result значение !Value
```

<a id="sym-728485"></a>

## FRigVMFunction_MathBoolAnd_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBool.cpp, строка 33 · function

```
FRigVMFunction_MathBoolAnd_Execute()
```

AST · строки 33–36

```
35 Записывает в Result значение A && B
```

<a id="sym-728486"></a>

## FRigVMFunction_MathBoolNand_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBool.cpp, строка 38 · function

```
FRigVMFunction_MathBoolNand_Execute()
```

AST · строки 38–41

```
40 Записывает в Result значение (!A) && (!B)
```

<a id="sym-728487"></a>

## FRigVMFunction_MathBoolNand2_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBool.cpp, строка 43 · function

```
FRigVMFunction_MathBoolNand2_Execute()
```

AST · строки 43–46

```
45 Записывает в Result значение !(A && B)
```

<a id="sym-728488"></a>

## FRigVMFunction_MathBoolNand::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBool.cpp, строка 48 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathBoolNand::GetUpgradeInfo() const
```

AST · строки 48–55

```
50 Объявляет — FRigVMFunction_MathBoolNand2 NewNode;
51 Записывает в NewNode.A значение A
52 Записывает в NewNode.B значение B
54 Возвращает FRigVMStructUpgradeInfo(*this, NewNode)
```

<a id="sym-728489"></a>

## FRigVMFunction_MathBoolOr_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBool.cpp, строка 57 · function

```
FRigVMFunction_MathBoolOr_Execute()
```

AST · строки 57–60

```
59 Записывает в Result значение A || B
```

<a id="sym-728490"></a>

## FRigVMFunction_MathBoolEquals_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBool.cpp, строка 62 · function

```
FRigVMFunction_MathBoolEquals_Execute()
```

AST · строки 62–65

```
64 Записывает в Result значение A == B
```

<a id="sym-728491"></a>

## FRigVMFunction_MathBoolEquals::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBool.cpp, строка 67 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathBoolEquals::GetUpgradeInfo() const
```

AST · строки 67–70

```
69 Возвращает FRigVMStructUpgradeInfo::MakeFromStructToFactory(StaticStruct(), FRigVMDispatch_CoreEquals::StaticStruct())
```

<a id="sym-728492"></a>

## FRigVMFunction_MathBoolNotEquals_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBool.cpp, строка 72 · function

```
FRigVMFunction_MathBoolNotEquals_Execute()
```

AST · строки 72–75

```
74 Записывает в Result значение A != B
```

<a id="sym-728493"></a>

## FRigVMFunction_MathBoolNotEquals::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBool.cpp, строка 77 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathBoolNotEquals::GetUpgradeInfo() const
```

AST · строки 77–80

```
79 Возвращает FRigVMStructUpgradeInfo::MakeFromStructToFactory(StaticStruct(), FRigVMDispatch_CoreNotEquals::StaticStruct())
```

<a id="sym-728494"></a>

## FRigVMFunction_MathBoolToggled_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBool.cpp, строка 82 · function

```
FRigVMFunction_MathBoolToggled_Execute()
```

AST · строки 82–96

```
84 Если (!Initialized)
86   Записывает в Initialized значение true
87   Записывает в Toggled значение false
88   Записывает в LastValue значение Value
90 Иначе
92   Записывает в Toggled значение LastValue != Value
95 Записывает в LastValue значение Value
```

<a id="sym-728495"></a>

## FRigVMFunction_MathBoolFlipFlop_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBool.cpp, строка 98 · function

```
FRigVMFunction_MathBoolFlipFlop_Execute()
```

AST · строки 98–108

```
100 Записывает в TimeLeft значение TimeLeft - ExecuteContext.GetDeltaTime<float>()
101 Если (TimeLeft <= 0.f)
103   Записывает в LastValue значение !LastValue
104   Записывает в TimeLeft значение Duration
107 Записывает в Result значение LastValue
```

<a id="sym-728496"></a>

## FRigVMFunction_MathBoolOnce_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBool.cpp, строка 110 · function

```
FRigVMFunction_MathBoolOnce_Execute()
```

AST · строки 110–124

```
112 Если (!Result && LastValue)
114   Записывает в TimeLeft значение Duration
117 Записывает в Result значение LastValue
119 Обновляет TimeLeft операцией -= с ExecuteContext.GetDeltaTime<float>()
120 Если (TimeLeft <= 0.f)
122   Записывает в LastValue значение false
```

<a id="sym-728497"></a>

## FRigVMFunction_MathBoolToFloat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBool.cpp, строка 126 · function

```
FRigVMFunction_MathBoolToFloat_Execute()
```

AST · строки 126–129

```
128 Записывает в Result значение Value ? 1.f : 0.f
```

<a id="sym-728498"></a>

## FRigVMFunction_MathBoolToInteger_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBool.cpp, строка 131 · function

```
FRigVMFunction_MathBoolToInteger_Execute()
```

AST · строки 131–134

```
133 Записывает в Result значение Value ? 1 : 0
```

<a id="sym-728499"></a>

## FRigVMFunction_MathBoolAny_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBool.cpp, строка 136 · function

```
FRigVMFunction_MathBoolAny_Execute()
```

AST · строки 136–148

```
138 Записывает в Result значение false
139 Перебор — for (const bool& Item : Array)
141   Если (Item)
143     Записывает в Result значение true
144     Выходит из ближайшего цикла или switch — break;
147 Записывает в IsEmpty значение Array.IsEmpty()
```

<a id="sym-728500"></a>

## FRigVMFunction_MathBoolAll_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBool.cpp, строка 150 · function

```
FRigVMFunction_MathBoolAll_Execute()
```

AST · строки 150–158

```
152 Записывает в Result значение true
153 Перебор — for (const bool& Item : Array)
155   Обновляет Result операцией &= с Item
157 Записывает в IsEmpty значение Array.IsEmpty()
```

<a id="sym-728501"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBoolTests.cpp, строка 7 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathBoolNot)
```

AST · строки 7–16

```
9 Записывает в Unit.Value значение true
10 Вызывает Execute()
11 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
12 Записывает в Unit.Value значение false
13 Вызывает Execute()
14 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
15 Возвращает true
```

<a id="sym-728502"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBoolTests.cpp, строка 18 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathBoolAnd)
```

AST · строки 18–37

```
20 Записывает в Unit.A значение false
21 Записывает в Unit.B значение false
22 Вызывает Execute()
23 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
24 Записывает в Unit.A значение false
25 Записывает в Unit.B значение true
26 Вызывает Execute()
27 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
28 Записывает в Unit.A значение true
29 Записывает в Unit.B значение false
30 Вызывает Execute()
31 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
32 Записывает в Unit.A значение true
33 Записывает в Unit.B значение true
34 Вызывает Execute()
35 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
36 Возвращает true
```

<a id="sym-728503"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBoolTests.cpp, строка 39 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathBoolNand)
```

AST · строки 39–58

```
41 Записывает в Unit.A значение false
42 Записывает в Unit.B значение false
43 Вызывает Execute()
44 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
45 Записывает в Unit.A значение false
46 Записывает в Unit.B значение true
47 Вызывает Execute()
48 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
49 Записывает в Unit.A значение true
50 Записывает в Unit.B значение false
51 Вызывает Execute()
52 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
53 Записывает в Unit.A значение true
54 Записывает в Unit.B значение true
55 Вызывает Execute()
56 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
57 Возвращает true
```

<a id="sym-728504"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBoolTests.cpp, строка 60 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathBoolOr)
```

AST · строки 60–80

```
62 Записывает в Unit.A значение false
63 Записывает в Unit.B значение false
64 Вызывает Execute()
65 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
66 Записывает в Unit.A значение false
67 Записывает в Unit.B значение true
68 Вызывает Execute()
69 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
70 Записывает в Unit.A значение true
71 Записывает в Unit.B значение false
72 Вызывает Execute()
73 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
74 Записывает в Unit.A значение true
75 Записывает в Unit.B значение true
76 Вызывает Execute()
77 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
78 Возвращает true
```

<a id="sym-728505"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBoolTests.cpp, строка 82 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathBoolEquals)
```

AST · строки 82–101

```
84 Записывает в Unit.A значение false
85 Записывает в Unit.B значение false
86 Вызывает Execute()
87 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
88 Записывает в Unit.A значение false
89 Записывает в Unit.B значение true
90 Вызывает Execute()
91 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
92 Записывает в Unit.A значение true
93 Записывает в Unit.B значение false
94 Вызывает Execute()
95 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
96 Записывает в Unit.A значение true
97 Записывает в Unit.B значение true
98 Вызывает Execute()
99 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
100 Возвращает true
```

<a id="sym-728506"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBoolTests.cpp, строка 103 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathBoolNotEquals)
```

AST · строки 103–122

```
105 Записывает в Unit.A значение false
106 Записывает в Unit.B значение false
107 Вызывает Execute()
108 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
109 Записывает в Unit.A значение false
110 Записывает в Unit.B значение true
111 Вызывает Execute()
112 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
113 Записывает в Unit.A значение true
114 Записывает в Unit.B значение false
115 Вызывает Execute()
116 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
117 Записывает в Unit.A значение true
118 Записывает в Unit.B значение true
119 Вызывает Execute()
120 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
121 Возвращает true
```

<a id="sym-728507"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBoolTests.cpp, строка 124 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathBoolAny)
```

AST · строки 124–139

```
126 Записывает в Unit.Array значение { true, false, false }
127 Вызывает Execute()
128 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
129 Вызывает AddErrorIfFalse(Unit.IsEmpty == false, TEXT("unexpected result"))
130 Записывает в Unit.Array значение { false, false, false }
131 Вызывает Execute()
132 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
133 Вызывает AddErrorIfFalse(Unit.IsEmpty == false, TEXT("unexpected result"))
134 Записывает в Unit.Array значение {}
135 Вызывает Execute()
136 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
137 Вызывает AddErrorIfFalse(Unit.IsEmpty == true, TEXT("unexpected result"))
138 Возвращает true
```

<a id="sym-728508"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBoolTests.cpp, строка 141 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathBoolAll)
```

AST · строки 141–156

```
143 Записывает в Unit.Array значение { true, false, true }
144 Вызывает Execute()
145 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
146 Вызывает AddErrorIfFalse(Unit.IsEmpty == false, TEXT("unexpected result"))
147 Записывает в Unit.Array значение { true, true, true }
148 Вызывает Execute()
149 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
150 Вызывает AddErrorIfFalse(Unit.IsEmpty == false, TEXT("unexpected result"))
151 Записывает в Unit.Array значение {}
152 Вызывает Execute()
153 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
154 Вызывает AddErrorIfFalse(Unit.IsEmpty == true, TEXT("unexpected result"))
155 Возвращает true
```

<a id="sym-728509"></a>

## FRigVMFunction_MathBoxFromArray_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBox.cpp, строка 8 · function

```
FRigVMFunction_MathBoxFromArray_Execute()
```

AST · строки 8–23

```
10 Записывает в Box значение FBox(EForceInit::ForceInit)
11 Перебор — for(const FVector& Position : Array)
13   Обновляет Box операцией += с Position
15 Если (Array.IsEmpty())
17   Обновляет Box операцией += с FVector::ZeroVector
19 Записывает в Minimum значение Box.Min
20 Записывает в Maximum значение Box.Max
21 Записывает в Center значение Box.GetCenter()
22 Записывает в Size значение Box.GetSize()
```

<a id="sym-728510"></a>

## FRigVMFunction_MathBoxIsValid_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBox.cpp, строка 25 · function

```
FRigVMFunction_MathBoxIsValid_Execute()
```

AST · строки 25–28

```
27 Записывает в Valid значение Box.IsValid > 0
```

<a id="sym-728511"></a>

## FRigVMFunction_MathBoxGetCenter_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBox.cpp, строка 30 · function

```
FRigVMFunction_MathBoxGetCenter_Execute()
```

AST · строки 30–40

```
32 Если (Box.IsValid)
34   Записывает в Center значение Box.GetCenter()
36 Иначе
38   Записывает в Center значение FVector::ZeroVector
```

<a id="sym-728512"></a>

## FRigVMFunction_MathBoxGetSize_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBox.cpp, строка 42 · function

```
FRigVMFunction_MathBoxGetSize_Execute()
```

AST · строки 42–53

```
44 Если (Box.IsValid)
46   Записывает в Size значение Box.GetSize()
47   Записывает в Extent значение Box.GetExtent()
49 Иначе
51   Записывает в Size значение Extent = FVector::ZeroVector
```

<a id="sym-728513"></a>

## FRigVMFunction_MathBoxShift_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBox.cpp, строка 55 · function

```
FRigVMFunction_MathBoxShift_Execute()
```

AST · строки 55–63

```
57 Если (!Box.IsValid)
59   Записывает в Result значение FBox(EForceInit::ForceInit)
60   Завершает вызов без значения
62 Записывает в Result значение Box.ShiftBy(Amount)
```

<a id="sym-728514"></a>

## FRigVMFunction_MathBoxMoveTo_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBox.cpp, строка 65 · function

```
FRigVMFunction_MathBoxMoveTo_Execute()
```

AST · строки 65–73

```
67 Если (!Box.IsValid)
69   Записывает в Result значение FBox(EForceInit::ForceInit)
70   Завершает вызов без значения
72 Записывает в Result значение Box.MoveTo(Center)
```

<a id="sym-728515"></a>

## FRigVMFunction_MathBoxExpand_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBox.cpp, строка 75 · function

```
FRigVMFunction_MathBoxExpand_Execute()
```

AST · строки 75–83

```
77 Если (!Box.IsValid)
79   Записывает в Result значение FBox(EForceInit::ForceInit)
80   Завершает вызов без значения
82 Записывает в Result значение Box.ExpandBy(Amount)
```

<a id="sym-728516"></a>

## FRigVMFunction_MathBoxTransform_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBox.cpp, строка 85 · function

```
FRigVMFunction_MathBoxTransform_Execute()
```

AST · строки 85–93

```
87 Если (!Box.IsValid)
89   Записывает в Result значение FBox(EForceInit::ForceInit)
90   Завершает вызов без значения
92 Записывает в Result значение Box.TransformBy(Transform)
```

<a id="sym-728517"></a>

## FRigVMFunction_MathBoxGetDistance_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBox.cpp, строка 95 · function

```
FRigVMFunction_MathBoxGetDistance_Execute()
```

AST · строки 95–110

```
97 Если (!Box.IsValid)
99   Записывает в Valid значение false
100   Записывает в Distance значение 0.f
101   Завершает вызов без значения
104 Записывает в Distance значение static_cast<float>(Box.ComputeSquaredDistanceToPoint(Position))
105 Если (!Square && Distance >= 0)
107   Записывает в Distance значение FMath::Sqrt(Distance)
109 Записывает в Valid значение true
```

<a id="sym-728518"></a>

## FRigVMFunction_MathBoxIsInside_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBox.cpp, строка 112 · function

```
FRigVMFunction_MathBoxIsInside_Execute()
```

AST · строки 112–120

```
114 Если (!Box.IsValid)
116   Записывает в Result значение false
117   Завершает вызов без значения
119 Записывает в Result значение Box.IsInsideOrOn(Position)
```

<a id="sym-728519"></a>

## FRigVMFunction_MathBoxGetVolume_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathBox.cpp, строка 122 · function

```
FRigVMFunction_MathBoxGetVolume_Execute()
```

AST · строки 122–130

```
124 Если (!Box.IsValid)
126   Записывает в Volume значение 0.f
127   Завершает вызов без значения
129 Записывает в Volume значение static_cast<float>(Box.GetVolume())
```

<a id="sym-728520"></a>

## FRigVMFunction_MathColorMake_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathColor.cpp, строка 8 · function

```
FRigVMFunction_MathColorMake_Execute()
```

AST · строки 8–11

```
10 Записывает в Result значение FLinearColor(R, G, B, A)
```

<a id="sym-728521"></a>

## FRigVMFunction_MathColorMake::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathColor.cpp, строка 13 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathColorMake::GetUpgradeInfo() const
```

AST · строки 13–25

```
15 Объявляет — FRigVMStructUpgradeInfo Info = FRigVMStructUpgradeInfo::MakeFromStructToFactory( StaticStruct(), FRigVMDispatch_Constant::StaticStruct(), {{TEXT("Result"), TEXT("Value")}} );
20 Вызывает Info.AddRemappedPin(TEXT("R"), TEXT("Value.R"))
21 Вызывает Info.AddRemappedPin(TEXT("G"), TEXT("Value.G"))
22 Вызывает Info.AddRemappedPin(TEXT("B"), TEXT("Value.B"))
23 Вызывает Info.AddRemappedPin(TEXT("A"), TEXT("Value.A"))
24 Возвращает Info
```

<a id="sym-728522"></a>

## FRigVMFunction_MathColorFromFloat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathColor.cpp, строка 27 · function

```
FRigVMFunction_MathColorFromFloat_Execute()
```

AST · строки 27–30

```
29 Записывает в Result значение FLinearColor(Value, Value, Value)
```

<a id="sym-728523"></a>

## FRigVMFunction_MathColorFromDouble_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathColor.cpp, строка 32 · function

```
FRigVMFunction_MathColorFromDouble_Execute()
```

AST · строки 32–35

```
34 Записывает в Result значение FLinearColor((float)Value, (float)Value, (float)Value)
```

<a id="sym-728524"></a>

## FRigVMFunction_MathColorAdd_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathColor.cpp, строка 37 · function

```
FRigVMFunction_MathColorAdd_Execute()
```

AST · строки 37–40

```
39 Записывает в Result значение A + B
```

<a id="sym-728525"></a>

## FRigVMFunction_MathColorSub_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathColor.cpp, строка 42 · function

```
FRigVMFunction_MathColorSub_Execute()
```

AST · строки 42–45

```
44 Записывает в Result значение A - B
```

<a id="sym-728526"></a>

## FRigVMFunction_MathColorMul_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathColor.cpp, строка 47 · function

```
FRigVMFunction_MathColorMul_Execute()
```

AST · строки 47–50

```
49 Записывает в Result значение A * B
```

<a id="sym-728527"></a>

## FRigVMFunction_MathColorLerp_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathColor.cpp, строка 52 · function

```
FRigVMFunction_MathColorLerp_Execute()
```

AST · строки 52–55

```
54 Записывает в Result значение FMath::Lerp<FLinearColor>(A, B, T)
```

<a id="sym-728528"></a>

## FRigVMFunction_MathDoubleMake_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 9 · function

```
FRigVMFunction_MathDoubleMake_Execute()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-728529"></a>

## FRigVMFunction_MathDoubleMake::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 13 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathDoubleMake::GetUpgradeInfo() const
```

AST · строки 13–16

```
15 Возвращает FRigVMStructUpgradeInfo::MakeFromStructToFactory(StaticStruct(), FRigVMDispatch_Constant::StaticStruct())
```

<a id="sym-728530"></a>

## FRigVMFunction_MathDoubleConstPi_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 18 · function

```
FRigVMFunction_MathDoubleConstPi_Execute()
```

AST · строки 18–21

```
19 Пустое тело функции.
```

<a id="sym-728531"></a>

## FRigVMFunction_MathDoubleConstHalfPi_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 23 · function

```
FRigVMFunction_MathDoubleConstHalfPi_Execute()
```

AST · строки 23–26

```
24 Пустое тело функции.
```

<a id="sym-728532"></a>

## FRigVMFunction_MathDoubleConstTwoPi_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 28 · function

```
FRigVMFunction_MathDoubleConstTwoPi_Execute()
```

AST · строки 28–31

```
29 Пустое тело функции.
```

<a id="sym-728533"></a>

## FRigVMFunction_MathDoubleConstE_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 33 · function

```
FRigVMFunction_MathDoubleConstE_Execute()
```

AST · строки 33–36

```
34 Пустое тело функции.
```

<a id="sym-728534"></a>

## FRigVMFunction_MathDoubleAdd_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 38 · function

```
FRigVMFunction_MathDoubleAdd_Execute()
```

AST · строки 38–41

```
40 Записывает в Result значение A + B
```

<a id="sym-728535"></a>

## FRigVMFunction_MathDoubleSub_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 43 · function

```
FRigVMFunction_MathDoubleSub_Execute()
```

AST · строки 43–46

```
45 Записывает в Result значение A - B
```

<a id="sym-728536"></a>

## FRigVMFunction_MathDoubleMul_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 48 · function

```
FRigVMFunction_MathDoubleMul_Execute()
```

AST · строки 48–51

```
50 Записывает в Result значение A * B
```

<a id="sym-728537"></a>

## FRigVMFunction_MathDoubleDiv_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 53 · function

```
FRigVMFunction_MathDoubleDiv_Execute()
```

AST · строки 53–62

```
55 Если (FMath::IsNearlyZero(B))
57   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("B is nearly 0.0"))
58   Записывает в Result значение 0.0
59   Завершает вызов без значения
61 Записывает в Result значение A / B
```

<a id="sym-728538"></a>

## FRigVMFunction_MathDoubleMod_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 64 · function

```
FRigVMFunction_MathDoubleMod_Execute()
```

AST · строки 64–73

```
66 Если (FMath::IsNearlyZero(B) || B < 0.0)
68   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("B needs to be greater than 0"))
69   Записывает в Result значение 0.0
70   Завершает вызов без значения
72 Записывает в Result значение FMath::Fmod(A, B)
```

<a id="sym-728539"></a>

## FRigVMFunction_MathDoubleMin_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 75 · function

```
FRigVMFunction_MathDoubleMin_Execute()
```

AST · строки 75–78

```
77 Записывает в Result значение FMath::Min<double>(A, B)
```

<a id="sym-728540"></a>

## FRigVMFunction_MathDoubleMax_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 80 · function

```
FRigVMFunction_MathDoubleMax_Execute()
```

AST · строки 80–83

```
82 Записывает в Result значение FMath::Max<double>(A, B)
```

<a id="sym-728541"></a>

## FRigVMFunction_MathDoublePow_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 85 · function

```
FRigVMFunction_MathDoublePow_Execute()
```

AST · строки 85–88

```
87 Записывает в Result значение FMath::Pow(A, B)
```

<a id="sym-728542"></a>

## FRigVMFunction_MathDoubleSqrt_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 90 · function

```
FRigVMFunction_MathDoubleSqrt_Execute()
```

AST · строки 90–99

```
92 Если (Value < 0.0)
94   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("Value is below zero"))
95   Записывает в Result значение 0.0
96   Завершает вызов без значения
98 Записывает в Result значение FMath::Sqrt(Value)
```

<a id="sym-728543"></a>

## FRigVMFunction_MathDoubleNegate_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 101 · function

```
FRigVMFunction_MathDoubleNegate_Execute()
```

AST · строки 101–104

```
103 Записывает в Result значение -Value
```

<a id="sym-728544"></a>

## FRigVMFunction_MathDoubleAbs_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 106 · function

```
FRigVMFunction_MathDoubleAbs_Execute()
```

AST · строки 106–109

```
108 Записывает в Result значение FMath::Abs(Value)
```

<a id="sym-728545"></a>

## FRigVMFunction_MathDoubleOneMinus_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 111 · function

```
FRigVMFunction_MathDoubleOneMinus_Execute()
```

AST · строки 111–114

```
113 Записывает в Result значение 1.0 - Value
```

<a id="sym-728546"></a>

## FRigVMFunction_MathDoubleFloor_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 116 · function

```
FRigVMFunction_MathDoubleFloor_Execute()
```

AST · строки 116–120

```
118 Записывает в Result значение FMath::FloorToDouble(Value)
119 Записывает в Int значение static_cast<int32>(Result)
```

<a id="sym-728547"></a>

## FRigVMFunction_MathDoubleCeil_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 122 · function

```
FRigVMFunction_MathDoubleCeil_Execute()
```

AST · строки 122–126

```
124 Записывает в Result значение FMath::CeilToDouble(Value)
125 Записывает в Int значение static_cast<int32>(Result)
```

<a id="sym-728548"></a>

## FRigVMFunction_MathDoubleRound_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 128 · function

```
FRigVMFunction_MathDoubleRound_Execute()
```

AST · строки 128–132

```
130 Записывает в Result значение FMath::RoundToDouble(Value)
131 Записывает в Int значение static_cast<int32>(Result)
```

<a id="sym-728549"></a>

## FRigVMFunction_MathDoubleToInt_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 134 · function

```
FRigVMFunction_MathDoubleToInt_Execute()
```

AST · строки 134–137

```
136 Записывает в Result значение static_cast<int32>(FMath::FloorToInt(Value))
```

<a id="sym-728550"></a>

## FRigVMFunction_MathDoubleToFloat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 139 · function

```
FRigVMFunction_MathDoubleToFloat_Execute()
```

AST · строки 139–142

```
141 Записывает в Result значение static_cast<float>(Value)
```

<a id="sym-728551"></a>

## FRigVMFunction_MathDoubleSign_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 144 · function

```
FRigVMFunction_MathDoubleSign_Execute()
```

AST · строки 144–147

```
146 Записывает в Result значение Value < 0.0 ? -1.0 : 1.0
```

<a id="sym-728552"></a>

## FRigVMFunction_MathDoubleClamp_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 149 · function

```
FRigVMFunction_MathDoubleClamp_Execute()
```

AST · строки 149–152

```
151 Записывает в Result значение FMath::Clamp<double>(Value, Minimum, Maximum)
```

<a id="sym-728553"></a>

## FRigVMFunction_MathDoubleWrap_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 154 · function

```
FRigVMFunction_MathDoubleWrap_Execute()
```

AST · строки 154–157

```
156 Записывает в Result значение FMath::Wrap<double>(Value, Minimum, Maximum)
```

<a id="sym-728554"></a>

## FRigVMFunction_MathDoubleLerp_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 159 · function

```
FRigVMFunction_MathDoubleLerp_Execute()
```

AST · строки 159–162

```
161 Записывает в Result значение FMath::Lerp<double>(A, B, T)
```

<a id="sym-728555"></a>

## FRigVMFunction_MathDoubleRemap_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 164 · function

```
FRigVMFunction_MathDoubleRemap_Execute()
```

AST · строки 164–180

```
166 Объявляет — double Ratio = 0.0;
167 Если (FMath::IsNearlyEqual(SourceMinimum, SourceMaximum))
169   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("The source minimum and maximum are the same."))
171 Иначе
173   Записывает в Ratio значение (Value - SourceMinimum) / (SourceMaximum - SourceMinimum)
175 Если (bClamp)
177   Записывает в Ratio значение FMath::Clamp<double>(Ratio, 0.0, 1.0)
179 Записывает в Result значение FMath::Lerp<double>(TargetMinimum, TargetMaximum, Ratio)
```

<a id="sym-728556"></a>

## FRigVMFunction_MathDoubleEquals_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 182 · function

```
FRigVMFunction_MathDoubleEquals_Execute()
```

AST · строки 182–185

```
184 Записывает в Result значение A == B
```

<a id="sym-728557"></a>

## FRigVMFunction_MathDoubleEquals::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 187 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathDoubleEquals::GetUpgradeInfo() const
```

AST · строки 187–190

```
189 Возвращает FRigVMStructUpgradeInfo::MakeFromStructToFactory(StaticStruct(), FRigVMDispatch_CoreEquals::StaticStruct())
```

<a id="sym-728558"></a>

## FRigVMFunction_MathDoubleNotEquals_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 192 · function

```
FRigVMFunction_MathDoubleNotEquals_Execute()
```

AST · строки 192–195

```
194 Записывает в Result значение A != B
```

<a id="sym-728559"></a>

## FRigVMFunction_MathDoubleNotEquals::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 197 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathDoubleNotEquals::GetUpgradeInfo() const
```

AST · строки 197–200

```
199 Возвращает FRigVMStructUpgradeInfo::MakeFromStructToFactory(StaticStruct(), FRigVMDispatch_CoreNotEquals::StaticStruct())
```

<a id="sym-728560"></a>

## FRigVMFunction_MathDoubleGreater_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 202 · function

```
FRigVMFunction_MathDoubleGreater_Execute()
```

AST · строки 202–205

```
204 Записывает в Result значение A > B
```

<a id="sym-728561"></a>

## FRigVMFunction_MathDoubleLess_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 207 · function

```
FRigVMFunction_MathDoubleLess_Execute()
```

AST · строки 207–210

```
209 Записывает в Result значение A < B
```

<a id="sym-728562"></a>

## FRigVMFunction_MathDoubleGreaterEqual_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 212 · function

```
FRigVMFunction_MathDoubleGreaterEqual_Execute()
```

AST · строки 212–215

```
214 Записывает в Result значение A >= B
```

<a id="sym-728563"></a>

## FRigVMFunction_MathDoubleLessEqual_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 217 · function

```
FRigVMFunction_MathDoubleLessEqual_Execute()
```

AST · строки 217–220

```
219 Записывает в Result значение A <= B
```

<a id="sym-728564"></a>

## FRigVMFunction_MathDoubleIsNearlyZero_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 222 · function

```
FRigVMFunction_MathDoubleIsNearlyZero_Execute()
```

AST · строки 222–229

```
224 Если (Tolerance < 0.0)
226   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("Tolerance is below zero"))
228 Записывает в Result значение FMath::IsNearlyZero(Value, FMath::Max<double>(Tolerance, SMALL_NUMBER))
```

<a id="sym-728565"></a>

## FRigVMFunction_MathDoubleIsNearlyEqual_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 231 · function

```
FRigVMFunction_MathDoubleIsNearlyEqual_Execute()
```

AST · строки 231–238

```
233 Если (Tolerance < 0.0)
235   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("Tolerance is below zero"))
237 Записывает в Result значение FMath::IsNearlyEqual(A, B, FMath::Max<double>(Tolerance, SMALL_NUMBER))
```

<a id="sym-728566"></a>

## FRigVMFunction_MathDoubleDeg_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 240 · function

```
FRigVMFunction_MathDoubleDeg_Execute()
```

AST · строки 240–243

```
242 Записывает в Result значение FMath::RadiansToDegrees(Value)
```

<a id="sym-728567"></a>

## FRigVMFunction_MathDoubleRad_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 245 · function

```
FRigVMFunction_MathDoubleRad_Execute()
```

AST · строки 245–248

```
247 Записывает в Result значение FMath::DegreesToRadians(Value)
```

<a id="sym-728568"></a>

## FRigVMFunction_MathDoubleSin_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 250 · function

```
FRigVMFunction_MathDoubleSin_Execute()
```

AST · строки 250–253

```
252 Записывает в Result значение FMath::Sin(Value)
```

<a id="sym-728569"></a>

## FRigVMFunction_MathDoubleCos_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 255 · function

```
FRigVMFunction_MathDoubleCos_Execute()
```

AST · строки 255–258

```
257 Записывает в Result значение FMath::Cos(Value)
```

<a id="sym-728570"></a>

## FRigVMFunction_MathDoubleTan_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 260 · function

```
FRigVMFunction_MathDoubleTan_Execute()
```

AST · строки 260–263

```
262 Записывает в Result значение FMath::Tan(Value)
```

<a id="sym-728571"></a>

## FRigVMFunction_MathDoubleAsin_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 265 · function

```
FRigVMFunction_MathDoubleAsin_Execute()
```

AST · строки 265–274

```
267 Если (!FMath::IsWithinInclusive<double>(Value, -1.0, 1.0))
269   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("Value is outside of valid range (-1 to 1)"))
270   Записывает в Result значение 0.0
271   Завершает вызов без значения
273 Записывает в Result значение FMath::Asin(Value)
```

<a id="sym-728572"></a>

## FRigVMFunction_MathDoubleAcos_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 276 · function

```
FRigVMFunction_MathDoubleAcos_Execute()
```

AST · строки 276–285

```
278 Если (!FMath::IsWithinInclusive<double>(Value, -1.0, 1.0))
280   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("Value is outside of valid range (-1 to 1)"))
281   Записывает в Result значение 0.0
282   Завершает вызов без значения
284 Записывает в Result значение FMath::Acos(Value)
```

<a id="sym-728573"></a>

## FRigVMFunction_MathDoubleAtan_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 287 · function

```
FRigVMFunction_MathDoubleAtan_Execute()
```

AST · строки 287–290

```
289 Записывает в Result значение FMath::Atan(Value)
```

<a id="sym-728574"></a>

## FRigVMFunction_MathDoubleAtan2_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 292 · function

```
FRigVMFunction_MathDoubleAtan2_Execute()
```

AST · строки 292–295

```
294 Записывает в Result значение FMath::Atan2(A, B)
```

<a id="sym-728575"></a>

## FRigVMFunction_MathDoubleLawOfCosine_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 297 · function

```
FRigVMFunction_MathDoubleLawOfCosine_Execute()
```

AST · строки 297–310

```
299 Если ((A <= 0.0) || (B <= 0.0) || (C <= 0.0) || (A + B < C) || (A + C < B) || (B + C < A))
301   Записывает в AlphaAngle значение BetaAngle = GammaAngle = 0.0
302   Записывает в bValid значение false
303   Завершает вызов без значения
306 Записывает в GammaAngle значение FMath::Acos((A * A + B * B - C * C) / (2.0 * A * B))
307 Записывает в BetaAngle значение FMath::Acos((A * A + C * C - B * B) / (2.0 * A * C))
308 Записывает в AlphaAngle значение PI - GammaAngle - BetaAngle
309 Записывает в bValid значение true
```

<a id="sym-728576"></a>

## FRigVMFunction_MathDoubleExponential_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 312 · function

```
FRigVMFunction_MathDoubleExponential_Execute()
```

AST · строки 312–315

```
314 Записывает в Result значение FMath::Exp(Value)
```

<a id="sym-728577"></a>

## FRigVMFunction_MathDoubleArraySum_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 317 · function

```
FRigVMFunction_MathDoubleArraySum_Execute()
```

AST · строки 317–324

```
319 Записывает в Sum значение 0.0
320 Перебор — for (double Value : Array)
322   Обновляет Sum операцией += с Value
```

<a id="sym-728578"></a>

## FRigVMFunction_MathDoubleArrayAverage_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathDouble.cpp, строка 326 · function

```
FRigVMFunction_MathDoubleArrayAverage_Execute()
```

AST · строки 326–341

```
328 Записывает в Average значение 0.0
329 Если (!Array.IsEmpty())
331   Перебор — for (double Value : Array)
333     Обновляет Average операцией += с Value
335   Записывает в Average значение Average / Array.Num()
337 Иначе
339   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("Array is empty"))
```

<a id="sym-728579"></a>

## FRigVMFunction_MathFloatMake_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 9 · function

```
FRigVMFunction_MathFloatMake_Execute()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-728580"></a>

## FRigVMFunction_MathFloatMake::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 13 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathFloatMake::GetUpgradeInfo() const
```

AST · строки 13–16

```
15 Возвращает FRigVMStructUpgradeInfo::MakeFromStructToFactory(StaticStruct(), FRigVMDispatch_Constant::StaticStruct())
```

<a id="sym-728581"></a>

## FRigVMFunction_MathFloatConstPi_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 18 · function

```
FRigVMFunction_MathFloatConstPi_Execute()
```

AST · строки 18–21

```
19 Пустое тело функции.
```

<a id="sym-728582"></a>

## FRigVMFunction_MathFloatConstHalfPi_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 23 · function

```
FRigVMFunction_MathFloatConstHalfPi_Execute()
```

AST · строки 23–26

```
24 Пустое тело функции.
```

<a id="sym-728583"></a>

## FRigVMFunction_MathFloatConstTwoPi_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 28 · function

```
FRigVMFunction_MathFloatConstTwoPi_Execute()
```

AST · строки 28–31

```
29 Пустое тело функции.
```

<a id="sym-728584"></a>

## FRigVMFunction_MathFloatConstE_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 33 · function

```
FRigVMFunction_MathFloatConstE_Execute()
```

AST · строки 33–36

```
34 Пустое тело функции.
```

<a id="sym-728585"></a>

## FRigVMFunction_MathFloatAdd_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 38 · function

```
FRigVMFunction_MathFloatAdd_Execute()
```

AST · строки 38–41

```
40 Записывает в Result значение A + B
```

<a id="sym-728586"></a>

## FRigVMFunction_MathFloatSub_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 43 · function

```
FRigVMFunction_MathFloatSub_Execute()
```

AST · строки 43–46

```
45 Записывает в Result значение A - B
```

<a id="sym-728587"></a>

## FRigVMFunction_MathFloatMul_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 48 · function

```
FRigVMFunction_MathFloatMul_Execute()
```

AST · строки 48–51

```
50 Записывает в Result значение A * B
```

<a id="sym-728588"></a>

## FRigVMFunction_MathFloatDiv_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 53 · function

```
FRigVMFunction_MathFloatDiv_Execute()
```

AST · строки 53–62

```
55 Если (FMath::IsNearlyZero(B))
57   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("B is nearly 0.f"))
58   Записывает в Result значение 0.f
59   Завершает вызов без значения
61 Записывает в Result значение A / B
```

<a id="sym-728589"></a>

## FRigVMFunction_MathFloatMod_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 64 · function

```
FRigVMFunction_MathFloatMod_Execute()
```

AST · строки 64–73

```
66 Если (FMath::IsNearlyZero(B) || B < 0.f)
68   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("B needs to be greater than 0"))
69   Записывает в Result значение 0.f
70   Завершает вызов без значения
72 Записывает в Result значение FMath::Fmod(A, B)
```

<a id="sym-728590"></a>

## FRigVMFunction_MathFloatMin_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 75 · function

```
FRigVMFunction_MathFloatMin_Execute()
```

AST · строки 75–78

```
77 Записывает в Result значение FMath::Min<float>(A, B)
```

<a id="sym-728591"></a>

## FRigVMFunction_MathFloatMax_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 80 · function

```
FRigVMFunction_MathFloatMax_Execute()
```

AST · строки 80–83

```
82 Записывает в Result значение FMath::Max<float>(A, B)
```

<a id="sym-728592"></a>

## FRigVMFunction_MathFloatPow_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 85 · function

```
FRigVMFunction_MathFloatPow_Execute()
```

AST · строки 85–88

```
87 Записывает в Result значение FMath::Pow(A, B)
```

<a id="sym-728593"></a>

## FRigVMFunction_MathFloatSqrt_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 90 · function

```
FRigVMFunction_MathFloatSqrt_Execute()
```

AST · строки 90–99

```
92 Если (Value < 0.f)
94   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("Value is below zero"))
95   Записывает в Result значение 0.f
96   Завершает вызов без значения
98 Записывает в Result значение FMath::Sqrt(Value)
```

<a id="sym-728594"></a>

## FRigVMFunction_MathFloatNegate_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 101 · function

```
FRigVMFunction_MathFloatNegate_Execute()
```

AST · строки 101–104

```
103 Записывает в Result значение -Value
```

<a id="sym-728595"></a>

## FRigVMFunction_MathFloatAbs_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 106 · function

```
FRigVMFunction_MathFloatAbs_Execute()
```

AST · строки 106–109

```
108 Записывает в Result значение FMath::Abs(Value)
```

<a id="sym-728596"></a>

## FRigVMFunction_MathFloatOneMinus_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 111 · function

```
FRigVMFunction_MathFloatOneMinus_Execute()
```

AST · строки 111–114

```
113 Записывает в Result значение 1.0f - Value
```

<a id="sym-728597"></a>

## FRigVMFunction_MathFloatFloor_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 116 · function

```
FRigVMFunction_MathFloatFloor_Execute()
```

AST · строки 116–120

```
118 Записывает в Result значение FMath::FloorToFloat(Value)
119 Записывает в Int значение (int32)Result
```

<a id="sym-728598"></a>

## FRigVMFunction_MathFloatCeil_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 122 · function

```
FRigVMFunction_MathFloatCeil_Execute()
```

AST · строки 122–126

```
124 Записывает в Result значение FMath::CeilToFloat(Value)
125 Записывает в Int значение (int32)Result
```

<a id="sym-728599"></a>

## FRigVMFunction_MathFloatRound_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 128 · function

```
FRigVMFunction_MathFloatRound_Execute()
```

AST · строки 128–132

```
130 Записывает в Result значение FMath::RoundToFloat(Value)
131 Записывает в Int значение (int32)Result
```

<a id="sym-728600"></a>

## FRigVMFunction_MathFloatToInt_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 134 · function

```
FRigVMFunction_MathFloatToInt_Execute()
```

AST · строки 134–137

```
136 Записывает в Result значение FMath::FloorToInt(Value)
```

<a id="sym-728601"></a>

## FRigVMFunction_MathFloatToDouble_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 139 · function

```
FRigVMFunction_MathFloatToDouble_Execute()
```

Выполняет присваивание Result из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–142

```
141 Записывает в Result значение Value
```

<a id="sym-728602"></a>

## FRigVMFunction_MathFloatSign_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 144 · function

```
FRigVMFunction_MathFloatSign_Execute()
```

AST · строки 144–147

```
146 Записывает в Result значение Value < 0.f ? -1.f : 1.f
```

<a id="sym-728603"></a>

## FRigVMFunction_MathFloatClamp_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 149 · function

```
FRigVMFunction_MathFloatClamp_Execute()
```

AST · строки 149–152

```
151 Записывает в Result значение FMath::Clamp<float>(Value, Minimum, Maximum)
```

<a id="sym-728604"></a>

## FRigVMFunction_MathFloatWrap_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 154 · function

```
FRigVMFunction_MathFloatWrap_Execute()
```

AST · строки 154–157

```
156 Записывает в Result значение FMath::Wrap<float>(Value, Minimum, Maximum)
```

<a id="sym-728605"></a>

## FRigVMFunction_MathFloatLerp_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 159 · function

```
FRigVMFunction_MathFloatLerp_Execute()
```

AST · строки 159–162

```
161 Записывает в Result значение FMath::Lerp<float>(A, B, T)
```

<a id="sym-728606"></a>

## FRigVMFunction_MathFloatRemap_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 164 · function

```
FRigVMFunction_MathFloatRemap_Execute()
```

AST · строки 164–180

```
166 Объявляет — float Ratio = 0.f;
167 Если (FMath::IsNearlyEqual(SourceMinimum, SourceMaximum))
169   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("The source minimum and maximum are the same."))
171 Иначе
173   Записывает в Ratio значение (Value - SourceMinimum) / (SourceMaximum - SourceMinimum)
175 Если (bClamp)
177   Записывает в Ratio значение FMath::Clamp<float>(Ratio, 0.f, 1.f)
179 Записывает в Result значение FMath::Lerp<float>(TargetMinimum, TargetMaximum, Ratio)
```

<a id="sym-728607"></a>

## FRigVMFunction_MathFloatEquals_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 182 · function

```
FRigVMFunction_MathFloatEquals_Execute()
```

AST · строки 182–185

```
184 Записывает в Result значение A == B
```

<a id="sym-728608"></a>

## FRigVMFunction_MathFloatEquals::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 187 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathFloatEquals::GetUpgradeInfo() const
```

AST · строки 187–190

```
189 Возвращает FRigVMStructUpgradeInfo::MakeFromStructToFactory(StaticStruct(), FRigVMDispatch_CoreEquals::StaticStruct())
```

<a id="sym-728609"></a>

## FRigVMFunction_MathFloatNotEquals_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 192 · function

```
FRigVMFunction_MathFloatNotEquals_Execute()
```

AST · строки 192–195

```
194 Записывает в Result значение A != B
```

<a id="sym-728610"></a>

## FRigVMFunction_MathFloatNotEquals::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 197 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathFloatNotEquals::GetUpgradeInfo() const
```

AST · строки 197–200

```
199 Возвращает FRigVMStructUpgradeInfo::MakeFromStructToFactory(StaticStruct(), FRigVMDispatch_CoreNotEquals::StaticStruct())
```

<a id="sym-728611"></a>

## FRigVMFunction_MathFloatGreater_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 202 · function

```
FRigVMFunction_MathFloatGreater_Execute()
```

AST · строки 202–205

```
204 Записывает в Result значение A > B
```

<a id="sym-728612"></a>

## FRigVMFunction_MathFloatLess_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 207 · function

```
FRigVMFunction_MathFloatLess_Execute()
```

AST · строки 207–210

```
209 Записывает в Result значение A < B
```

<a id="sym-728613"></a>

## FRigVMFunction_MathFloatGreaterEqual_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 212 · function

```
FRigVMFunction_MathFloatGreaterEqual_Execute()
```

AST · строки 212–215

```
214 Записывает в Result значение A >= B
```

<a id="sym-728614"></a>

## FRigVMFunction_MathFloatLessEqual_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 217 · function

```
FRigVMFunction_MathFloatLessEqual_Execute()
```

AST · строки 217–220

```
219 Записывает в Result значение A <= B
```

<a id="sym-728615"></a>

## FRigVMFunction_MathFloatIsNearlyZero_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 222 · function

```
FRigVMFunction_MathFloatIsNearlyZero_Execute()
```

AST · строки 222–229

```
224 Если (Tolerance < 0.f)
226   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("Tolerance is below zero"))
228 Записывает в Result значение FMath::IsNearlyZero(Value, FMath::Max<float>(Tolerance, SMALL_NUMBER))
```

<a id="sym-728616"></a>

## FRigVMFunction_MathFloatIsNearlyEqual_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 231 · function

```
FRigVMFunction_MathFloatIsNearlyEqual_Execute()
```

AST · строки 231–238

```
233 Если (Tolerance < 0.f)
235   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("Tolerance is below zero"))
237 Записывает в Result значение FMath::IsNearlyEqual(A, B, FMath::Max<float>(Tolerance, SMALL_NUMBER))
```

<a id="sym-728617"></a>

## FRigVMFunction_MathFloatSelectBool_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 240 · function

```
FRigVMFunction_MathFloatSelectBool_Execute()
```

AST · строки 240–243

```
242 Записывает в Result значение Condition ? IfTrue : IfFalse
```

<a id="sym-728618"></a>

## FRigVMFunction_MathFloatSelectBool::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 245 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathFloatSelectBool::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–249

```
248 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-728619"></a>

## FRigVMFunction_MathFloatDeg_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 251 · function

```
FRigVMFunction_MathFloatDeg_Execute()
```

AST · строки 251–254

```
253 Записывает в Result значение FMath::RadiansToDegrees(Value)
```

<a id="sym-728620"></a>

## FRigVMFunction_MathFloatRad_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 256 · function

```
FRigVMFunction_MathFloatRad_Execute()
```

AST · строки 256–259

```
258 Записывает в Result значение FMath::DegreesToRadians(Value)
```

<a id="sym-728621"></a>

## FRigVMFunction_MathFloatSin_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 261 · function

```
FRigVMFunction_MathFloatSin_Execute()
```

AST · строки 261–264

```
263 Записывает в Result значение FMath::Sin(Value)
```

<a id="sym-728622"></a>

## FRigVMFunction_MathFloatCos_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 266 · function

```
FRigVMFunction_MathFloatCos_Execute()
```

AST · строки 266–269

```
268 Записывает в Result значение FMath::Cos(Value)
```

<a id="sym-728623"></a>

## FRigVMFunction_MathFloatTan_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 271 · function

```
FRigVMFunction_MathFloatTan_Execute()
```

AST · строки 271–274

```
273 Записывает в Result значение FMath::Tan(Value)
```

<a id="sym-728624"></a>

## FRigVMFunction_MathFloatAsin_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 276 · function

```
FRigVMFunction_MathFloatAsin_Execute()
```

AST · строки 276–285

```
278 Если (!FMath::IsWithinInclusive<float>(Value, -1.f, 1.f))
280   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("Value is outside of valid range (-1 to 1)"))
281   Записывает в Result значение 0.f
282   Завершает вызов без значения
284 Записывает в Result значение FMath::Asin(Value)
```

<a id="sym-728625"></a>

## FRigVMFunction_MathFloatAcos_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 287 · function

```
FRigVMFunction_MathFloatAcos_Execute()
```

AST · строки 287–296

```
289 Если (!FMath::IsWithinInclusive<float>(Value, -1.f, 1.f))
291   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("Value is outside of valid range (-1 to 1)"))
292   Записывает в Result значение 0.f
293   Завершает вызов без значения
295 Записывает в Result значение FMath::Acos(Value)
```

<a id="sym-728626"></a>

## FRigVMFunction_MathFloatAtan_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 298 · function

```
FRigVMFunction_MathFloatAtan_Execute()
```

AST · строки 298–301

```
300 Записывает в Result значение FMath::Atan(Value)
```

<a id="sym-728627"></a>

## FRigVMFunction_MathFloatAtan2_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 303 · function

```
FRigVMFunction_MathFloatAtan2_Execute()
```

AST · строки 303–306

```
305 Записывает в Result значение FMath::Atan2(A, B)
```

<a id="sym-728628"></a>

## FRigVMFunction_MathFloatLawOfCosine_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 308 · function

```
FRigVMFunction_MathFloatLawOfCosine_Execute()
```

AST · строки 308–321

```
310 Если ((A <= 0.f) || (B <= 0.f) || (C <= 0.f) || (A + B < C) || (A + C < B) || (B + C < A))
312   Записывает в AlphaAngle значение BetaAngle = GammaAngle = 0.f
313   Записывает в bValid значение false
314   Завершает вызов без значения
317 Записывает в GammaAngle значение FMath::Acos((A * A + B * B - C * C) / (2.f * A * B))
318 Записывает в BetaAngle значение FMath::Acos((A * A + C * C - B * B) / (2.f * A * C))
319 Записывает в AlphaAngle значение PI - GammaAngle - BetaAngle
320 Записывает в bValid значение true
```

<a id="sym-728629"></a>

## FRigVMFunction_MathFloatExponential_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 323 · function

```
FRigVMFunction_MathFloatExponential_Execute()
```

AST · строки 323–326

```
325 Записывает в Result значение FMath::Exp(Value)
```

<a id="sym-728630"></a>

## FRigVMFunction_MathFloatArraySum_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 328 · function

```
FRigVMFunction_MathFloatArraySum_Execute()
```

AST · строки 328–335

```
330 Записывает в Sum значение 0.f
331 Перебор — for (float Value : Array)
333   Обновляет Sum операцией += с Value
```

<a id="sym-728631"></a>

## FRigVMFunction_MathFloatArrayAverage_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloat.cpp, строка 337 · function

```
FRigVMFunction_MathFloatArrayAverage_Execute()
```

AST · строки 337–352

```
339 Записывает в Average значение 0.f
340 Если (!Array.IsEmpty())
342   Перебор — for (float Value : Array)
344     Обновляет Average операцией += с Value
346   Записывает в Average значение Average / static_cast<float>(Array.Num())
348 Иначе
350   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("Array is empty"))
```

<a id="sym-728632"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 7 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatAdd)
```

AST · строки 7–14

```
9 Записывает в Unit.A значение 2.f
10 Записывает в Unit.B значение 3.f
11 Вызывает Execute()
12 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 5.f), TEXT("unexpected result"))
13 Возвращает true
```

<a id="sym-728633"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 16 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatSub)
```

AST · строки 16–23

```
18 Записывает в Unit.A значение 2.f
19 Записывает в Unit.B значение 3.f
20 Вызывает Execute()
21 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, -1.f), TEXT("unexpected result"))
22 Возвращает true
```

<a id="sym-728634"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 25 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatMul)
```

AST · строки 25–32

```
27 Записывает в Unit.A значение 2.f
28 Записывает в Unit.B значение 3.f
29 Вызывает Execute()
30 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 6.f), TEXT("unexpected result"))
31 Возвращает true
```

<a id="sym-728635"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 34 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatDiv)
```

AST · строки 34–41

```
36 Записывает в Unit.A значение 8.f
37 Записывает в Unit.B значение 2.f
38 Вызывает Execute()
39 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 4.f), TEXT("unexpected result"))
40 Возвращает true
```

<a id="sym-728636"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 43 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatMod)
```

AST · строки 43–50

```
45 Записывает в Unit.A значение 7.f
46 Записывает в Unit.B значение 5.f
47 Вызывает Execute()
48 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 2.f), TEXT("unexpected result"))
49 Возвращает true
```

<a id="sym-728637"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 52 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatMin)
```

AST · строки 52–59

```
54 Записывает в Unit.A значение 2.f
55 Записывает в Unit.B значение 3.f
56 Вызывает Execute()
57 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 2.f), TEXT("unexpected result"))
58 Возвращает true
```

<a id="sym-728638"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 61 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatMax)
```

AST · строки 61–68

```
63 Записывает в Unit.A значение 2.f
64 Записывает в Unit.B значение 3.f
65 Вызывает Execute()
66 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 3.f), TEXT("unexpected result"))
67 Возвращает true
```

<a id="sym-728639"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 70 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatPow)
```

AST · строки 70–77

```
72 Записывает в Unit.A значение 2.f
73 Записывает в Unit.B значение 3.f
74 Вызывает Execute()
75 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 8.f), TEXT("unexpected result"))
76 Возвращает true
```

<a id="sym-728640"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 79 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatSqrt)
```

AST · строки 79–85

```
81 Записывает в Unit.Value значение 9.f
82 Вызывает Execute()
83 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 3.f), TEXT("unexpected result"))
84 Возвращает true
```

<a id="sym-728641"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 87 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatNegate)
```

AST · строки 87–96

```
89 Записывает в Unit.Value значение 2.f
90 Вызывает Execute()
91 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, -2.f), TEXT("unexpected result"))
92 Записывает в Unit.Value значение -4.f
93 Вызывает Execute()
94 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 4.f), TEXT("unexpected result"))
95 Возвращает true
```

<a id="sym-728642"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 98 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatAbs)
```

AST · строки 98–107

```
100 Записывает в Unit.Value значение 2.f
101 Вызывает Execute()
102 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 2.f), TEXT("unexpected result"))
103 Записывает в Unit.Value значение -3.f
104 Вызывает Execute()
105 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 3.f), TEXT("unexpected result"))
106 Возвращает true
```

<a id="sym-728643"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 109 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatFloor)
```

AST · строки 109–118

```
111 Записывает в Unit.Value значение 2.4f
112 Вызывает Execute()
113 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 2.f), TEXT("unexpected result"))
114 Записывает в Unit.Value значение 2.7f
115 Вызывает Execute()
116 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 2.f), TEXT("unexpected result"))
117 Возвращает true
```

<a id="sym-728644"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 120 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatCeil)
```

AST · строки 120–129

```
122 Записывает в Unit.Value значение 2.4f
123 Вызывает Execute()
124 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 3.f), TEXT("unexpected result"))
125 Записывает в Unit.Value значение 2.7f
126 Вызывает Execute()
127 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 3.f), TEXT("unexpected result"))
128 Возвращает true
```

<a id="sym-728645"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 131 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatRound)
```

AST · строки 131–140

```
133 Записывает в Unit.Value значение 2.4f
134 Вызывает Execute()
135 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 2.f), TEXT("unexpected result"))
136 Записывает в Unit.Value значение 2.7f
137 Вызывает Execute()
138 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 3.f), TEXT("unexpected result"))
139 Возвращает true
```

<a id="sym-728646"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 142 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatSign)
```

AST · строки 142–151

```
144 Записывает в Unit.Value значение 2.f
145 Вызывает Execute()
146 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 1.f), TEXT("unexpected result"))
147 Записывает в Unit.Value значение -3.f
148 Вызывает Execute()
149 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, -1.f), TEXT("unexpected result"))
150 Возвращает true
```

<a id="sym-728647"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 153 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatClamp)
```

AST · строки 153–167

```
155 Записывает в Unit.Minimum значение 1.f
156 Записывает в Unit.Maximum значение 3.f
157 Записывает в Unit.Value значение 2.f
158 Вызывает Execute()
159 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 2.f), TEXT("unexpected result"))
160 Записывает в Unit.Value значение -3.f
161 Вызывает Execute()
162 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 1.f), TEXT("unexpected result"))
163 Записывает в Unit.Value значение 12.f
164 Вызывает Execute()
165 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 3.f), TEXT("unexpected result"))
166 Возвращает true
```

<a id="sym-728648"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 169 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatWrap)
```

AST · строки 169–194

```
171 Записывает в Unit.Minimum значение 1.f
172 Записывает в Unit.Maximum значение 3.f
173 Записывает в Unit.Value значение 2.f
174 Вызывает Execute()
175 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 2.f), TEXT("unexpected result"))
177 Записывает в Unit.Value значение -0.5f
178 Вызывает Execute()
179 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 1.5f), TEXT("unexpected result"))
181 Записывает в Unit.Value значение 3.5f
182 Вызывает Execute()
183 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 1.5f), TEXT("unexpected result"))
185 Записывает в Unit.Value значение -1.0f
186 Вызывает Execute()
187 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 1.0f), TEXT("unexpected result"))
189 Записывает в Unit.Value значение 5.0f
190 Вызывает Execute()
191 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 3.0f), TEXT("unexpected result"))
193 Возвращает true
```

<a id="sym-728649"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 196 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatLerp)
```

AST · строки 196–210

```
198 Записывает в Unit.A значение 2.f
199 Записывает в Unit.B значение 8.f
200 Записывает в Unit.T значение 0.f
201 Вызывает Execute()
202 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 2.f), TEXT("unexpected result"))
203 Записывает в Unit.T значение 1.f
204 Вызывает Execute()
205 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 8.f), TEXT("unexpected result"))
206 Записывает в Unit.T значение 0.5f
207 Вызывает Execute()
208 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 5.f), TEXT("unexpected result"))
209 Возвращает true
```

<a id="sym-728650"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 212 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatRemap)
```

AST · строки 212–228

```
214 Записывает в Unit.Value значение 5.f
215 Записывает в Unit.SourceMinimum значение 2.f
216 Записывает в Unit.SourceMaximum значение 8.f
217 Записывает в Unit.TargetMinimum значение 12.f
218 Записывает в Unit.TargetMaximum значение 18.f
219 Вызывает Execute()
220 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 15.f), TEXT("unexpected result"))
221 Записывает в Unit.Value значение 11.f
222 Вызывает Execute()
223 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 21.f), TEXT("unexpected result"))
224 Записывает в Unit.bClamp значение true
225 Вызывает Execute()
226 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 18.f), TEXT("unexpected result"))
227 Возвращает true
```

<a id="sym-728651"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 230 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatEquals)
```

AST · строки 230–243

```
232 Записывает в Unit.A значение 2.f
233 Записывает в Unit.B значение 2.f
234 Вызывает Execute()
235 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
236 Записывает в Unit.B значение 1.f
237 Вызывает Execute()
238 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
239 Записывает в Unit.B значение 3.f
240 Вызывает Execute()
241 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
242 Возвращает true
```

<a id="sym-728652"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 245 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatNotEquals)
```

AST · строки 245–258

```
247 Записывает в Unit.A значение 2.f
248 Записывает в Unit.B значение 2.f
249 Вызывает Execute()
250 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
251 Записывает в Unit.B значение 1.f
252 Вызывает Execute()
253 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
254 Записывает в Unit.B значение 3.f
255 Вызывает Execute()
256 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
257 Возвращает true
```

<a id="sym-728653"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 260 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatGreater)
```

AST · строки 260–273

```
262 Записывает в Unit.A значение 2.f
263 Записывает в Unit.B значение 2.f
264 Вызывает Execute()
265 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
266 Записывает в Unit.B значение 1.f
267 Вызывает Execute()
268 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
269 Записывает в Unit.B значение 3.f
270 Вызывает Execute()
271 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
272 Возвращает true
```

<a id="sym-728654"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 275 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatLess)
```

AST · строки 275–288

```
277 Записывает в Unit.A значение 2.f
278 Записывает в Unit.B значение 2.f
279 Вызывает Execute()
280 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
281 Записывает в Unit.B значение 1.f
282 Вызывает Execute()
283 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
284 Записывает в Unit.B значение 3.f
285 Вызывает Execute()
286 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
287 Возвращает true
```

<a id="sym-728655"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 290 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatGreaterEqual)
```

AST · строки 290–303

```
292 Записывает в Unit.A значение 2.f
293 Записывает в Unit.B значение 2.f
294 Вызывает Execute()
295 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
296 Записывает в Unit.B значение 1.f
297 Вызывает Execute()
298 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
299 Записывает в Unit.B значение 3.f
300 Вызывает Execute()
301 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
302 Возвращает true
```

<a id="sym-728656"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 305 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatLessEqual)
```

AST · строки 305–318

```
307 Записывает в Unit.A значение 2.f
308 Записывает в Unit.B значение 2.f
309 Вызывает Execute()
310 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
311 Записывает в Unit.B значение 1.f
312 Вызывает Execute()
313 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
314 Записывает в Unit.B значение 3.f
315 Вызывает Execute()
316 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
317 Возвращает true
```

<a id="sym-728657"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 320 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatIsNearlyZero)
```

AST · строки 320–333

```
322 Записывает в Unit.Value значение 0.f
323 Записывает в Unit.Tolerance значение 0.f
324 Вызывает Execute()
325 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
326 Записывает в Unit.Value значение 0.001f
327 Вызывает Execute()
328 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
329 Записывает в Unit.Tolerance значение 0.01f
330 Вызывает Execute()
331 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
332 Возвращает true
```

<a id="sym-728658"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 335 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatIsNearlyEqual)
```

AST · строки 335–349

```
337 Записывает в Unit.A значение 2.f
338 Записывает в Unit.B значение 2.f
339 Записывает в Unit.Tolerance значение 0.f
340 Вызывает Execute()
341 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
342 Записывает в Unit.B значение 2.001f
343 Вызывает Execute()
344 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
345 Записывает в Unit.Tolerance значение 0.01f
346 Вызывает Execute()
347 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
348 Возвращает true
```

<a id="sym-728659"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 351 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatSelectBool)
```

AST · строки 351–362

```
353 Записывает в Unit.Condition значение false
354 Записывает в Unit.IfTrue значение 2.f
355 Записывает в Unit.IfFalse значение 3.f
356 Вызывает Execute()
357 Вызывает AddErrorIfFalse(Unit.Result == 3.f, TEXT("unexpected result"))
358 Записывает в Unit.Condition значение true
359 Вызывает Execute()
360 Вызывает AddErrorIfFalse(Unit.Result == 2.f, TEXT("unexpected result"))
361 Возвращает true
```

<a id="sym-728660"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 364 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatDeg)
```

AST · строки 364–370

```
366 Записывает в Unit.Value значение PI
367 Вызывает Execute()
368 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 180.f, 0.001f), TEXT("unexpected result"))
369 Возвращает true
```

<a id="sym-728661"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 372 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatRad)
```

AST · строки 372–378

```
374 Записывает в Unit.Value значение 180.f
375 Вызывает Execute()
376 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, PI, 0.001f), TEXT("unexpected result"))
377 Возвращает true
```

<a id="sym-728662"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 380 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatSin)
```

AST · строки 380–386

```
382 Записывает в Unit.Value значение HALF_PI
383 Вызывает Execute()
384 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 1.f, 0.001f), TEXT("unexpected result"))
385 Возвращает true
```

<a id="sym-728663"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 388 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatCos)
```

AST · строки 388–394

```
390 Записывает в Unit.Value значение PI
391 Вызывает Execute()
392 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, -1.f, 0.001f), TEXT("unexpected result"))
393 Возвращает true
```

<a id="sym-728664"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 396 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatTan)
```

AST · строки 396–402

```
398 Записывает в Unit.Value значение 1.f
399 Вызывает Execute()
400 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 1.5574f, 0.001f), TEXT("unexpected result"))
401 Возвращает true
```

<a id="sym-728665"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 404 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatAsin)
```

AST · строки 404–410

```
406 Записывает в Unit.Value значение 1.f
407 Вызывает Execute()
408 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, HALF_PI, 0.001f), TEXT("unexpected result"))
409 Возвращает true
```

<a id="sym-728666"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 412 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatAcos)
```

AST · строки 412–418

```
414 Записывает в Unit.Value значение -1.f
415 Вызывает Execute()
416 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, PI, 0.001f), TEXT("unexpected result"))
417 Возвращает true
```

<a id="sym-728667"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 420 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatAtan)
```

AST · строки 420–426

```
422 Записывает в Unit.Value значение 1.5574f
423 Вызывает Execute()
424 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 1.f, 0.01f), TEXT("unexpected result"))
425 Возвращает true
```

<a id="sym-728668"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 428 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatLawOfCosine)
```

AST · строки 428–438

```
430 Записывает в Unit.A значение 3.f
431 Записывает в Unit.B значение 4.f
432 Записывает в Unit.C значение 5.f
433 Вызывает Execute()
434 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.GammaAngle, PI * 0.5f, 0.01f), TEXT("unexpected gamma angle"))
435 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.BetaAngle, 0.9272f, 0.01f), TEXT("unexpected beta angle"))
436 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.AlphaAngle, 0.6435f, 0.01f), TEXT("unexpected alpha angle"))
437 Возвращает true
```

<a id="sym-728669"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 440 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatArraySum)
```

AST · строки 440–446

```
442 Записывает в Unit.Array значение {1.1f, 2.2f, 3.3f}
443 Вызывает Execute()
444 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Sum, 6.6f, 0.01f), TEXT("unexpected sum"))
445 Возвращает true
```

<a id="sym-728670"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathFloatTests.cpp, строка 448 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathFloatArrayAverage)
```

AST · строки 448–454

```
450 Записывает в Unit.Array значение { 1.1f, 2.2f, 3.3f }
451 Вызывает Execute()
452 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Average, 2.2f, 0.01f), TEXT("unexpected average"))
453 Возвращает true
```

<a id="sym-728671"></a>

## FRigVMFunction_MathIntMake_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 12 · function

```
FRigVMFunction_MathIntMake_Execute()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-728672"></a>

## FRigVMFunction_MathIntMake::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 16 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathIntMake::GetUpgradeInfo() const
```

AST · строки 16–19

```
18 Возвращает FRigVMStructUpgradeInfo::MakeFromStructToFactory(StaticStruct(), FRigVMDispatch_Constant::StaticStruct())
```

<a id="sym-728673"></a>

## FRigVMFunction_MathIntAdd_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 21 · function

```
FRigVMFunction_MathIntAdd_Execute()
```

AST · строки 21–24

```
23 Записывает в Result значение A + B
```

<a id="sym-728674"></a>

## FRigVMFunction_MathIntSub_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 26 · function

```
FRigVMFunction_MathIntSub_Execute()
```

AST · строки 26–29

```
28 Записывает в Result значение A - B
```

<a id="sym-728675"></a>

## FRigVMFunction_MathIntMul_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 31 · function

```
FRigVMFunction_MathIntMul_Execute()
```

AST · строки 31–34

```
33 Записывает в Result значение A * B
```

<a id="sym-728676"></a>

## FRigVMFunction_MathIntDiv_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 36 · function

```
FRigVMFunction_MathIntDiv_Execute()
```

AST · строки 36–45

```
38 Если (B == 0)
40   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("B is 0"))
41   Записывает в Result значение 0
42   Завершает вызов без значения
44 Записывает в Result значение A / B
```

<a id="sym-728677"></a>

## FRigVMFunction_MathIntMod_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 47 · function

```
FRigVMFunction_MathIntMod_Execute()
```

AST · строки 47–56

```
49 Если (B <= 0)
51   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("B needs to be greater than 0"))
52   Записывает в Result значение 0
53   Завершает вызов без значения
55 Записывает в Result значение A % B
```

<a id="sym-728678"></a>

## FRigVMFunction_MathIntMin_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 58 · function

```
FRigVMFunction_MathIntMin_Execute()
```

AST · строки 58–61

```
60 Записывает в Result значение FMath::Min<int32>(A, B)
```

<a id="sym-728679"></a>

## FRigVMFunction_MathIntMax_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 63 · function

```
FRigVMFunction_MathIntMax_Execute()
```

AST · строки 63–66

```
65 Записывает в Result значение FMath::Max<int32>(A, B)
```

<a id="sym-728680"></a>

## FRigVMFunction_MathIntPow_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 68 · function

```
FRigVMFunction_MathIntPow_Execute()
```

AST · строки 68–101

```
70 Если (B >= 0)
73   Записывает в Result значение 1
74   Объявляет — int32 P = A;
75   Объявляет — uint32 N = static_cast<uint32>(B);
76   Цикл — for (;;)
78     Если (N & 1)
81       Записывает в Result значение P * Result
83     Обновляет N операцией >>= с 1
84     Если (N == 0)
86       Выходит из ближайшего цикла или switch — break;
88     Записывает в P значение P * P
91 Иначе
91   Если (FMath::Abs(A) > 1)
94     Записывает в Result значение 0
96   Иначе
99     Записывает в Result значение A == 0 ? std::numeric_limits<int32>::max() : 1
```

<a id="sym-728681"></a>

## FRigVMFunction_MathIntNegate_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 104 · function

```
FRigVMFunction_MathIntNegate_Execute()
```

AST · строки 104–107

```
106 Записывает в Result значение -Value
```

<a id="sym-728682"></a>

## FRigVMFunction_MathIntAbs_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 109 · function

```
FRigVMFunction_MathIntAbs_Execute()
```

AST · строки 109–112

```
111 Записывает в Result значение FMath::Abs(Value)
```

<a id="sym-728683"></a>

## FRigVMFunction_MathIntToFloat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 114 · function

```
FRigVMFunction_MathIntToFloat_Execute()
```

AST · строки 114–117

```
116 Записывает в Result значение static_cast<float>(Value)
```

<a id="sym-728684"></a>

## FRigVMFunction_MathIntToDouble_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 119 · function

```
FRigVMFunction_MathIntToDouble_Execute()
```

AST · строки 119–122

```
121 Записывает в Result значение static_cast<double>(Value)
```

<a id="sym-728685"></a>

## FRigVMFunction_MathIntSign_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 124 · function

```
FRigVMFunction_MathIntSign_Execute()
```

AST · строки 124–127

```
126 Записывает в Result значение Value < 0 ? -1 : 1
```

<a id="sym-728686"></a>

## FRigVMFunction_MathIntClamp_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 129 · function

```
FRigVMFunction_MathIntClamp_Execute()
```

AST · строки 129–132

```
131 Записывает в Result значение FMath::Clamp<int32>(Value, Minimum, Maximum)
```

<a id="sym-728687"></a>

## FRigVMFunction_MathIntEquals_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 134 · function

```
FRigVMFunction_MathIntEquals_Execute()
```

AST · строки 134–137

```
136 Записывает в Result значение A == B
```

<a id="sym-728688"></a>

## FRigVMFunction_MathIntEquals::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 139 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathIntEquals::GetUpgradeInfo() const
```

AST · строки 139–142

```
141 Возвращает FRigVMStructUpgradeInfo::MakeFromStructToFactory(StaticStruct(), FRigVMDispatch_CoreEquals::StaticStruct())
```

<a id="sym-728689"></a>

## FRigVMFunction_MathIntNotEquals_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 144 · function

```
FRigVMFunction_MathIntNotEquals_Execute()
```

AST · строки 144–147

```
146 Записывает в Result значение A != B
```

<a id="sym-728690"></a>

## FRigVMFunction_MathIntNotEquals::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 149 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathIntNotEquals::GetUpgradeInfo() const
```

AST · строки 149–152

```
151 Возвращает FRigVMStructUpgradeInfo::MakeFromStructToFactory(StaticStruct(), FRigVMDispatch_CoreNotEquals::StaticStruct())
```

<a id="sym-728691"></a>

## FRigVMFunction_MathIntGreater_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 154 · function

```
FRigVMFunction_MathIntGreater_Execute()
```

AST · строки 154–157

```
156 Записывает в Result значение A > B
```

<a id="sym-728692"></a>

## FRigVMFunction_MathIntLess_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 159 · function

```
FRigVMFunction_MathIntLess_Execute()
```

AST · строки 159–162

```
161 Записывает в Result значение A < B
```

<a id="sym-728693"></a>

## FRigVMFunction_MathIntGreaterEqual_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 164 · function

```
FRigVMFunction_MathIntGreaterEqual_Execute()
```

AST · строки 164–167

```
166 Записывает в Result значение A >= B
```

<a id="sym-728694"></a>

## FRigVMFunction_MathIntLessEqual_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 169 · function

```
FRigVMFunction_MathIntLessEqual_Execute()
```

AST · строки 169–172

```
171 Записывает в Result значение A <= B
```

<a id="sym-728695"></a>

## FRigVMFunction_MathIntArraySum_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 174 · function

```
FRigVMFunction_MathIntArraySum_Execute()
```

AST · строки 174–181

```
176 Записывает в Sum значение 0
177 Перебор — for (int32 Value : Array)
179   Обновляет Sum операцией += с Value
```

<a id="sym-728696"></a>

## FRigVMFunction_MathIntArrayAverage_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 183 · function

```
FRigVMFunction_MathIntArrayAverage_Execute()
```

AST · строки 183–198

```
185 Записывает в Average значение 0
186 Если (!Array.IsEmpty())
188   Перебор — for (int32 Value : Array)
190     Обновляет Average операцией += с Value
192   Записывает в Average значение Average / Array.Num()
194 Иначе
196   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("Array is empty"))
```

<a id="sym-728697"></a>

## FRigVMFunction_MathIntToString_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 200 · function

```
FRigVMFunction_MathIntToString_Execute()
```

AST · строки 200–211

```
202 Записывает в Result значение FString::FromInt(Number)
203 Если (Number >= 0)
205   Цикл с условием — while(Result.Len() < FMath::Min<int32>(8, PaddedSize))
207     Объявляет — static const FString Zero = FString::FromInt(0);
208     Записывает в Result значение Zero + Result
```

<a id="sym-728698"></a>

## FRigVMFunction_MathIntToName_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 213 · function

```
FRigVMFunction_MathIntToName_Execute()
```

AST · строки 213–218

```
215 Объявляет — FString String;
216 Вызывает FRigVMFunction_MathIntToString::StaticExecute(ExecuteContext, Number, PaddedSize, String)
217 Записывает в Result значение *String
```

<a id="sym-728699"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathInt.cpp, строка 220 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathIntToName)
```

AST · строки 220–227

```
222 Записывает в Unit.Number значение 13
223 Записывает в Unit.PaddedSize значение 5
224 Вызывает Execute()
225 Вызывает AddErrorIfFalse(Unit.Result == TEXT("00013"), TEXT("unexpected result"))
226 Возвращает true
```

<a id="sym-728700"></a>

## FRigVMFunction_MathMatrixFromTransform_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathMatrix.cpp, строка 8 · function

```
FRigVMFunction_MathMatrixFromTransform_Execute()
```

AST · строки 8–11

```
10 Записывает в Result значение Transform.ToMatrixWithScale()
```

<a id="sym-728701"></a>

## FRigVMFunction_MathMatrixFromTransform::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathMatrix.cpp, строка 13 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathMatrixFromTransform::GetUpgradeInfo() const
```

AST · строки 13–21

```
15 Объявляет — FRigVMFunction_MathMatrixFromTransformV2 NewNode;
16 Записывает в NewNode.Value значение Transform
18 Объявляет — FRigVMStructUpgradeInfo Info(*this, NewNode);
19 Вызывает Info.AddRemappedPin(TEXT("Transform"), TEXT("Value"))
20 Возвращает Info
```

<a id="sym-728702"></a>

## FRigVMFunction_MathMatrixFromTransformV2_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathMatrix.cpp, строка 23 · function

```
FRigVMFunction_MathMatrixFromTransformV2_Execute()
```

AST · строки 23–26

```
25 Записывает в Result значение Value.ToMatrixWithScale()
```

<a id="sym-728703"></a>

## FRigVMFunction_MathMatrixToTransform_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathMatrix.cpp, строка 28 · function

```
FRigVMFunction_MathMatrixToTransform_Execute()
```

Передаёт управление Result.SetFromMatrix с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает Result.SetFromMatrix(Value)
```

<a id="sym-728704"></a>

## FRigVMFunction_MathMatrixFromVectors_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathMatrix.cpp, строка 33 · function

```
FRigVMFunction_MathMatrixFromVectors_Execute()
```

AST · строки 33–37

```
35 Записывает в Result значение FMatrix(X, Y, Z, FVector::ZeroVector)
36 Вызывает Result.SetOrigin(Origin)
```

<a id="sym-728705"></a>

## FRigVMFunction_MathMatrixToVectors_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathMatrix.cpp, строка 39 · function

```
FRigVMFunction_MathMatrixToVectors_Execute()
```

AST · строки 39–45

```
41 Записывает в X значение Value.GetScaledAxis(EAxis::X)
42 Записывает в Y значение Value.GetScaledAxis(EAxis::Y)
43 Записывает в Z значение Value.GetScaledAxis(EAxis::Z)
44 Записывает в Origin значение Value.GetOrigin()
```

<a id="sym-728706"></a>

## FRigVMFunction_MathMatrixMul_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathMatrix.cpp, строка 47 · function

```
FRigVMFunction_MathMatrixMul_Execute()
```

AST · строки 47–50

```
49 Записывает в Result значение A * B
```

<a id="sym-728707"></a>

## FRigVMFunction_MathMatrixInverse_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathMatrix.cpp, строка 52 · function

```
FRigVMFunction_MathMatrixInverse_Execute()
```

AST · строки 52–55

```
54 Записывает в Result значение Value.Inverse()
```

<a id="sym-728708"></a>

## FRigVMFunction_MathQuaternionMake_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 11 · function

```
FRigVMFunction_MathQuaternionMake_Execute()
```

AST · строки 11–14

```
13 Записывает в Result значение FQuat(X, Y, Z, W)
```

<a id="sym-728709"></a>

## FRigVMFunction_MathQuaternionFromAxisAndAngle_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 16 · function

```
FRigVMFunction_MathQuaternionFromAxisAndAngle_Execute()
```

AST · строки 16–25

```
18 Если (Axis.IsNearlyZero())
20   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("Axis is nearly zero"))
21   Записывает в Result значение FQuat::Identity
22   Завершает вызов без значения
24 Записывает в Result значение FQuat(Axis.GetUnsafeNormal(), Angle)
```

<a id="sym-728710"></a>

## FRigVMFunction_MathQuaternionFromEuler_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 27 · function

```
FRigVMFunction_MathQuaternionFromEuler_Execute()
```

AST · строки 27–30

```
29 Записывает в Result значение AnimationCore::QuatFromEuler(Euler, RotationOrder)
```

<a id="sym-728711"></a>

## FRigVMFunction_MathQuaternionFromRotator_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 32 · function

```
FRigVMFunction_MathQuaternionFromRotator_Execute()
```

AST · строки 32–35

```
34 Записывает в Result значение FQuat(Rotator)
```

<a id="sym-728712"></a>

## FRigVMFunction_MathQuaternionFromRotator::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 37 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathQuaternionFromRotator::GetUpgradeInfo() const
```

AST · строки 37–45

```
39 Объявляет — FRigVMFunction_MathQuaternionFromRotatorV2 NewNode;
40 Записывает в NewNode.Value значение Rotator
42 Объявляет — FRigVMStructUpgradeInfo Info(*this, NewNode);
43 Вызывает Info.AddRemappedPin(TEXT("Rotator"), TEXT("Value"))
44 Возвращает Info
```

<a id="sym-728713"></a>

## FRigVMFunction_MathQuaternionFromRotatorV2_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 47 · function

```
FRigVMFunction_MathQuaternionFromRotatorV2_Execute()
```

AST · строки 47–50

```
49 Записывает в Result значение FQuat(Value)
```

<a id="sym-728714"></a>

## FRigVMFunction_MathQuaternionFromTwoVectors_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 52 · function

```
FRigVMFunction_MathQuaternionFromTwoVectors_Execute()
```

AST · строки 52–60

```
54 Если (A.IsNearlyZero() || B.IsNearlyZero())
56   Записывает в Result значение FQuat::Identity
57   Завершает вызов без значения
59 Записывает в Result значение FRigVMMathLibrary::FindQuatBetweenVectors(A, B)
```

<a id="sym-728715"></a>

## FRigVMFunction_MathQuaternionToAxisAndAngle_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 62 · function

```
FRigVMFunction_MathQuaternionToAxisAndAngle_Execute()
```

AST · строки 62–86

```
64 Вызывает Value.GetNormalized().ToAxisAndAngle(Axis, Angle)
65 Если (Axis.IsNearlyZero())
67   Записывает в Axis значение FVector(1.f, 0.f, 0.f)
68   Записывает в Angle значение 0.f
72 Объявляет — float AngleSign = Angle < 0.f ? -1.f : 1.f;
73 Записывает в Angle значение FMath::Abs(Angle)
75 Если (Angle > TWO_PI)
77   Записывает в Angle значение FMath::Fmod(Angle, TWO_PI)
79 Если (Angle > PI)
81   Записывает в Angle значение TWO_PI - Angle
82   Записывает в AngleSign значение -AngleSign
85 Записывает в Angle значение Angle * AngleSign
```

<a id="sym-728716"></a>

## FRigVMFunction_MathQuaternionToVectors_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 88 · function

```
FRigVMFunction_MathQuaternionToVectors_Execute()
```

AST · строки 88–94

```
90 Объявляет — const FQuat Rotation = Value.GetNormalized();
91 Записывает в Forward значение Rotation.GetForwardVector()
92 Записывает в Right значение Rotation.GetRightVector()
93 Записывает в Up значение Rotation.GetUpVector()
```

<a id="sym-728717"></a>

## FRigVMFunction_MathQuaternionScale_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 96 · function

```
FRigVMFunction_MathQuaternionScale_Execute()
```

AST · строки 96–102

```
98 Объявляет — FVector Axis = FVector::ZeroVector;
99 Объявляет — float Angle = 0.f;
100 Вызывает Value.ToAxisAndAngle(Axis, Angle)
101 Записывает в Value значение FQuat(Axis, Angle * Scale)
```

<a id="sym-728718"></a>

## FRigVMFunction_MathQuaternionScale::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 104 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathQuaternionScale::GetUpgradeInfo() const
```

AST · строки 104–114

```
106 Объявляет — FRigVMFunction_MathQuaternionScaleV2 NewNode;
107 Записывает в NewNode.Value значение Value
108 Записывает в NewNode.Factor значение Scale
110 Объявляет — FRigVMStructUpgradeInfo Info(*this, NewNode);
111 Вызывает Info.AddRemappedPin(TEXT("Scale"), TEXT("Factor"))
112 Вызывает Info.AddRemappedPin(TEXT("Value"), TEXT("Result"), false, true)
113 Возвращает Info
```

<a id="sym-728719"></a>

## FRigVMFunction_MathQuaternionScaleV2_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 116 · function

```
FRigVMFunction_MathQuaternionScaleV2_Execute()
```

AST · строки 116–122

```
118 Объявляет — FVector Axis = FVector::ZeroVector;
119 Объявляет — float Angle = 0.f;
120 Вызывает Value.ToAxisAndAngle(Axis, Angle)
121 Записывает в Result значение FQuat(Axis, Angle * Factor)
```

<a id="sym-728720"></a>

## FRigVMFunction_MathQuaternionToEuler_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 124 · function

```
FRigVMFunction_MathQuaternionToEuler_Execute()
```

AST · строки 124–127

```
126 Записывает в Result значение AnimationCore::EulerFromQuat(Value, RotationOrder)
```

<a id="sym-728721"></a>

## FRigVMFunction_MathQuaternionToRotator_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 129 · function

```
FRigVMFunction_MathQuaternionToRotator_Execute()
```

AST · строки 129–132

```
131 Записывает в Result значение Value.Rotator()
```

<a id="sym-728722"></a>

## FRigVMFunction_MathQuaternionMul_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 134 · function

```
FRigVMFunction_MathQuaternionMul_Execute()
```

AST · строки 134–137

```
136 Записывает в Result значение A * B
```

<a id="sym-728723"></a>

## FRigVMFunction_MathQuaternionInverse_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 139 · function

```
FRigVMFunction_MathQuaternionInverse_Execute()
```

AST · строки 139–142

```
141 Записывает в Result значение Value.Inverse()
```

<a id="sym-728724"></a>

## FRigVMFunction_MathQuaternionSlerp_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 144 · function

```
FRigVMFunction_MathQuaternionSlerp_Execute()
```

AST · строки 144–147

```
146 Записывает в Result значение FQuat::Slerp(A, B, T)
```

<a id="sym-728725"></a>

## FRigVMFunction_MathQuaternionEquals_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 149 · function

```
FRigVMFunction_MathQuaternionEquals_Execute()
```

AST · строки 149–152

```
151 Записывает в Result значение A == B
```

<a id="sym-728726"></a>

## FRigVMFunction_MathQuaternionEquals::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 154 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathQuaternionEquals::GetUpgradeInfo() const
```

AST · строки 154–157

```
156 Возвращает FRigVMStructUpgradeInfo::MakeFromStructToFactory(StaticStruct(), FRigVMDispatch_CoreEquals::StaticStruct())
```

<a id="sym-728727"></a>

## FRigVMFunction_MathQuaternionNotEquals_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 159 · function

```
FRigVMFunction_MathQuaternionNotEquals_Execute()
```

AST · строки 159–162

```
161 Записывает в Result значение A != B
```

<a id="sym-728728"></a>

## FRigVMFunction_MathQuaternionNotEquals::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 164 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathQuaternionNotEquals::GetUpgradeInfo() const
```

AST · строки 164–167

```
166 Возвращает FRigVMStructUpgradeInfo::MakeFromStructToFactory(StaticStruct(), FRigVMDispatch_CoreNotEquals::StaticStruct())
```

<a id="sym-728729"></a>

## FRigVMFunction_MathQuaternionSelectBool_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 169 · function

```
FRigVMFunction_MathQuaternionSelectBool_Execute()
```

AST · строки 169–172

```
171 Записывает в Result значение Condition ? IfTrue : IfFalse
```

<a id="sym-728730"></a>

## FRigVMFunction_MathQuaternionSelectBool::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 174 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathQuaternionSelectBool::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–178

```
177 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-728731"></a>

## FRigVMFunction_MathQuaternionDot_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 180 · function

```
FRigVMFunction_MathQuaternionDot_Execute()
```

AST · строки 180–183

```
182 Записывает в Result значение static_cast<float>(A | B)
```

<a id="sym-728732"></a>

## FRigVMFunction_MathQuaternionUnit_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 185 · function

```
FRigVMFunction_MathQuaternionUnit_Execute()
```

AST · строки 185–188

```
187 Записывает в Result значение Value.GetNormalized()
```

<a id="sym-728733"></a>

## FRigVMFunction_MathQuaternionRotateVector_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 190 · function

```
FRigVMFunction_MathQuaternionRotateVector_Execute()
```

AST · строки 190–193

```
192 Записывает в Result значение Transform.RotateVector(Vector)
```

<a id="sym-728734"></a>

## FRigVMFunction_MathQuaternionGetAxis_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 195 · function

```
FRigVMFunction_MathQuaternionGetAxis_Execute()
```

AST · строки 195–216

```
197 Выбор ветви — switch (Axis)
199   Ветка default
200   Ветка EAxis::X
202     Записывает в Result значение Quaternion.GetAxisX()
203     Выходит из ближайшего цикла или switch — break;
205   Ветка EAxis::Y
207     Записывает в Result значение Quaternion.GetAxisY()
208     Выходит из ближайшего цикла или switch — break;
210   Ветка EAxis::Z
212     Записывает в Result значение Quaternion.GetAxisZ()
213     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-728735"></a>

## FRigVMFunction_MathQuaternionSwingTwist_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 219 · function

```
FRigVMFunction_MathQuaternionSwingTwist_Execute()
```

AST · строки 219–229

```
221 Если (TwistAxis.IsNearlyZero())
223   Записывает в Swing значение Twist = FQuat::Identity
224   Завершает вызов без значения
227 Объявляет — FVector NormalizedAxis = TwistAxis.GetSafeNormal();
228 Вызывает Input.ToSwingTwist(NormalizedAxis, Swing, Twist)
```

<a id="sym-728736"></a>

## FRigVMFunction_MathQuaternionRotationOrder_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 231 · function

```
FRigVMFunction_MathQuaternionRotationOrder_Execute()
```

AST · строки 231–233

```
232 Пустое тело функции.
```

<a id="sym-728737"></a>

## FRigVMFunction_MathQuaternionMakeRelative_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 235 · function

```
FRigVMFunction_MathQuaternionMakeRelative_Execute()
```

AST · строки 235–239

```
237 Записывает в Local значение Parent.Inverse() * Global
238 Вызывает Local.Normalize()
```

<a id="sym-728738"></a>

## FRigVMFunction_MathQuaternionMakeAbsolute_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 241 · function

```
FRigVMFunction_MathQuaternionMakeAbsolute_Execute()
```

AST · строки 241–245

```
243 Записывает в Global значение Parent * Local
244 Вызывает Global.Normalize()
```

<a id="sym-728739"></a>

## FRigVMFunction_MathQuaternionMirrorTransform_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 247 · function

```
FRigVMFunction_MathQuaternionMirrorTransform_Execute()
```

AST · строки 247–253

```
249 Объявляет — FTransform Transform = FTransform::Identity;
250 Вызывает Transform.SetRotation(Value)
251 Вызывает FRigVMFunction_MathTransformMirrorTransform::StaticExecute(ExecuteContext, Transform, MirrorAxis, AxisToFlip, CentralTransform, Transform)
252 Записывает в Result значение Transform.GetRotation()
```

<a id="sym-728740"></a>

## FRigVMFunction_MathQuaternionFromXVector_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternion.cpp, строка 255 · function

```
FRigVMFunction_MathQuaternionFromXVector_Execute()
```

AST · строки 255–258

```
257 Записывает в Result значение Value.ToOrientationQuat()
```

<a id="sym-728741"></a>

## FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 11 · function

```
bool FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(float A,float B,float Tolerance=0.001f)
```

Возвращает результат FMath::IsNearlyEqual с аргументами A, B, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает FMath::IsNearlyEqual(A, B, Tolerance)
```

<a id="sym-728742"></a>

## FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 16 · function

```
bool FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(const FVector & A,const FVector & B,double Tolerance=0.001)
```

AST · строки 16–21

```
18 Возвращает FMath::IsNearlyEqual(A.X, B.X, Tolerance) && FMath::IsNearlyEqual(A.Y, B.Y, Tolerance) && FMath::IsNearlyEqual(A.Z, B.Z, Tolerance)
```

<a id="sym-728743"></a>

## FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 23 · function

```
bool FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(const FQuat & A,const FQuat & B,double Tolerance=0.001)
```

AST · строки 23–29

```
25 Возвращает FMath::IsNearlyEqual(A.X, B.X, Tolerance) && FMath::IsNearlyEqual(A.Y, B.Y, Tolerance) && FMath::IsNearlyEqual(A.Z, B.Z, Tolerance) && FMath::IsNearlyEqual(A.W, B.W, Tolerance)
```

<a id="sym-728744"></a>

## FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 31 · function

```
bool FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(const FRotator & A,const FRotator & B,double Tolerance=0.001)
```

AST · строки 31–36

```
33 Возвращает FMath::IsNearlyEqual(A.Yaw, B.Yaw, Tolerance) && FMath::IsNearlyEqual(A.Roll, B.Roll, Tolerance) && FMath::IsNearlyEqual(A.Pitch, B.Pitch, Tolerance)
```

<a id="sym-728745"></a>

## FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 38 · function

```
bool FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(const FQuat & A,const FVector & B,double Tolerance=0.001)
```

AST · строки 38–42

```
40 Объявляет — const FVector Euler = A.Euler();
41 Возвращает IsNearlyEqual(Euler, B, Tolerance)
```

<a id="sym-728746"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 45 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathQuaternionFromAxisAndAngle)
```

AST · строки 45–52

```
47 Записывает в Unit.Axis значение FVector(3.f, 0.f, 0.f)
48 Записывает в Unit.Angle значение HALF_PI
49 Вызывает Execute()
50 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Unit.Result, FVector(-90.f, 0.f, 0.f)), TEXT("unexpected result"))
51 Возвращает true
```

<a id="sym-728747"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 54 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathQuaternionFromEuler)
```

AST · строки 54–65

```
56 Записывает в Unit.Euler значение FVector(30.f, 20.f, 10.f)
57 Вызывает Execute()
58 Объявляет — FVector Euler = AnimationCore::EulerFromQuat(Unit.Result, Unit.RotationOrder);
59 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Euler, FVector(30.f, 20.f, 10.f)), TEXT("unexpected result"))
60 Записывает в Unit.RotationOrder значение EEulerRotationOrder::YZX
61 Вызывает Execute()
62 Записывает в Euler значение AnimationCore::EulerFromQuat(Unit.Result, Unit.RotationOrder)
63 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Euler, FVector(30.f, 20.f, 10.f)), TEXT("unexpected result"))
64 Возвращает true
```

<a id="sym-728748"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 67 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathQuaternionFromRotator)
```

AST · строки 67–73

```
69 Записывает в Unit.Rotator значение FRotator(30.f, 20.f, 10.f)
70 Вызывает Execute()
71 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Unit.Result, FVector(10.f, 30.f, 20.f)), TEXT("unexpected result"))
72 Возвращает true
```

<a id="sym-728749"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 75 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathQuaternionFromTwoVectors)
```

AST · строки 75–82

```
77 Записывает в Unit.A значение FVector(0.f, 0.f, 2.f)
78 Записывает в Unit.B значение FVector(0.f, 4.f, 0.f)
79 Вызывает Execute()
80 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Unit.Result, FVector(90, 0.f, 0.f)), TEXT("unexpected result"))
81 Возвращает true
```

<a id="sym-728750"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 84 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathQuaternionToAxisAndAngle)
```

AST · строки 84–91

```
86 Записывает в Unit.Value значение FQuat::MakeFromEuler(FVector(-90.f, 0.f, 0.f))
87 Вызывает Execute()
88 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Unit.Axis, FVector(1.f, 0.f, 0.f)), TEXT("unexpected result"))
89 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Unit.Angle, HALF_PI), TEXT("unexpected result"))
90 Возвращает true
```

<a id="sym-728751"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 93 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathQuaternionToEuler)
```

AST · строки 93–103

```
95 Записывает в Unit.Value значение AnimationCore::QuatFromEuler(FVector(10.f, 20.f, 30.f), Unit.RotationOrder)
96 Вызывает Execute()
97 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Unit.Result, FVector(10.f, 20.f, 30.f)), TEXT("unexpected result"))
98 Записывает в Unit.RotationOrder значение EEulerRotationOrder::YZX
99 Записывает в Unit.Value значение AnimationCore::QuatFromEuler(FVector(10.f, 20.f, 30.f), Unit.RotationOrder)
100 Вызывает Execute()
101 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Unit.Result, FVector(10.f, 20.f, 30.f)), TEXT("unexpected result"))
102 Возвращает true
```

<a id="sym-728752"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 105 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathQuaternionToRotator)
```

AST · строки 105–111

```
107 Записывает в Unit.Value значение FQuat::MakeFromEuler(FVector(10.f, 30.f, 20.f))
108 Вызывает Execute()
109 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Unit.Result, FRotator(30.f, 20.f, 10.f)), TEXT("unexpected result"))
110 Возвращает true
```

<a id="sym-728753"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 113 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathQuaternionMul)
```

AST · строки 113–120

```
115 Записывает в Unit.A значение FQuat::MakeFromEuler(FVector(90.f, 0.f, 0.f))
116 Записывает в Unit.B значение FQuat::MakeFromEuler(FVector(0.f, 90.f, 0.f))
117 Вызывает Execute()
118 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Unit.Result, FVector(90.f, 0.f, 90.f)), TEXT("unexpected result"))
119 Возвращает true
```

<a id="sym-728754"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 122 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathQuaternionInverse)
```

AST · строки 122–128

```
124 Записывает в Unit.Value значение FQuat::MakeFromEuler(FVector(90.f, 0.f, 0.f))
125 Вызывает Execute()
126 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Unit.Result, FVector(-90.f, 0.f, 0.f)), TEXT("unexpected result"))
127 Возвращает true
```

<a id="sym-728755"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 130 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathQuaternionSlerp)
```

AST · строки 130–138

```
132 Записывает в Unit.A значение FQuat::MakeFromEuler(FVector(60.f, 0.f, 0.f))
133 Записывает в Unit.B значение FQuat::MakeFromEuler(FVector(20.f, 0.f, 0.f))
134 Записывает в Unit.T значение 0.5f
135 Вызывает Execute()
136 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Unit.Result, FVector(40.f, 0.f, 0.f)), TEXT("unexpected result"))
137 Возвращает true
```

<a id="sym-728756"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 140 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathQuaternionEquals)
```

AST · строки 140–150

```
142 Записывает в Unit.A значение FQuat(1.f, 0.f, 0.f, 0.f)
143 Записывает в Unit.B значение FQuat(1.f, 0.f, 0.f, 0.f)
144 Вызывает Execute()
145 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
146 Записывает в Unit.B значение FQuat(1.f, 1.f, 0.f, 0.f)
147 Вызывает Execute()
148 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
149 Возвращает true
```

<a id="sym-728757"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 152 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathQuaternionNotEquals)
```

AST · строки 152–162

```
154 Записывает в Unit.A значение FQuat(1.f, 0.f, 0.f, 0.f)
155 Записывает в Unit.B значение FQuat(1.f, 0.f, 0.f, 0.f)
156 Вызывает Execute()
157 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
158 Записывает в Unit.B значение FQuat(1.f, 1.f, 0.f, 0.f)
159 Вызывает Execute()
160 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
161 Возвращает true
```

<a id="sym-728758"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 164 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathQuaternionSelectBool)
```

AST · строки 164–175

```
166 Записывает в Unit.Condition значение false
167 Записывает в Unit.IfTrue значение FQuat(1.f, 0.f, 0.f, 0.f)
168 Записывает в Unit.IfFalse значение FQuat(1.f, 1.f, 0.f, 0.f)
169 Вызывает Execute()
170 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Unit.Result, FQuat(1.f, 1.f, 0.f, 0.f)), TEXT("unexpected result"))
171 Записывает в Unit.Condition значение true
172 Вызывает Execute()
173 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Unit.Result, FQuat(1.f, 0.f, 0.f, 0.f)), TEXT("unexpected result"))
174 Возвращает true
```

<a id="sym-728759"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 177 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathQuaternionDot)
```

AST · строки 177–184

```
179 Записывает в Unit.A значение FQuat(1.f, 2.f, 3.f, 4.f)
180 Записывает в Unit.B значение FQuat(5.f, 6.f, 7.f, 8.f)
181 Вызывает Execute()
182 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Unit.Result, static_cast<float>(Unit.A | Unit.B)), TEXT("unexpected result"))
183 Возвращает true
```

<a id="sym-728760"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 186 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathQuaternionUnit)
```

AST · строки 186–192

```
188 Записывает в Unit.Value значение FQuat(FVector(3.f, 0.f, 0.f), HALF_PI)
189 Вызывает Execute()
190 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Unit.Result, FVector(-143.130096, 0.f, 0.f)), TEXT("unexpected result"))
191 Возвращает true
```

<a id="sym-728761"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 194 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathQuaternionRotateVector)
```

AST · строки 194–201

```
196 Записывает в Unit.Transform значение FQuat(FVector(1.f, 0.f, 0.f), -HALF_PI)
197 Записывает в Unit.Vector значение FVector(0.f, 0.f, 1.f)
198 Вызывает Execute()
199 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Unit.Result, FVector(0.f, 1.f, 0.f)), TEXT("unexpected result"))
200 Возвращает true
```

<a id="sym-728762"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 203 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathQuaternionGetAxis)
```

AST · строки 203–216

```
205 Записывает в Unit.Quaternion значение FQuat::Identity
206 Записывает в Unit.Axis значение EAxis::X
207 Вызывает Execute()
208 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Unit.Result, FVector(1.f, 0.f, 0.f)), TEXT("unexpected result"))
209 Записывает в Unit.Axis значение EAxis::Y
210 Вызывает Execute()
211 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Unit.Result, FVector(0.f, 1.f, 0.f)), TEXT("unexpected result"))
212 Записывает в Unit.Axis значение EAxis::Z
213 Вызывает Execute()
214 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Unit.Result, FVector(0.f, 0.f, 1.f)), TEXT("unexpected result"))
215 Возвращает true
```

<a id="sym-728763"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 218 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathQuaternionMakeRelative)
```

AST · строки 218–232

```
220 Объявляет — FRigVMFunction_MathTransformMakeRelative TransformUnit;
221 Записывает в Unit.Global значение FQuat(FVector(1.f, 0.f, 0.f), -HALF_PI)
222 Записывает в Unit.Parent значение FQuat(FVector(0.2f, 0.8f, 0.f), -HALF_PI).GetNormalized()
224 Вызывает TransformUnit.Global.SetRotation(Unit.Global)
225 Вызывает TransformUnit.Parent.SetRotation(Unit.Parent)
227 Вызывает Unit.Execute()
228 Вызывает TransformUnit.Execute()
230 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Unit.Local, TransformUnit.Local.GetRotation()), TEXT("unexpected result"))
231 Возвращает true
```

<a id="sym-728764"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathQuaternionTests.cpp, строка 234 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathQuaternionMakeAbsolute)
```

AST · строки 234–248

```
236 Объявляет — FRigVMFunction_MathTransformMakeAbsolute TransformUnit;
237 Записывает в Unit.Local значение FQuat(FVector(1.f, 0.f, 0.f), -HALF_PI)
238 Записывает в Unit.Parent значение FQuat(FVector(0.2f, 0.8f, 0.f), -HALF_PI).GetNormalized()
240 Вызывает TransformUnit.Local.SetRotation(Unit.Local)
241 Вызывает TransformUnit.Parent.SetRotation(Unit.Parent)
243 Вызывает Unit.Execute()
244 Вызывает TransformUnit.Execute()
246 Вызывает AddErrorIfFalse(FRigVMFunction_MathQuatTest_Utils::IsNearlyEqual(Unit.Global, TransformUnit.Global.GetRotation()), TEXT("unexpected result"))
247 Возвращает true
```

<a id="sym-728765"></a>

## AddQuatWithWeight

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 12 · function

```
FQuat AddQuatWithWeight(const FQuat & Q,const FQuat & V,float Weight)
```

AST · строки 12–20

```
14 Объявляет — FQuat BlendQuat = V * Weight;
16 Если ((Q | BlendQuat) >= 0.0f)
17   Возвращает Q + BlendQuat
18 Иначе
19   Возвращает Q - BlendQuat
```

<a id="sym-728766"></a>

## SmoothingKernelFunctor::SmoothingKernelFunctor

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 25 · function

```
SmoothingKernelFunctor::SmoothingKernelFunctor(ERBFKernelType InKernelType,float InSigma)
```

AST · строки 25–31

```
29 Инициализирует — : KernelType(InKernelType) , Sigma(InSigma)
31 Пустое тело функции.
```

<a id="sym-728767"></a>

## SmoothingKernelFunctor::operator ()

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 33 · function

```
float SmoothingKernelFunctor::operator ()(float Distance) const
```

AST · строки 33–56

```
35 Объявляет — float Weight = 0.0f;
36 Выбор ветви — switch (KernelType)
38   Ветка ERBFKernelType::Linear
39     Записывает в Weight значение RBFKernel::Linear(Distance, Sigma)
40     Выходит из ближайшего цикла или switch — break;
41   Ветка ERBFKernelType::Gaussian
42     Записывает в Weight значение RBFKernel::Gaussian(Distance, Sigma)
43     Выходит из ближайшего цикла или switch — break;
44   Ветка ERBFKernelType::Exponential
45     Записывает в Weight значение RBFKernel::Exponential(Distance, Sigma)
46     Выходит из ближайшего цикла или switch — break;
47   Ветка ERBFKernelType::Cubic
48     Записывает в Weight значение RBFKernel::Cubic(Distance, Sigma)
49     Выходит из ближайшего цикла или switch — break;
50   Ветка ERBFKernelType::Quintic
51     Записывает в Weight значение RBFKernel::Quintic(Distance, Sigma)
52     Выходит из ближайшего цикла или switch — break;
55 Возвращает Weight
```

<a id="sym-728768"></a>

## FRigVMFunction_MathRBFQuatWeightFunctor::FRigVMFunction_MathRBFQuatWeightFunctor

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 64 · function

```
FRigVMFunction_MathRBFQuatWeightFunctor::FRigVMFunction_MathRBFQuatWeightFunctor(ERBFQuatDistanceType InDistanceType,ERBFKernelType InKernelType,float InSigma,const FVector & InTwistAxis)
```

AST · строки 64–73

```
70 Инициализирует — : DistanceType(InDistanceType) , TwistAxis(InTwistAxis) , SmoothingKernel(InKernelType, InSigma)
73 Пустое тело функции.
```

<a id="sym-728769"></a>

## FRigVMFunction_MathRBFQuatWeightFunctor::operator ()

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 75 · function

```
float FRigVMFunction_MathRBFQuatWeightFunctor::operator ()(const FQuat & A,const FQuat & B) const
```

AST · строки 75–95

```
77 Объявляет — double Distance = 0.0;
78 Выбор ветви — switch (DistanceType)
80   Ветка ERBFQuatDistanceType::Euclidean
81     Записывает в Distance значение RBFDistanceMetric::Euclidean(A, B)
82     Выходит из ближайшего цикла или switch — break;
83   Ветка ERBFQuatDistanceType::ArcLength
84     Записывает в Distance значение RBFDistanceMetric::ArcLength(A, B)
85     Выходит из ближайшего цикла или switch — break;
86   Ветка ERBFQuatDistanceType::SwingAngle
87     Записывает в Distance значение RBFDistanceMetric::SwingAngle(A, B, TwistAxis)
88     Выходит из ближайшего цикла или switch — break;
89   Ветка ERBFQuatDistanceType::TwistAngle
90     Записывает в Distance значение RBFDistanceMetric::TwistAngle(A, B, TwistAxis)
91     Выходит из ближайшего цикла или switch — break;
94 Возвращает SmoothingKernel(static_cast<float>(Distance))
```

<a id="sym-728770"></a>

## FRigVMFunction_MathRBFVectorWeightFunctor::FRigVMFunction_MathRBFVectorWeightFunctor

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 104 · function

```
FRigVMFunction_MathRBFVectorWeightFunctor::FRigVMFunction_MathRBFVectorWeightFunctor(ERBFVectorDistanceType InDistanceType,ERBFKernelType InKernelType,float InSigma)
```

AST · строки 104–111

```
109 Инициализирует — : DistanceType(InDistanceType) , SmoothingKernel(InKernelType, InSigma)
111 Пустое тело функции.
```

<a id="sym-728771"></a>

## FRigVMFunction_MathRBFVectorWeightFunctor::operator ()

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 113 · function

```
float FRigVMFunction_MathRBFVectorWeightFunctor::operator ()(const FVector & A,const FVector & B) const
```

AST · строки 113–130

```
115 Объявляет — double Distance = 0.0;
116 Выбор ветви — switch (DistanceType)
118   Ветка ERBFVectorDistanceType::Euclidean
119     Записывает в Distance значение RBFDistanceMetric::Euclidean(A, B)
120     Выходит из ближайшего цикла или switch — break;
121   Ветка ERBFVectorDistanceType::Manhattan
122     Записывает в Distance значение RBFDistanceMetric::Manhattan(A, B)
123     Выходит из ближайшего цикла или switch — break;
124   Ветка ERBFVectorDistanceType::ArcLength
125     Записывает в Distance значение RBFDistanceMetric::ArcLength(A, B)
126     Выходит из ближайшего цикла или switch — break;
129 Возвращает SmoothingKernel(static_cast<float>(Distance))
```

<a id="sym-728772"></a>

## HashValue

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 136 · function

```
uint64 HashValue(float v)
```

AST · строки 136–143

```
139 Если (v == 0.0f)
140   Возвращает 0ULL
141 Объявляет — const uint64 x = *reinterpret_cast<uint32*>(&v);
142 Возвращает (x << 32ull) | x
```

<a id="sym-728773"></a>

## HashValue

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 145 · function

```
uint64 HashValue(double v)
```

AST · строки 145–151

```
148 Если (v == 0.0f)
149   Возвращает 0ULL
150 Возвращает *reinterpret_cast<uint64*>(&v)
```

<a id="sym-728774"></a>

## HashValues

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 153 · function

```
uint64 HashValues(std::initializer_list<uint64> Values,uint64 Seed)
```

AST · строки 153–176

```
156 Объявляет — const uint64 Magic = 0xc6a4a7935bd1e995ULL;
157 Объявляет — const int Shift = 47;
159 Объявляет — uint64_t Hash = Seed ^ (Values.size() * Magic);
161 Перебор — for (auto V: Values)
163   Обновляет V операцией *= с Magic
164   Обновляет V операцией ^= с V >> Shift
165   Обновляет V операцией *= с Magic
167   Обновляет Hash операцией ^= с V
168   Обновляет Hash операцией *= с Magic
171 Обновляет Hash операцией ^= с Hash >> Shift
172 Обновляет Hash операцией *= с Magic
173 Обновляет Hash операцией ^= с Hash >> Shift
175 Возвращает Hash
```

<a id="sym-728775"></a>

## FRigVMFunction_MathRBFInterpolateQuatBase::GetInterpolatedWeights

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 180 · function

```
void FRigVMFunction_MathRBFInterpolateQuatBase::GetInterpolatedWeights(FRigVMFunction_MathRBFInterpolateQuatWorkData & WorkData,const TArrayView<const T> & Targets,const FQuat & Input,ERBFQuatDistanceType DistanceFunction,ERBFKernelType SmoothingFunction,float SmoothingAngle,bool bNormalizeOutput,FVector TwistAxis,TArray<float> & Weights)
```

AST · строки 180–228

```
192 Объявляет — TArray<FQuat > Quats;
193 Вызывает Quats.Reserve(Targets.Num())
195 Перебор — for (const auto& Target : Targets)
197   Вызывает Quats.Add(Target.Target)
200 Объявляет — FRigVMFunction_MathRBFQuatWeightFunctor WeightFunc( DistanceFunction, SmoothingFunction, FMath::DegreesToRadians(SmoothingAngle), TwistAxis);
203 Если (WorkData.Targets.Num() != Quats.Num())
205   Записывает в WorkData.Targets значение Quats
206   Записывает в WorkData.Hash значение HashTargets(TArrayView<const FQuat>(Quats.GetData(), Quats.Num()))
207   Записывает в WorkData.Interpolator значение TRBFInterpolator<FQuat>(WorkData.Targets, WeightFunc)
208   Записывает в WorkData.bAreTargetsConstant значение true
210 Иначе
210   Если (WorkData.bAreTargetsConstant)
214     Объявляет — uint64 Hash = HashTargets(TArrayView<const FQuat>(Quats.GetData(), Quats.Num()));
215     Если (Hash != WorkData.Hash)
217       Записывает в WorkData.bAreTargetsConstant значение false
221 Если (!WorkData.bAreTargetsConstant)
224   Записывает в WorkData.Interpolator значение TRBFInterpolator<FQuat>(Quats, WeightFunc)
227 Вызывает WorkData.Interpolator.Interpolate(Weights, Input, /*bClip=*/true, bNormalizeOutput)
```

<a id="sym-728776"></a>

## FRigVMFunction_MathRBFInterpolateQuatBase::HashTargets

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 230 · function

```
uint64 FRigVMFunction_MathRBFInterpolateQuatBase::HashTargets(const TArrayView<const FQuat> & Targets)
```

AST · строки 230–238

```
232 Объявляет — uint64 Hash = 0;
233 Перебор — for (const FQuat& T : Targets)
235   Записывает в Hash значение HashValues({ HashValue(T.X), HashValue(T.Y), HashValue(T.Z), HashValue(T.W) }, Hash)
237 Возвращает Hash
```

<a id="sym-728777"></a>

## FRigVMFunction_MathRBFInterpolateVectorBase::GetInterpolatedWeights

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 243 · function

```
void FRigVMFunction_MathRBFInterpolateVectorBase::GetInterpolatedWeights(FRigVMFunction_MathRBFInterpolateVectorWorkData & WorkData,const TArrayView<const T> & Targets,const FVector & Input,ERBFVectorDistanceType DistanceFunction,ERBFKernelType SmoothingFunction,float SmoothingRadius,bool bNormalizeOutput,TArray<float> & Weights)
```

AST · строки 243–289

```
254 Объявляет — TArray<FVector > Vectors;
255 Вызывает Vectors.Reserve(Targets.Num())
257 Перебор — for (const auto& Target : Targets)
259   Вызывает Vectors.Add(Target.Target)
262 Объявляет — FRigVMFunction_MathRBFVectorWeightFunctor WeightFunc( DistanceFunction, SmoothingFunction, SmoothingRadius);
265 Если (WorkData.Targets.Num() != Vectors.Num())
267   Записывает в WorkData.Targets значение Vectors
268   Записывает в WorkData.Hash значение HashTargets(TArrayView<const FVector>(Vectors.GetData(), Vectors.Num()))
269   Записывает в WorkData.Interpolator значение TRBFInterpolator<FVector>(WorkData.Targets, WeightFunc)
271 Иначе
271   Если (WorkData.bAreTargetsConstant)
275     Объявляет — uint64 Hash = HashTargets(TArrayView<const FVector>(Vectors.GetData(), Vectors.Num()));
276     Если (Hash != WorkData.Hash)
278       Записывает в WorkData.bAreTargetsConstant значение false
282 Если (!WorkData.bAreTargetsConstant)
285   Записывает в WorkData.Interpolator значение TRBFInterpolator<FVector>(Vectors, WeightFunc)
288 Вызывает WorkData.Interpolator.Interpolate(Weights, Input, /*bClip=*/true, bNormalizeOutput)
```

<a id="sym-728778"></a>

## FRigVMFunction_MathRBFInterpolateVectorBase::HashTargets

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 291 · function

```
uint64 FRigVMFunction_MathRBFInterpolateVectorBase::HashTargets(const TArrayView<const FVector> & Targets)
```

AST · строки 291–299

```
293 Объявляет — uint64 Hash = 0;
294 Перебор — for (const FVector& T : Targets)
296   Записывает в Hash значение HashValues({ HashValue(T.X), HashValue(T.Y), HashValue(T.Z)}, Hash)
298 Возвращает Hash
```

<a id="sym-728779"></a>

## FRigVMFunction_MathRBFInterpolateQuatFloat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 303 · function

```
FRigVMFunction_MathRBFInterpolateQuatFloat_Execute()
```

AST · строки 303–317

```
305 Объявляет — const TArrayView<const FMathRBFInterpolateQuatFloat_Target> TargetsView(Targets.GetData(), Targets.Num());
306 Объявляет — TArray<float> Weights;
307 Вызывает GetInterpolatedWeights<FMathRBFInterpolateQuatFloat_Target>( WorkData, TargetsView, Input, DistanceFunction, SmoothingFunction, SmoothingAngle, bNormalizeOutput, TwistAxis, Weights)
312 Записывает в Output значение 0.0f
313 Цикл — for (int32 i = 0; i < Targets.Num(); i++)
315   Обновляет Output операцией += с Targets[i].Value * Weights[i]
```

<a id="sym-728780"></a>

## FRigVMFunction_MathRBFInterpolateQuatVector_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 320 · function

```
FRigVMFunction_MathRBFInterpolateQuatVector_Execute()
```

AST · строки 320–334

```
322 Объявляет — const TArrayView<const FMathRBFInterpolateQuatVector_Target> TargetsView(Targets.GetData(), Targets.Num());
323 Объявляет — TArray<float> Weights;
324 Вызывает GetInterpolatedWeights<FMathRBFInterpolateQuatVector_Target>( WorkData, TargetsView, Input, DistanceFunction, SmoothingFunction, SmoothingAngle, bNormalizeOutput, TwistAxis, Weights)
329 Записывает в Output значение FVector::ZeroVector
330 Цикл — for (int32 i = 0; i < Targets.Num(); i++)
332   Обновляет Output операцией += с Targets[i].Value * Weights[i]
```

<a id="sym-728781"></a>

## FRigVMFunction_MathRBFInterpolateQuatColor_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 337 · function

```
FRigVMFunction_MathRBFInterpolateQuatColor_Execute()
```

AST · строки 337–351

```
339 Объявляет — const TArrayView<const FMathRBFInterpolateQuatColor_Target> TargetsView(Targets.GetData(), Targets.Num());
340 Объявляет — TArray<float> Weights;
341 Вызывает GetInterpolatedWeights<FMathRBFInterpolateQuatColor_Target>( WorkData, TargetsView, Input, DistanceFunction, SmoothingFunction, SmoothingAngle, bNormalizeOutput, TwistAxis, Weights)
346 Записывает в Output значение FLinearColor::Transparent
347 Цикл — for (int32 i = 0; i < Targets.Num(); i++)
349   Обновляет Output операцией += с Targets[i].Value * Weights[i]
```

<a id="sym-728782"></a>

## FRigVMFunction_MathRBFInterpolateQuatQuat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 353 · function

```
FRigVMFunction_MathRBFInterpolateQuatQuat_Execute()
```

AST · строки 353–368

```
355 Объявляет — const TArrayView<const FMathRBFInterpolateQuatQuat_Target> TargetsView(Targets.GetData(), Targets.Num());
356 Объявляет — TArray<float> Weights;
357 Вызывает GetInterpolatedWeights<FMathRBFInterpolateQuatQuat_Target>( WorkData, TargetsView, Input, DistanceFunction, SmoothingFunction, SmoothingAngle, bNormalizeOutput, TwistAxis, Weights)
362 Записывает в Output значение FQuat::Identity
363 Цикл — for (int32 i = 0; i < Targets.Num(); i++)
365   Записывает в Output значение AddQuatWithWeight(Output, Targets[i].Value, Weights[i])
367 Вызывает Output.Normalize()
```

<a id="sym-728783"></a>

## FRigVMFunction_MathRBFInterpolateQuatXform_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 371 · function

```
FRigVMFunction_MathRBFInterpolateQuatXform_Execute()
```

AST · строки 371–396

```
373 Объявляет — const TArrayView<const FMathRBFInterpolateQuatXform_Target> TargetsView(Targets.GetData(), Targets.Num());
374 Объявляет — TArray<float> Weights;
375 Вызывает GetInterpolatedWeights<FMathRBFInterpolateQuatXform_Target>( WorkData, TargetsView, Input, DistanceFunction, SmoothingFunction, SmoothingAngle, bNormalizeOutput, TwistAxis, Weights)
380 Объявляет — FVector Scale = FVector::ZeroVector;
381 Объявляет — FVector Translation = FVector::ZeroVector;
382 Объявляет — FQuat Rotation = FQuat::Identity;
384 Цикл — for (int32 i = 0; i < Targets.Num(); i++)
386   Объявляет — const FTransform& Xform = Targets[i].Value;
387   Объявляет — float W = Weights[i];
389   Обновляет Scale операцией += с Xform.GetScale3D() * W
390   Обновляет Translation операцией += с Xform.GetTranslation() * W
391   Записывает в Rotation значение AddQuatWithWeight(Rotation, Xform.GetRotation(), W)
393 Вызывает Rotation.Normalize()
395 Записывает в Output значение FTransform(Rotation, Translation, Scale)
```

<a id="sym-728784"></a>

## FRigVMFunction_MathRBFInterpolateVectorFloat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 399 · function

```
FRigVMFunction_MathRBFInterpolateVectorFloat_Execute()
```

AST · строки 399–413

```
401 Объявляет — const TArrayView<const FMathRBFInterpolateVectorFloat_Target> TargetsView(Targets.GetData(), Targets.Num());
402 Объявляет — TArray<float> Weights;
403 Вызывает GetInterpolatedWeights<FMathRBFInterpolateVectorFloat_Target>( WorkData, TargetsView, Input, DistanceFunction, SmoothingFunction, SmoothingRadius, bNormalizeOutput, Weights)
408 Записывает в Output значение 0.0f
409 Цикл — for (int32 i = 0; i < Targets.Num(); i++)
411   Обновляет Output операцией += с Targets[i].Value * Weights[i]
```

<a id="sym-728785"></a>

## FRigVMFunction_MathRBFInterpolateVectorVector_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 416 · function

```
FRigVMFunction_MathRBFInterpolateVectorVector_Execute()
```

AST · строки 416–430

```
418 Объявляет — const TArrayView<const FMathRBFInterpolateVectorVector_Target> TargetsView(Targets.GetData(), Targets.Num());
419 Объявляет — TArray<float> Weights;
420 Вызывает GetInterpolatedWeights<FMathRBFInterpolateVectorVector_Target>( WorkData, TargetsView, Input, DistanceFunction, SmoothingFunction, SmoothingRadius, bNormalizeOutput, Weights)
425 Записывает в Output значение FVector::ZeroVector
426 Цикл — for (int32 i = 0; i < Targets.Num(); i++)
428   Обновляет Output операцией += с Targets[i].Value * Weights[i]
```

<a id="sym-728786"></a>

## FRigVMFunction_MathRBFInterpolateVectorColor_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 433 · function

```
FRigVMFunction_MathRBFInterpolateVectorColor_Execute()
```

AST · строки 433–447

```
435 Объявляет — const TArrayView<const FMathRBFInterpolateVectorColor_Target> TargetsView(Targets.GetData(), Targets.Num());
436 Объявляет — TArray<float> Weights;
437 Вызывает GetInterpolatedWeights<FMathRBFInterpolateVectorColor_Target>( WorkData, TargetsView, Input, DistanceFunction, SmoothingFunction, SmoothingRadius, bNormalizeOutput, Weights)
442 Записывает в Output значение FLinearColor::Transparent
443 Цикл — for (int32 i = 0; i < Targets.Num(); i++)
445   Обновляет Output операцией += с Targets[i].Value * Weights[i]
```

<a id="sym-728787"></a>

## FRigVMFunction_MathRBFInterpolateVectorQuat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 450 · function

```
FRigVMFunction_MathRBFInterpolateVectorQuat_Execute()
```

AST · строки 450–465

```
452 Объявляет — const TArrayView<const FMathRBFInterpolateVectorQuat_Target> TargetsView(Targets.GetData(), Targets.Num());
453 Объявляет — TArray<float> Weights;
454 Вызывает GetInterpolatedWeights<FMathRBFInterpolateVectorQuat_Target>( WorkData, TargetsView, Input, DistanceFunction, SmoothingFunction, SmoothingRadius, bNormalizeOutput, Weights)
459 Записывает в Output значение FQuat::Identity
460 Цикл — for (int32 i = 0; i < Targets.Num(); i++)
462   Записывает в Output значение AddQuatWithWeight(Output, Targets[i].Value, Weights[i])
464 Вызывает Output.Normalize()
```

<a id="sym-728788"></a>

## FRigVMFunction_MathRBFInterpolateVectorXform_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRBFInterpolate.cpp, строка 468 · function

```
FRigVMFunction_MathRBFInterpolateVectorXform_Execute()
```

AST · строки 468–493

```
470 Объявляет — const TArrayView<const FMathRBFInterpolateVectorXform_Target> TargetsView(Targets.GetData(), Targets.Num());
471 Объявляет — TArray<float> Weights;
472 Вызывает GetInterpolatedWeights<FMathRBFInterpolateVectorXform_Target>( WorkData, TargetsView, Input, DistanceFunction, SmoothingFunction, SmoothingRadius, bNormalizeOutput, Weights)
477 Объявляет — FVector Scale = FVector::ZeroVector;
478 Объявляет — FVector Translation = FVector::ZeroVector;
479 Объявляет — FQuat Rotation = FQuat::Identity;
481 Цикл — for (int32 i = 0; i < Targets.Num(); i++)
483   Объявляет — const FTransform& Xform = Targets[i].Value;
484   Объявляет — float W = Weights[i];
486   Обновляет Scale операцией += с Xform.GetScale3D() * W
487   Обновляет Translation операцией += с Xform.GetTranslation() * W
488   Записывает в Rotation значение AddQuatWithWeight(Rotation, Xform.GetRotation(), W)
490 Вызывает Rotation.Normalize()
492 Записывает в Output значение FTransform(Rotation, Translation, Scale)
```

<a id="sym-728789"></a>

## FRigVMFunction_MathRayIntersectRay_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRay.cpp, строка 9 · function

```
FRigVMFunction_MathRayIntersectRay_Execute()
```

AST · строки 9–30

```
11 Объявляет — const FVector DirectionA = A.Direction * 10000.0;
12 Объявляет — const FVector DirectionB = B.Direction * 10000.0;
14 Объявляет — FVector ClosestA, ClosestB;
15 Вызывает FMath::SegmentDistToSegmentSafe( A.Origin - DirectionA, A.Origin + DirectionA, B.Origin - DirectionB, B.Origin + DirectionB, ClosestA, ClosestB)
22 Записывает в Result значение (ClosestA + ClosestB) * 0.5
23 Записывает в Distance значение 0
24 Если (!ClosestA.Equals(ClosestB))
26   Записывает в Distance значение static_cast<float>((ClosestA - ClosestB).Size())
28 Записывает в RatioA значение static_cast<float>(A.GetParameter(ClosestA))
29 Записывает в RatioB значение static_cast<float>(B.GetParameter(ClosestB))
```

<a id="sym-728790"></a>

## FRigVMFunction_MathRayIntersectPlane_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRay.cpp, строка 32 · function

```
FRigVMFunction_MathRayIntersectPlane_Execute()
```

AST · строки 32–49

```
34 Объявляет — const FVector NormalizedPlaneNormal = PlaneNormal.GetSafeNormal(UE_SMALL_NUMBER, FVector::UpVector);
35 Если (FMath::IsNearlyZero(FVector::DotProduct(NormalizedPlaneNormal, Ray.Direction)))
37   Записывает в Result значение FVector::ZeroVector
38   Записывает в Distance значение Ratio = 0.f
39   Завершает вызов без значения
42 Записывает в Ratio значение static_cast<float>(FMath::RayPlaneIntersectionParam(Ray.Origin, Ray.Direction, FPlane(PlanePoint, NormalizedPlaneNormal)))
43 Записывает в Result значение Ray.PointAt(Ratio)
44 Записывает в Distance значение 0
45 Если (!Ray.Origin.Equals(Result))
47   Записывает в Distance значение static_cast<float>((Ray.Origin - Result).Size())
```

<a id="sym-728791"></a>

## FRigVMFunction_MathRayGetAt_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRay.cpp, строка 51 · function

```
FRigVMFunction_MathRayGetAt_Execute()
```

AST · строки 51–54

```
53 Записывает в Result значение Ray.PointAt(Ratio)
```

<a id="sym-728792"></a>

## FRigVMFunction_MathRayTransform_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathRay.cpp, строка 56 · function

```
FRigVMFunction_MathRayTransform_Execute()
```

AST · строки 56–60

```
58 Записывает в Result.Origin значение Transform.TransformPosition(Ray.Origin)
59 Записывает в Result.Direction значение Transform.TransformVector(Ray.Direction)
```

<a id="sym-728793"></a>

## FRigVMFunction_MathTransformMake_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 10 · function

```
FRigVMFunction_MathTransformMake_Execute()
```

AST · строки 10–13

```
12 Записывает в Result значение FTransform(Rotation, Translation, Scale)
```

<a id="sym-728794"></a>

## FRigVMFunction_MathTransformMake::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 15 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathTransformMake::GetUpgradeInfo() const
```

AST · строки 15–26

```
17 Объявляет — FRigVMStructUpgradeInfo Info = FRigVMStructUpgradeInfo::MakeFromStructToFactory( StaticStruct(), FRigVMDispatch_Constant::StaticStruct(), {{TEXT("Result"), TEXT("Value")}} );
22 Вызывает Info.AddRemappedPin(TEXT("Translation"), TEXT("Value.Translation"))
23 Вызывает Info.AddRemappedPin(TEXT("Rotation"), TEXT("Value.Rotation"))
24 Вызывает Info.AddRemappedPin(TEXT("Scale"), TEXT("Value.Scale"))
25 Возвращает Info
```

<a id="sym-728795"></a>

## FRigVMFunction_MathTransformFromEulerTransform_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 28 · function

```
FRigVMFunction_MathTransformFromEulerTransform_Execute()
```

AST · строки 28–31

```
30 Записывает в Result значение EulerTransform.ToFTransform()
```

<a id="sym-728796"></a>

## FRigVMFunction_MathTransformFromEulerTransform::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 33 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathTransformFromEulerTransform::GetUpgradeInfo() const
```

AST · строки 33–41

```
35 Объявляет — FRigVMFunction_MathTransformFromEulerTransformV2 NewNode;
36 Записывает в NewNode.Value значение EulerTransform
38 Объявляет — FRigVMStructUpgradeInfo Info(*this, NewNode);
39 Вызывает Info.AddRemappedPin(TEXT("EulerTransform"), TEXT("Value"))
40 Возвращает Info
```

<a id="sym-728797"></a>

## FRigVMFunction_MathTransformFromEulerTransformV2_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 43 · function

```
FRigVMFunction_MathTransformFromEulerTransformV2_Execute()
```

AST · строки 43–46

```
45 Записывает в Result значение Value.ToFTransform()
```

<a id="sym-728798"></a>

## FRigVMFunction_MathTransformToEulerTransform_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 48 · function

```
FRigVMFunction_MathTransformToEulerTransform_Execute()
```

Передаёт управление Result.FromFTransform с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает Result.FromFTransform(Value)
```

<a id="sym-728799"></a>

## FRigVMFunction_MathTransformToVectors_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 53 · function

```
FRigVMFunction_MathTransformToVectors_Execute()
```

AST · строки 53–59

```
55 Объявляет — const FQuat Rotation = Value.GetRotation().GetNormalized();
56 Записывает в Forward значение Rotation.GetForwardVector()
57 Записывает в Right значение Rotation.GetRightVector()
58 Записывает в Up значение Rotation.GetUpVector()
```

<a id="sym-728800"></a>

## FRigVMFunction_MathTransformMul_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 61 · function

```
FRigVMFunction_MathTransformMul_Execute()
```

AST · строки 61–64

```
63 Записывает в Result значение A * B
```

<a id="sym-728801"></a>

## FRigVMFunction_MathTransformMakeRelative_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 66 · function

```
FRigVMFunction_MathTransformMakeRelative_Execute()
```

AST · строки 66–70

```
68 Записывает в Local значение Global.GetRelativeTransform(Parent)
69 Вызывает Local.NormalizeRotation()
```

<a id="sym-728802"></a>

## FRigVMFunction_MathTransformMakeAbsolute_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 72 · function

```
FRigVMFunction_MathTransformMakeAbsolute_Execute()
```

AST · строки 72–76

```
74 Записывает в Global значение Local * Parent
75 Вызывает Global.NormalizeRotation()
```

<a id="sym-728803"></a>

## FRigVMFunction_MathTransformAccumulateArray::GetUnitLabel

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 78 · function

```
FString FRigVMFunction_MathTransformAccumulateArray::GetUnitLabel() const
```

AST · строки 78–83

```
80 Объявляет — static const FString RelativeLabel = TEXT("Make Transform Array Relative");
81 Объявляет — static const FString AbsoluteLabel = TEXT("Make Transform Array Absolute");
82 Возвращает (TargetSpace == ERigVMTransformSpace::GlobalSpace) ? AbsoluteLabel : RelativeLabel
```

<a id="sym-728804"></a>

## FRigVMFunction_MathTransformAccumulateArray_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 85 · function

```
FRigVMFunction_MathTransformAccumulateArray_Execute()
```

AST · строки 85–138

```
87 Если (Transforms.Num() == 0)
89   Завершает вызов без значения
92 Если (ParentIndices.Num() > 0 && ParentIndices.Num() != Transforms.Num())
94   Вызывает UE_RIGVMSTRUCT_REPORT_ERROR(TEXT("If the indices are specified their num (%d) has to match the transforms (%d)."), ParentIndices.Num(), Transforms.Num())
95   Завершает вызов без значения
98 Если (TargetSpace == ERigVMTransformSpace::LocalSpace)
100   Если (ParentIndices.IsEmpty())
102     Цикл — for(int32 Index=Transforms.Num()-1; Index>=0;Index--)
104       Объявляет — const FTransform& ParentTransform = (Index == 0) ? Root : Transforms[Index - 1];
105       Записывает в Transforms[Index] значение Transforms[Index].GetRelativeTransform(ParentTransform)
108   Иначе
110     Цикл — for(int32 Index=Transforms.Num()-1; Index>=0;Index--)
112       Объявляет — const int32 ParentIndex = ParentIndices[Index];
113       Объявляет — const FTransform& ParentTransform = (ParentIndex == INDEX_NONE || ParentIndex >= Index) ? Root : Transforms[ParentIndex];
114       Записывает в Transforms[Index] значение Transforms[Index].GetRelativeTransform(ParentTransform)
118 Иначе
120   Если (ParentIndices.IsEmpty())
122     Цикл — for(int32 Index=0; Index<Transforms.Num(); Index++)
124       Объявляет — const FTransform& ParentTransform = (Index == 0) ? Root : Transforms[Index - 1];
125       Записывает в Transforms[Index] значение Transforms[Index] * ParentTransform
128   Иначе
130     Цикл — for(int32 Index=0; Index<Transforms.Num(); Index++)
132       Объявляет — const int32 ParentIndex = ParentIndices[Index];
133       Объявляет — const FTransform& ParentTransform = (ParentIndex == INDEX_NONE || ParentIndex >= Index) ? Root : Transforms[ParentIndex];
134       Записывает в Transforms[Index] значение Transforms[Index] * ParentTransform
```

<a id="sym-728805"></a>

## FRigVMFunction_MathTransformInverse_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 140 · function

```
FRigVMFunction_MathTransformInverse_Execute()
```

AST · строки 140–143

```
142 Записывает в Result значение Value.Inverse()
```

<a id="sym-728806"></a>

## FRigVMFunction_MathTransformLerp_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 145 · function

```
FRigVMFunction_MathTransformLerp_Execute()
```

AST · строки 145–148

```
147 Записывает в Result значение FRigVMMathLibrary::LerpTransform(A, B, T)
```

<a id="sym-728807"></a>

## FRigVMFunction_MathTransformSelectBool_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 150 · function

```
FRigVMFunction_MathTransformSelectBool_Execute()
```

AST · строки 150–153

```
152 Записывает в Result значение Condition ? IfTrue : IfFalse
```

<a id="sym-728808"></a>

## FRigVMFunction_MathTransformSelectBool::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 155 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathTransformSelectBool::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–159

```
158 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-728809"></a>

## FRigVMFunction_MathTransformRotateVector_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 161 · function

```
FRigVMFunction_MathTransformRotateVector_Execute()
```

AST · строки 161–164

```
163 Записывает в Result значение Transform.TransformVector(Vector)
```

<a id="sym-728810"></a>

## FRigVMFunction_MathTransformTransformVector_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 166 · function

```
FRigVMFunction_MathTransformTransformVector_Execute()
```

AST · строки 166–169

```
168 Записывает в Result значение Transform.TransformPosition(Location)
```

<a id="sym-728811"></a>

## FRigVMFunction_MathTransformFromSRT_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 171 · function

```
FRigVMFunction_MathTransformFromSRT_Execute()
```

AST · строки 171–177

```
173 Вызывает Transform.SetLocation(Location)
174 Вызывает Transform.SetRotation(AnimationCore::QuatFromEuler(Rotation, RotationOrder))
175 Вызывает Transform.SetScale3D(Scale)
176 Вызывает EulerTransform.FromFTransform(Transform)
```

<a id="sym-728812"></a>

## FRigVMFunction_MathTransformArrayToSRT_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 180 · function

```
FRigVMFunction_MathTransformArrayToSRT_Execute()
```

AST · строки 180–198

```
182 Если (Transforms.Num() == 0)
184   Завершает вызов без значения
187 Вызывает Translations.SetNumUninitialized(Transforms.Num())
188 Вызывает Rotations.SetNumUninitialized(Transforms.Num())
189 Вызывает Scales.SetNumUninitialized(Transforms.Num())
191 Цикл — for (int32 Index = 0; Index < Transforms.Num(); Index++)
193   Записывает в Translations[Index] значение Transforms[Index].GetTranslation()
194   Записывает в Rotations[Index] значение Transforms[Index].GetRotation()
195   Записывает в Scales[Index] значение Transforms[Index].GetScale3D()
```

<a id="sym-728813"></a>

## FRigVMFunction_MathTransformClampSpatially_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 200 · function

```
FRigVMFunction_MathTransformClampSpatially_Execute()
```

AST · строки 200–206

```
202 Объявляет — FVector Position;
203 Вызывает FRigVMFunction_MathVectorClampSpatially::StaticExecute(ExecuteContext, Value.GetTranslation(), Axis, Type, Minimum, Maximum, Space, bDrawDebug, DebugColor, DebugThickness, Position)
204 Записывает в Result значение Value
205 Вызывает Result.SetTranslation(Position)
```

<a id="sym-728814"></a>

## FRigVMFunction_MathTransformMirrorTransform_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransform.cpp, строка 208 · function

```
FRigVMFunction_MathTransformMirrorTransform_Execute()
```

AST · строки 208–218

```
210 Объявляет — FRigVMMirrorSettings MirrorSettings;
211 Записывает в MirrorSettings.MirrorAxis значение MirrorAxis
212 Записывает в MirrorSettings.AxisToFlip значение AxisToFlip
214 Объявляет — FTransform Local = FTransform::Identity;
215 Вызывает FRigVMFunction_MathTransformMakeRelative::StaticExecute(ExecuteContext, Value, CentralTransform, Local)
216 Записывает в Local значение MirrorSettings.MirrorTransform(Local)
217 Вызывает FRigVMFunction_MathTransformMakeAbsolute::StaticExecute(ExecuteContext, Local, CentralTransform, Result)
```

<a id="sym-728815"></a>

## FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransformTests.cpp, строка 9 · function

```
bool FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual(float A,float B,float Tolerance=0.001f)
```

Возвращает результат FMath::IsNearlyEqual с аргументами A, B, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает FMath::IsNearlyEqual(A, B, Tolerance)
```

<a id="sym-728816"></a>

## FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransformTests.cpp, строка 14 · function

```
bool FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual(const FVector & A,const FVector & B,double Tolerance=0.001)
```

AST · строки 14–19

```
16 Возвращает FMath::IsNearlyEqual(A.X, B.X, Tolerance) && FMath::IsNearlyEqual(A.Y, B.Y, Tolerance) && FMath::IsNearlyEqual(A.Z, B.Z, Tolerance)
```

<a id="sym-728817"></a>

## FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransformTests.cpp, строка 21 · function

```
bool FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual(const FQuat & A,const FQuat & B,double Tolerance=0.001)
```

AST · строки 21–27

```
23 Возвращает FMath::IsNearlyEqual(A.X, B.X, Tolerance) && FMath::IsNearlyEqual(A.Y, B.Y, Tolerance) && FMath::IsNearlyEqual(A.Z, B.Z, Tolerance) && FMath::IsNearlyEqual(A.W, B.W, Tolerance)
```

<a id="sym-728818"></a>

## FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransformTests.cpp, строка 29 · function

```
bool FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual(const FRotator & A,const FRotator & B,double Tolerance=0.001)
```

AST · строки 29–34

```
31 Возвращает FMath::IsNearlyEqual(A.Yaw, B.Yaw, Tolerance) && FMath::IsNearlyEqual(A.Roll, B.Roll, Tolerance) && FMath::IsNearlyEqual(A.Pitch, B.Pitch, Tolerance)
```

<a id="sym-728819"></a>

## FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransformTests.cpp, строка 36 · function

```
bool FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual(const FQuat & A,const FVector & B,double Tolerance=0.001)
```

AST · строки 36–40

```
38 Объявляет — FVector Euler = A.Euler();
39 Возвращает IsNearlyEqual(Euler, B, Tolerance)
```

<a id="sym-728820"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransformTests.cpp, строка 43 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathTransformFromEulerTransform)
```

AST · строки 43–51

```
45 Записывает в Unit.EulerTransform значение FEulerTransform(FVector(1.f, 2.f, 3.f), FRotator(10.f, 20.f, 30.f), FVector(4.f, 5.f, 6.f))
46 Вызывает Execute()
47 Вызывает AddErrorIfFalse(FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual(Unit.Result.GetLocation(), FVector(1.f, 2.f, 3.f)), TEXT("unexpected result"))
48 Вызывает AddErrorIfFalse(FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual(Unit.Result.GetRotation(), FVector(30.f, 10.f, 20.f)), TEXT("unexpected result"))
49 Вызывает AddErrorIfFalse(FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual(Unit.Result.GetScale3D(), FVector(4.f, 5.f, 6.f)), TEXT("unexpected result"))
50 Возвращает true
```

<a id="sym-728821"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransformTests.cpp, строка 53 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathTransformToEulerTransform)
```

AST · строки 53–61

```
55 Записывает в Unit.Value значение FTransform(FQuat::MakeFromEuler(FVector(30.f, 10.f, 20.f)), FVector(1.f, 2.f, 3.f), FVector(4.f, 5.f, 6.f))
56 Вызывает Execute()
57 Вызывает AddErrorIfFalse(FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual(Unit.Result.Location, FVector(1.f, 2.f, 3.f)), TEXT("unexpected result"))
58 Вызывает AddErrorIfFalse(FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual(Unit.Result.Rotation, FRotator(10.f, 20.f, 30.f)), TEXT("unexpected result"))
59 Вызывает AddErrorIfFalse(FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual(Unit.Result.Scale, FVector(4.f, 5.f, 6.f)), TEXT("unexpected result"))
60 Возвращает true
```

<a id="sym-728822"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransformTests.cpp, строка 63 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathTransformMul)
```

AST · строки 63–70

```
65 Записывает в Unit.A значение FTransform(FQuat::Identity, FVector(1.f, 2.f, 3.f))
66 Записывает в Unit.B значение FTransform(FQuat::Identity, FVector(4.f, 5.f, 6.f), FVector(3.f, 3.f, 3.f))
67 Вызывает Execute()
68 Вызывает AddErrorIfFalse(FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual(Unit.Result.GetLocation(), FVector(7.f, 11.f, 15.f)), TEXT("unexpected result"))
69 Возвращает true
```

<a id="sym-728823"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransformTests.cpp, строка 72 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathTransformMakeRelative)
```

AST · строки 72–79

```
74 Записывает в Unit.Global значение FTransform(FQuat::Identity, FVector(7.f, 11.f, 15.f))
75 Записывает в Unit.Parent значение FTransform(FQuat::Identity, FVector(4.f, 5.f, 6.f), FVector(3.f, 3.f, 3.f))
76 Вызывает Execute()
77 Вызывает AddErrorIfFalse(FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual(Unit.Local.GetLocation(), FVector(1.f, 2.f, 3.f)), TEXT("unexpected result"))
78 Возвращает true
```

<a id="sym-728824"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransformTests.cpp, строка 81 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathTransformInverse)
```

AST · строки 81–87

```
83 Записывает в Unit.Value значение FTransform(FQuat::Identity, FVector(1.f, 2.f, 3.f))
84 Вызывает Execute()
85 Вызывает AddErrorIfFalse(FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual(Unit.Result.GetLocation(), FVector(-1.f, -2.f, -3.f)), TEXT("unexpected result"))
86 Возвращает true
```

<a id="sym-728825"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransformTests.cpp, строка 89 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathTransformLerp)
```

AST · строки 89–97

```
91 Записывает в Unit.A значение FTransform(FQuat::Identity, FVector(1.f, 2.f, 3.f))
92 Записывает в Unit.B значение FTransform(FQuat::Identity, FVector(4.f, 5.f, 6.f))
93 Записывает в Unit.T значение 0.5f
94 Вызывает Execute()
95 Вызывает AddErrorIfFalse(FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual(Unit.Result.GetLocation(), FVector(2.5f, 3.5f, 4.5f)), TEXT("unexpected result"))
96 Возвращает true
```

<a id="sym-728826"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransformTests.cpp, строка 99 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathTransformSelectBool)
```

AST · строки 99–110

```
101 Записывает в Unit.Condition значение false
102 Записывает в Unit.IfTrue значение FTransform(FQuat::Identity, FVector(1.f, 2.f, 3.f))
103 Записывает в Unit.IfFalse значение FTransform(FQuat::Identity, FVector(4.f, 5.f, 6.f))
104 Вызывает Execute()
105 Вызывает AddErrorIfFalse(FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual(Unit.Result.GetLocation(), FVector(4.f, 5.f, 6.f)), TEXT("unexpected result"))
106 Записывает в Unit.Condition значение true
107 Вызывает Execute()
108 Вызывает AddErrorIfFalse(FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual(Unit.Result.GetLocation(), FVector(1.f, 2.f, 3.f)), TEXT("unexpected result"))
109 Возвращает true
```

<a id="sym-728827"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransformTests.cpp, строка 112 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathTransformRotateVector)
```

AST · строки 112–119

```
114 Записывает в Unit.Transform значение FTransform(FQuat(FVector(1.f, 0.f, 0.f), -HALF_PI), FVector(1.f, 2.f, 3.f))
115 Записывает в Unit.Vector значение FVector(0.f, 0.f, 4.f)
116 Вызывает Execute()
117 Вызывает AddErrorIfFalse(FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual(Unit.Result, FVector(0.f, 4.f, 0.f)), TEXT("unexpected result"))
118 Возвращает true
```

<a id="sym-728828"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransformTests.cpp, строка 121 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathTransformTransformVector)
```

AST · строки 121–128

```
123 Записывает в Unit.Transform значение FTransform(FQuat(FVector(1.f, 0.f, 0.f), -HALF_PI), FVector(1.f, 2.f, 3.f))
124 Записывает в Unit.Location значение FVector(0.f, 0.f, 4.f)
125 Вызывает Execute()
126 Вызывает AddErrorIfFalse(FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual(Unit.Result, FVector(1.f, 6.f, 3.f)), TEXT("unexpected result"))
127 Возвращает true
```

<a id="sym-728829"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathTransformTests.cpp, строка 130 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathTransformArrayToSRT)
```

AST · строки 130–147

```
132 Вызывает Unit.Transforms.SetNumUninitialized(5)
134 Цикл — for (int32 Index = 0; Index < Unit.Transforms.Num(); Index++)
136   Записывает в Unit.Transforms[Index] значение FTransform(FQuat(FVector(1.f, 0.f, 0.f), HALF_PI * float(Index)), FVector(float(Index), 0.f, 0.f))
139 Вызывает Execute()
141 Цикл — for (int32 Index = 0; Index < Unit.Transforms.Num(); Index++)
143   Вызывает AddErrorIfFalse(FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual(Unit.Translations[Index], FVector(float(Index), 0.f, 0.f)), TEXT("unexpected result"))
144   Вызывает AddErrorIfFalse(FRigVMFunction_MathTransformTest_Utils::IsNearlyEqual(Unit.Rotations[Index], FQuat(FVector(1.f, 0.f, 0.f), HALF_PI * float(Index))), TEXT("unexpected result"))
146 Возвращает true
```

<a id="sym-728830"></a>

## FRigVMFunction_MathVectorMake_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 12 · function

```
FRigVMFunction_MathVectorMake_Execute()
```

AST · строки 12–15

```
14 Записывает в Result значение FVector(X, Y, Z)
```

<a id="sym-728831"></a>

## FRigVMFunction_MathVectorMake::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 17 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathVectorMake::GetUpgradeInfo() const
```

AST · строки 17–28

```
19 Объявляет — FRigVMStructUpgradeInfo Info = FRigVMStructUpgradeInfo::MakeFromStructToFactory( StaticStruct(), FRigVMDispatch_Constant::StaticStruct(), {{TEXT("Result"), TEXT("Value")}} );
24 Вызывает Info.AddRemappedPin(TEXT("X"), TEXT("Value.X"))
25 Вызывает Info.AddRemappedPin(TEXT("Y"), TEXT("Value.Y"))
26 Вызывает Info.AddRemappedPin(TEXT("Z"), TEXT("Value.Z"))
27 Возвращает Info
```

<a id="sym-728832"></a>

## FRigVMFunction_MathVectorFromFloat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 30 · function

```
FRigVMFunction_MathVectorFromFloat_Execute()
```

AST · строки 30–33

```
32 Записывает в Result значение FVector(Value, Value, Value)
```

<a id="sym-728833"></a>

## FRigVMFunction_MathVectorFromDouble_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 35 · function

```
FRigVMFunction_MathVectorFromDouble_Execute()
```

AST · строки 35–38

```
37 Записывает в Result значение FVector(Value, Value, Value)
```

<a id="sym-728834"></a>

## FRigVMFunction_MathVectorAdd_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 40 · function

```
FRigVMFunction_MathVectorAdd_Execute()
```

AST · строки 40–43

```
42 Записывает в Result значение A + B
```

<a id="sym-728835"></a>

## FRigVMFunction_MathVectorSub_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 45 · function

```
FRigVMFunction_MathVectorSub_Execute()
```

AST · строки 45–48

```
47 Записывает в Result значение A - B
```

<a id="sym-728836"></a>

## FRigVMFunction_MathVectorMul_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 50 · function

```
FRigVMFunction_MathVectorMul_Execute()
```

AST · строки 50–53

```
52 Записывает в Result значение A * B
```

<a id="sym-728837"></a>

## FRigVMFunction_MathVectorScale_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 55 · function

```
FRigVMFunction_MathVectorScale_Execute()
```

AST · строки 55–58

```
57 Записывает в Result значение Value * Factor
```

<a id="sym-728838"></a>

## FRigVMFunction_MathVectorDiv_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 60 · function

```
FRigVMFunction_MathVectorDiv_Execute()
```

AST · строки 60–80

```
62 Если (FMath::IsNearlyZero(B.X) || FMath::IsNearlyZero(B.Y) || FMath::IsNearlyZero(B.Z))
64   Если (FMath::IsNearlyZero(B.X))
66     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("B.X is nearly 0.f"))
68   Если (FMath::IsNearlyZero(B.Y))
70     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("B.Y is nearly 0.f"))
72   Если (FMath::IsNearlyZero(B.Z))
74     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("B.Z is nearly 0.f"))
76   Записывает в Result значение FVector::ZeroVector
77   Завершает вызов без значения
79 Записывает в Result значение A / B
```

<a id="sym-728839"></a>

## FRigVMFunction_MathVectorMod_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 82 · function

```
FRigVMFunction_MathVectorMod_Execute()
```

AST · строки 82–105

```
84 Если (FMath::IsNearlyZero(B.X) || FMath::IsNearlyZero(B.Y) || FMath::IsNearlyZero(B.Z) || B.X < 0.f || B.Y < 0.f || B.Z < 0.f)
86   Если (FMath::IsNearlyZero(B.X) || B.X < 0.f)
88     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("B.X needs to be greater than 0"))
90   Если (FMath::IsNearlyZero(B.Y) || B.Y < 0.f)
92     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("B.Y needs to be greater than 0"))
94   Если (FMath::IsNearlyZero(B.Z) || B.Z < 0.f)
96     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("B.Z needs to be greater than 0"))
98   Записывает в Result значение FVector::ZeroVector
99   Завершает вызов без значения
102 Записывает в Result.X значение FMath::Fmod(A.X, B.X)
103 Записывает в Result.Y значение FMath::Fmod(A.Y, B.Y)
104 Записывает в Result.Z значение FMath::Fmod(A.Z, B.Z)
```

<a id="sym-728840"></a>

## FRigVMFunction_MathVectorMin_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 107 · function

```
FRigVMFunction_MathVectorMin_Execute()
```

AST · строки 107–112

```
109 Записывает в Result.X значение FMath::Min<double>(A.X, B.X)
110 Записывает в Result.Y значение FMath::Min<double>(A.Y, B.Y)
111 Записывает в Result.Z значение FMath::Min<double>(A.Z, B.Z)
```

<a id="sym-728841"></a>

## FRigVMFunction_MathVectorMax_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 114 · function

```
FRigVMFunction_MathVectorMax_Execute()
```

AST · строки 114–119

```
116 Записывает в Result.X значение FMath::Max<double>(A.X, B.X)
117 Записывает в Result.Y значение FMath::Max<double>(A.Y, B.Y)
118 Записывает в Result.Z значение FMath::Max<double>(A.Z, B.Z)
```

<a id="sym-728842"></a>

## FRigVMFunction_MathVectorNegate_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 121 · function

```
FRigVMFunction_MathVectorNegate_Execute()
```

AST · строки 121–124

```
123 Записывает в Result значение -Value
```

<a id="sym-728843"></a>

## FRigVMFunction_MathVectorAbs_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 126 · function

```
FRigVMFunction_MathVectorAbs_Execute()
```

AST · строки 126–131

```
128 Записывает в Result.X значение FMath::Abs(Value.X)
129 Записывает в Result.Y значение FMath::Abs(Value.Y)
130 Записывает в Result.Z значение FMath::Abs(Value.Z)
```

<a id="sym-728844"></a>

## FRigVMFunction_MathVectorFloor_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 133 · function

```
FRigVMFunction_MathVectorFloor_Execute()
```

AST · строки 133–138

```
135 Записывает в Result.X значение FMath::FloorToFloat(Value.X)
136 Записывает в Result.Y значение FMath::FloorToFloat(Value.Y)
137 Записывает в Result.Z значение FMath::FloorToFloat(Value.Z)
```

<a id="sym-728845"></a>

## FRigVMFunction_MathVectorCeil_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 140 · function

```
FRigVMFunction_MathVectorCeil_Execute()
```

AST · строки 140–145

```
142 Записывает в Result.X значение FMath::CeilToFloat(Value.X)
143 Записывает в Result.Y значение FMath::CeilToFloat(Value.Y)
144 Записывает в Result.Z значение FMath::CeilToFloat(Value.Z)
```

<a id="sym-728846"></a>

## FRigVMFunction_MathVectorRound_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 147 · function

```
FRigVMFunction_MathVectorRound_Execute()
```

AST · строки 147–152

```
149 Записывает в Result.X значение FMath::RoundToFloat(Value.X)
150 Записывает в Result.Y значение FMath::RoundToFloat(Value.Y)
151 Записывает в Result.Z значение FMath::RoundToFloat(Value.Z)
```

<a id="sym-728847"></a>

## FRigVMFunction_MathVectorSign_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 154 · function

```
FRigVMFunction_MathVectorSign_Execute()
```

AST · строки 154–157

```
156 Записывает в Result значение Value.GetSignVector()
```

<a id="sym-728848"></a>

## FRigVMFunction_MathVectorClamp_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 159 · function

```
FRigVMFunction_MathVectorClamp_Execute()
```

AST · строки 159–164

```
161 Записывает в Result.X значение FMath::Clamp<double>(Value.X, Minimum.X, Maximum.X)
162 Записывает в Result.Y значение FMath::Clamp<double>(Value.Y, Minimum.Y, Maximum.Y)
163 Записывает в Result.Z значение FMath::Clamp<double>(Value.Z, Minimum.Z, Maximum.Z)
```

<a id="sym-728849"></a>

## FRigVMFunction_MathVectorLerp_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 166 · function

```
FRigVMFunction_MathVectorLerp_Execute()
```

AST · строки 166–169

```
168 Записывает в Result значение FMath::Lerp<FVector>(A, B, T)
```

<a id="sym-728850"></a>

## FRigVMFunction_MathVectorRemap_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 171 · function

```
FRigVMFunction_MathVectorRemap_Execute()
```

AST · строки 171–200

```
173 Объявляет — FVector Ratio = FVector::ZeroVector;
174 Если (FMath::IsNearlyEqual(SourceMinimum.X, SourceMaximum.X) || FMath::IsNearlyEqual(SourceMinimum.Y, SourceMaximum.Y) || FMath::IsNearlyEqual(SourceMinimum.Z, SourceMaximum.Z))
176   Если (FMath::IsNearlyEqual(SourceMinimum.X, SourceMaximum.X))
178     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("The source minimum and maximum X are the same."))
180   Если (FMath::IsNearlyEqual(SourceMinimum.Y, SourceMaximum.Y))
182     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("The source minimum and maximum Y are the same."))
184   Если (FMath::IsNearlyEqual(SourceMinimum.Z, SourceMaximum.Z))
186     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("The source minimum and maximum Z are the same."))
189 Иначе
191   Записывает в Ratio значение (Value - SourceMinimum) / (SourceMaximum - SourceMinimum)
193 Если (bClamp)
195   Записывает в Ratio.X значение FMath::Clamp<double>(Ratio.X, 0, 1)
196   Записывает в Ratio.Y значение FMath::Clamp<double>(Ratio.Y, 0, 1)
197   Записывает в Ratio.Z значение FMath::Clamp<double>(Ratio.Z, 0, 1)
199 Записывает в Result значение FMath::Lerp<FVector>(TargetMinimum, TargetMaximum, Ratio)
```

<a id="sym-728851"></a>

## FRigVMFunction_MathVectorEquals_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 202 · function

```
FRigVMFunction_MathVectorEquals_Execute()
```

AST · строки 202–205

```
204 Записывает в Result значение A == B
```

<a id="sym-728852"></a>

## FRigVMFunction_MathVectorEquals::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 207 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathVectorEquals::GetUpgradeInfo() const
```

AST · строки 207–210

```
209 Возвращает FRigVMStructUpgradeInfo::MakeFromStructToFactory(StaticStruct(), FRigVMDispatch_CoreEquals::StaticStruct())
```

<a id="sym-728853"></a>

## FRigVMFunction_MathVectorNotEquals_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 212 · function

```
FRigVMFunction_MathVectorNotEquals_Execute()
```

AST · строки 212–215

```
214 Записывает в Result значение A != B
```

<a id="sym-728854"></a>

## FRigVMFunction_MathVectorNotEquals::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 217 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathVectorNotEquals::GetUpgradeInfo() const
```

AST · строки 217–220

```
219 Возвращает FRigVMStructUpgradeInfo::MakeFromStructToFactory(StaticStruct(), FRigVMDispatch_CoreNotEquals::StaticStruct())
```

<a id="sym-728855"></a>

## FRigVMFunction_MathVectorIsNearlyZero_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 222 · function

```
FRigVMFunction_MathVectorIsNearlyZero_Execute()
```

AST · строки 222–229

```
224 Если (Tolerance < 0.f)
226   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("Tolerance is below zero"))
228 Записывает в Result значение Value.IsNearlyZero(FMath::Max<float>(Tolerance, SMALL_NUMBER))
```

<a id="sym-728856"></a>

## FRigVMFunction_MathVectorIsNearlyEqual_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 231 · function

```
FRigVMFunction_MathVectorIsNearlyEqual_Execute()
```

AST · строки 231–238

```
233 Если (Tolerance < 0.f)
235   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("Tolerance is below zero"))
237 Записывает в Result значение (A - B).IsNearlyZero(FMath::Max<float>(Tolerance, SMALL_NUMBER))
```

<a id="sym-728857"></a>

## FRigVMFunction_MathVectorSelectBool_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 240 · function

```
FRigVMFunction_MathVectorSelectBool_Execute()
```

AST · строки 240–243

```
242 Записывает в Result значение Condition ? IfTrue : IfFalse
```

<a id="sym-728858"></a>

## FRigVMFunction_MathVectorSelectBool::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 245 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathVectorSelectBool::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–249

```
248 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-728859"></a>

## FRigVMFunction_MathVectorDeg_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 251 · function

```
FRigVMFunction_MathVectorDeg_Execute()
```

AST · строки 251–254

```
253 Записывает в Result значение FMath::RadiansToDegrees(Value)
```

<a id="sym-728860"></a>

## FRigVMFunction_MathVectorRad_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 256 · function

```
FRigVMFunction_MathVectorRad_Execute()
```

AST · строки 256–259

```
258 Записывает в Result значение FMath::DegreesToRadians(Value)
```

<a id="sym-728861"></a>

## FRigVMFunction_MathVectorLengthSquared_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 261 · function

```
FRigVMFunction_MathVectorLengthSquared_Execute()
```

AST · строки 261–264

```
263 Записывает в Result значение static_cast<float>(Value.SizeSquared())
```

<a id="sym-728862"></a>

## FRigVMFunction_MathVectorLength_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 266 · function

```
FRigVMFunction_MathVectorLength_Execute()
```

AST · строки 266–269

```
268 Записывает в Result значение static_cast<float>(Value.Size())
```

<a id="sym-728863"></a>

## FRigVMFunction_MathVectorDistance_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 271 · function

```
FRigVMFunction_MathVectorDistance_Execute()
```

AST · строки 271–274

```
273 Записывает в Result значение static_cast<float>(FVector::Distance(A, B))
```

<a id="sym-728864"></a>

## FRigVMFunction_MathVectorCross_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 276 · function

```
FRigVMFunction_MathVectorCross_Execute()
```

AST · строки 276–279

```
278 Записывает в Result значение A ^ B
```

<a id="sym-728865"></a>

## FRigVMFunction_MathVectorDot_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 281 · function

```
FRigVMFunction_MathVectorDot_Execute()
```

AST · строки 281–284

```
283 Записывает в Result значение static_cast<float>(A | B)
```

<a id="sym-728866"></a>

## FRigVMFunction_MathVectorUnit_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 286 · function

```
FRigVMFunction_MathVectorUnit_Execute()
```

AST · строки 286–295

```
288 Если (Value.IsNearlyZero())
290   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("Value is nearly zero"))
291   Записывает в Result значение FVector::ZeroVector
292   Завершает вызов без значения
294 Записывает в Result значение Value.GetUnsafeNormal()
```

<a id="sym-728867"></a>

## FRigVMFunction_MathVectorSetLength_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 297 · function

```
FRigVMFunction_MathVectorSetLength_Execute()
```

AST · строки 297–306

```
299 Если (Value.IsNearlyZero())
301   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("Value is nearly zero"))
302   Записывает в Result значение FVector::ZeroVector
303   Завершает вызов без значения
305 Записывает в Result значение Value.GetUnsafeNormal() * Length
```

<a id="sym-728868"></a>

## FRigVMFunction_MathVectorClampLength_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 308 · function

```
FRigVMFunction_MathVectorClampLength_Execute()
```

AST · строки 308–318

```
310 Если (Value.IsNearlyZero())
312   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("Value is nearly zero"))
313   Записывает в Result значение FVector::ZeroVector
314   Завершает вызов без значения
316 Объявляет — float Length = static_cast<float>(Value.Size());
317 Записывает в Result значение Value * FMath::Clamp<float>(Length, MinimumLength, MaximumLength) / Length
```

<a id="sym-728869"></a>

## FRigVMFunction_MathVectorMirror_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 320 · function

```
FRigVMFunction_MathVectorMirror_Execute()
```

AST · строки 320–329

```
322 Если (Normal.IsNearlyZero())
324   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("Normal is nearly zero"))
325   Записывает в Result значение FVector::ZeroVector
326   Завершает вызов без значения
328 Записывает в Result значение Value.MirrorByVector(Normal.GetSafeNormal())
```

<a id="sym-728870"></a>

## FRigVMFunction_MathVectorAngle_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 331 · function

```
FRigVMFunction_MathVectorAngle_Execute()
```

AST · строки 331–347

```
333 Если (A.IsNearlyZero() || B.IsNearlyZero())
335   Если (A.IsNearlyZero())
337     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("A is nearly zero"))
339   Если (B.IsNearlyZero())
341     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("B is nearly zero"))
343   Записывает в Result значение 0.f
344   Завершает вызов без значения
346 Записывает в Result значение static_cast<float>(FRigVMMathLibrary::FindQuatBetweenVectors(A, B).GetAngle())
```

<a id="sym-728871"></a>

## FRigVMFunction_MathVectorParallel_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 349 · function

```
FRigVMFunction_MathVectorParallel_Execute()
```

AST · строки 349–365

```
351 Если (A.IsNearlyZero() || B.IsNearlyZero())
353   Если (A.IsNearlyZero())
355     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("A is nearly zero"))
357   Если (B.IsNearlyZero())
359     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("B is nearly zero"))
361   Записывает в Result значение false
362   Завершает вызов без значения
364 Записывает в Result значение FVector::Parallel(A, B)
```

<a id="sym-728872"></a>

## FRigVMFunction_MathVectorOrthogonal_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 367 · function

```
FRigVMFunction_MathVectorOrthogonal_Execute()
```

AST · строки 367–383

```
369 Если (A.IsNearlyZero() || B.IsNearlyZero())
371   Если (A.IsNearlyZero())
373     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("A is nearly zero"))
375   Если (B.IsNearlyZero())
377     Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("B is nearly zero"))
379   Записывает в Result значение false
380   Завершает вызов без значения
382 Записывает в Result значение FVector::Orthogonal(A, B)
```

<a id="sym-728873"></a>

## FRigVMFunction_MathVectorBezierFourPoint_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 385 · function

```
FRigVMFunction_MathVectorBezierFourPoint_Execute()
```

Передаёт управление FRigVMMathLibrary::FourPointBezier с аргументами Bezier, T, Result, Tangent. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает FRigVMMathLibrary::FourPointBezier(Bezier, T, Result, Tangent)
```

<a id="sym-728874"></a>

## FRigVMFunction_MathVectorBezierFourPoint::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 390 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathVectorBezierFourPoint::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–394

```
393 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-728875"></a>

## FRigVMFunction_MathVectorMakeBezierFourPoint_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 396 · function

```
FRigVMFunction_MathVectorMakeBezierFourPoint_Execute()
```

AST · строки 396–398

```
397 Пустое тело функции.
```

<a id="sym-728876"></a>

## FRigVMFunction_MathVectorMakeBezierFourPoint::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 400 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_MathVectorMakeBezierFourPoint::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–404

```
403 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-728877"></a>

## FRigVMFunction_DrawArrow

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 406 · function

```
void FRigVMFunction_DrawArrow(FRigVMDrawInterface * DrawInterface,const FTransform & ArrowTransform,const FVector & A,const FVector & B,const FVector & C)
```

AST · строки 406–409

```
408 Вызывает DrawInterface->DrawArrow(FTransform(A) * ArrowTransform, B * 0.25f, C * 0.08f, FLinearColor::Yellow, 0.f)
```

<a id="sym-728878"></a>

## FRigVMFunction_DrawPlane

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 411 · function

```
void FRigVMFunction_DrawPlane(FRigVMDrawInterface * DrawInterface,EAxis::Type Axis,float Minimum,float & CurrentMaximum,FTransform & CurrentSpace,FVector Result)
```

AST · строки 411–457

```
413 Объявляет — FVector A, B, Normal;
415 Выбор ветви — switch (Axis)
417   Ветка EAxis::X
419     Записывает в A значение FVector::YAxisVector
420     Записывает в B значение FVector::ZAxisVector
421     Записывает в Normal значение FVector::XAxisVector
422     Выходит из ближайшего цикла или switch — break;
424   Ветка EAxis::Y
426     Записывает в A значение FVector::XAxisVector
427     Записывает в B значение FVector::ZAxisVector
428     Записывает в Normal значение FVector::YAxisVector
429     Выходит из ближайшего цикла или switch — break;
431   Ветка default
433     Записывает в A значение FVector::XAxisVector
434     Записывает в B значение FVector::YAxisVector
435     Записывает в Normal значение FVector::ZAxisVector
436     Выходит из ближайшего цикла или switch — break;
440 Объявляет — const FVector PointOnPlane = FVector::PointPlaneProject(Result, FPlane(CurrentSpace.GetTranslation(), Normal));
441 Объявляет — const double PlaneScale = FMath::Max<double>(10., FVector::Distance(CurrentSpace.GetTranslation(), PointOnPlane)) * 0.525;
443 Объявляет — FTransform PlaneRotation = FTransform::Identity;
444 Вызывает PlaneRotation.SetRotation(FMatrix(A, Normal.Cross(A), Normal, FVector::ZeroVector).ToQuat())
445 Объявляет — const FTransform PlaneTranslation = FTransform((PointOnPlane - CurrentSpace.GetTranslation()) * 0.5);
447 Объявляет — const FTransform MinimumWorldTransform = FTransform(Normal * Minimum) * CurrentSpace * PlaneTranslation;
448 Вызывает DrawInterface->DrawPlane(PlaneRotation * MinimumWorldTransform, FVector2D(PlaneScale, PlaneScale), FLinearColor::Yellow, true, FLinearColor::Yellow, GEngine->ConstraintLimitMaterialPrismatic->GetRenderProxy())
449 Вызывает DrawInterface->DrawArrow(MinimumWorldTransform, Normal * PlaneScale * 0.25f, A * PlaneScale * 0.08f, FLinearColor::Yellow, 0.f)
451 Если (CurrentMaximum > SMALL_NUMBER)
453   Объявляет — const FTransform MaximumWorldTransform = FTransform(Normal * CurrentMaximum) * CurrentSpace * PlaneTranslation;
454   Вызывает DrawInterface->DrawPlane(PlaneRotation * MaximumWorldTransform, FVector2D(PlaneScale, PlaneScale), FLinearColor::Yellow, true, FLinearColor::Yellow, GEngine->ConstraintLimitMaterialPrismatic->GetRenderProxy())
455   Вызывает DrawInterface->DrawArrow(MaximumWorldTransform, -Normal * PlaneScale * 0.25f, A * PlaneScale * 0.08f, FLinearColor::Yellow, 0.f)
```

<a id="sym-728879"></a>

## FRigVMFunction_DrawCylinder

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 459 · function

```
void FRigVMFunction_DrawCylinder(FRigVMDrawInterface * DrawInterface,EAxis::Type Axis,float Minimum,float & CurrentMaximum,FTransform & CurrentSpace,FVector Result)
```

AST · строки 459–541

```
461 Объявляет — FTransform CircleTransform = FTransform::Identity;
462 Выбор ветви — switch (Axis)
464   Ветка EAxis::X
466     Вызывает CircleTransform.SetRotation(FQuat(FVector(0.f, 1.f, 0.f), PI * 0.5f))
467     Выходит из ближайшего цикла или switch — break;
469   Ветка EAxis::Y
471     Вызывает CircleTransform.SetRotation(FQuat(FVector(1.f, 0.f, 0.f), PI * 0.5f))
472     Выходит из ближайшего цикла или switch — break;
474   Ветка default
476     Выходит из ближайшего цикла или switch — break;
480 Объявляет — const FTransform CombinedTransform = CircleTransform * CurrentSpace;
481 Объявляет — const FVector PointOnAxis = CombinedTransform.InverseTransformPosition(Result) * FVector(0, 0, 1);
482 Объявляет — const float Extent = FMath::Abs<float>((float)PointOnAxis.Z);
483 Объявляет — const FTransform CenterTransform = FTransform(PointOnAxis * 0.5) * CombinedTransform;
484 Объявляет — const TArray<FTransform> Transforms = { FTransform(FVector(0, 0, Extent * 0.5)) * CenterTransform, FTransform(FVector(0, 0, -Extent * 0.5)) * CenterTransform };
489 Если (Minimum > SMALL_NUMBER)
491   Перебор — for (const FTransform& Transform : Transforms)
493     Вызывает DrawInterface->DrawCircle(Transform, FTransform::Identity, Minimum, FLinearColor::Yellow, 0.f, 32)
494     Вызывает FRigVMFunction_DrawArrow(DrawInterface, Transform, FVector::XAxisVector * Minimum, FVector::XAxisVector * Minimum, FVector::YAxisVector * Minimum)
495     Вызывает FRigVMFunction_DrawArrow(DrawInterface, Transform, -FVector::XAxisVector * Minimum, -FVector::XAxisVector * Minimum, FVector::YAxisVector * Minimum)
496     Вызывает FRigVMFunction_DrawArrow(DrawInterface, Transform, FVector::YAxisVector * Minimum, FVector::YAxisVector * Minimum, FVector::XAxisVector * Minimum)
497     Вызывает FRigVMFunction_DrawArrow(DrawInterface, Transform, -FVector::YAxisVector * Minimum, -FVector::YAxisVector * Minimum, FVector::XAxisVector * Minimum)
499   Вызывает DrawInterface->DrawLines(FTransform::Identity, { Transforms[0].TransformPosition(FVector::XAxisVector * Minimum), Transforms[1].TransformPosition(FVector::XAxisVector * Minimum), Transforms[0].TransformPosition(-FVector::XAxisVector * Minimum), Transforms[1].TransformPosition(-FVector::XAxisVector * Minimum), Transforms[0].TransformPosition(FVector::YAxisVector * Minimum), Transforms[1].TransformPosition(FVector::YAxisVector * Minimum), Transforms[0].TransformPosition(-FVector::YAxisVector * Minimum), Transforms[1].TransformPosition(-FVector::YAxisVector * Minimum), }, FLinearColor::Yellow, 0 )
514 Если (CurrentMaximum > SMALL_NUMBER)
516   Перебор — for (const FTransform& Transform : Transforms)
518     Объявляет — TArray<FVector> LinesToDraw;
519     Вызывает LinesToDraw.Reserve(8)
520     Вызывает DrawInterface->DrawCircle(Transform, FTransform::Identity, CurrentMaximum, FLinearColor::Yellow, 0.f, 32)
521     Вызывает FRigVMFunction_DrawArrow(DrawInterface, Transform, -FVector::XAxisVector * CurrentMaximum, FVector::XAxisVector * CurrentMaximum, FVector::YAxisVector * CurrentMaximum)
522     Вызывает FRigVMFunction_DrawArrow(DrawInterface, Transform, FVector::XAxisVector * CurrentMaximum, -FVector::XAxisVector * CurrentMaximum, FVector::YAxisVector * CurrentMaximum)
523     Вызывает FRigVMFunction_DrawArrow(DrawInterface, Transform, -FVector::YAxisVector * CurrentMaximum, FVector::YAxisVector * CurrentMaximum, FVector::XAxisVector * CurrentMaximum)
524     Вызывает FRigVMFunction_DrawArrow(DrawInterface, Transform, FVector::YAxisVector * CurrentMaximum, -FVector::YAxisVector * CurrentMaximum, FVector::XAxisVector * CurrentMaximum)
526   Вызывает DrawInterface->DrawLines(FTransform::Identity, { Transforms[0].TransformPosition(FVector::XAxisVector * CurrentMaximum), Transforms[1].TransformPosition(FVector::XAxisVector * CurrentMaximum), Transforms[0].TransformPosition(-FVector::XAxisVector * CurrentMaximum), Transforms[1].TransformPosition(-FVector::XAxisVector * CurrentMaximum), Transforms[0].TransformPosition(FVector::YAxisVector * CurrentMaximum), Transforms[1].TransformPosition(FVector::YAxisVector * CurrentMaximum), Transforms[0].TransformPosition(-FVector::YAxisVector * CurrentMaximum), Transforms[1].TransformPosition(-FVector::YAxisVector * CurrentMaximum), }, FLinearColor::Yellow, 0 )
```

<a id="sym-728880"></a>

## FRigVMFunction_DrawSphere

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 543 · function

```
void FRigVMFunction_DrawSphere(FRigVMDrawInterface * DrawInterface,EAxis::Type Axis,float Minimum,float & CurrentMaximum,FTransform & CurrentSpace,FVector Result)
```

AST · строки 543–609

```
545 Объявляет — FVector XAxisMin = FVector::XAxisVector * Minimum;
546 Объявляет — FVector XAxisMax = FVector::XAxisVector * CurrentMaximum;
547 Объявляет — FVector YAxisMin = FVector::YAxisVector * Minimum;
548 Объявляет — FVector YAxisMax = FVector::YAxisVector * CurrentMaximum;
549 Объявляет — FVector ZAxisMin = FVector::ZAxisVector * Minimum;
550 Объявляет — FVector ZAxisMax = FVector::ZAxisVector * CurrentMaximum;
552 Объявляет — FTransform CircleTransform = FTransform::Identity;
553 Если (Minimum > SMALL_NUMBER)
555   Вызывает DrawInterface->DrawCircle(CurrentSpace, CircleTransform, Minimum, FLinearColor::Yellow, 0.f, 32)
556   Объявляет — const FTransform ArrowTransform = CircleTransform * CurrentSpace;
557   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, XAxisMin, XAxisMin, YAxisMin)
558   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, -XAxisMin, -XAxisMin, YAxisMin)
559   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, YAxisMin, YAxisMin, YAxisMin)
560   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, -YAxisMin, -YAxisMin, YAxisMin)
562 Если (CurrentMaximum > SMALL_NUMBER)
564   Вызывает DrawInterface->DrawCircle(CurrentSpace, CircleTransform, CurrentMaximum, FLinearColor::Yellow, 0.f, 32)
565   Объявляет — const FTransform ArrowTransform = CircleTransform * CurrentSpace;
566   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, -XAxisMax, XAxisMax, ZAxisMax)
567   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, XAxisMax, -XAxisMax, ZAxisMax)
568   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, -YAxisMax, YAxisMax, ZAxisMax)
569   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, YAxisMax, -YAxisMax, ZAxisMax)
571 Вызывает CircleTransform.SetRotation(FQuat(FVector(0.f, 1.f, 0.f), PI * 0.5f))
572 Если (Minimum > SMALL_NUMBER)
574   Вызывает DrawInterface->DrawCircle(CurrentSpace, CircleTransform, Minimum, FLinearColor::Yellow, 0.f, 32)
575   Объявляет — const FTransform ArrowTransform = CircleTransform * CurrentSpace;
576   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, XAxisMin, XAxisMin, ZAxisMin)
577   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, -XAxisMin, -XAxisMin, ZAxisMin)
578   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, YAxisMin, YAxisMin, ZAxisMin)
579   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, -YAxisMin, -YAxisMin, ZAxisMin)
581 Если (CurrentMaximum > SMALL_NUMBER)
583   Вызывает DrawInterface->DrawCircle(CurrentSpace, CircleTransform, CurrentMaximum, FLinearColor::Yellow, 0.f, 32)
584   Объявляет — const FTransform ArrowTransform = CircleTransform * CurrentSpace;
585   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, -XAxisMax, XAxisMax, ZAxisMax)
586   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, XAxisMax, -XAxisMax, ZAxisMax)
587   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, -YAxisMax, YAxisMax, ZAxisMax)
588   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, YAxisMax, -YAxisMax, ZAxisMax)
590 Вызывает CircleTransform.SetRotation(FQuat(FVector(1.f, 0.f, 0.f), PI * 0.5f))
591 Если (Minimum > SMALL_NUMBER)
593   Вызывает DrawInterface->DrawCircle(CurrentSpace, CircleTransform, Minimum, FLinearColor::Yellow, 0.f, 32)
594   Объявляет — const FTransform ArrowTransform = CircleTransform * CurrentSpace;
595   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, XAxisMin, XAxisMin, ZAxisMin)
596   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, -XAxisMin, -XAxisMin, ZAxisMin)
597   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, YAxisMin, YAxisMin, ZAxisMin)
598   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, -YAxisMin, -YAxisMin, ZAxisMin)
600 Если (CurrentMaximum > SMALL_NUMBER)
602   Вызывает DrawInterface->DrawCircle(CurrentSpace, CircleTransform, CurrentMaximum, FLinearColor::Yellow, 0.f, 32)
603   Объявляет — const FTransform ArrowTransform = CircleTransform * CurrentSpace;
604   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, -XAxisMax, XAxisMax, ZAxisMax)
605   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, XAxisMax, -XAxisMax, ZAxisMax)
606   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, -YAxisMax, YAxisMax, ZAxisMax)
607   Вызывает FRigVMFunction_DrawArrow(DrawInterface, ArrowTransform, YAxisMax, -YAxisMax, ZAxisMax)
```

<a id="sym-728881"></a>

## FRigVMFunction_MathVectorClampSpatially_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 611 · function

```
FRigVMFunction_MathVectorClampSpatially_Execute()
```

AST · строки 611–706

```
613 Записывает в Result значение FRigVMMathLibrary::ClampSpatially(Value, Axis, Type, Minimum, Maximum, Space)
615 Объявляет — FRigVMDrawInterface* DrawInterface = ExecuteContext.GetDrawInterface();
616 Если (DrawInterface != nullptr && bDrawDebug)
618   Объявляет — ERigVMClampSpatialMode::Type Mode = Type;
619   Объявляет — float CurrentMaximum = Maximum;
620   Объявляет — FTransform CurrentSpace = Space;
622   Выбор ветви — switch (Mode)
624     Ветка ERigVMClampSpatialMode::Plane
626       Вызывает FRigVMFunction_DrawPlane(DrawInterface, Axis, Minimum, CurrentMaximum, CurrentSpace, Result)
627       Выходит из ближайшего цикла или switch — break;
629     Ветка ERigVMClampSpatialMode::Capsule
631       Объявляет — const float Radius = Minimum;
632       Если (CurrentMaximum < Radius * 2.f)
634         Записывает в CurrentMaximum значение 0.f
635         Вызывает FRigVMFunction_DrawSphere(DrawInterface, Axis, Minimum, CurrentMaximum, CurrentSpace, Result)
636         Выходит из ближайшего цикла или switch — break;
639       Объявляет — const float Length = FMath::Max(CurrentMaximum, Radius * 2);
640       Объявляет — const float HalfLength = Length * 0.5f;
641       Объявляет — const float HalfCylinderLength = HalfLength - Radius;
643       Объявляет — FTransform CircleTransform = FTransform::Identity;
644       Выбор ветви — switch (Axis)
646         Ветка EAxis::X
648           Вызывает CircleTransform.SetRotation(FQuat(FVector(0.f, 1.f, 0.f), PI * 0.5f))
649           Выходит из ближайшего цикла или switch — break;
651         Ветка EAxis::Y
653           Вызывает CircleTransform.SetRotation(FQuat(FVector(1.f, 0.f, 0.f), PI * 0.5f))
654           Выходит из ближайшего цикла или switch — break;
656         Ветка default
658           Выходит из ближайшего цикла или switch — break;
662       Записывает в CircleTransform значение CircleTransform * Space
664       Объявляет — const FVector CylinderDirection = FVector::ZAxisVector * HalfCylinderLength;
665       Вызывает DrawInterface->DrawLines(CircleTransform, { FVector::XAxisVector * Minimum - CylinderDirection, FVector::XAxisVector * Minimum + CylinderDirection, -FVector::XAxisVector * Minimum - CylinderDirection, -FVector::XAxisVector * Minimum + CylinderDirection, FVector::YAxisVector * Minimum - CylinderDirection, FVector::YAxisVector * Minimum + CylinderDirection, -FVector::YAxisVector * Minimum - CylinderDirection, -FVector::YAxisVector * Minimum + CylinderDirection }, FLinearColor::Yellow, 0 )
680       Записывает в CurrentMaximum значение 0.f
682       Объявляет — TGuardValue<FTransform> SpaceGuard(CurrentSpace, FTransform(CylinderDirection) * CircleTransform);
683       Вызывает FRigVMFunction_DrawSphere(DrawInterface, Axis, Minimum, CurrentMaximum, CurrentSpace, Result)
686       Объявляет — TGuardValue<FTransform> SpaceGuard(CurrentSpace, FTransform(-CylinderDirection) * CircleTransform);
687       Вызывает FRigVMFunction_DrawSphere(DrawInterface, Axis, Minimum, CurrentMaximum, CurrentSpace, Result)
689       Выходит из ближайшего цикла или switch — break;
691     Ветка ERigVMClampSpatialMode::Cylinder
693       Вызывает FRigVMFunction_DrawCylinder(DrawInterface, Axis, Minimum, CurrentMaximum, CurrentSpace, Result)
694       Выходит из ближайшего цикла или switch — break;
696     Ветка default
697     Ветка ERigVMClampSpatialMode::Sphere
699       Вызывает FRigVMFunction_DrawSphere(DrawInterface, Axis, Minimum, CurrentMaximum, CurrentSpace, Result)
700       Выходит из ближайшего цикла или switch — break;
704   Вызывает DrawInterface->DrawPoint(FTransform::Identity, Result, DebugThickness * 8.f, DebugColor)
```

<a id="sym-728882"></a>

## FRigVMFunction_MathIntersectPlane_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 708 · function

```
FRigVMFunction_MathIntersectPlane_Execute()
```

AST · строки 708–722

```
710 Объявляет — const FVector NormalizedPlaneNormal = PlaneNormal.GetSafeNormal(UE_SMALL_NUMBER, FVector(0.f, 0.f, 1.f));
711 Если (FMath::IsNearlyZero(FVector::DotProduct(NormalizedPlaneNormal, Direction)))
713   Записывает в Result значение FVector::ZeroVector
714   Записывает в Distance значение 0.f
715   Завершает вызов без значения
718 Объявляет — FPlane Plane(PlanePoint, NormalizedPlaneNormal);
720 Записывает в Result значение FMath::RayPlaneIntersection(Start, Direction, Plane)
721 Записывает в Distance значение static_cast<float>((Start - Result).Size())
```

<a id="sym-728883"></a>

## FRigVMFunction_MathDistanceToPlane_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 724 · function

```
FRigVMFunction_MathDistanceToPlane_Execute()
```

AST · строки 724–740

```
726 Объявляет — FVector UnitVectorNormal = PlaneNormal.GetSafeNormal();
728 Если (!UnitVectorNormal.IsZero())
730   Объявляет — FPlane Plane(PlanePoint, UnitVectorNormal);
732   Записывает в ClosestPointOnPlane значение FVector::PointPlaneProject(Point, Plane)
733   Записывает в SignedDistance значение static_cast<float>(FVector::PointPlaneDist(Point, PlanePoint, UnitVectorNormal))
735 Иначе
737   Записывает в ClosestPointOnPlane значение FVector::ZeroVector
738   Записывает в SignedDistance значение 0
```

<a id="sym-728884"></a>

## FRigVMFunction_MathVectorMakeRelative_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 742 · function

```
FRigVMFunction_MathVectorMakeRelative_Execute()
```

AST · строки 742–745

```
744 Записывает в Local значение Global - Parent
```

<a id="sym-728885"></a>

## FRigVMFunction_MathVectorMakeAbsolute_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 747 · function

```
FRigVMFunction_MathVectorMakeAbsolute_Execute()
```

AST · строки 747–750

```
749 Записывает в Global значение Parent + Local
```

<a id="sym-728886"></a>

## FRigVMFunction_MathVectorMirrorTransform_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 752 · function

```
FRigVMFunction_MathVectorMirrorTransform_Execute()
```

AST · строки 752–758

```
754 Объявляет — FTransform Transform = FTransform::Identity;
755 Вызывает Transform.SetTranslation(Value)
756 Вызывает FRigVMFunction_MathTransformMirrorTransform::StaticExecute(ExecuteContext, Transform, MirrorAxis, AxisToFlip, CentralTransform, Transform)
757 Записывает в Result значение Transform.GetTranslation()
```

<a id="sym-728887"></a>

## FRigVMFunction_MathVectorArraySum_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 760 · function

```
FRigVMFunction_MathVectorArraySum_Execute()
```

AST · строки 760–767

```
762 Записывает в Sum значение FVector::ZeroVector
763 Перебор — for (const FVector& Value : Array)
765   Обновляет Sum операцией += с Value
```

<a id="sym-728888"></a>

## FRigVMFunction_MathVectorArrayAverage_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVector.cpp, строка 769 · function

```
FRigVMFunction_MathVectorArrayAverage_Execute()
```

AST · строки 769–784

```
771 Записывает в Average значение FVector::ZeroVector
772 Если (!Array.IsEmpty())
774   Перебор — for (const FVector& Value : Array)
776     Обновляет Average операцией += с Value
778   Записывает в Average значение Average / Array.Num()
780 Иначе
782   Вызывает UE_RIGVMSTRUCT_REPORT_WARNING(TEXT("Array is empty"))
```

<a id="sym-728889"></a>

## FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 9 · function

```
bool FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(const FVector & A,const FVector & B,double Tolerance=SMALL_NUMBER)
```

AST · строки 9–14

```
11 Возвращает FMath::IsNearlyEqual(A.X, B.X, (FVector::FReal)Tolerance) && FMath::IsNearlyEqual(A.Y, B.Y, (FVector::FReal)Tolerance) && FMath::IsNearlyEqual(A.Z, B.Z, (FVector::FReal)Tolerance)
```

<a id="sym-728890"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 17 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorAdd)
```

AST · строки 17–24

```
19 Записывает в Unit.A значение FVector(4.f, 6.f, 8.f)
20 Записывает в Unit.B значение FVector(1.f, 2.f, 3.f)
21 Вызывает Execute()
22 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(5.f, 8.f, 11.f)), TEXT("unexpected result"))
23 Возвращает true
```

<a id="sym-728891"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 26 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorFromFloat)
```

AST · строки 26–32

```
28 Записывает в Unit.Value значение 7.f
29 Вызывает Execute()
30 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(7.f, 7.f, 7.f)), TEXT("unexpected result"))
31 Возвращает true
```

<a id="sym-728892"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 34 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorSub)
```

AST · строки 34–41

```
36 Записывает в Unit.A значение FVector(4.f, 6.f, 8.f)
37 Записывает в Unit.B значение FVector(1.f, 2.f, 3.f)
38 Вызывает Execute()
39 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(3.f, 4.f, 5.f)), TEXT("unexpected result"))
40 Возвращает true
```

<a id="sym-728893"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 43 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorMul)
```

AST · строки 43–50

```
45 Записывает в Unit.A значение FVector(4.f, 6.f, 8.f)
46 Записывает в Unit.B значение FVector(1.f, 2.f, 3.f)
47 Вызывает Execute()
48 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(4.f, 12.f, 24.f)), TEXT("unexpected result"))
49 Возвращает true
```

<a id="sym-728894"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 52 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorScale)
```

AST · строки 52–59

```
54 Записывает в Unit.Value значение FVector(4.f, 6.f, 8.f)
55 Записывает в Unit.Factor значение 2.f
56 Вызывает Execute()
57 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(8.f, 12.f, 16.f)), TEXT("unexpected result"))
58 Возвращает true
```

<a id="sym-728895"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 61 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorDiv)
```

AST · строки 61–68

```
63 Записывает в Unit.A значение FVector(4.f, 6.f, 8.f)
64 Записывает в Unit.B значение FVector(1.f, 2.f, 3.f)
65 Вызывает Execute()
66 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(4.f, 3.f, 8.f / 3.f), KINDA_SMALL_NUMBER), TEXT("unexpected result"))
67 Возвращает true
```

<a id="sym-728896"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 70 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorMod)
```

AST · строки 70–77

```
72 Записывает в Unit.A значение FVector(4.f, 6.f, 9.f)
73 Записывает в Unit.B значение FVector(5.f, 4.f, 6.f)
74 Вызывает Execute()
75 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(4.f, 2.f, 3.f)), TEXT("unexpected result"))
76 Возвращает true
```

<a id="sym-728897"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 79 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorMin)
```

AST · строки 79–86

```
81 Записывает в Unit.A значение FVector(4.f, 2.f, 8.f)
82 Записывает в Unit.B значение FVector(1.f, 6.f, 3.f)
83 Вызывает Execute()
84 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(1.f, 2.f, 3.f)), TEXT("unexpected result"))
85 Возвращает true
```

<a id="sym-728898"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 88 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorMax)
```

AST · строки 88–95

```
90 Записывает в Unit.A значение FVector(4.f, 2.f, 8.f)
91 Записывает в Unit.B значение FVector(1.f, 6.f, 3.f)
92 Вызывает Execute()
93 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(4.f, 6.f, 8.f)), TEXT("unexpected result"))
94 Возвращает true
```

<a id="sym-728899"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 97 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorNegate)
```

AST · строки 97–103

```
99 Записывает в Unit.Value значение FVector(4.f, -2.f, 8.f)
100 Вызывает Execute()
101 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(-4.f, 2.f, -8.f)), TEXT("unexpected result"))
102 Возвращает true
```

<a id="sym-728900"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 105 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorAbs)
```

AST · строки 105–111

```
107 Записывает в Unit.Value значение FVector(-4.f, 2.f, -8.f)
108 Вызывает Execute()
109 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(4.f, 2.f, 8.f)), TEXT("unexpected result"))
110 Возвращает true
```

<a id="sym-728901"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 113 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorFloor)
```

AST · строки 113–119

```
115 Записывает в Unit.Value значение FVector(4.1f, 2.6f, 8.f)
116 Вызывает Execute()
117 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(4.f, 2.f, 8.f)), TEXT("unexpected result"))
118 Возвращает true
```

<a id="sym-728902"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 121 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorCeil)
```

AST · строки 121–127

```
123 Записывает в Unit.Value значение FVector(4.1f, 2.6f, 8.f)
124 Вызывает Execute()
125 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(5.f, 3.f, 8.f)), TEXT("unexpected result"))
126 Возвращает true
```

<a id="sym-728903"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 129 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorRound)
```

AST · строки 129–135

```
131 Записывает в Unit.Value значение FVector(4.1f, 2.6f, 8.f)
132 Вызывает Execute()
133 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(4.f, 3.f, 8.f)), TEXT("unexpected result"))
134 Возвращает true
```

<a id="sym-728904"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 137 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorSign)
```

AST · строки 137–143

```
139 Записывает в Unit.Value значение FVector(4.1f, -2.6f, 0.f)
140 Вызывает Execute()
141 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(1.f, -1.f, 1.f)), TEXT("unexpected result"))
142 Возвращает true
```

<a id="sym-728905"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 145 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorClamp)
```

AST · строки 145–153

```
147 Записывает в Unit.Value значение FVector(-3.f, 2.f, 8.f)
148 Записывает в Unit.Minimum значение FVector(0.f, 1.f, 2.f)
149 Записывает в Unit.Maximum значение FVector(3.f, 4.f, 5.f)
150 Вызывает Execute()
151 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(0.f, 2.f, 5.f)), TEXT("unexpected result"))
152 Возвращает true
```

<a id="sym-728906"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 155 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorLerp)
```

AST · строки 155–163

```
157 Записывает в Unit.A значение FVector(2.f, 4.f, 8.f)
158 Записывает в Unit.B значение FVector(12.f, 24.f, 38.f)
159 Записывает в Unit.T значение 0.5f
160 Вызывает Execute()
161 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(7.f, 14.f, 23.f)), TEXT("unexpected result"))
162 Возвращает true
```

<a id="sym-728907"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 165 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorRemap)
```

AST · строки 165–175

```
167 Записывает в Unit.Value значение FVector(3.f, 13.f, 23.f)
168 Записывает в Unit.SourceMinimum значение FVector(2.f, 12.f, 22.f)
169 Записывает в Unit.SourceMaximum значение FVector(4.f, 14.f, 24.f)
170 Записывает в Unit.TargetMinimum значение FVector(36.f, 46.f, 56.f)
171 Записывает в Unit.TargetMaximum значение FVector(38.f, 48.f, 58.f)
172 Вызывает Execute()
173 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(37.f, 47.f, 57.f)), TEXT("unexpected result"))
174 Возвращает true
```

<a id="sym-728908"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 177 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorEquals)
```

AST · строки 177–190

```
179 Записывает в Unit.A значение FVector(1.f, 2.f, 3.f)
180 Записывает в Unit.B значение FVector(1.f, 2.f, 3.f)
181 Вызывает Execute()
182 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
183 Записывает в Unit.B значение FVector(1.f, 2.f, 4.f)
184 Вызывает Execute()
185 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
186 Записывает в Unit.B значение FVector(2.f, 3.f, 4.f)
187 Вызывает Execute()
188 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
189 Возвращает true
```

<a id="sym-728909"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 192 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorNotEquals)
```

AST · строки 192–205

```
194 Записывает в Unit.A значение FVector(1.f, 2.f, 3.f)
195 Записывает в Unit.B значение FVector(1.f, 2.f, 3.f)
196 Вызывает Execute()
197 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
198 Записывает в Unit.B значение FVector(1.f, 2.f, 4.f)
199 Вызывает Execute()
200 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
201 Записывает в Unit.B значение FVector(2.f, 3.f, 4.f)
202 Вызывает Execute()
203 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
204 Возвращает true
```

<a id="sym-728910"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 207 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorIsNearlyZero)
```

AST · строки 207–220

```
209 Записывает в Unit.Value значение FVector(0.f, 0.f, 0.f)
210 Записывает в Unit.Tolerance значение 0.f
211 Вызывает Execute()
212 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
213 Записывает в Unit.Value значение FVector(0.001f, 0.003f, 0.005f)
214 Вызывает Execute()
215 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
216 Записывает в Unit.Tolerance значение 0.01f
217 Вызывает Execute()
218 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
219 Возвращает true
```

<a id="sym-728911"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 222 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorIsNearlyEqual)
```

AST · строки 222–236

```
224 Записывает в Unit.A значение FVector(1.f, 2.f, 3.f)
225 Записывает в Unit.B значение FVector(1.f, 2.f, 3.f)
226 Записывает в Unit.Tolerance значение 0.f
227 Вызывает Execute()
228 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
229 Записывает в Unit.B значение FVector(1.001f, 2.003f, 3.005f)
230 Вызывает Execute()
231 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
232 Записывает в Unit.Tolerance значение 0.01f
233 Вызывает Execute()
234 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
235 Возвращает true
```

<a id="sym-728912"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 238 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorSelectBool)
```

AST · строки 238–249

```
240 Записывает в Unit.Condition значение false
241 Записывает в Unit.IfTrue значение FVector(1.f, 2.f, 3.f)
242 Записывает в Unit.IfFalse значение FVector(4.f, 5.f, 7.f)
243 Вызывает Execute()
244 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(4.f, 5.f, 7.f)), TEXT("unexpected result"))
245 Записывает в Unit.Condition значение true
246 Вызывает Execute()
247 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(1.f, 2.f, 3.f)), TEXT("unexpected result"))
248 Возвращает true
```

<a id="sym-728913"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 271 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorLengthSquared)
```

AST · строки 271–277

```
273 Записывает в Unit.Value значение FVector(2.f, 3.f, 4.f)
274 Вызывает Execute()
275 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 29.f), TEXT("unexpected result"))
276 Возвращает true
```

<a id="sym-728914"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 279 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorLength)
```

AST · строки 279–285

```
281 Записывает в Unit.Value значение FVector(2.f, 3.f, 4.f)
282 Вызывает Execute()
283 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, FMath::Sqrt(29.f)), TEXT("unexpected result"))
284 Возвращает true
```

<a id="sym-728915"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 287 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorDistance)
```

AST · строки 287–294

```
289 Записывает в Unit.A значение FVector(3.f, 4.f, 5.f)
290 Записывает в Unit.B значение FVector(5.f, 7.f, 9.f)
291 Вызывает Execute()
292 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, FMath::Sqrt(29.f)), TEXT("unexpected result"))
293 Возвращает true
```

<a id="sym-728916"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 296 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorCross)
```

AST · строки 296–303

```
298 Записывает в Unit.A значение FVector(1.f, 0.f, 0.f)
299 Записывает в Unit.B значение FVector(0.f, 2.f, 0.f)
300 Вызывает Execute()
301 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(0.f, 0.f, 2.f)), TEXT("unexpected result"))
302 Возвращает true
```

<a id="sym-728917"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 305 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorDot)
```

AST · строки 305–312

```
307 Записывает в Unit.A значение FVector(1.f, 2.f, 3.f)
308 Записывает в Unit.B значение FVector(4.f, 5.f, 6.f)
309 Вызывает Execute()
310 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, 32.f), TEXT("unexpected result"))
311 Возвращает true
```

<a id="sym-728918"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 314 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorUnit)
```

AST · строки 314–326

```
316 Записывает в Unit.Value значение FVector(4.f, 0.f, 0.f)
317 Вызывает Execute()
318 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(1.f, 0.f, 0.f), 0.001f), TEXT("unexpected result (0)"))
319 Записывает в Unit.Value значение FVector(0.f, 5.f, 0.f)
320 Вызывает Execute()
321 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(0.f, 1.f, 0.f), 0.001f), TEXT("unexpected result (1)"))
322 Записывает в Unit.Value значение FVector(0.f, 0.f, 6.f)
323 Вызывает Execute()
324 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(0.f, 0.f, 1.f), 0.001f), TEXT("unexpected result (2)"))
325 Возвращает true
```

<a id="sym-728919"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 328 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorSetLength)
```

AST · строки 328–339

```
330 Записывает в Unit.Value значение FVector(4.f, 0.f, 0.f)
331 Записывает в Unit.Length значение 2.f
332 Вызывает Execute()
333 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(2.f, 0.f, 0.f), 0.001f), TEXT("unexpected result (0)"))
334 Записывает в Unit.Value значение FVector(0.f, 5.f, 0.f)
335 Записывает в Unit.Length значение 3.f
336 Вызывает Execute()
337 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(0.f, 3.f, 0.f), 0.001f), TEXT("unexpected result (1)"))
338 Возвращает true
```

<a id="sym-728920"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 341 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorClampLength)
```

AST · строки 341–355

```
343 Записывает в Unit.Value значение FVector(4.f, 0.f, 0.f)
344 Записывает в Unit.MinimumLength значение 2.f
345 Записывает в Unit.MaximumLength значение 6.f
346 Вызывает Execute()
347 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(4.f, 0.f, 0.f), 0.001f), TEXT("unexpected result (0)"))
348 Записывает в Unit.Value значение FVector(1.f, 0.f, 0.f)
349 Вызывает Execute()
350 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(2.f, 0.f, 0.f), 0.001f), TEXT("unexpected result (1)"))
351 Записывает в Unit.Value значение FVector(8.f, 0.f, 0.f)
352 Вызывает Execute()
353 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(6.f, 0.f, 0.f), 0.001f), TEXT("unexpected result (1)"))
354 Возвращает true
```

<a id="sym-728921"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 357 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorMirror)
```

AST · строки 357–367

```
359 Записывает в Unit.Value значение FVector(1.f, 2.f, 3.f)
360 Записывает в Unit.Normal значение FVector(1.f, 0.f, 0.f)
361 Вызывает Execute()
362 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(-1.f, 2.f, 3.f)), TEXT("unexpected result"))
363 Записывает в Unit.Normal значение FVector(0.f, 3.f, 0.f)
364 Вызывает Execute()
365 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Result, FVector(1.f, -2.f, 3.f), 1e-6), TEXT("unexpected result"))
366 Возвращает true
```

<a id="sym-728922"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 369 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorAngle)
```

AST · строки 369–376

```
371 Записывает в Unit.A значение FVector(-4.f, 0.f, 0.f)
372 Записывает в Unit.B значение FVector(0.f, 3.f, 0.f)
373 Вызывает Execute()
374 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.Result, HALF_PI), TEXT("unexpected result"))
375 Возвращает true
```

<a id="sym-728923"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 378 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorParallel)
```

AST · строки 378–388

```
380 Записывает в Unit.A значение FVector(-4.f, 0.f, 0.f)
381 Записывает в Unit.B значение FVector(1.f, 0.f, 0.f)
382 Вызывает Execute()
383 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
384 Записывает в Unit.B значение FVector(0.f, 1.f, 0.f)
385 Вызывает Execute()
386 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
387 Возвращает true
```

<a id="sym-728924"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 390 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorOrthogonal)
```

AST · строки 390–400

```
392 Записывает в Unit.A значение FVector(-4.f, 0.f, 0.f)
393 Записывает в Unit.B значение FVector(1.f, 0.f, 0.f)
394 Вызывает Execute()
395 Вызывает AddErrorIfFalse(Unit.Result == false, TEXT("unexpected result"))
396 Записывает в Unit.B значение FVector(0.f, 1.f, 0.f)
397 Вызывает Execute()
398 Вызывает AddErrorIfFalse(Unit.Result == true, TEXT("unexpected result"))
399 Возвращает true
```

<a id="sym-728925"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 402 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathDistanceToPlane)
```

AST · строки 402–418

```
404 Записывает в Unit.Point значение FVector(5, -6, 3)
405 Записывает в Unit.PlanePoint значение FVector(4, 5, 0)
406 Записывает в Unit.PlaneNormal значение FVector(3, -2, 1)
407 Вызывает Execute()
408 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.ClosestPointOnPlane, FVector(-1,-2,1), KINDA_SMALL_NUMBER), TEXT("unexpected result"))
409 Вызывает AddErrorIfFalse(FMath::IsNearlyEqual(Unit.SignedDistance, 7.48331477f, KINDA_SMALL_NUMBER), TEXT("unexpected result"))
411 Записывает в Unit.Point значение FVector(5, -6, 3)
412 Записывает в Unit.PlanePoint значение FVector(2, 2, 2)
413 Записывает в Unit.PlaneNormal значение FVector(0,0,0)
414 Вызывает Execute()
415 Вызывает AddErrorIfFalse(Unit.ClosestPointOnPlane.IsZero(), TEXT("unexpected result"))
416 Вызывает AddErrorIfFalse(Unit.SignedDistance == 0, TEXT("unexpected result"))
417 Возвращает true
```

<a id="sym-728926"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 420 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorArraySum)
```

AST · строки 420–426

```
422 Записывает в Unit.Array значение { FVector(1.f, 2.f, 3.f), FVector(3.f, 2.f, 1.f), FVector(-1.f, 2.f, 3.5f) }
423 Вызывает Execute()
424 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Sum, FVector(3.f, 6.f, 7.5f), KINDA_SMALL_NUMBER), TEXT("unexpected sum"))
425 Возвращает true
```

<a id="sym-728927"></a>

## IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_MathVectorTests.cpp, строка 428 · function

```
IMPLEMENT_RIGVMSTRUCT_AUTOMATION_TEST(FRigVMFunction_MathVectorArrayAverage)
```

AST · строки 428–434

```
430 Записывает в Unit.Array значение { FVector(1.f, 2.f, 3.f), FVector(3.f, 2.f, 1.f), FVector(-1.f, 2.f, 3.5f) }
431 Вызывает Execute()
432 Вызывает AddErrorIfFalse(FRigVMFunction_MathVectorTest_Utils::IsNearlyEqual(Unit.Average, FVector(1.f, 2.f, 2.5f), KINDA_SMALL_NUMBER), TEXT("unexpected average"))
433 Возвращает true
```

<a id="sym-728928"></a>

## FRigVMFunction_NoiseFloat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_Noise.cpp, строка 7 · function

```
FRigVMFunction_NoiseFloat_Execute()
```

AST · строки 7–13

```
10 Объявляет — const float Noise = FMath::PerlinNoise1D(Value * Frequency + Time) + 0.5f;
11 Записывает в Result значение FMath::Lerp<float>(Minimum, Maximum, Noise)
12 Записывает в Time значение Time + Speed * ExecuteContext.GetDeltaTime<float>()
```

<a id="sym-728929"></a>

## FRigVMFunction_NoiseDouble_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_Noise.cpp, строка 15 · function

```
FRigVMFunction_NoiseDouble_Execute()
```

AST · строки 15–20

```
17 Объявляет — const double Noise = FMath::PerlinNoise1D(static_cast<float>(Value * Frequency + Time)) + 0.5;
18 Записывает в Result значение FMath::Lerp<double>(Minimum, Maximum, Noise)
19 Записывает в Time значение Time + Speed * ExecuteContext.GetDeltaTime<double>()
```

<a id="sym-728930"></a>

## FRigVMFunction_NoiseVector_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_Noise.cpp, строка 22 · function

```
FRigVMFunction_NoiseVector_Execute()
```

Передаёт управление FRigVMFunction_NoiseVector2::StaticExecute с аргументами ExecuteContext, Position, Speed, Frequency, Minimum, Maximum, Result, Time. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает FRigVMFunction_NoiseVector2::StaticExecute(ExecuteContext, Position, Speed, Frequency, Minimum, Maximum, Result, Time)
```

<a id="sym-728931"></a>

## FRigVMFunction_NoiseVector::GetUpgradeInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_Noise.cpp, строка 27 · function

```
FRigVMStructUpgradeInfo FRigVMFunction_NoiseVector::GetUpgradeInfo() const
```

AST · строки 27–39

```
29 Объявляет — FRigVMFunction_NoiseVector2 NewNode;
30 Записывает в NewNode.Value значение Position
31 Записывает в NewNode.Speed значение Speed
32 Записывает в NewNode.Frequency значение Frequency
33 Записывает в NewNode.Minimum значение Minimum
34 Записывает в NewNode.Maximum значение Maximum
36 Объявляет — FRigVMStructUpgradeInfo Info(*this, NewNode);
37 Вызывает Info.AddRemappedPin(TEXT("Position"), TEXT("Value"))
38 Возвращает Info
```

<a id="sym-728932"></a>

## FRigVMFunction_NoiseVector2_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_Noise.cpp, строка 41 · function

```
FRigVMFunction_NoiseVector2_Execute()
```

AST · строки 41–50

```
43 Объявляет — const double NoiseX = FMath::PerlinNoise1D(static_cast<float>(Value.X * Frequency.X + Time.X)) + 0.5;
44 Объявляет — const double NoiseY = FMath::PerlinNoise1D(static_cast<float>(Value.Y * Frequency.Y + Time.Y)) + 0.5;
45 Объявляет — const double NoiseZ = FMath::PerlinNoise1D(static_cast<float>(Value.Z * Frequency.Z + Time.Z)) + 0.5;
46 Записывает в Result.X значение FMath::Lerp<double>(Minimum, Maximum, NoiseX)
47 Записывает в Result.Y значение FMath::Lerp<double>(Minimum, Maximum, NoiseY)
48 Записывает в Result.Z значение FMath::Lerp<double>(Minimum, Maximum, NoiseZ)
49 Записывает в Time значение Time + Speed * ExecuteContext.GetDeltaTime<float>()
```

<a id="sym-728933"></a>

## FRigVMFunction_Random_Helper

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_Random.cpp, строка 8 · function

```
float FRigVMFunction_Random_Helper(int32 & Seed)
```

AST · строки 8–17

```
10 Записывает в Seed значение (Seed * 196314165) + 907633515
11 Объявляет — union { float f; int32 i; } Result;
12 Объявляет — union { float f; int32 i; } Temp;
13 Объявляет — const float SRandTemp = 1.0f;
14 Записывает в Temp.f значение SRandTemp
15 Записывает в Result.i значение (Temp.i & 0xff800000) | (Seed & 0x007fffff)
16 Возвращает FPlatformMath::Fractional(Result.f)
```

<a id="sym-728934"></a>

## FRigVMFunction_RandomInt_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_Random.cpp, строка 19 · function

```
FRigVMFunction_RandomInt_Execute()
```

AST · строки 19–39

```
22 Если (Seed != BaseSeed)
24   Записывает в LastSeed значение BaseSeed = Seed
27 Записывает в TimeLeft значение TimeLeft - ExecuteContext.GetDeltaTime<float>()
28 Если (TimeLeft > 0.f)
30   Записывает в Result значение LastResult
31   Завершает вызов без значения
34 Записывает в LastSeed значение (LastSeed * 196314165) + 907633515
36 Записывает в Result значение Minimum + ((uint32)LastSeed) % (FMath::Max(Maximum - Minimum, 0) + 1)
37 Записывает в TimeLeft значение Duration < -SMALL_NUMBER ? FLT_MAX : Duration
38 Записывает в LastResult значение Result
```

<a id="sym-728935"></a>

## FRigVMFunction_RandomFloat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_Random.cpp, строка 41 · function

```
FRigVMFunction_RandomFloat_Execute()
```

AST · строки 41–60

```
44 Если (Seed != BaseSeed)
46   Записывает в LastSeed значение BaseSeed = Seed
49 Записывает в TimeLeft значение TimeLeft - ExecuteContext.GetDeltaTime<float>()
50 Если (TimeLeft > 0.f)
52   Записывает в Result значение LastResult
53   Завершает вызов без значения
56 Записывает в Result значение FRigVMFunction_Random_Helper(LastSeed)
57 Записывает в Result значение FMath::Lerp<float>(Minimum, Maximum, Result)
58 Записывает в TimeLeft значение Duration < -SMALL_NUMBER ? FLT_MAX : Duration
59 Записывает в LastResult значение Result
```

<a id="sym-728936"></a>

## FRigVMFunction_RandomVector_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_Random.cpp, строка 62 · function

```
FRigVMFunction_RandomVector_Execute()
```

AST · строки 62–82

```
65 Если (Seed != BaseSeed)
67   Записывает в LastSeed значение BaseSeed = Seed
70 Записывает в TimeLeft значение TimeLeft - ExecuteContext.GetDeltaTime<float>()
71 Если (TimeLeft > 0.f)
73   Записывает в Result значение LastResult
74   Завершает вызов без значения
77 Записывает в Result.X значение FMath::Lerp<float>(Minimum, Maximum, FRigVMFunction_Random_Helper(LastSeed))
78 Записывает в Result.Y значение FMath::Lerp<float>(Minimum, Maximum, FRigVMFunction_Random_Helper(LastSeed))
79 Записывает в Result.Z значение FMath::Lerp<float>(Minimum, Maximum, FRigVMFunction_Random_Helper(LastSeed))
80 Записывает в TimeLeft значение Duration < -SMALL_NUMBER ? FLT_MAX : Duration
81 Записывает в LastResult значение Result
```

<a id="sym-728937"></a>

## FRigVMFunction_DampFloat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_SpringMath.cpp, строка 8 · function

```
FRigVMFunction_DampFloat_Execute()
```

AST · строки 8–13

```
10 Объявляет — float DeltaTime = ExecuteContext.GetDeltaTime<float>();
11 Записывает в Result значение Value
12 Вызывает FMath::ExponentialSmoothingApprox(Result, Target, DeltaTime, SmoothingTime)
```

<a id="sym-728938"></a>

## FRigVMFunction_DampVector_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_SpringMath.cpp, строка 15 · function

```
FRigVMFunction_DampVector_Execute()
```

AST · строки 15–20

```
17 Объявляет — float DeltaTime = ExecuteContext.GetDeltaTime<float>();
18 Записывает в Result значение Value
19 Вызывает FMath::ExponentialSmoothingApprox(Result, Target, DeltaTime, SmoothingTime)
```

<a id="sym-728939"></a>

## FRigVMFunction_DampQuaternion_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_SpringMath.cpp, строка 22 · function

```
FRigVMFunction_DampQuaternion_Execute()
```

AST · строки 22–27

```
24 Объявляет — float DeltaTime = ExecuteContext.GetDeltaTime<float>();
25 Записывает в Result значение Value
26 Вызывает SpringMath::ExponentialSmoothingApproxQuat(Result, Target, DeltaTime, SmoothingTime)
```

<a id="sym-728940"></a>

## FRigVMFunction_SpringDampFloat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_SpringMath.cpp, строка 29 · function

```
FRigVMFunction_SpringDampFloat_Execute()
```

AST · строки 29–33

```
31 Объявляет — float DeltaTime = ExecuteContext.GetDeltaTime<float>();
32 Вызывает SpringMath::CriticalSpringDamper(Value, ValueVelocity, Target, SmoothingTime, DeltaTime)
```

<a id="sym-728941"></a>

## FRigVMFunction_SpringDampVector_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_SpringMath.cpp, строка 35 · function

```
FRigVMFunction_SpringDampVector_Execute()
```

AST · строки 35–39

```
37 Объявляет — float DeltaTime = ExecuteContext.GetDeltaTime<float>();
38 Вызывает SpringMath::CriticalSpringDamper(Value, ValueVelocity, Target, SmoothingTime, DeltaTime)
```

<a id="sym-728942"></a>

## FRigVMFunction_SpringDampQuat_Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMFunction_SpringMath.cpp, строка 41 · function

```
FRigVMFunction_SpringDampQuat_Execute()
```

AST · строки 41–45

```
43 Объявляет — float DeltaTime = ExecuteContext.GetDeltaTime<float>();
44 Вызывает SpringMath::CriticalSpringDamperQuat(Value, ValueVelocity, Target, SmoothingTime, DeltaTime)
```

<a id="sym-728943"></a>

## FRigVMMirrorSettings::MirrorTransform

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMMathLibrary.cpp, строка 12 · function

```
FTransform FRigVMMirrorSettings::MirrorTransform(const FTransform & InTransform) const
```

AST · строки 12–48

```
14 Объявляет — FTransform Transform = InTransform;
15 Объявляет — FQuat Quat = Transform.GetRotation();
17 Вызывает Transform.SetLocation(MirrorVector(Transform.GetLocation()))
19 Выбор ветви — switch (AxisToFlip)
21   Ветка EAxis::X
23     Объявляет — FVector Y = MirrorVector(Quat.GetAxisY());
24     Объявляет — FVector Z = MirrorVector(Quat.GetAxisZ());
25     Объявляет — FMatrix Rotation = FRotationMatrix::MakeFromYZ(Y, Z);
26     Вызывает Transform.SetRotation(FQuat(Rotation))
27     Выходит из ближайшего цикла или switch — break;
29   Ветка EAxis::Y
31     Объявляет — FVector X = MirrorVector(Quat.GetAxisX());
32     Объявляет — FVector Z = MirrorVector(Quat.GetAxisZ());
33     Объявляет — FMatrix Rotation = FRotationMatrix::MakeFromXZ(X, Z);
34     Вызывает Transform.SetRotation(FQuat(Rotation))
35     Выходит из ближайшего цикла или switch — break;
37   Ветка default
39     Объявляет — FVector X = MirrorVector(Quat.GetAxisX());
40     Объявляет — FVector Y = MirrorVector(Quat.GetAxisY());
41     Объявляет — FMatrix Rotation = FRotationMatrix::MakeFromXY(X, Y);
42     Вызывает Transform.SetRotation(FQuat(Rotation))
43     Выходит из ближайшего цикла или switch — break;
47 Возвращает Transform
```

<a id="sym-728944"></a>

## FRigVMMirrorSettings::MirrorVector

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMMathLibrary.cpp, строка 50 · function

```
FVector FRigVMMirrorSettings::MirrorVector(const FVector & InVector) const
```

AST · строки 50–55

```
52 Объявляет — FVector Axis = FVector::ZeroVector;
53 Вызывает Axis.SetComponentForAxis(MirrorAxis, 1.f)
54 Возвращает InVector.MirrorByVector(Axis)
```

<a id="sym-728945"></a>

## FRigVMSimPoint::IntegrateVerlet

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMMathLibrary.cpp, строка 57 · function

```
FRigVMSimPoint FRigVMSimPoint::IntegrateVerlet(const FVector & InForce,float InBlend,float InDeltaTime) const
```

AST · строки 57–66

```
59 Объявляет — FRigVMSimPoint Point = *this;
60 Если (Point.Mass > SMALL_NUMBER)
62   Записывает в Point.LinearVelocity значение FMath::Lerp<FVector>(Point.LinearVelocity, InForce / Point.Mass, FMath::Clamp<float>(InBlend * InDeltaTime, 0.f, 1.f)) * FMath::Clamp<float>(1.f - LinearDamping, 0.f, 1.f)
63   Записывает в Point.Position значение Point.Position + Point.LinearVelocity * InDeltaTime
65 Возвращает Point
```

<a id="sym-728946"></a>

## FRigVMSimPoint::IntegrateSemiExplicitEuler

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMMathLibrary.cpp, строка 68 · function

```
FRigVMSimPoint FRigVMSimPoint::IntegrateSemiExplicitEuler(const FVector & InForce,float InDeltaTime) const
```

AST · строки 68–78

```
70 Объявляет — FRigVMSimPoint Point = *this;
71 Если (Point.Mass > SMALL_NUMBER)
73   Обновляет Point.LinearVelocity операцией += с InForce * InDeltaTime / Point.Mass
74   Обновляет Point.LinearVelocity операцией -= с LinearVelocity * LinearDamping
75   Обновляет Point.Position операцией += с Point.LinearVelocity * InDeltaTime
77 Возвращает Point
```

<a id="sym-728947"></a>

## FRigVMMathLibrary::AngleBetween

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMMathLibrary.cpp, строка 80 · function

```
float FRigVMMathLibrary::AngleBetween(const FVector & A,const FVector & B)
```

AST · строки 80–88

```
82 Если (A.IsNearlyZero() || B.IsNearlyZero())
84   Возвращает 0.f
87 Возвращает static_cast<float>(FMath::Acos(FVector::DotProduct(A, B) / (A.Size() * B.Size())))
```

<a id="sym-728948"></a>

## FRigVMMathLibrary::EaseFloat

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMMathLibrary.cpp, строка 90 · function

```
float FRigVMMathLibrary::EaseFloat(float Value,ERigVMAnimEasingType Type)
```

AST · строки 90–251

```
92 Выбор ветви — switch(Type)
94   Ветка ERigVMAnimEasingType::Linear
96     Выходит из ближайшего цикла или switch — break;
98   Ветка ERigVMAnimEasingType::QuadraticEaseIn
100     Записывает в Value значение QuadraticEaseIn(Value)
101     Выходит из ближайшего цикла или switch — break;
103   Ветка ERigVMAnimEasingType::QuadraticEaseOut
105     Записывает в Value значение QuadraticEaseOut(Value)
106     Выходит из ближайшего цикла или switch — break;
108   Ветка ERigVMAnimEasingType::QuadraticEaseInOut
110     Записывает в Value значение QuadraticEaseInOut(Value)
111     Выходит из ближайшего цикла или switch — break;
113   Ветка ERigVMAnimEasingType::CubicEaseIn
115     Записывает в Value значение CubicEaseIn(Value)
116     Выходит из ближайшего цикла или switch — break;
118   Ветка ERigVMAnimEasingType::CubicEaseOut
120     Записывает в Value значение CubicEaseOut(Value)
121     Выходит из ближайшего цикла или switch — break;
123   Ветка ERigVMAnimEasingType::CubicEaseInOut
125     Записывает в Value значение CubicEaseInOut(Value)
126     Выходит из ближайшего цикла или switch — break;
128   Ветка ERigVMAnimEasingType::QuarticEaseIn
130     Записывает в Value значение QuarticEaseIn(Value)
131     Выходит из ближайшего цикла или switch — break;
133   Ветка ERigVMAnimEasingType::QuarticEaseOut
135     Записывает в Value значение QuarticEaseOut(Value)
136     Выходит из ближайшего цикла или switch — break;
138   Ветка ERigVMAnimEasingType::QuarticEaseInOut
140     Записывает в Value значение QuarticEaseInOut(Value)
141     Выходит из ближайшего цикла или switch — break;
143   Ветка ERigVMAnimEasingType::QuinticEaseIn
145     Записывает в Value значение QuinticEaseIn(Value)
146     Выходит из ближайшего цикла или switch — break;
148   Ветка ERigVMAnimEasingType::QuinticEaseOut
150     Записывает в Value значение QuinticEaseOut(Value)
151     Выходит из ближайшего цикла или switch — break;
153   Ветка ERigVMAnimEasingType::QuinticEaseInOut
155     Записывает в Value значение QuinticEaseInOut(Value)
156     Выходит из ближайшего цикла или switch — break;
158   Ветка ERigVMAnimEasingType::SineEaseIn
160     Записывает в Value значение SineEaseIn(Value)
161     Выходит из ближайшего цикла или switch — break;
163   Ветка ERigVMAnimEasingType::SineEaseOut
165     Записывает в Value значение SineEaseOut(Value)
166     Выходит из ближайшего цикла или switch — break;
168   Ветка ERigVMAnimEasingType::SineEaseInOut
170     Записывает в Value значение SineEaseInOut(Value)
171     Выходит из ближайшего цикла или switch — break;
173   Ветка ERigVMAnimEasingType::CircularEaseIn
175     Записывает в Value значение CircularEaseIn(Value)
176     Выходит из ближайшего цикла или switch — break;
178   Ветка ERigVMAnimEasingType::CircularEaseOut
180     Записывает в Value значение CircularEaseOut(Value)
181     Выходит из ближайшего цикла или switch — break;
183   Ветка ERigVMAnimEasingType::CircularEaseInOut
185     Записывает в Value значение CircularEaseInOut(Value)
186     Выходит из ближайшего цикла или switch — break;
188   Ветка ERigVMAnimEasingType::ExponentialEaseIn
190     Записывает в Value значение ExponentialEaseIn(Value)
191     Выходит из ближайшего цикла или switch — break;
193   Ветка ERigVMAnimEasingType::ExponentialEaseOut
195     Записывает в Value значение ExponentialEaseOut(Value)
196     Выходит из ближайшего цикла или switch — break;
198   Ветка ERigVMAnimEasingType::ExponentialEaseInOut
200     Записывает в Value значение ExponentialEaseInOut(Value)
201     Выходит из ближайшего цикла или switch — break;
203   Ветка ERigVMAnimEasingType::ElasticEaseIn
205     Записывает в Value значение ElasticEaseIn(Value)
206     Выходит из ближайшего цикла или switch — break;
208   Ветка ERigVMAnimEasingType::ElasticEaseOut
210     Записывает в Value значение ElasticEaseOut(Value)
211     Выходит из ближайшего цикла или switch — break;
213   Ветка ERigVMAnimEasingType::ElasticEaseInOut
215     Записывает в Value значение ElasticEaseInOut(Value)
216     Выходит из ближайшего цикла или switch — break;
218   Ветка ERigVMAnimEasingType::BackEaseIn
220     Записывает в Value значение BackEaseIn(Value)
221     Выходит из ближайшего цикла или switch — break;
223   Ветка ERigVMAnimEasingType::BackEaseOut
225     Записывает в Value значение BackEaseOut(Value)
226     Выходит из ближайшего цикла или switch — break;
228   Ветка ERigVMAnimEasingType::BackEaseInOut
230     Записывает в Value значение BackEaseInOut(Value)
231     Выходит из ближайшего цикла или switch — break;
233   Ветка ERigVMAnimEasingType::BounceEaseIn
235     Записывает в Value значение BounceEaseIn(Value)
236     Выходит из ближайшего цикла или switch — break;
238   Ветка ERigVMAnimEasingType::BounceEaseOut
240     Записывает в Value значение BounceEaseOut(Value)
241     Выходит из ближайшего цикла или switch — break;
243   Ветка ERigVMAnimEasingType::BounceEaseInOut
245     Записывает в Value значение BounceEaseInOut(Value)
246     Выходит из ближайшего цикла или switch — break;
250 Возвращает Value
```

<a id="sym-728949"></a>

## FRigVMMathLibrary::LerpTransform

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMMathLibrary.cpp, строка 253 · function

```
FTransform FRigVMMathLibrary::LerpTransform(const FTransform & A,const FTransform & B,float T)
```

AST · строки 253–260

```
255 Объявляет — FTransform Result = FTransform::Identity;
256 Вызывает Result.SetLocation(FMath::Lerp<FVector>(A.GetLocation(), B.GetLocation(), T))
257 Вызывает Result.SetRotation(FQuat::Slerp(A.GetRotation(), B.GetRotation(), T))
258 Вызывает Result.SetScale3D(FMath::Lerp<FVector>(A.GetScale3D(), B.GetScale3D(), T))
259 Возвращает Result
```

<a id="sym-728950"></a>

## FRigVMMathLibrary::ClampSpatially

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMMathLibrary.cpp, строка 262 · function

```
FVector FRigVMMathLibrary::ClampSpatially(const FVector & Value,EAxis::Type Axis,ERigVMClampSpatialMode::Type Type,float Minimum,float Maximum,FTransform Space)
```

AST · строки 262–421

```
264 Объявляет — FVector Local = Space.InverseTransformPosition(Value);
266 Объявляет — auto Clamp = [](float InValue, float InMinimum, float InMaximum) { if(InMaximum <= InMinimum || InMaximum < SMALL_NUMBER) { return FMath::Max<float>(InValue, InMinimum); } return FMath::Clamp<float>(InValue, InMinimum, InMaximum); };
275 Объявляет — auto CollidePlane = [Clamp, &Local, Axis, Minimum, &Maximum] { switch (Axis) { case EAxis::X: { Local.X = Clamp((float)Local.X, Minimum, Maximum); break; } case EAxis::Y: { Local.Y = Clamp((float)Local.Y, Minimum, Maximum); break; } default: { Local.Z = Clamp((float)Local.Z, Minimum, Maximum); break; } } };
297 Объявляет — auto CollideCylinder = [Clamp, &Local, Axis, Minimum, &Maximum] { switch (Axis) { case EAxis::X: { FVector OnPlane = Local * FVector(0.f, 1.f, 1.f); if (!OnPlane.IsNearlyZero()) { const float Length = (float)OnPlane.Size(); OnPlane = OnPlane * Clamp(Length, Minimum, Maximum) / Length; Local.Y = OnPlane.Y; Local.Z = OnPlane.Z; } break; } case EAxis::Y: { FVector OnPlane = Local * FVector(1.f, 0.f, 1.f); if (!OnPlane.IsNearlyZero()) { const float Length = (float)OnPlane.Size(); OnPlane = OnPlane * Clamp(Length, Minimum, Maximum) / Length; Local.X = OnPlane.X; Local.Z = OnPlane.Z; } break; } default: { FVector OnPlane = Local * FVector(1.f, 1.f, 0.f); if (!OnPlane.IsNearlyZero()) { const float Length = (float)OnPlane.Size(); OnPlane = OnPlane * Clamp(Length, Minimum, Maximum) / Length; Local.X = OnPlane.X; Local.Y = OnPlane.Y; } break; } } };
340 Объявляет — auto CollideSphere = [Clamp, &Local, Minimum, &Maximum] { if (!Local.IsNearlyZero()) { const float Length = (float)Local.Size(); Local = Local * Clamp(Length, Minimum, Maximum) / Length; } };
349 Выбор ветви — switch (Type)
351   Ветка ERigVMClampSpatialMode::Plane
353     Вызывает CollidePlane()
354     Выходит из ближайшего цикла или switch — break;
356   Ветка ERigVMClampSpatialMode::Capsule
358     Объявляет — const float Radius = Minimum;
359     Если (Maximum < Radius * 2.f)
361       Записывает в Maximum значение 0.f
362       Вызывает CollideSphere()
363       Выходит из ближайшего цикла или switch — break;
366     Объявляет — const float Length = FMath::Max(Maximum, Radius * 2);
367     Объявляет — const float HalfLength = Length * 0.5f;
368     Объявляет — const float HalfCylinderLength = HalfLength - Radius;
370     Объявляет — FVector Normal = FVector::XAxisVector;
371     Выбор ветви — switch (Axis)
373       Ветка EAxis::X
375         Выходит из ближайшего цикла или switch — break;
377       Ветка EAxis::Y
379         Записывает в Normal значение FVector::YAxisVector
380         Выходит из ближайшего цикла или switch — break;
382       Ветка default
384         Записывает в Normal значение FVector::ZAxisVector
385         Выходит из ближайшего цикла или switch — break;
389     Объявляет — const double DotOnNormal = Normal.Dot(Local);
392     Если (FMath::Abs(DotOnNormal) < HalfCylinderLength)
394       Записывает в Maximum значение 0.f
395       Вызывает CollideCylinder()
396       Выходит из ближайшего цикла или switch — break;
400     Объявляет — const FVector LocalSphereCenter = Normal * FMath::Sign(DotOnNormal) * HalfCylinderLength;
401     Записывает в Space значение FTransform(LocalSphereCenter) * Space
402     Записывает в Local значение Space.InverseTransformPosition(Value)
403     Вызывает CollideSphere()
404     Выходит из ближайшего цикла или switch — break;
406   Ветка ERigVMClampSpatialMode::Cylinder
408     Вызывает CollideCylinder()
409     Выходит из ближайшего цикла или switch — break;
411   Ветка default
412   Ветка ERigVMClampSpatialMode::Sphere
414     Вызывает CollideSphere()
415     Выходит из ближайшего цикла или switch — break;
420 Возвращает Space.TransformPosition(Local)
```

<a id="sym-728951"></a>

## FRigVMMathLibrary::ClampSpatially::__anon46f803360102

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMMathLibrary.cpp, строка 267 · function

```
FRigVMMathLibrary::ClampSpatially::__anon46f803360102(float InValue, float InMinimum, float InMaximum)
```

Лямбда AST · строки 267–273

```
266 Захват лямбды — []
268 Если (InMaximum <= InMinimum || InMaximum < SMALL_NUMBER)
270   Возвращает FMath::Max<float>(InValue, InMinimum)
272 Возвращает FMath::Clamp<float>(InValue, InMinimum, InMaximum)
```

<a id="sym-728952"></a>

## FRigVMMathLibrary::ClampSpatially::__anon46f803360202

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMMathLibrary.cpp, строка 276 · function

```
FRigVMMathLibrary::ClampSpatially::__anon46f803360202
```

Лямбда AST · строки 276–295

```
275 Захват лямбды — [Clamp, &Local, Axis, Minimum, &Maximum]
277 Выбор ветви — switch (Axis)
279   Ветка EAxis::X
281     Записывает в Local.X значение Clamp((float)Local.X, Minimum, Maximum)
282     Выходит из ближайшего цикла или switch — break;
284   Ветка EAxis::Y
286     Записывает в Local.Y значение Clamp((float)Local.Y, Minimum, Maximum)
287     Выходит из ближайшего цикла или switch — break;
289   Ветка default
291     Записывает в Local.Z значение Clamp((float)Local.Z, Minimum, Maximum)
292     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-728953"></a>

## FRigVMMathLibrary::ClampSpatially::__anon46f803360302

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMMathLibrary.cpp, строка 298 · function

```
FRigVMMathLibrary::ClampSpatially::__anon46f803360302
```

Лямбда AST · строки 298–338

```
297 Захват лямбды — [Clamp, &Local, Axis, Minimum, &Maximum]
299 Выбор ветви — switch (Axis)
301   Ветка EAxis::X
303     Объявляет — FVector OnPlane = Local * FVector(0.f, 1.f, 1.f);
304     Если (!OnPlane.IsNearlyZero())
306       Объявляет — const float Length = (float)OnPlane.Size();
307       Записывает в OnPlane значение OnPlane * Clamp(Length, Minimum, Maximum) / Length
308       Записывает в Local.Y значение OnPlane.Y
309       Записывает в Local.Z значение OnPlane.Z
311     Выходит из ближайшего цикла или switch — break;
313   Ветка EAxis::Y
315     Объявляет — FVector OnPlane = Local * FVector(1.f, 0.f, 1.f);
316     Если (!OnPlane.IsNearlyZero())
318       Объявляет — const float Length = (float)OnPlane.Size();
319       Записывает в OnPlane значение OnPlane * Clamp(Length, Minimum, Maximum) / Length
320       Записывает в Local.X значение OnPlane.X
321       Записывает в Local.Z значение OnPlane.Z
323     Выходит из ближайшего цикла или switch — break;
325   Ветка default
327     Объявляет — FVector OnPlane = Local * FVector(1.f, 1.f, 0.f);
328     Если (!OnPlane.IsNearlyZero())
330       Объявляет — const float Length = (float)OnPlane.Size();
331       Записывает в OnPlane значение OnPlane * Clamp(Length, Minimum, Maximum) / Length
332       Записывает в Local.X значение OnPlane.X
333       Записывает в Local.Y значение OnPlane.Y
335     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-728954"></a>

## FRigVMMathLibrary::ClampSpatially::__anon46f803360402

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMMathLibrary.cpp, строка 341 · function

```
FRigVMMathLibrary::ClampSpatially::__anon46f803360402
```

Лямбда AST · строки 341–347

```
340 Захват лямбды — [Clamp, &Local, Minimum, &Maximum]
342 Если (!Local.IsNearlyZero())
344   Объявляет — const float Length = (float)Local.Size();
345   Записывает в Local значение Local * Clamp(Length, Minimum, Maximum) / Length
```

<a id="sym-728955"></a>

## FRigVMMathLibrary::FindQuatBetweenVectors

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMMathLibrary.cpp, строка 423 · function

```
FQuat FRigVMMathLibrary::FindQuatBetweenVectors(const FVector & A,const FVector & B)
```

AST · строки 423–426

```
425 Возвращает FindQuatBetweenNormals(A.GetSafeNormal(), B.GetSafeNormal())
```

<a id="sym-728956"></a>

## FRigVMMathLibrary::FindQuatBetweenNormals

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMMathLibrary.cpp, строка 428 · function

```
FQuat FRigVMMathLibrary::FindQuatBetweenNormals(const FVector & A,const FVector & B)
```

AST · строки 428–462

```
430 Объявляет — const FQuat::FReal Dot = FVector::DotProduct(A, B);
431 Объявляет — FQuat::FReal W = 1 + Dot;
432 Объявляет — FQuat Result;
434 Если (W < SMALL_NUMBER)
437   Записывает в W значение 2 - W
438   Записывает в Result значение FQuat( -A.Y * B.Z + A.Z * B.Y, -A.Z * B.X + A.X * B.Z, -A.X * B.Y + A.Y * B.X, W).GetNormalized()
444   Объявляет — const FVector Normal = FMath::Abs(A.X) > FMath::Abs(A.Y) ? FVector(0.f, 1.f, 0.f) : FVector(1.f, 0.f, 0.f);
446   Объявляет — const FVector BiNormal = FVector::CrossProduct(A, Normal);
447   Объявляет — const FVector TauNormal = FVector::CrossProduct(A, BiNormal);
448   Записывает в Result значение Result * FQuat(TauNormal, PI)
450 Иначе
453   Записывает в Result значение FQuat( A.Y * B.Z - A.Z * B.Y, A.Z * B.X - A.X * B.Z, A.X * B.Y - A.Y * B.X, W)
460 Вызывает Result.Normalize()
461 Возвращает Result
```

<a id="sym-728957"></a>

## FRigVMMathLibrary::GetEquivalentEulerAngle

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMMathLibrary.cpp, строка 464 · function

```
FVector FRigVMMathLibrary::GetEquivalentEulerAngle(const FVector & InEulerAngle,const EEulerRotationOrder & InOrder)
```

AST · строки 464–505

```
466 Объявляет — FVector TheOtherAngle;
468 Выбор ветви — switch (InOrder)
470   Ветка EEulerRotationOrder::XYZ
471     Записывает в TheOtherAngle.X значение InEulerAngle.X + 180
472     Записывает в TheOtherAngle.Y значение 180 - InEulerAngle.Y
473     Записывает в TheOtherAngle.Z значение InEulerAngle.Z + 180
474     Выходит из ближайшего цикла или switch — break;
475   Ветка EEulerRotationOrder::XZY
476     Записывает в TheOtherAngle.X значение InEulerAngle.X + 180
477     Записывает в TheOtherAngle.Z значение 180 - InEulerAngle.Z
478     Записывает в TheOtherAngle.Y значение InEulerAngle.Y + 180
479     Выходит из ближайшего цикла или switch — break;
480   Ветка EEulerRotationOrder::YXZ
481     Записывает в TheOtherAngle.Y значение InEulerAngle.Y + 180
482     Записывает в TheOtherAngle.X значение 180 - InEulerAngle.X
483     Записывает в TheOtherAngle.Z значение InEulerAngle.Z + 180
484     Выходит из ближайшего цикла или switch — break;
485   Ветка EEulerRotationOrder::YZX
486     Записывает в TheOtherAngle.Y значение InEulerAngle.Y + 180
487     Записывает в TheOtherAngle.Z значение 180 - InEulerAngle.Z
488     Записывает в TheOtherAngle.X значение InEulerAngle.X + 180
489     Выходит из ближайшего цикла или switch — break;
490   Ветка EEulerRotationOrder::ZXY
491     Записывает в TheOtherAngle.Z значение InEulerAngle.Z + 180
492     Записывает в TheOtherAngle.X значение 180 - InEulerAngle.X
493     Записывает в TheOtherAngle.Y значение InEulerAngle.Y + 180
494     Выходит из ближайшего цикла или switch — break;
495   Ветка EEulerRotationOrder::ZYX
496     Записывает в TheOtherAngle.Z значение InEulerAngle.Z + 180
497     Записывает в TheOtherAngle.Y значение 180 - InEulerAngle.Y
498     Записывает в TheOtherAngle.X значение InEulerAngle.X + 180
499     Выходит из ближайшего цикла или switch — break;
500 Операция — ;
502 Вызывает TheOtherAngle.UnwindEuler()
504 Возвращает TheOtherAngle
```

<a id="sym-728958"></a>

## FRigVMMathLibrary::ChooseBetterEulerAngleForAxisFilter

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMMathLibrary.cpp, строка 507 · function

```
FVector & FRigVMMathLibrary::ChooseBetterEulerAngleForAxisFilter(const FVector & Base,FVector & A,FVector & B)
```

Границы Ctags · строки 507–514

```
510 Объявляет — const double Diff1 = (A - Base).GetAbs().Dot(FVector::OneVector);
511 Объявляет — const double Diff2 = (B - Base).GetAbs().Dot(FVector::OneVector);
513 Возвращает Diff1 < Diff2 ? A : B
```

<a id="sym-728959"></a>

## FRigVMMathLibrary::FourPointBezier

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMMathLibrary.cpp, строка 516 · function

```
void FRigVMMathLibrary::FourPointBezier(const FRigVMFourPointBezier & Bezier,float T,FVector & OutPosition,FVector & OutTangent)
```

Передаёт управление FourPointBezier с аргументами Bezier.A, Bezier.B, Bezier.C, Bezier.D, T, OutPosition, OutTangent. Сам вызов записан как отдельная инструкция.

AST · строки 516–519

```
518 Вызывает FourPointBezier(Bezier.A, Bezier.B, Bezier.C, Bezier.D, T, OutPosition, OutTangent)
```

<a id="sym-728960"></a>

## FRigVMMathLibrary::FourPointBezier

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/Math/RigVMMathLibrary.cpp, строка 521 · function

```
void FRigVMMathLibrary::FourPointBezier(const FVector & A,const FVector & B,const FVector & C,const FVector & D,float T,FVector & OutPosition,FVector & OutTangent)
```

AST · строки 521–530

```
523 Объявляет — const FVector AB = FMath::Lerp<FVector>(A, B, T);
524 Объявляет — const FVector BC = FMath::Lerp<FVector>(B, C, T);
525 Объявляет — const FVector CD = FMath::Lerp<FVector>(C, D, T);
526 Объявляет — const FVector ABBC = FMath::Lerp<FVector>(AB, BC, T);
527 Объявляет — const FVector BCCD = FMath::Lerp<FVector>(BC, CD, T);
528 Записывает в OutPosition значение FMath::Lerp<FVector>(ABBC, BCCD, T)
529 Записывает в OutTangent значение (BCCD - ABBC).GetSafeNormal()
```

<a id="sym-728961"></a>

## FRigVMDispatch_ArrayBase::GetFactoryDispatchForOpCode

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 17 · function

```
UScriptStruct * FRigVMDispatch_ArrayBase::GetFactoryDispatchForOpCode(ERigVMOpCode InOpCode)
```

AST · строки 17–91

```
19 Выбор ветви — switch(InOpCode)
21   Ветка ERigVMOpCode::ArrayReset
23     Возвращает FRigVMDispatch_ArrayReset::StaticStruct()
25   Ветка ERigVMOpCode::ArrayGetNum
27     Возвращает FRigVMDispatch_ArrayGetNum::StaticStruct()
29   Ветка ERigVMOpCode::ArraySetNum
31     Возвращает FRigVMDispatch_ArraySetNum::StaticStruct()
33   Ветка ERigVMOpCode::ArrayGetAtIndex
35     Возвращает FRigVMDispatch_ArrayGetAtIndex::StaticStruct()
37   Ветка ERigVMOpCode::ArraySetAtIndex
39     Возвращает FRigVMDispatch_ArraySetAtIndex::StaticStruct()
41   Ветка ERigVMOpCode::ArrayAdd
43     Возвращает FRigVMDispatch_ArrayAdd::StaticStruct()
45   Ветка ERigVMOpCode::ArrayInsert
47     Возвращает FRigVMDispatch_ArrayInsert::StaticStruct()
49   Ветка ERigVMOpCode::ArrayRemove
51     Возвращает FRigVMDispatch_ArrayRemove::StaticStruct()
53   Ветка ERigVMOpCode::ArrayFind
55     Возвращает FRigVMDispatch_ArrayFind::StaticStruct()
57   Ветка ERigVMOpCode::ArrayAppend
59     Возвращает FRigVMDispatch_ArrayAppend::StaticStruct()
61   Ветка ERigVMOpCode::ArrayClone
63     Возвращает FRigVMDispatch_ArrayClone::StaticStruct()
65   Ветка ERigVMOpCode::ArrayIterator
67     Возвращает FRigVMDispatch_ArrayIterator::StaticStruct()
69   Ветка ERigVMOpCode::ArrayUnion
71     Возвращает FRigVMDispatch_ArrayUnion::StaticStruct()
73   Ветка ERigVMOpCode::ArrayDifference
75     Возвращает FRigVMDispatch_ArrayDifference::StaticStruct()
77   Ветка ERigVMOpCode::ArrayIntersection
79     Возвращает FRigVMDispatch_ArrayIntersection::StaticStruct()
81   Ветка ERigVMOpCode::ArrayReverse
83     Возвращает FRigVMDispatch_ArrayReverse::StaticStruct()
85   Ветка default
87     Выходит из ближайшего цикла или switch — break;
90 Возвращает nullptr
```

<a id="sym-728962"></a>

## FRigVMDispatch_ArrayBase::GetFactoryNameForOpCode

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 93 · function

```
FName FRigVMDispatch_ArrayBase::GetFactoryNameForOpCode(ERigVMOpCode InOpCode)
```

AST · строки 93–100

```
95 Если (const UScriptStruct* FactoryStruct = GetFactoryDispatchForOpCode(InOpCode))
97   Возвращает *(DispatchPrefix + FactoryStruct->GetName())
99 Возвращает NAME_None
```

<a id="sym-728963"></a>

## FRigVMDispatch_ArrayBase::GetArgumentDefaultValue

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 102 · function

```
FString FRigVMDispatch_ArrayBase::GetArgumentDefaultValue(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 102–114

```
105 Если (InArgumentName == NumName || InArgumentName == IndexName || InArgumentName == CountName)
109   Объявляет — static const FString ZeroValue = TEXT("0");
110   Возвращает ZeroValue
113 Возвращает FRigVMDispatch_CoreBase::GetArgumentDefaultValue(InArgumentName, InTypeIndex)
```

<a id="sym-728964"></a>

## FRigVMDispatch_ArrayBase::CreateArgumentInfo

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 118 · function

```
FRigVMTemplateArgumentInfo FRigVMDispatch_ArrayBase::CreateArgumentInfo(const FName & InName,ERigVMPinDirection InDirection)
```

AST · строки 118–151

```
120 Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> ArrayCategories = { FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue };
124 Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> ElementCategories = { FRigVMTemplateArgument::ETypeCategory_SingleAnyValue };
128 Если (InName == ArrayName || InName == ValuesName || InName == OtherName || InName == CloneName || InName == ResultName)
130   Возвращает FRigVMTemplateArgumentInfo(InName, InDirection, ArrayCategories)
132 Если (InName == ElementName)
134   Возвращает FRigVMTemplateArgumentInfo(InName, InDirection, ElementCategories)
136 Если (InName == NumName || InName == IndexName || InName == CountName)
138   Возвращает FRigVMTemplateArgumentInfo(InName, InDirection, RigVMTypeUtils::TypeIndex::Int32)
140 Если (InName == SuccessName || InName == IsEmptyName)
142   Возвращает FRigVMTemplateArgumentInfo(InName, InDirection, RigVMTypeUtils::TypeIndex::Bool)
144 Если (InName == RatioName)
146   Возвращает FRigVMTemplateArgumentInfo(InName, InDirection, RigVMTypeUtils::TypeIndex::Float)
149 Вызывает checkNoEntry()
150 Возвращает FRigVMTemplateArgumentInfo(NAME_None, ERigVMPinDirection::Invalid, INDEX_NONE)
```

<a id="sym-728965"></a>

## FRigVMDispatch_ArrayBase::GetArrayHash

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 153 · function

```
TMap<uint32,int32> FRigVMDispatch_ArrayBase::GetArrayHash(FScriptArrayHelper & InArrayHelper,const FArrayProperty * InArrayProperty)
```

AST · строки 153–181

```
155 Объявляет — TMap<uint32, int32> Hash;
156 Вызывает Hash.Reserve(InArrayHelper.Num())
158 Объявляет — const FProperty* ElementProperty = InArrayProperty->Inner;
160 Цикл — for(int32 Index = 0; Index < InArrayHelper.Num(); Index++)
162   Объявляет — uint32 HashValue;
163   Если (ElementProperty->PropertyFlags & CPF_HasGetValueTypeHash)
165     Записывает в HashValue значение ElementProperty->GetValueTypeHash(InArrayHelper.GetRawPtr(Index))
167   Иначе
169     Объявляет — FString Value;
170     Вызывает ElementProperty->ExportTextItem_Direct(Value, InArrayHelper.GetRawPtr(Index), nullptr, nullptr, PPF_None)
171     Записывает в HashValue значение TextKeyUtil::HashString(Value)
174   Если (!Hash.Contains(HashValue))
176     Вызывает Hash.Add(HashValue, Index)
180 Возвращает Hash
```

<a id="sym-728966"></a>

## FRigVMDispatch_ArrayBaseMutable::GetExecuteArguments_Impl

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 185 · function

```
const TArray<FRigVMExecuteArgument> & FRigVMDispatch_ArrayBaseMutable::GetExecuteArguments_Impl(const FRigVMDispatchContext & InContext) const
```

Границы Ctags · строки 185–192

```
188 Объявляет — static const TArray<FRigVMExecuteArgument> Arguments = { {FRigVMStruct::ExecuteContextName, ERigVMPinDirection::IO} };
191 Возвращает Arguments
```

<a id="sym-728967"></a>

## FRigVMDispatch_ArrayMake::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 196 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_ArrayMake::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 196–204

```
198 Если (CachedArgumentInfos.IsEmpty())
200   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(ValuesName, ERigVMPinDirection::Input))
201   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(ArrayName, ERigVMPinDirection::Output))
203 Возвращает CachedArgumentInfos
```

<a id="sym-728968"></a>

## FRigVMDispatch_ArrayMake::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 206 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_ArrayMake::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 206–213

```
208 Вызывает check(InArgumentName == ValuesName || InArgumentName == ArrayName)
209 Возвращает { {ValuesName, InTypeIndex}, {ArrayName, InTypeIndex} }
```

<a id="sym-728969"></a>

## FRigVMDispatch_ArrayMake::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 217 · function

```
FText FRigVMDispatch_ArrayMake::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "ArrayMakeToolTip", "Creates a new array from its elements.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает LOCTEXT("ArrayMakeToolTip", "Creates a new array from its elements.")
```

<a id="sym-728970"></a>

## FRigVMDispatch_ArrayMake::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 222 · function

```
FText FRigVMDispatch_ArrayMake::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 222–233

```
224 Если (InArgumentName == ValuesName)
226   Возвращает LOCTEXT("ArrayMake_ValuesArgumentToolTip", "The elements of the array to create.")
228 Если (InArgumentName == ArrayName)
230   Возвращает LOCTEXT("ArrayMake_ArrayArgumentToolTip", "The resulting array.")
232 Возвращает FText()
```

<a id="sym-728971"></a>

## FRigVMDispatch_ArrayMake::GetArgumentMetaData

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 235 · function

```
FString FRigVMDispatch_ArrayMake::GetArgumentMetaData(const FName & InArgumentName,const FName & InMetaDataKey) const
```

AST · строки 235–242

```
237 Если (InArgumentName == ValuesName && InMetaDataKey == FRigVMStruct::FixedSizeArrayMetaName)
239   Возвращает TrueString
241 Возвращает FRigVMDispatch_ArrayBase::GetArgumentMetaData(InArgumentName, InMetaDataKey)
```

<a id="sym-728972"></a>

## FRigVMDispatch_ArrayMake::GetArgumentDefaultValue

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 244 · function

```
FString FRigVMDispatch_ArrayMake::GetArgumentDefaultValue(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 244–262

```
247 Если (InArgumentName == ValuesName)
249   Объявляет — const TRigVMTypeIndex ElementTypeIndex = FRigVMRegistry::Get().GetBaseTypeFromArrayTypeIndex(InTypeIndex);
250   Объявляет — FString ElementDefaultValue = FRigVMDispatch_ArrayBase::GetArgumentDefaultValue(InArgumentName, ElementTypeIndex);
251   Если (ElementDefaultValue.IsEmpty())
253     Объявляет — static const FString EmptyBracesString = TEXT("()");
254     Записывает в ElementDefaultValue значение EmptyBracesString
258   Возвращает RigVMStringUtils::JoinDefaultValue({ElementDefaultValue})
261 Возвращает FRigVMDispatch_ArrayBase::GetArgumentDefaultValue(InArgumentName, InTypeIndex)
```

<a id="sym-728973"></a>

## FRigVMDispatch_ArrayMake::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 266 · function

```
FName FRigVMDispatch_ArrayMake::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 266–274

```
268 Если (InOperandIndex < InTotalOperands - 1)
270   Возвращает FRigVMBranchInfo::GetFixedArrayLabel(ValuesName, *FString::FromInt(InOperandIndex - 1))
272 Вызывает check(InOperandIndex == (InTotalOperands - 1))
273 Возвращает ArrayName
```

<a id="sym-728974"></a>

## FRigVMDispatch_ArrayMake::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 276 · function

```
void FRigVMDispatch_ArrayMake::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 276–297

```
278 Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Handles.Last().GetProperty());
279 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Handles.Last().GetOutputData());
281 Объявляет — const int32 Num = Handles.Num() - 1;
282 Если (InContext.IsValidArraySize(Num))
284   Вызывает ArrayHelper.Resize(Num)
286   Цикл — for(int32 Index = 0; Index < Num; Index++)
288     Объявляет — const uint8* SourceMemory = Handles[Index].GetInputData();
289     Объявляет — uint8* TargetMemory = ArrayHelper.GetRawPtr(Index);
290     Вызывает URigVMMemoryStorage::CopyProperty(ArrayProperty->Inner, TargetMemory, Handles[Index].GetResolvedProperty(), SourceMemory)
293 Иначе
295   Вызывает ArrayHelper.Resize(0)
```

<a id="sym-728975"></a>

## FRigVMDispatch_ArrayReset::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 301 · function

```
FName FRigVMDispatch_ArrayReset::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 301–305

```
303 Вызывает check(InTotalOperands == 1)
304 Возвращает ArrayName
```

<a id="sym-728976"></a>

## FRigVMDispatch_ArrayReset::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 307 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_ArrayReset::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 307–314

```
309 Если (CachedArgumentInfos.IsEmpty())
311   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(ArrayName, ERigVMPinDirection::IO))
313 Возвращает CachedArgumentInfos
```

<a id="sym-728977"></a>

## FRigVMDispatch_ArrayReset::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 316 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_ArrayReset::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 316–322

```
318 Вызывает check(InArgumentName == ArrayName)
319 Возвращает { {ArrayName, InTypeIndex} }
```

<a id="sym-728978"></a>

## FRigVMDispatch_ArrayReset::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 324 · function

```
void FRigVMDispatch_ArrayReset::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 324–329

```
326 Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Handles[0].GetProperty());
327 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Handles[0].GetOutputData());
328 Вызывает ArrayHelper.Resize(0)
```

<a id="sym-728979"></a>

## FRigVMDispatch_ArrayReset::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 333 · function

```
FText FRigVMDispatch_ArrayReset::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "ArrayResetToolTip", "Removes all elements from an array.\nModifies the input array.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает LOCTEXT("ArrayResetToolTip", "Removes all elements from an array.\nModifies the input array.")
```

<a id="sym-728980"></a>

## FRigVMDispatch_ArrayReset::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 338 · function

```
FText FRigVMDispatch_ArrayReset::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 338–345

```
340 Если (InArgumentName == ArrayName)
342   Возвращает LOCTEXT("ArrayReset_ArrayArgumentToolTip", "The array to be cleared.")
344 Возвращает FText()
```

<a id="sym-728981"></a>

## FRigVMDispatch_ArrayGetNum::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 351 · function

```
FName FRigVMDispatch_ArrayGetNum::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 351–359

```
353 Объявляет — static const FLazyName ArgumentNames[] = { ArrayName, NumName };
357 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
358 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-728982"></a>

## FRigVMDispatch_ArrayGetNum::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 361 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_ArrayGetNum::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 361–369

```
363 Если (CachedArgumentInfos.IsEmpty())
365   Вызывает CachedArgumentInfos.Emplace( CreateArgumentInfo(ArrayName, ERigVMPinDirection::Input) )
366   Вызывает CachedArgumentInfos.Emplace( CreateArgumentInfo(NumName, ERigVMPinDirection::Output) )
368 Возвращает CachedArgumentInfos
```

<a id="sym-728983"></a>

## FRigVMDispatch_ArrayGetNum::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 371 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_ArrayGetNum::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 371–378

```
373 Вызывает check(InArgumentName == ArrayName)
374 Возвращает { {ArrayName, InTypeIndex}, {NumName, RigVMTypeUtils::TypeIndex::Int32} }
```

<a id="sym-728984"></a>

## FRigVMDispatch_ArrayGetNum::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 380 · function

```
void FRigVMDispatch_ArrayGetNum::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 380–386

```
382 Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Handles[0].GetResolvedProperty());
383 Объявляет — const FScriptArrayHelper ArrayHelper(ArrayProperty, Handles[0].GetInputData());
384 Объявляет — int32* Num = (int32*)Handles[1].GetOutputData();
385 Записывает в *Num значение ArrayHelper.Num()
```

<a id="sym-728985"></a>

## FRigVMDispatch_ArrayGetNum::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 390 · function

```
FText FRigVMDispatch_ArrayGetNum::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "ArrayGetNumToolTip", "Returns the number of elements of an array". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает LOCTEXT("ArrayGetNumToolTip", "Returns the number of elements of an array")
```

<a id="sym-728986"></a>

## FRigVMDispatch_ArrayGetNum::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 395 · function

```
FText FRigVMDispatch_ArrayGetNum::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 395–406

```
397 Если (InArgumentName == ArrayName)
399   Возвращает LOCTEXT("ArrayGetNum_ArrayArgumentToolTip", "The array to retrieve the size for.")
401 Если (InArgumentName == NumName)
403   Возвращает LOCTEXT("ArrayGetNum_NumArgumentToolTip", "The size of the input array.")
405 Возвращает FText()
```

<a id="sym-728987"></a>

## FRigVMDispatch_ArraySetNum::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 412 · function

```
FName FRigVMDispatch_ArraySetNum::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 412–420

```
414 Объявляет — static const FLazyName ArgumentNames[] = { ArrayName, NumName };
418 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
419 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-728988"></a>

## FRigVMDispatch_ArraySetNum::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 422 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_ArraySetNum::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 422–430

```
424 Если (CachedArgumentInfos.IsEmpty())
426   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(ArrayName, ERigVMPinDirection::IO))
427   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(NumName, ERigVMPinDirection::Input))
428 Операция — ;
429 Возвращает CachedArgumentInfos
```

<a id="sym-728989"></a>

## FRigVMDispatch_ArraySetNum::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 432 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_ArraySetNum::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 432–439

```
434 Вызывает check(InArgumentName == ArrayName)
435 Возвращает { {ArrayName, InTypeIndex}, {NumName, RigVMTypeUtils::TypeIndex::Int32} }
```

<a id="sym-728990"></a>

## FRigVMDispatch_ArraySetNum::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 441 · function

```
void FRigVMDispatch_ArraySetNum::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 441–450

```
443 Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Handles[0].GetProperty());
444 Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, Handles[0].GetOutputData());
445 Объявляет — const int32* Num = (const int32*)Handles[1].GetInputData();
446 Если (InContext.IsValidArraySize(*Num))
448   Вызывает ArrayHelper.Resize(*Num)
```

<a id="sym-728991"></a>

## FRigVMDispatch_ArraySetNum::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 454 · function

```
FText FRigVMDispatch_ArraySetNum::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "ArraySetNumToolTip", "Sets the numbers of elements of an array.\nModifies the input array.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–457

```
456 Возвращает LOCTEXT("ArraySetNumToolTip", "Sets the numbers of elements of an array.\nModifies the input array.")
```

<a id="sym-728992"></a>

## FRigVMDispatch_ArraySetNum::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 459 · function

```
FText FRigVMDispatch_ArraySetNum::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 459–470

```
461 Если (InArgumentName == ArrayName)
463   Возвращает LOCTEXT("ArraySetNum_ArrayArgumentToolTip", "The array to set the size for.")
465 Если (InArgumentName == NumName)
467   Возвращает LOCTEXT("ArraySetNum_NumArgumentToolTip", "The new size of the array.")
469 Возвращает FText()
```

<a id="sym-728993"></a>

## FRigVMDispatch_ArrayIsEmpty::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 476 · function

```
FName FRigVMDispatch_ArrayIsEmpty::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 476–484

```
478 Объявляет — static const FLazyName ArgumentNames[] = { ArrayName, IsEmptyName };
482 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
483 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-728994"></a>

## FRigVMDispatch_ArrayIsEmpty::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 486 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_ArrayIsEmpty::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 486–494

```
488 Если (CachedArgumentInfos.IsEmpty())
490   Вызывает CachedArgumentInfos.Emplace( CreateArgumentInfo(ArrayName, ERigVMPinDirection::Input) )
491   Вызывает CachedArgumentInfos.Emplace( CreateArgumentInfo(IsEmptyName, ERigVMPinDirection::Output) )
493 Возвращает CachedArgumentInfos
```

<a id="sym-728995"></a>

## FRigVMDispatch_ArrayIsEmpty::OnNewArgumentType

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 496 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_ArrayIsEmpty::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 496–503

```
498 Вызывает check(InArgumentName == ArrayName)
499 Возвращает { {ArrayName, InTypeIndex}, {IsEmptyName, RigVMTypeUtils::TypeIndex::Bool} }
```

<a id="sym-728996"></a>

## FRigVMDispatch_ArrayIsEmpty::Execute

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 505 · function

```
void FRigVMDispatch_ArrayIsEmpty::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray Predicates)
```

AST · строки 505–511

```
507 Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(Handles[0].GetResolvedProperty());
508 Объявляет — const FScriptArrayHelper ArrayHelper(ArrayProperty, Handles[0].GetInputData());
509 Объявляет — bool* IsEmpty = (bool*)Handles[1].GetOutputData();
510 Записывает в *IsEmpty значение ArrayHelper.Num() == 0
```

<a id="sym-728997"></a>

## FRigVMDispatch_ArrayIsEmpty::GetNodeTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 515 · function

```
FText FRigVMDispatch_ArrayIsEmpty::GetNodeTooltip(const FRigVMTemplateTypeMap & InTypes) const
```

Возвращает результат LOCTEXT с аргументами "ArrayIsEmptyToolTip", "Returns true if the array is empty". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–518

```
517 Возвращает LOCTEXT("ArrayIsEmptyToolTip", "Returns true if the array is empty")
```

<a id="sym-728998"></a>

## FRigVMDispatch_ArrayIsEmpty::GetArgumentTooltip

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 520 · function

```
FText FRigVMDispatch_ArrayIsEmpty::GetArgumentTooltip(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex) const
```

AST · строки 520–531

```
522 Если (InArgumentName == ArrayName)
524   Возвращает LOCTEXT("ArrayIsEmpty_ArrayArgumentToolTip", "The array to check for emptiness.")
526 Если (InArgumentName == IsEmptyName)
528   Возвращает LOCTEXT("ArrayIsEmpty_NumArgumentToolTip", "True if the array is empty.")
530 Возвращает FText()
```

<a id="sym-728999"></a>

## FRigVMDispatch_ArrayInit::GetArgumentNameForOperandIndex

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 537 · function

```
FName FRigVMDispatch_ArrayInit::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 537–546

```
539 Объявляет — static const FLazyName ArgumentNames[] = { ArrayName, NumName, ElementName };
544 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
545 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-729000"></a>

## FRigVMDispatch_ArrayInit::GetArgumentInfos

Plugins/Runtime/RigVM/Source/RigVM/Private/RigVMFunctions/RigVMDispatch_Array.cpp, строка 548 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_ArrayInit::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 548–557

```
550 Если (CachedArgumentInfos.IsEmpty())
552   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(ArrayName, ERigVMPinDirection::IO))
553   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(NumName, ERigVMPinDirection::Input))
554   Вызывает CachedArgumentInfos.Emplace(CreateArgumentInfo(ElementName, ERigVMPinDirection::Input))
555 Операция — ;
556 Возвращает CachedArgumentInfos
```

