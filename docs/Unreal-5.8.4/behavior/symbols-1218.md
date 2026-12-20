# Записи 1217001–1218000

[По модулям](README.md) · [Предыдущий том](symbols-1217.md) · [Следующий том](symbols-1219.md)

<a id="sym-1217001"></a>

## FInternationalization::RefreshCachedConfigData

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 186 · prototype

```
void FInternationalization::RefreshCachedConfigData()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195318)

Комментарий исходника

```
Refresh any config data that has been cached
```

<a id="sym-1217002"></a>

## FInternationalization::Leetify

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 189 · prototype

```
FString & FInternationalization::Leetify(FString & SourceString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195309)

<a id="sym-1217003"></a>

## FInternationalization::GetCultureNames

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 192 · prototype

```
void FInternationalization::GetCultureNames(TArray<FString> & CultureNames) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195319)

<a id="sym-1217004"></a>

## FInternationalization::GetPrioritizedCultureNames

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 194 · prototype

```
TArray<FString> FInternationalization::GetPrioritizedCultureNames(const FString & Name)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195320)

<a id="sym-1217005"></a>

## FInternationalization::GetAvailableCultures

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 197 · prototype

```
TArray<FCultureRef> FInternationalization::GetAvailableCultures(const TArray<FString> & InCultureNames,const bool bIncludeDerivedCultures)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195321)

Комментарий исходника

```
Given some culture names, populate a list of cultures that are available to be used. If bIncludeDerivedCultures, include cultures that are derived from those we passed.
```

<a id="sym-1217006"></a>

## FInternationalization::DECLARE_EVENT

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 200 · function

```
FInternationalization::DECLARE_EVENT(FInternationalization,FCultureChangedEvent)
```

Границы Ctags · строки 200–201

```
201 Возвращает CultureChangedEvent
```

<a id="sym-1217007"></a>

## FInternationalization::FInternationalization

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 204 · prototype

```
FInternationalization::FInternationalization()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195322)

<a id="sym-1217008"></a>

## FInternationalization::~FInternationalization

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 205 · prototype

```
FInternationalization::~FInternationalization()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195323)

<a id="sym-1217009"></a>

## FInternationalization::BroadcastCultureChanged

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 208 · function

```
void FInternationalization::BroadcastCultureChanged()
```

Передаёт управление CultureChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 208–208

```
208 Вызывает CultureChangedEvent.Broadcast()
```

<a id="sym-1217010"></a>

## FInternationalization::Initialize

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 210 · prototype

```
void FInternationalization::Initialize()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195305)

<a id="sym-1217011"></a>

## FInternationalization::Terminate

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 211 · prototype

```
void FInternationalization::Terminate()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195308)

<a id="sym-1217012"></a>

## UE::Private::LocGen::GetCultureByName

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 266 · function

```
FCulturePtr UE::Private::LocGen::GetCultureByName(const TCHAR * InCulture)
```

AST · строки 266–271

```
268 Возвращает (InCulture && *InCulture) ? FInternationalization::Get().GetCulture(InCulture) : nullptr
```

<a id="sym-1217013"></a>

## FArchiveEntry::FArchiveEntry

Source/Runtime/Core/Public/Internationalization/InternationalizationArchive.h, строка 20 · prototype

```
FArchiveEntry::FArchiveEntry(const FLocKey & InNamespace,const FLocKey & InKey,const FLocItem & InSource,const FLocItem & InTranslation,TSharedPtr<FLocMetadataObject> InKeyMetadataObj=nullptr,bool IsOptional=false)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195325)

<a id="sym-1217014"></a>

## FInternationalizationArchive::FInternationalizationArchive

Source/Runtime/Core/Public/Internationalization/InternationalizationArchive.h, строка 46 · function

```
FInternationalizationArchive::FInternationalizationArchive()
```

AST · строки 46–49

```
47 Инициализирует — : FormatVersion(EFormatVersion::Latest)
48 Пустое тело функции.
```

<a id="sym-1217015"></a>

## FInternationalizationArchive::AddEntry

Source/Runtime/Core/Public/Internationalization/InternationalizationArchive.h, строка 51 · prototype

```
bool FInternationalizationArchive::AddEntry(const FLocKey & Namespace,const FLocKey & Key,const FLocItem & Source,const FLocItem & Translation,const TSharedPtr<FLocMetadataObject> KeyMetadataObj,const bool bOptional)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195326)

<a id="sym-1217016"></a>

## FInternationalizationArchive::AddEntry

Source/Runtime/Core/Public/Internationalization/InternationalizationArchive.h, строка 52 · prototype

```
bool FInternationalizationArchive::AddEntry(const TSharedRef<FArchiveEntry> & InEntry)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195327)

<a id="sym-1217017"></a>

## FInternationalizationArchive::UpdateEntry

Source/Runtime/Core/Public/Internationalization/InternationalizationArchive.h, строка 54 · prototype

```
void FInternationalizationArchive::UpdateEntry(const TSharedRef<FArchiveEntry> & OldEntry,const TSharedRef<FArchiveEntry> & NewEntry)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195328)

<a id="sym-1217018"></a>

## FInternationalizationArchive::SetTranslation

Source/Runtime/Core/Public/Internationalization/InternationalizationArchive.h, строка 56 · prototype

```
bool FInternationalizationArchive::SetTranslation(const FLocKey & Namespace,const FLocKey & Key,const FLocItem & Source,const FLocItem & Translation,const TSharedPtr<FLocMetadataObject> KeyMetadataObj)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195329)

<a id="sym-1217019"></a>

## FInternationalizationArchive::FindEntryByKey

Source/Runtime/Core/Public/Internationalization/InternationalizationArchive.h, строка 58 · prototype

```
TSharedPtr<FArchiveEntry> FInternationalizationArchive::FindEntryByKey(const FLocKey & Namespace,const FLocKey & Key,const TSharedPtr<FLocMetadataObject> KeyMetadataObj) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195330)

<a id="sym-1217020"></a>

## FInternationalizationArchive::GetEntriesByKeyIterator

Source/Runtime/Core/Public/Internationalization/InternationalizationArchive.h, строка 60 · function

```
FArchiveEntryByLocKeyContainer::TConstIterator FInternationalizationArchive::GetEntriesByKeyIterator() const
```

Возвращает результат EntriesByKey.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает EntriesByKey.CreateConstIterator()
```

<a id="sym-1217021"></a>

## FInternationalizationArchive::GetNumEntriesByKey

Source/Runtime/Core/Public/Internationalization/InternationalizationArchive.h, строка 65 · function

```
int32 FInternationalizationArchive::GetNumEntriesByKey() const
```

Возвращает результат EntriesByKey.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает EntriesByKey.Num()
```

<a id="sym-1217022"></a>

## FInternationalizationArchive::GetEntriesBySourceTextIterator

Source/Runtime/Core/Public/Internationalization/InternationalizationArchive.h, строка 70 · function

```
FArchiveEntryByStringContainer::TConstIterator FInternationalizationArchive::GetEntriesBySourceTextIterator() const
```

Возвращает результат EntriesBySourceText.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает EntriesBySourceText.CreateConstIterator()
```

<a id="sym-1217023"></a>

## FInternationalizationArchive::GetNumEntriesBySourceText

Source/Runtime/Core/Public/Internationalization/InternationalizationArchive.h, строка 75 · function

```
int32 FInternationalizationArchive::GetNumEntriesBySourceText() const
```

Возвращает результат EntriesBySourceText.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает EntriesBySourceText.Num()
```

<a id="sym-1217024"></a>

## FInternationalizationArchive::SetFormatVersion

Source/Runtime/Core/Public/Internationalization/InternationalizationArchive.h, строка 80 · function

```
void FInternationalizationArchive::SetFormatVersion(const EFormatVersion Version)
```

Выполняет присваивание FormatVersion из Version. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в FormatVersion значение Version
```

<a id="sym-1217025"></a>

## FInternationalizationArchive::GetFormatVersion

Source/Runtime/Core/Public/Internationalization/InternationalizationArchive.h, строка 85 · function

```
EFormatVersion FInternationalizationArchive::GetFormatVersion() const
```

AST · строки 85–88

```
87 Возвращает FormatVersion
```

<a id="sym-1217026"></a>

## FManifestContext::FManifestContext

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 21 · function

```
FManifestContext::FManifestContext()
```

AST · строки 21–27

```
22 Инициализирует — : Key() , SourceLocation() , PlatformName() , bIsOptional(false)
26 Пустое тело функции.
```

<a id="sym-1217027"></a>

## FManifestContext::FManifestContext

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 29 · function

```
FManifestContext::FManifestContext(const FLocKey & InKey)
```

AST · строки 29–35

```
30 Инициализирует — : Key(InKey) , SourceLocation() , PlatformName() , bIsOptional(false)
34 Пустое тело функции.
```

<a id="sym-1217028"></a>

## FManifestContext::FManifestContext

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 38 · prototype

```
FManifestContext::FManifestContext(const FManifestContext & Other)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195332)

Комментарий исходника

```
Copy ctor
```

<a id="sym-1217029"></a>

## FManifestContext::operator =

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 40 · prototype

```
FManifestContext & FManifestContext::operator =(const FManifestContext & Other)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195333)

<a id="sym-1217030"></a>

## FManifestContext::operator ==

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 41 · prototype

```
bool FManifestContext::operator ==(const FManifestContext & Other) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195334)

<a id="sym-1217031"></a>

## FManifestContext::operator !=

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 42 · function

```
bool FManifestContext::operator !=(const FManifestContext & Other) const
```

AST · строки 42–42

```
42 Возвращает !(*this == Other)
```

<a id="sym-1217032"></a>

## FManifestContext::operator <

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 43 · prototype

```
bool FManifestContext::operator <(const FManifestContext & Other) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195335)

<a id="sym-1217033"></a>

## FLocItem::FLocItem

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 60 · function

```
FLocItem::FLocItem()
```

AST · строки 60–64

```
61 Инициализирует — : Text() , MetadataObj(nullptr)
63 Пустое тело функции.
```

<a id="sym-1217034"></a>

## FLocItem::FLocItem

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 66 · function

```
FLocItem::FLocItem(FString InSourceText)
```

AST · строки 66–70

```
67 Инициализирует — : Text(MoveTemp(InSourceText)) , MetadataObj(nullptr)
69 Пустое тело функции.
```

<a id="sym-1217035"></a>

## FLocItem::FLocItem

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 72 · function

```
FLocItem::FLocItem(FString InSourceText,TSharedPtr<FLocMetadataObject> InMetadataObj)
```

AST · строки 72–76

```
73 Инициализирует — : Text(MoveTemp(InSourceText)) , MetadataObj(MoveTemp(InMetadataObj))
75 Пустое тело функции.
```

<a id="sym-1217036"></a>

## FLocItem::FLocItem

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 79 · prototype

```
FLocItem::FLocItem(const FLocItem & Other)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195336)

Комментарий исходника

```
Copy ctor
```

<a id="sym-1217037"></a>

## FLocItem::operator =

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 81 · prototype

```
FLocItem & FLocItem::operator =(const FLocItem & Other)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195337)

<a id="sym-1217038"></a>

## FLocItem::operator ==

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 82 · prototype

```
bool FLocItem::operator ==(const FLocItem & Other) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195338)

<a id="sym-1217039"></a>

## FLocItem::operator !=

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 83 · function

```
bool FLocItem::operator !=(const FLocItem & Other) const
```

AST · строки 83–83

```
83 Возвращает !(*this == Other)
```

<a id="sym-1217040"></a>

## FLocItem::operator <

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 84 · prototype

```
bool FLocItem::operator <(const FLocItem & Other) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195339)

<a id="sym-1217041"></a>

## FLocItem::IsExactMatch

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 87 · prototype

```
bool FLocItem::IsExactMatch(const FLocItem & Other) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195340)

Комментарий исходника

```
Similar functionality to == operator but ensures everything matches(ex. ignores COMPARISON_MODIFIER_PREFIX on metadata).
```

<a id="sym-1217042"></a>

## FManifestEntry::FManifestEntry

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 98 · function

```
FManifestEntry::FManifestEntry(const FLocKey & InNamespace,const FLocItem & InSource)
```

AST · строки 98–103

```
99 Инициализирует — : Namespace(InNamespace) , Source(InSource) , Contexts()
102 Пустое тело функции.
```

<a id="sym-1217043"></a>

## FManifestEntry::FindContext

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 105 · prototype

```
const FManifestContext * FManifestEntry::FindContext(const FLocKey & ContextKey,const TSharedPtr<FLocMetadataObject> & KeyMetadata=nullptr) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195347)

<a id="sym-1217044"></a>

## FManifestEntry::FindContextByKey

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 106 · prototype

```
const FManifestContext * FManifestEntry::FindContextByKey(const FLocKey & ContextKey) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195348)

<a id="sym-1217045"></a>

## FManifestEntry::MergeContextPlatformInfo

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 107 · prototype

```
void FManifestEntry::MergeContextPlatformInfo(const FManifestContext & InContext)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195349)

<a id="sym-1217046"></a>

## FInternationalizationManifest::FInternationalizationManifest

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 132 · function

```
FInternationalizationManifest::FInternationalizationManifest()
```

AST · строки 132–135

```
133 Инициализирует — : FormatVersion(EFormatVersion::Latest)
134 Пустое тело функции.
```

<a id="sym-1217047"></a>

## FInternationalizationManifest::AddSource

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 142 · prototype

```
bool FInternationalizationManifest::AddSource(const FLocKey & Namespace,const FLocItem & Source,const FManifestContext & Context)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195341)

Комментарий исходника

```
Adds a manifest entry.

@return Returns true if add was successful or a matching entry already exists, false is only returned in the case where a duplicate context was found with different text.
```

<a id="sym-1217048"></a>

## FInternationalizationManifest::UpdateEntry

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 144 · prototype

```
void FInternationalizationManifest::UpdateEntry(const TSharedRef<FManifestEntry> & OldEntry,TSharedRef<FManifestEntry> & NewEntry)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195342)

<a id="sym-1217049"></a>

## FInternationalizationManifest::FindEntryBySource

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 146 · prototype

```
TSharedPtr<FManifestEntry> FInternationalizationManifest::FindEntryBySource(const FLocKey & Namespace,const FLocItem & Source) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195343)

<a id="sym-1217050"></a>

## FInternationalizationManifest::FindEntryByContext

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 148 · prototype

```
TSharedPtr<FManifestEntry> FInternationalizationManifest::FindEntryByContext(const FLocKey & Namespace,const FManifestContext & Context) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195344)

<a id="sym-1217051"></a>

## FInternationalizationManifest::FindEntryByKey

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 150 · prototype

```
TSharedPtr<FManifestEntry> FInternationalizationManifest::FindEntryByKey(const FLocKey & Namespace,const FLocKey & Key,const FString * SourceText=nullptr) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195345)

<a id="sym-1217052"></a>

## FInternationalizationManifest::ClearEntries

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 152 · prototype

```
void FInternationalizationManifest::ClearEntries()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195346)

<a id="sym-1217053"></a>

## FInternationalizationManifest::GetEntriesByKeyIterator

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 154 · function

```
FManifestEntryByLocKeyContainer::TConstIterator FInternationalizationManifest::GetEntriesByKeyIterator() const
```

Возвращает результат EntriesByKey.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает EntriesByKey.CreateConstIterator()
```

<a id="sym-1217054"></a>

## FInternationalizationManifest::GetNumEntriesByKey

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 159 · function

```
int32 FInternationalizationManifest::GetNumEntriesByKey() const
```

Возвращает результат EntriesByKey.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает EntriesByKey.Num()
```

<a id="sym-1217055"></a>

## FInternationalizationManifest::GetEntriesBySourceTextIterator

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 164 · function

```
FManifestEntryByStringContainer::TConstIterator FInternationalizationManifest::GetEntriesBySourceTextIterator() const
```

Возвращает результат EntriesBySourceText.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает EntriesBySourceText.CreateConstIterator()
```

<a id="sym-1217056"></a>

## FInternationalizationManifest::GetEntriesBySourceTextAsArray

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 169 · function

```
TArray<TPair<FString,TSharedRef<FManifestEntry>>> FInternationalizationManifest::GetEntriesBySourceTextAsArray() const
```

Возвращает результат EntriesBySourceText.Array без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает EntriesBySourceText.Array()
```

<a id="sym-1217057"></a>

## FInternationalizationManifest::GetNumEntriesBySourceText

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 174 · function

```
int32 FInternationalizationManifest::GetNumEntriesBySourceText() const
```

Возвращает результат EntriesBySourceText.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает EntriesBySourceText.Num()
```

<a id="sym-1217058"></a>

## FInternationalizationManifest::SetFormatVersion

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 179 · function

```
void FInternationalizationManifest::SetFormatVersion(const EFormatVersion Version)
```

Выполняет присваивание FormatVersion из Version. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–182

```
181 Записывает в FormatVersion значение Version
```

<a id="sym-1217059"></a>

## FInternationalizationManifest::GetFormatVersion

Source/Runtime/Core/Public/Internationalization/InternationalizationManifest.h, строка 184 · function

```
EFormatVersion FInternationalizationManifest::GetFormatVersion() const
```

AST · строки 184–187

```
186 Возвращает FormatVersion
```

<a id="sym-1217060"></a>

## FLocMetadataValue::~FLocMetadataValue

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 35 · prototype

```
FLocMetadataValue::~FLocMetadataValue()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217061"></a>

## FLocMetadataValue::ToString

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 37 · prototype

```
FString FLocMetadataValue::ToString() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217062"></a>

## FLocMetadataValue::AsString

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 40 · function

```
FString FLocMetadataValue::AsString()
```

AST · строки 40–40

```
40 Вызывает ErrorMessage(TEXT("String"))
40 Возвращает FString()
```

<a id="sym-1217063"></a>

## FLocMetadataValue::AsBool

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 43 · function

```
bool FLocMetadataValue::AsBool()
```

AST · строки 43–43

```
43 Вызывает ErrorMessage(TEXT("Boolean"))
43 Возвращает false
```

<a id="sym-1217064"></a>

## FLocMetadataValue::AsArray

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 46 · function

```
TArray<TSharedPtr<FLocMetadataValue>> FLocMetadataValue::AsArray()
```

AST · строки 46–46

```
46 Вызывает ErrorMessage(TEXT("Array"))
46 Возвращает TArray< TSharedPtr<FLocMetadataValue> >()
```

<a id="sym-1217065"></a>

## FLocMetadataValue::AsObject

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 49 · function

```
TSharedPtr<FLocMetadataObject> FLocMetadataValue::AsObject()
```

AST · строки 49–49

```
49 Вызывает ErrorMessage(TEXT("Object"))
49 Возвращает TSharedPtr<FLocMetadataObject>()
```

<a id="sym-1217066"></a>

## FLocMetadataValue::Clone

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 51 · prototype

```
TSharedRef<FLocMetadataValue> FLocMetadataValue::Clone() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217067"></a>

## FLocMetadataValue::GetType

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 53 · prototype

```
ELocMetadataType FLocMetadataValue::GetType() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217068"></a>

## FLocMetadataValue::operator ==

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 55 · function

```
bool FLocMetadataValue::operator ==(const FLocMetadataValue & Other) const
```

AST · строки 55–55

```
55 Возвращает ( (GetType() == Other.GetType()) && EqualTo( Other ) )
```

<a id="sym-1217069"></a>

## FLocMetadataValue::operator <

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 56 · function

```
bool FLocMetadataValue::operator <(const FLocMetadataValue & Other) const
```

AST · строки 56–56

```
56 Возвращает (GetType() == Other.GetType()) ? LessThan( Other ) : (GetType() < Other.GetType())
```

<a id="sym-1217070"></a>

## FLocMetadataValue::FLocMetadataValue

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 59 · function

```
FLocMetadataValue::FLocMetadataValue()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1217071"></a>

## FLocMetadataValue::EqualTo

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 61 · prototype

```
bool FLocMetadataValue::EqualTo(const FLocMetadataValue & Other) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217072"></a>

## FLocMetadataValue::LessThan

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 62 · prototype

```
bool FLocMetadataValue::LessThan(const FLocMetadataValue & Other) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217073"></a>

## FLocMetadataValue::GetTypeString

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 64 · prototype

```
FString FLocMetadataValue::GetTypeString() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217074"></a>

## FLocMetadataValue::ErrorMessage

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 66 · prototype

```
void FLocMetadataValue::ErrorMessage(const FString & InType)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195352)

<a id="sym-1217075"></a>

## FLocMetadataValue::FLocMetadataValue

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 69 · prototype

```
FLocMetadataValue::FLocMetadataValue(const FLocMetadataValue &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217076"></a>

## FLocMetadataValue::operator =

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 70 · prototype

```
FLocMetadataValue & FLocMetadataValue::operator =(const FLocMetadataValue &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217077"></a>

## FLocMetadataObject::FLocMetadataObject

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 80 · function

```
FLocMetadataObject::FLocMetadataObject()
```

AST · строки 80–83

```
81 Инициализирует — : Values()
82 Пустое тело функции.
```

<a id="sym-1217078"></a>

## FLocMetadataObject::FLocMetadataObject

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 86 · prototype

```
FLocMetadataObject::FLocMetadataObject(const FLocMetadataObject & Other)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195353)

Комментарий исходника

```
Copy ctor
```

<a id="sym-1217079"></a>

## FLocMetadataObject::GetField

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 89 · function

```
TSharedPtr<FLocMetadataValue> FLocMetadataObject::GetField(const FString & FieldName)
```

AST · строки 89–101

```
91 Объявляет — const TSharedPtr<FLocMetadataValue>* Field = Values.Find(FieldName);
92 Если ( ensureMsgf(Field && Field->IsValid(), TEXT("Field %s was not found."), *FieldName) )
94   Если ( ensureMsgf( (*Field)->GetType() == LocMetadataType, TEXT("Field %s is of the wrong type."), *FieldName) )
96     Возвращает (*Field)
100 Возвращает TSharedPtr<FLocMetadataValue>()
```

<a id="sym-1217080"></a>

## FLocMetadataObject::HasField

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 104 · function

```
bool FLocMetadataObject::HasField(const FString & FieldName)
```

AST · строки 104–113

```
106 Объявляет — const TSharedPtr<FLocMetadataValue>* Field = Values.Find(FieldName);
107 Если (Field && Field->IsValid())
109   Возвращает true
112 Возвращает false
```

<a id="sym-1217081"></a>

## FLocMetadataObject::HasTypedField

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 117 · function

```
bool FLocMetadataObject::HasTypedField(const FString & FieldName)
```

AST · строки 117–126

```
119 Объявляет — const TSharedPtr<FLocMetadataValue>* Field = Values.Find(FieldName);
120 Если (Field && Field->IsValid() && ((*Field)->GetType() == LocMetadataType))
122   Возвращает true
125 Возвращает false
```

<a id="sym-1217082"></a>

## FLocMetadataObject::SetField

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 128 · prototype

```
void FLocMetadataObject::SetField(const FString & FieldName,const TSharedPtr<FLocMetadataValue> & Value)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195354)

<a id="sym-1217083"></a>

## FLocMetadataObject::RemoveField

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 130 · prototype

```
void FLocMetadataObject::RemoveField(const FString & FieldName)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195355)

<a id="sym-1217084"></a>

## FLocMetadataObject::GetStringField

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 133 · prototype

```
FString FLocMetadataObject::GetStringField(const FString & FieldName)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195356)

Комментарий исходника

```
Get the field named FieldName as a string. Ensures that the field is present and is of type LocMetadata string.
```

<a id="sym-1217085"></a>

## FLocMetadataObject::SetStringField

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 136 · prototype

```
void FLocMetadataObject::SetStringField(const FString & FieldName,const FString & StringValue)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195357)

Комментарий исходника

```
Add a field named FieldName with value of StringValue
```

<a id="sym-1217086"></a>

## FLocMetadataObject::GetBoolField

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 139 · prototype

```
bool FLocMetadataObject::GetBoolField(const FString & FieldName)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195358)

Комментарий исходника

```
Get the field named FieldName as a boolean. Ensures that the field is present and is of type LocMetadata boolean.
```

<a id="sym-1217087"></a>

## FLocMetadataObject::SetBoolField

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 142 · prototype

```
void FLocMetadataObject::SetBoolField(const FString & FieldName,bool InValue)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195359)

Комментарий исходника

```
Set a boolean field named FieldName and value of InValue
```

<a id="sym-1217088"></a>

## FLocMetadataObject::GetArrayField

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 145 · prototype

```
TArray<TSharedPtr<FLocMetadataValue>> FLocMetadataObject::GetArrayField(const FString & FieldName)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195360)

Комментарий исходника

```
Get the field named FieldName as an array. Ensures that the field is present and is of type LocMetadata Array.
```

<a id="sym-1217089"></a>

## FLocMetadataObject::SetArrayField

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 148 · prototype

```
void FLocMetadataObject::SetArrayField(const FString & FieldName,const TArray<TSharedPtr<FLocMetadataValue>> & Array)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195361)

Комментарий исходника

```
Set an array field named FieldName and value of Array
```

<a id="sym-1217090"></a>

## FLocMetadataObject::GetObjectField

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 151 · prototype

```
TSharedPtr<FLocMetadataObject> FLocMetadataObject::GetObjectField(const FString & FieldName)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195362)

Комментарий исходника

```
Get the field named FieldName as a LocMetadata object. Ensures that the field is present and is a LocMetadata object
```

<a id="sym-1217091"></a>

## FLocMetadataObject::SetObjectField

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 154 · prototype

```
void FLocMetadataObject::SetObjectField(const FString & FieldName,const TSharedPtr<FLocMetadataObject> & LocMetadataObject)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195363)

Комментарий исходника

```
Set an ObjectField named FieldName and value of LocMetadataObject
```

<a id="sym-1217092"></a>

## FLocMetadataObject::operator =

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 156 · prototype

```
FLocMetadataObject & FLocMetadataObject::operator =(const FLocMetadataObject & Other)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195364)

<a id="sym-1217093"></a>

## FLocMetadataObject::operator ==

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 158 · prototype

```
bool FLocMetadataObject::operator ==(const FLocMetadataObject & Other) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195365)

<a id="sym-1217094"></a>

## FLocMetadataObject::operator <

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 159 · prototype

```
bool FLocMetadataObject::operator <(const FLocMetadataObject & Other) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195367)

<a id="sym-1217095"></a>

## FLocMetadataObject::IsExactMatch

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 162 · prototype

```
bool FLocMetadataObject::IsExactMatch(const FLocMetadataObject & Other) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195366)

Комментарий исходника

```
Similar functionality to == operator but ensures everything matches(ignores COMPARISON_MODIFIER_PREFIX).
```

<a id="sym-1217096"></a>

## FLocMetadataObject::IsMetadataExactMatch

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 164 · prototype

```
bool FLocMetadataObject::IsMetadataExactMatch(const FLocMetadataObject * const MetadataA,const FLocMetadataObject * const MetadataB)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195368)

<a id="sym-1217097"></a>

## FLocMetadataObject::ToString

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 166 · prototype

```
FString FLocMetadataObject::ToString() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195369)

<a id="sym-1217098"></a>

## FLocMetadataValueString::FLocMetadataValueString

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 183 · function

```
FLocMetadataValueString::FLocMetadataValueString(const FString & InString)
```

AST · строки 183–183

```
183 Инициализирует — : Value(InString)
183 Пустое тело функции.
```

<a id="sym-1217099"></a>

## FLocMetadataValueString::FLocMetadataValueString

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 184 · prototype

```
FLocMetadataValueString::FLocMetadataValueString(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195376)

<a id="sym-1217100"></a>

## FLocMetadataValueString::Serialize

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 185 · prototype

```
void FLocMetadataValueString::Serialize(FLocMetadataValueString & Value,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195377)

<a id="sym-1217101"></a>

## FLocMetadataValueString::AsString

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 187 · function

```
FString FLocMetadataValueString::AsString()
```

AST · строки 187–187

```
187 Возвращает Value
```

<a id="sym-1217102"></a>

## FLocMetadataValueString::Clone

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 189 · prototype

```
TSharedRef<FLocMetadataValue> FLocMetadataValueString::Clone() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195375)

<a id="sym-1217103"></a>

## FLocMetadataValueString::SetString

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 190 · function

```
void FLocMetadataValueString::SetString(const FString & InString)
```

Выполняет присваивание Value из InString. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 190–190

```
190 Записывает в Value значение InString
```

<a id="sym-1217104"></a>

## FLocMetadataValueString::ToString

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 192 · function

```
FString FLocMetadataValueString::ToString() const
```

AST · строки 192–192

```
192 Возвращает Value
```

<a id="sym-1217105"></a>

## FLocMetadataValueString::GetType

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 194 · function

```
ELocMetadataType FLocMetadataValueString::GetType() const
```

AST · строки 194–194

```
194 Возвращает ELocMetadataType::String
```

<a id="sym-1217106"></a>

## FLocMetadataValueString::EqualTo

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 200 · prototype

```
bool FLocMetadataValueString::EqualTo(const FLocMetadataValue & Other) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195373)

<a id="sym-1217107"></a>

## FLocMetadataValueString::LessThan

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 201 · prototype

```
bool FLocMetadataValueString::LessThan(const FLocMetadataValue & Other) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195374)

<a id="sym-1217108"></a>

## FLocMetadataValueString::GetTypeString

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 203 · function

```
FString FLocMetadataValueString::GetTypeString() const
```

Возвращает результат TEXT с аргументами "String". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает TEXT("String")
```

<a id="sym-1217109"></a>

## FLocMetadataValueBoolean::FLocMetadataValueBoolean

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 211 · function

```
FLocMetadataValueBoolean::FLocMetadataValueBoolean(bool InBool)
```

AST · строки 211–211

```
211 Инициализирует — : Value(InBool)
211 Пустое тело функции.
```

<a id="sym-1217110"></a>

## FLocMetadataValueBoolean::FLocMetadataValueBoolean

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 212 · prototype

```
FLocMetadataValueBoolean::FLocMetadataValueBoolean(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195381)

<a id="sym-1217111"></a>

## FLocMetadataValueBoolean::Serialize

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 213 · prototype

```
void FLocMetadataValueBoolean::Serialize(FLocMetadataValueBoolean & Value,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195382)

<a id="sym-1217112"></a>

## FLocMetadataValueBoolean::AsBool

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 215 · function

```
bool FLocMetadataValueBoolean::AsBool()
```

AST · строки 215–215

```
215 Возвращает Value
```

<a id="sym-1217113"></a>

## FLocMetadataValueBoolean::Clone

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 217 · prototype

```
TSharedRef<FLocMetadataValue> FLocMetadataValueBoolean::Clone() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195380)

<a id="sym-1217114"></a>

## FLocMetadataValueBoolean::ToString

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 219 · function

```
FString FLocMetadataValueBoolean::ToString() const
```

AST · строки 219–219

```
219 Возвращает Value ? TEXT("true") : TEXT("false")
```

<a id="sym-1217115"></a>

## FLocMetadataValueBoolean::GetType

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 221 · function

```
ELocMetadataType FLocMetadataValueBoolean::GetType() const
```

AST · строки 221–221

```
221 Возвращает ELocMetadataType::Boolean
```

<a id="sym-1217116"></a>

## FLocMetadataValueBoolean::EqualTo

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 226 · prototype

```
bool FLocMetadataValueBoolean::EqualTo(const FLocMetadataValue & Other) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195378)

<a id="sym-1217117"></a>

## FLocMetadataValueBoolean::LessThan

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 227 · prototype

```
bool FLocMetadataValueBoolean::LessThan(const FLocMetadataValue & Other) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195379)

<a id="sym-1217118"></a>

## FLocMetadataValueBoolean::GetTypeString

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 229 · function

```
FString FLocMetadataValueBoolean::GetTypeString() const
```

Возвращает результат TEXT с аргументами "Boolean". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает TEXT("Boolean")
```

<a id="sym-1217119"></a>

## FLocMetadataValueArray::FLocMetadataValueArray

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 236 · function

```
FLocMetadataValueArray::FLocMetadataValueArray(const TArray<TSharedPtr<FLocMetadataValue>> & InArray)
```

AST · строки 236–236

```
236 Инициализирует — : Value(InArray)
236 Пустое тело функции.
```

<a id="sym-1217120"></a>

## FLocMetadataValueArray::FLocMetadataValueArray

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 237 · prototype

```
FLocMetadataValueArray::FLocMetadataValueArray(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195388)

<a id="sym-1217121"></a>

## FLocMetadataValueArray::Serialize

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 238 · prototype

```
void FLocMetadataValueArray::Serialize(FLocMetadataValueArray & Value,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195389)

<a id="sym-1217122"></a>

## FLocMetadataValueArray::AsArray

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 240 · function

```
TArray<TSharedPtr<FLocMetadataValue>> FLocMetadataValueArray::AsArray()
```

AST · строки 240–240

```
240 Возвращает Value
```

<a id="sym-1217123"></a>

## FLocMetadataValueArray::Clone

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 242 · prototype

```
TSharedRef<FLocMetadataValue> FLocMetadataValueArray::Clone() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195386)

<a id="sym-1217124"></a>

## FLocMetadataValueArray::ToString

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 244 · prototype

```
FString FLocMetadataValueArray::ToString() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195387)

<a id="sym-1217125"></a>

## FLocMetadataValueArray::GetType

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 246 · function

```
ELocMetadataType FLocMetadataValueArray::GetType() const
```

AST · строки 246–246

```
246 Возвращает ELocMetadataType::Array
```

<a id="sym-1217126"></a>

## FLocMetadataValueArray::EqualTo

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 251 · prototype

```
bool FLocMetadataValueArray::EqualTo(const FLocMetadataValue & Other) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195384)

<a id="sym-1217127"></a>

## FLocMetadataValueArray::LessThan

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 252 · prototype

```
bool FLocMetadataValueArray::LessThan(const FLocMetadataValue & Other) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195385)

<a id="sym-1217128"></a>

## FLocMetadataValueArray::GetTypeString

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 254 · function

```
FString FLocMetadataValueArray::GetTypeString() const
```

Возвращает результат TEXT с аргументами "Array". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–254

```
254 Возвращает TEXT("Array")
```

<a id="sym-1217129"></a>

## FLocMetadataValueObject::FLocMetadataValueObject

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 261 · function

```
FLocMetadataValueObject::FLocMetadataValueObject(TSharedPtr<FLocMetadataObject> InObject)
```

AST · строки 261–261

```
261 Инициализирует — : Value(InObject)
261 Пустое тело функции.
```

<a id="sym-1217130"></a>

## FLocMetadataValueObject::FLocMetadataValueObject

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 262 · prototype

```
FLocMetadataValueObject::FLocMetadataValueObject(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195394)

<a id="sym-1217131"></a>

## FLocMetadataValueObject::Serialize

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 263 · prototype

```
void FLocMetadataValueObject::Serialize(FLocMetadataValueObject & Value,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195395)

<a id="sym-1217132"></a>

## FLocMetadataValueObject::AsObject

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 265 · function

```
TSharedPtr<FLocMetadataObject> FLocMetadataValueObject::AsObject()
```

AST · строки 265–265

```
265 Возвращает Value
```

<a id="sym-1217133"></a>

## FLocMetadataValueObject::Clone

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 267 · prototype

```
TSharedRef<FLocMetadataValue> FLocMetadataValueObject::Clone() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195392)

<a id="sym-1217134"></a>

## FLocMetadataValueObject::ToString

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 269 · prototype

```
FString FLocMetadataValueObject::ToString() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195393)

<a id="sym-1217135"></a>

## FLocMetadataValueObject::GetType

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 271 · function

```
ELocMetadataType FLocMetadataValueObject::GetType() const
```

AST · строки 271–271

```
271 Возвращает ELocMetadataType::Object
```

<a id="sym-1217136"></a>

## FLocMetadataValueObject::EqualTo

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 276 · prototype

```
bool FLocMetadataValueObject::EqualTo(const FLocMetadataValue & Other) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195390)

<a id="sym-1217137"></a>

## FLocMetadataValueObject::LessThan

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 277 · prototype

```
bool FLocMetadataValueObject::LessThan(const FLocMetadataValue & Other) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195391)

<a id="sym-1217138"></a>

## FLocMetadataValueObject::GetTypeString

Source/Runtime/Core/Public/Internationalization/InternationalizationMetadata.h, строка 279 · function

```
FString FLocMetadataValueObject::GetTypeString() const
```

Возвращает результат TEXT с аргументами "Object". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–279

```
279 Возвращает TEXT("Object")
```

<a id="sym-1217139"></a>

## FLocKey::FLocKey

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 12 · function

```
FLocKey::FLocKey()
```

AST · строки 12–16

```
13 Инициализирует — : Str() , Hash(0)
15 Пустое тело функции.
```

<a id="sym-1217140"></a>

## FLocKey::FLocKey

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 18 · function

```
FLocKey::FLocKey(const TCHAR * InStr)
```

AST · строки 18–22

```
19 Инициализирует — : Str(InStr) , Hash(ProduceHash(Str))
21 Пустое тело функции.
```

<a id="sym-1217141"></a>

## FLocKey::FLocKey

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 24 · function

```
FLocKey::FLocKey(const FString & InStr)
```

AST · строки 24–28

```
25 Инициализирует — : Str(InStr) , Hash(ProduceHash(Str))
27 Пустое тело функции.
```

<a id="sym-1217142"></a>

## FLocKey::FLocKey

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 30 · function

```
FLocKey::FLocKey(FString && InStr)
```

AST · строки 30–34

```
31 Инициализирует — : Str(MoveTemp(InStr)) , Hash(ProduceHash(Str))
33 Пустое тело функции.
```

<a id="sym-1217143"></a>

## FLocKey::FLocKey

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 36 · function

```
FLocKey::FLocKey(const FLocKey & InOther)
```

AST · строки 36–40

```
37 Инициализирует — : Str(InOther.Str) , Hash(InOther.Hash)
39 Пустое тело функции.
```

<a id="sym-1217144"></a>

## FLocKey::FLocKey

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 42 · function

```
FLocKey::FLocKey(FLocKey && InOther)
```

AST · строки 42–47

```
43 Инициализирует — : Str(MoveTemp(InOther.Str)) , Hash(InOther.Hash)
46 Записывает в InOther.Hash значение 0
```

<a id="sym-1217145"></a>

## FLocKey::operator =

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 49 · function

```
FLocKey & FLocKey::operator =(const FLocKey & InOther)
```

Границы Ctags · строки 49–58

```
51 Если (this != &InOther)
53   Записывает в Str значение InOther.Str
54   Записывает в Hash значение InOther.Hash
57 Возвращает *this
```

<a id="sym-1217146"></a>

## FLocKey::operator =

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 60 · function

```
FLocKey & FLocKey::operator =(FLocKey && InOther)
```

Границы Ctags · строки 60–71

```
62 Если (this != &InOther)
64   Записывает в Str значение MoveTemp(InOther.Str)
65   Записывает в Hash значение InOther.Hash
67   Записывает в InOther.Hash значение 0
70 Возвращает *this
```

<a id="sym-1217147"></a>

## FLocKey::operator ==

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 73 · function

```
UE_FORCEINLINE_HINT bool FLocKey::operator ==(const FLocKey & Other) const
```

AST · строки 73–76

```
75 Возвращает Hash == Other.Hash && Compare(Other) == 0
```

<a id="sym-1217148"></a>

## FLocKey::operator !=

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 78 · function

```
UE_FORCEINLINE_HINT bool FLocKey::operator !=(const FLocKey & Other) const
```

AST · строки 78–81

```
80 Возвращает Hash != Other.Hash || Compare(Other) != 0
```

<a id="sym-1217149"></a>

## FLocKey::operator <

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 83 · function

```
UE_FORCEINLINE_HINT bool FLocKey::operator <(const FLocKey & Other) const
```

AST · строки 83–86

```
85 Возвращает Compare(Other) < 0
```

<a id="sym-1217150"></a>

## FLocKey::operator <=

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 88 · function

```
UE_FORCEINLINE_HINT bool FLocKey::operator <=(const FLocKey & Other) const
```

AST · строки 88–91

```
90 Возвращает Compare(Other) <= 0
```

<a id="sym-1217151"></a>

## FLocKey::operator >

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 93 · function

```
UE_FORCEINLINE_HINT bool FLocKey::operator >(const FLocKey & Other) const
```

AST · строки 93–96

```
95 Возвращает Compare(Other) > 0
```

<a id="sym-1217152"></a>

## FLocKey::operator >=

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 98 · function

```
UE_FORCEINLINE_HINT bool FLocKey::operator >=(const FLocKey & Other) const
```

AST · строки 98–101

```
100 Возвращает Compare(Other) >= 0
```

<a id="sym-1217153"></a>

## GetTypeHash

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 103 · function

```
uint32 GetTypeHash(const FLocKey & Id)
```

AST · строки 103–106

```
105 Возвращает Id.Hash
```

<a id="sym-1217154"></a>

## FLocKey::IsEmpty

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 108 · function

```
UE_FORCEINLINE_HINT bool FLocKey::IsEmpty() const
```

Возвращает результат Str.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает Str.IsEmpty()
```

<a id="sym-1217155"></a>

## FLocKey::Equals

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 113 · function

```
UE_FORCEINLINE_HINT bool FLocKey::Equals(const FLocKey & Other) const
```

AST · строки 113–116

```
115 Возвращает *this == Other
```

<a id="sym-1217156"></a>

## FLocKey::Compare

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 118 · function

```
UE_FORCEINLINE_HINT int32 FLocKey::Compare(const FLocKey & Other) const
```

Возвращает результат FCString::Strcmp с аргументами *Str, *Other.Str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает FCString::Strcmp(*Str, *Other.Str)
```

<a id="sym-1217157"></a>

## FLocKey::GetString

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 123 · function

```
UE_FORCEINLINE_HINT const FString & FLocKey::GetString() const
```

Границы Ctags · строки 123–126

```
125 Возвращает Str
```

<a id="sym-1217158"></a>

## FLocKey::ProduceHash

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 128 · function

```
UE_FORCEINLINE_HINT uint32 FLocKey::ProduceHash(const FString & InStr,const uint32 InBaseHash=0)
```

AST · строки 128–131

```
130 Возвращает FCrc::StrCrc32<TCHAR>(*InStr, InBaseHash)
```

<a id="sym-1217159"></a>

## FLocKeySetFuncs::GetSetKey

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 144 · function

```
UE_FORCEINLINE_HINT const FString & FLocKeySetFuncs::GetSetKey(const FString & Element)
```

Границы Ctags · строки 144–147

```
146 Возвращает Element
```

<a id="sym-1217160"></a>

## FLocKeySetFuncs::Matches

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 148 · function

```
UE_FORCEINLINE_HINT bool FLocKeySetFuncs::Matches(const FString & A,const FString & B)
```

Возвращает результат A.Equals с аргументами B, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает A.Equals(B, ESearchCase::CaseSensitive)
```

<a id="sym-1217161"></a>

## FLocKeySetFuncs::GetKeyHash

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 152 · function

```
UE_FORCEINLINE_HINT uint32 FLocKeySetFuncs::GetKeyHash(const FString & Key)
```

Возвращает результат FLocKey::ProduceHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает FLocKey::ProduceHash(Key)
```

<a id="sym-1217162"></a>

## FLocKeyMapFuncs::GetSetKey

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 162 · function

```
UE_FORCEINLINE_HINT const FString & FLocKeyMapFuncs::GetSetKey(const TPair<FString,ValueType> & Element)
```

Границы Ctags · строки 162–165

```
164 Возвращает Element.Key
```

<a id="sym-1217163"></a>

## FLocKeyMapFuncs::Matches

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 166 · function

```
UE_FORCEINLINE_HINT bool FLocKeyMapFuncs::Matches(const FString & A,const FString & B)
```

Возвращает результат A.Equals с аргументами B, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает A.Equals(B, ESearchCase::CaseSensitive)
```

<a id="sym-1217164"></a>

## FLocKeyMapFuncs::GetKeyHash

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 170 · function

```
UE_FORCEINLINE_HINT uint32 FLocKeyMapFuncs::GetKeyHash(const FString & Key)
```

Возвращает результат FLocKey::ProduceHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает FLocKey::ProduceHash(Key)
```

<a id="sym-1217165"></a>

## FLocKeyMultiMapFuncs::GetSetKey

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 180 · function

```
UE_FORCEINLINE_HINT const FString & FLocKeyMultiMapFuncs::GetSetKey(const TPair<FString,ValueType> & Element)
```

Границы Ctags · строки 180–183

```
182 Возвращает Element.Key
```

<a id="sym-1217166"></a>

## FLocKeyMultiMapFuncs::Matches

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 184 · function

```
UE_FORCEINLINE_HINT bool FLocKeyMultiMapFuncs::Matches(const FString & A,const FString & B)
```

Возвращает результат A.Equals с аргументами B, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает A.Equals(B, ESearchCase::CaseSensitive)
```

<a id="sym-1217167"></a>

## FLocKeyMultiMapFuncs::GetKeyHash

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 188 · function

```
UE_FORCEINLINE_HINT uint32 FLocKeyMultiMapFuncs::GetKeyHash(const FString & Key)
```

Возвращает результат FLocKey::ProduceHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает FLocKey::ProduceHash(Key)
```

<a id="sym-1217168"></a>

## FLocKeySortedMapLess::operator ()

Source/Runtime/Core/Public/Internationalization/LocKeyFuncs.h, строка 197 · function

```
UE_FORCEINLINE_HINT bool FLocKeySortedMapLess::operator ()(const FString & A,const FString & B) const
```

AST · строки 197–200

```
199 Возвращает A.Compare(B, ESearchCase::CaseSensitive) < 0
```

<a id="sym-1217169"></a>

## StaticEnum

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 27 · prototype

```
UEnum * StaticEnum()
```

Реализация для этой записи пока не установлена.

<a id="sym-1217170"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 75 · prototype

```
ENUM_CLASS_FLAGS(ELocalizationLoadFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1217171"></a>

## UE::Text::Private::FRefCountedDisplayString::FRefCountedDisplayString

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 98 · function

```
UE::Text::Private::FRefCountedDisplayString::FRefCountedDisplayString(FString && InDisplayString)
```

AST · строки 98–101

```
99 Инициализирует — : DisplayString(MoveTemp(InDisplayString))
100 Пустое тело функции.
```

<a id="sym-1217172"></a>

## UE::Text::Private::FRefCountedDisplayString::Private_GetDisplayString

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 103 · function

```
FString & UE::Text::Private::FRefCountedDisplayString::Private_GetDisplayString()
```

Границы Ctags · строки 103–106

```
105 Возвращает DisplayString
```

<a id="sym-1217173"></a>

## UE::Text::Private::TDisplayStringPtrBase::TDisplayStringPtrBase

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 121 · prototype

```
UE::Text::Private::TDisplayStringPtrBase::TDisplayStringPtrBase()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1217174"></a>

## UE::Text::Private::TDisplayStringPtrBase::TDisplayStringPtrBase

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 123 · function

```
UE::Text::Private::TDisplayStringPtrBase::TDisplayStringPtrBase(const TRefCountPtr<FRefCountedDisplayString> & InDisplayStringPtr)
```

AST · строки 123–126

```
124 Инициализирует — : DisplayStringPtr(InDisplayStringPtr)
125 Пустое тело функции.
```

<a id="sym-1217175"></a>

## UE::Text::Private::TDisplayStringPtrBase::operator bool

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 128 · function

```
UE::Text::Private::TDisplayStringPtrBase::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 128–131

```
130 Возвращает IsValid()
```

<a id="sym-1217176"></a>

## UE::Text::Private::TDisplayStringPtrBase::IsValid

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 133 · function

```
bool UE::Text::Private::TDisplayStringPtrBase::IsValid() const
```

Возвращает результат DisplayStringPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает DisplayStringPtr.IsValid()
```

<a id="sym-1217177"></a>

## UE::Text::Private::TDisplayStringPtrBase::operator *

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 138 · function

```
ObjectType & UE::Text::Private::TDisplayStringPtrBase::operator *() const
```

Возвращает результат GetDisplayString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 138–141

```
140 Возвращает GetDisplayString()
```

<a id="sym-1217178"></a>

## UE::Text::Private::TDisplayStringPtrBase::operator ->

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 143 · function

```
ObjectType * UE::Text::Private::TDisplayStringPtrBase::operator ->() const
```

AST · строки 143–146

```
145 Возвращает &GetDisplayString()
```

<a id="sym-1217179"></a>

## UE::Text::Private::TDisplayStringPtrBase::Private_GetDisplayStringPtr

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 148 · function

```
const TRefCountPtr<FRefCountedDisplayString> & UE::Text::Private::TDisplayStringPtrBase::Private_GetDisplayStringPtr() const
```

Границы Ctags · строки 148–151

```
150 Возвращает DisplayStringPtr
```

<a id="sym-1217180"></a>

## UE::Text::Private::TDisplayStringPtrBase::UEOpEquals

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 154 · function

```
bool UE::Text::Private::TDisplayStringPtrBase::UEOpEquals(const TDisplayStringPtrBase<OtherObjectType> & Rhs) const
```

Результат определяет оператор == для левого операнда DisplayStringPtr и правого операнда Rhs.DisplayStringPtr.

AST · строки 154–157

```
156 Возвращает DisplayStringPtr == Rhs.DisplayStringPtr
```

<a id="sym-1217181"></a>

## UE::Text::Private::TDisplayStringPtrBase::GetDisplayString

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 160 · function

```
FString & UE::Text::Private::TDisplayStringPtrBase::GetDisplayString() const
```

Границы Ctags · строки 160–164

```
162 Вызывает check(IsValid())
163 Возвращает DisplayStringPtr.GetReference()->Private_GetDisplayString()
```

<a id="sym-1217182"></a>

## UE::Text::Private::TDisplayStringRef::TDisplayStringRef

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 176 · prototype

```
UE::Text::Private::TDisplayStringRef::TDisplayStringRef()
```

Явное объявление · строки 176–176

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1217183"></a>

## UE::Text::Private::TDisplayStringRef::TDisplayStringRef

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 178 · function

```
UE::Text::Private::TDisplayStringRef::TDisplayStringRef(const TRefCountPtr<FRefCountedDisplayString> & InDisplayStringPtr)
```

AST · строки 178–182

```
179 Инициализирует — : TDisplayStringPtrBase<ObjectType>(InDisplayStringPtr)
181 Вызывает check(this->IsValid())
```

<a id="sym-1217184"></a>

## UE::Text::Private::TDisplayStringRef::TDisplayStringRef

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 188 · function

```
UE::Text::Private::TDisplayStringRef::TDisplayStringRef(const TDisplayStringRef<OtherType> & InOther)
```

AST · строки 188–191

```
189 Инициализирует — : TDisplayStringPtrBase<ObjectType>(InOther.Private_GetDisplayStringPtr())
190 Пустое тело функции.
```

<a id="sym-1217185"></a>

## UE::Text::Private::TDisplayStringRef::operator =

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 197 · function

```
TDisplayStringRef & UE::Text::Private::TDisplayStringRef::operator =(const TDisplayStringRef<OtherType> & InOther)
```

Границы Ctags · строки 197–204

```
199 Если (this->DisplayStringPtr != InOther.Private_GetDisplayStringPtr())
201   Записывает в this->DisplayStringPtr значение InOther.Private_GetDisplayStringPtr()
203 Возвращает *this
```

<a id="sym-1217186"></a>

## UE::Text::Private::TDisplayStringRef::Get

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 206 · function

```
ObjectType & UE::Text::Private::TDisplayStringRef::Get() const
```

Возвращает результат this->GetDisplayString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 206–209

```
208 Возвращает this->GetDisplayString()
```

<a id="sym-1217187"></a>

## UE::Text::Private::TDisplayStringPtr::TDisplayStringPtr

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 219 · prototype

```
UE::Text::Private::TDisplayStringPtr::TDisplayStringPtr()
```

Явное объявление · строки 219–219

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1217188"></a>

## UE::Text::Private::TDisplayStringPtr::TDisplayStringPtr

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 221 · function

```
UE::Text::Private::TDisplayStringPtr::TDisplayStringPtr(TYPE_OF_NULLPTR)
```

AST · строки 221–224

```
222 Инициализирует — : TDisplayStringPtr()
223 Пустое тело функции.
```

<a id="sym-1217189"></a>

## UE::Text::Private::TDisplayStringPtr::TDisplayStringPtr

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 226 · function

```
UE::Text::Private::TDisplayStringPtr::TDisplayStringPtr(const TRefCountPtr<FRefCountedDisplayString> & InDisplayStringPtr)
```

AST · строки 226–229

```
227 Инициализирует — : TDisplayStringPtrBase<ObjectType>(InDisplayStringPtr)
228 Пустое тело функции.
```

<a id="sym-1217190"></a>

## UE::Text::Private::TDisplayStringPtr::TDisplayStringPtr

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 235 · function

```
UE::Text::Private::TDisplayStringPtr::TDisplayStringPtr(const TDisplayStringPtr<OtherType> & InOther)
```

AST · строки 235–238

```
236 Инициализирует — : TDisplayStringPtrBase<ObjectType>(InOther.Private_GetDisplayStringPtr())
237 Пустое тело функции.
```

<a id="sym-1217191"></a>

## UE::Text::Private::TDisplayStringPtr::TDisplayStringPtr

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 244 · function

```
UE::Text::Private::TDisplayStringPtr::TDisplayStringPtr(const TDisplayStringRef<OtherType> & InOther)
```

AST · строки 244–247

```
245 Инициализирует — : TDisplayStringPtrBase<ObjectType>(InOther.Private_GetDisplayStringPtr())
246 Пустое тело функции.
```

<a id="sym-1217192"></a>

## UE::Text::Private::TDisplayStringPtr::operator =

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 253 · function

```
TDisplayStringPtr & UE::Text::Private::TDisplayStringPtr::operator =(const TDisplayStringPtr<OtherType> & InOther)
```

Границы Ctags · строки 253–260

```
255 Если (this->DisplayStringPtr != InOther.Private_GetDisplayStringPtr())
257   Записывает в this->DisplayStringPtr значение InOther.Private_GetDisplayStringPtr()
259 Возвращает *this
```

<a id="sym-1217193"></a>

## UE::Text::Private::TDisplayStringPtr::operator =

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 266 · function

```
TDisplayStringPtr & UE::Text::Private::TDisplayStringPtr::operator =(const TDisplayStringRef<OtherType> & InOther)
```

Границы Ctags · строки 266–273

```
268 Если (this->DisplayStringPtr != InOther.Private_GetDisplayStringPtr())
270   Записывает в this->DisplayStringPtr значение InOther.Private_GetDisplayStringPtr()
272 Возвращает *this
```

<a id="sym-1217194"></a>

## UE::Text::Private::TDisplayStringPtr::Get

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 275 · function

```
ObjectType * UE::Text::Private::TDisplayStringPtr::Get() const
```

AST · строки 275–280

```
277 Возвращает this->IsValid() ? &this->GetDisplayString() : nullptr
```

<a id="sym-1217195"></a>

## UE::Text::Private::TDisplayStringPtr::Reset

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 282 · function

```
void UE::Text::Private::TDisplayStringPtr::Reset()
```

AST · строки 282–285

```
284 Записывает в this->DisplayStringPtr значение TRefCountPtr<FRefCountedDisplayString>()
```

<a id="sym-1217196"></a>

## UE::Text::Private::TDisplayStringPtr::ToSharedRef

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 287 · function

```
TDisplayStringRef<ObjectType> UE::Text::Private::TDisplayStringPtr::ToSharedRef() const
```

AST · строки 287–291

```
289 Вызывает check(this->IsValid())
290 Возвращает TDisplayStringRef<ObjectType>(this->DisplayStringPtr)
```

<a id="sym-1217197"></a>

## GetTypeHash

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 297 · function

```
uint32 GetTypeHash(const UE::Text::Private::TDisplayStringRef<ObjectType> & A)
```

AST · строки 297–300

```
299 Возвращает ::PointerHash(&A.Get())
```

<a id="sym-1217198"></a>

## GetTypeHash

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 303 · function

```
uint32 GetTypeHash(const UE::Text::Private::TDisplayStringPtr<ObjectType> & A)
```

AST · строки 303–306

```
305 Возвращает ::PointerHash(A.Get())
```

<a id="sym-1217199"></a>

## MakeTextDisplayString

Source/Runtime/Core/Public/Internationalization/LocalizedTextSourceTypes.h, строка 313 · function

```
FTextDisplayStringRef MakeTextDisplayString(FString && InDisplayString)
```

AST · строки 313–316

```
315 Возвращает FTextDisplayStringRef(MakeRefCount<UE::Text::Private::FRefCountedDisplayString>(MoveTemp(InDisplayString)))
```

<a id="sym-1217200"></a>

## FPolyglotTextData::FPolyglotTextData

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 25 · prototype

```
FPolyglotTextData::FPolyglotTextData()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1217201"></a>

## FPolyglotTextData::FPolyglotTextData

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 30 · prototype

```
FPolyglotTextData::FPolyglotTextData(const ELocalizedTextSourceCategory & InCategory,const FString & InNamespace,const FString & InKey,const FString & InNativeString,const FString & InNativeCulture=FString ())
```

[Разбор связанной реализации](symbols-1196.md#sym-1195634)

Комментарий исходника

```
Construct this polyglot data with an identity, optionally immediately providing the source text and native culture.
```

<a id="sym-1217202"></a>

## FPolyglotTextData::IsValid

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 35 · prototype

```
bool FPolyglotTextData::IsValid(FText * OutFailureReason=nullptr) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195635)

Комментарий исходника

```
Is this polyglot data valid and can be registered with the text localization manager?
```

<a id="sym-1217203"></a>

## FPolyglotTextData::SetCategory

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 41 · prototype

```
void FPolyglotTextData::SetCategory(const ELocalizedTextSourceCategory InCategory)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195636)

Комментарий исходника

```
Set the category of this polyglot data.
@note This affects when and how the data is loaded into the text localization manager.
```

<a id="sym-1217204"></a>

## FPolyglotTextData::GetCategory

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 46 · prototype

```
ELocalizedTextSourceCategory FPolyglotTextData::GetCategory() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195637)

Комментарий исходника

```
Get the category of this polyglot data.
```

<a id="sym-1217205"></a>

## FPolyglotTextData::SetNativeCulture

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 52 · prototype

```
void FPolyglotTextData::SetNativeCulture(const FString & InNativeCulture)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195638)

Комментарий исходника

```
Set the native culture of this polyglot data.
@note This may be empty, and if empty, will be inferred from the native culture of the text category.
```

<a id="sym-1217206"></a>

## FPolyglotTextData::GetNativeCulture

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 57 · prototype

```
const FString & FPolyglotTextData::GetNativeCulture() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195639)

Комментарий исходника

```
Get the native culture of this polyglot data.
```

<a id="sym-1217207"></a>

## FPolyglotTextData::ResolveNativeCulture

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 62 · prototype

```
FString FPolyglotTextData::ResolveNativeCulture() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195640)

Комментарий исходника

```
Resolve the native culture of this polyglot data, either using the native culture if specified, or inferring it from the category.
```

<a id="sym-1217208"></a>

## FPolyglotTextData::GetLocalizedCultures

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 67 · prototype

```
TArray<FString> FPolyglotTextData::GetLocalizedCultures() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195641)

Комментарий исходника

```
Get the localized cultures of this polyglot data.
```

<a id="sym-1217209"></a>

## FPolyglotTextData::SetIdentity

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 73 · prototype

```
void FPolyglotTextData::SetIdentity(const FString & InNamespace,const FString & InKey)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195642)

Комментарий исходника

```
Set the identity of the text created from this polyglot data.
@note The key must not be empty.
```

<a id="sym-1217210"></a>

## FPolyglotTextData::GetIdentity

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 78 · prototype

```
void FPolyglotTextData::GetIdentity(FString & OutNamespace,FString & OutKey) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195643)

Комментарий исходника

```
Get the identity of the text created from this polyglot data.
```

<a id="sym-1217211"></a>

## FPolyglotTextData::GetNamespace

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 83 · prototype

```
const FString & FPolyglotTextData::GetNamespace() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195644)

Комментарий исходника

```
Get the namespace of the text created from this polyglot data.
```

<a id="sym-1217212"></a>

## FPolyglotTextData::GetKey

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 88 · prototype

```
const FString & FPolyglotTextData::GetKey() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195645)

Комментарий исходника

```
Get the key of the text created from this polyglot data.
```

<a id="sym-1217213"></a>

## FPolyglotTextData::SetNativeString

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 94 · prototype

```
void FPolyglotTextData::SetNativeString(const FString & InNativeString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195646)

Комментарий исходника

```
Set the native string of this polyglot data.
@note The native string must not be empty.
```

<a id="sym-1217214"></a>

## FPolyglotTextData::GetNativeString

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 99 · prototype

```
const FString & FPolyglotTextData::GetNativeString() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195647)

Комментарий исходника

```
Get the native string of this polyglot data.
```

<a id="sym-1217215"></a>

## FPolyglotTextData::AddLocalizedString

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 105 · prototype

```
void FPolyglotTextData::AddLocalizedString(const FString & InCulture,const FString & InLocalizedString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195648)

Комментарий исходника

```
Add a localized string to this polyglot data.
@note The native culture may also have a translation added via this function.
```

<a id="sym-1217216"></a>

## FPolyglotTextData::RemoveLocalizedString

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 110 · prototype

```
void FPolyglotTextData::RemoveLocalizedString(const FString & InCulture)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195649)

Комментарий исходника

```
Remove a localized string from this polyglot data.
```

<a id="sym-1217217"></a>

## FPolyglotTextData::GetLocalizedString

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 115 · prototype

```
bool FPolyglotTextData::GetLocalizedString(const FString & InCulture,FString & OutLocalizedString) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195650)

Комментарий исходника

```
Get a localized string from this polyglot data.
```

<a id="sym-1217218"></a>

## FPolyglotTextData::ClearLocalizedStrings

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 120 · prototype

```
void FPolyglotTextData::ClearLocalizedStrings()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195651)

Комментарий исходника

```
Clear the localized strings from this polyglot data.
```

<a id="sym-1217219"></a>

## FPolyglotTextData::IsMinimalPatch

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 126 · prototype

```
void FPolyglotTextData::IsMinimalPatch(const bool InIsMinimalPatch)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195652)

Комментарий исходника

```
Set whether this polyglot data is a minimal patch.
@see bIsMinimalPatch.
```

<a id="sym-1217220"></a>

## FPolyglotTextData::IsMinimalPatch

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 132 · prototype

```
bool FPolyglotTextData::IsMinimalPatch() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195653)

Комментарий исходника

```
Get whether this polyglot data is a minimal patch.
@see bIsMinimalPatch.
```

<a id="sym-1217221"></a>

## FPolyglotTextData::GetText

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 137 · prototype

```
FText FPolyglotTextData::GetText() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195654)

Комментарий исходника

```
Get the text instance created from this polyglot data.
```

<a id="sym-1217222"></a>

## FPolyglotTextData::CacheText

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 143 · prototype

```
void FPolyglotTextData::CacheText(FText * OutFailureReason=nullptr)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195655)

Комментарий исходника

```
Cache the text instance created from this polyglot data.
```

<a id="sym-1217223"></a>

## FPolyglotTextData::ClearCache

Source/Runtime/Core/Public/Internationalization/PolyglotTextData.h, строка 148 · prototype

```
void FPolyglotTextData::ClearCache()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195656)

Комментарий исходника

```
Clear the cache of the text instance created from this polyglot data.
```

<a id="sym-1217224"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 16 · prototype

```
ENUM_CLASS_FLAGS(ERegexPatternFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1217225"></a>

## FRegexPattern::FRegexPattern

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 27 · prototype

```
FRegexPattern::FRegexPattern(const FString & SourceString,ERegexPatternFlags Flags=ERegexPatternFlags::None)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195104) · [вариант 2](symbols-1196.md#sym-1195537)

<a id="sym-1217226"></a>

## FRegexPattern::FRegexPattern

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 29 · prototype

```
FRegexPattern::FRegexPattern(const FRegexPattern &)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1217227"></a>

## FRegexPattern::operator =

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 30 · prototype

```
FRegexPattern & FRegexPattern::operator =(const FRegexPattern &)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1217228"></a>

## FRegexPattern::FRegexPattern

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 32 · prototype

```
FRegexPattern::FRegexPattern(FRegexPattern &&)
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1217229"></a>

## FRegexPattern::operator =

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 33 · prototype

```
FRegexPattern & FRegexPattern::operator =(FRegexPattern &&)
```

Явное объявление · строки 33–33

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1217230"></a>

## FRegexMatcher::FRegexMatcher

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 46 · prototype

```
FRegexMatcher::FRegexMatcher(const FRegexPattern & SourcePattern,const FString & Input)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195105) · [вариант 2](symbols-1196.md#sym-1195538)

<a id="sym-1217231"></a>

## FRegexMatcher::FRegexMatcher

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 47 · prototype

```
FRegexMatcher::FRegexMatcher(FRegexPattern && SourcePattern,const FString & Input)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195106) · [вариант 2](symbols-1196.md#sym-1195539)

<a id="sym-1217232"></a>

## FRegexMatcher::FRegexMatcher

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 49 · prototype

```
FRegexMatcher::FRegexMatcher(const FRegexMatcher &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1217233"></a>

## FRegexMatcher::operator =

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 50 · prototype

```
FRegexMatcher & FRegexMatcher::operator =(const FRegexMatcher &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1217234"></a>

## FRegexMatcher::FRegexMatcher

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 52 · prototype

```
FRegexMatcher::FRegexMatcher(FRegexMatcher &&)
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1217235"></a>

## FRegexMatcher::operator =

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 53 · prototype

```
FRegexMatcher & FRegexMatcher::operator =(FRegexMatcher &&)
```

Явное объявление · строки 53–53

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1217236"></a>

## FRegexMatcher::FindNext

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 55 · prototype

```
bool FRegexMatcher::FindNext()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195107) · [вариант 2](symbols-1196.md#sym-1195540)

<a id="sym-1217237"></a>

## FRegexMatcher::ReplaceFirst

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 57 · prototype

```
FString FRegexMatcher::ReplaceFirst(FStringView Replacement)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195108) · [вариант 2](symbols-1196.md#sym-1195541)

<a id="sym-1217238"></a>

## FRegexMatcher::ReplaceAll

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 58 · prototype

```
FString FRegexMatcher::ReplaceAll(FStringView Replacement)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195109) · [вариант 2](symbols-1196.md#sym-1195542)

<a id="sym-1217239"></a>

## FRegexMatcher::GetMatchBeginning

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 60 · prototype

```
int32 FRegexMatcher::GetMatchBeginning()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195110) · [вариант 2](symbols-1196.md#sym-1195543)

<a id="sym-1217240"></a>

## FRegexMatcher::GetMatchEnding

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 61 · prototype

```
int32 FRegexMatcher::GetMatchEnding()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195111) · [вариант 2](symbols-1196.md#sym-1195544)

<a id="sym-1217241"></a>

## FRegexMatcher::GetCaptureGroupBeginning

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 63 · prototype

```
int32 FRegexMatcher::GetCaptureGroupBeginning(const int32 Index)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195112) · [вариант 2](symbols-1196.md#sym-1195545)

<a id="sym-1217242"></a>

## FRegexMatcher::GetCaptureGroupEnding

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 64 · prototype

```
int32 FRegexMatcher::GetCaptureGroupEnding(const int32 Index)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195113) · [вариант 2](symbols-1196.md#sym-1195546)

<a id="sym-1217243"></a>

## FRegexMatcher::GetCaptureGroup

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 65 · prototype

```
FString FRegexMatcher::GetCaptureGroup(const int32 Index)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195114) · [вариант 2](symbols-1196.md#sym-1195547)

<a id="sym-1217244"></a>

## FRegexMatcher::GetBeginLimit

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 67 · prototype

```
int32 FRegexMatcher::GetBeginLimit()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195115) · [вариант 2](symbols-1196.md#sym-1195548)

<a id="sym-1217245"></a>

## FRegexMatcher::GetEndLimit

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 68 · prototype

```
int32 FRegexMatcher::GetEndLimit()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195116) · [вариант 2](symbols-1196.md#sym-1195549)

<a id="sym-1217246"></a>

## FRegexMatcher::SetLimits

Source/Runtime/Core/Public/Internationalization/Regex.h, строка 69 · prototype

```
void FRegexMatcher::SetLimits(const int32 BeginIndex,const int32 EndIndex)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195117) · [вариант 2](symbols-1196.md#sym-1195550)

<a id="sym-1217247"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 29 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStringTable,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1217248"></a>

## FStringTableEntry::NewStringTableEntry

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 37 · function

```
FStringTableEntryRef FStringTableEntry::NewStringTableEntry(FStringTableConstRef InOwnerTable,FString InSourceString,FTextId InDisplayStringId,FString InDevNotes)
```

AST · строки 37–40

```
39 Возвращает MakeShared<FStringTableEntry, ESPMode::ThreadSafe>(MoveTemp(InOwnerTable), MoveTemp(InSourceString), MoveTemp(InDisplayStringId), MoveTemp(InDevNotes))
```

<a id="sym-1217249"></a>

## FStringTableEntry::FStringTableEntry

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 49 · prototype

```
FStringTableEntry::FStringTableEntry()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195681)

Комментарий исходника

```
Default constructor
```

<a id="sym-1217250"></a>

## FStringTableEntry::FStringTableEntry

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 53 · prototype

```
FStringTableEntry::FStringTableEntry(FStringTableConstRef InOwnerTable,FString InSourceString,FTextId InDisplayStringId,FString InDevNotes)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195682)

<a id="sym-1217251"></a>

## FStringTableEntry::FStringTableEntry

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 55 · prototype

```
FStringTableEntry::FStringTableEntry(FStringTableConstRef InOwnerTable,FString InSourceString,FTextId InDisplayStringId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217252"></a>

## FStringTableEntry::IsOwned

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 59 · prototype

```
bool FStringTableEntry::IsOwned() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195683)

Комментарий исходника

```
@return true if this entry is currently owned by a string table, false if it's been disowned (and should be re-cached)
```

<a id="sym-1217253"></a>

## FStringTableEntry::Disown

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 62 · prototype

```
void FStringTableEntry::Disown()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195684)

Комментарий исходника

```
Disown this string table entry. This is used to notify external code that has cached this entry that it needs to re-cache it from the string table
```

<a id="sym-1217254"></a>

## FStringTableEntry::IsOwnedBy

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 65 · prototype

```
bool FStringTableEntry::IsOwnedBy(const FStringTable & InStringTable) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195685)

Комментарий исходника

```
Is this string table entry owned by the given string table?
```

<a id="sym-1217255"></a>

## FStringTableEntry::GetSourceString

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 68 · prototype

```
const FString & FStringTableEntry::GetSourceString() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195686)

Комментарий исходника

```
Get the source string of this string table entry
```

<a id="sym-1217256"></a>

## FStringTableEntry::GetDisplayString

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 71 · prototype

```
FTextConstDisplayStringPtr FStringTableEntry::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195687)

Комментарий исходника

```
Get the display string of this string table entry
```

<a id="sym-1217257"></a>

## FStringTableEntry::GetDisplayStringId

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 74 · prototype

```
FTextId FStringTableEntry::GetDisplayStringId() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195688)

Комментарий исходника

```
Get the display string ID of this string table entry
```

<a id="sym-1217258"></a>

## FStringTableEntry::GetDevNotes

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 78 · function

```
const FString & FStringTableEntry::GetDevNotes() const
```

Границы Ctags · строки 78–78

```
78 Возвращает DevNotes
```

<a id="sym-1217259"></a>

## FStringTableEntry::GetPlaceholderSourceString

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 82 · prototype

```
const FString & FStringTableEntry::GetPlaceholderSourceString()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195689)

Комментарий исходника

```
Get the placeholder source string to use for string table entries that are missing
```

<a id="sym-1217260"></a>

## FStringTable::NewStringTable

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 105 · function

```
FStringTableRef FStringTable::NewStringTable()
```

AST · строки 105–108

```
107 Возвращает MakeShared<FStringTable, ESPMode::ThreadSafe>()
```

<a id="sym-1217261"></a>

## FStringTable::FStringTable

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 111 · prototype

```
FStringTable::FStringTable()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195690)

Комментарий исходника

```
Default constructor
```

<a id="sym-1217262"></a>

## FStringTable::~FStringTable

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 114 · prototype

```
FStringTable::~FStringTable()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195691)

Комментарий исходника

```
Destructor
```

<a id="sym-1217263"></a>

## FStringTable::GetOwnerAsset

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 117 · prototype

```
UStringTable * FStringTable::GetOwnerAsset() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195692)

Комментарий исходника

```
@return The asset that owns this string table instance (if any)
```

<a id="sym-1217264"></a>

## FStringTable::SetOwnerAsset

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 120 · prototype

```
void FStringTable::SetOwnerAsset(UStringTable * InOwnerAsset)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195693)

Комментарий исходника

```
Set the asset that owns this string table instance (if any)
```

<a id="sym-1217265"></a>

## FStringTable::IsLoaded

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 123 · prototype

```
bool FStringTable::IsLoaded() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195694)

Комментарий исходника

```
Has this string table been fully loaded yet? (used during asset loading)
```

<a id="sym-1217266"></a>

## FStringTable::IsLoaded

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 126 · prototype

```
void FStringTable::IsLoaded(const bool bInIsLoaded)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195695)

Комментарий исходника

```
Set whether this string table has been fully loaded
```

<a id="sym-1217267"></a>

## FStringTable::IsInternal

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 129 · prototype

```
bool FStringTable::IsInternal() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195696)

Комментарий исходника

```
Is this string table considered internal (ie, shouldn't appear in pickers)
```

<a id="sym-1217268"></a>

## FStringTable::IsInternal

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 132 · prototype

```
void FStringTable::IsInternal(const bool bInIsInternal)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195697)

Комментарий исходника

```
Set whether this string table is considered internal
```

<a id="sym-1217269"></a>

## FStringTable::GetNamespace

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 135 · prototype

```
FString FStringTable::GetNamespace() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195698)

Комментарий исходника

```
@return The namespace used by all entries in this string table
```

<a id="sym-1217270"></a>

## FStringTable::SetNamespace

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 138 · prototype

```
void FStringTable::SetNamespace(const FTextKey & InNamespace)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195699)

Комментарий исходника

```
Set the namespace used by all entries in this string table
```

<a id="sym-1217271"></a>

## FStringTable::GetSourceString

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 141 · prototype

```
bool FStringTable::GetSourceString(const FTextKey & InKey,FString & OutSourceString) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195700)

Комментарий исходника

```
Get the source string used by the given entry (if any)
```

<a id="sym-1217272"></a>

## FStringTable::SetSourceString

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 145 · prototype

```
void FStringTable::SetSourceString(const FTextKey & InKey,const FString & InSourceString,const FString & InDevNotes)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195701)

Комментарий исходника

```
Set the source string and dev notes used by the given entry (will replace any existing data for that entry)
```

<a id="sym-1217273"></a>

## FStringTable::SetSourceString

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 148 · prototype

```
void FStringTable::SetSourceString(const FTextKey & InKey,const FString & InSourceString)
```

Комментарий исходника

```
Set the source string used by the given entry (will replace any existing data for that entry)
```

<a id="sym-1217274"></a>

## FStringTable::RemoveSourceString

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 152 · prototype

```
void FStringTable::RemoveSourceString(const FTextKey & InKey)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195702)

Комментарий исходника

```
Remove the given entry (including its meta-data)
```

<a id="sym-1217275"></a>

## FStringTable::EnumerateSourceStrings

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 156 · prototype

```
void FStringTable::EnumerateSourceStrings(const TFunctionRef<bool (const FString &,const FString &,const FString &)> & InEnumerator) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195703)

Комментарий исходника

```
Enumerate all source strings in the table with DevNotes passed in as the third param. Return true from the enumerator to continue, or false to stop
```

<a id="sym-1217276"></a>

## FStringTable::EnumerateKeysAndSourceStrings

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 157 · prototype

```
void FStringTable::EnumerateKeysAndSourceStrings(const TFunctionRef<bool (const FTextKey &,const FString &,const FString &)> & InEnumerator) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195705)

<a id="sym-1217277"></a>

## FStringTable::EnumerateSourceStrings

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 161 · prototype

```
void FStringTable::EnumerateSourceStrings(const TFunctionRef<bool (const FString &,const FString &)> & InEnumerator) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195706)

Комментарий исходника

```
Enumerate all source strings in the table. Return true from the enumerator to continue, or false to stop
```

<a id="sym-1217278"></a>

## FStringTable::EnumerateKeysAndSourceStrings

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 162 · prototype

```
void FStringTable::EnumerateKeysAndSourceStrings(const TFunctionRef<bool (const FTextKey &,const FString &)> & InEnumerator) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195708)

<a id="sym-1217279"></a>

## FStringTable::ClearSourceStrings

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 165 · prototype

```
void FStringTable::ClearSourceStrings(const int32 InSlack=0)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195709)

Комментарий исходника

```
Clear all entries from the table (including their meta-data)
```

<a id="sym-1217280"></a>

## FStringTable::FindEntry

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 168 · prototype

```
FStringTableEntryConstPtr FStringTable::FindEntry(const FTextKey & InKey) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195710)

Комментарий исходника

```
Find the entry with the given key (if any)
```

<a id="sym-1217281"></a>

## FStringTable::FindKey

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 171 · prototype

```
bool FStringTable::FindKey(const FStringTableEntryConstRef & InEntry,FString & OutKey) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195711)

Комментарий исходника

```
Given an entry, check to see if it exists in this table, and if so, get its key
```

<a id="sym-1217282"></a>

## FStringTable::FindKey

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 172 · prototype

```
bool FStringTable::FindKey(const FStringTableEntryConstRef & InEntry,FTextKey & OutKey) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195712)

<a id="sym-1217283"></a>

## FStringTable::GetMetaData

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 175 · prototype

```
FString FStringTable::GetMetaData(const FTextKey & InKey,const FName InMetaDataId) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195713)

Комментарий исходника

```
Get the meta-data with the given ID associated with the given entry, or an empty string if not found
```

<a id="sym-1217284"></a>

## FStringTable::SetMetaData

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 178 · prototype

```
void FStringTable::SetMetaData(const FTextKey & InKey,const FName InMetaDataId,const FString & InMetaDataValue)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195714)

Комментарий исходника

```
Set the meta-data with the given ID associated with the given entry
```

<a id="sym-1217285"></a>

## FStringTable::RemoveMetaData

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 181 · prototype

```
void FStringTable::RemoveMetaData(const FTextKey & InKey,const FName InMetaDataId)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195715)

Комментарий исходника

```
Remove the meta-data with the given ID associated with the given entry
```

<a id="sym-1217286"></a>

## FStringTable::EnumerateMetaData

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 184 · prototype

```
void FStringTable::EnumerateMetaData(const FTextKey & InKey,const TFunctionRef<bool (FName,const FString &)> & InEnumerator) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195716)

Комментарий исходника

```
Enumerate all meta-data associated with the given entry. Return true from the enumerator to continue, or false to stop
```

<a id="sym-1217287"></a>

## FStringTable::ClearMetaData

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 187 · prototype

```
void FStringTable::ClearMetaData(const FTextKey & InKey)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195717)

Комментарий исходника

```
Remove all meta-data associated with the given entry
```

<a id="sym-1217288"></a>

## FStringTable::ClearMetaData

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 190 · prototype

```
void FStringTable::ClearMetaData(const int32 InSlack=0)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195718)

Комментарий исходника

```
Clear all meta-data from the table
```

<a id="sym-1217289"></a>

## FStringTable::Serialize

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 193 · prototype

```
void FStringTable::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195719)

Комментарий исходника

```
Serialize this string table to/from an archive
```

<a id="sym-1217290"></a>

## FStringTable::ExportStrings

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 197 · prototype

```
bool FStringTable::ExportStrings(const FString & InFilename) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195720)

Комментарий исходника

```
Export the key, string, and meta-data information in this string table to a CSV file (does not export the namespace)
```

<a id="sym-1217291"></a>

## FStringTable::ExportStringsToCSVString

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 200 · prototype

```
FString FStringTable::ExportStringsToCSVString() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195721)

Комментарий исходника

```
Export the key, string, and meta-data information in this string table to a CSV string (does not export the namespace)
```

<a id="sym-1217292"></a>

## FStringTable::ExportStringsToCSVFile

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 203 · prototype

```
bool FStringTable::ExportStringsToCSVFile(const FString & InFilename) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195722)

Комментарий исходника

```
Export the key, string, and meta-data information in this string table to a CSV file (does not export the namespace)
```

<a id="sym-1217293"></a>

## FStringTable::ImportStrings

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 207 · prototype

```
bool FStringTable::ImportStrings(const FString & InFilename)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195723)

Комментарий исходника

```
Import key, string, and meta-data information from a CSV file to this string table (does not import the namespace)
```

<a id="sym-1217294"></a>

## FStringTable::ImportStringsFromCSVString

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 210 · prototype

```
bool FStringTable::ImportStringsFromCSVString(const FString & InCSVString,const TCHAR * InErrorContext=TEXT ("<unknown>"))
```

[Разбор связанной реализации](symbols-1196.md#sym-1195724)

Комментарий исходника

```
Import key, string, and meta-data information from a CSV string to this string table (does not import the namespace)
```

<a id="sym-1217295"></a>

## FStringTable::ImportStringsFromCSVFile

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 213 · prototype

```
bool FStringTable::ImportStringsFromCSVFile(const FString & InFilename)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195725)

Комментарий исходника

```
Import key, string, and meta-data information from a CSV file to this string table (does not import the namespace)
```

<a id="sym-1217296"></a>

## IStringTableEngineBridge::FScopedDeferFindOrLoad::FScopedDeferFindOrLoad

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 251 · function

```
IStringTableEngineBridge::FScopedDeferFindOrLoad::FScopedDeferFindOrLoad()
```

AST · строки 251–254

```
253 Операция — ++DeferFindOrLoad
```

<a id="sym-1217297"></a>

## IStringTableEngineBridge::FScopedDeferFindOrLoad::~FScopedDeferFindOrLoad

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 256 · function

```
IStringTableEngineBridge::FScopedDeferFindOrLoad::~FScopedDeferFindOrLoad()
```

AST · строки 256–259

```
258 Операция — --DeferFindOrLoad
```

<a id="sym-1217298"></a>

## IStringTableEngineBridge::FScopedDeferFindOrLoad::UE_NONCOPYABLE

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 261 · prototype

```
IStringTableEngineBridge::FScopedDeferFindOrLoad::UE_NONCOPYABLE(FScopedDeferFindOrLoad)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1217299"></a>

## IStringTableEngineBridge::CanFindOrLoadStringTableAsset

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 275 · function

```
bool IStringTableEngineBridge::CanFindOrLoadStringTableAsset()
```

AST · строки 275–280

```
277 Возвращает FInternationalization::IsAvailable() && DeferFindOrLoad.load(std::memory_order_relaxed) <= 0 && (!InstancePtr || InstancePtr->CanFindOrLoadStringTableAssetImpl())
```

<a id="sym-1217300"></a>

## IStringTableEngineBridge::LoadStringTableAsset

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 287 · function

```
int32 IStringTableEngineBridge::LoadStringTableAsset(const FName InTableId,FLoadStringTableAssetCallback InLoadedCallback=FLoadStringTableAssetCallback ())
```

AST · строки 287–302

```
289 Вызывает check(CanFindOrLoadStringTableAsset())
291 Если (InstancePtr)
293   Возвращает InstancePtr->LoadStringTableAssetImpl(InTableId, InLoadedCallback)
297 Если (InLoadedCallback)
299   Вызывает InLoadedCallback(InTableId, InTableId)
301 Возвращает INDEX_NONE
```

<a id="sym-1217301"></a>

## IStringTableEngineBridge::FullyLoadStringTableAsset

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 308 · function

```
void IStringTableEngineBridge::FullyLoadStringTableAsset(FName & InOutTableId)
```

AST · строки 308–316

```
310 Вызывает check(CanFindOrLoadStringTableAsset())
312 Если (InstancePtr)
314   Возвращает InstancePtr->FullyLoadStringTableAssetImpl(InOutTableId)
```

<a id="sym-1217302"></a>

## IStringTableEngineBridge::RedirectStringTableAsset

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 319 · function

```
void IStringTableEngineBridge::RedirectStringTableAsset(FName & InOutTableId)
```

AST · строки 319–327

```
321 Вызывает check(CanFindOrLoadStringTableAsset())
323 Если (InstancePtr)
325   Вызывает InstancePtr->RedirectStringTableAssetImpl(InOutTableId)
```

<a id="sym-1217303"></a>

## IStringTableEngineBridge::CollectStringTableAssetReferences

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 330 · function

```
void IStringTableEngineBridge::CollectStringTableAssetReferences(FName & InOutTableId,FStructuredArchive::FSlot Slot)
```

AST · строки 330–336

```
332 Если (InstancePtr)
334   Вызывает InstancePtr->CollectStringTableAssetReferencesImpl(InOutTableId, Slot)
```

<a id="sym-1217304"></a>

## IStringTableEngineBridge::CollectStringTableAssetSearchableName

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 339 · function

```
void IStringTableEngineBridge::CollectStringTableAssetSearchableName(const FName InTableId,const FTextKey InKey,const FArchive & Ar)
```

AST · строки 339–345

```
341 Если (InstancePtr)
343   Вызывает InstancePtr->CollectStringTableAssetSearchableNameImpl(InTableId, InKey, Ar)
```

<a id="sym-1217305"></a>

## IStringTableEngineBridge::IsStringTableFromAsset

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 348 · function

```
bool IStringTableEngineBridge::IsStringTableFromAsset(const FName InTableId)
```

AST · строки 348–351

```
350 Возвращает InstancePtr && InstancePtr->IsStringTableFromAssetImpl(InTableId)
```

<a id="sym-1217306"></a>

## IStringTableEngineBridge::IsStringTableAssetBeingReplaced

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 354 · function

```
bool IStringTableEngineBridge::IsStringTableAssetBeingReplaced(const UStringTable * InStringTableAsset)
```

AST · строки 354–357

```
356 Возвращает InstancePtr && InStringTableAsset && InstancePtr->IsStringTableAssetBeingReplacedImpl(InStringTableAsset)
```

<a id="sym-1217307"></a>

## IStringTableEngineBridge::~IStringTableEngineBridge

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 360 · prototype

```
IStringTableEngineBridge::~IStringTableEngineBridge()
```

Явное объявление · строки 360–360

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1217308"></a>

## IStringTableEngineBridge::CanFindOrLoadStringTableAssetImpl

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 362 · prototype

```
bool IStringTableEngineBridge::CanFindOrLoadStringTableAssetImpl()
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217309"></a>

## IStringTableEngineBridge::LoadStringTableAssetImpl

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 363 · prototype

```
int32 IStringTableEngineBridge::LoadStringTableAssetImpl(const FName InTableId,FLoadStringTableAssetCallback InLoadedCallback)
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217310"></a>

## IStringTableEngineBridge::FullyLoadStringTableAssetImpl

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 364 · prototype

```
void IStringTableEngineBridge::FullyLoadStringTableAssetImpl(FName & InOutTableId)
```

Явное объявление · строки 364–364

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217311"></a>

## IStringTableEngineBridge::RedirectStringTableAssetImpl

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 365 · prototype

```
void IStringTableEngineBridge::RedirectStringTableAssetImpl(FName & InOutTableId)
```

Явное объявление · строки 365–365

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217312"></a>

## IStringTableEngineBridge::CollectStringTableAssetReferencesImpl

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 366 · prototype

```
void IStringTableEngineBridge::CollectStringTableAssetReferencesImpl(FName & InOutTableId,FStructuredArchive::FSlot Slot)
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217313"></a>

## IStringTableEngineBridge::CollectStringTableAssetSearchableNameImpl

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 367 · prototype

```
void IStringTableEngineBridge::CollectStringTableAssetSearchableNameImpl(const FName InTableId,const FTextKey InKey,const FArchive & Ar)
```

Явное объявление · строки 367–367

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217314"></a>

## IStringTableEngineBridge::IsStringTableFromAssetImpl

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 368 · prototype

```
bool IStringTableEngineBridge::IsStringTableFromAssetImpl(const FName InTableId)
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217315"></a>

## IStringTableEngineBridge::IsStringTableAssetBeingReplacedImpl

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 369 · prototype

```
bool IStringTableEngineBridge::IsStringTableAssetBeingReplacedImpl(const UStringTable * InStringTableAsset)
```

Явное объявление · строки 369–369

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217316"></a>

## FStringTableRedirects::InitStringTableRedirects

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 382 · prototype

```
void FStringTableRedirects::InitStringTableRedirects()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195726)

Комментарий исходника

```
Initialize the string table redirects
```

<a id="sym-1217317"></a>

## FStringTableRedirects::RedirectTableId

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 385 · prototype

```
void FStringTableRedirects::RedirectTableId(FName & InOutTableId)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195727)

Комментарий исходника

```
Redirect a table ID
```

<a id="sym-1217318"></a>

## FStringTableRedirects::RedirectKey

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 388 · prototype

```
void FStringTableRedirects::RedirectKey(const FName InTableId,FTextKey & InOutKey)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195728)

Комментарий исходника

```
Redirect a key
```

<a id="sym-1217319"></a>

## FStringTableRedirects::RedirectTableIdAndKey

Source/Runtime/Core/Public/Internationalization/StringTableCore.h, строка 391 · prototype

```
void FStringTableRedirects::RedirectTableIdAndKey(FName & InOutTableId,FTextKey & InOutKey)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195729)

Комментарий исходника

```
Redirect a table ID and key
```

<a id="sym-1217320"></a>

## FStringTableRegistry::Get

Source/Runtime/Core/Public/Internationalization/StringTableRegistry.h, строка 28 · prototype

```
FStringTableRegistry & FStringTableRegistry::Get()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195730)

Комментарий исходника

```
Singleton accessor
```

<a id="sym-1217321"></a>

## FStringTableRegistry::RegisterStringTable

Source/Runtime/Core/Public/Internationalization/StringTableRegistry.h, строка 31 · prototype

```
void FStringTableRegistry::RegisterStringTable(const FName InTableId,FStringTableRef InTable)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195733)

Комментарий исходника

```
Register a string table with the given ID
```

<a id="sym-1217322"></a>

## FStringTableRegistry::UnregisterStringTable

Source/Runtime/Core/Public/Internationalization/StringTableRegistry.h, строка 34 · prototype

```
bool FStringTableRegistry::UnregisterStringTable(const FName InTableId)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195734)

Комментарий исходника

```
Unregister a string table with the given ID, returning true if there was a registered string table with the given ID
```

<a id="sym-1217323"></a>

## FStringTableRegistry::FindMutableStringTable

Source/Runtime/Core/Public/Internationalization/StringTableRegistry.h, строка 37 · prototype

```
FStringTablePtr FStringTableRegistry::FindMutableStringTable(const FName InTableId) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195735)

Комментарий исходника

```
Try and find a string table with the given ID
```

<a id="sym-1217324"></a>

## FStringTableRegistry::FindStringTable

Source/Runtime/Core/Public/Internationalization/StringTableRegistry.h, строка 40 · prototype

```
FStringTableConstPtr FStringTableRegistry::FindStringTable(const FName InTableId) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195736)

Комментарий исходника

```
Try and find a string table with the given ID
```

<a id="sym-1217325"></a>

## FStringTableRegistry::FindStringTableAsset

Source/Runtime/Core/Public/Internationalization/StringTableRegistry.h, строка 43 · prototype

```
UStringTable * FStringTableRegistry::FindStringTableAsset(const FName InTableId) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195737)

Комментарий исходника

```
Try and find a string table asset with the given ID
```

<a id="sym-1217326"></a>

## FStringTableRegistry::EnumerateStringTables

Source/Runtime/Core/Public/Internationalization/StringTableRegistry.h, строка 46 · prototype

```
void FStringTableRegistry::EnumerateStringTables(const TFunctionRef<bool (const FName &,const FStringTableConstRef &)> & InEnumerator) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195738)

Комментарий исходника

```
Enumerate all registered string tables
```

<a id="sym-1217327"></a>

## FStringTableRegistry::LogMissingStringTableEntry

Source/Runtime/Core/Public/Internationalization/StringTableRegistry.h, строка 49 · prototype

```
void FStringTableRegistry::LogMissingStringTableEntry(const FName InTableId,const FTextKey & InKey)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195739)

Комментарий исходника

```
Log a missing string table entry (will only log each missing entry once to avoid spam)
```

<a id="sym-1217328"></a>

## FStringTableRegistry::Internal_NewLocTable

Source/Runtime/Core/Public/Internationalization/StringTableRegistry.h, строка 52 · prototype

```
void FStringTableRegistry::Internal_NewLocTable(const FName InTableId,const FTextKey & InNamespace)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195741)

Комментарий исходника

```
Internal function called by LOCTABLE_NEW to create and register a new FStringTable instance
```

<a id="sym-1217329"></a>

## FStringTableRegistry::Internal_LocTableFromFile

Source/Runtime/Core/Public/Internationalization/StringTableRegistry.h, строка 55 · prototype

```
void FStringTableRegistry::Internal_LocTableFromFile(const FName InTableId,const FTextKey & InNamespace,const FString & InFilePath,const FString & InRootPath)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195742)

Комментарий исходника

```
Internal function called by LOCTABLE_FROMFILE_X to create and register a FStringTable instance that has been populated from a file
```

<a id="sym-1217330"></a>

## FStringTableRegistry::Internal_SetLocTableEntry

Source/Runtime/Core/Public/Internationalization/StringTableRegistry.h, строка 59 · prototype

```
void FStringTableRegistry::Internal_SetLocTableEntry(const FName InTableId,const FTextKey & InKey,const FString & InSourceString,const FString & InDevNotes=TEXT (""))
```

[Разбор связанной реализации](symbols-1196.md#sym-1195743)

<a id="sym-1217331"></a>

## FStringTableRegistry::Internal_SetLocTableEntry

Source/Runtime/Core/Public/Internationalization/StringTableRegistry.h, строка 61 · prototype

```
void FStringTableRegistry::Internal_SetLocTableEntry(const FName InTableId,const FTextKey & InKey,const FString & InSourceString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217332"></a>

## FStringTableRegistry::Internal_SetLocTableEntryMetaData

Source/Runtime/Core/Public/Internationalization/StringTableRegistry.h, строка 65 · prototype

```
void FStringTableRegistry::Internal_SetLocTableEntryMetaData(const FName InTableId,const FTextKey & InKey,const FName InMetaDataId,const FString & InMetaData)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195744)

Комментарий исходника

```
Internal function called by LOCTABLE_SETMETA to set meta-data for the entry denoted by the given key, within the given string table (table must have been registered already)
```

<a id="sym-1217333"></a>

## FStringTableRegistry::Internal_FindLocTableEntry

Source/Runtime/Core/Public/Internationalization/StringTableRegistry.h, строка 68 · prototype

```
FText FStringTableRegistry::Internal_FindLocTableEntry(const FName InTableId,const FTextKey & InKey,const EStringTableLoadingPolicy InLoadingPolicy) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195745)

Комментарий исходника

```
Internal function called by LOCTABLE to find the entry with by the given key within the given string table (redirects, will load assets if needed, and returns a dummy FText if not found)
```

<a id="sym-1217334"></a>

## FStringTableRegistry::FStringTableRegistry

Source/Runtime/Core/Public/Internationalization/StringTableRegistry.h, строка 72 · prototype

```
FStringTableRegistry::FStringTableRegistry()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195731)

Комментарий исходника

```
Private constructor - use singleton accessor
```

<a id="sym-1217335"></a>

## FStringTableRegistry::~FStringTableRegistry

Source/Runtime/Core/Public/Internationalization/StringTableRegistry.h, строка 73 · prototype

```
FStringTableRegistry::~FStringTableRegistry()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195732)

<a id="sym-1217336"></a>

## FStringTableRegistry::OnDirectoryChanged

Source/Runtime/Core/Public/Internationalization/StringTableRegistry.h, строка 90 · prototype

```
void FStringTableRegistry::OnDirectoryChanged(const TArray<struct FFileChangeData> & InFileChanges)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195740)

Комментарий исходника

```
Callback handler for a directory change notification
```

<a id="sym-1217337"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Internationalization/Text.h, строка 77 · prototype

```
ENUM_CLASS_FLAGS(ETextIdenticalModeFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1217338"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Internationalization/Text.h, строка 93 · prototype

```
ENUM_CLASS_FLAGS(ETextFormatFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1217339"></a>

## LexTryParseString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 120 · prototype

```
bool LexTryParseString(ETextGender & OutValue,const TCHAR * Buffer)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195910)

<a id="sym-1217340"></a>

## LexFromString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 121 · prototype

```
void LexFromString(ETextGender & OutValue,const TCHAR * Buffer)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195911)

<a id="sym-1217341"></a>

## LexToString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 122 · prototype

```
const TCHAR * LexToString(ETextGender InValue)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195912)

<a id="sym-1217342"></a>

## LexTryParseString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 138 · prototype

```
bool LexTryParseString(EDateTimeStyle::Type & OutValue,const TCHAR * Buffer)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195913)

<a id="sym-1217343"></a>

## LexFromString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 139 · prototype

```
void LexFromString(EDateTimeStyle::Type & OutValue,const TCHAR * Buffer)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195914)

<a id="sym-1217344"></a>

## LexToString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 140 · prototype

```
const TCHAR * LexToString(EDateTimeStyle::Type InValue)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195915)

<a id="sym-1217345"></a>

## LexTryParseString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 186 · prototype

```
bool LexTryParseString(ERoundingMode & OutValue,const TCHAR * Buffer)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195916)

<a id="sym-1217346"></a>

## LexFromString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 187 · prototype

```
void LexFromString(ERoundingMode & OutValue,const TCHAR * Buffer)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195917)

<a id="sym-1217347"></a>

## LexToString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 188 · prototype

```
const TCHAR * LexToString(ERoundingMode InValue)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195918)

<a id="sym-1217348"></a>

## FNumberFormattingOptions::FNumberFormattingOptions

Source/Runtime/Core/Public/Internationalization/Text.h, строка 222 · prototype

```
FNumberFormattingOptions::FNumberFormattingOptions()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195760)

<a id="sym-1217349"></a>

## FNumberFormattingOptions::SetAlwaysSign

Source/Runtime/Core/Public/Internationalization/Text.h, строка 225 · function

```
FNumberFormattingOptions & FNumberFormattingOptions::SetAlwaysSign(bool InValue)
```

Границы Ctags · строки 225–225

```
225 Записывает в AlwaysSign значение InValue
225 Возвращает *this
```

<a id="sym-1217350"></a>

## FNumberFormattingOptions::SetUseGrouping

Source/Runtime/Core/Public/Internationalization/Text.h, строка 228 · function

```
FNumberFormattingOptions & FNumberFormattingOptions::SetUseGrouping(bool InValue)
```

Границы Ctags · строки 228–228

```
228 Записывает в UseGrouping значение InValue
228 Возвращает *this
```

<a id="sym-1217351"></a>

## FNumberFormattingOptions::SetIndicateNearlyInteger

Source/Runtime/Core/Public/Internationalization/Text.h, строка 231 · function

```
FNumberFormattingOptions & FNumberFormattingOptions::SetIndicateNearlyInteger(bool InValue)
```

Границы Ctags · строки 231–231

```
231 Записывает в IndicateNearlyInteger значение InValue
231 Возвращает *this
```

<a id="sym-1217352"></a>

## FNumberFormattingOptions::SetRoundingMode

Source/Runtime/Core/Public/Internationalization/Text.h, строка 234 · function

```
FNumberFormattingOptions & FNumberFormattingOptions::SetRoundingMode(ERoundingMode InValue)
```

Границы Ctags · строки 234–234

```
234 Записывает в RoundingMode значение InValue
234 Возвращает *this
```

<a id="sym-1217353"></a>

## FNumberFormattingOptions::SetMinimumIntegralDigits

Source/Runtime/Core/Public/Internationalization/Text.h, строка 237 · function

```
FNumberFormattingOptions & FNumberFormattingOptions::SetMinimumIntegralDigits(int32 InValue)
```

Границы Ctags · строки 237–237

```
237 Записывает в MinimumIntegralDigits значение InValue
237 Возвращает *this
```

<a id="sym-1217354"></a>

## FNumberFormattingOptions::SetMaximumIntegralDigits

Source/Runtime/Core/Public/Internationalization/Text.h, строка 240 · function

```
FNumberFormattingOptions & FNumberFormattingOptions::SetMaximumIntegralDigits(int32 InValue)
```

Границы Ctags · строки 240–240

```
240 Записывает в MaximumIntegralDigits значение InValue
240 Возвращает *this
```

<a id="sym-1217355"></a>

## FNumberFormattingOptions::SetMinimumFractionalDigits

Source/Runtime/Core/Public/Internationalization/Text.h, строка 243 · function

```
FNumberFormattingOptions & FNumberFormattingOptions::SetMinimumFractionalDigits(int32 InValue)
```

Границы Ctags · строки 243–243

```
243 Записывает в MinimumFractionalDigits значение InValue
243 Возвращает *this
```

<a id="sym-1217356"></a>

## FNumberFormattingOptions::SetMaximumFractionalDigits

Source/Runtime/Core/Public/Internationalization/Text.h, строка 246 · function

```
FNumberFormattingOptions & FNumberFormattingOptions::SetMaximumFractionalDigits(int32 InValue)
```

Границы Ctags · строки 246–246

```
246 Записывает в MaximumFractionalDigits значение InValue
246 Возвращает *this
```

<a id="sym-1217357"></a>

## FNumberFormattingOptions::IsIdentical

Source/Runtime/Core/Public/Internationalization/Text.h, строка 254 · prototype

```
bool FNumberFormattingOptions::IsIdentical(const FNumberFormattingOptions & Other) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195763)

Комментарий исходника

```
Check to see if our formatting options match the other formatting options
```

<a id="sym-1217358"></a>

## FNumberFormattingOptions::DefaultWithGrouping

Source/Runtime/Core/Public/Internationalization/Text.h, строка 257 · prototype

```
const FNumberFormattingOptions & FNumberFormattingOptions::DefaultWithGrouping()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195764)

Комментарий исходника

```
Get the default number formatting options with grouping enabled
```

<a id="sym-1217359"></a>

## FNumberFormattingOptions::DefaultNoGrouping

Source/Runtime/Core/Public/Internationalization/Text.h, строка 260 · prototype

```
const FNumberFormattingOptions & FNumberFormattingOptions::DefaultNoGrouping()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195765)

Комментарий исходника

```
Get the default number formatting options with grouping disabled
```

<a id="sym-1217360"></a>

## FNumberParsingOptions::FNumberParsingOptions

Source/Runtime/Core/Public/Internationalization/Text.h, строка 265 · prototype

```
FNumberParsingOptions::FNumberParsingOptions()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195766)

<a id="sym-1217361"></a>

## FNumberParsingOptions::SetUseGrouping

Source/Runtime/Core/Public/Internationalization/Text.h, строка 268 · function

```
FNumberParsingOptions & FNumberParsingOptions::SetUseGrouping(bool InValue)
```

Границы Ctags · строки 268–268

```
268 Записывает в UseGrouping значение InValue
268 Возвращает *this
```

<a id="sym-1217362"></a>

## FNumberParsingOptions::SetInsideLimits

Source/Runtime/Core/Public/Internationalization/Text.h, строка 272 · function

```
FNumberParsingOptions & FNumberParsingOptions::SetInsideLimits(bool InValue)
```

Границы Ctags · строки 272–272

```
272 Записывает в InsideLimits значение InValue
272 Возвращает *this
```

<a id="sym-1217363"></a>

## FNumberParsingOptions::SetUseClamping

Source/Runtime/Core/Public/Internationalization/Text.h, строка 276 · function

```
FNumberParsingOptions & FNumberParsingOptions::SetUseClamping(bool InValue)
```

Границы Ctags · строки 276–276

```
276 Записывает в UseClamping значение InValue
276 Возвращает *this
```

<a id="sym-1217364"></a>

## FNumberParsingOptions::IsIdentical

Source/Runtime/Core/Public/Internationalization/Text.h, строка 284 · prototype

```
bool FNumberParsingOptions::IsIdentical(const FNumberParsingOptions & Other) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195769)

Комментарий исходника

```
Check to see if our parsing options match the other parsing options
```

<a id="sym-1217365"></a>

## FNumberParsingOptions::DefaultWithGrouping

Source/Runtime/Core/Public/Internationalization/Text.h, строка 287 · prototype

```
const FNumberParsingOptions & FNumberParsingOptions::DefaultWithGrouping()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195770)

Комментарий исходника

```
Get the default number parsing options with grouping enabled
```

<a id="sym-1217366"></a>

## FNumberParsingOptions::DefaultNoGrouping

Source/Runtime/Core/Public/Internationalization/Text.h, строка 290 · prototype

```
const FNumberParsingOptions & FNumberParsingOptions::DefaultNoGrouping()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195771)

Комментарий исходника

```
Get the default number parsing options with grouping disabled
```

<a id="sym-1217367"></a>

## FTextFormat::FTextFormat

Source/Runtime/Core/Public/Internationalization/Text.h, строка 317 · prototype

```
FTextFormat::FTextFormat()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196024)

Комментарий исходника

```
Construct an instance using an empty FText.
```

<a id="sym-1217368"></a>

## FTextFormat::FTextFormat

Source/Runtime/Core/Public/Internationalization/Text.h, строка 323 · prototype

```
FTextFormat::FTextFormat(const FText & InText,ETextFormatFlags InFormatFlags=ETextFormatFlags::Default)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196025)

Комментарий исходника

```
Construct an instance from an FText.
The text will be immediately compiled.
```

<a id="sym-1217369"></a>

## FTextFormat::FTextFormat

Source/Runtime/Core/Public/Internationalization/Text.h, строка 329 · prototype

```
FTextFormat::FTextFormat(const FText & InText,FTextFormatPatternDefinitionConstRef InCustomPatternDef,ETextFormatFlags InFormatFlags=ETextFormatFlags::Default)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196026)

Комментарий исходника

```
Construct an instance from an FText and custom format pattern definition.
The text will be immediately compiled.
```

<a id="sym-1217370"></a>

## FTextFormat::FromString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 335 · prototype

```
FTextFormat FTextFormat::FromString(const FString & InString,ETextFormatFlags InFormatFlags=ETextFormatFlags::Default)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196028)

Комментарий исходника

```
Construct an instance from an FString.
The string will be immediately compiled.
```

<a id="sym-1217371"></a>

## FTextFormat::FromString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 336 · prototype

```
FTextFormat FTextFormat::FromString(FString && InString,ETextFormatFlags InFormatFlags=ETextFormatFlags::Default)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196029)

<a id="sym-1217372"></a>

## FTextFormat::FromString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 342 · prototype

```
FTextFormat FTextFormat::FromString(const FString & InString,FTextFormatPatternDefinitionConstRef InCustomPatternDef,ETextFormatFlags InFormatFlags=ETextFormatFlags::Default)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196030)

Комментарий исходника

```
Construct an instance from an FString and custom format pattern definition.
The string will be immediately compiled.
```

<a id="sym-1217373"></a>

## FTextFormat::FromString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 343 · prototype

```
FTextFormat FTextFormat::FromString(FString && InString,FTextFormatPatternDefinitionConstRef InCustomPatternDef,ETextFormatFlags InFormatFlags=ETextFormatFlags::Default)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196031)

<a id="sym-1217374"></a>

## FTextFormat::IsValid

Source/Runtime/Core/Public/Internationalization/Text.h, строка 348 · prototype

```
bool FTextFormat::IsValid() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196032)

Комментарий исходника

```
Test to see whether this instance contains valid compiled data.
```

<a id="sym-1217375"></a>

## FTextFormat::IdenticalTo

Source/Runtime/Core/Public/Internationalization/Text.h, строка 353 · prototype

```
bool FTextFormat::IdenticalTo(const FTextFormat & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196033)

Комментарий исходника

```
Check whether this instance is considered identical to the other instance, based on the comparison flags provided.
```

<a id="sym-1217376"></a>

## FTextFormat::GetSourceText

Source/Runtime/Core/Public/Internationalization/Text.h, строка 359 · prototype

```
FText FTextFormat::GetSourceText() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196034)

Комментарий исходника

```
Get the source text that we're holding.
If we're holding a string then we'll construct a new text.
```

<a id="sym-1217377"></a>

## FTextFormat::GetSourceString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 365 · prototype

```
const FString & FTextFormat::GetSourceString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196035)

Комментарий исходника

```
Get the source string that we're holding.
If we're holding a text then we'll return its internal string.
```

<a id="sym-1217378"></a>

## FTextFormat::GetExpressionType

Source/Runtime/Core/Public/Internationalization/Text.h, строка 370 · prototype

```
EExpressionType FTextFormat::GetExpressionType() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196036)

Комментарий исходника

```
Get the type of expression currently compiled.
```

<a id="sym-1217379"></a>

## FTextFormat::GetFormatFlags

Source/Runtime/Core/Public/Internationalization/Text.h, строка 375 · prototype

```
ETextFormatFlags FTextFormat::GetFormatFlags() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196037)

Комментарий исходника

```
Get the format flags being used.
```

<a id="sym-1217380"></a>

## FTextFormat::GetPatternDefinition

Source/Runtime/Core/Public/Internationalization/Text.h, строка 380 · prototype

```
FTextFormatPatternDefinitionConstRef FTextFormat::GetPatternDefinition() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196038)

Комментарий исходника

```
Get the format pattern definition being used.
```

<a id="sym-1217381"></a>

## FTextFormat::ValidatePattern

Source/Runtime/Core/Public/Internationalization/Text.h, строка 386 · prototype

```
bool FTextFormat::ValidatePattern(const FCulturePtr & InCulture,TArray<FString> & OutValidationErrors) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196039)

Комментарий исходника

```
Validate the format pattern is valid based on the rules of the given culture (or null to use the current language).
@return true if the pattern is valid, or false if not (false may also fill in OutValidationErrors).
```

<a id="sym-1217382"></a>

## FTextFormat::GetFormatArgumentNames

Source/Runtime/Core/Public/Internationalization/Text.h, строка 391 · prototype

```
void FTextFormat::GetFormatArgumentNames(TArray<FString> & OutArgumentNames) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196040)

Комментарий исходника

```
Append the names of any arguments to the given array.
```

<a id="sym-1217383"></a>

## FTextFormat::FTextFormat

Source/Runtime/Core/Public/Internationalization/Text.h, строка 398 · prototype

```
FTextFormat::FTextFormat(FString && InString,FTextFormatPatternDefinitionConstRef InCustomPatternDef,ETextFormatFlags InFormatFlags)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196027)

Комментарий исходника

```
Construct an instance from an FString.
The string will be immediately compiled.
```

<a id="sym-1217384"></a>

## FText::GetEmpty

Source/Runtime/Core/Public/Internationalization/Text.h, строка 410 · prototype

```
const FText & FText::GetEmpty()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195773)

<a id="sym-1217385"></a>

## FText::FText

Source/Runtime/Core/Public/Internationalization/Text.h, строка 414 · prototype

```
FText::FText()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195772)

<a id="sym-1217386"></a>

## FText::FText

Source/Runtime/Core/Public/Internationalization/Text.h, строка 416 · prototype

```
FText::FText(const FText &)
```

Явное объявление · строки 416–416

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1217387"></a>

## FText::operator =

Source/Runtime/Core/Public/Internationalization/Text.h, строка 417 · prototype

```
FText & FText::operator =(const FText &)
```

Явное объявление · строки 417–417

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1217388"></a>

## FText::FText

Source/Runtime/Core/Public/Internationalization/Text.h, строка 419 · prototype

```
FText::FText(FText && Other)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195778)

<a id="sym-1217389"></a>

## FText::operator =

Source/Runtime/Core/Public/Internationalization/Text.h, строка 420 · prototype

```
FText & FText::operator =(FText && Other)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195779)

<a id="sym-1217390"></a>

## FText::AsNumber

Source/Runtime/Core/Public/Internationalization/Text.h, строка 428 · prototype

```
FText FText::AsNumber(float Val,const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Комментарий исходника

```
Generate an FText that represents the passed number in the current culture
```

<a id="sym-1217391"></a>

## FText::AsNumber

Source/Runtime/Core/Public/Internationalization/Text.h, строка 429 · prototype

```
FText FText::AsNumber(double Val,const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Комментарий исходника

```
Generate an FText that represents the passed number in the current culture
```

<a id="sym-1217392"></a>

## FText::AsNumber

Source/Runtime/Core/Public/Internationalization/Text.h, строка 430 · prototype

```
FText FText::AsNumber(int8 Val,const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Комментарий исходника

```
Generate an FText that represents the passed number in the current culture
```

<a id="sym-1217393"></a>

## FText::AsNumber

Source/Runtime/Core/Public/Internationalization/Text.h, строка 431 · prototype

```
FText FText::AsNumber(int16 Val,const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Комментарий исходника

```
Generate an FText that represents the passed number in the current culture
```

<a id="sym-1217394"></a>

## FText::AsNumber

Source/Runtime/Core/Public/Internationalization/Text.h, строка 432 · prototype

```
FText FText::AsNumber(int32 Val,const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Комментарий исходника

```
Generate an FText that represents the passed number in the current culture
```

<a id="sym-1217395"></a>

## FText::AsNumber

Source/Runtime/Core/Public/Internationalization/Text.h, строка 433 · prototype

```
FText FText::AsNumber(int64 Val,const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Комментарий исходника

```
Generate an FText that represents the passed number in the current culture
```

<a id="sym-1217396"></a>

## FText::AsNumber

Source/Runtime/Core/Public/Internationalization/Text.h, строка 434 · prototype

```
FText FText::AsNumber(uint8 Val,const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Комментарий исходника

```
Generate an FText that represents the passed number in the current culture
```

<a id="sym-1217397"></a>

## FText::AsNumber

Source/Runtime/Core/Public/Internationalization/Text.h, строка 435 · prototype

```
FText FText::AsNumber(uint16 Val,const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Комментарий исходника

```
Generate an FText that represents the passed number in the current culture
```

<a id="sym-1217398"></a>

## FText::AsNumber

Source/Runtime/Core/Public/Internationalization/Text.h, строка 436 · prototype

```
FText FText::AsNumber(uint32 Val,const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Комментарий исходника

```
Generate an FText that represents the passed number in the current culture
```

<a id="sym-1217399"></a>

## FText::AsNumber

Source/Runtime/Core/Public/Internationalization/Text.h, строка 437 · prototype

```
FText FText::AsNumber(uint64 Val,const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Комментарий исходника

```
Generate an FText that represents the passed number in the current culture
```

<a id="sym-1217400"></a>

## FText::AsNumber

Source/Runtime/Core/Public/Internationalization/Text.h, строка 438 · prototype

```
FText FText::AsNumber(long Val,const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Комментарий исходника

```
Generate an FText that represents the passed number in the current culture
```

<a id="sym-1217401"></a>

## FText::AsCurrency

Source/Runtime/Core/Public/Internationalization/Text.h, строка 441 · prototype

```
FText FText::AsCurrency(float Val,const FString & CurrencyCode=FString (),const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217402"></a>

## FText::AsCurrency

Source/Runtime/Core/Public/Internationalization/Text.h, строка 442 · prototype

```
FText FText::AsCurrency(double Val,const FString & CurrencyCode=FString (),const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217403"></a>

## FText::AsCurrency

Source/Runtime/Core/Public/Internationalization/Text.h, строка 443 · prototype

```
FText FText::AsCurrency(int8 Val,const FString & CurrencyCode=FString (),const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217404"></a>

## FText::AsCurrency

Source/Runtime/Core/Public/Internationalization/Text.h, строка 444 · prototype

```
FText FText::AsCurrency(int16 Val,const FString & CurrencyCode=FString (),const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217405"></a>

## FText::AsCurrency

Source/Runtime/Core/Public/Internationalization/Text.h, строка 445 · prototype

```
FText FText::AsCurrency(int32 Val,const FString & CurrencyCode=FString (),const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217406"></a>

## FText::AsCurrency

Source/Runtime/Core/Public/Internationalization/Text.h, строка 446 · prototype

```
FText FText::AsCurrency(int64 Val,const FString & CurrencyCode=FString (),const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217407"></a>

## FText::AsCurrency

Source/Runtime/Core/Public/Internationalization/Text.h, строка 447 · prototype

```
FText FText::AsCurrency(uint8 Val,const FString & CurrencyCode=FString (),const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217408"></a>

## FText::AsCurrency

Source/Runtime/Core/Public/Internationalization/Text.h, строка 448 · prototype

```
FText FText::AsCurrency(uint16 Val,const FString & CurrencyCode=FString (),const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217409"></a>

## FText::AsCurrency

Source/Runtime/Core/Public/Internationalization/Text.h, строка 449 · prototype

```
FText FText::AsCurrency(uint32 Val,const FString & CurrencyCode=FString (),const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217410"></a>

## FText::AsCurrency

Source/Runtime/Core/Public/Internationalization/Text.h, строка 450 · prototype

```
FText FText::AsCurrency(uint64 Val,const FString & CurrencyCode=FString (),const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217411"></a>

## FText::AsCurrency

Source/Runtime/Core/Public/Internationalization/Text.h, строка 451 · prototype

```
FText FText::AsCurrency(long Val,const FString & CurrencyCode=FString (),const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217412"></a>

## FText::AsCurrencyBase

Source/Runtime/Core/Public/Internationalization/Text.h, строка 459 · prototype

```
FText FText::AsCurrencyBase(int64 BaseVal,const FString & CurrencyCode,const FCulturePtr & TargetCulture=NULL,int32 ForceDecimalPlaces=-1)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195805)

Комментарий исходника

```
Generate an FText that represents the passed number as currency in the current culture.
BaseVal is specified in the smallest fractional value of the currency and will be converted for formatting according to the selected culture.
Keep in mind the CurrencyCode is completely independent of the culture it's displayed in (and they do not imply one another).
For example: FText::AsCurrencyBase(650, TEXT("EUR")); would return an FText of "<EUR>6.50" in most English cultures (en_US/en_UK) and "6,50<EUR>" in Spanish (es_ES) (where <EUR> is U+20AC)
```

<a id="sym-1217413"></a>

## FText::AsPercent

Source/Runtime/Core/Public/Internationalization/Text.h, строка 464 · prototype

```
FText FText::AsPercent(float Val,const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Комментарий исходника

```
Generate an FText that represents the passed number as a percentage in the current culture
```

<a id="sym-1217414"></a>

## FText::AsPercent

Source/Runtime/Core/Public/Internationalization/Text.h, строка 465 · prototype

```
FText FText::AsPercent(double Val,const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL)
```

Комментарий исходника

```
Generate an FText that represents the passed number as a percentage in the current culture
```

<a id="sym-1217415"></a>

## FText::AsDate

Source/Runtime/Core/Public/Internationalization/Text.h, строка 475 · prototype

```
FText FText::AsDate(const FDateTime & DateTime,const EDateTimeStyle::Type DateStyle=EDateTimeStyle::Default,const FString & TimeZone=FString (),const FCulturePtr & TargetCulture=NULL)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195807)

Комментарий исходника

```
Generate an FText that represents the given timestamp as a date/time in the current culture using the given timezone (default is the local timezone).

This function will convert the given timestamp from UTC (eg, FDateTime::UtcNow()) to the given timezone (taking into account DST).
If using a local timestamp (eg, FDateTime::Now()) then you MUST use FText::GetInvariantTimeZone() as the TimeZone argument to avoid additional timezone conversion.

@note The overload using a custom pattern uses strftime-like syntax (see FDateTime::ToFormattedString).
```

<a id="sym-1217416"></a>

## FText::AsDateTime

Source/Runtime/Core/Public/Internationalization/Text.h, строка 476 · prototype

```
FText FText::AsDateTime(const FDateTime & DateTime,const EDateTimeStyle::Type DateStyle=EDateTimeStyle::Default,const EDateTimeStyle::Type TimeStyle=EDateTimeStyle::Default,const FString & TimeZone=FString (),const FCulturePtr & TargetCulture=NULL)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195808)

Комментарий исходника

```
Generate an FText that represents the given timestamp as a date/time in the current culture using the given timezone (default is the local timezone).

This function will convert the given timestamp from UTC (eg, FDateTime::UtcNow()) to the given timezone (taking into account DST).
If using a local timestamp (eg, FDateTime::Now()) then you MUST use FText::GetInvariantTimeZone() as the TimeZone argument to avoid additional timezone conversion.

@note The overload using a custom pattern uses strftime-like syntax (see FDateTime::ToFormattedString).
```

<a id="sym-1217417"></a>

## FText::AsDateTime

Source/Runtime/Core/Public/Internationalization/Text.h, строка 477 · prototype

```
FText FText::AsDateTime(const FDateTime & DateTime,const FString & CustomPattern,const FString & TimeZone=FString (),const FCulturePtr & TargetCulture=NULL)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195809)

Комментарий исходника

```
Generate an FText that represents the given timestamp as a date/time in the current culture using the given timezone (default is the local timezone).

This function will convert the given timestamp from UTC (eg, FDateTime::UtcNow()) to the given timezone (taking into account DST).
If using a local timestamp (eg, FDateTime::Now()) then you MUST use FText::GetInvariantTimeZone() as the TimeZone argument to avoid additional timezone conversion.

@note The overload using a custom pattern uses strftime-like syntax (see FDateTime::ToFormattedString).
```

<a id="sym-1217418"></a>

## FText::AsTime

Source/Runtime/Core/Public/Internationalization/Text.h, строка 478 · prototype

```
FText FText::AsTime(const FDateTime & DateTime,const EDateTimeStyle::Type TimeStyle=EDateTimeStyle::Default,const FString & TimeZone=FString (),const FCulturePtr & TargetCulture=NULL)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195810)

Комментарий исходника

```
Generate an FText that represents the given timestamp as a date/time in the current culture using the given timezone (default is the local timezone).

This function will convert the given timestamp from UTC (eg, FDateTime::UtcNow()) to the given timezone (taking into account DST).
If using a local timestamp (eg, FDateTime::Now()) then you MUST use FText::GetInvariantTimeZone() as the TimeZone argument to avoid additional timezone conversion.

@note The overload using a custom pattern uses strftime-like syntax (see FDateTime::ToFormattedString).
```

<a id="sym-1217419"></a>

## FText::AsTimespan

Source/Runtime/Core/Public/Internationalization/Text.h, строка 483 · prototype

```
FText FText::AsTimespan(const FTimespan & Timespan,const FCulturePtr & TargetCulture=NULL)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195811)

Комментарий исходника

```
Generate an FText that represents the given timespan in the current culture, as a delta-time representation (eg, {Hours}:{Minutes}:{Seconds} or {Minutes}:{Seconds}).
```

<a id="sym-1217420"></a>

## FText::GetInvariantTimeZone

Source/Runtime/Core/Public/Internationalization/Text.h, строка 488 · prototype

```
FString FText::GetInvariantTimeZone()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195815)

Комментарий исходника

```
Gets the time zone string that represents a non-specific, zero offset, culture invariant time zone.
```

<a id="sym-1217421"></a>

## FText::AsMemory

Source/Runtime/Core/Public/Internationalization/Text.h, строка 493 · prototype

```
FText FText::AsMemory(uint64 NumBytes,const FNumberFormattingOptions * const Options=NULL,const FCulturePtr & TargetCulture=NULL,EMemoryUnitStandard UnitStandard=EMemoryUnitStandard::IEC)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195812)

Комментарий исходника

```
Generate an FText that represents the passed number as a memory size in the current culture
```

<a id="sym-1217422"></a>

## FText::AsMemory

Source/Runtime/Core/Public/Internationalization/Text.h, строка 498 · prototype

```
FText FText::AsMemory(uint64 NumBytes,EMemoryUnitStandard UnitStandard)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195813)

Комментарий исходника

```
Generate an FText that represents the passed number as a memory size in the current culture
```

<a id="sym-1217423"></a>

## FText::AsMemory

Source/Runtime/Core/Public/Internationalization/Text.h, строка 504 · prototype

```
FText FText::AsMemory(uint64 NumBytes,EMemoryUnit Unit,const FNumberFormattingOptions * const Options=nullptr,const FCulturePtr & TargetCulture=nullptr)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195814)

Комментарий исходника

```
Generate an FText that represents the passed number as a memory size in the current culture, expressed in a specific unit.
Use EMemoryUnit::Auto_IEC or EMemoryUnit::Auto_SI to preserve the default magnitude-based selection behavior.
```

<a id="sym-1217424"></a>

## FText::FromStringTable

Source/Runtime/Core/Public/Internationalization/Text.h, строка 510 · prototype

```
FText FText::FromStringTable(const FName InTableId,const FTextKey & InKey,const EStringTableLoadingPolicy InLoadingPolicy=EStringTableLoadingPolicy::FindOrLoad)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195821)

Комментарий исходника

```
Attempts to create an FText instance from a string table ID and key (this is the same as the LOCTABLE macro, except this can also work with non-literal string values).
@return The found text, or a dummy FText if not found.
```

<a id="sym-1217425"></a>

## FText::FromName

Source/Runtime/Core/Public/Internationalization/Text.h, строка 515 · prototype

```
FText FText::FromName(const FName & Val)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195822)

Комментарий исходника

```
Generate an FText representing the pass name
```

<a id="sym-1217426"></a>

## FText::FromString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 520 · prototype

```
FText FText::FromString(const ANSICHAR * String)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195823)

Комментарий исходника

```
Generate an FText representing the passed in string
```

<a id="sym-1217427"></a>

## FText::FromString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 521 · prototype

```
FText FText::FromString(const UTF8CHAR * String)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195824)

Комментарий исходника

```
Generate an FText representing the passed in string
```

<a id="sym-1217428"></a>

## FText::FromString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 522 · prototype

```
FText FText::FromString(const WIDECHAR * String)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195825)

Комментарий исходника

```
Generate an FText representing the passed in string
```

<a id="sym-1217429"></a>

## FText::FromString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 523 · prototype

```
FText FText::FromString(const FAnsiString & String)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195826)

Комментарий исходника

```
Generate an FText representing the passed in string
```

<a id="sym-1217430"></a>

## FText::FromString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 524 · prototype

```
FText FText::FromString(const FString & String)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195827)

Комментарий исходника

```
Generate an FText representing the passed in string
```

<a id="sym-1217431"></a>

## FText::FromString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 525 · prototype

```
FText FText::FromString(FString && String)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195828)

Комментарий исходника

```
Generate an FText representing the passed in string
```

<a id="sym-1217432"></a>

## FText::FromString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 526 · prototype

```
FText FText::FromString(const FUtf8String & String)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195829)

Комментарий исходника

```
Generate an FText representing the passed in string
```

<a id="sym-1217433"></a>

## FText::FromStringView

Source/Runtime/Core/Public/Internationalization/Text.h, строка 531 · prototype

```
FText FText::FromStringView(FAnsiStringView InString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195830)

Комментарий исходника

```
Generate a FText representing the passed string view
```

<a id="sym-1217434"></a>

## FText::FromStringView

Source/Runtime/Core/Public/Internationalization/Text.h, строка 532 · prototype

```
FText FText::FromStringView(FUtf8StringView InString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195831)

Комментарий исходника

```
Generate a FText representing the passed string view
```

<a id="sym-1217435"></a>

## FText::FromStringView

Source/Runtime/Core/Public/Internationalization/Text.h, строка 533 · prototype

```
FText FText::FromStringView(FWideStringView InString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195832)

Комментарий исходника

```
Generate a FText representing the passed string view
```

<a id="sym-1217436"></a>

## FText::AsCultureInvariant

Source/Runtime/Core/Public/Internationalization/Text.h, строка 538 · prototype

```
FText FText::AsCultureInvariant(const ANSICHAR * String)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195833)

Комментарий исходника

```
Generate a culture invariant FText representing the passed in string
```

<a id="sym-1217437"></a>

## FText::AsCultureInvariant

Source/Runtime/Core/Public/Internationalization/Text.h, строка 539 · prototype

```
FText FText::AsCultureInvariant(const UTF8CHAR * String)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195834)

Комментарий исходника

```
Generate a culture invariant FText representing the passed in string
```

<a id="sym-1217438"></a>

## FText::AsCultureInvariant

Source/Runtime/Core/Public/Internationalization/Text.h, строка 540 · prototype

```
FText FText::AsCultureInvariant(const WIDECHAR * String)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195835)

Комментарий исходника

```
Generate a culture invariant FText representing the passed in string
```

<a id="sym-1217439"></a>

## FText::AsCultureInvariant

Source/Runtime/Core/Public/Internationalization/Text.h, строка 541 · prototype

```
FText FText::AsCultureInvariant(FAnsiStringView String)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195836)

Комментарий исходника

```
Generate a culture invariant FText representing the passed in string
```

<a id="sym-1217440"></a>

## FText::AsCultureInvariant

Source/Runtime/Core/Public/Internationalization/Text.h, строка 542 · prototype

```
FText FText::AsCultureInvariant(FUtf8StringView String)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195837)

Комментарий исходника

```
Generate a culture invariant FText representing the passed in string
```

<a id="sym-1217441"></a>

## FText::AsCultureInvariant

Source/Runtime/Core/Public/Internationalization/Text.h, строка 543 · prototype

```
FText FText::AsCultureInvariant(FWideStringView String)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195838)

Комментарий исходника

```
Generate a culture invariant FText representing the passed in string
```

<a id="sym-1217442"></a>

## FText::AsCultureInvariant

Source/Runtime/Core/Public/Internationalization/Text.h, строка 544 · prototype

```
FText FText::AsCultureInvariant(FString && String)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195839)

Комментарий исходника

```
Generate a culture invariant FText representing the passed in string
```

<a id="sym-1217443"></a>

## FText::AsCultureInvariant

Source/Runtime/Core/Public/Internationalization/Text.h, строка 549 · prototype

```
FText FText::AsCultureInvariant(FText Text)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195840)

Комментарий исходника

```
Generate a culture invariant FText representing the passed in FText
```

<a id="sym-1217444"></a>

## FText::AsLocalizable_Advanced

Source/Runtime/Core/Public/Internationalization/Text.h, строка 563 · prototype

```
FText FText::AsLocalizable_Advanced(const FTextKey & Namespace,const FTextKey & Key,const TCHAR * String,FStringView InDevNotes=TEXTVIEW (""))
```

[Разбор связанной реализации](symbols-1196.md#sym-1195841)

<a id="sym-1217445"></a>

## FText::AsLocalizable_Advanced

Source/Runtime/Core/Public/Internationalization/Text.h, строка 564 · prototype

```
FText FText::AsLocalizable_Advanced(const FTextKey & Namespace,const FTextKey & Key,FStringView String,FStringView InDevNotes=TEXTVIEW (""))
```

[Разбор связанной реализации](symbols-1196.md#sym-1195842)

<a id="sym-1217446"></a>

## FText::AsLocalizable_Advanced

Source/Runtime/Core/Public/Internationalization/Text.h, строка 565 · prototype

```
FText FText::AsLocalizable_Advanced(const FTextKey & Namespace,const FTextKey & Key,FString && String,FStringView InDevNotes=TEXTVIEW (""))
```

[Разбор связанной реализации](symbols-1196.md#sym-1195843)

<a id="sym-1217447"></a>

## FText::AsLocalizable_Advanced_LocText

Source/Runtime/Core/Public/Internationalization/Text.h, строка 566 · prototype

```
FText FText::AsLocalizable_Advanced_LocText(const TCHAR * Namespace,const TCHAR * Key,const TCHAR * String,FStringView InDevNotes=TEXTVIEW (""))
```

[Разбор связанной реализации](symbols-1196.md#sym-1195844)

<a id="sym-1217448"></a>

## FText::AsLocalizable_Advanced

Source/Runtime/Core/Public/Internationalization/Text.h, строка 568 · prototype

```
FText FText::AsLocalizable_Advanced(const FTextKey & Namespace,const FTextKey & Key,const TCHAR * String)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195845)

<a id="sym-1217449"></a>

## FText::AsLocalizable_Advanced

Source/Runtime/Core/Public/Internationalization/Text.h, строка 569 · prototype

```
FText FText::AsLocalizable_Advanced(const FTextKey & Namespace,const FTextKey & Key,FStringView String)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195846)

<a id="sym-1217450"></a>

## FText::AsLocalizable_Advanced

Source/Runtime/Core/Public/Internationalization/Text.h, строка 570 · prototype

```
FText FText::AsLocalizable_Advanced(const FTextKey & Namespace,const FTextKey & Key,FString && String)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195847)

<a id="sym-1217451"></a>

## FText::AsLocalizable_Advanced_LocText

Source/Runtime/Core/Public/Internationalization/Text.h, строка 571 · prototype

```
FText FText::AsLocalizable_Advanced_LocText(const TCHAR * Namespace,const TCHAR * Key,const TCHAR * String)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195848)

<a id="sym-1217452"></a>

## FText::FindTextInLiveTable_Advanced

Source/Runtime/Core/Public/Internationalization/Text.h, строка 587 · prototype

```
bool FText::FindTextInLiveTable_Advanced(const FTextKey & Namespace,const FTextKey & Key,FText & OutText,const FString * const SourceString=nullptr)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195849)

Комментарий исходника

```
=== !! This is an ADVANCED function. USE WITH CAUTION !! ===

Attempt to dynamically reference an EXISTING FText via its active display string in the live table.
Note: This can ONLY find text that is currently localized (gathered, translated, and has an active display string in FTextLocalizationManager). If you need to find a localizable but untranslated text, see FText::AsLocalizable_Advanced.
Note: Direct dynamic references to FText are EXTREMELY FRAGILE, and you may want to use a string table instead!

@param Namespace The namespace of the text to find (if any).
@param Key The key of the text to find.
@param SourceString If set (not empty) then the found text must also have been created from this source string.

@return true if OutText was set; otherwise false and OutText will be unmodified
```

<a id="sym-1217453"></a>

## FText::ToString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 589 · prototype

```
const FString & FText::ToString() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195850)

<a id="sym-1217454"></a>

## FText::BuildSourceString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 592 · prototype

```
FString FText::BuildSourceString() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195851)

Комментарий исходника

```
Deep build of the source string for this FText, climbing the history hierarchy
```

<a id="sym-1217455"></a>

## FText::IsNumeric

Source/Runtime/Core/Public/Internationalization/Text.h, строка 594 · prototype

```
bool FText::IsNumeric() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195852)

<a id="sym-1217456"></a>

## FText::CompareTo

Source/Runtime/Core/Public/Internationalization/Text.h, строка 596 · prototype

```
int32 FText::CompareTo(const FText & Other,const ETextComparisonLevel::Type ComparisonLevel=ETextComparisonLevel::Default) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195853)

<a id="sym-1217457"></a>

## FText::CompareToCaseIgnored

Source/Runtime/Core/Public/Internationalization/Text.h, строка 597 · prototype

```
int32 FText::CompareToCaseIgnored(const FText & Other) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195854)

<a id="sym-1217458"></a>

## FText::EqualTo

Source/Runtime/Core/Public/Internationalization/Text.h, строка 599 · prototype

```
bool FText::EqualTo(const FText & Other,const ETextComparisonLevel::Type ComparisonLevel=ETextComparisonLevel::Default) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195855)

<a id="sym-1217459"></a>

## FText::EqualToCaseIgnored

Source/Runtime/Core/Public/Internationalization/Text.h, строка 600 · prototype

```
bool FText::EqualToCaseIgnored(const FText & Other) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195856)

<a id="sym-1217460"></a>

## FText::IdenticalTo

Source/Runtime/Core/Public/Internationalization/Text.h, строка 610 · prototype

```
bool FText::IdenticalTo(const FText & Other,const ETextIdenticalModeFlags CompareModeFlags=ETextIdenticalModeFlags::None) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195867)

Комментарий исходника

```
Check to see if this FText is identical to the other FText

@note This function defaults to only testing that the internal data has the same target (which makes it very fast!), rather than performing any deep or lexical analysis.
      The ETextIdenticalModeFlags can modify this default behavior. See the comments on those flag options for more information.

@note If you actually want to perform a full lexical comparison, then you need to use EqualTo instead.
```

<a id="sym-1217461"></a>

## FText::FSortPredicate::FSortPredicate

Source/Runtime/Core/Public/Internationalization/Text.h, строка 615 · prototype

```
FText::FSortPredicate::FSortPredicate(const ETextComparisonLevel::Type ComparisonLevel=ETextComparisonLevel::Default)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195153) · [вариант 2](symbols-1196.md#sym-1195574)

<a id="sym-1217462"></a>

## FText::FSortPredicate::operator ()

Source/Runtime/Core/Public/Internationalization/Text.h, строка 617 · prototype

```
bool FText::FSortPredicate::operator ()(const FText & A,const FText & B) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195154) · [вариант 2](symbols-1196.md#sym-1195575)

<a id="sym-1217463"></a>

## FText::IsEmpty

Source/Runtime/Core/Public/Internationalization/Text.h, строка 626 · prototype

```
bool FText::IsEmpty() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195781)

<a id="sym-1217464"></a>

## FText::IsEmptyOrWhitespace

Source/Runtime/Core/Public/Internationalization/Text.h, строка 628 · prototype

```
bool FText::IsEmptyOrWhitespace() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195782)

<a id="sym-1217465"></a>

## FText::ToLower

Source/Runtime/Core/Public/Internationalization/Text.h, строка 634 · prototype

```
FText FText::ToLower() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195783)

Комментарий исходника

```
Transforms the text to lowercase in a culture correct way.
@note The returned instance is linked to the original and will be rebuilt if the active culture is changed.
```

<a id="sym-1217466"></a>

## FText::ToUpper

Source/Runtime/Core/Public/Internationalization/Text.h, строка 640 · prototype

```
FText FText::ToUpper() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195784)

Комментарий исходника

```
Transforms the text to uppercase in a culture correct way.
@note The returned instance is linked to the original and will be rebuilt if the active culture is changed.
```

<a id="sym-1217467"></a>

## FText::TrimPreceding

Source/Runtime/Core/Public/Internationalization/Text.h, строка 645 · prototype

```
FText FText::TrimPreceding(const FText &)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195785)

Комментарий исходника

```
Removes any whitespace characters from the start of the text.
```

<a id="sym-1217468"></a>

## FText::TrimTrailing

Source/Runtime/Core/Public/Internationalization/Text.h, строка 650 · prototype

```
FText FText::TrimTrailing(const FText &)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195786)

Комментарий исходника

```
Removes any whitespace characters from the end of the text.
```

<a id="sym-1217469"></a>

## FText::TrimPrecedingAndTrailing

Source/Runtime/Core/Public/Internationalization/Text.h, строка 655 · prototype

```
FText FText::TrimPrecedingAndTrailing(const FText &)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195787)

Комментарий исходника

```
Removes any whitespace characters from the start and end of the text.
```

<a id="sym-1217470"></a>

## FText::IsWhitespace

Source/Runtime/Core/Public/Internationalization/Text.h, строка 661 · prototype

```
bool FText::IsWhitespace(const TCHAR Char)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195788)

Комментарий исходника

```
Check to see if the given character is considered whitespace by the current culture
```

<a id="sym-1217471"></a>

## FText::GetFormatPatternParameters

Source/Runtime/Core/Public/Internationalization/Text.h, строка 663 · prototype

```
void FText::GetFormatPatternParameters(const FTextFormat & Fmt,TArray<FString> & ParameterNames)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195789)

<a id="sym-1217472"></a>

## FText::Format

Source/Runtime/Core/Public/Internationalization/Text.h, строка 675 · prototype

```
FText FText::Format(FTextFormat Fmt,const FFormatNamedArguments & InArguments)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195790)

Комментарий исходника

```
Format the given map of key->value pairs as named arguments within the given format pattern

@note You may want to pre-compile your FText pattern into a FTextFormat prior to performing formats within a loop or on a critical path,
      as this can save CPU cycles, memory, and mutex resources vs re-compiling the pattern for each format call. See FTextFormat for more info.

@param Fmt The format pattern to use
@param InArguments The map of key->value pairs to inject into the format pattern
@return The formatted FText
```

<a id="sym-1217473"></a>

## FText::Format

Source/Runtime/Core/Public/Internationalization/Text.h, строка 676 · prototype

```
FText FText::Format(FTextFormat Fmt,FFormatNamedArguments && InArguments)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195791)

Комментарий исходника

```
Format the given map of key->value pairs as named arguments within the given format pattern

@note You may want to pre-compile your FText pattern into a FTextFormat prior to performing formats within a loop or on a critical path,
      as this can save CPU cycles, memory, and mutex resources vs re-compiling the pattern for each format call. See FTextFormat for more info.

@param Fmt The format pattern to use
@param InArguments The map of key->value pairs to inject into the format pattern
@return The formatted FText
```

<a id="sym-1217474"></a>

## FText::Format

Source/Runtime/Core/Public/Internationalization/Text.h, строка 688 · prototype

```
FText FText::Format(FTextFormat Fmt,const FFormatOrderedArguments & InArguments)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195792)

Комментарий исходника

```
Format the given list values as ordered arguments within the given format pattern

@note You may want to pre-compile your FText pattern into a FTextFormat prior to performing formats within a loop or on a critical path,
      as this can save CPU cycles, memory, and mutex resources vs re-compiling the pattern for each format call. See FTextFormat for more info.

@param Fmt The format pattern to use
@param InArguments The list of values to inject into the format pattern
@return The formatted FText
```

<a id="sym-1217475"></a>

## FText::Format

Source/Runtime/Core/Public/Internationalization/Text.h, строка 689 · prototype

```
FText FText::Format(FTextFormat Fmt,FFormatOrderedArguments && InArguments)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195793)

Комментарий исходника

```
Format the given list values as ordered arguments within the given format pattern

@note You may want to pre-compile your FText pattern into a FTextFormat prior to performing formats within a loop or on a critical path,
      as this can save CPU cycles, memory, and mutex resources vs re-compiling the pattern for each format call. See FTextFormat for more info.

@param Fmt The format pattern to use
@param InArguments The list of values to inject into the format pattern
@return The formatted FText
```

<a id="sym-1217476"></a>

## FText::Format

Source/Runtime/Core/Public/Internationalization/Text.h, строка 704 · function

```
FText FText::Format(FTextFormat Fmt,ArgTypes...Args)
```

AST · строки 704–714

```
706 Операция — static_assert((TIsConstructible<FFormatArgumentValue, ArgTypes>::Value && ...), "Invalid argument type passed to FText::Format");
707 Операция — static_assert(sizeof...(Args) > 0, "FText::Format expects at least one non-format argument");
711 Объявляет — FText (*CorrectFormat)(FTextFormat, FFormatOrderedArguments&&) = Format;
713 Возвращает CorrectFormat(MoveTemp(Fmt), FFormatOrderedArguments{ MoveTemp(Args)... })
```

<a id="sym-1217477"></a>

## FText::FormatNamed

Source/Runtime/Core/Public/Internationalization/Text.h, строка 729 · prototype

```
FText FText::FormatNamed(FTextFormat Fmt,TArguments &&...Args)
```

[Разбор связанной реализации](symbols-1218.md#sym-1217551)

Комментарий исходника

```
Format the given list of variadic key->value pairs as named arguments within the given format pattern

@note You may want to pre-compile your FText pattern into a FTextFormat prior to performing formats within a loop or on a critical path,
      as this can save CPU cycles, memory, and mutex resources vs re-compiling the pattern for each format call. See FTextFormat for more info.

@usage FText::FormatNamed(LOCTEXT("PlayerNameFmt", "{PlayerName} is really cool"), TEXT("PlayerName"), FText::FromString(PlayerName));

@param Fmt The format pattern to use
@param Args A variadic list of "key then value" pairs to inject into the format pattern (must be an even number)
@return The formatted FText
```

<a id="sym-1217478"></a>

## FText::FormatOrdered

Source/Runtime/Core/Public/Internationalization/Text.h, строка 744 · prototype

```
FText FText::FormatOrdered(FTextFormat Fmt,TArguments &&...Args)
```

[Разбор связанной реализации](symbols-1218.md#sym-1217552)

Комментарий исходника

```
Format the given list of variadic values as ordered arguments within the given format pattern

@note You may want to pre-compile your FText pattern into a FTextFormat prior to performing formats within a loop or on a critical path,
      as this can save CPU cycles, memory, and mutex resources vs re-compiling the pattern for each format call. See FTextFormat for more info.

@usage FText::FormatOrdered(LOCTEXT("PlayerNameFmt", "{0} is really cool"), FText::FromString(PlayerName));

@param Fmt The format pattern to use
@param Args A variadic list of values to inject into the format pattern
@return The formatted FText
```

<a id="sym-1217479"></a>

## FText::Join

Source/Runtime/Core/Public/Internationalization/Text.h, строка 754 · prototype

```
FText FText::Join(const FText & Delimiter,const FFormatOrderedArguments & Args)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195797)

Комментарий исходника

```
Join an arbitrary list of formattable values together, separated by the given delimiter
@note Internally this uses FText::Format with a generated culture invariant format pattern

@param Delimiter The delimiter to insert between the items
@param Args An array of formattable values to join together
@return The joined FText
```

<a id="sym-1217480"></a>

## FText::Join

Source/Runtime/Core/Public/Internationalization/Text.h, строка 755 · prototype

```
FText FText::Join(const FText & Delimiter,const TArray<FText> & Args)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195798)

Комментарий исходника

```
Join an arbitrary list of formattable values together, separated by the given delimiter
@note Internally this uses FText::Format with a generated culture invariant format pattern

@param Delimiter The delimiter to insert between the items
@param Args An array of formattable values to join together
@return The joined FText
```

<a id="sym-1217481"></a>

## FText::Join

Source/Runtime/Core/Public/Internationalization/Text.h, строка 766 · function

```
FText FText::Join(const FText & Delimiter,ArgTypes...Args)
```

AST · строки 766–772

```
768 Операция — static_assert((TIsConstructible<FFormatArgumentValue, ArgTypes>::Value && ...), "Invalid argument type passed to FText::Join");
769 Операция — static_assert(sizeof...(Args) > 0, "FText::Join expects at least one non-format argument");
771 Возвращает Join(Delimiter, FFormatOrderedArguments{ MoveTemp(Args)... })
```

<a id="sym-1217482"></a>

## FText::FromTextGenerator

Source/Runtime/Core/Public/Internationalization/Text.h, строка 780 · prototype

```
FText FText::FromTextGenerator(const TSharedRef<ITextGenerator> & TextGenerator)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195799)

Комментарий исходника

```
Produces a custom-generated FText. Can be used for objects that produce text dependent on localized strings but
that do not fit the standard formats.

@param TextGenerator the text generator object that will generate the text
```

<a id="sym-1217483"></a>

## FText::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Core/Public/Internationalization/Text.h, строка 782 · prototype

```
FText::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<ITextGenerator>,FCreateTextGeneratorDelegate,FStructuredArchive::FRecord)
```

Явное объявление · строки 782–782

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<ITextGenerator>,FCreateTextGeneratorDelegate,FStructuredArchive::FRecord). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1217484"></a>

## FText::FindRegisteredTextGenerator

Source/Runtime/Core/Public/Internationalization/Text.h, строка 788 · prototype

```
FCreateTextGeneratorDelegate FText::FindRegisteredTextGenerator(FName TypeID)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195800)

Комментарий исходника

```
Returns the text generator factory function registered under the specified name, if any.

@param TypeID the name under which to look up the factory function
```

<a id="sym-1217485"></a>

## FText::RegisterTextGenerator

Source/Runtime/Core/Public/Internationalization/Text.h, строка 796 · prototype

```
void FText::RegisterTextGenerator(FName TypeID,FCreateTextGeneratorDelegate FactoryFunction)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195801)

Комментарий исходника

```
Registers a factory function to be used with serialization of text generators within FText.

@param TypeID the name under which to register the factory function. Must match ITextGenerator::GetTypeID().
@param FactoryFunction the factory function to create the generator instance
```

<a id="sym-1217486"></a>

## FText::RegisterTextGenerator

Source/Runtime/Core/Public/Internationalization/Text.h, строка 806 · function

```
void FText::RegisterTextGenerator(FName TypeID)
```

AST · строки 806–809

```
808 Вызывает RegisterTextGenerator(TypeID, FCreateTextGeneratorDelegate::CreateStatic( &CreateTextGenerator<T> ))
```

<a id="sym-1217487"></a>

## FText::RegisterTextGenerator

Source/Runtime/Core/Public/Internationalization/Text.h, строка 819 · function

```
void FText::RegisterTextGenerator()
```

AST · строки 819–822

```
821 Вызывает RegisterTextGenerator<T>( T::TypeID )
```

<a id="sym-1217488"></a>

## FText::UnregisterTextGenerator

Source/Runtime/Core/Public/Internationalization/Text.h, строка 831 · prototype

```
void FText::UnregisterTextGenerator(FName TypeID)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195802)

Комментарий исходника

```
Unregisters a factory function to be used with serialization of text generators within FText.

@param TypeID the name to remove from registration

@see RegisterTextGenerator
```

<a id="sym-1217489"></a>

## FText::UnregisterTextGenerator

Source/Runtime/Core/Public/Internationalization/Text.h, строка 841 · function

```
void FText::UnregisterTextGenerator()
```

Передаёт управление UnregisterTextGenerator с аргументами  T::TypeID . Сам вызов записан как отдельная инструкция.

AST · строки 841–844

```
843 Вызывает UnregisterTextGenerator( T::TypeID )
```

<a id="sym-1217490"></a>

## FText::IsTransient

Source/Runtime/Core/Public/Internationalization/Text.h, строка 846 · prototype

```
bool FText::IsTransient() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195858)

<a id="sym-1217491"></a>

## FText::IsCultureInvariant

Source/Runtime/Core/Public/Internationalization/Text.h, строка 847 · prototype

```
bool FText::IsCultureInvariant() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195859)

<a id="sym-1217492"></a>

## FText::IsInitializedFromString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 848 · prototype

```
bool FText::IsInitializedFromString() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195860)

<a id="sym-1217493"></a>

## FText::IsFromStringTable

Source/Runtime/Core/Public/Internationalization/Text.h, строка 849 · prototype

```
bool FText::IsFromStringTable() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195861)

<a id="sym-1217494"></a>

## FText::ShouldGatherForLocalization

Source/Runtime/Core/Public/Internationalization/Text.h, строка 851 · prototype

```
bool FText::ShouldGatherForLocalization() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195862)

<a id="sym-1217495"></a>

## FText::ShouldGatherForLocalization

Source/Runtime/Core/Public/Internationalization/Text.h, строка 852 · prototype

```
bool FText::ShouldGatherForLocalization(FStringView SourceString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195863)

<a id="sym-1217496"></a>

## FText::PreloadStringTable

Source/Runtime/Core/Public/Internationalization/Text.h, строка 854 · prototype

```
void FText::PreloadStringTable(FName InTableId,const FTextKey & InKey)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195864)

<a id="sym-1217497"></a>

## FText::ChangeKey

Source/Runtime/Core/Public/Internationalization/Text.h, строка 860 · prototype

```
FText FText::ChangeKey(const FTextKey & Namespace,const FTextKey & Key,const FText & Text)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195818)

Комментарий исходника

```
Constructs a new FText with the SourceString of the specified text but with the specified namespace and key
```

<a id="sym-1217498"></a>

## FText::ChangeKey

Source/Runtime/Core/Public/Internationalization/Text.h, строка 865 · prototype

```
FText FText::ChangeKey(const FTextKey & Namespace,const FTextKey & Key,const FText & Text,const FString & DevNotes)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195819)

Комментарий исходника

```
Constructs a new FText with the SourceString of the specified text but with the specified namespace, key, and developer translation context notes
```

<a id="sym-1217499"></a>

## FText::GetDevNotes

Source/Runtime/Core/Public/Internationalization/Text.h, строка 867 · prototype

```
const FString & FText::GetDevNotes() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195820)

<a id="sym-1217500"></a>

## FText::FText

Source/Runtime/Core/Public/Internationalization/Text.h, строка 876 · function

```
FText::FText(FIntrusiveUnsetOptionalState)
```

AST · строки 876–880

```
877 Инициализирует — : TextData(nullptr) , Flags(0)
879 Пустое тело функции.
```

<a id="sym-1217501"></a>

## FText::operator ==

Source/Runtime/Core/Public/Internationalization/Text.h, строка 881 · function

```
bool FText::operator ==(FIntrusiveUnsetOptionalState) const
```

Результат определяет оператор == для левого операнда TextData и правого операнда nullptr.

AST · строки 881–884

```
883 Возвращает TextData == nullptr
```

<a id="sym-1217502"></a>

## FText::FText

Source/Runtime/Core/Public/Internationalization/Text.h, строка 893 · function

```
FText::FText(TRefCountPtr<HistoryType> && InTextData)
```

AST · строки 893–897

```
894 Инициализирует — : TextData(MoveTemp(InTextData)) , Flags(0)
896 Пустое тело функции.
```

<a id="sym-1217503"></a>

## FText::FText

Source/Runtime/Core/Public/Internationalization/Text.h, строка 899 · prototype

```
FText::FText(FString && InSourceString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195774)

<a id="sym-1217504"></a>

## FText::FText

Source/Runtime/Core/Public/Internationalization/Text.h, строка 901 · prototype

```
FText::FText(FName InTableId,const FTextKey & InKey,const EStringTableLoadingPolicy InLoadingPolicy)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195775)

<a id="sym-1217505"></a>

## FText::FText

Source/Runtime/Core/Public/Internationalization/Text.h, строка 903 · prototype

```
FText::FText(FString && InSourceString,const FTextKey & InNamespace,const FTextKey & InKey,uint32 InFlags=0)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195776)

<a id="sym-1217506"></a>

## FText::FText

Source/Runtime/Core/Public/Internationalization/Text.h, строка 906 · prototype

```
FText::FText(FString && InSourceString,const FTextKey & InNamespace,const FTextKey & InKey,FString InDevNotes,uint32 InFlags=0)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195777)

<a id="sym-1217507"></a>

## FText::SerializeText

Source/Runtime/Core/Public/Internationalization/Text.h, строка 909 · prototype

```
void FText::SerializeText(FArchive & Ar,FText & Value)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195816)

<a id="sym-1217508"></a>

## FText::SerializeText

Source/Runtime/Core/Public/Internationalization/Text.h, строка 910 · prototype

```
void FText::SerializeText(FStructuredArchive::FSlot Slot,FText & Value)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195817)

<a id="sym-1217509"></a>

## FText::GetHistoricFormatData

Source/Runtime/Core/Public/Internationalization/Text.h, строка 913 · prototype

```
void FText::GetHistoricFormatData(TArray<FHistoricTextFormatData> & OutHistoricFormatData) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195865)

Комментарий исходника

```
Get any historic text format data from the history used by this FText
```

<a id="sym-1217510"></a>

## FText::GetHistoricNumericData

Source/Runtime/Core/Public/Internationalization/Text.h, строка 916 · prototype

```
bool FText::GetHistoricNumericData(FHistoricTextNumericData & OutHistoricNumericData) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195866)

Комментарий исходника

```
Get any historic numeric format data from the history used by this FText
```

<a id="sym-1217511"></a>

## FText::Rebuild

Source/Runtime/Core/Public/Internationalization/Text.h, строка 919 · prototype

```
void FText::Rebuild() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195857)

Комментарий исходника

```
Rebuilds the FText under the current culture if needed
```

<a id="sym-1217512"></a>

## FText::FormatNamedImpl

Source/Runtime/Core/Public/Internationalization/Text.h, строка 921 · prototype

```
FText FText::FormatNamedImpl(FTextFormat && Fmt,FFormatNamedArguments && InArguments)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195794)

<a id="sym-1217513"></a>

## FText::FormatOrderedImpl

Source/Runtime/Core/Public/Internationalization/Text.h, строка 922 · prototype

```
FText FText::FormatOrderedImpl(FTextFormat && Fmt,FFormatOrderedArguments && InArguments)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195795)

<a id="sym-1217514"></a>

## FText::AsNumberTemplate

Source/Runtime/Core/Public/Internationalization/Text.h, строка 926 · prototype

```
FText FText::AsNumberTemplate(T1 Val,const FNumberFormattingOptions * const Options,const FCulturePtr & TargetCulture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217515"></a>

## FText::AsCurrencyTemplate

Source/Runtime/Core/Public/Internationalization/Text.h, строка 928 · prototype

```
FText FText::AsCurrencyTemplate(T1 Val,const FString & CurrencyCode,const FNumberFormattingOptions * const Options,const FCulturePtr & TargetCulture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217516"></a>

## FText::AsPercentTemplate

Source/Runtime/Core/Public/Internationalization/Text.h, строка 930 · prototype

```
FText FText::AsPercentTemplate(T1 Val,const FNumberFormattingOptions * const Options,const FCulturePtr & TargetCulture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217517"></a>

## FText::CreateTextGenerator

Source/Runtime/Core/Public/Internationalization/Text.h, строка 934 · prototype

```
TSharedRef<ITextGenerator> FText::CreateTextGenerator(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1218.md#sym-1217543)

<a id="sym-1217518"></a>

## FText::GetTextData

Source/Runtime/Core/Public/Internationalization/Text.h, строка 937 · prototype

```
const ITextData & FText::GetTextData() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195780)

Комментарий исходника

```
This accessor for TextData guards against the case where TextData might be null and returns the ITextData from EmptyText instead.
```

<a id="sym-1217519"></a>

## FFormatArgumentValue::FFormatArgumentValue

Source/Runtime/Core/Public/Internationalization/Text.h, строка 970 · function

```
FFormatArgumentValue::FFormatArgumentValue()
```

AST · строки 970–974

```
971 Инициализирует — : Type(EFormatArgumentType::Text) , TextValue(FText::GetEmpty())
973 Пустое тело функции.
```

<a id="sym-1217520"></a>

## FFormatArgumentValue::FFormatArgumentValue

Source/Runtime/Core/Public/Internationalization/Text.h, строка 976 · prototype

```
FFormatArgumentValue::FFormatArgumentValue(const class FCbValue & Value)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195870)

<a id="sym-1217521"></a>

## FFormatArgumentValue::FFormatArgumentValue

Source/Runtime/Core/Public/Internationalization/Text.h, строка 978 · function

```
FFormatArgumentValue::FFormatArgumentValue(const int32 Value)
```

AST · строки 978–982

```
979 Инициализирует — : Type(EFormatArgumentType::Int)
981 Записывает в IntValue значение Value
```

<a id="sym-1217522"></a>

## FFormatArgumentValue::FFormatArgumentValue

Source/Runtime/Core/Public/Internationalization/Text.h, строка 984 · function

```
FFormatArgumentValue::FFormatArgumentValue(const uint32 Value)
```

AST · строки 984–988

```
985 Инициализирует — : Type(EFormatArgumentType::UInt)
987 Записывает в UIntValue значение Value
```

<a id="sym-1217523"></a>

## FFormatArgumentValue::FFormatArgumentValue

Source/Runtime/Core/Public/Internationalization/Text.h, строка 990 · function

```
FFormatArgumentValue::FFormatArgumentValue(const int64 Value)
```

AST · строки 990–994

```
991 Инициализирует — : Type(EFormatArgumentType::Int)
993 Записывает в IntValue значение Value
```

<a id="sym-1217524"></a>

## FFormatArgumentValue::FFormatArgumentValue

Source/Runtime/Core/Public/Internationalization/Text.h, строка 996 · function

```
FFormatArgumentValue::FFormatArgumentValue(const uint64 Value)
```

AST · строки 996–1000

```
997 Инициализирует — : Type(EFormatArgumentType::UInt)
999 Записывает в UIntValue значение Value
```

<a id="sym-1217525"></a>

## FFormatArgumentValue::FFormatArgumentValue

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1002 · function

```
FFormatArgumentValue::FFormatArgumentValue(const float Value)
```

AST · строки 1002–1006

```
1003 Инициализирует — : Type(EFormatArgumentType::Float)
1005 Записывает в FloatValue значение Value
```

<a id="sym-1217526"></a>

## FFormatArgumentValue::FFormatArgumentValue

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1008 · function

```
FFormatArgumentValue::FFormatArgumentValue(const double Value)
```

AST · строки 1008–1012

```
1009 Инициализирует — : Type(EFormatArgumentType::Double)
1011 Записывает в DoubleValue значение Value
```

<a id="sym-1217527"></a>

## FFormatArgumentValue::FFormatArgumentValue

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1014 · function

```
FFormatArgumentValue::FFormatArgumentValue(const FText & Value)
```

AST · строки 1014–1018

```
1015 Инициализирует — : Type(EFormatArgumentType::Text) , TextValue(Value)
1017 Пустое тело функции.
```

<a id="sym-1217528"></a>

## FFormatArgumentValue::FFormatArgumentValue

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1020 · function

```
FFormatArgumentValue::FFormatArgumentValue(FText && Value)
```

AST · строки 1020–1024

```
1021 Инициализирует — : Type(EFormatArgumentType::Text) , TextValue(MoveTemp(Value))
1023 Пустое тело функции.
```

<a id="sym-1217529"></a>

## FFormatArgumentValue::FFormatArgumentValue

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1026 · function

```
FFormatArgumentValue::FFormatArgumentValue(ETextGender Value)
```

AST · строки 1026–1030

```
1027 Инициализирует — : Type(EFormatArgumentType::Gender)
1029 Записывает в UIntValue значение (uint64)Value
```

<a id="sym-1217530"></a>

## FFormatArgumentValue::IdenticalTo

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1034 · prototype

```
bool FFormatArgumentValue::IdenticalTo(const FFormatArgumentValue & Other,const ETextIdenticalModeFlags CompareModeFlags) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195869)

<a id="sym-1217531"></a>

## FFormatArgumentValue::ToFormattedString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1036 · prototype

```
FString FFormatArgumentValue::ToFormattedString(const bool bInRebuildText,const bool bInRebuildAsSource) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195871)

<a id="sym-1217532"></a>

## FFormatArgumentValue::ToFormattedString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1037 · prototype

```
void FFormatArgumentValue::ToFormattedString(const bool bInRebuildText,const bool bInRebuildAsSource,FString & OutResult) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195872)

<a id="sym-1217533"></a>

## FFormatArgumentValue::ToExportedString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1039 · prototype

```
FString FFormatArgumentValue::ToExportedString(const bool bStripPackageNamespace=false) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195873)

<a id="sym-1217534"></a>

## FFormatArgumentValue::ToExportedString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1040 · prototype

```
void FFormatArgumentValue::ToExportedString(FString & OutResult,const bool bStripPackageNamespace=false) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195874)

<a id="sym-1217535"></a>

## FFormatArgumentValue::FromExportedString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1041 · prototype

```
const TCHAR * FFormatArgumentValue::FromExportedString(const TCHAR * InBuffer)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195875)

<a id="sym-1217536"></a>

## FFormatArgumentValue::GetType

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1043 · function

```
UE_FORCEINLINE_HINT EFormatArgumentType::Type FFormatArgumentValue::GetType() const
```

Границы Ctags · строки 1043–1046

```
1045 Возвращает Type
```

<a id="sym-1217537"></a>

## FFormatArgumentValue::GetIntValue

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1048 · function

```
int64 FFormatArgumentValue::GetIntValue() const
```

AST · строки 1048–1052

```
1050 Вызывает check(Type == EFormatArgumentType::Int)
1051 Возвращает IntValue
```

<a id="sym-1217538"></a>

## FFormatArgumentValue::GetUIntValue

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1054 · function

```
uint64 FFormatArgumentValue::GetUIntValue() const
```

AST · строки 1054–1058

```
1056 Вызывает check(Type == EFormatArgumentType::UInt)
1057 Возвращает UIntValue
```

<a id="sym-1217539"></a>

## FFormatArgumentValue::GetFloatValue

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1060 · function

```
float FFormatArgumentValue::GetFloatValue() const
```

AST · строки 1060–1064

```
1062 Вызывает check(Type == EFormatArgumentType::Float)
1063 Возвращает FloatValue
```

<a id="sym-1217540"></a>

## FFormatArgumentValue::GetDoubleValue

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1066 · function

```
double FFormatArgumentValue::GetDoubleValue() const
```

AST · строки 1066–1070

```
1068 Вызывает check(Type == EFormatArgumentType::Double)
1069 Возвращает DoubleValue
```

<a id="sym-1217541"></a>

## FFormatArgumentValue::GetTextValue

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1072 · function

```
const FText & FFormatArgumentValue::GetTextValue() const
```

Границы Ctags · строки 1072–1076

```
1074 Вызывает check(Type == EFormatArgumentType::Text)
1075 Возвращает TextValue.GetValue()
```

<a id="sym-1217542"></a>

## FFormatArgumentValue::GetGenderValue

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1078 · function

```
ETextGender FFormatArgumentValue::GetGenderValue() const
```

AST · строки 1078–1082

```
1080 Вызывает check(Type == EFormatArgumentType::Gender)
1081 Возвращает (ETextGender)UIntValue
```

<a id="sym-1217543"></a>

## FText::CreateTextGenerator

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1097 · function

```
TSharedRef<ITextGenerator> FText::CreateTextGenerator(FStructuredArchive::FRecord Record)
```

AST · строки 1097–1100

```
1099 Возвращает MakeShared<T>()
```

<a id="sym-1217544"></a>

## FFormatArgumentData::FFormatArgumentData

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1109 · function

```
FFormatArgumentData::FFormatArgumentData()
```

Передаёт управление ResetValue без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1109–1112

```
1111 Вызывает ResetValue()
```

<a id="sym-1217545"></a>

## FFormatArgumentData::ResetValue

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1114 · prototype

```
void FFormatArgumentData::ResetValue()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195876)

<a id="sym-1217546"></a>

## FFormatArgumentData::ToArgumentValue

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1116 · prototype

```
FFormatArgumentValue FFormatArgumentData::ToArgumentValue() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195877)

<a id="sym-1217547"></a>

## TextFormatUtil::FormatNamed

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1136 · function

```
void TextFormatUtil::FormatNamed(OUT FFormatNamedArguments & Result,TName && Name,TValue && Value)
```

AST · строки 1136–1139

```
1138 Вызывает Result.Emplace( Forward< TName >( Name ), Forward< TValue >( Value ) )
```

<a id="sym-1217548"></a>

## TextFormatUtil::FormatNamed

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1142 · function

```
void TextFormatUtil::FormatNamed(OUT FFormatNamedArguments & Result,TName && Name,TValue && Value,TArguments &&...Args)
```

AST · строки 1142–1146

```
1144 Вызывает FormatNamed( Result, Forward< TName >( Name ), Forward< TValue >( Value ) )
1145 Вызывает FormatNamed( Result, Forward< TArguments >( Args )... )
```

<a id="sym-1217549"></a>

## TextFormatUtil::FormatOrdered

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1149 · function

```
void TextFormatUtil::FormatOrdered(OUT FFormatOrderedArguments & Result,TValue && Value)
```

AST · строки 1149–1152

```
1151 Вызывает Result.Emplace( Forward< TValue >( Value ) )
```

<a id="sym-1217550"></a>

## TextFormatUtil::FormatOrdered

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1155 · function

```
void TextFormatUtil::FormatOrdered(OUT FFormatOrderedArguments & Result,TValue && Value,TArguments &&...Args)
```

AST · строки 1155–1159

```
1157 Вызывает FormatOrdered( Result, Forward< TValue >( Value ) )
1158 Вызывает FormatOrdered( Result, Forward< TArguments >( Args )... )
```

<a id="sym-1217551"></a>

## FText::FormatNamed

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1164 · function

```
FText FText::FormatNamed(FTextFormat Fmt,TArguments &&...Args)
```

AST · строки 1164–1172

```
1166 Операция — static_assert( sizeof...( TArguments ) % 2 == 0, "FormatNamed requires an even number of Name <-> Value pairs" );
1168 Объявляет — FFormatNamedArguments FormatArguments;
1169 Вызывает FormatArguments.Reserve( sizeof...( TArguments ) / 2 )
1170 Вызывает TextFormatUtil::FormatNamed( FormatArguments, Forward< TArguments >( Args )... )
1171 Возвращает FormatNamedImpl( MoveTemp( Fmt ), MoveTemp( FormatArguments ) )
```

<a id="sym-1217552"></a>

## FText::FormatOrdered

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1175 · function

```
FText FText::FormatOrdered(FTextFormat Fmt,TArguments &&...Args)
```

AST · строки 1175–1181

```
1177 Объявляет — FFormatOrderedArguments FormatArguments;
1178 Вызывает FormatArguments.Reserve( sizeof...( TArguments ) )
1179 Вызывает TextFormatUtil::FormatOrdered( FormatArguments, Forward< TArguments >( Args )... )
1180 Возвращает FormatOrderedImpl( MoveTemp( Fmt ), MoveTemp( FormatArguments ) )
```

<a id="sym-1217553"></a>

## FHistoricTextFormatData::FHistoricTextFormatData

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1187 · function

```
FHistoricTextFormatData::FHistoricTextFormatData()
```

AST · строки 1187–1189

```
1188 Пустое тело функции.
```

<a id="sym-1217554"></a>

## FHistoricTextFormatData::FHistoricTextFormatData

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1191 · function

```
FHistoricTextFormatData::FHistoricTextFormatData(FText InFormattedText,FTextFormat && InSourceFmt,FFormatNamedArguments && InArguments)
```

AST · строки 1191–1196

```
1192 Инициализирует — : FormattedText(MoveTemp(InFormattedText)) , SourceFmt(MoveTemp(InSourceFmt)) , Arguments(MoveTemp(InArguments))
1195 Пустое тело функции.
```

<a id="sym-1217555"></a>

## FHistoricTextNumericData::FHistoricTextNumericData

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1218 · function

```
FHistoricTextNumericData::FHistoricTextNumericData()
```

AST · строки 1218–1221

```
1219 Инициализирует — : FormatType(EType::AsNumber)
1220 Пустое тело функции.
```

<a id="sym-1217556"></a>

## FHistoricTextNumericData::FHistoricTextNumericData

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1223 · function

```
FHistoricTextNumericData::FHistoricTextNumericData(const EType InFormatType,const FFormatArgumentValue & InSourceValue,const TOptional<FNumberFormattingOptions> & InFormatOptions)
```

AST · строки 1223–1228

```
1224 Инициализирует — : FormatType(InFormatType) , SourceValue(InSourceValue) , FormatOptions(InFormatOptions)
1227 Пустое тело функции.
```

<a id="sym-1217557"></a>

## FTextSnapshot::FTextSnapshot

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1244 · prototype

```
FTextSnapshot::FTextSnapshot()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195879)

<a id="sym-1217558"></a>

## FTextSnapshot::FTextSnapshot

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1246 · prototype

```
FTextSnapshot::FTextSnapshot(const FText & InText)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195880)

<a id="sym-1217559"></a>

## FTextSnapshot::IdenticalTo

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1249 · prototype

```
bool FTextSnapshot::IdenticalTo(const FText & InText) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195881)

Комментарий исходника

```
Check to see whether the given text is identical to the text this snapshot was made from
```

<a id="sym-1217560"></a>

## FTextSnapshot::IsDisplayStringEqualTo

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1252 · prototype

```
bool FTextSnapshot::IsDisplayStringEqualTo(const FText & InText) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195882)

Комментарий исходника

```
Check to see whether the display string of the given text is identical to the display string this snapshot was made from
```

<a id="sym-1217561"></a>

## FTextSnapshot::GetGlobalHistoryRevisionForText

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1257 · prototype

```
uint16 FTextSnapshot::GetGlobalHistoryRevisionForText(const FText & InText)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195883)

Комментарий исходника

```
Get adjusted global history revision used for comparison
```

<a id="sym-1217562"></a>

## FTextSnapshot::GetLocalHistoryRevisionForText

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1260 · prototype

```
uint16 FTextSnapshot::GetLocalHistoryRevisionForText(const FText & InText)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195884)

Комментарий исходника

```
Get adjusted local history revision used for comparison
```

<a id="sym-1217563"></a>

## FTextInspector::FTextInspector

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1281 · function

```
FTextInspector::FTextInspector()
```

AST · строки 1281–1281

```
1281 Пустое тело функции.
```

<a id="sym-1217564"></a>

## FTextInspector::~FTextInspector

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1282 · prototype

```
FTextInspector::~FTextInspector()
```

Явное объявление · строки 1282–1282

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1217565"></a>

## FTextInspector::ShouldGatherForLocalization

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1285 · prototype

```
bool FTextInspector::ShouldGatherForLocalization(const FText & Text)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195748)

<a id="sym-1217566"></a>

## FTextInspector::GetNamespace

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1286 · prototype

```
TOptional<FString> FTextInspector::GetNamespace(const FText & Text)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195749)

<a id="sym-1217567"></a>

## FTextInspector::GetKey

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1287 · prototype

```
TOptional<FString> FTextInspector::GetKey(const FText & Text)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195750)

<a id="sym-1217568"></a>

## FTextInspector::GetTextId

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1288 · prototype

```
FTextId FTextInspector::GetTextId(const FText & Text)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195751)

<a id="sym-1217569"></a>

## FTextInspector::GetSourceString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1289 · prototype

```
const FString * FTextInspector::GetSourceString(const FText & Text)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195752)

<a id="sym-1217570"></a>

## FTextInspector::GetDisplayString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1290 · prototype

```
const FString & FTextInspector::GetDisplayString(const FText & Text)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195753)

<a id="sym-1217571"></a>

## FTextInspector::GetTableIdAndKey

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1291 · prototype

```
bool FTextInspector::GetTableIdAndKey(const FText & Text,FName & OutTableId,FString & OutKey)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195754)

<a id="sym-1217572"></a>

## FTextInspector::GetTableIdAndKey

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1292 · prototype

```
bool FTextInspector::GetTableIdAndKey(const FText & Text,FName & OutTableId,FTextKey & OutKey)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195755)

<a id="sym-1217573"></a>

## FTextInspector::GetFlags

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1293 · prototype

```
uint32 FTextInspector::GetFlags(const FText & Text)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195756)

<a id="sym-1217574"></a>

## FTextInspector::GetHistoricFormatData

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1294 · prototype

```
void FTextInspector::GetHistoricFormatData(const FText & Text,TArray<FHistoricTextFormatData> & OutHistoricFormatData)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195757)

<a id="sym-1217575"></a>

## FTextInspector::GetHistoricNumericData

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1295 · prototype

```
bool FTextInspector::GetHistoricNumericData(const FText & Text,FHistoricTextNumericData & OutHistoricNumericData)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195758)

<a id="sym-1217576"></a>

## FTextInspector::GetSharedDataId

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1296 · prototype

```
const void * FTextInspector::GetSharedDataId(const FText & Text)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195759)

<a id="sym-1217577"></a>

## FTextStringHelper::CreateFromBuffer

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1313 · prototype

```
FText FTextStringHelper::CreateFromBuffer(const TCHAR * Buffer,const TCHAR * TextNamespace=nullptr,const TCHAR * PackageNamespace=nullptr,const bool bRequiresQuotes=false)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195886)

Комментарий исходника

```
Create an FText instance from the given stream of text.
@note This uses ReadFromBuffer internally, but will fallback to FText::FromString if ReadFromBuffer fails to parse the buffer.

@param Buffer			The buffer of text to read from (null terminated).
@param TextNamespace		An optional namespace to use when parsing texts that use LOCTEXT (default is an empty namespace).
@param PackageNamespace	The package namespace of the containing object (if loading for a property - see TextNamespaceUtil::GetPackageNamespace).
@param bRequiresQuotes	True if the read text literal must be surrounded by quotes (eg, when loading from a delimited list).

@return The parsed FText instance.
```

<a id="sym-1217578"></a>

## FTextStringHelper::ReadFromBuffer

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1326 · prototype

```
const TCHAR * FTextStringHelper::ReadFromBuffer(const TCHAR * Buffer,FText & OutValue,const TCHAR * TextNamespace=nullptr,const TCHAR * PackageNamespace=nullptr,const bool bRequiresQuotes=false)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195889)

Комментарий исходника

```
Attempt to extract an FText instance from the given stream of text.

@param Buffer			The buffer of text to read from (null terminated).
@param OutValue			The text value to fill with the read text.
@param TextNamespace		An optional namespace to use when parsing texts that use LOCTEXT (default is an empty namespace).
@param PackageNamespace	The package namespace of the containing object (if loading for a property - see TextNamespaceUtil::GetPackageNamespace).
@param bRequiresQuotes	True if the read text literal must be surrounded by quotes (eg, when loading from a delimited list).

@return The updated buffer after we parsed this text, or nullptr on failure
```

<a id="sym-1217579"></a>

## FTextStringHelper::WriteToBuffer

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1336 · prototype

```
void FTextStringHelper::WriteToBuffer(FString & Buffer,const FText & Value,const bool bRequiresQuotes=false,const bool bStripPackageNamespace=false)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195890)

Комментарий исходника

```
Write the given FText instance to a stream of text

@param Buffer				 The buffer of text to write to.
@param Value					 The text value to write into the buffer.
@param bRequiresQuotes		 True if the written text literal must be surrounded by quotes (eg, when saving as a delimited list)
@param bStripPackageNamespace True to strip the package namespace from the written NSLOCTEXT value (eg, when saving cooked data)
```

<a id="sym-1217580"></a>

## FTextStringHelper::IsComplexText

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1343 · prototype

```
bool FTextStringHelper::IsComplexText(const TCHAR * Buffer)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195891)

Комментарий исходника

```
Test to see whether a given buffer contains complex text.

@return True if it does, false otherwise
```

<a id="sym-1217581"></a>

## FTextStringHelper::ReadFromBuffer_ComplexText

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1346 · prototype

```
const TCHAR * FTextStringHelper::ReadFromBuffer_ComplexText(const TCHAR * Buffer,FText & OutValue,const TCHAR * TextNamespace,const TCHAR * PackageNamespace)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195887)

<a id="sym-1217582"></a>

## FTextBuilder::Indent

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1355 · prototype

```
void FTextBuilder::Indent()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195892)

Комментарий исходника

```
Increase the running indentation of the builder.
```

<a id="sym-1217583"></a>

## FTextBuilder::Unindent

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1360 · prototype

```
void FTextBuilder::Unindent()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195893)

Комментарий исходника

```
Decrease the running indentation of the builder.
```

<a id="sym-1217584"></a>

## FTextBuilder::AppendLine

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1365 · prototype

```
void FTextBuilder::AppendLine()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195894)

Комментарий исходника

```
Append an empty line to the builder, indented by the running indentation of the builder.
```

<a id="sym-1217585"></a>

## FTextBuilder::AppendLine

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1370 · prototype

```
void FTextBuilder::AppendLine(const FText & Text)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195895)

Комментарий исходника

```
Append the given text line to the builder, indented by the running indentation of the builder.
```

<a id="sym-1217586"></a>

## FTextBuilder::AppendLine

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1375 · prototype

```
void FTextBuilder::AppendLine(const FString & String)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195896)

Комментарий исходника

```
Append the given string line to the builder, indented by the running indentation of the builder.
```

<a id="sym-1217587"></a>

## FTextBuilder::AppendLine

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1380 · prototype

```
void FTextBuilder::AppendLine(const FName & Name)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195897)

Комментарий исходника

```
Append the given name line to the builder, indented by the running indentation of the builder.
```

<a id="sym-1217588"></a>

## FTextBuilder::AppendLineFormat

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1385 · prototype

```
void FTextBuilder::AppendLineFormat(const FTextFormat & Pattern,const FFormatNamedArguments & Arguments)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195898)

Комментарий исходника

```
Append the given formatted text line to the builder, indented by the running indentation of the builder.
```

<a id="sym-1217589"></a>

## FTextBuilder::AppendLineFormat

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1390 · prototype

```
void FTextBuilder::AppendLineFormat(const FTextFormat & Pattern,const FFormatOrderedArguments & Arguments)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195899)

Комментарий исходника

```
Append the given formatted text line to the builder, indented by the running indentation of the builder.
```

<a id="sym-1217590"></a>

## FTextBuilder::AppendLineFormat

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1396 · function

```
void FTextBuilder::AppendLineFormat(FTextFormat Pattern,ArgTypes...Args)
```

AST · строки 1396–1402

```
1398 Операция — static_assert((TIsConstructible<FFormatArgumentValue, ArgTypes>::Value && ...), "Invalid argument type passed to FTextBuilder::AppendLineFormat");
1399 Операция — static_assert(sizeof...(Args) > 0, "FTextBuilder::AppendLineFormat expects at least one non-format argument");
1401 Вызывает BuildAndAppendLine(FText::Format(MoveTemp(Pattern), FFormatOrderedArguments{ MoveTemp(Args)... }))
```

<a id="sym-1217591"></a>

## FTextBuilder::Clear

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1407 · prototype

```
void FTextBuilder::Clear()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195900)

Комментарий исходника

```
Clear the builder and reset it to its default state.
```

<a id="sym-1217592"></a>

## FTextBuilder::IsEmpty

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1412 · prototype

```
bool FTextBuilder::IsEmpty() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195901)

Комментарий исходника

```
Check to see if the builder has any data.
```

<a id="sym-1217593"></a>

## FTextBuilder::GetNumLines

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1417 · prototype

```
int32 FTextBuilder::GetNumLines() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195902)

Комментарий исходника

```
Returns the number of lines.
```

<a id="sym-1217594"></a>

## FTextBuilder::ToText

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1422 · prototype

```
FText FTextBuilder::ToText() const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195903)

Комментарий исходника

```
Build the current set of input into a FText.
```

<a id="sym-1217595"></a>

## FTextBuilder::BuildAndAppendLine

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1425 · prototype

```
void FTextBuilder::BuildAndAppendLine(FString && Data)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195904)

<a id="sym-1217596"></a>

## FTextBuilder::BuildAndAppendLine

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1426 · prototype

```
void FTextBuilder::BuildAndAppendLine(FText && Data)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195905)

<a id="sym-1217597"></a>

## FUnicodeChar::CodepointToString

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1436 · prototype

```
bool FUnicodeChar::CodepointToString(const uint32 InCodepoint,FString & OutString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195909)

<a id="sym-1217598"></a>

## TextBiDi::ITextBiDi::~ITextBiDi

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1468 · prototype

```
TextBiDi::ITextBiDi::~ITextBiDi()
```

Явное объявление · строки 1468–1468

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1217599"></a>

## TextBiDi::ITextBiDi::ComputeTextDirection

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1471 · prototype

```
ETextDirection TextBiDi::ITextBiDi::ComputeTextDirection(const FText & InText)
```

Явное объявление · строки 1471–1471

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217600"></a>

## TextBiDi::ITextBiDi::ComputeTextDirection

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1472 · prototype

```
ETextDirection TextBiDi::ITextBiDi::ComputeTextDirection(const FString & InString)
```

Явное объявление · строки 1472–1472

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217601"></a>

## TextBiDi::ITextBiDi::ComputeTextDirection

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1473 · prototype

```
ETextDirection TextBiDi::ITextBiDi::ComputeTextDirection(const TCHAR * InString,const int32 InStringStartIndex,const int32 InStringLen)
```

Явное объявление · строки 1473–1473

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217602"></a>

## TextBiDi::ITextBiDi::ComputeTextDirection

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1476 · prototype

```
ETextDirection TextBiDi::ITextBiDi::ComputeTextDirection(const FText & InText,const ETextDirection InBaseDirection,TArray<FTextDirectionInfo> & OutTextDirectionInfo)
```

Явное объявление · строки 1476–1476

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217603"></a>

## TextBiDi::ITextBiDi::ComputeTextDirection

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1477 · prototype

```
ETextDirection TextBiDi::ITextBiDi::ComputeTextDirection(const FString & InString,const ETextDirection InBaseDirection,TArray<FTextDirectionInfo> & OutTextDirectionInfo)
```

Явное объявление · строки 1477–1477

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217604"></a>

## TextBiDi::ITextBiDi::ComputeTextDirection

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1478 · prototype

```
ETextDirection TextBiDi::ITextBiDi::ComputeTextDirection(const TCHAR * InString,const int32 InStringStartIndex,const int32 InStringLen,const ETextDirection InBaseDirection,TArray<FTextDirectionInfo> & OutTextDirectionInfo)
```

Явное объявление · строки 1478–1478

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217605"></a>

## TextBiDi::ITextBiDi::ComputeBaseDirection

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1481 · prototype

```
ETextDirection TextBiDi::ITextBiDi::ComputeBaseDirection(const FText & InText)
```

Явное объявление · строки 1481–1481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217606"></a>

## TextBiDi::ITextBiDi::ComputeBaseDirection

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1482 · prototype

```
ETextDirection TextBiDi::ITextBiDi::ComputeBaseDirection(const FString & InString)
```

Явное объявление · строки 1482–1482

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217607"></a>

## TextBiDi::ITextBiDi::ComputeBaseDirection

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1483 · prototype

```
ETextDirection TextBiDi::ITextBiDi::ComputeBaseDirection(const TCHAR * InString,const int32 InStringStartIndex,const int32 InStringLen)
```

Явное объявление · строки 1483–1483

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217608"></a>

## TextBiDi::CreateTextBiDi

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1490 · prototype

```
TUniquePtr<ITextBiDi> TextBiDi::CreateTextBiDi()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195173) · [вариант 2](symbols-1196.md#sym-1195585)

Комментарий исходника

```
Create a re-usable BiDi object.
This may yield better performance than the utility functions if you're performing a lot of BiDi requests, as this object can re-use allocated data between requests.
```

<a id="sym-1217609"></a>

## TextBiDi::ComputeTextDirection

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1497 · prototype

```
ETextDirection TextBiDi::ComputeTextDirection(const FText & InText)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195174) · [вариант 2](symbols-1196.md#sym-1195586)

Комментарий исходника

```
Utility function which will compute the reading direction of the given text.
@note You may want to use the version that returns you the advanced layout data in the Mixed case.
@return LeftToRight if all of the text is LTR, RightToLeft if all of the text is RTL, or Mixed if the text contains both LTR and RTL text.
```

<a id="sym-1217610"></a>

## TextBiDi::ComputeTextDirection

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1498 · prototype

```
ETextDirection TextBiDi::ComputeTextDirection(const FString & InString)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195175) · [вариант 2](symbols-1196.md#sym-1195587)

<a id="sym-1217611"></a>

## TextBiDi::ComputeTextDirection

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1499 · prototype

```
ETextDirection TextBiDi::ComputeTextDirection(const TCHAR * InString,const int32 InStringStartIndex,const int32 InStringLen)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195176) · [вариант 2](symbols-1196.md#sym-1195588)

<a id="sym-1217612"></a>

## TextBiDi::ComputeTextDirection

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1506 · prototype

```
ETextDirection TextBiDi::ComputeTextDirection(const FText & InText,const ETextDirection InBaseDirection,TArray<FTextDirectionInfo> & OutTextDirectionInfo)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195177) · [вариант 2](symbols-1196.md#sym-1195589)

Комментарий исходника

```
Utility function which will compute the reading direction of the given text, as well as populate any advanced layout data for the text.
The base direction is the overall reading direction of the text (see ComputeBaseDirection). This will affect where some characters (such as brackets and quotes) are placed within the resultant FTextDirectionInfo data.
@return LeftToRight if all of the text is LTR, RightToLeft if all of the text is RTL, or Mixed if the text contains both LTR and RTL text.
```

<a id="sym-1217613"></a>

## TextBiDi::ComputeTextDirection

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1507 · prototype

```
ETextDirection TextBiDi::ComputeTextDirection(const FString & InString,const ETextDirection InBaseDirection,TArray<FTextDirectionInfo> & OutTextDirectionInfo)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195178) · [вариант 2](symbols-1196.md#sym-1195590)

<a id="sym-1217614"></a>

## TextBiDi::ComputeTextDirection

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1508 · prototype

```
ETextDirection TextBiDi::ComputeTextDirection(const TCHAR * InString,const int32 InStringStartIndex,const int32 InStringLen,const ETextDirection InBaseDirection,TArray<FTextDirectionInfo> & OutTextDirectionInfo)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195179) · [вариант 2](symbols-1196.md#sym-1195591)

<a id="sym-1217615"></a>

## TextBiDi::ComputeBaseDirection

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1515 · prototype

```
ETextDirection TextBiDi::ComputeBaseDirection(const FText & InText)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195180) · [вариант 2](symbols-1196.md#sym-1195592)

Комментарий исходника

```
Utility function which will compute the base direction of the given text.
This provides the text flow direction that should be used when combining bidirectional text runs together.
@return RightToLeft if the first character in the string has a bidirectional character type of R or AL, otherwise LeftToRight.
```

<a id="sym-1217616"></a>

## TextBiDi::ComputeBaseDirection

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1516 · prototype

```
ETextDirection TextBiDi::ComputeBaseDirection(const FString & InString)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195181) · [вариант 2](symbols-1196.md#sym-1195593)

<a id="sym-1217617"></a>

## TextBiDi::ComputeBaseDirection

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1517 · prototype

```
ETextDirection TextBiDi::ComputeBaseDirection(const TCHAR * InString,const int32 InStringStartIndex,const int32 InStringLen)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195182) · [вариант 2](symbols-1196.md#sym-1195594)

<a id="sym-1217618"></a>

## TextBiDi::IsControlCharacter

Source/Runtime/Core/Public/Internationalization/Text.h, строка 1522 · prototype

```
bool TextBiDi::IsControlCharacter(const TCHAR InChar)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195885)

Комментарий исходника

```
Utility function which tests to see whether the given character is a bidirectional control character.
```

<a id="sym-1217619"></a>

## FTextChar::GetCodepoint

Source/Runtime/Core/Public/Internationalization/TextChar.h, строка 20 · prototype

```
UTF32CHAR FTextChar::GetCodepoint(const TCHAR * Buffer,int32 * OutNumTCHARInCodepoint=nullptr)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195906)

Комментарий исходника

```
Return the next codepoint from the given null terminated buffer.
```

<a id="sym-1217620"></a>

## FTextChar::ConvertCodepointToString

Source/Runtime/Core/Public/Internationalization/TextChar.h, строка 25 · prototype

```
bool FTextChar::ConvertCodepointToString(const UTF32CHAR Codepoint,FString & OutString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195907)

Комментарий исходника

```
Attempt to convert the given codepoint to a string, replacing any existing content in the string.
```

<a id="sym-1217621"></a>

## FTextChar::AppendCodepointToString

Source/Runtime/Core/Public/Internationalization/TextChar.h, строка 30 · prototype

```
bool FTextChar::AppendCodepointToString(const UTF32CHAR Codepoint,FString & OutString)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195908)

Комментарий исходника

```
Attempt to convert the given codepoint to a string, appending after any existing content in the string.
```

<a id="sym-1217622"></a>

## FTextChar::IsAlpha

Source/Runtime/Core/Public/Internationalization/TextChar.h, строка 35 · prototype

```
bool FTextChar::IsAlpha(const UTF32CHAR Codepoint)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195134) · [вариант 2](symbols-1196.md#sym-1195557)

Комментарий исходника

```
Determine whether the given codepoint is a letter character.
```

<a id="sym-1217623"></a>

## FTextChar::IsGraph

Source/Runtime/Core/Public/Internationalization/TextChar.h, строка 40 · prototype

```
bool FTextChar::IsGraph(const UTF32CHAR Codepoint)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195135) · [вариант 2](symbols-1196.md#sym-1195558)

Комментарий исходника

```
Determine whether the given codepoint is a "graphic" character (printable, excluding spaces).
```

<a id="sym-1217624"></a>

## FTextChar::IsPrint

Source/Runtime/Core/Public/Internationalization/TextChar.h, строка 45 · prototype

```
bool FTextChar::IsPrint(const UTF32CHAR Codepoint)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195136) · [вариант 2](symbols-1196.md#sym-1195559)

Комментарий исходника

```
Determine whether the given codepoint is a printable character.
```

<a id="sym-1217625"></a>

## FTextChar::IsPunct

Source/Runtime/Core/Public/Internationalization/TextChar.h, строка 50 · prototype

```
bool FTextChar::IsPunct(const UTF32CHAR Codepoint)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195137) · [вариант 2](symbols-1196.md#sym-1195560)

Комментарий исходника

```
Determine whether the given codepoint is a punctuation character.
```

<a id="sym-1217626"></a>

## FTextChar::IsAlnum

Source/Runtime/Core/Public/Internationalization/TextChar.h, строка 55 · prototype

```
bool FTextChar::IsAlnum(const UTF32CHAR Codepoint)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195138) · [вариант 2](symbols-1196.md#sym-1195561)

Комментарий исходника

```
Determine whether the given codepoint is an alphanumeric character (letter or digit).
```

<a id="sym-1217627"></a>

## FTextChar::IsDigit

Source/Runtime/Core/Public/Internationalization/TextChar.h, строка 60 · prototype

```
bool FTextChar::IsDigit(const UTF32CHAR Codepoint)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195139) · [вариант 2](symbols-1196.md#sym-1195562)

Комментарий исходника

```
Determine whether the given codepoint is a digit character.
```

<a id="sym-1217628"></a>

## FTextChar::IsHexDigit

Source/Runtime/Core/Public/Internationalization/TextChar.h, строка 65 · prototype

```
bool FTextChar::IsHexDigit(const UTF32CHAR Codepoint)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195140) · [вариант 2](symbols-1196.md#sym-1195563)

Комментарий исходника

```
Determine whether the given codepoint is a hexadecimal digit character.
```

<a id="sym-1217629"></a>

## FTextChar::IsControl

Source/Runtime/Core/Public/Internationalization/TextChar.h, строка 70 · prototype

```
bool FTextChar::IsControl(const UTF32CHAR Codepoint)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195141) · [вариант 2](symbols-1196.md#sym-1195564)

Комментарий исходника

```
Determine whether the given codepoint is a control character.
```

<a id="sym-1217630"></a>

## FTextChar::IsWhitespace

Source/Runtime/Core/Public/Internationalization/TextChar.h, строка 76 · prototype

```
bool FTextChar::IsWhitespace(const UTF32CHAR Codepoint)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195142) · [вариант 2](symbols-1196.md#sym-1195565)

Комментарий исходника

```
Determine whether the given codepoint is a whitespace character.
@note It is safe to pass a UTF-16 TCHAR to this function, since whitespace is never a pair of UTF-16 characters.
```

<a id="sym-1217631"></a>

## FTextChar::IsUpper

Source/Runtime/Core/Public/Internationalization/TextChar.h, строка 81 · prototype

```
bool FTextChar::IsUpper(const UTF32CHAR Codepoint)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195143) · [вариант 2](symbols-1196.md#sym-1195566)

Комментарий исходника

```
Determine whether the given codepoint is an uppercase letter character.
```

<a id="sym-1217632"></a>

## FTextChar::IsLower

Source/Runtime/Core/Public/Internationalization/TextChar.h, строка 86 · prototype

```
bool FTextChar::IsLower(const UTF32CHAR Codepoint)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195144) · [вариант 2](symbols-1196.md#sym-1195567)

Комментарий исходника

```
Determine whether the given codepoint is an lowercase letter character.
```

<a id="sym-1217633"></a>

## FTextChar::ToLower

Source/Runtime/Core/Public/Internationalization/TextChar.h, строка 91 · prototype

```
UTF32CHAR FTextChar::ToLower(const UTF32CHAR Codepoint)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195145) · [вариант 2](symbols-1196.md#sym-1195568)

Комментарий исходника

```
Convert the given codepoint to its lowercase version.
```

<a id="sym-1217634"></a>

## FTextChar::ToUpper

Source/Runtime/Core/Public/Internationalization/TextChar.h, строка 96 · prototype

```
UTF32CHAR FTextChar::ToUpper(const UTF32CHAR Codepoint)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195146) · [вариант 2](symbols-1196.md#sym-1195569)

Комментарий исходника

```
Convert the given codepoint to its uppercase version.
```

<a id="sym-1217635"></a>

## FTextChronoFormatter::AsDate

Source/Runtime/Core/Public/Internationalization/TextChronoFormatter.h, строка 15 · prototype

```
FString FTextChronoFormatter::AsDate(const FDateTime & DateTime,const EDateTimeStyle::Type DateStyle,const FString & TimeZone,const FCulture & TargetCulture)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195551)

<a id="sym-1217636"></a>

## FTextChronoFormatter::AsDateTime

Source/Runtime/Core/Public/Internationalization/TextChronoFormatter.h, строка 16 · prototype

```
FString FTextChronoFormatter::AsDateTime(const FDateTime & DateTime,const EDateTimeStyle::Type DateStyle,const EDateTimeStyle::Type TimeStyle,const FString & TimeZone,const FCulture & TargetCulture)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195128) · [вариант 2](symbols-1196.md#sym-1195553)

<a id="sym-1217637"></a>

## FTextChronoFormatter::AsDateTime

Source/Runtime/Core/Public/Internationalization/TextChronoFormatter.h, строка 17 · prototype

```
FString FTextChronoFormatter::AsDateTime(const FDateTime & DateTime,const FString & CustomPattern,const FString & TimeZone,const FCulture & TargetCulture)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195129) · [вариант 2](symbols-1196.md#sym-1195554)

<a id="sym-1217638"></a>

## FTextChronoFormatter::AsTime

Source/Runtime/Core/Public/Internationalization/TextChronoFormatter.h, строка 18 · prototype

```
FString FTextChronoFormatter::AsTime(const FDateTime & DateTime,const EDateTimeStyle::Type TimeStyle,const FString & TimeZone,const FCulture & TargetCulture)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195127) · [вариант 2](symbols-1196.md#sym-1195552)

Употребления имени в той же области · [строка 2204](symbols-1197.md#sym-1196217) · [строка 2213](symbols-1197.md#sym-1196218)

<a id="sym-1217639"></a>

## FTextComparison::CompareTo

Source/Runtime/Core/Public/Internationalization/TextComparison.h, строка 28 · prototype

```
int32 FTextComparison::CompareTo(const FString & A,const FString & B,const ETextComparisonLevel::Type ComparisonLevel=ETextComparisonLevel::Default)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195147) · [вариант 2](symbols-1196.md#sym-1195570)

Употребления имени в той же области · [строка 200](symbols-1196.md#sym-1195148) · [строка 205](symbols-1196.md#sym-1195149) · [строка 1360](symbols-1196.md#sym-1195853)

<a id="sym-1217640"></a>

## FTextComparison::CompareToCaseIgnored

Source/Runtime/Core/Public/Internationalization/TextComparison.h, строка 29 · prototype

```
int32 FTextComparison::CompareToCaseIgnored(const FString & A,const FString & B)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195148) · [вариант 2](symbols-1196.md#sym-1195571)

Употребления имени в той же области · [строка 1365](symbols-1196.md#sym-1195854)

<a id="sym-1217641"></a>

## FTextComparison::EqualTo

Source/Runtime/Core/Public/Internationalization/TextComparison.h, строка 31 · prototype

```
bool FTextComparison::EqualTo(const FString & A,const FString & B,const ETextComparisonLevel::Type ComparisonLevel=ETextComparisonLevel::Default)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195149) · [вариант 2](symbols-1196.md#sym-1195572)

Употребления имени в той же области · [строка 210](symbols-1196.md#sym-1195150) · [строка 1370](symbols-1196.md#sym-1195855)

<a id="sym-1217642"></a>

## FTextComparison::EqualToCaseIgnored

Source/Runtime/Core/Public/Internationalization/TextComparison.h, строка 32 · prototype

```
bool FTextComparison::EqualToCaseIgnored(const FString & A,const FString & B)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195150) · [вариант 2](symbols-1196.md#sym-1195573)

Употребления имени в той же области · [строка 1375](symbols-1196.md#sym-1195856)

<a id="sym-1217643"></a>

## FTextFormatPatternDefinition::FTextFormatPatternDefinition

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 25 · prototype

```
FTextFormatPatternDefinition::FTextFormatPatternDefinition()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196052)

Комментарий исходника

```
Constructor
```

<a id="sym-1217644"></a>

## FTextFormatPatternDefinition::GetDefault

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 28 · prototype

```
FTextFormatPatternDefinitionConstRef FTextFormatPatternDefinition::GetDefault()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196057)

Комментарий исходника

```
Singleton access to the default instance
```

<a id="sym-1217645"></a>

## FTextFormatPatternDefinition::GetTextFormatDefinitions

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 31 · prototype

```
const FTokenDefinitions & FTextFormatPatternDefinition::GetTextFormatDefinitions() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196058)

Комментарий исходника

```
Get the text format definitions used when formatting text
```

<a id="sym-1217646"></a>

## FTextFormatPatternDefinition::IsValidEscapeChar

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 34 · function

```
bool FTextFormatPatternDefinition::IsValidEscapeChar(const TCHAR InChar) const
```

AST · строки 34–40

```
36 Возвращает InChar == EscapeChar || InChar == ArgStartChar || InChar == ArgEndChar || InChar == ArgModChar
```

<a id="sym-1217647"></a>

## FTextFormatPatternDefinition::IsLiteralBreakChar

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 43 · function

```
bool FTextFormatPatternDefinition::IsLiteralBreakChar(const TCHAR InChar) const
```

AST · строки 43–47

```
45 Возвращает InChar == EscapeChar || InChar == ArgStartChar
```

<a id="sym-1217648"></a>

## FTextFormatPatternDefinition::SetEscapeChar

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 51 · function

```
FTextFormatPatternDefinition & FTextFormatPatternDefinition::SetEscapeChar(const TCHAR InChar)
```

Границы Ctags · строки 51–51

```
51 Записывает в EscapeChar значение InChar
51 Возвращает *this
```

<a id="sym-1217649"></a>

## FTextFormatPatternDefinition::SetArgStartChar

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 55 · function

```
FTextFormatPatternDefinition & FTextFormatPatternDefinition::SetArgStartChar(const TCHAR InChar)
```

Границы Ctags · строки 55–55

```
55 Записывает в ArgStartChar значение InChar
55 Возвращает *this
```

<a id="sym-1217650"></a>

## FTextFormatPatternDefinition::SetArgEndChar

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 59 · function

```
FTextFormatPatternDefinition & FTextFormatPatternDefinition::SetArgEndChar(const TCHAR InChar)
```

Границы Ctags · строки 59–59

```
59 Записывает в ArgEndChar значение InChar
59 Возвращает *this
```

<a id="sym-1217651"></a>

## FTextFormatPatternDefinition::SetArgModChar

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 63 · function

```
FTextFormatPatternDefinition & FTextFormatPatternDefinition::SetArgModChar(const TCHAR InChar)
```

Границы Ctags · строки 63–63

```
63 Записывает в ArgModChar значение InChar
63 Возвращает *this
```

<a id="sym-1217652"></a>

## FTextFormatter::Get

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 80 · prototype

```
FTextFormatter & FTextFormatter::Get()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196064)

Комментарий исходника

```
Singleton access
```

<a id="sym-1217653"></a>

## FTextFormatter::RegisterTextArgumentModifier

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 82 · prototype

```
void FTextFormatter::RegisterTextArgumentModifier(const FTextFormatString & InKeyword,FCompileTextArgumentModifierFuncPtr InCompileFunc)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196065)

<a id="sym-1217654"></a>

## FTextFormatter::UnregisterTextArgumentModifier

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 83 · prototype

```
void FTextFormatter::UnregisterTextArgumentModifier(const FTextFormatString & InKeyword)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196066)

<a id="sym-1217655"></a>

## FTextFormatter::FindTextArgumentModifier

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 84 · prototype

```
FCompileTextArgumentModifierFuncPtr FTextFormatter::FindTextArgumentModifier(const FTextFormatString & InKeyword) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196067)

<a id="sym-1217656"></a>

## FTextFormatter::Format

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 87 · prototype

```
FText FTextFormatter::Format(FTextFormat && InFmt,FFormatNamedArguments && InArguments,const bool bInRebuildText,const bool bInRebuildAsSource)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196068)

Комментарий исходника

```
Low-level versions of Format. You probably want to use FText::Format(...) rather than call these directly
```

<a id="sym-1217657"></a>

## FTextFormatter::Format

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 88 · prototype

```
FText FTextFormatter::Format(FTextFormat && InFmt,FFormatOrderedArguments && InArguments,const bool bInRebuildText,const bool bInRebuildAsSource)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196069)

<a id="sym-1217658"></a>

## FTextFormatter::Format

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 89 · prototype

```
FText FTextFormatter::Format(FTextFormat && InFmt,TArray<FFormatArgumentData> && InArguments,const bool bInRebuildText,const bool bInRebuildAsSource)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196070)

<a id="sym-1217659"></a>

## FTextFormatter::FormatStr

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 92 · prototype

```
FString FTextFormatter::FormatStr(const FTextFormat & InFmt,const FFormatNamedArguments & InArguments,const bool bInRebuildText,const bool bInRebuildAsSource)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196071)

Комментарий исходника

```
Low-level version of Format that returns a string. This should typically only be used externally when rebuilding the display string for some formatted text
```

<a id="sym-1217660"></a>

## FTextFormatter::FormatStr

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 93 · prototype

```
FString FTextFormatter::FormatStr(const FTextFormat & InFmt,const FFormatOrderedArguments & InArguments,const bool bInRebuildText,const bool bInRebuildAsSource)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196073)

<a id="sym-1217661"></a>

## FTextFormatter::FormatStr

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 94 · prototype

```
FString FTextFormatter::FormatStr(const FTextFormat & InFmt,const TArray<FFormatArgumentData> & InArguments,const bool bInRebuildText,const bool bInRebuildAsSource)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196075)

<a id="sym-1217662"></a>

## FTextFormatter::Format

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 97 · prototype

```
FString FTextFormatter::Format(const FTextFormat & InFmt,const FPrivateTextFormatArguments & InFormatArgs)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196077)

Комментарий исходника

```
Incredibly low-level version of format. You should only be calling this if you're implementing a custom argument modifier type that itself needs to format using the private arguments
```

<a id="sym-1217663"></a>

## FTextFormatter::ArgumentValueToFormattedString

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 100 · prototype

```
void FTextFormatter::ArgumentValueToFormattedString(const FFormatArgumentValue & InValue,const FPrivateTextFormatArguments & InFormatArgs,FString & OutResult)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196078)

Комментарий исходника

```
Incredibly low-level version of FFormatArgumentValue::ToFormattedString. You should only be calling this if you're implementing a custom argument modifier type that itself needs to convert the argument to a string
```

<a id="sym-1217664"></a>

## FTextFormatter::EstimateArgumentValueLength

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 103 · prototype

```
int32 FTextFormatter::EstimateArgumentValueLength(const FFormatArgumentValue & ArgumentValue)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196079)

<a id="sym-1217665"></a>

## FTextFormatter::FTextFormatter

Source/Runtime/Core/Public/Internationalization/TextFormatter.h, строка 105 · prototype

```
FTextFormatter::FTextFormatter()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196059)

<a id="sym-1217666"></a>

## FTextGeneratorBase::GetTypeID

Source/Runtime/Core/Public/Internationalization/TextGeneratorBase.h, строка 18 · prototype

```
FName FTextGeneratorBase::GetTypeID() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196080)

Комментарий исходника

```
Gets the type ID of this generator. The type ID is used to reconstruct this type for serialization and must be registered with FText::RegisterTextGenerator().
```

<a id="sym-1217667"></a>

## FTextGeneratorBase::Serialize

Source/Runtime/Core/Public/Internationalization/TextGeneratorBase.h, строка 23 · prototype

```
void FTextGeneratorBase::Serialize(FStructuredArchive::FRecord Record)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196081)

Комментарий исходника

```
Serializes this generator.
```

<a id="sym-1217668"></a>

## TextKeyUtil::HashString

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 19 · prototype

```
uint32 TextKeyUtil::HashString(const FTCHARToUTF16 & InStr)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196490)

Комментарий исходника

```
Utility to produce a hash for a UTF-16 string (as used by FTextKey)
```

<a id="sym-1217669"></a>

## TextKeyUtil::HashString

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 20 · function

```
UE_FORCEINLINE_HINT uint32 TextKeyUtil::HashString(const FTCHARToUTF16 & InStr,const uint32 InBaseHash)
```

AST · строки 20–23

```
22 Возвращает HashCombine(HashString(InStr), InBaseHash)
```

<a id="sym-1217670"></a>

## TextKeyUtil::HashString

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 26 · function

```
uint32 TextKeyUtil::HashString(const TCHAR * InStr)
```

AST · строки 26–30

```
28 Объявляет — FTCHARToUTF16 UTF16String(InStr);
29 Возвращает HashString(UTF16String)
```

<a id="sym-1217671"></a>

## TextKeyUtil::HashString

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 31 · function

```
uint32 TextKeyUtil::HashString(const TCHAR * InStr,const uint32 InBaseHash)
```

AST · строки 31–35

```
33 Объявляет — FTCHARToUTF16 UTF16String(InStr);
34 Возвращает HashString(UTF16String, InBaseHash)
```

<a id="sym-1217672"></a>

## TextKeyUtil::HashString

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 38 · function

```
uint32 TextKeyUtil::HashString(const TCHAR * InStr,const int32 InStrLen)
```

AST · строки 38–42

```
40 Объявляет — FTCHARToUTF16 UTF16String(InStr, InStrLen);
41 Возвращает HashString(UTF16String)
```

<a id="sym-1217673"></a>

## TextKeyUtil::HashString

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 43 · function

```
uint32 TextKeyUtil::HashString(const TCHAR * InStr,const int32 InStrLen,const uint32 InBaseHash)
```

AST · строки 43–47

```
45 Объявляет — FTCHARToUTF16 UTF16String(InStr, InStrLen);
46 Возвращает HashString(UTF16String, InBaseHash)
```

<a id="sym-1217674"></a>

## TextKeyUtil::HashString

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 50 · function

```
UE_FORCEINLINE_HINT uint32 TextKeyUtil::HashString(const FString & InStr)
```

AST · строки 50–53

```
52 Возвращает HashString(*InStr, InStr.Len())
```

<a id="sym-1217675"></a>

## TextKeyUtil::HashString

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 54 · function

```
UE_FORCEINLINE_HINT uint32 TextKeyUtil::HashString(const FString & InStr,const uint32 InBaseHash)
```

AST · строки 54–57

```
56 Возвращает HashString(*InStr, InStr.Len(), InBaseHash)
```

<a id="sym-1217676"></a>

## TextKeyUtil::HashString

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 60 · function

```
UE_FORCEINLINE_HINT uint32 TextKeyUtil::HashString(FStringView InStr)
```

AST · строки 60–63

```
62 Возвращает HashString(InStr.GetData(), InStr.Len())
```

<a id="sym-1217677"></a>

## TextKeyUtil::HashString

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 64 · function

```
UE_FORCEINLINE_HINT uint32 TextKeyUtil::HashString(FStringView InStr,const uint32 InBaseHash)
```

AST · строки 64–67

```
66 Возвращает HashString(InStr.GetData(), InStr.Len(), InBaseHash)
```

<a id="sym-1217678"></a>

## FTextKey::FTextKey

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 77 · prototype

```
FTextKey::FTextKey()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1217679"></a>

## FTextKey::FTextKey

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 78 · prototype

```
FTextKey::FTextKey(FStringView InStr)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196491)

<a id="sym-1217680"></a>

## FTextKey::FTextKey

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 79 · prototype

```
FTextKey::FTextKey(const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196492)

<a id="sym-1217681"></a>

## FTextKey::FTextKey

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 80 · prototype

```
FTextKey::FTextKey(const FString & InStr)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196493)

<a id="sym-1217682"></a>

## FTextKey::ToString

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 83 · prototype

```
FString FTextKey::ToString() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196494)

Комментарий исходника

```
Convert this text key back to its string representation
```

<a id="sym-1217683"></a>

## FTextKey::ToString

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 84 · prototype

```
void FTextKey::ToString(FString & Out) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196495)

<a id="sym-1217684"></a>

## FTextKey::ToString

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 85 · prototype

```
void FTextKey::ToString(FStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196496)

<a id="sym-1217685"></a>

## FTextKey::AppendString

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 86 · prototype

```
void FTextKey::AppendString(FString & Out) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196497)

<a id="sym-1217686"></a>

## FTextKey::AppendString

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 87 · prototype

```
void FTextKey::AppendString(FStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196498)

<a id="sym-1217687"></a>

## operator ==

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 90 · function

```
UE_FORCEINLINE_HINT bool operator ==(const FTextKey & A,const FTextKey & B)
```

Результат определяет оператор == для левого операнда A.Index и правого операнда B.Index.

AST · строки 90–93

```
92 Возвращает A.Index == B.Index
```

<a id="sym-1217688"></a>

## operator !=

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 96 · function

```
UE_FORCEINLINE_HINT bool operator !=(const FTextKey & A,const FTextKey & B)
```

Результат определяет оператор != для левого операнда A.Index и правого операнда B.Index.

AST · строки 96–99

```
98 Возвращает A.Index != B.Index
```

<a id="sym-1217689"></a>

## FTextKey::SerializeAsString

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 105 · prototype

```
void FTextKey::SerializeAsString(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196500)

Комментарий исходника

```
Serialize this text key as if it were an FString
```

<a id="sym-1217690"></a>

## FTextKey::SerializeWithHash

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 108 · prototype

```
void FTextKey::SerializeWithHash(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196501)

Комментарий исходника

```
Serialize this text key including its hash value (this method is sensitive to hashing algorithm changes, so only use it for generated files that can be rebuilt from another source)
```

<a id="sym-1217691"></a>

## FTextKey::SerializeDiscardHash

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 111 · prototype

```
void FTextKey::SerializeDiscardHash(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196502)

Комментарий исходника

```
Serialize this text key including its hash value, discarding the hash on load (to upgrade from an older hashing algorithm)
```

<a id="sym-1217692"></a>

## FTextKey::SerializeAsString

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 114 · prototype

```
void FTextKey::SerializeAsString(FStructuredArchiveSlot Slot)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196503)

Комментарий исходника

```
Serialize this text key as if it were an FString
```

<a id="sym-1217693"></a>

## FTextKey::SerializeWithHash

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 117 · prototype

```
void FTextKey::SerializeWithHash(FStructuredArchiveSlot Slot)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196504)

Комментарий исходника

```
Serialize this text key including its hash value (this method is sensitive to hashing algorithm changes, so only use it for generated files that can be rebuilt from another source)
```

<a id="sym-1217694"></a>

## FTextKey::SerializeDiscardHash

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 120 · prototype

```
void FTextKey::SerializeDiscardHash(FStructuredArchiveSlot Slot)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196505)

Комментарий исходника

```
Serialize this text key including its hash value, discarding the hash on load (to upgrade from an older hashing algorithm)
```

<a id="sym-1217695"></a>

## FTextKey::IsEmpty

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 123 · function

```
UE_FORCEINLINE_HINT bool FTextKey::IsEmpty() const
```

Результат определяет оператор == для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 123–126

```
125 Возвращает Index == INDEX_NONE
```

<a id="sym-1217696"></a>

## FTextKey::Reset

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 129 · function

```
void FTextKey::Reset()
```

AST · строки 129–135

```
131 Записывает в Index значение INDEX_NONE
132 Ветка препроцессора — #if UE_TEXTKEY_STORE_EMBEDDED_HASH
133   Записывает в StrHash значение 0
```

<a id="sym-1217697"></a>

## FTextKey::CompactDataStructures

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 138 · prototype

```
void FTextKey::CompactDataStructures()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196506)

Комментарий исходника

```
Compact any slack within the internal table
```

<a id="sym-1217698"></a>

## FTextKey::TearDown

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 141 · prototype

```
void FTextKey::TearDown()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196507)

Комментарий исходника

```
Do not use any FTextKey or FTextId after calling this
```

<a id="sym-1217699"></a>

## FTextId::FTextId

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 161 · prototype

```
FTextId::FTextId()
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1217700"></a>

## FTextId::FTextId

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 163 · function

```
FTextId::FTextId(const FTextKey & InNamespace,const FTextKey & InKey)
```

AST · строки 163–167

```
164 Инициализирует — : Namespace(InNamespace) , Key(InKey)
166 Пустое тело функции.
```

<a id="sym-1217701"></a>

## FTextId::GetNamespace

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 170 · function

```
UE_FORCEINLINE_HINT FTextKey FTextId::GetNamespace() const
```

AST · строки 170–173

```
172 Возвращает Namespace
```

<a id="sym-1217702"></a>

## FTextId::GetKey

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 176 · function

```
UE_FORCEINLINE_HINT FTextKey FTextId::GetKey() const
```

AST · строки 176–179

```
178 Возвращает Key
```

<a id="sym-1217703"></a>

## operator ==

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 182 · function

```
UE_FORCEINLINE_HINT bool operator ==(const FTextId & A,const FTextId & B)
```

AST · строки 182–185

```
184 Возвращает A.Namespace == B.Namespace && A.Key == B.Key
```

<a id="sym-1217704"></a>

## operator !=

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 188 · function

```
UE_FORCEINLINE_HINT bool operator !=(const FTextId & A,const FTextId & B)
```

AST · строки 188–191

```
190 Возвращает A.Namespace != B.Namespace || A.Key != B.Key
```

<a id="sym-1217705"></a>

## GetTypeHash

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 194 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const FTextId & A)
```

AST · строки 194–197

```
196 Возвращает HashCombine(GetTypeHash(A.Namespace), GetTypeHash(A.Key))
```

<a id="sym-1217706"></a>

## FTextId::SerializeAsString

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 200 · function

```
void FTextId::SerializeAsString(FArchive & Ar)
```

AST · строки 200–204

```
202 Вызывает Namespace.SerializeAsString(Ar)
203 Вызывает Key.SerializeAsString(Ar)
```

<a id="sym-1217707"></a>

## FTextId::SerializeWithHash

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 207 · function

```
void FTextId::SerializeWithHash(FArchive & Ar)
```

AST · строки 207–211

```
209 Вызывает Namespace.SerializeWithHash(Ar)
210 Вызывает Key.SerializeWithHash(Ar)
```

<a id="sym-1217708"></a>

## FTextId::SerializeDiscardHash

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 214 · function

```
void FTextId::SerializeDiscardHash(FArchive & Ar)
```

AST · строки 214–218

```
216 Вызывает Namespace.SerializeDiscardHash(Ar)
217 Вызывает Key.SerializeDiscardHash(Ar)
```

<a id="sym-1217709"></a>

## FTextId::SerializeAsString

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 221 · function

```
void FTextId::SerializeAsString(FStructuredArchiveSlot Slot)
```

AST · строки 221–227

```
223 Объявляет — FStructuredArchiveRecord Record = Slot.EnterRecord();
225 Вызывает Namespace.SerializeAsString(Record.EnterField(TEXT("Namespace")))
226 Вызывает Key.SerializeAsString(Record.EnterField(TEXT("Key")))
```

<a id="sym-1217710"></a>

## FTextId::SerializeWithHash

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 230 · function

```
void FTextId::SerializeWithHash(FStructuredArchiveSlot Slot)
```

AST · строки 230–236

```
232 Объявляет — FStructuredArchiveRecord Record = Slot.EnterRecord();
234 Вызывает Namespace.SerializeWithHash(Record.EnterField(TEXT("Namespace")))
235 Вызывает Key.SerializeWithHash(Record.EnterField(TEXT("Key")))
```

<a id="sym-1217711"></a>

## FTextId::SerializeDiscardHash

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 239 · function

```
void FTextId::SerializeDiscardHash(FStructuredArchiveSlot Slot)
```

AST · строки 239–245

```
241 Объявляет — FStructuredArchiveRecord Record = Slot.EnterRecord();
243 Вызывает Namespace.SerializeDiscardHash(Record.EnterField(TEXT("Namespace")))
244 Вызывает Key.SerializeDiscardHash(Record.EnterField(TEXT("Key")))
```

<a id="sym-1217712"></a>

## FTextId::IsEmpty

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 248 · function

```
UE_FORCEINLINE_HINT bool FTextId::IsEmpty() const
```

AST · строки 248–251

```
250 Возвращает Namespace.IsEmpty() && Key.IsEmpty()
```

<a id="sym-1217713"></a>

## FTextId::Reset

Source/Runtime/Core/Public/Internationalization/TextKey.h, строка 254 · function

```
void FTextId::Reset()
```

AST · строки 254–258

```
256 Вызывает Namespace.Reset()
257 Вызывает Key.Reset()
```

<a id="sym-1217714"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 38 · prototype

```
ENUM_CLASS_FLAGS(ETextLocalizationManagerInitializedFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1217715"></a>

## FTextLocalizationManager::FDisplayStringEntry::FDisplayStringEntry

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 60 · function

```
FTextLocalizationManager::FDisplayStringEntry::FDisplayStringEntry(const FTextKey & InLocResID,const int32 InLocalizationTargetPathId,const uint32 InSourceStringHash,const FTextConstDisplayStringRef & InDisplayString)
```

AST · строки 60–68

```
61 Инициализирует — : DisplayString(InDisplayString) #if WITH_EDITORONLY_DATA , LocResID(InLocResID) #endif , LocalizationTargetPathId(InLocalizationTargetPathId) , SourceStringHash(InSourceStringHash)
67 Пустое тело функции.
```

<a id="sym-1217716"></a>

## FTextLocalizationManager::FDisplayStringsByLocalizationTargetId::FindOrAdd

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 98 · prototype

```
FDisplayStringsForLocalizationTarget & FTextLocalizationManager::FDisplayStringsByLocalizationTargetId::FindOrAdd(FStringView InLocalizationTargetPath,int32 * OutLocalizationTargetPathId=nullptr)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196534)

<a id="sym-1217717"></a>

## FTextLocalizationManager::FDisplayStringsByLocalizationTargetId::Find

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 99 · prototype

```
FDisplayStringsForLocalizationTarget * FTextLocalizationManager::FDisplayStringsByLocalizationTargetId::Find(const int32 InLocalizationTargetPathId)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196535)

<a id="sym-1217718"></a>

## FTextLocalizationManager::FDisplayStringsByLocalizationTargetId::TrackTextId

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 100 · prototype

```
void FTextLocalizationManager::FDisplayStringsByLocalizationTargetId::TrackTextId(const int32 InCurrentLocalizationPathId,const int32 InNewLocalizationPathId,const FTextId & InTextId)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196536)

<a id="sym-1217719"></a>

## FTextLocalizationManager::IsInitialized

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 110 · function

```
bool FTextLocalizationManager::IsInitialized() const
```

Результат определяет оператор != для левого операнда InitializedFlags и правого операнда ETextLocalizationManagerInitializedFlags::None.

AST · строки 110–113

```
112 Возвращает InitializedFlags != ETextLocalizationManagerInitializedFlags::None
```

<a id="sym-1217720"></a>

## FTextLocalizationManager::FTextLocalizationManager

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 129 · prototype

```
FTextLocalizationManager::FTextLocalizationManager()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196540)

<a id="sym-1217721"></a>

## FTextLocalizationManager::~FTextLocalizationManager

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 134 · prototype

```
FTextLocalizationManager::~FTextLocalizationManager()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196541)

<a id="sym-1217722"></a>

## FTextLocalizationManager::UE_NONCOPYABLE

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 135 · prototype

```
FTextLocalizationManager::UE_NONCOPYABLE(FTextLocalizationManager)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1217723"></a>

## FTextLocalizationManager::Get

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 138 · prototype

```
FTextLocalizationManager & FTextLocalizationManager::Get()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196537)

Комментарий исходника

```
Singleton accessor
```

<a id="sym-1217724"></a>

## FTextLocalizationManager::TearDown

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 139 · prototype

```
void FTextLocalizationManager::TearDown()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196538)

<a id="sym-1217725"></a>

## FTextLocalizationManager::IsDisplayStringSupportEnabled

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 141 · prototype

```
bool FTextLocalizationManager::IsDisplayStringSupportEnabled()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196539)

<a id="sym-1217726"></a>

## FTextLocalizationManager::DumpMemoryInfo

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 143 · prototype

```
void FTextLocalizationManager::DumpMemoryInfo() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196542)

<a id="sym-1217727"></a>

## FTextLocalizationManager::CompactDataStructures

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 144 · prototype

```
void FTextLocalizationManager::CompactDataStructures()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196543)

<a id="sym-1217728"></a>

## FTextLocalizationManager::DumpLiveTableImpl

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 152 · prototype

```
void FTextLocalizationManager::DumpLiveTableImpl(const FString * NamespaceFilter,const FString * KeyFilter,const FString * DisplayStringFilter,TFunctionRef<void (const FTextId & Id,const FTextConstDisplayStringRef & DisplayString)> Callback) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196544)

<a id="sym-1217729"></a>

## FTextLocalizationManager::DumpLiveTable

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 154 · prototype

```
void FTextLocalizationManager::DumpLiveTable(const FString * NamespaceFilter=nullptr,const FString * KeyFilter=nullptr,const FString * DisplayStringFilter=nullptr,const FLogCategoryBase * CategoryOverride=nullptr) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196547)

<a id="sym-1217730"></a>

## FTextLocalizationManager::DumpLiveTable

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 155 · prototype

```
void FTextLocalizationManager::DumpLiveTable(const FString & OutputFilename,const FString * NamespaceFilter=nullptr,const FString * KeyFilter=nullptr,const FString * DisplayStringFilter=nullptr) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196549)

<a id="sym-1217731"></a>

## FTextLocalizationManager::AddOrUpdateDisplayStringInLiveTable

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 156 · prototype

```
void FTextLocalizationManager::AddOrUpdateDisplayStringInLiveTable(const FString & Namespace,const FString & Key,const FString & DisplayString,const FString * const SourceStringPtr=nullptr)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196551)

<a id="sym-1217732"></a>

## FTextLocalizationManager::GetRequestedLanguageName

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 162 · prototype

```
FString FTextLocalizationManager::GetRequestedLanguageName() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196552)

Комментарий исходника

```
Get the language that will be requested during localization initialization, based on the hierarchy of: command line -> configs -> OS default.
```

<a id="sym-1217733"></a>

## FTextLocalizationManager::GetRequestedLocaleName

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 167 · prototype

```
FString FTextLocalizationManager::GetRequestedLocaleName() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196553)

Комментарий исходника

```
Get the locale that will be requested during localization initialization, based on the hierarchy of: command line -> configs -> OS default.
```

<a id="sym-1217734"></a>

## FTextLocalizationManager::GetNativeCultureName

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 173 · prototype

```
FString FTextLocalizationManager::GetNativeCultureName(const ELocalizedTextSourceCategory InCategory) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196554)

Комментарий исходника

```
Given a localization category, get the native culture for the category (if known).
@return The native culture for the given localization category, or an empty string if the native culture is unknown.
```

<a id="sym-1217735"></a>

## FTextLocalizationManager::GetLocalizedCultureNames

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 178 · prototype

```
TArray<FString> FTextLocalizationManager::GetLocalizedCultureNames(const ELocalizationLoadFlags InLoadFlags) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196555)

Комментарий исходника

```
Get a list of culture names that we have localized resource data for (ELocalizationLoadFlags controls which resources should be checked).
```

<a id="sym-1217736"></a>

## FTextLocalizationManager::GetLocalizedLanguageName

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 184 · prototype

```
FString FTextLocalizationManager::GetLocalizedLanguageName() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196557)

Комментарий исходника

```
Get the language that we last loaded localization data for.
eg) If the available languages were [en, fr, de] and the current language was "en-US", this function would return "en".
```

<a id="sym-1217737"></a>

## FTextLocalizationManager::GetLocalizationTargetPathId

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 190 · prototype

```
int32 FTextLocalizationManager::GetLocalizationTargetPathId(FStringView InLocalizationTargetPath)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196558)

Комментарий исходника

```
Given a localization target path, get the ID associated with it.
@note This ID is unstable and should only be used for quick in-process comparison.
```

<a id="sym-1217738"></a>

## FTextLocalizationManager::RegisterTextSource

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 195 · prototype

```
void FTextLocalizationManager::RegisterTextSource(const TSharedRef<ILocalizedTextSource> & InLocalizedTextSource,const bool InRefreshResources=true)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196559)

Комментарий исходника

```
Register a localized text source with the text localization manager.
```

<a id="sym-1217739"></a>

## FTextLocalizationManager::RegisterPolyglotTextData

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 200 · prototype

```
void FTextLocalizationManager::RegisterPolyglotTextData(const FPolyglotTextData & InPolyglotTextData,const bool InAddDisplayString=true)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196561)

Комментарий исходника

```
Register a polyglot text data with the text localization manager.
```

<a id="sym-1217740"></a>

## FTextLocalizationManager::RegisterPolyglotTextData

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 201 · prototype

```
void FTextLocalizationManager::RegisterPolyglotTextData(TArrayView<const FPolyglotTextData> InPolyglotTextDataArray,const bool InAddDisplayStrings=true)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196562)

<a id="sym-1217741"></a>

## FTextLocalizationManager::FindDisplayString

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 207 · prototype

```
FTextConstDisplayStringPtr FTextLocalizationManager::FindDisplayString(const FTextKey & Namespace,const FTextKey & Key,const FString * const SourceStringPtr=nullptr) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196565)

Комментарий исходника

```
Finds and returns the display string with the given namespace and key, if it exists.
@note If a non-null and non-empty source string is specified and the found localized display string was not localized from that source string, null will be returned.
```

<a id="sym-1217742"></a>

## FTextLocalizationManager::GetDisplayString

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 217 · prototype

```
FTextConstDisplayStringPtr FTextLocalizationManager::GetDisplayString(const FTextKey & Namespace,const FTextKey & Key,const FString * const SourceStringPtr) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196567)

Комментарий исходника

```
Get the current display string for the given namespace and key, if any.
@note If a non-null and non-empty source string is specified and the found localized display string was not localized from that source string, it will be considered unlocalized.

Unlike FindDisplayString:
  * This function may adjust the given text ID (eg, when USE_STABLE_LOCALIZATION_KEYS is enabled).
  * This function may return a value for unlocalized strings (eg, when using -LEETifyUnlocalized).
```

<a id="sym-1217743"></a>

## FTextLocalizationManager::GetLocResID

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 221 · prototype

```
bool FTextLocalizationManager::GetLocResID(const FTextKey & Namespace,const FTextKey & Key,FString & OutLocResId) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196569)

Комментарий исходника

```
If an entry exists for the specified namespace and key, returns true and provides the localization resource identifier from which it was loaded. Otherwise, returns false.
```

<a id="sym-1217744"></a>

## FTextLocalizationManager::UpdateFromLocalizationResource

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 225 · prototype

```
void FTextLocalizationManager::UpdateFromLocalizationResource(const FString & LocalizationResourceFilePath)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196573)

Комментарий исходника

```
Updates display string entries and adds new display string entries based on localizations found in a specified localization resource.
```

<a id="sym-1217745"></a>

## FTextLocalizationManager::UpdateFromLocalizationResource

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 226 · prototype

```
void FTextLocalizationManager::UpdateFromLocalizationResource(const FTextLocalizationResource & TextLocalizationResource)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196574)

<a id="sym-1217746"></a>

## FTextLocalizationManager::WaitForAsyncTasks

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 239 · prototype

```
void FTextLocalizationManager::WaitForAsyncTasks()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196575)

Комментарий исходника

```
Wait for any current async tasks to finish.
@see NotifyWhenAsyncTasksCompleted for an non-blocking version.

Async tasks will be started for anything that loads localization data (eg, initialization, language changes, requests to refresh the localization data, requests 
to load additional localization data for chunked targets, or requests to load additional localization data for explicitly loaded plugins).

While the engine automatically waits at certain points during initialization, you may find that you need to add your own waits if you cause additional localization 
data to load post-initialization (eg, because you're using chunked localization targets or are explicitly loading plugins). A good place to add a wait in that case 
might be at the end of your loading screen, before showing your main menu or game world.
```

<a id="sym-1217747"></a>

## FTextLocalizationManager::NotifyWhenAsyncTasksCompleted

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 246 · prototype

```
void FTextLocalizationManager::NotifyWhenAsyncTasksCompleted(TUniqueFunction<void ()> && Notification)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196576)

Комментарий исходника

```
Call the given function when any current async tasks have finished.
@note The notification may be called from any thread, to avoid blocking other async tasks in the queue while waiting for a given thread to be available.
@see WaitForAsyncTasks for a blocking version.
```

<a id="sym-1217748"></a>

## FTextLocalizationManager::RefreshResources

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 252 · prototype

```
void FTextLocalizationManager::RefreshResources(TUniqueFunction<void ()> && Notification=nullptr)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196577)

Комментарий исходника

```
Reloads resources for the current culture.
@note The loading is async, see WaitForAsyncTasks/NotifyWhenAsyncTasksCompleted, or pass the optional notification callback.
```

<a id="sym-1217749"></a>

## FTextLocalizationManager::HandleLocalizationTargetsMounted

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 259 · prototype

```
void FTextLocalizationManager::HandleLocalizationTargetsMounted(TArrayView<const FString> LocalizationTargetPaths,TUniqueFunction<void ()> && Notification=nullptr)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196578)

Комментарий исходника

```
Called when paths containing additional localization target data (LocRes) are mounted, to allow the display strings to dynamically update without waiting for a refresh.
@note The loading is async, see WaitForAsyncTasks/NotifyWhenAsyncTasksCompleted, or pass the optional notification callback.
@see FCoreDelegates::GatherAdditionalLocResPathsCallback.
```

<a id="sym-1217750"></a>

## FTextLocalizationManager::HandleLocalizationTargetsUnmounted

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 266 · prototype

```
void FTextLocalizationManager::HandleLocalizationTargetsUnmounted(TArrayView<const FString> LocalizationTargetPaths,TUniqueFunction<void ()> && Notification=nullptr)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196580)

Комментарий исходника

```
Called when paths containing additional localization target data (LocRes) are unmounted, to allow the display strings to be unloaded.
@note The unloading is async, see WaitForAsyncTasks/NotifyWhenAsyncTasksCompleted, or pass the optional notification callback.
@see FCoreDelegates::GatherAdditionalLocResPathsCallback.
```

<a id="sym-1217751"></a>

## FTextLocalizationManager::GetTextRevision

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 272 · prototype

```
uint16 FTextLocalizationManager::GetTextRevision() const
```

Комментарий исходника

```
Returns the current text revision number. This value can be cached when caching information from the text localization manager.
If the revision does not match, cached information may be invalid and should be recached.
```

<a id="sym-1217752"></a>

## FTextLocalizationManager::GetLocalRevisionForTextId

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 279 · prototype

```
uint16 FTextLocalizationManager::GetLocalRevisionForTextId(const FTextId & InTextId) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196571)

Комментарий исходника

```
Attempts to find a local revision history for the given text ID.
This will only be set if the display string has been changed since the localization manager version has been changed (eg, if it has been edited while keeping the same key).
@return The local revision, or 0 if there have been no changes since a global history change.
```

<a id="sym-1217753"></a>

## FTextLocalizationManager::GetTextRevisions

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 285 · prototype

```
void FTextLocalizationManager::GetTextRevisions(const FTextId & InTextId,uint16 & OutGlobalTextRevision,uint16 & OutLocalTextRevision) const
```

Комментарий исходника

```
Get both the global and local revision for the given text ID.
@see GetTextRevision and GetLocalRevisionForTextId.
```

<a id="sym-1217754"></a>

## FTextLocalizationManager::EnableGameLocalizationPreview

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 292 · prototype

```
void FTextLocalizationManager::EnableGameLocalizationPreview()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196603)

Комментарий исходника

```
Enable the game localization preview using the current "preview language" setting, or the native culture if no "preview language" is set.
@note This is the same as calling EnableGameLocalizationPreview with the current "preview language" setting.
```

<a id="sym-1217755"></a>

## FTextLocalizationManager::EnableGameLocalizationPreview

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 298 · prototype

```
void FTextLocalizationManager::EnableGameLocalizationPreview(const FString & CultureName)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196604)

Комментарий исходника

```
Enable the game localization preview using the given language, or the native language if the culture name is empty.
@note This will also lockdown localization editing if the given language is a non-native game language (to avoid accidentally baking out translations as source data in assets).
```

<a id="sym-1217756"></a>

## FTextLocalizationManager::DisableGameLocalizationPreview

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 304 · prototype

```
void FTextLocalizationManager::DisableGameLocalizationPreview()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196606)

Комментарий исходника

```
Disable the game localization preview.
@note This is the same as calling EnableGameLocalizationPreview with the native game language (or an empty string).
```

<a id="sym-1217757"></a>

## FTextLocalizationManager::IsGameLocalizationPreviewEnabled

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 309 · prototype

```
bool FTextLocalizationManager::IsGameLocalizationPreviewEnabled() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196607)

Комментарий исходника

```
Is the game localization preview enabled for a non-native language?
```

<a id="sym-1217758"></a>

## FTextLocalizationManager::PushAutoEnableGameLocalizationPreview

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 316 · prototype

```
void FTextLocalizationManager::PushAutoEnableGameLocalizationPreview()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196608)

Комментарий исходника

```
Notify that the game localization preview should automatically enable itself under certain circumstances 
(such as changing the preview language via the UI) due to a state change (such as PIE starting).
@note This must be paired with a call to PopAutoEnableGameLocalizationPreview.
```

<a id="sym-1217759"></a>

## FTextLocalizationManager::PopAutoEnableGameLocalizationPreview

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 323 · prototype

```
void FTextLocalizationManager::PopAutoEnableGameLocalizationPreview()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196609)

Комментарий исходника

```
Notify that the game localization preview should no longer automatically enable itself under certain circumstances 
(such as changing the preview language via the UI) due to a state change (such as PIE ending).
@note This must be paired with a call to PushAutoEnableGameLocalizationPreview.
```

<a id="sym-1217760"></a>

## FTextLocalizationManager::ShouldGameLocalizationPreviewAutoEnable

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 328 · prototype

```
bool FTextLocalizationManager::ShouldGameLocalizationPreviewAutoEnable() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196610)

Комментарий исходника

```
Should the game localization preview automatically enable itself under certain circumstances?
```

<a id="sym-1217761"></a>

## FTextLocalizationManager::ConfigureGameLocalizationPreviewLanguage

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 333 · prototype

```
void FTextLocalizationManager::ConfigureGameLocalizationPreviewLanguage(const FString & CultureName)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196611)

Комментарий исходника

```
Configure the "preview language" setting used for the game localization preview.
```

<a id="sym-1217762"></a>

## FTextLocalizationManager::GetConfiguredGameLocalizationPreviewLanguage

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 338 · prototype

```
FString FTextLocalizationManager::GetConfiguredGameLocalizationPreviewLanguage() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196612)

Комментарий исходника

```
Get the configured "preview language" setting used for the game localization preview (if any).
```

<a id="sym-1217763"></a>

## FTextLocalizationManager::IsLocalizationLocked

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 343 · prototype

```
bool FTextLocalizationManager::IsLocalizationLocked() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196613)

Комментарий исходника

```
Is the localization of this game currently locked? (ie, can it be edited in the UI?).
```

<a id="sym-1217764"></a>

## FTextLocalizationManager::ShouldForceLoadGameLocalization

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 349 · prototype

```
bool FTextLocalizationManager::ShouldForceLoadGameLocalization() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196614)

Комментарий исходника

```
True if we should force load game localization data.
```

<a id="sym-1217765"></a>

## FTextLocalizationManager::DECLARE_EVENT

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 352 · prototype

```
FTextLocalizationManager::DECLARE_EVENT(FTextLocalizationManager,FTextRevisionChangedEvent)
```

Явное объявление · строки 352–352

```
Объявляет событие. Аргументы объявления — (FTextLocalizationManager,FTextRevisionChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1217766"></a>

## FTextLocalizationManager::OnPakFileMounted

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 357 · prototype

```
void FTextLocalizationManager::OnPakFileMounted(const IPakFile & PakFile)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196582)

Комментарий исходника

```
Callback for when a PAK file is loaded. Async loads any chunk specific localization resources.
```

<a id="sym-1217767"></a>

## FTextLocalizationManager::OnCultureChanged

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 360 · prototype

```
void FTextLocalizationManager::OnCultureChanged()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196583)

Комментарий исходника

```
Callback for changes in culture. Async loads the new culture's localization resources.
```

<a id="sym-1217768"></a>

## FTextLocalizationManager::LoadLocalizationResourcesForCulture_Sync

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 363 · prototype

```
void FTextLocalizationManager::LoadLocalizationResourcesForCulture_Sync(TArrayView<const TSharedPtr<ILocalizedTextSource>> AvailableTextSources,const FString & CultureName,const ELocalizationLoadFlags LocLoadFlags)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196584)

Комментарий исходника

```
Loads localization resources for the specified culture, optionally loading localization resources that are editor-specific or game-specific.
```

<a id="sym-1217769"></a>

## FTextLocalizationManager::LoadLocalizationResourcesForCulture_Async

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 364 · prototype

```
void FTextLocalizationManager::LoadLocalizationResourcesForCulture_Async(const FString & CultureName,const ELocalizationLoadFlags LocLoadFlags,TUniqueFunction<void ()> && Notification)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196585)

<a id="sym-1217770"></a>

## FTextLocalizationManager::LoadLocalizationResourcesForPrioritizedCultures_Sync

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 367 · prototype

```
void FTextLocalizationManager::LoadLocalizationResourcesForPrioritizedCultures_Sync(TArrayView<const TSharedPtr<ILocalizedTextSource>> AvailableTextSources,TArrayView<const FString> PrioritizedCultureNames,const ELocalizationLoadFlags LocLoadFlags)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196587)

Комментарий исходника

```
Loads localization resources for the specified prioritized cultures, optionally loading localization resources that are editor-specific or game-specific.
```

<a id="sym-1217771"></a>

## FTextLocalizationManager::LoadLocalizationResourcesForPrioritizedCultures_Async

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 368 · prototype

```
void FTextLocalizationManager::LoadLocalizationResourcesForPrioritizedCultures_Async(TArrayView<const FString> PrioritizedCultureNames,const ELocalizationLoadFlags LocLoadFlags,TUniqueFunction<void ()> && Notification)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196588)

<a id="sym-1217772"></a>

## FTextLocalizationManager::LoadLocalizationTargetsForPrioritizedCultures_Sync

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 371 · prototype

```
void FTextLocalizationManager::LoadLocalizationTargetsForPrioritizedCultures_Sync(TArrayView<const TSharedPtr<ILocalizedTextSource>> AvailableTextSources,TArrayView<const FString> LocalizationTargetPaths,TArrayView<const FString> PrioritizedCultureNames,const ELocalizationLoadFlags LocLoadFlags)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196590)

Комментарий исходника

```
Loads the specified localization targets for the specified prioritized cultures, optionally loading localization resources that are editor-specific or game-specific.
```

<a id="sym-1217773"></a>

## FTextLocalizationManager::LoadLocalizationTargetsForPrioritizedCultures_Async

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 372 · prototype

```
void FTextLocalizationManager::LoadLocalizationTargetsForPrioritizedCultures_Async(TArrayView<const FString> LocalizationTargetPaths,TArrayView<const FString> PrioritizedCultureNames,const ELocalizationLoadFlags LocLoadFlags,TUniqueFunction<void ()> && Notification)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196591)

<a id="sym-1217774"></a>

## FTextLocalizationManager::LoadChunkedLocalizationResources_Sync

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 375 · prototype

```
void FTextLocalizationManager::LoadChunkedLocalizationResources_Sync(TArrayView<const TSharedPtr<ILocalizedTextSource>> AvailableTextSources,const int32 ChunkId,const FString & PakFilename)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196593)

Комментарий исходника

```
Loads the chunked localization resource data for the specified chunk
```

<a id="sym-1217775"></a>

## FTextLocalizationManager::LoadChunkedLocalizationResources_Async

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 376 · prototype

```
void FTextLocalizationManager::LoadChunkedLocalizationResources_Async(const int32 ChunkId,const FString & PakFilename)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196595)

<a id="sym-1217776"></a>

## FTextLocalizationManager::QueueAsyncTask

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 379 · prototype

```
void FTextLocalizationManager::QueueAsyncTask(TUniqueFunction<void ()> && Task)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196597)

Комментарий исходника

```
Queue the given task to run async (where possible), chained to any existing AsyncLocalizationTask
```

<a id="sym-1217777"></a>

## FTextLocalizationManager::FUpdateLiveTableOptions::FUpdateLiveTableOptions

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 383 · function

```
FTextLocalizationManager::FUpdateLiveTableOptions::FUpdateLiveTableOptions()
```

AST · строки 383–385

```
384 Пустое тело функции.
```

<a id="sym-1217778"></a>

## FTextLocalizationManager::UpdateLiveTable

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 392 · prototype

```
void FTextLocalizationManager::UpdateLiveTable(FTextLocalizationResource && TextLocalizationResource,const FUpdateLiveTableOptions & UpdateOptions=FUpdateLiveTableOptions ())
```

[Разбор связанной реализации](symbols-1197.md#sym-1196598)

Комментарий исходника

```
Updates display string entries and adds new display string entries.
```

<a id="sym-1217779"></a>

## FTextLocalizationManager::DirtyLocalRevisionForTextId

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 395 · prototype

```
void FTextLocalizationManager::DirtyLocalRevisionForTextId(const FTextId & InTextId)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196599)

Комментарий исходника

```
Dirties the local revision counter for the given text ID by incrementing it (or adding it)
```

<a id="sym-1217780"></a>

## FTextLocalizationManager::FindDisplayString_Internal

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 398 · prototype

```
FTextConstDisplayStringPtr FTextLocalizationManager::FindDisplayString_Internal(const FTextId & TextId,const FString & SourceString) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196564)

Комментарий исходника

```
Internal version of FindDisplayString, shared between FindDisplayString and GetDisplayString
```

<a id="sym-1217781"></a>

## FTextLocalizationManager::DirtyTextRevision

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 401 · prototype

```
void FTextLocalizationManager::DirtyTextRevision()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196600)

Комментарий исходника

```
Dirties the text revision counter by incrementing it, causing a revision mismatch for any information cached before this happens.
```

<a id="sym-1217782"></a>

## FTextLocalizationManager::CacheLocalizedLanguageName

Source/Runtime/Core/Public/Internationalization/TextLocalizationManager.h, строка 404 · prototype

```
void FTextLocalizationManager::CacheLocalizedLanguageName(const ELocalizationLoadFlags InLoadFlags)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196602)

Комментарий исходника

```
Cache the language that we last loaded localization data for.
```

<a id="sym-1217783"></a>

## BeginPreInitTextLocalization

Source/Runtime/Core/Public/Internationalization/TextLocalizationManagerGlobals.h, строка 7 · prototype

```
void BeginPreInitTextLocalization()
```

Реализация для этой записи пока не установлена.

<a id="sym-1217784"></a>

## BeginInitTextLocalization

Source/Runtime/Core/Public/Internationalization/TextLocalizationManagerGlobals.h, строка 8 · prototype

```
void BeginInitTextLocalization()
```

Реализация для этой записи пока не установлена.

<a id="sym-1217785"></a>

## InitEngineTextLocalization

Source/Runtime/Core/Public/Internationalization/TextLocalizationManagerGlobals.h, строка 9 · prototype

```
void InitEngineTextLocalization()
```

Реализация для этой записи пока не установлена.

<a id="sym-1217786"></a>

## InitGameTextLocalization

Source/Runtime/Core/Public/Internationalization/TextLocalizationManagerGlobals.h, строка 10 · prototype

```
void InitGameTextLocalization()
```

Реализация для этой записи пока не установлена.

<a id="sym-1217787"></a>

## FTextLocalizationMetaDataResource::FTextLocalizationMetaDataResource

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 21 · prototype

```
FTextLocalizationMetaDataResource::FTextLocalizationMetaDataResource()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1217788"></a>

## FTextLocalizationMetaDataResource::FTextLocalizationMetaDataResource

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 23 · prototype

```
FTextLocalizationMetaDataResource::FTextLocalizationMetaDataResource(const FTextLocalizationMetaDataResource &)
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1217789"></a>

## FTextLocalizationMetaDataResource::operator =

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 24 · prototype

```
FTextLocalizationMetaDataResource & FTextLocalizationMetaDataResource::operator =(const FTextLocalizationMetaDataResource &)
```

Явное объявление · строки 24–24

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1217790"></a>

## FTextLocalizationMetaDataResource::FTextLocalizationMetaDataResource

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 26 · prototype

```
FTextLocalizationMetaDataResource::FTextLocalizationMetaDataResource(FTextLocalizationMetaDataResource &&)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1217791"></a>

## FTextLocalizationMetaDataResource::operator =

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 27 · prototype

```
FTextLocalizationMetaDataResource & FTextLocalizationMetaDataResource::operator =(FTextLocalizationMetaDataResource &&)
```

Явное объявление · строки 27–27

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1217792"></a>

## FTextLocalizationMetaDataResource::LoadFromFile

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 42 · prototype

```
bool FTextLocalizationMetaDataResource::LoadFromFile(const FString & FilePath)
```

Комментарий исходника

```
Load the given LocMeta file into this resource.
```

<a id="sym-1217793"></a>

## FTextLocalizationMetaDataResource::LoadFromArchive

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 45 · prototype

```
bool FTextLocalizationMetaDataResource::LoadFromArchive(FArchive & Archive,const FString & LocMetaID)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196618)

Комментарий исходника

```
Load the given LocMeta archive into this resource.
```

<a id="sym-1217794"></a>

## FTextLocalizationMetaDataResource::SaveToFile

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 48 · prototype

```
bool FTextLocalizationMetaDataResource::SaveToFile(const FString & FilePath)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196619)

Комментарий исходника

```
Save this resource to the given LocMeta file.
```

<a id="sym-1217795"></a>

## FTextLocalizationMetaDataResource::SaveToArchive

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 51 · prototype

```
bool FTextLocalizationMetaDataResource::SaveToArchive(FArchive & Archive,const FString & LocMetaID)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196620)

Комментарий исходника

```
Save this resource to the given LocMeta archive.
```

<a id="sym-1217796"></a>

## FTextLocalizationResource::FTextLocalizationResource

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 58 · prototype

```
FTextLocalizationResource::FTextLocalizationResource()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1217797"></a>

## FTextLocalizationResource::FTextLocalizationResource

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 60 · prototype

```
FTextLocalizationResource::FTextLocalizationResource(const FTextLocalizationResource &)
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1217798"></a>

## FTextLocalizationResource::operator =

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 61 · prototype

```
FTextLocalizationResource & FTextLocalizationResource::operator =(const FTextLocalizationResource &)
```

Явное объявление · строки 61–61

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1217799"></a>

## FTextLocalizationResource::FTextLocalizationResource

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 63 · prototype

```
FTextLocalizationResource::FTextLocalizationResource(FTextLocalizationResource &&)
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1217800"></a>

## FTextLocalizationResource::operator =

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 64 · prototype

```
FTextLocalizationResource & FTextLocalizationResource::operator =(FTextLocalizationResource &&)
```

Явное объявление · строки 64–64

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1217801"></a>

## FTextLocalizationResource::HashString

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 80 · function

```
UE_FORCEINLINE_HINT uint32 FTextLocalizationResource::HashString(const TCHAR * InStr,const uint32 InBaseHash=0)
```

AST · строки 80–83

```
82 Возвращает FCrc::StrCrc32<TCHAR>(InStr, InBaseHash)
```

<a id="sym-1217802"></a>

## FTextLocalizationResource::HashString

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 86 · function

```
UE_FORCEINLINE_HINT uint32 FTextLocalizationResource::HashString(const FString & InStr,const uint32 InBaseHash=0)
```

AST · строки 86–89

```
88 Возвращает FCrc::StrCrc32<TCHAR>(*InStr, InBaseHash)
```

<a id="sym-1217803"></a>

## FTextLocalizationResource::AddEntry

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 92 · prototype

```
void FTextLocalizationResource::AddEntry(const FTextKey & InNamespace,const FTextKey & InKey,const FString & InSourceString,const FString & InLocalizedString,const int32 InPriority,const FTextKey & InLocResID=FTextKey ())
```

[Разбор связанной реализации](symbols-1197.md#sym-1196624)

Комментарий исходника

```
Add a single entry to this resource.
```

<a id="sym-1217804"></a>

## FTextLocalizationResource::AddEntry

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 93 · prototype

```
void FTextLocalizationResource::AddEntry(const FTextKey & InNamespace,const FTextKey & InKey,const FString & InSourceString,const FTextConstDisplayStringRef & InLocalizedString,const int32 InPriority,const FTextKey & InLocResID=FTextKey ())
```

[Разбор связанной реализации](symbols-1197.md#sym-1196625)

<a id="sym-1217805"></a>

## FTextLocalizationResource::AddEntry

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 94 · prototype

```
void FTextLocalizationResource::AddEntry(const FTextKey & InNamespace,const FTextKey & InKey,const uint32 InSourceStringHash,const FString & InLocalizedString,const int32 InPriority,const FTextKey & InLocResID=FTextKey ())
```

[Разбор связанной реализации](symbols-1197.md#sym-1196626)

<a id="sym-1217806"></a>

## FTextLocalizationResource::AddEntry

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 95 · prototype

```
void FTextLocalizationResource::AddEntry(const FTextKey & InNamespace,const FTextKey & InKey,const uint32 InSourceStringHash,const FTextConstDisplayStringRef & InLocalizedString,const int32 InPriority,const FTextKey & InLocResID=FTextKey ())
```

[Разбор связанной реализации](symbols-1197.md#sym-1196627)

<a id="sym-1217807"></a>

## FTextLocalizationResource::AddEntry

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 96 · prototype

```
void FTextLocalizationResource::AddEntry(const FTextKey & InNamespace,const FTextKey & InKey,const FString & InSourceString,const FString & InLocalizedString,const int32 InPriority,const FTextKey & InLocResID,const int32 InLocalizationTargetPathID)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196628)

<a id="sym-1217808"></a>

## FTextLocalizationResource::AddEntry

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 97 · prototype

```
void FTextLocalizationResource::AddEntry(const FTextKey & InNamespace,const FTextKey & InKey,const uint32 InSourceStringHash,const FTextConstDisplayStringRef & InLocalizedString,const int32 InPriority,const FTextKey & InLocResID,const int32 InLocalizationTargetPathID)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196629)

<a id="sym-1217809"></a>

## FTextLocalizationResource::IsEmpty

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 99 · prototype

```
bool FTextLocalizationResource::IsEmpty() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196630)

Комментарий исходника

```
Is this resource empty?
```

<a id="sym-1217810"></a>

## FTextLocalizationResource::LoadFromDirectory

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 102 · prototype

```
void FTextLocalizationResource::LoadFromDirectory(const FString & DirectoryPath,const int32 Priority)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196631)

Комментарий исходника

```
Load all LocRes files in the specified directory into this resource.
```

<a id="sym-1217811"></a>

## FTextLocalizationResource::LoadFromFile

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 105 · prototype

```
bool FTextLocalizationResource::LoadFromFile(const FString & FilePath,const int32 Priority)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196632)

Комментарий исходника

```
Load the given LocRes file into this resource.
```

<a id="sym-1217812"></a>

## FTextLocalizationResource::LoadFromArchive

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 108 · prototype

```
bool FTextLocalizationResource::LoadFromArchive(FArchive & Archive,const FTextKey & LocResID,const int32 Priority)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196633)

Комментарий исходника

```
Load the given LocRes archive into this resource.
```

<a id="sym-1217813"></a>

## FTextLocalizationResource::SaveToFile

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 111 · prototype

```
bool FTextLocalizationResource::SaveToFile(const FString & FilePath) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196635)

Комментарий исходника

```
Save this resource to the given LocRes file.
```

<a id="sym-1217814"></a>

## FTextLocalizationResource::SaveToArchive

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 114 · prototype

```
bool FTextLocalizationResource::SaveToArchive(FArchive & Archive,const FTextKey & LocResID) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196636)

Комментарий исходника

```
Save this resource to the given LocRes archive.
```

<a id="sym-1217815"></a>

## FTextLocalizationResource::ShouldReplaceEntry

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 118 · prototype

```
bool FTextLocalizationResource::ShouldReplaceEntry(const FTextKey & Namespace,const FTextKey & Key,const FEntry & CurrentEntry,const FEntry & NewEntry)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196638)

Комментарий исходника

```
Test whether the new entry should replace the current entry, optionally logging a conflict
```

<a id="sym-1217816"></a>

## TextLocalizationResourceUtil::GetNativeCultureName

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 128 · prototype

```
FString TextLocalizationResourceUtil::GetNativeCultureName(const TArray<FString> & InLocalizationPaths)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196639)

Комментарий исходника

```
Given some paths to look at, get the native culture for the targets within those paths (if known).
@return The native culture for the targets within the given paths based on the data in the first LocMeta file, or an empty string if the native culture is unknown.
```

<a id="sym-1217817"></a>

## TextLocalizationResourceUtil::GetNativeCultureName

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 134 · prototype

```
FString TextLocalizationResourceUtil::GetNativeCultureName(const ELocalizedTextSourceCategory InCategory)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196640)

Комментарий исходника

```
Given a localization category, get the native culture for the targets for that category (if known).
@return The native culture for the given localization category, or an empty string if the native culture is unknown.
```

<a id="sym-1217818"></a>

## TextLocalizationResourceUtil::GetNativeProjectCultureName

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 140 · prototype

```
FString TextLocalizationResourceUtil::GetNativeProjectCultureName(const bool bSkipCache=false)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196641)

Комментарий исходника

```
Get the native culture for the current project (if known).
@return The native culture for the current project based on the data in the game LocMeta files, or an empty string if the native culture is unknown.
```

<a id="sym-1217819"></a>

## TextLocalizationResourceUtil::ClearNativeProjectCultureName

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 145 · prototype

```
void TextLocalizationResourceUtil::ClearNativeProjectCultureName()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196642)

Комментарий исходника

```
Clear the native culture for the current project so it will be re-cached on the text call to GetNativeProjectCultureName.
```

<a id="sym-1217820"></a>

## TextLocalizationResourceUtil::GetNativeEngineCultureName

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 151 · prototype

```
FString TextLocalizationResourceUtil::GetNativeEngineCultureName(const bool bSkipCache=false)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196643)

Комментарий исходника

```
Get the native culture for the engine.
@return The native culture for the engine based on the data in the engine LocMeta files.
```

<a id="sym-1217821"></a>

## TextLocalizationResourceUtil::ClearNativeEngineCultureName

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 156 · prototype

```
void TextLocalizationResourceUtil::ClearNativeEngineCultureName()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196644)

Комментарий исходника

```
Clear the native culture for the engine so it will be re-cached on the text call to GetNativeEngineCultureName.
```

<a id="sym-1217822"></a>

## TextLocalizationResourceUtil::GetNativeEditorCultureName

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 163 · prototype

```
FString TextLocalizationResourceUtil::GetNativeEditorCultureName(const bool bSkipCache=false)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196645)

Комментарий исходника

```
Get the native culture for the editor.
@return The native culture for the editor based on the data in the editor LocMeta files.
```

<a id="sym-1217823"></a>

## TextLocalizationResourceUtil::ClearNativeEditorCultureName

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 168 · prototype

```
void TextLocalizationResourceUtil::ClearNativeEditorCultureName()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196646)

Комментарий исходника

```
Clear the native culture for the editor so it will be re-cached on the text call to GetNativeEditorCultureName.
```

<a id="sym-1217824"></a>

## TextLocalizationResourceUtil::GetLocalizedCultureNames

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 174 · prototype

```
TArray<FString> TextLocalizationResourceUtil::GetLocalizedCultureNames(const TArray<FString> & InLocalizationPaths)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196647)

Комментарий исходника

```
Given some paths to look at, populate a list of culture names that we have available localization resource information for.
```

<a id="sym-1217825"></a>

## TextLocalizationResourceUtil::GetDisabledLocalizationTargets

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 179 · prototype

```
const TArray<FString> & TextLocalizationResourceUtil::GetDisabledLocalizationTargets()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196650)

Комментарий исходника

```
Get the array of localization targets that have been disabled for the current configuration.
```

<a id="sym-1217826"></a>

## TextLocalizationResourceUtil::GetLocalizationTargetNameForChunkId

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 184 · prototype

```
FString TextLocalizationResourceUtil::GetLocalizationTargetNameForChunkId(const FString & InLocalizationTargetName,const int32 InChunkId)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196651)

Комментарий исходника

```
Get the name that the given localization target should have for the given chunk ID.
```

<a id="sym-1217827"></a>

## TextLocalizationResourceUtil::GetLocalizationTargetPathIdFromLocResId

Source/Runtime/Core/Public/Internationalization/TextLocalizationResource.h, строка 189 · prototype

```
int32 TextLocalizationResourceUtil::GetLocalizationTargetPathIdFromLocResId(const FTextKey & InLocResID)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196616)

Комментарий исходника

```
Derive the target path ID from the given text key.
```

<a id="sym-1217828"></a>

## TextNamespaceUtil::BuildFullNamespace

Source/Runtime/Core/Public/Internationalization/TextNamespaceUtil.h, строка 29 · prototype

```
FString TextNamespaceUtil::BuildFullNamespace(const FString & InTextNamespace,const FString & InPackageNamespace,const bool bAlwaysApplyPackageNamespace=false)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196652)

Комментарий исходника

```
Given a text and package namespace, build the full version that should be used by the localization system.
This can also be used to "zero-out" the package namespace used by a text namespace (by passing an empty package namespace) while still leaving the package namespace markers in place.

@param InTextNamespace				The namespace currently used by the FText instance.
@param InPackageNamespace			The namespace of the package owning the FText instance.
@param bAlwaysApplyPackageNamespace	If true, this will always apply the package namespace to the text namespace.
									If false, this will only apply the package namespace if the text namespace already contains package namespace markers.

@return The full namespace that should be used by the localization system.
```

<a id="sym-1217829"></a>

## TextNamespaceUtil::ExtractPackageNamespace

Source/Runtime/Core/Public/Internationalization/TextNamespaceUtil.h, строка 38 · prototype

```
FString TextNamespaceUtil::ExtractPackageNamespace(const FString & InTextNamespace)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196653)

Комментарий исходника

```
Given a text namespace, extract any package namespace that may currently be present.

@param InTextNamespace				The namespace currently used by the FText instance.

@return The extracted package namespace component, or an empty string if there was no package namespace component.
```

<a id="sym-1217830"></a>

## TextNamespaceUtil::StripPackageNamespace

Source/Runtime/Core/Public/Internationalization/TextNamespaceUtil.h, строка 48 · prototype

```
FString TextNamespaceUtil::StripPackageNamespace(const FString & InTextNamespace)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196654)

Комментарий исходника

```
Given a text namespace, strip any package namespace that may currently be present.
This is similar to calling BuildFullNamespace with an empty package namespace, however this version will also remove the package namespace markers.

@param InTextNamespace				The namespace currently used by the FText instance.

@return The namespace stripped of any package namespace component.
```

<a id="sym-1217831"></a>

## TextNamespaceUtil::StripPackageNamespaceInline

Source/Runtime/Core/Public/Internationalization/TextNamespaceUtil.h, строка 49 · prototype

```
void TextNamespaceUtil::StripPackageNamespaceInline(FString & InOutTextNamespace)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196655)

<a id="sym-1217832"></a>

## TextNamespaceUtil::CopyTextToPackage

Source/Runtime/Core/Public/Internationalization/TextNamespaceUtil.h, строка 73 · prototype

```
FText TextNamespaceUtil::CopyTextToPackage(const FText & InText,const FString & InPackageNamespace,const ETextCopyMethod InCopyMethod=ETextCopyMethod::NewKey,const bool bAlwaysApplyPackageNamespace=false)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196656)

Комментарий исходника

```
Make a copy of the given text that's valid to use with the given package namespace, optionally preserving its existing key.
@note Returns the result verbatim if the given package namespace is empty, or if there is no change when applying the package namespace to the text.

@param InText						The current FText instance.
@param InPackageNamespace			The namespace of the destination package of the FText instance.
@param InCopyMethod					The method that should be used to copy the FText instance.
@param bAlwaysApplyPackageNamespace	If true, this will always apply the package namespace to the text namespace (always treated as ETextCopyMethod::Verbatim when USE_STABLE_LOCALIZATION_KEYS is false).
									If false, this will only apply the package namespace if the text namespace already contains package namespace markers.

@return A copy of the given text that's valid to use with the given package namespace.
```

<a id="sym-1217833"></a>

## TextNamespaceUtil::GetPackageNamespace

Source/Runtime/Core/Public/Internationalization/TextNamespaceUtil.h, строка 84 · prototype

```
FString TextNamespaceUtil::GetPackageNamespace(FArchive & InArchive)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196657)

Комментарий исходника

```
Given an archive, try and get the package namespace it should use for localization.

@param InArchive						The archive to try and get the package namespace for.

@return The package namespace, or an empty string if the archive has no package namespace set.
```

<a id="sym-1217834"></a>

## FTextTransformer::ToLower

Source/Runtime/Core/Public/Internationalization/TextTransformer.h, строка 15 · prototype

```
FString FTextTransformer::ToLower(const FString & InStr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195130) · [вариант 2](symbols-1196.md#sym-1195555)

Употребления имени в той же области · [строка 2437](symbols-1197.md#sym-1196234) · [строка 2453](symbols-1197.md#sym-1196235)

<a id="sym-1217835"></a>

## FTextTransformer::ToUpper

Source/Runtime/Core/Public/Internationalization/TextTransformer.h, строка 16 · prototype

```
FString FTextTransformer::ToUpper(const FString & InStr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195132) · [вариант 2](symbols-1196.md#sym-1195556)

Употребления имени в той же области · [строка 2439](symbols-1197.md#sym-1196234) · [строка 2455](symbols-1197.md#sym-1196235)

<a id="sym-1217836"></a>

## FLinuxPlatformMisc::PlatformInit

Source/Runtime/Core/Public/Linux/LinuxPlatformMisc.h, строка 17 · prototype

```
void FLinuxPlatformMisc::PlatformInit()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196659)

<a id="sym-1217837"></a>

## FLinuxPlatformMisc::PlatformTearDown

Source/Runtime/Core/Public/Linux/LinuxPlatformMisc.h, строка 18 · prototype

```
void FLinuxPlatformMisc::PlatformTearDown()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196660)

<a id="sym-1217838"></a>

## FLinuxPlatformMisc::GetNetworkConnectionType

Source/Runtime/Core/Public/Linux/LinuxPlatformMisc.h, строка 23 · prototype

```
ENetworkConnectionType FLinuxPlatformMisc::GetNetworkConnectionType()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196661)

Комментарий исходника

```
Returns the current network connection type by checking non-loopback interfaces via getifaddrs().
```

<a id="sym-1217839"></a>

## FLinuxPlatformMisc::CheckNetworkConnectionEvents

Source/Runtime/Core/Public/Linux/LinuxPlatformMisc.h, строка 29 · prototype

```
void FLinuxPlatformMisc::CheckNetworkConnectionEvents()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196664)

Комментарий исходника

```
Checks the netlink socket for pending network change events and updates
connection status if a change occurred. Should be called from PumpMessages().
```

<a id="sym-1217840"></a>

## FLinuxPlatformMisc::StartNetworkConnectionMonitoring

Source/Runtime/Core/Public/Linux/LinuxPlatformMisc.h, строка 33 · prototype

```
void FLinuxPlatformMisc::StartNetworkConnectionMonitoring()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196662)

Комментарий исходника

```
Creates a NETLINK_ROUTE socket to listen for interface and address changes.
```

<a id="sym-1217841"></a>

## FLinuxPlatformMisc::StopNetworkConnectionMonitoring

Source/Runtime/Core/Public/Linux/LinuxPlatformMisc.h, строка 36 · prototype

```
void FLinuxPlatformMisc::StopNetworkConnectionMonitoring()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196663)

Комментарий исходника

```
Closes the netlink socket.
```

<a id="sym-1217842"></a>

## FLinuxPlatformProcess::BaseDir

Source/Runtime/Core/Public/Linux/LinuxPlatformProcess.h, строка 17 · prototype

```
const TCHAR * FLinuxPlatformProcess::BaseDir()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196665)

<a id="sym-1217843"></a>

## FLinuxPlatformProcess::GetBinariesSubdirectory

Source/Runtime/Core/Public/Linux/LinuxPlatformProcess.h, строка 18 · prototype

```
const TCHAR * FLinuxPlatformProcess::GetBinariesSubdirectory()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196666)

<a id="sym-1217844"></a>

## FLinuxPlatformProcess::WaitAndFork

Source/Runtime/Core/Public/Linux/LinuxPlatformProcess.h, строка 19 · prototype

```
EWaitAndForkResult FLinuxPlatformProcess::WaitAndFork()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196667)

<a id="sym-1217845"></a>

## FLinuxPlatformProperties::HasEditorOnlyData

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 23 · function

```
UE_FORCEINLINE_HINT bool FLinuxPlatformProperties::HasEditorOnlyData()
```

AST · строки 23–26

```
25 Возвращает HAS_EDITOR_DATA
```

<a id="sym-1217846"></a>

## FLinuxPlatformProperties::IniPlatformName

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 28 · function

```
UE_FORCEINLINE_HINT const char * FLinuxPlatformProperties::IniPlatformName()
```

AST · строки 28–31

```
30 Возвращает IS_ARM64 ? "LinuxArm64" : "Linux"
```

<a id="sym-1217847"></a>

## FLinuxPlatformProperties::GetRuntimeSettingsClassName

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 33 · function

```
UE_FORCEINLINE_HINT const TCHAR * FLinuxPlatformProperties::GetRuntimeSettingsClassName()
```

Возвращает результат TEXT с аргументами "/Script/LinuxTargetPlatform.LinuxTargetSettings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает TEXT("/Script/LinuxTargetPlatform.LinuxTargetSettings")
```

<a id="sym-1217848"></a>

## FLinuxPlatformProperties::IsGameOnly

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 38 · function

```
UE_FORCEINLINE_HINT bool FLinuxPlatformProperties::IsGameOnly()
```

AST · строки 38–41

```
40 Возвращает UE_GAME
```

<a id="sym-1217849"></a>

## FLinuxPlatformProperties::IsServerOnly

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 43 · function

```
UE_FORCEINLINE_HINT bool FLinuxPlatformProperties::IsServerOnly()
```

AST · строки 43–46

```
45 Возвращает IS_DEDICATED_SERVER
```

<a id="sym-1217850"></a>

## FLinuxPlatformProperties::IsClientOnly

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 48 · function

```
UE_FORCEINLINE_HINT bool FLinuxPlatformProperties::IsClientOnly()
```

AST · строки 48–51

```
50 Возвращает IS_CLIENT_ONLY
```

<a id="sym-1217851"></a>

## FLinuxPlatformProperties::IsArm64

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 53 · function

```
UE_FORCEINLINE_HINT bool FLinuxPlatformProperties::IsArm64()
```

AST · строки 53–56

```
55 Возвращает IS_ARM64
```

<a id="sym-1217852"></a>

## FLinuxPlatformProperties::PlatformName

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 58 · function

```
const char * FLinuxPlatformProperties::PlatformName()
```

AST · строки 58–76

```
60 Если (IS_DEDICATED_SERVER)
62   Возвращает IS_ARM64 ? "LinuxArm64Server" : "LinuxServer"
65 Если (HAS_EDITOR_DATA)
67   Возвращает "LinuxEditor"
70 Если (IS_CLIENT_ONLY)
72   Возвращает IS_ARM64 ? "LinuxArm64Client" : "LinuxClient"
75 Возвращает IS_ARM64 ? "LinuxArm64" : "Linux"
```

<a id="sym-1217853"></a>

## FLinuxPlatformProperties::RequiresCookedData

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 78 · function

```
UE_FORCEINLINE_HINT bool FLinuxPlatformProperties::RequiresCookedData()
```

Возвращает результат применения оператора ! к HAS_EDITOR_DATA.

AST · строки 78–81

```
80 Возвращает !HAS_EDITOR_DATA
```

<a id="sym-1217854"></a>

## FLinuxPlatformProperties::HasSecurePackageFormat

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 83 · function

```
UE_FORCEINLINE_HINT bool FLinuxPlatformProperties::HasSecurePackageFormat()
```

AST · строки 83–86

```
85 Возвращает IS_DEDICATED_SERVER
```

<a id="sym-1217855"></a>

## FLinuxPlatformProperties::RequiresUserCredentials

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 88 · function

```
UE_FORCEINLINE_HINT bool FLinuxPlatformProperties::RequiresUserCredentials()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–91

```
90 Возвращает true
```

<a id="sym-1217856"></a>

## FLinuxPlatformProperties::SupportsAutoSDK

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 93 · function

```
bool FLinuxPlatformProperties::SupportsAutoSDK()
```

AST · строки 93–101

```
96 Ветка препроцессора — #if PLATFORM_WINDOWS
97   Возвращает true
98   Ветка препроцессора — #else
99     Возвращает false
```

<a id="sym-1217857"></a>

## FLinuxPlatformProperties::SupportsMultipleGameInstances

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 103 · function

```
UE_FORCEINLINE_HINT bool FLinuxPlatformProperties::SupportsMultipleGameInstances()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–106

```
105 Возвращает true
```

<a id="sym-1217858"></a>

## FLinuxPlatformProperties::HasFixedResolution

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 108 · function

```
UE_FORCEINLINE_HINT bool FLinuxPlatformProperties::HasFixedResolution()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 108–111

```
110 Возвращает false
```

<a id="sym-1217859"></a>

## FLinuxPlatformProperties::SupportsWindowedMode

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 113 · function

```
UE_FORCEINLINE_HINT bool FLinuxPlatformProperties::SupportsWindowedMode()
```

Возвращает результат применения оператора ! к IS_DEDICATED_SERVER.

AST · строки 113–116

```
115 Возвращает !IS_DEDICATED_SERVER
```

<a id="sym-1217860"></a>

## FLinuxPlatformProperties::AllowsFramerateSmoothing

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 118 · function

```
UE_FORCEINLINE_HINT bool FLinuxPlatformProperties::AllowsFramerateSmoothing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 118–121

```
120 Возвращает true
```

<a id="sym-1217861"></a>

## FLinuxPlatformProperties::SupportsRayTracing

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 123 · function

```
UE_FORCEINLINE_HINT bool FLinuxPlatformProperties::SupportsRayTracing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 123–126

```
125 Возвращает true
```

<a id="sym-1217862"></a>

## FLinuxPlatformProperties::SupportsQuit

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 128 · function

```
UE_FORCEINLINE_HINT bool FLinuxPlatformProperties::SupportsQuit()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 128–131

```
130 Возвращает true
```

<a id="sym-1217863"></a>

## FLinuxPlatformProperties::GetVariantPriority

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 133 · function

```
float FLinuxPlatformProperties::GetVariantPriority()
```

AST · строки 133–151

```
135 Если (IS_DEDICATED_SERVER)
137   Возвращает 0.0f
140 Если (HAS_EDITOR_DATA)
142   Возвращает 0.0f
145 Если (IS_CLIENT_ONLY)
147   Возвращает 0.0f
150 Возвращает 1.0f
```

<a id="sym-1217864"></a>

## FLinuxPlatformProperties::AllowsCallStackDumpDuringAssert

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 153 · function

```
UE_FORCEINLINE_HINT bool FLinuxPlatformProperties::AllowsCallStackDumpDuringAssert()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 153–156

```
155 Возвращает true
```

<a id="sym-1217865"></a>

## FLinuxPlatformProperties::SupportsAudioStreaming

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 158 · function

```
UE_FORCEINLINE_HINT bool FLinuxPlatformProperties::SupportsAudioStreaming()
```

AST · строки 158–161

```
160 Возвращает !IsServerOnly()
```

<a id="sym-1217866"></a>

## FLinuxPlatformProperties::GetMemoryMappingAlignment

Source/Runtime/Core/Public/Linux/LinuxPlatformProperties.h, строка 163 · function

```
UE_FORCEINLINE_HINT int64 FLinuxPlatformProperties::GetMemoryMappingAlignment()
```

AST · строки 163–166

```
165 Возвращает 4096
```

<a id="sym-1217867"></a>

## IMessageLog::~IMessageLog

Source/Runtime/Core/Public/Logging/IMessageLog.h, строка 21 · prototype

```
IMessageLog::~IMessageLog()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1217868"></a>

## IMessageLog::AddMessage

Source/Runtime/Core/Public/Logging/IMessageLog.h, строка 29 · prototype

```
void IMessageLog::AddMessage(const TSharedRef<class FTokenizedMessage> & NewMessage,bool bMirrorToOutputLog=true)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217869"></a>

## IMessageLog::AddMessages

Source/Runtime/Core/Public/Logging/IMessageLog.h, строка 37 · prototype

```
void IMessageLog::AddMessages(const TArray<TSharedRef<class FTokenizedMessage>> & NewMessages,bool bMirrorToOutputLog=true)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217870"></a>

## IMessageLog::NewPage

Source/Runtime/Core/Public/Logging/IMessageLog.h, строка 45 · prototype

```
void IMessageLog::NewPage(const FText & Title)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217871"></a>

## IMessageLog::SetCurrentPage

Source/Runtime/Core/Public/Logging/IMessageLog.h, строка 51 · prototype

```
void IMessageLog::SetCurrentPage(const FText & Title)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217872"></a>

## IMessageLog::SetCurrentPage

Source/Runtime/Core/Public/Logging/IMessageLog.h, строка 57 · prototype

```
void IMessageLog::SetCurrentPage(const uint32 InOldPageIndex)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217873"></a>

## IMessageLog::NotifyIfAnyMessages

Source/Runtime/Core/Public/Logging/IMessageLog.h, строка 67 · prototype

```
void IMessageLog::NotifyIfAnyMessages(const FText & Message,EMessageSeverity::Type SeverityFilter=EMessageSeverity::Info,bool bForce=false)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217874"></a>

## IMessageLog::Open

Source/Runtime/Core/Public/Logging/IMessageLog.h, строка 72 · prototype

```
void IMessageLog::Open()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217875"></a>

## IMessageLog::NumMessages

Source/Runtime/Core/Public/Logging/IMessageLog.h, строка 81 · prototype

```
int32 IMessageLog::NumMessages(EMessageSeverity::Type SeverityFilter)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217876"></a>

## FLogCategoryBase::FLogCategoryBase

Source/Runtime/Core/Public/Logging/LogCategory.h, строка 30 · prototype

```
UE_API FLogCategoryBase::FLogCategoryBase(const FLogCategoryName & CategoryName,ELogVerbosity::Type DefaultVerbosity,ELogVerbosity::Type CompileTimeVerbosity)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196681)

Комментарий исходника

```
Constructor, registers with the log suppression system and sets up the default values.

@param CategoryName           Name of the category.
@param DefaultVerbosity       Default verbosity used to filter this category at runtime.
@param CompileTimeVerbosity   Verbosity used to filter this category at compile time.
```

<a id="sym-1217877"></a>

## FLogCategoryBase::FLogCategoryBase

Source/Runtime/Core/Public/Logging/LogCategory.h, строка 39 · prototype

```
UE_API FLogCategoryBase::FLogCategoryBase(const TCHAR * CategoryName,ELogVerbosity::Type DefaultVerbosity,ELogVerbosity::Type CompileTimeVerbosity)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196682)

Комментарий исходника

```
Constructor, registers with the log suppression system and sets up the default values.

@param CategoryName           Name of the category.
@param DefaultVerbosity       Default verbosity used to filter this category at runtime.
@param CompileTimeVerbosity   Verbosity used to filter this category at compile time.
```

<a id="sym-1217878"></a>

## FLogCategoryBase::~FLogCategoryBase

Source/Runtime/Core/Public/Logging/LogCategory.h, строка 42 · prototype

```
UE_API FLogCategoryBase::~FLogCategoryBase()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196683)

Комментарий исходника

```
Destructor, unregisters from the log suppression system.
```

<a id="sym-1217879"></a>

## FLogCategoryBase::IsSuppressed

Source/Runtime/Core/Public/Logging/LogCategory.h, строка 45 · function

```
UE_FORCEINLINE_HINT bool FLogCategoryBase::IsSuppressed(ELogVerbosity::Type VerbosityLevel) const
```

AST · строки 45–48

```
47 Возвращает !((VerbosityLevel & ELogVerbosity::VerbosityMask) <= Verbosity)
```

<a id="sym-1217880"></a>

## FLogCategoryBase::PostTrigger

Source/Runtime/Core/Public/Logging/LogCategory.h, строка 51 · prototype

```
UE_API void FLogCategoryBase::PostTrigger(ELogVerbosity::Type VerbosityLevel)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196686)

Комментарий исходника

```
Called just after a logging statement being allow to print. Checks a few things and maybe breaks into the debugger.
```

<a id="sym-1217881"></a>

## FLogCategoryBase::GetCategoryName

Source/Runtime/Core/Public/Logging/LogCategory.h, строка 53 · function

```
const FLogCategoryName & FLogCategoryBase::GetCategoryName() const
```

Границы Ctags · строки 53–53

```
53 Возвращает CategoryName
```

<a id="sym-1217882"></a>

## FLogCategoryBase::GetVerbosity

Source/Runtime/Core/Public/Logging/LogCategory.h, строка 56 · function

```
ELogVerbosity::Type FLogCategoryBase::GetVerbosity() const
```

AST · строки 56–56

```
56 Возвращает (ELogVerbosity::Type)Verbosity
```

<a id="sym-1217883"></a>

## FLogCategoryBase::SetVerbosity

Source/Runtime/Core/Public/Logging/LogCategory.h, строка 59 · prototype

```
UE_API void FLogCategoryBase::SetVerbosity(ELogVerbosity::Type Verbosity)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196684)

Комментарий исходника

```
Sets up the working verbosity and clamps to the compile time verbosity.
```

<a id="sym-1217884"></a>

## FLogCategoryBase::GetCompileTimeVerbosity

Source/Runtime/Core/Public/Logging/LogCategory.h, строка 62 · function

```
ELogVerbosity::Type FLogCategoryBase::GetCompileTimeVerbosity() const
```

AST · строки 62–62

```
62 Возвращает CompileTimeVerbosity
```

<a id="sym-1217885"></a>

## FLogCategoryBase::ResetFromDefault

Source/Runtime/Core/Public/Logging/LogCategory.h, строка 69 · prototype

```
void FLogCategoryBase::ResetFromDefault()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196685)

Комментарий исходника

```
Internal call to set up the working verbosity from the boot time default.
```

<a id="sym-1217886"></a>

## FLogCategory::GetCompileTimeVerbosity

Source/Runtime/Core/Public/Logging/LogCategory.h, строка 93 · function

```
ELogVerbosity::Type FLogCategory::GetCompileTimeVerbosity() const
```

AST · строки 93–93

```
93 Возвращает CompileTimeVerbosity
```

<a id="sym-1217887"></a>

## FLogCategory::FLogCategory

Source/Runtime/Core/Public/Logging/LogCategory.h, строка 95 · function

```
UE_FORCEINLINE_HINT FLogCategory::FLogCategory(const FLogCategoryName & InCategoryName)
```

Границы Ctags · строки 95–98

```
97 Пустое тело функции.
```

<a id="sym-1217888"></a>

## FLogCategory::FLogCategory

Source/Runtime/Core/Public/Logging/LogCategory.h, строка 100 · function

```
UE_FORCEINLINE_HINT FLogCategory::FLogCategory(const TCHAR * InCategoryName)
```

Границы Ctags · строки 100–103

```
102 Пустое тело функции.
```

<a id="sym-1217889"></a>

## FMsg::SendNotificationString

Source/Runtime/Core/Public/Logging/LogMacros.h, строка 48 · prototype

```
void FMsg::SendNotificationString(const TCHAR * Message)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196695)

Комментарий исходника

```
Sends a message to a remote tool.
```

<a id="sym-1217890"></a>

## FMsg::SendNotificationStringf

Source/Runtime/Core/Public/Logging/LogMacros.h, строка 52 · function

```
void FMsg::SendNotificationStringf(const FmtType & Fmt,Types...Args)
```

AST · строки 52–58

```
54 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a const TCHAR array.");
55 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FMsg::SendNotificationStringf");
57 Вызывает SendNotificationStringfImpl((const TCHAR*)Fmt, Args...)
```

<a id="sym-1217891"></a>

## FMsg::Logf

Source/Runtime/Core/Public/Logging/LogMacros.h, строка 62 · function

```
void FMsg::Logf(const ANSICHAR * File,int32 Line,const FLogCategoryName & Category,ELogVerbosity::Type Verbosity,const FmtType & Fmt,Types...Args)
```

AST · строки 62–68

```
64 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a const TCHAR array.");
65 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FMsg::Logf");
67 Вызывает LogfImpl(File, Line, Category, Verbosity, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1217892"></a>

## FMsg::Logf_Internal

Source/Runtime/Core/Public/Logging/LogMacros.h, строка 72 · function

```
void FMsg::Logf_Internal(const ANSICHAR * File,int32 Line,const FLogCategoryName & Category,ELogVerbosity::Type Verbosity,const FmtType & Fmt,Types...Args)
```

AST · строки 72–78

```
74 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a const TCHAR array.");
75 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FMsg::Logf_Internal");
77 Вызывает Logf_InternalImpl(File, Line, Category, Verbosity, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1217893"></a>

## FMsg::LogV

Source/Runtime/Core/Public/Logging/LogMacros.h, строка 80 · prototype

```
void FMsg::LogV(const ANSICHAR * File,int32 Line,const FLogCategoryName & Category,ELogVerbosity::Type Verbosity,const TCHAR * Fmt,va_list Args)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196692)

<a id="sym-1217894"></a>

## FMsg::LogfImplV

Source/Runtime/Core/Public/Logging/LogMacros.h, строка 83 · prototype

```
void VARARGS FMsg::LogfImplV(const ANSICHAR * File,int32 Line,const FLogCategoryName & Category,ELogVerbosity::Type Verbosity,void * ReturnAddress,const TCHAR * Fmt,va_list Args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 62](symbols-1197.md#sym-1196691)

<a id="sym-1217895"></a>

## FMsg::LogfImpl

Source/Runtime/Core/Public/Logging/LogMacros.h, строка 84 · prototype

```
void VARARGS FMsg::LogfImpl(const ANSICHAR * File,int32 Line,const FLogCategoryName & Category,ELogVerbosity::Type Verbosity,const TCHAR * Fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 67](symbols-1218.md#sym-1217891)

<a id="sym-1217896"></a>

## FMsg::Logf_InternalImpl

Source/Runtime/Core/Public/Logging/LogMacros.h, строка 85 · prototype

```
void VARARGS FMsg::Logf_InternalImpl(const ANSICHAR * File,int32 Line,const FLogCategoryName & Category,ELogVerbosity::Type Verbosity,const TCHAR * Fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 77](symbols-1218.md#sym-1217892)

<a id="sym-1217897"></a>

## FMsg::SendNotificationStringfImpl

Source/Runtime/Core/Public/Logging/LogMacros.h, строка 86 · prototype

```
void VARARGS FMsg::SendNotificationStringfImpl(const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196694)

<a id="sym-1217898"></a>

## UE::Logging::Private::TStaticBasicLogRecord::TStaticBasicLogRecord

Source/Runtime/Core/Public/Logging/LogMacros.h, строка 142 · function

```
UE::Logging::Private::TStaticBasicLogRecord::TStaticBasicLogRecord(const FormatCharType * InFormat,const ANSICHAR * InFile,int32 InLine,FStaticBasicLogDynamicData * InDynamicData)
```

AST · строки 142–156

```
147 Инициализирует — : Format(InFormat) #if UE_LOG_INCLUDE_SOURCE_LOCATION , File(InFile) , Line(InLine) #endif #if LOGTRACE_ENABLED , DynamicData(*InDynamicData)
155 Пустое тело функции.
```

<a id="sym-1217899"></a>

## UE::Logging::Private::TStaticBasicLogRecord::operator &

Source/Runtime/Core/Public/Logging/LogMacros.h, строка 161 · prototype

```
TStaticBasicLogRecord * UE::Logging::Private::TStaticBasicLogRecord::operator &() const
```

Явное объявление · строки 161–161

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1217900"></a>

## UE::Logging::Private::BasicLog

Source/Runtime/Core/Public/Logging/LogMacros.h, строка 176 · prototype

```
void UE::Logging::Private::BasicLog(TStaticBasicLogRecordParam<FormatCharType> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217901"></a>

## UE::Logging::Private::BasicFatalLog

Source/Runtime/Core/Public/Logging/LogMacros.h, строка 178 · prototype

```
void UE::Logging::Private::BasicFatalLog(TStaticBasicLogRecordParam<FormatCharType> Log,const FLogCategoryBase * Category,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217902"></a>

## UE::Logging::Private::BasicFatalLogWithProgramCounter

Source/Runtime/Core/Public/Logging/LogMacros.h, строка 180 · prototype

```
void UE::Logging::Private::BasicFatalLogWithProgramCounter(TStaticBasicLogRecordParam<FormatCharType> Log,const FLogCategoryBase * Category,void * ProgramCounter,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 316](symbols-1189.md#sym-1188726)

<a id="sym-1217903"></a>

## UEAsserts_Private::IsLogActive

Source/Runtime/Core/Public/Logging/LogMacros.h, строка 243 · function

```
UE_FORCEINLINE_HINT bool UEAsserts_Private::IsLogActive(const CategoryType & Category)
```

AST · строки 243–254

```
245 Если (((VerbosityToCheck & ELogVerbosity::VerbosityMask) <= CategoryType::CompileTimeVerbosity && (VerbosityToCheck & ELogVerbosity::VerbosityMask) <= ELogVerbosity::COMPILED_IN_MINIMUM_VERBOSITY))
248   Возвращает !Category.IsSuppressed((ELogVerbosity::Type)VerbosityToCheck)
250 Иначе
252   Возвращает false
```

<a id="sym-1217904"></a>

## UEAsserts_Private::InternalLogNANDiagnosticMessage

Source/Runtime/Core/Public/Logging/LogMacros.h, строка 404 · prototype

```
void VARARGS UEAsserts_Private::InternalLogNANDiagnosticMessage(const TCHAR * FormattedMsg,...)
```

[Разбор связанной реализации](symbols-1200.md#sym-1199290)

<a id="sym-1217905"></a>

## FLogScopedCategoryAndVerbosityOverride::FOverride::FOverride

Source/Runtime/Core/Public/Logging/LogScopedCategoryAndVerbosityOverride.h, строка 22 · function

```
FLogScopedCategoryAndVerbosityOverride::FOverride::FOverride()
```

AST · строки 22–25

```
23 Инициализирует — : Verbosity(ELogVerbosity::Log)
24 Пустое тело функции.
```

<a id="sym-1217906"></a>

## FLogScopedCategoryAndVerbosityOverride::FOverride::FOverride

Source/Runtime/Core/Public/Logging/LogScopedCategoryAndVerbosityOverride.h, строка 26 · function

```
FLogScopedCategoryAndVerbosityOverride::FOverride::FOverride(FName InCategory,ELogVerbosity::Type InVerbosity)
```

AST · строки 26–30

```
27 Инициализирует — : Verbosity(InVerbosity) , Category(InCategory)
29 Пустое тело функции.
```

<a id="sym-1217907"></a>

## FLogScopedCategoryAndVerbosityOverride::FOverride::operator =

Source/Runtime/Core/Public/Logging/LogScopedCategoryAndVerbosityOverride.h, строка 31 · function

```
void FLogScopedCategoryAndVerbosityOverride::FOverride::operator =(const FOverride & Other)
```

AST · строки 31–35

```
33 Записывает в Verbosity значение Other.Verbosity
34 Записывает в Category значение Other.Category
```

<a id="sym-1217908"></a>

## FLogScopedCategoryAndVerbosityOverride::FLogScopedCategoryAndVerbosityOverride

Source/Runtime/Core/Public/Logging/LogScopedCategoryAndVerbosityOverride.h, строка 42 · prototype

```
FLogScopedCategoryAndVerbosityOverride::FLogScopedCategoryAndVerbosityOverride(FName Category,ELogVerbosity::Type Verbosity)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196696)

Комментарий исходника

```
Back up the existing category and verbosity pair, then sets them.
```

<a id="sym-1217909"></a>

## FLogScopedCategoryAndVerbosityOverride::~FLogScopedCategoryAndVerbosityOverride

Source/Runtime/Core/Public/Logging/LogScopedCategoryAndVerbosityOverride.h, строка 45 · prototype

```
FLogScopedCategoryAndVerbosityOverride::~FLogScopedCategoryAndVerbosityOverride()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196697)

Комментарий исходника

```
Restore the category and verbosity overrides to the previous value.
```

<a id="sym-1217910"></a>

## FLogScopedCategoryAndVerbosityOverride::GetTLSCurrent

Source/Runtime/Core/Public/Logging/LogScopedCategoryAndVerbosityOverride.h, строка 48 · prototype

```
FOverride * FLogScopedCategoryAndVerbosityOverride::GetTLSCurrent()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196699)

Комментарий исходника

```
Manages a TLS slot with the current overrides for category and verbosity. *
```

<a id="sym-1217911"></a>

## FLogScopedVerbosityOverride::FLogScopedVerbosityOverride

Source/Runtime/Core/Public/Logging/LogScopedVerbosityOverride.h, строка 28 · prototype

```
FLogScopedVerbosityOverride::FLogScopedVerbosityOverride(FLogCategoryBase * Category,ELogVerbosity::Type Verbosity)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196700)

Комментарий исходника

```
Back up the existing verbosity for the category then sets new verbosity.
```

<a id="sym-1217912"></a>

## FLogScopedVerbosityOverride::~FLogScopedVerbosityOverride

Source/Runtime/Core/Public/Logging/LogScopedVerbosityOverride.h, строка 31 · prototype

```
FLogScopedVerbosityOverride::~FLogScopedVerbosityOverride()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196701)

Комментарий исходника

```
Restore the verbosity overrides for the category to the previous value.
```

<a id="sym-1217913"></a>

## FLogScopedVerbosityOverride::FLogScopedVerbosityOverride

Source/Runtime/Core/Public/Logging/LogScopedVerbosityOverride.h, строка 34 · prototype

```
FLogScopedVerbosityOverride::FLogScopedVerbosityOverride(const FLogScopedVerbosityOverride &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1217914"></a>

## FLogScopedVerbosityOverride::operator =

Source/Runtime/Core/Public/Logging/LogScopedVerbosityOverride.h, строка 35 · prototype

```
FLogScopedVerbosityOverride & FLogScopedVerbosityOverride::operator =(const FLogScopedVerbosityOverride &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1217915"></a>

## FLogSuppressionInterface::Get

Source/Runtime/Core/Public/Logging/LogSuppressionInterface.h, строка 16 · prototype

```
FLogSuppressionInterface & FLogSuppressionInterface::Get()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196717)

Комментарий исходника

```
Singleton, returns a reference the global log suppression implementation. *
```

<a id="sym-1217916"></a>

## FLogSuppressionInterface::TryGet

Source/Runtime/Core/Public/Logging/LogSuppressionInterface.h, строка 18 · prototype

```
FLogSuppressionInterface * FLogSuppressionInterface::TryGet()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196718)

Комментарий исходника

```
Returns null after TearDown() has been called
```

<a id="sym-1217917"></a>

## FLogSuppressionInterface::TearDown

Source/Runtime/Core/Public/Logging/LogSuppressionInterface.h, строка 19 · prototype

```
void FLogSuppressionInterface::TearDown()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196719)

<a id="sym-1217918"></a>

## FLogSuppressionInterface::AssociateSuppress

Source/Runtime/Core/Public/Logging/LogSuppressionInterface.h, строка 22 · prototype

```
void FLogSuppressionInterface::AssociateSuppress(struct FLogCategoryBase * Destination)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217919"></a>

## FLogSuppressionInterface::DisassociateSuppress

Source/Runtime/Core/Public/Logging/LogSuppressionInterface.h, строка 24 · prototype

```
void FLogSuppressionInterface::DisassociateSuppress(struct FLogCategoryBase * Destination)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217920"></a>

## FLogSuppressionInterface::ProcessConfigAndCommandLine

Source/Runtime/Core/Public/Logging/LogSuppressionInterface.h, строка 26 · prototype

```
void FLogSuppressionInterface::ProcessConfigAndCommandLine()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1217921"></a>

## FLogTrace::OutputLogCategory

Source/Runtime/Core/Public/Logging/LogTrace.h, строка 37 · prototype

```
void FLogTrace::OutputLogCategory(const FLogCategoryBase * Category,const TCHAR * Name,ELogVerbosity::Type DefaultVerbosity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217922"></a>

## FLogTrace::OutputLogMessageSpec

Source/Runtime/Core/Public/Logging/LogTrace.h, строка 38 · prototype

```
void FLogTrace::OutputLogMessageSpec(const void * LogPoint,const FLogCategoryBase * Category,ELogVerbosity::Type Verbosity,const ANSICHAR * File,int32 Line,const TCHAR * Format)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196721)

<a id="sym-1217923"></a>

## FLogTrace::OutputLogMessageSimple

Source/Runtime/Core/Public/Logging/LogTrace.h, строка 39 · prototype

```
void FLogTrace::OutputLogMessageSimple(const void * LogPoint,const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196724)

<a id="sym-1217924"></a>

## FLogTrace::OutputLogMessage

Source/Runtime/Core/Public/Logging/LogTrace.h, строка 42 · function

```
FORCENOINLINE void FLogTrace::OutputLogMessage(const void * LogPoint,Types...FormatArgs)
```

AST · строки 42–52

```
45 Объявляет — FFormatArgsTrace::TBufferWithOverflow<1600> Buffer;
46 Объявляет — const int32 FormatArgsSize = FFormatArgsTrace::EncodeArgumentsWithArray(Buffer, FormatArgs...);
47 Объявляет — const uint8* FormatArgsBuffer = Buffer.GetData();
48 Если (FormatArgsSize && FormatArgsSize < INT32_MAX)
50   Вызывает OutputLogMessageInternal(LogPoint, FormatArgsSize, FormatArgsBuffer)
```

<a id="sym-1217925"></a>

## FLogTrace::OutputLogMessageInternal

Source/Runtime/Core/Public/Logging/LogTrace.h, строка 55 · prototype

```
void FLogTrace::OutputLogMessageInternal(const void * LogPoint,int32 EncodedFormatArgsSize,const uint8 * EncodedFormatArgs)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196722)

<a id="sym-1217926"></a>

## ToString

Source/Runtime/Core/Public/Logging/LogVerbosity.h, строка 72 · prototype

```
const TCHAR * ToString(ELogVerbosity::Type Verbosity)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196725)

Комментарий исходника

```
Converts verbosity to a string
@param Verbosity verbosity enum
@returns String representation of the verbosity enum
```

<a id="sym-1217927"></a>

## ParseLogVerbosityFromString

Source/Runtime/Core/Public/Logging/LogVerbosity.h, строка 79 · prototype

```
ELogVerbosity::Type ParseLogVerbosityFromString(const FString & VerbosityString)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196726)

Комментарий исходника

```
Converts a string to verbosity 
@param VerbosityString verbosity in string form (e.g., "Log", "Display", or "Fatal")
@returns Parsed verbosity from the string (or Log if the string was invalid)
```

<a id="sym-1217928"></a>

## FMessageLog::FMessageLog

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 27 · prototype

```
FMessageLog::FMessageLog(const FName & InLogName)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196740)

Комментарий исходника

```
Constructor
@param	InLogName	the name of the log to use
```

<a id="sym-1217929"></a>

## FMessageLog::~FMessageLog

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 33 · prototype

```
FMessageLog::~FMessageLog()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196741)

Комментарий исходника

```
Destructor
When this object goes out of scope, its buffered messages will be flushed.
```

<a id="sym-1217930"></a>

## FMessageLog::Flush

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 36 · prototype

```
void FMessageLog::Flush()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196755)

Комментарий исходника

```
Send the currently buffered messages to the log & clear the buffer
```

<a id="sym-1217931"></a>

## FMessageLog::AddMessage

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 43 · prototype

```
const TSharedRef<FTokenizedMessage> & FMessageLog::AddMessage(const TSharedRef<FTokenizedMessage> & InMessage)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196742)

Комментарий исходника

```
Add a message to the log.
@param	InMessage	The message to add
@return The message for chaining calls
```

<a id="sym-1217932"></a>

## FMessageLog::AddMessages

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 49 · prototype

```
void FMessageLog::AddMessages(const TArray<TSharedRef<FTokenizedMessage>> & InMessages)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196743)

Комментарий исходника

```
Add an array of messages to the message log
@param	InMessages	The messages to add
```

<a id="sym-1217933"></a>

## FMessageLog::Message

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 58 · prototype

```
TSharedRef<FTokenizedMessage> FMessageLog::Message(EMessageSeverity::Type InSeverity,const FText & InMessage=FText ())
```

[Разбор связанной реализации](symbols-1197.md#sym-1196744)

Комментарий исходника

```
Helper functions to allow easy adding of messages to the log. Each one will add a token
for the severity (if valid) and the textual message (if any). Messages are buffered.
@param	InSeverity	The severity of the message
@param	InMessage	The message to use
@return the message for chaining calls.
```

<a id="sym-1217934"></a>

## FMessageLog::Error

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 59 · prototype

```
TSharedRef<FTokenizedMessage> FMessageLog::Error(const FText & InMessage=FText ())
```

[Разбор связанной реализации](symbols-1197.md#sym-1196745)

<a id="sym-1217935"></a>

## FMessageLog::PerformanceWarning

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 60 · prototype

```
TSharedRef<FTokenizedMessage> FMessageLog::PerformanceWarning(const FText & InMessage=FText ())
```

[Разбор связанной реализации](symbols-1197.md#sym-1196746)

<a id="sym-1217936"></a>

## FMessageLog::Warning

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 61 · prototype

```
TSharedRef<FTokenizedMessage> FMessageLog::Warning(const FText & InMessage=FText ())
```

[Разбор связанной реализации](symbols-1197.md#sym-1196747)

<a id="sym-1217937"></a>

## FMessageLog::Info

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 62 · prototype

```
TSharedRef<FTokenizedMessage> FMessageLog::Info(const FText & InMessage=FText ())
```

[Разбор связанной реализации](symbols-1197.md#sym-1196748)

<a id="sym-1217938"></a>

## FMessageLog::NumMessages

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 71 · prototype

```
int32 FMessageLog::NumMessages(EMessageSeverity::Type InSeverityFilter=EMessageSeverity::Info)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196749)

Комментарий исходника

```
Check whether there are any messages present for this log.
If the log is paged, this will check if there are any messages on the current page.
This call will cause a flush so that the logs state is properly reflected.
@param	InSeverityFilter	Only messages of higher severity than this filter will be considered when checking.
@return The number of messages that pass our filter
```

<a id="sym-1217939"></a>

## FMessageLog::Open

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 79 · prototype

```
void FMessageLog::Open(EMessageSeverity::Type InSeverityFilter=EMessageSeverity::Info,bool bOpenEvenIfEmpty=false)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196750)

Комментарий исходника

```
Opens the log for display to the user given certain conditions.
This call will cause a flush so that the logs state is properly reflected.
@param	InSeverityFilter	Only messages of higher severity than this filter will be considered when checking.
@param	bOpenEvenIfEmpty	Override the filter & log status & force the log to open.
```

<a id="sym-1217940"></a>

## FMessageLog::Notify

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 88 · prototype

```
void FMessageLog::Notify(const FText & InMessage=FText (),EMessageSeverity::Type InSeverityFilter=EMessageSeverity::Info,bool bForce=false)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196751)

Комментарий исходника

```
Notify the user with a message if there are messages present.
This call will cause a flush so that the logs state is properly reflected.
@param	InMessage			The notification message.
@param	InSeverityFilter	Only messages of higher severity than this filter will be considered when checking.
@param	bForce				Notify anyway, even if the filters gives us no messages.
```

<a id="sym-1217941"></a>

## FMessageLog::NewPage

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 96 · prototype

```
void FMessageLog::NewPage(const FText & InLabel)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196752)

Комментарий исходника

```
Add a new page to the log.
Pages will not be created until messages are added to them, so we dont generate lots of empty pages.
This call will cause a flush so that the logs state is properly reflected.
@param	InLabel		The label for the page.
```

<a id="sym-1217942"></a>

## FMessageLog::SetCurrentPage

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 103 · prototype

```
void FMessageLog::SetCurrentPage(const FText & InLabel)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196753)

Комментарий исходника

```
Sets the current page to the one specified by the label.
This call will cause a flush so that the logs state is properly reflected.
@param	InLabel		The label for the page.
```

<a id="sym-1217943"></a>

## FMessageLog::SuppressLoggingToOutputLog

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 106 · prototype

```
FMessageLog & FMessageLog::SuppressLoggingToOutputLog(bool bShouldSuppress=true)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196754)

Комментарий исходника

```
Should we mirror message log messages from this instance to the output log during flush?
```

<a id="sym-1217944"></a>

## FMessageLog::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 112 · prototype

```
FMessageLog::DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<class IMessageLog>,FGetLog,const FName &)
```

Явное объявление · строки 112–112

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<class IMessageLog>,FGetLog,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1217945"></a>

## FMessageLog::OnGetLog

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 113 · function

```
FGetLog & FMessageLog::OnGetLog()
```

Границы Ctags · строки 113–113

```
113 Возвращает GetLog
```

<a id="sym-1217946"></a>

## FMessageLog::DECLARE_DELEGATE_OneParam

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 119 · prototype

```
FMessageLog::DECLARE_DELEGATE_OneParam(FMessageSelectionChanged,TArray<TSharedRef<FTokenizedMessage>> &)
```

Явное объявление · строки 119–119

```
Объявляет одноадресный делегат. Аргументы объявления — (FMessageSelectionChanged,TArray<TSharedRef<FTokenizedMessage>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1217947"></a>

## FMessageLog::OnMessageSelectionChanged

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 120 · function

```
FMessageSelectionChanged & FMessageLog::OnMessageSelectionChanged()
```

Границы Ctags · строки 120–120

```
120 Возвращает MessageSelectionChanged
```

<a id="sym-1217948"></a>

## FMessageLog::GetLogVerbosity

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 123 · prototype

```
ELogVerbosity::Type FMessageLog::GetLogVerbosity(EMessageSeverity::Type InSeverity)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196757)

Комментарий исходника

```
Helper function to convert message log severity to log verbosity
```

<a id="sym-1217949"></a>

## FMessageLog::GetLogColor

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 126 · prototype

```
const TCHAR * const FMessageLog::GetLogColor(EMessageSeverity::Type InSeverity)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196758)

Комментарий исходника

```
Helper function to retrieve a log color for a specified message severity
```

<a id="sym-1217950"></a>

## FMessageLog::DECLARE_DELEGATE

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 129 · prototype

```
FMessageLog::DECLARE_DELEGATE(FMultiSelectActorBegin)
```

Явное объявление · строки 129–129

```
Объявляет одноадресный делегат. Аргументы объявления — (FMultiSelectActorBegin). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1217951"></a>

## FMessageLog::OnMultiSelectActorBegin

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 130 · function

```
FMultiSelectActorBegin & FMessageLog::OnMultiSelectActorBegin()
```

Границы Ctags · строки 130–130

```
130 Возвращает MultiSelectActorBegin
```

<a id="sym-1217952"></a>

## FMessageLog::DECLARE_DELEGATE

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 132 · prototype

```
FMessageLog::DECLARE_DELEGATE(FMultiSelectActorEnd)
```

Явное объявление · строки 132–132

```
Объявляет одноадресный делегат. Аргументы объявления — (FMultiSelectActorEnd). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1217953"></a>

## FMessageLog::OnMultiSelectActorEnd

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 133 · function

```
FMultiSelectActorEnd & FMessageLog::OnMultiSelectActorEnd()
```

Границы Ctags · строки 133–133

```
133 Возвращает MultiSelectActorEnd
```

<a id="sym-1217954"></a>

## FMessageLogScopedOverride::FMessageLogScopedOverride

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 167 · prototype

```
FMessageLogScopedOverride::FMessageLogScopedOverride(const FName InLogName)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196759)

<a id="sym-1217955"></a>

## FMessageLogScopedOverride::~FMessageLogScopedOverride

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 168 · prototype

```
FMessageLogScopedOverride::~FMessageLogScopedOverride()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196760)

<a id="sym-1217956"></a>

## FMessageLogScopedOverride::UE_NONCOPYABLE

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 170 · prototype

```
FMessageLogScopedOverride::UE_NONCOPYABLE(FMessageLogScopedOverride)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1217957"></a>

## FMessageLogScopedOverride::SuppressLoggingToOutputLog

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 173 · prototype

```
FMessageLogScopedOverride & FMessageLogScopedOverride::SuppressLoggingToOutputLog(const bool bShouldSuppress=true)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196761)

Комментарий исходника

```
Should we mirror message log messages to the output log during flush?
```

<a id="sym-1217958"></a>

## FMessageLogScopedOverride::RemapMessageSeverity

Source/Runtime/Core/Public/Logging/MessageLog.h, строка 176 · prototype

```
FMessageLogScopedOverride & FMessageLogScopedOverride::RemapMessageSeverity(const EMessageSeverity::Type SrcSeverity,const EMessageSeverity::Type DestSeverity)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196762)

Комментарий исходника

```
Map category X to category Y when adding messages to this log
```

<a id="sym-1217959"></a>

## UE::FLogTime::Now

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 165 · prototype

```
UE_API FLogTime UE::FLogTime::Now()
```

[Разбор связанной реализации](symbols-1197.md#sym-1196826)

<a id="sym-1217960"></a>

## UE::FLogTime::FromUtcTime

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 166 · prototype

```
UE_API FLogTime UE::FLogTime::FromUtcTime(const FDateTime & UtcTime)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196827)

<a id="sym-1217961"></a>

## UE::FLogTime::FLogTime

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 168 · prototype

```
UE::FLogTime::FLogTime()
```

Явное объявление · строки 168–168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1217962"></a>

## UE::FLogTime::GetUtcTime

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 171 · prototype

```
UE_API FDateTime UE::FLogTime::GetUtcTime() const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196828)

Комментарий исходника

```
Returns the UTC time. 0 ticks when the time was not set.
```

<a id="sym-1217963"></a>

## UE::FLogRecord::GetCategory

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 185 · function

```
const FName & UE::FLogRecord::GetCategory() const
```

Границы Ctags · строки 185–185

```
185 Возвращает Category
```

<a id="sym-1217964"></a>

## UE::FLogRecord::SetCategory

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 186 · function

```
void UE::FLogRecord::SetCategory(const FName & InCategory)
```

Выполняет присваивание Category из InCategory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 186–186

```
186 Записывает в Category значение InCategory
```

<a id="sym-1217965"></a>

## UE::FLogRecord::GetVerbosity

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 189 · function

```
ELogVerbosity::Type UE::FLogRecord::GetVerbosity() const
```

AST · строки 189–189

```
189 Возвращает Verbosity
```

<a id="sym-1217966"></a>

## UE::FLogRecord::SetVerbosity

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 190 · function

```
void UE::FLogRecord::SetVerbosity(ELogVerbosity::Type InVerbosity)
```

Выполняет присваивание Verbosity из InVerbosity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 190–190

```
190 Записывает в Verbosity значение InVerbosity
```

<a id="sym-1217967"></a>

## UE::FLogRecord::GetTime

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 193 · function

```
const FLogTime & UE::FLogRecord::GetTime() const
```

Границы Ctags · строки 193–193

```
193 Возвращает Time
```

<a id="sym-1217968"></a>

## UE::FLogRecord::SetTime

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 194 · function

```
void UE::FLogRecord::SetTime(const FLogTime & InTime)
```

Выполняет присваивание Time из InTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 194–194

```
194 Записывает в Time значение InTime
```

<a id="sym-1217969"></a>

## UE::FLogRecord::GetFormat

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 198 · function

```
const TCHAR * UE::FLogRecord::GetFormat() const
```

AST · строки 198–198

```
198 Возвращает Format
```

<a id="sym-1217970"></a>

## UE::FLogRecord::SetFormat

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 200 · function

```
void UE::FLogRecord::SetFormat(const TCHAR * InFormat)
```

Выполняет присваивание Format из InFormat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–200

```
200 Записывает в Format значение InFormat
```

<a id="sym-1217971"></a>

## UE::FLogRecord::GetUtf8Format

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 203 · function

```
const UTF8CHAR * UE::FLogRecord::GetUtf8Format() const
```

AST · строки 203–203

```
203 Возвращает Utf8Format
```

<a id="sym-1217972"></a>

## UE::FLogRecord::SetUtf8Format

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 204 · function

```
void UE::FLogRecord::SetUtf8Format(const UTF8CHAR * InFormat)
```

Выполняет присваивание Utf8Format из InFormat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 204–204

```
204 Записывает в Utf8Format значение InFormat
```

<a id="sym-1217973"></a>

## UE::FLogRecord::GetTemplate

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 207 · function

```
const FLogTemplate * UE::FLogRecord::GetTemplate() const
```

AST · строки 207–207

```
207 Возвращает Template
```

<a id="sym-1217974"></a>

## UE::FLogRecord::SetTemplate

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 208 · function

```
void UE::FLogRecord::SetTemplate(const FLogTemplate * InTemplate)
```

Выполняет присваивание Template из InTemplate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 208–208

```
208 Записывает в Template значение InTemplate
```

<a id="sym-1217975"></a>

## UE::FLogRecord::GetFields

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 211 · function

```
const FCbObject & UE::FLogRecord::GetFields() const
```

Границы Ctags · строки 211–211

```
211 Возвращает Fields
```

<a id="sym-1217976"></a>

## UE::FLogRecord::SetFields

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 212 · function

```
void UE::FLogRecord::SetFields(FCbObject && InFields)
```

AST · строки 212–212

```
212 Записывает в Fields значение MoveTemp(InFields)
```

<a id="sym-1217977"></a>

## UE::FLogRecord::GetFile

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 215 · function

```
const ANSICHAR * UE::FLogRecord::GetFile() const
```

AST · строки 215–215

```
215 Возвращает File
```

<a id="sym-1217978"></a>

## UE::FLogRecord::SetFile

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 216 · function

```
void UE::FLogRecord::SetFile(const ANSICHAR * InFile)
```

Выполняет присваивание File из InFile. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–216

```
216 Записывает в File значение InFile
```

<a id="sym-1217979"></a>

## UE::FLogRecord::GetLine

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 219 · function

```
int32 UE::FLogRecord::GetLine() const
```

AST · строки 219–219

```
219 Возвращает Line
```

<a id="sym-1217980"></a>

## UE::FLogRecord::SetLine

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 220 · function

```
void UE::FLogRecord::SetLine(int32 InLine)
```

Выполняет присваивание Line из InLine. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 220–220

```
220 Записывает в Line значение InLine
```

<a id="sym-1217981"></a>

## UE::FLogRecord::GetTextNamespace

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 223 · function

```
const TCHAR * UE::FLogRecord::GetTextNamespace() const
```

AST · строки 223–223

```
223 Возвращает TextNamespace
```

<a id="sym-1217982"></a>

## UE::FLogRecord::SetTextNamespace

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 224 · function

```
void UE::FLogRecord::SetTextNamespace(const TCHAR * InTextNamespace)
```

Выполняет присваивание TextNamespace из InTextNamespace. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 224–224

```
224 Записывает в TextNamespace значение InTextNamespace
```

<a id="sym-1217983"></a>

## UE::FLogRecord::GetTextKey

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 227 · function

```
const TCHAR * UE::FLogRecord::GetTextKey() const
```

AST · строки 227–227

```
227 Возвращает TextKey
```

<a id="sym-1217984"></a>

## UE::FLogRecord::SetTextKey

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 228 · function

```
void UE::FLogRecord::SetTextKey(const TCHAR * InTextKey)
```

Выполняет присваивание TextKey из InTextKey. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 228–228

```
228 Записывает в TextKey значение InTextKey
```

<a id="sym-1217985"></a>

## UE::FLogRecord::FormatMessageTo

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 231 · prototype

```
UE_API void UE::FLogRecord::FormatMessageTo(FUtf8StringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196831)

Комментарий исходника

```
Formats the message using the format, template, and fields.
```

<a id="sym-1217986"></a>

## UE::FLogRecord::FormatMessageTo

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 232 · prototype

```
UE_API void UE::FLogRecord::FormatMessageTo(FWideStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196832)

<a id="sym-1217987"></a>

## UE::FLogRecord::ConvertToCommonLog

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 247 · prototype

```
UE_API void UE::FLogRecord::ConvertToCommonLog(FUtf8StringBuilderBase & OutFormat,FCbWriter & OutFields) const
```

[Разбор связанной реализации](symbols-1197.md#sym-1196833)

Комментарий исходника

```
Converts this record into a common format string and compatible fields.

The common format string uses '{{' as a literal '{' and uses as a literal '}}'.
The common format string contains no format specifiers or format argument modifiers.
The common format string uses field names matching [A-Za-z0-9_]+.

When a compatible field is an object, it will have a string field named $text containing the formatted value.
A compatible field will never be an array.

@param OutFormat   Appended with a transformed version of the format from Template.
@param OutFields   Must be within an object scope. Appended with a compatible version of Fields.
```

<a id="sym-1217988"></a>

## UE::DispatchDynamicLogRecord

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 272 · prototype

```
UE_API void UE::DispatchDynamicLogRecord(const FLogRecord & Record)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196893)

Комментарий исходника

```
Advanced function to dispatch a log record to active output devices.

Always use UE_LOGFMT or its variants when possible.
Dynamic dispatch bypasses many optimizations provided by the macros.
Anything pointed to by the record MUST remain valid until threaded logs have been flushed.
Filtering by category or verbosity is the responsibility of the caller.
Active log contexts will not be added to this record. If they are needed that is the responsibility of the caller.
```

<a id="sym-1217989"></a>

## UE::VisitLogContext

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 280 · prototype

```
UE_API void UE::VisitLogContext(TFunctionRef<void (const FCbField &)> Visitor)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196894)

Комментарий исходника

```
Advanced function to visit the log contexts for the calling thread.

Invokes the visitor once for each context, in order from the oldest context added on this thread to the newest.
If there are multiple contexts with the same name, only the newest will be visited.
```

<a id="sym-1217990"></a>

## UE::SerializeForLog

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 297 · function

```
void UE::SerializeForLog(FCbWriter & Writer,ValueType && Value)
```

AST · строки 297–300

```
299 Операция — Writer << (ValueType&&)Value
```

<a id="sym-1217991"></a>

## UE::CSerializableForLog::Requires

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 306 · prototype

```
decltype(SerializeForLog (Writer,(ValueType &&)Value)) UE::CSerializableForLog::Requires(FCbWriter & Writer,ValueType && Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1217992"></a>

## UE::CallSerializeForLog

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 313 · function

```
void UE::CallSerializeForLog(FCbWriter & Writer,ValueType && Value)
```

AST · строки 313–316

```
315 Вызывает SerializeForLog(Writer, (ValueType&&)Value)
```

<a id="sym-1217993"></a>

## SerializeForLog

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 321 · function

```
void SerializeForLog(FCbWriter & Writer,const TOptional<ValueType> & Optional)
```

AST · строки 321–329

```
323 Вызывает Writer.BeginArray()
324 Если (Optional)
326   Вызывает UE::CallSerializeForLog(Writer, Optional.GetValue())
328 Вызывает Writer.EndArray()
```

<a id="sym-1217994"></a>

## UE::Logging::Private::FStaticLogRecord::FStaticLogRecord

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 354 · function

```
UE::Logging::Private::FStaticLogRecord::FStaticLogRecord(const UTF8CHAR * InFormat,const ANSICHAR * InFile,int32 InLine,ELogVerbosity::Type InVerbosity,FStaticLogDynamicData * InDynamicData)
```

AST · строки 354–370

```
360 Инициализирует — : Format(InFormat) #if UE_LOG_INCLUDE_SOURCE_LOCATION , File(InFile) , Line(InLine) #endif , Verbosity(InVerbosity) #if LOGTRACE_ENABLED , DynamicData(*InDynamicData)
369 Пустое тело функции.
```

<a id="sym-1217995"></a>

## UE::Logging::Private::FStaticLocalizedLogRecord::FStaticLocalizedLogRecord

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 387 · function

```
UE::Logging::Private::FStaticLocalizedLogRecord::FStaticLocalizedLogRecord(const TCHAR * InTextNamespace,const TCHAR * InTextKey,const UTF8CHAR * InFormat,const ANSICHAR * InFile,int32 InLine,ELogVerbosity::Type InVerbosity,FStaticLogDynamicData * InDynamicData)
```

AST · строки 387–407

```
395 Инициализирует — : TextNamespace(InTextNamespace) , TextKey(InTextKey) , Format(InFormat) #if UE_LOG_INCLUDE_SOURCE_LOCATION , File(InFile) , Line(InLine) #endif , Verbosity(InVerbosity) #if LOGTRACE_ENABLED , DynamicData(*InDynamicData)
406 Пустое тело функции.
```

<a id="sym-1217996"></a>

## UE::Logging::Private::FLogField::Write

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 419 · function

```
void UE::Logging::Private::FLogField::Write(FCbWriter & Writer,const void * Value)
```

AST · строки 419–422

```
421 Вызывает SerializeForLog(Writer, *(const ValueType*)Value)
```

<a id="sym-1217997"></a>

## UE::Logging::Private::LogWithNoFields

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 426 · prototype

```
UE_API void UE::Logging::Private::LogWithNoFields(const FLogCategoryBase & Category,const FStaticLogRecord & Log)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196853)

<a id="sym-1217998"></a>

## UE::Logging::Private::LogWithFieldArray

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 427 · prototype

```
UE_API void UE::Logging::Private::LogWithFieldArray(const FLogCategoryBase & Category,const FStaticLogRecord & Log,const FLogField * Fields,int32 FieldCount)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1472](symbols-1197.md#sym-1196853) · [строка 1488](symbols-1197.md#sym-1196855) · [строка 497](symbols-1219.md#sym-1218010)

<a id="sym-1217999"></a>

## UE::Logging::Private::LogWithNoFields

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 428 · prototype

```
UE_API void UE::Logging::Private::LogWithNoFields(const FLogCategoryBase & Category,const FStaticLocalizedLogRecord & Log)
```

[Разбор связанной реализации](symbols-1197.md#sym-1196855)

<a id="sym-1218000"></a>

## UE::Logging::Private::LogWithFieldArray

Source/Runtime/Core/Public/Logging/StructuredLog.h, строка 429 · prototype

```
UE_API void UE::Logging::Private::LogWithFieldArray(const FLogCategoryBase & Category,const FStaticLocalizedLogRecord & Log,const FLogField * Fields,int32 FieldCount)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1472](symbols-1197.md#sym-1196853) · [строка 1488](symbols-1197.md#sym-1196855) · [строка 497](symbols-1219.md#sym-1218010)

