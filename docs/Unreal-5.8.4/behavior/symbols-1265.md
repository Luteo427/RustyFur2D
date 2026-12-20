# Записи 1264001–1265000

[По модулям](README.md) · [Предыдущий том](symbols-1264.md) · [Следующий том](symbols-1266.md)

<a id="sym-1264001"></a>

## Verse::FSession::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMSession.h, строка 40 · prototype

```
FSession & Verse::FSession::operator =(const FSession &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1264002"></a>

## Verse::FSession::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMSession.h, строка 42 · prototype

```
FSession & Verse::FSession::operator =(FSession &&)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1264003"></a>

## Verse::FSession::~FSession

Source/Runtime/CoreUObject/Public/VerseVM/VVMSession.h, строка 44 · prototype

```
Verse::FSession::~FSession()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1264004"></a>

## Verse::FSession::ResetWeakMaps

Source/Runtime/CoreUObject/Public/VerseVM/VVMSession.h, строка 46 · prototype

```
void Verse::FSession::ResetWeakMaps()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250035)

<a id="sym-1264005"></a>

## Verse::FSession::AddSessionMap

Source/Runtime/CoreUObject/Public/VerseVM/VVMSession.h, строка 48 · prototype

```
void Verse::FSession::AddSessionMap(const FMapProperty *,UObject * Container)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250037)

<a id="sym-1264006"></a>

## Verse::FSession::GetSession

Source/Runtime/CoreUObject/Public/VerseVM/VVMSession.h, строка 51 · prototype

```
FSession & Verse::FSession::GetSession()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250034)

<a id="sym-1264007"></a>

## Verse::FSession::AddSessionMap

Source/Runtime/CoreUObject/Public/VerseVM/VVMSession.h, строка 53 · prototype

```
void Verse::FSession::AddSessionMap(FRunningContext Context,VRef & SessionMap)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250038)

<a id="sym-1264008"></a>

## Verse::FSession::ConductCensus

Source/Runtime/CoreUObject/Public/VerseVM/VVMSession.h, строка 55 · prototype

```
void Verse::FSession::ConductCensus()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250039)

<a id="sym-1264009"></a>

## Verse::FSession::GetSession

Source/Runtime/CoreUObject/Public/VerseVM/VVMSession.h, строка 61 · function

```
FSession & Verse::FSession::GetSession()
```

Границы Ctags · строки 61–64

```
63 Возвращает *Session.Get()
```

<a id="sym-1264010"></a>

## Verse::VShape::VEntry::VEntry

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 67 · prototype

```
Verse::VShape::VEntry::VEntry(const VEntry & Other)
```

Комментарий исходника

```
Must have a copy/move constructor in order to be used with `TMap` as the value type.
```

<a id="sym-1264011"></a>

## Verse::VShape::VEntry::VEntry

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 68 · function

```
Verse::VShape::VEntry::VEntry(VEntry && Other)
```

AST · строки 68–69

```
69 Инициализирует — : VEntry(Other)
69 Пустое тело функции.
```

<a id="sym-1264012"></a>

## Verse::VShape::VEntry::Offset

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 71 · function

```
VEntry Verse::VShape::VEntry::Offset()
```

AST · строки 71–71

```
71 Возвращает {}
```

<a id="sym-1264013"></a>

## Verse::VShape::VEntry::Property

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 73 · function

```
VEntry Verse::VShape::VEntry::Property(FProperty * InProperty=nullptr)
```

AST · строки 73–73

```
73 Возвращает {InProperty, EFieldType::FProperty}
```

<a id="sym-1264014"></a>

## Verse::VShape::VEntry::PropertyVar

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 74 · function

```
VEntry Verse::VShape::VEntry::PropertyVar(FProperty * InProperty=nullptr)
```

AST · строки 74–74

```
74 Возвращает {InProperty, EFieldType::FPropertyVar}
```

<a id="sym-1264015"></a>

## Verse::VShape::VEntry::VerseProperty

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 75 · function

```
VEntry Verse::VShape::VEntry::VerseProperty(FProperty * InProperty=nullptr)
```

AST · строки 75–75

```
75 Возвращает {InProperty, EFieldType::FVerseProperty}
```

<a id="sym-1264016"></a>

## Verse::VShape::VEntry::Constant

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 76 · function

```
VEntry Verse::VShape::VEntry::Constant(FAccessContext Context,VValue InConstant)
```

AST · строки 76–76

```
76 Возвращает {Context, InConstant}
```

<a id="sym-1264017"></a>

## Verse::VShape::VEntry::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 78 · prototype

```
bool Verse::VShape::VEntry::operator ==(const VEntry & Other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1264018"></a>

## Verse::VShape::VEntry::IsProperty

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 80 · function

```
bool Verse::VShape::VEntry::IsProperty() const
```

AST · строки 80–80

```
80 Возвращает Type == EFieldType::FProperty || Type == EFieldType::FPropertyVar || Type == EFieldType::FVerseProperty
```

<a id="sym-1264019"></a>

## Verse::VShape::VEntry::IsAccessor

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 81 · prototype

```
bool Verse::VShape::VEntry::IsAccessor() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261921)

<a id="sym-1264020"></a>

## Verse::VShape::VEntry::IsMethod

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 82 · prototype

```
bool Verse::VShape::VEntry::IsMethod() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261922)

<a id="sym-1264021"></a>

## Verse::VShape::VEntry::VEntry

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 85 · prototype

```
Verse::VShape::VEntry::VEntry()
```

[Разбор связанной реализации](symbols-1262.md#sym-1261923)

<a id="sym-1264022"></a>

## Verse::VShape::VEntry::VEntry

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 86 · prototype

```
Verse::VShape::VEntry::VEntry(FProperty * InProperty,EFieldType InType)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261924)

<a id="sym-1264023"></a>

## Verse::VShape::VEntry::VEntry

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 87 · prototype

```
Verse::VShape::VEntry::VEntry(FAccessContext Context,VValue InConstant)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261925)

<a id="sym-1264024"></a>

## Verse::VShape::FFieldsMapKeyFuncs::Matches

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 94 · prototype

```
bool Verse::VShape::FFieldsMapKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261928)

<a id="sym-1264025"></a>

## Verse::VShape::FFieldsMapKeyFuncs::Matches

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 95 · prototype

```
bool Verse::VShape::FFieldsMapKeyFuncs::Matches(KeyInitType A,const VUniqueString & B)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261929)

<a id="sym-1264026"></a>

## Verse::VShape::FFieldsMapKeyFuncs::GetKeyHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 96 · prototype

```
uint32 Verse::VShape::FFieldsMapKeyFuncs::GetKeyHash(KeyInitType Key)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261930)

<a id="sym-1264027"></a>

## Verse::VShape::FFieldsMapKeyFuncs::GetKeyHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 97 · prototype

```
uint32 Verse::VShape::FFieldsMapKeyFuncs::GetKeyHash(const VUniqueString & Key)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261931)

<a id="sym-1264028"></a>

## Verse::VShape::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 107 · prototype

```
AUTORTFM_DISABLE VShape * Verse::VShape::New(FAllocationContext Context,FieldsMap && InFields)
```

Комментарий исходника

```
Create a new shape. Note that indices for offset-based fields will be discarded and the fields given re-ordered
indices as part of the new shape created.
```

<a id="sym-1264029"></a>

## Verse::VShape::GetField

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 109 · prototype

```
const VEntry * Verse::VShape::GetField(const VUniqueString & Name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1264030"></a>

## Verse::VShape::GetField

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 110 · prototype

```
const VEntry & Verse::VShape::GetField(int32 FieldIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1264031"></a>

## Verse::VShape::GetFieldIndex

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 111 · function

```
const int32 Verse::VShape::GetFieldIndex(VUniqueString & Name) const
```

AST · строки 111–114

```
113 Возвращает Fields.FindIdByHash(GetTypeHash(Name), Name).AsInteger()
```

<a id="sym-1264032"></a>

## Verse::VShape::GetMaxFieldIndex

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 115 · function

```
const int32 Verse::VShape::GetMaxFieldIndex() const
```

Возвращает результат Fields.GetMaxIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает Fields.GetMaxIndex()
```

<a id="sym-1264033"></a>

## Verse::VShape::GetNumFields

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 120 · prototype

```
uint64 Verse::VShape::GetNumFields() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261934)

<a id="sym-1264034"></a>

## Verse::VShape::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 122 · prototype

```
bool Verse::VShape::operator ==(const VShape & Other) const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261935)

<a id="sym-1264035"></a>

## Verse::VShape::CopyToMeltedShape

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 124 · prototype

```
AUTORTFM_DISABLE VShape & Verse::VShape::CopyToMeltedShape(FAllocationContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264036"></a>

## Verse::VShape::CreateFieldsIterator

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 126 · function

```
FieldsMap::TIterator Verse::VShape::CreateFieldsIterator()
```

Возвращает результат Fields.CreateIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает Fields.CreateIterator()
```

<a id="sym-1264037"></a>

## Verse::VShape::VShape

Source/Runtime/CoreUObject/Public/VerseVM/VVMShape.h, строка 128 · prototype

```
AUTORTFM_DISABLE Verse::VShape::VShape(FAllocationContext Context,FieldsMap && InFields)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264038"></a>

## Verse::FStoppedWorld::FStoppedWorld

Source/Runtime/CoreUObject/Public/VerseVM/VVMStoppedWorld.h, строка 15 · prototype

```
Verse::FStoppedWorld::FStoppedWorld()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1264039"></a>

## Verse::FStoppedWorld::FStoppedWorld

Source/Runtime/CoreUObject/Public/VerseVM/VVMStoppedWorld.h, строка 17 · prototype

```
Verse::FStoppedWorld::FStoppedWorld(FStoppedWorld &&)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250046)

<a id="sym-1264040"></a>

## Verse::FStoppedWorld::FStoppedWorld

Source/Runtime/CoreUObject/Public/VerseVM/VVMStoppedWorld.h, строка 18 · prototype

```
Verse::FStoppedWorld::FStoppedWorld(const FStoppedWorld &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1264041"></a>

## Verse::FStoppedWorld::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMStoppedWorld.h, строка 20 · prototype

```
FStoppedWorld & Verse::FStoppedWorld::operator =(FStoppedWorld &&)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250047)

<a id="sym-1264042"></a>

## Verse::FStoppedWorld::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMStoppedWorld.h, строка 21 · prototype

```
FStoppedWorld & Verse::FStoppedWorld::operator =(const FStoppedWorld &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1264043"></a>

## Verse::FStoppedWorld::CancelStop

Source/Runtime/CoreUObject/Public/VerseVM/VVMStoppedWorld.h, строка 23 · prototype

```
void Verse::FStoppedWorld::CancelStop()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250048)

<a id="sym-1264044"></a>

## Verse::FStoppedWorld::~FStoppedWorld

Source/Runtime/CoreUObject/Public/VerseVM/VVMStoppedWorld.h, строка 26 · prototype

```
Verse::FStoppedWorld::~FStoppedWorld()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250049)

Комментарий исходника

```
This will crash if you haven't moved this value to another FStoppedWorld or called CancelStop().
```

<a id="sym-1264045"></a>

## Verse::FStoppedWorld::GetContexts

Source/Runtime/CoreUObject/Public/VerseVM/VVMStoppedWorld.h, строка 28 · function

```
const TArray<FAccessContext> & Verse::FStoppedWorld::GetContexts() const
```

Границы Ctags · строки 28–28

```
28 Возвращает Contexts
```

<a id="sym-1264046"></a>

## Verse::FStrongCellRegistry::~FStrongCellRegistry

Source/Runtime/CoreUObject/Public/VerseVM/VVMStrongCellRegistry.h, строка 19 · prototype

```
Verse::FStrongCellRegistry::~FStrongCellRegistry()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250050)

<a id="sym-1264047"></a>

## Verse::FStrongCellRegistry::Add

Source/Runtime/CoreUObject/Public/VerseVM/VVMStrongCellRegistry.h, строка 22 · function

```
uint32 Verse::FStrongCellRegistry::Add(FAccessContext Context,VCell * Cell)
```

AST · строки 22–36

```
24 Вызывает V_DIE_UNLESS(Cell)
27 Объявляет — uint32* ExistingRefCounter = Registry.Find(Cell);
28 Если (ExistingRefCounter)
31   Возвращает ++*ExistingRefCounter
34 Вызывает AddInternal(Context, Cell)
35 Возвращает 1
```

<a id="sym-1264048"></a>

## Verse::FStrongCellRegistry::Remove

Source/Runtime/CoreUObject/Public/VerseVM/VVMStrongCellRegistry.h, строка 39 · function

```
uint32 Verse::FStrongCellRegistry::Remove(VCell * Cell)
```

AST · строки 39–52

```
42 Объявляет — FSetElementId ExistingId = Registry.FindId(Cell);
43 Вызывает V_DIE_UNLESS(ExistingId.IsValidId())
44 Объявляет — TPair<VCell*, uint32>& Entry = Registry.Get(ExistingId);
46 Объявляет — uint32 NewRefCount = --Entry.Value;
47 Если (NewRefCount == 0)
49   Вызывает RemoveInternal(ExistingId)
51 Возвращает NewRefCount
```

<a id="sym-1264049"></a>

## Verse::FStrongCellRegistry::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMStrongCellRegistry.h, строка 55 · prototype

```
void Verse::FStrongCellRegistry::Visit(FMarkStackVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250051)

<a id="sym-1264050"></a>

## Verse::FStrongCellRegistry::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMStrongCellRegistry.h, строка 56 · prototype

```
void Verse::FStrongCellRegistry::Visit(FAbstractVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250052)

<a id="sym-1264051"></a>

## Verse::FStrongCellRegistry::VisitImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMStrongCellRegistry.h, строка 59 · prototype

```
void Verse::FStrongCellRegistry::VisitImpl(VisitorType & Visitor)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250053)

<a id="sym-1264052"></a>

## Verse::FStrongCellRegistry::AddInternal

Source/Runtime/CoreUObject/Public/VerseVM/VVMStrongCellRegistry.h, строка 61 · prototype

```
void Verse::FStrongCellRegistry::AddInternal(FAccessContext Context,VCell * Cell)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250054)

<a id="sym-1264053"></a>

## Verse::FStrongCellRegistry::RemoveInternal

Source/Runtime/CoreUObject/Public/VerseVM/VVMStrongCellRegistry.h, строка 62 · prototype

```
void Verse::FStrongCellRegistry::RemoveInternal(FSetElementId Id)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250055)

<a id="sym-1264054"></a>

## Verse::FStructuredArchiveVisitor::FStructuredArchiveVisitor

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 22 · function

```
Verse::FStructuredArchiveVisitor::FStructuredArchiveVisitor(FAllocationContext InContext,FStructuredArchiveSlot InSlot)
```

AST · строки 22–27

```
23 Инициализирует — : Context(InContext) , Archive(InSlot.GetUnderlyingArchive()) , CurrentSlot(TInPlaceType<FStructuredArchiveSlot>{}, InSlot)
26 Пустое тело функции.
```

<a id="sym-1264055"></a>

## Verse::FStructuredArchiveVisitor::FStructuredArchiveVisitor

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 29 · function

```
Verse::FStructuredArchiveVisitor::FStructuredArchiveVisitor(FAllocationContext InContext,FStructuredArchiveRecord InRecord)
```

AST · строки 29–34

```
30 Инициализирует — : Context(InContext) , Archive(InRecord.GetUnderlyingArchive()) , CurrentSlot(TInPlaceType<FStructuredArchiveRecord>{}, InRecord)
33 Пустое тело функции.
```

<a id="sym-1264056"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 38 · prototype

```
void Verse::FStructuredArchiveVisitor::Visit(VCell * & Value,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250056)

<a id="sym-1264057"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 39 · prototype

```
void Verse::FStructuredArchiveVisitor::Visit(UObject * & Value,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250057)

<a id="sym-1264058"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 41 · prototype

```
void Verse::FStructuredArchiveVisitor::Visit(VValue & Value,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250058)

<a id="sym-1264059"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 42 · prototype

```
void Verse::FStructuredArchiveVisitor::Visit(VInt & Value,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250059)

<a id="sym-1264060"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 44 · prototype

```
void Verse::FStructuredArchiveVisitor::Visit(bool & Value,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250060)

<a id="sym-1264061"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 45 · prototype

```
void Verse::FStructuredArchiveVisitor::Visit(uint8 & Value,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250061)

<a id="sym-1264062"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 46 · prototype

```
void Verse::FStructuredArchiveVisitor::Visit(uint16 & Value,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250062)

<a id="sym-1264063"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 47 · prototype

```
void Verse::FStructuredArchiveVisitor::Visit(int32 & Value,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250063)

<a id="sym-1264064"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 48 · prototype

```
void Verse::FStructuredArchiveVisitor::Visit(uint32 & Value,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250064)

<a id="sym-1264065"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 49 · prototype

```
void Verse::FStructuredArchiveVisitor::Visit(double & Value,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250065)

<a id="sym-1264066"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 50 · prototype

```
void Verse::FStructuredArchiveVisitor::Visit(FUtf8String & Value,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250066)

<a id="sym-1264067"></a>

## Verse::FStructuredArchiveVisitor::VisitBulkData

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 51 · prototype

```
void Verse::FStructuredArchiveVisitor::VisitBulkData(void * Data,uint64 DataSize,const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250067)

<a id="sym-1264068"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 56 · function

```
void Verse::FStructuredArchiveVisitor::Visit(TWriteBarrier<T> & Value,const TCHAR * ElementName)
```

AST · строки 56–80

```
58 Если (TWriteBarrier<T>::bIsVValue)
60   Объявляет — T ScratchValue = Value.Get();
61   Вызывает Visit(ScratchValue, ElementName)
62   Если (IsLoading() || IsModifying())
64     Вызывает Value.Set(Context, ScratchValue)
67 Иначе
67   Если (!TWriteBarrier<T>::bIsAux)
69     Объявляет — VCell* ScratchValue = Value.Get();
70     Вызывает Visit(ScratchValue, ElementName)
71     Если (IsLoading() || IsModifying())
73       Вызывает Value.Set(Context, ScratchValue ? &ScratchValue->StaticCast<T>() : nullptr)
76   Иначе
78     Операция — static_assert(bAlwaysFalse<T>, "Cannot serialize TAux");
```

<a id="sym-1264069"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 82 · function

```
void Verse::FStructuredArchiveVisitor::Visit(VRestValue & Value,const TCHAR * ElementName)
```

AST · строки 82–86

```
84 Вызывает V_DIE_UNLESS(IsLoading() || !Value.CanDefQuickly())
85 Вызывает Visit(Value.Value, ElementName)
```

<a id="sym-1264070"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 89 · function

```
void Verse::FStructuredArchiveVisitor::Visit(T & Value,const TCHAR * ElementName)
```

AST · строки 89–95

```
91 Вызывает VisitObject(ElementName, [this, &Value] { using Verse::Visit; Visit(*this, Value); })
```

<a id="sym-1264071"></a>

## Verse::FStructuredArchiveVisitor::Visit::__anone156f6f70102

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 91 · function

```
Verse::FStructuredArchiveVisitor::Visit::__anone156f6f70102
```

Лямбда AST · строки 91–94

```
91 Захват лямбды — [this, &Value]
92 Объявляет — using Verse::Visit;
93 Вызывает Visit(*this, Value)
```

<a id="sym-1264072"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 98 · function

```
void Verse::FStructuredArchiveVisitor::Visit(T Begin,T End,const TCHAR * ElementName)
```

AST · строки 98–107

```
100 Вызывает VisitArray(ElementName, [this, &Begin, &End] { for (; Begin != End; ++Begin) { auto&& Element = *Begin; Visit(Element, TEXT("")); } })
```

<a id="sym-1264073"></a>

## Verse::FStructuredArchiveVisitor::Visit::__anone156f6f70202

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 100 · function

```
Verse::FStructuredArchiveVisitor::Visit::__anone156f6f70202
```

Лямбда AST · строки 100–106

```
100 Захват лямбды — [this, &Begin, &End]
101 Цикл — for (; Begin != End; ++Begin)
103   Объявляет — auto&& Element = *Begin;
104   Вызывает Visit(Element, TEXT(""))
```

<a id="sym-1264074"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 110 · function

```
void Verse::FStructuredArchiveVisitor::Visit(T * Values,uint64 Count,const TCHAR * ElementName)
```

Передаёт управление Visit с аргументами Values, Values + Count, ElementName. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает Visit(Values, Values + Count, ElementName)
```

<a id="sym-1264075"></a>

## Verse::FStructuredArchiveVisitor::VisitObject

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 116 · function

```
void Verse::FStructuredArchiveVisitor::VisitObject(const TCHAR * ElementName,const F & VisitFields)
```

AST · строки 116–119

```
118 Вызывает WithSlot(Slot(ElementName).EnterRecord(), VisitFields)
```

<a id="sym-1264076"></a>

## Verse::FStructuredArchiveVisitor::VisitArray

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 122 · function

```
void Verse::FStructuredArchiveVisitor::VisitArray(const TCHAR * ElementName,const F & VisitElements)
```

AST · строки 122–125

```
124 Вызывает WithSlot(Slot(ElementName).EnterStream(), VisitElements)
```

<a id="sym-1264077"></a>

## Verse::FStructuredArchiveVisitor::GetArchiveName

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 127 · function

```
FString Verse::FStructuredArchiveVisitor::GetArchiveName()
```

Возвращает результат Archive.GetArchiveName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает Archive.GetArchiveName()
```

<a id="sym-1264078"></a>

## Verse::FStructuredArchiveVisitor::IsLoading

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 132 · function

```
bool Verse::FStructuredArchiveVisitor::IsLoading()
```

Возвращает результат Archive.IsLoading без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает Archive.IsLoading()
```

<a id="sym-1264079"></a>

## Verse::FStructuredArchiveVisitor::IsModifying

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 137 · function

```
bool Verse::FStructuredArchiveVisitor::IsModifying()
```

Возвращает результат Archive.IsModifyingWeakAndStrongReferences без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–141

```
140 Возвращает Archive.IsModifyingWeakAndStrongReferences()
```

<a id="sym-1264080"></a>

## Verse::FStructuredArchiveVisitor::Slot

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 143 · prototype

```
FStructuredArchiveSlot Verse::FStructuredArchiveVisitor::Slot(const TCHAR * ElementName)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250073)

<a id="sym-1264081"></a>

## Verse::FStructuredArchiveVisitor::EncodedTypeNames

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 161 · prototype

```
const TArray<FName,TFixedAllocator<uint32 (EEncodedType::Count)>> & Verse::FStructuredArchiveVisitor::EncodedTypeNames()
```

Комментарий исходника

```
Read/Write the element type description
```

<a id="sym-1264082"></a>

## Verse::FStructuredArchiveVisitor::WriteElementType

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 162 · prototype

```
void Verse::FStructuredArchiveVisitor::WriteElementType(FStructuredArchiveRecord Record,EEncodedType EncodedType)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250069)

<a id="sym-1264083"></a>

## Verse::FStructuredArchiveVisitor::ReadElementType

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 163 · prototype

```
EEncodedType Verse::FStructuredArchiveVisitor::ReadElementType(FStructuredArchiveRecord Record)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250070)

<a id="sym-1264084"></a>

## Verse::FStructuredArchiveVisitor::WriteValueBody

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 167 · prototype

```
void Verse::FStructuredArchiveVisitor::WriteValueBody(FStructuredArchiveRecord Record,VValue & InValue,bool bAllowBatch=false)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250071)

Комментарий исходника

```
Read/Write a value
Modifying values uses WriteValueBody + IsModifying()
```

<a id="sym-1264085"></a>

## Verse::FStructuredArchiveVisitor::ReadValueBody

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 168 · prototype

```
VValue Verse::FStructuredArchiveVisitor::ReadValueBody(FStructuredArchiveRecord Record,EEncodedType EncodedType,bool bAllowBatch=false)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250072)

<a id="sym-1264086"></a>

## Verse::FStructuredArchiveVisitor::WithSlot

Source/Runtime/CoreUObject/Public/VerseVM/VVMStructuredArchiveVisitor.h, строка 171 · function

```
void Verse::FStructuredArchiveVisitor::WithSlot(SlotType Slot,const F & VisitSlot)
```

AST · строки 171–179

```
173 Объявляет — TVariant OriginalSlot = MoveTemp(CurrentSlot);
174 Вызывает CurrentSlot.Emplace<SlotType>(Slot)
176 Вызывает VisitSlot()
178 Записывает в CurrentSlot значение MoveTemp(OriginalSlot)
```

<a id="sym-1264087"></a>

## Verse::FSubspace::Create

Source/Runtime/CoreUObject/Public/VerseVM/VVMSubspace.h, строка 19 · prototype

```
FSubspace * Verse::FSubspace::Create(size_t MinAlign=1,size_t ReservationSize=0,size_t ReservationAlignment=1)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250077)

<a id="sym-1264088"></a>

## Verse::FSubspace::GetBase

Source/Runtime/CoreUObject/Public/VerseVM/VVMSubspace.h, строка 20 · prototype

```
std::byte * Verse::FSubspace::GetBase() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250078)

<a id="sym-1264089"></a>

## Verse::FSubspace::TryAllocate

Source/Runtime/CoreUObject/Public/VerseVM/VVMSubspace.h, строка 26 · prototype

```
std::byte * Verse::FSubspace::TryAllocate(size_t Size)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250079)

<a id="sym-1264090"></a>

## Verse::FSubspace::TryAllocate

Source/Runtime/CoreUObject/Public/VerseVM/VVMSubspace.h, строка 27 · prototype

```
std::byte * Verse::FSubspace::TryAllocate(size_t Size,size_t Alignment)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250080)

<a id="sym-1264091"></a>

## Verse::FSubspace::Allocate

Source/Runtime/CoreUObject/Public/VerseVM/VVMSubspace.h, строка 28 · prototype

```
std::byte * Verse::FSubspace::Allocate(size_t Size)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250081)

<a id="sym-1264092"></a>

## Verse::FSubspace::Allocate

Source/Runtime/CoreUObject/Public/VerseVM/VVMSubspace.h, строка 29 · prototype

```
std::byte * Verse::FSubspace::Allocate(size_t Size,size_t Alignment)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250082)

<a id="sym-1264093"></a>

## Verse::FSubspace::FSubspace

Source/Runtime/CoreUObject/Public/VerseVM/VVMSubspace.h, строка 31 · prototype

```
Verse::FSubspace::FSubspace()
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1264094"></a>

## Verse::FSubspace::FSubspace

Source/Runtime/CoreUObject/Public/VerseVM/VVMSubspace.h, строка 32 · prototype

```
Verse::FSubspace::FSubspace(const FSubspace &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1264095"></a>

## Verse::VSuspension::Last

Source/Runtime/CoreUObject/Public/VerseVM/VVMSuspension.h, строка 37 · function

```
VSuspension & Verse::VSuspension::Last()
```

Границы Ctags · строки 37–45

```
39 Объявляет — VSuspension* Current = this;
40 Цикл с условием — while (Current->Next)
42   Записывает в Current значение Current->Next.Get()
44 Возвращает *Current
```

<a id="sym-1264096"></a>

## Verse::VSuspension::VSuspension

Source/Runtime/CoreUObject/Public/VerseVM/VVMSuspension.h, строка 48 · prototype

```
Verse::VSuspension::VSuspension(FAllocationContext Context,VEmergentType * EmergentType,VFailureContext * FailureContext,VTask * Task)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250085)

<a id="sym-1264097"></a>

## Verse::FBytecodeSuspensionCaptures::FBytecodeSuspensionCaptures

Source/Runtime/CoreUObject/Public/VerseVM/VVMSuspension.h, строка 54 · prototype

```
Verse::FBytecodeSuspensionCaptures::FBytecodeSuspensionCaptures()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1264098"></a>

## Verse::FBytecodeSuspensionCaptures::FBytecodeSuspensionCaptures

Source/Runtime/CoreUObject/Public/VerseVM/VVMSuspension.h, строка 62 · prototype

```
Verse::FBytecodeSuspensionCaptures::FBytecodeSuspensionCaptures(const FBytecodeSuspensionCaptures &)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1264099"></a>

## Verse::FBytecodeSuspensionCaptures::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMSuspension.h, строка 63 · prototype

```
FBytecodeSuspensionCaptures & Verse::FBytecodeSuspensionCaptures::operator =(const FBytecodeSuspensionCaptures &)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1264100"></a>

## Verse::VBytecodeSuspension::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMSuspension.h, строка 72 · function

```
VBytecodeSuspension & Verse::VBytecodeSuspension::New(FAllocationContext Context,VFailureContext & FailureContext,VTask & Task,VProcedure & Procedure,FOp * PC,const Captures & TheCaptures)
```

Границы Ctags · строки 72–79

```
74 Операция — static_assert(std::is_same_v<Captures, std::decay_t<Captures>>);
75 Объявляет — std::byte* Allocation = std::is_trivially_destructible_v<Captures> ? Context.AllocateFastCell(CapturesOffset<Captures>() + sizeof(Captures)) : Context.Allocate(FHeap::DestructorSpace, CapturesOffset<Captures>() + sizeof(Captures));
78 Возвращает *new (Allocation) VBytecodeSuspension(Context, FailureContext, Task, Procedure, PC, TheCaptures)
```

<a id="sym-1264101"></a>

## Verse::VBytecodeSuspension::GetCaptures

Source/Runtime/CoreUObject/Public/VerseVM/VVMSuspension.h, строка 86 · function

```
Captures & Verse::VBytecodeSuspension::GetCaptures()
```

Границы Ctags · строки 86–90

```
88 Операция — static_assert(std::is_same_v<Captures, std::decay_t<Captures>>);
89 Возвращает *std::launder(reinterpret_cast<Captures*>(reinterpret_cast<char*>(this) + CapturesOffset<Captures>()))
```

<a id="sym-1264102"></a>

## Verse::VBytecodeSuspension::FromCaptures

Source/Runtime/CoreUObject/Public/VerseVM/VVMSuspension.h, строка 93 · function

```
VBytecodeSuspension & Verse::VBytecodeSuspension::FromCaptures(Captures & TheCaptures)
```

Границы Ctags · строки 93–96

```
95 Возвращает *std::launder(reinterpret_cast<VBytecodeSuspension*>(reinterpret_cast<char*>(&TheCaptures) - CapturesOffset<Captures>()))
```

<a id="sym-1264103"></a>

## Verse::VBytecodeSuspension::CaptureSwitch

Source/Runtime/CoreUObject/Public/VerseVM/VVMSuspension.h, строка 99 · prototype

```
void Verse::VBytecodeSuspension::CaptureSwitch(const TFunc & Func)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 53](symbols-1251.md#sym-1250087) · [строка 68](symbols-1251.md#sym-1250091)

<a id="sym-1264104"></a>

## Verse::VBytecodeSuspension::CapturesOffset

Source/Runtime/CoreUObject/Public/VerseVM/VVMSuspension.h, строка 103 · function

```
size_t Verse::VBytecodeSuspension::CapturesOffset()
```

AST · строки 103–106

```
105 Возвращает Align(sizeof(VBytecodeSuspension), alignof(Captures))
```

<a id="sym-1264105"></a>

## Verse::VBytecodeSuspension::VBytecodeSuspension

Source/Runtime/CoreUObject/Public/VerseVM/VVMSuspension.h, строка 109 · function

```
Verse::VBytecodeSuspension::VBytecodeSuspension(FAllocationContext Context,VFailureContext & FailureContext,VTask & Task,VProcedure & Procedure,FOp * PC,const Captures & TheCaptures)
```

AST · строки 109–117

```
110 Инициализирует — : VSuspension(Context, &GlobalTrivialEmergentType.Get(Context), &FailureContext, &Task) , Procedure(Context, &Procedure) , Opcode(PC->Opcode) , BytecodeOffset(Procedure.BytecodeOffset(*PC))
115 Операция — static_assert(std::is_same_v<Captures, std::decay_t<Captures>>);
116 Операция — new (&GetCaptures<Captures>()) Captures(Context, TheCaptures)
```

<a id="sym-1264106"></a>

## Verse::VBytecodeSuspension::~VBytecodeSuspension

Source/Runtime/CoreUObject/Public/VerseVM/VVMSuspension.h, строка 119 · prototype

```
Verse::VBytecodeSuspension::~VBytecodeSuspension()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250091)

<a id="sym-1264107"></a>

## Verse::VLambdaSuspension::Args

Source/Runtime/CoreUObject/Public/VerseVM/VVMSuspension.h, строка 132 · function

```
TWriteBarrier<VValue> * Verse::VLambdaSuspension::Args()
```

AST · строки 132–135

```
134 Возвращает BitCast<TWriteBarrier<VValue>*>(BitCast<char*>(this) + ArgsOffset())
```

<a id="sym-1264108"></a>

## Verse::VLambdaSuspension::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMSuspension.h, строка 141 · function

```
VLambdaSuspension & Verse::VLambdaSuspension::New(FAllocationContext Context,VFailureContext & FailureContext,VTask & Task,CallbackType Callback,Args &&...TheArgs)
```

Границы Ctags · строки 141–144

```
143 Возвращает *new (Context.AllocateFastCell(AllocationSize(sizeof...(Args)))) VLambdaSuspension(Context, FailureContext, Task, Callback, std::forward<Args>(TheArgs)...)
```

<a id="sym-1264109"></a>

## Verse::VLambdaSuspension::ArgsOffset

Source/Runtime/CoreUObject/Public/VerseVM/VVMSuspension.h, строка 147 · function

```
size_t Verse::VLambdaSuspension::ArgsOffset()
```

AST · строки 147–150

```
149 Возвращает Align(sizeof(VLambdaSuspension), alignof(TWriteBarrier<VValue>))
```

<a id="sym-1264110"></a>

## Verse::VLambdaSuspension::AllocationSize

Source/Runtime/CoreUObject/Public/VerseVM/VVMSuspension.h, строка 152 · function

```
size_t Verse::VLambdaSuspension::AllocationSize(uint32 NumValues)
```

AST · строки 152–155

```
154 Возвращает ArgsOffset() + NumValues * sizeof(TWriteBarrier<VValue>)
```

<a id="sym-1264111"></a>

## Verse::VLambdaSuspension::VLambdaSuspension

Source/Runtime/CoreUObject/Public/VerseVM/VVMSuspension.h, строка 158 · function

```
Verse::VLambdaSuspension::VLambdaSuspension(FAllocationContext Context,VFailureContext & FailureContext,VTask & Task,CallbackType Callback,ArgsType &&...TheArgs)
```

AST с фрагментами · строки 158–166

```
159 Инициализирует — : VSuspension(Context, &GlobalTrivialEmergentType.Get(Context), &FailureContext, &Task) , NumValues(sizeof...(ArgsType)) , Callback(Callback)
163 Операция — new (Args()) TWriteBarrier<VValue>[] { TWriteBarrier<VValue>(Context, std::forward<ArgsType>(TheArgs))... }
```

<a id="sym-1264112"></a>

## Verse::VLambdaSuspension::VLambdaSuspension::__anona6d138870102

Source/Runtime/CoreUObject/Public/VerseVM/VVMSuspension.h, строка 163 · function

```
Verse::VLambdaSuspension::VLambdaSuspension::__anona6d138870102
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1264112)

<a id="sym-1264113"></a>

## Verse::VTask::BindStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 92 · prototype

```
AUTORTFM_DISABLE void Verse::VTask::BindStruct(FAllocationContext Context,VClass & TaskClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264114"></a>

## Verse::VTask::BindStructTrivial

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 93 · prototype

```
AUTORTFM_DISABLE void Verse::VTask::BindStructTrivial(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264115"></a>

## Verse::VTask::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 95 · function

```
AUTORTFM_DISABLE VTask & Verse::VTask::New(FAllocationContext Context,FOp * YieldPC,VFrame * YieldFrame,VTask * YieldTask,VTask * Parent,VFrame * InRootFrame=nullptr)
```

Границы Ctags · строки 95–105

```
97 Объявляет — VEmergentType& TaskEmergentType = *EmergentType;
98 Объявляет — uint64 NumIndexedFields = TaskEmergentType.Shape->NumIndexedFields;
99 Объявляет — VTask& Result = *new (AllocateCell(Context, StaticCppClassInfo, NumIndexedFields)) VTask(Context, TaskEmergentType, YieldPC, YieldFrame, YieldTask, Parent, InRootFrame);
100 Если (FDebugger* Debugger = GetDebugger())
102   Вызывает Debugger->AddTask(Context, Result)
104 Возвращает Result
```

<a id="sym-1264116"></a>

## Verse::VTask::AddToTaskGroup

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 107 · prototype

```
void Verse::VTask::AddToTaskGroup(FAllocationContext Context)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250097)

<a id="sym-1264117"></a>

## Verse::VTask::RemoveFromTaskGroup

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 108 · prototype

```
bool Verse::VTask::RemoveFromTaskGroup(FAllocationContext Context)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250098)

<a id="sym-1264118"></a>

## Verse::VTask::Terminate

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 115 · prototype

```
AUTORTFM_DISABLE void Verse::VTask::Terminate(FAllocationContext Context)
```

Комментарий исходника

```
Terminates this task and all of its child sub-tasks. This immediately sets their phase to canceled.
This is only safe if we are in the process of unwinding the stack, or the stack is already empty.
Only a top-level task should be terminated. This is not done transactionally and cannot be rolled back.
```

<a id="sym-1264119"></a>

## Verse::VTask::GetNumChildrenRecursively

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 118 · prototype

```
int64 Verse::VTask::GetNumChildrenRecursively() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250118)

Комментарий исходника

```
Returns the total number of child tasks beneath this task (including children-of-children).
```

<a id="sym-1264120"></a>

## Verse::VTask::Resume

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 120 · prototype

```
AUTORTFM_DISABLE FOpResult::EKind Verse::VTask::Resume(FRunningContext Context,VValue ResumeArgument)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264121"></a>

## Verse::VTask::Unwind

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 121 · prototype

```
AUTORTFM_DISABLE FOpResult::EKind Verse::VTask::Unwind(FRunningContext Context)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 221](symbols-1251.md#sym-1250112)

<a id="sym-1264122"></a>

## Verse::VTask::Active

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 123 · function

```
bool Verse::VTask::Active() const
```

AST · строки 123–123

```
123 Возвращает Phase < EPhase::CancelStarted && !Result
```

<a id="sym-1264123"></a>

## Verse::VTask::Completed

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 124 · function

```
bool Verse::VTask::Completed() const
```

AST · строки 124–124

```
124 Возвращает !!Result
```

<a id="sym-1264124"></a>

## Verse::VTask::ActiveImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 126 · prototype

```
FOpResult Verse::VTask::ActiveImpl(FRunningContext Context,VValue Scope,VNativeProcedure::Args Arguments)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250101)

<a id="sym-1264125"></a>

## Verse::VTask::CompletedImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 127 · prototype

```
FOpResult Verse::VTask::CompletedImpl(FRunningContext Context,VValue Scope,VNativeProcedure::Args Arguments)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250102)

<a id="sym-1264126"></a>

## Verse::VTask::CancelingImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 128 · prototype

```
FOpResult Verse::VTask::CancelingImpl(FRunningContext Context,VValue Scope,VNativeProcedure::Args Arguments)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250103)

<a id="sym-1264127"></a>

## Verse::VTask::CanceledImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 129 · prototype

```
FOpResult Verse::VTask::CanceledImpl(FRunningContext Context,VValue Scope,VNativeProcedure::Args Arguments)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250104)

<a id="sym-1264128"></a>

## Verse::VTask::UnsettledImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 130 · prototype

```
FOpResult Verse::VTask::UnsettledImpl(FRunningContext Context,VValue Scope,VNativeProcedure::Args Arguments)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250105)

<a id="sym-1264129"></a>

## Verse::VTask::SettledImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 131 · prototype

```
FOpResult Verse::VTask::SettledImpl(FRunningContext Context,VValue Scope,VNativeProcedure::Args Arguments)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250106)

<a id="sym-1264130"></a>

## Verse::VTask::UninterruptedImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 132 · prototype

```
FOpResult Verse::VTask::UninterruptedImpl(FRunningContext Context,VValue Scope,VNativeProcedure::Args Arguments)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250107)

<a id="sym-1264131"></a>

## Verse::VTask::InterruptedImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 133 · prototype

```
FOpResult Verse::VTask::InterruptedImpl(FRunningContext Context,VValue Scope,VNativeProcedure::Args Arguments)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250108)

<a id="sym-1264132"></a>

## Verse::VTask::AwaitImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 135 · prototype

```
AUTORTFM_DISABLE FOpResult Verse::VTask::AwaitImpl(FRunningContext Context,VValue Scope,VNativeProcedure::Args Arguments)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264133"></a>

## Verse::VTask::CancelImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 136 · prototype

```
AUTORTFM_DISABLE FOpResult Verse::VTask::CancelImpl(FRunningContext Context,VValue Scope,VNativeProcedure::Args Arguments)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264134"></a>

## Verse::VTask::Cancel

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 138 · prototype

```
AUTORTFM_DISABLE FOpResult Verse::VTask::Cancel(FRunningContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264135"></a>

## Verse::VTask::SetPhaseTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 140 · function

```
AUTORTFM_DISABLE void Verse::VTask::SetPhaseTransactionally(EPhase NewPhase)
```

Передаёт управление AutoRTFM::Assign с аргументами Phase, NewPhase. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает AutoRTFM::Assign(Phase, NewPhase)
```

<a id="sym-1264136"></a>

## Verse::VTask::SetResumePCTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 145 · function

```
AUTORTFM_DISABLE void Verse::VTask::SetResumePCTransactionally(FOp * NewResumePC)
```

Передаёт управление AutoRTFM::Assign с аргументами ResumePC, NewResumePC. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает AutoRTFM::Assign(ResumePC, NewResumePC)
```

<a id="sym-1264137"></a>

## Verse::VTask::SetYieldPCTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 150 · function

```
AUTORTFM_DISABLE void Verse::VTask::SetYieldPCTransactionally(FOp * NewYieldPC)
```

Передаёт управление AutoRTFM::Assign с аргументами YieldPC, NewYieldPC. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает AutoRTFM::Assign(YieldPC, NewYieldPC)
```

<a id="sym-1264138"></a>

## Verse::VTask::RequestCancel

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 155 · prototype

```
AUTORTFM_DISABLE bool Verse::VTask::RequestCancel(FRunningContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264139"></a>

## Verse::VTask::CancelChildren

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 156 · prototype

```
AUTORTFM_DISABLE bool Verse::VTask::CancelChildren(FRunningContext Context)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 249](symbols-1251.md#sym-1250114)

<a id="sym-1264140"></a>

## Verse::VTask::Suspend

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 158 · function

```
AUTORTFM_DISABLE void Verse::VTask::Suspend(FAccessContext Context)
```

Передаёт управление AutoRTFM::Assign с аргументами bRunning, false. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает AutoRTFM::Assign(bRunning, false)
```

<a id="sym-1264141"></a>

## Verse::VTask::Resume

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 163 · function

```
AUTORTFM_DISABLE void Verse::VTask::Resume(FAccessContext Context)
```

Передаёт управление AutoRTFM::Assign с аргументами bRunning, true. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает AutoRTFM::Assign(bRunning, true)
```

<a id="sym-1264142"></a>

## Verse::VTask::Park

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 168 · function

```
void Verse::VTask::Park(FAllocationContext Context,TWriteBarrier<VTask> & LastTask)
```

AST · строки 168–177

```
170 Вызывает V_DIE_IF(PrevTask || NextTask)
171 Если (LastTask)
173   Вызывает PrevTask.SetTransactionally(Context, LastTask.Get())
174   Вызывает LastTask->NextTask.SetTransactionally(Context, this)
176 Вызывает LastTask.SetTransactionally(Context, this)
```

<a id="sym-1264143"></a>

## Verse::VTask::Unpark

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 179 · function

```
void Verse::VTask::Unpark(FAllocationContext Context,TWriteBarrier<VTask> & LastTask)
```

AST · строки 179–198

```
181 Если (LastTask.Get() == this)
183   Вызывает V_DIE_IF(NextTask)
184   Вызывает LastTask.SetTransactionally(Context, PrevTask.Get())
186 Если (PrevTask)
188   Вызывает V_DIE_UNLESS(PrevTask->NextTask.Get() == this)
189   Вызывает PrevTask->NextTask.SetTransactionally(Context, NextTask.Get())
191 Если (NextTask)
193   Вызывает V_DIE_UNLESS(NextTask->PrevTask.Get() == this)
194   Вызывает NextTask->PrevTask.SetTransactionally(Context, PrevTask.Get())
196 Вызывает PrevTask.ResetTransactionally()
197 Вызывает NextTask.ResetTransactionally()
```

<a id="sym-1264144"></a>

## Verse::VTask::Defer

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 202 · function

```
requires (!TIsTFunction<std::decay_t<FunctorType>>::Value && std::is_invocable_r_v<void,std::decay_t<FunctorType>,FAllocationContext,VTask * >)AUTORTFM_DISABLE void Verse::VTask::Defer(FAllocationContext Context,AUTORTFM_IMPLICIT_ENABLE FunctorType && Func)
```

AST · строки 202–207

```
204 Объявляет — VTaskNativeHook& NewDefers = VTaskNativeHook::New(Context, Forward<FunctorType>(Func));
205 Вызывает NewDefers.Next.SetTransactionally(Context, NativeDefers.Get())
206 Вызывает NativeDefers.SetTransactionally(Context, NewDefers)
```

<a id="sym-1264145"></a>

## Verse::VTask::DeferOpen

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 211 · function

```
requires (!TIsTFunction<std::decay_t<FunctorType>>::Value && std::is_invocable_r_v<void,std::decay_t<FunctorType>,FAllocationContext,VTask * >)AUTORTFM_DISABLE void Verse::VTask::DeferOpen(FAllocationContext Context,AUTORTFM_IMPLICIT_DISABLE FunctorType && Func)
```

AST · строки 211–216

```
213 Объявляет — VTaskNativeHook& NewDefers = VTaskNativeHook::NewOpen(Context, Forward<FunctorType>(Func));
214 Вызывает NewDefers.Next.SetTransactionally(Context, NativeDefers.Get())
215 Вызывает NativeDefers.SetTransactionally(Context, NewDefers)
```

<a id="sym-1264146"></a>

## Verse::VTask::ClearDefer

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 218 · function

```
void Verse::VTask::ClearDefer()
```

Передаёт управление NativeDefers.ResetTransactionally без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает NativeDefers.ResetTransactionally()
```

<a id="sym-1264147"></a>

## Verse::VTask::Await

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 227 · function

```
void Verse::VTask::Await(FRunningContext Context,AUTORTFM_IMPLICIT_ENABLE FunctorType && Func)
```

AST · строки 227–230

```
229 Вызывает Await(Context, VTaskNativeHook::New(Context, Func))
```

<a id="sym-1264148"></a>

## Verse::VTask::ExecNativeDefer

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 232 · prototype

```
AUTORTFM_DISABLE void Verse::VTask::ExecNativeDefer(FAllocationContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264149"></a>

## Verse::VTask::ExecNativeAwaits

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 233 · prototype

```
AUTORTFM_DISABLE void Verse::VTask::ExecNativeAwaits(FAllocationContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264150"></a>

## Verse::VTask::MakeFrameForSpawn

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 241 · prototype

```
AUTORTFM_DISABLE FCallerSpec Verse::VTask::MakeFrameForSpawn(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264151"></a>

## Verse::VTask::InitializeGlobals

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 243 · prototype

```
AUTORTFM_DISABLE void Verse::VTask::InitializeGlobals(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264152"></a>

## Verse::VTask::AppendToStringImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 245 · prototype

```
AUTORTFM_DISABLE void Verse::VTask::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264153"></a>

## Verse::VTask::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 246 · prototype

```
AUTORTFM_DISABLE void Verse::VTask::SerializeLayout(FAllocationContext Context,VTask * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264154"></a>

## Verse::VTask::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 247 · prototype

```
AUTORTFM_DISABLE void Verse::VTask::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264155"></a>

## Verse::VTask::VTask

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 256 · prototype

```
AUTORTFM_DISABLE Verse::VTask::VTask(FAllocationContext Context,VEmergentType & TaskEmergentType,FOp * YieldPC,VFrame * YieldFrame,VTask * YieldTask,VTask * Parent,VFrame * InRootFrame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264156"></a>

## Verse::VTask::Await

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 258 · prototype

```
AUTORTFM_DISABLE void Verse::VTask::Await(FAllocationContext Context,VTaskNativeHook & Hook)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264157"></a>

## Verse::VTask::TerminateRecursively

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 260 · prototype

```
AUTORTFM_DISABLE void Verse::VTask::TerminateRecursively(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 285](symbols-1251.md#sym-1250116)

<a id="sym-1264158"></a>

## Verse::VSemaphore::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 271 · function

```
VSemaphore & Verse::VSemaphore::New(FAllocationContext Context)
```

Границы Ctags · строки 271–274

```
273 Возвращает *new (Context.AllocateFastCell(sizeof(VSemaphore))) VSemaphore(Context)
```

<a id="sym-1264159"></a>

## Verse::VSemaphore::IncrementCount

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 276 · function

```
AUTORTFM_DISABLE int32 Verse::VSemaphore::IncrementCount(int32 Arg)
```

AST · строки 276–280

```
278 Вызывает AutoRTFM::Assign(Count, Count + Arg)
279 Возвращает Count
```

<a id="sym-1264160"></a>

## Verse::VSemaphore::DecrementCount

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 282 · function

```
AUTORTFM_DISABLE int32 Verse::VSemaphore::DecrementCount(int32 Arg)
```

AST · строки 282–286

```
284 Вызывает AutoRTFM::Assign(Count, Count - Arg)
285 Возвращает Count
```

<a id="sym-1264161"></a>

## Verse::VSemaphore::VSemaphore

Source/Runtime/CoreUObject/Public/VerseVM/VVMTask.h, строка 289 · function

```
Verse::VSemaphore::VSemaphore(FAllocationContext Context)
```

AST · строки 289–292

```
290 Инициализирует — : VCell(Context, &GlobalTrivialEmergentType.Get(Context))
291 Пустое тело функции.
```

<a id="sym-1264162"></a>

## Verse::VTaskGroup::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskGroup.h, строка 23 · function

```
AUTORTFM_OPEN VTaskGroup & Verse::VTaskGroup::New(FAllocationContext Context)
```

Границы Ctags · строки 23–28

```
27 Возвращает *new (Context.Allocate(FHeap::DestructorAndCensusSpace, sizeof(VTaskGroup))) VTaskGroup(Context)
```

<a id="sym-1264163"></a>

## Verse::VTaskGroup::HasActiveTasks

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskGroup.h, строка 31 · prototype

```
AUTORTFM_OPEN bool Verse::VTaskGroup::HasActiveTasks() const
```

Комментарий исходника

```
Reports if there are any active tasks in the group; analogous to `GetNumActive() > 0`.
```

<a id="sym-1264164"></a>

## Verse::VTaskGroup::GetNumActive

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskGroup.h, строка 34 · prototype

```
AUTORTFM_OPEN int64 Verse::VTaskGroup::GetNumActive() const
```

Комментарий исходника

```
Reports the number of tasks in the group. The exact number is considered an implementation detail and is meant for use in unit tests.
```

<a id="sym-1264165"></a>

## Verse::VTaskGroup::AddTask

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskGroup.h, строка 37 · prototype

```
AUTORTFM_DISABLE bool Verse::VTaskGroup::AddTask(FAllocationContext,VTask & Task)
```

Комментарий исходника

```
If the passed-in VTask is top-level, adds it to the task group and returns true; returns false otherwise.
```

<a id="sym-1264166"></a>

## Verse::VTaskGroup::RemoveTask

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskGroup.h, строка 40 · prototype

```
AUTORTFM_DISABLE bool Verse::VTaskGroup::RemoveTask(FAllocationContext,VTask & Task)
```

Комментарий исходника

```
Removes a VTask from the group. Does not terminate or otherwise affect the task itself. Returns true if the VTask was contained in the group.
```

<a id="sym-1264167"></a>

## Verse::VTaskGroup::AddTaskTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskGroup.h, строка 43 · prototype

```
bool Verse::VTaskGroup::AddTaskTransactionally(FAllocationContext,VTask & Task)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250136)

Комментарий исходника

```
If the passed-in VTask is top-level, adds it to the task group (transactionally) and returns true; returns false otherwise.
```

<a id="sym-1264168"></a>

## Verse::VTaskGroup::RemoveTaskTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskGroup.h, строка 46 · prototype

```
bool Verse::VTaskGroup::RemoveTaskTransactionally(FAllocationContext,VTask & Task)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250139)

Комментарий исходника

```
Removes a VTask from the group. Supports rollback. Does not terminate or otherwise affect the task itself. Returns true if the VTask was contained in the group.
```

<a id="sym-1264169"></a>

## Verse::VTaskGroup::TerminateAll

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskGroup.h, строка 49 · prototype

```
AUTORTFM_DISABLE void Verse::VTaskGroup::TerminateAll(FAllocationContext Context)
```

Комментарий исходника

```
Terminates every VTask in the group. This is not safe to do when VTasks are running; only terminate at the top level, or during unwinding.
```

<a id="sym-1264170"></a>

## Verse::VTaskGroup::VTaskGroup

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskGroup.h, строка 52 · function

```
AUTORTFM_OPEN Verse::VTaskGroup::VTaskGroup(FAllocationContext Context)
```

Границы Ctags · строки 52–55

```
54 Пустое тело функции.
```

<a id="sym-1264171"></a>

## Verse::VTaskGroup::GetAnyTask

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskGroup.h, строка 57 · prototype

```
AUTORTFM_DISABLE VTask * Verse::VTaskGroup::GetAnyTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-1264172"></a>

## Verse::VTaskGroup::ConductCensusImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskGroup.h, строка 59 · prototype

```
AUTORTFM_DISABLE void Verse::VTaskGroup::ConductCensusImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1264173"></a>

## Verse::VTaskNativeHook::Invoke

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskNativeHook.h, строка 29 · function

```
void Verse::VTaskNativeHook::Invoke(FAllocationContext Context,VTask * Task)
```

Передаёт управление Invoker с аргументами Context, this, Task. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Invoker(Context, this, Task)
```

<a id="sym-1264174"></a>

## Verse::VTaskNativeHook::InvokeTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskNativeHook.h, строка 33 · function

```
void Verse::VTaskNativeHook::InvokeTransactionally(FAllocationContext Context,VTask * Task)
```

Передаёт управление TransactionalInvoker с аргументами Context, this, Task. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает TransactionalInvoker(Context, this, Task)
```

<a id="sym-1264175"></a>

## Verse::VTaskNativeHook::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskNativeHook.h, строка 42 · prototype

```
requires (!TIsTFunction<FunctorTypeDecayed>::Value && std::is_invocable_r_v<void,FunctorTypeDecayed,FAllocationContext,VTask * >)VTaskNativeHook & Verse::VTaskNativeHook::New(FAllocationContext Context,AUTORTFM_IMPLICIT_ENABLE FunctorType && Func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264176"></a>

## Verse::VTaskNativeHook::NewOpen

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskNativeHook.h, строка 46 · prototype

```
requires (!TIsTFunction<FunctorTypeDecayed>::Value && std::is_invocable_r_v<void,FunctorTypeDecayed,FAllocationContext,VTask * >)VTaskNativeHook & Verse::VTaskNativeHook::NewOpen(FAllocationContext Context,AUTORTFM_IMPLICIT_DISABLE FunctorType && Func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264177"></a>

## Verse::VTaskNativeHook::__anon3ad9a73b0102

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskNativeHook.h, строка 54 · function

```
Verse::VTaskNativeHook::__anon3ad9a73b0102(FAllocationContext, VTaskNativeHook*, VTask*)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — []
54 Вызывает VERSE_UNREACHABLE()
```

<a id="sym-1264178"></a>

## Verse::VTaskNativeHook::__anon3ad9a73b0202

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskNativeHook.h, строка 55 · function

```
Verse::VTaskNativeHook::__anon3ad9a73b0202(FAllocationContext, VTaskNativeHook*, VTask*)
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — []
55 Вызывает VERSE_UNREACHABLE()
```

<a id="sym-1264179"></a>

## Verse::VTaskNativeHook::__anon3ad9a73b0302

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskNativeHook.h, строка 56 · function

```
Verse::VTaskNativeHook::__anon3ad9a73b0302(VTaskNativeHook*)
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — []
56 Пустое тело функции.
```

<a id="sym-1264180"></a>

## Verse::VTaskNativeHook::VTaskNativeHook

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskNativeHook.h, строка 52 · function

```
Verse::VTaskNativeHook::VTaskNativeHook(FAllocationContext Context)
```

AST · строки 52–58

```
53 Инициализирует — : VCell(Context, &GlobalTrivialEmergentType.Get(Context)) , Invoker([](FAllocationContext, VTaskNativeHook*, VTask*) { VERSE_UNREACHABLE(); }) , TransactionalInvoker([](FAllocationContext, VTaskNativeHook*, VTask*) { VERSE_UNREACHABLE(); }) , Destructor([](VTaskNativeHook*) {})
57 Пустое тело функции.
```

<a id="sym-1264181"></a>

## Verse::VTaskNativeHook::~VTaskNativeHook

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskNativeHook.h, строка 60 · function

```
Verse::VTaskNativeHook::~VTaskNativeHook()
```

Передаёт управление Destructor с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает Destructor(this)
```

<a id="sym-1264182"></a>

## Verse::TTaskNativeHook::TTaskNativeHook

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskNativeHook.h, строка 74 · function

```
AUTORTFM_DISABLE Verse::TTaskNativeHook::TTaskNativeHook(FAllocationContext Context,FunctorType && InFunc)
```

Границы Ctags · строки 74–87

```
78 Если (bTransactional)
80   Вызывает AutoRTFM::RecordOpenWrite(&Invoker)
81   Вызывает AutoRTFM::RecordOpenWrite(&TransactionalInvoker)
82   Вызывает AutoRTFM::RecordOpenWrite(&Destructor)
84 Записывает в Invoker значение InvokerImpl
85 Записывает в TransactionalInvoker значение TransactionalInvokerImpl
86 Записывает в Destructor значение DestructorImpl
```

<a id="sym-1264183"></a>

## Verse::TTaskNativeHook::InvokerImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskNativeHook.h, строка 89 · function

```
void Verse::TTaskNativeHook::InvokerImpl(FAllocationContext Context,VTaskNativeHook * InThis,VTask * Task)
```

AST · строки 89–94

```
91 Объявляет — TTaskNativeHook* This = static_cast<TTaskNativeHook*>(InThis);
92 Вызывает This->Func.GetValue()(Context, Task)
93 Вызывает This->Func.Reset()
```

<a id="sym-1264184"></a>

## Verse::TTaskNativeHook::TransactionalInvokerImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskNativeHook.h, строка 96 · function

```
AUTORTFM_DISABLE void Verse::TTaskNativeHook::TransactionalInvokerImpl(FAllocationContext Context,VTaskNativeHook * This,VTask * Task)
```

AST · строки 96–100

```
98 Объявляет — AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([&] { InvokerImpl(Context, This, Task); });
99 Вызывает V_DIE_UNLESS(Status == AutoRTFM::ETransactionStatus::Executing)
```

<a id="sym-1264185"></a>

## Verse::TTaskNativeHook::TransactionalInvokerImpl::__anon3ad9a73b0402

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskNativeHook.h, строка 98 · function

```
Verse::TTaskNativeHook::TransactionalInvokerImpl::__anon3ad9a73b0402
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [&]
98 Вызывает InvokerImpl(Context, This, Task)
```

<a id="sym-1264186"></a>

## Verse::TTaskNativeHook::DestructorImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskNativeHook.h, строка 102 · function

```
void Verse::TTaskNativeHook::DestructorImpl(VTaskNativeHook * This)
```

AST · строки 102–106

```
105 Вызывает static_cast<TTaskNativeHook*>(This)->Func.~TOptional()
```

<a id="sym-1264187"></a>

## Verse::TTaskNativeHook::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskNativeHook.h, строка 109 · function

```
AUTORTFM_DISABLE TTaskNativeHook & Verse::TTaskNativeHook::New(FAllocationContext Context,FunctorType && InFunc)
```

Границы Ctags · строки 109–116

```
111 Объявляет — std::byte* Allocation = std::is_trivially_destructible_v<FunctorTypeDecayed> ? Context.AllocateFastCell(sizeof(TTaskNativeHook)) : Context.Allocate(FHeap::DestructorSpace, sizeof(TTaskNativeHook));
115 Возвращает *new (Allocation) TTaskNativeHook(Context, Forward<FunctorType>(InFunc))
```

<a id="sym-1264188"></a>

## Verse::VTaskNativeHook::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskNativeHook.h, строка 123 · function

```
requires (!TIsTFunction<FunctorTypeDecayed>::Value && std::is_invocable_r_v<void,FunctorTypeDecayed,FAllocationContext,VTask * >)VTaskNativeHook & Verse::VTaskNativeHook::New(FAllocationContext Context,FunctorType && Func)
```

Границы Ctags · строки 123–131

```
125 Ветка препроцессора — #if UE_AUTORTFM_ENABLED
126   Объявляет — static constexpr autortfm_mode FunctorTypeAutoRTFMMode = AutoRTFM::CallMode<FunctorType, FAllocationContext, VTask*>;
127   Операция — static_assert(!AutoRTFM::IsDisabled(FunctorTypeAutoRTFMMode), "FunctorType must not be AutoRTFM-disabled");
130 Возвращает TTaskNativeHook<FunctorTypeDecayed, /*bTransactional*/ true>::New(Context, Forward<FunctorType>(Func))
```

<a id="sym-1264189"></a>

## Verse::VTaskNativeHook::NewOpen

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskNativeHook.h, строка 135 · function

```
requires (!TIsTFunction<FunctorTypeDecayed>::Value && std::is_invocable_r_v<void,FunctorTypeDecayed,FAllocationContext,VTask * >)VTaskNativeHook & Verse::VTaskNativeHook::NewOpen(FAllocationContext Context,FunctorType && Func)
```

Границы Ctags с фрагментами · строки 135–146

```
137 Операция — struct FOpenFunctor { FunctorTypeDecayed Func; AUTORTFM_OPEN void operator()(FAllocationContext Context, VTask* Task) { Func(Context, Task); } }
145 Возвращает TTaskNativeHook<FOpenFunctor, /*bTransactional*/ false>::New(Context, FOpenFunctor(Forward<FunctorType>(Func)))
```

<a id="sym-1264190"></a>

## Verse::VTaskNativeHook::NewOpen::FOpenFunctor::operator ()

Source/Runtime/CoreUObject/Public/VerseVM/VVMTaskNativeHook.h, строка 140 · function

```
AUTORTFM_OPEN void Verse::VTaskNativeHook::NewOpen::FOpenFunctor::operator ()(FAllocationContext Context,VTask * Task)
```

Передаёт управление Func с аргументами Context, Task. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает Func(Context, Task)
```

<a id="sym-1264191"></a>

## Verse::AppendVerseToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMTextPrinting.h, строка 13 · prototype

```
void Verse::AppendVerseToString(FUtf8StringBuilderBase & Builder,UTF8CHAR Char)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250148)

<a id="sym-1264192"></a>

## Verse::AppendVerseToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMTextPrinting.h, строка 14 · prototype

```
void Verse::AppendVerseToString(FUtf8StringBuilderBase & Builder,UTF32CHAR Char)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250149)

<a id="sym-1264193"></a>

## Verse::AppendVerseToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMTextPrinting.h, строка 15 · prototype

```
void Verse::AppendVerseToString(FUtf8StringBuilderBase & Builder,FUtf8StringView String)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250150)

<a id="sym-1264194"></a>

## Verse::VerseToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMTextPrinting.h, строка 17 · prototype

```
FUtf8String Verse::VerseToString(UTF8CHAR Char)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264195"></a>

## Verse::VerseToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMTextPrinting.h, строка 18 · prototype

```
FUtf8String Verse::VerseToString(UTF32CHAR Char)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264196"></a>

## Verse::VerseToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMTextPrinting.h, строка 19 · prototype

```
FUtf8String Verse::VerseToString(FUtf8StringView String)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264197"></a>

## Verse::FThreadLocalContextHolder::FThreadLocalContextHolder

Source/Runtime/CoreUObject/Public/VerseVM/VVMThreadLocalContextHolder.h, строка 16 · prototype

```
Verse::FThreadLocalContextHolder::FThreadLocalContextHolder()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1264198"></a>

## Verse::FThreadLocalContextHolder::~FThreadLocalContextHolder

Source/Runtime/CoreUObject/Public/VerseVM/VVMThreadLocalContextHolder.h, строка 17 · prototype

```
Verse::FThreadLocalContextHolder::~FThreadLocalContextHolder()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250154)

<a id="sym-1264199"></a>

## Verse::FThreadLocalContextHolder::Set

Source/Runtime/CoreUObject/Public/VerseVM/VVMThreadLocalContextHolder.h, строка 19 · function

```
void Verse::FThreadLocalContextHolder::Set(FContextImpl * InContext)
```

AST · строки 19–24

```
21 Вызывает V_DIE_IF(Context)
22 Вызывает V_DIE_UNLESS(InContext)
23 Записывает в Context значение InContext
```

<a id="sym-1264200"></a>

## Verse::FThreadLocalContextHolder::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMThreadLocalContextHolder.h, строка 26 · function

```
FContextImpl * Verse::FThreadLocalContextHolder::Get() const
```

AST · строки 26–29

```
28 Возвращает Context
```

<a id="sym-1264201"></a>

## Verse::FWriteLog::FWriteLog

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 27 · prototype

```
Verse::FWriteLog::FWriteLog(const FWriteLog &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1264202"></a>

## Verse::FWriteLog::FWriteLog

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 29 · prototype

```
Verse::FWriteLog::FWriteLog(FWriteLog &&)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1264203"></a>

## Verse::FWriteLog::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 31 · prototype

```
FWriteLog & Verse::FWriteLog::operator =(const FWriteLog &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1264204"></a>

## Verse::FWriteLog::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 33 · prototype

```
FWriteLog & Verse::FWriteLog::operator =(FWriteLog &&)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1264205"></a>

## Verse::FWriteLog::~FWriteLog

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 35 · prototype

```
Verse::FWriteLog::~FWriteLog()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1264206"></a>

## Verse::FWriteLog::FWriteLog

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 37 · function

```
Verse::FWriteLog::FWriteLog()
```

AST · строки 37–41

```
39 Вызывает checkSlow(IsInline())
40 Вызывает std::memset(Table, 0, InitialCapacity * sizeof(uint64))
```

<a id="sym-1264207"></a>

## Verse::FWriteLog::Append

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 43 · function

```
void Verse::FWriteLog::Append(FAllocationContext Context,FWriteLog & Child)
```

AST · строки 43–49

```
45 Цикл — for (uint32 I = 0, Last = Child.Num; I != Last; ++I)
47   Вызывает AddImpl(Context, Child.Log[I])
```

<a id="sym-1264208"></a>

## Verse::FWriteLog::Backtrack

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 51 · function

```
void Verse::FWriteLog::Backtrack(FAccessContext Context)
```

AST · строки 51–57

```
53 Цикл — for (uint32 I = 0, Last = Num; I != Last; ++I)
55   Вызывает Log[I].Backtrack(Context)
```

<a id="sym-1264209"></a>

## Verse::FWriteLog::Empty

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 59 · function

```
void Verse::FWriteLog::Empty()
```

AST · строки 59–69

```
61 Если (IsInline())
63   Вызывает EmptyInlineHashTable()
65 Иначе
67   Вызывает EmptyHashTable()
```

<a id="sym-1264210"></a>

## Verse::FWriteLog::AddImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 72 · function

```
void Verse::FWriteLog::AddImpl(FAllocationContext Context,T Entry)
```

AST · строки 72–83

```
74 Вызывает checkSlow(Entry.Key() != 0)
75 Если (IsInline())
77   Вызывает AddToInlineHashTable(Context, Entry)
79 Иначе
81   Вызывает AddToHashTable(Context, Entry)
```

<a id="sym-1264211"></a>

## Verse::FWriteLog::IsInline

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 86 · function

```
V_FORCEINLINE bool Verse::FWriteLog::IsInline()
```

Результат определяет оператор == для левого операнда Table и правого операнда InlineTable.

AST · строки 86–86

```
86 Возвращает Table == InlineTable
```

<a id="sym-1264212"></a>

## Verse::FWriteLog::ShouldGrowTable

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 88 · function

```
V_FORCEINLINE bool Verse::FWriteLog::ShouldGrowTable()
```

AST · строки 88–91

```
90 Возвращает 2 * Num > TableCapacity
```

<a id="sym-1264213"></a>

## Verse::FWriteLog::FindBucket

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 93 · function

```
uint64 & Verse::FWriteLog::FindBucket(uint64 Entry,uint64 * Table,uint32 Capacity,bool & bIsNewEntry)
```

Границы Ctags · строки 93–108

```
95 Вызывает checkSlow(Capacity && (Capacity & (Capacity - 1)) == 0)
97 Объявляет — uint32 Mask = Capacity - 1;
98 Объявляет — uint32 Index = ::GetTypeHash(Entry) & Mask;
99 Цикл — for (;;)
101   Если (!Table[Index] || Table[Index] == Entry)
103     Записывает в bIsNewEntry значение !Table[Index]
104     Возвращает Table[Index]
106   Записывает в Index значение (Index + 1) & Mask
```

<a id="sym-1264214"></a>

## Verse::FWriteLog::GrowTable

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 110 · function

```
FORCENOINLINE void Verse::FWriteLog::GrowTable(FAllocationContext Context)
```

AST · строки 110–130

```
112 Объявляет — uint32 NewCapacity = TableCapacity * 2;
113 Если (TableCapacity == InitialCapacity)
115   Обновляет NewCapacity операцией *= с 2
118 Объявляет — std::size_t AllocationSize = sizeof(uint64) * NewCapacity;
119 Объявляет — uint64* NewTable = BitCast<uint64*>(Context.AllocateAuxCell(AllocationSize));
120 Вызывает std::memset(NewTable, 0, AllocationSize)
122 Цикл — for (uint32 I = 0, Last = Num; I != Last; ++I)
124   Объявляет — bool bIsNewEntry;
125   Записывает в FindBucket(Log[I].Key(), NewTable, NewCapacity, bIsNewEntry) значение Log[I].Key()
128 Записывает в TableCapacity значение NewCapacity
129 Записывает в Table значение NewTable
```

<a id="sym-1264215"></a>

## Verse::FWriteLog::AddToInlineHashTable

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 132 · function

```
void Verse::FWriteLog::AddToInlineHashTable(FAllocationContext Context,T Entry)
```

AST · строки 132–150

```
134 Цикл — for (uint32 I = 0, Last = InitialCapacity; I != Last; ++I)
136   Если (!Table[I])
138     Записывает в Table[I] значение Entry.Key()
139     Вызывает AppendToLog(Context, Entry)
140     Завершает вызов без значения
142   Если (Entry.Key() == Table[I])
144     Завершает вызов без значения
148 Вызывает GrowTable(Context)
149 Вызывает AddToHashTable(Context, Entry)
```

<a id="sym-1264216"></a>

## Verse::FWriteLog::AddToHashTable

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 152 · function

```
void Verse::FWriteLog::AddToHashTable(FAllocationContext Context,T Entry)
```

AST · строки 152–165

```
154 Объявляет — bool bIsNewEntry;
155 Объявляет — uint64& Bucket = FindBucket(Entry.Key(), Table, TableCapacity, bIsNewEntry);
156 Если (bIsNewEntry)
158   Записывает в Bucket значение Entry.Key()
159   Вызывает AppendToLog(Context, Entry)
160   Если (ShouldGrowTable())
162     Вызывает GrowTable(Context)
```

<a id="sym-1264217"></a>

## Verse::FWriteLog::EmptyInlineHashTable

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 167 · function

```
void Verse::FWriteLog::EmptyInlineHashTable()
```

AST · строки 167–173

```
169 Вызывает std::memset(Table, 0, InitialCapacity * sizeof(uint64))
170 Записывает в Num значение 0
171 Записывает в TableCapacity значение InitialCapacity
172 Записывает в LogCapacity значение InitialCapacity
```

<a id="sym-1264218"></a>

## Verse::FWriteLog::EmptyHashTable

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 175 · function

```
void Verse::FWriteLog::EmptyHashTable()
```

AST · строки 175–180

```
177 Записывает в Table значение InlineTable
178 Записывает в Log значение BitCast<T*>(static_cast<char*>(InlineLog))
179 Вызывает EmptyInlineHashTable()
```

<a id="sym-1264219"></a>

## Verse::FWriteLog::AppendToLog

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 182 · function

```
void Verse::FWriteLog::AppendToLog(FAllocationContext Context,T Entry)
```

AST · строки 182–195

```
184 Если (Num == LogCapacity)
186   Объявляет — uint32 NewCapacity = LogCapacity * 2;
187   Объявляет — T* NewLog = BitCast<T*>(Context.AllocateAuxCell(NewCapacity * sizeof(T)));
188   Вызывает std::memcpy(NewLog, Log, Num * sizeof(T))
189   Записывает в LogCapacity значение NewCapacity
190   Записывает в Log значение NewLog
193 Операция — new (Log + Num) T{::MoveTemp(Entry)}
194 Операция — ++Num
```

<a id="sym-1264220"></a>

## Verse::FTrailLogEntry::FTrailLogEntry

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 222 · function

```
Verse::FTrailLogEntry::FTrailLogEntry(VPlaceholder::EMode & Mode)
```

AST · строки 222–227

```
223 Инициализирует — : Ptr{&Mode} , Value{static_cast<uint64>(Mode)} , Type{EType::Mode}
226 Пустое тело функции.
```

<a id="sym-1264221"></a>

## Verse::FTrailLogEntry::FTrailLogEntry

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 229 · function

```
Verse::FTrailLogEntry::FTrailLogEntry(TWriteBarrier<VValue> & InValue)
```

AST · строки 229–234

```
230 Инициализирует — : Ptr{&InValue} , Value{InValue.Get().GetEncodedBits()} , Type{EType::Value}
233 Пустое тело функции.
```

<a id="sym-1264222"></a>

## Verse::FTrailLogEntry::FTrailLogEntry

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 237 · function

```
Verse::FTrailLogEntry::FTrailLogEntry(VCell * InValue)
```

AST · строки 237–242

```
238 Инициализирует — : Ptr{InValue} , Value{InValue->EmergentTypeOffset} , Type{EType::EmergentType}
241 Пустое тело функции.
```

<a id="sym-1264223"></a>

## Verse::FTrailLogEntry::Key

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 244 · function

```
uint64 Verse::FTrailLogEntry::Key() const
```

AST · строки 244–247

```
246 Возвращает reinterpret_cast<uint64>(Ptr)
```

<a id="sym-1264224"></a>

## Verse::FTrailLogEntry::Backtrack

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 249 · function

```
void Verse::FTrailLogEntry::Backtrack(FAccessContext Context)
```

AST · строки 249–267

```
251 Если (Type == EType::Mode)
253   Записывает в *static_cast<EMode*>(Ptr) значение static_cast<EMode>(Value)
255 Иначе
255   Если (Type == EType::Value)
257     Вызывает static_cast<TWriteBarrier<VValue>*>(Ptr)->Set(Context, VValue::Decode(Value))
259   Иначе
259     Если (Type == EType::EmergentType)
261       Вызывает static_cast<VCell*>(Ptr)->SetEmergentType(Context, static_cast<uint32>(Value))
263     Иначе
265       Вызывает V_DIE("Unknown FTrailLogEntry::EType encountered!")
```

<a id="sym-1264225"></a>

## Verse::FTrailLog::Add

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 279 · function

```
void Verse::FTrailLog::Add(FAllocationContext Context,VPlaceholder::EMode & Mode)
```

Передаёт управление AddImpl с аргументами Context, FTrailLogEntry{Mode}. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает AddImpl(Context, FTrailLogEntry{Mode})
```

<a id="sym-1264226"></a>

## Verse::FTrailLog::Add

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 284 · function

```
void Verse::FTrailLog::Add(FAllocationContext Context,TWriteBarrier<VValue> & Value)
```

Передаёт управление AddImpl с аргументами Context, FTrailLogEntry{Value}. Сам вызов записан как отдельная инструкция.

AST · строки 284–287

```
286 Вызывает AddImpl(Context, FTrailLogEntry{Value})
```

<a id="sym-1264227"></a>

## Verse::FTrailLog::Add

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 289 · function

```
void Verse::FTrailLog::Add(FAllocationContext Context,VCell * Value)
```

Передаёт управление AddImpl с аргументами Context, FTrailLogEntry{Value}. Сам вызов записан как отдельная инструкция.

AST · строки 289–292

```
291 Вызывает AddImpl(Context, FTrailLogEntry{Value})
```

<a id="sym-1264228"></a>

## Verse::FTrail::FTrail

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 297 · function

```
Verse::FTrail::FTrail(FTrail * Parent)
```

AST · строки 297–300

```
298 Инициализирует — : Parent(Parent)
299 Пустое тело функции.
```

<a id="sym-1264229"></a>

## Verse::FTrail::GetParent

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 302 · function

```
FTrail * Verse::FTrail::GetParent() const
```

AST · строки 302–305

```
304 Возвращает Parent
```

<a id="sym-1264230"></a>

## Verse::FTrail::Exit

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 307 · function

```
void Verse::FTrail::Exit(FAllocationContext Context)
```

AST · строки 307–314

```
309 Если (Parent)
311   Вызывает Parent->Log.Append(Context, Log)
313 Вызывает Log.Empty()
```

<a id="sym-1264231"></a>

## Verse::FTrail::LogBeforeWrite

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 316 · function

```
void Verse::FTrail::LogBeforeWrite(FAllocationContext Context,VPlaceholder::EMode & Mode)
```

Передаёт управление Log.Add с аргументами Context, Mode. Сам вызов записан как отдельная инструкция.

AST · строки 316–319

```
318 Вызывает Log.Add(Context, Mode)
```

<a id="sym-1264232"></a>

## Verse::FTrail::LogBeforeWrite

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 321 · function

```
void Verse::FTrail::LogBeforeWrite(FAllocationContext Context,TWriteBarrier<VValue> & Value)
```

Передаёт управление Log.Add с аргументами Context, Value. Сам вызов записан как отдельная инструкция.

AST · строки 321–324

```
323 Вызывает Log.Add(Context, Value)
```

<a id="sym-1264233"></a>

## Verse::FTrail::LogEmergentTypeBeforeWrite

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 326 · function

```
void Verse::FTrail::LogEmergentTypeBeforeWrite(FAllocationContext Context,VCell * Value)
```

Передаёт управление Log.Add с аргументами Context, Value. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает Log.Add(Context, Value)
```

<a id="sym-1264234"></a>

## Verse::FTransactionLogEntry::Key

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 337 · function

```
uintptr_t Verse::FTransactionLogEntry::Key()
```

Возвращает результат Slot.RawPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–337

```
337 Возвращает Slot.RawPtr()
```

<a id="sym-1264235"></a>

## Verse::FTransactionLogEntry::FTransactionLogEntry

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 347 · function

```
Verse::FTransactionLogEntry::FTransactionLogEntry(TWriteBarrier<VValue> & InSlot,VValue OldValue)
```

AST · строки 347–351

```
348 Инициализирует — : Slot(&InSlot) , OldValue(OldValue.GetEncodedBits())
350 Пустое тело функции.
```

<a id="sym-1264236"></a>

## Verse::FTransactionLogEntry::FTransactionLogEntry

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 354 · function

```
Verse::FTransactionLogEntry::FTransactionLogEntry(TWriteBarrier<T> & InSlot,T * OldValue)
```

AST · строки 354–358

```
355 Инициализирует — : Slot(reinterpret_cast<TWriteBarrier<VCell>*>(&InSlot)) , OldValue(BitCast<uint64>(OldValue))
357 Пустое тело функции.
```

<a id="sym-1264237"></a>

## Verse::FTransactionLogEntry::FTransactionLogEntry

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 360 · function

```
Verse::FTransactionLogEntry::FTransactionLogEntry(TWriteBarrier<TAux<void>> & InSlot,TAux<void> OldValue)
```

AST · строки 360–364

```
361 Инициализирует — : Slot(&InSlot) , OldValue(BitCast<uint64>(OldValue.GetPtr()))
363 Пустое тело функции.
```

<a id="sym-1264238"></a>

## Verse::FTransactionLogEntry::Backtrack

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 366 · function

```
void Verse::FTransactionLogEntry::Backtrack(FAccessContext Context)
```

AST · строки 366–383

```
368 Если (Slot.Is<TWriteBarrier<VValue>*>())
370   Объявляет — TWriteBarrier<VValue>* ValueSlot = Slot.As<TWriteBarrier<VValue>*>();
371   Вызывает ValueSlot->Set(Context, VValue::Decode(OldValue))
373 Иначе
373   Если (Slot.Is<TWriteBarrier<TAux<void>>*>())
375     Объявляет — TWriteBarrier<TAux<void>>* AuxSlot = Slot.As<TWriteBarrier<TAux<void>>*>();
376     Вызывает AuxSlot->Set(Context, TAux<void>(BitCast<void*>(OldValue)))
378   Иначе
380     Объявляет — TWriteBarrier<VCell>* ValueSlot = Slot.As<TWriteBarrier<VCell>*>();
381     Вызывает ValueSlot->Set(Context, BitCast<VCell*>(OldValue))
```

<a id="sym-1264239"></a>

## Verse::FTransaction::IsActive

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 407 · function

```
bool Verse::FTransaction::IsActive() const
```

Результат определяет оператор == для левого операнда State и правого операнда EState::Active.

AST · строки 407–407

```
407 Возвращает State == EState::Active
```

<a id="sym-1264240"></a>

## Verse::FTransaction::Start

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 424 · function

```
void Verse::FTransaction::Start(FRunningContext Context)
```

AST · строки 424–433

```
426 Вызывает V_DIE_UNLESS(State == EState::Constructed)
427 Вызывает DieUnlessTransactionIDIsZero()
428 Вызывает AutoRTFM::StartTransaction()
429 Записывает в Parent значение Context.CurrentTransaction()
430 Вызывает Context.SetCurrentTransaction(this)
431 Вызывает SnapshotTransactionID()
432 Записывает в State значение EState::Active
```

<a id="sym-1264241"></a>

## Verse::FTransaction::Commit

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 442 · function

```
void Verse::FTransaction::Commit(FRunningContext Context)
```

AST · строки 442–449

```
444 Вызывает V_DIE_UNLESS(State == EState::Active)
445 Вызывает DieUnlessTransactionIDsMatch()
446 Вызывает AutoRTFM::CommitTransaction()
447 Вызывает Context.SetCurrentTransaction(Parent)
448 Записывает в State значение EState::Committed
```

<a id="sym-1264242"></a>

## Verse::FTransaction::Abort

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 469 · function

```
void Verse::FTransaction::Abort(FAccessContext Context)
```

AST · строки 469–485

```
471 Вызывает V_DIE_UNLESS(State == EState::Active)
472 Записывает в State значение EState::Aborted
473 Вызывает Context.SetCurrentTransaction(Parent)
474 Если (AbortMode == EAbortMode::Default)
476   Вызывает DieUnlessTransactionIDsMatch()
477   Вызывает AutoRTFM::AbortTransaction()
479 Иначе
482   Вызывает DieIfTransactionIDsMatch()
484 Вызывает ClearTransactionID()
```

<a id="sym-1264243"></a>

## Verse::FTransaction::SnapshotTransactionID

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 489 · function

```
void Verse::FTransaction::SnapshotTransactionID()
```

AST · строки 489–494

```
491 Ветка препроцессора — #if ENABLE_VVM_TRANSACTION_ID_VALIDATION
492   Записывает в AutoRTFMTransactionID значение AutoRTFM::CurrentTransactionID()
```

<a id="sym-1264244"></a>

## Verse::FTransaction::ClearTransactionID

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 498 · function

```
void Verse::FTransaction::ClearTransactionID()
```

AST · строки 498–503

```
500 Ветка препроцессора — #if ENABLE_VVM_TRANSACTION_ID_VALIDATION
501   Записывает в AutoRTFMTransactionID значение 0
```

<a id="sym-1264245"></a>

## Verse::FTransaction::DieUnlessTransactionIDIsZero

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 507 · function

```
void Verse::FTransaction::DieUnlessTransactionIDIsZero() const
```

AST с фрагментами · строки 507–512

```
509 Ветка препроцессора — #if ENABLE_VVM_TRANSACTION_ID_VALIDATION
510   Вызывает V_DIE_UNLESS(AutoRTFMTransactionID == 0)
```

<a id="sym-1264246"></a>

## Verse::FTransaction::DieUnlessTransactionIDsMatch

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 516 · function

```
void Verse::FTransaction::DieUnlessTransactionIDsMatch() const
```

AST с фрагментами · строки 516–521

```
518 Ветка препроцессора — #if ENABLE_VVM_TRANSACTION_ID_VALIDATION
519   Вызывает V_DIE_UNLESS(AutoRTFMTransactionID == AutoRTFM::CurrentTransactionID())
```

<a id="sym-1264247"></a>

## Verse::FTransaction::DieIfTransactionIDsMatch

Source/Runtime/CoreUObject/Public/VerseVM/VVMTransaction.h, строка 525 · function

```
void Verse::FTransaction::DieIfTransactionIDsMatch() const
```

AST · строки 525–530

```
527 Ветка препроцессора — #if ENABLE_VVM_TRANSACTION_ID_VALIDATION
528   Вызывает V_DIE_IF(AutoRTFMTransactionID == AutoRTFM::CurrentTransactionID())
```

<a id="sym-1264248"></a>

## Verse::TIntrusiveTree::TIntrusiveTree

Source/Runtime/CoreUObject/Public/VerseVM/VVMTree.h, строка 19 · function

```
Verse::TIntrusiveTree::TIntrusiveTree(FAccessContext Context,DerivedType * Parent,EWriteMode WriteMode=EWriteMode::Default)
```

AST · строки 19–34

```
20 Инициализирует — : Parent(Context, Parent)
22 Выбор ветви — switch (WriteMode)
24   Ветка EWriteMode::Default
25     Вызывает AttachToParent<EWriteMode::Default>(Context)
26     Выходит из ближайшего цикла или switch — break;
27   Ветка EWriteMode::NonTransactional
28     Вызывает AttachToParent<EWriteMode::NonTransactional>(Context)
29     Выходит из ближайшего цикла или switch — break;
30   Ветка EWriteMode::Transactional
31     Вызывает AttachToParent<EWriteMode::Transactional>(Context)
32     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1264249"></a>

## Verse::TIntrusiveTree::Detach

Source/Runtime/CoreUObject/Public/VerseVM/VVMTree.h, строка 37 · function

```
void Verse::TIntrusiveTree::Detach(FAllocationContext Context)
```

AST · строки 37–56

```
39 Если (Parent && Parent->LastChild.Get() == This())
41   Вызывает V_DIE_IF(Next)
42   Вызывает Parent->LastChild.template Set<WriteMode>(Context, Prev.Get())
44 Если (Prev)
46   Вызывает V_DIE_UNLESS(Prev->Next.Get() == This())
47   Вызывает Prev->Next.template Set<WriteMode>(Context, Next.Get())
49 Если (Next)
51   Вызывает V_DIE_UNLESS(Next->Prev.Get() == This())
52   Вызывает Next->Prev.template Set<WriteMode>(Context, Prev.Get())
54 Вызывает Prev.template Reset<WriteMode>()
55 Вызывает Next.template Reset<WriteMode>()
```

<a id="sym-1264250"></a>

## Verse::TIntrusiveTree::Detach

Source/Runtime/CoreUObject/Public/VerseVM/VVMTree.h, строка 58 · function

```
void Verse::TIntrusiveTree::Detach(FAllocationContext Context)
```

AST · строки 58–61

```
60 Вызывает Detach<EWriteMode::NonTransactional>(::MoveTemp(Context))
```

<a id="sym-1264251"></a>

## Verse::TIntrusiveTree::DetachTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMTree.h, строка 63 · function

```
void Verse::TIntrusiveTree::DetachTransactionally(FAllocationContext Context)
```

AST · строки 63–66

```
65 Вызывает Detach<EWriteMode::Transactional>(::MoveTemp(Context))
```

<a id="sym-1264252"></a>

## Verse::TIntrusiveTree::ForEachInPreOrder

Source/Runtime/CoreUObject/Public/VerseVM/VVMTree.h, строка 71 · function

```
void Verse::TIntrusiveTree::ForEachInPreOrder(FunctionType && Function)
```

AST · строки 71–90

```
73 Если (LIKELY(!LastChild.Get()))
75   Вызывает Function(*This())
76   Завершает вызов без значения
79 Объявляет — TArray<DerivedType*> ToVisit;
80 Вызывает ToVisit.Push(This())
81 Цикл с условием — while (ToVisit.Num())
83   Объявляет — DerivedType* Derived = ToVisit.Pop();
84   Вызывает Function(*Derived)
85   Цикл — for (DerivedType* Child = Derived->LastChild.Get(); Child; Child = Child->Prev.Get())
87     Вызывает ToVisit.Push(Child)
```

<a id="sym-1264253"></a>

## Verse::TIntrusiveTree::This

Source/Runtime/CoreUObject/Public/VerseVM/VVMTree.h, строка 92 · function

```
DerivedType * Verse::TIntrusiveTree::This()
```

AST · строки 92–95

```
94 Возвращает static_cast<DerivedType*>(this)
```

<a id="sym-1264254"></a>

## Verse::TIntrusiveTree::VisitReferencesImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMTree.h, строка 98 · function

```
void Verse::TIntrusiveTree::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 98–104

```
100 Вызывает Visitor.Visit(Parent, TEXT("Parent"))
101 Вызывает Visitor.Visit(LastChild, TEXT("LastChild"))
102 Вызывает Visitor.Visit(Prev, TEXT("Prev"))
103 Вызывает Visitor.Visit(Next, TEXT("Next"))
```

<a id="sym-1264255"></a>

## Verse::TIntrusiveTree::AttachToParent

Source/Runtime/CoreUObject/Public/VerseVM/VVMTree.h, строка 108 · function

```
void Verse::TIntrusiveTree::AttachToParent(FAccessContext Context)
```

AST · строки 108–119

```
110 Если (Parent)
112   Если (Parent->LastChild)
114     Вызывает Prev.template Set<WriteMode>(Context, Parent->LastChild.Get())
115     Вызывает Parent->LastChild->Next.template Set<WriteMode>(Context, This())
117   Вызывает Parent->LastChild.template Set<WriteMode>(Context, This())
```

<a id="sym-1264256"></a>

## Verse::VTupleType::GetMangledName

Source/Runtime/CoreUObject/Public/VerseVM/VVMTupleType.h, строка 25 · function

```
VUniqueString & Verse::VTupleType::GetMangledName() const
```

Границы Ctags · строки 25–25

```
25 Возвращает *MangledName.Get()
```

<a id="sym-1264257"></a>

## Verse::VTupleType::GetElements

Source/Runtime/CoreUObject/Public/VerseVM/VVMTupleType.h, строка 26 · function

```
TArrayView<TWriteBarrier<VValue>> Verse::VTupleType::GetElements()
```

AST · строки 26–26

```
26 Возвращает {Elements, NumElements}
```

<a id="sym-1264258"></a>

## Verse::VTupleType::GetOrCreateUStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMTupleType.h, строка 28 · prototype

```
UVerseStruct * Verse::VTupleType::GetOrCreateUStruct(FAllocationContext Context,UPackage * Package,bool bIsInstanced)
```

[Разбор связанной реализации](symbols-1265.md#sym-1264271)

<a id="sym-1264259"></a>

## Verse::VTupleType::AddUStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMTupleType.h, строка 29 · prototype

```
void Verse::VTupleType::AddUStruct(FAllocationContext,UPackage * Package,UVerseStruct * Struct)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250160)

<a id="sym-1264260"></a>

## Verse::VTupleType::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMTupleType.h, строка 31 · prototype

```
AUTORTFM_DISABLE VTupleType & Verse::VTupleType::New(FAllocationContext Context,VProgram & Program,VUniqueString & InMangledName,int32 InNumElements,bool & bOutNew)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264261"></a>

## Verse::VTupleType::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMTupleType.h, строка 34 · prototype

```
AUTORTFM_DISABLE void Verse::VTupleType::SerializeLayout(FAllocationContext Context,VTupleType * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264262"></a>

## Verse::VTupleType::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMTupleType.h, строка 35 · prototype

```
AUTORTFM_DISABLE void Verse::VTupleType::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264263"></a>

## Verse::VTupleType::ToJSONImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMTupleType.h, строка 37 · prototype

```
AUTORTFM_DISABLE TSharedPtr<FJsonValue> Verse::VTupleType::ToJSONImpl(FRunningContext,EValueJSONFormat,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback,uint32 RecursionDepth=0,FJsonObject * Defs=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264264"></a>

## Verse::VTupleType::FromJSONImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMTupleType.h, строка 38 · prototype

```
AUTORTFM_DISABLE VValue Verse::VTupleType::FromJSONImpl(FRunningContext,const FJsonValue &,EValueJSONFormat,FFromJsonCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264265"></a>

## Verse::VTupleType::VTupleType

Source/Runtime/CoreUObject/Public/VerseVM/VVMTupleType.h, строка 41 · function

```
Verse::VTupleType::VTupleType(FAllocationContext Context,VUniqueString & InMangledName,int32 InNumElements)
```

AST · строки 41–50

```
42 Инициализирует — : VType(Context, &GlobalTrivialEmergentType.Get(Context)) , MangledName(Context, InMangledName) , NumElements(InNumElements)
46 Цикл — for (int32 Index = 0; Index < NumElements; ++Index)
48   Операция — new (&Elements[Index]) TWriteBarrier<VValue>()
```

<a id="sym-1264266"></a>

## Verse::VTupleType::CreateUStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMTupleType.h, строка 52 · prototype

```
UVerseStruct * Verse::VTupleType::CreateUStruct(FAllocationContext Context,UPackage * Package,bool bIsInstanced)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250161)

<a id="sym-1264267"></a>

## Verse::VTupleType::FUStructMapKeyFuncs::Matches

Source/Runtime/CoreUObject/Public/VerseVM/VVMTupleType.h, строка 58 · function

```
bool Verse::VTupleType::FUStructMapKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 58–58

```
58 Возвращает A == B
```

<a id="sym-1264268"></a>

## Verse::VTupleType::FUStructMapKeyFuncs::Matches

Source/Runtime/CoreUObject/Public/VerseVM/VVMTupleType.h, строка 59 · function

```
bool Verse::VTupleType::FUStructMapKeyFuncs::Matches(KeyInitType A,UPackage * B)
```

AST · строки 59–59

```
59 Возвращает A.Get() == B
```

<a id="sym-1264269"></a>

## Verse::VTupleType::FUStructMapKeyFuncs::GetKeyHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMTupleType.h, строка 60 · function

```
uint32 Verse::VTupleType::FUStructMapKeyFuncs::GetKeyHash(KeyInitType Key)
```

AST · строки 60–60

```
60 Возвращает ::PointerHash(Key.Get().AsUObject())
```

<a id="sym-1264270"></a>

## Verse::VTupleType::FUStructMapKeyFuncs::GetKeyHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMTupleType.h, строка 61 · function

```
uint32 Verse::VTupleType::FUStructMapKeyFuncs::GetKeyHash(UPackage * Key)
```

AST · строки 61–61

```
61 Возвращает ::PointerHash(Key)
```

<a id="sym-1264271"></a>

## Verse::VTupleType::GetOrCreateUStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMTupleType.h, строка 69 · function

```
UVerseStruct * Verse::VTupleType::GetOrCreateUStruct(FAllocationContext Context,UPackage * Package,bool bIsInstanced)
```

AST · строки 69–77

```
71 Если (TWriteBarrier<VValue>* Entry = AssociatedUStructs.Find({Context, Package}))
73   Возвращает CastChecked<UVerseStruct>(Entry->Get().AsUObject())
76 Возвращает CreateUStruct(Context, Package, bIsInstanced)
```

<a id="sym-1264272"></a>

## Verse::VType::VType

Source/Runtime/CoreUObject/Public/VerseVM/VVMType.h, строка 28 · prototype

```
Verse::VType::VType(FAllocationContext Context,VEmergentType * Type)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250169)

<a id="sym-1264273"></a>

## Verse::VTrivialType::Initialize

Source/Runtime/CoreUObject/Public/VerseVM/VVMType.h, строка 37 · prototype

```
AUTORTFM_DISABLE void Verse::VTrivialType::Initialize(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264274"></a>

## Verse::VTrivialType::VTrivialType

Source/Runtime/CoreUObject/Public/VerseVM/VVMType.h, строка 40 · prototype

```
Verse::VTrivialType::VTrivialType(FAllocationContext Context)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250172)

<a id="sym-1264275"></a>

## Verse::VAnyType::DECLARE_PRIMITIVE_TYPE_BODY

Source/Runtime/CoreUObject/Public/VerseVM/VVMType.h, строка 108 · prototype

```
Verse::VAnyType::DECLARE_PRIMITIVE_TYPE_BODY(Any)
```

[Одноимённые определения макроса](macros.md#macro-354)

<a id="sym-1264276"></a>

## Verse::VAnyType::SubsumesImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMType.h, строка 111 · prototype

```
bool Verse::VAnyType::SubsumesImpl(FAllocationContext,VValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264277"></a>

## Verse::DECLARE_PRIMITIVE_TYPE

Source/Runtime/CoreUObject/Public/VerseVM/VVMType.h, строка 114 · prototype

```
Verse::DECLARE_PRIMITIVE_TYPE(Void)
```

[Одноимённые определения макроса](macros.md#macro-353)

<a id="sym-1264278"></a>

## Verse::DECLARE_PRIMITIVE_TYPE

Source/Runtime/CoreUObject/Public/VerseVM/VVMType.h, строка 115 · prototype

```
Verse::DECLARE_PRIMITIVE_TYPE(Comparable)
```

[Одноимённые определения макроса](macros.md#macro-353)

<a id="sym-1264279"></a>

## Verse::DECLARE_PRIMITIVE_TYPE

Source/Runtime/CoreUObject/Public/VerseVM/VVMType.h, строка 116 · prototype

```
Verse::DECLARE_PRIMITIVE_TYPE(Logic)
```

[Одноимённые определения макроса](macros.md#macro-353)

<a id="sym-1264280"></a>

## Verse::DECLARE_PRIMITIVE_TYPE

Source/Runtime/CoreUObject/Public/VerseVM/VVMType.h, строка 117 · prototype

```
Verse::DECLARE_PRIMITIVE_TYPE(Rational)
```

[Одноимённые определения макроса](macros.md#macro-353)

<a id="sym-1264281"></a>

## Verse::DECLARE_PRIMITIVE_TYPE

Source/Runtime/CoreUObject/Public/VerseVM/VVMType.h, строка 118 · prototype

```
Verse::DECLARE_PRIMITIVE_TYPE(Char8)
```

[Одноимённые определения макроса](macros.md#macro-353)

<a id="sym-1264282"></a>

## Verse::DECLARE_PRIMITIVE_TYPE

Source/Runtime/CoreUObject/Public/VerseVM/VVMType.h, строка 119 · prototype

```
Verse::DECLARE_PRIMITIVE_TYPE(Char32)
```

[Одноимённые определения макроса](macros.md#macro-353)

<a id="sym-1264283"></a>

## Verse::DECLARE_PRIMITIVE_TYPE

Source/Runtime/CoreUObject/Public/VerseVM/VVMType.h, строка 120 · prototype

```
Verse::DECLARE_PRIMITIVE_TYPE(Range)
```

[Одноимённые определения макроса](macros.md#macro-353)

<a id="sym-1264284"></a>

## Verse::DECLARE_STRUCTURAL_TYPE

Source/Runtime/CoreUObject/Public/VerseVM/VVMType.h, строка 123 · prototype

```
Verse::DECLARE_STRUCTURAL_TYPE(Type,TYPE_FIELDS)
```

[Одноимённые определения макроса](macros.md#macro-369)

<a id="sym-1264285"></a>

## Verse::DECLARE_STRUCTURAL_TYPE

Source/Runtime/CoreUObject/Public/VerseVM/VVMType.h, строка 145 · prototype

```
Verse::DECLARE_STRUCTURAL_TYPE(Option,TYPE_FIELDS)
```

[Одноимённые определения макроса](macros.md#macro-369)

<a id="sym-1264286"></a>

## Verse::DECLARE_PRIMITIVE_TYPE

Source/Runtime/CoreUObject/Public/VerseVM/VVMType.h, строка 157 · prototype

```
Verse::DECLARE_PRIMITIVE_TYPE(Persistable)
```

[Одноимённые определения макроса](macros.md#macro-353)

<a id="sym-1264287"></a>

## Verse::VMapType::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMType.h, строка 171 · function

```
VMapType & Verse::VMapType::New(FAllocationContext Context,VValue KeyType,VValue ValueType)
```

Границы Ctags · строки 171–174

```
173 Возвращает *new (Context.AllocateFastCell(sizeof(VMapType))) VMapType(Context, KeyType, ValueType)
```

<a id="sym-1264288"></a>

## Verse::VMapType::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMType.h, строка 177 · prototype

```
AUTORTFM_DISABLE void Verse::VMapType::SerializeLayout(FAllocationContext Context,VMapType * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264289"></a>

## Verse::VMapType::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMType.h, строка 178 · prototype

```
AUTORTFM_DISABLE void Verse::VMapType::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264290"></a>

## Verse::VMapType::ToJSONImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMType.h, строка 180 · prototype

```
AUTORTFM_DISABLE TSharedPtr<FJsonValue> Verse::VMapType::ToJSONImpl(FRunningContext,EValueJSONFormat,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback,uint32 RecursionDepth,FJsonObject * Defs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264291"></a>

## Verse::VMapType::FromJSONImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMType.h, строка 181 · prototype

```
AUTORTFM_DISABLE VValue Verse::VMapType::FromJSONImpl(FRunningContext,const FJsonValue &,EValueJSONFormat,FFromJsonCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264292"></a>

## Verse::VMapType::VMapType

Source/Runtime/CoreUObject/Public/VerseVM/VVMType.h, строка 184 · function

```
Verse::VMapType::VMapType(FAllocationContext & Context,VValue KeyType,VValue ValueType)
```

AST · строки 184–187

```
185 Инициализирует — : VWeakMapType(Context, KeyType, ValueType, &GlobalTrivialEmergentType.Get(Context))
186 Пустое тело функции.
```

<a id="sym-1264293"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVerseValidation,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1264294"></a>

## Verse::FInitOrValidateUField::FInitOrValidateUField

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 37 · function

```
Verse::FInitOrValidateUField::FInitOrValidateUField(UField * InField,bool bInIsValidating)
```

AST · строки 37–41

```
38 Инициализирует — : Field(InField) , bIsValidating(bInIsValidating)
40 Пустое тело функции.
```

<a id="sym-1264295"></a>

## Verse::FInitOrValidateUField::~FInitOrValidateUField

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 42 · prototype

```
Verse::FInitOrValidateUField::~FInitOrValidateUField()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1264296"></a>

## Verse::FInitOrValidateUField::GetField

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 44 · function

```
UField * Verse::FInitOrValidateUField::GetField() const
```

AST · строки 44–44

```
44 Возвращает Field
```

<a id="sym-1264297"></a>

## Verse::FInitOrValidateUField::AsUEnum

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 46 · function

```
const FInitOrValidateUEnum * Verse::FInitOrValidateUField::AsUEnum() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 46–46

```
46 Возвращает nullptr
```

<a id="sym-1264298"></a>

## Verse::FInitOrValidateUField::AsUVerseEnum

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 47 · function

```
const FInitOrValidateUVerseEnum * Verse::FInitOrValidateUField::AsUVerseEnum() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 47–47

```
47 Возвращает nullptr
```

<a id="sym-1264299"></a>

## Verse::FInitOrValidateUField::AsUStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 48 · function

```
const FInitOrValidateUStruct * Verse::FInitOrValidateUField::AsUStruct() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 48–48

```
48 Возвращает nullptr
```

<a id="sym-1264300"></a>

## Verse::FInitOrValidateUField::AsUScriptStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 49 · function

```
const FInitOrValidateUScriptStruct * Verse::FInitOrValidateUField::AsUScriptStruct() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 49–49

```
49 Возвращает nullptr
```

<a id="sym-1264301"></a>

## Verse::FInitOrValidateUField::AsUVerseStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 50 · function

```
const FInitOrValidateUVerseStruct * Verse::FInitOrValidateUField::AsUVerseStruct() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 50–50

```
50 Возвращает nullptr
```

<a id="sym-1264302"></a>

## Verse::FInitOrValidateUField::AsUClass

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 51 · function

```
const FInitOrValidateUClass * Verse::FInitOrValidateUField::AsUClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 51–51

```
51 Возвращает nullptr
```

<a id="sym-1264303"></a>

## Verse::FInitOrValidateUField::AsUVerseClass

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 52 · function

```
const FInitOrValidateUVerseClass * Verse::FInitOrValidateUField::AsUVerseClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 52–52

```
52 Возвращает nullptr
```

<a id="sym-1264304"></a>

## Verse::FInitOrValidateUField::IsValidating

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 54 · function

```
bool Verse::FInitOrValidateUField::IsValidating() const
```

AST · строки 54–54

```
54 Возвращает bIsValidating
```

<a id="sym-1264305"></a>

## Verse::FInitOrValidateUField::IsInitializing

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 55 · function

```
bool Verse::FInitOrValidateUField::IsInitializing() const
```

Возвращает результат применения оператора ! к bIsValidating.

AST · строки 55–55

```
55 Возвращает !bIsValidating
```

<a id="sym-1264306"></a>

## Verse::FInitOrValidateUField::SetMetaData

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 58 · prototype

```
void Verse::FInitOrValidateUField::SetMetaData(bool bEnabled,FName MetaDataName,const TCHAR * MetaDataValue) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250195)

<a id="sym-1264307"></a>

## Verse::FInitOrValidateUField::SetValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 62 · function

```
void Verse::FInitOrValidateUField::SetValue(DestinationType & Destination,const ValueType & Value,const TCHAR * What) const
```

AST · строки 62–72

```
64 Если (bIsValidating)
66   Вызывает CheckValueMismatch(Destination, Value, What)
68 Иначе
70   Записывает в Destination значение Value
```

<a id="sym-1264308"></a>

## Verse::FInitOrValidateUField::SetValueNoValidate

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 76 · function

```
void Verse::FInitOrValidateUField::SetValueNoValidate(DestinationType & Destination,const ValueType & Value) const
```

AST · строки 76–82

```
78 Если (!bIsValidating)
80   Записывает в Destination значение Value
```

<a id="sym-1264309"></a>

## Verse::FInitOrValidateUField::ForceValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 86 · function

```
void Verse::FInitOrValidateUField::ForceValue(DestinationType & Destination,const ValueType & Value) const
```

Выполняет присваивание Destination из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–89

```
88 Записывает в Destination значение Value
```

<a id="sym-1264310"></a>

## Verse::FInitOrValidateUField::CheckValueMismatch

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 92 · function

```
void Verse::FInitOrValidateUField::CheckValueMismatch(const DestinationType & Destination,const ValueType & Value,const TCHAR * What,const TCHAR * SubWhat=nullptr) const
```

AST · строки 92–98

```
94 Если (Destination != Value)
96   Вызывает LogValueMismatch(Destination, Value, What, SubWhat)
```

<a id="sym-1264311"></a>

## Verse::FInitOrValidateUField::FormatValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 102 · function

```
FString Verse::FInitOrValidateUField::FormatValue(ValueType Value)
```

AST · строки 102–134

```
104 Если (std::is_enum<ValueType>::value)
106   Операция — using UEnumType = std::underlying_type<ValueType>::type;
107   Объявляет — UEnumType UnderlyingValue = (UEnumType)Value;
108   Возвращает LexToString(UnderlyingValue)
110 Иначе
110   Если (std::is_same_v<FName, ValueType>)
112     Возвращает Value.ToString()
114   Иначе
114     Если (std::is_same_v<FProperty, std::remove_pointer_t<ValueType>>)
116       Возвращает Value ? Value->GetFullName() : TEXT("null")
118     Иначе
118       Если (std::is_base_of_v<UObject, std::remove_pointer_t<ValueType>>)
120         Возвращает Value ? Value->GetFullName() : TEXT("null")
122       Иначе
122         Если (std::is_same_v<FGuid, ValueType>)
124           Возвращает LexToString(Value)
126         Иначе
126           Если (std::is_same_v<FUtf8String, ValueType>)
128             Возвращает FString(Value)
130           Иначе
132             Возвращает FString::Format(TEXT("{0}"), {Value})
```

<a id="sym-1264312"></a>

## Verse::FInitOrValidateUField::FormatValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 137 · function

```
FString Verse::FInitOrValidateUField::FormatValue(TObjectPtr<ObjectType> Value)
```

AST · строки 137–140

```
139 Возвращает FormatValue(Value.Get())
```

<a id="sym-1264313"></a>

## Verse::FInitOrValidateUField::LogValueMismatch

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 143 · function

```
void Verse::FInitOrValidateUField::LogValueMismatch(const DestinationType & Destination,const ValueType & Value,const TCHAR * What,const TCHAR * SubWhat=nullptr) const
```

AST · строки 143–155

```
145 Если (SubWhat != nullptr)
147   Вызывает LogError(FString::Format(TEXT("'{0}:{1}:{2}' doesn't have the correct value. Expected: '{3}' Got: '{4}'"), {Field->GetName(), What, SubWhat, FormatValue(Value), FormatValue(Destination)}))
150 Иначе
152   Вызывает LogError(FString::Format(TEXT("'{0}:{1}' doesn't have the correct value. Expected: '{2}' Got: '{3}'"), {Field->GetName(), What, FormatValue(Value), FormatValue(Destination)}))
```

<a id="sym-1264314"></a>

## Verse::FInitOrValidateUField::LogError

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 157 · prototype

```
void Verse::FInitOrValidateUField::LogError(const FString & text) const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1264315"></a>

## Verse::FInitOrValidateUEnum::FInitOrValidateUEnum

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 165 · function

```
Verse::FInitOrValidateUEnum::FInitOrValidateUEnum(UEnum * InEnum,bool bInIsValidating)
```

AST · строки 165–168

```
166 Инициализирует — : FInitOrValidateUField(InEnum, bInIsValidating)
167 Пустое тело функции.
```

<a id="sym-1264316"></a>

## Verse::FInitOrValidateUEnum::AsUEnum

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 170 · function

```
const FInitOrValidateUEnum * Verse::FInitOrValidateUEnum::AsUEnum() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 170–170

```
170 Возвращает this
```

<a id="sym-1264317"></a>

## Verse::FInitOrValidateUEnum::SetEnums

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 172 · prototype

```
void Verse::FInitOrValidateUEnum::SetEnums(TArray<TPair<FName,int64>> & InNames,UEnum::ECppForm InCppForm,UEnum::EUnderlyingType InUnderlyingType) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250196)

<a id="sym-1264318"></a>

## Verse::FInitOrValidateUEnum::GetUEnum

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 174 · function

```
UEnum * Verse::FInitOrValidateUEnum::GetUEnum() const
```

AST · строки 174–174

```
174 Возвращает static_cast<UEnum*>(Field.Get())
```

<a id="sym-1264319"></a>

## Verse::FInitOrValidateUVerseEnum::FInitOrValidateUVerseEnum

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 179 · function

```
Verse::FInitOrValidateUVerseEnum::FInitOrValidateUVerseEnum(UVerseEnum * InVerseEnum,bool bInIsValidating)
```

AST · строки 179–182

```
180 Инициализирует — : FInitOrValidateUEnum(InVerseEnum, bInIsValidating)
181 Пустое тело функции.
```

<a id="sym-1264320"></a>

## Verse::FInitOrValidateUVerseEnum::AsUVerseEnum

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 184 · function

```
const FInitOrValidateUVerseEnum * Verse::FInitOrValidateUVerseEnum::AsUVerseEnum() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 184–184

```
184 Возвращает this
```

<a id="sym-1264321"></a>

## Verse::FInitOrValidateUVerseEnum::GetUVerseEnum

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 186 · function

```
UVerseEnum * Verse::FInitOrValidateUVerseEnum::GetUVerseEnum() const
```

AST · строки 186–186

```
186 Возвращает static_cast<UVerseEnum*>(Field.Get())
```

<a id="sym-1264322"></a>

## Verse::FInitOrValidateUStruct::FInitOrValidateUStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 191 · function

```
Verse::FInitOrValidateUStruct::FInitOrValidateUStruct(UStruct * InStruct,bool bInIsValidating)
```

AST · строки 191–194

```
192 Инициализирует — : FInitOrValidateUField(InStruct, bInIsValidating)
193 Пустое тело функции.
```

<a id="sym-1264323"></a>

## Verse::FInitOrValidateUStruct::AsUStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 196 · function

```
const FInitOrValidateUStruct * Verse::FInitOrValidateUStruct::AsUStruct() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 196–196

```
196 Возвращает this
```

<a id="sym-1264324"></a>

## Verse::FInitOrValidateUStruct::SetSuperStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 198 · prototype

```
void Verse::FInitOrValidateUStruct::SetSuperStruct(UClass * SuperStruct) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250197)

<a id="sym-1264325"></a>

## Verse::FInitOrValidateUStruct::GetUStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 200 · function

```
UStruct * Verse::FInitOrValidateUStruct::GetUStruct() const
```

AST · строки 200–200

```
200 Возвращает static_cast<UStruct*>(Field.Get())
```

<a id="sym-1264326"></a>

## Verse::FInitOrValidateUScriptStruct::FInitOrValidateUScriptStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 205 · function

```
Verse::FInitOrValidateUScriptStruct::FInitOrValidateUScriptStruct(UScriptStruct * InScriptStruct,bool bInIsValidating)
```

AST · строки 205–208

```
206 Инициализирует — : FInitOrValidateUStruct(InScriptStruct, bInIsValidating)
207 Пустое тело функции.
```

<a id="sym-1264327"></a>

## Verse::FInitOrValidateUScriptStruct::AsUScriptStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 210 · function

```
const FInitOrValidateUScriptStruct * Verse::FInitOrValidateUScriptStruct::AsUScriptStruct() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 210–210

```
210 Возвращает this
```

<a id="sym-1264328"></a>

## Verse::FInitOrValidateUScriptStruct::GetUScriptStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 212 · function

```
UScriptStruct * Verse::FInitOrValidateUScriptStruct::GetUScriptStruct() const
```

AST · строки 212–212

```
212 Возвращает static_cast<UScriptStruct*>(Field.Get())
```

<a id="sym-1264329"></a>

## Verse::FInitOrValidateUVerseStruct::FInitOrValidateUVerseStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 217 · function

```
Verse::FInitOrValidateUVerseStruct::FInitOrValidateUVerseStruct(UVerseStruct * InVerseStruct,bool bInIsValidating)
```

AST · строки 217–220

```
218 Инициализирует — : FInitOrValidateUScriptStruct(InVerseStruct, bInIsValidating)
219 Пустое тело функции.
```

<a id="sym-1264330"></a>

## Verse::FInitOrValidateUVerseStruct::AsUVerseStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 222 · function

```
const FInitOrValidateUVerseStruct * Verse::FInitOrValidateUVerseStruct::AsUVerseStruct() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 222–222

```
222 Возвращает this
```

<a id="sym-1264331"></a>

## Verse::FInitOrValidateUVerseStruct::SetVerseClassFlags

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 224 · prototype

```
void Verse::FInitOrValidateUVerseStruct::SetVerseClassFlags(uint32 ClassFlags,bool bSetFlags,const TCHAR * What) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250198)

<a id="sym-1264332"></a>

## Verse::FInitOrValidateUVerseStruct::ForceVerseClassFlags

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 225 · prototype

```
void Verse::FInitOrValidateUVerseStruct::ForceVerseClassFlags(uint32 ClassFlags,bool bSetFlags) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250199)

<a id="sym-1264333"></a>

## Verse::FInitOrValidateUVerseStruct::GetUVerseStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 227 · function

```
UVerseStruct * Verse::FInitOrValidateUVerseStruct::GetUVerseStruct() const
```

AST · строки 227–227

```
227 Возвращает static_cast<UVerseStruct*>(Field.Get())
```

<a id="sym-1264334"></a>

## Verse::FInitOrValidateUClass::FInitOrValidateUClass

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 232 · function

```
Verse::FInitOrValidateUClass::FInitOrValidateUClass(UClass * InClass,bool bInIsValidating)
```

AST · строки 232–235

```
233 Инициализирует — : FInitOrValidateUStruct(InClass, bInIsValidating)
234 Пустое тело функции.
```

<a id="sym-1264335"></a>

## Verse::FInitOrValidateUClass::AsUClass

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 237 · function

```
const FInitOrValidateUClass * Verse::FInitOrValidateUClass::AsUClass() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 237–237

```
237 Возвращает this
```

<a id="sym-1264336"></a>

## Verse::FInitOrValidateUClass::SetClassFlags

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 239 · prototype

```
void Verse::FInitOrValidateUClass::SetClassFlags(EClassFlags ClassFlags,bool bSetFlags,const TCHAR * What) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250200)

<a id="sym-1264337"></a>

## Verse::FInitOrValidateUClass::SetClassFlagsNoValidate

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 240 · prototype

```
void Verse::FInitOrValidateUClass::SetClassFlagsNoValidate(EClassFlags ClassFlags,bool bSetFlags) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250201)

<a id="sym-1264338"></a>

## Verse::FInitOrValidateUClass::GetUClass

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 242 · function

```
UClass * Verse::FInitOrValidateUClass::GetUClass() const
```

AST · строки 242–242

```
242 Возвращает static_cast<UClass*>(Field.Get())
```

<a id="sym-1264339"></a>

## Verse::FInitOrValidateUVerseClass::FInitOrValidateUVerseClass

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 247 · function

```
Verse::FInitOrValidateUVerseClass::FInitOrValidateUVerseClass(UVerseClass * InVerseClass,bool bInIsValidating)
```

AST · строки 247–250

```
248 Инициализирует — : FInitOrValidateUClass(InVerseClass, bInIsValidating)
249 Пустое тело функции.
```

<a id="sym-1264340"></a>

## Verse::FInitOrValidateUVerseClass::AsUVerseClass

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 252 · function

```
const FInitOrValidateUVerseClass * Verse::FInitOrValidateUVerseClass::AsUVerseClass() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 252–252

```
252 Возвращает this
```

<a id="sym-1264341"></a>

## Verse::FInitOrValidateUVerseClass::SetVerseClassFlags

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 254 · prototype

```
void Verse::FInitOrValidateUVerseClass::SetVerseClassFlags(uint32 ClassFlags,bool bSetFlags,const TCHAR * What) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250202)

<a id="sym-1264342"></a>

## Verse::FInitOrValidateUVerseClass::ForceVerseClassFlags

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 255 · prototype

```
void Verse::FInitOrValidateUVerseClass::ForceVerseClassFlags(uint32 ClassFlags,bool bSetFlags) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250203)

<a id="sym-1264343"></a>

## Verse::FInitOrValidateUVerseClass::GetUVerseClass

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 257 · function

```
UVerseClass * Verse::FInitOrValidateUVerseClass::GetUVerseClass() const
```

AST · строки 257–257

```
257 Возвращает static_cast<UVerseClass*>(Field.Get())
```

<a id="sym-1264344"></a>

## Verse::FInitOrValidateUVerseClass::AddInterface

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 259 · prototype

```
bool Verse::FInitOrValidateUVerseClass::AddInterface(UClass * InterfaceClass,EAddInterfaceType InterfaceType)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250204)

<a id="sym-1264345"></a>

## Verse::FInitOrValidateUVerseClass::ValidateInterfaces

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 260 · prototype

```
void Verse::FInitOrValidateUVerseClass::ValidateInterfaces()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250206)

<a id="sym-1264346"></a>

## Verse::Private::FVerseVMInitOrValidate::FVerseVMInitOrValidate

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 298 · function

```
Verse::Private::FVerseVMInitOrValidate::FVerseVMInitOrValidate(UEType * Type)
```

AST · строки 298–301

```
299 Инициализирует — : Super(Type, Type->IsUHTNative())
300 Пустое тело функции.
```

<a id="sym-1264347"></a>

## Verse::Private::FVerseVMInitOrValidate::~FVerseVMInitOrValidate

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 303 · function

```
Verse::Private::FVerseVMInitOrValidate::~FVerseVMInitOrValidate()
```

AST · строки 303–309

```
305 Если (bGotError)
307   Вызывает UE_LOGF(LogVerseValidation, Fatal, "Type \"%ls\" validation terminated due to mismatches with UHT type.", *Super::GetField()->GetName())
```

<a id="sym-1264348"></a>

## Verse::Private::FVerseVMInitOrValidate::LogError

Source/Runtime/CoreUObject/Public/VerseVM/VVMTypeInitOrValidate.h, строка 311 · function

```
void Verse::Private::FVerseVMInitOrValidate::LogError(const FString & text) const
```

AST · строки 311–315

```
313 Вызывает UE_LOGF(LogVerseValidation, Error, "Type \"%ls\" %ls", *Super::GetField()->GetName(), *text)
314 Записывает в bGotError значение true
```

<a id="sym-1264349"></a>

## Verse::CodeGen::Private::ConstructUVerseClassNoInit

Source/Runtime/CoreUObject/Public/VerseVM/VVMUECodeGen.h, строка 42 · prototype

```
void Verse::CodeGen::Private::ConstructUVerseClassNoInit(const TCHAR * PackageName,const TCHAR * Name,UClass * & ReturnClass,void (* RegisterNativeFunc)(),uint32 InSize,uint32 InAlignment,EClassFlags InClassFlags,EClassCastFlags InClassCastFlags,const TCHAR * InConfigName,UClass::ClassConstructorType InClassConstructor,UClass::ClassVTableHelperCtorCallerType InClassVTableHelperCtorCaller,FUObjectCppClassStaticFunctions && InCppClassStaticFunctions,UClass::StaticClassFunctionType InSuperClassFn,UClass::StaticClassFunctionType InWithinClassFn)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250208)

Комментарий исходника

```
Construct but do not initialize a UVerseClass

@param PackageName name of the package this class will be inside
@param Name of the class
@param ReturnClass reference to pointer to result. This must be PrivateStaticClass.
@param RegisterNativeFunc Native function registration function pointer.
@param InSize Size of the class
@param InAlignment Alignment of the class
@param InClassFlags Class flags
@param InClassCastFlags Class cast flags
@param InConfigName Class config name
@param InClassConstructor Class constructor function pointer
@param InClassVTableHelperCtorCaller Class constructor function for vtable pointer
@param InCppClassStaticFunctions Function pointers for the class's version of Unreal's reflected static functions
@param InSuperClassFn Super class function pointer
@param InWithinClassFn Within class function pointer
```

<a id="sym-1264350"></a>

## Verse::CodeGen::Private::ConstructUVerseEnum

Source/Runtime/CoreUObject/Public/VerseVM/VVMUECodeGen.h, строка 58 · prototype

```
void Verse::CodeGen::Private::ConstructUVerseEnum(UEnum * & OutEnum,const UECodeGen_Private::FVerseEnumParams & Params)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250210)

<a id="sym-1264351"></a>

## Verse::CodeGen::Private::ConstructUVerseStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMUECodeGen.h, строка 59 · prototype

```
void Verse::CodeGen::Private::ConstructUVerseStruct(UScriptStruct * & OutStruct,const UECodeGen_Private::FVerseStructParams & Params)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250212)

<a id="sym-1264352"></a>

## Verse::CodeGen::Private::ConstructUVerseFunction

Source/Runtime/CoreUObject/Public/VerseVM/VVMUECodeGen.h, строка 60 · prototype

```
void Verse::CodeGen::Private::ConstructUVerseFunction(UFunction ** SingletonPtr,const UECodeGen_Private::FVerseFunctionParams & Params)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250214)

<a id="sym-1264353"></a>

## Verse::CodeGen::Private::ConstructUVerseClass

Source/Runtime/CoreUObject/Public/VerseVM/VVMUECodeGen.h, строка 61 · prototype

```
void Verse::CodeGen::Private::ConstructUVerseClass(UClass * & OutClass,const UECodeGen_Private::FVerseClassParams & Params)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250216)

<a id="sym-1264354"></a>

## Verse::CodeGen::Private::RegisterVerseCallableThunks

Source/Runtime/CoreUObject/Public/VerseVM/VVMUECodeGen.h, строка 64 · prototype

```
void Verse::CodeGen::Private::RegisterVerseCallableThunks(UClass * Class,const FVerseCallableThunk * InThunks,uint32 InNumThunks)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250218)

<a id="sym-1264355"></a>

## Verse::VUniqueCreator::LookupLocked

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueCreator.h, строка 33 · function

```
Type * Verse::VUniqueCreator::LookupLocked(ArgumentTypes...Arguments)
```

AST · строки 33–43

```
35 Цикл — for (uint32 Ix = 0; Ix < ItemsEnd; ++Ix)
37   Если (SubType::Equals(*Items[Ix], Arguments...))
39     Возвращает Items[Ix].Get()
42 Возвращает nullptr
```

<a id="sym-1264356"></a>

## Verse::VUniqueCreator::AddLocked

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueCreator.h, строка 45 · function

```
Type * Verse::VUniqueCreator::AddLocked(FAccessContext Context,Type * Item)
```

AST · строки 45–51

```
47 Вызывает V_DIE_IF(ItemsEnd >= MaxSize)
48 Вызывает Items[ItemsEnd].Set(Context, Item)
49 Операция — ItemsEnd++
50 Возвращает Item
```

<a id="sym-1264357"></a>

## Verse::VUniqueCreator::VUniqueCreator

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueCreator.h, строка 54 · prototype

```
Verse::VUniqueCreator::VUniqueCreator()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1264358"></a>

## Verse::VUniqueCreator::GetOrCreate

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueCreator.h, строка 57 · function

```
AUTORTFM_DISABLE Type * Verse::VUniqueCreator::GetOrCreate(FAllocationContext Context,ArgumentTypes...Arguments)
```

AST · строки 57–70

```
59 Операция — static_assert(std::is_base_of_v<Type, SubType>);
63 Объявляет — UE::TUniqueLock Lock(Mutex);
64 Если (Type* Item = LookupLocked<SubType, ArgumentTypes...>(Arguments...))
66   Возвращает Item
68 Объявляет — Type* Item = SubType::New(Context, Arguments...);
69 Возвращает AddLocked(Context, Item)
```

<a id="sym-1264359"></a>

## Verse::VUniqueCreator::Add

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueCreator.h, строка 73 · function

```
Type * Verse::VUniqueCreator::Add(FAccessContext Context,Type * Item)
```

AST · строки 73–77

```
75 Объявляет — UE::TUniqueLock Lock(Mutex);
76 Возвращает AddLocked(Context, Item)
```

<a id="sym-1264360"></a>

## Verse::VUniqueCreator::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueCreator.h, строка 79 · function

```
void Verse::VUniqueCreator::Visit(FMarkStackVisitor & Visitor)
```

Передаёт управление VisitImpl с аргументами Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает VisitImpl(Visitor)
```

<a id="sym-1264361"></a>

## Verse::VUniqueCreator::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueCreator.h, строка 80 · function

```
void Verse::VUniqueCreator::Visit(FAbstractVisitor & Visitor)
```

Передаёт управление VisitImpl с аргументами Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 80–80

```
80 Вызывает VisitImpl(Visitor)
```

<a id="sym-1264362"></a>

## Verse::VUniqueCreator::VisitImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueCreator.h, строка 83 · function

```
void Verse::VUniqueCreator::VisitImpl(VisitorType & Visitor)
```

AST · строки 83–87

```
85 Объявляет — UE::TUniqueLock Lock(Mutex);
86 Вызывает Visitor.Visit(Items, ItemsEnd, TEXT("Items"))
```

<a id="sym-1264363"></a>

## Verse::FUniqueStringSetKeyFuncsBase::GetSetKey

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 36 · prototype

```
FUtf8StringView Verse::FUniqueStringSetKeyFuncsBase::GetSetKey(VUniqueString & Element)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261938)

<a id="sym-1264364"></a>

## Verse::FUniqueStringSetKeyFuncsBase::GetSetKey

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 38 · prototype

```
FUtf8StringView Verse::FUniqueStringSetKeyFuncsBase::GetSetKey(const T & Element)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261939)

<a id="sym-1264365"></a>

## Verse::FUniqueStringSetKeyFuncsBase::Matches

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 40 · prototype

```
bool Verse::FUniqueStringSetKeyFuncsBase::Matches(FUtf8StringView A,FUtf8StringView B)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261940)

<a id="sym-1264366"></a>

## Verse::FUniqueStringSetKeyFuncsBase::GetKeyHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 42 · prototype

```
uint32 Verse::FUniqueStringSetKeyFuncsBase::GetKeyHash(FUtf8StringView Key)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261941)

<a id="sym-1264367"></a>

## Verse::VStringInternPool::VStringInternPool

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 60 · prototype

```
Verse::VStringInternPool::VStringInternPool()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1264368"></a>

## Verse::VStringInternPool::Intern

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 62 · prototype

```
AUTORTFM_DISABLE VUniqueString & Verse::VStringInternPool::Intern(FAllocationContext Context,FUtf8StringView String)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264369"></a>

## Verse::VStringInternPool::ConductCensus

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 65 · prototype

```
void Verse::VStringInternPool::ConductCensus()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250224)

Комментарий исходника

```
This gives the string intern pool the ability to conduct census on its own to clear references to the strings.
```

<a id="sym-1264370"></a>

## Verse::VUniqueString::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 86 · function

```
AUTORTFM_DISABLE VUniqueString & Verse::VUniqueString::New(FAllocationContext Context,FUtf8StringView String)
```

Возвращает результат StringPool->Intern с аргументами Context, String. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–89

```
88 Возвращает StringPool->Intern(Context, String)
```

<a id="sym-1264371"></a>

## Verse::VUniqueString::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 91 · function

```
bool Verse::VUniqueString::operator ==(const VUniqueString & Other) const
```

AST · строки 91–94

```
93 Возвращает this == &Other
```

<a id="sym-1264372"></a>

## Verse::VUniqueString::AsStringView

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 97 · function

```
FUtf8StringView Verse::VUniqueString::AsStringView() const
```

AST · строки 97–100

```
99 Возвращает FUtf8StringView(GetData<UTF8CHAR>(), Num())
```

<a id="sym-1264373"></a>

## Verse::VUniqueString::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 103 · prototype

```
AUTORTFM_DISABLE void Verse::VUniqueString::SerializeLayout(FAllocationContext Context,VUniqueString * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264374"></a>

## Verse::VUniqueString::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 104 · prototype

```
AUTORTFM_DISABLE void Verse::VUniqueString::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264375"></a>

## Verse::VUniqueString::Make

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 107 · function

```
AUTORTFM_DISABLE VUniqueString & Verse::VUniqueString::Make(FAllocationContext Context,FUtf8StringView String)
```

Границы Ctags · строки 107–110

```
109 Возвращает *new (Context.AllocateFastCell(sizeof(VUniqueString))) VUniqueString(Context, String)
```

<a id="sym-1264376"></a>

## Verse::VUniqueString::VUniqueString

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 112 · function

```
Verse::VUniqueString::VUniqueString(FAllocationContext Context,FUtf8StringView String)
```

AST · строки 112–115

```
113 Инициализирует — : VArray(Context, String, &GlobalTrivialEmergentType.Get(Context))
114 Пустое тело функции.
```

<a id="sym-1264377"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 124 · function

```
uint32 Verse::GetTypeHash(const VUniqueString & String)
```

Возвращает результат PointerHash с аргументами &String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает PointerHash(&String)
```

<a id="sym-1264378"></a>

## Verse::VUniqueStringSet::FConstIterator::operator ->

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 141 · prototype

```
const TWriteBarrier<VUniqueString> * Verse::VUniqueStringSet::FConstIterator::operator ->() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261943)

<a id="sym-1264379"></a>

## Verse::VUniqueStringSet::FConstIterator::operator *

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 142 · prototype

```
const TWriteBarrier<VUniqueString> & Verse::VUniqueStringSet::FConstIterator::operator *() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261944)

<a id="sym-1264380"></a>

## Verse::VUniqueStringSet::FConstIterator::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 143 · prototype

```
bool Verse::VUniqueStringSet::FConstIterator::operator ==(const FConstIterator & Rhs) const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261945)

<a id="sym-1264381"></a>

## Verse::VUniqueStringSet::FConstIterator::operator !=

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 144 · prototype

```
bool Verse::VUniqueStringSet::FConstIterator::operator !=(const FConstIterator & Rhs) const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261946)

<a id="sym-1264382"></a>

## Verse::VUniqueStringSet::FConstIterator::operator ++

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 145 · prototype

```
FConstIterator & Verse::VUniqueStringSet::FConstIterator::operator ++()
```

[Разбор связанной реализации](symbols-1262.md#sym-1261947)

<a id="sym-1264383"></a>

## Verse::VUniqueStringSet::FConstIterator::FConstIterator

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 149 · prototype

```
Verse::VUniqueStringSet::FConstIterator::FConstIterator(SetType::TRangedForConstIterator InCurrentIteration)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261942)

<a id="sym-1264384"></a>

## Verse::VUniqueStringSet::begin

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 152 · prototype

```
FConstIterator Verse::VUniqueStringSet::begin() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261948)

<a id="sym-1264385"></a>

## Verse::VUniqueStringSet::end

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 153 · prototype

```
FConstIterator Verse::VUniqueStringSet::end() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261949)

<a id="sym-1264386"></a>

## Verse::VUniqueStringSet::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 155 · prototype

```
VUniqueStringSet & Verse::VUniqueStringSet::New(FAllocationContext Context,const TSet<VUniqueString * > InSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264387"></a>

## Verse::VUniqueStringSet::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 156 · prototype

```
VUniqueStringSet & Verse::VUniqueStringSet::New(FAllocationContext Context,const std::initializer_list<FUtf8StringView> & InStrings)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261951)

<a id="sym-1264388"></a>

## Verse::VUniqueStringSet::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 158 · prototype

```
bool Verse::VUniqueStringSet::operator ==(const VUniqueStringSet & Other) const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261953)

<a id="sym-1264389"></a>

## Verse::VUniqueStringSet::Equals

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 161 · prototype

```
bool Verse::VUniqueStringSet::Equals(const VUniqueStringSet & Other) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250225)

Комментарий исходника

```
This is a slower, deep-equality based check. Suitable for debugging purposes.
```

<a id="sym-1264390"></a>

## Verse::VUniqueStringSet::Num

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 163 · prototype

```
uint32 Verse::VUniqueStringSet::Num() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261954)

<a id="sym-1264391"></a>

## Verse::VUniqueStringSet::FindId

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 165 · prototype

```
FSetElementId Verse::VUniqueStringSet::FindId(const FUtf8StringView & String) const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261955)

<a id="sym-1264392"></a>

## Verse::VUniqueStringSet::IsValidId

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 167 · prototype

```
bool Verse::VUniqueStringSet::IsValidId(const FSetElementId & Id) const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261956)

<a id="sym-1264393"></a>

## Verse::VUniqueStringSet::AppendToStringImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 169 · prototype

```
AUTORTFM_DISABLE void Verse::VUniqueStringSet::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264394"></a>

## Verse::VUniqueStringSet::FormSet

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 172 · prototype

```
SetType Verse::VUniqueStringSet::FormSet(FAllocationContext Context,const TSet<VUniqueString * > & InSet)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261957)

<a id="sym-1264395"></a>

## Verse::VUniqueStringSet::VUniqueStringSet

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 173 · prototype

```
Verse::VUniqueStringSet::VUniqueStringSet(FAllocationContext Context,const TSet<VUniqueString * > & InSet)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261958)

<a id="sym-1264396"></a>

## Verse::VUniqueStringSet::Make

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 175 · prototype

```
AUTORTFM_DISABLE VUniqueStringSet & Verse::VUniqueStringSet::Make(FAllocationContext Context,const TSet<VUniqueString * > & InSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264397"></a>

## Verse::VUniqueStringSet::Equals

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 176 · prototype

```
bool Verse::VUniqueStringSet::Equals(const TSet<VUniqueString * > & A,const TSet<VUniqueString * > & B)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261959)

<a id="sym-1264398"></a>

## Verse::GetSetVUniqueStringTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 189 · prototype

```
uint32 Verse::GetSetVUniqueStringTypeHash(const TSet<VUniqueString * > & Set)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261960)

<a id="sym-1264399"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 190 · prototype

```
uint32 Verse::GetTypeHash(const VUniqueStringSet & Set)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261961)

<a id="sym-1264400"></a>

## Verse::FHashableUniqueStringSetKey::FHashableUniqueStringSetKey

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 214 · prototype

```
Verse::FHashableUniqueStringSetKey::FHashableUniqueStringSetKey()
```

[Разбор связанной реализации](symbols-1262.md#sym-1261962)

<a id="sym-1264401"></a>

## Verse::FHashableUniqueStringSetKey::FHashableUniqueStringSetKey

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 215 · prototype

```
Verse::FHashableUniqueStringSetKey::FHashableUniqueStringSetKey(const TSet<VUniqueString * > & InSet)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261963)

<a id="sym-1264402"></a>

## Verse::FHashableUniqueStringSetKey::FHashableUniqueStringSetKey

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 216 · prototype

```
Verse::FHashableUniqueStringSetKey::FHashableUniqueStringSetKey(const VUniqueStringSet & InCell)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261964)

<a id="sym-1264403"></a>

## Verse::FHashableUniqueStringSetKey::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 217 · prototype

```
bool Verse::FHashableUniqueStringSetKey::operator ==(const FHashableUniqueStringSetKey & Other) const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261965)

<a id="sym-1264404"></a>

## Verse::FHashableUniqueStringSetKeyFuncs::GetSetKey

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 226 · prototype

```
KeyInitType Verse::FHashableUniqueStringSetKeyFuncs::GetSetKey(ElementInitType & Element)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264405"></a>

## Verse::FHashableUniqueStringSetKeyFuncs::GetSetKey

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 228 · prototype

```
KeyInitType Verse::FHashableUniqueStringSetKeyFuncs::GetSetKey(const TWeakBarrier<VUniqueStringSet> & Element)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261969)

<a id="sym-1264406"></a>

## Verse::FHashableUniqueStringSetKeyFuncs::Matches

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 230 · prototype

```
bool Verse::FHashableUniqueStringSetKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264407"></a>

## Verse::FHashableUniqueStringSetKeyFuncs::GetKeyHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 232 · prototype

```
uint32 Verse::FHashableUniqueStringSetKeyFuncs::GetKeyHash(KeyInitType Key)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261971)

<a id="sym-1264408"></a>

## Verse::VUniqueStringSetInternPool::VUniqueStringSetInternPool

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 241 · prototype

```
Verse::VUniqueStringSetInternPool::VUniqueStringSetInternPool()
```

Явное объявление · строки 241–241

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1264409"></a>

## Verse::VUniqueStringSetInternPool::Intern

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 244 · prototype

```
AUTORTFM_DISABLE VUniqueStringSet & Verse::VUniqueStringSetInternPool::Intern(FAllocationContext Context,const TSet<VUniqueString * > & InSet)
```

Комментарий исходника

```
Retrieves an existing string set from the set pool if it exists or creates a new one and returns it.
```

<a id="sym-1264410"></a>

## Verse::VUniqueStringSetInternPool::ConductCensus

Source/Runtime/CoreUObject/Public/VerseVM/VVMUniqueString.h, строка 247 · prototype

```
void Verse::VUniqueStringSetInternPool::ConductCensus()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250227)

Комментарий исходника

```
This gives the pool the ability to conduct census on its own to clear references to the sets.
```

<a id="sym-1264411"></a>

## Verse::VValue::VValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 58 · function

```
Verse::VValue::VValue()
```

AST · строки 58–61

```
59 Инициализирует — : EncodedBits(UninitializedValue)
60 Пустое тело функции.
```

<a id="sym-1264412"></a>

## Verse::VValue::VValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 64 · prototype

```
Verse::VValue::VValue(VCell & Cell)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261975)

Комментарий исходника

```
Untagged value coercion constructors.
```

<a id="sym-1264413"></a>

## Verse::VValue::VValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 66 · prototype

```
Verse::VValue::VValue(UObject * Object)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261976)

<a id="sym-1264414"></a>

## Verse::VValue::VValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 69 · prototype

```
Verse::VValue::VValue(std::nullptr_t)
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1264415"></a>

## Verse::VValue::FromInt32

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 71 · function

```
VValue Verse::VValue::FromInt32(int32 Int32)
```

AST · строки 71–77

```
73 Объявляет — VValue Result;
74 Записывает в Result.EncodedBits значение static_cast<uint32>(Int32) | Int32Tag
75 Вызывает checkSlow(Result.IsInt32())
76 Возвращает Result
```

<a id="sym-1264416"></a>

## Verse::VValue::VValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 79 · function

```
Verse::VValue::VValue(VFloat Float)
```

AST с фрагментами · строки 79–85

```
81 Объявляет — uint64 FloatAsU64 = Float.ReinterpretAsUInt64();
82 Записывает в EncodedBits значение FloatAsU64 + FloatOffset
83 Вызывает checkfSlow(FloatAsU64 <= MaxPureNaN, TEXT("Casting impure NaN to VValue: 0x%" PRIx64), FloatAsU64)
84 Вызывает checkSlow(IsFloat())
```

<a id="sym-1264417"></a>

## Verse::VValue::FromBool

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 87 · prototype

```
VValue Verse::VValue::FromBool(bool Value)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261981)

<a id="sym-1264418"></a>

## Verse::VValue::EffectDoneMarker

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 89 · function

```
VValue Verse::VValue::EffectDoneMarker()
```

AST · строки 89–92

```
91 Возвращает FromInt32(static_cast<int32>(0xeffec7))
```

<a id="sym-1264419"></a>

## Verse::VValue::CreateFieldMarker

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 94 · function

```
VValue Verse::VValue::CreateFieldMarker()
```

AST · строки 94–97

```
96 Возвращает FromInt32(static_cast<int32>(0xc2ea7e))
```

<a id="sym-1264420"></a>

## Verse::VValue::VValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 100 · function

```
Verse::VValue::VValue(const VValue & Copyee)
```

AST · строки 100–103

```
101 Инициализирует — : EncodedBits(Copyee.EncodedBits)
102 Пустое тело функции.
```

<a id="sym-1264421"></a>

## Verse::VValue::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 104 · function

```
VValue & Verse::VValue::operator =(const VValue & Copyee)
```

Границы Ctags · строки 104–108

```
106 Записывает в EncodedBits значение Copyee.EncodedBits
107 Возвращает *this
```

<a id="sym-1264422"></a>

## Verse::VValue::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 111 · function

```
bool Verse::VValue::operator ==(const VValue & Other) const
```

Результат определяет оператор == для левого операнда EncodedBits и правого операнда Other.EncodedBits.

AST · строки 111–111

```
111 Возвращает EncodedBits == Other.EncodedBits
```

<a id="sym-1264423"></a>

## Verse::VValue::operator !=

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 112 · function

```
bool Verse::VValue::operator !=(const VValue & Other) const
```

AST · строки 112–112

```
112 Возвращает !(*this == Other)
```

<a id="sym-1264424"></a>

## Verse::VValue::operator bool

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 113 · function

```
Verse::VValue::operator bool() const
```

Результат определяет оператор != для левого операнда EncodedBits и правого операнда UninitializedValue.

Границы Ctags · строки 113–113

```
113 Возвращает EncodedBits != UninitializedValue
```

<a id="sym-1264425"></a>

## Verse::VValue::Equal

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 118 · prototype

```
AUTORTFM_DISABLE ECompares Verse::VValue::Equal(FAllocationContext Context,VValue Left,VValue Right,HandlePlaceholderFunction HandlePlaceholder)
```

Комментарий исходника

```
Note: This is what you want if you want a deep equality check.
This will return true if left and/or right are placeholders.
```

<a id="sym-1264426"></a>

## Verse::VValue::Melt

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 121 · prototype

```
AUTORTFM_DISABLE VValue Verse::VValue::Melt(FAllocationContext Context,VValue Value)
```

Комментарий исходника

```
This may return a placeholder which is suspended upon as a FOpResult::Block result would be.
```

<a id="sym-1264427"></a>

## Verse::VValue::Freeze

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 122 · prototype

```
AUTORTFM_DISABLE FOpResult Verse::VValue::Freeze(FAllocationContext Context,VValue Value,VTask * Task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264428"></a>

## Verse::VValue::Decode

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 124 · function

```
VValue Verse::VValue::Decode(uint64 EncodedBits)
```

AST · строки 124–129

```
126 Объявляет — VValue Result;
127 Записывает в Result.EncodedBits значение EncodedBits
128 Возвращает Result
```

<a id="sym-1264429"></a>

## Verse::VValue::Encode

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 131 · function

```
uint64 Verse::VValue::Encode() const
```

AST · строки 131–134

```
133 Возвращает EncodedBits
```

<a id="sym-1264430"></a>

## Verse::VValue::VValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 136 · prototype

```
Verse::VValue::VValue(VPlaceholder &)
```

Явное объявление · строки 136–136

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1264431"></a>

## Verse::VValue::IsPlaceholder

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 137 · function

```
bool Verse::VValue::IsPlaceholder() const
```

AST · строки 137–137

```
137 Возвращает (EncodedBits & NonCellTagMask) == PlaceholderTag
```

<a id="sym-1264432"></a>

## Verse::VValue::Placeholder

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 138 · function

```
VValue Verse::VValue::Placeholder(const VPlaceholder & Placeholder)
```

AST · строки 138–143

```
140 Объявляет — VValue Result = VValue::Decode(BitCast<uint64>(&Placeholder) | PlaceholderTag);
141 Вызывает checkSlow(Result.IsPlaceholder())
142 Возвращает Result
```

<a id="sym-1264433"></a>

## Verse::VValue::Follow

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 145 · prototype

```
VValue Verse::VValue::Follow() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1264434"></a>

## Verse::VValue::GetRootPlaceholder

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 149 · prototype

```
VPlaceholder & Verse::VValue::GetRootPlaceholder()
```

[Разбор связанной реализации](symbols-1262.md#sym-1261983)

Комментарий исходника

```
This assumes we're a placeholder, does Follow(), and assumes we don't point
(even transitively) to a concrete value. So we must be a placeholder and the
placeholder we point at (transitively) isn't resolved.
```

<a id="sym-1264435"></a>

## Verse::VValue::AsPlaceholder

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 150 · function

```
VPlaceholder & Verse::VValue::AsPlaceholder() const
```

Границы Ctags · строки 150–154

```
152 Вызывает checkSlow(IsPlaceholder())
153 Возвращает *BitCast<VPlaceholder*>(EncodedBits & ~PlaceholderTag)
```

<a id="sym-1264436"></a>

## Verse::VValue::ExtractTransparentRef

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 156 · function

```
VRef * Verse::VValue::ExtractTransparentRef() const
```

AST · строки 156–163

```
158 Если ((EncodedBits & NonCellTagMask) == TransparentRefTag)
160   Возвращает BitCast<VRef*>(EncodedBits & ~TransparentRefTag)
162 Возвращает nullptr
```

<a id="sym-1264437"></a>

## Verse::VValue::TransparentRef

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 165 · function

```
VValue Verse::VValue::TransparentRef(VRef & Ref)
```

AST · строки 165–168

```
167 Возвращает VValue::Decode(BitCast<uint64>(&Ref) | TransparentRefTag)
```

<a id="sym-1264438"></a>

## Verse::VValue::IsInt32

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 170 · function

```
bool Verse::VValue::IsInt32() const
```

AST · строки 170–170

```
170 Возвращает (EncodedBits & NumberTagMask) == Int32Tag
```

<a id="sym-1264439"></a>

## Verse::VValue::IsUint32

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 171 · prototype

```
bool Verse::VValue::IsUint32() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261979)

<a id="sym-1264440"></a>

## Verse::VValue::AsUint32

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 172 · prototype

```
uint32 Verse::VValue::AsUint32() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261980)

<a id="sym-1264441"></a>

## Verse::VValue::AsInt32

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 175 · function

```
int32 Verse::VValue::AsInt32() const
```

AST · строки 175–179

```
177 Вызывает checkSlow(IsInt32())
178 Возвращает Bits.Payload
```

<a id="sym-1264442"></a>

## Verse::VValue::IsCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 181 · function

```
bool Verse::VValue::IsCell() const
```

AST · строки 181–181

```
181 Возвращает !(EncodedBits & NonCellTagMask) && EncodedBits != UninitializedValue
```

<a id="sym-1264443"></a>

## Verse::VValue::AsCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 182 · function

```
VCell & Verse::VValue::AsCell() const
```

Границы Ctags · строки 182–186

```
184 Вызывает checkSlow(IsCell())
185 Возвращает *Cell
```

<a id="sym-1264444"></a>

## Verse::VValue::ExtractCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 188 · function

```
VCell * Verse::VValue::ExtractCell() const
```

AST · строки 188–203

```
190 Если (IsCell())
192   Возвращает Cell
194 Если (IsPlaceholder())
196   Возвращает reinterpret_cast<VCell*>(&AsPlaceholder())
198 Если (VRef* Ref = ExtractTransparentRef())
200   Возвращает reinterpret_cast<VCell*>(Ref)
202 Возвращает nullptr
```

<a id="sym-1264445"></a>

## Verse::VValue::IsCellOfType

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 206 · prototype

```
bool Verse::VValue::IsCellOfType() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261988)

<a id="sym-1264446"></a>

## Verse::VValue::StaticCast

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 209 · prototype

```
ObjectType & Verse::VValue::StaticCast() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261989)

<a id="sym-1264447"></a>

## Verse::VValue::DynamicCast

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 212 · prototype

```
ObjectType * Verse::VValue::DynamicCast() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261990)

<a id="sym-1264448"></a>

## Verse::VValue::IsUObject

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 214 · function

```
bool Verse::VValue::IsUObject() const
```

AST · строки 214–214

```
214 Возвращает (EncodedBits & UObjectTagMask) == UObjectTag
```

<a id="sym-1264449"></a>

## Verse::VValue::AsUObject

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 215 · function

```
UObject * Verse::VValue::AsUObject() const
```

AST · строки 215–219

```
217 Вызывает checkSlow(IsUObject())
218 Возвращает BitCast<UObject*>(EncodedBits & ~UObjectTag)
```

<a id="sym-1264450"></a>

## Verse::VValue::ExtractUObject

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 221 · function

```
UObject * Verse::VValue::ExtractUObject() const
```

AST · строки 221–231

```
223 Если (IsUObject())
225   Возвращает AsUObject()
227 Иначе
229   Возвращает nullptr
```

<a id="sym-1264451"></a>

## Verse::VValue::IsInt

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 233 · prototype

```
bool Verse::VValue::IsInt() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261977)

<a id="sym-1264452"></a>

## Verse::VValue::AsInt

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 234 · prototype

```
VInt Verse::VValue::AsInt() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261978)

<a id="sym-1264453"></a>

## Verse::VValue::IsLogic

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 236 · prototype

```
bool Verse::VValue::IsLogic() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261985)

<a id="sym-1264454"></a>

## Verse::VValue::AsBool

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 239 · prototype

```
bool Verse::VValue::AsBool() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261986)

Комментарий исходника

```
Returns Value as C++ style bool
```

<a id="sym-1264455"></a>

## Verse::VValue::IsFloat

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 241 · function

```
bool Verse::VValue::IsFloat() const
```

AST · строки 241–244

```
243 Возвращает (EncodedBits & NumberTagMask) && (EncodedBits & NumberTagMask) != Int32Tag
```

<a id="sym-1264456"></a>

## Verse::VValue::AsFloat

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 245 · function

```
VFloat Verse::VValue::AsFloat() const
```

AST · строки 245–249

```
247 Вызывает checkSlow(IsFloat())
248 Возвращает VFloat(BitCast<double>(EncodedBits - FloatOffset))
```

<a id="sym-1264457"></a>

## Verse::VValue::IsEnumerator

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 251 · prototype

```
bool Verse::VValue::IsEnumerator() const
```

[Разбор связанной реализации](symbols-1262.md#sym-1261987)

<a id="sym-1264458"></a>

## Verse::VValue::IsUninitialized

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 253 · function

```
bool Verse::VValue::IsUninitialized() const
```

Результат определяет оператор == для левого операнда EncodedBits и правого операнда UninitializedValue.

AST · строки 253–253

```
253 Возвращает EncodedBits == UninitializedValue
```

<a id="sym-1264459"></a>

## Verse::VValue::GetEncodedBits

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 255 · function

```
uint64 Verse::VValue::GetEncodedBits() const
```

AST · строки 255–255

```
255 Возвращает EncodedBits
```

<a id="sym-1264460"></a>

## Verse::VValue::EnqueueSuspension

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 257 · prototype

```
void Verse::VValue::EnqueueSuspension(FAccessContext Context,VSuspension & Suspension)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261984)

<a id="sym-1264461"></a>

## Verse::VValue::AppendToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 259 · prototype

```
AUTORTFM_DISABLE void Verse::VValue::AppendToString(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1264462"></a>

## Verse::VValue::ToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 260 · prototype

```
FUtf8String Verse::VValue::ToString(FAllocationContext Context,EValueStringFormat Format,uint32 RecursionDepth=0) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250246)

<a id="sym-1264463"></a>

## Verse::VValue::ToJSON

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 261 · prototype

```
AUTORTFM_DISABLE TSharedPtr<FJsonValue> Verse::VValue::ToJSON(FRunningContext,EValueJSONFormat,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback,uint32 RecursionDepth=0,FJsonObject * Defs=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264464"></a>

## Verse::VValue::FromJSON

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 262 · prototype

```
AUTORTFM_DISABLE VValue Verse::VValue::FromJSON(FRunningContext,const FJsonValue &,EValueJSONFormat,FFromJsonCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264465"></a>

## Verse::VValue::Char

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 264 · function

```
VValue Verse::VValue::Char(uint8 V)
```

AST · строки 264–269

```
266 Объявляет — VValue R;
267 Записывает в R.EncodedBits значение (static_cast<uint64>(V) << NumLowerEncodingBits) | VValue::CharTag
268 Возвращает R
```

<a id="sym-1264466"></a>

## Verse::VValue::Char32

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 270 · function

```
VValue Verse::VValue::Char32(uint32 V)
```

AST · строки 270–275

```
272 Объявляет — VValue R;
273 Записывает в R.EncodedBits значение (static_cast<uint64>(V) << NumLowerEncodingBits) | VValue::Char32Tag
274 Возвращает R
```

<a id="sym-1264467"></a>

## Verse::VValue::IsChar

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 277 · function

```
bool Verse::VValue::IsChar() const
```

AST · строки 277–277

```
277 Возвращает (EncodedBits & VValue::NonCellTagMask) == VValue::CharTag
```

<a id="sym-1264468"></a>

## Verse::VValue::IsChar32

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 278 · function

```
bool Verse::VValue::IsChar32() const
```

AST · строки 278–278

```
278 Возвращает (EncodedBits & VValue::NonCellTagMask) == VValue::Char32Tag
```

<a id="sym-1264469"></a>

## Verse::VValue::AsChar

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 280 · function

```
UTF8CHAR Verse::VValue::AsChar() const
```

AST · строки 280–284

```
282 Вызывает checkSlow(IsChar())
283 Возвращает static_cast<UTF8CHAR>(EncodedBits >> NumLowerEncodingBits)
```

<a id="sym-1264470"></a>

## Verse::VValue::AsChar32

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 285 · function

```
UTF32CHAR Verse::VValue::AsChar32() const
```

AST · строки 285–289

```
287 Вызывает checkSlow(IsChar32())
288 Возвращает static_cast<UTF32CHAR>(EncodedBits >> NumLowerEncodingBits)
```

<a id="sym-1264471"></a>

## Verse::VValue::Root

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 306 · function

```
VValue Verse::VValue::Root(uint16 SplitDepth)
```

AST · строки 306–310

```
308 Объявляет — VValue Result = VValue::Decode(RootTag | (static_cast<uint64>(SplitDepth) << 32));
309 Возвращает Result
```

<a id="sym-1264472"></a>

## Verse::VValue::IsRoot

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 312 · function

```
bool Verse::VValue::IsRoot() const
```

AST · строки 312–312

```
312 Возвращает (EncodedBits & VValue::NonCellTagMask) == VValue::RootTag
```

<a id="sym-1264473"></a>

## Verse::VValue::GetSplitDepth

Source/Runtime/CoreUObject/Public/VerseVM/VVMValue.h, строка 314 · function

```
uint16 Verse::VValue::GetSplitDepth() const
```

AST · строки 314–318

```
316 Вызывает checkSlow(IsRoot())
317 Возвращает static_cast<uint16>(EncodedBits >> 32)
```

<a id="sym-1264474"></a>

## Verse::VValueObject::NewUninitialized

Source/Runtime/CoreUObject/Public/VerseVM/VVMValueObject.h, строка 22 · prototype

```
AUTORTFM_DISABLE VValueObject & Verse::VValueObject::NewUninitialized(FAllocationContext Context,VEmergentType & InEmergentType)
```

Комментарий исходника

```
Allocate a new object with the given shape, populated with placeholders
```

<a id="sym-1264475"></a>

## Verse::VValueObject::CreateFieldCached

Source/Runtime/CoreUObject/Public/VerseVM/VVMValueObject.h, строка 24 · prototype

```
bool Verse::VValueObject::CreateFieldCached(FAllocationContext Context,FCreateFieldCacheCase Cache)
```

[Разбор связанной реализации](symbols-1262.md#sym-1261998)

<a id="sym-1264476"></a>

## Verse::VValueObject::CreateField

Source/Runtime/CoreUObject/Public/VerseVM/VVMValueObject.h, строка 25 · prototype

```
AUTORTFM_DISABLE bool Verse::VValueObject::CreateField(FAllocationContext Context,VUniqueString & Name,FCreateFieldCacheCase * OutCacheCase=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264477"></a>

## Verse::VValueObject::AllocateCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMValueObject.h, строка 30 · prototype

```
AUTORTFM_DISABLE std::byte * Verse::VValueObject::AllocateCell(FAllocationContext Context,VCppClassInfo & CppClassInfo,uint64 NumIndexedFields)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264478"></a>

## Verse::VValueObject::VValueObject

Source/Runtime/CoreUObject/Public/VerseVM/VVMValueObject.h, строка 32 · prototype

```
AUTORTFM_DISABLE Verse::VValueObject::VValueObject(FAllocationContext Context,VEmergentType & InEmergentType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264479"></a>

## Verse::VValueObject::EqualImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMValueObject.h, строка 34 · prototype

```
AUTORTFM_DISABLE ECompares Verse::VValueObject::EqualImpl(FAllocationContext Context,VCell * Other,const TFunction<void (::Verse::VValue,::Verse::VValue)> & HandlePlaceholder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264480"></a>

## Verse::VValueObject::GetTypeHashImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMValueObject.h, строка 35 · prototype

```
uint32 Verse::VValueObject::GetTypeHashImpl()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250234)

<a id="sym-1264481"></a>

## Verse::VValueObject::MeltImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMValueObject.h, строка 36 · prototype

```
AUTORTFM_DISABLE VValue Verse::VValueObject::MeltImpl(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264482"></a>

## Verse::VValueObject::FreezeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMValueObject.h, строка 37 · prototype

```
AUTORTFM_DISABLE FOpResult Verse::VValueObject::FreezeImpl(FAllocationContext Context,VTask * Task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264483"></a>

## Verse::VValueObject::SerializeLayout

Source/Runtime/CoreUObject/Public/VerseVM/VVMValueObject.h, строка 38 · prototype

```
AUTORTFM_DISABLE void Verse::VValueObject::SerializeLayout(FAllocationContext Context,VValueObject * & This,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264484"></a>

## Verse::VValueObject::SerializeImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMValueObject.h, строка 39 · prototype

```
AUTORTFM_DISABLE void Verse::VValueObject::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264485"></a>

## Verse::VValueObject::AllocateCell

Source/Runtime/CoreUObject/Public/VerseVM/VVMValueObject.h, строка 46 · function

```
std::byte * Verse::VValueObject::AllocateCell(FAllocationContext Context,VCppClassInfo & CppClassInfo,uint64 NumIndexedFields)
```

AST · строки 46–49

```
48 Возвращает Context.AllocateFastCell(DataOffset(CppClassInfo) + NumIndexedFields * sizeof(VRestValue))
```

<a id="sym-1264486"></a>

## Verse::IsCellFormat

Source/Runtime/CoreUObject/Public/VerseVM/VVMValuePrinting.h, строка 24 · function

```
bool Verse::IsCellFormat(EValueStringFormat Format)
```

AST · строки 24–27

```
26 Возвращает Format == EValueStringFormat::Cells || Format == EValueStringFormat::CellsWithAddresses
```

<a id="sym-1264487"></a>

## Verse::ToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMValuePrinting.h, строка 29 · prototype

```
FUtf8String Verse::ToString(VCell * Cell,FAllocationContext Context,EValueStringFormat Format,uint32 RecursionDepth=0)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250249)

<a id="sym-1264488"></a>

## Verse::ToString

Source/Runtime/CoreUObject/Public/VerseVM/VVMValuePrinting.h, строка 30 · prototype

```
FUtf8String Verse::ToString(VValue Value,FAllocationContext Context,EValueStringFormat Format,uint32 RecursionDepth=0)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250250)

<a id="sym-1264489"></a>

## Verse::VerseVM::Startup

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerse.h, строка 15 · prototype

```
void Verse::VerseVM::Startup()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250251)

<a id="sym-1264490"></a>

## Verse::VerseVM::Shutdown

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerse.h, строка 16 · prototype

```
void Verse::VerseVM::Shutdown()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250252)

<a id="sym-1264491"></a>

## Verse::VerseVM::GetEngineEnvironment

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerse.h, строка 18 · prototype

```
IEngineEnvironment * Verse::VerseVM::GetEngineEnvironment()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250253)

<a id="sym-1264492"></a>

## Verse::VerseVM::SetEngineEnvironment

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerse.h, строка 19 · prototype

```
void Verse::VerseVM::SetEngineEnvironment(IEngineEnvironment * Environment)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250254)

<a id="sym-1264493"></a>

## Verse::VerseVM::IsUHTGeneratedVerseVNIObject

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerse.h, строка 20 · prototype

```
bool Verse::VerseVM::IsUHTGeneratedVerseVNIObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250255)

<a id="sym-1264494"></a>

## FVersePersistentVar::FVersePersistentVar

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 43 · function

```
FVersePersistentVar::FVersePersistentVar(FString Path,FString RelativePath,Verse::EPersistenceExternalAccess ExternalAccess,TFieldPath<FMapProperty> Property)
```

AST · строки 43–49

```
44 Инициализирует — : Path(::MoveTemp(Path)) , RelativePath(::MoveTemp(RelativePath)) , ExternalAccess(ExternalAccess) , Property(::MoveTemp(Property))
48 Пустое тело функции.
```

<a id="sym-1264495"></a>

## FVersePersistentVar::FVersePersistentVar

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 51 · prototype

```
FVersePersistentVar::FVersePersistentVar()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1264496"></a>

## FVerseSessionVar::FVerseSessionVar

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 68 · function

```
FVerseSessionVar::FVerseSessionVar(TFieldPath<FMapProperty> Property)
```

AST · строки 68–71

```
69 Инициализирует — : Property(::MoveTemp(Property))
70 Пустое тело функции.
```

<a id="sym-1264497"></a>

## FVerseSessionVar::FVerseSessionVar

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 73 · prototype

```
FVerseSessionVar::FVerseSessionVar()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1264498"></a>

## FVerseFunctionDescriptor::FVerseFunctionDescriptor

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 112 · prototype

```
FVerseFunctionDescriptor::FVerseFunctionDescriptor()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1264499"></a>

## FVerseFunctionDescriptor::FVerseFunctionDescriptor

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 114 · function

```
FVerseFunctionDescriptor::FVerseFunctionDescriptor(UFunction * InFunction,FName InDisplayName,FName InUEName)
```

AST · строки 114–122

```
118 Инициализирует — : Function(InFunction) , DisplayName(InDisplayName) , UEName(InUEName)
121 Пустое тело функции.
```

<a id="sym-1264500"></a>

## UVerseClass::UVerseClass

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 140 · prototype

```
UVerseClass::UVerseClass()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1264501"></a>

## UVerseClass::UVerseClass

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 141 · prototype

```
UVerseClass::UVerseClass(EStaticConstructor,FName InName,uint32 InSize,uint32 InAlignment,EClassFlags InClassFlags,EClassCastFlags InClassCastFlags,const TCHAR * InClassConfigName,EObjectFlags InFlags,ClassConstructorType InClassConstructor,ClassVTableHelperCtorCallerType InClassVTableHelperCtorCaller,FUObjectCppClassStaticFunctions && InCppClassStaticFunctions)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250257)

<a id="sym-1264502"></a>

## UVerseClass::UVerseClass

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 153 · prototype

```
UVerseClass::UVerseClass(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250258)

<a id="sym-1264503"></a>

## UVerseClass::UVerseClass

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 156 · function

```
UVerseClass::UVerseClass(UE::CodeGen::ConstInit::FObjectParams ObjectParams,UE::CodeGen::ConstInit::FUFieldParams UFieldParams,UE::CodeGen::ConstInit::FStructParams StructParams,UE::CodeGen::ConstInit::FClassParams ClassParams,UE::CodeGen::ConstInit::FVerseClassParams InVerseParams)
```

AST · строки 156–187

```
162 Инициализирует — : Super(ObjectParams, UFieldParams, StructParams, ClassParams) , CompiledInMangledPackageVersePath(InVerseParams.MangledPackageVersePath) , SolClassFlags(VCLASS_UHTNative | InVerseParams.VerseClassFlags) , TaskClasses(ConstEval) , PersistentVars(ConstEval) , SessionVars(ConstEval) , VarAccessors(ConstEval) , CompiledInPackageRelativeVersePath(InVerseParams.PackageRelativeVersePath) , PackageRelativeVersePath(ConstEval) , DisplayNameToUENameFunctionMap(ConstEval) , DirectInterfaces(ConstEval) , PropertiesWrittenByInitCDO(ConstEval) , FunctionMangledNames(ConstEval) , PredictsFunctionNames(ConstEval) , PredictsVarNames(ConstEval) , PredictsCoercedFunctions(ConstEval) , PropertyMetadata(ConstEval) #if WITH_VERSE_COMPILER && WITH_EDITORONLY_DATA , PreviousPathName(ConstEval) #endif // WITH_VERSE_COMPILER && WITH_EDITORONLY_DATA #if WITH_VERSE_VM , VerseCallableThunks(InVerseParams.VerseCallableThunks) #endif , NativeTypeDesc(InVerseParams.NativeTypeDesc)
186 Пустое тело функции.
```

<a id="sym-1264504"></a>

## UVerseClass::GetVersePath

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 192 · prototype

```
UE::Core::FVersePath UVerseClass::GetVersePath() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250259)

Комментарий исходника

```
~ Begin UObjectBaseUtility interface
```

<a id="sym-1264505"></a>

## UVerseClass::TrackDefaultInitializedProperties

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 196 · prototype

```
UE_INTERNAL void UVerseClass::TrackDefaultInitializedProperties(void * DefaultData) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 629](symbols-1251.md#sym-1250275)

<a id="sym-1264506"></a>

## UVerseClass::TrackDefaultInitializedPropertiesOfGlobalField

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 199 · prototype

```
AUTORTFM_DISABLE void UVerseClass::TrackDefaultInitializedPropertiesOfGlobalField(Verse::FAllocationContext Context,UObject * Module,Verse::VValue Value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3145](symbols-1250.md#sym-1249502)

<a id="sym-1264507"></a>

## UVerseClass::IsAsset

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 208 · prototype

```
bool UVerseClass::IsAsset() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250264)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-1264508"></a>

## UVerseClass::GetPreloadDependencies

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 209 · prototype

```
void UVerseClass::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250265)

<a id="sym-1264509"></a>

## UVerseClass::GetAssetRegistryTags

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 210 · prototype

```
void UVerseClass::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250266)

<a id="sym-1264510"></a>

## UVerseClass::PreSave

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 211 · prototype

```
void UVerseClass::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250288)

<a id="sym-1264511"></a>

## UVerseClass::GetAssetRegistryTagMetadata

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 213 · prototype

```
void UVerseClass::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250267)

<a id="sym-1264512"></a>

## UVerseClass::Link

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 218 · prototype

```
AUTORTFM_DISABLE void UVerseClass::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

Комментарий исходника

```
~ Begin UStruct interface
```

<a id="sym-1264513"></a>

## UVerseClass::PreloadChildren

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 219 · prototype

```
void UVerseClass::PreloadChildren(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250262)

<a id="sym-1264514"></a>

## UVerseClass::GetAuthoredNameForField

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 220 · prototype

```
FString UVerseClass::GetAuthoredNameForField(const FField * Field) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250263)

<a id="sym-1264515"></a>

## UVerseClass::GetPropertyLinkFlags

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 221 · prototype

```
UE_INTERNAL EStructPropertyLinkFlags UVerseClass::GetPropertyLinkFlags(UStruct * ContainerStruct,FProperty * Property) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1264516"></a>

## UVerseClass::PostInitInstance

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 225 · prototype

```
void UVerseClass::PostInitInstance(UObject * InObj,FObjectInstancingGraph * InstanceGraph)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250269)

Комментарий исходника

```
~ Begin UClass interface
```

<a id="sym-1264517"></a>

## UVerseClass::PostLoadInstance

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 226 · prototype

```
void UVerseClass::PostLoadInstance(UObject * InObj)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250270)

<a id="sym-1264518"></a>

## UVerseClass::SetupObjectInitializer

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 227 · prototype

```
void UVerseClass::SetupObjectInitializer(FObjectInitializer & ObjectInitializer) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250271)

<a id="sym-1264519"></a>

## UVerseClass::CanCreateAssetOfClass

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 228 · function

```
bool UVerseClass::CanCreateAssetOfClass() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 228–231

```
230 Возвращает false
```

<a id="sym-1264520"></a>

## UVerseClass::CanCreateInstanceDataObject

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 233 · prototype

```
bool UVerseClass::CanCreateInstanceDataObject() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250274)

<a id="sym-1264521"></a>

## UVerseClass::SerializeDefaultObject

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 234 · prototype

```
void UVerseClass::SerializeDefaultObject(UObject * Object,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250275)

<a id="sym-1264522"></a>

## UVerseClass::GetReinstancedClassPathName_Impl

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 237 · prototype

```
FTopLevelAssetPath UVerseClass::GetReinstancedClassPathName_Impl() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250284)

<a id="sym-1264523"></a>

## UVerseClass::GetPrefixCPP

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 242 · prototype

```
const TCHAR * UVerseClass::GetPrefixCPP() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250285)

Комментарий исходника

```
UField interface.
```

<a id="sym-1264524"></a>

## UVerseClass::SetShape

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 342 · prototype

```
void UVerseClass::SetShape(Verse::FAllocationContext Context,Verse::VShape * InShape)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250315)

<a id="sym-1264525"></a>

## UVerseClass::GetVerseClass

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 344 · prototype

```
Verse::VClass * UVerseClass::GetVerseClass(Verse::FAllocationContext Context,UClass * Class)
```

[Разбор связанной реализации](symbols-1262.md#sym-1262000)

<a id="sym-1264526"></a>

## UVerseClass::GetShape

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 347 · prototype

```
Verse::VShape * UVerseClass::GetShape(Verse::FAllocationContext Context,UClass * Class)
```

[Разбор связанной реализации](symbols-1263.md#sym-1262001)

Комментарий исходника

```
Locate a shape for Class, which may be a UVerseClass or some other kind of imported UClass.
```

<a id="sym-1264527"></a>

## UVerseClass::GetShapeForLoadField

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 349 · prototype

```
Verse::VShape & UVerseClass::GetShapeForLoadField(Verse::FAllocationContext Context,UClass * Class)
```

[Разбор связанной реализации](symbols-1263.md#sym-1262002)

Комментарий исходника

```
Locate a shape for Class or a superclass. Useful when loading from prefabs that were not reflected to Verse.
```

<a id="sym-1264528"></a>

## UVerseClass::LoadField

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 351 · prototype

```
Verse::FOpResult UVerseClass::LoadField(Verse::FAllocationContext Context,UObject * Object,Verse::VUniqueString & FieldName,Verse::VValue Self=Verse::VValue ())
```

[Разбор связанной реализации](symbols-1263.md#sym-1262003)

<a id="sym-1264529"></a>

## UVerseClass::LoadField

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 352 · prototype

```
AUTORTFM_DISABLE Verse::FOpResult UVerseClass::LoadField(Verse::FAllocationContext Context,UObject * Object,const Verse::VShape::VEntry * Field,Verse::VValue Self=Verse::VValue ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1264530"></a>

## UVerseClass::VisitMembers

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 354 · prototype

```
AUTORTFM_DISABLE void UVerseClass::VisitMembers(Verse::FAllocationContext,UObject * Object,Verse::FDebuggerVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264531"></a>

## UVerseClass::AddReferencedObjects

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 356 · prototype

```
void UVerseClass::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250319)

<a id="sym-1264532"></a>

## UVerseClass::RenameDefaultSubobjects

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 363 · prototype

```
void UVerseClass::RenameDefaultSubobjects(UObject * InObject)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250300)

Комментарий исходника

```
Renames default sub-objects on a CDO so that they're unique (named after properties they are assigned to)
@param  InObject Object (usually a CDO) whose default sub-objects are to be renamed
```

<a id="sym-1264533"></a>

## UVerseClass::PrePopulateVerseFields

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 370 · prototype

```
void UVerseClass::PrePopulateVerseFields(UObject * CDO)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250302)

Комментарий исходника

```
Pre-populates verse fields on a CDO by reading properties tagged with the @field attribute
and inserting their values into the corresponding array properties on the CDO.
@param  CDO   The class default object to populate
```

<a id="sym-1264534"></a>

## UVerseClass::RenameSubobjectsOfGlobalField

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 376 · prototype

```
AUTORTFM_DISABLE void UVerseClass::RenameSubobjectsOfGlobalField(Verse::FAllocationContext Context,UObject * Module,const FString & GlobalFieldName,Verse::VValue Value)
```

Комментарий исходника

```
used to rename "subobjects" of module-scope globals so that the serialization system across
the server/cooker/editor refers to these objects using consistent names. (this is the
module-scope vvm analogue of RenameDefaultSubobjects.)
```

<a id="sym-1264535"></a>

## UVerseClass::ValidateSubobjectArchetypes

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 388 · prototype

```
bool UVerseClass::ValidateSubobjectArchetypes(UObject * InObject,UObject * InArchetype)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250305)

Комментарий исходника

```
Checks that the sub-objects of a given Verse object are using the correct sub-archetype.
@param  InObject Object whose default sub-objects we are validating
@param  InArchetype The archetype of InObject
```

<a id="sym-1264536"></a>

## UVerseClass::SetNeedsSubobjectInstancingForLoadedInstances

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 390 · function

```
void UVerseClass::SetNeedsSubobjectInstancingForLoadedInstances(bool bNeedsInstancing)
```

AST · строки 390–393

```
392 Записывает в bNeedsPostLoadSubobjectInstancing значение RefLink && bNeedsInstancing
```

<a id="sym-1264537"></a>

## UVerseClass::EnableDynamicInstancedReferenceSupport

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 396 · prototype

```
void UVerseClass::EnableDynamicInstancedReferenceSupport()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250323)

Комментарий исходника

```
Allows dynamic instanced reference support to be toggled on/off for this class.
```

<a id="sym-1264538"></a>

## UVerseClass::DisableDynamicInstancedReferenceSupport

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 397 · prototype

```
void UVerseClass::DisableDynamicInstancedReferenceSupport()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250324)

<a id="sym-1264539"></a>

## UVerseClass::IsNativeBound

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 399 · function

```
bool UVerseClass::IsNativeBound() const
```

AST · строки 399–399

```
399 Возвращает (SolClassFlags & VCLASS_NativeBound) != VCLASS_None
```

<a id="sym-1264540"></a>

## UVerseClass::IsUniversallyAccessible

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 400 · function

```
bool UVerseClass::IsUniversallyAccessible() const
```

AST · строки 400–400

```
400 Возвращает (SolClassFlags & VCLASS_UniversallyAccessible) != VCLASS_None
```

<a id="sym-1264541"></a>

## UVerseClass::IsConcrete

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 401 · function

```
bool UVerseClass::IsConcrete() const
```

AST · строки 401–401

```
401 Возвращает (SolClassFlags & VCLASS_Concrete) != VCLASS_None
```

<a id="sym-1264542"></a>

## UVerseClass::IsVerseModule

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 402 · function

```
bool UVerseClass::IsVerseModule() const
```

AST · строки 402–402

```
402 Возвращает (SolClassFlags & VCLASS_Module) != VCLASS_None
```

<a id="sym-1264543"></a>

## UVerseClass::IsUHTNative

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 403 · function

```
bool UVerseClass::IsUHTNative() const
```

AST · строки 403–403

```
403 Возвращает (SolClassFlags & VCLASS_UHTNative) != VCLASS_None
```

<a id="sym-1264544"></a>

## UVerseClass::IsEpicInternal

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 404 · function

```
bool UVerseClass::IsEpicInternal() const
```

AST · строки 404–404

```
404 Возвращает (SolClassFlags & VCLASS_EpicInternal) != VCLASS_None
```

<a id="sym-1264545"></a>

## UVerseClass::HasInstancedSemantics

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 405 · function

```
bool UVerseClass::HasInstancedSemantics() const
```

AST · строки 405–405

```
405 Возвращает (SolClassFlags & VCLASS_HasInstancedSemantics) != VCLASS_None
```

<a id="sym-1264546"></a>

## UVerseClass::HasTransientSubobjects

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 406 · function

```
bool UVerseClass::HasTransientSubobjects() const
```

AST · строки 406–406

```
406 Возвращает (SolClassFlags & VCLASS_HasTransientSubobjects) != VCLASS_None
```

<a id="sym-1264547"></a>

## UVerseClass::IsFinalSuper

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 407 · function

```
bool UVerseClass::IsFinalSuper() const
```

AST · строки 407–407

```
407 Возвращает (SolClassFlags & VCLASS_FinalSuper) != VCLASS_None
```

<a id="sym-1264548"></a>

## UVerseClass::IsExplicitlyCastable

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 408 · function

```
bool UVerseClass::IsExplicitlyCastable() const
```

AST · строки 408–408

```
408 Возвращает (SolClassFlags & VCLASS_Castable) != VCLASS_None
```

<a id="sym-1264549"></a>

## UVerseClass::IsConstructorEpicInternal

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 409 · function

```
bool UVerseClass::IsConstructorEpicInternal() const
```

AST · строки 409–409

```
409 Возвращает (SolClassFlags & VCLASS_EpicInternalConstructor) != VCLASS_None
```

<a id="sym-1264550"></a>

## UVerseClass::IsPersistable

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 410 · function

```
bool UVerseClass::IsPersistable() const
```

AST · строки 410–410

```
410 Возвращает (SolClassFlags & VCLASS_Persistable) != VCLASS_None
```

<a id="sym-1264551"></a>

## UVerseClass::IsParametric

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 411 · function

```
bool UVerseClass::IsParametric() const
```

AST · строки 411–411

```
411 Возвращает (SolClassFlags & VCLASS_Parametric) != VCLASS_None
```

<a id="sym-1264552"></a>

## UVerseClass::IsPersonaConstructible

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 412 · function

```
bool UVerseClass::IsPersonaConstructible() const
```

AST · строки 412–412

```
412 Возвращает (SolClassFlags & VCLASS_PersonaConstructible) != VCLASS_None
```

<a id="sym-1264553"></a>

## UVerseClass::IsErrIncomplete

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 413 · function

```
bool UVerseClass::IsErrIncomplete() const
```

AST · строки 413–413

```
413 Возвращает (SolClassFlags & VCLASS_Err_Incomplete) != VCLASS_None
```

<a id="sym-1264554"></a>

## UVerseClass::SetNativeBound

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 415 · function

```
void UVerseClass::SetNativeBound()
```

AST · строки 415–415

```
415 Обновляет SolClassFlags операцией |= с VCLASS_NativeBound
```

<a id="sym-1264555"></a>

## UVerseClass::SetHasTransientSubobjects

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 416 · function

```
void UVerseClass::SetHasTransientSubobjects()
```

AST · строки 416–416

```
416 Обновляет SolClassFlags операцией |= с VCLASS_HasTransientSubobjects
```

<a id="sym-1264556"></a>

## UVerseClass::ForEachClassInHierarchy

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 425 · function

```
bool UVerseClass::ForEachClassInHierarchy(TFunc && Func,EFieldIterationFlags Flags=EFieldIterationFlags::IncludeAll) const
```

AST · строки 425–455

```
427 Если (!Func(this))
429   Возвращает false
432 Если (EnumHasAnyFlags(Flags, EFieldIterationFlags::IncludeSuper))
434   Если (const UVerseClass* Super = Cast<UVerseClass>(GetSuperClass()))
436     Если (!Super->ForEachClassInHierarchy(Func, Flags))
438       Возвращает false
443 Если (EnumHasAnyFlags(Flags, EFieldIterationFlags::IncludeInterfaces))
445   Перебор — for (const TObjectPtr<UVerseClass>& Interface : DirectInterfaces)
447     Если (!Interface->ForEachClassInHierarchy(Func, Flags))
449       Возвращает false
454 Возвращает true
```

<a id="sym-1264557"></a>

## UVerseClass::FindPredictsVarPropertyName

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 457 · function

```
const FName * UVerseClass::FindPredictsVarPropertyName(const FAnsiString & VarName) const
```

AST · строки 457–465

```
459 Объявляет — const FName* Result = nullptr;
460 Вызывает ForEachClassInHierarchy([&Result, &VarName](const UVerseClass* Class) { Result = Class->PredictsVarNames.Find(VarName); return Result == nullptr; })
464 Возвращает Result
```

<a id="sym-1264558"></a>

## UVerseClass::FindPredictsVarPropertyName::__anon3e5ff06b0102

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 460 · function

```
UVerseClass::FindPredictsVarPropertyName::__anon3e5ff06b0102(const UVerseClass* Class)
```

Лямбда AST · строки 460–463

```
460 Захват лямбды — [&Result, &VarName]
461 Записывает в Result значение Class->PredictsVarNames.Find(VarName)
462 Возвращает Result == nullptr
```

<a id="sym-1264559"></a>

## UVerseClass::FindAccessors

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 467 · function

```
const FVerseClassVarAccessors * UVerseClass::FindAccessors(FName VarName) const
```

AST · строки 467–475

```
469 Объявляет — const FVerseClassVarAccessors* Result = nullptr;
470 Вызывает ForEachClassInHierarchy([&Result, &VarName](const UVerseClass* Class) { Result = Class->VarAccessors.Find(VarName); return Result == nullptr; })
474 Возвращает Result
```

<a id="sym-1264560"></a>

## UVerseClass::FindAccessors::__anon3e5ff06b0202

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 470 · function

```
UVerseClass::FindAccessors::__anon3e5ff06b0202(const UVerseClass* Class)
```

Лямбда AST · строки 470–473

```
470 Захват лямбды — [&Result, &VarName]
471 Записывает в Result значение Class->VarAccessors.Find(VarName)
472 Возвращает Result == nullptr
```

<a id="sym-1264561"></a>

## UVerseClass::CanMemberFunctionBeCalledFromPredicts

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 477 · function

```
bool UVerseClass::CanMemberFunctionBeCalledFromPredicts(FName FuncName)
```

AST · строки 477–485

```
479 Объявляет — bool bFound = false;
480 Вызывает ForEachClassInHierarchy([&bFound, &FuncName](const UVerseClass* Class) { bFound = Class->PredictsFunctionNames.Contains(FuncName); return !bFound; })
484 Возвращает bFound
```

<a id="sym-1264562"></a>

## UVerseClass::CanMemberFunctionBeCalledFromPredicts::__anon3e5ff06b0302

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 480 · function

```
UVerseClass::CanMemberFunctionBeCalledFromPredicts::__anon3e5ff06b0302(const UVerseClass* Class)
```

Лямбда AST · строки 480–483

```
480 Захват лямбды — [&bFound, &FuncName]
481 Записывает в bFound значение Class->PredictsFunctionNames.Contains(FuncName)
482 Возвращает !bFound
```

<a id="sym-1264563"></a>

## UVerseClass::CanMemberFunctionBeCalledFromGameplaySystems

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 487 · prototype

```
bool UVerseClass::CanMemberFunctionBeCalledFromGameplaySystems(FName FuncName)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250308)

<a id="sym-1264564"></a>

## UVerseClass::ForEachVerseFunction

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 494 · prototype

```
void UVerseClass::ForEachVerseFunction(TFunctionRef<bool (FVerseFunctionDescriptor)> Operation,EFieldIterationFlags IterationFlags=EFieldIterationFlags::None)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250310)

Комментарий исходника

```
Iterates over Verse Function Properties on the current Verse class and executes a callback with VerseFunction value and its Verse name.
@param Operation callback for each of the found Verse Functions. When the callback returns false, iteration is stopped.
@param IterationFlags Additional options used when iterating over Verse Function properties
```

<a id="sym-1264565"></a>

## UVerseClass::GetFunctionMangledName

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 496 · function

```
FName UVerseClass::GetFunctionMangledName(FName MangledName)
```

AST · строки 496–503

```
498 Если (FName* NewMangledName = FindFunctionMangledName(MangledName))
500   Возвращает *NewMangledName
502 Возвращает MangledName
```

<a id="sym-1264566"></a>

## UVerseClass::FindFunctionMangledName

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 505 · function

```
FName * UVerseClass::FindFunctionMangledName(FName MangledName)
```

AST · строки 505–516

```
507 Если (FName* NewMangledName = FindClassFunctionMangledName(MangledName))
509   Возвращает NewMangledName
511 Если (FName* NewMangledName = FindInterfaceFunctionMangledName(MangledName))
513   Возвращает NewMangledName
515 Возвращает nullptr
```

<a id="sym-1264567"></a>

## UVerseClass::FindInterfaceFunctionMangledName

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 518 · function

```
FName * UVerseClass::FindInterfaceFunctionMangledName(FName MangledName)
```

AST · строки 518–534

```
520 Перебор — for (const FImplementedInterface& Interface : Interfaces)
522   Если (UVerseClass* SuperVerseClass = Cast<UVerseClass>(Interface.Class))
524     Если (FName* NewMangledName = SuperVerseClass->FunctionMangledNames.Find(MangledName))
529       Возвращает NewMangledName
533 Возвращает nullptr
```

<a id="sym-1264568"></a>

## UVerseClass::FindClassFunctionMangledName

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 536 · function

```
FName * UVerseClass::FindClassFunctionMangledName(FName MangledName)
```

AST · строки 536–547

```
538 Если (FName* NewMangledName = FunctionMangledNames.Find(MangledName))
540   Возвращает NewMangledName
542 Если (UVerseClass* SuperVerseClass = Cast<UVerseClass>(GetSuperClass()))
544   Возвращает SuperVerseClass->FindClassFunctionMangledName(MangledName)
546 Возвращает nullptr
```

<a id="sym-1264569"></a>

## UVerseClass::AddFunctionMangledNames

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 549 · function

```
void UVerseClass::AddFunctionMangledNames(FName OldMangledName,FName NewMangledName)
```

AST · строки 549–565

```
551 Если (OldMangledName != NewMangledName)
553   Если (FName* OtherNewMangledName = FindFunctionMangledName(OldMangledName))
555     Если (*OtherNewMangledName != NewMangledName)
557       Вызывает FunctionMangledNames.Add(OldMangledName, NAME_None)
560   Иначе
562     Вызывает FunctionMangledNames.Add(OldMangledName, NewMangledName)
```

<a id="sym-1264570"></a>

## UVerseClass::FindVerseFunctionByDisplayName

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 575 · prototype

```
FVerseFunctionDescriptor UVerseClass::FindVerseFunctionByDisplayName(UObject * Object,const FString & DisplayName,EFieldIterationFlags SearchFlags=EFieldIterationFlags::None)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250312)

<a id="sym-1264571"></a>

## UVerseClass::FindVerseFunctionByDisplayName

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 576 · prototype

```
FVerseFunctionDescriptor UVerseClass::FindVerseFunctionByDisplayName(const FString & DisplayName,EFieldIterationFlags SearchFlags=EFieldIterationFlags::None)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250313)

<a id="sym-1264572"></a>

## UVerseClass::GetVerseFunctionParameterCount

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 582 · prototype

```
int32 UVerseClass::GetVerseFunctionParameterCount(UFunction * Func)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250307)

Комментарий исходника

```
Returns the number of parameters a verse function takes
```

<a id="sym-1264573"></a>

## UVerseClass::ResetUHTNative

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 595 · prototype

```
FStaleClassInfo UVerseClass::ResetUHTNative()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250325)

Комментарий исходника

```
Reset the contents of the UHT class and return the reset information so it can be restored if the compiled failed.
Being able to restore will probably not be needed once BPVM is removed
```

<a id="sym-1264574"></a>

## UVerseClass::StripVerseGeneratedFunctions

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 598 · prototype

```
void UVerseClass::StripVerseGeneratedFunctions(TArray<TKeyValuePair<FName,TObjectPtr<UField>>> * StrippedFields)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250326)

Комментарий исходника

```
Strip verse generated functions from the function list and place into the output container for later restoring
```

<a id="sym-1264575"></a>

## UVerseClass::BindVerseFunction

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 601 · prototype

```
void UVerseClass::BindVerseFunction(const char * DecoratedFunctionName,FNativeFuncPtr NativeThunkPtr)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250327)

<a id="sym-1264576"></a>

## UVerseClass::BindVerseCoroClass

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 602 · prototype

```
void UVerseClass::BindVerseCoroClass(const char * DecoratedFunctionName,FNativeFuncPtr NativeThunkPtr)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250329)

<a id="sym-1264577"></a>

## UVerseClass::SetVerseCallableThunks

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 607 · prototype

```
void UVerseClass::SetVerseCallableThunks(const FVerseCallableThunk * InThunks,uint32 NumThunks)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250330)

Комментарий исходника

```
Set a table of thunks for native functions callable from Verse. Parameter should be a static array as it will not be copied.
```

<a id="sym-1264578"></a>

## UVerseClass::BindVerseCallableFunctions

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 608 · prototype

```
void UVerseClass::BindVerseCallableFunctions(Verse::VPackage * VersePackage,FUtf8StringView VerseScopePath)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250331)

<a id="sym-1264579"></a>

## UVerseClass::GetNativeTypeDesc

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 611 · function

```
const FVniTypeDesc * UVerseClass::GetNativeTypeDesc()
```

AST · строки 611–614

```
613 Возвращает NativeTypeDesc
```

<a id="sym-1264580"></a>

## UVerseClass::SetNativeTypeDesc

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 615 · function

```
void UVerseClass::SetNativeTypeDesc(const FVniTypeDesc * InNativeTypeDesc)
```

Выполняет присваивание NativeTypeDesc из InNativeTypeDesc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 615–615

```
615 Записывает в NativeTypeDesc значение InNativeTypeDesc
```

<a id="sym-1264581"></a>

## UVerseClass::CallInitInstanceFunctions

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 618 · prototype

```
void UVerseClass::CallInitInstanceFunctions(UObject * InObj,FObjectInstancingGraph * InstanceGraph)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250289)

<a id="sym-1264582"></a>

## UVerseClass::CallPropertyInitInstanceFunctions

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 619 · prototype

```
void UVerseClass::CallPropertyInitInstanceFunctions(UObject * InObj,FObjectInstancingGraph * InstanceGraph)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250291)

<a id="sym-1264583"></a>

## UVerseClass::AddPersistentVars

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 622 · prototype

```
void UVerseClass::AddPersistentVars(UObject *)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250286)

<a id="sym-1264584"></a>

## UVerseClass::AddSessionVars

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 625 · prototype

```
void UVerseClass::AddSessionVars(UObject *)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250287)

<a id="sym-1264585"></a>

## Verse::IsInternalCodegenAsset

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseClass.h, строка 641 · prototype

```
bool Verse::IsInternalCodegenAsset(const UObject & Object)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250332)

<a id="sym-1264586"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseEffectSet.h, строка 26 · prototype

```
ENUM_CLASS_FLAGS(EVerseEffectSet)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1264587"></a>

## UVerseEnum::UVerseEnum

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseEnum.h, строка 39 · prototype

```
UVerseEnum::UVerseEnum(const FObjectInitializer & ObjectInitialzer)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250333)

<a id="sym-1264588"></a>

## UVerseEnum::UVerseEnum

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseEnum.h, строка 42 · function

```
UVerseEnum::UVerseEnum(UE::CodeGen::ConstInit::FObjectParams ObjectParams,UE::CodeGen::ConstInit::FUFieldParams UFieldParams,UE::CodeGen::ConstInit::FEnumParams EnumParams,UE::CodeGen::ConstInit::FVerseEnumParams InEnumParams)
```

AST · строки 42–53

```
47 Инициализирует — : Super(ObjectParams, UFieldParams, EnumParams) , CompiledInQualifiedName(InEnumParams.QualifiedName) , VerseEnumFlags(EVerseEnumFlags::UHTNative) , QualifiedName(ConstEval) , NativeTypeDesc(InEnumParams.NativeTypeDesc)
52 Пустое тело функции.
```

<a id="sym-1264589"></a>

## UVerseEnum::Serialize

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseEnum.h, строка 68 · prototype

```
void UVerseEnum::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250334)

Комментарий исходника

```
UObject interface.
```

<a id="sym-1264590"></a>

## UVerseEnum::PreSave

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseEnum.h, строка 69 · prototype

```
void UVerseEnum::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250335)

<a id="sym-1264591"></a>

## UVerseEnum::IsNativeBound

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseEnum.h, строка 71 · function

```
bool UVerseEnum::IsNativeBound() const
```

Возвращает результат EnumHasAnyFlags с аргументами VerseEnumFlags, EVerseEnumFlags::NativeBound. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает EnumHasAnyFlags(VerseEnumFlags, EVerseEnumFlags::NativeBound)
```

<a id="sym-1264592"></a>

## UVerseEnum::IsUHTNative

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseEnum.h, строка 72 · function

```
bool UVerseEnum::IsUHTNative() const
```

Возвращает результат EnumHasAnyFlags с аргументами VerseEnumFlags, EVerseEnumFlags::UHTNative. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает EnumHasAnyFlags(VerseEnumFlags, EVerseEnumFlags::UHTNative)
```

<a id="sym-1264593"></a>

## UVerseEnum::SetNativeBound

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseEnum.h, строка 74 · function

```
void UVerseEnum::SetNativeBound()
```

AST · строки 74–74

```
74 Обновляет VerseEnumFlags операцией |= с EVerseEnumFlags::NativeBound
```

<a id="sym-1264594"></a>

## UVerseEnum::GetNativeTypeDesc

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseEnum.h, строка 80 · function

```
const FVniTypeDesc * UVerseEnum::GetNativeTypeDesc()
```

AST · строки 80–83

```
82 Возвращает NativeTypeDesc
```

<a id="sym-1264595"></a>

## UVerseEnum::SetNativeTypeDesc

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseEnum.h, строка 84 · function

```
void UVerseEnum::SetNativeTypeDesc(const FVniTypeDesc * InNativeTypeDesc)
```

Выполняет присваивание NativeTypeDesc из InNativeTypeDesc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–84

```
84 Записывает в NativeTypeDesc значение InNativeTypeDesc
```

<a id="sym-1264596"></a>

## UVerseFunction::UVerseFunction

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseFunction.h, строка 35 · prototype

```
UVerseFunction::UVerseFunction(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250336)

<a id="sym-1264597"></a>

## UVerseFunction::UVerseFunction

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseFunction.h, строка 36 · prototype

```
UVerseFunction::UVerseFunction(const FObjectInitializer & ObjectInitializer,UFunction * InSuperFunction,EFunctionFlags InFunctionFlags=FUNC_None,SIZE_T ParamsSize=0)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250337)

<a id="sym-1264598"></a>

## UVerseFunction::UVerseFunction

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseFunction.h, строка 39 · function

```
UVerseFunction::UVerseFunction(UE::CodeGen::ConstInit::FObjectParams ObjectParams,UE::CodeGen::ConstInit::FUFieldParams UFieldParams,UE::CodeGen::ConstInit::FStructParams StructParams,UE::CodeGen::ConstInit::FFunctionParams FunctionParams,UE::CodeGen::ConstInit::FVerseFunctionParams InParams)
```

AST · строки 39–49

```
45 Инициализирует — : Super(ObjectParams, UFieldParams, StructParams, FunctionParams) , CompiledInAlternateNameUTF8(InParams.AlternateNameUTF8) , VerseFunctionFlags(EVerseFunctionFlags::UHTNative)
48 Пустое тело функции.
```

<a id="sym-1264599"></a>

## UVerseFunction::IsUHTNative

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseFunction.h, строка 65 · function

```
bool UVerseFunction::IsUHTNative()
```

Возвращает результат EnumHasAnyFlags с аргументами VerseFunctionFlags, EVerseFunctionFlags::UHTNative. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает EnumHasAnyFlags(VerseFunctionFlags, EVerseFunctionFlags::UHTNative)
```

<a id="sym-1264600"></a>

## UVerseFunction::IsAccessibleFromEngineGameplay

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseFunction.h, строка 70 · function

```
bool UVerseFunction::IsAccessibleFromEngineGameplay() const
```

Возвращает результат EnumHasAnyFlags с аргументами VerseFunctionFlags, EVerseFunctionFlags::AccessibleFromEngineGameplay. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает EnumHasAnyFlags(VerseFunctionFlags, EVerseFunctionFlags::AccessibleFromEngineGameplay)
```

<a id="sym-1264601"></a>

## UVerseFunction::IsVerseGeneratedFunction

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseFunction.h, строка 75 · function

```
bool UVerseFunction::IsVerseGeneratedFunction(UField * Field)
```

AST · строки 75–82

```
77 Если (UVerseFunction* VerseFunction = Cast<UVerseFunction>(Field))
79   Возвращает !VerseFunction->IsUHTNative()
81 Возвращает false
```

<a id="sym-1264602"></a>

## UVerseFunction::GetUFunctionFName

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseFunction.h, строка 85 · prototype

```
FName UVerseFunction::GetUFunctionFName(Verse::VFunction & Callee)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250345)

<a id="sym-1264603"></a>

## UVerseFunction::AddReferencedObjects

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseFunction.h, строка 87 · prototype

```
void UVerseFunction::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250338)

<a id="sym-1264604"></a>

## UVerseFunction::Bind

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseFunction.h, строка 92 · prototype

```
void UVerseFunction::Bind()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250341)

<a id="sym-1264605"></a>

## UVerseFunction::TryBindingCoroutine

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseFunction.h, строка 96 · prototype

```
bool UVerseFunction::TryBindingCoroutine()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250343)

<a id="sym-1264606"></a>

## VerseHangDetection::VerseHangThreshold

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseHangDetection.h, строка 15 · prototype

```
float VerseHangDetection::VerseHangThreshold()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250354)

<a id="sym-1264607"></a>

## VerseHangDetection::ShouldExcludeOverhead

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseHangDetection.h, строка 16 · prototype

```
bool VerseHangDetection::ShouldExcludeOverhead()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250355)

<a id="sym-1264608"></a>

## VerseHangDetection::IsComputationLimitExceeded

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseHangDetection.h, строка 17 · prototype

```
bool VerseHangDetection::IsComputationLimitExceeded(const double StartTime,double HangThreshold=VerseHangThreshold ())
```

[Разбор связанной реализации](symbols-1251.md#sym-1250356)

<a id="sym-1264609"></a>

## VerseHangDetection::InstallOverheadTracking

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseHangDetection.h, строка 25 · prototype

```
void VerseHangDetection::InstallOverheadTracking(TFunction<void ()> OnOverheadBegin,TFunction<void (double Duration)> OnOverheadEnd)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250357)

Комментарий исходника

```
Installs callbacks to be invoked when entering and exiting overhead scopes.

@param OnOverheadBegin Callback invoked when entering an overhead scope.
@param OnOverheadEnd Callback invoked when exiting an overhead scope (with the time duration spent within it).
```

<a id="sym-1264610"></a>

## VerseHangDetection::UninstallOverheadTracking

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseHangDetection.h, строка 30 · prototype

```
void VerseHangDetection::UninstallOverheadTracking()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250358)

Комментарий исходника

```
Clears installed callbacks that were being used for tracking overhead scopes.
```

<a id="sym-1264611"></a>

## VerseHangDetection::BeginOverheadScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseHangDetection.h, строка 35 · prototype

```
void VerseHangDetection::BeginOverheadScope()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250359)

Комментарий исходника

```
Marks the beginning of an overhead scope.
```

<a id="sym-1264612"></a>

## VerseHangDetection::EndOverheadScope

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseHangDetection.h, строка 40 · prototype

```
void VerseHangDetection::EndOverheadScope()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250360)

Комментарий исходника

```
Marks the end of an overhead scope.
```

<a id="sym-1264613"></a>

## UVerseStruct::UVerseStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 38 · prototype

```
UVerseStruct::UVerseStruct()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1264614"></a>

## UVerseStruct::UVerseStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 39 · prototype

```
UVerseStruct::UVerseStruct(const FObjectInitializer & ObjectInitializer,UScriptStruct * InSuperStruct,ICppStructOps * InCppStructOps=nullptr,EStructFlags InStructFlags=STRUCT_NoFlags,SIZE_T ExplicitSize=0,SIZE_T ExplicitAlignment=0)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250361)

<a id="sym-1264615"></a>

## UVerseStruct::UVerseStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 46 · prototype

```
UVerseStruct::UVerseStruct(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250362)

<a id="sym-1264616"></a>

## UVerseStruct::UVerseStruct

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 52 · function

```
UVerseStruct::UVerseStruct(UE::CodeGen::ConstInit::FObjectParams ObjectParams,UE::CodeGen::ConstInit::FUFieldParams UFieldParams,UE::CodeGen::ConstInit::FStructParams StructParams,UE::CodeGen::ConstInit::FScriptStructParams ScriptStructParams,UE::CodeGen::ConstInit::FVerseStructParams InVerseParams)
```

AST · строки 52–66

```
58 Инициализирует — : Super(ObjectParams, UFieldParams, StructParams, ScriptStructParams) , CompiledInQualifiedName(InVerseParams.QualifiedName) , VerseClassFlags(VCLASS_UHTNative | InVerseParams.VerseClassFlags) , QualifiedName(ConstEval) , Guid(InVerseParams.GuidA, InVerseParams.GuidB, InVerseParams.GuidC, InVerseParams.GuidD) , PropertyMetadata(ConstEval) , NativeTypeDesc(InVerseParams.NativeTypeDesc)
65 Пустое тело функции.
```

<a id="sym-1264617"></a>

## UVerseStruct::Serialize

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 70 · prototype

```
void UVerseStruct::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250363)

Комментарий исходника

```
UObject implementation
```

<a id="sym-1264618"></a>

## UVerseStruct::PreSave

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 71 · prototype

```
void UVerseStruct::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250365)

<a id="sym-1264619"></a>

## UVerseStruct::IsNameStableForNetworking

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 72 · function

```
bool UVerseStruct::IsNameStableForNetworking() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–72

```
72 Возвращает true
```

<a id="sym-1264620"></a>

## UVerseStruct::Link

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 76 · prototype

```
AUTORTFM_DISABLE void UVerseStruct::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

Комментарий исходника

```
Creates the field/property links and gets structure ready for use at runtime
```

<a id="sym-1264621"></a>

## UVerseStruct::GetAuthoredNameForField

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 77 · prototype

```
FString UVerseStruct::GetAuthoredNameForField(const FField * Field) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250368)

<a id="sym-1264622"></a>

## UVerseStruct::GetStructTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 80 · prototype

```
uint32 UVerseStruct::GetStructTypeHash(const void * Src) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250366)

Комментарий исходника

```
UScriptStruct implementation
```

<a id="sym-1264623"></a>

## UVerseStruct::GetCustomGuid

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 81 · function

```
FGuid UVerseStruct::GetCustomGuid() const
```

AST · строки 81–81

```
81 Возвращает Guid
```

<a id="sym-1264624"></a>

## UVerseStruct::GetAssetRegistryTags

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 84 · prototype

```
void UVerseStruct::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250367)

<a id="sym-1264625"></a>

## UVerseStruct::ResetUHTNative

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 132 · prototype

```
void UVerseStruct::ResetUHTNative()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250370)

<a id="sym-1264626"></a>

## UVerseStruct::SetShape

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 133 · prototype

```
void UVerseStruct::SetShape(Verse::FAllocationContext Context,Verse::VShape * InShape)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250371)

<a id="sym-1264627"></a>

## UVerseStruct::AddReferencedObjects

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 135 · prototype

```
void UVerseStruct::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250372)

<a id="sym-1264628"></a>

## UVerseStruct::AssembleReferenceTokenStream

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 136 · prototype

```
void UVerseStruct::AssembleReferenceTokenStream(bool bForce=false)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250373)

<a id="sym-1264629"></a>

## UVerseStruct::InvokeDefaultFactoryFunction

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 139 · prototype

```
void UVerseStruct::InvokeDefaultFactoryFunction(uint8 * InStructData) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250369)

<a id="sym-1264630"></a>

## UVerseStruct::IsNativeBound

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 141 · function

```
bool UVerseStruct::IsNativeBound() const
```

AST · строки 141–141

```
141 Возвращает (VerseClassFlags & VCLASS_NativeBound) != VCLASS_None
```

<a id="sym-1264631"></a>

## UVerseStruct::IsUHTNative

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 142 · function

```
bool UVerseStruct::IsUHTNative() const
```

AST · строки 142–142

```
142 Возвращает (VerseClassFlags & VCLASS_UHTNative) != VCLASS_None
```

<a id="sym-1264632"></a>

## UVerseStruct::IsTuple

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 143 · function

```
bool UVerseStruct::IsTuple() const
```

AST · строки 143–143

```
143 Возвращает (VerseClassFlags & VCLASS_Tuple) != VCLASS_None
```

<a id="sym-1264633"></a>

## UVerseStruct::IsParametric

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 144 · function

```
bool UVerseStruct::IsParametric() const
```

AST · строки 144–144

```
144 Возвращает (VerseClassFlags & VCLASS_Parametric) != VCLASS_None
```

<a id="sym-1264634"></a>

## UVerseStruct::IsPersonaConstructible

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 145 · function

```
bool UVerseStruct::IsPersonaConstructible() const
```

AST · строки 145–145

```
145 Возвращает (VerseClassFlags & VCLASS_PersonaConstructible) != VCLASS_None
```

<a id="sym-1264635"></a>

## UVerseStruct::SetNativeBound

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 147 · function

```
void UVerseStruct::SetNativeBound()
```

AST · строки 147–147

```
147 Обновляет VerseClassFlags операцией |= с VCLASS_NativeBound
```

<a id="sym-1264636"></a>

## UVerseStruct::GetNativeTypeDesc

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 149 · function

```
const FVniTypeDesc * UVerseStruct::GetNativeTypeDesc()
```

AST · строки 149–149

```
149 Возвращает NativeTypeDesc
```

<a id="sym-1264637"></a>

## UVerseStruct::SetNativeTypeDesc

Source/Runtime/CoreUObject/Public/VerseVM/VVMVerseStruct.h, строка 150 · function

```
void UVerseStruct::SetNativeTypeDesc(const FVniTypeDesc * InNativeTypeDesc)
```

Выполняет присваивание NativeTypeDesc из InNativeTypeDesc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–150

```
150 Записывает в NativeTypeDesc значение InNativeTypeDesc
```

<a id="sym-1264638"></a>

## Verse::TWeakBarrier::TWeakBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakBarrier.h, строка 23 · prototype

```
Verse::TWeakBarrier::TWeakBarrier()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1264639"></a>

## Verse::TWeakBarrier::TWeakBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakBarrier.h, строка 26 · function

```
Verse::TWeakBarrier::TWeakBarrier(const TWeakBarrier & Other)
```

AST · строки 26–29

```
28 Записывает в Value значение RunReadBarrier(FAccessContextPromise(), Other.Value)
```

<a id="sym-1264640"></a>

## Verse::TWeakBarrier::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakBarrier.h, строка 31 · function

```
TWeakBarrier & Verse::TWeakBarrier::operator =(const TWeakBarrier & Other)
```

Границы Ctags · строки 31–35

```
33 Записывает в Value значение RunReadBarrier(FAccessContextPromise(), Other.Value)
34 Возвращает *this
```

<a id="sym-1264641"></a>

## Verse::TWeakBarrier::TWeakBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakBarrier.h, строка 38 · function

```
Verse::TWeakBarrier::TWeakBarrier(TWeakBarrier && Other)
```

AST · строки 38–42

```
40 Записывает в Value значение RunReadBarrier(FAccessContextPromise(), Other.Value)
41 Вызывает Other.Reset()
```

<a id="sym-1264642"></a>

## Verse::TWeakBarrier::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakBarrier.h, строка 44 · function

```
TWeakBarrier & Verse::TWeakBarrier::operator =(TWeakBarrier && Other)
```

Границы Ctags · строки 44–49

```
46 Записывает в Value значение RunReadBarrier(FAccessContextPromise(), Other.Value)
47 Вызывает Other.Reset()
48 Возвращает *this
```

<a id="sym-1264643"></a>

## Verse::TWeakBarrier::TWeakBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakBarrier.h, строка 51 · function

```
Verse::TWeakBarrier::TWeakBarrier(TValue Value)
```

AST · строки 51–54

```
52 Инициализирует — : Value(Value)
53 Пустое тело функции.
```

<a id="sym-1264644"></a>

## Verse::TWeakBarrier::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakBarrier.h, строка 56 · function

```
TWeakBarrier & Verse::TWeakBarrier::operator =(TValue InValue)
```

Границы Ctags · строки 56–60

```
58 Записывает в Value значение RunReadBarrier(FAccessContextPromise(), InValue)
59 Возвращает *this
```

<a id="sym-1264645"></a>

## Verse::TWeakBarrier::TWeakBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakBarrier.h, строка 63 · function

```
Verse::TWeakBarrier::TWeakBarrier(std::enable_if_t<!bIsVValue,U> & Value)
```

AST · строки 63–66

```
64 Инициализирует — : Value(&Value)
65 Пустое тело функции.
```

<a id="sym-1264646"></a>

## Verse::TWeakBarrier::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakBarrier.h, строка 68 · function

```
bool Verse::TWeakBarrier::operator ==(const TWeakBarrier & Other) const
```

Результат определяет оператор == для левого операнда Value и правого операнда Other.Value.

AST · строки 68–71

```
70 Возвращает Value == Other.Value
```

<a id="sym-1264647"></a>

## Verse::TWeakBarrier::Set

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakBarrier.h, строка 74 · function

```
std::enable_if_t<!bIsVValue,TResult> Verse::TWeakBarrier::Set(T & NewValue)
```

AST · строки 74–77

```
76 Записывает в Value значение &NewValue
```

<a id="sym-1264648"></a>

## Verse::TWeakBarrier::Set

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakBarrier.h, строка 79 · function

```
void Verse::TWeakBarrier::Set(TValue NewValue)
```

Выполняет присваивание Value из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в Value значение NewValue
```

<a id="sym-1264649"></a>

## Verse::TWeakBarrier::Reset

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakBarrier.h, строка 84 · function

```
void Verse::TWeakBarrier::Reset()
```

AST · строки 84–94

```
86 Если (bIsVValue)
88   Записывает в Value значение {}
90 Иначе
92   Записывает в Value значение nullptr
```

<a id="sym-1264650"></a>

## Verse::TWeakBarrier::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakBarrier.h, строка 96 · function

```
TValue Verse::TWeakBarrier::Get(FAccessContext Context) const
```

Возвращает результат RunReadBarrier с аргументами Context, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает RunReadBarrier(Context, Value)
```

<a id="sym-1264651"></a>

## Verse::TWeakBarrier::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakBarrier.h, строка 97 · function

```
TValue Verse::TWeakBarrier::Get() const
```

AST · строки 97–97

```
97 Возвращает RunReadBarrier(FAccessContextPromise(), Value)
```

<a id="sym-1264652"></a>

## Verse::TWeakBarrier::operator ->

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakBarrier.h, строка 103 · function

```
std::enable_if_t<!bIsVValue &&!bIsAux,TResult> Verse::TWeakBarrier::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает Get()
```

<a id="sym-1264653"></a>

## Verse::TWeakBarrier::operator *

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakBarrier.h, строка 106 · function

```
std::enable_if_t<!bIsVValue &&!bIsAux,TResult &> Verse::TWeakBarrier::operator *() const
```

AST · строки 106–106

```
106 Возвращает *Get()
```

<a id="sym-1264654"></a>

## Verse::TWeakBarrier::operator bool

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakBarrier.h, строка 108 · function

```
Verse::TWeakBarrier::operator bool() const
```

Границы Ctags · строки 108–108

```
108 Возвращает !!Get()
```

<a id="sym-1264655"></a>

## Verse::TWeakBarrier::ClearWeakDuringCensus

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakBarrier.h, строка 115 · function

```
bool Verse::TWeakBarrier::ClearWeakDuringCensus()
```

AST · строки 115–138

```
117 Объявляет — std::atomic<TEncodedValue>* ValuePtr = reinterpret_cast<std::atomic<TEncodedValue>*>(&Value);
118 Объявляет — TValue ValueCopy = Value;
119 Если (bIsVValue)
121   Объявляет — uint64 EncodedValueCopy = ValueCopy.GetEncodedBits();
122   Если (const VCell* Cell = ValueCopy.ExtractCell())
124     Если (!FHeap::IsMarked(Cell))
126       Возвращает ValuePtr->compare_exchange_strong(EncodedValueCopy, VValue().GetEncodedBits(), std::memory_order_relaxed)
130 Иначе
132   Если (ValueCopy && !FHeap::IsMarked(ValueCopy))
134     Возвращает ValuePtr->compare_exchange_strong(ValueCopy, nullptr, std::memory_order_relaxed)
137 Возвращает false
```

<a id="sym-1264656"></a>

## Verse::TWeakBarrier::RunReadBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakBarrier.h, строка 144 · function

```
TValue Verse::TWeakBarrier::RunReadBarrier(ContextType Context,TValue Value)
```

AST · строки 144–195

```
146 Если (FHeap::GetWeakBarrierState() == EWeakBarrierState::Inactive)
148   Возвращает Value
150 Если (bIsAux)
152   Если (!FHeap::IsMarked(Value.GetPtr()))
154     Вызывает FAccessContext(Context).RunAuxWeakReadBarrierUnmarkedWhenActive(Value.GetPtr())
157 Иначе
157   Если (bIsVValue)
159     Если (VCell* Cell = Value.ExtractCell())
161       Если (!FHeap::IsMarked(Cell))
164         Записывает в Cell значение FAccessContext(Context).RunWeakReadBarrierUnmarkedWhenActive(Cell)
165         Если (Cell)
167           Возвращает *Cell
169         Иначе
171           Возвращает VValue()
175     Возвращает Value
177   Иначе
179     Если (Value)
181       Если (FHeap::IsMarked(Value))
183         Возвращает Value
185       Иначе
187         Возвращает BitCast<TValue>(FAccessContext(Context).RunWeakReadBarrierUnmarkedWhenActive(Value))
190     Иначе
192       Возвращает nullptr
```

<a id="sym-1264657"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakBarrier.h, строка 199 · function

```
uint32 Verse::GetTypeHash(const TWeakBarrier<T> & WeakBarrier)
```

AST · строки 199–203

```
201 Объявляет — using ::GetTypeHash;
202 Возвращает GetTypeHash(WeakBarrier.Get())
```

<a id="sym-1264658"></a>

## Verse::VWeakCellMap::New

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakCellMap.h, строка 20 · function

```
AUTORTFM_DISABLE VWeakCellMap & Verse::VWeakCellMap::New(FAllocationContext Context)
```

Границы Ctags · строки 20–23

```
22 Возвращает *new (Context.Allocate(FHeap::DestructorAndCensusSpace, sizeof(VWeakCellMap))) VWeakCellMap(Context)
```

<a id="sym-1264659"></a>

## Verse::VWeakCellMap::Find

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakCellMap.h, строка 25 · prototype

```
VCell * Verse::VWeakCellMap::Find(FAccessContext Context,VCell * Key)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250375)

<a id="sym-1264660"></a>

## Verse::VWeakCellMap::Add

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakCellMap.h, строка 26 · prototype

```
void Verse::VWeakCellMap::Add(FAccessContext Context,VCell * Key,VCell * Value)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250376)

<a id="sym-1264661"></a>

## Verse::VWeakCellMap::Remove

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakCellMap.h, строка 27 · prototype

```
void Verse::VWeakCellMap::Remove(VCell * Key)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250377)

<a id="sym-1264662"></a>

## Verse::VWeakCellMap::ForEach

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakCellMap.h, строка 29 · prototype

```
void Verse::VWeakCellMap::ForEach(FunctorType && Functor)
```

[Разбор связанной реализации](symbols-1263.md#sym-1262004)

<a id="sym-1264663"></a>

## Verse::VWeakCellMap::IsEmpty

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakCellMap.h, строка 35 · function

```
bool Verse::VWeakCellMap::IsEmpty() const
```

Возвращает результат Map.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает Map.IsEmpty()
```

<a id="sym-1264664"></a>

## Verse::VWeakCellMap::GetAllocatedSize

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakCellMap.h, строка 37 · function

```
size_t Verse::VWeakCellMap::GetAllocatedSize() const
```

Возвращает результат Map.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает Map.GetAllocatedSize()
```

<a id="sym-1264665"></a>

## Verse::VWeakCellMap::VWeakCellMap

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakCellMap.h, строка 43 · prototype

```
AUTORTFM_DISABLE Verse::VWeakCellMap::VWeakCellMap(FAllocationContext Context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264666"></a>

## Verse::VWeakCellMap::~VWeakCellMap

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakCellMap.h, строка 44 · prototype

```
Verse::VWeakCellMap::~VWeakCellMap()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250381)

<a id="sym-1264667"></a>

## Verse::VWeakCellMap::ConductCensusImpl

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakCellMap.h, строка 46 · prototype

```
void Verse::VWeakCellMap::ConductCensusImpl()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250379)

<a id="sym-1264668"></a>

## Verse::FWeakKeyMap::FWeakKeyMap

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakKeyMap.h, строка 37 · prototype

```
Verse::FWeakKeyMap::FWeakKeyMap()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250382)

<a id="sym-1264669"></a>

## Verse::FWeakKeyMap::~FWeakKeyMap

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakKeyMap.h, строка 38 · prototype

```
Verse::FWeakKeyMap::~FWeakKeyMap()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250383)

<a id="sym-1264670"></a>

## Verse::FWeakKeyMap::IsEmpty

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakKeyMap.h, строка 40 · function

```
bool Verse::FWeakKeyMap::IsEmpty() const
```

Возвращает результат InternalMap.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает InternalMap.IsEmpty()
```

<a id="sym-1264671"></a>

## Verse::FWeakKeyMap::HasEntriesForKey

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakKeyMap.h, строка 46 · prototype

```
bool Verse::FWeakKeyMap::HasEntriesForKey(VCell * Key) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250384)

Комментарий исходника

```
This is just to support testing.
```

<a id="sym-1264672"></a>

## Verse::FWeakKeyMap::Add

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakKeyMap.h, строка 48 · prototype

```
void Verse::FWeakKeyMap::Add(VCell * Key,VCell * Map,VCell * Value)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250385)

<a id="sym-1264673"></a>

## Verse::FWeakKeyMap::Remove

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakKeyMap.h, строка 49 · prototype

```
void Verse::FWeakKeyMap::Remove(VCell * Key,VCell * Map)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250386)

<a id="sym-1264674"></a>

## Verse::FWeakKeyMap::Visit

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakKeyMap.h, строка 52 · prototype

```
void Verse::FWeakKeyMap::Visit(VCell * Key,TVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250387)

<a id="sym-1264675"></a>

## Verse::FWeakKeyMap::ConductCensus

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakKeyMap.h, строка 54 · prototype

```
void Verse::FWeakKeyMap::ConductCensus()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250388)

<a id="sym-1264676"></a>

## Verse::FWeakKeyMap::GetAllocatedSize

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakKeyMap.h, строка 56 · function

```
size_t Verse::FWeakKeyMap::GetAllocatedSize() const
```

Возвращает результат InternalMap.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает InternalMap.GetAllocatedSize()
```

<a id="sym-1264677"></a>

## Verse::FWeakKeyMapGuard::FWeakKeyMapGuard

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakKeyMapGuard.h, строка 15 · function

```
Verse::FWeakKeyMapGuard::FWeakKeyMapGuard(FHeapPageHeader * Header)
```

AST · строки 15–18

```
16 Инициализирует — : Guard(Header)
17 Пустое тело функции.
```

<a id="sym-1264678"></a>

## Verse::FWeakKeyMapGuard::TryGet

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakKeyMapGuard.h, строка 20 · function

```
FWeakKeyMap * Verse::FWeakKeyMapGuard::TryGet()
```

Возвращает результат GetRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает GetRef()
```

<a id="sym-1264679"></a>

## Verse::FWeakKeyMapGuard::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakKeyMapGuard.h, строка 25 · function

```
FWeakKeyMap * Verse::FWeakKeyMapGuard::Get()
```

AST · строки 25–35

```
27 Если (GetRef())
29   Возвращает GetRef()
31 Иначе
33   Возвращает GetSlow()
```

<a id="sym-1264680"></a>

## Verse::FWeakKeyMapGuard::ConductCensus

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakKeyMapGuard.h, строка 39 · prototype

```
bool Verse::FWeakKeyMapGuard::ConductCensus()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250389)

Комментарий исходника

```
Returns true if this page no longer has a weak key map.
If this returns false, then it also accounts for the native memory usage of this map.
```

<a id="sym-1264681"></a>

## Verse::FWeakKeyMapGuard::GetSlow

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakKeyMapGuard.h, строка 42 · prototype

```
FWeakKeyMap * Verse::FWeakKeyMapGuard::GetSlow()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250390)

<a id="sym-1264682"></a>

## Verse::FWeakKeyMapGuard::GetRef

Source/Runtime/CoreUObject/Public/VerseVM/VVMWeakKeyMapGuard.h, строка 44 · function

```
FWeakKeyMap * & Verse::FWeakKeyMapGuard::GetRef() const
```

Границы Ctags · строки 44–47

```
46 Возвращает *reinterpret_cast<FWeakKeyMap**>(Guard.GetClientDataPtr())
```

<a id="sym-1264683"></a>

## Verse::IsTransactional

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 38 · function

```
bool Verse::IsTransactional()
```

AST · строки 38–41

```
40 Возвращает WriteMode == EWriteMode::Transactional || (WriteMode == EWriteMode::Default && AutoRTFM::IsClosed())
```

<a id="sym-1264684"></a>

## Verse::TWriteBarrier::TWriteBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 63 · prototype

```
V_FORCEINLINE Verse::TWriteBarrier::TWriteBarrier()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1264685"></a>

## Verse::TWriteBarrier::TWriteBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 66 · function

```
V_FORCEINLINE Verse::TWriteBarrier::TWriteBarrier(const TWriteBarrier & Other)
```

AST · строки 66–69

```
68 Вызывает Set(FAccessContextPromise(), Other.Value)
```

<a id="sym-1264686"></a>

## Verse::TWriteBarrier::operator =

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 71 · function

```
V_FORCEINLINE TWriteBarrier & Verse::TWriteBarrier::operator =(const TWriteBarrier & Other)
```

Границы Ctags · строки 71–75

```
73 Вызывает Set(FAccessContextPromise(), Other.Value)
74 Возвращает *this
```

<a id="sym-1264687"></a>

## Verse::TWriteBarrier::Equals

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 77 · function

```
bool Verse::TWriteBarrier::Equals(const TWriteBarrier & Other) const
```

Результат определяет оператор == для левого операнда Value и правого операнда Other.Value.

AST · строки 77–80

```
79 Возвращает Value == Other.Value
```

<a id="sym-1264688"></a>

## Verse::TWriteBarrier::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 83 · function

```
bool Verse::TWriteBarrier::operator ==(const TWriteBarrier & Other) const
```

Возвращает результат Equals с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает Equals(Other)
```

<a id="sym-1264689"></a>

## Verse::TWriteBarrier::operator ==

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 91 · function

```
bool Verse::TWriteBarrier::operator ==(TConstValue Other) const
```

Результат определяет оператор == для левого операнда Value и правого операнда Other.

AST · строки 91–94

```
93 Возвращает Value == Other
```

<a id="sym-1264690"></a>

## Verse::TWriteBarrier::TWriteBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 96 · function

```
V_FORCEINLINE Verse::TWriteBarrier::TWriteBarrier(FAccessContext Context,TValue Value)
```

Передаёт управление Set с аргументами Context, Value. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает Set(Context, Value)
```

<a id="sym-1264691"></a>

## Verse::TWriteBarrier::TWriteBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 101 · function

```
V_FORCEINLINE Verse::TWriteBarrier::TWriteBarrier(FAccessContext Context,T & Value)
```

Передаёт управление Set с аргументами Context, &Value. Сам вызов записан как отдельная инструкция.

AST · строки 101–105

```
104 Вызывает Set(Context, &Value)
```

<a id="sym-1264692"></a>

## Verse::TWriteBarrier::ResetTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 107 · prototype

```
AUTORTFM_OPEN void Verse::TWriteBarrier::ResetTransactionally()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 119](symbols-1265.md#sym-1264693)

<a id="sym-1264693"></a>

## Verse::TWriteBarrier::Reset

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 111 · function

```
V_FORCEINLINE void Verse::TWriteBarrier::Reset()
```

AST с фрагментами · строки 111–129

```
113 Операция — static_assert(bCanSetTransactionally || WriteMode != EWriteMode::Transactional);
114 Если (IsTransactional<WriteMode>())
116   Вызывает V_DIE_UNLESS(bCanSetTransactionally)
117   Если (bCanSetTransactionally)
119     Вызывает ResetTransactionally()
122 Иначе
124   Операция — UE_AUTORTFM_OPEN { Value = {}; }
```

<a id="sym-1264694"></a>

## Verse::TWriteBarrier::SetTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 131 · prototype

```
AUTORTFM_OPEN void Verse::TWriteBarrier::SetTransactionally(FAccessContext Context,TValue NewValue)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 143](symbols-1265.md#sym-1264695)

<a id="sym-1264695"></a>

## Verse::TWriteBarrier::Set

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 135 · function

```
V_FORCEINLINE void Verse::TWriteBarrier::Set(FAccessContext Context,TValue NewValue)
```

AST с фрагментами · строки 135–154

```
137 Операция — static_assert(bCanSetTransactionally || WriteMode != EWriteMode::Transactional);
138 Если (IsTransactional<WriteMode>())
140   Вызывает V_DIE_UNLESS(bCanSetTransactionally)
141   Если (bCanSetTransactionally)
143     Вызывает SetTransactionally(Context, NewValue)
146 Иначе
148   Операция — UE_AUTORTFM_OPEN { RunBarrier(Context, NewValue)
151   Записывает в Value значение NewValue
152 Операция — ;
```

<a id="sym-1264696"></a>

## Verse::TWriteBarrier::SetTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 156 · function

```
V_FORCEINLINE void Verse::TWriteBarrier::SetTransactionally(FAccessContext Context,T & NewValue)
```

Передаёт управление SetTransactionally с аргументами Context, &NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 156–160

```
159 Вызывает SetTransactionally(Context, &NewValue)
```

<a id="sym-1264697"></a>

## Verse::TWriteBarrier::Set

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 162 · function

```
V_FORCEINLINE void Verse::TWriteBarrier::Set(FAccessContext Context,T & NewValue)
```

Передаёт управление Set с аргументами Context, &NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 162–166

```
165 Вызывает Set(Context, &NewValue)
```

<a id="sym-1264698"></a>

## Verse::TWriteBarrier::SetTrailed

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 168 · prototype

```
void Verse::TWriteBarrier::SetTrailed(FAllocationContext,FTrail &,TValue)
```

[Разбор связанной реализации](symbols-1263.md#sym-1262005)

<a id="sym-1264699"></a>

## Verse::TWriteBarrier::SetNonCellNorPlaceholder

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 170 · function

```
V_FORCEINLINE void Verse::TWriteBarrier::SetNonCellNorPlaceholder(VValue NewValue)
```

AST с фрагментами · строки 170–190

```
173 Вызывает checkSlow(!NewValue.IsCell())
174 Вызывает checkSlow(!NewValue.IsPlaceholder())
175 Операция — UE_IF_CONSTEVAL { Value = NewValue
```

<a id="sym-1264700"></a>

## Verse::TWriteBarrier::SetNonCellNorPlaceholderTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 192 · prototype

```
AUTORTFM_OPEN void Verse::TWriteBarrier::SetNonCellNorPlaceholderTransactionally(VValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264701"></a>

## Verse::TWriteBarrier::SetNonCellNorPlaceholderTrailed

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 195 · prototype

```
void Verse::TWriteBarrier::SetNonCellNorPlaceholderTrailed(FAllocationContext,FTrail &,VValue)
```

[Разбор связанной реализации](symbols-1263.md#sym-1262006)

<a id="sym-1264702"></a>

## Verse::TWriteBarrier::Get

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 198 · function

```
TValue Verse::TWriteBarrier::Get() const
```

AST · строки 198–198

```
198 Возвращает Value
```

<a id="sym-1264703"></a>

## Verse::TWriteBarrier::Follow

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 200 · function

```
std::enable_if_t<bIsVValue,TResult> Verse::TWriteBarrier::Follow() const
```

AST · строки 200–200

```
200 Возвращает Get().Follow()
```

<a id="sym-1264704"></a>

## Verse::TWriteBarrier::operator ->

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 205 · function

```
T * Verse::TWriteBarrier::operator ->() const
```

AST · строки 205–209

```
208 Возвращает Value
```

<a id="sym-1264705"></a>

## Verse::TWriteBarrier::operator *

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 212 · function

```
T & Verse::TWriteBarrier::operator *() const
```

Границы Ctags · строки 212–216

```
215 Возвращает *Value
```

<a id="sym-1264706"></a>

## Verse::TWriteBarrier::operator bool

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 218 · function

```
Verse::TWriteBarrier::operator bool() const
```

Границы Ctags · строки 218–218

```
218 Возвращает !!Value
```

<a id="sym-1264707"></a>

## Verse::GetTypeHash

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 220 · function

```
uint32 Verse::GetTypeHash(const TWriteBarrier<T> & WriteBarrier)
```

AST · строки 220–235

```
222 Объявляет — using ::GetTypeHash;
223 Если (bIsVValue)
225   Возвращает GetTypeHash(WriteBarrier.Get())
227 Иначе
227   Если (WriteBarrier)
229     Возвращает GetTypeHash(*WriteBarrier.Get())
231   Иначе
233     Возвращает 0
```

<a id="sym-1264708"></a>

## Verse::TWriteBarrier::RunBarrierSlow

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 241 · function

```
AUTORTFM_OPEN FORCENOINLINE void Verse::TWriteBarrier::RunBarrierSlow(ContextType Context,TValue Value)
```

AST · строки 241–276

```
243 Если (bIsAux)
245   Если (Value.GetPtr() && !FHeap::IsMarked(Value.GetPtr()))
247     Вызывает FAccessContext(Context).RunAuxWriteBarrierNonNullDuringMarking(Value.GetPtr())
250 Иначе
250   Если (bIsVValue)
252     Если (VCell* Cell = Value.ExtractCell())
254       Если (!FHeap::IsMarked(Cell))
257         Вызывает FAccessContext(Context).RunWriteBarrierNonNullDuringMarking(Cell)
260     Иначе
260       Если (UObject* Object = Value.ExtractUObject())
262         Если (UE::GC::GIsIncrementalReachabilityPending)
264           Вызывает Object->VerseMarkAsReachable()
268   Иначе
270     Объявляет — VCell* Cell = reinterpret_cast<VCell*>(Value);
271     Если (Cell && !FHeap::IsMarked(Cell))
273       Вызывает FAccessContext(Context).RunWriteBarrierNonNullDuringMarking(Cell)
```

<a id="sym-1264709"></a>

## Verse::TWriteBarrier::RunBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 279 · function

```
void Verse::TWriteBarrier::RunBarrier(ContextType Context,TValue Value)
```

AST · строки 279–285

```
281 Если (FHeap::IsMarking())
283   Вызывает RunBarrierSlow(Context, Value)
```

<a id="sym-1264710"></a>

## Verse::TWriteBarrier

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 289 · prototype

```
Verse::TWriteBarrier(FAccessContext,TArg && Arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264711"></a>

## Verse::RollbackAutoRTFMWrite

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 336 · prototype

```
void Verse::RollbackAutoRTFMWrite(void * LogicalAddress,const void * Data,size_t Size,autortfm_write_flags Flags)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250391)

Комментарий исходника

```
Called by AutoRTFM when a transaction is aborted that contains writes with
the AutoRTFM::EWriteFlags::CustomRollback flag. This flag is used exclusively
by TWriteBarrier so that write-barriers are performed for rollbacks of the
TWriteBarrier value.
```

<a id="sym-1264712"></a>

## Verse::TWriteBarrier::ResetTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 339 · function

```
void Verse::TWriteBarrier::ResetTransactionally()
```

Передаёт управление AutoRTFM::Assign с аргументами Value, TValue{}, AutoRTFMWriteFlagsFor<TWriteBarrier<T>>. Сам вызов записан как отдельная инструкция.

AST · строки 339–343

```
342 Вызывает AutoRTFM::Assign(Value, TValue{}, AutoRTFMWriteFlagsFor<TWriteBarrier<T>>)
```

<a id="sym-1264713"></a>

## Verse::TWriteBarrier::SetTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 346 · function

```
V_FORCEINLINE void Verse::TWriteBarrier::SetTransactionally(FAccessContext Context,TValue NewValue)
```

AST · строки 346–352

```
349 Вызывает RunBarrier(Context, NewValue)
351 Вызывает AutoRTFM::Assign(Value, NewValue, AutoRTFMWriteFlagsFor<TWriteBarrier<T>>)
```

<a id="sym-1264714"></a>

## Verse::TWriteBarrier::SetNonCellNorPlaceholderTransactionally

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 355 · function

```
V_FORCEINLINE void Verse::TWriteBarrier::SetNonCellNorPlaceholderTransactionally(VValue NewValue)
```

Передаёт управление AutoRTFM::Assign с аргументами Value, NewValue, AutoRTFMWriteFlagsFor<TWriteBarrier<T>>. Сам вызов записан как отдельная инструкция.

AST · строки 355–359

```
358 Вызывает AutoRTFM::Assign(Value, NewValue, AutoRTFMWriteFlagsFor<TWriteBarrier<T>>)
```

<a id="sym-1264715"></a>

## FReferenceCollector::AddReferencedVerseValue

Source/Runtime/CoreUObject/Public/VerseVM/VVMWriteBarrier.h, строка 364 · function

```
void FReferenceCollector::AddReferencedVerseValue(Verse::TWriteBarrier<VCellType> & InValue,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 364–387

```
366 Если (Verse::TWriteBarrier<VCellType>::bIsAux)
368   Операция — static_assert(!Verse::TWriteBarrier<VCellType>::bIsAux, "AddReferencedVerseValue: Element must be a VValue or a type derived from VCell");
370 Иначе
370   Если (Verse::TWriteBarrier<VCellType>::bIsVValue)
372     Объявляет — Verse::VValue Value = InValue.Get();
373     Если (Verse::VCell* Cell = Value.ExtractCell())
375       Вызывает HandleVCellReference(Cell, ReferencingObject, ReferencingProperty)
377     Иначе
377       Если (UObject* Object = Value.ExtractUObject())
379         Вызывает HandleObjectReference(Object, ReferencingObject, ReferencingProperty)
382   Иначе
384     Объявляет — Verse::VCell* Cell = InValue.Get();
385     Вызывает HandleVCellReference(Cell, ReferencingObject, ReferencingProperty)
```

<a id="sym-1264716"></a>

## UClassDefaultObjectTest::StaticClass

Source/Runtime/CoreUObject/Tests/ClassDefaultObjectTest.cpp, строка 26 · prototype

```
UClassDefaultObjectTest::StaticClass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1264717"></a>

## __anon1e51e7010102

Source/Runtime/CoreUObject/Tests/ClassDefaultObjectTest.cpp, строка 37 · function

```
__anon1e51e7010102()
```

Лямбда AST · строки 37–62

```
36 Захват лямбды — [&]
38 Вызывает StartedEvent.Notify()
39 Цикл с условием — while (bContinue.load(std::memory_order_relaxed))
41   Объявляет — UClassDefaultObjectTest* Obj = (UClassDefaultObjectTest*)UClassDefaultObjectTest::StaticClass()->GetDefaultObject(false);
42   Если (Obj)
47     Вызывает std::atomic_thread_fence(std::memory_order_acquire)
48     Вызывает TSAN_AFTER(Obj)
49     Вызывает FPlatformProcess::YieldCycles(FMath::RandRange(0, 4000))
50     Если (!Obj->HasAnyFlags(RF_NeedInitialization))
52       Вызывает FPlatformProcess::YieldCycles(FMath::RandRange(0, 4000))
55       Вызывает std::atomic_thread_fence(std::memory_order_acquire)
56       Вызывает TSAN_AFTER(Obj)
57       Записывает в NumPostInitProperties значение Obj->NumPostInitProperties
58       Завершает вызов без значения
```

<a id="sym-1264718"></a>

## UClassDefaultObjectTest::StaticClass

Source/Runtime/CoreUObject/Tests/ClassDefaultObjectTest.cpp, строка 68 · prototype

```
CHECK (->GetDefaultObject (false)==nullptr) UClassDefaultObjectTest::StaticClass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1264719"></a>

## UClassDefaultObjectTest::StaticClass

Source/Runtime/CoreUObject/Tests/ClassDefaultObjectTest.cpp, строка 71 · prototype

```
UClassDefaultObjectTest::StaticClass()
```

Комментарий исходника

```
Main thread creates the default object.
```

<a id="sym-1264720"></a>

## UClassDefaultObjectTest::StaticClass

Source/Runtime/CoreUObject/Tests/ClassDefaultObjectTest.cpp, строка 86 · prototype

```
UClassDefaultObjectTest::StaticClass()
```

Реализация для этой записи пока не установлена.

<a id="sym-1264721"></a>

## CollectGarbage

Source/Runtime/CoreUObject/Tests/ClassDefaultObjectTest.cpp, строка 88 · prototype

```
CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 668](symbols-1241.md#sym-1240689) · [строка 658](symbols-1246.md#sym-1245170)

<a id="sym-1264722"></a>

## UClassDefaultObjectTest::PostInitProperties

Source/Runtime/CoreUObject/Tests/ClassDefaultObjectTest.h, строка 22 · function

```
void UClassDefaultObjectTest::PostInitProperties()
```

AST · строки 22–27

```
24 Вызывает Super::PostInitProperties()
26 Операция — NumPostInitProperties++
```

<a id="sym-1264723"></a>

## FObjectHandleTestBase::TestResolveFailure

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 27 · function

```
void FObjectHandleTestBase::TestResolveFailure(UE::CoreUObject::Private::FPackedObjectRef PackedRef)
```

AST · строки 27–37

```
29 Объявляет — FSnapshotObjectRefMetrics ObjectRefMetrics(*this);
30 Объявляет — FObjectHandle TargetHandle = FObjectHandle{ PackedRef.EncodedRef };
31 Объявляет — UObject* ResolvedObject = FObjectPtr(TargetHandle).Get();
32 Вызывает ObjectRefMetrics.TestNumResolves(TEXT("NumResolves should be incremented by one after a resolve attempt"), 1)
33 Вызывает ObjectRefMetrics.TestNumReads(TEXT("NumReads should be incremented by one after a resolve attempt"), 1)
35 Вызывает CHECK(ResolvedObject == nullptr)
36 Вызывает ObjectRefMetrics.TestNumFailedResolves(TEXT("NumFailedResolves should be incremented by one after a failed resolve attempt"), 1)
```

<a id="sym-1264724"></a>

## FObjectHandleTestBase::TestResolvableNonNull

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 41 · function

```
void FObjectHandleTestBase::TestResolvableNonNull(const ANSICHAR * PackageName,const ANSICHAR * ObjectName,bool bExpectSubRefReads)
```

AST · строки 41–53

```
44 Объявляет — FSnapshotObjectRefMetrics ObjectRefMetrics(*this);
45 Объявляет — FObjectRef TargetRef(FName(PackageName), NAME_None, NAME_None, UE::CoreUObject::Private::FObjectPathId(ObjectName));
46 Объявляет — UObject* ResolvedObject = TargetRef.Resolve();
47 Объявляет — FObjectPtr Ptr(ResolvedObject);
48 Операция — (void)Ptr.Get()
49 Вызывает TEST_TRUE(TEXT("expected not null"), ResolvedObject != nullptr)
50 Вызывает ObjectRefMetrics.TestNumResolves(TEXT("NumResolves should be incremented by one after a resolve attempt"), 1)
51 Вызывает ObjectRefMetrics.TestNumReads(TEXT("NumReads should be incremented by one after a resolve attempt"), 1, bExpectSubRefReads /*bAllowAdditionalReads*/)
52 Вызывает ObjectRefMetrics.TestNumFailedResolves(TEXT("NumFailedResolves should not change after a successful resolve attempt"), 0)
```

<a id="sym-1264725"></a>

## FObjectHandleTestBase::TestResolveFailure

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 55 · function

```
void FObjectHandleTestBase::TestResolveFailure(const ANSICHAR * PackageName,const ANSICHAR * ObjectName)
```

AST · строки 55–64

```
57 Объявляет — FSnapshotObjectRefMetrics ObjectRefMetrics(*this);
58 Объявляет — FObjectRef TargetRef(FName(PackageName), NAME_None, NAME_None, UE::CoreUObject::Private::FObjectPathId(ObjectName));
59 Объявляет — const UObject* ResolvedObject = TargetRef.Resolve();
60 Вызывает ObjectRefMetrics.TestNumResolves(TEXT("NumResolves should be incremented by one after a resolve attempt"), 1)
61 Вызывает ObjectRefMetrics.TestNumReads(TEXT("NumReads should be incremented by one after a resolve attempt"), 1)
62 Вызывает CHECK(ResolvedObject == nullptr)
63 Вызывает ObjectRefMetrics.TestNumFailedResolves(TEXT("NumFailedResolves should be incremented by one after a failed resolve attempt"), 1)
```

<a id="sym-1264726"></a>

## PackagePtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 162 · prototype

```
FObjectPtr PackagePtr(MakeUnresolvedHandle (TestPackage))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264727"></a>

## Obj1Ptr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 163 · prototype

```
FObjectPtr Obj1Ptr(MakeUnresolvedHandle (Obj1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264728"></a>

## ObjectImport

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 195 · prototype

```
FObjectImport ObjectImport(Obj1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264729"></a>

## ObjectRef

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 196 · prototype

```
FObjectRef ObjectRef(Obj1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264730"></a>

## ObjectImport

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 204 · prototype

```
FObjectImport ObjectImport(Inner1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264731"></a>

## ObjectRef

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 205 · prototype

```
FObjectRef ObjectRef(Inner1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264732"></a>

## __anon6bf67d320102

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 224 · function

```
__anon6bf67d320102(const FObjectRef& SourceRef, UPackage* ObjectPackage, UObject* Object)
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [&ResolveCount]
225 Операция — ++ResolveCount
```

<a id="sym-1264733"></a>

## CHECK

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 242 · prototype

```
CHECK(false)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 268](symbols-1265.md#sym-1264814) · [строка 83](symbols-1265.md#sym-1264933) · [строка 212](symbols-1265.md#sym-1264966) · [строка 247](symbols-1265.md#sym-1264970)

<a id="sym-1264734"></a>

## CHECK

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 246 · prototype

```
CHECK(true)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 268](symbols-1265.md#sym-1264814) · [строка 83](symbols-1265.md#sym-1264933) · [строка 212](symbols-1265.md#sym-1264966) · [строка 247](symbols-1265.md#sym-1264970)

<a id="sym-1264735"></a>

## ObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 257 · prototype

```
FObjectPtr ObjectPtr(FObjectHandle{ PackedObjectRef.EncodedRef })
```

Реализация для этой записи пока не установлена.

<a id="sym-1264736"></a>

## CHECK

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 271 · prototype

```
CHECK(true)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 268](symbols-1265.md#sym-1264814) · [строка 83](symbols-1265.md#sym-1264933) · [строка 212](symbols-1265.md#sym-1264966) · [строка 247](symbols-1265.md#sym-1264970)

<a id="sym-1264737"></a>

## CHECK

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 275 · prototype

```
CHECK(false)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 268](symbols-1265.md#sym-1264814) · [строка 83](symbols-1265.md#sym-1264933) · [строка 212](symbols-1265.md#sym-1264966) · [строка 247](symbols-1265.md#sym-1264970)

<a id="sym-1264738"></a>

## FPtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 303 · prototype

```
FObjectPtr FPtr(MakeUnresolvedHandle (TestObject))
```

Комментарий исходника

```
compare unresolved against nullptr
```

<a id="sym-1264739"></a>

## UE::CoreUObject::Private::MakePackedObjectRef

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 354 · prototype

```
UE::CoreUObject::Private::MakePackedObjectRef(TargetRef)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 6402](symbols-1245.md#sym-1244218) · [строка 371](symbols-1245.md#sym-1244731) · [строка 1138](symbols-1249.md#sym-1248296)

<a id="sym-1264740"></a>

## TestResolveFailure

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 359 · prototype

```
TestResolveFailure(PackedObjectRef)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264741"></a>

## TestResolveFailure

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 361 · prototype

```
TestResolveFailure(UE::CoreUObject::Private::FPackedObjectRef{ 0xFFFFFFFFFFFFFFFFull })
```

Реализация для этой записи пока не установлена.

<a id="sym-1264742"></a>

## TestResolveFailure

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 362 · prototype

```
TestResolveFailure(UE::CoreUObject::Private::FPackedObjectRef{ 0xEFEFEFEFEFEFEFEFull })
```

Реализация для этой записи пока не установлена.

<a id="sym-1264743"></a>

## DummyObjectWithInvalidIndex

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 368 · prototype

```
UObject DummyObjectWithInvalidIndex(EC_StaticConstructor,RF_NoFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264744"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 372 · prototype

```
CHECK (==GetTypeHash (& DummyObjectWithInvalidIndex)) GetTypeHash(DummyObjectHandle)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 863](symbols-1249.md#sym-1248568) · [строка 877](symbols-1249.md#sym-1248569)

<a id="sym-1264745"></a>

## CHECK

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 408 · prototype

```
CHECK(IsObjectHandleTypeSafe (NullObjectHandle))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 268](symbols-1265.md#sym-1264814) · [строка 83](symbols-1265.md#sym-1264933) · [строка 212](symbols-1265.md#sym-1264966) · [строка 247](symbols-1265.md#sym-1264970)

Комментарий исходника

```
NULL/type-safe object handles should report as being safe
```

<a id="sym-1264746"></a>

## CHECK

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 409 · prototype

```
CHECK(IsObjectHandleTypeSafe (TestSafeObjectHandle))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 268](symbols-1265.md#sym-1264814) · [строка 83](symbols-1265.md#sym-1264933) · [строка 212](symbols-1265.md#sym-1264966) · [строка 247](symbols-1265.md#sym-1264970)

<a id="sym-1264747"></a>

## CHECK

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 410 · prototype

```
CHECK(IsObjectHandleTypeSafe (TestSafeInvalidAddressHandle))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 268](symbols-1265.md#sym-1264814) · [строка 83](symbols-1265.md#sym-1264933) · [строка 212](symbols-1265.md#sym-1264966) · [строка 247](symbols-1265.md#sym-1264970)

<a id="sym-1264748"></a>

## CHECK

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 412 · prototype

```
CHECK(IsObjectHandleTypeSafe (TestLateResolveSafeObjectHandle))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 268](symbols-1265.md#sym-1264814) · [строка 83](symbols-1265.md#sym-1264933) · [строка 212](symbols-1265.md#sym-1264966) · [строка 247](symbols-1265.md#sym-1264970)

<a id="sym-1264749"></a>

## CHECK

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 413 · prototype

```
CHECK(IsObjectHandleTypeSafe (TestLateResolveSafeInvalidAddressHandle))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 268](symbols-1265.md#sym-1264814) · [строка 83](symbols-1265.md#sym-1264933) · [строка 212](symbols-1265.md#sym-1264966) · [строка 247](symbols-1265.md#sym-1264970)

<a id="sym-1264750"></a>

## CHECK_FALSE

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 418 · prototype

```
CHECK_FALSE(IsObjectHandleTypeSafe (TestLateResolveUnsafeObjectHandle))
```

[Одноимённые определения макроса](macros.md#macro-177)

<a id="sym-1264751"></a>

## CHECK_FALSE

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 419 · prototype

```
CHECK_FALSE(IsObjectHandleTypeSafe (TestLateResolveUnsafeInvalidAddressHandle))
```

[Одноимённые определения макроса](macros.md#macro-177)

<a id="sym-1264752"></a>

## CHECK_FALSE

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 445 · prototype

```
CHECK_FALSE(IsObjectHandleResolved (TestLateResolveSafeObjectHandle))
```

[Одноимённые определения макроса](macros.md#macro-177)

<a id="sym-1264753"></a>

## CHECK_FALSE

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 446 · prototype

```
CHECK_FALSE(IsObjectHandleResolved (TestLateResolveUnsafeObjectHandle))
```

[Одноимённые определения макроса](macros.md#macro-177)

<a id="sym-1264754"></a>

## CHECK_FALSE

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 447 · prototype

```
CHECK_FALSE(IsObjectHandleResolved (TestLateResolveSafeInvalidAddressHandle))
```

[Одноимённые определения макроса](macros.md#macro-177)

<a id="sym-1264755"></a>

## CHECK_FALSE

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 448 · prototype

```
CHECK_FALSE(IsObjectHandleResolved (TestLateResolveUnsafeInvalidAddressHandle))
```

[Одноимённые определения макроса](macros.md#macro-177)

<a id="sym-1264756"></a>

## CHECK

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 461 · prototype

```
CHECK(IsObjectHandleResolved (TestSafeInvalidAddressHandle))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 268](symbols-1265.md#sym-1264814) · [строка 83](symbols-1265.md#sym-1264933) · [строка 212](symbols-1265.md#sym-1264966) · [строка 247](symbols-1265.md#sym-1264970)

Комментарий исходника

```
unsafe type object handles should report as NOT being resolved (in order to preserve the bit flag on the underlying packed reference)
```

<a id="sym-1264757"></a>

## CHECK

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 463 · prototype

```
CHECK(IsObjectHandleResolved (TestLateResolveSafeObjectHandle))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 268](symbols-1265.md#sym-1264814) · [строка 83](symbols-1265.md#sym-1264933) · [строка 212](symbols-1265.md#sym-1264966) · [строка 247](symbols-1265.md#sym-1264970)

<a id="sym-1264758"></a>

## CHECK_FALSE

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 464 · prototype

```
CHECK_FALSE(IsObjectHandleResolved (TestLateResolveUnsafeObjectHandle))
```

[Одноимённые определения макроса](macros.md#macro-177)

<a id="sym-1264759"></a>

## CHECK

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 465 · prototype

```
CHECK(IsObjectHandleResolved (TestLateResolveSafeInvalidAddressHandle))
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 268](symbols-1265.md#sym-1264814) · [строка 83](symbols-1265.md#sym-1264933) · [строка 212](symbols-1265.md#sym-1264966) · [строка 247](symbols-1265.md#sym-1264970)

<a id="sym-1264760"></a>

## CHECK_FALSE

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 466 · prototype

```
CHECK_FALSE(IsObjectHandleResolved (TestLateResolveUnsafeInvalidAddressHandle))
```

[Одноимённые определения макроса](macros.md#macro-177)

<a id="sym-1264761"></a>

## NullObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 470 · prototype

```
TObjectPtr<UObject> NullObjectPtr(nullptr)
```

Комментарий исходника

```
construct object pointers for testing intentionally different behaviors of UObject-type vs. non-UObject-type bindings
```

<a id="sym-1264762"></a>

## TestSafeObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 471 · prototype

```
TObjectPtr<UObject> TestSafeObjectPtr(TestUnsafeObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264763"></a>

## TestSafeConstObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 472 · prototype

```
TObjectPtr<const UObject> TestSafeConstObjectPtr(TestUnsafeObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264764"></a>

## TestSafeInvalidObjectPtr_Untyped

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 473 · prototype

```
FObjectPtr TestSafeInvalidObjectPtr_Untyped(TestSafeInvalidAddressHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264765"></a>

## TestSafeInvalidObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 474 · prototype

```
TObjectPtr<UObject> TestSafeInvalidObjectPtr(TestSafeInvalidObjectPtr_Untyped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264766"></a>

## TestSafeInvalidConstObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 475 · prototype

```
TObjectPtr<const UObject> TestSafeInvalidConstObjectPtr(TestSafeInvalidObjectPtr_Untyped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264767"></a>

## TestLateResolveUnsafeObjectPtr_Untyped

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 478 · prototype

```
FObjectPtr TestLateResolveUnsafeObjectPtr_Untyped(TestLateResolveUnsafeObjectHandle)
```

Комментарий исходника

```
note: "safe" in this context means the pointer should be type safe because it's bound to the UObject base type, but both reference the same "unsafe" object and as such do not update the handle on resolve
```

<a id="sym-1264768"></a>

## TestLateResolveSafeObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 479 · prototype

```
TObjectPtr<UObject> TestLateResolveSafeObjectPtr(TestLateResolveUnsafeObjectPtr_Untyped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264769"></a>

## TestLateResolveSafeConstObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 480 · prototype

```
TObjectPtr<const UObject> TestLateResolveSafeConstObjectPtr(TestLateResolveUnsafeObjectPtr_Untyped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264770"></a>

## TestLateResolveUnsafeObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 481 · prototype

```
TObjectPtr<UObjectPtrTestClass> TestLateResolveUnsafeObjectPtr(TestLateResolveUnsafeObjectPtr_Untyped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264771"></a>

## TestLateResolveUnsafeConstObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 482 · prototype

```
TObjectPtr<const UObjectPtrTestClass> TestLateResolveUnsafeConstObjectPtr(TestLateResolveUnsafeObjectPtr_Untyped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264772"></a>

## TestLateResolveUnsafeInvalidObjectPtr_Untyped

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 483 · prototype

```
FObjectPtr TestLateResolveUnsafeInvalidObjectPtr_Untyped(TestLateResolveUnsafeInvalidAddressHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264773"></a>

## TestLateResolveSafeInvalidObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 484 · prototype

```
TObjectPtr<UObject> TestLateResolveSafeInvalidObjectPtr(TestLateResolveUnsafeInvalidObjectPtr_Untyped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264774"></a>

## TestLateResolveSafeInvalidConstObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 485 · prototype

```
TObjectPtr<const UObject> TestLateResolveSafeInvalidConstObjectPtr(TestLateResolveUnsafeInvalidObjectPtr_Untyped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264775"></a>

## TestLateResolveUnsafeInvalidObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 486 · prototype

```
TObjectPtr<UObjectPtrTestClass> TestLateResolveUnsafeInvalidObjectPtr(TestLateResolveUnsafeInvalidObjectPtr_Untyped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264776"></a>

## TestLateResolveUnsafeInvalidConstObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 487 · prototype

```
TObjectPtr<const UObjectPtrTestClass> TestLateResolveUnsafeInvalidConstObjectPtr(TestLateResolveUnsafeInvalidObjectPtr_Untyped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264777"></a>

## CHECK

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 495 · prototype

```
CHECK(TestSafeObjectPtr)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 268](symbols-1265.md#sym-1264814) · [строка 83](symbols-1265.md#sym-1264933) · [строка 212](symbols-1265.md#sym-1264966) · [строка 247](symbols-1265.md#sym-1264970)

Комментарий исходника

```
type safe object pointers should evaluate to true/non-NULL (including invalid pointers)
```

<a id="sym-1264778"></a>

## CHECK

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 501 · prototype

```
CHECK(TestSafeConstObjectPtr)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 268](symbols-1265.md#sym-1264814) · [строка 83](symbols-1265.md#sym-1264933) · [строка 212](symbols-1265.md#sym-1264966) · [строка 247](symbols-1265.md#sym-1264970)

<a id="sym-1264779"></a>

## CHECK

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 507 · prototype

```
CHECK(TestSafeInvalidObjectPtr)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 268](symbols-1265.md#sym-1264814) · [строка 83](symbols-1265.md#sym-1264933) · [строка 212](symbols-1265.md#sym-1264966) · [строка 247](symbols-1265.md#sym-1264970)

<a id="sym-1264780"></a>

## CHECK

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 513 · prototype

```
CHECK(TestSafeInvalidConstObjectPtr)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 268](symbols-1265.md#sym-1264814) · [строка 83](symbols-1265.md#sym-1264933) · [строка 212](symbols-1265.md#sym-1264966) · [строка 247](symbols-1265.md#sym-1264970)

<a id="sym-1264781"></a>

## CHECK

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 520 · prototype

```
CHECK(TestLateResolveSafeObjectPtr)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 268](symbols-1265.md#sym-1264814) · [строка 83](symbols-1265.md#sym-1264933) · [строка 212](symbols-1265.md#sym-1264966) · [строка 247](symbols-1265.md#sym-1264970)

<a id="sym-1264782"></a>

## CHECK

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 526 · prototype

```
CHECK(TestLateResolveSafeConstObjectPtr)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 268](symbols-1265.md#sym-1264814) · [строка 83](symbols-1265.md#sym-1264933) · [строка 212](symbols-1265.md#sym-1264966) · [строка 247](symbols-1265.md#sym-1264970)

<a id="sym-1264783"></a>

## CHECK

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 532 · prototype

```
CHECK(TestLateResolveSafeInvalidObjectPtr)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 268](symbols-1265.md#sym-1264814) · [строка 83](symbols-1265.md#sym-1264933) · [строка 212](symbols-1265.md#sym-1264966) · [строка 247](symbols-1265.md#sym-1264970)

<a id="sym-1264784"></a>

## CHECK

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 538 · prototype

```
CHECK(TestLateResolveSafeInvalidConstObjectPtr)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 268](symbols-1265.md#sym-1264814) · [строка 83](symbols-1265.md#sym-1264933) · [строка 212](symbols-1265.md#sym-1264966) · [строка 247](symbols-1265.md#sym-1264970)

<a id="sym-1264785"></a>

## CHECK_FALSE

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 548 · prototype

```
CHECK_FALSE(TestLateResolveUnsafeObjectPtr)
```

[Одноимённые определения макроса](macros.md#macro-177)

<a id="sym-1264786"></a>

## CHECK_FALSE

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 554 · prototype

```
CHECK_FALSE(TestLateResolveUnsafeConstObjectPtr)
```

[Одноимённые определения макроса](macros.md#macro-177)

<a id="sym-1264787"></a>

## CHECK_FALSE

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 560 · prototype

```
CHECK_FALSE(TestLateResolveUnsafeInvalidObjectPtr)
```

[Одноимённые определения макроса](macros.md#macro-177)

<a id="sym-1264788"></a>

## CHECK_FALSE

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 566 · prototype

```
CHECK_FALSE(TestLateResolveUnsafeInvalidConstObjectPtr)
```

[Одноимённые определения макроса](macros.md#macro-177)

<a id="sym-1264789"></a>

## ToRawPtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 667 · prototype

```
CHECK (==TestUnsafeObject) ToRawPtr(TestLateResolveSafeObjectPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264790"></a>

## ToRawPtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 668 · prototype

```
CHECK (==TestUnsafeObject) ToRawPtr(TestLateResolveSafeConstObjectPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264791"></a>

## ToRawPtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 669 · prototype

```
CHECK (==nullptr) ToRawPtr(TestLateResolveUnsafeObjectPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264792"></a>

## ToRawPtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 670 · prototype

```
CHECK (==nullptr) ToRawPtr(TestLateResolveUnsafeConstObjectPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264793"></a>

## ToRawPtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 671 · prototype

```
CHECK (==nullptr) ToRawPtr(TestLateResolveSafeInvalidObjectPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264794"></a>

## ToRawPtr

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 672 · prototype

```
CHECK (==nullptr) ToRawPtr(TestLateResolveUnsafeInvalidObjectPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264795"></a>

## SKIP

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 674 · prototype

```
SKIP()
```

Реализация для этой записи пока не установлена.

<a id="sym-1264796"></a>

## CHECK

Source/Runtime/CoreUObject/Tests/ObjectHandleTest.cpp, строка 675 · prototype

```
CHECK(true)
```

[Одноимённые определения макроса](macros.md#macro-174)

Употребления имени в той же области · [строка 268](symbols-1265.md#sym-1264814) · [строка 83](symbols-1265.md#sym-1264933) · [строка 212](symbols-1265.md#sym-1264966) · [строка 247](symbols-1265.md#sym-1264970)

<a id="sym-1264797"></a>

## UE::CoreObject::Private::Tests::ObjectPinningStressTest

Source/Runtime/CoreUObject/Tests/ObjectPinningTest.cpp, строка 16 · function

```
void UE::CoreObject::Private::Tests::ObjectPinningStressTest(int32 Count,int32 NumTasks)
```

AST · строки 16–66

```
18 Объявляет — TArray<UE::Tasks::FTask> Tasks;
19 Вызывает Tasks.Reserve(NumTasks)
21 Объявляет — std::atomic<int64> Success{ 0 };
22 Объявляет — std::atomic<int64> Failure{ 0 };
24 Цикл — for (int32 Index = 0; Index < Count; ++Index)
26   Объявляет — UObject* Obj = NewObject<UClass>(GetTransientPackage());
28   Объявляет — UE::Tasks::FTaskEvent Trigger(TEXT("Trigger"));
29   Объявляет — FWeakObjectPtr WeakPtr = Obj;
30   Объявляет — auto Lambda = [WeakPtr, &Success, &Failure]() { FPlatformProcess::YieldCycles(FMath::RandRange(0, 10000)); if (TStrongObjectPtr<UObject> StrongPtr = WeakPtr.Pin()) { Success++; for (int i = 0; i < 1000; ++i) { check(WeakPtr.IsValid()); } } else { Failure++; } };
49   Вызывает Tasks.Reset()
51   Цикл — for (int32 TaskIndex = 0; TaskIndex < NumTasks; ++TaskIndex)
53     Вызывает Tasks.Emplace(UE::Tasks::Launch(TEXT("Pin"), [Lambda]() { Lambda(); }, Trigger))
56   Вызывает Trigger.Trigger()
58   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
59   Вызывает UE::Tasks::Wait(Tasks)
60   Если (WeakPtr.IsValid())
62     Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
63     Вызывает check(!WeakPtr.IsValid())
```

<a id="sym-1264798"></a>

## UE::CoreObject::Private::Tests::ObjectPinningStressTest::__anon1e7c2ff90102

Source/Runtime/CoreUObject/Tests/ObjectPinningTest.cpp, строка 32 · function

```
UE::CoreObject::Private::Tests::ObjectPinningStressTest::__anon1e7c2ff90102()
```

Лямбда AST · строки 32–47

```
31 Захват лямбды — [WeakPtr, &Success, &Failure]
33 Вызывает FPlatformProcess::YieldCycles(FMath::RandRange(0, 10000))
35 Если (TStrongObjectPtr<UObject> StrongPtr = WeakPtr.Pin())
37   Операция — Success++
38   Цикл — for (int i = 0; i < 1000; ++i)
40     Вызывает check(WeakPtr.IsValid())
43 Иначе
45   Операция — Failure++
```

<a id="sym-1264799"></a>

## UE::CoreObject::Private::Tests::ObjectPinningStressTest::__anon1e7c2ff90202

Source/Runtime/CoreUObject/Tests/ObjectPinningTest.cpp, строка 53 · function

```
UE::CoreObject::Private::Tests::ObjectPinningStressTest::__anon1e7c2ff90202()
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — [Lambda]
53 Вызывает Lambda()
```

<a id="sym-1264800"></a>

## UE::CoreObject::Private::Tests::FGCObject::StaticInit

Source/Runtime/CoreUObject/Tests/ObjectPinningTest.cpp, строка 71 · prototype

```
UE::CoreObject::Private::Tests::FGCObject::StaticInit()
```

Комментарий исходника

```
We need to be sure we've done the static GC initialization before we start doing a garbage collection.
```

<a id="sym-1264801"></a>

## UE::CoreObject::Private::Tests::LowLevelTasks::FScheduler::Get

Source/Runtime/CoreUObject/Tests/ObjectPinningTest.cpp, строка 74 · prototype

```
UE::CoreObject::Private::Tests::LowLevelTasks::FScheduler::Get()
```

Комментарий исходника

```
Ignore oversubscription limit
```

<a id="sym-1264802"></a>

## UE::CoreObject::Private::Tests::__anon1e7c2ff90302

Source/Runtime/CoreUObject/Tests/ObjectPinningTest.cpp, строка 76 · function

```
UE::CoreObject::Private::Tests::__anon1e7c2ff90302
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — []
76 Вызывает ObjectPinningStressTest(1000, 1)
```

<a id="sym-1264803"></a>

## UE::CoreObject::Private::Tests::__anon1e7c2ff90402

Source/Runtime/CoreUObject/Tests/ObjectPinningTest.cpp, строка 77 · function

```
UE::CoreObject::Private::Tests::__anon1e7c2ff90402
```

Лямбда AST · строки 77–77

```
77 Захват лямбды — []
77 Вызывает ObjectPinningStressTest(1000, 2)
```

<a id="sym-1264804"></a>

## UE::CoreObject::Private::Tests::__anon1e7c2ff90502

Source/Runtime/CoreUObject/Tests/ObjectPinningTest.cpp, строка 78 · function

```
UE::CoreObject::Private::Tests::__anon1e7c2ff90502
```

Лямбда AST · строки 78–78

```
78 Захват лямбды — []
78 Вызывает ObjectPinningStressTest(1000, 4)
```

<a id="sym-1264805"></a>

## __anonfe20390b0102

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 25 · function

```
__anonfe20390b0102(const FObjectRef&, UPackage*, UObject*)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — []
26 Вызывает FAIL("Unexpected resolve during CheckValidObject")
```

<a id="sym-1264806"></a>

## __anonfe20390b0202

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 68 · function

```
__anonfe20390b0202(const TCHAR* Message, ELogVerbosity::Type Verbosity, const FName& Category)
```

Лямбда AST · строки 68–74

```
67 Захват лямбды — []
69 Если (Category == TEXT("LogProperty") && FCString::Strstr(Message, TEXT("Reference will be nulled")) && Verbosity == ELogVerbosity::Type::Warning)
71   Возвращает true
73 Возвращает false
```

<a id="sym-1264807"></a>

## __anonfe20390b0302

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 84 · function

```
__anonfe20390b0302(const FObjectRef & SourceRef, UPackage * ClassPackage, UObject* Object)
```

Лямбда AST · строки 84–89

```
83 Захват лямбды — [&bAllowRead]
85 Если (!bAllowRead)
87   Вызывает FAIL("Unexpected resolve during CheckValidObject")
```

<a id="sym-1264808"></a>

## LOG_SCOPE_VERBOSITY_OVERRIDE

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 142 · prototype

```
LOG_SCOPE_VERBOSITY_OVERRIDE(LogProperty,ELogVerbosity::NoLogging)
```

[Одноимённые определения макроса](macros.md#macro-1529)

Комментарий исходника

```
Disable property warnings that will fire because we're deliberately setting non-nullable properties to null
```

<a id="sym-1264809"></a>

## __anonfe20390b0402

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 157 · function

```
__anonfe20390b0402(const TCHAR* Message, ELogVerbosity::Type Verbosity, const FName& Category)
```

Лямбда AST · строки 157–163

```
156 Захват лямбды — []
158 Если (Category == TEXT("LogProperty") && FCString::Strstr(Message, TEXT("Reference will be defaulted to")) && Verbosity == ELogVerbosity::Type::Warning)
160   Возвращает true
162 Возвращает false
```

<a id="sym-1264810"></a>

## FMockArchive::FMockArchive

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 206 · function

```
FMockArchive::FMockArchive(UObject * Obj)
```

AST · строки 206–209

```
207 Инициализирует — : ArchiveValue(Obj)
208 Пустое тело функции.
```

<a id="sym-1264811"></a>

## FMockArchive::Value::Value

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 215 · function

```
FMockArchive::Value::Value(UObject * Obj)
```

AST · строки 215–215

```
215 Инициализирует — : ObjectValue(Obj)
215 Пустое тело функции.
```

<a id="sym-1264812"></a>

## FMockArchive::operator <<

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 218 · function

```
FArchive & FMockArchive::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 218–222

```
220 Записывает в Value значение ArchiveValue.ObjectPtrValue
221 Возвращает *this
```

<a id="sym-1264813"></a>

## FMockArchive::operator <<

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 224 · function

```
FArchive & FMockArchive::operator <<(UObject * & Value)
```

Границы Ctags · строки 224–228

```
226 Записывает в Value значение ArchiveValue.ObjectValue
227 Возвращает *this
```

<a id="sym-1264814"></a>

## TestSerializeItem

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 232 · function

```
void TestSerializeItem(FName ObjectName)
```

AST с фрагментами · строки 232–283

```
234 Объявляет — UClass* Class = T::StaticClass();
235 Объявляет — FObjectProperty* Property = CastField<FObjectProperty>(Class->FindPropertyByName(TEXT("ObjectPtr")));
236 Вызывает REQUIRE(Property != nullptr)
238 Объявляет — UPackage* TestPackage = NewObject<UPackage>(nullptr, TEXT("/Temp/TestPackageName"), RF_Transient);
239 Вызывает TestPackage->AddToRoot()
240 Операция — ON_SCOPE_EXIT { TestPackage->RemoveFromRoot(); }
244 Объявляет — T* Obj = NewObject<T>(TestPackage, ObjectName);
245 Объявляет — UObjectPtrTestClass* Other = NewObject<UObjectPtrTestClass>(Obj, TEXT("Other"));
246 Объявляет — ULinkerPlaceholderExportObject* PlaceHolderExport = NewObject<ULinkerPlaceholderExportObject>(TestPackage, TEXT("PlaceHolderExport"));
247 Объявляет — ULinkerPlaceholderClass* PlaceHolderClass = NewObject<ULinkerPlaceholderClass>(TestPackage, TEXT("PlaceHolderClass"));
248 Вызывает PlaceHolderClass->Bind()
250 Объявляет — int ResolveCount = 0;
251 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TRACKING
252   Объявляет — auto CallbackId = UE::CoreUObject::AddObjectHandleReferenceResolvedCallback([&ResolveCount](const FObjectRef&, UPackage*, UObject*) { ++ResolveCount; });
256   Операция — ON_SCOPE_EXIT { UE::CoreUObject::RemoveObjectHandleReferenceResolvedCallback(CallbackId); }
263 Объявляет — FMockArchive MockArchive(PlaceHolderExport);
264 Объявляет — FBinaryArchiveFormatter Formatter(MockArchive);
265 Объявляет — FStructuredArchive Ar(Formatter);
266 Объявляет — FStructuredArchiveSlot Slot = Ar.Open();
267 Вызывает Property->SerializeItem(Slot, &Obj->ObjectPtr, nullptr)
268 Вызывает CHECK(ResolveCount == 0)
269 Вызывает CHECK(*reinterpret_cast<ULinkerPlaceholderExportObject**>(&Obj->ObjectPtr) == PlaceHolderExport)
274 Объявляет — FMockArchive MockArchive(PlaceHolderClass);
275 Объявляет — FBinaryArchiveFormatter Formatter(MockArchive);
276 Объявляет — FStructuredArchive Ar(Formatter);
277 Объявляет — FStructuredArchiveSlot Slot = Ar.Open();
278 Записывает в Obj->ObjectPtr значение Other
279 Вызывает Property->SerializeItem(Slot, &Obj->ObjectPtr, nullptr)
280 Вызывает CHECK(ResolveCount == 0)
281 Вызывает CHECK(*reinterpret_cast<ULinkerPlaceholderClass**>(&Obj->ObjectPtr) == PlaceHolderClass)
```

<a id="sym-1264815"></a>

## TestSerializeItem::__anonfe20390b0502

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 253 · function

```
TestSerializeItem::__anonfe20390b0502(const FObjectRef&, UPackage*, UObject*)
```

Лямбда AST · строки 253–255

```
252 Захват лямбды — [&ResolveCount]
254 Операция — ++ResolveCount
```

<a id="sym-1264816"></a>

## MockAssetRegistryInterface::MockAssetRegistryInterface

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 294 · function

```
MockAssetRegistryInterface::MockAssetRegistryInterface()
```

AST · строки 294–298

```
295 Инициализирует — : Old(IAssetRegistryInterface::Default)
297 Записывает в IAssetRegistryInterface::Default значение this
```

<a id="sym-1264817"></a>

## MockAssetRegistryInterface::~MockAssetRegistryInterface

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 300 · function

```
MockAssetRegistryInterface::~MockAssetRegistryInterface()
```

Выполняет присваивание IAssetRegistryInterface::Default из Old. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 300–303

```
302 Записывает в IAssetRegistryInterface::Default значение Old
```

<a id="sym-1264818"></a>

## MockAssetRegistryInterface::GetDependencies

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 305 · function

```
void MockAssetRegistryInterface::GetDependencies(FName InPackageName,TArray<FName> & OutDependencies,UE::AssetRegistry::EDependencyCategory Category=UE::AssetRegistry::EDependencyCategory::Package,const UE::AssetRegistry::FDependencyQuery & Flags=UE::AssetRegistry::FDependencyQuery ())
```

AST · строки 305–308

```
306 Пустое тело функции.
```

<a id="sym-1264819"></a>

## MockAssetRegistryInterface::TryGetAssetByObjectPath

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 310 · function

```
UE::AssetRegistry::EExists MockAssetRegistryInterface::TryGetAssetByObjectPath(const FSoftObjectPath & ObjectPath,FAssetData & OutAssetData) const
```

AST · строки 310–320

```
313 Объявляет — const FAssetData* Found = AssetData.Find(ObjectPath);
314 Если (Found)
316   Записывает в OutAssetData значение *Found
317   Возвращает UE::AssetRegistry::EExists::Exists
319 Возвращает UE::AssetRegistry::EExists::DoesNotExist
```

<a id="sym-1264820"></a>

## MockAssetRegistryInterface::TryGetAssetPackageData

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 322 · function

```
UE::AssetRegistry::EExists MockAssetRegistryInterface::TryGetAssetPackageData(FName PackageName,FAssetPackageData & OutPackageData,bool bFailIfLockHeld) const
```

AST · строки 322–325

```
324 Возвращает UE::AssetRegistry::EExists::Exists
```

<a id="sym-1264821"></a>

## MockAssetRegistryInterface::TryGetAssetPackageData

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 327 · function

```
UE::AssetRegistry::EExists MockAssetRegistryInterface::TryGetAssetPackageData(FName PackageName,FAssetPackageData & OutPackageData,FName & OutCorrectCasePackageName,bool bFailIfLockHeld) const
```

AST · строки 327–330

```
329 Возвращает UE::AssetRegistry::EExists::Exists
```

<a id="sym-1264822"></a>

## MockAssetRegistryInterface::EnumerateAssets

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 332 · function

```
bool MockAssetRegistryInterface::EnumerateAssets(const FARFilter & Filter,TFunctionRef<bool (const FAssetData &)> Callback,UE::AssetRegistry::EEnumerateAssetsFlags InEnumerateFlags=UE::AssetRegistry::EEnumerateAssetsFlags::None) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 332–336

```
335 Возвращает true
```

<a id="sym-1264823"></a>

## MockAssetRegistryInterface::RegisterOnAssetsAddedDelegate

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 338 · function

```
bool MockAssetRegistryInterface::RegisterOnAssetsAddedDelegate(const TFunction<void (TConstArrayView<FAssetData>)> & Function,FDelegateHandle & OutHandle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 338–341

```
340 Возвращает false
```

<a id="sym-1264824"></a>

## MockAssetRegistryInterface::UnregisterOnAssetsAddedDelegate

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 343 · function

```
bool MockAssetRegistryInterface::UnregisterOnAssetsAddedDelegate(const FDelegateHandle & Handle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 343–346

```
345 Возвращает false
```

<a id="sym-1264825"></a>

## MockAssetRegistryInterface::RegisterOnAssetsRemovedDelegate

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 348 · function

```
bool MockAssetRegistryInterface::RegisterOnAssetsRemovedDelegate(const TFunction<void (TConstArrayView<FAssetData>)> & Function,FDelegateHandle & OutHandle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 348–351

```
350 Возвращает false
```

<a id="sym-1264826"></a>

## MockAssetRegistryInterface::UnregisterOnAssetsRemovedDelegate

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 353 · function

```
bool MockAssetRegistryInterface::UnregisterOnAssetsRemovedDelegate(const FDelegateHandle & Handle)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 353–356

```
355 Возвращает false
```

<a id="sym-1264827"></a>

## Path

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 372 · prototype

```
FSoftObjectPath Path(Text)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264828"></a>

## TrySetPath

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 377 · prototype

```
AssetData.AssetClassPath. TrySetPath(UObjectPtrTestClass::StaticClass ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1264829"></a>

## Add

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 379 · prototype

```
MockAssetRegistry.AssetData. Add(Path,AssetData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264830"></a>

## __anonfe20390b0602

Source/Runtime/CoreUObject/Tests/ObjectPropertyTest.cpp, строка 477 · function

```
__anonfe20390b0602(const FObjectRef&, UPackage*, UObject*)
```

Лямбда AST · строки 477–479

```
476 Захват лямбды — [&ResolveCount]
478 Операция — ++ResolveCount
```

<a id="sym-1264831"></a>

## UE::CoreObject::Private::Tests::NullObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 167 · prototype

```
TObjectPtr<UObject> UE::CoreObject::Private::Tests::NullObjectPtr(nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264832"></a>

## UE::CoreObject::Private::Tests::DefaultSerializeObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 187 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::DefaultSerializeObjectPtr(MakeUnresolvedHandle (TestSoftObject))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264833"></a>

## UE::CoreObject::Private::Tests::DefaultSerializeObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 189 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::DefaultSerializeObjectPtr(TestSoftObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264834"></a>

## UE::CoreObject::Private::Tests::DefaultSoftObjPtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 234 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::DefaultSoftObjPtr(MakeUnresolvedHandle (TestSoftObject))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264835"></a>

## UE::CoreObject::Private::Tests::DefaultSoftObjPtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 236 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::DefaultSoftObjPtr(TestSoftObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264836"></a>

## UE::CoreObject::Private::Tests::DefaultSoftObjPath

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 245 · prototype

```
FSoftObjectPath UE::CoreObject::Private::Tests::DefaultSoftObjPath(DefaultSoftObjPtr)
```

Комментарий исходника

```
Initializing a soft object path from a TObjectPtr that's unresolved should stay unresolved.
```

<a id="sym-1264837"></a>

## UE::CoreObject::Private::Tests::ObjPtrFwd

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 260 · prototype

```
TObjectPtr<UForwardDeclaredObjDerived> UE::CoreObject::Private::Tests::ObjPtrFwd(MakeObjectPtrUnsafe<UForwardDeclaredObjDerived> (reinterpret_cast<UObject * > (PtrFwd)))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264838"></a>

## UE::CoreObject::Private::Tests::UE::CoreUObject::Private::MakePackedObjectRef

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 278 · prototype

```
UE::CoreObject::Private::Tests::UE::CoreUObject::Private::MakePackedObjectRef(TestPublicObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264839"></a>

## UE::CoreObject::Private::Tests::TestPublicWrappedObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 285 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::TestPublicWrappedObjectPtr(MakeUnresolvedHandle (TestPublicObject))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264840"></a>

## UE::CoreObject::Private::Tests::TestPublicWrappedObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 287 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::TestPublicWrappedObjectPtr(TestPublicObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264841"></a>

## UE::CoreObject::Private::Tests::LongPath

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 336 · prototype

```
UE::CoreUObject::Private::FObjectPathId UE::CoreObject::Private::Tests::LongPath(TestObject4)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264842"></a>

## UE::CoreObject::Private::Tests::Resolve

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 338 · prototype

```
LongPath. UE::CoreObject::Private::Tests::Resolve(ResolvedNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264843"></a>

## UE::CoreObject::Private::Tests::UntypedBaseUObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 363 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::UntypedBaseUObjectPtr(MakeUnresolvedHandle (TestAsBaseUObject))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264844"></a>

## UE::CoreObject::Private::Tests::UntypedDerivedUObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 364 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::UntypedDerivedUObjectPtr(MakeUnresolvedHandle (TestAsDerivedUObject))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264845"></a>

## UE::CoreObject::Private::Tests::UntypedBaseUObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 366 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::UntypedBaseUObjectPtr(TestAsBaseUObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264846"></a>

## UE::CoreObject::Private::Tests::UntypedDerivedUObjectPtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 367 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::UntypedDerivedUObjectPtr(TestAsDerivedUObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264847"></a>

## UE::CoreObject::Private::Tests::TestUObjectTypePtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 370 · prototype

```
TObjectPtr<UObject> UE::CoreObject::Private::Tests::TestUObjectTypePtr(UntypedBaseUObjectPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264848"></a>

## UE::CoreObject::Private::Tests::TestUObjectSubTypePtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 371 · prototype

```
TObjectPtr<UObjectPtrTestClass> UE::CoreObject::Private::Tests::TestUObjectSubTypePtr(UntypedDerivedUObjectPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264849"></a>

## UE::CoreObject::Private::Tests::ObjectPtrStressTest

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 400 · function

```
void UE::CoreObject::Private::Tests::ObjectPtrStressTest(int32 NumTestNodes,bool bIsContiguousTest,bool bIsEvalOnlyTest)
```

AST с фрагментами · строки 400–475

```
402 Объявляет — const FName TestPackageName("/Engine/Test/ObjectPtr/EvalStressTest/Transient");
403 Объявляет — UPackage* TestPackage = NewObject<UPackage>(nullptr, TestPackageName, RF_Transient);
404 Вызывает TestPackage->AddToRoot()
405 Операция — ON_SCOPE_EXIT { TestPackage->RemoveFromRoot()
408 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-1264850"></a>

## UE::CoreObject::Private::Tests::__anon68a2d77c0102

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 488 · function

```
UE::CoreObject::Private::Tests::__anon68a2d77c0102
```

Лямбда AST · строки 488–488

```
488 Захват лямбды — []
488 Вызывает ObjectPtrStressTest(1000, CONTIGUOUS, EVAL_ONLY)
```

<a id="sym-1264851"></a>

## UE::CoreObject::Private::Tests::__anon68a2d77c0202

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 489 · function

```
UE::CoreObject::Private::Tests::__anon68a2d77c0202
```

Лямбда AST · строки 489–489

```
489 Захват лямбды — []
489 Вызывает ObjectPtrStressTest(10000, CONTIGUOUS, EVAL_ONLY)
```

<a id="sym-1264852"></a>

## UE::CoreObject::Private::Tests::__anon68a2d77c0302

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 490 · function

```
UE::CoreObject::Private::Tests::__anon68a2d77c0302
```

Лямбда AST · строки 490–490

```
490 Захват лямбды — []
490 Вызывает ObjectPtrStressTest(100000, CONTIGUOUS, EVAL_ONLY)
```

<a id="sym-1264853"></a>

## UE::CoreObject::Private::Tests::__anon68a2d77c0402

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 493 · function

```
UE::CoreObject::Private::Tests::__anon68a2d77c0402
```

Лямбда AST · строки 493–493

```
493 Захват лямбды — []
493 Вызывает ObjectPtrStressTest(1000, NON_CONTIGUOUS, EVAL_ONLY)
```

<a id="sym-1264854"></a>

## UE::CoreObject::Private::Tests::__anon68a2d77c0502

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 494 · function

```
UE::CoreObject::Private::Tests::__anon68a2d77c0502
```

Лямбда AST · строки 494–494

```
494 Захват лямбды — []
494 Вызывает ObjectPtrStressTest(10000, NON_CONTIGUOUS, EVAL_ONLY)
```

<a id="sym-1264855"></a>

## UE::CoreObject::Private::Tests::__anon68a2d77c0602

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 495 · function

```
UE::CoreObject::Private::Tests::__anon68a2d77c0602
```

Лямбда AST · строки 495–495

```
495 Захват лямбды — []
495 Вызывает ObjectPtrStressTest(100000, NON_CONTIGUOUS, EVAL_ONLY)
```

<a id="sym-1264856"></a>

## UE::CoreObject::Private::Tests::__anon68a2d77c0702

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 501 · function

```
UE::CoreObject::Private::Tests::__anon68a2d77c0702
```

Лямбда AST · строки 501–501

```
501 Захват лямбды — []
501 Вызывает ObjectPtrStressTest(1000, CONTIGUOUS, EVAL_AND_RESOLVE)
```

<a id="sym-1264857"></a>

## UE::CoreObject::Private::Tests::__anon68a2d77c0802

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 502 · function

```
UE::CoreObject::Private::Tests::__anon68a2d77c0802
```

Лямбда AST · строки 502–502

```
502 Захват лямбды — []
502 Вызывает ObjectPtrStressTest(10000, CONTIGUOUS, EVAL_AND_RESOLVE)
```

<a id="sym-1264858"></a>

## UE::CoreObject::Private::Tests::__anon68a2d77c0902

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 503 · function

```
UE::CoreObject::Private::Tests::__anon68a2d77c0902
```

Лямбда AST · строки 503–503

```
503 Захват лямбды — []
503 Вызывает ObjectPtrStressTest(100000, CONTIGUOUS, EVAL_AND_RESOLVE)
```

<a id="sym-1264859"></a>

## UE::CoreObject::Private::Tests::__anon68a2d77c0a02

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 506 · function

```
UE::CoreObject::Private::Tests::__anon68a2d77c0a02
```

Лямбда AST · строки 506–506

```
506 Захват лямбды — []
506 Вызывает ObjectPtrStressTest(1000, NON_CONTIGUOUS, EVAL_AND_RESOLVE)
```

<a id="sym-1264860"></a>

## UE::CoreObject::Private::Tests::__anon68a2d77c0b02

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 507 · function

```
UE::CoreObject::Private::Tests::__anon68a2d77c0b02
```

Лямбда AST · строки 507–507

```
507 Захват лямбды — []
507 Вызывает ObjectPtrStressTest(10000, NON_CONTIGUOUS, EVAL_AND_RESOLVE)
```

<a id="sym-1264861"></a>

## UE::CoreObject::Private::Tests::__anon68a2d77c0c02

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 508 · function

```
UE::CoreObject::Private::Tests::__anon68a2d77c0c02
```

Лямбда AST · строки 508–508

```
508 Захват лямбды — []
508 Вызывает ObjectPtrStressTest(100000, NON_CONTIGUOUS, EVAL_AND_RESOLVE)
```

<a id="sym-1264862"></a>

## UE::CoreObject::Private::Tests::__anon68a2d77c0d02

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 521 · function

```
UE::CoreObject::Private::Tests::__anon68a2d77c0d02(const FObjectRef& SourceRef, UPackage* ObjectPackage, UObject* Object)
```

Лямбда AST · строки 521–523

```
520 Захват лямбды — [&ResolveCount]
522 Операция — ++ResolveCount
```

<a id="sym-1264863"></a>

## UE::CoreObject::Private::Tests::ObjPtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 546 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::ObjPtr(MakeUnresolvedHandle (TestObject1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264864"></a>

## UE::CoreObject::Private::Tests::ObjPtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 553 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::ObjPtr(MakeUnresolvedHandle (TestPackage1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264865"></a>

## UE::CoreObject::Private::Tests::UE::CoreUObject::Private::MakePackedObjectRef

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 574 · prototype

```
UE::CoreObject::Private::Tests::UE::CoreUObject::Private::MakePackedObjectRef(TestPackage)
```

Комментарий исходника

```
register package with the object handle registry
```

<a id="sym-1264866"></a>

## UE::CoreObject::Private::Tests::ObjPtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 583 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::ObjPtr(MakeUnresolvedHandle (Obj1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264867"></a>

## UE::CoreObject::Private::Tests::InnerPtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 584 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::InnerPtr(MakeUnresolvedHandle (Inner1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264868"></a>

## UE::CoreObject::Private::Tests::ObjPtr2

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 603 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::ObjPtr2(MakeUnresolvedHandle (Obj1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264869"></a>

## UE::CoreObject::Private::Tests::InnerPtr2

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 604 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::InnerPtr2(MakeUnresolvedHandle (Inner1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264870"></a>

## UE::CoreObject::Private::Tests::ObjPtr1

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 629 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::ObjPtr1(MakeUnresolvedHandle (Obj1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264871"></a>

## UE::CoreObject::Private::Tests::InnerPtr1

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 630 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::InnerPtr1(MakeUnresolvedHandle (Inner1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264872"></a>

## UE::CoreObject::Private::Tests::ObjPtr2

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 632 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::ObjPtr2(MakeUnresolvedHandle (Obj2))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264873"></a>

## UE::CoreObject::Private::Tests::InnerPtr2

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 633 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::InnerPtr2(MakeUnresolvedHandle (Inner2))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264874"></a>

## UE::CoreObject::Private::Tests::AfterRenameObjPtr1

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 653 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::AfterRenameObjPtr1(MakeUnresolvedHandle (Obj1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264875"></a>

## UE::CoreObject::Private::Tests::AfterRenameInnerPtr1

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 654 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::AfterRenameInnerPtr1(MakeUnresolvedHandle (Inner1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264876"></a>

## UE::CoreObject::Private::Tests::ObjPtr1

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 693 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::ObjPtr1(MakeUnresolvedHandle (RawPtrA))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264877"></a>

## UE::CoreObject::Private::Tests::InnerPtr1

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 694 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::InnerPtr1(MakeUnresolvedHandle (RawPtrB))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264878"></a>

## UE::CoreObject::Private::Tests::Swap

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 701 · prototype

```
UE::CoreObject::Private::Tests::Swap(PtrA,PtrB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264879"></a>

## UE::CoreObject::Private::Tests::Swap

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 708 · prototype

```
UE::CoreObject::Private::Tests::Swap(PtrA,RawPtrA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264880"></a>

## UE::CoreObject::Private::Tests::Swap

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 713 · prototype

```
UE::CoreObject::Private::Tests::Swap(PtrB,PtrA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264881"></a>

## UE::CoreObject::Private::Tests::ObjPtr1

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 730 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::ObjPtr1(MakeUnresolvedHandle (RawPtrA))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264882"></a>

## UE::CoreObject::Private::Tests::InnerPtr1

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 731 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::InnerPtr1(MakeUnresolvedHandle (RawPtrB))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264883"></a>

## UE::CoreObject::Private::Tests::Add

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 738 · prototype

```
ArrayPtr. UE::CoreObject::Private::Tests::Add(PtrA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264884"></a>

## UE::CoreObject::Private::Tests::Add

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 741 · prototype

```
ArrayRaw. UE::CoreObject::Private::Tests::Add(RawPtrB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264885"></a>

## UE::CoreObject::Private::Tests::Swap

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 743 · prototype

```
UE::CoreObject::Private::Tests::Swap(ArrayRaw,ArrayPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264886"></a>

## UE::CoreObject::Private::Tests::FObjPtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 760 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::FObjPtr(MakeUnresolvedHandle (Obj1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264887"></a>

## UE::CoreObject::Private::Tests::FInnerPtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 761 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::FInnerPtr(MakeUnresolvedHandle (Inner1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264888"></a>

## UE::CoreObject::Private::Tests::__anon68a2d77c0e02

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 799 · function

```
UE::CoreObject::Private::Tests::__anon68a2d77c0e02(const FObjectRef& SourceRef, UPackage* ObjectPackage, UObject* Object)
```

Лямбда AST · строки 799–801

```
798 Захват лямбды — [&ResolveCount]
800 Операция — ++ResolveCount
```

<a id="sym-1264889"></a>

## UE::CoreObject::Private::Tests::UE::CoreUObject::Private::MakePackedObjectRef

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 814 · prototype

```
UE::CoreObject::Private::Tests::UE::CoreUObject::Private::MakePackedObjectRef(TestPackageA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264890"></a>

## UE::CoreObject::Private::Tests::Add

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 835 · prototype

```
TestMap. UE::CoreObject::Private::Tests::Add(NewObject<UObjectPtrNotLazyTestClass> (TestPackageA),i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264891"></a>

## UE::CoreObject::Private::Tests::Add

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 840 · prototype

```
TestMap. UE::CoreObject::Private::Tests::Add(NotLazy,NotLazyValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264892"></a>

## UE::CoreObject::Private::Tests::GetTypeHash

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 841 · prototype

```
CHECK (==GetTypeHash (NotLazy.Get ())) UE::CoreObject::Private::Tests::GetTypeHash(NotLazy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264893"></a>

## UE::CoreObject::Private::Tests::FPackagePtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 845 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::FPackagePtr(MakeUnresolvedHandle (TestPackageA))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264894"></a>

## UE::CoreObject::Private::Tests::FObjPtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 846 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::FObjPtr(MakeUnresolvedHandle (Obj1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264895"></a>

## UE::CoreObject::Private::Tests::FInnerPtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 847 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::FInnerPtr(MakeUnresolvedHandle (Inner1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264896"></a>

## UE::CoreObject::Private::Tests::__anon68a2d77c0f02

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 876 · function

```
UE::CoreObject::Private::Tests::__anon68a2d77c0f02()
```

Лямбда AST · строки 876–903

```
875 Захват лямбды — [&]
877 Объявляет — TMap<TObjectPtr<UObject>, bool> Map;
878 Вызывает Map.Add(Obj1, false)
879 Вызывает Map.Add(Inner1, true)
881 Вызывает CHECK(ResolveCount == 0)
882 Объявляет — bool* Found = Map.Find(BeforeRename);
883 Вызывает CHECK(ResolveCount == 0)
884 Вызывает CHECK(Found != nullptr)
885 Вызывает CHECK(!*Found)
887 Записывает в Found значение Map.Find(BeforeRenameInner)
888 Вызывает CHECK(ResolveCount == 0)
889 Вызывает CHECK(Found != nullptr)
890 Вызывает CHECK(*Found)
892 Вызывает CHECK(ResolveCount == 0)
893 Записывает в Found значение Map.Find(Obj1)
894 Вызывает CHECK(ResolveCount == 0)
895 Вызывает CHECK(Found != nullptr)
896 Вызывает CHECK(!*Found)
898 Вызывает CHECK(ResolveCount == 0)
899 Записывает в Found значение Map.Find(Inner1)
900 Вызывает CHECK(ResolveCount == 0)
901 Вызывает CHECK(Found != nullptr)
902 Вызывает CHECK(*Found)
```

<a id="sym-1264897"></a>

## UE::CoreObject::Private::Tests::__anon68a2d77c1002

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 906 · function

```
UE::CoreObject::Private::Tests::__anon68a2d77c1002()
```

Лямбда AST · строки 906–933

```
905 Захват лямбды — [&]
907 Объявляет — TMap<TObjectPtr<UObject>, bool> Map;
908 Вызывает Map.Add(BeforeRename, false)
909 Вызывает Map.Add(BeforeRenameInner, true)
911 Вызывает CHECK(ResolveCount == 0)
912 Объявляет — bool* Found = Map.Find(BeforeRename);
913 Вызывает CHECK(ResolveCount == 0)
914 Вызывает CHECK(Found != nullptr)
915 Вызывает CHECK(!*Found)
917 Записывает в Found значение Map.Find(BeforeRenameInner)
918 Вызывает CHECK(ResolveCount == 0)
919 Вызывает CHECK(Found != nullptr)
920 Вызывает CHECK(*Found)
922 Вызывает CHECK(ResolveCount == 0)
923 Записывает в Found значение Map.Find(Obj1)
924 Вызывает CHECK(ResolveCount == 0)
925 Вызывает CHECK(Found != nullptr)
926 Вызывает CHECK(!*Found)
928 Вызывает CHECK(ResolveCount == 0)
929 Записывает в Found значение Map.Find(Inner1)
930 Вызывает CHECK(ResolveCount == 0)
931 Вызывает CHECK(Found != nullptr)
932 Вызывает CHECK(*Found)
```

<a id="sym-1264898"></a>

## UE::CoreObject::Private::Tests::TestMapFunc

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 935 · prototype

```
UE::CoreObject::Private::Tests::TestMapFunc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1264899"></a>

## UE::CoreObject::Private::Tests::TestUnResolvedMapFunc

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 936 · prototype

```
UE::CoreObject::Private::Tests::TestUnResolvedMapFunc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1264900"></a>

## UE::CoreObject::Private::Tests::TestMapFunc

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 943 · prototype

```
UE::CoreObject::Private::Tests::TestMapFunc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1264901"></a>

## UE::CoreObject::Private::Tests::TestUnResolvedMapFunc

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 944 · prototype

```
UE::CoreObject::Private::Tests::TestUnResolvedMapFunc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1264902"></a>

## UE::CoreObject::Private::Tests::TestArrayConversion

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 954 · function

```
void UE::CoreObject::Private::Tests::TestArrayConversion()
```

AST с фрагментами · строки 954–1137

```
956 Объявляет — const FName TestPackageName("/Engine/TestPackage");
957 Объявляет — UPackage* TestPackage = NewObject<UPackage>(nullptr, TestPackageName, RF_Transient);
958 Вызывает TestPackage->AddToRoot()
959 Объявляет — UObject* Obj1 = NewObject<UObjectPtrTestClass>(TestPackage, TEXT("Obj1"));
961 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TRACKING
962   Объявляет — int ResolveCount = 0;
963   Объявляет — uint32 ObjCount = 0;
964   Объявляет — auto ResolveDelegate = [&](const TArrayView<const UObject* const>& Objects) { ++ResolveCount; ObjCount = Objects.Num(); for(const UObject* ReadObj : Objects) { CHECK(ReadObj == Obj1); } };
973   Объявляет — auto Handle = UE::CoreUObject::AddObjectHandleReadCallback(ResolveDelegate);
974   Операция — ON_SCOPE_EXIT { UE::CoreUObject::RemoveObjectHandleReadCallback(Handle); }
979 Объявляет — TArray<TObjectPtr<TObj>> PtrArray;
980 Объявляет — uint32 NumObjs = 5;
981 Цикл — for (uint32 i = 0; i < NumObjs; ++i)
983   Вызывает PtrArray.Add(Obj1)
987 Объявляет — TArray<TObj*> RawArray;
988 Записывает в RawArray значение PtrArray
990 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TRACKING
991   Вызывает CHECK(ResolveCount == 1)
992   Вызывает CHECK(ObjCount == NumObjs)
993   Записывает в ResolveCount значение 0
994   Записывает в ObjCount значение 0
996 Вызывает CHECK(RawArray.Num() == NumObjs)
997 Цикл — for (uint32 i = 0; i < NumObjs; ++i)
999   Вызывает CHECK(RawArray[i] == Obj1)
1003 Объявляет — TArray<TObjectPtr<TObj>> EmptyArray;
1004 Объявляет — TArray<TObj*> RawArray;
1005 Записывает в RawArray значение EmptyArray
1007 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TRACKING
1008   Вызывает CHECK(ResolveCount == 1)
1009   Вызывает CHECK(ObjCount == 0)
1010   Записывает в ResolveCount значение 0
1011   Записывает в ObjCount значение 0
1013 Вызывает CHECK(RawArray.Num() == 0)
1016 Объявляет — const TArray<TObjectPtr<TObj>>& ConstPtrArray = PtrArray;
1017 Объявляет — TArray<TObj*> RawArray;
1018 Записывает в RawArray значение ConstPtrArray
1020 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TRACKING
1021   Вызывает CHECK(ResolveCount == 1)
1022   Вызывает CHECK(ObjCount == NumObjs)
1023   Записывает в ResolveCount значение 0
1024   Записывает в ObjCount значение 0
1026 Вызывает CHECK(RawArray.Num() == NumObjs)
1027 Цикл — for (uint32 i = 0; i < NumObjs; ++i)
1029   Вызывает CHECK(RawArray[i] == Obj1)
1033 Объявляет — TArray<TObjectPtr<TObj>> EmptyArray;
1034 Объявляет — const TArray<TObjectPtr<TObj>>& ConstPtrArray = EmptyArray;
1035 Объявляет — TArray<TObj*> RawArray;
1036 Записывает в RawArray значение ConstPtrArray
1038 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TRACKING
1039   Вызывает CHECK(ResolveCount == 1)
1040   Вызывает CHECK(ObjCount == 0)
1041   Записывает в ResolveCount значение 0
1042   Записывает в ObjCount значение 0
1044 Вызывает CHECK(RawArray.Num() == 0)
1047 Объявляет — const TArray<TObjectPtr<TObj>>& ConstPtrArray = PtrArray;
1048 Объявляет — const TArray<TObj*>& RawArray = ConstPtrArray;
1050 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TRACKING
1051   Вызывает CHECK(ResolveCount == 1)
1052   Вызывает CHECK(ObjCount == NumObjs)
1053   Записывает в ResolveCount значение 0
1054   Записывает в ObjCount значение 0
1056 Вызывает CHECK(RawArray.Num() == NumObjs)
1057 Цикл — for (uint32 i = 0; i < NumObjs; ++i)
1059   Вызывает CHECK(RawArray[i] == Obj1)
1063 Объявляет — TArray<TObjectPtr<TObj>> EmptyArray;
1064 Объявляет — const TArray<TObjectPtr<TObj>>& ConstPtrArray = EmptyArray;
1065 Объявляет — const TArray<TObj*>& RawArray = ConstPtrArray;
1067 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TRACKING
1068   Вызывает CHECK(ResolveCount == 1)
1069   Вызывает CHECK(ObjCount == 0)
1070   Записывает в ResolveCount значение 0
1071   Записывает в ObjCount значение 0
1073 Вызывает CHECK(RawArray.Num() == 0)
1076 Ветка препроцессора — #if !UE_DEPRECATE_MUTABLE_TOBJECTPTR
1079   Объявляет — TArrayView<TObj*> RawArray = PtrArray;
1080   Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TRACKING
1081     Вызывает CHECK(ResolveCount == 1)
1082     Вызывает CHECK(ObjCount == NumObjs)
1083     Записывает в ResolveCount значение 0
1084     Записывает в ObjCount значение 0
1086   Вызывает CHECK(RawArray.Num() == NumObjs)
1087   Цикл — for (uint32 i = 0; i < NumObjs; ++i)
1089     Вызывает CHECK(RawArray[i] == Obj1)
1094 Ветка препроцессора — #if !UE_DEPRECATE_MUTABLE_TOBJECTPTR
1096   Объявляет — TArray<TObjectPtr<TObj>> EmptyArray;
1097   Объявляет — TArrayView<TObj*> RawArray = EmptyArray;
1098   Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TRACKING
1099     Вызывает CHECK(ResolveCount == 1)
1100     Вызывает CHECK(ObjCount == 0)
1101     Записывает в ResolveCount значение 0
1102     Записывает в ObjCount значение 0
1104   Вызывает CHECK(RawArray.Num() == 0)
1109 Объявляет — const TArray<TObjectPtr<TObj>>& ConstPtrArray = PtrArray;
1110 Объявляет — const TArrayView<TObj* const> RawArray = ConstPtrArray;
1112 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TRACKING
1113   Вызывает CHECK(ResolveCount == 1)
1114   Вызывает CHECK(ObjCount == NumObjs)
1115   Записывает в ResolveCount значение 0
1116   Записывает в ObjCount значение 0
1118 Вызывает CHECK(RawArray.Num() == NumObjs)
1119 Цикл — for (uint32 i = 0; i < NumObjs; ++i)
1121   Вызывает CHECK(RawArray[i] == Obj1)
1125 Объявляет — TArray<TObjectPtr<TObj>> EmptyArray;
1126 Объявляет — const TArray<TObjectPtr<TObj>>& ConstPtrArray = EmptyArray;
1127 Объявляет — const TArrayView<TObj* const> RawArray = ConstPtrArray;
1129 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TRACKING
1130   Вызывает CHECK(ResolveCount == 1)
1131   Вызывает CHECK(ObjCount == 0)
1132   Записывает в ResolveCount значение 0
1133   Записывает в ObjCount значение 0
1135 Вызывает CHECK(RawArray.Num() == 0)
```

<a id="sym-1264903"></a>

## UE::CoreObject::Private::Tests::TestArrayConversion::__anon68a2d77c1102

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 965 · function

```
UE::CoreObject::Private::Tests::TestArrayConversion::__anon68a2d77c1102(const TArrayView<const UObject* const>& Objects)
```

Лямбда AST · строки 965–972

```
964 Захват лямбды — [&]
966 Операция — ++ResolveCount
967 Записывает в ObjCount значение Objects.Num()
968 Перебор — for(const UObject* ReadObj : Objects)
970   Вызывает CHECK(ReadObj == Obj1)
```

<a id="sym-1264904"></a>

## UE::CoreObject::Private::Tests::__anon68a2d77c1202

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 1157 · function

```
UE::CoreObject::Private::Tests::__anon68a2d77c1202(const TArrayView<const UObject* const>& Objects)
```

Лямбда AST · строки 1157–1166

```
1156 Захват лямбды — [&]
1158 Операция — ++ResolveCount
1159 Записывает в ObjCount значение Objects.Num()
1161 Если (ObjCount == 2)
1163   Вызывает CHECK(Objects[0] == Obj1)
1164   Вызывает CHECK(Objects[1] == Obj2)
```

<a id="sym-1264905"></a>

## UE::CoreObject::Private::Tests::Add

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 1175 · prototype

```
Array. UE::CoreObject::Private::Tests::Add(Obj1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264906"></a>

## UE::CoreObject::Private::Tests::Add

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 1176 · prototype

```
Array. UE::CoreObject::Private::Tests::Add(Obj2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264907"></a>

## UE::CoreObject::Private::Tests::RawSet

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 1178 · prototype

```
TSet<UObject * > UE::CoreObject::Private::Tests::RawSet(Array)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264908"></a>

## UE::CoreObject::Private::Tests::RawSet

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 1190 · prototype

```
TSet<UObject * > UE::CoreObject::Private::Tests::RawSet(Array)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264909"></a>

## UE::CoreObject::Private::Tests::__anon68a2d77c1302

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 1211 · function

```
UE::CoreObject::Private::Tests::__anon68a2d77c1302(const TArrayView<const UObject* const>& Objects)
```

Лямбда AST · строки 1211–1217

```
1210 Захват лямбды — [&]
1212 Операция — ++ResolveCount
1213 Вызывает CHECK(Objects.Num() == 3)
1214 Вызывает CHECK(Objects[0] == nullptr)
1215 Вызывает CHECK(Objects[1] == nullptr)
1216 Вызывает CHECK(Objects[2] == nullptr)
```

<a id="sym-1264910"></a>

## UE::CoreObject::Private::Tests::Ptr1

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 1263 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::Ptr1(MakeUnresolvedHandle (TestPackage))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264911"></a>

## UE::CoreObject::Private::Tests::Ptr2

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 1264 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::Ptr2(MakeUnresolvedHandle (Obj1))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264912"></a>

## UE::CoreObject::Private::Tests::Ptr3

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 1265 · prototype

```
FObjectPtr UE::CoreObject::Private::Tests::Ptr3(MakeUnresolvedHandle (Obj2))
```

Реализация для этой записи пока не установлена.

<a id="sym-1264913"></a>

## UE::CoreObject::Private::Tests::__anon68a2d77c1402

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 1273 · function

```
UE::CoreObject::Private::Tests::__anon68a2d77c1402(const FObjectRef& SourceRef, UPackage* ObjectPackage, UObject* Object)
```

Лямбда AST · строки 1273–1275

```
1272 Захват лямбды — [&ResolveCount]
1274 Операция — ++ResolveCount
```

<a id="sym-1264914"></a>

## ObjPtr

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 1388 · prototype

```
TObjectPtr<UDerrivedClass> ObjPtr(Obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264915"></a>

## ObjectPtrDecay

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 1406 · prototype

```
CHECK (==RawPtr1) ObjectPtrDecay(ObjectPtrWrap (RawPtr1))
```

[Одноимённые определения макроса](macros.md#macro-1619)

<a id="sym-1264916"></a>

## ObjectPtrWrap

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 1407 · prototype

```
CHECK (==ObjPtr) ObjectPtrWrap(ObjectPtrDecay (ObjPtr))
```

[Одноимённые определения макроса](macros.md#macro-1620)

<a id="sym-1264917"></a>

## ObjectPtrDecay

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 1415 · prototype

```
CHECK (==RawPtr1) ObjectPtrDecay(Ptr)
```

[Одноимённые определения макроса](macros.md#macro-1619)

<a id="sym-1264918"></a>

## ObjectPtrDecay

Source/Runtime/CoreUObject/Tests/ObjectPtrTest.cpp, строка 1424 · prototype

```
CHECK (==RawArray) ObjectPtrDecay(ObjArray)
```

[Одноимённые определения макроса](macros.md#macro-1619)

<a id="sym-1264919"></a>

## FTestBaseClass::~FTestBaseClass

Source/Runtime/CoreUObject/Tests/ObjectPtrTestClass.h, строка 116 · prototype

```
FTestBaseClass::~FTestBaseClass()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1264920"></a>

## FTestBaseClass::VirtFunc

Source/Runtime/CoreUObject/Tests/ObjectPtrTestClass.h, строка 117 · function

```
void FTestBaseClass::VirtFunc()
```

Границы Ctags · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-1264921"></a>

## UMiddleClass::VirtFunc

Source/Runtime/CoreUObject/Tests/ObjectPtrTestClass.h, строка 126 · function

```
void UMiddleClass::VirtFunc()
```

Границы Ctags · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1264922"></a>

## FAnotherBaseClass::~FAnotherBaseClass

Source/Runtime/CoreUObject/Tests/ObjectPtrTestClass.h, строка 133 · prototype

```
FAnotherBaseClass::~FAnotherBaseClass()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1264923"></a>

## FAnotherBaseClass::AnotherVirtFunc

Source/Runtime/CoreUObject/Tests/ObjectPtrTestClass.h, строка 134 · function

```
void FAnotherBaseClass::AnotherVirtFunc()
```

Границы Ctags · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-1264924"></a>

## UDerrivedClass::AnotherVirtFunc

Source/Runtime/CoreUObject/Tests/ObjectPtrTestClass.h, строка 143 · function

```
void UDerrivedClass::AnotherVirtFunc()
```

Границы Ctags · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-1264925"></a>

## __anon20c6f7510102

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 35 · function

```
__anon20c6f7510102(const TArrayView<const UObject* const>& Objects)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [&]
36 Операция — ++CallbackCount1
```

<a id="sym-1264926"></a>

## __anon20c6f7510202

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 39 · function

```
__anon20c6f7510202(const TArrayView<const UObject* const>& Objects)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — [&]
40 Операция — ++CallbackCount2
```

<a id="sym-1264927"></a>

## __anon20c6f7510302

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 44 · function

```
__anon20c6f7510302(const FObjectRef& SourceRef, UPackage* ObjectPackage, UClass* Class)
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [&]
45 Операция — ++CallbackCount3
```

<a id="sym-1264928"></a>

## __anon20c6f7510402

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 48 · function

```
__anon20c6f7510402(const FObjectRef& SourceRef, UPackage* ObjectPackage, UClass* Class)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [&]
49 Операция — ++CallbackCount4
```

<a id="sym-1264929"></a>

## __anon20c6f7510502

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 53 · function

```
__anon20c6f7510502(const FObjectRef& SourceRef, UPackage* ObjectPackage, UObject* Object)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [&]
54 Операция — ++CallbackCount5
```

<a id="sym-1264930"></a>

## __anon20c6f7510602

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 57 · function

```
__anon20c6f7510602(const FObjectRef& SourceRef, UPackage* ObjectPackage, UObject* Object)
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — [&]
58 Операция — ++CallbackCount6
```

<a id="sym-1264931"></a>

## __anon20c6f7510702

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 62 · function

```
__anon20c6f7510702(const FObjectRef& SourceRef, UPackage* ObjectPackage, UObject* Object)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [&]
63 Операция — ++CallbackCount7
```

<a id="sym-1264932"></a>

## __anon20c6f7510802

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 66 · function

```
__anon20c6f7510802(const FObjectRef& SourceRef, UPackage* ObjectPackage, UObject* Object)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — [&]
67 Операция — ++CallbackCount8
```

<a id="sym-1264933"></a>

## __anon20c6f7510902

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 82 · function

```
__anon20c6f7510902(int32 a, int32 b, int32 c, int32 d, int32 e, int32 f, int32 g, int32 h)
```

Лямбда AST · строки 82–91

```
81 Захват лямбды — [&]
83 Вызывает CHECK(CallbackCount1 == a)
84 Вызывает CHECK(CallbackCount2 == b)
85 Вызывает CHECK(CallbackCount3 == c)
86 Вызывает CHECK(CallbackCount4 == d)
87 Вызывает CHECK(CallbackCount5 == e)
88 Вызывает CHECK(CallbackCount6 == f)
89 Вызывает CHECK(CallbackCount7 == g)
90 Вызывает CHECK(CallbackCount8 == h)
```

<a id="sym-1264934"></a>

## UE::CoreUObject::Private::OnHandleRead

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 93 · prototype

```
UE::CoreUObject::Private::OnHandleRead(nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 347](symbols-1254.md#sym-1253770) · [строка 380](symbols-1254.md#sym-1253771) · [строка 417](symbols-1254.md#sym-1253772) · [строка 607](symbols-1257.md#sym-1256748)

<a id="sym-1264935"></a>

## RemoveObjectHandleReadCallback

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 97 · prototype

```
RemoveObjectHandleReadCallback(ReadCallbackHandle1)
```

Комментарий исходника

```
remove the first added read callback to verify they can be remove in any order
```

<a id="sym-1264936"></a>

## UE::CoreUObject::Private::OnHandleRead

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 99 · prototype

```
UE::CoreUObject::Private::OnHandleRead(nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 347](symbols-1254.md#sym-1253770) · [строка 380](symbols-1254.md#sym-1253771) · [строка 417](symbols-1254.md#sym-1253772) · [строка 607](symbols-1257.md#sym-1256748)

<a id="sym-1264937"></a>

## UE::CoreUObject::Private::OnHandleRead

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 104 · prototype

```
UE::CoreUObject::Private::OnHandleRead(nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 347](symbols-1254.md#sym-1253770) · [строка 380](symbols-1254.md#sym-1253771) · [строка 417](symbols-1254.md#sym-1253772) · [строка 607](symbols-1257.md#sym-1256748)

<a id="sym-1264938"></a>

## RemoveObjectHandleReadCallback

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 108 · prototype

```
RemoveObjectHandleReadCallback(ReadCallbackHandle1)
```

Комментарий исходника

```
remove it again
```

<a id="sym-1264939"></a>

## UE::CoreUObject::Private::OnHandleRead

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 109 · prototype

```
UE::CoreUObject::Private::OnHandleRead(nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 347](symbols-1254.md#sym-1253770) · [строка 380](symbols-1254.md#sym-1253771) · [строка 417](symbols-1254.md#sym-1253772) · [строка 607](symbols-1257.md#sym-1256748)

<a id="sym-1264940"></a>

## RemoveObjectHandleReadCallback

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 113 · prototype

```
RemoveObjectHandleReadCallback(ReadCallbackHandle2)
```

Комментарий исходника

```
remove last callback
```

<a id="sym-1264941"></a>

## UE::CoreUObject::Private::OnHandleRead

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 114 · prototype

```
UE::CoreUObject::Private::OnHandleRead(nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 347](symbols-1254.md#sym-1253770) · [строка 380](symbols-1254.md#sym-1253771) · [строка 417](symbols-1254.md#sym-1253772) · [строка 607](symbols-1257.md#sym-1256748)

<a id="sym-1264942"></a>

## UE::CoreUObject::Private::OnClassReferenceResolved

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 118 · prototype

```
UE::CoreUObject::Private::OnClassReferenceResolved(FObjectRef (),nullptr,nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 165](symbols-1245.md#sym-1244877)

<a id="sym-1264943"></a>

## RemoveObjectHandleClassResolvedCallback

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 122 · prototype

```
RemoveObjectHandleClassResolvedCallback(ClassResolvedHandle1)
```

Комментарий исходника

```
remove the first added read callback to verify they can be remove in any order
```

<a id="sym-1264944"></a>

## UE::CoreUObject::Private::OnClassReferenceResolved

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 124 · prototype

```
UE::CoreUObject::Private::OnClassReferenceResolved(FObjectRef (),nullptr,nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 165](symbols-1245.md#sym-1244877)

<a id="sym-1264945"></a>

## UE::CoreUObject::Private::OnClassReferenceResolved

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 129 · prototype

```
UE::CoreUObject::Private::OnClassReferenceResolved(FObjectRef (),nullptr,nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 165](symbols-1245.md#sym-1244877)

<a id="sym-1264946"></a>

## RemoveObjectHandleClassResolvedCallback

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 133 · prototype

```
RemoveObjectHandleClassResolvedCallback(ClassResolvedHandle1)
```

Комментарий исходника

```
remove it again
```

<a id="sym-1264947"></a>

## UE::CoreUObject::Private::OnClassReferenceResolved

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 134 · prototype

```
UE::CoreUObject::Private::OnClassReferenceResolved(FObjectRef (),nullptr,nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 165](symbols-1245.md#sym-1244877)

<a id="sym-1264948"></a>

## RemoveObjectHandleClassResolvedCallback

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 138 · prototype

```
RemoveObjectHandleClassResolvedCallback(ClassResolvedHandle2)
```

Комментарий исходника

```
remove last callback
```

<a id="sym-1264949"></a>

## UE::CoreUObject::Private::OnClassReferenceResolved

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 139 · prototype

```
UE::CoreUObject::Private::OnClassReferenceResolved(FObjectRef (),nullptr,nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 165](symbols-1245.md#sym-1244877)

<a id="sym-1264950"></a>

## UE::CoreUObject::Private::OnReferenceResolved

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 144 · prototype

```
UE::CoreUObject::Private::OnReferenceResolved(FObjectRef (),nullptr,nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 196](symbols-1245.md#sym-1244883)

<a id="sym-1264951"></a>

## RemoveObjectHandleReferenceResolvedCallback

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 148 · prototype

```
RemoveObjectHandleReferenceResolvedCallback(ReferenceResolvedHandle1)
```

Комментарий исходника

```
remove the first added read callback to verify they can be remove in any order
```

<a id="sym-1264952"></a>

## UE::CoreUObject::Private::OnReferenceResolved

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 150 · prototype

```
UE::CoreUObject::Private::OnReferenceResolved(FObjectRef (),nullptr,nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 196](symbols-1245.md#sym-1244883)

<a id="sym-1264953"></a>

## UE::CoreUObject::Private::OnReferenceResolved

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 155 · prototype

```
UE::CoreUObject::Private::OnReferenceResolved(FObjectRef (),nullptr,nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 196](symbols-1245.md#sym-1244883)

<a id="sym-1264954"></a>

## RemoveObjectHandleReferenceResolvedCallback

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 159 · prototype

```
RemoveObjectHandleReferenceResolvedCallback(ReferenceResolvedHandle1)
```

Комментарий исходника

```
remove it again
```

<a id="sym-1264955"></a>

## UE::CoreUObject::Private::OnReferenceResolved

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 160 · prototype

```
UE::CoreUObject::Private::OnReferenceResolved(FObjectRef (),nullptr,nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 196](symbols-1245.md#sym-1244883)

<a id="sym-1264956"></a>

## RemoveObjectHandleReferenceResolvedCallback

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 164 · prototype

```
RemoveObjectHandleReferenceResolvedCallback(ReferenceResolvedHandle2)
```

Комментарий исходника

```
remove last callback
```

<a id="sym-1264957"></a>

## UE::CoreUObject::Private::OnReferenceResolved

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 165 · prototype

```
UE::CoreUObject::Private::OnReferenceResolved(FObjectRef (),nullptr,nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 196](symbols-1245.md#sym-1244883)

<a id="sym-1264958"></a>

## UE::CoreUObject::Private::OnReferenceLoaded

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 169 · prototype

```
UE::CoreUObject::Private::OnReferenceLoaded(FObjectRef (),nullptr,nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 279](symbols-1245.md#sym-1244883)

<a id="sym-1264959"></a>

## RemoveObjectHandleReferenceLoadedCallback

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 173 · prototype

```
RemoveObjectHandleReferenceLoadedCallback(ReferenceLoadedHandle1)
```

Комментарий исходника

```
remove the first added read callback to verify they can be remove in any order
```

<a id="sym-1264960"></a>

## UE::CoreUObject::Private::OnReferenceLoaded

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 175 · prototype

```
UE::CoreUObject::Private::OnReferenceLoaded(FObjectRef (),nullptr,nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 279](symbols-1245.md#sym-1244883)

<a id="sym-1264961"></a>

## UE::CoreUObject::Private::OnReferenceLoaded

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 180 · prototype

```
UE::CoreUObject::Private::OnReferenceLoaded(FObjectRef (),nullptr,nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 279](symbols-1245.md#sym-1244883)

<a id="sym-1264962"></a>

## RemoveObjectHandleReferenceLoadedCallback

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 184 · prototype

```
RemoveObjectHandleReferenceLoadedCallback(ReferenceLoadedHandle1)
```

Комментарий исходника

```
remove it again
```

<a id="sym-1264963"></a>

## UE::CoreUObject::Private::OnReferenceLoaded

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 185 · prototype

```
UE::CoreUObject::Private::OnReferenceLoaded(FObjectRef (),nullptr,nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 279](symbols-1245.md#sym-1244883)

<a id="sym-1264964"></a>

## RemoveObjectHandleReferenceLoadedCallback

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 189 · prototype

```
RemoveObjectHandleReferenceLoadedCallback(ReferenceLoadedHandle2)
```

Комментарий исходника

```
remove last callback
```

<a id="sym-1264965"></a>

## UE::CoreUObject::Private::OnReferenceLoaded

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 190 · prototype

```
UE::CoreUObject::Private::OnReferenceLoaded(FObjectRef (),nullptr,nullptr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 279](symbols-1245.md#sym-1244883)

<a id="sym-1264966"></a>

## __anon20c6f7510a02

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 210 · function

```
__anon20c6f7510a02(const TArrayView<const UObject* const>& ReadObject)
```

Лямбда AST · строки 210–213

```
209 Захват лямбды — [&]
211 Операция — ++ReadCount
212 Вызывает CHECK(Obj1 == ReadObject[0])
```

<a id="sym-1264967"></a>

## CHECK_FALSE

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 228 · prototype

```
CHECK_FALSE(bIsNull)
```

[Одноимённые определения макроса](macros.md#macro-177)

<a id="sym-1264968"></a>

## RemoveObjectHandleReadCallback

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 240 · prototype

```
RemoveObjectHandleReadCallback(ReadCallbackHandle1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264969"></a>

## ObjectRef

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 242 · prototype

```
FObjectRef ObjectRef(Obj1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264970"></a>

## __anon20c6f7510b02

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 245 · function

```
__anon20c6f7510b02(const FObjectRef& SourceRef, UPackage* ClassPackage, UClass* Class)
```

Лямбда AST · строки 245–250

```
244 Захват лямбды — [&]
246 Операция — ++ClassCount
247 Вызывает CHECK(Class == UObjectPtrTestClass::StaticClass())
248 Вызывает CHECK(&ObjectRef == &SourceRef)
249 Вызывает CHECK(UObjectPtrTestClass::StaticClass()->GetPackage() == ClassPackage)
```

<a id="sym-1264971"></a>

## __anon20c6f7510c02

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 256 · function

```
__anon20c6f7510c02(const FObjectRef& SourceRef, UPackage* ObjectPackage, UObject* Object)
```

Лямбда AST · строки 256–262

```
255 Захват лямбды — [&]
257 Операция — ++ResolvedCount
258 Вызывает CHECK(Obj1 == Object)
259 Вызывает CHECK(&ObjectRef == &SourceRef)
260 Вызывает CHECK(TestPackage == ObjectPackage)
```

<a id="sym-1264972"></a>

## Resolve

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 263 · prototype

```
ObjectRef. Resolve()
```

Реализация для этой записи пока не установлена.

<a id="sym-1264973"></a>

## __anon20c6f7510d02

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 268 · function

```
__anon20c6f7510d02(const FObjectRef& SourceRef, UPackage* ObjectPackage, UObject* Object)
```

Лямбда AST · строки 268–273

```
267 Захват лямбды — [&]
269 Операция — ++LoadCount
270 Вызывает CHECK(Obj1 == Object)
271 Вызывает CHECK(&ObjectRef == &SourceRef)
272 Вызывает CHECK(TestPackage == ObjectPackage)
```

<a id="sym-1264974"></a>

## OnReferenceLoaded

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.cpp, строка 276 · prototype

```
OnReferenceLoaded(ObjectRef,TestPackage,Obj1)
```

Комментарий исходника

```
don't have a good to test this as the object are never loaded from disk in the tests
```

<a id="sym-1264975"></a>

## MakeUnresolvedHandle

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.h, строка 14 · function

```
FObjectHandle MakeUnresolvedHandle(const UObject * Obj)
```

AST · строки 14–18

```
16 Объявляет — UE::CoreUObject::Private::FPackedObjectRef PackedObjectRef = UE::CoreUObject::Private::MakePackedObjectRef(Obj);
17 Возвращает FObjectHandle{ PackedObjectRef.EncodedRef }
```

<a id="sym-1264976"></a>

## FObjectRefTrackingTestBase::GetNumResolves

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.h, строка 25 · function

```
uint32 FObjectRefTrackingTestBase::GetNumResolves() const
```

AST · строки 25–25

```
25 Возвращает NumResolves
```

<a id="sym-1264977"></a>

## FObjectRefTrackingTestBase::GetNumFailedResolves

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.h, строка 26 · function

```
uint32 FObjectRefTrackingTestBase::GetNumFailedResolves() const
```

AST · строки 26–26

```
26 Возвращает NumFailedResolves
```

<a id="sym-1264978"></a>

## FObjectRefTrackingTestBase::GetNumReads

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.h, строка 27 · function

```
uint32 FObjectRefTrackingTestBase::GetNumReads() const
```

AST · строки 27–27

```
27 Возвращает NumReads
```

<a id="sym-1264979"></a>

## FObjectRefTrackingTestBase::GetNumReads

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.h, строка 28 · function

```
uint32 FObjectRefTrackingTestBase::GetNumReads(const UObject * const Obj)
```

AST · строки 28–32

```
30 Объявляет — const auto* N = NumReadsPerObject.Find(Obj);
31 Возвращает N ? *N : 0
```

<a id="sym-1264980"></a>

## FObjectRefTrackingTestBase::GetNumReadsPerObject

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.h, строка 33 · function

```
TMap<const UObject * const,uint32> & FObjectRefTrackingTestBase::GetNumReadsPerObject()
```

Границы Ctags · строки 33–36

```
35 Возвращает NumReadsPerObject
```

<a id="sym-1264981"></a>

## FObjectRefTrackingTestBase::FSnapshotObjectRefMetrics::FSnapshotObjectRefMetrics

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.h, строка 41 · function

```
FObjectRefTrackingTestBase::FSnapshotObjectRefMetrics::FSnapshotObjectRefMetrics(FObjectRefTrackingTestBase & InTest)
```

AST · строки 41–49

```
42 Инициализирует — : Test(InTest) , OriginalNumResolves(Test.GetNumResolves()) , OriginalNumFailedResolves(Test.GetNumFailedResolves()) , OriginalNumReads(Test.GetNumReads()) , OriginalNumReadsPerObject(Test.GetNumReadsPerObject())
48 Вызывает Test.InstallCallbacks()
```

<a id="sym-1264982"></a>

## FObjectRefTrackingTestBase::FSnapshotObjectRefMetrics::~FSnapshotObjectRefMetrics

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.h, строка 51 · function

```
FObjectRefTrackingTestBase::FSnapshotObjectRefMetrics::~FSnapshotObjectRefMetrics()
```

AST · строки 51–55

```
53 Вызывает Test.RemoveCallbacks()
54 Вызывает Test.NumReadsPerObject.Empty()
```

<a id="sym-1264983"></a>

## FObjectRefTrackingTestBase::FSnapshotObjectRefMetrics::TestNumResolves

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.h, строка 57 · function

```
void FObjectRefTrackingTestBase::FSnapshotObjectRefMetrics::TestNumResolves(const TCHAR * What,uint32 ExpectedDelta)
```

AST · строки 57–62

```
59 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TRACKING
60   Вызывает TEST_EQUAL(What, OriginalNumResolves + ExpectedDelta, Test.GetNumResolves())
```

<a id="sym-1264984"></a>

## FObjectRefTrackingTestBase::FSnapshotObjectRefMetrics::TestNumFailedResolves

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.h, строка 64 · function

```
void FObjectRefTrackingTestBase::FSnapshotObjectRefMetrics::TestNumFailedResolves(const TCHAR * What,uint32 ExpectedDelta)
```

AST · строки 64–69

```
66 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TRACKING
67   Вызывает TEST_EQUAL(What, OriginalNumFailedResolves + ExpectedDelta, Test.GetNumFailedResolves())
```

<a id="sym-1264985"></a>

## FObjectRefTrackingTestBase::FSnapshotObjectRefMetrics::TestNumReads

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.h, строка 71 · function

```
void FObjectRefTrackingTestBase::FSnapshotObjectRefMetrics::TestNumReads(const TCHAR * What,uint32 ExpectedDelta,bool bAllowAdditionalReads=false)
```

AST · строки 71–86

```
73 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TRACKING
74   Объявляет — bool bValue = false;
75   Если (bAllowAdditionalReads)
77     Вызывает INFO(What)
78     Вызывает CHECK(Test.GetNumReads() >= OriginalNumReads + ExpectedDelta)
80   Иначе
82     Записывает в bValue значение OriginalNumReads + ExpectedDelta == Test.GetNumReads()
83     Вызывает TEST_TRUE(What, bValue)
```

<a id="sym-1264986"></a>

## FObjectRefTrackingTestBase::FSnapshotObjectRefMetrics::TestNumReads

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.h, строка 88 · function

```
void FObjectRefTrackingTestBase::FSnapshotObjectRefMetrics::TestNumReads(const TCHAR * What,const UObject * const Obj,uint32 ExpectedDelta,bool bAllowAdditionalReads=false)
```

AST · строки 88–103

```
90 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TRACKING
91   Объявляет — bool bValue = false;
92   Если (bAllowAdditionalReads)
94     Вызывает INFO(What)
95     Вызывает CHECK(Test.GetNumReads(Obj) >= OriginalNumReadsPerObject.FindOrAdd(Obj, 0) + ExpectedDelta)
97   Иначе
99     Записывает в bValue значение OriginalNumReadsPerObject.FindOrAdd(Obj, 0) + ExpectedDelta == Test.GetNumReads(Obj)
100     Вызывает TEST_TRUE(What, bValue)
```

<a id="sym-1264987"></a>

## FObjectRefTrackingTestBase::OnRefResolved

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.h, строка 115 · function

```
void FObjectRefTrackingTestBase::OnRefResolved(const FObjectRef & ObjectRef,UPackage * Pkg,UObject * Obj)
```

AST · строки 115–122

```
117 Операция — NumResolves++
118 Если (!ObjectRef.IsNull() && !Obj)
120   Операция — NumFailedResolves++
```

<a id="sym-1264988"></a>

## FObjectRefTrackingTestBase::OnRefRead

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.h, строка 123 · function

```
void FObjectRefTrackingTestBase::OnRefRead(const TArrayView<const UObject * const> & Objects)
```

AST · строки 123–130

```
125 Операция — NumReads++
126 Перебор — for (auto Obj : Objects)
128   Операция — ++NumReadsPerObject.FindOrAdd(Obj, 0)
```

<a id="sym-1264989"></a>

## FObjectRefTrackingTestBase::InstallCallbacks

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.h, строка 133 · function

```
void FObjectRefTrackingTestBase::InstallCallbacks()
```

AST · строки 133–139

```
135 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TRACKING
136   Записывает в ResolvedCallbackHandle значение UE::CoreUObject::AddObjectHandleReferenceResolvedCallback(OnRefResolved)
137   Записывает в HandleReadCallbackHandle значение UE::CoreUObject::AddObjectHandleReadCallback(OnRefRead)
```

<a id="sym-1264990"></a>

## FObjectRefTrackingTestBase::RemoveCallbacks

Source/Runtime/CoreUObject/Tests/ObjectRefTrackingTestBase.h, строка 141 · function

```
void FObjectRefTrackingTestBase::RemoveCallbacks()
```

AST · строки 141–147

```
143 Ветка препроцессора — #if UE_WITH_OBJECT_HANDLE_TRACKING
144   Вызывает UE::CoreUObject::RemoveObjectHandleReferenceResolvedCallback(ResolvedCallbackHandle)
145   Вызывает UE::CoreUObject::RemoveObjectHandleReadCallback(HandleReadCallbackHandle)
```

<a id="sym-1264991"></a>

## FOptionalTestObject::FOptionalTestObject

Source/Runtime/CoreUObject/Tests/OptionalPropertyTest.cpp, строка 20 · function

```
FOptionalTestObject::FOptionalTestObject()
```

AST · строки 20–35

```
22 Объявляет — const FName TestPackageName("/Engine/TestPackage");
23 Объявляет — UPackage* TestPackage = NewObject<UPackage>(nullptr, TestPackageName, RF_Transient);
24 Записывает в Obj значение NewObject<UOptionalPropertyTestObject>(TestPackage)
26 Объявляет — UClass* Class = Obj->GetClass();
27 Записывает в StringProperty значение CastField<FOptionalProperty>(Class->FindPropertyByName("OptionalString"))
28 Вызывает REQUIRE(StringProperty != nullptr)
29 Записывает в TextProperty значение CastField<FOptionalProperty>(Class->FindPropertyByName("OptionalText"))
30 Вызывает REQUIRE(TextProperty != nullptr)
31 Записывает в NameProperty значение CastField<FOptionalProperty>(Class->FindPropertyByName("OptionalName"))
32 Вызывает REQUIRE(NameProperty != nullptr)
33 Записывает в IntProperty значение CastField<FOptionalProperty>(Class->FindPropertyByName("OptionalInt"))
34 Вызывает REQUIRE(IntProperty != nullptr)
```

<a id="sym-1264992"></a>

## FOptionalTestObject::IsValid

Source/Runtime/CoreUObject/Tests/OptionalPropertyTest.cpp, строка 37 · function

```
bool FOptionalTestObject::IsValid()
```

AST · строки 37–44

```
39 Вызывает CHECK(StringProperty != nullptr)
40 Вызывает CHECK(TextProperty != nullptr)
41 Вызывает CHECK(NameProperty != nullptr)
42 Вызывает CHECK(IntProperty != nullptr)
43 Возвращает true
```

<a id="sym-1264993"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Tests/OptionalPropertyTest.cpp, строка 209 · prototype

```
CHECK (==TestData.StringProperty->GetValueTypeHash (& OptString)) GetTypeHash(OptString)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 863](symbols-1249.md#sym-1248568) · [строка 877](symbols-1249.md#sym-1248569)

<a id="sym-1264994"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Tests/OptionalPropertyTest.cpp, строка 213 · prototype

```
CHECK (==TestData.NameProperty->GetValueTypeHash (& OptName)) GetTypeHash(OptName)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 863](symbols-1249.md#sym-1248568) · [строка 877](symbols-1249.md#sym-1248569)

<a id="sym-1264995"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Tests/OptionalPropertyTest.cpp, строка 214 · prototype

```
CHECK (==TestData.IntProperty->GetValueTypeHash (& OptInt)) GetTypeHash(OptInt)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 863](symbols-1249.md#sym-1248568) · [строка 877](symbols-1249.md#sym-1248569)

<a id="sym-1264996"></a>

## UE::CoreObject::Private::Tests::GIsEditorGuard

Source/Runtime/CoreUObject/Tests/PackageMetaDataTest.cpp, строка 19 · prototype

```
TGuardValue<bool> UE::CoreObject::Private::Tests::GIsEditorGuard(GIsEditor,true)
```

Комментарий исходника

```
FMetaDataUtilities::FMoveMetadataHelperContext used to handle objects renaming with regards to metadata will only work if GIsEditor
is set, so we must set it here.
```

<a id="sym-1264997"></a>

## UE::CoreObject::Private::Tests::SetValue

Source/Runtime/CoreUObject/Tests/PackageMetaDataTest.cpp, строка 38 · prototype

```
NewPackageMetaData. UE::CoreObject::Private::Tests::SetValue(NewObject,ObjectValueKey,ObjectValueValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264998"></a>

## UE::CoreObject::Private::Tests::SetValue

Source/Runtime/CoreUObject/Tests/PackageMetaDataTest.cpp, строка 41 · prototype

```
NewPackageMetaData. UE::CoreObject::Private::Tests::SetValue(NewSubObject,ObjectValueKey,ObjectValueValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1264999"></a>

## UE::CoreUObject::Private::Tests::MockReadOnlyFileHandle::MockReadOnlyFileHandle

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 33 · function

```
UE::CoreUObject::Private::Tests::MockReadOnlyFileHandle::MockReadOnlyFileHandle(const uint8 * Data,int64 Size,int64 Pos)
```

AST · строки 33–38

```
34 Инициализирует — : Data(Data) , Size(Size) , Pos(Pos)
37 Пустое тело функции.
```

<a id="sym-1265000"></a>

## UE::CoreUObject::Private::Tests::MockReadOnlyFileHandle::Seek

Source/Runtime/CoreUObject/Tests/PluginManagerTest.cpp, строка 40 · function

```
bool UE::CoreUObject::Private::Tests::MockReadOnlyFileHandle::Seek(int64 NewPosition)
```

AST · строки 40–45

```
42 Вызывает check(NewPosition < Size)
43 Записывает в Pos значение NewPosition
44 Возвращает true
```

