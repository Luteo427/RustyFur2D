# Записи 1230001–1231000

[По модулям](README.md) · [Предыдущий том](symbols-1230.md) · [Следующий том](symbols-1232.md)

<a id="sym-1230001"></a>

## FHashedName::FHashedName

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 858 · function

```
FHashedName::FHashedName()
```

AST · строки 858–858

```
858 Инициализирует — : Hash(0u)
858 Пустое тело функции.
```

<a id="sym-1230002"></a>

## FHashedName::FHashedName

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 859 · prototype

```
FHashedName::FHashedName(uint64 InHash)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202877)

<a id="sym-1230003"></a>

## FHashedName::FHashedName

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 860 · prototype

```
FHashedName::FHashedName(const FHashedName & InName)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202879)

<a id="sym-1230004"></a>

## FHashedName::operator =

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 861 · prototype

```
FHashedName & FHashedName::operator =(const FHashedName & InName)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202880)

<a id="sym-1230005"></a>

## FHashedName::FHashedName

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 862 · prototype

```
FHashedName::FHashedName(const TCHAR * InString)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202875)

<a id="sym-1230006"></a>

## FHashedName::FHashedName

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 863 · prototype

```
FHashedName::FHashedName(const FString & InString)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202876)

<a id="sym-1230007"></a>

## FHashedName::FHashedName

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 864 · prototype

```
FHashedName::FHashedName(const FName & InName)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202878)

<a id="sym-1230008"></a>

## FHashedName::GetHash

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 866 · function

```
uint64 FHashedName::GetHash() const
```

AST · строки 866–866

```
866 Возвращает Hash
```

<a id="sym-1230009"></a>

## FHashedName::IsNone

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 867 · function

```
bool FHashedName::IsNone() const
```

Результат определяет оператор == для левого операнда Hash и правого операнда 0u.

AST · строки 867–867

```
867 Возвращает Hash == 0u
```

<a id="sym-1230010"></a>

## FHashedName::GetDebugString

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 870 · function

```
const FHashedNameDebugString & FHashedName::GetDebugString() const
```

Границы Ctags · строки 870–870

```
870 Возвращает DebugString
```

<a id="sym-1230011"></a>

## FHashedName::operator ==

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 873 · function

```
bool FHashedName::operator ==(const FHashedName & Rhs) const
```

Результат определяет оператор == для левого операнда Hash и правого операнда Rhs.Hash.

AST · строки 873–873

```
873 Возвращает Hash == Rhs.Hash
```

<a id="sym-1230012"></a>

## FHashedName::operator !=

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 874 · function

```
bool FHashedName::operator !=(const FHashedName & Rhs) const
```

Результат определяет оператор != для левого операнда Hash и правого операнда Rhs.Hash.

AST · строки 874–874

```
874 Возвращает Hash != Rhs.Hash
```

<a id="sym-1230013"></a>

## FHashedName::operator <

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 877 · function

```
bool FHashedName::operator <(const FHashedName & Rhs) const
```

Результат определяет оператор < для левого операнда Hash и правого операнда Rhs.Hash.

AST · строки 877–877

```
877 Возвращает Hash < Rhs.Hash
```

<a id="sym-1230014"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 879 · function

```
FArchive & operator <<(FArchive & Ar,FHashedName & String)
```

Границы Ctags · строки 879–883

```
881 Операция — Ar << String.Hash
882 Возвращает Ar
```

<a id="sym-1230015"></a>

## GetTypeHash

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 885 · function

```
uint32 GetTypeHash(const FHashedName & Name)
```

Возвращает результат GetTypeHash с аргументами Name.Hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 885–888

```
887 Возвращает GetTypeHash(Name.Hash)
```

<a id="sym-1230016"></a>

## FHashedName::LAYOUT_FIELD

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 896 · prototype

```
FHashedName::LAYOUT_FIELD(uint64,Hash)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1230017"></a>

## FHashedName::LAYOUT_FIELD_EDITORONLY

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 897 · prototype

```
FHashedName::LAYOUT_FIELD_EDITORONLY(FHashedNameDebugString,DebugString)
```

[Одноимённые определения макроса](macros.md#macro-1509)

<a id="sym-1230018"></a>

## FHashedName::Save

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 901 · prototype

```
void FHashedName::Save(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202881)

Комментарий исходника

```
Compact binary API with hidden friend operator<<
```

<a id="sym-1230019"></a>

## FHashedName::TryLoad

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 902 · prototype

```
bool FHashedName::TryLoad(FCbFieldView Field)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202882)

<a id="sym-1230020"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 903 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FHashedName & Value)
```

Границы Ctags · строки 903–907

```
905 Вызывает Value.Save(Writer)
906 Возвращает Writer
```

<a id="sym-1230021"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 914 · prototype

```
void Freeze::IntrinsicToString(const FHashedName & Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202857)

<a id="sym-1230022"></a>

## FPtrTableBase::LoadAndApplyPatchesFromArchive

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 922 · function

```
void FPtrTableBase::LoadAndApplyPatchesFromArchive(FArchive & Ar,void * FrozenBase,const PtrType & Ptr)
```

AST · строки 922–932

```
924 Объявляет — int32 NumOffsets = 0;
925 Операция — Ar << NumOffsets
926 Цикл — for (int32 OffsetIndex = 0; OffsetIndex < NumOffsets; ++OffsetIndex)
928   Объявляет — uint32 Offset = 0u;
929   Операция — Ar << Offset
930   Операция — new((char*)FrozenBase + Offset) PtrType(Ptr)
```

<a id="sym-1230023"></a>

## FPtrTableBase::SavePatchesToArchive

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 934 · prototype

```
void FPtrTableBase::SavePatchesToArchive(FArchive & Ar,uint32 PtrIndex) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202897)

<a id="sym-1230024"></a>

## FPtrTableBase::FPatchOffsetList::FPatchOffsetList

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 945 · function

```
FPtrTableBase::FPatchOffsetList::FPatchOffsetList()
```

AST · строки 945–945

```
945 Инициализирует — : FirstIndex(~0u), NumOffsets(0u)
945 Пустое тело функции.
```

<a id="sym-1230025"></a>

## FPtrTableBase::AddPatchedPointerBase

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 950 · prototype

```
void FPtrTableBase::AddPatchedPointerBase(uint32 PtrIndex,uint64 Offset)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202898)

<a id="sym-1230026"></a>

## TPtrTableBase::StaticGetPtrTypeLayoutDesc

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 960 · prototype

```
const FTypeLayoutDesc & TPtrTableBase::StaticGetPtrTypeLayoutDesc()
```

[Разбор связанной реализации](symbols-1231.md#sym-1230056)

<a id="sym-1230027"></a>

## TPtrTableBase::Empty

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 962 · function

```
void TPtrTableBase::Empty(int32 NewSize=0)
```

Передаёт управление Pointers.Reset с аргументами NewSize. Сам вызов записан как отдельная инструкция.

AST · строки 962–965

```
964 Вызывает Pointers.Reset(NewSize)
```

<a id="sym-1230028"></a>

## TPtrTableBase::Num

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 967 · function

```
uint32 TPtrTableBase::Num() const
```

Возвращает результат Pointers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 967–967

```
967 Возвращает Pointers.Num()
```

<a id="sym-1230029"></a>

## TPtrTableBase::AddIndexedPointer

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 968 · function

```
uint32 TPtrTableBase::AddIndexedPointer(T * Ptr)
```

AST · строки 968–968

```
968 Вызывает check(Ptr)
968 Возвращает Pointers.AddUnique(Ptr)
```

<a id="sym-1230030"></a>

## TPtrTableBase::TryAddIndexedPtr

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 970 · function

```
bool TPtrTableBase::TryAddIndexedPtr(const FTypeLayoutDesc & TypeDesc,void * Ptr,int32 & OutIndex)
```

AST · строки 970–978

```
972 Если (TypeDesc == StaticGetPtrTypeLayoutDesc())
974   Записывает в OutIndex значение AddIndexedPointer(static_cast<T*>(Ptr))
975   Возвращает true
977 Возвращает false
```

<a id="sym-1230031"></a>

## TPtrTableBase::LoadIndexedPointer

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 980 · function

```
void TPtrTableBase::LoadIndexedPointer(T * Ptr)
```

AST · строки 980–993

```
982 Если (Ptr)
984   Вызывает checkSlow(!Pointers.Contains(Ptr))
985   Вызывает Pointers.Add(Ptr)
987 Иначе
991   Вызывает Pointers.Add(nullptr)
```

<a id="sym-1230032"></a>

## TPtrTableBase::AddPatchedPointer

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 995 · function

```
void TPtrTableBase::AddPatchedPointer(T * Ptr,uint64 Offset)
```

AST · строки 995–999

```
997 Объявляет — const uint32 PtrIndex = AddIndexedPointer(Ptr);
998 Вызывает FPtrTableBase::AddPatchedPointerBase(PtrIndex, Offset)
```

<a id="sym-1230033"></a>

## TPtrTableBase::GetIndexedPointer

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1001 · function

```
T * TPtrTableBase::GetIndexedPointer(uint32 i) const
```

Возвращает результат индексирования Pointers значением i. Проверка допустимости индекса внутри оператора [] зависит от типа Pointers.

AST · строки 1001–1001

```
1001 Возвращает Pointers[i]
```

<a id="sym-1230034"></a>

## TPtrTableBase::TryGetIndexedPtr

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1003 · function

```
bool TPtrTableBase::TryGetIndexedPtr(const FTypeLayoutDesc & TypeDesc,uint32 i,void * & OutPtr) const
```

AST · строки 1003–1011

```
1005 Если (TypeDesc == StaticGetPtrTypeLayoutDesc())
1007   Записывает в OutPtr значение GetIndexedPointer(i)
1008   Возвращает true
1010 Возвращает false
```

<a id="sym-1230035"></a>

## TPtrTableBase::ApplyPointerPatches

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1013 · function

```
void TPtrTableBase::ApplyPointerPatches(void * FrozenBase) const
```

AST · строки 1013–1025

```
1015 Цикл — for (int32 PtrIndex = 0; PtrIndex < PatchLists.Num(); ++PtrIndex)
1017   Объявляет — uint32 PatchIndex = PatchLists[PtrIndex].FirstIndex;
1018   Цикл с условием — while (PatchIndex != ~0u)
1020     Объявляет — const FPatchOffset& Patch = PatchOffsets[PatchIndex];
1021     Операция — new((char*)FrozenBase + Patch.Offset) PtrType(Pointers[PtrIndex])
1022     Записывает в PatchIndex значение Patch.NextIndex
```

<a id="sym-1230036"></a>

## TPtrTableBase::begin

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1027 · function

```
TArray<PtrType>::RangedForIteratorType TPtrTableBase::begin()
```

Возвращает результат Pointers.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1027–1027

```
1027 Возвращает Pointers.begin()
```

<a id="sym-1230037"></a>

## TPtrTableBase::end

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1028 · function

```
TArray<PtrType>::RangedForIteratorType TPtrTableBase::end()
```

Возвращает результат Pointers.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1028–1028

```
1028 Возвращает Pointers.end()
```

<a id="sym-1230038"></a>

## TPtrTableBase::begin

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1029 · function

```
TArray<PtrType>::RangedForConstIteratorType TPtrTableBase::begin() const
```

Возвращает результат Pointers.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1029–1029

```
1029 Возвращает Pointers.begin()
```

<a id="sym-1230039"></a>

## TPtrTableBase::end

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1030 · function

```
TArray<PtrType>::RangedForConstIteratorType TPtrTableBase::end() const
```

Возвращает результат Pointers.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1030–1030

```
1030 Возвращает Pointers.end()
```

<a id="sym-1230040"></a>

## TIndexedPtrBase::TIndexedPtrBase

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1063 · function

```
TIndexedPtrBase::TIndexedPtrBase(T * InPtr=nullptr)
```

AST · строки 1063–1063

```
1063 Инициализирует — : Ptr(InPtr)
1063 Пустое тело функции.
```

<a id="sym-1230041"></a>

## TIndexedPtrBase::~TIndexedPtrBase

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1064 · function

```
TIndexedPtrBase::~TIndexedPtrBase()
```

AST · строки 1064–1064

```
1064 Если (!IsFrozen())
1064   Вызывает Ptr.~PtrType()
```

<a id="sym-1230042"></a>

## TIndexedPtrBase::TIndexedPtrBase

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1067 · function

```
TIndexedPtrBase::TIndexedPtrBase(const TIndexedPtrBase<T,PtrType> & Rhs)
```

AST · строки 1067–1067

```
1067 Инициализирует — : Ptr(Rhs.GetUnfrozen())
1067 Пустое тело функции.
```

<a id="sym-1230043"></a>

## TIndexedPtrBase::TIndexedPtrBase

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1069 · function

```
TIndexedPtrBase::TIndexedPtrBase(const TIndexedPtrBase<T,PtrType> & Rhs,const FPtrTable & InTable)
```

AST · строки 1069–1069

```
1069 Инициализирует — : Ptr(Rhs.Get(InTable))
1069 Пустое тело функции.
```

<a id="sym-1230044"></a>

## TIndexedPtrBase::operator =

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1071 · function

```
TIndexedPtrBase & TIndexedPtrBase::operator =(T * Rhs)
```

Границы Ctags · строки 1071–1079

```
1075 Если (!IsFrozen())
1075   Записывает в Ptr значение Rhs
1076 Иначе
1076   Операция — new(&Ptr) PtrType(Rhs)
1077 Вызывает check(!IsFrozen())
1078 Возвращает *this
```

<a id="sym-1230045"></a>

## TIndexedPtrBase::operator =

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1081 · function

```
TIndexedPtrBase & TIndexedPtrBase::operator =(const PtrType & Rhs)
```

Границы Ctags · строки 1081–1087

```
1083 Если (!IsFrozen())
1083   Записывает в Ptr значение Rhs
1084 Иначе
1084   Операция — new(&Ptr) PtrType(Rhs)
1085 Вызывает check(!IsFrozen())
1086 Возвращает *this
```

<a id="sym-1230046"></a>

## TIndexedPtrBase::operator =

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1089 · function

```
TIndexedPtrBase & TIndexedPtrBase::operator =(PtrType && Rhs)
```

Границы Ctags · строки 1089–1095

```
1091 Если (!IsFrozen())
1091   Записывает в Ptr значение Rhs
1092 Иначе
1092   Операция — new(&Ptr) PtrType(Rhs)
1093 Вызывает check(!IsFrozen())
1094 Возвращает *this
```

<a id="sym-1230047"></a>

## TIndexedPtrBase::IsFrozen

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1097 · function

```
bool TIndexedPtrBase::IsFrozen() const
```

AST · строки 1097–1097

```
1097 Возвращает PackedIndex & IsFrozenMask
```

<a id="sym-1230048"></a>

## TIndexedPtrBase::IsValid

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1098 · function

```
bool TIndexedPtrBase::IsValid() const
```

Результат определяет оператор != для левого операнда PackedIndex и правого операнда 0u.

AST · строки 1098–1098

```
1098 Возвращает PackedIndex != 0u
```

<a id="sym-1230049"></a>

## TIndexedPtrBase::IsNull

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1099 · function

```
bool TIndexedPtrBase::IsNull() const
```

Результат определяет оператор == для левого операнда PackedIndex и правого операнда 0u.

AST · строки 1099–1099

```
1099 Возвращает PackedIndex == 0u
```

<a id="sym-1230050"></a>

## TIndexedPtrBase::SafeRelease

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1101 · function

```
void TIndexedPtrBase::SafeRelease()
```

AST · строки 1101–1107

```
1103 Если (!IsFrozen())
1105   Вызывает SafeReleaseImpl(Ptr)
```

<a id="sym-1230051"></a>

## TIndexedPtrBase::Get

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1109 · function

```
T * TIndexedPtrBase::Get(const FPtrTable & PtrTable) const
```

AST · строки 1109–1116

```
1111 Если (IsFrozen())
1113   Возвращает PtrTable.GetIndexedPointer((uint32)(PackedIndex >> IndexShift))
1115 Возвращает Ptr
```

<a id="sym-1230052"></a>

## TIndexedPtrBase::Get

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1118 · function

```
T * TIndexedPtrBase::Get(const FPointerTableBase * PtrTable) const
```

AST · строки 1118–1127

```
1120 Если (IsFrozen())
1122   Вызывает check(PtrTable)
1123   Объявляет — const FTypeLayoutDesc& TypeDesc = StaticGetTypeLayoutDesc<TIndexedPtrBase<T, PtrType>>();
1124   Возвращает static_cast<T*>(PtrTable->GetIndexedPointer(TypeDesc, (uint32)(PackedIndex >> IndexShift)))
1126 Возвращает Ptr
```

<a id="sym-1230053"></a>

## TIndexedPtrBase::GetUnfrozen

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1129 · function

```
T * TIndexedPtrBase::GetUnfrozen() const
```

AST · строки 1129–1129

```
1129 Вызывает check(!IsFrozen())
1129 Возвращает Ptr
```

<a id="sym-1230054"></a>

## TIndexedPtrBase::SafeReleaseImpl

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1138 · function

```
void TIndexedPtrBase::SafeReleaseImpl(T * & InPtr)
```

AST · строки 1138–1145

```
1140 Если (InPtr)
1142   Операция — delete InPtr
1143   Записывает в InPtr значение nullptr
```

<a id="sym-1230055"></a>

## TIndexedPtrBase::SafeReleaseImpl

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1147 · function

```
void TIndexedPtrBase::SafeReleaseImpl(TRefCountPtr<T> & InPtr)
```

Передаёт управление InPtr.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1147–1150

```
1149 Вызывает InPtr.SafeRelease()
```

<a id="sym-1230056"></a>

## TPtrTableBase::StaticGetPtrTypeLayoutDesc

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1165 · function

```
const FTypeLayoutDesc & TPtrTableBase::StaticGetPtrTypeLayoutDesc()
```

Границы Ctags · строки 1165–1168

```
1167 Возвращает StaticGetTypeLayoutDesc<TIndexedPtrBase<T, PtrType>>()
```

<a id="sym-1230057"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1173 · function

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const TIndexedPtrBase<T,PtrType> & Object,const FTypeLayoutDesc & TypeDesc)
```

AST · строки 1173–1187

```
1175 Объявляет — T* RawPtr = Object.Get(Writer.TryGetPrevPointerTable());
1176 Если (RawPtr)
1178   Объявляет — const uint32 Index = Writer.GetPointerTable().AddIndexedPointer(TypeDesc, RawPtr);
1179   Вызывает check(Index != (uint32)INDEX_NONE)
1180   Объявляет — const uint64 FrozenPackedIndex = ((uint64)Index << 1u) | 1u;
1181   Вызывает Writer.WriteBytes(FrozenPackedIndex)
1183 Иначе
1185   Вызывает Writer.WriteBytes(uint64(0u))
```

<a id="sym-1230058"></a>

## Freeze::IntrinsicUnfrozenCopy

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1190 · function

```
uint32 Freeze::IntrinsicUnfrozenCopy(const FMemoryUnfreezeContent & Context,const TIndexedPtrBase<T,PtrType> & Object,void * OutDst)
```

AST · строки 1190–1194

```
1192 Операция — new(OutDst) TIndexedPtrBase<T, PtrType>(Object.Get(Context.TryGetPrevPointerTable()))
1193 Возвращает sizeof(Object)
```

<a id="sym-1230059"></a>

## Freeze::IntrinsicAppendHash

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1197 · function

```
uint32 Freeze::IntrinsicAppendHash(const TIndexedPtrBase<T,PtrType> * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

AST · строки 1197–1200

```
1199 Возвращает AppendHashForNameAndSize(TypeDesc.Name, sizeof(TIndexedPtrBase<T, PtrType>), Hasher)
```

<a id="sym-1230060"></a>

## Freeze::IntrinsicGetTargetAlignment

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1203 · function

```
uint32 Freeze::IntrinsicGetTargetAlignment(const TIndexedPtrBase<T,PtrType> * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams)
```

Возвращает результат FMath::Min с аргументами 8u, LayoutParams.MaxFieldAlignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1203–1206

```
1205 Возвращает FMath::Min(8u, LayoutParams.MaxFieldAlignment)
```

<a id="sym-1230061"></a>

## TPatchedPtrBase::TPatchedPtrBase

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1221 · function

```
TPatchedPtrBase::TPatchedPtrBase(T * InPtr=nullptr)
```

AST · строки 1221–1221

```
1221 Инициализирует — : Ptr(InPtr)
1221 Пустое тело функции.
```

<a id="sym-1230062"></a>

## TPatchedPtrBase::Get

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1223 · function

```
T * TPatchedPtrBase::Get() const
```

AST · строки 1223–1226

```
1225 Возвращает Ptr
```

<a id="sym-1230063"></a>

## TPatchedPtrBase::GetChecked

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1228 · function

```
T * TPatchedPtrBase::GetChecked() const
```

AST · строки 1228–1228

```
1228 Объявляет — T* Value = Get();
1228 Вызывает check(Value)
1228 Возвращает Value
```

<a id="sym-1230064"></a>

## TPatchedPtrBase::operator ->

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1229 · function

```
T * TPatchedPtrBase::operator ->() const
```

Возвращает результат GetChecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1229–1229

```
1229 Возвращает GetChecked()
```

<a id="sym-1230065"></a>

## TPatchedPtrBase::operator *

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1230 · function

```
T & TPatchedPtrBase::operator *() const
```

Границы Ctags · строки 1230–1230

```
1230 Возвращает *GetChecked()
```

<a id="sym-1230066"></a>

## TPatchedPtrBase::operator T*

Source/Runtime/Core/Public/Serialization/MemoryImage.h, строка 1231 · function

```
TPatchedPtrBase::operator T*() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1231–1231

```
1231 Возвращает Get()
```

<a id="sym-1230067"></a>

## FMemoryImageWriter::FMemoryImageWriter

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 16 · prototype

```
FMemoryImageWriter::FMemoryImageWriter(FMemoryImage & InImage)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202909)

<a id="sym-1230068"></a>

## FMemoryImageWriter::FMemoryImageWriter

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 17 · prototype

```
FMemoryImageWriter::FMemoryImageWriter(FMemoryImageSection * InSection)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202910)

<a id="sym-1230069"></a>

## FMemoryImageWriter::~FMemoryImageWriter

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 18 · prototype

```
FMemoryImageWriter::~FMemoryImageWriter()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202911)

<a id="sym-1230070"></a>

## FMemoryImageWriter::GetImage

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 20 · prototype

```
FMemoryImage & FMemoryImageWriter::GetImage() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202912)

<a id="sym-1230071"></a>

## FMemoryImageWriter::GetHostLayoutParams

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 21 · prototype

```
const FPlatformTypeLayoutParameters & FMemoryImageWriter::GetHostLayoutParams() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202913)

<a id="sym-1230072"></a>

## FMemoryImageWriter::GetTargetLayoutParams

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 22 · prototype

```
const FPlatformTypeLayoutParameters & FMemoryImageWriter::GetTargetLayoutParams() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202914)

<a id="sym-1230073"></a>

## FMemoryImageWriter::GetPointerTable

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 23 · prototype

```
FPointerTableBase & FMemoryImageWriter::GetPointerTable() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202915)

<a id="sym-1230074"></a>

## FMemoryImageWriter::TryGetPrevPointerTable

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 24 · prototype

```
const FPointerTableBase * FMemoryImageWriter::TryGetPrevPointerTable() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202916)

<a id="sym-1230075"></a>

## FMemoryImageWriter::Is32BitTarget

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 26 · function

```
bool FMemoryImageWriter::Is32BitTarget() const
```

AST · строки 26–26

```
26 Возвращает GetTargetLayoutParams().Is32Bit()
```

<a id="sym-1230076"></a>

## FMemoryImageWriter::Is64BitTarget

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 27 · function

```
bool FMemoryImageWriter::Is64BitTarget() const
```

AST · строки 27–27

```
27 Возвращает !Is32BitTarget()
```

<a id="sym-1230077"></a>

## FMemoryImageWriter::AddTypeDependency

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 29 · prototype

```
int32 FMemoryImageWriter::AddTypeDependency(const FTypeLayoutDesc & TypeDesc)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202917)

<a id="sym-1230078"></a>

## FMemoryImageWriter::WriteObject

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 31 · prototype

```
void FMemoryImageWriter::WriteObject(const void * Object,const FTypeLayoutDesc & TypeDesc)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202918)

<a id="sym-1230079"></a>

## FMemoryImageWriter::WriteObjectArray

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 32 · prototype

```
void FMemoryImageWriter::WriteObjectArray(const void * Object,const FTypeLayoutDesc & TypeDesc,uint32_t NumArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1230080"></a>

## FMemoryImageWriter::WriteRootObject

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 33 · prototype

```
void FMemoryImageWriter::WriteRootObject(const void * Object,const FTypeLayoutDesc & TypeDesc)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202919)

<a id="sym-1230081"></a>

## FMemoryImageWriter::GetOffset

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 35 · prototype

```
uint32 FMemoryImageWriter::GetOffset() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202921)

<a id="sym-1230082"></a>

## FMemoryImageWriter::WriteAlignment

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 36 · prototype

```
uint32 FMemoryImageWriter::WriteAlignment(uint32 Alignment)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202922)

<a id="sym-1230083"></a>

## FMemoryImageWriter::WritePaddingToSize

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 37 · prototype

```
void FMemoryImageWriter::WritePaddingToSize(uint32 Offset)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202923)

<a id="sym-1230084"></a>

## FMemoryImageWriter::WriteBytes

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 38 · prototype

```
uint32 FMemoryImageWriter::WriteBytes(const void * Data,uint32 Size)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202924)

<a id="sym-1230085"></a>

## FMemoryImageWriter::WritePointer

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 39 · prototype

```
FMemoryImageWriter FMemoryImageWriter::WritePointer(const FTypeLayoutDesc & StaticTypeDesc,const FTypeLayoutDesc & DerivedTypeDesc,uint32 * OutOffsetToBase=nullptr)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202926)

<a id="sym-1230086"></a>

## FMemoryImageWriter::WritePointer

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 40 · prototype

```
FMemoryImageWriter FMemoryImageWriter::WritePointer(const FTypeLayoutDesc & TypeDesc)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202927)

<a id="sym-1230087"></a>

## FMemoryImageWriter::WriteNullPointer

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 41 · prototype

```
uint32 FMemoryImageWriter::WriteNullPointer()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202925)

<a id="sym-1230088"></a>

## FMemoryImageWriter::WriteRawPointerSizedBytes

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 42 · prototype

```
uint32 FMemoryImageWriter::WriteRawPointerSizedBytes(uint64 PointerValue)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202928)

<a id="sym-1230089"></a>

## FMemoryImageWriter::WriteVTable

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 43 · prototype

```
uint32 FMemoryImageWriter::WriteVTable(const FTypeLayoutDesc & TypeDesc,const FTypeLayoutDesc & DerivedTypeDesc)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202929)

<a id="sym-1230090"></a>

## FMemoryImageWriter::WriteFMemoryImageName

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 44 · prototype

```
uint32 FMemoryImageWriter::WriteFMemoryImageName(int32 NumBytes,const FName & Name)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202930)

<a id="sym-1230091"></a>

## FMemoryImageWriter::WriteFScriptName

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 45 · prototype

```
uint32 FMemoryImageWriter::WriteFScriptName(const FScriptName & Name)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202931)

<a id="sym-1230092"></a>

## FMemoryImageWriter::WriteObject

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 48 · function

```
void FMemoryImageWriter::WriteObject(const T & Object)
```

AST · строки 48–52

```
50 Объявляет — const FTypeLayoutDesc& TypeDesc = GetTypeLayoutDesc(TryGetPrevPointerTable(), Object);
51 Вызывает WriteObject(&Object, TypeDesc)
```

<a id="sym-1230093"></a>

## FMemoryImageWriter::WriteRootObject

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 55 · function

```
void FMemoryImageWriter::WriteRootObject(const T & Object)
```

AST · строки 55–59

```
57 Объявляет — const FTypeLayoutDesc& TypeDesc = GetTypeLayoutDesc(TryGetPrevPointerTable(), Object);
58 Вызывает WriteRootObject(&Object, TypeDesc)
```

<a id="sym-1230094"></a>

## FMemoryImageWriter::WriteAlignment

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 62 · function

```
uint32 FMemoryImageWriter::WriteAlignment()
```

AST · строки 62–65

```
64 Возвращает WriteAlignment(alignof(T))
```

<a id="sym-1230095"></a>

## FMemoryImageWriter::WriteBytes

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 68 · function

```
uint32 FMemoryImageWriter::WriteBytes(const T & Data)
```

AST · строки 68–71

```
70 Возвращает WriteBytes(&Data, sizeof(T))
```

<a id="sym-1230096"></a>

## FMemoryUnfreezeContent::FMemoryUnfreezeContent

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 80 · function

```
FMemoryUnfreezeContent::FMemoryUnfreezeContent(const FPointerTableBase * InPointerTable)
```

AST · строки 80–85

```
81 Инициализирует — : PrevPointerTable(InPointerTable) , bIsFrozenForCurrentPlatform(true)
84 Вызывает FrozenLayoutParameters.InitializeForCurrent()
```

<a id="sym-1230097"></a>

## FMemoryUnfreezeContent::FMemoryUnfreezeContent

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 87 · function

```
FMemoryUnfreezeContent::FMemoryUnfreezeContent(const FPointerTableBase * InPointerTable,const FPlatformTypeLayoutParameters & InLayoutParams)
```

AST · строки 87–92

```
88 Инициализирует — : PrevPointerTable(InPointerTable) , FrozenLayoutParameters(InLayoutParams) , bIsFrozenForCurrentPlatform(InLayoutParams.IsCurrentPlatform())
91 Пустое тело функции.
```

<a id="sym-1230098"></a>

## FMemoryUnfreezeContent::TryGetPrevPointerTable

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 94 · function

```
const FPointerTableBase * FMemoryUnfreezeContent::TryGetPrevPointerTable() const
```

AST · строки 94–94

```
94 Возвращает PrevPointerTable
```

<a id="sym-1230099"></a>

## FMemoryUnfreezeContent::GetDerivedTypeDesc

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 96 · prototype

```
const FTypeLayoutDesc * FMemoryUnfreezeContent::GetDerivedTypeDesc(const FTypeLayoutDesc & StaticTypeDesc,int32 TypeIndex) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202932)

<a id="sym-1230100"></a>

## FMemoryUnfreezeContent::UnfreezeObject

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 98 · function

```
uint32 FMemoryUnfreezeContent::UnfreezeObject(const void * Object,const FTypeLayoutDesc & TypeDesc,void * OutDst) const
```

Возвращает результат TypeDesc.UnfrozenCopyFunc с аргументами *this, Object, TypeDesc, OutDst. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает TypeDesc.UnfrozenCopyFunc(*this, Object, TypeDesc, OutDst)
```

<a id="sym-1230101"></a>

## FMemoryUnfreezeContent::UnfreezeObject

Source/Runtime/Core/Public/Serialization/MemoryImageWriter.h, строка 104 · function

```
uint32 FMemoryUnfreezeContent::UnfreezeObject(const T & Object,void * OutDst) const
```

AST · строки 104–108

```
106 Объявляет — const FTypeLayoutDesc& TypeDesc = GetTypeLayoutDesc(TryGetPrevPointerTable(), Object);
107 Возвращает UnfreezeObject(&Object, TypeDesc, OutDst)
```

<a id="sym-1230102"></a>

## StaticGetTypeLayoutDesc

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 48 · prototype

```
const FTypeLayoutDesc & StaticGetTypeLayoutDesc()
```

[Разбор связанной реализации](symbols-1231.md#sym-1230193)

<a id="sym-1230103"></a>

## FMemoryToStringContext::AppendIndent

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 52 · prototype

```
void FMemoryToStringContext::AppendIndent()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202837)

<a id="sym-1230104"></a>

## FMemoryToStringContext::AppendNullptr

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 53 · prototype

```
void FMemoryToStringContext::AppendNullptr()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202834)

<a id="sym-1230105"></a>

## FMemoryToStringContext::AppendUnfrozenPointer

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 54 · prototype

```
void FMemoryToStringContext::AppendUnfrozenPointer(const FTypeLayoutDesc & StaticTypeDesc)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202835)

<a id="sym-1230106"></a>

## FMemoryToStringContext::AppendFrozenPointer

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 55 · prototype

```
void FMemoryToStringContext::AppendFrozenPointer(const FTypeLayoutDesc & StaticTypeDesc,int32 FrozenTypeIndex)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202836)

<a id="sym-1230107"></a>

## FMemoryToStringContext::TryGetPrevPointerTable

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 57 · function

```
const FPointerTableBase * FMemoryToStringContext::TryGetPrevPointerTable() const
```

AST · строки 57–57

```
57 Возвращает PrevPointerTable
```

<a id="sym-1230108"></a>

## ETypeLayoutInterface::HasVTable

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 73 · function

```
bool ETypeLayoutInterface::HasVTable(Type InType)
```

Результат определяет оператор != для левого операнда InType и правого операнда NonVirtual.

AST · строки 73–73

```
73 Возвращает InType != NonVirtual
```

<a id="sym-1230109"></a>

## EFieldLayoutFlags::MakeFlags

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 87 · function

```
UE_FORCEINLINE_HINT Type EFieldLayoutFlags::MakeFlags(uint32 Flags=None)
```

AST · строки 87–87

```
87 Возвращает (Type)Flags
```

<a id="sym-1230110"></a>

## EFieldLayoutFlags::MakeFlagsEditorOnly

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 88 · function

```
UE_FORCEINLINE_HINT Type EFieldLayoutFlags::MakeFlagsEditorOnly(uint32 Flags=None)
```

AST · строки 88–88

```
88 Возвращает (Type)(WithEditorOnly | Flags)
```

<a id="sym-1230111"></a>

## EFieldLayoutFlags::MakeFlagsRayTracing

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 89 · function

```
UE_FORCEINLINE_HINT Type EFieldLayoutFlags::MakeFlagsRayTracing(uint32 Flags=None)
```

AST · строки 89–89

```
89 Возвращает (Type)(WithRayTracing | Flags)
```

<a id="sym-1230112"></a>

## FTypeLayoutDesc::GetInvalidTypeLayout

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 117 · prototype

```
const FTypeLayoutDesc & FTypeLayoutDesc::GetInvalidTypeLayout()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202817)

<a id="sym-1230113"></a>

## FTypeLayoutDesc::Initialize

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 119 · prototype

```
void FTypeLayoutDesc::Initialize(FTypeLayoutDesc & TypeDesc)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202818)

<a id="sym-1230114"></a>

## FTypeLayoutDesc::Register

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 120 · prototype

```
void FTypeLayoutDesc::Register(FTypeLayoutDesc & TypeDesc)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202819)

<a id="sym-1230115"></a>

## FTypeLayoutDesc::Find

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 121 · prototype

```
const FTypeLayoutDesc * FTypeLayoutDesc::Find(uint64 NameHash)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202820)

<a id="sym-1230116"></a>

## FTypeLayoutDesc::GetOffsetToBase

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 123 · prototype

```
uint32 FTypeLayoutDesc::GetOffsetToBase(const FTypeLayoutDesc & BaseTypeDesc) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202823)

<a id="sym-1230117"></a>

## FTypeLayoutDesc::IsDerivedFrom

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 124 · prototype

```
bool FTypeLayoutDesc::IsDerivedFrom(const FTypeLayoutDesc & BaseTypeDesc) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202824)

<a id="sym-1230118"></a>

## operator ==

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 148 · function

```
bool operator ==(const FTypeLayoutDesc & Lhs,const FTypeLayoutDesc & Rhs)
```

AST · строки 148–148

```
148 Возвращает &Lhs == &Rhs
```

<a id="sym-1230119"></a>

## operator !=

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 149 · function

```
bool operator !=(const FTypeLayoutDesc & Lhs,const FTypeLayoutDesc & Rhs)
```

AST · строки 149–149

```
149 Возвращает &Lhs != &Rhs
```

<a id="sym-1230120"></a>

## FRegisterTypeLayoutDesc::FRegisterTypeLayoutDesc

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 154 · prototype

```
FRegisterTypeLayoutDesc::FRegisterTypeLayoutDesc(FTypeLayoutDesc & TypeDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1230121"></a>

## FRegisterTypeLayoutDesc::FRegisterTypeLayoutDesc

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 155 · prototype

```
FRegisterTypeLayoutDesc::FRegisterTypeLayoutDesc(const TCHAR * Name,FTypeLayoutDesc & TypeDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1230122"></a>

## GetBaseOffset

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 159 · function

```
uint32 GetBaseOffset()
```

AST · строки 159–164

```
161 Объявляет — alignas(T) char Dummy[sizeof(T)];
162 Объявляет — T* Derived = reinterpret_cast<T*>(Dummy);
163 Возвращает (uint32)((uint64)static_cast<Base*>(Derived) - (uint64)Derived)
```

<a id="sym-1230123"></a>

## CProvidesDefaultUObject::Requires

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 174 · prototype

```
decltype(T::StaticClass ()->GetDefaultObject ()) CProvidesDefaultUObject::Requires(const T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1230124"></a>

## GetDefault

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 178 · prototype

```
const T * GetDefault()
```

Реализация для этой записи пока не установлена.

<a id="sym-1230125"></a>

## InternalGetDefaultObject

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 187 · function

```
const T * InternalGetDefaultObject()
```

AST · строки 187–198

```
189 Если (THasCustomDefaultObject<T>::Value)
191   Возвращает GetDefault<T>()
193 Иначе
195   Объявляет — static const T Default;
196   Возвращает &Default
```

<a id="sym-1230126"></a>

## TGetDefaultObjectHelper::UE_STATIC_ONLY

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 203 · prototype

```
TGetDefaultObjectHelper::UE_STATIC_ONLY(TGetDefaultObjectHelper)
```

[Одноимённые определения макроса](macros.md#macro-1985)

<a id="sym-1230127"></a>

## TGetDefaultObjectHelper::Do

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 204 · function

```
const void * TGetDefaultObjectHelper::Do()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 204–204

```
204 Возвращает nullptr
```

<a id="sym-1230128"></a>

## TGetDefaultObjectHelper::UE_STATIC_ONLY

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 210 · prototype

```
TGetDefaultObjectHelper::UE_STATIC_ONLY(TGetDefaultObjectHelper)
```

[Одноимённые определения макроса](macros.md#macro-1985)

<a id="sym-1230129"></a>

## TGetDefaultObjectHelper::Do

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 211 · function

```
const void * TGetDefaultObjectHelper::Do()
```

AST · строки 211–211

```
211 Возвращает reinterpret_cast<const void*>(InternalGetDefaultObject<T>())
```

<a id="sym-1230130"></a>

## TValidateInterfaceHelper::UE_STATIC_ONLY

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 220 · prototype

```
TValidateInterfaceHelper::UE_STATIC_ONLY(TValidateInterfaceHelper)
```

[Одноимённые определения макроса](macros.md#macro-1985)

<a id="sym-1230131"></a>

## TValidateInterfaceHelper::UE_STATIC_ONLY

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 226 · prototype

```
TValidateInterfaceHelper::UE_STATIC_ONLY(TValidateInterfaceHelper)
```

[Одноимённые определения макроса](macros.md#macro-1985)

<a id="sym-1230132"></a>

## TValidateInterfaceHelper::UE_STATIC_ONLY

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 232 · prototype

```
TValidateInterfaceHelper::UE_STATIC_ONLY(TValidateInterfaceHelper)
```

[Одноимённые определения макроса](macros.md#macro-1985)

<a id="sym-1230133"></a>

## Freeze::DefaultWriteMemoryImageField

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 238 · prototype

```
void Freeze::DefaultWriteMemoryImageField(FMemoryImageWriter & Writer,const void * Object,const void * FieldObject,const FTypeLayoutDesc & TypeDesc,const FTypeLayoutDesc & DerivedTypeDesc)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202828)

<a id="sym-1230134"></a>

## Freeze::DefaultWriteMemoryImage

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 239 · prototype

```
void Freeze::DefaultWriteMemoryImage(FMemoryImageWriter & Writer,const void * Object,const FTypeLayoutDesc & TypeDesc,const FTypeLayoutDesc & DerivedTypeDesc)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202829)

<a id="sym-1230135"></a>

## Freeze::DefaultUnfrozenCopy

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 240 · prototype

```
uint32 Freeze::DefaultUnfrozenCopy(const FMemoryUnfreezeContent & Context,const void * Object,const FTypeLayoutDesc & TypeDesc,void * OutDst)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202864)

<a id="sym-1230136"></a>

## Freeze::DefaultAppendHash

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 241 · prototype

```
uint32 Freeze::DefaultAppendHash(const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202832)

<a id="sym-1230137"></a>

## Freeze::DefaultGetTargetAlignment

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 242 · prototype

```
uint32 Freeze::DefaultGetTargetAlignment(const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202833)

<a id="sym-1230138"></a>

## Freeze::DefaultToString

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 243 · prototype

```
void Freeze::DefaultToString(const void * Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202838)

<a id="sym-1230139"></a>

## Freeze::AppendHashForNameAndSize

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 244 · prototype

```
uint32 Freeze::AppendHashForNameAndSize(const TCHAR * Name,uint32 Size,FSHA1 & Hasher)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202831)

<a id="sym-1230140"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 245 · prototype

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const void * Object,uint32 Size)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202865)

<a id="sym-1230141"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 246 · prototype

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,void *,const FTypeLayoutDesc &)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202866)

<a id="sym-1230142"></a>

## Freeze::DestroyObject

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 253 · function

```
void Freeze::DestroyObject(T * Object,const FPointerTableBase * PtrTable,bool bIsFrozen)
```

AST · строки 253–262

```
256 Если (!bIsFrozen)
258   Вызывает Object->~T()
261 Вызывает FMemory::Memset(Object, 0xfe, sizeof(T))
```

<a id="sym-1230143"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 265 · function

```
UE_FORCEINLINE_HINT void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const T & Object,const FTypeLayoutDesc & TypeDesc)
```

AST · строки 265–268

```
267 Вызывает IntrinsicWriteMemoryImage(Writer, &Object, sizeof(T))
```

<a id="sym-1230144"></a>

## Freeze::IntrinsicUnfrozenCopy

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 271 · function

```
uint32 Freeze::IntrinsicUnfrozenCopy(const FMemoryUnfreezeContent & Context,const T & Object,void * OutDst)
```

AST · строки 271–275

```
273 Операция — new(OutDst) T(Object)
274 Возвращает sizeof(T)
```

<a id="sym-1230145"></a>

## Freeze::IntrinsicAppendHash

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 278 · function

```
UE_FORCEINLINE_HINT uint32 Freeze::IntrinsicAppendHash(const T * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

Возвращает результат DefaultAppendHash с аргументами TypeDesc, LayoutParams, Hasher. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает DefaultAppendHash(TypeDesc, LayoutParams, Hasher)
```

<a id="sym-1230146"></a>

## Freeze::IntrinsicGetTargetAlignment

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 284 · function

```
UE_FORCEINLINE_HINT uint32 Freeze::IntrinsicGetTargetAlignment(const T * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams)
```

AST · строки 284–287

```
286 Возвращает TypeDesc.Alignment
```

<a id="sym-1230147"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 290 · function

```
void Freeze::IntrinsicToString(const T & Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

Передаёт управление DefaultToString с аргументами &Object, TypeDesc, LayoutParams, OutContext. Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает DefaultToString(&Object, TypeDesc, LayoutParams, OutContext)
```

<a id="sym-1230148"></a>

## Freeze::IntrinsicAppendHash

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 295 · prototype

```
uint32 Freeze::IntrinsicAppendHash(void * const * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202839)

<a id="sym-1230149"></a>

## Freeze::IntrinsicGetTargetAlignment

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 296 · prototype

```
uint32 Freeze::IntrinsicGetTargetAlignment(void * const * DummyObject,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202840)

<a id="sym-1230150"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 298 · prototype

```
void Freeze::IntrinsicToString(char Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202841)

<a id="sym-1230151"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 299 · prototype

```
void Freeze::IntrinsicToString(short Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202842)

<a id="sym-1230152"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 300 · prototype

```
void Freeze::IntrinsicToString(int Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202843)

<a id="sym-1230153"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 301 · prototype

```
void Freeze::IntrinsicToString(int8 Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202844)

<a id="sym-1230154"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 302 · prototype

```
void Freeze::IntrinsicToString(long Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202845)

<a id="sym-1230155"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 303 · prototype

```
void Freeze::IntrinsicToString(long long Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202846)

<a id="sym-1230156"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 304 · prototype

```
void Freeze::IntrinsicToString(unsigned char Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202847)

<a id="sym-1230157"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 305 · prototype

```
void Freeze::IntrinsicToString(unsigned short Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202848)

<a id="sym-1230158"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 306 · prototype

```
void Freeze::IntrinsicToString(unsigned int Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202849)

<a id="sym-1230159"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 307 · prototype

```
void Freeze::IntrinsicToString(unsigned long Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202850)

<a id="sym-1230160"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 308 · prototype

```
void Freeze::IntrinsicToString(unsigned long long Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202851)

<a id="sym-1230161"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 309 · prototype

```
void Freeze::IntrinsicToString(float Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202852)

<a id="sym-1230162"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 310 · prototype

```
void Freeze::IntrinsicToString(double Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202853)

<a id="sym-1230163"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 311 · prototype

```
void Freeze::IntrinsicToString(wchar_t Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202854)

<a id="sym-1230164"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 312 · prototype

```
void Freeze::IntrinsicToString(char16_t Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202855)

<a id="sym-1230165"></a>

## Freeze::IntrinsicToString

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 313 · prototype

```
void Freeze::IntrinsicToString(void * Object,const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FMemoryToStringContext & OutContext)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202856)

<a id="sym-1230166"></a>

## Freeze::ExtractBitFieldValue

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 316 · prototype

```
void Freeze::ExtractBitFieldValue(const void * Value,uint32 SrcBitOffset,uint32 DestBitOffset,uint32 NumBits,uint64 & InOutValue)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202825)

Комментарий исходника

```
helper functions
```

<a id="sym-1230167"></a>

## Freeze::IncludeField

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 317 · prototype

```
bool Freeze::IncludeField(const FFieldLayoutDesc * FieldDesc,const FPlatformTypeLayoutParameters & LayoutParams)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202826)

<a id="sym-1230168"></a>

## Freeze::GetTargetAlignment

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 318 · prototype

```
uint32 Freeze::GetTargetAlignment(const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202827)

<a id="sym-1230169"></a>

## Freeze::AppendHash

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 320 · prototype

```
uint32 Freeze::AppendHash(const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202859)

<a id="sym-1230170"></a>

## Freeze::AppendHashPair

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 321 · prototype

```
uint32 Freeze::AppendHashPair(const FTypeLayoutDesc & KeyTypeDesc,const FTypeLayoutDesc & ValueTypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHA1 & Hasher)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202860)

<a id="sym-1230171"></a>

## Freeze::HashLayout

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 322 · prototype

```
uint32 Freeze::HashLayout(const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams,FSHAHash & OutHash)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202861)

<a id="sym-1230172"></a>

## Freeze::HashLayouts

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 323 · prototype

```
uint32 Freeze::HashLayouts(const TArray<const FTypeLayoutDesc * > & TypeLayouts,const FPlatformTypeLayoutParameters & LayoutParams,FSHAHash & OutHash)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202863)

<a id="sym-1230173"></a>

## Freeze::HashLayout

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 324 · prototype

```
FSHAHash Freeze::HashLayout(const FTypeLayoutDesc & TypeDesc,const FPlatformTypeLayoutParameters & LayoutParams)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202862)

<a id="sym-1230174"></a>

## TGetFreezeImageHelper::Do

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 336 · function

```
UE_FORCEINLINE_HINT FTypeLayoutDesc::FWriteFrozenMemoryImageFunc * TGetFreezeImageHelper::Do()
```

Применяет унарный оператор & к Freeze::DefaultWriteMemoryImage и возвращает результат.

Границы Ctags · строки 336–336

```
336 Возвращает &Freeze::DefaultWriteMemoryImage
```

<a id="sym-1230175"></a>

## TGetFreezeImageFieldHelper::Do

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 342 · function

```
UE_FORCEINLINE_HINT FFieldLayoutDesc::FWriteFrozenMemoryImageFunc * TGetFreezeImageFieldHelper::Do()
```

Применяет унарный оператор & к Freeze::DefaultWriteMemoryImageField и возвращает результат.

Границы Ctags · строки 342–342

```
342 Возвращает &Freeze::DefaultWriteMemoryImageField
```

<a id="sym-1230176"></a>

## InternalInitializeBaseHelper

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 346 · function

```
void InternalInitializeBaseHelper(FTypeLayoutDesc & TypeDesc)
```

AST · строки 346–360

```
348 Объявляет — alignas(FFieldLayoutDesc) static uint8 FieldBuffer[sizeof(FFieldLayoutDesc)] = { 0 };
349 Объявляет — FFieldLayoutDesc& FieldDesc = *(FFieldLayoutDesc*)FieldBuffer;
350 Записывает в FieldDesc.Name значение TEXT("BASE")
351 Записывает в FieldDesc.UFieldNameLength значение 4
352 Записывает в FieldDesc.Type значение &StaticGetTypeLayoutDesc<BaseType>()
353 Записывает в FieldDesc.WriteFrozenMemoryImageFunc значение TGetFreezeImageFieldHelper<UE_REMOVE_OPTIONAL_PARENS(T)>::Do()
354 Записывает в FieldDesc.Offset значение GetBaseOffset<T, BaseType>()
355 Записывает в FieldDesc.NumArray значение 1u
356 Записывает в FieldDesc.Next значение TypeDesc.Fields
357 Записывает в TypeDesc.Fields значение &FieldDesc
358 Операция — ++TypeDesc.NumBases
359 Если (ETypeLayoutInterface::HasVTable(FieldDesc.Type->Interface))
359   Операция — ++TypeDesc.NumVirtualBases
```

<a id="sym-1230177"></a>

## InternalInitializeBasesHelper

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 363 · function

```
UE_FORCEINLINE_HINT void InternalInitializeBasesHelper(FTypeLayoutDesc & TypeDesc)
```

AST · строки 363–363

```
363 Пустое тело функции.
```

<a id="sym-1230178"></a>

## InternalInitializeBasesHelper

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 366 · function

```
void InternalInitializeBasesHelper(FTypeLayoutDesc & TypeDesc)
```

AST · строки 366–370

```
368 Вызывает InternalInitializeBasesHelper<T, RemainingBaseTypes...>(TypeDesc)
369 Вызывает InternalInitializeBaseHelper<T, BaseType>(TypeDesc)
```

<a id="sym-1230179"></a>

## TGetBaseTypeHelper::UE_STATIC_ONLY

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 375 · prototype

```
TGetBaseTypeHelper::UE_STATIC_ONLY(TGetBaseTypeHelper)
```

[Одноимённые определения макроса](macros.md#macro-1985)

<a id="sym-1230180"></a>

## TGetBaseTypeHelper::Test

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 376 · prototype

```
InternalType::DerivedType TGetBaseTypeHelper::Test(const typename InternalType::DerivedType *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1230181"></a>

## TGetBaseTypeHelper::Test

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 377 · prototype

```
void TGetBaseTypeHelper::Test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1230182"></a>

## TInitializeBaseHelper::UE_STATIC_ONLY

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 385 · prototype

```
TInitializeBaseHelper::UE_STATIC_ONLY(TInitializeBaseHelper)
```

[Одноимённые определения макроса](macros.md#macro-1985)

<a id="sym-1230183"></a>

## TInitializeBaseHelper::Initialize

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 386 · function

```
void TInitializeBaseHelper::Initialize(FTypeLayoutDesc & TypeDesc)
```

AST · строки 386–386

```
386 Вызывает InternalInitializeBaseHelper<T, BaseType>(TypeDesc)
```

<a id="sym-1230184"></a>

## TInitializeBaseHelper::UE_STATIC_ONLY

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 392 · prototype

```
TInitializeBaseHelper::UE_STATIC_ONLY(TInitializeBaseHelper)
```

[Одноимённые определения макроса](macros.md#macro-1985)

<a id="sym-1230185"></a>

## TInitializeBaseHelper::Initialize

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 393 · function

```
UE_FORCEINLINE_HINT void TInitializeBaseHelper::Initialize(FTypeLayoutDesc & TypeDesc)
```

AST · строки 393–393

```
393 Пустое тело функции.
```

<a id="sym-1230186"></a>

## Freeze::FindFieldNameLength

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 399 · prototype

```
uint8 Freeze::FindFieldNameLength(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202933)

Комментарий исходника

```
Finds the length of the field name, omitting any _DEPRECATED suffix
```

<a id="sym-1230187"></a>

## CTypeLayout::Requires

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 624 · prototype

```
decltype(T::StaticGetTypeLayout ()) CTypeLayout::Requires(const T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1230188"></a>

## THasTypeLayout::UE_STATIC_ONLY

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 630 · prototype

```
THasTypeLayout::UE_STATIC_ONLY(THasTypeLayout)
```

[Одноимённые определения макроса](macros.md#macro-1985)

<a id="sym-1230189"></a>

## TStaticGetTypeLayoutHelper::UE_STATIC_ONLY

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 637 · prototype

```
TStaticGetTypeLayoutHelper::UE_STATIC_ONLY(TStaticGetTypeLayoutHelper)
```

[Одноимённые определения макроса](macros.md#macro-1985)

<a id="sym-1230190"></a>

## TStaticGetTypeLayoutHelper::Do

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 638 · function

```
const FTypeLayoutDesc & TStaticGetTypeLayoutHelper::Do()
```

Возвращает результат T::StaticGetTypeLayout без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 638–638

```
638 Возвращает T::StaticGetTypeLayout()
```

<a id="sym-1230191"></a>

## TGetTypeLayoutHelper::UE_STATIC_ONLY

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 644 · prototype

```
TGetTypeLayoutHelper::UE_STATIC_ONLY(TGetTypeLayoutHelper)
```

[Одноимённые определения макроса](macros.md#macro-1985)

<a id="sym-1230192"></a>

## TGetTypeLayoutHelper::Do

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 645 · function

```
const FTypeLayoutDesc & TGetTypeLayoutHelper::Do(const T & Object)
```

Возвращает результат Object.GetTypeLayout без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 645–645

```
645 Возвращает Object.GetTypeLayout()
```

<a id="sym-1230193"></a>

## StaticGetTypeLayoutDesc

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 649 · function

```
const FTypeLayoutDesc & StaticGetTypeLayoutDesc()
```

Границы Ctags · строки 649–649

```
649 Возвращает TStaticGetTypeLayoutHelper<T>::Do()
```

<a id="sym-1230194"></a>

## GetTypeLayoutDesc

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 652 · function

```
const FTypeLayoutDesc & GetTypeLayoutDesc(const FPointerTableBase *,const T & Object)
```

Границы Ctags · строки 652–652

```
652 Возвращает TGetTypeLayoutHelper<T>::Do(Object)
```

<a id="sym-1230195"></a>

## InternalDeleteObjectFromLayout

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 654 · prototype

```
void InternalDeleteObjectFromLayout(void * Object,const FTypeLayoutDesc & TypeDesc,const FPointerTableBase * PtrTable,bool bIsFrozen)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 661](symbols-1231.md#sym-1230196)

<a id="sym-1230196"></a>

## DeleteObjectFromLayout

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 657 · function

```
void DeleteObjectFromLayout(T * Object,const FPointerTableBase * PtrTable=nullptr,bool bIsFrozen=false)
```

AST · строки 657–662

```
659 Вызывает check(Object)
660 Объявляет — const FTypeLayoutDesc& TypeDesc = GetTypeLayoutDesc(PtrTable, *Object);
661 Вызывает InternalDeleteObjectFromLayout(Object, TypeDesc, PtrTable, bIsFrozen)
```

<a id="sym-1230197"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 775 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(char)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1230198"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 776 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(short)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1230199"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 777 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(int)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1230200"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 778 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(int8)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1230201"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 779 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(long)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1230202"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 780 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(long long)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1230203"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 781 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1230204"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 782 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(unsigned short)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1230205"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 783 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(unsigned int)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1230206"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 784 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(unsigned long)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1230207"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 785 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(unsigned long long)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1230208"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 786 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(bool)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1230209"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 787 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(float)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1230210"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 788 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(double)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1230211"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 789 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(wchar_t)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1230212"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 790 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(char16_t)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1230213"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 791 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(void *)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1230214"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 792 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(ETypeLayoutInterface::Type)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1230215"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 794 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FThreadSafeCounter)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1230216"></a>

## DECLARE_TEMPLATE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 795 · prototype

```
DECLARE_TEMPLATE_INTRINSIC_TYPE_LAYOUT(template<typename T>,TEnumAsByte<T>)
```

[Одноимённые определения макроса](macros.md#macro-370)

<a id="sym-1230217"></a>

## ALIAS_TEMPLATE_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 798 · prototype

```
ALIAS_TEMPLATE_TYPE_LAYOUT(template<typename T>,const T,T)
```

[Одноимённые определения макроса](macros.md#macro-19)

Комментарий исходника

```
Map 'const' types to non-const type
```

<a id="sym-1230218"></a>

## ALIAS_TEMPLATE_TYPE_LAYOUT

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 801 · prototype

```
ALIAS_TEMPLATE_TYPE_LAYOUT(template<typename T>,T *,void *)
```

[Одноимённые определения макроса](macros.md#macro-19)

Комментарий исходника

```
All raw pointer types map to void*, since they're all handled the same way
```

<a id="sym-1230219"></a>

## FPlatformTypeLayoutParameters::IsInitialized

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 818 · function

```
bool FPlatformTypeLayoutParameters::IsInitialized() const
```

AST · строки 818–818

```
818 Возвращает (Flags & Flag_Initialized) != 0u
```

<a id="sym-1230220"></a>

## FPlatformTypeLayoutParameters::Is32Bit

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 819 · function

```
bool FPlatformTypeLayoutParameters::Is32Bit() const
```

AST · строки 819–819

```
819 Возвращает (Flags & Flag_Is32Bit) != 0u
```

<a id="sym-1230221"></a>

## FPlatformTypeLayoutParameters::HasAlignBases

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 820 · function

```
bool FPlatformTypeLayoutParameters::HasAlignBases() const
```

AST · строки 820–820

```
820 Возвращает (Flags & Flag_AlignBases) != 0u
```

<a id="sym-1230222"></a>

## FPlatformTypeLayoutParameters::WithEditorOnly

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 821 · function

```
bool FPlatformTypeLayoutParameters::WithEditorOnly() const
```

AST · строки 821–821

```
821 Возвращает (Flags & Flag_WithEditorOnly) != 0u
```

<a id="sym-1230223"></a>

## FPlatformTypeLayoutParameters::WithCasePreservingFName

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 824 · function

```
bool FPlatformTypeLayoutParameters::WithCasePreservingFName() const
```

Возвращает результат WithEditorOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 824–824

```
824 Возвращает WithEditorOnly()
```

<a id="sym-1230224"></a>

## FPlatformTypeLayoutParameters::GetRawPointerSize

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 826 · function

```
uint32 FPlatformTypeLayoutParameters::GetRawPointerSize() const
```

AST · строки 826–826

```
826 Возвращает Is32Bit() ? sizeof(uint32) : sizeof(uint64)
```

<a id="sym-1230225"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 828 · function

```
FArchive & operator <<(FArchive & Ar,FPlatformTypeLayoutParameters & Ref)
```

Возвращает результат Ref.Serialize с аргументами Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 828–831

```
830 Возвращает Ref.Serialize(Ar)
```

<a id="sym-1230226"></a>

## operator ==

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 833 · function

```
bool operator ==(const FPlatformTypeLayoutParameters & Lhs,const FPlatformTypeLayoutParameters & Rhs)
```

AST · строки 833–836

```
835 Возвращает Lhs.Flags == Rhs.Flags && Lhs.MaxFieldAlignment == Rhs.MaxFieldAlignment
```

<a id="sym-1230227"></a>

## operator !=

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 838 · function

```
bool operator !=(const FPlatformTypeLayoutParameters & Lhs,const FPlatformTypeLayoutParameters & Rhs)
```

AST · строки 838–841

```
840 Возвращает !operator==(Lhs, Rhs)
```

<a id="sym-1230228"></a>

## FPlatformTypeLayoutParameters::IsCurrentPlatform

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 843 · prototype

```
bool FPlatformTypeLayoutParameters::IsCurrentPlatform() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202803)

<a id="sym-1230229"></a>

## FPlatformTypeLayoutParameters::InitializeForArchive

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 844 · prototype

```
void FPlatformTypeLayoutParameters::InitializeForArchive(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202804)

<a id="sym-1230230"></a>

## FPlatformTypeLayoutParameters::InitializeForPlatform

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 847 · prototype

```
void FPlatformTypeLayoutParameters::InitializeForPlatform(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202805)

Комментарий исходника

```
Initializes for the given platform, or for current platform if TargetPlatform is nullptr
```

<a id="sym-1230231"></a>

## FPlatformTypeLayoutParameters::InitializeForPlatform

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 849 · prototype

```
void FPlatformTypeLayoutParameters::InitializeForPlatform(const FString & PlatformName,bool bHasEditorOnlyData)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202806)

<a id="sym-1230232"></a>

## FPlatformTypeLayoutParameters::InitializeForCurrent

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 850 · prototype

```
void FPlatformTypeLayoutParameters::InitializeForCurrent()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202807)

<a id="sym-1230233"></a>

## FPlatformTypeLayoutParameters::InitializeForMSVC

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 851 · prototype

```
void FPlatformTypeLayoutParameters::InitializeForMSVC()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202808)

<a id="sym-1230234"></a>

## FPlatformTypeLayoutParameters::InitializeForClang

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 852 · prototype

```
void FPlatformTypeLayoutParameters::InitializeForClang()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202809)

<a id="sym-1230235"></a>

## FPlatformTypeLayoutParameters::Serialize

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 857 · prototype

```
FArchive & FPlatformTypeLayoutParameters::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202810)

Комментарий исходника

```
This is used for serializing into/from the DDC
```

<a id="sym-1230236"></a>

## FPlatformTypeLayoutParameters::AppendKeyString

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 864 · prototype

```
void FPlatformTypeLayoutParameters::AppendKeyString(FString & KeyString) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202811)

Комментарий исходника

```
Allow the layout parameters to modify the given DDC key string.
Since layout parameters are part of e.g. material shadermap ID, they should result in two different DDC entries for two different IDs,
even if binary layouts happen to be compatible.
```

<a id="sym-1230237"></a>

## FPlatformTypeLayoutParameters::Append

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 865 · prototype

```
void FPlatformTypeLayoutParameters::Append(FShaderKeyGenerator & KeyGen) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202812)

<a id="sym-1230238"></a>

## Append

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 869 · function

```
void Append(FShaderKeyGenerator & KeyGen,const FPlatformTypeLayoutParameters & Value)
```

Передаёт управление Value.Append с аргументами KeyGen. Сам вызов записан как отдельная инструкция.

AST · строки 869–872

```
871 Вызывает Value.Append(KeyGen)
```

<a id="sym-1230239"></a>

## FPlatformTypeLayoutParameters::Save

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 875 · prototype

```
void FPlatformTypeLayoutParameters::Save(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202813)

Комментарий исходника

```
Compact binary API with hidden friend operator<<
```

<a id="sym-1230240"></a>

## FPlatformTypeLayoutParameters::TryLoad

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 876 · prototype

```
bool FPlatformTypeLayoutParameters::TryLoad(FCbFieldView Field)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202814)

<a id="sym-1230241"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/MemoryLayout.h, строка 877 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FPlatformTypeLayoutParameters & Value)
```

Границы Ctags · строки 877–881

```
879 Вызывает Value.Save(Writer)
880 Возвращает Writer
```

<a id="sym-1230242"></a>

## FMemoryReader::GetArchiveName

Source/Runtime/Core/Public/Serialization/MemoryReader.h, строка 25 · function

```
FString FMemoryReader::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FMemoryReader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает TEXT("FMemoryReader")
```

<a id="sym-1230243"></a>

## FMemoryReader::TotalSize

Source/Runtime/Core/Public/Serialization/MemoryReader.h, строка 30 · function

```
int64 FMemoryReader::TotalSize()
```

AST · строки 30–33

```
32 Возвращает FMath::Min((int64)Bytes.Num(), LimitSize)
```

<a id="sym-1230244"></a>

## FMemoryReader::Serialize

Source/Runtime/Core/Public/Serialization/MemoryReader.h, строка 35 · function

```
void FMemoryReader::Serialize(void * Data,int64 Num)
```

AST · строки 35–50

```
37 Если (Num && !IsError())
40   Если (Offset + Num <= TotalSize())
42     Вызывает FMemory::Memcpy( Data, &Bytes[(int32)Offset], Num )
43     Обновляет Offset операцией += с Num
45   Иначе
47     Вызывает SetError()
```

<a id="sym-1230245"></a>

## FMemoryReader::FMemoryReader

Source/Runtime/Core/Public/Serialization/MemoryReader.h, строка 52 · function

```
FMemoryReader::FMemoryReader(const TArray<uint8> & InBytes,bool bIsPersistent=false)
```

AST · строки 52–58

```
53 Инициализирует — : Bytes (InBytes) , LimitSize(INT64_MAX)
56 Вызывает this->SetIsLoading(true)
57 Вызывает this->SetIsPersistent(bIsPersistent)
```

<a id="sym-1230246"></a>

## FMemoryReader::SetLimitSize

Source/Runtime/Core/Public/Serialization/MemoryReader.h, строка 61 · function

```
void FMemoryReader::SetLimitSize(int64 NewLimitSize)
```

Выполняет присваивание LimitSize из NewLimitSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в LimitSize значение NewLimitSize
```

<a id="sym-1230247"></a>

## FMemoryReaderView::GetArchiveName

Source/Runtime/Core/Public/Serialization/MemoryReader.h, строка 83 · function

```
FString FMemoryReaderView::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FMemoryReaderView". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает TEXT("FMemoryReaderView")
```

<a id="sym-1230248"></a>

## FMemoryReaderView::TotalSize

Source/Runtime/Core/Public/Serialization/MemoryReader.h, строка 88 · function

```
int64 FMemoryReaderView::TotalSize()
```

AST · строки 88–91

```
90 Возвращает FMath::Min(static_cast<int64>(Bytes.GetSize()), LimitSize)
```

<a id="sym-1230249"></a>

## FMemoryReaderView::Serialize

Source/Runtime/Core/Public/Serialization/MemoryReader.h, строка 93 · function

```
void FMemoryReaderView::Serialize(void * Data,int64 Num)
```

AST · строки 93–108

```
95 Если (Num && !IsError())
98   Если (Offset + Num <= TotalSize())
100     Вызывает FMutableMemoryView(Data, static_cast<uint64>(Num)).CopyFrom(Bytes.Mid(Offset, Num))
101     Обновляет Offset операцией += с Num
103   Иначе
105     Вызывает SetError()
```

<a id="sym-1230250"></a>

## FMemoryReaderView::FMemoryReaderView

Source/Runtime/Core/Public/Serialization/MemoryReader.h, строка 111 · function

```
FMemoryReaderView::FMemoryReaderView(TArrayView<InElementType,InSizeType> && InBytes,bool bIsPersistent=false)
```

AST · строки 111–114

```
112 Инициализирует — : FMemoryReaderView(InBytes, bIsPersistent)
113 Пустое тело функции.
```

<a id="sym-1230251"></a>

## FMemoryReaderView::FMemoryReaderView

Source/Runtime/Core/Public/Serialization/MemoryReader.h, строка 116 · function

```
FMemoryReaderView::FMemoryReaderView(FMemoryView InBytes,bool bIsPersistent=false)
```

AST · строки 116–122

```
117 Инициализирует — : Bytes(InBytes) , LimitSize(INT64_MAX)
120 Вызывает this->SetIsLoading(true)
121 Вызывает this->SetIsPersistent(bIsPersistent)
```

<a id="sym-1230252"></a>

## FMemoryReaderView::SetLimitSize

Source/Runtime/Core/Public/Serialization/MemoryReader.h, строка 125 · function

```
void FMemoryReaderView::SetLimitSize(int64 NewLimitSize)
```

Выполняет присваивание LimitSize из NewLimitSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–128

```
127 Записывает в LimitSize значение NewLimitSize
```

<a id="sym-1230253"></a>

## TMemoryWriterBase::TMemoryWriterBase

Source/Runtime/Core/Public/Serialization/MemoryWriter.h, строка 26 · function

```
TMemoryWriterBase::TMemoryWriterBase(TArray<uint8,ArrayAllocatorType> & InBytes,bool bIsPersistent=false,bool bSetOffset=false,const FName InArchiveName=NAME_None)
```

AST · строки 26–37

```
27 Инициализирует — : FMemoryArchive() , Bytes(InBytes) , ArchiveName(InArchiveName)
31 Вызывает this->SetIsSaving(true)
32 Вызывает this->SetIsPersistent(bIsPersistent)
33 Если (bSetOffset)
35   Записывает в Offset значение InBytes.Num()
```

<a id="sym-1230254"></a>

## TMemoryWriterBase::Serialize

Source/Runtime/Core/Public/Serialization/MemoryWriter.h, строка 39 · function

```
void TMemoryWriterBase::Serialize(void * Data,int64 Num)
```

AST с фрагментами · строки 39–64

```
41 Объявляет — const int64 NumBytesToAdd = Offset + Num - Bytes.Num();
42 Если ( NumBytesToAdd > 0 )
44   Объявляет — const int64 NewArrayCount = Bytes.Num() + NumBytesToAdd;
45   Если (IndexSize < 64)
47     Объявляет — constexpr IndexSizeType MaxValue = TNumericLimits<IndexSizeType>::Max();
48     Если (NewArrayCount >= MaxValue)
50       Вызывает UE_LOG(LogSerialization, Fatal, TEXT("TMemoryWriter with IndexSize=%d does not support data larger than %" INT64_FMT " bytes. Archive name: %s."), IndexSize, (int64)MaxValue, *ArchiveName.ToString())
54   Вызывает Bytes.AddUninitialized((IndexSizeType)NumBytesToAdd)
57 Вызывает check((Offset + Num) <= Bytes.Num())
59 Если ( Num )
61   Вызывает FMemory::Memcpy(&Bytes[(IndexSizeType)Offset], Data, Num)
62   Обновляет Offset операцией += с Num
```

<a id="sym-1230255"></a>

## TMemoryWriterBase::GetArchiveName

Source/Runtime/Core/Public/Serialization/MemoryWriter.h, строка 71 · function

```
FString TMemoryWriterBase::GetArchiveName() const
```

AST · строки 71–79

```
73 Если (ArchiveName != NAME_None)
75   Возвращает ArchiveName.ToString()
78 Возвращает FString::Printf(TEXT("FMemoryWriter%d"), IndexSize)
```

<a id="sym-1230256"></a>

## TMemoryWriterBase::TotalSize

Source/Runtime/Core/Public/Serialization/MemoryWriter.h, строка 81 · function

```
int64 TMemoryWriterBase::TotalSize()
```

Возвращает результат Bytes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает Bytes.Num()
```

<a id="sym-1230257"></a>

## FNameAsStringIndexProxyArchive::FNameAsStringIndexProxyArchive

Source/Runtime/Core/Public/Serialization/NameAsStringIndexProxyArchive.h, строка 29 · function

```
FNameAsStringIndexProxyArchive::FNameAsStringIndexProxyArchive(FArchive & InInnerArchive)
```

AST · строки 29–31

```
30 Инициализирует — : FArchiveProxy(InInnerArchive)
31 Пустое тело функции.
```

<a id="sym-1230258"></a>

## FNameAsStringIndexProxyArchive::operator <<

Source/Runtime/Core/Public/Serialization/NameAsStringIndexProxyArchive.h, строка 36 · prototype

```
FArchive & FNameAsStringIndexProxyArchive::operator <<(FName & N)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202934)

Комментарий исходника

```
Serialize the given FName as an FString or an index (if we encountered it again)
```

<a id="sym-1230259"></a>

## FNameAsStringProxyArchive::FNameAsStringProxyArchive

Source/Runtime/Core/Public/Serialization/NameAsStringProxyArchive.h, строка 18 · function

```
FNameAsStringProxyArchive::FNameAsStringProxyArchive(FArchive & InInnerArchive)
```

AST · строки 18–20

```
19 Инициализирует — : FArchiveProxy(InInnerArchive)
20 Пустое тело функции.
```

<a id="sym-1230260"></a>

## FNameAsStringProxyArchive::~FNameAsStringProxyArchive

Source/Runtime/Core/Public/Serialization/NameAsStringProxyArchive.h, строка 22 · prototype

```
FNameAsStringProxyArchive::~FNameAsStringProxyArchive()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202380)

<a id="sym-1230261"></a>

## FNameAsStringProxyArchive::operator <<

Source/Runtime/Core/Public/Serialization/NameAsStringProxyArchive.h, строка 24 · prototype

```
FArchive & FNameAsStringProxyArchive::operator <<(class FName & N)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202381)

<a id="sym-1230262"></a>

## IPackageWriter::~IPackageWriter

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 67 · prototype

```
IPackageWriter::~IPackageWriter()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1230263"></a>

## IPackageWriter::GetCapabilities

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 93 · function

```
FCapabilities IPackageWriter::GetCapabilities() const
```

Возвращает результат FCapabilities без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает FCapabilities()
```

<a id="sym-1230264"></a>

## IPackageWriter::BeginPackage

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 109 · prototype

```
void IPackageWriter::BeginPackage(const FBeginPackageInfo & Info)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230265"></a>

## IPackageWriter::CommitPackage

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 145 · prototype

```
void IPackageWriter::CommitPackage(FCommitPackageInfo && Info)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230266"></a>

## IPackageWriter::WritePackageData

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 162 · prototype

```
void IPackageWriter::WritePackageData(const FPackageInfo & Info,FLargeMemoryWriter & ExportsArchive,const TArray<FFileRegion> & FileRegions)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230267"></a>

## IPackageWriter::WriteBulkData

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 185 · prototype

```
void IPackageWriter::WriteBulkData(const FBulkDataInfo & Info,const FIoBuffer & BulkData,const TArray<FFileRegion> & FileRegions)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230268"></a>

## IPackageWriter::WriteAdditionalFile

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 197 · prototype

```
void IPackageWriter::WriteAdditionalFile(const FAdditionalFileInfo & Info,const FIoBuffer & FileData)
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230269"></a>

## IPackageWriter::WriteLinkerAdditionalData

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 206 · prototype

```
void IPackageWriter::WriteLinkerAdditionalData(const FLinkerAdditionalDataInfo & Info,const FIoBuffer & Data,const TArray<FFileRegion> & FileRegions)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230270"></a>

## IPackageWriter::GetExportsFooterSize

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 209 · function

```
int64 IPackageWriter::GetExportsFooterSize()
```

AST · строки 209–212

```
211 Возвращает 0
```

<a id="sym-1230271"></a>

## IPackageWriter::WritePackageTrailer

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 220 · prototype

```
void IPackageWriter::WritePackageTrailer(const FPackageTrailerInfo & Info,const FIoBuffer & Data)
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230272"></a>

## IPackageWriter::CreateLinkerArchive

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 223 · prototype

```
TUniquePtr<FLargeMemoryWriter> IPackageWriter::CreateLinkerArchive(FName PackageName,UObject * Asset,uint16 MultiOutputIndex)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230273"></a>

## IPackageWriter::CreateLinkerExportsArchive

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 226 · prototype

```
TUniquePtr<FLargeMemoryWriter> IPackageWriter::CreateLinkerExportsArchive(FName PackageName,UObject * Asset,uint16 MultiOutputIndex)
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230274"></a>

## IPackageWriter::RegisterDeterminismHelper

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 232 · function

```
void IPackageWriter::RegisterDeterminismHelper(UObject * SourceObject,const TRefCountPtr<UE::Cook::IDeterminismHelper> & DeterminismHelper)
```

AST · строки 232–235

```
234 Пустое тело функции.
```

<a id="sym-1230275"></a>

## IPackageWriter::IsPreSaveCompleted

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 238 · function

```
bool IPackageWriter::IsPreSaveCompleted() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 238–241

```
240 Возвращает false
```

<a id="sym-1230276"></a>

## IPackageWriter::AsCookedPackageWriter

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 244 · function

```
ICookedPackageWriter * IPackageWriter::AsCookedPackageWriter()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 244–247

```
246 Возвращает nullptr
```

<a id="sym-1230277"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 250 · prototype

```
ENUM_CLASS_FLAGS(IPackageWriter::EWriteOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1230278"></a>

## UE::PackageWriter::Private::ICookerInterface::CookerBeginCacheForCookedPlatformData

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 318 · prototype

```
EPackageWriterResult UE::PackageWriter::Private::ICookerInterface::CookerBeginCacheForCookedPlatformData(FBeginCacheForCookedPlatformDataInfo & Info)
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230279"></a>

## UE::PackageWriter::Private::ICookerInterface::RegisterDeterminismHelper

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 319 · prototype

```
void UE::PackageWriter::Private::ICookerInterface::RegisterDeterminismHelper(ICookedPackageWriter * PackageWriter,UObject * SourceObject,const TRefCountPtr<UE::Cook::IDeterminismHelper> & DeterminismHelper)
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230280"></a>

## UE::PackageWriter::Private::ICookerInterface::IsDeterminismDebug

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 321 · prototype

```
bool UE::PackageWriter::Private::ICookerInterface::IsDeterminismDebug() const
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230281"></a>

## UE::PackageWriter::Private::ICookerInterface::WriteFileOnCookDirector

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 322 · prototype

```
void UE::PackageWriter::Private::ICookerInterface::WriteFileOnCookDirector(const FWriteFileData & FileData,FMD5 & AccumulatedHash,const TRefCountPtr<FPackageHashes> & PackageHashes,IPackageWriter::EWriteOptions WriteOptions)
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230282"></a>

## UE::PackageWriter::Private::ICookerInterface::GetCookSandbox

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 324 · prototype

```
UE::Cook::ICookSandbox * UE::PackageWriter::Private::ICookerInterface::GetCookSandbox()
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230283"></a>

## UE::PackageWriter::Private::ICookerInterface::~ICookerInterface

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 327 · prototype

```
UE::PackageWriter::Private::ICookerInterface::~ICookerInterface()
```

Явное объявление · строки 327–327

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1230284"></a>

## ICookedPackageWriter::~ICookedPackageWriter

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 336 · prototype

```
ICookedPackageWriter::~ICookedPackageWriter()
```

Явное объявление · строки 336–336

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1230285"></a>

## ICookedPackageWriter::SetCooker

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 342 · prototype

```
void ICookedPackageWriter::SetCooker(UE::PackageWriter::Private::ICookerInterface * CookerInterface)
```

Явное объявление · строки 342–342

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230286"></a>

## ICookedPackageWriter::GetCookCapabilities

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 377 · function

```
FCookCapabilities ICookedPackageWriter::GetCookCapabilities() const
```

Возвращает результат FCookCapabilities без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает FCookCapabilities()
```

<a id="sym-1230287"></a>

## ICookedPackageWriter::GetPreviousCookTime

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 383 · function

```
FDateTime ICookedPackageWriter::GetPreviousCookTime() const
```

Возвращает результат FDateTime::MaxValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–386

```
385 Возвращает FDateTime::MaxValue()
```

<a id="sym-1230288"></a>

## ICookedPackageWriter::AsCookedPackageWriter

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 388 · function

```
ICookedPackageWriter * ICookedPackageWriter::AsCookedPackageWriter()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 388–391

```
390 Возвращает this
```

<a id="sym-1230289"></a>

## ICookedPackageWriter::Initialize

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 417 · prototype

```
void ICookedPackageWriter::Initialize(const FCookInfo & Info)
```

Явное объявление · строки 417–417

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230290"></a>

## ICookedPackageWriter::BeginCook

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 424 · prototype

```
void ICookedPackageWriter::BeginCook(const FCookInfo & Info)
```

Явное объявление · строки 424–424

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230291"></a>

## ICookedPackageWriter::EndCook

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 428 · prototype

```
void ICookedPackageWriter::EndCook(const FCookInfo & Info)
```

Явное объявление · строки 428–428

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230292"></a>

## ICookedPackageWriter::PopulateOplog

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 434 · prototype

```
void ICookedPackageWriter::PopulateOplog(const FAssetRegistryState & PreviousState,int32 & OutNumPackagesInOplog)
```

Явное объявление · строки 434–434

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230293"></a>

## ICookedPackageWriter::UpdateLastReferenceDateAndPruneStaleOps

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 443 · prototype

```
void ICookedPackageWriter::UpdateLastReferenceDateAndPruneStaleOps(UE::Cook::Artifact::FUpdateOplogPackagesContext & OplogContext)
```

Явное объявление · строки 443–443

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230294"></a>

## ICookedPackageWriter::GetOplogPackageNames

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 450 · prototype

```
TArray<FName> ICookedPackageWriter::GetOplogPackageNames()
```

Явное объявление · строки 450–450

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230295"></a>

## ICookedPackageWriter::GetOplogAttachment

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 455 · prototype

```
FCbObject ICookedPackageWriter::GetOplogAttachment(FName PackageName,FUtf8StringView AttachmentKey)
```

Явное объявление · строки 455–455

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230296"></a>

## ICookedPackageWriter::GetOplogAttachments

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 461 · prototype

```
void ICookedPackageWriter::GetOplogAttachments(TArrayView<FName> PackageNames,TArrayView<FUtf8StringView> AttachmentKeys,TUniqueFunction<void (FName PackageName,FUtf8StringView AttachmentKey,FCbObject && Attachment)> && Callback)
```

Явное объявление · строки 461–461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230297"></a>

## ICookedPackageWriter::GetBaseGameOplogAttachments

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 471 · prototype

```
void ICookedPackageWriter::GetBaseGameOplogAttachments(TArrayView<FName> PackageNames,TArrayView<FUtf8StringView> AttachmentKeys,TUniqueFunction<void (FName PackageName,FUtf8StringView AttachmentKey,FCbObject && Attachment)> && Callback)
```

Явное объявление · строки 471–471

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230298"></a>

## ICookedPackageWriter::GetCommitStatus

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 479 · prototype

```
ECommitStatus ICookedPackageWriter::GetCommitStatus(FName PackageName)
```

Явное объявление · строки 479–479

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230299"></a>

## ICookedPackageWriter::RemoveCookedPackages

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 484 · prototype

```
void ICookedPackageWriter::RemoveCookedPackages(TArrayView<const FName> PackageNamesToRemove)
```

Явное объявление · строки 484–484

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230300"></a>

## ICookedPackageWriter::RemoveCookedPackages

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 489 · prototype

```
void ICookedPackageWriter::RemoveCookedPackages()
```

Явное объявление · строки 489–489

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230301"></a>

## ICookedPackageWriter::UpdatePackageModifiedStatus

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 502 · function

```
void ICookedPackageWriter::UpdatePackageModifiedStatus(FUpdatePackageModifiedStatusContext & Context)
```

AST · строки 502–504

```
503 Пустое тело функции.
```

<a id="sym-1230302"></a>

## ICookedPackageWriter::FDeleteByFree::operator ()

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 508 · function

```
void ICookedPackageWriter::FDeleteByFree::operator ()(void * Ptr) const
```

Передаёт управление FMemory::Free с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 508–511

```
510 Вызывает FMemory::Free(Ptr)
```

<a id="sym-1230303"></a>

## ICookedPackageWriter::GetPreviousCookedBytes

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 522 · function

```
bool ICookedPackageWriter::GetPreviousCookedBytes(const FPackageInfo & Info,FPreviousCookedBytesData & OutData)
```

AST · строки 522–527

```
525 Вызывает unimplemented()
526 Возвращает false
```

<a id="sym-1230304"></a>

## ICookedPackageWriter::CompleteExportsArchiveForDiff

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 529 · function

```
void ICookedPackageWriter::CompleteExportsArchiveForDiff(FPackageInfo & Info,FLargeMemoryWriter & ExportsArchive)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 529–533

```
532 Вызывает unimplemented()
```

<a id="sym-1230305"></a>

## ICookedPackageWriter::BeginCacheForCookedPlatformData

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 543 · function

```
EPackageWriterResult ICookedPackageWriter::BeginCacheForCookedPlatformData(FBeginCacheForCookedPlatformDataInfo & Info)
```

AST · строки 543–547

```
545 Вызывает unimplemented()
546 Возвращает EPackageWriterResult::Error
```

<a id="sym-1230306"></a>

## ICookedPackageWriter::UpdateSaveArguments

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 550 · function

```
void ICookedPackageWriter::UpdateSaveArguments(FSavePackageArgs & SaveArgs)
```

AST · строки 550–552

```
551 Пустое тело функции.
```

<a id="sym-1230307"></a>

## ICookedPackageWriter::IsAnotherSaveNeeded

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 554 · function

```
bool ICookedPackageWriter::IsAnotherSaveNeeded(FSavePackageResultStruct & PreviousResult,FSavePackageArgs & SaveArgs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 554–557

```
556 Возвращает false
```

<a id="sym-1230308"></a>

## ICookedPackageWriter::WriteMPCookMessageForPackage

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 564 · prototype

```
TFuture<FCbObject> ICookedPackageWriter::WriteMPCookMessageForPackage(FName PackageName)
```

Явное объявление · строки 564–564

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230309"></a>

## ICookedPackageWriter::TryReadMPCookMessageForPackage

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 567 · prototype

```
bool ICookedPackageWriter::TryReadMPCookMessageForPackage(FName PackageName,FCbObjectView Message)
```

Явное объявление · строки 567–567

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230310"></a>

## ICookedPackageWriter::AsPackageStoreWriter

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 570 · function

```
IPackageStoreWriter * ICookedPackageWriter::AsPackageStoreWriter()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 570–573

```
572 Возвращает nullptr
```

<a id="sym-1230311"></a>

## ICookedPackageWriter::GetPackageHashes

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 580 · prototype

```
TMap<FName,TRefCountPtr<FPackageHashes>> & ICookedPackageWriter::GetPackageHashes()
```

Явное объявление · строки 580–580

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230312"></a>

## ICookedPackageWriter::AppendOp

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 586 · function

```
void ICookedPackageWriter::AppendOp(FName KeyName,FCbObject Payload)
```

AST · строки 586–588

```
587 Пустое тело функции.
```

<a id="sym-1230313"></a>

## LexToString

Source/Runtime/Core/Public/Serialization/PackageWriter.h, строка 591 · function

```
const ANSICHAR * LexToString(IPackageWriter::FBulkDataInfo::EType Value)
```

AST · строки 591–610

```
593 Выбор ветви — switch (Value)
595   Ветка IPackageWriter::FBulkDataInfo::AppendToExports
596     Возвращает "AppendToExports"
597   Ветка IPackageWriter::FBulkDataInfo::BulkSegment
598     Возвращает "Standard"
599   Ветка IPackageWriter::FBulkDataInfo::Mmap
600     Возвращает "Mmap"
601   Ветка IPackageWriter::FBulkDataInfo::Optional
602     Возвращает "Optional"
603   Ветка IPackageWriter::FBulkDataInfo::NumTypes
604     Возвращает "NumTypes"
605   Ветка default
606     Вызывает checkNoEntry()
607     Возвращает "Unknown"
```

<a id="sym-1230314"></a>

## FShaderKeyGenerator::FShaderKeyGenerator

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 33 · prototype

```
FShaderKeyGenerator::FShaderKeyGenerator(TUniqueFunction<void (const void * Data,uint64 Size)> && InResultFunc)
```

[Разбор связанной реализации](symbols-1231.md#sym-1230338)

Комментарий исходника

```
Constructor that writes the appended data to a hash function.
```

<a id="sym-1230315"></a>

## FShaderKeyGenerator::FShaderKeyGenerator

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 35 · prototype

```
FShaderKeyGenerator::FShaderKeyGenerator(FString & InResultString)
```

[Разбор связанной реализации](symbols-1231.md#sym-1230339)

Комментарий исходника

```
Constructor that writes the appended data to a long human-readable debug string.
```

<a id="sym-1230316"></a>

## FShaderKeyGenerator::~FShaderKeyGenerator

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 36 · prototype

```
FShaderKeyGenerator::~FShaderKeyGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1230317"></a>

## FShaderKeyGenerator::IsBinary

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 42 · prototype

```
bool FShaderKeyGenerator::IsBinary() const
```

[Разбор связанной реализации](symbols-1231.md#sym-1230341)

Комментарий исходника

```
True iff the KeyGen is writing to a hash function. Writing to a hash function also implies that debugtext and
separators will be skipped in the output.
```

<a id="sym-1230318"></a>

## FShaderKeyGenerator::IsText

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 44 · prototype

```
bool FShaderKeyGenerator::IsText() const
```

[Разбор связанной реализации](symbols-1231.md#sym-1230342)

Комментарий исходника

```
True iff the KeyGen is writing to a human-readable debug string.
```

<a id="sym-1230319"></a>

## FShaderKeyGenerator::BinaryAppend

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 47 · prototype

```
void FShaderKeyGenerator::BinaryAppend(const void * Data,uint64 Size)
```

[Разбор связанной реализации](symbols-1231.md#sym-1230343)

Комментарий исходника

```
Must not be called unless IsBinary is true. Append data directly to the hash function.
```

<a id="sym-1230320"></a>

## FShaderKeyGenerator::TextGetResultString

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 49 · prototype

```
FString & FShaderKeyGenerator::TextGetResultString()
```

[Разбор связанной реализации](symbols-1231.md#sym-1230344)

Комментарий исходника

```
Must not be called unless IsText is true. Return a modifiable reference to the string being written.
```

<a id="sym-1230321"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 52 · prototype

```
void FShaderKeyGenerator::Append(FStringView Value)
```

[Разбор связанной реализации](symbols-1231.md#sym-1230345)

Комментарий исходника

```
Append arbitrary text to the output string or hash function.
```

<a id="sym-1230322"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 57 · prototype

```
void FShaderKeyGenerator::Append(const TCHAR * Value)
```

[Разбор связанной реализации](symbols-1231.md#sym-1230346)

Комментарий исходника

```
Append arbitrary text to the output string or hash function. Null-terminated character pointer.
Null pointer is a noop.
```

<a id="sym-1230323"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 59 · prototype

```
void FShaderKeyGenerator::Append(FName Value)
```

[Разбор связанной реализации](symbols-1231.md#sym-1230347)

Комментарий исходника

```
Convert the FName to text (case-sensitive) and append it to the output string or hash function.
```

<a id="sym-1230324"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 61 · prototype

```
void FShaderKeyGenerator::Append(int64 Value)
```

[Разбор связанной реализации](symbols-1231.md#sym-1230348)

Комментарий исходника

```
Appendf the integer to the output string or pass it as binary data to the hash function.
```

<a id="sym-1230325"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 63 · prototype

```
void FShaderKeyGenerator::Append(uint64 Value)
```

[Разбор связанной реализации](symbols-1231.md#sym-1230349)

Комментарий исходника

```
Appendf the integer to the output string or pass it as binary data to the hash function.
```

<a id="sym-1230326"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 65 · prototype

```
void FShaderKeyGenerator::Append(int32 Value)
```

[Разбор связанной реализации](symbols-1231.md#sym-1230350)

Комментарий исходника

```
Appendf the integer to the output string or pass it as binary data to the hash function.
```

<a id="sym-1230327"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 67 · prototype

```
void FShaderKeyGenerator::Append(uint32 Value)
```

[Разбор связанной реализации](symbols-1231.md#sym-1230351)

Комментарий исходника

```
Appendf the integer to the output string or pass it as binary data to the hash function.
```

<a id="sym-1230328"></a>

## FShaderKeyGenerator::AppendHex

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 69 · prototype

```
void FShaderKeyGenerator::AppendHex(uint32 Value)
```

[Разбор связанной реализации](symbols-1231.md#sym-1230352)

Комментарий исходника

```
Appendf the integer to the output string, using %X format, or pass it as binary data to the hash function.
```

<a id="sym-1230329"></a>

## FShaderKeyGenerator::AppendBoolInt

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 71 · prototype

```
void FShaderKeyGenerator::AppendBoolInt(bool Value)
```

[Разбор связанной реализации](symbols-1231.md#sym-1230353)

Комментарий исходника

```
Appendf 0 or 1 to the output string or pass a 0 or 1 uint8 the hash function.
```

<a id="sym-1230330"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 73 · prototype

```
void FShaderKeyGenerator::Append(const FBlake3Hash & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202935)

Комментарий исходника

```
Append Value to the output string (equivalent to LexToString) or pass it as binary data to the hash function.
```

<a id="sym-1230331"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 75 · prototype

```
void FShaderKeyGenerator::Append(const FGuid & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202936)

Комментарий исходника

```
Append Value to the output string (EGuidFormats::Digits) or pass it as binary data to the hash function.
```

<a id="sym-1230332"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 77 · prototype

```
void FShaderKeyGenerator::Append(const FSHAHash & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202937)

Комментарий исходника

```
Append Value to the output string (equivalent to LexToString) or pass it as binary data to the hash function.
```

<a id="sym-1230333"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 79 · prototype

```
void FShaderKeyGenerator::Append(const FShaderHash & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202938)

Комментарий исходника

```
Append Value to the output string (16-char hex) or pass it as binary data to the hash function.
```

<a id="sym-1230334"></a>

## FShaderKeyGenerator::AppendDebugText

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 82 · prototype

```
void FShaderKeyGenerator::AppendDebugText(FStringView Value)
```

[Разбор связанной реализации](symbols-1231.md#sym-1230354)

Комментарий исходника

```
Append arbitrary text to the output human-readable string. Noop if !IsText.
```

<a id="sym-1230335"></a>

## FShaderKeyGenerator::AppendSeparator

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 84 · prototype

```
void FShaderKeyGenerator::AppendSeparator()
```

[Разбор связанной реализации](symbols-1231.md#sym-1230355)

Комментарий исходника

```
Append the separator character '_' to the output human-readable string. Noop if !IsText.
```

<a id="sym-1230336"></a>

## Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 106 · prototype

```
void Append(FShaderKeyGenerator & KeyGen,TConstArrayView<T> Value)
```

[Разбор связанной реализации](symbols-1231.md#sym-1230357)

Комментарий исходника

```
Append an ArrayView of handled types to the KeyGen. Calls operator<<(KeyGen, TypeName) on each element.
```

<a id="sym-1230337"></a>

## Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 110 · prototype

```
void Append(FShaderKeyGenerator & KeyGen,const TArray<T> & Value)
```

[Разбор связанной реализации](symbols-1231.md#sym-1230356)

Комментарий исходника

```
Append an Array of handled types to the KeyGen.
```

<a id="sym-1230338"></a>

## FShaderKeyGenerator::FShaderKeyGenerator

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 127 · function

```
FShaderKeyGenerator::FShaderKeyGenerator(TUniqueFunction<void (const void * Data,uint64 Size)> && InResultFunc)
```

AST · строки 127–131

```
128 Инициализирует — : ResultFunc(MoveTemp(InResultFunc)) , OutputType(EOutputType::Binary)
130 Пустое тело функции.
```

<a id="sym-1230339"></a>

## FShaderKeyGenerator::FShaderKeyGenerator

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 133 · function

```
FShaderKeyGenerator::FShaderKeyGenerator(FString & InResultString)
```

AST · строки 133–137

```
134 Инициализирует — : ResultString(&InResultString) , OutputType(EOutputType::Text)
136 Пустое тело функции.
```

<a id="sym-1230340"></a>

## FShaderKeyGenerator::~FShaderKeyGenerator

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 140 · prototype

```
FShaderKeyGenerator::~FShaderKeyGenerator()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1230341"></a>

## FShaderKeyGenerator::IsBinary

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 142 · function

```
bool FShaderKeyGenerator::IsBinary() const
```

Результат определяет оператор == для левого операнда OutputType и правого операнда EOutputType::Binary.

AST · строки 142–145

```
144 Возвращает OutputType == EOutputType::Binary
```

<a id="sym-1230342"></a>

## FShaderKeyGenerator::IsText

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 147 · function

```
bool FShaderKeyGenerator::IsText() const
```

Результат определяет оператор == для левого операнда OutputType и правого операнда EOutputType::Text.

AST · строки 147–150

```
149 Возвращает OutputType == EOutputType::Text
```

<a id="sym-1230343"></a>

## FShaderKeyGenerator::BinaryAppend

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 152 · function

```
void FShaderKeyGenerator::BinaryAppend(const void * Data,uint64 Size)
```

AST · строки 152–156

```
154 Вызывает check(IsBinary())
155 Вызывает ResultFunc(Data, Size)
```

<a id="sym-1230344"></a>

## FShaderKeyGenerator::TextGetResultString

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 158 · function

```
FString & FShaderKeyGenerator::TextGetResultString()
```

Границы Ctags · строки 158–162

```
160 Вызывает check(IsText())
161 Возвращает *ResultString
```

<a id="sym-1230345"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 164 · function

```
void FShaderKeyGenerator::Append(FStringView Value)
```

AST · строки 164–177

```
166 Выбор ветви — switch (OutputType)
168   Ветка EOutputType::Text
169     Вызывает ResultString->Append(Value)
170     Завершает вызов без значения
171   Ветка EOutputType::Binary
172     Вызывает ResultFunc(Value.GetData(), Value.Len() * sizeof(Value.GetData()[0]))
173     Завершает вызов без значения
174   Ветка default
175     Вызывает checkNoEntry()
```

<a id="sym-1230346"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 179 · function

```
void FShaderKeyGenerator::Append(const TCHAR * Value)
```

AST · строки 179–182

```
181 Вызывает Append(FStringView(Value))
```

<a id="sym-1230347"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 184 · function

```
void FShaderKeyGenerator::Append(FName Value)
```

AST · строки 184–200

```
186 Выбор ветви — switch (OutputType)
188   Ветка EOutputType::Text
189     Вызывает Value.AppendString(*ResultString)
190     Завершает вызов без значения
191   Ветка EOutputType::Binary
193     Объявляет — TStringBuilder<FName::StringBufferSize> Builder(InPlace, Value);
194     Вызывает ResultFunc(Builder.GetData(), Builder.Len() * sizeof(Builder.GetData()[0]))
195     Завершает вызов без значения
197   Ветка default
198     Вызывает checkNoEntry()
```

<a id="sym-1230348"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 202 · function

```
void FShaderKeyGenerator::Append(int64 Value)
```

AST с фрагментами · строки 202–215

```
204 Выбор ветви — switch (OutputType)
206   Ветка EOutputType::Text
207     Вызывает ResultString->Appendf(TEXT("%" INT64_FMT), Value)
208     Завершает вызов без значения
209   Ветка EOutputType::Binary
210     Вызывает ResultFunc(&Value, sizeof(Value))
211     Завершает вызов без значения
212   Ветка default
213     Вызывает checkNoEntry()
```

<a id="sym-1230349"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 217 · function

```
void FShaderKeyGenerator::Append(uint64 Value)
```

AST с фрагментами · строки 217–230

```
219 Выбор ветви — switch (OutputType)
221   Ветка EOutputType::Text
222     Вызывает ResultString->Appendf(TEXT("%" UINT64_FMT), Value)
223     Завершает вызов без значения
224   Ветка EOutputType::Binary
225     Вызывает ResultFunc(&Value, sizeof(Value))
226     Завершает вызов без значения
227   Ветка default
228     Вызывает checkNoEntry()
```

<a id="sym-1230350"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 232 · function

```
void FShaderKeyGenerator::Append(int32 Value)
```

AST · строки 232–245

```
234 Выбор ветви — switch (OutputType)
236   Ветка EOutputType::Text
237     Вызывает ResultString->Appendf(TEXT("%d"), Value)
238     Завершает вызов без значения
239   Ветка EOutputType::Binary
240     Вызывает ResultFunc(&Value, sizeof(Value))
241     Завершает вызов без значения
242   Ветка default
243     Вызывает checkNoEntry()
```

<a id="sym-1230351"></a>

## FShaderKeyGenerator::Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 247 · function

```
void FShaderKeyGenerator::Append(uint32 Value)
```

AST · строки 247–260

```
249 Выбор ветви — switch (OutputType)
251   Ветка EOutputType::Text
252     Вызывает ResultString->Appendf(TEXT("%u"), Value)
253     Завершает вызов без значения
254   Ветка EOutputType::Binary
255     Вызывает ResultFunc(&Value, sizeof(Value))
256     Завершает вызов без значения
257   Ветка default
258     Вызывает checkNoEntry()
```

<a id="sym-1230352"></a>

## FShaderKeyGenerator::AppendHex

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 262 · function

```
void FShaderKeyGenerator::AppendHex(uint32 Value)
```

AST · строки 262–275

```
264 Выбор ветви — switch (OutputType)
266   Ветка EOutputType::Text
267     Вызывает ResultString->Appendf(TEXT("%X"), Value)
268     Завершает вызов без значения
269   Ветка EOutputType::Binary
270     Вызывает ResultFunc(&Value, sizeof(Value))
271     Завершает вызов без значения
272   Ветка default
273     Вызывает checkNoEntry()
```

<a id="sym-1230353"></a>

## FShaderKeyGenerator::AppendBoolInt

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 277 · function

```
void FShaderKeyGenerator::AppendBoolInt(bool Value)
```

AST · строки 277–293

```
279 Выбор ветви — switch (OutputType)
281   Ветка EOutputType::Text
282     Вызывает ResultString->AppendChar(Value ? '1' : '0')
283     Завершает вызов без значения
284   Ветка EOutputType::Binary
286     Объявляет — uint8 SizedValue = Value ? 1 : 0;
287     Вызывает ResultFunc(&SizedValue, sizeof(SizedValue))
288     Завершает вызов без значения
290   Ветка default
291     Вызывает checkNoEntry()
```

<a id="sym-1230354"></a>

## FShaderKeyGenerator::AppendDebugText

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 295 · function

```
void FShaderKeyGenerator::AppendDebugText(FStringView Value)
```

AST · строки 295–308

```
297 Выбор ветви — switch (OutputType)
299   Ветка EOutputType::Text
300     Вызывает ResultString->Append(Value)
301     Завершает вызов без значения
302   Ветка EOutputType::Binary
304     Завершает вызов без значения
305   Ветка default
306     Вызывает checkNoEntry()
```

<a id="sym-1230355"></a>

## FShaderKeyGenerator::AppendSeparator

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 310 · function

```
void FShaderKeyGenerator::AppendSeparator()
```

AST · строки 310–323

```
312 Выбор ветви — switch (OutputType)
314   Ветка EOutputType::Text
315     Вызывает ResultString->AppendChar('_')
316     Завершает вызов без значения
317   Ветка EOutputType::Binary
319     Завершает вызов без значения
320   Ветка default
321     Вызывает checkNoEntry()
```

<a id="sym-1230356"></a>

## Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 326 · function

```
void Append(FShaderKeyGenerator & KeyGen,const TArray<T> & Value)
```

AST · строки 326–329

```
328 Вызывает Append(KeyGen, TConstArrayView<T>(Value))
```

<a id="sym-1230357"></a>

## Append

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 332 · function

```
void Append(FShaderKeyGenerator & KeyGen,TConstArrayView<T> Value)
```

AST · строки 332–338

```
334 Перебор — for (const T& Element : Value)
336   Операция — KeyGen << Element
```

<a id="sym-1230358"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 363 · function

```
std::enable_if<IsFShaderKeyGeneratorKnownType<T>::value,FShaderKeyGenerator &>::type operator <<(FShaderKeyGenerator & KeyGen,const T & Value)
```

AST · строки 363–367

```
365 Вызывает KeyGen.Append(Value)
366 Возвращает KeyGen
```

<a id="sym-1230359"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/ShaderKeyGenerator.h, строка 372 · function

```
std::enable_if<!IsFShaderKeyGeneratorKnownType<T>::value,FShaderKeyGenerator &>::type operator <<(FShaderKeyGenerator & KeyGen,const T & Value)
```

AST · строки 372–376

```
374 Вызывает Append(KeyGen, Value)
375 Возвращает KeyGen
```

<a id="sym-1230360"></a>

## FStaticMemoryReader::GetArchiveName

Source/Runtime/Core/Public/Serialization/StaticMemoryReader.h, строка 23 · function

```
FString FStaticMemoryReader::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FStaticMemoryReader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает TEXT("FStaticMemoryReader")
```

<a id="sym-1230361"></a>

## FStaticMemoryReader::TotalSize

Source/Runtime/Core/Public/Serialization/StaticMemoryReader.h, строка 28 · function

```
int64 FStaticMemoryReader::TotalSize()
```

AST · строки 28–31

```
30 Возвращает NumBytes
```

<a id="sym-1230362"></a>

## FStaticMemoryReader::GetData

Source/Runtime/Core/Public/Serialization/StaticMemoryReader.h, строка 34 · function

```
const uint8 * FStaticMemoryReader::GetData() const
```

AST · строки 34–34

```
34 Возвращает Bytes
```

<a id="sym-1230363"></a>

## FStaticMemoryReader::Serialize

Source/Runtime/Core/Public/Serialization/StaticMemoryReader.h, строка 36 · function

```
void FStaticMemoryReader::Serialize(void * Data,int64 Num)
```

AST · строки 36–51

```
38 Если (Num && !IsError())
41   Если (Offset + Num <= TotalSize())
43     Вызывает FMemory::Memcpy( Data, &Bytes[Offset], Num )
44     Обновляет Offset операцией += с Num
46   Иначе
48     Вызывает SetError()
```

<a id="sym-1230364"></a>

## FStaticMemoryReader::FStaticMemoryReader

Source/Runtime/Core/Public/Serialization/StaticMemoryReader.h, строка 53 · function

```
FStaticMemoryReader::FStaticMemoryReader(const uint8 * InBytes,int64 InNumBytes)
```

AST · строки 53–58

```
54 Инициализирует — : Bytes (InBytes) , NumBytes(InNumBytes)
57 Вызывает this->SetIsLoading(true)
```

<a id="sym-1230365"></a>

## UE::StructuredArchive::Private::GetCurrentSlotElementIdImpl

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 46 · prototype

```
FElementId UE::StructuredArchive::Private::GetCurrentSlotElementIdImpl(FStructuredArchive & Ar)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 20](symbols-1203.md#sym-1202957)

<a id="sym-1230366"></a>

## UE::StructuredArchive::Private::GetFormatterImpl

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 47 · prototype

```
FArchiveFormatterType & UE::StructuredArchive::Private::GetFormatterImpl(FStructuredArchive & Ar)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 259](symbols-1231.md#sym-1230547) · [строка 270](symbols-1231.md#sym-1230549) · [строка 276](symbols-1231.md#sym-1230550) · [строка 294](symbols-1231.md#sym-1230552)

<a id="sym-1230367"></a>

## FStructuredArchive::FStructuredArchive

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 76 · prototype

```
UE_API FStructuredArchive::FStructuredArchive(FArchiveFormatterType & InFormatter)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202939)

Комментарий исходника

```
Constructor.

@param InFormatter Formatter for the archive data
```

<a id="sym-1230368"></a>

## FStructuredArchive::~FStructuredArchive

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 81 · prototype

```
UE_API FStructuredArchive::~FStructuredArchive()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202940)

Комментарий исходника

```
Default destructor. Closes the archive.
```

<a id="sym-1230369"></a>

## FStructuredArchive::Open

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 86 · prototype

```
UE_API FStructuredArchiveSlot FStructuredArchive::Open()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202941)

Комментарий исходника

```
Start writing to the archive, and gets an interface to the root slot.
```

<a id="sym-1230370"></a>

## FStructuredArchive::Close

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 91 · prototype

```
UE_API void FStructuredArchive::Close()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202942)

Комментарий исходника

```
Flushes any remaining scope to the underlying formatter and closes the archive.
```

<a id="sym-1230371"></a>

## FStructuredArchive::GetUnderlyingArchive

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 96 · function

```
UE_FORCEINLINE_HINT FArchive & FStructuredArchive::GetUnderlyingArchive() const
```

Возвращает результат Formatter.GetUnderlyingArchive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 96–99

```
98 Возвращает Formatter.GetUnderlyingArchive()
```

<a id="sym-1230372"></a>

## FStructuredArchive::GetArchiveState

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 104 · function

```
UE_FORCEINLINE_HINT const FArchiveState & FStructuredArchive::GetArchiveState() const
```

Границы Ctags · строки 104–107

```
106 Возвращает GetUnderlyingArchive().GetArchiveState()
```

<a id="sym-1230373"></a>

## FStructuredArchive::FStructuredArchive

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 109 · prototype

```
FStructuredArchive::FStructuredArchive(const FStructuredArchive &)
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1230374"></a>

## FStructuredArchive::operator =

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 110 · prototype

```
FStructuredArchive & FStructuredArchive::operator =(const FStructuredArchive &)
```

Явное объявление · строки 110–110

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1230375"></a>

## FStructuredArchive::FElement::FElement

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 133 · function

```
FStructuredArchive::FElement::FElement(UE::StructuredArchive::Private::FElementId InId,UE::StructuredArchive::Private::EElementType InType)
```

AST · строки 133–137

```
134 Инициализирует — : Id(InId) , Type(InType)
136 Пустое тело функции.
```

<a id="sym-1230376"></a>

## FStructuredArchive::FIdGenerator::Generate

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 142 · function

```
UE::StructuredArchive::Private::FElementId FStructuredArchive::FIdGenerator::Generate()
```

Возвращает результат UE::StructuredArchive::Private::FElementId с аргументами NextId++. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает UE::StructuredArchive::Private::FElementId(NextId++)
```

<a id="sym-1230377"></a>

## FStructuredArchive::EnterSlot

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 189 · prototype

```
void FStructuredArchive::EnterSlot(UE::StructuredArchive::Private::FSlotPosition Slot,bool bEnteringAttributedValue=false)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202943)

Комментарий исходника

```
Enters the current slot for serializing a value. Asserts if the archive is not in a state about to write to an empty-slot.
```

<a id="sym-1230378"></a>

## FStructuredArchive::EnterSlotAsType

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 196 · prototype

```
int32 FStructuredArchive::EnterSlotAsType(UE::StructuredArchive::Private::FSlotPosition Slot,UE::StructuredArchive::Private::EElementType ElementType)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202944)

Комментарий исходника

```
Enters the current slot, adding an element onto the stack. Asserts if the archive is not in a state about to write to an empty-slot.

@return  The depth of the newly-entered slot.
```

<a id="sym-1230379"></a>

## FStructuredArchive::LeaveSlot

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 201 · prototype

```
void FStructuredArchive::LeaveSlot()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202945)

Комментарий исходника

```
Leaves slot at the top of the current scope
```

<a id="sym-1230380"></a>

## FStructuredArchive::SetScope

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 206 · prototype

```
void FStructuredArchive::SetScope(UE::StructuredArchive::Private::FSlotPosition Slot)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202946)

Комментарий исходника

```
Switches to the scope for the given slot.
```

<a id="sym-1230381"></a>

## FStructuredArchive::FStructuredArchive

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 212 · function

```
UE_FORCEINLINE_HINT FStructuredArchive::FStructuredArchive(FArchiveFormatterType & InFormatter)
```

Границы Ctags · строки 212–215

```
214 Пустое тело функции.
```

<a id="sym-1230382"></a>

## FStructuredArchive::~FStructuredArchive

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 217 · function

```
UE_FORCEINLINE_HINT FStructuredArchive::~FStructuredArchive()
```

AST · строки 217–219

```
218 Пустое тело функции.
```

<a id="sym-1230383"></a>

## FStructuredArchive::Open

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 221 · function

```
UE_FORCEINLINE_HINT FStructuredArchiveSlot FStructuredArchive::Open()
```

Возвращает результат FStructuredArchiveSlot с аргументами FStructuredArchiveSlot::EPrivateToken{}, *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 221–224

```
223 Возвращает FStructuredArchiveSlot(FStructuredArchiveSlot::EPrivateToken{}, *this)
```

<a id="sym-1230384"></a>

## FStructuredArchive::Close

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 226 · function

```
UE_FORCEINLINE_HINT void FStructuredArchive::Close()
```

AST · строки 226–228

```
227 Пустое тело функции.
```

<a id="sym-1230385"></a>

## UE::StructuredArchive::Private::GetUnderlyingArchiveImpl

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 234 · function

```
UE_FORCEINLINE_HINT FArchive & UE::StructuredArchive::Private::GetUnderlyingArchiveImpl(FStructuredArchive & StructuredArchive)
```

Возвращает результат StructuredArchive.GetUnderlyingArchive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 234–237

```
236 Возвращает StructuredArchive.GetUnderlyingArchive()
```

<a id="sym-1230386"></a>

## UE::StructuredArchive::Private::GetUnderlyingArchiveStateImpl

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 239 · function

```
UE_FORCEINLINE_HINT FArchiveState & UE::StructuredArchive::Private::GetUnderlyingArchiveStateImpl(FStructuredArchive & StructuredArchive)
```

Границы Ctags · строки 239–242

```
241 Возвращает StructuredArchive.GetUnderlyingArchive().GetArchiveState()
```

<a id="sym-1230387"></a>

## UE::StructuredArchive::Private::GetCurrentSlotElementIdImpl

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 245 · function

```
UE_FORCEINLINE_HINT FElementId UE::StructuredArchive::Private::GetCurrentSlotElementIdImpl(FStructuredArchive & StructuredArchive)
```

AST · строки 245–248

```
247 Возвращает StructuredArchive.CurrentSlotElementId
```

<a id="sym-1230388"></a>

## UE::StructuredArchive::Private::GetFormatterImpl

Source/Runtime/Core/Public/Serialization/StructuredArchive.h, строка 251 · function

```
UE_FORCEINLINE_HINT FArchiveFormatterType & UE::StructuredArchive::Private::GetFormatterImpl(FStructuredArchive & StructuredArchive)
```

Границы Ctags · строки 251–254

```
253 Возвращает StructuredArchive.Formatter
```

<a id="sym-1230389"></a>

## FStructuredArchiveFromArchive::UE_NONCOPYABLE

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 14 · prototype

```
FStructuredArchiveFromArchive::UE_NONCOPYABLE(FStructuredArchiveFromArchive)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1230390"></a>

## FStructuredArchiveFromArchive::FStructuredArchiveFromArchive

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 22 · prototype

```
FStructuredArchiveFromArchive::FStructuredArchiveFromArchive(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202952)

<a id="sym-1230391"></a>

## FStructuredArchiveFromArchive::~FStructuredArchiveFromArchive

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 23 · prototype

```
FStructuredArchiveFromArchive::~FStructuredArchiveFromArchive()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202953)

<a id="sym-1230392"></a>

## FStructuredArchiveFromArchive::GetSlot

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 25 · prototype

```
FStructuredArchiveSlot FStructuredArchiveFromArchive::GetSlot()
```

Реализация для этой записи пока не установлена.

<a id="sym-1230393"></a>

## FArchiveFromStructuredArchiveImpl::FArchiveFromStructuredArchiveImpl

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 41 · prototype

```
FArchiveFromStructuredArchiveImpl::FArchiveFromStructuredArchiveImpl(FStructuredArchiveSlot Slot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1230394"></a>

## FArchiveFromStructuredArchiveImpl::~FArchiveFromStructuredArchiveImpl

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 42 · prototype

```
FArchiveFromStructuredArchiveImpl::~FArchiveFromStructuredArchiveImpl()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202417)

<a id="sym-1230395"></a>

## FArchiveFromStructuredArchiveImpl::Flush

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 44 · prototype

```
void FArchiveFromStructuredArchiveImpl::Flush()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202418)

<a id="sym-1230396"></a>

## FArchiveFromStructuredArchiveImpl::Close

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 45 · prototype

```
bool FArchiveFromStructuredArchiveImpl::Close()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202419)

<a id="sym-1230397"></a>

## FArchiveFromStructuredArchiveImpl::Tell

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 47 · prototype

```
int64 FArchiveFromStructuredArchiveImpl::Tell()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202420)

<a id="sym-1230398"></a>

## FArchiveFromStructuredArchiveImpl::TotalSize

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 48 · prototype

```
int64 FArchiveFromStructuredArchiveImpl::TotalSize()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202421)

<a id="sym-1230399"></a>

## FArchiveFromStructuredArchiveImpl::Seek

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 49 · prototype

```
void FArchiveFromStructuredArchiveImpl::Seek(int64 InPos)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202422)

<a id="sym-1230400"></a>

## FArchiveFromStructuredArchiveImpl::AtEnd

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 50 · prototype

```
bool FArchiveFromStructuredArchiveImpl::AtEnd()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202423)

<a id="sym-1230401"></a>

## FArchiveFromStructuredArchiveImpl::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 55 · prototype

```
FArchive & FArchiveFromStructuredArchiveImpl::operator <<(class FName & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202424)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-1230402"></a>

## FArchiveFromStructuredArchiveImpl::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 56 · prototype

```
FArchive & FArchiveFromStructuredArchiveImpl::operator <<(class UObject * & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202425)

<a id="sym-1230403"></a>

## FArchiveFromStructuredArchiveImpl::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 58 · prototype

```
FArchive & FArchiveFromStructuredArchiveImpl::operator <<(Verse::VCell * & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202426)

<a id="sym-1230404"></a>

## FArchiveFromStructuredArchiveImpl::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 60 · prototype

```
FArchive & FArchiveFromStructuredArchiveImpl::operator <<(class FText & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202427)

<a id="sym-1230405"></a>

## FArchiveFromStructuredArchiveImpl::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 63 · prototype

```
void FArchiveFromStructuredArchiveImpl::Serialize(void * V,int64 Length)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202428)

<a id="sym-1230406"></a>

## FArchiveFromStructuredArchiveImpl::GetCacheableArchive

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 65 · prototype

```
FArchive * FArchiveFromStructuredArchiveImpl::GetCacheableArchive()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202432)

<a id="sym-1230407"></a>

## FArchiveFromStructuredArchiveImpl::ContainsData

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 67 · prototype

```
bool FArchiveFromStructuredArchiveImpl::ContainsData() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202433)

<a id="sym-1230408"></a>

## FArchiveFromStructuredArchiveImpl::Finalize

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 70 · prototype

```
bool FArchiveFromStructuredArchiveImpl::Finalize(FStructuredArchiveRecord Record)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 255](symbols-1203.md#sym-1202429) · [строка 318](symbols-1203.md#sym-1202431)

<a id="sym-1230409"></a>

## FArchiveFromStructuredArchiveImpl::OpenArchive

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 71 · prototype

```
void FArchiveFromStructuredArchiveImpl::OpenArchive()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202431)

<a id="sym-1230410"></a>

## FArchiveFromStructuredArchiveImpl::Commit

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 74 · prototype

```
void FArchiveFromStructuredArchiveImpl::Commit()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202429)

<a id="sym-1230411"></a>

## FArchiveFromStructuredArchive::FArchiveFromStructuredArchive

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 83 · function

```
FArchiveFromStructuredArchive::FArchiveFromStructuredArchive(FStructuredArchiveSlot InSlot)
```

AST · строки 83–86

```
84 Инициализирует — : Impl(InSlot)
85 Пустое тело функции.
```

<a id="sym-1230412"></a>

## FArchiveFromStructuredArchive::GetArchive

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 88 · function

```
FArchive & FArchiveFromStructuredArchive::GetArchive()
```

Границы Ctags · строки 88–88

```
88 Возвращает Impl
```

<a id="sym-1230413"></a>

## FArchiveFromStructuredArchive::GetArchive

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 89 · function

```
const FArchive & FArchiveFromStructuredArchive::GetArchive() const
```

Границы Ctags · строки 89–89

```
89 Возвращает Impl
```

<a id="sym-1230414"></a>

## FArchiveFromStructuredArchive::Close

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 91 · function

```
void FArchiveFromStructuredArchive::Close()
```

Передаёт управление Impl.Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–91

```
91 Вызывает Impl.Close()
```

<a id="sym-1230415"></a>

## FArchiveFromStructuredArchive::FArchiveFromStructuredArchive

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 102 · function

```
FArchiveFromStructuredArchive::FArchiveFromStructuredArchive(FStructuredArchiveSlot InSlot)
```

AST · строки 102–105

```
103 Инициализирует — : Ar(InSlot.GetUnderlyingArchive())
104 Пустое тело функции.
```

<a id="sym-1230416"></a>

## FArchiveFromStructuredArchive::GetArchive

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 107 · function

```
FArchive & FArchiveFromStructuredArchive::GetArchive()
```

Границы Ctags · строки 107–107

```
107 Возвращает Ar
```

<a id="sym-1230417"></a>

## FArchiveFromStructuredArchive::GetArchive

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 108 · function

```
const FArchive & FArchiveFromStructuredArchive::GetArchive() const
```

Границы Ctags · строки 108–108

```
108 Возвращает Ar
```

<a id="sym-1230418"></a>

## FArchiveFromStructuredArchive::Close

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 110 · function

```
void FArchiveFromStructuredArchive::Close()
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-1230419"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 128 · function

```
FArchive & operator <<(FArchive & Ar,T & Obj)
```

Границы Ctags · строки 128–133

```
130 Объявляет — FStructuredArchiveFromArchive ArAdapt(Ar);
131 Операция — ArAdapt.GetSlot() << Obj
132 Возвращает Ar
```

<a id="sym-1230420"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveAdapters.h, строка 143 · function

```
void operator <<(FStructuredArchiveSlot Slot,T & Obj)
```

AST · строки 143–155

```
145 Ветка препроцессора — #if WITH_TEXT_ARCHIVE_SUPPORT
146   Объявляет — FArchiveFromStructuredArchive Adapter(Slot);
147   Объявляет — FArchive& Ar = Adapter.GetArchive();
148   Ветка препроцессора — #else
149     Объявляет — FArchive& Ar = Slot.GetUnderlyingArchive();
151 Операция — Ar << Obj
152 Ветка препроцессора — #if WITH_TEXT_ARCHIVE_SUPPORT
153   Вызывает Adapter.Close()
```

<a id="sym-1230421"></a>

## FStructuredArchiveChildReader::FStructuredArchiveChildReader

Source/Runtime/Core/Public/Serialization/StructuredArchiveChildReader.h, строка 32 · prototype

```
UE_API FStructuredArchiveChildReader::FStructuredArchiveChildReader(FStructuredArchiveSlot InSlot)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202947)

<a id="sym-1230422"></a>

## FStructuredArchiveChildReader::~FStructuredArchiveChildReader

Source/Runtime/Core/Public/Serialization/StructuredArchiveChildReader.h, строка 33 · prototype

```
UE_API FStructuredArchiveChildReader::~FStructuredArchiveChildReader()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202948)

<a id="sym-1230423"></a>

## FStructuredArchiveChildReader::FStructuredArchiveChildReader

Source/Runtime/Core/Public/Serialization/StructuredArchiveChildReader.h, строка 36 · prototype

```
FStructuredArchiveChildReader::FStructuredArchiveChildReader(FStructuredArchiveChildReader &&)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1230424"></a>

## FStructuredArchiveChildReader::FStructuredArchiveChildReader

Source/Runtime/Core/Public/Serialization/StructuredArchiveChildReader.h, строка 37 · prototype

```
FStructuredArchiveChildReader::FStructuredArchiveChildReader(const FStructuredArchiveChildReader &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1230425"></a>

## FStructuredArchiveChildReader::operator =

Source/Runtime/Core/Public/Serialization/StructuredArchiveChildReader.h, строка 38 · prototype

```
FStructuredArchiveChildReader & FStructuredArchiveChildReader::operator =(FStructuredArchiveChildReader &&)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1230426"></a>

## FStructuredArchiveChildReader::operator =

Source/Runtime/Core/Public/Serialization/StructuredArchiveChildReader.h, строка 39 · prototype

```
FStructuredArchiveChildReader & FStructuredArchiveChildReader::operator =(const FStructuredArchiveChildReader &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1230427"></a>

## FStructuredArchiveChildReader::GetRoot

Source/Runtime/Core/Public/Serialization/StructuredArchiveChildReader.h, строка 41 · function

```
UE_FORCEINLINE_HINT FStructuredArchiveSlot FStructuredArchiveChildReader::GetRoot() const
```

Возвращает результат Root.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает Root.GetValue()
```

<a id="sym-1230428"></a>

## FStructuredArchiveChildReader::FStructuredArchiveChildReader

Source/Runtime/Core/Public/Serialization/StructuredArchiveChildReader.h, строка 54 · function

```
FStructuredArchiveChildReader::FStructuredArchiveChildReader(FStructuredArchiveSlot InSlot)
```

AST · строки 54–60

```
55 Инициализирует — : OwnedFormatter(nullptr) , StructuredArchive(nullptr)
58 Записывает в StructuredArchive значение new FStructuredArchive(InSlot.StructuredArchive.Formatter)
59 Вызывает Root.Emplace(StructuredArchive->Open())
```

<a id="sym-1230429"></a>

## FStructuredArchiveChildReader::~FStructuredArchiveChildReader

Source/Runtime/Core/Public/Serialization/StructuredArchiveChildReader.h, строка 62 · function

```
UE_FORCEINLINE_HINT FStructuredArchiveChildReader::~FStructuredArchiveChildReader()
```

AST · строки 62–65

```
64 Операция — delete StructuredArchive
```

<a id="sym-1230430"></a>

## FStructuredArchiveFormatter::~FStructuredArchiveFormatter

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 62 · prototype

```
FStructuredArchiveFormatter::~FStructuredArchiveFormatter()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202950)

<a id="sym-1230431"></a>

## FStructuredArchiveFormatter::GetUnderlyingArchive

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 64 · prototype

```
FArchive & FStructuredArchiveFormatter::GetUnderlyingArchive()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230432"></a>

## FStructuredArchiveFormatter::CreateSubtreeReader

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 65 · function

```
FStructuredArchiveFormatter * FStructuredArchiveFormatter::CreateSubtreeReader()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 65–65

```
65 Возвращает this
```

<a id="sym-1230433"></a>

## FStructuredArchiveFormatter::HasDocumentTree

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 67 · prototype

```
bool FStructuredArchiveFormatter::HasDocumentTree() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230434"></a>

## FStructuredArchiveFormatter::EnterRecord

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 69 · prototype

```
void FStructuredArchiveFormatter::EnterRecord()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230435"></a>

## FStructuredArchiveFormatter::LeaveRecord

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 70 · prototype

```
void FStructuredArchiveFormatter::LeaveRecord()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230436"></a>

## FStructuredArchiveFormatter::EnterField

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 71 · prototype

```
void FStructuredArchiveFormatter::EnterField(FArchiveFieldName Name)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230437"></a>

## FStructuredArchiveFormatter::LeaveField

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 72 · prototype

```
void FStructuredArchiveFormatter::LeaveField()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230438"></a>

## FStructuredArchiveFormatter::TryEnterField

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 73 · prototype

```
bool FStructuredArchiveFormatter::TryEnterField(FArchiveFieldName Name,bool bEnterWhenWriting)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230439"></a>

## FStructuredArchiveFormatter::EnterArray

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 75 · prototype

```
void FStructuredArchiveFormatter::EnterArray(int32 & NumElements)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230440"></a>

## FStructuredArchiveFormatter::LeaveArray

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 76 · prototype

```
void FStructuredArchiveFormatter::LeaveArray()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230441"></a>

## FStructuredArchiveFormatter::EnterArrayElement

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 77 · prototype

```
void FStructuredArchiveFormatter::EnterArrayElement()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230442"></a>

## FStructuredArchiveFormatter::LeaveArrayElement

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 78 · prototype

```
void FStructuredArchiveFormatter::LeaveArrayElement()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230443"></a>

## FStructuredArchiveFormatter::EnterStream

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 80 · prototype

```
void FStructuredArchiveFormatter::EnterStream()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230444"></a>

## FStructuredArchiveFormatter::LeaveStream

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 81 · prototype

```
void FStructuredArchiveFormatter::LeaveStream()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230445"></a>

## FStructuredArchiveFormatter::EnterStreamElement

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 82 · prototype

```
void FStructuredArchiveFormatter::EnterStreamElement()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230446"></a>

## FStructuredArchiveFormatter::LeaveStreamElement

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 83 · prototype

```
void FStructuredArchiveFormatter::LeaveStreamElement()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230447"></a>

## FStructuredArchiveFormatter::EnterMap

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 85 · prototype

```
void FStructuredArchiveFormatter::EnterMap(int32 & NumElements)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230448"></a>

## FStructuredArchiveFormatter::LeaveMap

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 86 · prototype

```
void FStructuredArchiveFormatter::LeaveMap()
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230449"></a>

## FStructuredArchiveFormatter::EnterMapElement

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 87 · prototype

```
void FStructuredArchiveFormatter::EnterMapElement(FString & Name)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230450"></a>

## FStructuredArchiveFormatter::LeaveMapElement

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 88 · prototype

```
void FStructuredArchiveFormatter::LeaveMapElement()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230451"></a>

## FStructuredArchiveFormatter::EnterAttributedValue

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 90 · prototype

```
void FStructuredArchiveFormatter::EnterAttributedValue()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230452"></a>

## FStructuredArchiveFormatter::EnterAttribute

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 91 · prototype

```
void FStructuredArchiveFormatter::EnterAttribute(FArchiveFieldName AttributeName)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230453"></a>

## FStructuredArchiveFormatter::EnterAttributedValueValue

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 92 · prototype

```
void FStructuredArchiveFormatter::EnterAttributedValueValue()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230454"></a>

## FStructuredArchiveFormatter::LeaveAttribute

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 93 · prototype

```
void FStructuredArchiveFormatter::LeaveAttribute()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230455"></a>

## FStructuredArchiveFormatter::LeaveAttributedValue

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 94 · prototype

```
void FStructuredArchiveFormatter::LeaveAttributedValue()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230456"></a>

## FStructuredArchiveFormatter::TryEnterAttribute

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 95 · prototype

```
bool FStructuredArchiveFormatter::TryEnterAttribute(FArchiveFieldName AttributeName,bool bEnterWhenWriting)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230457"></a>

## FStructuredArchiveFormatter::TryEnterAttributedValueValue

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 96 · prototype

```
bool FStructuredArchiveFormatter::TryEnterAttributedValueValue()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230458"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 98 · prototype

```
void FStructuredArchiveFormatter::Serialize(uint8 & Value)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230459"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 99 · prototype

```
void FStructuredArchiveFormatter::Serialize(uint16 & Value)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230460"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 100 · prototype

```
void FStructuredArchiveFormatter::Serialize(uint32 & Value)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230461"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 101 · prototype

```
void FStructuredArchiveFormatter::Serialize(uint64 & Value)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230462"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 102 · prototype

```
void FStructuredArchiveFormatter::Serialize(int8 & Value)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230463"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 103 · prototype

```
void FStructuredArchiveFormatter::Serialize(int16 & Value)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230464"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 104 · prototype

```
void FStructuredArchiveFormatter::Serialize(int32 & Value)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230465"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 105 · prototype

```
void FStructuredArchiveFormatter::Serialize(int64 & Value)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230466"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 106 · prototype

```
void FStructuredArchiveFormatter::Serialize(float & Value)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230467"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 107 · prototype

```
void FStructuredArchiveFormatter::Serialize(double & Value)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230468"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 108 · prototype

```
void FStructuredArchiveFormatter::Serialize(bool & Value)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230469"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 109 · prototype

```
void FStructuredArchiveFormatter::Serialize(UTF32CHAR & Value)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230470"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 110 · prototype

```
void FStructuredArchiveFormatter::Serialize(FString & Value)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230471"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 111 · prototype

```
void FStructuredArchiveFormatter::Serialize(FName & Value)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230472"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 112 · prototype

```
void FStructuredArchiveFormatter::Serialize(UObject * & Value)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230473"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 114 · prototype

```
void FStructuredArchiveFormatter::Serialize(Verse::VCell * & Value)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230474"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 116 · prototype

```
void FStructuredArchiveFormatter::Serialize(FText & Value)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230475"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 117 · prototype

```
void FStructuredArchiveFormatter::Serialize(struct FWeakObjectPtr & Value)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230476"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 118 · prototype

```
void FStructuredArchiveFormatter::Serialize(struct FSoftObjectPtr & Value)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230477"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 119 · prototype

```
void FStructuredArchiveFormatter::Serialize(struct FSoftObjectPath & Value)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230478"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 120 · prototype

```
void FStructuredArchiveFormatter::Serialize(struct FLazyObjectPtr & Value)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230479"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 121 · prototype

```
void FStructuredArchiveFormatter::Serialize(struct FObjectPtr & Value)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230480"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 122 · prototype

```
void FStructuredArchiveFormatter::Serialize(TArray<uint8> & Value)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230481"></a>

## FStructuredArchiveFormatter::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveFormatter.h, строка 123 · prototype

```
void FStructuredArchiveFormatter::Serialize(void * Data,uint64 DataSize)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230482"></a>

## FArchiveFieldName::FArchiveFieldName

Source/Runtime/Core/Public/Serialization/StructuredArchiveNameHelpers.h, строка 15 · function

```
FArchiveFieldName::FArchiveFieldName(const TCHAR * InName)
```

Границы Ctags · строки 15–20

```
19 Пустое тело функции.
```

<a id="sym-1230483"></a>

## UE::StructuredArchive::Private::MakeNamedValue

Source/Runtime/Core/Public/Serialization/StructuredArchiveNameHelpers.h, строка 58 · function

```
UE_FORCEINLINE_HINT TNamedValue<T> UE::StructuredArchive::Private::MakeNamedValue(FArchiveFieldName Name,T & Value)
```

AST · строки 58–61

```
60 Возвращает TNamedValue<T>{ Name, Value }
```

<a id="sym-1230484"></a>

## UE::StructuredArchive::Private::MakeNamedAttribute

Source/Runtime/Core/Public/Serialization/StructuredArchiveNameHelpers.h, строка 64 · function

```
UE_FORCEINLINE_HINT TNamedAttribute<T> UE::StructuredArchive::Private::MakeNamedAttribute(FArchiveFieldName Name,T & Value)
```

AST · строки 64–67

```
66 Возвращает TNamedAttribute<T>{ Name, Value }
```

<a id="sym-1230485"></a>

## UE::StructuredArchive::Private::MakeOptionalNamedAttribute

Source/Runtime/Core/Public/Serialization/StructuredArchiveNameHelpers.h, строка 70 · function

```
UE_FORCEINLINE_HINT TOptionalNamedAttribute<T> UE::StructuredArchive::Private::MakeOptionalNamedAttribute(FArchiveFieldName Name,T & Value,const typename TIdentity<T>::Type & Default)
```

AST · строки 70–73

```
72 Возвращает TOptionalNamedAttribute<T>{ Name, Value, Default }
```

<a id="sym-1230486"></a>

## UE::StructuredArchive::Private::FElementId::FElementId

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlotBase.h, строка 15 · prototype

```
UE::StructuredArchive::Private::FElementId::FElementId()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1230487"></a>

## UE::StructuredArchive::Private::FElementId::FElementId

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlotBase.h, строка 17 · function

```
UE::StructuredArchive::Private::FElementId::FElementId(uint32 InId)
```

AST · строки 17–20

```
18 Инициализирует — : Id(InId)
19 Пустое тело функции.
```

<a id="sym-1230488"></a>

## UE::StructuredArchive::Private::FElementId::IsValid

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlotBase.h, строка 22 · function

```
bool UE::StructuredArchive::Private::FElementId::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда 0.

AST · строки 22–25

```
24 Возвращает Id != 0
```

<a id="sym-1230489"></a>

## UE::StructuredArchive::Private::FElementId::Reset

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlotBase.h, строка 27 · function

```
void UE::StructuredArchive::Private::FElementId::Reset()
```

Выполняет присваивание Id из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–30

```
29 Записывает в Id значение 0
```

<a id="sym-1230490"></a>

## UE::StructuredArchive::Private::FElementId::operator ==

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlotBase.h, строка 32 · function

```
bool UE::StructuredArchive::Private::FElementId::operator ==(const FElementId & Rhs) const
```

Результат определяет оператор == для левого операнда Id и правого операнда Rhs.Id.

AST · строки 32–35

```
34 Возвращает Id == Rhs.Id
```

<a id="sym-1230491"></a>

## UE::StructuredArchive::Private::FElementId::operator !=

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlotBase.h, строка 37 · function

```
bool UE::StructuredArchive::Private::FElementId::operator !=(const FElementId & Rhs) const
```

Результат определяет оператор != для левого операнда Id и правого операнда Rhs.Id.

AST · строки 37–40

```
39 Возвращает Id != Rhs.Id
```

<a id="sym-1230492"></a>

## UE::StructuredArchive::Private::FSlotPosition::FSlotPosition

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlotBase.h, строка 55 · function

```
UE::StructuredArchive::Private::FSlotPosition::FSlotPosition(int32 InDepth,FElementId InElementId)
```

AST · строки 55–59

```
56 Инициализирует — : Depth(InDepth) , ElementId(InElementId)
58 Пустое тело функции.
```

<a id="sym-1230493"></a>

## UE::StructuredArchive::Private::FSlotBase::FSlotBase

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlotBase.h, строка 77 · function

```
UE::StructuredArchive::Private::FSlotBase::FSlotBase(EPrivateToken,FStructuredArchive & InStructuredArchive,int32 InDepth,FElementId InElementId)
```

AST · строки 77–81

```
78 Инициализирует — : FSlotPosition(InDepth, InElementId) , StructuredArchive(InStructuredArchive)
80 Пустое тело функции.
```

<a id="sym-1230494"></a>

## UE::StructuredArchive::Private::FSlotBase::GetUnderlyingArchive

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlotBase.h, строка 89 · prototype

```
FArchive & UE::StructuredArchive::Private::FSlotBase::GetUnderlyingArchive() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202955)

<a id="sym-1230495"></a>

## UE::StructuredArchive::Private::FSlotBase::GetArchiveState

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlotBase.h, строка 90 · prototype

```
const FArchiveState & UE::StructuredArchive::Private::FSlotBase::GetArchiveState() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202956)

<a id="sym-1230496"></a>

## UE::StructuredArchive::Private::GetFormatterImpl

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 43 · prototype

```
FArchiveFormatterType & UE::StructuredArchive::Private::GetFormatterImpl(FStructuredArchive & StructuredArchive)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 259](symbols-1231.md#sym-1230547) · [строка 270](symbols-1231.md#sym-1230549) · [строка 276](symbols-1231.md#sym-1230550) · [строка 294](symbols-1231.md#sym-1230552)

<a id="sym-1230497"></a>

## FStructuredArchiveSlot::EnterRecord

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 54 · prototype

```
UE_API FStructuredArchiveRecord FStructuredArchiveSlot::EnterRecord()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202958)

<a id="sym-1230498"></a>

## FStructuredArchiveSlot::EnterArray

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 55 · prototype

```
UE_API FStructuredArchiveArray FStructuredArchiveSlot::EnterArray(int32 & Num)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202959)

<a id="sym-1230499"></a>

## FStructuredArchiveSlot::EnterStream

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 56 · prototype

```
UE_API FStructuredArchiveStream FStructuredArchiveSlot::EnterStream()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202960)

<a id="sym-1230500"></a>

## FStructuredArchiveSlot::EnterMap

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 57 · prototype

```
UE_API FStructuredArchiveMap FStructuredArchiveSlot::EnterMap(int32 & Num)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202961)

<a id="sym-1230501"></a>

## FStructuredArchiveSlot::EnterAttribute

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 58 · prototype

```
UE_API FStructuredArchiveSlot FStructuredArchiveSlot::EnterAttribute(FArchiveFieldName AttributeName)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202962)

<a id="sym-1230502"></a>

## FStructuredArchiveSlot::TryEnterAttribute

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 59 · prototype

```
UE_API TOptional<FStructuredArchiveSlot> FStructuredArchiveSlot::TryEnterAttribute(FArchiveFieldName AttributeName,bool bEnterWhenWriting)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202963)

<a id="sym-1230503"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 62 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(uint8 & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202964)

Комментарий исходника

```
We don't support chaining writes to a single slot, so this returns void.
```

<a id="sym-1230504"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 63 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(uint16 & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202965)

<a id="sym-1230505"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 64 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(uint32 & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202966)

<a id="sym-1230506"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 65 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(uint64 & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202967)

<a id="sym-1230507"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 66 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(int8 & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202968)

<a id="sym-1230508"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 67 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(int16 & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202969)

<a id="sym-1230509"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 68 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(int32 & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202970)

<a id="sym-1230510"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 69 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(int64 & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202971)

<a id="sym-1230511"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 70 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(float & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202972)

<a id="sym-1230512"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 71 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(double & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202973)

<a id="sym-1230513"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 72 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(bool & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202974)

<a id="sym-1230514"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 73 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(UTF32CHAR & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202975)

<a id="sym-1230515"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 74 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(FString & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202976)

<a id="sym-1230516"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 75 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(FName & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202977)

<a id="sym-1230517"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 76 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(UObject * & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202978)

<a id="sym-1230518"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 78 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(Verse::VCell * & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202979)

<a id="sym-1230519"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 80 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(FText & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202980)

<a id="sym-1230520"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 81 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202981)

<a id="sym-1230521"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 82 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202984)

<a id="sym-1230522"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 83 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202985)

<a id="sym-1230523"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 84 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(FLazyObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202982)

<a id="sym-1230524"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 85 · prototype

```
UE_API void FStructuredArchiveSlot::operator <<(FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202983)

<a id="sym-1230525"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 88 · function

```
void FStructuredArchiveSlot::operator <<(TEnumAsByte<T> & Value)
```

AST · строки 88–93

```
90 Объявляет — uint8 Tmp = (uint8)Value.GetValue();
91 Операция — *this << Tmp
92 Записывает в Value значение (T)Tmp
```

<a id="sym-1230526"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 99 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(EnumType & Value)
```

AST · строки 99–102

```
101 Операция — *this << (__underlying_type(EnumType)&)Value
```

<a id="sym-1230527"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 105 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(UE::StructuredArchive::Private::TNamedAttribute<T> Item)
```

AST · строки 105–108

```
107 Операция — EnterAttribute(Item.Name) << Item.Value
```

<a id="sym-1230528"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 111 · function

```
void FStructuredArchiveSlot::operator <<(UE::StructuredArchive::Private::TOptionalNamedAttribute<T> Item)
```

AST · строки 111–121

```
113 Если (TOptional<FStructuredArchiveSlot> Attribute = TryEnterAttribute(Item.Name, Item.Value != Item.Default))
115   Операция — Attribute.GetValue() << Item.Value
117 Иначе
119   Записывает в Item.Value значение Item.Default
```

<a id="sym-1230529"></a>

## FStructuredArchiveSlot::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 123 · prototype

```
UE_API void FStructuredArchiveSlot::Serialize(TArray<uint8> & Data)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202986)

<a id="sym-1230530"></a>

## FStructuredArchiveSlot::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 124 · prototype

```
UE_API void FStructuredArchiveSlot::Serialize(void * Data,uint64 DataSize)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202987)

<a id="sym-1230531"></a>

## FStructuredArchiveSlot::IsFilled

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 125 · prototype

```
bool FStructuredArchiveSlot::IsFilled() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202957)

<a id="sym-1230532"></a>

## FStructuredArchiveRecord::EnterField

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 146 · prototype

```
UE_API FStructuredArchiveSlot FStructuredArchiveRecord::EnterField(FArchiveFieldName Name)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202988)

<a id="sym-1230533"></a>

## FStructuredArchiveRecord::EnterRecord

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 147 · prototype

```
UE_API FStructuredArchiveRecord FStructuredArchiveRecord::EnterRecord(FArchiveFieldName Name)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202989)

<a id="sym-1230534"></a>

## FStructuredArchiveRecord::EnterArray

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 148 · prototype

```
UE_API FStructuredArchiveArray FStructuredArchiveRecord::EnterArray(FArchiveFieldName Name,int32 & Num)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202990)

<a id="sym-1230535"></a>

## FStructuredArchiveRecord::EnterStream

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 149 · prototype

```
UE_API FStructuredArchiveStream FStructuredArchiveRecord::EnterStream(FArchiveFieldName Name)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202991)

<a id="sym-1230536"></a>

## FStructuredArchiveRecord::EnterMap

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 150 · prototype

```
UE_API FStructuredArchiveMap FStructuredArchiveRecord::EnterMap(FArchiveFieldName Name,int32 & Num)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202992)

<a id="sym-1230537"></a>

## FStructuredArchiveRecord::TryEnterField

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 152 · prototype

```
UE_API TOptional<FStructuredArchiveSlot> FStructuredArchiveRecord::TryEnterField(FArchiveFieldName Name,bool bEnterForSaving)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202993)

<a id="sym-1230538"></a>

## FStructuredArchiveRecord::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 154 · function

```
FStructuredArchiveRecord & FStructuredArchiveRecord::operator <<(UE::StructuredArchive::Private::TNamedValue<T> Item)
```

Границы Ctags · строки 154–158

```
156 Операция — EnterField(Item.Name) << Item.Value
157 Возвращает *this
```

<a id="sym-1230539"></a>

## FStructuredArchiveArray::EnterElement

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 174 · prototype

```
UE_API FStructuredArchiveSlot FStructuredArchiveArray::EnterElement()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202994)

<a id="sym-1230540"></a>

## FStructuredArchiveArray::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 176 · function

```
FStructuredArchiveArray & FStructuredArchiveArray::operator <<(T & Item)
```

Границы Ctags · строки 176–180

```
178 Операция — EnterElement() << Item
179 Возвращает *this
```

<a id="sym-1230541"></a>

## FStructuredArchiveStream::EnterElement

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 195 · prototype

```
UE_API FStructuredArchiveSlot FStructuredArchiveStream::EnterElement()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202995)

<a id="sym-1230542"></a>

## FStructuredArchiveStream::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 197 · function

```
FStructuredArchiveStream & FStructuredArchiveStream::operator <<(T & Item)
```

Границы Ctags · строки 197–201

```
199 Операция — EnterElement() << Item
200 Возвращает *this
```

<a id="sym-1230543"></a>

## FStructuredArchiveMap::EnterElement

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 217 · prototype

```
UE_API FStructuredArchiveSlot FStructuredArchiveMap::EnterElement(FString & Name)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202996)

<a id="sym-1230544"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 227 · function

```
void operator <<(FStructuredArchiveSlot Slot,TArray<T> & InArray)
```

AST · строки 227–242

```
229 Объявляет — int32 NumElements = InArray.Num();
230 Объявляет — FStructuredArchiveArray Array = Slot.EnterArray(NumElements);
232 Если (Slot.GetArchiveState().IsLoading())
234   Вызывает InArray.SetNum(NumElements)
237 Цикл — for (int32 ElementIndex = 0; ElementIndex < NumElements; ++ElementIndex)
239   Объявляет — FStructuredArchiveSlot ElementSlot = Array.EnterElement();
240   Операция — ElementSlot << InArray[ElementIndex]
```

<a id="sym-1230545"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 245 · function

```
UE_FORCEINLINE_HINT void operator <<(FStructuredArchiveSlot Slot,TArray<uint8> & InArray)
```

Передаёт управление Slot.Serialize с аргументами InArray. Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает Slot.Serialize(InArray)
```

<a id="sym-1230546"></a>

## FStructuredArchiveSlot::EnterRecord

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 252 · function

```
UE_FORCEINLINE_HINT FStructuredArchiveRecord FStructuredArchiveSlot::EnterRecord()
```

Возвращает результат FStructuredArchiveRecord с аргументами FStructuredArchiveRecord::EPrivateToken{}, StructuredArchive. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 252–255

```
254 Возвращает FStructuredArchiveRecord(FStructuredArchiveRecord::EPrivateToken{}, StructuredArchive)
```

<a id="sym-1230547"></a>

## FStructuredArchiveSlot::EnterArray

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 257 · function

```
FStructuredArchiveArray FStructuredArchiveSlot::EnterArray(int32 & Num)
```

AST · строки 257–261

```
259 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).EnterArray(Num)
260 Возвращает FStructuredArchiveArray(FStructuredArchiveArray::EPrivateToken{}, StructuredArchive)
```

<a id="sym-1230548"></a>

## FStructuredArchiveSlot::EnterStream

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 263 · function

```
UE_FORCEINLINE_HINT FStructuredArchiveStream FStructuredArchiveSlot::EnterStream()
```

Возвращает результат FStructuredArchiveStream с аргументами FStructuredArchiveStream::EPrivateToken{}, StructuredArchive. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 263–266

```
265 Возвращает FStructuredArchiveStream(FStructuredArchiveStream::EPrivateToken{}, StructuredArchive)
```

<a id="sym-1230549"></a>

## FStructuredArchiveSlot::EnterMap

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 268 · function

```
FStructuredArchiveMap FStructuredArchiveSlot::EnterMap(int32 & Num)
```

AST · строки 268–272

```
270 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).EnterMap(Num)
271 Возвращает FStructuredArchiveMap(FStructuredArchiveMap::EPrivateToken{}, StructuredArchive)
```

<a id="sym-1230550"></a>

## FStructuredArchiveSlot::EnterAttribute

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 274 · function

```
FStructuredArchiveSlot FStructuredArchiveSlot::EnterAttribute(FArchiveFieldName FieldName)
```

AST · строки 274–278

```
276 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).EnterAttribute(FieldName)
277 Возвращает FStructuredArchiveSlot(FStructuredArchiveSlot::EPrivateToken{}, StructuredArchive)
```

<a id="sym-1230551"></a>

## FStructuredArchiveSlot::TryEnterAttribute

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 280 · function

```
TOptional<FStructuredArchiveSlot> FStructuredArchiveSlot::TryEnterAttribute(FArchiveFieldName FieldName,bool bEnterWhenWriting)
```

AST · строки 280–290

```
282 Если (UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).TryEnterAttribute(FieldName, bEnterWhenWriting))
284   Возвращает TOptional<FStructuredArchiveSlot>(InPlace, FStructuredArchiveSlot::EPrivateToken{}, StructuredArchive)
286 Иначе
288   Возвращает TOptional<FStructuredArchiveSlot>()
```

<a id="sym-1230552"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 292 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(uint8 & Value)
```

AST · строки 292–295

```
294 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230553"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 297 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(uint16 & Value)
```

AST · строки 297–300

```
299 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230554"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 302 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(uint32 & Value)
```

AST · строки 302–305

```
304 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230555"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 307 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(UTF32CHAR & Value)
```

AST · строки 307–310

```
309 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230556"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 312 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(uint64 & Value)
```

AST · строки 312–315

```
314 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230557"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 317 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(int8 & Value)
```

AST · строки 317–320

```
319 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230558"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 322 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(int16 & Value)
```

AST · строки 322–325

```
324 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230559"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 327 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(int32 & Value)
```

AST · строки 327–330

```
329 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230560"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 332 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(int64 & Value)
```

AST · строки 332–335

```
334 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230561"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 337 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(float & Value)
```

AST · строки 337–340

```
339 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230562"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 342 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(double & Value)
```

AST · строки 342–345

```
344 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230563"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 347 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(bool & Value)
```

AST · строки 347–350

```
349 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230564"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 352 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(FString & Value)
```

AST · строки 352–355

```
354 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230565"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 357 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(FName & Value)
```

AST · строки 357–360

```
359 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230566"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 362 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(UObject * & Value)
```

AST · строки 362–365

```
364 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230567"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 368 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(Verse::VCell * & Value)
```

AST · строки 368–371

```
370 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230568"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 374 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(FText & Value)
```

AST · строки 374–377

```
376 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230569"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 379 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(FWeakObjectPtr & Value)
```

AST · строки 379–382

```
381 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230570"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 384 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(FSoftObjectPath & Value)
```

AST · строки 384–387

```
386 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230571"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 389 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(FSoftObjectPtr & Value)
```

AST · строки 389–392

```
391 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230572"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 394 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(FLazyObjectPtr & Value)
```

AST · строки 394–397

```
396 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230573"></a>

## FStructuredArchiveSlot::operator <<

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 399 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::operator <<(FObjectPtr & Value)
```

AST · строки 399–402

```
401 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Value)
```

<a id="sym-1230574"></a>

## FStructuredArchiveSlot::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 404 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::Serialize(TArray<uint8> & Data)
```

AST · строки 404–407

```
406 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Data)
```

<a id="sym-1230575"></a>

## FStructuredArchiveSlot::Serialize

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 409 · function

```
UE_FORCEINLINE_HINT void FStructuredArchiveSlot::Serialize(void * Data,uint64 DataSize)
```

AST · строки 409–412

```
411 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).Serialize(Data, DataSize)
```

<a id="sym-1230576"></a>

## FStructuredArchiveRecord::EnterField

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 416 · function

```
UE_FORCEINLINE_HINT FStructuredArchiveSlot FStructuredArchiveRecord::EnterField(FArchiveFieldName Name)
```

Возвращает результат FStructuredArchiveSlot с аргументами FStructuredArchiveSlot::EPrivateToken{}, StructuredArchive. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 416–419

```
418 Возвращает FStructuredArchiveSlot(FStructuredArchiveSlot::EPrivateToken{}, StructuredArchive)
```

<a id="sym-1230577"></a>

## FStructuredArchiveRecord::EnterRecord

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 421 · function

```
UE_FORCEINLINE_HINT FStructuredArchiveRecord FStructuredArchiveRecord::EnterRecord(FArchiveFieldName Name)
```

Границы Ctags · строки 421–424

```
423 Возвращает EnterField(Name).EnterRecord()
```

<a id="sym-1230578"></a>

## FStructuredArchiveRecord::EnterArray

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 426 · function

```
UE_FORCEINLINE_HINT FStructuredArchiveArray FStructuredArchiveRecord::EnterArray(FArchiveFieldName Name,int32 & Num)
```

Границы Ctags · строки 426–429

```
428 Возвращает EnterField(Name).EnterArray(Num)
```

<a id="sym-1230579"></a>

## FStructuredArchiveRecord::EnterStream

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 431 · function

```
UE_FORCEINLINE_HINT FStructuredArchiveStream FStructuredArchiveRecord::EnterStream(FArchiveFieldName Name)
```

Границы Ctags · строки 431–434

```
433 Возвращает EnterField(Name).EnterStream()
```

<a id="sym-1230580"></a>

## FStructuredArchiveRecord::EnterMap

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 436 · function

```
UE_FORCEINLINE_HINT FStructuredArchiveMap FStructuredArchiveRecord::EnterMap(FArchiveFieldName Name,int32 & Num)
```

Границы Ctags · строки 436–439

```
438 Возвращает EnterField(Name).EnterMap(Num)
```

<a id="sym-1230581"></a>

## FStructuredArchiveRecord::TryEnterField

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 441 · function

```
TOptional<FStructuredArchiveSlot> FStructuredArchiveRecord::TryEnterField(FArchiveFieldName Name,bool bEnterWhenWriting)
```

AST · строки 441–451

```
443 Если (UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).TryEnterField(Name, bEnterWhenWriting))
445   Возвращает TOptional<FStructuredArchiveSlot>(InPlace, FStructuredArchiveSlot(FStructuredArchiveSlot::EPrivateToken{}, StructuredArchive))
447 Иначе
449   Возвращает TOptional<FStructuredArchiveSlot>()
```

<a id="sym-1230582"></a>

## FStructuredArchiveArray::EnterElement

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 455 · function

```
UE_FORCEINLINE_HINT FStructuredArchiveSlot FStructuredArchiveArray::EnterElement()
```

Возвращает результат FStructuredArchiveSlot с аргументами FStructuredArchiveSlot::EPrivateToken{}, StructuredArchive. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 455–458

```
457 Возвращает FStructuredArchiveSlot(FStructuredArchiveSlot::EPrivateToken{}, StructuredArchive)
```

<a id="sym-1230583"></a>

## FStructuredArchiveStream::EnterElement

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 462 · function

```
UE_FORCEINLINE_HINT FStructuredArchiveSlot FStructuredArchiveStream::EnterElement()
```

Возвращает результат FStructuredArchiveSlot с аргументами FStructuredArchiveSlot::EPrivateToken{}, StructuredArchive. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 462–465

```
464 Возвращает FStructuredArchiveSlot(FStructuredArchiveSlot::EPrivateToken{}, StructuredArchive)
```

<a id="sym-1230584"></a>

## FStructuredArchiveMap::EnterElement

Source/Runtime/Core/Public/Serialization/StructuredArchiveSlots.h, строка 469 · function

```
FStructuredArchiveSlot FStructuredArchiveMap::EnterElement(FString & Name)
```

AST · строки 469–473

```
471 Вызывает UE::StructuredArchive::Private::GetFormatterImpl(StructuredArchive).EnterMapElement(Name)
472 Возвращает FStructuredArchiveSlot(FStructuredArchiveSlot::EPrivateToken{}, StructuredArchive)
```

<a id="sym-1230585"></a>

## FTransactionallySafeArchiveWriter::FTransactionallySafeArchiveWriter

Source/Runtime/Core/Public/Serialization/TransactionallySafeArchiveWriter.h, строка 29 · function

```
FTransactionallySafeArchiveWriter::FTransactionallySafeArchiveWriter(TUniquePtr<FArchive> Ar)
```

AST · строки 29–34

```
29 Инициализирует — : InnerArchive(MoveTemp(Ar))
31 Вызывает check(InnerArchive)
32 Вызывает check(InnerArchive->IsSaving())
33 Вызывает SetIsSaving(true)
```

<a id="sym-1230586"></a>

## FTransactionallySafeArchiveWriter::~FTransactionallySafeArchiveWriter

Source/Runtime/Core/Public/Serialization/TransactionallySafeArchiveWriter.h, строка 36 · function

```
FTransactionallySafeArchiveWriter::~FTransactionallySafeArchiveWriter()
```

AST · строки 36–48

```
38 Если (InnerArchive && bRegisteredCommitHandler)
41   Вызывает AutoRTFM::PopOnCommitHandler(this)
42   Вызывает AutoRTFM::PushOnCommitHandler(this, [Archive = InnerArchive.Release(), WriteBuffer = MoveTemp(DeferredWrites), bFlush = bFlushRequested]() mutable { DoDeferredWrites(*Archive, WriteBuffer, bFlush); delete Archive; })
```

<a id="sym-1230587"></a>

## FTransactionallySafeArchiveWriter::~FTransactionallySafeArchiveWriter::__anonf10005d70102

Source/Runtime/Core/Public/Serialization/TransactionallySafeArchiveWriter.h, строка 43 · function

```
FTransactionallySafeArchiveWriter::~FTransactionallySafeArchiveWriter::__anonf10005d70102()
```

Лямбда AST · строки 43–46

```
42 Захват лямбды — [Archive = InnerArchive.Release(), WriteBuffer = MoveTemp(DeferredWrites), bFlush = bFlushRequested]
44 Вызывает DoDeferredWrites(*Archive, WriteBuffer, bFlush)
45 Операция — delete Archive
```

<a id="sym-1230588"></a>

## FTransactionallySafeArchiveWriter::Release

Source/Runtime/Core/Public/Serialization/TransactionallySafeArchiveWriter.h, строка 54 · function

```
TUniquePtr<FArchive> FTransactionallySafeArchiveWriter::Release()
```

AST · строки 54–58

```
56 Вызывает check(!AutoRTFM::IsTransactional())
57 Возвращает MoveTemp(InnerArchive)
```

<a id="sym-1230589"></a>

## FTransactionallySafeArchiveWriter::GetArchiveName

Source/Runtime/Core/Public/Serialization/TransactionallySafeArchiveWriter.h, строка 60 · function

```
FString FTransactionallySafeArchiveWriter::GetArchiveName() const
```

Возвращает результат InnerArchive->GetArchiveName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает InnerArchive->GetArchiveName()
```

<a id="sym-1230590"></a>

## FTransactionallySafeArchiveWriter::Seek

Source/Runtime/Core/Public/Serialization/TransactionallySafeArchiveWriter.h, строка 65 · function

```
void FTransactionallySafeArchiveWriter::Seek(int64 InPos)
```

Передаёт управление unimplemented без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает unimplemented()
```

<a id="sym-1230591"></a>

## FTransactionallySafeArchiveWriter::Tell

Source/Runtime/Core/Public/Serialization/TransactionallySafeArchiveWriter.h, строка 70 · function

```
int64 FTransactionallySafeArchiveWriter::Tell()
```

AST · строки 70–74

```
72 Вызывает unimplemented()
73 Возвращает 0
```

<a id="sym-1230592"></a>

## FTransactionallySafeArchiveWriter::Flush

Source/Runtime/Core/Public/Serialization/TransactionallySafeArchiveWriter.h, строка 77 · function

```
void FTransactionallySafeArchiveWriter::Flush()
```

AST · строки 77–89

```
79 Если (MaybeRegisterCommitHandler())
82   Записывает в bFlushRequested значение true
84 Иначе
87   Вызывает InnerArchive->Flush()
```

<a id="sym-1230593"></a>

## FTransactionallySafeArchiveWriter::Serialize

Source/Runtime/Core/Public/Serialization/TransactionallySafeArchiveWriter.h, строка 91 · function

```
void FTransactionallySafeArchiveWriter::Serialize(void * Data,int64 Num)
```

AST · строки 91–106

```
93 Вызывает check(InnerArchive)
95 Если (MaybeRegisterCommitHandler())
98   Вызывает DeferredWrites.Append(static_cast<uint8*>(Data), IntCastChecked<DeferredWriteBuffer::SizeType>(Num))
100 Иначе
103   Вызывает check(DeferredWrites.IsEmpty())
104   Вызывает InnerArchive->Serialize(Data, Num)
```

<a id="sym-1230594"></a>

## FTransactionallySafeArchiveWriter::MaybeRegisterCommitHandler

Source/Runtime/Core/Public/Serialization/TransactionallySafeArchiveWriter.h, строка 109 · function

```
bool FTransactionallySafeArchiveWriter::MaybeRegisterCommitHandler()
```

AST · строки 109–126

```
112 Если (bRegisteredCommitHandler)
115   Вызывает check(!AutoRTFM::IsIdle())
116   Возвращает true
118 Иначе
118   Если (AutoRTFM::IsTransactional())
121     Вызывает RegisterCommitHandler()
122     Возвращает true
125 Возвращает false
```

<a id="sym-1230595"></a>

## FTransactionallySafeArchiveWriter::RegisterCommitHandler

Source/Runtime/Core/Public/Serialization/TransactionallySafeArchiveWriter.h, строка 128 · function

```
void FTransactionallySafeArchiveWriter::RegisterCommitHandler()
```

AST · строки 128–138

```
130 Вызывает check(!bRegisteredCommitHandler)
131 Записывает в bRegisteredCommitHandler значение true
133 Вызывает AutoRTFM::PushOnCommitHandler(this, [this] { DoDeferredWrites(*InnerArchive, DeferredWrites, bFlushRequested); bRegisteredCommitHandler = false; })
```

<a id="sym-1230596"></a>

## FTransactionallySafeArchiveWriter::RegisterCommitHandler::__anonf10005d70202

Source/Runtime/Core/Public/Serialization/TransactionallySafeArchiveWriter.h, строка 134 · function

```
FTransactionallySafeArchiveWriter::RegisterCommitHandler::__anonf10005d70202
```

Лямбда AST · строки 134–137

```
133 Захват лямбды — [this]
135 Вызывает DoDeferredWrites(*InnerArchive, DeferredWrites, bFlushRequested)
136 Записывает в bRegisteredCommitHandler значение false
```

<a id="sym-1230597"></a>

## FTransactionallySafeArchiveWriter::DoDeferredWrites

Source/Runtime/Core/Public/Serialization/TransactionallySafeArchiveWriter.h, строка 140 · function

```
void FTransactionallySafeArchiveWriter::DoDeferredWrites(FArchive & Archive,DeferredWriteBuffer & WriteBuffer,bool & bFlushRequested)
```

AST · строки 140–150

```
142 Вызывает Archive.Serialize(WriteBuffer.GetData(), WriteBuffer.NumBytes())
143 Вызывает WriteBuffer.Reset()
145 Если (bFlushRequested)
147   Вызывает Archive.Flush()
148   Записывает в bFlushRequested значение false
```

<a id="sym-1230598"></a>

## MeasureVarUInt

Source/Runtime/Core/Public/Serialization/VarInt.h, строка 61 · function

```
uint32 MeasureVarUInt(const void * InData)
```

AST · строки 61–64

```
63 Возвращает FPlatformMath::CountLeadingZeros(uint8(~*static_cast<const uint8*>(InData))) - 23
```

<a id="sym-1230599"></a>

## MeasureVarInt

Source/Runtime/Core/Public/Serialization/VarInt.h, строка 67 · function

```
uint32 MeasureVarInt(const void * InData)
```

Возвращает результат MeasureVarUInt с аргументами InData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает MeasureVarUInt(InData)
```

<a id="sym-1230600"></a>

## MeasureVarUInt

Source/Runtime/Core/Public/Serialization/VarInt.h, строка 73 · function

```
uint32 MeasureVarUInt(uint32 InValue)
```

AST · строки 73–85

```
80 Возвращает (InValue < (uint32(1) << 28)) ? ((InValue < (uint32(1) << 14)) ? ((InValue < (uint32(1) << 7)) ? 1 : 2) : ((InValue < (uint32(1) << 21)) ? 3 : 4)) : 5
```

<a id="sym-1230601"></a>

## MeasureVarUInt

Source/Runtime/Core/Public/Serialization/VarInt.h, строка 88 · function

```
uint32 MeasureVarUInt(uint64 InValue)
```

AST · строки 88–102

```
95 Возвращает (InValue < (uint64(1) << 28)) ? ((InValue < (uint64(1) << 14)) ? ((InValue < (uint64(1) << 7)) ? 1 : 2) : ((InValue < (uint64(1) << 21)) ? 3 : 4)) : ((InValue < (uint64(1) << 42)) ? ((InValue < (uint64(1) << 35)) ? 5 : 6) : ((InValue < (uint64(1) << 49)) ? 7 : ((InValue < (uint64(1) << 56)) ? 8 : 9)))
```

<a id="sym-1230602"></a>

## MeasureVarInt

Source/Runtime/Core/Public/Serialization/VarInt.h, строка 105 · function

```
uint32 MeasureVarInt(int32 InValue)
```

AST · строки 105–108

```
107 Возвращает MeasureVarUInt(uint32((InValue >> 31) ^ (InValue << 1)))
```

<a id="sym-1230603"></a>

## MeasureVarInt

Source/Runtime/Core/Public/Serialization/VarInt.h, строка 111 · function

```
uint32 MeasureVarInt(int64 InValue)
```

AST · строки 111–114

```
113 Возвращает MeasureVarUInt(uint64((InValue >> 63) ^ (InValue << 1)))
```

<a id="sym-1230604"></a>

## ReadVarUInt

Source/Runtime/Core/Public/Serialization/VarInt.h, строка 123 · function

```
uint64 ReadVarUInt(const void * InData,uint32 & OutByteCount)
```

AST · строки 123–143

```
125 Объявляет — const uint32 ByteCount = MeasureVarUInt(InData);
126 Записывает в OutByteCount значение ByteCount
128 Объявляет — const uint8* InBytes = static_cast<const uint8*>(InData);
129 Объявляет — uint64 Value = *InBytes++ & uint8(0xff >> ByteCount);
130 Выбор ветви — switch (ByteCount - 1)
132   Ветка 8
132     Обновляет Value операцией <<= с 8
132     Обновляет Value операцией |= с *InBytes++
133   Ветка 7
133     Обновляет Value операцией <<= с 8
133     Обновляет Value операцией |= с *InBytes++
134   Ветка 6
134     Обновляет Value операцией <<= с 8
134     Обновляет Value операцией |= с *InBytes++
135   Ветка 5
135     Обновляет Value операцией <<= с 8
135     Обновляет Value операцией |= с *InBytes++
136   Ветка 4
136     Обновляет Value операцией <<= с 8
136     Обновляет Value операцией |= с *InBytes++
137   Ветка 3
137     Обновляет Value операцией <<= с 8
137     Обновляет Value операцией |= с *InBytes++
138   Ветка 2
138     Обновляет Value операцией <<= с 8
138     Обновляет Value операцией |= с *InBytes++
139   Ветка 1
139     Обновляет Value операцией <<= с 8
139     Обновляет Value операцией |= с *InBytes++
140   Ветка default
141     Возвращает Value
```

<a id="sym-1230605"></a>

## ReadVarInt

Source/Runtime/Core/Public/Serialization/VarInt.h, строка 152 · function

```
int64 ReadVarInt(const void * InData,uint32 & OutByteCount)
```

AST · строки 152–156

```
154 Объявляет — const uint64 Value = ReadVarUInt(InData, OutByteCount);
155 Возвращает -int64(Value & 1) ^ int64(Value >> 1)
```

<a id="sym-1230606"></a>

## WriteVarUInt

Source/Runtime/Core/Public/Serialization/VarInt.h, строка 165 · function

```
uint32 WriteVarUInt(uint32 InValue,void * OutData)
```

AST · строки 165–179

```
167 Объявляет — const uint32 ByteCount = MeasureVarUInt(InValue);
168 Объявляет — uint8* OutBytes = static_cast<uint8*>(OutData) + ByteCount - 1;
169 Выбор ветви — switch (ByteCount - 1)
171   Ветка 4
171     Записывает в *OutBytes-- значение uint8(InValue)
171     Обновляет InValue операцией >>= с 8
172   Ветка 3
172     Записывает в *OutBytes-- значение uint8(InValue)
172     Обновляет InValue операцией >>= с 8
173   Ветка 2
173     Записывает в *OutBytes-- значение uint8(InValue)
173     Обновляет InValue операцией >>= с 8
174   Ветка 1
174     Записывает в *OutBytes-- значение uint8(InValue)
174     Обновляет InValue операцией >>= с 8
175   Ветка default
175     Выходит из ближайшего цикла или switch — break;
177 Записывает в *OutBytes значение uint8(0xff << (9 - ByteCount)) | uint8(InValue)
178 Возвращает ByteCount
```

<a id="sym-1230607"></a>

## WriteVarUInt

Source/Runtime/Core/Public/Serialization/VarInt.h, строка 188 · function

```
uint32 WriteVarUInt(uint64 InValue,void * OutData)
```

AST · строки 188–206

```
190 Объявляет — const uint32 ByteCount = MeasureVarUInt(InValue);
191 Объявляет — uint8* OutBytes = static_cast<uint8*>(OutData) + ByteCount - 1;
192 Выбор ветви — switch (ByteCount - 1)
194   Ветка 8
194     Записывает в *OutBytes-- значение uint8(InValue)
194     Обновляет InValue операцией >>= с 8
195   Ветка 7
195     Записывает в *OutBytes-- значение uint8(InValue)
195     Обновляет InValue операцией >>= с 8
196   Ветка 6
196     Записывает в *OutBytes-- значение uint8(InValue)
196     Обновляет InValue операцией >>= с 8
197   Ветка 5
197     Записывает в *OutBytes-- значение uint8(InValue)
197     Обновляет InValue операцией >>= с 8
198   Ветка 4
198     Записывает в *OutBytes-- значение uint8(InValue)
198     Обновляет InValue операцией >>= с 8
199   Ветка 3
199     Записывает в *OutBytes-- значение uint8(InValue)
199     Обновляет InValue операцией >>= с 8
200   Ветка 2
200     Записывает в *OutBytes-- значение uint8(InValue)
200     Обновляет InValue операцией >>= с 8
201   Ветка 1
201     Записывает в *OutBytes-- значение uint8(InValue)
201     Обновляет InValue операцией >>= с 8
202   Ветка default
202     Выходит из ближайшего цикла или switch — break;
204 Записывает в *OutBytes значение uint8(0xff << (9 - ByteCount)) | uint8(InValue)
205 Возвращает ByteCount
```

<a id="sym-1230608"></a>

## WriteVarInt

Source/Runtime/Core/Public/Serialization/VarInt.h, строка 209 · function

```
uint32 WriteVarInt(int32 InValue,void * OutData)
```

AST · строки 209–213

```
211 Объявляет — const uint32 Value = uint32((InValue >> 31) ^ (InValue << 1));
212 Возвращает WriteVarUInt(Value, OutData)
```

<a id="sym-1230609"></a>

## WriteVarInt

Source/Runtime/Core/Public/Serialization/VarInt.h, строка 216 · function

```
uint32 WriteVarInt(int64 InValue,void * OutData)
```

AST · строки 216–220

```
218 Объявляет — const uint64 Value = uint64((InValue >> 63) ^ (InValue << 1));
219 Возвращает WriteVarUInt(Value, OutData)
```

<a id="sym-1230610"></a>

## ReadVarIntFromArchive

Source/Runtime/Core/Public/Serialization/VarInt.h, строка 224 · prototype

```
int64 ReadVarIntFromArchive(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202997)

<a id="sym-1230611"></a>

## WriteVarIntToArchive

Source/Runtime/Core/Public/Serialization/VarInt.h, строка 225 · prototype

```
void WriteVarIntToArchive(FArchive & Ar,int64 Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202998)

<a id="sym-1230612"></a>

## SerializeVarInt

Source/Runtime/Core/Public/Serialization/VarInt.h, строка 226 · prototype

```
void SerializeVarInt(FArchive & Ar,int64 & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202999)

<a id="sym-1230613"></a>

## ReadVarUIntFromArchive

Source/Runtime/Core/Public/Serialization/VarInt.h, строка 228 · prototype

```
uint64 ReadVarUIntFromArchive(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1203.md#sym-1203000)

<a id="sym-1230614"></a>

## WriteVarUIntToArchive

Source/Runtime/Core/Public/Serialization/VarInt.h, строка 229 · prototype

```
void WriteVarUIntToArchive(FArchive & Ar,uint64 Value)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203001)

<a id="sym-1230615"></a>

## SerializeVarUInt

Source/Runtime/Core/Public/Serialization/VarInt.h, строка 230 · prototype

```
void SerializeVarUInt(FArchive & Ar,uint64 & Value)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203002)

<a id="sym-1230616"></a>

## TUnderlyingArchiveContainer::TUnderlyingArchiveContainer

Source/Runtime/Core/Public/Serialization/VersionedArchive.h, строка 16 · function

```
TUnderlyingArchiveContainer::TUnderlyingArchiveContainer(ArgsType &&...Args)
```

AST · строки 16–19

```
17 Инициализирует — : Ar(Forward<ArgsType>(Args)...)
18 Пустое тело функции.
```

<a id="sym-1230617"></a>

## TVersionedReader::TVersionedReader

Source/Runtime/Core/Public/Serialization/VersionedArchive.h, строка 28 · function

```
TVersionedReader::TVersionedReader(ArgsType &&...Args)
```

AST · строки 28–50

```
29 Инициализирует — : TUnderlyingArchiveContainer<T>(Forward<ArgsType>(Args)...) , FArchiveProxy(this->Ar)
33 Объявляет — FCustomVersionContainer CustomVersions;
36 Объявляет — int64 VersionOffset = 0;
37 Операция — *this << VersionOffset
40 Объявляет — int64 ReturnOffset = this->Tell();
41 Вызывает checkf(ReturnOffset != INDEX_NONE, TEXT("Underlying FArchive must support Seek/Tell to use TVersionnedReader"))
44 Вызывает this->Seek(VersionOffset)
45 Вызывает CustomVersions.Serialize(*this)
46 Вызывает this->SetCustomVersions(CustomVersions)
49 Вызывает this->Seek(ReturnOffset)
```

<a id="sym-1230618"></a>

## TVersionedWriter::TVersionedWriter

Source/Runtime/Core/Public/Serialization/VersionedArchive.h, строка 61 · function

```
TVersionedWriter::TVersionedWriter(ArgsType &&...Args)
```

AST · строки 61–69

```
62 Инициализирует — : TUnderlyingArchiveContainer<T>(Forward<ArgsType>(Args)...) , FArchiveProxy(this->Ar)
66 Записывает в VersionOffset значение this->Tell()
67 Вызывает checkf(VersionOffset != INDEX_NONE, TEXT("Underlying FArchive must support Seek/Tell to use TVersionnedWriter"))
68 Операция — *this << VersionOffset
```

<a id="sym-1230619"></a>

## TVersionedWriter::~TVersionedWriter

Source/Runtime/Core/Public/Serialization/VersionedArchive.h, строка 71 · function

```
TVersionedWriter::~TVersionedWriter()
```

AST · строки 71–84

```
74 Объявляет — FCustomVersionContainer CustomVersions;
75 Записывает в CustomVersions значение this->GetCustomVersions()
78 Объявляет — int64 CurrentOffset = this->Tell();
79 Вызывает CustomVersions.Serialize(*this)
82 Вызывает this->Seek(VersionOffset)
83 Операция — *this << CurrentOffset
```

<a id="sym-1230620"></a>

## FDynamicStats::CreateStatId

Source/Runtime/Core/Public/Stats/DynamicStats.h, строка 24 · function

```
TStatId FDynamicStats::CreateStatId(const FString & StatNameOrDescription)
```

AST · строки 24–31

```
26 Ветка препроцессора — #if STATS
27   Возвращает CreateStatIdInternal<TStatGroup>(FName(*StatNameOrDescription), EStatDataType::ST_int64, true)
28   Ветка препроцессора — #else
29     Возвращает TStatId()
```

<a id="sym-1230621"></a>

## FDynamicStats::CreateStatIdInt64

Source/Runtime/Core/Public/Stats/DynamicStats.h, строка 34 · function

```
TStatId FDynamicStats::CreateStatIdInt64(const FString & StatNameOrDescription,bool bIsAccumulator=false)
```

AST · строки 34–41

```
36 Ветка препроцессора — #if STATS
37   Возвращает CreateStatIdInternal<TStatGroup>(FName(*StatNameOrDescription), EStatDataType::ST_int64, false, !bIsAccumulator)
38   Ветка препроцессора — #else
39     Возвращает TStatId()
```

<a id="sym-1230622"></a>

## FDynamicStats::CreateStatIdDouble

Source/Runtime/Core/Public/Stats/DynamicStats.h, строка 44 · function

```
TStatId FDynamicStats::CreateStatIdDouble(const FString & StatNameOrDescription,bool bIsAccumulator=false)
```

AST · строки 44–51

```
46 Ветка препроцессора — #if STATS
47   Возвращает CreateStatIdInternal<TStatGroup>(FName(*StatNameOrDescription), EStatDataType::ST_double, false, !bIsAccumulator)
48   Ветка препроцессора — #else
49     Возвращает TStatId()
```

<a id="sym-1230623"></a>

## FDynamicStats::CreateStatId

Source/Runtime/Core/Public/Stats/DynamicStats.h, строка 54 · function

```
TStatId FDynamicStats::CreateStatId(const FName StatNameOrDescription,bool IsTimer=true)
```

AST · строки 54–61

```
56 Ветка препроцессора — #if STATS
57   Возвращает CreateStatIdInternal<TStatGroup>(StatNameOrDescription, EStatDataType::ST_int64, IsTimer)
58   Ветка препроцессора — #else
59     Возвращает TStatId()
```

<a id="sym-1230624"></a>

## FDynamicStats::CreateMemoryStatId

Source/Runtime/Core/Public/Stats/DynamicStats.h, строка 64 · function

```
TStatId FDynamicStats::CreateMemoryStatId(const FString & StatNameOrDescription,FPlatformMemory::EMemoryCounterRegion MemRegion=FPlatformMemory::MCR_Physical)
```

AST · строки 64–71

```
66 Ветка препроцессора — #if STATS
67   Возвращает CreateMemoryStatIdInternal<TStatGroup>(FName(*StatNameOrDescription), MemRegion)
68   Ветка препроцессора — #else
69     Возвращает TStatId()
```

<a id="sym-1230625"></a>

## FDynamicStats::CreateMemoryStatId

Source/Runtime/Core/Public/Stats/DynamicStats.h, строка 74 · function

```
TStatId FDynamicStats::CreateMemoryStatId(const FName StatNameOrDescription,FPlatformMemory::EMemoryCounterRegion MemRegion=FPlatformMemory::MCR_Physical)
```

AST · строки 74–81

```
76 Ветка препроцессора — #if STATS
77   Возвращает CreateMemoryStatIdInternal<TStatGroup>(StatNameOrDescription, MemRegion)
78   Ветка препроцессора — #else
79     Возвращает TStatId()
```

<a id="sym-1230626"></a>

## FDynamicStats::CreateStatIdInternal

Source/Runtime/Core/Public/Stats/DynamicStats.h, строка 86 · function

```
TStatId FDynamicStats::CreateStatIdInternal(const FName StatNameOrDescription,EStatDataType::Type Type,bool IsTimer,bool bClearEveryFrame=true)
```

AST · строки 86–92

```
88 Возвращает AutoRTFM::Open([&] { return CreateStatIdInternalInTheOpen<TStatGroup>(StatNameOrDescription, Type, IsTimer, bClearEveryFrame); })
```

<a id="sym-1230627"></a>

## FDynamicStats::CreateStatIdInternal::__anon697707660102

Source/Runtime/Core/Public/Stats/DynamicStats.h, строка 89 · function

```
FDynamicStats::CreateStatIdInternal::__anon697707660102
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [&]
90 Возвращает CreateStatIdInternalInTheOpen<TStatGroup>(StatNameOrDescription, Type, IsTimer, bClearEveryFrame)
```

<a id="sym-1230628"></a>

## FDynamicStats::CreateStatIdInternalInTheOpen

Source/Runtime/Core/Public/Stats/DynamicStats.h, строка 95 · function

```
AUTORTFM_DISABLE TStatId FDynamicStats::CreateStatIdInternalInTheOpen(const FName StatNameOrDescription,EStatDataType::Type Type,bool IsTimer,bool bClearEveryFrame)
```

AST · строки 95–110

```
97 Вызывает FStartupMessages::Get().AddMetadata(StatNameOrDescription, nullptr, TStatGroup::GetGroupName(), TStatGroup::GetGroupCategory(), TStatGroup::GetDescription(), bClearEveryFrame, Type, IsTimer, false)
103 Объявляет — TStatId StatID = IStatGroupEnableManager::Get().GetHighPerformanceEnableForStat(StatNameOrDescription, TStatGroup::GetGroupName(), TStatGroup::GetGroupCategory(), TStatGroup::DefaultEnable, bClearEveryFrame, Type, nullptr, IsTimer, false);
109 Возвращает StatID
```

<a id="sym-1230629"></a>

## FDynamicStats::CreateMemoryStatIdInternal

Source/Runtime/Core/Public/Stats/DynamicStats.h, строка 113 · function

```
TStatId FDynamicStats::CreateMemoryStatIdInternal(const FName StatNameOrDescription,FPlatformMemory::EMemoryCounterRegion MemRegion=FPlatformMemory::MCR_Physical)
```

AST · строки 113–119

```
115 Возвращает AutoRTFM::Open([&] { return CreateMemoryStatIdInternalInTheOpen<TStatGroup>(StatNameOrDescription, MemRegion); })
```

<a id="sym-1230630"></a>

## FDynamicStats::CreateMemoryStatIdInternal::__anon697707660202

Source/Runtime/Core/Public/Stats/DynamicStats.h, строка 116 · function

```
FDynamicStats::CreateMemoryStatIdInternal::__anon697707660202
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [&]
117 Возвращает CreateMemoryStatIdInternalInTheOpen<TStatGroup>(StatNameOrDescription, MemRegion)
```

<a id="sym-1230631"></a>

## FDynamicStats::CreateMemoryStatIdInternalInTheOpen

Source/Runtime/Core/Public/Stats/DynamicStats.h, строка 122 · function

```
AUTORTFM_DISABLE TStatId FDynamicStats::CreateMemoryStatIdInternalInTheOpen(const FName StatNameOrDescription,FPlatformMemory::EMemoryCounterRegion MemRegion=FPlatformMemory::MCR_Physical)
```

AST · строки 122–137

```
124 Вызывает FStartupMessages::Get().AddMetadata(StatNameOrDescription, *StatNameOrDescription.ToString(), TStatGroup::GetGroupName(), TStatGroup::GetGroupCategory(), TStatGroup::GetDescription(), false, EStatDataType::ST_int64, false, false, MemRegion)
130 Объявляет — TStatId StatID = IStatGroupEnableManager::Get().GetHighPerformanceEnableForStat(StatNameOrDescription, TStatGroup::GetGroupName(), TStatGroup::GetGroupCategory(), TStatGroup::DefaultEnable, false, EStatDataType::ST_int64, *StatNameOrDescription.ToString(), false, false, MemRegion);
136 Возвращает StatID
```

<a id="sym-1230632"></a>

## UE::Stats::FHitchTrackingStatScope::FHitchTrackingStatScope

Source/Runtime/Core/Public/Stats/HitchTrackingStatScope.h, строка 21 · function

```
UE_FORCEINLINE_HINT UE::Stats::FHitchTrackingStatScope::FHitchTrackingStatScope(const PROFILER_CHAR * InStat)
```

AST · строки 21–24

```
23 Записывает в StatString значение GHitchDetected ? nullptr : InStat
```

<a id="sym-1230633"></a>

## UE::Stats::FHitchTrackingStatScope::~FHitchTrackingStatScope

Source/Runtime/Core/Public/Stats/HitchTrackingStatScope.h, строка 26 · function

```
UE::Stats::FHitchTrackingStatScope::~FHitchTrackingStatScope()
```

AST · строки 26–32

```
28 Если (GHitchDetected && StatString)
30   Вызывает ReportHitch()
```

<a id="sym-1230634"></a>

## UE::Stats::FHitchTrackingStatScope::ReportHitch

Source/Runtime/Core/Public/Stats/HitchTrackingStatScope.h, строка 34 · prototype

```
void UE::Stats::FHitchTrackingStatScope::ReportHitch()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203003)

<a id="sym-1230635"></a>

## TStatId::TStatId

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 27 · function

```
TStatId::TStatId()
```

Границы Ctags · строки 27–30

```
29 Пустое тело функции.
```

<a id="sym-1230636"></a>

## TStatId::TStatId

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 32 · function

```
TStatId::TStatId(const PROFILER_CHAR * InString)
```

Границы Ctags · строки 32–35

```
34 Пустое тело функции.
```

<a id="sym-1230637"></a>

## TStatId::GetName

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 37 · function

```
const PROFILER_CHAR * TStatId::GetName() const
```

AST · строки 37–40

```
39 Возвращает StatString
```

<a id="sym-1230638"></a>

## TStatId::IsValidStat

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 42 · function

```
bool TStatId::IsValidStat() const
```

Результат определяет оператор != для левого операнда StatString и правого операнда nullptr.

AST · строки 42–45

```
44 Возвращает StatString != nullptr
```

<a id="sym-1230639"></a>

## TStatId::operator ==

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 47 · function

```
bool TStatId::operator ==(TStatId Other) const
```

Результат определяет оператор == для левого операнда StatString и правого операнда Other.StatString.

AST · строки 47–50

```
49 Возвращает StatString == Other.StatString
```

<a id="sym-1230640"></a>

## TStatId::operator !=

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 52 · function

```
bool TStatId::operator !=(TStatId Other) const
```

Результат определяет оператор != для левого операнда StatString и правого операнда Other.StatString.

AST · строки 52–55

```
54 Возвращает StatString != Other.StatString
```

<a id="sym-1230641"></a>

## UE::Stats::Private::FCheckedStat::MakeValid

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 68 · function

```
FCheckedStat UE::Stats::Private::FCheckedStat::MakeValid(const PROFILER_CHAR * InStatString)
```

AST · строки 68–71

```
70 Возвращает FCheckedStat{ InStatString, true }
```

<a id="sym-1230642"></a>

## UE::Stats::Private::FCheckedStat::MakeInvalid

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 73 · function

```
FCheckedStat UE::Stats::Private::FCheckedStat::MakeInvalid(const PROFILER_CHAR * InStatString)
```

AST · строки 73–76

```
75 Возвращает FCheckedStat{ InStatString, false }
```

<a id="sym-1230643"></a>

## UE::Stats::Private::FCheckedStat::operator TStatId

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 79 · function

```
UE::Stats::Private::FCheckedStat::operator TStatId() const
```

Границы Ctags · строки 79–83

```
82 Возвращает bIsValid ? TStatId(StatString) : TStatId{}
```

<a id="sym-1230644"></a>

## UE::Stats::Private::FCheckedStat::GetName

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 86 · function

```
const PROFILER_CHAR * UE::Stats::Private::FCheckedStat::GetName() const
```

AST · строки 86–89

```
88 Возвращает StatString
```

<a id="sym-1230645"></a>

## UE::Stats::Private::FCheckedStat::IsValidStat

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 92 · function

```
bool UE::Stats::Private::FCheckedStat::IsValidStat() const
```

AST · строки 92–95

```
94 Возвращает bIsValid
```

<a id="sym-1230646"></a>

## UE::Stats::Private::FCheckedStat::FCheckedStat

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 98 · function

```
UE::Stats::Private::FCheckedStat::FCheckedStat(const PROFILER_CHAR * InStatString,bool bValidStat)
```

AST · строки 98–102

```
99 Инициализирует — : StatString(InStatString) , bIsValid(bValidStat)
101 Пустое тело функции.
```

<a id="sym-1230647"></a>

## UE::Stats::Private::TScopeCycleCounterBase::TScopeCycleCounterBase

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 112 · function

```
UE::Stats::Private::TScopeCycleCounterBase::TScopeCycleCounterBase(const StatIdType & InStatId)
```

Границы Ctags с фрагментами · строки 112–126

```
117 Если (DerivedScopeCounterType::CanEmitStat(InStatId))
119   Операция — UE_AUTORTFM_OPEN { DerivedScopeCounterType::BeginNamedEvent(InStatId.GetName())
122   Записывает в bPop значение true
123 Операция — ;
124 Вызывает AutoRTFM::PushOnAbortHandler(this, []() { FPlatformMisc::EndNamedEvent(); })
```

<a id="sym-1230648"></a>

## UE::Stats::Private::TScopeCycleCounterBase::TScopeCycleCounterBase::__anon03dfb5810102

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 124 · function

```
UE::Stats::Private::TScopeCycleCounterBase::TScopeCycleCounterBase::__anon03dfb5810102()
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — []
124 Вызывает FPlatformMisc::EndNamedEvent()
```

<a id="sym-1230649"></a>

## UE::Stats::Private::TScopeCycleCounterBase::~TScopeCycleCounterBase

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 128 · function

```
UE::Stats::Private::TScopeCycleCounterBase::~TScopeCycleCounterBase()
```

AST с фрагментами · строки 128–138

```
130 Если (bPop)
132   Вызывает AutoRTFM::PopOnAbortHandler(this)
133   Операция — UE_AUTORTFM_OPEN { FPlatformMisc::EndNamedEvent(); }
```

<a id="sym-1230650"></a>

## UE::Stats::Private::TScopeCycleCounterBase::CanEmitStat

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 140 · function

```
bool UE::Stats::Private::TScopeCycleCounterBase::CanEmitStat(const TStatId & Stat)
```

AST · строки 140–143

```
142 Возвращает Stat.IsValidStat() && GCycleStatsShouldEmitNamedEvents > 0
```

<a id="sym-1230651"></a>

## UE::Stats::Private::FScopeCycleCounterStatic::FScopeCycleCounterStatic

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 161 · function

```
UE::Stats::Private::FScopeCycleCounterStatic::FScopeCycleCounterStatic(const FCheckedStat & InStatId)
```

Границы Ctags · строки 161–164

```
163 Пустое тело функции.
```

<a id="sym-1230652"></a>

## UE::Stats::Private::FScopeCycleCounterStatic::CanEmitStat

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 166 · function

```
bool UE::Stats::Private::FScopeCycleCounterStatic::CanEmitStat(const FCheckedStat & Stat)
```

Возвращает результат Stat.IsValidStat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–171

```
170 Возвращает Stat.IsValidStat()
```

<a id="sym-1230653"></a>

## UE::Stats::Private::FScopeCycleCounterStatic::BeginNamedEvent

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 173 · function

```
void UE::Stats::Private::FScopeCycleCounterStatic::BeginNamedEvent(TNotNull<const PROFILER_CHAR * const> StatName)
```

AST · строки 173–180

```
175 Ветка препроцессора — #if PLATFORM_IMPLEMENTS_BeginNamedEventStatic
176   Вызывает FPlatformMisc::BeginNamedEventStatic(FColor(0), StatName)
177   Ветка препроцессора — #else
178     Вызывает FPlatformMisc::BeginNamedEvent(FColor(0), StatName)
```

<a id="sym-1230654"></a>

## FScopeCycleCounter::FScopeCycleCounter

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 198 · function

```
FScopeCycleCounter::FScopeCycleCounter(TStatId InStatId,EStatFlags,bool bAlways=false)
```

Границы Ctags · строки 198–201

```
200 Пустое тело функции.
```

<a id="sym-1230655"></a>

## FScopeCycleCounter::FScopeCycleCounter

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 204 · function

```
FScopeCycleCounter::FScopeCycleCounter(TStatId InStatId,bool bAlways=false)
```

AST · строки 204–207

```
206 Пустое тело функции.
```

<a id="sym-1230656"></a>

## FScopeCycleCounter::BeginNamedEvent

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 209 · function

```
void FScopeCycleCounter::BeginNamedEvent(TNotNull<const PROFILER_CHAR * const> StatName)
```

AST · строки 209–212

```
211 Вызывает FPlatformMisc::BeginNamedEvent(FColor(0), StatName)
```

<a id="sym-1230657"></a>

## UE::Stats::Private::FDefaultGroupData::GetName

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 227 · function

```
const PROFILER_CHAR * UE::Stats::Private::FDefaultGroupData::GetName()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 227–230

```
229 Возвращает nullptr
```

<a id="sym-1230658"></a>

## UE::Stats::Private::FDefaultGroupData::GetNameHash

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 231 · function

```
uint32 UE::Stats::Private::FDefaultGroupData::GetNameHash()
```

AST · строки 231–234

```
233 Возвращает 0
```

<a id="sym-1230659"></a>

## UE::Stats::Private::FDefaultGroupData::IsCompileTimeEnable

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 236 · function

```
bool UE::Stats::Private::FDefaultGroupData::IsCompileTimeEnable()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 236–239

```
238 Возвращает true
```

<a id="sym-1230660"></a>

## UE::Stats::Private::FDefaultStatData::GetName

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 247 · function

```
const PROFILER_CHAR * UE::Stats::Private::FDefaultStatData::GetName()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 247–250

```
249 Возвращает nullptr
```

<a id="sym-1230661"></a>

## UE::Stats::Private::FDefaultStatData::GetFlags

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 251 · function

```
EStatFlags UE::Stats::Private::FDefaultStatData::GetFlags()
```

AST · строки 251–254

```
253 Возвращает EStatFlags::None
```

<a id="sym-1230662"></a>

## UE::Stats::Private::IsStatEnabled

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 311 · function

```
bool UE::Stats::Private::IsStatEnabled(uint32 StatNameHash,uint32 GroupNameHash=0)
```

AST · строки 311–336

```
313 Если (!GroupDataType::IsCompileTimeEnable())
315   Возвращает false
317 Иначе
319   Если (EnumHasAnyFlags(StatDataType::GetFlags(), EStatFlags::Verbose))
321     Если (!GShouldEmitVerboseNamedEvents)
323       Возвращает false
327   Ветка препроцессора — #if UE_STATS_ALLOW_PER_THREAD_IGNORELIST
328     Объявляет — const uint32 GroupHash = GroupNameHash != 0 ? GroupNameHash : GroupDataType::GetNameHash();
329     Если (UE::Stats::IsStatOrGroupIgnoredOnCurrentThread(StatNameHash, GroupHash))
331       Возвращает false
334   Возвращает true
```

<a id="sym-1230663"></a>

## UE::Stats::Private::GetStatIfEnabled

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 346 · function

```
FCheckedStat UE::Stats::Private::GetStatIfEnabled(TNotNull<const PROFILER_CHAR * > StatName,uint32 StatNameHash,uint32 GroupNameHash=0)
```

AST · строки 346–355

```
349 Если (GCycleStatsShouldEmitNamedEvents > 0 && IsStatEnabled<StatDataType, GroupDataType>(StatNameHash, GroupNameHash))
352   Возвращает FCheckedStat::MakeValid(StatName)
354 Возвращает FCheckedStat::MakeInvalid(StatName)
```

<a id="sym-1230664"></a>

## UE::Stats::Private::GetStatIfEnabled

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 359 · function

```
FCheckedStat UE::Stats::Private::GetStatIfEnabled(TNotNull<const PROFILER_CHAR * > StatName,bool bCondition,uint32 StatNameHash,uint32 GroupNameHash=0)
```

AST · строки 359–367

```
361 Если (bCondition)
363   Возвращает GetStatIfEnabled<StatDataType, GroupDataType>(StatName, StatNameHash, GroupNameHash)
366 Возвращает FCheckedStat::MakeInvalid(nullptr)
```

<a id="sym-1230665"></a>

## TStatId::IsValidStat

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 418 · function

```
bool TStatId::IsValidStat() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 418–421

```
420 Возвращает false
```

<a id="sym-1230666"></a>

## FScopeCycleCounter::FScopeCycleCounter

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 427 · function

```
FScopeCycleCounter::FScopeCycleCounter(TStatId,EStatFlags,bool bAlways=false)
```

AST · строки 427–429

```
428 Пустое тело функции.
```

<a id="sym-1230667"></a>

## FScopeCycleCounter::FScopeCycleCounter

Source/Runtime/Core/Public/Stats/LightweightStats.h, строка 430 · function

```
FScopeCycleCounter::FScopeCycleCounter(TStatId,bool bAlways=false)
```

AST · строки 430–432

```
431 Пустое тело функции.
```

<a id="sym-1230668"></a>

## UE::Stats::InitializeIgnoreList

Source/Runtime/Core/Public/Stats/StatIgnoreList.h, строка 39 · prototype

```
void UE::Stats::InitializeIgnoreList()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203007)

Комментарий исходника

```
Loads the ignored stats/groups from the engine config and initializes the ignore list.
IsStatIgnored/IsStatOrGroupIgnored will always return false until this initialization has occured.

Example config setup:
[Stats.PerThreadIgnoreList]
IgnoreListEnabled=true ; enable the system
IgnoredStats=STAT_MyStat:GameThread|RenderingThread ; ignore STAT_MyStat on the GameThread and RenderingThread.
+IgnoredStats=STAT_MyOtherStat:RhiThread
IgnoredGroups=STATGROUP_Object:AsyncLoadingThread ; Ignore this entire group on the AsyncLoadingThread.
+IgnoredGroups=STATGROUP_ObjectVerbose:AsyncLoadingThread

See NamedThreadMap in StatIgnoreList.cpp for the full list of valid threads.
```

<a id="sym-1230669"></a>

## UE::Stats::IsStatOrGroupIgnoredOnCurrentThread

Source/Runtime/Core/Public/Stats/StatIgnoreList.h, строка 52 · prototype

```
bool UE::Stats::IsStatOrGroupIgnoredOnCurrentThread(uint32 StatNameHash,uint32 GroupNameHash=0)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203010)

Комментарий исходника

```
Returns true if the stat is ignored on this thread.

NOTE: This API is only meant to be called internally by the various STAT macros.

The stat is identified by the FNV1a hash of its name rather than the raw string for sake of performance.
You can use UE::HashStringFNV1a32 to generate this hash, or use UE_STATS_HASH_NAME to calculate it at compile time.

@param StatNameHash: The 32-bit FNV1a hash of the stat name.
@param GroupNameHash: The 32-bit FNV1a hash of the group name this stat is part of, or 0 to skip checking the group.
```

<a id="sym-1230670"></a>

## UE::Stats::DirectStatsCommand

Source/Runtime/Core/Public/Stats/StatsCommand.h, строка 12 · prototype

```
bool UE::Stats::DirectStatsCommand(const TCHAR * Cmd,bool bBlockForCompletion=false,FOutputDevice * Ar=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203063)

Комментарий исходника

```
Pass a console command directly to the stats system, return true if it is known command, false means it might be a stats command
```

<a id="sym-1230671"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/Stats/StatsCommon.h, строка 40 · prototype

```
ENUM_CLASS_FLAGS(EStatFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1230672"></a>

## ParseTypedValue

Source/Runtime/Core/Public/Stats/StatsData.h, строка 82 · function

```
void ParseTypedValue(const TCHAR * Stream,const TCHAR * Match,T & Out)
```

AST · строки 82–89

```
84 Объявляет — TCHAR Temp[64] = TEXT( "" );
85 Если ( FParse::Value( Stream, Match, Temp, UE_ARRAY_COUNT( Temp ) ) )
87   Вызывает LexFromString( Out, Temp )
```

<a id="sym-1230673"></a>

## TParsedValueWithDefault::TParsedValueWithDefault

Source/Runtime/Core/Public/Stats/StatsData.h, строка 99 · function

```
TParsedValueWithDefault::TParsedValueWithDefault(const TCHAR * Stream,const TCHAR * Match,const T & Default)
```

AST · строки 99–106

```
100 Инициализирует — : Value( Default )
102 Если (Stream && Match)
104   Вызывает ParseTypedValue<T>( Stream, Match, Value )
```

<a id="sym-1230674"></a>

## TParsedValueWithDefault::Get

Source/Runtime/Core/Public/Stats/StatsData.h, строка 108 · function

```
const T & TParsedValueWithDefault::Get() const
```

Границы Ctags · строки 108–111

```
110 Возвращает Value
```

<a id="sym-1230675"></a>

## TParsedValueWithDefault::Set

Source/Runtime/Core/Public/Stats/StatsData.h, строка 113 · function

```
void TParsedValueWithDefault::Set(const T & NewValue)
```

Выполняет присваивание Value из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–116

```
115 Записывает в Value значение NewValue
```

<a id="sym-1230676"></a>

## FStatNameComparer::operator ()

Source/Runtime/Core/Public/Stats/StatsData.h, строка 151 · function

```
bool FStatNameComparer::operator ()(const T & A,const T & B) const
```

AST · строки 151–155

```
153 Вызывает check(0)
154 Возвращает 0
```

<a id="sym-1230677"></a>

## FStatDurationComparer::operator ()

Source/Runtime/Core/Public/Stats/StatsData.h, строка 162 · function

```
bool FStatDurationComparer::operator ()(const T & A,const T & B) const
```

AST · строки 162–166

```
164 Вызывает check(0)
165 Возвращает 0
```

<a id="sym-1230678"></a>

## FStatCallCountComparer::operator ()

Source/Runtime/Core/Public/Stats/StatsData.h, строка 173 · function

```
bool FStatCallCountComparer::operator ()(const T & A,const T & B) const
```

AST · строки 173–177

```
175 Вызывает check(0)
176 Возвращает 0
```

<a id="sym-1230679"></a>

## FStatNameComparer::operator ()

Source/Runtime/Core/Public/Stats/StatsData.h, строка 184 · function

```
UE_FORCEINLINE_HINT bool FStatNameComparer::operator ()(const FStatMessage & A,const FStatMessage & B) const
```

AST · строки 184–187

```
186 Возвращает A.NameAndInfo.GetRawName().Compare( B.NameAndInfo.GetRawName() ) < 0
```

<a id="sym-1230680"></a>

## FStatDurationComparer::operator ()

Source/Runtime/Core/Public/Stats/StatsData.h, строка 194 · function

```
bool FStatDurationComparer::operator ()(const FStatMessage & A,const FStatMessage & B) const
```

AST · строки 194–199

```
196 Объявляет — const uint32 DurationA = FromPackedCallCountDuration_Duration( A.GetValue_int64() );
197 Объявляет — const uint32 DurationB = FromPackedCallCountDuration_Duration( B.GetValue_int64() );
198 Возвращает DurationA == DurationB ? FStatNameComparer<FStatMessage>()(A,B) : DurationA > DurationB
```

<a id="sym-1230681"></a>

## FStatCallCountComparer::operator ()

Source/Runtime/Core/Public/Stats/StatsData.h, строка 206 · function

```
bool FStatCallCountComparer::operator ()(const FStatMessage & A,const FStatMessage & B) const
```

AST · строки 206–211

```
208 Объявляет — const uint32 CallCountA = FromPackedCallCountDuration_CallCount( A.GetValue_int64() );
209 Объявляет — const uint32 CallCountB = FromPackedCallCountDuration_CallCount( B.GetValue_int64() );
210 Возвращает CallCountA == CallCountB ? FStatNameComparer<FStatMessage>()(A,B) : CallCountA > CallCountB
```

<a id="sym-1230682"></a>

## FStatPacketArray::~FStatPacketArray

Source/Runtime/Core/Public/Stats/StatsData.h, строка 222 · function

```
FStatPacketArray::~FStatPacketArray()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает Empty()
```

<a id="sym-1230683"></a>

## FStatPacketArray::Empty

Source/Runtime/Core/Public/Stats/StatsData.h, строка 228 · prototype

```
void FStatPacketArray::Empty()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203094)

Комментарий исходника

```
Deletes all stats packets.
```

<a id="sym-1230684"></a>

## FStatPacketArray::RemovePtrsButNoData

Source/Runtime/Core/Public/Stats/StatsData.h, строка 230 · function

```
void FStatPacketArray::RemovePtrsButNoData()
```

Передаёт управление Packets.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 230–233

```
232 Вызывает Packets.Empty()
```

<a id="sym-1230685"></a>

## FRawStatStackNode::FRawStatStackNode

Source/Runtime/Core/Public/Stats/StatsData.h, строка 248 · function

```
FRawStatStackNode::FRawStatStackNode()
```

AST · строки 248–251

```
249 Инициализирует — : Meta(FStatConstants::NAME_ThreadRoot, EStatDataType::ST_None, nullptr, nullptr, nullptr, false, false, false)
250 Пустое тело функции.
```

<a id="sym-1230686"></a>

## FRawStatStackNode::FRawStatStackNode

Source/Runtime/Core/Public/Stats/StatsData.h, строка 254 · prototype

```
FRawStatStackNode::FRawStatStackNode(FRawStatStackNode const & Other)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203068)

Комментарий исходника

```
Copy Constructor *
```

<a id="sym-1230687"></a>

## FRawStatStackNode::FRawStatStackNode

Source/Runtime/Core/Public/Stats/StatsData.h, строка 257 · function

```
FRawStatStackNode::FRawStatStackNode(FStatMessage const & InMeta)
```

AST · строки 257–260

```
258 Инициализирует — : Meta(InMeta)
259 Пустое тело функции.
```

<a id="sym-1230688"></a>

## FRawStatStackNode::operator =

Source/Runtime/Core/Public/Stats/StatsData.h, строка 263 · function

```
FRawStatStackNode & FRawStatStackNode::operator =(const FRawStatStackNode & Other)
```

Границы Ctags · строки 263–277

```
265 Если ( this != &Other )
267   Вызывает DeleteAllChildrenNodes()
268   Записывает в Meta значение Other.Meta
270   Вызывает Children.Empty(Other.Children.Num())
271   Цикл — for (TMap<FName, FRawStatStackNode*>::TConstIterator It(Other.Children); It; ++It)
273     Вызывает Children.Add(It.Key(), new FRawStatStackNode(*It.Value()))
276 Возвращает *this
```

<a id="sym-1230689"></a>

## FRawStatStackNode::~FRawStatStackNode

Source/Runtime/Core/Public/Stats/StatsData.h, строка 280 · function

```
FRawStatStackNode::~FRawStatStackNode()
```

Передаёт управление DeleteAllChildrenNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает DeleteAllChildrenNodes()
```

<a id="sym-1230690"></a>

## FRawStatStackNode::MergeMax

Source/Runtime/Core/Public/Stats/StatsData.h, строка 285 · prototype

```
void FRawStatStackNode::MergeMax(FRawStatStackNode const & Other)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203069)

<a id="sym-1230691"></a>

## FRawStatStackNode::MergeAdd

Source/Runtime/Core/Public/Stats/StatsData.h, строка 286 · prototype

```
void FRawStatStackNode::MergeAdd(FRawStatStackNode const & Other)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203070)

<a id="sym-1230692"></a>

## FRawStatStackNode::Divide

Source/Runtime/Core/Public/Stats/StatsData.h, строка 287 · prototype

```
void FRawStatStackNode::Divide(uint32 Div)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203071)

<a id="sym-1230693"></a>

## FRawStatStackNode::CullByCycles

Source/Runtime/Core/Public/Stats/StatsData.h, строка 290 · prototype

```
void FRawStatStackNode::CullByCycles(int64 MinCycles)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203072)

Комментарий исходника

```
Cull this tree, merging children below MinCycles long.
```

<a id="sym-1230694"></a>

## FRawStatStackNode::CullByDepth

Source/Runtime/Core/Public/Stats/StatsData.h, строка 293 · prototype

```
void FRawStatStackNode::CullByDepth(int32 NoCullLevels)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203073)

Комментарий исходника

```
Cull this tree, merging children below NoCullLevels.
```

<a id="sym-1230695"></a>

## FRawStatStackNode::AddNameHierarchy

Source/Runtime/Core/Public/Stats/StatsData.h, строка 296 · prototype

```
void FRawStatStackNode::AddNameHierarchy(int32 CurrentPrefixDepth=0)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203075)

Комментарий исходника

```
Adds name hiearchy. *
```

<a id="sym-1230696"></a>

## FRawStatStackNode::AddSelf

Source/Runtime/Core/Public/Stats/StatsData.h, строка 299 · prototype

```
void FRawStatStackNode::AddSelf()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203076)

Комментарий исходника

```
Adds self nodes. *
```

<a id="sym-1230697"></a>

## FRawStatStackNode::DebugPrint

Source/Runtime/Core/Public/Stats/StatsData.h, строка 302 · prototype

```
void FRawStatStackNode::DebugPrint(TCHAR const * Filter=nullptr,int32 MaxDepth=MAX_int32,int32 Depth=0) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203077)

Комментарий исходника

```
Print this tree to the log *
```

<a id="sym-1230698"></a>

## FRawStatStackNode::DebugPrintLeafFilter

Source/Runtime/Core/Public/Stats/StatsData.h, строка 305 · prototype

```
void FRawStatStackNode::DebugPrintLeafFilter(TCHAR const * Filter) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203078)

Комментарий исходника

```
Print this tree to the log *
```

<a id="sym-1230699"></a>

## FRawStatStackNode::DebugPrintLeafFilterInner

Source/Runtime/Core/Public/Stats/StatsData.h, строка 308 · prototype

```
void FRawStatStackNode::DebugPrintLeafFilterInner(TCHAR const * Filter,int32 Depth,TArray<FString> & Stack) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203079)

Комментарий исходника

```
Print this tree to the log *
```

<a id="sym-1230700"></a>

## FRawStatStackNode::Encode

Source/Runtime/Core/Public/Stats/StatsData.h, строка 311 · prototype

```
void FRawStatStackNode::Encode(TArray<FStatMessage> & OutStats) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203080)

Комментарий исходника

```
Condense this tree into a flat list using EStatOperation::ChildrenStart, EStatOperation::ChildrenEnd, EStatOperation::Leaf *
```

<a id="sym-1230701"></a>

## FRawStatStackNode::ChildCycles

Source/Runtime/Core/Public/Stats/StatsData.h, строка 314 · prototype

```
int64 FRawStatStackNode::ChildCycles() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203074)

Комментарий исходника

```
Sum the inclusive cycles of the children *
```

<a id="sym-1230702"></a>

## FRawStatStackNode::Sort

Source/Runtime/Core/Public/Stats/StatsData.h, строка 318 · function

```
void FRawStatStackNode::Sort(const TComparer & Comparer)
```

AST · строки 318–326

```
320 Вызывает Children.ValueSort( Comparer )
321 Цикл — for( auto It = Children.CreateIterator(); It; ++It )
323   Объявляет — FRawStatStackNode* Child = It.Value();
324   Вызывает Child->Sort( Comparer )
```

<a id="sym-1230703"></a>

## FRawStatStackNode::operator new

Source/Runtime/Core/Public/Stats/StatsData.h, строка 329 · prototype

```
void * FRawStatStackNode::operator new(size_t Size)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203082)

Комментарий исходника

```
Custom new/delete; these nodes are always pooled, except the root which one normally puts on the stack.
```

<a id="sym-1230704"></a>

## FRawStatStackNode::operator delete

Source/Runtime/Core/Public/Stats/StatsData.h, строка 330 · prototype

```
void FRawStatStackNode::operator delete(void * RawMemory)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203083)

<a id="sym-1230705"></a>

## FRawStatStackNode::DeleteAllChildrenNodes

Source/Runtime/Core/Public/Stats/StatsData.h, строка 333 · function

```
void FRawStatStackNode::DeleteAllChildrenNodes()
```

AST · строки 333–339

```
335 Цикл — for (TMap<FName, FRawStatStackNode*>::TIterator It(Children); It; ++It)
337   Операция — delete It.Value()
```

<a id="sym-1230706"></a>

## FStatNameComparer::operator ()

Source/Runtime/Core/Public/Stats/StatsData.h, строка 346 · function

```
UE_FORCEINLINE_HINT bool FStatNameComparer::operator ()(const FRawStatStackNode & A,const FRawStatStackNode & B) const
```

AST · строки 346–349

```
348 Возвращает A.Meta.NameAndInfo.GetRawName().Compare( B.Meta.NameAndInfo.GetRawName() ) < 0
```

<a id="sym-1230707"></a>

## FStatDurationComparer::operator ()

Source/Runtime/Core/Public/Stats/StatsData.h, строка 356 · function

```
bool FStatDurationComparer::operator ()(const FRawStatStackNode & A,const FRawStatStackNode & B) const
```

AST · строки 356–361

```
358 Объявляет — const uint32 DurationA = FromPackedCallCountDuration_Duration( A.Meta.GetValue_int64() );
359 Объявляет — const uint32 DurationB = FromPackedCallCountDuration_Duration( B.Meta.GetValue_int64() );
360 Возвращает DurationA == DurationB ? FStatNameComparer<FRawStatStackNode>()(A,B) : DurationA > DurationB
```

<a id="sym-1230708"></a>

## FStatCallCountComparer::operator ()

Source/Runtime/Core/Public/Stats/StatsData.h, строка 368 · function

```
bool FStatCallCountComparer::operator ()(const FRawStatStackNode & A,const FRawStatStackNode & B) const
```

AST · строки 368–373

```
370 Объявляет — const uint32 CallCountA = FromPackedCallCountDuration_CallCount( A.Meta.GetValue_int64() );
371 Объявляет — const uint32 CallCountB = FromPackedCallCountDuration_CallCount( B.Meta.GetValue_int64() );
372 Возвращает CallCountA == CallCountB ? FStatNameComparer<FRawStatStackNode>()(A,B) : CallCountA > CallCountB
```

<a id="sym-1230709"></a>

## FComplexRawStatStackNode::FComplexRawStatStackNode

Source/Runtime/Core/Public/Stats/StatsData.h, строка 386 · function

```
FComplexRawStatStackNode::FComplexRawStatStackNode()
```

AST · строки 386–387

```
387 Пустое тело функции.
```

<a id="sym-1230710"></a>

## FComplexRawStatStackNode::FComplexRawStatStackNode

Source/Runtime/Core/Public/Stats/StatsData.h, строка 390 · prototype

```
FComplexRawStatStackNode::FComplexRawStatStackNode(FComplexRawStatStackNode const & Other)
```

Комментарий исходника

```
Copy constructor.
```

<a id="sym-1230711"></a>

## FComplexRawStatStackNode::FComplexRawStatStackNode

Source/Runtime/Core/Public/Stats/StatsData.h, строка 393 · prototype

```
FComplexRawStatStackNode::FComplexRawStatStackNode(FRawStatStackNode const & Other)
```

Комментарий исходника

```
Copy constructor.
```

<a id="sym-1230712"></a>

## FComplexRawStatStackNode::CopyNameHierarchy

Source/Runtime/Core/Public/Stats/StatsData.h, строка 395 · function

```
void FComplexRawStatStackNode::CopyNameHierarchy(const FRawStatStackNode & Other)
```

AST · строки 395–406

```
397 Вызывает DeleteAllChildrenNodes()
399 Записывает в ComplexStat значение Other.Meta
401 Вызывает Children.Empty(Other.Children.Num())
402 Цикл — for (auto It = Other.Children.CreateConstIterator(); It; ++It)
404   Вызывает Children.Add(It.Key(), new FComplexRawStatStackNode(*It.Value()))
```

<a id="sym-1230713"></a>

## FComplexRawStatStackNode::~FComplexRawStatStackNode

Source/Runtime/Core/Public/Stats/StatsData.h, строка 410 · function

```
FComplexRawStatStackNode::~FComplexRawStatStackNode()
```

Передаёт управление DeleteAllChildrenNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 410–413

```
412 Вызывает DeleteAllChildrenNodes()
```

<a id="sym-1230714"></a>

## FComplexRawStatStackNode::MergeAddAndMinMax

Source/Runtime/Core/Public/Stats/StatsData.h, строка 416 · prototype

```
void FComplexRawStatStackNode::MergeAddAndMinMax(const FRawStatStackNode & Other)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203089)

Комментарий исходника

```
Merges this stack with the other.
```

<a id="sym-1230715"></a>

## FComplexRawStatStackNode::Divide

Source/Runtime/Core/Public/Stats/StatsData.h, строка 419 · prototype

```
void FComplexRawStatStackNode::Divide(uint32 Div)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203090)

Комментарий исходника

```
Divides this stack by the specified value.
```

<a id="sym-1230716"></a>

## FComplexRawStatStackNode::CullByCycles

Source/Runtime/Core/Public/Stats/StatsData.h, строка 422 · prototype

```
void FComplexRawStatStackNode::CullByCycles(int64 MinCycles)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203091)

Комментарий исходника

```
Cull this tree, merging children below MinCycles long.
```

<a id="sym-1230717"></a>

## FComplexRawStatStackNode::CullByDepth

Source/Runtime/Core/Public/Stats/StatsData.h, строка 425 · prototype

```
void FComplexRawStatStackNode::CullByDepth(int32 NoCullLevels)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203092)

Комментарий исходника

```
Cull this tree, merging children below NoCullLevels.
```

<a id="sym-1230718"></a>

## FComplexRawStatStackNode::CopyExclusivesFromSelf

Source/Runtime/Core/Public/Stats/StatsData.h, строка 428 · prototype

```
void FComplexRawStatStackNode::CopyExclusivesFromSelf()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203093)

Комментарий исходника

```
Copies exclusive times from the self node. *
```

<a id="sym-1230719"></a>

## FComplexRawStatStackNode::operator new

Source/Runtime/Core/Public/Stats/StatsData.h, строка 431 · prototype

```
void * FComplexRawStatStackNode::operator new(size_t Size)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203085)

Комментарий исходника

```
Custom new/delete; these nodes are always pooled, except the root which one normally puts on the stack.
```

<a id="sym-1230720"></a>

## FComplexRawStatStackNode::operator delete

Source/Runtime/Core/Public/Stats/StatsData.h, строка 432 · prototype

```
void FComplexRawStatStackNode::operator delete(void * RawMemory)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203086)

<a id="sym-1230721"></a>

## FComplexRawStatStackNode::DeleteAllChildrenNodes

Source/Runtime/Core/Public/Stats/StatsData.h, строка 435 · function

```
void FComplexRawStatStackNode::DeleteAllChildrenNodes()
```

AST · строки 435–441

```
437 Цикл — for (auto It = Children.CreateIterator(); It; ++It)
439   Операция — delete It.Value()
```

<a id="sym-1230722"></a>

## FEventData::FEventData

Source/Runtime/Core/Public/Stats/StatsData.h, строка 449 · function

```
FEventData::FEventData()
```

AST · строки 449–453

```
450 Инициализирует — : Frame( 0 ) , Duration( 0 ) , DurationMS( 0.0f )
453 Пустое тело функции.
```

<a id="sym-1230723"></a>

## FEventData::HasValidStacks

Source/Runtime/Core/Public/Stats/StatsData.h, строка 458 · function

```
bool FEventData::HasValidStacks() const
```

AST · строки 458–461

```
460 Возвращает WaitStackStats.Num() > 0 && TriggerStackStats.Num() > 0
```

<a id="sym-1230724"></a>

## IItemFilter::~IItemFilter

Source/Runtime/Core/Public/Stats/StatsData.h, строка 482 · prototype

```
IItemFilter::~IItemFilter()
```

Явное объявление · строки 482–482

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1230725"></a>

## IItemFilter::Keep

Source/Runtime/Core/Public/Stats/StatsData.h, строка 485 · prototype

```
bool IItemFilter::Keep(FStatMessage const & Item)
```

Явное объявление · строки 485–485

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230726"></a>

## FStatsThreadState::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/Core/Public/Stats/StatsData.h, строка 502 · prototype

```
FStatsThreadState::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnNewFrameHistory,int64)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Delegate that FStatsThreadState calls on the stats thread whenever we have a new frame.
```

<a id="sym-1230727"></a>

## FStatsThreadState::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/Core/Public/Stats/StatsData.h, строка 505 · prototype

```
FStatsThreadState::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnNewRawStatPacket,const FStatPacket *)
```

[Одноимённые определения макроса](macros.md#macro-377)

Комментарий исходника

```
Delegate that FStatsThreadState calls on the stats thread whenever we have a new raw stats packet.
```

<a id="sym-1230728"></a>

## FStatsThreadState::ScanForAdvance

Source/Runtime/Core/Public/Stats/StatsData.h, строка 508 · prototype

```
void FStatsThreadState::ScanForAdvance(const FStatMessagesArray & Data)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203099)

Комментарий исходника

```
Internal method to scan the messages to update the current frame.
```

<a id="sym-1230729"></a>

## FStatsThreadState::ScanForAdvance

Source/Runtime/Core/Public/Stats/StatsData.h, строка 511 · prototype

```
void FStatsThreadState::ScanForAdvance(FStatPacketArray & NewData)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203100)

Комментарий исходника

```
Internal method to scan the messages to update the current frame.
```

<a id="sym-1230730"></a>

## FStatsThreadState::ProcessMetaDataOnly

Source/Runtime/Core/Public/Stats/StatsData.h, строка 514 · prototype

```
void FStatsThreadState::ProcessMetaDataOnly(TArray64<FStatMessage> & Data)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203101)

<a id="sym-1230731"></a>

## FStatsThreadState::ToggleFindMemoryExtensiveStats

Source/Runtime/Core/Public/Stats/StatsData.h, строка 517 · prototype

```
void FStatsThreadState::ToggleFindMemoryExtensiveStats()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203102)

Комментарий исходника

```
Toggles tracking the most memory expensive stats.
```

<a id="sym-1230732"></a>

## FStatsThreadState::ResetStatsForRawStats

Source/Runtime/Core/Public/Stats/StatsData.h, строка 520 · function

```
void FStatsThreadState::ResetStatsForRawStats()
```

AST · строки 520–524

```
522 Записывает в MaxNumStatMessages значение 0
523 Записывает в TotalNumStatMessages значение 0
```

<a id="sym-1230733"></a>

## FStatsThreadState::ProcessNonFrameStats

Source/Runtime/Core/Public/Stats/StatsData.h, строка 528 · prototype

```
void FStatsThreadState::ProcessNonFrameStats(FStatMessagesArray & Data,TSet<FName> * NonFrameStatsFound)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203103)

Комментарий исходника

```
Internal method to accumulate any non-frame stats. *
```

<a id="sym-1230734"></a>

## FStatsThreadState::AddToHistoryAndEmpty

Source/Runtime/Core/Public/Stats/StatsData.h, строка 531 · prototype

```
void FStatsThreadState::AddToHistoryAndEmpty(FStatPacketArray & NewData)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203104)

Комментарий исходника

```
Internal method to place the data into the history, discard and broadcast any new frames to anyone who cares. *
```

<a id="sym-1230735"></a>

## FStatsThreadState::ProcessRawStats

Source/Runtime/Core/Public/Stats/StatsData.h, строка 534 · prototype

```
void FStatsThreadState::ProcessRawStats(FStatPacketArray & NewData)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203105)

Комментарий исходника

```
Does basic processing on the raw stats packets, discard and broadcast any new raw stats packets to anyone who cares.
```

<a id="sym-1230736"></a>

## FStatsThreadState::ResetRawStats

Source/Runtime/Core/Public/Stats/StatsData.h, строка 537 · prototype

```
void FStatsThreadState::ResetRawStats()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203106)

Комментарий исходника

```
Resets the state of the raw stats.
```

<a id="sym-1230737"></a>

## FStatsThreadState::ResetRegularStats

Source/Runtime/Core/Public/Stats/StatsData.h, строка 540 · prototype

```
void FStatsThreadState::ResetRegularStats()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203107)

Комментарий исходника

```
Reset the state of the regular stats.
```

<a id="sym-1230738"></a>

## FStatsThreadState::UpdateStatMessagesMemoryUsage

Source/Runtime/Core/Public/Stats/StatsData.h, строка 543 · prototype

```
void FStatsThreadState::UpdateStatMessagesMemoryUsage()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203108)

Комментарий исходника

```
Prepares fake FGameThreadStatsData to display the raw stats memory overhead.
```

<a id="sym-1230739"></a>

## FStatsThreadState::FindAndDumpMemoryExtensiveStats

Source/Runtime/Core/Public/Stats/StatsData.h, строка 546 · prototype

```
void FStatsThreadState::FindAndDumpMemoryExtensiveStats(const FStatPacketArray & Frame)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203125)

Комментарий исходника

```
Generates a list of most memory expensive stats and dump to the log.
```

<a id="sym-1230740"></a>

## FStatsThreadState::FindOrAddMetaData

Source/Runtime/Core/Public/Stats/StatsData.h, строка 550 · prototype

```
void FStatsThreadState::FindOrAddMetaData(FStatMessage const & Item)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203123)

Комментарий исходника

```
Called in response to SetLongName messages to update ShortNameToLongName and NotClearedEveryFrame *
```

<a id="sym-1230741"></a>

## FStatsThreadState::GetRawStackStats

Source/Runtime/Core/Public/Stats/StatsData.h, строка 553 · prototype

```
void FStatsThreadState::GetRawStackStats(int64 FrameNumber,FRawStatStackNode & Out,TArray<FStatMessage> * OutNonStackStats=nullptr) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203115)

Комментарий исходника

```
Parse the raw frame history into a tree representation *
```

<a id="sym-1230742"></a>

## FStatsThreadState::Condense

Source/Runtime/Core/Public/Stats/StatsData.h, строка 556 · prototype

```
void FStatsThreadState::Condense(int64 TargetFrame,TArray<FStatMessage> & OutStats) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203122)

Комментарий исходника

```
Parse the raw frame history into a flat-array-based tree representation *
```

<a id="sym-1230743"></a>

## FStatsThreadState::GetFastThreadFrameTimeInternal

Source/Runtime/Core/Public/Stats/StatsData.h, строка 559 · prototype

```
int64 FStatsThreadState::GetFastThreadFrameTimeInternal(int64 TargetFrame,int32 ThreadID,EThreadType::Type Thread) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203118)

Комментарий исходника

```
Returns cycles spent in the specified thread.
```

<a id="sym-1230744"></a>

## FStatsThreadState::FStatsThreadState

Source/Runtime/Core/Public/Stats/StatsData.h, строка 597 · prototype

```
FStatsThreadState::FStatsThreadState(int32 InHistoryFrames=STAT_FRAME_SLOP+10)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203095)

Комментарий исходника

```
Constructor used by GetLocalState(), also used by the profiler to hold a previewing stats thread state. We don't keep many frames by default *
```

<a id="sym-1230745"></a>

## FStatsThreadState::GetOldestValidFrame

Source/Runtime/Core/Public/Stats/StatsData.h, строка 635 · prototype

```
int64 FStatsThreadState::GetOldestValidFrame() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203097)

Комментарий исходника

```
Return the oldest frame of data we have. *
```

<a id="sym-1230746"></a>

## FStatsThreadState::GetLatestValidFrame

Source/Runtime/Core/Public/Stats/StatsData.h, строка 638 · prototype

```
int64 FStatsThreadState::GetLatestValidFrame() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203098)

Комментарий исходника

```
Return the newest frame of data we have. *
```

<a id="sym-1230747"></a>

## FStatsThreadState::IsFrameValid

Source/Runtime/Core/Public/Stats/StatsData.h, строка 641 · function

```
bool FStatsThreadState::IsFrameValid(int64 Frame) const
```

Возвращает результат GoodFrames.Contains с аргументами Frame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 641–644

```
643 Возвращает GoodFrames.Contains(Frame)
```

<a id="sym-1230748"></a>

## FStatsThreadState::GetFastThreadFrameTime

Source/Runtime/Core/Public/Stats/StatsData.h, строка 647 · prototype

```
int64 FStatsThreadState::GetFastThreadFrameTime(int64 TargetFrame,EThreadType::Type Thread) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203119)

Комментарий исходника

```
Used by the hitch detector. Does a very fast look a thread to decide if this is a hitch frame. *
```

<a id="sym-1230749"></a>

## FStatsThreadState::GetFastThreadFrameTime

Source/Runtime/Core/Public/Stats/StatsData.h, строка 648 · prototype

```
int64 FStatsThreadState::GetFastThreadFrameTime(int64 TargetFrame,uint32 ThreadID) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203120)

<a id="sym-1230750"></a>

## FStatsThreadState::GetStatThreadName

Source/Runtime/Core/Public/Stats/StatsData.h, строка 651 · prototype

```
FName FStatsThreadState::GetStatThreadName(const FStatPacket & Packet) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203121)

Комментарий исходника

```
For the specified stat packet looks for the thread name.
```

<a id="sym-1230751"></a>

## FStatsThreadState::GetCondensedHistory

Source/Runtime/Core/Public/Stats/StatsData.h, строка 654 · prototype

```
TArray<FStatMessage> const & FStatsThreadState::GetCondensedHistory(int64 TargetFrame) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203114)

Комментарий исходника

```
Looks in the history for a condensed frame, builds it if it isn't there. *
```

<a id="sym-1230752"></a>

## FStatsThreadState::GetStatPacketArray

Source/Runtime/Core/Public/Stats/StatsData.h, строка 657 · function

```
const FStatPacketArray & FStatsThreadState::GetStatPacketArray(int64 TargetFrame) const
```

Границы Ctags · строки 657–662

```
659 Вызывает check( IsFrameValid( TargetFrame ) )
660 Объявляет — const FStatPacketArray& Frame = History.FindChecked( TargetFrame );
661 Возвращает Frame
```

<a id="sym-1230753"></a>

## FStatsThreadState::GetInclusiveAggregateStackStats

Source/Runtime/Core/Public/Stats/StatsData.h, строка 665 · prototype

```
void FStatsThreadState::GetInclusiveAggregateStackStats(const TArray<FStatMessage> & CondensedMessages,TArray<FStatMessage> & OutStats,IItemFilter * Filter=nullptr,bool bAddNonStackStats=true,TMap<FName,TArray<FStatMessage>> * OptionalOutThreadBreakdownMap=nullptr) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203110)

Комментарий исходника

```
Gets the old-skool flat grouped inclusive stats. These ignore recursion, merge threads, etc and so generally the condensed callstack is less confusing. *
```

<a id="sym-1230754"></a>

## FStatsThreadState::GetInclusiveAggregateStackStats

Source/Runtime/Core/Public/Stats/StatsData.h, строка 668 · prototype

```
void FStatsThreadState::GetInclusiveAggregateStackStats(int64 TargetFrame,TArray<FStatMessage> & OutStats,IItemFilter * Filter=nullptr,bool bAddNonStackStats=true,TMap<FName,TArray<FStatMessage>> * OptionalOutThreadBreakdownMap=nullptr) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203109)

Комментарий исходника

```
Gets the old-skool flat grouped inclusive stats. These ignore recursion, merge threads, etc and so generally the condensed callstack is less confusing. *
```

<a id="sym-1230755"></a>

## FStatsThreadState::GetExclusiveAggregateStackStats

Source/Runtime/Core/Public/Stats/StatsData.h, строка 671 · prototype

```
void FStatsThreadState::GetExclusiveAggregateStackStats(const TArray<FStatMessage> & CondensedMessages,TArray<FStatMessage> & OutStats,IItemFilter * Filter=nullptr,bool bAddNonStackStats=true) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203113)

Комментарий исходника

```
Gets the old-skool flat grouped exclusive stats. These merge threads, etc and so generally the condensed callstack is less confusing. *
```

<a id="sym-1230756"></a>

## FStatsThreadState::GetExclusiveAggregateStackStats

Source/Runtime/Core/Public/Stats/StatsData.h, строка 674 · prototype

```
void FStatsThreadState::GetExclusiveAggregateStackStats(int64 TargetFrame,TArray<FStatMessage> & OutStats,IItemFilter * Filter=nullptr,bool bAddNonStackStats=true) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203112)

Комментарий исходника

```
Gets the old-skool flat grouped exclusive stats. These merge threads, etc and so generally the condensed callstack is less confusing. *
```

<a id="sym-1230757"></a>

## FStatsThreadState::UncondenseStackStats

Source/Runtime/Core/Public/Stats/StatsData.h, строка 677 · prototype

```
void FStatsThreadState::UncondenseStackStats(const TArray<FStatMessage> & CondensedMessages,FRawStatStackNode & Root,IItemFilter * Filter=nullptr,TArray<FStatMessage> * OutNonStackStats=nullptr) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203117)

Комментарий исходника

```
Used to turn the condensed version of stack stats back into a tree for easier handling. *
```

<a id="sym-1230758"></a>

## FStatsThreadState::UncondenseStackStats

Source/Runtime/Core/Public/Stats/StatsData.h, строка 680 · prototype

```
void FStatsThreadState::UncondenseStackStats(int64 TargetFrame,FRawStatStackNode & Root,IItemFilter * Filter=nullptr,TArray<FStatMessage> * OutNonStackStats=nullptr) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203116)

Комментарий исходника

```
Used to turn the condensed version of stack stats back into a tree for easier handling. *
```

<a id="sym-1230759"></a>

## FStatsThreadState::AddMissingStats

Source/Runtime/Core/Public/Stats/StatsData.h, строка 683 · prototype

```
void FStatsThreadState::AddMissingStats(TArray<FStatMessage> & Dest,TSet<FName> const & EnabledItems) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203124)

Комментарий исходника

```
Adds missing stats to the group so it doesn't jitter. *
```

<a id="sym-1230760"></a>

## FStatsThreadState::GetLocalState

Source/Runtime/Core/Public/Stats/StatsData.h, строка 686 · prototype

```
FStatsThreadState & FStatsThreadState::GetLocalState()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203096)

Комментарий исходника

```
Singleton to get the stats being collected by this executable. Can be only accessed from the stats thread. *
```

<a id="sym-1230761"></a>

## FStatsUtils::DivideStat

Source/Runtime/Core/Public/Stats/StatsData.h, строка 697 · prototype

```
void FStatsUtils::DivideStat(FStatMessage & Dest,uint32 Div)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203130)

Комментарий исходника

```
Divides a stat by an integer. Used to finish an average. *
```

<a id="sym-1230762"></a>

## FStatsUtils::AddMergeStatArray

Source/Runtime/Core/Public/Stats/StatsData.h, строка 700 · prototype

```
void FStatsUtils::AddMergeStatArray(TArray<FStatMessage> & Dest,TArray<FStatMessage> const & Item)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203128)

Комментарий исходника

```
Merges two stat message arrays, adding corresponding number values *
```

<a id="sym-1230763"></a>

## FStatsUtils::MaxMergeStatArray

Source/Runtime/Core/Public/Stats/StatsData.h, строка 703 · prototype

```
void FStatsUtils::MaxMergeStatArray(TArray<FStatMessage> & Dest,TArray<FStatMessage> const & Item)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203129)

Комментарий исходника

```
Merges two stat message arrays, corresponding number values are set to the max *
```

<a id="sym-1230764"></a>

## FStatsUtils::DivideStatArray

Source/Runtime/Core/Public/Stats/StatsData.h, строка 706 · prototype

```
void FStatsUtils::DivideStatArray(TArray<FStatMessage> & Dest,uint32 Div)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203131)

Комментарий исходника

```
Divides a stat array by an integer. Used to finish an average. *
```

<a id="sym-1230765"></a>

## FStatsUtils::AccumulateStat

Source/Runtime/Core/Public/Stats/StatsData.h, строка 709 · prototype

```
void FStatsUtils::AccumulateStat(FStatMessage & Dest,FStatMessage const & Item,EStatOperation::Type Op=EStatOperation::Invalid,bool bAllowNameMismatch=false)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203132)

Комментарий исходника

```
Apply Op or Item.Op to Item and Dest, soring the result in dest. *
```

<a id="sym-1230766"></a>

## FStatsUtils::AddNonStackStats

Source/Runtime/Core/Public/Stats/StatsData.h, строка 712 · function

```
void FStatsUtils::AddNonStackStats(const FName LongName,const FStatMessage & Item,const EStatOperation::Type Op,TMap<FName,FStatMessage> & out_NonStackStats)
```

AST · строки 712–732

```
714 Если ( Item.NameAndInfo.GetField<EStatDataType>() != EStatDataType::ST_None && Item.NameAndInfo.GetField<EStatDataType>() != EStatDataType::ST_FName && (Op == EStatOperation::Set || Op == EStatOperation::Clear || Op == EStatOperation::Add || Op == EStatOperation::Subtract || Op == EStatOperation::MaxVal))
723   Объявляет — FStatMessage* Result = out_NonStackStats.Find(LongName);
724   Если (!Result)
726     Записывает в Result значение &out_NonStackStats.Add(LongName, Item)
727     Вызывает Result->NameAndInfo.SetField<EStatOperation>(EStatOperation::Set)
728     Вызывает Result->Clear()
730   Вызывает FStatsUtils::AccumulateStat(*Result, Item)
```

<a id="sym-1230767"></a>

## FStatsUtils::DebugPrint

Source/Runtime/Core/Public/Stats/StatsData.h, строка 735 · prototype

```
FString FStatsUtils::DebugPrint(FStatMessage const & Item)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203127)

Комментарий исходника

```
Spews a stat message, not all messages are supported, this is used for reports, so it focuses on numeric output, not say the operation. *
```

<a id="sym-1230768"></a>

## FStatsUtils::GetNameAndGroup

Source/Runtime/Core/Public/Stats/StatsData.h, строка 738 · prototype

```
void FStatsUtils::GetNameAndGroup(FStatMessage const & Item,FString & OutName,FString & OutGroup)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203126)

Комментарий исходника

```
Gets friendly names from a stat message, not all messages are supported, this is used for reports, *
```

<a id="sym-1230769"></a>

## FStatsUtils::ComputeCall

Source/Runtime/Core/Public/Stats/StatsData.h, строка 741 · function

```
FStatMessage FStatsUtils::ComputeCall(FStatMessage const & ScopeStart,FStatMessage const & ScopeEnd)
```

AST · строки 741–755

```
743 Вызывает checkStats(ScopeStart.NameAndInfo.GetField<EStatOperation>() == EStatOperation::CycleScopeStart)
744 Вызывает checkStats(ScopeEnd.NameAndInfo.GetField<EStatOperation>() == EStatOperation::CycleScopeEnd)
745 Объявляет — FStatMessage Result(ScopeStart);
746 Вызывает Result.NameAndInfo.SetField<EStatOperation>(EStatOperation::Set)
747 Вызывает Result.NameAndInfo.SetFlag(EStatMetaFlags::IsPackedCCAndDuration, true)
748 Вызывает checkStats(ScopeEnd.NameAndInfo.GetFlag(EStatMetaFlags::IsCycle))
751 Объявляет — int64 Delta = int32(uint32(ScopeEnd.GetValue_int64()) - uint32(ScopeStart.GetValue_int64()));
752 Вызывает checkStats(Delta >= 0)
753 Записывает в Result.GetValue_int64() значение ToPackedCallCountDuration(1, uint32(Delta))
754 Возвращает Result
```

<a id="sym-1230770"></a>

## FStatsUtils::StatOpMaxVal_Int64

Source/Runtime/Core/Public/Stats/StatsData.h, строка 758 · function

```
void FStatsUtils::StatOpMaxVal_Int64(const FStatNameAndInfo & DestNameAndInfo,int64 & Dest,const int64 & Other)
```

AST · строки 758–770

```
760 Если (DestNameAndInfo.GetFlag(EStatMetaFlags::IsPackedCCAndDuration))
762   Записывает в Dest значение ToPackedCallCountDuration( FMath::Max<uint32>(FromPackedCallCountDuration_CallCount(Dest), FromPackedCallCountDuration_CallCount(Other)), FMath::Max<uint32>(FromPackedCallCountDuration_Duration(Dest), FromPackedCallCountDuration_Duration(Other)))
766 Иначе
768   Записывает в Dest значение FMath::Max<int64>(Dest,Other)
```

<a id="sym-1230771"></a>

## FStatsUtils::StatOpMinVal_Int64

Source/Runtime/Core/Public/Stats/StatsData.h, строка 772 · function

```
void FStatsUtils::StatOpMinVal_Int64(const FStatNameAndInfo & DestNameAndInfo,int64 & Dest,const int64 & Other)
```

AST · строки 772–784

```
774 Если (DestNameAndInfo.GetFlag(EStatMetaFlags::IsPackedCCAndDuration))
776   Записывает в Dest значение ToPackedCallCountDuration( FMath::Min<uint32>(FromPackedCallCountDuration_CallCount(Dest), FromPackedCallCountDuration_CallCount(Other)), FMath::Min<uint32>(FromPackedCallCountDuration_Duration(Dest), FromPackedCallCountDuration_Duration(Other)))
780 Иначе
782   Записывает в Dest значение FMath::Min<int64>(Dest, Other)
```

<a id="sym-1230772"></a>

## FStatsUtils::ToEscapedString

Source/Runtime/Core/Public/Stats/StatsData.h, строка 787 · prototype

```
void FStatsUtils::ToEscapedString(FStringView Input,FStringBuilderBase & Output)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203134)

Комментарий исходника

```
Internal use, converts arbitrary string to and from an escaped notation for storage in an FName. *
```

<a id="sym-1230773"></a>

## FStatsUtils::FromEscapedString

Source/Runtime/Core/Public/Stats/StatsData.h, строка 788 · prototype

```
FString FStatsUtils::FromEscapedString(const TCHAR * Escaped)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203133)

<a id="sym-1230774"></a>

## FStatsUtils::BuildUniqueThreadName

Source/Runtime/Core/Public/Stats/StatsData.h, строка 790 · function

```
FString FStatsUtils::BuildUniqueThreadName(uint32 InThreadID)
```

AST · строки 790–794

```
793 Возвращает FString::Printf( TEXT( "%s%x_0" ), *FStatConstants::ThreadNameMarker, InThreadID )
```

<a id="sym-1230775"></a>

## FStatsUtils::ParseThreadID

Source/Runtime/Core/Public/Stats/StatsData.h, строка 796 · function

```
int32 FStatsUtils::ParseThreadID(const FString & InThreadName,FString * out_ThreadName=nullptr)
```

AST · строки 796–813

```
799 Объявляет — const FString ThreadName = InThreadName.Replace( TEXT( "_0" ), TEXT( "" ) );
800 Объявляет — int32 Index = 0;
801 Вызывает ThreadName.FindLastChar(TEXT('_'),Index)
804 Если ( out_ThreadName )
806   Записывает в *out_ThreadName значение ThreadName.Left( Index )
809 Объявляет — const FString ThreadIDStr = ThreadName.RightChop(Index+1);
810 Объявляет — const uint32 ThreadID = FParse::HexNumber( *ThreadIDStr );
812 Возвращает ThreadID
```

<a id="sym-1230776"></a>

## FComplexStatUtils::AddAndMinMax

Source/Runtime/Core/Public/Stats/StatsData.h, строка 822 · prototype

```
void FComplexStatUtils::AddAndMinMax(FComplexStatMessage & Dest,const FStatMessage & Item,EComplexStatField::Type SumIndex,EComplexStatField::Type MaxIndex,EComplexStatField::Type MinIndex)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203135)

Комментарий исходника

```
Accumulates a stat message into a complex stat message.
```

<a id="sym-1230777"></a>

## FComplexStatUtils::DivideStat

Source/Runtime/Core/Public/Stats/StatsData.h, строка 825 · prototype

```
void FComplexStatUtils::DivideStat(FComplexStatMessage & Dest,uint32 Div,EComplexStatField::Type SumIndex,EComplexStatField::Type DestIndex)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203136)

Комментарий исходника

```
Divides a complex stat message by the specified value.
```

<a id="sym-1230778"></a>

## FComplexStatUtils::MergeAddAndMinMaxArray

Source/Runtime/Core/Public/Stats/StatsData.h, строка 828 · prototype

```
void FComplexStatUtils::MergeAddAndMinMaxArray(TArray<FComplexStatMessage> & Dest,const TArray<FStatMessage> & Source,EComplexStatField::Type SumIndex,EComplexStatField::Type MaxIndex,EComplexStatField::Type MinIndex)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203137)

Комментарий исходника

```
Merges two complex stat message arrays.
```

<a id="sym-1230779"></a>

## FComplexStatUtils::DiviveStatArray

Source/Runtime/Core/Public/Stats/StatsData.h, строка 831 · prototype

```
void FComplexStatUtils::DiviveStatArray(TArray<FComplexStatMessage> & Dest,uint32 Div,EComplexStatField::Type SumIndex,EComplexStatField::Type DestIndex)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203138)

Комментарий исходника

```
Divides a complex stat array by the specified value.
```

<a id="sym-1230780"></a>

## FGameThreadStatsData::FGameThreadStatsData

Source/Runtime/Core/Public/Stats/StatsData.h, строка 873 · function

```
FGameThreadStatsData::FGameThreadStatsData(bool bInDrawOnlyRawStats,bool bInRenderStats)
```

AST · строки 873–876

```
874 Инициализирует — : bDrawOnlyRawStats(bInDrawOnlyRawStats) , bRenderStats(bInRenderStats)
876 Пустое тело функции.
```

<a id="sym-1230781"></a>

## FGameThreadStatsData::GetStatData

Source/Runtime/Core/Public/Stats/StatsData.h, строка 879 · function

```
const FComplexStatMessage * FGameThreadStatsData::GetStatData(const FName & StatName) const
```

Возвращает результат NameToStatMap.FindRef с аргументами StatName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 879–882

```
881 Возвращает NameToStatMap.FindRef(StatName)
```

<a id="sym-1230782"></a>

## FLatestGameThreadStatsData::FLatestGameThreadStatsData

Source/Runtime/Core/Public/Stats/StatsData.h, строка 907 · function

```
FLatestGameThreadStatsData::FLatestGameThreadStatsData()
```

AST · строки 907–910

```
908 Инициализирует — : Latest(nullptr)
909 Пустое тело функции.
```

<a id="sym-1230783"></a>

## FLatestGameThreadStatsData::~FLatestGameThreadStatsData

Source/Runtime/Core/Public/Stats/StatsData.h, строка 912 · function

```
FLatestGameThreadStatsData::~FLatestGameThreadStatsData()
```

AST · строки 912–916

```
914 Операция — delete Latest
915 Записывает в Latest значение nullptr
```

<a id="sym-1230784"></a>

## FLatestGameThreadStatsData::NewData

Source/Runtime/Core/Public/Stats/StatsData.h, строка 918 · prototype

```
void FLatestGameThreadStatsData::NewData(FGameThreadStatsData * Data)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203032)

<a id="sym-1230785"></a>

## FLatestGameThreadStatsData::Get

Source/Runtime/Core/Public/Stats/StatsData.h, строка 920 · prototype

```
FLatestGameThreadStatsData & FLatestGameThreadStatsData::Get()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203033)

<a id="sym-1230786"></a>

## FStatGroupGameThreadNotifier::Get

Source/Runtime/Core/Public/Stats/StatsData.h, строка 929 · prototype

```
FStatGroupGameThreadNotifier & FStatGroupGameThreadNotifier::Get()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203034)

<a id="sym-1230787"></a>

## FStatGroupGameThreadNotifier::NewData

Source/Runtime/Core/Public/Stats/StatsData.h, строка 931 · function

```
void FStatGroupGameThreadNotifier::NewData(FStatNameAndInfo NameAndInfo)
```

AST · строки 931–939

```
933 Вызывает NameAndInfos.Add(NameAndInfo)
934 Объявляет — const FName GroupName = NameAndInfo.GetGroupName();
935 Если (!GroupName.IsNone() && GroupName != NAME_Groups)
937   Вызывает StatGroupNames.Add(GroupName)
```

<a id="sym-1230788"></a>

## FStatGroupGameThreadNotifier::SendData

Source/Runtime/Core/Public/Stats/StatsData.h, строка 941 · function

```
void FStatGroupGameThreadNotifier::SendData()
```

AST · строки 941–950

```
943 Если (NameAndInfos.Num() > 0)
946   Вызывает check(NewStatGroupDelegate.IsBound())
947   Вызывает NewStatGroupDelegate.Execute(NameAndInfos)
948   Вызывает ClearData()
```

<a id="sym-1230789"></a>

## FStatGroupGameThreadNotifier::ClearData

Source/Runtime/Core/Public/Stats/StatsData.h, строка 952 · function

```
void FStatGroupGameThreadNotifier::ClearData()
```

Передаёт управление NameAndInfos.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 952–955

```
954 Вызывает NameAndInfos.Empty()
```

<a id="sym-1230790"></a>

## FStatGroupGameThreadNotifier::DECLARE_DELEGATE_OneParam

Source/Runtime/Core/Public/Stats/StatsData.h, строка 958 · prototype

```
FStatGroupGameThreadNotifier::DECLARE_DELEGATE_OneParam(FOnNewStatGroupRegistered,const TArray<FStatNameAndInfo> &)
```

Явное объявление · строки 958–958

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNewStatGroupRegistered,const TArray<FStatNameAndInfo> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1230791"></a>

## FStatGroupGameThreadNotifier::FStatGroupGameThreadNotifier

Source/Runtime/Core/Public/Stats/StatsData.h, строка 965 · function

```
FStatGroupGameThreadNotifier::FStatGroupGameThreadNotifier()
```

AST · строки 965–965

```
965 Пустое тело функции.
```

<a id="sym-1230792"></a>

## FStatGroupGameThreadNotifier::~FStatGroupGameThreadNotifier

Source/Runtime/Core/Public/Stats/StatsData.h, строка 966 · prototype

```
FStatGroupGameThreadNotifier::~FStatGroupGameThreadNotifier()
```

Явное объявление · строки 966–966

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1230793"></a>

## FCompressedStatsData::FCompressedStatsData

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 127 · function

```
FCompressedStatsData::FCompressedStatsData(TArray<uint8> & InSrcData,TArray<uint8> & InDestData)
```

AST · строки 127–131

```
128 Инициализирует — : SrcData( InSrcData ) , DestData( InDestData ) , bEndOfCompressedData( false )
131 Пустое тело функции.
```

<a id="sym-1230794"></a>

## FCompressedStatsData::WriteEndOfCompressedData

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 136 · function

```
void FCompressedStatsData::WriteEndOfCompressedData(FArchive & Writer)
```

AST · строки 136–141

```
138 Объявляет — int32 Marker = EStatsFileConstants::END_OF_COMPRESSED_DATA;
139 Вызывает check( Writer.IsSaving() )
140 Операция — Writer << Marker << Marker
```

<a id="sym-1230795"></a>

## operator <<

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 145 · function

```
FArchive & operator <<(FArchive & Ar,FCompressedStatsData & Data)
```

Границы Ctags · строки 145–160

```
147 Если ( Ar.IsSaving() )
149   Вызывает Data.WriteCompressed( Ar )
151 Иначе
151   Если ( Ar.IsLoading() )
153     Вызывает Data.ReadCompressed( Ar )
155   Иначе
157     Вызывает check( 0 )
159 Возвращает Ar
```

<a id="sym-1230796"></a>

## FCompressedStatsData::WriteCompressed

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 163 · function

```
void FCompressedStatsData::WriteCompressed(FArchive & Writer)
```

AST · строки 163–182

```
165 Объявляет — int32 UncompressedSize = SrcData.Num();
166 Если ( UncompressedSize > EStatsFileConstants::MAX_COMPRESSED_SIZE - EStatsFileConstants::DUMMY_HEADER_SIZE )
168   Объявляет — int32 DisabledCompressionSize = EStatsFileConstants::NO_COMPRESSION;
169   Операция — Writer << DisabledCompressionSize << UncompressedSize
170   Вызывает Writer.Serialize( SrcData.GetData(), UncompressedSize )
172 Иначе
174   Вызывает DestData.Reserve( EStatsFileConstants::MAX_COMPRESSED_SIZE )
175   Объявляет — int32 CompressedSize = (int32)DestData.GetAllocatedSize();
177   Объявляет — const bool bResult = FCompression::CompressMemory( NAME_Zlib, DestData.GetData(), CompressedSize, SrcData.GetData(), UncompressedSize );
178   Вызывает check( bResult )
179   Операция — Writer << CompressedSize << UncompressedSize
180   Вызывает Writer.Serialize( DestData.GetData(), CompressedSize )
```

<a id="sym-1230797"></a>

## FCompressedStatsData::ReadCompressed

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 185 · function

```
void FCompressedStatsData::ReadCompressed(FArchive & Reader)
```

AST · строки 185–213

```
187 Объявляет — int32 CompressedSize = 0;
188 Объявляет — int32 UncompressedSize = 0;
189 Операция — Reader << CompressedSize << UncompressedSize
191 Если ( CompressedSize == EStatsFileConstants::END_OF_COMPRESSED_DATA && UncompressedSize == EStatsFileConstants::END_OF_COMPRESSED_DATA )
193   Записывает в bEndOfCompressedData значение true
196 Иначе
196   Если ( CompressedSize == 0 )
198     Вызывает DestData.Reset( UncompressedSize )
199     Вызывает DestData.AddUninitialized( UncompressedSize )
200     Вызывает Reader.Serialize( DestData.GetData(), UncompressedSize )
202   Иначе
204     Вызывает SrcData.Reset( CompressedSize )
205     Вызывает DestData.Reset( UncompressedSize )
206     Вызывает SrcData.AddUninitialized( CompressedSize )
207     Вызывает DestData.AddUninitialized( UncompressedSize )
209     Вызывает Reader.Serialize( SrcData.GetData(), CompressedSize )
210     Объявляет — const bool bResult = FCompression::UncompressMemory(NAME_Zlib, DestData.GetData(), UncompressedSize, SrcData.GetData(), CompressedSize );
211     Вызывает check( bResult )
```

<a id="sym-1230798"></a>

## FCompressedStatsData::HasReachedEndOfCompressedData

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 219 · function

```
const bool FCompressedStatsData::HasReachedEndOfCompressedData() const
```

AST · строки 219–222

```
221 Возвращает bEndOfCompressedData
```

<a id="sym-1230799"></a>

## FStatsStreamHeader::FStatsStreamHeader

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 243 · function

```
FStatsStreamHeader::FStatsStreamHeader()
```

AST · строки 243–251

```
244 Инициализирует — : Version( 0 ) , FrameTableOffset( 0 ) , FNameTableOffset( 0 ) , NumFNames( 0 ) , MetadataMessagesOffset( 0 ) , NumMetadataMessages( 0 ) , bRawStatsFile( false )
251 Пустое тело функции.
```

<a id="sym-1230800"></a>

## FStatsStreamHeader::IsFinalized

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 283 · function

```
bool FStatsStreamHeader::IsFinalized() const
```

AST · строки 283–286

```
285 Возвращает NumMetadataMessages > 0 && MetadataMessagesOffset > 0 && FrameTableOffset > 0
```

<a id="sym-1230801"></a>

## FStatsStreamHeader::HasCompressedData

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 289 · function

```
bool FStatsStreamHeader::HasCompressedData() const
```

Результат определяет оператор >= для левого операнда Version и правого операнда EStatMagicWithHeader::HAS_COMPRESSED_DATA_VER.

AST · строки 289–292

```
291 Возвращает Version >= EStatMagicWithHeader::HAS_COMPRESSED_DATA_VER
```

<a id="sym-1230802"></a>

## operator <<

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 295 · function

```
FArchive & operator <<(FArchive & Ar,FStatsStreamHeader & Header)
```

Границы Ctags · строки 295–319

```
297 Операция — Ar << Header.Version
299 Если ( Ar.IsSaving() )
301   Вызывает Header.PlatformName.SerializeAsANSICharArray( Ar, 255 )
303 Иначе
303   Если ( Ar.IsLoading() )
305     Операция — Ar << Header.PlatformName
308 Операция — Ar << Header.FrameTableOffset
310 Операция — Ar << Header.FNameTableOffset << Header.NumFNames
313 Операция — Ar << Header.MetadataMessagesOffset << Header.NumMetadataMessages
316 Операция — Ar << Header.bRawStatsFile
318 Возвращает Ar
```

<a id="sym-1230803"></a>

## FStatsFrameInfo::FStatsFrameInfo

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 333 · function

```
FStatsFrameInfo::FStatsFrameInfo()
```

AST · строки 333–335

```
334 Инициализирует — : FrameFileOffset(0)
335 Пустое тело функции.
```

<a id="sym-1230804"></a>

## FStatsFrameInfo::FStatsFrameInfo

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 338 · function

```
FStatsFrameInfo::FStatsFrameInfo(int64 InFrameFileOffset)
```

AST · строки 338–340

```
339 Инициализирует — : FrameFileOffset(InFrameFileOffset)
340 Пустое тело функции.
```

<a id="sym-1230805"></a>

## FStatsFrameInfo::FStatsFrameInfo

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 343 · function

```
FStatsFrameInfo::FStatsFrameInfo(int64 InFrameFileOffset,TMap<uint32,int64> & InThreadCycles)
```

AST · строки 343–346

```
344 Инициализирует — : FrameFileOffset(InFrameFileOffset) , ThreadCycles(InThreadCycles)
346 Пустое тело функции.
```

<a id="sym-1230806"></a>

## operator <<

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 349 · function

```
FArchive & operator <<(FArchive & Ar,FStatsFrameInfo & Data)
```

Границы Ctags · строки 349–353

```
351 Операция — Ar << Data.ThreadCycles << Data.FrameFileOffset
352 Возвращает Ar
```

<a id="sym-1230807"></a>

## FStatsWriteStream::WriteMetadata

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 371 · prototype

```
void FStatsWriteStream::WriteMetadata(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203149)

Комментарий исходника

```
Writes metadata messages into the stream.
```

<a id="sym-1230808"></a>

## FStatsWriteStream::WriteCondensedMessages

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 374 · prototype

```
void FStatsWriteStream::WriteCondensedMessages(FArchive & Ar,int64 TargetFrame)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203150)

Комментарий исходника

```
Writes condensed messages into the stream.
```

<a id="sym-1230809"></a>

## FStatsWriteStream::WriteFName

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 377 · function

```
void FStatsWriteStream::WriteFName(FArchive & Ar,FStatNameAndInfo NameAndInfo)
```

AST · строки 377–397

```
379 Объявляет — FName RawName = NameAndInfo.GetRawName();
380 Объявляет — bool bSendFName = !FNamesSent.Contains( RawName.GetComparisonIndex() );
382 Объявляет — int32 ComparisonInt = RawName.GetComparisonIndex().ToUnstableInt();
383 Операция — Ar << ComparisonInt
385 Объявляет — int32 Number = NameAndInfo.GetRawNumber();
386 Если (bSendFName)
388   Вызывает FNamesSent.Add( RawName.GetComparisonIndex() )
389   Обновляет Number операцией |= с EStatMetaFlags::SendingFName << (EStatMetaFlags::Shift + EStatAllFields::StartShift)
391 Операция — Ar << Number
392 Если (bSendFName)
394   Объявляет — FString Name = RawName.ToString();
395   Операция — Ar << Name
```

<a id="sym-1230810"></a>

## FStatsWriteStream::WriteMessage

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 400 · function

```
void FStatsWriteStream::WriteMessage(FArchive & Ar,FStatMessage const & Item)
```

AST · строки 400–432

```
402 Вызывает WriteFName( Ar, Item.NameAndInfo )
403 Выбор ветви — switch (Item.NameAndInfo.GetField<EStatDataType>())
405   Ветка EStatDataType::ST_int64
407     Объявляет — int64 Payload = Item.GetValue_int64();
408     Операция — Ar << Payload
409     Выходит из ближайшего цикла или switch — break;
412   Ветка EStatDataType::ST_double
414     Объявляет — double Payload = Item.GetValue_double();
415     Операция — Ar << Payload
416     Выходит из ближайшего цикла или switch — break;
419   Ветка EStatDataType::ST_FName
421     Вызывает WriteFName( Ar, FStatNameAndInfo( Item.GetValue_FName(), false ) )
422     Выходит из ближайшего цикла или switch — break;
425   Ветка EStatDataType::ST_Ptr
427     Объявляет — uint64 Payload = Item.GetValue_Ptr();
428     Операция — Ar << Payload
429     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1230811"></a>

## IStatsWriteFile::IStatsWriteFile

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 484 · prototype

```
IStatsWriteFile::IStatsWriteFile()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203151)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1230812"></a>

## IStatsWriteFile::~IStatsWriteFile

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 488 · prototype

```
IStatsWriteFile::~IStatsWriteFile()
```

Явное объявление · строки 488–488

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1230813"></a>

## IStatsWriteFile::Start

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 491 · prototype

```
void IStatsWriteFile::Start(const FString & InFilename)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203152)

Комментарий исходника

```
Creates a file writer and registers for the data delegate.
```

<a id="sym-1230814"></a>

## IStatsWriteFile::Stop

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 494 · prototype

```
void IStatsWriteFile::Stop()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203153)

Комментарий исходника

```
Finalizes writing the stats data and unregisters the data delegate.
```

<a id="sym-1230815"></a>

## IStatsWriteFile::GetFileMetaDesc

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 499 · prototype

```
FText IStatsWriteFile::GetFileMetaDesc() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203154)

Комментарий исходника

```
@return the stats file metadata description like the current size and the duration of the stats session.
```

<a id="sym-1230816"></a>

## IStatsWriteFile::SetDataDelegate

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 503 · prototype

```
void IStatsWriteFile::SetDataDelegate(bool bSet)
```

Явное объявление · строки 503–503

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1230817"></a>

## IStatsWriteFile::FinalizeSavingData

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 506 · function

```
void IStatsWriteFile::FinalizeSavingData(int64 FrameFileOffset)
```

Границы Ctags · строки 506–507

```
507 Пустое тело функции.
```

<a id="sym-1230818"></a>

## IStatsWriteFile::IsValid

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 509 · function

```
bool IStatsWriteFile::IsValid() const
```

AST · строки 509–512

```
511 Возвращает !!File
```

<a id="sym-1230819"></a>

## IStatsWriteFile::WriteHeader

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 515 · prototype

```
void IStatsWriteFile::WriteHeader()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203155)

Комментарий исходника

```
Writes magic value, dummy header and initial metadata.
```

<a id="sym-1230820"></a>

## IStatsWriteFile::Finalize

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 519 · prototype

```
void IStatsWriteFile::Finalize()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203156)

Комментарий исходника

```
Finalizes writing to the file.
```

<a id="sym-1230821"></a>

## IStatsWriteFile::WaitTask

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 522 · prototype

```
void IStatsWriteFile::WaitTask()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203157)

Комментарий исходника

```
Waits on the async send task to complete.
```

<a id="sym-1230822"></a>

## IStatsWriteFile::SendTask

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 525 · prototype

```
void IStatsWriteFile::SendTask()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203158)

Комментарий исходника

```
Sends the data to the file via async task.
```

<a id="sym-1230823"></a>

## FStatsWriteFile::FStatsWriteFile

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 539 · function

```
FStatsWriteFile::FStatsWriteFile()
```

Выполняет присваивание Header.bRawStatsFile из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 539–542

```
541 Записывает в Header.bRawStatsFile значение false
```

<a id="sym-1230824"></a>

## FStatsWriteFile::SetDataDelegate

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 545 · prototype

```
void FStatsWriteFile::SetDataDelegate(bool bSet)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203159)

<a id="sym-1230825"></a>

## FStatsWriteFile::FinalizeSavingData

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 547 · prototype

```
void FStatsWriteFile::FinalizeSavingData(int64 FrameFileOffset)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203161)

<a id="sym-1230826"></a>

## FStatsWriteFile::WriteFrame

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 553 · prototype

```
void FStatsWriteFile::WriteFrame(int64 TargetFrame)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203160)

Комментарий исходника

```
Grabs a frame from the local FStatsThreadState and adds it to the output.
Called from the stats thread, but the data is saved using the the FAsyncStatsWrite.
```

<a id="sym-1230827"></a>

## FRawStatsWriteFile::FRawStatsWriteFile

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 563 · function

```
FRawStatsWriteFile::FRawStatsWriteFile()
```

AST · строки 563–567

```
564 Инициализирует — : bWrittenOffsetToData(false)
566 Записывает в Header.bRawStatsFile значение true
```

<a id="sym-1230828"></a>

## FRawStatsWriteFile::SetDataDelegate

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 570 · prototype

```
void FRawStatsWriteFile::SetDataDelegate(bool bSet)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203162)

<a id="sym-1230829"></a>

## FRawStatsWriteFile::WriteRawStatPacket

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 572 · prototype

```
void FRawStatsWriteFile::WriteRawStatPacket(const FStatPacket * StatPacket)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203163)

<a id="sym-1230830"></a>

## FRawStatsWriteFile::WriteStatPacket

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 575 · prototype

```
void FRawStatsWriteFile::WriteStatPacket(FArchive & Ar,FStatPacket & StatPacket)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203164)

Комментарий исходника

```
Write a stat packed into the specified archive.
```

<a id="sym-1230831"></a>

## FStatsLoadedState::FStatsLoadedState

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 589 · function

```
FStatsLoadedState::FStatsLoadedState()
```

AST · строки 589–592

```
590 Инициализирует — : MaxFrameSeen( 0 ) , MinFrameSeen( -1 )
592 Пустое тело функции.
```

<a id="sym-1230832"></a>

## FStatsLoadedState::ProcessMetaDataAndLeaveDataOnly

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 595 · prototype

```
void FStatsLoadedState::ProcessMetaDataAndLeaveDataOnly(TArray<FStatMessage> & CondensedMessages)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203144)

Комментарий исходника

```
Method to update the internal metadata. Metadata messages are removed from the array.
```

<a id="sym-1230833"></a>

## FStatsLoadedState::AddFrameFromCondensedMessages

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 602 · prototype

```
void FStatsLoadedState::AddFrameFromCondensedMessages(TArray<FStatMessage> & CondensedMessages)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203145)

Комментарий исходника

```
Method to place the data into the history,
maintains the history based on the requested number of frames to keep in the history.
The condensed messages are emplaced in the condensed history.
```

<a id="sym-1230834"></a>

## FStatsLoadedState::GetOldestValidFrame

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 605 · prototype

```
int64 FStatsLoadedState::GetOldestValidFrame() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203146)

Комментарий исходника

```
Return the oldest frame of data we have. *
```

<a id="sym-1230835"></a>

## FStatsLoadedState::GetLatestValidFrame

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 608 · prototype

```
int64 FStatsLoadedState::GetLatestValidFrame() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203147)

Комментарий исходника

```
Return the newest frame of data we have. *
```

<a id="sym-1230836"></a>

## FStatsLoadedState::AdvanceFrameForLoad

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 612 · prototype

```
void FStatsLoadedState::AdvanceFrameForLoad(TArray<FStatMessage> & CondensedMessages)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203148)

Комментарий исходника

```
Internal method to scan the messages to find the current game/render thread frame.
```

<a id="sym-1230837"></a>

## FStatsReadStream::ReadHeader

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 637 · function

```
bool FStatsReadStream::ReadHeader(FArchive & Ar)
```

AST · строки 637–672

```
639 Объявляет — bool bStatWithHeader = false;
641 Объявляет — uint32 Magic = 0;
642 Операция — Ar << Magic
643 Если ( Magic == EStatMagicNoHeader::MAGIC_NO_HEADER )
647 Иначе
647   Если ( Magic == EStatMagicNoHeader::MAGIC_NO_HEADER_SWAPPED )
649     Вызывает Ar.SetByteSwapping( true )
651   Иначе
651     Если ( Magic == EStatMagicWithHeader::MAGIC )
653       Записывает в bStatWithHeader значение true
655     Иначе
655       Если ( Magic == EStatMagicWithHeader::MAGIC_SWAPPED )
657         Записывает в bStatWithHeader значение true
658         Вызывает Ar.SetByteSwapping( true )
660       Иначе
662         Возвращает false
666 Если ( bStatWithHeader )
668   Операция — Ar << Header
671 Возвращает true
```

<a id="sym-1230838"></a>

## FStatsReadStream::ReadStatPacket

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 675 · function

```
void FStatsReadStream::ReadStatPacket(FArchive & Ar,FStatPacket & StatPacked)
```

AST · строки 675–692

```
677 Операция — Ar << StatPacked.Frame
678 Операция — Ar << StatPacked.ThreadId
679 Объявляет — int32 MyThreadType = 0;
680 Операция — Ar << MyThreadType
681 Записывает в StatPacked.ThreadType значение (EThreadType::Type)MyThreadType
683 Операция — Ar << StatPacked.bBrokenCallstacks
685 Объявляет — int32 NumMessages = 0;
686 Операция — Ar << NumMessages
687 Вызывает StatPacked.StatMessages.Reserve( NumMessages )
688 Цикл — for( int32 MessageIndex = 0; MessageIndex < NumMessages; ++MessageIndex )
690   Операция — new(StatPacked.StatMessages) FStatMessage( ReadMessage( Ar, true ) )
```

<a id="sym-1230839"></a>

## FStatsReadStream::ReadFName

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 695 · function

```
FStatNameAndInfo FStatsReadStream::ReadFName(FArchive & Ar,bool bHasFNameMap)
```

AST · строки 695–756

```
700 Объявляет — int32 Index = 0;
701 Операция — Ar << Index
702 Объявляет — int32 Number = 0;
703 Операция — Ar << Number
704 Объявляет — FName TheFName;
706 Если ( !bHasFNameMap )
708   Если ( Number & (EStatMetaFlags::SendingFName << (EStatMetaFlags::Shift + EStatAllFields::StartShift)) )
710     Объявляет — FString Name;
711     Операция — Ar << Name
713     Записывает в TheFName значение FName( *Name )
714     Вызывает FNamesIndexMap.Add( Index, TheFName.GetComparisonIndex() )
715     Обновляет Number операцией &= с ~(EStatMetaFlags::SendingFName << (EStatMetaFlags::Shift + EStatAllFields::StartShift))
717   Иначе
719     Если ( FNamesIndexMap.Contains( Index ) )
721       Объявляет — const FNameEntryId MyIndex = FNamesIndexMap.FindChecked( Index );
722       Записывает в TheFName значение FName( MyIndex, MyIndex, 0 )
724     Иначе
726       Записывает в TheFName значение FName( "Unknown FName" )
727       Записывает в Number значение 0
728       Вызывает UE_LOGF( LogTemp, Warning, "Missing FName Indexed: %d, %d", Index, Number )
732 Иначе
734   Если ( Number & (EStatMetaFlags::SendingFName << (EStatMetaFlags::Shift + EStatAllFields::StartShift)) )
736     Объявляет — FString Name;
737     Операция — Ar << Name
738     Обновляет Number операцией &= с ~(EStatMetaFlags::SendingFName << (EStatMetaFlags::Shift + EStatAllFields::StartShift))
740   Если ( FNamesIndexMap.Contains( Index ) )
742     Объявляет — const FNameEntryId MyIndex = FNamesIndexMap.FindChecked( Index );
743     Записывает в TheFName значение FName( MyIndex, MyIndex, 0 )
745   Иначе
747     Записывает в TheFName значение FName( "Unknown FName" )
748     Записывает в Number значение 0
749     Вызывает UE_LOGF( LogTemp, Warning, "Missing FName Indexed: %d, %d", Index, Number )
753 Объявляет — FStatNameAndInfo Result( TheFName, false );
754 Вызывает Result.SetNumberDirect( Number )
755 Возвращает Result
```

<a id="sym-1230840"></a>

## FStatsReadStream::ReadMessage

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 759 · function

```
FStatMessage FStatsReadStream::ReadMessage(FArchive & Ar,bool bHasFNameMap=false)
```

AST · строки 759–797

```
761 Объявляет — FStatMessage Result( ReadFName( Ar, bHasFNameMap ) );
762 Вызывает Result.Clear()
763 Выбор ветви — switch( Result.NameAndInfo.GetField<EStatDataType>() )
765   Ветка EStatDataType::ST_int64
767     Объявляет — int64 Payload = 0;
768     Операция — Ar << Payload
769     Записывает в Result.GetValue_int64() значение Payload
770     Выходит из ближайшего цикла или switch — break;
773   Ветка EStatDataType::ST_double
775     Объявляет — double Payload = 0;
776     Операция — Ar << Payload
777     Записывает в Result.GetValue_double() значение Payload
778     Выходит из ближайшего цикла или switch — break;
781   Ветка EStatDataType::ST_FName
783     Объявляет — FStatNameAndInfo Payload( ReadFName( Ar, bHasFNameMap ) );
784     Записывает в Result.GetValue_FMinimalName() значение NameToMinimalName( Payload.GetRawName() )
785     Выходит из ближайшего цикла или switch — break;
788   Ветка EStatDataType::ST_Ptr
790     Объявляет — uint64 Payload = 0;
791     Операция — Ar << Payload
792     Записывает в Result.GetValue_Ptr() значение Payload
793     Выходит из ближайшего цикла или switch — break;
796 Возвращает Result
```

<a id="sym-1230841"></a>

## FStatsReadStream::ReadFramesOffsets

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 803 · function

```
void FStatsReadStream::ReadFramesOffsets(FArchive & Ar)
```

AST · строки 803–807

```
805 Вызывает Ar.Seek( Header.FrameTableOffset )
806 Операция — Ar << FramesInfo
```

<a id="sym-1230842"></a>

## FStatsReadStream::ReadFNamesAndMetadataMessages

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 813 · function

```
void FStatsReadStream::ReadFNamesAndMetadataMessages(FArchive & Ar,TArray64<FStatMessage> & out_MetadataMessages)
```

AST · строки 813–830

```
816 Вызывает Ar.Seek(Header.FNameTableOffset)
817 Вызывает out_MetadataMessages.Reserve(Header.NumFNames)
818 Цикл — for (uint64 Index = 0; Index < Header.NumFNames; Index++)
820   Вызывает ReadFName(Ar, false)
824 Вызывает Ar.Seek(Header.MetadataMessagesOffset)
825 Вызывает out_MetadataMessages.Reserve(Header.NumMetadataMessages)
826 Цикл — for (uint64 Index = 0; Index < Header.NumMetadataMessages; Index++)
828   Вызывает out_MetadataMessages.Add(ReadMessage(Ar, false))
```

<a id="sym-1230843"></a>

## FRawStatsFileInfo::FRawStatsFileInfo

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 837 · function

```
FRawStatsFileInfo::FRawStatsFileInfo()
```

AST · строки 837–842

```
838 Инициализирует — : TotalPacketsSize( 0 ) , TotalStatMessagesNum( 0 ) , MaximumPacketSize( 0 ) , TotalPacketsNum( 0 )
842 Пустое тело функции.
```

<a id="sym-1230844"></a>

## FAsyncStatsFile::FAsyncStatsFile

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 896 · prototype

```
FAsyncStatsFile::FAsyncStatsFile(FStatsReadFile * InOwner)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203165)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1230845"></a>

## FAsyncStatsFile::DoWork

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 899 · prototype

```
void FAsyncStatsFile::DoWork()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203166)

Комментарий исходника

```
Call DoWork on the parent
```

<a id="sym-1230846"></a>

## FAsyncStatsFile::GetStatId

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 901 · function

```
TStatId FAsyncStatsFile::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 901–904

```
903 Возвращает TStatId()
```

<a id="sym-1230847"></a>

## FAsyncStatsFile::CanAbandon

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 907 · function

```
bool FAsyncStatsFile::CanAbandon()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 907–910

```
909 Возвращает true
```

<a id="sym-1230848"></a>

## FAsyncStatsFile::Abandon

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 913 · prototype

```
void FAsyncStatsFile::Abandon()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203167)

Комментарий исходника

```
Abandon this task.
```

<a id="sym-1230849"></a>

## FStackState::FStackState

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 924 · function

```
FStackState::FStackState()
```

AST · строки 924–926

```
925 Инициализирует — : bIsBrokenCallstack( false )
926 Пустое тело функции.
```

<a id="sym-1230850"></a>

## FStatsReader::Create

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 946 · function

```
T * FStatsReader::Create(const TCHAR * Filename)
```

AST · строки 946–955

```
948 Объявляет — T* StatsReadFile = new T( Filename );
949 Объявляет — const bool bValid = StatsReadFile->PrepareLoading();
950 Если (!bValid)
952   Операция — delete StatsReadFile
954 Возвращает bValid ? StatsReadFile : nullptr
```

<a id="sym-1230851"></a>

## FStatsReadFile::ReadAndProcessSynchronously

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 969 · prototype

```
void FStatsReadFile::ReadAndProcessSynchronously()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203168)

Комментарий исходника

```
Reads and processes the file on the current thread. This is a blocking operation.
```

<a id="sym-1230852"></a>

## FStatsReadFile::ReadAndProcessAsynchronously

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 972 · prototype

```
void FStatsReadFile::ReadAndProcessAsynchronously()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203169)

Комментарий исходника

```
Reads and processes the file using the async tasks on the pool thread. The read data is sent to the game thread using the task graph. This is a non-blocking operation.
```

<a id="sym-1230853"></a>

## FStatsReadFile::SetHistoryFrames

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 975 · prototype

```
void FStatsReadFile::SetHistoryFrames(int32 InHistoryFrames)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203170)

Комментарий исходника

```
Sets the number of frame to be stored for future use.
```

<a id="sym-1230854"></a>

## FStatsReadFile::GetNumFrames

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 982 · function

```
int32 FStatsReadFile::GetNumFrames() const
```

AST · строки 982–985

```
984 Возвращает NumFrames
```

<a id="sym-1230855"></a>

## FStatsReadFile::FStatsReadFile

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 989 · prototype

```
FStatsReadFile::FStatsReadFile(const TCHAR * InFilename,bool bInRawStatsFile)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203171)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1230856"></a>

## FStatsReadFile::~FStatsReadFile

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 993 · prototype

```
FStatsReadFile::~FStatsReadFile()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203173)

Комментарий исходника

```
Destructor.
```

<a id="sym-1230857"></a>

## FStatsReadFile::PrepareLoading

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1000 · prototype

```
bool FStatsReadFile::PrepareLoading()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203172)

Комментарий исходника

```
Prepares file to be loaded, makes sanity checks, reads and initializes metadata
@return true, if the process was completed successfully
```

<a id="sym-1230858"></a>

## FStatsReadFile::ReadStats

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1003 · prototype

```
void FStatsReadFile::ReadStats()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203175)

Комментарий исходника

```
Reads stats from the file.
```

<a id="sym-1230859"></a>

## FStatsReadFile::ReadRawStats

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1006 · prototype

```
void FStatsReadFile::ReadRawStats()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203176)

Комментарий исходника

```
Reads raw stats.
```

<a id="sym-1230860"></a>

## FStatsReadFile::ReadRegularStats

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1009 · prototype

```
void FStatsReadFile::ReadRegularStats()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203178)

Комментарий исходника

```
Reads regular stats.
```

<a id="sym-1230861"></a>

## FStatsReadFile::PreProcessStats

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1012 · prototype

```
void FStatsReadFile::PreProcessStats()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203179)

Комментарий исходника

```
Called before started processing.
```

<a id="sym-1230862"></a>

## FStatsReadFile::ProcessStats

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1015 · prototype

```
void FStatsReadFile::ProcessStats()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203180)

Комментарий исходника

```
Processes combined history using the internal functionality and provided overloaded Process*Operation methods.
```

<a id="sym-1230863"></a>

## FStatsReadFile::ReadStatsFrame

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1018 · function

```
void FStatsReadFile::ReadStatsFrame(const TArray<FStatMessage> & CondensedMessages,const int64 Frame)
```

AST · строки 1018–1019

```
1019 Пустое тело функции.
```

<a id="sym-1230864"></a>

## FStatsReadFile::PostProcessStats

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1022 · prototype

```
void FStatsReadFile::PostProcessStats()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203181)

Комментарий исходника

```
Called after finished processing combined history.
```

<a id="sym-1230865"></a>

## FStatsReadFile::ProcessAdvanceFrameEventGameThreadOperation

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1025 · function

```
void FStatsReadFile::ProcessAdvanceFrameEventGameThreadOperation(const FStatMessage & Message,const FStackState & StackState)
```

AST · строки 1025–1026

```
1026 Пустое тело функции.
```

<a id="sym-1230866"></a>

## FStatsReadFile::ProcessAdvanceFrameEventRenderThreadOperation

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1029 · function

```
void FStatsReadFile::ProcessAdvanceFrameEventRenderThreadOperation(const FStatMessage & Message,const FStackState & StackState)
```

AST · строки 1029–1030

```
1030 Пустое тело функции.
```

<a id="sym-1230867"></a>

## FStatsReadFile::ProcessCycleScopeStartOperation

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1033 · function

```
void FStatsReadFile::ProcessCycleScopeStartOperation(const FStatMessage & Message,const FStackState & StackState)
```

AST · строки 1033–1034

```
1034 Пустое тело функции.
```

<a id="sym-1230868"></a>

## FStatsReadFile::ProcessCycleScopeEndOperation

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1037 · function

```
void FStatsReadFile::ProcessCycleScopeEndOperation(const FStatMessage & Message,const FStackState & StackState)
```

AST · строки 1037–1038

```
1038 Пустое тело функции.
```

<a id="sym-1230869"></a>

## FStatsReadFile::ProcessSpecialMessageMarkerOperation

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1041 · function

```
void FStatsReadFile::ProcessSpecialMessageMarkerOperation(const FStatMessage & Message,const FStackState & StackState)
```

AST · строки 1041–1042

```
1042 Пустое тело функции.
```

<a id="sym-1230870"></a>

## FStatsReadFile::SetProcessingStage

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1045 · function

```
void FStatsReadFile::SetProcessingStage(EStatsProcessingStage NewStage)
```

AST · строки 1045–1052

```
1047 Если (GetProcessingStage() != NewStage)
1049   Вызывает ProcessingStage.Set( int32( NewStage ) )
1050   Вызывает StageProgress.Set( 0 )
```

<a id="sym-1230871"></a>

## FStatsReadFile::GetProcessingStage

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1058 · function

```
const EStatsProcessingStage FStatsReadFile::GetProcessingStage() const
```

AST · строки 1058–1061

```
1060 Возвращает EStatsProcessingStage( ProcessingStage.GetValue() )
```

<a id="sym-1230872"></a>

## FStatsReadFile::IsProcessingStopped

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1066 · function

```
const bool FStatsReadFile::IsProcessingStopped() const
```

AST · строки 1066–1069

```
1068 Возвращает GetProcessingStage() == EStatsProcessingStage::SPS_Stopped
```

<a id="sym-1230873"></a>

## FStatsReadFile::GetProcessingStageAsString

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1074 · function

```
FString FStatsReadFile::GetProcessingStageAsString() const
```

AST · строки 1074–1112

```
1076 Объявляет — const EStatsProcessingStage Stage = GetProcessingStage();
1077 Объявляет — FString Result;
1078 Если (Stage== EStatsProcessingStage::SPS_Started)
1080   Записывает в Result значение TEXT( "SPS_Started" )
1082 Иначе
1082   Если (Stage == EStatsProcessingStage::SPS_ReadStats)
1084     Записывает в Result значение TEXT( "SPS_ReadStats" )
1086   Иначе
1086     Если (Stage == EStatsProcessingStage::SPS_PreProcessStats)
1088       Записывает в Result значение TEXT( "SPS_PreProcessStats" )
1090     Иначе
1090       Если (Stage == EStatsProcessingStage::SPS_ProcessStats)
1092         Записывает в Result значение TEXT( "SPS_ProcessStats" )
1094       Иначе
1094         Если (Stage == EStatsProcessingStage::SPS_PostProcessStats)
1096           Записывает в Result значение TEXT( "SPS_PostProcessStats" )
1098         Иначе
1098           Если (Stage == EStatsProcessingStage::SPS_Finished)
1100             Записывает в Result значение TEXT( "SPS_Finished" )
1102           Иначе
1102             Если (Stage == EStatsProcessingStage::SPS_Stopped)
1104               Записывает в Result значение TEXT( "SPS_Stopped" )
1106             Иначе
1106               Если (Stage == EStatsProcessingStage::SPS_Invalid)
1108                 Записывает в Result значение TEXT( "SPS_Invalid" )
1111 Возвращает Result
```

<a id="sym-1230874"></a>

## FStatsReadFile::GetStageProgress

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1117 · function

```
int32 FStatsReadFile::GetStageProgress() const
```

Возвращает результат StageProgress.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1117–1120

```
1119 Возвращает StageProgress.GetValue()
```

<a id="sym-1230875"></a>

## FStatsReadFile::IsBusy

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1125 · function

```
bool FStatsReadFile::IsBusy()
```

AST · строки 1125–1128

```
1127 Возвращает AsyncWork != nullptr ? !AsyncWork->IsDone() : false
```

<a id="sym-1230876"></a>

## FStatsReadFile::RequestStop

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1131 · function

```
void FStatsReadFile::RequestStop()
```

Выполняет присваивание bShouldStopProcessing из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1131–1134

```
1133 Записывает в bShouldStopProcessing значение true
```

<a id="sym-1230877"></a>

## FStatsReadFile::UpdateReadStageProgress

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1140 · prototype

```
void FStatsReadFile::UpdateReadStageProgress()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203182)

Комментарий исходника

```
Updates read stage progress periodically, does debug logging if enabled.
```

<a id="sym-1230878"></a>

## FStatsReadFile::UpdateCombinedHistoryStats

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1143 · prototype

```
void FStatsReadFile::UpdateCombinedHistoryStats()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203183)

Комментарий исходника

```
Dumps combined history stats. Only for raw stats.
```

<a id="sym-1230879"></a>

## FStatsReadFile::UpdateProcessStageProgress

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1148 · prototype

```
void FStatsReadFile::UpdateProcessStageProgress(const int32 CurrentStatMessageIndex,const int32 FrameIndex,const int32 PacketIndex)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203184)

Комментарий исходника

```
Updates process stage progress periodically, does debug logging if enabled.
```

<a id="sym-1230880"></a>

## FCommandStatsFile::Get

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1208 · prototype

```
FCommandStatsFile & FCommandStatsFile::Get()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203185)

Комментарий исходника

```
Access to the singleton.
```

<a id="sym-1230881"></a>

## FCommandStatsFile::FCommandStatsFile

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1211 · function

```
FCommandStatsFile::FCommandStatsFile()
```

AST · строки 1211–1214

```
1212 Инициализирует — : FirstFrame(-1) , CurrentStatsFile(nullptr)
1214 Пустое тело функции.
```

<a id="sym-1230882"></a>

## FCommandStatsFile::Start

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1217 · prototype

```
void FCommandStatsFile::Start(const FString & Filename)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203186)

Комментарий исходника

```
Stat StartFile.
```

<a id="sym-1230883"></a>

## FCommandStatsFile::StartRaw

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1220 · prototype

```
void FCommandStatsFile::StartRaw(const FString & Filename)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203187)

Комментарий исходника

```
Stat StartFileRaw.
```

<a id="sym-1230884"></a>

## FCommandStatsFile::Stop

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1223 · prototype

```
void FCommandStatsFile::Stop()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203188)

Комментарий исходника

```
Stat StopFile.
```

<a id="sym-1230885"></a>

## FCommandStatsFile::TestLastSaved

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1226 · prototype

```
void FCommandStatsFile::TestLastSaved()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203189)

Комментарий исходника

```
Test file by loading the last capture.
```

<a id="sym-1230886"></a>

## FCommandStatsFile::IsStatFileActive

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1231 · function

```
bool FCommandStatsFile::IsStatFileActive() const
```

AST · строки 1231–1234

```
1233 Возвращает StatFileActiveCounter.GetValue() > 0
```

<a id="sym-1230887"></a>

## FCommandStatsFile::GetFileMetaDesc

Source/Runtime/Core/Public/Stats/StatsFile.h, строка 1239 · function

```
FText FCommandStatsFile::GetFileMetaDesc() const
```

AST · строки 1239–1246

```
1241 Если (IsStatFileActive() && CurrentStatsFile != nullptr)
1243   Возвращает CurrentStatsFile->GetFileMetaDesc()
1245 Возвращает FText()
```

<a id="sym-1230888"></a>

## FStatsTreeElement::FStatsTreeElement

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 31 · prototype

```
FStatsTreeElement::FStatsTreeElement()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203192)

Комментарий исходника

```
Default constructor
```

<a id="sym-1230889"></a>

## FStatsTreeElement::GetFName

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 34 · prototype

```
FName FStatsTreeElement::GetFName() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203193)

Комментарий исходника

```
Returns the name of this element
```

<a id="sym-1230890"></a>

## FStatsTreeElement::GetName

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 37 · prototype

```
FString FStatsTreeElement::GetName() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203194)

Комментарий исходника

```
Returns the name of this element as a FString
```

<a id="sym-1230891"></a>

## FStatsTreeElement::GetPath

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 45 · prototype

```
FString FStatsTreeElement::GetPath() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203195)

Комментарий исходника

```
Returns the invocation path of this element.
The path is a period-separated string of all of the nested
profiling scopes.
For example: main.MyClass::Method.Algo::Sort
```

<a id="sym-1230892"></a>

## FStatsTreeElement::Num

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 49 · prototype

```
uint32 FStatsTreeElement::Num(bool bInclusive=false) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203196)

Комментарий исходника

```
Returns the number of invocations collected into this element
@param bInclusive If true the invocations will contain the invocations used by child elements
```

<a id="sym-1230893"></a>

## FStatsTreeElement::TotalCycles

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 53 · prototype

```
uint32 FStatsTreeElement::TotalCycles(bool bInclusive=true) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203197)

Комментарий исходника

```
Returns the total number of cycles recorded
@param bInclusive If true the cycles will contain the cycles used by child elements
```

<a id="sym-1230894"></a>

## FStatsTreeElement::MaxCycles

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 56 · prototype

```
uint32 FStatsTreeElement::MaxCycles(bool bInclusive=true) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203198)

Комментарий исходника

```
Returns the number of maximum cycles for this element (and children)
```

<a id="sym-1230895"></a>

## FStatsTreeElement::TotalSeconds

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 60 · prototype

```
double FStatsTreeElement::TotalSeconds(bool bInclusive=true) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203199)

Комментарий исходника

```
Returns the total number of seconds recorded
@param bInclusive If true the time will contain the cycles used by child elements
```

<a id="sym-1230896"></a>

## FStatsTreeElement::AverageSeconds

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 64 · prototype

```
double FStatsTreeElement::AverageSeconds(bool bInclusive=true) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203200)

Комментарий исходника

```
Returns the average number of seconds recorded (total / num)
@param bInclusive If true the time will contain the cycles used by child elements
```

<a id="sym-1230897"></a>

## FStatsTreeElement::Contribution

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 70 · prototype

```
double FStatsTreeElement::Contribution(bool bAgainstMaximum=false,bool bInclusive=true) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203201)

Комментарий исходника

```
Returns the contribution between 0.0 and 1.0 within the parent element.
1.0 means that 100% of the time of the parent element is spent in this child.
@param bAgainstMaximum If true the ratio is expressed against the largest time in the tree
@param bInclusive If true the time will contain the cycles used by child elements
```

<a id="sym-1230898"></a>

## FStatsTreeElement::GetChildren

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 73 · prototype

```
const TArray<TSharedPtr<FStatsTreeElement>> & FStatsTreeElement::GetChildren() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203202)

Комментарий исходника

```
Returns all child elements
```

<a id="sym-1230899"></a>

## FStatsTreeElement::FindChild

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 93 · prototype

```
FStatsTreeElement * FStatsTreeElement::FindChild(const FString & InPath)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203203)

Комментарий исходника

```
returns the child or nullptr based on a given path
```

<a id="sym-1230900"></a>

## FStatsTreeElement::UpdatePostMeasurement

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 95 · prototype

```
void FStatsTreeElement::UpdatePostMeasurement(double InCyclesPerTimerToRemove=0)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203204)

<a id="sym-1230901"></a>

## FStatsHierarchical::FScope::FScope

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 145 · function

```
FStatsHierarchical::FScope::FScope(const ANSICHAR * InLabel)
```

AST · строки 145–150

```
147 Ветка препроцессора — #if STATS
148   Вызывает FStatsHierarchical::BeginMeasurement(InLabel)
```

<a id="sym-1230902"></a>

## FStatsHierarchical::FScope::~FScope

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 152 · function

```
FStatsHierarchical::FScope::~FScope()
```

AST · строки 152–157

```
154 Ветка препроцессора — #if STATS
155   Вызывает FStatsHierarchical::EndMeasurement()
```

<a id="sym-1230903"></a>

## FStatsHierarchical::BeginMeasurements

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 161 · prototype

```
void FStatsHierarchical::BeginMeasurements()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203209)

Комментарий исходника

```
Enabled measurements / profiling
```

<a id="sym-1230904"></a>

## FStatsHierarchical::IsEnabled

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 164 · prototype

```
bool FStatsHierarchical::IsEnabled()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203210)

Комментарий исходника

```
Returns true if measurements are enabled
```

<a id="sym-1230905"></a>

## FStatsHierarchical::EndMeasurements

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 171 · prototype

```
FStatsTreeElement FStatsHierarchical::EndMeasurements(FStatsTreeElement MeasurementsToMerge=FStatsTreeElement (),bool bAddUntrackedElements=true)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203211)

Комментарий исходника

```
Ends measurements / profiling and returns the compacted profiling tree.
@param MeasurementsToMerge The baseline for the measurement.
@param bAddUntrackedElements If true adds an element for untracked time (time not profiled) for each node in the tree.
```

<a id="sym-1230906"></a>

## FStatsHierarchical::GetLastMeasurements

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 174 · prototype

```
FStatsTreeElement FStatsHierarchical::GetLastMeasurements()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203213)

Комментарий исходника

```
Returns the last recorded profiling tree
```

<a id="sym-1230907"></a>

## FStatsHierarchical::DumpMeasurements

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 177 · prototype

```
void FStatsHierarchical::DumpMeasurements(FMessageLog & Log,bool bSortByDuration=true)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203214)

Комментарий исходника

```
Prints the results into a provided log
```

<a id="sym-1230908"></a>

## FStatsHierarchical::GetUntrackedTimeName

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 180 · prototype

```
FName FStatsHierarchical::GetUntrackedTimeName()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203216)

Комментарий исходника

```
Returns the name to use for untracked time
```

<a id="sym-1230909"></a>

## FStatsHierarchical::FHierarchicalStatEntry::FHierarchicalStatEntry

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 189 · function

```
FStatsHierarchical::FHierarchicalStatEntry::FHierarchicalStatEntry(const ANSICHAR * InLabel,uint32 InCycles)
```

AST · строки 189–193

```
190 Инициализирует — :Label(InLabel) , Cycles(InCycles)
192 Пустое тело функции.
```

<a id="sym-1230910"></a>

## FStatsHierarchical::FHierarchicalStatEntry::FHierarchicalStatEntry

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 195 · function

```
FStatsHierarchical::FHierarchicalStatEntry::FHierarchicalStatEntry()
```

AST · строки 195–199

```
196 Инициализирует — :Label(nullptr) , Cycles(0)
198 Пустое тело функции.
```

<a id="sym-1230911"></a>

## FStatsHierarchical::BeginMeasurement

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 211 · prototype

```
void FStatsHierarchical::BeginMeasurement(const ANSICHAR * Label)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203217)

Комментарий исходника

```
Begins a single measurement given a label.
@param Label The label for this measurement (has to be != nullptr)
```

<a id="sym-1230912"></a>

## FStatsHierarchical::EndMeasurement

Source/Runtime/Core/Public/Stats/StatsHierarchical.h, строка 214 · prototype

```
void FStatsHierarchical::EndMeasurement()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203218)

Комментарий исходника

```
Ends the last measurement
```

<a id="sym-1230913"></a>

## FSimpleScopeSecondsCounter::FSimpleScopeSecondsCounter

Source/Runtime/Core/Public/Stats/StatsMisc.h, строка 21 · function

```
FSimpleScopeSecondsCounter::FSimpleScopeSecondsCounter(double & InSeconds,bool bInEnabled=true)
```

AST · строки 21–26

```
22 Инициализирует — : StartTime(bInEnabled ? FPlatformTime::Seconds() : 0.0) , Seconds(InSeconds) , bEnabled(bInEnabled) , RecursionDepth(nullptr)
26 Пустое тело функции.
```

<a id="sym-1230914"></a>

## FSimpleScopeSecondsCounter::FSimpleScopeSecondsCounter

Source/Runtime/Core/Public/Stats/StatsMisc.h, строка 28 · function

```
FSimpleScopeSecondsCounter::FSimpleScopeSecondsCounter(double & InSeconds,int32 * InRecursionDepth)
```

AST · строки 28–35

```
29 Инициализирует — : StartTime(FPlatformTime::Seconds()) , Seconds(InSeconds) , bEnabled(*InRecursionDepth == 0) , RecursionDepth(InRecursionDepth)
34 Операция — (*RecursionDepth)++
```

<a id="sym-1230915"></a>

## FSimpleScopeSecondsCounter::~FSimpleScopeSecondsCounter

Source/Runtime/Core/Public/Stats/StatsMisc.h, строка 37 · function

```
FSimpleScopeSecondsCounter::~FSimpleScopeSecondsCounter()
```

AST · строки 37–48

```
39 Если (bEnabled)
41   Обновляет Seconds операцией += с FPlatformTime::Seconds() - StartTime
44 Если (RecursionDepth)
46   Операция — (*RecursionDepth)--
```

<a id="sym-1230916"></a>

## FSecondsCounterData::FSecondsCounterData

Source/Runtime/Core/Public/Stats/StatsMisc.h, строка 86 · function

```
FSecondsCounterData::FSecondsCounterData()
```

AST · строки 86–90

```
87 Инициализирует — : Time(0.0) , ScopeCounter(0)
89 Пустое тело функции.
```

<a id="sym-1230917"></a>

## FSecondsCounterData::GetTime

Source/Runtime/Core/Public/Stats/StatsMisc.h, строка 92 · function

```
double FSecondsCounterData::GetTime() const
```

AST · строки 92–92

```
92 Возвращает Time
```

<a id="sym-1230918"></a>

## FSecondsCounterData::ClearTime

Source/Runtime/Core/Public/Stats/StatsMisc.h, строка 93 · function

```
void FSecondsCounterData::ClearTime()
```

AST · строки 93–93

```
93 Вызывает check(ScopeCounter == 0)
93 Записывает в Time значение 0.0
```

<a id="sym-1230919"></a>

## FSecondsCounterScope::FSecondsCounterScope

Source/Runtime/Core/Public/Stats/StatsMisc.h, строка 113 · function

```
FSecondsCounterScope::FSecondsCounterScope(FSecondsCounterData & InData)
```

AST · строки 113–122

```
114 Инициализирует — : Data(InData) , StartTime(-1.f)
117 Если (Data.ScopeCounter == 0)
119   Записывает в StartTime значение FPlatformTime::Seconds()
121 Операция — ++InData.ScopeCounter
```

<a id="sym-1230920"></a>

## FSecondsCounterScope::~FSecondsCounterScope

Source/Runtime/Core/Public/Stats/StatsMisc.h, строка 124 · function

```
FSecondsCounterScope::~FSecondsCounterScope()
```

AST · строки 124–132

```
126 Операция — --Data.ScopeCounter
127 Если (Data.ScopeCounter == 0)
129   Вызывает checkf(StartTime >= 0.f, TEXT("Counter is corrupt! Thinks it started before epoch"))
130   Обновляет Data.Time операцией += с (FPlatformTime::Seconds() - StartTime)
```

<a id="sym-1230921"></a>

## FConditionalScopeLogTime::FConditionalScopeLogTime

Source/Runtime/Core/Public/Stats/StatsMisc.h, строка 166 · prototype

```
FConditionalScopeLogTime::FConditionalScopeLogTime(bool bCondition,const WIDECHAR * InName,FTotalTimeAndCount * InCumulative=nullptr,EScopeLogTimeUnits InUnits=ScopeLog_Milliseconds)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203219)

Комментарий исходника

```
Initialization constructor.

@param InName - String that will be displayed in the log
@param InGlobal - Pointer to the variable that holds the cumulative stats
```

<a id="sym-1230922"></a>

## FConditionalScopeLogTime::FConditionalScopeLogTime

Source/Runtime/Core/Public/Stats/StatsMisc.h, строка 167 · prototype

```
FConditionalScopeLogTime::FConditionalScopeLogTime(bool bCondition,const ANSICHAR * InName,FTotalTimeAndCount * InCumulative=nullptr,EScopeLogTimeUnits InUnits=ScopeLog_Milliseconds)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203220)

<a id="sym-1230923"></a>

## FConditionalScopeLogTime::~FConditionalScopeLogTime

Source/Runtime/Core/Public/Stats/StatsMisc.h, строка 170 · prototype

```
FConditionalScopeLogTime::~FConditionalScopeLogTime()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203221)

Комментарий исходника

```
Destructor.
```

<a id="sym-1230924"></a>

## FConditionalScopeLogTime::GetDisplayScopedTime

Source/Runtime/Core/Public/Stats/StatsMisc.h, строка 173 · prototype

```
double FConditionalScopeLogTime::GetDisplayScopedTime(double InScopedTime) const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203222)

<a id="sym-1230925"></a>

## FConditionalScopeLogTime::GetDisplayUnitsString

Source/Runtime/Core/Public/Stats/StatsMisc.h, строка 174 · prototype

```
FString FConditionalScopeLogTime::GetDisplayUnitsString() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203223)

<a id="sym-1230926"></a>

## FScopeLogTime::FScopeLogTime

Source/Runtime/Core/Public/Stats/StatsMisc.h, строка 188 · function

```
FScopeLogTime::FScopeLogTime(const WIDECHAR * InName,FTotalTimeAndCount * InCumulative=nullptr,EScopeLogTimeUnits InUnits=ScopeLog_Milliseconds)
```

AST · строки 188–191

```
189 Инициализирует — : FConditionalScopeLogTime(true, InName, InCumulative, InUnits)
190 Пустое тело функции.
```

<a id="sym-1230927"></a>

## FScopeLogTime::FScopeLogTime

Source/Runtime/Core/Public/Stats/StatsMisc.h, строка 193 · function

```
FScopeLogTime::FScopeLogTime(const ANSICHAR * InName,FTotalTimeAndCount * InCumulative=nullptr,EScopeLogTimeUnits InUnits=ScopeLog_Milliseconds)
```

AST · строки 193–196

```
194 Инициализирует — : FConditionalScopeLogTime(true, InName, InCumulative, InUnits)
195 Пустое тело функции.
```

<a id="sym-1230928"></a>

## UE::Stats::FStats::DECLARE_DELEGATE_ThreeParams

Source/Runtime/Core/Public/Stats/StatsSystem.h, строка 15 · prototype

```
UE::Stats::FStats::DECLARE_DELEGATE_ThreeParams(FOnAdvanceRenderingThreadStats,bool,int64,int32)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAdvanceRenderingThreadStats,bool,int64,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1230929"></a>

## UE::Stats::FStats::Init

Source/Runtime/Core/Public/Stats/StatsSystem.h, строка 18 · prototype

```
void UE::Stats::FStats::Init()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203228)

Комментарий исходника

```
Initializes any relevant stat systems, including those that exist when STATS is 0.
```

<a id="sym-1230930"></a>

## UE::Stats::FStats::AdvanceFrame

Source/Runtime/Core/Public/Stats/StatsSystem.h, строка 21 · prototype

```
void UE::Stats::FStats::AdvanceFrame(bool bDiscardCallstack,const FOnAdvanceRenderingThreadStats & AdvanceRenderingThreadStatsDelegate=FOnAdvanceRenderingThreadStats ())
```

[Разбор связанной реализации](symbols-1204.md#sym-1203229)

Комментарий исходника

```
Advances stats for the current frame.
```

<a id="sym-1230931"></a>

## UE::Stats::FStats::TickCommandletStats

Source/Runtime/Core/Public/Stats/StatsSystem.h, строка 24 · prototype

```
void UE::Stats::FStats::TickCommandletStats()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203230)

Комментарий исходника

```
Advances stats for commandlets, only valid if the command line has the proper token. @see HasStatsForCommandletsToken
```

<a id="sym-1230932"></a>

## UE::Stats::FStats::EnabledForCommandlet

Source/Runtime/Core/Public/Stats/StatsSystem.h, строка 30 · prototype

```
bool UE::Stats::FStats::EnabledForCommandlet()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203231)

Комментарий исходника

```
@return true, if the command line has the LoadTimeStatsForCommandlet or LoadTimeFileForCommandlet token which enables stats in the commandlets.
!!!CAUTION!!! You need to manually advance stats frame in order to maintain the data integrity and not to leak the memory.
```

<a id="sym-1230933"></a>

## UE::Stats::FStats::HasLoadTimeStatsForCommandletToken

Source/Runtime/Core/Public/Stats/StatsSystem.h, строка 36 · prototype

```
bool UE::Stats::FStats::HasLoadTimeStatsForCommandletToken()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203232)

Комментарий исходника

```
@return true, if the command line has the LoadTimeStatsForCommandlet token which enables LoadTimeStats equivalent for commandlets.
All collected stats will be dumped to the log file at the end of running the specified commandlet.
```

<a id="sym-1230934"></a>

## UE::Stats::FStats::HasLoadTimeFileForCommandletToken

Source/Runtime/Core/Public/Stats/StatsSystem.h, строка 41 · prototype

```
bool UE::Stats::FStats::HasLoadTimeFileForCommandletToken()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203233)

Комментарий исходника

```
@return true, if the command line has the LoadTimeFileForCommandlet token which enables LoadTimeFile equivalent for commandlets.
```

<a id="sym-1230935"></a>

## TStatIdData::IsNone

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 57 · function

```
bool TStatIdData::IsNone() const
```

AST · строки 57–61

```
59 Объявляет — FMinimalName LocalName = Name.Load(EMemoryOrder::Relaxed);
60 Возвращает LocalName.IsNone()
```

<a id="sym-1230936"></a>

## TStatIdData::TStatIdData

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 63 · prototype

```
TStatIdData::TStatIdData()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1230937"></a>

## TStatIdData::TStatIdData

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 65 · function

```
TStatIdData::TStatIdData(FMinimalName InName)
```

AST · строки 65–67

```
65 Инициализирует — : Name(InName)
66 Пустое тело функции.
```

<a id="sym-1230938"></a>

## TStatId::TStatId

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 84 · function

```
UE_FORCEINLINE_HINT TStatId::TStatId()
```

Границы Ctags · строки 84–87

```
86 Пустое тело функции.
```

<a id="sym-1230939"></a>

## TStatId::TStatId

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 88 · function

```
UE_FORCEINLINE_HINT TStatId::TStatId(TStatIdData const * InStatIdPtr)
```

Границы Ctags · строки 88–91

```
90 Пустое тело функции.
```

<a id="sym-1230940"></a>

## TStatId::IsValidStat

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 92 · function

```
UE_FORCEINLINE_HINT bool TStatId::IsValidStat() const
```

AST · строки 92–95

```
94 Возвращает !IsNone()
```

<a id="sym-1230941"></a>

## TStatId::IsNone

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 96 · function

```
UE_FORCEINLINE_HINT bool TStatId::IsNone() const
```

Возвращает результат StatIdPtr->IsNone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает StatIdPtr->IsNone()
```

<a id="sym-1230942"></a>

## TStatId::GetRawPointer

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 100 · function

```
UE_FORCEINLINE_HINT TStatIdData const * TStatId::GetRawPointer() const
```

AST · строки 100–103

```
102 Возвращает StatIdPtr
```

<a id="sym-1230943"></a>

## TStatId::GetMinimalName

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 105 · function

```
UE_FORCEINLINE_HINT FMinimalName TStatId::GetMinimalName(EMemoryOrder MemoryOrder) const
```

Возвращает результат StatIdPtr->Name.Load с аргументами MemoryOrder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает StatIdPtr->Name.Load(MemoryOrder)
```

<a id="sym-1230944"></a>

## TStatId::GetName

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 110 · function

```
UE_FORCEINLINE_HINT FName TStatId::GetName() const
```

Возвращает результат MinimalNameToName с аргументами StatIdPtr->Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает MinimalNameToName(StatIdPtr->Name)
```

<a id="sym-1230945"></a>

## TStatId::GetStatNone

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 115 · function

```
UE_FORCEINLINE_HINT const TStatIdData & TStatId::GetStatNone()
```

Границы Ctags · строки 115–118

```
117 Возвращает TStatId_NAME_None
```

<a id="sym-1230946"></a>

## TStatId::GetStatDescriptionANSI

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 125 · function

```
UE_FORCEINLINE_HINT const ANSICHAR * TStatId::GetStatDescriptionANSI() const
```

Возвращает результат StatIdPtr->StatDescriptionAnsi.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает StatIdPtr->StatDescriptionAnsi.Get()
```

<a id="sym-1230947"></a>

## TStatId::GetStatDescriptionWIDE

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 135 · function

```
UE_FORCEINLINE_HINT const WIDECHAR * TStatId::GetStatDescriptionWIDE() const
```

Возвращает результат StatIdPtr->StatDescriptionWide.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает StatIdPtr->StatDescriptionWide.Get()
```

<a id="sym-1230948"></a>

## TStatId::operator ==

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 140 · function

```
UE_FORCEINLINE_HINT bool TStatId::operator ==(TStatId Other) const
```

Результат определяет оператор == для левого операнда StatIdPtr и правого операнда Other.StatIdPtr.

AST · строки 140–143

```
142 Возвращает StatIdPtr == Other.StatIdPtr
```

<a id="sym-1230949"></a>

## TStatId::operator !=

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 145 · function

```
UE_FORCEINLINE_HINT bool TStatId::operator !=(TStatId Other) const
```

Результат определяет оператор != для левого операнда StatIdPtr и правого операнда Other.StatIdPtr.

AST · строки 145–148

```
147 Возвращает StatIdPtr != Other.StatIdPtr
```

<a id="sym-1230950"></a>

## GetTypeHash

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 150 · function

```
uint32 GetTypeHash(TStatId StatId)
```

Возвращает результат GetTypeHash с аргументами StatId.StatIdPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает GetTypeHash(StatId.StatIdPtr)
```

<a id="sym-1230951"></a>

## ToPackedCallCountDuration

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 323 · function

```
UE_FORCEINLINE_HINT int64 ToPackedCallCountDuration(uint32 CallCount,uint32 Duration)
```

AST · строки 323–326

```
325 Возвращает (int64(CallCount) << 32) | Duration
```

<a id="sym-1230952"></a>

## FromPackedCallCountDuration_CallCount

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 328 · function

```
UE_FORCEINLINE_HINT uint32 FromPackedCallCountDuration_CallCount(int64 Both)
```

Возвращает результат uint32 с аргументами Both >> 32. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает uint32(Both >> 32)
```

<a id="sym-1230953"></a>

## FromPackedCallCountDuration_Duration

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 333 · function

```
UE_FORCEINLINE_HINT uint32 FromPackedCallCountDuration_Duration(int64 Both)
```

Возвращает результат uint32 с аргументами Both & MAX_uint32. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает uint32(Both & MAX_uint32)
```

<a id="sym-1230954"></a>

## FStatNameAndInfo::FStatNameAndInfo

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 352 · function

```
UE_FORCEINLINE_HINT FStatNameAndInfo::FStatNameAndInfo()
```

AST · строки 352–354

```
353 Пустое тело функции.
```

<a id="sym-1230955"></a>

## FStatNameAndInfo::FStatNameAndInfo

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 359 · function

```
FStatNameAndInfo::FStatNameAndInfo(FName Other,bool bAlreadyHasMeta)
```

AST · строки 359–370

```
360 Инициализирует — : Index(Other.GetComparisonIndex()) , Number(Other.GetNumber())
363 Если (!bAlreadyHasMeta)
366   Вызывает checkStats(!(Number >> EStatAllFields::StartShift))
367   Обновляет Number операцией |= с EStatMetaFlags::DummyAlwaysOne << (EStatMetaFlags::Shift + EStatAllFields::StartShift)
369 Вызывает CheckInvariants()
```

<a id="sym-1230956"></a>

## FStatNameAndInfo::FStatNameAndInfo

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 375 · function

```
FStatNameAndInfo::FStatNameAndInfo(FName InStatName,char const * InGroup,char const * InCategory,TCHAR const * InDescription,EStatDataType::Type InStatType,bool bShouldClearEveryFrame,bool bCycleStat,bool bSortByName,FPlatformMemory::EMemoryCounterRegion MemoryRegion=FPlatformMemory::MCR_Invalid)
```

AST · строки 375–400

```
377 Объявляет — FName LongName = ToLongName(InStatName, InGroup, InCategory, InDescription, bSortByName);
378 Записывает в Index значение LongName.GetComparisonIndex()
379 Записывает в Number значение LongName.GetNumber()
382 Вызывает checkStats(!(Number >> EStatAllFields::StartShift))
383 Обновляет Number операцией |= с EStatMetaFlags::DummyAlwaysOne << (EStatMetaFlags::Shift + EStatAllFields::StartShift)
385 Вызывает SetField<EStatDataType>(InStatType)
386 Вызывает SetFlag(EStatMetaFlags::ShouldClearEveryFrame, bShouldClearEveryFrame)
387 Вызывает SetFlag(EStatMetaFlags::IsCycle, bCycleStat)
388 Если (MemoryRegion != FPlatformMemory::MCR_Invalid)
390   Вызывает SetFlag(EStatMetaFlags::IsMemory, true)
391   Вызывает SetField<EMemoryRegion>(EMemoryRegion::Type(MemoryRegion))
394 Если (InCategory == GpuStatCategory)
396   Вызывает SetFlag(EStatMetaFlags::IsGPU, true)
399 Вызывает CheckInvariants()
```

<a id="sym-1230957"></a>

## FStatNameAndInfo::SetNumberDirect

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 405 · function

```
UE_FORCEINLINE_HINT void FStatNameAndInfo::SetNumberDirect(int32 InNumber)
```

Выполняет присваивание Number из InNumber. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 405–408

```
407 Записывает в Number значение InNumber
```

<a id="sym-1230958"></a>

## FStatNameAndInfo::GetRawNumber

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 413 · function

```
int32 FStatNameAndInfo::GetRawNumber() const
```

AST · строки 413–417

```
415 Вызывает CheckInvariants()
416 Возвращает Number
```

<a id="sym-1230959"></a>

## FStatNameAndInfo::SetRawName

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 422 · function

```
void FStatNameAndInfo::SetRawName(FName RawName)
```

AST · строки 422–431

```
425 Вызывает checkStats(!(RawName.GetNumber() >> EStatAllFields::StartShift))
426 Вызывает CheckInvariants()
427 Объявляет — int32 LocalNumber = Number;
428 Обновляет LocalNumber операцией &= с ~((1 << EStatAllFields::StartShift) - 1)
429 Записывает в Index значение RawName.GetComparisonIndex()
430 Записывает в Number значение (LocalNumber | RawName.GetNumber())
```

<a id="sym-1230960"></a>

## FStatNameAndInfo::GetRawName

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 437 · function

```
FName FStatNameAndInfo::GetRawName() const
```

AST · строки 437–441

```
439 Вызывает CheckInvariants()
440 Возвращает FName(Index, Index, Number & ((1 << EStatAllFields::StartShift) - 1))
```

<a id="sym-1230961"></a>

## FStatNameAndInfo::GetEncodedName

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 447 · function

```
FName FStatNameAndInfo::GetEncodedName() const
```

AST · строки 447–451

```
449 Вызывает CheckInvariants()
450 Возвращает FName(Index, Index, Number)
```

<a id="sym-1230962"></a>

## FStatNameAndInfo::GetShortName

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 456 · function

```
FName FStatNameAndInfo::GetShortName() const
```

AST · строки 456–460

```
458 Вызывает CheckInvariants()
459 Возвращает GetShortNameFrom(GetRawName())
```

<a id="sym-1230963"></a>

## FStatNameAndInfo::GetGroupName

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 465 · function

```
FName FStatNameAndInfo::GetGroupName() const
```

AST · строки 465–469

```
467 Вызывает CheckInvariants()
468 Возвращает GetGroupNameFrom(GetRawName())
```

<a id="sym-1230964"></a>

## FStatNameAndInfo::GetGroupCategory

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 474 · function

```
FName FStatNameAndInfo::GetGroupCategory() const
```

AST · строки 474–478

```
476 Вызывает CheckInvariants()
477 Возвращает GetGroupCategoryFrom(GetRawName())
```

<a id="sym-1230965"></a>

## FStatNameAndInfo::GetDescription

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 483 · function

```
FString FStatNameAndInfo::GetDescription() const
```

AST · строки 483–487

```
485 Вызывает CheckInvariants()
486 Возвращает GetDescriptionFrom(GetRawName())
```

<a id="sym-1230966"></a>

## FStatNameAndInfo::GetSortByName

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 491 · function

```
bool FStatNameAndInfo::GetSortByName() const
```

AST · строки 491–495

```
493 Вызывает CheckInvariants()
494 Возвращает GetSortByNameFrom(GetRawName())
```

<a id="sym-1230967"></a>

## FStatNameAndInfo::CheckInvariants

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 501 · function

```
void FStatNameAndInfo::CheckInvariants() const
```

AST · строки 501–505

```
503 Вызывает checkStats((Number & (EStatMetaFlags::DummyAlwaysOne << (EStatAllFields::StartShift + EStatMetaFlags::Shift))) && Index)
```

<a id="sym-1230968"></a>

## FStatNameAndInfo::GetField

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 512 · function

```
TField::Type FStatNameAndInfo::GetField() const
```

AST с фрагментами · строки 512–519

```
514 Вызывает CheckInvariants()
515 Объявляет — int32 LocalNumber = Number;
516 Записывает в LocalNumber значение (LocalNumber >> (EStatAllFields::StartShift + TField::Shift)) & TField::Mask
517 Вызывает checkStats(LocalNumber != TField::Invalid && LocalNumber < TField::Num)
518 Возвращает typename TField::Type(LocalNumber)
```

<a id="sym-1230969"></a>

## FStatNameAndInfo::SetField

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 526 · function

```
void FStatNameAndInfo::SetField(typename TField::Type Value)
```

AST · строки 526–535

```
528 Объявляет — int32 LocalNumber = Number;
529 Вызывает CheckInvariants()
530 Вызывает checkStats(Value < TField::Num && Value != TField::Invalid)
531 Обновляет LocalNumber операцией &= с ~(TField::Mask << (EStatAllFields::StartShift + TField::Shift))
532 Обновляет LocalNumber операцией |= с Value << (EStatAllFields::StartShift + TField::Shift)
533 Записывает в Number значение LocalNumber
534 Вызывает CheckInvariants()
```

<a id="sym-1230970"></a>

## FStatNameAndInfo::GetFlag

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 541 · function

```
bool FStatNameAndInfo::GetFlag(EStatMetaFlags::Type Bit) const
```

AST · строки 541–547

```
543 Объявляет — int32 LocalNumber = Number;
544 Вызывает CheckInvariants()
545 Вызывает checkStats(Bit < EStatMetaFlags::Num && Bit != EStatMetaFlags::Invalid)
546 Возвращает !!((LocalNumber >> (EStatAllFields::StartShift + EStatMetaFlags::Shift)) & Bit)
```

<a id="sym-1230971"></a>

## FStatNameAndInfo::SetFlag

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 554 · function

```
void FStatNameAndInfo::SetFlag(EStatMetaFlags::Type Bit,bool Value)
```

AST · строки 554–569

```
556 Объявляет — int32 LocalNumber = Number;
557 Вызывает CheckInvariants()
558 Вызывает checkStats(Bit < EStatMetaFlags::Num && Bit != EStatMetaFlags::Invalid)
559 Если (Value)
561   Обновляет LocalNumber операцией |= с (Bit << (EStatAllFields::StartShift + EStatMetaFlags::Shift))
563 Иначе
565   Обновляет LocalNumber операцией &= с ~(Bit << (EStatAllFields::StartShift + EStatMetaFlags::Shift))
567 Записывает в Number значение LocalNumber
568 Вызывает CheckInvariants()
```

<a id="sym-1230972"></a>

## FStatNameAndInfo::ToLongName

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 581 · prototype

```
FName FStatNameAndInfo::ToLongName(FName InStatName,char const * InGroup,char const * InCategory,TCHAR const * InDescription,bool InSortByName)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203258)

Комментарий исходника

```
Builds a long name from the three parts
@param InStatName, Short name
@param InGroup, Group name
@param InCategory, Category name
@param InDescription, Description
@param InSortByName, Whether this stats need to be sorted by name
@return the packed FName
```

<a id="sym-1230973"></a>

## FStatNameAndInfo::GetShortNameFrom

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 582 · prototype

```
FName FStatNameAndInfo::GetShortNameFrom(FName InLongName)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203259)

<a id="sym-1230974"></a>

## FStatNameAndInfo::GetGroupNameFrom

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 583 · prototype

```
FName FStatNameAndInfo::GetGroupNameFrom(FName InLongName)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203260)

<a id="sym-1230975"></a>

## FStatNameAndInfo::GetGroupCategoryFrom

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 584 · prototype

```
FName FStatNameAndInfo::GetGroupCategoryFrom(FName InLongName)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203262)

<a id="sym-1230976"></a>

## FStatNameAndInfo::GetDescriptionFrom

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 585 · prototype

```
FString FStatNameAndInfo::GetDescriptionFrom(FName InLongName)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203261)

<a id="sym-1230977"></a>

## FStatNameAndInfo::GetSortByNameFrom

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 586 · prototype

```
bool FStatNameAndInfo::GetSortByNameFrom(FName InLongName)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203263)

<a id="sym-1230978"></a>

## UStatData::GetName

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 604 · function

```
const FString UStatData::GetName() const
```

AST · строки 604–607

```
606 Возвращает FName::SafeString(FNameEntryId::FromUnstableInt(static_cast<uint32>(Cycles)))
```

<a id="sym-1230979"></a>

## FStatMessage::FStatMessage

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 636 · function

```
FStatMessage::FStatMessage()
```

AST · строки 636–638

```
637 Пустое тело функции.
```

<a id="sym-1230980"></a>

## FStatMessage::FStatMessage

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 643 · function

```
FStatMessage::FStatMessage(FName InStatName,EStatDataType::Type InStatType,char const * InGroup,char const * InCategory,TCHAR const * InDescription,bool bShouldClearEveryFrame,bool bCycleStat,bool bSortByName,FPlatformMemory::EMemoryCounterRegion MemoryRegion=FPlatformMemory::MCR_Invalid)
```

AST · строки 643–647

```
644 Инициализирует — : NameAndInfo(InStatName, InGroup, InCategory, InDescription, InStatType, bShouldClearEveryFrame, bCycleStat, bSortByName, MemoryRegion)
646 Вызывает NameAndInfo.SetField<EStatOperation>(EStatOperation::SetLongName)
```

<a id="sym-1230981"></a>

## FStatMessage::FStatMessage

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 649 · function

```
UE_FORCEINLINE_HINT FStatMessage::FStatMessage(FStatNameAndInfo InStatName)
```

AST · строки 649–652

```
650 Инициализирует — : NameAndInfo(InStatName)
651 Пустое тело функции.
```

<a id="sym-1230982"></a>

## FStatMessage::FStatMessage

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 657 · function

```
FStatMessage::FStatMessage(FName InStatName,EStatOperation::Type InStatOperation)
```

AST · строки 657–673

```
658 Инициализирует — : NameAndInfo(InStatName, true)
660 Вызывает NameAndInfo.SetField<EStatOperation>(InStatOperation)
661 Вызывает checkStats(NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_int64)
662 Вызывает checkStats(NameAndInfo.GetFlag(EStatMetaFlags::IsCycle) == true)
665 Если (InStatOperation == EStatOperation::CycleScopeStart || InStatOperation == EStatOperation::CycleScopeEnd)
667   Записывает в GetValue_int64() значение int64(FPlatformTime::Cycles())
669 Иначе
671   Вызывает checkStats(0)
```

<a id="sym-1230983"></a>

## FStatMessage::FStatMessage

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 678 · function

```
FStatMessage::FStatMessage(FName InStatName,EStatOperation::Type InStatOperation,int64 Value,bool bIsCycle)
```

AST · строки 678–685

```
679 Инициализирует — : NameAndInfo(InStatName, true)
681 Вызывает NameAndInfo.SetField<EStatOperation>(InStatOperation)
682 Вызывает checkStats(NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_int64)
683 Вызывает checkStats(NameAndInfo.GetFlag(EStatMetaFlags::IsCycle) == bIsCycle)
684 Записывает в GetValue_int64() значение Value
```

<a id="sym-1230984"></a>

## FStatMessage::FStatMessage

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 690 · function

```
FStatMessage::FStatMessage(FName InStatName,EStatOperation::Type InStatOperation,double Value,bool)
```

AST · строки 690–697

```
691 Инициализирует — : NameAndInfo(InStatName, true)
693 Вызывает NameAndInfo.SetField<EStatOperation>(InStatOperation)
694 Вызывает checkStats(NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_double)
695 Вызывает checkStats(NameAndInfo.GetFlag(EStatMetaFlags::IsCycle) == false)
696 Записывает в GetValue_double() значение Value
```

<a id="sym-1230985"></a>

## FStatMessage::FStatMessage

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 702 · function

```
FStatMessage::FStatMessage(FName InStatName,EStatOperation::Type InStatOperation,FName Value,bool)
```

AST · строки 702–709

```
703 Инициализирует — : NameAndInfo(InStatName, true)
705 Вызывает NameAndInfo.SetField<EStatOperation>(InStatOperation)
706 Вызывает checkStats(NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_FName)
707 Вызывает checkStats(NameAndInfo.GetFlag(EStatMetaFlags::IsCycle) == false)
708 Записывает в GetValue_FMinimalName() значение NameToMinimalName(Value)
```

<a id="sym-1230986"></a>

## FStatMessage::FStatMessage

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 714 · function

```
FStatMessage::FStatMessage(FName InStatName,EStatOperation::Type InStatOperation,uint64 Value,bool)
```

AST · строки 714–721

```
715 Инициализирует — : NameAndInfo(InStatName, true)
717 Вызывает NameAndInfo.SetField<EStatOperation>(InStatOperation)
718 Вызывает checkStats(NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_Ptr)
719 Вызывает checkStats(NameAndInfo.GetFlag(EStatMetaFlags::IsCycle) == false)
720 Записывает в GetValue_Ptr() значение Value
```

<a id="sym-1230987"></a>

## FStatMessage::Clear

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 726 · function

```
void FStatMessage::Clear()
```

AST · строки 726–730

```
728 Операция — static_assert(sizeof(uint64) == DATA_SIZE, "Bad clear.");
729 Записывает в *(int64*)&StatData значение 0
```

<a id="sym-1230988"></a>

## FStatMessage::GetValue_int64

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 735 · function

```
int64 & FStatMessage::GetValue_int64()
```

Границы Ctags · строки 735–740

```
737 Операция — static_assert(sizeof(int64) <= DATA_SIZE && alignof(int64) <= DATA_ALIGN, "Bad data for stat message.");
738 Вызывает checkStats(NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_int64)
739 Возвращает *(int64*)&StatData
```

<a id="sym-1230989"></a>

## FStatMessage::GetValue_int64

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 741 · function

```
int64 FStatMessage::GetValue_int64() const
```

AST · строки 741–745

```
743 Вызывает checkStats(NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_int64)
744 Возвращает *(int64 const*)&StatData
```

<a id="sym-1230990"></a>

## FStatMessage::GetValue_Ptr

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 747 · function

```
uint64 & FStatMessage::GetValue_Ptr()
```

Границы Ctags · строки 747–752

```
749 Операция — static_assert(sizeof(uint64) <= DATA_SIZE && alignof(uint64) <= DATA_ALIGN, "Bad data for stat message.");
750 Вызывает checkStats(NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_Ptr)
751 Возвращает *(uint64*)&StatData
```

<a id="sym-1230991"></a>

## FStatMessage::GetValue_Ptr

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 753 · function

```
uint64 FStatMessage::GetValue_Ptr() const
```

AST · строки 753–757

```
755 Вызывает checkStats(NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_Ptr)
756 Возвращает *(uint64 const*)&StatData
```

<a id="sym-1230992"></a>

## FStatMessage::GetValue_Duration

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 759 · function

```
int64 FStatMessage::GetValue_Duration() const
```

AST · строки 759–767

```
761 Вызывает checkStats(NameAndInfo.GetFlag(EStatMetaFlags::IsCycle) && NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_int64)
762 Если (NameAndInfo.GetFlag(EStatMetaFlags::IsPackedCCAndDuration))
764   Возвращает FromPackedCallCountDuration_Duration(*(int64 const*)&StatData)
766 Возвращает *(int64 const*)&StatData
```

<a id="sym-1230993"></a>

## FStatMessage::GetValue_CallCount

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 769 · function

```
uint32 FStatMessage::GetValue_CallCount() const
```

AST · строки 769–773

```
771 Вызывает checkStats(NameAndInfo.GetFlag(EStatMetaFlags::IsPackedCCAndDuration) && NameAndInfo.GetFlag(EStatMetaFlags::IsCycle) && NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_int64)
772 Возвращает FromPackedCallCountDuration_CallCount(*(int64 const*)&StatData)
```

<a id="sym-1230994"></a>

## FStatMessage::GetValue_double

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 775 · function

```
double & FStatMessage::GetValue_double()
```

Границы Ctags · строки 775–780

```
777 Операция — static_assert(sizeof(double) <= DATA_SIZE && alignof(double) <= DATA_ALIGN, "Bad data for stat message.");
778 Вызывает checkStats(NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_double)
779 Возвращает *(double*)&StatData
```

<a id="sym-1230995"></a>

## FStatMessage::GetValue_double

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 782 · function

```
double FStatMessage::GetValue_double() const
```

AST · строки 782–786

```
784 Вызывает checkStats(NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_double)
785 Возвращает *(double const*)&StatData
```

<a id="sym-1230996"></a>

## FStatMessage::GetValue_FMinimalName

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 788 · function

```
FMinimalName & FStatMessage::GetValue_FMinimalName()
```

Границы Ctags · строки 788–793

```
790 Операция — static_assert(sizeof(FMinimalName) <= DATA_SIZE && alignof(FMinimalName) <= DATA_ALIGN, "Bad data for stat message.");
791 Вызывает checkStats(NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_FName)
792 Возвращает *(FMinimalName*)&StatData
```

<a id="sym-1230997"></a>

## FStatMessage::GetValue_FMinimalName

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 795 · function

```
FMinimalName FStatMessage::GetValue_FMinimalName() const
```

AST · строки 795–799

```
797 Вызывает checkStats(NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_FName)
798 Возвращает *(FMinimalName const*)&StatData
```

<a id="sym-1230998"></a>

## FStatMessage::GetValue_FName

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 801 · function

```
FName FStatMessage::GetValue_FName() const
```

AST · строки 801–805

```
803 Вызывает checkStats(NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_FName)
804 Возвращает MinimalNameToName(*(FMinimalName const*)&StatData)
```

<a id="sym-1230999"></a>

## GetPermanentStats

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 809 · prototype

```
void GetPermanentStats(TArray<FStatMessage> & OutStats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1231000"></a>

## TStatMessage::TStatMessage

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 842 · function

```
TStatMessage::TStatMessage()
```

AST · строки 842–843

```
843 Пустое тело функции.
```

